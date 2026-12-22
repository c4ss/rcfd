//! F-1040 (ADR 1288 addendum 2, S3 to S6): `rcfd solid` on cases with shell sections names what it leaves out (the
//! `orientation` of a homogeneous section, the stress of solid elements) and refuses the keys that do not apply.

use serde_json::Value;
use std::path::PathBuf;
use std::process::Command;

/// A plate `[0, 1]^2` of 2 x 2 quadrilaterals at z = 0 (`plate`) and a box of 4 x 1 x 1 hexahedra from z = 1 (`box`), apart.
fn mesh() -> String {
    let (mut nodes, mut cells, mut n) = (String::new(), String::new(), 0);
    let mut put = |x: f64, y: f64, z: f64| {
        n += 1;
        nodes += &format!("{n} {x:?} {y:?} {z:?}\n");
    };
    for j in 0..3 {
        for i in 0..3 {
            put(0.5 * i as f64, 0.5 * j as f64, 0.0);
        }
    }
    for i in 0..5 {
        for (y, z) in [(0.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0)] {
            put(0.25 * i as f64, y, z);
        }
    }
    for (e, a) in [1, 2, 4, 5].into_iter().enumerate() {
        cells += &format!("{} 3 2 1 1 {a} {} {} {}\n", e + 1, a + 1, a + 4, a + 3);
    }
    for i in 0..4 {
        let ids: Vec<String> = (10 + 4 * i..18 + 4 * i).map(|k| k.to_string()).collect();
        cells += &format!("{} 5 2 2 2 {}\n", i + 5, ids.join(" "));
    }
    format!("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n2\n2 1 \"plate\"\n3 2 \"box\"\n$EndPhysicalNames\n$Nodes\n29\n{nodes}$EndNodes\n$Elements\n8\n{cells}$EndElements\n")
}

const ALONE: &str = "excluded_sets = [\"box\"]\n";
const STEEL: &str = "\n[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n";
const THICK: &str = "\n[shell_sections.a]\nelement_set = \"plate\"\nthickness = 0.01\nmaterial = \"steel\"\n";
const BOX: &str =
    "\n[materials.of_box]\nelement_set = \"box\"\nyoungs_modulus = 1.0e9\npoisson_ratio = 0.3\ndensity = 1000.0\n";
const PLY: &str = "\n[orthotropic_materials.ud]\nyoungs_moduli = [10.0e9, 4.0e9, 4.0e9]\npoisson_ratios = [0.35, 0.35, 0.45]\nshear_moduli = [1.6e9, 1.6e9, 1.4e9]\ndensity = 1400.0\naxes = \"global\"\n";
const LAYUP: &str =
    "\n[shell_sections.a]\nelement_set = \"plate\"\nplies = [{ material = \"ud\", thickness = 0.01, angle = 0.0 }]\n";

/// The case on the mesh with `keys` in `[mesh]` and `tables`, each part held at x = 0.
fn case(keys: &str, tables: &str) -> String {
    let set = |name: &str, lo: f64, hi: f64| {
        format!("\n[node_sets.{name}]\nbox_min = [-1.0e-6, -9.0, {lo:?}]\nbox_max = [1.0e-6, 9.0, {hi:?}]\n\n[constraints.{name}]\nset = \"{name}\"\ncomponents = [\"x\", \"y\", \"z\"]\n")
    };
    let mut t = format!("[mesh]\nsource = \"file\"\nfile = \"m.msh\"\n{keys}{tables}");
    t += &(set("root", -0.5, 0.5) + "rotations = [\"x\", \"y\", \"z\"]\n");
    if keys != ALONE {
        t += &set("foot", 0.5, 9.0);
    }
    t + "\n[loads.gravity]\nkind = \"gravity\"\nacceleration = [0.0, 0.0, -9.81]\n\n[output]\nvtu = \"\"\nreport = \"\"\n"
}

/// The exit code, the reply of `--json` and the error stream without it.
fn solid(tag: &str, text: &str) -> (i32, Value, String) {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1040-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("m.msh"), mesh()).unwrap();
    std::fs::write(dir.join("case.toml"), text).unwrap();
    let run = |more: &[&str]| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd"));
        c.arg("solid").arg(dir.join("case.toml")).args(more).output().unwrap()
    };
    let (j, plain) = (run(&["--json"]), run(&[]));
    let reply: Value = serde_json::from_slice(&j.stdout).unwrap_or_default();
    let err = String::from_utf8_lossy(&plain.stderr).into_owned();
    println!(
        "{tag}: exit {:?}, warnings {}, diagnostics {}\n  stderr {err}",
        j.status.code(),
        reply["warnings"],
        reply["diagnostics"]
    );
    (j.status.code().unwrap(), reply, err)
}

/// The one warning of the report, when `--json` and the error stream give the same one; `None` with no warning anywhere.
fn warning(tag: &str, text: &str) -> Option<String> {
    let (code, reply, err) = solid(tag, text);
    assert_eq!(code, 0, "{tag}: {reply}");
    let list = reply["report"]["warnings"].as_array().cloned().unwrap_or_default();
    assert_eq!(reply["warnings"].as_array(), Some(&list), "{tag}: --json");
    assert_eq!(err.matches("warning: ").count(), list.len(), "{tag}: the error stream");
    assert!(list.len() < 2, "{tag}: {list:?}");
    let w = list.first()?.as_str().unwrap().to_string();
    assert!(err.contains(&w), "{tag}: the error stream");
    Some(w)
}

/// Whether the case is refused at `path`, on the line that starts with `line`.
fn refused(tag: &str, text: &str, path: &str, line: &str) -> bool {
    let (code, reply, _) = solid(tag, text);
    let list = reply["diagnostics"].as_array().cloned().unwrap_or_default();
    let at = |d: &Value| {
        d["line"]
            .as_u64()
            .and_then(|l| text.lines().nth(l as usize - 1))
            .unwrap_or("")
            .starts_with(line)
    };
    code != 0 && list.iter().any(|d| d["path"] == path && at(d))
}

#[test]
fn s3_an_orientation_without_effect_is_named() {
    let tables = STEEL.to_string() + THICK;
    let with = warning(
        "s3a",
        &case(ALONE, &(tables.clone() + "orientation = [1.0, 0.0, 0.0]\n")),
    );
    let without = warning("s3b", &case(ALONE, &tables));
    println!("S3: {with:?}; without the key {without:?}");
    assert!(with.is_some_and(|w| w.contains("shell_sections.a.orientation")) && without.is_none());
}

#[test]
fn s4_the_missing_stress_of_solids_is_named() {
    let beside = warning("s4a", &case("", &(STEEL.to_string() + BOX + THICK)));
    let alone = warning("s4b", &case(ALONE, &(STEEL.to_string() + BOX + THICK)));
    println!("S4: {beside:?}; the plate alone {alone:?}");
    assert!(beside.is_some_and(|w| w.contains("4 elements")) && alone.is_none());
}

#[test]
fn s5_the_axes_of_a_ply_material_are_refused() {
    let only = refused(
        "s5a",
        &case(ALONE, &(PLY.to_string() + LAYUP)),
        "orthotropic_materials.ud.axes",
        "axes =",
    );
    let (code, _, _) = solid("s5b", &case("", &(PLY.to_string() + "element_set = \"box\"\n" + LAYUP)));
    println!("S5: refused {only}; with its own set exit {code}");
    assert!(only && code == 0);
}

#[test]
fn s6_quadratic_with_shells_is_refused() {
    let text = case("quadratic = true\n", &(STEEL.to_string() + BOX + THICK));
    let ok = refused("s6", &text, "mesh.quadratic", "quadratic =");
    println!("S6: {ok}");
    assert!(ok);
}
