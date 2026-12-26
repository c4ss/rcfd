//! F-1052 (ADR 1567): the aerodynamic-damping driver on a flow case and the mapped modes of a solid
//! (`rcfd_api::aerodamp_case`): the order of the shapes (C1), the operating point (C2) and a strip clamped at both ends
//! under a channel flow (D1 to D3). The strip is a **demonstration** that the parts work together and validates nothing:
//! coarse mesh, one time step, no reference value. Every value is printed.

use rcfd_api::aerodamp_case::{driven_modes, flow_at, flow_digest, largest_displacement, run_case_points};
use rcfd_api::case::Case;
use rcfd_api::cosim_case::fluid_from_case;
use rcfd_api::mode_wall::{map_modes_quadratic, modal_shapes, WallModes};
use rcfd_fem::builders::hex_box;
use rcfd_fem::hex20::upgrade_to_hex20;
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::{Constraint, Material, SolidModel};
use rcfd_fv::cosim::{Fluid, MapSettings};
use rcfd_post::aerodamp_points::{BaseSettings, DriverSettings, OperatingPoint, PointResult};
use serde_json::json;
use std::f64::consts::PI;

const LENGTH: f64 = 1.0;
const THICK: f64 = 0.02;
/// `box_2d` makes its one layer of cells `lx/nx` deep.
const DEPTH: f64 = LENGTH / 40.0;
const AMPLITUDE: f64 = 3e-3;

fn channel() -> Case {
    Case::from_json(&json!({
        "mesh": {"generator": "box_2d", "nx": 40, "ny": 16, "lx": LENGTH, "ly": 0.2},
        "physics": {"nu": 1e-3, "rho": 1.0},
        "boundaries": {
            "xmin": {"velocity": "fixed", "velocity_value": [2.0, 0.0, 0.0]},
            "xmax": {"velocity": "zero_gradient", "pressure": "fixed", "pressure_value": 0.0},
            "ymin": {"velocity": "fixed", "velocity_value": [0.0, 0.0, 0.0]},
            "ymax": {"velocity": "fixed", "velocity_value": [0.0, 0.0, 0.0]}
        },
        "solver": {
            "algorithm": "pimple", "n_outer": 8, "n_correctors": 2, "alpha_u": 1.0, "alpha_p": 1.0,
            "consistent_correctors": {"enabled": true}, "convection": "central", "time_scheme": "euler",
            "momentum_rel_tol": 1e-10, "pressure_rel_tol": 1e-10, "pressure_abs_tol": 1e-16,
            "momentum_max_iter": 5000, "pressure_max_iter": 5000
        },
        "cosim": {"patch": "ymin", "fixed_patches": ["xmin", "xmax", "ymax"]}
    }))
    .unwrap_or_else(|e| panic!("the case does not parse: {e:?}"))
}

/// The first two modes of the strip on the lower wall of the channel.
fn strip_modes(case: &Case) -> WallModes {
    let box8 = hex_box([0.0, -THICK, 0.0], [LENGTH, THICK, DEPTH], [20, 1, 1]).unwrap();
    let mut model = SolidModel::new(upgrade_to_hex20(&box8).unwrap().0);
    model
        .add_material("all", Material::isotropic_elastic(6e7, 0.3, 1e4, 0.0).unwrap())
        .unwrap();
    for set in ["xmin", "xmax"] {
        for c in 0..3 {
            model.add_constraint(Constraint::displacement(set, c, 0.0)).unwrap();
        }
    }
    for set in ["zmin", "zmax"] {
        model.add_constraint(Constraint::displacement(set, 2, 0.0)).unwrap();
    }
    let mut options = ModalOptions::new(2);
    options.tolerance = 1e-8; // the relative residual of this thin strip ends at 2e-10 (ADR 1567, amendment 2)
    let modal = modal_analysis(&model, &options).unwrap();
    let mesh = rcfd_api::sim::build_mesh(case).unwrap();
    let shapes = modal_shapes(&model, &modal);
    map_modes_quadratic(&model, &shapes, "ymax", &mesh, "ymin", &MapSettings::projection(1e-6)).unwrap()
}

fn at(speed: f64) -> OperatingPoint {
    OperatingPoint {
        name: format!("{speed} m/s"),
        inflow_speed: speed,
        rotation_speed: 0.0,
    }
}

#[test]
fn c1_the_shapes_are_in_the_order_of_the_fluids_points() {
    let case = channel();
    let modes = strip_modes(&case);
    let fluid = fluid_from_case(&case).unwrap();
    let wall = fluid.point_coordinates();
    assert_ne!(wall, modes.points, "the two orders are equal: the check sees nothing");
    let driven = driven_modes(&modes, &fluid, AMPLITUDE, &[1, 0]).unwrap();
    assert_eq!(driven.len(), 2);
    for (d, k) in driven.iter().zip([1, 0]) {
        for (p, v) in wall.iter().zip(&d.shape) {
            let i = modes.points.iter().position(|q| q == p).expect("a point of the patch");
            assert_eq!(v, &modes.re[k][i], "mode {k} at {p:?}");
        }
        assert_eq!(d.omega, 2.0 * PI * modes.frequencies[k]);
        assert_eq!(d.modal_mass, 1.0);
        println!(
            "C1: {}: w {:.4} rad/s, largest displacement {:.3e} m",
            d.name,
            d.omega,
            largest_displacement(d)
        );
    }
    let e = driven_modes(&modes, &fluid, AMPLITUDE, &[2]).unwrap_err();
    assert!(e.contains("no mode at position 2"), "{e}");
    let mut moved = modes;
    moved.points[0][0] += 1e-9;
    let e = driven_modes(&moved, &fluid, AMPLITUDE, &[0]).unwrap_err();
    assert!(e.contains("is not a point of patch"), "{e}");
}

#[test]
fn c2_the_operating_point_of_a_flow_case() {
    let mut case = channel();
    let value = |c: &Case| c.get("boundaries.xmin.velocity_value").unwrap();
    assert_eq!(
        value(&flow_at(&case, &["xmin"], &at(0.5)).unwrap()),
        json!([0.5, 0.0, 0.0])
    );
    case.set("boundaries.xmin.velocity_value", json!([3.0, 4.0, 0.0]))
        .unwrap();
    assert_eq!(
        value(&flow_at(&case, &["xmin"], &at(10.0)).unwrap()),
        json!([6.0, 8.0, 0.0])
    );
    let refused = |patch: &str, p: OperatingPoint, text: &str| {
        let e = flow_at(&case, &[patch], &p).expect_err(text);
        println!("C2: {e}");
        assert!(e.contains(text), "{e}");
    };
    refused(
        "xmin",
        OperatingPoint {
            rotation_speed: 5.0,
            ..at(1.0)
        },
        "rotating frame",
    );
    refused("nowhere", at(1.0), "'nowhere'");
    refused("xmax", at(1.0), "no fixed velocity");
    refused("ymax", at(1.0), "no direction");
}

#[test]
fn d_a_strip_under_a_channel_flow_is_driven_at_three_speeds() {
    let case = channel();
    let mut settings = DriverSettings::new(BaseSettings {
        dt: 0.02,
        max_steps: 2000,
        settled_steps: 5,
        tolerance: 1e-6,
    });
    settings.cycles = 4;
    settings.periodic_tolerance = 1e-2;
    let points = [at(0.0), at(0.5), at(1.0)];
    let run = |keep: &[usize]| -> Vec<PointResult> {
        run_case_points(
            &case,
            &["xmin"],
            &points,
            &settings,
            |_| Ok(strip_modes(&case)),
            AMPLITUDE,
            keep,
        )
        .into_iter()
        .map(|r| r.unwrap())
        .collect()
    };
    let start = std::time::Instant::now();
    let all = run(&[0, 1]);
    println!("D: {:.1} s", start.elapsed().as_secs_f64());
    let mut missed = Vec::new();
    for r in &all {
        println!(
            "D: {}: base state in {} steps, change {:.2e}",
            r.point.name, r.base.steps, r.base.change
        );
        for (name, m) in &r.modes {
            let m = match m {
                Ok(m) => m,
                Err(e) => {
                    missed.push(format!("D1: {}, {name}: {e}", r.point.name));
                    continue;
                }
            };
            let size = PI * m.amplitude * m.harmonic.in_phase.hypot(m.harmonic.quadrature);
            let apart = (m.work_per_cycle - m.work_by_faces).abs() / size;
            println!(
                "D: {}, {name}: w {:.4}, m_a {:.4e}, k_a {:.4e}, c {:.4e}, W {:.4e}, by faces {:.4e} (apart {apart:.2e}), \
                 zeta {:.4e} (of it the step about {:.4e}), w_eff change {:.3e}, flagged {}, cycle change {:.2e}",
                r.point.name,
                m.omega,
                m.added_mass,
                m.stiffness,
                m.damping,
                m.work_per_cycle,
                m.work_by_faces,
                m.damping_ratio,
                m.step_damping_estimate,
                m.frequency_change,
                m.flagged,
                m.cycle_change
            );
            if r.point.inflow_speed == 0.0 && m.work_per_cycle >= 0.0 {
                missed.push(format!("D2: {name}: W {:e} at rest", m.work_per_cycle));
            }
            if apart.is_nan() || apart > 1e-2 {
                missed.push(format!("D3: {}, {name}: {apart:e}", r.point.name));
            }
        }
    }
    if format!("{all:?}") != format!("{:?}", run(&[0, 1])) {
        missed.push("D1: the second run differs".into());
    }
    for (a, b) in all.iter().zip(&run(&[1])) {
        if format!("{:?}", a.modes[1]) != format!("{:?}", b.modes[0]) || a.base != b.base {
            missed.push(format!("D1: {}: the second mode alone differs", a.point.name));
        }
    }
    // the digest sees the velocity field
    let mut fluid = fluid_from_case(&case).unwrap();
    let before = flow_digest(&fluid).unwrap();
    fluid.flow.u.values[7][0] += 1e-12;
    assert_ne!(before, flow_digest(&fluid).unwrap());
    assert!(missed.is_empty(), "missed: {missed:#?}");
}
