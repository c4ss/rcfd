//! F-738, ADR 1386: the component-consistent split of the momentum matrix acts only in cells whose component diagonals differ
//! (G1 to G5), and the paths that refused it take it: the consistent correctors on a moving mesh (C1, C2), the adaptive
//! steady loop (A1, A2) and overset meshes (O1b). Limits as registered in ADR 1386 (O1b: its amendment 1) before any of this ran.

use rcfd_core::vec3::Vec3;
use rcfd_fv::adaptive::{run_adaptive_simple, AdaptiveRun, AdaptiveSettings};
use rcfd_fv::ale::move_mesh;
use rcfd_fv::bc::FixedValue;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::overset::{MassMode, OversetCoupling, OversetSolver};
use rcfd_fv::pimple::{ConsistentCorrectors, LagAction, LagCheck, PimpleSettings, PimpleSolver};
use rcfd_fv::simple::{Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, Symmetry, VectorField, ZeroGradient};
use rcfd_linalg::SolveControl;
use rcfd_mesh::adapt::{AmrMesh, RefineTransfer};
use rcfd_mesh::gen::{axis_coords, box_2d, box_mesh, rectilinear_2d, Grading};
use rcfd_mesh::motion::{moved_mesh, Pose};
use rcfd_mesh::overset::{compose, CellKind, Overset, OversetSpec};
use rcfd_mesh::{Mesh, PatchKind};
use std::sync::Arc;

const BOX: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];

fn geom_of(m: Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(m)).unwrap())
}

fn tight() -> SolveControl {
    SolveControl {
        tol_abs: 1e-16,
        tol_rel: 1e-13,
        max_iter: 5000,
    }
}

fn bits(s: &PimpleSolver) -> Vec<u64> {
    let u = s.u.values.iter().flatten();
    u.chain(&s.p.values).chain(&s.phi).map(|x| x.to_bits()).collect()
}

fn largest(v: &[Vec3], k: usize) -> f64 {
    v.iter().map(|x| x[k].abs()).fold(0.0, f64::max)
}

/// The box of G1: 5 x 4 x 4 cells, walls, the lid `ymax` moving along x.
fn lid_box(s: PimpleSettings) -> PimpleSolver {
    let g = geom_of(box_mesh([5, 4, 4], [1.0, 1.1, 0.9], [Grading::Uniform; 3]).unwrap());
    let mut u = VectorField::uniform("U", &g, [0.0; 3]);
    for n in BOX {
        let v = if n == "ymax" { [1.0, 0.0, 0.3] } else { [0.0; 3] };
        u.set_bc(&g, n, Box::new(FixedValue::vector(v))).unwrap();
    }
    let p = ScalarField::uniform("p", &g, 0.0);
    PimpleSolver::new(g, u, p, s)
}

/// G1: without a component-specific condition `corrected` gives the bits of `averaged`.
#[test]
fn g1_walls_only_box_keeps_every_bit() {
    let mut bdf2 = PimpleSettings::piso(0.01);
    bdf2.time_scheme = TimeScheme::Bdf2;
    let mut relaxed = PimpleSettings::pimple(0.01, 3);
    relaxed.alpha_u = 0.7;
    relaxed.alpha_p = 0.4;
    for (name, set) in [
        ("piso euler", PimpleSettings::piso(0.01)),
        ("piso bdf2", bdf2),
        ("pimple relaxed", relaxed),
    ] {
        let run = |on: bool| {
            let mut s = set.clone();
            s.component_diagonal = on;
            let mut sol = lid_box(s);
            for _ in 0..20 {
                sol.step(0.01);
            }
            assert!(
                sol.diverged.is_none() && largest(&sol.u.values, 0) > 0.01,
                "G1 {name}: no flow"
            );
            bits(&sol)
        };
        let same = run(true) == run(false);
        println!("G1 {name}: every bit equal {same}");
        assert!(same, "G1 {name}");
    }
}

/// G2: the same on a mesh that is stretched in x.
#[test]
fn g2_walls_only_box_on_a_moving_mesh_keeps_every_bit() {
    let dt = 0.01;
    let run = |on: bool| {
        let mut s = PimpleSettings::piso(0.01);
        s.component_diagonal = on;
        let mut sol = lid_box(s);
        // the wall xmax moves with the mesh
        sol.u
            .set_bc(&sol.geom, "xmax", Box::new(FixedValue::vector([0.2, 0.0, 0.0])))
            .unwrap();
        for k in 0..20 {
            let (l0, l1) = (1.0 + 0.2 * dt * f64::from(k), 1.0 + 0.2 * dt * f64::from(k + 1));
            let pts = sol.geom.mesh.points().iter().map(|x| [x[0] * l1 / l0, x[1], x[2]]);
            let m = move_mesh(&sol.geom, pts.collect(), dt).unwrap();
            sol.step_ale(dt, m.geom, m.mesh_flux).unwrap();
        }
        assert!(sol.diverged.is_none(), "G2: stopped");
        bits(&sol)
    };
    let same = run(true) == run(false);
    println!("G2: every bit equal {same}");
    assert!(same, "G2");
}

/// G3, G3n: the plug beside a symmetry plane (ADR 0074 A9) stays exact with the split, and not without it.
#[test]
fn g3_a_plug_beside_a_symmetry_plane() {
    let run = |on: bool| {
        let g = geom_of(box_2d(4, 20, 1.0, 1.0, true, false).unwrap());
        let mut u = VectorField::uniform("U", &g, [1.0, 0.0, 0.0]);
        u.set_bc(&g, "ymin", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
            .unwrap();
        u.set_bc(&g, "ymax", Box::new(Symmetry)).unwrap();
        let p = ScalarField::uniform("p", &g, 0.0);
        let mut s = PimpleSettings::piso(0.01);
        s.component_diagonal = on;
        let mut sol = PimpleSolver::new(g, u, p, s);
        for _ in 0..40 {
            sol.step(0.05);
        }
        sol.u.values.iter().map(|v| (v[0] - 1.0).abs()).fold(0.0, f64::max)
    };
    let (c, a) = (run(true), run(false));
    println!("G3: corrected {c:e} (<= 1e-10); G3n: averaged {a:e} (>= 0.1)");
    assert!(c <= 1e-10, "G3: {c:e}");
    assert!(a >= 0.1, "G3n: {a:e}");
}

/// G4: one layer of cells between symmetry planes; the correctors multiply an error of the normal component by up to -2 each, so
/// a disturbance of it must still die.
#[test]
fn g4_a_thin_layer_between_symmetry_planes_is_stable() {
    const LZ: f64 = 0.1;
    const DT: f64 = 0.01;
    for number in [1.0, 10.0, 30.0, 1e4] {
        for n_corr in [2, 10] {
            let g = geom_of(box_mesh([6, 6, 1], [1.0, 1.0, LZ], [Grading::Uniform; 3]).unwrap());
            let flow = [1.0, 0.5, 0.0];
            let mut u = VectorField::uniform("U", &g, flow);
            for n in BOX {
                if n.starts_with('z') {
                    u.set_bc(&g, n, Box::new(Symmetry)).unwrap();
                } else {
                    u.set_bc(&g, n, Box::new(FixedValue::vector(flow))).unwrap();
                }
            }
            for (v, x) in u.values.iter_mut().zip(g.mesh.cell_centres()) {
                let odd = ((x[0] * 6.0) as usize + (x[1] * 6.0) as usize) % 2 == 1;
                v[2] = if odd { 1e-3 } else { -1e-3 };
            }
            let p = ScalarField::uniform("p", &g, 0.0);
            let mut s = PimpleSettings::piso(number * LZ * LZ / (4.0 * DT));
            s.component_diagonal = true;
            s.n_correctors = n_corr;
            let mut sol = PimpleSolver::new(g, u, p, s);
            for _ in 0..50 {
                sol.step(DT);
            }
            let left = largest(&sol.u.values, 2) / 1e-3;
            let du = sol.u.values.iter().map(|v| (v[0] - 1.0).abs()).fold(0.0, f64::max);
            println!(
                "G4 4 nu dt/lz^2 = {number}, {n_corr} correctors: u_z left {left:e} (<= 1), in-plane error {du:e}"
            );
            assert!(sol.diverged.is_none() && left <= 1.0, "G4 {number} {n_corr}: {left:e}");
        }
    }
}

/// G5: the pressure-lag estimate of the walls-only box has the same bits.
#[test]
fn g5_the_lag_estimate_keeps_its_bits() {
    let run = |on: bool| {
        let mut s = PimpleSettings::piso(0.01);
        s.component_diagonal = on;
        s.n_correctors = 1;
        s.pressure_lag_check = Some(LagCheck::new(1, LagAction::Warn));
        let mut sol = lid_box(s);
        for _ in 0..3 {
            sol.step(0.01);
        }
        sol.lag_estimates.iter().map(|w| w.rho.to_bits()).collect::<Vec<_>>()
    };
    let (a, b) = (run(true), run(false));
    println!("G5: {} estimates, equal {}", a.len(), a == b);
    assert!(!a.is_empty() && a == b, "G5");
}

/// Speed of the frame of C1.
const W: f64 = 0.4;

/// A closed box with a symmetry plane on top, its bottom moving at 1 against the box, the whole translated at `W`.
fn moving_box() -> PimpleSolver {
    let g = geom_of(box_2d(10, 10, 1.0, 1.0, false, false).unwrap());
    let mut u = VectorField::uniform("U", &g, [W, 0.0, 0.0]);
    for (n, v) in [("xmin", W), ("xmax", W), ("ymin", W + 1.0)] {
        u.set_bc(&g, n, Box::new(FixedValue::vector([v, 0.0, 0.0]))).unwrap();
    }
    u.set_bc(&g, "ymax", Box::new(Symmetry)).unwrap();
    let p = ScalarField::uniform("p", &g, 0.0);
    let mut s = PimpleSettings::piso(0.1);
    s.component_diagonal = true;
    s.momentum_solver = tight();
    s.pressure_solver = tight();
    PimpleSolver::new(g, u, p, s)
}

fn advance(sol: &mut PimpleSolver, steps: usize) {
    const DT: f64 = 0.05;
    for _ in 0..steps {
        let pts = sol.geom.mesh.points().iter().map(|x| [x[0] + W * DT, x[1], x[2]]);
        let m = move_mesh(&sol.geom, pts.collect(), DT).unwrap();
        sol.step_ale(DT, m.geom, m.mesh_flux).unwrap();
    }
}

/// C1, C2: from the default correctors' steady state on a moving mesh the consistent correctors with the split stay on it; without
/// the opt-in the pair is refused as before.
#[test]
fn c1_c2_consistent_correctors_with_the_split_on_a_moving_mesh() {
    let mut a = moving_box();
    advance(&mut a, 800);
    let start = a.snapshot();
    let branch = |consistent: bool, opt_in: bool| {
        let mut s = moving_box();
        s.geom = a.geom.clone();
        s.restore(&start).unwrap();
        if consistent {
            s.settings.set_consistent(ConsistentCorrectors {
                enabled: true,
                component_diagonal: true,
                ..ConsistentCorrectors::default()
            });
            s.settings.consistent_moving_component_diagonal = opt_in;
        }
        advance(&mut s, 40);
        s
    };
    let (plain, cons) = (branch(false, false), branch(true, true));
    let dist = |x: &PimpleSolver, y: &[Vec3]| {
        let d = |(p, q): (&Vec3, &Vec3)| (0..3).map(|k| (p[k] - q[k]).abs()).fold(0.0, f64::max);
        x.u.values.iter().zip(y).map(d).fold(0.0, f64::max)
    };
    let (e, drift) = (dist(&cons, &plain.u.values), dist(&plain, &start.u));
    let swirl = largest(&plain.u.values, 1);
    println!(
        "C1: consistent against default {e:e} (<= 1e-10), the default's own drift {drift:e}, largest u_y {swirl:e}"
    );
    assert!(cons.diverged.is_none() && swirl > 1e-2, "C1: set-up");
    assert!(e <= 1e-10, "C1: {e:e}");
    let refused = branch(true, false).diverged;
    println!("C2: without the opt-in {:?}", refused.as_ref().map(|d| d.stage));
    assert!(
        refused.is_some_and(|d| d.stage == "component diagonal on a moving mesh"),
        "C2: not refused"
    );
}

/// A lattice with the patches `names` (xmin, xmax, ymin, ymax) and one empty cell in z.
fn lattice(n: [usize; 2], names: [&str; 4]) -> AmrMesh {
    let side = |s: &str| (s.to_string(), PatchKind::Wall);
    let z = || ("frontAndBack".to_string(), PatchKind::Empty);
    AmrMesh::new(
        [
            axis_coords(n[0], 1.0, Grading::Uniform).unwrap(),
            axis_coords(n[1], 1.0, Grading::Uniform).unwrap(),
            vec![0.0, 0.1],
        ],
        [true, true, false],
        2,
        [side(names[0]), side(names[1]), side(names[2]), side(names[3]), z(), z()],
    )
    .unwrap()
}

fn adapted(n: [usize; 2], names: [&str; 4], ymax: Option<Vec3>, on: bool, tol: f64, max_iter: usize) -> AdaptiveRun {
    let set = AdaptiveSettings {
        cycles: 2,
        refine_fraction: 0.3,
        balance: true,
        transfer: RefineTransfer::Linear,
        scale_by_length: true,
        max_iter,
        tol,
    };
    let setup = |g: &Arc<FvGeometry>| {
        let mut u = VectorField::uniform("U", g, [0.0; 3]);
        let mut p = ScalarField::uniform("p", g, 0.0);
        match ymax {
            Some(v) => {
                u.set_bc(g, "lid", Box::new(FixedValue::vector(v)))?;
                u.set_bc(g, "walls", Box::new(FixedValue::vector([0.0; 3])))?;
            }
            None => {
                u.set_bc(g, "inlet", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))?;
                u.set_bc(g, "outlet", Box::new(ZeroGradient))?;
                u.set_bc(g, "wall", Box::new(FixedValue::vector([0.0; 3])))?;
                u.set_bc(g, "top", Box::new(Symmetry))?;
                p.set_bc(g, "outlet", Box::new(FixedValue::scalar(0.0)))?;
            }
        }
        let mut s = SimpleSettings::new(0.05, Coupling::Simplec);
        s.component_diagonal = on;
        Ok((u, p, s))
    };
    run_adaptive_simple(lattice(n, names), setup, &set).unwrap()
}

/// A1: the adaptive loop takes the split from the settings: its last solve is the solution of a solver with the split switched on
/// by hand on the same mesh. Its control: the run without the split is another solution.
#[test]
fn a1_the_adaptive_loop_carries_the_split() {
    let names = ["inlet", "outlet", "wall", "top"];
    let r = adapted([8, 8], names, None, true, 1e-13, 20000);
    let mut own = SimpleSolver::new(r.solver.geom.clone(), r.solver.u.clone(), r.solver.p.clone(), {
        let mut s = r.solver.settings.clone();
        s.component_diagonal = false;
        s
    });
    own.u.values.fill([0.0; 3]);
    own.p.values.fill(0.0);
    let with = |own: &mut SimpleSolver, on: bool| {
        own.component_diag_correction = on;
        own.run(40000, 1e-13);
        let d = own.u.values.iter().zip(&r.solver.u.values);
        d.map(|(a, b)| (a[0] - b[0]).abs()).fold(0.0, f64::max) / largest(&r.solver.u.values, 0)
    };
    let e = with(&mut own, true);
    let other = with(&mut own, false);
    println!(
        "A1: {} cells, against the solver's own flag {e:e} (<= 1e-8); without the split {other:e} (> 1e-3)",
        r.solver.geom.n_cells()
    );
    assert!(r.cycles.len() == 3 && other > 1e-3, "A1: set-up");
    assert!(e <= 1e-8, "A1: {e:e}");
}

/// A2: the adapted cavity with walls only keeps its bits.
#[test]
fn a2_the_adapted_cavity_keeps_its_bits() {
    let names = ["walls", "walls", "walls", "lid"];
    let run = |on: bool| {
        let r = adapted([8, 8], names, Some([1.0, 0.0, 0.0]), on, 1e-7, 300);
        let u = r.solver.u.values.iter().flatten();
        let all = u.chain(&r.solver.p.values).chain(&r.solver.phi);
        all.map(|x| x.to_bits()).collect::<Vec<_>>()
    };
    let same = run(true) == run(false);
    println!("A2: every bit equal {same}");
    assert!(same, "A2");
}

/// O1b: the uniform flow of ADR 0219 U (a moving, turning component without a wall) between symmetry planes.
#[test]
fn o1b_uniform_flow_through_an_overset_component_between_symmetry_planes() {
    const DT: f64 = 0.01;
    let line =
        |half: f64, n: usize| -> Vec<f64> { (0..=n).map(|i| half * (2.0 * i as f64 / n as f64 - 1.0)).collect() };
    let pose = |t: f64| Pose {
        origin: [0.0; 3],
        axis: [0.0, 0.0, 1.0],
        angle: t,
        translation: [t, 0.0, 0.0],
    };
    let run = |on: bool| {
        let (b, c) = (line(2.5, 50), line(0.6, 16));
        let bg = rectilinear_2d(&b, &b, 0.1).unwrap();
        let comp = rectilinear_2d(&c, &c, 0.1).unwrap();
        let spec = OversetSpec {
            outer_patches: ["c_xmin", "c_xmax", "c_ymin", "c_ymax"].map(String::from).to_vec(),
            hole: Arc::new(|x: Vec3| x[0].abs().max(x[1].abs()) < 0.25),
        };
        let overset = Overset::new(compose(&bg, &comp, "c_").unwrap(), spec).unwrap();
        let g = geom_of(moved_mesh(&overset.composite.mesh, overset.composite.points_at(&pose(0.0))).unwrap());
        let flow = [1.0, 0.0, 0.0];
        let mut u = VectorField::uniform("U", &g, flow);
        u.set_bc(&g, "xmin", Box::new(FixedValue::vector(flow))).unwrap();
        for n in ["ymin", "ymax"] {
            u.set_bc(&g, n, Box::new(Symmetry)).unwrap();
        }
        let mut p = ScalarField::uniform("p", &g, 0.0);
        p.set_bc(&g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
        let mut s = PimpleSettings::piso(0.01);
        s.component_diagonal = on;
        s.momentum_solver = tight();
        s.pressure_solver = tight();
        let start = OversetCoupling {
            overset,
            pose: pose(0.0),
        };
        let mut sol = OversetSolver::new(g, u, p, s, MassMode::Conservative, Some(start)).unwrap();
        for k in 1..=20 {
            sol.step(DT, pose(f64::from(k) * DT), &[]).unwrap();
        }
        let cells = sol.u.values.iter().zip(&sol.conn.kind);
        cells
            .filter(|(_, k)| **k != CellKind::Hole)
            .map(|(v, _)| (v[0] - 1.0).abs().max(v[1].abs()))
            .fold(0.0, f64::max)
    };
    let (c, a) = (run(true), run(false));
    println!("O1b: corrected {c:e} (<= 1e-10), averaged {a:e} (> 1e-4)");
    assert!(c <= 1e-10, "O1b: {c:e}");
    assert!(a > 1e-4, "O1b: the averaged diagonal shows no defect");
}
