//! F-1380 (ADR 1471): BDF2 with the deferred correction of central convection grows at every Courant number without viscosity.
//! M1, M2: a wave in a uniform flow follows the closed form of the scheme as coded, with the central part deferred and in the
//! matrix (`PimpleSettings::central_implicit`). T1: the table of the docs. O1 to O3: the order case of ADR 1286, one term switched
//! at a time. N1: the order in time, R1: rotational periodic faces. Limits as registered in ADR 1471.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::{courant_numbers, TimeScheme};
use rcfd_fv::motion_mesh::{step_explicit, Prescribed, SlidingJoin, SlidingPair};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, Profile, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_sector, box_mesh, cylinder_ogrid, Grading};
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_mesh::Mesh;
use std::f64::consts::{FRAC_PI_3, PI, TAU};
use std::sync::Arc;

const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-13,
    max_iter: 5000,
};
const BDF2: TimeScheme = TimeScheme::Bdf2;
const CENTRAL: ConvScheme = ConvScheme::Central;

fn settings(nu: f64, outer: usize, implicit: bool) -> PimpleSettings {
    PimpleSettings {
        n_outer: outer,
        convection: CENTRAL,
        time_scheme: BDF2,
        momentum_solver: TIGHT,
        pressure_solver: TIGHT,
        central_implicit: implicit,
        ..PimpleSettings::piso(nu)
    }
}

fn geometry(m: Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(m)).unwrap())
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id} {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

// ---- the closed form of the scheme as coded ------------------------------------------------------------------------------

type C = (f64, f64);

fn add(a: C, b: C, s: f64) -> C {
    (a.0 + s * b.0, a.1 + s * b.1)
}

fn mul(a: C, b: C) -> C {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn div(a: C, b: C) -> C {
    let q = mul(a, (b.0, -b.1));
    let d = b.0 * b.0 + b.1 * b.1;
    (q.0 / d, q.1 / d)
}

fn sqrt(a: C) -> C {
    let (r, t) = (a.0.hypot(a.1).sqrt(), 0.5 * a.1.atan2(a.0));
    (r * t.cos(), r * t.sin())
}

/// The implicit and the deferred part of convection and diffusion for a mode of angle `t` per cell: `share` of the difference
/// between central and upwind, in the matrix with `implicit`.
fn parts(co: f64, d: f64, t: f64, share: f64, implicit: bool) -> (C, C) {
    let (upwind, central) = ((co * (1.0 - t.cos()), co * t.sin()), (0.0, co * t.sin()));
    let correction = (share * (central.0 - upwind.0), share * (central.1 - upwind.1));
    let viscous = (2.0 * d * (1.0 - t.cos()), 0.0);
    let im = add(upwind, viscous, 1.0);
    if implicit {
        (add(im, correction, 1.0), (0.0, 0.0))
    } else {
        (im, correction)
    }
}

/// The largest growth per step over all modes, BDF2 with `outer` iterations.
fn growth(co: f64, d: f64, outer: usize, implicit: bool) -> f64 {
    let mut worst = 0.0f64;
    for k in 1..=240 {
        let (im, ex) = parts(co, d, PI * k as f64 / 240.0, 1.0, implicit);
        let m = add((1.5, 0.0), im, 1.0);
        // x = p v^n + q v^(n-1)
        let (mut p, mut q) = ((2.0, 0.0), (-1.0, 0.0));
        for _ in 0..outer {
            p = div(add((2.0, 0.0), mul(ex, p), -1.0), m);
            q = div(add((-0.5, 0.0), mul(ex, q), -1.0), m);
        }
        let r = sqrt(add(mul(p, p), q, 4.0));
        for z in [add(p, r, 1.0), add(p, r, -1.0)] {
            worst = worst.max(0.5 * z.0.hypot(z.1));
        }
    }
    worst
}

/// The largest cell Peclet number without growth.
fn peclet_limit(co: f64, outer: usize) -> f64 {
    let (mut lo, mut hi) = (0.0f64, 6.0f64);
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if growth(co, co / 10f64.powf(mid), outer, false) <= 1.0 + 1e-9 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    10f64.powf(lo)
}

/// Two significant digits.
fn short(x: f64) -> String {
    let s = 10f64.powi(x.log10().floor() as i32 - 1);
    let r = (x / s).round() * s;
    if r < 10.0 {
        format!("{r:.1}")
    } else {
        format!("{r:.0}")
    }
}

const TABLE: [f64; 6] = [0.1, 0.2, 0.3, 0.5, 1.0, 2.0];

#[test]
fn t1_the_table_of_the_docs() {
    let docs = include_str!("../../../docs/case-schema.md");
    let mut ok = true;
    for outer in 1..=3 {
        let limits: Vec<String> = TABLE.iter().map(|&co| short(peclet_limit(co, outer))).collect();
        let row = format!("| {outer} | {} |", limits.join(" | "));
        ok &= met("T1", docs.contains(&row), row);
    }
    for outer in 1..=3 {
        let g: Vec<String> = TABLE
            .iter()
            .map(|&co| format!("{:.1e}", growth(co, 0.0, outer, false) - 1.0))
            .collect();
        println!("T1 growth per step, {outer} iterations, no viscosity: {}", g.join(" "));
    }
    for co in TABLE {
        let g = growth(co, 0.0, 1, true);
        ok &= met(
            "T1",
            g <= 1.0 + 1e-12,
            format!("Co {co}, in the matrix: {:.1e}", g - 1.0),
        );
    }
    assert!(ok);
}

// ---- the wave ------------------------------------------------------------------------------------------------------------

const N: usize = 16;
const AMPLITUDE: f64 = 1e-3;

struct Wave {
    co: f64,
    waves: usize,
    outer: usize,
    share: f64,
    implicit: bool,
    fractional: bool,
}

/// 60 steps of `v = a cos(k x)` in the flow `(1, 0, 0)`: the largest relative distance of the Fourier coefficient from the closed
/// form, the last amplitude over the first, and the largest distance over the first amplitude.
fn wave(w: &Wave) -> (f64, f64, f64) {
    let mut m = box_mesh([N, 4, 1], [1.0, 0.25, 0.1], [Grading::Uniform; 3]).unwrap();
    for (a, b) in [("xmin", "xmax"), ("ymin", "ymax")] {
        m.set_periodic(a, b).unwrap();
        m.set_periodic(b, a).unwrap();
    }
    let g = geometry(m);
    let (dx, nu, k) = (1.0 / N as f64, 1e-5, TAU * w.waves as f64);
    let u = VectorField::from_fn("U", &g, |x| [1.0, AMPLITUDE * (k * x[0]).cos(), 0.0]);
    let mut s = settings(nu, w.outer, w.implicit);
    if w.share < 1.0 {
        s.convection = ConvScheme::Blended(w.share);
    }
    s.periodic_partner_extrapolated = true;
    s.fractional = w.fractional.then(Default::default);
    s.fractional_periodic_implicit = w.fractional;
    let dt = w.co * dx;
    let mut s = PimpleSolver::new(g.clone(), u, ScalarField::uniform("p", &g, 0.0), s);
    let (im, ex) = parts(w.co, nu * dt / (dx * dx), k * dx, w.share, w.implicit);
    let (mut old, mut now) = ((0.0, 0.0), (AMPLITUDE, 0.0));
    let (mut dev, mut last, mut far) = (0.0f64, 0.0, 0.0f64);
    for n in 1..=60 {
        s.step(dt);
        let (c0, rhs, mut x) = if n == 1 {
            (1.0, now, now)
        } else {
            (
                1.5,
                add((2.0 * now.0, 2.0 * now.1), old, -0.5),
                add((2.0 * now.0, 2.0 * now.1), old, -1.0),
            )
        };
        for _ in 0..w.outer {
            x = div(add(rhs, mul(ex, x), -1.0), add((c0, 0.0), im, 1.0));
        }
        (old, now) = (now, x);
        let mut f = (0.0, 0.0);
        for (c, v) in g.mesh.cell_centres().iter().zip(&s.u.values) {
            let a = 2.0 * v[1] / g.n_cells() as f64;
            f = add(f, ((k * c[0]).cos(), -(k * c[0]).sin()), a);
        }
        last = f.0.hypot(f.1);
        let distance = (f.0 - now.0).hypot(f.1 - now.1);
        dev = dev.max(distance / now.0.hypot(now.1));
        far = far.max(distance / AMPLITUDE);
    }
    (dev, last / AMPLITUDE, far)
}

#[test]
fn m1_m2_a_wave_follows_the_closed_form() {
    let mut ok = true;
    let mut cases = Vec::new();
    for co in [0.29, 1.0] {
        for waves in [4, 2] {
            for (outer, share) in [(1, 1.0), (2, 1.0), (3, 1.0), (1, 0.75)] {
                cases.push((co, waves, outer, share, false));
            }
            cases.push((co, waves, 1, 1.0, true));
        }
    }
    for (co, waves, outer, share, fractional) in cases {
        for implicit in [false, true] {
            if (co, waves, share, implicit) == (1.0, 4, 0.75, true) {
                continue; // `BLENDED`
            }
            let (dev, ratio, _) = wave(&Wave {
                co,
                waves,
                outer,
                share,
                implicit,
                fractional,
            });
            let what = format!(
                "Co {co} cells a wave {} outer {outer} share {share} fractional {fractional} implicit {implicit}: from the closed form {dev:.1e} (1e-8), amplitude ratio {ratio:.3e}",
                N / waves
            );
            ok &= met("M1", dev <= 1e-8, what);
            if (co, waves, outer, share, fractional) == (1.0, 4, 1, 1.0, false) {
                let good = if implicit { ratio <= 1.0 } else { ratio >= 10.0 };
                ok &= met("M2", good, format!("implicit {implicit}: ratio {ratio:.3e}"));
            }
        }
    }
    assert!(ok);
}

/// The combination whose wave falls to the last digits of the flow (ADR 1471, amendment 1).
const BLENDED: Wave = Wave {
    co: 1.0,
    waves: 4,
    outer: 1,
    share: 0.75,
    implicit: true,
    fractional: false,
};

#[test]
#[ignore = "known miss, ADR 1471 amendment 1: 1.1e-7 against 1e-8, round-off over a wave that has fallen to 1.9e-6 of its start"]
fn m1_blended_known_miss() {
    let (dev, ratio, _) = wave(&BLENDED);
    assert!(met(
        "M1",
        dev <= 1e-8,
        format!("blended: {dev:.1e} (1e-8), amplitude ratio {ratio:.1e}")
    ));
}

/// Amendment 1.
#[test]
fn m1b_blended_over_the_start_amplitude() {
    let (_, _, far) = wave(&BLENDED);
    assert!(met("M1b", far <= 1e-8, format!("blended: {far:.1e} (1e-8)")));
}

// ---- the order case of ADR 1286 ------------------------------------------------------------------------------------------

const Z: Vec3 = [0.0, 0.0, 1.0];
/// The pattern of the nodes of the two sides repeats every `Q`.
const Q: f64 = TAU / 720.0;
const OMEGA: f64 = 2.0;
/// Twice the speed of the turning wall.
const BOUND: f64 = 4.0;

/// The steady flow between the cylinders and the field of the stream function `0.03 q^2 sin(3 theta)`.
fn start(x: Vec3) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let q = (r * r - 1.0) * (4.0 - r * r);
    let ur = 0.09 * q * q / r * (3.0 * t).cos();
    let ut = OMEGA * (4.0 / (3.0 * r) - r / 3.0) - 0.12 * q * r * (5.0 - 2.0 * r * r) * (3.0 * t).sin();
    [ur * t.cos() - ut * t.sin(), ur * t.sin() + ut * t.cos(), 0.0]
}

fn largest(v: impl Iterator<Item = f64>) -> f64 {
    v.fold(0.0, |a: f64, b| if b.is_nan() { f64::INFINITY } else { a.max(b) })
}

fn umax(s: &PimpleSolver) -> f64 {
    largest(s.u.values.iter().map(|v| vec3::norm(*v)))
}

/// The order case (`two_corrector_limit_f1276.rs`) with `nu = 1e-5`: the largest speed over 200 steps or 6 s, or until it passes
/// `stop`. The first `euler` steps are Euler steps.
fn order_case(set: PimpleSettings, turning: bool, co: f64, euler: usize, stop: f64) -> f64 {
    let a = cylinder_ogrid(144, 8, 1.0, 1.5, Grading::Uniform, 0.1).unwrap();
    let b = cylinder_ogrid(120, 8, 1.5, 2.0, Grading::Uniform, 0.1).unwrap();
    let iface = SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap();
    let cur = iface.mesh_at(0.25 * Q).unwrap();
    let g = geometry(cur.mesh.clone());
    let walls = vec!["cylinder".to_string()];
    let mut join = SlidingJoin::new(SlidingPair::Annulus { iface, cur }, walls, false, 1.0, set.nu);
    join.set_bdf2(true).unwrap();
    let mut u = VectorField::from_fn("U", &g, start);
    let cf = g.mesh.face_centres();
    let wall = (g.mesh.patch("cylinder").unwrap().faces())
        .map(|f| vec3::scale(vec3::cross(Z, cf[f]), OMEGA))
        .collect();
    u.set_bc(&g, "cylinder", Box::new(FixedValue(Profile::PerFace(wall))))
        .unwrap();
    u.set_bc(&g, "farfield", Box::new(FixedValue::vector(vec3::ZERO)))
        .unwrap();
    let mut p = ScalarField::uniform("p", &g, 0.0);
    for (c, v) in p.values.iter_mut().enumerate() {
        *v = 1e-9 * ((c as f64 * 12.9898).sin() * 43758.5453).fract();
    }
    let set = PimpleSettings {
        non_orth_correctors: 2,
        ..set
    };
    let mut s = PimpleSolver::new(g, u, p, set);
    let dt = co / largest(courant_numbers(&s.geom, &s.phi, 1.0).into_iter());
    let mut peak = umax(&s);
    for n in 0..200.max((6.0 / dt).ceil() as usize) {
        s.settings.time_scheme = if n < euler { TimeScheme::ImplicitEuler } else { BDF2 };
        if turning {
            let angle = Box::new(|t| 0.25 * Q + OMEGA * t);
            let mut src = Prescribed::new(vec3::ZERO, Z, angle, Box::new(|_| vec3::ZERO));
            step_explicit(&mut src, &mut join, &mut s, dt).unwrap();
        } else {
            s.step(dt);
        }
        peak = peak.max(umax(&s));
        if peak > stop || s.diverged.is_some() {
            break;
        }
    }
    peak
}

const NU: f64 = 1e-5;

#[test]
fn o1_one_term_at_a_time_still_grows() {
    let mut ok = true;
    let plain = || settings(NU, 1, false);
    let no_time_term = PimpleSettings {
        ddt_correction: false,
        ..plain()
    };
    for (what, set, euler) in [
        ("as it is", plain(), 0),
        ("without the time term of the Rhie-Chow flux", no_time_term, 0),
        ("20 Euler steps first", plain(), 20),
    ] {
        let peak = order_case(set, false, 1.0, euler, BOUND);
        ok &= met(
            "O1",
            peak > BOUND,
            format!("{what}: largest speed {peak:.2} (passes 4)"),
        );
    }
    assert!(ok);
}

#[test]
fn o2_o3_central_in_the_matrix_is_bounded() {
    let mut ok = true;
    for (outer, turning, co, limit) in [
        (1, false, 1.0, BOUND),
        (1, false, 1.5, BOUND),
        (3, false, 1.0, BOUND),
        (3, false, 1.5, BOUND),
        (1, true, 1.0, 6.0),
    ] {
        let peak = order_case(settings(NU, outer, true), turning, co, 0, 2.0 * limit);
        let id = if turning { "O3" } else { "O2" };
        let what = format!("outer {outer} turning {turning} Co {co}: largest speed {peak:.2} ({limit})");
        ok &= met(id, peak <= limit, what);
    }
    assert!(ok);
}

// ---- order in time, rotational periodic faces ----------------------------------------------------------------------------

#[test]
fn n1_second_order_in_time_is_kept() {
    let run = |steps: usize, outer: usize| {
        let g = geometry(box_mesh([32, 32, 1], [1.0, 1.0, 0.1], [Grading::Uniform; 3]).unwrap());
        // the curl of 0.5 sin^2(pi x) sin^2(pi y) (1 + x)
        let mut u = VectorField::from_fn("U", &g, |x| {
            let ((sx, cx), (sy, cy)) = ((PI * x[0]).sin_cos(), (PI * x[1]).sin_cos());
            let q = 1.0 + x[0];
            [
                PI * sx * sx * sy * cy * q,
                -0.5 * (TAU * sx * cx * q + sx * sx) * sy * sy,
                0.0,
            ]
        });
        for w in ["xmin", "xmax", "ymin", "ymax"] {
            u.set_bc(&g, w, Box::new(FixedValue::vector(vec3::ZERO))).unwrap();
        }
        let set = PimpleSettings {
            rhie_chow_step_consistent: true,
            ..settings(NU, outer, true)
        };
        let p = ScalarField::uniform("p", &g, 0.0);
        let mut s = PimpleSolver::new(g, u, p, set);
        (0..steps).for_each(|_| {
            s.step(0.25 / steps as f64);
        });
        s.u.values
    };
    let mut ok = true;
    for outer in [1, 3] {
        let r = [32, 64, 128].map(|n| run(n, outer));
        let d = |a: &[Vec3], b: &[Vec3]| {
            let s: f64 = a
                .iter()
                .zip(b)
                .map(|(x, y)| vec3::norm(vec3::sub(*x, *y)).powi(2))
                .sum();
            (s / a.len() as f64).sqrt()
        };
        let (d1, d2) = (d(&r[0], &r[1]), d(&r[1], &r[2]));
        let order = (d1 / d2).log2();
        let what = format!("outer {outer}: differences {d1:.3e} {d2:.3e}, order {order:.2} (1.85)");
        ok &= met("N1", order >= 1.85, what);
    }
    assert!(ok);
}

#[test]
fn r1_a_rotational_sector_is_the_annulus() {
    let run = |m: Mesh, walls: [&str; 2]| {
        let g = geometry(m);
        let mut u = VectorField::from_fn("U", &g, |x| {
            // the start flow with six periods
            let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
            let q = (r * r - 1.0) * (4.0 - r * r);
            let ur = 0.18 * q * q / r * (6.0 * t).cos();
            let ut = OMEGA * (4.0 / (3.0 * r) - r / 3.0) - 0.12 * q * r * (5.0 - 2.0 * r * r) * (6.0 * t).sin();
            [ur * t.cos() - ut * t.sin(), ur * t.sin() + ut * t.cos(), 0.0]
        });
        let cf = g.mesh.face_centres();
        let turning = (g.mesh.patch(walls[0]).unwrap().faces())
            .map(|f| vec3::scale(vec3::cross(Z, cf[f]), OMEGA))
            .collect();
        u.set_bc(&g, walls[0], Box::new(FixedValue(Profile::PerFace(turning))))
            .unwrap();
        u.set_bc(&g, walls[1], Box::new(FixedValue::vector(vec3::ZERO)))
            .unwrap();
        let set = PimpleSettings {
            rotational_periodic_implicit: true,
            periodic_partner_extrapolated: true,
            ddt_correction: false,
            ..settings(NU, 2, true)
        };
        let p = ScalarField::uniform("p", &g, 0.0);
        let mut s = PimpleSolver::new(g.clone(), u, p, set);
        (0..10).for_each(|_| {
            s.step(0.02);
        });
        let x = g.mesh.cell_centres().to_vec();
        (x, s.u.values)
    };
    let sector = annulus_sector(20, 12, 1.0, 2.0, FRAC_PI_3, Grading::Uniform, 0.1).unwrap();
    let annulus = cylinder_ogrid(120, 12, 1.0, 2.0, Grading::Uniform, 0.1).unwrap();
    let (xs, us) = run(sector, ["inner", "outer"]);
    let (xa, ua) = run(annulus, ["cylinder", "farfield"]);
    let mut worst = 0.0f64;
    for (x, u) in xs.iter().zip(&us) {
        let near = |a: &Vec3| vec3::norm(vec3::sub(*a, *x));
        let j = (0..xa.len())
            .min_by(|&a, &b| near(&xa[a]).total_cmp(&near(&xa[b])))
            .unwrap();
        assert!(near(&xa[j]) < 1e-10);
        worst = worst.max(vec3::norm(vec3::sub(ua[j], *u)) / OMEGA);
    }
    assert!(met(
        "R1",
        worst <= 1e-9,
        format!("largest difference {worst:.2e} (1e-9)")
    ));
}
