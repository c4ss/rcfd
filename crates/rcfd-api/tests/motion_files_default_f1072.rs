//! F-1072 (ADR 1260), check W0: a run without motions writes exactly the files it wrote before the item. The names and
//! hashes below were recorded on the base's code (9a7278cef), before any code of F-1072. The case texts are templates, so
//! `rules_w19c` E2 does not evaluate them.

use rcfd_api::case::Case;
use rcfd_api::runctl::write_results;
use rcfd_api::sim::Simulation;
use std::path::{Path, PathBuf};

/// The sector pair of ADR 1233 turned by `angular_velocity`, no motion.
const SECTOR: &str = r#"[mesh]
generator = "@GEN@"
nx = 24
nx_right = 20
sector_angle = 60.0
ny = 16
nz = 1
ny_right = 8
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1

[mesh.sliding]
angular_velocity = 1.0
rotor_walls = "rotating"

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
algorithm = "piso"
convection = "central"
component_diagonal = "corrected"
non_orthogonal_correctors = 6
dt = 0.005
end_time = 100.0
"#;

const CAVITY: &str = r#"[mesh]
generator = "@GEN@"
nx = 12
ny = 12

[physics]
nu = 0.01

[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]

[boundaries.walls]
velocity = "fixed"

[solver]
algorithm = "simplec"
convection = "upwind"
max_iterations = 30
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

fn run(name: &str, text: &str, generator: &str, steps: usize) -> Vec<(String, u64)> {
    let case = Case::parse_toml(&text.replace("@GEN@", generator)).unwrap_or_else(|e| panic!("{e:?}"));
    let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
    for _ in 0..steps {
        sim.step();
        assert!(sim.failure().is_none(), "{name}: {:?}", sim.failure());
    }
    let dir = std::env::temp_dir().join(format!("rcfd-f1072-w0-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    write_results(&sim, &dir).unwrap();
    let out = files(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    out
}

fn check(name: &str, got: &[(String, u64)], want: &[(&str, u64)]) {
    for (f, h) in got {
        println!("W0 {name}: (\"{f}\", 0x{h:016x}),");
    }
    let names = |x: &[(&str, u64)]| x.iter().map(|f| f.0.to_string()).collect::<Vec<String>>();
    let got: Vec<(&str, u64)> = got.iter().map(|(f, h)| (f.as_str(), *h)).collect();
    assert_eq!(names(&got), names(want), "W0 {name}: the files");
    // the hashes were recorded on Windows; the last bits of the libm functions differ on another platform
    if cfg!(windows) {
        assert_eq!(got, want, "W0 {name}: the bytes");
    }
}

#[test]
fn w0_a_sliding_run_without_motions_writes_the_files_of_the_base() {
    let got = run("sector", SECTOR, "annulus_3d_sector_cylindrical_interface", 5);
    let want = [
        ("monitors.csv", 0xa8d1_6c6c_f8ea_c481),
        ("monitors.json", 0x8dda_0a92_8867_50ce),
        ("report.html", 0x62bd_c2df_adae_81fd),
        ("solution.vtu", 0x201e_bc46_9536_8a35),
    ];
    check("sector", &got, &want);
}

#[test]
fn w0_a_steady_run_without_motions_writes_the_files_of_the_base() {
    let got = run("cavity", CAVITY, "cavity_2d", 30);
    let want = [
        ("monitors.csv", 0xb2c6_3357_08fb_fa06),
        ("monitors.json", 0x264d_b569_93cc_7e03),
        ("report.html", 0xada2_1d8d_0fd1_1a30),
        ("solution.vtu", 0x6035_42b6_4199_4174),
    ];
    check("cavity", &got, &want);
}
