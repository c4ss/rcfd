//! F-1131 (ADR 1098) K1 to K4: `AmgCache` keeps a hierarchy only for a matrix and settings equal to its own bit for bit,
//! and a kept hierarchy equals a new build of the same inputs bit for bit.

use rcfd_linalg::{Amg, AmgCache, AmgSettings, CsrMatrix, Preconditioner};

/// Five-point matrix on an `n x n` grid with face coefficients varying smoothly, Dirichlet-like diagonal weight at the
/// border: symmetric positive definite, several AMG levels at `n = 40`.
fn matrix(n: usize) -> CsrMatrix {
    let coef = |i: usize, j: usize, d: usize| 1.0 + 0.5 * ((0.37 * i as f64 + 0.11 * j as f64 + d as f64).sin());
    let mut t = Vec::new();
    for j in 0..n {
        for i in 0..n {
            let id = j * n + i;
            let mut diag = 0.0;
            for (di, dj, d) in [(1i64, 0i64, 0usize), (-1, 0, 0), (0, 1, 1), (0, -1, 1)] {
                let (a, b) = (i as i64 + di, j as i64 + dj);
                // the face coefficient is that of the face's lower-left cell, so the matrix is symmetric
                let w = coef(i.min(a.max(0) as usize), j.min(b.max(0) as usize), d);
                diag += w;
                if a >= 0 && b >= 0 && (a as usize) < n && (b as usize) < n {
                    t.push((id, b as usize * n + a as usize, -w));
                }
            }
            t.push((id, id, diag));
        }
    }
    CsrMatrix::from_triplets(n * n, t)
}

fn bits(m: &CsrMatrix) -> (usize, usize, Vec<usize>, Vec<usize>, Vec<u64>) {
    (
        m.n,
        m.ncols,
        m.row_ptr.clone(),
        m.col.clone(),
        m.val.iter().map(|v| v.to_bits()).collect(),
    )
}

/// Number of differing bits-level items between two hierarchies: per level the operator and the prolongator, then the
/// output of `apply` on three vectors.
fn differences(x: &Amg, y: &Amg) -> usize {
    if x.n_levels() != y.n_levels() {
        return usize::MAX;
    }
    let mut d = 0;
    for l in 0..x.n_levels() {
        d += usize::from(bits(x.level_operator(l)) != bits(y.level_operator(l)));
        d += usize::from(x.level_prolongator(l).map(bits) != y.level_prolongator(l).map(bits));
    }
    let n = x.level_operator(0).n;
    for s in 0..3 {
        let r: Vec<f64> = (0..n)
            .map(|i| ((i * (s + 3)) % 17) as f64 - 8.0 + 0.1 * s as f64)
            .collect();
        let (mut zx, mut zy) = (vec![0.0; n], vec![0.0; n]);
        x.apply(&r, &mut zx);
        y.apply(&r, &mut zy);
        d += zx.iter().zip(&zy).filter(|(a, b)| a.to_bits() != b.to_bits()).count();
    }
    d
}

/// The position of the first stored off-diagonal entry of row 0 and of its transposed twin.
fn off_pair(a: &CsrMatrix) -> (usize, usize) {
    let k = (a.row_ptr[0]..a.row_ptr[1])
        .find(|&k| a.col[k] != 0)
        .expect("an off-diagonal");
    let j = a.col[k];
    let kt = (a.row_ptr[j]..a.row_ptr[j + 1])
        .find(|&q| a.col[q] == 0)
        .expect("the twin");
    (k, kt)
}

#[test]
fn k1_kept_equals_rebuilt() {
    let a = matrix(40);
    let s = AmgSettings::default();
    let mut cache = AmgCache::default();
    cache.get(&a, s);
    let kept = cache.get(&a.clone(), s);
    let fresh = Amg::new(&a, s);
    assert!(
        fresh.n_levels() >= 3,
        "K1 needs several levels, got {}",
        fresh.n_levels()
    );
    let d = differences(kept, &fresh);
    println!("K1 builds {} differences {d}", cache.builds());
    assert_eq!((cache.builds(), d), (1, 0), "K1");
}

#[test]
fn k2_one_ulp_rebuilds() {
    let a = matrix(40);
    let s = AmgSettings::default();
    let mut b = a.clone();
    let (k, kt) = off_pair(&b);
    for q in [k, kt] {
        b.val[q] = f64::from_bits(b.val[q].to_bits() + 1);
    }
    let mut cache = AmgCache::default();
    cache.get(&a, s);
    let kept = cache.get(&b, s);
    let d = differences(kept, &Amg::new(&b, s));
    println!("K2 builds {} differences {d}", cache.builds());
    assert_eq!((cache.builds(), d), (2, 0), "K2");
}

#[test]
fn k3_settings_rebuild() {
    let a = matrix(40);
    let s1 = AmgSettings::default();
    let s2 = AmgSettings { theta: 0.25, ..s1 };
    let mut cache = AmgCache::default();
    cache.get(&a, s1);
    let kept = cache.get(&a, s2);
    let d = differences(kept, &Amg::new(&a, s2));
    println!("K3 builds {} differences {d}", cache.builds());
    assert_eq!((cache.builds(), d), (2, 0), "K3");
}

#[test]
fn k4_signed_zero_rebuilds() {
    let mut a = matrix(40);
    let (k, kt) = off_pair(&a);
    for q in [k, kt] {
        a.val[q] = 0.0;
    }
    let mut b = a.clone();
    for q in [k, kt] {
        b.val[q] = -0.0;
    }
    let s = AmgSettings::default();
    let mut cache = AmgCache::default();
    cache.get(&a, s);
    let kept = cache.get(&b, s);
    let d = differences(kept, &Amg::new(&b, s));
    println!("K4 builds {} differences {d}", cache.builds());
    assert_eq!((cache.builds(), d), (2, 0), "K4");
}
