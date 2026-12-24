// ADR 1450: the record of this file, the primary ADR of its tests.
//! F-1366 (ADR 1450): a 120 mm fan passage with `offset_seam` is stopped and goes on with the mesh file that `build_mesh` wrote,
//! also on the other system. Rows R1 (the file's mesh is the generator's), R2 (the bits of the uninterrupted run), R3 and R4 (the
//! other system; ignored, their files are too large to commit), R5 to R7 (a patch that does not fit, where the mesh comes from, a
//! route that does not serve).

use rcfd_api::case::Case;
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_io::native_mesh::{mesh_differences, read_file};
use rcfd_project::Project;
use rcfd_workspace::Workspace;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const GENERATOR: &str = "source = \"generator\"\ngenerator = \"axial_fan_sector\"\n";

/// The passage of the default 120 mm fan with the counts S1 (ADR 1417).
const FAN: &str = r#"[mesh.fan]
topology = "c_grid"
c_grid_construction = "offset_seam"
n_blades = 7
r_hub = 0.0215
r_tip = 0.058
tip_clearance = 0.001
axial_extent = 0.095
z_le_root = 0.032
station_radius = [0.0215, 0.03975, 0.058]
station_chord = [0.022, 0.029, 0.036]
station_stagger = [40.0, 52.0, 62.0]
station_camber = [0.06, 0.055, 0.05]
station_camber_pos = [0.4, 0.4, 0.4]
station_thickness = [0.055, 0.042, 0.035]
station_sweep = [0.0, 0.0, 0.0]
station_lean = [0.0, 0.002775073510670984, 0.00809832772925369]
n_up = 10
n_chord = 21
n_down = 14
n_side = 10
n_nose = 3
n_core = 1
n_span = 21
n_gap = 8
n_bl = 3
growth = 1.2
first_cell_height = 0.0000707
"#;

/// 3000 rpm with the axis of the fan along z; the shroud stands still in the room.
const FLOW: &str = r#"[physics]
nu = 1.5e-5
rho = 1.2
[initial]
velocity = [0.0, 0.0, 2.0]
velocity_expression_x = "314.1592653589793 [1/s] * y"
velocity_expression_y = "-314.1592653589793 [1/s] * x"
[turbulence]
model = "k_omega_sst"
[boundaries.inlet]
velocity = "fixed"
velocity_value = [0.0, 0.0, 2.0]
velocity_expression_x = "314.1592653589793 [1/s] * y"
velocity_expression_y = "-314.1592653589793 [1/s] * x"
turbulence = "inlet"
turbulence_spec = "values"
k_value = 6e-4
omega_value = 9.0
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.hub]
velocity = "fixed"
[boundaries.blade]
velocity = "fixed"
[boundaries.shroud]
velocity = "moving_wall"
wall_rotation_rate = -314.1592653589793
wall_velocity_projection = "tangential"
turbulence = "wall"
[sources.frame]
type = "rotating_frame"
rotation_axis = [0.0, 0.0, 1.0]
angular_velocity = 314.1592653589793
centrifugal = true
[solver]
algorithm = "simplec"
convection = "upwind"
max_iterations = 100000
tolerance_u = 1e-14
tolerance_p = 1e-14
momentum_rel_tol = 1e-10
pressure_rel_tol = 1e-10
pressure_max_iter = 5000
"#;

fn generated() -> String {
    format!("[mesh]\n{GENERATOR}{FAN}{FLOW}")
}

/// The recipe's step 2: the source and the file; everything else stays.
fn with_file(file: &Path) -> String {
    let file = file.to_str().unwrap().replace('\\', "/");
    generated().replace(GENERATOR, &format!("source = \"file\"\nfile = \"{file}\"\n"))
}

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"))
}

fn sim(text: &str) -> Simulation {
    Simulation::new(&case(text)).unwrap_or_else(|e| panic!("{e:?}"))
}

fn steps(s: &mut Simulation, n: usize) {
    for _ in 0..n {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
}

/// A fresh project, its root and its workspace.
fn project(tag: &str) -> (PathBuf, Workspace) {
    let d = std::env::temp_dir().join(format!("rcfd-f1366-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let dir = d.join("proj");
    Project::create(&dir, tag, "test").unwrap();
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    let ws = Workspace::open(&root).unwrap();
    (root, ws)
}

/// The recipe's step 1: `build_mesh` with the keys of the case's `[mesh.fan]`.
fn mesh_file(root: &Path, ws: &Workspace) -> PathBuf {
    let fan = case(&generated()).get("mesh.fan").unwrap().clone();
    let r = ws.build_mesh(&json!({"family": "axial_fan_sector", "name": "passage", "params": fan}));
    r.unwrap_or_else(|e| panic!("{}: {:?}", e.message, e.data));
    root.join("meshes/passage.rcfdmesh")
}

type State = Vec<(&'static str, Vec<f64>)>;

fn state(s: &Simulation) -> State {
    let mut out: State = ["ux", "uy", "uz", "p", "k", "omega", "nut"]
        .map(|f| (f, s.field(f).unwrap()))
        .into();
    out.push(("flux", s.flux().to_vec()));
    assert!(out.iter().all(|(_, v)| v.iter().all(|x| x.is_finite())));
    out
}

/// The messages of a restart about its mesh.
fn about_the_mesh(s: &mut Simulation) -> Vec<Value> {
    let all = s.take_runtime_warnings();
    all.into_iter()
        .filter(|w| w["kind"].as_str().is_some_and(|k| k.starts_with("restart_")))
        .collect()
}

/// R1 and R2.
#[test]
fn r1_r2_the_mesh_file_continues_the_run_bit_for_bit() {
    let (root, ws) = project("r2");
    let file = mesh_file(&root, &ws);
    let of_file = read_file(&file).unwrap().mesh.unwrap();
    let of_case = build_mesh(&case(&generated())).unwrap();
    assert_eq!(of_case.n_cells(), 28617);
    assert_eq!(mesh_differences(&of_case, &of_file), Vec::<String>::new());
    let mut whole = sim(&generated());
    steps(&mut whole, 12);
    let restart = root.join("restart.rcfd");
    whole.save_restart(&restart).unwrap();
    steps(&mut whole, 12);
    let mut b = sim(&with_file(&file));
    let r = b
        .restart_from(&restart, rcfd_post::remap::RemapMethod::Gradient, None)
        .unwrap();
    assert_eq!(r["restart"], "exact", "{r}");
    assert!(r.get("mesh_rounding").is_none(), "{r}");
    assert_eq!(about_the_mesh(&mut b), Vec::<Value>::new());
    steps(&mut b, 12);
    assert_eq!(b.iteration(), 24);
    for ((f, x), (_, y)) in state(&whole).iter().zip(&state(&b)) {
        assert!(x.iter().zip(y).all(|(p, q)| p.to_bits() == q.to_bits()), "{f} differs");
    }
    std::fs::remove_dir_all(root.parent().unwrap()).unwrap();
}

/// R5: a boundary that is no patch of the file.
#[test]
fn r5_a_boundary_that_is_not_in_the_file_is_named() {
    let (root, ws) = project("r5");
    let text = with_file(&mesh_file(&root, &ws)).replace("[boundaries.blade]", "[boundaries.blades]");
    let e = match Simulation::new(&case(&text)) {
        Ok(_) => panic!("taken"),
        Err(e) => e,
    };
    println!("R5: {e:?}");
    assert!(
        e.iter()
            .any(|d| d.path.starts_with("boundaries.blade") && d.message.contains("blade")),
        "{e:?}"
    );
    std::fs::remove_dir_all(root.parent().unwrap()).unwrap();
}

/// R6: where the mesh came from.
#[test]
fn r6_inspect_mesh_names_the_file_and_its_recipe() {
    let (root, ws) = project("r6");
    let file = mesh_file(&root, &ws);
    let text = with_file(&file).replace(&file.to_str().unwrap().replace('\\', "/"), "../meshes/passage.rcfdmesh");
    std::fs::create_dir_all(root.join("cases")).unwrap();
    std::fs::write(root.join("cases/fan.toml"), text).unwrap();
    let of_case = ws.inspect_mesh(&json!({"case": "cases/fan.toml"})).unwrap();
    println!("R6: {}", of_case["source"]);
    assert_eq!(of_case["source"]["source"], "file");
    assert!(of_case["source"]["file"]
        .as_str()
        .unwrap()
        .ends_with("passage.rcfdmesh"));
    let of_file = ws
        .inspect_mesh(&json!({"path": "meshes/passage.rcfdmesh"}))
        .unwrap()
        .to_string();
    assert!(of_file.contains("axial_fan_sector") && of_file.contains("offset_seam"));
    std::fs::remove_dir_all(root.parent().unwrap()).unwrap();
}

/// R7: an OpenFOAM folder does not hold the rotation of the seams.
#[test]
fn r7_an_openfoam_folder_loses_the_rotation() {
    let (root, _) = project("r7");
    let mesh = build_mesh(&case(&generated())).unwrap();
    rcfd_io::openfoam::write_dir(&mesh, root.join("foam")).unwrap();
    let back = rcfd_io::openfoam::read_dir(root.join("foam")).unwrap();
    for name in ["seam_lo", "seam_hi"] {
        assert!(mesh.patch(name).unwrap().rotation.is_some());
        assert!(back.patch(name).unwrap().rotation.is_none());
    }
    println!("R7: {:?}", mesh_differences(&mesh, &back));
    std::fs::remove_dir_all(root.parent().unwrap()).unwrap();
}

fn folder(system: &str) -> PathBuf {
    PathBuf::from(std::env::var("F1366_DIR").expect("F1366_DIR")).join(system)
}

/// Writes the mesh file, the restart file after 12 iterations and that after 24 to `F1366_DIR/<system>`.
#[test]
#[ignore = "writes the files of this system for r3_r4 (ADR 1450)"]
fn write_the_files_of_this_system() {
    let to = folder(std::env::consts::OS);
    std::fs::create_dir_all(&to).unwrap();
    let (root, ws) = project("write");
    std::fs::copy(mesh_file(&root, &ws), to.join("passage.rcfdmesh")).unwrap();
    let mut s = sim(&generated());
    for name in ["at12.rcfd", "at24.rcfd"] {
        steps(&mut s, 12);
        s.save_restart(&to.join(name)).unwrap();
    }
    std::fs::remove_dir_all(root.parent().unwrap()).unwrap();
}

/// R3 and R4: the files of the other system go on here.
#[test]
#[ignore = "needs the files of the other system (ADR 1450)"]
fn r3_r4_the_files_of_the_other_system_go_on() {
    let other = folder(if std::env::consts::OS == "windows" {
        "linux"
    } else {
        "windows"
    });
    let refused = sim(&generated()).load_restart(&other.join("at12.rcfd"));
    let e = refused.expect_err("the generator's mesh was taken").to_string();
    println!("R4: {e}");
    assert!(e.contains("different mesh"), "{e}");
    let text = with_file(&other.join("passage.rcfdmesh"));
    let (mut s, mut whole) = (sim(&text), sim(&text));
    s.load_restart(&other.join("at12.rcfd")).unwrap();
    assert_eq!(about_the_mesh(&mut s), Vec::<Value>::new());
    steps(&mut s, 12);
    whole.load_restart(&other.join("at24.rcfd")).unwrap();
    for ((f, x), (_, y)) in state(&whole).iter().zip(&state(&s)) {
        let size = x.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        let d = x.iter().zip(y).map(|(p, q)| (p - q).abs()).fold(0.0, f64::max) / size;
        println!("R3 {f}: {d:e}");
        if *f != "nut" && *f != "flux" {
            assert!(d <= 1e-8, "{f}: {d:e}");
        }
    }
}
