//! F-1690 (ADR 1775): the mesh of a case moved through its prescribed motion without the flow, against closed forms and against a run.

use rcfd_api::case::Case;
use rcfd_api::dynmesh::{check_motion, MotionCheck};
use rcfd_api::sim::Simulation;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{box_mesh, Grading};

/// M1 to M3: a share of the first size.
const SHARE: f64 = 1e-9;

const DUCT: &str = "[mesh]\ngenerator = \"box_3d\"\nnx = 8\nny = 2\nnz = 2\nlx = 1.0\nly = 0.2\nlz = 0.2\n";
const GAS: &str = "[solver]\nalgorithm = \"compressible\"\nend_time = 1.0\n\
    [compressible]\nflux = \"hllc\"\nreconstruction = \"first_order\"\nrk_order = 1\ncfl = 0.4\ngamma = 1.4\n\
    [compressible.initial.left]\ndensity = 1.4\npressure = 1.0\n\
    [dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\n";

/// The same with a solver that can change its mesh.
const PIMPLE: &str = r#"[fluid]
density = "ideal_gas"
gas_constant = 287.0
gamma = 1.4
mode = "low_mach"
reference_pressure = 1e5
[energy]
enabled = true
relax = 1.0
[initial]
temperature = 300.0
pressure = 1e5
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[solver]
algorithm = "pimple"
time_scheme = "euler"
dt = 1e-3
end_time = 1.0
[dynamic_mesh]
enabled = true
deformation = "smoothing"
fixed_patches = ["xmin"]
[dynamic_mesh.wall_motions.end]
patches = ["xmax"]
displacement_expression_x = "-0.6 [m/s] * t"
"#;

/// The end wall `xmax` comes in at `speed`, the wall `xmin` stays.
fn piston(mesh: &str, speed: f64) -> String {
    format!(
        "{mesh}{GAS}moving_patches = [\"xmax\"]\nfixed_patches = [\"xmin\"]\ndisplacement_expression_x = \"-{speed:?} [m/s] * t\"\n"
    )
}

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

fn check(text: &str, poses: usize) -> MotionCheck {
    check_motion(&case(text), poses).unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

/// The largest difference of what is left from `exact(t)`, for the methods that squeeze even cells evenly.
fn off(m: &MotionCheck, exact: impl Fn(f64) -> f64) -> f64 {
    let mut most = 0.0f64;
    for t in m.tried.iter().filter(|t| t.method != "inverse_distance") {
        assert_eq!(t.left.len(), m.times.len());
        assert_eq!(t.unsettled, 0.0);
        for (time, left) in m.times.iter().zip(&t.left) {
            most = most.max((left.ratio - exact(*time)).abs());
        }
    }
    most
}

#[test]
fn m1_an_even_squeeze_leaves_what_the_wall_leaves() {
    let m = check(&piston(DUCT, 0.6), 5);
    let far = off(&m, |t| 1.0 - 0.6 * t);
    println!("M1: {far:.1e}, times {:?}", m.times);
    assert!(far <= SHARE, "M1: {far:.3e}");
    assert_eq!(m.times.len(), 5);
    assert!((m.times[4] - 1.0).abs() <= 1e-15 && m.is_ok());
    let names: Vec<_> = m.tried.iter().map(|t| (t.method, t.exponent)).collect();
    let all = [
        ("laplacian", None),
        ("inverse_volume", Some(1.0)),
        ("inverse_distance", Some(1.0)),
    ];
    assert_eq!(names, all);

    // too far: the cells turn over, and the check says it instead of failing
    let m = check(&piston(DUCT, 1.2), 4);
    let far = off(&m, |t| 1.0 - 1.2 * t);
    assert!(far <= SHARE, "M1, too far: {far:.3e}");
    let (time, worst) = m.tried[0].worst(&m.times);
    assert!(!m.is_ok() && time == 1.0 && worst.ratio < 0.0);
    let v = m.to_json();
    assert_eq!(v["ok"], false);
    assert_eq!(v["times"].as_array().unwrap().len(), 4);
    assert_eq!(v["case"]["method"], "laplacian");
}

#[test]
fn m2_a_run_has_the_same_worst_cell() {
    let text = format!(
        "{DUCT}{GAS}fixed_patches = [\"xmin\"]\n\
         [dynamic_mesh.smoothing]\nmethod = \"inverse_volume\"\nexponent = 2.0\n\
         [dynamic_mesh.wall_motions.end]\npatches = [\"xmax\"]\ndisplacement_expression_x = \"-0.4 [m/s] * t\"\n\
         rotation_angle_expression = \"0.3 [1/s] * t\"\nrotation_origin = [1.0, 0.1, 0.1]\nrotation_axis = [0.0, 0.0, 1.0]\n"
    );
    let m = check(&text, 3);
    assert_eq!((m.tried[0].method, m.tried[0].exponent), ("inverse_volume", Some(2.0)));
    assert_eq!(m.tried.len(), 4);
    let mut s = Simulation::new(&case(&text)).unwrap();
    for _ in 0..5000 {
        let done = s.step().done;
        assert!(s.failure().is_none(), "{:?}", s.failure());
        if done {
            break;
        }
    }
    let run = s.worst_cell().expect("a run with wall_motions records it").ratio;
    let here = m.tried[0].left[2].ratio;
    println!("M2: run {run:.6}, check {here:.6}");
    assert!((run - here).abs() <= SHARE, "M2: {run} and {here}");
    assert!(here < 0.6);
}

#[test]
fn m3_after_a_change_of_mesh_the_share_is_that_of_the_new_mesh() {
    let dir = std::env::temp_dir().join(format!("rcfd-f1690-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // the duct as it is at 0.55 s, between two of the ten times
    let native = NativeMesh {
        mesh: Some(box_mesh([6, 2, 2], [1.0 - 0.6 * 0.55, 0.2, 0.2], [Grading::Uniform; 3]).unwrap()),
        ..NativeMesh::default()
    };
    let file = dir.join("short.rcfdmesh");
    write_file(&file, &native).unwrap();
    let text = format!(
        "{DUCT}{PIMPLE}[dynamic_mesh.meshes.short]\ntime = 0.55\nfile = \"{}\"\n",
        file.display().to_string().replace('\\', "/")
    );
    let m = check(&text, 10);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(m.times.len(), 11, "{:?}", m.times);
    let new = m.meshes.iter().filter(|n| n.as_deref() == Some("short")).count();
    assert_eq!(new, 5, "{:?}", m.meshes);
    let far = off(&m, |t| {
        let first = if t <= 0.55 { 1.0 } else { 1.0 - 0.6 * 0.55 };
        (1.0 - 0.6 * t) / first
    });
    println!("M3: {far:.1e}");
    assert!(far <= SHARE, "M3: {far:.3e}");
}

#[test]
fn m4_what_cannot_be_tried_is_refused() {
    let whole = piston(DUCT, 0.6);
    let still = whole.replace("enabled = true", "enabled = false");
    let rigid = format!(
        "{DUCT}{}moving_patches = [\"xmax\"]\ndisplacement_expression_x = \"-0.1 [m/s] * t\"\n",
        GAS.replace("\"smoothing\"", "\"rigid\"")
    );
    for (id, text) in [("still", still), ("rigid", rigid)] {
        let said = check_motion(&case(&text), 5).expect_err(id);
        println!("M4 {id}: {said:?}");
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].path.starts_with("dynamic_mesh"), "{said:?}");
    }
    assert!(check_motion(&case(&whole), 0).is_err());
}
