//! F-1755, ADR 1811: a channel driven at a given mean speed with `solver.bulk_velocity_control = "damped"`, the rows R1 to R3 and R6
//! to R8 with the limits of the registration. Channel of height 1, 8 cells across, walls at y = 0 and 1. Every case text is a
//! `format!` template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

const DAMPED: &str = "bulk_velocity_control = \"damped\"\n";
const SIMPLEC: &str = "algorithm = \"simplec\"\n";

#[derive(Clone, Copy, PartialEq)]
enum Mesh {
    Bricks,
    SplitBricks,
    Free,
}

/// The channel with the lines `drive` in `[physics]` and `solver` in `[solver]`; `speed`: what it starts with.
fn channel(mesh: Mesh, laminar: bool, drive: &str, solver: &str, speed: f64) -> String {
    let data = |name: &str| {
        let file = format!("{}/tests/data/{name}", env!("CARGO_MANIFEST_DIR")).replace('\\', "/");
        format!("source = \"file\"\nfile = \"{file}\"\n")
    };
    let pair =
        "[mesh.periodic_pairs.x]\na = \"xmin\"\nb = \"xmax\"\ntype = \"translational\"\noffset = [0.5, 0.0, 0.0]\n";
    let mesh = match mesh {
        Mesh::Bricks => data("f1755_bricks.msh") + pair,
        Mesh::SplitBricks => data("f1755_split_bricks.msh") + pair,
        // its file pairs the two ends
        Mesh::Free => data("f1762_free_periodic.msh"),
    };
    let (nu, model) = if laminar {
        (0.1, "")
    } else {
        (
            5e-4,
            "wall_loads = { stress = \"wall_velocity\", cell_offset = \"corrected\" }\n[turbulence]\nmodel = \"k_omega_sst\"\n\
             k_initial = 1.0\nomega_initial = 100.0\nperiodic_seam = { diffusivity = \"pair\" }\n",
        )
    };
    let walls: String = ["ymin", "ymax"]
        .iter()
        .map(|w| {
            format!(
                "[boundaries.{w}]\nvelocity = \"fixed\"\n[reports.{w}]\ntype = \"force\"\npatch = \"{w}\"\n\
                 direction = [1.0, 0.0, 0.0]\ncomponent = \"viscous\"\n"
            )
        })
        .collect();
    format!(
        "[mesh]\n{mesh}[physics]\nnu = {nu}\nrho = 1.0\n{drive}[initial]\nvelocity = [{speed:?}, 0.0, 0.0]\n\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\
         [solver]\nconvection = \"linear_upwind\"\nlinear_upwind_gradient = \"point_neighbours\"\nmax_iterations = 24000\n\
         tolerance_u = 1e-8\ntolerance_p = 1e-8\n{solver}{model}{walls}"
    )
}

fn start(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

/// Mean speed along x.
fn mean(sim: &Simulation) -> f64 {
    let volume = sim.geom.mesh.cell_volumes();
    let sum: f64 = sim.velocity().values.iter().zip(volume).map(|(u, v)| u[0] * v).sum();
    sum / volume.iter().sum::<f64>()
}

struct Run {
    volume: f64,
    speed: f64,
    friction: f64,
    /// Iterations until the residual is below 1e-5 and the friction within 1e-3 of its last value for good.
    settled_after: usize,
    /// Residual below 1e-5 at the end, friction and mean speed moved by less than 1e-3 over the last quarter.
    settled: bool,
}

fn run(text: &str, most: usize) -> Run {
    let mut sim = start(text);
    // iteration, mean speed, friction, residual of the velocity
    let mut all: Vec<(usize, f64, f64, f64)> = Vec::new();
    while sim.iteration() < most {
        let s = sim.step();
        if sim.failure().is_some() {
            break;
        }
        let friction: f64 = sim.report_values().iter().map(|r| r.1.as_ref().unwrap().value).sum();
        all.push((sim.iteration(), mean(&sim), friction, s.res_u));
        if s.res_u < 1e-8 && s.res_p < 1e-8 {
            break;
        }
    }
    let &(n, speed, friction, res) = all.last().unwrap();
    let close = |a: f64, b: f64| (a / b - 1.0).abs() < 1e-3;
    let quarter = &all[3 * all.len() / 4..];
    let still = quarter.iter().all(|a| close(a.1, speed) && close(a.2, friction));
    let bad = all.iter().rposition(|a| a.3 >= 1e-5 || !close(a.2, friction));
    println!("    {n} iterations, residual {res:.1e}, mean speed {speed:.5}, friction {friction:.5}, still {still}");
    Run {
        volume: sim.geom.mesh.cell_volumes().iter().sum(),
        speed,
        friction,
        settled_after: bad.map_or(0, |i| all[i].0),
        settled: still && res < 1e-5 && sim.failure().is_none(),
    }
}

/// R1 to R3: the run with a given force, then the run at the mean speed it ends with.
fn rows(mesh: Mesh, laminar: bool, solver: &str) {
    // with more relaxation a given force needs more than 8000 as well (ADR 1811, rows M3 and M4)
    let most = if solver == SIMPLEC { 8000 } else { 24000 };
    let (force, guess) = if laminar { (1.2, 1.0) } else { (2.0, 18.0) };
    let drive = format!("body_force = [{force:?}, 0.0, 0.0]\n");
    // the cross-flow of the turbulent bricks falls to round-off, and the default residual divides by its size (ADR 1811, amendment 4)
    let norm = match mesh {
        Mesh::Bricks if !laminar => "residual_norm = \"balance\"\n",
        _ => "",
    };
    let solver = format!("{solver}{norm}");
    let given = run(&channel(mesh, laminar, &drive, &solver, guess), most);
    assert!(given.settled, "the run with a given force");
    let at_speed = format!("{solver}{DAMPED}bulk_velocity = {:?}\n", given.speed);
    let driven = run(&channel(mesh, laminar, "", &at_speed, given.speed), most);
    let off = driven.friction / given.friction - 1.0;
    println!(
        "R1 settled {}, R2 friction {off:+.2e} (1e-3), R3 iterations {} against {}",
        driven.settled, driven.settled_after, given.settled_after
    );
    assert!(driven.settled, "R1");
    assert!(off.abs() <= 1e-3, "R2: {off:.2e}");
    assert!(driven.settled_after <= 2 * given.settled_after, "R3");
}

#[test]
fn r1_r2_r3_turbulent_bricks() {
    rows(Mesh::Bricks, false, SIMPLEC);
}

#[test]
fn r1_r2_r3_turbulent_split_bricks() {
    rows(Mesh::SplitBricks, false, SIMPLEC);
}

#[test]
fn r1_r2_r3_turbulent_free_tetrahedra() {
    rows(Mesh::Free, false, SIMPLEC);
}

#[test]
fn r1_r2_r3_laminar() {
    rows(Mesh::Bricks, true, SIMPLEC);
    rows(Mesh::SplitBricks, true, SIMPLEC);
}

#[test]
fn r1_r2_r3_simplec_relaxed() {
    rows(Mesh::SplitBricks, false, &format!("{SIMPLEC}alpha_u = 0.7\n"));
}

#[test]
fn r1_r2_r3_simple() {
    rows(
        Mesh::SplitBricks,
        false,
        "algorithm = \"simple\"\nalpha_u = 0.7\nalpha_p = 0.3\n",
    );
}

#[test]
fn r6_r7_the_default_and_a_case_without_a_drive_keep_every_bit() {
    let bits = |text: &str| {
        let mut sim = start(text);
        sim.run(30);
        let u = sim.velocity().values.iter().flatten().map(|x| x.to_bits());
        u.collect::<Vec<_>>()
    };
    let hash = |text: &str| Case::parse_toml(text).unwrap().tree.content_hash();
    let driven = |more: &str| {
        let solver = format!("{SIMPLEC}bulk_velocity = 19.6\n{more}");
        channel(Mesh::Bricks, false, "", &solver, 19.6)
    };
    let (absent, plain) = (driven(""), driven("bulk_velocity_control = \"plain\"\n"));
    assert_eq!(bits(&absent), bits(&plain));
    assert_eq!(hash(&absent), hash(&plain));
    assert_ne!(bits(&absent), bits(&driven(DAMPED)), "the key does nothing");
    let forced = |more: &str| {
        let solver = format!("{SIMPLEC}{more}");
        channel(Mesh::Bricks, false, "body_force = [2.0, 0.0, 0.0]\n", &solver, 18.0)
    };
    assert_eq!(bits(&forced("")), bits(&forced(DAMPED)));
}

#[test]
fn r8_the_laminar_force() {
    let text = format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = 20\nlx = 0.5\nly = 1.0\n\
         periodic_x = true\n\
         [physics]\nnu = 0.05\nrho = 1.0\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n\
         [solver]\nconvection = \"linear_upwind\"\nmax_iterations = 3000\ntolerance_u = 1e-10\ntolerance_p = 1e-10\n\
         bulk_velocity = 1.0\n{SIMPLEC}{DAMPED}\
         [reports.ymin]\ntype = \"force\"\npatch = \"ymin\"\ndirection = [1.0, 0.0, 0.0]\ncomponent = \"viscous\"\n\
         [reports.ymax]\ntype = \"force\"\npatch = \"ymax\"\ndirection = [1.0, 0.0, 0.0]\ncomponent = \"viscous\"\n"
    );
    let end = run(&text, 3000);
    // the walls carry the force: 12 nu U / H^2 over the volume
    let off = end.friction / (12.0 * 0.05 * end.volume) - 1.0;
    println!("R8: {off:+.2e} (5e-3)");
    assert!(off.abs() <= 5e-3 && (end.speed - 1.0).abs() < 1e-6, "R8: {off:.2e}");
}

/// R9: twenty iterations, a restart file and twenty more give the bits of forty.
#[test]
fn r9_a_continued_run_keeps_every_bit() {
    let solver = format!("{SIMPLEC}{DAMPED}bulk_velocity = 19.6\nmomentum_rel_tol = 1e-8\npressure_rel_tol = 1e-8\n");
    let text = channel(Mesh::Bricks, false, "", &solver, 19.6);
    let steps = |sim: &mut Simulation| {
        (0..20).for_each(|_| {
            let _ = sim.step();
        })
    };
    let file = std::env::temp_dir().join(format!("rcfd_f1755_{}.rcfd", std::process::id()));
    let (mut whole, mut second) = (start(&text), start(&text));
    steps(&mut whole);
    whole.save_restart(&file).unwrap();
    let report = second.restart_from(&file, rcfd_post::remap::RemapMethod::Gradient, None);
    std::fs::remove_file(&file).unwrap();
    assert_eq!(report.unwrap()["restart"], "exact");
    steps(&mut whole);
    steps(&mut second);
    let bits = |sim: &Simulation| {
        let u = sim.velocity().values.iter().flatten().map(|x| x.to_bits());
        u.collect::<Vec<_>>()
    };
    assert_eq!(bits(&whole), bits(&second), "R9");
}
