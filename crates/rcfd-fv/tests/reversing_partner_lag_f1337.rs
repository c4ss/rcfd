//! F-1337 (ADR 1446): the growth on path M4 of ADR 1398 is the pressure lag of one pressure corrector, not the reversal, the implicit
//! periodic partner or the uneven nodes. B1, B2: one and two correctors on that path. B3: the same without a reversal. B4: a ring at
//! rest without an interface. E1: with two correctors the sector is the annulus over the whole path. Limits as registered in ADR
//! 1446 amendment 1 before this file existed; every number is printed before its assertion.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::motion_mesh::{step_explicit, Prescribed, SlidingJoin, SlidingPair};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, Profile, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_sector, cylinder_ogrid, Grading};
use rcfd_mesh::motion::moved_mesh;
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_mesh::sliding_periodic::PeriodicSlidingInterface;
use rcfd_mesh::Mesh;
use std::f64::consts::{FRAC_PI_3, TAU};
use std::sync::Arc;

const Z: Vec3 = [0.0, 0.0, 1.0];
/// The pitch.
const P: f64 = FRAC_PI_3;
const DT: f64 = 0.01;
const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-13,
    max_iter: 5000,
};
const EULER: TimeScheme = TimeScheme::ImplicitEuler;

/// NaN counts as infinite.
fn worst(m: &mut f64, x: f64) {
    *m = if x.is_nan() { f64::INFINITY } else { m.max(x) };
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

fn turned(x: Vec3, a: f64) -> Vec3 {
    let (s, c) = a.sin_cos();
    [c * x[0] - s * x[1], s * x[0] + c * x[1], x[2]]
}

/// The nodes moved around as in M4, `0` for even ones.
fn moved(m: Mesh, by: f64) -> Mesh {
    let to = |x: &Vec3| {
        let (r, s) = (x[0].hypot(x[1]), x[1].atan2(x[0]) / P);
        let t = P * (s + by * (1.0 - (TAU * s).cos()));
        [r * t.cos(), r * t.sin(), x[2]]
    };
    let points = m.points().iter().map(to).collect();
    moved_mesh(&m, points).unwrap()
}
const UNEVEN: f64 = 0.05;

/// The start of M4: a steady flow between cylinders and three waves in a pitch.
fn start(x: Vec3) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let q = (r * r - 1.0) * (4.0 - r * r);
    let ur = 0.09 * q * q / r * (6.0 * t).cos();
    let ut = 2.0 * (4.0 / (3.0 * r) - r / 3.0) - 0.06 * q * r * (5.0 - 2.0 * r * r) * (6.0 * t).sin();
    [ur * t.cos() - ut * t.sin(), ur * t.sin() + ut * t.cos(), 0.0]
}

/// The path of M4: turned pitches after each part of 13 steps. The parts of half a pitch are at 4 rad/s, the others at 2.
const ON: [f64; 42] = [
    0.25, 0.5, 0.75, 1.0, 0.75, 1.0, 1.25, 1.0, 1.25, 1.5, 1.75, 2.0, 1.75, 2.0, 2.25, 2.0, 1.5, 1.0, 0.5, 0.0, -0.25,
    0.0, -0.5, -0.75, -1.0, -0.75, -1.0, -1.25, -1.0, -1.25, -1.5, -1.75, -2.0, -1.75, -2.0, -2.25, -2.0, -1.5, -1.0,
    -0.5, 0.0, 0.25,
];
const PART: usize = 13;
const LONG: usize = ON.len() * PART;

fn path(t: f64) -> f64 {
    let n = (t / DT).round() as usize;
    let at = |i: usize| if i == 0 { 0.0 } else { ON[i - 1] * P };
    let (i, part) = (n / PART, n % PART);
    if part == 0 {
        at(i)
    } else {
        at(i) + (at(i + 1) - at(i)) * part as f64 / PART as f64
    }
}

fn settings(scheme: TimeScheme, correctors: usize) -> PimpleSettings {
    let mut st = PimpleSettings::pimple(0.01, 3);
    st.n_correctors = correctors;
    st.convection = ConvScheme::Central;
    st.non_orth_correctors = 14;
    (st.momentum_solver, st.pressure_solver) = (TIGHT, TIGHT);
    (st.alpha_u, st.alpha_p) = (1.0, 1.0);
    st.time_scheme = scheme;
    st
}

struct Run {
    s: PimpleSolver,
    join: SlidingJoin,
    source: Prescribed,
}

impl Run {
    /// M4's sector, with the settings of ADR 1357, or the full annulus of its six images.
    fn new(sector: bool, by: f64, scheme: TimeScheme, correctors: usize, angle: fn(f64) -> f64) -> Run {
        let mut st = settings(scheme, correctors);
        let (pair, walls) = if sector {
            (
                st.rotational_periodic_implicit,
                st.coupled_non_orth,
                st.sliding_seam_ddt,
            ) = (true, true, true);
            let a = moved(annulus_sector(24, 8, 1.0, 1.5, P, Grading::Uniform, 0.1).unwrap(), by);
            let b = moved(annulus_sector(20, 8, 1.5, 2.0, P, Grading::Uniform, 0.1).unwrap(), by);
            let iface = PeriodicSlidingInterface::sector(a, "outer", b, "inner", vec3::ZERO, Z, P, 1e-8).unwrap();
            let cur = iface.mesh_turned(0.0).unwrap();
            let coupled = true;
            (SlidingPair::Sector { iface, cur, coupled }, ["inner", "outer"])
        } else {
            let a = moved(cylinder_ogrid(144, 8, 1.0, 1.5, Grading::Uniform, 0.1).unwrap(), by);
            let b = moved(cylinder_ogrid(120, 8, 1.5, 2.0, Grading::Uniform, 0.1).unwrap(), by);
            let iface = SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap();
            let cur = iface.mesh_at(0.0).unwrap();
            (SlidingPair::Annulus { iface, cur }, ["cylinder", "farfield"])
        };
        let mut join = SlidingJoin::new(pair, vec![walls[0].into()], false, 1.0, 0.01);
        join.set_bdf2(scheme == TimeScheme::Bdf2).unwrap();
        let g = Arc::new(FvGeometry::new(Arc::new(join.mesh().clone())).unwrap());
        let mut u = VectorField::from_fn("U", &g, start);
        for (wall, speed) in [(walls[0], angle(DT) / DT), (walls[1], 0.0)] {
            let cf = g.mesh.face_centres();
            let v = g.mesh.patch(wall).unwrap().faces();
            let v = v.map(|f| vec3::scale(vec3::cross(Z, cf[f]), speed)).collect();
            u.set_bc(&g, wall, Box::new(FixedValue(Profile::PerFace(v)))).unwrap();
        }
        let p = ScalarField::uniform("p", &g, 0.0);
        Run {
            s: PimpleSolver::new(g, u, p, st),
            join,
            source: Prescribed::new(vec3::ZERO, Z, Box::new(angle), Box::new(|_| vec3::ZERO)),
        }
    }

    /// One step; the largest speed after it, infinite once the solver has given up.
    fn step(&mut self) -> f64 {
        step_explicit(&mut self.source, &mut self.join, &mut self.s, DT).unwrap();
        let mut top = 0.0;
        self.s.u.values.iter().for_each(|u| worst(&mut top, vec3::norm(*u)));
        if self.s.diverged.is_some() {
            f64::INFINITY
        } else {
            top
        }
    }

    /// The largest speed over at most `n` steps, and the first step at which it passes `stop`, where the run ends.
    fn largest(mut self, n: usize, stop: f64) -> (f64, Option<usize>) {
        let mut top = 0.0;
        for i in 1..=n {
            worst(&mut top, self.step());
            if top > stop {
                return (top, Some(i));
            }
        }
        (top, None)
    }
}

/// The largest speed on even nodes, the path of M4, two correctors.
fn v() -> f64 {
    let (v, stopped) = Run::new(true, 0.0, EULER, 2, path).largest(LONG, 1e3);
    assert!(stopped.is_none());
    println!("V {v:.4}");
    v
}

#[test]
fn b_one_corrector_makes_the_path_grow_and_two_do_not() {
    let v = v();
    let mut ok = true;
    for sector in [true, false] {
        let what = if sector { "sector" } else { "annulus" };
        let (top, at) = Run::new(sector, UNEVEN, EULER, 1, path).largest(LONG, 10.0 * v);
        ok &= met(
            "B1",
            at.is_some_and(|i| (209..=260).contains(&i)),
            format!("{what}, one corrector: {top:.3e} passes 10 V at step {at:?} (209 to 260)"),
        );
        let (top, at) = Run::new(sector, UNEVEN, EULER, 2, path).largest(LONG, 10.0 * v);
        ok &= met(
            "B2",
            at.is_none() && top <= 2.0 * v,
            format!("{what}, two correctors: {:.3} V (2)", top / v),
        );
    }
    let against: fn(f64) -> f64 = |t| -4.0 * t;
    let slow: fn(f64) -> f64 = |t| -2.0 * t;
    let (top, at) = Run::new(true, UNEVEN, EULER, 1, against).largest(260, 10.0 * v);
    ok &= met(
        "B3",
        at.is_some(),
        format!("no reversal, 4 rad/s, one corrector: {top:.3e} passes 10 V at step {at:?}"),
    );
    for (what, angle, correctors) in [("4 rad/s, two", against, 2), ("2 rad/s, one", slow, 1)] {
        let (top, at) = Run::new(true, UNEVEN, EULER, correctors, angle).largest(260, 10.0 * v);
        ok &= met(
            "B3",
            at.is_none() && top <= 2.0 * v,
            format!("no reversal, {what}: {:.3} V (2)", top / v),
        );
    }
    assert!(ok);
}

/// The largest error of the solid rotation at `w` over 200 steps on a ring at rest, or until it passes 100.
fn ring(w: f64, correctors: usize, dt: f64) -> f64 {
    let ring = moved(cylinder_ogrid(144, 8, 1.0, 1.5, Grading::Uniform, 0.1).unwrap(), UNEVEN);
    let g = Arc::new(FvGeometry::new(Arc::new(ring)).unwrap());
    let exact = |x: Vec3| vec3::scale(vec3::cross(Z, x), w);
    let mut u = VectorField::from_fn("U", &g, exact);
    for wall in ["cylinder", "farfield"] {
        let cf = g.mesh.face_centres();
        let v = g.mesh.patch(wall).unwrap().faces().map(|f| exact(cf[f])).collect();
        u.set_bc(&g, wall, Box::new(FixedValue(Profile::PerFace(v)))).unwrap();
    }
    let p = ScalarField::uniform("p", &g, 0.0);
    let mut s = PimpleSolver::new(g.clone(), u, p, settings(EULER, correctors));
    let mut most = 0.0;
    for _ in 0..200 {
        s.step(dt);
        for (u, x) in s.u.values.iter().zip(g.mesh.cell_centres()) {
            worst(&mut most, vec3::norm(vec3::sub(*u, exact(*x))));
        }
        if most > 100.0 {
            break;
        }
    }
    most
}

#[test]
fn b4_a_ring_at_rest_without_an_interface_does_the_same() {
    let w = 6.0;
    let bound = 2.0 * w * 1.5;
    let one = ring(w, 1, DT);
    let mut ok = met("B4", one > 100.0, format!("one corrector: error {one:.3e} (above 100)"));
    for (what, correctors, dt) in [("two correctors", 2, DT), ("one, half the step", 1, 0.5 * DT)] {
        let e = ring(w, correctors, dt);
        ok &= met("B4", e <= bound, format!("{what}: error {e:.3} ({bound})"));
    }
    assert!(ok);
}

/// The six images of every cell of the sector on the annulus, one to one, at the angle zero.
fn images(a: &Mesh, b: &Mesh) -> Vec<Vec<usize>> {
    let cb = b.cell_centres();
    let mut taken = vec![false; cb.len()];
    let mut map = Vec::new();
    for x in a.cell_centres() {
        let one = |i: usize| {
            let y = turned(*x, i as f64 * P);
            let far = |d: usize| vec3::norm(vec3::sub(cb[d], y));
            let d = (0..cb.len()).min_by(|p, q| far(*p).total_cmp(&far(*q))).unwrap();
            assert!(far(d) <= 1e-9, "the cells do not match");
            d
        };
        let to: Vec<usize> = (0..6).map(one).collect();
        for d in &to {
            assert!(!std::mem::replace(&mut taken[*d], true), "two cells on one");
        }
        map.push(to);
    }
    assert!(taken.iter().all(|t| *t));
    map
}

#[test]
fn e1_with_two_correctors_the_sector_is_the_annulus_over_the_path() {
    let reversals = (1..ON.len())
        .filter(|&i| {
            let before = if i == 1 { 0.0 } else { ON[i - 2] };
            (ON[i] - ON[i - 1]) * (ON[i - 1] - before) < 0.0
        })
        .count();
    let mut ok = met("E1", reversals >= 10, format!("{reversals} reversals (at least 10)"));
    for scheme in [EULER, TimeScheme::Bdf2] {
        let [mut a, mut b] = [true, false].map(|sector| Run::new(sector, UNEVEN, scheme, 2, path));
        let map = images(&a.s.geom.mesh, &b.s.geom.mesh);
        let (mut most, mut at) = (0.0, 0);
        for i in 1..=LONG {
            a.step();
            let top = b.step();
            // the rotor's cells of the sector lie turned back by its image
            let image = a.join.image().unwrap() as f64;
            let mut d = 0.0;
            for (c, to) in map.iter().enumerate() {
                let own = if c < 24 * 8 { image } else { 0.0 };
                for (k, e) in to.iter().enumerate() {
                    let u = turned(a.s.u.values[c], (own + k as f64) * P);
                    worst(&mut d, vec3::norm(vec3::sub(u, b.s.u.values[*e])) / top);
                }
            }
            if d > most {
                (most, at) = (d, i);
            }
        }
        ok &= met(
            "E1",
            most <= 1e-8,
            format!("{scheme:?}, {LONG} steps: {most:.2e} at step {at} (1e-8)"),
        );
    }
    assert!(ok);
}
