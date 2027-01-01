//! F-1504 and F-1585 (ADR 1774): k-omega SST in the variable-density solver on a moving mesh, as a library. Rows Q1, Q2 (gas
//! squeezed and let out again, against its equations), G1 and G2 (a box that moves through gas against gas that moves through a
//! box), L1 and L2 (the printed wall heat against what the gas lost, on slanted cells that move), W1 and T2 (wall distance, and the totals of a change of mesh), N3 (the balance of k on a mesh that moves inside gas at rest) and Z1 (a mesh that does
//! not move). Limits as
//! registered; every test prints its numbers before its assertion. The planted faults F1 to F3 are the mutation patches beside
//! this file.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::{move_mesh, set_follow_conditions};
use rcfd_fv::bc::{FixedValue, Symmetry};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::mesh_change::MeshChange;
use rcfd_fv::simple::Coupling;
use rcfd_fv::varden::{
    DensityMode, DensityScheme, EddyClosure, IdealGas, Property, TransientSettings, VarDensitySolver, VdSettings,
};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{box_2d, box_2d_graded, box_mesh, Grading};
use rcfd_mesh::surface::box_surface;
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_mesh::Mesh;
use rcfd_turb::sst::variable_density::VarDensitySst;
use rcfd_turb::wall::wall_distance;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

const GAS: IdealGas = IdealGas { r: 287.0, cp: 1004.5 };
const P0: f64 = 1e5;
const T0: f64 = 300.0;
const MU: f64 = 1.8e-5;
const PR: f64 = 0.71;
const BETA_STAR: f64 = 0.09;
const BETA_2: f64 = 0.0828;
const GAMMA_2: f64 = 0.44;

type Model = Arc<Mutex<VarDensitySst>>;

fn control(tol_abs: f64, tol_rel: f64, max_iter: usize) -> SolveControl {
    SolveControl {
        tol_abs,
        tol_rel,
        max_iter,
    }
}

fn settings(mode: DensityMode, tol: f64) -> VdSettings {
    let mut s = VdSettings::new(
        GAS,
        Property::Constant(MU),
        Property::Constant(MU * GAS.cp / PR),
        Coupling::Simplec,
    );
    s.mode = mode;
    s.reference_pressure = P0;
    s.alpha_h = 1.0;
    s.component_diag_correction = true;
    s.transient = Some(TransientSettings {
        scheme: TimeScheme::ImplicitEuler,
        max_inner: 400,
        tol,
    });
    s.momentum_solver = control(1e-13, 1e-8, 2000);
    s.pressure_solver = control(1e-14, 1e-8, 20_000);
    s.energy_solver = control(1e-14, 1e-10, 2000);
    s
}

/// [`settings`] with upwind everywhere: `linear_upwind` without a limiter keeps steps from settling (ADR 1774 amendment 5).
fn upwind(mode: DensityMode, tol: f64) -> VdSettings {
    let mut s = settings(mode, tol);
    (s.convection, s.energy_convection) = (ConvScheme::Upwind, ConvScheme::Upwind);
    s.density_scheme = DensityScheme::Upwind;
    s
}

fn geometry(mesh: Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap())
}

/// The solver with the model as its closure; `walls` are those of the law of the wall.
fn with_model(
    (u, t): (VectorField, ScalarField),
    g: &Arc<FvGeometry>,
    s: VdSettings,
    walls: &[&str],
    (k0, omega0): (f64, f64),
) -> (VarDensitySolver, Model) {
    let p = ScalarField::uniform("p", g, if s.mode == DensityMode::LowMach { 0.0 } else { P0 });
    let mut model = if walls.is_empty() {
        VarDensitySst::new(g.clone(), vec![f64::INFINITY; g.n_cells()], k0, omega0).unwrap()
    } else {
        VarDensitySst::with_walls(g.clone(), walls, k0, omega0).unwrap()
    };
    model.k.solver = control(1e-14, 1e-10, 500);
    model.omega.solver = control(1e-14, 1e-10, 500);
    let model = Arc::new(Mutex::new(model));
    let mut flow = VarDensitySolver::new(g.clone(), u, p, t, s).unwrap();
    flow.closure = Some(model.clone());
    (flow, model)
}

/// Moves the mesh to `points`, with the patches `follow` taking its velocity, and takes the step.
fn step_to(flow: &mut VarDensitySolver, points: Vec<Vec3>, dt: f64, follow: &[String]) {
    let old = flow.geom.mesh.clone();
    let step = move_mesh(&flow.geom, points, dt).unwrap();
    let walls = set_follow_conditions(&mut flow.u, &step, &old, follow, dt).unwrap();
    let tol = flow.settings.transient.unwrap().tol;
    let info = flow.advance_moving(dt, step, walls).unwrap();
    assert!(
        info.change <= tol,
        "the step did not settle: {:.1e} after {} passes",
        info.change,
        info.inner
    );
}

fn names(patches: &[&str]) -> Vec<String> {
    patches.iter().map(|s| s.to_string()).collect()
}

fn largest(v: impl IntoIterator<Item = f64>) -> f64 {
    v.into_iter()
        .fold(0.0, |a, x| if x.is_nan() { f64::NAN } else { a.max(x.abs()) })
}

// ---- Q1, Q2 -------------------------------------------------------------------------------------------------------------

/// Density ratio at the end of the squeeze.
const RATIO: f64 = 5.0;
/// Steps of one stroke.
const STEPS: usize = 16_000;

/// `(k/k0, omega/omega0)` of every cell farthest from `want`, after the squeeze and after the way back. The walls move at the
/// constant speed 1 from the length 1 to `RATIO^(-1/dim)`; `dim` = 1 is a piston, 3 a squeeze from all sides. The walls that
/// move have the velocity of the gas beside them, so nothing sticks to them, and the model has no walls.
fn stroke(dim: usize, omega0: f64, shear: bool, want: [[f64; 2]; 2]) -> f64 {
    let mesh = if dim == 1 {
        box_2d(4, 1, 1.0, 0.25, false, false).unwrap()
    } else {
        box_mesh([2; 3], [1.0; 3], [Grading::Uniform; 3]).unwrap()
    };
    let g = geometry(mesh);
    let start = g.mesh.points().to_vec();
    let follow = names(&["xmax", "ymax", "zmax"][..dim]);
    let mut u = VectorField::from_fn("U", &g, |x| [0, 1, 2].map(|i| if i < dim { -x[i] } else { 0.0 }));
    for p in g.mesh.patches().iter().filter(|p| !follow.contains(&p.name)) {
        if p.faces().all(|f| !g.empty[f]) {
            u.set_bc(&g, &p.name, Box::new(Symmetry)).unwrap();
        }
    }
    let t = ScalarField::uniform("T", &g, T0);
    // the walls run at full speed from the start
    for name in &follow {
        let at = |f: usize| [0, 1, 2].map(|i| if i < dim { -g.mesh.face_centres()[f][i] } else { 0.0 });
        let v = g.mesh.patch(name).unwrap().faces().map(at).collect();
        let bc = FixedValue(rcfd_fv::bc::Profile::PerFace(v));
        u.set_bc(&g, name, Box::new(bc)).unwrap();
    }
    let (mut flow, model) = with_model((u, t), &g, settings(DensityMode::LowMach, 1e-11), &[], (1.0, omega0));
    model.lock().unwrap().shear_production = shear;
    let shortest = RATIO.powf(-1.0 / dim as f64);
    let dt = (1.0 - shortest) / STEPS as f64;
    let mut worst: f64 = 0.0;
    for (leg, want) in want.iter().enumerate() {
        for n in 1..=STEPS {
            let done = (1.0 - shortest) * n as f64 / STEPS as f64;
            let l = if leg == 0 { 1.0 - done } else { shortest + done };
            let points = start
                .iter()
                .map(|q| [0, 1, 2].map(|i| if i < dim { l * q[i] } else { q[i] }))
                .collect();
            step_to(&mut flow, points, dt, &follow);
        }
        let m = model.lock().unwrap();
        let off = [&m.k.field.values, &m.omega.field.values].map(|v| v.clone());
        let scale = [1.0, omega0];
        for i in 0..2 {
            let e = largest(off[i].iter().map(|v| v / scale[i] / want[i] - 1.0));
            println!(
                "  dim {dim} omega0 {omega0} end {leg}, {}: {:.6} against {:.6}, off by {e:.2e}",
                ["k", "omega"][i],
                off[i][0] / scale[i],
                want[i]
            );
            worst = if e.is_nan() { e } else { worst.max(e) };
        }
    }
    worst
}

/// Q1: from all sides, against the closed form of ADR 1646 with `integral r^(2/3) dt` = `r^(1/3) - 1` for each way.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: 96000 steps of the solver, run in release")]
fn q1_gas_squeezed_from_all_sides_and_let_out_follows_the_closed_form() {
    let mut worst: f64 = 0.0;
    for omega0 in [1.0, 10.0, 100.0] {
        let form = |r: f64, ways: f64| {
            let a = 1.0 + BETA_2 * omega0 * ways * (RATIO.powf(1.0 / 3.0) - 1.0);
            let r = r.powf(2.0 / 3.0);
            [r * a.powf(-BETA_STAR / BETA_2), r / a]
        };
        let e = stroke(3, omega0, false, [form(RATIO, 1.0), form(1.0, 2.0)]);
        worst = if e.is_nan() { e } else { worst.max(e) };
    }
    println!("Q1 worst {worst:.2e}, limit 1e-3");
    assert!(worst <= 1e-3, "{worst}");
}

/// The equations of row B5 of ADR 1646 for a piston that goes in and comes back, by the classical Runge-Kutta method:
/// `(k/k0, omega/omega0)` at both ends.
fn piston_equations(omega0: f64, steps: usize) -> [[f64; 2]; 2] {
    let shortest = 1.0 / RATIO;
    let h = (1.0 - shortest) / steps as f64;
    let mut y = [1.0, omega0];
    [(-1.0, 1.0), (1.0, shortest)].map(|(way, from)| {
        let rate = |t: f64, [k, w]: [f64; 2]| {
            let d = way / (from + way * t);
            let q = (4.0 / 3.0 * d * d).min(10.0 * BETA_STAR * w * w);
            [
                k * (-2.0 / 3.0 * d - BETA_STAR * w + q / w),
                -2.0 / 3.0 * d * w - BETA_2 * w * w + GAMMA_2 * q,
            ]
        };
        for i in 0..steps {
            let t = i as f64 * h;
            let at = |s: f64, r: [f64; 2]| [y[0] + s * r[0], y[1] + s * r[1]];
            let a = rate(t, y);
            let b = rate(t + 0.5 * h, at(0.5 * h, a));
            let c = rate(t + 0.5 * h, at(0.5 * h, b));
            let d = rate(t + h, at(h, c));
            y = [0, 1].map(|j| y[j] + h / 6.0 * (a[j] + 2.0 * b[j] + 2.0 * c[j] + d[j]));
        }
        [y[0], y[1] / omega0]
    })
}

/// Q2: from one side with the shear part.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: 96000 steps of the solver, run in release")]
fn q2_gas_squeezed_by_a_piston_with_the_shear_part_follows_its_equations() {
    let mut worst: f64 = 0.0;
    for omega0 in [1.0, 10.0, 100.0] {
        let want = piston_equations(omega0, 80_000);
        let half = piston_equations(omega0, 40_000);
        let own = largest((0..4).map(|i| half[i / 2][i % 2] / want[i / 2][i % 2] - 1.0));
        assert!(own <= 1e-9, "the reference is not settled: {own}");
        let e = stroke(1, omega0, true, want);
        worst = if e.is_nan() { e } else { worst.max(e) };
    }
    println!("Q2 worst {worst:.2e}, limit 1e-3");
    assert!(worst <= 1e-3, "{worst}");
}

// ---- G1, G2 -------------------------------------------------------------------------------------------------------------

const SIDES: [&str; 4] = ["xmin", "xmax", "ymin", "ymax"];

/// Friction (N/m^2, two parts along x and y) and heat (W/m^2) of every wall face after 50 steps in a closed box with hot
/// walls, and the smallest and largest y+ and the share of faces with y+ above 30. `moving`: box and mesh run at `SPEED` through gas at rest; else the box rests and
/// the gas starts at the opposite speed.
fn gas_past_box(moving: bool, mode: DensityMode, first: f64, viscous_heating: bool) -> ([Vec<f64>; 2], [f64; 3]) {
    const SPEED: f64 = 20.0;
    const N: usize = 32;
    // size of the box so that its first cell centre is at `first`
    let grading = if first < 1e-4 { 200.0 } else { 1.0 };
    let shape = box_2d_graded(N, N, 1.0, 1.0, [Grading::Symmetric(grading); 2], false, false).unwrap();
    let unit = geometry(shape);
    let own = unit.mesh.patch("xmin").unwrap().faces().next().unwrap();
    let size = first / unit.dn[own - unit.n_internal];
    let g = geometry(
        unit.mesh
            .with_points(unit.mesh.points().iter().map(|q| vec3::scale(*q, size)).collect())
            .unwrap(),
    );
    let wall: Vec3 = [if moving { SPEED } else { 0.0 }, 0.0, 0.0];
    let mut u = VectorField::uniform("U", &g, [if moving { 0.0 } else { -SPEED }, 0.0, 0.0]);
    let mut t = ScalarField::uniform("T", &g, T0);
    for p in SIDES {
        u.set_bc(&g, p, Box::new(FixedValue::vector(wall))).unwrap();
        t.set_bc(&g, p, Box::new(FixedValue::scalar(1.2 * T0))).unwrap();
    }
    if first > 1e-2 {
        // seen from the box a vortex that no wall stops: without one the gas slows down and y+ falls below 30
        const PI: f64 = std::f64::consts::PI;
        for (u, x) in u.values.iter_mut().zip(g.mesh.cell_centres()) {
            let (a, b) = (PI * x[0] / size, PI * x[1] / size);
            *u = [SPEED * a.sin() * b.cos() + wall[0], -SPEED * a.cos() * b.sin(), 0.0];
        }
    }
    let mut s = settings(mode, 1e-11);
    s.viscous_heating = viscous_heating;
    let (mut flow, model) = with_model((u, t), &g, s, &SIDES, (4.0, 4.0 * 1.2 / (10.0 * MU)));
    let (start, follow) = (g.mesh.points().to_vec(), names(&SIDES));
    let dt = 0.01 * size / SPEED;
    for n in 1..=50 {
        if moving {
            let way = vec3::scale(wall, n as f64 * dt);
            step_to(
                &mut flow,
                start.iter().map(|q| vec3::add(*q, way)).collect(),
                dt,
                &follow,
            );
        } else {
            let info = flow.advance(dt).unwrap();
            assert!(info.change <= 1e-11, "step {n} did not settle: {:.1e}", info.change);
        }
    }
    let m = model.lock().unwrap();
    let g = &flow.geom;
    let nb = g.mesh.n_faces();
    let (mu_t, heat) = (m.mu_t_faces(), m.scalar_diffusivity(&vec![MU; nb], PR, m.prandtl_t));
    let (ub, tb) = (flow.u.boundary_values(g), flow.t.boundary_values(g));
    let (mut friction, mut flux) = (Vec::new(), Vec::new());
    for f in SIDES.iter().flat_map(|p| g.mesh.patch(p).unwrap().faces()) {
        let (i, c, n) = (f - g.n_internal, g.mesh.owner()[f], g.normal(f));
        let v = vec3::sub(flow.u.values[c], ub[i]);
        let along = vec3::sub(v, vec3::scale(n, vec3::dot(v, n)));
        friction.extend([0, 1].map(|k| (MU + mu_t[f]) * along[k] / g.dn[i]));
        flux.push(GAS.cp * heat[f] * (tb[i] - flow.t.values[c]) / g.dn[i]);
    }
    let y: Vec<f64> = m.y_plus().iter().map(|y| y.1).collect();
    let above = y.iter().filter(|y| **y > 30.0).count() as f64 / y.len() as f64;
    let ends = [y.iter().cloned().fold(f64::MAX, f64::min), largest(y), above];
    ([friction, flux], ends)
}

fn boxes_apart(mode: DensityMode, heating: bool) -> f64 {
    let mut worst: f64 = 0.0;
    for first in [1e-5, 5e-2] {
        let (a, y) = gas_past_box(true, mode, first, heating);
        let (b, _) = gas_past_box(false, mode, first, heating);
        let off = [0, 1].map(|i| largest(a[i].iter().zip(&b[i]).map(|(a, b)| a - b)) / largest(b[i].iter().cloned()));
        println!(
            "  {mode:?}, friction heat {heating}, first cell {first:.0e} m, y+ {:.2} to {:.2}, {:.0} % above 30: friction off by {:.2e}, heat by {:.2e}",
            y[0], y[1], 100.0 * y[2], off[0], off[1]
        );
        worst = off.iter().fold(worst, |a, &b| if b.is_nan() { b } else { a.max(b) });
    }
    worst
}

/// G1, and G2, which is reported (amendment 1).
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: 600 steps of the solver, run in release")]
fn g1_a_box_that_moves_through_gas_equals_gas_that_moves_through_a_box() {
    let worst = boxes_apart(DensityMode::LowMach, false);
    println!("G1 worst {worst:.2e}, limit 1e-6");
    for heating in [false, true] {
        let e = boxes_apart(DensityMode::Compressible, heating);
        println!("G2 friction heat {heating}: {e:.2e} (reported)");
    }
    assert!(worst <= 1e-6, "{worst}");
}

// ---- W1, T2 -------------------------------------------------------------------------------------------------------------

/// A closed box of tetrahedra of about the size `h`, `length` long; the patch `out` is its end in x.
fn tetrahedra(length: f64, h: f64) -> Mesh {
    let mut surface = box_surface([0.0; 3], [length, 1.0, 1.0], [3, 3, 3]);
    for (tri, tag) in surface.tris.iter().zip(surface.tags.iter_mut()) {
        *tag = u32::from(tri.iter().all(|&q| (surface.points[q][0] - length).abs() < 1e-9));
    }
    let options = TetOptions {
        size: Some(h),
        ..TetOptions::default()
    };
    let names = BTreeMap::from([(0, "sides".to_string()), (1, "out".to_string())]);
    tetrahedralize(&surface, &options).unwrap().to_mesh(&names).unwrap()
}

/// W1 and T2: gas pushed together by the end of a box of tetrahedra, with a change of mesh after every fourth step.
#[test]
fn w1_the_wall_distance_is_that_of_the_present_mesh() {
    const WALLS: [&str; 2] = ["sides", "out"];
    let g = geometry(tetrahedra(1.0, 0.3));
    let mut u = VectorField::uniform("U", &g, [0.0; 3]);
    let mut t = ScalarField::uniform("T", &g, 2.0 * T0);
    for p in WALLS {
        u.set_bc(&g, p, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        t.set_bc(&g, p, Box::new(FixedValue::scalar(T0))).unwrap();
    }
    let s = upwind(DensityMode::Compressible, 1e-8);
    let (mut flow, model) = with_model((u, t), &g, s, &WALLS, (1.0, 100.0));
    let (follow, dt) = (names(&["out"]), 2e-3);
    let mut differ = 0;
    let mut moved = 0;
    let mut check = |flow: &VarDensitySolver, before: &[f64]| {
        let m = model.lock().unwrap();
        let want = wall_distance(&flow.geom.mesh, &WALLS).unwrap();
        let bits = |a: &[f64], b: &[f64]| {
            a.len().abs_diff(b.len()) + a.iter().zip(b).filter(|(a, b)| a.to_bits() != b.to_bits()).count()
        };
        differ += bits(m.wall_distance(), &want);
        moved += bits(before, &want);
        want
    };
    let mut distance = wall_distance(&g.mesh, &WALLS).unwrap();
    let mut kept: f64 = 0.0;
    let mut length = 1.0;
    for n in 1..=12 {
        let next = 1.0 - 0.03 * n as f64;
        let points = flow.geom.mesh.points();
        let points = points.iter().map(|q| [q[0] * next / length, q[1], q[2]]).collect();
        length = next;
        step_to(&mut flow, points, dt, &follow);
        distance = check(&flow, &distance);
        if n % 4 == 0 {
            let total = |flow: &VarDensitySolver| {
                let m = model.lock().unwrap();
                let vol = flow.geom.mesh.cell_volumes();
                [&m.k, &m.omega].map(|q| {
                    (0..vol.len())
                        .map(|c| vol[c] * flow.rho[c] * q.field.values[c])
                        .sum::<f64>()
                })
            };
            let old = total(&flow);
            let mesh = geometry(tetrahedra(length, 0.3 - 0.01 * n as f64));
            let change = MeshChange::new(flow.geom.clone(), mesh).unwrap();
            flow.change_mesh(&change).unwrap();
            let new = total(&flow);
            let e = largest([0, 1].map(|i| new[i] / old[i] - 1.0));
            println!(
                "  change {}: {} cells, totals of rho k and rho omega off by {e:.2e}",
                n / 4,
                flow.geom.n_cells()
            );
            kept = if e.is_nan() { e } else { kept.max(e) };
            distance = check(&flow, &distance);
        }
    }
    println!("W1: {differ} wall distances differ (limit 0), {moved} changed on the way; T2: {kept:.2e} (limit 1e-10)");
    assert!(moved > 0, "the wall distance never changed");
    assert_eq!(differ, 0);
    assert!(kept <= 1e-10, "{kept}");
}

// ---- T1, T2 -------------------------------------------------------------------------------------------------------------

/// Length of the box of T1 over its first one at the share `s` of the time: to one fifth and out again.
fn length_at(s: f64) -> f64 {
    1.0 - 0.4 * (1.0 - (2.0 * std::f64::consts::PI * s).cos())
}

/// A turbulent box, 100 by 50 mm, hot gas and cold walls, pushed together by its end and let out in 20 ms: the mean pressure
/// after every step, the heat that the walls took in all, and the largest change of the totals of `rho k` and `rho omega` at a
/// change of mesh. `later` are (step, cells in x, cells in y).
fn turbulent_box(first: [usize; 2], later: &[(usize, usize, usize)]) -> (Vec<f64>, f64, f64) {
    const N: usize = 800;
    const SIZE: [f64; 2] = [0.1, 0.05];
    let dt = 0.02 / N as f64;
    let mesh = |[nx, ny]: [usize; 2], l: f64| {
        let m = box_2d(nx, ny, SIZE[0] * l, SIZE[1], false, false).unwrap();
        // one thickness for every mesh: `box_2d` makes the slab as thick as a cell is wide
        let thick = m.points().iter().map(|q| q[2]).fold(0.0, f64::max);
        let points = m.points().iter().map(|q| [q[0], q[1], q[2] / thick * 1e-3]).collect();
        geometry(m.with_points(points).unwrap())
    };
    let g = mesh(first, 1.0);
    // a slow vortex, so that the walls are blown along from the start
    let turning = |x: Vec3| {
        let (a, b) = (
            std::f64::consts::PI * x[0] / SIZE[0],
            std::f64::consts::PI * x[1] / SIZE[1],
        );
        [10.0 * a.sin() * b.cos(), -5.0 * a.cos() * b.sin(), 0.0]
    };
    let mut u = VectorField::from_fn("U", &g, turning);
    let mut t = ScalarField::uniform("T", &g, 2.0 * T0);
    for p in SIDES {
        u.set_bc(&g, p, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        t.set_bc(&g, p, Box::new(FixedValue::scalar(T0))).unwrap();
    }
    let s = upwind(DensityMode::Compressible, 1e-8);
    let (mut flow, model) = with_model((u, t), &g, s, &SIDES, (10.0, 2000.0));
    let follow = names(&["xmax"]);
    let (mut pressure, mut heat, mut kept, mut length) = (Vec::new(), 0.0, 0.0f64, 1.0);
    for n in 1..=N {
        if let Some(&(_, nx, ny)) = later.iter().find(|l| l.0 == n) {
            let total = |flow: &VarDensitySolver| {
                let m = model.lock().unwrap();
                let vol = flow.geom.mesh.cell_volumes();
                [&m.k, &m.omega].map(|q| {
                    (0..vol.len())
                        .map(|c| vol[c] * flow.rho[c] * q.field.values[c])
                        .sum::<f64>()
                })
            };
            let old = total(&flow);
            let change = MeshChange::new(flow.geom.clone(), mesh([nx, ny], length)).unwrap();
            flow.change_mesh(&change).unwrap();
            let new = total(&flow);
            kept = largest([kept, new[0] / old[0] - 1.0, new[1] / old[1] - 1.0]);
        }
        let next = length_at(n as f64 / N as f64);
        let points = flow.geom.mesh.points();
        let points = points.iter().map(|q| [q[0] * next / length, q[1], q[2]]).collect();
        length = next;
        step_to(&mut flow, points, dt, &follow);
        let g = &flow.geom;
        let vol = g.mesh.cell_volumes();
        let sum: f64 = flow.p.values.iter().zip(vol).map(|(p, v)| p * v).sum();
        pressure.push(sum / vol.iter().sum::<f64>());
        let m = model.lock().unwrap();
        let gamma = m.scalar_diffusivity(&vec![MU; g.mesh.n_faces()], PR, m.prandtl_t);
        for f in SIDES.iter().flat_map(|p| g.mesh.patch(p).unwrap().faces()) {
            let c = g.mesh.owner()[f];
            let area = vec3::norm(g.mesh.face_area_vectors()[f]);
            heat += dt * GAS.cp * gamma[f] * (flow.t.values[c] - T0) / g.dn[f - g.n_internal] * area;
        }
    }
    (pressure, heat, kept)
}

/// T1: one stretching mesh against five changes of mesh. T2: the totals at these changes.
#[test]
#[ignore = "known miss (ADR 1774 T1, amendments 5 and 7): a step does not settle, 2.4e-5 is left after 400 passes. Heavy"]
fn t1_a_turbulent_box_through_five_changes_of_mesh_equals_one_mesh() {
    let (one, heat_one, _) = turbulent_box([80, 40], &[]);
    let later = [
        (160, 78, 42),
        (240, 76, 40),
        (330, 72, 42),
        (561, 76, 40),
        (641, 78, 42),
    ];
    let (many, heat_many, kept) = turbulent_box([80, 40], &later);
    let off = largest(many.iter().zip(&one).map(|(a, b)| a / b - 1.0));
    let heat = (heat_many / heat_one - 1.0).abs();
    let peak = one.iter().cloned().fold(0.0, f64::max);
    println!(
        "T1 pressure off by {off:.2e}, wall heat by {heat:.2e} (limit 1e-2); peak {peak:.4e} Pa, heat {heat_one:.4e} J"
    );
    println!("T2 of T1: totals off by {kept:.2e} (limit 1e-10)");
    assert!(kept <= 1e-10, "{kept}");
    assert!(off <= 1e-2, "{off}");
    assert!(heat <= 1e-2, "{heat}");
}

// ---- Z1 -----------------------------------------------------------------------------------------------------------------

/// Z1: steps in which no point moves give the bits of the fixed step.
#[test]
fn z1_a_mesh_that_does_not_move_keeps_every_bit() {
    for mode in [DensityMode::LowMach, DensityMode::Compressible] {
        let g = geometry(box_2d(12, 12, 1.0, 1.0, false, false).unwrap());
        let points = g.mesh.points().to_vec();
        // both start from the geometry that the mover makes of the same points
        let g = move_mesh(&g, points.clone(), 1e-3).unwrap().geom;
        let make = || {
            let mut u = VectorField::from_fn("U", &g, |x| [10.0 * x[1] * (1.0 - x[1]), 0.0, 0.0]);
            let mut t = ScalarField::from_fn("T", &g, |x| T0 * (1.0 + 0.1 * x[0]));
            for p in SIDES {
                u.set_bc(&g, p, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
                t.set_bc(&g, p, Box::new(FixedValue::scalar(1.2 * T0))).unwrap();
            }
            with_model((u, t), &g, settings(mode, 1e-8), &SIDES, (1.0, 100.0))
        };
        let ((mut fixed, a), (mut moving, b)) = (make(), make());
        let follow = names(&SIDES);
        let mut differ = 0;
        for _ in 0..5 {
            fixed.advance(1e-3).unwrap();
            step_to(&mut moving, points.clone(), 1e-3, &follow);
            // `!=` takes the two zeros as equal
            let count = |a: &[f64], b: &[f64]| a.iter().zip(b).filter(|(x, y)| x != y).count();
            let (a, b) = (a.lock().unwrap(), b.lock().unwrap());
            differ += count(&fixed.p.values, &moving.p.values)
                + count(&fixed.t.values, &moving.t.values)
                + count(&fixed.rho, &moving.rho)
                + count(&fixed.phi, &moving.phi)
                + count(fixed.u.values.as_flattened(), moving.u.values.as_flattened())
                + count(&a.k.field.values, &b.k.field.values)
                + count(&a.omega.field.values, &b.omega.field.values)
                + count(&a.mu_t, &b.mu_t);
        }
        println!("Z1 {mode:?}: {differ} values differ (limit 0)");
        assert_eq!(differ, 0, "{mode:?}");
    }
}

// ---- N3 -----------------------------------------------------------------------------------------------------------------

/// What the mesh sweeps past is neither made nor lost: in every step the total of `rho k` falls by what the sink takes.
#[test]
fn n3_a_mesh_that_moves_inside_gas_at_rest_keeps_the_balance_of_k() {
    const PI: f64 = std::f64::consts::PI;
    let mut worst: f64 = 0.0;
    for mode in [DensityMode::LowMach, DensityMode::Compressible] {
        let g = geometry(box_2d(8, 8, 1.0, 1.0, false, false).unwrap());
        let start = g.mesh.points().to_vec();
        let volume = g.mesh.cell_volumes().to_vec();
        let mut u = VectorField::uniform("U", &g, [0.0; 3]);
        for p in g.mesh.patches() {
            if p.faces().all(|f| !g.empty[f]) {
                u.set_bc(&g, &p.name, Box::new(Symmetry)).unwrap();
            }
        }
        let t = ScalarField::uniform("T", &g, T0);
        let (mut flow, model) = with_model((u, t), &g, settings(mode, 1e-11), &[], (1.0, 100.0));
        {
            let mut m = model.lock().unwrap();
            m.shear_production = false;
            m.k.field = ScalarField::from_fn("k", &g, |x| 1.0 + 0.5 * (PI * x[0]).cos() * (PI * x[1]).cos());
        }
        // the total of rho k, and what the sink takes from it per second
        let totals = |flow: &VarDensitySolver| {
            let m = model.lock().unwrap();
            let cells = flow.geom.mesh.cell_volumes().iter().zip(&flow.rho);
            let cells = cells.zip(m.k.field.values.iter().zip(&m.omega.field.values));
            cells.fold((0.0, 0.0), |(a, b), ((v, r), (k, w))| {
                (a + v * r * k, b + v * r * 0.09 * w * k)
            })
        };
        let (dt, mut swing, mut off) = (1e-3, 0.0_f64, 0.0_f64);
        let first = totals(&flow).0;
        for n in 1..=20 {
            let by = 0.03 * (2.0 * PI * n as f64 / 20.0).sin();
            let moved = |q: &Vec3| {
                let d = by * (PI * q[0]).sin() * (PI * q[1]).sin();
                [q[0] + d, q[1] + d, q[2]]
            };
            let before = totals(&flow).0;
            step_to(&mut flow, start.iter().map(moved).collect(), dt, &[]);
            let (after, sink) = totals(&flow);
            off = largest([off, (after - before + dt * sink) / first]);
            let now = flow.geom.mesh.cell_volumes();
            swing = swing.max(largest(now.iter().zip(&volume).map(|(a, b)| a / b - 1.0)));
        }
        println!(
            "N3 {mode:?}: volumes change by up to {:.1} %, balance of k off by {off:.2e} (limit 1e-9)",
            100.0 * swing
        );
        assert!(swing > 0.05 && swing < 0.2, "{swing}");
        worst = largest([worst, off]);
    }
    assert!(worst <= 1e-9, "{worst}");
}

// ---- L1, L2 -------------------------------------------------------------------------------------------------------------

/// Warm turbulent gas in a closed box with cold walls and slanted cells. One wall is pushed in and the inner points lean more and
/// more. Largest mismatch of a step between the change of the energy, the work of the wall and the printed heat of the walls,
/// over that heat; and the least heat of a step over the energy of the gas.
fn leaning_box(mode: DensityMode) -> [f64; 2] {
    const PI: f64 = std::f64::consts::PI;
    const SIZE: [f64; 2] = [0.1, 0.05];
    const N: usize = 10;
    let dt = 3e-4;
    let plain = box_2d(12, 8, SIZE[0], SIZE[1], false, false).unwrap();
    let start = plain.points().to_vec();
    let at = |n: usize| -> Vec<Vec3> {
        let s = n as f64 / N as f64;
        let lean = |q: &Vec3| 0.004 * (1.0 + s) * (PI * q[0] / SIZE[0]).sin() * (PI * q[1] / SIZE[1]).sin();
        let place = |q: &Vec3| [(1.0 - 0.1 * s) * (q[0] + lean(q)), q[1], q[2]];
        start.iter().map(place).collect()
    };
    let g = geometry(plain.with_points(at(0)).unwrap());
    let angle = |x: Vec3| [PI * x[0] / SIZE[0], PI * x[1] / SIZE[1]];
    let mut u = VectorField::from_fn("U", &g, |x| {
        let [a, b] = angle(x);
        [20.0 * a.sin() * b.cos(), -10.0 * a.cos() * b.sin(), 0.0]
    });
    let mut t = ScalarField::from_fn("T", &g, |x| 2.0 * T0 * (1.0 + 0.3 * angle(x)[0].cos()));
    for p in SIDES {
        u.set_bc(&g, p, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        t.set_bc(&g, p, Box::new(FixedValue::scalar(T0))).unwrap();
    }
    let mut s = upwind(mode, 1e-10);
    // the part along the wall is in the energy equation with a scheme that needs the gradient only
    s.energy_convection = ConvScheme::LinearUpwind;
    let (mut flow, _model) = with_model((u, t), &g, s, &SIDES, (10.0, 2000.0));
    let energy = |flow: &VarDensitySolver| -> f64 {
        let vol = flow.geom.mesh.cell_volumes();
        let of = |c: usize| match mode {
            DensityMode::LowMach => flow.rho[c] * GAS.cp * flow.t.values[c] - flow.p_th,
            DensityMode::Compressible => {
                let u = flow.u.values[c];
                flow.rho[c] * (GAS.cp * flow.t.values[c] + 0.5 * vec3::dot(u, u)) - flow.p.values[c]
            }
        };
        (0..vol.len()).map(|c| vol[c] * of(c)).sum()
    };
    let (mut before, mut worst, mut least) = (energy(&flow), 0.0, f64::INFINITY);
    for n in 1..=N {
        step_to(&mut flow, at(n), dt, &names(&["xmax"]));
        let now = energy(&flow);
        let heat = dt * SIDES.iter().map(|p| flow.heat_flow_out(p).unwrap()).sum::<f64>();
        let off = (now - before + flow.wall_work + heat) / heat;
        println!(
            "  {mode:?} step {n}: energy {:+.6e} J, work {:+.6e} J, heat out {heat:.6e} J, off by {off:.2e}",
            now - before,
            flow.wall_work
        );
        worst = largest([worst, off]);
        least = f64::min(least, heat / now);
        before = now;
    }
    [worst, least]
}

/// L1 and L2: the heat that a report prints is what the gas lost, on slanted cells, while the mesh and a wall move.
#[test]
fn l1_l2_the_printed_heat_is_what_the_gas_lost_on_moving_slanted_cells() {
    let [low, least_low] = leaning_box(DensityMode::LowMach);
    let [high, least_high] = leaning_box(DensityMode::Compressible);
    println!("L1 low_mach off by {low:.2e} (limit 1e-6), L2 compressible by {high:.2e} (limit 1e-3)");
    println!("   heat of a step at least {least_low:.1e} and {least_high:.1e} of the energy (limit 1e-4)");
    assert!(least_low >= 1e-4 && least_high >= 1e-4, "too little heat to judge");
    assert!(low <= 1e-6, "L1: {low:e}");
    assert!(high <= 1e-3, "L2: {high:e}");
}
