//! F-1796 (ADR 1852): temperature in steady k-omega SST runs of constant density. Pipes of Reynolds number 50,000 against the
//! correlation of Gnielinski (C), balances (B), a carried scalar (D1), a strip of another temperature (E), the wall fields (G), the
//! key (K1), refusals (R1) and restart files (S). Limits as registered; every test prints its numbers before its assertion.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use rcfd_post::remap::RemapMethod;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Diameter and mean speed 1, `rho cp` = 1.
const NU: f64 = 2e-5;
const T_IN: f64 = 1.0;
const FLUX: f64 = 0.01;
/// The wedge: its angle, and the radius at which a slip wall stands for the axis.
const ANGLE: f64 = 0.5;
const CORE: f64 = 0.01;

/// A directory of its own, deleted at the end of the test.
struct Dir(PathBuf);

impl Dir {
    fn new(tag: &str) -> Dir {
        let path = std::env::temp_dir().join(format!("rcfd_f1796_{}_{tag}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Dir(path)
    }

    /// Write `mesh` and give the text of its path.
    fn mesh(&self, mesh: Mesh) -> String {
        let path = self.0.join("mesh.rcfdmesh");
        let native = NativeMesh {
            mesh: Some(mesh),
            ..Default::default()
        };
        write_file(&path, &native).unwrap();
        path.to_str().unwrap().replace('\\', "/")
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_dir_all(&self.0) {
            eprintln!("{}: {e}", self.0.display());
        }
    }
}

/// How the wall of the pipe is met.
#[derive(Clone, Copy, PartialEq)]
enum Wall {
    /// First cell centre near y+ 1.
    Resolved,
    /// First cell centre near y+ 30.
    Function,
}

/// Cells across the radius.
fn across(wall: Wall, fine: usize) -> (usize, Grading) {
    match wall {
        // u_tau = 0.051: y+ 1 is at a distance of 3.9e-4
        Wall::Resolved => (
            18 * fine,
            Grading::WallLayers {
                first: 1.56e-3 / fine as f64,
                growth: if fine == 2 { 1.15 } else { 1.3225 },
                layers: 14 * fine,
                both: false,
            },
        ),
        Wall::Function => (
            10 * fine,
            Grading::WallLayers {
                first: 0.0235,
                growth: 1.05,
                layers: 4,
                both: false,
            },
        ),
    }
}

/// A wedge of the pipe along x: `ymin` is the wall, `ymax` stands for the axis, `zmin` and `zmax` are its sides.
fn wedge(length: f64, along: usize, wall: Wall, fine: usize) -> Mesh {
    let (n, radial) = across(wall, fine);
    let b = box_mesh(
        [along, n, 1],
        [length, 0.5 - CORE, 1.0],
        [Grading::Uniform, radial, Grading::Uniform],
    )
    .unwrap();
    warp(&b, |x| {
        let (r, a) = (0.5 - x[1], (x[2] - 0.5) * ANGLE);
        [x[0], r * a.cos(), -r * a.sin()]
    })
    .unwrap()
}

const SIDES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];

fn case(mesh: &str, prandtl: f64, wall: &str, iterations: usize, rest: &str) -> String {
    let mut text = format!(
        r#"[mesh]
source = "file"
file = "{mesh}"
[physics]
nu = {NU}
rho = 1.0
cp = 1.0
conductivity = {k:?}
[initial]
velocity = [1.0, 0.0, 0.0]
temperature = {T_IN}
[energy]
enabled = true
buoyancy = false
relax = 1.0
[turbulence]
model = "k_omega_sst"
[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
turbulence_spec = "intensity_viscosity_ratio"
turbulence_intensity = 0.05
turbulence_viscosity_ratio = 50.0
temperature = "fixed"
temperature_value = {T_IN}
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.ymin]
velocity = "fixed"
{wall}
[solver]
algorithm = "simplec"
convection = "linear_upwind"
alpha_u = 0.8
max_iterations = {iterations}
tolerance_u = 1e-13
tolerance_p = 1e-13
{rest}
"#,
        k = NU / prandtl,
    );
    for side in &SIDES[3..] {
        text += &format!("[boundaries.{side}]\nvelocity = \"symmetry\"\n");
    }
    for side in SIDES {
        text += &format!("[reports.{side}]\ntype = \"heat_flow\"\npatch = \"{side}\"\n");
    }
    text
}

fn flux(q: f64) -> String {
    format!("temperature = \"heat_flux\"\nheat_flux_value = {q}")
}

/// The report `name` of `kind` over the wall between two places along the pipe.
fn part(name: &str, kind: &str, from: f64, to: f64) -> String {
    format!(
        "[reports.{name}]\n{kind}\npatch = \"ymin\"\n[reports.{name}.region]\nshape = \"box\"\n\
         box_min = [{from:?}, -1.0, -1.0]\nbox_max = [{to:?}, 1.0, 1.0]\n"
    )
}

fn build(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:#?}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:#?}"))
}

fn finish(sim: &mut Simulation) {
    while !sim.is_done() {
        sim.step();
    }
    assert_eq!(sim.failure(), None);
    println!("   {:?}", sim.last());
}

fn run(text: &str) -> Simulation {
    let mut sim = build(text);
    finish(&mut sim);
    sim
}

fn report(sim: &Simulation, name: &str) -> f64 {
    let (_, value) = sim.report_values().into_iter().find(|(n, _)| n == name).unwrap();
    value.unwrap().value
}

/// Largest difference of two fields.
fn apart(a: &[f64], b: &[f64]) -> f64 {
    assert!(a.len() == b.len() && a.iter().chain(b).all(|x| x.is_finite()));
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max)
}

fn same_bits(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

fn area(sim: &Simulation, patch: &str) -> f64 {
    let m = &sim.geom.mesh;
    m.patch(patch)
        .unwrap()
        .faces()
        .map(|f| vec3::norm(m.face_area_vectors()[f]))
        .sum()
}

/// S1 of the ADR, Eqs. 7.41 and 7.42, for the Reynolds number 1 / NU.
fn gnielinski(prandtl: f64) -> f64 {
    let re = 1.0 / NU;
    let f = (1.82 * re.log10() - 1.64_f64).powi(-2) / 8.0;
    f * (re - 1000.0) * prandtl / (1.0 + 12.7 * f.sqrt() * (prandtl.powf(2.0 / 3.0) - 1.0))
}

/// The pipe of 40 diameters with a wall of given heat flux, and its Nusselt number at 38 over that of the correlation.
fn heated(tag: &str, prandtl: f64, wall: Wall, rest: &str) -> (Simulation, f64) {
    let dir = Dir::new(tag);
    let mesh = dir.mesh(wedge(40.0, 100, wall, 2));
    let near = part("wall_temperature", "type = \"area_average\"\nfield = \"T\"", 37.6, 38.4);
    let sim = run(&case(&mesh, prandtl, &flux(FLUX), 4000, &format!("{rest}\n{near}")));
    // the heat that the wall gave up to there, spread over the section
    let mean = T_IN + FLUX * area(&sim, "ymin") * 38.0 / 40.0 / area(&sim, "xmin");
    let nusselt = FLUX / (report(&sim, "wall_temperature") - mean) * prandtl / NU;
    let y_plus = sim.boundary_field("y_plus").unwrap().into_iter().fold(0.0, f64::max);
    println!(
        "{tag}: largest y+ {y_plus:.2}, Nusselt number {nusselt:.2}, correlation {:.2}",
        gnielinski(prandtl)
    );
    (sim, nusselt / gnielinski(prandtl))
}

/// B1 and B2 on a pipe of [`heated`].
fn balance(tag: &str, sim: &Simulation) {
    let g = &sim.geom;
    let t = sim.boundary_field("T").unwrap();
    let carried: f64 = (g.n_internal..g.mesh.n_faces())
        .map(|f| sim.flux()[f] * (t[f - g.n_internal] - T_IN))
        .sum();
    let given = FLUX * area(sim, "ymin");
    let conducted: f64 = SIDES.iter().map(|s| report(sim, s)).sum();
    let b1 = ((conducted + carried) / given).abs();
    let b2 = (report(sim, "ymin") / given + 1.0).abs();
    println!("{tag}: B1 balance off by {b1:.2e}, limit 1e-8; B2 given flux off by {b2:.2e}, limit 1e-10");
    let b3 = (sim.monitors.last("mass_error_heat").unwrap() / given).abs();
    println!("{tag}: B3 heat of the mass error {b3:.2e}, limit 1e-8");
    assert!(b1 <= 1e-8, "{b1}");
    assert!(b3 <= 1e-8, "{b3}");
    assert!(b2 <= 1e-10, "{b2}");
}

/// The numbers of the array `name` of a VTK file.
fn array(file: &Path, name: &str) -> Option<Vec<f64>> {
    let text = std::fs::read_to_string(file).unwrap();
    let from = text.find(&format!("Name=\"{name}\""))?;
    let body = &text[from + text[from..].find('>')? + 1..];
    let body = &body[..body.find("</DataArray>")?];
    Some(body.split_whitespace().map(|x| x.parse().unwrap()).collect())
}

/// G1 and G2 on a pipe of [`heated`] with a reference temperature of [`T_IN`].
fn fields(sim: &Simulation, dir: &Dir) {
    let (q, h) = (
        sim.boundary_field("wall_heat_flux").unwrap(),
        sim.boundary_field("film_coefficient").unwrap(),
    );
    let t = sim.boundary_field("T").unwrap();
    let (g, m) = (&sim.geom, &sim.geom.mesh);
    let wall = m.patch("ymin").unwrap().faces();
    let sum = (report(sim, "q_sum") / report(sim, "ymin") - 1.0).abs();
    let mut film: f64 = 0.0;
    for f in wall.clone() {
        let i = f - g.n_internal;
        film = film.max((h[i] * (T_IN - t[i]) / q[i] - 1.0).abs());
        // a heated wall: the flux goes into the fluid, and the film coefficient is positive
        assert!(q[i] < 0.0 && h[i] > 0.0, "{} {}", q[i], h[i]);
    }
    println!("G1 sum {sum:.2e}, film coefficient {film:.2e}, limit 1e-12");
    assert!(sum <= 1e-12 && film <= 1e-12);
    let vtu = sim.export_vtu(&dir.0, "solution").unwrap();
    let files = rcfd_api::postproc::write_wall_files(sim, &dir.0).unwrap();
    assert_eq!(files.len(), 1);
    for (name, faces) in [("wall_heat_flux", &q), ("film_coefficient", &h)] {
        let cells = array(&vtu, name).unwrap_or_else(|| panic!("no {name} in solution.vtu"));
        let on_wall = array(&files[0], name).unwrap_or_else(|| panic!("no {name} in {:?}", files[0]));
        assert_eq!(on_wall, faces[wall.start - g.n_internal..wall.end - g.n_internal]);
        let mut at_wall = vec![false; m.n_cells()];
        for f in wall.clone() {
            // one wall face to a cell
            let (c, v) = (m.owner()[f], faces[f - g.n_internal]);
            assert!((cells[c] / v - 1.0).abs() <= 1e-14, "{name}: {} {v}", cells[c]);
            at_wall[c] = true;
        }
        assert!(cells.iter().zip(&at_wall).all(|(v, w)| *w || *v == 0.0), "{name}");
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: a pipe with a resolved wall, run in release")]
fn c1_b_resolved_wall_prandtl_071() {
    let (sim, ratio) = heated("C1", 0.71, Wall::Resolved, "");
    balance("C1", &sim);
    println!("C1 ratio {ratio:.4}, limit 10 %");
    assert!((ratio - 1.0).abs() <= 0.10, "{ratio}");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: two pipes with a wall function, run in release")]
fn c2_b_g_k1_wall_function_prandtl_071() {
    let extra = "[postprocessing]\nderived = [\"wall_heat_flux\", \"film_coefficient\"]\nwall_patches = [\"ymin\"]\n\
                 [reports.q_sum]\ntype = \"area_integral\"\nfield = \"wall_heat_flux\"\npatch = \"ymin\"\n";
    let dir = Dir::new("C2-fields");
    let mesh = dir.mesh(wedge(40.0, 100, Wall::Function, 2));
    let (sim, ratio) = heated("C2", 0.71, Wall::Function, "");
    balance("C2", &sim);
    let with_film = case(&mesh, 0.71, &flux(FLUX), 40, extra);
    let reference = format!("relax = 1.0\nfilm_reference_temperature = {T_IN}");
    fields(&run(&with_film.replace("relax = 1.0", &reference)), &dir);
    println!("C2 ratio {ratio:.4}, limit 20 %");
    assert!((ratio - 1.0).abs() <= 0.20, "{ratio}");
    let (_, less) = heated("K1", 0.71, Wall::Function, "[fluid]\nprandtl_turbulent = 1.8");
    println!(
        "K1 heat transfer with Pr_t = 1.8 over that with 0.9: {:.4}, limit 0.95",
        less / ratio
    );
    assert!(less < 0.95 * ratio, "the key does nothing");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: a pipe with a resolved wall, run in release")]
fn c3_b_resolved_wall_prandtl_5() {
    let (sim, ratio) = heated("C3", 5.0, Wall::Resolved, "");
    balance("C3", &sim);
    println!("C3 ratio {ratio:.4}, limit 20 %");
    assert!((ratio - 1.0).abs() <= 0.20, "{ratio}");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: a pipe with a wall function, run in release")]
fn c4_b_wall_function_prandtl_5() {
    let (sim, ratio) = heated("C4", 5.0, Wall::Function, "");
    balance("C4", &sim);
    println!("C4 ratio {ratio:.4}, limit 20 %");
    assert!((ratio - 1.0).abs() <= 0.20, "{ratio}");
}

/// A quarter of a pipe along x: tetrahedra with moved points, and prism layers of them at the wall.
fn quarter(length: f64, along: usize, n: usize, first: f64, growth: f64, layers: usize) -> Mesh {
    let heights: Vec<f64> = (0..layers).map(|i| first * growth.powi(i as i32)).collect();
    let core = 0.5 - heights.iter().sum::<f64>();
    let (dx, h) = (length / along as f64, core / n as f64);
    let id = |i: usize, s: usize, t: usize| i * (n + 1) * (n + 1) + s * (n + 1) + t;
    let mut points: Vec<Vec3> = Vec::new();
    let mut seed = 1u64;
    let mut moved = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((seed >> 33) as f64 / (1u64 << 31) as f64 - 0.5) * 0.3
    };
    for i in 0..=along {
        for s in 0..=n {
            for t in 0..=n {
                // the square [0, 1]^2 onto the quarter of the circle
                let (a, b) = (s as f64 / n as f64, t as f64 / n as f64);
                let mut x = [
                    i as f64 * dx,
                    core * a * (1.0 - 0.5 * b * b).sqrt(),
                    core * b * (1.0 - 0.5 * a * a).sqrt(),
                ];
                if (1..along).contains(&i) && (1..n).contains(&s) && (1..n).contains(&t) {
                    x = vec3::add(x, [moved() * dx, moved() * h, moved() * h]);
                }
                points.push(x);
            }
        }
    }
    let mut cells: Vec<Vec<Vec<usize>>> = Vec::new();
    for i in 0..along {
        for s in 0..n {
            for t in 0..n {
                let (lo, hi) = (id(i, s, t), id(i + 1, s + 1, t + 1));
                let step = [id(1, 0, 0), id(0, 1, 0), id(0, 0, 1)];
                for (a, b) in [(0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 1)] {
                    let v = [lo, lo + step[a], lo + step[a] + step[b], hi];
                    cells.push(
                        (0..4)
                            .map(|k| (0..4).filter(|&j| j != k).map(|j| v[j]).collect())
                            .collect(),
                    );
                }
            }
        }
    }
    // the triangles on the round side of the core, pushed out layer by layer
    let round = |p: usize| {
        let (s, t) = (p / (n + 1) % (n + 1), p % (n + 1));
        s == n || t == n
    };
    let mut count: HashMap<Vec<usize>, usize> = HashMap::new();
    for f in cells.iter().flatten() {
        let mut key = f.clone();
        key.sort_unstable();
        *count.entry(key).or_default() += 1;
    }
    let ends = |f: &[usize]| {
        [0, along]
            .iter()
            .any(|&i| f.iter().all(|&p| p / ((n + 1) * (n + 1)) == i))
    };
    let mut skin: Vec<Vec<usize>> = count
        .into_iter()
        .filter(|(f, k)| *k == 1 && f.iter().all(|&p| round(p)) && !ends(f))
        .map(|(f, _)| f)
        .collect();
    skin.sort_unstable();
    let mut out: HashMap<(usize, usize), usize> = HashMap::new();
    let mut r = core;
    for (k, height) in heights.iter().rev().enumerate() {
        let scale = (r + height) / core;
        r += height;
        for tri in &skin {
            for &p in tri {
                out.entry((p, k + 1)).or_insert_with(|| {
                    let x = points[p];
                    points.push([x[0], x[1] * scale, x[2] * scale]);
                    points.len() - 1
                });
            }
        }
        for tri in &skin {
            let at = |p: usize, k: usize| if k == 0 { p } else { out[&(p, k)] };
            let (a, b): (Vec<usize>, Vec<usize>) = tri.iter().map(|&p| (at(p, k), at(p, k + 1))).unzip();
            let mut faces = vec![a.clone(), b.clone()];
            faces.extend((0..3).map(|j| {
                let l = (j + 1) % 3;
                vec![a[j], a[l], b[l], b[j]]
            }));
            cells.push(faces);
        }
    }
    // the sides by their place
    let mut once: HashMap<Vec<usize>, (usize, Vec<usize>)> = HashMap::new();
    for f in cells.iter().flatten() {
        let mut key = f.clone();
        key.sort_unstable();
        once.entry(key).or_insert((0, f.clone())).0 += 1;
    }
    let mut outer: Vec<Vec<usize>> = once.into_values().filter(|(k, _)| *k == 1).map(|(_, f)| f).collect();
    outer.sort_unstable();
    let mut patches: Vec<BoundarySpec> = ["xmin", "xmax", "ymin", "ymax", "zmin"]
        .map(|name| BoundarySpec {
            name: name.into(),
            kind: if name == "ymin" {
                PatchKind::Wall
            } else {
                PatchKind::Generic
            },
            faces: Vec::new(),
        })
        .into();
    for f in outer {
        let on = |k: usize, v: f64| f.iter().all(|&p| (points[p][k] - v).abs() < 1e-9);
        let side = match () {
            _ if on(0, 0.0) => 0,
            _ if on(0, length) => 1,
            _ if on(1, 0.0) => 3,
            _ if on(2, 0.0) => 4,
            _ => 2,
        };
        patches[side].faces.push(f);
    }
    Mesh::from_cell_faces(points, &cells, &patches).unwrap()
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: a pipe of tetrahedra and prisms, run in release")]
fn c5_c6_c7_tetrahedra_with_prism_layers() {
    let dir = Dir::new("C5");
    let mesh = quarter(15.0, 75, 5, 7.8e-4, 1.25, 16);
    println!("C5 {} cells", mesh.n_cells());
    let mesh = dir.mesh(mesh);
    let hot = "temperature = \"fixed\"\ntemperature_value = 2.0";
    let with = |limiter: &str| {
        let keys = format!("linear_upwind_gradient = \"point_neighbours\"\nlinear_upwind_limiter = \"{limiter}\"");
        let near = part("near", "type = \"heat_flow\"", 13.6, 14.4)
            + &part("near_area", "type = \"heat_flow\"", 0.0, 14.0)
            + &part("near_temperature", "type = \"area_average\"\nfield = \"T\"", 13.6, 14.4);
        let text = case(&mesh, 0.71, hot, 2500, &format!("{keys}\n{near}"));
        // no side `zmax`
        let text = text
            .replace("[boundaries.zmax]\nvelocity = \"symmetry\"\n", "")
            .replace("[reports.zmax]\ntype = \"heat_flow\"\npatch = \"zmax\"\n", "");
        let sim = run(&text);
        let t = sim.field("T").unwrap();
        let beyond = t.iter().fold(0.0, |m: f64, x| m.max(T_IN - x).max(x - 2.0));
        (sim, beyond)
    };
    let (sim, beyond) = with("barth_jespersen");
    let inlet = area(&sim, "xmin");
    let mean = T_IN - report(&sim, "near_area") / inlet;
    let per_area = -report(&sim, "near") / (area(&sim, "ymin") * 0.8 / 15.0);
    let nusselt = per_area / (report(&sim, "near_temperature") - mean) * 0.71 / NU;
    let ratio = nusselt / gnielinski(0.71);
    println!(
        "C5 Nusselt number {nusselt:.2}, ratio {ratio:.4}, limit 15 %; C6 beyond the ends {beyond:.2e}, limit 1e-3"
    );
    println!("C7 without a limiter: {:.2e}", with("none").1);
    assert!((ratio - 1.0).abs() <= 0.15, "{ratio}");
    assert!(beyond <= 1e-3, "{beyond}");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: four pipes, run in release")]
fn d1_the_temperature_is_a_carried_scalar() {
    for (tag, wall) in [("D1-resolved", Wall::Resolved), ("D1-function", Wall::Function)] {
        let dir = Dir::new(tag);
        let mesh = dir.mesh(wedge(20.0, 50, wall, 1));
        let scalar =
            "[scalars.dye]\nschmidt = 0.9\nrelax = 1.0\n[scalars.dye.boundaries.xmin]\ntype = \"fixed\"\nvalue = 1.0\n\
                      [scalars.dye.boundaries.ymin]\ntype = \"fixed\"\nvalue = 2.0\n";
        let text = case(
            &mesh,
            0.9,
            "temperature = \"fixed\"\ntemperature_value = 2.0",
            4000,
            scalar,
        );
        let sim = run(&text);
        let off = apart(&sim.field("T").unwrap(), &sim.field("dye").unwrap());
        println!("{tag}: temperature and scalar differ by {off:.2e}, limit 1e-10");
        let (flow, _) = text.split_once("[reports.").unwrap();
        let flow = flow
            .replace("[energy]\nenabled = true\nbuoyancy = false\nrelax = 1.0\n", "")
            .replace(scalar, "")
            .replace("max_iterations = 4000", "max_iterations = 300");
        let with = run(&text.replace("max_iterations = 4000", "max_iterations = 300"));
        let without = run(&flow);
        for name in ["ux", "uy", "p", "k", "omega", "nut"] {
            assert!(
                same_bits(&with.field(name).unwrap(), &without.field(name).unwrap()),
                "{tag}: {name} depends on the energy equation"
            );
        }
        assert!(off <= 1e-10, "{off}");
    }
}

/// A pipe of 24 diameters with a wall of 2 and a strip of `strip` between 20 and 22; `rest` of the wall.
fn strip(mesh: &str, rest: f64, strip: f64) -> Simulation {
    let wall = format!(
        "temperature = \"fixed\"\ntemperature_expression = \"{rest:?} [K] + {:?} [K] * step(x - 20 [m]) * step(22 [m] - x)\"",
        strip - rest
    );
    let heat = "type = \"heat_flow\"";
    let film = "type = \"area_average\"\nfield = \"film_coefficient\"";
    let parts = part("before", heat, -1.0, 20.0)
        + &part("strip", heat, 20.0, 22.0)
        + &part("behind", heat, 22.0, 25.0)
        + &part("film_before", film, 18.0, 20.0)
        + &part("film_strip", film, 20.0, 22.0);
    let text = case(mesh, 0.71, &wall, 3000, &parts);
    run(&text.replace(
        "relax = 1.0",
        &format!("relax = 1.0\nfilm_reference_temperature = {T_IN}"),
    ))
}

fn ratio(sim: &Simulation) -> f64 {
    report(sim, "film_strip") / report(sim, "film_before")
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: five pipes, run in release")]
fn e_a_strip_of_another_temperature() {
    let dirs = ["E-fine", "E-coarse", "E-function"].map(Dir::new);
    let fine = dirs[0].mesh(wedge(24.0, 192, Wall::Resolved, 2));
    let coarse = dirs[1].mesh(wedge(24.0, 96, Wall::Resolved, 1));
    let function = dirs[2].mesh(wedge(24.0, 192, Wall::Function, 2));
    let sim = strip(&fine, 2.0, 3.0);
    let sum = ["before", "strip", "behind"]
        .map(|n| report(&sim, n))
        .iter()
        .sum::<f64>();
    let e1 = (sum / report(&sim, "ymin") - 1.0).abs();
    println!("E1 the three parts against the whole {e1:.2e}, limit 1e-12");
    let (both, alone, rest) = (
        strip(&coarse, 2.0, 3.0),
        strip(&coarse, T_IN, 2.0),
        strip(&coarse, 2.0, 2.0),
    );
    let t = |s: &Simulation| s.field("T").unwrap();
    let sum: Vec<f64> = t(&alone).iter().zip(t(&rest)).map(|(a, b)| a + b - T_IN).collect();
    let e2 = apart(&t(&both), &sum) / 2.0;
    println!("E2 sum of two fields {e2:.2e}, limit 1e-10");
    let (a, b, c) = (ratio(&sim), ratio(&both), ratio(&strip(&function, 2.0, 3.0)));
    println!("film coefficient of the strip over that before it: fine {a:.4}, coarse {b:.4}, wall function {c:.4}");
    println!("E3 {:.4}, limit 0.05; E4 {:.4}, limit 0.15", b / a - 1.0, c / a - 1.0);
    assert!(e1 <= 1e-12, "{e1}");
    assert!(e2 <= 1e-10, "{e2}");
    assert!((b / a - 1.0).abs() <= 0.05);
    assert!((c / a - 1.0).abs() <= 0.15);
}

/// The diagnostics of the case and of the run it makes.
fn refused(text: &str) -> Vec<(String, String)> {
    let diags: Vec<Diagnostic> = match Case::parse_toml(text) {
        Err(e) => e,
        Ok(c) => Simulation::new(&c).err().unwrap_or_default(),
    };
    diags.into_iter().map(|d| (d.path, d.message)).collect()
}

#[test]
fn r1_what_is_refused_names_its_key() {
    const WITH: &str = "together with the energy equation";
    const FILM: &str = "energy.film_reference_temperature";
    let dir = Dir::new("R1");
    let mesh = dir.mesh(wedge(2.0, 4, Wall::Function, 1));
    let good = case(&mesh, 0.71, &flux(FLUX), 1, "");
    assert_eq!(refused(&good), vec![]);
    let swap = |from: &str, to: &str| {
        assert!(good.contains(from), "{from}");
        good.replacen(from, to, 1)
    };
    let add = |more: &str| format!("{good}{more}");
    let m = "turbulence.model";
    let region = "[reports.ymin.region]\nshape = \"box\"\nbox_min = [0.0, -1.0, -1.0]\nbox_max = [1.0, 1.0, 1.0]\n";
    let asks = |kind: &str| format!("[reports.r]\ntype = \"{kind}\"\nfield = \"film_coefficient\"\npatch = \"ymin\"\n");
    let rows: Vec<(String, &str, &[&str])> = vec![
        (swap("buoyancy = false\n", ""), m, &[WITH, "energy.buoyancy = false"]),
        (
            swap("\"k_omega_sst\"", "\"k_epsilon\""),
            m,
            &[WITH, "no turbulent heat flux model"],
        ),
        (swap("\"k_omega_sst\"", "\"spalart_allmaras\""), m, &[WITH]),
        (swap("\"simplec\"", "\"pimple\""), m, &[WITH, "solver.algorithm"]),
        (
            swap("\"k_omega_sst\"", "\"k_omega_sst\"\nroughness_height = 1e-3"),
            m,
            &[WITH, "turbulence.roughness_height"],
        ),
        (
            swap("[solver]", "[solver]\nfrozen_flow = true"),
            m,
            &[WITH, "solver.frozen_flow"],
        ),
        (add("[radiation]\nmodel = \"p1\"\n"), m, &[WITH, "radiation.model"]),
        (
            add("[phase_change]\nenabled = true\n"),
            m,
            &[WITH, "phase_change.enabled"],
        ),
        (
            add("[properties.conductivity]\nlaw = \"polynomial\"\ncoefficients = [1e-5]\n"),
            m,
            &[WITH, "[properties]"],
        ),
        (swap("\"heat_flux\"", "\"convection\""), m, &[WITH, "\"convection\""]),
        (add("[solids.block]\nzone = \"all\"\n"), m, &[WITH, "[solids.<name>]"]),
        (
            swap(
                "type = \"heat_flow\"\npatch = \"ymin\"",
                "type = \"heat_flow\"\npatch = \"ymin\"\nconductivity = 1.0",
            ),
            "reports.ymin.conductivity",
            &["turbulence model"],
        ),
        (add(&asks("area_average")), "reports.r.field", &[FILM]),
        (
            swap("relax = 1.0", "relax = 1.0\nfilm_reference_temperature = -0.5"),
            FILM,
            &["0 K or more"],
        ),
        (
            add("[postprocessing]\nderived = [\"film_coefficient\"]\n"),
            "postprocessing.derived",
            &[FILM],
        ),
        (
            add(&region.replace("-1.0, -1.0]", "0.9, 0.9]")),
            "reports.ymin.region",
            &["no face of the patch 'ymin'"],
        ),
        (
            add(&format!(
                "[reports.ymax.region]\n{}",
                region.split_once('\n').unwrap().1.replace("\"box\"", "\"zone\"")
            )),
            "reports.ymax.region.zone",
            &["cell zone"],
        ),
        (
            add(&(asks("mass_flow") + "[reports.r.region]\nshape = \"zone\"\nzone = \"a\"\n")),
            "reports.r.region",
            &["does not use this table"],
        ),
    ];
    for (text, path, words) in rows {
        let found = refused(&text);
        assert!(
            found
                .iter()
                .any(|(p, why)| p == path && words.iter().all(|w| why.contains(w))),
            "{path} {words:?}: {found:#?}"
        );
    }
    // without temperature the two keys have no meaning
    let laminar = good.replace("model = \"k_omega_sst\"", "model = \"laminar\"");
    let found = refused(&format!("{laminar}[fluid]\nprandtl_turbulent = 0.8\n"));
    assert!(found.iter().any(|(p, _)| p == "fluid.prandtl_turbulent"), "{found:#?}");
    // amendment 12: a gas keeps its own refusals, and has no heat flow over a part of a wall
    let gas = format!("{good}{region}[fluid]\ndensity = \"ideal_gas\"\nmode = \"low_mach\"\nprandtl_turbulent = 0.8\n");
    let found = refused(&gas);
    assert!(found.iter().all(|(_, why)| !why.contains(WITH)), "{found:#?}");
    assert!(found.iter().all(|(p, _)| p != "fluid.prandtl_turbulent"), "{found:#?}");
    assert!(
        found
            .iter()
            .any(|(p, why)| p == "reports.ymin.region" && why.contains("constant density")),
        "{found:#?}"
    );
}

#[test]
fn a2_the_keys_at_their_defaults_change_nothing() {
    let dir = Dir::new("A2");
    let mesh = dir.mesh(wedge(4.0, 8, Wall::Function, 1));
    let plain = case(&mesh, 0.71, &flux(FLUX), 20, "");
    let given = plain.replace("relax = 1.0", "relax = 1.0\nfilm_reference_temperature = -1.0")
        + "[fluid]\nprandtl_turbulent = 0.9\n";
    let hash = |t: &str| Case::parse_toml(t).unwrap().tree.content_hash();
    assert_eq!(hash(&plain), hash(&given));
    assert_ne!(hash(&plain), hash(&given.replace("= 0.9\n", "= 0.8\n")));
    let (a, b) = (run(&plain), run(&given));
    assert!(same_bits(&a.field("T").unwrap(), &b.field("T").unwrap()));
}

#[test]
fn s1_a_run_continues_from_its_file() {
    let dir = Dir::new("S1");
    let mesh = dir.mesh(wedge(4.0, 8, Wall::Function, 1));
    let text = |n: usize| case(&mesh, 0.71, &flux(FLUX), n, "");
    let whole = run(&text(60));
    let first = run(&text(25));
    let file = dir.0.join("run.rcfd");
    first.save_restart(&file).unwrap();
    let mut second = build(&text(60));
    let said = second.restart_from(&file, RemapMethod::Conservative, None).unwrap();
    assert_eq!(said["restart"], "exact");
    assert!(said.get("missing").is_none(), "{said}");
    // the heat of the wall is that of the file before the first iteration
    let off = (report(&second, "ymin") / report(&first, "ymin") - 1.0).abs();
    println!("S1 heat flow of the restored state off by {off:.2e}");
    assert!(off <= 1e-12);
    finish(&mut second);
    for name in ["T", "ux", "k", "wall_heat_flux"] {
        assert!(
            same_bits(&whole.field(name).unwrap(), &second.field(name).unwrap()),
            "{name}"
        );
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: three runs of a pipe, run in release")]
fn s2_temperature_joins_a_settled_flow() {
    let dir = Dir::new("S2");
    let mesh = dir.mesh(wedge(20.0, 50, Wall::Function, 1));
    let text = case(&mesh, 0.71, &flux(FLUX), 4000, "");
    let whole = run(&text);
    let flow = text
        .split_once("[reports.")
        .unwrap()
        .0
        .replace("enabled = true", "enabled = false");
    let file = dir.0.join("flow.rcfd");
    run(&flow).save_restart(&file).unwrap();
    let mut later = build(&text.replace("max_iterations = 4000", "max_iterations = 8000"));
    let said = later.restart_from(&file, RemapMethod::Conservative, None).unwrap();
    assert!(said["missing"].to_string().contains("the temperature"), "{said}");
    finish(&mut later);
    let (a, b) = (whole.field("T").unwrap(), later.field("T").unwrap());
    let span = a.iter().fold(0.0, |m: f64, x| m.max(x - T_IN));
    let off = apart(&a, &b) / span;
    println!("S2 off by {off:.2e}, limit 1e-6");
    assert!(off <= 1e-6, "{off}");
}

#[test]
fn m1_a_uniform_temperature_stays_uniform_in_an_unsettled_flow() {
    let dir = Dir::new("M1");
    let mesh = dir.mesh(wedge(20.0, 50, Wall::Function, 1));
    let dye = "[scalars.dye]\nschmidt = 0.9\nrelax = 1.0\ninitial = 300.0\n[scalars.dye.boundaries.xmin]\n\
               type = \"fixed\"\nvalue = 300.0\n";
    let text = case(&mesh, 0.9, "temperature = \"zero_gradient\"", 12, dye)
        .replace("temperature = 1\n", "temperature = 300.0\n")
        .replace("temperature_value = 1\n", "temperature_value = 300.0\n")
        .replace("[solver]\n", "[solver]\npressure_rel_tol = 0.2\n");
    let sim = run(&text);
    let off = |name: &str| {
        let v = sim.field(name).unwrap();
        v.iter().map(|v| (v / 300.0 - 1.0).abs()).fold(0.0, f64::max)
    };
    let (t, dye) = (off("T"), off("dye"));
    let open = sim.monitors.last("continuity").unwrap();
    println!(
        "M1 continuity {open:.2e}: temperature off by {t:.2e}, limit 1e-10; carried scalar, as before, by {dye:.2e}"
    );
    assert!(open > 1e-6, "the flow is settled: {open}");
    assert!(t <= 1e-10, "{t}");
}

/// The wedge with its layers sheared along the wall, so that the lines between the cells there are `slope` times as far along the wall
/// as across it.
fn slanted(slope: f64) -> Mesh {
    const DEEP: f64 = 0.04;
    warp(&wedge(20.0, 100, Wall::Resolved, 2), |x| {
        let y = 0.5 - x[1].hypot(x[2]);
        let ends = (x[0] / 2.0).min((20.0 - x[0]) / 2.0).min(1.0);
        [x[0] + ends * slope * y.min(DEEP), x[1], x[2]]
    })
    .unwrap()
}

/// A mesh of bricks with every brick divided into the six tetrahedra around its diagonal; patches as before.
fn split(b: &Mesh, n: [usize; 3]) -> Mesh {
    // the points by their place in the grid
    let mut axes: [Vec<f64>; 3] = Default::default();
    for (k, axis) in axes.iter_mut().enumerate() {
        *axis = b.points().iter().map(|x| x[k]).collect();
        axis.sort_by(f64::total_cmp);
        axis.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        assert_eq!(axis.len(), n[k] + 1);
    }
    let id = |i: usize, j: usize, k: usize| (i * (n[1] + 1) + j) * (n[2] + 1) + k;
    let mut points = Vec::new();
    for &x in &axes[0] {
        for &y in &axes[1] {
            points.extend(axes[2].iter().map(|&z| [x, y, z]));
        }
    }
    let step = [id(1, 0, 0), id(0, 1, 0), id(0, 0, 1)];
    let mut cells: Vec<Vec<Vec<usize>>> = Vec::new();
    for i in 0..n[0] {
        for j in 0..n[1] {
            for k in 0..n[2] {
                let (lo, hi) = (id(i, j, k), id(i + 1, j + 1, k + 1));
                for (a, b) in [(0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 1)] {
                    let v = [lo, lo + step[a], lo + step[a] + step[b], hi];
                    cells.push(
                        (0..4)
                            .map(|q| (0..4).filter(|&p| p != q).map(|p| v[p]).collect())
                            .collect(),
                    );
                }
            }
        }
    }
    let mut patches: Vec<BoundarySpec> = SIDES
        .map(|name| BoundarySpec {
            name: name.into(),
            kind: if name == "ymin" {
                PatchKind::Wall
            } else {
                PatchKind::Generic
            },
            faces: Vec::new(),
        })
        .into();
    for f in cells.iter().flatten() {
        let on = |k: usize, v: f64| f.iter().all(|&p| points[p][k] == v);
        for k in 0..3 {
            for (side, v) in [axes[k][0], axes[k][n[k]]].into_iter().enumerate() {
                if on(k, v) {
                    patches[2 * k + side].faces.push(f.clone());
                }
            }
        }
    }
    Mesh::from_cell_faces(points, &cells, &patches).unwrap()
}

/// Half a channel of flat tetrahedra, 20 long, from `along` bricks along it.
fn flat_tetrahedra(wall: Wall, along: usize) -> Mesh {
    let (across, grading) = across(wall, 1);
    let n = [along, across, 2];
    let g = [Grading::Uniform, grading, Grading::Uniform];
    split(&box_mesh(n, [20.0, 0.5, 0.2], g).unwrap(), n)
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: a channel of tetrahedra, run in release")]
fn w1_tetrahedra_on_a_wall_of_given_temperature() {
    let dir = Dir::new("W1");
    let n = [60, 8, 2];
    let mesh = split(&box_mesh(n, [6.0, 0.5, 0.2], [Grading::Uniform; 3]).unwrap(), n);
    let wall = "temperature = \"fixed\"\ntemperature_value = 2.0";
    let sim = run(&case(&dir.mesh(mesh), 0.71, wall, 4000, ""));
    let g = &sim.geom;
    let (t, vol) = (sim.field("T").unwrap(), g.mesh.cell_volumes());
    let mean = t.iter().zip(vol).map(|(t, v)| t * v).sum::<f64>() / vol.iter().sum::<f64>();
    let side = sim.boundary_field("T").unwrap();
    let carried: f64 = (g.n_internal..g.mesh.n_faces())
        .map(|f| sim.flux()[f] * (side[f - g.n_internal] - mean))
        .sum();
    let conducted: f64 = SIDES.iter().map(|s| report(&sim, s)).sum();
    let open = sim.monitors.last("mass_error_heat").unwrap();
    let off = ((conducted + carried - open) / report(&sim, "ymin")).abs();
    println!(
        "W1 wall heat {:.6e}, mass error {open:.1e}, balance off by {off:.2e}, limit 1e-8",
        report(&sim, "ymin")
    );
    assert!(off <= 1e-8, "{off}");
}

/// The steepest angle between the line of two cells and the normal of their face, in degrees.
fn steepest(m: &Mesh) -> f64 {
    (0..m.n_internal_faces())
        .map(|f| {
            let d = vec3::sub(m.cell_centres()[m.neighbour()[f]], m.cell_centres()[m.owner()[f]]);
            let s = m.face_area_vectors()[f];
            (vec3::dot(d, s) / vec3::norm(d) / vec3::norm(s)).acos().to_degrees()
        })
        .fold(0.0, f64::max)
}

/// The correction of the velocity by the face fluxes, which a flow on steep faces needs (ADR 0084).
const FACE_FLUX: &str = "velocity_correction = \"face_flux\"\n";

/// Runs on a mesh with steep faces, with `solver` in its table; the run may fail.
fn steep(tag: &str, mesh: Mesh, default_relax: bool, iterations: usize, solver: &str) -> Simulation {
    let dir = Dir::new(tag);
    println!(
        "{tag}: {} cells, steepest face {:.1} degrees",
        mesh.n_cells(),
        steepest(&mesh)
    );
    assert!(steepest(&mesh) >= 80.0);
    let mut text = case(&dir.mesh(mesh), 0.71, &flux(FLUX), iterations, solver);
    if default_relax {
        text = text.replace("relax = 1.0\n", "");
    }
    let mut sim = build(&text);
    while !sim.is_done() {
        sim.step();
    }
    println!("{tag}: {:?}, {:?}", sim.last(), sim.failure());
    sim
}

/// L1 and L4, both missed (ADR 1852, amendment 11): the flow diverges with the default velocity correction. What is held here is that
/// such a run ends with a message that names the cure, never silently.
fn known_miss(tag: &str, mesh: Mesh) {
    let sim = steep(tag, mesh, true, 4000, "");
    let said = sim
        .failure()
        .unwrap_or_else(|| panic!("{tag} settles now: make it a row again"));
    assert!(
        said.contains("temperature grows") && said.contains("velocity_correction") && said.contains("energy.relax"),
        "{said}"
    );
}

/// L1b and L4b.
fn settles(tag: &str, mesh: Mesh, solver: &str) {
    let sim = steep(tag, mesh, true, 4000, solver);
    assert_eq!(sim.failure(), None);
    let left = sim.monitors.last("res_T").unwrap();
    let given = (report(&sim, "ymin") / FLUX / area(&sim, "ymin") + 1.0).abs();
    println!("{tag}: residual {left:.2e}, limit 1e-8; given flux off by {given:.2e}, limit 1e-10");
    assert!(left <= 1e-8 && given <= 1e-10);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: a pipe with a resolved wall, run in release")]
fn l1_layers_with_steep_faces_end_with_the_cure() {
    known_miss("L1", slanted(7.0));
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: a channel of tetrahedra, run in release")]
fn l1b_layers_with_steep_faces_and_face_flux() {
    settles("L1b", slanted(7.0), FACE_FLUX);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: a channel of tetrahedra, run in release")]
fn l4_flat_tetrahedra_at_a_wall_end_with_the_cure() {
    known_miss("L4", flat_tetrahedra(Wall::Function, 78));
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: a channel of tetrahedra, run in release")]
fn l4b_flat_tetrahedra_at_a_wall_and_face_flux() {
    settles("L4b", flat_tetrahedra(Wall::Function, 78), FACE_FLUX);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "heavy: two pipes and a channel, run in release")]
fn l2_a_temperature_that_grows_ends_the_run() {
    let mut ended = 0;
    for (tag, mesh, solver) in [
        ("L2", slanted(30.0), ""),
        ("L2b", flat_tetrahedra(Wall::Resolved, 80), ""),
        ("L2c", slanted(30.0), FACE_FLUX),
    ] {
        let sim = steep(tag, mesh, false, 1000, solver);
        let t = sim.field("T").unwrap();
        let far = t.iter().fold(0.0, |m: f64, t| m.max((t - T_IN).abs()));
        println!("{tag}: farthest from the inlet {far:.3e}");
        assert!(t.iter().all(|t| t.is_finite()));
        if let Some(said) = sim.failure() {
            assert!(
                said.contains("temperature grows") && said.contains("energy.relax"),
                "{said}"
            );
            ended += 1;
        } else {
            // a temperature that keeps within the order of the heated pipe has not grown
            assert!(far <= 1e3, "{tag}: grew to {far:.3e} without a message");
        }
    }
    println!("L2 {ended} of 3 cases grow");
    assert!(ended > 0, "no case grows");
}
