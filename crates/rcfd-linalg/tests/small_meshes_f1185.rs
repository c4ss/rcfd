//! F-1185 (ADR 1473, amendment 1), row N2: with 4 threads the sweeps and products of small meshes stay on the calling
//! thread, where waking the others would cost more than they save, and those of a mesh of 50 000 cells do not.

use rcfd_linalg::rows::{FaceRows, LduRows};
use rcfd_linalg::{Ic0, Ilu0, LduAddressing, LduMatrix};
use std::sync::Arc;

/// The Laplacian of a grid, a little of it added to the diagonal.
fn laplacian(n: [usize; 3]) -> LduMatrix {
    let cells = n[0] * n[1] * n[2];
    let (mut lower, mut upper) = (Vec::new(), Vec::new());
    for c in 0..cells {
        let at = [c % n[0], c / n[0] % n[1], c / n[0] / n[1]];
        for (d, step) in [1, n[0], n[0] * n[1]].into_iter().enumerate() {
            if at[d] + 1 < n[d] {
                lower.push(c);
                upper.push(c + step);
            }
        }
    }
    let mut diag = vec![0.1; cells];
    lower.iter().chain(&upper).for_each(|&c| diag[c] += 1.0);
    let off = vec![-1.0; lower.len()];
    LduMatrix {
        addr: Arc::new(LduAddressing { n: cells, lower, upper }),
        diag,
        lower: off.clone(),
        upper: off,
    }
}

#[test]
fn n2_small_meshes_stay_on_the_calling_thread() {
    let pool = rayon::ThreadPoolBuilder::new().num_threads(4).build().unwrap();
    for (n, several) in [([84, 84, 1], false), ([19, 19, 19], false), ([224, 224, 1], true)] {
        let m = laplacian(n);
        pool.install(|| {
            let found = [
                ("sweeps of Ic0", Ic0::new(&m).in_tiles()),
                ("sweeps of Ilu0", Ilu0::new(&m.to_csr()).in_tiles()),
                ("loops by cell", FaceRows::for_short_loops(&m.addr).is_some()),
                ("products of a solve", LduRows::new(&m).is_some()),
            ];
            for (what, on_several) in found {
                assert_eq!(on_several, several, "{what}, {n:?}");
            }
        });
    }
}
