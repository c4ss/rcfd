//! F-404 (ADR 0307): the piston on an elastic bar of ADR 0434 written as a flow case with `[cosim]` and `[solid]` and a solid
//! case file, run by `rcfd_api::solid_coupled`, against the same piston set up by library calls (A1, A1b, A5, NC1), its
//! frequency (A2), the report (A3), the refusals with key and line (A4) and a case without the table (A6).
//!
//! The limits, set-ups and mutations were registered in ADR 0307 before this file existed. The library set-up is that of
//! `crates/rcfd-post/tests/si_fsi_piston.rs` (copied, that file is not edited), with the two settings a case fixes: the
//! corrected component diagonal and the absolute tolerance 1e-14 of the momentum solver.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::Simulation;
use rcfd_api::solid_coupled::{run_coupled_file, CoupledRun};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fem::builders::hex_box;
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::transient::{LoadHistory, LoadTable, TransientOptions};
use rcfd_fem::{Constraint, Load, Material, SolidModel};
use rcfd_fv::bc::{FixedValue, Symmetry};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::cosim::{coupled_step, CouplingSettings, FlowWall, Fluid, InterfaceMap, MapSettings, Structure};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::motion::moved_mesh;
use rcfd_mesh::Mesh;
use rcfd_post::solid_dynamic::DynamicSolid;
use rcfd_post::solid_fsi::ChannelMotion;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const L_S: f64 = 4.0;
const W: f64 = 1.0;
const E: f64 = 2e11;
const RHO_S: f64 = 7850.0;
const L_F: f64 = 32.0;
const NU: f64 = 1e-4;
const U: f64 = 1e-3;
const STEPS: usize = 1001;
const TOL: f64 = 1e-6;

/// The first root of `x tan x = rhs` on `(0, pi/2)`.
fn root(rhs: f64) -> f64 {
    let (mut lo, mut hi) = (0.0f64, PI / 2.0);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if mid * mid.tan() < rhs {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// How the solid starts.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Start {
    /// The static solution of the release traction by the solver.
    Release,
    /// The same as the exact field `U x/L_s` of ADR 0434 D4 (library only).
    Exact,
    /// The first mode of the bar, no load.
    Mode,
}

#[derive(Debug, Clone, Copy)]
struct Piston {
    ratio: f64,
    /// Fluid cells across the section: 4 matching, 6 the 3:2 wall.
    m: usize,
    least_squares: bool,
    start: Start,
    steps: usize,
    /// Young's modulus of the solid.
    e: f64,
}

impl Piston {
    fn new(ratio: f64, least_squares: bool, steps: usize) -> Self {
        Piston {
            ratio,
            m: 4,
            least_squares,
            start: Start::Release,
            steps,
            e: E,
        }
    }
    fn omega(&self) -> f64 {
        root(1.0 / self.ratio) * (E / RHO_S).sqrt() / L_S
    }
    fn dt(&self) -> f64 {
        2.0 * PI / self.omega() / 100.0
    }
    fn rho_f(&self) -> f64 {
        self.ratio * RHO_S * L_S / L_F
    }
    fn traction(&self) -> f64 {
        E * U / L_S
    }
    /// The norm of the interface forces of the release traction: `P A_e/4` at the corners of the 16 faces of the end.
    fn force_scale(&self) -> f64 {
        let quarter = self.traction() * W * W / 16.0 / 4.0;
        let share = |i: usize| if i == 0 || i == 4 { 1.0 } else { 2.0 };
        let sum: f64 = (0..25).map(|k| (quarter * share(k % 5) * share(k / 5)).powi(2)).sum();
        sum.sqrt()
    }
    fn channel(&self) -> Mesh {
        let mesh = box_mesh(
            [24, self.m, self.m],
            [L_F, W, W],
            [Grading::Expansion(15.0), Grading::Uniform, Grading::Uniform],
        )
        .unwrap();
        let points = mesh.points().iter().map(|p| [p[0] + L_S, p[1], p[2]]).collect();
        moved_mesh(&mesh, points).unwrap()
    }
}

// ---- the library set-up (ADR 0434 D4) -------------------------------------------------------------------------------------

struct Library {
    displacement: Vec<Vec<Vec3>>,
    iterations: Vec<usize>,
    residuals: Vec<Vec<f64>>,
}

fn tight(tol_abs: f64) -> rcfd_linalg::SolveControl {
    rcfd_linalg::SolveControl {
        tol_abs,
        tol_rel: 1e-13,
        max_iter: 5000,
    }
}

/// Fluid at rest, `p = 0`, on `mesh0` with its points at `points`.
fn flow(mesh0: &Mesh, points: Vec<Vec3>) -> PimpleSolver {
    let geom = Arc::new(FvGeometry::new(Arc::new(moved_mesh(mesh0, points).unwrap())).unwrap());
    let mut u = VectorField::uniform("U", &geom, vec3::ZERO);
    for name in ["ymin", "ymax", "zmin", "zmax"] {
        u.set_bc(&geom, name, Box::new(Symmetry)).unwrap();
    }
    let mut pr = ScalarField::uniform("p", &geom, 0.0);
    pr.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut s = PimpleSettings::piso(NU);
    s.convection = ConvScheme::Central;
    s.momentum_solver = tight(1e-14);
    s.pressure_solver = tight(1e-16);
    s.component_diagonal = true;
    PimpleSolver::new(geom, u, pr, s)
}

fn library(c: &Piston) -> Library {
    let mut model = SolidModel::new(hex_box([0.0; 3], [L_S, W, W], [20, 4, 4]).unwrap());
    let steel = Material::isotropic_elastic(c.e, 0.0, RHO_S, 0.0).unwrap();
    model.add_material("all", steel).unwrap();
    for i in 0..3 {
        model.add_constraint(Constraint::displacement("xmin", i, 0.0)).unwrap();
    }
    if c.start != Start::Mode {
        model
            .add_load(Load::traction("xmax", [c.traction(), 0.0, 0.0]))
            .unwrap();
    }
    let (dt, dofs) = (c.dt(), model.dof_map());
    let n = dofs.n_equations();
    let u0: Vec<f64> = match c.start {
        Start::Release => {
            let r = solve_static(&model, &StaticOptions::default()).unwrap();
            r.displacement_values().to_vec()
        }
        Start::Exact => {
            let mut u = vec![0.0; n];
            for (node, x) in model.mesh().nodes().iter().enumerate() {
                if let Some(e) = dofs.equation(node, 0) {
                    u[e] = U * x[0] / L_S;
                }
            }
            u
        }
        Start::Mode => {
            let r = modal_analysis(&model, &ModalOptions::new(1)).unwrap();
            r.modes[0].iter().map(|x| MODE_AMPLITUDE * x).collect()
        }
    };
    let loads: Vec<LoadHistory> = match c.start {
        Start::Mode => Vec::new(),
        _ => {
            let table = LoadTable::new(vec![(0.0, 1.0), (dt, 0.0), ((c.steps + 2) as f64 * dt, 0.0)]).unwrap();
            vec![LoadHistory::model_loads(&model, table).unwrap()]
        }
    };
    let mut solid = DynamicSolid::new("solid", &model, "xmax", &loads, &TransientOptions::new(dt), 1).unwrap();
    solid.start(0.0, &u0, &vec![0.0; n]).unwrap();
    let at = |node: usize, i: usize| dofs.equation(node, i).map_or(0.0, |e| u0[e]);
    let first: Vec<Vec3> = solid
        .interface()
        .nodes()
        .iter()
        .map(|&q| [at(q, 0), at(q, 1), at(q, 2)])
        .collect();

    let mesh0 = c.channel();
    let motion = ChannelMotion::new(&mesh0, "xmin", 0, L_F, 1e-9).unwrap();
    let wall = |points: Vec<Vec3>| {
        let m = motion.clone().into_motion();
        FlowWall::new(flow(&mesh0, points), "xmin", &mesh0, c.rho_f(), NU, m).unwrap()
    };
    let probe = wall(mesh0.points().to_vec());
    let map = InterfaceMap::build(
        &solid.node_coordinates(),
        &solid.elements(),
        &probe.point_coordinates(),
        probe.face_points(),
        &if c.m == 4 {
            MapSettings::projection(1e-9)
        } else {
            MapSettings::bilinear_projection(1e-9)
        },
    )
    .unwrap()
    .0;
    let start = motion.positions(&map.displacement_to_points(&first).unwrap()).unwrap();
    let mut fluid = wall(start);
    let settings = CouplingSettings {
        tolerance: TOL,
        force_scale: c.force_scale(),
        max_iterations: 20,
        ..if c.least_squares {
            CouplingSettings::least_squares(0.5)
        } else {
            CouplingSettings::aitken(0.5)
        }
    };
    let mut out = Library {
        displacement: vec![first],
        iterations: Vec::new(),
        residuals: Vec::new(),
    };
    for _ in 0..c.steps {
        let s = coupled_step(&mut fluid, &mut solid, &map, dt, &settings).unwrap();
        out.iterations.push(s.iterations);
        out.residuals.push(s.residuals);
        out.displacement.push(s.node_displacements);
    }
    out
}

// ---- the files ------------------------------------------------------------------------------------------------------------

/// The tip of the first mode of the bar is `sqrt(2/(rho_s A L_s))`: about `U` with this factor.
const MODE_AMPLITUDE: f64 = 0.125;

const SOLID: &str = "case = \"bar.toml\"\nsurface_set = \"xmax\"\n";

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rcfd-f404-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn flow_text(c: &Piston, solid: &str) -> String {
    let sides: String = ["ymin", "ymax", "zmin", "zmax"]
        .iter()
        .map(|s| format!("[boundaries.{s}]\nvelocity = \"symmetry\"\n"))
        .collect();
    format!(
        "title = \"piston\"\n[mesh]\nsource = \"file\"\nfile = \"channel.rcfd-mesh\"\n[physics]\nnu = {NU:e}\nrho = {:?}\n\
         [boundaries.xmin]\nvelocity = \"zero_gradient\"\n[boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         pressure_value = 0.0\n{sides}[solver]\nalgorithm = \"piso\"\nconvection = \"central\"\nn_correctors = 2\nalpha_u = 1.0\n\
         alpha_p = 1.0\nmomentum_rel_tol = 1e-13\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\nmomentum_max_iter = 5000\n\
         pressure_max_iter = 5000\ndt = {:e}\n[cosim]\npatch = \"xmin\"\nsmoothing_method = \"channel\"\n[solid]\n{solid}",
        c.rho_f(),
        c.dt(),
    )
}

fn solid_text(c: &Piston) -> String {
    let (load, initial) = match c.start {
        Start::Mode => (
            String::new(),
            format!("initial = \"mode\"\nmode = 1\namplitude = {MODE_AMPLITUDE:?}\n"),
        ),
        _ => (
            format!(
                "[loads.hold]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [{:?}, 0.0, 0.0]\n",
                c.traction()
            ),
            String::new(),
        ),
    };
    format!(
        "title = \"bar\"\n[mesh]\nelement = \"hex8\"\nlengths = [{L_S:?}, {W:?}, {W:?}]\ndivisions = [20, 4, 4]\n[materials.steel]\n\
         youngs_modulus = {:?}\npoisson_ratio = 0.0\ndensity = {RHO_S:?}\n[constraints.clamp]\nset = \"xmin\"\n\
         components = [\"x\", \"y\", \"z\"]\n{load}[transient]\ntime_step = {:e}\nsteps = {}\n{initial}",
        c.e,
        c.dt(),
        c.steps
    )
}

fn write(dir: &Path, c: &Piston, flow: &str, solid: &str) -> PathBuf {
    let mesh = NativeMesh {
        mesh: Some(c.channel()),
        ..NativeMesh::default()
    };
    write_file(dir.join("channel.rcfd-mesh"), &mesh).unwrap();
    std::fs::write(dir.join("bar.toml"), solid).unwrap();
    let path = dir.join("flow.toml");
    std::fs::write(&path, flow).unwrap();
    path
}

fn from_files(name: &str, c: &Piston) -> CoupledRun {
    let dir = folder(name);
    let table = format!(
        "{SOLID}start = \"{}\"\nmapping = \"{}\"\nmax_distance = 1e-9\nupdate = \"{}\"\ntolerance = {TOL:e}\nforce_scale = {:e}\n",
        if c.start == Start::Mode { "file" } else { "release" },
        if c.m == 4 { "projection" } else { "bilinear_projection" },
        if c.least_squares { "least_squares" } else { "aitken" },
        c.force_scale()
    );
    let path = write(&dir, c, &flow_text(c, &table), &solid_text(c));
    let run = run_coupled_file(&path).unwrap_or_else(|e| panic!("{name}: {e:?}"));
    let _ = std::fs::remove_dir_all(&dir);
    run
}

/// The largest difference of any component at any time, over `U`, and the number of values whose bits differ.
fn apart(a: &[Vec<Vec3>], b: &[Vec<Vec3>]) -> (f64, usize) {
    assert_eq!(a.len(), b.len());
    let mut worst = (0.0f64, 0);
    for (x, y) in a.iter().zip(b) {
        assert_eq!(x.len(), y.len());
        for (p, q) in x.iter().flatten().zip(y.iter().flatten()) {
            assert!(p.is_finite() && q.is_finite());
            worst.0 = worst.0.max((p - q).abs() / U);
            worst.1 += usize::from(p.to_bits() != q.to_bits());
        }
    }
    worst
}

/// The frequency by the zero crossings of the mean axial displacement (ADR 0434 D8).
fn frequency(dt: f64, history: &[Vec<Vec3>]) -> f64 {
    let x: Vec<f64> = history
        .iter()
        .map(|q| q.iter().map(|v| v[0]).sum::<f64>() / q.len() as f64)
        .collect();
    let mut c = Vec::new();
    for i in 1..x.len() {
        if (x[i - 1] > 0.0) != (x[i] > 0.0) {
            c.push(dt * ((i - 1) as f64 + x[i - 1] / (x[i - 1] - x[i])));
        }
    }
    assert!(c.len() >= 3, "too few crossings: {}", c.len());
    PI * (c.len() - 1) as f64 / (c[c.len() - 1] - c[0])
}

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn ten_periods(name: &str, ratio: f64, least_squares: bool) {
    let c = Piston::new(ratio, least_squares, STEPS);
    let files = from_files(name, &c);
    let lib = library(&c);
    let (worst, bits) = apart(&files.displacement, &lib.displacement);
    let a1 = worst <= 1e-12;
    println!(
        "A1 {name}: {worst:e} U, {bits} values differ in bits (limit 1e-12 U): {}",
        met(a1)
    );
    let exact = library(&Piston {
        start: Start::Exact,
        ..c
    });
    let (near, _) = apart(&files.displacement, &exact.displacement);
    let a1b = near <= 1e-8;
    println!("A1b {name}: {near:e} U (limit 1e-8 U): {}", met(a1b));
    let shift = frequency(files.time_step, &files.displacement) / c.omega() - 1.0;
    let a2 = shift.abs() <= 0.02;
    println!("A2 {name}: {shift:e} (limit 0.02): {}", met(a2));
    let rows = files.report["steps"].as_array().unwrap();
    let equal = rows
        .iter()
        .zip(lib.iterations.iter().zip(&lib.residuals))
        .filter(|(r, (k, e))| {
            let own: Vec<f64> = r["residuals"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_f64().unwrap())
                .collect();
            r["iterations"] == **k && own == **e && own.len() == **k && r["converged"] == true
        })
        .count();
    let a3 = rows.len() == STEPS && equal == STEPS;
    println!(
        "A3 {name}: {} steps in the report, {equal} with the iterations and residuals of the library (limit {STEPS}); most \
         iterations {:?}: {}",
        rows.len(),
        lib.iterations.iter().max(),
        met(a3)
    );
    assert!(a1 && a1b && a2 && a3);
}

#[test]
fn a1_a2_a3_ratio_4_with_aitken() {
    ten_periods("r4", 4.0, false);
}

#[test]
fn a1_a2_a3_ratio_half_with_least_squares() {
    ten_periods("r05", 0.5, true);
}

#[test]
fn a5_and_nc1_other_maps_and_starts() {
    let base = Piston::new(4.0, false, 50);
    let wide = Piston { m: 6, ..base };
    let mode = Piston {
        start: Start::Mode,
        ..base
    };
    let mut ok = true;
    for (name, c) in [("wide", wide), ("mode", mode)] {
        let files = from_files(name, &c);
        let (worst, bits) = apart(&files.displacement, &library(&c).displacement);
        let moved = files
            .displacement
            .iter()
            .flatten()
            .flatten()
            .fold(0.0f64, |m, x| m.max(x.abs()))
            / U;
        let good = worst <= 1e-12 && moved > 0.1;
        println!(
            "A5 {name}: {worst:e} U, {bits} values differ in bits (limit 1e-12 U), largest displacement {moved:.3} U: {}",
            met(good)
        );
        ok &= good;
    }
    let stiffer = Piston {
        e: E * (1.0 + 1e-6),
        ..base
    };
    let (seen, _) = apart(
        &from_files("stiffer", &stiffer).displacement,
        &library(&base).displacement,
    );
    println!("NC1: {seen:e} U (at least 1e-10 U): {}", met(seen >= 1e-10));
    assert!(ok && seen >= 1e-10);
}

/// The line of the first line of `text` that starts with `start`.
fn line(text: &str, start: &str) -> Option<usize> {
    text.lines().position(|l| l.starts_with(start)).map(|i| i + 1)
}

fn has(errs: &[Diagnostic], path: &str, line: Option<usize>, needle: &str) -> bool {
    line.is_some()
        && errs
            .iter()
            .any(|e| e.path == path && e.line == line && e.message.contains(needle))
}

#[test]
fn a4_refusals_name_the_key_and_the_line() {
    let dir = folder("refusals");
    let c = Piston::new(4.0, false, 2);
    let (flow, solid) = (flow_text(&c, SOLID), solid_text(&c));
    let transient = solid.find("[transient]").unwrap();
    let dt = format!("dt = {:e}", c.dt());
    let plus = |key: &str| format!("{flow}{key}\n");
    // name, flow case, solid case, key, the start of the line, a part of the message
    let rows: Vec<(&str, String, String, &str, &str, &str)> = vec![
        (
            "missing patch",
            flow.replace("patch = \"xmin\"", "patch = \"nope\""),
            solid.clone(),
            "cosim.patch",
            "patch",
            "no patch 'nope'",
        ),
        (
            "no patch named",
            flow.replace("patch = \"xmin\"\n", ""),
            solid.clone(),
            "cosim.patch",
            "[cosim]",
            "name the moving wall",
        ),
        (
            "missing surface set",
            flow.replace("surface_set = \"xmax\"", "surface_set = \"tip\""),
            solid.clone(),
            "solid.surface_set",
            "surface_set",
            "no surface set 'tip'",
        ),
        (
            "no surface set named",
            flow.replace("surface_set = \"xmax\"\n", ""),
            solid.clone(),
            "solid.surface_set",
            "[solid]",
            "name the surface set",
        ),
        (
            "no transient analysis",
            flow.clone(),
            solid[..transient].to_string(),
            "solid.case",
            "case",
            "[transient]",
        ),
        (
            "another time step",
            flow.replace(&dt, "dt = 1e-4"),
            solid.clone(),
            "solver.dt",
            "dt",
            "transient.time_step",
        ),
        (
            "the default time step",
            flow.replace(&dt, ""),
            solid.clone(),
            "solver.dt",
            "[solver]",
            "transient.time_step",
        ),
        (
            "no such solid case",
            flow.replace("bar.toml", "none.toml"),
            solid.clone(),
            "solid.case",
            "case",
            "none.toml",
        ),
        (
            "an error in the solid case",
            flow.clone(),
            solid.replace("density", "densty"),
            "solid.case",
            "case",
            "densty",
        ),
        (
            "no [cosim]",
            flow.replace("[cosim]\npatch = \"xmin\"\nsmoothing_method = \"channel\"\n", ""),
            solid.clone(),
            "solid",
            "[solid]",
            "needs the table [cosim]",
        ),
        (
            "two initial displacements",
            flow.replace("[solid]", "initial_displacement = [0.0]\n[solid]"),
            solid.clone(),
            "cosim.initial_displacement",
            "initial_displacement",
            "[solid]",
        ),
        (
            "fixed patches with channel",
            flow.replace("[solid]", "fixed_patches = [\"xmax\"]\n[solid]"),
            solid.clone(),
            "cosim.fixed_patches",
            "fixed_patches",
            "channel",
        ),
        (
            "no radius",
            plus("mapping = \"radial_basis\""),
            solid.clone(),
            "solid.support_radius",
            "[solid]",
            "positive radius",
        ),
        (
            "an unused radius",
            plus("support_radius = 0.5"),
            solid.clone(),
            "solid.support_radius",
            "support_radius",
            "radial_basis",
        ),
        (
            "a release without loads",
            plus("start = \"release\""),
            solid_text(&Piston {
                start: Start::Mode,
                ..c
            }),
            "solid.start",
            "start",
            "from a mode",
        ),
    ];
    let mut bad = 0;
    for (name, f, s, key, at, needle) in &rows {
        let path = write(&dir, &c, f, s);
        let errs = run_coupled_file(&path).err().unwrap_or_default();
        let ok = has(&errs, key, line(f, at), needle);
        println!("A4 {name}: {errs:?}: {}", met(ok));
        bad += usize::from(!ok);
    }
    // the message of the time step names the line of the solid case
    let path = write(&dir, &c, &flow.replace(&dt, "dt = 1e-4"), &solid);
    let errs = run_coupled_file(&path).err().unwrap_or_default();
    let there = format!("line {}", line(&solid, "time_step").unwrap());
    let named = errs.iter().any(|e| e.message.contains(&there));
    println!("A4 the line of the other file ({there}): {}", met(named));
    // the ordinary path and the host of a participant
    let path = write(&dir, &c, &flow, &solid);
    let case = Case::load(&path).unwrap();
    let run = Simulation::new(&case).err().unwrap_or_default();
    let ordinary = run.len() == 1 && run[0].path == "solid" && run[0].message.contains("coupled");
    println!("A4 the ordinary path: {run:?}: {}", met(ordinary));
    let svc = rcfd_api::service::Service::new(rcfd_api::service::ServiceConfig::default());
    let host = rcfd_api::cosim_case::host(&svc, &case).err().unwrap_or_default();
    let hosted = host.len() == 1 && host[0].path == "solid";
    println!("A4 the host: {host:?}: {}", met(hosted));
    let good = run_coupled_file(&path).map(|r| r.displacement.len());
    println!("A4 the case itself runs: {good:?}");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(bad == 0 && named && ordinary && hosted && good == Ok(3));
}

/// A8 (ADR 0307 addendum 2): `[solid]` is a part of the feature `cosim`. It is switched on with it, goes with it, and a
/// `[solid]` left alone is named where a flow case is validated.
#[test]
fn a8_the_table_goes_with_the_feature_cosim() {
    use rcfd_api::feature_toggle::{apply, document, off_form, plan_on};
    let reg = rcfd_api::features::FeatureRegistry::builtin();
    let f = reg.feature("cosim").unwrap();
    let c = Piston::new(4.0, false, 2);
    let whole = flow_text(&c, SOLID);
    let text = &whole[..whole.find("[cosim]").unwrap()];
    let settings = |t: &str| Case::parse_toml(t).unwrap().tree.to_json();
    let regions = serde_json::json!({"cosim.patch": "xmin"});
    let params = serde_json::json!({
        "cosim.smoothing_method": "channel", "solid.case": "bar.toml", "solid.surface_set": "xmax",
    });
    let raw = document(text, false).unwrap();
    let plan = plan_on(f, &settings(text), &raw, &regions, params.as_object().unwrap())
        .unwrap_or_else(|r| panic!("{}: {}", r.path, r.message));
    let (on, doc) = apply(text, false, &plan).unwrap();
    let written = doc["cosim"]["patch"] == "xmin" && doc["solid"]["case"] == "bar.toml";
    println!("A8 on writes both tables: {}", met(written));
    let (off, doc) = off_form(&on, false, f, &settings(&on)).unwrap();
    let gone = doc == raw && !off.contains("[cosim]") && !off.contains("[solid]");
    println!("A8 off takes both out and leaves the rest: {}", met(gone));
    // by hand: the case that [solid] alone makes is refused, and the message names what is missing
    let alone = whole.replace("[cosim]\npatch = \"xmin\"\nsmoothing_method = \"channel\"\n", "");
    let errs = Simulation::new(&Case::parse_toml(&alone).unwrap())
        .err()
        .unwrap_or_default();
    let named =
        errs.iter().all(|e| e.path == "solid") && errs.iter().any(|e| e.message.contains("needs the table [cosim]"));
    println!("A8 [solid] alone: {errs:?}: {}", met(named));
    assert!(written && gone && named);
}

#[test]
fn a6_a_case_without_the_table_does_not_hold_it() {
    let case = Case::new();
    assert!(!rcfd_api::solid_coupled::present(&case));
    assert!(case.tree.to_json().get("solid").is_none() && !case.to_toml().contains("[solid]"));
}
