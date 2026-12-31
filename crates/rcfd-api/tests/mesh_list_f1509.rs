//! F-1509, ADR 1673, part A2 (amendment 3): a case names the meshes that its run changes to. Checks W1 (a cylinder that
//! oscillates in a channel, with four changes and without), W2 (the steps end on the times of change), W3 (a gas between two
//! walls through two changes) and W4 (what is refused before the first step). Limits as registered before any run. The negative
//! control N4 is the mutation patch beside this file.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_mesh::gen::warp;
use rcfd_mesh::mesh::BoundarySpec;
use rcfd_mesh::{Mesh, PatchKind};
use rcfd_post::integrals::volume_average;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("rcfd_f1509_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    fn write(&self, file: &str, mesh: Mesh) {
        let native = rcfd_io::native_mesh::NativeMesh {
            mesh: Some(mesh),
            ..Default::default()
        };
        rcfd_io::native_mesh::write_file(self.0.join(file), &native).unwrap();
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn start(text: &str, dir: &Path) -> Result<Simulation, Vec<Diagnostic>> {
    Simulation::new(&Case::parse_toml_in(text, dir)?)
}

fn run(text: &str, dir: &Path) -> Simulation {
    let mut sim = start(text, dir).unwrap_or_else(|e| panic!("{e:?}"));
    while !sim.is_done() {
        sim.step();
        assert_eq!(sim.failure(), None);
    }
    sim
}

/// The `[dynamic_mesh.meshes]` tables of these files and times.
fn later(meshes: &[(&str, f64)]) -> String {
    let one = |(i, (file, time)): (usize, &(&str, f64))| {
        format!("[dynamic_mesh.meshes.m{i}]\nfile = \"{file}\"\ntime = {time}\n")
    };
    meshes.iter().enumerate().map(one).collect()
}

// ---- W1, W2: a cylinder in a channel ----------------------------------------------------------------------------------

/// Faces around the cylinder, by the side of the channel that they look at, and cells outwards.
const SIDES: [(&str, usize); 4] = [("outlet", 20), ("top", 26), ("inlet", 24), ("bottom", 26)];
const AROUND: usize = 96;
const OUT: usize = 28;
const RADIUS: f64 = 0.5;

/// Height of the cylinder at the time `t`.
fn height(t: f64) -> f64 {
    0.125 * (1.0 - (PI * t).cos())
}

/// The channel [-3, 4] x [-3, 3] round a cylinder at `(0, y)`: the points on it turned by `turn` of a face, cells that grow
/// outwards by `growth`.
fn channel(y: f64, turn: f64, growth: f64) -> Mesh {
    let corners = [[4.0, -3.0], [4.0, 3.0], [-3.0, 3.0], [-3.0, -3.0f64]];
    let angle = |c: [f64; 2]| c[1].atan2(c[0]);
    let first = angle(corners[0]);
    let mut outer = Vec::new();
    for (k, (_, n)) in SIDES.iter().enumerate() {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let (from, to) = (angle(a), angle(b));
        let to = if to < from { to + 2.0 * PI } else { to };
        for i in 0..*n {
            // the ray from the middle meets the side `a`, `b`; the first point is the corner itself
            let (sin, cos) = (from + (to - from) * i as f64 / *n as f64).sin_cos();
            let e = [b[0] - a[0], b[1] - a[1]];
            let far = (a[0] * e[1] - a[1] * e[0]) / (cos * e[1] - sin * e[0]);
            outer.push(if i == 0 { a } else { [far * cos, far * sin] });
        }
    }
    let share = |j: usize| (growth.powi(j as i32) - 1.0) / (growth.powi(OUT as i32) - 1.0);
    let mut points = Vec::new();
    for z in [0.0, 0.1] {
        for j in 0..=OUT {
            for (i, o) in outer.iter().enumerate() {
                let a = first + 2.0 * PI * (i as f64 + turn) / AROUND as f64;
                let c = [RADIUS * a.cos(), y + RADIUS * a.sin()];
                let s = share(j);
                points.push([c[0] + s * (o[0] - c[0]), c[1] + s * (o[1] - c[1]), z]);
            }
        }
    }
    let id = |k: usize, j: usize, i: usize| (k * (OUT + 1) + j) * AROUND + i % AROUND;
    let ring = |j: usize, i: usize| vec![id(0, j, i), id(0, j, i + 1), id(1, j, i + 1), id(1, j, i)];
    let (mut cells, mut ends) = (Vec::new(), [Vec::new(), Vec::new()]);
    for j in 0..OUT {
        for i in 0..AROUND {
            let [a, b] = [0, 1].map(|k| vec![id(k, j, i), id(k, j + 1, i), id(k, j + 1, i + 1), id(k, j, i + 1)]);
            let side = |i: usize| vec![id(0, j, i), id(0, j + 1, i), id(1, j + 1, i), id(1, j, i)];
            ends[0].push(a.clone());
            ends[1].push(b.clone());
            cells.push(vec![a, b, ring(j, i), ring(j + 1, i), side(i), side(i + 1)]);
        }
    }
    let patch = |name: &str, kind, faces| BoundarySpec {
        name: name.into(),
        kind,
        faces,
    };
    let [front, back] = ends;
    let on_cylinder = (0..AROUND).map(|i| ring(0, i)).collect();
    let mut patches = vec![
        patch("cylinder", PatchKind::Wall, on_cylinder),
        patch("front", PatchKind::Empty, front),
        patch("back", PatchKind::Empty, back),
    ];
    let mut from = 0;
    for (name, n) in SIDES {
        let faces = (from..from + n).map(|i| ring(OUT, i)).collect();
        patches.push(patch(name, PatchKind::Generic, faces));
        from += n;
    }
    Mesh::from_cell_faces(points, &cells, &patches).unwrap()
}

const CHANGES: [f64; 4] = [0.4, 0.805, 1.2, 1.605];
const DT: f64 = 0.01;
const END: f64 = 2.0;

fn cylinder_case(more: &str) -> String {
    format!(
        r#"
[mesh]
source = "file"
file = "first.rcfdmesh"
[physics]
nu = 0.01
rho = 1.0
[initial]
velocity = [1.0, 0.0, 0.0]
[boundaries.inlet]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.top]
velocity = "symmetry"
[boundaries.bottom]
velocity = "symmetry"
[boundaries.cylinder]
velocity = "fixed"
[solver]
algorithm = "pimple"
time_scheme = "euler"
convection = "linear_upwind"
dt = {DT}
end_time = {END}
[dynamic_mesh]
enabled = true
deformation = "smoothing"
moving_patches = ["cylinder"]
fixed_patches = ["inlet", "outlet", "top", "bottom"]
displacement_expression_y = "0.125 [m] * (1 - cos(3.141592653589793 * t / 1 [s]))"
{more}[reports.fx]
type = "force"
patch = "cylinder"
direction = [1.0, 0.0, 0.0]
[reports.fy]
type = "force"
patch = "cylinder"
direction = [0.0, 1.0, 0.0]
"#
    )
}

/// The value at `t` of a line through the points of a monitor.
fn at(sim: &Simulation, name: &str, t: f64) -> f64 {
    let s = sim.monitors.get(name).unwrap();
    let i = s.x.partition_point(|x| *x < t).clamp(1, s.x.len() - 1);
    let part = (t - s.x[i - 1]) / (s.x[i] - s.x[i - 1]);
    s.y[i - 1] + part * (s.y[i] - s.y[i - 1])
}

#[test]
fn w1_w2_a_cylinder_oscillates_through_four_changes() {
    let dir = Folder::new("cylinder");
    dir.write("first.rcfdmesh", channel(0.0, 0.0, 1.10));
    let files = ["a.rcfdmesh", "b.rcfdmesh", "c.rcfdmesh", "d.rcfdmesh"];
    let shapes = [(1.0 / 3.0, 1.12), (2.0 / 3.0, 1.09), (1.0 / 3.0, 1.11), (0.0, 1.10)];
    for ((file, t), (turn, growth)) in files.iter().zip(CHANGES).zip(shapes) {
        dir.write(file, channel(height(t), turn, growth));
    }
    let list: Vec<(&str, f64)> = files.into_iter().zip(CHANGES).collect();
    let one = run(&cylinder_case(""), &dir.0);
    let many = run(
        &cylinder_case(&format!("wall_difference = 1e-4\n{}", later(&list))),
        &dir.0,
    );

    // W2: every time of change is the end of a step, and each change is recorded once
    let times = &many.monitors.get("fx").unwrap().x;
    let changes = many.monitors.get("mesh_volume_step").unwrap();
    assert_eq!(changes.x.len(), CHANGES.len());
    for (t, done) in CHANGES.iter().zip(&changes.x) {
        let near = times.iter().map(|x| (x / t - 1.0).abs()).fold(f64::INFINITY, f64::min);
        println!("W2 change at {t}: a step ends {near:.1e} of the time from it (limit 1e-12)");
        assert!(near <= 1e-12 && (done / t - 1.0).abs() <= 1e-12);
    }
    assert!((many.time() / END - 1.0).abs() <= 1e-12);
    // W8: equal steps from one change to the next
    let steps = &many.monitors.get("dt").unwrap().y;
    let (mut from, mut start, mut apart) = (0, 0.0, 0.0f64);
    for t in CHANGES.into_iter().chain([END]) {
        let n = ((t - start) / DT - 1e-6).ceil() as usize;
        let leg = &steps[from..from + n];
        let sum: f64 = leg.iter().sum();
        println!("W8 up to {t}: {n} steps of {:.6e} s", leg[0]);
        assert!((sum / (t - start) - 1.0).abs() <= 1e-9, "{sum:e}");
        apart = leg.iter().map(|d| (d / leg[0] - 1.0).abs()).fold(apart, f64::max);
        (from, start) = (from + n, t);
    }
    println!("W8: steps of one leg differ by {apart:.1e} (limit 1e-9)");
    assert_eq!(from, steps.len());
    assert!(apart <= 1e-9, "{apart:e}");
    println!("W2 volume steps {:?}", changes.y);
    assert!(many.monitors.get("worst_cell_ratio").is_some());

    // W1: the force from 0.2 on, over the peak without changes
    let length = |x: f64, y: f64| x.hypot(y);
    let late = |t: &&f64| **t >= 0.2;
    let one_times = &one.monitors.get("fx").unwrap().x;
    let force = |t: &f64| length(at(&one, "fx", *t), at(&one, "fy", *t));
    let peak = one_times.iter().filter(late).map(force).fold(0.0, f64::max);
    let (mut sum, mut n, mut largest) = (0.0, 0, (0.0f64, 0.0));
    for t in times.iter().filter(late) {
        let d = ["fx", "fy"].map(|name| at(&many, name, *t) - at(&one, name, *t));
        let off = length(d[0], d[1]) / peak;
        sum += off * off;
        n += 1;
        if off > largest.0 {
            largest = (off, *t);
        }
    }
    let rms = (sum / n as f64).sqrt();
    println!(
        "W1 force off by {rms:.3e} rms (limit 2e-2), {:.3e} at most, at {} s (limit 1e-1); peak {peak:.4e}",
        largest.0, largest.1
    );
    assert!(peak > 0.0 && rms <= 0.02, "{rms:e}");
    assert!(largest.0 <= 0.1, "{largest:?}");
}

// ---- W3: a gas between two walls --------------------------------------------------------------------------------------

const GAMMA: f64 = 1.4;
const GAS_END: f64 = 0.05;
const LENGTH: f64 = 0.1;
const LEFT: f64 = 0.02;
const RIGHT: f64 = 0.015;
const GAS_CHANGES: [f64; 2] = [0.0155, 0.034];

/// Where the two ends of the box stand at the time `t`.
fn ends(t: f64) -> [f64; 2] {
    let t = t / GAS_END;
    [LEFT * t, LENGTH - 0.5 * RIGHT * (1.0 - (PI * t).cos())]
}

fn gas_case(mode: &str, n: [usize; 3], more: &str) -> String {
    let sides = ["ymin", "ymax", "zmin", "zmax"]
        .map(|n| format!("[boundaries.{n}]\nvelocity = \"symmetry\"\n"))
        .concat();
    let [nx, ny, nz] = n;
    format!(
        r#"
[mesh]
generator = "box_3d"
nx = {nx}
ny = {ny}
nz = {nz}
lx = {LENGTH}
ly = 0.03
lz = 0.03
[fluid]
density = "ideal_gas"
gas_constant = 287.0
gamma = {GAMMA}
mode = "{mode}"
reference_pressure = 1e5
inner_iterations = 100
inner_tolerance = 1e-9
[energy]
enabled = true
relax = 1.0
[initial]
temperature = 300.0
pressure = 1e5
{sides}[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[solver]
algorithm = "pimple"
time_scheme = "euler"
dt = 1e-3
end_time = {GAS_END}
alpha_u = 0.9
alpha_p = 1.0
momentum_rel_tol = 1e-8
momentum_max_iter = 2000
pressure_rel_tol = 1e-8
pressure_max_iter = 20000
[dynamic_mesh]
enabled = true
deformation = "smoothing"
{more}[dynamic_mesh.wall_motions.left]
patches = ["xmin"]
displacement_expression_x = "{LEFT} [m] * t / {GAS_END} [s]"
[dynamic_mesh.wall_motions.right]
patches = ["xmax"]
displacement_expression_x = "-{half} [m] * (1 - cos(3.141592653589793 * t / {GAS_END} [s]))"
[reports.mass]
type = "volume_integral"
field = "rho"
"#,
        half = 0.5 * RIGHT,
    )
}

/// The box with `n` cells and its ends where they stand at the time `t`.
fn gas_mesh(n: [usize; 3], t: f64) -> Mesh {
    let box_mesh = build_mesh(&Case::parse_toml(&gas_case("compressible", n, "")).unwrap()).unwrap();
    let [a, b] = ends(t);
    warp(&box_mesh, |p| [a + p[0] / LENGTH * (b - a), p[1], p[2]]).unwrap()
}

fn report(sim: &Simulation, name: &str) -> f64 {
    let (_, value) = sim.report_values().into_iter().find(|(n, _)| n == name).unwrap();
    value.unwrap().value
}

/// The volume average of the absolute pressure, a field that a report cannot name.
fn pressure(sim: &Simulation) -> f64 {
    volume_average(&sim.geom, &sim.field("p_abs").unwrap())
}

fn squeeze(mode: &str) {
    let dir = Folder::new(mode);
    dir.write("a.rcfdmesh", gas_mesh([10, 4, 3], GAS_CHANGES[0]));
    dir.write("b.rcfdmesh", gas_mesh([7, 3, 5], GAS_CHANGES[1]));
    let list = later(&[("a.rcfdmesh", GAS_CHANGES[0]), ("b.rcfdmesh", GAS_CHANGES[1])]);
    let mut sim = start(&gas_case(mode, [12, 3, 3], &list), &dir.0).unwrap_or_else(|e| panic!("{e:?}"));
    let (p0, mut mass) = (pressure(&sim), report(&sim, "mass"));
    let (mut law, mut drift, mut place) = (0.0f64, 0.0f64, 0.0f64);
    let mut cells = vec![sim.geom.n_cells()];
    while !sim.is_done() {
        sim.step();
        assert_eq!(sim.failure(), None);
        let ends = ends(sim.time());
        let mesh = &sim.geom.mesh;
        for (name, want) in ["xmin", "xmax"].iter().zip(ends) {
            for f in mesh.patch(name).unwrap().faces() {
                for &q in mesh.face_points(f) {
                    place = place.max((mesh.points()[q][0] - want).abs() / LENGTH);
                }
            }
        }
        if cells.last() != Some(&mesh.n_cells()) {
            cells.push(mesh.n_cells());
        }
        let volume = (ends[1] - ends[0]) / LENGTH;
        law = law.max((pressure(&sim) / p0 * volume.powf(GAMMA) - 1.0).abs());
        let m = report(&sim, "mass");
        drift = drift.max((m / mass - 1.0).abs());
        mass = m;
    }
    println!(
        "W3 {mode}: p V^gamma off by {law:.3e} (limit 2e-2); mass per step {drift:.2e} (limit 1e-10); ends {place:.2e} (limit 1e-9)"
    );
    assert_eq!(cells, [12 * 3 * 3, 10 * 4 * 3, 7 * 3 * 5]);
    assert_eq!(sim.monitors.get("mesh_pressure_step").unwrap().y.len(), 2);
    assert!(law <= 0.02, "{mode}: {law:e}");
    assert!(drift <= 1e-10, "{mode}: {drift:e}");
    assert!(place <= 1e-9, "{mode}: {place:e}");
}

#[test]
fn w3_a_gas_is_pushed_together_through_two_changes_compressible() {
    squeeze("compressible");
}

#[test]
fn w3_a_gas_is_pushed_together_through_two_changes_low_mach() {
    squeeze("low_mach");
}

// ---- W4: refusals -----------------------------------------------------------------------------------------------------

#[test]
fn w4_what_does_not_fit_is_refused_before_the_first_step() {
    let dir = Folder::new("refused");
    let t = GAS_CHANGES[0];
    dir.write("a.rcfdmesh", gas_mesh([10, 4, 3], t));
    dir.write("early.rcfdmesh", gas_mesh([10, 4, 3], 0.0));
    // the same box with everything on one patch
    let whole = gas_mesh([4, 3, 3], t);
    let cells: Vec<Vec<Vec<usize>>> = (0..whole.n_cells())
        .map(|c| (whole.cell_faces(c).iter().map(|&f| whole.face_points(f).to_vec())).collect())
        .collect();
    let one_patch = Mesh::from_cell_faces(whole.points().to_vec(), &cells, &[]).unwrap();
    dir.write("one_patch.rcfdmesh", one_patch);

    let gas = |more: &str| gas_case("compressible", [12, 3, 3], more);
    let good = gas(&later(&[("a.rcfdmesh", t)]));
    if let Err(e) = start(&good, &dir.0) {
        panic!("the case that the others are made from is refused: {e:?}");
    }
    let swap = |from: &str, to: &str| {
        assert!(good.contains(from), "{from}");
        good.replacen(from, to, 1)
    };
    let (meshes, file, time) = (
        "dynamic_mesh.meshes",
        "dynamic_mesh.meshes.m0.file",
        "dynamic_mesh.meshes.m0.time",
    );
    let smoothing = "deformation = \"smoothing\"\n";
    let cases = [
        ("no such file", gas(&later(&[("none.rcfdmesh", t)])), file),
        ("no file named", gas(&later(&[("", t)])), file),
        ("other patches", gas(&later(&[("one_patch.rcfdmesh", t)])), file),
        ("the mesh of another time", gas(&later(&[("early.rcfdmesh", t)])), file),
        ("at the start", gas(&later(&[("a.rcfdmesh", 0.0)])), time),
        ("at the end", gas(&later(&[("a.rcfdmesh", GAS_END)])), time),
        (
            "two at once",
            gas(&later(&[("a.rcfdmesh", t), ("a.rcfdmesh", t + 1e-7)])),
            "dynamic_mesh.meshes.m1.time",
        ),
        (
            "a difference without meshes",
            gas("wall_difference = 1e-4\n"),
            "dynamic_mesh.wall_difference",
        ),
        (
            "a difference above the largest",
            swap(smoothing, &format!("{smoothing}wall_difference = 5e-3\n")),
            "dynamic_mesh.wall_difference",
        ),
        (
            "rigid",
            swap(smoothing, "deformation = \"rigid\"\n"),
            "dynamic_mesh.deformation",
        ),
        (
            "a body",
            swap(smoothing, &format!("{smoothing}motion = \"six_dof\"\n")),
            meshes,
        ),
        ("a real gas", swap("\"ideal_gas\"", "\"real_gas\""), meshes),
        (
            "the explicit compressible solver",
            swap("algorithm = \"pimple\"", "algorithm = \"compressible\""),
            meshes,
        ),
        (
            "the adaptive step",
            swap("alpha_u = 0.9", "alpha_u = 0.9\nmax_courant_rms = 0.5"),
            meshes,
        ),
        (
            "turbulence",
            swap("[solver]", "[turbulence]\nmodel = \"k_omega_sst\"\n[solver]"),
            meshes,
        ),
    ];
    for (what, text, key) in cases {
        let e = start(&text, &dir.0).err().unwrap_or_else(|| panic!("{what}: accepted"));
        let found = e.iter().find(|d| d.path == key);
        println!("W4 {what}: {:?}", found.map(|d| &d.message));
        assert!(found.is_some(), "{what}: nothing at {key} in {e:?}");
    }

    // what is sized to the mesh, in the incompressible solver
    dir.write("first.rcfdmesh", channel(0.0, 0.0, 1.10));
    dir.write("next.rcfdmesh", channel(height(0.4), 0.0, 1.12));
    let list = later(&[("next.rcfdmesh", 0.4)]);
    let text = cylinder_case(&list).replacen(
        "[boundaries.outlet]",
        "velocity_expression_x = \"1 [m/s] * (1 + 0 * t / 1 [s])\"\n[boundaries.outlet]",
        1,
    );
    let e = start(&text, &dir.0).err().expect("a velocity expression: accepted");
    assert!(e.iter().any(|d| d.path == meshes), "a velocity expression: {e:?}");
    // the points on the cylinder are the same, so no difference has to be allowed
    if let Err(e) = start(&cylinder_case(&list), &dir.0) {
        panic!("the same points on the cylinder are refused: {e:?}");
    }
}
