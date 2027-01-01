//! F-1503 (ADR 1646), first part: k-omega SST with a variable density as a library, on given density and mass flux. Rows
//! B1, B2, B4 and B5 (homogeneous turbulence that is compressed) and M1 (manufactured solution). Limits as registered; every test
//! prints its numbers before its assertion.

use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{box_2d, box_mesh, Grading};
use rcfd_turb::sst::variable_density::{CarriedScalar, GasState, VarDensitySst};
use std::f64::consts::PI;
use std::sync::Arc;

const BETA_STAR: f64 = 0.09;
const BETA_2: f64 = 0.0828;
const GAMMA_2: f64 = 0.44;
/// Final density ratio of the compressions.
const RATIO: f64 = 10.0;

/// How the gas is squeezed towards the origin, with `t_c = 1`.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Squeeze {
    /// From one side, a piston at constant speed: `rho = 1/(1 - t)`.
    OneSide,
    /// From all sides: `rho = 1/(1 - t)^3`.
    AllSides,
}

impl Squeeze {
    fn directions(self) -> usize {
        match self {
            Squeeze::OneSide => 1,
            Squeeze::AllSides => 3,
        }
    }
    fn rho(self, t: f64) -> f64 {
        (1.0 - t).powi(-(self.directions() as i32))
    }
    fn end(self) -> f64 {
        1.0 - RATIO.powf(-1.0 / self.directions() as f64)
    }
    /// Closed form without the shear part: `(k/k0, omega/omega0)` at the end.
    fn closed_form(self, omega0: f64) -> (f64, f64) {
        let i = match self {
            Squeeze::OneSide => 3.0 * (1.0 - RATIO.powf(-1.0 / 3.0)),
            Squeeze::AllSides => RATIO.powf(1.0 / 3.0) - 1.0,
        };
        let (r, a) = (RATIO.powf(2.0 / 3.0), 1.0 + BETA_2 * omega0 * i);
        (r * a.powf(-BETA_STAR / BETA_2), r / a)
    }
}

/// The model over the compression in `steps` steps on 2 x 2 x 2 cells: `(k/k0, omega/omega0)` at the end.
fn compress(how: Squeeze, omega0: f64, steps: usize, scheme: TimeScheme, shear: bool) -> (f64, f64) {
    let mesh = box_mesh([2; 3], [1.0; 3], [Grading::Uniform; 3]).unwrap();
    let g = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let n = g.n_cells();
    let faces = g.mesh.n_faces();
    let mut model = VarDensitySst::new(g.clone(), vec![f64::INFINITY; n], 1.0, omega0).unwrap();
    model.shear_production = shear;
    for s in [&mut model.k, &mut model.omega] {
        s.solver = SolveControl {
            tol_abs: 1e-13,
            tol_rel: 1e-8,
            max_iter: 500,
        };
    }
    let dt = how.end() / steps as f64;
    for step in 0..steps {
        let (t_old, t) = (step as f64 * dt, (step + 1) as f64 * dt);
        let velocity = |x: [f64; 3]| [0, 1, 2].map(|i| if i < how.directions() { -x[i] / (1.0 - t) } else { 0.0 });
        let mut u = VectorField::from_fn("U", &g, velocity);
        for p in g.mesh.patches() {
            let v = p.faces().map(|f| velocity(g.mesh.face_centres()[f])).collect();
            u.set_bc(&g, &p.name, Box::new(FixedValue(Profile::PerFace(v))))
                .unwrap();
        }
        let rho = how.rho(t);
        let flux: Vec<f64> = (0..faces)
            .map(|f| {
                let (v, s) = (velocity(g.mesh.face_centres()[f]), g.mesh.face_area_vectors()[f]);
                rho * (v[0] * s[0] + v[1] * s[1] + v[2] * s[2])
            })
            .collect();
        let gas = GasState {
            rho: &vec![rho; n],
            rho_face: &vec![rho; faces],
            mu: &vec![1e-3; n],
            mu_face: &vec![1e-3; faces],
            u: &u,
            mass_flux: &flux,
        };
        model.begin_step(dt, scheme, &vec![how.rho(t_old); n]).unwrap();
        let settled = (0..200).any(|_| model.update(&gas) < 1e-12);
        assert!(settled, "step {step} did not settle");
    }
    let ends = |v: &[f64]| {
        let (lo, hi) = v.iter().fold((f64::MAX, 0.0f64), |(a, b), &x| (a.min(x), b.max(x)));
        assert!((hi - lo) / hi <= 1e-9, "not uniform: {lo} {hi}");
        v[0]
    };
    (ends(&model.k.field.values), ends(&model.omega.field.values) / omega0)
}

fn off(got: (f64, f64), want: (f64, f64)) -> f64 {
    (got.0 / want.0 - 1.0).abs().max((got.1 / want.1 - 1.0).abs())
}

/// B1. From all sides the shear part is on and has to come out as zero.
#[test]
fn b1_compressed_turbulence_follows_the_closed_form() {
    let mut worst: f64 = 0.0;
    for how in [Squeeze::AllSides, Squeeze::OneSide] {
        for omega0 in [1.0, 10.0, 100.0] {
            let got = compress(how, omega0, 800, TimeScheme::Bdf2, how == Squeeze::AllSides);
            let want = how.closed_form(omega0);
            let e = off(got, want);
            println!("B1 {how:?} omega0 {omega0}: k, omega {got:?}, closed form {want:?}, off by {e:.2e}");
            worst = worst.max(e);
        }
    }
    println!("B1 worst {worst:.2e}, limit 1e-3");
    assert!(worst <= 1e-3, "{worst}");
}

/// B2.
#[test]
fn b2_compressed_turbulence_has_the_order_of_the_time_scheme() {
    let mut missed = Vec::new();
    for (scheme, least) in [(TimeScheme::Bdf2, 1.5), (TimeScheme::ImplicitEuler, 0.5)] {
        for how in [Squeeze::AllSides, Squeeze::OneSide] {
            for omega0 in [1.0, 10.0] {
                let want = how.closed_form(omega0);
                let e: Vec<[f64; 2]> = [100, 200, 400, 800]
                    .iter()
                    .map(|&n| compress(how, omega0, n, scheme, how == Squeeze::AllSides))
                    .map(|got| [(got.0 / want.0 - 1.0).abs(), (got.1 / want.1 - 1.0).abs()])
                    .collect();
                for (i, name) in ["k", "omega"].iter().enumerate() {
                    let p: Vec<f64> = e.windows(2).map(|w| (w[0][i] / w[1][i]).log2()).collect();
                    println!("B2 {scheme:?} {how:?} omega0 {omega0} {name}: orders {p:.2?}, limit {least}");
                    if p.iter().any(|&p| p.is_nan() || p < least) {
                        missed.push(format!("{scheme:?} {how:?} {omega0} {name} {p:?}"));
                    }
                }
            }
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

/// The equations of row B5 by the classical Runge-Kutta method: `(k/k0, omega/omega0)` at the end.
fn one_sided_with_shear(omega0: f64, steps: usize) -> (f64, f64) {
    let rate = |t: f64, [k, w]: [f64; 2]| {
        let d = -1.0 / (1.0 - t);
        let q = (4.0 / 3.0 * d * d).min(10.0 * BETA_STAR * w * w);
        [
            k * (-2.0 / 3.0 * d - BETA_STAR * w + q / w),
            -2.0 / 3.0 * d * w - BETA_2 * w * w + GAMMA_2 * q,
        ]
    };
    let h = Squeeze::OneSide.end() / steps as f64;
    let mut y = [1.0, omega0];
    for i in 0..steps {
        let t = i as f64 * h;
        let at = |s: f64, r: [f64; 2]| [y[0] + s * r[0], y[1] + s * r[1]];
        let a = rate(t, y);
        let b = rate(t + 0.5 * h, at(0.5 * h, a));
        let c = rate(t + 0.5 * h, at(0.5 * h, b));
        let d = rate(t + h, at(h, c));
        y = [0, 1].map(|j| y[j] + h / 6.0 * (a[j] + 2.0 * b[j] + 2.0 * c[j] + d[j]));
    }
    (y[0], y[1] / omega0)
}

/// B5 (amendment 1).
#[test]
fn b5_one_sided_compression_with_the_shear_part_follows_its_equations() {
    let mut worst: f64 = 0.0;
    for omega0 in [1.0, 10.0, 100.0] {
        let want = one_sided_with_shear(omega0, 80_000);
        let own = off(one_sided_with_shear(omega0, 40_000), want);
        assert!(own <= 1e-10, "the reference is not settled: {own}");
        let got = compress(Squeeze::OneSide, omega0, 1600, TimeScheme::Bdf2, true);
        let without = Squeeze::OneSide.closed_form(omega0);
        let e = off(got, want);
        println!(
            "B5 omega0 {omega0}: k, omega {got:?}, equations {want:?}, off by {e:.2e} (without shear {without:?})"
        );
        worst = worst.max(e);
    }
    println!("B5 worst {worst:.2e}, limit 1e-3");
    assert!(worst <= 1e-3, "{worst}");
}

/// B4, reported: k after a sudden compression from one side over the linear theory of ADR 1646, section "Left out".
#[test]
fn b4_sudden_one_sided_compression_beside_the_linear_theory() {
    let q = (RATIO * RATIO - 1.0).sqrt();
    let linear = 0.5 * (1.0 + RATIO * RATIO * q.atan() / q);
    let k = compress(Squeeze::OneSide, 0.01, 1600, TimeScheme::Bdf2, true).0;
    println!(
        "B4 k/k0 {k:.4}, linear theory {linear:.4}, ratio {:.4} (reported)",
        k / linear
    );
    assert!(k.is_finite() && (linear - 7.89).abs() < 0.01, "{k} {linear}");
}

#[test]
fn a_time_scheme_without_a_variable_density_form_is_refused() {
    let mesh = box_mesh([2; 3], [1.0; 3], [Grading::Uniform; 3]).unwrap();
    let g = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut m = VarDensitySst::new(g, vec![1.0; 8], 1.0, 1.0).unwrap();
    let e = m.begin_step(0.1, TimeScheme::CrankNicolson, &[1.0; 8]).unwrap_err();
    assert!(e.to_string().contains("solver.time_scheme"), "{e}");
}

// ---- M1: the manufactured solution on the unit square -------------------------------------------------------------------

type P2 = [f64; 2];
const PR: f64 = 0.71;
const PR_T: f64 = 0.9;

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

/// Density, between 1 and 2.
fn rho(x: P2) -> f64 {
    1.5 + 0.5 * (PI * x[0]).sin() * (PI * x[1]).cos()
}
/// Stream function of the mass flux.
fn psi(x: P2) -> f64 {
    x[1] + 0.1 * (PI * x[0]).sin() * (PI * x[1]).sin()
}
fn vel(x: P2, i: usize) -> f64 {
    if i == 0 {
        d(&psi, x, 1) / rho(x)
    } else {
        -d(&psi, x, 0) / rho(x)
    }
}
fn k(x: P2) -> f64 {
    1.0 + 0.2 * (PI * x[0]).cos() * (PI * x[1]).sin()
}
fn w(x: P2) -> f64 {
    8.0 + (PI * (x[0] + 0.5 * x[1])).sin()
}
fn temp(x: P2) -> f64 {
    1.0 + 0.3 * (PI * x[0]).sin() * (PI * x[1]).sin()
}
fn mu(x: P2) -> f64 {
    0.01 * (1.0 + 0.3 * (temp(x) - 1.0))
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
/// The three candidates of the argument of F1, and that of F2.
fn arguments(x: P2) -> [f64; 3] {
    let (kx, wx, l) = (k(x), w(x), dist(x));
    [
        kx.sqrt() / (BETA_STAR * wx * l),
        500.0 * mu(x) / (rho(x) * l * l * wx),
        4.0 * 0.856 * kx / (cross(x).max(1e-10) * l * l),
    ]
}
/// F1 on the branch the test asserts.
fn f1(x: P2) -> f64 {
    arguments(x)[0].powi(4).tanh()
}
fn mix(x: P2, a: f64, b: f64) -> f64 {
    f1(x) * a + (1.0 - f1(x)) * b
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
fn source_k(x: P2) -> f64 {
    let gamma = |y: P2| mu(y) + mix(y, 0.85, 1.0) * mu_t(y);
    transport(&k, &gamma, x) - mu_t(x) * strain_squared(x)
        + 2.0 / 3.0 * rho(x) * k(x) * dilatation(x)
        + BETA_STAR * rho(x) * k(x) * w(x)
}
fn source_w(x: P2) -> f64 {
    let gamma = |y: P2| mu(y) + mix(y, 0.5, 0.856) * mu_t(y);
    transport(&w, &gamma, x) - mix(x, 5.0 / 9.0, GAMMA_2) * rho(x) * strain_squared(x)
        + 2.0 / 3.0 * rho(x) * w(x) * dilatation(x)
        + mix(x, 0.075, BETA_2) * rho(x) * w(x) * w(x)
        - (1.0 - f1(x)) * rho(x) * cross(x)
}
fn source_t(x: P2) -> f64 {
    transport(&temp, &|y| mu(y) / PR + mu_t(y) / PR_T, x)
}

/// Root mean square errors of k, omega and T over their mean values on `n` by `n` cells, and whether the sweeps settled by the
/// rule of ADR 1646: the last ten changes of every field below 1e-9 of its largest value, within 20000 sweeps.
fn manufactured(n: usize) -> ([f64; 3], bool) {
    let g = Arc::new(FvGeometry::new(Arc::new(box_2d(n, n, 1.0, 1.0, false, false).unwrap())).unwrap());
    let h = 1.0 / n as f64;
    let xy = |p: &[f64; 3]| [p[0], p[1]];
    let cells: Vec<P2> = g.mesh.cell_centres().iter().map(xy).collect();
    let faces: Vec<P2> = g.mesh.face_centres().iter().map(xy).collect();
    let on = |f: &dyn Fn(P2) -> f64, x: &[P2]| -> Vec<f64> { x.iter().map(|&x| f(x)).collect() };
    let sides = ["xmin", "xmax", "ymin", "ymax"];
    let side = |name: &str| g.mesh.patch(name).unwrap().faces();
    let scalar = |name: &str, f: &dyn Fn(P2) -> f64, start: f64| {
        let mut s = ScalarField::uniform(name, &g, start);
        for p in sides {
            let v = side(p).map(|i| [f(faces[i]), 0.0, 0.0]).collect();
            s.set_bc(&g, p, Box::new(FixedValue(Profile::PerFace(v)))).unwrap();
        }
        s
    };
    let mut u = VectorField::from_fn("U", &g, |p| [vel([p[0], p[1]], 0), vel([p[0], p[1]], 1), 0.0]);
    for p in sides {
        let v = side(p).map(|i| [vel(faces[i], 0), vel(faces[i], 1), 0.0]).collect();
        u.set_bc(&g, p, Box::new(FixedValue(Profile::PerFace(v)))).unwrap();
    }
    // the exact mass flux of every face: the difference of the stream function between its ends
    let flux: Vec<f64> = faces
        .iter()
        .zip(g.mesh.face_area_vectors())
        .map(|(x, s)| {
            let across = |i: usize| {
                let (mut a, mut b) = (*x, *x);
                a[i] += 0.5 * h;
                b[i] -= 0.5 * h;
                (psi(a) - psi(b)) / h
            };
            if s[0] != 0.0 {
                s[0] * across(1)
            } else if s[1] != 0.0 {
                -s[1] * across(0)
            } else {
                0.0
            }
        })
        .collect();
    let (rho_c, rho_f, mu_c, mu_f) = (on(&rho, &cells), on(&rho, &faces), on(&mu, &cells), on(&mu, &faces));
    let gas = GasState {
        rho: &rho_c,
        rho_face: &rho_f,
        mu: &mu_c,
        mu_face: &mu_f,
        u: &u,
        mass_flux: &flux,
    };
    let mut model = VarDensitySst::new(g.clone(), on(&dist, &cells), 1.0, 8.0).unwrap();
    model.k.field = scalar("k", &k, 1.0);
    model.omega.field = scalar("omega", &w, 8.0);
    let mut t = CarriedScalar::new(scalar("T", &temp, 1.0));
    model.k.source = Some(on(&source_k, &cells));
    model.omega.source = Some(on(&source_w, &cells));
    t.source = Some(on(&source_t, &cells));
    model.relax_mu_t = 0.9;
    for s in [&mut model.k, &mut model.omega, &mut t] {
        s.convection = ConvScheme::LinearUpwind;
        s.relax = 0.9;
    }
    let (mut quiet, mut sweeps, mut change) = (0, 0, [f64::NAN; 3]);
    while quiet < 10 && sweeps < 20_000 {
        let old = [&model.k, &model.omega, &t].map(|s| s.field.values.clone());
        model.update(&gas);
        let gamma = model.scalar_diffusivity(&mu_f, PR, PR_T);
        t.sweep(&g, &flux, &gamma, |_| 0.0, |_| 0.0, 0.0);
        let new = [&model.k, &model.omega, &t].map(|s| &s.field.values);
        change = [0, 1, 2].map(|i| {
            let largest = new[i].iter().fold(0.0f64, |a, x| a.max(x.abs()));
            let step = new[i]
                .iter()
                .zip(&old[i])
                .fold(0.0f64, |a, (x, y)| a.max((x - y).abs()));
            step / largest
        });
        quiet = if change.iter().all(|&c| c < 1e-9) { quiet + 1 } else { 0 };
        sweeps += 1;
    }
    let error = |s: &CarriedScalar, f: &dyn Fn(P2) -> f64, scale: f64| {
        let sum: f64 = s
            .field
            .values
            .iter()
            .zip(&cells)
            .map(|(v, &x)| (v - f(x)).powi(2))
            .sum();
        (sum / cells.len() as f64).sqrt() / scale
    };
    let e = [
        error(&model.k, &k, 1.0),
        error(&model.omega, &w, 8.0),
        error(&t, &temp, 1.0),
    ];
    println!("M1 {n}: {sweeps} sweeps, last change of k, omega, T {change:?}, errors {e:?}");
    (e, quiet == 10)
}

/// The solution stays on one branch of every `min` and `max` of the model, and away from it.
#[test]
fn m1_the_manufactured_solution_stays_on_one_branch() {
    let (mut lo, mut hi) = (f64::MAX, 0.0f64);
    let (mut div_lo, mut div_hi) = (0.0f64, 0.0f64);
    for i in 0..=40 {
        for j in 0..=40 {
            let x = [i as f64 / 40.0, j as f64 / 40.0];
            let [a, b, c] = arguments(x);
            assert!(a > 1.1 * b && a < 0.9 * c, "{x:?}: F1 arguments {a} {b} {c}");
            let s = strain_squared(x);
            assert!(s > 0.0 && 0.31 * w(x) > 1.1 * s.sqrt(), "{x:?}: strain {s}");
            assert!(s < 0.5 * 10.0 * BETA_STAR * w(x) * w(x), "{x:?}: limited");
            (lo, hi) = (lo.min(f1(x)), hi.max(f1(x)));
            (div_lo, div_hi) = (div_lo.min(dilatation(x)), div_hi.max(dilatation(x)));
        }
    }
    println!("M1: F1 from {lo:.2} to {hi:.2}, div u from {div_lo:.2} to {div_hi:.2}");
    assert!(lo > 0.05 && hi < 0.95 && hi - lo > 0.2, "{lo} {hi}");
    assert!(div_lo < -0.1 && div_hi > 0.1, "both signs of div u");
}

/// M1.
#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: four meshes up to 160 by 160, run in release")]
fn m1_manufactured_solution_with_variable_density_is_second_order() {
    let (e, settled): (Vec<[f64; 3]>, Vec<bool>) = [20, 40, 80, 160].iter().map(|&n| manufactured(n)).unzip();
    let orders: Vec<[f64; 3]> = e
        .windows(2)
        .map(|p| [0, 1, 2].map(|i| (p[0][i] / p[1][i]).log2()))
        .collect();
    println!("M1 orders of k, omega, T {orders:.2?}, limit 1.5 for the last; settled {settled:?}");
    assert!(settled.iter().all(|&s| s), "not settled: {settled:?}");
    assert!(orders[2].iter().all(|&p| p >= 1.5), "{orders:?}");
}
