//! ADR 1629, F-1512, part 1: one gas-exchange pipe with its two ends (`rcfd_fv::pipe1d`). The names of the tests are the ids of
//! the registered table of checks; the limits are those of ADR 1629, written before the code.

use rcfd_fv::pipe1d::{
    end_flow, End, EndFlow, GasState, Pipe, PipeGas, Profile, Totals, Volume, WarmWall, UNFLANGED_END_CORRECTION,
};
use rcfd_fv::riemann::{ExactRiemann, Gas};
use std::f64::consts::PI;

const AIR: PipeGas = PipeGas::AIR;
const CFL: f64 = 0.8;
/// Pressure of the surroundings, Pa.
const PA: f64 = 1.0e5;

fn gas(p: f64, t: f64, u: f64) -> GasState {
    GasState { p, t, u, y: vec![] }
}

fn outside(p: f64, t: f64) -> Volume {
    Volume { p, t, y: vec![] }
}

fn restricted(area: f64, p: f64, t: f64) -> End {
    End::Opening {
        area,
        outside: outside(p, t),
    }
}

/// Advance to `t_end`; returns the flows of the last step.
fn run(pipe: &mut Pipe, ends: &[End; 2], t_end: f64) -> [EndFlow; 2] {
    let mut t = 0.0;
    loop {
        let dt = pipe.max_dt(CFL, ends);
        let last = t + dt >= t_end;
        let flows = pipe.step(if last { t_end - t } else { dt }, ends).unwrap();
        if last {
            return flows;
        }
        t += dt;
    }
}

/// Mass flow of NASA Glenn, "Mass Flow Choking", Eq. 10, with the Mach number of the pressure ratio, at most 1.
fn nasa_mass_flow(area: f64, p0: f64, t0: f64, back: f64) -> f64 {
    let g = AIR.gamma;
    let mach = (2.0 / (g - 1.0) * ((p0 / back).powf((g - 1.0) / g) - 1.0))
        .sqrt()
        .min(1.0);
    area * p0 / t0.sqrt()
        * (g / AIR.r).sqrt()
        * mach
        * (1.0 + 0.5 * (g - 1.0) * mach * mach).powf(-(g + 1.0) / (g - 1.0) / 2.0)
}

fn relative(a: f64, b: f64) -> f64 {
    (a / b - 1.0).abs()
}

#[test]
fn s1_sod_tube_against_the_exact_solution() {
    let exact = ExactRiemann::new(Gas::AIR, [1.0, 0.0, 1.0], [0.125, 0.0, 0.1]).unwrap();
    let t_end = 0.2;
    let mut errors: Vec<[f64; 3]> = vec![];
    for n in [100usize, 200, 400, 800] {
        // R = 1, so the temperature is p/rho
        let unit = PipeGas { gamma: 1.4, r: 1.0 };
        let mut pipe = Pipe::new(unit, Profile::uniform(1.0, 0.1).unwrap(), n, 0, |x| {
            if x < 0.5 {
                gas(1.0, 1.0, 0.0)
            } else {
                gas(0.1, 0.8, 0.0)
            }
        })
        .unwrap();
        run(&mut pipe, &[End::Closed, End::Closed], t_end);
        let mut e = [0.0; 3];
        for i in 0..n {
            const SUB: usize = 64;
            let mut mean = [0.0; 3];
            for k in 0..SUB {
                let x = (i as f64 + (k as f64 + 0.5) / SUB as f64) / n as f64;
                let s = exact.sample((x - 0.5) / t_end);
                for (m, s) in mean.iter_mut().zip(s) {
                    *m += s / SUB as f64;
                }
            }
            let w = pipe.state(i);
            for (e, (a, b)) in e.iter_mut().zip([w.p / w.t, w.u, w.p].into_iter().zip(mean)) {
                *e += (a - b).abs() / n as f64;
            }
        }
        println!("n {n}: L1 rho {:.4e} u {:.4e} p {:.4e}", e[0], e[1], e[2]);
        errors.push(e);
    }
    let last = errors[3];
    let order = (errors[2][0] / last[0]).log2();
    println!("order of the density error, 400 to 800: {order:.3}");
    assert!(last[0] <= 2.5e-3 && last[1] <= 3.0e-3 && last[2] <= 3.0e-3);
    assert!((0.6..=1.5).contains(&order));
    for w in errors.windows(2) {
        assert!((0..3).all(|k| w[1][k] < w[0][k]), "an error does not fall: {w:?}");
    }
}

/// NACA 1135, Eq. (80): section over the critical section.
fn area_ratio(mach: f64) -> f64 {
    let g = AIR.gamma;
    (2.0 / (g + 1.0) * (1.0 + 0.5 * (g - 1.0) * mach * mach)).powf((g + 1.0) / (2.0 * (g - 1.0))) / mach
}

#[test]
fn s2_steady_flow_through_a_throat_is_of_second_order() {
    let (length, p0) = (0.4, 1.1e5);
    let profile = Profile::new(
        (0..=400)
            .map(|k| {
                let x = k as f64 / 400.0;
                [x * length, 0.040 - 0.003 * (1.0 - (2.0 * PI * x).cos())]
            })
            .collect(),
    )
    .unwrap();
    let g = AIR.gamma;
    let mach_out = (2.0 / (g - 1.0) * ((p0 / PA).powf((g - 1.0) / g) - 1.0)).sqrt();
    let critical = profile.area(length) / area_ratio(mach_out);
    let exact = |x: f64| {
        let (mut lo, mut hi) = (1e-6, 1.0);
        for _ in 0..100 {
            let m = 0.5 * (lo + hi);
            if area_ratio(m) > profile.area(x) / critical {
                lo = m;
            } else {
                hi = m;
            }
        }
        p0 * (1.0 + 0.5 * (g - 1.0) * lo * lo).powf(-g / (g - 1.0))
    };
    let ends = [End::open(outside(p0, 300.0)), End::open(outside(PA, 300.0))];
    let mut errors = vec![];
    for n in [50usize, 100, 200] {
        let mut pipe = Pipe::new(AIR, profile.clone(), n, 0, |_| gas(PA, 300.0, 0.0)).unwrap();
        run(&mut pipe, &ends, 0.1);
        let sum: f64 = (0..n)
            .map(|i| (pipe.state(i).p - exact(pipe.position(i))).abs() * pipe.cell_volume(i))
            .sum();
        let e = sum / profile.volume(0.0, length) / PA;
        println!("n {n}: L1 of the pressure {e:.4e}");
        errors.push(e);
    }
    let order = (errors[1] / errors[2]).log2();
    println!("order, 100 to 200: {order:.3}");
    assert!((1.5..=2.5).contains(&order));
    assert!(errors[2] <= 1e-3);
}

fn waisted() -> Profile {
    Profile::new(vec![[0.0, 0.040], [0.25, 0.030], [0.6, 0.050]]).unwrap()
}

/// A pipe with friction, a warm and burnt half at three times the pressure of the other.
fn burst() -> Pipe {
    let mut pipe = Pipe::new(AIR, waisted(), 200, 1, |x| GasState {
        p: if x < 0.3 { 3.0e5 } else { 1.0e5 },
        t: if x < 0.3 { 900.0 } else { 300.0 },
        u: 0.0,
        y: vec![if x < 0.3 { 1.0 } else { 0.0 }],
    })
    .unwrap();
    pipe.set_friction(0.03).unwrap();
    pipe
}

/// The largest change of mass, energy and species in one step that the flows at the ends do not explain, over the total.
fn worst_imbalance(pipe: &mut Pipe, ends: &[End; 2], steps: usize) -> f64 {
    let mut worst = 0.0f64;
    let mut before = pipe.totals();
    for _ in 0..steps {
        let dt = pipe.max_dt(CFL, ends);
        let [a, b] = pipe.step(dt, ends).unwrap();
        let after = pipe.totals();
        let part = |new: f64, old: f64, flow: f64| ((new - old - dt * flow) / old).abs();
        worst = worst
            .max(part(after.mass, before.mass, a.mass + b.mass))
            .max(part(after.energy, before.energy, a.enthalpy + b.enthalpy))
            .max(part(after.species[0], before.species[0], a.species[0] + b.species[0]));
        before = after;
    }
    worst
}

#[test]
fn c1_a_closed_pipe_keeps_mass_energy_and_species() {
    let mut pipe = burst();
    let Totals { mass, energy, species } = pipe.totals();
    let worst = worst_imbalance(&mut pipe, &[End::Closed, End::Closed], 1000);
    let end = pipe.totals();
    println!("largest change in a step {worst:.2e}");
    println!(
        "after 1000 steps: mass {:.2e} energy {:.2e} species {:.2e}",
        relative(end.mass, mass),
        relative(end.energy, energy),
        relative(end.species[0], species[0])
    );
    assert!(worst <= 1e-12);
}

/// A cylinder that blows down hot and burnt into the start, a low pressure behind a restriction at the end.
fn blow_down() -> [End; 2] {
    [
        End::Opening {
            area: 0.3 * waisted().area(0.0),
            outside: Volume {
                p: 8.0e5,
                t: 1200.0,
                y: vec![1.0],
            },
        },
        End::Opening {
            area: 0.5 * waisted().area(0.6),
            outside: Volume {
                p: 0.5e5,
                t: 300.0,
                y: vec![0.0],
            },
        },
    ]
}

#[test]
fn c2_what_the_pipe_gains_is_what_the_ends_report() {
    let worst = worst_imbalance(&mut burst(), &blow_down(), 1000);
    println!("largest imbalance in a step {worst:.2e}");
    assert!(worst <= 1e-12);
}

#[test]
fn c3_gas_at_rest_stays_at_rest_where_the_section_changes() {
    let mut pipe = Pipe::new(AIR, waisted(), 200, 0, |_| gas(PA, 300.0, 0.0)).unwrap();
    let ends = [End::Closed, End::Closed];
    let mut worst = 0.0f64;
    for _ in 0..1000 {
        pipe.step(pipe.max_dt(CFL, &ends), &ends).unwrap();
        for i in 0..pipe.cells() {
            worst = worst.max(pipe.state(i).u.abs() / AIR.sound_speed(300.0));
        }
    }
    println!("largest velocity over the speed of sound {worst:.2e}");
    assert!(worst <= 1e-12);
}

/// Frequency of the first mode from five periods of the pressure in `probe`, started from the mode `shape` at rest.
fn resonance(profile: Profile, ends: [End; 2], probe: usize, shape: impl Fn(f64) -> f64) -> f64 {
    let g = AIR.gamma;
    let mut pipe = Pipe::new(AIR, profile, 100, 0, |x| {
        let p = PA * (1.0 + 1e-3 * shape(x));
        gas(p, 300.0 * (p / PA).powf((g - 1.0) / g), 0.0)
    })
    .unwrap();
    let (mut t, mut old) = (0.0, pipe.state(probe).p - PA);
    let mut crossings = vec![];
    while crossings.len() < 11 {
        let dt = pipe.max_dt(CFL, &ends);
        pipe.step(dt, &ends).unwrap();
        let new = pipe.state(probe).p - PA;
        if (new > 0.0) != (old > 0.0) {
            crossings.push(t + dt * old / (old - new));
        }
        t += dt;
        old = new;
        assert!(t < 1.0, "no resonance: {} crossings", crossings.len());
    }
    5.0 / (crossings[10] - crossings[0])
}

fn open_air() -> End {
    End::open(outside(PA, 300.0))
}

#[test]
fn r1_closed_open_pipe_resonates_at_a_quarter_wave() {
    let f = resonance(
        Profile::uniform(1.0, 0.04).unwrap(),
        [End::Closed, open_air()],
        0,
        |x| (0.5 * PI * x).cos(),
    );
    let exact = AIR.sound_speed(300.0) / 4.0;
    println!("{f:.4} Hz against {exact:.4}: {:.2e}", relative(f, exact));
    assert!(relative(f, exact) <= 0.01);
}

#[test]
fn r2_open_open_pipe_resonates_at_a_half_wave() {
    let f = resonance(
        Profile::uniform(1.0, 0.04).unwrap(),
        [open_air(), open_air()],
        50,
        |x| (PI * x).sin(),
    );
    let exact = AIR.sound_speed(300.0) / 2.0;
    println!("{f:.4} Hz against {exact:.4}: {:.2e}", relative(f, exact));
    assert!(relative(f, exact) <= 0.01);
}

#[test]
fn r3_the_end_correction_lowers_the_resonance_as_published() {
    let (length, radius) = (0.5, 0.02);
    let profile = Profile::uniform(length, 2.0 * radius)
        .unwrap()
        .lengthened(0.0, UNFLANGED_END_CORRECTION)
        .unwrap();
    let longer = length + 0.612701 * radius;
    let f = resonance(profile, [End::Closed, open_air()], 0, |x| (0.5 * PI * x / longer).cos());
    let c = AIR.sound_speed(300.0);
    let (with, without) = (relative(f, c / (4.0 * longer)), relative(f, c / (4.0 * length)));
    println!("{f:.4} Hz: {with:.2e} from c/(4(L + d)), {without:.2e} from c/(4L)");
    assert!(with <= 0.01);
    assert!(without >= 0.02);
}

#[test]
fn n1_inflow_through_a_restriction_is_the_isentropic_orifice() {
    let profile = Profile::uniform(0.5, 0.04).unwrap();
    let a = 0.3 * profile.area(0.0);
    for ratio in [0.8, 0.4] {
        let p0 = PA / ratio;
        let ends = [restricted(a, p0, 300.0), open_air()];
        let mut pipe = Pipe::new(AIR, profile.clone(), 50, 0, |_| gas(PA, 300.0, 0.0)).unwrap();
        let [start, end] = run(&mut pipe, &ends, 0.2);
        // without friction the pipe has the pressure of the surroundings throughout
        let exact = nasa_mass_flow(a, p0, 300.0, PA);
        println!(
            "ratio {ratio}: {:.8} kg/s, {:.2e} from the orifice; out {:.2e}",
            start.mass,
            relative(start.mass, exact),
            relative(-end.mass, exact)
        );
        assert!(relative(start.mass, exact) <= 1e-6);
        assert!(relative(-end.mass, exact) <= 1e-6);
    }
}

#[test]
fn n2_outflow_through_a_restriction_is_the_isentropic_orifice() {
    let profile = Profile::uniform(0.5, 0.04).unwrap();
    let a = 0.3 * profile.area(0.0);
    let p0 = 2.0e5;
    for ratio in [0.8, 0.4] {
        let ends = [End::open(outside(p0, 300.0)), restricted(a, ratio * p0, 300.0)];
        let mut pipe = Pipe::new(AIR, profile.clone(), 50, 0, |_| gas(p0, 300.0, 0.0)).unwrap();
        let [start, end] = run(&mut pipe, &ends, 0.2);
        // without friction the total pressure of the volume arrives at the restriction
        let exact = nasa_mass_flow(a, p0, 300.0, ratio * p0);
        println!(
            "ratio {ratio}: {:.8} kg/s, {:.2e} from the orifice; in {:.2e}",
            -end.mass,
            relative(-end.mass, exact),
            relative(start.mass, exact)
        );
        assert!(relative(-end.mass, exact) <= 1e-6);
        assert!(relative(start.mass, exact) <= 1e-6);
    }
}

/// A steady flow through a pipe of 1 m by 20 mm with a friction factor of 0.02, so that `f L/D = 1`.
fn rough_pipe(wall: Option<WarmWall>) -> Pipe {
    let mut pipe = Pipe::new(AIR, Profile::uniform(1.0, 0.02).unwrap(), 200, 0, |_| {
        gas(PA, 300.0, 0.0)
    })
    .unwrap();
    pipe.set_friction(0.02).unwrap();
    pipe.set_wall(wall).unwrap();
    run(&mut pipe, &[End::open(outside(1.3e5, 300.0)), open_air()], 0.3);
    pipe
}

#[test]
fn f1_friction_follows_fanno() {
    let pipe = rough_pipe(None);
    let g = AIR.gamma;
    // Cimbala, ME 420, Lecture 33, Eq. (7): f L*/D; the difference of two of them is Eq. (6)
    let to_choking = |i: usize| {
        let w = pipe.state(i);
        let m2 = (w.u / AIR.sound_speed(w.t)).powi(2);
        (1.0 - m2) / (g * m2) + (g + 1.0) / (2.0 * g) * ((g + 1.0) * m2 / (2.0 + (g - 1.0) * m2)).ln()
    };
    let last = pipe.cells() - 1;
    let exact = 0.02 * (pipe.position(last) - pipe.position(0)) / 0.02;
    let got = to_choking(0) - to_choking(last);
    println!("f L/D {got:.6} against {exact:.6}: {:.2e}", relative(got, exact));
    assert!(relative(got, exact) <= 1e-3);
}

#[test]
fn f2_a_warm_wall_follows_the_analogy() {
    let wall = WarmWall { t: 500.0, prandtl: 0.7 };
    let pipe = rough_pipe(Some(wall));
    let difference = |i: usize| {
        let w = pipe.state(i);
        wall.t - w.t - 0.5 * w.u * w.u / AIR.cp()
    };
    let last = pipe.cells() - 1;
    let stanton = 0.02 / 8.0 * 0.7f64.powf(-2.0 / 3.0);
    let exact = (-4.0 * stanton * (pipe.position(last) - pipe.position(0)) / 0.02).exp();
    let got = difference(last) / difference(0);
    println!("{got:.6} against {exact:.6}: {:.2e}", relative(got, exact));
    assert!(relative(got, exact) <= 1e-3);
}

#[test]
fn t1_t2_fresh_gas_drives_burnt_gas_without_mixing_it() {
    let (n, u) = (200usize, 50.0);
    let g = AIR.gamma;
    let mut pipe = Pipe::new(AIR, Profile::uniform(1.0, 0.04).unwrap(), n, 1, |_| GasState {
        p: PA,
        t: 1200.0,
        u,
        y: vec![1.0],
    })
    .unwrap();
    // the volume whose gas enters at 300 K, 50 m/s and the pressure of the surroundings
    let t0 = 300.0 + 0.5 * u * u / AIR.cp();
    let ends = [
        End::open(Volume {
            p: PA * (t0 / 300.0f64).powf(g / (g - 1.0)),
            t: t0,
            y: vec![0.0],
        }),
        End::open(Volume {
            p: PA,
            t: 300.0,
            y: vec![0.0],
        }),
    ];
    let t_end = 0.5 / u;
    let (mut t, mut beyond, mut uneven) = (0.0, 0.0f64, 0.0f64);
    while t < t_end {
        let dt = pipe.max_dt(CFL, &ends).min(t_end - t);
        pipe.step(dt, &ends).unwrap();
        t += dt;
        for i in 0..n {
            let w = pipe.state(i);
            beyond = beyond.max(-w.y[0]).max(w.y[0] - 1.0);
            uneven = uneven.max(relative(w.p, PA)).max(relative(w.u, u));
        }
    }
    let smeared: f64 = (0..n)
        .map(|i| (pipe.state(i).y[0] - if i < n / 2 { 0.0 } else { 1.0 }).abs() / n as f64)
        .sum();
    println!("L1 of the burnt fraction {smeared:.4e}; beyond 0 to 1 by {beyond:.2e}; p and u uneven by {uneven:.2e}");
    assert!(smeared <= 0.0195);
    assert!(beyond <= 1e-12);
    assert!(uneven <= 1e-9);
}

#[test]
fn g1_a_flow_worked_out_by_the_caller_gives_the_same_pipe() {
    let ends = blow_down();
    let (mut own, mut given) = (burst(), burst());
    let areas = own.end_areas();
    for _ in 0..1000 {
        let dt = own.max_dt(CFL, &ends);
        own.step(dt, &ends).unwrap();
        given
            .step_with(dt, |_, inside| {
                [0, 1].map(|k| {
                    let EndFlow {
                        mass,
                        enthalpy,
                        species,
                        ..
                    } = end_flow(AIR, &inside[k], areas[k], &ends[k]).unwrap();
                    End::Flow {
                        mass,
                        enthalpy,
                        species,
                    }
                })
            })
            .unwrap();
    }
    let mut worst = 0.0f64;
    for i in 0..own.cells() {
        let (a, b) = (own.state(i), given.state(i));
        worst = worst
            .max(relative(b.p, a.p))
            .max(relative(b.t, a.t))
            .max((b.u - a.u).abs() / AIR.sound_speed(a.t))
            .max((b.y[0] - a.y[0]).abs());
    }
    println!("largest difference {worst:.2e}");
    assert!(worst <= 1e-8);
}

#[test]
fn g2_the_pipe_gains_the_flow_it_is_given() {
    let mut pipe = Pipe::new(AIR, waisted(), 200, 1, |_| GasState {
        p: PA,
        t: 300.0,
        u: 0.0,
        y: vec![0.2],
    })
    .unwrap();
    let (mut t, mut worst) = (0.0f64, 0.0f64);
    let mut before = pipe.totals();
    for _ in 0..1000 {
        // hot burnt gas in half sines of 2 ms, a steady small flow out
        let into = 0.05 * (PI * t / 2e-3).sin().max(0.0);
        let ends = [(into, 900.0, 1.0), (-0.01, 300.0, 0.2)].map(|(mass, t0, y)| End::Flow {
            mass,
            enthalpy: mass * AIR.cp() * t0,
            species: vec![mass * y],
        });
        let dt = 0.5 * pipe.max_dt(CFL, &ends);
        pipe.step(dt, &ends).unwrap();
        t += dt;
        let after = pipe.totals();
        let mass = into - 0.01;
        let enthalpy = AIR.cp() * (into * 900.0 - 0.01 * 300.0);
        let burnt = into - 0.01 * 0.2;
        let part = |new: f64, old: f64, flow: f64| ((new - old - dt * flow) / old).abs();
        worst = worst
            .max(part(after.mass, before.mass, mass))
            .max(part(after.energy, before.energy, enthalpy))
            .max(part(after.species[0], before.species[0], burnt));
        before = after;
    }
    println!("largest imbalance in a step {worst:.2e}");
    assert!(worst <= 1e-12);
}

#[test]
fn g3_a_flow_that_cannot_be_is_refused() {
    let mut pipe = Pipe::new(AIR, waisted(), 20, 1, |_| GasState {
        p: PA,
        t: 300.0,
        u: 0.0,
        y: vec![0.0],
    })
    .unwrap();
    let held = pipe.totals();
    // from rest the sonic state behind the wave has 2/(gamma + 1) of the speed of sound
    let s: f64 = 2.0 / 2.4;
    let sonic = PA / (AIR.r * 300.0) * s.powi(5) * AIR.sound_speed(300.0) * s * pipe.end_areas()[1];
    let flow = |mass: f64, enthalpy: f64, species: f64| End::Flow {
        mass,
        enthalpy,
        species: vec![species],
    };
    let h = AIR.cp() * 300.0;
    let error = pipe
        .step(1e-6, &[End::Closed, flow(-2.0 * sonic, -2.0 * sonic * h, 0.0)])
        .unwrap_err();
    assert!(error.to_string().contains("can leave"), "{error}");
    for bad in [
        flow(0.0, 1.0, 0.0),
        flow(1e-3, -1.0, 0.0),
        flow(1e-3, 1e-3 * h, 2e-3),
        flow(f64::NAN, 1.0, 0.0),
    ] {
        assert!(pipe.step(1e-6, &[bad.clone(), End::Closed]).is_err(), "{bad:?}");
    }
    assert_eq!(held, pipe.totals());
    pipe.step(1e-6, &[End::Closed, flow(-0.99 * sonic, -0.99 * sonic * h, 0.0)])
        .unwrap();
}

#[test]
fn b1_the_same_input_gives_the_same_bits() {
    let bits = || {
        let mut pipe = burst();
        run(&mut pipe, &blow_down(), 5e-3);
        (0..pipe.cells())
            .flat_map(|i| {
                let w = pipe.state(i);
                [w.p, w.t, w.u, w.y[0]].map(f64::to_bits)
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(bits(), bits());
}

#[test]
fn v1_time_of_a_step_is_reported() {
    let mut pipe = Pipe::new(AIR, Profile::uniform(6.0, 0.04).unwrap(), 1500, 1, |x| GasState {
        p: PA * (1.0 + 0.2 * (PI * x).sin()),
        t: 600.0,
        u: 0.0,
        y: vec![0.5],
    })
    .unwrap();
    let ends = [End::Closed, End::Closed];
    let start = std::time::Instant::now();
    for _ in 0..1000 {
        pipe.step(pipe.max_dt(CFL, &ends), &ends).unwrap();
    }
    let step = start.elapsed().as_secs_f64() / 1000.0;
    println!(
        "{step:.3e} s for a step of 1500 cells, one thread; {:.3} microseconds per cell and stage",
        step / 3000.0 * 1e6
    );
}

/// Not in the table of ADR 1629: the limits of the end that follow from its equations.
#[test]
fn the_end_reaches_its_limits() {
    let flow = |g, inside: &GasState, area, end: &End| end_flow(g, inside, area, end).unwrap();
    let area = 1e-3;
    let inside = gas(1.2e5, 400.0, 30.0);
    // fully open and subsonic: the pressure outside; closed or shut: a wall
    let open = flow(AIR, &inside, area, &End::open(outside(PA, 300.0)));
    assert!(relative(open.pressure, PA) <= 1e-12 && open.mass < 0.0);
    let wall = flow(AIR, &inside, area, &End::Closed);
    assert_eq!(wall, flow(AIR, &inside, area, &restricted(0.0, PA, 300.0)));
    assert_eq!((wall.mass, wall.enthalpy), (0.0, 0.0));
    assert!(wall.pressure > inside.p);
    // choked: less pressure outside changes nothing
    let choked = |p: f64| flow(AIR, &gas(4e5, 400.0, 0.0), area, &restricted(0.5 * area, p, 300.0));
    assert!(relative(choked(1e5).mass, choked(2e4).mass) <= 1e-12);
    // a supersonic outflow does not know what is outside
    let fast = gas(2e5, 300.0, 700.0);
    let swept = flow(AIR, &fast, area, &End::open(outside(PA, 300.0)));
    assert!(relative(-swept.mass, 2e5 / (AIR.r * 300.0) * 700.0 * area) <= 1e-12);
    // an inflow into an almost empty pipe is sonic with the choked mass flow
    let sonic = flow(AIR, &gas(1e3, 300.0, 0.0), area, &End::open(outside(PA, 300.0)));
    assert!(relative(sonic.mass, nasa_mass_flow(area, PA, 300.0, 1e3)) <= 1e-12);
}

#[test]
fn bad_input_is_refused() {
    let pipe = |cells, p: f64, y: Vec<f64>| {
        Pipe::new(AIR, waisted(), cells, 1, move |_| GasState {
            p,
            t: 300.0,
            u: 0.0,
            y: y.clone(),
        })
    };
    assert!(pipe(3, PA, vec![0.0]).is_err());
    assert!(pipe(10, -1.0, vec![0.0]).is_err());
    assert!(pipe(10, PA, vec![1.5]).is_err());
    assert!(pipe(10, PA, vec![]).is_err());
    assert!(Profile::new(vec![[0.0, 0.04], [0.0, 0.04]]).is_err());
    assert!(Profile::uniform(1.0, 0.0).is_err());
    let mut good = pipe(10, PA, vec![0.0]).unwrap();
    assert!(good.set_friction(f64::NAN).is_err());
    let before = good.totals();
    assert!(
        good.step(1e-6, &[End::Closed, restricted(1e-4, PA, 300.0)]).is_err(),
        "no species given"
    );
    // far too large a step is reported, and the pipe keeps its state
    let mut strong = burst();
    let held = strong.totals();
    assert!(strong.step(1.0, &[End::Closed, End::Closed]).is_err());
    assert_eq!(held, strong.totals());
    assert_eq!(before, good.totals());
}
