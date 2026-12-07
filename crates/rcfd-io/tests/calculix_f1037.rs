//! ADR 0954, F-1037: the CalculiX input deck (`.inp`) reader.
//!
//! Rows I1, I2, I3, I4, R1 and C1 of the registration (U1 is the unit test `calculix::tests::face_table_is_the_cell_faces`).
//! The decks `calculix_*` were written by `tests/data/gen_calculix_samples.py`: by hand from the CalculiX ccx user manual
//! 2.22 (D9), and by Gmsh 4.15.2 (D10); CalculiX is not installed. The twins of I1 and I2 are the Gmsh files of F-1036
//! (ADR 0951), unchanged. Each test prints its numbers and `met` or `MISSED` per row before its one assertion.

use rcfd_io::{calculix, gmsh};
use rcfd_mesh::Mesh;
use std::path::{Path, PathBuf};

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(name)
}

fn row(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn read_msh(name: &str) -> Mesh {
    gmsh::read_file(data(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn read_inp(name: &str) -> (Mesh, calculix::CalculixReport) {
    calculix::read_file_with_report(data(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The differences between two meshes' topologies (coordinates by their bits, unless `coords` is false), as a list.
fn topology_differences(a: &Mesh, b: &Mesh, coords: bool, zones: bool) -> Vec<String> {
    let mut d = Vec::new();
    let (ta, tb) = (a.topology(), b.topology());
    let bits = |m: &Mesh| -> Vec<u64> { m.points().iter().flatten().map(|x| x.to_bits()).collect() };
    if a.n_points() != b.n_points() || (coords && bits(a) != bits(b)) {
        d.push(format!("points ({} and {})", a.n_points(), b.n_points()));
    }
    if ta.face_offsets != tb.face_offsets || ta.face_points != tb.face_points {
        d.push("faces".into());
    }
    if ta.owner != tb.owner || ta.neighbour != tb.neighbour {
        d.push("owner or neighbour".into());
    }
    if ta.patches != tb.patches {
        d.push("patches".into());
    }
    if zones && ta.cell_zones != tb.cell_zones {
        d.push("cell zones".into());
    }
    if ta.face_zones != tb.face_zones {
        d.push("face zones".into());
    }
    if coords && zones && ta != tb && d.is_empty() {
        d.push("topology (==)".into());
    }
    d
}

fn node_set_points(m: &Mesh, name: &str) -> Vec<[f64; 3]> {
    let mut v: Vec<[f64; 3]> = m
        .node_set(name)
        .map(|z| z.ids.iter().map(|&i| m.points()[i]).collect())
        .unwrap_or_default();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

fn same_bits(a: &[[f64; 3]], b: &[[f64; 3]]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(p, q)| (0..3).all(|k| p[k].to_bits() == q[k].to_bits()))
}

fn zone(m: &Mesh, name: &str) -> Option<Vec<usize>> {
    m.cell_zone(name).map(|z| z.ids.clone())
}

/// The keywords, parameters and surfaces of `words` that no note names.
fn unnamed<'a>(notes: &[String], words: &[&'a str]) -> Vec<&'a str> {
    let all = notes.join("\n");
    words.iter().copied().filter(|w| !all.contains(w)).collect()
}

#[test]
fn i1_cantilever_deck_equals_its_gmsh_twin() {
    let twin = read_msh("exodus_cantilever_hex8.msh");
    let (m, rep) = read_inp("calculix_cantilever_hex8.inp");
    let d = topology_differences(&m, &twin, true, true);
    let solid = m.cell_zone("solid").map_or(0, |z| z.ids.len());
    let size = |p: &str| m.patch(p).map_or(0, |p| p.size);
    let n0 = node_set_points(&m, "root_n0");
    let n1 = node_set_points(&m, "root_n1");
    let nall = m.node_set("Nall").map_or(0, |z| z.ids.len());
    let words = [
        "*HEADING",
        "*MATERIAL",
        "*ELASTIC",
        "*SOLID SECTION",
        "*STEP",
        "*STATIC",
        "*BOUNDARY",
        "*CLOAD",
        "*END STEP",
    ];
    let missing = unnamed(&rep.notes, &words);
    let ok = d.is_empty()
        && m.n_cells() == 80
        && solid == 80
        && size("xmin") == 4
        && size("xmax") == 4
        && m.node_sets().len() == 3
        && nall == 189
        && same_bits(&n0, &[[0.0, 0.0, 0.05]])
        && same_bits(&n1, &[[0.0, 0.1, 0.05]])
        && missing.is_empty();
    println!(
        "I1: {} cells, {} points, differences from the Gmsh twin {d:?}, zone solid {solid}, xmin {}, xmax {}, Nall {nall}, \
         root_n0 {n0:?}, root_n1 {n1:?}; {} of 9 keywords named (not named {missing:?}); notes {:?}: {}",
        m.n_cells(),
        m.n_points(),
        size("xmin"),
        size("xmax"),
        words.len() - missing.len(),
        rep.notes,
        row(ok)
    );
    assert!(ok, "I1 missed");
}

#[test]
fn i2_tet_deck_equals_its_gmsh_twin() {
    let twin = read_msh("exodus_tet_two_blocks.msh");
    let (m, rep) = read_inp("calculix_tet_two_blocks.inp");
    let d = topology_differences(&m, &twin, true, true);
    let z = |n: &str| m.cell_zone(n).map_or(0, |z| z.ids.len());
    let mid = m
        .face_zones()
        .iter()
        .find(|z| z.name == "mid")
        .map_or(0, |z| z.ids.len());
    let xmin = m.patch("xmin").map_or(0, |p| p.size);
    let corner = node_set_points(&m, "corner");
    let x2 = node_set_points(&m, "x2");
    let want = [[2.0, 0.0, 0.0], [2.0, 0.0, 1.0], [2.0, 1.0, 0.0], [2.0, 1.0, 1.0]];
    let ok = d.is_empty()
        && m.n_cells() == 12
        && z("left") == 6
        && z("right") == 6
        && xmin == 2
        && mid == 2
        && same_bits(&corner, &[[0.0, 0.0, 0.0]])
        && same_bits(&x2, &want);
    println!(
        "I2: {} cells, differences from the Gmsh twin {d:?}, left {}, right {}, patch xmin {xmin}, face zone mid {mid}, \
         corner {corner:?}, x2 {x2:?}, element sets {:?}, notes {:?}: {}",
        m.n_cells(),
        z("left"),
        z("right"),
        rep.element_sets,
        rep.notes,
        row(ok)
    );
    assert!(ok, "I2 missed");
}

#[test]
fn i3_sets_generate_references_and_notes() {
    let (m, rep) = read_inp("calculix_sets.inp");
    let names: Vec<String> = m.cell_zones().iter().map(|z| z.name.clone()).collect();
    let zones_ok = names == ["E1", "Left", "e2"]
        && zone(&m, "E1") == Some(vec![0, 2])
        && zone(&m, "Left") == Some(vec![0, 1])
        && zone(&m, "e2") == Some(vec![0, 1, 2]);
    let at_x0 = [[0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [0.0, 1.0, 1.0]];
    let n2_want = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 1.0],
        [1.0, 0.0, 0.0],
    ];
    let n1 = node_set_points(&m, "n1");
    let n2 = node_set_points(&m, "n2");
    let nall = m.node_set("Nall").map_or(0, |z| z.ids.len());
    let sets_ok = nall == 16 && same_bits(&n1, &at_x0) && same_bits(&n2, &n2_want);
    // patch faces by their centre's x (ends) and z (bottom)
    let centres = |p: &str| -> Vec<[f64; 3]> {
        m.patch(p)
            .map(|pt| {
                (pt.start..pt.start + pt.size)
                    .map(|f| {
                        let pts = m.face_points(f);
                        let mut c = [0.0; 3];
                        for &i in pts {
                            for (k, ck) in c.iter_mut().enumerate() {
                                *ck += m.points()[i][k] / pts.len() as f64;
                            }
                        }
                        c
                    })
                    .collect()
            })
            .unwrap_or_default()
    };
    let mut ends: Vec<f64> = centres("ends").iter().map(|c| c[0]).collect();
    ends.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let bottom: Vec<f64> = centres("bottom").iter().map(|c| c[2]).collect();
    let patches_ok = ends == [0.0, 3.0] && bottom.len() == 3 && bottom.iter().all(|&z| z == 0.0);
    let words = [
        "*HEADING",
        "*INCLUDE",
        "*MATERIAL",
        "*ELASTIC",
        "*SOLID SECTION",
        "*STEP",
        "*STATIC",
        "*BOUNDARY",
        "*NODE PRINT",
        "*END STEP",
        "SYSTEM of *NODE",
        "pts (line",
    ];
    let missing = unnamed(&rep.notes, &words);
    let ok = m.n_cells() == 3 && zones_ok && sets_ok && patches_ok && missing.is_empty();
    println!(
        "I3: {} cells; zones {names:?} E1 {:?} Left {:?} e2 {:?}: {}; Nall {nall}, n1 {n1:?}, n2 {n2:?}: {}; \
         ends at x {ends:?}, bottom at z {bottom:?}: {}; {} of 12 named (not named {missing:?}); notes {:?}: {}",
        m.n_cells(),
        zone(&m, "E1"),
        zone(&m, "Left"),
        zone(&m, "e2"),
        row(zones_ok),
        row(sets_ok),
        row(patches_ok),
        words.len() - missing.len(),
        rep.notes,
        row(ok)
    );
    assert!(ok, "I3 missed");
}

#[test]
fn i4_gmsh_written_deck_equals_gmsh_msh() {
    let twin = read_msh("calculix_gmsh_box.msh");
    let (m, rep) = read_inp("calculix_gmsh_box.inp");
    let d = topology_differences(&m, &twin, false, false);
    let all: Vec<usize> = (0..m.n_cells()).collect();
    let solid_ok = zone(&m, "solid").is_some() && zone(&m, "solid") == zone(&twin, "solid");
    let vol_ok = zone(&m, "Volume1") == Some(all);
    let nset_ok = m.node_set("solid").map(|z| z.ids.len()) == Some(m.n_points());
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for p in twin.points() {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let diag = ((0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>()).sqrt();
    let worst = if m.n_points() == twin.n_points() {
        m.points()
            .iter()
            .zip(twin.points())
            .flat_map(|(p, q)| (0..3).map(move |k| (p[k] - q[k]).abs()))
            .fold(0.0f64, f64::max)
            / diag
    } else {
        f64::INFINITY
    };
    let ok = d.is_empty() && solid_ok && vol_ok && nset_ok && worst <= 1e-12;
    println!(
        "I4: {} cells, {} points; differences from the Gmsh .msh (coordinates and zones apart) {d:?}; zone solid equal \
         {solid_ok}, Volume1 every cell {vol_ok}, node set solid every point {nset_ok}; max abs coordinate difference / \
         diagonal {diag} = {worst:e} (limit 1e-12); notes {:?}: {}",
        m.n_cells(),
        m.n_points(),
        rep.notes,
        row(ok)
    );
    assert!(ok, "I4 missed");
}

const NODES8: &str = "*NODE\n1,0,0,0\n2,1,0,0\n3,1,1,0\n4,0,1,0\n5,0,0,1\n6,1,0,1\n7,1,1,1\n8,0,1,1\n";

#[test]
fn r1_other_types_and_bad_decks_are_refused() {
    let tet = "*NODE\n1,0,0,0\n2,1,0,0\n3,0,1,0\n4,0,0,1\n";
    let decks: Vec<(String, String, Vec<&str>)> = vec![
        (
            "C3D10".into(),
            format!("{tet}5,0.5,0,0\n6,0.5,0.5,0\n7,0,0.5,0\n8,0,0,0.5\n9,0.5,0,0.5\n10,0,0.5,0.5\n*ELEMENT,TYPE=C3D10\n1,1,2,3,4,5,6,7,8,9,10\n"),
            vec!["C3D10", "line 12"],
        ),
        (
            "S8R".into(),
            format!("{NODES8}*ELEMENT, TYPE=S8R\n1,1,2,3,4,5,6,7,8\n"),
            vec!["S8R", "line 10"],
        ),
        (
            "C3D6".into(),
            "*NODE\n1,0,0,0\n2,1,0,0\n3,0,1,0\n4,0,0,1\n5,1,0,1\n6,0,1,1\n*ELEMENT,TYPE=C3D6\n1,1,2,3,4,5,6\n".into(),
            vec!["C3D6", "line 8"],
        ),
        (
            "S4".into(),
            format!("{tet}*ELEMENT,TYPE=S4\n1,1,2,3,4\n"),
            vec!["S4", "line 6"],
        ),
        (
            "undefined node".into(),
            format!("{tet}*ELEMENT,TYPE=C3D4\n1,1,2,3,99\n"),
            vec!["node 99"],
        ),
        (
            "undefined set".into(),
            format!("{tet}*ELEMENT,TYPE=C3D4\n1,1,2,3,4\n*NSET,NSET=a\nnope\n"),
            vec!["'nope'"],
        ),
        (
            "S7 on a C3D8".into(),
            format!("{NODES8}*ELEMENT,TYPE=C3D8\n1,1,2,3,4,5,6,7,8\n*SURFACE,NAME=s\n1,S7\n"),
            vec!["S7"],
        ),
        (
            "S5 on a C3D4".into(),
            format!("{tet}*ELEMENT,TYPE=C3D4\n1,1,2,3,4\n*SURFACE,NAME=s\n1,S5\n"),
            vec!["S5"],
        ),
        (
            "node given twice".into(),
            "*NODE\n1,0,0,0\n2,1,0,0\n2,1,0,0\n".into(),
            vec!["node 2"],
        ),
        (
            "no TYPE".into(),
            format!("{tet}*ELEMENT, ELSET=x\n1,1,2,3,4\n"),
            vec!["TYPE"],
        ),
    ];
    let mut named = 0;
    for (what, text, words) in &decks {
        let msg = match calculix::read_str(text) {
            Ok(_) => "read, not refused".to_string(),
            Err(e) => e.to_string(),
        };
        let ok = msg != "read, not refused" && words.iter().all(|w| msg.contains(w));
        named += usize::from(ok);
        println!("R1 {what}: \"{msg}\": {}", row(ok));
    }
    for (file, words) in [
        ("calculix_c3d10.inp", vec!["C3D10"]),
        ("calculix_gmsh_surface_only.inp", vec!["CPS3", "no face"]),
    ] {
        let msg = match calculix::read_file(data(file)) {
            Ok(_) => "read, not refused".to_string(),
            Err(e) => e.to_string(),
        };
        let ok = msg != "read, not refused" && words.iter().all(|w| msg.contains(w));
        named += usize::from(ok);
        println!("R1 {file}: \"{msg}\": {}", row(ok));
    }
    let text = std::fs::read_to_string(data("calculix_sets.inp")).unwrap();
    let n = text.len();
    let (mut returned, mut panicked, mut read) = (0usize, 0usize, 0usize);
    for len in 0..n {
        if !text.is_char_boundary(len) {
            continue;
        }
        let part = &text[..len];
        match std::panic::catch_unwind(|| calculix::read_str(part).map(|_| ())) {
            Ok(r) => {
                returned += 1;
                read += usize::from(r.is_ok());
            }
            Err(_) => panicked += 1,
        }
    }
    let ok_prefix = returned == n && panicked == 0;
    println!(
        "R1 byte prefixes of calculix_sets.inp: {returned} of {n} returned without a panic ({read} read, {} refused), \
         {panicked} panicked: {}",
        returned - read,
        row(ok_prefix)
    );
    println!("R1 named: {named} of 12: {}", row(named == 12));
    assert!(named == 12 && ok_prefix, "R1 missed");
}

#[test]
fn c1_convert_passes_the_sets_on() {
    let (m, _) = read_inp("calculix_cantilever_hex8.inp");
    let s = rcfd_fem::convert::from_mesh(&m, &rcfd_fem::convert::ConvertOptions::default())
        .unwrap_or_else(|e| panic!("from_mesh: {e}"));
    let mut ok = true;
    for name in ["Nall", "root_n0", "root_n1"] {
        let mine = m.node_set(name).map(|z| z.ids.clone());
        let theirs = s.node_set(name).map(<[usize]>::to_vec);
        println!(
            "C1 node set {name}: mesh {} members, solid mesh {:?} members",
            mine.as_ref().map_or(0, Vec::len),
            theirs.as_ref().map(Vec::len)
        );
        ok &= mine.is_some() && mine == theirs;
    }
    let solid = s.element_set("solid").map(<[usize]>::len);
    println!("C1 element set solid: {solid:?} elements");
    ok &= solid == Some(80);
    println!("C1: {}", row(ok));
    assert!(ok, "C1 missed");
}
