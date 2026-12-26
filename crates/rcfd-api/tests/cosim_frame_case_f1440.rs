//! F-1440 (ADR 1575): a flow case with `[cosim]` in a rotating frame and the aerodynamic-damping driver at a rotation speed.
//! Checks R1, R2 and R3 (misses on record, by their set-up), R4 (the corrected set-up) and the control N4 (the frame against the laboratory), S1 (the case without `[cosim]`), Z1 (speed 0),
//! G1 (checkpoint and restore), K1 (refusals), I1 (the operating point) and the demonstration D1, which validates nothing.
//! Every value is printed.

use rcfd_api::aerodamp_case::{flow_at, flow_digest};
use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::cosim_case::fluid_from_case;
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::cosim::{FlowWall, Fluid, MeshMotion, Participant, WallStress};
use rcfd_fv::sixdof::patch_face_forces;
use rcfd_fv::smoothing::{smooth_displacement, PatchClass, SmoothingMethod};
use rcfd_fv::FvGeometry;
use rcfd_linalg::SolveControl;
use rcfd_post::aerodamp_extrapolation::run_point_extrapolated;
use rcfd_post::aerodamp_points::{run_point, BaseSettings, DrivenMode, DriverSettings, OperatingPoint};
use serde_json::{json, Value};
use std::cell::Cell;
use std::f64::consts::PI;
use std::rc::Rc;
use std::sync::Arc;

fn case_of(v: &Value) -> Case {
    Case::from_json(v).unwrap_or_else(|e| panic!("the case does not parse: {e:?}"))
}

fn participant(case: &Case) -> FlowWall {
    fluid_from_case(case).unwrap_or_else(|e| panic!("{e:?}"))
}

fn solver(dt: f64) -> Value {
    json!({
        "algorithm": "pimple", "n_outer": 8, "n_correctors": 2, "alpha_u": 1.0, "alpha_p": 1.0,
        "convection": "central", "time_scheme": "euler", "dt": dt, "end_time": 1000.0,
        "momentum_rel_tol": 1e-11, "pressure_rel_tol": 1e-11, "pressure_abs_tol": 1e-16,
        "momentum_max_iter": 5000, "pressure_max_iter": 5000
    })
}

const WALL: fn() -> Value = || json!({"velocity": "fixed", "velocity_value": [0.0, 0.0, 0.0]});

/// The frame as a motion, with `wall` at rest in the laboratory.
fn turning(v: &mut Value, speed: f64, wall: &str) {
    v["motions"] = json!({"spin": {"kind": "prescribed", "axis": [0.0, 0.0, 1.0], "angular_velocity": speed}});
    v["sources"] = json!({"frame": {"type": "rotating_frame", "motion": "spin", "laboratory_walls": [wall]}});
}

fn point(inflow_speed: f64, rotation_speed: f64) -> OperatingPoint {
    OperatingPoint {
        name: format!("{inflow_speed} m/s, {rotation_speed} rad/s"),
        inflow_speed,
        rotation_speed,
    }
}

fn turned(v: Vec3, angle: f64) -> Vec3 {
    let (s, c) = angle.sin_cos();
    [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]]
}

// ---- R: a turning, vibrating cylinder in fluid at rest ----

const SPIN: f64 = 1.0;

fn vibration(t: f64) -> f64 {
    0.05 * (2.0 * t).sin()
}

/// How the mesh follows the cylinder.
#[derive(Clone, Copy, PartialEq)]
enum Mesh {
    /// The Laplacian smoothing of the case: it skews the cells at the walls (R1 to R3).
    Smoothed,
    /// The cells at both walls keep their shape (R4; ADR 1575, amendment 5).
    Blended,
}

/// The points moved by `d` near the cylinder and not at all near the outer circle.
fn blended(points: &[Vec3], d: Vec3) -> Vec<Vec3> {
    let moved = points.iter().map(|p| {
        let x = ((p[0].hypot(p[1]) - 1.25) / 0.5).clamp(0.0, 1.0);
        vec3::add(*p, vec3::scale(d, 1.0 - x * x * (3.0 - 2.0 * x)))
    });
    moved.collect()
}

/// The wall turns along itself in the laboratory, so the wall stress takes its gradient along the wall from the wall's points
/// (ADR 1305), in both systems.
fn cylinder(grid: [usize; 2], mesh: Mesh) -> Value {
    let mut solver = solver(0.02);
    solver["non_orthogonal_correctors"] = json!(if mesh == Mesh::Blended { 1 } else { 0 });
    solver["wall_loads"] = json!({"stress": "wall_velocity"});
    json!({
        "mesh": {"generator": "cylinder_ogrid", "nx": grid[0], "ny": grid[1], "r_in": 1.0, "r_out": 2.0, "grading": 1.0, "depth": 1.0},
        "physics": {"nu": 0.05, "rho": 1.0},
        "boundaries": {"cylinder": WALL(), "farfield": WALL()},
        "solver": solver,
        "cosim": {"patch": "cylinder", "fixed_patches": ["farfield"]}
    })
}

/// Force on the cylinder (x, y) and the torque about the frame's axis.
fn load(wall: &FlowWall, faces: &[Vec3]) -> Vec3 {
    let mesh = &wall.flow.geom.mesh;
    let at = mesh.patch("cylinder").unwrap().faces().map(|f| mesh.face_centres()[f]);
    at.zip(faces).fold(vec3::ZERO, |s, (r, f)| {
        [s[0] + f[0], s[1] + f[1], s[2] + vec3::cross(r, *f)[2]]
    })
}

fn in_the_frame(grid: [usize; 2], mesh: Mesh, dt: f64, steps: usize) -> Vec<Vec3> {
    let mut v = cylinder(grid, mesh);
    turning(&mut v, SPIN, "farfield");
    // at rest in the laboratory
    v["initial"] = json!({"velocity_expression_x": "1 [1/s] * y", "velocity_expression_y": "-1 [1/s] * x"});
    let mut wall = participant(&case_of(&v));
    if mesh == Mesh::Blended {
        let points = wall.flow.geom.mesh.points().to_vec();
        wall.set_motion(Box::new(move |d| Ok(blended(&points, d[0]))));
    }
    let n = wall.point_coordinates().len();
    (1..=steps)
        .map(|k| {
            let f = wall
                .advance(dt, &vec![[vibration(k as f64 * dt), 0.0, 0.0]; n])
                .unwrap();
            load(&wall, &f)
        })
        .collect()
}

/// The same flow in the frame at rest: the mesh of the cylinder turns as a whole. Loads in the turning components.
fn in_the_laboratory(grid: [usize; 2], follow: Mesh, dt: f64, steps: usize, spin: f64) -> Vec<Vec3> {
    let case = case_of(&cylinder(grid, follow));
    let mesh = build_mesh(&case).unwrap();
    let geom = FvGeometry::new(Arc::new(mesh.clone())).unwrap();
    let classes: Vec<PatchClass> = mesh
        .patches()
        .iter()
        .map(|p| match p.name.as_str() {
            "cylinder" => PatchClass::Prescribed,
            "farfield" => PatchClass::Fixed,
            _ => PatchClass::Slip,
        })
        .collect();
    let ids = FlowWall::point_ids(&mesh, "cylinder").unwrap();
    let angle = Rc::new(Cell::new(0.0));
    let motion: MeshMotion = {
        let (mesh, ids, angle) = (mesh.clone(), ids.clone(), angle.clone());
        Box::new(move |d| {
            if follow == Mesh::Blended {
                let q = mesh.points()[ids[0]];
                let there = turned(vec3::add(q, d[0]), -angle.get());
                let moved = blended(mesh.points(), vec3::sub(there, q));
                return Ok(moved.into_iter().map(|p| turned(p, angle.get())).collect());
            }
            let mut prescribed = vec![vec3::ZERO; mesh.n_points()];
            for (&q, v) in ids.iter().zip(d) {
                let there = turned(vec3::add(mesh.points()[q], *v), -angle.get());
                prescribed[q] = vec3::sub(there, mesh.points()[q]);
            }
            let control = SolveControl {
                tol_abs: 1e-16,
                tol_rel: 1e-12,
                max_iter: 5000,
            };
            let s = smooth_displacement(&geom, &classes, &prescribed, SmoothingMethod::Laplacian, &control)
                .map_err(|e| e.to_string())?;
            let moved = mesh.points().iter().zip(&s.displacement);
            Ok(moved.map(|(p, d)| turned(vec3::add(*p, *d), angle.get())).collect())
        })
    };
    let mut wall = FlowWall::new(participant(&case).flow, "cylinder", &mesh, 1.0, 0.05, motion).unwrap();
    wall.wall_stress = WallStress::WallVelocity;
    let reference = wall.point_coordinates();
    (1..=steps)
        .map(|k| {
            let t = k as f64 * dt;
            angle.set(spin * t);
            let d: Vec<Vec3> = reference
                .iter()
                .map(|p| vec3::sub(turned([p[0] + vibration(t), p[1], p[2]], spin * t), *p))
                .collect();
            let f = wall.advance(dt, &d).unwrap();
            let l = load(&wall, &f);
            turned(l, -spin * t)
        })
        .collect()
}

/// Rms of the difference over the rms of `b`, of the force and of the torque.
fn apart(a: &[Vec3], b: &[Vec3]) -> [f64; 2] {
    let rms = |part: &dyn Fn(Vec3) -> f64| {
        let of = |v: &mut dyn Iterator<Item = Vec3>| v.map(part).sum::<f64>().sqrt();
        of(&mut a.iter().zip(b).map(|(x, y)| vec3::sub(*x, *y))) / of(&mut b.iter().copied())
    };
    [rms(&|v| v[0] * v[0] + v[1] * v[1]), rms(&|v| v[2] * v[2])]
}

const GRID: [usize; 2] = [64, 16];

#[test]
fn r_the_forces_in_the_frame_are_those_in_the_laboratory() {
    // 157 steps of 0.02 s are half a turn
    let frame = in_the_frame(GRID, Mesh::Smoothed, 0.02, 314);
    let r1 = apart(
        &frame[157..],
        &in_the_laboratory(GRID, Mesh::Smoothed, 0.02, 314, SPIN)[157..],
    );
    let n4 = apart(
        &frame[157..],
        &in_the_laboratory(GRID, Mesh::Smoothed, 0.02, 314, -SPIN)[157..],
    );
    println!("R1: force {:.3e}, torque {:.3e}", r1[0], r1[1]);
    println!("N4: force {:.3e}, torque {:.3e}", n4[0], n4[1]);
    assert!(n4.iter().all(|x| *x >= 0.3), "N4: {n4:?}");
    assert!(r1.iter().all(|x| *x <= 3e-2), "R1: {r1:?}");
}

/// The difference of the force and of the torque after `2 F(0.01) - F(0.02)`.
fn extrapolated(grid: [usize; 2], mesh: Mesh) -> [f64; 2] {
    let zero = |coarse: Vec<Vec3>, fine: Vec<Vec3>| -> Vec<Vec3> {
        (157..314)
            .map(|i| vec3::sub(vec3::scale(fine[2 * i + 1], 2.0), coarse[i]))
            .collect()
    };
    let frame = zero(in_the_frame(grid, mesh, 0.02, 314), in_the_frame(grid, mesh, 0.01, 628));
    let laboratory = zero(
        in_the_laboratory(grid, mesh, 0.02, 314, SPIN),
        in_the_laboratory(grid, mesh, 0.01, 628, SPIN),
    );
    let d = apart(&frame, &laboratory);
    println!("R2 to R4: {grid:?}: force {:.4e}, torque {:.4e}", d[0], d[1]);
    d
}

#[test]
#[ignore = "a miss on record: the force differs by 1.95 %, limit 1 % (ADR 1575, amendment 2)"]
fn r2_the_forces_extrapolated_over_the_step_known_miss() {
    let r2 = extrapolated(GRID, Mesh::Smoothed);
    assert!(r2.iter().all(|x| *x <= 1e-2), "R2: {r2:?}");
}

#[test]
#[ignore = "a miss on record by its set-up, three grids: order 0.11, limit 1.5 (ADR 1575, amendments 3 and 5)"]
fn r3_the_difference_goes_away_with_the_grid_known_miss() {
    let d = [[32, 8], GRID, [128, 32]].map(|g| extrapolated(g, Mesh::Smoothed));
    let order = |k: usize| (d[k][0] / d[k + 1][0]).log2();
    println!("R3: observed orders of the force {:.2}, {:.2}", order(0), order(1));
    assert!(order(1) >= 1.5, "R3a: {d:?}");
    assert!(d[2].iter().all(|x| *x <= 1e-2), "R3b: {d:?}");
}

#[test]
fn r4_the_forces_extrapolated_over_the_step_agree() {
    let r4 = extrapolated(GRID, Mesh::Blended);
    assert!(r4.iter().all(|x| *x <= 1e-2), "R4a: {r4:?}");
}

#[test]
#[ignore = "heavy record: 128 x 32 (ADR 1575, amendment 5)"]
fn r4_the_forces_agree_better_on_the_finer_grid() {
    let r4 = extrapolated([128, 32], Mesh::Blended);
    assert!(r4.iter().all(|x| *x <= 5e-3), "R4b: {r4:?}");
}

// ---- S, I, G, D: an annulus with an axial flow ----

const LENGTH: f64 = 0.5;

fn annulus(speed: f64) -> Value {
    let mut v = json!({
        "mesh": {"generator": "annulus_3d", "nx": 24, "ny": 6, "nz": 4, "r_in": 0.5, "r_out": 1.0, "lz": LENGTH},
        "physics": {"nu": 0.05, "rho": 1.0},
        "boundaries": {
            "inner": WALL(), "outer": WALL(),
            "zmin": {"velocity": "fixed", "velocity_value": [0.0, 0.0, 1.0]},
            "zmax": {"velocity": "zero_gradient", "pressure": "fixed", "pressure_value": 0.0}
        },
        "solver": solver(0.02),
        "cosim": {"patch": "inner", "fixed_patches": ["outer", "zmin", "zmax"]}
    });
    turning(&mut v, speed, "outer");
    v
}

#[test]
fn s_the_participant_is_the_case_without_the_table() {
    let case = flow_at(&case_of(&annulus(0.7)), &["zmin"], &point(1.0, 2.0)).unwrap();
    let mut alone = case.tree.to_json();
    alone.as_object_mut().unwrap().remove("cosim");
    let mut sim = Simulation::new(&case_of(&alone)).unwrap_or_else(|e| panic!("{e:?}"));
    let mut wall = participant(&case);
    let rest = vec![vec3::ZERO; wall.point_coordinates().len()];
    let mut worst = [0.0f64; 3];
    for n in 1..=50 {
        sim.step();
        assert!(sim.failure().is_none(), "step {n}: {:?}", sim.failure());
        let forces = wall.advance(0.02, &rest).unwrap();
        let s = sim.pimple_solver().unwrap();
        let own = patch_face_forces(&s.geom, &s.u, &s.p, 1.0, 0.05, &["inner".into()], Some(&wall.wall_dpdn)).unwrap();
        let vector = |a: &[Vec3], b: &[Vec3]| {
            let d = a.iter().zip(b).map(|(x, y)| vec3::norm(vec3::sub(*x, *y)));
            d.fold(0.0, f64::max) / b.iter().map(|x| vec3::norm(*x)).fold(0.0, f64::max)
        };
        let scalar = |v: &[f64]| v.iter().map(|x| [*x, 0.0, 0.0]).collect::<Vec<Vec3>>();
        let now = [
            vector(&wall.flow.u.values, &s.u.values),
            vector(&scalar(&wall.flow.p.values), &scalar(&s.p.values)),
            vector(&forces, &own),
        ];
        worst = std::array::from_fn(|i| worst[i].max(now[i]));
    }
    println!("S1: velocity, pressure, forces: {worst:?}");
    assert!(worst.iter().all(|x| *x <= 1e-8), "S1: {worst:?}");
}

#[test]
fn i_the_operating_point_sets_the_speed_and_the_inflow() {
    let mut keyed = annulus(0.7);
    keyed["motions"] = json!({});
    keyed["sources"] =
        json!({"frame": {"type": "rotating_frame", "angular_velocity": 0.7, "rotation_origin": [0.1, -0.2, 0.0]}});
    for (v, key, origin) in [
        (annulus(0.7), "motions.spin.angular_velocity", vec3::ZERO),
        (keyed, "sources.frame.angular_velocity", [0.1, -0.2, 0.0]),
    ] {
        for (speed, rotation) in [(1.5, 2.0), (0.4, -3.0), (0.0, 1.0)] {
            let case = flow_at(&case_of(&v), &["zmin"], &point(speed, rotation)).unwrap();
            assert_eq!(case.get(key).unwrap(), json!(rotation), "I1: {key}");
            let flow = participant(&case).flow;
            let (mesh, ub) = (&flow.geom.mesh, flow.u.boundary_values(&flow.geom));
            let mut worst = 0.0f64;
            for f in mesh.patch("zmin").unwrap().faces() {
                let r = vec3::sub(mesh.face_centres()[f], origin);
                let w = ub[f - flow.geom.n_internal];
                let laboratory = vec3::add(w, vec3::cross([0.0, 0.0, rotation], r));
                worst = worst.max(vec3::norm(vec3::sub(laboratory, [0.0, 0.0, speed])));
            }
            let relative = worst / (speed + rotation.abs());
            println!("I1: {key} = {rotation}, inflow {speed}: {relative:.2e}");
            assert!(
                relative <= 1e-12,
                "I1: {key} = {rotation}, inflow {speed}: {relative:e}"
            );
        }
    }
}

/// A radial displacement in the shape of the demonstration, the wave `side` of it at phase 0.
fn shapes(wall: &FlowWall, side: f64) -> (Vec<Vec3>, Vec<Vec3>) {
    wall.point_coordinates()
        .iter()
        .map(|p| {
            let phi = p[1].atan2(p[0]);
            let size = (PI * p[2] / LENGTH).sin();
            let radial = |a: f64| [a * size * phi.cos(), a * size * phi.sin(), 0.0];
            (radial((2.0 * phi).cos()), radial(side * (2.0 * phi).sin()))
        })
        .unzip()
}

fn moving_steps(wall: &mut FlowWall, from: i32, steps: i32) -> Vec<Vec<Vec3>> {
    let (shape, _) = shapes(wall, 1.0);
    (from + 1..=from + steps)
        .map(|n| {
            let q = 0.01 * (6.0 * 0.02 * f64::from(n)).sin();
            let d: Vec<Vec3> = shape.iter().map(|s| vec3::scale(*s, q)).collect();
            wall.advance(0.02, &d).unwrap()
        })
        .collect()
}

#[test]
fn g_restore_gives_the_bits_back() {
    let case = flow_at(&case_of(&annulus(0.7)), &["zmin"], &point(1.0, 2.0)).unwrap();
    let mut wall = participant(&case);
    moving_steps(&mut wall, 0, 5);
    wall.checkpoint().unwrap();
    let kept = flow_digest(&wall).unwrap();
    let first = moving_steps(&mut wall, 5, 5);
    let end = flow_digest(&wall).unwrap();
    assert_ne!(kept, end);
    wall.restore().unwrap();
    assert_eq!(kept, flow_digest(&wall).unwrap(), "G1: the state");
    assert_eq!(first, moving_steps(&mut wall, 5, 5), "G1: the forces");
    assert_eq!(end, flow_digest(&wall).unwrap(), "G1: the state after the steps");
    println!("G1: equal bits");
}

#[test]
fn z_a_frame_at_speed_0_keeps_the_bits_of_the_case_without_it() {
    let mut none = annulus(0.0);
    none.as_object_mut().unwrap().remove("sources");
    let run = |case: &Case| {
        let mut wall = participant(case);
        let forces = moving_steps(&mut wall, 0, 20);
        (forces, flow_digest(&wall).unwrap())
    };
    let without = run(&case_of(&none));
    assert_eq!(without, run(&case_of(&annulus(0.0))), "Z1: speed 0 in the case");
    let at_rest = flow_at(&case_of(&annulus(0.7)), &["zmin"], &point(1.0, 0.0)).unwrap();
    assert_eq!(without, run(&at_rest), "Z1: speed 0 of the operating point");
    let turning = flow_at(&case_of(&annulus(0.7)), &["zmin"], &point(1.0, 1e-3)).unwrap();
    assert_ne!(without, run(&turning), "Z1: the comparison sees nothing");
    println!("Z1: equal bits");
}

#[test]
fn k_what_the_participant_cannot_do_is_refused_by_name() {
    let base = annulus(2.0);
    let refused = |change: &dyn Fn(&mut Value), path: &str, text: &str| {
        let mut v = base.clone();
        change(&mut v);
        let found: Vec<Diagnostic> = match Case::from_json(&v) {
            Ok(c) => fluid_from_case(&c).err().unwrap_or_default(),
            Err(e) => e,
        };
        println!("K1: {path}: {found:?}");
        assert!(
            found.iter().any(|d| d.path == path && d.message.contains(text)),
            "K1: {path}, '{text}': {found:?}"
        );
    };
    let push = json!({"type": "acceleration", "acceleration": [1.0, 0.0, 0.0]});
    refused(
        &|v| v["sources"]["push"] = push.clone(),
        "sources.push",
        "rotating_frame",
    );
    refused(
        &|v| v["sources"] = json!({"push": push}),
        "sources.push",
        "rotating_frame",
    );
    refused(
        &|v| {
            let second = v["sources"]["frame"].clone();
            v["sources"]["second"] = second;
        },
        "sources.second",
        "one rotating_frame",
    );
    refused(
        &|v| {
            v["sources"]["frame"]["zone"] = json!("box");
            v["sources"]["frame"]["box_min"] = json!([-2.0, -2.0, -2.0]);
            v["sources"]["frame"]["box_max"] = json!([2.0, 2.0, 2.0]);
        },
        "sources.frame.zone",
        "whole mesh",
    );
    refused(
        &|v| {
            v["motions"]["spin"] =
                json!({"kind": "prescribed", "axis": [0.0, 0.0, 1.0], "angle_expression": "1 [1/s^2] * t^2"})
        },
        "sources.frame.motion",
        "constant speed",
    );
    for walls in [json!(["inner"]), json!(["outer"])] {
        refused(
            &|v| {
                v["sources"]["frame"]["laboratory_walls"] = walls.clone();
                v["cosim"]["fixed_patches"] = json!(["zmin", "zmax"]);
            },
            "sources.frame.laboratory_walls",
            "fixed_patches",
        );
    }
    refused(
        &|v| v["boundaries"]["zmin"]["velocity_expression_z"] = json!("1 [m/s] * cos(1 [1/s] * t)"),
        "cosim",
        "'zmin'",
    );
    refused(
        &|v| {
            v["boundaries"]["zmin"]["velocity_expression_z"] = json!("1 [m/s]");
            v["cosim"]["fixed_patches"] = json!(["outer", "zmax"]);
        },
        "boundaries.zmin.velocity_expression_z",
        "fixed_patches",
    );
    refused(
        &|v| {
            v.as_object_mut().unwrap().remove("sources");
            v["boundaries"]["zmin"]["velocity_expression_z"] = json!("1 [m/s]");
        },
        "cosim",
        "expression",
    );

    let mut coupled = base.clone();
    coupled["solid"] = json!({"case": "none.toml", "surface_set": "wall"});
    let e = rcfd_api::solid_coupled::run_coupled(&case_of(&coupled))
        .err()
        .unwrap_or_default();
    println!("K1: solid: {e:?}");
    assert!(e.iter().any(|d| d.path == "sources.frame"), "K1: solid: {e:?}");

    let at = |change: &dyn Fn(&mut Value), p: OperatingPoint, text: &str| {
        let mut v = base.clone();
        change(&mut v);
        let e = flow_at(&case_of(&v), &["zmin"], &p).expect_err(text);
        println!("K1: {e}");
        assert!(e.contains(text), "K1: '{text}': {e}");
    };
    at(
        &|v| v["boundaries"]["zmin"]["velocity_value"] = json!([0.1, 0.0, 1.0]),
        point(1.0, 2.0),
        "'zmin'",
    );
    at(&|v| v["sources"] = json!({}), point(1.0, 2.0), "rotating frame");
    at(&|_| (), point(1.0, f64::NAN), "not finite");
    at(
        &|v| {
            v["sources"]["frame"]["laboratory_walls"] = json!([]);
            v["boundaries"]["outer"] = json!({"velocity": "moving_wall", "wall_rotation_rate": -2.0});
        },
        point(1.0, 3.0),
        "'outer'",
    );
}

#[test]
fn d_waves_on_the_inner_wall_with_and_against_the_rotation() {
    let mut settings = DriverSettings::new(BaseSettings {
        dt: 0.02,
        max_steps: 2000,
        settled_steps: 5,
        tolerance: 1e-6,
    });
    settings.cycles = 4;
    settings.periodic_tolerance = 1e-2;
    let modes = |wall: &FlowWall| -> Vec<DrivenMode> {
        [("one way", 1.0), ("other way", -1.0)]
            .iter()
            .map(|(name, side)| {
                let (shape, imag) = shapes(wall, *side);
                DrivenMode {
                    name: (*name).into(),
                    shape,
                    shape_imag: Some(imag),
                    omega: 6.0,
                    modal_mass: 5.0,
                    amplitude: 0.01,
                }
            })
            .collect()
    };
    let mut split = Vec::new();
    for rotation in [0.0, 2.0] {
        let p = point(1.0, rotation);
        let mut wall = participant(&flow_at(&case_of(&annulus(0.7)), &["zmin"], &p).unwrap());
        let list = modes(&wall);
        let r = run_point_extrapolated(&mut wall, &p, &list, &settings, flow_digest).unwrap();
        println!("D1: {}: base state in {} steps", p.name, r.base.steps);
        let mut zeta = Vec::new();
        for (name, m) in &r.modes {
            let m = m.as_ref().unwrap_or_else(|e| panic!("D1: {}, {name}: {e}", p.name));
            println!(
                "D1: {}, {name}: m_a {:.4e}; zeta at 40 steps {:.6e} (step share about {:.3}, found {:.3}), at 80 {:.6e} (share {:.3}), extrapolated {:.6e}",
                p.name,
                m.added_mass,
                m.coarse.damping_ratio,
                m.coarse.step_share_estimate,
                m.step_share,
                m.fine.damping_ratio,
                m.step_share_fine,
                m.damping_ratio
            );
            zeta.push(m.coarse.damping_ratio);
        }
        split.push(((zeta[0] - zeta[1]) / zeta[0]).abs());
        if rotation != 0.0 {
            // G1: the driver from a new fluid gives the same bits
            let mut again = participant(&flow_at(&case_of(&annulus(0.7)), &["zmin"], &p).unwrap());
            let second = run_point(&mut again, &p, &list, &settings, flow_digest).unwrap();
            assert_eq!(second.base, r.base, "G1: the base state");
            for (a, b) in second.modes.iter().zip(&r.modes) {
                assert_eq!(a.1.as_ref().unwrap(), &b.1.as_ref().unwrap().coarse, "G1: {}", a.0);
            }
        }
    }
    println!("D1: the two waves apart: {split:?}");
    assert!(split[0] <= 1e-6 && split[1] >= 1e-3, "D1: {split:?}");
}
