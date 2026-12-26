//! F-1449 (ADR 1586): why the pitching section of ADR 1576 takes less lift and damping than Theodorsen's closed form: tail,
//! Reynolds number, domain and thickness one at a time, and the flow without viscosity on a slip wall.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{Profile, SlipLaw, SlipWall};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::cosim::Fluid;
use rcfd_fv::ddt::TimeScheme;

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
#[ignore = "known miss of ADR 1586: at k = 0.5 the lift does not depend on the domain as predicted (0.1 points, rising with 1/R)"]
fn record_tail_reynolds_domain_known_miss() {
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
#[ignore = "known miss of ADR 1586: 13.1 points of lift between 2.14 and 8.57 % thickness, predicted below 5"]
fn record_thickness_scheme_mesh_known_miss() {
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

/// Series S, without viscosity, on cells as high as they are long at the wall (amendment 2).
#[test]
#[ignore = "record of ADR 1586, hosted only"]
fn record_without_viscosity() {
    let mut ch = Checks::default();
    let on = |cells: (usize, usize), first: f64, e: f64, d: f64| {
        slip(Setup {
            cells,
            first,
            e,
            d,
            ..CUSP
        })
    };
    let (fine, middle, coarse) = (((256, 85), 0.0254), ((192, 80), 0.0338), ((128, 75), 0.0508));
    let s1 = on(fine.0, fine.1, CUSP.e, 0.0);
    let mut b = base_state("S1", &s1);
    let a = off(&mut ch, &mut b, &s1, "S1", 0.5, 64);
    ch.at_most("P3 lift", a.lift.abs(), 5.0);
    ch.at_most("P3 Xi", a.xi.abs(), 5.0);
    let quick = Setup {
        n_outer: 20,
        ..s1.clone()
    };
    off(&mut ch, &mut b, &quick, "S1", 1.0, 64);
    let s = on(middle.0, middle.1, CUSP.e, 0.0);
    let mut b = base_state("S1 middle mesh", &s);
    let m = off(&mut ch, &mut b, &s, "S1 middle mesh", 0.5, 64);
    off(&mut ch, &mut b, &s, "S1 middle mesh", 0.2, 64);
    at_half(&mut ch, "S1 coarse mesh", &on(coarse.0, coarse.1, CUSP.e, 0.0));
    ch.at_most("P7 lift", (a.lift - m.lift).abs(), 1.0);
    ch.at_most("P7 Xi", (a.xi - m.xi).abs(), 2.0);
    let round = at_half(&mut ch, "S2 round tail", &on(fine.0, fine.1, 0.02, 0.02));
    println!("S2 below S1: {:.2} points of lift", a.lift - round.lift);
    at_half(
        &mut ch,
        "S2 tail 0.005",
        &on(fine.0, fine.1, 0.030_703_922_383_406_974, 0.005),
    );
    let thick = at_half(&mut ch, "S3 thick", &on(fine.0, fine.1, 0.070_720_220_546_500_35, 0.0));
    println!("S3 above S1: {:.2} points of lift", thick.lift - a.lift);
    ch.finish();
}

/// U1 (amendment 4): the one run that was not periodic, over twelve cycles.
#[test]
#[ignore = "record of ADR 1586, hosted only"]
fn record_long_run_at_the_highest_reynolds_number() {
    let s = Setup {
        reynolds: 1.6e5,
        first: 0.002,
        cells: (256, 123),
        cycles: 12,
        ..CUSP
    };
    let mut ch = Checks::default();
    off(&mut ch, &mut base_state("U1", &s), &s, "U1", 0.2, 64);
    ch.finish();
}
