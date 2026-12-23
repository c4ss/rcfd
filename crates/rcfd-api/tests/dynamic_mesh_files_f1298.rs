//! F-1298 (ADR 1363), W0 and W1: the files of a run on a dynamic mesh. A case without a solved motion writes the files it
//! wrote before, a case with one gains `motions/<name>.csv` and `motions/summary.json` and nothing else. Every run prints a
//! line `FILE <case> <name> <hash>` per file; ADR 1363's script compares these lines with those of this file on the base's
//! sources. It uses nothing that the base does not have. The cases are templates, so `rules_w19c` E2 does not evaluate them.

use rcfd_api::case::Case;
use rcfd_api::runctl::write_results;
use rcfd_api::sim::Simulation;
use std::path::{Path, PathBuf};

/// The box of ADR 1258 E1 without its motion.
const OPEN_BOX: &str = r#"
[mesh]
generator = "@GEN@"
nx = 20
ny = 2
lx = 1.0
ly = 0.2
[physics]
nu = 0.01
rho = 1.0
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.ymin]
velocity = "zero_gradient"
[boundaries.ymax]
velocity = "zero_gradient"
[solver]
algorithm = "piso"
convection = "central"
dt = 0.005
end_time = 10.0
momentum_rel_tol = 1e-13
momentum_max_iter = 5000
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
pressure_max_iter = 5000
[dynamic_mesh]
enabled = true
moving_patches = ["xmin"]
"#;

/// The turning box of ADR 1363.
const TURNING: &str = r#"deformation = "rigid"
region_motion = "box"
[motions.box]
kind = "solved"
axis = [0.0, 0.0, 1.0]
origin = [0.5, 0.1, 0.0]
inertia = 0.5
[connectors.drive]
type = "constant"
a = "box.rotation"
value = 0.5
[connectors.damper]
type = "damper"
a = "box.rotation"
damping = 5.0
"#;

/// The piston of ADR 1258 P2 and P3 without its motion.
const PISTON: &str = r#"
[mesh]
generator = "@GEN@"
nx = 20
ny = 2
nz = 2
lx = 0.99
ly = 0.2
lz = 0.2
[physics]
nu = 0.01
rho = 1.0
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.ymin]
velocity = "zero_gradient"
[boundaries.ymax]
velocity = "zero_gradient"
[boundaries.zmin]
velocity = "zero_gradient"
[boundaries.zmax]
velocity = "zero_gradient"
[solver]
algorithm = "piso"
convection = "central"
dt = 0.01
end_time = 100.0
momentum_rel_tol = 1e-13
momentum_max_iter = 5000
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
pressure_max_iter = 5000
[dynamic_mesh]
enabled = true
moving_patches = ["xmin"]
fixed_patches = ["xmax"]
deformation = "smoothing"
"#;

const SPRUNG: &str = r#"region_motion = "piston"
@COUPLING@
[motions.piston]
kind = "solved"
dofs = ["translation"]
axis = [1.0, 0.0, 0.0]
origin = [0.01, 0.0, 0.0]
inertia = @MASS@
[connectors.spring]
type = "spring"
a = "piston.translation"
stiffness = @STIFFNESS@
"#;

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Every file under `dir`, relative with `/`, and the hash of its bytes.
fn files(dir: &Path) -> Vec<(String, u64)> {
    let (mut out, mut todo) = (Vec::new(), vec![PathBuf::new()]);
    while let Some(rel) = todo.pop() {
        for e in std::fs::read_dir(dir.join(&rel)).unwrap() {
            let e = e.unwrap();
            let r = rel.join(e.file_name());
            if e.path().is_dir() {
                todo.push(r);
            } else {
                let name = r.to_string_lossy().replace('\\', "/");
                out.push((name, fnv(&std::fs::read(e.path()).unwrap())));
            }
        }
    }
    out.sort();
    out
}

/// The names of the files that five steps of `text` write.
fn run(name: &str, text: &str) -> Vec<String> {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{name}: {e:?}"));
    let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{name}: {e:?}"));
    for _ in 0..5 {
        sim.step();
        assert!(sim.failure().is_none(), "{name}: {:?}", sim.failure());
    }
    let dir = std::env::temp_dir().join(format!("rcfd-f1298-w-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    write_results(&sim, &dir).unwrap();
    let out = files(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    for (f, h) in &out {
        println!("FILE {name} {f} 0x{h:016x}");
    }
    out.into_iter().map(|f| f.0).collect()
}

const TODAY: [&str; 4] = ["monitors.csv", "monitors.json", "report.html", "solution.vtu"];

fn open_box(more: &str) -> String {
    format!("{}{more}", OPEN_BOX.replace("@GEN@", "box_2d"))
}

fn piston(more: &str) -> String {
    format!("{}{more}", PISTON.replace("@GEN@", "box_3d"))
}

#[test]
fn w0_a_case_without_a_solved_motion_writes_the_files_of_the_base() {
    let angle = "0.05 * sin(20 * t / 1 [s])";
    let motion = format!("region_motion = \"flap\"\n[motions.flap]\nkind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\norigin = [0.1, 0.1, 0.0]\nangle_expression = \"{angle}\"\n");
    let smooth = "deformation = \"smoothing\"\nfixed_patches = [\"xmax\"]\n";
    for (name, text) in [
        ("prescribed-rigid", open_box(&format!("deformation = \"rigid\"\n{motion}"))),
        ("prescribed-smoothed", open_box(&format!("{smooth}{motion}"))),
        (
            "expression",
            open_box(&format!("{smooth}displacement_expression_x = \"1 [m/s^2] * t^2\"\n")),
        ),
        (
            "six-dof",
            piston("motion = \"six_dof\"\n[dynamic_mesh.six_dof]\nmass = 0.2\ninertia = [1.0, 1.0, 1.0]\nposition = [0.01, 0.0, 0.0]\ntranslation_locked = [false, true, true]\nstiffness = [9.5, 0.0, 0.0]\n"),
        ),
    ] {
        assert_eq!(run(name, &text), TODAY, "W0 {name}");
    }
}

#[test]
fn w1_a_case_with_a_solved_motion_gains_its_history_and_the_summary() {
    let sprung = |mass: &str, coupling: &str| {
        let motion = SPRUNG.replace("@MASS@", mass).replace("@COUPLING@", coupling);
        piston(&motion.replace("@STIFFNESS@", "9.5"))
    };
    let strong = "[dynamic_mesh.region_coupling]\nscheme = \"strong\"\nadded_mass = 0.04\ntolerance = 1e-8\nforce_scale = 0.02\nmax_iterations = 20\n";
    let runs = [
        ("turning-box", open_box(TURNING), "motions/box.csv"),
        ("piston", sprung("0.2", ""), "motions/piston.csv"),
        ("strong-piston", sprung("0.01", strong), "motions/piston.csv"),
    ]
    .map(|(name, text, file)| (name, run(name, &text), file));
    for (name, got, file) in runs {
        let mut want = TODAY.to_vec();
        want.extend([file, "motions/summary.json"]);
        want.sort_unstable();
        assert_eq!(got, want, "W1 {name}");
    }
}
