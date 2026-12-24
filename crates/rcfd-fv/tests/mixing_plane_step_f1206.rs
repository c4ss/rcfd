//! F-1206 (ADR 1483), checks A1 and A2: the force of the step between two polygons of 24 and 20 sides
//! (`MixingPlane::step_force`) against the isentropic flow through the area change. Limits as registered.

use rcfd_core::vec3;
use rcfd_fv::mixing_plane::{GasFace, GasPassedState, MixingPlane, ReceiverFace};
use rcfd_mesh::gen::{annulus_3d, Grading};

const G: f64 = 1.4;
const RHO: f64 = 1.2;
const U: f64 = 120.0;
const P: f64 = 1e5;

/// The faces of one end of an annulus 0.5 to 1 with `n` sides and 4 layers, with their area along +z.
fn ring(n: usize) -> Vec<ReceiverFace> {
    let m = annulus_3d(n, 4, 2, 0.5, 1.0, 0.4, 0.0, Grading::Uniform).unwrap();
    m.patch("zmax")
        .unwrap()
        .faces()
        .map(|f| ReceiverFace {
            s: m.face_area_vectors()[f],
            x: m.face_centres()[f],
        })
        .collect()
}

fn area(faces: &[ReceiverFace]) -> f64 {
    faces.iter().map(|f| vec3::norm(f.s)).sum()
}

/// `(p, u, rho)` of the isentropic flow after the area ratio `a` (subsonic), by Newton steps on the mass flux.
fn isentropic(a: f64) -> [f64; 3] {
    let h0 = G / (G - 1.0) * P / RHO + 0.5 * U * U;
    let mut u = U;
    for _ in 0..50 {
        // rho/RHO = (h/h_in)^(1/(G-1)); residual of rho u a = RHO U
        let (h, hi) = (h0 - 0.5 * u * u, h0 - 0.5 * U * U);
        let r = (h / hi).powf(1.0 / (G - 1.0));
        let f = r * u * a - U;
        let df = a * r * (1.0 - u * u / ((G - 1.0) * h));
        u -= f / df;
    }
    let ratio = (h0 - 0.5 * u * u) / (h0 - 0.5 * U * U);
    [
        P * ratio.powf(G / (G - 1.0)),
        u,
        RHO * ratio.powf(1.0 / (G - 1.0)),
    ]
}

/// Largest relative error of `(p, u, rho)` over the faces.
fn errors(q: &[GasPassedState], exact: [f64; 3]) -> [f64; 3] {
    let mut e = [0.0f64; 3];
    for x in q {
        for (k, v) in [x.p, vec3::norm(x.u), x.rho].into_iter().enumerate() {
            e[k] = e[k].max((v - exact[k]).abs() / exact[k]);
        }
    }
    e
}

#[test]
fn a_the_step_between_two_polygons_is_isentropic_flow() {
    let (up, dn) = (ring(24), ring(20));
    let plane = MixingPlane::uniform([0.0; 3], [0.0, 0.0, 1.0], 0.5 * 0.98, 1.0, 1).unwrap();
    let donor: Vec<GasFace> = up
        .iter()
        .map(|f| GasFace {
            s: f.s,
            x: f.x,
            u: [0.0, 0.0, U],
            rho: RHO,
            p: P,
        })
        .collect();
    let bands = plane.average_gas(&donor, G).unwrap();
    let exact = isentropic(area(&dn) / area(&up));
    let with = plane.step_force(&bands, &up, &dn, G).unwrap();
    let a1 = errors(&plane.pass_gas(&with, &dn, G).unwrap(), exact);
    let a2 = errors(&plane.pass_gas(&bands, &dn, G).unwrap(), exact);
    println!("area ratio {:.6}, isentropic {exact:?}", area(&dn) / area(&up));
    println!("A1 relative errors of p, u, rho {a1:?} (limit 1e-3)");
    println!("A2 without step_force: p {:.4e} (limit at least 3e-3)", a2[0]);
    assert!(a1.iter().all(|e| *e <= 1e-3), "A1");
    assert!(a2[0] >= 3e-3, "A2");
}
