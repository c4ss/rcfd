//! ADR 0959, F-1135: the CalculiX reader reads C3D8R, C3D8I, F3D8 and DC3D8 as linear hexahedra and F3D4 and DC3D4 as
//! linear tetrahedra, each with a note that the element formulation is not carried; every other type keeps its refusal.
//!
//! Rows N1, N2 and N3 of the registration. The decks `calculix_same_shape_*.inp` were written by
//! `tests/data/gen_calculix_samples.py` from the decks of ADR 0957, which are their twins; the type names come from the
//! CalculiX ccx user manual 2.22, section 7.49. Each test prints its numbers and `met` or `MISSED` before its one
//! assertion.

use rcfd_io::calculix;
use rcfd_mesh::Mesh;
use std::path::{Path, PathBuf};

const NOT_CARRIED: &str = "the element formulation is not carried";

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

/// The differences between two meshes' topologies (`==` and the coordinates by their bits), as a list (ADR 0954).
fn topology_differences(a: &Mesh, b: &Mesh) -> Vec<String> {
    let mut d = Vec::new();
    let (ta, tb) = (a.topology(), b.topology());
    let bits = |m: &Mesh| -> Vec<u64> { m.points().iter().flatten().map(|x| x.to_bits()).collect() };
    if a.n_points() != b.n_points() || bits(a) != bits(b) {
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

/// One deck against its twin: the differences found, as a list (empty when every registered item holds).
fn compare(deck: &str, twin: &str, ty: &str, shape: &str, linear: &str, node_sets: &[&str], at: &str) -> Vec<String> {
    let (tm, tr) = calculix::read_file_with_report(data(twin)).unwrap_or_else(|e| panic!("{twin}: {e}"));
    let (m, r) = match calculix::read_file_with_report(data(deck)) {
        Ok(x) => x,
        Err(e) => return vec![format!("refused: {e}")],
    };
    let mut d = topology_differences(&m, &tm);
    for name in node_sets {
        let a = m.node_set(name).map(|z| z.ids.clone());
        let b = tm.node_set(name).map(|z| z.ids.clone());
        if a.is_none() || a != b {
            d.push(format!("node set {name}"));
        }
    }
    if (r.nodes, r.elements, &r.element_sets, &r.node_sets, &r.surfaces)
        != (tr.nodes, tr.elements, &tr.element_sets, &tr.node_sets, &tr.surfaces)
    {
        d.push("report counts".into());
    }
    let (formulation, other): (Vec<&String>, Vec<&String>) = r.notes.iter().partition(|n| n.contains(NOT_CARRIED));
    let note_ok = formulation.len() == 1 && {
        let n = formulation[0];
        n.contains(&format!("TYPE={ty} "))
            && n.contains(&format!("linear {shape}"))
            && n.contains(&format!("({linear})"))
            && n.contains(at)
    };
    if !note_ok {
        d.push(format!("note {formulation:?}"));
    }
    if other.into_iter().cloned().collect::<Vec<_>>() != tr.notes {
        d.push("other notes".into());
    }
    println!(
        "{deck} ({} cells) against {twin}: notes {:?}; differences {d:?}",
        m.n_cells(),
        r.notes
    );
    d
}

#[test]
fn n1_hexahedral_names_read_as_c3d8() {
    let twin = "calculix_every_face_hex8.inp";
    let mut good = 0;
    for (deck, ty, at) in [
        ("calculix_same_shape_c3d8r.inp", "C3D8R", "(80 elements, line 192)"),
        ("calculix_same_shape_c3d8i.inp", "C3D8I", "(80 elements, line 192)"),
        ("calculix_same_shape_f3d8.inp", "F3D8", "(80 elements, line 192)"),
        ("calculix_same_shape_dc3d8.inp", "DC3D8", "(80 elements, line 192)"),
        ("calculix_same_shape_mixed_hex8.inp", "C3D8R", "(40 elements, line 233)"),
    ] {
        let d = compare(deck, twin, ty, "hexahedra", "C3D8", &["Nall"], at);
        println!("N1 {deck}: {} differences: {}", d.len(), row(d.is_empty()));
        good += usize::from(d.is_empty());
    }
    println!("N1: {good} of 5 decks with 0 differences: {}", row(good == 5));
    assert!(good == 5, "N1 missed");
}

#[test]
fn n2_tetrahedral_names_read_as_c3d4() {
    let twin = "calculix_every_face_tet4.inp";
    let mut good = 0;
    for (deck, ty, at) in [
        ("calculix_same_shape_f3d4.inp", "F3D4", "(12 elements, lines 15, 22)"),
        ("calculix_same_shape_dc3d4.inp", "DC3D4", "(12 elements, lines 15, 22)"),
    ] {
        let d = compare(deck, twin, ty, "tetrahedra", "C3D4", &[], at);
        println!("N2 {deck}: {} differences: {}", d.len(), row(d.is_empty()));
        good += usize::from(d.is_empty());
    }
    println!("N2: {good} of 2 decks with 0 differences: {}", row(good == 2));
    assert!(good == 2, "N2 missed");
}

const NODES8: &str = "*NODE\n1,0,0,0\n2,1,0,0\n3,1,1,0\n4,0,1,0\n5,0,0,1\n6,1,0,1\n7,1,1,1\n8,0,1,1\n";

#[test]
fn n3_every_other_type_keeps_its_refusal() {
    // the ccx manual 2.22, section 7.49, every type but C3D4, C3D8, C3D8I, C3D8R, F3D4, F3D8, DC3D4 and DC3D8, and the 2D
    // types S3, S4, CPS3 and CPS4 read as faces, F-1136 (54), then four names that are not in it (4)
    let names = [
        "C3D6", "C3D10", "C3D10T", "C3D15", "C3D20", "C3D20R", "F3D6", "DC3D6", "DC3D10", "DC3D15", "DC3D20", "S4R",
        "S6", "S8", "S8R", "M3D3", "M3D4", "M3D4R", "M3D6", "M3D8", "M3D8R", "CPS4R", "CPS6", "CPS8", "CPS8R", "CPE3",
        "CPE4", "CPE4R", "CPE6", "CPE8", "CPE8R", "CAX3", "CAX4", "CAX4R", "CAX6", "CAX8", "CAX8R", "B21", "B31",
        "B31R", "B32", "B32R", "T2D2", "T3D2", "T3D3", "D", "GAPUNI", "DASHPOTA", "SPRING1", "SPRING2", "SPRINGA",
        "DCOUP3D", "MASS", "U1", "C3D8RH", "C3D4R", "F3D8R", "DC3D8R",
    ];
    let mut decks: Vec<(String, String, Vec<String>)> = names
        .iter()
        .map(|t| {
            (
                t.to_string(),
                format!("{NODES8}*ELEMENT, TYPE={t}\n1,1,2,3,4,5,6,7,8\n"),
                vec![format!("TYPE={t} is not read"), "line 10".to_string()],
            )
        })
        .collect();
    decks.push((
        "S7 on a C3D8R".into(),
        format!("{NODES8}*ELEMENT,TYPE=C3D8R\n1,1,2,3,4,5,6,7,8\n*SURFACE,NAME=s\n1,S7\n"),
        vec!["S7".into(), "(C3D8R)".into()],
    ));
    decks.push((
        "S5 on an F3D4".into(),
        "*NODE\n1,0,0,0\n2,1,0,0\n3,0,1,0\n4,0,0,1\n*ELEMENT,TYPE=F3D4\n1,1,2,3,4\n*SURFACE,NAME=s\n1,S5\n".into(),
        vec!["S5".into(), "(F3D4)".into()],
    ));
    let mut named = 0;
    for (what, text, words) in &decks {
        let msg = match calculix::read_str(text) {
            Ok(_) => "read, not refused".to_string(),
            Err(e) => e.to_string(),
        };
        let ok = msg != "read, not refused" && words.iter().all(|w| msg.contains(w.as_str()));
        named += usize::from(ok);
        println!("N3 {what}: \"{msg}\": {}", row(ok));
    }
    println!(
        "N3: {named} of {} refused with the stated words: {}",
        decks.len(),
        row(named == 60)
    );
    assert!(decks.len() == 60 && named == 60, "N3 missed");
}
