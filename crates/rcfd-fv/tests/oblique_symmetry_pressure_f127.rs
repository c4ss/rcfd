//! ADR 1194 (F-127): a fixed-flux pressure condition on symmetry and slip planes whatever their normal, the opt-in
//! `pressure_bc_with(.., true)`. The meshes and flows are those of ADR 1193 (`wedge_diagnosis_f127.rs`) and ADR 1192
//! (`cavitation_venturi_sheet_f127.rs`), rebuilt here. The limits are those registered in ADR 1194 before any code.

use rcfd_fv::bc::{SlipLaw, SlipWall};
use rcfd_fv::pressure::{pressure_bc, pressure_bc_with, PressureBc};
use rcfd_fv::{Bc, FaceCoeffs, FixedValue, FvGeometry, Profile, ScalarField, Symmetry, VectorField};
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use std::f64::consts::PI;
use std::sync::Arc;

const R: f64 = 0.01;
const L: f64 = 0.1;
const NX: usize = 20;
const NR: usize = 8;
const NEUMANN: FaceCoeffs = FaceCoeffs {
    a: 1.0,
    b: 0.0,
    c: 0.0,
    d: 0.0,
};

#[derive(Clone, Copy)]
enum Mesh {
    /// Planar box `[0, L] x [0, R] x [0, 3.5e-4]`, every plane along an axis.
    Box,
    /// Wedge of angle `theta_deg`; `phi0_deg = None` is ADR 1192's centred wedge, `phi = (s_z - 1/2) theta`.
    Wedge {
        theta_deg: f64,
        phi0_deg: Option<f64>,
        f: f64,
    },
}

const W: Mesh = Mesh::Wedge {
    theta_deg: 2.0,
    phi0_deg: None,
    f: 0.01,
};
const QA: Mesh = Mesh::Wedge {
    theta_deg: 90.0,
    phi0_deg: Some(0.0),
    f: 0.01,
};
const QR: Mesh = Mesh::Wedge {
    theta_deg: 90.0,
    phi0_deg: Some(-45.0),
    f: 0.01,
};

fn geometry(m: Mesh) -> Arc<FvGeometry> {
    let g = [Grading::Uniform, Grading::Uniform, Grading::Uniform];
    let mesh = match m {
        Mesh::Box => box_mesh([NX, NR, 1], [L, R, 3.5e-4], g).unwrap(),
        Mesh::Wedge { theta_deg, phi0_deg, f } => {
            let theta = theta_deg * PI / 180.0;
            let b = box_mesh([NX, NR, 1], [L, 1.0, 1.0], g).unwrap();
            warp(&b, |p| {
                let r = R * (f + (1.0 - f) * p[1]);
                let phi = match phi0_deg {
                    None => (p[2] - 0.5) * theta,
                    Some(d) => d * PI / 180.0 + p[2] * theta,
                };
                [p[0], r * phi.cos(), r * phi.sin()]
            })
            .unwrap()
        }
    };
    Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap())
}

/// ADR 1193's uniform-flow conditions: inlet fixed, `ymin`, `ymax` symmetry, the side planes `side()`, `p_rgh` fixed on
/// `xmax` (and on the side planes with `p_sides`).
fn fields(g: &FvGeometry, side: impl Fn() -> Box<dyn Bc>, p_sides: bool) -> (VectorField, ScalarField) {
    // a cell field with all three components non-zero, so a face value with a normal part would show in F0
    let mut u = VectorField::from_fn("U", g, |c| [1.0 + 3.0 * c[0], 0.3 + 40.0 * c[1], -0.2 + 50.0 * c[2]]);
    u.set_bc(g, "xmin", Box::new(FixedValue(Profile::Uniform([1.0, 0.0, 0.0]))))
        .unwrap();
    for p in ["ymin", "ymax"] {
        u.set_bc(g, p, Box::new(Symmetry)).unwrap();
    }
    for p in ["zmin", "zmax"] {
        u.set_bc(g, p, side()).unwrap();
    }
    let mut p = ScalarField::uniform("p_rgh", g, 0.0);
    p.set_bc(g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    if p_sides {
        for s in ["zmin", "zmax"] {
            p.set_bc(g, s, Box::new(FixedValue::scalar(0.0))).unwrap();
        }
    }
    (u, p)
}

fn sym() -> Box<dyn Bc> {
    Box::new(Symmetry)
}

fn slip() -> Box<dyn Bc> {
    Box::new(SlipWall {
        law: SlipLaw::Navier(1e-3),
        wall_velocity: Profile::Uniform([0.0; 3]),
        stress: Profile::Uniform([0.0; 3]),
    })
}

/// Faces of `patch` that are not fixed-flux, and the number of faces.
fn not_fixed(g: &FvGeometry, pbc: &PressureBc, patch: &str) -> (usize, usize) {
    let faces = g.mesh.patch(patch).unwrap().faces();
    let n = faces.len();
    (faces.filter(|&f| !pbc.fixed_u[f - g.n_internal]).count(), n)
}

/// ADR 1192's venturi mesh and conditions (6900 cells; `ymin`, `zmin`, `zmax` symmetry, `ymax` no-slip).
mod venturi {
    use super::*;

    const D_PIPE: f64 = 0.05;
    const D_THROAT: f64 = 0.0166;
    const X_IN: f64 = -0.075;
    const LX: f64 = 0.345;
    const NX: usize = 345;
    const NR: usize = 20;
    const THETA: f64 = 2.0 * PI / 180.0;
    const F_AXIS: f64 = 0.01;
    pub const U0: f64 = 14.0;
    pub const RHO_L: f64 = 1000.0;
    pub const P_SAT: f64 = 2339.0;

    fn radius(x: f64) -> f64 {
        let (rp, rt) = (D_PIPE / 2.0, D_THROAT / 2.0);
        let lc = (rp - rt) / (18.0f64.to_radians()).tan();
        let ld = (rp - rt) / (8.0f64.to_radians()).tan();
        if x <= -lc || x >= ld {
            rp
        } else if x <= 0.0 {
            rt + (rp - rt) * (-x / lc)
        } else {
            rt + (rp - rt) * (x / ld)
        }
    }

    pub fn geometry() -> Arc<FvGeometry> {
        let g = [Grading::Uniform, Grading::Uniform, Grading::Uniform];
        let m = box_mesh([NX, NR, 1], [LX, 1.0, 1.0], g).unwrap();
        let m = warp(&m, |p| {
            let x = X_IN + p[0];
            let r = radius(x) * (F_AXIS + (1.0 - F_AXIS) * p[1]);
            let phi = (p[2] - 0.5) * THETA;
            [x, r * phi.cos(), r * phi.sin()]
        })
        .unwrap();
        Arc::new(FvGeometry::new(Arc::new(m)).unwrap())
    }

    pub fn fields(geom: &FvGeometry, sigma: f64) -> (VectorField, ScalarField) {
        let p_out = P_SAT + sigma * 0.5 * RHO_L * U0 * U0;
        let u_in = U0 * (D_THROAT / D_PIPE).powi(2);
        let mut u = VectorField::from_fn("U", geom, |_| [u_in, 0.0, 0.0]);
        u.set_bc(geom, "xmin", Box::new(FixedValue(Profile::Uniform([u_in, 0.0, 0.0]))))
            .unwrap();
        u.set_bc(geom, "ymax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        for p in ["ymin", "zmin", "zmax"] {
            u.set_bc(geom, p, Box::new(Symmetry)).unwrap();
        }
        let mut p_rgh = ScalarField::uniform("p_rgh", geom, p_out);
        p_rgh.set_bc(geom, "xmax", Box::new(FixedValue::scalar(p_out))).unwrap();
        (u, p_rgh)
    }
}

// ---------------------------------------------------------------- K0, K1, K2: the classification

#[test]
fn k0_option_off_reproduces_adr_1193_k() {
    let mut got = Vec::new();
    for (name, m) in [("W", W), ("Qa", QA), ("Qr", QR)] {
        let g = geometry(m);
        let (u, p) = fields(&g, sym, false);
        let pbc = pressure_bc_with(&g, &u, &p, false);
        let (a, n) = not_fixed(&g, &pbc, "zmin");
        let (b, _) = not_fixed(&g, &pbc, "zmax");
        println!("K0 {name}: side-plane faces not fixed-flux {} of {}", a + b, 2 * n);
        got.push(a + b);
    }
    let g = venturi::geometry();
    let (u, p) = venturi::fields(&g, 0.40);
    let pbc = pressure_bc_with(&g, &u, &p, false);
    for p in ["ymin", "zmin", "zmax"] {
        let (a, n) = not_fixed(&g, &pbc, p);
        println!("K0 venturi {p}: faces not fixed-flux {a} of {n}");
        got.push(a);
    }
    println!("K0 limit: equal to ADR 1193's K [320, 0, 320, 171, 6900, 6900]");
    assert_eq!(got, vec![320, 0, 320, 171, 6900, 6900], "K0");
}

#[test]
fn k1_option_makes_every_symmetry_and_slip_face_fixed_flux() {
    let mut worst = 0;
    let mut coeffs_ok = true;
    let mut check = |tag: &str, g: &FvGeometry, pbc: &PressureBc, patches: &[&str]| {
        for p in patches {
            let (a, n) = not_fixed(g, pbc, p);
            let exact = g
                .mesh
                .patch(p)
                .unwrap()
                .faces()
                .all(|f| pbc.coeffs[f - g.n_internal] == NEUMANN);
            println!("K1 {tag} {p}: faces not fixed-flux {a} of {n}; coefficients (1, 0, 0, 0): {exact}");
            worst = worst.max(a);
            coeffs_ok &= exact;
        }
    };
    let lateral = ["ymin", "ymax", "zmin", "zmax"];
    for (name, m) in [("W", W), ("Qa", QA), ("Qr", QR)] {
        let g = geometry(m);
        let (u, p) = fields(&g, sym, false);
        check(name, &g, &pressure_bc_with(&g, &u, &p, true), &lateral);
    }
    let g = geometry(QR);
    let (u, p) = fields(&g, slip, false);
    check(
        "Qr slip sides",
        &g,
        &pressure_bc_with(&g, &u, &p, true),
        &["zmin", "zmax"],
    );
    let g = venturi::geometry();
    let (u, p) = venturi::fields(&g, 0.40);
    check(
        "venturi",
        &g,
        &pressure_bc_with(&g, &u, &p, true),
        &["ymin", "zmin", "zmax"],
    );
    println!("K1 limit: 0 faces not fixed-flux, coefficients exactly (1, 0, 0, 0)");
    assert!(worst == 0 && coeffs_ok, "K1 {worst} {coeffs_ok}");
}

#[test]
fn k2_option_overrides_a_fixed_pressure_like_the_axis_aligned_branch() {
    let side_coeffs = |m: Mesh, on: bool| {
        let g = geometry(m);
        let (u, p) = fields(&g, sym, true);
        let pbc = pressure_bc_with(&g, &u, &p, on);
        ["zmin", "zmax"]
            .iter()
            .flat_map(|s| g.mesh.patch(s).unwrap().faces())
            .all(|f| pbc.coeffs[f - g.n_internal] == NEUMANN && pbc.fixed_u[f - g.n_internal])
    };
    let (qa_off, qr_on, qr_off) = (side_coeffs(QA, false), side_coeffs(QR, true), side_coeffs(QR, false));
    println!(
        "K2 p_rgh fixed on the side planes: Qa option off (control) Neumann and fixed-flux {qa_off}; Qr option on {qr_on}; Qr option off {qr_off} (reported)"
    );
    assert!(qa_off && qr_on, "K2 {qa_off} {qr_on}");
}

// ---------------------------------------------------------------- F0: the flux of the fixed branch

#[test]
fn f0_symmetry_face_flux_vanishes() {
    let mut worst: f64 = 0.0;
    for (name, m) in [("W", W), ("Qr", QR)] {
        let g = geometry(m);
        let (u, p) = fields(&g, sym, false);
        let pbc = pressure_bc_with(&g, &u, &p, true);
        let ub = u.boundary_values(&g);
        let sf = g.mesh.face_area_vectors();
        let own = g.mesh.owner();
        let norm = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        let mut e: f64 = 0.0;
        for p in ["ymin", "ymax", "zmin", "zmax"] {
            for f in g.mesh.patch(p).unwrap().faces() {
                let i = f - g.n_internal;
                assert!(pbc.fixed_u[i]);
                let flux = (0..3).map(|k| ub[i][k] * sf[f][k]).sum::<f64>();
                let x = flux.abs() / (norm(u.values[own[f]]) * norm(sf[f]));
                e = if x.is_finite() { e.max(x) } else { f64::INFINITY };
            }
        }
        println!("F0 {name}: max |u_b . S| / (|u_P| |S|) over the symmetry faces {e:.3e} (limit <= 1e-12)");
        worst = worst.max(e);
    }
    assert!(worst <= 1e-12, "F0 {worst:e}");
}

// ---------------------------------------------------------------- D0a: the defaults on an axis-aligned case

#[test]
fn d0a_axis_aligned_box_pressure_conditions_bit_equal() {
    let g = geometry(Mesh::Box);
    let (u, p) = fields(&g, sym, false);
    let (a, b) = (pressure_bc(&g, &u, &p), pressure_bc_with(&g, &u, &p, true));
    let bits = |c: &FaceCoeffs| [c.a, c.b, c.c, c.d].map(f64::to_bits);
    let same = a.fixed_u == b.fixed_u
        && a.coupled == b.coupled
        && a.coeffs.len() == b.coeffs.len()
        && a.coeffs.iter().zip(&b.coeffs).all(|(x, y)| bits(x) == bits(y));
    let fixed = a.fixed_u.iter().filter(|&&x| x).count();
    println!(
        "D0a box B: option on against pressure_bc bit-equal {same} ({fixed} of {} boundary faces fixed-flux)",
        a.fixed_u.len()
    );
    assert!(same, "D0a");
}
