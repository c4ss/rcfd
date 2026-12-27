//! ADR 1629, F-1512, part 2: pipes joined at nodes (`rcfd_fv::pipe_network`). The names of the tests are the ids of the
//! registered tables of checks (the table and amendment 2); the limits are those of ADR 1629, written before the code.
//! The gas has one gamma for fresh air and burnt gas: exhaust waves run about 3 to 4 percent too fast.

use rcfd_fv::pipe1d::{end_flow, End, EndFlow, GasState, Pipe, PipeGas, Profile, Volume, WarmWall};
use rcfd_fv::pipe_network::{CallerEnd, Link, Network, Node};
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
            let file = folder.join("pipe_network_f1512.txt");
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(file)
                .unwrap();
            writeln!(file, "{line}").unwrap();
        }
    }
}

fn gas(p: f64, t: f64, u: f64) -> GasState {
    GasState { p, t, u, y: vec![] }
}

fn volume(p: f64, t: f64) -> Volume {
    Volume { p, t, y: vec![] }
}

fn relative(a: f64, b: f64) -> f64 {
    (a / b - 1.0).abs()
}

/// Temperature after an isentropic change from the surroundings at 300 K to the pressure `p`.
fn isentropic(p: f64) -> f64 {
    300.0 * (p / PA).powf((AIR.gamma - 1.0) / AIR.gamma)
}

fn run(network: &mut Network, t_end: f64) -> Vec<[EndFlow; 2]> {
    let mut t = 0.0;
    loop {
        let dt = network.max_dt(CFL, 0.0);
        let last = t + dt >= t_end;
        let flows = network.step(if last { t_end - t } else { dt }).unwrap();
        if last {
            return flows;
        }
        t += dt;
    }
}

/// A small pulse runs along the first of `count` equal pipes of 1 m into their junction. Returns what is reflected and what
/// is passed on to each other pipe, as the integral of the pressure over the pipe, over that of the pulse.
fn pulse_at_junction(count: usize) -> (f64, Vec<f64>) {
    let c = AIR.sound_speed(300.0);
    let rho = PA / (AIR.r * 300.0);
    let pipes = (0..count)
        .map(|k| {
            let pipe = Pipe::new(AIR, Profile::uniform(1.0, 0.04).unwrap(), 400, 0, |x| {
                let pulse = if k == 0 {
                    1e-4 * PA * (-0.5 * ((x - 0.5) / 0.04).powi(2)).exp()
                } else {
                    0.0
                };
                gas(PA + pulse, isentropic(PA + pulse), pulse / (rho * c))
            })
            .unwrap();
            // the end of the first pipe and the starts of the others meet at node 1
            let links = if k == 0 { [0, 1] } else { [1, 0] };
            (pipe, links.map(Link::open))
        })
        .collect();
    let mut network = Network::new(vec![Node::Closed, Node::Junction], pipes).unwrap();
    let sum = |pipe: &Pipe| -> f64 { (0..pipe.cells()).map(|i| pipe.state(i).p - PA).sum() };
    let before = sum(&network.pipes()[0]);
    // half a pipe to the junction and half a pipe from it
    run(&mut network, 1.0 / c);
    let after: Vec<f64> = network.pipes().iter().map(|p| sum(p) / before).collect();
    (after[0], after[1..].to_vec())
}

#[test]
fn j1_a_small_pulse_at_a_junction_of_three_equal_pipes() {
    let (reflected, passed) = pulse_at_junction(3);
    note(&format!("J1 reflected {reflected:.6}, passed on {passed:.6?}"));
    assert!((reflected + 1.0 / 3.0).abs() <= 5e-3);
    assert_eq!(passed.len(), 2);
    assert!(passed.iter().all(|p| (p - 2.0 / 3.0).abs() <= 5e-3));
}

#[test]
fn j1b_a_junction_of_two_equal_pipes_is_not_noticed() {
    let (reflected, passed) = pulse_at_junction(2);
    note(&format!("J1b reflected {reflected:.6}, passed on {passed:.6?}"));
    assert!(reflected.abs() <= 5e-3);
    assert!((passed[0] - 1.0).abs() <= 5e-3);
}

/// Plenum, restriction, pipe, junction, two pipes, throttle, pipe, wall; `uneven` fills it with strong differences.
fn closed_network(uneven: bool) -> Network {
    let gas = |p: f64, t: f64, y: f64| {
        let (p, t, y) = if uneven { (p, t, y) } else { (PA, 300.0, 0.2) };
        GasState {
            p,
            t,
            u: 0.0,
            y: vec![y],
        }
    };
    let start = gas(4.0e5, 1100.0, 1.0);
    let nodes = vec![
        Node::Plenum {
            volume: 0.5e-3,
            start: Volume {
                p: start.p,
                t: start.t,
                y: start.y,
            },
        },
        Node::Junction,
        Node::Throttle { area: 3e-4 },
        Node::Closed,
    ];
    let pipe = |points: Vec<[f64; 2]>, p: f64, t: f64, y: f64| {
        let mut pipe = Pipe::new(AIR, Profile::new(points).unwrap(), 60, 1, |_| gas(p, t, y)).unwrap();
        pipe.set_friction(0.03).unwrap();
        pipe
    };
    let opening = Link { node: 0, opening: 6e-4 };
    Network::new(
        nodes,
        vec![
            (
                pipe(vec![[0.0, 0.04], [0.3, 0.03]], 1.0e5, 300.0, 0.0),
                [opening, Link::open(1)],
            ),
            (
                pipe(vec![[0.0, 0.03], [0.2, 0.04]], 3.0e5, 700.0, 0.5),
                [Link::open(1), Link::open(2)],
            ),
            (
                pipe(vec![[0.0, 0.05], [0.3, 0.05]], 1.0e5, 400.0, 0.1),
                [1, 3].map(Link::open),
            ),
            (
                pipe(vec![[0.0, 0.03], [0.1, 0.05], [0.25, 0.03]], 0.5e5, 300.0, 0.0),
                [2, 3].map(Link::open),
            ),
        ],
    )
    .unwrap()
}

#[test]
fn j2_a_closed_network_keeps_mass_energy_and_species() {
    let mut network = closed_network(true);
    let mut worst = 0.0f64;
    let mut before = network.totals();
    for _ in 0..1000 {
        network.step(network.max_dt(CFL, 0.0)).unwrap();
        let after = network.totals();
        worst = worst
            .max(relative(after.mass, before.mass))
            .max(relative(after.energy, before.energy))
            .max(relative(after.species[0], before.species[0]));
        before = after;
    }
    note(&format!("J2 largest change in a step {worst:.2e}"));
    assert!(worst <= 1e-12);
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

#[test]
fn j3_a_throttle_between_two_pipes_is_the_isentropic_orifice() {
    let profile = Profile::uniform(0.5, 0.04).unwrap();
    let area = 0.3 * profile.area(0.0);
    for ratio in [0.8, 0.4] {
        let p0 = PA / ratio;
        let pipe = |p: f64| Pipe::new(AIR, profile.clone(), 50, 0, |_| gas(p, 300.0, 0.0)).unwrap();
        let mut network = Network::new(
            vec![
                Node::Surroundings(volume(p0, 300.0)),
                Node::Throttle { area },
                Node::Surroundings(volume(PA, 300.0)),
            ],
            vec![(pipe(p0), [0, 1].map(Link::open)), (pipe(PA), [1, 2].map(Link::open))],
        )
        .unwrap();
        let flows = run(&mut network, 0.2);
        // without friction the total pressure arrives at the throttle, and behind it is the pressure of the surroundings
        let exact = nasa_mass_flow(area, p0, 300.0, PA);
        let off = flows
            .iter()
            .map(|[start, end]| relative(start.mass, exact).max(relative(-end.mass, exact)))
            .fold(0.0, f64::max);
        note(&format!("J3 pressure ratio {ratio}: {off:.2e} from the orifice"));
        assert!(off <= 1e-6);
    }
}

#[test]
fn j5_a_network_at_rest_stays_at_rest() {
    let mut network = closed_network(false);
    let mut worst = 0.0f64;
    for _ in 0..1000 {
        network.step(network.max_dt(CFL, 0.0)).unwrap();
        for pipe in network.pipes() {
            for i in 0..pipe.cells() {
                worst = worst.max(pipe.state(i).u.abs() / AIR.sound_speed(300.0));
            }
        }
    }
    note(&format!("J5 largest velocity over the speed of sound {worst:.2e}"));
    assert!(worst <= 1e-12);
}

#[test]
fn j6_the_same_input_gives_the_same_bits() {
    let bits = || {
        let mut network = closed_network(true);
        run(&mut network, 3e-3);
        let mut out = vec![];
        for pipe in network.pipes() {
            for i in 0..pipe.cells() {
                let w = pipe.state(i);
                out.extend([w.p, w.t, w.u, w.y[0]].map(f64::to_bits));
            }
        }
        out.push(network.plenum(0).unwrap().p.to_bits());
        out
    };
    assert_eq!(bits(), bits());
}

#[test]
fn p1_a_plenum_on_a_pipe_resonates_as_linear_acoustics_says() {
    let (length, v) = (0.5, 2e-3);
    let profile = Profile::uniform(length, 0.04).unwrap();
    // x tan x = A L/V
    let target = profile.area(0.0) * length / v;
    let (mut lo, mut hi) = (0.0f64, 0.5 * PI - 1e-9);
    for _ in 0..100 {
        let x = 0.5 * (lo + hi);
        if x * x.tan() < target {
            lo = x;
        } else {
            hi = x;
        }
    }
    let exact = lo * AIR.sound_speed(300.0) / (2.0 * PI * length);
    let mode = |x: f64| PA * (1.0 + 1e-3 * (lo * (1.0 - x / length)).sin());
    let pipe = Pipe::new(AIR, profile, 100, 0, |x| gas(mode(x), isentropic(mode(x)), 0.0)).unwrap();
    let mut network = Network::new(
        vec![
            Node::Plenum {
                volume: v,
                start: volume(mode(0.0), isentropic(mode(0.0))),
            },
            Node::Surroundings(volume(PA, 300.0)),
        ],
        vec![(pipe, [0, 1].map(Link::open))],
    )
    .unwrap();
    let above = |n: &Network| n.plenum(0).unwrap().p - PA;
    let (mut t, mut old) = (0.0, above(&network));
    let mut crossings = vec![];
    while crossings.len() < 11 {
        let dt = network.max_dt(CFL, 0.0);
        network.step(dt).unwrap();
        let new = above(&network);
        if (new > 0.0) != (old > 0.0) {
            crossings.push(t + dt * old / (old - new));
        }
        t += dt;
        old = new;
        assert!(t < 1.0, "no resonance: {} crossings", crossings.len());
    }
    let f = 5.0 / (crossings[10] - crossings[0]);
    note(&format!("P1 {f:.4} Hz against {exact:.4}: {:.2e}", relative(f, exact)));
    assert!(relative(f, exact) <= 0.01);
}

#[test]
fn h1_the_recovery_factor_sets_the_temperature_a_wall_sees() {
    let u = 200.0;
    let pipe = |wall: bool, recovery: f64| {
        let mut pipe = Pipe::new(AIR, Profile::uniform(1.0, 0.04).unwrap(), 20, 0, |_| gas(PA, 400.0, u)).unwrap();
        pipe.set_friction(0.02).unwrap();
        pipe.set_recovery(recovery).unwrap();
        if wall {
            let t = 400.0 + 0.9 * u * u / (2.0 * AIR.cp());
            pipe.set_wall(Some(WarmWall { t, prandtl: 0.7 })).unwrap();
        }
        pipe
    };
    // One step so short that friction hardly changes the velocity that the second stage sees; only the cells that no wave from
    // an end has reached. Friction moves the balance by 40 dt^2 relative, the factor 1 by 0.4 dt.
    let energy = |mut pipe: Pipe| -> f64 {
        let end = End::open(volume(PA, 400.0));
        pipe.step(2e-8, &[end.clone(), end]).unwrap();
        let cells = (5..15).map(|i| pipe.state(i));
        cells
            .map(|w| w.p / (AIR.gamma - 1.0) + 0.5 * w.p / (AIR.r * w.t) * w.u * w.u)
            .sum()
    };
    let plain = energy(pipe(false, 0.9));
    let balanced = energy(pipe(true, 0.9));
    let cooled = energy(pipe(true, 1.0));
    note(&format!(
        "H1 energy off by {:.2e}; with the factor 1 by {:.2e}",
        relative(balanced, plain),
        relative(cooled, plain)
    ));
    assert!(relative(balanced, plain) <= 1e-12);
    // the control: 1000 times the limit, so the check can tell the two factors apart
    assert!(cooled < plain * (1.0 - 1e-9));
    assert!(pipe(false, 1.0).set_recovery(1.1).is_err());
}

/// The pipes of a three-cylinder intake and exhaust, 6 m in all: inlet, throttle, plenum, three runners; three primaries,
/// their junction and the pipe to the open air. The nodes 4 to 6 are the inlet valves, 7 to 9 the exhaust valves.
fn three_cylinders(cell: f64) -> Network {
    let still = |t: f64, y: f64| GasState {
        p: PA,
        t,
        u: 0.0,
        y: vec![y],
    };
    let air = || Volume {
        p: PA,
        t: 300.0,
        y: vec![0.0],
    };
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
        let cells = (length / cell).round() as usize;
        let mut pipe = Pipe::new(AIR, Profile::uniform(length, diameter).unwrap(), cells, 1, |_| {
            still(t, y)
        })
        .unwrap();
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
    let network = Network::new(nodes, pipes).unwrap();
    assert_eq!(
        network.pipes().iter().map(Pipe::cells).sum::<usize>(),
        (6.0 / cell).round() as usize
    );
    network
}

/// One cycle of 720 degrees at `rpm`, with volumes of prescribed pressure in place of the cylinders. Returns the steps.
fn cycle(network: &mut Network, rpm: f64) -> usize {
    let period = 120.0 / rpm;
    let (mut t, mut steps) = (0.0f64, 0);
    while t < period {
        let dt = network.max_dt(CFL, 1100.0).min(period - t);
        let ends = |stage: usize, at: &[CallerEnd]| -> Vec<End> {
            let degrees = 720.0 * (t + dt * stage as f64) / period;
            at.iter()
                .map(|end| {
                    let exhaust = end.node >= 7;
                    let cylinder = (end.node - if exhaust { 7 } else { 4 }) as f64;
                    // open for 240 of the 720 degrees; the cylinders follow each other by 240
                    let since = (degrees + 240.0 * cylinder + if exhaust { 0.0 } else { 480.0 }) % 720.0;
                    if since >= 240.0 {
                        return End::Closed;
                    }
                    let lift = (PI * since / 240.0).sin().powi(2);
                    let (p, t, y) = if exhaust {
                        (PA * (1.0 + 3.0 * (-since / 40.0).exp()), 1100.0, 1.0)
                    } else {
                        (0.85 * PA, 350.0, 0.05)
                    };
                    End::Opening {
                        area: 6e-4 * lift,
                        outside: Volume { p, t, y: vec![y] },
                    }
                })
                .collect()
        };
        network.step_with(dt, ends).unwrap();
        t += dt;
        steps += 1;
    }
    steps
}

/// Seconds for a cycle, the best of at most three tries, since other work shares the machine.
fn timed(id: &str, cell: f64, rpm: f64, limit: f64) {
    let mut best = f64::INFINITY;
    for _ in 0..3 {
        let mut network = three_cylinders(cell);
        let start = std::time::Instant::now();
        let steps = cycle(&mut network, rpm);
        let seconds = start.elapsed().as_secs_f64();
        let cells = (6.0 / cell).round();
        note(&format!(
            "{id} {cells} cells, {rpm} rpm, {steps} steps: {seconds:.3} s, {:.4} microseconds per cell and stage",
            seconds / (2.0 * steps as f64 * cells) * 1e6
        ));
        best = best.min(seconds);
        if best <= limit {
            break;
        }
    }
    if !cfg!(debug_assertions) {
        assert!(best <= limit, "{best} s, limit {limit} s");
    }
}

#[test]
fn v2_a_cycle_of_three_cylinders_in_fine_cells_takes_seconds() {
    timed("V2", 0.004, 3000.0, 5.0);
}

#[test]
fn v3_a_cycle_of_three_cylinders_fits_the_engine_map() {
    // 144 points of 30 cycles on 16 threads in 10 minutes
    timed("V3", 0.02, 1000.0, 600.0 * 16.0 / (144.0 * 30.0));
}

/// Not in the tables of ADR 1629: what the ends of the caller and the openings do.
#[test]
fn ends_can_be_changed_and_wrong_networks_are_refused() {
    let pipe = || {
        Pipe::new(AIR, Profile::uniform(0.2, 0.04).unwrap(), 10, 0, |_| {
            gas(PA, 300.0, 0.0)
        })
        .unwrap()
    };
    let join =
        |nodes: Vec<Node>, links: Vec<[Link; 2]>| Network::new(nodes, links.into_iter().map(|l| (pipe(), l)).collect());
    let open = |a: usize, b: usize| [a, b].map(Link::open);
    // a caller that shuts its end gives the same bits as a wall
    let mut asked = join(
        vec![Node::Surroundings(volume(2e5, 300.0)), Node::Caller],
        vec![open(0, 1)],
    )
    .unwrap();
    let mut wall = join(
        vec![Node::Surroundings(volume(2e5, 300.0)), Node::Closed],
        vec![open(0, 1)],
    )
    .unwrap();
    for _ in 0..20 {
        let dt = wall.max_dt(CFL, 0.0);
        asked.step_with(dt, |_, at| vec![End::Closed; at.len()]).unwrap();
        wall.step(dt).unwrap();
    }
    assert_eq!(asked.pipes()[0].state(9), wall.pipes()[0].state(9));
    // no answer for the end of the caller is an error, and the state stays
    let held = asked.totals();
    assert!(asked.step(1e-6).is_err());
    assert_eq!(held, asked.totals());
    // a shut throttle is two walls
    let throttle = |area: f64| {
        let nodes = vec![
            Node::Surroundings(volume(2e5, 300.0)),
            Node::Throttle { area },
            Node::Closed,
        ];
        join(nodes, vec![open(0, 1), open(1, 2)]).unwrap()
    };
    let mut shut = throttle(1e-3);
    shut.set_throttle(1, 0.0).unwrap();
    // the first wave has just come back from the throttle
    run(&mut shut, 1.2e-3);
    assert!(relative(shut.pipes()[1].state(5).p, PA) <= 1e-12);
    assert!(shut.pipes()[0].state(9).p > 1.5e5);
    assert!(shut.set_throttle(0, 1.0).is_err());
    assert!(shut.set_opening(0, 0, 1e-4).is_ok());
    assert!(shut.set_opening(0, 1, 1e-4).is_err());
    // a throttle that is not in the way is a junction of two pipes
    let inside = [gas(1.4e5, 350.0, 40.0), gas(1.1e5, 300.0, -20.0)];
    let area = 1e-3;
    let ends = [(&inside[0], area), (&inside[1], area)];
    let wide = rcfd_fv::pipe_network::throttle_flows(AIR, ends, area).unwrap();
    let joint = rcfd_fv::pipe_network::junction_flows(AIR, &ends).unwrap();
    assert!(relative(wide[0].mass, joint[0].mass) <= 1e-9 && wide[0].mass < 0.0);
    assert_eq!(wide[0].mass, -wide[1].mass);
    // the wall of a pipe end is that of part 1
    let closed = end_flow(AIR, &inside[0], area, &End::Closed).unwrap();
    let nothing = rcfd_fv::pipe_network::throttle_flows(AIR, ends, 0.0).unwrap();
    assert_eq!(nothing[0], closed);

    let bad = |nodes, links| assert!(join(nodes, links).is_err());
    bad(vec![Node::Closed], vec![open(0, 1)]);
    bad(vec![Node::Closed, Node::Junction], vec![open(0, 1)]);
    bad(vec![Node::Closed, Node::Throttle { area: 1e-4 }], vec![open(0, 1)]);
    bad(vec![Node::Closed, Node::Closed], vec![open(0, 0)]);
    bad(vec![Node::Caller], vec![open(0, 0)]);
    let narrow = Link { node: 0, opening: 1e-4 };
    bad(vec![Node::Closed], vec![[narrow, Link::open(0)]]);
}
