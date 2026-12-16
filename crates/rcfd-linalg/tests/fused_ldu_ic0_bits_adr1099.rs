//! ADR 1099, F-1132: the owner-run LDU product (`FusedLdu`) and IC0 sweeps with 32-bit indices give the bits of the
//! kernels of before (K5), and the comparison can see a change of the face order (N1).

use rcfd_linalg::{cg, FusedLdu, Ic0, LduAddressing, LduMatrix, LinearOperator, Preconditioner, SolveControl};
use std::sync::Arc;

/// A fixed linear congruential sequence in `[-1, 1)`.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 52) as f64) - 1.0
    }
    fn vec(&mut self, n: usize) -> Vec<f64> {
        (0..n).map(|_| self.next()).collect()
    }
}

/// The faces of an `nx x ny x nz` grid of cells, owner first.
fn grid_faces(nx: usize, ny: usize, nz: usize) -> Vec<(usize, usize)> {
    let mut f = Vec::new();
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                let c = i + nx * (j + ny * k);
                if i + 1 < nx {
                    f.push((c, c + 1));
                }
                if j + 1 < ny {
                    f.push((c, c + nx));
                }
                if k + 1 < nz {
                    f.push((c, c + nx * ny));
                }
            }
        }
    }
    f
}

fn addressing(n: usize, faces: &[(usize, usize)]) -> Arc<LduAddressing> {
    Arc::new(LduAddressing {
        n,
        lower: faces.iter().map(|f| f.0).collect(),
        upper: faces.iter().map(|f| f.1).collect(),
    })
}

/// M1 to M5 of ADR 1099.
fn addressings() -> Vec<(&'static str, Arc<LduAddressing>)> {
    let mut out = vec![
        ("M1", addressing(1, &[])),
        ("M2", addressing(7, &grid_faces(7, 1, 1))),
        ("M3", addressing(1200, &grid_faces(40, 30, 1))),
    ];
    // M4: a 12 x 10 x 9 grid renumbered by a fixed permutation, faces sorted by owner then neighbour
    let n = 12 * 10 * 9;
    let p = |c: usize| (c * 7919) % n;
    let mut f4: Vec<(usize, usize)> = grid_faces(12, 10, 9)
        .into_iter()
        .map(|(a, b)| (p(a).min(p(b)), p(a).max(p(b))))
        .collect();
    f4.sort_unstable();
    out.push(("M4", addressing(n, &f4)));
    // M5: the faces of M4 in a fixed shuffled order
    let mut g = Lcg(99);
    let mut f5 = f4.clone();
    for i in (1..f5.len()).rev() {
        let j = (((g.next() + 1.0) * 0.5) * (i + 1) as f64) as usize % (i + 1);
        f5.swap(i, j);
    }
    out.push(("M5", addressing(n, &f5)));
    out
}

/// A symmetric matrix with a diagonal larger than its row's absolute off-diagonal sum, or a non-symmetric one.
fn matrix(addr: &Arc<LduAddressing>, symmetric: bool, seed: u64) -> LduMatrix {
    let mut g = Lcg(seed);
    let mut m = LduMatrix::zeros(addr.clone());
    m.upper = g.vec(addr.lower.len());
    m.lower = if symmetric {
        m.upper.clone()
    } else {
        g.vec(addr.lower.len())
    };
    let s = m.off_diag_abs_sum();
    m.diag = s.iter().map(|v| v + 1.5 + g.next()).collect();
    m
}

/// `Ic0` as it was at 2b3dff120 (before ADR 1099).
struct BaseIc0 {
    r_d: Vec<f64>,
    lower: Vec<usize>,
    upper: Vec<usize>,
    fwd: Vec<f64>,
    bwd: Vec<f64>,
}

impl BaseIc0 {
    fn new(m: &LduMatrix) -> Self {
        let mut r_d = m.diag.clone();
        for f in 0..m.upper.len() {
            let (l, u) = (m.addr.lower[f], m.addr.upper[f]);
            r_d[u] -= m.upper[f] * m.upper[f] / r_d[l];
        }
        for d in r_d.iter_mut() {
            *d = 1.0 / *d;
        }
        let fwd = (0..m.upper.len()).map(|f| r_d[m.addr.upper[f]] * m.upper[f]).collect();
        let bwd = (0..m.upper.len()).map(|f| r_d[m.addr.lower[f]] * m.upper[f]).collect();
        BaseIc0 {
            r_d,
            lower: m.addr.lower.clone(),
            upper: m.addr.upper.clone(),
            fwd,
            bwd,
        }
    }
    /// The forward sweep alone, in the given face order (N1).
    fn forward(&self, r: &[f64], z: &mut [f64], order: impl Iterator<Item = usize>) {
        for i in 0..z.len() {
            z[i] = self.r_d[i] * r[i];
        }
        for f in order {
            let (l, u) = (self.lower[f], self.upper[f]);
            z[u] -= self.fwd[f] * z[l];
        }
    }
}

impl Preconditioner for BaseIc0 {
    fn apply(&self, r: &[f64], z: &mut [f64]) {
        for i in 0..z.len() {
            z[i] = self.r_d[i] * r[i];
        }
        for f in 0..self.fwd.len() {
            let (l, u) = (self.lower[f], self.upper[f]);
            z[u] -= self.fwd[f] * z[l];
        }
        for f in (0..self.bwd.len()).rev() {
            let (l, u) = (self.lower[f], self.upper[f]);
            z[l] -= self.bwd[f] * z[u];
        }
    }
}

/// The LDU product of before, in the given face order (N1).
fn base_matvec(m: &LduMatrix, x: &[f64], y: &mut [f64], order: impl Iterator<Item = usize>) {
    for (yi, (d, xi)) in y.iter_mut().zip(m.diag.iter().zip(x)) {
        *yi = d * xi;
    }
    for f in order {
        let (l, u) = (m.addr.lower[f], m.addr.upper[f]);
        y[l] += m.upper[f] * x[u];
        y[u] += m.lower[f] * x[l];
    }
}

fn differing(a: &[f64], b: &[f64]) -> usize {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits()).count()
}

#[test]
fn fused_ldu_matches_ldu_matvec_bits() {
    let mut total = 0;
    for (name, addr) in addressings() {
        for (seed, symmetric) in [(1, true), (2, false), (3, false)] {
            let m = matrix(&addr, symmetric, seed);
            let x = Lcg(seed + 10).vec(addr.n);
            let (mut y1, mut y2, mut y3) = (vec![0.0; addr.n], vec![0.0; addr.n], vec![0.0; addr.n]);
            m.matvec(&x, &mut y1);
            let f = FusedLdu::new(&m);
            f.matvec(&x, &mut y2);
            f.apply(&x, &mut y3);
            let d = differing(&y1, &y2) + differing(&y1, &y3);
            println!("K5 matvec {name} seed {seed}: {d} differing of {}", 2 * addr.n);
            total += d;
        }
    }
    assert_eq!(total, 0, "K5: FusedLdu differs from LduMatrix::matvec");
}

#[test]
fn ic0_matches_base_sweeps_bits() {
    let mut total = 0;
    for (name, addr) in addressings() {
        let m = matrix(&addr, true, 4);
        let r = Lcg(5).vec(addr.n);
        let (mut z1, mut z2) = (vec![0.0; addr.n], vec![0.0; addr.n]);
        BaseIc0::new(&m).apply(&r, &mut z1);
        Ic0::new(&m).apply(&r, &mut z2);
        let d = differing(&z1, &z2);
        println!("K5 ic0 {name}: {d} differing of {}", addr.n);
        total += d;
    }
    assert_eq!(total, 0, "K5: Ic0 differs from the sweeps of before");
}

#[test]
fn cg_route_matches_base_bits() {
    let ctl = SolveControl {
        tol_abs: 0.0,
        tol_rel: 1e-13,
        max_iter: 300,
    };
    let mut total = 0;
    for (name, addr) in addressings() {
        let m = matrix(&addr, true, 6);
        let b = Lcg(7).vec(addr.n);
        let (mut x1, mut x2) = (vec![0.0; addr.n], vec![0.0; addr.n]);
        let s1 = cg(&m, &b, &mut x1, &BaseIc0::new(&m), &ctl);
        let s2 = cg(&FusedLdu::new(&m), &b, &mut x2, &Ic0::new(&m), &ctl);
        let d = differing(&x1, &x2)
            + usize::from(s1.iterations != s2.iterations)
            + usize::from(s1.converged != s2.converged)
            + differing(
                &[s1.initial_residual, s1.final_residual],
                &[s2.initial_residual, s2.final_residual],
            );
        println!("K5 cg {name}: {} iterations, {d} differing", s1.iterations);
        total += d;
    }
    assert_eq!(total, 0, "K5: the CG route differs from that of before");
}

#[test]
fn negative_control_face_order_changes_bits() {
    let addr = addressings().into_iter().find(|a| a.0 == "M3").expect("M3").1;
    let nf = addr.lower.len();
    let m = matrix(&addr, false, 2);
    let x = Lcg(12).vec(addr.n);
    let (mut y1, mut y2) = (vec![0.0; addr.n], vec![0.0; addr.n]);
    base_matvec(&m, &x, &mut y1, 0..nf);
    base_matvec(&m, &x, &mut y2, (0..nf).rev());
    let dm = differing(&y1, &y2);
    let s = matrix(&addr, true, 4);
    let r = Lcg(5).vec(addr.n);
    let ic = BaseIc0::new(&s);
    let (mut z1, mut z2) = (vec![0.0; addr.n], vec![0.0; addr.n]);
    ic.forward(&r, &mut z1, 0..nf);
    ic.forward(&r, &mut z2, (0..nf).rev());
    let dz = differing(&z1, &z2);
    println!(
        "N1 M3: matvec {dm} differing, forward sweep {dz} differing, of {}",
        addr.n
    );
    assert!(dm > 0 && dz > 0, "N1: a reversed face order is not seen");
}
