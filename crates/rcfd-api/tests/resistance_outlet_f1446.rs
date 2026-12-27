//! F-1446 (ADR 1587): the duct with a fan and a resistance outlet (Z3 of ADR 0012) under `solver.simplec_boundary_compensation`.
//! Before ADR 1587 its flow went to 1e42 m3/s, as the key took the damping out of the loop of outlet pressure and flow.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::lumped::{bisect, network_pressure, FanCurve};
use rcfd_post::remap::RemapMethod;

const R1: f64 = 1000.0;
const R2: f64 = 40000.0;

fn duct(rows: usize, key: bool, jump: bool) -> Simulation {
    let key = if key {
        "simplec_boundary_compensation = true"
    } else {
        ""
    };
    let jump = if jump {
        "[components.jump]\ntype = \"porous_jump\"\nzone = \"box\"\nbox_min = [1.2, -1.0, -1.0]\nbox_max = [1.3, 1.0, 1.0]\n\
         direction = [1.0, 0.0, 0.0]\nthickness = 0.02\npermeability = 1e-8\ninertial_resistance = 1000.0"
    } else {
        ""
    };
    let text = format!(
        r#"
[mesh]
generator = "channel_2d"
nx = 100
ny = {rows}
lx = 2.0
ly = 0.2
depth = 0.1
[physics]
nu = 1.5e-5
rho = 1.2
[initial]
velocity = [1.0, 0.0, 0.0]
[boundaries.inlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.walls]
velocity = "symmetry"
[solver]
algorithm = "simplec"
convection = "upwind"
h_operator = "from_solution"
momentum_rel_tol = 1e-8
pressure_rel_tol = 1e-8
pressure_max_iter = 1000
max_iterations = 100000
tolerance_u = 1e-14
tolerance_p = 1e-14
{key}
[components.fan]
type = "fan"
zone = "box"
box_min = [0.4, -1.0, -1.0]
box_max = [0.6, 1.0, 1.0]
direction = [1.0, 0.0, 0.0]
curve_flow = [0.0, 0.03, 0.06]
curve_pressure = [200.0, 140.0, 0.0]
relax = 0.02
[components.net]
type = "network_outlet"
patch = "outlet"
reference_pressure = 0.0
resistance_linear = {R1}
resistance_quadratic = {R2}
relax = 0.02
{jump}
"#
    );
    let case = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"))
}

fn steps(sim: &mut Simulation, n: usize) {
    for _ in 0..n {
        sim.step();
    }
}

fn flow(sim: &Simulation) -> f64 {
    let p = sim.geom.mesh.patch("outlet").unwrap();
    p.faces().filter(|&f| !sim.geom.empty[f]).map(|f| sim.flux()[f]).sum()
}

/// Q5: the flow meets the operating point and the outlet pressure the resistance, with the limits of Z3.
#[test]
fn q5_the_duct_with_the_key_meets_the_operating_point() {
    let fan = FanCurve::new(vec![0.0, 0.03, 0.06], vec![200.0, 140.0, 0.0]).unwrap();
    let q_op = bisect(|q| fan.eval(q) - network_pressure(0.0, R1, R2, q), 0.0, 0.06);
    for rows in [2, 1] {
        let mut sim = duct(rows, true, false);
        steps(&mut sim, 6000);
        let q = flow(&sim);
        let (eq, ep) = (
            (q / q_op - 1.0).abs(),
            (sim.monitors.last("net_dp").unwrap() / network_pressure(0.0, R1, R2, q) - 1.0).abs(),
        );
        println!("Q5, {rows} rows: Q {q:.9e} against {q_op:.9e}, off by {eq:.2e} (limit 5e-3); outlet pressure off by {ep:.2e} (limit 1e-4)");
        assert!(sim.failure().is_none(), "{:?}", sim.failure());
        assert!(eq <= 5e-3, "{rows} rows: flow off by {eq}");
        assert!(ep <= 1e-4, "{rows} rows: outlet pressure off by {ep}");
    }
}

/// Q6: where the duct settles with and without the key, both give one flow.
#[test]
fn q6_the_key_does_not_move_the_flow_of_a_duct_with_a_loss() {
    let [with, without] = [true, false].map(|key| {
        let mut sim = duct(2, key, true);
        steps(&mut sim, 6000);
        flow(&sim)
    });
    let e = (with / without - 1.0).abs();
    println!("Q6: Q {with:.12e} with the key, {without:.12e} without, {e:.2e} (limit 1e-8)");
    assert!(e <= 1e-8, "{e}");
}

/// Q7: a restart file holds the outlet pressure of the iteration before.
#[test]
fn q7_a_continued_run_keeps_the_bits() {
    let file = std::env::temp_dir().join(format!("rcfd_f1446_{}.rcfd", std::process::id()));
    let mut a = duct(2, true, false);
    steps(&mut a, 20);
    a.save_restart(&file).unwrap();
    let mut b = duct(2, true, false);
    let report = b.restart_from(&file, RemapMethod::Gradient, None).unwrap();
    std::fs::remove_file(&file).unwrap();
    assert_eq!(report["restart"], "exact", "{report}");
    steps(&mut a, 20);
    steps(&mut b, 20);
    let bits = |s: &Simulation| -> Vec<u64> {
        let (ux, p) = (s.field("ux").unwrap(), s.field("p").unwrap());
        s.flux().iter().chain(&ux).chain(&p).map(|x| x.to_bits()).collect()
    };
    assert!(bits(&a) == bits(&b), "the continued run has other bits");
}
