//! F-1776 (ADR 1832): surface groups of a mesh file that lack outside faces which an earlier group has. A: a box as Gmsh
//! 4.1, Gmsh 2.2 and Exodus; B: a group that lost all, one that lost to two, a face twice in one group; C: the mesh files of
//! the repository. Every count is printed.

use rcfd_fem::builders::tet_box;
use rcfd_fem::mesh::SolidMesh;
use rcfd_io::{calculix, exodus, gmsh};
use rcfd_mesh::mesh::LostFaces;
use rcfd_mesh::Mesh;
use std::path::{Path, PathBuf};

/// The unit cube of 4 x 4 x 4 boxes of six tetrahedra, 32 triangles on each side.
fn cube() -> SolidMesh {
    tet_box([0.0; 3], [1.0; 3], [4; 3]).unwrap()
}

/// Names and the sides they have; the sides are lists of elements and face nodes.
type Groups<'a> = &'a [(&'a str, &'a [&'a str])];

const BOX: Groups = &[("inlet", &["xmin", "xmax", "ymin"]), ("outer", &["ymin", "ymax"])];

/// The nodes of the faces of a side, from 1.
fn triangles(m: &SolidMesh, side: &str) -> Vec<Vec<usize>> {
    let faces = m.surface_set(side).unwrap().iter();
    faces
        .map(|&f| m.face_nodes(f).iter().map(|n| n + 1).collect())
        .collect()
}

fn joined(n: &[usize]) -> String {
    n.iter().map(ToString::to_string).collect::<Vec<_>>().join(" ")
}

/// Gmsh 2.2, where a face is listed once for each of its groups.
fn gmsh_2_2(groups: Groups) -> String {
    let m = cube();
    let nodes: Vec<String> = m
        .nodes()
        .iter()
        .enumerate()
        .map(|(i, p)| format!("{} {} {} {}", i + 1, p[0], p[1], p[2]))
        .collect();
    let mut cells = Vec::new();
    let mut names = Vec::new();
    for (g, (name, sides)) in groups.iter().enumerate() {
        names.push(format!("2 {} \"{name}\"", g + 1));
        for side in *sides {
            cells.extend(
                triangles(&m, side)
                    .iter()
                    .map(|t| format!("2 2 {} 1 {}", g + 1, joined(t))),
            );
        }
    }
    names.push("3 99 \"box\"".into());
    for e in 0..m.n_elements() {
        let n: Vec<usize> = m.element_nodes(e).iter().map(|n| n + 1).collect();
        cells.push(format!("4 2 99 1 {}", joined(&n)));
    }
    let cells: Vec<String> = cells
        .iter()
        .enumerate()
        .map(|(i, c)| format!("{} {c}", i + 1))
        .collect();
    format!(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n{}\n{}\n$EndPhysicalNames\n$Nodes\n{}\n{}\n$EndNodes\n\
         $Elements\n{}\n{}\n$EndElements\n",
        names.len(),
        names.join("\n"),
        nodes.len(),
        nodes.join("\n"),
        cells.len(),
        cells.join("\n")
    )
}

/// Gmsh 4.1, where a surface is once in the file with a list of its groups.
fn gmsh_4_1(groups: Groups) -> String {
    let m = cube();
    let sides = ["xmin", "xmax", "ymin", "ymax"];
    let names: Vec<String> = groups
        .iter()
        .enumerate()
        .map(|(g, n)| format!("2 {} \"{}\"", g + 1, n.0))
        .collect();
    let (mut entities, mut blocks, mut tag) = (Vec::new(), Vec::new(), 0);
    for (i, side) in sides.iter().enumerate() {
        let of: Vec<usize> = (1..=groups.len()).filter(|g| groups[g - 1].1.contains(side)).collect();
        entities.push(format!("{} 0 0 0 1 1 1 {} {} 0", i + 1, of.len(), joined(&of)));
        let list = triangles(&m, side);
        blocks.push(format!("2 {} 2 {}", i + 1, list.len()));
        for t in list {
            tag += 1;
            blocks.push(format!("{tag} {}", joined(&t)));
        }
    }
    blocks.push(format!("3 1 4 {}", m.n_elements()));
    for e in 0..m.n_elements() {
        tag += 1;
        let n: Vec<usize> = m.element_nodes(e).iter().map(|n| n + 1).collect();
        blocks.push(format!("{tag} {}", joined(&n)));
    }
    let n = m.nodes().len();
    let tags: Vec<String> = (1..=n).map(|i| i.to_string()).collect();
    let places: Vec<String> = m
        .nodes()
        .iter()
        .map(|p| format!("{} {} {}", p[0], p[1], p[2]))
        .collect();
    format!(
        "$MeshFormat\n4.1 0 8\n$EndMeshFormat\n$PhysicalNames\n{}\n{}\n3 99 \"box\"\n$EndPhysicalNames\n$Entities\n0 0 {} 1\n{}\n\
         1 0 0 0 1 1 1 1 99 0\n$EndEntities\n$Nodes\n1 {n} 1 {n}\n3 1 0 {n}\n{}\n{}\n$EndNodes\n$Elements\n{} {tag} 1 {tag}\n{}\n\
         $EndElements\n",
        names.len() + 1,
        names.join("\n"),
        sides.len(),
        entities.join("\n"),
        tags.join("\n"),
        places.join("\n"),
        sides.len() + 1,
        blocks.join("\n")
    )
}

/// A file of the classic form of netCDF: names with lengths, and variables of integers or doubles over them.
struct Classic {
    dims: Vec<(String, usize)>,
    vars: Vec<(String, Vec<usize>, Vec<u8>, u32)>,
}

impl Classic {
    fn dim(&mut self, name: &str, n: usize) -> usize {
        self.dims.push((name.into(), n));
        self.dims.len() - 1
    }

    fn ints(&mut self, name: &str, dims: &[usize], v: impl IntoIterator<Item = usize>) {
        let bytes = v.into_iter().flat_map(|x| (x as i32).to_be_bytes()).collect();
        self.vars.push((name.into(), dims.to_vec(), bytes, 4));
    }

    fn bytes(&self) -> Vec<u8> {
        let word = |n: usize| (n as u32).to_be_bytes().to_vec();
        let text = |s: &str| {
            let mut b = word(s.len());
            b.extend(s.bytes());
            b.resize(b.len().next_multiple_of(4), 0);
            b
        };
        let header = |first: usize| {
            let mut h = b"CDF\x01".to_vec();
            h.extend([word(0), word(10), word(self.dims.len())].concat());
            for (n, l) in &self.dims {
                h.extend([text(n), word(*l)].concat());
            }
            h.extend([word(0), word(0), word(11), word(self.vars.len())].concat());
            let mut at = first;
            for (name, dims, data, kind) in &self.vars {
                h.extend([text(name), word(dims.len())].concat());
                dims.iter().for_each(|d| h.extend(word(*d)));
                if name == "connect1" {
                    h.extend([word(12), word(1), text("elem_type"), word(2), text("TETRA")].concat());
                } else {
                    h.extend([word(0), word(0)].concat());
                }
                h.extend([word(*kind as usize), word(data.len()), word(at)].concat());
                at += data.len();
            }
            h
        };
        let mut out = header(header(0).len());
        self.vars.iter().for_each(|v| out.extend(&v.2));
        out
    }
}

/// Exodus with a side set for each group; they have no names in the file.
fn exodus_file(groups: Groups) -> Vec<u8> {
    let m = cube();
    let mut f = Classic {
        dims: Vec::new(),
        vars: Vec::new(),
    };
    let axes = f.dim("num_dim", 3);
    let nodes = f.dim("num_nodes", m.nodes().len());
    f.dim("num_elem", m.n_elements());
    let blocks = f.dim("num_el_blk", 1);
    let cells = f.dim("num_el_in_blk1", m.n_elements());
    let corners = f.dim("num_nod_per_el1", 4);
    let sets = f.dim("num_side_sets", groups.len());
    let places = (0..3).flat_map(|k| m.nodes().iter().map(move |p| p[k]));
    let places = places.flat_map(f64::to_be_bytes).collect();
    f.vars.push(("coord".into(), vec![axes, nodes], places, 6));
    f.ints("eb_prop1", &[blocks], [1]);
    f.ints("ss_prop1", &[sets], 1..=groups.len());
    let all = (0..m.n_elements()).flat_map(|e| m.element_nodes(e).to_vec());
    f.ints("connect1", &[cells, corners], all.map(|n| n + 1));
    for (g, (_, sides)) in groups.iter().enumerate() {
        let faces: Vec<(usize, usize)> = sides
            .iter()
            .flat_map(|s| m.surface_set(s).unwrap())
            .map(|&f| {
                let (cell, face) = (m.element_nodes(f.element), m.face_nodes(f));
                let on = |s: &[usize; 3]| s.iter().all(|i| face.contains(&cell[i - 1]));
                (f.element + 1, 1 + exodus::TET_SIDES.iter().position(on).unwrap())
            })
            .collect();
        let n = f.dim(&format!("num_side_ss{}", g + 1), faces.len());
        f.ints(&format!("elem_ss{}", g + 1), &[n], faces.iter().map(|x| x.0));
        f.ints(&format!("side_ss{}", g + 1), &[n], faces.iter().map(|x| x.1));
    }
    f.bytes()
}

fn size(m: &Mesh, name: &str) -> Option<usize> {
    m.patches().iter().find(|p| p.name == name).map(|p| p.size)
}

fn lost(group: &str, kept: usize, taken: &[(&str, usize)]) -> LostFaces {
    LostFaces {
        group: group.into(),
        kept,
        taken: taken.iter().map(|(n, k)| (n.to_string(), *k)).collect(),
    }
}

#[test]
fn a_the_box_in_three_formats() {
    let (a, notes) = gmsh::read_bytes_with_report(gmsh_4_1(BOX).as_bytes()).unwrap();
    let b = gmsh::read_bytes(gmsh_2_2(BOX).as_bytes()).unwrap();
    for (form, m) in [("4.1", &a), ("2.2", &b)] {
        println!("A Gmsh {form}: {:?}", m.lost_faces());
        assert_eq!(m.lost_faces(), [lost("outer", 32, &[("inlet", 32)])], "{form}");
        assert_eq!([size(m, "inlet"), size(m, "outer")], [Some(96), Some(32)], "{form}");
    }
    let line = "has 32 of its 64 faces: 32 are in 'inlet', which comes first in the file";
    assert_eq!(
        a.lost_faces()[0].say(Some("box.msh")),
        format!("surface 'outer' of box.msh {line}")
    );
    assert!(
        notes.notes.contains(&format!("surface 'outer' {line}")),
        "{:?}",
        notes.notes
    );

    let (c, report) = exodus::read_bytes_with_report(&exodus_file(BOX)).unwrap();
    println!("A Exodus: {:?}", c.lost_faces());
    let names: Vec<&str> = report.side_sets.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(c.lost_faces(), [lost(names[1], 32, &[(names[0], 32)])]);
    assert_eq!([size(&c, names[0]), size(&c, names[1])], [Some(96), Some(32)]);
    assert!(
        report.notes.iter().any(|n| n.contains("has 32 of its 64 faces")),
        "{:?}",
        report.notes
    );
}

#[test]
fn b_all_lost_lost_to_two_and_a_face_twice_in_a_group() {
    let groups: Groups = &[
        ("first", &["xmin", "ymin"]),
        ("second", &["xmax"]),
        ("all", &["xmin"]),
        ("both", &["xmin", "xmax", "ymax"]),
    ];
    // Gmsh 2.2 lists the faces group by group, so 'second' has its side before 'both' comes
    let m = gmsh::read_bytes(gmsh_2_2(groups).as_bytes()).unwrap();
    println!("B Gmsh 2.2: {:?}", m.lost_faces());
    let want = [
        lost("all", 0, &[("first", 32)]),
        lost("both", 32, &[("first", 32), ("second", 32)]),
    ];
    assert_eq!(m.lost_faces(), want);
    assert_eq!(
        ["all", "both", "second"].map(|n| size(&m, n)),
        [None, Some(32), Some(32)]
    );
    assert_eq!(
        m.lost_faces()[1].say(None),
        "surface 'both' has 32 of its 96 faces: 32 are in 'first', 32 are in 'second', which come first in the file"
    );
    // Gmsh 4.1 lists them side by side: 'both' is there with the first side, before 'second', and has the side x = 1
    let m = gmsh::read_bytes(gmsh_4_1(groups).as_bytes()).unwrap();
    println!("B Gmsh 4.1: {:?}", m.lost_faces());
    let want = [
        lost("all", 0, &[("first", 32)]),
        lost("both", 64, &[("first", 32)]),
        lost("second", 0, &[("both", 32)]),
    ];
    assert_eq!(m.lost_faces(), want);
    assert_eq!(["all", "both", "second"].map(|n| size(&m, n)), [None, Some(64), None]);
    let twice: Groups = &[("first", &["xmin", "xmin"]), ("second", &["xmax"])];
    let m = gmsh::read_bytes(gmsh_2_2(twice).as_bytes()).unwrap();
    println!("B twice: {:?}", m.lost_faces());
    assert!(m.lost_faces().is_empty());
    assert_eq!(size(&m, "first"), Some(32));
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            files(&p, out);
        } else if p
            .extension()
            .is_some_and(|x| ["msh", "exo", "e", "inp"].iter().any(|k| x == *k))
        {
            out.push(p);
        }
    }
}

#[test]
fn c_no_mesh_file_of_the_repository_has_such_a_group() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut list = Vec::new();
    for c in std::fs::read_dir(crates).unwrap().flatten() {
        let tests = c.path().join("tests");
        if tests.is_dir() {
            files(&tests, &mut list);
        }
    }
    let (mut read, mut told) = (0, Vec::new());
    for p in &list {
        let m = match p.extension().and_then(|e| e.to_str()) {
            Some("inp") => calculix::read_file(p),
            Some("msh") => rcfd_io::read_msh_file(p),
            _ => exodus::read_file(p),
        };
        // the files of refusals are no meshes
        let Ok(m) = m else { continue };
        read += 1;
        told.extend(
            m.lost_faces()
                .iter()
                .map(|l| format!("{}: {}", p.display(), l.say(None))),
        );
    }
    println!("C {read} of {} files read, {} groups told", list.len(), told.len());
    assert!(read >= 28, "{read}");
    assert!(told.is_empty(), "{told:?}");
}
