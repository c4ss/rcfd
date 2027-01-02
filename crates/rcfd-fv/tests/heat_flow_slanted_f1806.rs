//! F-1806, ADR 1862: the heat through a wall with constant density as the equation has it, on slanted cells too. Rows H1 to H5, H4b, H9 and
//! their limits are those of the registration.

mod tetrahedra_box;
mod wedge_layers;

use rcfd_core::vec3::Vec3;
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::energy::EnergySolver;
use rcfd_fv::{FvGeometry, ScalarField};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::mesh::Mesh;
use std::sync::Arc;
use tetrahedra_box::tetrahedra;
use wedge_layers::wedges;

const K: f64 = 0.3;
const SIDES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];

/// A temperature on `mesh` that is `value` on every face of `sides` and has no slope on the others; `rho cp` is 1.
fn energy(mesh: Mesh, sides: &[&str], value: fn(Vec3) -> f64) -> EnergySolver {
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut t = ScalarField::from_fn("T", &geom, value);
    for side in sides {
        let centres = geom.mesh.face_centres();
        let faces = geom.mesh.patch(side).unwrap().faces();
        let given = faces.map(|f| [value(centres[f]), 0.0, 0.0]).collect();
        t.set_bc(&geom, side, Box::new(FixedValue(Profile::PerFace(given))))
            .unwrap();
    }
    EnergySolver::new(geom, t, K)
}

fn constant(_: f64) -> f64 {
    K
}

/// Changes by a factor of about two over the temperatures of [`rough`].
fn warmer(t: f64) -> f64 {
    K * (1.0 + 0.2 * t)
}

/// Sweeps without a flow until the residual is below 1e-12, with the conductivity `k` of the last temperature on every face.
fn solve(en: &mut EnergySolver, k: fn(f64) -> f64) {
    let g = en.geom.clone();
    let (own, nei) = (g.mesh.owner(), g.mesh.neighbour());
    let still = vec![0.0; g.mesh.n_faces()];
    let mut left = 1.0;
    for _ in 0..2000 {
        let (t, wall) = (&en.t.values, en.t.boundary_values(&g));
        let at = |f: usize| match nei.get(f) {
            Some(n) => k(0.5 * (t[own[f]] + t[*n])),
            None => k(wall[f - g.n_internal]),
        };
        en.alpha_face = Some((0..g.mesh.n_faces()).map(at).collect());
        left = en.iterate(&still);
        if left < 1e-12 {
            break;
        }
    }
    println!("residual {left:.1e}");
}

fn rough(x: Vec3) -> f64 {
    (3.0 * x[0]).sin() + x[1] * x[1] - (4.0 * x[2] * x[1]).cos()
}

#[test]
fn h1_a_linear_temperature_gives_the_exact_heat() {
    let en = energy(tetrahedra(4), &SIDES, |x| 1.0 + 2.0 * x[0] - 3.0 * x[1] + 5.0 * x[2]);
    for (side, slope) in SIDES.iter().zip([2.0, -2.0, -3.0, 3.0, 5.0, -5.0]) {
        let (now, today) = (en.solved_heat_flow_out(side, &constant), en.heat_flow_out(side, K));
        println!("H1 {side}: {now:.12} of {:.12}, {today:.6} today", K * slope);
        assert!((now - K * slope).abs() <= 1e-10 * 5.0 * K, "{side}: {now}");
        let one = en.solved_heat_flow_out_k(side, K);
        assert!((now - one).abs() <= 1e-12 * 5.0 * K, "H9 {side}: {now} {one}");
    }
}

/// The tetrahedra with a source, solved: heat out of all sides minus the source, as the equation has it and by today's function, over
/// the sum of the heats.
fn balance(k: fn(f64) -> f64) -> [f64; 2] {
    let mut en = energy(tetrahedra(4), &SIDES, rough);
    let source: Vec<f64> = en.geom.mesh.cell_centres().iter().map(|x| 2.0 + 3.0 * x[0]).collect();
    let given: f64 = source.iter().zip(en.geom.mesh.cell_volumes()).map(|(s, v)| s * v).sum();
    en.source = Some(source);
    solve(&mut en, k);
    let heats = SIDES.map(|s| [en.solved_heat_flow_out(s, &k), en.heat_flow_out_var(s, &k)]);
    for (side, [now, today]) in SIDES.iter().zip(heats) {
        println!(
            "H5 {side}: {now:.9}, {today:.9} today, {:+.2} %",
            100.0 * (now / today - 1.0)
        );
    }
    let scale = given.abs() + heats.iter().map(|h| h[0].abs()).sum::<f64>();
    let off = [0, 1].map(|i| (heats.iter().map(|h| h[i]).sum::<f64>() - given).abs() / scale);
    println!("off by {:.2e}, today {:.2e}", off[0], off[1]);
    off
}

#[test]
fn h2_the_heat_through_all_sides_is_the_source() {
    let [now, today] = balance(constant);
    assert!(now <= 1e-9, "H2: {now:e}");
    assert!(today >= 1e-4, "H2c: {today:e}");
}

#[test]
fn h3_also_with_a_conductivity_that_depends_on_the_temperature() {
    let [now, _] = balance(warmer);
    assert!(now <= 1e-9, "H3: {now:e}");
}

fn uniform_wall(x: Vec3) -> f64 {
    if x[2] < 1e-9 {
        0.0
    } else {
        1.0 + (3.0 * x[0]).sin() * x[1]
    }
}

fn changing_wall(x: Vec3) -> f64 {
    if x[2] < 1e-9 {
        0.5 * x[0]
    } else {
        1.0
    }
}

#[test]
fn h4_today_s_bits_where_the_equation_has_no_such_part() {
    let brick = box_mesh([5, 4, 3], [1.0, 1.0, 0.2], [Grading::Uniform; 3]).unwrap();
    for (mesh, sides, scheme) in [
        (wedges(5, 0.0), &["wall", "top"][..], ConvScheme::LinearUpwind),
        (brick, &SIDES[..], ConvScheme::LinearUpwind),
        (tetrahedra(3), &SIDES[..], ConvScheme::Upwind),
    ] {
        let mut en = energy(mesh, sides, rough);
        en.convection = scheme;
        solve(&mut en, warmer);
        for side in sides {
            let (now, today) = (
                en.solved_heat_flow_out(side, &warmer),
                en.heat_flow_out_var(side, &warmer),
            );
            println!("H4 {side}: {now}");
            assert_eq!(now.to_bits(), today.to_bits(), "{side}");
            let (now, today) = (en.solved_heat_flow_out_k(side, K), en.heat_flow_out(side, K));
            assert_eq!(now.to_bits(), today.to_bits(), "H4b {side}");
        }
    }
}

#[test]
fn h5_leaning_layers() {
    let lean = 20f64.to_radians().tan();
    for (name, value) in [
        ("uniform wall", uniform_wall as fn(Vec3) -> f64),
        ("changing wall", changing_wall),
    ] {
        let mut en = energy(wedges(5, lean), &["wall", "top"], value);
        solve(&mut en, constant);
        let [wall, top] = ["wall", "top"].map(|s| en.solved_heat_flow_out(s, &constant));
        let today = en.heat_flow_out("wall", K);
        println!(
            "H5 {name}: {wall:.9}, {today:.9} today, {:+.3} %",
            100.0 * (wall / today - 1.0)
        );
        assert!(
            (wall + top).abs() <= 1e-9 * (wall.abs() + top.abs()),
            "{name}: {wall} {top}"
        );
    }
}
