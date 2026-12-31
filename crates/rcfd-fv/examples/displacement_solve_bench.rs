//! Where the time of the mesh displacement goes, by number of threads (F-1722, ADR 1787, step 1). The mesh and the motion are
//! those of `moving_compressible_bench` (ADR 1679). One line of JSON per run; the threads are `RAYON_NUM_THREADS`.
//!
//! `cargo run -p rcfd-fv --release --example displacement_solve_bench -- <what> <n>`, `<n>` the cubes along an edge (6 n^3
//! cells) and `<what>` one of
//! - `parts`: the passes of `smooth` made again from the public functions, each part timed;
//! - `whole`: `MovingMesh::points` as a run calls it, on the pool, and on a pool of one thread beside it;
//! - `once`: five steps with a solve in every step, and with one solve per direction of motion, for three methods;
//! - `sweeps` (amendment 1; `<n>` is not used): 100 iterations on several patterns, all on one thread, with the sweeps on one
//!   thread, and with the sweeps in tiles where the solver takes them.

#[allow(dead_code)]
#[path = "../../rcfd-api/examples/moving_compressible_bench.rs"]
mod bench;

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile, Symmetry};
use rcfd_fv::diffusion::laplacian;
use rcfd_fv::gradient::least_squares;
use rcfd_fv::motion_mesh::MovingMesh;
use rcfd_fv::smoothing::SmoothingMethod;
use rcfd_fv::{FvGeometry, VectorField};
use rcfd_linalg::rows::LduRows;
use rcfd_linalg::{cg, inverse_permutation, rcm_order};
use rcfd_linalg::{Ic0, LduAddressing, LduMatrix, LinearOperator, Preconditioner, SolveControl};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

/// The times at which the wall is placed.
const TIMES: [f64; 5] = [0.02, 0.04, 0.06, 0.08, 0.1];

/// Nanoseconds spent.
#[derive(Default)]
struct Clock(AtomicU64);

impl Clock {
    fn time<R>(&self, f: impl FnOnce() -> R) -> R {
        let at = Instant::now();
        let r = f();
        self.0.fetch_add(at.elapsed().as_nanos() as u64, Ordering::Relaxed);
        r
    }
    fn ms(&self) -> f64 {
        self.0.load(Ordering::Relaxed) as f64 * 1e-6
    }
}

/// The product as `cg` makes it, timed.
struct Product<'a>(&'a LduMatrix, Option<LduRows<'a>>, &'a Clock);

impl LinearOperator for Product<'_> {
    fn size(&self) -> usize {
        self.0.addr.n
    }
    fn apply(&self, x: &[f64], y: &mut [f64]) {
        self.2.time(|| match &self.1 {
            Some(rows) => rows.matvec(x, y),
            None => self.0.matvec(x, y),
        });
    }
}

/// The sweeps, timed.
struct Sweeps<'a>(&'a Ic0, &'a Clock);

impl Preconditioner for Sweeps<'_> {
    fn apply(&self, r: &[f64], z: &mut [f64]) {
        self.1.time(|| self.0.apply(r, z));
    }
}

fn fnv(acc: u64, values: impl Iterator<Item = f64>) -> u64 {
    values
        .flat_map(|x| x.to_bits().to_le_bytes())
        .fold(acc, |acc, b| (acc ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

const START: u64 = 0xcbf2_9ce4_8422_2325;

/// The six passes of `smooth` for the shift of `xmax` at `TIMES`, with `gamma = 1`.
fn parts(geom: &FvGeometry, control: &SolveControl) -> String {
    let mesh = &geom.mesh;
    let (n, first) = (geom.n_cells(), geom.n_internal);
    let names = ["assembly", "ic0", "rows", "product", "sweeps", "cg", "gradient"];
    let clocks: [Clock; 7] = Default::default();
    let [assembly, ic0, rows, product, sweeps, whole, gradient] = &clocks;
    let (mut solves, mut iterations, mut digest, mut tiles) = (0, 0, START, false);
    let mut turn = |shift: f64, digest: &mut u64| {
        let mut d = VectorField::uniform("d", geom, vec3::ZERO);
        for p in mesh.patches() {
            let bc: Box<dyn rcfd_fv::bc::Bc> = match p.name.as_str() {
                "xmax" => Box::new(FixedValue(Profile::PerFace(vec![[shift, 0.0, 0.0]; p.faces().len()]))),
                "xmin" => Box::new(FixedValue::vector(vec3::ZERO)),
                _ => Box::new(Symmetry),
            };
            d.set_bc(geom, &p.name, bc).expect("a patch");
        }
        let gamma = vec![1.0; mesh.n_faces()];
        for k in 0..3 {
            let bc = d.boundary_coeffs(geom, k);
            let mut x = vec![0.0; n];
            let mut grad: Option<Vec<Vec3>> = None;
            for _ in 0..6 {
                let m = assembly.time(|| laplacian(geom, &gamma, &bc, grad.as_deref()));
                let before = x.clone();
                let factor = ic0.time(|| Ic0::new(&m.a));
                tiles = factor.in_tiles();
                let by_row = rows.time(|| LduRows::new(&m.a));
                let a = Product(&m.a, by_row, product);
                iterations += whole
                    .time(|| cg(&a, &m.b, &mut x, &Sweeps(&factor, sweeps), control))
                    .iterations;
                solves += 1;
                grad = Some(gradient.time(|| {
                    let own = mesh.owner();
                    let bv: Vec<f64> = bc.iter().enumerate().map(|(i, c)| c.value(x[own[first + i]])).collect();
                    least_squares(geom, &x, &bv)
                }));
                let change = x.iter().zip(&before).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
                if change <= 1e-14 * x.iter().fold(1e-300f64, |a, b| a.max(b.abs())) {
                    break;
                }
            }
            *digest = fnv(*digest, x.iter().copied());
            for (to, x) in d.values.iter_mut().zip(x) {
                to[k] = x;
            }
        }
    };
    // the first turn makes the lists that are kept; it is not counted
    turn(0.01, &mut START.clone());
    for c in &clocks {
        c.0.store(0, Ordering::Relaxed);
    }
    let t0 = Instant::now();
    for t in TIMES {
        turn(-0.1 * (1.0 - (6.0 * t).cos()), &mut digest);
    }
    let total = 1e3 * t0.elapsed().as_secs_f64();
    let turns = TIMES.len() as f64;
    let mut ms = clocks.each_ref().map(|c| c.ms() / turns);
    // what is left of `cg` are its loops over vectors
    ms[5] -= ms[3] + ms[4];
    let names = names.map(|n| if n == "cg" { "vectors" } else { n });
    let list: Vec<String> = names.iter().zip(ms).map(|(n, t)| format!("\"{n}\": {t:.3}")).collect();
    let (solves, iterations) = (solves as f64 / (turns + 1.0), iterations as f64 / (turns + 1.0));
    format!(
        "\"tiles\": {tiles}, \"solves\": {solves:.1}, \"iterations\": {iterations:.1}, \"digest\": \"{digest:016x}\", \"total_ms\": {:.3}, {}",
        total / turns,
        list.join(", ")
    )
}

/// Milliseconds a step, and the digest of the points; `warm` one step before that is not counted.
fn steps(tech: &MovingMesh, warm: bool) -> (f64, u64) {
    if warm {
        tech.points(&bench::pose(0.01)).expect("points");
    }
    let (mut spent, mut digest) = (0.0, START);
    for t in TIMES {
        let at = Instant::now();
        let points = tech.points(&bench::pose(t)).expect("points");
        spent += at.elapsed().as_secs_f64();
        digest = fnv(digest, points.into_iter().flatten());
    }
    (1e3 * spent / TIMES.len() as f64, digest)
}

/// The pairs of neighbours of `nx x ny x nz` boxes.
fn grid(nx: usize, ny: usize, nz: usize) -> (usize, Vec<(usize, usize)>) {
    let mut pairs = Vec::new();
    for i in 0..nx * ny * nz {
        let (x, y, z) = (i % nx, i / nx % ny, i / (nx * ny));
        for (inside, step) in [(x + 1 < nx, 1), (y + 1 < ny, nx), (z + 1 < nz, nx * ny)] {
            if inside {
                pairs.push((i, i + step));
            }
        }
    }
    (nx * ny * nz, pairs)
}

/// The Laplacian of the pairs after cell `i` has become `to[i]`, its faces in the order of a mesh.
fn matrix(n: usize, pairs: &[(usize, usize)], to: impl Fn(usize) -> usize) -> LduMatrix {
    let mut pairs: Vec<_> = pairs.iter().map(|&(a, b)| (to(a), to(b))).collect();
    for p in &mut pairs {
        *p = (p.0.min(p.1), p.0.max(p.1));
    }
    pairs.sort_unstable();
    let (lower, upper): (Vec<_>, Vec<_>) = pairs.into_iter().unzip();
    let mut m = LduMatrix::zeros(Arc::new(LduAddressing { n, lower, upper }));
    m.diag.fill(1e-3);
    for f in 0..m.upper.len() {
        (m.lower[f], m.upper[f]) = (-1.0, -1.0);
        m.diag[m.addr.lower[f]] += 1.0;
        m.diag[m.addr.upper[f]] += 1.0;
    }
    m
}

/// The levels, the levels of a band and the expected gain, by the rule of `wave.rs` worked out again here.
fn expected(m: &LduMatrix, threads: usize) -> (usize, usize, f64) {
    let (n, entries) = (m.addr.n, 2 * m.upper.len() + m.addr.n);
    let mut level = vec![0usize; n];
    for (&l, &u) in m.addr.lower.iter().zip(&m.addr.upper) {
        // the faces come by their lower cell, whose level is final by then
        level[u] = level[u].max(level[l] + 1);
    }
    let levels = level.iter().max().unwrap() + 1;
    let strips = (2 * threads).max(entries / 200_000).min(entries / 10_000).max(2);
    let spans = level
        .chunks(n.div_ceil(strips))
        .map(|l| l.iter().max().unwrap() - l.iter().min().unwrap() + 1);
    let span = spans.sum::<usize>().div_ceil(strips);
    let gain = |w: usize| (strips * span.div_ceil(w)) as f64 / (levels.div_ceil(w) + strips) as f64;
    let least = 2500usize.div_ceil((entries / strips / span).max(1));
    let mut width = least.max(64);
    while width / 2 >= least && gain(width) < threads as f64 {
        width /= 2;
    }
    (levels, width, gain(width))
}

fn sweeps() {
    let threads = rayon::current_num_threads();
    let one = rayon::ThreadPoolBuilder::new().num_threads(1).build().expect("a pool");
    let tets = |n: usize| {
        let mesh = bench::tet_box(n);
        let inner = mesh.owner().iter().zip(mesh.neighbour());
        (mesh.n_cells(), inner.map(|(&a, &b)| (a, b)).collect::<Vec<_>>())
    };
    let shapes = [
        ("sheet 316", grid(316, 316, 1)),
        ("boxes 46", grid(46, 46, 46)),
        ("boxes 60", grid(60, 60, 60)),
        ("tetrahedra 26", tets(26)),
        ("tetrahedra 34", tets(34)),
    ];
    for (name, (n, pairs)) in &shapes {
        for numbering in ["as made", "Cuthill-McKee", "scattered"] {
            let to = match numbering {
                "as made" => (0..*n).collect(),
                "Cuthill-McKee" => {
                    let (lower, upper): (Vec<_>, Vec<_>) = pairs.iter().copied().unzip();
                    inverse_permutation(&rcm_order(*n, &lower, &upper))
                }
                _ => {
                    // a step without a common divisor with n
                    let gcd = |mut a: usize, mut b: usize| {
                        while b > 0 {
                            (a, b) = (b, a % b);
                        }
                        a
                    };
                    let step = (n * 618 / 1000..).find(|&s| gcd(s, *n) == 1).expect("a step");
                    (0..*n).map(|i| i * step % n).collect::<Vec<_>>()
                }
            };
            let m = matrix(*n, pairs, |i| to[i]);
            let b: Vec<f64> = (0..*n).map(|i| (to[i] as f64 * 0.37).sin()).collect();
            let control = SolveControl {
                tol_abs: 0.0,
                tol_rel: 0.0,
                max_iter: 100,
            };
            let solve = |factor: &Ic0| {
                let mut x = vec![0.0; *n];
                let at = Instant::now();
                cg(&m, &b, &mut x, factor, &control);
                (1e3 * at.elapsed().as_secs_f64(), fnv(START, x.into_iter()))
            };
            // made on one thread, a factor has its sweeps on one thread wherever it is used
            let (serial, own) = (one.install(|| Ic0::new(&m)), Ic0::new(&m));
            let mut ms = [const { Vec::new() }; 3];
            let mut digests = Vec::new();
            for _ in 0..3 {
                for (ms, (t, d)) in ms
                    .iter_mut()
                    .zip([one.install(|| solve(&serial)), solve(&serial), solve(&own)])
                {
                    ms.push(t);
                    digests.push(d);
                }
            }
            let [alone, rest, tiles] = ms.map(|mut v| {
                v.sort_by(f64::total_cmp);
                v[1]
            });
            let (levels, width, gain) = expected(&m, threads);
            println!(
                "{{\"what\": \"sweeps\", \"mesh\": \"{name}\", \"numbering\": \"{numbering}\", \"cells\": {n}, \"faces\": {}, \"threads\": {threads}, \"levels\": {levels}, \"width\": {width}, \"gain\": {gain:.3}, \"tiles\": {}, \"one_thread_ms\": {alone:.2}, \"serial_sweeps_ms\": {rest:.2}, \"own_ms\": {tiles:.2}, \"same_bits\": {}}}",
                pairs.len(),
                own.in_tiles(),
                digests.iter().all(|d| *d == digests[0])
            );
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let what = args.next().unwrap_or_default();
    if what == "sweeps" {
        return sweeps();
    }
    let n: usize = args.next().and_then(|a| a.parse().ok()).unwrap_or(9);
    let mesh = bench::tet_box(n);
    let tech = |method| bench::technique(&mesh, method);
    let head = format!(
        "{{\"what\": \"{what}\", \"cells\": {}, \"faces\": {}, \"threads\": {}",
        mesh.n_cells(),
        mesh.n_faces(),
        rayon::current_num_threads()
    );
    match what.as_str() {
        "parts" => {
            let t = tech(SmoothingMethod::Laplacian);
            println!("{head}, {}}}", parts(&t.geom0, &t.control));
        }
        "whole" => {
            let t = tech(SmoothingMethod::Laplacian);
            let (pool, a) = steps(&t, true);
            let one = rayon::ThreadPoolBuilder::new().num_threads(1).build().expect("a pool");
            let (alone, b) = one.install(|| steps(&t, true));
            println!("{head}, \"pool_ms\": {pool:.3}, \"one_thread_ms\": {alone:.3}, \"digest\": \"{a:016x}\", \"same_bits\": {}}}", a == b);
        }
        "once" => {
            for method in [
                SmoothingMethod::Laplacian,
                SmoothingMethod::InverseVolume(1.0),
                SmoothingMethod::InverseDistance(2.0),
            ] {
                let (every, _) = steps(&tech(method), true);
                let mut t = tech(method);
                t.set_one_solve_per_motion(true);
                // the solve of the direction belongs to the first step, so nothing is left out
                let (once, _) = steps(&t, false);
                let (later, _) = steps(&t, false);
                println!("{head}, \"method\": \"{method:?}\", \"every_ms\": {every:.3}, \"once_ms\": {once:.3}, \"later_ms\": {later:.3}, \"unit_solves\": {}, \"unsettled\": {:e}}}", t.unit_solves(), t.unsettled());
            }
        }
        _ => {
            eprintln!("parts, whole, once or sweeps, then the cubes along an edge");
            std::process::exit(2);
        }
    }
}
