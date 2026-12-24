//! F-1237 (ADR 1449): with `[dynamic_mesh.remeshing] long_edge_split = "absorbing"` no long edge stays on the rim of the piston of
//! ADR 1243 (P-F, `improvement_collapse = "made_edges"`) and of ADR 1165 (P-R, `"cavity_edges"`), and the smallest mean ratio stays at
//! or above 0.25. Checks A, C and E of ADR 1449, limits as registered there before this file existed. The library loop is that of
//! `remeshing_fast_piston_f1233.rs`.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::expr::{Compiled, Expr};
use rcfd_core::vec3::{norm, sub, Vec3};
use rcfd_fv::compressible::{CompSettings, CompressibleSolver, Gas, Prim};
use rcfd_fv::FvGeometry;
use rcfd_mesh::remesh::{box_planes, mean_ratio, remap, AxisPlane, RemeshSettings, TetRemesher};
use rcfd_mesh::surface::box_surface;
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_mesh::Mesh;
use std::collections::BTreeSet;
use std::sync::Arc;

/// ADR 1449 c2 (the acceptance).
const Q_MIN: f64 = 0.25;
/// ADR 1449 c1: steps in a row that a rim edge may be longer than `l_max`.
const STREAK: usize = 50;
/// ADR 1243 A-eq (F-1233's acceptance; ADR 1165 R-eq).
const EQ: f64 = 1e-12;
/// ADR 1243 A-A1 (F-1233's acceptance; ADR 1165 R-A1).
const ISENTROPE: f64 = 2e-2;
/// ADR 1243 A-B4 (F-1233's acceptance; ADR 1165 R-B4).
const MIN_EVENTS: usize = 5;
/// ADR 1243 A-B2s and A-B3 (F-1233's acceptance; ADR 1165 R-B2s and R-B3).
const CONSERVE: f64 = 1e-13;
const GAMMA: f64 = 1.4;
const H0: f64 = 0.035;
const DX: &str = "-0.3 [m] * (1 - cos(pi * t / 4 [s]))";

/// P-R of ADR 1165 with the rule `rule` of the improvement collapse (P-F of ADR 1243 with `made_edges`) and the line `split`.
fn piston(rule: &str, split: &str) -> String {
    format!(
        r#"
[mesh]
generator = "box_3d"
nx = 20
ny = 2
nz = 2
lx = 1.0
ly = 0.1
lz = 0.1

[solver]
algorithm = "compressible"
end_time = 4.0

[compressible]
flux = "hllc"
reconstruction = "tvd_van_leer"
rk_order = 3
cfl = 0.4
gamma = 1.4

[compressible.initial.left]
density = 1.0
pressure = 1.0

[dynamic_mesh]
enabled = true
deformation = "remeshing"
moving_patches = ["xmax"]
displacement_expression_x = "{DX}"

[dynamic_mesh.remeshing]
h0 = 0.035
improvement_collapse = "{rule}"
{split}
"#
    )
}

fn at(c: &Compiled, t: f64) -> f64 {
    c.eval(&[0.0, 0.0, 0.0, t])
}

/// The tree's end test of a transient compressible run.
fn ended(time: f64, end: f64) -> bool {
    time >= end - 1e-12 * end.max(1.0)
}

fn geom(r: &TetRemesher) -> FvGeometry {
    FvGeometry::new(Arc::new(r.mesh().unwrap())).unwrap()
}

/// Smallest absolute mean ratio over the cells of a tetrahedral solver mesh (the four points of each cell's faces).
fn tree_quality(m: &Mesh) -> f64 {
    let mut q = f64::INFINITY;
    for c in 0..m.n_cells() {
        let mut v: Vec<usize> = m
            .cell_faces(c)
            .iter()
            .flat_map(|&f| m.face_points(f).to_vec())
            .collect();
        v.sort_unstable();
        v.dedup();
        assert_eq!(v.len(), 4, "cell {c} is not a tetrahedron");
        q = q.min(mean_ratio(&[0, 1, 2, 3].map(|i| m.points()[v[i]])).abs());
    }
    q
}

/// The planes that `p` lies on, as a bit mask.
fn planes_of(r: &TetRemesher, p: Vec3) -> u32 {
    let on = |(k, q): (usize, &AxisPlane)| u32::from(p[q.axis] == q.value) << k;
    r.planes().iter().enumerate().map(on).sum()
}

/// The edges on two planes longer than `l_max`: the planes and the two ends.
fn long_rim(r: &TetRemesher) -> Vec<(u32, [Vec3; 2])> {
    let p = r.points();
    let mut edges = BTreeSet::new();
    for c in r.cells() {
        for i in 0..4 {
            for j in 0..i {
                edges.insert((c[i].min(c[j]), c[i].max(c[j])));
            }
        }
    }
    edges
        .into_iter()
        .filter(|&(a, b)| norm(sub(p[a], p[b])) > r.settings().l_max)
        .map(|(a, b)| (planes_of(r, p[a]) & planes_of(r, p[b]), [p[a], p[b]]))
        .filter(|e| e.0.count_ones() == 2)
        .collect()
}

/// The longest streak of a long rim edge over the steps.
#[derive(Default)]
struct Streaks {
    live: Vec<(u32, [Vec3; 2], usize)>,
    longest: usize,
}

impl Streaks {
    fn step(&mut self, r: &TetRemesher) {
        let near = 0.5 * r.settings().l_min;
        let next = long_rim(r).into_iter().map(|(line, e)| {
            // the coordinate along the line is the one in which the ends differ
            let along = (0..3).find(|&d| e[0][d] != e[1][d]).unwrap();
            let at = |e: &[Vec3; 2]| (e[0][along].min(e[1][along]), e[0][along].max(e[1][along]));
            let same = |o: &&(u32, [Vec3; 2], usize)| {
                let (x, y) = (at(&o.1), at(&e));
                o.0 == line && (x.0 - y.0).abs() < near && (x.1 - y.1).abs() < near
            };
            (line, e, self.live.iter().find(same).map_or(1, |o| o.2 + 1))
        });
        let next: Vec<_> = next.collect();
        self.longest = next.iter().map(|e| e.2).fold(self.longest, usize::max);
        self.live = next;
    }
}

/// `p_bar V^gamma`, the total mass and the volume of a tree state.
fn isentrope_and_mass(s: &Simulation) -> (f64, f64, f64) {
    let v = s.geom.mesh.cell_volumes();
    let vol: f64 = v.iter().sum();
    let pv: f64 = s.field("p").unwrap().iter().zip(v).map(|(p, v)| p * v).sum();
    let m: f64 = s.field("rho").unwrap().iter().zip(v).map(|(r, v)| r * v).sum();
    (pv / vol * vol.powf(GAMMA), m, vol)
}

/// What the library loop gives: the cell count after every step, the final primitives and time, the events that changed the mesh, the
/// smallest mean ratio after the steps (before their events) and after the events, and the longest streak.
struct Lib {
    cells: Vec<usize>,
    prim: Vec<Prim>,
    time: f64,
    events: usize,
    q: [f64; 2],
    streak: usize,
}

fn lib_run(made: bool, absorbing: bool) -> Lib {
    let ctx = rcfd_api::exprs::spatial_context(&Case::parse_toml(&piston("made_edges", "")).unwrap());
    let dx = &Expr::parse(DX).unwrap().compile(&ctx).unwrap();
    let end = 4.0;
    let opt = TetOptions {
        size: Some(H0),
        quality_sweeps: 3,
        ..TetOptions::default()
    };
    let tm = tetrahedralize(&box_surface([0.0; 3], [1.0, 0.1, 0.1], [20, 2, 2]), &opt).unwrap();
    let settings = RemeshSettings {
        collapse_made_edges: made,
        absorbing_split: absorbing,
        ..RemeshSettings::for_size(H0)
    };
    let mut r = TetRemesher::from_tet_mesh(&tm, box_planes([0.0; 3], [1.0, 0.1, 0.1]), settings).unwrap();
    let rest = Prim {
        rho: 1.0,
        u: [0.0; 3],
        p: 1.0,
    };
    let mut s = CompressibleSolver::new(geom(&r), Gas { gamma: GAMMA }, CompSettings::default(), |_| rest).unwrap();
    let mut streaks = Streaks::default();
    let (mut cells, mut events, mut q) = (Vec::new(), 0usize, [r.min_quality(); 2]);
    while !ended(s.time, end) {
        let dt = s.max_dt().min((end - s.time).max(1e-300));
        r.move_plane_with_band(1, 1.0 + at(dx, s.time + dt), 2.0 * H0).unwrap();
        s.step_ale(geom(&r), dt).unwrap();
        q[0] = q[0].min(r.min_quality());
        if let Some(ch) = r.remesh().unwrap() {
            events += 1;
            let g = geom(&r);
            let u = remap(&ch, &s.u, s.geom.mesh.cell_volumes(), g.mesh.cell_volumes());
            s.replace_mesh(g, u).unwrap();
            q[1] = q[1].min(r.min_quality());
        }
        streaks.step(&r);
        cells.push(s.geom.n_cells());
    }
    Lib {
        cells,
        prim: s.primitives(),
        time: s.time,
        events,
        q,
        streak: streaks.longest,
    }
}

/// A of ADR 1449 for one collapse rule: the case through the tree against the library loop.
fn a(id: &str, rule: &str) {
    let case = Case::parse_toml(&piston(rule, "long_edge_split = \"absorbing\"")).unwrap_or_else(|d| panic!("{d:?}"));
    assert!(case.semantic_errors().is_empty(), "{:?}", case.semantic_errors());
    let ctx = rcfd_api::exprs::spatial_context(&case);
    let dx = Expr::parse(DX).unwrap().compile(&ctx).unwrap();
    let mut s = Simulation::new(&case).unwrap_or_else(|d| panic!("{d:?}"));
    let (inv0, mut mass, _) = isentrope_and_mass(&s);
    let (mut b2s, mut b3, mut cells, mut q_tree) = (0.0f64, 0.0f64, Vec::new(), tree_quality(&s.geom.mesh));
    loop {
        let sum = s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
        cells.push(s.geom.n_cells());
        q_tree = q_tree.min(tree_quality(&s.geom.mesh));
        let (_, m, vol) = isentrope_and_mass(&s);
        b2s = b2s.max((m - mass).abs() / mass);
        mass = m;
        b3 = b3.max((vol / (0.01 * (1.0 + at(&dx, s.solver_time()))) - 1.0).abs());
        if sum.done {
            break;
        }
    }
    let a1 = isentrope_and_mass(&s).0 / inv0 - 1.0;
    let f = |n: &str| s.field(n).unwrap();
    let (rho, ux, uy, uz, p) = (f("rho"), f("ux"), f("uy"), f("uz"), f("p"));
    let lib = lib_run(rule == "made_edges", true);
    let (prim, lib_time, events, q) = (lib.prim, lib.time, lib.events, lib.q);
    assert_eq!(cells, lib.cells, "A-eq: cell count after every step");
    let max = |g: &dyn Fn(&Prim) -> f64| prim.iter().map(g).fold(0.0f64, f64::max);
    let (rho_max, p_max, c0) = (max(&|q| q.rho), max(&|q| q.p), GAMMA.sqrt());
    let mut e = [0.0f64; 3];
    for (i, b) in prim.iter().enumerate() {
        e[0] = e[0].max((rho[i] - b.rho).abs() / rho_max);
        e[1] = e[1].max((p[i] - b.p).abs() / p_max);
        for (k, a) in [ux[i], uy[i], uz[i]].into_iter().enumerate() {
            e[2] = e[2].max((a - b.u[k]).abs() / c0);
        }
    }
    let et = (s.solver_time() - lib_time).abs() / lib_time;
    println!(
        "{id}: A-L longest streak {} (limit {STREAK}); A-Q smallest mean ratio: tree after every step {q_tree:.4}; library after the steps {:.4}, after the events {:.4} (limit >= {Q_MIN})",
        lib.streak, q[0], q[1]
    );
    println!(
        "{id}: A-eq {} steps, rho {:.2e}, p {:.2e}, u {:.2e}, time {et:.2e} (limit {EQ:e}); A-A1 {a1:.3e}; A-B4 {events}; \
         A-B2s {b2s:.2e}; A-B3 {b3:.2e}",
        cells.len(),
        e[0],
        e[1],
        e[2]
    );
    assert!(lib.streak <= STREAK, "A-L {}", lib.streak);
    assert!(q_tree >= Q_MIN && q[0] >= Q_MIN && q[1] >= Q_MIN, "A-Q {q_tree} {q:?}");
    assert!(e.iter().all(|x| *x <= EQ) && et <= EQ, "A-eq {e:?} {et}");
    assert!(a1.abs() <= ISENTROPE, "A-A1 {a1}");
    assert!(events >= MIN_EVENTS, "A-B4 {events}");
    assert!(b2s <= CONSERVE, "A-B2s {b2s}");
    assert!(b3 <= CONSERVE, "A-B3 {b3}");
}

#[test]
fn a_p_f_with_made_edges() {
    a("P-F", "made_edges");
}

#[test]
fn a_p_r_with_cavity_edges() {
    a("P-R", "cavity_edges");
}

/// C of ADR 1449, the negative control: without the key a rim edge stays long.
#[test]
fn c_without_the_key_a_rim_edge_stays() {
    for (id, made) in [("P-F", true), ("P-R", false)] {
        let lib = lib_run(made, false);
        println!(
            "{id} without the key: longest streak {} (above {STREAK}), mean ratio {:.4}",
            lib.streak, lib.q[0]
        );
        assert!(lib.streak > STREAK, "C {id}: {}", lib.streak);
    }
}

/// E of ADR 1449: a value outside the enumeration is a located error, and the default leaves the text and the hash of a case alone.
#[test]
fn e_the_key() {
    let d = Case::parse_toml(&piston("made_edges", "long_edge_split = \"nearest\"")).expect_err("E: accepted");
    let paths: Vec<&str> = d.iter().map(|x| x.path.as_str()).collect();
    println!("E: {paths:?}");
    assert!(paths.contains(&"dynamic_mesh.remeshing.long_edge_split"));
    let [none, default, other] = ["", "long_edge_split = \"midpoint\"", "long_edge_split = \"absorbing\""]
        .map(|line| Case::parse_toml(&piston("made_edges", line)).unwrap());
    assert!(!none.to_toml().contains("long_edge_split"));
    assert_eq!(none.to_toml(), default.to_toml());
    assert_eq!(none.tree.content_hash(), default.tree.content_hash());
    assert_ne!(none.tree.content_hash(), other.tree.content_hash());
}
