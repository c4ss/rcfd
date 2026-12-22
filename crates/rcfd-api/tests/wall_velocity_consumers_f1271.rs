//! F-1271 (ADR 1313): `Simulation::set_wall_stress(WallStress::WallVelocity)`, the velocity gradient along a wall from the wall's
//! own velocity in the force and torque reports, the written wall shear, the load of solved motions and bodies; the wall of
//! `[cosim]` has the same choice as a field. The steady flow between a turning and a resting cylinder against its closed form,
//! over a fixed mesh (S) and on a turning one (M); the gradient on rigid motions (G); every report component against the
//! default plus the formula (H); the load each kind of motion was advanced under against the report (L1 to L5); a fan case
//! (F, an ignored record); the default's bits (D, a record of one machine) and the refusals (V).
//!
//! The limits, set-ups and mutations were registered in ADR 1313 before this file was committed; amendment 1 replaced the case
//! key by the setter, with the same limits; the key itself is checked in `wall_loads_key_f1271.rs` (amendment 2).

use rcfd_api::case::Case;
use rcfd_api::cosim_case::fluid_from_case;
use rcfd_api::postproc::{wall_arrays, write_wall_files};
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::tangential_projection;
use rcfd_fv::cosim::Fluid;
use rcfd_fv::sixdof::{patch_force_moment_with, wall_tilt, WallLoad, WallStress};
use rcfd_fv::FvGeometry;
use rcfd_mesh::Mesh;
use rcfd_post::derived::{wall_shear, wall_shear_wall_velocity};
use rcfd_post::integrals::{second_order_wall_terms, wall_force_and_moment, wall_force_and_moment_wall_velocity};
use std::f64::consts::PI;
use std::sync::Arc;

const DEPTH: f64 = 0.1;
/// The torque on the inner cylinder of `r = 1` that turns at 1 rad/s in the one of `r = 2`: `-4 pi mu L R1^2 R2^2/(R2^2 - R1^2)`,
/// `mu = 1`.
const COUETTE: f64 = -4.0 * PI * DEPTH * 4.0 / 3.0;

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

fn sim(text: &str) -> Simulation {
    let c = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    assert!(c.semantic_errors().is_empty(), "{:?}", c.semantic_errors());
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}"))
}

/// [`sim`] with the wall's own velocity (`on`) or without the call.
fn sim_on(text: &str, on: bool) -> Simulation {
    let mut s = sim(text);
    assert_eq!(s.wall_stress(), WallStress::OwnerCell);
    if on {
        s.set_wall_stress(WallStress::WallVelocity).unwrap();
        assert_eq!(s.wall_stress(), WallStress::WallVelocity);
    }
    s
}

fn step(s: &mut Simulation) {
    s.step();
    assert!(s.failure().is_none(), "{:?}", s.failure());
}

fn report(s: &Simulation, name: &str) -> f64 {
    let all = s.report_values();
    let (_, value) = all.into_iter().find(|(n, _)| n == name).unwrap();
    value.unwrap_or_else(|e| panic!("{e}")).value
}

/// The torque about z of the wall shear `tau` on `patch`.
fn torque_of(mesh: &Mesh, patch: &str, tau: &[Vec3]) -> f64 {
    let faces = mesh.patch(patch).unwrap().faces();
    faces
        .zip(tau)
        .map(|(f, t)| vec3::cross(mesh.face_centres()[f], *t)[2] * vec3::norm(mesh.face_area_vectors()[f]))
        .sum()
}

/// The array `wall_shear` of the file `wall_<patch>.vtp` that the case writes.
fn written_shear(s: &Simulation, patch: &str, tag: &str) -> Vec<Vec3> {
    let dir = std::env::temp_dir().join(format!("rcfd_f1271_{tag}_{}", std::process::id()));
    write_wall_files(s, &dir).unwrap();
    let text = std::fs::read_to_string(dir.join(format!("wall_{patch}.vtp"))).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let from = text.find("Name=\"wall_shear\"").unwrap();
    let body = &text[from + text[from..].find('>').unwrap() + 1..];
    let numbers: Vec<f64> = body[..body.find('<').unwrap()]
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    numbers.chunks(3).map(|c| [c[0], c[1], c[2]]).collect()
}

const REPORTS: &str = r#"
[reports.torque]
type = "moment"
patch = "cylinder"
direction = [0.0, 0.0, 1.0]
[postprocessing]
derived = ["wall_shear", "wall_y_plus"]
wall_patches = ["cylinder"]
"#;

/// The ring `1 <= r <= 2`, `128 x 32` cells, its inner wall turning at 1 rad/s by its boundary condition.
fn ring() -> String {
    format!(
        r#"
[mesh]
generator = "cylinder_ogrid"
nx = 128
ny = 32
r_in = 1.0
r_out = 2.0
depth = {DEPTH:?}
[physics]
nu = 1.0
rho = 1.0
[boundaries.cylinder]
velocity = "moving_wall"
wall_rotation_rate = 1.0
wall_velocity_projection = "tangential"
[boundaries.farfield]
velocity = "fixed"
[solver]
algorithm = "simplec"
convection = "central"
max_iterations = 3000
tolerance_u = 1e-10
tolerance_p = 1e-10
{REPORTS}"#
    )
}

/// The same ring turning as a whole, the inner wall with it, the outer one at rest on it; the time to the steady flow is
/// about `(R2 - R1)^2/nu`.
fn turning_ring() -> String {
    format!(
        r#"
[mesh]
generator = "cylinder_ogrid"
nx = 128
ny = 32
r_in = 1.0
r_out = 2.0
depth = {DEPTH:?}
[physics]
nu = 1.0
rho = 1.0
[boundaries.cylinder]
velocity = "fixed"
[boundaries.farfield]
velocity = "fixed"
[solver]
algorithm = "pimple"
n_outer = 3
n_correctors = 2
convection = "central"
dt = 0.02
end_time = 100.0
momentum_rel_tol = 1e-10
pressure_rel_tol = 1e-10
[dynamic_mesh]
enabled = true
deformation = "rigid"
moving_patches = ["cylinder"]
rest_patches = ["farfield"]
rotation_angle_expression = "1 [1/s] * t"
{REPORTS}"#
    )
}

/// The report and the integral of the written wall shear against the closed form, and what the default gives on the same flow.
fn couette(id: &str, s: &Simulation, base: &Simulation) {
    let mut c = Checks::default();
    let mesh = &s.geom.mesh;
    let shear =
        |s: &Simulation, tag: &str| torque_of(mesh, "cylinder", &written_shear(s, "cylinder", &format!("{id}{tag}")));
    let off = |x: f64| (x / COUETTE - 1.0).abs();
    let (r, w) = (report(s, "torque"), shear(s, "on"));
    println!("{id}: torque {r}, written {w}, exact {COUETTE}");
    c.at_most(&format!("{id} report"), off(r), 1e-2);
    c.at_most(&format!("{id} written wall shear"), off(w), 1e-2);
    let (r0, w0) = (report(base, "torque"), shear(base, "off"));
    println!(
        "{id} default: torque {r0} ({:e}), written {w0} ({:e})",
        r0 / COUETTE - 1.0,
        w0 / COUETTE - 1.0
    );
    c.at_least(&format!("NC1 {id} the default's written wall shear"), off(w0), 0.3);
    let yp = |s: &Simulation| wall_arrays(s, "cylinder").unwrap().1[0];
    println!("{id}: y+ {} with the option, {} without", yp(s), yp(base));
    let bits = |s: &Simulation| {
        s.velocity()
            .values
            .iter()
            .flatten()
            .map(|x| x.to_bits())
            .collect::<Vec<_>>()
    };
    c.row(&format!("Q {id}"), bits(s) == bits(base), "the same flow".into());
    c.finish();
}

#[test]
fn s_a_wall_that_turns_over_a_fixed_mesh() {
    let run = |on: bool| {
        let mut s = sim_on(&ring(), on);
        s.run(10_000);
        assert!(s.failure().is_none(), "{:?}", s.failure());
        s
    };
    couette("S", &run(true), &run(false));
}

#[test]
fn m_a_wall_that_turns_with_the_mesh() {
    let run = |on: bool| {
        let mut s = sim_on(&turning_ring(), on);
        (0..100).for_each(|_| step(&mut s));
        s
    };
    couette("M", &run(true), &run(false));
}

// ---- the gradient along the wall alone -----------------------------------------------------------------------------------

const FAN: &str = include_str!("../../../cases/axial_fan_sector/axial_fan_sector.toml");

fn geometry(text: &str) -> FvGeometry {
    let c = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"));
    FvGeometry::new(Arc::new(build_mesh(&c).unwrap_or_else(|e| panic!("{e:?}")))).unwrap()
}

/// `v0 + w x r` at the boundary faces.
fn rigid(g: &FvGeometry, v0: Vec3, w: Vec3) -> Vec<Vec3> {
    let centres = &g.mesh.face_centres()[g.n_internal..];
    centres.iter().map(|x| vec3::add(v0, vec3::cross(w, *x))).collect()
}

/// G: `n x w` on every wall face of the fan passage (a blade with blunt edges, hub, casing) for an oblique rigid motion; zero for a
/// translation and at rest, and on a plane wall that slides.
#[test]
fn g_the_tilt_of_a_rigid_motion() {
    let mut c = Checks::default();
    let g = geometry(FAN);
    let (v0, w) = ([0.4, -0.9, 0.2], [0.3, -0.7, 1.1]);
    let (turning, shift) = (rigid(&g, v0, w), rigid(&g, v0, [0.0; 3]));
    let n_of = |f: usize| vec3::unit(g.mesh.face_area_vectors()[f]);
    for name in ["blade", "hub", "shroud"] {
        let q = wall_tilt(&g, name, &turning).unwrap();
        let faces = g.mesh.patch(name).unwrap().faces();
        let worst = faces
            .zip(&q)
            .map(|(f, q)| vec3::norm(vec3::sub(*q, vec3::cross(n_of(f), w))))
            .fold(0.0, f64::max);
        c.at_most(&format!("G {name}"), worst / vec3::norm(w), 1e-10);
        assert!(wall_tilt(&g, name, &shift).unwrap().iter().flatten().all(|x| *x == 0.0));
    }
    // the casing in the rotating frame with the tangential velocity that `moving_wall` gives its facets
    let spin = [0.0, 0.0, -20.0];
    let areas = &g.mesh.face_area_vectors()[g.n_internal..];
    let facets = tangential_projection(&rigid(&g, [0.0; 3], spin), areas).0;
    let q = wall_tilt(&g, "shroud", &facets).unwrap();
    let faces = g.mesh.patch("shroud").unwrap().faces();
    let area = |f: usize| vec3::norm(g.mesh.face_area_vectors()[f]);
    let (mut worst, mut mean, mut sum, mut got, mut want) = (0.0_f64, 0.0, 0.0, 0.0, 0.0);
    for (f, q) in faces.zip(&q) {
        let (exact, arm) = (vec3::cross(n_of(f), spin), g.mesh.face_centres()[f]);
        let off = vec3::norm(vec3::sub(*q, exact)) / 20.0;
        worst = worst.max(off);
        mean += area(f) * off;
        sum += area(f);
        got += area(f) * vec3::cross(arm, *q)[2];
        want += area(f) * vec3::cross(arm, exact)[2];
    }
    println!(
        "G casing with tangential facet velocities: worst face {worst:e}, mean {:e}",
        mean / sum
    );
    c.at_most(
        "G casing with tangential facet velocities, its torque",
        (got / want - 1.0).abs(),
        1e-2,
    );
    // a plane wall that slides in itself, at a speed that varies along it
    let g = geometry("[mesh]\ngenerator = \"box_3d\"\nnx = 5\nny = 4\nnz = 3\nlx = 1.0\nly = 0.7\nlz = 0.4\n");
    let centres = &g.mesh.face_centres()[g.n_internal..];
    let slide: Vec<Vec3> = centres.iter().map(|x| [0.0, x[2] * x[2], 1.0 - x[1]]).collect();
    assert!(wall_tilt(&g, "xmin", &slide)
        .unwrap()
        .iter()
        .flatten()
        .all(|x| *x == 0.0));
    assert!(wall_tilt(&g, "hub", &slide).unwrap_err().contains("no patch 'hub'"));
    assert!(wall_tilt(&g, "xmin", &slide[1..])
        .unwrap_err()
        .contains("velocities for"));
    c.finish();
}

/// H: with the option every viscous report is the sum over the faces of `-rho nu |S| (s + n (n . s) + n x w)`, `s` the normal
/// derivative the report uses, written out here; the written wall shear is `-rho nu (s_t + n x w)`.
#[test]
fn h_the_reports_against_the_formula() {
    let mut c = Checks::default();
    let kinds = [
        ("force", "viscous"),
        ("moment", "total"),
        ("force", "total_second_order"),
    ];
    let mut tables = String::new();
    for (i, (kind, component)) in kinds.iter().enumerate() {
        tables += &format!(
            "[reports.r{i}]\ntype = \"{kind}\"\npatch = \"cylinder\"\ncomponent = \"{component}\"\ndirection = [0.6, 0.0, 0.8]\norigin = [0.3, 0.2, 0.0]\n"
        );
    }
    // a start that is not symmetric, a few iterations only
    let start = "[initial]\nvelocity_expression_x = \"1 [1/s] * y\"\nvelocity_expression_y = \"0.3 [1/s] * x\"\n";
    let text = format!("{}{start}{tables}", ring().replace("nu = 1.0", "nu = 0.02"));
    let mut s = sim_on(&text, true);
    s.run(5);
    let (g, u) = (&s.geom, s.velocity());
    let (w, d, x0) = ([0.0, 0.0, 1.0], [0.6, 0.0, 0.8], [0.3, 0.2, 0.0]);
    let ub = u.boundary_values(g);
    let second = second_order_wall_terms(g, "cylinder", u, &s.pressure().values).unwrap();
    let pf = s.report_pressure_face_values();
    let mut want = [0.0; 3];
    let (tau, _) = wall_arrays(&s, "cylinder").unwrap();
    let mut worst = 0.0_f64;
    for (k, f) in g.mesh.patch("cylinder").unwrap().faces().enumerate() {
        let (i, area) = (f - g.n_internal, vec3::norm(g.mesh.face_area_vectors()[f]));
        let n = vec3::unit(g.mesh.face_area_vectors()[f]);
        let slope = vec3::scale(vec3::sub(ub[i], u.values[g.mesh.owner()[f]]), 1.0 / g.dn[i]);
        let load = |s: Vec3| {
            let t = vec3::add(vec3::add(s, vec3::scale(n, vec3::dot(n, s))), vec3::cross(n, w));
            vec3::scale(t, -0.02 * area)
        };
        let (first, pressure) = (load(slope), vec3::scale(n, area * pf[i]));
        want[0] += vec3::dot(first, d);
        let arm = vec3::sub(g.mesh.face_centres()[f], x0);
        want[1] += vec3::dot(vec3::cross(arm, vec3::add(first, pressure)), d);
        let t = &second[k];
        want[2] += vec3::dot(vec3::add(load(t.dn), vec3::scale(n, area * t.p_wall)), d);
        let along = vec3::sub(slope, vec3::scale(n, vec3::dot(n, slope)));
        let shear = vec3::scale(vec3::add(along, vec3::cross(n, w)), -0.02);
        worst = worst.max(vec3::norm(vec3::sub(shear, tau[k])) / vec3::norm(shear));
    }
    for (i, want) in want.iter().enumerate() {
        let got = report(&s, &format!("r{i}"));
        c.at_most(
            &format!("H {} {}", kinds[i].0, kinds[i].1),
            (got / want - 1.0).abs(),
            1e-10,
        );
    }
    c.at_most("H written wall shear", worst, 1e-10);
    c.finish();
}

// ---- the load of the motions -------------------------------------------------------------------------------------------

/// The torque a step was advanced under, from the speeds `speed` of a rotor of inertia `inertia`, against the report `torque` at
/// the end of the step before (loose) or of the step itself (`strong`), with the option and without it.
fn loads(id: &str, text: &str, inertia: f64, dt: f64, strong: Option<f64>, speed: &dyn Fn(&Simulation) -> f64) {
    let mut c = Checks::default();
    let mut runs = Vec::new();
    for on in [true, false] {
        let mut s = sim_on(text, on);
        let (mut held, mut before) = (Vec::new(), speed(&s));
        let mut torque = Vec::new();
        for n in 0..6 {
            step(&mut s);
            let after = speed(&s);
            held.push(inertia * (after - before) / dt);
            before = after;
            torque.push(report(&s, "torque"));
            println!("{id} {n}: held {:e}, report {:e}", held[n], torque[n]);
        }
        let (h, t) = if strong.is_some() {
            (&held[1..], &torque[1..])
        } else {
            (&held[1..], &torque[..5])
        };
        let worst = h.iter().zip(t).map(|(h, t)| (h / t - 1.0).abs()).fold(0.0, f64::max);
        c.at_most(
            &format!("{id}{}", if on { "" } else { " default" }),
            worst,
            strong.unwrap_or(1e-8),
        );
        runs.push(held[5]);
    }
    c.at_least(
        &format!("{id}: the option acts on the load"),
        (runs[0] / runs[1] - 1.0).abs(),
        1e-3,
    );
    c.finish();
}

fn torque_report(patch: &str) -> String {
    format!("[reports.torque]\ntype = \"moment\"\npatch = \"{patch}\"\ndirection = [0.0, 0.0, 1.0]\n")
}

/// A body on the inner wall of the ring, free to turn about its axis from 1 rad/s.
fn body(mesh: &str, coupling: &str) -> String {
    format!(
        r#"
[mesh]
generator = "cylinder_ogrid"
nx = 48
ny = 12
r_in = 1.0
r_out = 2.0
depth = {DEPTH:?}
[physics]
nu = 1.0
rho = 1.0
[boundaries.cylinder]
velocity = "fixed"
[boundaries.farfield]
velocity = "fixed"
[solver]
algorithm = "pimple"
n_outer = 3
n_correctors = 2
convection = "central"
dt = 0.005
end_time = 100.0
momentum_rel_tol = 1e-12
pressure_rel_tol = 1e-12
[dynamic_mesh]
enabled = true
motion = "six_dof"
moving_patches = ["cylinder"]
{mesh}
[dynamic_mesh.six_dof]
mass = 1.0
inertia = [1.0, 1.0, 1.0]
translation_locked = [true, true, true]
rotation = "free"
angular_velocity = [0.0, 0.0, 1.0]
{coupling}{}"#,
        torque_report("cylinder")
    )
}

fn body_speed(s: &Simulation) -> f64 {
    s.dynamic_body().unwrap().state.w[2]
}

#[test]
fn l1_a_body_with_the_loose_coupling() {
    let rigid = "deformation = \"rigid\"\nrest_patches = [\"farfield\"]";
    loads("L1", &body(rigid, ""), 1.0, 0.005, None, &body_speed);
}

#[test]
fn l2_a_body_with_the_strong_coupling() {
    let smooth = "deformation = \"smoothing\"\nfixed_patches = [\"farfield\"]";
    let strong = "[dynamic_mesh.six_dof.coupling]\nscheme = \"strong\"\ntolerance = 1e-9\nforce_scale = 1.0\n";
    loads("L2", &body(smooth, strong), 1.0, 0.005, Some(1e-7), &body_speed);
}

/// The free rotor of ADR 1233 on the annulus: the lines of `[mesh]`, of the boundaries, of the source.
fn rotor(mesh: &str, region: &str, source: &str) -> String {
    format!(
        r#"
[mesh]
{mesh}
[physics]
nu = 1.0
[boundaries.inner]
velocity = "fixed"
[boundaries.outer]
velocity = "fixed"
[boundaries.zmin]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
[solver]
algorithm = "pimple"
n_outer = 2
convection = "central"
component_diagonal = "corrected"
momentum_rel_tol = 1e-12
pressure_rel_tol = 1e-12
dt = 0.005
end_time = 100.0
{source}[motions.rotor]
{region}kind = "solved"
axis = [0.0, 0.0, 1.0]
inertia = 1.0
[motions.rotor.initial]
angular_velocity = 1.0
{}"#,
        torque_report("inner")
    )
}

fn monitor(s: &Simulation, name: &str, start: f64) -> f64 {
    s.monitors.get(name).and_then(|m| m.y.last().copied()).unwrap_or(start)
}

#[test]
fn l3_a_sliding_rotor() {
    let mesh = "generator = \"annulus_3d_cylindrical_interface\"\nnx = 48\nnx_right = 40\nny = 6\nnz = 1\nny_right = 4\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n[mesh.sliding]\nmotion = \"rotor\"\nrotor_walls = \"rotating\"";
    let speed = |s: &Simulation| *s.motion_histories()[0].speed.last().unwrap_or(&1.0);
    loads("L3", &rotor(mesh, "region = \"rotor\"\n", ""), 1.0, 0.005, None, &speed);
}

#[test]
fn l4_a_rotating_frame() {
    let mesh = "generator = \"annulus_3d\"\nnx = 48\nny = 12\nnz = 1\nr_in = 1.0\nr_out = 2.0\nlz = 0.1";
    let source = "[sources.frame]\ntype = \"rotating_frame\"\nmotion = \"rotor\"\nlaboratory_walls = [\"outer\"]\n";
    let speed = |s: &Simulation| monitor(s, "frame_speed_frame", 1.0);
    loads("L4", &rotor(mesh, "", source), 1.0, 0.005, None, &speed);
}

/// L5: the wall of `[cosim]` has the choice as a field, and its load from the wall's points is the one from the wall's faces.
#[test]
fn l5_the_wall_of_a_coupling() {
    let mut c = Checks::default();
    let t = turning_ring()
        .replace("nx = 128", "nx = 48")
        .replace("ny = 32", "ny = 12");
    let text = format!(
        "{}[cosim]\npatch = \"cylinder\"\nfixed_patches = [\"farfield\"]\n",
        &t[..t.find("[dynamic_mesh]").unwrap()]
    );
    let mut fluid = fluid_from_case(&Case::parse_toml(&text).unwrap()).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(fluid.wall_stress, WallStress::OwnerCell);
    fluid.wall_stress = WallStress::WallVelocity;
    let turn = 1e-3_f64;
    let moved: Vec<Vec3> = fluid
        .point_coordinates()
        .iter()
        .map(|p| {
            [
                p[0] * (turn.cos() - 1.0) - p[1] * turn.sin(),
                p[0] * turn.sin() + p[1] * (turn.cos() - 1.0),
                0.0,
            ]
        })
        .collect();
    let sum = fluid
        .advance(0.02, &moved)
        .unwrap()
        .iter()
        .fold([0.0; 3], |a, f| vec3::add(a, *f));
    let forces = fluid.forces().unwrap();
    let (s, patch) = (&fluid.flow, ["cylinder".to_string()]);
    let centres = s.geom.mesh.face_centres();
    let faces = s.geom.mesh.patch("cylinder").unwrap().faces();
    let torque: f64 = faces.zip(&forces).map(|(f, d)| vec3::cross(centres[f], *d)[2]).sum();
    let load = |wall_stress| {
        let l = WallLoad {
            rho: 1.0,
            nu: 1.0,
            nu_face: None,
            wall_dpdn: Some(&fluid.wall_dpdn),
            wall_stress,
        };
        patch_force_moment_with(&s.geom, &s.u, &s.p, &l, &patch, [0.0; 3])
            .unwrap()
            .1[2]
    };
    println!("L5: resultant {sum:?}, torque {torque:e}");
    c.at_most(
        "L5 points against faces",
        (torque / load(WallStress::WallVelocity) - 1.0).abs(),
        1e-10,
    );
    c.at_least(
        "L5 the default",
        (torque / load(WallStress::OwnerCell) - 1.0).abs(),
        1e-3,
    );
    c.finish();
}

// ---- the fan, the default's bits, the refusals -----------------------------------------------------------------------------

/// F: what the default's torque, wall shear and y+ lack on the shipped fan passage (measured, no limit but the last row).
#[test]
#[ignore = "record: the fan passage of cases/axial_fan_sector (ADR 1313 F)"]
fn f_the_fan_passage_record() {
    let mut c = Checks::default();
    let mut s = sim(&format!("{FAN}\n[postprocessing]\nderived = [\"wall_shear\"]\n"));
    let n = s.run(20_000);
    assert!(s.failure().is_none(), "{:?}", s.failure());
    let (g, u) = (&s.geom, s.velocity());
    let (nu, pf, ub) = (0.02, s.pressure_face_values(), u.boundary_values(&s.geom));
    println!("F: {n} iterations");
    for patch in ["shroud", "hub", "blade"] {
        let (a, ma) = wall_force_and_moment(g, patch, u, &pf, nu, 1.0, [0.0; 3]).unwrap();
        let (b, mb) = wall_force_and_moment_wall_velocity(g, patch, u, &pf, nu, None, 1.0, [0.0; 3]).unwrap();
        let old = wall_shear(g, patch, &u.values, &ub, 1.0, nu).unwrap();
        let new = wall_shear_wall_velocity(g, patch, &u.values, &ub, 1.0, nu).unwrap();
        let area = |f: usize| vec3::norm(g.mesh.face_area_vectors()[f]);
        let mean = |v: &[Vec3]| {
            let faces = g.mesh.patch(patch).unwrap().faces();
            faces.zip(v).map(|(f, t)| area(f) * vec3::norm(*t)).sum::<f64>()
        };
        let gap: Vec<Vec3> = old.iter().zip(&new).map(|(a, b)| vec3::sub(*a, *b)).collect();
        println!(
            "F {patch}: torque {:e} -> {:e} ({:+.3e}); axial force {:e} -> {:e}; torque of the wall shear {:e} -> {:e}; mean |tau| {:+.3e}, mean |change|/mean |tau| {:.3e}",
            ma[2], mb[2], ma[2] / mb[2] - 1.0, a.total()[2], b.total()[2],
            torque_of(&g.mesh, patch, &old), torque_of(&g.mesh, patch, &new),
            mean(&old) / mean(&new) - 1.0, mean(&gap) / mean(&new),
        );
        if patch == "hub" {
            c.at_most(
                "F hub, at rest in the frame: the written wall shear",
                mean(&gap) / mean(&new),
                0.0,
            );
        }
        if patch == "shroud" {
            c.at_most(
                "F casing: report against the written wall shear",
                (torque_of(&g.mesh, patch, &new) / mb[2] - 1.0).abs(),
                1e-2,
            );
        }
    }
    c.finish();
}

#[test]
#[ignore = "record of one machine: sin and cos of the C library enter the meshes (ADR 1313 D)"]
fn d_the_default_keeps_its_bits_record() {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    let mut take = |v: &[f64]| {
        v.iter()
            .for_each(|x| hash = (hash ^ x.to_bits()).wrapping_mul(0x100_0000_01b3))
    };
    let rigid = "deformation = \"rigid\"\nrest_patches = [\"farfield\"]";
    let smooth = "deformation = \"smoothing\"\nfixed_patches = [\"farfield\"]";
    let strong = "[dynamic_mesh.six_dof.coupling]\nscheme = \"strong\"\ntolerance = 1e-9\nforce_scale = 1.0\n";
    let small = |t: String| t.replace("nx = 128", "nx = 48").replace("ny = 32", "ny = 12");
    for text in [
        small(ring()),
        small(turning_ring()),
        body(rigid, ""),
        body(smooth, strong),
    ] {
        let mut s = sim(&text);
        s.run(8);
        let shear = wall_arrays(&s, "cylinder");
        take(&[report(&s, "torque")]);
        take(&s.velocity().values.iter().flatten().copied().collect::<Vec<_>>());
        if let Ok((tau, yp)) = shear {
            take(&tau.iter().flatten().copied().chain(yp).collect::<Vec<_>>());
        }
    }
    println!("D: {hash:#018x}");
    assert_eq!(hash, HASH_OF_THE_BASE);
}

const HASH_OF_THE_BASE: u64 = 0x5e5c_ef0a_f939_1379;

#[test]
fn v_refused_where_no_load_reads_it() {
    let walls: String = ["xmin", "xmax", "ymin", "ymax"]
        .map(|p| format!("[boundaries.{p}]\nvelocity = \"fixed\"\n"))
        .concat();
    let mesh = "[mesh]\ngenerator = \"box_2d\"\nnx = 6\nny = 6\nlx = 0.1\nly = 0.1\n";
    let solver = "[solver]\nalgorithm = \"pimple\"\nconvection = \"upwind\"\ndt = 0.001\nend_time = 0.01\n";
    let two_phases = "[multiphase]\nenabled = true\ndensity_1 = 1000.0\ndensity_2 = 1.0\nviscosity_1 = 1e-3\nviscosity_2 = 1.8e-5\n[multiphase.initial]\nshape = \"half_space\"\nnormal = [0.0, 1.0, 0.0]\npoint = [0.0, 0.05, 0.0]\n";
    let low_mach = "[fluid]\ndensity = \"ideal_gas\"\ngas_constant = 287.0\ngamma = 1.4\nmode = \"low_mach\"\nreference_pressure = 101325.0\n[energy]\nenabled = true\n[initial]\ntemperature = 300.0\npressure = 101325.0\n";
    for text in [
        include_str!("../../../cases/sod/sod.toml").to_string(),
        format!("{mesh}{two_phases}{walls}{solver}"),
        format!("{mesh}{low_mach}{walls}{solver}"),
    ] {
        let mut s = sim(&text);
        let e = s.set_wall_stress(WallStress::WallVelocity).unwrap_err();
        assert!(e.contains("not available with the compressible"), "{e}");
        assert_eq!(s.wall_stress(), WallStress::OwnerCell);
    }
}
