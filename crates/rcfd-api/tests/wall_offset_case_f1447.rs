//! F-1447 (ADR 1583): the option `solver.wall_loads.cell_offset`. S1 and S2 (it reaches the momentum equation where that leaves the
//! term out, and only there), R2 and its control (check R2 of ADR 1575 on the smoothed mesh), K1 (the key, the setter, the
//! refusals), B1 (the default), and the ignored record F of a fan passage with its check F1. Every value is printed.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::cosim_case::fluid_from_case;
use rcfd_api::postproc::wall_arrays;
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::cosim::{FlowWall, Fluid, MeshMotion, WallStress};
use rcfd_fv::coupled::{CoupledSettings, CoupledSolver};
use rcfd_fv::pimple::fractional::FractionalSettings;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::simple::{Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::sixdof::{patch_face_forces, patch_face_forces_offset};
use rcfd_fv::smoothing::{smooth_displacement, PatchClass, SmoothingMethod};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{box_2d, warp};
use rcfd_post::integrals::{wall_force_and_moment, wall_force_and_moment_offset};
use serde_json::{json, Value};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

fn case_of(v: &Value) -> Case {
    Case::from_json(v).unwrap_or_else(|e| panic!("the case does not parse: {e:?}"))
}

// ---- S: a wedge that turns as a rigid body ----

/// Viscosity: the inertia of a turn of 1 rad/s is 1e-3 of the viscous stress.
const THICK: f64 = 1000.0;

/// One row of 8 cells between the walls `y = -h` and `y = h`, `h = 0.1 + 0.1 x`: the walls alone have an offset.
fn wedge() -> Arc<FvGeometry> {
    let flat = box_2d(8, 1, 1.0, 2.0, false, false).unwrap();
    let mesh = warp(&flat, |p| [p[0], (p[1] - 1.0) * (0.1 + 0.1 * p[0]), p[2]]).unwrap();
    Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap())
}

fn spin(x: Vec3) -> Vec3 {
    [-x[1], x[0], 0.0]
}

/// The velocity that `kind` settles to with every side turning at 1 rad/s, from a fluid at rest.
fn settled(g: &Arc<FvGeometry>, kind: &str, correctors: usize, offset: bool) -> VectorField {
    let mut u = VectorField::uniform("u", g, vec3::ZERO);
    for side in ["xmin", "xmax", "ymin", "ymax"] {
        let faces = g.mesh.patch(side).unwrap().faces();
        let values = faces.map(|f| spin(g.mesh.face_centres()[f])).collect();
        u.set_bc(g, side, Box::new(FixedValue(Profile::PerFace(values))))
            .unwrap();
    }
    let p = ScalarField::uniform("p", g, 0.0);
    match kind {
        "simplec" => {
            let mut s = SimpleSettings::new(THICK, Coupling::Simplec);
            s.convection = ConvScheme::Central;
            s.non_orth_correctors = correctors;
            let mut s = SimpleSolver::new(g.clone(), u, p, s);
            s.wall_cell_offset = offset;
            for _ in 0..500 {
                let _ = s.iterate();
            }
            s.u
        }
        "coupled" => {
            let mut s = CoupledSettings::new(THICK);
            // with the default 1e-3 it diverges on one row of cells, skewed or not (ADR 1583, amendment 2)
            s.linear.tol_rel = 1e-10;
            s.convection = ConvScheme::Central;
            let mut s = CoupledSolver::new(g.clone(), u, p, s).unwrap();
            s.wall_cell_offset = offset;
            for _ in 0..200 {
                let _ = s.iterate();
            }
            s.u
        }
        _ => {
            let mut s = PimpleSettings::pimple(THICK, 2);
            if kind == "fractional" {
                s = PimpleSettings::piso(THICK);
                s.fractional = Some(FractionalSettings::default());
            }
            s.convection = ConvScheme::Central;
            s.non_orth_correctors = correctors;
            s.wall_cell_offset = offset;
            let mut s = PimpleSolver::new(g.clone(), u, p, s);
            for _ in 0..400 {
                let _ = s.step(1e-4);
            }
            s.u
        }
    }
}

fn bits(u: &VectorField) -> Vec<u64> {
    u.values.iter().flatten().map(|x| x.to_bits()).collect()
}

#[test]
fn s1_the_momentum_equation_takes_the_term_where_it_leaves_it_out() {
    let g = wedge();
    let mut worst = 0.0f64;
    for kind in ["simplec", "pimple", "fractional", "coupled"] {
        let [with, without] = [true, false].map(|offset| {
            let u = settled(&g, kind, 0, offset);
            let gap = u.values.iter().zip(g.mesh.cell_centres());
            gap.map(|(v, x)| vec3::norm(vec3::sub(*v, spin(*x))))
                .fold(0.0, f64::max)
        });
        println!("S1 {kind}: {with:.3e} m/s with the option, {without:.3e} without");
        assert!(without > 0.0 && with.is_finite());
        worst = worst.max(with / without);
    }
    println!("S1: {worst:.3e}");
    assert!(worst <= 1e-2, "S1: {worst:e}");
}

#[test]
fn s2_where_the_operator_has_a_gradient_the_flow_keeps_its_bits() {
    let g = wedge();
    let p = ScalarField::uniform("p", &g, 0.0);
    let wall = ["ymin".to_string()];
    for kind in ["simplec", "pimple", "fractional"] {
        let u = settled(&g, kind, 1, true);
        assert!(bits(&u) == bits(&settled(&g, kind, 1, false)), "S2 {kind}: the flow");
        let with = patch_face_forces_offset(&g, &u, &p, 1.0, THICK, &wall, None, None).unwrap();
        let without = patch_face_forces(&g, &u, &p, 1.0, THICK, &wall, None).unwrap();
        assert!(with != without, "S2 {kind}: the force");
        println!(
            "S2 {kind}: equal bits; first face {:?} against {:?}",
            with[0], without[0]
        );
    }
}

// ---- R2: a turning, vibrating cylinder in fluid at rest (the set-up of ADR 1575 with the smoothed mesh) ----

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

fn turned(v: Vec3, angle: f64) -> Vec3 {
    let (s, c) = angle.sin_cos();
    [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]]
}

const SPIN: f64 = 1.0;

fn vibration(t: f64) -> f64 {
    0.05 * (2.0 * t).sin()
}

/// The wall turns along itself in the laboratory, so the wall stress takes its gradient along the wall from the wall's points
/// (ADR 1305), in both systems.
fn cylinder(offset: bool) -> Value {
    let mut solver = solver(0.02);
    solver["non_orthogonal_correctors"] = json!(1);
    solver["wall_loads"] =
        json!({"stress": "wall_velocity", "cell_offset": if offset { "corrected" } else { "ignored" }});
    json!({
        "mesh": {"generator": "cylinder_ogrid", "nx": 64, "ny": 16, "r_in": 1.0, "r_out": 2.0, "grading": 1.0, "depth": 1.0},
        "physics": {"nu": 0.05, "rho": 1.0},
        "boundaries": {"cylinder": WALL(), "farfield": WALL()},
        "solver": solver,
        "cosim": {"patch": "cylinder", "fixed_patches": ["farfield"]}
    })
}

fn participant(case: &Case) -> FlowWall {
    fluid_from_case(case).unwrap_or_else(|e| panic!("{e:?}"))
}

/// Force on the cylinder (x, y) and the torque about the frame's axis.
fn load(wall: &FlowWall, faces: &[Vec3]) -> Vec3 {
    let mesh = &wall.flow.geom.mesh;
    let at = mesh.patch("cylinder").unwrap().faces().map(|f| mesh.face_centres()[f]);
    at.zip(faces).fold(vec3::ZERO, |s, (r, f)| {
        [s[0] + f[0], s[1] + f[1], s[2] + vec3::cross(r, *f)[2]]
    })
}

fn in_the_frame(offset: bool, dt: f64, steps: usize) -> Vec<Vec3> {
    let mut v = cylinder(offset);
    turning(&mut v, SPIN, "farfield");
    // at rest in the laboratory
    v["initial"] = json!({"velocity_expression_x": "1 [1/s] * y", "velocity_expression_y": "-1 [1/s] * x"});
    let mut wall = participant(&case_of(&v));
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
fn in_the_laboratory(offset: bool, dt: f64, steps: usize) -> Vec<Vec3> {
    let case = case_of(&cylinder(offset));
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
            angle.set(SPIN * t);
            let d: Vec<Vec3> = reference
                .iter()
                .map(|p| vec3::sub(turned([p[0] + vibration(t), p[1], p[2]], SPIN * t), *p))
                .collect();
            let f = wall.advance(dt, &d).unwrap();
            let l = load(&wall, &f);
            turned(l, -SPIN * t)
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

/// The difference of the force and of the torque after `2 F(0.01) - F(0.02)`.
fn extrapolated(offset: bool) -> [f64; 2] {
    let zero = |coarse: Vec<Vec3>, fine: Vec<Vec3>| -> Vec<Vec3> {
        (157..314)
            .map(|i| vec3::sub(vec3::scale(fine[2 * i + 1], 2.0), coarse[i]))
            .collect()
    };
    let frame = zero(in_the_frame(offset, 0.02, 314), in_the_frame(offset, 0.01, 628));
    let laboratory = zero(
        in_the_laboratory(offset, 0.02, 314),
        in_the_laboratory(offset, 0.01, 628),
    );
    apart(&frame, &laboratory)
}

#[test]
fn r2_the_forces_on_the_smoothed_mesh_agree() {
    let with = extrapolated(true);
    println!("R2: force {:.4e}, torque {:.4e}", with[0], with[1]);
    assert!(with.iter().all(|x| *x <= 1e-2), "R2: {with:?}");
    let without = extrapolated(false);
    println!(
        "R2n: force {:.4e}, torque {:.4e} without the option",
        without[0], without[1]
    );
    assert!(without[0] >= 2.0 * with[0], "R2n: {without:?} against {with:?}");
}

// ---- K, B: the key ----

const KEY: &str = "wall_loads.cell_offset = \"corrected\"\n";

const ENGINES: [(&str, &str); 5] = [
    ("simplec", "algorithm = \"simplec\"\n"),
    ("coupled", "algorithm = \"coupled\"\n"),
    ("piso", "algorithm = \"piso\"\ndt = 0.01\nend_time = 1.0\n"),
    ("pimple", "algorithm = \"pimple\"\ndt = 0.01\nend_time = 1.0\n"),
    (
        "fractional",
        "algorithm = \"piso\"\ntime_advance = \"fractional_step\"\ndt = 0.01\nend_time = 1.0\n",
    ),
];

/// A closed box with a lower wall that rises: `solver` are the lines of `[solver]`.
fn ramp(solver: &str) -> String {
    let walls: String = ["xmin", "xmax", "ymin"]
        .map(|p| format!("[boundaries.{p}]\nvelocity = \"fixed\"\n"))
        .concat();
    format!(
        "[mesh]\ngenerator = \"wedge_2d\"\nnx = 12\nny = 6\nlx = 1.0\nly = 1.0\nramp_start = 0.3\nramp_angle = 20.0\n[physics]\nnu = 0.1\n{walls}[boundaries.ymax]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[reports.drag]\ntype = \"force\"\npatch = \"ymin\"\ndirection = [1.0, 0.0, 0.0]\n[reports.second]\ntype = \"force\"\npatch = \"ymin\"\ncomponent = \"total_second_order\"\ndirection = [1.0, 0.0, 0.0]\n[solver]\nconvection = \"upwind\"\n{solver}"
    )
}

/// The bits of the flow, of each report and of the wall files after 5 steps.
fn run(solver: &str, set: bool) -> (Vec<u64>, Vec<u64>, Vec<u64>) {
    let mut s = Simulation::new(&case_from(&ramp(solver))).unwrap_or_else(|e| panic!("{solver}: {e:?}"));
    if set {
        s.set_wall_cell_offset(true).unwrap();
    }
    s.run(5);
    assert!(s.failure().is_none(), "{:?}", s.failure());
    let reports = s.report_values().into_iter().map(|(_, r)| r.unwrap().value.to_bits());
    let (tau, y_plus) = wall_arrays(&s, "ymin").unwrap();
    let files = tau.iter().flatten().chain(&y_plus).map(|x| x.to_bits()).collect();
    (bits(s.velocity()), reports.collect(), files)
}

fn case_from(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"))
}

#[test]
fn k1_the_key_is_the_setter_and_reaches_every_solver() {
    for (name, lines) in ENGINES {
        for correctors in [0, 1] {
            if name == "coupled" && correctors == 1 {
                continue;
            }
            let base = format!("{lines}non_orthogonal_correctors = {correctors}\n");
            let (without, with, set) = (run(&base, false), run(&format!("{base}{KEY}"), false), run(&base, true));
            assert!(with == set, "K1 {name}: the key and the setter differ");
            assert_eq!(
                with.0 != without.0,
                correctors == 0,
                "K1 {name}, {correctors}: the flow"
            );
            assert!(
                with.1.iter().zip(&without.1).all(|(a, b)| a != b),
                "K1 {name}: a report"
            );
            assert!(with.2 != without.2, "K1 {name}: the wall files");
        }
        println!("K1 {name}: met");
    }
}

#[test]
fn k1_the_key_reaches_the_wall_of_a_coupling() {
    for offset in [false, true] {
        assert_eq!(
            participant(&case_of(&cylinder(offset))).flow.settings.wall_cell_offset,
            offset
        );
    }
}

#[test]
fn k1_the_key_is_refused_by_name() {
    let found = |text: &str| -> Option<Diagnostic> {
        let all = Case::parse_toml(text).map_or_else(|e| e, |c| c.semantic_errors());
        all.into_iter().find(|d| d.path == "solver.wall_loads.cell_offset")
    };
    let pimple = "algorithm = \"pimple\"\ndt = 0.01\nend_time = 1.0\n";
    let dropped =
        "non_orthogonal_correctors = 1\ngradient_boundary = \"dropped\"\ngradient_equations.momentum = true\n";
    for (lines, what) in [
        ("[multiphase]\nenabled = true\n".to_string(), "multiphase"),
        ("algorithm = \"compressible\"\n".to_string(), "compressible"),
        ("[fluid]\ndensity = \"ideal_gas\"\n".to_string(), "variable-density"),
        (format!("{pimple}[mesh.overset]\n"), "[mesh.overset]"),
        (format!("{pimple}{dropped}"), "dropped"),
    ] {
        let at = |key: &str| found(&format!("[mesh]\ngenerator = \"box_2d\"\n[solver]\n{key}{lines}"));
        let refused = at(KEY);
        println!("K1 {what}: {refused:?}");
        assert!(refused.is_some_and(|d| d.message.contains(what)), "K1 {what}");
        assert!(at("").is_none());
    }
}

#[test]
fn b1_the_default_changes_nothing() {
    let lines = ENGINES[3].1;
    let of = |key: &str| {
        let c = case_from(&ramp(&format!("{lines}{key}")));
        (c.tree.content_hash(), c.to_toml())
    };
    let ignored = KEY.replace("corrected", "ignored");
    let without = of("");
    assert!(!without.1.contains("wall_loads"));
    assert!(of(&ignored) == without, "B1: hash or text");
    // beside the other key of the table the default stays out as well
    let stress = "wall_loads.stress = \"wall_velocity\"\n";
    assert!(!of(stress).1.contains("cell_offset"));
    assert!(of(&format!("{stress}{ignored}")) == of(stress));
    let with = of(KEY);
    assert!(with.0 != without.0 && with.1.contains("corrected"));
    assert_eq!(case_from(&with.1).tree.content_hash(), with.0);
    assert!(
        run(&format!("{lines}{ignored}"), false) == run(lines, false),
        "B1: the bits of the run"
    );
}

// ---- F: a fan passage ----

const FAN: &str = include_str!("../../../cases/axial_fan_sector/axial_fan_sector.toml");
const FAN_SPEED: f64 = 20.0;

/// The velocity of `u` in a frame in which the fan turns at `speed`, every boundary value fixed.
fn seen_from(g: &FvGeometry, u: &VectorField, speed: f64) -> VectorField {
    let turn = |x: Vec3| vec3::cross([0.0, 0.0, speed], x);
    let ub = u.boundary_values(g);
    let mut out = VectorField::uniform("u", g, vec3::ZERO);
    for ((o, v), x) in out.values.iter_mut().zip(&u.values).zip(g.mesh.cell_centres()) {
        *o = vec3::add(*v, turn(*x));
    }
    for p in g.mesh.patches() {
        let at = |f: usize| vec3::add(ub[f - g.n_internal], turn(g.mesh.face_centres()[f]));
        out.set_bc(
            g,
            &p.name,
            Box::new(FixedValue(Profile::PerFace(p.faces().map(at).collect()))),
        )
        .unwrap();
    }
    out
}

#[test]
#[ignore = "record: the fan passage of cases/axial_fan_sector, three steady runs (ADR 1583 F)"]
fn f_the_fan_passage_record() {
    for (correctors, offset, ends) in [(0, false, [1500, 0]), (0, true, [1500, 0]), (1, false, [1000, 500])] {
        let corrector = "non_orthogonal_correctors = 1\nsimplec_non_orthogonal_compensation = true\n";
        let keys = format!(
            "[solver]\n{}{}",
            if correctors == 1 { corrector } else { "" },
            if offset { KEY } else { "" }
        );
        let mut s = Simulation::new(&case_from(&FAN.replace("[solver]\n", &keys))).unwrap_or_else(|e| panic!("{e:?}"));
        for more in ends.into_iter().filter(|n| *n > 0) {
            let n = s.run(more);
            assert!(s.failure().is_none(), "{:?}", s.failure());
            fan_loads(
                &s,
                &format!("{correctors} correctors, momentum with the option {offset}, {n} more iterations"),
            );
        }
    }
}

/// The loads of the fan's walls from the solved flow `s`, and check F1.
fn fan_loads(s: &Simulation, what: &str) {
    let nu = 0.02;
    let (g, pf) = (&s.geom, s.pressure_face_values());
    println!("F: {what}");
    let load = |u: &VectorField, patch: &str, corrected: bool| -> [Vec3; 2] {
        let (f, m) = if corrected {
            wall_force_and_moment_offset(g, patch, u, &pf, nu, None, 1.0, [0.0; 3], false)
        } else {
            wall_force_and_moment(g, patch, u, &pf, nu, 1.0, [0.0; 3])
        }
        .unwrap();
        [f.total(), m]
    };
    let [frame, laboratory] = [0.0, FAN_SPEED].map(|w| seen_from(g, s.velocity(), w));
    for patch in ["blade", "hub", "shroud"] {
        let show = |what: &str, [f, m]: [Vec3; 2]| {
            println!("F {patch}, {what}: torque {:.6e}, axial force {:.6e}", m[2], f[2])
        };
        show("frame, old", load(s.velocity(), patch, false));
        show("frame, corrected", load(s.velocity(), patch, true));
        show("laboratory, old", load(&laboratory, patch, false));
        show("laboratory, corrected", load(&laboratory, patch, true));
        let (a, b) = (load(&laboratory, patch, true), load(&frame, patch, true));
        let gap = (0..2)
            .map(|i| vec3::norm(vec3::sub(a[i], b[i])) / vec3::norm(b[i]))
            .fold(0.0, f64::max);
        println!("F1 {patch}: {gap:.3e}");
        assert!(gap <= 1e-8, "F1 {patch}: {gap:e}");
    }
}
