//! F-1861, ADR 1917: the wall heat of leaning layer cells in an inner corner against an exact heat. Rows C1 to C5, F1 to F3 and S1 to
//! S5 and their limits are those of the registration. The conductivity is 1 everywhere.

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

/// Layers on the wall y = 0 and, with `corner`, on the wall x = 0 too; the lines between the cells lean by `lean(i)`. Cell
/// `LAYERS * i + j` is the cell `i` along the wall y = 0 in layer `j`.
fn layers(corner: bool, lean: fn(usize) -> f64) -> Arc<FvGeometry> {
    let walls = if corner { 2 } else { 1 };
    // the first line of the second wall is that of the first one, the diagonal
    let line = |w: usize, i: usize| if i == 0 { 0 } else { w * N + i };
    let lines = walls * N + 1;
    let id = |w: usize, i: usize, j: usize, z: usize| (z * lines + line(w, i)) * (LAYERS + 1) + j;
    let mut points = vec![[0.0; 3]; 2 * lines * (LAYERS + 1)];
    let (mut cells, mut sides) = (Vec::new(), [Vec::new(), Vec::new(), Vec::new(), Vec::new()]);
    for w in 0..walls {
        for (i, j, z) in (0..=N).flat_map(|i| (0..=LAYERS).flat_map(move |j| [(i, j, 0), (i, j, 1)])) {
            let (s, h) = (ALONG * i as f64 + lean(i) * height(j), height(j));
            let depth = ALONG * z as f64;
            points[id(w, i, j, z)] = if w == 0 { [s, h, depth] } else { [h, s, depth] };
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
            if i == 0 && !corner {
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

fn corner() -> Arc<FvGeometry> {
    layers(true, |i| [1.0, 2.0 / 3.0, 1.0 / 3.0].get(i).copied().unwrap_or(0.0))
}

fn flat() -> Arc<FvGeometry> {
    layers(false, |_| 1.0)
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

/// The field of the corner: no source, no heat made; the heat through the wall y = 0 is `x` per area.
fn product(x: Vec3) -> f64 {
    x[0] * x[1]
}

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

/// Heat through the wall face of column `i` over the exact one, minus 1, for the field of the corner.
fn off(geom: &FvGeometry, flows: &Flows, i: usize) -> f64 {
    let f = wall_face(geom, i);
    flows.full(f) / (area(geom, f) * geom.mesh.face_centres()[f][0]) - 1.0
}

/// S4 and S5: for every layer face of column `i` the heat towards the wall as the equation has it, with its two parts, over the exact
/// one; and what comes into the cell below it through its other faces, over the exact heat at the wall. Where the heat is right and the
/// slope is not, `full` is 1 and `straight` is above it. Returns the largest error of the balance of a cell.
fn print_column(geom: &FvGeometry, flows: &Flows, i: usize) -> f64 {
    let at = |j: usize| {
        let (f, sign) = layer_face(geom, i, j);
        let exact = area(geom, f) * geom.mesh.face_centres()[f][0];
        (f, sign, exact)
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
    let t = field(&g, product);
    for key in KEYS {
        let flows = Flows::of(&g, &t, key);
        let first: Vec<f64> = (0..4).map(|i| off(&g, &flows, i)).collect();
        println!(
            "C held, {key:?}: corner cell {:+.2} %, second {:+.2} %, third {:+.2} %",
            100.0 * first[0],
            100.0 * first[1],
            100.0 * first[2]
        );
        print_column(&g, &flows, 0);
        if key == BoundaryGradient::Owner {
            for i in 3..N {
                let upright = off(&g, &flows, i);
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
    let exact = area(&g, f) * g.mesh.face_centres()[f][0];
    let off = candidate(&g, &field(&g, product), 0) / exact - 1.0;
    println!("F3 corner cell: {:+.2} %", 100.0 * off);
    assert!(off.abs() <= 0.02, "F3, corner: {off}");
    let g = flat();
    let t = field(&g, uneven);
    for i in 0..N {
        let off = candidate(&g, &t, i) / area(&g, wall_face(&g, i)) - 1.0;
        assert!(off.abs() <= 1e-9, "F3, flat, cell {i}: {off:e}");
    }
}

/// The corner solved with `key` on the walls, from the exact values, until the heat through the corner cell stands still.
fn solved(geom: &Arc<FvGeometry>, key: BoundaryGradient) -> ScalarField {
    let mut en = EnergySolver::new(geom.clone(), field(geom, product), 1.0);
    en.gradient = Some(GradientOptions {
        boundary: key,
        ..Default::default()
    });
    let still = vec![0.0; geom.mesh.n_faces()];
    let mut last = f64::INFINITY;
    for n in 1..=5000 {
        let left = en.iterate(&still);
        let heat = off(geom, &Flows::of(geom, &en.t, key), 0);
        if (heat - last).abs() < 1e-9 && left < 1e-10 {
            println!("solved in {n} sweeps, residual {left:.1e}");
            return en.t;
        }
        last = heat;
    }
    panic!("{key:?}: not settled");
}

#[test]
fn s1_s2_s4_s5_solved_in_the_corner() {
    let g = corner();
    let mut heats = Vec::new();
    for key in KEYS {
        let t = solved(&g, key);
        let flows = Flows::of(&g, &t, key);
        let first = [0, 1, 2].map(|i| off(&g, &flows, i));
        println!(
            "S solved, {key:?}: corner cell {:+.2} %, second {:+.2} %, third {:+.2} %",
            100.0 * first[0],
            100.0 * first[1],
            100.0 * first[2]
        );
        for i in 0..3 {
            let open = print_column(&g, &flows, i);
            assert!(open <= 1e-6, "S5 {key:?}, column {i}: {open:e}");
        }
        heats.push(first[0]);
    }
    println!("S1 shown: {}", heats[0] <= -0.1);
    println!("S2 dropped within 5 %: {}", heats[2].abs() <= 0.05);
}

#[test]
fn s3_solved_with_the_exact_gradient() {
    let g = corner();
    let mut t = field(&g, product);
    let grad: Vec<Vec3> = g.mesh.cell_centres().iter().map(|x| [x[1], x[0], 0.0]).collect();
    let one = vec![1.0; g.mesh.n_faces()];
    let matrix = laplacian(&g, &one, &t.boundary_coeffs(&g), Some(&grad));
    let mut values = t.values.clone();
    let tight = SolveControl {
        tol_abs: 1e-16,
        tol_rel: 1e-12,
        max_iter: 5000,
    };
    matrix.solve(&mut values, &tight);
    t.values = values;
    let flows = Flows::with_gradient(&g, &t, &grad);
    let first = off(&g, &flows, 0);
    println!("S3: corner cell {:+.2} %", 100.0 * first);
    let open = print_column(&g, &flows, 0);
    assert!(open <= 1e-6, "S5, exact gradient: {open:e}");
    assert!(first.abs() <= 0.02, "S3: {first}");
}
