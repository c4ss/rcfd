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

use super::place_gaps::{self, GivenGap};
use super::preloads::{preload_schema, PreloadSetup};
use super::stages::{self, FrictionFields, Stages};
use super::states_contact::{self, FoundStates, StatePath};
use super::*;
use rcfd_fem::constraint::{parts, Prescribed};
use rcfd_fem::contact::approach::{self, Approach, Until};
use rcfd_fem::contact::condense::Condense;
use rcfd_fem::contact::fields::loose_bodies;
use rcfd_fem::contact::{self, ContactOptions, ContactPair, ContactSet, QuadraticContactor, Target};
use rcfd_fem::loads::NodalForceAt;
use rcfd_fem::preload::{self, CutModel, Section};
use rcfd_fem::tie::{add_tie, assemble_parts, tie_pressure, TieMethod, TieOptions};
use rcfd_io::vtk::FeArray;
use rcfd_linalg::factor_file::{FactorFolder, FactorStore};
use std::collections::BTreeMap;

/// The tables of this module.
const TABLES: [&str; 5] = ["bodies", "contact_solver", "contacts", "preloads", "ties"];

/// The keys of a box; the others of `[bodies.<name>]` are those of a file.
const BOX_KEYS: [&str; 4] = ["element", "origin", "lengths", "divisions"];
const FILE_KEYS: [&str; 3] = ["file", "quadratic", mesh_order::KEY];

/// The tables a contact and a preload do not go with, beside those no table of this module goes with.
pub(super) const NOT_WITH_CONTACTS: [&str; 7] = [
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
    /// What each contact has of a gap by the place, in the order of `contacts` (ADR 1742); `None` for a length.
    pub(super) given_gaps: Vec<Option<GivenGap>>,
    /// `contact_solver.open_start` (ADR 1742).
    pub open_start: bool,
    /// The stages of the loading, for a case that needs its path (ADR 1698); `None` for any other.
    pub(super) stages: Option<Stages>,
    /// The way to the states of `[fatigue.states]` (ADR 1737).
    pub(super) path: StatePath,
    /// What the solves of those states found; `None` before them and in any other case.
    pub(super) found: Option<FoundStates>,
    /// How the surfaces of the contacts and ties lie to each other in the mesh (ADR 1779).
    pub(super) fits: Vec<JointFit>,
    /// The result of the contact solve; `None` before it and without a contact.
    pub(super) solved: Option<ContactFields>,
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

/// A node of a tie whose area is below this share of that of its neighbours is left out of the extremes of the pressure
/// (ADR 1815 D5).
const LEAST_AREA: f64 = 0.05;

/// The result of a contact solve at the nodes, and what the report says of it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct ContactFields {
    pub(super) pressure: Vec<f64>,
    gap: Vec<f64>,
    pub(super) status: Vec<f64>,
    /// The share of the area of a node that lies opposite, where a contact cuts its faces (F-1699); 0 off its first surface.
    pub(super) covered: Option<Vec<f64>>,
    pub(super) contacts: Value,
    pub(super) steps: Value,
    friction: Option<FrictionFields>,
    /// How the bodies came to touch, one entry per solve with a body that did not (ADR 1742).
    open_start: Vec<Value>,
    /// What [`circles`] says of the tightening and of this solve.
    pub(super) circles: Vec<Value>,
    /// [`contact::NewtonSolve::other_faces`] of the last solve.
    other_faces: Option<(usize, f64)>,
    /// What became of the key `condense`, when it is given.
    pub(super) condensed: Option<Value>,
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
            mesh_order::KEY,
            Schema::enumeration("linear", &["linear", "file"])
                .doc("file takes the cells of a .msh as they are, with the nodes in the middle of curved edges"),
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
        .field(
            "interference",
            metres().doc("Overlap added to that of the meshes: a length, or an expression of the place"),
        )
        .field(
            "gap",
            metres().doc("Gap added to that of the meshes: a length, or an expression of the place"),
        )
        .field(
            "table",
            Schema::string("").doc(
                "A CSV file with one or two of the columns x, y, z, r, theta, s and the column gap or interference, in the \
                 place of those keys",
            ),
        )
        .field(
            "axis",
            Schema::list(Schema::float(0.0))
                .doc("The axis that r, theta and s of the expression or the table are about (3 numbers)"),
        )
        .field("axis_point", len3().doc("A point of the axis (3 lengths); empty = the origin"))
        .field(
            "drawn_distance",
            Schema::enumeration("count", &["count", "ignore"])
                .doc(
                    "ignore takes the two surfaces as lying on each other in the mesh, so that a fit has the interference given \
                     and no more, also where the faces do not match on a round surface; a gap or a crown in the mesh is ignored \
                     too; needs contact_solver.sliding = \"small\"",
                )
                .hash_omit_default()
                .write_omit_default(),
        )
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
        )
        .field(
            "open_start",
            Schema::boolean(false).doc("A body that touches nothing at the start is brought to touch by its load"),
        )
        .field(
            "symmetric_points",
            Schema::boolean(false).doc(
                "On faces of 10-node tetrahedra the contact is summed at 12 points that treat the corners alike, which steadies \
                 the pressure where the faces of the two bodies do not match",
            ),
        )
        .field(
            "sliding",
            Schema::enumeration("finite", &["finite", "small"])
                .doc(
                    "small keeps for every contact point the place opposite and the normal of the undeformed model, for bodies \
                     that slide by at most a fifth of a face: without friction there is then a single answer, whatever the \
                     load steps; finite looks for the place in the deformed state",
                )
                .hash_omit_default()
                .write_omit_default(),
        )
        .field(
            "condense",
            Schema::enumeration("off", &["off", "on", "auto"]).doc(
                "on factors the bodies once and iterates on their contact nodes only; auto does so where that is \
                 estimated to be faster; off factors all in every iteration",
            ),
        )
        .field(
            "condensed_factor",
            Schema::enumeration("memory", &["memory", "file"])
                .doc(
                    "file keeps the factor of the condensed bodies in a file of the run, which goes when the run ends: much less \
                     memory, the same results, and more time; needs condense",
                )
                .hash_omit_default()
                .write_omit_default(),
        );
    let solver = states_contact::fields(solver);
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

    /// The files `[bodies]` and `[contacts]` read, `(key, file)`, for a caller that confines them before the mesh is read.
    pub fn body_files(&self) -> Vec<(String, String)> {
        let Some(b) = &self.bodies else {
            return Vec::new();
        };
        let file = |name: String| {
            let file = str_at(&b["bodies"][&name], "file").to_string();
            (!file.is_empty()).then(|| (format!("bodies.{name}.file"), file))
        };
        let mut files: Vec<(String, String)> = self.body_names().into_iter().filter_map(file).collect();
        files.extend(self.gap_tables());
        files
    }

    /// The meshes of `[bodies]` side by side, with the element set `all`; `None` without the table.
    pub(super) fn body_mesh(&self, d: &Value, said: &mut Vec<Diagnostic>) -> Option<Result<SolidMesh, Diagnostic>> {
        let names = self.body_names();
        if names.is_empty() {
            return None;
        }
        Some(self.assembled(d, &names, said))
    }

    fn assembled(&self, d: &Value, names: &[String], said: &mut Vec<Diagnostic>) -> Result<SolidMesh, Diagnostic> {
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
            // the table of this body in the place of `[mesh]`, in the key and in the text
            let of_body = |e: Diagnostic| {
                let table = format!("bodies.{name}");
                let path = e.path.replacen("mesh", &table, 1);
                diag(
                    &self.text,
                    &path,
                    e.message
                        .replace("mesh.element_order", &format!("{table}.element_order"))
                        .replace("mesh.quadratic", &format!("{table}.quadratic")),
                )
            };
            let mut own = Vec::new();
            let mesh = self.one_mesh(&one, &mut own).map_err(of_body)?;
            said.extend(own.into_iter().map(of_body));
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
            // ADR 1737: the states of [fatigue.states] are static solves, with contacts and preloads too
            let taken = |k: &str| k == "fatigue" && self.fatigue_states();
            for k in ALL_ANALYSES
                .iter()
                .chain(&temperature::REFUSED_TABLES)
                .filter(|k| self.given(k) && !taken(k))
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
            let order = &self.raw["bodies"][&name];
            out.extend(self.element_order_error(&format!("bodies.{name}"), order, from_file));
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
        if v["contact_solver"]["condensed_factor"] == "file" && v["contact_solver"]["condense"] == "off" {
            let m = "\"file\" needs `condense = \"on\"` or \"auto\": without it there is no such factor";
            out.push(diag(t, "contact_solver.condensed_factor", m));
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
            if v["contacts"][&name]["drawn_distance"] == "ignore" {
                if v["contact_solver"]["sliding"] != "small" {
                    let m = "\"ignore\" needs `sliding = \"small\"` in [contact_solver], which keeps the places of the mesh";
                    out.push(diag(t, &at("drawn_distance"), m));
                }
                if self.given(&at("gap")) {
                    out.push(diag(t, &at("gap"), place_gaps::NOT_IGNORED));
                }
            }
        }
        out.extend(self.place_errors(v));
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
            out.extend(self.state_path_errors(v));
        } else if self.yielding.is_some() {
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
    /// the tables. `held` are the displacements that a cut-out prescribes (ADR 1741).
    pub(super) fn bodies_setup(
        &self,
        model: &mut SolidModel,
        held: &[Prescribed],
    ) -> Result<Option<BodiesSetup>, Vec<Diagnostic>> {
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
            given_gaps: Vec::new(),
            open_start: v["contact_solver"]["open_start"] == true,
            stages: None,
            path: self.state_path(&v["contact_solver"]),
            found: None,
            fits: Vec::new(),
            solved: None,
        };
        self.place_gaps(&v["contacts"], model, &mut setup)?;
        setup.stages = self.stages(&v["contact_solver"], &setup.contacts);
        if held.is_empty() {
            self.refuse_loose(model, &setup, "nothing holds it")?;
        } else {
            let mut with_cut = model.clone();
            for p in held {
                let row = vec![LinearTerm::new(p.node, p.component, 1.0)];
                with_cut
                    .add_constraint(Constraint::linear(row, p.value))
                    .map_err(|e| vec![at_table(t, cut_out::TABLE, e.to_string())])?;
            }
            self.refuse_loose(&with_cut, &setup, "nothing holds it")?;
        }
        setup.preloads = self.preload_sections(&v["preloads"], model.mesh())?;
        if !setup.preloads.is_empty() {
            // ADR 1697: while the sections are tightened their two sides move apart
            let sections = setup.sections_on(t, model)?;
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
        let judge = if setup.open_start {
            // ADR 1742 D6: a body on a surface may start open
            approach::out_of_contact
        } else {
            loose_bodies
        };
        let loose = judge(model, &setup.pairs(), &setup.options).map_err(refused)?;
        if !loose.is_empty() {
            let part_of = parts(model);
            let named = |&root: &usize| {
                let name = body_name(model.mesh(), &part_of, root);
                let table = name.iter().map(|n| format!("bodies.{n}")).find(|key| self.given(key));
                let body = name.map_or(format!("the body of node {root}"), |n| format!("body '{n}'"));
                let m =
                    "it can move as a rigid body, which no constraint, tie or closed contact prevents. A contact that \
                         is open at the start holds nothing; one that should just touch needs a small interference, and \
                         contact_solver.open_start lets the load close it";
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
                .friction(f64_at(c, "friction"))
                .ignore_drawn(c["drawn_distance"] == "ignore");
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
        let mut options = ContactOptions::new(self.yielding_steps().unwrap_or(count("steps", 1)), tolerance)
            .newton(NewtonOptions::new(1).max_iterations(iterations))
            .factor(DirectFactor::SupernodalNestedDissection)
            .quadratic_contactor(QuadraticContactor::Mortar);
        if rough {
            // ADR 1698: the limit of friction settles in the updates, and the points that slide change with it
            options = options.max_augmentations(400).max_cycles(200);
        }
        options = options.symmetric_points(solver["symmetric_points"] == true);
        options = options.small_sliding(solver["sliding"] == "small");
        options = options.condense(match solver["condense"].as_str() {
            Some("on") => Condense::On,
            Some("auto") => Condense::Auto,
            _ => Condense::Off,
        });
        if solver["condensed_factor"] == "file" {
            // a run puts it into its folder when that is there
            options.condensed_factor = FactorStore::File(FactorFolder {
                path: std::env::temp_dir(),
                free: memory::free_disk,
            });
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
pub(super) fn body_name(mesh: &SolidMesh, part_of: &[Option<usize>], root: usize) -> Option<String> {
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

/// `text` with the names of the bodies in the place of their smallest nodes.
pub(super) fn name_bodies(model: &SolidModel, text: String) -> String {
    let Some((before, after)) = text.split_once("the body of node ") else {
        return text;
    };
    let digits = after.find(|c: char| !c.is_ascii_digit()).unwrap_or(after.len());
    let named = after[..digits].parse().ok();
    match named.and_then(|root| body_name(model.mesh(), &parts(model), root)) {
        Some(name) => format!("{before}body '{name}'{}", &after[digits..]),
        None => text,
    }
}

impl BodiesSetup {
    /// Puts a factor that goes to a file into `folder` (ADR 1866 D4).
    pub(super) fn factor_file_in(&mut self, folder: &Path) {
        if let FactorStore::File(f) = &mut self.options.condensed_factor {
            f.path = folder.to_path_buf();
        }
    }

    /// The contact solve; with `open_start` a body may start open, and what brought it to touch is added to `opened`. The
    /// values `held` of a cut-out do not go with `open_start`, which is refused at the key.
    pub(super) fn solve(
        &self,
        model: &SolidModel,
        held: &[Prescribed],
        forces: &[NodalForceAt],
        pairs: &[ContactPair],
        until: Until,
        opened: &mut Vec<Value>,
    ) -> rcfd_fem::Result<contact::ContactResult> {
        if !self.open_start {
            let options = self.options.clone().leave_out_given(!held.is_empty());
            return contact::solve(model, held, forces, pairs, &options);
        }
        let (solved, way) = approach::solve(model, forces, pairs, &self.options, until)?;
        if !way.bodies.is_empty() {
            opened.push(open_start_report(model, &way, until));
        }
        Ok(solved)
    }

    pub(super) fn names(&self) -> Vec<String> {
        self.contacts.iter().map(|(name, _)| name.clone()).collect()
    }

    pub(super) fn pairs(&self) -> Vec<ContactPair> {
        self.contacts.iter().map(|(_, p)| p.clone()).collect()
    }

    /// The sections of `[preloads]`, or the refusal of the first one that `model` can not be cut at, at its table.
    pub(super) fn sections_on(&self, text: &str, model: &SolidModel) -> Result<Vec<Section>, Vec<Diagnostic>> {
        let mut sections = Vec::new();
        for p in &self.preloads {
            sections.push(p.preload.section.clone());
            // each with those before it, so that the refusal is at the table of the one it is about
            CutModel::new(model, &sections)
                .map_err(|e| vec![diag(text, &format!("preloads.{}", p.name), e.to_string())])?;
        }
        Ok(sections)
    }

    /// The table to blame for an error of the solve.
    pub(super) fn table(&self) -> &'static str {
        match (self.contacts.is_empty(), self.ties.is_empty()) {
            (false, _) => "contacts",
            (true, false) => "ties",
            (true, true) if !self.preloads.is_empty() => "preloads",
            (true, true) => "bodies",
        }
    }

    /// The text of a library error, with the names of the contacts in the place of their numbers.
    pub(super) fn told(&self, e: &FemError) -> String {
        progress::named(e.to_string(), &self.names())
    }

    /// Adds the entry `ties` of the report; nothing without one.
    pub(super) fn add_ties(&self, r: &mut Map<String, Value>) {
        if !self.ties.is_empty() {
            r.insert("ties".into(), Value::Object(self.ties.clone()));
        }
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
        arrays.extend(s.covered.iter().map(|c| one("contact_covered", c)));
        arrays.extend(s.friction.iter().flat_map(FrictionFields::arrays));
        arrays
    }
}

/// The analysis of a case with ties or preloads takes the supernodal factor in the place of the envelope: only that one goes with the
/// size of a real part, and the sparse solver does not go with ties.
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
    if setup.yielding.is_some() {
        return yielding::solve(setup).map(Some);
    }
    if let Some(b) = &mut setup.bodies {
        b.options.keep = checkpoint::current();
    }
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
        vec![at_table(&setup.text, key, name_bodies(&setup.model, bodies.told(&e)))]
    };
    let pairs = bodies.pairs();
    let names = bodies.names();
    let mut opened = Vec::new();
    let (solved, last) = match &bodies.stages {
        None => {
            let held = cut_out::prescribed(setup);
            let run = || bodies.solve(&setup.model, held, &[], &pairs, Until::Touching, &mut opened);
            let solved = progress::told(&names, None, &setup.model, run);
            (solved.map_err(failed)?, None)
        }
        Some(s) => {
            let models = s.models(&setup.model);
            let run = || stages::solve(&models, &[], &pairs, &bodies.options, None);
            let solved = progress::told(&names, None, &setup.model, run).map_err(failed)?;
            (solved, models.into_iter().last())
        }
    };
    let model = last.as_ref().unwrap_or(&setup.model);
    let mut fields = contact_fields(model, bodies, bodies.stages.as_ref(), &pairs, &solved, None).map_err(failed)?;
    fields.open_start = opened;
    fields.circles = circles(None, &solved, bodies.stages.is_some());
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

/// What the report says of the bodies that came to touch in one solve (ADR 1742 D8).
fn open_start_report(model: &SolidModel, way: &Approach, until: Until) -> Value {
    let part_of = parts(model);
    let of = |m: &approach::Moved| {
        let name = body_name(model.mesh(), &part_of, m.body).unwrap_or_else(|| format!("node {}", m.body));
        (name, json!({"moved": m.by}))
    };
    let mut said = json!({
        "bodies": way.bodies.iter().map(of).collect::<Map<String, Value>>(),
        "solves": way.solves,
        "share_held": way.share,
        "share_held_in_result": if way.held { way.share } else { 0.0 },
    });
    if until != Until::Touching {
        said["while"] = json!("tightening");
    }
    said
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
        // a node with almost no area has no pressure to go by, but its force counts (ADR 1815 D5)
        let (kept, left): (Vec<usize>, Vec<usize>) = (0..p.nodes.len()).partition(|&i| p.area_shares[i] >= LEAST_AREA);
        let outline = outline_nodes(setup.model.mesh(), &tie.first);
        let inside: Vec<usize> = kept
            .iter()
            .copied()
            .filter(|&i| !outline.contains(&p.nodes[i].0))
            .collect();
        let extreme = |of: &[usize], sign: f64| {
            let (x, at) = max_by_index(of.iter().map(|&i| sign * p.nodes[i].1));
            (at.map(|_| sign * x), at.map(|i| p.nodes[of[i]].0))
        };
        let ((largest, at), (smallest, low)) = (extreme(&kept, 1.0), extreme(&kept, -1.0));
        let (_, strongest) = max_by_index(left.iter().map(|&i| p.forces[i].abs()));
        let strongest = strongest.map(|i| left[i]);
        let said = [
            ("normal_force", json!(p.force)),
            ("mean_pressure", json!(p.force / p.area)),
            ("largest_pressure", json!(largest)),
            ("largest_pressure_node", json!(at)),
            ("smallest_pressure", json!(smallest)),
            ("smallest_pressure_node", json!(low)),
            ("largest_pressure_inside", json!(extreme(&inside, 1.0).0)),
            ("smallest_pressure_inside", json!(extreme(&inside, -1.0).0)),
            (
                "left_out",
                json!({
                    "nodes": left.len(),
                    "largest_force": strongest.map(|i| p.forces[i]),
                    "largest_force_node": strongest.map(|i| p.nodes[i].0),
                }),
            ),
            ("tension_share", json!(p.tension_share)),
        ];
        for (key, value) in said {
            bodies.ties[&tie.name][key] = value;
        }
    }
    Ok(())
}

/// What the report says of a contact solve.
pub(super) fn contact_report(result: &SolidResult, bodies: &BodiesSetup) -> SolveReport {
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
        vec![at_table(&setup.text, key, name_bodies(&setup.model, bodies.told(&e)))]
    };
    let pairs = bodies.pairs();
    let preloads: Vec<_> = bodies.preloads.iter().map(|p| p.preload.clone()).collect();
    let (model, sections, result, report, fields) = if pairs.is_empty() {
        let run = |m: &SolidModel, f: &[NodalForceAt]| solve_static_report(m, &[], f, options);
        let r = preload::solve(&setup.model, &preloads, run, |(r, _)| r).map_err(failed)?;
        (r.model, r.sections, r.service.0, r.service.1, None)
    } else {
        if bodies.options.condense != Condense::Off {
            // ADR 1754 D1: one condensation serves the tightening and the loads
            let sections: Vec<_> = preloads.iter().map(|p| p.section.clone()).collect();
            let cut = CutModel::new(&setup.model, &sections).map_err(failed)?;
            bodies.options.kept_bodies.keep_also(cut.lengths());
        }
        let mut last = None;
        let mut tightened = None;
        let mut opened = Vec::new();
        let names = bodies.names();
        let mut parts = ["tightening", "under load"].into_iter();
        // ADR 1742 D11: a body that starts open stays on its springs while the sections are tightened
        let load = match bodies.open_start {
            true => approach::load_on_loose(&setup.model, &pairs, &bodies.options).map_err(failed)?,
            false => 0.0,
        };
        let mut untils = [Until::Held(load), Until::Touching].into_iter();
        // ADR 1764 D4
        let again = cost::condensed_again(setup);
        let say_again = |until| {
            if let (Until::Touching, Some(why)) = (until, &again) {
                progress::note(&format!("contact, under load: {why}"));
            }
        };
        let run = |m: &SolidModel, f: &[NodalForceAt]| {
            progress::told(&names, parts.next(), m, || match (&bodies.stages, tightened.take()) {
                (None, _) => {
                    let until = untils.next().unwrap_or(Until::Touching);
                    say_again(until);
                    bodies.solve(m, &[], f, &pairs, until, &mut opened)
                }
                // ADR 1698: the tightening is a stage of its own, and the loads go on from its end
                (Some(_), None) => {
                    let r = stages::tighten(m, f, &pairs, &bodies.options)?;
                    tightened = Some(stages::released(&r));
                    Ok(r)
                }
                (Some(s), Some(end)) => {
                    let models = s.models(m);
                    let r = stages::solve(&models, &[], &pairs, &bodies.options, Some(&end));
                    last = models.into_iter().last();
                    r
                }
            })
        };
        let r = preload::solve(&setup.model, &preloads, run, |c| &c.result).map_err(failed)?;
        let model = last.unwrap_or(r.model);
        let earlier = bodies.stages.as_ref().map(|_| &r.tightened);
        let fields = contact_fields(&model, bodies, bodies.stages.as_ref(), &pairs, &r.service, earlier);
        let mut fields = fields.map_err(failed)?;
        fields.open_start = opened;
        fields.circles = circles(Some(&r.tightened), &r.service, bodies.stages.is_some());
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

/// The pressure of a contact on the cut over that of the second row inside from which on it is told (F-1772, ADR 1828 D14).
const HIGH_AT_CUT: f64 = 2.0;

fn high_at_cut(name: &str, mean: f64, inside: f64) -> String {
    format!(
        "contacts.{name}: the mean pressure on the cut is {mean:.3e} Pa and {inside:.3e} Pa two rows inside. If the pressure \
         does not really rise there, the piece differs from the finished run, as in its interference or its cells: read no \
         stress or pressure near this cut"
    )
}

/// The warnings of [`contact_fields`] for the entries `contacts` of a solve, or of the state `state`.
pub(super) fn warn_at_cut(r: &mut Map<String, Value>, state: Option<&str>, contacts: &Value) {
    let of = state.map_or(String::new(), |s| format!("state '{s}': "));
    for (name, entry) in contacts.as_object().into_iter().flatten() {
        let at = &entry["pressure_at_cut"];
        if let (Some(mean), Some(inside)) = (at["mean"].as_f64(), at["inside"].as_f64()) {
            shell_sections::warn(r, of.clone() + &high_at_cut(name, mean, inside));
        }
    }
}

/// The nodal arrays and the entries of the report of the contact solve `solved` through `stages`, whose path began with
/// `earlier`.
pub(super) fn contact_fields(
    model: &SolidModel,
    bodies: &BodiesSetup,
    stages: Option<&Stages>,
    pairs: &[ContactPair],
    solved: &contact::ContactResult,
    earlier: Option<&contact::ContactResult>,
) -> rcfd_fem::Result<ContactFields> {
    let set = ContactSet::new(model, pairs, &bodies.options)?;
    let pressures = set.nodal_pressures(&solved.nodes)?;
    let n = model.mesh().nodes().len();
    let (mut pressure, mut gap, mut status) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    let mut covers: Option<Vec<f64>> = None;
    let mut contacts = Map::new();
    let small = bodies.options.small_sliding;
    let slid =
        ContactSet::beside(model, pairs, &bodies.options)?.slid(solved.result.displacement_values(), &solved.nodes)?;
    for (k, (name, pair)) in bodies.contacts.iter().enumerate() {
        let of_pair = || solved.nodes.iter().zip(&pressures).filter(|(s, _)| s.pair == k);
        for (s, p) in of_pair() {
            // a node on the first surfaces of two contacts keeps the state that is more closed
            // nor has one with a sliver opposite a force of its own, but the pressure of its neighbours (F-1699)
            let state = match (s.gap, s.force > 0.0) {
                (_, true) => 2.0,
                (None, _) if *p > 0.0 => 2.0,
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
        let normal_force: f64 = of_pair().map(|(s, _)| s.force).sum();
        let covered = set.covered(k);
        for ((s, _), (_, share)) in of_pair().zip(covered.iter().flatten()) {
            covers.get_or_insert_with(|| vec![0.0; n])[s.node] = *share;
        }
        let area: f64 = match &covered {
            Some(c) => c.iter().map(|(whole, _)| whole).sum(),
            None => of_pair().map(|(s, _)| s.area).sum(),
        };
        let closed: f64 = of_pair().filter(|(s, _)| s.force > 0.0).map(|(s, _)| s.area).sum();
        let outline = outline_nodes(model.mesh(), &pair.contactor);
        let inside = of_pair().filter(|(s, _)| !outline.contains(&s.node));
        let inside = inside.map(|(_, p)| *p).fold(f64::NEG_INFINITY, f64::max);
        let said = json!({
            "force": solved.forces[k],
            "normal_force": normal_force,
            "largest_pressure": known(largest),
            "largest_pressure_node": node,
            "largest_pressure_inside": inside.is_finite().then_some(inside),
            "area": area,
            "closed_area_share": closed / area,
            "mean_pressure": normal_force / area,
            "smallest_gap": known(gaps().fold(f64::INFINITY, f64::min)),
            "largest_gap": known(gaps().fold(f64::NEG_INFINITY, f64::max)),
            "nodes": of_pair().count(),
            "closed_nodes": of_pair().filter(|(s, _)| s.force > 0.0).count(),
            "penalty": pair.penalty,
        });
        contacts.insert(name.clone(), said);
        let left_out = solved.given.iter().filter(|(i, _)| solved.nodes[*i].pair == k);
        let given: Vec<(f64, f64)> = left_out.map(|(i, gap)| (gap.abs(), solved.nodes[*i].area)).collect();
        if !given.is_empty() {
            let (number, largest) = (given.len(), given.iter().fold(0.0f64, |m, g| m.max(g.0)));
            let without: f64 = given.iter().map(|g| g.1).sum();
            contacts[name.as_str()]["nodes_with_given_gap"] =
                json!({"number": number, "largest": largest, "area": without});
            progress::note(&format!(
                "contact {name}: {number} nodes are left out, {without:.2e} m2 of {area:.2e} m2, where the cut goes through both bodies \
                 and gives a gap or an overlap that no fair force can close, up to {largest:.2e} m"
            ));
        }
        // ADR 1828 D14
        let bears = |(s, p): (&contact::ContactNode, &f64)| {
            let closed = s.force > 0.0;
            (
                s.node,
                contact::Bears {
                    area: s.area,
                    pressure: *p,
                    closed,
                },
            )
        };
        let faces = model.mesh().surface_set(&pair.contactor).unwrap_or(&[]);
        let faces: Vec<Vec<usize>> = match solved.held.is_empty() {
            true => Vec::new(),
            false => faces.iter().map(|&f| model.mesh().face_nodes(f)).collect(),
        };
        let at_cut = contact::beside_held(&faces, &solved.held, &of_pair().map(bears).collect());
        if let Some([mean, inside]) = at_cut.filter(|[mean, inside]| *mean > HIGH_AT_CUT * inside) {
            contacts[name.as_str()]["pressure_at_cut"] = json!({"mean": mean, "inside": inside});
            progress::note(&high_at_cut(name, mean, inside));
        }
        if let (Some(way), Some(entry)) = (slid.get(k), contacts.get_mut(name)) {
            if small {
                entry["slid"] = json!({"length": way.length, "mean_edge_opposite": way.edge});
                entry["outline_treated"] = json!(covered.is_some());
            }
            if let Some(c) = &covered {
                entry["covered_area"] = json!(c.iter().map(|(whole, share)| whole * share).sum::<f64>());
                entry["nodes_with_the_pressure_of_neighbours"] = json!(set.leaning(k));
                entry["nodes_partly_covered"] = json!(c.iter().filter(|c| c.1 > 0.0 && c.1 < 1.0 - 1e-9).count());
            }
            if let Some((length, place)) = set.left_out(k) {
                entry["drawn_distance_left_out"] = json!({"largest": length, "place": place});
            }
            if way.lost > 0 && covered.is_none() {
                entry["points_beside_the_other_surface"] = json!({"number": way.lost, "slid": way.lost_by});
            }
        }
        if let (Some(Some(given)), Some(entry)) = (bodies.given_gaps.get(k), contacts.get_mut(name)) {
            given.add_to(entry);
        }
    }
    let friction = match stages {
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
        if stages.is_some() {
            said["stage"] = json!(s.stage);
        }
        said
    });
    Ok(ContactFields {
        pressure,
        gap,
        status,
        covered: covers,
        steps: steps.collect(),
        contacts: Value::Object(contacts),
        friction,
        open_start: Vec::new(),
        circles: Vec::new(),
        other_faces: solved.steps.last().and_then(|s| s.solves.last()?.other_faces),
        condensed: solved.condensation.as_ref().map(|c| {
            let mut v = json!({
                "condensed": c.refused.is_none(),
                "why_not": c.refused,
                "unknowns": c.unknowns.0,
                "contact_unknowns": c.unknowns.1,
                "dense_factors": c.dense_factors,
                "steps_between": c.steps,
                "reused": c.reused,
                "again": c.again,
            });
            let file = bodies.options.kept_bodies.in_file().filter(|_| c.refused.is_none());
            if let Some((bytes, seconds)) = file {
                v["factor_file"] = json!({"bytes": bytes, "read_seconds": seconds});
            }
            v
        }),
    })
}

/// The change of pressure over the largest one from which the report warns of points between two faces.
const NOT_SETTLED: f64 = 0.01;

/// Warns where the places opposite make the answer of a contact uncertain (F-1681, ADR 1765 amendment 2): bodies that slid
/// too far for `sliding = "small"`; points a little beside the other surface; and with `"finite"` points that rest on a
/// face where another is as near.
fn uncertain_places(r: &mut Map<String, Value>, b: &BodiesSetup, s: &ContactFields) {
    let small =
        "`sliding = \"small\"` in `[contact_solver]` keeps the places of the undeformed model and has one answer";
    let mut said = Vec::new();
    for (name, _) in &b.contacts {
        let entry = &s.contacts[name];
        let slid = &entry["slid"];
        let (length, edge) = (slid["length"].as_f64(), slid["mean_edge_opposite"].as_f64());
        if let (Some(length), Some(edge)) = (length, edge.filter(|e| *e > 0.0)) {
            if length > contact::SMALL_SLIDE * edge {
                said.push(format!(
                    "contacts.{name}: the bodies slid by {length:.3e} m, {:.0} % of the mean edge opposite (limit {:.0} %): too \
                     far for `sliding = \"small\"`, which keeps the places of the undeformed model; use \"finite\"",
                    100.0 * length / edge,
                    100.0 * contact::SMALL_SLIDE
                ));
            }
        }
        if let Some(number) = entry["nodes_partly_covered"].as_u64().filter(|n| *n > 0) {
            let leaning = &entry["nodes_with_the_pressure_of_neighbours"];
            said.push(format!(
                "contacts.{name}: {number} points of the first surface lie beside the other surface with a part of their faces; the \
                 contact takes the part that lies opposite, and {leaning} of them, with little opposite, take the pressure of their \
                 neighbours. `contact_covered` in the .vtu shows where"
            ));
        }
        let beside = &entry["points_beside_the_other_surface"];
        if let (Some(number), Some(by)) = (beside["number"].as_u64(), beside["slid"].as_f64()) {
            let then = match b.options.small_sliding {
                true => "outlines that match, or that differ by half a face or more, avoid it".to_string(),
                false => format!("which points do so can depend on the load steps; {small}"),
            };
            said.push(format!(
                "contacts.{name}: {number} points at the edge lie a little beside the other surface, slid by up to {by:.3e} m, and \
                 bear nothing, though most of their area may lie on it; {then}"
            ));
        }
    }
    if let Some((number, gap)) = s.other_faces {
        let of = |(name, pair): &(String, ContactPair)| {
            let largest = s.contacts[name]["largest_pressure"].as_f64().filter(|p| *p > 0.0)?;
            Some(pair.penalty * gap / largest)
        };
        let share = b.contacts.iter().filter_map(of).fold(0.0, f64::max);
        if number > 0 && share > NOT_SETTLED {
            said.push(format!(
                "contacts: {number} points rest on a face that was held to end the iterations, where another one is as near; \
                 on that one their gap would differ by up to {gap:.3e} m, so the pressure there is not settled; {small}"
            ));
        }
    }
    for m in said {
        shell_sections::warn(r, m);
    }
}

/// The nodes on the edges that only one face of the surface set has.
fn outline_nodes(mesh: &SolidMesh, set: &str) -> std::collections::BTreeSet<usize> {
    let mut edges: BTreeMap<[usize; 2], (usize, Vec<usize>)> = BTreeMap::new();
    for &f in mesh.surface_set(set).unwrap_or(&[]) {
        let nodes = mesh.face_nodes(f);
        let corners = if nodes.len() % 3 == 0 { 3 } else { 4 };
        for a in 0..corners {
            let (p, q) = (nodes[a], nodes[(a + 1) % corners]);
            let mut on = vec![p, q];
            on.extend(nodes.get(corners + a));
            edges.entry([p.min(q), p.max(q)]).or_insert((0, on)).0 += 1;
        }
    }
    edges.into_values().filter(|e| e.0 == 1).flat_map(|e| e.1).collect()
}

/// What the report says of the load steps that got out of a circle or off a border of two faces (F-1681, ADR 1765;
/// F-1678, ADR 1762), of the tightening and of the solve after it: the solves begun again, and the points that would now
/// have another face. With `searched`, for friction or metal that yields, no solve begins again. What follows a solve begun
/// again rests on its state, so its held faces are told as well.
pub(super) fn circles(
    tightened: Option<&contact::ContactResult>,
    solved: &contact::ContactResult,
    searched: bool,
) -> Vec<Value> {
    let mut found = searched;
    let mut said = Vec::new();
    let tightened = tightened.map(|t| ("tightening", t));
    for (during, r) in tightened.into_iter().chain([("under load", solved)]) {
        for (k, s) in r.steps.iter().enumerate() {
            let again = s.solves.iter().filter(|x| !x.step_lengths.is_empty()).count();
            found |= again > 0;
            let held = s.solves.last().and_then(|x| x.other_faces);
            let held = held.filter(|_| found);
            if again > 0 || held.is_some() {
                said.push(json!({
                    "while": during,
                    "load_step": k + 1,
                    "solves_begun_again": again,
                    "points_between_two_faces": held.map(|(number, gap)| json!({
                        "number": number,
                        "gap": gap,
                        "note": if number > 0 {
                            "the answer is one of several near each other: so many points would now take another face of the \
                             other surface, which changes their gap by up to so many metres"
                        } else {
                            "faces were held on the way; every point would take the same one now"
                        },
                    })),
                }));
            }
        }
    }
    said
}

/// Adds the entries `ties`, `preloads`, `contacts` and `contact_steps` of the report; nothing without the tables.
pub(super) fn add_to_report(r: &mut Map<String, Value>, setup: &SolidSetup) {
    let Some(b) = &setup.bodies else { return };
    b.add_ties(r);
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
        let states: Vec<_> = b.preloads.iter().filter_map(|p| p.state).collect();
        r.insert("preloads".into(), super::preloads::report(&b.preloads, &states));
    }
    if let Some(s) = &b.solved {
        r.insert("contacts".into(), s.contacts.clone());
        r.insert("contact_steps".into(), s.steps.clone());
        if !s.open_start.is_empty() {
            r.insert("open_start".into(), json!(s.open_start));
        }
        if !s.circles.is_empty() {
            r.insert("contact_out_of_circles".into(), json!(s.circles));
        }
        if let Some(c) = &s.condensed {
            r.insert("contact_condensation".into(), c.clone());
        }
        checkpoint::add_to_report(r);
    }
    place_gaps::warnings(r, b);
    if let Some(s) = &b.solved {
        warn_at_cut(r, None, &s.contacts);
        uncertain_places(r, b, s);
    }
}
