//! F-1787 (ADR 1843): the table `[half_section]` of the solid case file: the meshes of the case are flat half sections of
//! bodies of revolution, and every number of the run is that of the full 360 degrees.
//!
//! The table is taken out of the parsed file before the others and checked by a schema of its own
//! ([`half_section_schema`]). A case without it takes every path it took before. The refusals are a list of what goes with
//! the table ([`ALLOWED`]), so that a table that comes later is refused until someone has looked at it.

use super::*;
use rcfd_fem::half_section::{FlatMesh, HalfSection, LAYER_DEGREES};

/// What the report says beside forces, reactions and heats.
pub(super) const TURN: &str = "full 360 degrees";

/// The tables that go with a half section, each with the keys that do; an empty list for those whose own checks are below
/// or that have no key that speaks of a direction.
const ALLOWED: [(&str, &[&str]); 15] = [
    ("analysis", &["type"]),
    ("bodies", &["*.file"]),
    ("constraints", &["*.set", "*.components", "*.value"]),
    (
        "contact_solver",
        &[
            "steps",
            "stages",
            "tolerance",
            "search_distance",
            "max_iterations",
            "sliding",
        ],
    ),
    (
        "contacts",
        &["*.surfaces", "*.interference", "*.gap", "*.penalty", "*.friction"],
    ),
    ("half_section", &[]),
    ("loads", &[]),
    (
        "materials",
        &[
            "*.element_set",
            "*.youngs_modulus",
            "*.poisson_ratio",
            "*.density",
            "*.expansion",
            "*.kind",
        ],
    ),
    ("mesh", &["source", "file"]),
    ("node_sets", &[]),
    ("output", &[]),
    (
        "temperature",
        &["reference", "uniform", "file", "boundaries", "contacts", "materials"],
    ),
    ("ties", &["*.surfaces", "*.method", "*.tolerance"]),
    ("title", &[]),
    ("yielding", &[]),
];

/// The schema of `[half_section]`, as the table `half_section` of an object.
pub fn half_section_schema() -> Schema {
    let table = Schema::object()
        .doc(
            "The meshes are flat half sections of bodies of revolution: x is the distance from the axis, and forces, \
             reactions and heat are those of the full 360 degrees (F-1787, ADR 1843)",
        )
        .field(
            "axis",
            Schema::enumeration("y", &["y", "z"])
                .doc("The axis of revolution, at x = 0; the section lies in the plane of x and this axis (required)"),
        )
        .optional();
    Schema::object()
        .doc("The half section of a solid case file (F-1787, ADR 1843)")
        .field("half_section", table.hash_omit_default().write_omit_default())
}

/// The parsed file without `[half_section]` and that table alone; `(None, None)` without it.
pub(super) fn split(raw: &Value) -> (Option<Value>, Option<Value>) {
    let Some(v) = raw.get("half_section") else {
        return (None, None);
    };
    let mut main = raw.clone();
    if let Some(m) = main.as_object_mut() {
        m.remove("half_section");
    }
    (Some(main), Some(json!({ "half_section": v })))
}

/// The layer of the half section of `model`.
pub(super) fn of(model: &SolidModel) -> Option<&HalfSection> {
    model.mesh().half_section()
}

impl SolidCase {
    /// The axis of `[half_section]`, 1 for y and 2 for z; `None` without the table.
    pub(super) fn section_axis(&self) -> Option<usize> {
        let v = self.half_section.as_ref()?;
        Some(if str_at(v, "axis") == "z" { 2 } else { 1 })
    }

    /// The refusals of the table (ADR 1843, "Refused by name").
    pub(super) fn half_section_errors(&self) -> Vec<Diagnostic> {
        let Some(axis) = self.section_axis() else {
            return Vec::new();
        };
        let t = &self.text;
        let mut out = Vec::new();
        if !self.given("half_section.axis") {
            out.push(diag(t, "half_section.axis", "required: \"y\" or \"z\""));
        }
        let name = ["x", "y", "z"][axis];
        for table in sorted_names(&self.raw) {
            let Some((_, keys)) = ALLOWED.iter().find(|(k, _)| *k == table) else {
                out.push(bodies::at_table(t, &table, "does not apply with [half_section]"));
                continue;
            };
            if keys.is_empty() {
                continue;
            }
            let v = &self.raw[&table];
            for first in sorted_names(v) {
                if keys.contains(&first.as_str()) {
                    continue;
                }
                let of_entry: Vec<&str> = keys.iter().filter_map(|k| k.strip_prefix("*.")).collect();
                let path = format!("{table}.{first}");
                if of_entry.is_empty() {
                    out.push(diag(t, &path, "does not apply with [half_section]"));
                    continue;
                }
                for key in sorted_names(&v[&first])
                    .iter()
                    .filter(|k| !of_entry.contains(&k.as_str()))
                {
                    out.push(diag(t, &format!("{path}.{key}"), "does not apply with [half_section]"));
                }
            }
        }
        for path in self.gap_texts.keys() {
            out.push(diag(
                t,
                path,
                "an expression does not apply with [half_section]: give a number",
            ));
        }
        let d = self.data();
        if self.given("analysis.type") && str_at(&d["analysis"], "type") != "static" {
            let m = "does not apply with [half_section]: a mode need not be round";
            out.push(diag(t, "analysis.type", m));
        }
        if self.given("mesh") && str_at(&d["mesh"], "source") != "file" {
            let m = "required with [half_section]: \"file\", a flat Gmsh .msh file";
            out.push(diag(t, "mesh.source", m));
        }
        for n in sorted_names(&d["materials"]) {
            if str_at(&d["materials"][&n], "kind") == "hyperelastic" {
                let m = "\"hyperelastic\" does not apply with [half_section]";
                out.push(diag(t, &format!("materials.{n}.kind"), m));
            }
        }
        for n in sorted_names(&d["constraints"]) {
            let other = strings(&d["constraints"][&n], "components");
            let other = other.iter().find(|c| *c != "x" && *c != name);
            if let Some(c) = other {
                let m = format!(
                    "'{c}' is the direction round the axis: nothing leaves the half section there, so the components are \
                     \"x\" (the radius) and \"{name}\""
                );
                out.push(diag(t, &format!("constraints.{n}.components"), m));
            }
        }
        for n in sorted_names(&d["loads"]) {
            let v = &d["loads"][&n];
            let kind = str_at(v, "kind");
            let along = |key: &str| {
                let x = floats(v, key);
                let off = (0..x.len().min(3)).any(|c| c != axis && x[c] != 0.0);
                off.then(|| {
                    let m = format!(
                        "{x:?} is not round: with [half_section] only the component along {name} may differ from 0 (a \
                         pressure acts along the radius)"
                    );
                    diag(t, &format!("loads.{n}.{key}"), m)
                })
            };
            match kind {
                "traction" => out.extend(along("traction")),
                surface_force::KIND => out.extend(along("force")),
                "gravity" => out.extend(along("acceleration")),
                "centrifugal" => {
                    for key in ["axis", "origin"] {
                        out.extend(along(key).map(|mut e| {
                            let m = format!("a body of revolution turns about its own axis {name} with [half_section]");
                            e.message = m;
                            e
                        }));
                    }
                }
                "nodal_force" => {
                    let m =
                        "\"nodal_force\" does not apply with [half_section]: give the total force on a surface with \
                             surface_force";
                    out.push(diag(t, &format!("loads.{n}.kind"), m));
                }
                _ => {}
            }
        }
        for n in sorted_names(&d["node_sets"]) {
            let v = &d["node_sets"][&n];
            let by = str_at(v, "by");
            if by == "box" || by == "surface" {
                continue;
            }
            let (o, a) = origin_and_axis(v);
            if (0..3).any(|c| c != axis && (o[c] != 0.0 || a[c] != 0.0)) {
                let m = format!("with [half_section] its axis is that of the body: {name}, through the origin");
                out.push(diag(t, &format!("node_sets.{n}.axis"), m));
            }
        }
        out
    }

    /// The layer of the flat meshes of the case; `None` without the table.
    pub(super) fn section_mesh(&self, d: &Value) -> Option<Result<SolidMesh, Diagnostic>> {
        let axis = self.section_axis()?;
        let t = &self.text;
        let names = self.body_names();
        let read = |key: &str, file: &str| {
            let path = self.base_dir.join(file);
            let flat = match path.extension().and_then(|e| e.to_str()) {
                Some(e) if e.eq_ignore_ascii_case("msh") => rcfd_io::gmsh_flat::read_file(&path),
                _ => {
                    let m = format!("'{file}': [half_section] reads a flat Gmsh .msh file");
                    return Err(diag(t, key, m));
                }
            };
            flat.map_err(|e| diag(t, key, format!("{}: {e}", path.display())))
        };
        let flat = || -> Result<FlatMesh, Diagnostic> {
            if names.is_empty() {
                return read("mesh.file", str_at(&d["mesh"], "file"));
            }
            let mut parts = Vec::with_capacity(names.len());
            for name in &names {
                let file = self.bodies.as_ref().map_or("", |b| str_at(&b["bodies"][name], "file"));
                let key = format!("bodies.{name}.file");
                let part = read(&key, file)?;
                // each alone first, so that a refusal names the body
                part.turned(axis, LAYER_DEGREES)
                    .map_err(|e| diag(t, &key, e.to_string()))?;
                parts.push((name.as_str(), part));
            }
            let mut whole = FlatMesh::assembled(&parts);
            whole
                .element_sets
                .insert("all".into(), (0..whole.n_elements()).collect());
            Ok(whole)
        };
        Some(flat().and_then(|f| {
            f.turned(axis, LAYER_DEGREES)
                .map_err(|e| diag(t, "half_section", e.to_string()))
        }))
    }
}

/// The reactions of a static result of a half section as those of whole rings on the section (ADR 1843 D8); any other
/// result as it is.
pub(super) fn whole_rings(model: &SolidModel, result: SolidResult) -> Result<SolidResult, FemError> {
    let (Some(half), Some(r)) = (of(model), result.reactions()) else {
        return Ok(result);
    };
    let mut r = r.to_vec();
    half.whole_rings(&mut r);
    result.with_reactions(r)
}

/// Adds the entry `half_section` of the report; nothing without the table.
pub(super) fn add_to_report(r: &mut Map<String, Value>, setup: &SolidSetup) {
    if let Some(half) = of(&setup.model) {
        let axis = ["x", "y", "z"][half.axis()];
        let across = ["xx", "yy", "zz"][half.across()];
        r.insert(
            "half_section".into(),
            json!({
                "axis": axis,
                "forces_and_heat_of": TURN,
                "force_vectors": format!("along {axis} alone: a radial force has no resultant over the full turn"),
                "stress_round_the_axis": across,
            }),
        );
    }
}
