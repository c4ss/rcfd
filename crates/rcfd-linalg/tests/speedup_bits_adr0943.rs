//! ADR 0943, check B5: the serial path of the parallel kernels (D2a) gives the same bits as the code of 37bf9f69.
//!
//! The reference below is the code of `vecops.rs` and `CsrMatrix::matvec` at 37bf9f69, written out sequentially: each
//! chunk of `CHUNK` entries summed in order, the chunk partials summed in chunk order (for the parallel code that order is
//! fixed by `collect` into a `Vec`). Each kernel is compared bit for bit on lengths around the chunk length and above the
//! serial threshold, inside pools of 1, 2 and 8 threads and outside any pool.

use rcfd_linalg::vecops::{self, CHUNK, SERIAL_LEN};
use rcfd_linalg::CsrMatrix;

fn ref_dot(a: &[f64], b: &[f64]) -> f64 {
    let partial: Vec<f64> = a
        .chunks(CHUNK)
        .zip(b.chunks(CHUNK))
        .map(|(x, y)| x.iter().zip(y).map(|(p, q)| p * q).sum::<f64>())
        .collect();
    partial.iter().sum()
}

fn ref_norm1(a: &[f64]) -> f64 {
    let partial: Vec<f64> = a
        .chunks(CHUNK)
        .map(|x| x.iter().map(|v| v.abs()).sum::<f64>())
        .collect();
    partial.iter().sum()
}

fn ref_sum(a: &[f64]) -> f64 {
    let partial: Vec<f64> = a.chunks(CHUNK).map(|x| x.iter().sum::<f64>()).collect();
    partial.iter().sum()
}

fn ref_matvec(m: &CsrMatrix, x: &[f64]) -> Vec<f64> {
    (0..m.n)
        .map(|i| {
            let mut s = 0.0;
            for j in m.row_ptr[i]..m.row_ptr[i + 1] {
                s += m.val[j] * x[m.col[j]];
            }
            s
        })
        .collect()
}

/// Values with many significant bits and a wide range, so that a changed order of a sum changes its bits.
fn values(n: usize, seed: u64) -> Vec<f64> {
    let mut s = seed;
    (0..n)
        .map(|_| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let u = (s >> 11) as f64 / (1u64 << 53) as f64;
            (u - 0.37) * 10f64.powi(((s >> 3) % 9) as i32 - 4)
        })
        .collect()
}

/// A banded non-symmetric matrix with 7 entries per row, columns sorted.
fn banded(n: usize) -> CsrMatrix {
    let v = values(7 * n, 99);
    let mut t = Vec::new();
    for i in 0..n {
        for (k, off) in [-300i64, -17, -1, 0, 1, 23, 411].iter().enumerate() {
            let j = i as i64 + off;
            if j >= 0 && (j as usize) < n {
                t.push((i, j as usize, v[7 * i + k] + if *off == 0 { 5.0 } else { 0.0 }));
            }
        }
    }
    CsrMatrix::from_triplets(n, t)
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

/// Every kernel against its reference on one length; returns the names of those that differ.
fn compare(n: usize) -> Vec<String> {
    let (a, b) = (values(n, 1), values(n, 2));
    let mut bad = Vec::new();
    let mut check = |name: &str, ok: bool| {
        if !ok {
            bad.push(format!("{name} n={n}"));
        }
    };
    check("dot", vecops::dot(&a, &b).to_bits() == ref_dot(&a, &b).to_bits());
    check("norm2", vecops::norm2(&a).to_bits() == ref_dot(&a, &a).sqrt().to_bits());
    check("norm1", vecops::norm1(&a).to_bits() == ref_norm1(&a).to_bits());
    check("sum", vecops::sum(&a).to_bits() == ref_sum(&a).to_bits());
    let mut y = b.clone();
    vecops::axpy(0.7319, &a, &mut y);
    let r: Vec<f64> = b.iter().zip(&a).map(|(yi, xi)| yi + 0.7319 * xi).collect();
    check("axpy", bits(&y) == bits(&r));
    let mut y = b.clone();
    vecops::xpby(&a, -1.913, &mut y);
    let r: Vec<f64> = b.iter().zip(&a).map(|(yi, xi)| xi + -1.913 * yi).collect();
    check("xpby", bits(&y) == bits(&r));
    let mut y = b.clone();
    vecops::scale(3.1e-3, &mut y);
    let r: Vec<f64> = b.iter().map(|v| v * 3.1e-3).collect();
    check("scale", bits(&y) == bits(&r));
    if n > 0 {
        let m = banded(n);
        let mut y = vec![0.0; n];
        m.matvec(&a, &mut y);
        let r = ref_matvec(&m, &a);
        check("matvec", bits(&y) == bits(&r));
        let mut res = vec![0.0; n];
        m.residual(&b, &a, &mut res);
        let rr: Vec<f64> = b.iter().zip(&r).map(|(bi, ri)| bi - ri).collect();
        check("residual", bits(&res) == bits(&rr));
    }
    bad
}

#[test]
fn b5_serial_and_parallel_paths_give_the_bits_of_37bf9f69() {
    let lengths = [
        0,
        1,
        4095,
        4096,
        4097,
        3 * CHUNK + 5,
        SERIAL_LEN,
        SERIAL_LEN + 1,
        3 * SERIAL_LEN + 77,
    ];
    let mut bad = Vec::new();
    for &n in &lengths {
        bad.extend(compare(n));
        for threads in [1usize, 2, 8] {
            let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
            bad.extend(
                pool.install(|| compare(n))
                    .into_iter()
                    .map(|s| format!("{s} threads={threads}")),
            );
        }
    }
    println!("B5: {} differing kernel results (limit 0)", bad.len());
    assert!(bad.is_empty(), "B5 differs: {bad:?}");
}

#[test]
fn b5_negative_control_a_changed_order_is_seen() {
    // a sequential sum without chunk partials differs from the reference on this data, so B5 can see an order change
    let a = values(3 * CHUNK + 5, 1);
    let plain: f64 = a.iter().sum();
    assert_ne!(
        plain.to_bits(),
        ref_sum(&a).to_bits(),
        "the data cannot tell the two orders apart"
    );
}
