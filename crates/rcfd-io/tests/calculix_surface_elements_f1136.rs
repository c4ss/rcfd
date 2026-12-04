//! ADR 0961, F-1136: the CalculiX reader reads the 2D elements of an .inp deck (S3, CPS3, S4, CPS4) as surface groups.
//!
//! Rows E1, E2 and E3 of the registration. The decks `calculix_surface_elements_*.inp` were written by
//! `tests/data/gen_calculix_samples.py` from the decks of ADR 0954, their `*SURFACE` blocks written as 2D elements (the
//! CalculiX ccx user manual 2.22, section 7.49 and Figures 66 and 68); the Gmsh-written files by Gmsh 4.15.2 from the
//! model of ADR 0954 D10. Each test prints its numbers and `met` or `MISSED` before its one assertion.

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

/// The differences between two meshes' topologies, as a list (ADR 0954): with `coords`, the coordinates by their bits;
/// with `zones`, the cell zones.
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
        let p = |m: &Mesh| -> Vec<(String, usize, usize)> {
            m.patches().iter().map(|p| (p.name.clone(), p.start, p.size)).collect()
        };
        d.push(format!("patches {:?} and {:?}", p(a), p(b)));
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

fn size(m: &Mesh, name: &str) -> usize {
    m.patch(name).map_or(0, |p| p.size)
}

/// The notes that are missing among `words`: each entry is a list of words one note must hold together.
fn unnamed(notes: &[String], words: &[&[&str]]) -> usize {
    words
        .iter()
        .filter(|ws| !notes.iter().any(|n| ws.iter().all(|w| n.contains(w))))
        .count()
}

#[test]
fn e1_surface_element_decks_equal_their_surface_twins() {
    let mut good = 0;
    // hex: S4 and CPS4 (reversed) before the C3D8 block, named by *ELSET over the *ELEMENT sets Face1 and Face2
    {
        let (t, _) = calculix::read_file_with_report(data("calculix_cantilever_hex8.inp")).unwrap();
        let r = calculix::read_file_with_report(data("calculix_surface_elements_hex8.inp"));
        let msg = match &r {
            Ok((m, rep)) => {
                let d = topology_differences(m, &t, true, true);
                let sets = m.node_sets() == t.node_sets();
                let patches = (size(m, "xmin"), size(m, "xmax"));
                let miss = unnamed(
                    &rep.notes,
                    &[
                        &["TYPE=S4", "read as faces", "4 elements", "line 195"],
                        &["TYPE=CPS4", "read as faces", "4 elements", "line 200"],
                        &["'Face1'", "no surface group"],
                        &["'Face2'", "no surface group"],
                    ],
                );
                let zones: Vec<&str> = m.cell_zones().iter().map(|z| z.name.as_str()).collect();
                let ok = d.is_empty() && sets && patches == (4, 4) && miss == 0 && zones == ["solid"];
                good += usize::from(ok);
                format!(
                    "{} cells; differences {d:?}; node sets equal {sets}; xmin and xmax {patches:?}; zones {zones:?}; \
                     notes not named {miss} of 4; notes {:?}: {}",
                    m.n_cells(),
                    rep.notes,
                    row(ok)
                )
            }
            Err(e) => format!("refused: {e}: MISSED"),
        };
        println!("E1 calculix_surface_elements_hex8.inp: {msg}");
    }
    // tet: S3 and CPS3 after the C3D4 blocks, named by their *ELEMENT sets; mid on interior faces
    {
        let (t, _) = calculix::read_file_with_report(data("calculix_tet_two_blocks.inp")).unwrap();
        let r = calculix::read_file_with_report(data("calculix_surface_elements_tet4.inp"));
        let msg = match &r {
            Ok((m, rep)) => {
                let d = topology_differences(m, &t, true, true);
                let sets = m.node_sets() == t.node_sets();
                let xmin = size(m, "xmin");
                let mid = m
                    .face_zones()
                    .iter()
                    .find(|z| z.name == "mid")
                    .map_or(0, |z| z.ids.len());
                let miss = unnamed(
                    &rep.notes,
                    &[
                        &["TYPE=S3", "read as faces", "2 elements", "line 29"],
                        &["TYPE=CPS3", "read as faces", "2 elements", "line 32"],
                    ],
                );
                let zones: Vec<&str> = m.cell_zones().iter().map(|z| z.name.as_str()).collect();
                let ok = d.is_empty() && sets && xmin == 2 && mid == 2 && miss == 0 && zones == ["left", "right"];
                good += usize::from(ok);
                format!(
                    "{} cells; differences {d:?}; node sets equal {sets}; xmin {xmin}; face zone mid {mid}; zones \
                     {zones:?}; notes not named {miss} of 2; notes {:?}: {}",
                    m.n_cells(),
                    rep.notes,
                    row(ok)
                )
            }
            Err(e) => format!("refused: {e}: MISSED"),
        };
        println!("E1 calculix_surface_elements_tet4.inp: {msg}");
    }
    println!(
        "E1: {good} of 2 decks with 0 differences and every note named: {}",
        row(good == 2)
    );
    assert!(good == 2, "E1 missed");
}

#[test]
fn e2_gmsh_written_deck_gives_the_msh_patches() {
    let twin = gmsh::read_file(data("calculix_gmsh_surface_group.msh")).unwrap();
    let r = calculix::read_file_with_report(data("calculix_gmsh_surface_group.inp"));
    let (m, rep) = match r {
        Ok(x) => x,
        Err(e) => {
            println!("E2: the deck is refused: {e}: MISSED");
            panic!("E2 missed");
        }
    };
    let d = topology_differences(&m, &twin, false, false);
    let solid_ok = m.cell_zone("solid").is_some() && m.cell_zone("solid") == twin.cell_zone("solid");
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
    let miss = unnamed(
        &rep.notes,
        &[&["TYPE=CPS3", "read as faces"], &["'Surface1'", "no surface group"]],
    );
    let patches: Vec<(String, usize, usize)> = m.patches().iter().map(|p| (p.name.clone(), p.start, p.size)).collect();
    let ok = d.is_empty() && solid_ok && worst <= 1e-12 && miss == 0;
    println!(
        "E2: {} cells, {} points; patches {patches:?}; differences from the Gmsh .msh (coordinates and cell zones apart) \
         {d:?}; zone solid equal {solid_ok}; max abs coordinate difference / diagonal {diag} = {worst:e} (limit 1e-12); \
         notes not named {miss} of 2; notes {:?}: {}",
        m.n_cells(),
        m.n_points(),
        rep.notes,
        row(ok)
    );
    assert!(ok, "E2 missed");
}

const NODES8: &str = "*NODE\n1,0,0,0\n2,1,0,0\n3,1,1,0\n4,0,1,0\n5,0,0,1\n6,1,0,1\n7,1,1,1\n8,0,1,1\n";
const HEX: &str = "*ELEMENT,TYPE=C3D8\n1,1,2,3,4,5,6,7,8\n";

#[test]
fn e3_elements_that_are_no_face_are_refused() {
    let tet = "*NODE\n1,0,0,0\n2,1,0,0\n3,0,1,0\n4,0,0,1\n*ELEMENT,TYPE=C3D4\n1,1,2,3,4\n";
    let mut decks: Vec<(String, String, Vec<String>)> = vec![
        (
            "CPS3 of nodes 1, 2, 7 of a C3D8".into(),
            format!("{NODES8}{HEX}*ELEMENT,TYPE=CPS3\n9,1,2,7\n"),
            vec!["element 9".into(), "TYPE=CPS3".into(), "no face".into()],
        ),
        (
            "S4 of nodes 1, 2, 7, 8 of a C3D8".into(),
            format!("{NODES8}{HEX}*ELEMENT,TYPE=S4\n9,1,2,7,8\n"),
            vec!["element 9".into(), "TYPE=S4".into(), "no face".into()],
        ),
        (
            "S3 with a node no 3D element uses".into(),
            format!("{NODES8}9,2,2,2\n{HEX}*ELEMENT,TYPE=S3\n9,1,2,9\n"),
            vec!["TYPE=S3".into(), "no face".into()],
        ),
        (
            "S4 of the four nodes of a C3D4".into(),
            format!("{tet}*ELEMENT,TYPE=S4\n2,1,2,3,4\n"),
            vec!["TYPE=S4".into(), "no face".into()],
        ),
        (
            "CPS4 with no 3D element".into(),
            format!("{NODES8}*ELEMENT,TYPE=CPS4\n1,1,2,3,4\n"),
            vec!["element 1".into(), "TYPE=CPS4".into(), "no face".into()],
        ),
        (
            "*SURFACE label S1 on a CPS3".into(),
            format!("{tet}*ELEMENT,TYPE=CPS3\n9,1,2,3\n*SURFACE,NAME=s\n9,S1\n"),
            vec!["S1".into(), "(CPS3)".into()],
        ),
        (
            "CPS3 data line of 5 entries".into(),
            format!("{NODES8}{HEX}*ELEMENT,TYPE=CPS3\n9,1,2,3,4\n"),
            vec!["5 entries".into()],
        ),
        (
            "CPS3 naming an undefined node".into(),
            format!("{NODES8}{HEX}*ELEMENT,TYPE=CPS3\n9,1,2,99\n"),
            vec!["node 99".into()],
        ),
        (
            "an *ELSET of 2D elements named as a *SURFACE".into(),
            format!("{NODES8}{HEX}*ELEMENT,TYPE=S4\n9,1,2,3,4\n*SURFACE,NAME=bottom\n1,S2\n*ELSET,ELSET=BOTTOM\n9\n"),
            vec!["*SURFACE".into()],
        ),
    ];
    for t in ["S4R", "CPS4R", "M3D4", "CPE4", "CAX4", "S8"] {
        decks.push((
            t.into(),
            format!("{NODES8}{HEX}*ELEMENT,TYPE={t}\n9,1,2,3,4\n"),
            vec![format!("TYPE={t} is not read")],
        ));
    }
    let mut named = 0;
    for (what, text, words) in &decks {
        let msg = match calculix::read_str(text) {
            Ok(_) => "read, not refused".to_string(),
            Err(e) => e.to_string(),
        };
        let ok = msg != "read, not refused" && words.iter().all(|w| msg.contains(w.as_str()));
        named += usize::from(ok);
        println!("E3 {what}: \"{msg}\": {}", row(ok));
    }
    {
        let file = "calculix_gmsh_surface_only.inp";
        let msg = match calculix::read_file(data(file)) {
            Ok(_) => "read, not refused".to_string(),
            Err(e) => e.to_string(),
        };
        let ok = msg != "read, not refused" && ["element 1224", "TYPE=CPS3", "no face"].iter().all(|w| msg.contains(w));
        named += usize::from(ok);
        println!("E3 {file}: \"{msg}\": {}", row(ok));
    }
    let total = decks.len() + 1;
    let text = std::fs::read_to_string(data("calculix_surface_elements_tet4.inp")).unwrap();
    let n = text.len();
    let (mut returned, mut panicked, mut read) = (0usize, 0usize, 0usize);
    for len in 0..n {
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
        "E3 byte prefixes of calculix_surface_elements_tet4.inp: {returned} of {n} returned without a panic ({read} read, \
         {} refused), {panicked} panicked: {}",
        returned - read,
        row(ok_prefix)
    );
    println!(
        "E3 named: {named} of {total} (registered 16): {}",
        row(named == 16 && total == 16)
    );
    assert!(named == 16 && total == 16 && ok_prefix, "E3 missed");
}
