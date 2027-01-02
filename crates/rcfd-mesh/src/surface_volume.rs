//! A closed surface with named regions to a volume mesh, in one call (F-1497, ADR 1623): the faults of the surface with
//! their places, the orientation of its shells, remeshing ([`crate::surface_remesh`]), tetrahedra ([`crate::tetmesh`])
//! and the solver mesh with one patch per region.

use crate::boundary_layers::{
    by_tag, layers_on_whole_groups, tags_of, BarePlace, GroupReport, LayerLimit, LayerRules, WallLayers, BARE,
};
use crate::crossings::crossings;
use crate::overset::triangle_solid_angle;
use crate::quality::{compute_metrics, Thresholds};
use crate::surface::{diagnose, edge_groups, DiagOptions, EdgeUse, TriSurface};
use crate::surface_remesh::{remesh, RemeshOptions, RemeshReport, SizeField, SurfaceQuery};
use crate::tetmesh::{tetrahedralize_bounded, TetOptions, TetReport};
use crate::Mesh;
use rcfd_core::vec3::{norm, scale, sub, Vec3};
use rcfd_core::{rcfd_info, Error, Result};
use std::collections::{BTreeMap, BTreeSet};

/// The options of [`volume_mesh`]. Make them with [`VolumeOptions::new`]: later options are added as fields.
#[derive(Debug, Clone)]
pub struct VolumeOptions {
    /// Edge lengths on the surface.
    pub size: SizeField,
    /// The remesher's options.
    pub remesh: RemeshOptions,
    /// The tetrahedral mesher's options.
    pub tet: TetOptions,
    /// Prism layers by the name of the patch (F-1749, ADR 1805 D8).
    pub layers: BTreeMap<String, WallLayers>,
    /// Those of them that must have layers at every point (F-1788, ADR 1844 D3).
    pub whole: BTreeSet<String>,
    /// Those of them that have fewer layers where there is less room (F-1846, ADR 1902 D5).
    pub fewer: BTreeSet<String>,
    /// Tries with smaller edges where the first surface gives no mesh (ADR 1760); [`VolumeOptions::new`] allows 8.
    pub more_tries: usize,
}

impl VolumeOptions {
    /// The defaults with the edge lengths `size`; `refuse_collinear` (ADR 1477) and `nearly_flat` (ADR 1745) are on.
    pub fn new(size: SizeField) -> Self {
        let mut options = Self::flat_only(size);
        options.tet.nearly_flat = 40.0;
        options
    }

    /// [`VolumeOptions::new`] without `nearly_flat`.
    fn flat_only(size: SizeField) -> Self {
        VolumeOptions {
            size,
            layers: BTreeMap::new(),
            whole: BTreeSet::new(),
            fewer: BTreeSet::new(),
            remesh: RemeshOptions {
                refuse_collinear: true,
                ..RemeshOptions::default()
            },
            tet: TetOptions::default(),
            more_tries: 8,
        }
    }
}

/// What [`volume_mesh`] made.
#[derive(Debug, Clone)]
pub struct Volume {
    /// The solver mesh; every patch is of kind wall and has the name of its region.
    pub mesh: Mesh,
    /// The remeshed surface.
    pub surface: TriSurface,
    /// The remesher's counters.
    pub remesh: RemeshReport,
    /// The tetrahedral mesher's counters.
    pub tet: TetReport,
    /// What became of the layers, where some were asked for.
    pub layers: Option<GroupReport>,
    /// Surfaces that were made; more than 1 if the first gave no mesh (ADR 1760).
    pub tries: usize,
    /// The least edge length that the later tries asked for, where they did; `None` after one try.
    pub finest: Option<f64>,
}

/// What is wrong with a surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultKind {
    /// A closed loop of edges that only one triangle uses.
    Hole,
    /// Edges that only one triangle uses and that form no closed loop.
    OpenEdges,
    /// Edges that three or more triangles use.
    SharedEdges,
    /// Edges whose two triangles point to different sides.
    TurnedTriangles,
    /// Vertices where two sheets of the surface touch.
    TouchingSheets,
}

/// A fault of a surface with its place.
#[derive(Debug, Clone, PartialEq)]
pub struct SurfaceFault {
    /// What it is.
    pub kind: FaultKind,
    /// How many edges, or vertices for [`FaultKind::TouchingSheets`].
    pub count: usize,
    /// The mean of a hole's vertices; else the first edge's middle, or the first vertex.
    pub at: Vec3,
    /// Lower corner of all its edges or vertices.
    pub lo: Vec3,
    /// Upper corner of all its edges or vertices.
    pub hi: Vec3,
    /// Tags of the triangles beside it.
    pub tags: BTreeSet<u32>,
}

fn mean(p: &[Vec3]) -> Vec3 {
    let mut m = [0.0; 3];
    for q in p {
        for k in 0..3 {
            m[k] += q[k];
        }
    }
    scale(m, 1.0 / p.len().max(1) as f64)
}

/// The fault of `edges`, the edges at `at` or at the first one's middle.
fn edge_fault(
    s: &TriSurface,
    kind: FaultKind,
    edges: &[((usize, usize), Vec<usize>)],
    at: Option<Vec3>,
) -> SurfaceFault {
    let ends = |e: &(usize, usize)| [s.points[e.0], s.points[e.1]];
    let all: Vec<Vec3> = edges.iter().flat_map(|(e, _)| ends(e)).collect();
    let (lo, hi) = extent(&all);
    SurfaceFault {
        kind,
        count: edges.len(),
        at: at.unwrap_or_else(|| mean(&ends(&edges[0].0))),
        lo,
        hi,
        tags: edges.iter().flat_map(|(_, t)| t.iter().map(|&i| s.tags[i])).collect(),
    }
}

/// The corners of the box around `points`.
pub fn extent(points: &[Vec3]) -> (Vec3, Vec3) {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in points {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    (lo, hi)
}

/// Everything that keeps `s` from being a closed surface with one side out, with its place. Empty for a surface that
/// [`diagnose`] calls a closed manifold.
pub fn surface_faults(s: &TriSurface) -> Vec<SurfaceFault> {
    let d = diagnose(s, &DiagOptions::default());
    let mut out = Vec::new();
    if d.is_closed_manifold() {
        return out;
    }
    let groups = edge_groups(&s.tris);
    let tris = |e: &(usize, usize)| -> Vec<usize> {
        groups
            .get(e)
            .map(|u| u.iter().map(|x| x.0).collect())
            .unwrap_or_default()
    };
    let mut in_hole = BTreeSet::new();
    for l in &d.open_loops {
        let edges: Vec<_> = (0..l.len())
            .map(|i| {
                let (a, b) = (l[i], l[(i + 1) % l.len()]);
                let e = (a.min(b), a.max(b));
                (e, tris(&e))
            })
            .collect();
        in_hole.extend(edges.iter().map(|x| x.0));
        let corners: Vec<Vec3> = l.iter().map(|&v| s.points[v]).collect();
        out.push(edge_fault(s, FaultKind::Hole, &edges, Some(mean(&corners))));
    }
    let mut of = |kind, wanted: &dyn Fn(&(usize, usize), &EdgeUse) -> bool| {
        let edges: Vec<_> = groups
            .iter()
            .filter(|(e, u)| wanted(e, u))
            .map(|(e, _)| (*e, tris(e)))
            .collect();
        if !edges.is_empty() {
            out.push(edge_fault(s, kind, &edges, None));
        }
    };
    of(FaultKind::OpenEdges, &|e, u| u.len() == 1 && !in_hole.contains(e));
    of(FaultKind::SharedEdges, &|_, u| u.len() > 2);
    of(FaultKind::TurnedTriangles, &|_, u| u.len() == 2 && u[0].1 == u[1].1);
    let touching = touching_vertices(s);
    if let Some((first, _)) = touching.first() {
        let points: Vec<Vec3> = touching.iter().map(|(v, _)| s.points[*v]).collect();
        let (lo, hi) = extent(&points);
        out.push(SurfaceFault {
            kind: FaultKind::TouchingSheets,
            count: touching.len(),
            at: s.points[*first],
            lo,
            hi,
            tags: touching
                .iter()
                .flat_map(|(_, t)| t.iter().map(|&i| s.tags[i]))
                .collect(),
        });
    }
    out
}

/// The vertices whose triangles form more than one fan, with those triangles. Vertices on an open or shared edge are left
/// out: that edge is the fault.
fn touching_vertices(s: &TriSurface) -> Vec<(usize, Vec<usize>)> {
    let mut on_bad_edge = BTreeSet::new();
    for ((a, b), u) in edge_groups(&s.tris) {
        if u.len() != 2 {
            on_bad_edge.extend([a, b]);
        }
    }
    let mut at: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, t) in s.tris.iter().enumerate() {
        for &v in t {
            at.entry(v).or_default().push(i);
        }
    }
    at.retain(|v, tris| {
        if on_bad_edge.contains(v) {
            return false;
        }
        // walk one fan from the first triangle over the edges through v
        let mut seen = BTreeSet::from([tris[0]]);
        let mut todo = vec![tris[0]];
        while let Some(i) = todo.pop() {
            for &j in tris.iter() {
                if !seen.contains(&j) && s.tris[i].iter().any(|x| x != v && s.tris[j].contains(x)) {
                    seen.insert(j);
                    todo.push(j);
                }
            }
        }
        seen.len() < tris.iter().collect::<BTreeSet<_>>().len()
    });
    at.into_iter().collect()
}

/// What [`orient_shells`] found and did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Shells {
    /// Closed shells of the surface.
    pub count: usize,
    /// Separate volumes: shells inside an even number of others.
    pub volumes: usize,
    /// The tags of each shell that was turned.
    pub turned: Vec<BTreeSet<u32>>,
}

/// Turn every shell of a closed surface to the side its place asks for: outward inside an even number of the others,
/// inward inside an odd number (ADR 1623 D3). A surface that is right already is not touched.
pub fn orient_shells(s: &mut TriSurface) -> Shells {
    let shells = shells(&s.tris);
    let boxes: Vec<(Vec3, Vec3)> = shells
        .iter()
        .map(|sh| {
            let p: Vec<Vec3> = sh.iter().flat_map(|&i| s.tri_points(i)).collect();
            extent(&p)
        })
        .collect();
    let mut out = Shells {
        count: shells.len(),
        ..Shells::default()
    };
    let mut turn = Vec::new();
    for (i, sh) in shells.iter().enumerate() {
        let x = s.points[s.tris[sh[0]][0]];
        let around = (0..shells.len())
            .filter(|&j| j != i && (0..3).all(|k| boxes[j].0[k] <= x[k] && x[k] <= boxes[j].1[k]))
            .filter(|&j| {
                let omega: f64 = shells[j]
                    .iter()
                    .map(|&t| {
                        let [a, b, c] = s.tri_points(t);
                        triangle_solid_angle(x, a, b, c)
                    })
                    .sum();
                omega.abs() > 2.0 * std::f64::consts::PI
            })
            .count();
        let outward = around % 2 == 0;
        out.volumes += outward as usize;
        let volume: f64 = sh
            .iter()
            .map(|&t| {
                let [a, b, c] = s.tri_points(t);
                rcfd_core::vec3::dot(a, rcfd_core::vec3::cross(b, c)) / 6.0
            })
            .sum();
        if (volume > 0.0) != outward {
            turn.push(i);
        }
    }
    for i in turn {
        out.turned.push(shells[i].iter().map(|&t| s.tags[t]).collect());
        for &t in &shells[i] {
            s.tris[t].swap(1, 2);
        }
    }
    out
}

/// The triangles of each edge-connected part, the parts in the order of their first triangle.
fn shells(tris: &[[usize; 3]]) -> Vec<Vec<usize>> {
    let groups = edge_groups(tris);
    let mut part = vec![usize::MAX; tris.len()];
    let mut out: Vec<Vec<usize>> = Vec::new();
    for start in 0..tris.len() {
        if part[start] != usize::MAX {
            continue;
        }
        let n = out.len();
        part[start] = n;
        let (mut todo, mut mine) = (vec![start], Vec::new());
        while let Some(i) = todo.pop() {
            mine.push(i);
            for k in 0..3 {
                let (a, b) = (tris[i][k], tris[i][(k + 1) % 3]);
                for &(j, _) in groups.get(&(a.min(b), a.max(b))).into_iter().flatten() {
                    if part[j] == usize::MAX {
                        part[j] = n;
                        todo.push(j);
                    }
                }
            }
        }
        mine.sort_unstable();
        out.push(mine);
    }
    out
}

/// Fewest tetrahedra that a surface of `area` gives when no edge is longer than 4/3 of `size`, the length at which the
/// remesher splits (ADR 1623 D7): a triangle has at most the area of the equilateral one, a tetrahedron four faces.
pub fn fewest_cells(area: f64, size: f64) -> u64 {
    let edge = 4.0 / 3.0 * size;
    (area / (0.25 * 3.0f64.sqrt() * edge * edge) / 4.0) as u64
}

/// More places than this and the whole surface gets finer (ADR 1760 D2).
const MAX_PLACES: usize = 100;

/// Surfaces on which layers are tried; what has steep faces or vanishing heights then is refused (ADR 1844 D9).
const LAYER_TRIES: usize = 3;

/// Faults of a surface that the message names.
const MAX_TOLD: usize = 5;

/// What stopped a try, and where.
struct Stop {
    why: String,
    at: Option<Vec3>,
}

fn longest_edge([a, b, c]: [Vec3; 3]) -> f64 {
    norm(sub(b, a)).max(norm(sub(c, b))).max(norm(sub(a, c)))
}

/// The volume mesh of the closed, rightly oriented surface `s` ([`surface_faults`], [`orient_shells`]); tag `k` becomes the
/// patch `names[k]`.
///
/// Where the remeshed surface crosses itself or cannot be filled, it is made again with smaller edges: at the crossing, or
/// everywhere if there is none (ADR 1760). A surface that gives a mesh at the first try is not touched by this. One that no
/// size can help, as it is open or its triangles are not turned alike, is refused after the first try (ADR 1894).
pub fn volume_mesh(s: &TriSurface, names: &BTreeMap<u32, String>, opt: &VolumeOptions) -> Result<Volume> {
    let mut size = opt.size.clone();
    let mut finest: Option<f64> = None;
    let mut most = usize::MAX;
    let mut poor: Option<Volume> = None;
    let mut failed = None;
    let (mut tries, mut layered) = (0, 0);
    loop {
        let (surface, report) = match remesh(s, &size, &opt.remesh) {
            Ok(made) => made,
            Err(e) => {
                refuse_faults(s, tries + 1)?;
                return Err(e);
            }
        };
        if let Some(e) = failed.filter(|_| surface.n_tris() > most) {
            return poor.ok_or(e);
        }
        tries += 1;
        if tries == 1 {
            most = 8 * surface.n_tris() + 2000;
        }
        let longest = |i: &usize| longest_edge(surface.tri_points(*i));
        // where the layers need shorter edges, and the refusal if none come (ADR 1844 D9)
        let (mut coarse, mut bare) = (BTreeSet::new(), None);
        let crossed: BTreeSet<usize> = crossings(&surface).into_iter().flat_map(|(a, b)| [a, b]).collect();
        let stop = if let Some(&i) = crossed.first() {
            if tries == 1 {
                refuse_crossed_input(s)?;
            }
            Stop {
                why: "the surface made of these edges crosses itself".into(),
                at: Some(mean(&surface.tri_points(i))),
            }
        } else {
            match tetrahedralize_bounded(&surface, &opt.tet) {
                Ok(tm) => match tm.to_mesh(names) {
                    Ok(mesh) => {
                        let good = tm.report.angle_left == 0;
                        let v = Volume {
                            mesh,
                            surface: surface.clone(),
                            remesh: report,
                            tet: tm.report,
                            tries,
                            finest,
                            layers: None,
                        };
                        if opt.layers.is_empty() {
                            if good {
                                return Ok(v);
                            }
                            poor.get_or_insert(v);
                        } else {
                            // on the surface that could be filled (F-1749, ADR 1805 D8), the inside made anew
                            let with = |(mesh, r): (Mesh, GroupReport)| Volume {
                                mesh,
                                tet: r.tet.clone(),
                                layers: Some(r),
                                ..v
                            };
                            match with_layers(&surface, names, opt)? {
                                Layered::Good(m) => return Ok(with(*m)),
                                Layered::Steep(m, tris) => {
                                    poor.get_or_insert(with(*m));
                                    coarse = tris;
                                }
                                Layered::Bare(e, tris) => {
                                    bare = Some(e);
                                    coarse = tris;
                                }
                            }
                        }
                        Stop {
                            why: String::new(),
                            at: None,
                        }
                    }
                    Err(e) => Stop {
                        why: e.to_string(),
                        at: None,
                    },
                },
                Err(e) => Stop {
                    why: e.error.to_string(),
                    at: e.at,
                },
            }
        };
        if tries == 1 {
            refuse_faults(s, tries)?;
        }
        let all = (0..surface.n_tris()).map(|i| longest(&i)).fold(0.0, f64::max);
        let error = bare.unwrap_or_else(|| no_volume(&stop, &surface, all, tries));
        layered += usize::from(!coarse.is_empty());
        if tries > opt.more_tries || layered == LAYER_TRIES {
            // a mesh with steep faces is better than none
            return poor.ok_or(error);
        }
        failed = Some(error);
        let places = if crossed.is_empty() { &coarse } else { &crossed };
        let finer: Vec<SizeField> = if (1..=MAX_PLACES).contains(&places.len()) {
            let near = |i: &usize| {
                let (lo, hi) = extent(&surface.tri_points(*i));
                let h = 0.5 * longest(i);
                // what lies across a narrow room, or round a corner, is as coarse
                let more = if crossed.is_empty() { h } else { 0.0 };
                SizeField::Box {
                    lo: lo.map(|x| x - more),
                    hi: hi.map(|x| x + more),
                    h,
                }
            };
            places.iter().map(near).collect()
        } else {
            vec![SizeField::Uniform(0.5 * all)]
        };
        rcfd_info!(
            "try {tries} gave no good mesh with {} triangles ({}); the surface is made finer {}",
            surface.n_tris(),
            if coarse.is_empty() {
                stop.why.as_str()
            } else {
                "the cells beside the layers"
            },
            if finer.len() == places.len() {
                format!("at {} of them", places.len())
            } else {
                "everywhere".into()
            }
        );
        for f in &finer {
            if let SizeField::Box { h, .. } | SizeField::Uniform(h) = f {
                finest = Some(finest.map_or(*h, |x| x.min(*h)));
            }
        }
        size = SizeField::Min(std::iter::once(size).chain(finer).collect());
    }
}

/// What became of the layers on one surface.
enum Layered {
    Good(Box<(Mesh, GroupReport)>),
    /// Faces above the error limit of the mesh check, and the triangles nearest to them.
    Steep(Box<(Mesh, GroupReport)>, BTreeSet<usize>),
    /// Refused, since heights vanished where a cell would turn over, and the triangles there.
    Bare(Error, BTreeSet<usize>),
}

fn with_layers(s: &TriSurface, names: &BTreeMap<u32, String>, opt: &VolumeOptions) -> Result<Layered> {
    let wanted = by_tag(names, &opt.layers)?;
    let layers = |whole: BTreeSet<u32>| {
        let rules = LayerRules {
            whole,
            fewer: tags_of(names, &opt.fewer),
        };
        layers_on_whole_groups(s, &wanted, &rules, &opt.tet, names)
    };
    match layers(tags_of(names, &opt.whole)) {
        Ok((mesh, report)) => {
            let limit = Thresholds::default().non_orthogonality_error;
            let angles = compute_metrics(&mesh).non_orthogonality;
            let near = SurfaceQuery::new(s);
            let steep = (0..angles.len()).filter(|&f| angles[f] > limit);
            let tris: BTreeSet<usize> = steep.map(|f| near.closest(mesh.face_centres()[f]).1).collect();
            let made = Box::new((mesh, report));
            Ok(if tris.is_empty() {
                Layered::Good(made)
            } else {
                Layered::Steep(made, tris)
            })
        }
        Err(e) if e.to_string().contains(BARE) => {
            // the same without the refusal tells the places; only a cell that turns over may come from long edges
            let (_, report) = layers(BTreeSet::new())?;
            if report.bare.iter().any(|p| p.reason != LayerLimit::InvalidCell) {
                return Err(e);
            }
            let touches = |i: &usize| {
                let t = s.tri_points(*i);
                let of = |p: &BarePlace| t.iter().any(|&x| norm(sub(x, p.place)) <= 0.5 * p.size);
                report.bare.iter().any(of)
            };
            Ok(Layered::Bare(e, (0..s.n_tris()).filter(touches).collect()))
        }
        Err(e) => Err(e),
    }
}

/// An input with a fault that smaller edges do not change gives no mesh, however fine it is (ADR 1894).
fn refuse_faults(s: &TriSurface, tries: usize) -> Result<()> {
    let say = |f: &SurfaceFault| {
        let n = f.count;
        let (what, cure) = match f.kind {
            FaultKind::Hole => (format!("the surface is open: a hole of {n} edges"), "close it there"),
            FaultKind::OpenEdges => (
                format!("the surface is open: {n} edges with one triangle"),
                "close it there",
            ),
            FaultKind::SharedEdges => (
                format!("{n} edges have more than two triangles"),
                "leave one skin there",
            ),
            FaultKind::TurnedTriangles => (
                format!("{n} edges lie between triangles that point to different sides"),
                "turn the piece on one side of them",
            ),
            FaultKind::TouchingSheets => (
                format!("two sheets touch in {n} points"),
                "part them, or join them along an edge",
            ),
        };
        let [x, y, z] = f.at;
        let first = if f.kind == FaultKind::Hole {
            "round"
        } else {
            "the first near"
        };
        format!("{what}, {first} ({x:.5e}, {y:.5e}, {z:.5e}) m; {cure}")
    };
    let mut told: Vec<String> = surface_faults(s).iter().take(MAX_TOLD).map(say).collect();
    if told.is_empty() && s.enclosed_volume() <= 0.0 {
        told.push("the surface is inside out; turn all its triangles".into());
    }
    if told.is_empty() {
        return Ok(());
    }
    Err(Error::Mesh(format!(
        "no mesh after {tries} {}, and a smaller size cannot help: {}",
        if tries == 1 { "try" } else { "tries" },
        told.join("; ")
    )))
}

/// An input that crosses itself has no inside, however fine it is (ADR 1760 D7).
fn refuse_crossed_input(s: &TriSurface) -> Result<()> {
    let found = crossings(s);
    let Some(&(i, _)) = found.first() else { return Ok(()) };
    let at = mean(&s.tri_points(i));
    Err(Error::Mesh(format!(
        "the surface crosses itself: {} pairs of its triangles cut through each other, the first near ({:.5e}, {:.5e}, {:.5e}) \
         m; repair the shape there",
        found.len(),
        at[0],
        at[1],
        at[2]
    )))
}

/// The message after the last try (ADR 1760 D8).
fn no_volume(stop: &Stop, surface: &TriSurface, longest: f64, tries: usize) -> Error {
    let place = stop.at.map_or(String::new(), |p| {
        let (at, i, _) = SurfaceQuery::new(surface).closest(p);
        format!(
            " near ({:.5e}, {:.5e}, {:.5e}) m, where an edge is {:.3e} m long",
            at[0],
            at[1],
            at[2],
            longest_edge(surface.tri_points(i))
        )
    });
    Error::Mesh(format!(
        "no mesh after {tries} {}, the last with edges of up to {longest:.3e} m: {}{place}; give a smaller size, or look for a \
         very thin wall or a sharp corner there",
        if tries == 1 { "try" } else { "tries" },
        stop.why.trim_start_matches("mesh error: ")
    ))
}
