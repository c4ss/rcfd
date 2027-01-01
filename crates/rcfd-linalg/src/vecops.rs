//! Deterministic parallel vector kernels.

use rayon::prelude::*;
use std::cell::Cell;

/// Fixed chunk length for reductions and parallel loops.
pub const CHUNK: usize = 4096;

/// Lengths up to this many entries (eight chunks) run on the calling thread (ADR 0943 D2a).
///
/// The serial path computes the same chunks in the same order as the parallel one, so the bits do not change; it saves
/// the cost of handing a short loop to the thread pool, which is larger than the loop's arithmetic for small meshes.
pub const SERIAL_LEN: usize = 8 * CHUNK;

thread_local! {
    static ALONE: Cell<bool> = const { Cell::new(false) };
}

/// Runs `f` with the loops of [`run_serial`] on the calling thread whatever their length, for a solve whose products run there
/// anyway: loops that use the pool between them slow the whole solve down (F-1722, ADR 1787). The bits are the same.
pub fn alone<R>(f: impl FnOnce() -> R) -> R {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            ALONE.set(self.0);
        }
    }
    let _back = Back(ALONE.replace(true));
    f()
}

/// Whether a loop over `n` items runs on the calling thread: `n <= SERIAL_LEN`, a pool of one thread (ADR 0943 D2a), or inside
/// [`alone`].
/// Only for loops whose result does not depend on how the items are split over threads.
#[inline]
pub fn run_serial(n: usize) -> bool {
    n <= SERIAL_LEN || ALONE.get() || rayon::current_num_threads() <= 1
}

/// Terms of a sparse kernel that the calling thread computes alone (F-1185, ADR 1473 D3): the rows of a coarse level are few,
/// but long.
pub const SERIAL_TERMS: usize = 100_000;

/// Whether a loop over rows with `terms` terms in all runs on the calling thread.
#[inline]
pub fn run_serial_terms(terms: usize) -> bool {
    terms <= SERIAL_TERMS || rayon::current_num_threads() <= 1
}

/// Rows in one piece of a loop over `n` rows with `terms` terms in all: pieces of some 20 000 terms, at most [`CHUNK`] rows.
pub(crate) fn rows_per_piece(n: usize, terms: usize) -> usize {
    (n * 20_000 / terms.max(1)).clamp(1, CHUNK)
}

/// Runs `f(i, &mut y[i])` for every entry, over the thread pool when [`run_serial`] is false (F-1185, ADR 1473 D4).
#[inline]
pub fn each_entry<T: Send>(y: &mut [T], f: impl Fn(usize, &mut T) + Sync) {
    if run_serial(y.len()) {
        y.iter_mut().enumerate().for_each(|(i, y)| f(i, y));
    } else {
        crate::rows::each(y, f);
    }
}

/// `x.to_vec()`, the pages of a long one touched by the threads that work on them (F-1185, ADR 1473 D5).
pub fn copied<T: Copy + Send + Sync>(x: &[T]) -> Vec<T> {
    map_indexed(x.len(), |i| x[i])
}

/// The largest of `f(0)`, `f(1)`, ... and 0, a NaN passed over: `fold(0.0, f64::max)`, over the thread pool when
/// [`run_serial`] is false (F-1185, ADR 1473 D5).
pub fn max_of(n: usize, f: impl Fn(usize) -> f64 + Sync) -> f64 {
    let part = |r: std::ops::Range<usize>| r.map(&f).fold(0.0, f64::max);
    if run_serial(n) {
        return part(0..n);
    }
    let blocks = (0..n.div_ceil(CHUNK)).into_par_iter();
    blocks
        .map(|b| part(b * CHUNK..((b + 1) * CHUNK).min(n)))
        .reduce(|| 0.0, f64::max)
}

/// `(0..n).map(f).collect()` for an `f` that takes about a microsecond, over the thread pool from some hundred values on
/// (F-1185, ADR 1473 D5).
pub fn map_costly<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync + Send) -> Vec<T> {
    if n < 256 || rayon::current_num_threads() <= 1 {
        (0..n).map(f).collect()
    } else {
        (0..n).into_par_iter().with_min_len(64).map(f).collect()
    }
}

/// `(0..n).map(f).collect()`, over the thread pool when [`run_serial`] is false (ADR 0943 D2a). Each item is computed
/// by `f` alone, so the result does not depend on the path.
pub fn map_indexed<T: Send, F: Fn(usize) -> T + Sync + Send>(n: usize, f: F) -> Vec<T> {
    if run_serial(n) {
        (0..n).map(f).collect()
    } else {
        (0..n).into_par_iter().map(f).collect()
    }
}

/// Dot product with a thread-count independent summation order.
pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    debug_assert_eq!(a.len(), b.len());
    if run_serial(a.len()) {
        return a
            .chunks(CHUNK)
            .zip(b.chunks(CHUNK))
            .map(|(x, y)| x.iter().zip(y).map(|(p, q)| p * q).sum::<f64>())
            .sum();
    }
    let partial: Vec<f64> = a
        .par_chunks(CHUNK)
        .zip(b.par_chunks(CHUNK))
        .map(|(x, y)| x.iter().zip(y).map(|(p, q)| p * q).sum::<f64>())
        .collect();
    partial.iter().sum()
}

/// Euclidean norm.
pub fn norm2(a: &[f64]) -> f64 {
    dot(a, a).sqrt()
}

/// Sum of absolute values.
pub fn norm1(a: &[f64]) -> f64 {
    if run_serial(a.len()) {
        return a.chunks(CHUNK).map(|x| x.iter().map(|v| v.abs()).sum::<f64>()).sum();
    }
    let partial: Vec<f64> = a
        .par_chunks(CHUNK)
        .map(|x| x.iter().map(|v| v.abs()).sum::<f64>())
        .collect();
    partial.iter().sum()
}

/// Sum of all entries.
pub fn sum(a: &[f64]) -> f64 {
    if run_serial(a.len()) {
        return a.chunks(CHUNK).map(|x| x.iter().sum::<f64>()).sum();
    }
    let partial: Vec<f64> = a.par_chunks(CHUNK).map(|x| x.iter().sum::<f64>()).collect();
    partial.iter().sum()
}

/// `y += alpha * x`
pub fn axpy(alpha: f64, x: &[f64], y: &mut [f64]) {
    if run_serial(y.len()) {
        for (yi, xi) in y.iter_mut().zip(x) {
            *yi += alpha * xi;
        }
        return;
    }
    y.par_chunks_mut(CHUNK).zip(x.par_chunks(CHUNK)).for_each(|(yc, xc)| {
        for (yi, xi) in yc.iter_mut().zip(xc) {
            *yi += alpha * xi;
        }
    });
}

/// `y = x + beta * y`
pub fn xpby(x: &[f64], beta: f64, y: &mut [f64]) {
    if run_serial(y.len()) {
        for (yi, xi) in y.iter_mut().zip(x) {
            *yi = xi + beta * *yi;
        }
        return;
    }
    y.par_chunks_mut(CHUNK).zip(x.par_chunks(CHUNK)).for_each(|(yc, xc)| {
        for (yi, xi) in yc.iter_mut().zip(xc) {
            *yi = xi + beta * *yi;
        }
    });
}

/// `x += alpha p`, `r -= alpha q`, and the norm of the new `r`: the end of a step of conjugate gradients in one pass, with
/// the bits of [`axpy`] twice and [`norm2`] (F-1185, ADR 1473 D4).
pub(crate) fn cg_update(alpha: f64, p: &[f64], q: &[f64], x: &mut [f64], r: &mut [f64]) -> f64 {
    let part = |x: &mut [f64], r: &mut [f64], p: &[f64], q: &[f64]| -> f64 {
        x.iter_mut().zip(p).for_each(|(x, p)| *x += alpha * p);
        r.iter_mut().zip(q).for_each(|(r, q)| *r += -alpha * q);
        r.iter().map(|r| r * r).sum()
    };
    let sum: f64 = if run_serial(x.len()) {
        let parts = x.chunks_mut(CHUNK).zip(r.chunks_mut(CHUNK));
        parts
            .zip(p.chunks(CHUNK).zip(q.chunks(CHUNK)))
            .map(|((x, r), (p, q))| part(x, r, p, q))
            .sum()
    } else {
        let parts = x.par_chunks_mut(CHUNK).zip(r.par_chunks_mut(CHUNK));
        let parts = parts.zip(p.par_chunks(CHUNK).zip(q.par_chunks(CHUNK)));
        let sums: Vec<f64> = parts.map(|((x, r), (p, q))| part(x, r, p, q)).collect();
        sums.iter().sum()
    };
    sum.sqrt()
}

/// `y *= alpha`
pub fn scale(alpha: f64, y: &mut [f64]) {
    if run_serial(y.len()) {
        y.iter_mut().for_each(|v| *v *= alpha);
        return;
    }
    y.par_chunks_mut(CHUNK)
        .for_each(|c| c.iter_mut().for_each(|v| *v *= alpha));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reductions_are_bit_identical_across_thread_counts() {
        let n = 100_003;
        let a: Vec<f64> = (0..n)
            .map(|i| ((i * 7919) % 1013) as f64 * 1e-3 + 1e-9 * i as f64)
            .collect();
        let b: Vec<f64> = (0..n as u64)
            .map(|i| ((i * 104_729) % 997) as f64 * 1e-2 - 3.0)
            .collect();
        let reference = dot(&a, &b);
        for threads in [1usize, 2, 3, 8] {
            let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
            let d = pool.install(|| dot(&a, &b));
            assert_eq!(d.to_bits(), reference.to_bits(), "{threads} threads");
            let s = pool.install(|| sum(&a));
            assert_eq!(s.to_bits(), sum(&a).to_bits());
        }
    }

    #[test]
    fn basic_kernels() {
        let x = vec![1.0, 2.0, 3.0];
        let mut y = vec![1.0, 1.0, 1.0];
        axpy(2.0, &x, &mut y);
        assert_eq!(y, vec![3.0, 5.0, 7.0]);
        xpby(&x, 0.5, &mut y);
        assert_eq!(y, vec![2.5, 4.5, 6.5]);
        scale(2.0, &mut y);
        assert_eq!(y, vec![5.0, 9.0, 13.0]);
        assert_eq!(dot(&x, &x), 14.0);
        assert!((norm2(&x) - 14f64.sqrt()).abs() < 1e-15);
        assert_eq!(norm1(&[-1.0, 2.0]), 3.0);
    }
}
