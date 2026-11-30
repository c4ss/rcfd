//! ADR 0944, F-1087: the native region-annotated mesh file `.rcfdmesh` in the F-015 container.
//!
//! Rows R1 to R4, F1, F2, H1 and N1 of the registration. Each test prints its numbers and `met` or `MISSED` per row
//! before its one assertion. Files are written under a folder `meshes/` of a fresh directory in the system temporary
//! folder.

use rcfd_api::case::Case;
use rcfd_api::schema::case_schema;
use rcfd_api::sim::build_mesh;
use rcfd_api::solid_case::{self, SolidCase, SolidOutcome};
use rcfd_core::settings::SettingsTree;
use rcfd_fem::builders::{computer_fan_blade_tet10, hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::{BlockProperty, ElementKind, FaceRef, SolidFormulation, SolidMesh};
use rcfd_io::container::Container;
use rcfd_io::native_mesh::{
    self, from_bytes, mesh_differences, read_file, solid_differences, to_bytes, write_file, InterfaceBlocks, Lattice,
    LayerStackRecord, NativeMesh,
};
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_mesh::gen::{self, Grading};
use rcfd_mesh::layering::{ExtrudedStack, LayerStack, Section};
use rcfd_mesh::mesh::MeshTopology;
use rcfd_mesh::{Mesh, PatchKind};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A fresh directory with a folder `meshes/`.
fn work_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd-f1087-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("meshes")).unwrap();
    d
}

fn row(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn case_in(text: &str, dir: &Path) -> Case {
    Case::parse_toml_in(text, dir).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn messages(d: &[rcfd_api::case::Diagnostic]) -> String {
    d.iter()
        .map(|x| format!("{}: {}", x.path, x.message))
        .collect::<Vec<_>>()
        .join("; ")
}

/// The three generators that refuse at their schema defaults, and the texts of existing tests that build them (ADR 0944).
fn fixed_text(name: &str) -> Option<&'static str> {
    match name {
        "annulus_3d_sector" => Some(
            "[mesh]\ngenerator = \"annulus_3d_sector\"\nnx = 8\nny = 6\nnz = 8\nr_in = 0.5\nr_out = 1.0\nlz = 0.5\nsector_angle = 40.0\n",
        ),
        "annulus_3d_cylindrical_interface" => Some(
            "[mesh]\ngenerator = \"annulus_3d_cylindrical_interface\"\nnx = 144\nny = 8\nnz = 1\nnx_right = 120\nny_right = 8\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n",
        ),
        "annulus_3d_sector_cylindrical_interface" => Some(
            "[mesh]\ngenerator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nny = 8\nnz = 1\nnx_right = 20\nny_right = 8\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\nsector_angle = 60.0\n",
        ),
        _ => None,
    }
}

fn generator_mesh(name: &str, dir: &Path) -> Mesh {
    let text = fixed_text(name)
        .map(String::from)
        .unwrap_or_else(|| format!("[mesh]\ngenerator = \"{name}\"\n"));
    build_mesh(&case_in(&text, dir)).unwrap_or_else(|e| panic!("{name}: {}", messages(&e)))
}

fn fv_only(mesh: Mesh) -> NativeMesh {
    NativeMesh {
        mesh: Some(mesh),
        ..NativeMesh::default()
    }
}

fn solid_only(s: SolidMesh) -> NativeMesh {
    NativeMesh {
        solid: Some(s),
        ..NativeMesh::default()
    }
}

fn solid_boxes() -> Vec<(&'static str, SolidMesh)> {
    let (o, l, d) = ([0.1, -0.2, 0.3], [2.0, 0.5, 0.25], [4, 2, 2]);
    let tet = tet_box(o, l, d).unwrap();
    vec![
        ("hex8", hex_box(o, l, d).unwrap()),
        ("tet10", upgrade_to_tet10(&tet).unwrap().0),
        ("tet4", tet),
        (
            "fan_blade",
            computer_fan_blade_tet10(&ComputerFan::default(), 0, [12, 2, 8]).unwrap(),
        ),
    ]
}

fn cavity(dir: &Path) -> Mesh {
    build_mesh(&case_in("[mesh]\n", dir)).unwrap()
}

#[test]
fn r1_every_generator_round_trips_and_reads_through_the_case() {
    let dir = work_dir("r1");
    let names = SettingsTree::new(case_schema())
        .allowed_values("mesh.generator")
        .unwrap();
    let mut ok_all = names.len() == 16;
    println!("R1: {} generators in case_schema() (16 expected)", names.len());
    for name in &names {
        let mut ok = true;
        if fixed_text(name).is_some() {
            let at_defaults = build_mesh(&case_in(&format!("[mesh]\ngenerator = \"{name}\"\n"), &dir));
            let refused = at_defaults.is_err();
            ok &= refused;
            println!(
                "R1 {name}: at schema defaults refused = {refused} ({})",
                at_defaults.err().map(|e| messages(&e)).unwrap_or_default()
            );
        }
        let original = generator_mesh(name, &dir);
        let file = format!("meshes/{name}.rcfdmesh");
        let path = dir.join(&file);
        write_file(&path, &fv_only(original.clone())).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let back = read_file(&path).unwrap();
        let d_read = mesh_differences(&original, back.mesh.as_ref().unwrap());
        let rewritten = to_bytes(&back).unwrap();
        let by_case = build_mesh(&case_in(
            &format!("[mesh]\nsource = \"file\"\nfile = \"{file}\"\n"),
            &dir,
        ));
        let d_case = match &by_case {
            Ok(m) => mesh_differences(&original, m),
            Err(e) => vec![format!("the case refused the file: {}", messages(e))],
        };
        let same_bytes = rewritten == bytes;
        ok &= d_read.is_empty() && d_case.is_empty() && same_bytes;
        println!(
            "R1 {name}: {} cells, {} patches, {} bytes; read differences {:?}; case differences {:?}; bytes equal on rewrite {same_bytes}: {}",
            original.n_cells(),
            original.patches().len(),
            bytes.len(),
            d_read,
            d_case,
            row(ok)
        );
        ok_all &= ok;
    }
    println!("R1: {}", row(ok_all));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok_all, "R1 missed");
}

#[test]
fn r2_solid_meshes_round_trip() {
    let dir = work_dir("r2");
    let mut ok_all = true;
    for (name, s) in solid_boxes() {
        let path = dir.join(format!("meshes/{name}.rcfdmesh"));
        write_file(&path, &solid_only(s.clone())).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let back = read_file(&path).unwrap();
        let b = back.solid.as_ref().unwrap();
        let d = solid_differences(&s, b);
        let equal = *b == s;
        let tet10_nodes = if name == "tet10" || name == "fan_blade" {
            b.blocks()
                .iter()
                .all(|bl| bl.kind() == ElementKind::Tet10 && bl.connectivity().len() == 10 * bl.len())
        } else {
            true
        };
        let same_bytes = to_bytes(&back).unwrap() == bytes;
        let ok = d.is_empty() && equal && tet10_nodes && same_bytes && back.mesh.is_none();
        println!(
            "R2 {name}: {} nodes, {} elements, {} bytes; differences {d:?}; == {equal}; 10 nodes per Tet10 {tet10_nodes}; bytes equal on rewrite {same_bytes}: {}",
            s.nodes().len(),
            s.n_elements(),
            bytes.len(),
            row(ok)
        );
        ok_all &= ok;
    }
    println!("R2: {}", row(ok_all));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok_all, "R2 missed");
}

fn cantilever_text() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/solid_cases/cantilever_tet10.toml");
    let text = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    let cut = text.find("\n[output]").expect("[output] table");
    text[..cut + 1].to_string()
}

/// The cantilever case with its `[mesh]` table replaced by `source = "file"` and `file`.
fn solid_file_text(file: &str) -> String {
    let generator = cantilever_text();
    let start = generator.find("[mesh]\n").unwrap();
    let end = generator.find("\n[node_sets").unwrap();
    format!(
        "{}[mesh]\nsource = \"file\"\nfile = \"{file}\"\n{}",
        &generator[..start],
        &generator[end..]
    )
}

fn displacement_bits(run: &solid_case::SolidRun) -> Vec<u64> {
    match &run.outcome {
        SolidOutcome::Static { result, .. } => result.displacement_values().iter().map(|x| x.to_bits()).collect(),
        SolidOutcome::Modal(_) => panic!("static expected"),
    }
}

#[test]
fn r3_solid_case_reads_the_native_file() {
    let dir = work_dir("r3");
    let generator = cantilever_text();
    let file = solid_file_text("meshes/cantilever_tet10.rcfdmesh");
    let stored = upgrade_to_tet10(&tet_box([0.0; 3], [2.0, 0.1, 0.1], [40, 2, 2]).unwrap())
        .unwrap()
        .0;
    write_file(dir.join("meshes/cantilever_tet10.rcfdmesh"), &solid_only(stored)).unwrap();
    let setup = |text: &str| {
        SolidCase::parse_toml_in(text, &dir)
            .and_then(|c| c.build())
            .unwrap_or_else(|e| panic!("{}\n{text}", messages(&e)))
    };
    let (sa, sb) = (setup(&generator), setup(&file));
    let d = solid_differences(sa.model.mesh(), sb.model.mesh());
    let ra = solid_case::run(sa).unwrap_or_else(|e| panic!("{}", messages(&e)));
    let rb = solid_case::run(sb).unwrap_or_else(|e| panic!("{}", messages(&e)));
    let (ua, ub) = (displacement_bits(&ra), displacement_bits(&rb));
    let same = ua == ub;
    let ok = d.is_empty() && same && !ua.is_empty();
    println!(
        "R3: model mesh differences {d:?}; {} displacement values, bits equal {same}: {}",
        ua.len(),
        row(ok)
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok, "R3 missed");
}

fn lattice() -> Lattice {
    let w = |n: &str| (n.to_string(), PatchKind::Wall);
    Lattice {
        coords: [
            (0..=7).map(|i| i as f64 / 7.0).collect(),
            (0..=3).map(|i| i as f64 / 3.0).collect(),
            vec![0.0, 0.1],
        ],
        axes: [true, true, false],
        max_level: 2,
        patches: [
            w("walls"),
            w("walls"),
            w("walls"),
            w("lid"),
            ("frontAndBack".to_string(), PatchKind::Empty),
            ("frontAndBack".to_string(), PatchKind::Empty),
        ],
    }
}

fn planar_stack() -> LayerStack {
    let mut s = LayerStack::uniform(5, 0.3, [3, 2], [0.1, 0.2], 0.2, 1.5).unwrap();
    let n = s.xs.len() - 1;
    s.xs[n] += 1.0 / 3e3;
    s
}

fn extruded_stack() -> ExtrudedStack {
    ExtrudedStack::uniform(Section::rect([2, 2], [0.1, 0.2]).unwrap(), 4, 0.3, 0.2, 1.5).unwrap()
}

fn interface_blocks() -> InterfaceBlocks {
    InterfaceBlocks {
        a: gen::annulus_3d(144, 8, 1, 1.0, 1.5, 0.1, 0.0, Grading::Uniform).unwrap(),
        a_patch: "outer".into(),
        b: gen::annulus_3d(120, 8, 1, 1.5, 2.0, 0.1, 0.0, Grading::Uniform).unwrap(),
        b_patch: "inner".into(),
    }
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

fn lattice_equal(a: &Lattice, b: &Lattice) -> bool {
    (0..3).all(|i| bits(&a.coords[i]) == bits(&b.coords[i]))
        && a.axes == b.axes
        && a.max_level == b.max_level
        && a.patches == b.patches
}

fn stack_equal(a: &LayerStackRecord, b: &LayerStackRecord) -> bool {
    match (a, b) {
        (LayerStackRecord::Planar(x), LayerStackRecord::Planar(y)) => {
            bits(&x.xs) == bits(&y.xs)
                && bits(&[x.h0, x.a_min, x.a_max, x.size[0], x.size[1]])
                    == bits(&[y.h0, y.a_min, y.a_max, y.size[0], y.size[1]])
                && x.cross == y.cross
        }
        (LayerStackRecord::Extruded(x), LayerStackRecord::Extruded(y)) => {
            let pts = |s: &Section| s.points.iter().flatten().map(|v| v.to_bits()).collect::<Vec<_>>();
            bits(&x.xs) == bits(&y.xs)
                && bits(&[x.h0, x.a_min, x.a_max]) == bits(&[y.h0, y.a_min, y.a_max])
                && pts(&x.section) == pts(&y.section)
                && x.section.cells == y.section.cells
                && x.section.patches == y.section.patches
        }
        _ => false,
    }
}

/// Every part of `b` equal to `a`, as row R4 lists.
fn native_equal(a: &NativeMesh, b: &NativeMesh) -> Vec<String> {
    let mut out = Vec::new();
    match (&a.mesh, &b.mesh) {
        (Some(x), Some(y)) => out.extend(mesh_differences(x, y)),
        (None, None) => {}
        _ => out.push("fv mesh present in one only".into()),
    }
    if a.node_sets != b.node_sets {
        out.push("node sets differ".into());
    }
    match (&a.solid, &b.solid) {
        (Some(x), Some(y)) => out.extend(solid_differences(x, y)),
        (None, None) => {}
        _ => out.push("solid mesh present in one only".into()),
    }
    let (p, q) = (&a.provided, &b.provided);
    match (&p.lattice, &q.lattice) {
        (Some(x), Some(y)) if lattice_equal(x, y) => {}
        (None, None) => {}
        _ => out.push("lattice differs".into()),
    }
    match (&p.layer_stack, &q.layer_stack) {
        (Some(x), Some(y)) if stack_equal(x, y) => {}
        (None, None) => {}
        _ => out.push("layer stack differs".into()),
    }
    match (&p.interface_blocks, &q.interface_blocks) {
        (Some(x), Some(y)) => {
            out.extend(mesh_differences(&x.a, &y.a));
            out.extend(mesh_differences(&x.b, &y.b));
            if x.a_patch != y.a_patch || x.b_patch != y.b_patch {
                out.push("interface patch names differ".into());
            }
        }
        (None, None) => {}
        _ => out.push("interface blocks present in one only".into()),
    }
    if p.recipe_counts != q.recipe_counts {
        out.push("recipe counts differ".into());
    }
    if a.recipe != b.recipe {
        out.push("recipe differs".into());
    }
    out
}

#[test]
fn r4_provided_structures_and_recipe_round_trip() {
    let dir = work_dir("r4");
    let mesh = cavity(&dir);
    let n = mesh.n_points();
    let mut node_sets = BTreeMap::new();
    node_sets.insert("corner".to_string(), vec![0]);
    node_sets.insert("every_third".to_string(), (0..n).step_by(3).collect());
    let tet10 = solid_boxes().into_iter().find(|(k, _)| *k == "tet10").unwrap().1;
    let mut counts = BTreeMap::new();
    counts.insert("nx".to_string(), 20u64);
    counts.insert("ny".to_string(), 20u64);
    let recipe = json!({
        "steps": [{"kind": "build", "family": "cavity_2d", "params": {"nx": 20, "lx": 0.1, "third": 1.0 / 3.0}}, [1, 2, 3]],
        "rcfd": "test"
    });
    let mut all = NativeMesh {
        mesh: Some(mesh.clone()),
        node_sets,
        solid: Some(tet10),
        recipe: Some(recipe),
        ..NativeMesh::default()
    };
    all.provided.lattice = Some(lattice());
    all.provided.layer_stack = Some(LayerStackRecord::Planar(planar_stack()));
    all.provided.interface_blocks = Some(interface_blocks());
    all.provided.recipe_counts = counts.clone();
    let mut files: Vec<(&str, NativeMesh)> = vec![("all", all)];
    let with = |f: &dyn Fn(&mut NativeMesh)| {
        let mut nm = fv_only(mesh.clone());
        f(&mut nm);
        nm
    };
    files.push(("lattice", with(&|nm| nm.provided.lattice = Some(lattice()))));
    files.push((
        "planar_stack",
        with(&|nm| nm.provided.layer_stack = Some(LayerStackRecord::Planar(planar_stack()))),
    ));
    files.push((
        "extruded_stack",
        with(&|nm| nm.provided.layer_stack = Some(LayerStackRecord::Extruded(extruded_stack()))),
    ));
    files.push((
        "interface_blocks",
        with(&|nm| nm.provided.interface_blocks = Some(interface_blocks())),
    ));
    files.push(("recipe_counts", with(&|nm| nm.provided.recipe_counts = counts.clone())));
    let mut ok_all = true;
    for (name, nm) in &files {
        let path = dir.join(format!("meshes/{name}.rcfdmesh"));
        write_file(&path, nm).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let back = read_file(&path).unwrap();
        let d = native_equal(nm, &back);
        let same_bytes = to_bytes(&back).unwrap() == bytes;
        let ok = d.is_empty() && same_bytes && back.other.is_empty();
        println!(
            "R4 {name}: {} bytes; differences {d:?}; bytes equal on rewrite {same_bytes}: {}",
            bytes.len(),
            row(ok)
        );
        ok_all &= ok;
    }
    println!("R4: {}", row(ok_all));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok_all, "R4 missed");
}

/// The file's bytes with the `meta` section replaced.
fn with_meta(bytes: &[u8], meta: serde_json::Value) -> Vec<u8> {
    let mut c = Container::from_bytes(bytes).unwrap();
    c.put("meta", serde_json::to_vec(&meta).unwrap());
    c.to_bytes()
}

fn err_text<T>(r: rcfd_core::Result<T>) -> String {
    match r {
        Ok(_) => "accepted".into(),
        Err(e) => e.to_string(),
    }
}

#[test]
fn f1_newer_major_and_truncated_files_are_refused_with_a_location() {
    let dir = work_dir("f1");
    let mut ok_all = true;
    // (a) a newer major version, through the reader, the flow case and the solid case
    let major2 = json!({"format": "rcfd-mesh", "major": 2, "minor": 0});
    let fv_bytes = to_bytes(&fv_only(cavity(&dir))).unwrap();
    let p_fv = dir.join("meshes/major2.rcfdmesh");
    std::fs::write(&p_fv, with_meta(&fv_bytes, major2.clone())).unwrap();
    let tet10 = solid_boxes().into_iter().find(|(k, _)| *k == "tet10").unwrap().1;
    let p_solid = dir.join("meshes/major2_solid.rcfdmesh");
    std::fs::write(
        &p_solid,
        with_meta(&to_bytes(&solid_only(tet10.clone())).unwrap(), major2),
    )
    .unwrap();
    let located = |m: &str, path: &Path| {
        m.contains(&path.display().to_string()) && m.contains("section 'meta'") && m.contains("major version 2")
    };
    let m1 = err_text(read_file(&p_fv));
    let ok = located(&m1, &p_fv);
    println!("F1 (a) reader: {m1}: {}", row(ok));
    ok_all &= ok;
    let fv_case = build_mesh(&case_in(
        "[mesh]\nsource = \"file\"\nfile = \"meshes/major2.rcfdmesh\"\n",
        &dir,
    ));
    let m2 = fv_case
        .as_ref()
        .err()
        .map(|e| messages(e))
        .unwrap_or_else(|| "accepted".into());
    let ok = fv_case.as_ref().err().is_some_and(|e| {
        e.iter()
            .any(|d| d.path == "mesh.file" && located(&d.message, &dir.join("meshes/major2.rcfdmesh")))
    });
    println!("F1 (a) flow case: {m2}: {}", row(ok));
    ok_all &= ok;
    let solid_text = solid_file_text("meshes/major2_solid.rcfdmesh");
    let solid = SolidCase::parse_toml_in(&solid_text, &dir).and_then(|c| c.build());
    let m3 = solid
        .as_ref()
        .err()
        .map(|e| messages(e))
        .unwrap_or_else(|| "accepted".into());
    let ok = solid.as_ref().err().is_some_and(|e| {
        e.iter()
            .any(|d| d.path == "mesh.file" && located(&d.message, &dir.join("meshes/major2_solid.rcfdmesh")))
    });
    println!("F1 (a) solid case: {m3}: {}", row(ok));
    ok_all &= ok;
    // (b) a newer container version
    let mut v2 = fv_bytes.clone();
    v2[8..12].copy_from_slice(&2u32.to_le_bytes());
    let p_v2 = dir.join("meshes/container2.rcfdmesh");
    std::fs::write(&p_v2, &v2).unwrap();
    let m4 = err_text(read_file(&p_v2));
    let ok = m4.contains(&p_v2.display().to_string()) && m4.contains("byte 8") && m4.contains("container version 2");
    println!("F1 (b) container version: {m4}: {}", row(ok));
    ok_all &= ok;
    // (c) every proper prefix of a small file
    let small = NativeMesh {
        mesh: Some(gen::box_mesh([2, 2, 1], [1.0; 3], [Grading::Uniform; 3]).unwrap()),
        solid: Some(hex_box([0.0; 3], [1.0; 3], [1, 1, 1]).unwrap()),
        ..NativeMesh::default()
    };
    let full = to_bytes(&small).unwrap();
    let origin = dir.join("meshes/small.rcfdmesh").display().to_string();
    let mut refused = 0;
    let mut first_bad = None;
    for k in 0..full.len() {
        let r = std::panic::catch_unwind(|| err_text(from_bytes(&full[..k], &origin)));
        let good = r
            .as_ref()
            .is_ok_and(|m| m.contains(&origin) && m.contains("truncated") && m.contains(&format!("byte {k}")));
        if good {
            refused += 1;
        } else if first_bad.is_none() {
            first_bad = Some((k, r.unwrap_or_else(|_| "panicked".into())));
        }
    }
    let ok = refused == full.len();
    println!(
        "F1 (c) prefixes: {refused} of {} refused with the path, 'truncated' and the byte; first other {first_bad:?}: {}",
        full.len(),
        row(ok)
    );
    ok_all &= ok;
    // (d) the solid payload cut by 8 bytes with a correct frame
    let mut c = Container::from_bytes(&full).unwrap();
    let s = c.get("solid").unwrap().to_vec();
    c.put("solid", s[..s.len() - 8].to_vec());
    let m5 = err_text(from_bytes(&c.to_bytes(), &origin));
    let ok = m5.contains(&origin) && m5.contains("section 'solid'");
    println!("F1 (d) cut payload: {m5}: {}", row(ok));
    ok_all &= ok;
    println!("F1: {}", row(ok_all));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok_all, "F1 missed");
}

#[test]
fn f2_other_containers_and_extensions_are_refused() {
    let dir = work_dir("f2");
    let mut ok_all = true;
    let mesh = cavity(&dir);
    let mut check = |name: &str, ok: bool, detail: String| {
        println!("F2 {name}: {detail}: {}", row(ok));
        ok_all &= ok;
    };
    // a case container given as a mesh file
    rcfd_io::container::save_case(
        dir.join("meshes/case.rcfd"),
        &mesh,
        &SettingsTree::new(case_schema()),
        &[],
    )
    .unwrap();
    let r = build_mesh(&case_in(
        "[mesh]\nsource = \"file\"\nfile = \"meshes/case.rcfd\"\n",
        &dir,
    ));
    let m = r
        .as_ref()
        .err()
        .map(|e| messages(e))
        .unwrap_or_else(|| "accepted".into());
    check("case container", m.contains("mesh.file") && m.contains("rcfd-case"), m);
    // a native file without a finite-volume mesh in a flow case
    let tet10 = solid_boxes().into_iter().find(|(k, _)| *k == "tet10").unwrap().1;
    write_file(dir.join("meshes/solid.rcfdmesh"), &solid_only(tet10.clone())).unwrap();
    let r = build_mesh(&case_in(
        "[mesh]\nsource = \"file\"\nfile = \"meshes/solid.rcfdmesh\"\n",
        &dir,
    ));
    let m = r
        .as_ref()
        .err()
        .map(|e| messages(e))
        .unwrap_or_else(|| "accepted".into());
    check(
        "no fv mesh, flow case",
        m.contains("mesh.file") && m.contains("holds no finite-volume mesh"),
        m,
    );
    // a native file without a solid mesh in a solid case, and another extension
    write_file(dir.join("meshes/fv.rcfdmesh"), &fv_only(mesh.clone())).unwrap();
    let solid_with = |file: &str| {
        let text = solid_file_text(file);
        match SolidCase::parse_toml_in(&text, &dir).and_then(|c| c.build()) {
            Ok(_) => "accepted".to_string(),
            Err(e) => messages(&e),
        }
    };
    let m = solid_with("meshes/fv.rcfdmesh");
    check(
        "no solid mesh, solid case",
        m.contains("mesh.file") && m.contains("holds no solid mesh"),
        m,
    );
    let m = solid_with("meshes/x.vtk");
    check(
        "other extension, solid case",
        m.contains("mesh.file: 'meshes/x.vtk': only Gmsh .msh files are read"),
        m,
    );
    // refusals at write
    let mut prop = hex_box([0.0; 3], [1.0; 3], [1, 1, 1]).unwrap();
    prop.set_block_property(0, BlockProperty::solid(SolidFormulation::Full))
        .unwrap();
    let m = err_text(to_bytes(&solid_only(prop)));
    check(
        "block property at write",
        m.contains("block 0") && m.contains("block property"),
        m,
    );
    let mut bad_set = fv_only(mesh.clone());
    bad_set.node_sets.insert("bad".into(), vec![mesh.n_points()]);
    let m = err_text(to_bytes(&bad_set));
    check(
        "node set out of range at write",
        m.contains("'bad'") && m.contains("out of range"),
        m,
    );
    let m = err_text(to_bytes(&NativeMesh::default()));
    check("neither mesh at write", m.contains("neither"), m);
    let ok = ok_all;
    println!("F2: {}", row(ok));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok, "F2 missed");
}

#[test]
fn h1_files_without_the_magic_keep_their_content_hash() {
    // ADR 0936, table DH: the content hashes of the twelve samples, recorded at e2943556
    let table: [(&str, u64); 12] = [
        ("hex_v2.2_ascii.msh", 0x81176da887c0f68b),
        ("hex_v2.2_bin.msh", 0x81176da887c0f68b),
        ("hex_v4.1_ascii.msh", 0x81176da887c0f68b),
        ("hex_v4.1_bin.msh", 0x81176da887c0f68b),
        ("prism_v2.2_ascii.msh", 0xf80cd848558bcb28),
        ("prism_v2.2_bin.msh", 0xa61cba20501e8730),
        ("prism_v4.1_ascii.msh", 0x12317bed4ee51228),
        ("prism_v4.1_bin.msh", 0x3892e75780aed1b0),
        ("tet_v2.2_ascii.msh", 0x72fc8c9088b711d0),
        ("tet_v4.1_ascii.msh", 0x72fc8c9088b711d0),
        ("tet_v2.2_bin.msh", 0x9bfac88b3f38db21),
        ("tet_v4.1_bin.msh", 0x9bfac88b3f38db21),
    ];
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data");
    let dir = work_dir("h1");
    let mut equal = 0;
    for (name, want) in table {
        let path = data.join(name);
        let magic = native_mesh::has_magic(&path);
        let file = path.display().to_string().replace('\\', "/");
        let got = build_mesh(&case_in(
            &format!("[mesh]\nsource = \"file\"\nfile = \"{file}\"\n"),
            &dir,
        ))
        .map(|m| m.content_hash());
        let ok = !magic && got.as_ref().is_ok_and(|h| *h == want);
        println!(
            "H1 {name}: magic {magic}; content_hash {:?} against {want:016x}: {}",
            got.map(|h| format!("{h:016x}")).map_err(|e| messages(&e)),
            row(ok)
        );
        equal += usize::from(ok);
    }
    let ok = equal == 12;
    println!("H1: {equal} of 12: {}", row(ok));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok, "H1 missed");
}

fn with_topology(m: &Mesh, f: impl FnOnce(&mut MeshTopology)) -> Mesh {
    let mut t = m.topology().clone();
    f(&mut t);
    Mesh::from_topology(t).unwrap()
}

/// A copy of `s` with node numbers mapped by `renumber`, coordinates by `node`, and surface faces by `face`.
fn rebuild(
    s: &SolidMesh,
    renumber: &dyn Fn(usize) -> usize,
    node: &dyn Fn(usize, [f64; 3]) -> [f64; 3],
    face: &dyn Fn(&str, FaceRef) -> FaceRef,
) -> SolidMesh {
    let n = s.nodes().len();
    let mut nodes = vec![[0.0; 3]; n];
    for (i, p) in s.nodes().iter().enumerate() {
        nodes[renumber(i)] = node(i, *p);
    }
    let mut out = SolidMesh::new(nodes).unwrap();
    for b in s.blocks() {
        out.add_block(b.kind(), b.connectivity().iter().map(|&i| renumber(i)).collect())
            .unwrap();
    }
    for name in s.node_set_names() {
        out.add_node_set(name, s.node_set(name).unwrap().iter().map(|&i| renumber(i)).collect())
            .unwrap();
    }
    for name in s.element_set_names() {
        out.add_element_set(name, s.element_set(name).unwrap().to_vec())
            .unwrap();
    }
    for name in s.surface_set_names() {
        out.add_surface_set(
            name,
            s.surface_set(name).unwrap().iter().map(|&f| face(name, f)).collect(),
        )
        .unwrap();
    }
    out
}

fn ulp_up(x: f64) -> f64 {
    f64::from_bits(x.to_bits() + 1)
}

#[test]
fn n1_comparators_see_one_unit_in_the_last_place() {
    let dir = work_dir("n1");
    let mesh = cavity(&dir);
    let sector = generator_mesh("annulus_3d_sector", &dir);
    let tet10 = solid_boxes().into_iter().find(|(k, _)| *k == "tet10").unwrap().1;
    let mut seen = 0;
    let mut report = |name: &str, d: Vec<String>, part: &str| {
        let ok = d.iter().any(|x| x.contains(part));
        println!("N1 {name}: {d:?}: {}", row(ok));
        seen += usize::from(ok);
    };
    let same_fv = mesh_differences(&mesh, &mesh.clone()).is_empty();
    let same_solid = solid_differences(&tet10, &tet10.clone()).is_empty();
    println!("N1 control: identical copies give no differences: fv {same_fv}, solid {same_solid}");
    let moved = with_topology(&mesh, |t| t.points[5][0] = ulp_up(t.points[5][0]));
    report("coordinate", mesh_differences(&mesh, &moved), "points");
    let kind = with_topology(&mesh, |t| t.patches[0].kind = PatchKind::Inlet);
    report("patch kind", mesh_differences(&mesh, &kind), "kind");
    let turned = with_topology(&sector, |t| {
        let p = t
            .patches
            .iter_mut()
            .find(|p| p.rotation.is_some())
            .expect("a rotated patch");
        let r = p.rotation.as_mut().unwrap();
        r.angle = ulp_up(r.angle);
    });
    report("rotation angle", mesh_differences(&sector, &turned), "rotation");
    // two mid-edge nodes of element 0 (local 4 and 5) exchange their numbers
    let (g4, g5) = (tet10.element_nodes(0)[4], tet10.element_nodes(0)[5]);
    let swap = move |i: usize| {
        if i == g4 {
            g5
        } else if i == g5 {
            g4
        } else {
            i
        }
    };
    let swapped = rebuild(&tet10, &swap, &|_, p| p, &|_, f| f);
    report(
        "mid-edge nodes swapped",
        solid_differences(&tet10, &swapped),
        "connectivity",
    );
    let name = tet10.surface_set_names().next().unwrap().to_string();
    let first = tet10.surface_set(&name).unwrap()[0];
    let other_face = (0..4)
        .map(|face| FaceRef {
            element: first.element,
            face,
        })
        .find(|f| !tet10.surface_set(&name).unwrap().contains(f))
        .unwrap();
    let changed = rebuild(&tet10, &|i| i, &|_, p| p, &|n, f| {
        if n == name && f == first {
            other_face
        } else {
            f
        }
    });
    report("surface face", solid_differences(&tet10, &changed), "surface sets");
    let nudged = rebuild(
        &tet10,
        &|i| i,
        &|i, p| if i == 3 { [ulp_up(p[0]), p[1], p[2]] } else { p },
        &|_, f| f,
    );
    report("solid node", solid_differences(&tet10, &nudged), "nodes");
    let ok = seen == 6 && same_fv && same_solid;
    println!("N1: {seen} of 6 seen: {}", row(ok));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok, "N1 missed");
}
