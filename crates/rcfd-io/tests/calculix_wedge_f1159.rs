//! ADR 1087, F-1159: the opt-in entry of the CalculiX reader, `calculix::read_file_with_prisms`, reads C3D6 and C3D15 into
//! Wedge6 and Wedge15 (mid-edge nodes matched by geometry); the default reader keeps refusing them and keeps its output.
//!
//! Rows A1, A2, R1, E1, N1 and D1 of the registration. The decks `calculix_f1159_*.inp` were written by
//! `tests/data/gen_calculix_wedge_samples_f1159.py` from the prisms of the F-1042 Gmsh files (ADR 1000 D7), which are their
//! twins; `calculix_f1159_default_digests.tsv` is the record D0 made at the base. The node orders and the wedge face table
//! are those of the CalculiX ccx user manual 2.22, Figures 64, 65 and 157. Each test prints its numbers and `met` or
//! `MISSED` per row before its one assertion.

use rcfd_core::vec3::Vec3;
use rcfd_fem::{ElementKind, SolidMesh};
use rcfd_io::calculix;
use rcfd_io::gmsh_solid::{self, SolidImportOptions};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(name)
}

fn bits(p: Vec3) -> [u64; 3] {
    [p[0].to_bits(), p[1].to_bits(), p[2].to_bits()]
}

/// `==` and every node coordinate equal by `to_bits`.
fn equal(a: &SolidMesh, b: &SolidMesh) -> bool {
    a == b && a.nodes().len() == b.nodes().len() && a.nodes().iter().zip(b.nodes()).all(|(p, q)| bits(*p) == bits(*q))
}

fn text(e: &rcfd_core::Error) -> String {
    match e {
        rcfd_core::Error::Io(s) => s.clone(),
        other => other.to_string(),
    }
}

const DECKS: [&str; 4] = [
    "calculix_f1159_wedge6.inp",
    "calculix_f1159_wedge15_straight.inp",
    "calculix_f1159_wedge15_curved.inp",
    "calculix_f1159_wedge15_curved_shuffled.inp",
];

// ------------------------------------------------------------------------------------------------------------------ A1

/// The `.nodes` file of the curved Gmsh file: node positions by tag, and the mid-edge tag of each edge (smaller tag first).
fn curved_nodes() -> (HashMap<usize, Vec3>, HashMap<(usize, usize), usize>) {
    let s = std::fs::read_to_string(data("gmsh_f1042_wedge15_curved.nodes")).unwrap();
    let mut pos = HashMap::new();
    let mut edge = HashMap::new();
    for l in s.lines() {
        let w: Vec<&str> = l.split_whitespace().collect();
        match w.first() {
            Some(&"n") => {
                let p = [w[2].parse().unwrap(), w[3].parse().unwrap(), w[4].parse().unwrap()];
                pos.insert(w[1].parse::<usize>().unwrap(), p);
            }
            Some(&"e") => {
                let (a, b): (usize, usize) = (w[1].parse().unwrap(), w[2].parse().unwrap());
                edge.insert((a.min(b), a.max(b)), w[3].parse::<usize>().unwrap());
            }
            _ => {}
        }
    }
    (pos, edge)
}

#[test]
fn a1_c3d6_and_c3d15_decks_read_as_wedges() {
    let mut c = Checks(Vec::new());
    let (pos, edge) = curved_nodes();
    // the corners of the box by position (their tags are those of the deck and of the Gmsh file)
    let corner_tag: HashMap<[u64; 3], usize> = pos
        .iter()
        .filter(|(t, _)| **t <= 45)
        .map(|(t, p)| (bits(*p), *t))
        .collect();
    let mut good = 0;
    let mut differing_total = 0;
    for deck in DECKS {
        let (m, report) = match calculix::read_file_with_prisms(data(deck)) {
            Ok(x) => x,
            Err(e) => {
                c.holds(&format!("A1 {deck}"), false, &format!("refused: {}", text(&e)));
                continue;
            }
        };
        let quadratic = deck.contains("wedge15");
        let (kind, nn) = if quadratic {
            (ElementKind::Wedge15, 165)
        } else {
            (ElementKind::Wedge6, 45)
        };
        let blocks = m.blocks();
        let shape_ok = blocks.len() == 1 && blocks[0].kind() == kind && m.n_elements() == 32 && m.nodes().len() == nn;
        let note_ok = !quadratic
            || report
                .notes
                .iter()
                .any(|n| n.starts_with("120 mid-edge nodes taken from the deck"));
        let mut differing = 0;
        if deck.contains("curved") {
            for e in 0..m.n_elements() {
                let conn = m.element_nodes(e);
                let tags: Vec<Option<usize>> = conn[..6]
                    .iter()
                    .map(|&n| corner_tag.get(&bits(m.nodes()[n])).copied())
                    .collect();
                for (k, [la, lb]) in kind.edges().iter().enumerate() {
                    let want = match (tags[*la], tags[*lb]) {
                        (Some(a), Some(b)) => edge.get(&(a.min(b), a.max(b))).map(|t| pos[t]),
                        _ => None,
                    };
                    if want.map(bits) != Some(bits(m.nodes()[conn[6 + k]])) {
                        differing += 1;
                    }
                }
            }
        }
        differing_total += differing;
        let ok = shape_ok && note_ok && differing == 0;
        good += usize::from(ok);
        c.holds(
            &format!("A1 {deck}"),
            ok,
            &format!(
                "{} blocks, {:?}, {} elements, {} nodes, mid-edge note {}, {differing} differing mid-edge nodes",
                blocks.len(),
                blocks.first().map(|b| b.kind()),
                m.n_elements(),
                m.nodes().len(),
                note_ok
            ),
        );
    }
    c.holds(
        "A1",
        good == 4 && differing_total == 0,
        &format!("{good} of 4 decks as stated; {differing_total} differing nodes"),
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------------ A2

const CORNERS: [Vec3; 6] = [
    [0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, 0.0, 1.0],
    [1.0, 0.0, 1.0],
    [0.0, 1.0, 1.0],
];
/// The ccx manual, Figure 157 (page 391), as written there: the corner nodes (1-based) of faces 1 to 5.
const TABLE: [&[usize]; 5] = [&[1, 2, 3], &[4, 5, 6], &[1, 2, 5, 4], &[2, 3, 6, 5], &[3, 1, 4, 6]];
/// The ccx manual, Figure 65 (page 103): the corners of the mid-edge nodes 7 to 15.
const FIG65: [(usize, usize); 9] = [(1, 2), (2, 3), (3, 1), (4, 5), (5, 6), (6, 4), (1, 4), (2, 5), (3, 6)];

fn one_wedge_deck(quadratic: bool) -> String {
    let mut s = String::from("*NODE\n");
    for (i, p) in CORNERS.iter().enumerate() {
        s += &format!("{}, {}, {}, {}\n", i + 1, p[0], p[1], p[2]);
    }
    let mut conn: Vec<String> = (1..=6).map(|i| i.to_string()).collect();
    if quadratic {
        for (k, (a, b)) in FIG65.iter().enumerate() {
            let (pa, pb) = (CORNERS[a - 1], CORNERS[b - 1]);
            s += &format!(
                "{}, {}, {}, {}\n",
                7 + k,
                0.5 * (pa[0] + pb[0]),
                0.5 * (pa[1] + pb[1]),
                0.5 * (pa[2] + pb[2])
            );
            conn.push((7 + k).to_string());
        }
    }
    let ty = if quadratic { "C3D15" } else { "C3D6" };
    s += &format!("*ELEMENT, TYPE={ty}\n1, {}\n", conn.join(", "));
    for k in 1..=5 {
        s += &format!("*SURFACE, NAME=f{k}\n1, S{k}\n");
    }
    s
}

#[test]
fn a2_wedge_face_labels() {
    let mut c = Checks(Vec::new());
    let mut good = 0;
    for quadratic in [false, true] {
        let ty = if quadratic { "C3D15" } else { "C3D6" };
        let m = match calculix::read_str_with_prisms(&one_wedge_deck(quadratic)) {
            Ok((m, _)) => m,
            Err(e) => {
                c.holds(&format!("A2 {ty}"), false, &format!("refused: {}", text(&e)));
                continue;
            }
        };
        for (k, row) in TABLE.iter().enumerate() {
            let mut want: Vec<[u64; 3]> = row.iter().map(|&l| bits(CORNERS[l - 1])).collect();
            want.sort_unstable();
            let got = m.surface_set(&format!("f{}", k + 1)).map(|faces| {
                faces
                    .iter()
                    .map(|&f| {
                        let n = m.element_kind(f.element).corners_of_face(f.face);
                        let mut v: Vec<[u64; 3]> = m.face_nodes(f)[..n].iter().map(|&i| bits(m.nodes()[i])).collect();
                        v.sort_unstable();
                        v
                    })
                    .collect::<Vec<_>>()
            });
            let ok = got.as_deref() == Some(&[want.clone()][..]);
            good += usize::from(ok);
            c.holds(
                &format!("A2 {ty} S{}", k + 1),
                ok,
                &format!("{} faces", got.map_or(0, |g| g.len())),
            );
        }
    }
    c.holds("A2", good == 10, &format!("{good} of 10"));
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------------ R1

#[test]
fn r1_opt_in_refusals() {
    let mut c = Checks(Vec::new());
    let wedge6 = "*NODE\n1,0,0,0\n2,1,0,0\n3,0,1,0\n4,0,0,1\n5,1,0,1\n6,0,1,1\n";
    let mids =
        "7,0.5,0,0\n8,0.5,0.5,0\n9,0,0.5,0\n10,0.5,0,1\n11,0.5,0.5,1\n12,0,0.5,1\n13,0,0,0.5\n14,1,0,0.5\n15,0,1,0.5\n";
    let c3d15 = "*ELEMENT, TYPE=C3D15\n1, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15\n";
    let hex = "16,1,1,0\n17,1,1,1\n18,2,0,0\n19,2,1,0\n20,2,0,1\n21,2,1,1\n";
    let decks: Vec<(&str, String, Vec<&str>)> = vec![
        (
            "C3D6 and C3D15",
            format!("{wedge6}{mids}{hex}{c3d15}*ELEMENT, TYPE=C3D6\n2, 2, 16, 3, 5, 17, 6\n"),
            vec!["1 C3D15", "1 C3D6", "every 3D element is one"],
        ),
        (
            "C3D15 and C3D8",
            format!("{wedge6}{mids}{hex}{c3d15}*ELEMENT, TYPE=C3D8\n2, 2, 18, 19, 16, 5, 20, 21, 17\n"),
            vec!["1 C3D15", "1 C3D8", "every 3D element is one"],
        ),
        (
            "node set of a mid-edge node",
            format!("{wedge6}{mids}{c3d15}*NSET, NSET=m\n1, 7\n"),
            vec!["node set 'm'", "node 7", "mid-edge node"],
        ),
        (
            "F3D6",
            format!("{wedge6}*ELEMENT, TYPE=F3D6\n1, 1, 2, 3, 4, 5, 6\n"),
            vec!["TYPE=F3D6 is not read", "line 8"],
        ),
    ];
    let mut good = 0;
    for (name, deck, words) in &decks {
        let (ok, detail) = match calculix::read_str_with_prisms(deck) {
            Ok(_) => (false, "read".to_string()),
            Err(e) => {
                let t = text(&e);
                (words.iter().all(|w| t.contains(w)), t)
            }
        };
        good += usize::from(ok);
        c.holds(&format!("R1 {name}"), ok, &detail);
    }
    c.holds("R1", good == 4, &format!("{good} of 4 refused with their words"));
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------------ E1

#[test]
fn e1_prism_decks_give_the_gmsh_meshes() {
    let mut c = Checks(Vec::new());
    let pairs = [
        (DECKS[0], "gmsh_f1042_wedge6_v4.1.msh"),
        (DECKS[1], "gmsh_f1042_wedge15_straight_v4.1.msh"),
        (DECKS[2], "gmsh_f1042_wedge15_curved_v4.1.msh"),
        (DECKS[3], "gmsh_f1042_wedge15_curved_v4.1.msh"),
    ];
    let mut good = 0;
    for (deck, msh) in pairs {
        let a = calculix::read_file_with_prisms(data(deck));
        let b = gmsh_solid::read_file_with_prisms(data(msh), &SolidImportOptions::default());
        let (ok, detail) = match (&a, &b) {
            (Ok((x, _)), Ok((y, _))) => {
                let differing = x
                    .nodes()
                    .iter()
                    .zip(y.nodes())
                    .filter(|(p, q)| bits(**p) != bits(**q))
                    .count();
                (
                    equal(x, y),
                    format!(
                        "== {}, {} and {} nodes, {differing} differing by bits",
                        x == y,
                        x.nodes().len(),
                        y.nodes().len()
                    ),
                )
            }
            (Err(e), _) => (false, format!("deck refused: {}", text(e))),
            (_, Err(e)) => (false, format!("Gmsh file refused: {}", text(e))),
        };
        good += usize::from(ok);
        c.holds(&format!("E1 {deck} against {msh}"), ok, &detail);
    }
    c.holds("E1", good == 4, &format!("{good} of 4 equal"));
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------------ N1

#[test]
fn n1_default_reader_refuses_the_wedge_decks() {
    let mut c = Checks(Vec::new());
    let mut good = 0;
    for deck in DECKS {
        let s = std::fs::read_to_string(data(deck)).unwrap();
        let key = s
            .lines()
            .position(|l| l.to_ascii_uppercase().starts_with("*ELEMENT"))
            .unwrap()
            + 1;
        let ty = if deck.contains("wedge15") { "C3D15" } else { "C3D6" };
        let words = [format!("*ELEMENT TYPE={ty} is not read"), format!("line {key}:")];
        let (ok, detail) = match calculix::read_file_with_report(data(deck)) {
            Ok(_) => (false, "read".to_string()),
            Err(e) => {
                let t = text(&e);
                (words.iter().all(|w| t.contains(w.as_str())), t)
            }
        };
        good += usize::from(ok);
        c.holds(&format!("N1 {deck}"), ok, &detail);
    }
    c.holds("N1", good == 4, &format!("{good} of 4"));
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------------ D1

/// FNV-1a 64, the function of D0.
fn fnv1a64(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[test]
fn d1_default_reader_keeps_its_output() {
    let mut c = Checks(Vec::new());
    let table = std::fs::read_to_string(data("calculix_f1159_default_digests.tsv")).unwrap();
    let mut n = 0;
    let mut same = 0;
    for l in table.lines().filter(|l| !l.is_empty()) {
        let (name, want) = l.split_once('\t').unwrap();
        let r = calculix::read_file_with_report(data(name));
        let got = format!("{:016x}", fnv1a64(&format!("{r:?}")));
        n += 1;
        same += usize::from(got == want);
        c.holds(&format!("D1 {name}"), got == want, &format!("{got} (base: {want})"));
    }
    c.holds("D1", n == 18 && same == 18, &format!("{same} of {n} equal"));
    c.finish();
}
