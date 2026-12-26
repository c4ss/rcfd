//! F-1045 (ADR 1568): a structure moves the walls of a turning rotor zone (`rcfd_fv::cosim::RotorWall`). Checks O (the
//! breathing cylinder of ADR 0931 D7 on a spring), M (resultants and wall points), S (one path in space, the rotor turning or
//! not), H (a rotor held at another angle), F (a fold, restore) and R (refusals). Limits as registered before this code ran;
//! each test prints its numbers and `met` or `MISSED` before its assertion.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Symmetry, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::cosim::{
    coupled_step, CoupledStep, CouplingError, CouplingSettings, Fluid, InterfaceMap, MapSettings, Participant,
    RotorWall, Structure,
};
use rcfd_fv::motion_mesh::{DeformingRotorJoin, SlidingJoin, SlidingPair};
use rcfd_fv::pimple::{CorrectorControl, PimpleSettings, PimpleSolver};
use rcfd_fv::sixdof::patch_face_forces;
use rcfd_fv::smoothing::SmoothingMethod;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_3d, cylinder_ogrid, Grading};
use rcfd_mesh::motion::{mat_vec, rotation_matrix};
use rcfd_mesh::sliding::SlidingInterface;
use std::f64::consts::{LN_2, PI, TAU};
use std::sync::Arc;

const Z: Vec3 = [0.0, 0.0, 1.0];

fn control(tol_rel: f64) -> SolveControl {
    SolveControl {
        tol_abs: 1e-16,
        tol_rel,
        max_iter: 5000,
    }
}

/// P of ADR 1290.
fn pair() -> SlidingInterface {
    let a = cylinder_ogrid(144, 8, 1.0, 1.5, Grading::Uniform, 0.1).unwrap();
    let b = cylinder_ogrid(120, 8, 1.5, 2.0, Grading::Uniform, 0.1).unwrap();
    SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap()
}

/// P3 of ADR 1290.
fn pair3() -> SlidingInterface {
    let a = annulus_3d(48, 4, 2, 1.0, 1.5, 0.4, 0.0, Grading::Uniform).unwrap();
    let b = annulus_3d(40, 4, 3, 1.5, 2.0, 0.4, 0.0, Grading::Uniform).unwrap();
    SlidingInterface::cylindrical(a, "outer", b, "inner", vec3::ZERO, Z, 1e-8).unwrap()
}

/// One of the two pairs: the pair, the deforming wall, the outer boundary, the planes at the ends.
struct Zone {
    iface: SlidingInterface,
    wall: &'static str,
    outer: &'static str,
    ends: &'static [&'static str],
}

fn flat() -> Zone {
    Zone {
        iface: pair(),
        wall: "cylinder",
        outer: "farfield",
        ends: &[],
    }
}

fn thick() -> Zone {
    Zone {
        iface: pair3(),
        wall: "inner",
        outer: "outer",
        ends: &["zmin", "zmax"],
    }
}

type Angle = fn(f64) -> f64;

/// The join of `zone` at `angle(0)` with its wall displaced by `d0`, and the flow at rest on it.
fn parts(
    zone: &Zone,
    angle: Angle,
    nu: f64,
    d0: impl Fn(Vec3) -> Vec3 + Send + Sync + 'static,
) -> (PimpleSolver, DeformingRotorJoin) {
    let names = |n: &[&str]| n.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let iface = zone.iface.clone();
    let cur = iface.mesh_at(angle(0.0)).unwrap();
    let wall = names(&[zone.wall]);
    let join = SlidingJoin::new(SlidingPair::Annulus { iface, cur }, wall.clone(), true, 1.0, nu);
    let d0 = Box::new(move |x, _| d0(x));
    let ends = names(zone.ends);
    let join = DeformingRotorJoin::new(join, wall, d0, &ends, SmoothingMethod::Laplacian, control(1e-14), 0.0).unwrap();
    let g = Arc::new(FvGeometry::new(Arc::new(join.mesh().clone())).unwrap());
    let mut u = VectorField::uniform("U", &g, vec3::ZERO);
    let still = Box::new(FixedValue::vector(vec3::ZERO));
    u.set_bc(&g, zone.wall, still).unwrap();
    u.set_bc(&g, zone.outer, Box::new(ZeroGradient)).unwrap();
    let mut p = ScalarField::uniform("p", &g, 0.0);
    p.set_bc(&g, zone.outer, Box::new(FixedValue::scalar(0.0))).unwrap();
    for end in zone.ends {
        u.set_bc(&g, end, Box::new(Symmetry)).unwrap();
        p.set_bc(&g, end, Box::new(Symmetry)).unwrap();
    }
    let mut s = PimpleSettings::piso(nu);
    s.convection = ConvScheme::Central;
    s.non_orth_correctors = 6;
    s.momentum_solver = control(1e-13);
    s.pressure_solver = control(1e-13);
    (PimpleSolver::new(g, u, p, s), join)
}

fn rotor_wall(zone: &Zone, angle: Angle, nu: f64, d0: impl Fn(Vec3) -> Vec3 + Send + Sync + 'static) -> RotorWall {
    let (flow, join) = parts(zone, angle, nu, d0);
    RotorWall::new(flow, join, Box::new(angle)).unwrap()
}

fn radial(x: Vec3) -> Vec3 {
    vec3::unit([x[0], x[1], 0.0])
}

/// NaN counts as infinite.
fn worst(m: &mut f64, x: f64) {
    *m = if x.is_nan() { f64::INFINITY } else { m.max(x) };
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

fn sum(v: &[Vec3]) -> Vec3 {
    v.iter().fold(vec3::ZERO, |a, x| vec3::add(a, *x))
}

fn turned(angle: f64, v: Vec3) -> Vec3 {
    mat_vec(&rotation_matrix(Z, angle), v)
}

/// The load of the fluid on every wall face in space, not through the participant's own `forces`.
fn space_loads(w: &RotorWall, zone: &Zone, nu: f64) -> Vec<Vec3> {
    let s = &w.flow;
    let wall = [zone.wall.to_string()];
    patch_face_forces(&s.geom, &s.u, &s.p, 1.0, nu, &wall, Some(&w.wall_dpdn)).unwrap()
}

// ---------------------------------------------------------------- the structures

/// Modes on nodes: a shape, a mass, a spring and a state each; trapezoidal rule with the force held over the step.
struct Modes {
    nodes: Vec<Vec3>,
    shapes: Vec<Vec<Vec3>>,
    mass: f64,
    spring: f64,
    q: Vec<f64>,
    v: Vec<f64>,
    t: f64,
    saved: (Vec<f64>, Vec<f64>, f64),
    calls: usize,
    /// The call of `advance` whose answer is 0.6 times the first shape, beyond the interface.
    fold_at: usize,
}

impl Modes {
    fn new(nodes: Vec<Vec3>, shapes: Vec<Vec<Vec3>>, mass: f64, spring: f64, q: Vec<f64>) -> Modes {
        let v = vec![0.0; q.len()];
        Modes {
            nodes,
            shapes,
            mass,
            spring,
            saved: (q.clone(), v.clone(), 0.0),
            q,
            v,
            t: 0.0,
            calls: 0,
            fold_at: 0,
        }
    }

    fn energy(&self) -> f64 {
        let e = |(q, v): (&f64, &f64)| 0.5 * self.mass * v * v + 0.5 * self.spring * q * q;
        self.q.iter().zip(&self.v).map(e).sum()
    }
}

impl Participant for Modes {
    fn name(&self) -> &str {
        "structure"
    }
    fn time(&self) -> f64 {
        self.t
    }
    fn checkpoint(&mut self) -> Result<(), String> {
        self.saved = (self.q.clone(), self.v.clone(), self.t);
        Ok(())
    }
    fn restore(&mut self) -> Result<(), String> {
        (self.q, self.v, self.t) = self.saved.clone();
        Ok(())
    }
}

impl Structure for Modes {
    fn node_coordinates(&self) -> Vec<Vec3> {
        self.nodes.clone()
    }
    fn advance(&mut self, dt: f64, forces: &[Vec3]) -> Result<Vec<Vec3>, String> {
        self.calls += 1;
        for (j, shape) in self.shapes.iter().enumerate() {
            let f: f64 = shape.iter().zip(forces).map(|(a, b)| vec3::dot(*a, *b)).sum();
            let (q, v, m, k) = (self.q[j], self.v[j], self.mass, self.spring);
            let next = (q + dt * v + dt * dt / (2.0 * m) * (f - 0.5 * k * q)) / (1.0 + k * dt * dt / (4.0 * m));
            self.q[j] = next;
            self.v[j] = 2.0 * (next - q) / dt - v;
        }
        self.t += dt;
        if self.calls == self.fold_at {
            return Ok(self.shapes[0].iter().map(|a| vec3::scale(*a, 0.6)).collect());
        }
        let mut d = vec![vec3::ZERO; self.nodes.len()];
        for (q, shape) in self.q.iter().zip(&self.shapes) {
            for (x, a) in d.iter_mut().zip(shape) {
                *x = vec3::add(*x, vec3::scale(*a, *q));
            }
        }
        Ok(d)
    }
}

/// The map of a structure whose nodes are the wall points.
fn matching(w: &RotorWall) -> InterfaceMap {
    let n = w.point_coordinates().len();
    InterfaceMap::new((0..n).map(|i| vec![(i, 1.0)]).collect(), n, w.face_points()).unwrap()
}

// ---------------------------------------------------------------- O: the breathing cylinder on a spring

/// The added mass of ADR 0931 D7 at `a = 1`, `b = 2`, `L = 0.1`.
const ADDED: f64 = TAU * 0.1 * LN_2;
const LEAST: f64 = 0.5;

fn breathing(angle: Angle) -> (RotorWall, Modes, InterfaceMap, CouplingSettings) {
    let w = rotor_wall(&flat(), angle, 0.01, |x| vec3::scale(radial(x), 0.01));
    let nodes = w.point_coordinates();
    let shape = nodes.iter().map(|x| radial(*x)).collect();
    let s = Modes::new(nodes, vec![shape], ADDED, 2.0 * ADDED * TAU * TAU, vec![0.01]);
    let map = matching(&w);
    let settings = CouplingSettings {
        tolerance: 1e-6,
        ..CouplingSettings::least_squares(LEAST)
    };
    (w, s, map, settings)
}

struct Oscillation {
    frequency: f64,
    energy: f64,
    iterations: (usize, usize),
    left: f64,
    history: Vec<f64>,
}

fn oscillation(angle: Angle) -> Oscillation {
    let (mut w, mut s, map, settings) = breathing(angle);
    let (dt, zone) = (0.01, flat());
    let release = s.energy();
    let place = |w: &RotorWall| -> Vec<Vec3> {
        let mesh = w.join().mesh();
        let faces = mesh.patch("cylinder").unwrap().faces();
        let centre = |f: usize| {
            let ids = mesh.face_points(f);
            let all: Vec<Vec3> = ids.iter().map(|&q| mesh.points()[q]).collect();
            turned(-w.angle(), vec3::scale(sum(&all), 1.0 / ids.len() as f64))
        };
        faces.map(centre).collect()
    };
    let mut out = Oscillation {
        frequency: 0.0,
        energy: 0.0,
        iterations: (usize::MAX, 0),
        left: 0.0,
        history: vec![s.q[0]],
    };
    let (mut work, mut before, mut crossings) = (0.0, place(&w), Vec::new());
    for n in 0..1005 {
        let step = coupled_step(&mut w, &mut s, &map, dt, &settings).unwrap();
        out.iterations.0 = out.iterations.0.min(step.iterations);
        out.iterations.1 = out.iterations.1.max(step.iterations);
        let after = place(&w);
        for ((x, y), f) in before.iter().zip(&after).zip(space_loads(&w, &zone, 0.01)) {
            work += vec3::dot(f, turned(w.angle(), vec3::sub(*y, *x)));
        }
        before = after;
        worst(&mut out.energy, (work - (s.energy() - release)).abs() / release);
        let (q0, q1) = (out.history[n], s.q[0]);
        if q0 < 0.0 && q1 >= 0.0 {
            crossings.push((n as f64 + q0 / (q0 - q1)) * dt);
        }
        out.history.push(q1);
    }
    let last = crossings.len() - 1;
    out.frequency = last as f64 / (crossings[last] - crossings[0]);
    out.left = s.energy() / release;
    out
}

#[test]
fn o_the_breathing_cylinder_on_a_spring() {
    let still: Angle = |_| 0.0;
    let runs = std::thread::scope(|s| {
        [still, |t| 2.0 * t]
            .map(|a| s.spawn(move || oscillation(a)))
            .map(|h| h.join().unwrap())
    });
    let mut ok = true;
    for (r, speed) in runs.iter().zip([0, 2]) {
        ok &= met(
            "O1",
            (r.frequency - 1.0).abs() <= 1e-2,
            format!("speed {speed}: frequency {:.6} against 1 (1e-2)", r.frequency),
        );
        ok &= met(
            "O3",
            r.energy <= 1e-4,
            format!("speed {speed}: work less energy {:.2e} of the release (1e-4)", r.energy),
        );
        println!(
            "O4: speed {speed}: all steps converged in {:?} iterations; energy left {:.4}",
            r.iterations, r.left
        );
    }
    let between = (runs[1].frequency / runs[0].frequency - 1.0).abs();
    ok &= met(
        "O2",
        between <= 2e-3,
        format!("speed 2 against speed 0: {between:.2e} (2e-3)"),
    );
    let mut apart = 0.0;
    for (x, y) in runs[0].history.iter().zip(&runs[1].history) {
        worst(&mut apart, (x - y).abs() / 0.01);
    }
    println!("O: the two displacements differ by {apart:.2e} of the release (no limit)");
    assert!(ok);
}

// ---------------------------------------------------------------- M: resultants and wall points

/// The wavy wall of ADR 1290 without its axial part.
fn wavy(x: Vec3, t: f64) -> Vec3 {
    let (s, phi, r) = ((4.0 * t).sin(), x[1].atan2(x[0]), radial(x));
    let radially = vec3::scale(r, 0.1 * s * (1.0 + 0.5 * (3.0 * phi).cos()));
    vec3::add(radially, vec3::scale(vec3::cross(Z, r), 0.05 * s * (2.0 * phi).sin()))
}

/// Nodes `n` round at the heights `z`, and their quadrilaterals.
fn ring(n: usize, z: &[f64]) -> (Vec<Vec3>, Vec<Vec<usize>>) {
    let at = |k: usize, z: f64| {
        let phi = TAU * k as f64 / n as f64;
        [phi.cos(), phi.sin(), z]
    };
    let nodes = z.iter().flat_map(|&z| (0..n).map(move |k| at(k, z))).collect();
    let quad = |l: usize, k: usize| {
        let (a, b) = (l * n + k, l * n + (k + 1) % n);
        vec![a, b, b + n, a + n]
    };
    let quads = (0..z.len() - 1).flat_map(|l| (0..n).map(move |k| quad(l, k))).collect();
    (nodes, quads)
}

/// M1 to M3 on `zone`; `coarse`: the structure has these nodes round at these heights, else the wall points.
fn resultants(name: &str, zone: &Zone, angle: Angle, coarse: Option<(usize, &[f64])>) -> bool {
    let mut w = rotor_wall(zone, angle, 0.1, |_| vec3::ZERO);
    let points = w.point_coordinates();
    let (nodes, map) = match coarse {
        None => (points.clone(), matching(&w)),
        Some((n, z)) => {
            let (nodes, quads) = ring(n, z);
            let how = MapSettings::projection(0.05);
            let (map, _) = InterfaceMap::build(&nodes, &quads, &points, w.face_points(), &how).unwrap();
            (nodes, map)
        }
    };
    let (mut ef, mut em, mut ex) = (0.0, 0.0, 0.0);
    let (mut tf, mut tm) = (0.0, 0.0);
    for _ in 0..40 {
        let t1 = w.time() + 0.005;
        let q: Vec<Vec3> = nodes.iter().map(|x| wavy(*x, t1)).collect();
        let d = map.displacement_to_points(&q).unwrap();
        let nodal = map.forces_to_nodes(&w.advance(0.005, &d).unwrap()).unwrap();
        // the turn is formed here from the prescribed angle, not read from the participant
        let turn = angle(t1);
        let load = space_loads(&w, zone, 0.1);
        let (m, faces) = (&w.flow.geom.mesh, w.flow.geom.mesh.patch(zone.wall).unwrap().faces());
        let arms = nodes.iter().zip(&q).map(|(x, q)| vec3::add(*x, *q));
        let moments: Vec<Vec3> = arms.zip(&nodal).map(|(x, f)| vec3::cross(x, *f)).collect();
        let fluid: Vec<Vec3> = faces
            .zip(&load)
            .map(|(f, l)| vec3::cross(m.face_centres()[f], *l))
            .collect();
        let (force, moment) = (sum(&load), sum(&fluid));
        worst(&mut ef, vec3::norm(vec3::sub(turned(turn, sum(&nodal)), force)));
        worst(&mut em, vec3::norm(vec3::sub(turned(turn, sum(&moments)), moment)));
        worst(&mut tf, vec3::norm(force));
        worst(&mut tm, vec3::norm(moment));
        // the wall points of the joined mesh, face by face
        let faces = m.patch(zone.wall).unwrap().faces();
        for (f, ids) in faces.zip(w.face_points()) {
            assert_eq!(m.face_points(f).len(), ids.len());
            for (&p, &i) in m.face_points(f).iter().zip(&ids) {
                let want = turned(turn, vec3::add(points[i], d[i]));
                worst(&mut ex, vec3::norm(vec3::sub(m.points()[p], want)));
            }
        }
    }
    let (ef, em) = (ef / tf, em / tm);
    println!("{name}: largest force {tf:.3e}, moment {tm:.3e}");
    let mut ok = met("M1", ef <= 1e-12, format!("{name}: force resultant {ef:.2e} (1e-12)"));
    ok &= met("M2", em <= 1e-12, format!("{name}: moment resultant {em:.2e} (1e-12)"));
    ok & met("M3", ex <= 1e-12, format!("{name}: wall points {ex:.2e} (1e-12)"))
}

fn all_resultants(angle: Angle) -> bool {
    let mut ok = resultants("P matching", &flat(), angle, None);
    ok &= resultants("P 3:2", &flat(), angle, Some((96, &[0.0, 0.1])));
    ok & resultants("P3 3:2", &thick(), angle, Some((32, &[0.0, 0.2, 0.4])))
}

#[test]
fn m_resultants_and_wall_points_at_rest() {
    assert!(all_resultants(|_| 0.0));
}

#[test]
fn m_resultants_and_wall_points_while_the_zone_turns() {
    assert!(all_resultants(|t| 2.0 * t));
}

// ---------------------------------------------------------------- S: one path in space

/// The resultant in space of every step while the wall goes along x in space.
fn straight(angle: Angle) -> Vec<Vec3> {
    let mut w = rotor_wall(&flat(), angle, 0.1, |_| vec3::ZERO);
    let n = w.point_coordinates().len();
    let one = |_| {
        let t1 = w.time() + 0.005;
        let d = turned(-angle(t1), [0.05 * (1.0 - (TAU * t1).cos()), 0.0, 0.0]);
        turned(angle(t1), sum(&w.advance(0.005, &vec![d; n]).unwrap()))
    };
    (0..100).map(one).collect()
}

#[test]
fn s_one_path_in_space_gives_one_load() {
    let (rest, turning) = (straight(|_| 0.0), straight(|t| 2.0 * t));
    let (mut e, mut top) = (0.0, 0.0);
    for (a, b) in rest.iter().zip(&turning) {
        worst(&mut e, vec3::norm(vec3::sub(*a, *b)));
        worst(&mut top, vec3::norm(*a));
    }
    let e = e / top;
    assert!(met(
        "S1",
        e <= 5e-2,
        format!("largest force {top:.3e}, apart by {e:.2e} (5e-2)")
    ));
}

// ---------------------------------------------------------------- H: the rotor held at another angle

fn lateral(angle: Angle) -> Vec<Vec3> {
    let start = |_| [0.02, 0.01, 0.0];
    let mut w = rotor_wall(&flat(), angle, 0.01, start);
    let nodes = w.point_coordinates();
    let along = |a: Vec3| vec![vec3::scale(a, 1.0); nodes.len()];
    let shapes = vec![along([1.0, 0.0, 0.0]), along([0.0, 1.0, 0.0])];
    let mut s = Modes::new(nodes, shapes, 0.4, 23.0, vec![0.02, 0.01]);
    let map = matching(&w);
    let settings = CouplingSettings {
        tolerance: 1e-6,
        ..CouplingSettings::least_squares(LEAST)
    };
    let one = |_| {
        coupled_step(&mut w, &mut s, &map, 0.01, &settings).unwrap();
        [s.q[0], s.q[1], 0.0]
    };
    (0..60).map(one).collect()
}

#[test]
fn h_a_rotor_held_at_another_angle_is_the_same_rotor() {
    let (zero, held) = (lateral(|_| 0.0), lateral(|_| 75.0 * PI / 180.0));
    let mut e = 0.0;
    for (a, b) in zero.iter().zip(&held) {
        worst(&mut e, vec3::norm(vec3::sub(*a, *b)) / 0.02);
    }
    let last = zero[59];
    assert!(met(
        "H1",
        e <= 1e-8,
        format!(
            "ends at ({:.5}, {:.5}); 75 degrees against 0: {e:.2e} (1e-8)",
            last[0], last[1]
        )
    ));
}

// ---------------------------------------------------------------- F: a fold, restore

fn bits(w: &RotorWall, s: &Modes) -> Vec<u64> {
    let f = &w.flow;
    let u =
        f.u.values
            .iter()
            .chain(f.geom.mesh.points())
            .chain(w.join().mesh().points());
    let wall = f.u.boundary_values(&f.geom);
    let mut all: Vec<u64> = u.chain(&wall).flatten().map(|x| x.to_bits()).collect();
    let scalars =
        f.p.values
            .iter()
            .chain(&f.phi)
            .chain(&w.wall_dpdn)
            .chain(&s.q)
            .chain(&s.v);
    all.extend(scalars.map(|x| x.to_bits()));
    all.extend([f.time, w.angle(), s.t].map(f64::to_bits));
    all.extend(w.forces().unwrap().iter().flatten().map(|x| x.to_bits()));
    all.push(f.history.len() as u64);
    all
}

#[test]
fn f_a_folded_mesh_stops_the_step_and_restores_both() {
    let turning: Angle = |t| 2.0 * t;
    let (mut w0, mut s0, map, settings) = breathing(turning);
    let one = |w: &mut RotorWall, s: &mut Modes| -> Result<CoupledStep, CouplingError> {
        coupled_step(w, s, &map, 0.01, &settings)
    };
    let mut plain = Vec::new();
    for _ in 0..6 {
        one(&mut w0, &mut s0).unwrap();
        plain.push(bits(&w0, &s0));
    }
    let mut ok = true;
    for iteration in [1, 2] {
        let (mut w, mut s, ..) = breathing(turning);
        for _ in 0..3 {
            one(&mut w, &mut s).unwrap();
        }
        s.fold_at = s.calls + iteration;
        let said = one(&mut w, &mut s).unwrap_err();
        println!("{said}");
        let cell = said
            .message
            .split("cell ")
            .nth(1)
            .is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit()));
        let named = said.participant == "fluid" && said.iteration == iteration && cell;
        ok &= met(
            "F1",
            named,
            format!("iteration {iteration}: fluid, the iteration and a cell are named"),
        );
        let same = bits(&w, &s) == plain[2];
        ok &= met(
            "F1",
            same,
            format!("iteration {iteration}: both participants at the start of the step"),
        );
        let on = (3..6).all(|n| {
            one(&mut w, &mut s).unwrap();
            bits(&w, &s) == plain[n]
        });
        ok &= met("F1", on, format!("iteration {iteration}: the steps after it"));
    }
    assert!(ok);
}

#[test]
fn f_restore_after_two_steps() {
    let mut w = rotor_wall(&flat(), |t| 2.0 * t, 0.1, |_| vec3::ZERO);
    let s = Modes::new(Vec::new(), Vec::new(), 1.0, 1.0, Vec::new());
    let points = w.point_coordinates();
    let step = |w: &mut RotorWall| {
        let t1 = w.time() + 0.005;
        let d: Vec<Vec3> = points.iter().map(|x| wavy(*x, t1)).collect();
        w.advance(0.005, &d).unwrap();
    };
    step(&mut w);
    w.checkpoint().unwrap();
    let start = bits(&w, &s);
    let mut two = || {
        step(&mut w);
        step(&mut w);
        let end = bits(&w, &s);
        w.restore().unwrap();
        (end, bits(&w, &s))
    };
    let (first, second) = (two(), two());
    let ok = first.1 == start && second.1 == start && first.0 == second.0 && first.0 != start;
    assert!(met("F2", ok, "restore after two steps, and the two again: bits".into()));
}

// ---------------------------------------------------------------- R: refusals

fn refused<T>(what: Result<T, String>, part: &str) -> bool {
    let text = what.err().unwrap_or_else(|| "NOT REFUSED".into());
    met("R1", text.contains(part), text)
}

#[test]
fn r_refusals_by_name() {
    let zone = flat();
    let make = |angle: Angle, change: fn(&mut PimpleSolver)| {
        let (mut flow, join) = parts(&zone, |_| 0.0, 0.1, |_| vec3::ZERO);
        change(&mut flow);
        RotorWall::new(flow, join, Box::new(angle))
    };
    let mut ok = refused(make(|_| 0.1, |_| ()), "the rotor is at 0.1 rad");
    ok &= refused(make(|_| f64::NAN, |_| ()), "the rotor is at NaN rad");
    ok &= refused(
        make(
            |_| 0.0,
            |s| s.settings.corrector_control = Some(CorrectorControl::registered()),
        ),
        "corrector_control",
    );
    ok &= refused(
        make(|_| 0.0, |s| s.settings.outer_scale_window = Some(3)),
        "outer_scale_window",
    );
    let (_, join) = parts(&zone, |_| 0.0, 0.1, |_| vec3::ZERO);
    let (other, _) = parts(&zone, |_| 0.0, 0.1, |x| vec3::scale(radial(x), 0.1));
    ok &= refused(
        RotorWall::new(other, join, Box::new(|_| 0.0)),
        "does not stand on the join's mesh",
    );
    let mut w = make(|_| 0.0, |_| ()).unwrap();
    ok &= refused(w.restore(), "without a checkpoint");
    ok &= refused(w.advance(0.01, &[vec3::ZERO]), "1 displacements for 288 wall points");
    let n = w.point_coordinates().len();
    ok &= refused(w.advance(0.01, &vec![[f64::NAN, 0.0, 0.0]; n]), "not finite");
    assert!(ok);
}
