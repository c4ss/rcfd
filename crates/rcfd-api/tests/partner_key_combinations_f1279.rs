//! F-1279 (ADR 1332): `solver.periodic_partner = "implicit"` in a case file together with `solver.time_scheme = "bdf2"` on a
//! sliding sector (A), with k-omega SST on a dynamic mesh (B), and BDF2 with the implicit coupling of a solved motion (C):
//! the bits of the library runs, the free streams, and their controls. Limits as registered in ADR 1332 before this file
//! existed. The set-ups are those of `periodic_partner_key_f1253.rs`; the order in time and the comparison with the full
//! annulus are in `sector_bdf2_partner_f1279.rs` of rcfd-turb.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::fsi::Relaxation;
use rcfd_fv::motion_coupling::RotationCoupling;
use rcfd_fv::ZeroGradient;

const PARTNER: &str = "periodic_partner = \"implicit\"\n";
const BDF2: &str = "time_scheme = \"bdf2\"\n";
const PISO: &str = "algorithm = \"piso\"\n";
const PIMPLE_1: &str = "algorithm = \"pimple\"\nn_outer = 1\n";
const PIMPLE_2: &str = "algorithm = \"pimple\"\nn_outer = 2\n";
const SST: &str =
    "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 5.0\nwall_omega = \"automatic\"\n";

const SOLVER: &str = r#"convection = "central"
non_orthogonal_correctors = 6
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
end_time = 1000.0
"#;
const NO_SLIP: &str = "[boundaries.inner]\nvelocity = \"fixed\"\n[boundaries.outer]\nvelocity = \"fixed\"\n[boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n";

/// The sliding pair: `ny` radial cells in the rotor block.
fn pair(sector: bool, ny: usize) -> String {
    let head = if sector {
        "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nnx_right = 20\nsector_angle = 60.0"
    } else {
        "generator = \"annulus_3d_cylindrical_interface\"\nnx = 144\nnx_right = 120"
    };
    format!("[mesh]\n{head}\nny = {ny}\nnz = 1\nny_right = 8\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n")
}

/// One block of the same sector.
const SECTOR: &str = "[mesh]\ngenerator = \"annulus_3d_sector\"\nnx = 24\nny = 16\nnz = 1\nr_in = 1.0\nr_out = 2.0\nlz = 0.1\nsector_angle = 60.0\n";

/// ADR 0646's FS field, six waves around: the stream function `(1/12) (r^2 - 1)(4 - r^2) sin 6 theta`.
fn fs_field() -> String {
    let sub = |e: &str| {
        e.replace('R', "sqrt((x / 1 [m])^2 + (y / 1 [m])^2)")
            .replace('T', "atan2(y / 1 [m], x / 1 [m])")
    };
    let ux = "0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * cos(T) + 2 * R * (5 - 2 * R^2) * sin(6 * T) * sin(T))";
    let uy = "0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * sin(T) - 2 * R * (5 - 2 * R^2) * sin(6 * T) * cos(T))";
    format!(
        "velocity_expression_x = \"{}\"\nvelocity_expression_y = \"{}\"\n",
        sub(ux),
        sub(uy)
    )
}

/// A case of parts: mesh, sliding table, viscosity, start, turbulence, patches, solver lines and the last tables.
struct Parts {
    mesh: String,
    nu: f64,
    initial: String,
    turbulence: String,
    patches: String,
    solver: String,
    dt: f64,
    tables: String,
}

impl Parts {
    /// The text with the solver lines `keys` in front.
    fn text(&self, keys: &str) -> String {
        format!(
            "{}[physics]\nnu = {:?}\n[initial]\n{}{}{}[solver]\n{keys}{}{SOLVER}dt = {:?}\n{}",
            self.mesh, self.nu, self.initial, self.turbulence, self.patches, self.solver, self.dt, self.tables
        )
    }
}

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

fn simulation(text: &str) -> Simulation {
    Simulation::new(&case(text)).unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

/// The two library settings that the partner key stands for.
fn partner(s: &mut Simulation) {
    s.pimple_solver_mut().unwrap().settings.rotational_periodic_implicit = true;
    if let Some(m) = s.turbulence_model_mut() {
        m.set_option("periodic_partner", "new_level").unwrap();
    }
}

fn step(s: &mut Simulation) {
    s.step();
    assert!(s.failure().is_none(), "{:?}", s.failure());
}

/// [`first`] with 10 steps.
fn followed(s: Simulation, coupled: bool) -> Vec<f64> {
    first(10, s, coupled)
}

/// The flow, the turbulence state and the motion of `steps` steps; `coupled` asks for a step with sub-iterations.
fn first(steps: usize, mut s: Simulation, coupled: bool) -> Vec<f64> {
    let mut v = Vec::new();
    for _ in 0..steps {
        step(&mut s);
        let f = s.pimple_solver().unwrap();
        v.extend(f.u.values.iter().flatten());
        v.extend(f.p.values.iter().chain(&f.phi));
        v.extend(f.geom.mesh.points().iter().flatten());
        for q in ["k", "omega", "nut"] {
            v.extend(s.field(q).unwrap_or_default());
        }
    }
    for h in s.motion_histories() {
        for c in [&h.time, &h.angle, &h.speed, &h.acceleration, &h.fluid_torque] {
            v.extend(c);
        }
    }
    if coupled {
        let h = &s.motion_histories()[0];
        assert!(h.coupling_iterations.iter().any(|&i| i > 1), "no sub-iteration");
        v.extend(&h.coupling_residual);
        v.extend(h.coupling_iterations.iter().map(|&i| f64::from(i)));
    }
    v
}

/// How many values differ in their bits; a run of other length differs everywhere.
fn differing(what: &str, a: &[f64], b: &[f64]) -> usize {
    let bad = if a.len() == b.len() {
        a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits()).count()
    } else {
        a.len().max(b.len())
    };
    println!("{what}: {bad} of {} values differ", a.len());
    bad
}

// ---------------------------------------------------------------- A: BDF2 and the partner on a sliding sector

/// The sector turning at 1 rad/s from the FS field.
fn turning(sst: bool) -> Parts {
    Parts {
        mesh: pair(true, 8) + "[mesh.sliding]\nangular_velocity = 1.0\n",
        nu: 1e-3,
        initial: fs_field(),
        turbulence: if sst { SST.into() } else { String::new() },
        patches: NO_SLIP.into(),
        solver: PIMPLE_2.into(),
        dt: 0.005,
        tables: String::new(),
    }
}

#[test]
fn a_bdf2_and_the_partner_key_are_the_library_run() {
    for sst in [false, true] {
        let c = turning(sst);
        let by_keys = followed(simulation(&c.text(&format!("{BDF2}{PARTNER}"))), false);
        let mut library = simulation(&c.text(""));
        library.set_sliding_time_scheme(TimeScheme::Bdf2).unwrap();
        partner(&mut library);
        let what = |id: &str| format!("{id} sector, SST {sst}");
        assert_eq!(differing(&what("A1 (0)"), &by_keys, &followed(library, false)), 0, "A1");
        for (id, keys) in [("A2 no partner key (> 0)", BDF2), ("A2 no bdf2 (> 0)", PARTNER)] {
            let other = followed(simulation(&c.text(keys)), false);
            assert!(differing(&what(id), &by_keys, &other) > 0, "{id}");
        }
    }
}

// ---------------------------------------------------------------- the free streams of A and B

/// A decaying free stream along the axis on `mesh`.
fn stream(mesh: String, tables: &str) -> Parts {
    let u = "[0.0, 0.0, 1.0]";
    let fixed = |patch: &str, role: &str| {
        format!("[boundaries.{patch}]\nvelocity = \"fixed\"\nvelocity_value = {u}\nturbulence = \"{role}\"\n")
    };
    Parts {
        mesh,
        nu: 1e-3,
        initial: format!("velocity = {u}\n"),
        turbulence: "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 1.0\nomega_initial = 2.0\n".into(),
        patches: fixed("inner", "wall")
            + &fixed("outer", "zero_gradient")
            + &fixed("zmin", "zero_gradient")
            + &fixed("zmax", "zero_gradient"),
        solver: PIMPLE_2.into(),
        dt: 0.0021,
        tables: tables.into(),
    }
}

/// NaN counts as infinite.
fn worst(m: &mut f64, x: f64) {
    *m = if x.is_nan() { f64::INFINITY } else { m.max(x) };
}

/// 30 steps of a free stream: the largest departure of k and omega from their means over the means, that of the velocity
/// from (0, 0, 1), and k and omega at the end. The tolerance of the k and omega solves and the zero gradient on `inner` have
/// no case key.
fn uniform(what: &str, text: &str) -> (f64, f64, [Vec<f64>; 2]) {
    let mut s = simulation(text);
    let g = s.geom.clone();
    let m = s.turbulence_model_mut().unwrap();
    m.set_option("linear_tolerance", "1e-14").unwrap();
    for q in ["k", "omega"] {
        let f = m.scalar_mut(q).unwrap();
        f.set_bc(&g, "inner", Box::new(ZeroGradient)).unwrap();
    }
    let (mut spread, mut speed) = (0.0, 0.0);
    for _ in 0..30 {
        step(&mut s);
        for q in ["k", "omega"] {
            let v = s.field(q).unwrap();
            let mean = v.iter().sum::<f64>() / v.len() as f64;
            v.iter().for_each(|x| worst(&mut spread, (x - mean).abs() / mean));
        }
        for u in &s.pimple_solver().unwrap().u.values {
            worst(&mut speed, u[0].hypot(u[1]).hypot(u[2] - 1.0));
        }
    }
    println!("{what}: k and omega {spread:.3e}, velocity {speed:.3e}");
    (spread, speed, ["k", "omega"].map(|q| s.field(q).unwrap()))
}

#[test]
fn a_a_free_stream_stays_uniform_with_bdf2() {
    let c = stream(pair(true, 8) + "[mesh.sliding]\nangular_velocity = 20.0\n", "");
    let (spread, speed, _) = uniform("A3 (1e-10 each)", &c.text(&format!("{BDF2}{PARTNER}")));
    let (lagged, _, _) = uniform("A4 no partner key (k, omega at least 1e-5)", &c.text(BDF2));
    assert!(spread <= 1e-10 && speed <= 1e-10, "A3");
    assert!(lagged >= 1e-5, "A4");
}

// ---------------------------------------------------------------- B: the partner with SST on a dynamic mesh

/// The whole mesh turns at `speed` rad/s; `more` names the patches that follow.
fn spinning(speed: f64, more: &str) -> String {
    format!("[dynamic_mesh]\nenabled = true\ndeformation = \"rigid\"\nrotation_angle_expression = \"{speed:?} [1/s] * t\"\n{more}")
}

/// The cases of B: name, the case, the solver lines of the SST case that stand for those of the moving laminar one.
fn moving() -> Vec<(&'static str, Parts, &'static str)> {
    let sector = |solver: &str| Parts {
        mesh: SECTOR.into(),
        nu: 1e-3,
        initial: fs_field(),
        turbulence: SST.into(),
        patches: NO_SLIP.into(),
        solver: solver.into(),
        dt: 0.005,
        tables: spinning(1.0, "moving_patches = [\"inner\", \"outer\"]\n"),
    };
    let channel = Parts {
        mesh: "[mesh]\ngenerator = \"box_2d\"\nnx = 24\nny = 16\nlx = 2.0\nly = 1.0\nperiodic_x = true\n".into(),
        nu: 1e-3,
        initial: "velocity_expression_x = \"1 [m/s] * (1 + 0.2 * sin(3.141592653589793 * x / 1 [m]))\"\n".into(),
        turbulence: SST.into(),
        patches: "[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n".into(),
        solver: PIMPLE_2.into(),
        dt: 0.005,
        tables: "[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\"]\nfixed_patches = [\"ymax\"]\ndeformation = \"smoothing\"\ndisplacement_expression_y = \"0.15 [m] * (1 - cos(3.141592653589793 [1/s] * t))\"\n".into(),
    };
    vec![
        ("a turning sector, piso", sector(PISO), PIMPLE_1),
        ("a turning sector, pimple", sector(PIMPLE_2), PIMPLE_2),
        ("a squeezed periodic channel, pimple", channel, PIMPLE_2),
    ]
}

#[test]
fn b_the_partner_key_with_sst_on_a_dynamic_mesh_is_the_library_run() {
    for (name, c, own) in moving() {
        let by_key = followed(simulation(&c.text(PARTNER)), false);
        let laminar = Parts {
            turbulence: String::new(),
            mesh: c.mesh.clone(),
            initial: c.initial.clone(),
            patches: c.patches.clone(),
            solver: c.solver.clone(),
            tables: c.tables.clone(),
            ..c
        };
        let still = Parts {
            turbulence: SST.into(),
            solver: own.into(),
            tables: String::new(),
            mesh: c.mesh.clone(),
            initial: c.initial.clone(),
            patches: c.patches.clone(),
            ..c
        };
        let mut library = simulation(&still.text(""));
        partner(&mut library);
        library.set_dynamic_mesh_of(&case(&laminar.text(""))).unwrap();
        let what = |id: &str| format!("{id} {name}");
        assert_eq!(differing(&what("B1 (0)"), &by_key, &followed(library, false)), 0, "B1");
        let without = followed(simulation(&c.text("")), false);
        assert!(differing(&what("B2 no partner key (> 0)"), &by_key, &without) > 0, "B2");
    }
}

#[test]
fn b_a_free_stream_stays_uniform_on_a_turning_mesh() {
    let c = stream(SECTOR.into(), &spinning(20.0, ""));
    let rest = stream(SECTOR.into(), "");
    let (spread, speed, end) = uniform("B3 (1e-10 each)", &c.text(PARTNER));
    let (_, _, still) = uniform("the mesh at rest", &rest.text(PARTNER));
    let (lagged, _, _) = uniform("B5 no partner key (k, omega at least 1e-5)", &c.text(""));
    let mut against = 0.0;
    for (a, b) in end.iter().flatten().zip(still.iter().flatten()) {
        worst(&mut against, (a - b).abs() / b);
    }
    println!("B4 against the mesh at rest: {against:.3e} (1e-12)");
    assert!(spread <= 1e-10 && speed <= 1e-10, "B3");
    assert!(against <= 1e-12, "B4");
    assert!(lagged >= 1e-5, "B5");
}

// ---------------------------------------------------------------- C: BDF2 and the implicit coupling

/// The torque floor of ADR 1274 for the laminar rotor, `4 pi mu L R1^2 R2^2 / (R2^2 - R1^2)`.
const FLOOR: f64 = 4.0 * std::f64::consts::PI * 0.1 * 4.0 / 3.0;

/// A solved rotor from speed 1, with the lines `coupling` after it.
fn rotor(inertia: f64, coupling: &str) -> String {
    format!("[motions.rotor]\nkind = \"solved\"\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\ninertia = {inertia:?}\n[motions.rotor.initial]\nangular_velocity = 1.0\n{coupling}")
}

/// The solved rotor of ADR 1318: L (laminar, light, from the Couette flow) or T (SST).
fn solved(sector: bool, sst: bool, coupling: &str) -> Parts {
    let sliding = "[mesh.sliding]\nmotion = \"rotor\"\n";
    if sst {
        let strain = "velocity_expression_x = \"0.5 [1/s] * x\"\nvelocity_expression_y = \"-0.5 [1/s] * y\"\n";
        return Parts {
            mesh: pair(sector, 8) + sliding,
            initial: if sector { fs_field() } else { strain.into() },
            tables: rotor(1e-3, coupling),
            ..turning(true)
        };
    }
    let (a, b) = (-1.0 / 3.0, 4.0 / 3.0);
    let speed = format!("({a:?} [1/s] + {b:?} [m^2/s] / (x^2 + y^2))");
    Parts {
        mesh: pair(sector, 16) + sliding + "rotor_walls = \"rotating\"\n",
        nu: 1.0,
        initial: format!("velocity_expression_x = \"-{speed} * y\"\nvelocity_expression_y = \"{speed} * x\"\n"),
        solver: format!("{PISO}component_diagonal = \"corrected\"\n"),
        tables: rotor(0.01, coupling),
        ..turning(false)
    }
}

/// The table of the coupling and the library's, with every number written in both.
fn couplings(sst: bool) -> (String, RotationCoupling) {
    let (name, tolerance, torque_scale, relaxation) = if sst {
        ("aitken", 1e-10, 1e-3, Relaxation::Aitken { initial: 0.5, max: 2.0 })
    } else {
        let relaxation = Relaxation::LeastSquares {
            initial: 0.5,
            filter: 1e-2,
        };
        ("least_squares", 1e-8, FLOOR, relaxation)
    };
    let table = format!("[motions.rotor.coupling]\nscheme = \"implicit\"\nrelaxation = \"{name}\"\nfirst_factor = 0.5\ntolerance = {tolerance:?}\ntorque_scale = {torque_scale:?}\nmax_iterations = 20\n");
    let library = RotationCoupling {
        relaxation,
        tolerance,
        torque_scale,
        max_iterations: 20,
    };
    (table, library)
}

#[test]
fn c_bdf2_and_the_implicit_coupling_are_the_library_run() {
    combined(2);
}

/// With the explicit coupling the light laminar rotor on the sector turns backwards in step 3, which the pair refuses.
#[test]
#[ignore = "record of ADR 1332 amendment 1: defective set-up of the control C2"]
fn c_first_setup() {
    combined(10);
}

/// C1, and C2 with `steps` steps of the run with the explicit coupling.
fn combined(steps: usize) {
    for sector in [false, true] {
        for sst in [false, true] {
            let (table, coupling) = couplings(sst);
            let c = solved(sector, sst, &table);
            let seam = if sector { PARTNER } else { "" };
            let by_keys = followed(simulation(&c.text(&format!("{BDF2}{seam}"))), true);
            let plain = solved(sector, sst, "");
            let mut library = simulation(&plain.text(""));
            library.set_sliding_time_scheme(TimeScheme::Bdf2).unwrap();
            library.set_rotation_coupling(Some(coupling)).unwrap();
            if sector {
                partner(&mut library);
            }
            let what = |id: &str| format!("{id} sector {sector}, SST {sst}");
            assert_eq!(differing(&what("C1 (0)"), &by_keys, &followed(library, true)), 0, "C1");
            let euler = followed(simulation(&c.text(seam)), true);
            assert!(differing(&what("C2 Euler (> 0)"), &by_keys, &euler) > 0, "C2");
            let explicit = solved(sector, sst, "[motions.rotor.coupling]\nscheme = \"explicit\"\n");
            let explicit = first(steps, simulation(&explicit.text(&format!("{BDF2}{seam}"))), false);
            let by_keys = first(steps, simulation(&c.text(&format!("{BDF2}{seam}"))), true);
            // the columns of the coupling are missing there: the flow and the motion alone are compared
            let n = explicit.len();
            assert!(
                differing(&what("C2 explicit (> 0)"), &by_keys[..n], &explicit) > 0,
                "C2"
            );
        }
    }
}
