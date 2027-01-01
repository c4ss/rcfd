//! Flat meshes for the checks of F-1787 (ADR 1843), and the same section as a quarter in 3D.

#![allow(dead_code)]

use rcfd_core::vec3::Vec3;
use rcfd_fem::half_section::{FlatKind, FlatMesh};
use rcfd_fem::{ElementKind, FaceRef, SolidMesh};
use std::collections::BTreeMap;
use std::f64::consts::FRAC_PI_2;

pub const MM: f64 = 1e-3;

/// A block of `n[0]` by `n[1]` cells over the unit square, placed by `place`. Of the cell (i, j) `split` says whether it is
/// two triangles. Edge and node sets: left (s = 0), right, bottom (t = 0), top.
pub fn block(
    n: [usize; 2],
    quadratic: bool,
    split: impl Fn(usize, usize) -> bool,
    place: impl Fn(f64, f64) -> [f64; 2],
) -> FlatMesh {
    let mut m = FlatMesh::default();
    let mut at: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let (mut quads, mut triangles) = (Vec::new(), Vec::new());
    for j in 0..n[1] {
        for i in 0..n[0] {
            let mut node = |a: usize, b: usize| {
                let key = (2 * i + a, 2 * j + b);
                *at.entry(key).or_insert_with(|| {
                    let [x, y] = place(key.0 as f64 / (2 * n[0]) as f64, key.1 as f64 / (2 * n[1]) as f64);
                    m.nodes.push([x, y, 0.0]);
                    m.nodes.len() - 1
                })
            };
            if split(i, j) {
                triangles.extend([node(0, 0), node(2, 0), node(2, 2)]);
                if quadratic {
                    triangles.extend([node(1, 0), node(2, 1), node(1, 1)]);
                }
                triangles.extend([node(0, 0), node(2, 2), node(0, 2)]);
                if quadratic {
                    triangles.extend([node(1, 1), node(1, 2), node(0, 1)]);
                }
            } else {
                quads.extend([node(0, 0), node(2, 0), node(2, 2), node(0, 2)]);
                if quadratic {
                    quads.extend([node(1, 0), node(2, 1), node(1, 2), node(0, 1)]);
                }
            }
        }
    }
    let kinds = if quadratic {
        [FlatKind::Quad8, FlatKind::Tri6]
    } else {
        [FlatKind::Quad4, FlatKind::Tri3]
    };
    m.blocks = kinds
        .into_iter()
        .zip([quads, triangles])
        .filter(|(_, l)| !l.is_empty())
        .collect();
    let (right, top) = (2 * n[0], 2 * n[1]);
    for (name, along, other) in [("left", 1, 0), ("right", 1, right), ("bottom", 0, 0), ("top", 0, top)] {
        let on = |k: usize| if along == 1 { (other, k) } else { (k, other) };
        let edges = (0..n[along]).map(|k| [at[&on(2 * k)], at[&on(2 * k + 2)]]).collect();
        m.edge_sets.insert(name.into(), edges);
        let nodes = (0..=2 * n[along]).filter_map(|k| at.get(&on(k)).copied()).collect();
        m.node_sets.insert(name.into(), nodes);
    }
    m.element_sets.insert("all".into(), (0..m.n_elements()).collect());
    m
}

/// The rectangle from `r[0]` to `r[1]` and from `z[0]` to `z[1]`, in elements of `kind`.
pub fn rectangle(kind: FlatKind, r: [f64; 2], z: [f64; 2], n: [usize; 2]) -> FlatMesh {
    let triangles = kind.corners() == 3;
    block(
        n,
        kind.quadratic(),
        |_, _| triangles,
        |s, t| [r[0] + s * (r[1] - r[0]), z[0] + t * (z[1] - z[0])],
    )
}

/// The edges of the set `from` whose two ends `keep` takes, as the set `name`.
pub fn part_of_edge(m: &mut FlatMesh, from: &str, name: &str, keep: impl Fn(Vec3) -> bool) {
    let edges = m.edge_sets[from].iter().copied();
    let edges: Vec<[usize; 2]> = edges.filter(|e| e.iter().all(|&n| keep(m.nodes[n]))).collect();
    assert!(!edges.is_empty(), "{name} is empty");
    m.edge_sets.insert(name.into(), edges);
    let nodes = m.node_sets[from]
        .iter()
        .copied()
        .filter(|&n| keep(m.nodes[n]))
        .collect();
    m.node_sets.insert(name.into(), nodes);
}

/// A ring with a chamfer and the block with its pocket, lengths in mm; `cells` along the radius of the fillet, and a hole
/// of the radius `hole` along the axis of the block, 0 for none.
pub fn ring_and_pocket(cells: usize, hole: f64) -> FlatMesh {
    ring_and_pocket_of(FlatKind::Quad8, cells, 1.0, hole)
}

/// [`ring_and_pocket`] in cells of `kind`, those of the ring `ratio` times as large as those of the block.
pub fn ring_and_pocket_of(kind: FlatKind, cells: usize, ratio: f64, hole: f64) -> FlatMesh {
    let (quadratic, triangles) = (kind.quadratic(), kind.corners() == 3);
    let size = 2.0 / cells as f64;
    let count = |length: f64| (length / size).round() as usize;
    let of_ring = |length: f64| (length / size / ratio).round() as usize;
    let ring = |s: f64, t: f64| {
        let z = 10.0 * t;
        [(12.0 + s * (5.0 + z.min(3.0))) * MM, (z - 10.0) * MM]
    };
    let mut ring = block([of_ring(6.0), of_ring(10.0)], quadratic, |_, _| triangles, ring);
    let low = |y: f64| y < -10.0 * MM + 1e-9;
    part_of_edge(&mut ring, "right", "side", |p| p[0] > 20.0 * MM - 1e-9);
    // along the pocket: its floor, the fillet and its side; then out into the block, with growing cells
    let (floor, arc, side) = (count(18.0 - hole), 2 * cells, count(8.0));
    let along = floor + arc + side;
    let (growth, mut layers, mut depth) = (1.25f64, 0, 0.0);
    while depth < 20.0 {
        depth += size * growth.powi(layers);
        layers += 1;
    }
    let pocket = move |s: f64, t: f64| {
        let k = s * along as f64;
        let (inner, outer) = if k <= floor as f64 {
            let x = hole + (18.0 - hole) * k / floor as f64;
            ([x, -10.0], [x, -30.0])
        } else if k <= (floor + arc) as f64 {
            let w = (k - floor as f64) / arc as f64;
            let (sin, cos) = (w * FRAC_PI_2).sin_cos();
            let outer = if w <= 0.5 {
                [18.0 + 44.0 * w, -30.0]
            } else {
                [40.0, -30.0 + 44.0 * (w - 0.5)]
            };
            ([18.0 + 2.0 * sin, -8.0 - 2.0 * cos], outer)
        } else {
            let y = -8.0 + 8.0 * (k - (floor + arc) as f64) / side as f64;
            ([20.0, y], [40.0, y])
        };
        let n = layers as f64;
        let t = (growth.powf(n * t) - 1.0) / (growth.powf(n) - 1.0);
        [0, 1].map(|c| ((1.0 - t) * inner[c] + t * outer[c]) * MM)
    };
    let mut body = block([along, layers as usize], quadratic, |_, _| triangles, pocket);
    part_of_edge(&mut body, "bottom", "floor", |p| low(p[1]) && p[0] < 18.0 * MM + 1e-9);
    part_of_edge(&mut body, "bottom", "side", |p| p[0] > 20.0 * MM - 1e-9);
    let fillet = |p: Vec3| p[0] > 18.0 * MM - 1e-9 && p[1] < -8.0 * MM + 1e-9;
    part_of_edge(&mut body, "bottom", "fillet", fillet);
    part_of_edge(&mut body, "top", "foot", |p| p[1] < -30.0 * MM + 1e-9);
    FlatMesh::assembled(&[("ring", ring), ("body", body)])
}

/// Moves the corners inside each body by up to `share` of the shortest edge there, each by its own amount, so that the cells are
/// uneven; middle nodes inside go to the middle of their edge.
pub fn uneven(m: &mut FlatMesh, share: f64) {
    let mut edges: BTreeMap<[usize; 2], (usize, Option<usize>)> = BTreeMap::new();
    for (kind, nodes) in &m.blocks {
        let k = kind.corners();
        for c in nodes.chunks(kind.nodes()) {
            for i in 0..k {
                let (a, b) = (c[i], c[(i + 1) % k]);
                let middle = kind.quadratic().then(|| c[k + i]);
                edges.entry([a.min(b), a.max(b)]).or_insert((0, middle)).0 += 1;
            }
        }
    }
    let mut shortest = vec![f64::INFINITY; m.nodes.len()];
    let mut inside = vec![true; m.nodes.len()];
    for (&[a, b], &(cells, _)) in &edges {
        let l = (m.nodes[a][0] - m.nodes[b][0]).hypot(m.nodes[a][1] - m.nodes[b][1]);
        for n in [a, b] {
            shortest[n] = shortest[n].min(l);
            inside[n] &= cells == 2;
        }
    }
    for n in (0..m.nodes.len()).filter(|&n| inside[n] && shortest[n].is_finite()) {
        for c in 0..2 {
            let turn = (12.9898 * n as f64 + 78.233 * c as f64).sin() * 43758.5453;
            m.nodes[n][c] += share * shortest[n] * (2.0 * (turn - turn.floor()) - 1.0);
        }
    }
    for (&[a, b], &(cells, middle)) in &edges {
        if let (2, Some(n)) = (cells, middle) {
            m.nodes[n] = [0, 1, 2].map(|c| 0.5 * (m.nodes[a][c] + m.nodes[b][c]));
        }
    }
}

/// The flat quadrilaterals, of 4 or of 8 nodes, turned by 90 degrees in `bricks` steps; faces over every edge set, and the two
/// planes of the quarter as the node sets `plane_x` (x = 0) and `plane_z` (z = 0). With 8 nodes no corner lies on the axis.
pub fn quarter(flat: &FlatMesh, bricks: usize) -> SolidMesh {
    let n = flat.nodes.len();
    let turned = |p: &Vec3, k: f64| {
        let (sin, cos) = (k / bricks as f64 * FRAC_PI_2).sin_cos();
        let cos = if k == bricks as f64 { 0.0 } else { cos };
        [p[0] * cos, p[1], p[0] * sin]
    };
    let mut nodes: Vec<Vec3> = (0..=bricks)
        .flat_map(|k| flat.nodes.iter().map(move |p| turned(p, k as f64)))
        .collect();
    let quadratic = flat.blocks[0].0 == FlatKind::Quad8;
    let size = if quadratic { 8 } else { 4 };
    let mut list = Vec::new();
    let mut of_edge: BTreeMap<[usize; 2], (usize, usize)> = BTreeMap::new();
    let mut e = 0;
    for (kind, own) in &flat.blocks {
        assert_eq!(kind.nodes(), size);
        assert_eq!(kind.corners(), 4);
        for q in own.chunks(size) {
            for i in 0..4 {
                let (a, b) = (q[i], q[(i + 1) % 4]);
                // face 2 + i of a brick stands on its edge i
                of_edge.insert([a.min(b), a.max(b)], (e, 2 + i));
            }
            e += 1;
            list.push(q.to_vec());
        }
    }
    // the middle nodes between two planes
    let mut middle: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let mut all = Vec::new();
    for k in 0..bricks {
        for q in &list {
            for part in q.chunks(4) {
                all.extend(part.iter().map(|a| a + k * n));
                all.extend(part.iter().map(|a| a + (k + 1) * n));
            }
            for &a in q[..4].iter().filter(|_| quadratic) {
                all.push(*middle.entry((k, a)).or_insert_with(|| {
                    nodes.push(turned(&flat.nodes[a], k as f64 + 0.5));
                    nodes.len() - 1
                }));
            }
        }
    }
    let mut m = SolidMesh::new(nodes).unwrap();
    let kind = if quadratic {
        ElementKind::Hex20
    } else {
        ElementKind::Hex8
    };
    m.add_block(kind, all).unwrap();
    for (name, edges) in &flat.edge_sets {
        let faces = (0..bricks).flat_map(|k| edges.iter().map(move |&[a, b]| (k, [a.min(b), a.max(b)])));
        let faces = faces.map(|(k, edge)| {
            let (element, face) = of_edge[&edge];
            FaceRef {
                element: element + k * list.len(),
                face,
            }
        });
        m.add_surface_set(name, faces.collect()).unwrap();
    }
    for (name, own) in &flat.node_sets {
        let between = own
            .iter()
            .flat_map(|a| (0..bricks).filter_map(|k| middle.get(&(k, *a)).copied()));
        let of_all = (0..=bricks)
            .flat_map(|k| own.iter().map(move |a| a + k * n))
            .chain(between)
            .collect();
        m.add_node_set(name, of_all).unwrap();
    }
    m.add_node_set("plane_z", (0..n).collect()).unwrap();
    m.add_node_set("plane_x", (bricks * n..(bricks + 1) * n).collect())
        .unwrap();
    m.add_element_set("everything", (0..bricks * list.len()).collect())
        .unwrap();
    m
}
