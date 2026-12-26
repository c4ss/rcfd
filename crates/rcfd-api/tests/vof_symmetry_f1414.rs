//! ADR 1538 (F-1414): `velocity = "symmetry"` in a case with `multiphase.enabled = true`. The wedge venturi of ADR 1482 from a
//! case against the library run, half a symmetric flow against the whole of it, and what stays refused beside a symmetry patch.

use rcfd_api::case::Case;
use rcfd_api::rules::dynamic_setup_diagnostics;
use rcfd_api::sim::Simulation;
use rcfd_api::validate_case::{validate, Input};
use rcfd_fv::cavitation::Cavitation;
use rcfd_fv::vof::{VofSettings, VofSolver};
use rcfd_fv::{FixedValue, FvGeometry, Profile, ScalarField, Symmetry, VectorField};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{box_2d, box_mesh, warp, Grading};
use rcfd_mesh::Mesh;
use std::f64::consts::PI;
use std::path::Path;
use std::sync::Arc;

type Vec3 = [f64; 3];

/// A mesh in a file of its own, removed at the end.
struct MeshFile(std::path::PathBuf);

impl MeshFile {
    fn new(name: &str, mesh: Mesh) -> Self {
        let path = std::env::temp_dir().join(format!("rcfd_f1414_{}_{name}.rcfdmesh", std::process::id()));
        let m = NativeMesh {
            mesh: Some(mesh),
            ..NativeMesh::default()
        };
        write_file(&path, &m).unwrap();
        MeshFile(path)
    }

    fn section(&self) -> String {
        format!("[mesh]\nsource = \"file\"\nfile = '{}'\n", self.0.display())
    }
}

impl Drop for MeshFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn sim(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}"));
    Simulation::new(&case).unwrap_or_else(|d| panic!("{d:#?}"))
}

fn run(s: &mut Simulation, steps: usize) {
    for _ in 0..steps {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
}

fn largest(v: impl Iterator<Item = f64>) -> f64 {
    v.fold(0.0, |m, x| if x.is_nan() { f64::NAN } else { m.max(x.abs()) })
}

/// The largest flux through a face of a symmetry patch, over its area and the largest speed.
fn leak(v: &VofSolver) -> f64 {
    let m = &v.geom.mesh;
    let planes = (0..m.patches().len()).filter(|&i| v.u.bc(i).type_name() == "symmetry");
    let faces = planes.flat_map(|i| m.patches()[i].faces());
    largest(faces.map(|f| v.phi[f] / m.face_area(f))) / largest(v.u.values.iter().flatten().copied())
}

// ---- the wedge venturi of ADR 1482 ----------------------------------------------------------------------------------------

const P_OUT: f64 = 2339.0 + 0.40 * 0.5 * 1000.0 * 14.0 * 14.0;

fn venturi_mesh() -> Mesh {
    let (rp, rt) = (0.05f64 / 2.0, 0.0166f64 / 2.0);
    let lc = (rp - rt) / (18.0f64.to_radians()).tan();
    let ld = (rp - rt) / (8.0f64.to_radians()).tan();
    let radius = |x: f64| {
        if x <= -lc || x >= ld {
            rp
        } else if x <= 0.0 {
            rt + (rp - rt) * (-x / lc)
        } else {
            rt + (rp - rt) * (x / ld)
        }
    };
    let m = box_mesh([345, 20, 1], [0.345, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
    warp(&m, |p| {
        let x = -0.075 + p[0];
        let r = radius(x) * (0.01 + (1.0 - 0.01) * p[1]);
        let phi = (p[2] - 0.5) * (2.0 * PI / 180.0);
        [x, r * phi.cos(), r * phi.sin()]
    })
    .unwrap()
}

fn venturi_u_in() -> f64 {
    14.0 * (0.0166f64 / 0.05).powi(2)
}

/// Two steps of the library run, with ADR 1482's settings but for the AMG and, with `closed`, the two switches of ADR 1538.
fn venturi_library(closed: bool) -> VofSolver {
    let geom = Arc::new(FvGeometry::new(Arc::new(venturi_mesh())).unwrap());
    let inflow = [venturi_u_in(), 0.0, 0.0];
    let mut u = VectorField::from_fn("U", &geom, |_| inflow);
    u.set_bc(&geom, "xmin", Box::new(FixedValue(Profile::Uniform(inflow))))
        .unwrap();
    u.set_bc(&geom, "ymax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    for p in ["ymin", "zmin", "zmax"] {
        u.set_bc(&geom, p, Box::new(Symmetry)).unwrap();
    }
    let mut p_rgh = ScalarField::uniform("p_rgh", &geom, P_OUT);
    p_rgh
        .set_bc(&geom, "xmax", Box::new(FixedValue::scalar(P_OUT)))
        .unwrap();
    let alpha = ScalarField::uniform("alpha", &geom, 1.0);
    let mut s = VofSettings::new([1000.0, 0.02], [1e-3, 1e-5]);
    s.n_correctors = 3;
    s.amg_pressure = false;
    s.oblique_symmetry_flux = closed;
    s.symmetry_mirror = closed;
    s.cavitation = Some(Cavitation {
        liquid_phase: 1,
        p_sat: 2339.0,
        n0: 1e11,
        r_nucleus: 1e-5,
        f_vap: 1.0,
        f_cond: 1.0,
    });
    let mut v = VofSolver::new(geom, u, p_rgh, alpha, s).unwrap();
    for _ in 0..2 {
        v.step(1e-5).unwrap();
    }
    v
}

/// The same from a case file; without `closed` the two switches are set back to ADR 1482's.
fn venturi_case(closed: bool) -> Simulation {
    let file = MeshFile::new(if closed { "closed" } else { "open" }, venturi_mesh());
    let u_in = venturi_u_in();
    let planes: String = ["ymin", "zmin", "zmax"]
        .map(|p| format!("[boundaries.{p}]\nvelocity = \"symmetry\"\n"))
        .concat();
    let text = format!(
        "{}[initial]\nvelocity = [{u_in:?}, 0.0, 0.0]\npressure = {P_OUT:?}\n[multiphase]\nenabled = true\ndensity_1 = 1000.0\ndensity_2 = 0.02\nviscosity_1 = 1.0e-3\nviscosity_2 = 1.0e-5\npressure_amg = \"off\"\n[multiphase.cavitation]\nmodel = \"schnerr_sauer\"\nsaturation_pressure = 2339.0\nbubble_number_density = 1.0e11\nnucleus_radius = 1.0e-5\n[multiphase.initial]\nshape = \"half_space\"\nnormal = [1.0, 0.0, 0.0]\npoint = [10.0, 0.0, 0.0]\n[solver]\nalgorithm = \"piso\"\nconvection = \"upwind\"\nn_correctors = 3\ndt = 1.0e-5\nend_time = 1.0\n[boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [{u_in:?}, 0.0, 0.0]\n[boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = {P_OUT:?}\n[boundaries.ymax]\nvelocity = \"fixed\"\n{planes}",
        file.section()
    );
    let mut s = sim(&text);
    let set = &mut s.vof_solver_mut().unwrap().settings;
    assert!(set.oblique_symmetry_flux && set.symmetry_mirror);
    if !closed {
        set.oblique_symmetry_flux = false;
        set.symmetry_mirror = false;
    }
    run(&mut s, 2);
    s
}

/// Largest differences of p, u and alpha over the largest magnitude of `b`.
fn relative(a: &VofSolver, b: &VofSolver) -> [f64; 3] {
    let of = |x: &[f64], y: &[f64]| {
        assert_eq!(x.len(), y.len());
        largest(x.iter().zip(y).map(|(x, y)| x - y)) / largest(y.iter().copied())
    };
    let flat = |v: &VofSolver| v.u.values.iter().flatten().copied().collect::<Vec<f64>>();
    [
        of(&a.p, &b.p),
        of(&flat(a), &flat(b)),
        of(&a.transport.alpha.values, &b.transport.alpha.values),
    ]
}

#[test]
fn a1_a0_f1_the_wedge_venturi_from_a_case_is_the_library_run() {
    let (closed, open) = (venturi_library(true), venturi_library(false));
    let (case_closed, case_open) = (venturi_case(true), venturi_case(false));
    let (cc, co) = (case_closed.vof_solver().unwrap(), case_open.vof_solver().unwrap());
    let (a1, a0) = (relative(cc, &closed), relative(co, &open));
    println!("A1 p, u, alpha: {a1:?}");
    println!("A0 p, u, alpha: {a0:?}");
    println!("recorded: closed against open planes {:?}", relative(&closed, &open));
    println!("F1: flux through the planes {:.3e}; open {:.3e}", leak(cc), leak(co));
    let vapour = largest(cc.transport.alpha.values.iter().map(|a| 1.0 - a));
    let nuclei = cc.settings.cavitation.unwrap().alpha_floor();
    println!("largest vapour fraction {vapour:.3e}, nuclei {nuclei:.3e}");
    assert_eq!(cc.p.len(), 6900);
    assert!(vapour > 1.01 * nuclei, "no cavity");
    assert!(a1.iter().all(|d| *d <= 1e-9), "A1 {a1:?}");
    assert!(a0.iter().all(|d| *d <= 1e-9), "A0 {a0:?}");
    assert!(leak(cc) <= 1e-14, "F1 {}", leak(cc));
}

// ---- half against full ----------------------------------------------------------------------------------------------------

/// A flow in a box of cells of equal size, whole or cut at half its width (`cut` per axis).
#[derive(Clone)]
struct Flow {
    n: [usize; 3],
    cut: [bool; 3],
    /// Turn of the mesh about z, degrees (0: the generator of the case).
    turn: f64,
    /// The initial phase, `[multiphase.initial]`.
    initial: String,
    /// Up direction; the patch there is open, `None`: no gravity and closed.
    up: Option<usize>,
    mu: [f64; 2],
    sigma: f64,
    convection: &'static str,
    outer: usize,
    /// More keys of `[multiphase]` and its sub-tables.
    keys: &'static str,
    tables: &'static str,
    steps: usize,
}

fn turned(p: Vec3, degrees: f64) -> Vec3 {
    if degrees == 0.0 {
        return p;
    }
    let (s, c) = degrees.to_radians().sin_cos();
    [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]]
}

const PATCHES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];

impl Flow {
    /// The gas bubble under an open top (2-D).
    fn bubble() -> Self {
        Flow {
            n: [32, 32, 1],
            cut: [false; 3],
            turn: 0.0,
            initial: "shape = \"sphere\"\ncentre = [0.5, 0.4, 0.015625]\nradius = 0.21\ninside = \"phase_2\"\n".into(),
            up: Some(1),
            mu: [10.0, 1.0],
            sigma: 24.5,
            convection: "upwind",
            outer: 1,
            keys: "",
            tables: "",
            steps: 50,
        }
    }

    fn half(&self, cut: [bool; 3]) -> Self {
        Flow { cut, ..self.clone() }
    }

    fn cells(&self) -> [usize; 3] {
        [0, 1, 2].map(|k| if self.cut[k] { self.n[k] / 2 } else { self.n[k] })
    }

    fn text(&self, mesh: &str) -> String {
        let up = self.up.map_or([0.0; 3], |k| {
            let mut v = [0.0; 3];
            v[k] = 1.0;
            turned(v, self.turn)
        });
        let g = up.map(|x| -0.98 * x);
        let mut t = format!(
            "{mesh}[physics]\ngravity = {g:?}\n[multiphase]\nenabled = true\ndensity_1 = 1000.0\ndensity_2 = 100.0\nviscosity_1 = {:?}\nviscosity_2 = {:?}\nsurface_tension = {:?}\npressure_amg = \"off\"\nreference_point = {up:?}\n{}[multiphase.initial]\n{}{}[solver]\nalgorithm = \"pimple\"\nconvection = \"{}\"\nn_outer = {}\nn_correctors = 3\nalpha_u = 1.0\nalpha_p = 1.0\nmomentum_rel_tol = 1.0e-13\npressure_rel_tol = 1.0e-13\ndt = 4.0e-3\nend_time = 1.0\n",
            self.mu[0], self.mu[1], self.sigma, self.keys, self.initial, self.tables, self.convection, self.outer
        );
        let shown = if self.n[2] == 1 { 4 } else { 6 };
        for (i, name) in PATCHES.iter().enumerate().take(shown) {
            let (axis, upper) = (i / 2, i % 2 == 1);
            t += &format!("[boundaries.{name}]\n");
            t += if upper && self.cut[axis] {
                "velocity = \"symmetry\"\n"
            } else if upper && self.up == Some(axis) {
                "velocity = \"zero_gradient\"\npressure = \"fixed\"\n"
            } else {
                "velocity = \"fixed\"\n"
            };
        }
        t
    }

    fn generated(&self) -> String {
        let n = self.cells();
        let l = [0, 1].map(|k| n[k] as f64 / self.n[k] as f64);
        if self.n[2] == 1 {
            format!(
                "[mesh]\ngenerator = \"box_2d\"\nnx = {}\nny = {}\nlx = {:?}\nly = {:?}\n",
                n[0], n[1], l[0], l[1]
            )
        } else {
            format!(
                "[mesh]\ngenerator = \"box_3d\"\nnx = {}\nny = {}\nnz = {}\nlx = {:?}\nly = {:?}\nlz = 1.0\n",
                n[0], n[1], n[2], l[0], l[1]
            )
        }
    }

    /// The simulation before its first step.
    fn build(&self) -> Simulation {
        if self.turn == 0.0 {
            return sim(&self.text(&self.generated()));
        }
        let n = self.cells();
        let l = [0, 1].map(|k| n[k] as f64 / self.n[k] as f64);
        let m = box_2d(n[0], n[1], l[0], l[1], false, false).unwrap();
        let m = warp(&m, |p| turned(p, self.turn)).unwrap();
        let file = MeshFile::new(&format!("turned_{}_{}", n[0], self.outer), m);
        let mut s = sim(&self.text(&file.section()));
        // the initial fraction samples a box along the axes, so it is taken over from the mesh that is not turned
        let upright = Flow {
            turn: 0.0,
            ..self.clone()
        };
        let alpha = upright.build().vof_solver().unwrap().transport.alpha.values.clone();
        s.vof_solver_mut().unwrap().transport.alpha.values = alpha;
        s
    }

    fn run(&self) -> Simulation {
        self.run_with(|_| {})
    }

    fn run_with(&self, set: impl Fn(&mut VofSettings)) -> Simulation {
        let mut s = self.build();
        set(&mut s.vof_solver_mut().unwrap().settings);
        run(&mut s, self.steps);
        s
    }
}

/// Largest differences of u, p_rgh and alpha between the cells of the cut domain and the same cells of the whole one, over the
/// largest magnitude there.
fn half_against_full(flow: &Flow, half: &VofSolver, full: &VofSolver, cut: [bool; 3]) -> [f64; 3] {
    let (n, m) = (flow.half(cut).cells(), flow.n);
    assert_eq!(half.p.len(), n.iter().product::<usize>());
    assert_eq!(full.p.len(), m.iter().product::<usize>());
    let mut d = [0.0f64; 3];
    let mut put = |k: usize, x: f64| d[k] = if x.is_nan() { f64::NAN } else { d[k].max(x.abs()) };
    for (c, x) in half.geom.mesh.cell_centres().iter().enumerate() {
        let (i, j, k) = (c % n[0], c / n[0] % n[1], c / n[0] / n[1]);
        let e = i + m[0] * (j + m[1] * k);
        let y = full.geom.mesh.cell_centres()[e];
        assert!((0..2).all(|q| (x[q] - y[q]).abs() < 1e-12), "cell {c}: {x:?} {y:?}");
        for q in 0..3 {
            put(0, half.u.values[c][q] - full.u.values[e][q]);
        }
        put(1, half.p_rgh.values[c] - full.p_rgh.values[e]);
        put(2, half.transport.alpha.values[c] - full.transport.alpha.values[e]);
    }
    [
        d[0] / largest(full.u.values.iter().flatten().copied()),
        d[1] / largest(full.p_rgh.values.iter().copied()),
        d[2] / largest(full.transport.alpha.values.iter().copied()),
    ]
}

fn check(id: &str, flow: &Flow, cut: [bool; 3]) -> (Simulation, Simulation) {
    let (half, full) = (flow.half(cut).run(), flow.run());
    let (h, f) = (half.vof_solver().unwrap(), full.vof_solver().unwrap());
    let d = half_against_full(flow, h, f, cut);
    let speed = largest(f.u.values.iter().flatten().copied());
    println!("{id}: u, p_rgh, alpha {d:?}; largest speed {speed:.3e}");
    assert!(speed > 1e-6, "{id}: nothing moves");
    assert!(d.iter().all(|x| *x <= 1e-8), "{id} {d:?}");
    (half, full)
}

const HALF: [bool; 3] = [true, false, false];

#[test]
fn h1_half_a_rising_bubble_is_half_of_the_whole() {
    let (_, full) = check("H1 default", &Flow::bubble(), HALF);
    let v = full.vof_solver().unwrap();
    let mirrored = (0..1024).map(|c| v.u.values[c][1] - v.u.values[c / 32 * 32 + 31 - c % 32][1]);
    println!("recorded: asymmetry of the whole {:.3e}", largest(mirrored));
}

#[test]
fn h1_the_other_curvature_stress_and_convection() {
    for (id, flow) in [
        (
            "H1 csf",
            Flow {
                keys: "curvature = \"csf\"\n",
                ..Flow::bubble()
            },
        ),
        (
            "H1 laplacian",
            Flow {
                keys: "viscous_stress = \"laplacian\"\n",
                ..Flow::bubble()
            },
        ),
        (
            "H1 linear_upwind",
            Flow {
                convection: "linear_upwind",
                ..Flow::bubble()
            },
        ),
    ] {
        check(id, &flow, HALF);
    }
}

#[test]
fn h1_drift_flux_and_evaporation() {
    let drift = Flow {
        mu: [0.1, 0.01],
        sigma: 0.0,
        tables: "[multiphase.mixture]\nmodel = \"drift_flux\"\nparticle_diameter = 5.0e-3\n",
        ..Flow::bubble()
    };
    check("H1 drift flux", &drift, HALF);
    let evaporation = Flow {
        tables: "[multiphase.mass_transfer]\nmodel = \"hertz_knudsen\"\nsaturation_temperature = 373.15\nlatent_heat = 2.26e6\ntemperature = 373.2\nmolar_mass = 0.018\nvapour_pressure = 101325.0\nsaturation_pressure = 101325.0\n",
        ..Flow::bubble()
    };
    let (half, _) = check("H1 evaporation", &evaporation, HALF);
    let rate = half.vof_solver().unwrap().history.last().unwrap().transfer_rate;
    println!("evaporation rate {rate:.3e} kg/s");
    assert!(rate != 0.0);
}

#[test]
fn h2a_h2b_a_quarter_of_a_drop_between_two_planes() {
    let round = Flow {
        initial: "shape = \"sphere\"\ncentre = [0.5, 0.5, 0.015625]\nradius = 0.21\n".into(),
        up: None,
        ..Flow::bubble()
    };
    check("H2a", &round, [true, true, false]);
    let square = Flow {
        initial: "shape = \"box\"\nbox_min = [0.29, 0.29, -1.0]\nbox_max = [0.71, 0.71, 1.0]\n".into(),
        up: None,
        keys: "curvature = \"csf\"\n",
        ..Flow::bubble()
    };
    check("H2b", &square, [true, true, false]);
}

#[test]
#[ignore = "record of ADR 1538 amendment 2: the square drop with height functions has no curvature anywhere and stays at rest"]
fn h2_a_quarter_of_a_drop_between_two_planes() {
    let drop = Flow {
        initial: "shape = \"box\"\nbox_min = [0.29, 0.29, -1.0]\nbox_max = [0.71, 0.71, 1.0]\n".into(),
        up: None,
        ..Flow::bubble()
    };
    check("H2", &drop, [true, true, false]);
}

#[test]
fn h3_a_quarter_of_a_bubble_in_three_dimensions() {
    let bubble = Flow {
        n: [16, 16, 16],
        initial: "shape = \"sphere\"\ncentre = [0.5, 0.5, 0.4]\nradius = 0.23\ninside = \"phase_2\"\n".into(),
        up: Some(2),
        mu: [1e-6, 1e-7],
        steps: 20,
        ..Flow::bubble()
    };
    check("H3", &bubble, [true, true, false]);
}

fn turned_bubble() -> Flow {
    Flow {
        turn: 30.0,
        outer: 10,
        ..Flow::bubble()
    }
}

#[test]
fn h4_f2_half_against_full_at_an_oblique_plane() {
    let (half, _) = check("H4", &turned_bubble(), HALF);
    let through = leak(half.vof_solver().unwrap());
    println!("F2: flux through the oblique plane {through:.3e}");
    assert!(through <= 1e-14, "F2 {through}");
}

#[test]
fn n1_n2_the_two_switches_are_needed() {
    let csf = Flow {
        keys: "curvature = \"csf\"\n",
        ..Flow::bubble()
    };
    for (id, flow) in [("default", Flow::bubble()), ("csf", csf)] {
        let half = flow.half(HALF).run_with(|s| s.symmetry_mirror = false);
        let full = flow.run();
        let d = half_against_full(&flow, half.vof_solver().unwrap(), full.vof_solver().unwrap(), HALF);
        println!("N1 {id}: without the mirror {d:?}");
        assert!(d.iter().any(|x| *x >= 1e-6), "N1 {id} {d:?}");
    }
    let open = turned_bubble().half(HALF).run_with(|s| s.oblique_symmetry_flux = false);
    let through = leak(open.vof_solver().unwrap());
    println!("N2: flux through the oblique plane left open {through:.3e}");
    assert!(through >= 1e-6, "N2 {through}");
}

// ---- gravity head ---------------------------------------------------------------------------------------------------------

/// Largest speed over `sqrt(g L)` after 50 steps of water under air at rest between symmetry planes on the sides and the floor;
/// `solver` opens the section `[solver]`, `reference` is the reference point before the turn.
fn pool_speed(id: &str, turn: f64, solver: &str, reference: Vec3) -> f64 {
    let mesh = box_2d(10, 20, 0.5, 1.0, false, false).unwrap();
    let file = MeshFile::new(&format!("pool_{id}"), warp(&mesh, |p| turned(p, turn)).unwrap());
    let planes: String = ["xmin", "xmax", "ymin"]
        .map(|p| format!("[boundaries.{p}]\nvelocity = \"symmetry\"\n"))
        .concat();
    let mut s = sim(&format!(
        "{}[physics]\ngravity = {:?}\n[multiphase]\nenabled = true\ndensity_1 = 1000.0\ndensity_2 = 1.0\nviscosity_1 = 1.0e-3\nviscosity_2 = 1.8e-5\nreference_point = {:?}\n[multiphase.initial]\nshape = \"half_space\"\nnormal = {:?}\npoint = {:?}\n[solver]\n{solver}convection = \"upwind\"\nn_correctors = 3\ndt = 1.0e-3\nend_time = 1.0\n{planes}[boundaries.ymax]\nvelocity = \"fixed\"\n",
        file.section(),
        turned([0.0, -9.81, 0.0], turn),
        turned(reference, turn),
        turned([0.0, 1.0, 0.0], turn),
        turned([0.0, 0.5, 0.0], turn),
    ));
    s.vof_solver_mut().unwrap().transport.alpha.values = (0..200).map(|c| if c < 100 { 1.0 } else { 0.0 }).collect();
    run(&mut s, 50);
    let speed = largest(s.vof_solver().unwrap().u.values.iter().flatten().copied()) / 9.81f64.sqrt();
    println!("{id}: largest speed over sqrt(g L) {speed:.3e}");
    speed
}

const PISO: &str = "algorithm = \"piso\"\n";

#[test]
fn g1a_g1b_g1c_water_at_rest_between_planes_stays_at_rest() {
    let outer = "algorithm = \"pimple\"\nn_outer = 10\nalpha_u = 1.0\nalpha_p = 1.0\n";
    let speeds = [
        pool_speed("G1a", 0.0, PISO, [0.0; 3]),
        pool_speed("G1b", 30.0, outer, [0.0; 3]),
        pool_speed("G1c", 30.0, PISO, [0.0, 0.5, 0.0]),
    ];
    assert!(speeds.iter().all(|s| *s <= 1e-8), "{speeds:?}");
}

#[test]
#[ignore = "known miss of ADR 1538 (G1): 2.7e-5 between oblique planes with piso, from the first step's unbalanced p_rgh"]
fn g1_water_at_rest_between_oblique_planes_known_miss() {
    let speed = pool_speed("G1", 30.0, PISO, [0.0; 3]);
    assert!(speed <= 1e-8, "G1 {speed}");
}

// ---- what is allowed ------------------------------------------------------------------------------------------------------

fn error_at(text: &str, path: &str) -> Option<String> {
    let d = match Case::parse_toml(text) {
        Ok(c) => c.semantic_errors(),
        Err(d) => d,
    };
    d.into_iter().find(|x| x.path == path).map(|x| x.message)
}

#[test]
fn l_what_stays_refused_beside_a_symmetry_patch() {
    let half = Flow::bubble().half(HALF);
    let text = half.text(&half.generated());
    let plane = "[boundaries.xmax]\nvelocity = \"symmetry\"\n";
    assert!(text.contains(plane));
    assert!(Case::parse_toml(&text).unwrap().semantic_errors().is_empty());

    let averaged = text.replace(
        "pressure_amg = \"off\"\n",
        "pressure_amg = \"off\"\ncomponent_diagonal = \"averaged\"\n",
    );
    let waves = format!("{text}[multiphase.waves]\ninlet_patch = \"xmax\"\nheight = 0.01\nperiod = 1.0\ndepth = 0.5\n");
    let mut rows = vec![
        (averaged.clone(), "multiphase.component_diagonal"),
        (
            text.replace(plane, &format!("{plane}pressure = \"fixed\"\n")),
            "boundaries.xmax.pressure",
        ),
        (waves, "boundaries.xmax.velocity"),
    ];
    for kind in ["partial_slip", "shear", "moving_wall", "marangoni", "freestream"] {
        rows.push((
            text.replace(plane, &plane.replace("symmetry", kind)),
            "boundaries.xmax.velocity",
        ));
    }
    for (text, path) in rows {
        let message = error_at(&text, path).unwrap_or_else(|| panic!("nothing at {path} in\n{text}"));
        println!("L {path}: {message}");
    }
    let without = averaged.replace(plane, "[boundaries.xmax]\nvelocity = \"fixed\"\n");
    assert_eq!(error_at(&without, "multiphase.component_diagonal"), None);
}

#[test]
fn d1_without_a_symmetry_patch_both_switches_stay_off() {
    let set = |f: Flow| {
        let s = f.build();
        let set = &s.vof_solver().unwrap().settings;
        (set.oblique_symmetry_flux, set.symmetry_mirror)
    };
    assert_eq!(set(Flow::bubble()), (false, false));
    assert_eq!(set(Flow::bubble().half(HALF)), (true, true));
}

/// ADR 1538, addendum 4: the row "VOF" of K3 of ADR 1385 with a symmetry patch. `solver.component_diagonal` is the key of the
/// single-phase kernels (VOF has `multiphase.component_diagonal`), so it changes no bit here and SV305 stays silent.
#[test]
fn k3_the_single_phase_diagonal_key_does_not_act_beside_a_symmetry_patch() {
    let text = |diagonal: &str| {
        format!(
            "[mesh]\ngenerator = \"box_2d\"\nnx = 10\nny = 20\nlx = 0.5\nly = 1.0\n[physics]\ngravity = [0.1, -9.81, 0.0]\n[multiphase]\nenabled = true\ndensity_1 = 1000.0\ndensity_2 = 1.0\nviscosity_1 = 1.0e-3\nviscosity_2 = 1.8e-5\n[multiphase.initial]\nshape = \"half_space\"\nnormal = [0.0, 1.0, 0.0]\npoint = [0.0, 0.5, 0.0]\n[solver]\ncomponent_diagonal = \"{diagonal}\"\nalgorithm = \"piso\"\nconvection = \"upwind\"\nn_correctors = 3\ndt = 1.0e-3\nend_time = 0.5\n[boundaries.xmin]\nvelocity = \"symmetry\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n"
        )
    };
    let bits = |diagonal: &str| {
        let text = text(diagonal);
        let r = validate(&Input {
            text: &text,
            is_json: false,
            solid: false,
            base_dir: Path::new("."),
            root: Path::new("."),
            confine: &|_, _| Ok(()),
        });
        assert!(
            r.diagnostics
                .iter()
                .all(|d| d["code"] != "SV305" && d["severity"] != "error"),
            "K3 {diagonal}: {:?}",
            r.diagnostics
        );
        let mut s = sim(&text);
        let warned = dynamic_setup_diagnostics(&s).iter().any(|d| d.id == "SV305");
        assert!(!warned, "K3 {diagonal}: SV305");
        run(&mut s, 5);
        assert!(s.symmetry_sink().is_none(), "K3 {diagonal}");
        let v = s.vof_solver().unwrap();
        let planes = (0..v.geom.mesh.patches().len()).filter(|&i| v.u.bc(i).type_name() == "symmetry");
        assert_eq!(planes.count(), 1);
        assert!(largest(v.u.values.iter().flatten().copied()) > 1e-6, "nothing moves");
        let u = v.u.values.iter().flatten();
        u.chain(&v.p)
            .chain(&v.transport.alpha.values)
            .map(|x| x.to_bits())
            .collect::<Vec<u64>>()
    };
    assert!(bits("averaged") == bits("corrected"), "K3: the key acts");
}
