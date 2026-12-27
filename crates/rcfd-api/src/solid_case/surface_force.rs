//! F-1619 (ADR 1700): the load `[loads.<name>] kind = "surface_force"` with `set` and `force`, the total force on a surface
//! set. It is the uniform traction `force / area`, the area being the sum of the nodal loads of a unit traction, so every
//! analysis sees an ordinary traction (D2). The kind is read from the raw file (D9): to the schema the load is a `traction`
//! with `force`.

use super::{diag, sorted_names, str_at, strings, Diagnostic, SolidCase, SolidSetup};
use rcfd_core::vec3::Vec3;
use rcfd_fem::loads::traction_forces;
use rcfd_fem::{Load, SolidMesh};
use serde_json::{json, Map, Value};

pub(super) const KIND: &str = "surface_force";

/// The tables with every load of this kind as a traction; `None` without one.
pub(super) fn as_traction(main: &Value) -> Option<Value> {
    with_kind(main, main, "traction")
}

/// `tables` with the kind `kind` in the loads that `raw` gives as [`KIND`]; `None` without one.
fn with_kind(tables: &Value, raw: &Value, kind: &str) -> Option<Value> {
    let of_kind = |n: &String| raw["loads"][n]["kind"] == KIND;
    let names: Vec<String> = sorted_names(&raw["loads"]).into_iter().filter(of_kind).collect();
    if names.is_empty() {
        return None;
    }
    let mut out = tables.clone();
    for n in names {
        out["loads"][&n]["kind"] = json!(kind);
    }
    Some(out)
}

impl SolidCase {
    /// The settings with the defaults filled in, each load with the kind that the file gives it.
    pub fn settings(&self) -> Value {
        let d = self.data();
        with_kind(&d, &self.raw, KIND).unwrap_or(d)
    }

    /// The analyses that would leave a load out without a word refuse this kind (D5, amendment 1).
    pub(super) fn surface_force_errors(&self) -> Vec<Diagnostic> {
        let (raw, fatigue) = (&self.raw, &self.raw["fatigue"]);
        let why = |name: &String| {
            if raw["analysis"]["type"] == "modal" || self.given("cyclic_modal") {
                return Some(
                    "does not apply: this analysis takes no loads ([prestressed_modal] has the modes under them)",
                );
            }
            let cases = ["mean_loads", "alternating_loads"];
            let left_out = self.given("fatigue") && !cases.iter().any(|k| strings(fatigue, k).contains(name));
            left_out.then_some("in neither case of [fatigue]: name it in mean_loads or alternating_loads")
        };
        sorted_names(&raw["loads"])
            .iter()
            .filter(|n| raw["loads"][*n]["kind"] == KIND)
            .filter_map(|n| why(n).map(|m| diag(&self.text, &format!("loads.{n}"), m)))
            .collect()
    }

    /// The kind of a load: the file's, for a kind the schema does not know.
    pub(super) fn load_kind<'a>(&self, name: &str, load: &'a Value) -> &'a str {
        if self.raw["loads"][name]["kind"] == KIND {
            KIND
        } else {
            str_at(load, "kind")
        }
    }
}

/// The traction that puts `force` on the set, and the report's entry of the load (D2, D3, D8).
pub(super) fn traction(mesh: &SolidMesh, set: &str, force: Vec3) -> Result<(Load, Value), String> {
    let of = |t: Vec3| traction_forces(mesh, set, t).map_err(|e| e.to_string());
    let unit = of([1.0, 0.0, 0.0])?;
    let area: f64 = unit.iter().map(|f| f.force[0]).sum();
    let t = force.map(|c| c / area);
    if !(area > 0.0 && area.is_finite() && t.iter().all(|c| c.is_finite())) {
        return Err(format!(
            "the faces of the surface set '{set}' have the area {area:e} m^2: a total force needs an area above 0"
        ));
    }
    let centre = [0, 1, 2].map(|c| {
        let moment: f64 = unit.iter().map(|f| f.force[0] * mesh.nodes()[f.node][c]).sum();
        moment / area
    });
    let forces = of(t)?;
    let resultant = [0, 1, 2].map(|c| forces.iter().map(|f| f.force[c]).sum::<f64>());
    let entry = json!({"set": set, "area": area, "centre": centre, "traction": t, "resultant": resultant});
    Ok((Load::traction(set, t), entry))
}

/// What the loads add to a report (D8); nothing without one.
pub(super) fn add_to_report(report: &mut Map<String, Value>, setup: &SolidSetup) {
    if let Some(v) = &setup.surface_forces {
        report.insert("surface_forces".into(), v.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rcfd_fem::builders::hex_box;

    /// ADR 1700 I: a face drawn out to a line has no area.
    #[test]
    fn i_a_set_without_area_is_refused() {
        let bar = hex_box([0.0; 3], [1.0; 3], [1, 1, 1]).unwrap();
        let line = |p: &Vec3| if p[0] > 0.5 { [p[0], 0.0, p[2]] } else { *p };
        let mut mesh = SolidMesh::new(bar.nodes().iter().map(line).collect()).unwrap();
        let block = &bar.blocks()[0];
        mesh.add_block(block.kind(), block.connectivity().to_vec()).unwrap();
        for s in ["xmin", "xmax"] {
            mesh.add_surface_set(s, bar.surface_set(s).unwrap().to_vec()).unwrap();
        }
        let e = traction(&mesh, "xmax", [1.0, 0.0, 0.0]).unwrap_err();
        assert!(e.contains("'xmax' have the area 0e0 m^2"), "{e}");
        assert!(traction(&mesh, "xmin", [1.0, 0.0, 0.0]).is_ok());
    }
}
