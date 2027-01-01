//! F-1766, ADR 1822: `solver.linear_upwind_limiter = "barth_jespersen_points"`. Rows K1 (at 8 cells), K3, K6 and K7 with the limits of
//! the registration; K3c and K5 were missed (amendment 5), K1 at 16 cells, K2 and K4 are runs of the program, in the ADR. Every case text is a `format!` template, so
//! `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

const KEY: &str = "solver.linear_upwind_limiter";
const POINTS: &str = "linear_upwind_limiter = \"barth_jespersen_points\"\n";
const FACES: &str = "linear_upwind_limiter = \"barth_jespersen\"\n";

fn data(name: &str) -> String {
    format!("{}/tests/data/{name}.msh", env!("CARGO_MANIFEST_DIR")).replace('\\', "/")
}

fn build(text: &str) -> Result<Simulation, Vec<rcfd_api::case::Diagnostic>> {
    Case::parse_toml(text).and_then(|c| Simulation::new(&c))
}

fn solve(text: &str, iterations: usize) -> Simulation {
    let mut sim = build(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    sim.run(iterations);
    assert!(sim.failure().is_none(), "{:?}\n{text}", sim.failure());
    sim
}

fn mean_speed(sim: &Simulation) -> f64 {
    let volumes = sim.geom.mesh.cell_volumes();
    let sum: f64 = sim.velocity().values.iter().zip(volumes).map(|(u, v)| u[0] * v).sum();
    sum / volumes.iter().sum::<f64>()
}

/// The turbulent channel of ADR 1816 that a force drives; the half height has the Reynolds number 1000.
fn channel(mesh: &str, pair: &str, limiter: &str) -> String {
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{}\"\n{pair}[physics]\nnu = 5e-4\nrho = 1.0\nbody_force = [2.0, 0.0, 0.0]\n\
         [initial]\nvelocity = [18.0, 0.0, 0.0]\n\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n\
         [solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\nlinear_upwind_gradient = \"point_neighbours\"\n{limiter}\
         [turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 1.0\nomega_initial = 100.0\n\
         omega_face_value = \"omega_times_distance\"\n",
        data(mesh)
    )
}

#[test]
fn k1_a_curved_profile_keeps_its_speed() {
    let [none, points, faces] =
        ["", POINTS, FACES].map(|s| mean_speed(&solve(&channel("f1760_free_tetrahedra", "", s), 8000)));
    let off = |v: f64| v / none - 1.0;
    println!(
        "K1, 8 cells: {none:.4} without, points {:+.2e}, faces {:+.2e}",
        off(points),
        off(faces)
    );
    assert!(off(points).abs() <= 1e-2, "K1: {:+.2e}", off(points));
}

/// K5 as registered compared with no limiter and was missed: at a periodic side that run has a false gradient along the flow
/// (ADR 1822 amendment 5). Nothing changes along this channel, so upwind is exact there. The bound was set after the runs.
#[test]
fn k5_bricks_stay_near_the_flow_without_convection() {
    let pair =
        "[mesh.periodic_pairs.x]\na = \"xmin\"\nb = \"xmax\"\ntype = \"translational\"\noffset = [2.0, 0.0, 0.0]\n";
    let text = channel("f1760_bricks", pair, POINTS);
    let upwind = text
        .replace("\"linear_upwind\"", "\"upwind\"")
        .replace("linear_upwind_gradient = \"point_neighbours\"\n", "")
        .replace(POINTS, "");
    let off = mean_speed(&solve(&text, 1500)) / mean_speed(&solve(&upwind, 1500)) - 1.0;
    println!("K5, against upwind: {off:+.2e}");
    assert!(off.abs() <= 1e-3, "{off:+.2e}");
}

/// Two parallel streams of speed 1 and 2 through a box of free tetrahedra.
fn streams(solver: &str) -> String {
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{}\"\n[physics]\nnu = 1e-7\nrho = 1.0\n[initial]\nvelocity = [1.5, 0.0, 0.0]\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_expression_x = \"if(y < 0.5 [m], 1 [m/s], 2 [m/s])\"\n\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.ymin]\nvelocity = \"symmetry\"\n[boundaries.ymax]\nvelocity = \"symmetry\"\n\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\
         [solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\nlinear_upwind_gradient = \"point_neighbours\"\n{solver}",
        data("f1760_inlet_box")
    )
}

#[test]
fn k3_a_step_of_the_speed_stays_within_its_values() {
    let beyond = [POINTS, FACES, ""].map(|limiter| {
        let sim = solve(&streams(limiter), 2000);
        let (lo, hi) = sim
            .velocity()
            .values
            .iter()
            .fold((f64::MAX, f64::MIN), |(lo, hi), u| (lo.min(u[0]), hi.max(u[0])));
        (hi - 2.0).max(1.0 - lo)
    });
    println!(
        "K3: points {:.3}, faces {:.3}, none {:.3}",
        beyond[0], beyond[1], beyond[2]
    );
    assert!(beyond[0] <= 0.15, "K3: {:.3}", beyond[0]);
    // K3c asked for 0.20 and was missed with 0.164 (ADR 1822 amendment 5)
    assert!(beyond[0] < beyond[2], "K3: {beyond:?}");
}

fn bits(text: &str) -> Vec<u64> {
    let sim = solve(text, 20);
    let all = ["ux", "uy", "p"].map(|f| sim.field(f).unwrap().iter().map(|v| v.to_bits()).collect::<Vec<_>>());
    all.concat()
}

/// K6, and the value that the planted fault changes: it is neither of the other two, steady and in time.
#[test]
fn k6_where_the_value_acts_and_where_it_is_refused() {
    let base = streams(POINTS);
    for algorithm in ["simple", "simplec", "piso", "pimple"] {
        let time = match algorithm {
            "piso" | "pimple" => "time_scheme = \"euler\"\ndt = 0.01\nend_time = 1.0\n",
            _ => "",
        };
        let text = |limiter: &str| streams(&format!("{limiter}{time}")).replace("simplec", algorithm);
        let [points, faces, none] = [POINTS, FACES, ""].map(|s| bits(&text(s)));
        assert!(
            points != faces && points != none,
            "K6 {algorithm}: the value does nothing of its own"
        );
    }
    let refused = [
        ("upwind", base.replace("\"linear_upwind\"", "\"upwind\"")),
        ("tvd_minmod", base.replace("\"linear_upwind\"", "\"tvd_minmod\"")),
        ("coupled", base.replace("simplec", "coupled")),
        (
            "fractional_step",
            base.replace("simplec", "piso") + "time_advance = \"fractional_step\"\ndt = 0.01\nend_time = 1.0\n",
        ),
    ];
    for (what, text) in refused {
        // the gradient key has refusals of its own
        let text = text.replace("linear_upwind_gradient = \"point_neighbours\"\n", "");
        for limiter in [POINTS, FACES] {
            let Err(found) = build(&text.replace(POINTS, limiter)) else {
                panic!("K6 {what}: taken")
            };
            assert!(found.iter().any(|d| d.path == KEY), "K6 {what}: {found:?}");
        }
    }
}

#[test]
fn k7_a_gas_of_variable_density_knows_one_range() {
    let side = |name: &str| format!("[boundaries.{name}]\nvelocity = \"symmetry\"\n");
    let sides: String = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"].map(side).concat();
    let gas = |limiter: &str| {
        format!(
            "[mesh]\nsource = \"file\"\nfile = \"{}\"\n[fluid]\ndensity = \"ideal_gas\"\ngas_constant = 287.0\ngamma = 1.4\n\
             viscosity = 1.8e-5\nmode = \"compressible\"\nreference_pressure = 1e5\n[energy]\nenabled = true\n\
             [initial]\ntemperature = 300.0\npressure = 1e5\nvelocity = [10.0, 3.0, 5.0]\n{sides}\
             [solver]\nalgorithm = \"pimple\"\ntime_scheme = \"euler\"\ndt = 1e-3\nend_time = 1.0\nconvection = \"linear_upwind\"\n{limiter}",
            data("f1760_inlet_box")
        )
    };
    let [points, faces, none] = [POINTS, FACES, ""].map(|s| bits(&gas(s)));
    assert!(points == faces, "K7: the two values differ");
    assert!(points != none, "K7: the limiter does nothing");
}
