//! The entries of a matrix by row, for loops over rows on several threads with the bits of the loop over faces on one
//! (F-1185, ADR 1473 D2).
//!
//! A loop over the faces that adds to both cells of each gives a cell its terms in the order of the face numbers. The same
//! terms added cell by cell, each cell's faces in that order, give the same bits, and the cells do not depend on each other.

use crate::matrix::{CsrMatrix, LduAddressing, LduMatrix};
use crate::vecops::{rows_per_piece, run_serial_terms, CHUNK};
use crate::wave::Triangles;
use rayon::prelude::*;
use std::sync::{Arc, Mutex, OnceLock, Weak};

/// Entries of rows as lists: the column of each and the number of its value in the matrix it is from.
#[derive(Debug)]
pub(crate) struct Lists {
    ptr: Vec<u32>,
    col: Vec<u32>,
    from: Vec<u32>,
}

impl Lists {
    /// `len(i)` entries `(column, number)` of row `i`, listed by `row(i)`, for the rows `order(0)`, `order(1)`, ...
    pub(crate) fn new<I: Iterator<Item = (u32, u32)>>(
        n: usize,
        order: impl Fn(usize) -> usize + Sync,
        len: impl Fn(usize) -> usize,
        row: impl Fn(usize) -> I + Sync,
    ) -> Self {
        let mut ptr = vec![0u32; n + 1];
        for p in 0..n {
            ptr[p + 1] = ptr[p] + len(order(p)) as u32;
        }
        let (mut col, mut from) = (vec![0u32; ptr[n] as usize], vec![0u32; ptr[n] as usize]);
        let (mut cs, mut fs, mut parts) = (&mut col[..], &mut from[..], Vec::new());
        for places in (0..n).step_by(CHUNK).map(|p| p..(p + CHUNK).min(n)) {
            let m = (ptr[places.end] - ptr[places.start]) as usize;
            let (c, f);
            (c, cs) = cs.split_at_mut(m);
            (f, fs) = fs.split_at_mut(m);
            parts.push((places, c, f));
        }
        parts.into_par_iter().for_each(|(places, c, f)| {
            let entries = places.flat_map(|p| row(order(p)));
            for ((c, f), e) in c.iter_mut().zip(f).zip(entries) {
                (*c, *f) = e;
            }
        });
        Lists { ptr, col, from }
    }

    /// The values of the entries, `value(number)` each.
    pub(crate) fn values(&self, value: impl Fn(usize) -> f64 + Sync) -> Vec<f64> {
        let mut v = vec![0.0; self.from.len()];
        let part = |(v, f): (&mut [f64], &[u32])| v.iter_mut().zip(f).for_each(|(v, &f)| *v = value(f as usize));
        v.par_chunks_mut(8 * CHUNK)
            .zip(self.from.par_chunks(8 * CHUNK))
            .for_each(part);
        v
    }

    /// The numbers of the entries `r`.
    #[inline(always)]
    pub(crate) fn numbers(&self, r: std::ops::Range<usize>) -> &[u32] {
        &self.from[r]
    }

    /// The columns of the row at place `p` and where its values are.
    #[inline(always)]
    pub(crate) fn row(&self, p: usize) -> (&[u32], std::ops::Range<usize>) {
        let r = self.ptr[p] as usize..self.ptr[p + 1] as usize;
        (&self.col[r.clone()], r)
    }
}

/// Runs `f(i, y[i])` for every entry, on the threads of the pool.
pub(crate) fn each<T: Send>(y: &mut [T], f: impl Fn(usize, &mut T) + Sync) {
    let part = |(c, y): (usize, &mut [T])| y.iter_mut().enumerate().for_each(|(k, y)| f(c * CHUNK + k, y));
    y.par_chunks_mut(CHUNK).enumerate().for_each(part);
}

/// Runs `f(i, entries of row i of y)` for every row of the pattern `row_ptr`, on the threads of the pool when the entries are
/// many.
pub(crate) fn each_row<T: Send>(row_ptr: &[usize], y: &mut [T], f: impl Fn(usize, &mut [T]) + Sync) {
    let n = row_ptr.len() - 1;
    let terms = y.len();
    let rows = |from: usize, to: usize, mut y: &mut [T]| {
        for i in from..to {
            let row;
            (row, y) = y.split_at_mut(row_ptr[i + 1] - row_ptr[i]);
            f(i, row);
        }
    };
    if run_serial_terms(terms) {
        return rows(0, n, y);
    }
    let size = rows_per_piece(n, terms);
    let (mut rest, mut parts) = (y, Vec::new());
    for from in (0..n).step_by(size) {
        let to = (from + size).min(n);
        let part;
        (part, rest) = rest.split_at_mut(row_ptr[to] - row_ptr[from]);
        parts.push((from, to, part));
    }
    parts.into_par_iter().for_each(|(from, to, y)| rows(from, to, y));
}

/// The faces of every cell of an addressing, in ascending order.
#[derive(Debug)]
pub struct FaceRows {
    n: usize,
    n_faces: usize,
    /// The other cell of each face, and `2 f` where the row is the owner of face `f`, `2 f + 1` where it is the neighbour.
    lists: Lists,
    csr: OnceLock<CsrPattern>,
    sweeps: OnceLock<Option<Triangles>>,
}

/// Row pointers, columns, the number of each value.
type CsrPattern = (Vec<usize>, Vec<usize>, Vec<u32>);

/// One face of a cell.
#[derive(Debug, Clone, Copy)]
pub struct RowFace {
    /// The face.
    pub face: usize,
    /// The cell on its other side.
    pub other: usize,
    /// Whether the cell of the row is the owner.
    pub owner: bool,
}

/// An addressing, the threads of the pool, its faces by cell.
type KeptFaces = (Weak<LduAddressing>, usize, Arc<FaceRows>);

/// The addressings used last: their faces by cell do not change while they live.
static FACES: Mutex<Vec<KeptFaces>> = Mutex::new(Vec::new());
/// Faces from which loops by cell and the sweeps of [`crate::Ic0`] pay on several threads (ADR 1473, amendment 4): waking the
/// pool takes some 30 microseconds, the product of a smaller matrix less than 200.
const LEAST_FACES: usize = 99_000;
/// Entries from which the sweeps of a CSR matrix pay.
const LEAST_ENTRIES: usize = 220_000;
/// Addressings kept, and patterns.
const KEPT: usize = 4;

impl FaceRows {
    /// The faces by cell of `addr`, kept while it lives. `None` where a loop over the faces is to stay on the calling thread: a
    /// pool of one thread, a short loop, numbers above 31 bits, or a face with the same cell on both sides.
    pub fn of(addr: &Arc<LduAddressing>) -> Option<Arc<FaceRows>> {
        let threads = rayon::current_num_threads();
        if threads < 2 || addr.lower.len() < 2 * CHUNK || addr.n.max(addr.lower.len()) >= 1 << 31 {
            return None;
        }
        let mut kept = FACES.lock().unwrap_or_else(|e| e.into_inner());
        kept.retain(|k| k.0.strong_count() > 0);
        if let Some(k) = kept
            .iter()
            .find(|k| k.1 == threads && std::ptr::eq(k.0.as_ptr(), Arc::as_ptr(addr)))
        {
            return Some(k.2.clone());
        }
        let rows = Arc::new(FaceRows::new(addr)?);
        if kept.len() == KEPT {
            kept.remove(0);
        }
        kept.push((Arc::downgrade(addr), threads, rows.clone()));
        Some(rows)
    }

    /// [`FaceRows::of`] for a loop that takes a few nanoseconds a face: `None` also where waking the threads would cost more
    /// than they save.
    pub fn for_short_loops(addr: &Arc<LduAddressing>) -> Option<Arc<FaceRows>> {
        if addr.lower.len() < LEAST_FACES {
            return None;
        }
        FaceRows::of(addr)
    }

    fn new(addr: &LduAddressing) -> Option<FaceRows> {
        let (n, nf) = (addr.n, addr.lower.len());
        let mut ptr = vec![0u32; n + 1];
        for (&l, &u) in addr.lower.iter().zip(&addr.upper) {
            if l == u {
                return None;
            }
            ptr[l + 1] += 1;
            ptr[u + 1] += 1;
        }
        for i in 0..n {
            ptr[i + 1] += ptr[i];
        }
        let mut fill = ptr.clone();
        let (mut col, mut from) = (vec![0u32; 2 * nf], vec![0u32; 2 * nf]);
        for (f, (&l, &u)) in addr.lower.iter().zip(&addr.upper).enumerate() {
            for (i, j, side) in [(l, u, 0), (u, l, 1)] {
                let to = fill[i] as usize;
                (col[to], from[to]) = (j as u32, 2 * f as u32 + side);
                fill[i] += 1;
            }
        }
        Some(FaceRows {
            n,
            n_faces: nf,
            lists: Lists { ptr, col, from },
            csr: OnceLock::new(),
            sweeps: OnceLock::new(),
        })
    }

    /// Runs `f(i, y[i], faces of cell i in ascending order)` for every cell, on the threads of the pool.
    pub fn each<T: Send>(&self, y: &mut [T], f: impl Fn(usize, &mut T, &mut dyn Iterator<Item = RowFace>) + Sync) {
        self.rows(y, |i, y, faces| f(i, y, &mut { faces }));
    }

    #[inline(always)]
    pub(crate) fn rows<T: Send>(&self, y: &mut [T], f: impl Fn(usize, &mut T, Faces) + Sync) {
        assert_eq!(y.len(), self.n);
        each(y, |i, y| {
            let (col, r) = self.lists.row(i);
            f(i, y, Faces(col.iter().zip(&self.lists.from[r])));
        });
    }

    /// The matrix with sorted columns, the bits of [`LduMatrix::to_csr`] on one thread.
    pub(crate) fn csr(&self, m: &LduMatrix, one_thread: impl Fn(&LduMatrix) -> CsrMatrix) -> CsrMatrix {
        let (n, nf) = (self.n, self.n_faces);
        let (row_ptr, col, from) = self.csr.get_or_init(|| {
            // the matrix whose values are the numbers of its entries tells where each goes
            let c = one_thread(&LduMatrix {
                addr: m.addr.clone(),
                diag: (0..n).map(|i| (2 * nf + i) as f64).collect(),
                lower: (0..nf).map(|f| (2 * f + 1) as f64).collect(),
                upper: (0..nf).map(|f| (2 * f) as f64).collect(),
            });
            (c.row_ptr, c.col, c.val.iter().map(|&v| v as u32).collect())
        });
        let mut val = vec![0.0; from.len()];
        each(&mut val, |k, v| *v = m.entry(from[k] as usize));
        let (row_ptr, col) = rayon::join(|| row_ptr.clone(), || col.clone());
        CsrMatrix {
            n,
            ncols: n,
            row_ptr,
            col,
            val,
        }
    }

    /// The sweeps of [`crate::Ic0`]: a cell's faces with an owner before it, ascending, and its own faces, descending.
    pub(crate) fn sweeps(&self, addr: &LduAddressing) -> Option<&Triangles> {
        let new = || {
            // the face loops are sweeps over the cells if every face into a cell comes before every face out of it
            let mut out = vec![false; self.n];
            for (&l, &u) in addr.lower.iter().zip(&addr.upper) {
                if l >= u || out[u] {
                    return None;
                }
                out[l] = true;
            }
            Triangles::new(self.n, 2 * self.n_faces + self.n, |i, before| {
                let (col, r) = self.lists.row(i);
                let own = self.lists.from[r.clone()].partition_point(|f| f % 2 == 1);
                let (range, back) = if before {
                    (0..own, false)
                } else {
                    (own..col.len(), true)
                };
                let (col, from) = (&col[range.clone()], &self.lists.from[r][range]);
                let last = col.len().wrapping_sub(1);
                (0..col.len()).map(move |k| {
                    let k = if back { last - k } else { k };
                    (col[k], from[k] / 2)
                })
            })
            .filter(|t| t.wave.width >= crate::wave::LEAST_WIDTH)
        };
        // made outside the cell, since a thread that waits for the pool may come here again
        if self.sweeps.get().is_none() {
            let _ = self.sweeps.set(new());
        }
        self.kept_sweeps()
    }

    /// The sweeps made before.
    pub(crate) fn kept_sweeps(&self) -> Option<&Triangles> {
        self.sweeps.get()?.as_ref()
    }
}

/// A matrix with its values in the order of the cells, for many products on several threads.
#[derive(Debug)]
pub struct LduRows<'a> {
    faces: Arc<FaceRows>,
    diag: &'a [f64],
    val: Vec<f64>,
}

impl<'a> LduRows<'a> {
    /// `None` where [`FaceRows::for_short_loops`] gives none.
    pub fn new(m: &'a LduMatrix) -> Option<Self> {
        let faces = FaceRows::for_short_loops(&m.addr)?;
        let val = faces.lists.values(|k| m.entry(k));
        Some(LduRows {
            faces,
            diag: &m.diag,
            val,
        })
    }

    /// `y = A x` with the bits of [`LduMatrix::matvec`].
    pub fn matvec(&self, x: &[f64], y: &mut [f64]) {
        each(y, |i, y| {
            let (col, r) = self.faces.lists.row(i);
            let row = col.iter().zip(&self.val[r]);
            *y = row.fold(self.diag[i] * x[i], |s, (&j, a)| s + a * x[j as usize]);
        });
    }
}

/// The faces of one cell.
pub(crate) struct Faces<'a>(std::iter::Zip<std::slice::Iter<'a, u32>, std::slice::Iter<'a, u32>>);

impl Iterator for Faces<'_> {
    type Item = RowFace;
    #[inline(always)]
    fn next(&mut self) -> Option<RowFace> {
        self.0.next().map(|(&other, &from)| RowFace {
            face: from as usize / 2,
            other: other as usize,
            owner: from % 2 == 0,
        })
    }
}

/// The sweeps of a CSR matrix with sorted columns, and its pattern.
#[derive(Debug)]
pub(crate) struct CsrSweeps {
    threads: usize,
    row_ptr: Vec<usize>,
    col: Vec<u32>,
    pub(crate) sweeps: Triangles,
    /// What the factorisation without fill of row `i` subtracts, `hits.1[hits.0[i]..hits.0[i + 1]]` in its order:
    /// `[p, l, u]` for entry `p` less entry `l` before the diagonal times entry `u` of the row of `l`'s column.
    hits: OnceLock<Hits>,
}

type Hits = (Vec<u32>, Vec<[u32; 3]>);

/// The patterns of CSR matrices used last.
static PATTERNS: Mutex<Vec<Arc<CsrSweeps>>> = Mutex::new(Vec::new());

impl CsrSweeps {
    /// The sweeps of `a`, whose diagonal entries are at `diag`; with `keep` for the next matrix of the same pattern too. `None` on one
    /// thread, where a row is not sorted, and where the sweeps do not pay.
    pub(crate) fn of(a: &CsrMatrix, diag: &[usize], keep: bool) -> Option<Arc<CsrSweeps>> {
        let threads = rayon::current_num_threads();
        if threads < 2 || a.n < CHUNK || !(LEAST_ENTRIES..1 << 32).contains(&a.nnz()) {
            return None;
        }
        let new = |row_ptr, col| {
            let sweeps = triangles(a, diag)?;
            Some(Arc::new(CsrSweeps {
                threads,
                row_ptr,
                col,
                sweeps,
                hits: OnceLock::new(),
            }))
        };
        if !keep {
            return new(Vec::new(), Vec::new());
        }
        let same = |k: &CsrSweeps| {
            let col = || k.col.par_chunks(8 * CHUNK).zip(a.col.par_chunks(8 * CHUNK));
            k.threads == threads
                && k.row_ptr == a.row_ptr
                && col().all(|(x, y)| x.iter().zip(y).all(|(&x, &y)| x as usize == y))
        };
        // not under the lock: a thread that waits for the pool may take up another matrix and come here again
        let lock = || PATTERNS.lock().unwrap_or_else(|e| e.into_inner());
        let kept = lock().clone();
        if let Some(k) = kept.into_iter().find(|k| same(k)) {
            return Some(k);
        }
        let new = new(a.row_ptr.clone(), a.col.iter().map(|&j| j as u32).collect())?;
        let mut kept = lock();
        if kept.len() == KEPT {
            kept.remove(0);
        }
        kept.push(new.clone());
        Some(new)
    }

    /// The lists `hits` of `a`, of this pattern; `None` where they are too long to number.
    pub(crate) fn hits(&self, a: &CsrMatrix, diag: &[usize]) -> Option<&Hits> {
        // made outside the cell, as the sweeps of `FaceRows`
        if self.hits.get().is_none() {
            let _ = self.hits.set(hits(a, diag)?);
        }
        self.hits.get()
    }
}

/// The lists of [`CsrSweeps::hits`]; `None` where they are too long to number.
fn hits(a: &CsrMatrix, diag: &[usize]) -> Option<Hits> {
    let part = |rows: std::ops::Range<usize>| {
        let (mut ends, mut hits) = (Vec::with_capacity(rows.len()), Vec::new());
        for i in rows {
            let end = a.row_ptr[i + 1];
            for l in a.row_ptr[i]..diag[i] {
                let k = a.col[l];
                // the columns of both rows increase
                let mut p = l + 1;
                for u in diag[k] + 1..a.row_ptr[k + 1] {
                    while p < end && a.col[p] < a.col[u] {
                        p += 1;
                    }
                    if p < end && a.col[p] == a.col[u] {
                        hits.push([p as u32, l as u32, u as u32]);
                    }
                }
            }
            ends.push(hits.len());
        }
        (ends, hits)
    };
    let blocks = 0..a.n.div_ceil(CHUNK);
    let parts: Vec<_> = blocks
        .into_par_iter()
        .map(|b| part(b * CHUNK..((b + 1) * CHUNK).min(a.n)))
        .collect();
    let total = parts.iter().map(|p| p.1.len()).sum::<usize>();
    u32::try_from(total).ok()?;
    let (mut ptr, mut hits) = (vec![0], Vec::with_capacity(total));
    for (ends, h) in parts {
        let from = hits.len();
        ptr.extend(ends.iter().map(|e| (from + e) as u32));
        hits.extend(h);
    }
    Some((ptr, hits))
}

/// The sweeps of a CSR matrix whose diagonal entries are at `diag`; `None` as [`CsrSweeps::of`].
fn triangles(a: &CsrMatrix, diag: &[usize]) -> Option<Triangles> {
    let sorted = |i: usize| a.col[a.row_ptr[i]..a.row_ptr[i + 1]].windows(2).all(|w| w[0] < w[1]);
    if rayon::current_num_threads() < 2 || a.nnz() >= 1 << 32 || !(0..a.n).into_par_iter().all(sorted) {
        return None;
    }
    Triangles::new(a.n, a.nnz(), |i, before| {
        let range = if before {
            a.row_ptr[i]..diag[i]
        } else {
            diag[i] + 1..a.row_ptr[i + 1]
        };
        range.map(|k| (a.col[k] as u32, k as u32))
    })
}
