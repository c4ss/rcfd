//! Kernel bench of ADR 1129 (F-1185): `Ic0::new` and 50 applications, then `Ilu0::new` and 50 applications, on the
//! shape of L1 (`k1`: 5-point operator, 400 x 400) or of L3 (`k3`: 7-point operator, 100^3) of ADR 1096, natural order,
//! faces by owner then neighbour. Prints one line of JSON (id, steps, digest, set-up and run seconds) in the form of
//! `large_mesh_bench`, so that `scripts/speed_bench.py` runs it unchanged.
//!
//! `cargo run -p rcfd-linalg --release --example precond_sweep_bench -- <id> [out_dir]`, `<id>` one of `k1`, `k3`, or
//! `list`; `out_dir` is accepted and not used. The digest is FNV-1a 64 over the bits of the two last results.

use rcfd_linalg::{Ic0, Ilu0, LduAddressing, LduMatrix, Preconditioner};
use std::sync::Arc;
use std::time::Instant;

const APPLIES: usize = 50;

fn grid(nx: usize, ny: usize, nz: usize) -> (usize, Vec<usize>, Vec<usize>) {
    let (mut lower, mut upper) = (Vec::new(), Vec::new());
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let c = x + nx * (y + ny * z);
                for (ok, d) in [(x + 1 < nx, 1), (y + 1 < ny, nx), (z + 1 < nz, nx * ny)] {
                    if ok {
                        lower.push(c);
                        upper.push(c + d);
                    }
                }
            }
        }
    }
    (nx * ny * nz, lower, upper)
}

/// Off-diagonals `-1 -/+ 0.25 w_f` with `w_f` in `[0, 1)` from the face number; diagonal the row's sum plus 0.1.
fn matrix(addr: &Arc<LduAddressing>, sym: bool) -> LduMatrix {
    let nf = addr.lower.len();
    let w = |f: usize| ((f as u64).wrapping_mul(2654435761) % 1000) as f64 / 1000.0;
    let upper: Vec<f64> = (0..nf).map(|f| -1.0 - 0.25 * w(f)).collect();
    let lower: Vec<f64> = if sym {
        upper.clone()
    } else {
        (0..nf).map(|f| -1.0 + 0.25 * w(f)).collect()
    };
    let mut diag = vec![0.1; addr.n];
    for f in 0..nf {
        diag[addr.lower[f]] += upper[f].abs();
        diag[addr.upper[f]] += upper[f].abs();
    }
    LduMatrix {
        addr: addr.clone(),
        diag,
        lower,
        upper,
    }
}

fn fnv(acc: &mut u64, v: &[f64]) {
    for x in v {
        for b in x.to_bits().to_le_bytes() {
            *acc ^= u64::from(b);
            *acc = acc.wrapping_mul(0x0100_0000_01b3);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let id = args.first().map(String::as_str).unwrap_or("list");
    if id == "list" {
        println!("k1 k3");
        return;
    }
    assert!(args.len() <= 2, "options are not accepted: {:?}", &args[2..]);
    let t0 = Instant::now();
    let (n, lower, upper) = match id {
        "k1" => grid(400, 400, 1),
        "k3" => grid(100, 100, 100),
        _ => panic!("unknown benchmark {id}"),
    };
    let addr = Arc::new(LduAddressing { n, lower, upper });
    let (s, a) = (matrix(&addr, true), matrix(&addr, false).to_csr());
    let r: Vec<f64> = (0..n).map(|i| ((i * 7919) % 1000) as f64 / 1000.0 - 0.5).collect();
    let (mut z1, mut z2) = (vec![0.0; n], vec![0.0; n]);
    let t1 = Instant::now();
    let p = Ic0::new(&s);
    for _ in 0..APPLIES {
        p.apply(&r, &mut z1);
    }
    let q = Ilu0::new(&a);
    for _ in 0..APPLIES {
        q.apply(&r, &mut z2);
    }
    let t2 = Instant::now();
    let mut d = 0xcbf2_9ce4_8422_2325;
    fnv(&mut d, &z1);
    fnv(&mut d, &z2);
    println!(
        "{{\"id\": \"{id}\", \"options\": \"\", \"steps\": {APPLIES}, \"digest\": \"{d:016x}\", \"setup_s\": {:.6}, \"run_s\": {:.6}}}",
        (t1 - t0).as_secs_f64(),
        (t2 - t1).as_secs_f64()
    );
}
