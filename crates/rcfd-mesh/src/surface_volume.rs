//! A closed surface with named regions to a volume mesh, in one call (F-1497, ADR 1623): the faults of the surface with
//! their places, the orientation of its shells, remeshing ([`crate::surface_remesh`]), tetrahedra ([`crate::tetmesh`])
//! and the solver mesh with one patch per region.

use crate::overset::triangle_solid_angle;
use crate::surface::{diagnose, edge_groups, DiagOptions, EdgeUse, TriSurface};
use crate::surface_remesh::{remesh, RemeshOptions, RemeshReport, SizeBox, SizeField};
use crate::tetmesh::{tetrahedralize, TetOptions, TetReport};
use crate::Mesh;
use rcfd_core::vec3::{norm, scale, sub, Vec3};
use rcfd_core::Result;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// The options of [`volume_mesh`]. Make them with [`VolumeOptions::new`]: later options are added as fields.
#[derive(Debug, Clone)]
pub struct VolumeOptions {
    /// Edge lengths on the surface.
    pub size: SizeField,
    /// Sizes in boxes, on the surface and in the volume (ADR 1631 D2).
    pub regions: Vec<SizeBox>,
    /// The remesher's options.
    pub remesh: RemeshOptions,
    /// The tetrahedral mesher's options.
    pub tet: TetOptions,
}

impl VolumeOptions {
    /// The defaults with the edge lengths `size`; `refuse_collinear` is on (ADR 1477).
    pub fn new(size: SizeField) -> Self {
        VolumeOptions {
            size,
            regions: Vec::new(),
            remesh: RemeshOptions {
                refuse_collinear: true,
                ..RemeshOptions::default()
            },
            tet: TetOptions::default(),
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

/// Fewest tetrahedra that one of `regions` gives in the closed surface `s` (ADR 1631 D3): what of the region is surely
/// inside, over the volume of the regular tetrahedron with the largest circumradius that is not split.
pub fn fewest_cells_in(s: &TriSurface, regions: &[SizeBox]) -> u64 {
    let (lo, hi) = extent(&s.points);
    let outside = (0..3).map(|k| hi[k] - lo[k]).product::<f64>() - s.enclosed_volume();
    let largest = 8.0 * 3.0f64.sqrt() / 27.0 * std::f64::consts::FRAC_1_SQRT_2.powi(3);
    regions
        .iter()
        .map(|b| {
            let part: f64 = (0..3)
                .map(|k| (b.hi[k].min(hi[k]) - b.lo[k].max(lo[k])).max(0.0))
                .product();
            ((part - outside) / (largest * b.h.powi(3))).max(0.0) as u64
        })
        .max()
        .unwrap_or(0)
}

/// What [`join_vertices`] did.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Joined {
    /// Vertices joined to an earlier one.
    pub vertices: usize,
    /// Triangles dropped because two of their vertices became one.
    pub triangles: usize,
    /// The longest way a vertex moved.
    pub largest: f64,
}

/// Join each vertex, in their order, to the first kept vertex within `tol`, else keep it; drop the triangles that lose an
/// edge (ADR 1631 D5).
pub fn join_vertices(s: &mut TriSurface, tol: f64) -> Joined {
    let mut out = Joined::default();
    let cell = |p: Vec3| p.map(|x| (x / tol).floor() as i64);
    let mut kept: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
    let mut points: Vec<Vec3> = Vec::new();
    let mut now = Vec::with_capacity(s.points.len());
    for &p in &s.points {
        let c = cell(p);
        let mut first: Option<usize> = None;
        for i in 0..27i64 {
            let near = [c[0] + i % 3 - 1, c[1] + i / 3 % 3 - 1, c[2] + i / 9 - 1];
            for &v in kept.get(&near).into_iter().flatten() {
                if norm(sub(points[v], p)) <= tol && first.map_or(true, |f| v < f) {
                    first = Some(v);
                }
            }
        }
        now.push(match first {
            Some(v) => {
                out.vertices += 1;
                out.largest = out.largest.max(norm(sub(points[v], p)));
                v
            }
            None => {
                kept.entry(c).or_default().push(points.len());
                points.push(p);
                points.len() - 1
            }
        });
    }
    let (mut tris, mut tags) = (Vec::new(), Vec::new());
    for (t, tag) in s.tris.iter().zip(&s.tags) {
        let t = t.map(|v| now[v]);
        if t[0] == t[1] || t[1] == t[2] || t[2] == t[0] {
            out.triangles += 1;
        } else {
            tris.push(t);
            tags.push(*tag);
        }
    }
    (s.points, s.tris, s.tags) = (points, tris, tags);
    out
}

/// The volume mesh of the closed, rightly oriented surface `s` ([`surface_faults`], [`orient_shells`]); tag `k` becomes the
/// patch `names[k]`.
pub fn volume_mesh(s: &TriSurface, names: &BTreeMap<u32, String>, opt: &VolumeOptions) -> Result<Volume> {
    let mut tet = opt.tet.clone();
    let (surface, remesh) = if opt.regions.is_empty() {
        remesh(s, &opt.size, &opt.remesh)?
    } else {
        let mut all = vec![opt.size.clone()];
        all.extend(opt.regions.iter().map(|b| SizeField::Graded(*b)));
        tet.sizes.extend(&opt.regions);
        remesh(s, &SizeField::Min(all), &opt.remesh)?
    };
    // prism layers that shrink the surface belong here
    if !opt.regions.is_empty() {
        let points = (fewest_cells_in(&surface, &opt.regions) as usize).saturating_mul(20);
        tet.max_steiner_factor = tet.max_steiner_factor.max(points / surface.points.len().max(1));
    }
    let tm = tetrahedralize(&surface, &tet)?;
    let mesh = tm.to_mesh(names)?;
    Ok(Volume {
        mesh,
        surface,
        remesh,
        tet: tm.report,
    })
}
