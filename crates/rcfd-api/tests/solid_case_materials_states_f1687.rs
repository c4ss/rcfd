//! F-1687 (ADR 1771): the entries of each material and body beside `[fatigue.states]` with what F-1656 and F-1665 brought:
//! bodies with strengths of their own (F for bodies), bodies in contact, and different materials that share nodes. The
//! values are compared with the bar formulas by hand; the smallest safety of the part is that of one of its materials.

use rcfd_api::solid_case::run_solid_case_any;
use rcfd_fem::builders::hex_box;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use serde_json::Value;
use std::path::Path;

const B: f64 = -0.09;
const DESIGN: f64 = 1e6;
const STRONG: [f64; 3] = [900e6, 600e6, 400e6];
const WEAK: [f64; 3] = [250e6, 300e6, 150e6];

fn run(tag: &str, halves: bool, tables: &str) -> (Value, String) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1687s").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("out")).unwrap();
    let mut text = String::new();
    if halves {
        let mut m = hex_box([0.0; 3], [2.0, 1.0, 1.0], [4, 2, 2]).unwrap();
        let left = |e: &usize| m.element_nodes(*e).iter().all(|&a| m.nodes()[a][0] < 1.1);
        let (left, right): (Vec<usize>, Vec<usize>) = (0..m.n_elements()).partition(left);
        m.add_element_set("left", left).unwrap();
        m.add_element_set("right", right).unwrap();
        let native = NativeMesh {
            solid: Some(m),
            ..Default::default()
        };
        write_file(dir.join("m.rcfdmesh"), &native).unwrap();
        text += "[mesh]\nsource = \"file\"\nfile = \"m.rcfdmesh\"\n\n";
    }
    text += tables;
    text += &format!(
        "[fatigue]\nfrequency = 10.0\nfatigue_exponent = {B:?}\ndesign_life = {DESIGN:?}\n\n[temperature]\nreference = 300.0\n\
         uniform = 300.0\n\n{}{}[output]\nvtu = \"r.vtu\"\nreport = \"r.json\"\n",
        strengths("strong", STRONG),
        strengths("weak", WEAK)
    );
    std::fs::write(dir.join("case.toml"), &text).unwrap();
    let out = dir.join("out");
    run_solid_case_any(dir.join("case.toml"), Some(&out)).unwrap_or_else(|d| panic!("{tag}: {d:?}\n{text}"));
    let report = serde_json::from_str(&std::fs::read_to_string(out.join("r.json")).unwrap()).unwrap();
    (report, std::fs::read_to_string(out.join("r.vtu")).unwrap())
}

fn strengths(name: &str, s: [f64; 3]) -> String {
    let mut t = format!("[temperature.materials.{name}]\ntemperatures = [200.0, 400.0]\n");
    for (key, s) in ["fatigue_strength", "ultimate_strength", "yield_strength"]
        .iter()
        .zip(s)
    {
        t += &format!("{key} = [{s:?}, {s:?}]\n");
    }
    t + "\n"
}

fn material(name: &str, set: &str, e: f64) -> String {
    format!("[materials.{name}]\nelement_set = \"{set}\"\nyoungs_modulus = {e:?}\npoisson_ratio = 0.0\ndensity = 7850.0\n\n")
}

fn held(set: &str, components: &[&str]) -> String {
    let name = set.replace('.', "_");
    format!("[constraints.{name}]\nset = \"{set}\"\ncomponents = {components:?}\n\n")
}

fn load(name: &str, set: &str, stress: f64) -> String {
    format!("[loads.{name}]\nkind = \"traction\"\nset = \"{set}\"\ntraction = [{stress:?}, 0.0, 0.0]\n\n")
}

/// The factor for a stress that goes from 0 to `s`; pressure counts without a mean stress.
fn factor(s: f64, [sigma_f, ultimate, _]: [f64; 3]) -> f64 {
    let allowed = sigma_f * (2.0 * DESIGN).powf(B);
    allowed / (0.5 * s.abs() + allowed * 0.5 * s.max(0.0) / ultimate)
}

fn close(name: &str, got: &Value, want: f64, limit: f64) {
    let far = got.as_f64().map_or(f64::INFINITY, |g| ((g - want) / want).abs());
    println!("{name}: {got}, by hand {want:e}, {far:.1e} (limit {limit:e})");
    assert!(far <= limit, "{name}: {got} against {want}");
}

/// The entry `m` of a material or a body has the stress and both safeties by hand.
fn judged(m: &Value, stress: f64, strength: [f64; 3], limit: f64) {
    close("stress", &m["von_mises_max"]["value"], stress.abs(), limit);
    assert_eq!(m["von_mises_max"]["state"], "loaded");
    close(
        "fatigue",
        &m["smallest_safety_factor"]["safety_factor"],
        factor(stress, strength),
        limit,
    );
    close("sigma_f", &m["smallest_safety_factor"]["sigma_f"], strength[0], limit);
    let yielding = &m["smallest_yield_safety_factor"]["safety_factor"];
    close("yield", yielding, strength[2] / stress.abs(), limit);
}

#[test]
fn f_bodies_with_strengths_of_their_own() {
    let mut text = String::from(
        "[bodies.one]\nlengths = [1.0, 0.2, 0.2]\ndivisions = [4, 1, 1]\n\n\
         [bodies.two]\norigin = [0.0, 1.0, 0.0]\nlengths = [1.0, 0.2, 0.2]\ndivisions = [3, 1, 1]\n\n",
    );
    text += &(material("strong", "one.all", 2e11) + &material("weak", "two.all", 7e10));
    text += &(held("one.xmin", &["x", "y", "z"]) + &held("two.xmin", &["x", "y", "z"]));
    text += &(load("first", "one.xmax", 100e6) + &load("second", "two.xmax", 35e6));
    text += "[fatigue.states]\nloaded = [\"first\", \"second\"]\nrest = [\"temperature\"]\n\n";
    let (report, vtu) = run("bodies", false, &text);
    for list in ["materials", "bodies"] {
        judged(&report[list][0], 100e6, STRONG, 1e-9);
        judged(&report[list][1], 35e6, WEAK, 1e-9);
    }
    assert_eq!(report["smallest_safety_factor"]["material"], "weak");
    assert_eq!(report["smallest_yield_safety_factor"]["material"], "strong");
    assert!(vtu.contains("Name=\"body:two\""));
}

#[test]
fn f_bodies_in_contact() {
    let mut text = String::from(
        "[bodies.one]\nlengths = [1.0, 0.2, 0.2]\ndivisions = [4, 2, 2]\n\n\
         [bodies.two]\norigin = [1.0, 0.0, 0.0]\nlengths = [1.0, 0.2, 0.2]\ndivisions = [3, 2, 2]\n\n",
    );
    text += &(material("strong", "one.all", 2e11) + &material("weak", "two.all", 7e10));
    text += &(held("one.xmin", &["x", "y", "z"]) + &held("two.ymin", &["y"]) + &held("two.zmin", &["z"]));
    text += &(load("press", "two.xmax", -30e6) + &load("touch", "two.xmax", -1e3));
    text += "[contacts.joint]\nsurfaces = [\"one.xmax\", \"two.xmin\"]\n\n";
    text += "[fatigue.states]\nloaded = [\"press\", \"touch\"]\nrest = [\"touch\", \"temperature\"]\n\n";
    let (report, _) = run("contact", false, &text);
    // 1 kPa in both states is a share of 3e-5 of the stress
    for list in ["materials", "bodies"] {
        judged(&report[list][0], -30e6, STRONG, 1e-4);
        judged(&report[list][1], -30e6, WEAK, 1e-4);
    }
    assert_eq!(report["smallest_safety_factor"]["material"], "weak");
}

#[test]
fn f_materials_that_share_nodes() {
    let mut text = material("strong", "left", 2e11) + &material("weak", "right", 7e10);
    text += &held("xmin", &["x", "y", "z"]);
    text += &load("pull", "xmax", 50e6);
    text += "[fatigue.states]\nloaded = [\"pull\"]\nrest = [\"temperature\"]\n\n";
    let (report, _) = run("shared", true, &text);
    judged(&report["materials"][0], 50e6, STRONG, 1e-9);
    judged(&report["materials"][1], 50e6, WEAK, 1e-9);
    for key in [
        "smallest_safety_factor",
        "smallest_yield_safety_factor",
        "largest_damage",
    ] {
        assert_eq!(report[key]["material"], "weak", "{key}");
    }
    let whole = &report["smallest_safety_factor"]["safety_factor"];
    assert_eq!(
        whole,
        &report["materials"][1]["smallest_safety_factor"]["safety_factor"]
    );
}
