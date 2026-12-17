//! ADR 1223, candidate E3 of ADR 1220: the axisymmetric valve-port mesh generator. Checks V1, V2, A1 to A3, P1, P2, R1,
//! R2 and the negative control N1 of the registration; limits as registered there.

use rcfd_core::vec3;
use rcfd_mesh::quality::compute_metrics;
use rcfd_mesh::valve_axisym::{valve_axisym, ValveAxisym};
use rcfd_mesh::{Mesh, PatchKind};
use std::f64::consts::PI;

const MM: f64 = 1e-3;

/// Test geometry G with sector S5 (5 deg, one layer).
fn g(lift_mm: f64) -> ValveAxisym {
    ValveAxisym {
        r_axis: 1.0 * MM,
        r_stem: 4.0 * MM,
        r_port: 17.0 * MM,
        r_valve: 20.0 * MM,
        r_cyl: 35.0 * MM,
        l_in: 100.0 * MM,
        t_head: 5.0 * MM,
        l_cyl: 150.0 * MM,
        lift: lift_mm * MM,
        angle: 5f64.to_radians(),
        n_theta: 1,
        nr: [2, 6, 3, 10],
        nz: [30, 3, 6, 20],
    }
}

/// Integral of r over the fluid region of the half-plane, written from the region (not from the mesh).
fn q(v: &ValveAxisym) -> f64 {
    let h = |a: f64, b: f64| (b * b - a * a) / 2.0;
    h(v.r_stem, v.r_port) * v.l_in
        + h(v.r_stem, v.r_cyl) * v.lift
        + h(v.r_valve, v.r_cyl) * v.t_head
        + h(v.r_axis, v.r_cyl) * (v.l_cyl - v.lift - v.t_head)
}

fn chord_volume(v: &ValveAxisym) -> f64 {
    let n = v.n_theta as f64;
    n * (v.angle / n).sin() * q(v)
}

fn rel(m: f64, e: f64) -> f64 {
    (m - e).abs() / e.abs()
}

fn base_quads(v: &ValveAxisym) -> usize {
    let [a, b, c, d] = v.nr;
    let [z0, z1, z2, z3] = v.nz;
    (a + b + c + d) * z0 + d * z1 + (b + c + d) * z2 + b * z3
}

fn patch_area(m: &Mesh, name: &str) -> f64 {
    let p = m.patch(name).unwrap_or_else(|| panic!("no patch {name}"));
    p.faces().map(|f| vec3::norm(m.face_area_vectors()[f])).sum()
}

fn max_non_orth(m: &Mesh) -> f64 {
    compute_metrics(m).non_orthogonality.iter().cloned().fold(0.0, f64::max)
}

#[test]
fn v1_volume_equals_the_chord_revolved_volume_at_three_lifts() {
    for lift in [2.0, 6.0, 10.0] {
        let v = g(lift);
        let m = valve_axisym(&v).expect("valve mesh");
        assert_eq!(m.n_cells(), base_quads(&v) * v.n_theta, "lift {lift} mm: cell count");
        for c in 0..m.n_cells() {
            let faces = m.cell_faces(c);
            assert_eq!(faces.len(), 6, "cell {c} is not a hexahedron");
            let mut pts: Vec<usize> = faces.iter().flat_map(|&f| m.face_points(f).to_vec()).collect();
            pts.sort_unstable();
            pts.dedup();
            assert_eq!(pts.len(), 8, "cell {c} is not a hexahedron");
        }
        let vmin = m.cell_volumes().iter().cloned().fold(f64::INFINITY, f64::min);
        assert!(vmin > 0.0, "lift {lift} mm: smallest cell volume {vmin}");
        let e = rel(m.total_volume(), chord_volume(&v));
        println!(
            "V1 lift {lift} mm: volume {:.15e}, chord {:.15e}, rel {e:.3e}",
            m.total_volume(),
            chord_volume(&v)
        );
        assert!(e <= 1e-10, "V1 lift {lift} mm: relative error {e:e} > 1e-10");
    }
}

#[test]
fn v2_full_revolution_volume_and_no_cyclic_pair() {
    let v = ValveAxisym {
        angle: 2.0 * PI,
        n_theta: 24,
        ..g(6.0)
    };
    let m = valve_axisym(&v).expect("valve mesh");
    let e = rel(m.total_volume(), chord_volume(&v));
    println!("V2: volume {:.15e}, rel {e:.3e}", m.total_volume());
    assert!(e <= 1e-10, "V2 relative error {e:e} > 1e-10");
    assert!(m.patch("theta_min").is_none() && m.patch("theta_max").is_none());
    let a3 = max_non_orth(&m);
    println!("A3: full revolution max non-orthogonality {a3:e} deg");
    assert!(a3 <= 1e-6, "A3 {a3} deg > 1e-6 deg");
}

#[test]
fn n1_largest_non_orthogonality_is_at_most_70_deg_and_equals_its_closed_form() {
    let v = g(6.0);
    // innermost radial cell [r_axis, r_axis + (r_stem - r_axis) / nr[0]], the only one whose cyclic faces are worst
    let (a, b) = (v.r_axis, v.r_axis + (v.r_stem - v.r_axis) / v.nr[0] as f64);
    let x = v.angle / v.n_theta as f64;
    let rho = 2.0 / 3.0 * (b.powi(3) - a.powi(3)) / (b * b - a * a);
    let closed = (((a + b) / 2.0 - rho * (1.0 + x.cos()) / 2.0).abs())
        .atan2(rho * x.sin() / 2.0)
        .to_degrees();
    for lift in [2.0, 6.0, 10.0] {
        let m = valve_axisym(&g(lift)).expect("valve mesh");
        let worst = max_non_orth(&m);
        let e = rel(worst, closed);
        println!("A1/A2 lift {lift} mm: max non-orthogonality {worst:.12} deg, closed form {closed:.12}, rel {e:.3e}");
        assert!(worst <= 70.0, "A1 lift {lift} mm: {worst} deg > 70 deg");
        assert!(e <= 1e-9, "A2 lift {lift} mm: relative error {e:e} > 1e-9");
    }
}

#[test]
fn p1_patches_are_named_placed_and_the_sides_are_a_rotational_cyclic_pair() {
    let v = g(6.0);
    let m = valve_axisym(&v).expect("valve mesh");
    let mut names: Vec<&str> = m.patches().iter().map(|p| p.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "axis",
            "inlet",
            "outlet",
            "seat",
            "stem",
            "theta_max",
            "theta_min",
            "valve",
            "walls"
        ],
        "P1 patch names"
    );
    let kind = |n: &str| m.patch(n).expect("patch").kind.clone();
    assert_eq!(kind("inlet"), PatchKind::Inlet);
    assert_eq!(kind("outlet"), PatchKind::Outlet);
    assert_eq!(kind("axis"), PatchKind::Symmetry);
    for n in ["valve", "seat", "stem", "walls"] {
        assert_eq!(kind(n), PatchKind::Wall, "P1 kind of {n}");
    }
    for (a, b) in [("theta_min", "theta_max"), ("theta_max", "theta_min")] {
        let p = m.patch(a).expect("cyclic patch");
        assert_eq!(p.kind, PatchKind::Cyclic, "P1 {a} kind");
        assert_eq!(p.periodic_with.as_deref(), Some(b), "P1 {a} partner");
    }
    let rot = m
        .patch("theta_min")
        .and_then(|p| p.rotation)
        .expect("P1 theta_min rotation");
    assert!(vec3::norm(rot.origin) <= 1e-12, "P1 rotation origin {:?}", rot.origin);
    assert!(
        vec3::norm(vec3::sub(rot.axis, [0.0, 0.0, 1.0])) <= 1e-12,
        "P1 rotation axis {:?}",
        rot.axis
    );
    assert!((rot.angle - v.angle).abs() <= 1e-12, "P1 rotation angle {}", rot.angle);

    // P2: areas against the closed forms of the registration
    let n = v.n_theta as f64;
    let x = v.angle / n;
    let ann = |a: f64, b: f64| n * x.sin() * (b * b - a * a) / 2.0;
    let side = |r: f64, h: f64| n * 2.0 * r * (x / 2.0).sin() * h;
    let below = v.l_cyl - v.lift - v.t_head;
    let half_plane = (v.r_port - v.r_stem) * v.l_in
        + (v.r_cyl - v.r_stem) * v.lift
        + (v.r_cyl - v.r_valve) * v.t_head
        + (v.r_cyl - v.r_axis) * below;
    let expect = [
        ("inlet", ann(v.r_stem, v.r_port)),
        ("outlet", ann(v.r_axis, v.r_cyl)),
        ("seat", ann(v.r_port, v.r_valve)),
        ("stem", side(v.r_stem, v.l_in + v.lift)),
        ("axis", side(v.r_axis, below)),
        (
            "valve",
            ann(v.r_stem, v.r_valve) + side(v.r_valve, v.t_head) + ann(v.r_axis, v.r_valve),
        ),
        (
            "walls",
            ann(v.r_valve, v.r_cyl) + side(v.r_port, v.l_in) + side(v.r_cyl, v.l_cyl),
        ),
        ("theta_min", half_plane),
        ("theta_max", half_plane),
    ];
    for (name, e) in expect {
        let a = patch_area(&m, name);
        let r = rel(a, e);
        println!("P2 {name}: area {a:.15e}, closed form {e:.15e}, rel {r:.3e}");
        assert!(r <= 1e-10, "P2 {name}: relative error {r:e} > 1e-10");
    }
}

#[test]
fn r1_a_lift_outside_the_valid_range_is_refused_with_a_located_error() {
    for lift_mm in [0.0, -1.0, 145.0, 200.0, f64::NAN, f64::INFINITY] {
        match valve_axisym(&g(lift_mm)) {
            Ok(_) => panic!("R1 lift {lift_mm} mm was accepted"),
            Err(e) => {
                let s = e.to_string();
                println!("R1 lift {lift_mm} mm: {s}");
                for want in ["valve_axisym", "lift", "0 < lift", "0.145"] {
                    assert!(s.contains(want), "R1 lift {lift_mm} mm: message lacks '{want}': {s}");
                }
            }
        }
    }
    for lift_mm in [1e-6, 144.999] {
        valve_axisym(&g(lift_mm)).unwrap_or_else(|e| panic!("R1 lift {lift_mm} mm refused: {e}"));
    }
    // R2: the other inputs, each refusal naming its parameter
    let cases: [(ValveAxisym, &str); 5] = [
        (
            ValveAxisym {
                r_stem: 17.0 * MM,
                ..g(6.0)
            },
            "r_stem",
        ),
        (
            ValveAxisym {
                nr: [2, 6, 0, 10],
                ..g(6.0)
            },
            "nr",
        ),
        (ValveAxisym { angle: 0.0, ..g(6.0) }, "angle"),
        (ValveAxisym { angle: 7.0, ..g(6.0) }, "angle"),
        (ValveAxisym { n_theta: 0, ..g(6.0) }, "n_theta"),
    ];
    for (v, want) in cases {
        match valve_axisym(&v) {
            Ok(_) => panic!("R2 '{want}' case was accepted"),
            Err(e) => {
                let s = e.to_string();
                println!("R2 {want}: {s}");
                assert!(
                    s.contains("valve_axisym") && s.contains(want),
                    "R2 message lacks '{want}': {s}"
                );
            }
        }
    }
}

#[test]
fn c1_negative_control_the_curved_pappus_volume_misses_the_limit() {
    let v = g(6.0);
    let m = valve_axisym(&v).expect("valve mesh");
    let pappus = v.angle * q(&v);
    let d = rel(m.total_volume(), pappus);
    let x = v.angle / v.n_theta as f64;
    let predicted = 1.0 - x.sin() / x;
    println!("N1: relative difference to Pappus {d:.6e}, predicted {predicted:.6e}");
    assert!(d > 1e-10, "N1: the curved reference does not miss ({d:e})");
    assert!(rel(d, predicted) <= 1e-9, "N1: {d:e} against predicted {predicted:e}");
}
