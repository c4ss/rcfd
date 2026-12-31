//! F-1687 (ADR 1771): a solid result says which material, body and element set a cell has (A to D), and the largest stress
//! and the smallest safeties of each material and body (E to I); a case with one material has none of it (J). The values
//! are compared with Hooke's law by hand. Every value is printed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidOutcome};
use rcfd_fem::builders::hex_box;
use rcfd_fem::mesh::FaceRef;
use rcfd_fem::{ElementKind, SolidMesh};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_post::solid_output::solid_vtu_string;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const E1: f64 = 2e11;
const E2: f64 = 7e10;
const PULL: f64 = 1e-6;
const B: f64 = -0.09;
const DESIGN: f64 = 1e6;
/// `sigma_f`, ultimate and yield strength of the strong and the weak material.
const STRONG: [f64; 3] = [900e6, 600e6, 400e6];
const WEAK: [f64; 3] = [250e6, 300e6, 150e6];

/// The body 2 x 1 x 1 of 4 x 2 x 2 Hex8 with an element set for each entry of `sets`: the elements whose middle has its x
/// inside the range, the first so many of them if a number is given.
fn body(sets: &[(&str, f64, f64, usize)]) -> SolidMesh {
    let mut m = hex_box([0.0; 3], [2.0, 1.0, 1.0], [4, 2, 2]).unwrap();
    let middle: Vec<f64> = (0..m.n_elements())
        .map(|e| m.element_nodes(e).iter().map(|&a| m.nodes()[a][0]).sum::<f64>() / 8.0)
        .collect();
    for (name, from, to, count) in sets {
        let inside = (0..middle.len()).filter(|&e| middle[e] > *from && middle[e] < *to);
        m.add_element_set(name, inside.take(*count).collect()).unwrap();
    }
    m
}

const HALVES: [(&str, f64, f64, usize); 2] = [("left", 0.0, 1.0, 99), ("right", 1.0, 2.0, 99)];

fn scratch(tag: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1687").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("out")).unwrap();
    dir
}

/// Runs a case; `mesh`: the mesh of a case without `[bodies]`. The run, its report file and its `.vtu`.
fn run(tag: &str, mesh: Option<SolidMesh>, tables: &str) -> (CaseRun, Value, String) {
    let dir = scratch(tag);
    let mut text = String::new();
    if let Some(m) = mesh {
        let native = NativeMesh {
            solid: Some(m),
            ..Default::default()
        };
        write_file(dir.join("m.rcfdmesh"), &native).unwrap();
        text += "[mesh]\nsource = \"file\"\nfile = \"m.rcfdmesh\"\n\n";
    }
    text += tables;
    text += "\n[output]\nvtu = \"r.vtu\"\nreport = \"r.json\"\n";
    std::fs::write(dir.join("case.toml"), &text).unwrap();
    let out = dir.join("out");
    let r = run_solid_case_any(dir.join("case.toml"), Some(&out)).unwrap_or_else(|d| panic!("{tag}: {d:?}\n{text}"));
    let report = serde_json::from_str(&std::fs::read_to_string(out.join("r.json")).unwrap()).unwrap();
    (r, report, std::fs::read_to_string(out.join("r.vtu")).unwrap())
}

/// The numbers of the array after the first `mark` in the file.
fn numbers(vtu: &str, mark: &str) -> Vec<f64> {
    let rest = vtu.split(mark).nth(1).unwrap_or_else(|| panic!("no {mark}"));
    let (_, rest) = rest.split_once('>').unwrap();
    let body = rest.split('<').next().unwrap();
    body.split_whitespace().map(|x| x.parse().unwrap()).collect()
}

fn cells(vtu: &str, name: &str) -> Vec<usize> {
    let block = &vtu[vtu.find("<CellData>").unwrap()..vtu.find("</CellData>").unwrap()];
    let found = numbers(block, &format!("Name=\"{name}\""));
    found.into_iter().map(|x| x as usize).collect()
}

/// The names of the numbers of the array `of` as the file has them.
fn names(vtu: &str, of: &str) -> Vec<(String, usize)> {
    let block = vtu
        .split("<FieldData>")
        .nth(1)
        .map_or("", |b| b.split("</FieldData>").next().unwrap());
    let named = block.lines().filter_map(|l| {
        let name = l
            .split("Name=\"")
            .nth(1)?
            .split('"')
            .next()?
            .strip_prefix(&format!("{of}:"))?;
        Some((name.to_string(), l.split('>').nth(1)?.split('<').next()?.parse().ok()?))
    });
    named.collect()
}

fn pairs(list: &[(&str, usize)]) -> Vec<(String, usize)> {
    list.iter().map(|(n, k)| (n.to_string(), *k)).collect()
}

/// The x of the middle of each cell, from the places of its nodes in the file.
fn middles(vtu: &str) -> Vec<f64> {
    let points = numbers(&vtu[vtu.find("<Points>").unwrap()..], "<DataArray");
    let nodes = numbers(vtu, "Name=\"connectivity\"");
    let x = |c: &[f64]| c.iter().map(|&n| points[3 * n as usize]).sum::<f64>() / 8.0;
    nodes.chunks(8).map(x).collect()
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

fn close(name: &str, got: &Value, want: f64) {
    let far = ((number(got) - want) / want).abs();
    println!("{name}: {got}, by hand {want:e}, {far:.1e} (limit 1e-9)");
    assert!(far <= 1e-9, "{name}: {got} against {want}");
}

fn material(name: &str, set: &str, e: f64) -> String {
    format!("[materials.{name}]\nelement_set = \"{set}\"\nyoungs_modulus = {e:?}\npoisson_ratio = 0.0\ndensity = 7850.0\n\n")
}

fn held(name: &str, set: &str, component: &str, value: f64) -> String {
    format!("[constraints.{name}]\nset = \"{set}\"\ncomponents = [\"{component}\"]\nvalue = {value:?}\n\n")
}

/// The left half of 2e11 Pa beside the right one of 7e10 Pa, stretched along y: `E * PULL` in each.
fn side_by_side(names: [&str; 2]) -> String {
    material(names[0], "left", E1)
        + &material(names[1], "right", E2)
        + &held("a", "xmin", "x", 0.0)
        + &held("b", "zmin", "z", 0.0)
        + &held("c", "ymin", "y", 0.0)
        + &held("d", "ymax", "y", PULL)
}

#[test]
fn a_b_the_file_names_the_material_of_each_cell_and_keeps_the_rest() {
    let (r, report, vtu) = run("a", Some(body(&HALVES)), &side_by_side(["steel", "alloy"]));
    // by name: alloy 1, steel 2
    let want: Vec<usize> = middles(&vtu).iter().map(|&x| if x < 1.0 { 2 } else { 1 }).collect();
    assert_eq!(want.len(), 16);
    assert_eq!(cells(&vtu, "material"), want);
    assert_eq!(names(&vtu, "material"), pairs(&[("alloy", 1), ("steel", 2)]));
    assert_eq!(names(&vtu, "element_set"), pairs(&[("left", 1), ("right", 2)]));
    let list = report["materials"].as_array().unwrap();
    for (m, (number, name, set)) in list.iter().zip([(1, "alloy", "right"), (2, "steel", "left")]) {
        assert_eq!(m["number"], number);
        assert_eq!(m["name"], name);
        assert_eq!(m["element_set"], set);
        assert_eq!(m["elements"], 8);
    }
    assert_eq!(list.len(), 2);
    assert!(report["bodies"].is_null() && !vtu.contains("Name=\"body\""));

    // B: without the additions the file is that of the writer
    let CaseRun::Solid(r) = r else { panic!("not static") };
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    let (head, rest) = vtu.split_once("<FieldData>\n").unwrap();
    let rest = rest.split_once("</FieldData>\n").unwrap().1;
    let start = rest.find("<DataArray type=\"Int32\" Name=\"material\"").unwrap();
    let end = rest.find("</CellData>").unwrap();
    let before = format!("{head}{}{}", &rest[..start], &rest[end..]);
    assert!(
        before == solid_vtu_string(&r.setup.model, result).unwrap(),
        "other bytes"
    );
}

#[test]
fn c_sets_that_overlap() {
    let sets = [
        ("left", 0.0, 1.0, 99),
        ("mid", 1.0, 1.5, 99),
        ("tip", 1.5, 2.0, 99),
        ("core", 0.0, 1.0, 2),
    ];
    let tables = material("a", "left", E1) + &material("b", "mid", E2) + &material("c", "tip", E2);
    let tables = tables + &held("x", "xmin", "x", 0.0) + &held("y", "ymin", "y", 0.0) + &held("z", "zmin", "z", 0.0);
    let load = "[loads.end]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [1.0e6, 0.0, 0.0]\n";
    let (_, report, vtu) = run("c", Some(body(&sets)), &(tables + load));
    // core (2 cells), mid and tip (4 each) get numbers; left (8) meets core and keeps an array of its own
    let x = middles(&vtu);
    let mut left = 0;
    let numbered = x.iter().map(|&x| {
        left += usize::from(x < 1.0);
        match x {
            x if x < 1.0 => usize::from(left <= 2),
            x if x < 1.5 => 2,
            _ => 3,
        }
    });
    assert_eq!(cells(&vtu, "element_set"), numbered.collect::<Vec<_>>());
    let inside: Vec<usize> = x.iter().map(|&x| usize::from(x < 1.0)).collect();
    assert_eq!(cells(&vtu, "element_set:left"), inside);
    assert_eq!(
        names(&vtu, "element_set"),
        pairs(&[("core", 1), ("mid", 2), ("tip", 3)])
    );
    let want = json!({"numbers": {"core": 1, "mid": 2, "tip": 3}, "own_arrays": ["left"]});
    assert_eq!(report["element_sets"], want);
}

/// Two bodies apart, `one` of the strong and `two` of the weak material, held for a pull along x.
fn two_bars() -> String {
    let mut s = String::from(
        "[bodies.one]\nlengths = [1.0, 0.2, 0.2]\ndivisions = [4, 1, 1]\n\n\
         [bodies.two]\norigin = [0.0, 1.0, 0.0]\nlengths = [1.0, 0.2, 0.2]\ndivisions = [3, 1, 1]\n\n",
    );
    s += &material("strong", "one.all", E1);
    s += &material("weak", "two.all", E2);
    for body in ["one", "two"] {
        for c in ["x", "y", "z"] {
            s += &held(&format!("{body}_{c}"), &format!("{body}.{c}min"), c, 0.0);
        }
    }
    s
}

/// The same as one mesh: a box without its middle layer, so the bars `one` and `two` share no node; held at x = 0.
fn bars() -> (SolidMesh, String) {
    let whole = hex_box([0.0; 3], [1.0, 3.0, 1.0], [4, 3, 1]).unwrap();
    let mut m = SolidMesh::new(whole.nodes().to_vec()).unwrap();
    // elements 0 to 3 lie at y < 1, 8 to 11 at y > 2
    let kept = (0..4).chain(8..12).flat_map(|e| whole.element_nodes(e)).copied();
    m.add_block(ElementKind::Hex8, kept.collect()).unwrap();
    m.add_node_set("xmin", whole.node_set("xmin").unwrap().to_vec())
        .unwrap();
    let ends = whole.surface_set("xmax").unwrap();
    for (name, first) in [("one", 0), ("two", 4)] {
        m.add_element_set(name, (first..first + 4).collect()).unwrap();
        let end = FaceRef {
            element: first + 3,
            face: ends[0].face,
        };
        m.add_surface_set(&format!("{name}.xmax"), vec![end]).unwrap();
    }
    let hold = "[constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n";
    (m, material("strong", "one", E1) + &material("weak", "two", E2) + hold)
}

fn pulled(name: &str, body: &str, stress: f64) -> String {
    format!("[loads.{name}]\nkind = \"traction\"\nset = \"{body}.xmax\"\ntraction = [{stress:?}, 0.0, 0.0]\n\n")
}

/// The factor on amplitude `a` and mean `m` with Goodman.
fn goodman(a: f64, m: f64, [sigma_f, ultimate, _]: [f64; 3]) -> f64 {
    let s = sigma_f * (2.0 * DESIGN).powf(B);
    s / (a + s * m / ultimate)
}

fn strengths(name: &str, [sigma_f, ultimate, yielding]: [f64; 3]) -> String {
    format!(
        "[temperature.materials.{name}]\ntemperatures = [200.0, 400.0]\nfatigue_strength = [{sigma_f:?}, {sigma_f:?}]\n\
         ultimate_strength = [{ultimate:?}, {ultimate:?}]\nyield_strength = [{yielding:?}, {yielding:?}]\n\n"
    )
}

fn states(list: &str) -> String {
    format!(
        "[fatigue]\nfrequency = 10.0\nfatigue_exponent = {B:?}\ndesign_life = {DESIGN:?}\n\n[fatigue.states]\n{list}\n\n\
         [temperature]\nreference = 300.0\nuniform = 300.0\n\n"
    )
}

#[test]
fn d_two_bodies() {
    let (s1, s2) = (100e6, 35e6);
    let text = two_bars() + &pulled("first", "one", s1) + &pulled("second", "two", s2);
    let (_, report, vtu) = run("d", None, &text);
    // the bodies lie in the order of the elements, 4 and 3 cells
    assert_eq!(cells(&vtu, "body"), [1, 1, 1, 1, 2, 2, 2]);
    assert_eq!(cells(&vtu, "material"), [1, 1, 1, 1, 2, 2, 2]);
    assert_eq!(names(&vtu, "body"), pairs(&[("one", 1), ("two", 2)]));
    assert!(
        !vtu.contains("element_set"),
        "the set of a whole body is no set of its own"
    );
    for (k, (name, of, stress)) in [("one", "strong", s1), ("two", "weak", s2)].into_iter().enumerate() {
        let b = &report["bodies"][k];
        assert_eq!((&b["name"], &b["materials"]), (&json!(name), &json!([of])));
        for m in [b, &report["materials"][k]] {
            close("largest stress", &m["von_mises_max"]["value"], stress);
            assert_eq!(number(&m["von_mises_max"]["position"][1]) > 0.5, k == 1);
        }
    }
}

#[test]
fn f_each_material_has_its_own_strengths() {
    let (s1, s2) = (100e6, 35e6);
    let (mesh, tables) = bars();
    let text = tables
        + &pulled("first", "one", s1)
        + &pulled("second", "two", s2)
        + &states("loaded = [\"first\", \"second\"]\nrest = [\"temperature\"]")
        + &strengths("strong", STRONG)
        + &strengths("weak", WEAK);
    let (_, report, _) = run("f", Some(mesh), &text);
    println!("{report:#}");
    for (k, (stress, strength)) in [(s1, STRONG), (s2, WEAK)].into_iter().enumerate() {
        let m = &report["materials"][k];
        close("largest stress", &m["von_mises_max"]["value"], stress);
        assert_eq!(m["von_mises_max"]["state"], "loaded");
        // each bar lies on its own side of y = 1.5
        assert_eq!(number(&m["von_mises_max"]["position"][1]) > 1.5, k == 1);
        let least = &m["smallest_safety_factor"];
        close(
            "fatigue",
            &least["safety_factor"],
            goodman(0.5 * stress, 0.5 * stress, strength),
        );
        close("sigma_f", &least["sigma_f"], strength[0]);
        assert_eq!(least["states"], json!(["loaded", "rest"]));
        let yielding = &m["smallest_yield_safety_factor"];
        close("yield", &yielding["safety_factor"], strength[2] / stress);
        assert_eq!(yielding["state"], "loaded");
    }
    // fatigue is decided in the material with the smaller stress, yield in the other one
    let weak = &report["smallest_safety_factor"];
    assert_eq!(weak["material"], "weak");
    assert_eq!(report["largest_damage"]["material"], "weak");
    close(
        "fatigue of the part",
        &weak["safety_factor"],
        goodman(0.5 * s2, 0.5 * s2, WEAK),
    );
    let strong = &report["smallest_yield_safety_factor"];
    assert_eq!(strong["material"], "strong");
    close("yield of the part", &strong["safety_factor"], STRONG[2] / s1);
}

#[test]
fn e_the_largest_stress_of_each_material() {
    for (tag, given) in [("e1", ["a", "b"]), ("e2", ["b", "a"])] {
        let (_, report, _) = run(tag, Some(body(&HALVES)), &side_by_side(given));
        for m in report["materials"].as_array().unwrap() {
            let (stress, left) = if m["name"] == given[0] {
                (E1 * PULL, true)
            } else {
                (E2 * PULL, false)
            };
            close("nodes", &m["von_mises_max"]["value"], stress);
            close("cells", &m["element_von_mises_max"]["value"], stress);
            let x = number(&m["von_mises_max"]["position"][0]);
            assert!(if left { x <= 1.0 } else { x >= 1.0 }, "{m}");
        }
        assert_eq!(report["stress"]["von_mises_max_material"], given[0]);
        assert_eq!(report["stress"]["element_von_mises_max_material"], given[0]);
        close("whole", &report["stress"]["von_mises_max"], E1 * PULL);
    }
}

#[test]
fn g_mean_and_alternating_loads() {
    let given = [("strong", 60e6, 40e6), ("weak", 20e6, 15e6)];
    let (mesh, mut text) = bars();
    for (body, (_, mean, swing)) in ["one", "two"].iter().zip(given) {
        text += &pulled(&format!("mean_{body}"), body, mean);
        text += &pulled(&format!("swing_{body}"), body, swing);
    }
    text += &format!(
        "[fatigue]\nmean_loads = [\"mean_one\", \"mean_two\"]\nalternating_loads = [\"swing_one\", \"swing_two\"]\n\
         frequency = 1.0e-3\nfatigue_strength = {:?}\nultimate_strength = {:?}\nfatigue_exponent = {B:?}\n\
         design_life = {DESIGN:?}\n",
        STRONG[0], STRONG[1]
    );
    let (_, report, _) = run("g", Some(mesh), &text);
    for (m, (name, mean, swing)) in report["materials"].as_array().unwrap().iter().zip(given) {
        assert_eq!(m["name"], name);
        close(
            name,
            &m["smallest_safety_factor"]["safety_factor"],
            goodman(swing, mean, STRONG),
        );
        close("mean", &m["von_mises_max"]["value"], mean);
        assert_eq!(m["von_mises_max"]["state"], "mean_loads");
    }
    assert_eq!(report["largest_damage"]["material"], "strong");
}

#[test]
fn h_equal_stiffness_and_other_strengths() {
    let hold = held("x", "xmin", "x", 0.0) + &held("y", "ymin", "y", 0.0) + &held("z", "zmin", "z", 0.0);
    let tables = |load: &str, list: &str| {
        material("a", "left", E1)
            + &material("b", "right", E1)
            + &hold
            + load
            + &states(list)
            + &strengths("a", STRONG)
            + &strengths("b", WEAK)
    };
    let s = 50e6;
    let pull = format!("[loads.p]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [{s:?}, 0.0, 0.0]\n\n");
    let list = "loaded = [\"p\"]\nrest = [\"temperature\"]";
    let (_, report, _) = run("h1", Some(body(&HALVES)), &tables(&pull, list));
    for (m, strength) in report["materials"].as_array().unwrap().iter().zip([STRONG, WEAK]) {
        close(
            "own strength",
            &m["smallest_safety_factor"]["safety_factor"],
            goodman(0.5 * s, 0.5 * s, strength),
        );
        close(
            "own yield",
            &m["smallest_yield_safety_factor"]["safety_factor"],
            strength[2] / s,
        );
    }
    // under its weight the weak half is worst where it meets the strong one
    let weight = "[loads.p]\nkind = \"gravity\"\nacceleration = [2.0e3, 0.0, 0.0]\n\n";
    let (_, report, _) = run("h2", Some(body(&HALVES)), &tables(weight, list));
    for key in ["smallest_safety_factor", "smallest_yield_safety_factor"] {
        let least = &report[key];
        println!("{key} {least}");
        assert_eq!(number(&least["position"][0]), 1.0);
        assert_eq!(least["material"], "a and b");
        // the average over both halves is above the stress of the weak one alone
        let own = number(&report["materials"][1][key]["safety_factor"]);
        assert!(own > number(&least["safety_factor"]), "{own}");
    }
}

/// The entry of `materials` with the largest `value` of `key`: its name and that entry.
fn top<'a>(list: &'a Value, key: &str) -> (&'a Value, &'a Value) {
    let list = list.as_array().unwrap();
    let all = list.iter().map(|m| (&m["name"], &m[key]));
    all.max_by(|a, b| number(&a.1["value"]).total_cmp(&number(&b.1["value"])))
        .unwrap()
}

#[test]
fn i_the_other_analyses() {
    let clamp = "[constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n";
    let two = material("a", "left", E1) + &material("b", "right", E2) + clamp;
    let load = "[loads.end]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, 1.0e4]\n\n";

    let (_, report, vtu) = run(
        "i1",
        Some(body(&HALVES)),
        &(two.clone() + load + "[nonlinear]\nsteps = 1\n"),
    );
    let (name, at) = top(&report["materials"], "von_mises_max");
    let whole = &report["cauchy_stress"];
    assert_eq!(
        (&at["value"], &at["node"]),
        (&whole["von_mises_max"], &whole["von_mises_max_node"])
    );
    assert_eq!(whole["von_mises_max_material"], *name);
    let (name, at) = top(&report["materials"], "element_von_mises_max");
    assert_eq!(at["element"], whole["element_von_mises_max_element"]);
    assert_eq!(whole["element_von_mises_max_material"], *name);
    assert_eq!(cells(&vtu, "material").len(), 16);

    let random = "[random_vibration]\nmodes = 3\ndamping_ratio = 0.02\nexcitation = \"base\"\ndirection = [0.0, 0.0, 1.0]\n\
                  spectrum_frequencies = [1.0, 5000.0]\nspectrum_values = [1.0, 1.0]\nset = \"xmax\"\nstress = true\n\n\
                  [fatigue]\nmethod = \"narrow-band\"\nstress = \"xx\"\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\n";
    // this analysis writes no `.vtu`
    let dir = scratch("i2");
    let native = NativeMesh {
        solid: Some(body(&HALVES)),
        ..Default::default()
    };
    write_file(dir.join("m.rcfdmesh"), &native).unwrap();
    let text =
        format!("[mesh]\nsource = \"file\"\nfile = \"m.rcfdmesh\"\n\n{two}{random}\n[output]\nreport = \"r.json\"\n");
    std::fs::write(dir.join("case.toml"), &text).unwrap();
    run_solid_case_any(dir.join("case.toml"), Some(&dir.join("out"))).unwrap_or_else(|d| panic!("{d:?}\n{text}"));
    let report: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("out/r.json")).unwrap()).unwrap();
    let (name, at) = top(&report["materials"], "rms_von_mises_max");
    let whole = &report["stress"];
    assert_eq!((&at["value"], &at["point"]), (&whole["rms_von_mises"], &whole["point"]));
    assert_eq!(whole["material"], *name);
    let worst = &report["fatigue"]["largest_damage"];
    let of = |m: &&Value| m["name"] == worst["material"];
    let own = report["materials"].as_array().unwrap().iter().find(of).unwrap();
    assert_eq!(own["largest_damage"]["point"], worst["point"]);

    let modal =
        "[analysis]\ntype = \"modal\"\nmodes = 2\n\n[mode_stress]\nmode = 1\ndisplacement = 1.0e-4\nset = \"xmax\"\n";
    let (_, report, vtu) = run("i3", Some(body(&HALVES)), &(two + modal));
    let entry = &report["mode_stress"];
    let (name, at) = top(&entry["materials"], "alternating_von_mises_max");
    let whole = &entry["alternating"]["von_mises_max"];
    assert_eq!((&at["value"], &at["node"]), (&whole["value"], &whole["node"]));
    assert_eq!(whole["material"], *name);
    let mode =
        std::fs::read_to_string(Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1687/i3/out/mode_stress.vtu")).unwrap();
    assert_eq!(cells(&mode, "material"), cells(&vtu, "material"));
}

#[test]
fn j_one_material_has_none_of_it() {
    let tables = material("a", "all", E1)
        + &held("x", "xmin", "x", 0.0)
        + &held("y", "ymin", "y", 0.0)
        + &held("z", "zmin", "z", 0.0)
        + "[loads.end]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [1.0e6, 0.0, 0.0]\n";
    let (r, report, vtu) = run("j", Some(body(&HALVES)), &tables);
    let CaseRun::Solid(r) = r else { panic!("not static") };
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    assert!(vtu == solid_vtu_string(&r.setup.model, result).unwrap());
    let keys = |v: &Value| v.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
    for key in ["materials", "bodies", "element_sets"] {
        assert!(!keys(&report).contains(&key.to_string()), "{key}");
    }
    assert_eq!(keys(&report["stress"]).len(), 4);
}
