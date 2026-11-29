//! Deterministic planning for explicit hard plugin dependencies.
//!
//! Given already inspected artifacts, the planner validates one-to-one plugin
//! ID/name mappings, reports missing dependencies, and performs a stable
//! topological sort. GUID field order breaks ties, so permuting input artifacts
//! cannot change the dependency-first output or impose filesystem discovery policy.

use core::fmt;
use std::collections::{BTreeSet, HashMap};
use std::string::String;
use std::vec::Vec;

use neocogi_com::NcGuid;

use super::PluginInspection;

/// A collection-level error that prevents construction of a complete plugin
/// load order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PluginDependencyPlanError {
    /// Two inspected identities disagree about the GUID/name mapping.
    IdentityMappingConflict {
        /// GUID of the first conflicting identity.
        first_id: NcGuid,
        /// Qualified name of the first conflicting identity.
        first_name: String,
        /// GUID of the second conflicting identity.
        second_id: NcGuid,
        /// Qualified name of the second conflicting identity.
        second_name: String,
    },
    /// Two inspected artifacts claim the same stable plugin identity.
    DuplicatePluginId {
        /// Plugin GUID claimed by more than one artifact.
        plugin_id: NcGuid,
    },
    /// A declared hard dependency is absent from the inspected artifact set.
    MissingDependency {
        /// Plugin whose dependency cannot be satisfied.
        plugin_id: NcGuid,
        /// Required plugin GUID absent from the input set.
        dependency_id: NcGuid,
    },
    /// The remaining plugins cannot load because of dependency cycles.
    DependencyCycle {
        /// Sorted plugin GUIDs participating in, or blocked by, the cycles.
        plugin_ids: Vec<NcGuid>,
    },
}

impl fmt::Display for PluginDependencyPlanError {
    /// Formats identity, missing-edge, duplicate, or cycle detail for tooling.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IdentityMappingConflict {
                first_id,
                first_name,
                second_id,
                second_name,
            } => write!(f, "identity mapping conflict: {first_id} is `{first_name}`, but {second_id} is `{second_name}`"),
            Self::DuplicatePluginId { plugin_id } => {
                write!(f, "multiple artifacts claim plugin {plugin_id}")
            }
            Self::MissingDependency { plugin_id, dependency_id } => write!(f, "plugin {plugin_id} requires missing plugin {dependency_id}"),
            Self::DependencyCycle { plugin_ids } => {
                write!(f, "plugins blocked by dependency cycles:")?;
                for plugin_id in plugin_ids {
                    write!(f, " {plugin_id}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for PluginDependencyPlanError {}

/// Returns input indices in deterministic dependency-first load order.
///
/// This function never loads plugins. All hard dependencies must be present in
/// `plugins`; duplicate identities, missing dependencies, and cycles are
/// rejected. It also rejects a GUID associated with multiple
/// qualified names or one qualified name associated with multiple GUIDs among
/// the selected plugins. Independent nodes are ordered
/// by GUID field value so filesystem enumeration order cannot affect the result.
pub fn plan_plugin_load_order(plugins: &[&PluginInspection]) -> Result<Vec<usize>, PluginDependencyPlanError> {
    validate_identity_mappings(plugins)?;
    let mut by_id = HashMap::with_capacity(plugins.len());
    for (index, plugin) in plugins.iter().enumerate() {
        if by_id.insert(plugin.plugin_id, index).is_some() {
            return Err(PluginDependencyPlanError::DuplicatePluginId { plugin_id: plugin.plugin_id });
        }
    }

    let mut indegree = vec![0usize; plugins.len()];
    let mut dependents = vec![Vec::new(); plugins.len()];
    let mut indices: Vec<_> = (0..plugins.len()).collect();
    indices.sort_by_key(|&index| guid_key(plugins[index].plugin_id));
    for &index in &indices {
        let plugin = plugins[index];
        for dependency_id in &plugin.dependencies {
            let Some(&dependency_index) = by_id.get(dependency_id) else {
                return Err(PluginDependencyPlanError::MissingDependency {
                    plugin_id: plugin.plugin_id,
                    dependency_id: *dependency_id,
                });
            };
            indegree[index] += 1;
            dependents[dependency_index].push(index);
        }
    }

    let mut ready: BTreeSet<_> = indegree
        .iter()
        .enumerate()
        .filter(|&(_, &degree)| degree == 0)
        .map(|(index, _)| (guid_key(plugins[index].plugin_id), index))
        .collect();
    let mut ordered = Vec::with_capacity(plugins.len());
    while let Some((_, index)) = ready.pop_first() {
        ordered.push(index);
        for &dependent in &dependents[index] {
            indegree[dependent] -= 1;
            if indegree[dependent] == 0 {
                ready.insert((guid_key(plugins[dependent].plugin_id), dependent));
            }
        }
    }

    if ordered.len() != plugins.len() {
        let plugin_ids = indices
            .into_iter()
            .filter(|&index| indegree[index] != 0)
            .map(|index| plugins[index].plugin_id)
            .collect();
        return Err(PluginDependencyPlanError::DependencyCycle { plugin_ids });
    }

    Ok(ordered)
}

/// Enforces a one-to-one mapping and reports the first conflicting input pair.
fn validate_identity_mappings(plugins: &[&PluginInspection]) -> Result<(), PluginDependencyPlanError> {
    for (index, first) in plugins.iter().enumerate() {
        for second in &plugins[index + 1..] {
            if (first.plugin_id == second.plugin_id) != (first.qualified_name == second.qualified_name) {
                return Err(PluginDependencyPlanError::IdentityMappingConflict {
                    first_id: first.plugin_id,
                    first_name: first.qualified_name.clone(),
                    second_id: second.plugin_id,
                    second_name: second.qualified_name.clone(),
                });
            }
        }
    }
    Ok(())
}

/// Converts a GUID into an orderable field tuple for deterministic tie-breaking.
fn guid_key(guid: NcGuid) -> (u32, u16, u16, [u8; 8]) {
    (guid.data1, guid.data2, guid.data3, guid.data4)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loader::FactoryInspection;

    fn plugin(id: u32, dependencies: &[u32]) -> PluginInspection {
        PluginInspection {
            abi_version: neocogi_com::NC_COM_ABI_VERSION,
            plugin_id: guid(id),
            qualified_name: format!("nc.tests.plugin{id}"),
            plugin_version: "1.0.0".to_string(),
            dependencies: dependencies.iter().copied().map(guid).collect(),
            factory: FactoryInspection {
                root_factory_id: guid(99),
                root_factory_signature: [1; 32],
            },
        }
    }

    fn guid(value: u32) -> NcGuid {
        NcGuid::from_fields(value, 0, 0, [0; 8])
    }

    #[test]
    fn orders_dependencies_before_dependents_deterministically() {
        let plugins = [plugin(3, &[2]), plugin(2, &[1]), plugin(4, &[]), plugin(1, &[])];
        assert_eq!(plan_plugin_load_order(&plugins.each_ref()).unwrap(), vec![3, 1, 0, 2]);
    }

    #[test]
    fn rejects_missing_dependencies() {
        assert_eq!(
            plan_plugin_load_order(&[&plugin(2, &[1, 7]), &plugin(1, &[6, 5])]),
            Err(PluginDependencyPlanError::MissingDependency {
                plugin_id: guid(1),
                dependency_id: guid(6),
            })
        );
    }

    #[test]
    fn duplicate_ids_precede_missing_dependencies() {
        let plugins = [plugin(1, &[3]), plugin(2, &[]), plugin(2, &[]), plugin(1, &[])];
        assert_eq!(
            plan_plugin_load_order(&plugins.each_ref()),
            Err(PluginDependencyPlanError::DuplicatePluginId { plugin_id: guid(2) })
        );
    }

    /// Remainder includes a downstream dependent, while an independent plugin was ordered.
    #[test]
    fn reports_plugins_blocked_by_cycles() {
        let plugins = [plugin(3, &[1]), plugin(2, &[1]), plugin(4, &[]), plugin(1, &[2])];
        let error = plan_plugin_load_order(&plugins.each_ref()).unwrap_err();
        let blocked = [guid(1), guid(2), guid(3)];
        assert_eq!(error, PluginDependencyPlanError::DependencyCycle { plugin_ids: blocked.to_vec() });
        assert_eq!(
            error.to_string(),
            format!("plugins blocked by dependency cycles: {} {} {}", blocked[0], blocked[1], blocked[2])
        );
    }

    #[test]
    fn rejects_guid_name_mapping_conflicts() {
        let first = plugin(1, &[]);
        let mut second = plugin(1, &[]);
        second.qualified_name = "nc.tests.different".to_string();
        let third = plugin(2, &[]);
        let mut fourth = plugin(2, &[]);
        fourth.qualified_name = "nc.tests.other".to_string();

        // The first conflict starts at index zero, even though a conflict
        // starting at index one would be detected earlier in a single scan.
        assert_eq!(
            plan_plugin_load_order(&[&first, &third, &fourth, &second]),
            Err(PluginDependencyPlanError::IdentityMappingConflict {
                first_id: guid(1),
                first_name: "nc.tests.plugin1".to_string(),
                second_id: guid(1),
                second_name: "nc.tests.different".to_string(),
            })
        );
    }

    /// Independent plugins may carry different revisions until a typed connection is requested.
    #[test]
    fn permits_disconnected_factory_contract_revisions() {
        let first = plugin(1, &[]);
        let mut second = plugin(2, &[]);
        second.factory.root_factory_signature = [2; 32];
        assert_eq!(plan_plugin_load_order(&[&second, &first]).unwrap(), vec![1, 0]);
    }
}
