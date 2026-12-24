//! ADR 1492 (F-1386): `AmgSettings::dominant_rows_out`, rows whose diagonal outweighs their connections are left out of the
//! coarser levels. The limits are those registered in ADR 1492 before any code.

use rcfd_linalg::{cg, Amg, AmgCache, AmgSettings, CsrMatrix, Preconditioner, SolveControl};

const THREADS: [usize; 5] = [1, 2, 3, 4, 16];

fn set(on: bool) -> AmgSettings {
    AmgSettings {
        dominant_rows_out: on,
        ..AmgSettings::default()
    }
}

/// The matrix of a box of cells with unit connections; `fixed` is added to the diagonal for each side cell at `x = 0`, and
/// `more(i, j)` to that of every cell, `i` its number and `j` its place.
fn grid(n: [usize; 3], fixed: f64, more: impl Fn(usize, [usize; 3]) -> f64) -> CsrMatrix {
    let mut t = Vec::new();
    for z in 0..n[2] {
        for y in 0..n[1] {
            for x in 0..n[0] {
                let i = x + n[0] * (y + n[1] * z);
                let mut d = more(i, [x, y, z]) + if x == 0 { fixed } else { 0.0 };
                for (at, len, step) in [(x, n[0], 1), (y, n[1], n[0]), (z, n[2], n[0] * n[1])] {
                    if at > 0 {
                        t.push((i, i - step, -1.0));
                        d += 1.0;
                    }
                    if at + 1 < len {
                        t.push((i, i + step, -1.0));
                        d += 1.0;
                    }
                }
                t.push((i, i, d));
            }
        }
    }
    CsrMatrix::from_triplets(n[0] * n[1] * n[2], t)
}

/// A plane with a source slope in every seventh cell and in a block of 30 x 30.
fn with_dominant_cells(n: usize) -> CsrMatrix {
    grid([n, n, 1], 2.0, |i, [x, y, _]| {
        let block = (40..70).contains(&x) && (50..80).contains(&y);
        if i % 7 == 0 || block {
            1e3
        } else {
            0.0
        }
    })
}

fn wavy(n: usize, k: usize) -> Vec<f64> {
    (0..n).map(|i| ((i * (2 * k + 3)) as f64 * 0.37).sin() + 0.1).collect()
}

fn entries(m: &Amg) -> Vec<usize> {
    (0..m.n_levels()).map(|l| m.level_operator(l).nnz()).collect()
}

/// CG with the hierarchy to 1e-12 against a chosen solution: iterations and the relative error in the largest norm.
fn solved(a: &CsrMatrix, m: &Amg) -> (usize, f64) {
    let want = wavy(a.n, 1);
    let (mut b, mut x) = (vec![0.0; a.n], vec![0.0; a.n]);
    a.matvec(&want, &mut b);
    let c = SolveControl {
        tol_abs: 0.0,
        tol_rel: 1e-12,
        max_iter: 200,
    };
    let st = cg(a, &b, &mut x, m, &c);
    assert!(st.converged, "{st:?}");
    let largest = |v: &mut dyn Iterator<Item = f64>| v.fold(0.0f64, |m, x| m.max(x.abs()));
    let e = largest(&mut x.iter().zip(&want).map(|(a, b)| a - b)) / largest(&mut want.iter().copied());
    (st.iterations, e)
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

/// Every level, every prolongator and one cycle.
fn all_bits(a: &CsrMatrix, s: AmgSettings) -> Vec<(Vec<usize>, Vec<usize>, Vec<u64>)> {
    let m = Amg::new(a, s);
    let of = |a: &CsrMatrix| (a.row_ptr.clone(), a.col.clone(), bits(&a.val));
    let mut v: Vec<_> = (0..m.n_levels()).map(|l| of(m.level_operator(l))).collect();
    v.extend((0..m.n_levels()).filter_map(|l| m.level_prolongator(l)).map(of));
    let mut z = vec![0.0; a.n];
    m.apply(&wavy(a.n, 2), &mut z);
    v.push((Vec::new(), Vec::new(), bits(&z)));
    v
}

#[test]
fn u1_the_levels_stay_sparse_and_the_solve_converges() {
    let a = with_dominant_cells(120);
    let mut of = [0.0; 2];
    for on in [false, true] {
        let m = Amg::new(&a, set(on));
        let e = entries(&m);
        of[on as usize] = e.iter().sum::<usize>() as f64 / e[0] as f64;
        let (it, err) = solved(&a, &m);
        println!(
            "U1 option {on}: levels {:?}, entries {e:?}, {:.3} of the first; {it} iterations, error {err:.2e}",
            m.level_sizes(),
            of[on as usize]
        );
        assert!(!on || err <= 1e-8, "U1 {err}");
        let coarsest = m.level_sizes()[m.n_levels() - 1];
        assert!(!on || coarsest <= 150, "U7 {coarsest}");
    }
    assert!(of[1] <= 3.0, "U1 {}", of[1]);
}

#[test]
fn u2_the_hierarchy_has_the_same_bits_on_any_number_of_threads() {
    let a = with_dominant_cells(400);
    let at = |n: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(n).build().unwrap();
        pool.install(|| all_bits(&a, set(true)))
    };
    let one = at(1);
    assert!(one.len() > 3);
    for n in THREADS {
        assert!(at(n) == one, "U2: {n} threads, other bits");
    }
}

#[test]
fn u3_without_a_dominant_row_the_option_changes_no_bit() {
    let a = grid([20, 20, 20], 0.5, |_, _| 0.0);
    let (off, on) = (all_bits(&a, set(false)), all_bits(&a, set(true)));
    assert!(off.len() > 3);
    assert!(off == on, "U3: other bits");
}

#[test]
fn u4_a_level_of_dominant_rows_alone_is_solved_by_sweeps() {
    for n in [[20, 20, 1], [60, 50, 1]] {
        let a = grid(n, 0.0, |_, [x, y, _]| {
            let sides = [x == 0, x + 1 == n[0], y == 0, y + 1 == n[1]];
            9.0 * (4 - sides.iter().filter(|s| **s).count()) as f64
        });
        let m = Amg::new(&a, set(true));
        let (it, e) = solved(&a, &m);
        println!(
            "U4 {} rows: levels {:?}, {it} iterations, error {e:.2e}",
            a.n,
            m.level_sizes()
        );
        assert_eq!(m.n_levels(), 1);
        assert!(m.coarse_pivots().is_none(), "U4: a dense factor");
        assert!(e <= 1e-8, "U4 {e}");
    }
}

#[test]
fn u5_the_cycle_is_symmetric() {
    let a = with_dominant_cells(120);
    let m = Amg::new(&a, set(true));
    let dot = |x: &[f64], y: &[f64]| x.iter().zip(y).map(|(a, b)| a * b).sum::<f64>();
    for k in 0..5 {
        let (x, y) = (wavy(a.n, k), wavy(a.n, k + 7));
        let (mut mx, mut my) = (vec![0.0; a.n], vec![0.0; a.n]);
        m.apply(&x, &mut mx);
        m.apply(&y, &mut my);
        let (p, q) = (dot(&x, &my), dot(&y, &mx));
        println!(
            "U5 pair {k}: {p:.6e}, relative difference {:.2e}",
            (p - q).abs() / p.abs()
        );
        assert!((p - q).abs() <= 1e-12 * p.abs(), "U5 {p} {q}");
    }
}

#[test]
fn u6_the_kept_hierarchy_knows_the_option() {
    let a = with_dominant_cells(80);
    let mut c = AmgCache::default();
    let builds = [false, true, true].map(|on| {
        c.get(&a, set(on));
        c.builds()
    });
    assert_eq!(builds, [1, 2, 2]);
}
