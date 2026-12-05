//! ADR 1006, F-1025: ADR 0936's checks run again unamended. Clause c5 on the rotational sector sample had no running test
//! on main (ADR 0936's F1 is an ignored record because of its channel rows), so F1's check is held here for the sector
//! alone (F1s), its body otherwise unchanged. Each row prints `met` or `MISSED` before the test's one assertion.

use rcfd_core::vec3;
use rcfd_io::gmsh::{self, GmshReport};
use rcfd_mesh::Mesh;
use std::path::{Path, PathBuf};

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(name)
}

const FLAVOURS: [&str; 4] = ["v2.2_ascii", "v2.2_bin", "v4.1_ascii", "v4.1_bin"];

fn read(name: &str) -> (Mesh, GmshReport) {
    gmsh::read_file_with_report(data(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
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

#[test]
fn f1s_matched_face_centres_sector() {
    let mut rows = Rows(Vec::new());
    for f in FLAVOURS {
        let name = format!("periodic_sector_{f}.msh");
        let (m, r) = read(&name);
        let Some(p) = r.periodic.first() else {
            rows.holds(&format!("F1s {name} a pair to check"), false);
            continue;
        };
        let master = m.patch(&p.master).unwrap();
        // the mesh's stored rotation of the master patch
        let Some(rot) = master.rotation else {
            rows.holds(&format!("F1s {name} a rotation on the master"), false);
            continue;
        };
        let c = m.face_centres();
        let worst = p
            .faces
            .iter()
            .map(|&(fm, fs)| vec3::norm(vec3::sub(rot.apply_point(c[fm]), c[fs])))
            .fold(0.0, f64::max)
            / l_ref(&m);
        rows.holds(
            &format!("F1s {name} every face matched ({} faces)", p.faces.len()),
            p.faces.len() == master.size && p.faces.len() == m.patch(&p.slave).unwrap().size,
        );
        rows.at_most(&format!("F1s {name} max face-centre distance / L_ref"), worst, 1e-12);
    }
    rows.finish();
}
