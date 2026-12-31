//! F-1614 (ADR 1697): `[preloads.<name>]` of the solid case file, a section of a body pulled together by a force and then
//! locked while the loads of the case act. The table is one of those of [`super::bodies`], which calls this module;
//! the section and the two solves are those of [`rcfd_fem::preload`].

use super::bodies::at_table;
use super::*;
use rcfd_fem::preload::{Preload, Section, SectionState};

/// A preload of a built case.
#[derive(Debug, Clone, PartialEq)]
pub struct PreloadSetup {
    /// The name of its table.
    pub name: String,
    /// The section and the force.
    pub preload: Preload,
    /// What the solves found; `None` before them.
    pub(super) state: Option<SectionState>,
}

/// The schema of one `[preloads.<name>]`.
pub(super) fn preload_schema() -> Schema {
    Schema::object()
        .doc("A section through a body, tightened to a force and then locked while the loads of the case act")
        .field(
            "element_set",
            Schema::string("").doc("The element set of the body that is cut (required)"),
        )
        .field("origin", len3().doc("A point of the plane of the section (3 lengths)"))
        .field(
            "normal",
            Schema::list(Schema::float(0.0)).doc("The normal of the plane, along the pull (3 numbers)"),
        )
        .field(
            "surface",
            Schema::string("").doc("In the place of a plane: a surface set between elements of the body"),
        )
        .field(
            "force",
            Schema::float(0.0)
                .dim(Dimension::FORCE)
                .doc("The pull in the body after tightening, above 0 (required)"),
        )
}

impl SolidCase {
    /// The refusals of the keys of `tables`, the value of `[preloads]`.
    pub(super) fn preload_errors(&self, tables: &Value) -> Vec<Diagnostic> {
        let t = &self.text;
        let mut out = Vec::new();
        if self.given("preloads") && sorted_names(tables).is_empty() {
            out.push(at_table(t, "preloads", "required: at least one [preloads.<name>]"));
        }
        for name in sorted_names(tables) {
            let v = &tables[&name];
            let at = |k: &str| format!("preloads.{name}.{k}");
            if str_at(v, "element_set").is_empty() {
                out.push(diag(
                    t,
                    &at("element_set"),
                    "required: the element set of the body that is cut",
                ));
            }
            let force = f64_at(v, "force");
            if !(force > 0.0 && force.is_finite()) {
                out.push(diag(t, &at("force"), format!("{force}: required, and above 0")));
            }
            let plane = ["origin", "normal"].map(|k| self.given(&at(k)));
            if self.given(&at("surface")) {
                if plane != [false, false] {
                    out.push(diag(
                        t,
                        &at("surface"),
                        "one of: a surface, or origin and normal of a plane",
                    ));
                }
                continue;
            }
            if plane == [false, false] {
                let m = "required: origin and normal of a plane, or a surface between elements of the body";
                out.push(diag(t, &format!("preloads.{name}"), m));
                continue;
            }
            for k in ["origin", "normal"] {
                let x = floats(v, k);
                if x.len() != 3 {
                    out.push(diag(t, &at(k), format!("expected 3 values, got {}", x.len())));
                } else if k == "normal" && x.iter().all(|&c| c == 0.0) {
                    out.push(diag(t, &at(k), "it has no length"));
                }
            }
        }
        out
    }

    /// The sections of `tables` on `mesh`.
    pub(super) fn preload_sections(
        &self,
        tables: &Value,
        mesh: &SolidMesh,
    ) -> Result<Vec<PreloadSetup>, Vec<Diagnostic>> {
        let mut out = Vec::new();
        let mut errs = Vec::new();
        for name in sorted_names(tables) {
            let v = &tables[&name];
            let set = str_at(v, "element_set");
            let surface = str_at(v, "surface");
            let at = |k: &str| format!("preloads.{name}.{k}");
            let list = |names: Vec<&str>| names.join(", ");
            if mesh.element_set(set).is_none() {
                let known = list(mesh.element_set_names().collect());
                let m = format!("element set '{set}' does not exist (element sets: {known})");
                errs.push(diag(&self.text, &at("element_set"), m));
                continue;
            }
            let (key, section) = if self.given(&at("surface")) {
                if mesh.surface_set(surface).is_none() {
                    let known = list(mesh.surface_set_names().collect());
                    let m = format!("surface set '{surface}' does not exist (surface sets: {known})");
                    errs.push(diag(&self.text, &at("surface"), m));
                    continue;
                }
                ("surface", Section::surface(mesh, set, surface))
            } else {
                let [origin, normal] = ["origin", "normal"].map(|k| vec3_of(&floats(v, k)));
                ("origin", Section::plane(mesh, set, origin, normal))
            };
            match section {
                Ok(section) => out.push(PreloadSetup {
                    name: name.clone(),
                    preload: Preload {
                        section,
                        force: f64_at(v, "force"),
                    },
                    state: None,
                }),
                Err(e) => errs.push(diag(&self.text, &at(key), e.to_string())),
            }
        }
        if errs.is_empty() {
            Ok(out)
        } else {
            Err(errs)
        }
    }
}

/// The entry `preloads` of the report, with `states` as the states of the sections; none before the solves.
pub(super) fn report(preloads: &[PreloadSetup], states: &[SectionState]) -> Value {
    let mut out = Map::new();
    for (k, p) in preloads.iter().enumerate() {
        let (s, state) = (&p.preload.section, states.get(k));
        out.insert(
            p.name.clone(),
            json!({
                "preload": state.map(|x| x.preload),
                "force": state.map(|x| x.force),
                "shortening": state.map(|x| x.shortening),
                "faces": s.faces(),
                "area": s.area(),
            }),
        );
    }
    Value::Object(out)
}
