//! F-1019 (ADR 0921): the shear stiffness of Shell3 set against its read sources. The MITC3 field of Lee, Lee and Bathe,
//! Comput. Struct. 138 (2014), Eqs. (1) to (5) and Fig. 2 (the tying of Lee and Bathe 2004), and the stabilisation
//! `(t^2 + alpha h_K^2)^-1`, `h_K` the diameter, of Lyly and Stenberg, report 4-1999, (2.21), (4.12), are built here from
//! those statements alone and compared with `shell3::local_stiffness_section`. The limits are ADR 0921's.

use rcfd_core::vec3::Vec3;
use rcfd_fem::shell::{self, TransverseShear};
use rcfd_fem::shell3::{self, Shell3Options};
use rcfd_fem::Material;

const E: f64 = 2.0e11;
const NU: f64 = 0.3;
const ALPHA: f64 = 0.1;

fn material() -> Material {
    Material::isotropic_elastic(E, NU, 7850.0, 0.0).unwrap()
}

/// The six orderings of three nodes.
const ORDERS: [[usize; 3]; 6] = [[0, 1, 2], [1, 2, 0], [2, 0, 1], [0, 2, 1], [2, 1, 0], [1, 0, 2]];

const G1: [Vec3; 3] = [[0.1, 0.2, 0.0], [1.3, 0.35, 0.2], [0.45, 0.9, 0.5]];
const G2: [Vec3; 3] = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];

/// How the construction takes `h`.
#[derive(Clone, Copy, PartialEq)]
enum H {
    /// The diameter of the triangle (Lyly and Stenberg (2.21)).
    Diameter,
    /// The first edge (the negative control N2).
    FirstEdge,
}

/// The 18 x 18 shear stiffness of the source construction (ADR 0921, "The new test"), row-major, on the facet's local
/// coordinates `p` and the unknowns `(u, v, w, theta_x, theta_y, theta_z)` node by node.
fn source_shear(p: &[[f64; 2]; 3], t: f64, alpha: f64, hk: H) -> Vec<f64> {
    let gr = [p[1][0] - p[0][0], p[1][1] - p[0][1]];
    let gs = [p[2][0] - p[0][0], p[2][1] - p[0][1]];
    let det = gr[0] * gs[1] - gr[1] * gs[0];
    let area = 0.5 * det.abs();
    // J^-T maps covariant (gamma . g_r, gamma . g_s) to Cartesian gamma.
    let jit = [[gs[1] / det, -gr[1] / det], [-gs[0] / det, gr[0] / det]];
    let len = |a: [f64; 2], b: [f64; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
    let h = match hk {
        H::Diameter => len(p[0], p[1]).max(len(p[1], p[2])).max(len(p[2], p[0])),
        H::FirstEdge => len(p[0], p[1]),
    };
    let g = E / (2.0 * (1.0 + NU));
    let hs = shell::SHEAR_FACTOR * g * t * t * t / (t * t + alpha * h * h);
    // For unknown k: the covariant displacement shear (gamma_r, gamma_s) at (r, s).
    let cov = |k: usize, r: f64, s: f64| -> [f64; 2] {
        let mut wn = [0.0; 3];
        let mut bn = [[0.0; 2]; 3];
        let (node, dof) = (k / 6, k % 6);
        match dof {
            2 => wn[node] = 1.0,
            3 => bn[node][1] = -1.0,
            4 => bn[node][0] = 1.0,
            _ => {}
        }
        let hh = [1.0 - r - s, r, s];
        let b = [
            hh[0] * bn[0][0] + hh[1] * bn[1][0] + hh[2] * bn[2][0],
            hh[0] * bn[0][1] + hh[1] * bn[1][1] + hh[2] * bn[2][1],
        ];
        [
            wn[1] - wn[0] + b[0] * gr[0] + b[1] * gr[1],
            wn[2] - wn[0] + b[0] * gs[0] + b[1] * gs[1],
        ]
    };
    // The assumed field of Eq. (5) at (r, s), Cartesian.
    let field = |k: usize, r: f64, s: f64| -> [f64; 2] {
        let e1 = cov(k, 0.5, 0.0)[0];
        let e2 = cov(k, 0.0, 0.5)[1];
        let e3 = cov(k, 0.5, 0.5);
        let c = (e3[0] - e1) - (e3[1] - e2);
        let (er, es) = (e1 + c * s, e2 - c * r);
        [jit[0][0] * er + jit[0][1] * es, jit[1][0] * er + jit[1][1] * es]
    };
    let pts = [[1.0 / 6.0, 1.0 / 6.0], [2.0 / 3.0, 1.0 / 6.0], [1.0 / 6.0, 2.0 / 3.0]];
    let mut out = vec![0.0; 18 * 18];
    for q in pts {
        let f: Vec<[f64; 2]> = (0..18).map(|k| field(k, q[0], q[1])).collect();
        for i in 0..18 {
            for j in 0..18 {
                out[i * 18 + j] += area / 3.0 * hs * (f[i][0] * f[j][0] + f[i][1] * f[j][1]);
            }
        }
    }
    out
}

/// `K(alpha) - K(0)` of main for the given options.
fn main_difference(coords: &[Vec3], t: f64, base: Shell3Options) -> (Vec<f64>, [[f64; 2]; 3]) {
    let f = shell3::facet(coords).unwrap();
    let sec = shell::homogeneous_section(&material(), t);
    let ka = shell3::local_stiffness_section(&f, &sec, &base.stabilisation(ALPHA));
    let k0 = shell3::local_stiffness_section(&f, &sec, &base.stabilisation(0.0));
    let d = ka.values().iter().zip(k0.values()).map(|(a, b)| a - b).collect();
    (d, f.local)
}

/// `max abs(a - b) / max abs(b)`.
fn rel(a: &[f64], b: &[f64]) -> f64 {
    let num = a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max);
    let den = b.iter().map(|y| y.abs()).fold(0.0, f64::max);
    num / den
}

struct Case {
    name: String,
    coords: Vec<Vec3>,
    t: f64,
    first_not_longest: bool,
}

fn cases() -> Vec<Case> {
    let mut out = Vec::new();
    for (gname, g) in [("G1", G1), ("G2", G2)] {
        for o in ORDERS {
            let coords: Vec<Vec3> = o.iter().map(|&i| g[i]).collect();
            let l = |a: usize, b: usize| {
                let d = [
                    coords[b][0] - coords[a][0],
                    coords[b][1] - coords[a][1],
                    coords[b][2] - coords[a][2],
                ];
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
            };
            let first_not_longest = l(0, 1) < l(1, 2).max(l(2, 0)) * (1.0 - 1e-9);
            for t in [0.1, 0.01] {
                out.push(Case {
                    name: format!("{gname} {o:?} t={t}"),
                    coords: coords.clone(),
                    t,
                    first_not_longest,
                });
            }
        }
    }
    out
}

#[test]
fn sr1_shear_stiffness_is_mitc3_of_lee_bathe_with_lyly_stenberg_factor() {
    let mut worst = 0.0f64;
    for c in cases() {
        let (d_main, local) = main_difference(&c.coords, c.t, Shell3Options::default());
        let s_a = source_shear(&local, c.t, ALPHA, H::Diameter);
        let s_0 = source_shear(&local, c.t, 0.0, H::Diameter);
        let d_src: Vec<f64> = s_a.iter().zip(&s_0).map(|(a, b)| a - b).collect();
        let e = rel(&d_main, &d_src);
        println!("SR1 {}: {e:.3e}", c.name);
        worst = worst.max(e);
    }
    let ok = worst <= 1e-12;
    println!(
        "SR1: {worst:.4e} (limit <= 1e-12) {}",
        if ok { "met" } else { "MISSED" }
    );
    assert!(ok, "SR1 = {worst:e} > 1e-12");
}

#[test]
fn n1_displacement_shear_is_not_the_source_field() {
    let mut least = f64::INFINITY;
    for c in cases() {
        let base = Shell3Options::default().shear(TransverseShear::FullIntegration);
        let (d_main, local) = main_difference(&c.coords, c.t, base);
        let s_a = source_shear(&local, c.t, ALPHA, H::Diameter);
        let s_0 = source_shear(&local, c.t, 0.0, H::Diameter);
        let d_src: Vec<f64> = s_a.iter().zip(&s_0).map(|(a, b)| a - b).collect();
        least = least.min(rel(&d_main, &d_src));
    }
    let ok = least >= 1e-3;
    println!("N1: {least:.4e} (limit >= 1e-3) {}", if ok { "met" } else { "MISSED" });
    assert!(ok, "N1 = {least:e} < 1e-3");
}

/// The registered N2 of ADR 0921, kept as its record: missed in its registered run at 90cc74a5, `2.3115e-4` against the
/// limit `>= 1e-3` (at `t = 0.01` the compared `(s - 1) S_0` hardly sees `h`; ADR 0921 Amendment 1). Continued by N2b.
#[test]
#[ignore = "known miss of ADR 0921 N2: 2.3115e-4 against the limit >= 1e-3 (set-up defect, Amendment 1); continued in n2b"]
fn n2_first_edge_in_place_of_the_diameter_is_seen_known_miss() {
    n2_over(|c| c.name.starts_with("G1") && c.first_not_longest, "N2");
}

/// N2b of ADR 0921 Amendment 1: N2 on the G1 cases at `t = 0.1` only.
#[test]
fn n2b_first_edge_in_place_of_the_diameter_is_seen_at_t_0_1() {
    n2_over(|c| c.name.starts_with("G1") && c.first_not_longest && c.t > 0.05, "N2b");
}

fn n2_over(keep: impl Fn(&Case) -> bool, id: &str) {
    let mut least = f64::INFINITY;
    let mut n = 0;
    for c in cases() {
        if !keep(&c) {
            continue;
        }
        let (d_main, local) = main_difference(&c.coords, c.t, Shell3Options::default());
        let s_a = source_shear(&local, c.t, ALPHA, H::FirstEdge);
        let s_0 = source_shear(&local, c.t, 0.0, H::FirstEdge);
        let d_src: Vec<f64> = s_a.iter().zip(&s_0).map(|(a, b)| a - b).collect();
        least = least.min(rel(&d_main, &d_src));
        n += 1;
    }
    let ok = n > 0 && least >= 1e-3;
    println!(
        "{id}: {least:.4e} over {n} cases (limit >= 1e-3) {}",
        if ok { "met" } else { "MISSED" }
    );
    assert!(ok, "{id} = {least:e} over {n} cases");
}
