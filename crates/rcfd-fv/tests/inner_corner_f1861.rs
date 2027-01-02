//! F-1861, ADR 1917: the wall heat of leaning layer cells in an inner corner and at an outer edge against an exact heat. Rows C1 to
//! C5, F1 to F3, S1 to S5, E1 to E5 and K1 to K5 and their limits are those of the
//! registration. The conductivity is 1 everywhere.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::cht::conductive_face_flows_opt;
use rcfd_fv::diffusion::{laplacian, BoundaryGradient, GradientOptions};
use rcfd_fv::energy::EnergySolver;
use rcfd_fv::{FvGeometry, ScalarField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::mesh::{BoundarySpec, Mesh, PatchKind};
use std::sync::Arc;

/// Cells along a wall, and layers on it.
const N: usize = 10;
const LAYERS: usize = 8;
/// Length of a cell along the wall, which is also the thickness of the mesh.
const ALONG: f64 = 0.05;
const KEYS: [BoundaryGradient; 3] = [
    BoundaryGradient::Owner,
    BoundaryGradient::Corrected,
    BoundaryGradient::Dropped,
];

/// Height of layer line `j` above the wall: first 0.0005, growth 1.3.
fn height(j: usize) -> f64 {
    0.0005 * (1.3f64.powi(j as i32) - 1.0) / 0.3
}

/// Layers on the wall y = 0 and, with `second`, on a wall from the origin in that direction too; the lines between the cells lean by
/// `lean(i)`. Cell `LAYERS * i + j` is the cell `i` along the wall y = 0 in layer `j`.
fn layers(second: Option<[f64; 2]>, lean: fn(usize) -> f64) -> Arc<FvGeometry> {
    let walls = if second.is_some() { 2 } else { 1 };
    let way = second.unwrap_or_default();
    // the first line of the second wall is that of the first one, the bisector
    let line = |w: usize, i: usize| if i == 0 { 0 } else { w * N + i };
    let lines = walls * N + 1;
    let id = |w: usize, i: usize, j: usize, z: usize| (z * lines + line(w, i)) * (LAYERS + 1) + j;
    let mut points = vec![[0.0; 3]; 2 * lines * (LAYERS + 1)];
    let (mut cells, mut sides) = (Vec::new(), [Vec::new(), Vec::new(), Vec::new(), Vec::new()]);
    for w in 0..walls {
        for (i, j, z) in (0..=N).flat_map(|i| (0..=LAYERS).flat_map(move |j| [(i, j, 0), (i, j, 1)])) {
            let (s, h) = (ALONG * i as f64 + lean(i) * height(j), height(j));
            let depth = ALONG * z as f64;
            points[id(w, i, j, z)] = if w == 0 {
                [s, h, depth]
            } else {
                [s * way[0] + h * way[1], s * way[1] - h * way[0], depth]
            };
        }
        for (i, j) in (0..N).flat_map(|i| (0..LAYERS).map(move |j| (i, j))) {
            let ring = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let [back, front] = [0, 1].map(|z| ring.map(|(i, j)| id(w, i, j, z)).to_vec());
            let side = |a: usize| {
                let b = (a + 1) % 4;
                vec![back[a], back[b], front[b], front[a]]
            };
            // towards the wall, away from the corner, away from the wall, towards the corner
            let around = [0, 1, 2, 3].map(side);
            if j == 0 {
                sides[w].push(around[0].clone());
            }
            if i + 1 == N {
                sides[2].push(around[1].clone());
            }
            if j + 1 == LAYERS {
                sides[2].push(around[2].clone());
            }
            if i == 0 && walls == 1 {
                sides[2].push(around[3].clone());
            }
            sides[3].extend([back.clone(), front.clone()]);
            cells.push([back, front].into_iter().chain(around).collect::<Vec<_>>());
        }
    }
    let names = [
        ("wall", PatchKind::Wall),
        ("other wall", PatchKind::Wall),
        ("outer", PatchKind::Generic),
        ("front", PatchKind::Empty),
    ];
    let sides: Vec<BoundarySpec> = names
        .into_iter()
        .zip(sides)
        .filter(|(_, faces)| !faces.is_empty())
        .map(|((name, kind), faces)| BoundarySpec {
            name: name.into(),
            kind,
            faces,
        })
        .collect();
    let mesh = Mesh::from_cell_faces(points, &cells, &sides).unwrap();
    Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap())
}

fn bisector(i: usize) -> f64 {
    [1.0, 2.0 / 3.0, 1.0 / 3.0].get(i).copied().unwrap_or(0.0)
}

fn corner() -> Arc<FvGeometry> {
    layers(Some([0.0, 1.0]), bisector)
}

/// Two walls with the fluid on 270 degrees.
fn edge() -> Arc<FvGeometry> {
    layers(Some([0.0, -1.0]), |i| -bisector(i))
}

fn flat() -> Arc<FvGeometry> {
    layers(None, |_| 1.0)
}

/// `value` in the cells and given on every face that is not empty.
fn field(geom: &FvGeometry, value: fn(Vec3) -> f64) -> ScalarField {
    let mut t = ScalarField::from_fn("T", geom, value);
    let centres = geom.mesh.face_centres();
    for p in geom.mesh.patches().iter().filter(|p| p.kind != PatchKind::Empty) {
        let given = p.faces().map(|f| [value(centres[f]), 0.0, 0.0]).collect();
        t.set_bc(geom, &p.name, Box::new(FixedValue(Profile::PerFace(given))))
            .unwrap();
    }
    t
}

/// A field without sources, 0 on both walls, and its gradient. The heat through the wall y = 0 is the second part of it per area.
struct Exact {
    value: fn(Vec3) -> f64,
    grad: fn(Vec3) -> Vec3,
}

const CORNER: Exact = Exact {
    value: |x| x[0] * x[1],
    grad: |x| [x[1], x[0], 0.0],
};

/// Distance from the edge and angle from the wall y = 0, which is 270 degrees at the other wall.
fn polar(x: Vec3) -> (f64, f64) {
    (x[0].hypot(x[1]), x[1].atan2(x[0]).rem_euclid(std::f64::consts::TAU))
}

const EDGE: Exact = Exact {
    value: |x| {
        let (r, t) = polar(x);
        r.powf(2.0 / 3.0) * (2.0 * t / 3.0).sin()
    },
    grad: |x| {
        let (r, t) = polar(x);
        let size = 2.0 / 3.0 * r.powf(-1.0 / 3.0);
        [-size * (t / 3.0).sin(), size * (t / 3.0).cos(), 0.0]
    },
};

/// The wall y = 0 is not even.
const UNEVEN: Exact = Exact {
    value: |x| x[0] * x[1] + 0.02 * x[0],
    grad: |x| [x[1] + 0.02, x[0], 0.0],
};

/// The wall y = 0 is at 0 and the wall x = 0 at 1.
const STEP: Exact = Exact {
    value: |x| x[1].atan2(x[0]) * std::f64::consts::FRAC_2_PI,
    grad: |x| {
        let size = std::f64::consts::FRAC_2_PI / (x[0] * x[0] + x[1] * x[1]);
        [-size * x[1], size * x[0], 0.0]
    },
};

/// The flow out of the owner of every face: the part from the difference of the two values, and the slanted part.
struct Flows {
    straight: Vec<f64>,
    slanted: Vec<f64>,
}

impl Flows {
    /// As the equation has them with `key` on the walls.
    fn of(geom: &FvGeometry, t: &ScalarField, key: BoundaryGradient) -> Flows {
        let one = vec![1.0; geom.mesh.n_faces()];
        let options = GradientOptions {
            boundary: key,
            ..Default::default()
        };
        let straight = conductive_face_flows_opt(geom, t, &one, false, None);
        let full = conductive_face_flows_opt(geom, t, &one, true, Some(options));
        let slanted = full.iter().zip(&straight).map(|(a, b)| a - b).collect();
        Flows { straight, slanted }
    }

    /// The slanted part from the gradients `grad` of the cells instead.
    fn with_gradient(geom: &FvGeometry, t: &ScalarField, grad: &[Vec3]) -> Flows {
        let one = vec![1.0; geom.mesh.n_faces()];
        let straight = conductive_face_flows_opt(geom, t, &one, false, None);
        let (own, nei) = (geom.mesh.owner(), geom.mesh.neighbour());
        let slanted = (0..geom.mesh.n_faces())
            .map(|f| {
                let at_face = match nei.get(f) {
                    Some(n) => {
                        let w = geom.weights[f];
                        vec3::add(vec3::scale(grad[own[f]], w), vec3::scale(grad[*n], 1.0 - w))
                    }
                    None => grad[own[f]],
                };
                if f >= geom.n_internal && geom.empty[f] {
                    0.0
                } else {
                    -vec3::dot(along(geom, f), at_face)
                }
            })
            .collect();
        Flows { straight, slanted }
    }

    fn full(&self, f: usize) -> f64 {
        self.straight[f] + self.slanted[f]
    }
}

/// The vector in the plane of face `f` that the gradient is multiplied with.
fn along(geom: &FvGeometry, f: usize) -> Vec3 {
    let (s, d) = (geom.mesh.face_area_vectors()[f], geom.delta[f]);
    vec3::sub(s, vec3::scale(d, vec3::dot(s, s) / vec3::dot(s, d)))
}

fn area(geom: &FvGeometry, f: usize) -> f64 {
    vec3::norm(geom.mesh.face_area_vectors()[f])
}

/// The face of cell `i` along the wall y = 0 on that wall.
fn wall_face(geom: &FvGeometry, i: usize) -> usize {
    let mut faces = geom.mesh.patch("wall").unwrap().faces();
    faces.find(|f| geom.mesh.owner()[*f] == LAYERS * i).unwrap()
}

/// The face between layer `j` and the one below it in the column `i`, or the wall face, and the sign that makes a flow out of its owner
/// one towards the wall.
fn layer_face(geom: &FvGeometry, i: usize, j: usize) -> (usize, f64) {
    if j == 0 {
        return (wall_face(geom, i), 1.0);
    }
    let (low, high) = (LAYERS * i + j - 1, LAYERS * i + j);
    let (own, nei) = (geom.mesh.owner(), geom.mesh.neighbour());
    let f = (0..geom.n_internal).find(|f| (own[*f], nei[*f]) == (low, high));
    (f.expect("neighbours"), -1.0)
}

/// The heat of `exact` towards the wall y = 0 through the face `f`, which is parallel to it.
fn heat(geom: &FvGeometry, exact: &Exact, f: usize) -> f64 {
    area(geom, f) * (exact.grad)(geom.mesh.face_centres()[f])[1]
}

/// Heat through the wall face of column `i` over the exact one, minus 1.
fn off(geom: &FvGeometry, exact: &Exact, flows: &Flows, i: usize) -> f64 {
    let f = wall_face(geom, i);
    flows.full(f) / heat(geom, exact, f) - 1.0
}

/// S4 and S5: for every layer face of column `i` the heat towards the wall as the equation has it, with its two parts, over the exact
/// one; and what comes into the cell below it through its other faces, over the exact heat at the wall. Where the heat is right and the
/// slope is not, `full` is 1 and `straight` is above it. Returns the largest error of the balance of a cell.
fn print_column(geom: &FvGeometry, exact: &Exact, flows: &Flows, i: usize) -> f64 {
    let at = |j: usize| {
        let (f, sign) = layer_face(geom, i, j);
        (f, sign, heat(geom, exact, f))
    };
    let (_, _, wall) = at(0);
    let mut open = 0.0f64;
    println!("  column {i}: layer face, height, straight, slanted, full, from the sides");
    for j in 0..LAYERS {
        let (f, sign, exact) = at(j);
        let cell = LAYERS * i + j;
        let above = (j + 1 < LAYERS).then(|| layer_face(geom, i, j + 1).0);
        let (mut sum, mut beside) = (0.0f64, 0.0f64);
        for &g in geom.mesh.cell_faces(cell) {
            let out = if geom.mesh.owner()[g] == cell {
                flows.full(g)
            } else {
                -flows.full(g)
            };
            sum += out;
            // the top of the last layer counts as a side
            if g != f && Some(g) != above {
                beside -= out;
            }
        }
        open = open.max((sum / wall).abs());
        let [straight, slanted] = [flows.straight[f], flows.slanted[f]].map(|q| sign * q / exact);
        println!(
            "  {j} {:.5} {straight:+.4} {slanted:+.4} {:+.4} {:+.4}",
            height(j),
            straight + slanted,
            beside / wall
        );
    }
    println!("  largest error of the balance of a cell {open:.1e}");
    open
}

#[test]
fn c1_to_c5_held_in_the_corner() {
    let g = corner();
    let t = field(&g, CORNER.value);
    for key in KEYS {
        let flows = Flows::of(&g, &t, key);
        let first: Vec<f64> = (0..4).map(|i| off(&g, &CORNER, &flows, i)).collect();
        println!(
            "C held, {key:?}: corner cell {:+.2} %, second {:+.2} %, third {:+.2} %",
            100.0 * first[0],
            100.0 * first[1],
            100.0 * first[2]
        );
        print_column(&g, &CORNER, &flows, 0);
        if key == BoundaryGradient::Owner {
            for i in 3..N {
                let upright = off(&g, &CORNER, &flows, i);
                assert!(upright.abs() <= 1e-9, "C1, cell {i}: {upright:e}");
            }
            println!("C2 shown: {}", first[0] <= -0.1);
            assert!(first[1].abs() <= 0.02, "C5: {}", first[1]);
        }
        if key == BoundaryGradient::Dropped {
            assert!(first[0].abs() <= 0.02, "C4: {}", first[0]);
        }
    }
}

fn uneven(x: Vec3) -> f64 {
    x[1] + 0.2 * x[0]
}

fn curved(x: Vec3) -> f64 {
    1.0 - (-x[1] / 0.002).exp()
}

#[test]
fn f1_flat_wall_of_uneven_temperature() {
    let g = flat();
    let t = field(&g, uneven);
    for key in KEYS {
        let flows = Flows::of(&g, &t, key);
        for i in 0..N {
            let f = wall_face(&g, i);
            let off = flows.full(f) / area(&g, f) - 1.0;
            if i == 5 {
                println!("F1 {key:?}: {:+.3} %", 100.0 * off);
            }
            match key {
                BoundaryGradient::Dropped => assert!(off.abs() >= 0.1, "F1 {key:?}, cell {i}: {off}"),
                _ => assert!(off.abs() <= 1e-9, "F1 {key:?}, cell {i}: {off:e}"),
            }
        }
    }
}

#[test]
fn f2_flat_wall_with_a_curved_profile() {
    let g = flat();
    let flows = Flows::of(&g, &field(&g, curved), BoundaryGradient::Owner);
    for i in 1..N - 1 {
        let f = wall_face(&g, i);
        let part = flows.slanted[f] / flows.straight[f];
        println!("F2 cell {i}: {part:.1e}");
        assert!(part.abs() <= 1e-6, "F2, cell {i}: {part:e}");
    }
}

/// Heat through the wall face of cell `i` with the slope along the wall from the given values of the wall faces beside it.
fn candidate(geom: &FvGeometry, t: &ScalarField, i: usize) -> f64 {
    let bvals = t.boundary_values(geom);
    let centres = geom.mesh.face_centres();
    let f = wall_face(geom, i);
    let at = |f: usize| (centres[f][0], bvals[f - geom.n_internal]);
    let (x0, t0) = at(f);
    let beside = [i.checked_sub(1), (i + 1 < N).then_some(i + 1)];
    let (mut up, mut down) = (0.0f64, 0.0f64);
    for (x, t) in beside.into_iter().flatten().map(|k| at(wall_face(geom, k))) {
        up += (t - t0) / (x - x0);
        down += 1.0;
    }
    let straight = Flows::of(geom, t, BoundaryGradient::Dropped).straight[f];
    straight - along(geom, f)[0] * up / down
}

#[test]
fn f3_the_candidate() {
    let g = corner();
    let f = wall_face(&g, 0);
    let off = candidate(&g, &field(&g, CORNER.value), 0) / heat(&g, &CORNER, f) - 1.0;
    println!("F3 corner cell: {:+.2} %", 100.0 * off);
    assert!(off.abs() <= 0.02, "F3, corner: {off}");
    let g = flat();
    let t = field(&g, uneven);
    for i in 0..N {
        let off = candidate(&g, &t, i) / area(&g, wall_face(&g, i)) - 1.0;
        assert!(off.abs() <= 1e-9, "F3, flat, cell {i}: {off:e}");
    }
}

/// `exact` solved with `key` on the walls, from the exact values, until the heat through the first cell stands still.
fn solved(geom: &Arc<FvGeometry>, exact: &Exact, key: BoundaryGradient) -> ScalarField {
    let mut en = EnergySolver::new(geom.clone(), field(geom, exact.value), 1.0);
    en.gradient = Some(GradientOptions {
        boundary: key,
        ..Default::default()
    });
    let still = vec![0.0; geom.mesh.n_faces()];
    let mut last = f64::INFINITY;
    for n in 1..=5000 {
        let left = en.iterate(&still);
        let heat = off(geom, exact, &Flows::of(geom, &en.t, key), 0);
        if (heat - last).abs() < 1e-9 && left < 1e-10 {
            println!("solved in {n} sweeps, residual {left:.1e}");
            return en.t;
        }
        last = heat;
    }
    panic!("{key:?}: not settled");
}

/// `exact` solved with every key and printed column by column, with the row S5; the error of the first cell for each key.
fn solved_with_each_key(geom: &Arc<FvGeometry>, exact: &Exact) -> Vec<f64> {
    let mut heats = Vec::new();
    for key in KEYS {
        let t = solved(geom, exact, key);
        let flows = Flows::of(geom, &t, key);
        let first = [0, 1, 2].map(|i| off(geom, exact, &flows, i));
        println!(
            "solved, {key:?}: first cell {:+.2} %, second {:+.2} %, third {:+.2} %",
            100.0 * first[0],
            100.0 * first[1],
            100.0 * first[2]
        );
        for i in 0..3 {
            let open = print_column(geom, exact, &flows, i);
            assert!(open <= 1e-6, "S5 {key:?}, column {i}: {open:e}");
        }
        heats.push(first[0]);
    }
    heats
}

/// `exact` solved with its own gradient given to every face; the error of the first cell.
fn solved_with_the_exact_gradient(g: &FvGeometry, exact: &Exact) -> f64 {
    let mut t = field(g, exact.value);
    let grad: Vec<Vec3> = g.mesh.cell_centres().iter().map(|x| (exact.grad)(*x)).collect();
    let one = vec![1.0; g.mesh.n_faces()];
    let matrix = laplacian(g, &one, &t.boundary_coeffs(g), Some(&grad));
    let mut values = t.values.clone();
    let tight = SolveControl {
        tol_abs: 1e-16,
        tol_rel: 1e-12,
        max_iter: 5000,
    };
    matrix.solve(&mut values, &tight);
    t.values = values;
    let flows = Flows::with_gradient(g, &t, &grad);
    let first = off(g, exact, &flows, 0);
    println!("solved, exact gradient: first cell {:+.2} %", 100.0 * first);
    let open = print_column(g, exact, &flows, 0);
    assert!(open <= 1e-6, "S5, exact gradient: {open:e}");
    first
}

#[test]
fn s1_s2_s4_s5_solved_in_the_corner() {
    let heats = solved_with_each_key(&corner(), &CORNER);
    println!("S1 shown: {}", heats[0] <= -0.1);
    println!("S2 dropped within 5 %: {}", heats[2].abs() <= 0.05);
}

#[test]
fn s3_solved_with_the_exact_gradient() {
    let first = solved_with_the_exact_gradient(&corner(), &CORNER);
    assert!(first.abs() <= 0.02, "S3: {first}");
}

#[test]
fn e1_to_e3_held_at_the_edge() {
    let g = edge();
    let t = field(&g, EDGE.value);
    for key in KEYS {
        let flows = Flows::of(&g, &t, key);
        let first = off(&g, &EDGE, &flows, 0);
        println!("E held, {key:?}: edge cell {:+.2} %", 100.0 * first);
        print_column(&g, &EDGE, &flows, 0);
        match key {
            BoundaryGradient::Owner => println!("E1 shown: {}", first <= -0.1),
            BoundaryGradient::Dropped => assert!(first.abs() <= 0.02, "E3: {first}"),
            BoundaryGradient::Corrected => {}
        }
    }
}

#[test]
fn e4_e5_solved_at_the_edge() {
    solved_with_each_key(&edge(), &EDGE);
    solved_with_the_exact_gradient(&edge(), &EDGE);
}

/// The second candidate: the least-squares gradient of the program, but without the neighbour round the corner.
fn one_sided(geom: &FvGeometry, t: &ScalarField) -> Vec<Vec3> {
    let bvals = t.boundary_values(geom);
    let (own, nei, centres) = (geom.mesh.owner(), geom.mesh.neighbour(), geom.mesh.cell_centres());
    let fit = |c: usize| {
        let (mut xx, mut xy, mut yy, mut x, mut y) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for &f in geom.mesh.cell_faces(c) {
            let (at, value) = if f < geom.n_internal {
                let other = if own[f] == c { nei[f] } else { own[f] };
                let columns = [c / LAYERS, other / LAYERS];
                if columns == [0, N] || columns == [N, 0] {
                    continue;
                }
                (centres[other], t.values[other])
            } else if geom.empty[f] {
                continue;
            } else {
                (geom.mesh.face_centres()[f], bvals[f - geom.n_internal])
            };
            let d = vec3::sub(at, centres[c]);
            let w = 1.0 / (d[0] * d[0] + d[1] * d[1]);
            xx += w * d[0] * d[0];
            xy += w * d[0] * d[1];
            yy += w * d[1] * d[1];
            x += w * d[0] * (value - t.values[c]);
            y += w * d[1] * (value - t.values[c]);
        }
        let det = xx * yy - xy * xy;
        [(yy * x - xy * y) / det, (xx * y - xy * x) / det, 0.0]
    };
    (0..geom.n_cells()).map(fit).collect()
}

#[test]
fn k1_k2_held_with_the_one_sided_fit() {
    for (name, g, exact) in [
        ("corner", corner(), CORNER),
        ("edge", edge(), EDGE),
        ("uneven", corner(), UNEVEN),
        ("step", corner(), STEP),
    ] {
        let t = field(&g, exact.value);
        let first = off(&g, &exact, &Flows::with_gradient(&g, &t, &one_sided(&g, &t)), 0);
        let [owner, _, dropped] = KEYS.map(|key| off(&g, &exact, &Flows::of(&g, &t, key), 0));
        println!(
            "K held, {name}: one-sided {:+.2} %, owner {:+.2} %, dropped {:+.2} %",
            100.0 * first,
            100.0 * owner,
            100.0 * dropped
        );
        assert!(first.abs() <= 0.02, "K1, {name}: {first}");
        if name == "uneven" {
            assert!(dropped.abs() >= 0.1, "K2: {dropped}");
        }
    }
}

/// `exact` solved with the one-sided fit on every face; the error of the first cell.
fn solved_one_sided(g: &FvGeometry, exact: &Exact) -> f64 {
    let mut t = field(g, exact.value);
    let one = vec![1.0; g.mesh.n_faces()];
    let bc = t.boundary_coeffs(g);
    let tight = SolveControl {
        tol_abs: 1e-16,
        tol_rel: 1e-12,
        max_iter: 5000,
    };
    let mut last = f64::INFINITY;
    for n in 1..=2000 {
        let matrix = laplacian(g, &one, &bc, Some(&one_sided(g, &t)));
        let mut values = t.values.clone();
        matrix.solve(&mut values, &tight);
        // part of the way, as the gradient lags
        for (old, new) in t.values.iter_mut().zip(&values) {
            *old += 0.8 * (new - *old);
        }
        let flows = Flows::with_gradient(g, &t, &one_sided(g, &t));
        let first = off(g, exact, &flows, 0);
        if (first - last).abs() < 1e-10 {
            println!("solved, one-sided, in {n} sweeps: first cell {:+.2} %", 100.0 * first);
            let open = print_column(g, exact, &flows, 0);
            assert!(open <= 1e-6, "K5: {open:e}");
            return first;
        }
        last = first;
    }
    panic!("one-sided: not settled");
}

#[test]
fn k3_k4_k5_solved_with_the_one_sided_fit() {
    let edge_cell = solved_one_sided(&edge(), &EDGE);
    println!("K4: {:+.2} %", 100.0 * edge_cell);
    let first = solved_one_sided(&corner(), &CORNER);
    assert!(first.abs() <= 0.02, "K3: {first}");
}
