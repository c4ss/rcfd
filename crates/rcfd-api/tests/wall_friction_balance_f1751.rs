//! F-1751, ADR 1807: in a steady channel the reported friction equals the force that drives the flow, on tetrahedra with both keys of
//! `solver.wall_loads` only. The rows B1 to B6 and their limits are those of the registration. The meshes are 0.5 x 1 x 0.5 with walls at y = 0
//! and 1 and repeat along x. Every case text is a `format!` template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::rules::dynamic_setup_diagnostics;
use rcfd_api::sim::Simulation;

const BOTH: &str = "wall_loads = { stress = \"wall_velocity\", cell_offset = \"corrected\" }\n";
const VOLUME: f64 = 0.25;

/// The channel with the reports `reports` on each wall: laminar with the force 1.2 and the mean speed 1, or k-omega SST with the force 2, the
/// friction velocity 1 and the Reynolds number 1000 of its half height.
fn channel(mesh: &str, turbulent: bool, solver: &str, reports: &[(&str, &str)]) -> String {
    let file = format!("{}/tests/data/f1751_{mesh}.msh", env!("CARGO_MANIFEST_DIR")).replace('\\', "/");
    // the free mesh names its periodic faces itself
    let pair = match mesh {
        "free_tetrahedra" => "",
        _ => {
            "[mesh.periodic_pairs.x]\na = \"xmin\"\nb = \"xmax\"\ntype = \"translational\"\noffset = [0.5, 0.0, 0.0]\n"
        }
    };
    let (nu, force, start, model, scheme) = if turbulent {
        let model = "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 1.0\nomega_initial = 100.0\n\
                     periodic_seam = { diffusivity = \"pair\" }\n";
        (
            5e-4,
            2.0,
            18.0,
            model,
            "linear_upwind_gradient = \"point_neighbours\"\n",
        )
    } else {
        (0.1, 1.2, 1.0, "", "")
    };
    let mut walls = String::new();
    for wall in ["ymin", "ymax"] {
        walls += &format!("[boundaries.{wall}]\nvelocity = \"fixed\"\n");
        for (name, keys) in reports {
            walls += &format!("[reports.{name}_{wall}]\npatch = \"{wall}\"\n{keys}");
        }
    }
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n{pair}[physics]\nnu = {nu}\nrho = 1.0\nbody_force = [{force:?}, 0.0, 0.0]\n\
         [initial]\nvelocity = [{start:?}, 0.0, 0.0]\n{model}[solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\n\
         max_iterations = 6000\ntolerance_u = 1e-9\ntolerance_p = 1e-9\n{scheme}{solver}{walls}\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n"
    )
}

const FRICTION: (&str, &str) = (
    "f",
    "type = \"force\"\ncomponent = \"viscous\"\ndirection = [1.0, 0.0, 0.0]\n",
);

fn build(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"))
}

fn solve(text: &str, iterations: usize) -> Simulation {
    let mut sim = build(text);
    sim.run(iterations);
    assert!(sim.failure().is_none(), "{:?}", sim.failure());
    sim
}

fn value(sim: &Simulation, name: &str) -> f64 {
    let all = sim.report_values();
    let found = all.iter().find(|r| r.0 == name).expect(name);
    found.1.as_ref().unwrap_or_else(|e| panic!("{e:?}")).value
}

/// How far the reported friction of both walls is above the force that drives the settled flow.
fn excess(mesh: &str, turbulent: bool, solver: &str) -> f64 {
    let (force, iterations) = if turbulent { (2.0, 6000) } else { (1.2, 3000) };
    let sim = solve(&channel(mesh, turbulent, solver, &[FRICTION]), iterations);
    let friction = (value(&sim, "f_ymin") + value(&sim, "f_ymax")).abs();
    let off = friction / (force * VOLUME) - 1.0;
    println!("{mesh}, turbulent {turbulent}, {solver:?}: friction over force {off:+.2e}");
    off
}

#[test]
fn b1_laminar_friction_on_tetrahedra_carries_the_force() {
    for mesh in ["split_bricks", "free_tetrahedra"] {
        let off = excess(mesh, false, BOTH);
        assert!(off.abs() <= 1e-3, "B1 {mesh}: {off:.2e}");
    }
    let today = excess("split_bricks", false, "");
    assert!(today.abs() >= 5e-3, "B1c: {today:.2e}");
}

#[test]
fn b2_friction_of_a_wall_function_on_split_bricks() {
    let off = excess("split_bricks", true, BOTH);
    assert!(off.abs() <= 5e-3, "B2: {off:.2e}");
    let today = excess("split_bricks", true, "");
    assert!(today >= 0.10, "B2c: {today:.2e}");
}

#[test]
fn b2_friction_of_a_wall_function_on_a_free_mesh() {
    let off = excess("free_tetrahedra", true, BOTH);
    assert!(off.abs() <= 5e-3, "B2: {off:.2e}");
}

#[test]
fn b3_friction_under_layers() {
    let off = excess("layers", true, BOTH);
    assert!(off.abs() <= 5e-3, "B3: {off:.2e}");
}

#[test]
fn b4_bricks_do_not_see_the_keys() {
    let [with, today] = [BOTH, ""].map(|k| excess("bricks", false, k));
    assert!((with - today).abs() <= 1e-9, "B4: {with:.3e} against {today:.3e}");
}

#[test]
fn b5_coefficient_and_moment_are_of_the_same_friction() {
    let coefficient =
        "type = \"force_coefficient\"\ncomponent = \"viscous\"\ndirection = [1.0, 0.0, 0.0]\nu_ref = 2.0\na_ref = 0.25\n";
    let moment = "type = \"moment\"\ndirection = [0.0, 0.0, 1.0]\norigin = [0.0, 0.5, 0.0]\n";
    let reports = [FRICTION, ("c", coefficient), ("m", moment)];
    let mut text = channel("split_bricks", false, BOTH, &reports);
    text +=
        "[reports.p_ymin]\ntype = \"force\"\npatch = \"ymin\"\ncomponent = \"pressure\"\ndirection = [0.0, 1.0, 0.0]\n";
    let sim = solve(&text, 3000);
    for wall in ["ymin", "ymax"] {
        let [f, c] = ["f", "c"].map(|r| value(&sim, &format!("{r}_{wall}")));
        // 0.5 rho u_ref^2 a_ref = 0.5
        println!("B5 {wall}: force {f:.6}, coefficient {c:.6}");
        assert!((c * 0.5 / f - 1.0).abs() <= 1e-3, "B5 {wall}: {c} and {f}");
    }
    // the friction alone has the moments +0.5 f and -0.5 f about the middle; the pressure adds the same kind of moment on both walls
    let turn = value(&sim, "m_ymin") + value(&sim, "m_ymax");
    let push = sim_pressure_moment(&sim);
    let friction = 0.5 * (value(&sim, "f_ymin") - value(&sim, "f_ymax"));
    println!("B5: moment {turn:.6}, of the pressure {push:.6}, of the friction {friction:.6}");
    let scale = 0.5 * value(&sim, "f_ymin").abs();
    assert!(
        (turn - push - friction).abs() <= 1e-3 * scale,
        "B5: {turn} {push} {friction}"
    );
}

/// The moment about z through (0, 0.5) of the normal stresses on both walls: the whole moment less that of the forces along x.
fn sim_pressure_moment(sim: &Simulation) -> f64 {
    let g = &sim.geom;
    let pressure = sim.pressure().boundary_values(g);
    let mut sum = 0.0;
    for wall in ["ymin", "ymax"] {
        for f in g.mesh.patch(wall).unwrap().faces() {
            let (s, x) = (g.mesh.face_area_vectors()[f], g.mesh.face_centres()[f]);
            sum += x[0] * s[1] * pressure[f - g.n_internal];
        }
    }
    sum
}

#[test]
fn b6_the_hint_names_the_walls_and_the_reports() {
    let hint = |text: &str| {
        let all = dynamic_setup_diagnostics(&build(text));
        all.into_iter().find(|d| d.id == "SV327").map(|d| d.to_json())
    };
    let friction = [FRICTION];
    for mesh in ["split_bricks", "free_tetrahedra"] {
        let found = hint(&channel(mesh, false, "", &friction)).expect(mesh);
        let message = found["message"].as_str().unwrap();
        for word in [
            "ymin",
            "ymax",
            "reports.f_ymin",
            "reports.f_ymax",
            "wall_velocity",
            "corrected",
        ] {
            assert!(message.contains(word), "B6 {mesh}: {word} is not in {message}");
        }
        assert_eq!(found["severity"], "info");
        assert_eq!(found["path"], "solver.wall_loads");
    }
    let one = "wall_loads = { cell_offset = \"corrected\" }\n";
    assert!(
        hint(&channel("split_bricks", false, one, &friction)).is_some(),
        "one key is not enough"
    );
    let pressure = (
        "p",
        "type = \"force\"\ncomponent = \"pressure\"\ndirection = [0.0, 1.0, 0.0]\n",
    );
    let silent = [
        ("both keys", channel("split_bricks", false, BOTH, &friction)),
        ("pressure alone", channel("split_bricks", false, "", &[pressure])),
        ("no report", channel("split_bricks", false, "", &[])),
        ("bricks", channel("bricks", false, "", &friction)),
        ("layers", channel("layers", true, "", &friction)),
    ];
    for (what, text) in silent {
        assert!(hint(&text).is_none(), "B6: a hint with {what}");
    }
}
