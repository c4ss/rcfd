//! F-1674 (ADR 1756): `[solver] method = "cg"` with flat faces and the other linear equations. Each preconditioner against the
//! direct solver (A, B, E, F2), the memory and the iterations against a held face (C, D), and the check against the run for
//! every pair of a solver and a table of equations (F). Every value is printed.

use rcfd_api::solid_case::cost::{Cost, Preconditioned};
use rcfd_api::solid_case::{run, run_solid_case_any, watching, SolidCase, SolidSetup, SolveLine};
use rcfd_fem::solve::solve_static;
use rcfd_fem::{ElementKind, SolidMesh};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use serde_json::Value;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

const L: f64 = 0.4;
const W: f64 = 0.1;
const LIMIT: f64 = 1e-6;

/// The preconditioners of the case file, and the keys of each.
const PRECONDITIONERS: [(&str, &str); 6] = [
    ("block_jacobi", "preconditioner = \"block_jacobi\"\n"),
    ("ic0", "preconditioner = \"ic0\"\n"),
    ("ic_fill", ""),
    ("amg", "preconditioner = \"amg\"\n"),
    ("amg_quadratic", "preconditioner = \"amg_quadratic\"\n"),
    (
        "amg_quadratic_smoothed",
        "preconditioner = \"amg_quadratic_smoothed\"\n",
    ),
];

fn cg(keys: &str) -> String {
    format!("[solver]\nmethod = \"cg\"\n{keys}\n")
}

/// The six, and `ic_fill` at the levels 0, 1 and 2 in both orderings.
fn every() -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = PRECONDITIONERS
        .iter()
        .filter(|p| p.0 != "ic_fill")
        .map(|(name, keys)| (name.to_string(), cg(keys)))
        .collect();
    for level in 0..=2 {
        for order in ["natural", "node_rcm"] {
            let keys = format!("fill_level = {level}\nordering = \"{order}\"\n");
            out.push((format!("ic_fill_{level}_{order}"), cg(&keys)));
        }
    }
    out
}

fn body(name: &str, y: f64, divisions: [usize; 3]) -> String {
    format!(
        "[bodies.{name}]\nelement = \"tet10\"\norigin = [0.0, {y:?}, 0.0]\nlengths = [{L}, {:?}, {W}]\ndivisions = \
         {divisions:?}\n\n",
        0.5 * W
    )
}

fn material(name: &str, set: &str, e: f64, expansion: f64) -> String {
    format!(
        "[materials.{name}]\nelement_set = \"{set}\"\nyoungs_modulus = {e:?}\npoisson_ratio = 0.3\nexpansion = \
         {expansion:?}\n\n"
    )
}

const PLANES: &str = "[constraints.x]\nset = \"xmin\"\ncomponents = [\"x\"]\n\n\
                      [constraints.y]\nset = \"ymin\"\ncomponents = [\"y\"]\n\n\
                      [constraints.z]\nset = \"zmin\"\ncomponents = [\"z\"]\n\n";
const HOT: &str = "[temperature]\nreference = 300.0\nuniform = 400.0\n\n";

/// The planes of a case with bodies.
fn sets() -> String {
    let one = |(name, c, at): (&str, usize, f64)| {
        let (mut lo, mut hi) = ([-9.0; 3], [9.0; 3]);
        (lo[c], hi[c]) = (at - 1e-4, at + 1e-4);
        format!("[node_sets.{name}]\nbox_min = {lo:?}\nbox_max = {hi:?}\n\n")
    };
    let planes = [
        ("xmin", 0, 0.0),
        ("xmax", 0, L),
        ("ymin", 1, 0.0),
        ("ymax", 1, W),
        ("zmin", 2, 0.0),
        ("zmax", 2, W),
    ];
    planes.into_iter().map(one).collect()
}

/// A hot block of two materials that are tied; more than 100 nodes at its end.
fn layers() -> String {
    body("low", 0.0, [4, 3, 6])
        + &body("up", 0.5 * W, [4, 3, 6])
        + "[ties.t]\nmethod = \"node_to_surface\"\nsurfaces = [\"low.ymax\", \"up.ymin\"]\n\n"
        + &sets()
        + &material("one", "low.all", 2e11, 1.2e-5)
        + &material("two", "up.all", 1e11, 2.4e-5)
        + PLANES
        + HOT
}

fn block(divisions: [usize; 3]) -> String {
    format!("[mesh]\nelement = \"tet10\"\nlengths = [{L}, {W}, {W}]\ndivisions = {divisions:?}\n\n")
        + &material("one", "all", 2e11, 1.2e-5)
        + PLANES
}

fn face(name: &str, set: &str, direction: [f64; 3], force: f64) -> String {
    format!("[flat_faces.{name}]\nset = \"{set}\"\ndirection = {direction:?}\nforce = {force:?}\n\n")
}

const X: [f64; 3] = [1.0, 0.0, 0.0];
const PUSH: &str = "[loads.push]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [3.0e6, 1.0e6, 0.0]\n\n";

fn scratch(tag: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1674").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

struct Done {
    report: Value,
    arrays: Vec<(String, Vec<f64>)>,
}

/// Runs `text` with its files in an own folder; the refusal as text.
fn try_run(tag: &str, text: &str) -> Result<Done, String> {
    let dir = scratch(tag);
    let (case, out) = (dir.join("case.toml"), dir.join("out"));
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(&case, format!("{text}[output]\nvtu = \"r.vtu\"\nreport = \"r.json\"\n")).unwrap();
    run_solid_case_any(&case, Some(&out)).map_err(|d| format!("{d:?}"))?;
    let report = serde_json::from_str(&std::fs::read_to_string(out.join("r.json")).unwrap()).unwrap();
    let vtu = std::fs::read_to_string(out.join("r.vtu")).unwrap();
    let data = &vtu[vtu.find("<PointData>").unwrap()..vtu.find("</PointData>").unwrap()];
    let array = |e: &str| {
        let (head, rest) = e.split_once('>').unwrap();
        let name = head.split("Name=\"").nth(1).unwrap().split('"').next().unwrap();
        let values = rest.split("</DataArray>").next().unwrap().split_whitespace();
        (name.to_string(), values.map(|x| x.parse().unwrap()).collect())
    };
    let arrays = data.split("<DataArray").skip(1).map(array).collect();
    Ok(Done { report, arrays })
}

fn done(tag: &str, text: &str) -> Done {
    try_run(tag, text).unwrap_or_else(|e| panic!("{tag}: {e}\n{text}"))
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

/// The largest difference of two lists over the largest value of the second.
fn off(got: &[f64], want: &[f64]) -> f64 {
    assert_eq!(got.len(), want.len());
    let size = want.iter().fold(0.0f64, |a, x| a.max(x.abs()));
    let far = got.iter().zip(want).map(|(a, b)| (a - b).abs());
    far.fold(0.0f64, |m, d| if d.is_nan() { f64::INFINITY } else { m.max(d) }) / size
}

fn at_most(name: &str, value: f64, limit: f64) {
    println!("{name}: {value:e} (limit {limit:e})");
    assert!(value <= limit, "{name}: {value:e} above {limit:e}");
}

/// Every array of `got` whose name starts with one of `names` is that of `want`.
fn same(name: &str, got: &Done, want: &Done, names: &[&str]) {
    let mut seen = 0;
    for (key, w) in &want.arrays {
        if names.iter().any(|n| key.starts_with(n)) {
            let g = &got.arrays.iter().find(|a| a.0 == *key).expect("the array").1;
            at_most(&format!("{name} {key}"), off(g, w), LIMIT);
            seen += 1;
        }
    }
    assert!(seen >= names.len(), "{name}: {seen} arrays");
}

// ------------------------------------------------------------------------------------- A, B: against the direct solver

#[test]
fn a_a_free_face_with_each_preconditioner() {
    let text = layers() + &face("cut", "xmax", X, 0.0);
    let direct = done("a_direct", &text);
    // the scale of the force: what the held face bears
    let held = layers() + "[constraints.end]\nset = \"xmax\"\ncomponents = [\"x\"]\n\n";
    let held = done("a_held", &held);
    let bears = number(&held.report["reactions"]["end"][0]).abs();
    println!("A the held face bears {bears} N");
    assert!(bears > 1e3);
    let of = |d: &Done, key: &str| number(&d.report["flat_faces"]["cut"][key]);
    for (name, solver) in every() {
        let d = done(&format!("a_{name}"), &(text.clone() + &solver));
        println!("A {name}: {}", d.report["solver"]);
        same(&format!("A {name}"), &d, &direct, &["displacement", "stress"]);
        let want = of(&direct, "displacement");
        let far = ((of(&d, "displacement") - want) / want).abs();
        at_most(&format!("A {name} displacement of the face"), far, LIMIT);
        at_most(&format!("A2 {name} force"), of(&d, "force").abs() / bears, LIMIT);
    }
}

#[test]
fn b_an_oblique_face_with_a_force_and_two_faces_with_an_edge() {
    let oblique = face("cut", "xmax", [1.0, 2.0, 0.5], 1e5);
    let two = face("cut", "xmax", X, 0.0) + &face("top", "zmax", [0.0, 0.0, 1.0], -1e4);
    let edge = face("cut", "xmax", [1.0, 0.0, 0.3], 1e5) + &face("top", "zmax", [0.0, 0.0, 1.0], -1e4);
    for (tag, faces) in [("b_oblique", oblique), ("b_two", two), ("b_edge", edge)] {
        let text = layers() + &faces;
        let direct = done(&format!("{tag}_direct"), &text);
        for (name, solver) in every() {
            let d = done(&format!("{tag}_{name}"), &(text.clone() + &solver));
            println!("{tag} {name}: {}", d.report["solver"]);
            same(&format!("{tag} {name}"), &d, &direct, &["displacement", "stress"]);
        }
    }
}

// ----------------------------------------------------------------------------------------- C, D: against a held face

fn setup(text: &str) -> SolidSetup {
    let built = SolidCase::parse_toml_in(text, Path::new(".")).and_then(|c| c.build());
    built.unwrap_or_else(|d| panic!("{d:?}\n{text}"))
}

/// The estimate of a case, the iterations of its run and the entries that the run tells.
fn measured(text: &str) -> (Cost, u64, Vec<Value>) {
    let lines: Rc<RefCell<Vec<Value>>> = Rc::default();
    let kept = lines.clone();
    let sink = move |l: &SolveLine| kept.borrow_mut().push(l.value.clone());
    let s = setup(text);
    let cost = Cost::of(&s).unwrap();
    let r = watching(sink, || run(s)).unwrap_or_else(|d| panic!("{d:?}"));
    let told = lines.take();
    let entries = told.iter().filter(|l| l["entries"].is_u64());
    let entries = entries.map(|l| l["entries"].clone()).collect();
    (cost, r.report["solver"]["iterations"].as_u64().unwrap(), entries)
}

#[test]
fn c_d_a_flat_face_costs_hardly_more_than_a_held_one() {
    let base = block([14, 8, 8]) + HOT + PUSH;
    let held = base.clone() + "[constraints.end]\nset = \"xmax\"\ncomponents = [\"x\"]\n\n";
    let flat = base + &face("cut", "xmax", X, 0.0);
    for (name, solver) in every() {
        let [h, f] = [&held, &flat].map(|t| measured(&(t.clone() + &solver)));
        let of = |c: &Cost| -> Preconditioned { c.preconditioned.clone().unwrap() };
        let (a, b) = (of(&h.0), of(&f.0));
        assert!(a.unknowns >= 20_000, "{}", a.unknowns);
        println!("C {name}: held {a:?}, flat {b:?}");
        if b.counted {
            at_most(
                &format!("C {name} memory of the solve"),
                b.bytes as f64 / a.bytes as f64,
                1.15,
            );
            let whole = f.0.memory_bytes as f64 / h.0.memory_bytes as f64;
            at_most(&format!("C {name} memory of the run"), whole, 1.15);
        }
        if a.entries > 0 {
            at_most(&format!("C {name} entries"), b.entries as f64 / a.entries as f64, 1.15);
            for (which, p, told) in [("held", &a, &h.2), ("flat", &b, &f.2)] {
                println!("C2 {name} {which}: {} entries, told {told:?}", p.entries);
                assert_eq!(told[..], [Value::from(p.entries)], "C2 {name} {which}");
            }
        }
        let limit = 1.25 * h.1 as f64 + 10.0;
        println!("D {name}: held {} iterations, flat {}", h.1, f.1);
        at_most(&format!("D {name} iterations"), f.1 as f64, limit);
    }
}

// ---------------------------------------------------------------------------------------------- E: the states of a fatigue run

#[test]
fn e_the_states_of_a_fatigue_run() {
    let text = block([4, 5, 5])
        + PUSH
        + HOT
        + &face("cut", "xmax", X, -1e5)
        + "[fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nultimate_strength = 1.2e9\n\
           design_life = 1.0e6\nfields = true\n\n[fatigue.states]\nboth = [\"push\", \"temperature\"]\n\
           hot = [\"temperature\"]\nrest = []\n\n";
    let direct = done("e_direct", &text);
    for (name, keys) in PRECONDITIONERS {
        let d = done(&format!("e_{name}"), &(text.clone() + &cg(keys)));
        same(
            &format!("E {name}"),
            &d,
            &direct,
            &["displacement_both", "displacement_hot", "displacement_rest"],
        );
        for k in 0..3 {
            let of = |d: &Done| number(&d.report["states"][k]["flat_faces"]["cut"]["displacement"]);
            let far = ((of(&d) - of(&direct)) / of(&direct)).abs();
            at_most(&format!("E {name} state {k}, displacement of the face"), far, LIMIT);
        }
    }
}

// ------------------------------------------------------------------------------- F: the check and the run say the same

#[test]
fn f_the_check_refuses_what_the_run_refuses() {
    let one = block([4, 5, 5]) + PUSH;
    let flat = face("cut", "xmax", X, 0.0);
    let line = "[linear_constraints.k]\nset = \"ymax\"\ndirection = [0.0, 1.0, 1.0]\nvalue = 1.0e-5\n\n";
    let springs = "[supports.s]\nset = \"xmax\"\ncomponent = \"x\"\nstiffness = 1.0e8\n\n";
    let rigid = "[rigid_sets.r]\nset = \"xmax\"\nreference = [0.5, 0.0, 0.0]\n\n";
    let load = "[loads.push]\nkind = \"traction\"\nset = \"low.xmax\"\ntraction = [3.0e6, 0.0, 0.0]\n\n";
    let tied = layers() + load;
    // two bodies apart, so nothing lies at the plane of `ymax`
    let planes = sets();
    let (before, after) = planes.split_once("[node_sets.ymax]").unwrap();
    let planes = before.to_string() + &after[after.find("[node_sets").unwrap()..];
    let preload = body("low", 0.0, [4, 3, 6])
        + &body("up", 2.0 * W, [4, 3, 6])
        + &planes
        + &material("one", "all", 2e11, 1.2e-5)
        + PLANES
        + "[constraints.up]\nset = \"up.ymin\"\ncomponents = [\"y\"]\n\n\
           [preloads.p]\nelement_set = \"low.all\"\norigin = [0.2, 0.0, 0.0]\nnormal = [1.0, 0.0, 0.0]\nforce = 2.0e5\n\n"
        + load;
    // ends that a plain constraint holds, for the preload without a flat face
    let end = "[constraints.end]\nset = \"xmax\"\ncomponents = [\"x\"]\n\n";
    let tables = [
        ("none", one.clone()),
        ("flat", one.clone() + &flat),
        ("linear", one.clone() + line),
        ("supports", one.clone() + springs),
        ("rigid", one.clone() + rigid),
        ("ties", tied.clone()),
        ("preloads", preload.clone() + end),
        ("flat_linear", one.clone() + &flat + line),
        ("flat_supports", one + &flat + springs),
        ("flat_ties", tied + &flat),
        ("flat_preloads", preload + &flat),
        ("shell", shell("shell", "")),
        ("shell_supports", shell("shell_supports", springs)),
    ];
    let (mut taken, mut refused) = (0, 0);
    for (table, text) in &tables {
        let direct = done(&format!("f_{table}_direct"), text);
        for (name, keys) in PRECONDITIONERS {
            let text = text.clone() + &cg(keys);
            let tag = format!("f_{table}_{name}");
            let check = SolidCase::parse_toml_in(&text, &scratch(&tag)).and_then(|c| c.build().map(|_| ()));
            let ran = try_run(&tag, &text);
            println!("F {table} {name}: check {check:?}, run {}", ran.is_ok());
            match (check, ran) {
                (Ok(()), Ok(d)) => {
                    same(&format!("F2 {table} {name}"), &d, &direct, &["displacement"]);
                    taken += 1;
                }
                // a preload has a factor of its own and does not take [solver]
                (Err(d), Err(_)) if table.ends_with("preloads") => {
                    assert!(d.iter().any(|d| d.path == "preloads" && d.line.is_some()), "{d:?}");
                    refused += 1;
                }
                (Err(d), Err(_)) => {
                    assert!(d.iter().any(|d| d.path == "solver" && d.line.is_some()), "{d:?}");
                    // the solve itself says so too, for a model that no check has seen
                    let s = setup_of(&text.replace(&cg(keys), ""), &tag);
                    let options = options_of(&(block([1, 1, 1]) + &cg(keys)));
                    let own = solve_static(&s.model, &options.linear_equations()).expect_err("the solve");
                    println!("F {table} {name}: the solve says {own}");
                    refused += 1;
                }
                (check, ran) => panic!("{table} {name}: check {check:?}, run {:?}", ran.err()),
            }
        }
    }
    println!("F {taken} pairs run, {refused} are refused");
    // 9 tables with the six, 2 of shells with the three that are no multigrid
    assert_eq!((taken, refused), (9 * 6 + 2 * 3, 2 * 6 + 2 * 3));
}

fn setup_of(text: &str, tag: &str) -> SolidSetup {
    let c = SolidCase::parse_toml_in(text, &scratch(tag)).and_then(|c| c.build());
    c.unwrap_or_else(|d| panic!("{d:?}\n{text}"))
}

fn options_of(text: &str) -> rcfd_fem::solve::StaticOptions {
    match setup(text).analysis {
        rcfd_api::solid_case::SolidAnalysis::Static(o) => o,
        _ => panic!("a static case"),
    }
}

/// A plate of Shell4 held at one edge and pushed at the other, from a mesh file, with `more`.
fn shell(name: &str, more: &str) -> String {
    let (nx, ny) = (6, 3);
    let at = |i: usize, j: usize| [0.1 * i as f64, 0.1 * j as f64, 0.0];
    let nodes = (0..=ny).flat_map(|j| (0..=nx).map(move |i| at(i, j))).collect();
    let id = |i: usize, j: usize| i + (nx + 1) * j;
    let cells =
        (0..ny).flat_map(|j| (0..nx).flat_map(move |i| [id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1)]));
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(ElementKind::Shell4, cells.collect()).unwrap();
    mesh.add_element_set("all", (0..nx * ny).collect()).unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1674_meshes");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{name}.rcfdmesh"));
    let native = NativeMesh {
        solid: Some(mesh),
        ..Default::default()
    };
    write_file(&file, &native).unwrap();
    let file = file.display().to_string().replace('\\', "/");
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n\n[materials.one]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n\
         [shell_sections.a]\nelement_set = \"all\"\nthickness = 0.01\nmaterial = \"one\"\n\n\
         [node_sets.root]\nbox_min = [-1.0e-6, -9.0, -9.0]\nbox_max = [1.0e-6, 9.0, 9.0]\n\n\
         [node_sets.xmax]\nbox_min = [0.599999, -9.0, -9.0]\nbox_max = [0.600001, 9.0, 9.0]\n\n\
         [constraints.root]\nset = \"root\"\ncomponents = [\"x\", \"y\", \"z\"]\nrotations = [\"x\", \"y\", \"z\"]\n\n\
         [loads.push]\nkind = \"nodal_force\"\nset = \"xmax\"\nforce = [5.0, -3.0, 20.0]\n\n{more}"
    )
}
