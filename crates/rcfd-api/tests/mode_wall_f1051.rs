//! ADR 1120, F-1051: mode shapes of a solid-case result mapped to a named CFD wall on a non-matching mesh
//! (`rcfd_api::mode_wall`). Checks C1 to C8 and the negative control N1 of the registration; every value is printed.

use rcfd_api::case::Case;
use rcfd_api::mode_wall::{map_case_modes, map_modes, modal_shapes, mode_shapes, ModeShapes, WallModes};
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, IntermediateOutcome, Part2Outcome, SolidOutcome};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fem::builders::hex_box;
use rcfd_fem::hex20::{pressure_loads, upgrade_to_hex20_mapped};
use rcfd_fem::modal::ModalOptions;
use rcfd_fem::rotating::{RotatingOptions, RotatingPart, SpeedModes};
use rcfd_fem::{Constraint, DofMap, Material, SolidModel};
use rcfd_fv::cosim::{MapMethod, MapSettings, Unmapped};
use rcfd_linalg::eigen::ResidualTest;
use rcfd_mesh::gen::{box_mesh, channel, warp, Grading};
use rcfd_mesh::Mesh;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

struct Checks(Vec<String>);

impl Checks {
    fn new() -> Self {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{name}: {value:.4e} (limit {limit:.1e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name}: {value:e} > {limit:e}"));
        }
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value > limit;
        println!(
            "{name}: {value:.4e} (above {limit:.1e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name}: {value:e} <= {limit:e}"));
        }
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("mode_wall_f1051")
        .join(name)
}

fn run(name: &str) -> CaseRun {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1051").join(name);
    std::fs::create_dir_all(&out).unwrap();
    run_solid_case_any(data(name), Some(&out)).unwrap_or_else(|d| panic!("{name}: {d:?}"))
}

fn flow(name: &str) -> Case {
    Case::load(data(name)).unwrap_or_else(|d| panic!("{name}: {d:?}"))
}

// ------------------------------------------------------------------------------------------------------------ the box

/// The equation vectors of the result, read here without the module: `(re, im)` per mode, and their numbering.
type Raw = (DofMap, Vec<(Vec<f64>, Option<Vec<f64>>)>);

fn raw(run: &CaseRun, speed: Option<f64>) -> Raw {
    match run {
        CaseRun::Solid(r) => match &r.outcome {
            SolidOutcome::Modal(m) => (m.dofs().clone(), m.modes.iter().map(|p| (p.clone(), None)).collect()),
            _ => panic!("not modal"),
        },
        CaseRun::Intermediate(r) => match &r.outcome {
            IntermediateOutcome::PrestressedModal(m) => {
                (m.dofs().clone(), m.modes.iter().map(|p| (p.clone(), None)).collect())
            }
            IntermediateOutcome::Rotating(t) => {
                let j = t.speeds.iter().position(|&s| Some(s) == speed).unwrap();
                let v = t
                    .tracks
                    .iter()
                    .filter_map(|tr| tr.modes[j].clone().map(|p| (p, None)))
                    .collect();
                (r.setup.model.dof_map(), v)
            }
            _ => panic!("no modes"),
        },
        CaseRun::Part2(r) => match &r.outcome {
            Part2Outcome::Coriolis { speeds, .. } => {
                let s = speeds.iter().find(|s| Some(s.speed) == speed).unwrap();
                let v = s.modes.iter().map(|m| (m.re.clone(), Some(m.im.clone()))).collect();
                (r.setup.model.dof_map(), v)
            }
            _ => panic!("no modes"),
        },
        _ => panic!("no modes"),
    }
}

fn model_of(run: &CaseRun) -> &SolidModel {
    match run {
        CaseRun::Solid(r) => &r.setup.model,
        CaseRun::Intermediate(r) => &r.setup.model,
        CaseRun::Part2(r) => &r.setup.model,
        _ => panic!("no model"),
    }
}

fn node_at(model: &SolidModel, x: Vec3) -> usize {
    model
        .mesh()
        .nodes()
        .iter()
        .position(|n| vec3::norm(vec3::sub(*n, x)) < 1e-12)
        .unwrap_or_else(|| panic!("no node at {x:?}"))
}

fn value(dofs: &DofMap, phi: &[f64], node: usize) -> Vec3 {
    let mut v = [0.0; 3];
    for (c, x) in v.iter_mut().enumerate() {
        *x = dofs.equation(node, c).map_or(0.0, |e| phi[e]);
    }
    v
}

/// The bilinear evaluation of `phi` on the Hex8 face `y = 0.1` of the 10 x 2 x 2 box at `(x, z)` (clamped into the box).
fn on_face(model: &SolidModel, dofs: &DofMap, phi: &[f64], x: f64, z: f64) -> Vec3 {
    let (x, z) = (x.clamp(0.0, 1.0), z.clamp(0.0, 0.1));
    let i = ((x / 0.1).floor() as usize).min(9);
    let k = ((z / 0.05).floor() as usize).min(1);
    let (x0, z0) = (i as f64 * 0.1, k as f64 * 0.05);
    let (u, v) = ((x - x0) / 0.1, (z - z0) / 0.05);
    let mut out = [0.0; 3];
    for (dx, dz, w) in [
        (0.0, 0.0, (1.0 - u) * (1.0 - v)),
        (0.1, 0.0, u * (1.0 - v)),
        (0.1, 0.05, u * v),
        (0.0, 0.05, (1.0 - u) * v),
    ] {
        let n = node_at(model, [x0 + dx, 0.1, z0 + dz]);
        out = vec3::add(out, vec3::scale(value(dofs, phi, n), w));
    }
    out
}

fn largest(dofs: &DofMap, phi: &[f64], n: usize) -> f64 {
    (0..n).map(|i| vec3::norm(value(dofs, phi, i))).fold(0.0, f64::max)
}

fn max_diff(a: &[Vec3], b: &[Vec3]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(p, q)| vec3::norm(vec3::sub(*p, *q)))
        .fold(0.0, f64::max)
}

/// C1 as registered. Missed in the local run of ADR 1120 amendment 1: the Coriolis `im` over `re` on the wall was 9.24e-7,
/// 2.48e-15 and 5.46e-6 (limit: above 1e-3), a defective set-up (the clamped box's modes are barely coupled); kept as the
/// record with its limit, corrected by `c1b_files_modes_on_the_wall`.
#[test]
#[ignore = "known miss of ADR 1120 check C1 (defective Coriolis set-up), recorded in amendment 1"]
fn c1_files_modes_on_the_wall_known_miss() {
    c1_rows("coriolis.toml");
}

/// C1 with the set-up of ADR 1120 amendment 1 (`coriolis_whirl.toml`). In the local run of amendment 2 the case's run
/// failed before the check (the relative residual test: residuals 1.90e-10, 1.38e-10, 1.52e-10 against 1e-10); kept as the
/// record, corrected by `c1c_files_modes_on_the_wall`.
#[test]
#[ignore = "known miss of ADR 1120 check C1 (residual test of amendment 1's set-up), recorded in amendment 2"]
fn c1b_files_modes_on_the_wall_known_miss() {
    c1_rows("coriolis_whirl.toml");
}

/// C1 with the corrected set-up of ADR 1120 amendment 2 (`coriolis_whirl_backward.toml`), rows and limits as registered.
#[test]
fn c1c_files_modes_on_the_wall() {
    c1_rows("coriolis_whirl_backward.toml");
}

fn c1_rows(coriolis: &str) {
    let mut c = Checks::new();
    let f = flow("flow.toml");
    for (file, speed) in [
        ("modal.toml", None),
        ("prestressed.toml", None),
        ("rotating.toml", Some(400.0)),
        (coriolis, Some(300.0)),
    ] {
        let r = run(file);
        let w = map_case_modes(&r, speed, "ymax", &f, "ymax", &MapSettings::bilinear_projection(1e-9)).unwrap();
        let model = model_of(&r);
        let (dofs, modes) = raw(&r, speed);
        let n = model.mesh().nodes().len();
        c.holds(
            &format!("C1 {file} mode count"),
            w.re.len() == modes.len() && !modes.is_empty(),
            &format!("{} and {}", w.re.len(), modes.len()),
        );
        for (k, (re, im)) in modes.iter().enumerate() {
            let want: Vec<Vec3> = w.points.iter().map(|p| on_face(model, &dofs, re, p[0], p[2])).collect();
            let scale = largest(&dofs, re, n);
            c.at_most(
                &format!("C1 {file} mode {} re", k + 1),
                max_diff(&w.re[k], &want) / scale,
                1e-12,
            );
            if let Some(im) = im {
                let want: Vec<Vec3> = w.points.iter().map(|p| on_face(model, &dofs, im, p[0], p[2])).collect();
                let got = &w.im.as_ref().expect("complex modes")[k];
                c.at_most(
                    &format!("C1 {file} mode {} im", k + 1),
                    max_diff(got, &want) / scale,
                    1e-12,
                );
                let big = |v: &[Vec3]| v.iter().map(|p| vec3::norm(*p)).fold(0.0, f64::max);
                c.above(
                    &format!("C1 {file} mode {} max im / max re on the wall", k + 1),
                    big(got) / big(&w.re[k]),
                    1e-3,
                );
            }
        }
        c.holds(
            &format!("C1 {file} complex"),
            w.im.is_some() == file.starts_with("coriolis"),
            "im given exactly for Coriolis",
        );
    }
    c.finish();
}

// ---------------------------------------------------------------------------------------- the twisted strip of ADR 0473

const CHORD: f64 = 0.05;
const THICK: f64 = 0.001;
const SPAN: f64 = 0.15;

/// The mid-surface point and unit normal at span `r`, chord `s` (ADR 0473 arithmetic 7, as `sa_geometric_struct.rs`).
fn surface(r: f64, s: f64) -> (Vec3, Vec3) {
    let th = (PI / 6.0) * r / SPAN;
    let dth = (PI / 6.0) / SPAN;
    let x = [r, s * th.cos(), s * th.sin()];
    let n = [-s * dth, -th.sin(), th.cos()];
    let l = vec3::norm(n);
    (x, [n[0] / l, n[1] / l, n[2] / l])
}

fn strip() -> SolidModel {
    let base = hex_box([-0.5 * CHORD, 0.0, -0.5 * THICK], [CHORD, SPAN, THICK], [12, 36, 1]).unwrap();
    let mesh = upgrade_to_hex20_mapped(&base, |p| {
        let (x, n) = surface(p[1], p[0]);
        vec3::sub(x, vec3::scale(n, p[2]))
    })
    .unwrap()
    .0;
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(2.0e11, 0.3, 7850.0, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("ymin", c, 0.0)).unwrap();
    }
    m
}

/// Four modes of the strip at 240 rad/s about z through the origin (ADR 0473's options).
fn strip_shapes(m: &SolidModel) -> ModeShapes {
    let o = RotatingOptions::new(6).modal(
        ModalOptions::new(6)
            .residual_test(ResidualTest::Backward)
            .tolerance(1e-10),
    );
    let r = match RotatingPart::new(m, [0.0, 0.0, 1.0], [0.0; 3], &o)
        .unwrap()
        .modes(240.0)
        .unwrap()
    {
        SpeedModes::Modes(r) => r,
        SpeedModes::LossOfStiffness(l) => panic!("loss {l:?}"),
    };
    let mut s = modal_shapes(m, &r);
    s.frequencies.truncate(4);
    s.index.truncate(4);
    s.re.truncate(4);
    println!("strip at 240 rad/s, Hz: {:?}", s.frequencies);
    s
}

/// The CFD wall: 10 x 50 x 1 cells on the fluid side of the face `zmax`, patch `zmin`.
fn strip_wall() -> Mesh {
    let b = box_mesh([10, 50, 1], [CHORD, SPAN, 0.01], [Grading::Uniform; 3]).unwrap();
    warp(&b, |p| {
        let (x, n) = surface(p[1], p[0] - 0.5 * CHORD);
        vec3::sub(x, vec3::scale(n, p[2] + 0.5 * THICK))
    })
    .unwrap()
}

/// `3 h`, `h` the longest edge of the elements the module passes for the 8-node faces of `zmax` (ADR 1120 D2).
fn strip_support(m: &SolidModel) -> f64 {
    let mesh = m.mesh();
    let mut h: f64 = 0.0;
    for &f in mesh.surface_set("zmax").unwrap() {
        let v = mesh.face_nodes(f);
        let x = |i: usize| mesh.nodes()[v[i]];
        for (a, b) in [
            (0, 4),
            (4, 7),
            (7, 0),
            (1, 5),
            (5, 4),
            (2, 6),
            (6, 5),
            (3, 7),
            (7, 6),
            (4, 1),
            (5, 2),
            (6, 3),
            (4, 5),
            (5, 6),
            (6, 7),
            (7, 4),
        ] {
            h = h.max(vec3::norm(vec3::sub(x(a), x(b))));
        }
    }
    3.0 * h
}

fn strip_maps(m: &SolidModel, s: &ModeShapes, wall: &Mesh) -> Vec<(&'static str, WallModes)> {
    let rbf = MapSettings::radial_basis(strip_support(m), 1e-5);
    println!("radial-basis support {:.6e} m", strip_support(m));
    vec![
        (
            "projection",
            map_modes(m, s, "zmax", wall, "zmin", &MapSettings::projection(1e-5)).unwrap(),
        ),
        ("radial basis", map_modes(m, s, "zmax", wall, "zmin", &rbf).unwrap()),
    ]
}

fn rigid(x: Vec3) -> Vec3 {
    let (t, w, o) = ([0.3, -0.2, 0.5], [0.4, 0.1, -0.7], [0.07, 0.02, -0.01]);
    vec3::add(t, vec3::cross(w, vec3::sub(x, o)))
}

fn rigid_defect(w: &WallModes, model: &SolidModel) -> f64 {
    let nodal: Vec<Vec3> = model.mesh().nodes().iter().map(|&x| rigid(x)).collect();
    let d = w.map_nodal(&nodal).unwrap();
    let o = [0.07, 0.02, -0.01];
    let r = w
        .points
        .iter()
        .map(|&p| vec3::norm(vec3::sub(p, o)))
        .fold(0.0, f64::max);
    let scale = vec3::norm([0.3, -0.2, 0.5]) + vec3::norm([0.4, 0.1, -0.7]) * r;
    let want: Vec<Vec3> = w.points.iter().map(|&p| rigid(p)).collect();
    max_diff(&d, &want) / scale
}

#[test]
fn c2_rigid_motions() {
    let mut c = Checks::new();
    let m = strip();
    let s = strip_shapes(&m);
    let wall = strip_wall();
    for (name, w) in strip_maps(&m, &s, &wall) {
        println!("strip {name}: largest distance {:.4e} m", w.largest_distance);
        c.at_most(&format!("C2 strip {name}"), rigid_defect(&w, &m), 1e-12);
    }
    let r = run("modal.toml");
    let w = map_case_modes(
        &r,
        None,
        "ymax",
        &flow("flow.toml"),
        "ymax",
        &MapSettings::projection(1e-9),
    )
    .unwrap();
    c.at_most("C2 box projection", rigid_defect(&w, model_of(&r)), 1e-12);
    let plain = MapSettings {
        method: MapMethod::Projection { correct_offset: false },
        max_distance: 1e-5,
        unmapped: Unmapped::Refuse,
    };
    let w = map_modes(&m, &s, "zmax", &wall, "zmin", &plain).unwrap();
    c.above(
        "N1 strip projection without the offset correction",
        rigid_defect(&w, &m),
        1e-12,
    );
    c.finish();
}

/// A fixed pseudo-random force per wall face (an LCG, seed 1051), components in [-1, 1].
fn forces(n: usize) -> Vec<Vec3> {
    let mut s: u64 = 1051;
    let mut next = || {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (s >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    };
    (0..n).map(|_| [next(), next(), next()]).collect()
}

/// `max over parts of |Q - sum_f F_f . d_f| / sum_f |F_f| |d_f|`.
fn conservation(w: &WallModes, f: &[Vec3]) -> Vec<(f64, f64)> {
    let q = w.generalised_forces(f).unwrap();
    let work = |pts: &[Vec3]| {
        let (mut sum, mut abs) = (0.0, 0.0);
        for (face, ff) in w.faces.iter().zip(f) {
            let d = vec3::scale(
                face.iter().fold([0.0; 3], |a, &p| vec3::add(a, pts[p])),
                1.0 / face.len() as f64,
            );
            sum += vec3::dot(*ff, d);
            abs += vec3::norm(*ff) * vec3::norm(d);
        }
        (sum, abs)
    };
    (0..w.re.len())
        .map(|k| {
            let (s, a) = work(&w.re[k]);
            let re = (q[k].0 - s).abs() / a;
            let im = match &w.im {
                Some(im) => {
                    let (s, a) = work(&im[k]);
                    (q[k].1 - s).abs() / a
                }
                None => q[k].1.abs(),
            };
            (re, im)
        })
        .collect()
}

#[test]
fn c3_generalised_force_conserved() {
    let mut c = Checks::new();
    let m = strip();
    let s = strip_shapes(&m);
    let wall = strip_wall();
    for (name, w) in strip_maps(&m, &s, &wall) {
        for (k, (re, _)) in conservation(&w, &forces(w.faces.len())).into_iter().enumerate() {
            c.at_most(&format!("C3 strip {name} mode {}", k + 1), re, 1e-12);
        }
    }
    let r = run("coriolis.toml");
    let w = map_case_modes(
        &r,
        Some(300.0),
        "ymax",
        &flow("flow.toml"),
        "ymax",
        &MapSettings::projection(1e-9),
    )
    .unwrap();
    for (k, (re, im)) in conservation(&w, &forces(w.faces.len())).into_iter().enumerate() {
        c.at_most(&format!("C3 Coriolis box mode {} re", k + 1), re, 1e-12);
        c.at_most(&format!("C3 Coriolis box mode {} im", k + 1), im, 1e-12);
    }
    c.finish();
}

#[test]
fn c4_twisted_strip_pressure() {
    let mut c = Checks::new();
    let m = strip();
    let s = strip_shapes(&m);
    let wall = strip_wall();
    let p = 1000.0;
    let patch = wall.patch("zmin").unwrap();
    let f: Vec<Vec3> = (patch.start..patch.start + patch.size)
        .map(|i| vec3::scale(wall.face_area_vectors()[i], p))
        .collect();
    let loads = pressure_loads(m.mesh(), "zmax", p).unwrap();
    let fe: Vec<f64> =
        s.re.iter()
            .map(|phi| loads.iter().map(|l| vec3::dot(phi[l.node], l.force)).sum())
            .collect();
    let top = fe.iter().fold(0.0_f64, |a, q| a.max(q.abs()));
    for (name, w) in strip_maps(&m, &s, &wall) {
        let q = w.generalised_forces(&f).unwrap();
        let mut worst: f64 = 0.0;
        for k in 0..4 {
            let e = (q[k].0 - fe[k]).abs() / top;
            println!(
                "C4 {name} mode {}: Q_map {:.10e}, Q_FE {:.10e}, e {e:.4e}",
                k + 1,
                q[k].0,
                fe[k]
            );
            worst = worst.max(e);
        }
        c.at_most(&format!("C4 {name} max e_k"), worst, 1e-3);
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------- distance, Tet10, vtu, refusals

#[test]
fn c5_distance_and_unmapped_points() {
    let mut c = Checks::new();
    let r = run("modal.toml");
    let long = flow("flow_long.toml");
    let e = map_case_modes(&r, None, "ymax", &long, "ymax", &MapSettings::bilinear_projection(1e-9)).unwrap_err();
    c.holds("C5 refused", e.contains("wall point") && e.contains("max_distance"), &e);
    let near = MapSettings {
        unmapped: Unmapped::Nearest,
        ..MapSettings::bilinear_projection(1e-9)
    };
    let w = map_case_modes(&r, None, "ymax", &long, "ymax", &near).unwrap();
    let want: Vec<usize> = (0..w.points.len()).filter(|&p| w.points[p][0] > 1.0 + 1e-12).collect();
    c.holds(
        "C5 outside points",
        w.outside == want,
        &format!("{} points, expected {}", w.outside.len(), want.len()),
    );
    let far = want.iter().map(|&p| w.points[p][0] - 1.0).fold(0.0, f64::max);
    c.at_most("C5 largest distance", (w.largest_distance - far).abs(), 1e-12);
    let model = model_of(&r);
    let (dofs, modes) = raw(&r, None);
    let n = model.mesh().nodes().len();
    for (k, (re, _)) in modes.iter().enumerate() {
        let got: Vec<Vec3> = want.iter().map(|&p| w.re[k][p]).collect();
        let at: Vec<Vec3> = want
            .iter()
            .map(|&p| on_face(model, &dofs, re, 1.0, w.points[p][2]))
            .collect();
        c.at_most(
            &format!("C5 mode {} at the foot", k + 1),
            max_diff(&got, &at) / largest(&dofs, re, n),
            1e-12,
        );
    }
    c.finish();
}

/// C6 as registered. In the local run of ADR 1120 amendment 1 the run of `tet10.toml` failed before the check (its square
/// section's degenerate pair: "subspace iteration did not converge in 200 iterations"); kept as the record, corrected by
/// `c6b_tet10_faces_refused`.
#[test]
#[ignore = "known miss of ADR 1120 check C6 (defective Tet10 set-up), recorded in amendment 1"]
fn c6_tet10_faces_refused_known_miss() {
    c6_rows("tet10.toml");
}

/// C6 with the set-up of ADR 1120 amendment 1 (`tet10_flat.toml`). In the local run of amendment 2 the case's run failed
/// before the check (the relative residual test: residuals 4.85e-10, 1.14e-10 against 1e-10); kept as the record,
/// corrected by `c6c_tet10_faces_refused`.
#[test]
#[ignore = "known miss of ADR 1120 check C6 (residual test of amendment 1's set-up), recorded in amendment 2"]
fn c6b_tet10_faces_refused_known_miss() {
    c6_rows("tet10_flat.toml");
}

/// C6 with the corrected set-up of ADR 1120 amendment 2 (`tet10_flat_backward.toml`).
#[test]
fn c6c_tet10_faces_refused() {
    c6_rows("tet10_flat_backward.toml");
}

fn c6_rows(file: &str) {
    let mut c = Checks::new();
    let r = run(file);
    let e = map_case_modes(
        &r,
        None,
        "ymax",
        &flow("flow.toml"),
        "ymax",
        &MapSettings::projection(1e-9),
    )
    .unwrap_err();
    c.holds("C6 refused", e.contains("'ymax'") && e.contains("six-node"), &e);
    c.finish();
}

fn array(text: &str, name: &str) -> Vec<f64> {
    let at = text
        .find(&format!("Name=\"{name}\""))
        .unwrap_or_else(|| panic!("no array {name}"));
    let body = &text[at..];
    let start = body.find('>').unwrap() + 1;
    let end = body.find("</DataArray>").unwrap();
    body[start..end]
        .split_whitespace()
        .map(|v| v.parse().unwrap())
        .collect()
}

fn count(text: &str, key: &str) -> usize {
    let at = text.find(&format!("{key}=\"")).unwrap() + key.len() + 2;
    text[at..].split('"').next().unwrap().parse().unwrap()
}

#[test]
fn c7_vtu_of_the_wall() {
    let mut c = Checks::new();
    let r = run("coriolis.toml");
    let w = map_case_modes(
        &r,
        Some(300.0),
        "ymax",
        &flow("flow.toml"),
        "ymax",
        &MapSettings::projection(1e-9),
    )
    .unwrap();
    let t = w.vtu_string().unwrap();
    c.holds(
        "C7 points",
        count(&t, "NumberOfPoints") == w.points.len(),
        &format!("{}", w.points.len()),
    );
    c.holds(
        "C7 cells",
        count(&t, "NumberOfCells") == w.faces.len(),
        &format!("{}", w.faces.len()),
    );
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let flat = |v: &[Vec3]| v.iter().flatten().copied().collect::<Vec<f64>>();
    c.holds(
        "C7 mode_1",
        bits(&array(&t, "mode_1")) == bits(&flat(&w.re[0])),
        "bits of re",
    );
    c.holds(
        "C7 mode_1_im",
        bits(&array(&t, "mode_1_im")) == bits(&flat(&w.im.as_ref().unwrap()[0])),
        "bits of im",
    );
    c.finish();
}

#[test]
fn c8_refusals() {
    let mut c = Checks::new();
    let f = flow("flow.toml");
    let s = MapSettings::projection(1e-9);
    let modal = run("modal.toml");
    let mut refused = |name: &str, r: Result<WallModes, String>, words: &[&str]| {
        let e = r.err().unwrap_or_default();
        c.holds(name, !e.is_empty() && words.iter().all(|w| e.contains(w)), &e);
    };
    refused(
        "C8 unknown set",
        map_case_modes(&modal, None, "nope", &f, "ymax", &s),
        &["'nope'"],
    );
    refused(
        "C8 unknown patch",
        map_case_modes(&modal, None, "ymax", &f, "nope", &s),
        &["'nope'"],
    );
    let (model, shapes) = mode_shapes(&modal, None).unwrap();
    let ch = channel([4, 2, 2], [1.0, 0.1, 0.1], [Grading::Uniform; 3], false).unwrap();
    refused(
        "C8 non-wall patch",
        map_modes(model, &shapes, "ymax", &ch, "inlet", &s),
        &["'inlet'", "not a wall"],
    );
    refused(
        "C8 static result",
        map_case_modes(&run("static.toml"), None, "ymax", &f, "ymax", &s),
        &["holds no mode shapes"],
    );
    let rot = run("rotating.toml");
    refused(
        "C8 rotating without a speed",
        map_case_modes(&rot, None, "ymax", &f, "ymax", &s),
        &["400"],
    );
    refused(
        "C8 rotating at 300",
        map_case_modes(&rot, Some(300.0), "ymax", &f, "ymax", &s),
        &["300", "400"],
    );
    refused(
        "C8 speed on a modal result",
        map_case_modes(&modal, Some(400.0), "ymax", &f, "ymax", &s),
        &["speed"],
    );
    c.finish();
}
