//! ADR 1073, F-1157: the refusal text of Gmsh type-13 elements (18-node prisms) on the opt-in prism entries, without a
//! run of spaces and naming the opt-in; the same files read without the opt-in keep their refusal text.
//!
//! Rows T1 and T2 of the registration. The two files are written here by a copy of the helpers of `gmsh_wedge_f1042.rs`
//! (ADR 1000), generalised to a Gmsh type per layer: P1 a 15-node prism under an 18-node prism, P2 two 18-node prisms.
//! Each test prints its texts and `met` or `MISSED` per row before its one assertion.

use rcfd_core::vec3::Vec3;
use rcfd_fem::convert::from_mesh;
use rcfd_io::gmsh;
use rcfd_io::gmsh_solid::{self, SolidImportOptions};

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

fn text(e: &rcfd_core::Error) -> String {
    match e {
        rcfd_core::Error::Io(s) => s.clone(),
        other => other.to_string(),
    }
}

fn msh22(nodes: &[(usize, Vec3)], elems: &[(i64, Vec<usize>)]) -> Vec<u8> {
    let mut s =
        String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n1\n3 1 \"solid\"\n$EndPhysicalNames\n");
    s += &format!("$Nodes\n{}\n", nodes.len());
    for (t, p) in nodes {
        s += &format!("{t} {:?} {:?} {:?}\n", p[0], p[1], p[2]);
    }
    s += &format!("$EndNodes\n$Elements\n{}\n", elems.len());
    for (i, (ty, tags)) in elems.iter().enumerate() {
        let t: Vec<String> = tags.iter().map(|t| t.to_string()).collect();
        s += &format!("{} {ty} 2 1 1 {}\n", i + 1, t.join(" "));
    }
    s += "$EndElements\n";
    s.into_bytes()
}

/// Two stacked prisms of the Gmsh types `types` (lower, upper), 18 (15-node) or 13 (18-node), each with mid-edge (and
/// for type 13 face-centre) nodes of its own.
fn stacked_quadratic_prisms(types: [i64; 2]) -> Vec<u8> {
    let tri = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
    let mut nodes: Vec<(usize, Vec3)> = Vec::new();
    for k in 0..3 {
        for (i, p) in tri.iter().enumerate() {
            nodes.push((1 + i + 3 * k, [p[0], p[1], k as f64]));
        }
    }
    let mut next = 10;
    let mut add = |nodes: &mut Vec<(usize, Vec3)>, p: Vec3| {
        nodes.push((next, p));
        next += 1;
        next - 1
    };
    let edges = [(0, 1), (1, 2), (2, 0), (3, 4), (4, 5), (5, 3), (0, 3), (1, 4), (2, 5)];
    let mut elems = Vec::new();
    for (layer, ty) in types.into_iter().enumerate() {
        let corners: Vec<usize> = (0..6).map(|a| 1 + (a % 3) + 3 * (layer + a / 3)).collect();
        let pos = |t: usize| nodes.iter().find(|(u, _)| *u == t).unwrap().1;
        let mids: Vec<Vec3> = edges
            .iter()
            .map(|&(a, b)| {
                let (pa, pb) = (pos(corners[a]), pos(corners[b]));
                [0.5 * (pa[0] + pb[0]), 0.5 * (pa[1] + pb[1]), 0.5 * (pa[2] + pb[2])]
            })
            .collect();
        let quads = [[0, 1, 4, 3], [1, 2, 5, 4], [2, 0, 3, 5]];
        let centres: Vec<Vec3> = quads
            .iter()
            .map(|q| {
                let ps: Vec<Vec3> = q.iter().map(|&a| pos(corners[a])).collect();
                std::array::from_fn(|i| ps.iter().map(|p| p[i]).sum::<f64>() / 4.0)
            })
            .collect();
        let mut tags = corners.clone();
        for m in mids {
            tags.push(add(&mut nodes, m));
        }
        if ty == 13 {
            for m in centres {
                tags.push(add(&mut nodes, m));
            }
        }
        elems.push((ty, tags));
    }
    msh22(&nodes, &elems)
}

/// The files of the registration with the number of their type-13 elements.
fn files() -> [(&'static str, Vec<u8>, usize); 2] {
    [
        ("P1", stacked_quadratic_prisms([18, 13]), 1),
        ("P2", stacked_quadratic_prisms([13, 13]), 2),
    ]
}

/// ADR 1073 D1: the refusal text, with the reader's prefix, for `n` type-13 elements.
fn expected(n: usize) -> String {
    format!(
        "gmsh: {n} volume elements of type 13 (18-node prism) are refused; prisms are read on the opt-in entries \
         (read_bytes_with_prisms, read_file_with_prisms) as 6-node (type 6, Wedge6) or 15-node (type 18, Wedge15) \
         elements (ADR 1000)"
    )
}

#[test]
fn t1_type13_refusal_exact_text() {
    let mut c = Checks(Vec::new());
    let none = SolidImportOptions::default();
    for (name, bytes, n) in files() {
        let got = gmsh_solid::read_bytes_with_prisms(&bytes, &none).map(|_| ());
        let msg = got.as_ref().err().map(text).unwrap_or_default();
        let want = expected(n);
        c.holds(
            &format!("T1 {name} exact text"),
            got.is_err() && msg == want,
            &format!("expected: {want:?}; got: {msg:?}"),
        );
        c.holds(
            &format!("T1 {name} no run of two spaces, names type 13 and the opt-in"),
            got.is_err() && !msg.contains("  ") && msg.contains("type 13") && msg.contains("read_bytes_with_prisms"),
            &format!("two spaces at {:?}; got: {msg:?}", msg.find("  ")),
        );
    }
    c.finish();
}

#[test]
fn t2_reads_without_opt_in_unchanged() {
    let mut c = Checks(Vec::new());
    let none = SolidImportOptions::default();
    let base =
        "cell 0: a prism (5 faces) is not converted to a solid element; only meshes of tetrahedra or of hexahedra are";
    for (name, bytes, _) in files() {
        let got = gmsh_solid::read_bytes(&bytes, &none).map(|_| ());
        let msg = got.as_ref().err().map(text).unwrap_or_default();
        let fem = from_mesh(&gmsh::read_bytes(&bytes).unwrap())
            .map(|_| ())
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        c.holds(
            &format!("T2 {name} read_bytes without the opt-in"),
            got.is_err() && msg == base && msg == fem,
            &format!("expected: {base:?} (from_mesh: {fem:?}); got: {msg:?}"),
        );
    }
    c.finish();
}
