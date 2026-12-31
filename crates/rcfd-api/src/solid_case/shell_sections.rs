//! F-1040 (ADR 1288): `[shell_sections.<name>]` gives an element set of shells a thickness and a material, or a layup, with
//! an optional orientation reference (F-1038); `constraints.<name>.rotations` holds rotations of shell nodes at zero.
//!
//! The table is taken out of the parsed file and checked by a schema of its own ([`shell_sections_schema`], D1). With it a
//! `.msh` file is read by `rcfd_io::gmsh_solid` with the sets of the sections as its shell groups (D2); [`super::SolidCase`]
//! then sets the block properties and the materials by library calls (D3). A case without the table takes every path it
//! took before. F-1041 (ADR 1293): the ply results of a layup and `loads.<name>.torque_free` are in [`ply_results`].

use super::{diag, f64_at, floats, line_of, sorted_names, str_at, strings, vec3_of, Diagnostic, SolidCase, SolidSetup};
use rcfd_core::settings::Schema;
use rcfd_core::units::Dimension;
use rcfd_fem::laminate::single_isotropic;
use rcfd_fem::recover::von_mises;
use rcfd_fem::shell::check_shell_model;
use rcfd_fem::{BlockProperty, Constraint, ElementKind, FemError, Material, Ply, SolidMesh, SolidModel, SolidResult};
use rcfd_io::gmsh_solid::{read_file, read_file_with_prisms, SolidImportOptions};
use rcfd_io::vtk::FeArray;
use rcfd_post::solid_output::{shell_vtu_string_with, solid_vtu_string};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;
use std::path::Path;

pub(super) mod ply_results;

const TABLE: &str = "shell_sections";

/// The material tables a section can name.
const MATERIALS: [&str; 2] = ["materials", "orthotropic_materials"];

/// The tables of the file that do not run with shells from a file, and why (D6).
const REFUSED_TABLES: [(&str, &str); 13] = [
    ("harmonic", DYNAMIC),
    ("transient", DYNAMIC),
    ("direct_harmonic", DYNAMIC),
    ("radiated_sound", DYNAMIC),
    ("fatigue", DYNAMIC),
    (
        "random_vibration",
        "the random response of shells from a case file is F-983",
    ),
    ("load_only", UNCHECKED),
    ("nonlinear", UNCHECKED),
    ("time_stepping", UNCHECKED),
    ("cyclic", UNCHECKED),
    ("cyclic_modal", UNCHECKED),
    ("reduction", UNCHECKED),
    ("superelements", UNCHECKED),
];
const DYNAMIC: &str = "shells on the linear dynamic and harmonic analyses from a case file are F-982";
const UNCHECKED: &str = "it is not checked with shells (ADR 1288)";

/// The schema of `[shell_sections.<name>]` (D1), as the table `shell_sections` of an object.
pub fn shell_sections_schema() -> Schema {
    let thickness = |doc: &str| Schema::float(0.0).dim(Dimension::LENGTH).doc(doc);
    let ply = Schema::object()
        .doc("One ply of a layup; every key is required")
        .field("material", Schema::string("").doc("The material of the ply, by name"))
        .field("thickness", thickness("The thickness of the ply, positive"))
        .field(
            "angle",
            Schema::float(0.0).doc("The angle of the ply's first material axis about the normal, degrees"),
        );
    let entry = Schema::object()
        .doc("The section of an element set of shells (F-1040, ADR 1288)")
        .field(
            "element_set",
            Schema::string("").doc("The element set; a physical surface group of a .msh file (required)"),
        )
        .field(
            "thickness",
            thickness("The thickness of a homogeneous section, with material"),
        )
        .field(
            "material",
            Schema::string("").doc("The isotropic elastic material of a homogeneous section, by name"),
        )
        .field(
            "plies",
            Schema::list(ply).doc("The plies of a layup, bottom (-normal side) first; in the place of thickness"),
        )
        .field(
            "orientation",
            Schema::list(Schema::float(0.0))
                .doc("The reference the ply angles are measured from, projected on each facet (3 numbers)"),
        )
        .field(
            "ply_stresses",
            Schema::boolean(false).doc("Writes the stresses of every ply in its material axes (F-1041, ADR 1293)"),
        )
        .field(
            "criteria",
            Schema::list(Schema::string(""))
                .doc("The failure criteria: max_stress, tsai_hill, tsai_wu; without the key all, for the plies with strengths"),
        )
        .field(
            "vtu_plies",
            Schema::list(Schema::int(0))
                .doc("The plies with arrays of their own in the .vtu, 1 the bottom; without the key the first 16"),
        );
    let strength = |doc: &str| Schema::float(0.0).dim(Dimension::PRESSURE).doc(doc);
    let strengths = Schema::object()
        .doc("The strengths of a ply material in its axes, all five, positive (F-1041, ADR 1293)")
        .field("xt", strength("Tension along the first material axis"))
        .field(
            "xc",
            strength("Compression along the first material axis, as a magnitude"),
        )
        .field("yt", strength("Tension along the second material axis"))
        .field(
            "yc",
            strength("Compression along the second material axis, as a magnitude"),
        )
        .field("s", strength("In-plane shear"));
    let material = || Schema::named(Schema::object().field("strengths", strengths.clone()));
    let torque_free = Schema::boolean(false).doc(
        "kind = centrifugal: adds the force of the first mass moment of a layup, which frees the load of a torque",
    );
    Schema::object()
        .doc("The shell sections of a solid case file (F-1040, ADR 1288)")
        .field(
            TABLE,
            Schema::named(entry).doc("The thickness and material, or the layup, of element sets of shells"),
        )
        .field("materials", material())
        .field("orthotropic_materials", material())
        .field(
            "loads",
            Schema::named(Schema::object().field("torque_free", torque_free)),
        )
}

/// The keys of other tables that belong to the layups and are taken out with the sections (ADR 1293 D1).
const LAYUP_KEYS: [(&str, &str); 3] = [
    ("materials", "strengths"),
    ("orthotropic_materials", "strengths"),
    ("loads", "torque_free"),
];

/// The parsed file without `[shell_sections]`, `constraints.<name>.rotations` and [`LAYUP_KEYS`], and an object with the table
/// and these keys at their places; each `None` where the file has nothing to take out.
pub(super) fn split(raw: &Value) -> (Option<Value>, Option<Value>) {
    let has = |table: &str, key: &str| {
        let entries = raw[table].as_object();
        entries.is_some_and(|t| t.values().any(|c| c.get(key).is_some()))
    };
    let keys: Vec<_> = LAYUP_KEYS.into_iter().filter(|(t, k)| has(t, k)).collect();
    if raw.get(TABLE).is_none() && !has("constraints", "rotations") && keys.is_empty() {
        return (None, None);
    }
    let mut main = raw.clone();
    let mut own = Map::new();
    if let Some(v) = main.as_object_mut().and_then(|m| m.remove(TABLE)) {
        own.insert(TABLE.into(), v);
    }
    for (table, key) in keys.into_iter().chain([("constraints", "rotations")]) {
        let mut taken = Map::new();
        let entries = main.get_mut(table).and_then(Value::as_object_mut);
        for (name, c) in entries.into_iter().flatten() {
            if let Some(v) = c.as_object_mut().and_then(|o| o.remove(key)) {
                taken.insert(name.clone(), json!({ key: v }));
            }
        }
        // the rotations are read from the raw file
        if table != "constraints" {
            own.insert(table.into(), Value::Object(taken));
        }
    }
    (Some(main), (!own.is_empty()).then_some(Value::Object(own)))
}

fn is_shell(kind: ElementKind) -> bool {
    matches!(kind, ElementKind::Shell4 | ElementKind::Shell3)
}

/// The names of the materials of a section.
fn material_names(section: &Value) -> Vec<&str> {
    let plies = section["plies"].as_array().into_iter().flatten();
    plies
        .chain([section])
        .map(|v| str_at(v, "material"))
        .filter(|m| !m.is_empty())
        .collect()
}

impl SolidCase {
    /// The sections by name, without those of excluded sets.
    fn sections(&self) -> Vec<(String, &Value)> {
        let Some(all) = &self.shell_sections else {
            return Vec::new();
        };
        let names = sorted_names(all).into_iter();
        names
            .map(|n| (n.clone(), &all[&n]))
            .filter(|(_, v)| v["excluded"].is_null())
            .collect()
    }

    /// The element sets of the sections, for `validate_case` (D10).
    pub(crate) fn shell_section_sets(&self) -> impl Iterator<Item = String> + '_ {
        self.sections()
            .into_iter()
            .map(|(_, v)| str_at(v, "element_set").to_string())
    }

    pub(super) fn has_shell_sections(&self) -> bool {
        !self.sections().is_empty()
    }

    /// Leaves out the sections whose element set is `gone` (D6, `mesh.excluded_sets`); their materials stay theirs.
    pub(super) fn exclude_shell_sections(&mut self, gone: impl Fn(&str) -> bool) {
        let all = self.shell_sections.as_mut().and_then(Value::as_object_mut);
        for v in all.into_iter().flat_map(|t| t.values_mut()) {
            if gone(str_at(v, "element_set")) {
                v["excluded"] = json!(true);
            }
        }
    }

    /// Whether the material is one of the sections alone (D3): a section names it and it has no `element_set`.
    pub(super) fn only_in_sections(&self, table: &str, name: &str) -> bool {
        let all = self.shell_sections.as_ref().and_then(Value::as_object);
        let named = all.is_some_and(|t| t.values().any(|v| material_names(v).contains(&name)));
        named && self.raw[table][name].get("element_set").is_none()
    }

    /// The problem of a material name of a section, `None` when it can be used.
    fn section_material_error(&self, name: &str, ply: bool) -> Option<String> {
        let holds = |t: &str| self.raw[t].get(name).is_some();
        match MATERIALS.map(holds) {
            [true, true] => Some(format!(
                "'{name}' names a [materials] and an [orthotropic_materials] entry"
            )),
            [false, false] => {
                let known: Vec<String> = MATERIALS.iter().flat_map(|t| sorted_names(&self.raw[*t])).collect();
                Some(format!(
                    "material '{name}' does not exist (materials: {})",
                    known.join(", ")
                ))
            }
            [true, false] if str_at(&self.data()["materials"][name], "kind") == "hyperelastic" => Some(format!(
                "material '{name}' is hyperelastic: a shell section takes an elastic one"
            )),
            [false, true] if !ply => Some(format!(
                "material '{name}' is orthotropic: give it as a ply of plies, with its angle"
            )),
            _ => None,
        }
    }

    /// The problems of the table and of the key `rotations` that need no mesh (D5, D8).
    pub(super) fn shell_section_errors(&self) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        for (name, v) in self.sections() {
            let given = |k: &str| self.given(&format!("{TABLE}.{name}.{k}"));
            let mut refuse = |k: &str, m: String| out.push(diag(&self.text, &format!("{TABLE}.{name}.{k}"), m));
            if str_at(v, "element_set").is_empty() {
                refuse("element_set", "required: the element set of the shells".into());
            }
            let (t, m, plies) = (given("thickness"), given("material"), given("plies"));
            if plies && (t || m) {
                let m = "a section has thickness and material, or plies: not both";
                refuse("plies", m.into());
            } else if !plies && !t {
                let m = "required: the thickness with the material of a homogeneous section, or the plies of a layup";
                refuse("thickness", m.into());
            } else if !plies && !m {
                refuse("material", "required with thickness: the material by name".into());
            }
            let positive = |x: f64| x > 0.0;
            if t && !positive(f64_at(v, "thickness")) {
                refuse(
                    "thickness",
                    format!("{} m: a thickness is positive", f64_at(v, "thickness")),
                );
            }
            if m {
                if let Some(e) = self.section_material_error(str_at(v, "material"), false) {
                    refuse("material", e);
                }
            }
            let list = v["plies"].as_array().map_or(&[][..], Vec::as_slice);
            if plies && list.is_empty() {
                refuse("plies", "at least one ply".into());
            }
            for (k, ply) in list.iter().enumerate() {
                let raw = &self.raw[TABLE][&name]["plies"][k];
                let missing: Vec<&str> = ["material", "thickness", "angle"]
                    .into_iter()
                    .filter(|key| raw.get(key).is_none())
                    .collect();
                let problem = if missing.is_empty() {
                    let t = f64_at(ply, "thickness");
                    (!positive(t))
                        .then(|| format!("thickness {t} m: a thickness is positive"))
                        .or_else(|| self.section_material_error(str_at(ply, "material"), true))
                } else {
                    Some(format!("required: {}", missing.join(", ")))
                };
                if let Some(m) = problem {
                    refuse("plies", format!("ply {} from the bottom: {m}", k + 1));
                }
            }
            let r = floats(v, "orientation");
            if given("orientation") && (r.len() != 3 || r.iter().all(|&x| x == 0.0)) {
                refuse("orientation", format!("expected 3 numbers, not all zero, got {r:?}"));
            }
        }
        self.ply_result_errors(&mut out);
        // a material of plies alone has no axes of its own: the angle turns the ply
        for name in sorted_names(&self.raw["orthotropic_materials"]) {
            let path = format!("orthotropic_materials.{name}.axes");
            if self.given(&path) && self.only_in_sections("orthotropic_materials", &name) {
                let m = "does not apply to a material of plies alone: the angle of the ply and the orientation of its \
                         section turn it";
                out.push(diag(&self.text, &path, m));
            }
        }
        if self.has_shell_sections() {
            for (table, why) in REFUSED_TABLES.into_iter().filter(|(k, _)| self.given(k)) {
                // a table of named entries has no header of its own: the line of its first entry
                let entry = sorted_names(&self.raw[table]).into_iter().next().unwrap_or_default();
                out.push(Diagnostic {
                    path: table.to_string(),
                    line: line_of(&self.text, &format!("{table}.{entry}")),
                    message: format!("[{table}] is not available with [shell_sections]: {why}"),
                });
            }
        }
        for name in sorted_names(&self.raw["constraints"]) {
            let Some(v) = self.raw["constraints"][&name].get("rotations") else {
                continue;
            };
            let axes = strings(&self.raw["constraints"][&name], "rotations");
            let known = axes.iter().all(|a| ["x", "y", "z"].contains(&a.as_str()));
            if !known || axes.is_empty() || v.as_array().map(Vec::len) != Some(axes.len()) {
                let m = format!("expected a list of the axes \"x\", \"y\", \"z\", got {v}");
                out.push(diag(&self.text, &format!("constraints.{name}.rotations"), m));
            }
            let value = format!("constraints.{name}.value");
            if self.given(&value) && !self.given(&format!("constraints.{name}.components")) {
                let m = "applies to components: rotations are held at zero";
                out.push(diag(&self.text, &value, m));
            }
        }
        out
    }

    /// The solid mesh of a `.msh` file with the sets of the sections as shells (D2); a refusal of a shell group is at the
    /// first section that names it.
    pub(super) fn read_with_shells(&self, path: &Path) -> Result<SolidMesh, Diagnostic> {
        let sections = self.sections();
        let mut options = SolidImportOptions::default();
        for (_, v) in &sections {
            let set = str_at(v, "element_set").to_string();
            // a set named twice is refused at its section, with the native files (`shell_section_blocks`)
            if !options.shell_groups.contains(&set) {
                options.shell_groups.push(set);
            }
        }
        let read = if self.prisms() {
            read_file_with_prisms(path, &options)
        } else {
            read_file(path, &options)
        };
        read.map(|(mesh, _)| mesh).map_err(|e| {
            let m = e.to_string();
            let refused = |v: &Value| {
                let set = format!("'{}'", str_at(v, "element_set"));
                m.contains(&format!("shell group {set}")) || (m.contains("both shell groups") && m.contains(&set))
            };
            match sections.iter().find(|(_, v)| refused(v)) {
                Some((name, _)) => diag(&self.text, &format!("{TABLE}.{name}.element_set"), m),
                None => diag(&self.text, "mesh.file", format!("{}: {m}", path.display())),
            }
        })
    }

    /// The material a section names; `None` where its table refuses it.
    fn section_material(&self, name: &str) -> Option<Material> {
        if self.raw["materials"].get(name).is_some() {
            super::isotropic_material(&self.data()["materials"][name]).ok()
        } else {
            super::orthotropic_material(&self.ext()["orthotropic_materials"][name])?.ok()
        }
    }

    /// The property of a section and the material its elements take in the model (D3); `None` where a material is refused.
    fn section_property(&self, v: &Value) -> Option<rcfd_fem::Result<(BlockProperty, Material)>> {
        let list = v["plies"].as_array().map_or(&[][..], Vec::as_slice);
        if list.is_empty() {
            let material = self.section_material(str_at(v, "material"))?;
            return Some(BlockProperty::shell(f64_at(v, "thickness")).map(|p| (p, material)));
        }
        let mut plies = Vec::with_capacity(list.len());
        for ply in list {
            let material = self.section_material(str_at(ply, "material"))?;
            match Ply::new(material, f64_at(ply, "thickness"), f64_at(ply, "angle").to_radians()) {
                Ok(p) => plies.push(p),
                Err(e) => return Some(Err(e)),
            }
        }
        // The model wants a material per element; no linear path of a layup reads it.
        let stand_in = match single_isotropic(&plies) {
            Some((m, _)) => Ok(m.clone()),
            None => {
                let e1 = match &plies[0].material {
                    Material::Orthotropic { e, .. } => e[0],
                    m => m.youngs_modulus(),
                };
                let (mass, t) = plies.iter().fold((0.0, 0.0), |(m, t), p| {
                    (m + p.material.density() * p.thickness, t + p.thickness)
                });
                Material::isotropic_elastic(e1, 0.0, mass / t, 0.0)
            }
        };
        Some(stand_in.and_then(|m| Ok((BlockProperty::layup(plies)?, m))))
    }

    /// Sets the properties of the blocks of every section (D2); every problem at the key of its section.
    pub(super) fn shell_section_blocks(&self, mesh: &mut SolidMesh) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        let mut owner: Vec<Option<String>> = vec![None; mesh.blocks().len()];
        for (name, v) in self.sections() {
            let set = str_at(v, "element_set");
            let mut refuse = |k: &str, m: String| out.push(diag(&self.text, &format!("{TABLE}.{name}.{k}"), m));
            let Some(elements) = mesh.element_set(set) else {
                let known: Vec<&str> = mesh.element_set_names().collect();
                refuse(
                    "element_set",
                    format!(
                        "element set '{set}' does not exist (element sets: {})",
                        known.join(", ")
                    ),
                );
                continue;
            };
            if let Some(&e) = elements.iter().find(|&&e| !is_shell(mesh.element_kind(e))) {
                let kind = mesh.element_kind(e).name();
                refuse(
                    "element_set",
                    format!("element {e} of the set '{set}' is a {kind} element: a shell section takes shells"),
                );
                continue;
            }
            let mut held = vec![0usize; mesh.blocks().len()];
            for &e in elements {
                held[mesh.block_of(e)] += 1;
            }
            let blocks: Vec<usize> = (0..held.len()).filter(|&b| held[b] > 0).collect();
            if let Some(other) = blocks.iter().find_map(|&b| owner[b].as_ref()) {
                refuse(
                    "element_set",
                    format!("elements of the set '{set}' are also in {TABLE}.{other}"),
                );
                continue;
            }
            if let Some(&b) = blocks.iter().find(|&&b| held[b] != mesh.blocks()[b].len()) {
                let (n, all) = (held[b], mesh.blocks()[b].len());
                refuse(
                    "element_set",
                    format!(
                        "a section is a property of a whole block: the set '{set}' holds {n} of the {all} elements of \
                         block {b}"
                    ),
                );
                continue;
            }
            blocks.iter().for_each(|&b| owner[b] = Some(name.clone()));
            let property = match self.section_property(v) {
                Some(Ok((p, _))) => p,
                Some(Err(e)) => {
                    refuse("plies", e.to_string());
                    continue;
                }
                // refused at its material
                None => continue,
            };
            let triangles = blocks.iter().find(|&&b| mesh.blocks()[b].kind() == ElementKind::Shell3);
            if let (BlockProperty::Layup { .. }, Some(&b)) = (&property, triangles) {
                let n = mesh.blocks()[b].len();
                refuse(
                    "plies",
                    format!("{n} elements of the set '{set}' are triangles: a layup takes quadrilaterals (Shell4)"),
                );
                continue;
            }
            let r = floats(v, "orientation");
            for b in blocks {
                if let Err(e) = mesh.set_block_property(b, property.clone()) {
                    refuse("element_set", e.to_string());
                }
                if r.len() == 3 {
                    if let Err(e) = mesh.set_shell_orientation(b, vec3_of(&r)) {
                        refuse("orientation", e.to_string());
                    }
                }
            }
        }
        out
    }

    /// Puts the material of every section on its set (D3), after the materials by element set.
    pub(super) fn shell_section_materials(&self, model: &mut SolidModel) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        for (name, v) in self.sections() {
            let set = str_at(v, "element_set");
            let path = format!("{TABLE}.{name}.element_set");
            let mesh = model.mesh();
            let Some(elements) = mesh.element_set(set) else {
                continue;
            };
            let own: BTreeSet<usize> = elements.iter().copied().collect();
            let other = model.materials().iter().map(|(s, _)| s).find(|s| {
                let on = mesh.element_set(s).unwrap_or_default();
                on.iter().any(|e| own.contains(e))
            });
            if let Some(other) = other {
                let m = format!(
                    "elements of the set '{set}' also have the material on the element set '{other}': a section gives its \
                     elements their material"
                );
                out.push(diag(&self.text, &path, m));
                continue;
            }
            if let Some(Ok((_, material))) = self.section_property(v) {
                if let Err(e) = model.add_material(set, material) {
                    out.push(diag(&self.text, &path, e.to_string()));
                }
            }
        }
        out
    }

    /// Holds the rotations of `constraints.<name>.rotations` at zero (D5).
    pub(super) fn hold_rotations(&self, model: &mut SolidModel, name: &str, set: &str) -> Option<Diagnostic> {
        let axes = strings(&self.raw["constraints"][name], "rotations");
        if axes.is_empty() {
            return None;
        }
        let refuse = |m: String| Some(diag(&self.text, &format!("constraints.{name}.rotations"), m));
        let dofs = model.dof_map();
        let nodes = model.mesh().node_set(set).unwrap_or_default();
        if let Some(n) = nodes.iter().find(|&&n| dofs.components(n) < 6) {
            return refuse(format!(
                "node {n} of the set '{set}' has no rotations: it is no node of a shell"
            ));
        }
        for a in axes {
            let c = 3 + super::component_of(&a);
            if let Err(e) = model.add_constraint(Constraint::displacement(set, c, 0.0)) {
                return refuse(e.to_string());
            }
        }
        None
    }

    /// The checks of the built model (D8): shells without a section, and for a case with sections nodes shared with solids and
    /// facets the library refuses.
    pub(super) fn shell_model_errors(&self, model: &SolidModel) -> Vec<Diagnostic> {
        let sections = self.sections();
        let mesh = model.mesh();
        if sections.is_empty() {
            return bare_shells(&self.text, mesh).into_iter().collect();
        }
        let mut out = Vec::new();
        let mut of_solid = vec![false; mesh.nodes().len()];
        for e in (0..mesh.n_elements()).filter(|&e| mesh.element_kind(e).is_solid()) {
            mesh.element_nodes(e).iter().for_each(|&n| of_solid[n] = true);
        }
        for (name, v) in &sections {
            let set = str_at(v, "element_set");
            let nodes: BTreeSet<usize> = mesh
                .element_set(set)
                .into_iter()
                .flatten()
                .flat_map(|&e| mesh.element_nodes(e).iter().copied())
                .filter(|&n| of_solid[n])
                .collect();
            if let Some(first) = nodes.first() {
                let m = format!(
                    "{} nodes of the shells of '{set}' are also nodes of solid elements (the first is node {first}): a \
                     solid node has no rotation, so the two need a joint, and the file declares none",
                    nodes.len()
                );
                out.push(diag(&self.text, &format!("{TABLE}.{name}.element_set"), m));
            }
        }
        if !out.is_empty() {
            return out;
        }
        if let Some(d) = bare_shells(&self.text, mesh) {
            return vec![d];
        }
        let Err(e) = check_shell_model(model) else {
            return out;
        };
        let element = match &e {
            FemError::Element { element, .. } => Some(*element),
            _ => None,
        };
        let holder = sections.iter().find(|(_, v)| {
            let set = mesh.element_set(str_at(v, "element_set")).unwrap_or_default();
            element.is_some_and(|e| set.contains(&e))
        });
        let of_reference = matches!(&e, FemError::Element { source, .. } if matches!(**source, FemError::InvalidValue { key: "orientation", .. }));
        let path = match holder {
            Some((name, _)) if of_reference => format!("{TABLE}.{name}.orientation"),
            Some((name, _)) => format!("{TABLE}.{name}.element_set"),
            None => TABLE.to_string(),
        };
        vec![diag(&self.text, &path, e.to_string())]
    }

    /// What the reports say of the sections (D7); `None` without the table.
    pub(super) fn shell_sections_report(&self, mesh: &SolidMesh) -> Option<Value> {
        let mut out = Map::new();
        for (name, v) in self.sections() {
            let set = str_at(v, "element_set");
            let elements = mesh.element_set(set).unwrap_or_default();
            let count = |k| elements.iter().filter(|&&e| mesh.element_kind(e) == k).count();
            let layers: Vec<(f64, f64)> = match self.section_property(v) {
                Some(Ok((BlockProperty::Layup { plies, .. }, _))) => {
                    plies.iter().map(|p| (p.thickness, p.material.density())).collect()
                }
                Some(Ok((_, m))) => vec![(f64_at(v, "thickness"), m.density())],
                _ => Vec::new(),
            };
            out.insert(
                name,
                json!({"element_set": set, "shell4": count(ElementKind::Shell4), "shell3": count(ElementKind::Shell3),
                       "thickness": layers.iter().map(|l| l.0).sum::<f64>(),
                       "plies": v["plies"].as_array().map_or(0, Vec::len),
                       "mass_per_area": layers.iter().map(|l| l.0 * l.1).sum::<f64>()}),
            );
        }
        (!out.is_empty()).then_some(Value::Object(out))
    }
}

/// The refusal of a mesh with shells that have no section (D8), at `mesh.file`.
fn bare_shells(text: &str, mesh: &SolidMesh) -> Option<Diagnostic> {
    let bare = |b: usize| is_shell(mesh.blocks()[b].kind()) && mesh.blocks()[b].property().is_none();
    let first = (0..mesh.n_elements()).find(|&e| bare(mesh.block_of(e)))?;
    let n = (0..mesh.n_elements()).filter(|&e| bare(mesh.block_of(e))).count();
    let sets: Vec<&str> = mesh
        .element_set_names()
        .filter(|s| *s != "all" && mesh.element_set(s).is_some_and(|m| m.contains(&first)))
        .collect();
    let m = format!(
        "{n} shell elements have no section (the first is element {first}, element sets: {}): give their set a \
         [shell_sections.<name>] table",
        sets.join(", ")
    );
    Some(diag(text, "mesh.file", m))
}

/// Adds `message` to the `warnings` of a report, where the nonlinear analysis puts its own (ADR 1270 D3).
pub(super) fn warn(report: &mut Map<String, Value>, message: String) {
    let list = report.entry("warnings").or_insert_with(|| json!([]));
    if let Some(l) = list.as_array_mut() {
        l.push(json!(message));
    }
}

/// What the table adds to a report (D7), with a warning for each `orientation` that nothing uses (addendum 2); nothing
/// without the table.
pub(super) fn add_to_report(report: &mut Map<String, Value>, setup: &SolidSetup) {
    ply_results::add_to_report(report, setup);
    let Some(v) = &setup.shell_sections else {
        return;
    };
    report.insert(TABLE.into(), v.clone());
    let mesh = setup.model.mesh();
    for name in sorted_names(v) {
        let elements = mesh.element_set(str_at(&v[&name], "element_set")).unwrap_or_default();
        let turned = |e: &usize| mesh.blocks()[mesh.block_of(*e)].shell_orientation().is_some();
        if v[&name]["plies"] == 0 && elements.iter().any(turned) {
            let m =
                format!("{TABLE}.{name}.orientation has no effect: a section of one isotropic material has no angle");
            warn(report, m);
        }
    }
}

/// The warning of a static result with solid elements beside the shells (addendum 2).
pub(super) fn warn_of_solids(report: &mut Map<String, Value>, model: &SolidModel) {
    let mesh = model.mesh();
    let n = (0..mesh.n_elements())
        .filter(|&e| !is_shell(mesh.element_kind(e)))
        .count();
    if n > 0 {
        let m = format!(
            "the stress of the {n} elements that are no shells is not in the report nor in the .vtu: with [{TABLE}] they \
             hold the resultants of the shells and the displacements"
        );
        warn(report, m);
    }
}

/// The largest section forces and face stresses of a static result (D7), each with its element.
pub(super) fn resultants(model: &SolidModel, result: &SolidResult) -> Result<Value, String> {
    let all = rcfd_fem::shell::stresses(model, result.displacement_values()).map_err(|e| e.to_string())?;
    let largest = |of: &dyn Fn(&rcfd_fem::shell::ShellStresses) -> f64| {
        let (v, k) = super::max_by_index(all.iter().map(|(_, s)| of(s)));
        json!({"value": v, "element": k.map(|k| all[k].0)})
    };
    let size = |v: &[f64]| v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let face = |s: &[f64; 3]| von_mises(&[s[0], s[1], 0.0, s[2], 0.0, 0.0]);
    Ok(json!({
        "membrane_force_max": largest(&|s| size(&s.membrane)),
        "moment_max": largest(&|s| size(&s.bending)),
        "shear_force_max": largest(&|s| size(&s.shear)),
        "face_von_mises_max": largest(&|s| face(&s.top).max(face(&s.bottom))),
    }))
}

/// The `.vtu` of a static result: the library's file, or, with solid elements beside the shells of sections, the
/// displacement and the rotation (NaN at a node without one) (D7); with the arrays of the ply results (ADR 1293 D5).
pub(super) fn static_vtu(setup: &SolidSetup, result: &SolidResult) -> rcfd_core::Result<String> {
    let model = &setup.model;
    let mesh = model.mesh();
    let arrays = ply_results::cell_arrays(setup, result).map_err(|e| rcfd_core::Error::Numerical(e.to_string()))?;
    let cells: Vec<FeArray> = arrays
        .iter()
        .map(|(name, components, values)| FeArray {
            name,
            components: *components,
            values,
        })
        .collect();
    if setup.shell_sections.is_none() || mesh.blocks().iter().all(|b| is_shell(b.kind())) {
        return if arrays.is_empty() {
            solid_vtu_string(model, result)
        } else {
            shell_vtu_string_with(model, result, &cells)
        };
    }
    let part = |first: usize| -> Vec<f64> {
        (0..mesh.nodes().len())
            .flat_map(|n| {
                let u = result.displacement(n);
                (first..first + 3).map(move |c| u.get(c).copied().unwrap_or(f64::NAN))
            })
            .collect()
    };
    let names = ["displacement".into(), "rotation".into()];
    super::point_cell_arrays_vtu(model, &names, &[part(0), part(3)], &[], &cells)
}
