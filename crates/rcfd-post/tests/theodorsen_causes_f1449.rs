//! F-1449 (ADR 1586): why the pitching section of ADR 1576 takes less lift and damping than Theodorsen's closed form: tail,
//! Reynolds number, domain and thickness one at a time, and the flow without viscosity on a slip wall.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::cosim::{Fluid, Participant};
use std::f64::consts::PI;
use std::time::Instant;

#[path = "common/section.rs"]
mod section;
#[path = "common/theodorsen.rs"]
mod theodorsen;
use section::*;

/// The base (D1): a cusp for a tail, as thick as the section of ADR 1576.
const CUSP: Setup = Setup {
    e: 0.034_123_550_877_203_81,
    d: 0.0,
    ..RECORD
};

fn slip(s: Setup) -> Setup {
    Setup {
        slip: true,
        convection: ConvScheme::LinearUpwind,
        ..s
    }
}

/// N1: a section that moves through fluid at rest and the same one at rest in the stream.
#[test]
fn n1_the_slip_wall_is_the_same_in_two_frames() {
    let mut ch = Checks::default();
    let v = 0.7;
    let run = |far: Vec3, speed: f64| {
        let mut s = slip(Setup {
            // an ellipse, broadside
            e: 0.0,
            d: 1.0,
            cells: (48, 24),
            radius: 20.0,
            first: 0.1,
            far,
            wind: [0.0, -v, 0.0],
            rigid: true,
            tolerance: 1e-11,
            ..RECORD
        });
        s.n_outer = 30;
        let mut b = Section::new(&s);
        let up = b.heave();
        let mut f = Vec::new();
        for n in 1..=6 {
            let d: Vec<Vec3> = up.iter().map(|x| vec3::scale(*x, speed * 0.05 * n as f64)).collect();
            f = b.advance(0.05, &d).unwrap();
        }
        let ni = b.flow.geom.n_internal;
        let walls = b.flow.u.boundary_values(&b.flow.geom);
        let mesh = &b.flow.geom.mesh;
        let leak = mesh.patch(WALL).unwrap().faces().map(|g| {
            let through = vec3::sub(walls[g - ni], [0.0, speed, 0.0]);
            vec3::dot(through, mesh.face_area_vectors()[g]).abs()
        });
        (f, leak.fold(0.0, f64::max))
    };
    let (rest, moving) = (run([0.0, -v, 0.0], 0.0), run([0.0; 3], v));
    let size = rest.0.iter().map(|f| vec3::norm(*f)).fold(0.0, f64::max);
    println!("largest face force {size:.4e}");
    let off = rest.0.iter().zip(&moving.0).map(|(a, b)| vec3::norm(vec3::sub(*a, *b)));
    // D = 5 is the width across the stream
    ch.at_most("N1 force", off.fold(0.0, f64::max) / (v * v * 5.0), 1e-6);
    ch.at_most("N1 flux", rest.1.max(moving.1), 1e-12);
    ch.finish();
}

/// Trial runs (D5): stability, iteration error and time; no force is printed.
#[test]
#[ignore = "trial run of ADR 1586 D5"]
fn trial() {
    let var = |name: &str, default: f64| std::env::var(name).ok().map_or(default, |v| v.parse().unwrap());
    let mut s = CUSP;
    s.d = var("T_TAIL", 0.0);
    s.reynolds = var("T_RE", s.reynolds);
    if var("T_SLIP", 0.0) > 0.0 {
        s = slip(s);
    }
    if var("T_SMALL", 0.0) > 0.0 {
        s = Setup {
            e: 0.0,
            d: 1.0,
            cells: (48, 24),
            radius: 20.0,
            first: 0.1,
            ..s
        };
    }
    s.cells.0 = var("T_NT", s.cells.0 as f64) as usize;
    let steps = var("T_N", 64.0);
    if var("T_UP", 0.0) > 0.0 {
        s.convection = ConvScheme::Upwind;
    }
    if var("T_CENTRAL", 0.0) > 0.0 {
        s.convection = ConvScheme::Central;
    }
    let outer = var("T_OUTER", 20.0) as usize;
    let base = var("T_BASE", 200.0) as usize;
    let mut b = Section::new(&s);
    b.flow.settings.n_outer = outer;
    b.flow.settings.consistent.enabled = var("T_CONS", 1.0) > 0.0;
    b.flow.settings.n_correctors = var("T_CORR", 2.0) as usize;
    b.flow.settings.ddt_correction = var("T_DDT", 1.0) > 0.0;
    b.flow.settings.alpha_u = var("T_AU", 1.0);
    b.flow.settings.alpha_p = var("T_AP", 1.0);
    if let Ok(nu) = std::env::var("T_NU") {
        b.nu = nu.parse().unwrap();
        b.flow.settings.nu = b.nu;
    }
    let norm = |a: &[Vec3], c: &[Vec3]| {
        let d = a.iter().zip(c).map(|(x, y)| vec3::norm(vec3::sub(*x, *y)).powi(2));
        d.sum::<f64>().sqrt()
    };
    let rest = vec![vec3::ZERO; b.ids.len()];
    let none = vec![vec3::ZERO; b.faces.len()];
    let (mut before, start) = (b.forces().unwrap(), Instant::now());
    for n in 1..=base {
        let now = match b.advance(if n <= 40 { var("T_DT", 0.02) } else { s.base.dt }, &rest) {
            Ok(f) => f,
            Err(e) => return println!("base step {n}: STOPPED {e}"),
        };
        if n % 20 == 0 {
            let (i, dt) = (b.flow.history.last().unwrap(), start.elapsed().as_secs_f64());
            let change = norm(&now, &before) / norm(&now, &none);
            println!(
                "base {n}: change {change:.2e} courant {:.1} res_u {:.2e} res_p {:.2e} {dt:.0} s",
                i.courant, i.res_u, i.res_p
            );
        }
        before = now;
    }
    b.checkpoint().unwrap();
    let pitch = b.pitch();
    let dt = 2.0 * PI * b.chord().0 / (var("T_K", 0.5) * steps);
    let mut runs = Vec::new();
    for outer in [outer, 2 * outer] {
        b.restore().unwrap();
        b.flow.settings.n_outer = outer;
        let start = Instant::now();
        let mut out = Vec::new();
        for i in 1..=24 {
            let q = s.alpha0 * (2.0 * PI * i as f64 / steps).sin();
            let d: Vec<Vec3> = pitch.iter().map(|x| vec3::scale(*x, q)).collect();
            match b.advance(dt, &d) {
                Ok(f) => out.push(f),
                Err(e) => return println!("outer {outer} step {i}: STOPPED {e}"),
            }
        }
        let i = b.flow.history.last().unwrap();
        println!(
            "outer {outer}: {:.0} s courant {:.1} res_p {:.2e}",
            start.elapsed().as_secs_f64(),
            i.courant,
            i.res_p
        );
        runs.push(out);
    }
    let off: Vec<String> = (0..24)
        .map(|i| format!("{:.1e}", norm(&runs[0][i], &runs[1][i]) / norm(&runs[1][i], &before)))
        .collect();
    println!("outer comparison over the unsteady part: {}", off.join(" "));
}
