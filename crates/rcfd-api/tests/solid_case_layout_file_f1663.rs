//! F-1663 (ADR 1745 amendment 10): `[layout]` on a mesh from a file. F1: the same bytes as on the generator; F2: a mesh that is
//! not the box of the generator is refused with the words of every other mesh; F3: the lengths are found from the nodes.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase};
use rcfd_fem::builders::{hex_box, tet_box};
use rcfd_fem::{ElementKind, SolidMesh};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const N: [usize; 3] = [24, 12, 12];
const SIDES: [f64; 3] = [0.024, 0.012, 0.012];
const FROM_FILE: &str = "source = \"file\"\nfile = \"block.rcfdmesh\"";

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1663-file").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A bracket held at one end, with a force on a side and a place that stays full.
fn case(mesh: &str, origin: [f64; 3]) -> String {
    let [x, y, z] = origin;
    format!(
        "[mesh]\n{mesh}\n\n[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n\n\
         [constraints.wall]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [loads.push]\nkind = \"surface_force\"\nset = \"zmax\"\nforce = [0.0, 0.0, -100.0]\n\n\
         [layout]\nvolume_share = 0.4\nsmallest_wall = 0.003\nrounds = 10\n\n\
         [layout.full.lid]\nbox_min = [{x:?}, {y:?}, {:?}]\nbox_max = [{:?}, {:?}, {:?}]\n",
        z + 0.011,
        x + 0.024,
        y + 0.012,
        z + 0.012
    )
}

fn write(dir: &Path, mesh: SolidMesh) {
    let native = NativeMesh {
        solid: Some(mesh),
        ..Default::default()
    };
    write_file(dir.join("block.rcfdmesh"), &native).unwrap();
}

/// The files of a run with their bytes; the report without the names of the files.
fn files(dir: &Path, text: &str) -> BTreeMap<String, Vec<u8>> {
    std::fs::write(dir.join("case.toml"), text).unwrap();
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    match run_solid_case_any(dir.join("case.toml"), Some(&out)) {
        Ok(CaseRun::Layout(_)) => {}
        Ok(_) => panic!("not a layout"),
        Err(d) => panic!("{d:?}\n{text}"),
    }
    let read = |e: std::io::Result<std::fs::DirEntry>| {
        let path = e.unwrap().path();
        let mut bytes = std::fs::read(&path).unwrap();
        if let Ok(Value::Object(mut report)) = serde_json::from_slice(&bytes) {
            report.remove("outputs");
            bytes = Value::Object(report).to_string().into_bytes();
        }
        (path.file_name().unwrap().to_string_lossy().into_owned(), bytes)
    };
    std::fs::read_dir(&out).unwrap().map(read).collect()
}

#[test]
fn f1_the_same_bytes_as_on_the_generator() {
    for (name, origin) in [("zero", [0.0; 3]), ("away", [0.1, -0.35, 1.2])] {
        let (a, b) = (scratch(&format!("{name}-a")), scratch(&format!("{name}-b")));
        let generator = format!("lengths = {SIDES:?}\ndivisions = {N:?}\norigin = {origin:?}");
        write(&b, hex_box(origin, SIDES, N).unwrap());
        let one = files(&a, &case(&generator, origin));
        let other = files(&b, &case(FROM_FILE, origin));
        println!(
            "F1 {name}: {:?}",
            one.iter().map(|(n, b)| (n, b.len())).collect::<Vec<_>>()
        );
        assert!(
            one.contains_key("report.json") && one.contains_key("result.vtu"),
            "F1 {name}"
        );
        assert!(one.keys().eq(other.keys()), "F1 {name}: {:?}", other.keys());
        let differ: Vec<&String> = one.keys().filter(|k| one[*k] != other[*k]).collect();
        assert!(differ.is_empty(), "F1 {name}: {differ:?} differ");
    }
}

/// A mesh of the nodes and cells with the sets of `like` that the case names.
fn with_sets(nodes: Vec<[f64; 3]>, cells: Vec<usize>, like: &SolidMesh) -> SolidMesh {
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(ElementKind::Hex8, cells).unwrap();
    mesh.add_element_set("all", (0..mesh.n_elements()).collect()).unwrap();
    mesh.add_node_set("xmin", like.node_set("xmin").unwrap().to_vec())
        .unwrap();
    mesh.add_surface_set("zmax", like.surface_set("zmax").unwrap()[..1].to_vec())
        .unwrap();
    mesh
}

fn build(name: &str, mesh: SolidMesh, origin: [f64; 3]) -> Result<(), Vec<Diagnostic>> {
    let dir = scratch(name);
    write(&dir, mesh);
    SolidCase::parse_toml_in(&case(FROM_FILE, origin), &dir)?
        .build()
        .map(|_| ())
}

#[test]
fn f2_another_mesh_is_refused() {
    let whole = hex_box([0.0; 3], SIDES, N).unwrap();
    let (nodes, cells) = (whole.nodes().to_vec(), whole.blocks()[0].connectivity().to_vec());
    let mut moved = nodes.clone();
    let middle = nodes.len() / 2 + 3;
    moved[middle][0] = f64::from_bits(moved[middle][0].to_bits() + 1);
    let mut turned = cells.clone();
    (0..8).for_each(|k| turned.swap(k, 8 + k));
    // the last cell but one, whose nodes other cells have too
    let fewer = [&cells[..cells.len() - 16], &cells[cells.len() - 8..]].concat();
    // the sets and the mesh as they are: taken, so that what is refused below is the change
    let same = with_sets(nodes.clone(), cells.clone(), &whole);
    build("same", same, [0.0; 3]).unwrap();
    for (name, mesh) in [
        ("a node moved", with_sets(moved, cells, &whole)),
        ("two cells in the other order", with_sets(nodes.clone(), turned, &whole)),
        ("a cell less", with_sets(nodes, fewer, &whole)),
        ("tet4", tet_box([0.0; 3], SIDES, N).unwrap()),
    ] {
        let told = build(name, mesh, [0.0; 3]).expect_err(name);
        println!("F2 {name}: {told:?}");
        assert!(
            told.iter()
                .any(|d| d.path == "mesh" && d.message.contains("[layout] needs a box of hex8")),
            "F2 {name}: {told:?}"
        );
    }
}

#[test]
fn f3_the_lengths_are_found_from_the_nodes() {
    let (mut missed, mut n) = (Vec::new(), 0);
    let sides = [1.0 / 3.0, 0.1, 2.0 / 7.0];
    for origin in [0.0, 0.1, -7.3] {
        for length in sides {
            for cells in [6, 10, 48] {
                // the side along x; the cells are cubes
                let h = length / cells as f64;
                let text = case(FROM_FILE, [0.0; 3]);
                let text = text[..text.find("[layout.full").unwrap()]
                    .replace("0.003", &format!("{:?}", 3.5 * h))
                    .replace("volume_share = 0.4", "volume_share = 0.8");
                let dir = scratch("lengths");
                write(
                    &dir,
                    hex_box([origin, 0.0, origin], [length, 4.0 * h, 4.0 * h], [cells, 4, 4]).unwrap(),
                );
                let told = SolidCase::parse_toml_in(&text, &dir).and_then(|c| c.build().map(|_| ()));
                n += 1;
                if let Err(d) = told {
                    missed.push(format!("{length} m from {origin} m in {cells} cells: {d:?}"));
                }
            }
        }
    }
    println!("F3 {} of {n} taken", n - missed.len());
    assert!(missed.is_empty() && n == 27, "F3: {missed:#?}");
}
