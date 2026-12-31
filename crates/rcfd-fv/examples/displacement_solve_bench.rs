//! Where the time of the mesh displacement goes, by number of threads (F-1722, ADR 1787, step 1). The mesh and the motion are
//! those of `moving_compressible_bench` (ADR 1679). One line of JSON per run; the threads are `RAYON_NUM_THREADS`.
//!
//! `cargo run -p rcfd-fv --release --example displacement_solve_bench -- <what> <n>`, `<n>` the cubes along an edge (6 n^3
//! cells) and `<what>` one of
//! - `parts`: the passes of `smooth` made again from the public functions, each part timed;
//! - `whole`: `MovingMesh::points` as a run calls it, on the pool, and on a pool of one thread beside it;
//! - `once`: five steps with a solve in every step, and with one solve per direction of motion, for three methods.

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
use rcfd_linalg::{cg, Ic0, LduMatrix, LinearOperator, Preconditioner, SolveControl};
use std::sync::atomic::{AtomicU64, Ordering};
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

fn main() {
    let mut args = std::env::args().skip(1);
    let what = args.next().unwrap_or_default();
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
            eprintln!("parts, whole or once, then the cubes along an edge");
            std::process::exit(2);
        }
    }
}
