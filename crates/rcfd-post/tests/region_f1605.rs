//! ADR 1690, F-1605: the cells of a box and of a cylinder in `rcfd_post::region`, by hand: volumes against closed forms on three
//! meshes of one block (V1 to V3), a linear field (V4, V5), rigid rotation (V6, V7), a mesh in parts (V8), a moving mesh (V9).

use rcfd_core::vec3::{self, Vec3};
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use rcfd_mesh::motion::moved_mesh;
use rcfd_mesh::partition::{Bisection, BisectionRule, Decomposition};
use rcfd_mesh::Mesh;
use rcfd_post::region::{Cells, Region};
use std::f64::consts::PI;

const LIMIT: f64 = 1e-12;
const N: [usize; 3] = [10, 8, 6];
const BLOCK: Vec3 = [1.0, 0.8, 0.6];
/// Cell size of mesh H.
const H: f64 = 0.1;
/// The box of V1, V4, V5, V8 and V9; every side cuts cells.
const LO: Vec3 = [0.24, 0.06, 0.04];
const HI: Vec3 = [0.71, 0.56, 0.52];

fn mesh_h() -> Mesh {
    box_mesh(N, BLOCK, [Grading::Uniform; 3]).unwrap()
}

/// The points inside the block shifted, so that faces are not flat.
fn mesh_w() -> Mesh {
    let shift = |x: Vec3| {
        let bump: f64 = (0..3).map(|k| (PI * x[k] / BLOCK[k]).sin()).product();
        let wave = |k: usize| 0.03 * bump * (17.0 * x[0] + 11.0 * x[1] - 13.0 * x[2] + 2.0 * k as f64).sin();
        [x[0] + wave(0), x[1] + wave(1), x[2] + wave(2)]
    };
    warp(&mesh_h(), shift).unwrap()
}

/// Every box divided into the six tetrahedra around its diagonal.
fn mesh_t() -> Mesh {
    let id = |i: [usize; 3]| i[0] + (N[0] + 1) * (i[1] + (N[1] + 1) * i[2]);
    let mut points = vec![];
    for k in 0..=N[2] {
        for j in 0..=N[1] {
            for i in 0..=N[0] {
                points.push([i as f64 * H, j as f64 * H, k as f64 * H]);
            }
        }
    }
    let mut cells = vec![];
    for k in 0..N[2] {
        for j in 0..N[1] {
            for i in 0..N[0] {
                for (a, b) in [(0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 1)] {
                    let mut at = [i, j, k];
                    let mut t = vec![id(at)];
                    for d in [a, b, 3 - a - b] {
                        at[d] += 1;
                        t.push(id(at));
                    }
                    cells.push(
                        [[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]]
                            .map(|f| f.map(|v| t[v]).to_vec())
                            .to_vec(),
                    );
                }
            }
        }
    }
    Mesh::from_cell_faces(points, &cells, &[]).unwrap()
}

fn meshes() -> [(&'static str, Mesh); 3] {
    let m = [("H", mesh_h()), ("W", mesh_w()), ("T", mesh_t())];
    for (name, m) in &m {
        println!("mesh {name}: {} cells, volume {:.15}", m.n_cells(), m.total_volume());
    }
    m
}

fn volume(m: &Mesh, r: &Region) -> f64 {
    r.cells(m).unwrap().volume()
}

fn boxed(min: Vec3, max: Vec3) -> Region {
    Region::Box { min, max }
}

/// Prints every row and collects those that miss.
#[derive(Default)]
struct Rows(Vec<String>);

impl Rows {
    fn equal(&mut self, id: String, got: f64, want: f64) {
        let rel = (got - want).abs() / want.abs();
        println!("{id}: {got:.15e} against {want:.15e}, relative {rel:.2e}");
        self.holds(id, rel <= LIMIT);
    }

    fn holds(&mut self, id: String, ok: bool) {
        if !ok {
            println!("{id}: MISSED");
            self.0.push(id);
        }
    }

    fn end(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

#[test]
fn v1_v3_volume_of_a_box() {
    let mut rows = Rows::default();
    for (name, m) in meshes() {
        let want: f64 = (0..3).map(|k| HI[k] - LO[k]).product();
        rows.equal(format!("V1 {name} inside"), volume(&m, &boxed(LO, HI)), want);
        let out = boxed([-1.0, 0.13, 0.47], [0.33, 0.41, 2.0]);
        rows.equal(format!("V1 {name} reaching out"), volume(&m, &out), 0.33 * 0.28 * 0.13);
        let left = volume(&m, &boxed([-1.0; 3], [0.437, 2.0, 2.0]));
        let right = volume(&m, &boxed([0.437, -1.0, -1.0], [2.0; 3]));
        rows.equal(format!("V3 {name}"), left + right, m.total_volume());
        rows.equal(
            format!("V3 {name} everything"),
            volume(&m, &boxed([-1.0; 3], [2.0; 3])),
            m.total_volume(),
        );
    }
    rows.end();
}

#[test]
fn v2_volume_of_a_slanted_cylinder() {
    let mut rows = Rows::default();
    let (start, end, radius) = ([0.3, 0.3, 0.2], [0.7, 0.5, 0.4], 0.15);
    let want = PI * radius * radius * vec3::norm(vec3::sub(end, start));
    for (name, m) in meshes() {
        rows.equal(
            format!("V2 {name}"),
            volume(&m, &Region::Cylinder { start, end, radius }),
            want,
        );
    }
    rows.end();
}

#[test]
fn v4_v5_mean_of_a_linear_field() {
    let mut rows = Rows::default();
    let m = mesh_h();
    let g = [2.0, -1.0, 0.5];
    let f = |x: Vec3| 1.0 + vec3::dot(g, x);
    let values: Vec<f64> = m.cell_centres().iter().map(|&x| f(x)).collect();
    let want = f(vec3::scale(vec3::add(LO, HI), 0.5));
    let bound: f64 = (0..3).map(|k| f64::abs(g[k]) * H * H / (4.0 * (HI[k] - LO[k]))).sum();
    let error = (boxed(LO, HI).cells(&m).unwrap().mean(&values) - want).abs();
    println!("V4: error {error:.3e}, limit {bound:.3e}");
    rows.holds("V4".into(), error <= bound);
    let inside = |x: Vec3| (0..3).all(|k| LO[k] < x[k] && x[k] < HI[k]);
    let centres = m.cell_centres();
    let whole = (0..m.n_cells())
        .filter(|&c| inside(centres[c]))
        .map(|c| (c, m.cell_volumes()[c]));
    let error = (Cells(whole.collect()).mean(&values) - want).abs();
    println!("V5: error of the rule 'centre inside' {error:.3e}, above {bound:.3e}");
    rows.holds("V5".into(), error > bound);
    rows.end();
}

/// Velocity of the rigid rotation at `speed` about `axis` through `centre`, in the cell centres.
fn rigid(m: &Mesh, speed: f64, axis: Vec3, centre: Vec3) -> Vec<Vec3> {
    let w = vec3::scale(vec3::unit(axis), speed);
    let x = m.cell_centres();
    x.iter().map(|&x| vec3::cross(w, vec3::sub(x, centre))).collect()
}

/// A density that varies.
fn density(m: &Mesh) -> Vec<f64> {
    m.cell_centres().iter().map(|x| 1.0 + x[0] + 0.3 * x[2]).collect()
}

#[test]
fn v6_rigid_rotation_about_any_axis() {
    let mut rows = Rows::default();
    let (axis, centre) = ([1.0, 2.0, 3.0], [0.5, 0.4, 0.3]);
    let region = Region::Cylinder {
        start: [0.3, 0.3, 0.2],
        end: [0.7, 0.5, 0.4],
        radius: 0.15,
    };
    for (name, m) in meshes() {
        let u = rigid(&m, 3.0, axis, centre);
        let cells = region.cells(&m).unwrap();
        let sum = cells.angular_momentum(&m, &density(&m), &u, centre, axis).unwrap();
        rows.equal(format!("V6 {name}"), sum.momentum / sum.inertia, 3.0);
    }
    rows.end();
}

#[test]
fn v7_angular_momentum_of_a_cylinder_of_gas() {
    let mut rows = Rows::default();
    let (radius, rho, speed, axis) = (0.4, 1.2, 3.0, [0.0, 0.0, 1.0]);
    let region = Region::Cylinder {
        start: [0.5, 0.5, 0.12],
        end: [0.5, 0.5, 0.41],
        radius,
    };
    let want = rho * speed * PI * f64::powi(radius, 4) * (0.41 - 0.12) / 2.0;
    for n in [10, 20] {
        let m = box_mesh([n, n, n / 2], [1.0, 1.0, 0.5], [Grading::Uniform; 3]).unwrap();
        let h = 1.0 / n as f64;
        let u = rigid(&m, speed, axis, [0.5, 0.5, 0.0]);
        let cells = region.cells(&m).unwrap();
        let sum = cells.angular_momentum(&m, &vec![rho; m.n_cells()], &u, [0.5, 0.5, 0.0], axis);
        let got = sum.unwrap().momentum;
        let (rel, limit) = ((got - want).abs() / want, 2.0 * h * h / (radius * radius));
        println!(
            "V7 R/h = {:.0}: {got:.8e} against {want:.8e}, relative {rel:.3e}, limit {limit:.3e}",
            radius / h
        );
        rows.holds(format!("V7 {n}"), rel <= limit);
    }
    rows.end();
}

#[test]
fn v8_the_parts_of_a_mesh_add_up() {
    let mut rows = Rows::default();
    let m = mesh_t();
    let (axis, centre) = ([1.0, 2.0, 3.0], [0.1, 0.2, 0.3]);
    let rho = density(&m);
    let f: Vec<f64> = m
        .cell_centres()
        .iter()
        .map(|x| (3.0 * x[0]).sin() + x[1] * x[2])
        .collect();
    let u: Vec<Vec3> = m
        .cell_centres()
        .iter()
        .map(|x| [x[1], x[2] * x[0], 1.0 - x[0]])
        .collect();
    let parts = Decomposition::new(&m, 5, &Bisection::new(BisectionRule::Longest)).unwrap();
    let whole = boxed(LO, HI).cells(&m).unwrap();
    let sums = |c: &Cells| {
        let turn = c.angular_momentum(&m, &rho, &u, centre, axis).unwrap();
        [
            c.volume(),
            c.integral(&f),
            c.mass_integral(&rho, &f),
            c.integral(&rho),
            turn.momentum,
            turn.inertia,
        ]
    };
    let mut added = [0.0; 6];
    for p in 0..5 {
        let own = whole.0.iter().copied().filter(|&(c, _)| parts.part_of_cell[c] == p);
        let own = Cells(own.collect());
        assert!(!own.0.is_empty() && own.0.len() < whole.0.len(), "part {p}");
        for (a, s) in added.iter_mut().zip(sums(&own)) {
            *a += s;
        }
    }
    let want = sums(&whole);
    for (k, name) in ["volume", "integral", "mass integral", "mass", "momentum", "inertia"]
        .iter()
        .enumerate()
    {
        rows.equal(format!("V8 {name}"), added[k], want[k]);
    }
    rows.equal("V8 mean".into(), added[1] / added[0], whole.mean(&f));
    rows.equal("V8 mass mean".into(), added[2] / added[3], whole.mass_mean(&rho, &f));
    rows.end();
}

/// The block moves along x through the box, which stands still, and leaves it.
#[test]
fn v9_a_mesh_that_moves_through_the_region() {
    let mut rows = Rows::default();
    let (m, region) = (mesh_h(), boxed(LO, HI));
    let side = (HI[1] - LO[1]) * (HI[2] - LO[2]);
    let step = 0.05;
    let mut last = volume(&m, &region);
    for k in 1..=14 {
        let s = k as f64 * step;
        let moved = moved_mesh(&m, m.points().iter().map(|&x| vec3::add(x, [s, 0.0, 0.0])).collect()).unwrap();
        let got = volume(&moved, &region);
        rows.equal(format!("V9 at {s:.2}"), got, (HI[0] - s.max(LO[0])) * side);
        rows.holds(
            format!("V9 jump at {s:.2}"),
            last - got <= step * side * (1.0 + 1e-9) && got <= last * (1.0 + LIMIT),
        );
        last = got;
    }
    let gone = moved_mesh(&m, m.points().iter().map(|&x| vec3::add(x, [0.75, 0.0, 0.0])).collect()).unwrap();
    let e = region.cells(&gone).unwrap_err().to_string();
    println!("V9 after it left: {e}");
    rows.holds("V9 left".into(), e.contains("no cell of the mesh is in the region"));
    rows.end();
}
