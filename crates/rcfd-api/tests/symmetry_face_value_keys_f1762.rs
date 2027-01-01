//! F-1762, ADR 1818: `solver.symmetry_face_value` together with `solver.face_velocity` (F-1747) and `solver.change_along_wall`
//! (F-1752), the rows F3, F4, F5, F7 and F11 with the limits of the registration. Every case text is a `format!` template, so
//! `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use std::collections::HashMap;

const MINE: &str = "symmetry_face_value = \"face_centre\"\n";
const OTHERS: &str = "face_velocity = \"face_centre\"\nchange_along_wall = \"wall\"\n";
const SIDES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];

/// Tetrahedra with named sides: the points, the triangles of each side and the cells.
#[derive(Clone)]
struct Tets {
    points: Vec<Vec3>,
    sides: Vec<(String, Vec<[usize; 3]>)>,
    cells: Vec<[usize; 4]>,
}

impl Tets {
    /// Bricks of the edge 1/8 over `n` of them, each split into six tetrahedra, the inner points moved by up to `moved` of a brick.
    /// `mirrored`: each brick is split as the mirror image of its neighbours; otherwise all the same way.
    fn bricks(n: [usize; 3], mirrored: bool, moved: f64) -> Tets {
        let id = |p: [usize; 3]| p[0] + (n[0] + 1) * (p[1] + (n[1] + 1) * p[2]);
        let mut seed = 1u64;
        let mut points = Vec::new();
        for i in 0..(n[0] + 1) * (n[1] + 1) * (n[2] + 1) {
            let at = [i % (n[0] + 1), i / (n[0] + 1) % (n[1] + 1), i / (n[0] + 1) / (n[1] + 1)];
            let inside = (0..3).all(|d| at[d] > 0 && at[d] < n[d]);
            points.push(at.map(|a| {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let random = 2.0 * (seed >> 11) as f64 / (1u64 << 53) as f64 - 1.0;
                (a as f64 + if inside { moved * random } else { 0.0 }) / 8.0
            }));
        }
        let (mut sides, mut cells) = (vec![Vec::new(); 6], Vec::new());
        for b in 0..n[0] * n[1] * n[2] {
            let brick = [b % n[0], b / n[0] % n[1], b / n[0] / n[1]];
            for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
                let mut at = [0; 3];
                let mut tet = vec![at];
                for d in order {
                    at[d] = 1;
                    tet.push(at);
                }
                let turned = |d: usize, v: usize| if mirrored && brick[d] % 2 == 1 { 1 - v } else { v };
                let tet: Vec<[usize; 3]> = tet
                    .iter()
                    .map(|p| [0, 1, 2].map(|d| brick[d] + turned(d, p[d])))
                    .collect();
                for skip in 0..4 {
                    let face: Vec<[usize; 3]> = (0..4).filter(|i| *i != skip).map(|i| tet[i]).collect();
                    for d in 0..3 {
                        for (end, v) in [0, n[d]].into_iter().enumerate() {
                            if face.iter().all(|p| p[d] == v) {
                                sides[2 * d + end].push([id(face[0]), id(face[1]), id(face[2])]);
                            }
                        }
                    }
                }
                cells.push([id(tet[0]), id(tet[1]), id(tet[2]), id(tet[3])]);
            }
        }
        Tets {
            points,
            sides: SIDES.iter().map(|s| s.to_string()).zip(sides).collect(),
            cells,
        }
    }

    /// The tetrahedra of a gmsh 2.2 file of this folder.
    fn read(file: &str) -> Tets {
        let text = std::fs::read_to_string(format!("{}/tests/data/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let block = |name: &str| {
            let lines = text.lines().skip_while(|l| l.trim() != name).skip(2);
            lines
                .take_while(|l| !l.starts_with("$End"))
                .map(|l| l.split_whitespace().collect::<Vec<_>>())
                .collect::<Vec<_>>()
        };
        let number = |s: &str| s.parse::<usize>().unwrap();
        let names = block("$PhysicalNames");
        let mut sides: Vec<(usize, String, Vec<[usize; 3]>)> = names
            .iter()
            .filter(|l| l[0] == "2")
            .map(|l| (number(l[1]), l[2].trim_matches('"').to_string(), Vec::new()))
            .collect();
        let (mut points, mut ids) = (Vec::new(), HashMap::new());
        for l in block("$Nodes") {
            ids.insert(number(l[0]), points.len());
            points.push([1, 2, 3].map(|k| l[k].parse::<f64>().unwrap()));
        }
        let mut cells = Vec::new();
        for l in block("$Elements") {
            let nodes: Vec<usize> = l[3 + number(l[2])..].iter().map(|s| ids[&number(s)]).collect();
            match l[1] {
                "2" => {
                    let side = sides.iter_mut().find(|s| s.0 == number(l[3])).unwrap();
                    side.2.push([nodes[0], nodes[1], nodes[2]]);
                }
                "4" => cells.push([nodes[0], nodes[1], nodes[2], nodes[3]]),
                _ => {}
            }
        }
        Tets {
            points,
            sides: sides.into_iter().map(|s| (s.1, s.2)).collect(),
            cells,
        }
    }

    /// The mesh and its mirror image at the side `plane`, which is normal to the axis `d`.
    fn with_mirror_image(&self, d: usize, plane: &str) -> Tets {
        let mut all = self.clone();
        let at = all.sides.iter().position(|s| s.0 == plane).unwrap();
        let on: Vec<usize> = all.sides.remove(at).1.into_iter().flatten().collect();
        let level = self.points[on[0]][d];
        let image: Vec<usize> = (0..self.points.len())
            .map(|i| {
                if on.contains(&i) {
                    all.points[i][d] = level;
                    return i;
                }
                let mut x = self.points[i];
                x[d] = 2.0 * level - x[d];
                all.points.push(x);
                all.points.len() - 1
            })
            .collect();
        for (_, side) in &mut all.sides {
            let more: Vec<_> = side.iter().map(|t| t.map(|i| image[i])).collect();
            side.extend(more);
        }
        all.cells.extend(self.cells.iter().map(|t| t.map(|i| image[i])));
        all
    }

    /// The gmsh 2.2 file `name` in a folder of this test, as a case takes it.
    fn write(&self, folder: &Folder, name: &str) -> String {
        let mut used = vec![false; self.points.len()];
        self.cells.iter().flatten().for_each(|i| used[*i] = true);
        let mut text = format!(
            "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n{}\n",
            self.sides.len() + 1
        );
        for (k, (side, _)) in self.sides.iter().enumerate() {
            text += &format!("2 {} \"{side}\"\n", k + 1);
        }
        text += &format!(
            "3 99 \"fluid\"\n$EndPhysicalNames\n$Nodes\n{}\n",
            used.iter().filter(|u| **u).count()
        );
        for (i, x) in self.points.iter().enumerate().filter(|(i, _)| used[*i]) {
            text += &format!("{} {:e} {:e} {:e}\n", i + 1, x[0], x[1], x[2]);
        }
        let triangles: usize = self.sides.iter().map(|s| s.1.len()).sum();
        text += &format!("$EndNodes\n$Elements\n{}\n", triangles + self.cells.len());
        let mut e = 0;
        for (k, (_, side)) in self.sides.iter().enumerate() {
            for t in side {
                e += 1;
                text += &format!("{e} 2 2 {0} {0} {1} {2} {3}\n", k + 1, t[0] + 1, t[1] + 1, t[2] + 1);
            }
        }
        for t in &self.cells {
            e += 1;
            let [a, mut b, mut c, d] = *t;
            let [x, y, z] = [b, c, d].map(|i| vec3::sub(self.points[i], self.points[a]));
            if vec3::dot(vec3::cross(x, y), z) < 0.0 {
                (b, c) = (c, b);
            }
            text += &format!("{e} 4 2 99 99 {} {} {} {}\n", a + 1, b + 1, c + 1, d + 1);
        }
        let path = folder.0.join(name);
        std::fs::write(&path, text + "$EndElements\n").unwrap();
        path.to_str().unwrap().replace('\\', "/")
    }
}

/// A folder of its own for one test, removed when it ends.
struct Folder(std::path::PathBuf);

impl Folder {
    fn new(test: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("rcfd_f1762_{test}_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_dir_all(&self.0) {
            eprintln!("{}: {e}", self.0.display());
        }
    }
}

fn solve(text: &str, its: usize) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
    sim.run(its);
    assert!(sim.failure().is_none(), "{:?}", sim.failure());
    sim
}

/// The mean velocity by volume.
fn mean(sim: &Simulation) -> Vec3 {
    let (mut sum, mut volume) = ([0.0; 3], 0.0);
    for (u, v) in sim.velocity().values.iter().zip(sim.geom.mesh.cell_volumes()) {
        vec3::axpy(&mut sum, *v, *u);
        volume += v;
    }
    vec3::scale(sum, 1.0 / volume)
}

fn planes(names: &[&str]) -> String {
    let plane = |n: &&str| format!("[boundaries.{n}]\nvelocity = \"symmetry\"\n");
    names.iter().map(plane).collect()
}

#[test]
fn f3_a_plate_that_slides() {
    let folder = Folder::new("f3");
    let file = Tets::bricks([4, 8, 4], false, 0.0).write(&folder, "8.msh");
    let side = |name: &str| {
        format!("[boundaries.{name}]\nvelocity = \"fixed\"\nvelocity_expression_x = \"1 [m/s] * (y / 1 [m])\"\n")
    };
    let cross = |solver: &str| {
        let text = format!(
            "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n[physics]\nnu = 0.1\nrho = 1.0\n\
             [solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\nmax_iterations = 3000\n\
             tolerance_u = 1e-12\ntolerance_p = 1e-12\n{solver}\
             [boundaries.ymin]\nvelocity = \"fixed\"\n\
             [boundaries.ymax]\nvelocity = \"moving_wall\"\nvelocity_value = [1.0, 0.0, 0.0]\n{}{}{}",
            side("xmin"),
            side("xmax"),
            planes(&["zmin", "zmax"])
        );
        let sim = solve(&text, 3000);
        let all = sim.velocity().values.iter();
        all.map(|u| u[1].hypot(u[2])).fold(0.0, f64::max)
    };
    let (with, without) = (cross(&format!("{OTHERS}{MINE}")), cross(OTHERS));
    println!("F3: largest speed across {with:.2e} with the key, {without:.2e} without (1e-8)");
    assert!(with <= 1e-8, "F3: {with:.2e}");
    assert!(without >= 5e-4, "F3, the fault itself: {without:.2e}");
}

/// A channel between y = 0 and 1, driven by a force, that repeats itself along x over `length`; `across`: also along z over that
/// width, symmetry planes otherwise.
fn channel(file: &str, length: f64, across: Option<f64>, laminar: bool, solver: &str) -> Vec3 {
    let repeat = |a: &str, offset: [f64; 3]| {
        format!("[mesh.periodic_pairs.{a}]\na = \"{a}min\"\nb = \"{a}max\"\ntype = \"translational\"\noffset = {offset:?}\n")
    };
    let (nu, force, speed) = if laminar { (0.1, 1.2, 1.0) } else { (5e-4, 2.0, 18.0) };
    let model = if laminar {
        ""
    } else {
        "wall_loads = { stress = \"wall_velocity\", cell_offset = \"corrected\" }\n\
         [turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 1.0\nomega_initial = 100.0\nperiodic_seam = { diffusivity = \"pair\" }\n"
    };
    let text = format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n{}{}[physics]\nnu = {nu}\nrho = 1.0\nbody_force = [{force:?}, 0.0, 0.0]\n\
         [initial]\nvelocity = [{speed:?}, 0.0, 0.0]\n\
         [solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\nlinear_upwind_gradient = \"point_neighbours\"\n\
         max_iterations = 8000\ntolerance_u = 1e-8\ntolerance_p = 1e-8\n{solver}{model}\
         [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n{}",
        repeat("x", [length, 0.0, 0.0]),
        across.map_or(String::new(), |w| repeat("z", [0.0, 0.0, w])),
        if across.is_none() {
            planes(&["zmin", "zmax"])
        } else {
            String::new()
        }
    );
    mean(&solve(&text, 8000))
}

#[test]
fn f4_half_a_channel_and_the_whole_one() {
    let folder = Folder::new("f4");
    let half = Tets::read("f1762_free_periodic.msh");
    let whole = half.with_mirror_image(2, "zmax");
    // the mirror image of zmin goes by the same name
    let whole = Tets {
        sides: split_z(&whole),
        ..whole
    };
    let (a, b) = (half.write(&folder, "half.msh"), whole.write(&folder, "whole.msh"));
    let off = |laminar: bool, solver: &str| {
        let [half, whole] = [&a, &b].map(|f| channel(f, 0.5, None, laminar, solver));
        println!("F4 laminar {laminar} {solver:?}: half {half:.4?}, whole {whole:.4?}");
        (half[0] / whole[0] - 1.0).abs()
    };
    let all = format!("{OTHERS}{MINE}");
    let (laminar, without, turbulent) = (off(true, &all), off(true, OTHERS), off(false, &all));
    println!("F4: laminar {laminar:.2e} (2e-3), without the key {without:.2e}, turbulent {turbulent:.2e} (5e-3)");
    assert!(laminar <= 2e-3, "F4 laminar: {laminar:.2e}");
    assert!(
        laminar < without,
        "F4: {laminar:.2e} against {without:.2e} without the key"
    );
    assert!(turbulent <= 5e-3, "F4 turbulent: {turbulent:.2e}");
}

/// The sides of a mesh mirrored at a plane normal to z: its `zmin` parted into the two ends.
fn split_z(mesh: &Tets) -> Vec<(String, Vec<[usize; 3]>)> {
    let low = mesh.points.iter().map(|x| x[2]).fold(f64::MAX, f64::min);
    let mut sides = mesh.sides.clone();
    let at = sides.iter().position(|s| s.0 == "zmin").unwrap();
    let (min, max) = sides
        .remove(at)
        .1
        .into_iter()
        .partition(|t| mesh.points[t[0]][2] < low + 1e-9);
    sides.extend([("zmin".to_string(), min), ("zmax".to_string(), max)]);
    sides
}

#[test]
fn f5_half_a_cylinder_and_the_whole_one() {
    let folder = Folder::new("f5");
    let half = Tets::read("f1762_half_cylinder.msh");
    let whole = half.with_mirror_image(1, "ymin");
    let drag = |mesh: &Tets, name: &str, sides: &[&str]| {
        let text = format!(
            "[mesh]\nsource = \"file\"\nfile = \"{}\"\n[physics]\nnu = 0.05\nrho = 1.0\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n\
             [solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\nlinear_upwind_gradient = \"point_neighbours\"\n\
             max_iterations = 3000\ntolerance_u = 1e-8\ntolerance_p = 1e-8\n{OTHERS}{MINE}\
             [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
             [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[boundaries.body]\nvelocity = \"fixed\"\n{}\
             [reports.drag]\ntype = \"force\"\npatch = \"body\"\ndirection = [1.0, 0.0, 0.0]\n",
            mesh.write(&folder, name),
            planes(sides)
        );
        let sim = solve(&text, 3000);
        let all = sim.report_values();
        all.iter().find(|r| r.0 == "drag").unwrap().1.as_ref().unwrap().value
    };
    let a = 2.0 * drag(&half, "half.msh", &["ymin", "ymax", "zmin", "zmax"]);
    let b = drag(&whole, "whole.msh", &["ymax", "zmin", "zmax"]);
    let off = a / b - 1.0;
    println!(
        "F5: drag {:.4} half, {:.4} whole (coefficients): {off:+.2e} (5e-3)",
        a / 0.25,
        b / 0.25
    );
    assert!(off.abs() <= 5e-3, "F5: {off:.2e}");
}

#[test]
fn f7_layers_that_turn_a_corner_with_the_other_keys() {
    let file = format!("{}/tests/data/f1747_kinked_duct.msh", env!("CARGO_MANIFEST_DIR")).replace('\\', "/");
    let loss = |solver: &str| {
        let text = format!(
            "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n[physics]\nnu = 1e-5\nrho = 1.0\n[initial]\nvelocity = [0.5, 0.0, 0.0]\n\
             [turbulence]\nmodel = \"k_omega_sst\"\n\
             [solver]\nalgorithm = \"simplec\"\nmax_iterations = 1500\ntolerance_u = 1e-7\ntolerance_p = 1e-7\n\
             linear_upwind_gradient = \"point_neighbours\"\nlinear_upwind_limiter = \"barth_jespersen\"\n\
             velocity_correction = \"face_flux\"\nalpha_u = 0.8\n{solver}\
             [boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\nturbulence_spec = \"intensity_length\"\n\
             turbulence_intensity = 0.05\nturbulence_length = 0.07\n\
             [boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n{}\
             [boundaries.w1]\nvelocity = \"fixed\"\n[boundaries.w2]\nvelocity = \"fixed\"\n\
             [reports.p]\ntype = \"area_average\"\nfield = \"p\"\npatch = \"inlet\"\n",
            planes(&["zmin", "zmax"])
        );
        let sim = solve(&text, 1500);
        let all = sim.report_values();
        2.0 * all.iter().find(|r| r.0 == "p").unwrap().1.as_ref().unwrap().value
    };
    let (with, without) = (loss(&format!("{OTHERS}{MINE}")), loss(OTHERS));
    let off = with / without - 1.0;
    println!("F7: loss {with:.4} with the key, {without:.4} without: {off:+.2e} (0.05)");
    assert!(off.abs() <= 0.05, "F7: {off:.2e}");
}

/// F11 (amendment 2): the same mesh between planes and with periodic sides.
fn f11(width: usize) {
    let folder = Folder::new(&format!("f11_{width}"));
    let file = Tets::bricks([4, 8, width], true, 0.1).write(&folder, "m.msh");
    for others in ["", OTHERS] {
        let between = channel(&file, 0.5, None, false, &format!("{others}{MINE}"));
        let periodic = channel(&file, 0.5, Some(width as f64 / 8.0), false, others);
        let off = between[0] / periodic[0] - 1.0;
        println!("F11 width {width} {others:?}: planes {between:.3?}, periodic {periodic:.3?}: {off:+.2e} (0.02)");
        assert!(off.abs() <= 0.02, "F11: {off:.2e}");
    }
}

#[test]
fn f11_planes_and_periodic_sides_agree_at_width_8() {
    f11(8);
}

#[test]
fn f11_planes_and_periodic_sides_agree_at_width_16() {
    f11(16);
}
