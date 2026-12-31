//! F-1028 (ADR 0949): node sets of the solid case file selected by cylinder, radius band or surface beside the box. Checks
//! K1 (as amendment 1's K1'), K2, B1, B2, G1, S1, S2, E1, P1 and A1 of the registration. The case files are texts of this
//! file read by `SolidCase::parse_toml_in`, except K2's, which are the files of `tests/solid_cases/`.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{intermediate_schema, run, schema, SolidCase, SolidSetup};
use rcfd_fem::SolidMesh;
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// F-973's S0 (the schemas at cfd91ab4, `solid_case_nonlinear_default_bits_f973.rs`).
const S0: [u64; 2] = [0xcd499e0413a399a3, 0xd92cff4d23a33f34]; // with `surface_force` (ADR 1700)
/// The eight keys of ADR 0949 D1.
const NEW_KEYS: [&str; 8] = ["by", "origin", "axis", "radius", "axial", "r_min", "r_max", "surface"];
/// The root band of the blade (ADR 0949, arithmetic beforehand).
const R_MIN: f64 = 0.020359375;
const R_MAX: f64 = 0.027203125;
const GUARD: f64 = 1e-9;

fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Rows of measured values against limits; every row is printed, the test fails at the end if one missed.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Self {
        Checks(Vec::new())
    }
    fn holds(&mut self, id: &str, ok: bool, measured: &str) {
        println!("{id}: {measured}: {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(id.to_string());
        }
    }
    fn done(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

fn here() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn region_roles() -> PathBuf {
    here().join("../rcfd-io/tests/data/region_roles")
}

const MATERIAL: &str = "\n[materials.m]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n";

fn blade(sets: &str) -> String {
    format!("[mesh]\ngenerator = \"fan_blade\"\n{MATERIAL}\n{sets}")
}

fn oblique_box(sets: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box\"\nelement = \"tet10\"\nlengths = [1.0, 1.0, 1.0]\ndivisions = [4, 4, 4]\n{MATERIAL}\n{sets}"
    )
}

fn build_in(text: &str, dir: &Path) -> Result<SolidSetup, Vec<Diagnostic>> {
    SolidCase::parse_toml_in(text, dir)?.build()
}

fn build(text: &str) -> Result<SolidSetup, Vec<Diagnostic>> {
    build_in(text, &here())
}

fn setup(text: &str) -> SolidSetup {
    match build(text) {
        Ok(s) => s,
        Err(e) => panic!(
            "the case does not build: {:?}",
            e.iter().map(ToString::to_string).collect::<Vec<_>>()
        ),
    }
}

fn set_of(mesh: &SolidMesh, name: &str) -> BTreeSet<usize> {
    mesh.node_set(name).unwrap_or(&[]).iter().copied().collect()
}

/// Compares a node set with a predicate node by node: (mismatched nodes, members, nodes).
fn node_by_node(mesh: &SolidMesh, name: &str, member: impl Fn([f64; 3]) -> bool) -> (usize, usize, usize) {
    let set = set_of(mesh, name);
    let bad = mesh
        .nodes()
        .iter()
        .enumerate()
        .filter(|(i, p)| set.contains(i) != member(**p))
        .count();
    (bad, set.len(), mesh.nodes().len())
}

fn line_of(text: &str, marker: &str) -> usize {
    let hits: Vec<usize> = text
        .lines()
        .enumerate()
        .filter(|(_, l)| l.trim_start().starts_with(marker))
        .map(|(i, _)| i + 1)
        .collect();
    assert_eq!(hits.len(), 1, "{marker:?} once");
    hits[0]
}

fn errors(text: &str) -> Vec<Diagnostic> {
    match build(text) {
        Ok(_) => Vec::new(),
        Err(e) => e,
    }
}

fn shown(e: &[Diagnostic]) -> String {
    format!("{:?}", e.iter().map(ToString::to_string).collect::<Vec<_>>())
}

#[test]
fn k1_keys_and_defaults() {
    let mut ck = Checks::new();
    let v = schema().to_json_schema();
    let item = &v["properties"]["node_sets"]["additionalProperties"];
    let p = &item["properties"];
    let present = NEW_KEYS.iter().filter(|k| p.get(**k).is_some()).count();
    ck.holds("K1' keys in properties (8)", present == 8, &format!("{present} of 8"));
    let by_ok = p["by"]["enum"] == serde_json::json!(["box", "cylinder", "radius_band", "surface"])
        && p["by"]["default"] == "box";
    ck.holds(
        "K1' by: enum and default box",
        by_ok,
        &format!("{} {}", p["by"]["enum"], p["by"]["default"]),
    );
    let num_ok = ["radius", "r_min", "r_max"]
        .iter()
        .all(|k| p[*k]["type"] == "number" && p[*k]["default"].as_f64() == Some(0.0));
    let str_ok = p["surface"]["type"] == "string" && p["surface"]["default"] == "";
    let arr_ok = ["origin", "axis", "axial"].iter().all(|k| p[*k]["type"] == "array");
    ck.holds(
        "K1' defaults (numbers 0, surface empty, three arrays)",
        num_ok && str_ok && arr_ok,
        &format!("{num_ok} {str_ok} {arr_ok}"),
    );
    let texts = [
        "[node_sets.s]\nby = \"box\"\nbox_min = [-1, -1, -1]\nbox_max = [1, 1, 0.01]\n",
        "[node_sets.s]\nby = \"cylinder\"\nradius = 0.03\n",
        "[node_sets.s]\nby = \"radius_band\"\nr_min = 0.02\nr_max = 0.03\n",
        "[node_sets.s]\nby = \"surface\"\nsurface = \"hub\"\n",
    ];
    let built = texts
        .iter()
        .filter(|t| build(&blade(t)).is_ok_and(|s| s.model.mesh().node_set("s").is_some_and(|n| !n.is_empty())))
        .count();
    ck.holds("K1' each selector builds", built == 4, &format!("{built} of 4"));
    let dir = here().join("tests/solid_cases");
    let mut read = 0;
    for f in k2_files() {
        let text = std::fs::read_to_string(dir.join(&f)).unwrap();
        let raw: toml::Value = toml::from_str(&text).unwrap();
        let none = match raw.get("node_sets").and_then(toml::Value::as_table) {
            Some(t) => t.values().all(|s| NEW_KEYS.iter().all(|k| s.get(*k).is_none())),
            None => true,
        };
        if none && SolidCase::parse_toml_in(&text, &dir).is_ok() {
            read += 1;
        }
    }
    ck.holds(
        "K1' files without the keys read (9)",
        read == 9,
        &format!("{read} of 9"),
    );
    ck.done();
}

fn k2_files() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(here().join("tests/solid_cases"))
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".toml"))
        .collect();
    v.sort();
    v
}

fn report_text(text: &str, dir: &Path) -> (String, Vec<(String, Vec<usize>)>) {
    let case = match SolidCase::parse_toml_in(text, dir) {
        Ok(c) => c,
        Err(e) => return (shown(&e), Vec::new()),
    };
    let s = match case.build() {
        Ok(s) => s,
        Err(e) => return (shown(&e), Vec::new()),
    };
    let mesh = s.model.mesh();
    let sets = mesh
        .node_set_names()
        .map(|n| (n.to_string(), mesh.node_set(n).unwrap().to_vec()))
        .collect();
    match run(s) {
        Ok(r) => {
            let mut rep = r.report.clone();
            if let Value::Object(m) = &mut rep {
                m.remove("outputs");
            }
            (serde_json::to_string(&rep).unwrap(), sets)
        }
        Err(e) => (shown(&e), sets),
    }
}

/// K2 as registered: missed in the registered run on 2e4bfc7d, 8 of 9 (limit 9 of 9). `cantilever_tet10_amg.toml` is
/// refused at run time with a diagnostic at the line of `[solver]`, which the inserted lines move from 46 to 48 (ADR 0949
/// amendment 2). Kept as the record; the corrected check is `k2_box_by_default_lines_kept`.
#[test]
#[ignore = "known miss of ADR 0949 K2: 8 of 9 (limit 9 of 9), a line number moved by the set-up; see amendment 2"]
fn k2_box_by_default_known_miss() {
    let mut ck = Checks::new();
    let dir = here().join("tests/solid_cases");
    let files = k2_files();
    let mut equal = 0;
    for f in &files {
        let text = std::fs::read_to_string(dir.join(f)).unwrap();
        let with: String = text
            .lines()
            .flat_map(|l| {
                if l.trim_start().starts_with("[node_sets.") {
                    vec![l.to_string(), "by = \"box\"".to_string()]
                } else {
                    vec![l.to_string()]
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let (a, sa) = report_text(&text, &dir);
        let (b, sb) = report_text(&with, &dir);
        let same = a == b && sa == sb && !sa.is_empty();
        println!(
            "K2 {f}: report digest {:#018x} / {:#018x}, {} node sets: {}",
            fnv(a.bytes()),
            fnv(b.bytes()),
            sa.len(),
            if same { "equal" } else { "DIFFERENT" }
        );
        equal += usize::from(same);
    }
    ck.holds(
        "K2 by = box gives the same report and sets",
        equal == files.len() && files.len() == 9,
        &format!("{equal} of {}", files.len()),
    );
    ck.done();
}

fn hypot_r(p: [f64; 3]) -> f64 {
    p[0].hypot(p[1])
}

#[test]
fn b1_blade_root_band_node_by_node() {
    let mut ck = Checks::new();
    let text = blade(&format!(
        "[node_sets.root]\nby = \"radius_band\"\nr_min = {R_MIN}\nr_max = {R_MAX}\n"
    ));
    let s = setup(&text);
    let mesh = s.model.mesh();
    let (bad, n, total) = node_by_node(mesh, "root", |p| {
        let r = hypot_r(p);
        (R_MIN..=R_MAX).contains(&r)
    });
    ck.holds("B1 mismatched nodes", bad == 0, &format!("{bad} of {total}"));
    let guard = mesh
        .nodes()
        .iter()
        .map(|&p| (hypot_r(p) - R_MIN).abs().min((hypot_r(p) - R_MAX).abs()))
        .fold(f64::INFINITY, f64::min);
    ck.holds("B1 guard >= 1e-9 m", guard >= GUARD, &format!("{guard:.6e} m"));
    ck.holds("B1 0 < n < N", n > 0 && n < total, &format!("{n} of {total}"));
    let hub = set_of(mesh, "hub");
    println!(
        "B1 (information) the generator's node set hub ({} nodes) within the band: {}",
        hub.len(),
        hub.is_subset(&set_of(mesh, "root"))
    );
    ck.done();
}

#[test]
fn b2_blade_cylinder_node_by_node() {
    let mut ck = Checks::new();
    let text = blade(&format!("[node_sets.inner]\nby = \"cylinder\"\nradius = {R_MAX}\n"));
    let s = setup(&text);
    let mesh = s.model.mesh();
    let (bad, n, total) = node_by_node(mesh, "inner", |p| hypot_r(p) <= R_MAX);
    ck.holds(
        "B2 mismatched nodes",
        bad == 0,
        &format!("{bad} of {total} ({n} members)"),
    );
    let guard = mesh
        .nodes()
        .iter()
        .map(|&p| (hypot_r(p) - R_MAX).abs())
        .fold(f64::INFINITY, f64::min);
    ck.holds("B2 guard >= 1e-9 m", guard >= GUARD, &format!("{guard:.6e} m"));
    ck.done();
}

#[test]
fn g1_oblique_axis_and_origin_node_by_node() {
    let mut ck = Checks::new();
    let o = [0.1, -0.2, 0.3];
    let a = [1.0, 2.0, 2.0];
    let hr = |p: [f64; 3]| {
        let d = [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
        let h = (d[0] * a[0] + d[1] * a[1] + d[2] * a[2]) / 3.0;
        let c = [
            d[1] * a[2] - d[2] * a[1],
            d[2] * a[0] - d[0] * a[2],
            d[0] * a[1] - d[1] * a[0],
        ];
        (h, (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt() / 3.0)
    };
    let text = oblique_box(
        "[node_sets.cyl]\nby = \"cylinder\"\norigin = [0.1, -0.2, 0.3]\naxis = [1, 2, 2]\nradius = 0.41\naxial = [0.23, 1.07]\n\n\
         [node_sets.band]\nby = \"radius_band\"\norigin = [0.1, -0.2, 0.3]\naxis = [1, 2, 2]\nr_min = 0.21\nr_max = 0.41\n",
    );
    let s = setup(&text);
    let mesh = s.model.mesh();
    let (bad_a, n_a, total) = node_by_node(mesh, "cyl", |p| {
        let (h, r) = hr(p);
        r <= 0.41 && (0.23..=1.07).contains(&h)
    });
    ck.holds(
        "G1 (a) cylinder mismatched nodes",
        bad_a == 0 && n_a > 0 && n_a < total,
        &format!("{bad_a} of {total} ({n_a} members)"),
    );
    let (bad_b, n_b, _) = node_by_node(mesh, "band", |p| {
        let (_, r) = hr(p);
        (0.21..=0.41).contains(&r)
    });
    ck.holds(
        "G1 (b) band mismatched nodes",
        bad_b == 0 && n_b > 0 && n_b < total,
        &format!("{bad_b} of {total} ({n_b} members)"),
    );
    let (mut gh, mut gr) = (f64::INFINITY, f64::INFINITY);
    for &p in mesh.nodes() {
        let (h, r) = hr(p);
        gh = gh.min((h - 0.23).abs()).min((h - 1.07).abs());
        gr = gr.min((r - 0.41).abs()).min((r - 0.21).abs());
    }
    ck.holds(
        "G1 guards >= 1e-9",
        gh >= GUARD && gr >= GUARD,
        &format!("h {gh:.6e}, r {gr:.6e}"),
    );
    ck.done();
}

#[test]
fn s1_blade_surface_sets_are_the_nodes_of_their_faces() {
    let mut ck = Checks::new();
    let names = ["hub", "tip", "pressure", "suction"];
    let sets: String = names
        .iter()
        .map(|n| format!("[node_sets.s_{n}]\nby = \"surface\"\nsurface = \"{n}\"\n\n"))
        .collect();
    let s = setup(&blade(&sets));
    let mesh = s.model.mesh();
    let mut equal = 0;
    let mut six = true;
    for n in names {
        let mut want = BTreeSet::new();
        for &f in mesh.surface_set(n).unwrap() {
            let nodes = mesh.face_nodes(f);
            six &= nodes.len() == 6;
            want.extend(nodes);
        }
        let got = set_of(mesh, &format!("s_{n}"));
        println!(
            "S1 {n}: {} faces, {} nodes wanted, {} selected",
            mesh.surface_set(n).unwrap().len(),
            want.len(),
            got.len()
        );
        equal += usize::from(got == want);
    }
    ck.holds("S1 surface node sets equal (4)", equal == 4, &format!("{equal} of 4"));
    ck.holds("S1 6 nodes per face", six, &format!("{six}"));
    ck.done();
}

/// The coordinates (as bits) of the nodes of the quadrilaterals of physical group `tag` of an MSH 2.2 ASCII file.
fn msh_group_coordinates(text: &str, tag: usize) -> BTreeSet<[u64; 3]> {
    let mut nodes = std::collections::BTreeMap::new();
    let mut section = "";
    let mut out = BTreeSet::new();
    let mut ids = BTreeSet::new();
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('$') {
            section = l;
            continue;
        }
        let w: Vec<&str> = l.split_whitespace().collect();
        if section == "$Nodes" && w.len() == 4 {
            let x: Vec<f64> = w[1..].iter().map(|s| s.parse().unwrap()).collect();
            nodes.insert(
                w[0].parse::<usize>().unwrap(),
                [x[0].to_bits(), x[1].to_bits(), x[2].to_bits()],
            );
        }
        if section == "$Elements" && w.len() > 3 {
            let (kind, ntags) = (w[1].parse::<usize>().unwrap(), w[2].parse::<usize>().unwrap());
            if kind == 3 && w[3].parse::<usize>().unwrap() == tag {
                for s in &w[3 + ntags..] {
                    ids.insert(s.parse::<usize>().unwrap());
                }
            }
        }
    }
    for i in ids {
        out.insert(nodes[&i]);
    }
    out
}

#[test]
fn s2_gmsh_surface_sets_match_the_file() {
    let mut ck = Checks::new();
    let dir = region_roles();
    let text = format!(
        "[mesh]\nsource = \"file\"\nfile = \"solid_blade.msh\"\n{MATERIAL}\n\
         [node_sets.s_root]\nby = \"surface\"\nsurface = \"root\"\n\n\
         [node_sets.s_wetted]\nby = \"surface\"\nsurface = \"wetted\"\n"
    );
    let s = match build_in(&text, &dir) {
        Ok(s) => s,
        Err(e) => panic!("{}", shown(&e)),
    };
    let mesh = s.model.mesh();
    let file = std::fs::read_to_string(dir.join("solid_blade.msh")).unwrap();
    let mut equal = 0;
    for (name, tag) in [("root", 2), ("wetted", 3)] {
        let want = msh_group_coordinates(&file, tag);
        let got: BTreeSet<[u64; 3]> = set_of(mesh, &format!("s_{name}"))
            .into_iter()
            .map(|i| mesh.nodes()[i].map(f64::to_bits))
            .collect();
        let mut faces = BTreeSet::new();
        for &f in mesh.surface_set(name).unwrap() {
            faces.extend(mesh.face_nodes(f));
        }
        let same = got == want && set_of(mesh, &format!("s_{name}")) == faces;
        println!(
            "S2 {name}: {} nodes in the file's group, {} selected: {}",
            want.len(),
            got.len(),
            if same { "equal" } else { "DIFFERENT" }
        );
        equal += usize::from(same);
    }
    ck.holds(
        "S2 surface node sets equal the file (2)",
        equal == 2,
        &format!("{equal} of 2"),
    );
    ck.done();
}

#[test]
fn e1_empty_selections_are_located() {
    let mut ck = Checks::new();
    let cases = [
        (
            "[node_sets.far]\nby = \"cylinder\"\norigin = [10, 10, 10]\nradius = 0.01\n",
            "node_sets.far.radius",
            "radius",
            "selects no node",
        ),
        (
            "[node_sets.far]\nby = \"radius_band\"\nr_min = 5\nr_max = 6\n",
            "node_sets.far.r_min",
            "r_min",
            "selects no node",
        ),
        (
            "[node_sets.far]\nbox_min = [5, 5, 5]\nbox_max = [6, 6, 6]\n",
            "node_sets.far.box_min",
            "box_min",
            "selects no node",
        ),
        (
            "[node_sets.far]\nby = \"surface\"\nsurface = \"nowhere\"\n",
            "node_sets.far.surface",
            "surface",
            "nowhere",
        ),
    ];
    let mut ok_n = 0;
    for (i, (sets, path, marker, needle)) in cases.iter().enumerate() {
        let text = blade(sets);
        let line = line_of(&text, &format!("{marker} ="));
        let e = errors(&text);
        let mut ok = e.len() == 1 && e[0].path == *path && e[0].line == Some(line) && e[0].message.contains(needle);
        if i == 3 {
            ok &= ["hub", "pressure", "suction", "tip"]
                .iter()
                .all(|n| e[0].message.contains(n));
        }
        println!("E1 {path} at line {line}: {}", shown(&e));
        ok_n += usize::from(ok);
    }
    ck.holds("E1 empty selections located (4)", ok_n == 4, &format!("{ok_n} of 4"));
    ck.done();
}

#[test]
fn p1_parameter_refusals() {
    let mut ck = Checks::new();
    let cases = [
        (
            "[node_sets.x]\nby = \"cylinder\"\n",
            "node_sets.x.radius",
            "[node_sets.x]",
        ),
        (
            "[node_sets.x]\nby = \"cylinder\"\naxis = [0, 0, 0]\nradius = 0.03\n",
            "node_sets.x.axis",
            "axis =",
        ),
        (
            "[node_sets.x]\nby = \"cylinder\"\nradius = 0\n",
            "node_sets.x.radius",
            "radius =",
        ),
        (
            "[node_sets.x]\nby = \"cylinder\"\nradius = 0.03\naxial = [1, 0]\n",
            "node_sets.x.axial",
            "axial =",
        ),
        (
            "[node_sets.x]\nby = \"radius_band\"\nr_min = 0.02\nr_max = 0.02\n",
            "node_sets.x.r_max",
            "r_max =",
        ),
        (
            "[node_sets.x]\nby = \"radius_band\"\nr_min = -1\nr_max = 0.02\n",
            "node_sets.x.r_min",
            "r_min =",
        ),
        (
            "[node_sets.x]\nby = \"surface\"\n",
            "node_sets.x.surface",
            "[node_sets.x]",
        ),
        (
            "[node_sets.x]\nby = \"cylinder\"\nradius = 0.03\nbox_min = [0, 0, 0]\n",
            "node_sets.x.box_min",
            "box_min =",
        ),
        (
            "[node_sets.x]\nbox_min = [-1, -1, -1]\nbox_max = [1, 1, 1]\nradius = 0.03\n",
            "node_sets.x.radius",
            "radius =",
        ),
        ("[node_sets.x]\nby = \"sphere\"\n", "node_sets.x.by", "by ="),
    ];
    let mut ok_n = 0;
    for (sets, path, marker) in cases {
        let text = blade(sets);
        let line = line_of(&text, marker);
        let e = match SolidCase::parse_toml_in(&text, &here()) {
            Ok(_) => Vec::new(),
            Err(e) => e,
        };
        let ok = e.iter().any(|d| d.path == path && d.line == Some(line));
        println!(
            "P1 {path} at line {line}: {}: {}",
            shown(&e),
            if ok { "refused" } else { "NOT REFUSED THERE" }
        );
        ok_n += usize::from(ok);
    }
    ck.holds("P1 refusals located (10)", ok_n == 10, &format!("{ok_n} of 10"));
    ck.done();
}

#[test]
fn a1_schema_gains_only_the_new_keys() {
    let mut ck = Checks::new();
    let mut v = schema().to_json_schema();
    let item = &mut v["properties"]["node_sets"]["additionalProperties"];
    for k in NEW_KEYS {
        if let Some(p) = item["properties"].as_object_mut() {
            p.remove(k);
        }
        if let Some(r) = item.get_mut("required").and_then(Value::as_array_mut) {
            r.retain(|x| x != k);
        }
    }
    let d0 = fnv(serde_json::to_string(&v).unwrap().into_bytes());
    let d1 = fnv(serde_json::to_string(&intermediate_schema().to_json_schema())
        .unwrap()
        .into_bytes());
    let full = fnv(serde_json::to_string(&schema().to_json_schema()).unwrap().into_bytes());
    ck.holds(
        "A1 schema less the eight keys is cfd91ab4's",
        d0 == S0[0],
        &format!("{d0:#018x} (want {:#018x}); whole schema now {full:#018x}", S0[0]),
    );
    ck.holds(
        "A1 intermediate schema unchanged",
        d1 == S0[1],
        &format!("{d1:#018x} (want {:#018x})", S0[1]),
    );
    ck.done();
}

/// K2' (ADR 0949 amendment 2): `by = "box"` takes the place of the blank line above each `[node_sets.*]` header, so that
/// no other line of the file moves.
/// Missed in its one run on dc6bb84b on its set-up condition: `[node_sets.corner_hi]` of `box_exact_bounds.toml` (line 13)
/// has no blank line above it, so the set-up moved the lines after it by one; the reports and node sets were 9 of 9 equal
/// (ADR 0949 addendum 1). Kept as the record with its limits.
#[test]
#[ignore = "known miss of ADR 0949 K2': set-up condition false (box_exact_bounds.toml line 13), reports 9 of 9 equal"]
fn k2_box_by_default_lines_kept_known_miss() {
    let mut ck = Checks::new();
    let dir = here().join("tests/solid_cases");
    let files = k2_files();
    let (mut equal, mut setup_ok) = (0, true);
    for f in &files {
        let text = std::fs::read_to_string(dir.join(f)).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        let mut out: Vec<String> = Vec::new();
        for (i, l) in lines.iter().enumerate() {
            if lines
                .get(i + 1)
                .is_some_and(|n| n.trim_start().starts_with("[node_sets."))
                && l.trim().is_empty()
            {
                continue;
            }
            out.push(l.to_string());
            if l.trim_start().starts_with("[node_sets.") {
                setup_ok &= i > 0 && lines[i - 1].trim().is_empty();
                out.push("by = \"box\"".to_string());
            }
        }
        let with = out.join(
            "
",
        );
        setup_ok &= with.lines().count() == lines.len();
        let (a, sa) = report_text(&text, &dir);
        let (b, sb) = report_text(&with, &dir);
        let same = a == b && sa == sb && !sa.is_empty();
        println!(
            "K2' {f}: report digest {:#018x} / {:#018x}, {} node sets: {}",
            fnv(a.bytes()),
            fnv(b.bytes()),
            sa.len(),
            if same { "equal" } else { "DIFFERENT" }
        );
        equal += usize::from(same);
    }
    ck.holds("K2' set-up keeps every line", setup_ok, &format!("{setup_ok}"));
    ck.holds(
        "K2' by = box gives the same report and sets",
        equal == files.len() && files.len() == 9,
        &format!("{equal} of {}", files.len()),
    );
    ck.done();
}
