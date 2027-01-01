//! Surface groups of a mesh file whose name the case gives to a set of its own (F-1770, ADR 1826 D18): the case wins.

use super::{shell_sections, sorted_names, SolidCase, SolidSetup};
use serde_json::{Map, Value};

impl SolidCase {
    /// Whether the case makes a set `name`: a node set, or that of a rigid element set.
    pub(super) fn has_own_set(&self, name: &str) -> bool {
        let of = |table: &str, name: &str| sorted_names(&self.raw[table]).iter().any(|n| n == name);
        of("node_sets", name) || name.strip_prefix("rigid_sets.").is_some_and(|n| of("rigid_sets", n))
    }
}

/// One line in the `warnings` of a report for each group left out; nothing without one.
pub(super) fn add_to_report(report: &mut Map<String, Value>, setup: &SolidSetup) {
    for n in &setup.groups_left_out {
        let m = format!("the mesh file has a surface group '{n}' too; '{n}' is the node set of the case here");
        shell_sections::warn(report, m);
    }
}
