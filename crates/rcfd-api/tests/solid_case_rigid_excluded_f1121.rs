//! F-1121 (ADR 1284 D8): `rigid_sets.<name>.element_set` together with `mesh.excluded_sets` (F-1120), on the block of ADR
//! 1280: a rigid set that is excluded whole is refused at its key and writes nothing (E1); one that loses a part is rigid
//! with the rest (E2). Every value is printed.

use rcfd_api::solid_case::{run_solid_case_any, SolidCase};
use rcfd_fem::builders::hex_box;
use rcfd_fem::{Constraint, SolidMesh};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Three slabs of 2 x 2 Hex8 at x = 0, 1/16, 9/16, 17/16: `layer`, `inner`, `outer`; `region` is the last two.
fn block_mesh() -> SolidMesh {
    let xs = [0.0, 0.0625, 0.5625, 1.0625];
    let unit = hex_box([0.0; 3], [3.0, 1.0, 1.0], [3, 2, 2]).unwrap();
    let points = unit.nodes().iter().map(|p| [xs[p[0].round() as usize], p[1], p[2]]);
    let mut m = SolidMesh::new(points.collect()).unwrap();
    for b in unit.blocks() {
        m.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    m.add_node_set("xmin", unit.node_set("xmin").unwrap().to_vec()).unwrap();
    for (name, lo, hi) in [
        ("layer", 0.0, 1.0),
        ("inner", 1.0, 2.0),
        ("outer", 2.0, 3.0),
        ("region", 1.0, 3.0),
    ] {
        let inside = |e: &usize| {
            let nodes = unit.element_nodes(*e);
            let x = nodes.iter().map(|&a| unit.nodes()[a][0]).sum::<f64>() / nodes.len() as f64;
            x > lo && x < hi
        };
        m.add_element_set(name, (0..unit.n_elements()).filter(inside).collect())
            .unwrap();
    }
    m
}

fn text(excluded: &str, rigid: &str, analysis: &str) -> String {
    let mut t = format!(
        "title = \"rigid and excluded\"\n\n[mesh]\nsource = \"file\"\nfile = \"m.rcfdmesh\"\nexcluded_sets = [\"{excluded}\"]\n\n"
    );
    for (name, density) in [("layer", 7850.0), ("inner", 7850.0), ("outer", 2700.0)] {
        t += &format!(
            "[materials.{name}]\nelement_set = \"{name}\"\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = {density:?}\n\n"
        );
    }
    t + &format!(
        "[constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n[rigid_sets.r]\nelement_set = \"{rigid}\"\n\n{analysis}"
    )
}

/// The case in a folder of its own, with an empty folder `out`.
fn write_case(tag: &str, text: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1121_excluded").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("out")).unwrap();
    let native = NativeMesh {
        solid: Some(block_mesh()),
        ..Default::default()
    };
    write_file(dir.join("m.rcfdmesh"), &native).unwrap();
    std::fs::write(dir.join("case.toml"), text).unwrap();
    dir
}

/// The files of a run by name; the report without its `outputs` (they hold the folder).
fn files(tag: &str, text: &str) -> Vec<(String, Vec<u8>)> {
    let dir = write_case(tag, text);
    run_solid_case_any(dir.join("case.toml"), Some(&dir.join("out")))
        .map(|_| ())
        .unwrap_or_else(|d| panic!("{tag}: {d:?}"));
    let mut all = Vec::new();
    for e in std::fs::read_dir(dir.join("out")).unwrap() {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        let mut bytes = std::fs::read(&p).unwrap();
        if name == "report.json" {
            let mut v: Value = serde_json::from_slice(&bytes).unwrap();
            v.as_object_mut().unwrap().remove("outputs");
            bytes = serde_json::to_vec(&v).unwrap();
        }
        all.push((name, bytes));
    }
    all.sort();
    all
}

#[test]
fn e1_a_rigid_set_that_is_excluded_whole_is_refused() {
    let gravity = "[loads.weight]\nkind = \"gravity\"\nacceleration = [0.0, 0.0, -9.81]\n";
    let t = text("region", "region", gravity);
    let dir = write_case("e1", &t);
    let d = run_solid_case_any(dir.join("case.toml"), Some(&dir.join("out")))
        .map(|_| ())
        .expect_err("refused");
    let written = std::fs::read_dir(dir.join("out")).unwrap().count();
    println!("E1: {d:?}, {written} files");
    let line = t.lines().position(|l| l == "element_set = \"region\"").map(|i| i + 1);
    assert_eq!(d.len(), 1);
    assert_eq!((d[0].path.as_str(), d[0].line), ("rigid_sets.r.element_set", line));
    assert!(d[0].message.contains("'region'") && d[0].message.contains("mesh.excluded_sets"));
    assert_eq!(written, 0);
}

#[test]
fn e2_a_rigid_set_that_loses_a_part_is_rigid_with_the_rest() {
    let modal = "[analysis]\ntype = \"modal\"\nmodes = 3\n";
    let t = text("outer", "region", modal);
    let dir = write_case("e2_model", &t);
    let setup = SolidCase::parse_toml_in(&t, &dir).unwrap().build().unwrap();
    let m = setup.model.mesh();
    let sets: Vec<(&[usize], [f64; 3])> = setup
        .model
        .constraints()
        .iter()
        .filter_map(|c| match c {
            Constraint::RigidSet { set, reference, .. } => Some((m.node_set(set).unwrap(), *reference)),
            _ => None,
        })
        .collect();
    assert_eq!(sets.len(), 1);
    let (nodes, at) = sets[0];
    let want: Vec<usize> = (0..m.nodes().len()).filter(|&i| m.nodes()[i][0] > 0.05).collect();
    let off = [0.3125, 0.5, 0.5].iter().zip(at).map(|(a, b)| (a - b).abs());
    let off = off.fold(0.0, f64::max);
    println!(
        "E2: {} nodes, reference {at:?}, off by {off:e} (limit 1e-12)",
        nodes.len()
    );
    assert!(nodes == want && want.len() == 18);
    assert!(off <= 1e-12);
    let a = files("e2_region", &t);
    let b = files("e2_inner", &text("outer", "inner", modal));
    let list: Vec<String> = a.iter().map(|(n, v)| format!("{n} {} bytes", v.len())).collect();
    println!("E2: {} equal: {}", list.join(", "), a == b);
    assert!(!a.is_empty() && a == b);
}
