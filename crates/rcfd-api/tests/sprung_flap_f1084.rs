//! F-1084 (ADR 1362): a flat plate on a torsional spring in a laminar stream (Re 100), hinged at mid-chord, on the smoothed
//! dynamic mesh. Its equilibrium angle against the root of `k (theta - theta0) = M(theta)`, with `M` the solver's own moment at
//! fixed angles (E1, EN), the divergence below the stiffness `dM/dtheta` (D1, D2), the time step (T1) and the mesh (G1, G2). It
//! shows that the coupling is consistent with the flow solver, not that the moment is right. The rows on the base and fine
//! meshes are ignored records; `q_...` is the same on the coarse mesh. Limits as registered in ADR 1362 before this file.

use rcfd_api::case::Case;
use rcfd_api::motion_history::{ConnectorTorque, MotionHistory};
use rcfd_api::motion_outcomes::classify;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::Vec3;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

/// Half the plate's thickness, and the first cell of the coarse mesh [m].
const HALF: f64 = 0.03;
const DEPTH: f64 = 0.1;
/// Rest angle of the equilibrium runs, and the angle at which a divergence run ends [rad].
const REST: f64 = 2.0 * DEGREE;
const GONE: f64 = 3.0 * DEGREE;
const DEGREE: f64 = std::f64::consts::PI / 180.0;
/// End of the fixed-angle and the equilibrium runs [s].
const END: f64 = 30.0;

/// A mesh, by how often every interval of the coarse one is cut, and a time step.
#[derive(Clone, Copy)]
struct Level {
    cuts: usize,
    dt: f64,
}

const COARSE: Level = Level { cuts: 1, dt: 0.04 };
const BASE: Level = Level { cuts: 2, dt: 0.02 };
const FINE: Level = Level { cuts: 4, dt: 0.01 };

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

// ---- the mesh ----

/// Cell sizes growing by 1.4 from `HALF` while below `cap`.
fn ramp(cap: f64) -> Vec<f64> {
    std::iter::successors(Some(HALF), |s| Some(s * 1.4))
        .take_while(|s| *s < cap)
        .collect()
}

/// The ramp, then equal cells of at most `cap`, over the length `len`.
fn away(len: f64, cap: f64) -> Vec<f64> {
    let mut sizes = ramp(cap);
    let rest = len - sizes.iter().sum::<f64>();
    let n = (rest / cap).ceil() as usize;
    sizes.extend(vec![rest / n as f64; n]);
    sizes
}

/// Coordinates from `start` by the cell sizes, each cell cut into `cuts`.
fn coordinates(start: f64, sizes: &[f64], cuts: usize) -> Vec<f64> {
    let mut x = vec![start];
    let mut at = start;
    for s in sizes {
        x.extend((1..=cuts).map(|c| at + s * c as f64 / cuts as f64));
        at += s;
    }
    x
}

/// The structured mesh round the plate `|x| <= 0.5`, `|y| <= HALF`, one cell deep.
fn flap_mesh(cuts: usize) -> Mesh {
    let reversed = |mut v: Vec<f64>| {
        v.reverse();
        v
    };
    let (up, down, side) = (away(3.0, 0.8), away(5.0, 0.8), away(3.0, 0.8));
    let edge = ramp(0.15);
    let middle = 1.0 - 2.0 * edge.iter().sum::<f64>();
    let n = (middle / 0.15).ceil() as usize;
    let chord = [edge.clone(), vec![middle / n as f64; n], reversed(edge)].concat();
    let (i0, i1) = (up.len() * cuts, (up.len() + chord.len()) * cuts);
    let (j0, j1) = (side.len() * cuts, (side.len() + 2) * cuts);
    let xs = coordinates(-3.5, &[reversed(up), chord, down].concat(), cuts);
    let ys = coordinates(
        -3.0 - HALF,
        &[reversed(side.clone()), vec![HALF; 2], side].concat(),
        cuts,
    );
    let (nx, ny) = (xs.len() - 1, ys.len() - 1);
    let solid = |i: usize, j: usize| (i0..i1).contains(&i) && (j0..j1).contains(&j);

    let names = ["plate", "inlet", "outlet", "bottom", "top", "frontAndBack"];
    let mut specs: Vec<BoundarySpec> = names
        .iter()
        .map(|n| BoundarySpec {
            name: (*n).to_string(),
            kind: if *n == "frontAndBack" {
                PatchKind::Empty
            } else {
                PatchKind::Wall
            },
            faces: vec![],
        })
        .collect();
    let mut map = vec![usize::MAX; (nx + 1) * (ny + 1) * 2];
    let mut points: Vec<Vec3> = Vec::new();
    let mut cells = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            if solid(i, j) {
                continue;
            }
            let mut p = [0usize; 8];
            for (c, pc) in p.iter_mut().enumerate() {
                let (a, b, k) = (i + (c & 1), j + ((c >> 1) & 1), c >> 2);
                let g = a + (nx + 1) * (b + (ny + 1) * k);
                if map[g] == usize::MAX {
                    map[g] = points.len();
                    points.push([xs[a], ys[b], k as f64 * DEPTH]);
                }
                *pc = map[g];
            }
            let faces = vec![
                vec![p[0], p[2], p[6], p[4]], // x-
                vec![p[1], p[3], p[7], p[5]], // x+
                vec![p[0], p[1], p[5], p[4]], // y-
                vec![p[2], p[3], p[7], p[6]], // y+
                vec![p[0], p[1], p[3], p[2]], // z-
                vec![p[4], p[5], p[7], p[6]], // z+
            ];
            // the patch behind each of the four sides: an end of the domain, the plate, or none
            let side = |end: bool, outer: usize, plate: bool| match (end, plate) {
                (true, _) => Some(outer),
                (_, true) => Some(0),
                _ => None,
            };
            let patch = [
                side(i == 0, 1, i > 0 && solid(i - 1, j)),
                side(i + 1 == nx, 2, solid(i + 1, j)),
                side(j == 0, 3, j > 0 && solid(i, j - 1)),
                side(j + 1 == ny, 4, solid(i, j + 1)),
                Some(5),
                Some(5),
            ];
            for (f, at) in faces.iter().zip(patch) {
                if let Some(at) = at {
                    specs[at].faces.push(f.clone());
                }
            }
            cells.push(faces);
        }
    }
    Mesh::from_cell_faces(points, &cells, &specs).unwrap()
}

// ---- the runs ----

/// A mesh file that goes with its run.
struct MeshFile(PathBuf);

impl MeshFile {
    fn new(cuts: usize) -> MeshFile {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("rcfd-f1084-{}-{n}.rcfdmesh", std::process::id()));
        let mesh = NativeMesh {
            mesh: Some(flap_mesh(cuts)),
            ..NativeMesh::default()
        };
        write_file(&path, &mesh).unwrap();
        MeshFile(path)
    }
}

impl Drop for MeshFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// The run of the plate moved by the tables `motion` of the motion `flap`.
fn simulation(level: Level, motion: &str) -> Simulation {
    let file = MeshFile::new(level.cuts);
    let text = format!(
        r#"
[mesh]
source = "file"
file = "{}"
[physics]
nu = 0.01
rho = 1.0
[initial]
velocity = [1.0, 0.0, 0.0]
[boundaries.plate]
velocity = "fixed"
[boundaries.inlet]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.bottom]
velocity = "symmetry"
[boundaries.top]
velocity = "symmetry"
[solver]
algorithm = "piso"
convection = "linear_upwind"
non_orthogonal_correctors = 2
dt = {:?}
end_time = 1000.0
momentum_rel_tol = 1e-10
momentum_max_iter = 5000
pressure_rel_tol = 1e-10
pressure_abs_tol = 1e-14
pressure_max_iter = 5000
[reports.moment]
type = "moment"
patch = "plate"
direction = [0.0, 0.0, 1.0]
[dynamic_mesh]
enabled = true
moving_patches = ["plate"]
fixed_patches = ["inlet", "outlet", "bottom", "top"]
deformation = "smoothing"
region_motion = "flap"
[dynamic_mesh.smoothing]
method = "inverse_volume"
[motions.flap]
axis = [0.0, 0.0, 1.0]
{motion}"#,
        file.0.display().to_string().replace('\\', "/"),
        level.dt
    );
    let case = Case::parse_toml(&text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

fn step(s: &mut Simulation) {
    s.step();
    assert!(s.failure().is_none(), "{:?}", s.failure());
}

fn steps(level: Level, time: f64) -> usize {
    (time / level.dt).round() as usize
}

fn moment(s: &Simulation) -> f64 {
    let (_, value) = s.report_values().into_iter().find(|(n, _)| n == "moment").unwrap();
    value.unwrap_or_else(|e| panic!("{e}")).value
}

/// The moment of the plate held at `angle`, at the time `end` and 5 s before.
fn fixed(level: Level, angle: f64, end: f64) -> (f64, f64) {
    let mut s = simulation(
        level,
        &format!("kind = \"prescribed\"\nangle_expression = \"{angle:?} * (1 - exp(-t / 0.5 [s]))\"\n"),
    );
    (0..steps(level, end - 5.0)).for_each(|_| step(&mut s));
    let before = moment(&s);
    (0..steps(level, 5.0)).for_each(|_| step(&mut s));
    let last = moment(&s);
    println!(
        "fixed angle {:.2} deg, {} cells: M = {last:.8e} N m, 5 s before {before:.8e}",
        angle / DEGREE,
        s.pimple_solver().unwrap().p.values.len()
    );
    (last, before)
}

/// The moment curve: `M(theta) = theta P(theta^2)` through the points.
#[derive(Clone)]
struct Curve(Vec<(f64, f64)>);

impl Curve {
    fn over_angle(&self, square: f64) -> f64 {
        let at = |i: usize| self.0[i].0 * self.0[i].0;
        (0..self.0.len())
            .map(|i| {
                let others = (0..self.0.len()).filter(|&j| j != i);
                let weight: f64 = others.map(|j| (square - at(j)) / (at(i) - at(j))).product();
                weight * self.0[i].1 / self.0[i].0
            })
            .sum()
    }

    /// `dM/dtheta` at zero.
    fn slope(&self) -> f64 {
        self.over_angle(0.0)
    }

    /// The root of `k (theta - REST) = share M(theta)`, by bisection.
    fn root(&self, k: f64, share: f64) -> f64 {
        let f = |x: f64| k * (x - REST) - share * x * self.over_angle(x * x);
        let (mut a, mut b) = (REST, 7.0 * DEGREE);
        assert!(f(a) < 0.0 && f(b) > 0.0, "no root between 2 and 7 degrees");
        for _ in 0..80 {
            let m = 0.5 * (a + b);
            if f(m) < 0.0 {
                a = m;
            } else {
                b = m;
            }
        }
        0.5 * (a + b)
    }
}

/// The spring, damper and inertia of a solved run.
#[derive(Clone, Copy)]
struct Flap {
    stiffness: f64,
    rest: f64,
    damping: f64,
    inertia: f64,
    /// Speed at the start [rad/s].
    kick: f64,
}

impl Flap {
    /// Stiffness `ratio` times the slope `a` of the moment.
    fn new(ratio: f64, a: f64, rest: f64, kick: f64) -> Flap {
        Flap {
            stiffness: ratio * a,
            rest,
            damping: 0.7 * a,
            inertia: 0.5 * a,
            kick,
        }
    }

    /// The history of the run to `end`, or until the angle passes `gone`. The rows are those of ADR 1260.
    fn run(&self, level: Level, end: f64, gone: f64) -> MotionHistory {
        let Flap {
            stiffness,
            rest,
            damping,
            inertia,
            kick,
        } = *self;
        let mut s = simulation(
            level,
            &format!("kind = \"solved\"\ninertia = {inertia:?}\ninitial = {{ angular_velocity = {kick:?} }}\n[connectors.spring]\ntype = \"spring\"\na = \"flap.rotation\"\nstiffness = {stiffness:?}\nrest = {rest:?}\n[connectors.damper]\ntype = \"damper\"\na = \"flap.rotation\"\ndamping = {damping:?}\n"),
        );
        let mut h = MotionHistory {
            name: "flap".into(),
            solved: true,
            connectors: ["damper", "spring"]
                .map(|c| ConnectorTorque {
                    connector: c.into(),
                    torque: Vec::new(),
                })
                .into(),
            ..MotionHistory::default()
        };
        let mut row = |time: f64, angle: f64, speed: f64, acceleration: Option<f64>, fluid: f64| {
            let (d, k) = (-damping * speed, -stiffness * (angle - rest));
            h.time.push(time);
            h.angle.push(angle);
            h.speed.push(speed);
            h.acceleration.push(acceleration.unwrap_or((fluid + d + k) / inertia));
            h.fluid_torque.push(fluid);
            h.connectors[0].torque.push(d);
            h.connectors[1].torque.push(k);
            h.coupling_iterations.push(1);
            h.coupling_residual.push(0.0);
        };
        for n in 1..=steps(level, end) {
            step(&mut s);
            let m = s.dynamic_motion().unwrap();
            if n == 1 {
                // the start, under the load of the first step
                row(0.0, 0.0, kick, None, m.fluid_load);
            }
            row(
                n as f64 * level.dt,
                m.position,
                m.rate,
                Some(m.acceleration),
                m.fluid_load,
            );
            if m.position.abs() >= gone {
                break;
            }
        }
        h
    }
}

// ---- the checks ----

/// The curve through `angles` in degrees, and M1.
fn curve(level: Level, angles: &[f64]) -> (Curve, bool) {
    let mut ok = true;
    let mut points = Vec::new();
    for &a in angles {
        let (m, before) = fixed(level, a * DEGREE, END);
        let change = (before / m - 1.0).abs();
        ok &= met("M1", change <= 1e-4, format!("{a} deg: {change:.2e} (1e-4)"));
        points.push((a * DEGREE, m));
    }
    (Curve(points), ok)
}

/// E1, E2 and EN at the stiffness ratio `ratio`; the solved angle.
fn equilibrium(level: Level, c: &Curve, ratio: f64) -> (f64, bool) {
    let a = c.slope();
    let flap = Flap::new(ratio, a, REST, 0.0);
    let h = flap.run(level, END, f64::INFINITY);
    let (angle, speed) = (*h.angle.last().unwrap(), *h.speed.last().unwrap());
    let root = c.root(flap.stiffness, 1.0);
    let off = |x: f64| (angle / x - 1.0).abs();
    let (e, weak, dry) = (off(root), off(c.root(flap.stiffness, 0.95)), off(REST));
    println!(
        "k = {ratio} dM/dtheta = {:.6e} N m/rad: solved {:.6} deg, root {:.6} deg",
        flap.stiffness,
        angle / DEGREE,
        root / DEGREE
    );
    let mut ok = met("E1", e <= 5e-3, format!("k = {ratio} dM/dtheta: {e:.3e} (5e-3)"));
    let still = (speed / angle).abs();
    ok &= met(
        "E2",
        still <= 1e-4,
        format!("k = {ratio} dM/dtheta: {still:.2e} (1e-4)"),
    );
    ok &= met(
        "EN",
        weak >= 1e-2 && dry >= 1e-2,
        format!("k = {ratio} dM/dtheta: moment 5 % smaller {weak:.3e}, no moment {dry:.3e} (at least 1e-2)"),
    );
    (angle, ok)
}

/// DH: every row obeys the equation of motion.
fn balanced(h: &MotionHistory, inertia: f64) -> bool {
    let largest = |v: &[f64]| v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let scale = h
        .connectors
        .iter()
        .map(|c| largest(&c.torque))
        .fold(largest(&h.fluid_torque), f64::max);
    let rows = h.net_torque().into_iter().zip(&h.acceleration);
    let e = largest(&rows.map(|(n, a)| n - inertia * a).collect::<Vec<f64>>()) / scale;
    met("DH", e <= 1e-12, format!("{} rows: {e:.2e} (1e-12)", h.time.len()))
}

/// D1, D2 and DH.
fn divergence(level: Level, a: f64) -> bool {
    let mut ok = true;
    for (ratio, end) in [(0.7, 40.0), (1.3, 25.0)] {
        let flap = Flap::new(ratio, a, 0.0, 0.003);
        let h = flap.run(level, end, GONE);
        ok &= balanced(&h, flap.inertia);
        let outcomes = classify(&h);
        let fired = outcomes.fired();
        let (last, time) = (h.angle.last().unwrap().abs(), h.time.last().unwrap());
        let largest = h.angle.iter().fold(0.0f64, |m, x| m.max(x.abs()));
        let runaway = outcomes.not_classified.is_none() && outcomes.runaway.is_some();
        let what = format!(
            "k = {ratio} dM/dtheta: {:.4} deg at {time:.2} s, largest {:.4} deg, fired {fired:?}, not classified {:?}",
            last / DEGREE,
            largest / DEGREE,
            outcomes.not_classified
        );
        ok &= if ratio < 1.0 {
            met("D1", last >= GONE && runaway, what)
        } else {
            let returns = outcomes.not_classified.is_none() && last <= 0.2 * largest;
            met("D2", returns && !runaway, what)
        };
    }
    ok
}

/// The base mesh's curve, made once for the records of a run.
fn base() -> &'static (Curve, bool) {
    static CURVE: OnceLock<(Curve, bool)> = OnceLock::new();
    CURVE.get_or_init(|| curve(BASE, &[1.5, 3.0, 4.5, 6.0]))
}

/// The base mesh's equilibrium at twice the slope.
fn twice() -> (f64, bool) {
    static ANGLE: OnceLock<(f64, bool)> = OnceLock::new();
    *ANGLE.get_or_init(|| equilibrium(BASE, &base().0, 2.0))
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: run in release")]
fn q_the_coarse_flap_rests_at_the_root_and_diverges_below_the_slope() {
    let (c, mut ok) = curve(COARSE, &[1.5, 3.0, 4.5]);
    println!("Q: dM/dtheta = {:.6e} N m/rad", c.slope());
    ok &= equilibrium(COARSE, &c, 2.0).1;
    ok &= divergence(COARSE, c.slope());
    assert!(ok);
}

#[test]
#[ignore = "record of ADR 1362: minutes in release"]
fn a_the_moment_curve_is_steady_odd_and_smooth() {
    let (c, mut ok) = base().clone();
    println!("dM/dtheta = {:.6e} N m/rad", c.slope());
    let (zero, _) = fixed(BASE, 0.0, END);
    let m0 = (zero / c.0[3].1).abs();
    ok &= met("M0", m0 <= 1e-6, format!("{m0:.2e} (1e-6)"));
    let fewer = Curve(vec![c.0[0], c.0[1], c.0[3]]);
    for ratio in [2.0, 4.0] {
        let k = ratio * c.slope();
        let e = (fewer.root(k, 1.0) / c.root(k, 1.0) - 1.0).abs();
        ok &= met("M2", e <= 1e-3, format!("k = {ratio} dM/dtheta: {e:.2e} (1e-3)"));
    }
    assert!(ok);
}

#[test]
#[ignore = "record of ADR 1362: minutes in release"]
fn b_the_moment_on_three_meshes() {
    let [c, b, f] = [COARSE, BASE, FINE].map(|l| fixed(l, 4.5 * DEGREE, 20.0).0);
    let (first, second) = ((b / c - 1.0).abs(), (f / b - 1.0).abs());
    let g1 = (b / f - 1.0).abs();
    let mut ok = met("G1", g1 <= 5e-2, format!("base against fine {g1:.3e} (5e-2)"));
    let ratio = (b - c).abs() / (f - b).abs();
    ok &= met(
        "G2",
        ratio > 1.0,
        format!("coarse to base {first:.3e}, base to fine {second:.3e}, ratio {ratio:.2} (above 1)"),
    );
    assert!(ok);
}

#[test]
#[ignore = "record of ADR 1362: minutes in release"]
fn c_the_flap_rests_at_the_root_of_the_moment_curve() {
    let ok = twice().1;
    assert!(equilibrium(BASE, &base().0, 4.0).1 && ok);
}

#[test]
#[ignore = "record of ADR 1362: minutes in release"]
fn d_the_equilibrium_with_half_the_time_step() {
    let half = Level {
        dt: 0.5 * BASE.dt,
        ..BASE
    };
    let a = base().0.slope();
    let h = Flap::new(2.0, a, REST, 0.0).run(half, END, f64::INFINITY);
    let (x, y) = (twice().0, *h.angle.last().unwrap());
    let e = (y / x - 1.0).abs();
    let what = format!("{:.6} deg, halved {:.6} deg: {e:.3e} (5e-3)", x / DEGREE, y / DEGREE);
    assert!(met("T1", e <= 5e-3, what));
}

#[test]
#[ignore = "record of ADR 1362: minutes in release"]
fn e_the_flap_diverges_below_the_slope_and_not_above() {
    assert!(divergence(BASE, base().0.slope()));
}
