//! ADR 1902 (F-1846), P2, P3, P5 and P6: the heights of the layers point by point, on surfaces divided regularly.

use rcfd_mesh::boundary_layers::{layers_on_whole_groups, LayerRules, WallLayers};
use rcfd_mesh::layer_table::column;
use rcfd_mesh::surface::TriSurface;
use rcfd_mesh::tetmesh::TetOptions;
use rcfd_mesh::Mesh;
use std::collections::{BTreeMap, BTreeSet, HashMap};

type Vec3 = [f64; 3];

const STACK: WallLayers = WallLayers {
    first: 0.005,
    growth: 1.2,
    count: 10,
};
const WALL: u32 = 0;
const STRIP: u32 = 1;
/// The four other faces of the block, each a group of its own, so that each is plane.
const SIDES: [u32; 4] = [2, 3, 4, 5];

fn far(a: Vec3, b: Vec3) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

/// The surface of a block of `n` cells, moved by `at`; the tags of floor and roof by the centre of the cell, `SIDES` elsewhere.
fn block(n: [usize; 3], at: impl Fn(Vec3) -> Vec3, tag: impl Fn(Vec3) -> u32) -> TriSurface {
    let (mut points, mut tris, mut tags) = (Vec::new(), Vec::new(), Vec::new());
    let mut ids: HashMap<[usize; 3], usize> = HashMap::new();
    for d in 0..3 {
        let (u, v) = ((d + 1) % 3, (d + 2) % 3);
        for side in [0, n[d]] {
            for i in 0..n[u] {
                for j in 0..n[v] {
                    let quad = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(a, b)| {
                        let mut k = [0; 3];
                        (k[d], k[u], k[v]) = (side, i + a, j + b);
                        *ids.entry(k).or_insert_with(|| {
                            points.push(at([0, 1, 2].map(|e| k[e] as f64 / n[e] as f64)));
                            points.len() - 1
                        })
                    });
                    let [a, b, c, e] = quad;
                    tris.extend(if side == 0 {
                        [[a, c, b], [a, e, c]]
                    } else {
                        [[a, b, c], [a, c, e]]
                    });
                    let centre = [0, 1, 2].map(|x| quad.iter().map(|&q| points[q][x]).sum::<f64>() / 4.0);
                    tags.extend(
                        [if d == 2 {
                            tag(centre)
                        } else {
                            SIDES[2 * d + usize::from(side > 0)]
                        }; 2],
                    );
                }
            }
        }
    }
    TriSurface { points, tris, tags }
}

fn closing() -> TriSurface {
    block([20, 5, 5], |[x, y, z]| [4.0 * x, y, z * (1.0 - 0.9 * x)], |_| WALL)
}

fn mesh(s: &TriSurface, wanted: &[(u32, WallLayers)], fewer: &[u32]) -> Mesh {
    let wanted: BTreeMap<u32, WallLayers> = wanted.iter().copied().collect();
    let names = BTreeMap::from([(WALL, "wall"), (STRIP, "strip"), (2, "a"), (3, "b"), (4, "c"), (5, "d")]);
    let names = names.into_iter().map(|(t, n)| (t, n.to_string())).collect();
    let rules = LayerRules {
        whole: wanted.keys().copied().collect(),
        fewer: fewer.iter().copied().collect(),
    };
    layers_on_whole_groups(s, &wanted, &rules, &TetOptions::default(), &names)
        .unwrap()
        .0
}

/// The layers over the triangles of the plane floor: the corners, and the heights of the levels over each of them.
fn floor(m: &Mesh, groups: &[&str]) -> Vec<([usize; 3], [Vec<f64>; 3])> {
    let mut out = Vec::new();
    for f in groups.iter().flat_map(|g| m.patch(g).unwrap().faces()) {
        let Ok(t) = <[usize; 3]>::try_from(m.face_points(f)) else {
            panic!("a wall face with {} points", m.face_points(f).len());
        };
        if t.iter().any(|&p| m.points()[p][2] != 0.0) {
            continue;
        }
        let of = |p: usize| {
            let [x, y, _] = m.points()[p];
            let level = |&(_, g): &(usize, usize)| {
                let over = m.face_points(g).iter().map(|&q| m.points()[q]);
                let (d, z) = over
                    .map(|q| ((q[0] - x).hypot(q[1] - y), q[2]))
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .unwrap();
                assert!(d < 1e-9, "the floor's column at ({x}, {y}) leans by {d}");
                z
            };
            column(m, f).iter().map(level).collect::<Vec<f64>>()
        };
        out.push((t, t.map(of)));
    }
    assert!(!out.is_empty());
    out
}

/// The smallest number of layers whose full stack is at least `h` high, and two where one would be too high.
fn by_hand(h: f64) -> usize {
    let (mut z, mut n) = (0.0, 0);
    while n < STACK.count && z < h * (1.0 - 1e-9) {
        z += STACK.first * STACK.growth.powi(n as i32);
        n += 1;
    }
    n
}

/// P5: the total height along the edges of the floor.
fn slopes(m: &Mesh, all: &[([usize; 3], [Vec<f64>; 3])]) -> f64 {
    let mut most: f64 = 0.0;
    for (t, z) in all {
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let d = z[a].last().unwrap() - z[b].last().unwrap();
            most = most.max(d.abs() / far(m.points()[t[a]], m.points()[t[b]]));
        }
    }
    most
}

#[test]
fn p2_p3_p5_fewer_layers_in_closing_walls() {
    let s = closing();
    for fewer in [false, true] {
        let m = mesh(&s, &[(WALL, STACK)], if fewer { &[WALL] } else { &[] });
        let all = floor(&m, &["wall"]);
        let steepest = slopes(&m, &all);
        let (mut low, mut counts, mut bad) = (f64::INFINITY, BTreeSet::new(), Vec::new());
        // a point that the filling put on the wall lies between two counts
        let given: BTreeSet<[u64; 3]> = s.points.iter().map(|p| p.map(f64::to_bits)).collect();
        let own = |t: &[usize; 3]| t.iter().all(|&v| given.contains(&m.points()[v].map(f64::to_bits)));
        let compared = all.iter().filter(|a| own(&a.0)).count();
        println!("{compared} of {} triangles are of the surface as given", all.len());
        assert!(2 * compared > all.len());
        for (t, z) in &all {
            let n = z[0].len();
            counts.insert(n);
            let tops = [0, 1, 2].map(|i| *z[i].last().unwrap());
            for i in 0..3 {
                low = low.min(tops[i]);
                if n > 1 && tops[i] >= 1.6 * STACK.first && (z[i][0] / STACK.first - 1.0).abs() > 1e-9 {
                    bad.push(format!("P2: {:?} has a first layer of {}", m.points()[t[i]], z[i][0]));
                }
            }
            let hand = if fewer {
                tops.map(by_hand).into_iter().min().unwrap()
            } else {
                STACK.count
            };
            if own(t) && n != hand {
                bad.push(format!(
                    "P3: {n} layers and not {hand} at {:?}, tops {tops:?}",
                    m.points()[t[0]]
                ));
            }
        }
        println!(
            "closing walls, fewer {fewer}: {} triangles, lowest stack {low:.4}, counts {counts:?}, slope {steepest:.3}",
            all.len()
        );
        if !fewer {
            // the count stays and the first height gives way
            bad.retain(|b| !b.starts_with("P2"));
        }
        assert!(
            bad.is_empty(),
            "{} places\n{}",
            bad.len(),
            bad[..bad.len().min(8)].join("\n")
        );
        assert!(steepest <= 0.5 + 1e-9, "P5: {steepest}");
        assert!(!fewer || counts.len() > 2, "the walls never come near: {counts:?}");
    }
}

/// The largest ratio of the first heights of two neighbouring points of the floor.
fn ratio(all: &[([usize; 3], [Vec<f64>; 3])]) -> f64 {
    let mut most: f64 = 0.0;
    for (_, z) in all {
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            most = most.max(z[a][0] / z[b][0]).max(z[b][0] / z[a][0]);
        }
    }
    most
}

#[test]
fn p5_p6_from_one_stack_to_the_next() {
    let strip = |c: Vec3| {
        if c[2] == 0.0 && (c[0] - 2.0).abs() < 0.3 {
            STRIP
        } else {
            WALL
        }
    };
    let s = block([20, 5, 5], |[x, y, z]| [4.0 * x, y, z], strip);
    for part in [2.0, 4.0] {
        let thin = WallLayers {
            first: STACK.first / part,
            ..STACK
        };
        let m = mesh(&s, &[(WALL, STACK), (STRIP, thin)], &[WALL, STRIP]);
        let all = floor(&m, &["wall", "strip"]);
        let most = ratio(&all);
        // without the setting the step stays as it was
        let plain = ratio(&floor(
            &mesh(&s, &[(WALL, STACK), (STRIP, thin)], &[]),
            &["wall", "strip"],
        ));
        assert!((plain / part - 1.0).abs() < 1e-9, "P6 without the setting: {plain}");
        let firsts = || all.iter().flat_map(|(_, z)| z.iter().map(|l| l[0]));
        let (least, largest) = (firsts().fold(f64::INFINITY, f64::min), firsts().fold(0.0, f64::max));
        println!(
            "a strip with a first layer of 1/{part}: {least} to {largest}, ratio {most:.6}, slope {:.3}",
            slopes(&m, &all)
        );
        assert!((least * part / STACK.first - 1.0).abs() < 1e-9 && (largest / STACK.first - 1.0).abs() < 1e-9);
        assert!(most <= 1.5 + 1e-9 && most > 1.4, "P6: {most}");
        assert!(slopes(&m, &all) <= 0.5 + 1e-9, "P5");
    }
}
