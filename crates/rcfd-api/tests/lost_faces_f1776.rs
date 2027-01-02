//! F-1776 (ADR 1832), flow cases: a surface of the mesh file that lacks faces which an earlier group has. D: the run is the
//! one of a file that gives each face one group, to the last bit, but for the warning; E: `rcfd check` says it with the key
//! that names the surface. Every value is printed.

use rcfd_api::case::Case;
use rcfd_api::rules::dynamic_setup_diagnostics;
use rcfd_api::runctl::check_only;
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_fem::builders::tet_box;
use serde_json::Value;
use std::path::{Path, PathBuf};

/// A box of 4 x 4 x 4 cubes of six tetrahedra as Gmsh 2.2, each side of `groups` listed once for each group that has it.
fn write(name: &str, groups: &[(&str, &[&str])]) -> PathBuf {
    let m = tet_box([0.0; 3], [1.0; 3], [4; 3]).unwrap();
    let row = |n: &[usize]| n.iter().map(|n| (n + 1).to_string()).collect::<Vec<_>>().join(" ");
    let mut cells = Vec::new();
    for (g, (_, sides)) in groups.iter().enumerate() {
        for &f in sides.iter().flat_map(|s| m.surface_set(s).unwrap()) {
            cells.push(format!("2 2 {} 1 {}", g + 1, row(&m.face_nodes(f))));
        }
    }
    cells.extend((0..m.n_elements()).map(|e| format!("4 2 99 1 {}", row(m.element_nodes(e)))));
    let mut out = format!(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n{}\n",
        groups.len() + 1
    );
    for (g, (name, _)) in groups.iter().enumerate() {
        out += &format!("2 {} \"{name}\"\n", g + 1);
    }
    out += &format!("3 99 \"box\"\n$EndPhysicalNames\n$Nodes\n{}\n", m.nodes().len());
    for (i, p) in m.nodes().iter().enumerate() {
        out += &format!("{} {} {} {}\n", i + 1, p[0], p[1], p[2]);
    }
    out += &format!("$EndNodes\n$Elements\n{}\n", cells.len());
    for (i, c) in cells.iter().enumerate() {
        out += &format!("{} {c}\n", i + 1);
    }
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("lost_faces_f1776");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, out + "$EndElements\n").unwrap();
    path
}

/// A duct whose floor is in `floor` and in `walls`, or in `floor` alone.
fn duct(name: &str, floor_in_walls: bool, more: &str) -> Case {
    let walls: &[&str] = if floor_in_walls { &["ymin", "ymax"] } else { &["ymax"] };
    let file = write(
        name,
        &[
            ("inlet", &["xmin"]),
            ("outlet", &["xmax"]),
            ("floor", &["ymin"]),
            ("walls", walls),
            ("sides", &["zmin", "zmax"]),
        ],
    );
    let file = file.to_string_lossy().replace('\\', "/");
    let text = format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n{more}[physics]\nnu = 0.05\n\
         [boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
         [boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.floor]\nvelocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 0.0]\n\
         [boundaries.walls]\nvelocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 0.0]\n\
         [boundaries.sides]\nvelocity = \"symmetry\"\n[solver]\nmax_iterations = 20\n"
    );
    Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn of_rule(v: &Value) -> Vec<Value> {
    let all = v["rules"].as_array().unwrap().iter();
    all.filter(|r| r["id"] == "SV324" || r["code"] == "SV324" || r["rule"] == "SV324")
        .cloned()
        .collect()
}

#[test]
fn d_the_flow_is_as_before_but_for_the_warning() {
    let cases = [duct("shared.msh", true, ""), duct("apart.msh", false, "")];
    let [shared, apart] = cases.each_ref().map(|c| {
        let mut s = Simulation::new(c).unwrap_or_else(|e| panic!("{e:?}"));
        let rules = dynamic_setup_diagnostics(&s);
        for _ in 0..20 {
            s.step();
        }
        let speeds: Vec<u64> = s.velocity().values.iter().flatten().map(|v| v.to_bits()).collect();
        let pressures: Vec<u64> = s.pressure().values.iter().map(|v| v.to_bits()).collect();
        (speeds, pressures, rules)
    });
    println!(
        "D {} speeds, {} pressures; rules {:?}",
        shared.0.len(),
        shared.1.len(),
        shared.2
    );
    assert!(shared.0.iter().any(|b| f64::from_bits(*b).abs() > 0.1), "nothing flows");
    assert!(shared.0 == apart.0 && shared.1 == apart.1, "the fields differ");
    let rest: Vec<_> = shared
        .2
        .iter()
        .filter(|d| d.id != "SV324")
        .map(|d| d.to_json())
        .collect();
    assert_eq!(shared.2.len(), rest.len() + 1);
    assert_eq!(rest, apart.2.iter().map(|d| d.to_json()).collect::<Vec<_>>());
}

#[test]
fn e_check_says_it_with_the_key() {
    // a mesh that is scaled and turned keeps the count
    for (name, more) in [("plain.msh", ""), ("scaled.msh", "scale = 0.5\n")] {
        let case = duct(name, true, more);
        assert_eq!(build_mesh(&case).unwrap().lost_faces().len(), 1);
        let (code, v) = check_only(&case);
        let said = of_rule(&v);
        println!("E {name}: exit {code}, {said:?}");
        assert_eq!((code, said.len()), (0, 1));
        assert_eq!(said[0]["path"], "boundaries.walls");
        let text = said[0]["message"].as_str().unwrap();
        for part in [
            name,
            "surface 'walls' of ",
            " has 32 of its 64 faces: 32 are in 'floor', which comes first in the file. ",
            "boundaries.walls acts on these 32 faces alone",
        ] {
            assert!(text.contains(part), "'{part}' is not in: {text}");
        }
    }
    assert!(of_rule(&check_only(&duct("apart_e.msh", false, "")).1).is_empty());
}
