//! F-1752, ADR 1808: `solver.change_along_wall`. The rows V1 to V9 and their limits are those of the registration. The meshes are bricks split
//! into six tetrahedra each, written by [`split_bricks`], and two files of free tetrahedra. Every case text is a `format!` template,
//! so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::diffusion::{laplacian, laplacian_masked};
use rcfd_fv::gradient::least_squares;
use rcfd_fv::wall_offset::{change_of_wall, offset_over_distance, take_change_of_wall};
use rcfd_fv::{FvGeometry, VectorField};
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use std::sync::Arc;

const KEY: &str = "solver.change_along_wall";
const WALL: &str = "change_along_wall = \"wall\"\n";
const CENTRE: &str = "face_velocity = \"face_centre\"\n";
const SIDES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];

/// A gmsh 2.2 text: `n` bricks over the box `size`, each split into six tetrahedra, the inner points moved by up to `0.1` of a
/// cell, every point then put through `map`. `layers` gives the y of the points in place of an even division and splits the
/// bricks of its first and last `prisms` rows into two prisms each.
fn split_bricks(n: [usize; 3], size: Vec3, map: &dyn Fn(Vec3) -> Vec3, layers: Option<(&[f64], usize)>) -> String {
    let id = |i: usize, j: usize, k: usize| 1 + i + (n[0] + 1) * (j + (n[1] + 1) * k);
    let mut seed = 1u64;
    let mut shift = |cell: f64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        0.1 * cell * (2.0 * (seed >> 11) as f64 / (1u64 << 53) as f64 - 1.0)
    };
    let prisms = layers.map_or(0, |l| l.1);
    let (mut points, mut sides, mut cells) = (String::new(), Vec::new(), Vec::new());
    for k in 0..=n[2] {
        for j in 0..=n[1] {
            for i in 0..=n[0] {
                let at = [i, j, k];
                let mut x = [0, 1, 2].map(|d| size[d] * at[d] as f64 / n[d] as f64);
                if let Some((y, _)) = layers {
                    x[1] = y[j];
                }
                if (0..3).all(|d| at[d] > 0 && at[d] < n[d]) && j > prisms && j + prisms < n[1] {
                    let height = layers.map_or(size[1] / n[1] as f64, |(y, _)| y[j + 1] - y[j]);
                    x = [
                        x[0] + shift(size[0] / n[0] as f64),
                        x[1] + shift(height),
                        x[2] + shift(size[2] / n[2] as f64),
                    ];
                }
                let x = map(x);
                points += &format!("{} {:e} {:e} {:e}\n", id(i, j, k), x[0], x[1], x[2]);
            }
        }
    }
    for k in 0..n[2] {
        for j in 0..n[1] {
            for i in 0..n[0] {
                let c = |a: [usize; 3]| id(i + a[0], j + a[1], k + a[2]);
                if j < prisms || j + prisms >= n[1] {
                    // two prisms that stand on the wall, cut along the diagonal of the tetrahedra
                    for t in [[[0, 0], [1, 1], [1, 0]], [[0, 0], [0, 1], [1, 1]]] {
                        let level = |y: usize| t.map(|[a, b]| c([a, y, b]));
                        cells.push((6, [level(0), level(1)].concat()));
                    }
                    continue;
                }
                for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
                    let mut a = [0; 3];
                    let mut tet = vec![c(a)];
                    for d in order {
                        a[d] = 1;
                        tet.push(c(a));
                    }
                    let even = (order[1] + 3 - order[0]) % 3 == 1;
                    if !even {
                        tet.swap(1, 2);
                    }
                    cells.push((4, tet));
                }
            }
        }
    }
    for (side, name) in SIDES.iter().enumerate() {
        let (d, end) = (side / 2, side % 2);
        let (a, b) = [(1, 2), (0, 2), (0, 1)][d];
        debug_assert!(!name.is_empty());
        for p in 0..n[a] {
            for q in 0..n[b] {
                let c = |u: usize, v: usize| {
                    let mut at = [0; 3];
                    (at[d], at[a], at[b]) = (end * n[d], p + u, q + v);
                    id(at[0], at[1], at[2])
                };
                // the sides of prisms are whole, everything else is cut
                let row = if d == 1 {
                    usize::MAX
                } else if a == 1 {
                    p
                } else {
                    q
                };
                let whole = row != usize::MAX && (row < prisms || row + prisms >= n[1]);
                if whole {
                    sides.push((3, side + 1, vec![c(0, 0), c(1, 0), c(1, 1), c(0, 1)]));
                } else {
                    sides.push((2, side + 1, vec![c(0, 0), c(1, 0), c(1, 1)]));
                    sides.push((2, side + 1, vec![c(0, 0), c(1, 1), c(0, 1)]));
                }
            }
        }
    }
    let mut text = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n7\n");
    for (side, name) in SIDES.iter().enumerate() {
        text += &format!("2 {} \"{name}\"\n", side + 1);
    }
    text += "3 7 \"fluid\"\n$EndPhysicalNames\n";
    text += &format!("$Nodes\n{}\n{points}$EndNodes\n", (n[0] + 1) * (n[1] + 1) * (n[2] + 1));
    text += &format!("$Elements\n{}\n", sides.len() + cells.len());
    let all = sides.into_iter().chain(cells.into_iter().map(|(kind, c)| (kind, 7, c)));
    for (e, (kind, tag, nodes)) in all.enumerate() {
        let nodes: Vec<String> = nodes.iter().map(|v| v.to_string()).collect();
        text += &format!("{} {kind} 2 {tag} {tag} {}\n", e + 1, nodes.join(" "));
    }
    text + "$EndElements\n"
}

/// A folder of its own for one test, removed when it ends.
struct Folder(std::path::PathBuf);

impl Folder {
    fn new(test: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("rcfd_f1752_{test}_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    /// The path of the mesh `text`, as a case takes it.
    fn mesh(&self, name: &str, text: &str) -> String {
        let path = self.0.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().replace('\\', "/")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn data(name: &str) -> String {
    format!("{}/tests/data/{name}.msh", env!("CARGO_MANIFEST_DIR")).replace('\\', "/")
}

fn geometry(file: &str) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(rcfd_io::gmsh::read_file(file).unwrap())).unwrap())
}

fn stay(x: Vec3) -> Vec3 {
    x
}

/// The channel mesh of the cause runs with `n` cells across, half as long as it is high.
fn channel(n: usize) -> String {
    split_bricks([n / 2, n, n / 2], [0.5, 1.0, 0.5], &stay, None)
}

// ---- V1 and V2: a flow held on the cells ----

/// Speed over the friction velocity at the distance `y` from a wall, `nu` over the friction velocity being 5e-4.
fn log_law(y: f64) -> f64 {
    let y = y / 5e-4;
    y.min(y.max(1.0).ln() / 0.41 + 5.0)
}

/// With `u = log_law(y) growth(x)` held between walls at y = 0 and 1, the viscosity of a wall function on the wall faces: per wall face
/// the part of the momentum equation that is due to the change along the wall, as the solver has it with the key and
/// without, and the exact one; each over the mean friction. The largest is `[with, without]` of the mean, then the rms error with the key.
fn held(g: &FvGeometry, growth: f64) -> ([f64; 2], f64) {
    let speed = |x: Vec3| log_law(x[1].min(1.0 - x[1]).max(0.0)) * (1.0 + growth * x[0]);
    let mut u = VectorField::uniform("u", g, vec3::ZERO);
    let (cf, cc) = (g.mesh.face_centres(), g.mesh.cell_centres());
    for p in g.mesh.patches() {
        let values = p.faces().map(|f| [speed(cf[f]), 0.0, 0.0]).collect();
        u.set_bc(g, &p.name, Box::new(FixedValue(Profile::PerFace(values))))
            .unwrap();
    }
    let cells: Vec<f64> = cc.iter().map(|x| speed(*x)).collect();
    let ub = u.boundary_values(g);
    let bvals: Vec<f64> = ub.iter().map(|v| v[0]).collect();
    let bc = u.boundary_coeffs(g, 0);
    let mut gamma = vec![5e-4; g.mesh.n_faces()];
    let mut walls = Vec::new();
    for name in ["ymin", "ymax"] {
        let faces = g.mesh.patch(name).unwrap().faces();
        walls.extend(faces.clone().zip(change_of_wall(g, &ub, faces)));
    }
    let mut masked = vec![false; g.mesh.n_faces()];
    for &(f, _) in &walls {
        let dn = g.dn[f - g.n_internal];
        (gamma[f], masked[f]) = (dn / log_law(dn), true);
    }
    let grad = least_squares(g, &cells, &bvals);
    let today = laplacian(g, &gamma, &bc, Some(&grad)).b;
    let none = laplacian_masked(g, &gamma, &bc, Some(&grad), &masked).b;
    let mut with = today.clone();
    take_change_of_wall(g, &gamma, &bc, Some(&grad), &walls, 0, &mut with);
    let (mut friction, mut area, mut square, mut part) = (0.0, 0.0, 0.0, [0.0; 2]);
    for &(f, _) in &walls {
        let c = g.mesh.owner()[f];
        let size = vec3::norm(g.mesh.face_area_vectors()[f]);
        let dn = g.dn[f - g.n_internal];
        let exact = -offset_over_distance(g, f)[0] * growth * log_law(dn) * gamma[f] * size;
        friction += gamma[f] * size * cells[c] / dn;
        area += size;
        // a cell with two wall faces would count twice; none of these meshes has one
        square += size * ((with[c] - none[c] - exact) / size).powi(2);
        part[0] += with[c] - none[c];
        part[1] += today[c] - none[c];
    }
    (part.map(|p| p / friction), (square / area).sqrt() / (friction / area))
}

#[test]
fn v1_nothing_changes_along_a_straight_channel() {
    let folder = Folder::new("v1");
    let meshes = [
        ("split bricks, 8", folder.mesh("8.msh", &channel(8)), 0.10),
        ("split bricks, 16", folder.mesh("16.msh", &channel(16)), 0.10),
        ("free tetrahedra, 8", data("f1747_free_tetrahedra"), 0.05),
    ];
    for (name, file, control) in meshes {
        let ([with, without], _) = held(&geometry(&file), 0.0);
        println!("V1 {name}: {with:.2e} of the friction with the key, {without:.3} without");
        assert!(with.abs() <= 1e-12, "V1 {name}: {with:.2e}");
        assert!(without.abs() >= control, "V1c {name}: {without:.3}");
    }
}

#[test]
fn v2_a_flow_that_grows_along_the_wall() {
    let folder = Folder::new("v2");
    let [coarse, fine] = [8, 16].map(|n| held(&geometry(&folder.mesh(&format!("{n}.msh"), &channel(n))), 2.0).1);
    println!("V2: {coarse:.3e} and {fine:.3e}, ratio {:.2}", coarse / fine);
    assert!(coarse <= 3e-2, "V2: {coarse:.3e}");
    assert!(coarse / fine >= 1.8, "V2: ratio {:.2}", coarse / fine);
}

// ---- V3: a rigid rotation ----

/// The largest error of the slope at the walls in a rotation about an oblique axis, over the largest slope; with the wall's
/// change, and with none.
fn turned(g: &FvGeometry, walls: &[&str]) -> [f64; 2] {
    let w = [0.3, -0.5, 0.8];
    let spin = |x: Vec3| vec3::cross(w, x);
    let ub: Vec<Vec3> = g.mesh.face_centres()[g.n_internal..].iter().map(|x| spin(*x)).collect();
    let (mut worst, mut largest) = ([0.0f64; 2], 0.0f64);
    for name in walls {
        let faces = g.mesh.patch(name).unwrap().faces();
        for (f, change) in faces.clone().zip(change_of_wall(g, &ub, faces)) {
            let i = f - g.n_internal;
            let c = spin(g.mesh.cell_centres()[g.mesh.owner()[f]]);
            let slope = vec3::scale(vec3::sub(ub[i], c), 1.0 / g.dn[i]);
            let exact = vec3::cross(w, g.normal(f));
            largest = largest.max(vec3::norm(exact));
            for (w, s) in worst.iter_mut().zip([vec3::sub(slope, change), slope]) {
                *w = w.max(vec3::norm(vec3::sub(s, exact)));
            }
        }
    }
    worst.map(|e| e / largest)
}

/// The box `x` from 0 to 1, `y` from 0 to 1 bent to a quarter of the gap between the radii 1 and 2.
fn bent(x: Vec3) -> Vec3 {
    let (r, a) = (1.0 + x[1], std::f64::consts::FRAC_PI_2 * (1.0 - x[0]));
    [r * a.cos(), r * a.sin(), x[2]]
}

#[test]
fn v3_a_turning_wall_has_its_exact_slope() {
    let flat = box_mesh([6, 5, 4], [1.0, 0.8, 0.6], [Grading::Uniform; 3]).unwrap();
    let wave = |x: Vec3| {
        let s = [0, 1, 2].map(|d| 0.03 * (7.0 * x[d] + 3.0 * x[(d + 1) % 3]).sin());
        [x[0] + s[1], x[1] + s[2], x[2] + s[0]]
    };
    let warped = FvGeometry::new(Arc::new(warp(&flat, wave).unwrap())).unwrap();
    let folder = Folder::new("v3");
    let gap = geometry(&folder.mesh("gap.msh", &split_bricks([12, 6, 4], [1.0, 1.0, 0.5], &bent, None)));
    let cases = [
        ("warped box", &warped, &SIDES[..]),
        ("gap, tetrahedra", &*gap, &SIDES[2..4]),
    ];
    for (name, g, walls) in cases {
        let [with, none] = turned(g, walls);
        println!("V3 {name}: {with:.2e} with the change of the wall, {none:.2e} with none");
        assert!(with <= 1e-10, "V3 {name}: {with:.2e}");
        assert!(none >= 1e-2, "V3c {name}: {none:.2e}");
    }
}

// ---- solved flows ----

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn solve(text: &str, iterations: usize) -> Simulation {
    let mut sim = Simulation::new(&parse(text)).unwrap_or_else(|e| panic!("{e:?}"));
    sim.run(iterations);
    assert!(sim.failure().is_none(), "{:?}", sim.failure());
    sim
}

fn value(sim: &Simulation, name: &str) -> f64 {
    let all = sim.report_values();
    let found = all.iter().find(|r| r.0 == name).expect(name);
    found.1.as_ref().unwrap_or_else(|e| panic!("{e:?}")).value
}

fn head(file: &str, nu: f64, solver: &str) -> String {
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n[physics]\nnu = {nu}\nrho = 1.0\n\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\
         [solver]\nalgorithm = \"simplec\"\nmax_iterations = 6000\ntolerance_u = 1e-9\ntolerance_p = 1e-9\n{solver}"
    )
}

/// The rms error of the solved velocity between two cylinders of radius 1 and 2, the inner one turning with the speed 1.
fn between_cylinders(file: &str, solver: &str) -> f64 {
    let speed = |r2: f64| (4.0 / r2 - 1.0) / 3.0;
    let side = |name: &str| {
        let law = "(4 / (x*x/1[m^2] + y*y/1[m^2]) - 1) / 3 * 1[1/s]";
        format!(
            "[boundaries.{name}]\nvelocity = \"fixed\"\nvelocity_expression_x = \"-y * {law}\"\nvelocity_expression_y = \"x * {law}\"\n"
        )
    };
    let text = format!(
        "{}[boundaries.ymin]\nvelocity = \"moving_wall\"\nwall_rotation_rate = 1.0\nwall_rotation_axis = [0.0, 0.0, 1.0]\n\
         wall_velocity_projection = \"tangential\"\n\
         [boundaries.ymax]\nvelocity = \"fixed\"\n{}{}",
        head(file, 0.1, solver),
        side("xmin"),
        side("xmax")
    );
    let sim = solve(&text, 3000);
    let (mut sum, mut volume) = (0.0, 0.0);
    let cells = sim.geom.mesh.cell_centres().iter().zip(sim.geom.mesh.cell_volumes());
    for ((x, v), u) in cells.zip(&sim.velocity().values) {
        let w = speed(x[0] * x[0] + x[1] * x[1]);
        let off = vec3::sub(*u, [-x[1] * w, x[0] * w, 0.0]);
        sum += v * vec3::dot(off, off);
        volume += v;
    }
    (sum / volume).sqrt()
}

#[test]
fn v4_flow_between_cylinders_is_not_harmed() {
    let folder = Folder::new("v4");
    let file = folder.mesh("gap.msh", &split_bricks([12, 8, 4], [1.0, 1.0, 0.5], &bent, None));
    let today = between_cylinders(&file, CENTRE);
    let with = between_cylinders(&file, &format!("{CENTRE}{WALL}"));
    println!("V4: rms error {with:.3e} with the key, {today:.3e} today");
    assert!(with <= 1.1 * today, "V4: {:.3}", with / today);
}

#[test]
fn v5_a_plate_that_slides() {
    let folder = Folder::new("v5");
    // the points stay where they are: on moved ones the speed carried through a face, a product of two linear ones, is second order
    let grid = |x: Vec3| x.map(|v| (8.0 * v).round() / 8.0);
    let file = folder.mesh("8.msh", &split_bricks([4, 8, 4], [0.5, 1.0, 0.5], &grid, None));
    let side = |name: &str| {
        format!("[boundaries.{name}]\nvelocity = \"fixed\"\nvelocity_expression_x = \"1 [m/s] * (y / 1 [m])\"\n")
    };
    let text = format!(
        "{}[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"moving_wall\"\nvelocity_value = [1.0, 0.0, 0.0]\n{}{}",
        head(&file, 0.1, &format!("{CENTRE}{WALL}")),
        side("xmin"),
        side("xmax")
    );
    // a symmetry plane gives a face the value of its cell, whose centre lies beside that of the face (ADR 1808, amendment 9)
    let text = ["zmin", "zmax"].iter().fold(text, |t, z| {
        t.replace(&format!("[boundaries.{z}]\nvelocity = \"symmetry\"\n"), &side(z))
    });
    let sim = solve(&text, 3000);
    let cells = sim.geom.mesh.cell_centres().iter().zip(&sim.velocity().values);
    let worst = cells
        .map(|(x, u)| vec3::norm(vec3::sub(*u, [x[1], 0.0, 0.0])))
        .fold(0.0, f64::max);
    println!("V5: {worst:.2e}");
    assert!(worst <= 1e-6, "V5: {worst:.2e}");
}

/// The mean speed in a channel that repeats itself along x, driven by the force `force`, and the reported friction over the force.
fn driven(file: &str, length: Option<f64>, nu: f64, force: f64, solver: &str, model: &str, n: usize) -> [f64; 2] {
    let wall = |w: &str| {
        format!(
            "[boundaries.{w}]\nvelocity = \"fixed\"\n[reports.{w}]\ntype = \"force\"\npatch = \"{w}\"\n\
             component = \"viscous\"\ndirection = [1.0, 0.0, 0.0]\n"
        )
    };
    let pair = length.map_or(String::new(), |l| {
        format!("[mesh.periodic_pairs.x]\na = \"xmin\"\nb = \"xmax\"\ntype = \"translational\"\noffset = [{l:?}, 0.0, 0.0]\n")
    });
    let start = if model.is_empty() { 1.0 } else { 18.0 };
    let text = format!(
        "{}{model}{pair}[initial]\nvelocity = [{start:?}, 0.0, 0.0]\n{}{}[reports.speed]\ntype = \"volume_average\"\nfield = \"ux\"\n",
        head(file, nu, solver).replace("rho = 1.0\n", &format!("rho = 1.0\nbody_force = [{force:?}, 0.0, 0.0]\n")),
        wall("ymin"),
        wall("ymax"),
    );
    let sim = solve(&text, n);
    let volume = sim.geom.mesh.cell_volumes().iter().sum::<f64>();
    let friction = (value(&sim, "ymin") + value(&sim, "ymax")).abs() / (force * volume);
    [value(&sim, "speed"), friction]
}

#[test]
fn v6_a_laminar_channel_hardly_changes() {
    let folder = Folder::new("v6");
    let split = |n: usize| folder.mesh(&format!("{n}.msh"), &channel(n));
    let meshes = [
        ("split bricks, 8", split(8), Some(0.5), 5e-3),
        ("split bricks, 16", split(16), Some(0.5), 2e-3),
        ("free tetrahedra, 8", data("f1752_free_periodic"), None, 1e-2),
    ];
    for (name, file, length, limit) in meshes {
        let [today, with] =
            [CENTRE.to_string(), format!("{CENTRE}{WALL}")].map(|s| driven(&file, length, 0.1, 1.2, &s, "", 3000)[0]);
        println!("V6 {name}: mean speed {with:.5} with the key, {today:.5} today");
        assert!(
            (with / today - 1.0).abs() <= limit,
            "V6 {name}: {:.2e}",
            with / today - 1.0
        );
    }
}

const SST: &str = "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 1.0\nomega_initial = 100.0\n\
                   periodic_seam = { diffusivity = \"pair\" }\n";
const TETRAHEDRA: &str = "linear_upwind_gradient = \"point_neighbours\"\nwall_loads = { stress = \"wall_velocity\" }\n";

#[test]
fn v7_the_reported_friction_carries_the_force() {
    let folder = Folder::new("v7");
    let solver = format!("{CENTRE}{WALL}{TETRAHEDRA}");
    let split = folder.mesh("8.msh", &channel(8));
    let meshes = [
        ("split bricks", split, Some(0.5)),
        ("free tetrahedra", data("f1752_free_periodic"), None),
    ];
    for (name, file, length) in meshes {
        let [speed, friction] = driven(&file, length, 5e-4, 2.0, &solver, SST, 6000);
        println!("V7 {name}: friction over force {friction:.5}, mean speed {speed:.4}");
        assert!((friction - 1.0).abs() <= 5e-3, "V7 {name}: {friction:.5}");
    }
}

#[test]
fn v8_layers_with_y_plus_1_do_not_see_the_key() {
    // 14 layers from y+ 1 at each wall, then 6 rows of tetrahedra
    let mut y = vec![0.0];
    for i in 0..14 {
        y.push(y[i] + 1e-3 * 1.3f64.powi(i as i32));
    }
    let edge = y[14];
    y.extend((1..6).map(|i| edge + (1.0 - 2.0 * edge) * i as f64 / 6.0));
    y.extend((0..=14).rev().map(|i| 1.0 - y[i]).collect::<Vec<_>>());
    let folder = Folder::new("v8");
    let text = split_bricks([4, y.len() - 1, 4], [0.5, 1.0, 0.5], &stay, Some((&y, 14)));
    let file = folder.mesh("layers.msh", &text);
    let [today, with] = ["", WALL].map(|k| {
        driven(
            &file,
            Some(0.5),
            5e-4,
            2.0,
            &format!("{CENTRE}{k}{TETRAHEDRA}"),
            SST,
            6000,
        )[0]
    });
    println!("V8: mean speed {with:.5} with the key, {today:.5} today");
    assert!((with / today - 1.0).abs() <= 2e-3, "V8: {:.2e}", with / today - 1.0);
}

// ---- V9 ----

fn plates(solver: &str) -> String {
    format!(
        "{}[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n",
        head(&data("f1747_free_tetrahedra"), 0.1, solver)
    )
}

#[test]
fn v9_the_default_written_out_changes_nothing() {
    let [plain, written] = ["", "change_along_wall = \"cell\"\n"].map(|k| parse(&plates(k)));
    assert_eq!(plain.tree.content_hash(), written.tree.content_hash());
    assert_eq!(plain.to_toml(), written.to_toml());
    assert!(!plain.to_toml().contains("change_along_wall"));
    let with = parse(&plates(WALL));
    assert_ne!(plain.tree.content_hash(), with.tree.content_hash());
    assert!(with.to_toml().contains("change_along_wall"));
    let [a, b, c] = [plain, written, with].map(|case| {
        let mut sim = Simulation::new(&case).unwrap();
        sim.run(20);
        sim.field("ux").unwrap().iter().map(|v| v.to_bits()).collect::<Vec<_>>()
    });
    assert_eq!(a, b);
    assert_ne!(a, c, "the key does nothing");
}

#[test]
fn v9_refused_where_it_was_not_tried() {
    let base = plates(WALL);
    let algorithm = |name: &str| base.replace("\"simplec\"", &format!("\"{name}\""));
    let with = |more: &str| base.replace(WALL, &format!("{WALL}{more}"));
    let cases = [
        ("coupled", algorithm("coupled")),
        ("piso", algorithm("piso")),
        ("pimple", algorithm("pimple")),
        ("compressible", algorithm("compressible")),
        ("fluid.density", format!("{base}[fluid]\ndensity = \"ideal_gas\"\n")),
        ("multiphase.enabled", format!("{base}[multiphase]\nenabled = true\n")),
        ("frozen_flow", with("frozen_flow = true\n")),
        ("mrf", format!("{base}[sources.turning]\ntype = \"mrf\"\n")),
        ("fan", format!("{base}[components.fan]\ntype = \"fan\"\n")),
        (
            "gradient_boundary",
            with("gradient_boundary = \"dropped\"\ngradient_equations = { momentum = true }\n"),
        ),
    ];
    for (what, text) in cases {
        let found = Case::parse_toml(&text).expect_err(what);
        let mine: Vec<_> = found.iter().filter(|d| d.path == KEY).collect();
        assert_eq!(mine.len(), 1, "V9 {what}: {found:?}");
        assert!(mine[0].message.contains(what), "V9 {what}: {}", mine[0].message);
    }
    parse(&base);
}
