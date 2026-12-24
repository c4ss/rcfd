//! F-1280 (ADR 1481): near-wall treatments of the k-epsilon family: the law of the non-equilibrium wall function (N1 to N3) and
//! the smooth flat plate against Prandtl-Schlichting (P1 to P3, P5, P7, N4; heavy, `--ignored`, release). P4 and P6 are the
//! existing tests `c2_kepsilon_scalable_y1` and `c3_rough_plate_kepsilon` of `near_wall_catalogue.rs`.

use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::simple::{Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, Symmetry, VectorField, ZeroGradient};
use rcfd_mesh::gen::{box_2d_graded, Grading};
use rcfd_mesh::layers::{first_cell_height_from_y_plus, flat_plate_u_tau};
use rcfd_turb::kepsilon::{non_equilibrium_wall_cell, wall_cell_sources, WallEpsilonRows, WallFunction, WallTreatment};
use rcfd_turb::wall::WallConstants;
use rcfd_turb::{KEpsilon, KEpsilonVariant};
use std::sync::{Arc, OnceLock};

const NU: f64 = 2.0e-7;
/// Free stream of ADR 0015 C2: k and epsilon.
const ADR_0015: (f64, f64) = (1.5e-4, 1.0e-3);

fn first_cell(y_plus: f64) -> f64 {
    first_cell_height_from_y_plus(y_plus, flat_plate_u_tau(1.0, NU, 2.0), NU)
}

/// Free stream of set-up T (ADR 1481 D4): `y* = y*_lam` in the first cell, viscosity ratio 10. `y_p` is its centre.
fn tripped(y_p: f64) -> (f64, f64) {
    let wc = WallConstants::default();
    let k = (wc.y_plus_lam() * NU / (wc.cmu.powf(0.25) * y_p)).powi(2);
    (k, wc.cmu * k * k / (10.0 * NU))
}

struct Plate {
    /// `(x0, x1, tau_w, first-cell y+)` of the wall faces along the plate.
    faces: Vec<[f64; 4]>,
    iterations: usize,
    converged: bool,
}

impl Plate {
    fn cf_avg(&self, l: f64) -> f64 {
        let on = self.faces.iter().filter(|f| f[0] < l);
        2.0 / l * on.map(|f| f[2] * (f[1].min(l) - f[0])).sum::<f64>()
    }
}

fn run(wf: WallFunction, rows: WallEpsilonRows, y_plus: f64, trip: bool) -> Plate {
    let (layers, ny) = if y_plus > 10.0 { (40, 60) } else { (70, 110) };
    let wall = Grading::WallLayers {
        first: first_cell(y_plus),
        growth: 1.1,
        layers,
        both: false,
    };
    let mesh = box_2d_graded(140, ny, 2.0, 1.0, [Grading::Expansion(8.0), wall], false, false).unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let plate: Vec<usize> = geom.mesh.patch("ymin").unwrap().faces().collect();
    let (k, eps) = if trip {
        tripped(geom.dn[plate[0] - geom.n_internal])
    } else {
        ADR_0015
    };
    let mut u = VectorField::uniform("U", &geom, [1.0, 0.0, 0.0]);
    u.set_bc(&geom, "xmin", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
        .unwrap();
    u.set_bc(&geom, "ymin", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    u.set_bc(&geom, "ymax", Box::new(Symmetry)).unwrap();
    u.set_bc(&geom, "xmax", Box::new(ZeroGradient)).unwrap();
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut st = SimpleSettings::new(NU, Coupling::Simplec);
    st.alpha_u = 0.8;
    st.convection = ConvScheme::LinearUpwind;
    let mut flow = SimpleSolver::new(geom.clone(), u, p, st);
    let mut m = KEpsilon::new(KEpsilonVariant::Standard, geom.clone(), NU, &["ymin"], k, eps).unwrap();
    m.relax_turb = 0.6;
    m.wall_function = wf;
    m.wall_epsilon_rows = rows;
    m.k.set_bc(&geom, "xmin", Box::new(FixedValue::scalar(k))).unwrap();
    m.eps.set_bc(&geom, "xmin", Box::new(FixedValue::scalar(eps))).unwrap();
    let (mut iterations, mut converged) = (0, false);
    while iterations < 8000 && !converged {
        if wf == WallFunction::NonEquilibrium {
            m.set_wall_driving(&flow.p, None);
        }
        let change = m.update(&flow.u, &flow.phi);
        flow.nu_face = Some(m.nu_face());
        let info = flow.iterate();
        assert!(info.res_u.is_finite(), "{wf:?} diverged at iteration {iterations}");
        iterations += 1;
        converged = iterations > 200 && info.max_du < 1e-9 && change < 1e-6;
    }
    let pts = geom.mesh.points();
    let mut faces: Vec<[f64; 4]> = m
        .wall_nut
        .iter()
        .map(|&(f, nut)| {
            let (c, y) = (geom.mesh.owner()[f], geom.dn[f - geom.n_internal]);
            let tau = (NU + nut) * flow.u.values[c][0] / y;
            let x = geom.mesh.face_points(f).iter().map(|&i| pts[i][0]);
            let (lo, hi) = x.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
            [lo, hi, tau, tau.abs().sqrt() * y / NU]
        })
        .collect();
    faces.sort_by(|a, b| a[0].total_cmp(&b[0]));
    Plate {
        faces,
        iterations,
        converged,
    }
}

/// Prints the run and returns its deviations from Prandtl-Schlichting over L = 1 and 2.
fn deviations(tag: &str, p: &Plate, y_plus: f64) -> [f64; 2] {
    let window = if y_plus > 10.0 { 20.0..=60.0 } else { 0.3..=2.0 };
    for f in p.faces.iter().filter(|f| 0.5 * (f[0] + f[1]) >= 0.5) {
        assert!(window.contains(&f[3]), "{tag}: y+ {} outside {window:?}", f[3]);
    }
    let d = [1.0, 2.0].map(|l: f64| p.cf_avg(l) / (0.455 / (5.0e6 * l).log10().powf(2.58)) - 1.0);
    println!(
        "{tag}: {:+.2} % (L = 1), {:+.2} % (L = 2); {} iterations, converged {}",
        100.0 * d[0],
        100.0 * d[1],
        p.iterations,
        p.converged
    );
    d
}

fn check(tag: &str, p: &Plate, y_plus: f64) {
    let d = deviations(tag, p, y_plus);
    assert!(p.converged, "{tag}: not converged");
    assert!(d.iter().all(|d| d.abs() <= 0.05), "{tag}: {d:?}");
}

fn standard_t() -> &'static Plate {
    static P: OnceLock<Plate> = OnceLock::new();
    P.get_or_init(|| run(WallFunction::Standard, WallEpsilonRows::Penalty, 30.0, true))
}

fn non_equilibrium_t() -> &'static Plate {
    static P: OnceLock<Plate> = OnceLock::new();
    P.get_or_init(|| run(WallFunction::NonEquilibrium, WallEpsilonRows::Penalty, 30.0, true))
}

#[test]
#[ignore = "heavy: flat plate, release"]
fn p1_standard_on_the_tripped_plate() {
    check("P1 standard, y+ 30, T", standard_t(), 30.0);
}

#[test]
#[ignore = "heavy: two flat plates, release"]
fn p2_scalable_on_both_plates() {
    for (tag, trip) in [("P2 scalable, y+ 30, T", true), ("P2 scalable, y+ 30, ADR 0015", false)] {
        check(
            tag,
            &run(WallFunction::Scalable, WallEpsilonRows::Penalty, 30.0, trip),
            30.0,
        );
    }
}

#[test]
#[ignore = "heavy: flat plate, release"]
fn p3_non_equilibrium_on_the_tripped_plate() {
    check("P3 non-equilibrium, y+ 30, T", non_equilibrium_t(), 30.0);
}

#[test]
#[ignore = "heavy: wall-resolved flat plate, minutes, release"]
fn p5_enhanced_with_exact_rows() {
    let p = run(WallFunction::Enhanced, WallEpsilonRows::Exact, 1.0, false);
    check("P5 enhanced, y+ 1, ADR 0015", &p, 1.0);
}

/// A record without a limit: the untripped plate, where the wall cells of the first 3 cm stay below the log layer.
#[test]
#[ignore = "heavy: two flat plates, release"]
fn p7_record_of_the_untripped_plate() {
    for wf in [WallFunction::Standard, WallFunction::NonEquilibrium] {
        let p = run(wf, WallEpsilonRows::Penalty, 30.0, false);
        deviations(&format!("P7 {wf:?}, y+ 30, ADR 0015"), &p, 30.0);
    }
}

#[test]
#[ignore = "heavy: two flat plates, release"]
fn n4_attached_flow_limit_is_the_standard_function() {
    for l in [1.0, 2.0] {
        let d = non_equilibrium_t().cf_avg(l) / standard_t().cf_avg(l) - 1.0;
        println!("N4 L = {l}: non-equilibrium against standard {:+.4} %", 100.0 * d);
        assert!(d.abs() <= 0.01, "L {l}: {d}");
    }
}

const TREATMENTS: [WallTreatment; 3] = [
    WallTreatment::Smooth,
    WallTreatment::Switch,
    WallTreatment::Hysteresis { band: 0.1 },
];

/// `k` that gives `y*` at distance `y`.
fn k_of(wc: &WallConstants, nu: f64, y: f64, y_star: f64) -> f64 {
    (y_star * nu / (wc.cmu.powf(0.25) * y)).powi(2)
}

#[test]
fn n1_without_a_pressure_gradient_it_is_the_standard_function() {
    let (wc, nu, y, u) = (WallConstants::default(), 1e-5, 2e-3, 3.0);
    for i in 0..=60 {
        let k = k_of(&wc, nu, y, 10f64.powf(i as f64 / 20.0));
        let tau = wc.pressure_layer(nu, k, y, u, 0.0);
        assert_eq!(tau.tau_w, (nu + wc.nut_wall_from_k(nu, k, y)) * u / y);
        assert_eq!(tau.extra_production, 0.0);
        for t in TREATMENTS {
            let (mut a, mut b) = (false, false);
            assert_eq!(
                non_equilibrium_wall_cell(t, &mut a, &wc, nu, k, y, u, 0.0),
                wall_cell_sources(t, &mut b, &wc, nu, k, y, u)
            );
        }
    }
}

/// Composite Simpson rule on `n` (even) intervals.
fn simpson(a: f64, b: f64, n: usize, f: impl Fn(f64) -> f64) -> f64 {
    let h = (b - a) / n as f64;
    let inner = (1..n).map(|i| f(a + h * i as f64) * if i % 2 == 1 { 4.0 } else { 2.0 });
    h / 3.0 * (f(a) + f(b) + inner.sum::<f64>())
}

#[test]
fn n2_closed_form_against_integration_of_the_two_zones() {
    let (wc, nu, y) = (WallConstants::default(), 1e-5, 2e-3);
    let mut worst = [0.0f64; 2];
    for y_star in [12.0, 20.0, 35.0, 100.0, 500.0] {
        let k = k_of(&wc, nu, y, y_star);
        let us = wc.cmu.powf(0.25) * k.sqrt();
        let y_v = wc.y_plus_lam() * nu / us;
        for tau_w in [0.7 * us * us, us * us, 1.4 * us * us] {
            for s in [-0.3, -0.05, 0.05, 0.3] {
                let p = s * tau_w / y;
                let tau = |y: f64| tau_w + p * y;
                // integrated in ln y above the sublayer
                let above =
                    |f: &dyn Fn(f64) -> f64, to: f64| simpson(y_v.ln(), to.ln(), 4000, |l| l.exp() * f(l.exp()));
                let u = simpson(0.0, y_v, 100, |y| tau(y) / nu) + above(&|y| tau(y) / (wc.kappa * us * y), y);
                let g = above(&|y| (tau(y).powi(2) - tau_w * tau_w) / (wc.kappa * us * y), 2.0 * y) / (2.0 * y);
                let layer = wc.pressure_layer(nu, k, y, u, p);
                worst[0] = worst[0].max((layer.tau_w / tau_w - 1.0).abs());
                worst[1] = worst[1].max((layer.extra_production / g - 1.0).abs());
                // the whole production: the standard one at tau_w and the added part
                let mut log = true;
                let (total, _) = non_equilibrium_wall_cell(WallTreatment::Switch, &mut log, &wc, nu, k, y, u, p);
                let want = tau_w * us / (wc.kappa * y) + g;
                worst[1] = worst[1].max((total / want - 1.0).abs());
            }
        }
    }
    println!("N2: wall shear {:.1e}, production {:.1e}", worst[0], worst[1]);
    assert!(worst.iter().all(|w| *w <= 1e-8), "{worst:?}");
}

#[test]
fn n3_signs_and_safeguards() {
    let (wc, nu, y, u) = (WallConstants::default(), 1e-5, 2e-3, 3.0);
    for y_star in [1.0, 5.0, 11.0, 12.0, 30.0, 300.0] {
        let k = k_of(&wc, nu, y, y_star);
        let tau = |p: f64| wc.pressure_layer(nu, k, y, u, p).tau_w;
        let std = tau(0.0);
        assert!(tau(1.0) < std && tau(-1.0) > std, "y* {y_star}");
        for p in [1e2, 1e6, 1e12, -1e2, -1e6, -1e12] {
            let t = tau(p);
            assert!(
                t >= 0.05 * nu * u / y * (1.0 - 1e-12) && t <= 2.0 * std * (1.0 + 1e-12),
                "y* {y_star}, P {p}: {t}"
            );
            for w in TREATMENTS {
                let (g, e) = non_equilibrium_wall_cell(w, &mut false, &wc, nu, k, y, u, p);
                assert!(g >= 0.0 && g.is_finite() && e.is_finite());
            }
        }
        for (k, u) in [(0.0, u), (k, 0.0), (0.0, 0.0)] {
            let (g, e) = non_equilibrium_wall_cell(WallTreatment::Smooth, &mut false, &wc, nu, k, y, u, 1.0);
            assert!(g.is_finite() && e.is_finite() && wc.pressure_layer(nu, k, y, u, 1.0).tau_w.is_finite());
        }
    }
}

/// Beside the registered rows: a body acceleration drives the wall layer as the opposite pressure gradient does.
#[test]
fn a_body_acceleration_acts_as_the_opposite_pressure_gradient() {
    let mesh = box_2d_graded(8, 8, 1.0, 1.0, [Grading::Uniform, Grading::Uniform], false, false).unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let u = VectorField::uniform("U", &geom, [1.0, 0.0, 0.0]);
    let phi = vec![0.0; geom.mesh.n_faces()];
    let nu_face = |slope: f64, body: f64| {
        let mut m = KEpsilon::new(KEpsilonVariant::Standard, geom.clone(), 1e-4, &["ymin"], 1e-2, 1e-2).unwrap();
        m.wall_function = WallFunction::NonEquilibrium;
        let mut p = ScalarField::uniform("p", &geom, 0.0);
        for (p, x) in p.values.iter_mut().zip(geom.mesh.cell_centres()) {
            *p = slope * x[0];
        }
        // the end values, so that the gradient is exact in every cell
        p.set_bc(&geom, "xmin", Box::new(FixedValue::scalar(0.0))).unwrap();
        p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(slope))).unwrap();
        m.set_wall_driving(&p, Some(&vec![[body, 0.0, 0.0]; geom.n_cells()]));
        m.update(&u, &phi);
        let f = geom.mesh.patch("ymin").unwrap().faces().nth(4).unwrap();
        m.nu_face()[f]
    };
    let (p, b, none) = (nu_face(-0.5, 0.0), nu_face(0.0, 0.5), nu_face(0.0, 0.0));
    assert!((p / b - 1.0).abs() < 1e-10 && b > 1.01 * none, "{p} {b} {none}");
}
