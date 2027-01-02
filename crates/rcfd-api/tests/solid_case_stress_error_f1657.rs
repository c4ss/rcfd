//! F-1657 (ADR 1739): `[stress_error]` in the solid case file: the report and the arrays, the bytes without the table, uniform
//! stresses with heat and in contact, the smallest safety factor of `[fatigue]`, and the refusals. Every value is printed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// A block held at one end and pulled sideways at the other.
const BLOCK: &str = r#"
[mesh]
element = "tet10"
lengths = [4.0, 1.0, 1.0]
divisions = [6, 3, 3]

[materials.metal]
youngs_modulus = 2.0e11
poisson_ratio = 0.3
density = 7.8e3

[constraints.held]
set = "xmin"
components = ["x", "y", "z"]

[loads.pull]
kind = "traction"
set = "xmax"
traction = [0.0, 0.0, 1.0e6]

[output]
vtu = "result.vtu"
report = "result.json"
"#;

const TABLE: &str = "\n[stress_error]\n";

const STATES: &str = r#"
[fatigue]
frequency = 10.0
fatigue_strength = "900 MPa"
fatigue_exponent = -0.09
design_life = 1.0e6
mean_stress = "none"

[fatigue.states]
pulled = ["pull"]
rest = []
"#;

const VIBRATION: &str = r#"
[loads.shake]
kind = "traction"
set = "xmax"
traction = [0.0, 2.0e5, 0.0]

[fatigue]
frequency = 10.0
fatigue_strength = "900 MPa"
fatigue_exponent = -0.09
ultimate_strength = "600 MPa"
design_life = 1.0e6
mean_stress = "goodman"
mean_loads = ["pull"]
alternating_loads = ["shake"]
"#;

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1657").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The report and the `.vtu` of a case that runs in `dir`.
fn run(dir: &Path, text: &str) -> (Value, String) {
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(_) | CaseRun::Part2(_)) => {}
        Ok(_) => panic!("another run"),
        Err(d) => panic!("{d:?}\n{text}"),
    }
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap();
    (serde_json::from_str(&read("result.json")).unwrap(), read("result.vtu"))
}

/// The text of an array of the `.vtu`, with its tags.
fn array<'a>(vtu: &'a str, name: &str) -> &'a str {
    let at = vtu
        .find(&format!("Name=\"{name}\""))
        .unwrap_or_else(|| panic!("no array {name}"));
    let start = vtu[..at].rfind("<DataArray").unwrap();
    let end = at + vtu[at..].find("</DataArray>").unwrap() + "</DataArray>".len();
    &vtu[start..end]
}

fn values(vtu: &str, name: &str) -> Vec<f64> {
    let a = array(vtu, name);
    let body = &a[a.find('>').unwrap() + 1..a.rfind('<').unwrap()];
    body.split_whitespace().map(|v| v.parse().unwrap()).collect()
}

fn below(name: &str, value: f64, limit: f64) {
    println!("{name}: {value:e} (limit {limit:e})");
    assert!(value <= limit, "{name}: {value:e} above {limit:e}");
}

fn number(v: &Value, key: &str) -> f64 {
    v[key].as_f64().unwrap_or_else(|| panic!("no number {key} in {v:#}"))
}

#[test]
fn s1_s2_report_arrays_and_the_bytes_without_the_table() {
    let dir = scratch("s1");
    let (with, vtu) = run(&dir, &format!("{BLOCK}{TABLE}"));
    let own = &with["stress_error"];
    println!("S1 {own:#}\n{:#}", with["warnings"]);
    let place = &own["largest_stress"];
    let node = place["node"].as_u64().unwrap() as usize;
    assert_eq!(place["node"], with["stress"]["von_mises_max_node"]);
    assert_eq!(place["von_mises"], with["stress"]["von_mises_max"]);
    assert_eq!(own["limit"], 0.1);
    assert_eq!(own["not_judged"], 0);
    let (error, relative) = (values(&vtu, "stress_error"), values(&vtu, "stress_error_relative"));
    let nodes = with["mesh"]["nodes"].as_u64().unwrap() as usize;
    assert_eq!((error.len(), relative.len()), (nodes, nodes));
    below(
        "S1 error",
        (error[node] / number(place, "likely_error") - 1.0).abs(),
        1e-12,
    );
    below(
        "S1 relative",
        (relative[node] / number(place, "relative") - 1.0).abs(),
        1e-12,
    );
    let findings = place["findings"].as_array().unwrap();
    let warnings = with["warnings"].as_array().map_or(0, Vec::len);
    assert_eq!(findings.len(), warnings, "each finding is a warning");

    // S2: the run without the table in the same folder
    let (mut less, mut text) = (with.clone(), vtu.clone());
    let r = less.as_object_mut().unwrap();
    r.remove("stress_error");
    r.remove("warnings");
    for name in ["stress_error", "stress_error_relative"] {
        let a = array(&text, name);
        let line = text.lines().find(|l| l.contains(&format!("Name=\"{name}\""))).unwrap();
        let indent = &line[..line.find('<').unwrap()];
        text = text.replacen(&format!("{indent}{a}\n"), "", 1);
    }
    let (without, plain) = run(&dir, BLOCK);
    assert_eq!(
        serde_json::to_string(&less).unwrap(),
        serde_json::to_string(&without).unwrap()
    );
    assert!(text == plain, "S2: the .vtu differs beyond the two arrays");
}

#[test]
fn s3_uniform_stresses_with_heat_and_in_contact() {
    let heated = BLOCK
        .replace("components = [\"x\", \"y\", \"z\"]", "components = [\"x\"]")
        .replace("density = 7.8e3", "density = 7.8e3\nexpansion = 1.2e-5")
        .replace(
            "[loads.pull]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, 1.0e6]\n",
            "[constraints.end]\nset = \"xmax\"\ncomponents = [\"x\"]\n\n[constraints.y]\nset = \"ymin\"\ncomponents = [\"y\"]\n\n\
             [constraints.z]\nset = \"zmin\"\ncomponents = [\"z\"]\n\n[temperature]\nreference = 293.15\nuniform = 393.15\n",
        );
    let (r, _) = run(&scratch("s3-heat"), &format!("{heated}{TABLE}"));
    let place = &r["stress_error"]["largest_stress"];
    println!("S3 heat {place:#}");
    below(
        "S3 heat, stress",
        (number(place, "von_mises") / 2.4e8 - 1.0).abs(),
        1e-9,
    );
    below("S3 heat", number(place, "relative"), 1e-10);

    let two = r#"
[bodies.one]
element = "hex8"
lengths = [1.0, 1.0, 1.0]
divisions = [3, 3, 3]

[bodies.two]
element = "hex8"
origin = [1.0, 0.0, 0.0]
lengths = [1.0, 1.0, 1.0]
divisions = [3, 3, 3]

[materials.metal]
youngs_modulus = 2.0e11
poisson_ratio = 0.0

[contacts.joint]
surfaces = ["two.xmin", "one.xmax"]
interference = 1.0e-6

[constraints.held]
set = "one.xmin"
components = ["x", "y", "z"]

[constraints.guide]
set = "two.xmax"
components = ["y", "z"]

[loads.press]
kind = "traction"
set = "two.xmax"
traction = [-1.0e8, 0.0, 0.0]

[output]
vtu = "result.vtu"
report = "result.json"

[stress_error]
limit = 0.05
"#;
    let (r, vtu) = run(&scratch("s3-contact"), two);
    let own = &r["stress_error"];
    println!("S3 contact {own:#}");
    assert_eq!(own["limit"], 0.05);
    let worst = values(&vtu, "stress_error_relative").into_iter().fold(0.0, f64::max);
    below("S3 contact", worst, 1e-6);
}

#[test]
fn f1_f2_the_smallest_safety_factor() {
    let (fixed, vtu) = run(&scratch("f1-static"), &format!("{BLOCK}{TABLE}"));
    let (r, field) = run(&scratch("f1"), &format!("{BLOCK}{STATES}{TABLE}"));
    let own = &r["stress_error"];
    println!("F1 {own:#}");
    let least = &own["smallest_safety_factor"];
    let node = least["node"].as_u64().unwrap() as usize;
    assert_eq!(least["node"], r["smallest_safety_factor"]["node"]);
    assert_eq!(least["safety_factor"], r["smallest_safety_factor"]["safety_factor"]);
    assert_eq!(least["findings"], fixed["stress_error"]["largest_stress"]["findings"]);
    let relative = values(&vtu, "stress_error_relative");
    let ratio = number(least, "safety_factor") / number(least, "safety_factor_with_error");
    below("F1", (ratio / (1.0 + relative[node]) - 1.0).abs(), 1e-9);
    assert_eq!(values(&field, "stress_error_relative").len(), relative.len());
    let names: Vec<&str> = own["states"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["pulled", "rest"]);

    let (r, field) = run(&scratch("f2"), &format!("{BLOCK}{VIBRATION}{TABLE}"));
    let least = &r["stress_error"]["smallest_safety_factor"];
    println!("F2 {:#}", r["stress_error"]);
    let (safety, with_error) = (
        number(least, "safety_factor"),
        number(least, "safety_factor_with_error"),
    );
    assert!(with_error > 0.0 && with_error <= safety, "F2: {with_error} of {safety}");
    assert_eq!(values(&field, "stress_error").len(), relative.len());
}

#[test]
fn r1_the_refusals() {
    let modal = "\n[analysis]\ntype = \"modal\"\n";
    let shells = "\n[shell_sections.skin]\nelement_set = \"all\"\nthickness = 0.01\nmaterial = \"metal\"\n";
    for (more, name) in [
        (modal, "modal"),
        ("\n[nonlinear]\n", "[nonlinear]"),
        (shells, "[shell_sections]"),
    ] {
        let text = format!("{BLOCK}{TABLE}{more}");
        let errors = SolidCase::parse_toml_in(&text, Path::new("."))
            .err()
            .unwrap_or_default();
        let own: Vec<&str> = errors
            .iter()
            .filter(|d| d.path == "stress_error")
            .map(|d| d.message.as_str())
            .collect();
        println!("R1 {name}: {own:?}");
        assert!(
            own.iter().any(|m| m.contains("does not apply") && m.contains(name)),
            "{errors:?}"
        );
    }
    let text = format!("{BLOCK}{TABLE}limit = 0.0\n");
    let errors = SolidCase::parse_toml_in(&text, Path::new("."))
        .err()
        .unwrap_or_default();
    assert!(errors.iter().any(|d| d.path == "stress_error.limit"), "{errors:?}");
}
