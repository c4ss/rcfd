//! F-1576 (ADR 1677): several bodies in the solid case file. `[bodies.<name>]` puts meshes side by side in the place of
//! `[mesh]`, `[ties.<name>]` joins two surfaces, `[contacts.<name>]` lets two surfaces meet, across a gap or
//! with an interference, and `[contact_solver]` steers that solve. Friction and the stages of the loading (F-1615, ADR 1698)
//! are in [`super::stages`]. `[preloads.<name>]` (F-1614, ADR 1697) is in
//! [`super::preloads`].
//!
//! The tables are taken out of the parsed file before the others and checked by a schema of their own
//! ([`bodies_schema`]). `build` adds the rows of the ties to the model and refuses a body that nothing holds; the run
//! solves the contact and keeps its result here for the report and the `.vtu`. A case without the tables takes every path it
//! took before.

use super::preloads::{preload_schema, PreloadSetup};
use super::stages::{self, FrictionFields, Stages};
use super::*;
use rcfd_fem::constraint::parts;
use rcfd_fem::contact::fields::loose_bodies;
use rcfd_fem::contact::{self, ContactOptions, ContactPair, ContactSet, QuadraticContactor, Target};
use rcfd_fem::loads::NodalForceAt;
use rcfd_fem::preload::{self, CutModel};
use rcfd_fem::tie::{add_tie, assemble_parts, tie_pressure, TieMethod, TieOptions};
use rcfd_io::vtk::FeArray;
use std::collections::BTreeMap;

/// The tables of this module.
const TABLES: [&str; 5] = ["bodies", "contact_solver", "contacts", "preloads", "ties"];

/// The keys of a box; the others of `[bodies.<name>]` are those of a file.
const BOX_KEYS: [&str; 4] = ["element", "origin", "lengths", "divisions"];
const FILE_KEYS: [&str; 2] = ["file", "quadratic"];

/// The tables a contact and a preload do not go with, beside those no table of this module goes with.
const NOT_WITH_CONTACTS: [&str; 7] = [
    "cyclic",
    "linear_constraints",
    "mesh_map",
    "properties",
    "rigid_sets",
    "solver",
    "supports",
];

/// The bodies, ties and contacts of a built case.
#[derive(Debug, Clone, PartialEq)]
pub struct BodiesSetup {
    /// The contacts by name, in ascending order of the names.
    pub contacts: Vec<(String, ContactPair)>,
    /// The options of the contact solve.
    pub options: ContactOptions,
    /// What the report says of the ties; empty without one.
    ties: Map<String, Value>,
    /// The ties with an interference, and the pressure in them at each node once the case is solved.
    pressed: Vec<PressedTie>,
    tie_pressure: Vec<f64>,
    /// The preloads by name, in ascending order of the names (ADR 1697).
    pub preloads: Vec<PreloadSetup>,
    /// The stages of the loading, for a case that needs its path (ADR 1698); `None` for any other.
    pub(super) stages: Option<Stages>,
    /// The result of the contact solve; `None` before it and without a contact.
    solved: Option<ContactFields>,
}

/// A tie with an interference (F-1737, ADR 1793).
#[derive(Debug, Clone, PartialEq)]
struct PressedTie {
    name: String,
    /// The first surface set.
    first: String,
    /// The direction of the interference at each node of it.
    normals: BTreeMap<usize, [f64; 3]>,
}

/// The share of the area of a tie under tension above which the report warns that the joint would open (ADR 1793 D6).
const TENSION_SHARE: f64 = 0.02;

/// The result of a contact solve at the nodes, and what the report says of it.
#[derive(Debug, Clone, PartialEq)]
struct ContactFields {
    pressure: Vec<f64>,
    gap: Vec<f64>,
    status: Vec<f64>,
    contacts: Value,
    steps: Value,
    friction: Option<FrictionFields>,
}

/// The schema of the tables.
pub fn bodies_schema() -> Schema {
    let metres = || Schema::float(0.0).dim(Dimension::LENGTH);
    let surfaces = || Schema::list(Schema::string("")).doc("The two surface sets, the finer one first (required)");
    let body = Schema::object()
        .doc("The mesh of a body: a file, or the box [origin, origin + lengths]; its sets are named <body>.<set>")
        .field(
            "file",
            Schema::string("").doc("A mesh file as mesh.file reads it, relative to the case file"),
        )
        .field(
            "quadratic",
            Schema::boolean(false).doc("Upgrade a file of Tet4 to Tet10 by mid-edge nodes"),
        )
        .field(
            "element",
            Schema::enumeration("hex8", &["hex8", "tet4", "tet10"]).doc("Element of the box"),
        )
        .field(
            "origin",
            len3().doc("Lowest corner of the box (3 lengths); empty = the origin"),
        )
        .field("lengths", len3().doc("Edge lengths of the box (3 lengths)"))
        .field(
            "divisions",
            Schema::list(Schema::int(1).range(1.0, 1.0e6)).doc("Cells along x, y, z (3 integers)"),
        );
    let tie = Schema::object()
        .doc("Two surfaces that share no node, joined")
        .field("surfaces", surfaces())
        .field(
            "method",
            Schema::enumeration("mortar", &["mortar", "node_to_surface"])
                .doc("mortar carries a uniform stress across meshes that do not match; node_to_surface does not"),
        )
        .field(
            "tolerance",
            metres()
                .doc("The largest distance between the surfaces; absent = 0.05 of the mean face size of the second"),
        )
        .field(
            "interference",
            super::opt_in(metres().doc(
                "Overlap of the two parts along the normal, as in a press fit that stays closed; the drawn distance does not count",
            )),
        );
    let contact = Schema::object()
        .doc("Two surfaces that may touch")
        .field("surfaces", surfaces())
        .field("interference", metres().doc("Overlap added to that of the meshes"))
        .field("gap", metres().doc("Gap added to that of the meshes"))
        .field(
            "penalty",
            Schema::float(0.0)
                .unit("N/m^3")
                .doc("Penalty per area; absent = 100 E/h, the smaller modulus over the face size of the first surface"),
        )
        .field(
            "friction",
            Schema::float(0.0).doc("Coefficient of Coulomb friction, the same at rest and in motion"),
        );
    let solver = Schema::object()
        .doc("The solve of a case with contacts")
        .field(
            "steps",
            Schema::int(1)
                .at_least(1.0)
                .doc("Load steps of equal size, in each stage"),
        )
        .field(
            "stages",
            Schema::list(Schema::list(Schema::string(""))).doc(
                "The loads that act at the end of each stage, by the names of [loads], of [constraints] with a value, and \
                 \"temperature\"; absent = one stage with all",
            ),
        )
        .field(
            "tolerance",
            metres().doc("The largest overlap left; absent = 1e-6 of the smallest face size of the first surfaces"),
        )
        .field(
            "search_distance",
            metres().doc("How far the opposite face may lie; absent = the longest edge of that face"),
        )
        .field(
            "max_iterations",
            Schema::int(30)
                .at_least(1.0)
                .doc("Newton iterations of one solve; absent with friction = 200"),
        );
    Schema::object()
        .doc("The bodies, ties, contacts and preloads of a solid case file (F-1576, ADR 1677; F-1614, ADR 1697)")
        .field(
            "bodies",
            Schema::named(body).doc("The meshes of the bodies, in the place of [mesh]"),
        )
        .field("contact_solver", solver)
        .field("contacts", Schema::named(contact).doc("Contacts between surfaces"))
        .field(
            "preloads",
            Schema::named(preload_schema()).doc("Sections of bodies pulled together by a force"),
        )
        .field("ties", Schema::named(tie).doc("Ties between surfaces"))
}

/// The parsed file without the tables of this module, and those alone; `(None, None)` without one.
pub(super) fn split(raw: &Value) -> (Option<Value>, Option<Value>) {
    let mut main = raw.clone();
    let mut own = Map::new();
    if let Some(m) = main.as_object_mut() {
        for k in TABLES {
            own.extend(m.remove(k).map(|v| (k.to_string(), v)));
        }
    }
    if own.is_empty() {
        return (None, None);
    }
    (Some(main), Some(Value::Object(own)))
}

/// A problem of a whole table, on its line or on that of its first named entry.
pub(super) fn at_table(text: &str, table: &str, message: impl Into<String>) -> Diagnostic {
    let mut d = diag(text, table, message);
    let head = format!("[{table}.");
    let first = |l: &str| l.trim_start().starts_with(&head);
    d.line = d.line.or_else(|| text.lines().position(first).map(|i| i + 1));
    d
}

impl SolidCase {
    /// The names of `[bodies]`, ascending; empty for a case with `[mesh]`.
    pub fn body_names(&self) -> Vec<String> {
        self.bodies
            .as_ref()
            .map_or_else(Vec::new, |b| sorted_names(&b["bodies"]))
    }

    /// The files `[bodies]` reads, `(key, file)`, for a caller that confines them before the mesh is read.
    pub fn body_files(&self) -> Vec<(String, String)> {
        let Some(b) = &self.bodies else {
            return Vec::new();
        };
        let file = |name: String| {
            let file = str_at(&b["bodies"][&name], "file").to_string();
            (!file.is_empty()).then(|| (format!("bodies.{name}.file"), file))
        };
        self.body_names().into_iter().filter_map(file).collect()
    }

    /// The meshes of `[bodies]` side by side, with the element set `all`; `None` without the table.
    pub(super) fn body_mesh(&self, d: &Value) -> Option<Result<SolidMesh, Diagnostic>> {
        let names = self.body_names();
        if names.is_empty() {
            return None;
        }
        Some(self.assembled(d, &names))
    }

    fn assembled(&self, d: &Value, names: &[String]) -> Result<SolidMesh, Diagnostic> {
        let bodies = self.bodies.as_ref().map_or(&Value::Null, |b| &b["bodies"]);
        let mut meshes = Vec::with_capacity(names.len());
        for name in names {
            let body = &bodies[name];
            let mut one = d.clone();
            let source = if str_at(body, "file").is_empty() {
                "generator"
            } else {
                "file"
            };
            one["mesh"]["source"] = json!(source);
            for k in BOX_KEYS.iter().chain(&FILE_KEYS) {
                one["mesh"][k] = body[k].clone();
            }
            let mesh = self.one_mesh(&one).map_err(|e| {
                let path = e.path.replacen("mesh", &format!("bodies.{name}"), 1);
                diag(&self.text, &path, e.message)
            })?;
            meshes.push(mesh);
        }
        let parts: Vec<(&str, &SolidMesh)> = names.iter().map(String::as_str).zip(&meshes).collect();
        let whole = assemble_parts(&parts).and_then(|mut m| {
            m.add_element_set("all", (0..m.n_elements()).collect())?;
            Ok(m)
        });
        whole.map_err(|e| at_table(&self.text, "bodies", e.to_string()))
    }

    /// The refusals of the tables (ADR 1677, "The keys").
    pub(super) fn bodies_errors(&self) -> Vec<Diagnostic> {
        let Some(v) = &self.bodies else {
            return Vec::new();
        };
        let t = &self.text;
        let mut out = Vec::new();
        let d = self.data();
        let kind = str_at(&d["analysis"], "type");
        for table in TABLES.into_iter().filter(|k| self.given(k)) {
            if self.given("analysis.type") && kind != "static" {
                out.push(at_table(
                    t,
                    table,
                    format!("does not apply to [analysis] type = \"{kind}\""),
                ));
            }
            for k in ALL_ANALYSES
                .iter()
                .chain(&temperature::REFUSED_TABLES)
                .filter(|k| self.given(k))
            {
                let states = *k == "fatigue" && self.fatigue_states();
                let why = if states {
                    ": each of its states is a linear solve"
                } else {
                    ""
                };
                out.push(at_table(t, table, format!("does not apply with [{k}]{why}")));
            }
            if self.given("mesh.excluded_sets") {
                out.push(at_table(t, table, "does not apply with mesh.excluded_sets"));
            }
        }
        if self.given("bodies") && self.given("mesh") {
            out.push(at_table(t, "bodies", "in the place of [mesh], not with it"));
        }
        if self.given("bodies") && self.body_names().is_empty() {
            out.push(at_table(t, "bodies", "required: at least one [bodies.<name>]"));
        }
        for name in self.body_names() {
            let at = |k: &str| format!("bodies.{name}.{k}");
            let from_file = self.given(&at("file"));
            let of_box: Vec<&str> = BOX_KEYS.into_iter().filter(|k| self.given(&at(k))).collect();
            if from_file {
                if str_at(&v["bodies"][&name], "file").is_empty() {
                    out.push(diag(t, &at("file"), "required: a file name"));
                }
                for k in of_box {
                    out.push(diag(t, &at(k), "applies to a box, not to a file"));
                }
                continue;
            }
            if of_box.is_empty() {
                let m = "required: file, or lengths and divisions of a box";
                out.push(diag(t, &format!("bodies.{name}"), m));
                continue;
            }
            if self.given(&at("quadratic")) {
                out.push(diag(t, &at("quadratic"), "applies to a file"));
            }
            for (k, empty_ok) in [("origin", true), ("lengths", false), ("divisions", false)] {
                let n = v["bodies"][&name][k].as_array().map_or(0, Vec::len);
                if !(n == 3 || (empty_ok && n == 0)) {
                    out.push(diag(t, &at(k), format!("expected 3 values, got {n}")));
                }
            }
        }
        for table in ["contacts", "ties"] {
            for name in sorted_names(&v[table]) {
                let s = strings(&v[table][&name], "surfaces");
                if s.len() != 2 || s[0] == s[1] {
                    out.push(diag(
                        t,
                        &format!("{table}.{name}.surfaces"),
                        "required: two surface sets",
                    ));
                }
            }
        }
        let mut positive = |path: String, value: f64| {
            if self.given(&path) && !(value > 0.0 && value.is_finite()) {
                out.push(diag(t, &path, format!("{value}: must be above 0")));
            }
        };
        for name in sorted_names(&v["ties"]) {
            positive(format!("ties.{name}.tolerance"), f64_at(&v["ties"][&name], "tolerance"));
        }
        for name in sorted_names(&v["contacts"]) {
            positive(
                format!("contacts.{name}.penalty"),
                f64_at(&v["contacts"][&name], "penalty"),
            );
        }
        for k in ["tolerance", "search_distance"] {
            positive(format!("contact_solver.{k}"), f64_at(&v["contact_solver"], k));
        }
        for name in sorted_names(&v["contacts"]) {
            let at = |k: &str| format!("contacts.{name}.{k}");
            for k in ["interference", "gap", "friction"] {
                let x = f64_at(&v["contacts"][&name], k);
                if !(x >= 0.0 && x.is_finite()) {
                    out.push(diag(t, &at(k), format!("{x}: must not be negative")));
                }
            }
            if self.given(&at("interference")) && self.given(&at("gap")) {
                out.push(diag(t, &at("gap"), "one of: interference, gap"));
            }
        }
        for name in sorted_names(&v["ties"]) {
            let x = f64_at(&v["ties"][&name], "interference");
            if !(x >= 0.0 && x.is_finite()) {
                let m = format!("{x}: must not be negative");
                out.push(diag(t, &format!("ties.{name}.interference"), m));
            }
        }
        if self.given("contacts") {
            out.extend(self.not_with("contacts"));
            out.extend(self.stage_errors(&v["contact_solver"]));
        } else if self.given("contact_solver") {
            out.push(diag(t, "contact_solver", "applies to [contacts.<name>]"));
        }
        if self.given("preloads") {
            out.extend(self.not_with("preloads"));
            out.extend(self.preload_errors(&v["preloads"]));
        }
        out
    }

    /// A refusal of `table` for each table of the file that [`NOT_WITH_CONTACTS`] names.
    fn not_with(&self, table: &str) -> Vec<Diagnostic> {
        let given = NOT_WITH_CONTACTS.iter().filter(|k| self.given(k));
        given
            .map(|k| at_table(&self.text, table, format!("does not apply with [{k}]")))
            .collect()
    }

    /// Adds the ties to `model`, prepares the contacts and the preloads and refuses a body that nothing holds; `None` without
    /// the tables.
    pub(super) fn bodies_setup(&self, model: &mut SolidModel) -> Result<Option<BodiesSetup>, Vec<Diagnostic>> {
        let Some(v) = &self.bodies else {
            return Ok(None);
        };
        let t = &self.text;
        let mut errs = Vec::new();
        for table in ["contacts", "ties"] {
            for name in sorted_names(&v[table]) {
                for set in strings(&v[table][&name], "surfaces") {
                    if model.mesh().surface_set(&set).is_none() {
                        let known: Vec<&str> = model.mesh().surface_set_names().collect();
                        let m = format!(
                            "surface set '{set}' does not exist (surface sets: {})",
                            known.join(", ")
                        );
                        errs.push(diag(t, &format!("{table}.{name}.surfaces"), m));
                    }
                }
            }
        }
        if !errs.is_empty() {
            return Err(errs);
        }
        let mut ties = Map::new();
        let mut pressed = Vec::new();
        for name in sorted_names(&v["ties"]) {
            let tie = &v["ties"][&name];
            let sets = strings(tie, "surfaces");
            let mut options = TieOptions::new(match str_at(tie, "method") {
                "node_to_surface" => TieMethod::NodeToSurface,
                _ => TieMethod::Mortar,
            });
            if self.given(&format!("ties.{name}.tolerance")) {
                options = options.tolerance(f64_at(tie, "tolerance"));
            }
            let overlap = f64_at(tie, "interference");
            options = options.interference(overlap);
            match add_tie(model, &sets[0], &sets[1], &options) {
                Ok(r) => {
                    let mut said = json!({"rows": r.constraints.len(), "largest_distance": r.max_distance()});
                    if overlap > 0.0 {
                        said["interference"] = json!(overlap);
                        pressed.push(PressedTie {
                            name: name.clone(),
                            first: sets[0].clone(),
                            normals: r.normals,
                        });
                    }
                    ties.insert(name, said);
                }
                Err(e) => errs.push(diag(t, &format!("ties.{name}"), e.to_string())),
            }
        }
        let (contacts, options) = self.contact_pairs(&v["contacts"], &v["contact_solver"], model.mesh(), &mut errs);
        if !errs.is_empty() {
            return Err(errs);
        }
        let mut setup = BodiesSetup {
            contacts,
            options,
            ties,
            pressed,
            tie_pressure: Vec::new(),
            preloads: Vec::new(),
            stages: None,
            solved: None,
        };
        setup.stages = self.stages(&v["contact_solver"], &setup.contacts);
        self.refuse_loose(model, &setup, "nothing holds it")?;
        setup.preloads = self.preload_sections(&v["preloads"], model.mesh())?;
        if !setup.preloads.is_empty() {
            // ADR 1697: while the sections are tightened their two sides move apart
            let mut sections = Vec::new();
            for p in &setup.preloads {
                sections.push(p.preload.section.clone());
                // each with those before it, so that the refusal is at the table of the one it is about
                CutModel::new(model, &sections)
                    .map_err(|e| vec![diag(t, &format!("preloads.{}", p.name), e.to_string())])?;
            }
            let refused = |e: FemError| vec![at_table(t, "preloads", e.to_string())];
            let free = CutModel::new(model, &sections).map_err(refused)?.tightening();
            self.refuse_loose(
                &free,
                &setup,
                "nothing holds a piece of it while the sections are tightened",
            )?;
        }
        Ok(Some(setup))
    }

    /// Refuses the bodies of `model` that nothing holds, by name, with `what` as the first words of the reason.
    fn refuse_loose(&self, model: &SolidModel, setup: &BodiesSetup, what: &str) -> Result<(), Vec<Diagnostic>> {
        let t = &self.text;
        let refused = |e: FemError| vec![at_table(t, setup.table(), setup.told(&e))];
        let loose = loose_bodies(model, &setup.pairs(), &setup.options).map_err(refused)?;
        if !loose.is_empty() {
            let part_of = parts(model);
            let named = |&root: &usize| {
                let name = body_name(model.mesh(), &part_of, root);
                let table = name.iter().map(|n| format!("bodies.{n}")).find(|key| self.given(key));
                let body = name.map_or(format!("the body of node {root}"), |n| format!("body '{n}'"));
                let m =
                    "it can move as a rigid body, which no constraint, tie or closed contact prevents. A contact that \
                         is open at the start holds nothing; one that should just touch needs a small interference";
                at_table(
                    t,
                    table.as_deref().unwrap_or(setup.table()),
                    format!("{body}: {what}: {m}"),
                )
            };
            return Err(loose.iter().map(named).collect());
        }
        Ok(())
    }

    /// The contacts by name and the options of their solve.
    fn contact_pairs(
        &self,
        contacts: &Value,
        solver: &Value,
        mesh: &SolidMesh,
        errs: &mut Vec<Diagnostic>,
    ) -> (Vec<(String, ContactPair)>, ContactOptions) {
        let moduli = self.moduli(mesh);
        let mut pairs = Vec::new();
        let mut smallest = f64::INFINITY;
        for name in sorted_names(contacts) {
            let c = &contacts[&name];
            let sets = strings(c, "surfaces");
            let faces = |set: &str| mesh.surface_set(set).unwrap_or(&[]).to_vec();
            let first = faces(&sets[0]);
            let area: f64 = first.iter().map(|&f| mesh.face_area(f)).sum();
            let size = (area / first.len().max(1) as f64).sqrt();
            smallest = smallest.min(size);
            let given = format!("contacts.{name}.penalty");
            let penalty = if self.given(&given) {
                f64_at(c, "penalty")
            } else {
                let sides = [first, faces(&sets[1])];
                let softest = sides.iter().flatten().map(|f| moduli[f.element]);
                100.0 * softest.fold(f64::INFINITY, |a, b| if b > 0.0 { a.min(b) } else { 0.0 }) / size
            };
            if !(penalty > 0.0 && penalty.is_finite()) {
                let m = "required: a surface has an element without a material of [materials.<name>] with a Young's modulus";
                errs.push(diag(&self.text, &given, m));
            }
            let offset = f64_at(c, "gap") - f64_at(c, "interference");
            let pair = ContactPair::new(&sets[0], Target::Surface(sets[1].clone()), penalty)
                .offset(offset)
                .friction(f64_at(c, "friction"));
            pairs.push((name, pair));
        }
        let tolerance = match self.given("contact_solver.tolerance") {
            true => f64_at(solver, "tolerance"),
            false if pairs.is_empty() => 0.0,
            false => 1e-6 * smallest,
        };
        let count = |k: &str, default: usize| solver[k].as_i64().map_or(default, |n| n as usize);
        let rough = pairs.iter().any(|(_, p)| p.friction > 0.0);
        let iterations = if rough && !self.given("contact_solver.max_iterations") {
            200
        } else {
            count("max_iterations", 30)
        };
        let mut options = ContactOptions::new(count("steps", 1), tolerance)
            .newton(NewtonOptions::new(1).max_iterations(iterations))
            .factor(DirectFactor::SupernodalNestedDissection)
            .quadratic_contactor(QuadraticContactor::Mortar);
        if rough {
            // ADR 1698: the limit of friction settles in the updates, and the points that slide change with it
            options = options.max_augmentations(400).max_cycles(200);
        }
        if self.given("contact_solver.search_distance") {
            options = options.search_distance(f64_at(solver, "search_distance"));
        }
        (pairs, options)
    }

    /// Young's modulus of each element from `[materials]`; 0 where it has none.
    fn moduli(&self, mesh: &SolidMesh) -> Vec<f64> {
        let mut out = vec![0.0; mesh.n_elements()];
        let d = self.data();
        for name in sorted_names(&d["materials"]) {
            let m = &d["materials"][&name];
            for &e in mesh.element_set(str_at(m, "element_set")).unwrap_or(&[]) {
                out[e] = f64_at(m, "youngs_modulus");
            }
        }
        out
    }
}

/// The name of the body whose smallest node is `root`: that of its table in `[bodies]`, else of the smallest element set
/// that holds all of it; `None` where only the set `all` does.
fn body_name(mesh: &SolidMesh, part_of: &[Option<usize>], root: usize) -> Option<String> {
    let inside = |e: usize| part_of[mesh.element_nodes(e)[0]] == Some(root);
    let size = (0..mesh.n_elements()).filter(|&e| inside(e)).count();
    let holds = |set: &&str| {
        let elements = mesh.element_set(set).unwrap_or(&[]);
        *set != "all" && elements.iter().filter(|&&e| inside(e)).count() == size
    };
    // of sets of one size the `all` of a body, whose prefix is the name of its table
    let best = mesh.element_set_names().filter(holds).min_by_key(|set| {
        let n = mesh.element_set(set).map_or(0, <[usize]>::len);
        (n, !set.ends_with(".all"), set.to_string())
    })?;
    Some(best.strip_suffix(".all").unwrap_or(best).to_string())
}

impl BodiesSetup {
    fn names(&self) -> Vec<String> {
        self.contacts.iter().map(|(name, _)| name.clone()).collect()
    }

    pub(super) fn pairs(&self) -> Vec<ContactPair> {
        self.contacts.iter().map(|(_, p)| p.clone()).collect()
    }

    /// The table to blame for an error of the solve.
    fn table(&self) -> &'static str {
        match (self.contacts.is_empty(), self.ties.is_empty()) {
            (false, _) => "contacts",
            (true, false) => "ties",
            (true, true) if !self.preloads.is_empty() => "preloads",
            (true, true) => "bodies",
        }
    }

    /// The text of a library error, with the names of the contacts in the place of their numbers.
    fn told(&self, e: &FemError) -> String {
        let mut text = e.to_string();
        for (k, (name, _)) in self.contacts.iter().enumerate() {
            for end in [":", ","] {
                text = text.replace(&format!("pair {k}{end}"), &format!("contact '{name}'{end}"));
            }
        }
        text
    }

    /// The point arrays of the contact solve and of the ties with an interference; none before the solve.
    pub(super) fn arrays(&self) -> Vec<FeArray<'_>> {
        let one = |name, values| FeArray {
            name,
            components: 1,
            values,
        };
        let mut arrays = Vec::new();
        if !self.tie_pressure.is_empty() {
            arrays.push(one("tie_pressure", &self.tie_pressure));
        }
        let Some(s) = &self.solved else {
            return arrays;
        };
        arrays.extend([
            one("contact_pressure", &s.pressure),
            one("contact_gap", &s.gap),
            one("contact_status", &s.status),
        ]);
        arrays.extend(s.friction.iter().flat_map(FrictionFields::arrays));
        arrays
    }
}

/// The analysis of a case with ties or preloads takes the supernodal factor in the place of the envelope: only that one goes with the
/// size of a real part, and the sparse and the preconditioned solvers do not go with ties.
pub(super) fn analysis(analysis: SolidAnalysis, setup: Option<&BodiesSetup>) -> SolidAnalysis {
    match analysis {
        SolidAnalysis::Static(mut o) if setup.is_some_and(|s| !s.ties.is_empty() || !s.preloads.is_empty()) => {
            if o.solver == StaticSolver::Direct {
                o.solver = StaticSolver::SupernodalDirect;
            }
            SolidAnalysis::Static(o)
        }
        other => other,
    }
}

/// Solves a case with contacts or preloads; `None` for a case without either.
pub(super) fn solve_contacts(setup: &mut SolidSetup) -> Result<Option<(SolidResult, SolveReport)>, Vec<Diagnostic>> {
    if setup.bodies.as_ref().is_some_and(|b| !b.preloads.is_empty()) {
        return solve_preloads(setup).map(Some);
    }
    let Some(bodies) = setup.bodies.as_ref().filter(|b| !b.contacts.is_empty()) else {
        return Ok(None);
    };
    let failed = |e: FemError| {
        let key = match temperature::key_of(setup, &e) {
            "solver" => "contacts",
            key => key,
        };
        vec![at_table(&setup.text, key, bodies.told(&e))]
    };
    let pairs = bodies.pairs();
    let names = bodies.names();
    let (solved, last) = match &bodies.stages {
        None => {
            let run = || contact::solve(&setup.model, &[], &[], &pairs, &bodies.options);
            let solved = progress::told(&names, None, &setup.model, run);
            (solved.map_err(failed)?, None)
        }
        Some(s) => {
            let models = s.models(&setup.model);
            let run = || stages::solve(&models, &pairs, &bodies.options, None);
            let solved = progress::told(&names, None, &setup.model, run).map_err(failed)?;
            (solved, models.into_iter().last())
        }
    };
    let model = last.as_ref().unwrap_or(&setup.model);
    let fields = contact_fields(model, bodies, &pairs, &solved, None).map_err(failed)?;
    let report = contact_report(&solved.result, bodies);
    if let Some(b) = &mut setup.bodies {
        b.solved = Some(fields);
    }
    // what is told of the loads is that of the end of the last stage
    if let Some(m) = last {
        setup.model = m;
    }
    Ok(Some((solved.result, report)))
}

/// The pressure in the ties with an interference, from the static `result` (ADR 1793 D5, D6); nothing without one.
pub(super) fn press_ties(setup: &mut SolidSetup, result: &SolidResult) -> Result<(), Vec<Diagnostic>> {
    let Some(bodies) = setup.bodies.as_mut() else {
        return Ok(());
    };
    for tie in &bodies.pressed {
        let p = tie_pressure(&setup.model, result, &tie.first, &tie.normals)
            .map_err(|e| vec![diag(&setup.text, &format!("ties.{}", tie.name), e.to_string())])?;
        bodies.tie_pressure.resize(setup.model.mesh().nodes().len(), 0.0);
        for &(node, x) in &p.nodes {
            // a node on two such ties keeps the larger pull or push
            if x.abs() > bodies.tie_pressure[node].abs() {
                bodies.tie_pressure[node] = x;
            }
        }
        let (largest, at) = max_by_index(p.nodes.iter().map(|n| n.1));
        let (smallest, low) = max_by_index(p.nodes.iter().map(|n| -n.1));
        let node = |i: Option<usize>| i.map(|i| p.nodes[i].0);
        let said = [
            ("normal_force", json!(p.force)),
            ("mean_pressure", json!(p.force / p.area)),
            ("largest_pressure", json!(largest)),
            ("largest_pressure_node", json!(node(at))),
            ("smallest_pressure", json!(-smallest)),
            ("smallest_pressure_node", json!(node(low))),
            ("tension_share", json!(p.tension_share)),
        ];
        for (key, value) in said {
            bodies.ties[&tie.name][key] = value;
        }
    }
    Ok(())
}

/// What the report says of a contact solve.
fn contact_report(result: &SolidResult, bodies: &BodiesSetup) -> SolveReport {
    let stats = result.stats();
    SolveReport {
        solver: stats.map_or(String::new(), |s| s.solver().to_string()),
        iterations: stats.map_or(0, |s| s.iterations()),
        restarts: 0,
        relative_residual: stats.map_or(0.0, |s| s.relative_residual()),
        shift: None,
        breakdowns: Vec::new(),
        factor: Some(bodies.options.factor),
    }
}

/// Tightens the sections of a case, locks them and solves with its loads (ADR 1697). The model of the setup becomes the one
/// in service, whose sections are cut.
fn solve_preloads(setup: &mut SolidSetup) -> Result<(SolidResult, SolveReport), Vec<Diagnostic>> {
    let (Some(bodies), SolidAnalysis::Static(options)) = (&setup.bodies, &setup.analysis) else {
        return Err(vec![at_table(&setup.text, "preloads", "applies to a static analysis")]);
    };
    let failed = |e: FemError| {
        let key = match temperature::key_of(setup, &e) {
            "solver" => bodies.table(),
            key => key,
        };
        vec![at_table(&setup.text, key, bodies.told(&e))]
    };
    let pairs = bodies.pairs();
    let preloads: Vec<_> = bodies.preloads.iter().map(|p| p.preload.clone()).collect();
    let (model, sections, result, report, fields) = if pairs.is_empty() {
        let run = |m: &SolidModel, f: &[NodalForceAt]| solve_static_report(m, &[], f, options);
        let r = preload::solve(&setup.model, &preloads, run, |(r, _)| r).map_err(failed)?;
        (r.model, r.sections, r.service.0, r.service.1, None)
    } else {
        let mut last = None;
        let mut tightened = None;
        let names = bodies.names();
        let mut parts = ["tightening", "under load"].into_iter();
        let run = |m: &SolidModel, f: &[NodalForceAt]| {
            progress::told(&names, parts.next(), m, || match (&bodies.stages, tightened.take()) {
                (None, _) => contact::solve(m, &[], f, &pairs, &bodies.options),
                // ADR 1698: the tightening is a stage of its own, and the loads go on from its end
                (Some(_), None) => {
                    let r = stages::tighten(m, f, &pairs, &bodies.options)?;
                    tightened = Some(stages::released(&r));
                    Ok(r)
                }
                (Some(s), Some(end)) => {
                    let models = s.models(m);
                    let r = stages::solve(&models, &pairs, &bodies.options, Some(&end));
                    last = models.into_iter().last();
                    r
                }
            })
        };
        let r = preload::solve(&setup.model, &preloads, run, |c| &c.result).map_err(failed)?;
        let model = last.unwrap_or(r.model);
        let earlier = bodies.stages.as_ref().map(|_| &r.tightened);
        let fields = contact_fields(&model, bodies, &pairs, &r.service, earlier).map_err(failed)?;
        let report = contact_report(&r.service.result, bodies);
        (model, r.sections, r.service.result, report, Some(fields))
    };
    setup.model = model;
    if let Some(b) = &mut setup.bodies {
        b.solved = fields;
        for (p, state) in b.preloads.iter_mut().zip(sections) {
            p.state = Some(state);
        }
    }
    Ok((result, report))
}

/// The nodal arrays and the entries of the report of the contact solve `solved`, whose path began with `earlier`.
fn contact_fields(
    model: &SolidModel,
    bodies: &BodiesSetup,
    pairs: &[ContactPair],
    solved: &contact::ContactResult,
    earlier: Option<&contact::ContactResult>,
) -> rcfd_fem::Result<ContactFields> {
    let set = ContactSet::new(model, pairs, &bodies.options)?;
    let pressures = set.nodal_pressures(&solved.nodes)?;
    let n = model.mesh().nodes().len();
    let (mut pressure, mut gap, mut status) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    let mut contacts = Map::new();
    for (k, (name, pair)) in bodies.contacts.iter().enumerate() {
        let of_pair = || solved.nodes.iter().zip(&pressures).filter(|(s, _)| s.pair == k);
        for (s, p) in of_pair() {
            // a node on the first surfaces of two contacts keeps the state that is more closed
            let state = match (s.gap, s.force > 0.0) {
                (_, true) => 2.0,
                (Some(_), false) => 1.0,
                (None, false) => 3.0,
            };
            if status[s.node] != 2.0 {
                (pressure[s.node], gap[s.node], status[s.node]) = (*p, s.gap.unwrap_or(0.0), state);
            }
        }
        let gaps = || of_pair().filter_map(|(s, _)| s.gap);
        let (largest, at) = max_by_index(of_pair().map(|(_, p)| *p));
        let node = at.and_then(|i| of_pair().nth(i)).map(|(s, _)| s.node);
        let known = |x: f64| x.is_finite().then_some(x);
        let said = json!({
            "force": solved.forces[k],
            "normal_force": of_pair().map(|(s, _)| s.force).sum::<f64>(),
            "largest_pressure": known(largest),
            "largest_pressure_node": node,
            "smallest_gap": known(gaps().fold(f64::INFINITY, f64::min)),
            "largest_gap": known(gaps().fold(f64::NEG_INFINITY, f64::max)),
            "nodes": of_pair().count(),
            "closed_nodes": of_pair().filter(|(s, _)| s.force > 0.0).count(),
            "penalty": pair.penalty,
        });
        contacts.insert(name.clone(), said);
    }
    let friction = match &bodies.stages {
        None => None,
        Some(s) => s.fields(&set, bodies, solved, earlier, &mut contacts)?,
    };
    let steps = solved.steps.iter().map(|s| {
        let mut said = json!({
            "load_factor": s.load_factor,
            "solves": s.solves.len(),
            "iterations": s.solves.iter().map(|x| x.residuals.len() - 1).sum::<usize>(),
            "penetration": s.solves.last().map(|x| x.penetration),
            "force": s.nodes.iter().map(|x| x.force).sum::<f64>(),
        });
        if bodies.stages.is_some() {
            said["stage"] = json!(s.stage);
        }
        said
    });
    Ok(ContactFields {
        pressure,
        gap,
        status,
        steps: steps.collect(),
        contacts: Value::Object(contacts),
        friction,
    })
}

/// Adds the entries `ties`, `preloads`, `contacts` and `contact_steps` of the report; nothing without the tables.
pub(super) fn add_to_report(r: &mut Map<String, Value>, setup: &SolidSetup) {
    let Some(b) = &setup.bodies else { return };
    if !b.ties.is_empty() {
        r.insert("ties".into(), Value::Object(b.ties.clone()));
    }
    for tie in &b.pressed {
        let share = f64_at(&b.ties[&tie.name], "tension_share");
        if share > TENSION_SHARE {
            let m = format!(
                "ties.{}: {:.3} of its area is under tension: the joint would open there, which a tie does not show; use \
                 [contacts.<name>] with the same interference. This share can be wrong where the cells of the two surfaces do not \
                 match, most of all on round surfaces with heat, and with node_to_surface: the pressure at single nodes is not \
                 reliable there, judge mean_pressure",
                tie.name, share
            );
            super::shell_sections::warn(r, m);
        }
    }
    if !b.preloads.is_empty() {
        r.insert("preloads".into(), super::preloads::report(&b.preloads));
    }
    if let Some(s) = &b.solved {
        r.insert("contacts".into(), s.contacts.clone());
        r.insert("contact_steps".into(), s.steps.clone());
    }
}
