//! F-1770 (ADR 1826), a body split into two, written and read again. A: volumes; B: areas, normals, nodes on the
//! surface; C: the two sides; D: the rim; F: a mesh that follows the surface; G: ten-node cells; H: names; J: slivers;
//! K: refusals; L: a surface from a file; P: time; T: the parts of a divided face; U: faces in several groups; V: a
//! cylinder through curved outsides. Every value is printed.

use rcfd_core::vec3::{cross, dot, norm, sub, unit, Vec3};
use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::convert::from_mesh;
use rcfd_fem::mesh::{FaceRef, SolidMesh};
use rcfd_io::solid_split::{split, SplitReport, SplitRequest};
use rcfd_io::{gmsh, gmsh_solid, gmsh_write};
use rcfd_mesh::body_split::{ClosedSurface, CutSurface};
use rcfd_mesh::surface::TriSurface;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;

const RADIUS: f64 = 0.31;
const DEPTH: f64 = 0.57;
const CENTRE: [f64; 2] = [0.51, 0.47];

fn at_most(name: &str, value: f64, limit: f64) {
    println!("{name}: {value:.3e} (limit <= {limit:e})");
    assert!(value <= limit, "{name}: {value:e} is above {limit:e}");
}

/// `mesh` with other places for its nodes, and its sets.
fn with_nodes(mesh: &SolidMesh, place: impl Fn(usize, Vec3) -> Vec3) -> SolidMesh {
    let nodes = mesh.nodes().iter().enumerate().map(|(i, &p)| place(i, p)).collect();
    let mut out = SolidMesh::new(nodes).unwrap();
    for b in mesh.blocks() {
        out.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for n in mesh.surface_set_names() {
        out.add_surface_set(n, mesh.surface_set(n).unwrap().to_vec()).unwrap();
    }
    out
}

/// The unit cube of `n` x `n` x `n` boxes of six tetrahedra, its inner nodes shifted by up to 0.2 of a box.
fn free(n: usize, mut seed: u64) -> SolidMesh {
    let cube = tet_box([0.0; 3], [1.0; 3], [n; 3]).unwrap();
    assert_eq!(cube.n_elements(), 6 * n * n * n);
    let mut shift = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        0.4 * ((seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5) / n as f64
    };
    let shifts: Vec<Vec3> = cube.nodes().iter().map(|_| [shift(), shift(), shift()]).collect();
    with_nodes(&cube, |i, p| {
        let inner = p.iter().all(|c| *c > 1e-9 && *c < 1.0 - 1e-9);
        if inner {
            [0, 1, 2].map(|k| p[k] + shifts[i][k])
        } else {
            p
        }
    })
}

fn cylinder(centre: [f64; 2], radius: f64) -> CutSurface {
    CutSurface::Cylinder {
        origin: [centre[0], centre[1], 0.0],
        axis: [0.0, 0.0, 1.0],
        radius,
    }
}

fn above(z: f64) -> CutSurface {
    CutSurface::Plane {
        origin: [0.0, 0.0, z],
        normal: [0.0, 0.0, 1.0],
    }
}

fn below(z: f64) -> CutSurface {
    CutSurface::Plane {
        origin: [0.0, 0.0, z],
        normal: [0.0, 0.0, -1.0],
    }
}

fn request(name: &str, surfaces: Vec<(&str, CutSurface)>) -> SplitRequest {
    SplitRequest {
        body: None,
        name: name.into(),
        surfaces: surfaces.into_iter().map(|(n, s)| (n.to_string(), s)).collect(),
    }
}

fn pocket() -> SplitRequest {
    request(
        "plug",
        vec![("side", cylinder(CENTRE, RADIUS)), ("floor", above(1.0 - DEPTH))],
    )
}

/// The split mesh as a file gives it back, which is the one written, and the report.
fn done(mesh: &SolidMesh, r: &SplitRequest) -> (SolidMesh, SplitReport) {
    let (out, report) = split(mesh, &[], r).unwrap();
    let text = gmsh_write::to_string(&out).unwrap();
    let (back, _) = gmsh_solid::read_bytes_with_prisms(text.as_bytes(), &Default::default()).unwrap();
    let places = |m: &SolidMesh, e: usize| -> BTreeSet<[u64; 3]> {
        m.element_nodes(e)
            .iter()
            .map(|&n| m.nodes()[n].map(|c| (c + 0.0).to_bits()))
            .collect()
    };
    assert_eq!(out.n_elements(), back.n_elements());
    assert_eq!(out.nodes().len(), back.nodes().len());
    for e in 0..out.n_elements() {
        assert_eq!(places(&out, e), places(&back, e), "cell {e}");
    }
    for n in out.element_set_names() {
        assert_eq!(out.element_set(n), back.element_set(n), "{n}");
    }
    let names = |m: &SolidMesh| -> Vec<String> {
        m.surface_set_names()
            .filter(|n| *n != "all")
            .map(String::from)
            .collect()
    };
    assert_eq!(names(&out), names(&back));
    (back, report)
}

fn area(m: &SolidMesh, set: &str) -> f64 {
    m.surface_set(set).unwrap().iter().map(|&f| m.face_area(f)).sum()
}

fn volume(m: &SolidMesh, set: &str) -> f64 {
    m.element_set(set).unwrap().iter().map(|&e| m.element_volume(e)).sum()
}

fn corners(m: &SolidMesh, f: FaceRef) -> Vec<usize> {
    let mut n = m.face_nodes(f);
    n.truncate(m.element_kind(f.element).corners_of_face(f.face));
    n
}

/// C: no node in both bodies, and the faces of each pair of names lie on each other to the last bit.
fn two_sides(m: &SolidMesh, new: &str, old: &str) {
    let of = |set: &str| -> BTreeSet<usize> {
        m.element_set(set)
            .unwrap()
            .iter()
            .flat_map(|&e| m.element_nodes(e).to_vec())
            .collect()
    };
    assert!(of(new).is_disjoint(&of(old)), "a node is in both bodies");
    let mut pairs = 0;
    for n in m.surface_set_names().filter(|n| n.starts_with(&format!("{new}."))) {
        if m.surface_set(&n[new.len() + 1..]).is_some() {
            continue; // the part of an old face
        }
        let other = n.replacen(new, old, 1);
        let face = |f: &FaceRef| -> (BTreeSet<[u64; 3]>, Vec3) {
            let p = m
                .face_nodes(*f)
                .iter()
                .map(|&n| m.nodes()[n].map(|c| (c + 0.0).to_bits()))
                .collect();
            (p, m.face_area_vector(*f))
        };
        let a: BTreeMap<_, _> = m.surface_set(n).unwrap().iter().map(face).collect();
        let b: BTreeMap<_, _> = m.surface_set(&other).unwrap().iter().map(face).collect();
        assert_eq!(a.len(), m.surface_set(n).unwrap().len());
        assert!(a.keys().eq(b.keys()), "{n} and {other} differ");
        for (k, v) in &a {
            assert!(
                dot(*v, b[k]) < 0.0,
                "two faces of {n} and {other} do not look at each other"
            );
        }
        let nodes = m.surface_set_nodes(n).unwrap().len();
        assert_eq!(nodes, m.surface_set_nodes(&other).unwrap().len());
        pairs += a.len();
    }
    println!("C {new} and {old}: {pairs} pairs of faces, equal to the last bit");
    assert!(pairs > 0);
}

#[test]
fn a_b_c_d_a_pocket_cut_out_of_a_mesh_that_does_not_follow_it() {
    let exact = PI * RADIUS * RADIUS * DEPTH;
    let mut off = Vec::new();
    for (n, limit) in [(8, 0.03), (16, 0.01)] {
        let (m, r) = done(&free(n, 1), &pocket());
        println!("{n}: {r:?}");
        let (plug, body) = (volume(&m, "plug"), volume(&m, "body"));
        at_most(&format!("A {n} sum"), (plug + body - 1.0).abs(), 1e-12);
        assert!(plug < exact, "flat faces in a round hole make it smaller");
        off.push((exact - plug) / exact);
        at_most(&format!("A {n} plug"), off[off.len() - 1], limit);
        let told = (r.bodies[0].volume - plug).abs() + (r.bodies[1].volume - body).abs();
        at_most(&format!("A {n} told"), told, 1e-12);
        assert_eq!([r.bodies[0].pieces, r.bodies[1].pieces], [1, 1]);
        two_sides(&m, "plug", "body");

        // D: nothing in "edge", and the rim is one closed line
        let sets: Vec<&str> = m.surface_set_names().filter(|n| n.contains('.')).collect();
        assert_eq!(
            sets,
            [
                "body.floor",
                "body.side",
                "body.zmax",
                "plug.floor",
                "plug.side",
                "plug.zmax"
            ]
        );
        let edges = |set: &str| -> BTreeSet<(usize, usize)> {
            let faces = m.surface_set(set).unwrap().iter().map(|&f| corners(&m, f));
            faces
                .flat_map(|f| [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])])
                .map(|(a, b)| (a.min(b), a.max(b)))
                .collect()
        };
        let rim: Vec<(usize, usize)> = edges("plug.side").intersection(&edges("plug.floor")).copied().collect();
        let mut next: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for &(a, b) in &rim {
            next.entry(a).or_default().push(b);
            next.entry(b).or_default().push(a);
        }
        assert!(next.values().all(|v| v.len() == 2), "the rim has ends");
        let (mut before, mut here, mut length) = (usize::MAX, rim[0].0, 0);
        loop {
            let to = next[&here].iter().copied().find(|n| *n != before).unwrap();
            (before, here, length) = (here, to, length + 1);
            if here == rim[0].0 {
                break;
            }
        }
        println!("D {n}: the rim has {length} edges");
        assert_eq!(length, rim.len());

        // B
        if n == 16 {
            let (side, floor) = (2.0 * PI * RADIUS * DEPTH, PI * RADIUS * RADIUS);
            at_most("B side", (area(&m, "plug.side") - side).abs() / side, 0.01);
            at_most("B floor", (area(&m, "plug.floor") - floor).abs() / floor, 0.01);
            let (mut turned, mut away) = (0.0f64, 0.0f64);
            for (set, s) in [
                ("plug.side", cylinder(CENTRE, RADIUS)),
                ("plug.floor", above(1.0 - DEPTH)),
            ] {
                for &f in m.surface_set(set).unwrap() {
                    let p: Vec<Vec3> = m.face_nodes(f).iter().map(|&n| m.nodes()[n]).collect();
                    let middle = [0, 1, 2].map(|k| p.iter().map(|p| p[k]).sum::<f64>() / p.len() as f64);
                    let c = dot(unit(m.face_area_vector(f)), s.distance(middle).1);
                    turned = turned.max(c.clamp(-1.0, 1.0).acos().to_degrees());
                    away = p.iter().map(|&p| s.value(p).abs()).fold(away, f64::max);
                }
            }
            at_most("B normals, degrees", turned, 30.0);
            at_most("B nodes off the surface", away, 1e-10);
        }
    }
    println!("A falls by {:.2} (limit >= 2.5)", off[0] / off[1]);
    assert!(off[0] / off[1] >= 2.5);
}

/// A quarter of a cylinder between the radii 1 and 2, 1 long.
fn round(flat: &SolidMesh) -> SolidMesh {
    with_nodes(flat, |_, p| [p[0] * p[1].cos(), p[0] * p[1].sin(), p[2]])
}

#[test]
fn f_a_mesh_that_follows_the_cylinder() {
    let (lo, size, n) = ([1.0, 0.0, 0.0], [1.0, PI / 2.0, 1.0], [4, 12, 3]);
    let tets = round(&tet_box(lo, size, n).unwrap());
    let meshes = [
        ("four-node", tets.clone()),
        ("ten-node", upgrade_to_tet10(&tets).unwrap().0),
        ("hexahedra", round(&hex_box(lo, size, n).unwrap())),
    ];
    for (name, mesh) in meshes {
        let (m, r) = done(&mesh, &request("core", vec![("fit", cylinder([0.0; 2], 1.5))]));
        println!("F {name}: {r:?}");
        assert_eq!((r.moved_nodes, r.cut_edges, r.repairs), (0, 0, 0));
        let cells = |m: &SolidMesh| -> Vec<BTreeSet<[u64; 3]>> {
            let place = |n: &usize| m.nodes()[*n].map(|c| (c + 0.0).to_bits());
            let kind = m.element_kind(0);
            let mut c: Vec<_> = (0..m.n_elements())
                .map(|e| m.element_nodes(e)[..kind.corners()].iter().map(place).collect())
                .collect();
            c.sort();
            c
        };
        assert_eq!(cells(&mesh), cells(&m), "{name}");
        assert_eq!(m.element_set("core").unwrap().len() * 2, m.n_elements());
        two_sides(&m, "core", "body");
        for &n in &m.surface_set_nodes("core.fit").unwrap() {
            let p = m.nodes()[n];
            assert!((p[0].hypot(p[1]) - 1.5).abs() <= 1e-10, "{name}: {p:?}");
        }
    }
}

#[test]
fn g_ten_node_cells() {
    let mesh = upgrade_to_tet10(&free(8, 1)).unwrap().0;
    let (m, r) = done(&mesh, &pocket());
    println!("G {r:?}");
    let exact = PI * RADIUS * RADIUS * DEPTH;
    at_most("G volume of the plug", (volume(&m, "plug") - exact).abs() / exact, 1e-3);
    println!("G volume off {:.3e}", (volume(&m, "plug") - exact) / exact);
    for e in 0..m.n_elements() {
        assert!(m.jacobians_at_nodes(e).iter().all(|j| *j > 0.0), "cell {e}");
    }
    at_most("G sum", (volume(&m, "plug") + volume(&m, "body") - 1.0).abs(), 1e-12);
    let mut away = 0.0f64;
    for (set, s) in [
        ("plug.side", cylinder(CENTRE, RADIUS)),
        ("plug.floor", above(1.0 - DEPTH)),
    ] {
        let nodes = m.surface_set_nodes(set).unwrap();
        away = nodes.iter().map(|&n| s.value(m.nodes()[n]).abs()).fold(away, f64::max);
    }
    at_most("G nodes off the surface", away, 1e-10);
    two_sides(&m, "plug", "body");

    // cells too large for the radius: bent along with the face, or refused with the place, never inside out
    let coarse = upgrade_to_tet10(&free(6, 1)).unwrap().0;
    let (mut made, mut not) = (0, 0);
    for radius in (4..30).map(|i| 0.01 * f64::from(i)) {
        let hole = request("pin", vec![("side", cylinder(CENTRE, radius)), ("floor", above(0.45))]);
        match split(&coarse, &[], &hole) {
            Ok((m, _)) => {
                made += 1;
                for e in 0..m.n_elements() {
                    assert!(m.jacobians_at_nodes(e).iter().all(|j| *j > 0.0), "{radius}: cell {e}");
                }
            }
            Err(e) => {
                not += 1;
                println!("G radius {radius:.2} refused: {e}");
                let e = e.to_string();
                let known = [
                    "turns a ten-node cell inside out at (",
                    "do not split the body",
                    "a flat cell",
                ];
                assert!(known.iter().any(|k| e.contains(k)), "{e}");
            }
        }
    }
    println!("G coarse: {made} made, {not} refused");
    assert!(made > 0);

    // a curved outside: the middle nodes on the radii of their ends, cut at a height between two layers
    let flat = tet_box([1.0, 0.0, 0.0], [1.0, PI / 2.0, 1.0], [3, 8, 4]).unwrap();
    let (ten, middles) = upgrade_to_tet10(&round(&flat)).unwrap();
    let arc: BTreeMap<usize, f64> = middles
        .iter()
        .map(|m| {
            (
                m.node,
                0.5 * m
                    .ends
                    .iter()
                    .map(|&n| ten.nodes()[n][0].hypot(ten.nodes()[n][1]))
                    .sum::<f64>(),
            )
        })
        .collect();
    let mesh = with_nodes(&ten, |i, p| {
        let k = arc.get(&i).map_or(1.0, |r| r / p[0].hypot(p[1]));
        [p[0] * k, p[1] * k, p[2]]
    });
    let (m, r) = done(&mesh, &request("top", vec![("cut", above(0.4))]));
    println!("G curved {r:?}");
    assert!(r.cut_edges + r.moved_nodes > 0);
    let bits = |p: &Vec3| p.map(|c| (c + 0.0).to_bits());
    let now: BTreeSet<[u64; 3]> = m.nodes().iter().map(bits).collect();
    // nothing within a layer of the cut is asked for
    let far = |p: &&Vec3| (p[2] - 0.4).abs() > 0.3 && (p[0].hypot(p[1]) - 2.0).abs() < 1e-9;
    let (all, kept) = (mesh.nodes().iter().filter(far).count(), mesh.nodes().iter().filter(far));
    let kept = kept.filter(|p| now.contains(&bits(p))).count();
    println!("G {kept} of {all} nodes on the curved outside as before");
    assert!(all > 0 && kept == all);
    let (a, b): (f64, f64) = (
        volume(&m, "top") + volume(&m, "body"),
        (0..mesh.n_elements()).map(|e| mesh.element_volume(e)).sum(),
    );
    println!("G curved volume before {b:.9}, after {a:.9}");
}

#[test]
fn h_names_and_a_body_that_is_not_split() {
    let mut mesh = free(8, 2);
    let low = |e: &usize| mesh.element_nodes(*e).iter().all(|&n| cube_layer(n, 8) <= 2);
    let (base, block): (Vec<usize>, Vec<usize>) = (0..mesh.n_elements()).partition(low);
    mesh.add_element_set("base", base.clone()).unwrap();
    mesh.add_element_set("block", block).unwrap();
    let mut r = pocket();
    assert!(split(&mesh, &[], &r)
        .unwrap_err()
        .to_string()
        .contains("say which body to split: base, block"));
    r.body = Some("block".into());
    let (m, r) = done(&mesh, &r);
    let sets: Vec<&str> = m.element_set_names().filter(|n| *n != "all").collect();
    assert_eq!(sets, ["base", "block", "plug"]);
    assert_eq!(m.element_set("base").unwrap().len(), base.len());
    let sum: usize = sets.iter().map(|s| m.element_set(s).unwrap().len()).sum();
    assert_eq!(sum, m.n_elements());
    let was: f64 = base.iter().map(|&e| mesh.element_volume(e)).sum();
    at_most("H base", (volume(&m, "base") - was).abs(), 1e-12);
    at_most(
        "H sum",
        (sets.iter().map(|s| volume(&m, s)).sum::<f64>() - 1.0).abs(),
        1e-12,
    );
    for side in ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"] {
        at_most(&format!("H {side}"), (area(&m, side) - 1.0).abs(), 1e-12);
    }
    let plug: BTreeSet<usize> = m.element_set("plug").unwrap().iter().copied().collect();
    let top = m.surface_set("zmax").unwrap();
    let on_plug = top.iter().filter(|f| plug.contains(&f.element)).count();
    // T: the parts of the face that is cut in two, which the file gives back beside the whole
    let parts = ["plug.zmax", "block.zmax"].map(|n| m.surface_set(n).unwrap());
    assert_eq!(parts[0].len(), on_plug);
    assert_eq!(parts[0].len() + parts[1].len(), top.len());
    assert!(parts[0].iter().all(|f| plug.contains(&f.element)) && parts[1].iter().all(|f| !plug.contains(&f.element)));
    at_most(
        "T parts",
        (area(&m, "plug.zmax") + area(&m, "block.zmax") - 1.0).abs(),
        1e-12,
    );
    assert_eq!(r.divided.len(), 1);
    assert_eq!(
        (r.divided[0].name.as_str(), &r.divided[0].parts[0]),
        ("zmax", &"plug.zmax".to_string())
    );
    assert_eq!(
        m.node_set("plug.zmax").unwrap(),
        m.surface_set_nodes("plug.zmax").unwrap()
    );
    // a second split keeps all of them
    let mut again = request("ring", vec![("bore", cylinder(CENTRE, 0.2))]);
    again.body = Some("plug".into());
    let (twice, r) = done(&m, &again);
    println!("T {:?}", r.divided);
    for n in [
        "zmax",
        "plug.zmax",
        "block.zmax",
        "ring.zmax",
        "ring.plug.zmax",
        "plug.plug.zmax",
        "plug.side",
    ] {
        assert!(twice.surface_set(n).is_some(), "{n} is lost");
    }
    at_most(
        "T twice",
        (area(&twice, "plug.zmax") - area(&m, "plug.zmax")).abs(),
        1e-12,
    );
    println!("H zmax: {on_plug} of {} faces on the plug", top.len());
    assert!(on_plug > 0 && on_plug < top.len());
    two_sides(&m, "plug", "block");
    // the two bodies still share the nodes between them
    let of = |s: &str| -> BTreeSet<usize> {
        m.element_set(s)
            .unwrap()
            .iter()
            .flat_map(|&e| m.element_nodes(e).to_vec())
            .collect()
    };
    assert!(of("base").intersection(&of("block")).count() >= 81);
}

/// The layer of node `n` of a box of `cells` cells a side, numbered with x first.
fn cube_layer(n: usize, cells: usize) -> usize {
    n / ((cells + 1) * (cells + 1))
}

#[test]
fn j_slivers() {
    // one inner node pressed towards a face of a cell, far from the cut
    let cube = tet_box([0.0; 3], [1.0; 3], [4; 3]).unwrap();
    let node = 1 + 5 * (1 + 5);
    assert_eq!(cube.nodes()[node], [0.25; 3]);
    let pressed = with_nodes(&cube, |i, p| if i == node { [0.25, 0.25, 0.005] } else { p });
    let (_, r) = done(&pressed, &request("top", vec![("cut", above(0.75))]));
    println!("J before: {r:?}");
    assert!(r.slivers == 0 && r.slivers_before > 0);

    // a plane so near to the bottom, whose nodes cannot move, that the cells between are flat
    let thin = |z: f64| {
        let mut plane = request("slab", vec![("cut", above(z))]);
        if let CutSurface::Plane { normal, .. } = &mut plane.surfaces[0].1 {
            normal[2] = -1.0;
        }
        plane
    };
    let (m, r) = done(&cube, &thin(0.005));
    println!("J thin: {r:?}");
    let s = &r.worst_slivers[0];
    assert!(r.slivers > 0 && s.quality < 0.1 && s.body == "slab");
    assert!(m.element_set("slab").unwrap().contains(&(s.cell - 1)));
    at_most(
        "J volume",
        (m.element_volume(s.cell - 1) - s.volume).abs() / s.volume,
        1e-12,
    );
    let p: Vec<Vec3> = m.element_nodes(s.cell - 1).iter().map(|&n| m.nodes()[n]).collect();
    let middle = [0, 1, 2].map(|k| p.iter().map(|p| p[k]).sum::<f64>() / 4.0);
    at_most("J place", norm(sub(middle, s.at)), 1e-12);
    let mut edges: Vec<f64> = (0..4)
        .flat_map(|i| (0..i).map(move |j| (i, j)))
        .map(|(i, j)| norm(sub(p[i], p[j])))
        .collect();
    edges.sort_by(f64::total_cmp);
    assert_eq!([edges[0], edges[5]], s.edges);
    let flat = split(&cube, &[], &thin(0.0001)).unwrap_err().to_string();
    println!("J refused: {flat}");
    assert!(flat.contains("would leave a flat cell: cell ") && flat.contains("of 'slab' at ("));
}

#[test]
fn k_refusals() {
    let mesh = free(4, 1);
    let says = |mesh: &SolidMesh, r: &SplitRequest, words: &str| {
        let e = split(mesh, &[], r).unwrap_err().to_string();
        println!("K {e}");
        assert!(e.contains(words), "{e}");
    };
    says(
        &mesh,
        &request("plug", vec![("cut", above(2.0))]),
        "nothing of it lies inside",
    );
    says(
        &mesh,
        &request("plug", vec![("cut", above(-1.0))]),
        "all of it lies inside. The body reaches from x 0.000000e0 to 1.000000e0, y 0.000000e0 to 1.000000e0, z \
         0.000000e0 to 1.000000e0; lengths are as in the mesh",
    );
    // lengths a thousand times too large, and a plane that points away
    says(
        &mesh,
        &request(
            "plug",
            vec![("side", cylinder([510.0, 470.0], 310.0)), ("floor", above(0.43))],
        ),
        "nothing of it lies inside 'side'. The normal of a plane points to the new body. The body reaches from x 0.0",
    );
    says(
        &mesh,
        &request("plug", vec![("side", cylinder(CENTRE, RADIUS)), ("floor", below(0.0))]),
        "nothing of it lies inside 'floor'. ",
    );
    says(
        &mesh,
        &request(
            "plug",
            vec![
                ("side", cylinder(CENTRE, RADIUS)),
                ("low", above(0.5)),
                ("high", below(0.4)),
            ],
        ),
        "inside all of them at once, but something does without 'low' or without 'high'. ",
    );
    says(
        &mesh,
        &request("body", vec![("cut", above(0.5))]),
        "has a body 'body' already",
    );
    says(&mesh, &request("all", vec![("cut", above(0.5))]), "cannot be the name");
    says(&mesh, &request("plug", vec![]), "no surface");
    says(
        &mesh,
        &request("plug", vec![("a", above(0.5)), ("a", above(0.2))]),
        "used twice",
    );
    says(
        &mesh,
        &request("plug", vec![("edge", above(0.5))]),
        "the one for faces that lie on no surface",
    );
    let mut r = pocket();
    r.body = Some("block".into());
    says(&mesh, &r, "no body 'block'");
    let hexes = hex_box([0.0; 3], [1.0; 3], [4; 3]).unwrap();
    says(&hexes, &request("top", vec![("cut", above(0.4))]), "the worst at (");
    // the pocket reaches the body below
    let mut two = free(8, 1);
    let n = two.n_elements();
    let (base, block) = (0..n).partition(|&e| two.element_nodes(e).iter().all(|&n| cube_layer(n, 8) <= 4));
    two.add_element_set("base", base).unwrap();
    two.add_element_set("block", block).unwrap();
    r.surfaces = vec![("side".into(), cylinder(CENTRE, RADIUS))];
    says(&two, &r, "shares a node with the new body");
    let open = TriSurface::new(vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], vec![[0, 1, 2]]);
    let e = ClosedSurface::new(open).unwrap_err().to_string();
    println!("K {e}");
    assert!(e.contains("not closed: 3 of its edges"));
}

/// A sphere of 1280 triangles.
fn sphere(centre: Vec3, radius: f64) -> TriSurface {
    let g = (1.0 + 5f64.sqrt()) / 2.0;
    let mut points: Vec<Vec3> = Vec::new();
    for k in 0..3 {
        for (a, b) in [(1.0, g), (-1.0, g), (1.0, -g), (-1.0, -g)] {
            let mut p = [0.0; 3];
            p[(k + 1) % 3] = a;
            p[(k + 2) % 3] = b;
            points.push(unit(p));
        }
    }
    let near = |a: usize, b: usize| (norm(sub(points[a], points[b])) - 2.0 / (1.0 + g * g).sqrt()).abs() < 1e-9;
    let mut tris = Vec::new();
    for a in 0..12 {
        for b in a + 1..12 {
            for c in b + 1..12 {
                if near(a, b) && near(b, c) && near(c, a) {
                    let out = dot(points[a], cross(points[b], points[c])) > 0.0;
                    tris.push(if out { [a, b, c] } else { [a, c, b] });
                }
            }
        }
    }
    for _ in 0..3 {
        let mut middle: BTreeMap<(usize, usize), usize> = BTreeMap::new();
        let mut finer = Vec::new();
        for t in tris {
            let m = [(0, 1), (1, 2), (2, 0)].map(|(i, j)| {
                let (a, b) = (t[i].min(t[j]), t[i].max(t[j]));
                *middle.entry((a, b)).or_insert_with(|| {
                    points.push(unit([0, 1, 2].map(|k| points[a][k] + points[b][k])));
                    points.len() - 1
                })
            });
            finer.extend([[t[0], m[0], m[2]], [t[1], m[1], m[0]], [t[2], m[2], m[1]], m]);
        }
        tris = finer;
    }
    assert_eq!(tris.len(), 1280);
    let points = points
        .iter()
        .map(|p| [0, 1, 2].map(|k| centre[k] + radius * p[k]))
        .collect();
    TriSurface::new(points, tris)
}

#[test]
fn l_a_closed_surface() {
    let s = sphere([0.52, 0.48, 0.51], 0.3);
    let corner = |t: &[usize; 3]| t.map(|i| s.points[i]);
    let exact: f64 = s
        .tris
        .iter()
        .map(corner)
        .map(|p| dot(p[0], cross(p[1], p[2])) / 6.0)
        .sum();
    let ball = CutSurface::Closed(Box::new(ClosedSurface::new(s.clone()).unwrap()));
    let mut off = Vec::new();
    for n in [16, 24] {
        let (m, r) = done(&free(n, 1), &request("ball", vec![("skin", ball.clone())]));
        println!("L {n} {r:?}");
        off.push((volume(&m, "ball") - exact).abs() / exact);
        at_most("L sum", (volume(&m, "ball") + volume(&m, "body") - 1.0).abs(), 1e-12);
        two_sides(&m, "ball", "body");
    }
    println!("L volume off {off:?}");
    at_most("L volume at 24", off[1], 0.02);
    assert!(off[0] >= 1.8 * off[1]);
}

#[test]
fn p_two_hundred_thousand_cells() {
    let mesh = free(32, 1);
    let start = std::time::Instant::now();
    let (_, r) = split(&mesh, &[], &pocket()).unwrap();
    println!("P {} cells: worst {:?}", mesh.n_elements(), r.worst_quality);
    at_most("P seconds", start.elapsed().as_secs_f64(), 60.0);
}

#[test]
fn u_the_groups_of_a_face_that_is_in_several() {
    // ymin is in `inlet` and `outer`, xmin in `inlet` and `inflow`
    let cube = tet_box([0.0; 3], [1.0; 3], [4; 3]).unwrap();
    let side = |n: &str| cube.surface_set(n).unwrap().to_vec();
    let mut mesh = SolidMesh::new(cube.nodes().to_vec()).unwrap();
    for b in cube.blocks() {
        mesh.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for (name, sides) in [
        ("inlet", &["xmin", "xmax", "ymin"][..]),
        ("outer", &["ymin", "ymax"]),
        ("inflow", &["xmin"]),
    ] {
        mesh.add_surface_set(name, sides.iter().flat_map(|s| side(s)).collect())
            .unwrap();
    }
    let file = gmsh_write::to_string(&mesh).unwrap();
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("split_f1770_groups.msh");
    std::fs::write(&path, &file).unwrap();
    let sets = |m: &SolidMesh| -> BTreeMap<String, (Vec<FaceRef>, Option<Vec<usize>>)> {
        let of = |n: &str| (m.surface_set(n).unwrap().to_vec(), m.node_set(n).map(<[usize]>::to_vec));
        m.surface_set_names().map(|n| (n.to_string(), of(n))).collect()
    };
    let today = sets(&from_mesh(&gmsh::read_file(&path).unwrap()).unwrap());
    let (flow, groups) = gmsh::read_file_with_groups(&path).unwrap();
    let mut with = from_mesh(&flow).unwrap();
    assert!(gmsh_solid::add_groups(&mut with, &groups, &|_| false)
        .unwrap()
        .is_empty());
    let prisms = gmsh_solid::read_bytes_with_prisms(file.as_bytes(), &Default::default())
        .unwrap()
        .0;
    for (route, m) in [("plain", sets(&with)), ("prisms", sets(&prisms))] {
        for (n, now) in &m {
            let was = today.get(n).map_or("none".to_string(), |s| s.0.len().to_string());
            println!("U {route} {n}: {was} faces before, {} after", now.0.len());
        }
        // no set of before gains or loses a face or a node; only the name that had none is new
        for (n, was) in &today {
            assert_eq!(m.get(n), Some(was), "{n}");
        }
        let new: Vec<&String> = m.keys().filter(|n| !today.contains_key(*n)).collect();
        assert_eq!(new, ["inflow"]);
        assert_eq!(m["inflow"].0.len(), 32);
    }
    assert_eq!((today["inlet"].0.len(), today["outer"].0.len()), (96, 32));
}

/// A slab 4 x 4 x 2 with two holes of radius 0.5 along x at y = 1 and 3, the holes named `edge`. No node of a hole has a
/// flat face around it, and the cells follow nothing else.
fn holes(mut seed: u64) -> SolidMesh {
    let sides = 24;
    let tile = tet_box([0.0; 3], [sides as f64, 4.0, 12.0], [sides, 4, 12]).unwrap();
    let mut number: BTreeMap<[i64; 3], usize> = BTreeMap::new();
    let (mut points, mut on_hole, mut cells) = (Vec::new(), Vec::new(), Vec::new());
    for mirror in [false, true] {
        let mut new = Vec::new();
        for q in tile.nodes() {
            // around the square from its corner, and from the hole out to it
            let (t, part) = (q[0].round() as usize % sides, q[1] / 4.0);
            let (side, along) = (t / 6, (t % 6) as f64 / 3.0 - 1.0);
            let edge = [[along, -1.0], [1.0, along], [-along, 1.0], [-1.0, -along]][side];
            let round = 0.5 / edge[0].hypot(edge[1]);
            let at = edge.map(|e| e * (round + part * (1.0 - round)));
            let y = 1.0 + at[0];
            let p = [q[2] / 3.0, if mirror { 4.0 - y } else { y }, 1.0 + at[1]];
            new.push(*number.entry(p.map(|c| (c * 1e6).round() as i64)).or_insert_with(|| {
                points.push(p);
                on_hole.push(part == 0.0);
                points.len() - 1
            }));
        }
        for e in 0..tile.n_elements() {
            cells.push(tile.element_nodes(e).iter().map(|&n| new[n]).collect::<Vec<_>>());
        }
    }
    let mut shift = |size: f64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        size * (2.0 * ((seed >> 11) as f64 / (1u64 << 53) as f64) - 1.0)
    };
    for (p, hole) in points.iter_mut().zip(&on_hole) {
        let end = p[0] < 1e-9 || p[0] > 4.0 - 1e-9;
        let flat = [p[1], 4.0 - p[1], p[2], 2.0 - p[2]].iter().any(|d| *d < 1e-9);
        if *hole {
            let c = if p[1] < 2.0 { 1.0 } else { 3.0 };
            let a = (p[2] - 1.0).atan2(p[1] - c) + shift(0.05);
            (p[1], p[2]) = (c + 0.5 * a.cos(), 1.0 + 0.5 * a.sin());
            p[0] += if end { 0.0 } else { shift(0.06) };
        } else if !end && !flat {
            *p = p.map(|c| c + shift(0.03));
        }
    }
    for c in &mut cells {
        let p = [0, 1, 2, 3].map(|i| points[c[i]]);
        if dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), sub(p[3], p[0])) < 0.0 {
            c.swap(1, 2);
        }
    }
    let mut out = SolidMesh::new(points.clone()).unwrap();
    out.add_block(tile.element_kind(0), cells.concat()).unwrap();
    let faces = (0..out.n_elements()).flat_map(|element| (0..4).map(move |face| FaceRef { element, face }));
    let hole: Vec<FaceRef> = faces
        .filter(|f| out.face_nodes(*f).iter().all(|&n| on_hole[n]))
        .collect();
    out.add_surface_set("edge", hole).unwrap();
    out
}

/// The volume above `floor` within the cylinder, without the holes.
fn ring_volume(origin: Vec3, axis: Vec3, radius: f64, floor: f64) -> f64 {
    let (n, mut count) = (160, 0usize);
    for i in 0..n * n * n {
        let at = |k: usize, l: f64| l * (k as f64 + 0.5) / n as f64;
        let p = [at(i % n, 4.0), at(i / n % n, 4.0), at(i / n / n, 2.0)];
        let d = sub(p, origin);
        let out = norm(cross(d, axis));
        let hole = [1.0, 3.0].iter().any(|c| (p[1] - c).hypot(p[2] - 1.0) < 0.5);
        count += usize::from(p[2] > floor && out < radius && !hole);
    }
    32.0 * count as f64 / (n * n * n) as f64
}

#[test]
fn v_a_ring_through_curved_outsides() {
    let (mut worst, mut slivers, mut runs) = (1.0f64, 0, 0);
    let mut farthest = 0.0f64;
    for (seed, centre, lean, floor) in [
        (1, [2.0, 1.0], 0.0, 0.8),
        (2, [1.93, 1.11], 0.1, 0.77),
        (3, [2.0, 2.0], 0.0, 0.9),
        (4, [2.07, 1.87], -0.15, 0.6),
    ] {
        let mesh = holes(seed);
        let whole: f64 = (0..mesh.n_elements()).map(|e| mesh.element_volume(e)).sum();
        for step in 0..12 {
            let radius = 0.9 + 0.071 * step as f64;
            let (origin, axis) = ([centre[0], centre[1], 1.0], unit([lean, 0.0, 1.0]));
            let fit = CutSurface::Cylinder { origin, axis, radius };
            let (m, r) = done(&mesh, &request("ring", vec![("fit", fit), ("floor", above(floor))]));
            let name = format!("V {seed} {radius:.3}");
            let [before, after] = r.worst_quality.unwrap();
            let off: Vec<f64> = r.faces.iter().filter_map(|f| f.off).collect();
            let rms: Vec<f64> = r.faces.iter().filter_map(|f| f.off_rms).collect();
            let ring = volume(&m, "ring");
            let exact = ring_volume(origin, axis, radius, floor);
            let names: Vec<&str> = r.faces.iter().map(|f| f.names[0].as_str()).collect();
            println!(
                "{name}: worst {before:.4} to {after:.4}, {} slivers, off {off:?} rms {rms:?}, {names:?}, ring {ring:.4} ({exact:.4})",
                r.slivers
            );
            at_most(
                &format!("{name} sum"),
                (ring + volume(&m, "body") - whole).abs() / whole,
                1e-12,
            );
            at_most(&format!("{name} ring"), (ring / exact - 1.0).abs(), RING);
            two_sides(&m, "ring", "body");
            assert!(m.surface_set("edge").is_some() && m.surface_set("ring.edge").is_some());
            assert_eq!(names, ["ring.fit", "ring.floor"], "{name}: a hole in the contact");
            worst = worst.min(after);
            slivers += usize::from(r.slivers > 0);
            farthest = off.into_iter().fold(farthest, f64::max);
            runs += 1;
        }
    }
    println!(
        "V {runs} splits: worst cell {worst:.4} (limit >= {WORST}), {slivers} with slivers (limit <= {WITH_SLIVERS})"
    );
    at_most("V nodes off the surfaces", farthest, OFF);
    assert!(worst >= WORST && slivers <= WITH_SLIVERS);
}

/// The limits of V (ADR 1826, amendment 6).
const WORST: f64 = 0.05;
const WITH_SLIVERS: usize = 5;
const OFF: f64 = 0.06;
const RING: f64 = 0.04;
