//! F-1747, ADR 1803: `solver.face_velocity`. The rows V1 to V5 and V7 to V12 and their limits are those of the registration; the meshes
//! are two kinds of tetrahedra and bricks between two plates, and a kinked duct with prism layers, 8 cells across. Every case text is a `format!` template, so `rules_w19c` E2
//! does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

const KEY: &str = "solver.face_velocity";
const CENTRE: &str = "face_velocity = \"face_centre\"\n";
const NU: f64 = 0.1;

/// Flow between plates at y = 0 and 1 over the length 2, mean speed 1, with the parabola at the inlet.
fn plates(mesh: &str, solver: &str) -> String {
    let file = format!("{}/tests/data/f1747_{mesh}.msh", env!("CARGO_MANIFEST_DIR")).replace('\\', "/");
    let wall = |w: &str| {
        format!(
            "[boundaries.{w}]\nvelocity = \"fixed\"\n[reports.{w}]\ntype = \"force\"\npatch = \"{w}\"\n\
             component = \"viscous\"\ndirection = [1.0, 0.0, 0.0]\n"
        )
    };
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n[physics]\nnu = {NU}\nrho = 1.0\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n\
         [solver]\nalgorithm = \"simplec\"\nmax_iterations = 1500\ntolerance_u = 1e-9\ntolerance_p = 1e-9\n{solver}\
         [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_expression_x = \"6 [m/s] * (y / 1 [m]) * (1 - y / 1 [m])\"\n\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n{}{}\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\
         [reports.p]\ntype = \"volume_average\"\nfield = \"p\"\n",
        wall("ymin"),
        wall("ymax"),
    )
}

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

/// The settled run, and how far its pressure loss and its friction are above the closed form.
fn run(mesh: &str, solver: &str) -> (Simulation, [f64; 2]) {
    let mut sim = Simulation::new(&parse(&plates(mesh, solver))).unwrap_or_else(|e| panic!("{e:?}"));
    sim.run(1500);
    assert!(sim.failure().is_none(), "{:?}", sim.failure());
    let depth = sim.geom.mesh.cell_volumes().iter().sum::<f64>() / 2.0;
    let value = |name: &str| {
        let all = sim.report_values();
        let found = all.iter().find(|r| r.0 == name).expect(name);
        found.1.as_ref().unwrap_or_else(|e| panic!("{e:?}")).value
    };
    let loss = value("p") / (12.0 * NU) - 1.0;
    let friction = (value("ymin") + value("ymax")).abs() / (24.0 * NU * depth) - 1.0;
    println!("{mesh} {solver:?}: loss {loss:+.2e}, friction {friction:+.2e}");
    assert!(loss.is_finite() && friction.is_finite());
    (sim, [loss, friction])
}

#[test]
fn v1_the_loss_on_a_free_mesh_of_tetrahedra() {
    let [loss, friction] = run("free_tetrahedra", CENTRE).1;
    assert!(loss.abs() <= 2e-2, "V1: loss {loss:.2e}");
    assert!(friction.abs() <= 3e-2, "V1: friction {friction:.2e}");
}

#[test]
fn v1c_without_the_key_it_is_far_off() {
    let [loss, _] = run("free_tetrahedra", "").1;
    assert!(loss >= 4e-2, "V1c: {loss:.2e}");
}

#[test]
fn v2_the_loss_on_split_bricks_with_and_without_the_key() {
    let [loss, friction] = run("split_bricks", CENTRE).1;
    let [without, _] = run("split_bricks", "").1;
    assert!(loss.abs() <= 3e-2, "V2: loss {loss:.2e}");
    assert!(friction.abs() <= 2e-2, "V2: friction {friction:.2e}");
    assert!(without >= 4e-2, "V2c: {without:.2e}");
}

#[test]
fn v3_bricks_do_not_see_the_key() {
    let ([with, _], [without, _]) = (run("bricks", CENTRE).1, run("bricks", "").1);
    let off = ((1.0 + with) / (1.0 + without) - 1.0).abs();
    assert!(off <= 1e-7, "V3: {off:.2e}");
}

#[test]
fn v4_the_default_written_out_changes_nothing() {
    let [plain, written] = ["", "face_velocity = \"centre_line\"\n"].map(|k| parse(&plates("free_tetrahedra", k)));
    assert_eq!(plain.tree.content_hash(), written.tree.content_hash());
    assert_eq!(plain.to_toml(), written.to_toml());
    assert!(!plain.to_toml().contains("face_velocity"));
    let with = parse(&plates("free_tetrahedra", CENTRE));
    assert_ne!(plain.tree.content_hash(), with.tree.content_hash());
    assert!(with.to_toml().contains("face_velocity"));
    let [a, b] = [plain, written].map(|case| {
        let mut sim = Simulation::new(&case).unwrap();
        sim.run(20);
        sim.field("ux").unwrap().iter().map(|v| v.to_bits()).collect::<Vec<_>>()
    });
    assert_eq!(a, b);
}

#[test]
fn v5_refused_where_it_was_not_tried() {
    let base = plates("free_tetrahedra", CENTRE);
    let algorithm = |name: &str| base.replace("\"simplec\"", &format!("\"{name}\""));
    let cases = [
        ("coupled", algorithm("coupled")),
        ("piso", algorithm("piso")),
        ("pimple", algorithm("pimple")),
        ("compressible", algorithm("compressible")),
        ("fluid.density", format!("{base}[fluid]\ndensity = \"ideal_gas\"\n")),
        ("multiphase.enabled", format!("{base}[multiphase]\nenabled = true\n")),
        (
            "frozen_flow",
            base.replace(CENTRE, &format!("{CENTRE}frozen_flow = true\n")),
        ),
        ("mrf", format!("{base}[sources.turning]\ntype = \"mrf\"\n")),
        ("fan", format!("{base}[components.fan]\ntype = \"fan\"\n")),
    ];
    for (what, text) in cases {
        let found = Case::parse_toml(&text).expect_err(what);
        let mine: Vec<_> = found.iter().filter(|d| d.path == KEY).collect();
        assert_eq!(mine.len(), 1, "V5 {what}: {found:?}");
        assert!(mine[0].message.contains(what), "V5 {what}: {}", mine[0].message);
    }
    parse(&base);
}

#[test]
fn v7_the_correction_with_the_face_flux_gives_the_same_loss() {
    let [plain, _] = run("free_tetrahedra", CENTRE).1;
    let [other, _] = run(
        "free_tetrahedra",
        &format!("{CENTRE}velocity_correction = \"face_flux\"\n"),
    )
    .1;
    let off = ((1.0 + other) / (1.0 + plain) - 1.0).abs();
    println!("V7: {off:.2e} (1e-6)");
    assert!(off <= 1e-6, "V7: {off:.2e}");
}

#[test]
fn v8_the_keys_that_are_used_on_tetrahedra_together() {
    let keys = "velocity_correction = \"face_flux\"\nlinear_upwind_gradient = \"point_neighbours\"\n\
                linear_upwind_limiter = \"none\"\nalpha_u = 0.8\n";
    let [loss, friction] = run("free_tetrahedra", &format!("{CENTRE}{keys}")).1;
    assert!(loss.abs() <= 2e-2, "V8: loss {loss:.2e}");
    assert!(friction.abs() <= 3e-2, "V8: friction {friction:.2e}");
}

/// The kinked duct of V9: 60 degrees, 22 layers of prisms on both walls with shifted triangles, tetrahedra inside, k-omega SST.
fn kinked(solver: &str) -> Case {
    let file = format!("{}/tests/data/f1747_kinked_duct.msh", env!("CARGO_MANIFEST_DIR")).replace('\\', "/");
    parse(&format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n[physics]\nnu = 1e-5\nrho = 1.0\n[initial]\nvelocity = [0.5, 0.0, 0.0]\n\
         [turbulence]\nmodel = \"k_omega_sst\"\n\
         [solver]\nalgorithm = \"simplec\"\nmax_iterations = 1500\ntolerance_u = 1e-7\ntolerance_p = 1e-7\n\
         linear_upwind_gradient = \"point_neighbours\"\nlinear_upwind_limiter = \"barth_jespersen\"\n\
         velocity_correction = \"face_flux\"\nalpha_u = 0.8\n{solver}\
         [boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\nturbulence_spec = \"intensity_length\"\n\
         turbulence_intensity = 0.05\nturbulence_length = 0.07\n\
         [boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\
         [boundaries.w1]\nvelocity = \"fixed\"\n[boundaries.w2]\nvelocity = \"fixed\"\n\
         [reports.p]\ntype = \"area_average\"\nfield = \"p\"\npatch = \"inlet\"\n"
    ))
}

/// V9 (ADR 1803, amendment 4) is a recorded miss: 15.3 percent below bricks with 16 cells across, limit 15;
/// without the key this mesh is 15.6 percent below. V9d gates: the key must not run away here.
#[test]
fn v9_layers_that_turn_a_corner() {
    let mut sim = Simulation::new(&kinked(CENTRE)).unwrap_or_else(|e| panic!("{e:?}"));
    sim.run(1500);
    assert!(sim.failure().is_none(), "{:?}", sim.failure());
    let all = sim.report_values();
    let p = all.iter().find(|r| r.0 == "p").unwrap();
    let loss = 2.0 * p.1.as_ref().unwrap().value;
    println!("V9: {:+.3e} against bricks (0.15, recorded miss)", loss / 1.219 - 1.0);
    let off = loss / 1.0285 - 1.0;
    println!("V9d: {off:+.3e} against the same mesh without the key (0.05)");
    assert!(off.abs() <= 0.05, "V9d: {off:.3e}");
}

#[test]
fn v10_no_face_of_the_tetrahedra_is_bounded() {
    for mesh in ["free_tetrahedra", "split_bricks"] {
        let sim = Simulation::new(&parse(&plates(mesh, CENTRE))).unwrap();
        let levers = rcfd_fv::simple::face_centre_levers(&sim.geom);
        let largest = levers.iter().copied().fold(0.0, f64::max);
        println!("V10 {mesh}: largest {largest:.3} of {} faces", levers.len());
        assert!(levers.iter().all(|l| *l < 1.0), "V10 {mesh}: {largest}");
    }
}

#[test]
fn v11_the_note_names_the_bounded_faces() {
    let note = |case: &Case| {
        let sim = Simulation::new(case).unwrap();
        sim.setup_slips()
            .into_iter()
            .find(|d| d.id == "SV329")
            .map(|d| d.to_json())
    };
    let found = note(&kinked(CENTRE)).expect("SV329");
    println!("V11: {found}");
    assert_eq!(found["path"], KEY);
    assert_eq!(note(&kinked("")), None);
    assert_eq!(note(&parse(&plates("free_tetrahedra", CENTRE))), None);
}

/// SV328 comes with a wall function on tetrahedra only: not in laminar flow, not without the key, not on layers.
#[test]
fn v12_the_warning_for_turbulence_on_tetrahedra_at_the_wall() {
    let warns = |case: &Case| {
        let sim = Simulation::new(case).unwrap_or_else(|e| panic!("{e:?}"));
        let all = rcfd_api::rules::dynamic_setup_diagnostics(&sim);
        all.into_iter().find(|d| d.id == "SV328").map(|d| d.to_json())
    };
    let turbulent = |solver: &str| {
        let text = plates("free_tetrahedra", solver);
        parse(&format!("{text}[turbulence]\nmodel = \"k_omega_sst\"\n"))
    };
    let found = warns(&turbulent(CENTRE)).expect("SV328");
    println!("V12: {found}");
    assert_eq!(found["path"], KEY);
    for without in [turbulent(""), parse(&plates("free_tetrahedra", CENTRE)), kinked(CENTRE)] {
        assert_eq!(warns(&without), None);
    }
}
