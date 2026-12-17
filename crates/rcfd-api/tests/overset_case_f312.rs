//! ADR 1163, F-312: an overset component in the case tree (`[mesh.overset]` on `mesh.generator = "box_2d"`). Checks K0
//! (the keys, the defaults and the composite), L1 with the negative control N1 (the tree's run against the library loop
//! of F-134, ADR 0219, bit for bit), M1 with the set-up check X1 (the mass of every step) and E1, E2 (refusals). The
//! limits are those registered in ADR 1163 before this code ran; each test prints its numbers and then asserts its rows.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::overset::{MassMode, OversetCoupling, OversetSolver};
use rcfd_fv::FvGeometry;
use rcfd_mesh::gen::{box_2d, cylinder_ogrid, Grading};
use rcfd_mesh::motion::{moved_mesh, Pose};
use rcfd_mesh::overset::{compose, Overset, OversetSpec};
use std::sync::Arc;

/// Step of OV.
const DT: f64 = 0.005;
/// Steps of every run.
const STEPS: usize = 20;

/// OV of ADR 1163.
const OV: &str = r#"[mesh]
generator = "box_2d"
nx = 80
ny = 40
lx = 4.0
ly = 2.0

[mesh.overset]
n_theta = 48
n_r = 14
r_in = 0.25
r_out = 0.6
hole_radius = 0.4
centre = [1.5, 1.0, 0.0]
velocity = [0.5, 0.0, 0.0]
angular_velocity = 1.0

[physics]
nu = 0.01

[initial]
velocity = [1.0, 0.0, 0.0]

[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]

[boundaries.ymin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]

[boundaries.ymax]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]

[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0

[boundaries.c_cylinder]
velocity = "fixed"

[boundaries.c_farfield]
velocity = "zero_gradient"

[solver]
algorithm = "piso"
convection = "central"
momentum_rel_tol = 1e-12
pressure_rel_tol = 1e-12
pressure_abs_tol = 1e-15
momentum_max_iter = 3000
pressure_max_iter = 3000
dt = 0.005
end_time = 1.0
"#;

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:?}"))
}

/// The pose of D1 with OV's motion and the angular velocity `omega`, written here.
fn pose(t: f64, omega: f64) -> Pose {
    let (c, v) = ([1.5, 1.0, 0.0], [0.5, 0.0, 0.0]);
    Pose {
        origin: [0.0; 3],
        axis: [0.0, 0.0, 1.0],
        angle: omega * t,
        translation: [c[0] + v[0] * t, c[1] + v[1] * t, c[2] + v[2] * t],
    }
}

/// LIB of ADR 1163 (LIBN with `omega = 0`): the library's overset loop of OV, from the fields and settings of the
/// unstepped tree solver of `sim`, `STEPS` steps.
fn library(sim: &Simulation, omega: f64) -> OversetSolver {
    let s0 = sim.pimple_solver().expect("a transient solver");
    let bg = box_2d(80, 40, 4.0, 2.0, false, false).unwrap();
    let comp = cylinder_ogrid(48, 14, 0.25, 0.6, Grading::Uniform, 4.0 / 80.0).unwrap();
    let composite = compose(&bg, &comp, "c_").unwrap();
    let spec = OversetSpec {
        outer_patches: vec!["c_farfield".into()],
        hole: Arc::new(|x: [f64; 3]| x[0] * x[0] + x[1] * x[1] < 0.4 * 0.4),
    };
    let ov = Overset::new(composite, spec).unwrap();
    let p0 = pose(0.0, omega);
    let mesh = moved_mesh(&ov.composite.mesh, ov.composite.points_at(&p0)).unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut lib = OversetSolver::new(
        geom,
        s0.u.clone(),
        s0.p.clone(),
        s0.settings.clone(),
        MassMode::Conservative,
        Some(OversetCoupling { overset: ov, pose: p0 }),
    )
    .unwrap();
    let walls = vec!["c_cylinder".to_string()];
    for _ in 0..STEPS {
        let t = lib.time + DT;
        lib.step(DT, pose(t, omega), &walls).unwrap();
    }
    lib
}

/// OV in the tree, `STEPS` steps.
fn run_tree(sim: &mut Simulation) {
    for _ in 0..STEPS {
        sim.step();
        assert!(sim.failure().is_none(), "{:?}", sim.failure());
    }
}

fn series(sim: &Simulation, name: &str) -> Vec<f64> {
    sim.monitors
        .get(name)
        .unwrap_or_else(|| panic!("no monitor {name}"))
        .y
        .clone()
}

/// The number of values whose bits differ.
fn differ(a: &[f64], b: &[f64]) -> usize {
    if a.len() != b.len() {
        return usize::MAX;
    }
    a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits()).count()
}

fn flat(v: &[[f64; 3]]) -> Vec<f64> {
    v.iter().flatten().copied().collect()
}

#[test]
fn l1_the_tree_run_equals_the_library_loop_bit_for_bit() {
    let mut sim = Simulation::new(&case(OV)).unwrap_or_else(|d| panic!("{d:?}"));
    let lib = library(&sim, 1.0);
    let libn = library(&sim, 0.0);
    run_tree(&mut sim);
    let s = sim.pimple_solver().unwrap();
    let du = differ(&flat(&s.u.values), &flat(&lib.u.values));
    let dp = differ(&s.p.values, &lib.p.values);
    let dphi = differ(&s.phi, &lib.phi);
    let dt = usize::from(s.time.to_bits() != lib.time.to_bits());
    let dx = differ(&flat(s.geom.mesh.points()), &flat(lib.geom.mesh.points()));
    let ddelta = differ(
        &series(&sim, "overset_delta"),
        &lib.history.iter().map(|i| i.delta).collect::<Vec<_>>(),
    );
    let ok = du == 0 && dp == 0 && dphi == 0 && dt == 0 && dx == 0 && ddelta == 0;
    println!(
        "L1: {} cells, {} faces, time {} against {}; values whose bits differ: u {du}, p {dp}, phi {dphi}, time {dt}, points {dx}, delta of the {} steps {ddelta} (limit 0 each): {}",
        s.u.values.len(),
        s.phi.len(),
        s.time,
        lib.time,
        lib.history.len(),
        verdict(ok)
    );
    let n1 =
        s.u.values
            .iter()
            .zip(&libn.u.values)
            .flat_map(|(a, b)| (0..3).map(move |d| (a[d] - b[d]).abs()))
            .fold(0.0, f64::max);
    let ok_n1 = n1 >= 1e-6;
    println!(
        "N1: LIBN (no rotation) against the tree: max |u_tree - u_libn| / (1 m/s) {n1:.4e} (limit >= 1e-6): {}",
        verdict(ok_n1)
    );
    assert!(ok, "L1");
    assert!(ok_n1, "N1");
}

#[test]
fn m1_mass_of_every_step() {
    let mut sim = Simulation::new(&case(OV)).unwrap_or_else(|d| panic!("{d:?}"));
    let mut cont: f64 = 0.0;
    let mut bal: f64 = 0.0;
    for _ in 0..STEPS {
        sim.step();
        assert!(sim.failure().is_none(), "{:?}", sim.failure());
        let s = sim.pimple_solver().unwrap();
        cont = cont.max(s.history.last().unwrap().continuity);
        let q: f64 = ["xmin", "xmax", "ymin", "ymax"]
            .iter()
            .map(|n| s.geom.mesh.patch(n).unwrap().faces().map(|f| s.phi[f]).sum::<f64>())
            .sum();
        bal = bal.max(q.abs() / (1.0 * 2.0 * 0.05));
    }
    let ok_m = cont <= 1e-9 && bal <= 1e-9;
    println!(
        "M1: largest continuity {cont:.4e}, largest |Q_xmin + Q_xmax + Q_ymin + Q_ymax| / (U ly dz) {bal:.4e} over {STEPS} steps (limit <= 1e-9 each): {}",
        verdict(ok_m)
    );
    let holes = series(&sim, "overset_holes");
    let fringes = series(&sim, "overset_fringes");
    let changed: f64 = series(&sim, "overset_changed").iter().sum();
    let unconv = series(&sim, "overset_unconverged");
    let ok_x = holes.len() == STEPS
        && holes.iter().all(|&h| h >= 1.0)
        && fringes.iter().all(|&f| f >= 49.0)
        && changed >= 1.0
        && unconv.iter().all(|&u| u == 0.0);
    println!(
        "X1: holes {:?}..{:?}, fringes {:?}..{:?}, kind changes over the run {changed}, unconverged solves {:?} (limits >= 1, >= 49, sum >= 1, 0): {}",
        holes.iter().cloned().fold(f64::INFINITY, f64::min),
        holes.iter().cloned().fold(0.0, f64::max),
        fringes.iter().cloned().fold(f64::INFINITY, f64::min),
        fringes.iter().cloned().fold(0.0, f64::max),
        unconv.iter().cloned().fold(0.0, f64::max),
        verdict(ok_x)
    );
    assert!(ok_m, "M1");
    assert!(ok_x, "X1");
}

#[test]
fn k0_keys_defaults_and_the_composite() {
    let mut rows: Vec<(String, bool)> = Vec::new();
    // (i) a case without the table
    let start = OV.find("[mesh.overset]").unwrap();
    let end = OV.find("[physics]").unwrap();
    let without = format!("{}{}", &OV[..start], &OV[end..]);
    let c = case(&without);
    let data = c.tree.to_json();
    rows.push((
        "no /mesh/overset in the data of a case without the table".into(),
        data.pointer("/mesh/overset").is_none(),
    ));
    rows.push(("no overset in its to_toml".into(), !c.to_toml().contains("overset")));
    // (ii) the table written empty reads the defaults of D1
    let empty = format!("{}[mesh.overset]\n\n{}", &OV[..start], &OV[end..]);
    let c = case(&empty);
    let f = |p: &str| c.tree.get(p).ok().and_then(|v| v.as_f64());
    let i = |p: &str| c.tree.get(p).ok().and_then(|v| v.as_i64());
    let defaults = i("mesh.overset.n_theta") == Some(64)
        && i("mesh.overset.n_r") == Some(16)
        && f("mesh.overset.r_in") == Some(0.5)
        && f("mesh.overset.r_out") == Some(1.0)
        && f("mesh.overset.grading") == Some(1.0)
        && f("mesh.overset.hole_radius") == Some(0.75)
        && f("mesh.overset.angular_velocity") == Some(0.0);
    let zero_vec = |p: &str| {
        c.tree
            .get(p)
            .ok()
            .and_then(|v| v.as_array().cloned())
            .is_some_and(|a| a.is_empty() || a.iter().all(|x| x.as_f64() == Some(0.0)))
    };
    rows.push((
        "the empty table reads the defaults of D1".into(),
        defaults && zero_vec("mesh.overset.centre") && zero_vec("mesh.overset.velocity"),
    ));
    // (iii) an unknown key is a located parse error
    let unknown = OV.replace("n_theta = 48", "n_theta = 48\nn_thetaa = 3");
    let e = Case::parse_toml(&unknown).err().unwrap_or_default();
    println!("K0 unknown key: {e:?}");
    rows.push((
        "an unknown key in the table is a located parse error".into(),
        e.iter().any(|d| d.path.contains("mesh.overset")),
    ));
    // (iv) the composite of OV
    let sim = Simulation::new(&case(OV)).unwrap_or_else(|d| panic!("{d:?}"));
    let m = &sim.pimple_solver().unwrap().geom.mesh;
    let names: Vec<&str> = m.patches().iter().map(|p| p.name.as_str()).collect();
    println!("K0 composite: {} cells, patches {names:?}", m.n_cells());
    rows.push((
        "OV's mesh: 3200 + 672 cells, the component patches after the background's".into(),
        m.n_cells() == 3200 + 672
            && names.ends_with(&["c_cylinder", "c_farfield", "c_frontAndBack"])
            && names[..names.len() - 3].iter().all(|n| !n.starts_with("c_")),
    ));
    let n = rows.iter().filter(|r| r.1).count();
    for (what, ok) in &rows {
        println!("K0 {what}: {}", if *ok { "as stated" } else { "NOT AS STATED" });
    }
    println!("K0: {n} of {} as stated: {}", rows.len(), verdict(n == rows.len()));
    assert_eq!(n, rows.len(), "K0");
}

#[test]
#[ignore = "ADR 1163 amendment 1: defective set-up record, refused at Case::parse_toml"]
fn e1_refusals() {
    let variants: [(&str, String, &str); 7] = [
        (
            "bdf2",
            OV.replace("algorithm = \"piso\"", "algorithm = \"piso\"\ntime_scheme = \"bdf2\""),
            "solver.time_scheme",
        ),
        (
            "box_3d",
            OV.replace("generator = \"box_2d\"", "generator = \"box_3d\""),
            "mesh.generator",
        ),
        (
            "periodic_x",
            OV.replace("ly = 2.0", "ly = 2.0\nperiodic_x = true"),
            "mesh.periodic_x",
        ),
        (
            "k_epsilon",
            format!("{OV}\n[turbulence]\nmodel = \"k_epsilon\"\n"),
            "turbulence.model",
        ),
        (
            "hole_radius 0.7",
            OV.replace("hole_radius = 0.4", "hole_radius = 0.7"),
            "mesh.overset.hole_radius",
        ),
        (
            "moving_wall on c_cylinder",
            OV.replace(
                "[boundaries.c_cylinder]\nvelocity = \"fixed\"",
                "[boundaries.c_cylinder]\nvelocity = \"moving_wall\"",
            ),
            "boundaries.c_cylinder.velocity",
        ),
        (
            "[mesh.sliding]",
            OV.replace("[physics]", "[mesh.sliding]\nangular_velocity = 0.0\n\n[physics]"),
            "mesh.sliding",
        ),
    ];
    let mut n = 0;
    for (what, text, path) in &variants {
        assert_ne!(text, OV, "{what}: the variant did not change the text");
        let got = Simulation::new(&case(text));
        let paths: Vec<String> = match &got {
            Ok(_) => Vec::new(),
            Err(d) => d.iter().map(|x| format!("{}: {}", x.path, x.message)).collect(),
        };
        let ok = got.as_ref().err().is_some_and(|d| d.iter().any(|x| x.path == *path));
        n += usize::from(ok);
        println!("E1 {what}: {paths:?}, expected a diagnostic at {path}: {}", verdict(ok));
    }
    let sim = Simulation::new(&case(OV)).unwrap_or_else(|d| panic!("{d:?}"));
    let e2 = !sim.supports_restart();
    println!("E2: OV supports_restart() {} (limit false): {}", !e2, verdict(e2));
    println!(
        "E1: {n} of {} refused at their path: {}",
        variants.len(),
        verdict(n == variants.len())
    );
    assert_eq!(n, variants.len(), "E1");
    assert!(e2, "E2");
}

/// E1 and E2 as corrected by ADR 1163 amendment 1: a variant is refused when `Case::parse_toml` or, if that succeeds,
/// `Simulation::new` returns a diagnostic at the registered path.
#[test]
fn e1_refusals_amended() {
    let variants: [(&str, String, &str); 7] = [
        (
            "bdf2",
            OV.replace("algorithm = \"piso\"", "algorithm = \"piso\"\ntime_scheme = \"bdf2\""),
            "solver.time_scheme",
        ),
        (
            "box_3d",
            OV.replace("generator = \"box_2d\"", "generator = \"box_3d\""),
            "mesh.generator",
        ),
        (
            "periodic_x",
            OV.replace("ly = 2.0", "ly = 2.0\nperiodic_x = true"),
            "mesh.periodic_x",
        ),
        (
            "k_epsilon",
            format!("{OV}\n[turbulence]\nmodel = \"k_epsilon\"\n"),
            "turbulence.model",
        ),
        (
            "hole_radius 0.7",
            OV.replace("hole_radius = 0.4", "hole_radius = 0.7"),
            "mesh.overset.hole_radius",
        ),
        (
            "moving_wall on c_cylinder",
            OV.replace(
                "[boundaries.c_cylinder]\nvelocity = \"fixed\"",
                "[boundaries.c_cylinder]\nvelocity = \"moving_wall\"",
            ),
            "boundaries.c_cylinder.velocity",
        ),
        (
            "[mesh.sliding]",
            OV.replace("[physics]", "[mesh.sliding]\nangular_velocity = 0.0\n\n[physics]"),
            "mesh.sliding",
        ),
    ];
    let mut n = 0;
    for (what, text, path) in &variants {
        assert_ne!(text, OV, "{what}: the variant did not change the text");
        let (step, got) = match Case::parse_toml(text) {
            Err(d) => ("Case::parse_toml", d),
            Ok(c) => match Simulation::new(&c) {
                Err(d) => ("Simulation::new", d),
                Ok(_) => ("nothing", Vec::new()),
            },
        };
        let paths: Vec<String> = got.iter().map(|x| format!("{}: {}", x.path, x.message)).collect();
        let ok = got.iter().any(|x| x.path == *path);
        n += usize::from(ok);
        println!(
            "E1 {what}: refused by {step}: {paths:?}, expected a diagnostic at {path}: {}",
            verdict(ok)
        );
    }
    let sim = Simulation::new(&case(OV)).unwrap_or_else(|d| panic!("{d:?}"));
    let e2 = !sim.supports_restart();
    println!("E2: OV supports_restart() {} (limit false): {}", !e2, verdict(e2));
    println!(
        "E1: {n} of {} refused at their path: {}",
        variants.len(),
        verdict(n == variants.len())
    );
    assert_eq!(n, variants.len(), "E1");
    assert!(e2, "E2");
}
