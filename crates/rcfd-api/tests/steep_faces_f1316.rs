//! F-1316 (ADR 1393): the set-up rule SV306 and the advice of the steady guard. S1 the shipped cases, S2 the passages of ADR
//! 1377, the ramp and an evenly sheared channel, the conditions one by one, V1 the text of the guard. The ramp is a template,
//! so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::rules::dynamic_setup_diagnostics;
use rcfd_api::runctl::{self, RunOptions};
use rcfd_api::sim::Simulation;
use rcfd_api::validate_case::{validate, Input};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// A ramp of 60 degrees under a symmetry plane; `@..@` are filled in by [`ramp`].
const RAMP: &str = r#"[mesh]
generator = "@GEN@"
nx = 40
ny = 20
lx = 4.0
ly = 7.06
ramp_angle = @ANGLE@
ramp_start = 0.5
[physics]
nu = @NU@
[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "symmetry"
[solver]
algorithm = "@ALG@"
velocity_correction = "@COR@"
convection = "upwind"
max_iterations = 600
"#;

const OLD: &str =
    "lower the relaxation factors (solver.alpha_u, solver.alpha_p) or use a more dissipative convection scheme";

fn ramp(angle: &str, nu: &str, algorithm: &str, correction: &str) -> String {
    RAMP.replace("@GEN@", "wedge_2d")
        .replace("@ANGLE@", angle)
        .replace("@NU@", nu)
        .replace("@ALG@", algorithm)
        .replace("@COR@", correction)
}

fn sim(text: &str) -> Simulation {
    Simulation::new(&Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"))).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The SV306 of a case, as every run and `rcfd check` get it.
fn sv306(sim: &Simulation) -> Option<Value> {
    let mut d = dynamic_setup_diagnostics(sim);
    d.retain(|x| x.id == "SV306");
    assert!(d.len() < 2);
    d.pop().map(|x| x.to_json())
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn tomls(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            tomls(&p, out);
        } else if p.extension().is_some_and(|x| x == "toml") && !p.ends_with("naca0012-ogrid.recipe.toml") {
            // the recipe of a mesh is no case
            out.push(p);
        }
    }
}

#[test]
fn s1_every_shipped_case_is_silent() {
    let mut files = Vec::new();
    for d in ["cases", "example-projects"] {
        tomls(&root().join(d), &mut files);
    }
    let (mut seen, mut steep) = (0, 0);
    for f in files {
        let Ok(case) = Case::load(&f) else { continue };
        if case.get("solver.algorithm").unwrap() != "simplec" {
            continue;
        }
        let s = Simulation::new(&case).unwrap_or_else(|e| panic!("{}: {e:?}", f.display()));
        let faces = s.steep_faces("simplec").unwrap();
        println!("S1 {}: {faces:?}", f.display());
        assert!(sv306(&s).is_none(), "{}", f.display());
        seen += 1;
        steep += usize::from(faces.count > 0);
    }
    assert!(seen >= 20 && steep >= 6, "{seen} cases, {steep} with steep faces");
}

#[test]
fn s2_the_default_passage_is_warned_plain_and_capped() {
    let text = std::fs::read_to_string(root().join("cases/axial_fan_sector/axial_fan_sector.toml")).unwrap();
    let (head, rest) = text.split_once("[mesh.fan]").unwrap();
    let tail = &rest[rest.find("[physics]").unwrap()..];
    for (keys, angle, count) in [
        ("", "73.4 degrees", 328),
        ("span_grading = \"capped\"\n", "58.3 degrees", 260),
    ] {
        let s = sim(&format!("{head}[mesh.fan]\n{keys}{tail}"));
        let faces = s.steep_faces("simplec").unwrap();
        println!("S2 {faces:?}");
        assert_eq!(faces.count, count);
        let r = sv306(&s).expect("a warning");
        let m = r["message"].as_str().unwrap();
        assert!(
            m.contains(&format!("{count} internal faces")) && m.contains(angle),
            "{m}"
        );
        assert_eq!(
            r["fix"],
            json!({"path": "solver.velocity_correction", "value": "face_flux"})
        );
    }
}

#[test]
fn s2_an_evenly_sheared_channel_is_warned_at_any_reynolds_number() {
    use rcfd_mesh::gen::{channel, warp, Grading};
    let dir = std::env::temp_dir().join(format!("rcfd_f1316_{}", std::process::id()));
    for (deg, warned) in [(60.0_f64, true), (50.0, false)] {
        let m = channel([40, 10, 1], [4.0, 1.0, 0.1], [Grading::Uniform; 3], true).unwrap();
        let t = deg.to_radians().tan();
        let m = warp(&m, |p| [p[0] + t * p[1], p[1], p[2]]).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        rcfd_io::openfoam::write_dir(&m, &dir).unwrap();
        let file = dir.display().to_string().replace('\\', "/");
        let s = sim(&format!(
            "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n[physics]\nnu = 0.001\n[boundaries.inlet]\nvelocity = \"fixed\"\n\
             velocity_value = [1.0, 0.0, 0.0]\n[boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
             [boundaries.walls]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\n"
        ));
        let faces = s.steep_faces("simplec").unwrap();
        println!("S2 channel {deg}: {faces:?}");
        assert_eq!(faces.viscous, 0);
        assert_eq!(sv306(&s).is_some(), warned, "{deg}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn each_condition_of_the_rule_counts() {
    for (angle, nu, algorithm, correction, warned) in [
        ("60.0", "0.5", "simplec", "gradient", true),
        ("50.0", "0.5", "simplec", "gradient", false),
        ("60.0", "0.01", "simplec", "gradient", false),
        ("60.0", "0.5", "simple", "gradient", false),
        ("60.0", "0.5", "coupled", "gradient", false),
        ("60.0", "0.5", "simplec", "face_flux", false),
    ] {
        let s = sim(&ramp(angle, nu, algorithm, correction));
        assert_eq!(sv306(&s).is_some(), warned, "{angle} {nu} {algorithm} {correction}");
    }
}

#[test]
fn check_and_validate_case_show_the_rule() {
    let text = ramp("60.0", "0.5", "simplec", "gradient");
    let case = Case::parse_toml(&text).unwrap();
    let (code, ev) = runctl::check_only(&case);
    let hits = |v: &Value, key: &str| v.as_array().unwrap().iter().filter(|d| d[key] == "SV306").count();
    assert_eq!((code, hits(&ev["rules"], "id")), (0, 1), "{ev}");
    let s = sim(&text);
    let dir = std::env::temp_dir();
    let v = validate(&Input {
        text: &text,
        is_json: false,
        solid: false,
        base_dir: &dir,
        root: &dir,
        confine: &|_, _| Ok(()),
    })
    .diagnostics;
    let d = v.iter().find(|d| d["code"] == "SV306").expect("validate_case");
    assert_eq!(d["message"], sv306(&s).unwrap()["message"]);
    assert_eq!(d["fix"]["value"], "face_flux");
}

/// The reason with which a case ends.
fn ends(text: &str) -> String {
    let sim = Mutex::new(sim(text));
    let out = runctl::drive(&sim, &RunOptions::default(), &|| false, &mut |_| {});
    println!("V1 {}: {}", out.state, out.reason);
    assert_eq!(out.state, "diverged", "{}", out.reason);
    out.reason
}

#[test]
fn v1_the_guard_names_face_flux_on_steep_faces_and_keeps_its_text_elsewhere() {
    // SV306 is silent for the second one (ADR 1393, amendment 1): the guard looks at the angle alone
    for (nu, algorithm, warned) in [
        ("0.5", "simplec", true),
        ("0.1", "simplec", false),
        ("0.5", "simple", false),
    ] {
        let text = ramp("60.0", nu, algorithm, "gradient");
        assert_eq!(sv306(&sim(&text)).is_some(), warned);
        let steep = ends(&text);
        assert!(
            steep.contains("face_flux") && !steep.contains("lower the relaxation factors"),
            "{steep}"
        );
    }
    let cavity = "[mesh]\ngenerator = \"cavity_2d\"\nnx = 20\nny = 20\n[physics]\nnu = 0.01\n[boundaries.lid]\nvelocity = \"fixed\"\n\
         velocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simple\"\nalpha_u = 0.95\n\
         alpha_p = 0.8\nconvection = \"upwind\"\nmax_iterations = 600\n";
    let old = ends(cavity);
    assert!(old.contains(OLD) && !old.contains("face_flux"), "{old}");
}
