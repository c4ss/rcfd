//! ADR 1129, F-1185: the level-scheduled `Ic0` and `Ilu0` (set-up and sweeps) give the bits of their serial code of
//! 770763878 at 1, 4 and 16 threads (T1, T2), the schedule is used where the levels are wide and not where they are thin
//! (T3), and the bit comparison sees one unit in the last place (N1).

use rcfd_linalg::{CsrMatrix, Ic0, Ilu0, LduAddressing, LduMatrix, Preconditioner};
use std::sync::Arc;

/// A fixed linear congruential sequence.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn unit(&mut self) -> f64 {
        self.next() as f64 / (1u64 << 31) as f64
    }
}

/// An LDU matrix on the faces `(lower, upper)`: off-diagonals in `-[0.5, 1.5)`, not symmetric unless `sym`, and a
/// diagonal of the row's absolute off-diagonal sum plus 0.1.
fn ldu(n: usize, faces: Vec<(usize, usize)>, sym: bool, seed: u64) -> LduMatrix {
    let mut g = Lcg(seed);
    let upper: Vec<f64> = faces.iter().map(|_| -0.5 - g.unit()).collect();
    let lower: Vec<f64> = if sym {
        upper.clone()
    } else {
        faces.iter().map(|_| -0.5 - g.unit()).collect()
    };
    let mut diag = vec![0.1; n];
    for (f, &(l, u)) in faces.iter().enumerate() {
        diag[l] += upper[f].abs().max(lower[f].abs());
        diag[u] += upper[f].abs().max(lower[f].abs());
    }
    LduMatrix {
        addr: Arc::new(LduAddressing {
            n,
            lower: faces.iter().map(|f| f.0).collect(),
            upper: faces.iter().map(|f| f.1).collect(),
        }),
        diag,
        lower,
        upper,
    }
}

/// M1: 15 blocks of 4096 rows; each row of block `b > 0` is joined to one row of block `b - 1` and up to two rows drawn
/// from all rows before its block, so every block is one level of 4096 rows; faces by owner then neighbour.
fn m1_faces() -> (usize, Vec<(usize, usize)>) {
    let (b, nb) = (4096, 15);
    let mut g = Lcg(11);
    let mut faces = Vec::new();
    for i in b..b * nb {
        let s = i / b * b;
        faces.push((s - b + (g.next() as usize) % b, i));
        for _ in 0..(g.next() % 3) {
            faces.push(((g.next() as usize) % s, i));
        }
    }
    faces.sort_unstable();
    faces.dedup();
    (b * nb, faces)
}

/// A grid operator (5-point in 2D, 7-point in 3D) in natural order, faces by owner then neighbour.
fn grid_faces(nx: usize, ny: usize, nz: usize) -> (usize, Vec<(usize, usize)>) {
    let mut faces = Vec::new();
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let c = x + nx * (y + ny * z);
                if x + 1 < nx {
                    faces.push((c, c + 1));
                }
                if y + 1 < ny {
                    faces.push((c, c + nx));
                }
                if z + 1 < nz {
                    faces.push((c, c + nx * ny));
                }
            }
        }
    }
    (nx * ny * nz, faces)
}

fn m1(sym: bool) -> LduMatrix {
    let (n, f) = m1_faces();
    ldu(n, f, sym, 1)
}
fn m2(sym: bool) -> LduMatrix {
    let (n, f) = grid_faces(400, 400, 1);
    ldu(n, f, sym, 2)
}
fn m3() -> LduMatrix {
    let (n, f) = grid_faces(40, 40, 40);
    ldu(n, f, true, 3)
}
/// M4: M3 with its face list reversed (the face loops are then not row sweeps).
fn m4() -> LduMatrix {
    let (n, mut f) = grid_faces(40, 40, 40);
    f.reverse();
    ldu(n, f, true, 3)
}
/// M5: M1's CSR (not symmetric) with every third entry of the upper triangle dropped.
fn m5() -> CsrMatrix {
    let a = m1(false).to_csr();
    let (mut row_ptr, mut col, mut val) = (vec![0], Vec::new(), Vec::new());
    let mut k = 0usize;
    for i in 0..a.n {
        for j in a.row_ptr[i]..a.row_ptr[i + 1] {
            if a.col[j] > i {
                k += 1;
                if k % 3 == 0 {
                    continue;
                }
            }
            col.push(a.col[j]);
            val.push(a.val[j]);
        }
        row_ptr.push(col.len());
    }
    CsrMatrix {
        n: a.n,
        ncols: a.n,
        row_ptr,
        col,
        val,
    }
}

fn rhs(n: usize, seed: u64) -> Vec<f64> {
    let mut g = Lcg(seed);
    (0..n).map(|_| g.unit() - 0.5).collect()
}

/// `Ic0` of 770763878, written out: factor and apply.
fn ic0_base(m: &LduMatrix, r: &[f64]) -> Vec<f64> {
    let mut r_d = m.diag.clone();
    for f in 0..m.upper.len() {
        let (l, u) = (m.addr.lower[f], m.addr.upper[f]);
        r_d[u] -= m.upper[f] * m.upper[f] / r_d[l];
    }
    for d in r_d.iter_mut() {
        *d = 1.0 / *d;
    }
    let fwd: Vec<f64> = (0..m.upper.len()).map(|f| r_d[m.addr.upper[f]] * m.upper[f]).collect();
    let bwd: Vec<f64> = (0..m.upper.len()).map(|f| r_d[m.addr.lower[f]] * m.upper[f]).collect();
    let mut z = vec![0.0; r.len()];
    for i in 0..z.len() {
        z[i] = r_d[i] * r[i];
    }
    for f in 0..fwd.len() {
        let (l, u) = (m.addr.lower[f], m.addr.upper[f]);
        z[u] -= fwd[f] * z[l];
    }
    for f in (0..bwd.len()).rev() {
        let (l, u) = (m.addr.lower[f], m.addr.upper[f]);
        z[l] -= bwd[f] * z[u];
    }
    z
}

/// `Ilu0` of 770763878, written out: factor and apply.
fn ilu0_base(a: &CsrMatrix, r: &[f64]) -> Vec<f64> {
    let n = a.n;
    let mut lu = a.val.clone();
    let diag_pos: Vec<usize> = (0..n)
        .map(|i| (a.row_ptr[i]..a.row_ptr[i + 1]).find(|&j| a.col[j] == i).unwrap())
        .collect();
    let mut pos = vec![usize::MAX; n];
    for i in 0..n {
        for j in a.row_ptr[i]..a.row_ptr[i + 1] {
            pos[a.col[j]] = j;
        }
        for jk in a.row_ptr[i]..diag_pos[i] {
            let k = a.col[jk];
            lu[jk] /= lu[diag_pos[k]];
            let lik = lu[jk];
            for jj in diag_pos[k] + 1..a.row_ptr[k + 1] {
                let p = pos[a.col[jj]];
                if p != usize::MAX {
                    lu[p] -= lik * lu[jj];
                }
            }
        }
        for j in a.row_ptr[i]..a.row_ptr[i + 1] {
            pos[a.col[j]] = usize::MAX;
        }
    }
    let mut z = vec![0.0; n];
    for i in 0..n {
        let mut s = r[i];
        for j in a.row_ptr[i]..diag_pos[i] {
            s -= lu[j] * z[a.col[j]];
        }
        z[i] = s;
    }
    for i in (0..n).rev() {
        let mut s = z[i];
        for j in diag_pos[i] + 1..a.row_ptr[i + 1] {
            s -= lu[j] * z[a.col[j]];
        }
        z[i] = s / lu[diag_pos[i]];
    }
    z
}

/// The number of entries whose bits differ.
fn differing(a: &[f64], b: &[f64]) -> usize {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits()).count()
}

fn in_pool<T: Send>(threads: usize, f: impl FnOnce() -> T + Send) -> T {
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .unwrap()
        .install(f)
}

/// Two applications (the second reuses the work vector) against the base, in pools of 1, 4 and 16 threads.
fn check<P: Preconditioner>(name: &str, n: usize, build: &(dyn Fn() -> P + Sync), base: &dyn Fn(&[f64]) -> Vec<f64>) {
    let (r1, r2) = (rhs(n, 5), rhs(n, 6));
    let (b1, b2) = (base(&r1), base(&r2));
    for t in [1, 4, 16] {
        let (z1, z2) = in_pool(t, || {
            let p = build();
            let (mut z1, mut z2) = (vec![0.0; n], vec![0.0; n]);
            p.apply(&r1, &mut z1);
            p.apply(&r2, &mut z2);
            (z1, z2)
        });
        let d = differing(&z1, &b1) + differing(&z2, &b2);
        println!("{name}: {t} threads: {d} differing entries");
        assert_eq!(d, 0, "{name} at {t} threads differs from the base");
    }
}

/// T1 (K7): `Ic0` at 1, 4 and 16 threads gives the bits of its code at 770763878 on M1 to M4.
#[test]
fn ic0_level_schedule_keeps_bits() {
    for (name, m) in [("M1", m1(true)), ("M2", m2(true)), ("M3", m3()), ("M4", m4())] {
        let n = m.addr.n;
        check(name, n, &|| Ic0::new(&m), &|r| ic0_base(&m, r));
    }
}

/// T2 (K7): `Ilu0` at 1, 4 and 16 threads gives the bits of its code at 770763878 on M1, M2 (both not symmetric) and M5.
#[test]
fn ilu0_level_schedule_keeps_bits() {
    for (name, a) in [("M1", m1(false).to_csr()), ("M2", m2(false).to_csr()), ("M5", m5())] {
        let n = a.n;
        check(name, n, &|| Ilu0::new(&a), &|r| ilu0_base(&a, r));
    }
}

/// T3 (K7): the schedule is used on M1 at 16 threads (15 levels of 4096 rows), not in a one-thread pool, not on M2 (L1's
/// shape: 799 levels of at most 400 rows) and not on M4 (face order).
#[test]
fn schedule_is_used_where_levels_are_wide() {
    let (a1, a5) = (m1(false).to_csr(), m5());
    let (m1s, m2s, m2a, m4s) = (m1(true), m2(true), m2(false).to_csr(), m4());
    let at16 = in_pool(16, || {
        [
            Ic0::new(&m1s).levels(),
            Ilu0::new(&a1).levels(),
            Ilu0::new(&a5).levels(),
            Ic0::new(&m2s).levels(),
            Ilu0::new(&m2a).levels(),
            Ic0::new(&m4s).levels(),
        ]
    });
    let at1 = in_pool(1, || [Ic0::new(&m1s).levels(), Ilu0::new(&a1).levels()]);
    println!("16 threads: {at16:?}; 1 thread: {at1:?}");
    assert_eq!(at16[0], Some(15));
    assert_eq!(at16[1], Some(15));
    assert_eq!(at16[2], Some(15));
    assert_eq!(&at16[3..], &[None, None, None]);
    assert_eq!(at1, [None, None]);
}

/// N1: the comparison of T1 and T2 sees one unit in the last place of one entry of the right-hand side.
#[test]
fn bit_comparison_sees_one_ulp() {
    let m = m3();
    let r = rhs(m.addr.n, 5);
    let mut r2 = r.clone();
    r2[0] = f64::from_bits(r2[0].to_bits() + 1);
    let d = differing(&ic0_base(&m, &r), &ic0_base(&m, &r2));
    println!("N1: {d} differing entries");
    assert!(d > 0);
}
