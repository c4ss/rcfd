//! F-1663 (ADR 1745): `[layout]`, a part that is cut out of the block of the mesh by its loads.
//!
//! `build` turns the box mesh, the constraints and the loads of the case into the problem of [`rcfd_fem::layout`]. The run
//! says a line for each round, keeps the state of the last one in a file, and ends early when it is asked to.

use super::*;
use rcfd_core::cancel;
use rcfd_core::vec3::unit;
use rcfd_fem::layout::heat::Heat;
use rcfd_fem::layout::mould::{Mould, Sweeps};
use rcfd_fem::layout::surface::{PartSurface, FREE};
use rcfd_fem::layout::{spread_force, Grid, Keep, Layout, LoadCase, Options, Outcome, Problem, Round, State};
use rcfd_io::stl::{write_ascii, StlSolid};
use rcfd_io::vtk::{fe_vtu_string, FeArray, FeCellBlock, VTK_HEXAHEDRON};
use rcfd_mesh::octree::SurfaceIndex;
use rcfd_mesh::shape_report::{shape_report, ShapeOptions};
use rcfd_mesh::surface::{diagnose, DiagOptions, TriSurface};
use std::time::Instant;

/// The table of this module.
pub(super) const TABLE: &str = "layout";
/// The file that keeps the last round.
const STATE_FILE: &str = "layout.state";
/// The first line of that file.
const STATE_FORMAT: &str = "rcfd-layout-state/1";
/// The tables that a case with `[layout]` may have.
const ALLOWED: [&str; 9] = [
    "title",
    "mesh",
    "node_sets",
    "materials",
    "constraints",
    "loads",
    "output",
    "temperature",
    TABLE,
];
/// The least number of cells across the smallest wall (D5).
const LEAST_CELLS: f64 = 3.0;
/// The largest ratio of the edges of a cell (D15).
const MOST_ASPECT: f64 = 2.0;
/// What the report says of every result (D14).
const A_START: &str =
    "This is the start of a design and not a finished part. Stress, buckling, fatigue and contact were \
                       not looked at.";

/// The refusal of every other mesh.
const NEEDS_A_BOX: &str = "[layout] needs a box of hex8: a part of another shape is a box with empty places";

/// The shape of a place of `[layout.full]` or `[layout.empty]`.
#[derive(Debug, Clone)]
enum Shape {
    Box {
        low: Vec3,
        high: Vec3,
    },
    Cylinder {
        origin: Vec3,
        axis: Vec3,
        radius: f64,
        axial: Option<[f64; 2]>,
    },
    Band {
        origin: Vec3,
        axis: Vec3,
        least: f64,
        most: f64,
    },
    File(TriSurface),
}

/// A place of the case.
#[derive(Debug, Clone)]
struct Place {
    shape: Shape,
    /// The place is what is not in the shape.
    outside: bool,
    keep: Keep,
}

impl Place {
    /// Whether a point is in the place.
    fn rule(&self) -> Box<dyn Fn(Vec3) -> bool + '_> {
        let outside = self.outside;
        match &self.shape {
            Shape::Box { low, high } => Box::new(move |p| (0..3).all(|a| p[a] >= low[a] && p[a] <= high[a]) != outside),
            Shape::Cylinder {
                origin,
                axis,
                radius,
                axial,
            } => Box::new(move |p| {
                let (h, r) = axial_radial(p, *origin, *axis);
                (r <= *radius && !axial.is_some_and(|[a, b]| h < a || b < h)) != outside
            }),
            Shape::Band {
                origin,
                axis,
                least,
                most,
            } => Box::new(move |p| {
                let r = axial_radial(p, *origin, *axis).1;
                (*least <= r && r <= *most) != outside
            }),
            Shape::File(surface) => {
                let index = SurfaceIndex::new(surface);
                Box::new(move |p| index.inside(p) != outside)
            }
        }
    }
}

/// The layout of a built case.
#[derive(Debug, Clone)]
pub struct LayoutSetup {
    /// The problem and its options.
    pub layout: Layout,
    /// The names of the load cases, in the order of the problem.
    pub case_names: Vec<String>,
    /// The density of the material, kg/m^3; 0 if the case gives none.
    pub density: f64,
    /// The state file of a run to go on with.
    continue_from: Option<PathBuf>,
    /// What tells this problem from another one.
    mark: String,
    /// `output.surface`: the file of the smooth surface; empty for none.
    pub surface_file: String,
    /// The places of the case, in the order in which they are applied.
    places: Vec<Place>,
    /// The node sets of the holds and the loads, which become regions of the surface.
    sets: Vec<(String, Vec<usize>)>,
}

impl LayoutSetup {
    /// The part of `end` as a closed surface with named regions (ADR 1745 amendment 5).
    pub fn surface(&self, end: &Outcome) -> rcfd_fem::error::Result<PartSurface> {
        let rules: Vec<_> = self.places.iter().map(|p| (p.rule(), p.keep)).collect();
        let keep = |p: Vec3| {
            let last = rules.iter().rev().find(|(inside, _)| inside(p));
            last.map_or(Keep::Design, |(_, keep)| *keep)
        };
        self.layout.surface(&end.densities, &self.sets, Some(&keep))
    }
}

/// A run of `[layout]`.
#[derive(Debug, Clone)]
pub struct LayoutRun {
    /// The setup.
    pub setup: SolidSetup,
    /// The state after the last round.
    pub state: State,
    /// The part and its compliances.
    pub outcome: Outcome,
    /// Whether the run was stopped before its last round.
    pub stopped: bool,
    /// The JSON report.
    pub report: Value,
    /// The files written.
    pub written: Vec<PathBuf>,
}

fn place_schema(doc: &str) -> Schema {
    let length = |doc: &str| Schema::float(0.0).dim(Dimension::LENGTH).doc(doc);
    Schema::object()
        .doc(doc)
        .field(
            "by",
            Schema::enumeration("box", &["box", "cylinder", "radius_band", "surface_file"])
                .doc("How the cells are chosen, by their centres"),
        )
        .field("box_min", len3().doc("box: the lower corner (3 lengths)"))
        .field("box_max", len3().doc("box: the upper corner (3 lengths)"))
        .field(
            "origin",
            len3().doc("cylinder, radius_band: a point on the axis; empty = the origin"),
        )
        .field(
            "axis",
            Schema::list(Schema::float(0.0)).doc("cylinder, radius_band: the direction (3 numbers); empty = [0, 0, 1]"),
        )
        .field("radius", length("cylinder: the radius (required)"))
        .field(
            "axial",
            Schema::list(Schema::float(0.0).dim(Dimension::LENGTH))
                .doc("cylinder: [h0, h1] along the axis from the origin; empty = unbounded"),
        )
        .field("r_min", length("radius_band: the inner radius (required)"))
        .field("r_max", length("radius_band: the outer radius (required)"))
        .field(
            "file",
            Schema::string("")
                .doc("surface_file: a closed surface (.stl or .obj), relative to the case file (required)"),
        )
        .field(
            "unit",
            Schema::string("").doc("surface_file: the unit of its coordinates, such as mm (required)"),
        )
        .field(
            "outside",
            Schema::boolean(false).doc("true: the cells that are not in the shape"),
        )
}

/// The schema of `[layout]`, as the table of an object.
pub fn layout_schema() -> Schema {
    let case = Schema::object()
        .doc("Loads that act together")
        .field(
            "loads",
            Schema::list(Schema::string("")).doc("The names of [loads] and [layout.forces] (required)"),
        )
        .field(
            "weight",
            Schema::float(1.0).doc("The weight of its compliance in the sum that is made small"),
        );
    let force = Schema::object()
        .doc("A total force on a node set, with its moment")
        .field("set", Schema::string("").doc("The node set (required)"))
        .field(
            "force",
            Schema::list(Schema::float(0.0).dim(Dimension::FORCE)).doc("The total force (3 forces); empty = none"),
        )
        .field(
            "at",
            len3().doc("The point it goes through (3 lengths); empty = the middle of the nodes"),
        )
        .field(
            "moment",
            Schema::list(Schema::float(0.0).unit("N m")).doc("A moment besides (3 numbers in N m); empty = none"),
        );
    let mould = Schema::object()
        .doc("A mould that must leave the part: no undercut, and walls with a draft")
        .field(
            "direction",
            Schema::list(Schema::float(0.0)).doc("The way it opens, along an axis of the block (3 numbers, required)"),
        )
        .field(
            "sides",
            Schema::int(2)
                .range(1.0, 2.0)
                .doc("2: a half leaves each way; 1: one tool leaves along direction, and the back is flat"),
        )
        .field(
            "draft",
            Schema::float(2.0)
                .range(0.0, 30.0)
                .doc("The smallest slope of the walls against the direction, degrees"),
        );
    let table = Schema::object()
        .doc("A part cut out of the block of the mesh: the material stays where it carries the loads")
        .field(
            "volume_share",
            Schema::float(0.0).doc("The volume of the part over that of the block without its empty places (required)"),
        )
        .field(
            "smallest_wall",
            Schema::float(0.0)
                .dim(Dimension::LENGTH)
                .doc("The thinnest wall, at least 3 cells (required)"),
        )
        .field(
            "rounds",
            Schema::int(80).range(10.0, 1000.0).doc("The number of rounds"),
        )
        .field(
            "continue_from",
            Schema::string("").doc("The layout.state of a run that was stopped, relative to the case file"),
        )
        .field(
            "cases",
            Schema::named(case).doc("The load cases; none = one case with all loads"),
        )
        .field(
            "forces",
            Schema::named(force).doc("Total forces on node sets, beside [loads]"),
        )
        .field(
            "full",
            Schema::named(place_schema("Cells that stay full")).doc("Places that stay full"),
        )
        .field(
            "empty",
            Schema::named(place_schema("Cells that stay empty"))
                .doc("Places that stay empty, also where they are full"),
        )
        .field("mould", mould)
        .field(
            "heat_weight",
            Schema::float(0.0)
                .doc("With [temperature]: the weight of twice the elastic energy of the heat; not given: the sum of the weights of the cases"),
        );
    Schema::object()
        .doc("The layout of a solid case file (F-1663, ADR 1745)")
        .field(TABLE, table)
}

/// The parsed file without `[layout]` and that table alone; `(None, None)` without it.
pub(super) fn split(raw: &Value) -> (Option<Value>, Option<Value>) {
    let Some(v) = raw.get(TABLE) else {
        return (None, None);
    };
    let mut main = raw.clone();
    if let Some(m) = main.as_object_mut() {
        m.remove(TABLE);
    }
    (Some(main), Some(json!({ TABLE: v })))
}

/// `main` without `output.surface`, or None if it has no such key. The key is read outside the schema, so that the settings
/// of every other solid case, their text and their hash stay as they are.
pub(super) fn without_surface(main: &Value) -> Option<Value> {
    main["output"].get("surface")?;
    let mut v = main.clone();
    v["output"].as_object_mut()?.remove("surface");
    Some(v)
}

/// The three components at `key`, zero if they are not given.
fn three(v: &Value, key: &str) -> Vec3 {
    let x = floats(v, key);
    if x.len() == 3 {
        vec3_of(&x)
    } else {
        [0.0; 3]
    }
}

/// The mould of `[layout.mould]`; `None` if its direction is not along an axis.
fn mould_of(v: &Value) -> Option<Mould> {
    let along = floats(v, "direction");
    let axis = along.iter().position(|&x| x != 0.0)?;
    let one = along.iter().filter(|&&x| x != 0.0).count() == 1;
    (along.len() == 3 && one && along[axis].is_finite()).then(|| Mould {
        axis,
        up: along[axis] > 0.0,
        two_sided: v["sides"].as_u64() != Some(1),
        draft: f64_at(v, "draft"),
    })
}

/// Origin, lengths and divisions of a mesh that is the box of [`hex_box`], bit for bit (ADR 1745 D33); `None` for any other.
fn box_of(mesh: &SolidMesh) -> Option<(Vec3, Vec3, [usize; 3])> {
    let nodes = mesh.nodes();
    let origin = *nodes.first()?;
    // the nodes of a side stand at equal steps of their numbers and end where another axis begins to move
    let side = |axis: usize, step: usize| -> Vec<f64> {
        let on = |p: &&Vec3| (0..3).all(|a| a == axis || p[a] == origin[a]);
        nodes.iter().step_by(step).take_while(on).map(|p| p[axis]).collect()
    };
    let x = side(0, 1);
    let y = side(1, x.len());
    let z = side(2, x.len() * y.len());
    let n = [x.len() - 1, y.len() - 1, z.len() - 1];
    if x.len() * y.len() * z.len() != nodes.len() || n.iter().product::<usize>() != mesh.n_elements() {
        return None;
    }
    let lengths = [length_of(&x)?, length_of(&y)?, length_of(&z)?];
    let same = hex_box(origin, lengths, n).ok()?;
    let [block] = mesh.blocks() else {
        return None;
    };
    let equal = block.kind() == ElementKind::Hex8
        && block.connectivity() == same.blocks()[0].connectivity()
        && nodes == same.nodes();
    equal.then_some((origin, lengths, n))
}

/// The shortest decimal length that gives the nodes `x` of a side of [`hex_box`] their bits (D34).
fn length_of(x: &[f64]) -> Option<f64> {
    let (first, n) = (x[0], x.len() - 1);
    let about = x[n] - first;
    if !(about > 0.0 && about.is_finite()) {
        return None;
    }
    let short = (0..17).filter_map(|digits| format!("{about:.digits$e}").parse().ok());
    // away from 0 the difference of the ends has lost digits: as many neighbours as that can be
    let lost = (2.0 * first.abs().max(x[n].abs()) / about) as u64;
    let near = (0..=lost.min(100_000) + 2)
        .flat_map(|k| [about.to_bits() + k, about.to_bits().saturating_sub(k)].map(f64::from_bits));
    short
        .chain(near)
        .find(|l| (0..=n).all(|i| first + l * (i as f64 / n as f64) == x[i]))
}

impl SolidCase {
    /// The files `[layout]` names, `(key, file)`, for a caller that confines them before the build.
    pub(super) fn layout_files(&self) -> Vec<(String, String)> {
        let Some(v) = &self.layout else {
            return Vec::new();
        };
        let mut out = vec![(format!("{TABLE}.continue_from"), str_at(v, "continue_from").to_string())];
        for kind in ["full", "empty"] {
            for name in sorted_names(&v[kind]) {
                let file = str_at(&v[kind][&name], "file").to_string();
                out.push((format!("{TABLE}.{kind}.{name}.file"), file));
            }
        }
        out.retain(|(_, f)| !f.is_empty());
        out
    }

    /// The refusals of the table (ADR 1745 D15).
    pub(super) fn layout_errors(&self) -> Vec<Diagnostic> {
        let t = &self.text;
        let d = self.data();
        if let Some(v) = self.raw["output"].get("surface").filter(|v| !v.is_string()) {
            return vec![diag(t, "output.surface", format!("expected a file name, got {v}"))];
        }
        let surface = str_at(&self.raw["output"], "surface").to_ascii_lowercase();
        let Some(v) = &self.layout else {
            let m = "applies to [layout]: the surface of the part that it finds";
            let there = !surface.is_empty();
            return there.then(|| diag(t, "output.surface", m)).into_iter().collect();
        };
        let mut out = Vec::new();
        if !surface.is_empty() && !surface.ends_with(".stl") {
            out.push(diag(
                t,
                "output.surface",
                "the surface is written as .stl: give a name that ends so",
            ));
        }
        for k in sorted_names(&self.raw)
            .iter()
            .filter(|k| !ALLOWED.contains(&k.as_str()))
        {
            out.push(diag(t, k, "does not apply with [layout]"));
        }
        let mesh = &d["mesh"];
        // a mesh from a file is looked at when it is read (D33)
        if str_at(mesh, "source") != "file" && (str_at(mesh, "generator") != "box" || str_at(mesh, "element") != "hex8")
        {
            out.push(diag(t, "mesh", NEEDS_A_BOX));
        }
        for k in ["excluded_sets", "prisms"] {
            if self.given(&format!("mesh.{k}")) {
                out.push(diag(
                    t,
                    &format!("mesh.{k}"),
                    "does not apply with [layout]: use layout.empty",
                ));
            }
        }
        let materials = sorted_names(&d["materials"]);
        for (i, name) in materials.iter().enumerate() {
            let m = &d["materials"][name];
            let key = format!("materials.{name}");
            if i > 0 {
                out.push(diag(t, &key, "[layout] takes one material"));
            } else if str_at(m, "kind") != "elastic" || str_at(m, "element_set") != "all" {
                out.push(diag(t, &key, "[layout] takes an elastic material on the whole block"));
            } else if self.given(&format!("{key}.formulation")) {
                out.push(diag(t, &format!("{key}.formulation"), "does not apply with [layout]"));
            }
        }
        for name in sorted_names(&d["constraints"]) {
            if f64_at(&d["constraints"][&name], "value") != 0.0 {
                let key = format!("constraints.{name}.value");
                out.push(diag(
                    t,
                    &key,
                    "[layout] takes held places only, not a prescribed displacement",
                ));
            }
        }
        for name in sorted_names(&d["loads"]) {
            let kind = str_at(&d["loads"][&name], "kind");
            if ["gravity", "centrifugal"].contains(&kind) {
                let m = format!(
                    "a {kind} load changes with the material that is taken away: [layout] does not take it yet"
                );
                out.push(diag(t, &format!("loads.{name}.kind"), m));
            }
            if v["forces"].get(&name).is_some() {
                out.push(diag(
                    t,
                    &format!("layout.forces.{name}"),
                    "a load has this name already",
                ));
            }
        }
        let share = f64_at(v, "volume_share");
        if !(share > 0.0 && share < 1.0) {
            out.push(diag(t, "layout.volume_share", "required: a number above 0 and below 1"));
        }
        let wall = f64_at(v, "smallest_wall");
        if !(wall > 0.0 && wall.is_finite()) {
            out.push(diag(t, "layout.smallest_wall", "required: a length above 0"));
        }
        for name in sorted_names(&v["forces"]) {
            let f = &v["forces"][&name];
            let key = |k: &str| format!("layout.forces.{name}.{k}");
            if str_at(f, "set").is_empty() {
                out.push(diag(t, &key("set"), "required: a node set"));
            }
            for k in ["force", "at", "moment"] {
                let x = floats(f, k);
                if !(x.is_empty() || x.len() == 3 && x.iter().all(|c| c.is_finite())) {
                    out.push(diag(t, &key(k), "expected 3 finite values"));
                }
            }
            if three(f, "force") == [0.0; 3] && three(f, "moment") == [0.0; 3] {
                out.push(diag(t, &key("force"), "neither a force nor a moment"));
            }
        }
        out.extend(self.layout_heat_errors(v, &d));
        if self.given("layout.mould") && mould_of(&v["mould"]).is_none() {
            let m = "required: 3 numbers of which one is not 0: the mould opens along an axis of the block";
            out.push(diag(t, "layout.mould.direction", m));
        }
        out.extend(self.layout_case_errors(v, &d));
        for kind in ["full", "empty"] {
            for name in sorted_names(&v[kind]) {
                out.extend(self.layout_place_errors(&format!("{TABLE}.{kind}.{name}"), &v[kind][&name]));
            }
        }
        out
    }

    /// The refusals of a temperature (ADR 1746 T5).
    fn layout_heat_errors(&self, v: &Value, d: &Value) -> Vec<Diagnostic> {
        let t = &self.text;
        let mut out = Vec::new();
        let weight = self.given("layout.heat_weight");
        if self.temperature.is_none() {
            if weight {
                out.push(diag(t, "layout.heat_weight", "applies with [temperature]"));
            }
            return out;
        }
        let w = f64_at(v, "heat_weight");
        if weight && !(w > 0.0 && w.is_finite()) {
            out.push(diag(t, "layout.heat_weight", "a number above 0"));
        }
        for k in ["boundaries", "contacts", "cut_out"] {
            let key = format!("temperature.{k}");
            if self.given(&key) {
                out.push(diag(
                    t,
                    &key,
                    "does not apply with [layout]: give a temperature that does not depend on the part, as uniform or file",
                ));
            }
        }
        if self.given("temperature.materials") {
            let m = "does not apply with [layout]: the material is the same at every temperature";
            out.push(diag(t, "temperature.materials", m));
        }
        for name in sorted_names(&d["materials"]) {
            if f64_at(&d["materials"][&name], "expansion") == 0.0 {
                let key = format!("materials.{name}.expansion");
                out.push(diag(t, &key, "required with [temperature]"));
            }
        }
        out
    }

    fn layout_case_errors(&self, v: &Value, d: &Value) -> Vec<Diagnostic> {
        let t = &self.text;
        let mut out = Vec::new();
        let mut known = sorted_names(&d["loads"]);
        known.extend(sorted_names(&v["forces"]));
        if known.is_empty() {
            out.push(diag(t, TABLE, "no load: give [loads.<name>] or [layout.forces.<name>]"));
        }
        let cases = sorted_names(&v["cases"]);
        for name in &cases {
            let c = &v["cases"][name];
            let key = |k: &str| format!("layout.cases.{name}.{k}");
            let loads = strings(c, "loads");
            if loads.is_empty() {
                out.push(diag(t, &key("loads"), "required: names of loads"));
            }
            for (i, l) in loads.iter().enumerate() {
                if !known.contains(l) {
                    let m = format!("load '{l}' does not exist (loads: {})", known.join(", "));
                    out.push(diag(t, &key("loads"), m));
                } else if loads[..i].contains(l) {
                    out.push(diag(t, &key("loads"), format!("load '{l}' is named twice")));
                }
            }
            let weight = f64_at(c, "weight");
            if !(weight > 0.0 && weight.is_finite()) {
                out.push(diag(t, &key("weight"), "a number above 0"));
            }
        }
        for l in known.iter().filter(|_| !cases.is_empty()) {
            if !cases.iter().any(|c| strings(&v["cases"][c], "loads").contains(l)) {
                out.push(diag(t, "layout.cases", format!("load '{l}' is in no case")));
            }
        }
        out
    }

    fn layout_place_errors(&self, at: &str, v: &Value) -> Vec<Diagnostic> {
        let t = &self.text;
        let by = str_at(v, "by");
        let mut out = self.selector_errors_at(at, v);
        if by == "box" {
            for k in ["box_min", "box_max"] {
                let x = floats(v, k);
                if x.len() != 3 || x.iter().any(|c| !c.is_finite()) {
                    out.push(diag(t, &format!("{at}.{k}"), "required: 3 lengths"));
                }
            }
        }
        for k in ["file", "unit"] {
            let key = format!("{at}.{k}");
            match (by == "surface_file", self.given(&key)) {
                (false, true) => out.push(diag(t, &key, "applies to by = surface_file")),
                (true, _) if str_at(v, k).is_empty() => out.push(diag(t, &key, "required with by = surface_file")),
                _ => {}
            }
        }
        out
    }

    /// A place and its cells.
    fn place(&self, at: &str, v: &Value, keep: Keep, grid: &Grid) -> Result<(Place, Vec<usize>), Diagnostic> {
        let t = &self.text;
        let shape = match str_at(v, "by") {
            "box" => Shape::Box {
                low: three(v, "box_min"),
                high: three(v, "box_max"),
            },
            "surface_file" => {
                let key = format!("{at}.file");
                let file = str_at(v, "file");
                let unit = str_at(v, "unit");
                let bytes = std::fs::read(self.base_dir.join(file))
                    .map_err(|e| diag(t, &key, format!("cannot read {file}: {e}")))?;
                let read = if file.to_ascii_lowercase().ends_with(".obj") {
                    rcfd_io::obj::read_bytes(&bytes, unit, &Default::default())
                } else {
                    rcfd_io::stl::read_surface(&bytes, unit)
                };
                let surface = read.map_err(|e| diag(t, &key, e.to_string()))?.surface;
                if diagnose(&surface, &DiagOptions::default()).free_edges > 0 {
                    return Err(diag(t, &key, "the surface is not closed: it has no inside"));
                }
                Shape::File(surface)
            }
            by => {
                let (origin, axis) = origin_and_axis(v);
                if by == "cylinder" {
                    let axial = floats(v, "axial");
                    Shape::Cylinder {
                        origin,
                        axis,
                        radius: f64_at(v, "radius"),
                        axial: (axial.len() == 2).then(|| [axial[0], axial[1]]),
                    }
                } else {
                    Shape::Band {
                        origin,
                        axis,
                        least: f64_at(v, "r_min"),
                        most: f64_at(v, "r_max"),
                    }
                }
            }
        };
        let place = Place {
            shape,
            outside: v["outside"] == true,
            keep,
        };
        let inside = place.rule();
        let found: Vec<usize> = (0..grid.cells()).filter(|&c| inside(grid.centre(c))).collect();
        drop(inside);
        if found.is_empty() {
            return Err(diag(t, at, "the centre of no cell is in this place"));
        }
        Ok((place, found))
    }

    /// The problem of the case; `None` without the table. `unloaded` is the model without its loads, `field` the
    /// temperature of the nodes and that without stress.
    pub(super) fn layout_setup(
        &self,
        unloaded: Option<&SolidModel>,
        loads: &[(String, Load)],
        field: Option<(&[f64], f64)>,
    ) -> Result<Option<LayoutSetup>, Vec<Diagnostic>> {
        let (Some(v), Some(model)) = (&self.layout, unloaded) else {
            return Ok(None);
        };
        let t = &self.text;
        let one = |key: &str, m: String| vec![diag(t, key, m)];
        let d = self.data();
        let mesh = model.mesh();
        let from_file = str_at(&d["mesh"], "source") == "file";
        let (origin, lengths, n) = if from_file {
            box_of(mesh).ok_or_else(|| one("mesh", NEEDS_A_BOX.to_string()))?
        } else {
            let n = floats(&d["mesh"], "divisions");
            let lengths = three(&d["mesh"], "lengths");
            (three(&d["mesh"], "origin"), lengths, [0, 1, 2].map(|a| n[a] as usize))
        };
        let grid = Grid {
            n,
            cell: [0, 1, 2].map(|a| lengths[a] / n[a] as f64),
            origin,
        };
        let longest = grid.cell.iter().fold(0.0f64, |m, &h| m.max(h));
        let shortest = grid.cell.iter().fold(f64::INFINITY, |m, &h| m.min(h));
        if longest > MOST_ASPECT * shortest * (1.0 + 1e-9) {
            let m = format!(
                "the cells are {:?} m: the longest edge may be at most twice the shortest",
                grid.cell
            );
            return Err(one(if from_file { "mesh" } else { "mesh.divisions" }, m));
        }
        let wall = f64_at(v, "smallest_wall");
        // an axis with one cell is a slab, whose thickness is no wall
        let across = (0..3)
            .filter(|&a| grid.n[a] > 1)
            .map(|a| grid.cell[a])
            .fold(0.0, f64::max);
        if wall < LEAST_CELLS * across * (1.0 - 1e-9) {
            let m = format!(
                "{wall} m is less than {LEAST_CELLS} cells of {across} m: make the cells smaller or the wall thicker"
            );
            return Err(one("layout.smallest_wall", m));
        }

        let mut held = vec![false; 3 * grid.nodes()];
        for c in model.constraints() {
            if let Constraint::Displacement { set, component, .. } = c {
                for &node in mesh.node_set(set).unwrap_or(&[]) {
                    held[3 * node + component] = true;
                }
            }
        }
        let mut errs = Vec::new();
        let mut keep = vec![Keep::Design; grid.cells()];
        let mut places = Vec::new();
        for (kind, what) in [("full", Keep::Full), ("empty", Keep::Empty)] {
            for name in sorted_names(&v[kind]) {
                point();
                match self.place(&format!("{TABLE}.{kind}.{name}"), &v[kind][&name], what, &grid) {
                    Ok((place, cells)) => {
                        cells.into_iter().for_each(|c| keep[c] = what);
                        places.push(place);
                    }
                    Err(e) => errs.push(e),
                }
            }
        }
        let forces = self.nodal_forces(v, model, loads, &mut errs);
        if !errs.is_empty() {
            return Err(errs);
        }
        let mut sets: Vec<(String, Vec<usize>)> = Vec::new();
        let mut also = |name: &str, nodes: Vec<usize>| match sets.iter_mut().find(|s| s.0 == name) {
            Some(s) => s.1.extend(nodes),
            None => sets.push((name.to_string(), nodes)),
        };
        for (name, f) in &forces {
            let loaded = (0..grid.nodes()).filter(|&n| f[3 * n..3 * n + 3].iter().any(|&f| f != 0.0));
            let load = [&d["loads"][name], &v["forces"][name]];
            let known = load.iter().flat_map(|l| [str_at(l, "set"), str_at(l, "surface")]);
            also(
                known.into_iter().find(|s| !s.is_empty()).unwrap_or(name),
                loaded.collect(),
            );
        }
        for c in model.constraints() {
            if let Constraint::Displacement { set, .. } = c {
                also(set, mesh.node_set(set).unwrap_or(&[]).to_vec());
            }
        }
        let (mut case_names, mut cases) = (Vec::new(), Vec::new());
        let sum = |names: &[&String]| {
            let mut all = vec![0.0; 3 * grid.nodes()];
            for (_, f) in forces.iter().filter(|(n, _)| names.contains(&n)) {
                all.iter_mut().zip(f).for_each(|(a, f)| *a += f);
            }
            all
        };
        for name in sorted_names(&v["cases"]) {
            let c = &v["cases"][&name];
            let loads = strings(c, "loads");
            cases.push(LoadCase {
                weight: f64_at(c, "weight"),
                force: sum(&loads.iter().collect::<Vec<_>>()),
            });
            case_names.push(name);
        }
        if cases.is_empty() {
            let all: Vec<&String> = forces.iter().map(|(n, _)| n).collect();
            cases.push(LoadCase {
                weight: 1.0,
                force: sum(&all),
            });
            case_names.push("all".to_string());
        }
        let material = sorted_names(&d["materials"])
            .first()
            .map_or(Value::Null, |m| d["materials"][m].clone());
        let problem = Problem {
            grid,
            keep,
            held,
            cases,
            youngs_modulus: f64_at(&material, "youngs_modulus"),
            poisson_ratio: f64_at(&material, "poisson_ratio"),
            volume_share: f64_at(v, "volume_share"),
            smallest_wall: wall,
        };
        let mould = if self.given("layout.mould") {
            mould_of(&v["mould"])
        } else {
            None
        };
        if let Some(m) = mould {
            Sweeps::new(&problem.grid, m).map_err(|e| one("layout.mould.draft", e.to_string()))?;
        }
        let options = Options {
            rounds: v["rounds"].as_u64().unwrap_or(80) as usize,
            mould,
            ..Options::default()
        };
        let mut layout = Layout::new(problem, options).map_err(|e| one(TABLE, e.to_string()))?;
        if let Some((nodal, reference)) = field {
            let heat = Heat {
                change: nodal.iter().map(|t| t - reference).collect(),
                expansion: f64_at(&material, "expansion"),
                weight: if self.given("layout.heat_weight") {
                    f64_at(v, "heat_weight")
                } else {
                    layout.problem().cases.iter().map(|c| c.weight).sum()
                },
            };
            layout = layout.with_heat(heat).map_err(|e| one("temperature", e.to_string()))?;
        }
        let from = str_at(v, "continue_from");
        let continue_from = (!from.is_empty()).then(|| self.base_dir.join(from));
        let mark = mark(&layout);
        if let Some(path) = &continue_from {
            read_state(path, &layout, &mark).map_err(|m| one("layout.continue_from", m))?;
        }
        Ok(Some(LayoutSetup {
            layout,
            case_names,
            density: f64_at(&material, "density"),
            continue_from,
            mark,
            surface_file: str_at(&self.raw["output"], "surface").to_string(),
            places,
            sets,
        }))
    }

    /// The nodal forces of each load of the case and of each `[layout.forces.<name>]`.
    fn nodal_forces(
        &self,
        v: &Value,
        model: &SolidModel,
        loads: &[(String, Load)],
        errs: &mut Vec<Diagnostic>,
    ) -> Vec<(String, Vec<f64>)> {
        let t = &self.text;
        let mesh = model.mesh();
        let mut out = Vec::new();
        for (name, load) in loads {
            let mut single = model.clone();
            match single
                .add_load(load.clone())
                .and_then(|()| nodal_load_vector(&single, &[]))
            {
                Ok(f) => out.push((name.clone(), f)),
                Err(e) => errs.push(diag(t, &format!("loads.{name}"), e.to_string())),
            }
        }
        for name in sorted_names(&v["forces"]) {
            let f = &v["forces"][&name];
            let key = format!("layout.forces.{name}");
            let set = str_at(f, "set");
            let Some(nodes) = mesh.node_set(set) else {
                let known: Vec<&str> = mesh.node_set_names().collect();
                let m = format!("node set '{set}' does not exist (node sets: {})", known.join(", "));
                errs.push(diag(t, &format!("{key}.set"), m));
                continue;
            };
            let places: Vec<Vec3> = nodes.iter().map(|&n| mesh.nodes()[n]).collect();
            let at = (!floats(f, "at").is_empty()).then(|| three(f, "at"));
            match spread_force(&places, three(f, "force"), at, three(f, "moment")) {
                Ok(forces) => {
                    let mut all = vec![0.0; 3 * mesh.nodes().len()];
                    for (&node, f) in nodes.iter().zip(&forces) {
                        all[3 * node..3 * node + 3].copy_from_slice(f);
                    }
                    out.push((name, all));
                }
                Err(e) => errs.push(diag(t, &key, e.to_string())),
            }
        }
        out
    }
}

/// A number of the problem, its options and the schedule: another one cannot go on with a state.
fn mark(layout: &Layout) -> String {
    let p = layout.problem();
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let mut add = |bits: u64| {
        for b in bits.to_le_bytes() {
            hash = (hash ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    p.grid.n.iter().for_each(|&n| add(n as u64));
    p.grid.cell.iter().chain(&p.grid.origin).for_each(|x| add(x.to_bits()));
    p.keep.iter().for_each(|&k| add(k as u64));
    p.held.iter().for_each(|&h| add(u64::from(h)));
    for c in &p.cases {
        add(c.weight.to_bits());
        c.force.iter().for_each(|f| add(f.to_bits()));
    }
    let o = layout.options();
    let numbers = [
        p.youngs_modulus,
        p.poisson_ratio,
        p.volume_share,
        p.smallest_wall,
        o.rounds as f64,
        o.skin,
    ];
    numbers.iter().for_each(|x| add(x.to_bits()));
    if let Some(m) = o.mould {
        [
            m.axis as u64,
            u64::from(m.up),
            u64::from(m.two_sided),
            m.draft.to_bits(),
        ]
        .into_iter()
        .for_each(&mut add);
    }
    if let Some(h) = layout.heat() {
        h.change
            .iter()
            .chain([&h.expansion, &h.weight])
            .for_each(|x| add(x.to_bits()));
    }
    format!("{hash:016x}")
}

/// The bytes of a state: a line of JSON, then the numbers of the cells and the displacements as 64-bit values.
fn state_bytes(state: &State, mark: &str) -> Vec<u8> {
    let history: Vec<Value> = state.history.iter().map(round_value).collect();
    let head = json!({"format": STATE_FORMAT, "mark": mark, "round": state.round, "cells": state.x.len(),
        "cases": state.displacements.len(), "history": history});
    let mut out = head.to_string().into_bytes();
    out.push(b'\n');
    for x in state.x.iter().chain(state.displacements.iter().flatten()) {
        out.extend_from_slice(&x.to_le_bytes());
    }
    out
}

fn read_state(path: &Path, layout: &Layout, mark: &str) -> Result<State, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let end = bytes.iter().position(|&b| b == b'\n').unwrap_or(0);
    let head: Value = serde_json::from_slice(&bytes[..end]).unwrap_or(Value::Null);
    if head["format"] != STATE_FORMAT {
        return Err(format!("{} is not a file of the kind {STATE_FORMAT}", path.display()));
    }
    if head["mark"] != mark {
        return Err(
            "it belongs to another block: the mesh, the places, the held nodes, the loads, the material and the numbers \
             of [layout] must be the same"
                .to_string(),
        );
    }
    let p = layout.problem();
    let (cells, unknowns) = (p.keep.len(), p.held.len());
    let numbers = &bytes[end + 1..];
    if numbers.len() != 8 * (cells + layout.solves() * unknowns) {
        return Err(format!("{} is cut off", path.display()));
    }
    let values: Vec<f64> = numbers
        .chunks_exact(8)
        .map(|b| f64::from_le_bytes(b.try_into().expect("eight bytes")))
        .collect();
    let history: Vec<Round> = head["history"].as_array().into_iter().flatten().map(round_of).collect();
    let round = head["round"].as_u64().unwrap_or(0) as usize;
    if round > layout.options().rounds || history.len() != round || values.iter().any(|v| !v.is_finite()) {
        return Err(format!("{} is damaged", path.display()));
    }
    Ok(State {
        round,
        x: values[..cells].to_vec(),
        displacements: values[cells..].chunks_exact(unknowns).map(<[f64]>::to_vec).collect(),
        history,
    })
}

fn round_value(r: &Round) -> Value {
    json!({"compliance": r.compliance, "volume": r.volume, "change": r.change, "iterations": r.iterations})
}

fn round_of(v: &Value) -> Round {
    Round {
        compliance: f64_at(v, "compliance"),
        volume: f64_at(v, "volume"),
        change: f64_at(v, "change"),
        iterations: v["iterations"].as_u64().unwrap_or(0) as usize,
    }
}

/// A time for a reader.
fn time_text(seconds: f64) -> String {
    if seconds < 90.0 {
        format!("{seconds:.0} s")
    } else if seconds < 5400.0 {
        format!("{:.0} min", seconds / 60.0)
    } else {
        format!("{:.1} h", seconds / 3600.0)
    }
}

/// Runs the layout, writes the state after each round, and the files at the end.
pub(super) fn run(mut setup: SolidSetup, out: &mut Output) -> Result<LayoutRun, Vec<Diagnostic>> {
    let t = setup.text.clone();
    let own = setup.layout.take().expect("the caller looked");
    let layout = &own.layout;
    let failed = |e: FemError| vec![diag(&t, TABLE, e.to_string())];
    let rounds = layout.options().rounds;
    let mut state = match &own.continue_from {
        Some(path) => read_state(path, layout, &own.mark).map_err(|m| vec![diag(&t, "layout.continue_from", m)])?,
        None => layout.start(),
    };
    // from here on a stop ends the work after a round, with its files (D13)
    cancel::by_steps();
    let keep = out.path(STATE_FILE);
    if let Some(dir) = keep.parent() {
        std::fs::create_dir_all(dir).map_err(|e| vec![diag(&t, TABLE, format!("{}: {e}", dir.display()))])?;
    }

    let expected = layout.expected_seconds(&state).map_err(failed)?;
    let bytes = layout.bytes().map_err(failed)?;
    let p = layout.problem();
    let design = p.keep.iter().filter(|&&k| k == Keep::Design).count();
    let first = format!(
        "layout: {} cells, {design} of them to be designed, {} unknowns, {} load cases, {} rounds: about {}, {:.2} GB",
        p.keep.len(),
        p.held.len(),
        p.cases.len(),
        rounds - state.round,
        time_text(expected),
        bytes as f64 / 1e9
    );
    progress::say(
        first,
        json!({"stage": TABLE, "round": state.round, "rounds": rounds, "seconds_left": expected, "bytes": bytes}),
    );
    let clock = Instant::now();
    let begun = state.round;
    while state.round < rounds && !cancel::asked() {
        let r = layout.round(&mut state).map_err(failed)?;
        write_whole_bytes(&keep, &state_bytes(&state, &own.mark))
            .map_err(|e| vec![diag(&t, TABLE, format!("{}: {e}", keep.display()))])?;
        let took = clock.elapsed().as_secs_f64();
        let left = took / (state.round - begun) as f64 * (rounds - state.round) as f64;
        let text = format!(
            "layout: round {} of {rounds}: compliance {:.4e} J, volume {:.3} of the share, change {:.4}, {} iterations, \
             {}, about {} left",
            state.round,
            r.compliance,
            r.volume,
            r.change,
            r.iterations,
            time_text(took),
            time_text(left)
        );
        let mut value = round_value(&r);
        value["stage"] = json!(TABLE);
        value["round"] = json!(state.round);
        value["rounds"] = json!(rounds);
        value["seconds_left"] = json!(left);
        progress::say(text, value);
    }
    let stopped = state.round < rounds;
    let outcome = layout.finish(&state).map_err(failed)?;

    let mut report = report(&setup, &own, &state, &outcome, stopped);
    let mut written = vec![keep.clone()];
    let mut outputs = Map::new();
    outputs.insert("state".into(), json!(keep.to_string_lossy()));
    if !setup.vtu.is_empty() {
        let path = out.path(&setup.vtu);
        let text = vtu(&setup.model, &outcome).map_err(|e| vec![diag(&t, "output.vtu", e.to_string())])?;
        out.write(&path, &text, &t, "output.vtu")?;
        outputs.insert("vtu".into(), json!(path.to_string_lossy()));
        written.push(path);
    }
    if !own.surface_file.is_empty() {
        let path = out.path(&own.surface_file);
        let wrong = |m: String| vec![diag(&t, "output.surface", m)];
        let part = own.surface(&outcome).map_err(|e| wrong(e.to_string()))?;
        let text = stl_text(&part).map_err(|e| wrong(e.to_string()))?;
        out.write(&path, &text, &t, "output.surface")?;
        outputs.insert("surface".into(), json!(path.to_string_lossy()));
        written.push(path);
        surface_report(&mut report, &own, &part).map_err(|e| wrong(e.to_string()))?;
    }
    let name = setup.report.clone();
    write_report_any(&mut report, outputs, &name, out, &t, &mut written)?;
    setup.layout = Some(own);
    Ok(LayoutRun {
        setup,
        state,
        outcome,
        stopped,
        report,
        written,
    })
}

/// The surface as an ASCII STL in metres, one solid for each region, with all digits.
fn stl_text(part: &PartSurface) -> rcfd_core::Result<String> {
    let s = &part.surface;
    let mut text = String::new();
    for (tag, name) in part.regions.iter().enumerate() {
        let mut solid = StlSolid {
            name: name.clone(),
            triangles: Vec::new(),
            stored_normals: Vec::new(),
        };
        for i in (0..s.n_tris()).filter(|&i| s.tags[i] as usize == tag) {
            solid.triangles.push(s.tri_points(i));
            solid.stored_normals.push(unit(s.tri_area_vector(i)));
        }
        text += &write_ascii(&solid)?;
    }
    Ok(text)
}

/// Adds what is known of the surface to the report (ADR 1745 D24 to D26).
fn surface_report(report: &mut Value, own: &LayoutSetup, part: &PartSurface) -> rcfd_core::Result<()> {
    let pull = own.layout.options().mould.map(|m| {
        let mut d = [0.0; 3];
        d[m.axis] = if m.up { 1.0 } else { -1.0 };
        d
    });
    let options = ShapeOptions {
        pull,
        ..ShapeOptions::default()
    };
    let shape = shape_report(&part.surface, &part.regions, &options)?;
    let areas: Map<String, Value> = shape
        .regions
        .iter()
        .filter_map(|r| Some((r.name.clone()?, json!(r.area))))
        .collect();
    let free = shape.regions.iter().find(|r| r.name.as_deref() == Some(FREE));
    report["layout"]["surface"] = json!({
        "file": own.surface_file,
        "triangles": part.surface.n_tris(),
        "volume": part.volume,
        "level": part.level,
        "areas": areas,
        "pieces_left_out": {"count": part.left_out.0, "volume": part.left_out.1},
        "hollows": part.hollows,
        "shape": shape.total,
        "shape_of_the_free_surface": free,
        "notes": shape.notes,
    });
    let mut warnings = Vec::new();
    if part.left_out.0 > 0 {
        warnings.push(format!(
            "output.surface: {} pieces of {:.3e} m^3 together carry nothing and are not in the file.",
            part.left_out.0, part.left_out.1
        ));
    }
    if part.hollows > 0 {
        warnings.push(format!(
            "output.surface: the part has {} closed hollows, which no mould and no powder leaves.",
            part.hollows
        ));
    }
    for set in &part.without_surface {
        warnings.push(format!(
            "output.surface: no triangle belongs to '{set}', so its hold or load has no region in the file."
        ));
    }
    if let Some(all) = report["warnings"].as_array_mut() {
        all.extend(warnings.into_iter().map(Value::from));
    }
    Ok(())
}

fn vtu(model: &SolidModel, end: &Outcome) -> rcfd_core::Result<String> {
    let mesh = model.mesh();
    let cells: Vec<usize> = mesh.blocks().iter().flat_map(|b| b.connectivity().to_vec()).collect();
    let block = FeCellBlock {
        cell_type: VTK_HEXAHEDRON,
        connectivity: &cells,
    };
    let fields = [
        ("density", &end.densities.part),
        ("density_without_skin", &end.densities.thin),
    ]
    .map(|(name, values)| FeArray {
        name,
        components: 1,
        values,
    });
    fe_vtu_string(mesh.nodes(), &[block], &[], &fields)
}

fn report(setup: &SolidSetup, own: &LayoutSetup, state: &State, end: &Outcome, stopped: bool) -> Value {
    let p = own.layout.problem();
    let count = |what: Keep| p.keep.iter().filter(|&&k| k == what).count();
    let volume = end.densities.part.iter().sum::<f64>() * p.grid.cell_volume();
    let mut cases = Map::new();
    for (i, name) in own.case_names.iter().enumerate() {
        cases.insert(
            name.clone(),
            json!({"weight": p.cases[i].weight, "compliance": end.part[i], "compliance_without_skin": end.thin[i],
                "compliance_of_the_full_block": end.block[i], "carried": end.connected[i]}),
        );
    }
    let weighted = |c: &[f64]| c.iter().zip(&p.cases).map(|(c, l)| c * l.weight).sum::<f64>();
    let mut warnings = vec![A_START.to_string()];
    for (name, _) in own.case_names.iter().zip(&end.connected).filter(|(_, &c)| !c) {
        warnings.push(format!(
            "layout.cases.{name}: the part does not reach from its loads to the supports, so it cannot carry them. Give more \
             volume_share, a smaller smallest_wall, more rounds, or a place in layout.full where the part must pass."
        ));
    }
    if stopped {
        warnings.push(format!(
            "The run was stopped after round {} of {}: walls may still be half dense. Go on with layout.continue_from.",
            state.round,
            own.layout.options().rounds
        ));
    }
    let mut layout = json!({
        "cells": {"design": count(Keep::Design), "full": count(Keep::Full), "empty": count(Keep::Empty)},
        "cases": cases,
        "weighted_compliance": weighted(&end.part),
        "weighted_compliance_of_the_full_block": weighted(&end.block),
        "volume": volume,
        "volume_share": end.volume_share,
        "volume_share_asked": p.volume_share,
        "smallest_wall": p.smallest_wall,
        "half_density": end.half_density,
        "rounds": state.round,
        "rounds_asked": own.layout.options().rounds,
        "ended": if stopped { "stopped" } else { "rounds" },
        "history": state.history.iter().map(round_value).collect::<Vec<_>>(),
    });
    if let (Some(h), Some(e)) = (own.layout.heat(), end.heat) {
        layout["heat"] = json!({"weight": h.weight, "energy": e.part, "energy_without_skin": e.thin,
            "energy_of_the_full_block": e.block});
        if !stopped && end.volume_share < 0.999 * p.volume_share {
            warnings.push(format!(
                "The part has a volume share of {:.3} and not {}: more material would add more stress by the heat than it takes \
                 from the loads.",
                end.volume_share, p.volume_share
            ));
        }
    }
    if let (Some(m), Some(left)) = (own.layout.options().mould, end.moulded) {
        let mut direction = [0.0; 3];
        direction[m.axis] = if m.up { 1.0 } else { -1.0 };
        layout["mould"] = json!({
            "direction": direction,
            "sides": if m.two_sided { 2 } else { 1 },
            "draft": m.draft,
            "undercut_cells": left.undercut_cells,
            "area_without_draft": left.area_without_draft,
        });
        if left.undercut_cells > 0 {
            warnings.push(format!(
                "layout.mould: {} empty cells lie where the mould cannot leave them, because layout.empty asks for them. They \
                 need a pin, a slide or a drill.",
                left.undercut_cells
            ));
        }
        if left.area_without_draft > 0.0 {
            warnings.push(format!(
                "layout.mould: {:.3e} m^2 of the walls lie on the sides of the block and have no draft. Make the block larger, \
                 so that there is free space around the part.",
                left.area_without_draft
            ));
        }
    }
    if own.density > 0.0 {
        layout["mass"] = json!(volume * own.density);
    }
    json!({
        "format": REPORT_FORMAT,
        "title": setup.title,
        "mesh": {"nodes": p.grid.nodes(), "elements": p.grid.cells()},
        "unknowns": p.held.len(),
        "analysis": TABLE,
        "layout": layout,
        "warnings": warnings,
    })
}
