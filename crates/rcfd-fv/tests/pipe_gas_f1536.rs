//! ADR 1641, F-1536: gas properties by composition and temperature in the gas-exchange pipes. The names of the tests are the
//! ids of the registered table of checks; the limits are those of ADR 1641, written before the code. All rows are verification;
//! none compares with a measured pipe.

use rcfd_core::gas::{Gas, Mixture};
use rcfd_fv::pipe1d::{End, EndFlow, GasState, IntoMixture, Pipe, PipeGas, Profile, Volume};
use rcfd_fv::pipe_network::{CallerEnd, Link, Network, Node};
use rcfd_fv::riemann::{to_prim, Gas as Euler, Prim, RiemannSolver};
use std::f64::consts::PI;
use std::io::Write;
use std::path::Path;

const AIR: PipeGas = PipeGas::AIR;
const CFL: f64 = 0.8;
/// Pressure of the surroundings, Pa.
const PA: f64 = 1.0e5;

/// Print a number and leave it where a hosted check uploads its logs, if that folder is there.
fn note(line: &str) {
    println!("{line}");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for folder in ["pr-out", "gate-out"].map(|f| root.join(f)) {
        if folder.is_dir() {
            let file = folder.join("pipe_gas_f1536.txt");
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(file)
                .unwrap();
            writeln!(file, "{line}").unwrap();
        }
    }
}

fn relative(a: f64, b: f64) -> f64 {
    (a / b - 1.0).abs()
}

/// A gas from its molar mass in g/mol and `cp/R` below and above 1000 K.
fn species(molar: f64, below: [f64; 5], above: [f64; 5]) -> Gas {
    let r = 8.314_462_618_153_24 / (molar * 1e-3);
    Gas::new(r, 1000.0, below.map(|c| c * r), above.map(|c| c * r)).unwrap()
}

/// Air and the burnt gas of CH1.85 with just enough air, 3.76 N2 for each O2. Coefficients: NASA TM-4513 (1993), Table II,
/// pages 19 (CO2), 32 (H2O), 39 (N2) and 42 (O2).
fn fresh_and_burnt() -> [Gas; 2] {
    let n2 = species(
        28.01348,
        [
            3.53100528,
            -1.23660987e-4,
            -5.02999437e-7,
            2.43530612e-9,
            -1.40881235e-12,
        ],
        [
            2.95257626,
            1.39690057e-3,
            -4.92631691e-7,
            7.86010367e-11,
            -4.60755321e-15,
        ],
    );
    let o2 = species(
        31.9988,
        [
            3.78245636,
            -2.99673415e-3,
            9.84730200e-6,
            -9.68129508e-9,
            3.24372836e-12,
        ],
        [
            3.66096083,
            6.56365523e-4,
            -1.41149485e-7,
            2.05797658e-11,
            -1.29913248e-15,
        ],
    );
    let h2o = species(
        18.01528,
        [
            4.19864056,
            -2.03643410e-3,
            6.52040211e-6,
            -5.48797062e-9,
            1.77197817e-12,
        ],
        [
            2.67703787,
            2.97318329e-3,
            -7.73769690e-7,
            9.44336689e-11,
            -4.26900959e-15,
        ],
    );
    let co2 = species(
        44.0098,
        [
            2.35677352,
            8.98459677e-3,
            -7.12356269e-6,
            2.45919022e-9,
            -1.43699548e-13,
        ],
        [
            4.63659493,
            2.74131991e-3,
            -9.95828531e-7,
            1.60373011e-10,
            -9.16103468e-15,
        ],
    );
    let mass = [44.0098, 0.925 * 18.01528, 1.4625 * 3.76 * 28.01348];
    let all: f64 = mass.iter().sum();
    let burnt = Mixture::new(n2, &[co2, h2o])
        .unwrap()
        .at(&[mass[0] / all, mass[1] / all]);
    [n2.mixed(&o2, 0.233).unwrap(), burnt]
}

/// Fresh gas with burnt gas as its one carried species.
fn mixture() -> Mixture {
    let [air, burnt] = fresh_and_burnt();
    Mixture::new(air, &[burnt]).unwrap()
}

fn gas(p: f64, t: f64, u: f64, burnt: f64) -> GasState {
    GasState {
        p,
        t,
        u,
        y: vec![burnt],
    }
}

fn volume(p: f64, t: f64, burnt: f64) -> Volume {
    Volume { p, t, y: vec![burnt] }
}

/// The digits read from the scanned table: both ranges meet at 1000 K, and the numbers of ADR 1641 follow.
#[test]
fn the_test_gases_are_those_of_the_registration() {
    let [air, burnt] = fresh_and_burnt();
    for g in [air, burnt] {
        assert!(relative(g.cp(1000.0), g.cp(1000.0 + 1e-9)) <= 1e-7);
    }
    assert!((burnt.r() - 287.47).abs() <= 0.01);
    assert!((burnt.sound_speed(900.0) - 580.24).abs() <= 0.01);
    assert!((air.sound_speed(300.0) - 347.72).abs() <= 0.01);
}

/// The scheme of ADR 1629 for one constant gas in a uniform pipe whose ends stay at rest, written out with the HLLC flux of
/// `riemann.rs`: density, momentum, energy and species mass per volume.
struct Plain {
    dx: f64,
    q: Vec<[f64; 4]>,
}

impl Plain {
    fn prim(q: &[f64; 4]) -> (Prim, f64) {
        (
            to_prim(Euler { gamma: AIR.gamma }, &[q[0], q[1], 0.0, 0.0, q[2]]),
            q[3] / q[0],
        )
    }

    fn stage(&self, now: &[[f64; 4]], next: &mut [[f64; 4]], dt: f64) {
        let n = now.len();
        let w: Vec<[f64; 4]> = now
            .iter()
            .map(|q| {
                let (w, y) = Self::prim(q);
                [w.rho, w.u[0], w.p, y]
            })
            .collect();
        let slope = |i: usize| -> [f64; 4] {
            if i == 0 || i == n - 1 {
                return [0.0; 4];
            }
            std::array::from_fn(|k| {
                let (a, b) = (w[i][k] - w[i - 1][k], w[i + 1][k] - w[i][k]);
                if a * b <= 0.0 {
                    0.0
                } else {
                    2.0 * a * b / (a + b)
                }
            })
        };
        let at = |i: usize, side: f64| -> [f64; 4] {
            let s = slope(i);
            std::array::from_fn(|k| w[i][k] + 0.5 * side * s[k])
        };
        let state = |v: &[f64; 4]| Prim {
            rho: v[0],
            u: [v[1], 0.0, 0.0],
            p: v[2],
        };
        let flux: Vec<[f64; 4]> = (0..=n)
            .map(|face| {
                if face == 0 || face == n {
                    return [0.0, w[if face == 0 { 0 } else { n - 1 }][2], 0.0, 0.0];
                }
                let (l, r) = (at(face - 1, 1.0), at(face, -1.0));
                let gas = Euler { gamma: AIR.gamma };
                let f = RiemannSolver::Hllc.flux(gas, &state(&l), &state(&r), [1.0, 0.0, 0.0]);
                [f[0], f[1], f[4], f[0] * if f[0] >= 0.0 { l[3] } else { r[3] }]
            })
            .collect();
        for i in 0..n {
            for k in 0..4 {
                next[i][k] += dt / self.dx * (flux[i][k] - flux[i + 1][k]);
            }
        }
    }

    fn step(&mut self, dt: f64) {
        let old = self.q.clone();
        let mut next = old.clone();
        self.stage(&old, &mut next, dt);
        let first = next.clone();
        self.stage(&first, &mut next, dt);
        for (q, (a, b)) in self.q.iter_mut().zip(old.iter().zip(&next)) {
            *q = std::array::from_fn(|k| 0.5 * (a[k] + b[k]));
        }
    }
}

#[test]
fn e1_the_constant_gas_follows_the_scheme_of_adr_1629() {
    let (length, n) = (4.0, 400);
    let start = |x: f64| {
        let bump = (-0.5 * ((x - 2.0) / 0.1).powi(2)).exp();
        gas(PA * (1.0 + 0.5 * bump), 300.0 * (1.0 + 0.2 * bump), 60.0 * bump, bump)
    };
    let mut pipe = Pipe::new(AIR, Profile::uniform(length, 0.04).unwrap(), n, 1, start).unwrap();
    let mut plain = Plain {
        dx: length / n as f64,
        q: (0..n)
            .map(|i| {
                let a = start((i as f64 + 0.5) * length / n as f64);
                let rho = a.p / (AIR.r * a.t);
                let energy = a.p / (AIR.gamma - 1.0) + 0.5 * rho * a.u * a.u;
                [rho, rho * a.u, energy, rho * a.y[0]]
            })
            .collect(),
    };
    let ends = [End::Closed, End::Closed];
    for _ in 0..200 {
        let dt = pipe.max_dt(CFL, &ends);
        pipe.step(dt, &ends).unwrap();
        plain.step(dt);
    }
    let mut worst = 0.0f64;
    let mut moved = 0.0f64;
    for (i, q) in plain.q.iter().enumerate() {
        let ((w, y), a) = (Plain::prim(q), pipe.state(i));
        worst = worst
            .max(relative(a.p, w.p))
            .max(relative(a.t, w.p / (AIR.r * w.rho)))
            .max((a.u - w.u[0]).abs() / AIR.sound_speed(a.t))
            .max((a.y[0] - y).abs());
        moved = moved.max(relative(a.p, PA));
    }
    note(&format!("E1 largest difference {worst:.2e}, wave of {moved:.2e} p"));
    assert_eq!(pipe.energy_made(), 0.0);
    assert!(moved > 0.05);
    assert!(worst <= 1e-12);
}

/// Hot gas in a plenum behind a restriction, a junction, a throttle; the last ends closed or open to the air.
fn network(gas_of: impl IntoMixture, open: bool) -> Network {
    let mixture = gas_of.into_mixture().unwrap();
    let last = if open {
        Node::Surroundings(volume(PA, 300.0, 0.0))
    } else {
        Node::Closed
    };
    let nodes = vec![
        Node::Plenum {
            volume: 1e-3,
            start: volume(3e5, 1200.0, 1.0),
        },
        Node::Junction,
        Node::Throttle { area: 4e-4 },
        last,
    ];
    let pipe = |points: Vec<[f64; 2]>, p: f64, t: f64, y: f64| {
        let mut pipe = Pipe::new(&mixture, Profile::new(points).unwrap(), 40, 1, |_| gas(p, t, 0.0, y)).unwrap();
        pipe.set_friction(0.02).unwrap();
        pipe
    };
    let restricted = Link { node: 0, opening: 3e-4 };
    let pipes = vec![
        (
            pipe(vec![[0.0, 0.03], [0.4, 0.04]], 1.5e5, 900.0, 1.0),
            [restricted, Link::open(1)],
        ),
        (
            pipe(vec![[0.0, 0.03], [0.3, 0.03]], PA, 300.0, 0.0),
            [1, 2].map(Link::open),
        ),
        (
            pipe(vec![[0.0, 0.04], [0.5, 0.03]], 1.2e5, 500.0, 0.3),
            [1, 3].map(Link::open),
        ),
        (
            pipe(vec![[0.0, 0.03], [0.4, 0.05]], PA, 300.0, 0.0),
            [2, 3].map(Link::open),
        ),
    ];
    Network::new(nodes, pipes).unwrap()
}

/// All states of a network, plenum last.
fn states(network: &Network) -> Vec<GasState> {
    let mut all: Vec<GasState> = network
        .pipes()
        .iter()
        .flat_map(|p| (0..p.cells()).map(|i| p.state(i)))
        .collect();
    let Volume { p, t, y } = network.plenum(0).unwrap();
    all.push(GasState { p, t, u: 0.0, y });
    all
}

#[test]
fn e3_a_constant_gas_is_the_same_as_two_equal_parts() {
    let part = Gas::constant(AIR.gamma, AIR.r).unwrap();
    let mut one = network(AIR, true);
    let mut two = network(Mixture::new(part, &[part]).unwrap(), true);
    for _ in 0..500 {
        let dt = one.max_dt(CFL, 0.0);
        one.step(dt).unwrap();
        two.step(dt).unwrap();
    }
    let mut worst = 0.0f64;
    for (a, b) in states(&one).iter().zip(&states(&two)) {
        worst = worst
            .max(relative(b.p, a.p))
            .max(relative(b.t, a.t))
            .max((b.u - a.u).abs() / AIR.sound_speed(a.t))
            .max((b.y[0] - a.y[0]).abs());
    }
    note(&format!("E3 largest difference {worst:.2e}"));
    assert!(worst <= 1e-10);
}

/// The flow of gas at `p`, `t` and the velocity `u` through the section `area`, for an end of the caller.
fn flow_of(own: &Gas, p: f64, t: f64, u: f64, area: f64, burnt: f64) -> End {
    let mass = p / (own.r() * t) * u * area;
    End::Flow {
        mass,
        enthalpy: mass * (own.enthalpy(t) + 0.5 * u * u),
        species: vec![mass * burnt],
    }
}

const DRIFT: f64 = 50.0;

/// Air at 300 K pushes burnt gas at 1200 K along half the pipe. Returns the largest relative departure of pressure and velocity
/// and the energy made over `p A dx`.
fn contact(cells: usize) -> (f64, f64) {
    let [air, _] = fresh_and_burnt();
    let mut pipe = Pipe::new(mixture(), Profile::uniform(1.0, 0.04).unwrap(), cells, 1, |x| {
        if x < 0.25 {
            gas(PA, 300.0, DRIFT, 0.0)
        } else {
            gas(PA, 1200.0, DRIFT, 1.0)
        }
    })
    .unwrap();
    let area = pipe.end_areas()[0];
    let ends = [
        flow_of(&air, PA, 300.0, DRIFT, area, 0.0),
        End::open(volume(PA, 1200.0, 1.0)),
    ];
    let (mut t, mut uneven) = (0.0, 0.0f64);
    while t < 0.5 / DRIFT {
        let dt = pipe.max_dt(CFL, &ends);
        pipe.step(dt, &ends).unwrap();
        t += dt;
        for i in 0..cells {
            let w = pipe.state(i);
            uneven = uneven.max(relative(w.p, PA)).max(relative(w.u, DRIFT));
        }
    }
    (uneven, pipe.energy_made() / (PA * area / cells as f64))
}

#[test]
fn k1_a_contact_makes_no_pressure_wave() {
    let (uneven, _) = contact(200);
    note(&format!("K1 pressure and velocity uneven by {uneven:.2e}"));
    assert!(uneven <= 1e-9);
}

#[test]
fn b3_the_energy_a_contact_costs_falls_with_the_cells() {
    let made = [100, 200, 400].map(|n| contact(n).1);
    note(&format!("B3 energy made over p A dx on 100, 200, 400 cells {made:.3?}"));
    assert!(made[1].abs() <= 3.0);
    // in joules, dx halves at each doubling
    assert!(made[1].abs() / 2.0 < made[0].abs() && made[2].abs() / 2.0 < made[1].abs());
}

#[test]
fn k2_a_contact_passes_an_end_and_a_junction() {
    let [_, burnt] = fresh_and_burnt();
    let pipe = || {
        Pipe::new(mixture(), Profile::uniform(0.5, 0.04).unwrap(), 100, 1, |_| {
            gas(PA, 300.0, DRIFT, 0.0)
        })
        .unwrap()
    };
    let nodes = vec![Node::Caller, Node::Junction, Node::Surroundings(volume(PA, 300.0, 0.0))];
    let pipes = vec![(pipe(), [0, 1].map(Link::open)), (pipe(), [1, 2].map(Link::open))];
    let mut network = Network::new(nodes, pipes).unwrap();
    let (mut t, mut uneven) = (0.0, 0.0f64);
    while t < 0.75 / DRIFT {
        let dt = network.max_dt(CFL, 1200.0);
        network
            .step_with(dt, |_, at: &[CallerEnd]| {
                vec![flow_of(&burnt, PA, 1200.0, DRIFT, at[0].area, 1.0)]
            })
            .unwrap();
        t += dt;
        for pipe in network.pipes() {
            for i in 0..pipe.cells() {
                let w = pipe.state(i);
                uneven = uneven.max(relative(w.p, PA)).max(relative(w.u, DRIFT));
            }
        }
    }
    let arrived = network.pipes()[1].state(25).y[0];
    note(&format!("K2 pressure and velocity uneven by {uneven:.2e}"));
    assert!(arrived > 0.99, "{arrived}");
    assert!(uneven <= 1e-6);
}

#[test]
fn w1_a_small_wave_in_burnt_gas_has_the_speed_of_the_closed_form() {
    let [_, burnt] = fresh_and_burnt();
    let t0 = 900.0;
    let (cp, r) = (burnt.cp(t0), burnt.r());
    let c = (cp / (cp - r) * r * t0).sqrt();
    let rho = PA / (r * t0);
    let mut pipe = Pipe::new(mixture(), Profile::uniform(1.5, 0.04).unwrap(), 600, 1, |x| {
        let dp = 1e-4 * PA * (-0.5 * ((x - 0.25) / 0.04).powi(2)).exp();
        gas(PA + dp, t0 * (1.0 + r / cp * dp / PA), dp / (rho * c), 1.0)
    })
    .unwrap();
    let centre = |pipe: &Pipe| {
        let dp: Vec<f64> = (0..pipe.cells()).map(|i| pipe.state(i).p - PA).collect();
        let moment: f64 = dp.iter().enumerate().map(|(i, p)| p * pipe.position(i)).sum();
        moment / dp.iter().sum::<f64>()
    };
    let before = centre(&pipe);
    let ends = [End::Closed, End::Closed];
    let mut t = 0.0;
    while t < 1.0 / c {
        let dt = pipe.max_dt(CFL, &ends);
        pipe.step(dt, &ends).unwrap();
        t += dt;
    }
    let speed = (centre(&pipe) - before) / t;
    let (off, control) = (relative(speed, c), relative(speed, AIR.sound_speed(t0)));
    note(&format!(
        "W1 {speed:.3} m/s against {c:.3}: {off:.2e}; against the constant gas {control:.3}"
    ));
    assert!(off <= 2e-3);
    assert!(control >= 0.03);
}

/// The zero of an increasing function between `lo` and `hi`.
fn bisect(f: impl Fn(f64) -> f64, mut lo: f64, mut hi: f64) -> f64 {
    for _ in 0..100 {
        let x = 0.5 * (lo + hi);
        if f(x) < 0.0 {
            lo = x;
        } else {
            hi = x;
        }
    }
    0.5 * (lo + hi)
}

/// Follow the isentrope of a gas from `p0`, `t0` down to `p`; `at` sees the pressure, the temperature and the step of `ln p`
/// in the middle of each step. Returns the temperature at `p`.
fn isentrope(own: &Gas, p0: f64, t0: f64, p: f64, mut at: impl FnMut(f64, f64, f64)) -> f64 {
    let n = 4000;
    let d = (p / p0).ln() / f64::from(n);
    let (mut x, mut t) = (p0.ln(), t0);
    for _ in 0..n {
        let middle = t * (1.0 + 0.5 * d * own.r() / own.cp(t));
        at((x + 0.5 * d).exp(), middle, d);
        t += d * middle * own.r() / own.cp(middle);
        x += d;
    }
    t
}

#[test]
fn w2_a_shock_tube_of_burnt_gas() {
    let [_, own] = fresh_and_burnt();
    let (r, t0) = (own.r(), 1200.0);
    let (high, low) = (4.0 * PA, PA);
    // the velocity behind the expansion from `high` to p, and behind the shock from `low` to p
    let expansion = |p: f64| {
        let mut u = 0.0;
        isentrope(&own, high, t0, p, |_, t, d| u -= d * r * t / own.sound_speed(t));
        u
    };
    let shock = |p: f64| {
        let v1 = r * t0 / low;
        let v2 = |t: f64| r * t / p;
        let heat = |t: f64| own.enthalpy(t) - own.enthalpy(t0) - 0.5 * (p - low) * (v1 + v2(t));
        let t = bisect(heat, t0, 3.0 * t0);
        ((p - low) * (v1 - v2(t))).sqrt()
    };
    let p = bisect(|p| shock(p) - expansion(p), 1.001 * low, 0.999 * high);
    let u = shock(p);
    let mut pipe = Pipe::new(mixture(), Profile::uniform(1.0, 0.04).unwrap(), 400, 1, |x| {
        gas(if x < 0.5 { high } else { low }, t0, 0.0, 1.0)
    })
    .unwrap();
    let ends = [End::Closed, End::Closed];
    let (mut t, stop) = (0.0, 4e-4);
    while t < stop {
        let dt = pipe.max_dt(CFL, &ends).min(stop - t);
        pipe.step(dt, &ends).unwrap();
        t += dt;
    }
    // between the expansion and the contact, and between the contact and the shock
    let mut worst = [0.0f64; 2];
    for i in 0..400 {
        let x = pipe.position(i);
        let side = match x {
            _ if (0.45..0.55).contains(&x) => 0,
            _ if (0.70..0.78).contains(&x) => 1,
            _ => continue,
        };
        let w = pipe.state(i);
        worst[side] = worst[side].max(relative(w.p, p)).max(relative(w.u, u));
    }
    note(&format!(
        "W2 exact {p:.1} Pa and {u:.3} m/s; off by {:.2e} behind the expansion and {:.2e} behind the shock",
        worst[0], worst[1]
    ));
    assert!(worst[0].max(worst[1]) <= 1e-2);
}

#[test]
fn n1_burnt_gas_through_a_restriction_follows_its_isentrope() {
    let [_, own] = fresh_and_burnt();
    let profile = Profile::uniform(0.5, 0.04).unwrap();
    let (open, t0) = (0.3 * profile.area(0.0), 1100.0);
    for ratio in [0.8, 0.4] {
        let p0 = PA / ratio;
        // the largest flux on the way down to the pressure outside: that at its end, or the choked one
        let flux = |p: f64, t: f64| p / (own.r() * t) * (2.0 * (own.enthalpy(t0) - own.enthalpy(t))).sqrt();
        let mut most = 0.0f64;
        let t = isentrope(&own, p0, t0, PA, |p, t, _| most = most.max(flux(p, t)));
        let exact = open * most.max(flux(PA, t));
        let mut pipe = Pipe::new(mixture(), profile.clone(), 50, 1, |_| gas(PA, t0, 0.0, 1.0)).unwrap();
        let ends = [
            End::Opening {
                area: open,
                outside: volume(p0, t0, 1.0),
            },
            End::open(volume(PA, t0, 1.0)),
        ];
        let mut now = 0.0;
        let mut flows = None;
        while now < 0.2 {
            let dt = pipe.max_dt(CFL, &ends);
            flows = Some(pipe.step(dt, &ends).unwrap());
            now += dt;
        }
        let [start, end] = flows.unwrap();
        let off = relative(start.mass, exact).max(relative(-end.mass, exact));
        note(&format!(
            "N1 pressure ratio {ratio}: {off:.2e} from the exact isentrope"
        ));
        assert!(off <= 1e-3);
    }
}

/// The sum of pressure times volume.
fn pressure_volume(pipe: &Pipe) -> f64 {
    (0..pipe.cells()).map(|i| pipe.state(i).p * pipe.cell_volume(i)).sum()
}

#[test]
fn b1_a_closed_network_balances() {
    let mut network = network(mixture(), false);
    let (mut worst, mut energy) = (0.0f64, 0.0f64);
    let (mut before, mut made) = (network.totals(), 0.0);
    for _ in 0..1000 {
        network.step(network.max_dt(CFL, 0.0)).unwrap();
        let (after, now) = (network.totals(), network.energy_made());
        let pv = network.pipes().iter().map(pressure_volume).sum::<f64>() + 1e-3 * network.plenum(0).unwrap().p;
        worst = worst
            .max(relative(after.mass, before.mass))
            .max(relative(after.species[0], before.species[0]));
        energy = energy.max((after.energy - before.energy - (now - made)).abs() / pv.max(after.energy.abs()));
        (before, made) = (after, now);
    }
    note(&format!(
        "B1 largest change in a step: mass and species {worst:.2e}, energy {energy:.2e}; energy made {made:.3} J"
    ));
    assert!(made != 0.0);
    assert!(worst <= 1e-12 && energy <= 1e-12);
}

#[test]
fn b2_a_pipe_balances_with_what_passes_its_ends() {
    let profile = Profile::new(vec![[0.0, 0.04], [0.5, 0.03], [1.0, 0.04]]).unwrap();
    let mut pipe = Pipe::new(mixture(), profile, 100, 1, |_| gas(1.2e5, 400.0, 0.0, 0.5)).unwrap();
    pipe.set_friction(0.02).unwrap();
    let mut worst = 0.0f64;
    let (mut before, mut made) = (pipe.totals(), 0.0);
    let mut hot_out = false;
    for step in 0..1000 {
        // the hot side blows in, then falls below the pipe and takes gas back
        let hot = if step < 500 { 2e5 } else { 0.6e5 };
        let ends = [(hot, 1100.0, 1.0), (PA, 300.0, 0.0)].map(|(p, t, y)| End::Opening {
            area: 4e-4,
            outside: volume(p, t, y),
        });
        let dt = pipe.max_dt(CFL, &ends);
        let [a, b] = pipe.step(dt, &ends).unwrap();
        hot_out |= a.mass < 0.0;
        let (after, now) = (pipe.totals(), pipe.energy_made());
        let part = |new: f64, old: f64, flow: f64, of: f64| ((new - old - dt * flow) / of).abs();
        let scale = pressure_volume(&pipe).max(after.energy.abs());
        worst = worst
            .max(part(after.mass, before.mass, a.mass + b.mass, after.mass))
            .max(part(
                after.species[0],
                before.species[0],
                a.species[0] + b.species[0],
                after.mass,
            ))
            .max(part(
                after.energy - now,
                before.energy - made,
                a.enthalpy + b.enthalpy,
                scale,
            ));
        (before, made) = (after, now);
    }
    note(&format!(
        "B2 largest imbalance in a step {worst:.2e}; energy made {made:.3} J"
    ));
    assert!(hot_out);
    assert!(worst <= 1e-12);
}

#[test]
fn r1_the_same_input_gives_the_same_bits() {
    let bits = || {
        let mut network = network(mixture(), false);
        for _ in 0..300 {
            network.step(network.max_dt(CFL, 0.0)).unwrap();
        }
        let all = states(&network);
        all.iter()
            .flat_map(|w| [w.p, w.t, w.u, w.y[0]].map(f64::to_bits))
            .collect::<Vec<_>>()
    };
    assert_eq!(bits(), bits());
}

/// The pipes of V3 of ADR 1629: a three-cylinder intake and exhaust, 6 m in cells of 20 mm. The nodes 4 to 6 are the inlet
/// valves, 7 to 9 the exhaust valves; the pipes 5 to 7 start at the exhaust valves.
fn three_cylinders(mixture: &Mixture) -> Network {
    let air = || volume(PA, 300.0, 0.0);
    let mut nodes = vec![
        Node::Surroundings(air()),
        Node::Throttle { area: 8e-4 },
        Node::Plenum {
            volume: 2e-3,
            start: air(),
        },
        Node::Junction,
    ];
    nodes.extend(vec![Node::Caller; 6]);
    let pipe = |length: f64, diameter: f64, t: f64, y: f64| {
        let cells = (length / 0.02f64).round() as usize;
        let profile = Profile::uniform(length, diameter).unwrap();
        let mut pipe = Pipe::new(mixture, profile, cells, 1, |_| gas(PA, t, 0.0, y)).unwrap();
        pipe.set_friction(0.025).unwrap();
        pipe
    };
    let mut pipes = vec![
        (pipe(0.5, 0.05, 300.0, 0.0), [0, 1].map(Link::open)),
        (pipe(0.3, 0.05, 300.0, 0.0), [1, 2].map(Link::open)),
    ];
    for k in 0..3 {
        pipes.push((pipe(0.4, 0.036, 300.0, 0.0), [2, 4 + k].map(Link::open)));
    }
    for k in 0..3 {
        pipes.push((pipe(0.6, 0.034, 900.0, 1.0), [7 + k, 3].map(Link::open)));
    }
    pipes.push((pipe(2.2, 0.045, 900.0, 1.0), [3, 0].map(Link::open)));
    Network::new(nodes, pipes).unwrap()
}

/// One cycle at 1000 rpm with the valves of V3 of ADR 1629. Returns the steps and the enthalpy that came through the exhaust
/// valves, J.
fn cycle(network: &mut Network) -> (usize, f64) {
    let period = 0.12;
    let (mut t, mut steps, mut enthalpy) = (0.0f64, 0, 0.0);
    while t < period {
        let dt = network.max_dt(CFL, 1100.0).min(period - t);
        let ends = |stage: usize, at: &[CallerEnd]| -> Vec<End> {
            let degrees = 720.0 * (t + dt * stage as f64) / period;
            at.iter()
                .map(|end| {
                    let exhaust = end.node >= 7;
                    let cylinder = (end.node - if exhaust { 7 } else { 4 }) as f64;
                    let since = (degrees + 240.0 * cylinder + if exhaust { 0.0 } else { 480.0 }) % 720.0;
                    if since >= 240.0 {
                        return End::Closed;
                    }
                    End::Opening {
                        area: 6e-4 * (PI * since / 240.0).sin().powi(2),
                        outside: if exhaust {
                            volume(PA * (1.0 + 3.0 * (-since / 40.0).exp()), 1100.0, 1.0)
                        } else {
                            volume(0.85 * PA, 350.0, 0.05)
                        },
                    }
                })
                .collect()
        };
        let flows: Vec<[EndFlow; 2]> = network.step_with(dt, ends).unwrap();
        enthalpy += dt * flows[5..8].iter().map(|f| f[0].enthalpy).sum::<f64>();
        t += dt;
        steps += 1;
    }
    (steps, enthalpy)
}

#[test]
fn b4_the_energy_made_in_a_cycle_is_small() {
    let mut network = three_cylinders(&mixture());
    let (_, enthalpy) = cycle(&mut network);
    let made = network.energy_made();
    note(&format!(
        "B4 energy made {made:.3} J of {enthalpy:.1} J through the exhaust valves: {:.2e}",
        made / enthalpy
    ));
    assert!(enthalpy > 0.0);
    assert!(made.abs() <= 0.01 * enthalpy);
}

/// Seconds for a cycle, the best of three tries, since other work shares the machine.
fn seconds(name: &str, mixture: &Mixture) -> f64 {
    let mut best = f64::INFINITY;
    let mut steps = 0;
    for _ in 0..3 {
        let mut network = three_cylinders(mixture);
        let start = std::time::Instant::now();
        (steps, _) = cycle(&mut network);
        best = best.min(start.elapsed().as_secs_f64());
    }
    note(&format!(
        "V1 {name}: {steps} steps of 300 cells in {best:.3} s, {:.4} microseconds per cell and stage",
        best / (2.0 * 300.0 * steps as f64) * 1e6
    ));
    best
}

#[test]
fn v1_the_cost_of_a_cycle() {
    let constant = seconds("constant gas", &AIR.into_mixture().unwrap());
    let both = seconds("fresh and burnt gas", &mixture());
    note(&format!("V1 ratio {:.3}", both / constant));
    if !cfg!(debug_assertions) {
        assert!(both <= 2.2, "{both} s");
        assert!(both <= 2.0 * constant, "{}", both / constant);
    }
}

/// Not in the table of ADR 1641: what is refused.
#[test]
fn wrong_gases_are_refused() {
    let profile = || Profile::uniform(0.2, 0.04).unwrap();
    let state = |y: Vec<f64>| {
        move |_: f64| GasState {
            p: PA,
            t: 300.0,
            u: 0.0,
            y: y.clone(),
        }
    };
    // two gases need one carried species
    assert!(Pipe::new(mixture(), profile(), 10, 0, state(vec![])).is_err());
    assert!(Pipe::new(mixture(), profile(), 10, 2, state(vec![0.0, 0.0])).is_err());
    let mut pipe = Pipe::new(mixture(), profile(), 10, 1, state(vec![0.0])).unwrap();
    let held = pipe.totals();
    // enthalpy far below that of any temperature above 0 K
    let cold = End::Flow {
        mass: 1e-3,
        enthalpy: -1e3,
        species: vec![0.0],
    };
    assert!(pipe.step(1e-6, &[cold, End::Closed]).is_err());
    assert_eq!(held, pipe.totals());
    // enthalpy below zero is that of gas colder than 298.15 K, and is taken
    let [air, _] = fresh_and_burnt();
    let cool = End::Flow {
        mass: 1e-3,
        enthalpy: 1e-3 * air.enthalpy(250.0),
        species: vec![0.0],
    };
    let [start, _] = pipe.step(1e-6, &[cool, End::Closed]).unwrap();
    assert!(start.temperature < 250.0 && start.temperature > 249.0);
}
