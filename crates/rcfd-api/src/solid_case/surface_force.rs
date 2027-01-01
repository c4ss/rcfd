//! F-1619 (ADR 1700): the load `[loads.<name>] kind = "surface_force"` with `set` and `force`, the total force on a surface
//! set. It is the uniform traction `force / area`, the area being the sum of the nodal loads of a unit traction, so every
//! analysis sees an ordinary traction (D2).

use super::{diag, sorted_names, strings, Diagnostic, SolidCase, SolidSetup};
use rcfd_core::vec3::Vec3;
use rcfd_fem::loads::traction_forces;
use rcfd_fem::{Load, SolidMesh};
use serde_json::{json, Map, Value};

pub(super) const KIND: &str = "surface_force";

impl SolidCase {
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
            // with states every load has to be in one, whatever its kind (F-1628)
            let left_out = self.given("fatigue")
                && !self.fatigue_states()
                && !cases.iter().any(|k| strings(fatigue, k).contains(name));
            left_out.then_some("in neither case of [fatigue]: name it in mean_loads or alternating_loads")
        };
        sorted_names(&raw["loads"])
            .iter()
            .filter(|n| raw["loads"][*n]["kind"] == KIND)
            .filter_map(|n| why(n).map(|m| diag(&self.text, &format!("loads.{n}"), m)))
            .collect()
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
    let mut centre = [0, 1, 2].map(|c| {
        let moment: f64 = unit.iter().map(|f| f.force[0] * mesh.nodes()[f.node][c]).sum();
        moment / area
    });
    // ADR 1843 D8: with a half section the force and the area are those of the full turn
    let half = mesh.half_section();
    let whole = half.map_or(1.0, |h| h.factor());
    let (t, area) = (t.map(|c| c / whole), area * whole);
    let forces = of(t)?;
    let mut resultant = [0, 1, 2].map(|c| forces.iter().map(|f| f.force[c]).sum::<f64>());
    if let Some(h) = half {
        (centre, resultant) = (h.whole_force(centre), h.whole_force(resultant));
    }
    let mut entry = json!({"set": set, "area": area, "centre": centre, "traction": t, "resultant": resultant});
    if half.is_some() {
        entry["of"] = json!(super::half_section::TURN);
    }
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

    /// ADR 1700 I and amendment 3: a mesh refuses a flat element, so a face without area is one whose area underflows to 0.
    #[test]
    fn i_a_set_without_area_is_refused() {
        let mesh = hex_box([0.0; 3], [1.0, 1e-100, 1e-100], [1, 1, 1]).unwrap();
        let e = traction(&mesh, "xmin", [1.0, 0.0, 0.0]).unwrap_err();
        assert!(e.contains("'xmin' have the area 0e0 m^2"), "{e}");
        assert!(traction(&mesh, "ymin", [1.0, 0.0, 0.0]).is_ok());
    }
}
