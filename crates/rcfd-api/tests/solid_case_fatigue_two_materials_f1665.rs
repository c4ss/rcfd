//! F-1665 (ADR 1747): fatigue at a node where two materials meet. Two halves side by side, stretched alike (A, C, D), and
//! in a row and cooled (B), against the closed form of each material; the bits of equal materials (E), the entries of the
//! report (F, H) and the text of a refusal (G). Every value is printed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun};
use rcfd_fem::builders::hex_box;
use rcfd_fem::{FaceRef, SolidMesh};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use serde_json::{json, Value};
use std::path::Path;

const E: [f64; 2] = [2e11, 7e10];
const B: f64 = -0.09;
const DESIGN: f64 = 1e6;
const STRETCH: f64 = 5e-4;
/// Strength `sigma_f`, ultimate strength and yield strength of `a` and `b`.
const STRENGTHS: [[f64; 3]; 2] = [[9e8, 6e8, 4e8], [2.5e8, 3e8, 1.5e8]];

/// The body 2 x 1 x 1, 4 x 2 x 2 Hex8, with the element sets `left` (x < 1), `right` and `both`, and the surfaces
/// `left_end` and `right_end` at y = 1. With `gap` the right half stands apart and shares no node.
fn body(gap: f64) -> SolidMesh {
    body_with(gap, |x| x > 1.0)
}

/// The same with `right` made of the elements whose middle `is_right`.
fn body_with(gap: f64, is_right: impl Fn(f64) -> bool) -> SolidMesh {
    let half = |x: f64| hex_box([x, 0.0, 0.0], [1.0, 1.0, 1.0], [2, 2, 2]).unwrap();
    let whole = hex_box([0.0; 3], [2.0, 1.0, 1.0], [4, 2, 2]).unwrap();
    let mut m = if gap == 0.0 {
        whole
    } else {
        let (a, b) = (half(0.0), half(1.0 + gap));
        let shift = a.nodes().len();
        let mut m = SolidMesh::new(a.nodes().iter().chain(b.nodes()).copied().collect()).unwrap();
        for (part, by) in [(&a, 0), (&b, shift)] {
            for block in part.blocks() {
                let nodes = block.connectivity().iter().map(|n| n + by).collect();
                m.add_block(block.kind(), nodes).unwrap();
            }
        }
        for set in ["xmin", "ymin", "zmin"] {
            let of = |p: &SolidMesh, by: usize| p.node_set(set).unwrap().iter().map(|n| n + by).collect::<Vec<_>>();
            let nodes = [of(&a, 0), of(&b, shift)].concat();
            m.add_node_set(set, nodes).unwrap();
        }
        let elements = a.n_elements();
        let faces = a.surface_set("ymax").unwrap().iter().copied();
        let more = b.surface_set("ymax").unwrap().iter().map(|f| FaceRef {
            element: f.element + elements,
            ..*f
        });
        m.add_surface_set("ymax", faces.chain(more).collect()).unwrap();
        m
    };
    let middle = |m: &SolidMesh, e: usize| m.element_nodes(e).iter().map(|&n| m.nodes()[n][0]).sum::<f64>() / 8.0;
    let is_left: Vec<bool> = (0..m.n_elements()).map(|e| !is_right(middle(&m, e))).collect();
    let all: Vec<usize> = (0..m.n_elements()).collect();
    let end = m.surface_set("ymax").unwrap().to_vec();
    for (name, want) in [("left", true), ("right", false)] {
        let set = all.iter().copied().filter(|&e| is_left[e] == want).collect();
        m.add_element_set(name, set).unwrap();
        let faces = end.iter().copied().filter(|f| is_left[f.element] == want).collect();
        m.add_surface_set(&format!("{name}_end"), faces).unwrap();
    }
    m.add_element_set("both", all).unwrap();
    m
}

/// A material table without a Poisson ratio.
fn material(name: &str, set: &str, e: f64, more: &str) -> String {
    format!(
        "[materials.{name}]\nelement_set = \"{set}\"\nyoungs_modulus = {e:?}\npoisson_ratio = 0.0\ndensity = 1.0e3\n{more}\n"
    )
}

/// Holds the sides `sets` along their normals.
fn held(sets: &[&str]) -> String {
    let one = |s: &&str| format!("[constraints.{s}]\nset = \"{s}\"\ncomponents = [\"{}\"]\n\n", &s[..1]);
    sets.iter().map(one).collect()
}

/// The stress of each half stretched by [`STRETCH`].
fn stretched() -> [f64; 2] {
    E.map(|e| e * STRETCH)
}

/// Both halves pulled along y, each by the stress `s`, by loads with the names `left` and `right` and the ending `end`.
fn pulls(s: [f64; 2], end: &str) -> String {
    let one = |(set, s): (&str, f64)| {
        format!("[loads.{set}{end}]\nkind = \"traction\"\nset = \"{set}_end\"\ntraction = [0.0, {s:?}, 0.0]\n\n")
    };
    [("left", s[0]), ("right", s[1])].map(one).concat()
}

const STATES: &str = "[fatigue.states]\nloaded = [\"left\", \"right\", \"temperature\"]\nrest = [\"temperature\"]\n\n";
const LEVEL: &str = "[temperature]\nreference = 300.0\nuniform = 300.0\n\n";

fn fatigue(more: &str) -> String {
    format!(
        "[fatigue]\nfrequency = 1.0e-3\nfatigue_exponent = {B:?}\ndesign_life = {DESIGN:?}\nfields = true\n{more}\n"
    )
}

/// The strengths of a material as columns, without a change over temperature.
fn table(name: &str, [strength, ultimate, yielding]: [f64; 3]) -> String {
    format!(
        "[temperature.materials.{name}]\nfatigue_strength = [{strength:?}]\nultimate_strength = [{ultimate:?}]\n\
         yield_strength = [{yielding:?}]\n\n"
    )
}

type Arrays = Vec<(String, Vec<f64>)>;

struct Done {
    report: Value,
    arrays: Arrays,
    /// The x of the nodes.
    x: Vec<f64>,
}

fn run(tag: &str, mesh: SolidMesh, tables: &str) -> Result<Done, String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1665").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let x = mesh.nodes().iter().map(|p| p[0]).collect();
    let native = NativeMesh {
        solid: Some(mesh),
        ..Default::default()
    };
    write_file(dir.join("m.rcfdmesh"), &native).unwrap();
    let case = dir.join("case.toml");
    let text = format!(
        "[mesh]\nsource = \"file\"\nfile = \"m.rcfdmesh\"\n\n{tables}[output]\nvtu = \"result.vtu\"\nreport = \"result.json\"\n"
    );
    std::fs::write(&case, &text).unwrap();
    let r = match run_solid_case_any(&case, Some(&out)) {
        Ok(CaseRun::Part2(r)) => r,
        Ok(_) => panic!("{tag}: not a run of [fatigue]"),
        Err(d) => return Err(format!("{d:?}\n{text}")),
    };
    let mut report = r.report.clone();
    report.as_object_mut().unwrap().remove("outputs");
    println!("{tag}: {report:#}");
    let vtu = std::fs::read_to_string(out.join("result.vtu")).unwrap();
    let block = &vtu[vtu.find("<PointData>").unwrap()..vtu.find("</PointData>").unwrap()];
    let array = |e: &str| {
        let (head, rest) = e.split_once('>').unwrap();
        let name = head.split("Name=\"").nth(1).unwrap().split('"').next().unwrap();
        let body = rest.split("</DataArray>").next().unwrap();
        let values = body.split_whitespace().map(|x| x.parse().unwrap()).collect();
        (name.to_string(), values)
    };
    let arrays = block.split("<DataArray").skip(1).map(array).collect();
    Ok(Done { report, arrays, x })
}

fn ok(tag: &str, mesh: SolidMesh, tables: &str) -> Done {
    run(tag, mesh, tables).unwrap_or_else(|d| panic!("{tag}: {d}"))
}

/// The largest relative difference is at most `limit`.
fn close(name: &str, got: &[f64], want: &[f64], limit: f64) {
    assert_eq!(got.len(), want.len(), "{name}");
    let far = |(g, w): (&f64, &f64)| if g == w { 0.0 } else { ((g - w) / w).abs() };
    let worst = got.iter().zip(want).map(far);
    let worst = worst.fold(0.0, |m: f64, d| if d.is_nan() { f64::NAN } else { m.max(d) });
    println!("{name}: {worst:e}, limit {limit:e}, {} values", got.len());
    assert!(worst <= limit, "{name}: {worst:e} above {limit:e}");
}

/// What a material gives between no stress and the uniform equivalent stress `s` with Goodman, by hand: life, factor on the
/// whole stress, safety against yield.
fn by_hand(s: f64, [strength, ultimate, yielding]: [f64; 3]) -> [f64; 3] {
    let half = 0.5 * s;
    let corrected = half / (1.0 - half / ultimate);
    let life = 0.5 * (corrected / strength).powf(1.0 / B);
    let allowed = strength * (2.0 * DESIGN).powf(B);
    [life, allowed / (half + allowed * half / ultimate), yielding / s]
}

impl Done {
    fn array(&self, name: &str) -> &[f64] {
        let found = self.arrays.iter().find(|a| a.0 == name);
        &found.unwrap_or_else(|| panic!("no array {name}")).1
    }

    /// The arrays `names` are at each node the value `of` its half, and at a shared node the lower one.
    fn is_the_lower(&self, tag: &str, names: &[&str], of: [[f64; 3]; 2]) {
        self.is(tag, names, of, f64::min);
    }

    /// The same with `at_one` of both values at x = 1, where the halves meet.
    fn is(&self, tag: &str, names: &[&str], of: [[f64; 3]; 2], at_one: impl Fn(f64, f64) -> f64) {
        for (k, name) in names.iter().enumerate() {
            let [a, b] = of.map(|v| v[k]);
            let want = self.x.iter().map(|&x| match x {
                x if x < 1.0 => a,
                x if x > 1.0 => b,
                _ => at_one(a, b),
            });
            close(
                &format!("{tag} {name}"),
                self.array(name),
                &want.collect::<Vec<_>>(),
                1e-9,
            );
        }
    }
}

const NAMES: [&str; 3] = ["life", "safety_factor", "yield_safety_factor"];

fn side_by_side(more: &str) -> String {
    material("a", "left", E[0], "")
        + &material("b", "right", E[1], "")
        + &held(&["xmin", "ymin", "zmin"])
        + &pulls(stretched(), "")
        + &fatigue(more)
        + STATES
        + LEVEL
        + &table("a", STRENGTHS[0])
        + &table("b", STRENGTHS[1])
}

#[test]
fn a_f_side_by_side_each_material_has_its_own_strengths() {
    let r = ok("a", body(0.0), &side_by_side(""));
    let s = stretched();
    let hand = [by_hand(s[0], STRENGTHS[0]), by_hand(s[1], STRENGTHS[1])];
    println!("by hand {hand:?}");
    r.is_the_lower("A", &NAMES, hand);
    // b decides on fatigue with the smaller stress, a on yield
    for (key, name, k, half) in [
        ("largest_damage", "life", 0, 1),
        ("smallest_safety_factor", "safety_factor", 1, 1),
        ("smallest_yield_safety_factor", "safety_factor", 2, 0),
    ] {
        let e = &r.report[key];
        assert_eq!(e["material"], ["a", "b"][half], "{key}: {e:#}");
        close(key, &[e[name].as_f64().unwrap()], &[hand[half][k]], 1e-9);
        let strength = if k == 2 { "yield_strength" } else { "sigma_f" };
        assert_eq!(e[strength], STRENGTHS[half][if k == 2 { 2 } else { 0 }], "{key}");
        let x = r.x[e["node"].as_u64().unwrap() as usize];
        assert!(if half == 0 { x <= 1.0 } else { x >= 1.0 }, "{key} at {x}");
    }
    let joint = &r.report["material_interface"];
    assert_eq!(joint["nodes"], 9);
    assert!(joint["note"].as_str().unwrap().contains("grows with every finer mesh"));
    assert!(joint.get("same_strengths").is_none(), "{joint:#}");
}

#[test]
fn b_in_a_row_and_cooled() {
    let c = [1e-5, 2e-5];
    let mut text = held(&["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"])
        + &fatigue("")
        + "[fatigue.states]\ncold = [\"temperature\"]\nstart = []\n\n[temperature]\nreference = 400.0\nuniform = 300.0\n\n";
    // the strengths fall with the temperature: the start, at 400 K, has the smaller ones
    let mut hand = [[0.0; 3]; 2];
    let along = 100.0 * (c[0] + c[1]) / (1.0 / E[0] + 1.0 / E[1]);
    for (k, (name, set)) in [("a", "left"), ("b", "right")].into_iter().enumerate() {
        text += &material(name, set, E[k], &format!("expansion = {:?}\n", c[k]));
        let [strength, ultimate, yielding] = STRENGTHS[k].map(|s| 4.0 * s);
        text += &format!(
            "[temperature.materials.{name}]\ntemperatures = [300.0, 400.0]\nfatigue_strength = [{:?}, {strength:?}]\n\
             ultimate_strength = [{:?}, {ultimate:?}]\nyield_strength = [{:?}, {yielding:?}]\n\n",
            1.5 * strength,
            1.5 * ultimate,
            1.5 * yielding
        );
        // two equal stresses across the row
        let across = E[k] * c[k] * 100.0;
        hand[k] = by_hand((along - across).abs(), [strength, ultimate, 1.5 * yielding]);
    }
    println!("along {along:e}, by hand {hand:?}");
    let r = ok("b", body(0.0), &text);
    r.is_the_lower("B", &NAMES, hand);
}

fn mean_and_alternating(more: &str) -> String {
    let [strength, ultimate, _] = STRENGTHS[0];
    let numbers = format!(
        "mean_loads = [\"left\", \"right\"]\nalternating_loads = [\"left_2\", \"right_2\"]\nfatigue_strength = {strength:?}\n\
         ultimate_strength = {ultimate:?}\n{more}"
    );
    let half = stretched().map(|s| 0.5 * s);
    held(&["xmin", "ymin", "zmin"]) + &pulls(half, "") + &pulls(half, "_2") + &fatigue(&numbers)
}

#[test]
fn c_f_mean_and_alternating_loads_with_one_strength() {
    let two = material("a", "left", E[0], "") + &material("b", "right", E[1], "");
    let r = ok("c", body(0.0), &(two + &mean_and_alternating("")));
    let s = stretched();
    r.is_the_lower("C", &NAMES[..2], s.map(|s| by_hand(s, STRENGTHS[0])));
    let worst = &r.report["largest_damage"];
    assert_eq!(worst["material"], "a");
    close(
        "C amplitude and mean",
        &["amplitude", "mean"].map(|k| worst[k].as_f64().unwrap()),
        &[0.5 * s[0]; 2],
        1e-9,
    );
    let joint = &r.report["material_interface"];
    assert_eq!(
        (&joint["nodes"], &joint["same_strengths"]),
        (&json!(9), &json!(["a", "b"]))
    );
}

#[test]
fn d_both_means_are_those_of_the_material() {
    let r = ok("d", body(0.0), &side_by_side("equivalent = \"sines\"\n"));
    for key in ["largest_damage", "smallest_safety_factor"] {
        let e = &r.report[key];
        assert_eq!(e["material"], "b");
        let means = ["mean_sum_of_normal_stresses", "mean_signed_von_mises"].map(|k| e[k].as_f64().unwrap());
        close(key, &means, &[0.5 * stretched()[1]; 2], 1e-9);
    }
}

#[test]
fn e_equal_materials_are_one() {
    let one = material("a", "both", E[0], "");
    let two = material("a", "left", E[0], "") + &material("b", "right", E[0], "");
    let loads = held(&["xmin", "ymin", "zmin"]) + &pulls([1e8, 6e7], "") + &fatigue("") + STATES + LEVEL;
    let one = ok("e_one", body(0.0), &(one + &loads + &table("a", STRENGTHS[0])));
    let tables = table("a", STRENGTHS[0]) + &table("b", STRENGTHS[0]);
    let two = ok("e_two", body(0.0), &(two + &loads + &tables));
    assert_eq!(one.arrays.len(), two.arrays.len());
    for ((name, a), (_, b)) in one.arrays.iter().zip(&two.arrays) {
        close(name, b, a, 1e-10);
    }
    no_new_entry(&one.report, &[]);
    no_new_entry(&two.report, &["a", "b"]);
}

/// No `material_interface`, and `material` only in a case of several materials, where F-1687 names the one at the place.
fn no_new_entry(report: &Value, names: &[&str]) {
    assert!(report.get("material_interface").is_none(), "{report:#}");
    for key in [
        "largest_damage",
        "smallest_safety_factor",
        "smallest_yield_safety_factor",
    ] {
        match report[key].get("material") {
            None => assert!(names.is_empty(), "{key}: {report:#}"),
            Some(m) => assert!(names.iter().any(|n| m == n), "{key}: {report:#}"),
        }
    }
}

#[test]
fn g_a_refusal_names_the_node_and_the_material() {
    // the mean of b is 17.5 MPa, above its ultimate strength of 10 MPa
    let text = side_by_side("").replace("ultimate_strength = [300000000.0]", "ultimate_strength = [10000000.0]");
    assert!(text.contains("[10000000.0]"), "{text}");
    // b is one layer inside a, so every node of b is shared and b has the further places alone
    let layer = || body_with(0.0, |x| x > 0.5 && x < 1.0);
    let e = run("g", layer(), &text).err().expect("refused");
    let first = e.lines().next().unwrap();
    println!("G: {first}");
    let text = first.split("point ").nth(1).expect("a point");
    let node: usize = text.split(',').next().unwrap().parse().unwrap();
    assert!([0.5, 1.0].contains(&layer().nodes()[node][0]), "{first}");
    assert!(text.contains(", material 'b'"), "{first}");
}

#[test]
fn h_a_part_without_a_shared_node_has_no_new_entry() {
    let apart = ok("h_apart", body(0.5), &side_by_side(""));
    let s = stretched();
    let hand = [by_hand(s[0], STRENGTHS[0]), by_hand(s[1], STRENGTHS[1])];
    // the nodes at x = 1 are of the left half alone
    apart.is("H", &NAMES, hand, |a, _| a);
    no_new_entry(&apart.report, &["a", "b"]);
    let one = material("a", "both", E[0], "") + &mean_and_alternating("");
    no_new_entry(&ok("h_one", body(0.0), &one).report, &[]);
}
