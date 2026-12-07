//! F-617 (ADR 0539): the thermal predictor of the attempts of the nonlinear paths with a temperature field. Checks P1 to P5
//! (the start of an attempt: free expansion, prescribed values kept, no change without a change of the field, nonuniform fields
//! on three supports, the multiplicative form on a stretched state), FE1p, FE1c-p, FE1s-p, FE2p, FE0p, NC0, HB1p (the driver),
//! CONV, CONVp (the converged results do not depend on the start), INT1, INT2, INTn (the integrator), UBp and NCp (the bits
//! without a change, the predictor acts) and RFp (refusals) of the registration. Every aggregated error is required finite.

#[path = "pred_common/mod.rs"]
mod common;

use common::*;
use rcfd_fem::builders::hex_box;
use rcfd_fem::constraint::{prescribed_equations, Prescribed};
use rcfd_fem::nl_transient::NlTransientOptions;
use rcfd_fem::thermal::{free_expansion_start, TemperatureFieldHistory};
use rcfd_fem::transient::Rayleigh;
use rcfd_fem::{Constraint, SolidModel};

fn cube_with(sets: &[(&str, usize)]) -> SolidModel {
    let mut mesh = hex_box([0.0; 3], [1.0; 3], [2, 2, 2]).unwrap();
    let a = node_at(&mesh, [0.0, 0.0, 0.0]);
    mesh.add_node_set("A", vec![a]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel(ALPHA)).unwrap();
    for &(set, comp) in sets {
        m.add_constraint(Constraint::displacement(set, comp, 0.0)).unwrap();
    }
    m
}

// ------------------------------------------------------------------------------------------------- the start of an attempt

#[test]
fn p1_p5_the_start_of_an_attempt() {
    let mut c = Checks::new();
    let a = ALPHA * DT;
    let model = free_cube(steel(ALPHA));
    let n = model.dof_map().n_equations();
    let nn = model.mesh().nodes().len();
    let cold = uniform(&model, REF);
    let hot = uniform(&model, REF + DT);

    // P1: the free expansion of a uniform field from u = 0.
    let start = free_expansion_start(&model, &[], &vec![0.0; n], &cold, &hot, REF).unwrap();
    c.at_most("P1 start against alpha dT X", expansion_error(&model, &start, a), 1e-14);

    // P2: prescribed values kept (a constraint with a value and an extra prescribed value).
    let mut pm = free_cube(steel(ALPHA));
    pm.add_constraint(Constraint::displacement("B", 0, 3e-3)).unwrap();
    let dofs = pm.dof_map();
    let node_c = node_at(pm.mesh(), [0.0, 1.0, 0.0]);
    let extra = [Prescribed::new(node_c, 0, 1e-3)];
    let mut u_c = vec![0.0; n];
    for &(eq, v) in &prescribed_equations(&pm, &extra).unwrap() {
        u_c[eq] = v;
    }
    let start = free_expansion_start(&pm, &extra, &u_c, &cold, &hot, REF).unwrap();
    let fixed = prescribed_equations(&pm, &extra).unwrap();
    let differing = fixed
        .iter()
        .filter(|&&(eq, _)| start[eq].to_bits() != u_c[eq].to_bits())
        .count();
    let free_finite = start.iter().all(|v| v.is_finite());
    c.holds(
        "P2 prescribed values kept bit for bit, free entries finite",
        differing == 0 && free_finite && fixed.len() == 8 && dofs.n_equations() == n,
        &format!(
            "{differing} differing of {} fixed equations, finite {free_finite}",
            fixed.len()
        ),
    );

    // P3: no change of the field, or no expansion, leaves the start bit for bit.
    let mut u_x = expanded(&model, 0.37e-2);
    u_x[3] = -0.0;
    let nonuniform_a: Vec<f64> = (0..nn).map(|b| REF + 50.0 * r(b)).collect();
    let mut differing = 0usize;
    for (old, new) in [(&cold, &cold), (&hot, &hot), (&nonuniform_a, &nonuniform_a)] {
        let s = free_expansion_start(&model, &[], &u_x, old, new, REF).unwrap();
        differing += s.iter().zip(&u_x).filter(|(x, y)| x.to_bits() != y.to_bits()).count();
    }
    let no_alpha = free_cube(steel(0.0));
    let s = free_expansion_start(&no_alpha, &[], &u_x, &cold, &hot, REF).unwrap();
    differing += s.iter().zip(&u_x).filter(|(x, y)| x.to_bits() != y.to_bits()).count();
    c.holds(
        "P3 old = new and alpha = 0 leave the start unchanged",
        differing == 0,
        &format!("{differing} differing entries"),
    );

    // P4: nonuniform fields on three supports against the formula of D2 to D4 written out.
    type Support = (&'static str, SolidModel, Vec<(usize, usize)>);
    let supports: Vec<Support> = vec![
        (
            "3-2-1",
            free_cube(steel(ALPHA)),
            vec![(0, 0), (0, 1), (0, 2), (1, 1), (1, 2), (2, 2)],
        ),
        (
            "one pinned node",
            cube_with(&[("A", 0), ("A", 1), ("A", 2)]),
            vec![(0, 0), (0, 1), (0, 2)],
        ),
        ("x of one node", cube_with(&[("A", 0)]), vec![(0, 0)]),
    ];
    let t_old: Vec<f64> = (0..nn).map(|b| REF + 50.0 * r(b)).collect();
    let t_new: Vec<f64> = (0..nn).map(|b| REF + 50.0 * r(2 * b + 1)).collect();
    let mut p4: f64 = 0.0;
    for (name, m, fixed_nodes) in &supports {
        let dofs = m.dof_map();
        let mesh = m.mesh();
        let corners = [
            node_at(mesh, [0.0, 0.0, 0.0]),
            node_at(mesh, [1.0, 0.0, 0.0]),
            node_at(mesh, [0.0, 1.0, 0.0]),
        ];
        let mut u_c = vec![0.0; n];
        for (k, v) in u_c.iter_mut().enumerate() {
            *v = 1e-3 * r(k + 3);
        }
        // the fixed equations carry zero (the constraints are homogeneous)
        let fixed: Vec<usize> = fixed_nodes
            .iter()
            .map(|&(corner, comp)| dofs.equation(corners[corner], comp).unwrap())
            .collect();
        for &q in &fixed {
            u_c[q] = 0.0;
        }
        let start = free_expansion_start(m, &[], &u_c, &t_old, &t_new, REF).unwrap();
        // the formula written out
        let theta = |t: f64| 1.0 + ALPHA * (t - REF);
        let mut origin = [0.0; 3];
        for (node, x) in mesh.nodes().iter().enumerate() {
            for k in 0..3 {
                origin[k] += x[k] + u_c[dofs.equation(node, k).unwrap()];
            }
        }
        for o in &mut origin {
            *o /= nn as f64;
        }
        let d = |node: usize, k: usize| {
            let x = mesh.nodes()[node][k] + u_c[dofs.equation(node, k).unwrap()];
            (theta(t_new[node]) / theta(t_old[node]) - 1.0) * (x - origin[k])
        };
        let mut shift = [0.0; 3];
        for k in 0..3 {
            let mut s = 0.0;
            let mut cnt = 0;
            for &q in &fixed {
                let (node, comp) = dofs.node_component(q).unwrap();
                if comp == k {
                    s -= d(node, comp);
                    cnt += 1;
                }
            }
            if cnt > 0 {
                shift[k] = s / cnt as f64;
            }
        }
        let mut err: f64 = 0.0;
        for node in 0..nn {
            for k in 0..3 {
                let q = dofs.equation(node, k).unwrap();
                let expect = if fixed.contains(&q) {
                    u_c[q]
                } else {
                    u_c[q] + d(node, k) + shift[k]
                };
                worse(&mut err, (start[q] - expect).abs());
            }
        }
        println!("P4 {name}: {err:e}");
        worse(&mut p4, err);
    }
    c.at_most("P4 nonuniform start against the formula, three supports", p4, 1e-14);

    // P5: the multiplicative form on a stretched committed state.
    let e = 1e-2;
    let stretched = expanded(&model, e);
    let start = free_expansion_start(&model, &[], &stretched, &cold, &hot, REF).unwrap();
    let multiplicative: Vec<f64> = expanded(&model, e + a * (1.0 + e));
    let additive: Vec<f64> = expanded(&model, e + a);
    let mut m_err: f64 = 0.0;
    let mut a_dist: f64 = 0.0;
    for k in 0..n {
        worse(&mut m_err, (start[k] - multiplicative[k]).abs());
        worse(&mut a_dist, (start[k] - additive[k]).abs());
    }
    c.at_most("P5 start against u_c + a (1 + e) X", m_err, 1e-14);
    c.at_least("P5 distance to the additive start", a_dist, 1e-5);
    c.finish();
}

// ------------------------------------------------------------------------------------------------- the driver

// ------------------------------------------------------------------------------------------------- the integrator

#[test]
fn int1_int2_intn_the_integrator() {
    let mut c = Checks::new();
    let a = ALPHA * DT;
    let model = free_cube(steel(ALPHA));
    let n = model.dof_map().n_equations();
    let dt = 0.05;
    let ramp =
        TemperatureFieldHistory::new(REF, vec![(0.0, uniform(&model, REF)), (1.0, uniform(&model, REF + DT))]).unwrap();
    let rate = expanded(&model, a);
    let opts = NlTransientOptions::new(dt).newton(tight());
    let with = vibrate(
        &model,
        &opts
            .clone()
            .temperature_field(ramp.clone().with_thermal_predictor(true)),
        &vec![0.0; n],
        &rate,
        20,
    );
    let without = vibrate(&model, &opts.temperature_field(ramp), &vec![0.0; n], &rate, 20);
    let mut int1: f64 = 0.0;
    for (k, u) in with.u.iter().enumerate() {
        worse(&mut int1, expansion_error(&model, u, a * dt * (k + 1) as f64));
    }
    let per_step = with.corrections.iter().copied().max().unwrap();
    c.at_most("INT1 free expansion under the ramp with the predictor", int1, 1e-12);
    c.holds(
        "INT1 no halving, at most 1 correction per step",
        with.halvings == 0 && per_step <= 1 && with.u.len() == 20,
        &format!("halvings {}, corrections per step {per_step}", with.halvings),
    );
    let (tw, tn): (usize, usize) = (with.corrections.iter().sum(), without.corrections.iter().sum());
    c.holds(
        "INT2 the corrections with the predictor are fewer than without",
        tw < tn,
        &format!("with {tw}, without {tn}"),
    );
    c.holds(
        "NCp integrator: the corrections differ",
        with.corrections != without.corrections,
        &format!("{:?} against {:?}", with.corrections, without.corrections),
    );

    // INTn: the bar of V3T with the nonuniform step.
    let b = bar(steel(1e-5));
    let dt = 2e-6;
    let o = NlTransientOptions::new(dt)
        .damping(Rayleigh {
            mass: 20.0,
            stiffness: 2.0e-8,
        })
        .newton(tight());
    let zero = vec![0.0; b.dof_map().n_equations()];
    let vb = v3t_velocity(&b);
    let field = v3t_field(&b, dt);
    let with = vibrate(
        &b,
        &o.clone().temperature_field(field.clone().with_thermal_predictor(true)),
        &zero,
        &vb,
        40,
    );
    let without = vibrate(&b, &o.temperature_field(field), &zero, &vb, 40);
    let mut diff: f64 = 0.0;
    let mut scale: f64 = 0.0;
    for (x, y) in with.u.iter().zip(&without.u) {
        for (p, q) in x.iter().zip(y) {
            worse(&mut diff, (p - q).abs());
            worse(&mut scale, q.abs());
        }
    }
    c.at_most(
        "INTn V3T bar, relative difference of u with and without",
        diff / scale,
        1e-9,
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------- bits and refusals
