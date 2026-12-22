//! F-1246 (ADR 1305): the wall load of a moving wall with the tangential part of the transposed velocity gradient taken from
//! the wall's own velocity (`cosim::WallStress::WallVelocity`, `sixdof::patch_face_forces_wall_velocity`). The rotating
//! cylinder of ADR 1265 at Stokes number 10 against the discrete closed form (F, and the ignored records R1, R2 of one to
//! two minutes), the transverse one (FT, records T1, T2), the surface gradient on rigid motions (G), the load against its
//! formula (H), a flat wall (B), the state (K), the refusals (V) and the bits of the default (D, a record of one machine).
//!
//! The limits, set-ups and mutations were registered in ADR 1305 before this file was committed. The closed forms and the case
//! are those of `aerodamp_wall_mode_f1050.rs`.

use rcfd_api::case::Case;
use rcfd_api::cosim_case::fluid_from_case;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::cosim::{FlowWall, Fluid, Participant, WallStress};
use rcfd_fv::field::{ScalarField, VectorField};
use rcfd_fv::geometry::FvGeometry;
use rcfd_fv::sixdof::{patch_face_forces, patch_face_forces_wall_velocity, surface_gradient};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_post::solid_aerodamp::{drive_wall_mode, WallMode};
use serde_json::json;
use std::f64::consts::PI;
use std::sync::Arc;

const DEPTH: f64 = 0.1;
const TOL_PERIODIC: f64 = 1e-4;
const CYCLES: usize = 5;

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
    fn at_most(&mut self, id: &str, value: f64, limit: f64) {
        self.row(id, value <= limit, format!("{value:e} (limit <= {limit:e})"));
    }
    fn at_least(&mut self, id: &str, value: f64, limit: f64) {
        self.row(id, value >= limit, format!("{value:e} (limit >= {limit:e})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

// ---- complex numbers and the closed forms (ADR 1265 D2 to D4) -----------------------------------------------------------

type C = (f64, f64);

fn add(a: C, b: C) -> C {
    (a.0 + b.0, a.1 + b.1)
}
fn times(f: f64, a: C) -> C {
    (f * a.0, f * a.1)
}
fn mul(a: C, b: C) -> C {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}
fn div(a: C, b: C) -> C {
    let d = b.0 * b.0 + b.1 * b.1;
    ((a.0 * b.0 + a.1 * b.1) / d, (a.1 * b.0 - a.0 * b.1) / d)
}
fn sqrt(a: C) -> C {
    let (r, t) = (a.0.hypot(a.1).sqrt(), 0.5 * a.1.atan2(a.0));
    (r * t.cos(), r * t.sin())
}

/// The modified Bessel function `K_order(z)`, `Re z > 0`: `integral_0^inf exp(-z cosh t) cosh(order t) dt` by the trapezoid
/// rule (its error falls exponentially with the step).
fn bessel_k(order: f64, z: C) -> C {
    let h = 0.02;
    let term = |t: f64| {
        let e = (-z.0 * t.cosh()).exp() * (order * t).cosh();
        (e * (z.1 * t.cosh()).cos(), -e * (z.1 * t.cosh()).sin())
    };
    let mut sum = times(0.5, term(0.0));
    for i in 1..1000 {
        sum = add(sum, term(i as f64 * h));
    }
    times(h, sum)
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Motion {
    Transverse,
    Rotation,
}

/// Force (torque) per velocity (angular velocity) and length for `e^{s t}`; `a = rho = 1`, `nu = 1/stokes`.
fn resistance(motion: Motion, stokes: f64, s: C) -> C {
    let k = sqrt(times(stokes, s));
    let (k0, k1) = (bessel_k(0.0, k), bessel_k(1.0, k));
    match motion {
        Motion::Transverse => times(PI, mul(s, add((1.0, 0.0), times(4.0, div(k1, mul(k, k0)))))),
        Motion::Rotation => times(2.0 * PI / stokes, add((2.0, 0.0), div(mul(k, k0), k1))),
    }
}

/// The closed form at `w = 1`.
fn exact(motion: Motion, stokes: f64) -> C {
    resistance(motion, stokes, (0.0, 1.0))
}

/// The closed form under implicit Euler with `n` steps per period (ADR 1265 D4).
fn discrete(motion: Motion, stokes: f64, n: usize) -> C {
    let dt = 2.0 * PI / n as f64;
    let s = ((1.0 - dt.cos()) / dt, dt.sin() / dt);
    div(mul(resistance(motion, stokes, s), s), (0.0, 1.0))
}

// ---- the case (ADR 1265 D6) ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
struct Grid {
    around: usize,
    radial: usize,
    grading: f64,
}

const FAST: Grid = Grid {
    around: 32,
    radial: 28,
    grading: 72.0,
};

fn record_grid(stokes: f64) -> Grid {
    let (radial, grading) = if stokes == 100.0 { (60, 250.0) } else { (48, 90.0) };
    Grid {
        around: 64,
        radial,
        grading,
    }
}

fn cylinder(grid: Grid, stokes: f64) -> FlowWall {
    let case = Case::from_json(&json!({
        "mesh": {"generator": "cylinder_ogrid", "nx": grid.around, "ny": grid.radial, "r_in": 1.0, "r_out": 40.0,
                 "grading": grid.grading, "depth": DEPTH},
        "physics": {"nu": 1.0 / stokes, "rho": 1.0},
        "boundaries": {
            "cylinder": {"velocity": "fixed", "velocity_value": [0.0, 0.0, 0.0]},
            "farfield": {"velocity": "zero_gradient", "pressure": "fixed", "pressure_value": 0.0}
        },
        "solver": {
            "algorithm": "pimple", "n_outer": 8, "n_correctors": 2, "alpha_u": 1.0, "alpha_p": 1.0,
            "consistent_correctors": {"enabled": true}, "convection": "central", "time_scheme": "euler",
            "momentum_rel_tol": 1e-10, "pressure_rel_tol": 1e-10, "pressure_abs_tol": 1e-16,
            "momentum_max_iter": 5000, "pressure_max_iter": 5000
        },
        "cosim": {"patch": "cylinder", "fixed_patches": ["farfield"]}
    }))
    .unwrap_or_else(|e| panic!("the case does not parse: {e:?}"));
    fluid_from_case(&case).unwrap_or_else(|e| panic!("the case does not build: {e:?}"))
}

/// [`cylinder`] with the wall stress `stress`.
fn wall(grid: Grid, stokes: f64, stress: WallStress) -> FlowWall {
    let mut fluid = cylinder(grid, stokes);
    fluid.wall_stress = stress;
    fluid
}

fn shape_of(fluid: &FlowWall, f: impl Fn(Vec3) -> Vec3) -> Vec<Vec3> {
    fluid.point_coordinates().into_iter().map(f).collect()
}

fn motion_shape(fluid: &FlowWall, motion: Motion) -> Vec<Vec3> {
    match motion {
        Motion::Transverse => shape_of(fluid, |_| [1.0, 0.0, 0.0]),
        Motion::Rotation => shape_of(fluid, |p| [-p[1], p[0], 0.0]),
    }
}

fn mode(fluid: &FlowWall, motion: Motion, steps_per_cycle: usize, cycles: usize) -> WallMode {
    WallMode {
        shape: motion_shape(fluid, motion),
        shape_imag: None,
        amplitude: 1e-3,
        omega: 1.0,
        steps_per_cycle,
        cycles,
    }
}

/// The impedance per length of one run at `steps` per period.
fn run(c: &mut Checks, id: &str, fluid: &mut FlowWall, motion: Motion, steps: usize) -> C {
    let start = std::time::Instant::now();
    let m = mode(fluid, motion, steps, CYCLES);
    let r = drive_wall_mode(fluid, &m, &[]).unwrap().response(0, f64::MAX).unwrap();
    println!("{id} N = {steps}: {:.1} s", start.elapsed().as_secs_f64());
    c.at_most(&format!("P {id} N = {steps}"), r.cycle_change, TOL_PERIODIC);
    times(1.0 / DEPTH, r.impedance())
}

/// The relative errors of the real (damping) and the imaginary part (added mass).
fn errors(id: &str, z: C, reference: C) -> (f64, f64) {
    let e = (z.0 / reference.0 - 1.0, z.1 / reference.1 - 1.0);
    println!("{id}: Z = {z:?}, reference {reference:?}, errors {:e}, {:e}", e.0, e.1);
    (e.0.abs(), e.1.abs())
}

fn parts(c: &mut Checks, id: &str, z: C, reference: C, limit: f64) {
    let e = errors(id, z, reference);
    c.at_most(&format!("{id} real (damping)"), e.0, limit);
    c.at_most(&format!("{id} imaginary (added mass)"), e.1, limit);
}

/// The three levels against the discrete closed form, the observed order and the extrapolated value against the closed form.
fn record(id: &str, motion: Motion, stokes: f64) {
    let mut c = Checks::default();
    let z = [50, 100, 200].map(|n| {
        let mut fluid = wall(record_grid(stokes), stokes, WallStress::WallVelocity);
        let z = run(&mut c, id, &mut fluid, motion, n);
        parts(&mut c, &format!("{id} N = {n}"), z, discrete(motion, stokes, n), 3e-2);
        z
    });
    let gap = |a: C, b: C| (a.0 - b.0).hypot(a.1 - b.1);
    let order = (gap(z[0], z[1]) / gap(z[1], z[2])).log2();
    c.at_least(&format!("O {id}"), order, 0.5);
    c.at_most(&format!("O {id}"), order, 1.5);
    let ext = add(times(2.0, z[2]), times(-1.0, z[1]));
    parts(&mut c, &format!("X {id}"), ext, exact(motion, stokes), 3e-2);
    c.finish();
}

#[test]
#[ignore = "heavy record (ADR 1305 R1)"]
fn r1_rotation_stokes_10_record() {
    record("R1", Motion::Rotation, 10.0);
}

#[test]
#[ignore = "heavy record (ADR 1305 R2)"]
fn r2_rotation_stokes_100_record() {
    record("R2", Motion::Rotation, 100.0);
}

#[test]
#[ignore = "heavy record (ADR 1305 T1)"]
fn t1_transverse_stokes_10_record() {
    record("T1", Motion::Transverse, 10.0);
}

#[test]
#[ignore = "heavy record (ADR 1305 T2)"]
fn t2_transverse_stokes_100_record() {
    record("T2", Motion::Transverse, 100.0);
}

fn bits(v: &[Vec3]) -> Vec<u64> {
    v.iter().flatten().map(|x| x.to_bits()).collect()
}

/// The fast mesh with the option and without it: the same flow, and the default misses the limit of the rotation.
#[test]
fn f_fast_rotation_against_the_discrete_closed_form() {
    let mut c = Checks::default();
    let reference = discrete(Motion::Rotation, 10.0, 50);
    let mut with = wall(FAST, 10.0, WallStress::WallVelocity);
    let z = run(&mut c, "F", &mut with, Motion::Rotation, 50);
    parts(&mut c, "F", z, reference, 5e-2);
    let mut without = cylinder(FAST, 10.0);
    assert_eq!(without.wall_stress, WallStress::OwnerCell);
    let z = run(&mut c, "NC1", &mut without, Motion::Rotation, 50);
    let e = errors("NC1 the default", z, reference);
    c.at_least("NC1 the default, imaginary part", e.1, 5e-2);
    assert_eq!(bits(&with.flow.u.values), bits(&without.flow.u.values));
    assert!(with
        .flow
        .p
        .values
        .iter()
        .zip(&without.flow.p.values)
        .all(|(a, b)| a.to_bits() == b.to_bits()));
    c.finish();
}

#[test]
fn ft_fast_transverse_against_the_discrete_closed_form() {
    let mut c = Checks::default();
    let mut fluid = wall(FAST, 10.0, WallStress::WallVelocity);
    let z = run(&mut c, "FT", &mut fluid, Motion::Transverse, 50);
    parts(&mut c, "FT", z, discrete(Motion::Transverse, 10.0, 50), 5e-2);
    c.finish();
}

// ---- the evaluation alone ------------------------------------------------------------------------------------------------

/// A pseudo-random number in -1 to 1 from an index.
fn noise(k: usize) -> f64 {
    let x = (k as f64 * 12.9898 + 4.1414).sin() * 43_758.545;
    2.0 * (x - x.floor()) - 1.0
}

/// The fluid at rest with noise in the cells, and the velocity `v0 + w x r` given to its wall faces.
fn stirred(fluid: &FlowWall, v0: Vec3, w: Vec3) -> (VectorField, ScalarField, Vec<Vec3>) {
    let geom = &fluid.flow.geom;
    let speed = |x: Vec3| vec3::add(v0, vec3::cross(w, x));
    let (mut u, mut p) = (fluid.flow.u.clone(), fluid.flow.p.clone());
    for (k, v) in u.values.iter_mut().enumerate() {
        *v = [noise(4 * k), noise(4 * k + 1), noise(4 * k + 2)];
    }
    for (k, v) in p.values.iter_mut().enumerate() {
        *v = noise(4 * k + 3);
    }
    let centres = geom.mesh.face_centres();
    let faces = geom.mesh.patch("cylinder").unwrap().faces();
    let on_wall = faces.map(|f| speed(centres[f])).collect();
    let profile = Profile::PerFace(on_wall);
    u.set_bc(geom, "cylinder", Box::new(FixedValue(profile))).unwrap();
    (u, p, geom.mesh.points().iter().map(|x| speed(*x)).collect())
}

/// G: on every wall face `G t = w x t` for the tangents of the face and `G n = 0`, and exactly zero for a translation.
#[test]
fn g_the_surface_gradient_of_a_rigid_motion() {
    let mut c = Checks::default();
    let fluid = cylinder(FAST, 10.0);
    let mesh = &fluid.flow.geom.mesh;
    let w = [0.3, -0.7, 1.1];
    let (v0, zero) = ([0.4, 0.9, -0.2], [0.0; 3]);
    let velocity: Vec<Vec3> = mesh
        .points()
        .iter()
        .map(|x| vec3::add(v0, vec3::cross(w, *x)))
        .collect();
    let shift = vec![v0; mesh.n_points()];
    let (mut worst, mut normal) = (0.0_f64, 0.0_f64);
    for f in mesh.patch("cylinder").unwrap().faces() {
        let g = surface_gradient(mesh, f, &velocity);
        let times_vector = |t: Vec3| g.map(|row| vec3::dot(row, t));
        let n = vec3::unit(mesh.face_area_vectors()[f]);
        for t in [vec3::unit(vec3::cross([0.0, 0.0, 1.0], n)), [0.0, 0.0, 1.0]] {
            worst = worst.max(vec3::norm(vec3::sub(times_vector(t), vec3::cross(w, t))));
        }
        normal = normal.max(vec3::norm(times_vector(n)));
        assert_eq!(surface_gradient(mesh, f, &shift), [zero; 3], "a translation");
    }
    c.at_most("G tangents", worst / vec3::norm(w), 1e-12);
    c.at_most("G normal", normal / vec3::norm(w), 1e-12);
    c.finish();
}

/// H: the load of every wall face of a turning, a translating and a resting cylinder in a stirred fluid against the formula
/// `rho p_f S - rho nu |S| (s + n (n . s) + w x n - ...)` of ADR 1305 D2, `s` the one-sided normal derivative.
#[test]
fn h_the_load_against_its_formula() {
    let mut c = Checks::default();
    let fluid = cylinder(FAST, 10.0);
    let geom = &fluid.flow.geom;
    let (rho, nu) = (1.3, 0.1);
    let patch = ["cylinder".to_string()];
    let (z, at_rest) = ([0.0, 0.0, 2.0], [0.0; 3]);
    for (id, v0, w) in [
        ("turning", at_rest, z),
        ("translating", [0.8, 0.5, 0.0], at_rest),
        ("at rest", at_rest, at_rest),
    ] {
        let (u, p, points) = stirred(&fluid, v0, w);
        let pressure = patch_face_forces(geom, &u, &p, rho, 0.0, &patch, None).unwrap();
        let load = patch_face_forces_wall_velocity(geom, &u, &p, rho, nu, &patch, None, &points).unwrap();
        let default = patch_face_forces(geom, &u, &p, rho, nu, &patch, None).unwrap();
        let (mut worst, mut apart, mut scale) = (0.0_f64, 0.0_f64, 0.0_f64);
        for (k, f) in geom.mesh.patch("cylinder").unwrap().faces().enumerate() {
            let s = geom.mesh.face_area_vectors()[f];
            let (area, n) = (vec3::norm(s), vec3::unit(s));
            let on_wall = vec3::add(v0, vec3::cross(w, geom.mesh.face_centres()[f]));
            let inside = u.values[geom.mesh.owner()[f]];
            let slope = vec3::scale(vec3::sub(on_wall, inside), 1.0 / geom.dn[f - geom.n_internal]);
            // t . grad(w x x) . n = n . (w x t) = t . (n x w)
            let stress = [slope, vec3::scale(n, vec3::dot(n, slope)), vec3::cross(n, w)]
                .into_iter()
                .fold([0.0; 3], vec3::add);
            let expected = vec3::sub(pressure[k], vec3::scale(stress, rho * nu * area));
            worst = worst.max(vec3::norm(vec3::sub(load[k], expected)));
            apart = apart.max(vec3::norm(vec3::sub(load[k], default[k])));
            scale = scale.max(vec3::norm(expected));
        }
        c.at_most(&format!("H {id}"), worst / scale, 1e-12);
        c.at_least(&format!("H {id}: the default differs"), apart / scale, 1e-6);
    }
    c.finish();
}

/// B: a flat wall that slides along itself over a linear shear flow has the load of the default.
#[test]
fn b_a_flat_sliding_wall_has_the_load_of_the_default() {
    let mut c = Checks::default();
    let mesh = box_mesh([6, 5, 4], [1.0, 0.7, 0.4], [Grading::Uniform; 3]).unwrap();
    let geom = FvGeometry::new(Arc::new(mesh)).unwrap();
    let speed = |x: Vec3| [1.0 - 2.0 * x[1], 0.0, 0.5 + 0.5 * x[1]];
    let mut u = VectorField::from_fn("U", &geom, speed);
    let names: Vec<String> = geom.mesh.patches().iter().map(|p| p.name.clone()).collect();
    for name in &names {
        let faces = geom.mesh.patch(name).unwrap().faces();
        let v = faces.map(|f| speed(geom.mesh.face_centres()[f])).collect();
        u.set_bc(&geom, name, Box::new(FixedValue(Profile::PerFace(v))))
            .unwrap();
    }
    let p = ScalarField::from_fn("p", &geom, |x| x[0] - 3.0 * x[1]);
    let wall = ["ymax".to_string()];
    let points = vec![speed([0.0, 0.7, 0.0]); geom.mesh.n_points()];
    let with = patch_face_forces_wall_velocity(&geom, &u, &p, 1.3, 0.1, &wall, None, &points).unwrap();
    let default = patch_face_forces(&geom, &u, &p, 1.3, 0.1, &wall, None).unwrap();
    let largest = |v: &mut dyn Iterator<Item = Vec3>| v.map(vec3::norm).fold(0.0, f64::max);
    let scale = largest(&mut default.iter().copied());
    let gap = largest(&mut with.iter().zip(&default).map(|(a, b)| vec3::sub(*a, *b)));
    c.at_most("B", gap / scale, 1e-12);
    c.finish();
}

/// K: the load after a checkpoint, a step and a restore is that of the checkpoint, and before the first step the default's.
#[test]
fn k_the_wall_velocity_is_part_of_the_state() {
    let mut fluid = wall(FAST, 10.0, WallStress::WallVelocity);
    assert_eq!(
        bits(&fluid.forces().unwrap()),
        bits(&cylinder(FAST, 10.0).forces().unwrap())
    );
    let shape = motion_shape(&fluid, Motion::Rotation);
    let at = |q: f64| shape.iter().map(|s| vec3::scale(*s, q)).collect::<Vec<Vec3>>();
    let first = fluid.advance(0.1, &at(1e-3)).unwrap();
    assert_eq!(bits(&first), bits(&fluid.forces().unwrap()));
    fluid.checkpoint().unwrap();
    let second = fluid.advance(0.1, &at(-2e-3)).unwrap();
    assert_ne!(bits(&first), bits(&second));
    fluid.restore().unwrap();
    assert_eq!(bits(&first), bits(&fluid.forces().unwrap()));
    assert_eq!(bits(&second), bits(&fluid.advance(0.1, &at(-2e-3)).unwrap()));
    fluid.wall_stress = WallStress::OwnerCell;
    assert_ne!(bits(&second), bits(&fluid.forces().unwrap()), "the default differs");
}

#[test]
fn v_wrong_inputs_are_refused_by_name() {
    let fluid = cylinder(FAST, 10.0);
    let (geom, u, p) = (&fluid.flow.geom, &fluid.flow.u, &fluid.flow.p);
    let n = geom.mesh.n_points();
    let refused = |patch: &str, dpdn: Option<&[f64]>, points: usize| {
        let v = vec![[0.0; 3]; points];
        patch_face_forces_wall_velocity(geom, u, p, 1.0, 0.1, &[patch.to_string()], dpdn, &v).unwrap_err()
    };
    assert!(refused("cylinder", None, n - 1).contains(&format!("{} point velocities for {n} points", n - 1)));
    assert!(refused("cylinder", Some(&[0.0]), n).contains("one wall gradient per boundary face"));
    assert!(refused("hub", None, n).contains("no patch 'hub'"));
}

/// D: the face loads of the default after 16 steps of the rotation, recorded on the code before F-1246.
#[test]
#[ignore = "record of one machine: sin and cos of the C library enter (ADR 1305 D)"]
fn d_the_default_keeps_its_bits_record() {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for motion in [Motion::Rotation, Motion::Transverse] {
        let mut fluid = cylinder(FAST, 10.0);
        let m = mode(&fluid, motion, 8, 2);
        let h = drive_wall_mode(&mut fluid, &m, &[]).unwrap();
        for b in bits(&h.last_face_forces)
            .into_iter()
            .chain(h.generalised[0].iter().map(|x| x.to_bits()))
        {
            hash = (hash ^ b).wrapping_mul(0x100_0000_01b3);
        }
    }
    println!("D: {hash:#018x}");
    assert_eq!(hash, 0x5431_6293_cbe4_bc12);
}
