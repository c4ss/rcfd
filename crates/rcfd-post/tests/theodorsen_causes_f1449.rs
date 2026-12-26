//! F-1449 (ADR 1586): why the pitching section of ADR 1576 takes less lift and damping than Theodorsen's closed form: tail,
//! Reynolds number, domain and thickness one at a time, and the flow without viscosity on a slip wall.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{Profile, SlipLaw, SlipWall};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::cosim::{Fluid, Participant};
use rcfd_fv::ddt::TimeScheme;
use std::f64::consts::PI;
use std::time::Instant;

#[path = "common/section.rs"]
mod section;
#[path = "common/theodorsen.rs"]
mod theodorsen;
use section::*;
use theodorsen::{abs, closed_form};

/// The base (D1): a cusp for a tail, as thick as the section of ADR 1576.
const CUSP: Setup = Setup {
    e: 0.034_123_550_877_203_81,
    d: 0.0,
    // 20 against 40 changes the force by 0.5 % (amendment 1)
    n_outer: 40,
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
    s.cells.1 = var("T_NR", s.cells.1 as f64) as usize;
    s.first = var("T_FIRST", s.first);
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

/// Lift amplitude and `Xi` against the closed form, in percent.
#[derive(Debug, Clone, Copy)]
struct Off {
    lift: f64,
    xi: f64,
}

/// The base state of `s`, made with 20 outer iterations.
fn base_state(name: &str, s: &Setup) -> Section {
    println!(
        "--- {name}: e {} d {} cells {:?} radius {} first {} Re {}",
        s.e, s.d, s.cells, s.radius, s.first, s.reynolds
    );
    based(&Setup {
        n_outer: 20,
        ..s.clone()
    })
}

fn off(ch: &mut Checks, b: &mut Section, s: &Setup, name: &str, k: f64, n: usize) -> Off {
    let r = driven(b, s, name, k, n, false);
    let (l, m) = closed_form((0.0, k), (0.0, 0.0), 0.0);
    let o = Off {
        lift: 100.0 * (abs(r.lift) / abs(l) - 1.0),
        xi: 100.0 * (r.xi / -m.1 - 1.0),
    };
    println!("OFF {name} k={k}: lift {:+.2} %, Xi {:+.2} %", o.lift, o.xi);
    ch.at_most(&format!("P5 {name} k={k}"), r.faces, 1e-2);
    o
}

fn at_half(ch: &mut Checks, name: &str, s: &Setup) -> Off {
    off(ch, &mut base_state(name, s), s, name, 0.5, 64)
}

/// P1, P2: the least-squares line through `(x, y)`; its value at `x = 0` is given only if the points lie on it and it falls.
fn line(ch: &mut Checks, id: &str, points: &[(f64, f64)], limit: f64) {
    let n = points.len() as f64;
    let mx = points.iter().map(|p| p.0).sum::<f64>() / n;
    let my = points.iter().map(|p| p.1).sum::<f64>() / n;
    let sxx: f64 = points.iter().map(|p| (p.0 - mx).powi(2)).sum();
    let b = points.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum::<f64>() / sxx;
    let a = my - b * mx;
    let worst = points.iter().map(|p| (p.1 - a - b * p.0).abs()).fold(0.0, f64::max);
    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    for (i, p) in points.iter().enumerate() {
        for q in &points[i + 1..] {
            let x = p.1 - p.0 * (q.1 - p.1) / (q.0 - p.0);
            (lo, hi) = (lo.min(x), hi.max(x));
        }
    }
    ch.at_most(&format!("P1 {id}: largest distance from the line"), worst, limit);
    ch.row(&format!("P1 {id}: falls"), b < 0.0, format!("{b:+.4e}"));
    if worst <= limit && b < 0.0 {
        println!("P2 {id}: limit {a:+.2} %, over the pairs {lo:+.2} to {hi:+.2} %");
    } else {
        println!("P2 {id}: not shown");
    }
}

fn lines(ch: &mut Checks, id: &str, points: &[(f64, Off)]) {
    let part = |f: fn(&Off) -> f64| points.iter().map(|(x, o)| (*x, f(o))).collect::<Vec<_>>();
    line(ch, &format!("{id} lift"), &part(|o| o.lift), 0.5);
    line(ch, &format!("{id} Xi"), &part(|o| o.xi), 1.0);
}

/// Series T, R and D at k = 0.5, then the cusp at k = 0.2 and 1 for the three Reynolds numbers (P6).
#[test]
#[ignore = "record of ADR 1586, hosted only"]
fn record_tail_reynolds_domain() {
    let mut ch = Checks::default();
    let low = Setup { reynolds: 1e4, ..CUSP };
    let high = Setup {
        reynolds: 1.6e5,
        first: 0.002,
        cells: (256, 123),
        ..CUSP
    };
    let cases = [("Re 1e4", low), ("Re 4e4", CUSP), ("Re 1.6e5", high)];
    let mut states: Vec<Section> = cases.iter().map(|(name, s)| base_state(name, s)).collect();
    let re: Vec<Off> = cases
        .iter()
        .zip(&mut states)
        .map(|((name, s), b)| off(&mut ch, b, s, name, 0.5, 64))
        .collect();
    let against = |p: f64| {
        cases
            .iter()
            .zip(&re)
            .map(|((_, s), o)| (s.reynolds.powf(p), *o))
            .collect::<Vec<_>>()
    };
    lines(&mut ch, "R in Re^-3/8", &against(-0.375));
    // the rival power is printed; the record compares the two
    lines(&mut Checks::default(), "R in Re^-1/2", &against(-0.5));
    let tail = |ch: &mut Checks, name: &str, e: f64, d: f64| at_half(ch, name, &Setup { e, d, ..CUSP });
    let t5 = tail(&mut ch, "tail 0.005", 0.030_703_922_383_406_974, 0.005);
    let t10 = tail(&mut ch, "tail 0.01", 0.027_220_074_628_585_93, 0.01);
    // the 64-step run of ADR 1576
    let t20 = Off {
        lift: -14.80,
        xi: -24.46,
    };
    lines(&mut ch, "T", &[(0.0, re[1]), (0.005, t5), (0.01, t10), (0.02, t20)]);
    let domain = |ch: &mut Checks, name: &str, radius: f64, nr: usize| {
        let cells = (256, nr);
        at_half(ch, name, &Setup { radius, cells, ..CUSP })
    };
    let near = domain(&mut ch, "domain 25", 50.0, 102);
    let far = domain(&mut ch, "domain 100", 200.0, 123);
    lines(
        &mut ch,
        "D",
        &[(1.0 / 25.0, near), (1.0 / 50.0, re[1]), (1.0 / 100.0, far)],
    );
    for ((name, s), b) in cases.iter().zip(&mut states) {
        let quick = Setup {
            n_outer: 20,
            ..s.clone()
        };
        off(&mut ch, b, &quick, name, 1.0, 64);
        off(&mut ch, b, s, name, 0.2, 64);
    }
    ch.finish();
}

/// Series H, C1 and P4 at k = 0.5.
#[test]
#[ignore = "record of ADR 1586, hosted only"]
fn record_thickness_scheme_mesh() {
    let mut ch = Checks::default();
    let mut b = base_state("base", &CUSP);
    let base = off(&mut ch, &mut b, &CUSP, "base", 0.5, 64);
    let twice = Setup { n_outer: 80, ..CUSP };
    let i = off(&mut ch, &mut b, &twice, "twice the outer iterations", 0.5, 64);
    ch.at_most("P4 iterations", (i.lift - base.lift).abs(), 0.5);
    let thick = |ch: &mut Checks, name: &str, e: f64| at_half(ch, name, &Setup { e, ..CUSP });
    let h1 = thick(&mut ch, "thickness 2.14 %", 0.016_772_071_402_640_94);
    let h2 = thick(&mut ch, "thickness 8.57 %", 0.070_720_220_546_500_35);
    ch.at_most("H lift between the ends", (h2.lift - h1.lift).abs(), 5.0);
    let upwind = Setup {
        convection: ConvScheme::LinearUpwind,
        ..CUSP
    };
    let c1 = at_half(&mut ch, "C1 upwind", &upwind);
    ch.at_most("C1", (c1.lift - base.lift).abs(), 1.0);
    let fine = Setup {
        cells: (384, 168),
        first: 0.004 / 1.5,
        ..CUSP
    };
    let f = at_half(&mut ch, "fine", &fine);
    ch.at_most("P4 mesh", (f.lift - base.lift).abs(), 1.5);
    ch.finish();
}

/// K1, K2 (amendment 1): the product's slip wall on a curved wall at rest, with `PimpleSettings::implicit_symmetry` off and on.
#[test]
fn k_the_slip_wall_of_the_product_on_a_curved_wall() {
    let mut ch = Checks::default();
    let wall = |velocity: Vec3| {
        Box::new(SlipWall {
            law: SlipLaw::Shear,
            wall_velocity: Profile::Uniform(velocity),
            stress: Profile::Uniform(vec3::ZERO),
        })
    };
    let run = |product: Option<bool>| -> Result<Vec<Vec3>, String> {
        let mut b = Section::new(&slip(Setup {
            e: 0.0,
            d: 1.0,
            cells: (48, 24),
            radius: 20.0,
            first: 0.1,
            tolerance: 1e-10,
            ..RECORD
        }));
        // the wall of this test is put in place by a first step in which nothing moves
        let rest = vec![vec3::ZERO; b.ids.len()];
        b.flow.set_moving_mesh_time_scheme(TimeScheme::ImplicitEuler)?;
        b.advance(1e-6, &rest)?;
        let geom = b.flow.geom.clone();
        b.flow.settings.consistent.enabled = false;
        b.flow.settings.component_diagonal = true;
        if let Some(on) = product {
            b.flow
                .u
                .set_bc(&geom, WALL, wall(vec3::ZERO))
                .map_err(|e| e.to_string())?;
            b.flow.settings.implicit_symmetry = on;
        }
        b.dpdn.clear();
        for n in 1..=60 {
            b.flow.step(0.02);
            b.flow.undiverged().map_err(|e| format!("step {n}: {e}"))?;
        }
        b.forces()
    };
    let own = run(None).unwrap();
    let (without, with) = (run(Some(false)), run(Some(true)));
    ch.row(
        "K1 blows up without the setting",
        without.is_err(),
        format!("{:?}", without.err()),
    );
    ch.row(
        "K2 runs with the setting",
        with.is_ok(),
        format!("{:?}", with.as_ref().err()),
    );
    if let Ok(f) = &with {
        let size = own.iter().map(|x| vec3::norm(*x)).fold(0.0, f64::max);
        let apart = own
            .iter()
            .zip(f)
            .map(|(a, c)| vec3::norm(vec3::sub(*a, *c)))
            .fold(0.0, f64::max);
        ch.at_most("K2 forces against the wall of this test", apart / size, 1e-2);
    }
    // K3: the product's wall has no normal velocity of its own
    let mut b = Section::new(&RECORD);
    let geom = b.flow.geom.clone();
    let up = [0.0, 1.0, 0.0];
    b.flow.u.set_bc(&geom, WALL, wall(up)).unwrap();
    let values = b.flow.u.boundary_values(&geom);
    let areas = geom.mesh.face_area_vectors();
    let lost = geom.mesh.patch(WALL).unwrap().faces().map(|f| {
        let n = vec3::scale(areas[f], 1.0 / vec3::norm(areas[f]));
        vec3::dot(values[f - geom.n_internal], n).abs() / vec3::dot(up, n).abs().max(1e-12)
    });
    let lost = lost.fold(0.0, f64::max);
    ch.row(
        "K3 a wall moving at 1 passes no normal velocity on",
        lost < 1e-9,
        format!("{lost:.1e}"),
    );
    ch.finish();
}
