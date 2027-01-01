//! F-1743 (ADR 1799): `body` in `[node_sets.<name>]`, and what is said of flat faces on one plane. Two blocks and a bar with a
//! preload cut end on one plane: a face for each (A) and one for all (B), against closed forms; two faces on one block (C); the
//! selectors (D), the refusals (E) and a case without the key (F). Every value is printed.

use rcfd_api::solid_case::{run_solid_case_any, schema, CaseRun, SolidCase, SolidSetup};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// The length of every body along x, m, and the height of the bar and the blocks along z.
const L: f64 = 0.1;
const H: f64 = 0.05;
const RISE: f64 = 20.0;
const PULL: f64 = 6.0e4;

/// Name, first and last place along y, Young's modulus and expansion.
type Part = (&'static str, [f64; 2], f64, f64);
const PARTS: [Part; 3] = [
    ("bar", [0.045, 0.055], 2.0e11, 1.1e-5),
    ("one", [0.0, 0.04], 7.0e10, 2.3e-5),
    ("two", [0.06, 0.1], 1.1e11, 1.7e-5),
];

/// The nodes within 1e-6 m of a plane, of one body if `body` is not empty.
fn plane(name: &str, axis: usize, at: f64, body: &str) -> String {
    let (mut low, mut high) = ([-9.0; 3], [9.0; 3]);
    (low[axis], high[axis]) = (at - 1e-6, at + 1e-6);
    let own = if body.is_empty() {
        String::new()
    } else {
        format!("body = \"{body}\"\n")
    };
    format!("[node_sets.{name}]\nbox_min = {low:?}\nbox_max = {high:?}\n{own}\n")
}

fn held(set: &str, component: &str) -> String {
    format!("[constraints.{set}]\nset = \"{set}\"\ncomponents = [\"{component}\"]\n\n")
}

fn face(name: &str, set: &str, force: f64) -> String {
    format!("[flat_faces.{name}]\nset = \"{set}\"\ndirection = [1.0, 0.0, 0.0]\nforce = {force:?}\n\n")
}

/// The three bodies side by side, held at x = 0 and z = 0 and each at its first place along y; the bar is held at its upper
/// end too and tightened by `PULL` in between. All are heated by `RISE`.
fn three(nu: f64) -> String {
    let mut s = plane("x0", 0, 0.0, "") + &plane("z0", 2, 0.0, "") + &plane("bar_up", 2, H, "bar");
    s += &(held("x0", "x") + &held("z0", "z") + &held("bar_up", "z"));
    for (name, [from, to], e, expansion) in PARTS {
        s += &format!(
            "[bodies.{name}]\nelement = \"hex8\"\norigin = [0.0, {from:?}, 0.0]\nlengths = [{L:?}, {:?}, {H:?}]\n\
             divisions = [4, 2, 5]\n\n[materials.{name}]\nelement_set = \"{name}.all\"\nyoungs_modulus = {e:?}\n\
             poisson_ratio = {nu:?}\nexpansion = {expansion:?}\n\n",
            to - from
        );
        let y0 = format!("{name}_y0");
        s += &(plane(&y0, 1, from, name) + &held(&y0, "y"));
    }
    s + &format!(
        "[preloads.cut]\nelement_set = \"bar.all\"\norigin = [0.0, 0.0, 0.02]\nnormal = [0.0, 0.0, 1.0]\nforce = {PULL:?}\n\n\
         [temperature]\nreference = 300.0\nuniform = {:?}\n\n",
        300.0 + RISE
    )
}

fn each_its_own() -> String {
    let own = |(name, ..): &Part| plane(&format!("{name}_end"), 0, L, name) + &face(name, &format!("{name}_end"), 0.0);
    PARTS.iter().map(own).collect()
}

/// One block, held at three planes, with the lower and the upper half of its end as two faces under `forces`.
fn halves(forces: [f64; 2]) -> String {
    let half = |name: &str, y: [f64; 2]| {
        format!(
            "[node_sets.{name}]\nbox_min = [{:?}, {:?}, -9.0]\nbox_max = [9.0, {:?}, 9.0]\n\n",
            L - 1e-6,
            y[0],
            y[1]
        )
    };
    format!(
        "[mesh]\nelement = \"hex8\"\nlengths = [{L:?}, 0.03, 0.03]\ndivisions = [6, 3, 3]\n\n[materials.steel]\n\
         youngs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n"
    ) + &held("xmin", "x")
        + &held("ymin", "y")
        + &held("zmin", "z")
        + &half("under", [-9.0, 0.015])
        + &half("over", [0.015, 9.0])
        + &face("low", "under", forces[0])
        + &face("up", "over", forces[1])
}

fn scratch(tag: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1743").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(tag: &str, text: &str) -> (Value, Vec<[f64; 3]>, String) {
    let dir = scratch(tag);
    let case = dir.join("case.toml");
    std::fs::write(&case, format!("{text}[output]\nvtu = \"r.vtu\"\nreport = \"r.json\"\n")).unwrap();
    let run = run_solid_case_any(&case, Some(&dir)).unwrap_or_else(|d| panic!("{tag}: {d:?}\n{text}"));
    let (report, nodes) = match &run {
        CaseRun::Solid(r) => (r.report.clone(), r.setup.model.mesh().nodes().to_vec()),
        CaseRun::Part2(r) => (r.report.clone(), r.setup.model.mesh().nodes().to_vec()),
        _ => panic!("{tag}: another run"),
    };
    println!("{tag}: {} {}", report["flat_faces"], report["warnings"]);
    (report, nodes, std::fs::read_to_string(dir.join("r.vtu")).unwrap())
}

fn built(text: &str) -> SolidSetup {
    let case = SolidCase::parse_toml_in(text, Path::new(".")).and_then(|c| c.build());
    case.unwrap_or_else(|d| panic!("{d:?}\n{text}"))
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

fn near(name: &str, got: f64, want: f64, limit: f64) {
    let off = ((got - want) / want).abs();
    println!("{name}: {got:e}, by hand {want:e}, {off:e} off (limit {limit:e})");
    assert!(off <= limit, "{name}: {off:e} above {limit:e}");
}

fn warnings(report: &Value) -> Vec<&str> {
    let list = report["warnings"].as_array().into_iter().flatten();
    list.filter_map(Value::as_str).collect()
}

/// The distance in the warning after a run, and the warning.
fn distance(report: &Value) -> Option<(f64, String)> {
    let all = warnings(report);
    let said = all.iter().find(|w| w.contains("have moved "))?;
    let number = said.split("have moved ").nth(1)?.split(' ').next()?;
    Some((number.parse().unwrap(), said.to_string()))
}

#[test]
fn a_each_body_moves_by_itself() {
    let nu = 0.3;
    let text = three(nu) + &each_its_own();
    let (report, ..) = run("a", &text);
    let area = L * 0.01;
    let (_, _, e, alpha) = PARTS[0];
    let force = PULL - e * area * alpha * RISE;
    near(
        "A2 force of the bar",
        number(&report["preloads"]["cut"]["force"]),
        force,
        1e-8,
    );
    for (name, _, e, alpha) in PARTS {
        let stress = if name == "bar" { force / area } else { 0.0 };
        let moved = number(&report["flat_faces"][name]["displacement"]);
        near(&format!("A {name}"), moved, L * (alpha * RISE - nu * stress / e), 1e-8);
        let entry = &report["flat_faces"][name];
        assert!(
            entry.get("bodies").is_none() && entry.get("note").is_none(),
            "A3 {entry}"
        );
    }
    let setup = built(&text);
    let said = (setup.flat_face_hints(), setup.flat_face_notes(), warnings(&report));
    println!("A3 {said:?}");
    assert!(said.0.is_empty() && said.1.is_empty() && said.2.is_empty(), "{said:?}");
}

#[test]
fn b_one_face_holds_all_bodies() {
    let text = three(0.0) + &plane("end", 0, L, "") + &face("all", "end", 0.0);
    let (report, ..) = run("b", &text);
    let weight = |(_, [from, to], e, _): &Part| e * (to - from);
    let sum: f64 = PARTS.iter().map(weight).sum();
    let mean = PARTS.iter().map(|p| weight(p) * p.3).sum::<f64>() / sum;
    let moved = number(&report["flat_faces"]["all"]["displacement"]);
    near("B", moved, L * RISE * mean, 1e-8);
    let entry = &report["flat_faces"]["all"];
    assert_eq!(entry["bodies"], serde_json::json!(["bar", "one", "two"]));
    let setup = built(&text);
    let notes = setup.flat_face_notes();
    println!("B {notes:?}");
    assert!(notes.len() == 1 && notes[0].contains("bar, one, two") && notes[0].contains("same movement"));
    assert_eq!(entry["note"], notes[0].as_str());
    assert!(setup.flat_face_hints().is_empty() && warnings(&report).is_empty());
}

#[test]
fn c_two_faces_on_one_body() {
    let text = halves([1.0e4, 3.0e4]);
    let hints = built(&text).flat_face_hints();
    println!("C {hints:?}");
    assert!(
        hints.len() == 1
            && ["flat_faces.low", "flat_faces.up", "step"]
                .iter()
                .all(|w| hints[0].contains(w))
    );
    let (report, nodes, vtu) = run("c", &text);
    let (far, _) = distance(&report).expect("C the warning");
    let block = vtu.split("Name=\"displacement\"").nth(1).unwrap();
    let block = block.split_once('>').unwrap().1.split("</DataArray>").next().unwrap();
    let u: Vec<f64> = block.split_whitespace().map(|x| x.parse().unwrap()).collect();
    let at = |low: bool| {
        let on = |n: &usize| nodes[*n][0] > L - 1e-6 && (nodes[*n][1] < 0.015) == low;
        u[3 * (0..nodes.len()).find(on).unwrap()]
    };
    near("C", far, (at(true) - at(false)).abs(), 1e-3);

    // C3: equal forces on equal halves are one uniform pull
    let (report, ..) = run("c3", &halves([2.0e4, 2.0e4]));
    let pull = 4.0e4 / 9.0e-4 / 2.0e11 * L;
    near("C3", number(&report["flat_faces"]["low"]["displacement"]), pull, 1e-8);
    assert!(distance(&report).is_none(), "C3 {:?}", warnings(&report));
    assert_eq!(warnings(&report).len(), 1, "C3 the hint");
}

#[test]
fn c2_the_state_with_the_largest_step() {
    let text = halves([1.0e4, 2.0e4])
        + "[loads.more]\nkind = \"nodal_force\"\nset = \"over\"\nforce = [1.0e3, 0.0, 0.0]\n\n\
           [loads.less]\nkind = \"nodal_force\"\nset = \"under\"\nforce = [1.0e3, 0.0, 0.0]\n\n\
           [fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nultimate_strength = 1.2e9\n\
           design_life = 1.0e6\n\n[fatigue.states]\nfirst = [\"less\"]\nsecond = [\"more\"]\n\n";
    let (report, ..) = run("c2", &text);
    let apart = |k: usize| {
        let faces = &report["states"][k]["flat_faces"];
        (number(&faces["low"]["displacement"]) - number(&faces["up"]["displacement"])).abs()
    };
    let (far, said) = distance(&report).expect("C2 the warning");
    println!("C2 {} {} {said}", apart(0), apart(1));
    assert!(apart(1) > apart(0) && said.contains("in the state second"), "{said}");
    near("C2", far, apart(1), 1e-3);
}

#[test]
fn c4_faces_without_a_step_between_them() {
    let turned =
        |name: &str, set: &str, d: [f64; 3]| format!("[flat_faces.{name}]\nset = \"{set}\"\ndirection = {d:?}\n\n");
    let block = "[mesh]\nelement = \"hex8\"\nlengths = [0.1, 0.03, 0.03]\ndivisions = [4, 2, 2]\n\n[materials.steel]\n\
                 youngs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n";
    let x = [1.0, 0.0, 0.0];
    for (name, faces) in [
        ("two ends", turned("a", "xmin", x) + &turned("b", "xmax", x)),
        (
            "two directions",
            turned("a", "xmax", x) + &turned("b", "ymax", [0.0, 1.0, 0.0]),
        ),
    ] {
        let hints = built(&(block.to_string() + &faces)).flat_face_hints();
        println!("C4 {name}: {hints:?}");
        assert!(hints.is_empty(), "{name}");
    }
    // the other way round it is the same direction
    let mut text = halves([0.0, 0.0]);
    let at = text.rfind("direction = [1.0").unwrap();
    text.replace_range(at + 13..at + 16, "-2.0");
    assert_eq!(built(&text).flat_face_hints().len(), 1, "{text}");
}

#[test]
fn d_every_selector_takes_the_nodes_of_the_body() {
    let start = three(0.3);
    let box_ = format!("box_min = [{:?}, -9.0, -9.0]\nbox_max = [9.0, 9.0, 9.0]\n", L - 1e-6);
    let round = "axis = [1.0, 0.0, 0.0]\norigin = [0.0, 0.05, 0.025]\n";
    let r = |p: &[f64; 3]| (p[1] - 0.05).hypot(p[2] - 0.025);
    let end = |p: &[f64; 3]| p[0] > L - 1e-6;
    type Inside<'a> = &'a dyn Fn(&[f64; 3]) -> bool;
    let cylinder = format!("by = \"cylinder\"\nradius = 0.031\n{round}");
    let band = format!("by = \"radius_band\"\nr_min = 0.004\nr_max = 0.031\n{round}");
    let of = |k: usize, p: &[f64; 3]| (PARTS[k].1[0] - 1e-9..=PARTS[k].1[1] + 1e-9).contains(&p[1]);
    let selectors: [(&str, &str, Inside); 4] = [
        ("box", &box_, &end),
        ("cylinder", &cylinder, &|p| r(p) <= 0.031),
        ("radius band", &band, &|p| (0.004..=0.031).contains(&r(p))),
        ("surface", "by = \"surface\"\nsurface = \"one.xmax\"\n", &|p| {
            end(p) && of(1, p)
        }),
    ];
    let mut some = 0;
    for (name, selector, inside) in selectors {
        for (body, parts) in [
            ("\"one\"", &[1][..]),
            ("[\"one\", \"bar\"]", &[0, 1]),
            ("\"bar.all\"", &[0]),
            ("[\"bar\", \"one\", \"two\"]", &[0, 1, 2]),
        ] {
            if name == "surface" && !parts.contains(&1) {
                continue;
            }
            let text = format!("{start}[node_sets.s]\n{selector}body = {body}\n\n");
            let setup = built(&text);
            let mesh = setup.model.mesh();
            let nodes = mesh.nodes().iter().enumerate();
            let want: Vec<usize> = nodes
                .filter(|(_, p)| inside(p) && parts.iter().any(|&k| of(k, p)))
                .map(|(n, _)| n)
                .collect();
            println!("D {name} {body}: {} nodes", want.len());
            assert!(!want.is_empty());
            assert_eq!(mesh.node_set("s").unwrap(), want, "{name} {body}");
            some += 1;
        }
    }
    assert_eq!(some, 15);
    // one mesh with an element set
    let one = halves([0.0, 0.0]) + "[node_sets.s]\nby = \"surface\"\nsurface = \"xmax\"\nbody = \"all\"\n\n";
    assert_eq!(built(&one).model.mesh().node_set("s").unwrap().len(), 16);
}

#[test]
fn e_what_is_refused() {
    let start = three(0.3);
    let set = |body: &str| {
        format!(
            "{start}{}body = {body}\n\n",
            plane("s", 0, L, "").trim_end().to_string() + "\n"
        )
    };
    for (name, text, words) in [
        ("unknown", set("\"head\""), &["no body 'head'", "bar, one, two"][..]),
        ("one unknown", set("[\"one\", \"head\"]"), &["no body 'head'"]),
        ("empty", set("[]"), &["required"]),
        (
            "no node",
            start.clone() + &plane("s", 1, 0.0, "two"),
            &["no node of the body two lies in the box"],
        ),
        (
            "no node on a surface",
            start.clone() + "[node_sets.s]\nby = \"surface\"\nsurface = \"one.xmax\"\nbody = \"two\"\n\n",
            &["no node of the body two lies on the surface"],
        ),
    ] {
        let case = SolidCase::parse_toml_in(&text, Path::new("."));
        let errors = case.and_then(|c| c.build().map(|_| ())).unwrap_err();
        println!("E {name}: {errors:?}");
        let line = 1 + text[..text.rfind("body = ").unwrap()].matches('\n').count();
        assert_eq!(errors.len(), 1, "{name}");
        assert_eq!(
            (&errors[0].path[..], errors[0].line),
            ("node_sets.s.body", Some(line)),
            "{name}"
        );
        assert!(words.iter().all(|w| errors[0].message.contains(w)), "{name}");
    }
    let number = SolidCase::parse_toml_in(&set("3"), Path::new(".")).err().unwrap();
    assert!(number[0].path.starts_with("node_sets.s.body"), "{number:?}");
}

/// The hash of the case of C, taken on 544aefc43.
const HASH: u64 = 5_447_008_282_566_628_219;

#[test]
fn f_without_the_key() {
    let case = SolidCase::parse_toml_in(&halves([1.0e4, 3.0e4]), Path::new(".")).unwrap();
    let text = case.tree.to_json_string();
    println!("F {}", case.tree.content_hash());
    assert!(!text.contains("\"body\""), "{text}");
    assert_eq!(case.tree.content_hash(), HASH);
}

/// Takes `keys` out of the table of the schema at `path`.
fn without(v: &mut Value, path: &str, keys: &[&str]) {
    let table = v.pointer_mut(path).unwrap();
    for key in keys {
        let gone = table["properties"].as_object_mut().unwrap().remove(*key);
        assert!(gone.is_some(), "{path} {key}");
        if let Some(needed) = table.get_mut("required").and_then(Value::as_array_mut) {
            needed.retain(|x| x != key);
        }
    }
}

/// Amendment 1 of ADR 1799: every checksum of the settings list that other tests hold is again the one from before `body`
/// when `body` is taken out.
#[test]
fn i_the_old_checksums_without_the_key() {
    let sets = "/properties/node_sets/additionalProperties";
    let (tables, reduction) = (
        ("", &["superelements", "reduction"][..]),
        (
            "/properties/reduction",
            &["cutoff", "residual_vectors", "load_patterns"][..],
        ),
    );
    let fan = [
        ("/properties/mesh", &["fan", "blade"][..]),
        (
            "/properties/loads/additionalProperties",
            &["axis", "origin", "speed"][..],
        ),
    ];
    let kinds = [
        ("/properties/mesh/properties/generator/enum", "fan_blade"),
        (
            "/properties/loads/additionalProperties/properties/kind/enum",
            "centrifugal",
        ),
    ];
    let hyperelastic = (
        "/properties/materials/additionalProperties",
        &["kind", "energy", "mu", "kappa", "c10", "c01", "formulation"][..],
    );
    let selectors = ["by", "origin", "axis", "radius", "axial", "r_min", "r_max", "surface"];
    // the tests that hold it, what they take out themselves, with the fan blade or without, and the checksum
    let held = [
        ("f973 f1142 f1010 f1074", vec![], false, 0xbfcd_9be1_8dfa_0856_u64),
        ("f616", vec![tables], false, 0x1129_3a67_ee4d_f4cb),
        ("f889", vec![reduction], false, 0x1e77_d7be_988e_7cf9),
        (
            "f1080",
            vec![("/properties/analysis", &["free_free"][..])],
            false,
            0x7c91_81ed_8d0a_edfa,
        ),
        ("f1028", vec![(sets, &selectors[..])], false, 0xcd49_9e04_13a3_99a3),
        ("f593 as f616", vec![tables], true, 0x5864_4d2a_8737_5794),
        ("f593 as f889", vec![reduction], true, 0x6f93_4f8d_bfae_ec70),
        ("f621 as f616", vec![hyperelastic, tables], false, 0x93a2_ca89_842e_7d3e),
        (
            "f621 as f889",
            vec![hyperelastic, reduction],
            false,
            0xf12c_7025_cef4_9246,
        ),
        (
            "f621 as f593 as f616",
            vec![hyperelastic, tables],
            true,
            0xaa9d_f32d_b592_95f5,
        ),
        (
            "f621 as f593 as f889",
            vec![hyperelastic, reduction],
            true,
            0xeb05_22e5_ae77_36ff,
        ),
    ];
    let digest = |v: &Value| {
        v.to_string().bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
        })
    };
    let mut missed = 0;
    for (name, out, no_fan, old) in held {
        let mut v = schema().to_json_schema();
        if no_fan {
            for (path, kind) in kinds {
                v.pointer_mut(path)
                    .unwrap()
                    .as_array_mut()
                    .unwrap()
                    .retain(|x| x != kind);
            }
            fan.iter().for_each(|(path, keys)| without(&mut v, path, keys));
        }
        out.iter().for_each(|(path, keys)| without(&mut v, path, keys));
        let now = digest(&v);
        without(&mut v, sets, &["body"]);
        let less = digest(&v);
        println!("I {name}: {now:#018x}; without `body` {less:#018x}, before {old:#018x}");
        missed += usize::from(less != old);
    }
    assert_eq!(missed, 0);
}
