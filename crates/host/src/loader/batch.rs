//! Dependency ordering and atomic publication of admitted native images.

use std::collections::HashMap;
use std::fmt;
use std::io::Write;
use std::path::Path;

use neocogi_com::{
    NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS, NC_DEBUG_TYPE_PLUGIN, NC_E_INVALID_ARG, NC_E_NOT_FOUND, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NcGuid, NcPluginInfo,
    NcStatus,
};

use crate::api::emit_error;
use crate::inspection::plugin_info;
use crate::plugin_registry::{PluginRegistry, RegisteredPlugin};
use crate::state::RuntimeState;

use super::dependencies::{DependencyMatrix, ReadyPlugins};
use super::{PluginLoadError, PluginLoadErrorKind, prepare_plugin_library};

/// Loads trusted plugin libraries through the linked host.
///
/// The host validates all paths before opening any library. Paths must have a
/// nonempty UTF-8 spelling without NUL bytes. The host opens the paths in input
/// order. Native initialization and descriptor getters can run before any new
/// catalog entry is published.
///
/// The host publishes all new entries together in dependency order. The existing
/// catalog can supply dependencies. Among ready plugins, the first input position
/// wins. The result has one registration per input, in input order, with repeats
/// using the first registration and provenance. An empty input returns an empty
/// vector. A failure diagnoses and aborts the process.
///
/// # Safety
///
/// Every path must identify trusted NeoCogi plugin code. Native initializers and
/// descriptor getters must complete without requiring new entries from this batch
/// or starting another plugin load.
pub unsafe fn load_plugin_libraries<I, P>(paths: I) -> Vec<neocogi_com_sdk::RegisteredPlugin>
where
    I: IntoIterator<Item = P>,
    P: AsRef<Path>,
{
    let mut inputs = Vec::new();
    for path in paths {
        inputs.try_reserve(1).unwrap_or_else(|_| abort_load(NC_E_OUT_OF_MEMORY));
        inputs.push(path);
    }

    let mut paths = Vec::new();
    let mut loaded = Vec::new();
    if paths.try_reserve_exact(inputs.len()).is_err() || loaded.try_reserve_exact(inputs.len()).is_err() {
        abort_load(NC_E_OUT_OF_MEMORY);
    }
    for input in &inputs {
        let path = input.as_ref();
        let text = path
            .to_str()
            .unwrap_or_else(|| abort_load(format_args!("path is not valid UTF-8: {}", path.display())));
        if text.is_empty() {
            abort_load(NC_E_INVALID_ARG);
        }
        paths.push(plugin_path_without_nul(text).unwrap_or_else(|status| abort_load(status)));
    }

    // SAFETY: The caller selects trusted libraries. The entire path list has
    // been checked before native code runs.
    let records = unsafe { load_required_plugin_libraries(&paths) };
    let runtime = crate::initialize_runtime();
    // SAFETY: The transaction returned one unchanged record per input from
    // this linked host's append-only catalog. Its lock has been released and
    // the pinned descriptors and their original ordinals remain valid.
    loaded.extend(records.into_iter().map(|info| unsafe { runtime.__registered_plugin(info) }));
    loaded
}

/// Rejects interior NUL in a nonempty UTF-8 path. Each entry checks emptiness
/// before this conversion so the C entry can reject length zero before null.
pub(crate) fn plugin_path_without_nul(path: &str) -> Result<&Path, NcStatus> {
    if path.as_bytes().contains(&0) {
        return Err(NC_E_INVALID_ARG);
    }
    Ok(Path::new(path))
}

/// Uses the same mandatory transaction for the linked host and the C single load.
///
/// # Safety
///
/// Paths have passed argument validation and select trusted libraries under the
/// contract of [`load_plugin_libraries`].
pub(crate) unsafe fn load_required_plugin_libraries(paths: &[&Path]) -> Vec<NcPluginInfo> {
    // SAFETY: Argument validation and trusted library selection are guaranteed.
    unsafe { RuntimeState::global().load_plugin_libraries(paths) }.unwrap_or_else(|error| {
        let detail = error.to_string();
        // The transaction releases the catalog guard before calling observers.
        emit_error(NC_DEBUG_TYPE_PLUGIN, error.abi_status(), &detail);
        abort_load(detail)
    })
}

/// Writes the mandatory-load diagnostic and aborts even if stderr refuses output.
fn abort_load(detail: impl fmt::Display) -> ! {
    let _ = writeln!(std::io::stderr().lock(), "fatal neocogi-com-sdk plugin load failure: {detail}");
    std::process::abort()
}

/// One new descriptor at its first input position, with its captured origin.
struct PendingPlugin {
    /// Index of the first caller path for this descriptor.
    input: usize,
    /// Moved into the catalog only after the full batch has been admitted.
    plugin: Option<RegisteredPlugin>,
    /// Number of hard prerequisites that must be added by this batch.
    prerequisites: usize,
}

impl RuntimeState {
    /// Opens the input images, then publishes the complete batch under one guard.
    ///
    /// # Safety
    ///
    /// Every path selects trusted native code and provides process-lived
    /// immutable descriptor backing. Initialization and descriptor entry
    /// obey the non-nested load rule and run before catalog publication.
    unsafe fn load_plugin_libraries(&self, paths: &[&Path]) -> Result<Vec<NcPluginInfo>, PluginLoadError> {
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
        // Pending ranks follow first occurrence. Repeated paths and plugins
        // already in the catalog consume no additional rows.
        let mut ready = ReadyPlugins::new();
        let mut edges = DependencyMatrix::try_new(pending.len()).map_err(|_| allocation_error(first))?;
        for (rank, node) in pending.iter_mut().enumerate() {
            let descriptor = &node.plugin.as_ref().expect("planning precedes publication").descriptor;
            let id = descriptor.id();
            let path = paths[node.input];
            let mut prerequisites = 0;
            for dependency in descriptor.dependencies() {
                if let Some(requirement) = self.prerequisite_rank(new_ids, path, id, dependency.plugin_id)? {
                    prerequisites += usize::from(edges.insert(requirement, rank));
                }
            }
            node.prerequisites = prerequisites;
            if prerequisites == 0 {
                ready.insert(rank);
            }
        }

        let mut order = Vec::new();
        order.try_reserve_exact(pending.len()).map_err(|_| allocation_error(first))?;
        while let Some(rank) = ready.pop_first() {
            order.push(rank);
            for dependent in edges.dependents(rank) {
                let required = &mut pending[dependent].prerequisites;
                *required -= 1;
                if *required == 0 {
                    ready.insert(dependent);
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
    use crate::loader::tests::plugin;
    use neocogi_com::{NcPluginDependencyDescriptor, NcPluginDescriptor, guid_from_qualified_name};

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

    /// One new prerequisite unlocks the first and last input across a word
    /// boundary. An existing catalog prerequisite needs no pending rank.
    #[test]
    fn batch_unblocks_dependents_in_first_input_order_across_words() {
        static EXISTING: NcPluginDescriptor = plugin("nc.tests.batch.existing", &[]);
        static SOURCE: NcPluginDescriptor = plugin("nc.tests.batch.source", &[NcPluginDependencyDescriptor { plugin_id: EXISTING.plugin_id }]);
        static FIRST: NcPluginDescriptor = plugin("nc.tests.batch.first", &[NcPluginDependencyDescriptor { plugin_id: SOURCE.plugin_id }]);
        static LAST: NcPluginDescriptor = plugin("nc.tests.batch.last", &[NcPluginDependencyDescriptor { plugin_id: SOURCE.plugin_id }]);
        let mut catalog = PluginRegistry::new();
        catalog
            .publish_native_batch(&[Path::new("existing")], vec![candidate(&EXISTING, "existing")])
            .unwrap();

        // Keep a slot for the existing plugin and three for the linked inputs.
        let middle = crate::factory_registration::capacity_plugins()
            .iter()
            .take((NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS - 4).min(63));
        let mut inputs = vec![candidate(&FIRST, "first")];
        inputs.extend(middle.map(|plugin| candidate(plugin, "middle")));
        inputs.push(candidate(&SOURCE, "source"));
        inputs.push(candidate(&LAST, "last"));
        let paths = vec![Path::new("fixture"); inputs.len()];
        let views = catalog.publish_native_batch(&paths, inputs).unwrap();
        let n = views.len();
        assert_eq!(views[n - 2].registration.index(), n - 2);
        assert_eq!(views[0].registration.index(), n - 1);
        assert_eq!(views[n - 1].registration.index(), n);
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
