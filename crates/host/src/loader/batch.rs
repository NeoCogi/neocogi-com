//! Dependency ordering and atomic publication of admitted native images.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::path::Path;

use neocogi_com::{NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS, NC_E_INVALID_ARG, NC_E_NOT_FOUND, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NcGuid, NcPluginInfo, NcStatus};

use crate::inspection::plugin_info;
use crate::plugin_registry::{PluginRegistry, RegisteredPlugin};
use crate::state::RuntimeState;

use super::{PluginLoadError, PluginLoadErrorKind, prepare_plugin_library};

/// One new descriptor at its first input position, with its captured origin.
struct PendingPlugin {
    /// Index of the first caller path for this descriptor.
    input: usize,
    /// Moved into the catalog only after the full batch has been admitted.
    plugin: Option<RegisteredPlugin>,
    /// Number of hard prerequisites that must be added by this batch.
    prerequisites: usize,
    /// New plugins that can advance when this registration is published.
    dependents: Vec<usize>,
}

impl RuntimeState {
    /// Opens the input images, then publishes the complete batch under one guard.
    ///
    /// # Safety
    ///
    /// Every path selects trusted native code and provides process-lived
    /// immutable descriptor backing. Initialization and descriptor entry
    /// obey the non-nested load rule and run before catalog publication.
    pub(crate) unsafe fn load_plugin_libraries(&self, paths: &[&Path]) -> Result<Vec<NcPluginInfo>, PluginLoadError> {
        let Some(&first) = paths.first() else {
            return Ok(Vec::new());
        };
        let mut candidates = Vec::new();
        candidates.try_reserve_exact(paths.len()).map_err(|_| allocation_error(first))?;
        for &path in paths {
            // SAFETY: Each path carries the caller's trusted-image obligation.
            candidates.push(unsafe { prepare_plugin_library(path) }?);
        }
        self.write_catalog().publish_native_batch(paths, candidates)
    }
}

impl PluginRegistry {
    /// Validates against one catalog state and publishes only after successful planning.
    fn publish_native_batch(&mut self, paths: &[&Path], candidates: Vec<RegisteredPlugin>) -> Result<Vec<NcPluginInfo>, PluginLoadError> {
        let first = paths[0];
        let distinct_bound = paths.len().min(NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS);
        let mut new_ids: HashMap<NcGuid, usize> = HashMap::new();
        new_ids.try_reserve(distinct_bound).map_err(|_| allocation_error(first))?;
        let mut pending: Vec<PendingPlugin> = Vec::new();
        pending.try_reserve_exact(distinct_bound).map_err(|_| allocation_error(first))?;
        let mut input_ids = Vec::new();
        input_ids.try_reserve_exact(paths.len()).map_err(|_| allocation_error(first))?;

        let mut conflict = None;
        for (input, plugin) in candidates.into_iter().enumerate() {
            let id = plugin.descriptor.id();
            input_ids.push(id);
            let prior = self
                .find(id)
                .map(|(_, record)| record)
                .or_else(|| new_ids.get(&id).and_then(|&rank| pending[rank].plugin.as_ref()));
            if let Some(prior) = prior {
                if conflict.is_none() && prior.descriptor.as_ptr() != plugin.descriptor.as_ptr() {
                    conflict = Some((input, plugin));
                }
                continue;
            }
            if pending.len() == NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS {
                return Err(capacity_error(paths[input]));
            }
            new_ids.insert(id, pending.len());
            pending.push(PendingPlugin {
                input,
                plugin: Some(plugin),
                prerequisites: 0,
                dependents: Vec::new(),
            });
        }

        if let Some((input, plugin)) = conflict {
            let path = paths[input];
            let id = plugin.descriptor.id();
            // A path with both a missing prerequisite and a conflicting
            // descriptor keeps the existing single-load diagnostic precedence.
            for dependency in plugin.descriptor.dependencies() {
                self.prerequisite_rank(&new_ids, path, id, dependency.plugin_id)?;
            }
            return Err(registration_error(path, NC_E_INVALID_ARG, format!("conflicting descriptor for plugin {id}")));
        }
        let order = self.plan_new_plugins(paths, &new_ids, &mut pending)?;
        let available = NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS - self.len();
        if let Some(&first_excess) = order.get(available) {
            return Err(capacity_error(paths[pending[first_excess].input]));
        }

        let mut outputs = Vec::new();
        outputs.try_reserve_exact(input_ids.len()).map_err(|_| allocation_error(first))?;
        self.reserve_additions(pending.len()).map_err(|_| allocation_error(first))?;
        // All validations and allocations are complete. Lookups and other
        // registrations cannot observe a prefix of this publication.
        for rank in order {
            let plugin = pending[rank].plugin.take().expect("each pending rank appears once");
            self.insert(plugin);
        }
        for id in input_ids {
            outputs.push(plugin_info(self.find(id).expect("each input resolves to a published record")));
        }
        Ok(outputs)
    }

    /// Performs a topological sort with first input position as the ready tie-break.
    fn plan_new_plugins(&self, paths: &[&Path], new_ids: &HashMap<NcGuid, usize>, pending: &mut [PendingPlugin]) -> Result<Vec<usize>, PluginLoadError> {
        let first = paths[0];
        let mut ready = BinaryHeap::new();
        ready.try_reserve_exact(pending.len()).map_err(|_| allocation_error(first))?;
        for rank in 0..pending.len() {
            let descriptor = &pending[rank].plugin.as_ref().expect("planning precedes publication").descriptor;
            let id = descriptor.id();
            let path = paths[pending[rank].input];
            let mut prerequisites = 0;
            for dependency in descriptor.dependencies() {
                if let Some(requirement) = self.prerequisite_rank(new_ids, path, id, dependency.plugin_id)? {
                    let dependents = &mut pending[requirement].dependents;
                    dependents.try_reserve(1).map_err(|_| allocation_error(path))?;
                    dependents.push(rank);
                    prerequisites += 1;
                }
            }
            pending[rank].prerequisites = prerequisites;
            if prerequisites == 0 {
                ready.push(Reverse(rank));
            }
        }

        let mut order = Vec::new();
        order.try_reserve_exact(pending.len()).map_err(|_| allocation_error(first))?;
        while let Some(Reverse(rank)) = ready.pop() {
            order.push(rank);
            // Detach these edges so their destination nodes can be advanced.
            for dependent in std::mem::take(&mut pending[rank].dependents) {
                let required = &mut pending[dependent].prerequisites;
                *required -= 1;
                if *required == 0 {
                    ready.push(Reverse(dependent));
                }
            }
        }
        if let Some(blocked) = pending.iter().find(|node| node.prerequisites != 0) {
            return Err(registration_error(
                paths[blocked.input],
                NC_E_INVALID_ARG,
                "plugin registration blocked by a dependency cycle",
            ));
        }
        Ok(order)
    }

    /// Selects a prerequisite from the existing catalog or the new candidate ranks.
    fn prerequisite_rank(&self, new_ids: &HashMap<NcGuid, usize>, path: &Path, plugin: NcGuid, dependency: NcGuid) -> Result<Option<usize>, PluginLoadError> {
        if let Some(&rank) = new_ids.get(&dependency) {
            Ok(Some(rank))
        } else if self.contains_plugin(dependency) {
            Ok(None)
        } else {
            Err(registration_error(
                path,
                NC_E_NOT_FOUND,
                format!("plugin {plugin} requires missing plugin {dependency}"),
            ))
        }
    }
}

/// Builds a registration-phase error without invoking any user code.
fn registration_error(path: &Path, status: NcStatus, detail: impl Into<String>) -> PluginLoadError {
    PluginLoadError::new(PluginLoadErrorKind::Registration, path, Some(status), detail)
}

/// Reports an exhausted catalog rather than a limit on the number of path arguments.
fn capacity_error(path: &Path) -> PluginLoadError {
    registration_error(path, NC_E_OUT_OF_RANGE, "runtime plugin catalog capacity exhausted")
}

/// Reports failure to reserve the workspace or catalog for the batch.
fn allocation_error(path: &Path) -> PluginLoadError {
    registration_error(path, NC_E_OUT_OF_MEMORY, "could not reserve plugin batch storage")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::factory_registration::prepare_factory_plugin;
    use crate::plugin_registry::PluginOrigin;
    use neocogi_com::{
        IUnknown, NC_COM_ABI_MAGIC, NC_COM_ABI_VERSION, NcFactoryResult, NcHostApi, NcPluginDependencyDescriptor, NcPluginDescriptor, NcStaticUtf8,
        guid_from_qualified_name,
    };

    /// Creates ordinary process-lived metadata without invoking construction.
    const fn plugin(name: &'static str, dependencies: &'static [NcPluginDependencyDescriptor]) -> NcPluginDescriptor {
        unsafe extern "C" fn unused(_host: *const NcHostApi) -> NcFactoryResult {
            panic!("registration must not acquire the plugin root")
        }
        NcPluginDescriptor {
            abi_magic: NC_COM_ABI_MAGIC,
            abi_version: NC_COM_ABI_VERSION,
            plugin_id: guid_from_qualified_name(name),
            qualified_name: NcStaticUtf8::from_static(name),
            plugin_version: NcStaticUtf8::from_static("1.0.0"),
            dependencies: if dependencies.is_empty() { core::ptr::null() } else { dependencies.as_ptr() },
            dependency_count: dependencies.len() as u32,
            root_factory: IUnknown::INTERFACE_ID,
            acquire: Some(unused),
        }
    }

    /// Supplies the input's already admitted metadata and path to the catalog boundary.
    fn candidate(plugin: &'static NcPluginDescriptor, spelling: &str) -> RegisteredPlugin {
        // SAFETY: Both the descriptor and all of its referenced data are static.
        unsafe {
            prepare_factory_plugin(
                plugin,
                PluginOrigin::Dynamic {
                    path: spelling.into(),
                    constructors: Ok(None),
                },
            )
        }
        .unwrap()
    }

    #[test]
    fn ready_order_uses_first_input_position_and_repeats_use_first_origin() {
        static FIRST: NcPluginDescriptor = plugin("nc.tests.batch.first", &[]);
        static SECOND: NcPluginDescriptor = plugin("nc.tests.batch.second", &[]);
        static DEPENDENT: NcPluginDescriptor = plugin("nc.tests.batch.dependent", &[NcPluginDependencyDescriptor { plugin_id: SECOND.plugin_id }]);
        for (first, second) in [(&FIRST, &SECOND), (&SECOND, &FIRST)] {
            let mut catalog = PluginRegistry::new();
            let paths = ["dependent", "ready-first", "ready-second", "alias"].map(Path::new);
            let views = catalog
                .publish_native_batch(
                    &paths,
                    vec![
                        candidate(&DEPENDENT, "dependent"),
                        candidate(first, "ready-first"),
                        candidate(second, "ready-second"),
                        candidate(first, "alias"),
                    ],
                )
                .unwrap();
            assert_eq!(
                views.iter().map(|view| view.plugin_id).collect::<Vec<_>>(),
                [DEPENDENT.plugin_id, first.plugin_id, second.plugin_id, first.plugin_id,]
            );
            assert_eq!(views[1], views[3]);
            let expected = if first.plugin_id == SECOND.plugin_id {
                [first.plugin_id, DEPENDENT.plugin_id, second.plugin_id]
            } else {
                [first.plugin_id, second.plugin_id, DEPENDENT.plugin_id]
            };
            assert_eq!(catalog.plugins().map(|(_, entry)| entry.descriptor.id()).collect::<Vec<_>>(), expected);
            let (_, record) = catalog.find(first.plugin_id).unwrap();
            assert!(matches!(&record.origin, PluginOrigin::Dynamic { path, .. } if path == Path::new("ready-first")));
        }
    }

    #[test]
    fn missing_cycles_and_identity_conflicts_leave_catalog_unchanged() {
        const NAME_A: &str = "nc.tests.batch.cycle_a";
        const NAME_B: &str = "nc.tests.batch.cycle_b";
        static INDEPENDENT: NcPluginDescriptor = plugin("nc.tests.batch.independent", &[]);
        static CYCLE_A: NcPluginDescriptor = plugin(
            NAME_A,
            &[NcPluginDependencyDescriptor {
                plugin_id: guid_from_qualified_name(NAME_B),
            }],
        );
        static CYCLE_B: NcPluginDescriptor = plugin(
            NAME_B,
            &[NcPluginDependencyDescriptor {
                plugin_id: guid_from_qualified_name(NAME_A),
            }],
        );
        static CONFLICT: NcPluginDescriptor = plugin("nc.tests.batch.independent", &[]);
        static CONFLICT_WITH_MISSING: NcPluginDescriptor = plugin(
            "nc.tests.batch.independent",
            &[NcPluginDependencyDescriptor {
                plugin_id: guid_from_qualified_name(NAME_A),
            }],
        );

        let mut catalog = PluginRegistry::new();
        let missing = catalog
            .publish_native_batch(
                &["independent", "a"].map(Path::new),
                vec![candidate(&INDEPENDENT, "independent"), candidate(&CYCLE_A, "a")],
            )
            .unwrap_err();
        assert_eq!(missing.status(), Some(NC_E_NOT_FOUND));
        assert_eq!(catalog.len(), 0);

        let cycle = catalog
            .publish_native_batch(
                &["independent", "a", "b"].map(Path::new),
                vec![candidate(&INDEPENDENT, "independent"), candidate(&CYCLE_A, "a"), candidate(&CYCLE_B, "b")],
            )
            .unwrap_err();
        assert_eq!(cycle.status(), Some(NC_E_INVALID_ARG));
        assert!(cycle.message().contains("cycle"));
        assert_eq!(catalog.len(), 0);

        let conflict = catalog
            .publish_native_batch(
                &["independent", "conflict"].map(Path::new),
                vec![candidate(&INDEPENDENT, "independent"), candidate(&CONFLICT, "conflict")],
            )
            .unwrap_err();
        assert_eq!(conflict.status(), Some(NC_E_INVALID_ARG));
        assert!(conflict.message().contains("conflicting descriptor"));
        assert_eq!(catalog.len(), 0);

        catalog.commit_factory_plugin_registration(candidate(&INDEPENDENT, "independent")).unwrap();
        let missing = catalog
            .publish_native_batch(&["conflict"].map(Path::new), vec![candidate(&CONFLICT_WITH_MISSING, "conflict")])
            .unwrap_err();
        assert_eq!(missing.status(), Some(NC_E_NOT_FOUND));
        assert_eq!(catalog.len(), 1);
    }
}
