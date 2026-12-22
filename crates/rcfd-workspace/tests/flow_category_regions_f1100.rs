//! ADR 1366 (F-1100): the flow category from the regions and the recipe of the mesh file. C1 to C3, Z1, N1, N2, R1 and V1 of
//! the registration. The reasons are written out here, not taken from the code under test.

use rcfd_api::case::Case;
use rcfd_io::native_mesh::{self, read_regions, NativeMesh};
use rcfd_io::recipe;
use rcfd_mesh::mesh::MeshTopology;
use rcfd_mesh::{Mesh, PatchKind};
use rcfd_project::Project;
use rcfd_workspace::view::{flow_category, Category};
use rcfd_workspace::Workspace;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const INTERNAL: &str = "internal_flow_and_turbomachinery";
const FAMILY: &str =
    "mesh.file records the family axial_fan_sector: the cell zone rotor with the rotational pair seam_lo / seam_hi of the file";
/// F1 to F3.
const FANS: [&str; 3] = [
    "cases/axial_fan_sector/axial_fan_sector.toml",
    "cases/axial_fan_cgrid/axial_fan_cgrid.toml",
    "example-projects/axial-fan/cases/fan01-passage-upwind.toml",
];

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd-f1100-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A fresh project: its canonical root and its workspace.
fn setup(tag: &str) -> (PathBuf, Workspace) {
    let dir = scratch(tag).join("proj");
    Project::create(&dir, tag, "test").unwrap();
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    let ws = Workspace::open(&root).unwrap();
    (root, ws)
}

/// The settings of a shipped fan, with or without its source.
fn fan(i: usize, source: bool) -> Value {
    let text = std::fs::read_to_string(repo().join(FANS[i])).unwrap();
    let mut v: Value = toml::from_str(&text).unwrap();
    if !source {
        v.as_object_mut().unwrap().remove("sources").expect("the fan's source");
    }
    v
}

/// The file that `build_mesh` writes for the `mesh.fan` of a shipped fan.
fn built(ws: &Workspace, root: &Path, i: usize) -> PathBuf {
    let name = format!("f{}", i + 1);
    let params = fan(i, true)["mesh"]["fan"].clone();
    if let Err(e) = ws.build_mesh(&json!({"family": "axial_fan_sector", "params": params, "name": name})) {
        panic!("{name}: {} {:?}", e.message, e.data);
    }
    root.join(format!("meshes/{name}.rcfdmesh"))
}

fn case(v: &Value) -> Case {
    Case::from_json(v).expect("the case reads")
}

/// The settings `v` on the mesh file `file`.
fn on(mut v: Value, file: &Path) -> Case {
    v["mesh"] = json!({"source": "file", "file": file.to_string_lossy()});
    case(&v)
}

/// The case with `edits`, which no static check sees.
fn with(mut c: Case, edits: &[(&str, Value)]) -> Case {
    for (path, v) in edits {
        c.tree.set(path, v.clone()).expect("the setting fits the schema");
    }
    c
}

fn free_stream() -> (&'static str, Value) {
    ("boundaries.inlet.velocity", json!("freestream"))
}

fn is(c: &Category, id: &str, rule: &str) -> bool {
    c.id == id && c.rule == rule
}

/// C1: the shipped fans and their built copies, by their source.
#[test]
fn c1_built_fans_take_the_category_of_their_originals() {
    let (root, ws) = setup("c1");
    let mut n = 0;
    for (i, name) in FANS.iter().enumerate() {
        let file = built(&ws, &root, i);
        let (a, b) = (
            flow_category(&case(&fan(i, true))),
            flow_category(&on(fan(i, true), &file)),
        );
        let good = a == b && is(&b, INTERNAL, "sources.frame.type = rotating_frame");
        n += usize::from(good);
        println!("C1 {name}: {a:?}, built {b:?}: {}", met(good));
    }
    println!("C1: {n} of 3: {}", met(n == 3));
    assert_eq!(n, 3);
}

/// C2: without the source, the generator decides for the original and the recorded family for the copy.
#[test]
fn c2_the_recorded_family_decides_as_the_generator_does() {
    let (root, ws) = setup("c2");
    let mut n = 0;
    for (i, name) in FANS.iter().enumerate() {
        let file = built(&ws, &root, i);
        let (a, b) = (
            flow_category(&case(&fan(i, false))),
            flow_category(&on(fan(i, false), &file)),
        );
        let good = is(&a, INTERNAL, "mesh.generator = axial_fan_sector") && is(&b, INTERNAL, FAMILY);
        n += usize::from(good);
        println!("C2 {name}: {a:?}, built {b:?}: {}", met(good));
    }
    println!("C2: {n} of 3: {}", met(n == 3));
    assert_eq!(n, 3);
}

/// C3: the settings that decide before the generator, and the free stream that decides after it.
#[test]
fn c3_the_built_fan_stands_where_its_generator_stood() {
    let (root, ws) = setup("c3");
    let file = built(&ws, &root, 0);
    let rows = [
        (
            ("energy.enabled", json!(true)),
            "heat_transfer",
            ["energy.enabled = true"; 2],
        ),
        (
            ("mixing_plane.enabled", json!(true)),
            INTERNAL,
            ["mixing_plane.enabled = true"; 2],
        ),
        (free_stream(), INTERNAL, ["mesh.generator = axial_fan_sector", FAMILY]),
    ];
    let mut n = 0;
    for (edit, id, rules) in rows {
        let e = [edit];
        let a = flow_category(&with(case(&fan(0, false)), &e));
        let b = flow_category(&with(on(fan(0, false), &file), &e));
        let good = is(&a, id, rules[0]) && is(&b, id, rules[1]);
        n += usize::from(good);
        println!("C3 {}: {a:?}, built {b:?}: {}", e[0].0, met(good));
    }
    println!("C3: {n} of 3: {}", met(n == 3));
    assert_eq!(n, 3);
}

/// M: F1's built file without its recipe.
fn regions_only(ws: &Workspace, root: &Path) -> NativeMesh {
    let mut nm = native_mesh::read_file(built(ws, root, 0)).unwrap();
    nm.recipe = None;
    nm
}

/// M with its topology changed by `edit`, written as `name`.
fn planted(root: &Path, name: &str, m: &NativeMesh, edit: impl FnOnce(&mut MeshTopology)) -> PathBuf {
    let mut nm = m.clone();
    let mut t = nm.mesh.as_ref().unwrap().topology().clone();
    edit(&mut t);
    nm.mesh = Some(Mesh::from_topology(t).unwrap());
    let file = root.join(format!("meshes/{name}.rcfdmesh"));
    native_mesh::write_file(&file, &nm).unwrap();
    file
}

/// The seams without their pair.
fn unpaired(t: &mut MeshTopology) {
    for p in t.patches.iter_mut().filter(|p| p.rotation.is_some()) {
        (p.kind, p.periodic_with, p.rotation) = (PatchKind::Generic, None, None);
    }
}

fn region_text(zone: &str, a: &str, b: &str, from: &str) -> String {
    format!("mesh.file provides the cell zone {zone} with the rotational pair {a} / {b} of {from}")
}

/// Z1: a rotor zone with a rotational pair, from every place that can hold them.
#[test]
fn z1_a_rotor_zone_with_a_rotational_pair_decides() {
    let (root, ws) = setup("z1");
    let m = regions_only(&ws, &root);
    let plain = planted(&root, "plain", &m, |_| ());
    let named = planted(&root, "named", &m, |t| t.cell_zones[0].name = "fan_Rotor-2".into());
    let apart = planted(&root, "apart", &m, unpaired);
    let zoneless = planted(&root, "zoneless", &m, |t| t.cell_zones.clear());
    let seam = m.mesh.as_ref().unwrap().patch("seam_lo").unwrap();
    let turn = seam.rotation.expect("the seam's rotation");
    let pair = json!({"seam": {"a": "seam_lo", "b": "seam_hi", "type": "rotational", "axis": turn.axis, "angle": turn.angle.to_degrees()}});
    let steps = root.join("meshes/steps.recipe.json");
    let step = json!({"kind": "cell_zone", "name": "rotor", "select": {"by": "box", "min": [-1.0, -1.0, 0.0], "max": [1.0, 1.0, 0.35]}});
    let source = json!({"path": "zoneless.rcfdmesh", "hash": recipe::source_hash(&zoneless).unwrap()});
    std::fs::write(
        &steps,
        json!({"form": 1, "source": source, "steps": [step]}).to_string(),
    )
    .unwrap();
    // a recipe is built with the pairs of the case, which are still the case's
    let paired = root.join("meshes/paired.recipe.json");
    let source = json!({"path": "apart.rcfdmesh", "hash": recipe::source_hash(&apart).unwrap()});
    let step = json!({"kind": "cell_zone", "name": "front", "select": {"by": "box", "min": [-1.0, -1.0, 0.0], "max": [1.0, 1.0, 0.35]}});
    std::fs::write(
        &paired,
        json!({"form": 1, "source": source, "steps": [step]}).to_string(),
    )
    .unwrap();
    let gmsh = root.join("meshes/sector.msh");
    let text =
        std::fs::read_to_string(repo().join("crates/rcfd-io/tests/data/periodic_sector_v4.1_ascii.msh")).unwrap();
    std::fs::write(&gmsh, text.replace("\"fluid\"", "\"rotor\"")).unwrap();
    let seams = ["seam_lo", "seam_hi"];
    let rows = [
        ("the regions of M", plain, vec![], "rotor", seams, "the file"),
        ("another name", named, vec![], "fan_Rotor-2", seams, "the file"),
        (
            "the pair of the case",
            apart,
            vec![("mesh.periodic_pairs", pair.clone())],
            "rotor",
            seams,
            "mesh.periodic_pairs.seam",
        ),
        (
            "the pair of the case over a region recipe",
            paired,
            vec![("mesh.periodic_pairs", pair)],
            "rotor",
            seams,
            "mesh.periodic_pairs.seam",
        ),
        ("a region recipe", steps, vec![], "rotor", seams, "the file"),
        ("a Gmsh file", gmsh, vec![], "rotor", ["side_a", "side_b"], "the file"),
    ];
    let mut n = 0;
    for (what, file, mut edits, zone, [a, b], from) in rows {
        edits.push(free_stream());
        let c = flow_category(&with(on(fan(0, false), &file), &edits));
        let good = is(&c, INTERNAL, &region_text(zone, a, b, from));
        n += usize::from(good);
        println!("Z1 {what}: {c:?}: {}", met(good));
    }
    println!("Z1: {n} of 6: {}", met(n == 6));
    assert_eq!(n, 6);
}

/// N1 and N2: what merely looks like a rotor keeps the category and the reason of today.
#[test]
fn n1_n2_a_look_alike_keeps_its_category() {
    let (root, ws) = setup("n1");
    let m = regions_only(&ws, &root);
    let plain = planted(&root, "plain", &m, |_| ());
    let pairless = planted(&root, "pairless", &m, unpaired);
    let zoneless = planted(&root, "zoneless", &m, |t| t.cell_zones.clear());
    let shifted = planted(&root, "shifted", &m, |t| {
        t.patches.iter_mut().for_each(|p| p.rotation = None)
    });
    let craft = planted(&root, "craft", &m, |t| t.cell_zones[0].name = "rotorcraft".into());
    let empty = planted(&root, "empty", &m, |t| t.cell_zones[0].ids.clear());
    let mut other = m.clone();
    other.recipe = Some(json!({"form": 1, "steps": [{"kind": "build", "family": "cavity_2d", "params": {}}]}));
    let other = planted(&root, "other", &other, |t| t.cell_zones.clear());
    let free = |file: &Path| with(on(fan(0, false), file), &[free_stream()]);
    let excluded = with(free(&plain), &[("mesh.exclude", json!({"zones": ["rotor"]}))]);
    let mut outside = free(&plain);
    outside.sandbox = Some(scratch("n1-sandbox"));
    let rows = [
        ("the zone without a pair", free(&pairless)),
        ("the pair without a zone", free(&zoneless)),
        ("a translational pair", free(&shifted)),
        ("the zone rotorcraft", free(&craft)),
        ("the zone without cells", free(&empty)),
        ("the zone excluded", excluded),
        ("another family", free(&other)),
        ("no such file", free(&root.join("meshes/none.rcfdmesh"))),
        ("outside the sandbox", outside),
    ];
    let mut n = 0;
    for (what, c) in rows {
        let c = flow_category(&c);
        let good = is(&c, "external_aerodynamics", "boundaries.inlet.velocity = freestream");
        n += usize::from(good);
        println!("N1 {what}: {c:?}: {}", met(good));
    }
    println!("N1: {n} of 9: {}", met(n == 9));
    let mut k = 0;
    for (what, file) in [("no pair", &pairless), ("no zone", &zoneless)] {
        let c = flow_category(&on(fan(0, false), file));
        let good = is(&c, INTERNAL, "boundaries: 5 named, none freestream");
        k += usize::from(good);
        println!("N2 {what}: {c:?}: {}", met(good));
    }
    println!("N2: {k} of 2: {}", met(k == 2));
    assert_eq!((n, k), (9, 2));
}

/// R1: the regions read by seeking are those of the whole file.
#[test]
fn r1_the_regions_read_alone_are_those_of_the_file() {
    let (root, ws) = setup("r1");
    let mut n = 0;
    for (i, name) in FANS.iter().enumerate() {
        let file = built(&ws, &root, i);
        let (patches, zones) = read_regions(&file).expect("the regions read");
        let mesh = native_mesh::read_file(&file).unwrap().mesh.unwrap();
        let whole: Vec<(String, usize)> = mesh
            .cell_zones()
            .iter()
            .map(|z| (z.name.clone(), z.ids.len()))
            .collect();
        let good = patches == mesh.patches() && zones == whole && !zones.is_empty();
        n += usize::from(good);
        println!("R1 {name}: {} patches, zones {zones:?}: {}", patches.len(), met(good));
    }
    let short = root.join("meshes/short.rcfdmesh");
    std::fs::write(&short, &std::fs::read(root.join("meshes/f1.rcfdmesh")).unwrap()[..100]).unwrap();
    let foreign = [
        repo().join("crates/rcfd-io/tests/data/periodic_sector_v4.1_ascii.msh"),
        short,
    ];
    let none = foreign.iter().filter(|f| read_regions(f).is_none()).count();
    println!("R1: {n} of 3, foreign files {none} of 2: {}", met(n == 3 && none == 2));
    assert_eq!((n, none), (3, 2));
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let to = to.join(e.file_name());
        if e.path().is_dir() {
            copy_dir(&e.path(), &to);
        } else {
            std::fs::copy(e.path(), to).unwrap();
        }
    }
}

/// V1: the layout of a run whose snapshot is a built fan without a source.
#[test]
fn v1_the_layout_of_a_run_on_a_built_fan() {
    let run = "r-20261030T223519-0489";
    let dir = scratch("v1").join("proj");
    copy_dir(&repo().join("example-projects/axial-fan"), &dir);
    let ws = Workspace::open(&dir).unwrap();
    built(&ws, &dir, 2);
    let mut v = fan(2, false);
    v["mesh"] = json!({"source": "file", "file": "../meshes/f3.rcfdmesh"});
    std::fs::write(dir.join("runs").join(run).join("case.snapshot"), v.to_string()).unwrap();
    let (view, chosen) = ws.layout_of_run(run, None, None).expect("the layout");
    let good = chosen["category"] == INTERNAL && chosen["rule"] == FAMILY && view["panels"][0]["kind"] == "mesh";
    println!("V1: {chosen}, first panel {}: {}", view["panels"][0], met(good));
    assert!(good);
}
