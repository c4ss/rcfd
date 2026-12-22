//! F-1024 (ADR 1339): `import_mesh` counts every element the Fluent, CGNS and Exodus II readers leave out, and the readers refuse the
//! other elements they cannot use. Rows D-F, D-C, D-E, K and R of the registration. The files are written here, but for the Exodus II ones:
//! `data/exodus_edge_face_blocks_f1024.exo` (its script lies beside it) and the samples of `rcfd-io`.

#[path = "../../rcfd-io/tests/cgns_support/mod.rs"]
#[allow(dead_code)]
mod cgns_support;
#[path = "../../rcfd-io/tests/hdf5_support/mod.rs"]
mod hdf5_support;

use cgns_support::{base, bc, file, n, section, D};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::Mesh;
use rcfd_project::Project;
use rcfd_workspace::{Answer, RpcError, Workspace};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const EXODUS: &str = "../rcfd-io/tests/data/exodus_tet_two_blocks.exo";
const EXODUS_BLOCKS: &str = "tests/data/exodus_edge_face_blocks_f1024.exo";

fn sample(rel: &str) -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

struct Bench {
    root: PathBuf,
    ws: Workspace,
}

impl Bench {
    fn new(name: &str) -> Bench {
        let dir = std::env::temp_dir().join(format!("rcfd-ws-f1024d-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Project::create(&dir, name, "test").unwrap();
        let ws = Workspace::open(&dir).unwrap();
        let root = ws.root().to_path_buf();
        std::fs::create_dir_all(root.join("incoming")).unwrap();
        Bench { root, ws }
    }
    fn import(&self, name: &str) -> Result<Value, RpcError> {
        match self
            .ws
            .call("import_mesh", &json!({"path": format!("incoming/{name}")}))
            .unwrap()?
        {
            Answer::Value(v) => Ok(v),
            other => panic!("not a value: {other:?}"),
        }
    }
    /// Write and import a file: the `dropped_elements` warnings of the result and of the sidecar.
    fn dropped(&self, name: &str, bytes: &[u8]) -> [Vec<Value>; 2] {
        std::fs::write(self.root.join("incoming").join(name), bytes).unwrap();
        let result = self.import(name).unwrap_or_else(|e| panic!("{name}: {}", e.message));
        let text = std::fs::read(self.root.join(format!("meshes/{name}.import.json"))).unwrap();
        let sidecar: Value = serde_json::from_slice(&text).unwrap();
        [result, sidecar].map(|v| {
            let all = v["warnings"].as_array().unwrap();
            all.iter()
                .filter(|w| w["code"] == "dropped_elements")
                .cloned()
                .collect()
        })
    }
}

/// Two unit hexahedra along x in Fluent form. `loose`: 2 faces on no cell in the interior zone and 3 declared cells that no face
/// names. `bad_wall`: one face on no cell in the wall zone.
fn fluent(loose: bool, bad_wall: bool) -> Vec<u8> {
    let quad = |p: [[usize; 3]; 4], c0: usize, c1: usize| {
        let ids: Vec<String> = p
            .iter()
            .map(|q| format!("{:x}", 1 + q[0] + 3 * q[1] + 6 * q[2]))
            .collect();
        format!("{} {c0} {c1}\n", ids.join(" "))
    };
    let mid = [[1, 0, 0], [1, 1, 0], [1, 1, 1], [1, 0, 1]];
    let mut s = String::from("(2 3)\n(10 (0 1 c 0 3))\n(10 (1 1 c 1 3)(\n");
    for z in 0..2 {
        for y in 0..2 {
            for x in 0..3 {
                s += &format!("{x} {y} {z}\n");
            }
        }
    }
    let cells = if loose { 5 } else { 2 };
    s += &format!("))\n(12 (0 1 {cells} 0))\n(12 (7 1 {cells} 1 4))\n(13 (0 1 e 0 0))\n");
    s += &format!("(13 (2 1 {} 2 4)(\n", if loose { 3 } else { 1 });
    s += &quad(mid, 1, 2);
    if loose {
        s += &quad([[0, 0, 0], [2, 0, 0], [2, 1, 0], [0, 1, 0]], 0, 0);
        s += &quad([[0, 0, 1], [2, 0, 1], [2, 1, 1], [0, 1, 1]], 0, 0);
    }
    s += "))\n(13 (4 4 4 4 4)(\n";
    s += &quad([[0, 0, 0], [0, 0, 1], [0, 1, 1], [0, 1, 0]], 1, 0);
    s += "))\n(13 (5 5 5 5 4)(\n";
    s += &quad([[2, 0, 0], [2, 1, 0], [2, 1, 1], [2, 0, 1]], 2, 0);
    s += "))\n(13 (3 6 d 3 4)(\n";
    for (x, c) in [(0, 1), (1, 2)] {
        s += &quad([[x, 0, 0], [x + 1, 0, 0], [x + 1, 0, 1], [x, 0, 1]], c, 0);
        s += &quad([[x, 1, 0], [x, 1, 1], [x + 1, 1, 1], [x + 1, 1, 0]], c, 0);
        s += &quad([[x, 0, 0], [x, 1, 0], [x + 1, 1, 0], [x + 1, 0, 0]], c, 0);
        s += &quad([[x, 0, 1], [x + 1, 0, 1], [x + 1, 1, 1], [x, 1, 1]], c, 0);
    }
    if bad_wall {
        s += &quad([[0, 0, 0], [2, 0, 0], [2, 1, 0], [0, 1, 0]], 0, 0);
    }
    s += "))\n(45 (7 fluid fluid)())\n(45 (3 wall sides)())\n(45 (4 pressure-inlet in)())\n(45 (5 pressure-outlet out)())\n(45 (2 interior mid)())\n";
    s.into_bytes()
}

const CUBE: [[f64; 3]; 10] = [
    [0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0],
    [1.0, 1.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, 0.0, 1.0],
    [1.0, 0.0, 1.0],
    [1.0, 1.0, 1.0],
    [0.0, 1.0, 1.0],
    [2.0, 0.0, 0.0],
    [2.0, 1.0, 0.0],
];

/// One HEXA_8 with a boundary condition on its lower face; `more`: further sections, from element 3 on.
fn cgns(more: Vec<cgns_support::N>) -> Vec<u8> {
    let mut sections = vec![
        section("Hex", 17, 1, 1, (1..=8).collect(), None, false),
        section("Bottom", 7, 2, 1, vec![1, 4, 3, 2], None, false),
    ];
    sections.extend(more);
    let bcs = vec![bc("bottom", "BCWall", Some("FaceCenter"), Some((2, 2)), None)];
    let library = n("CGNSLibraryVersion", "CGNSLibraryVersion_t", D::R4(vec![4.0]), vec![]);
    file(&[library, base(&CUBE, 1, sections, bcs, false)], 0)
}

/// One TRI_3 and one QUAD_4 on no cell face, and one QUAD_4 that is the upper face of the cell.
fn cgns_loose() -> Vec<u8> {
    cgns(vec![
        section("Tri", 5, 3, 1, vec![2, 9, 3], None, false),
        section("Quads", 7, 4, 2, vec![2, 9, 10, 3, 5, 6, 7, 8], None, false),
    ])
}

fn row(id: &str, got: &[Vec<Value>; 2], total: usize, by: Value) -> bool {
    let ok = got
        .iter()
        .all(|w| w.len() == 1 && w[0]["elements"] == total && w[0]["by_type"] == by);
    println!(
        "{id}: result {:?}, sidecar equal {}: {}",
        got[0],
        got[0] == got[1],
        if ok { "met" } else { "MISSED" }
    );
    ok
}

#[test]
fn dropped_elements_are_counted_in_the_result_and_the_sidecar() {
    let b = Bench::new("count");
    let f = b.dropped("f.msh", &fluent(true, false));
    let c = b.dropped("c.cgns", &cgns_loose());
    let e = b.dropped("e.exo", &sample(EXODUS_BLOCKS));
    let kinds = |k: [(&str, usize); 2]| json!(k.map(|(t, n)| json!({"type": t, "elements": n})));
    let ok = [
        row("D-F", &f, 5, kinds([("face_on_no_cell", 2), ("cell_without_faces", 3)])),
        row("D-C", &c, 2, kinds([("QUAD_4", 1), ("TRI_3", 1)])),
        row("D-E", &e, 5, kinds([("edge_block", 3), ("face_block", 2)])),
    ];
    let _ = std::fs::remove_dir_all(&b.root);
    assert!(ok.iter().all(|x| *x), "{ok:?}");
}

#[test]
fn files_without_dropped_elements_give_no_warning_and_the_same_mesh() {
    let b = Bench::new("none");
    let mut ok = true;
    let read = |name: &str| -> Mesh {
        let p = b.root.join("meshes").join(name);
        match name.rsplit_once('.').unwrap().1 {
            "msh" => rcfd_io::read_msh_file(p),
            "cgns" => rcfd_io::cgns::read_file(p),
            _ => rcfd_io::exodus::read_file(p),
        }
        .unwrap()
    };
    for (ext, with, without) in [
        ("msh", fluent(true, false), fluent(false, false)),
        ("cgns", cgns_loose(), cgns(vec![])),
        ("exo", sample(EXODUS_BLOCKS), sample(EXODUS)),
    ] {
        let (a, z) = (format!("a.{ext}"), format!("z.{ext}"));
        b.dropped(&a, &with);
        let none = b.dropped(&z, &without).iter().all(|w| w.is_empty());
        let same = read(&a).content_hash() == read(&z).content_hash();
        println!("K {ext}: no warning {none}, same mesh {same}");
        ok &= none && same;
    }
    let _ = std::fs::remove_dir_all(&b.root);
    assert!(ok, "K missed");
}

/// A CalculiX deck: one C3D8 and, as element 2, one element of type `ty` on the nodes `nodes`.
fn deck(ty: &str, nodes: &[usize]) -> Vec<u8> {
    let mut s = String::from("*NODE\n");
    for (i, p) in CUBE.iter().enumerate() {
        s += &format!("{}, {:?}, {:?}, {:?}\n", i + 1, p[0], p[1], p[2]);
    }
    for i in 11..=20 {
        s += &format!("{i}, 3.0, {i}.0, 0.5\n");
    }
    let list: Vec<String> = nodes.iter().map(|x| x.to_string()).collect();
    s += "*ELEMENT, TYPE=C3D8, ELSET=body\n1, 1, 2, 3, 4, 5, 6, 7, 8\n";
    s += &format!("*ELEMENT, TYPE={ty}, ELSET=more\n2, {}\n", list.join(", "));
    s.into_bytes()
}

fn renamed(bytes: Vec<u8>, from: &[u8], to: &[u8]) -> Vec<u8> {
    assert_eq!(from.len(), to.len());
    let at = bytes
        .windows(from.len())
        .position(|w| w == from)
        .expect("the type name");
    let mut out = bytes;
    out[at..at + to.len()].copy_from_slice(to);
    out
}

#[test]
fn elements_that_are_not_counted_are_refused() {
    let b = Bench::new("refuse");
    let all: Vec<usize> = (1..=20).collect();
    let io = |f: &str| sample(&format!("../rcfd-io/tests/data/{f}"));
    // name, bytes, and what the error must hold (one of them)
    let files: Vec<(&str, Vec<u8>, &[&str])> = vec![
        ("b31.inp", deck("B31", &all[..2]), &["B31"]),
        ("t3d2.inp", deck("T3D2", &all[..2]), &["T3D2"]),
        ("c3d10.inp", deck("C3D10", &all[..10]), &["C3D10"]),
        ("c3d20.inp", deck("C3D20", &all), &["C3D20"]),
        ("s6.inp", deck("S6", &all[..6]), &["S6"]),
        ("mass.inp", deck("MASS", &all[..1]), &["MASS"]),
        ("s4.inp", deck("S4", &[2, 9, 10, 3]), &["S4", "element 2"]),
        (
            "sphere.exo",
            renamed(io("exodus_shell4.exo"), b"SHELL4", b"SPHERE"),
            &["SPHERE"],
        ),
        (
            "bar2.exo",
            renamed(io("exodus_shell4.exo"), b"SHELL4", b"BAR2\0\0"),
            &["BAR2"],
        ),
        ("shell4.exo", io("exodus_shell4.exo"), &["SHELL4"]),
        ("wedge6.exo", io("exodus_wedge6.exo"), &["WEDGE6"]),
        (
            "bar.cgns",
            cgns(vec![section("Bar", 3, 3, 1, vec![2, 9], None, false)]),
            &["BAR_2"],
        ),
        (
            "node.cgns",
            cgns(vec![section("Node", 2, 3, 1, vec![9], None, false)]),
            &["NODE"],
        ),
        ("wall.msh", fluent(false, true), &["sides", "face"]),
    ];
    let mut met = 0;
    let mut check = |name: &str, words: &[&str]| {
        let r = b.import(name);
        let written = b.root.join("meshes").join(name).exists();
        let text = r.map_or_else(|e| e.message, |_| "IMPORTED".to_string());
        let ok = text != "IMPORTED" && !written && words.iter().any(|w| text.contains(w));
        println!(
            "R {name}: \"{text}\", written {written}: {}",
            if ok { "met" } else { "MISSED" }
        );
        met += usize::from(ok);
    };
    for (name, bytes, words) in &files {
        std::fs::write(b.root.join("incoming").join(name), bytes).unwrap();
        check(name, words);
    }
    // a polyMesh whose last patch is not in `boundary`
    let dir = b.root.join("incoming/of/polyMesh");
    let mesh = box_mesh([2, 1, 1], [1.0; 3], [Grading::Uniform; 3]).unwrap();
    rcfd_io::openfoam::write_dir(&mesh, &dir).unwrap();
    let text = std::fs::read_to_string(dir.join("boundary")).unwrap();
    let last = &mesh.patches().last().unwrap().name;
    let (head, cut) = (mesh.patches().len(), text.find(&format!("    {last}\n")).unwrap());
    let short = text[..cut].replacen(&format!("\n{head}\n("), &format!("\n{}\n(", head - 1), 1) + ")\n";
    assert!(
        short.contains(&format!("\n{}\n(", head - 1)),
        "the count was not replaced"
    );
    std::fs::write(dir.join("boundary"), short).unwrap();
    check("of", &["face", "patch"]);
    let _ = std::fs::remove_dir_all(&b.root);
    println!("R: {met} of 15");
    assert_eq!(met, 15);
}
