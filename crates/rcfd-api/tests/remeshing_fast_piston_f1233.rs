//! F-1233 (ADR 1243): with `[dynamic_mesh.remeshing] improvement_collapse = "made_edges"` the fast piston stroke of
//! ADR 1165 (P-R, `T = 4`) keeps the smallest mean ratio at or above 0.2 through the case tree. Checks A (A-Q, A-eq, A-A1,
//! A-B4, A-B2s, A-B3) and E12 of ADR 1243; U4 is a unit test of `rcfd-mesh`.
//!
//! P-F is ADR 1165's P-R with the key; L-F is its library loop L-R with `collapse_made_edges` set (the loop of
//! `remeshing_tree_f305.rs`, on the tree's schedule).

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::expr::{Compiled, Expr};
use rcfd_fv::compressible::{CompSettings, CompressibleSolver, Gas, Prim};
use rcfd_fv::FvGeometry;
use rcfd_mesh::remesh::{box_planes, mean_ratio, remap, RemeshSettings, TetRemesher};
use rcfd_mesh::surface::box_surface;
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_mesh::Mesh;
use std::sync::Arc;

/// ADR 1243 A-Q (F-1233's acceptance; ADR 0215 `Q_min`).
const Q_MIN: f64 = 0.2;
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

/// P-F of ADR 1243: P-R of ADR 1165 with the rule `rule` of the improvement collapse.
fn p_f(rule: &str) -> String {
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

/// `p_bar V^gamma`, the total mass and the volume of a tree state.
fn isentrope_and_mass(s: &Simulation) -> (f64, f64, f64) {
    let v = s.geom.mesh.cell_volumes();
    let vol: f64 = v.iter().sum();
    let pv: f64 = s.field("p").unwrap().iter().zip(v).map(|(p, v)| p * v).sum();
    let m: f64 = s.field("rho").unwrap().iter().zip(v).map(|(r, v)| r * v).sum();
    (pv / vol * vol.powf(GAMMA), m, vol)
}

/// L-F: the cell count after every step, the final primitives and time, the events that changed the mesh, and the
/// smallest mean ratio after the steps (before their events) and after the events.
fn lib_run(dx: &Compiled, end: f64) -> (Vec<usize>, Vec<Prim>, f64, usize, [f64; 2]) {
    let opt = TetOptions {
        size: Some(H0),
        quality_sweeps: 3,
        ..TetOptions::default()
    };
    let tm = tetrahedralize(&box_surface([0.0; 3], [1.0, 0.1, 0.1], [20, 2, 2]), &opt).unwrap();
    let settings = RemeshSettings {
        collapse_made_edges: true,
        ..RemeshSettings::for_size(H0)
    };
    let mut r = TetRemesher::from_tet_mesh(&tm, box_planes([0.0; 3], [1.0, 0.1, 0.1]), settings).unwrap();
    let rest = Prim {
        rho: 1.0,
        u: [0.0; 3],
        p: 1.0,
    };
    let mut s = CompressibleSolver::new(geom(&r), Gas { gamma: GAMMA }, CompSettings::default(), |_| rest).unwrap();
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
        cells.push(s.geom.n_cells());
    }
    (cells, s.primitives(), s.time, events, q)
}

/// A of ADR 1243: P-F through the tree against L-F, with the smallest mean ratio after every step and every event.
#[test]
fn a_fast_piston_keeps_the_mean_ratio_through_the_tree() {
    let case = Case::parse_toml(&p_f("made_edges")).unwrap_or_else(|d| panic!("{d:?}"));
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
    let (lib_cells, prim, lib_time, events, q) = lib_run(&dx, 4.0);
    assert_eq!(cells, lib_cells, "A-eq: cell count after every step");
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
        "A-Q smallest mean ratio: tree after every step {q_tree:.4}; L-F after the steps {:.4}, after the events {:.4} (limit >= {Q_MIN})",
        q[0], q[1]
    );
    println!(
        "A-eq: {} steps, rho {:.2e}, p {:.2e}, u {:.2e}, time {et:.2e} (limit {EQ:e}); A-A1 {a1:.3e}; A-B4 {events}; \
         A-B2s {b2s:.2e}; A-B3 {b3:.2e}",
        cells.len(),
        e[0],
        e[1],
        e[2]
    );
    assert!(q_tree >= Q_MIN && q[0] >= Q_MIN && q[1] >= Q_MIN, "A-Q {q_tree} {q:?}");
    assert!(e.iter().all(|x| *x <= EQ) && et <= EQ, "A-eq {e:?} {et}");
    assert!(a1.abs() <= ISENTROPE, "A-A1 {a1}");
    assert!(events >= MIN_EVENTS, "A-B4 {events}");
    assert!(b2s <= CONSERVE, "A-B2s {b2s}");
    assert!(b3 <= CONSERVE, "A-B3 {b3}");
}

/// E12 of ADR 1243: a value outside the enumeration is a located error.
#[test]
fn e12_an_unknown_rule_is_a_located_error() {
    let d = Case::parse_toml(&p_f("nearest")).expect_err("E12: accepted");
    let paths: Vec<&str> = d.iter().map(|x| x.path.as_str()).collect();
    println!("E12: {paths:?}");
    assert!(
        paths.contains(&"dynamic_mesh.remeshing.improvement_collapse"),
        "E12: {paths:?}"
    );
}
