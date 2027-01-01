//! F-1503 (ADR 1646), second part: k-omega SST inside the variable-density solver. Rows A1 (constant density against the
//! incompressible solver), B3 (a gas pushed together), D1 to D4 (balances), H1 (thermal law of the wall) and M2 (manufactured
//! solution of the whole solver). Limits as registered; every test prints its numbers before its assertion.

use rcfd_fv::bc::{FixedValue, Profile, Symmetry};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::simple::{Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::varden::{
    CellSources, DensityMode, EddyClosure, IdealGas, Property, TransientSettings, VarDensitySolver, VdSettings,
};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{box_2d, box_2d_graded, Grading};
use rcfd_turb::sst::variable_density::{CarriedScalar, VarDensitySst};
use rcfd_turb::wall::SpaldingLaw;
use rcfd_turb::KOmegaSst;
use std::f64::consts::PI;
use std::sync::{Arc, Mutex};

const PR: f64 = 0.71;
const PR_T: f64 = 0.9;

fn largest(v: &[f64]) -> f64 {
    v.iter().map(|x| x.abs()).fold(0.0, f64::max)
}
/// Largest difference over the largest value of `b`; not a number when either field is not finite.
fn apart(a: &[f64], b: &[f64]) -> f64 {
    if a.iter().chain(b).any(|x| !x.is_finite()) {
        return f64::NAN;
    }
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max) / largest(b)
}
fn part(u: &[[f64; 3]], i: usize) -> Vec<f64> {
    u.iter().map(|v| v[i]).collect()
}

/// Iterate until the last ten changes of every field are below `limit` of its largest value, at most 20000 times (the rule of
/// ADR 1646). `step` iterates and returns the fields. The number of iterations, or the last change.
fn settle(limit: f64, mut step: impl FnMut() -> Vec<Vec<f64>>) -> Result<usize, f64> {
    let (mut old, mut quiet, mut change) = (step(), 0, f64::NAN);
    for it in 2..=20_000 {
        let new = step();
        change =
            new.iter().zip(&old).map(|(a, b)| apart(b, a)).fold(
                0.0,
                |m: f64, c| {
                    if c.is_nan() {
                        f64::INFINITY
                    } else {
                        m.max(c)
                    }
                },
            );
        if change.is_infinite() {
            break;
        }
        quiet = if change < limit { quiet + 1 } else { 0 };
        if quiet == 10 {
            return Ok(it);
        }
        old = new;
    }
    Err(change)
}

// ---- A1 and D: the developing channel -----------------------------------------------------------------------------------

/// Kinematic viscosity: Reynolds number 25000 on the height 1 with the inlet speed 1.
const NU: f64 = 4e-5;
const K_IN: f64 = 0.0024;
const W_IN: f64 = 6.0;
const T_IN: f64 = 2.0;
const T_WALL: f64 = 3.0;
/// Inlet density `P/(R T)` with `P = 3`, `R = 1`; not 1, so that a lost density shows.
const RHO_IN: f64 = 1.5;
const GAS: IdealGas = IdealGas { r: 1.0, cp: 3.5 };
const WALLS: [&str; 2] = ["ymin", "ymax"];

/// 60 by 40 cells on 20 by 1. The cells grow from the lower to the upper wall, so that one run has a resolved wall and one with
/// the first cell in the logarithmic layer.
fn channel() -> (Arc<FvGeometry>, VectorField, ScalarField) {
    let mesh = box_2d_graded(
        60,
        40,
        20.0,
        1.0,
        [Grading::Uniform, Grading::Expansion(60.0)],
        false,
        false,
    );
    let g = Arc::new(FvGeometry::new(Arc::new(mesh.unwrap())).unwrap());
    let mut u = VectorField::uniform("U", &g, [1.0, 0.0, 0.0]);
    u.set_bc(&g, "xmin", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
        .unwrap();
    for w in WALLS {
        u.set_bc(&g, w, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    let mut p = ScalarField::uniform("p", &g, 0.0);
    p.set_bc(&g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    (g, u, p)
}

fn at_inlet(g: &FvGeometry, field: &mut ScalarField, value: f64) {
    field.set_bc(g, "xmin", Box::new(FixedValue::scalar(value))).unwrap();
}

struct Channel {
    flow: VarDensitySolver,
    model: Arc<Mutex<VarDensitySst>>,
    iterations: Result<usize, f64>,
}

/// The channel in the variable-density solver, with adiabatic walls or walls at `T_WALL`; `bounded` is the production of omega
/// in the wall cells (amendment 10).
fn gas_channel(hot: bool, bounded: bool) -> Channel {
    let (g, u, p) = channel();
    let mut t = ScalarField::uniform("T", &g, T_IN);
    at_inlet(&g, &mut t, T_IN);
    if hot {
        for w in WALLS {
            t.set_bc(&g, w, Box::new(FixedValue::scalar(T_WALL))).unwrap();
        }
    }
    let mu = NU * RHO_IN;
    let mut s = VdSettings::new(
        GAS,
        Property::Constant(mu),
        Property::Constant(mu * GAS.cp / PR),
        Coupling::Simplec,
    );
    s.mode = DensityMode::LowMach;
    s.reference_pressure = RHO_IN * GAS.r * T_IN;
    s.alpha_u = 0.8;
    let mut flow = VarDensitySolver::new(g.clone(), u, p, t, s).unwrap();
    let mut model = VarDensitySst::with_walls(g.clone(), &WALLS, K_IN, W_IN).unwrap();
    model.k.relax = 0.6;
    model.omega.relax = 0.6;
    model.bounded_wall_production = bounded;
    at_inlet(&g, &mut model.k.field, K_IN);
    at_inlet(&g, &mut model.omega.field, W_IN);
    let model = Arc::new(Mutex::new(model));
    flow.closure = Some(model.clone());
    let iterations = settle(1e-11, || {
        flow.iterate();
        let m = model.lock().unwrap();
        vec![
            part(&flow.u.values, 0),
            m.k.field.values.clone(),
            m.omega.field.values.clone(),
            flow.t.values.clone(),
        ]
    });
    Channel {
        flow,
        model,
        iterations,
    }
}

/// A1, with the production of omega in the wall cells bounded in both solvers and in neither (amendment 10).
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: four channels to 1e-11, run in release")]
fn a1_with_constant_density_the_solver_equals_the_incompressible_one() {
    for bounded in [true, false] {
        a1(bounded);
    }
}

fn a1(bounded: bool) {
    let (g, u, p) = channel();
    let mut s = SimpleSettings::new(NU, Coupling::Simplec);
    s.alpha_u = 0.8;
    s.convection = ConvScheme::LinearUpwind;
    let mut flow = SimpleSolver::new(g.clone(), u, p, s);
    let mut model = KOmegaSst::new(g.clone(), NU, &WALLS, K_IN, W_IN).unwrap();
    model.relax_turb = 0.6;
    model.bounded_wall_production = bounded;
    at_inlet(&g, &mut model.k, K_IN);
    at_inlet(&g, &mut model.omega, W_IN);
    let old = settle(1e-11, || {
        model.update(&flow.u, &flow.phi);
        flow.nu_face = Some(model.nu_face());
        flow.iterate();
        vec![
            part(&flow.u.values, 0),
            model.k.values.clone(),
            model.omega.values.clone(),
        ]
    });
    let new = gas_channel(false, bounded);
    let m = new.model.lock().unwrap();
    let yp: Vec<f64> = m.y_plus().iter().map(|y| y.1).collect();
    println!("A1 bounded {bounded}: iterations {old:?} and {:?}", new.iterations);
    println!("A1 y+ lower wall {:?}, upper wall {:?}", yp[30], yp[90]);
    let u_scale = largest(&part(&flow.u.values, 0));
    let nut: Vec<f64> = m.mu_t.iter().zip(&new.flow.rho).map(|(m, r)| m / r).collect();
    let off = [
        ("u", apart(&part(&new.flow.u.values, 0), &part(&flow.u.values, 0))),
        (
            "v",
            apart(&part(&new.flow.u.values, 1), &part(&flow.u.values, 1)) * largest(&part(&flow.u.values, 1)) / u_scale,
        ),
        ("k", apart(&m.k.field.values, &model.k.values)),
        ("omega", apart(&m.omega.field.values, &model.omega.values)),
        ("mu_t/rho", apart(&nut, &model.nut)),
    ];
    println!("A1 {off:?}, limit 1e-8");
    assert!(old.is_ok() && new.iterations.is_ok(), "not settled");
    assert!(off.iter().all(|o| o.1 <= 1e-8), "{off:?}");
}

/// Flux of a carried scalar out of the domain, `(carried, diffused)`, over the faces of the given patches.
fn outflow(g: &FvGeometry, y: &ScalarField, mass_flux: &[f64], gamma: &[f64], patches: &[&str]) -> (f64, f64) {
    let bc = y.boundary_coeffs(g);
    let mut sum = (0.0, 0.0);
    for f in patches.iter().flat_map(|p| g.mesh.patch(p).unwrap().faces()) {
        let (b, c) = (&bc[f - g.n_internal], y.values[g.mesh.owner()[f]]);
        let s = g.mesh.face_area_vectors()[f];
        let area = (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt();
        sum.0 += mass_flux[f] * b.value(c);
        sum.1 -= gamma[f] * b.gradient(c) * area;
    }
    sum
}

const SIDES: [&str; 4] = ["xmin", "xmax", "ymin", "ymax"];

fn tight(tol_abs: f64) -> SolveControl {
    SolveControl {
        tol_abs,
        tol_rel: 1e-10,
        max_iter: 2000,
    }
}

/// D1 to D4 in the channel with hot walls.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: a channel to 1e-11, run in release")]
fn d_the_heated_channel_keeps_mass_energy_and_species() {
    let Channel {
        flow,
        model,
        iterations,
    } = gas_channel(true, true);
    let g = flow.geom.clone();
    let m = model.lock().unwrap();
    println!("D channel: iterations {iterations:?}");

    let inflow = -flow.mass_flow("xmin").unwrap();
    let mass = (flow.mass_flow("xmax").unwrap() - inflow).abs() / inflow;

    let carried = GAS.cp * outflow(&g, &flow.t, &flow.phi, &vec![0.0; flow.phi.len()], &SIDES).0;
    let heat: f64 = -WALLS.iter().map(|w| flow.heat_flow_out(w).unwrap()).sum::<f64>();
    let ends = flow.heat_flow_out("xmin").unwrap() + flow.heat_flow_out("xmax").unwrap();
    let energy = (heat - carried - ends).abs() / heat;

    // a species with the numbers of the heat, 1 on the walls and 0 at the inlet
    let gamma = m.scalar_diffusivity(&vec![NU * RHO_IN; g.mesh.n_faces()], PR, PR_T);
    let species = |start: f64, inlet: f64, wall: Option<f64>| {
        let mut f = ScalarField::uniform("Y", &g, start);
        at_inlet(&g, &mut f, inlet);
        if let Some(v) = wall {
            for w in WALLS {
                f.set_bc(&g, w, Box::new(FixedValue::scalar(v))).unwrap();
            }
        }
        let mut y = CarriedScalar::new(f);
        y.convection = ConvScheme::LinearUpwind;
        y.relax = 0.9;
        y.solver = tight(1e-16);
        let settled = settle(1e-13, || {
            y.sweep(&g, &flow.phi, &gamma, |_| 0.0, |_| 0.0, f64::NEG_INFINITY);
            vec![y.field.values.clone()]
        });
        (y.field, settled)
    };
    let (y, settled) = species(0.0, 0.0, Some(1.0));
    println!("D species: iterations {settled:?}");
    let given = -outflow(&g, &y, &flow.phi, &gamma, &WALLS).1;
    let (c, d) = outflow(&g, &y, &flow.phi, &gamma, &SIDES);
    let balance = (c + d).abs() / given;
    let scaled: Vec<f64> = flow.t.values.iter().map(|t| (t - T_IN) / (T_WALL - T_IN)).collect();
    let same = apart(&y.values, &scaled);
    let (flat, _) = species(0.3, 0.3, None);
    let uniform = flat.values.iter().map(|v| (v / 0.3 - 1.0).abs()).fold(0.0, f64::max);

    let rho_least = flow.rho.iter().cloned().fold(f64::MAX, f64::min);
    println!("D channel: least density {rho_least:.3} of {RHO_IN}, wall heat {heat:.4e}, species given {given:.4e}");
    let rows = [
        ("D1", mass, 1e-10),
        ("D2", energy, 1e-8),
        ("D3 balance", balance, 1e-8),
        ("D3 uniform", uniform, 1e-12),
        ("D4", same, 1e-8),
    ];
    println!("D channel (row, off, limit): {rows:?}");
    assert!(iterations.is_ok() && settled.is_ok(), "not settled");
    assert!(heat > 0.0 && given > 0.0, "nothing went through the walls");
    assert!(rows.iter().all(|r| r.1 <= r.2), "{rows:?}");
}

// ---- B3: a gas pushed together from one side ------------------------------------------------------------------------------

/// Sum over the steps of `D_t (content) + outflow - source`, with the time differences of the scheme.
struct Balance {
    past: Vec<f64>,
    off: f64,
    given: f64,
}

impl Balance {
    fn new(start: f64) -> Self {
        Balance {
            past: vec![start],
            off: 0.0,
            given: 0.0,
        }
    }
    /// `dt` times the time derivative of the scheme at the new level: Euler in the first step, then BDF2.
    fn change(&mut self, new: f64) -> f64 {
        let n = self.past.len();
        let d = if n == 1 {
            new - self.past[0]
        } else {
            1.5 * new - 2.0 * self.past[n - 1] + 0.5 * self.past[n - 2]
        };
        self.past.push(new);
        d
    }
    fn step(&mut self, new: f64, given: f64) {
        self.off += self.change(new) - given;
        self.given += given;
    }
    fn relative(&self) -> f64 {
        (self.off / self.given).abs()
    }
}

/// B3 and its share of D1 to D3. The gas at `x` moves with `-x/(1 - t)`, so that its density is `1/(1 - t)` times that of the
/// start, uniform, and so is its pressure. What comes in at `x = 1` is gas in the state of the gas inside.
fn pushed_together(mode: DensityMode) -> Vec<(&'static str, f64, f64)> {
    const STEPS: usize = 800;
    const RATIO: f64 = 10.0;
    const OMEGA_0: f64 = 10.0;
    const P_0: f64 = 1e5;
    let gas = IdealGas { r: 287.0, cp: 1004.5 };
    let g = Arc::new(FvGeometry::new(Arc::new(box_2d(8, 2, 1.0, 0.25, false, false).unwrap())).unwrap());
    let compressible = mode == DensityMode::Compressible;
    let mut u = VectorField::from_fn("U", &g, |x| [-x[0], 0.0, 0.0]);
    u.set_bc(&g, "xmin", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    u.set_bc(&g, "xmax", Box::new(FixedValue::vector([-1.0, 0.0, 0.0])))
        .unwrap();
    for p in WALLS {
        u.set_bc(&g, p, Box::new(Symmetry)).unwrap();
    }
    let p = ScalarField::uniform("p", &g, if compressible { P_0 } else { 0.0 });
    let t = ScalarField::uniform("T", &g, 300.0);
    let mu = 2e-5;
    let mut s = VdSettings::new(
        gas,
        Property::Constant(mu),
        Property::Constant(mu * gas.cp / PR),
        Coupling::Simplec,
    );
    s.mode = mode;
    s.reference_pressure = P_0;
    s.alpha_h = 1.0;
    s.transient = Some(TransientSettings {
        scheme: TimeScheme::Bdf2,
        max_inner: 60,
        tol: 1e-12,
    });
    s.momentum_solver = tight(1e-12);
    s.pressure_solver = SolveControl {
        max_iter: 20_000,
        ..tight(1e-14)
    };
    s.energy_solver = tight(1e-14);
    let mut flow = VarDensitySolver::new(g.clone(), u, p, t, s).unwrap();
    let mut model = VarDensitySst::new(g.clone(), vec![f64::INFINITY; g.n_cells()], 1.0, OMEGA_0).unwrap();
    model.shear_production = false;
    model.k.solver = tight(1e-14);
    model.omega.solver = tight(1e-14);
    let model = Arc::new(Mutex::new(model));
    flow.closure = Some(model.clone());

    // a species that only the incoming gas has, and one that is everywhere the same
    let species = |start: f64, inlet: f64| {
        let mut f = ScalarField::uniform("Y", &g, start);
        f.set_bc(&g, "xmax", Box::new(FixedValue::scalar(inlet))).unwrap();
        let mut y = CarriedScalar::new(f);
        y.solver = SolveControl {
            tol_rel: 1e-14,
            ..tight(1e-16)
        };
        y
    };
    let (mut y, mut flat) = (species(0.0, 1.0), species(0.3, 0.3));

    let vol = g.mesh.cell_volumes();
    let whole: f64 = vol.iter().sum();
    let content = |flow: &VarDensitySolver, q: &dyn Fn(usize) -> f64| -> f64 {
        (0..vol.len()).map(|c| vol[c] * flow.rho[c] * q(c)).sum()
    };
    // cp T, with the kinetic energy where the energy equation has it
    let enthalpy = |flow: &VarDensitySolver, c: usize| {
        let v = flow.u.values[c];
        gas.cp * flow.t.values[c]
            + if compressible {
                0.5 * (v[0] * v[0] + v[1] * v[1])
            } else {
                0.0
            }
    };
    let mean_p = |flow: &VarDensitySolver| {
        let p = flow.absolute_pressure();
        let p_th = if compressible { 0.0 } else { flow.p_th };
        let of = |c: usize| if compressible { p[c] } else { p_th };
        (0..vol.len()).map(|c| vol[c] * of(c)).sum::<f64>() / whole
    };
    let mut mass = Balance::new(content(&flow, &|_| 1.0));
    let mut heat = Balance::new(content(&flow, &|c| enthalpy(&flow, c)));
    let mut work = Balance::new(mean_p(&flow) * whole);
    let (mut work_sum, mut heat_off) = (0.0, 0.0);
    let mut kept = Balance::new(0.0);
    let faces: Vec<usize> = g.mesh.patch("xmax").unwrap().faces().collect();

    let end = 1.0 - 1.0 / RATIO;
    let dt = end / STEPS as f64;
    let (mut worst_change, mut uniform): (f64, f64) = (0.0, 0.0);
    for n in 1..=STEPS {
        let speed = -1.0 / (1.0 - n as f64 * dt);
        flow.u
            .set_bc(&g, "xmax", Box::new(FixedValue::vector([speed, 0.0, 0.0])))
            .unwrap();
        let rho_old = flow.rho.clone();
        let info = flow.advance(dt).unwrap();
        worst_change = worst_change.max(info.change);

        let m_in: f64 = -faces.iter().map(|&f| flow.phi[f]).sum::<f64>();
        mass.step(content(&flow, &|_| 1.0), dt * m_in);
        let tb = flow.t.boundary_values(&g);
        let h_in: f64 = faces
            .iter()
            .map(|&f| {
                let kinetic = if compressible { 0.5 * speed * speed } else { 0.0 };
                -flow.phi[f] * (gas.cp * tb[f - g.n_internal] + kinetic)
            })
            .sum();
        let w = work.change(mean_p(&flow) * whole);
        heat_off += heat.change(content(&flow, &|c| enthalpy(&flow, c))) - dt * h_in - w;
        work_sum += w;

        let gamma = model
            .lock()
            .unwrap()
            .scalar_diffusivity(&vec![mu; g.mesh.n_faces()], PR, PR_T);
        for q in [&mut y, &mut flat] {
            q.begin_step(dt, TimeScheme::Bdf2, &rho_old).unwrap();
            for _ in 0..3 {
                q.sweep(&g, &flow.phi, &gamma, |_| 0.0, |_| 0.0, f64::NEG_INFINITY);
            }
        }
        let (c, d) = outflow(&g, &y.field, &flow.phi, &gamma, &["xmin", "xmax", "ymin", "ymax"]);
        kept.step(content(&flow, &|c| y.field.values[c]), -dt * (c + d));
        uniform = flat
            .field
            .values
            .iter()
            .map(|v| (v / 0.3 - 1.0).abs())
            .fold(uniform, f64::max);
    }

    let i = 3.0 * (1.0 - RATIO.powf(-1.0 / 3.0));
    let a = 1.0 + 0.0828 * OMEGA_0 * i;
    let r23 = RATIO.powf(2.0 / 3.0);
    let far = |v: &[f64], want: f64| v.iter().map(|x| (x / want - 1.0).abs()).fold(0.0, f64::max);
    let m = model.lock().unwrap();
    println!("B3 {mode:?}: largest inner change of a step {worst_change:.1e}");
    let p_end = P_0 * RATIO.powf(gas.gamma());
    let pressure = if compressible {
        far(&flow.p.values, p_end)
    } else {
        far(&[flow.p_th], p_end)
    };
    vec![
        ("B3 k", far(&m.k.field.values, r23 * a.powf(-0.09 / 0.0828)), 1e-3),
        ("B3 omega", far(&m.omega.field.values, OMEGA_0 * r23 / a), 1e-3),
        ("B3 pressure", pressure, 1e-3),
        ("D1", mass.relative(), 1e-10),
        ("D2", (heat_off / work_sum).abs(), 1e-8),
        ("D3 balance", kept.relative(), 1e-8),
        ("D3 uniform", uniform, 1e-12),
    ]
}

/// B3, D1 to D3, in both modes of the solver.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: 1600 steps of the solver, run in release")]
fn b3_a_gas_pushed_together_follows_the_closed_form_and_keeps_its_balances() {
    let mut missed = Vec::new();
    for mode in [DensityMode::LowMach, DensityMode::Compressible] {
        let rows = pushed_together(mode);
        println!("B3 {mode:?} (row, off, limit): {rows:?}");
        missed.extend(rows.into_iter().filter(|r| r.1.is_nan() || r.1 > r.2));
    }
    assert!(missed.is_empty(), "{missed:?}");
}

// ---- H1 -------------------------------------------------------------------------------------------------------------------

/// H1, and the two ends of the law: `Pr y+` at the wall, and pieces a tenth as long give the same.
#[test]
fn h1_the_thermal_wall_law_is_the_velocity_law_for_unit_prandtl_numbers() {
    let law = SpaldingLaw::default();
    let mut worst: f64 = 0.0;
    for i in 0..=80 {
        let y = 0.1 * 10f64.powf(i as f64 / 20.0);
        let u = law.u_plus(y);
        worst = worst.max((law.t_plus(u, 1.0, 1.0) / u - 1.0).abs());
        // the same integral by Simpson's rule on 20000 pieces
        let f = |v: f64| {
            let d = law.dy_du(v);
            d / (1.0 / PR + (d - 1.0) / PR_T)
        };
        let h = u / 20_000.0;
        let s: f64 = (0..20_000)
            .map(|j| f(j as f64 * h) + 4.0 * f((j as f64 + 0.5) * h) + f((j as f64 + 1.0) * h))
            .sum();
        let off = (law.t_plus(u, PR, PR_T) / (s * h / 6.0) - 1.0).abs();
        assert!(off < 1e-9, "y+ {y}: the integral is off by {off}");
    }
    println!("H1 worst {worst:.2e}, limit 1e-9");
    assert!(worst <= 1e-9, "{worst}");
    let y = 1e-3;
    assert!((law.t_plus(law.u_plus(y), PR, PR_T) / (PR * y) - 1.0).abs() < 1e-6);
}

// ---- M2: the manufactured solution of the whole solver ---------------------------------------------------------------------

type P2 = [f64; 2];
const PRESSURE: f64 = 2.0;
const VISCOSITY: Property = Property::Sutherland {
    reference: 0.01,
    t_ref: 1.65,
    s: 0.6,
};
const CONDUCTIVITY: Property = Property::Sutherland {
    reference: 0.01 * 3.5 / PR,
    t_ref: 1.65,
    s: 0.6,
};

/// Derivative along `i` by the central difference of eighth order.
fn d(f: &dyn Fn(P2) -> f64, x: P2, i: usize) -> f64 {
    const H: f64 = 0.01;
    let at = |s: f64| {
        let mut y = x;
        y[i] += s * H;
        f(y)
    };
    [4.0 / 5.0, -1.0 / 5.0, 4.0 / 105.0, -1.0 / 280.0]
        .iter()
        .zip([1.0, 2.0, 3.0, 4.0])
        .map(|(c, s)| c * (at(s) - at(-s)))
        .sum::<f64>()
        / H
}

/// Between 1.1 and 2.2. Nothing below has a slope along x at `x = 1`, where the gas leaves, except k and omega.
fn temp(x: P2) -> f64 {
    1.65 + 0.55 * (PI * x[0]).cos() * (PI * x[1]).cos()
}
fn rho(x: P2) -> f64 {
    PRESSURE / (GAS.r * temp(x))
}
/// Dynamic pressure: no slope across the sides of given velocity.
fn pressure(x: P2) -> f64 {
    0.3 * (PI * x[0]).cos() * (PI * x[1]).cos()
}
/// Velocity from the stream function `y + (1 - x)^3 sin(pi y)/10` of the mass flux.
fn vel(x: P2, i: usize) -> f64 {
    let a = 1.0 - x[0];
    let m = if i == 0 {
        1.0 + 0.1 * PI * a.powi(3) * (PI * x[1]).cos()
    } else {
        0.3 * a * a * (PI * x[1]).sin()
    };
    m / rho(x)
}
fn k(x: P2) -> f64 {
    1.0 + 0.2 * (PI * x[0]).cos() * (PI * x[1]).sin()
}
fn w(x: P2) -> f64 {
    8.0 + (PI * (x[0] + 0.5 * x[1])).sin()
}
fn mu(x: P2) -> f64 {
    VISCOSITY.at(temp(x))
}
/// The wall distance is an input of the model; this one keeps F1 between its ends.
fn dist(x: P2) -> f64 {
    1.4 + 0.3 * x[1]
}
fn dilatation(x: P2) -> f64 {
    d(&|y| vel(y, 0), x, 0) + d(&|y| vel(y, 1), x, 1)
}
fn strain_squared(x: P2) -> f64 {
    let (a, b) = (d(&|y| vel(y, 0), x, 0), d(&|y| vel(y, 1), x, 1));
    let c = d(&|y| vel(y, 0), x, 1) + d(&|y| vel(y, 1), x, 0);
    2.0 * (a * a + b * b) + c * c - 2.0 / 3.0 * (a + b) * (a + b)
}
fn cross(x: P2) -> f64 {
    2.0 * 0.856 / w(x) * (d(&k, x, 0) * d(&w, x, 0) + d(&k, x, 1) * d(&w, x, 1))
}
/// The three candidates of the argument of F1.
fn arguments(x: P2) -> [f64; 3] {
    let (kx, wx, l) = (k(x), w(x), dist(x));
    [
        kx.sqrt() / (0.09 * wx * l),
        500.0 * mu(x) / (rho(x) * l * l * wx),
        4.0 * 0.856 * kx / (cross(x).max(1e-10) * l * l),
    ]
}
/// Blend of the two constants with F1 on the branch the test asserts.
fn mix(x: P2, a: f64, b: f64) -> f64 {
    let f1 = arguments(x)[0].powi(4).tanh();
    f1 * a + (1.0 - f1) * b
}
fn mu_t(x: P2) -> f64 {
    rho(x) * k(x) / w(x)
}
/// `div(m q - gamma grad q)`.
fn transport(q: &dyn Fn(P2) -> f64, gamma: &dyn Fn(P2) -> f64, x: P2) -> f64 {
    (0..2)
        .map(|i| {
            let flux = |y: P2| rho(y) * vel(y, i) * q(y) - gamma(y) * d(q, y, i);
            d(&flux, x, i)
        })
        .sum()
}
fn source_u(x: P2, i: usize) -> f64 {
    transport(&|y| vel(y, i), &|y| mu(y) + mu_t(y), x) + d(&pressure, x, i)
}
fn source_t(x: P2) -> f64 {
    GAS.cp * transport(&temp, &|y| mu(y) / PR + mu_t(y) / PR_T, x)
}
fn source_k(x: P2) -> f64 {
    transport(&k, &|y| mu(y) + mix(y, 0.85, 1.0) * mu_t(y), x) - mu_t(x) * strain_squared(x)
        + rho(x) * k(x) * (2.0 / 3.0 * dilatation(x) + 0.09 * w(x))
}
fn source_w(x: P2) -> f64 {
    transport(&w, &|y| mu(y) + mix(y, 0.5, 0.856) * mu_t(y), x)
        + rho(x)
            * (2.0 / 3.0 * w(x) * dilatation(x) - mix(x, 5.0 / 9.0, 0.44) * strain_squared(x)
                + mix(x, 0.075, 0.0828) * w(x) * w(x)
                - mix(x, 0.0, 1.0) * cross(x))
}

/// Root mean square errors of `u, v, p, T, k, omega` on `n` by `n` cells, each over the largest value of the exact field;
/// the same of `p` alone in the parts of the square named in `PARTS`; whether the run settled.
fn manufactured(n: usize) -> ([f64; 6], [f64; 4], bool) {
    let g = Arc::new(FvGeometry::new(Arc::new(box_2d(n, n, 1.0, 1.0, false, false).unwrap())).unwrap());
    let cells: Vec<P2> = g.mesh.cell_centres().iter().map(|p| [p[0], p[1]]).collect();
    let on = |f: &dyn Fn(P2) -> f64| -> Vec<f64> { cells.iter().map(|&x| f(x)).collect() };
    let face = |f: usize| {
        let c = g.mesh.face_centres()[f];
        [c[0], c[1]]
    };
    let given = |side: &str, f: &dyn Fn(P2) -> [f64; 3]| {
        let v = g.mesh.patch(side).unwrap().faces().map(|i| f(face(i))).collect();
        Box::new(FixedValue(Profile::PerFace(v)))
    };
    let scalar = |f: &dyn Fn(P2) -> f64, sides: &[&str]| {
        let mut s = ScalarField::uniform("q", &g, 0.0);
        s.values = on(f);
        for side in sides {
            s.set_bc(&g, side, given(side, &|x| [f(x), 0.0, 0.0])).unwrap();
        }
        s
    };
    let velocity = |x: P2| [vel(x, 0), vel(x, 1), 0.0];
    let mut u = VectorField::from_fn("U", &g, |x| velocity([x[0], x[1]]));
    for side in ["xmin", "ymin", "ymax"] {
        u.set_bc(&g, side, given(side, &velocity)).unwrap();
    }
    let mut s = VdSettings::new(GAS, VISCOSITY, CONDUCTIVITY, Coupling::Simplec);
    s.mode = DensityMode::LowMach;
    s.reference_pressure = PRESSURE;
    s.alpha_u = 0.8;
    let p = scalar(&pressure, &["xmax"]);
    let t = scalar(&temp, &SIDES);
    let mut flow = VarDensitySolver::new(g.clone(), u, p, t, s).unwrap();
    flow.sources = Some(CellSources {
        momentum: cells.iter().map(|&x| [source_u(x, 0), source_u(x, 1), 0.0]).collect(),
        energy: on(&source_t),
    });
    let mut model = VarDensitySst::new(g.clone(), on(&dist), 1.0, 8.0).unwrap();
    model.k.field = scalar(&k, &SIDES);
    model.omega.field = scalar(&w, &SIDES);
    model.k.source = Some(on(&source_k));
    model.omega.source = Some(on(&source_w));
    model.k.convection = ConvScheme::LinearUpwind;
    model.omega.convection = ConvScheme::LinearUpwind;
    let model = Arc::new(Mutex::new(model));
    flow.closure = Some(model.clone());
    let fields = |flow: &VarDensitySolver| {
        let m = model.lock().unwrap();
        [
            part(&flow.u.values, 0),
            part(&flow.u.values, 1),
            flow.p.values.clone(),
            flow.t.values.clone(),
            m.k.field.values.clone(),
            m.omega.field.values.clone(),
        ]
    };
    let settled = settle(1e-9, || {
        flow.iterate();
        fields(&flow).to_vec()
    });
    let exact = [
        on(&|x| vel(x, 0)),
        on(&|x| vel(x, 1)),
        on(&pressure),
        on(&temp),
        on(&k),
        on(&w),
    ];
    let got = fields(&flow);
    let e = [0, 1, 2, 3, 4, 5].map(|i| {
        let sum: f64 = got[i].iter().zip(&exact[i]).map(|(a, b)| (a - b).powi(2)).sum();
        (sum / cells.len() as f64).sqrt() / largest(&exact[i])
    });
    println!("M2 {n}: iterations {settled:?}, errors u, v, p, T, k, omega {e:?}");
    let mut sums = [(0.0, 0.0); 4];
    for (c, x) in cells.iter().enumerate() {
        // number of the cell counted from a side, the nearest cell being 0
        let from = |d: f64| (d * n as f64) as usize;
        let left = from(x[0]);
        let other = from((1.0 - x[0]).min(x[1]).min(1.0 - x[1]));
        let part = match (left, other) {
            (0, _) => 0,
            (1..=3, _) => 1,
            (_, 0..=3) => 2,
            _ => 3,
        };
        sums[part].0 += (got[2][c] - exact[2][c]).powi(2);
        sums[part].1 += 1.0;
    }
    let parts = sums.map(|(sum, count): (f64, f64)| (sum / count).sqrt() / largest(&exact[2]));
    println!("M2 {n}: errors of p in {PARTS:?} {parts:?}");
    (e, parts, settled.is_ok())
}

/// Where the open point of ADR 1646 on the order of the pressure looks: the side `x = 0` has the velocity given and curved.
const PARTS: [&str; 4] = [
    "first cells at x = 0",
    "cells 2 to 4 at x = 0",
    "four cells at the other sides",
    "the rest",
];

/// M2. First: the solution stays on one branch of every `min` and `max` of the model.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: four meshes up to 160 by 160, run in release")]
fn m2_manufactured_solution_of_the_whole_solver_is_second_order() {
    for i in 0..=1680 {
        let x = [(i % 41) as f64 / 40.0, (i / 41) as f64 / 40.0];
        let [a, b, c] = arguments(x);
        assert!(a > 1.1 * b && a < 0.9 * c, "{x:?}: F1 arguments {a} {b} {c}");
        let s = strain_squared(x).max(0.0);
        assert!(0.31 * w(x) > 1.1 * s.sqrt(), "{x:?}: strain {s}");
        assert!(s < 0.5 * 0.9 * w(x) * w(x), "{x:?}: limited");
    }
    let (mut e, mut parts, mut settled) = (Vec::new(), Vec::new(), Vec::new());
    for n in [20, 40, 80, 160] {
        let (all, of_p, done) = manufactured(n);
        e.push(all);
        parts.push(of_p);
        settled.push(done);
    }
    let orders: Vec<[f64; 6]> = e
        .windows(2)
        .map(|p| [0, 1, 2, 3, 4, 5].map(|i| (p[0][i] / p[1][i]).log2()))
        .collect();
    let of_p: Vec<[f64; 4]> = parts
        .windows(2)
        .map(|p| [0, 1, 2, 3].map(|i| (p[0][i] / p[1][i]).log2()))
        .collect();
    println!("M2 orders of p in {PARTS:?} {of_p:.2?}, reported");
    println!("M2 orders of u, v, p, T, k, omega {orders:.2?}, limit 1.5 for the last; settled {settled:?}");
    assert!(settled.iter().all(|&s| s), "not settled: {settled:?}");
    assert!(orders[2].iter().all(|&p| p >= 1.5), "{orders:?}");
}

// ---- E1: a step settles with wall cells far below y+ 5 (amendment 10) ------------------------------------------------------

/// Gas at 20 m/s in a closed box of 32 by 32 cells with hot walls: the solver with its model, and the step. `first` is the distance
/// of the first cell centre from the wall, `wider` the width over the height; the model gets the walls in the order `walls`.
fn closed_box(
    mode: DensityMode,
    (first_cell, grading, wider): (f64, f64, f64),
    walls: &[&str],
) -> (VarDensitySolver, Arc<Mutex<VarDensitySst>>, f64) {
    const SPEED: f64 = 20.0;
    const MU: f64 = 1.8e-5;
    let gas = IdealGas { r: 287.0, cp: 1004.5 };
    let shape = |size: f64| {
        let mesh = box_2d_graded(
            32,
            32,
            size * wider,
            size,
            [Grading::Symmetric(grading); 2],
            false,
            false,
        )
        .unwrap();
        Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap())
    };
    let first = |g: &FvGeometry| {
        let f = g.mesh.patch("xmin").unwrap().faces().next().unwrap();
        g.dn[f - g.n_internal]
    };
    let size = first_cell / first(&shape(1.0));
    let g = shape(size);
    let mut u = VectorField::uniform("U", &g, [-SPEED, 0.0, 0.0]);
    let mut t = ScalarField::uniform("T", &g, 300.0);
    for p in SIDES {
        u.set_bc(&g, p, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        t.set_bc(&g, p, Box::new(FixedValue::scalar(360.0))).unwrap();
    }
    let mut s = VdSettings::new(
        gas,
        Property::Constant(MU),
        Property::Constant(MU * gas.cp / PR),
        Coupling::Simplec,
    );
    s.mode = mode;
    s.reference_pressure = 1e5;
    s.alpha_h = 1.0;
    s.component_diag_correction = true;
    s.transient = Some(TransientSettings {
        scheme: TimeScheme::ImplicitEuler,
        max_inner: 400,
        tol: 1e-11,
    });
    let control = |tol_abs, tol_rel, max_iter| SolveControl {
        tol_abs,
        tol_rel,
        max_iter,
    };
    s.momentum_solver = control(1e-13, 1e-8, 2000);
    s.pressure_solver = control(1e-14, 1e-8, 20_000);
    s.energy_solver = control(1e-14, 1e-10, 2000);
    let p = ScalarField::uniform("p", &g, if mode == DensityMode::LowMach { 0.0 } else { 1e5 });
    let mut flow = VarDensitySolver::new(g.clone(), u, p, t, s).unwrap();
    let mut model = VarDensitySst::with_walls(g.clone(), walls, 4.0, 4.0 * 1.2 / (10.0 * MU)).unwrap();
    model.k.solver = control(1e-14, 1e-10, 500);
    model.omega.solver = control(1e-14, 1e-10, 500);
    let model = Arc::new(Mutex::new(model));
    flow.closure = Some(model.clone());
    (flow, model, 0.01 * size / SPEED)
}

/// Steps of 20 that end at the largest number of passes, with a first cell centre at 1e-5 m, compressible.
fn steps_that_do_not_settle(bounded: bool) -> usize {
    let (mut flow, model, dt) = closed_box(DensityMode::Compressible, (1e-5, 200.0, 1.0), &SIDES);
    model.lock().unwrap().bounded_wall_production = bounded;
    let mut stuck = 0;
    for n in 1..=20 {
        let step = flow.advance(dt).unwrap();
        if !step.converged {
            println!(
                "E1 bounded {bounded}: step {n} ends at {:.1e} after {} passes",
                step.change, step.inner
            );
            stuck += 1;
        }
    }
    stuck
}

/// E1 and its negative control.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: 40 steps of up to 400 passes, run in release")]
fn e1_every_step_settles_with_wall_cells_below_y_plus_5() {
    let (on, off) = (steps_that_do_not_settle(true), steps_that_do_not_settle(false));
    println!("E1: {on} steps do not settle (limit 0), with the production unbounded {off} (at least 1)");
    assert_eq!(on, 0);
    assert!(off >= 1, "the case does not show the fault any more");
}

/// Friction and heat of every wall face of the box with square cells after 50 steps.
fn walls_of_the_square_box(wider: f64, walls: &[&str]) -> [Vec<f64>; 2] {
    let (mut flow, model, dt) = closed_box(DensityMode::LowMach, (2e-3, 1.0, wider), walls);
    let stuck = (0..50).filter(|_| !flow.advance(dt).unwrap().converged).count();
    println!("N2: width {wider:?}, walls {walls:?}: {stuck} of 50 steps do not settle");
    let m = model.lock().unwrap();
    let g = &flow.geom;
    let (mu_t, heat) = (
        m.mu_t_faces(),
        m.scalar_diffusivity(&vec![1.8e-5; g.mesh.n_faces()], PR, PR_T),
    );
    let (mut friction, mut flux) = (Vec::new(), Vec::new());
    for f in SIDES.iter().flat_map(|p| g.mesh.patch(p).unwrap().faces()) {
        let (i, c) = (f - g.n_internal, g.mesh.owner()[f]);
        let (v, n) = (flow.u.values[c], g.normal(f));
        let across: f64 = (0..3).map(|k| v[k] * n[k]).sum();
        friction.extend([0, 1].map(|k| (1.8e-5 + mu_t[f]) * (v[k] - across * n[k]) / g.dn[i]));
        flux.push(heat[f] * (360.0 - flow.t.values[c]) / g.dn[i]);
    }
    [friction, flux]
}

/// N2: rounding of the distances and the order of the walls do not choose the wall of a corner cell.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: 200 steps of up to 400 passes, run in release")]
fn n2_rounding_does_not_choose_the_wall_of_a_corner_cell() {
    let square = walls_of_the_square_box(1.0, &SIDES);
    let other = ["ymax", "ymin", "xmax", "xmin"];
    let mut worst: f64 = 0.0;
    for (wider, walls) in [(1.0 + 1e-12, &SIDES), (1.0 - 1e-12, &SIDES), (1.0, &other)] {
        let now = walls_of_the_square_box(wider, walls);
        for (i, name) in ["friction", "heat"].into_iter().enumerate() {
            let off = apart(&now[i], &square[i]);
            println!("N2 width {wider:?}, walls {walls:?}: {name} off by {off:.2e} (limit 1e-6)");
            worst = if off.is_nan() { f64::INFINITY } else { worst.max(off) };
        }
    }
    assert!(worst <= 1e-6, "{worst}");
}
