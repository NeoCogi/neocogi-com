//! Deterministic planning for explicit hard plugin dependencies.
//!
//! Given already inspected artifacts, the planner validates one-to-one plugin
//! ID/name mappings, reports missing dependencies, and performs a stable
//! topological sort. GUID field order breaks ties, so permuting input artifacts
//! cannot change the dependency-first output or impose filesystem discovery policy.

use core::fmt;
use std::string::String;
use std::vec::Vec;

use neocogi_com::NcGuid;

use super::PluginInspection;
use super::dependencies::{DependencyMatrix, ReadyPlugins};

/// Maximum number of artifacts in a closed dependency plan, independent of a live host catalog.
pub const NC_COM_MAX_PLUGIN_PLAN_ARTIFACTS: usize = neocogi_com::NC_COM_MAX_PLUGINS;

/// A collection-level error that prevents construction of a complete plugin
/// load order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PluginDependencyPlanError {
    /// The plan exceeds the maximum number of input artifacts.
    TooManyPlugins {
        /// Number of artifacts supplied to the planner.
        count: usize,
    },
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
    /// Formats capacity, identity, or dependency errors for tooling.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyPlugins { count } => {
                write!(f, "cannot plan {count} plugins (maximum {NC_COM_MAX_PLUGIN_PLAN_ARTIFACTS})")
            }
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
/// At most [`NC_COM_MAX_PLUGIN_PLAN_ARTIFACTS`] input artifacts may be supplied.
/// The limit is checked before inspecting the supplied identities. This function
/// accepts caller-built descriptions. Each dependency GUID counts once per
/// plugin, and every distinct dependency must be in `plugins`.
/// Conflicting GUID/name mappings, duplicate identities, missing dependencies,
/// and cycles are rejected. Ready plugins are ordered by GUID field value.
pub fn plan_plugin_load_order(plugins: &[&PluginInspection]) -> Result<Vec<usize>, PluginDependencyPlanError> {
    if plugins.len() > NC_COM_MAX_PLUGIN_PLAN_ARTIFACTS {
        return Err(PluginDependencyPlanError::TooManyPlugins { count: plugins.len() });
    }

    let mut indices = [0; NC_COM_MAX_PLUGIN_PLAN_ARTIFACTS];
    let indices = &mut indices[..plugins.len()];
    for (index, slot) in indices.iter_mut().enumerate() {
        *slot = index;
    }
    sort_and_validate_identities(plugins, indices)?;

    // Dependency counts, dependents, and ready bits use GUID order. The sorted
    // indices map each GUID rank back to its original position in the input.
    let mut indegree = [0; NC_COM_MAX_PLUGIN_PLAN_ARTIFACTS];
    let mut edges = DependencyMatrix::new(plugins.len());
    let mut ready = ReadyPlugins::new();
    for (rank, degree) in indegree[..indices.len()].iter_mut().enumerate() {
        *degree = record_dependencies(plugins, indices, rank, &mut edges)?;
        if *degree == 0 {
            ready.insert(rank);
        }
    }

    let mut ordered = Vec::with_capacity(plugins.len());
    while let Some(rank) = ready.pop_first() {
        ordered.push(indices[rank]);
        for dependent in edges.dependents(rank) {
            indegree[dependent] -= 1;
            if indegree[dependent] == 0 {
                ready.insert(dependent);
            }
        }
    }

    if ordered.len() != plugins.len() {
        let plugin_ids = indices
            .iter()
            .enumerate()
            .filter(|&(rank, _)| indegree[rank] != 0)
            .map(|(_, &index)| plugins[index].plugin_id)
            .collect();
        return Err(PluginDependencyPlanError::DependencyCycle { plugin_ids });
    }

    Ok(ordered)
}

/// Records one reverse dependency per GUID and returns this plugin's indegree.
fn record_dependencies(
    plugins: &[&PluginInspection],
    indices: &[usize],
    rank: usize,
    edges: &mut DependencyMatrix,
) -> Result<usize, PluginDependencyPlanError> {
    let plugin = plugins[indices[rank]];
    let mut count = 0;
    for &dependency_id in &plugin.dependencies {
        let dependency_rank = indices
            .binary_search_by_key(&guid_key(dependency_id), |&index| guid_key(plugins[index].plugin_id))
            .map_err(|_| PluginDependencyPlanError::MissingDependency {
                plugin_id: plugin.plugin_id,
                dependency_id,
            })?;
        if edges.insert(dependency_rank, rank) {
            count += 1;
        }
    }
    Ok(count)
}

/// Sorts the input permutation first by name, then by GUID for graph lookup.
/// Conflicts precede duplicate IDs, and both diagnostics follow input order.
fn sort_and_validate_identities(plugins: &[&PluginInspection], indices: &mut [usize]) -> Result<(), PluginDependencyPlanError> {
    // Within each group, the first input and its first disagreement are the
    // earliest conflicting pair. Compare those pairs across both kinds of group.
    indices.sort_unstable_by_key(|&index| (plugins[index].qualified_name.as_str(), index));
    let mut conflict = indices
        .chunk_by(|&left, &right| plugins[left].qualified_name == plugins[right].qualified_name)
        .filter_map(|group| {
            let first = group[0];
            group[1..]
                .iter()
                .copied()
                .find(|&second| plugins[first].plugin_id != plugins[second].plugin_id)
                .map(|second| (first, second))
        })
        .min();

    indices.sort_unstable_by_key(|&index| (guid_key(plugins[index].plugin_id), index));
    let mut duplicate = None::<usize>;
    for group in indices.chunk_by(|&left, &right| plugins[left].plugin_id == plugins[right].plugin_id) {
        if let [first, second, ..] = *group {
            duplicate = Some(duplicate.map_or(second, |previous| previous.min(second)));
            if let Some(other) = group[1..]
                .iter()
                .copied()
                .find(|&other| plugins[first].qualified_name != plugins[other].qualified_name)
            {
                let pair = (first, other);
                conflict = Some(conflict.map_or(pair, |previous| previous.min(pair)));
            }
        }
    }

    if let Some((first, second)) = conflict {
        return Err(PluginDependencyPlanError::IdentityMappingConflict {
            first_id: plugins[first].plugin_id,
            first_name: plugins[first].qualified_name.clone(),
            second_id: plugins[second].plugin_id,
            second_name: plugins[second].qualified_name.clone(),
        });
    }
    if let Some(second) = duplicate {
        return Err(PluginDependencyPlanError::DuplicatePluginId { plugin_id: plugins[second].plugin_id });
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
    fn repeated_prerequisites_use_one_dependent_entry() {
        let dependency = plugin(1, &[]);
        for copies in [1, 2, NC_COM_MAX_PLUGIN_PLAN_ARTIFACTS + 1] {
            let dependent = plugin(2, &vec![1; copies]);
            let plugins = [&dependent, &dependency];
            let mut edges = DependencyMatrix::new(plugins.len());
            assert_eq!(record_dependencies(&plugins, &[1, 0], 1, &mut edges), Ok(1));
            assert!(edges.dependents(0).eq([1]));
            assert!(edges.dependents(1).next().is_none());
            assert_eq!(plan_plugin_load_order(&plugins), Ok(vec![1, 0]));
        }
    }

    /// A synthetic inspection can refer to itself, even though admitted
    /// native descriptors cannot. Repeating the edge must still block the plugin.
    #[test]
    fn empty_plan_and_repeated_self_cycle() {
        assert_eq!(plan_plugin_load_order(&[]), Ok(Vec::new()));
        assert_eq!(
            plan_plugin_load_order(&[&plugin(1, &[1, 1])]),
            Err(PluginDependencyPlanError::DependencyCycle { plugin_ids: vec![guid(1)] })
        );
    }

    /// Each plugin first requires every smaller GUID, then every other GUID.
    /// Use a smaller graph under the interpreter to bound quadratic work.
    #[test]
    fn dense_plans_order_every_rank_or_report_the_entire_blocked_set() {
        let max = NC_COM_MAX_PLUGIN_PLAN_ARTIFACTS as u32;
        let count = if cfg!(miri) { max.min(65) } else { max };
        let mut plugins: Vec<_> = (1..=count).rev().map(|id| plugin(id, &(1..id).collect::<Vec<_>>())).collect();
        let order = plan_plugin_load_order(&plugins.iter().collect::<Vec<_>>()).unwrap();
        assert!(order.into_iter().eq((0..plugins.len()).rev()));

        for plugin in &mut plugins {
            plugin.dependencies.extend((plugin.plugin_id.data1 + 1..=count).map(guid));
        }
        assert_eq!(
            plan_plugin_load_order(&plugins.iter().collect::<Vec<_>>()),
            Err(PluginDependencyPlanError::DependencyCycle {
                plugin_ids: (1..=count).map(guid).collect(),
            })
        );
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
        let plugins = [plugin(3, &[1, 1]), plugin(2, &[1]), plugin(4, &[]), plugin(1, &[2, 2])];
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

    #[test]
    fn name_conflicts_precede_duplicates_and_missing_dependencies() {
        let first = plugin(1, &[99]);
        let duplicate = plugin(1, &[]);
        let mut same_name = plugin(2, &[]);
        same_name.qualified_name.clone_from(&first.qualified_name);
        let mut same_guid = plugin(1, &[]);
        same_guid.qualified_name = "nc.tests.other".to_string();

        assert_eq!(
            plan_plugin_load_order(&[&first, &duplicate, &same_name, &same_guid]),
            Err(PluginDependencyPlanError::IdentityMappingConflict {
                first_id: guid(1),
                first_name: first.qualified_name.clone(),
                second_id: guid(2),
                second_name: first.qualified_name.clone(),
            })
        );
    }

    /// The planner, catalog, descriptor and SDK snapshot use one numeric limit.
    #[test]
    fn plugin_limits_share_one_bound() {
        let limit = neocogi_com::NC_COM_MAX_PLUGINS;
        assert_eq!(NC_COM_MAX_PLUGIN_PLAN_ARTIFACTS, limit);
        assert_eq!(neocogi_com::NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS, limit);
        assert_eq!(neocogi_com::NC_COM_MAX_PLUGIN_DEPENDENCIES, limit);
        assert_eq!(neocogi_com_sdk::NC_COM_RUNTIME_MAX_ENUMERATION_ITEMS, limit);
    }

    #[test]
    fn plans_at_capacity_and_rejects_the_next_input() {
        let max = NC_COM_MAX_PLUGIN_PLAN_ARTIFACTS;
        let mut plugins: Vec<_> = (0..max as u32).rev().map(|id| plugin(id, &[])).collect();
        // The greatest GUID unlocks the lowest GUID, which makes every other
        // plugin ready. Those plugins must then be ordered across all words.
        plugins.last_mut().unwrap().dependencies.push(guid((max - 1) as u32));
        for plugin in &mut plugins[1..max - 1] {
            plugin.dependencies.push(guid(0));
        }
        let mut input: Vec<_> = plugins.iter().collect();
        let expected: Vec<_> = [0, max - 1].into_iter().chain((1..max - 1).rev()).collect();
        assert_eq!(plan_plugin_load_order(&input).unwrap(), expected);

        // Capacity is checked first, even if the extra artifact is a duplicate.
        input.push(&plugins[0]);
        assert_eq!(
            plan_plugin_load_order(&input),
            Err(PluginDependencyPlanError::TooManyPlugins { count: max + 1 })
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
