//! F-1068 (ADR 1028): the solid case's `[mass_properties]` request and the file it writes, and a motion's inertia taken
//! from a solid case's set (`rcfd_api::inertia_from`). Checks S1, S2, I1, R1, R2 and R4 of the registration; the closed
//! forms are those of its A1, A2 and A4.

use rcfd_api::inertia_from::{parse, resolve};
use rcfd_api::solid_case::{run_solid_case_any, SolidCase};
use rcfd_fem::mass::{set_mass_properties, MassProperties};
use serde_json::{json, Value};
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

const RHO: f64 = 7850.0;
const EXACT: f64 = 1e-12;
const KEY: &str = "motions.rotor.inertia_from";

/// The hollow cylinder of S1.
const HOLLOW: &str = r#"title = "hollow cylinder, Hex8 3 x 48 x 2, polar map"

[mesh]
source = "generator"
generator = "box"
element = "hex8"
origin = [0.02, 0.0, 0.0]
lengths = [0.04, 6.283185307179586, 0.025]
divisions = [3, 48, 2]

[mesh_map]
kind = "polar"

[materials.steel]
youngs_modulus = 2.0e11
poisson_ratio = 0.3
density = 7850.0

[constraints.zmin]
set = "zmin"
components = ["x", "y", "z"]

[analysis]
type = "modal"
modes = 2

[mass_properties]
sets = ["all"]
axis = [0.0, 0.0, 1.0]
origin = [0.05, 0.0, 0.0]
"#;

fn folder(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1068_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn write(dir: &Path, name: &str, text: &str) -> PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, text).unwrap();
    p
}

/// A2: the prism between the regular 48-gons of radii 0.02 and 0.06, height 0.025, axis z through the origin, z from 0.
fn annulus_48() -> MassProperties {
    let (r1, r2, h, n) = (0.02f64, 0.06f64, 0.025f64, 48usize);
    let t = 2.0 * PI / n as f64;
    let a = |r: f64| n as f64 / 2.0 * r * r * t.sin();
    let j = |r: f64| n as f64 * r.powi(4) * t.sin() * (2.0 + t.cos()) / 12.0;
    let (area, polar) = (a(r2) - a(r1), j(r2) - j(r1));
    let ixx = RHO * (h * polar / 2.0 + area * h.powi(3) / 12.0);
    MassProperties {
        mass: RHO * area * h,
        centre: [0.0, 0.0, h / 2.0],
        inertia: [[ixx, 0.0, 0.0], [0.0, ixx, 0.0], [0.0, 0.0, RHO * h * polar]],
    }
}

/// A1: the box of K1.
fn box_a1() -> MassProperties {
    let (o, l) = ([0.1, -0.2, 0.05], [0.3, 0.2, 0.5]);
    let m = RHO * l[0] * l[1] * l[2];
    MassProperties {
        mass: m,
        centre: [o[0] + l[0] / 2.0, o[1] + l[1] / 2.0, o[2] + l[2] / 2.0],
        inertia: [
            [m * (l[1] * l[1] + l[2] * l[2]) / 12.0, 0.0, 0.0],
            [0.0, m * (l[0] * l[0] + l[2] * l[2]) / 12.0, 0.0],
            [0.0, 0.0, m * (l[0] * l[0] + l[1] * l[1]) / 12.0],
        ],
    }
}

/// The registration's comparison (mass relative, centre against `scale`, tensor against the largest diagonal entry).
fn errors(got: &MassProperties, want: &MassProperties, scale: f64) -> [f64; 3] {
    let em = (got.mass - want.mass).abs() / want.mass;
    let ec = (0..3)
        .map(|i| (got.centre[i] - want.centre[i]).abs())
        .fold(0.0, f64::max)
        / scale;
    let imax = (0..3).map(|i| want.inertia[i][i]).fold(0.0, f64::max);
    let mut et: f64 = 0.0;
    for i in 0..3 {
        for j in 0..3 {
            et = et.max((got.inertia[i][j] - want.inertia[i][j]).abs() / imax);
        }
    }
    [em, ec, et]
}

fn from_json(entry: &Value) -> MassProperties {
    let f = |v: &Value| v.as_f64().unwrap();
    let v3 = |v: &Value| [f(&v[0]), f(&v[1]), f(&v[2])];
    MassProperties {
        mass: f(&entry["mass"]),
        centre: v3(&entry["centre"]),
        inertia: [
            v3(&entry["inertia"][0]),
            v3(&entry["inertia"][1]),
            v3(&entry["inertia"][2]),
        ],
    }
}

/// Runs S1's case into a fresh folder and returns the written file's first set entry.
fn run_hollow(tag: &str) -> (PathBuf, Value) {
    let dir = folder(tag);
    let case = write(&dir, "rotor.toml", HOLLOW);
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    run_solid_case_any(&case, Some(&out)).unwrap();
    let text = std::fs::read_to_string(out.join("mass_properties.json")).unwrap();
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["format"], "rcfd-solid-mass-properties/1");
    (dir, v["sets"][0].clone())
}

#[test]
fn s1_report_of_the_hollow_cylinder_case() {
    let (dir, entry) = run_hollow("s1");
    println!("S1 entry: {entry}");
    let got = from_json(&entry);
    let want = annulus_48();
    let e = errors(&got, &want, 0.12);
    let about = entry["inertia_about_axis"].as_f64().unwrap();
    let about_want = want.inertia[2][2] + want.mass * 0.05 * 0.05;
    let e_about = (about - about_want).abs() / about_want;
    println!(
        "S1 against the 48-gon annulus: mass {:e}, centre {:e}, tensor {:e}; about the axis {:e}",
        e[0], e[1], e[2], e_about
    );
    let case = SolidCase::load(dir.join("rotor.toml")).unwrap();
    let setup = case.build().unwrap();
    let lib = set_mass_properties(&setup.model, "all").unwrap();
    let bits = lib == got;
    println!("S1 equal bits to set_mass_properties of the built model: {bits}");
    assert_eq!(entry["set"], "all");
    assert_eq!(entry["materials"], json!(["materials.steel"]));
    assert!(e.iter().all(|&x| x <= EXACT) && e_about <= EXACT, "S1 above {EXACT:e}");
    assert!(bits, "S1 bits");
}

#[test]
fn s2_box_cases_report() {
    let want = box_a1();
    let mut ok = 0;
    for element in ["hex8", "tet4", "tet10"] {
        let text = format!(
            "[mesh]\nsource = \"generator\"\ngenerator = \"box\"\nelement = \"{element}\"\norigin = [0.1, -0.2, 0.05]\n\
             lengths = [0.3, 0.2, 0.5]\ndivisions = [3, 2, 4]\n\n[materials.steel]\nyoungs_modulus = 2.0e11\n\
             poisson_ratio = 0.3\ndensity = 7850.0\n\n[constraints.xmin]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
             [mass_properties]\nsets = [\"all\"]\n"
        );
        let case = SolidCase::parse_toml_in(&text, Path::new(".")).unwrap();
        let setup = case.build().unwrap();
        let got = case.set_mass_properties(&setup, "all").unwrap();
        let e = errors(&got, &want, 0.5);
        println!("S2 {element}: mass {:e}, centre {:e}, tensor {:e}", e[0], e[1], e[2]);
        if e.iter().all(|&x| x <= EXACT) {
            ok += 1;
        }
    }
    assert_eq!(ok, 3, "S2: {ok} of 3");
}

#[test]
fn i1_inertia_from_equals_the_report() {
    let (dir, entry) = run_hollow("i1");
    let spec = parse(&json!({"solid_case": "rotor.toml", "set": "all"}), KEY).unwrap();
    let got = resolve(&dir, &spec, [0.0, 0.0, 1.0], [0.05, 0.0, 0.0], KEY).unwrap();
    let reported = entry["inertia_about_axis"].as_f64().unwrap();
    let e = (got - reported).abs() / reported;
    println!("I1 inertia_from {got} against the report {reported}: relative {e:e}");
    assert!(e <= EXACT, "I1 above {EXACT:e}");
}

#[test]
fn r1_r2_density_refused_naming_the_material() {
    let dir = folder("r1");
    let text = HOLLOW.replace("density = 7850.0\n", "");
    let case = write(&dir, "rotor.toml", &text);
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let r1 = run_solid_case_any(&case, Some(&out));
    let d1 = r1.as_ref().err().cloned().unwrap_or_default();
    println!("R1: {d1:?}");
    let written = std::fs::read_dir(&out).unwrap().count();
    let r1_ok = d1.iter().any(|d| {
        d.path == "mass_properties.sets" && d.message.contains("materials.steel") && d.message.contains("density")
    }) && written == 0;
    let spec = parse(&json!({"solid_case": "rotor.toml", "set": "all"}), KEY).unwrap();
    let r2 = resolve(&dir, &spec, [0.0, 0.0, 1.0], [0.05, 0.0, 0.0], KEY);
    println!("R2: {r2:?}");
    let r2_ok = r2.as_ref().err().is_some_and(|d| {
        d.iter().any(|d| {
            d.path == format!("{KEY}.set") && d.message.contains("materials.steel") && d.message.contains("density")
        })
    });
    assert!(r1_ok, "R1 (files written: {written})");
    assert!(r2_ok, "R2");
}

#[test]
fn r4_refusals() {
    let dir = folder("r4");
    let mut ok = 0;
    let refused_at = |text: &str, path: &str, needles: &[&str]| -> bool {
        let r = SolidCase::parse_toml_in(text, &dir).and_then(|c| {
            let s = c.build()?;
            c.mass_properties_report(&s)
        });
        println!("R4 {path}: {r:?}");
        r.err().is_some_and(|d| {
            d.iter()
                .any(|d| d.path == path && needles.iter().all(|n| d.message.contains(n)))
        })
    };
    let base = HOLLOW.split("[mass_properties]").next().unwrap().to_string();
    // (a) to (d): the request.
    for (table, path, needles) in [
        ("sets = []\n", "mass_properties.sets", &[][..]),
        ("sets = [\"nope\"]\n", "mass_properties.sets", &["all"][..]),
        (
            "sets = [\"all\"]\naxis = [0.0, 0.0, 0.0]\n",
            "mass_properties.axis",
            &[][..],
        ),
        ("set = \"all\"\n", "mass_properties.set", &[][..]),
    ] {
        if refused_at(&format!("{base}[mass_properties]\n{table}"), path, needles) {
            ok += 1;
        }
    }
    // (e) to (g): inertia_from.
    write(&dir, "rotor.toml", HOLLOW);
    let e = parse(&json!({"solid_case": "rotor.toml", "sett": "all"}), KEY);
    println!("R4 (e): {e:?}");
    if e.err().is_some_and(|d| {
        d.iter()
            .any(|d| d.path == format!("{KEY}.sett") && d.message.contains("solid_case") && d.message.contains("set"))
    }) {
        ok += 1;
    }
    for (spec, path, needle) in [
        (
            json!({"solid_case": "missing.toml", "set": "all"}),
            format!("{KEY}.solid_case"),
            "missing.toml",
        ),
        (
            json!({"solid_case": "rotor.toml", "set": "nope"}),
            format!("{KEY}.set"),
            "all",
        ),
    ] {
        let r = resolve(&dir, &parse(&spec, KEY).unwrap(), [0.0, 0.0, 1.0], [0.0; 3], KEY);
        println!("R4 {path}: {r:?}");
        if r.err()
            .is_some_and(|d| d.iter().any(|d| d.path == path && d.message.contains(needle)))
        {
            ok += 1;
        }
    }
    assert_eq!(ok, 7, "R4: {ok} of 7");
}
