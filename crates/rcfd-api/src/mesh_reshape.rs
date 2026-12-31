//! `[mesh.reshape]`: a few numbers give named surfaces their shape and the mesh follows (F-1573, ADR 1757), in a flow case
//! and in a solid case (`solid_case/reshape.rs`). The mathematics are in [`rcfd_mesh::morph`].
//!
//! It acts on the finished mesh of every source, after `[mesh.exclude]` and before `[mesh.transform]`. A case without the
//! table keeps its data, text and hash; with all numbers 0 it keeps its mesh.

use crate::case::{Case, Diagnostic};
use rcfd_core::settings::Schema;
use rcfd_core::units::Dimension;
use rcfd_core::vec3::{axpy, cross, dot, norm, scale, sub, unit, Vec3};
use rcfd_mesh::mesh::PatchKind;
use rcfd_mesh::morph::{edges_of, settle, Field, FlowCells, NoRoom};
use rcfd_mesh::reshape::Hold;
use rcfd_mesh::Mesh;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// The path of the table.
pub const TABLE: &str = "mesh.reshape";
/// Below this part of the mesh's size a displacement is none.
const NONE: f64 = 1e-12;
/// A surface is flat within this sine.
const FLAT: f64 = 1e-6;

/// The optional table (absent from a case that does not write it).
pub fn schema() -> Schema {
    let length = || Schema::float(0.0).dim(Dimension::LENGTH);
    let vectors = || Schema::list(Schema::list(Schema::float(0.0)));
    let number = Schema::object()
        .doc("A number of the shape: it moves the points `at` by `value` times `move`")
        .field(
            "value",
            length()
                .unit("m")
                .doc("The number, a length; a study varies mesh.reshape.numbers.<name>.value"),
        )
        .field(
            "at",
            vectors().doc("lattice: control points as [i, j, k] from 0; points: places [x, y, z] in m"),
        )
        .field(
            "move",
            vectors().doc("For each entry of `at` the displacement [x, y, z] per unit of `value`"),
        );
    Schema::object()
        .optional()
        .doc("Gives named surfaces a new shape by a few numbers; the mesh inside follows, and patches, zones and layers of cells at walls live through it (F-1573, ADR 1757). Applied after mesh.scale and mesh.exclude, before mesh.transform; lengths are those of the scaled mesh. Absent = the mesh as it is")
        .field(
            "surfaces",
            Schema::list(Schema::string("")).doc("The surfaces that take the new shape: patches or face zones, in a solid case surface sets"),
        )
        .field(
            "slide",
            Schema::list(Schema::string("")).doc("Flat surfaces whose points may move within their plane, such as the inlet and outlet of a duct whose wall moves. Every surface in neither list stays with its bits"),
        )
        .field(
            "method",
            Schema::enumeration("lattice", &["lattice", "points"]).doc("lattice: control points in a box with Bernstein polynomials between them, linear with two along an axis; points: a smooth displacement that takes the given one at each place and is 0 beyond `radius` from all of them"),
        )
        .field(
            "box_min",
            Schema::list(length()).unit("m").doc("lattice: least corner of the box; empty = that of the surfaces"),
        )
        .field(
            "box_max",
            Schema::list(length()).unit("m").doc("lattice: largest corner of the box; empty = that of the surfaces"),
        )
        .field(
            "counts",
            Schema::list(Schema::int(2)).doc("lattice: control points along x, y and z, 1 to 20 each; empty = [2, 2, 2]"),
        )
        .field(
            "radius",
            length().unit("m").doc("points: how far the displacement of a place reaches; required there"),
        )
        .field("numbers", Schema::named(number).doc("The numbers of the shape, by name; their displacements add up"))
}

/// A number with its points.
#[derive(Debug, Clone, PartialEq)]
struct Number {
    name: String,
    value: f64,
    at: Vec<Vec3>,
    moves: Vec<Vec3>,
}

/// The table, read and checked as far as no mesh is needed.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Table {
    pub surfaces: Vec<String>,
    pub slide: Vec<String>,
    lattice: bool,
    corners: [Option<Vec3>; 2],
    counts: [usize; 3],
    radius: f64,
    numbers: Vec<Number>,
}

/// A refusal: the key within the table, or "", and the message.
pub(crate) type Refusal = (String, String);

fn floats(v: &Value) -> Vec<f64> {
    v.as_array().into_iter().flatten().filter_map(Value::as_f64).collect()
}

fn names(v: &Value) -> Vec<String> {
    let list = v.as_array().into_iter().flatten();
    list.filter_map(|s| s.as_str().map(String::from)).collect()
}

/// The path of a key of the table.
pub(crate) fn path(key: &str) -> String {
    match key {
        "" => TABLE.into(),
        k => format!("{TABLE}.{k}"),
    }
}

impl Table {
    /// Reads the table `v`, or says all that is wrong with it (D12).
    pub(crate) fn read(v: &Value) -> Result<Table, Vec<Refusal>> {
        let mut out: Vec<Refusal> = Vec::new();
        let mut no = |key: &str, m: String| out.push((key.into(), m));
        let (surfaces, slide) = (names(&v["surfaces"]), names(&v["slide"]));
        if surfaces.is_empty() {
            no("surfaces", "required: the surfaces that take the new shape".into());
        }
        let mut seen = BTreeSet::new();
        for (key, list) in [("surfaces", &surfaces), ("slide", &slide)] {
            for n in list {
                if n.is_empty() {
                    no(key, "a name is empty".into());
                } else if !seen.insert(n) {
                    no(key, format!("'{n}' is named twice; a surface moves or slides"));
                }
            }
        }
        let lattice = v["method"] != "points";
        let triple = |key: &str| -> Result<Option<Vec3>, Refusal> {
            let list = floats(&v[key]);
            match list[..] {
                [] => Ok(None),
                [x, y, z] if list.iter().all(|x| x.is_finite()) => Ok(Some([x, y, z])),
                _ => Err((key.into(), "needs three finite numbers [x, y, z]".into())),
            }
        };
        let mut corners = [None; 2];
        for (corner, key) in corners.iter_mut().zip(["box_min", "box_max"]) {
            match triple(key) {
                Ok(c) => *corner = c,
                Err((k, m)) => no(&k, m),
            }
        }
        if let [Some(a), Some(b)] = corners {
            if (0..3).any(|d| a[d] > b[d]) {
                no("box_max", "must not lie below box_min".into());
            }
        }
        let given = floats(&v["counts"]);
        let mut counts = [2; 3];
        if !given.is_empty() {
            if given.len() == 3 && given.iter().all(|c| (1.0..=20.0).contains(c)) {
                counts = [given[0] as usize, given[1] as usize, given[2] as usize];
            } else {
                no("counts", "needs three whole numbers of 1 to 20".into());
            }
        }
        let radius = v["radius"].as_f64().unwrap_or(0.0);
        if lattice {
            if radius != 0.0 {
                no("radius", "belongs to method = \"points\"".into());
            }
        } else {
            for (key, there) in [
                ("box_min", corners[0].is_some()),
                ("box_max", corners[1].is_some()),
                ("counts", !given.is_empty()),
            ] {
                if there {
                    no(key, "belongs to method = \"lattice\"".into());
                }
            }
            if !(radius > 0.0 && radius.is_finite()) {
                no("radius", "required with method = \"points\": a length above 0".into());
            }
        }
        let mut numbers = Vec::new();
        let table = v["numbers"].as_object().cloned().unwrap_or_default();
        if table.is_empty() {
            no(
                "numbers",
                "required: at least one number that shapes the surfaces".into(),
            );
        }
        // by name, so that the order of the text does not matter
        for (name, n) in table.iter().collect::<BTreeMap<_, _>>() {
            let key = |k: &str| format!("numbers.{name}.{k}");
            let value = n["value"].as_f64().unwrap_or(0.0);
            if !value.is_finite() {
                no(&key("value"), "must be a finite number".into());
            }
            let mut list = |k: &str| -> Vec<Vec3> {
                let rows: Vec<Vec<f64>> = n[k].as_array().into_iter().flatten().map(floats).collect();
                if let Some(i) = rows
                    .iter()
                    .position(|r| r.len() != 3 || !r.iter().all(|x| x.is_finite()))
                {
                    no(&key(k), format!("entry {} needs three finite numbers", i + 1));
                }
                let three = |r: &Vec<f64>| (r.len() == 3).then(|| [r[0], r[1], r[2]]);
                rows.iter().filter_map(three).collect()
            };
            let (at, moves) = (list("at"), list("move"));
            if at.is_empty() {
                no(&key("at"), "required: the points that this number moves".into());
            } else if at.len() != moves.len() {
                let m = format!("{} entries for the {} of `at`: one for each", moves.len(), at.len());
                no(&key("move"), m);
            }
            if lattice {
                let whole = |p: &Vec3| (0..3).all(|d| p[d].fract() == 0.0 && p[d] >= 0.0 && p[d] < counts[d] as f64);
                if let Some(p) = at.iter().find(|p| !whole(p)) {
                    no(
                        &key("at"),
                        format!("{p:?} is no control point of the lattice of {counts:?}, which count from 0"),
                    );
                }
            }
            numbers.push(Number {
                name: name.clone(),
                value,
                at,
                moves,
            });
        }
        if !out.is_empty() {
            return Err(out);
        }
        Ok(Table {
            surfaces,
            slide,
            lattice,
            corners,
            counts,
            radius,
            numbers,
        })
    }

    /// Whether every number is 0 (D11).
    pub(crate) fn is_zero(&self) -> bool {
        self.numbers.iter().all(|n| n.value == 0.0)
    }

    /// The displacement at every place, for surfaces with these points.
    fn field(&self, surface: &[Vec3]) -> Result<Field, Refusal> {
        let given = self.numbers.iter().flat_map(|n| {
            let moves = n.moves.iter().map(|m| scale(*m, n.value));
            n.at.iter().copied().zip(moves)
        });
        if !self.lattice {
            let given: Vec<(Vec3, Vec3)> = given.collect();
            return Field::points(self.radius, &given).map_err(|e| ("radius".into(), e.to_string()));
        }
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in surface {
            for d in 0..3 {
                lo[d] = lo[d].min(p[d]);
                hi[d] = hi[d].max(p[d]);
            }
        }
        let (lo, hi) = (self.corners[0].unwrap_or(lo), self.corners[1].unwrap_or(hi));
        let given: Vec<([usize; 3], Vec3)> = given.map(|(p, m)| (p.map(|x| x as usize), m)).collect();
        Field::lattice(lo, hi, self.counts, &given).map_err(|e| ("counts".into(), e.to_string()))
    }

    /// The moves of the points `nodes` of the surfaces, ascending (D2 to D4); `stays` names what holds a fixed point.
    pub(crate) fn given(
        &self,
        points: &[Vec3],
        nodes: &[usize],
        hold: &[Hold],
        stays: &dyn Fn(usize) -> String,
    ) -> Result<Vec<(usize, Vec3)>, Refusal> {
        let own: Vec<Vec3> = nodes.iter().map(|&n| points[n]).collect();
        let field = self.field(&own)?;
        let size = own.iter().map(|p| norm(sub(*p, own[0]))).fold(0.0, f64::max);
        let mut out = Vec::new();
        for (&n, p) in nodes.iter().zip(&own) {
            let Some(u) = field.at(*p) else {
                let key = if self.corners[0].is_some() {
                    "box_min"
                } else {
                    "box_max"
                };
                return Err((
                    key.into(),
                    format!("the point {p:?} of the surfaces lies outside the box"),
                ));
            };
            if hold[n] != Hold::Fixed {
                out.push((n, hold[n].through(u)));
                continue;
            }
            if norm(u) > NONE * size {
                let m = format!(
                    "the point {p:?} lies on a surface that moves and on {}, which stays; it would move by {:.3e} m. Name that \
                     surface in `slide` if it is flat, or in `surfaces`, or choose the numbers so that its edge stays",
                    stays(n),
                    norm(u)
                );
                return Err(("slide".into(), m));
            }
            out.push((n, [0.0; 3]));
        }
        Ok(out)
    }

    /// The message when no try works (D8).
    pub(crate) fn no_room(&self, at: &NoRoom, points: &[Vec3], nodes: &[usize]) -> String {
        let far = |n: &usize| norm(sub(points[*n], at.cell.place));
        let near = nodes.iter().copied().min_by(|a, b| far(a).total_cmp(&far(b)));
        let near = near.map_or([0.0; 3], |n| points[n]);
        let share = at.share;
        let so = if share > 0.0 {
            let one = |n: &Number| format!("{} = {:e}", n.name, n.value * share);
            let list: Vec<String> = self.numbers.iter().map(one).collect();
            format!(
                "The largest share of the move that still works is {share:.3}, with {} (in m)",
                list.join(", ")
            )
        } else {
            "No share of the move worked".into()
        };
        let p = |v: Vec3| format!("({:.6e}, {:.6e}, {:.6e})", v[0], v[1], v[2]);
        format!(
            "the new shape spoils cell {} at {}, near the point {} of the surfaces: {}. Spreading the move over more cells did \
             not help. {so}. Larger cells there, or a new mesh of the wanted shape, would give more room",
            at.cell.cell,
            p(at.cell.place),
            p(near),
            at.cell.why
        )
    }
}

fn diag(key: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path(key),
        line: None,
        message: message.into(),
    }
}

fn refused(list: Vec<Refusal>) -> Vec<Diagnostic> {
    list.into_iter().map(|(k, m)| diag(&k, m)).collect()
}

/// The table of a flow case; `None` without it (`Case::get` would give the defaults of an absent table).
fn table(case: &Case) -> Option<Result<Table, Vec<Refusal>>> {
    let data = case.tree.to_json();
    data["mesh"].get("reshape").map(Table::read)
}

/// Settings checks of the table (no mesh needed, D12).
pub fn check(case: &Case) -> Vec<Diagnostic> {
    let Some(read) = table(case) else {
        return Vec::new();
    };
    let mut out = refused(read.err().unwrap_or_default());
    for (on, other) in [
        (crate::sim::has_mesh_sliding(case), "[mesh.sliding]"),
        (crate::sim::has_mesh_overset(case), "[mesh.overset]"),
        (crate::sim::has_mesh_adapt(case), "[mesh.adapt]"),
        (crate::dynmesh::enabled(case), "dynamic_mesh.enabled"),
        (crate::cosim_case::present(case), "[cosim]"),
    ] {
        if on {
            out.push(diag(
                "",
                format!("is not available with {other}, which builds or moves its own mesh"),
            ));
        }
    }
    out
}

/// The normal of a flat surface of these area vectors; `None` where it is not flat.
pub(crate) fn flat_normal(areas: &[Vec3]) -> Option<Vec3> {
    let way = |s: Vec3, to: Vec3| if dot(s, to) < 0.0 { scale(s, -1.0) } else { s };
    let first = *areas.iter().find(|s| norm(**s) > 0.0)?;
    let mut sum = [0.0; 3];
    areas.iter().for_each(|s| axpy(&mut sum, 1.0, way(*s, first)));
    let n = unit(sum);
    let along = |s: &Vec3| norm(cross(unit(*s), n)) <= FLAT;
    areas.iter().filter(|s| norm(**s) > 0.0).all(along).then_some(n)
}

/// The mesh with the shape of the case's numbers (D4 to D11): `mesh` itself without the table or with all numbers 0.
pub fn apply(case: &Case, mesh: Mesh) -> Result<Mesh, Vec<Diagnostic>> {
    let Some(read) = table(case) else {
        return Ok(mesh);
    };
    let table = read.map_err(refused)?;
    let mut moving = BTreeSet::new();
    let mut slides: Vec<(BTreeSet<usize>, Vec3)> = Vec::new();
    for (key, list) in [("surfaces", &table.surfaces), ("slide", &table.slide)] {
        for name in list {
            let faces: BTreeSet<usize> = if let Some(p) = mesh.patch(name) {
                if p.periodic_with.is_some() || p.kind == PatchKind::Cyclic {
                    let m = format!("'{name}' is periodic: its partner would no longer fit it");
                    return Err(vec![diag(key, m)]);
                }
                p.faces().collect()
            } else if let Some(z) = mesh.face_zones().iter().find(|z| z.name == *name) {
                z.ids.iter().copied().collect()
            } else {
                let known = mesh.patches().iter().map(|p| p.name.as_str());
                let known: Vec<&str> = known.chain(mesh.face_zones().iter().map(|z| z.name.as_str())).collect();
                let m = format!(
                    "no patch or face zone named '{name}' in the mesh (it has: {})",
                    known.join(", ")
                );
                return Err(vec![diag(key, m)]);
            };
            if faces.is_empty() {
                return Err(vec![diag(key, format!("'{name}' holds no face"))]);
            }
            if key == "surfaces" {
                moving.extend(faces);
                continue;
            }
            let areas: Vec<Vec3> = faces.iter().map(|&f| mesh.face_area_vectors()[f]).collect();
            let Some(n) = flat_normal(&areas) else {
                let m = format!("'{name}' is not flat, so its points cannot slide on it");
                return Err(vec![diag(key, m)]);
            };
            slides.push((faces, n));
        }
    }
    if table.is_zero() {
        return Ok(mesh);
    }
    for p in mesh.patches().iter().filter(|p| p.kind == PatchKind::Empty) {
        let areas: Vec<Vec3> = p.faces().map(|f| mesh.face_area_vectors()[f]).collect();
        // one patch may hold both sides of a mesh in two dimensions, and named ones keep their part
        let own: BTreeSet<usize> = p.faces().filter(|f| !moving.contains(f)).collect();
        if let (Some(n), false) = (flat_normal(&areas), own.is_empty()) {
            slides.push((own, n));
        }
    }
    let (hold, stays) = holds(&mesh, &moving, &slides);
    let nodes: BTreeSet<usize> = moving.iter().flat_map(|&f| mesh.face_points(f).to_vec()).collect();
    let nodes: Vec<usize> = nodes.into_iter().collect();
    let name = |n: usize| stays.get(&n).cloned().unwrap_or_else(|| "another surface".into());
    let given = table.given(mesh.points(), &nodes, &hold, &name);
    let given = given.map_err(|r| refused(vec![r]))?;
    let failed = |e: rcfd_core::Error| vec![diag("", e.to_string())];
    let moved = {
        let cells = FlowCells::new(&mesh);
        settle(mesh.points(), &edges_of(&mesh), &hold, &given, &cells).map_err(failed)?
    };
    match moved {
        Ok(new) => {
            let out = mesh.at_points(new.points);
            out.validate().map_err(failed)?;
            Ok(out)
        }
        Err(no) => Err(vec![diag("numbers", table.no_room(&no, mesh.points(), &nodes))]),
    }
}

/// What every point may do (D4), and for the fixed ones what holds them.
fn holds(
    mesh: &Mesh,
    moving: &BTreeSet<usize>,
    slides: &[(BTreeSet<usize>, Vec3)],
) -> (Vec<Hold>, BTreeMap<usize, String>) {
    let mut normals: Vec<Vec<Vec3>> = vec![Vec::new(); mesh.n_points()];
    let mut named: BTreeSet<usize> = moving.clone();
    for (faces, n) in slides {
        let points: BTreeSet<usize> = faces.iter().flat_map(|&f| mesh.face_points(f).to_vec()).collect();
        points.iter().for_each(|&p| normals[p].push(*n));
        named.extend(faces);
    }
    let mut hold: Vec<Hold> = normals.iter().map(|n| Hold::of(n)).collect();
    let mut stays = BTreeMap::new();
    let mut stay = |f: usize, what: &dyn Fn() -> String| {
        for &p in mesh.face_points(f).iter().filter(|_| !named.contains(&f)) {
            hold[p] = Hold::Fixed;
            stays.entry(p).or_insert_with(what);
        }
    };
    for p in mesh.patches() {
        p.faces().for_each(|f| stay(f, &|| format!("the patch '{}'", p.name)));
    }
    for z in mesh.face_zones() {
        z.ids
            .iter()
            .for_each(|&f| stay(f, &|| format!("the face zone '{}'", z.name)));
    }
    if !mesh.cell_zones().is_empty() {
        let mut of: Vec<Vec<usize>> = vec![Vec::new(); mesh.n_cells()];
        for (i, z) in mesh.cell_zones().iter().enumerate() {
            z.ids.iter().for_each(|&c| of[c].push(i));
        }
        for (f, &n) in mesh.neighbour().iter().enumerate() {
            if of[mesh.owner()[f]] != of[n] {
                stay(f, &|| "the border of a cell zone".into());
            }
        }
    }
    for (p, h) in hold.iter().enumerate().filter(|(_, h)| **h == Hold::Fixed) {
        let _ = h;
        stays
            .entry(p)
            .or_insert_with(|| "three surfaces that slide, or a corner of them".into());
    }
    (hold, stays)
}
