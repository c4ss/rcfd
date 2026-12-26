//! F-1052 (ADR 1567): the aerodynamic-damping driver `rcfd_post::aerodamp_points` on a mock fluid whose impedance is set for
//! every mode, harmonic index and operating point: checks M1 to M8 and the negative control N1. Every value is printed.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::cosim::{Fluid, Participant};
use rcfd_post::aerodamp_points::{
    force_digest, run_point, run_points, with_harmonic_index, BaseSettings, DrivenMode, DriverSettings, ModeResult,
    OperatingPoint, PointResult,
};
use rcfd_post::solid_aerodamp::{drive_wall_mode, periodic_response, Harmonic, WallMode};
use std::f64::consts::PI;

const LIMIT: f64 = 1e-10;
const BLADES: usize = 3;
/// Points of a blade: 2 x 5; faces of a blade: 4.
const PER_BLADE: usize = 10;
const STEPS: usize = 48;
const OMEGA: [f64; 2] = [7.0, 19.0];
const MASS: [f64; 2] = [2.0, 0.5];
const AMPLITUDE: [f64; 2] = [1e-2, 3e-3];
/// The direction each mode moves in: y and x.
const AXIS: [usize; 2] = [1, 0];

/// Measured values against their limits; every value is printed, the test fails at the end if any missed.
#[derive(Default)]
struct Checks(Vec<String>);

impl Checks {
    fn row(&mut self, id: &str, ok: bool, text: String) {
        println!("{id}: {text} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{id}: {text}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

/// The set stiffness and damping of mode `m` at harmonic index `k` and a point.
fn gain(m: usize, k: usize, p: &OperatingPoint) -> (f64, f64) {
    let (u, o) = (p.inflow_speed, p.rotation_speed);
    let stiffness = [1.7, -2.3][m] * (1.0 + 0.4 * k as f64) + 0.02 * u + 0.001 * o;
    // unstable: mode 1 at index 1
    let damping =
        [0.31, 0.12][m] * (1.0 + 0.01 * u) * if (m, k) == (1, 1) { -1.5 } else { 1.0 + 0.3 * k as f64 } + 1e-4 * o;
    (stiffness, damping)
}

fn points() -> Vec<OperatingPoint> {
    let point = |name: &str, inflow_speed, rotation_speed| OperatingPoint {
        name: name.into(),
        inflow_speed,
        rotation_speed,
    };
    vec![point("low", 10.0, 0.0), point("high", 35.0, 120.0)]
}

/// The shape of mode `m` with every blade in the same phase.
fn blade_shape(m: usize) -> Vec<Vec3> {
    (0..BLADES * PER_BLADE)
        .map(|p| {
            let (i, side) = ((p % PER_BLADE) / 2, (p % 2) as f64);
            let r = (i + 1) as f64 / 5.0;
            let mut v = vec3::ZERO;
            v[AXIS[m]] = [r * r + 0.1 * side, r * (1.0 - 0.9 * r) - 0.2 * side][m];
            v
        })
        .collect()
}

fn blade_of() -> Vec<usize> {
    (0..BLADES * PER_BLADE).map(|p| p / PER_BLADE).collect()
}

#[derive(Clone)]
struct State {
    step: usize,
    time: f64,
    d_prev: Vec<Vec3>,
    forces: Vec<Vec3>,
    /// The part that decays once the wall moves.
    kick: f64,
}

/// ADR 1567, "Mock".
struct MockBlades {
    faces: Vec<Vec<usize>>,
    /// `gamma[m][n]`, the answer of blade `j` to blade `l` with `n = (j - l) mod N`: (on the displacement, on the
    /// velocity over `w`).
    gamma: Vec<Vec<(f64, f64)>>,
    steady: f64,
    kick: f64,
    leaves_forces: bool,
    state: State,
    kept: Option<State>,
}

impl MockBlades {
    fn new(set: impl Fn(usize, usize) -> (f64, f64)) -> Self {
        let faces: Vec<Vec<usize>> = (0..BLADES)
            .flat_map(|j| (0..4).map(move |i| [0, 1, 3, 2].map(|q| PER_BLADE * j + 2 * i + q).to_vec()))
            .collect();
        let gamma = (0..2)
            .map(|m| {
                let shape = blade_shape(m);
                let size: f64 = faces.iter().map(|f| mean(&shape, f)[AXIS[m]].powi(2)).sum();
                (0..BLADES)
                    .map(|n| {
                        let mut g = (0.0, 0.0);
                        for k in 0..BLADES {
                            let (stiffness, damping) = set(m, k);
                            let (a, b) = (-stiffness, -OMEGA[m] * damping);
                            let (sin, cos) = (2.0 * PI * (k * n) as f64 / BLADES as f64).sin_cos();
                            g.0 += (a * cos - b * sin) / (BLADES as f64 * size);
                            g.1 += (a * sin + b * cos) / (BLADES as f64 * size);
                        }
                        g
                    })
                    .collect()
            })
            .collect();
        let n = faces.len();
        MockBlades {
            faces,
            gamma,
            steady: 0.05,
            kick: 0.0,
            leaves_forces: false,
            state: State {
                step: 0,
                time: 0.0,
                d_prev: vec![vec3::ZERO; BLADES * PER_BLADE],
                forces: vec![vec3::ZERO; n],
                kick: 0.0,
            },
            kept: None,
        }
    }
    fn at(p: &OperatingPoint) -> Self {
        Self::new(|m, k| gain(m, k, p))
    }
}

fn mean(values: &[Vec3], face: &[usize]) -> Vec3 {
    let sum = face.iter().fold(vec3::ZERO, |a, &p| vec3::add(a, values[p]));
    vec3::scale(sum, 1.0 / face.len() as f64)
}

impl Participant for MockBlades {
    fn name(&self) -> &str {
        "mock blades"
    }
    fn time(&self) -> f64 {
        self.state.time
    }
    fn checkpoint(&mut self) -> Result<(), String> {
        self.kept = Some(self.state.clone());
        Ok(())
    }
    fn restore(&mut self) -> Result<(), String> {
        let forces = self.state.forces.clone();
        self.state = self.kept.clone().ok_or("no checkpoint")?;
        if self.leaves_forces {
            self.state.forces = forces;
        }
        Ok(())
    }
}

impl Fluid for MockBlades {
    fn point_coordinates(&self) -> Vec<Vec3> {
        (0..BLADES * PER_BLADE)
            .map(|p| [(p % 2) as f64, 0.0, (p / 2) as f64])
            .collect()
    }
    fn face_points(&self) -> Vec<Vec<usize>> {
        self.faces.clone()
    }
    fn forces(&self) -> Result<Vec<Vec3>, String> {
        Ok(self.state.forces.clone())
    }
    fn advance(&mut self, dt: f64, d: &[Vec3]) -> Result<Vec<Vec3>, String> {
        let st = &mut self.state;
        st.step += 1;
        st.time += dt;
        st.kick = if st.kick == 0.0 && d.iter().any(|v| *v != vec3::ZERO) {
            self.kick
        } else {
            0.98 * st.kick
        };
        let (sin, cos) = (2.0 * PI / STEPS as f64).sin_cos();
        let steady = self.steady * (1.0 - 0.5f64.powi(st.step as i32));
        let per_blade = self.faces.len() / BLADES;
        let forces = (0..self.faces.len())
            .map(|f| {
                let (j, i) = (f / per_blade, f % per_blade);
                // on blade 0 alone: equal on all blades it would do no work on a shape of index 1
                let kick = if j == 0 { st.kick } else { 0.0 };
                let mut force = [steady + kick, 0.5 * steady + kick, -steady];
                for l in 0..BLADES {
                    let face = &self.faces[l * per_blade + i];
                    let (now, before) = (mean(d, face), mean(&st.d_prev, face));
                    for m in 0..2 {
                        let (a, g) = (AXIS[m], self.gamma[m][(j + BLADES - l) % BLADES]);
                        force[a] += g.0 * now[a] + g.1 * (now[a] * cos - before[a]) / sin;
                    }
                }
                force
            })
            .collect();
        st.d_prev = d.to_vec();
        st.forces = forces;
        self.forces()
    }
}

fn settings() -> DriverSettings {
    DriverSettings {
        steps_per_cycle: STEPS,
        cycles: 3,
        periodic_tolerance: 1e-9,
        frequency_tolerance: 1e-2,
        base: BaseSettings {
            dt: 0.1,
            max_steps: 200,
            settled_steps: 3,
            tolerance: 1e-14,
        },
    }
}

/// Mode `m`: real (`None`) or at harmonic index `k`.
fn mode(m: usize, k: Option<usize>) -> DrivenMode {
    let real = blade_shape(m);
    let (shape, shape_imag) = match k {
        None => (real, None),
        Some(k) => {
            let (re, im) = with_harmonic_index(&real, None, &blade_of(), BLADES, k).unwrap();
            (re, Some(im))
        }
    };
    DrivenMode {
        name: format!("mode {m} index {k:?}"),
        shape,
        shape_imag,
        omega: OMEGA[m],
        modal_mass: MASS[m],
        amplitude: AMPLITUDE[m],
    }
}

fn run(p: &OperatingPoint, modes: &[DrivenMode]) -> PointResult {
    run_point(&mut MockBlades::at(p), p, modes, &settings(), force_digest).unwrap()
}

/// The largest relative difference of every returned quantity from what the set gain gives (ADR 1567 D4).
fn worst(r: &ModeResult, m: usize, (stiffness, damping): (f64, f64)) -> (f64, &'static str) {
    let (w, q0, mass) = (OMEGA[m], AMPLITUDE[m], MASS[m]);
    let added = -stiffness / (w * w);
    let moving = mass + added;
    let work = -PI * q0 * q0 * w * damping;
    let effective = w * (mass / moving).sqrt();
    let rows = [
        ("added mass", r.added_mass, added),
        ("stiffness", r.stiffness, stiffness),
        ("damping", r.damping, damping),
        ("work per cycle", r.work_per_cycle, work),
        ("work by faces", r.work_by_faces, work),
        ("damping ratio", r.damping_ratio, damping / (2.0 * w * moving)),
        ("effective frequency", r.omega_effective, effective),
        ("frequency change", r.frequency_change, (effective - w).abs() / w),
        (
            "step damping",
            r.step_damping_estimate,
            0.5 * (2.0 * PI / STEPS as f64).tan() * added / moving,
        ),
    ];
    rows.iter()
        .map(|(name, got, want)| (((got - want) / want).abs(), *name))
        .fold((0.0, ""), |a, b| if b.0 > a.0 || b.0.is_nan() { b } else { a })
}

#[test]
fn m1_every_quantity_of_a_real_mode() {
    let mut c = Checks::default();
    let modes = [mode(0, None), mode(1, None)];
    let all = run_points(
        &points(),
        &settings(),
        |p| Ok(MockBlades::at(p)),
        |_, _| Ok(modes.to_vec()),
        force_digest,
    );
    assert_eq!(all.len(), 2);
    for (p, r) in points().iter().zip(&all) {
        let r = r.as_ref().unwrap();
        assert_eq!(&r.point, p);
        for m in 0..2 {
            let got = r.modes[m].1.as_ref().unwrap();
            let (e, name) = worst(got, m, gain(m, 0, p));
            let text = format!("point {}, mode {m}: {e:.3e} ({name}; limit {LIMIT:e})", p.name);
            c.row("M1", e <= LIMIT, text);
        }
    }
    c.finish();
}

#[test]
fn m2_n1_every_quantity_at_the_harmonic_indices_of_three_blades() {
    let mut c = Checks::default();
    for p in points() {
        let modes: Vec<DrivenMode> = (0..6).map(|i| mode(i % 2, Some(i / 2))).collect();
        let r = run(&p, &modes);
        for (i, (_, got)) in r.modes.iter().enumerate() {
            let (m, k) = (i % 2, i / 2);
            let got = got.as_ref().unwrap();
            let (e, name) = worst(got, m, gain(m, k, &p));
            let text = format!(
                "point {}, mode {m}, index {k}: {e:.3e} ({name}; limit {LIMIT:e})",
                p.name
            );
            c.row("M2", e <= LIMIT, text);
            if k == 1 {
                let (e, _) = worst(got, m, gain(m, 0, &p));
                let text = format!(
                    "point {}, mode {m}, index 1 as index 0: {e:.3e} (limit >= 1e-8)",
                    p.name
                );
                c.row("N1", e >= 1e-8, text);
            }
        }
    }
    c.finish();
}

#[test]
fn m3_the_sign_of_the_work() {
    let mut c = Checks::default();
    let p = &points()[0];
    for damping in [0.2, -0.2] {
        let mut fluid = MockBlades::new(|_, _| (1.0, damping));
        let r = run_point(
            &mut fluid,
            p,
            &[mode(0, None), mode(0, Some(1))],
            &settings(),
            force_digest,
        )
        .unwrap();
        for (name, r) in &r.modes {
            let r = r.as_ref().unwrap();
            let stable = r.work_per_cycle < 0.0 && r.work_by_faces < 0.0 && r.damping_ratio > 0.0 && r.damping > 0.0;
            let unstable = r.work_per_cycle > 0.0 && r.work_by_faces > 0.0 && r.damping_ratio < 0.0 && r.damping < 0.0;
            let text = format!(
                "{name}, set damping {damping}: W {:e}, by faces {:e}, ratio {:e}",
                r.work_per_cycle, r.work_by_faces, r.damping_ratio
            );
            c.row("M3", if damping > 0.0 { stable } else { unstable }, text);
        }
    }
    c.finish();
}

#[test]
fn m4_a_history_that_does_not_repeat_is_refused_with_its_change() {
    let mut c = Checks::default();
    let (p, s) = (&points()[0], settings());
    let build = || {
        let mut f = MockBlades::at(p);
        f.kick = 0.02;
        f
    };
    for driven in [mode(0, None), mode(0, Some(1))] {
        // the change by the test's own run and fits
        let mut fluid = build();
        rcfd_post::aerodamp_points::converge_base(&mut fluid, &s.base).unwrap();
        let wall = WallMode {
            shape: driven.shape.clone(),
            shape_imag: driven.shape_imag.clone(),
            amplitude: driven.amplitude,
            omega: driven.omega,
            steps_per_cycle: STEPS,
            cycles: s.cycles,
        };
        let h = drive_wall_mode(&mut fluid, &wall, &[]).unwrap();
        let change = if driven.shape_imag.is_none() {
            periodic_response(&h.generalised[0], STEPS, wall.amplitude, wall.omega, f64::MAX)
                .unwrap()
                .cycle_change
        } else {
            let part = |cycle: usize| -> Vec<f64> {
                (0..2)
                    .flat_map(|k| {
                        let steps = cycle * STEPS..(cycle + 1) * STEPS;
                        let times: Vec<f64> = steps.clone().map(|n| (n + 1) as f64 * wall.dt()).collect();
                        let fit = Harmonic::fit(&times, &h.generalised[k][steps], wall.omega).unwrap();
                        [fit.in_phase, fit.quadrature]
                    })
                    .collect()
            };
            let (last, prev) = (part(2), part(1));
            let norm = |v: &mut dyn Iterator<Item = f64>| v.map(|x| x * x).sum::<f64>().sqrt();
            norm(&mut last.iter().zip(&prev).map(|(a, b)| a - b)) / norm(&mut last.iter().copied())
        };
        let r = run_point(&mut build(), p, std::slice::from_ref(&driven), &s, force_digest).unwrap();
        let e = r.modes[0].1.as_ref().expect_err("the history does not repeat");
        let ok = e.contains("not periodic") && e.contains(&format!("is {change:e} ")) && change > s.periodic_tolerance;
        c.row("M4", ok, format!("{}: change {change:e}; message: {e}", driven.name));
    }
    c.finish();
}

#[test]
fn m5_a_mode_that_the_flow_changes_is_flagged() {
    let mut c = Checks::default();
    let (p, s) = (&points()[0], settings());
    for (factor, expected) in [(1.0 + 1e-6, true), (1.0 - 1e-6, false)] {
        // the added mass that lowers the frequency by `change`: sqrt(m/(m + m_a)) = 1 - change
        let change = s.frequency_tolerance * factor;
        let added = MASS[0] * ((1.0 - change).powi(-2) - 1.0);
        let mut fluid = MockBlades::new(|m, _| (-added * OMEGA[m] * OMEGA[m], 0.1));
        let r = run_point(&mut fluid, p, &[mode(0, None)], &s, force_digest).unwrap();
        let r = r.modes[0].1.as_ref().unwrap();
        let text = format!(
            "change {:.9e}: flagged {}, expected {expected}",
            r.frequency_change, r.flagged
        );
        c.row("M5", r.flagged == expected && r.damping > 0.0, text);
    }
    c.finish();
}

#[test]
fn m6_the_same_run_gives_the_same_bits() {
    let mut c = Checks::default();
    let p = &points()[1];
    let modes = [mode(0, None), mode(1, Some(1)), mode(0, Some(2))];
    // the shortest text that reads back as the same number: equal text, equal bits
    let text = |r: &PointResult| format!("{r:?}");
    let all = run(p, &modes);
    c.row("M6", text(&all) == text(&run(p, &modes)), "the run twice".into());
    for (i, m) in modes.iter().enumerate() {
        let alone = run(p, std::slice::from_ref(m));
        let same = format!("{:?}", alone.modes[0]) == format!("{:?}", all.modes[i]) && alone.base == all.base;
        c.row(
            "M6",
            same && alone.modes[0].1.is_ok(),
            format!("{} alone and in the list", m.name),
        );
    }
    c.finish();
}

#[test]
fn m7_a_fluid_that_does_not_come_back_is_refused() {
    let p = &points()[0];
    let mut fluid = MockBlades::at(p);
    fluid.leaves_forces = true;
    let e = run_point(
        &mut fluid,
        p,
        &[mode(0, None), mode(1, None)],
        &settings(),
        force_digest,
    )
    .unwrap_err();
    println!("M7: {e}");
    assert!(e.contains("mode 1") && e.contains("did not come back"), "{e}");
}

#[test]
fn m8_a_base_state_that_does_not_settle_and_wrong_input_are_refused() {
    let mut c = Checks::default();
    let mut s = settings();
    s.base.max_steps = 3;
    let all = run_points(
        &points(),
        &s,
        |p| Ok(MockBlades::at(p)),
        |_, _| Ok(vec![mode(0, None)]),
        force_digest,
    );
    for r in &all {
        let e = r.as_ref().expect_err("three steps are not enough");
        // F_n = F (1 - 2^-n): the last change is (1/8)/(7/8)
        let change: f64 = e
            .split("change by ")
            .nth(1)
            .and_then(|t| t.split(' ').next())
            .and_then(|t| t.parse().ok())
            .unwrap_or(f64::NAN);
        let ok = e.contains("not reached in 3 steps") && (change - 1.0 / 7.0).abs() < 1e-12;
        c.row("M8", ok, e.clone());
    }
    // one point that cannot be built does not stop the other
    let some = run_points(
        &points(),
        &settings(),
        |p| {
            if p.name == "low" {
                Err("no fluid".into())
            } else {
                Ok(MockBlades::at(p))
            }
        },
        |_, _| Ok(vec![mode(0, None)]),
        force_digest,
    );
    let first = some[0].as_ref().expect_err("no fluid");
    c.row(
        "M8",
        first.contains("'low'") && some[1].is_ok(),
        format!("{first}; the next point ran"),
    );
    // an added mass below minus the modal mass; the next mode still has its result
    let p = &points()[0];
    let mut fluid = MockBlades::new(|m, _| ([3.0 * MASS[0] * OMEGA[0] * OMEGA[0], 1.0][m], 0.1));
    let r = run_point(
        &mut fluid,
        p,
        &[mode(0, None), mode(1, None)],
        &settings(),
        force_digest,
    )
    .unwrap();
    let e = r.modes[0].1.as_ref().expect_err("no moving mass");
    c.row(
        "M8",
        e.contains("positive moving mass") && r.modes[1].1.is_ok(),
        e.clone(),
    );
    let (shape, blade) = (blade_shape(0), blade_of());
    let wrong = [
        with_harmonic_index(&shape, None, &blade, 3, 3),
        with_harmonic_index(&shape, None, &blade, 2, 1),
        with_harmonic_index(&shape, None, &blade[1..], 3, 1),
        with_harmonic_index(&shape, Some(&shape[1..]), &blade, 3, 1),
        with_harmonic_index(&shape, None, &blade, 0, 0),
    ];
    for w in wrong {
        let e = w.expect_err("wrong input");
        c.row("M8", e.starts_with("harmonic index"), e);
    }
    c.finish();
}
