//! Sweeps over the rows of a sparse matrix in their order, on several threads, with the bits of the loop on one thread
//! (F-1185, ADR 1473 D1).
//!
//! A forward sweep computes row `i` from the new values of its neighbours before `i`. Give each row the level
//! `1 + max(level of its neighbours before it)`. The rows are cut into strips of consecutive rows, and each strip into bands
//! of consecutive levels. A row needs only rows of a strip not after its own and of a band not after its own, so a tile
//! (strip, band) may run once the tile before it in its strip and the same band of the strip before are done. Inside a tile
//! the rows run in their order. A backward sweep takes the tiles in the reverse order. Every row does the same operations on
//! the same numbers whatever thread runs it.

use crate::rows::Lists;
use crate::vecops::{each_entry, map_indexed, CHUNK};
use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

/// Entries of the matrix in a tile, on average: several times the cost of handing a value to another core.
const TILE_ENTRIES: usize = 2500;

/// Entries of the matrix in a strip, at most: what the cache of one core holds.
const STRIP_ENTRIES: usize = 200_000;

/// The levels of a band to begin with.
const LONGEST_RUN: usize = 64;

/// Rows in a level, on average, from which tiles can pay: the coarse levels of a hierarchy, near to a chain, have fewer.
const LEAST_ROWS: usize = 8;

/// Levels in a band from which the sweeps of [`crate::Ic0`] pay in tiles. In narrower bands a thread waits for another after
/// every level or two, and tiles took 1.2 to 1.7 times as long as one thread (F-1722, ADR 1787).
pub(crate) const LEAST_WIDTH: usize = 3;

/// The tiles of a matrix pattern.
#[derive(Debug, Clone)]
pub(crate) struct Wave {
    bands: usize,
    /// Levels of a band.
    pub(crate) width: usize,
    /// Threads that find work: more would wait for each other.
    workers: usize,
    /// Rows by strip, band and number.
    order: Vec<u32>,
    /// Tile `(s, q)` is `order[ptr[s * bands + q]..ptr[s * bands + q + 1]]`.
    ptr: Vec<u32>,
}

/// The values a sweep reads and writes from several threads.
pub(crate) struct Shared<'a>(pub(crate) &'a [AtomicU64]);

impl Shared<'_> {
    #[inline(always)]
    pub(crate) fn get(&self, i: usize) -> f64 {
        f64::from_bits(self.0[i].load(Ordering::Relaxed))
    }
    #[inline(always)]
    pub(crate) fn set(&self, i: usize, v: f64) {
        self.0[i].store(v.to_bits(), Ordering::Relaxed);
    }
}

impl Wave {
    /// The tiles for `threads` threads; `None` where they would not pay: one thread, few entries, a chain of rows, or a
    /// pattern in which a neighbour after a row does not have it as a neighbour. `neighbours(i)` are the columns of row `i`.
    pub(crate) fn new<I: Iterator<Item = usize>>(
        n: usize,
        entries: usize,
        threads: usize,
        neighbours: impl Fn(usize) -> I,
    ) -> Option<Wave> {
        if threads < 2 || entries < 8 * TILE_ENTRIES || u32::try_from(n).is_err() {
            return None;
        }
        let mut level = vec![0u32; n];
        let mut levels = 0;
        for half in [0..n / 2, n / 2..n] {
            let end = half.end;
            for i in half {
                let before = neighbours(i).filter(|&j| j < i);
                level[i] = before.map(|j| level[j] + 1).max().unwrap_or(0);
                levels = levels.max(level[i] as usize + 1);
            }
            if levels * LEAST_ROWS > end {
                return None;
            }
        }
        if (0..n).any(|i| neighbours(i).any(|j| j > i && level[j] <= level[i])) {
            return None;
        }
        let strips = (2 * threads).max(entries / STRIP_ENTRIES);
        let strips = strips.min(entries / (4 * TILE_ENTRIES)).max(2);
        let height = n.div_ceil(strips);
        // levels that a strip spans, on average
        let span = level
            .chunks(height)
            .map(|l| (l.iter().max().unwrap() - l.iter().min().unwrap()) as usize + 1)
            .sum::<usize>()
            .div_ceil(strips);
        let per_level = (entries / strips / span).max(1);
        // tiles over the longest chain of tiles, by the levels of a band
        let gain = |w: usize| (strips * span.div_ceil(w)) as f64 / (levels.div_ceil(w) + strips) as f64;
        // a tile holds runs of about `width` consecutive rows, which the memory serves faster than single ones
        let least = TILE_ENTRIES.div_ceil(per_level);
        let mut width = least.max(LONGEST_RUN);
        while width / 2 >= least && gain(width) < threads as f64 {
            width /= 2;
        }
        if gain(width) < 1.5 {
            return None;
        }
        let bands = levels.div_ceil(width);
        let mut ptr = vec![0u32; strips * bands + 1];
        let tile = |i: usize| i / height * bands + level[i] as usize / width;
        for i in 0..n {
            ptr[tile(i) + 1] += 1;
        }
        for t in 0..strips * bands {
            ptr[t + 1] += ptr[t];
        }
        let mut fill = ptr.clone();
        let mut order = vec![0u32; n];
        for i in 0..n {
            let to = &mut fill[tile(i)];
            order[*to as usize] = i as u32;
            *to += 1;
        }
        let workers = threads.min((1.25 * gain(width)).ceil() as usize);
        Some(Wave {
            bands,
            width,
            workers,
            order,
            ptr,
        })
    }

    /// `value(i)` for every row `i`, in the order of the tiles.
    pub(crate) fn by_place(&self, value: impl Fn(usize) -> f64 + Sync + Send) -> Vec<f64> {
        map_indexed(self.order.len(), |p| value(self.order[p] as usize))
    }

    /// Runs `row(p, i, x)` for every row `i`, `p` its place in the order of the tiles, in an order with the results of `0..n` (or of its reverse).
    pub(crate) fn sweep(&self, x: &[AtomicU64], forward: bool, row: impl Fn(usize, usize, &Shared) + Sync) {
        let bands = self.bands;
        let strips = (self.ptr.len() - 1) / bands;
        let x = Shared(x);
        // bands done of each strip, and whether a thread works on it, in the order of the sweep
        let done: Vec<Padded<AtomicUsize>> = (0..strips).map(|_| Padded(AtomicUsize::new(0))).collect();
        let taken: Vec<Padded<AtomicBool>> = (0..strips).map(|_| Padded(AtomicBool::new(false))).collect();
        let limit = |s: usize| {
            if s == 0 {
                bands
            } else {
                done[s - 1].0.load(Ordering::Acquire)
            }
        };
        // every strip before this one is done
        let low = AtomicUsize::new(0);
        let work = |home: usize| {
            let mut own = home;
            let mut idle = 0u32;
            loop {
                let mut left = false;
                let mut found = None;
                let from = low.load(Ordering::Relaxed);
                for s in std::iter::once(own).chain(from..strips) {
                    let d = done[s].0.load(Ordering::Relaxed);
                    if d == bands && s == from {
                        low.fetch_max(s + 1, Ordering::Relaxed);
                    }
                    left |= d < bands;
                    if d < limit(s) && !taken[s].0.load(Ordering::Relaxed) && !taken[s].0.swap(true, Ordering::Acquire)
                    {
                        found = Some(s);
                        break;
                    }
                    if d == 0 && s != own {
                        break; // nor has a later strip a tile to do
                    }
                }
                let Some(s) = found else {
                    if !left {
                        return;
                    }
                    idle += 1;
                    if idle % 256 == 0 {
                        std::thread::yield_now();
                    } else {
                        std::hint::spin_loop();
                    }
                    continue;
                };
                (own, idle) = (s, 0);
                let mut d = done[s].0.load(Ordering::Relaxed);
                loop {
                    let to = limit(s);
                    if d >= to {
                        break;
                    }
                    while d < to {
                        let t = if forward {
                            s * bands + d
                        } else {
                            (strips - 1 - s) * bands + bands - 1 - d
                        };
                        let places = self.ptr[t] as usize..self.ptr[t + 1] as usize;
                        if forward {
                            places.for_each(|p| row(p, self.order[p] as usize, &x));
                        } else {
                            places.rev().for_each(|p| row(p, self.order[p] as usize, &x));
                        }
                        d += 1;
                        done[s].0.store(d, Ordering::Release);
                    }
                }
                taken[s].0.store(false, Ordering::Release);
            }
        };
        let threads = rayon::current_num_threads().min(self.workers);
        rayon::scope(|sc| {
            for t in 1..threads {
                let work = &work;
                sc.spawn(move |_| work(t));
            }
            work(0);
        });
    }
}

/// A value alone on its cache lines.
#[repr(align(128))]
struct Padded<T>(T);

/// The values of a vector, whether a sweep is writing them or not.
pub(crate) trait Values {
    fn value(&self, i: usize) -> f64;
}

impl Values for Shared<'_> {
    #[inline(always)]
    fn value(&self, i: usize) -> f64 {
        self.get(i)
    }
}

impl Values for [f64] {
    #[inline(always)]
    fn value(&self, i: usize) -> f64 {
        self[i]
    }
}

impl Lists {
    /// `v` less the products of the entries at place `p` with `x`, one after the other.
    #[inline(always)]
    pub(crate) fn take(&self, p: usize, val: &[f64], v: f64, x: &(impl Values + ?Sized)) -> f64 {
        let (col, r) = self.row(p);
        col.iter()
            .zip(&val[r])
            .fold(v, |v, (&j, a)| v - a * x.value(j as usize))
    }
}

/// The vector of a sweep, kept from one use to the next.
#[derive(Debug)]
pub(crate) struct Work(Mutex<Vec<AtomicU64>>, usize);

impl Work {
    pub(crate) fn new(n: usize) -> Self {
        Work(Mutex::new((0..n).map(|_| AtomicU64::new(0)).collect()), n)
    }

    /// Room that begins with `v`.
    pub(crate) fn of(v: &[f64]) -> Self {
        let x = v.par_iter().with_min_len(CHUNK).map(|v| AtomicU64::new(v.to_bits()));
        Work(Mutex::new(x.collect()), v.len())
    }

    pub(crate) fn with<R>(&self, f: impl FnOnce(&[AtomicU64]) -> R) -> R {
        match self.0.try_lock() {
            Ok(x) => f(&x),
            // a second use at the same time, perhaps by this very thread while it waits for the first
            Err(_) => f(&(0..self.1).map(|_| AtomicU64::new(0)).collect::<Vec<_>>()),
        }
    }
}

/// The two triangles of a pattern in the order of its tiles: the entries before the diagonal and after it.
#[derive(Debug)]
pub(crate) struct Triangles {
    pub(crate) wave: Wave,
    pub(crate) before: Lists,
    pub(crate) after: Lists,
}

impl Triangles {
    /// `lists(i, true)` are the entries `(column, number)` of row `i` before its diagonal, `lists(i, false)` those after it,
    /// each in the order in which the sweep subtracts them. `None` where [`Wave::new`] gives none.
    pub(crate) fn new<I: Iterator<Item = (u32, u32)> + ExactSizeIterator>(
        n: usize,
        entries: usize,
        lists: impl Fn(usize, bool) -> I + Sync,
    ) -> Option<Self> {
        let wave = Wave::new(n, entries, rayon::current_num_threads(), |i| {
            lists(i, true).chain(lists(i, false)).map(|e| e.0 as usize)
        })?;
        let part = |b: bool| Lists::new(n, |p| wave.order[p] as usize, |i| lists(i, b).len(), |i| lists(i, b));
        let (before, after) = (part(true), part(false));
        Some(Triangles { wave, before, after })
    }
}

/// `z = x`
pub(crate) fn read(x: &[AtomicU64], z: &mut [f64]) {
    each_entry(z, |i, z| *z = f64::from_bits(x[i].load(Ordering::Relaxed)));
}
