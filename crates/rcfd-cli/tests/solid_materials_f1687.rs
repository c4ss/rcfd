//! F-1687 (ADR 1771), check L: `rcfd solid` prints a line for each material with its largest stress and its place, and none
//! for a case with one material.

use rcfd_fem::builders::hex_box;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use std::path::Path;
use std::process::Command;

/// The body 2 x 1 x 1 stretched along y by 1e-6; its left half of 2e11 Pa, the right one of 7e10 Pa if `two`.
fn lines(tag: &str, two: bool) -> Vec<String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1687").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut mesh = hex_box([0.0; 3], [2.0, 1.0, 1.0], [4, 2, 2]).unwrap();
    let left = |e: &usize| mesh.element_nodes(*e).iter().all(|&a| mesh.nodes()[a][0] < 1.1);
    let (left, right): (Vec<usize>, Vec<usize>) = (0..mesh.n_elements()).partition(left);
    mesh.add_element_set("left", left).unwrap();
    mesh.add_element_set("right", right).unwrap();
    let native = NativeMesh {
        solid: Some(mesh),
        ..Default::default()
    };
    write_file(dir.join("m.rcfdmesh"), &native).unwrap();
    let mut text = String::from("[mesh]\nsource = \"file\"\nfile = \"m.rcfdmesh\"\n\n");
    let materials: &[(&str, &str, f64)] = if two {
        &[("alloy", "right", 7e10), ("steel", "left", 2e11)]
    } else {
        &[("steel", "all", 2e11)]
    };
    for (name, set, e) in materials {
        text += &format!("[materials.{name}]\nelement_set = \"{set}\"\nyoungs_modulus = {e:?}\npoisson_ratio = 0.0\ndensity = 7850.0\n\n");
    }
    for (name, set, c, value) in [
        ("a", "xmin", "x", 0.0),
        ("b", "zmin", "z", 0.0),
        ("c", "ymin", "y", 0.0),
        ("d", "ymax", "y", 1e-6),
    ] {
        text += &format!("[constraints.{name}]\nset = \"{set}\"\ncomponents = [\"{c}\"]\nvalue = {value:?}\n\n");
    }
    std::fs::write(dir.join("case.toml"), &text).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_rcfd"));
    let done = command
        .arg("solid")
        .arg(dir.join("case.toml"))
        .arg("--out")
        .arg(&dir)
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&done.stdout).into_owned();
    println!("{out}{}", String::from_utf8_lossy(&done.stderr));
    assert!(done.status.success());
    out.lines().map(String::from).collect()
}

#[test]
fn l_a_line_for_each_material() {
    let all = lines("two", true);
    let own: Vec<&String> = all.iter().filter(|l| l.starts_with("material ")).collect();
    assert_eq!(own.len(), 2);
    for (line, (head, stress)) in own
        .iter()
        .zip([("material 1 alloy", "7.0000e4"), ("material 2 steel", "2.0000e5")])
    {
        let want = format!("{head}: 8 elements, largest von Mises stress {stress} Pa at (");
        assert!(line.starts_with(&want), "{line}");
    }
    let one = lines("one", false);
    assert!(
        !one.iter().any(|l| l.starts_with("material ") || l.starts_with("body ")),
        "{one:?}"
    );
}
