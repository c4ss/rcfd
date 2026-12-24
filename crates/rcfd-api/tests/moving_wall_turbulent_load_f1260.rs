//! F-1260 (ADR 1351): the load that moves a six-DOF body or a solved motion in a k-omega SST run is the moment or force
//! report of the same patches, with explicit and with strong coupling (L1 to L4); N is the control with the molecular
//! viscosity, C the convergence of the strong coupling, E what stays refused. Limits as registered in ADR 1351; each test
//! prints its numbers and `met` or `MISSED` before its assertion.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::sixdof::WallStress;

const STEPS: usize = 6;

/// The inner wall of the ring `1 <= r <= 2` is the body.
const RING: &str = r#"[mesh]
generator = "cylinder_ogrid"
nx = 48
ny = 12
r_in = 1.0
r_out = 2.0
depth = 0.1
[physics]
nu = 1e-4
rho = 1.0
[boundaries.cylinder]
velocity = "fixed"
turbulence = "wall"
[boundaries.farfield]
velocity = "fixed"
turbulence = "wall"
"#;

/// The channel of ADR 1295 A.
const CHANNEL: &str = r#"[mesh]
generator = "box_2d"
nx = 40
ny = 16
lx = 4.0
ly = 1.0
[physics]
nu = 1e-4
rho = 1.0
[initial]
velocity = [1.0, 0.0, 0.0]
[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
turbulence = "inlet"
turbulence_spec = "values"
k_value = 0.005
omega_value = 5.0
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.ymin]
velocity = "fixed"
turbulence = "wall"
[boundaries.ymax]
velocity = "fixed"
turbulence = "wall"
"#;

const SOLVER: &str = r#"[solver]
algorithm = "pimple"
n_outer = 2
convection = "linear_upwind"
non_orthogonal_correctors = 3
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
end_time = 1000.0
"#;

const SST: &str =
    "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.005\nomega_initial = 5.0\nwall_omega = \"automatic\"\n";

/// The reports `<name>` and `<name>_molecular` of `patch` along `direction`.
fn reports(kind: &str, name: &str, patch: &str, direction: &str) -> String {
    let one = |n: String, more: &str| {
        format!("[reports.{n}]\ntype = \"{kind}\"\npatch = \"{patch}\"\ndirection = {direction}\n{more}")
    };
    one(name.into(), "") + &one(format!("{name}_molecular"), "component = \"total_molecular\"\n")
}

/// The case without the turbulence settings of its patches.
fn laminar(text: &str) -> String {
    let turbulent = |l: &&str| l.starts_with("turbulence") || l.starts_with("k_value") || l.starts_with("omega_value");
    let lines = text.lines().filter(|l| !turbulent(l));
    lines.map(|l| format!("{l}\n")).collect()
}

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

/// The SST run of `flow` whose mesh moves by the table `mesh`.
fn run(flow: &str, mesh: &str) -> Simulation {
    let text = format!("{flow}{SST}");
    let mut s = Simulation::new(&case(&text)).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let model = s.turbulence_model_mut().unwrap();
    model.set_option("linear_tolerance", "1e-14").unwrap();
    let moving = format!("{}{mesh}", laminar(flow));
    s.set_dynamic_mesh_of(&case(&moving))
        .unwrap_or_else(|e| panic!("{e:?}\n{moving}"));
    s
}

fn report(s: &Simulation, name: &str) -> f64 {
    let (_, value) = s.report_values().into_iter().find(|(n, _)| n == name).unwrap();
    value.unwrap_or_else(|e| panic!("{e}")).value
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

/// How the load a step was advanced under is read.
enum Held {
    /// From the change of the speed of a body of this inertia or mass: about z, or along x.
    Turning(f64),
    Moving(f64),
    /// The record of the solved motion.
    Recorded,
}

/// Six steps: the load held over a step against the sum of the reports `names`, of the end of the step before (explicit) or of
/// the step (strong). `control`: the least distance to the molecular report.
fn loads(
    id: &str,
    s: &mut Simulation,
    dt: f64,
    held: Held,
    names: &[&str],
    strong: bool,
    control: Option<f64>,
) -> bool {
    let speed = |s: &Simulation| match held {
        Held::Turning(_) => s.dynamic_body().unwrap().state.w[2],
        Held::Moving(_) => s.dynamic_body().unwrap().state.v[0],
        Held::Recorded => 0.0,
    };
    let sum = |s: &Simulation, end: &str| names.iter().map(|n| report(s, &format!("{n}{end}"))).sum::<f64>();
    let (mut last, mut before) = (speed(s), None);
    let (mut worst, mut nearest) = (0.0f64, f64::INFINITY);
    for n in 1..=STEPS {
        s.step();
        assert!(s.failure().is_none(), "{id} step {n}: {:?}", s.failure());
        let now = speed(s);
        let load = match held {
            Held::Turning(i) | Held::Moving(i) => i * (now - last) / dt,
            Held::Recorded => s.dynamic_motion().unwrap().fluid_load,
        };
        last = now;
        let after = Some((sum(s, ""), sum(s, "_molecular")));
        if let Some((all, molecular)) = if strong { after } else { before } {
            let e = (load / all - 1.0).abs();
            println!("{id} {n}: held {load:e}, report {all:e}, molecular {molecular:e}");
            worst = if e.is_nan() { f64::INFINITY } else { worst.max(e) };
            nearest = nearest.min((load / molecular - 1.0).abs());
        }
        before = after;
    }
    let mut ok = met(
        id,
        worst <= 1e-8,
        format!("held load against the report {worst:.3e} (1e-8)"),
    );
    match control {
        Some(limit) => {
            let what = format!("against the molecular report at least {nearest:.3e} ({limit:e})");
            ok &= met("N", nearest >= limit, format!("{id} {what}"));
        }
        None => println!("N: {id} against the molecular report at least {nearest:.3e} (recorded)"),
    }
    if strong {
        let r = s.coupling_records();
        let most = r.iter().map(|r| r.iterations).max().unwrap_or(0);
        let good = r.len() == STEPS && r.iter().all(|r| r.converged) && most > 1;
        ok &= met("C", good, format!("{id}: {} steps, at most {most} iterations", r.len()));
    }
    ok
}

/// The coupling table `name` with the strong coupling, or none.
fn coupling(name: &str, strong: bool, more: &str) -> String {
    if strong {
        format!("[dynamic_mesh.{name}]\nscheme = \"strong\"\ntolerance = 1e-10\nmax_iterations = 40\n{more}")
    } else {
        String::new()
    }
}

const RING_MESH: &str = "[dynamic_mesh]\nenabled = true\nmoving_patches = [\"cylinder\"]\nfixed_patches = [\"farfield\"]\ndeformation = \"smoothing\"\n";
/// Inertia of the ring's body [kg m^2].
const INERTIA: f64 = 0.01;

fn ring(more: &str) -> String {
    let torque = reports("moment", "torque", "cylinder", "[0.0, 0.0, 1.0]");
    format!("{RING}{SOLVER}dt = 0.005\n{torque}{more}")
}

/// The four runs of a ring: explicit and strong, the two gradients along the wall.
fn ring_loads(id: &str, flow: &str, mesh: &dyn Fn(bool) -> String, held: &dyn Fn() -> Held) {
    let mut ok = true;
    for strong in [false, true] {
        for stress in [WallStress::OwnerCell, WallStress::WallVelocity] {
            let mut s = run(flow, &mesh(strong));
            s.set_wall_stress(stress).unwrap();
            let id = format!("{id} {} {stress:?}", if strong { "strong" } else { "explicit" });
            ok &= loads(&id, &mut s, 0.005, held(), &["torque"], strong, Some(1e-2));
        }
    }
    assert!(ok);
}

#[test]
fn l1_a_body_that_turns() {
    // the force on the ring is zero by symmetry: its test needs a floor
    let mesh = |strong| {
        format!(
            "{RING_MESH}motion = \"six_dof\"\n[dynamic_mesh.six_dof]\nmass = 1.0\ninertia = [{INERTIA:?}, {INERTIA:?}, {INERTIA:?}]\ntranslation_locked = [true, true, true]\nrotation = \"free\"\nangular_velocity = [0.0, 0.0, 1.0]\n{}",
            coupling("six_dof.coupling", strong, "force_scale = 1.0\n")
        )
    };
    ring_loads("L1", &ring(""), &mesh, &|| Held::Turning(INERTIA));
}

#[test]
fn l2_a_solved_rotation() {
    let motion = format!("[motions.rotor]\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\ninertia = {INERTIA:?}\n[motions.rotor.initial]\nangular_velocity = 1.0\n");
    let mesh = |strong| {
        format!(
            "{RING_MESH}region_motion = \"rotor\"\n{}",
            coupling("region_coupling", strong, "force_scale = 1.0\n")
        )
    };
    ring_loads("L2", &ring(&motion), &mesh, &|| Held::Recorded);
}

#[test]
fn l3_a_body_that_translates() {
    let both =
        reports("force", "lower", "ymin", "[1.0, 0.0, 0.0]") + &reports("force", "upper", "ymax", "[1.0, 0.0, 0.0]");
    let flow = format!("{CHANNEL}{SOLVER}dt = 0.02\n{both}");
    let mass = 0.01;
    let mut ok = true;
    for strong in [false, true] {
        let mesh = format!(
            "[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\", \"ymax\"]\ndeformation = \"rigid\"\nmotion = \"six_dof\"\n[dynamic_mesh.six_dof]\nmass = {mass:?}\ninertia = [1.0, 1.0, 1.0]\ntranslation_locked = [false, true, true]\n{}",
            coupling("six_dof.coupling", strong, "")
        );
        let id = if strong { "L3 strong" } else { "L3 explicit" };
        let mut s = run(&flow, &mesh);
        ok &= loads(
            id,
            &mut s,
            0.02,
            Held::Moving(mass),
            &["lower", "upper"],
            strong,
            Some(1e-2),
        );
    }
    assert!(ok);
}

#[test]
fn l4_a_solved_translation_with_pressure_and_shear() {
    let along = reports("force", "lower", "ymin", "[0.6, 0.8, 0.0]");
    let motion = "[motions.wall]\nkind = \"solved\"\ndofs = [\"translation\"]\naxis = [0.6, 0.8, 0.0]\ninertia = 20.0\n[motions.wall.initial]\nvelocity = 0.1\n";
    let flow = format!("{CHANNEL}{SOLVER}dt = 0.02\n{along}{motion}");
    let mut ok = true;
    for strong in [false, true] {
        let mesh = format!(
            "[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\"]\nfixed_patches = [\"ymax\"]\ndeformation = \"smoothing\"\nregion_motion = \"wall\"\n{}",
            coupling("region_coupling", strong, "added_mass = 1.4\n")
        );
        let id = if strong { "L4 strong" } else { "L4 explicit" };
        ok &= loads(
            id,
            &mut run(&flow, &mesh),
            0.02,
            Held::Recorded,
            &["lower"],
            strong,
            None,
        );
    }
    assert!(ok);
}

#[test]
fn e_layering_and_other_models_stay_refused() {
    let mut ok = true;
    let mut refused = |what: &str, text: &str, moving: &str, path: &str, part: &str| {
        let mut s = Simulation::new(&case(text)).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
        let d = s.set_dynamic_mesh_of(&case(moving)).err().unwrap_or_default();
        let hit = d.iter().any(|x| x.path == path && x.message.contains(part));
        ok &= met("E", hit, format!("{what}: {d:?}"));
    };
    let flow = format!("{CHANNEL}{SOLVER}dt = 0.02\n");
    let body = format!("{}[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\"]\nmotion = \"six_dof\"\n[dynamic_mesh.six_dof]\nmass = 1.0\ninertia = [1.0, 1.0, 1.0]\n", laminar(&flow));
    let epsilon = flow.replace("omega_value = 5.0", "epsilon_value = 0.002")
        + "[turbulence]\nmodel = \"k_epsilon\"\nk_initial = 0.005\nepsilon_initial = 0.002\n";
    refused(
        "a body with k-epsilon",
        &epsilon,
        &body,
        "turbulence.model",
        "k_omega_sst",
    );

    // layering needs the extruded box_3d stack with its piston at xmax
    let stack = format!(
        r#"[mesh]
generator = "box_3d"
nx = 6
ny = 3
nz = 3
[mesh.box_3d]
section = "rectangles"
[physics]
nu = 1e-4
[boundaries.xmin]
velocity = "zero_gradient"
pressure = "fixed"
turbulence = "zero_gradient"
[boundaries.xmax]
velocity = "fixed"
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
[boundaries.zmin]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
{SOLVER}dt = 0.02
"#
    );
    let layers = format!("{}[dynamic_mesh]\nenabled = true\nmoving_patches = [\"xmax\"]\ndeformation = \"layering\"\ndisplacement_expression_x = \"0.1 [m/s^2] * t^2\"\n", laminar(&stack));
    let stack = format!("{stack}{SST}");
    refused("layering", &stack, &layers, "dynamic_mesh.enabled", "layering");
    assert!(ok);
}
