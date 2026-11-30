//! F-654 (ADR 0909): the no-Coriolis control of the free thin ring of shells on a limit derived before its run. The set-up of
//! NC1 of ADR 0569 (`sa_ring_whirl_shells.rs`): the coarse band sector of Shell4 or Shell3, set S, the Coriolis matrix off,
//! `Omega_3`, harmonics 2 and 3; the split of the pair is rounding alone. Rows NQ (the reduced unknowns, D3), NW (the largest
//! frequency at most `omega_bar`, D2), NA (the split within the rounding bound of the dense solver, D4) and NR (the split
//! negligible beside the closed-form Coriolis split, D1).

use rcfd_fem::model::CyclicOptions;
use rcfd_fem::rotating::{RotatingOptions, RotatingSector};
use rcfd_fem::{BlockProperty, Constraint, ElementKind, Material, SolidMesh, SolidModel};
use std::f64::consts::PI;

type Vec3 = [f64; 3];

const E: f64 = 2.0e11;
const RHO: f64 = 7850.0;
const R: f64 = 0.1;
const T: f64 = 5e-4;
const L: f64 = 5e-3;
const N: usize = 32;
const ORIGIN: Vec3 = [0.3, -0.2, 0.5];
/// The coarse mesh of ADR 0569 D2: (columns per sector, rows across the width).
const COARSE: (usize, usize) = (4, 1);
const HARMONICS: [usize; 2] = [2, 3];
/// NQ: the reduced unknowns of a pair on the coarse sector (ADR 0909 D3).
const UNKNOWNS: usize = 96;
/// NW: `omega_bar`, the bound of the largest frequency, rad/s (ADR 0909 D2).
const OMEGA_BAR: f64 = 2.4e7;
/// NA: the bound of `abs(s_0)` per harmonic (ADR 0909 D4).
const NA_LIMIT: [f64; 2] = [1.2e-8, 3.7e-9];
/// NR: `1e-4 s_c` per harmonic, `s_c` the closed-form relative Coriolis split (ADR 0909 D1).
const NR_LIMIT: [f64; 2] = [1.44e-4, 2.4e-5];

fn axis() -> Vec3 {
    [1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0]
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

/// `Omega_3 = omega_1 / 2`, `omega_1` the root of the extensible ring at rest for `n = 2` (ADR 0569 D3, D4), as in
/// `sa_ring_whirl_shells.rs`.
fn omega_3() -> f64 {
    let (ea, ei, m) = (E * T, E * T * T * T / 12.0, RHO * T);
    let n = 2.0f64;
    let det = |w: f64| {
        let alpha = ea / (R * R);
        let b = ei * n * n / R.powi(4);
        let sm = m * w * w;
        let (b11, b12, b22) = (b * n * n - sm, b * n, b - sm);
        b11 * b22 - b12 * b12 + alpha * (b22 - 2.0 * n * b12 + n * n * b11)
    };
    let n2 = n * n;
    let guess = (ei * n2 * (n2 - 1.0) * (n2 - 1.0) / (m * R.powi(4) * (n2 + 1.0))).sqrt();
    let (mut lo, mut hi) = (0.9 * guess, 1.1 * guess);
    let mut flo = det(lo);
    assert!(flo * det(hi) < 0.0, "the bracket of {guess} holds no sign change");
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        let fm = det(mid);
        if (fm > 0.0) == (flo > 0.0) {
            lo = mid;
            flo = fm;
        } else {
            hi = mid;
        }
    }
    0.5 * (0.5 * (lo + hi))
}

/// The coarse sector of ADR 0569 D2: Shell4 or each quad cut into two Shell3.
fn sector(kind: ElementKind) -> SolidModel {
    let (nc, na) = COARSE;
    let n = axis();
    let l5 = 5.0f64.sqrt();
    let ea = [2.0 / l5, -1.0 / l5, 0.0];
    let eb = cross(n, ea);
    let id = |i: usize, a: usize| a * (nc + 1) + i;
    let mut nodes = Vec::new();
    for a in 0..=na {
        for i in 0..=nc {
            let phi = 2.0 * PI * i as f64 / (N * nc) as f64;
            let (sp, cp) = phi.sin_cos();
            let z = a as f64 * L / na as f64;
            nodes.push([0, 1, 2].map(|k| ORIGIN[k] + R * (cp * ea[k] + sp * eb[k]) + z * n[k]));
        }
    }
    let mut conn = Vec::new();
    for a in 0..na {
        for i in 0..nc {
            let q = [id(i, a), id(i + 1, a), id(i + 1, a + 1), id(i, a + 1)];
            match kind {
                ElementKind::Shell4 => conn.extend(q),
                _ => conn.extend([q[0], q[1], q[2], q[0], q[2], q[3]]),
            }
        }
    }
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(kind, conn).unwrap();
    mesh.set_block_property(0, BlockProperty::shell(T).unwrap()).unwrap();
    let ne = mesh.blocks()[0].len();
    mesh.add_element_set("all", (0..ne).collect()).unwrap();
    mesh.add_node_set("low", (0..=na).map(|a| id(0, a)).collect()).unwrap();
    mesh.add_node_set("high", (0..=na).map(|a| id(nc, a)).collect())
        .unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(E, 0.0, RHO, 0.0).unwrap())
        .unwrap();
    m.add_constraint(Constraint::cyclic_with(
        "low",
        "high",
        axis(),
        ORIGIN,
        N,
        CyclicOptions::new().shells(true),
    ))
    .unwrap();
    m
}

#[test]
fn nc2_no_split_without_coriolis_derived_limit() {
    let w = omega_3();
    println!("Omega_3 = {w:.9} rad/s");
    let mut fails = Vec::new();
    let mut row = |name: String, ok: bool, detail: String| {
        println!("{name}: {detail} {}", met(ok));
        if !ok {
            fails.push(format!("{name}: {detail}"));
        }
    };
    for (kind, tag) in [(ElementKind::Shell4, '4'), (ElementKind::Shell3, '3')] {
        let m = sector(kind);
        let options = RotatingOptions::new(2).coriolis(false).stress_stiffening(false);
        let s = RotatingSector::new(&m, &options).unwrap();
        for (ki, k) in HARMONICS.into_iter().enumerate() {
            let r = s.whirl_modes(k, w).unwrap();
            let res = r
                .modes()
                .unwrap_or_else(|| panic!("set-up failure: loss of stiffness at harmonic {k}, {w} rad/s"));
            let (lo, hi) = (res.modes[0].omega, res.modes[1].omega);
            println!("{tag} k={k}: omega_lo {lo:.9}, omega_hi {hi:.9}");
            row(
                format!("NQ{tag} k={k}"),
                res.unknowns == UNKNOWNS,
                format!("{} (limit == {UNKNOWNS})", res.unknowns),
            );
            let wmax = res.frequencies_all.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            row(
                format!("NW{tag} k={k}"),
                wmax <= OMEGA_BAR,
                format!("{wmax:.6e} (limit <= {OMEGA_BAR:.4e})"),
            );
            let split = (hi / lo - 1.0).abs();
            row(
                format!("NA{tag} k={k}"),
                split <= NA_LIMIT[ki],
                format!("{split:.4e} (limit <= {:.4e})", NA_LIMIT[ki]),
            );
            row(
                format!("NR{tag} k={k}"),
                split <= NR_LIMIT[ki],
                format!("{split:.4e} (limit <= {:.4e})", NR_LIMIT[ki]),
            );
        }
    }
    assert!(fails.is_empty(), "missed: {fails:#?}");
}
