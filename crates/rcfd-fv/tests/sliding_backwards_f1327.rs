//! F-1327 (ADR 1398): a rotor sector that turns backwards. M1, M2, M4: a run against the run of the mirrored geometry turned the
//! other way, prescribed and solved, Euler and BDF2, with C1 (volume, flux and seam balances) in every step. C2: uniform axial flow.
//! R1: an angle of +-5e-162. B1: the meshes of angles that are not negative. Limits as registered in ADR 1398 before this file
//! existed; every number is printed before its assertion.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::fsi::Relaxation;
use rcfd_fv::motion_coupling::{step_implicit, RotationCoupling};
use rcfd_fv::motion_mesh::{step_explicit, MotionSource, Prescribed, SlidingJoin, SlidingPair, SolvedRotation};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::region_dof::{ConnectorKind, ConnectorSpec, DofRef, DofSpec, DofSystem, MotionSpec};
use rcfd_fv::sixdof::Integrator;
use rcfd_fv::{FvGeometry, Profile, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_3d_sector, annulus_sector, Grading};
use rcfd_mesh::motion::moved_mesh;
use rcfd_mesh::sliding_periodic::PeriodicSlidingInterface;
use rcfd_mesh::{Mesh, PatchKind};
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
const BDF2: TimeScheme = TimeScheme::Bdf2;

/// NaN counts as infinite.
fn worst(m: &mut f64, x: f64) {
    *m = if x.is_nan() { f64::INFINITY } else { m.max(x) };
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

/// The mirror that turns the sense of the axis.
fn mirror(x: Vec3) -> Vec3 {
    [x[0], -x[1], x[2]]
}

#[derive(Clone, Copy, PartialEq)]
enum Nodes {
    /// With the default treatment of the periodic faces.
    Uneven,
    /// With the settings of `sector_as_annulus` (ADR 1357), so that a wrap pair is discretised as a direct face.
    Uniform,
}

/// The nodes moved around so that the sector is not its own mirror image.
fn uneven(m: Mesh) -> Mesh {
    let to = |x: &Vec3| {
        let (r, s) = (x[0].hypot(x[1]), x[1].atan2(x[0]) / P);
        let t = P * (s + 0.05 * (1.0 - (TAU * s).cos()));
        [r * t.cos(), r * t.sin(), x[2]]
    };
    let points = m.points().iter().map(to).collect();
    moved_mesh(&m, points).unwrap()
}

/// The mirror image of a mesh: the cells, faces and points numbered alike, the faces reversed.
fn mirrored(m: &Mesh) -> Mesh {
    let mut t = m.topology().clone();
    t.points.iter_mut().for_each(|x| *x = mirror(*x));
    for f in 0..t.face_offsets.len() - 1 {
        let (a, b) = (t.face_offsets[f], t.face_offsets[f + 1]);
        t.face_points[a + 1..b].reverse();
    }
    for p in &mut t.patches {
        if let Some(r) = &mut p.rotation {
            r.angle = -r.angle;
        }
    }
    Mesh::from_topology(t).unwrap()
}

/// The pair of the sector, or its mirror image; `Nodes::Uniform` for the runs beside a boundary (amendment 3).
fn pair(image: bool, nodes: Nodes) -> PeriodicSlidingInterface {
    let uneven = |m: Mesh| if nodes == Nodes::Uneven { uneven(m) } else { m };
    let a = uneven(annulus_sector(24, 8, 1.0, 1.5, P, Grading::Uniform, 0.1).unwrap());
    let b = uneven(annulus_sector(20, 8, 1.5, 2.0, P, Grading::Uniform, 0.1).unwrap());
    let (a, b) = if image { (mirrored(&a), mirrored(&b)) } else { (a, b) };
    PeriodicSlidingInterface::sector(a, "outer", b, "inner", vec3::ZERO, Z, P, 1e-8).unwrap()
}

fn geom_of(m: &Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(m.clone())).unwrap())
}

/// A steady flow between cylinders and three waves in a pitch, zero on the outer wall.
fn start(x: Vec3) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let q = (r * r - 1.0) * (4.0 - r * r);
    let ur = 0.09 * q * q / r * (6.0 * t).cos();
    let ut = 2.0 * (4.0 / (3.0 * r) - r / 3.0) - 0.06 * q * r * (5.0 - 2.0 * r * r) * (6.0 * t).sin();
    [ur * t.cos() - ut * t.sin(), ur * t.sin() + ut * t.cos(), 0.0]
}

fn settings(scheme: TimeScheme) -> PimpleSettings {
    let mut st = PimpleSettings::pimple(0.01, 3);
    st.convection = ConvScheme::Central;
    st.non_orth_correctors = 14;
    st.momentum_solver = TIGHT;
    st.pressure_solver = TIGHT;
    st.alpha_u = 1.0;
    st.alpha_p = 1.0;
    st.time_scheme = scheme;
    st
}

/// What moves the rotor.
enum Drive {
    Angle(fn(f64) -> f64),
    /// A solved rotor, sub-iterated or not.
    Solved(bool),
}

const TORQUE: f64 = 1.7;

/// Largest balances of C1 over the steps: volume, flux taken over, continuity, wrap pairs.
type Balance = [f64; 4];

/// A motion: its name, its angle, the steps, the least and the largest image.
type Row = (&'static str, fn(f64) -> f64, usize, [i64; 2]);

struct Run {
    s: PimpleSolver,
    join: SlidingJoin,
    /// The images after every step.
    images: Vec<i64>,
    angles: Vec<f64>,
    c1: Balance,
}

impl Run {
    /// The pair or its mirror image at rest, `walls` the rotor's speed at the start.
    fn new(image: bool, scheme: TimeScheme, speed: f64, nodes: Nodes) -> Run {
        let iface = pair(image, nodes);
        let cur = iface.mesh_turned(0.0).unwrap();
        let pair = SlidingPair::Sector {
            iface,
            cur,
            coupled: true,
        };
        let mut join = SlidingJoin::new(pair, vec!["inner".into()], false, 1.0, 0.01);
        join.set_bdf2(scheme == BDF2).unwrap();
        let g = geom_of(join.mesh());
        let field = move |x: Vec3| if image { mirror(start(mirror(x))) } else { start(x) };
        let mut u = VectorField::from_fn("U", &g, field);
        for (wall, speed) in [("inner", speed), ("outer", 0.0)] {
            let cf = g.mesh.face_centres();
            let v = g.mesh.patch(wall).unwrap().faces();
            let v = v.map(|f| vec3::scale(vec3::cross(Z, cf[f]), speed)).collect();
            u.set_bc(&g, wall, Box::new(FixedValue(Profile::PerFace(v)))).unwrap();
        }
        let p = ScalarField::uniform("p", &g, 0.0);
        let mut st = settings(scheme);
        if nodes == Nodes::Uniform {
            st.rotational_periodic_implicit = true;
            st.coupled_non_orth = true;
            st.sliding_seam_ddt = true;
        }
        Run {
            s: PimpleSolver::new(g, u, p, st),
            join,
            images: Vec::new(),
            angles: Vec::new(),
            c1: [0.0; 4],
        }
    }

    fn step(&mut self, source: &mut dyn MotionSource, implicit: bool) {
        if implicit {
            let c = RotationCoupling {
                relaxation: Relaxation::Aitken { initial: 0.5, max: 2.0 },
                tolerance: 1e-10,
                torque_scale: TORQUE,
                max_iterations: 40,
            };
            step_implicit(source, &mut self.join, &mut self.s, DT, &c).unwrap();
        } else {
            step_explicit(source, &mut self.join, &mut self.s, DT).unwrap();
        }
        assert!(self.s.diverged.is_none(), "the flow diverged");
        self.images.push(self.join.image().unwrap());
        let r = *self.join.record().unwrap();
        self.angles.push(r.angle);
        let m = &self.s.geom.mesh;
        let mut sums = vec![0.0; m.n_cells()];
        for (f, x) in self.s.phi.iter().enumerate() {
            sums[m.owner()[f]] += x;
            if f < m.n_internal_faces() {
                sums[m.neighbour()[f]] -= x;
            }
        }
        let area = m.face_area_vectors().iter().map(|s| vec3::norm(*s)).fold(0.0, f64::max);
        worst(&mut self.c1[0], r.gcl);
        // the first step takes over the start field, which is not divergence-free (amendment 1)
        if self.images.len() > 1 {
            worst(&mut self.c1[1], r.flux_residual.unwrap());
        }
        sums.iter().for_each(|x| worst(&mut self.c1[2], x.abs() / area));
        for &(a, b) in self.join.wrap_pairs().unwrap() {
            worst(&mut self.c1[3], (self.s.phi[a] + self.s.phi[b]).abs() / area);
        }
    }

    /// The velocity in the laboratory, the rotor's cells turned by its image.
    fn laboratory(&self) -> Vec<Vec3> {
        let k = self.join.image().unwrap();
        let (s, c) = (k as f64 * P).sin_cos();
        let turned = |u: &Vec3| [c * u[0] - s * u[1], s * u[0] + c * u[1], u[2]];
        let n = 24 * 8;
        let u = &self.s.u.values;
        u[..n].iter().map(turned).chain(u[n..].iter().copied()).collect()
    }

    fn balances(&self, what: &str) -> bool {
        let c = self.c1;
        let text = format!(
            "{what}: volume {:.2e} (1e-12), flux taken over {:.2e} (1e-10), continuity {:.2e} (1e-10), wrap pairs {:.2e} (1e-12)",
            c[0], c[1], c[2], c[3]
        );
        met(
            "C1",
            c[0] <= 1e-12 && c[1] <= 1e-10 && c[2] <= 1e-10 && c[3] <= 1e-12,
            text,
        )
    }
}

/// `n` steps by `drive`; `back` turns the motion's sense, `image` mirrors the geometry.
fn run(image: bool, back: bool, scheme: TimeScheme, drive: &Drive, n: usize) -> Run {
    run_on(Nodes::Uneven, image, back, scheme, drive, n)
}

fn run_on(nodes: Nodes, image: bool, back: bool, scheme: TimeScheme, drive: &Drive, n: usize) -> Run {
    let sign = if back { -1.0 } else { 1.0 };
    match drive {
        Drive::Angle(angle) => {
            let angle = *angle;
            let mut r = Run::new(image, scheme, sign * angle(DT) / DT, nodes);
            let turn = Box::new(move |t| sign * angle(t));
            let mut source = Prescribed::new(vec3::ZERO, Z, turn, Box::new(|_| vec3::ZERO));
            (0..n).for_each(|_| r.step(&mut source, false));
            r
        }
        Drive::Solved(implicit) => {
            let speed = sign * 2.0;
            let mut r = Run::new(image, scheme, speed, nodes);
            let system = DofSystem::new(
                vec![MotionSpec {
                    name: "rotor".into(),
                    region: None,
                    dofs: vec![DofSpec::rotation("spin", Z, vec3::ZERO, 1.0).starting(0.0, speed)],
                }],
                vec![ConnectorSpec {
                    name: "drive".into(),
                    kind: ConnectorKind::ConstantLoad { value: -sign * TORQUE },
                    a: DofRef::new("rotor", "spin"),
                    b: None,
                }],
            );
            let mut source = SolvedRotation::new(system.unwrap(), "rotor", "spin", Integrator::Rk4, 6).unwrap();
            (0..n).for_each(|_| r.step(&mut source, *implicit));
            r
        }
    }
}

/// The largest differences in velocity, pressure and angle of `a` and the mirror image `b`, over the largest speed, the
/// largest pressure and one.
fn apart(a: &Run, b: &Run) -> [f64; 3] {
    let mut d = [0.0; 3];
    let (mut top, mut high) = (0.0, 0.0);
    for (u, v) in a.s.u.values.iter().zip(&b.s.u.values) {
        worst(&mut d[0], vec3::norm(vec3::sub(*u, mirror(*v))));
        worst(&mut top, vec3::norm(*u));
    }
    let mean = |r: &Run| r.s.p.values.iter().sum::<f64>() / r.s.p.values.len() as f64;
    let (pa, pb) = (mean(a), mean(b));
    for (p, q) in a.s.p.values.iter().zip(&b.s.p.values) {
        worst(&mut d[1], (p - pa - q + pb).abs());
        worst(&mut high, (p - pa).abs());
    }
    for (x, y) in a.angles.iter().zip(&b.angles) {
        worst(&mut d[2], (x + y).abs());
    }
    [d[0] / top, d[1] / high, d[2]]
}

fn against_mirror(id: &str, what: &str, a: &Run, b: &Run) -> bool {
    let d = apart(a, b);
    let opposite = a.images.iter().zip(&b.images).all(|(x, y)| *x == -y);
    let (low, high) = (a.images.iter().min().unwrap(), a.images.iter().max().unwrap());
    let text = format!(
        "{what}: velocity {:.2e}, pressure {:.2e}, angle {:.2e} (1e-10); images {low} to {high}, the mirror's opposite: {opposite}",
        d[0], d[1], d[2]
    );
    met(id, d.iter().all(|x| *x <= 1e-10) && opposite, text)
}

#[test]
fn m1_a_prescribed_backward_motion_is_the_mirror_of_the_forward_one() {
    let rounding = |t: f64| 1e-9 * t / DT;
    let far = |t: f64| 2.0 * t;
    let there_and_back = |t: f64| 1.4 * (2.0 * t).sin();
    let motions: [Row; 3] = [
        ("1e-9 a step", rounding, 40, [0, 0]),
        ("3.2 pitches", far, 168, [-3, 0]),
        ("a reversal", there_and_back, 314, [-1, 1]),
    ];
    let mut ok = true;
    for scheme in [EULER, BDF2] {
        for (what, angle, n, images) in &motions {
            let drive = Drive::Angle(*angle);
            let (a, b) = (
                run(false, true, scheme, &drive, *n),
                run(true, false, scheme, &drive, *n),
            );
            let what = format!("{scheme:?}, {what}");
            let seen = [*a.images.iter().min().unwrap(), *a.images.iter().max().unwrap()];
            assert_eq!(seen, *images, "{what}: the images");
            ok &= against_mirror("M1", &what, &a, &b);
            ok &= a.balances(&what);
        }
        // the negative control: the mirror image turned the same way
        let drive = Drive::Angle(far);
        let d = apart(
            &run(false, true, scheme, &drive, 168),
            &run(true, true, scheme, &drive, 168),
        );
        ok &= met(
            "control",
            d[0] > 1e-3,
            format!("{scheme:?}, the same sense: {:.2e} (above 1e-3)", d[0]),
        );
    }
    assert!(ok);
}

#[test]
fn m2_a_solved_rotor_that_turns_back_is_the_mirror() {
    let mut ok = true;
    for scheme in [EULER, BDF2] {
        for implicit in [false, true] {
            let drive = Drive::Solved(implicit);
            let (a, b) = (
                run(false, false, scheme, &drive, 380),
                run(true, true, scheme, &drive, 380),
            );
            let what = format!(
                "{scheme:?}, implicit {implicit}, ends at {:.3} pitches",
                a.angles.last().unwrap() / P
            );
            let seen = (*a.images.iter().max().unwrap(), *a.images.last().unwrap());
            assert!(seen.0 >= 1 && seen.1 <= -2, "{what}: images {seen:?}");
            ok &= against_mirror("M2", &what, &a, &b);
            ok &= a.balances(&what);
        }
    }
    assert!(ok);
}

/// Turned pitches after each step: every boundary from both sides, and on past it.
const ON: [f64; 42] = [
    0.25, 0.5, 0.75, 1.0, 0.75, 1.0, 1.25, 1.0, 1.25, 1.5, 1.75, 2.0, 1.75, 2.0, 2.25, 2.0, 1.5, 1.0, 0.5, 0.0, -0.25,
    0.0, -0.5, -0.75, -1.0, -0.75, -1.0, -1.25, -1.0, -1.25, -1.5, -1.75, -2.0, -1.75, -2.0, -2.25, -2.0, -1.5, -1.0,
    -0.5, 0.0, 0.25,
];

/// Steps from one entry of `ON` to the next.
const PART: usize = 13;
const LONG: usize = ON.len() * PART;

fn on_a_boundary(t: f64) -> f64 {
    let n = (t / DT).round() as usize;
    let at = |i: usize| if i == 0 { 0.0 } else { ON[i - 1] * P };
    let (i, part) = (n / PART, n % PART);
    if part == 0 {
        at(i)
    } else {
        at(i) + (at(i + 1) - at(i)) * part as f64 / PART as f64
    }
}

#[test]
fn m4_an_angle_on_a_pitch_boundary() {
    let mut ok = true;
    for scheme in [EULER, BDF2] {
        let drive = Drive::Angle(on_a_boundary);
        let (a, b) = (
            run(false, true, scheme, &drive, LONG),
            run(true, false, scheme, &drive, LONG),
        );
        let images: Vec<i64> = ON.iter().map(|x| -x.trunc() as i64).collect();
        let on: Vec<i64> = a.images.iter().skip(PART - 1).step_by(PART).copied().collect();
        assert_eq!(on, images, "{scheme:?}: the images of D1");
        let what = format!("{scheme:?}, on the boundaries");
        ok &= against_mirror("M4", &what, &a, &b);
        ok &= a.balances(&what);
        let a = run_on(Nodes::Uniform, false, true, scheme, &drive, LONG);
        let at = a.laboratory();
        let top = at.iter().map(|u| vec3::norm(*u)).fold(0.0, f64::max);
        for (side, beside) in [
            ("above", Drive::Angle(|t| on_a_boundary(t) + 1e-13)),
            ("below", Drive::Angle(|t| on_a_boundary(t) - 1e-13)),
        ] {
            let c = run_on(Nodes::Uniform, false, true, scheme, &beside, LONG);
            let mut d = 0.0;
            for (u, v) in at.iter().zip(&c.laboratory()) {
                worst(&mut d, vec3::norm(vec3::sub(*u, *v)) / top);
            }
            let other = c.images.iter().zip(&a.images).filter(|(x, y)| x != y).count();
            ok &= met(
                "M4",
                d <= 1e-8,
                format!("{scheme:?}, 1e-13 {side}: velocity {d:.2e} (1e-8), {other} steps in another image"),
            );
        }
    }
    assert!(ok);
}

#[test]
fn c2_uniform_axial_flow_stays_uniform_backwards() {
    let mut ok = true;
    for scheme in [EULER, BDF2] {
        let a = annulus_3d_sector(12, 4, 2, 1.0, 1.5, 0.4, P, Grading::Uniform).unwrap();
        let b = annulus_3d_sector(10, 4, 3, 1.5, 2.0, 0.4, P, Grading::Uniform).unwrap();
        let iface = PeriodicSlidingInterface::sector(a, "outer", b, "inner", vec3::ZERO, Z, P, 1e-8).unwrap();
        let cur = iface.mesh_turned(0.0).unwrap();
        let pair = SlidingPair::Sector {
            iface,
            cur,
            coupled: true,
        };
        let mut join = SlidingJoin::new(pair, Vec::new(), true, 1.0, 0.01);
        join.set_bdf2(scheme == BDF2).unwrap();
        let g = geom_of(join.mesh());
        let mut u = VectorField::uniform("U", &g, Z);
        for p in g.mesh.patches().iter().filter(|p| p.kind != PatchKind::Cyclic) {
            u.set_bc(&g, &p.name, Box::new(FixedValue::vector(Z))).unwrap();
        }
        let p = ScalarField::uniform("p", &g, 0.0);
        let mut s = PimpleSolver::new(g, u, p, settings(scheme));
        let mut source = Prescribed::constant_speed(vec3::ZERO, Z, -2.0);
        let (mut eu, mut ep) = (0.0, 0.0);
        for _ in 0..168 {
            step_explicit(&mut source, &mut join, &mut s, DT).unwrap();
            let mean = s.p.values.iter().sum::<f64>() / s.p.values.len() as f64;
            s.p.values.iter().for_each(|p| worst(&mut ep, (p - mean).abs()));
            s.u.values
                .iter()
                .for_each(|v| worst(&mut eu, vec3::norm(vec3::sub(*v, Z))));
        }
        assert_eq!(join.image(), Some(-3), "{scheme:?}: three pitches back");
        ok &= met(
            "C2",
            eu <= 1e-10 && ep <= 1e-10,
            format!("{scheme:?}: velocity {eu:.2e}, pressure {ep:.2e} (1e-10)"),
        );
    }
    assert!(ok);
}

#[test]
fn r1_an_angle_of_rounding_is_an_angle_of_zero() {
    let mut ok = true;
    for scheme in [EULER, BDF2] {
        let rest = run(false, false, scheme, &Drive::Angle(|_| 0.0), 5);
        for back in [false, true] {
            let r = run(
                false,
                back,
                scheme,
                &Drive::Angle(|t| if t > 0.0 { 5e-162 } else { 0.0 }),
                5,
            );
            let mut d = 0.0;
            for (u, v) in r.s.u.values.iter().zip(&rest.s.u.values) {
                worst(&mut d, vec3::norm(vec3::sub(*u, *v)));
            }
            let still = r.images.iter().all(|k| *k == 0);
            ok &= met(
                "R1",
                d <= 1e-12 && still,
                format!("{scheme:?}, negative {back}: velocity {d:.2e} (1e-12), image 0: {still}"),
            );
        }
    }
    assert!(ok);
}

#[test]
fn b1_the_meshes_of_forward_angles_keep_every_bit() {
    let iface = pair(false, Nodes::Uneven);
    let mut differing = 0;
    for n in 0..=70 {
        let turned = n as f64 * 0.05 * P;
        let (a, b) = (
            iface.mesh_turned(turned).unwrap(),
            iface.mesh_turned_either_way(turned).unwrap(),
        );
        let bits = |m: &Mesh| -> Vec<u64> {
            let g = m.face_area_vectors().iter().chain(m.face_centres()).chain(m.points());
            g.flatten().chain(m.cell_volumes()).map(|x| x.to_bits()).collect()
        };
        let same = bits(&a.mesh) == bits(&b.mesh)
            && a.mesh.owner() == b.mesh.owner()
            && a.mesh.neighbour() == b.mesh.neighbour()
            && (a.image, a.offset.to_bits()) == (b.image, b.offset.to_bits())
            && (a.report.shift, &a.report.wrap_pairs) == (b.report.shift, &b.report.wrap_pairs);
        differing += usize::from(!same);
    }
    assert!(met(
        "B1",
        differing == 0,
        format!("{differing} of 71 meshes differ (0)")
    ));
}
