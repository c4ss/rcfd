//! ADR 0951, F-1036: the Exodus II reader for netCDF classic and 64-bit-offset files.
//!
//! Rows E1, E2, R1, N1 and C1 of the registration (U1 is the unit test `exodus::tests::side_table_is_the_cell_faces`). The
//! samples `exodus_*` and their Gmsh twins were written by `tests/data/gen_exodus_samples.py` from the netCDF classic format
//! specification and the Exodus II descriptions (ADR 0951 D9); no open tool that writes Exodus was installed. Each test
//! prints its numbers and `met` or `MISSED` per row before its one assertion.

use rcfd_io::{exodus, gmsh};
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

fn read_exo(name: &str) -> Mesh {
    exodus::read_file(data(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn read_msh(name: &str) -> Mesh {
    gmsh::read_file(data(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The differences between two meshes' topologies (coordinates by their bits), as a list of what differs.
fn topology_differences(a: &Mesh, b: &Mesh) -> Vec<String> {
    let mut d = Vec::new();
    let (ta, tb) = (a.topology(), b.topology());
    let bits = |m: &Mesh| -> Vec<u64> { m.points().iter().flatten().map(|x| x.to_bits()).collect() };
    if bits(a) != bits(b) {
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
    if ta.cell_zones != tb.cell_zones {
        d.push("cell zones".into());
    }
    if ta.face_zones != tb.face_zones {
        d.push("face zones".into());
    }
    if ta != tb && d.is_empty() {
        d.push("topology (==)".into());
    }
    d
}

fn node_set_points(m: &Mesh, name: &str) -> Vec<[f64; 3]> {
    m.node_set(name)
        .map(|z| z.ids.iter().map(|&i| m.points()[i]).collect())
        .unwrap_or_default()
}

fn same_bits(a: &[[f64; 3]], b: &[[f64; 3]]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(p, q)| (0..3).all(|k| p[k].to_bits() == q[k].to_bits()))
}

#[test]
fn e1_cantilever_classic_and_64bit_offset() {
    let twin = read_msh("exodus_cantilever_hex8.msh");
    let mut misses = 0;
    let mut sets = Vec::new();
    for (name, form) in [
        ("exodus_cantilever_hex8.exo", "classic"),
        ("exodus_cantilever_hex8_64.e", "64-bit offset"),
    ] {
        let (m, rep) = exodus::read_file_with_report(data(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let d = topology_differences(&m, &twin);
        let zone = m.cell_zone("solid").map_or(0, |z| z.ids.len());
        let size = |p: &str| m.patch(p).map_or(0, |p| p.size);
        let n0 = node_set_points(&m, "root_n0");
        let n1 = node_set_points(&m, "root_n1");
        let ok = rep.form == form
            && d.is_empty()
            && m.n_cells() == 80
            && zone == 80
            && size("xmin") == 4
            && size("xmax") == 4
            && m.node_sets().len() == 2
            && same_bits(&n0, &[[0.0, 0.0, 0.05]])
            && same_bits(&n1, &[[0.0, 0.1, 0.05]]);
        println!(
            "E1 {name} ({}): {} cells, {} points, differences from the Gmsh twin {d:?}, zone solid {zone}, xmin {}, xmax {}, \
             root_n0 {n0:?}, root_n1 {n1:?}, notes {:?}: {}",
            rep.form,
            m.n_cells(),
            m.n_points(),
            size("xmin"),
            size("xmax"),
            rep.notes,
            row(ok)
        );
        if !ok {
            misses += 1;
        }
        sets.push(m.node_sets().to_vec());
    }
    let equal = sets[0] == sets[1];
    println!("E1 node sets of the two forms equal: {equal}: {}", row(equal));
    assert!(misses == 0 && equal, "E1 missed");
}

#[test]
fn e2_tet_blocks_float_old_form_coordinates() {
    let twin = read_msh("exodus_tet_two_blocks.msh");
    let (m, rep) = exodus::read_file_with_report(data("exodus_tet_two_blocks.exo")).unwrap();
    let d = topology_differences(&m, &twin);
    let zone = |n: &str| m.cell_zone(n).map_or(0, |z| z.ids.len());
    let mid = m
        .face_zones()
        .iter()
        .find(|z| z.name == "mid")
        .map_or(0, |z| z.ids.len());
    let xmin = m.patch("xmin").map_or(0, |p| p.size);
    let s10 = node_set_points(&m, "nodeset_10");
    let mut s20 = node_set_points(&m, "nodeset_20");
    s20.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let want20 = [[2.0, 0.0, 0.0], [2.0, 0.0, 1.0], [2.0, 1.0, 0.0], [2.0, 1.0, 1.0]];
    let ok = d.is_empty()
        && m.n_cells() == 12
        && zone("left") == 6
        && zone("right") == 6
        && xmin == 2
        && mid == 2
        && same_bits(&s10, &[[0.0, 0.0, 0.0]])
        && same_bits(&s20, &want20);
    println!(
        "E2: {} cells, differences from the Gmsh twin {d:?}, left {}, right {}, patch xmin {xmin}, face zone mid {mid}, \
         nodeset_10 {s10:?}, nodeset_20 {s20:?}, blocks {:?}, notes {:?}: {}",
        m.n_cells(),
        zone("left"),
        zone("right"),
        rep.blocks,
        rep.notes,
        row(ok)
    );
    assert!(ok, "E2 missed");
}

#[test]
fn r1_other_types_hdf5_and_truncated_files_are_refused() {
    let cases: [(&str, &[&str]); 6] = [
        ("exodus_wedge6.exo", &["block 7", "WEDGE6", "6 nodes"]),
        ("exodus_shell4.exo", &["block 8", "SHELL4", "4 nodes"]),
        ("exodus_hex20.exo", &["block 9", "HEX20", "20 nodes"]),
        ("exodus_2d.exo", &["num_dim 2"]),
        ("exodus_netcdf4_signature.exo", &["netCDF-4 (HDF5)", "ADR 0048 D7"]),
        ("exodus_cdf5_signature.exo", &["CDF5"]),
    ];
    let mut named = 0;
    for (name, words) in cases {
        let msg = match exodus::read_file(data(name)) {
            Ok(_) => "read, not refused".to_string(),
            Err(e) => e.to_string(),
        };
        let ok = words.iter().all(|w| msg.contains(w)) && msg != "read, not refused";
        if ok {
            named += 1;
        }
        println!("R1 {name}: \"{msg}\": {}", row(ok));
    }
    let bytes = std::fs::read(data("exodus_cantilever_hex8.exo")).unwrap();
    let n = bytes.len();
    let (mut refused, mut panicked, mut read) = (0usize, 0usize, 0usize);
    let mut sample = String::new();
    for len in 0..n {
        let r = std::panic::catch_unwind(|| exodus::read_bytes(&bytes[..len]).map(|_| ()));
        match r {
            Ok(Err(e)) => {
                refused += 1;
                if len == n / 2 {
                    sample = e.to_string();
                }
            }
            Ok(Ok(())) => read += 1,
            Err(_) => panicked += 1,
        }
    }
    let ok_prefix = refused == n && panicked == 0 && read == 0;
    println!(
        "R1 prefixes of exodus_cantilever_hex8.exo: {refused} of {n} refused, {read} read, {panicked} panicked \
         (at {}: \"{sample}\"): {}",
        n / 2,
        row(ok_prefix)
    );
    println!("R1 named: {named} of 6: {}", row(named == 6));
    assert!(named == 6 && ok_prefix, "R1 missed");
}

#[test]
fn n1_mesh_node_sets_and_content_hash() {
    let m = read_msh("exodus_cantilever_hex8.msh");
    let h0 = m.content_hash();
    let empty = m.node_sets().is_empty();
    let mut a = m.clone();
    a.add_node_set("a", vec![3]).unwrap();
    let mut b = m.clone();
    b.add_node_set("a", vec![3, 3]).unwrap();
    let mut c = m.clone();
    c.add_node_set("c", vec![5, 1, 5]).unwrap();
    let sorted = c.node_set("c").map(|z| z.ids.clone()) == Some(vec![1, 5]);
    let refused = m.clone().add_node_set("x", vec![m.n_points()]);
    let ok = empty
        && a.content_hash() != h0
        && a.content_hash() == b.content_hash()
        && b.node_set("a").map(|z| z.ids.clone()) == Some(vec![3])
        && sorted
        && refused.is_err();
    println!(
        "N1: twin without node sets {empty}; hash {h0:016x} without, {:016x} with {{a: [3]}}, {:016x} with {{a: [3, 3]}}; \
         [5, 1, 5] kept as {:?}; out of range: {:?}: {}",
        a.content_hash(),
        b.content_hash(),
        c.node_set("c").map(|z| z.ids.clone()),
        refused.as_ref().map_err(|e| e.to_string()),
        row(ok)
    );
    assert!(ok, "N1 missed");
}

#[test]
fn c1_convert_passes_node_sets_on() {
    let m = read_exo("exodus_cantilever_hex8.exo");
    let s = rcfd_fem::convert::from_mesh(&m, &rcfd_fem::convert::ConvertOptions::default()).unwrap();
    let mut equal = true;
    for name in ["root_n0", "root_n1"] {
        let mine = m.node_set(name).map(|z| z.ids.clone());
        let theirs = s.node_set(name).map(<[usize]>::to_vec);
        println!("C1 {name}: mesh {mine:?}, solid mesh {theirs:?}");
        equal &= mine.is_some() && mine == theirs;
    }
    let mut clash = m.clone();
    clash.add_node_set("xmin", vec![0]).unwrap();
    let msg = match rcfd_fem::convert::from_mesh(&clash, &rcfd_fem::convert::ConvertOptions::default()) {
        Ok(_) => "converted, not refused".to_string(),
        Err(e) => e.to_string(),
    };
    let refused = msg.contains("xmin") && msg != "converted, not refused";
    println!("C1 node set named like the patch xmin: \"{msg}\": {}", row(refused));
    println!("C1 node sets passed on: {}", row(equal));
    assert!(equal && refused, "C1 missed");
}
