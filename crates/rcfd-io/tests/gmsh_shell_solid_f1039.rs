//! ADR 0991, F-1039: `rcfd_io::gmsh_solid` reads a Gmsh file of volumes and surfaces into a SolidMesh, with shells by named
//! group and the file's mid-edge nodes kept.
//!
//! Rows C1 to C6, D1 and R1 of the registration. The files are those of `tests/data/gen_gmsh_shell_solid_samples.py` (ADR
//! 0991 D7) and the 32 `.msh` files the repository held at d2bcbae8; C5's texts are written here. Each test prints its
//! numbers and `met` or `MISSED` per row before its one assertion.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::upgrade_to_tet10;
use rcfd_fem::convert::{from_mesh, ConvertOptions};
use rcfd_fem::hex20::upgrade_to_hex20;
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{BlockProperty, Constraint, ElementKind, Load, Material, SolidMesh, SolidModel};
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
    data_dir().join(name)
}

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data")
}

fn opts(groups: &[&str]) -> SolidImportOptions {
    SolidImportOptions {
        shell_groups: groups.iter().map(|s| s.to_string()).collect(),
    }
}

fn bits(p: Vec3) -> [u64; 3] {
    [p[0].to_bits(), p[1].to_bits(), p[2].to_bits()]
}

// A position, `-0.0` as `0.0` (ADR 0991 D5).
fn at(p: Vec3) -> [u64; 3] {
    [(p[0] + 0.0).to_bits(), (p[1] + 0.0).to_bits(), (p[2] + 0.0).to_bits()]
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

// ------------------------------------------------------------------------------------------------------------------ C1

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
fn c1_curved_mid_edge_nodes_read_back_bit_for_bit() {
    let mut c = Checks(Vec::new());
    for (file, list, kind, n_el) in [
        (
            "gmsh_f1039_tet10_curved_v2.2.msh",
            "gmsh_f1039_tet10_curved.nodes",
            ElementKind::Tet10,
            96,
        ),
        (
            "gmsh_f1039_tet10_curved_v4.1.msh",
            "gmsh_f1039_tet10_curved.nodes",
            ElementKind::Tet10,
            96,
        ),
        (
            "gmsh_f1039_hex20_curved_v2.2.msh",
            "gmsh_f1039_hex20_curved.nodes",
            ElementKind::Hex20,
            16,
        ),
        (
            "gmsh_f1039_hex20_curved_v4.1.msh",
            "gmsh_f1039_hex20_curved.nodes",
            ElementKind::Hex20,
            16,
        ),
    ] {
        let l = node_list(list);
        let (m, rep) = match gmsh_solid::read_file(data(file), &opts(&[])) {
            Ok(x) => x,
            Err(e) => {
                c.holds(&format!("C1 {file}"), false, &format!("refused: {e}"));
                continue;
            }
        };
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
        let ok =
            blocks_ok && m.nodes().len() == l.coords.len() && rep.mid_edge_nodes == l.mid.len() && differing.is_empty();
        c.holds(
            &format!("C1 {file}"),
            ok,
            &format!(
                "{} block(s), {} {} elements (want {n_el}); {} nodes (file {}); mid_edge_nodes {} (file {}); differing nodes {}",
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
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------------ C2

#[test]
fn c2_straight_quadratic_files_give_the_upgrade_bits() {
    let mut c = Checks(Vec::new());
    let new = gmsh_solid::read_file(data("gmsh_f1039_tet10_straight_v4.1.msh"), &opts(&[])).map(|x| x.0);
    // the solid case's path with quadratic = true (solid_case.rs lines 1286 to 1294)
    let old = from_mesh(
        &gmsh::read_file(data("gmsh_f1039_tet4_v4.1.msh")).unwrap(),
        &ConvertOptions::default(),
    )
    .and_then(|m| upgrade_to_tet10(&m))
    .map(|x| x.0)
    .unwrap();
    let ok = new.as_ref().is_ok_and(|n| equal(n, &old));
    c.holds(
        "C2 Tet10 straight against Tet4 with quadratic = true",
        ok,
        &format!(
            "{} nodes, {} elements: {}",
            old.nodes().len(),
            old.n_elements(),
            if ok { "equal" } else { "differ" }
        ),
    );
    let new = gmsh_solid::read_file(data("gmsh_f1039_hex20_straight_v4.1.msh"), &opts(&[])).map(|x| x.0);
    let old = from_mesh(
        &gmsh::read_file(data("gmsh_f1039_hex8_v4.1.msh")).unwrap(),
        &ConvertOptions::default(),
    )
    .and_then(|m| upgrade_to_hex20(&m))
    .map(|x| x.0)
    .unwrap();
    let ok = new.as_ref().is_ok_and(|n| equal(n, &old));
    c.holds(
        "C2 Hex20 straight against upgrade_to_hex20 of Hex8",
        ok,
        &format!(
            "{} nodes, {} elements: {}",
            old.nodes().len(),
            old.n_elements(),
            if ok { "equal" } else { "differ" }
        ),
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------------ C3

/// The plate model of C3 on a mesh with the element set `plate`.
fn plate_model(mut mesh: SolidMesh) -> SolidModel {
    for b in 0..mesh.blocks().len() {
        mesh.set_block_property(b, BlockProperty::shell(0.01).unwrap()).unwrap();
    }
    let root: Vec<usize> = (0..mesh.nodes().len()).filter(|&n| mesh.nodes()[n][0] == 0.0).collect();
    let tip: Vec<usize> = (0..mesh.nodes().len()).filter(|&n| mesh.nodes()[n][0] == 1.0).collect();
    mesh.add_node_set("root", root).unwrap();
    mesh.add_node_set("tip", tip).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("plate", Material::isotropic_elastic(2.0e11, 0.3, 7850.0, 0.0).unwrap())
        .unwrap();
    for comp in 0..6 {
        m.add_constraint(Constraint::displacement("root", comp, 0.0)).unwrap();
    }
    m.add_load(Load::nodal_force("tip", [0.0, 0.0, 1.0])).unwrap();
    m
}

/// The plate built in the library: the grid of D7, nodes numbered in the order of first use by the elements.
fn library_plate(kind: ElementKind) -> SolidMesh {
    let idx = |i: usize, j: usize| j * 5 + i;
    let grid: Vec<Vec3> = (0..5)
        .flat_map(|j| (0..5).map(move |i| [i as f64 / 4.0, j as f64 / 4.0, 0.0]))
        .collect();
    let mut elems: Vec<Vec<usize>> = Vec::new();
    for j in 0..4 {
        for i in 0..4 {
            let q = [idx(i, j), idx(i + 1, j), idx(i + 1, j + 1), idx(i, j + 1)];
            if kind == ElementKind::Shell4 {
                elems.push(q.to_vec());
            } else {
                elems.push(vec![q[0], q[1], q[2]]);
                elems.push(vec![q[0], q[2], q[3]]);
            }
        }
    }
    let mut number: HashMap<usize, usize> = HashMap::new();
    let mut nodes = Vec::new();
    let mut conn = Vec::new();
    for e in &elems {
        for &g in e {
            let n = *number.entry(g).or_insert_with(|| {
                nodes.push(grid[g]);
                nodes.len() - 1
            });
            conn.push(n);
        }
    }
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(kind, conn).unwrap();
    mesh.add_element_set("plate", (0..elems.len()).collect()).unwrap();
    mesh
}

#[test]
fn c3_plates_from_a_file_give_the_library_displacement() {
    let mut c = Checks(Vec::new());
    for (file, kind, n_el) in [
        ("gmsh_f1039_plate_shell4_v4.1.msh", ElementKind::Shell4, 16),
        ("gmsh_f1039_plate_shell3_v2.2.msh", ElementKind::Shell3, 32),
    ] {
        let read = match gmsh_solid::read_file(data(file), &opts(&["plate"])) {
            Ok((m, _)) => m,
            Err(e) => {
                c.holds(&format!("C3 {file}"), false, &format!("refused: {e}"));
                continue;
            }
        };
        let shape_ok = read.blocks().len() == 1
            && read.blocks()[0].kind() == kind
            && read.blocks()[0].len() == n_el
            && read.element_set("plate").is_some_and(|s| s.len() == n_el);
        let opt = StaticOptions::default();
        let (uf, ul) = match (
            solve_static(&plate_model(read), &opt),
            solve_static(&plate_model(library_plate(kind)), &opt),
        ) {
            (Ok(a), Ok(b)) => (a.displacement_values().to_vec(), b.displacement_values().to_vec()),
            (a, b) => {
                c.holds(
                    &format!("C3 {file}"),
                    false,
                    &format!("solve: {:?} / {:?}", a.err(), b.err()),
                );
                continue;
            }
        };
        let max = ul.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let diff = if uf.len() == ul.len() {
            uf.iter().zip(&ul).fold(0.0f64, |m, (a, b)| m.max((a - b).abs())) / max
        } else {
            f64::INFINITY
        };
        c.holds(
            &format!("C3 {file}"),
            shape_ok && diff <= 1e-12,
            &format!(
                "{} {} elements (want {n_el}), {} unknowns, max |u| {max:.6e}, max |u_file - u_lib| / max |u_lib| = {diff:.3e} (limit <= 1e-12)",
                read_len(file),
                kind.name(),
                ul.len()
            ),
        );
    }
    c.finish();
}

fn read_len(file: &str) -> usize {
    gmsh_solid::read_file(data(file), &opts(&["plate"])).map_or(0, |(m, _)| m.n_elements())
}

// ------------------------------------------------------------------------------------------------------------------ C4

#[test]
fn c4_shells_and_solids_share_one_node_per_point() {
    let mut c = Checks(Vec::new());
    let hex8 = from_mesh(
        &gmsh::read_file(data("gmsh_f1039_hex8_v4.1.msh")).unwrap(),
        &ConvertOptions::default(),
    )
    .unwrap();
    for (file, groups, shared) in [
        ("gmsh_f1039_mixed_v2.2.msh", &["skin", "fin"][..], 3usize),
        ("gmsh_f1039_mixed_v4.1.msh", &["skin", "fin"][..], 3),
        ("gmsh_f1039_gmsh_mixed_v4.1.msh", &["fin"][..], 0),
    ] {
        let (m, rep) = match gmsh_solid::read_file(data(file), &opts(groups)) {
            Ok(x) => x,
            Err(e) => {
                c.holds(&format!("C4 {file}"), false, &format!("refused: {e}"));
                continue;
            }
        };
        let positions: BTreeSet<[u64; 3]> = m.nodes().iter().map(|p| at(*p)).collect();
        let two_nodes = m.nodes().len() - positions.len();
        let mut solid_at: HashMap<[u64; 3], usize> = HashMap::new();
        let mut apart = 0;
        for e in 0..m.n_elements() {
            if m.element_kind(e).is_solid() {
                for &n in m.element_nodes(e) {
                    solid_at.insert(at(m.nodes()[n]), n);
                }
            }
        }
        for e in 0..m.n_elements() {
            if !m.element_kind(e).is_solid() {
                for &n in m.element_nodes(e) {
                    if solid_at.get(&at(m.nodes()[n])).is_some_and(|&s| s != n) {
                        apart += 1;
                    }
                }
            }
        }
        let kinds: Vec<(&str, usize)> = m.blocks().iter().map(|b| (b.kind().name(), b.len())).collect();
        let hand = groups.len() == 2;
        // the file's element counts of the shell groups, from the same file read with the flow reader's grouping
        let file_counts = group_counts(file);
        let sets_ok = groups
            .iter()
            .all(|g| m.element_set(g).map(|s| s.len()) == file_counts.get(*g).copied() && m.surface_set(g).is_none());
        let kinds_ok = if hand {
            kinds == vec![("Hex8", 16), ("Shell4", 8), ("Shell3", 8)]
        } else {
            kinds.len() == 2 && kinds[0].0 == "Tet4" && kinds[1].0 == "Shell3"
        };
        let xmin_ok = if hand {
            m.surface_set("xmin") == hex8.surface_set("xmin") && m.node_set("xmin") == hex8.node_set("xmin")
        } else {
            let faces = m.surface_set("xmin").map_or(0, |s| s.len());
            let nodes: BTreeSet<usize> = m.surface_set_nodes("xmin").unwrap_or_default().into_iter().collect();
            let set: BTreeSet<usize> = m.node_set("xmin").unwrap_or(&[]).iter().copied().collect();
            faces == file_counts.get("xmin").copied().unwrap_or(usize::MAX) && nodes == set && !nodes.is_empty()
        };
        let ok = two_nodes == 0 && apart == 0 && rep.shared_by_position == shared && sets_ok && kinds_ok && xmin_ok;
        c.holds(
            &format!("C4 {file}"),
            ok,
            &format!(
                "blocks {kinds:?}; {} nodes; positions with two nodes {two_nodes}; shell nodes apart from the solid node at \
                 their position {apart}; shared_by_position {} (want {shared}); element sets {:?} (file {:?}); xmin {}",
                m.nodes().len(),
                rep.shared_by_position,
                groups.iter().map(|g| m.element_set(g).map(|s| s.len())).collect::<Vec<_>>(),
                file_counts,
                if xmin_ok { "as the old path" } else { "differs" }
            ),
        );
    }
    c.finish();
}

/// Element counts of the surface groups of a file: its surface elements counted per physical name, read from the text.
fn group_counts(file: &str) -> HashMap<String, usize> {
    let s = std::fs::read_to_string(data(file)).unwrap();
    let lines: Vec<&str> = s.lines().map(|l| l.trim_end_matches('\r')).collect();
    let mut names: HashMap<(i64, i64), String> = HashMap::new();
    let mut i = lines.iter().position(|l| *l == "$PhysicalNames").unwrap() + 2;
    while lines[i] != "$EndPhysicalNames" {
        let w: Vec<&str> = lines[i].splitn(3, ' ').collect();
        names.insert(
            (w[0].parse().unwrap(), w[1].parse().unwrap()),
            w[2].trim_matches('"').to_string(),
        );
        i += 1;
    }
    let mut out: HashMap<String, usize> = HashMap::new();
    let surface = |t: i64| matches!(t, 2 | 3 | 9 | 10 | 16);
    if lines[1].starts_with("2.") {
        let mut i = lines.iter().position(|l| *l == "$Elements").unwrap() + 2;
        while lines[i] != "$EndElements" {
            let w: Vec<i64> = lines[i].split_whitespace().map(|x| x.parse().unwrap()).collect();
            if surface(w[1]) {
                *out.entry(names[&(2, w[3])].clone()).or_default() += 1;
            }
            i += 1;
        }
    } else {
        let mut phys: HashMap<i64, Vec<i64>> = HashMap::new();
        let mut i = lines.iter().position(|l| *l == "$Entities").unwrap() + 1;
        let counts: Vec<usize> = lines[i].split_whitespace().map(|x| x.parse().unwrap()).collect();
        i += 1 + counts[0] + counts[1];
        for _ in 0..counts[2] {
            let w: Vec<f64> = lines[i].split_whitespace().map(|x| x.parse().unwrap()).collect();
            let np = w[7] as usize;
            phys.insert(w[0] as i64, w[8..8 + np].iter().map(|&p| p as i64).collect());
            i += 1;
        }
        let mut i = lines.iter().position(|l| *l == "$Elements").unwrap() + 2;
        while lines[i] != "$EndElements" {
            let w: Vec<i64> = lines[i].split_whitespace().map(|x| x.parse().unwrap()).collect();
            let n = w[3] as usize;
            if w[0] == 2 && surface(w[2]) {
                for p in &phys[&w[1]] {
                    *out.entry(names[&(2, *p)].clone()).or_default() += n;
                }
            }
            i += 1 + n;
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------------------------ C5

type El = (i64, i64, i64, Vec<usize>);

fn msh22(names: &[(i64, i64, &str)], nodes: &[(usize, Vec3)], elems: &[El]) -> String {
    let mut s = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n");
    s += &format!("$PhysicalNames\n{}\n", names.len());
    for (d, t, n) in names {
        s += &format!("{d} {t} \"{n}\"\n");
    }
    s += &format!("$EndPhysicalNames\n$Nodes\n{}\n", nodes.len());
    for (t, p) in nodes {
        s += &format!("{t} {:?} {:?} {:?}\n", p[0], p[1], p[2]);
    }
    s += &format!("$EndNodes\n$Elements\n{}\n", elems.len());
    for (i, (ty, ph, en, tags)) in elems.iter().enumerate() {
        let t: Vec<String> = tags.iter().map(|x| x.to_string()).collect();
        s += &format!("{} {ty} 2 {ph} {en} {}\n", i + 1, t.join(" "));
    }
    s + "$EndElements\n"
}

/// Format 4.1: `ents` are (dim, tag, physical tags); `blocks` (dim, entity, type, elements).
fn msh41(
    names: &[(i64, i64, &str)],
    nodes: &[(usize, Vec3)],
    ents: &[(i64, i64, Vec<i64>)],
    blocks: &[(i64, i64, i64, Vec<Vec<usize>>)],
) -> String {
    let mut s = String::from("$MeshFormat\n4.1 0 8\n$EndMeshFormat\n");
    s += &format!("$PhysicalNames\n{}\n", names.len());
    for (d, t, n) in names {
        s += &format!("{d} {t} \"{n}\"\n");
    }
    let n2 = ents.iter().filter(|e| e.0 == 2).count();
    let n3 = ents.iter().filter(|e| e.0 == 3).count();
    s += &format!("$EndPhysicalNames\n$Entities\n0 0 {n2} {n3}\n");
    for dim in [2, 3] {
        for (_, t, ph) in ents.iter().filter(|e| e.0 == dim) {
            let p: Vec<String> = ph.iter().map(|x| x.to_string()).collect();
            s += &format!("{t} 0 0 0 1 1 1 {} {} 0\n", ph.len(), p.join(" "));
        }
    }
    s += &format!(
        "$EndEntities\n$Nodes\n1 {} 1 {}\n3 1 0 {}\n",
        nodes.len(),
        nodes.len(),
        nodes.len()
    );
    for (t, _) in nodes {
        s += &format!("{t}\n");
    }
    for (_, p) in nodes {
        s += &format!("{:?} {:?} {:?}\n", p[0], p[1], p[2]);
    }
    let total: usize = blocks.iter().map(|b| b.3.len()).sum();
    s += &format!("$EndNodes\n$Elements\n{} {total} 1 {total}\n", blocks.len());
    let mut k = 0;
    for (d, en, ty, es) in blocks {
        s += &format!("{d} {en} {ty} {}\n", es.len());
        for e in es {
            k += 1;
            let t: Vec<String> = e.iter().map(|x| x.to_string()).collect();
            s += &format!("{k} {}\n", t.join(" "));
        }
    }
    s + "$EndElements\n"
}

/// The tetrahedron (0,0,0), (1,0,0), (0,1,0), (0,0,1) as nodes 1 to 4, and extra nodes 5 to 30 off it.
fn tet_nodes() -> Vec<(usize, Vec3)> {
    let mut v = vec![
        (1, [0.0, 0.0, 0.0]),
        (2, [1.0, 0.0, 0.0]),
        (3, [0.0, 1.0, 0.0]),
        (4, [0.0, 0.0, 1.0]),
    ];
    for t in 5..=30 {
        v.push((t, [3.0 + t as f64, 0.0, 0.0]));
    }
    v
}

#[test]
fn c5_refusals_name_the_group_and_the_count() {
    let mut c = Checks(Vec::new());
    let nodes = tet_nodes();
    let solid_skin = [(3, 1, "solid"), (2, 2, "skin")];
    let tet: El = (4, 1, 1, vec![1, 2, 3, 4]);
    let refused: Vec<(&str, String, Vec<&str>, Vec<&str>)> = vec![
        (
            "a 6-node triangle in a shell group",
            msh22(
                &solid_skin,
                &nodes,
                &[
                    tet.clone(),
                    (2, 2, 2, vec![1, 2, 3]),
                    (2, 2, 2, vec![1, 3, 4]),
                    (2, 2, 2, vec![2, 3, 4]),
                    (9, 2, 2, vec![1, 2, 4, 5, 6, 7]),
                ],
            ),
            vec!["skin"],
            vec!["skin", "1 quadratic"],
        ),
        (
            "two 6-node triangles and an 8-node quadrilateral in a shell group",
            msh22(
                &solid_skin,
                &nodes,
                &[
                    tet.clone(),
                    (9, 2, 2, vec![1, 2, 4, 5, 6, 7]),
                    (9, 2, 2, vec![1, 3, 4, 8, 9, 10]),
                    (16, 2, 2, vec![11, 12, 13, 14, 15, 16, 17, 18]),
                ],
            ),
            vec!["skin"],
            vec!["skin", "3 quadratic"],
        ),
        (
            "2 surface elements in no physical group (format 2.2)",
            msh22(
                &solid_skin,
                &nodes,
                &[
                    tet.clone(),
                    (2, 2, 2, vec![2, 3, 4]),
                    (2, 0, 5, vec![1, 2, 3]),
                    (2, 0, 5, vec![1, 3, 4]),
                ],
            ),
            vec!["skin"],
            vec!["entity_2_5", "2 surface elements"],
        ),
        (
            "1 volume element in no physical group (format 4.1)",
            msh41(
                &[(2, 2, "skin")],
                &nodes[..4],
                &[(2, 1, vec![2]), (3, 1, vec![])],
                &[(3, 1, 4, vec![vec![1, 2, 3, 4]]), (2, 1, 2, vec![vec![2, 3, 4]])],
            ),
            vec!["skin"],
            vec!["entity_3_1", "1 volume elements"],
        ),
        (
            "a name in two dimensions",
            msh22(
                &[(3, 1, "part"), (2, 1, "part"), (2, 2, "skin")],
                &nodes,
                &[
                    tet.clone(),
                    (2, 1, 1, vec![1, 2, 3]),
                    (2, 1, 1, vec![1, 3, 4]),
                    (2, 2, 2, vec![2, 3, 4]),
                ],
            ),
            vec!["skin"],
            vec!["part", "2 surface elements", "1 volume elements"],
        ),
        (
            "a shell group named twice",
            msh22(&solid_skin, &nodes, &[tet.clone(), (2, 2, 2, vec![2, 3, 4])]),
            vec!["skin", "skin"],
            vec!["skin", "named twice"],
        ),
        (
            "a shell group that is no surface group",
            msh22(&solid_skin, &nodes, &[tet.clone(), (2, 2, 2, vec![2, 3, 4])]),
            vec!["solid"],
            vec!["solid", "is no physical surface group"],
        ),
        (
            "a surface element in two shell groups (format 4.1)",
            msh41(
                &[(3, 1, "solid"), (2, 2, "skin"), (2, 3, "fin")],
                &nodes[..4],
                &[(2, 1, vec![2, 3]), (3, 1, vec![1])],
                &[(3, 1, 4, vec![vec![1, 2, 3, 4]]), (2, 1, 2, vec![vec![2, 3, 4]])],
            ),
            vec!["skin", "fin"],
            vec!["1 surface elements", "both shell groups", "skin", "fin"],
        ),
        (
            "a mid-edge node moved onto another edge's midpoint",
            msh22(
                &[(3, 1, "solid")],
                &[
                    (1, [0.0, 0.0, 0.0]),
                    (2, [1.0, 0.0, 0.0]),
                    (3, [0.0, 1.0, 0.0]),
                    (4, [0.0, 0.0, 1.0]),
                    (5, [0.0, 0.5, 0.0]),
                    (6, [0.5, 0.5, 0.0]),
                    (7, [0.0, 0.5, 0.0]),
                    (8, [0.0, 0.0, 0.5]),
                    (9, [0.0, 0.5, 0.5]),
                    (10, [0.5, 0.0, 0.5]),
                ],
                &[(11, 1, 1, vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10])],
            ),
            vec![],
            vec!["element 0", "matched"],
        ),
        (
            "Tet4 and Tet10 mixed",
            msh22(
                &[(3, 1, "solid")],
                &[
                    (1, [0.0, 0.0, 0.0]),
                    (2, [1.0, 0.0, 0.0]),
                    (3, [0.0, 1.0, 0.0]),
                    (4, [0.0, 0.0, 1.0]),
                    (5, [1.0, 1.0, 1.0]),
                    (6, [0.5, 0.5, 0.0]),
                    (7, [0.0, 0.5, 0.5]),
                    (8, [0.5, 0.0, 0.5]),
                    (9, [1.0, 0.5, 0.5]),
                    (10, [0.5, 1.0, 0.5]),
                    (11, [0.5, 0.5, 1.0]),
                ],
                &[
                    (4, 1, 1, vec![1, 2, 3, 4]),
                    (11, 1, 1, vec![2, 3, 4, 5, 6, 7, 8, 10, 11, 9]),
                ],
            ),
            vec![],
            vec!["1 of type 4", "1 of type 11", "Tet10", "counts"],
        ),
        (
            "a 27-node hexahedron",
            {
                let mut nd: Vec<(usize, Vec3)> = vec![
                    (1, [0.0, 0.0, 0.0]),
                    (2, [1.0, 0.0, 0.0]),
                    (3, [1.0, 1.0, 0.0]),
                    (4, [0.0, 1.0, 0.0]),
                    (5, [0.0, 0.0, 1.0]),
                    (6, [1.0, 0.0, 1.0]),
                    (7, [1.0, 1.0, 1.0]),
                    (8, [0.0, 1.0, 1.0]),
                ];
                for t in 9..=27 {
                    nd.push((t, [0.5, 0.5, 0.01 * t as f64]));
                }
                msh22(&[(3, 1, "solid")], &nd, &[(12, 1, 1, (1..=27).collect())])
            },
            vec![],
            vec!["type 12"],
        ),
    ];
    let mut n_ok = 0;
    let n = refused.len();
    for (what, text_of_file, groups, words) in &refused {
        let r = gmsh_solid::read_bytes(text_of_file.as_bytes(), &opts(groups));
        let (ok, msg) = match &r {
            Err(e) => {
                let m = e.to_string();
                (words.iter().all(|w| m.contains(w)), m)
            }
            Ok(_) => (false, "read".into()),
        };
        n_ok += usize::from(ok);
        c.holds(&format!("C5 refused: {what}"), ok, &msg);
    }
    // controls that read
    let mut k_ok = 0;
    let quad_not_shell = msh22(
        &[(3, 1, "solid"), (2, 2, "skin"), (2, 3, "edge")],
        &nodes,
        &[tet.clone(), (2, 2, 2, vec![2, 3, 4]), (9, 3, 3, vec![1, 2, 4, 5, 6, 7])],
    );
    let r = gmsh_solid::read_bytes(quad_not_shell.as_bytes(), &opts(&["skin"]));
    let ok = r
        .as_ref()
        .is_ok_and(|(m, _)| m.surface_set("edge").is_some_and(|s| s.len() == 1) && m.element_set("skin").is_some());
    k_ok += usize::from(ok);
    c.holds(
        "C5 control: a 6-node triangle in a group that is not a shell group reads",
        ok,
        &format!("{:?}", r.as_ref().err()),
    );
    let no_group = msh22(
        &solid_skin,
        &nodes,
        &[
            tet.clone(),
            (2, 2, 2, vec![2, 3, 4]),
            (2, 0, 5, vec![1, 2, 3]),
            (2, 0, 5, vec![1, 3, 4]),
        ],
    );
    let r = gmsh_solid::read_bytes(no_group.as_bytes(), &opts(&[]));
    let ok = r.is_ok();
    k_ok += usize::from(ok);
    c.holds(
        "C5 control: the no-group file reads without shell groups",
        ok,
        &format!("{:?}", r.err()),
    );
    c.holds(
        "C5",
        n_ok == n && k_ok == 2,
        &format!("{n_ok} of {n} refused with their words; {k_ok} of 2 controls read"),
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------- C6, D1

fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// The digests of the old path for one file: the `Debug` text of `gmsh::read_bytes_with_report` (mesh and report, or the
/// error) and of `from_mesh` of that mesh (the SolidMesh or the error; the error text of the read when it is refused).
fn old_path_digests(path: &Path) -> (u64, u64) {
    let data = std::fs::read(path).unwrap();
    let flow = rcfd_io::gmsh::read_bytes_with_report(&data);
    let solid = match &flow {
        // The block of the SolidMesh holds its property and shell orientation in one `setup` field since the block
        // refactor; the text is put back in the field layout the digests were recorded with (no value changes).
        Ok((m, _)) => format!("{:?}", rcfd_fem::convert::from_mesh(m, &ConvertOptions::default()))
            .replace("setup: Plain(None)", "property: None, shell_orientation: None"),
        Err(e) => format!("read refused: {e:?}"),
    };
    (fnv(&format!("{flow:?}")), fnv(&solid))
}

/// The 32 files of d2bcbae8 with their digests, from `gmsh_f1039_old_path_digests.tsv`.
fn base_files() -> Vec<(String, u64, u64)> {
    std::fs::read_to_string(data("gmsh_f1039_old_path_digests.tsv"))
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let w: Vec<&str> = l.split('\t').collect();
            (
                w[0].to_string(),
                u64::from_str_radix(w[1], 16).unwrap(),
                u64::from_str_radix(w[2], 16).unwrap(),
            )
        })
        .collect()
}

#[test]
fn c6_new_reader_without_shell_groups_gives_the_old_path() {
    let mut c = Checks(Vec::new());
    let files = base_files();
    let (mut equal_n, mut refused_n) = (0, 0);
    for (name, _, _) in &files {
        let bytes = std::fs::read(data(name)).unwrap();
        let old: Result<SolidMesh, String> = match gmsh::read_bytes(&bytes) {
            Ok(m) => from_mesh(&m, &ConvertOptions::default()).map_err(|e| e.to_string()),
            Err(e) => Err(text(&e)),
        };
        let new = gmsh_solid::read_bytes(&bytes, &opts(&[]))
            .map(|x| x.0)
            .map_err(|e| text(&e));
        let ok = match (&old, &new) {
            (Ok(a), Ok(b)) => {
                equal_n += usize::from(equal(a, b));
                equal(a, b)
            }
            (Err(a), Err(b)) => {
                refused_n += usize::from(a == b);
                a == b
            }
            _ => false,
        };
        c.holds(
            &format!("C6 {name}"),
            ok,
            &match (&old, &new) {
                (Ok(a), _) => format!("{} nodes, {} elements", a.nodes().len(), a.n_elements()),
                (Err(a), Err(b)) => format!("both refused: {a} / {b}"),
                (Err(a), Ok(_)) => format!("old refused ({a}), new read"),
            },
        );
    }
    c.holds(
        "C6",
        equal_n + refused_n == files.len(),
        &format!("{equal_n} equal and {refused_n} refused alike of {} files", files.len()),
    );
    c.finish();
}

#[test]
fn d1_old_path_digests() {
    let mut c = Checks(Vec::new());
    let files = base_files();
    let mut same = 0;
    for (name, a, b) in &files {
        let (x, y) = old_path_digests(&data(name));
        same += usize::from(x == *a && y == *b);
        c.holds(
            &format!("D1 {name}"),
            x == *a && y == *b,
            &format!("{x:016x} {y:016x} (d2bcbae8: {a:016x} {b:016x})"),
        );
    }
    c.holds(
        "D1",
        same == files.len() && files.len() == 32,
        &format!("{same} of {} equal", files.len()),
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------------ R1

/// The node count a file's `$Nodes` header gives.
fn file_node_count(file: &str) -> usize {
    let s = std::fs::read_to_string(data(file)).unwrap();
    let lines: Vec<&str> = s.lines().collect();
    let i = lines.iter().position(|l| l.trim_end() == "$Nodes").unwrap();
    let w: Vec<usize> = lines[i + 1].split_whitespace().map(|x| x.parse().unwrap()).collect();
    if w.len() == 1 {
        w[0]
    } else {
        w[1]
    }
}

#[test]
fn r1_gmsh_written_quadratic_files_put_mid_nodes_on_their_edges() {
    let mut c = Checks(Vec::new());
    for (file, kind) in [
        ("gmsh_f1039_gmsh_tet10_v2.2.msh", ElementKind::Tet10),
        ("gmsh_f1039_gmsh_tet10_v4.1.msh", ElementKind::Tet10),
        ("gmsh_f1039_gmsh_hex20_v4.1.msh", ElementKind::Hex20),
    ] {
        let (m, _) = match gmsh_solid::read_file(data(file), &opts(&[])) {
            Ok(x) => x,
            Err(e) => {
                c.holds(&format!("R1 {file}"), false, &format!("refused: {e}"));
                continue;
            }
        };
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in m.nodes() {
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
        let d = (0..3).map(|i| (hi[i] - lo[i]).powi(2)).sum::<f64>().sqrt();
        let nc = kind.corners();
        let mut worst = 0.0f64;
        for e in 0..m.n_elements() {
            let conn = m.element_nodes(e);
            for (k, [a, b]) in kind.edges().iter().enumerate() {
                let (pa, pb, x) = (m.nodes()[conn[*a]], m.nodes()[conn[*b]], m.nodes()[conn[nc + k]]);
                for i in 0..3 {
                    worst = worst.max((x[i] - 0.5 * (pa[i] + pb[i])).abs() / d);
                }
            }
        }
        let blocks_ok = m.blocks().len() == 1 && m.blocks()[0].kind() == kind;
        let count = file_node_count(file);
        c.holds(
            &format!("R1 {file}"),
            blocks_ok && m.nodes().len() == count && worst <= 1e-12,
            &format!(
                "{} {} elements; {} nodes (file {count}); max |x_mid - midpoint| / d = {worst:.3e} (limit <= 1e-12), d = {d:.6}",
                m.n_elements(),
                m.blocks().first().map_or("-", |b| b.kind().name()),
                m.nodes().len()
            ),
        );
    }
    c.finish();
}
