//! ADR 1000, F-1042: prisms read into Wedge6 and Wedge15 through the opt-in entries `convert::from_mesh_with` (with
//! `ConvertOptions::prisms`) and `gmsh_solid::read_file_with_prisms`; pyramids refused with their ids and count.
//!
//! Rows R1 to R3 of the registration. The files are the four `prism_*.msh` the repository held and those of
//! `tests/data/gen_wedge_samples_f1042.py` (ADR 1000 D7); R3's small meshes are written here. Each test prints its numbers
//! and `met` or `MISSED` per row before its one assertion.

use rcfd_core::vec3::Vec3;
use rcfd_fem::convert::{from_mesh_with, ConvertOptions};
use rcfd_fem::wedge::upgrade_to_wedge15;
use rcfd_fem::{ElementKind, SolidMesh};
use rcfd_io::gmsh;
use rcfd_io::gmsh_solid::{self, SolidImportOptions};
use std::collections::{BTreeSet, HashMap};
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

fn prisms() -> ConvertOptions {
    ConvertOptions::with_prisms()
}

// ------------------------------------------------------------------------------------------------------------------ R1

#[test]
fn r1_prism_files_read_as_wedge6() {
    let mut c = Checks(Vec::new());
    for file in [
        "prism_v2.2_ascii.msh",
        "prism_v2.2_bin.msh",
        "prism_v4.1_ascii.msh",
        "prism_v4.1_bin.msh",
    ] {
        let flow = gmsh::read_file(data(file)).unwrap();
        let m = match from_mesh_with(&flow, &prisms()) {
            Ok(m) => m,
            Err(e) => {
                c.holds(&format!("R1 {file}"), false, &format!("refused: {e}"));
                continue;
            }
        };
        let block_ok =
            m.blocks().len() == 1 && m.blocks()[0].kind() == ElementKind::Wedge6 && m.blocks()[0].len() == 336;
        let nodes_ok = m.nodes().len() == flow.points().len()
            && m.nodes().iter().zip(flow.points()).all(|(p, q)| bits(*p) == bits(*q));
        let volume: f64 = (0..m.n_elements()).map(|e| m.element_volume(e)).sum();
        let vol_err = (volume - 2.0).abs() / 2.0;
        let mut area_err = 0.0f64;
        let mut sets_ok = true;
        for p in flow.patches() {
            if p.size == 0 {
                continue;
            }
            let Some(faces) = m.surface_set(&p.name) else {
                sets_ok = false;
                continue;
            };
            sets_ok &= faces.len() == p.size;
            let a_solid: f64 = faces.iter().map(|&f| m.face_area(f)).sum();
            let a_flow: f64 = p.faces().map(|f| flow.face_area(f)).sum();
            area_err = area_err.max((a_solid - a_flow).abs() / a_flow);
        }
        let ok = block_ok && nodes_ok && sets_ok && vol_err <= 1e-12 && area_err <= 1e-12;
        c.holds(
            &format!("R1 {file}"),
            ok,
            &format!(
                "{} block(s), {} {} elements (want 336 Wedge6); nodes at the points bit for bit: {nodes_ok}; \
                 volume {volume:.17} (relative error {vol_err:.3e}, limit 1e-12); surface sets as the patches: {sets_ok}, \
                 max relative area error {area_err:.3e} (limit 1e-12)",
                m.blocks().len(),
                m.blocks().first().map_or(0, |b| b.len()),
                m.blocks().first().map_or("-", |b| b.kind().name()),
            ),
        );
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------------ R2

/// The `.nodes` file of D7: coordinates by tag, tag by coordinate bits, mid-edge tag by sorted corner tags.
struct NodeList {
    coords: HashMap<usize, Vec3>,
    tag_at: HashMap<[u64; 3], usize>,
    mid: HashMap<(usize, usize), usize>,
}

fn node_list(name: &str) -> NodeList {
    let s = std::fs::read_to_string(data(name)).unwrap();
    let mut l = NodeList {
        coords: HashMap::new(),
        tag_at: HashMap::new(),
        mid: HashMap::new(),
    };
    for line in s.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        match w.first() {
            Some(&"n") => {
                let t: usize = w[1].parse().unwrap();
                let p = [w[2].parse().unwrap(), w[3].parse().unwrap(), w[4].parse().unwrap()];
                l.coords.insert(t, p);
                l.tag_at.insert(bits(p), t);
            }
            Some(&"e") => {
                let (a, b, m): (usize, usize, usize) =
                    (w[1].parse().unwrap(), w[2].parse().unwrap(), w[3].parse().unwrap());
                l.mid.insert((a.min(b), a.max(b)), m);
            }
            _ => {}
        }
    }
    l
}

#[test]
fn r2_gmsh_wedge_files() {
    let mut c = Checks(Vec::new());
    let none = SolidImportOptions::default();
    // The Wedge6 file against from_mesh_with of its flow mesh.
    let w6_file = data("gmsh_f1042_wedge6_v4.1.msh");
    let old = from_mesh_with(&gmsh::read_file(&w6_file).unwrap(), &prisms()).unwrap();
    let new = gmsh_solid::read_file_with_prisms(&w6_file, &none).map(|x| x.0);
    let ok = new.as_ref().is_ok_and(|n| equal(n, &old));
    c.holds(
        "R2 Wedge6 file against from_mesh_with of its flow mesh",
        ok,
        &format!(
            "{} nodes, {} elements: {}",
            old.nodes().len(),
            old.n_elements(),
            match &new {
                Ok(_) if ok => "equal".to_string(),
                Ok(_) => "differ".to_string(),
                Err(e) => format!("refused: {}", text(e)),
            }
        ),
    );
    // The straight Wedge15 file against upgrade_to_wedge15 of the Wedge6 file's mesh.
    let up = upgrade_to_wedge15(&old).unwrap().0;
    let new = gmsh_solid::read_file_with_prisms(data("gmsh_f1042_wedge15_straight_v4.1.msh"), &none).map(|x| x.0);
    let ok = new.as_ref().is_ok_and(|n| equal(n, &up));
    c.holds(
        "R2 Wedge15 straight against upgrade_to_wedge15 of the Wedge6 file",
        ok,
        &format!(
            "{} nodes, {} elements: {}",
            up.nodes().len(),
            up.n_elements(),
            match &new {
                Ok(_) if ok => "equal".to_string(),
                Ok(_) => "differ".to_string(),
                Err(e) => format!("refused: {}", text(e)),
            }
        ),
    );
    // The curved Wedge15 file: every node at the .nodes coordinates bit for bit (as ADR 0991 C1).
    let l = node_list("gmsh_f1042_wedge15_curved.nodes");
    match gmsh_solid::read_file_with_prisms(data("gmsh_f1042_wedge15_curved_v4.1.msh"), &none) {
        Err(e) => c.holds("R2 Wedge15 curved", false, &format!("refused: {}", text(&e))),
        Ok((m, rep)) => {
            let kind = ElementKind::Wedge15;
            let n_el = 32;
            let blocks_ok = m.blocks().len() == 1 && m.blocks()[0].kind() == kind && m.blocks()[0].len() == n_el;
            let nc = kind.corners();
            let mut differing = BTreeSet::new();
            for e in 0..m.n_elements().min(n_el) {
                let conn = m.element_nodes(e);
                let tag = |n: usize| l.tag_at.get(&bits(m.nodes()[n])).copied();
                for &n in &conn[..nc] {
                    if tag(n).is_none() {
                        differing.insert(n);
                    }
                }
                for (k, [a, b]) in kind.edges().iter().enumerate() {
                    let n = conn[nc + k];
                    let want = match (tag(conn[*a]), tag(conn[*b])) {
                        (Some(ta), Some(tb)) => l.mid.get(&(ta.min(tb), ta.max(tb))).map(|t| l.coords[t]),
                        _ => None,
                    };
                    if want.map(bits) != Some(bits(m.nodes()[n])) {
                        differing.insert(n);
                    }
                }
            }
            let ok = blocks_ok
                && m.nodes().len() == l.coords.len()
                && rep.mid_edge_nodes == l.mid.len()
                && differing.is_empty();
            c.holds(
                "R2 Wedge15 curved",
                ok,
                &format!(
                    "{} block(s), {} {} elements (want {n_el}); {} nodes (file {}); mid_edge_nodes {} (file {}); \
                     differing nodes {}",
                    m.blocks().len(),
                    m.blocks().first().map_or(0, |b| b.len()),
                    m.blocks().first().map_or("-", |b| b.kind().name()),
                    m.nodes().len(),
                    l.coords.len(),
                    rep.mid_edge_nodes,
                    l.mid.len(),
                    differing.len()
                ),
            );
        }
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------------ R3

/// A format 2.2 file: nodes `(tag, point)`, volume elements `(type, tags)` in the physical volume 1 "solid".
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

/// The unit cube as 6 pyramids about its centre, each base a face of the cube ordered towards the apex.
fn pyramid_cube() -> Vec<u8> {
    let mut nodes = Vec::new();
    for k in 0..2 {
        for j in 0..2 {
            for i in 0..2 {
                nodes.push((1 + i + 2 * j + 4 * k, [i as f64, j as f64, k as f64]));
            }
        }
    }
    nodes.push((9, [0.5, 0.5, 0.5]));
    let bases = [
        [1, 2, 4, 3],
        [5, 7, 8, 6],
        [1, 5, 6, 2],
        [3, 4, 8, 7],
        [1, 3, 7, 5],
        [2, 6, 8, 4],
    ];
    let elems: Vec<(i64, Vec<usize>)> = bases
        .iter()
        .map(|b| {
            let mut v = b.to_vec();
            v.push(9);
            (7, v)
        })
        .collect();
    msh22(&nodes, &elems)
}

/// Two stacked prisms, one 15-node (type 18) and one 18-node (type 13), each with mid-edge (and face-centre) nodes of its
/// own.
fn mixed_quadratic_prisms() -> Vec<u8> {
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
    for (layer, ty) in [(0usize, 18i64), (1, 13)] {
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

/// A unit hexahedron and a prism on its face x = 1, conforming.
fn prism_and_hexahedron() -> Vec<u8> {
    let pts = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 1.0],
        [1.0, 1.0, 1.0],
        [0.0, 1.0, 1.0],
        [2.0, 0.0, 0.0],
        [2.0, 0.0, 1.0],
    ];
    let nodes: Vec<(usize, Vec3)> = pts.iter().enumerate().map(|(i, p)| (i + 1, *p)).collect();
    let elems = vec![(5, vec![1, 2, 3, 4, 5, 6, 7, 8]), (6, vec![2, 9, 3, 6, 10, 7])];
    msh22(&nodes, &elems)
}

#[test]
fn r3_pyramids_refused_with_ids_and_count() {
    let mut c = Checks(Vec::new());
    let none = SolidImportOptions::default();
    // 1. The prism-and-pyramid file: 2 pyramid cells, both ids (the cells of five points of its flow mesh).
    let file = data("gmsh_f1042_prism_pyramid_v4.1.msh");
    let flow = gmsh::read_file(&file).unwrap();
    let ids: Vec<String> = (0..flow.n_cells())
        .filter(|&cell| {
            let pts: BTreeSet<usize> = flow
                .cell_faces(cell)
                .iter()
                .flat_map(|&f| flow.face_points(f).iter().copied())
                .collect();
            pts.len() == 5
        })
        .map(|cell| cell.to_string())
        .collect();
    let want = format!("cells {}", ids.join(", "));
    let got = gmsh_solid::read_file_with_prisms(&file, &none).map(|_| ());
    let msg = got.as_ref().err().map(text).unwrap_or_default();
    c.holds(
        "R3 prism and two pyramids, read_file_with_prisms",
        got.is_err() && ids.len() == 2 && msg.contains("2 pyramid cells") && msg.contains(&want),
        &format!("expected '2 pyramid cells' and '{want}'; got: {msg}"),
    );
    // 2. A cube of 6 pyramids about its centre, from_mesh_with.
    let flow = gmsh::read_bytes(&pyramid_cube()).unwrap();
    let got = from_mesh_with(&flow, &prisms()).map(|_| ());
    let msg = got.as_ref().err().map(|e| e.to_string()).unwrap_or_default();
    c.holds(
        "R3 cube of 6 pyramids, from_mesh_with",
        got.is_err() && msg.contains("6 pyramid cells") && msg.contains("cells 0, 1, 2, 3, 4, 5"),
        &format!("expected '6 pyramid cells' and 'cells 0, 1, 2, 3, 4, 5'; got: {msg}"),
    );
    // 3. Negative control: a 15-node and an 18-node prism in one file.
    let got = gmsh_solid::read_bytes_with_prisms(&mixed_quadratic_prisms(), &none).map(|_| ());
    let msg = got.as_ref().err().map(text).unwrap_or_default();
    c.holds(
        "R3 15-node and 18-node prisms mixed, read_bytes_with_prisms",
        got.is_err() && msg.contains("type 13"),
        &format!("expected 'type 13'; got: {msg}"),
    );
    // 4. Negative control: a prism and a hexahedron in one mesh, the mixed refusal.
    let flow = gmsh::read_bytes(&prism_and_hexahedron()).unwrap();
    let got = from_mesh_with(&flow, &prisms()).map(|_| ());
    let msg = got.as_ref().err().map(|e| format!("{e:?}")).unwrap_or_default();
    c.holds(
        "R3 prism and hexahedron, from_mesh_with",
        got.is_err() && msg.contains("UnsupportedCell") && msg.contains("prism"),
        &format!("expected UnsupportedCell naming the prism; got: {msg}"),
    );
    c.finish();
}
