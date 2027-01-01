//! Trial of ADR 1849 (F-1793) and ADR 1841 (F-1785). Run only, in no shipped branch. `DIAG_SHORT` cuts every run to a few steps.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::pressure::divergence;

const CAVITY: &str = include_str!("f1793/cavity.toml");
const CHANNEL: &str = include_str!("f1793/channel.toml");
const CONSTANT: &str = include_str!("f1793/constant.toml");
const MACH: &str = include_str!("f1793/mach.toml");
const TUBE: &str = include_str!("f1793/tube.toml");
const WIDE: &str = include_str!("f1793/wide.toml");

fn short() -> bool {
    std::env::var_os("DIAG_SHORT").is_some()
}

fn build(text: &str, set: &[(&str, String)]) -> Simulation {
    let mut t = text.to_string();
    for (k, v) in set {
        t = t.replace(&format!("@{k}@"), v);
    }
    assert!(!t.contains('@'), "{t}");
    let case = Case::parse_toml(&t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"))
}

fn monitor(sim: &Simulation, name: &str) -> f64 {
    sim.monitors
        .get(name)
        .and_then(|m| m.y.last().copied())
        .unwrap_or(f64::NAN)
}

fn heat(sim: &Simulation) -> f64 {
    let (_, v) = sim.report_values().into_iter().find(|(n, _)| n == "heat").unwrap();
    v.unwrap().value
}

/// Mean of a cell field beside a patch, by area.
fn beside(sim: &Simulation, patch: &str, field: &[f64]) -> f64 {
    let m = &sim.geom.mesh;
    let (mut a, mut s) = (0.0, 0.0);
    for f in m.patch(patch).unwrap().faces() {
        let area = vec3::norm(m.face_area_vectors()[f]);
        a += area;
        s += area * field[m.owner()[f]];
    }
    s / a
}

fn largest(v: impl IntoIterator<Item = f64>) -> f64 {
    v.into_iter()
        .fold(0.0, |a, x| if x.is_nan() { f64::INFINITY } else { a.max(x.abs()) })
}

fn speed_apart(a: &[Vec3], b: &[Vec3]) -> [f64; 2] {
    let d: Vec<f64> = a.iter().zip(b).map(|(x, y)| vec3::norm(vec3::sub(*x, *y))).collect();
    let n = d.len() as f64;
    [
        largest(d.iter().cloned()),
        (d.iter().map(|v| v * v).sum::<f64>() / n).sqrt(),
    ]
}

// ---- F-1793 -------------------------------------------------------------------------------------------------------------

/// What a run leaves: the speed of the cells and three numbers at ten moments of the last period.
struct Run {
    speed: Vec<Vec<Vec3>>,
    numbers: Vec<[f64; 3]>,
    passes: f64,
    unsettled: usize,
    worst: f64,
    steps: usize,
}

#[derive(Clone, Copy)]
struct Set {
    flow: &'static str,
    low_mach: bool,
    n: usize,
    per: usize,
    alpha: f64,
    user: bool,
}

const SST: &str = "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 1.5\nomega_initial = 1000.0";
const SST_IN: &str = "turbulence_spec = \"values\"\nk_value = 1.5\nomega_value = 1000.0";

fn flow(s: Set) -> Run {
    let cavity = s.flow == "cavity";
    let period = if cavity { 0.01 } else { 0.02 };
    let dt = period / s.per as f64;
    let (cap, tol) = if s.user { (30, 1e-8) } else { (400, 1e-10) };
    let model = s.flow == "channel_sst";
    let mu = if model { "1.8e-5" } else { "2.4e-3" };
    let p0 = if s.low_mach { "0.0" } else { "100000.0" };
    let mut sim = build(
        if cavity { CAVITY } else { CHANNEL },
        &[
            ("MODE", (if s.low_mach { "low_mach" } else { "compressible" }).into()),
            ("P0", p0.into()),
            ("NX", (2 * s.n).to_string()),
            ("N", s.n.to_string()),
            ("PASSES", cap.to_string()),
            ("TOL", format!("{tol:e}")),
            ("DT", format!("{dt:e}")),
            ("END", format!("{:e}", 3.0 * period)),
            ("ALPHA", format!("{:?}", s.alpha)),
            ("MU", mu.into()),
            ("MODEL", (if model { SST } else { "" }).into()),
            ("INLET", (if model { SST_IN } else { "" }).into()),
        ],
    );
    let steps = if short() { 3 } else { 3 * s.per };
    let mut r = Run {
        speed: Vec::new(),
        numbers: Vec::new(),
        passes: 0.0,
        unsettled: 0,
        worst: 0.0,
        steps,
    };
    for i in 1..=steps {
        sim.step();
        if let Some(e) = sim.failure() {
            println!("FAILED {} at step {i}: {e}", name(s));
            r.unsettled += steps - i + 1;
            return r;
        }
        let passes = monitor(&sim, "inner_iterations");
        r.passes += passes / steps as f64;
        // a step that uses every pass it may has not settled
        r.unsettled += usize::from(passes >= cap as f64);
        r.worst = r.worst.max(passes);
        let late = i > 2 * s.per && (i - 2 * s.per).is_multiple_of(s.per / 10);
        if late || (short() && i == steps) {
            let u = &sim.velocity().values;
            let first = if cavity {
                let (m, g) = (&sim.geom.mesh, &sim.geom);
                let lid = 10.0 * (1.0 - (2.0 * std::f64::consts::PI * sim.time() / period).cos());
                (m.patch("ymax").unwrap().faces())
                    .map(|f| {
                        let gap = g.dn[f - g.n_internal];
                        2.4e-3 * (lid - u[m.owner()[f]][0]) / gap * vec3::norm(m.face_area_vectors()[f])
                    })
                    .sum()
            } else {
                0.0
            };
            let drop = if cavity {
                0.0
            } else {
                let p = &sim.pressure().values;
                beside(&sim, "xmin", p) - beside(&sim, "xmax", p)
            };
            r.numbers.push([first, drop, heat(&sim)]);
            r.speed.push(u.clone());
        }
    }
    r
}

fn name(s: Set) -> String {
    format!(
        "{} {} n {} per {} alpha {}{}",
        s.flow,
        if s.low_mach { "low_mach" } else { "compressible" },
        s.n,
        s.per,
        s.alpha,
        if s.user { " case defaults" } else { "" }
    )
}

fn numbers_apart(a: &Run, b: &Run) -> [f64; 3] {
    [0, 1, 2].map(|k| {
        let by = largest(a.numbers.iter().map(|v| v[k])).max(1e-300);
        largest(a.numbers.iter().zip(&b.numbers).map(|(x, y)| x[k] - y[k])) / by
    })
}

fn compare(row: &str, what: &str, a: &Run, b: &Run) {
    if a.speed.is_empty() || a.speed.len() != b.speed.len() {
        println!(
            "{row} {what}: NO COMPARISON, {} and {} moments",
            a.speed.len(),
            b.speed.len()
        );
        return;
    }
    let d: Vec<[f64; 2]> = a.speed.iter().zip(&b.speed).map(|(x, y)| speed_apart(x, y)).collect();
    let (most, rms) = (largest(d.iter().map(|v| v[0])), largest(d.iter().map(|v| v[1])));
    let n = numbers_apart(a, b);
    println!(
        "{row} {what}: speed {most:.3e} m/s, of 20 m/s {:.3e}, rms {rms:.3e} m/s; friction {:.3e}, pressure {:.3e}, heat {:.3e}",
        most / 20.0,
        n[0],
        n[1],
        n[2]
    );
}

fn say(s: Set, r: &Run) {
    let big = [0, 1, 2]
        .map(|k| format!("{:.5e}", largest(r.numbers.iter().map(|v| v[k]))))
        .join(" ");
    println!(
        "A7 {}: {:.1} passes a step, at most {}, not settled {} of {}; largest friction, pressure, heat {big}",
        name(s),
        r.passes,
        r.worst,
        r.unsettled,
        r.steps
    );
}

fn family(flow_name: &'static str) {
    for low_mach in [false, true] {
        let base = Set {
            flow: flow_name,
            low_mach,
            n: 32,
            per: 100,
            alpha: 1.0,
            user: false,
        };
        let three = |s: Set| -> Vec<Run> {
            let runs: Vec<Run> = [1.0, 0.9, 0.7].map(|alpha| flow(Set { alpha, ..s })).into();
            for (r, alpha) in runs.iter().zip([1.0, 0.9, 0.7]) {
                say(Set { alpha, ..s }, r);
            }
            for i in [1, 2] {
                let of = name(Set {
                    alpha: [1.0, 0.9, 0.7][i],
                    ..s
                });
                compare(
                    if i == 1 { "A1" } else { "A3" },
                    &format!("{of} against 1.0"),
                    &runs[0],
                    &runs[i],
                );
            }
            runs
        };
        let meshes = if short() { [8, 12, 16] } else { [16, 32, 64] };
        let mut middle = None;
        for (i, n) in meshes.into_iter().enumerate() {
            let runs = three(Set { n, ..base });
            if i == 1 {
                middle = Some(runs);
            }
        }
        let middle = middle.unwrap();
        let n = meshes[1];
        let coarse = three(Set { n, per: 50, ..base });
        let fine = three(Set { n, per: 200, ..base });
        for (i, alpha) in [1.0, 0.9, 0.7].into_iter().enumerate() {
            let s = Set { n, alpha, ..base };
            compare(
                "A5",
                &format!("{} against 50 per period", name(s)),
                &middle[i],
                &coarse[i],
            );
            compare(
                "A5",
                &format!("{} against 200 per period", name(s)),
                &fine[i],
                &middle[i],
            );
            let user = Set { user: true, ..s };
            let r = flow(user);
            say(user, &r);
            compare("A7", &format!("{} against settled", name(user)), &middle[i], &r);
        }
    }
}

#[test]
fn a_cavity() {
    family("cavity");
}

#[test]
fn a_channel_laminar() {
    family("channel");
}

#[test]
fn a_channel_sst() {
    family("channel_sst");
}

#[test]
fn a_constant_density() {
    for (outer, corr) in [(1, 1), (1, 2), (2, 2), (30, 1)] {
        let runs = [1.0, 0.9].map(|alpha: f64| {
            let mut sim = build(
                CONSTANT,
                &[
                    ("N", "32".into()),
                    ("DT", "1e-4".into()),
                    ("END", "3e-2".into()),
                    ("ALPHA", format!("{alpha:?}")),
                    ("OUTER", outer.to_string()),
                    ("CORR", corr.to_string()),
                ],
            );
            let mut out = Vec::new();
            for i in 1..=if short() { 3 } else { 300 } {
                sim.step();
                assert_eq!(sim.failure(), None);
                if short() || (i > 200 && i % 10 == 0) {
                    out.push(sim.velocity().values.clone());
                }
            }
            out
        });
        let most = largest(runs[0].iter().zip(&runs[1]).map(|(a, b)| speed_apart(a, b)[0]));
        println!(
            "A10/A11 constant density, n_outer {outer}, correctors {corr}: 0.9 against 1.0: same bits {}, speed {most:.3e} m/s, of 20 m/s {:.3e}",
            runs[0] == runs[1],
            most / 20.0
        );
    }
}

// ---- F-1785 -------------------------------------------------------------------------------------------------------------

/// Open mass of the worst cell over the largest face flux, with the change of the density in the step `dt` (0 if steady).
fn open(sim: &Simulation, before: &[f64], dt: f64) -> f64 {
    let g = &sim.geom;
    let (phi, rho) = (sim.flux(), sim.field("rho").unwrap());
    let vol = g.mesh.cell_volumes();
    let div = divergence(g, phi);
    let per = if dt > 0.0 { 1.0 / dt } else { 0.0 };
    let worst = largest((0..rho.len()).map(|c| vol[c] * (rho[c] - before[c]) * per + div[c]));
    worst / largest(phi.iter().cloned())
}

struct Gas {
    open: f64,
    passes: f64,
    unsettled: usize,
    u: Vec<Vec3>,
    p: Vec<f64>,
    t: Vec<f64>,
    numbers: Vec<f64>,
}

fn in_time(text: &str, set: &[(&str, String)], dt: f64, steps: usize, walls: bool) -> Gas {
    let mut sim = build(text, set);
    let steps = if short() { 4 } else { steps };
    let (mut worst, mut passes, mut unsettled) = (0.0_f64, 0.0, 0);
    for _ in 0..steps {
        let before = sim.field("rho").unwrap();
        sim.step();
        if let Some(e) = sim.failure() {
            println!("FAILED {set:?}: {e}");
            unsettled = steps;
            break;
        }
        let n = monitor(&sim, "inner_iterations");
        passes += n / steps as f64;
        if n >= 400.0 {
            unsettled += 1;
        } else {
            worst = worst.max(open(&sim, &before, dt));
        }
    }
    gas(&sim, worst, passes, unsettled, walls)
}

fn gas(sim: &Simulation, open: f64, passes: f64, unsettled: usize, walls: bool) -> Gas {
    let p = sim.pressure().values.clone();
    let u = sim.velocity().values.clone();
    let rho = sim.field("rho").unwrap();
    let numbers = if walls {
        let total: Vec<f64> = (0..p.len())
            .map(|c| p[c] + 0.5 * rho[c] * vec3::dot(u[c], u[c]))
            .collect();
        vec![beside(sim, "xmin", &total) - beside(sim, "xmax", &total), heat(sim)]
    } else {
        vec![]
    };
    Gas {
        open,
        passes,
        unsettled,
        t: sim.field("T").unwrap(),
        u,
        p,
        numbers,
    }
}

fn against(row: &str, what: &str, a: &Gas, b: &Gas) {
    println!(
        "{row} {what}: open mass predicted {:.2e}, flux {:.2e}; passes {:.1}, {:.1}, ratio {:.3}; not settled {}, {}",
        a.open,
        b.open,
        a.passes,
        b.passes,
        b.passes / a.passes,
        a.unsettled,
        b.unsettled
    );
    let scale = |v: &[f64]| largest(v.iter().cloned()).max(1e-300);
    let d = |x: &[f64], y: &[f64]| largest(x.iter().zip(y).map(|(p, q)| p - q)) / scale(x);
    let by = largest(a.u.iter().map(|v| vec3::norm(*v))).max(1e-300);
    println!(
        "M5 {what}: apart in pressure {:.2e}, speed {:.2e}, temperature {:.2e}; loss of p + rho u^2/2 (Pa) and heat (W): predicted {:?}, flux {:?}",
        d(&a.p, &b.p),
        speed_apart(&a.u, &b.u)[0] / by,
        d(&a.t, &b.t),
        a.numbers,
        b.numbers
    );
}

const FIXED_P: &str = "pressure = \"fixed\"\npressure_value = 100000.0";

#[test]
fn m_mach() {
    for (mach, dt) in [(0.1, 4e-5), (0.5, 2e-5), (0.8, 1.5e-5), (1.5, 8e-6), (2.5, 5e-6)] {
        let fast = mach > 1.0;
        let [a, b] = ["predicted", "flux"].map(|up| {
            let set = [
                ("UP", up.to_string()),
                ("U", format!("{:.1}", 347.2 * mach)),
                ("DT", format!("{dt:e}")),
                ("END", format!("{:e}", 200.0 * dt)),
                ("PIN", (if fast { FIXED_P } else { "" }).into()),
                ("POUT", (if fast { "" } else { FIXED_P }).into()),
            ];
            in_time(MACH, &set, dt, 200, true)
        });
        against("M1/M3/M4", &format!("Mach {mach}"), &a, &b);
    }
}

#[test]
fn m_tube() {
    let [a, b] = ["predicted", "flux"].map(|up| in_time(TUBE, &[("UP", up.to_string())], 8e-6, 100, false));
    against("M2/M3/M4", "shock tube", &a, &b);
}

fn widening(model: bool) {
    for fine in [1, 2] {
        let [a, b] = ["predicted", "flux"].map(|up| {
            let most = if short() { 5 } else { 12_000 };
            let mut sim = build(
                WIDE,
                &[
                    ("UP", up.to_string()),
                    ("NX", (100 * fine).to_string()),
                    ("N", (20 * fine).to_string()),
                    ("MU", (if model { "1.8e-5" } else { "0.02" }).into()),
                    ("IT", "12001".into()),
                    (
                        "MODEL",
                        (if model {
                            "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 9.4\nomega_initial = 2000.0"
                        } else {
                            ""
                        })
                        .into(),
                    ),
                    (
                        "INLET",
                        (if model {
                            "turbulence_spec = \"values\"\nk_value = 9.4\nomega_value = 2000.0"
                        } else {
                            ""
                        })
                        .into(),
                    ),
                ],
            );
            let (mut n, mut change) = (0, f64::INFINITY);
            while n < most && change > 1e-9 {
                let u = sim.velocity().values.clone();
                sim.step();
                n += 1;
                change = speed_apart(&u, &sim.velocity().values)[0];
                if let Some(e) = sim.failure() {
                    println!("FAILED widening: {e}");
                    break;
                }
            }
            let g = &sim.geom;
            let (rho, u) = (sim.field("rho").unwrap(), &sim.velocity().values);
            // gas that flows back through the plane 0.15 m behind the inlet
            let h = 0.1 / (20 * fine) as f64;
            let back: f64 = (0..rho.len())
                .filter(|&c| (g.mesh.cell_centres()[c][0] - 0.15 - 0.5 * h).abs() < 0.3 * h)
                .map(|c| (-rho[c] * u[c][0]).max(0.0) * h)
                .sum();
            let left = open(&sim, &rho, 0.0);
            println!("M6 model {model} mesh {fine} {up}: {n} iterations, last change {change:.1e} m/s, back {back:.6e} kg/s per m");
            gas(&sim, left, n as f64, usize::from(change.is_nan() || change > 1e-9), true)
        });
        against("M6", &format!("widening, model {model}, mesh {fine}"), &a, &b);
        for (k, what) in ["loss", "heat"].into_iter().enumerate() {
            println!(
                "M6 model {model} mesh {fine} {what} apart {:.2e}",
                (b.numbers[k] / a.numbers[k] - 1.0).abs()
            );
        }
    }
}

#[test]
fn m_widening_laminar() {
    widening(false);
}

#[test]
fn m_widening_sst() {
    widening(true);
}
