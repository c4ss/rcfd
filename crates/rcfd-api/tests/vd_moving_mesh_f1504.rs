//! F-1504, ADR 1663: the variable-density solver on a moving mesh from a case file. Checks C1 to C3 (gas pushed together and let
//! out again in a closed cylinder of tetrahedra, read from a mesh file) and R1, R2 (what stays refused). Limits as registered
//! in the ADR before any code.

use rcfd_api::case::Case;
use rcfd_api::features::FeatureRegistry;
use rcfd_api::schema::case_schema;
use rcfd_api::sim::Simulation;
use rcfd_core::settings::SettingsTree;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::surface::cylinder;
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_post::integrals::volume_average;
use std::collections::BTreeMap;
use std::path::PathBuf;

const GAMMA: f64 = 1.4;
const LENGTH: f64 = 0.1;
const STROKE: f64 = 0.04;
const STEPS: usize = 100;

/// A mesh file that goes with its run.
struct MeshFile(PathBuf);

impl Drop for MeshFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// A closed cylinder of tetrahedra about z: patches `side`, `bottom` and `top`.
fn cylinder_file(name: &str) -> MeshFile {
    let mut surface = cylinder(0.05, LENGTH, 16, 5);
    for (tri, tag) in surface.tris.iter().zip(surface.tags.iter_mut()) {
        let at = |z: f64| tri.iter().all(|&q| (surface.points[q][2] - z).abs() < 1e-12);
        *tag = u32::from(at(-0.5 * LENGTH)) + 2 * u32::from(at(0.5 * LENGTH));
    }
    let options = TetOptions {
        size: Some(0.02),
        ..TetOptions::default()
    };
    let names = BTreeMap::from([(0, "side".into()), (1, "bottom".into()), (2, "top".into())]);
    let mesh = tetrahedralize(&surface, &options).unwrap().to_mesh(&names).unwrap();
    println!("{} cells", mesh.n_cells());
    let path = std::env::temp_dir().join(format!("rcfd-f1504-{}-{name}.rcfdmesh", std::process::id()));
    let file = NativeMesh {
        mesh: Some(mesh),
        ..NativeMesh::default()
    };
    write_file(&path, &file).unwrap();
    MeshFile(path)
}

/// The end `top` goes in by `STROKE` and out again in 0.1 s: at most 1.3 m/s, Mach 0.004. `extra` adds tables.
fn case_text(file: &MeshFile, mode: &str, extra: &str) -> String {
    format!(
        r#"
[mesh]
source = "file"
file = "{}"
[fluid]
density = "ideal_gas"
gas_constant = 287.0
gamma = {GAMMA}
mode = "{mode}"
reference_pressure = 1e5
inner_iterations = 100
inner_tolerance = 1e-9
[energy]
enabled = true
relax = 1.0
[initial]
temperature = 300.0
pressure = 1e5
[boundaries.side]
velocity = "symmetry"
[boundaries.bottom]
velocity = "fixed"
[boundaries.top]
velocity = "fixed"
[solver]
algorithm = "pimple"
time_scheme = "euler"
dt = {dt}
end_time = 0.1
alpha_u = 0.9
alpha_p = 1.0
convection = "upwind"
momentum_rel_tol = 1e-8
momentum_max_iter = 2000
pressure_rel_tol = 1e-8
pressure_max_iter = 20000
[dynamic_mesh]
enabled = true
deformation = "smoothing"
moving_patches = ["top"]
fixed_patches = ["bottom"]
displacement_expression_z = "-{half} [m] * (1 - cos(2 * 3.141592653589793 * t / 0.1 [s]))"
[reports.mass]
type = "volume_integral"
field = "rho"
{extra}
"#,
        file.0.display().to_string().replace('\\', "/"),
        dt = 0.1 / STEPS as f64,
        half = 0.5 * STROKE,
    )
}

fn report(sim: &Simulation, name: &str) -> f64 {
    let (_, value) = sim.report_values().into_iter().find(|(n, _)| n == name).unwrap();
    value.unwrap().value
}

/// The volume average of the absolute pressure, a field that a report cannot name.
fn pressure(sim: &Simulation) -> f64 {
    volume_average(&sim.geom, &sim.field("p_abs").unwrap())
}

fn squeeze(mode: &str) {
    let file = cylinder_file(mode);
    let case = Case::parse_toml(&case_text(&file, mode, "")).unwrap();
    let mut sim = Simulation::new(&case).unwrap();
    let (p0, mut mass) = (pressure(&sim), report(&sim, "mass"));
    let (mut worst, mut drift, mut peak) = (0.0f64, 0.0f64, 0.0);
    let mut n = 0;
    while !sim.is_done() {
        sim.step();
        n += 1;
        assert_eq!(sim.failure(), None, "step {n}");
        let t = n as f64 / STEPS as f64;
        let volume = 1.0 - 0.5 * STROKE / LENGTH * (1.0 - (2.0 * std::f64::consts::PI * t).cos());
        let ratio = pressure(&sim) / p0;
        worst = worst.max((ratio * volume.powf(GAMMA) - 1.0).abs());
        let m = report(&sim, "mass");
        drift = drift.max((m / mass - 1.0).abs());
        mass = m;
        if n == STEPS / 2 {
            peak = ratio;
        }
    }
    assert_eq!(n, STEPS, "{:?}", sim.stop_reason());
    let full = (1.0 - STROKE / LENGTH).powf(-GAMMA);
    println!(
        "{mode}: C1 p V^gamma off by {worst:.3e} (limit 2e-2); C2 mass per step {drift:.2e} (limit 1e-12); \
         C3 pressure ratio {peak:.4} for {full:.4} (limit 2e-2)"
    );
    assert!(worst <= 0.02, "{mode}: C1 {worst:e}");
    assert!(drift <= 1e-12, "{mode}: C2 {drift:e}");
    assert!((peak / full - 1.0).abs() <= 0.02, "{mode}: C3 {peak}");
}

#[test]
fn c_gas_pushed_together_in_a_closed_cylinder_compressible() {
    squeeze("compressible");
}

#[test]
fn c_gas_pushed_together_in_a_closed_cylinder_low_mach() {
    squeeze("low_mach");
}

#[test]
fn r1_what_stays_refused_says_so() {
    let file = cylinder_file("refused");
    let base = case_text(&file, "compressible", "");
    if let Err(e) = Case::parse_toml(&base) {
        panic!("the case that the others are made from is refused: {e:?}");
    }
    let registry = FeatureRegistry::builtin();
    // (what is changed in the text, the key of the message, words of it, a condition of the registry)
    let changes: [(&str, &str, &str, &str, bool); 9] = [
        (
            "time_scheme = \"euler\"",
            "time_scheme = \"bdf2\"",
            "dynamic_mesh.enabled",
            "time_scheme",
            true,
        ),
        (
            "\"smoothing\"\n",
            "\"rigid\"\n",
            "dynamic_mesh.deformation",
            "smoothing",
            true,
        ),
        (
            "[reports.mass]",
            "[physics]\ngravity = [0.0, 0.0, -9.81]\n[reports.mass]",
            "physics.gravity",
            "gravity",
            false,
        ),
        (
            "[reports.mass]",
            "[turbulence]\nmodel = \"k_omega_sst\"\n[reports.mass]",
            "turbulence.model",
            "turbulence model",
            false,
        ),
        (
            "[reports.mass]",
            "[particles]\nenabled = true\n[reports.mass]",
            "dynamic_mesh.enabled",
            "particles",
            true,
        ),
        (
            "[reports.mass]",
            "[scalars.dye]\nschmidt = 1.0\n[reports.mass]",
            "dynamic_mesh.enabled",
            "scalars",
            true,
        ),
        (
            "[reports.mass]",
            "[statistics]\nenabled = true\n[reports.mass]",
            "dynamic_mesh.enabled",
            "statistics",
            true,
        ),
        (
            "[reports.mass]",
            "[dynamic_mesh.force_reports]\nwall_pressure = \"boundary_value\"\n[reports.mass]",
            "dynamic_mesh.force_reports",
            "force reports",
            true,
        ),
        (
            "enabled = true\ndeformation",
            "enabled = true\nmotion = \"six_dof\"\ndeformation",
            "dynamic_mesh.motion",
            "prescribed motion only",
            true,
        ),
    ];
    // the settings of a text whether or not its combination is refused
    let fires = |text: &str| {
        let value = toml::from_str(text).unwrap();
        let tree = SettingsTree::from_json(case_schema(), &value).unwrap();
        registry.violations(&tree.to_json(), None).len()
    };
    let none = fires(&base);
    for (from, to, key, words, listed) in changes {
        assert!(base.contains(from), "{from}");
        let text = base.replacen(from, to, 1);
        let said = Case::parse_toml(&text).err().unwrap_or_default();
        let hit = said.iter().find(|d| d.path == key && d.message.contains(words));
        println!("R1 {to:?}: {:?}", hit.map(|d| &d.message));
        assert!(hit.is_some(), "{to}: {said:?}");
        assert!(!listed || fires(&text) > none, "{to}: the registry says nothing");
    }
}

#[test]
fn r2_a_mesh_pushed_through_a_wall_stops_the_run() {
    let file = cylinder_file("leak");
    // the end moves, but the case says that only the other end follows the mesh
    let text = case_text(&file, "compressible", "")
        .replace("fixed_patches =", "follow_patches = [\"bottom\"]\nfixed_patches =");
    let mut sim = Simulation::new(&Case::parse_toml(&text).unwrap()).unwrap();
    sim.step();
    let e = sim.failure().expect("the run goes on").to_string();
    println!("R2: {e}");
    assert!(sim.is_done() && e.contains("through patch 'top'"), "{e}");
}
