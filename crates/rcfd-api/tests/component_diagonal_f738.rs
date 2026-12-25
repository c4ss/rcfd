//! F-738, ADR 1386: `solver.component_diagonal` through case files: the exact half channel (H), what a written value keeps (H1),
//! an overset component (O1, a known miss, and O2) and what a restart reports (R1). Limits as registered in ADR 1386 before
//! any of this ran. Nothing here depends on which value is the default.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_io::container::Container;
use rcfd_post::remap::RemapMethod;
use serde_json::{json, Value};

const KEY: &str = "solver.component_diagonal";

fn case(text: &str, diagonal: Option<&str>) -> Case {
    let mut c = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:?}"));
    if let Some(d) = diagonal {
        c.set(KEY, json!(d)).unwrap();
    }
    c
}

/// Rows of the half channel.
const NY: usize = 10;

const HALF_CHANNEL: &str = r#"
[mesh]
generator = "box_2d"
nx = 4
ny = 10
lx = 1.0
ly = 1.0
periodic_x = true
[physics]
nu = 0.1
rho = 1.0
body_force = [1.0, 0.0, 0.0]
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "symmetry"
[solver]
algorithm = "simplec"
convection = "upwind"
max_iterations = 200000
tolerance_u = 1e-14
tolerance_p = 1e-14
"#;

/// H: u_i = f (h y_i - y_i^2/2)/nu + f dy^2/(8 nu) and the wall shear f h (ADR 0074, part A).
#[test]
fn h_half_channel_is_the_discrete_solution() {
    let run = |d: &str| {
        let mut sim = Simulation::new(&case(HALF_CHANNEL, Some(d))).unwrap();
        let n = sim.run(200_000);
        let dy = 1.0 / NY as f64;
        let ux = sim.field("ux").unwrap();
        let (mut e, mut top, mut wall): (f64, f64, f64) = (0.0, 0.0, 0.0);
        for (c, u) in sim.geom.mesh.cell_centres().iter().zip(&ux) {
            let exact = (c[1] - 0.5 * c[1] * c[1]) / 0.1 + dy * dy / 0.8;
            e = e.max((u - exact).abs());
            top = top.max(exact);
            if c[1] < dy {
                wall = wall.max((0.1 * u / (0.5 * dy) - 1.0).abs());
            }
        }
        (e / top, wall, n)
    };
    let ((e, w, n), (ea, wa, na)) = (run("corrected"), run("averaged"));
    println!("H corrected: velocity {e:e}, wall shear {w:e} (<= 1e-6), {n} iterations; averaged: {ea:e}, {wa:e}, {na}");
    assert!(e <= 1e-6 && w <= 1e-6, "H: {e:e} {w:e}");
    assert!(ea > 0.05, "H: the averaged diagonal shows no defect");
}

/// FNV-1a of `baseline_hashes.rs`: fields and flux after 60 iterations.
fn hash_of(c: &Case) -> (usize, u64) {
    let mut sim = Simulation::new(c).unwrap();
    let n = sim.run(60);
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    let fields = ["ux", "uy", "p", "T"].iter().filter_map(|f| sim.field(f).ok());
    for x in fields.flatten().chain(sim.flux().iter().copied()) {
        for b in x.to_bits().to_le_bytes() {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    (n, h)
}

/// H1: a written value fixes the result whatever the default is; the settings hash tells the two apart and a file without the key
/// has the hash of the file that writes the default.
#[test]
fn h1_a_written_value_keeps_its_result_and_its_hash() {
    let text = include_str!("../../../cases/packed_bed/packed_bed.toml");
    let (absent, avg, cor) = (
        case(text, None),
        case(text, Some("averaged")),
        case(text, Some("corrected")),
    );
    let default = absent.get(KEY).unwrap();
    let (a, c) = (hash_of(&avg), hash_of(&cor));
    println!("H1: averaged {a:x?}, corrected {c:x?}, the default is {default}");
    assert_eq!(
        a,
        (60, 0x19e5_3df3_7363_7262),
        "H1: averaged is not the registered result"
    );
    assert_eq!(c, (16, 0xfb46_cdfe_e5d0_d781), "H1: corrected is not ADR 0650's result");
    let same = if default == "averaged" { &avg } else { &cor };
    assert_eq!(hash_of(&absent), hash_of(same), "H1: no key is not the default");
    assert_eq!(absent.tree.content_hash(), same.tree.content_hash());
    assert_ne!(avg.tree.content_hash(), cor.tree.content_hash());
    assert!(
        avg.to_toml().contains("component_diagonal = \"averaged\""),
        "H1: not written"
    );
}

/// ADR 1163's OV, smaller, with a component that moves with the uniform flow; `@SIDE@` is the condition of the two sides.
const OVERSET: &str = r#"[mesh]
generator = "box_2d"
nx = 40
ny = 20
lx = 4.0
ly = 2.0
[mesh.overset]
n_theta = 32
n_r = 8
r_in = 0.25
r_out = 0.7
hole_radius = 0.45
centre = [1.5, 1.0, 0.0]
velocity = [1.0, 0.0, 0.0]
[physics]
nu = 0.05
[initial]
velocity = [1.0, 0.0, 0.0]
[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.ymin]
@SIDE@
[boundaries.ymax]
@SIDE@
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
n_correctors = @N@
momentum_rel_tol = 1e-12
pressure_rel_tol = 1e-12
pressure_abs_tol = 1e-15
momentum_max_iter = 3000
pressure_max_iter = 3000
dt = 0.01
end_time = 1.0
"#;

fn overset(side: &str, n_corr: usize, turn: f64, diagonal: &str) -> Simulation {
    let text = OVERSET.replace("@SIDE@", side).replace("@N@", &n_corr.to_string());
    let mut c = case(&text, Some(diagonal));
    c.set("mesh.overset.angular_velocity", json!(turn)).unwrap();
    let mut sim = Simulation::new(&c).unwrap_or_else(|d| panic!("{d:?}"));
    for _ in 0..20 {
        sim.step();
    }
    assert!(!sim.diverged(), "stopped");
    sim
}

/// O1: a uniform flow past a component that moves with it, between symmetry planes; its control is the averaged diagonal. KNOWN
/// MISS (ADR 1386 amendment 1): 3.0e-3. The set-up is no plug: with fixed sides it is 2.9e-3 off with either value. O1b of
/// `component_split_f738.rs` is the exact case.
#[test]
#[ignore = "KNOWN MISS (ADR 1386 amendment 1): 3.0e-3, the cylinder wall disturbs the flow with either diagonal"]
fn o1_overset_plug_between_symmetry_planes_known_miss() {
    let error = |d: &str| {
        let sim = overset("velocity = \"symmetry\"", 2, 0.0, d);
        let ux = sim.field("ux").unwrap();
        ux.iter().map(|u| (u - 1.0).abs()).fold(0.0, f64::max)
    };
    let (c, a) = (error("corrected"), error("averaged"));
    println!("O1: corrected {c:e} (<= 1e-10), averaged {a:e} (> 1e-4)");
    assert!(c <= 1e-10, "O1: {c:e}");
    assert!(a > 1e-4, "O1: the averaged diagonal shows no defect");
}

/// O2: without component-specific conditions the overset step and its lag estimate keep every bit.
#[test]
fn o2_overset_with_walls_only_keeps_every_bit() {
    let run = |d: &str| {
        let side = "velocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]";
        let sim = overset(side, 1, 1.0, d);
        let s = sim.pimple_solver().unwrap();
        let all = s.u.values.iter().flatten().chain(&s.p.values).chain(&s.phi);
        let est: Vec<u64> = s.lag_estimates.iter().map(|w| w.rho.to_bits()).collect();
        (all.map(|x| x.to_bits()).collect::<Vec<_>>(), est)
    };
    let (c, a) = (run("corrected"), run("averaged"));
    println!(
        "O2: fields equal {}, {} estimates equal {}",
        c.0 == a.0,
        a.1.len(),
        c.1 == a.1
    );
    assert!(!a.1.is_empty() && c == a, "O2");
}

/// R1: the restart report names the diagonal exactly when the file's state was computed with another one than the run's.
#[test]
fn r1_the_restart_report_names_a_changed_diagonal() {
    let dir = std::env::temp_dir().join(format!("rcfd_f738_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let short = HALF_CHANNEL.replace("200000", "50");
    let mut files: Vec<(Value, std::path::PathBuf)> = Vec::new();
    for d in ["averaged", "corrected"] {
        let mut sim = Simulation::new(&case(&short, Some(d))).unwrap();
        for _ in 0..5 {
            sim.step();
        }
        let f = dir.join(format!("{d}.rcfd"));
        sim.save_restart(&f).unwrap();
        files.push((json!(d), f));
    }
    // `averaged` leaves no entry, as in a file of an earlier version, and a missing entry always means `averaged`
    for (file, path) in &files {
        let c = Container::read_file(path).unwrap();
        let meta: Value = serde_json::from_slice(c.get("meta").unwrap()).unwrap();
        let want = (file == "corrected").then_some(file);
        assert_eq!(meta.get("component_diagonal"), want, "R1: file {file}");
    }
    for (file, path) in &files {
        for run in ["averaged", "corrected"] {
            let mut sim = Simulation::new(&case(&short, Some(run))).unwrap();
            let rep = sim.restart_from(path, RemapMethod::Gradient, None).unwrap();
            let differs = file != run;
            println!("R1: file {file}, run {run}: {}", rep["component_diagonal"]);
            assert_eq!(rep["restart"], "exact");
            let mut got = rep["component_diagonal"].clone();
            // a file without the entry does not say which of two things that means, and the note does
            let note = got.as_object_mut().and_then(|g| g.remove("note"));
            let entry = if file == "averaged" { &Value::Null } else { file };
            let want = if differs {
                json!({"file": entry, "run": run})
            } else {
                Value::Null
            };
            assert_eq!(got, want, "R1: file {file}, run {run}");
            assert_eq!(
                note.is_some(),
                differs && file == "averaged",
                "R1: file {file}, run {run}"
            );
            assert!(note.is_none_or(|n| n.as_str().unwrap().contains("does not record the value")));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}
