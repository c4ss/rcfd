//! ADR 1824 (F-1768), checks D to F: `rcfd post <folder> --along` takes the flow through each cut from the face fluxes in
//! `restart.rcfd` where that file belongs to the solution, and answers as before without it.

use rcfd_io::container::{mesh_from_bytes, mesh_to_bytes, Container};
use rcfd_mesh::gen::{backward_step, box_mesh, Grading, StepSpec};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

const RHO: f64 = 1.25;
const LINE: &str = "[[0.1, 0.75, 0.05], [1.0, 0.75, 0.05], [2.5, 0.6, 0.05], [5.0, 0.5, 0.05], [7.9, 0.5, 0.05]]";

/// A valid case with a sliding interface, of the density [`RHO`].
const SLIDING: &str = r#"[mesh]
generator = "annulus_3d_cylindrical_interface"
nx = 144
ny = 8
nz = 1
nx_right = 120
ny_right = 8
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1
[mesh.sliding]
angular_velocity = 1.0
rotor_walls = "rest"
[physics]
nu = 0.01
rho = 1.25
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
dt = 0.005
end_time = 0.25
"#;

fn rcfd(at: &Path, args: &[&str]) -> String {
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd"));
    let o = c.current_dir(at).args(args).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8(o.stdout).unwrap()
}

/// The answer in the folder `at` about its `out`, in one of the three forms.
fn said(at: &Path, form: &str, more: &[&str]) -> String {
    let args = ["post", "out", "--along", LINE, "--case", "case.toml", "--format", form];
    rcfd(at, &[&args[..], more].concat())
}

fn json(at: &Path) -> Value {
    serde_json::from_str(&said(at, "json", &[])).unwrap()
}

/// A solved laminar flow over a step in `<folder>/out`.
fn solved(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd-cli-f1768-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let spec = StepSpec {
        l_in: 1.0,
        l_out: 7.0,
        h_in: 0.5,
        step: 0.5,
        depth: 0.1,
        n: [8, 42, 6, 6],
    };
    rcfd_io::openfoam::write_dir(&backward_step(spec).unwrap(), d.join("mesh")).unwrap();
    let case = format!(
        r#"[mesh]
source = "file"
file = "mesh"
[physics]
nu = 0.01
rho = {RHO:?}
[boundaries.inlet]
velocity = "fixed"
velocity_expression_x = "24 [m/s] * (y / 1 [m] - 0.5) * (1 - y / 1 [m])"
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "simplec"
max_iterations = 4000
tolerance_u = 1e-10
tolerance_p = 1e-10
"#
    );
    std::fs::write(d.join("case.toml"), case).unwrap();
    rcfd(&d, &["run", "case.toml", "--out", "out"]);
    d
}

/// The answer without what the file adds.
fn less(mut v: Value) -> Value {
    v.as_object_mut().unwrap().remove("face_flow");
    for c in v["cuts"].as_array_mut().unwrap() {
        c.as_object_mut().unwrap().remove("face_flow");
    }
    v
}

#[test]
fn d_and_e_the_flow_of_the_solver_beside_the_one_of_the_cells() {
    let d = solved("d");
    let file = Container::read_file(d.join("out/restart.rcfd")).unwrap();
    let mesh = mesh_from_bytes(file.get("mesh").unwrap()).unwrap();
    let phi = file.get_f64s("phi").unwrap();
    let inlet = mesh.patch("inlet").unwrap();
    let enters = -RHO * phi[inlet.start..inlet.start + inlet.size].iter().sum::<f64>();
    let v = json(&d);
    let about = &v["face_flow"];
    assert!(about["used"] == true && about["file"] == "restart.rcfd", "{about}");
    let mut worst: f64 = 0.0;
    for c in v["cuts"].as_array().unwrap() {
        worst = worst.max((c["face_flow"].as_f64().unwrap() / enters - 1.0).abs());
    }
    println!(
        "D {enters} kg/s enter; by faces off by {worst:.1e}, spread {}; by cells spread {}",
        about["spread"], v["flow"]["spread"]
    );
    assert!(worst <= 1e-6, "{worst:e}");
    assert!(about["spread"].as_f64().unwrap() <= 2e-6);

    let (table, csv) = (said(&d, "text", &[]), said(&d, "csv", &[]));
    assert!(
        table.contains("by faces") && table.contains("the solver's own fluxes in restart.rcfd"),
        "{table}"
    );
    let head = csv.lines().next().unwrap();
    assert!(head.ends_with(",why,face_flow"), "{head}");
    let last: Vec<&str> = csv.lines().map(|l| l.rsplit_once(',').unwrap().1).collect();
    assert_eq!(
        last[1].parse::<f64>().unwrap(),
        v["cuts"][0]["face_flow"].as_f64().unwrap()
    );
    let both = said(&d, "csv", &["--against", "out", "--against-case", "case.toml"]);
    assert!(both
        .lines()
        .next()
        .unwrap()
        .ends_with(",why,face_flow,against_face_flow"));

    // the solution alone in another folder, and here without the file
    let alone = d.join("alone");
    std::fs::create_dir_all(alone.join("out")).unwrap();
    std::fs::copy(d.join("out/solution.vtu"), alone.join("out/solution.vtu")).unwrap();
    std::fs::copy(d.join("case.toml"), alone.join("case.toml")).unwrap();
    std::fs::remove_file(d.join("out/restart.rcfd")).unwrap();
    for form in ["text", "json", "csv"] {
        let without = said(&d, form, &[]);
        assert_eq!(without, said(&alone, form, &[]));
        assert!(!without.contains("face"), "{without}");
    }
    assert_eq!(less(v), json(&d));
    let cut: Vec<&str> = csv.lines().map(|l| l.rsplit_once(',').unwrap().0).collect();
    assert_eq!(cut, said(&d, "csv", &[]).lines().collect::<Vec<_>>());
}

#[test]
fn f_a_file_that_does_not_belong_is_not_used() {
    let d = solved("f");
    let file = d.join("out/restart.rcfd");
    let whole = std::fs::read(&file).unwrap();
    let held = Container::from_bytes(&whole).unwrap();
    std::fs::remove_file(&file).unwrap();
    let without = json(&d);
    let refused = |bytes: &[u8], part: &str| {
        std::fs::write(&file, bytes).unwrap();
        let v = json(&d);
        let about = &v["face_flow"];
        let why = about["why"].as_str().unwrap_or_default();
        assert!(about["used"] == false && why.contains(part), "{about}");
        assert!(said(&d, "text", &[]).contains(&format!("are not used: {why}")));
        assert!(!said(&d, "csv", &[]).contains("face_flow"));
        assert_eq!(less(v), without);
    };
    let with = |mesh: Vec<u8>, u: &[f64], phi: &[f64]| {
        let mut c = Container::new();
        c.put("mesh", mesh);
        c.put_f64s("u", u);
        c.put_f64s("phi", phi);
        c.to_bytes()
    };
    let (u, phi) = (held.get_f64s("u").unwrap(), held.get_f64s("phi").unwrap());
    let own = || held.get("mesh").unwrap().to_vec();
    let mut later = u.clone();
    later[30] += 1e-6;
    refused(&with(own(), &later, &phi), "another state");
    let other = box_mesh([u.len() / 3, 1, 1], [8.0, 1.0, 0.1], [Grading::Uniform; 3]).unwrap();
    let even = vec![0.0; other.n_faces()];
    refused(&with(mesh_to_bytes(&other), &u, &even), "another mesh");
    refused(&whole[..whole.len() / 2], "cannot be read");
    refused(&with(own(), &u, &phi[1..]), "another mesh");

    std::fs::write(&file, &whole).unwrap();
    assert_eq!(json(&d)["face_flow"]["used"], true);
    // beside a case with a sliding interface, which has a note of its own; of the case only the density and the kind count
    std::fs::write(d.join("case.toml"), SLIDING).unwrap();
    let v = json(&d);
    let why = v["face_flow"]["why"].as_str().unwrap_or_default();
    assert!(
        v["face_flow"]["used"] == false && why.contains("sliding interface"),
        "{}",
        v["face_flow"]
    );
    std::fs::remove_file(&file).unwrap();
    assert_eq!(less(v), json(&d));
}
