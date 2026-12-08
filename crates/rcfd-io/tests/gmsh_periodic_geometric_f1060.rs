//! ADR 1009, F-1060: Gmsh periodic surface links whose node map is empty, paired by matching the two patches' points
//! through the link's affine matrix, asked for with `GmshOptions { periodic_without_node_map: true }`.
//!
//! The samples are ADR 0936's (`tests/data/periodic_*`, written by `gen_gmsh_periodic_samples.py`). Each test prints its
//! numbers and `met` or `MISSED` per row before its one assertion.

use rcfd_core::vec3;
use rcfd_io::gmsh::{self, GmshOptions, GmshReport, PeriodicTransform};
use rcfd_mesh::{Mesh, PatchKind};
use std::path::{Path, PathBuf};

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(name)
}

const FLAVOURS: [&str; 4] = ["v2.2_ascii", "v2.2_bin", "v4.1_ascii", "v4.1_bin"];

const ON: GmshOptions = GmshOptions {
    periodic_without_node_map: true,
};

const GEOMETRIC: &str = "matched geometrically";

fn read_on(bytes: &[u8], name: &str) -> (Mesh, GmshReport) {
    gmsh::read_bytes_with_options(bytes, &ON).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn bytes(name: &str) -> Vec<u8> {
    std::fs::read(data(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The diagonal of the mesh's bounding box.
fn l_ref(m: &Mesh) -> f64 {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in m.points() {
        for d in 0..3 {
            lo[d] = lo[d].min(p[d]);
            hi[d] = hi[d].max(p[d]);
        }
    }
    vec3::norm(vec3::sub(hi, lo))
}

struct Rows(Vec<String>);

impl Rows {
    fn at_most(&mut self, what: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{what}: {value:.3e} limit {limit:e} {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(what.to_string());
        }
    }
    fn holds(&mut self, what: &str, ok: bool) {
        println!("{what}: {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(what.to_string());
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

/// The pair's own patches are cyclic and each names the other.
fn paired(m: &Mesh, slave: &str, master: &str) -> bool {
    let (s, p) = (m.patch(slave).unwrap(), m.patch(master).unwrap());
    s.kind == PatchKind::Cyclic
        && p.kind == PatchKind::Cyclic
        && s.periodic_with.as_deref() == Some(master)
        && p.periodic_with.as_deref() == Some(slave)
}

fn any_note(r: &GmshReport, text: &str) -> bool {
    r.notes.iter().any(|n| n.contains(text))
}

/// `bytes` with the first occurrence of `from` replaced by `to` (the guard: it occurs).
fn replaced(bytes: &[u8], from: &str, to: &str) -> Vec<u8> {
    let (from, to) = (from.as_bytes(), to.as_bytes());
    let at = bytes
        .windows(from.len())
        .position(|w| w == from)
        .unwrap_or_else(|| panic!("'{}' not in the file", String::from_utf8_lossy(from)));
    let mut out = bytes[..at].to_vec();
    out.extend_from_slice(to);
    out.extend_from_slice(&bytes[at + from.len()..]);
    out
}

#[test]
fn g1_hex_channel_paired_geometrically_all_flavours() {
    let mut rows = Rows(Vec::new());
    let (mut made, mut noted) = (0, 0);
    for f in FLAVOURS {
        let name = format!("periodic_channel_{f}.msh");
        let (m, r) = read_on(&bytes(&name), &name);
        println!("{name}: {:?}", r.notes);
        let one = r.periodic.len() == 1 && r.periodic[0].slave == "right" && r.periodic[0].master == "left";
        let ok = one
            && paired(&m, "right", "left")
            && m.patch("right").unwrap().rotation.is_none()
            && m.patch("left").unwrap().rotation.is_none();
        rows.holds(&format!("G1 {name} pair made"), ok);
        made += usize::from(ok);
        let note = any_note(&r, GEOMETRIC);
        rows.holds(&format!("G1 {name} note '{GEOMETRIC}'"), note);
        noted += usize::from(note);
        if !one {
            continue;
        }
        match r.periodic[0].transform {
            PeriodicTransform::Translation(d) => {
                let e = (0..3).map(|i| (d[i] - [2.0, 0.0, 0.0][i]).abs()).fold(0.0, f64::max) / l_ref(&m);
                rows.at_most(&format!("G1 {name} offset error / L_ref"), e, 1e-12);
            }
            PeriodicTransform::Rotation(_) => rows.holds(&format!("G1 {name} a translation"), false),
        }
    }
    println!("G1 pairs made {made} of 4, noted {noted} of 4");
    rows.finish();
}

#[test]
fn g2_hex_channel_matched_face_centres() {
    let mut rows = Rows(Vec::new());
    for f in FLAVOURS {
        let name = format!("periodic_channel_{f}.msh");
        let (m, r) = read_on(&bytes(&name), &name);
        let Some(p) = r.periodic.first() else {
            rows.holds(&format!("G2 {name} a pair to check"), false);
            continue;
        };
        let PeriodicTransform::Translation(d) = p.transform else {
            rows.holds(&format!("G2 {name} a translation"), false);
            continue;
        };
        let c = m.face_centres();
        let worst = p
            .faces
            .iter()
            .map(|&(fm, fs)| vec3::norm(vec3::sub(vec3::add(c[fm], d), c[fs])))
            .fold(0.0, f64::max)
            / l_ref(&m);
        let (nm, ns) = (m.patch(&p.master).unwrap().size, m.patch(&p.slave).unwrap().size);
        rows.holds(
            &format!(
                "G2 {name} every face matched ({} of {ns} and {nm} faces)",
                p.faces.len()
            ),
            p.faces.len() == nm && p.faces.len() == ns && nm > 0,
        );
        rows.at_most(&format!("G2 {name} max face-centre distance / L_ref"), worst, 1e-12);
    }
    rows.finish();
}

/// The `$Periodic` section of an ASCII file (format 2.2 or 4.1) with the node pairs of every link removed: each count
/// set to 0, the headers and matrices kept.
fn strip_node_maps(bytes: &[u8], v4: bool) -> Vec<u8> {
    let text = std::str::from_utf8(bytes).expect("an ASCII file");
    let start = text.find("$Periodic\n").expect("a $Periodic section");
    let end = text.find("$EndPeriodic\n").expect("$EndPeriodic");
    let mut lines = text[start..end].lines();
    let mut out = String::from(&text[..start]);
    out.push_str(lines.next().unwrap());
    out.push('\n');
    let n: usize = lines.next().unwrap().trim().parse().unwrap();
    out.push_str(&format!("{n}\n"));
    for _ in 0..n {
        out.push_str(lines.next().unwrap());
        out.push('\n');
        let mut next = lines.next().unwrap();
        if v4 || next.starts_with("Affine") {
            out.push_str(next);
            out.push('\n');
            next = lines.next().unwrap();
        }
        let k: usize = next.trim().parse().unwrap();
        out.push_str("0\n");
        for _ in 0..k {
            lines.next().unwrap();
        }
    }
    assert!(lines.next().is_none(), "the whole section was read");
    out.push_str(&text[end..]);
    out.into_bytes()
}

#[test]
fn g3_sector_without_node_map_paired_geometrically() {
    let mut rows = Rows(Vec::new());
    let mut made = 0;
    for (f, v4) in [("v2.2_ascii", false), ("v4.1_ascii", true)] {
        let name = format!("periodic_sector_{f}.msh");
        let stripped = strip_node_maps(&bytes(&name), v4);
        // the guard: without the option, the stripped file is not paired
        let (_, plain) = gmsh::read_bytes_with_report(&stripped).unwrap();
        rows.holds(
            &format!("G3 {name} stripped, unpaired without the option"),
            plain.periodic.is_empty(),
        );
        let (m, r) = read_on(&stripped, &name);
        println!("{name} stripped: {:?}", r.notes);
        let one = r.periodic.len() == 1 && r.periodic[0].slave == "side_b" && r.periodic[0].master == "side_a";
        let ok = one && paired(&m, "side_b", "side_a") && any_note(&r, GEOMETRIC);
        rows.holds(&format!("G3 {name} pair made, noted '{GEOMETRIC}'"), ok);
        let Some(rot) = m.patch("side_a").unwrap().rotation.filter(|_| ok) else {
            rows.holds(&format!("G3 {name} side_a has a rotation"), false);
            continue;
        };
        made += 1;
        let p = &r.periodic[0];
        let c = m.face_centres();
        let worst = p
            .faces
            .iter()
            .map(|&(fm, fs)| vec3::norm(vec3::sub(rot.apply_point(c[fm]), c[fs])))
            .fold(0.0, f64::max)
            / l_ref(&m);
        let (nm, ns) = (m.patch("side_a").unwrap().size, m.patch("side_b").unwrap().size);
        rows.holds(
            &format!(
                "G3 {name} every face matched ({} of {ns} and {nm} faces)",
                p.faces.len()
            ),
            p.faces.len() == nm && p.faces.len() == ns && nm > 0,
        );
        rows.at_most(&format!("G3 {name} max face-centre distance / L_ref"), worst, 1e-12);
    }
    println!("G3 pairs made {made} of 2");
    rows.finish();
}

/// N1 and N2: the hex channel 2.2 ASCII with the matrix's offset changed; option on.
fn not_matching(id: &str, offset: &str) -> Rows {
    let mut rows = Rows(Vec::new());
    let name = "periodic_channel_v2.2_ascii.msh";
    let changed = replaced(
        &bytes(name),
        "Affine 1 0 0 2 0 1 0 0 0 0 1 0 0 0 0 1",
        &format!("Affine 1 0 0 {offset} 0 1 0 0 0 0 1 0 0 0 0 1"),
    );
    let (m, r) = read_on(&changed, name);
    let (plain, _) = gmsh::read_bytes_with_report(&changed).unwrap();
    println!("{id} {name}, offset {offset}: {:?}", r.notes);
    let cyclic = m.patches().iter().any(|p| p.kind == PatchKind::Cyclic);
    rows.holds(
        &format!("{id} no pair, no cyclic patch"),
        r.periodic.is_empty() && !cyclic,
    );
    rows.holds(
        &format!("{id} note 'the faces do not match through the matrix' and 'have no single image'"),
        r.notes
            .iter()
            .any(|n| n.contains("the faces do not match through the matrix") && n.contains("have no single image")),
    );
    rows.holds(
        &format!(
            "{id} content hash {:016x}, without the option {:016x}",
            m.content_hash(),
            plain.content_hash()
        ),
        m.content_hash() == plain.content_hash(),
    );
    rows
}

#[test]
fn n1_faces_not_matching_noted() {
    not_matching("N1", "3").finish();
}

#[test]
fn n2_near_miss_noted() {
    not_matching("N2", "2.0001").finish();
}

#[test]
fn n0_default_reader_leaves_empty_node_map_unpaired() {
    let mut rows = Rows(Vec::new());
    let mut held = 0;
    for f in FLAVOURS {
        let name = format!("periodic_channel_{f}.msh");
        let (_, r) = gmsh::read_bytes_with_report(&bytes(&name)).unwrap();
        println!("{name}: {:?}", r.notes);
        let ok = r.periodic.is_empty() && any_note(&r, "a partial patch") && !any_note(&r, GEOMETRIC);
        rows.holds(&format!("N0 {name} unpaired, 'a partial patch', no '{GEOMETRIC}'"), ok);
        held += usize::from(ok);
    }
    println!("N0 held {held} of 4");
    rows.finish();
}

#[test]
fn k1_files_with_a_node_map_keep_their_result() {
    let mut rows = Rows(Vec::new());
    let mut names: Vec<String> = std::fs::read_dir(data(""))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".msh"))
        .filter(|n| !FLAVOURS.iter().any(|f| *n == format!("periodic_channel_{f}.msh")))
        .collect();
    names.sort();
    for name in &names {
        let b = bytes(name);
        let on = format!("{:?}", gmsh::read_bytes_with_options(&b, &ON));
        let default = format!("{:?}", gmsh::read_bytes_with_report(&b));
        rows.holds(&format!("K1 {name} equal"), on == default);
    }
    println!("K1 files {}", names.len());
    rows.holds("K1 files read", !names.is_empty());
    rows.finish();
}
