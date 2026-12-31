//! F-1671 (ADR 1753): the incomplete factor and the reactions with less memory have the bits they had. A: the factor against
//! the former algorithm, written out here; B: the reactions from the kept rows against those from the whole matrix.

use rcfd_api::solid_case::{SolidCase, SolidSetup};
use rcfd_fem::assemble::stiffness;
use rcfd_fem::constraint::{prescribed_equations, prescribed_rows, reactions, reduce, Prescribed};
use rcfd_fem::solve::node_blocks;
use rcfd_linalg::precond::{ic_fill_pattern, IcBreakdown, IcOptions, IncompleteCholesky, Preconditioner};
use rcfd_linalg::reorder::block_rcm_order;
use rcfd_linalg::CsrMatrix;
use std::collections::BTreeSet;
use std::path::Path;

fn block(element: &str, divisions: [usize; 3], poisson: f64) -> SolidSetup {
    let lengths = divisions.map(|n| 0.01 * n as f64);
    let text = format!(
        "[mesh]\nelement = \"{element}\"\nlengths = {lengths:?}\ndivisions = {divisions:?}\n\n\
         [materials.m]\nyoungs_modulus = 2.0e11\npoisson_ratio = {poisson:?}\n\n\
         [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [constraints.side]\nset = \"ymin\"\ncomponents = [\"y\"]\n\n\
         [loads.pull]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [1.0e6, 2.0e5, 0.0]\n\n\
         [solver]\nmethod = \"cg\"\n"
    );
    let built = SolidCase::parse_toml_in(&text, Path::new(".")).and_then(|c| c.build());
    built.unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

/// The former pattern: the rows below the diagonal of every column with their levels.
fn old_pattern(a: &CsrMatrix, level: usize) -> (Vec<usize>, Vec<usize>) {
    let (mut row_ptr, mut col) = (vec![0], Vec::new());
    let mut below: Vec<Vec<(usize, usize)>> = vec![Vec::new(); a.n];
    let mut lev = vec![usize::MAX; a.n];
    for i in 0..a.n {
        let mut set = BTreeSet::new();
        for &k in a.col[a.row_ptr[i]..a.row_ptr[i + 1]].iter().filter(|&&k| k < i) {
            lev[k] = 0;
            set.insert(k);
        }
        let mut next = set.first().copied();
        while let Some(k) = next {
            for &(j, ljk) in &below[k] {
                let cand = lev[k] + ljk + 1;
                if cand <= level {
                    set.insert(j);
                    lev[j] = lev[j].min(cand);
                }
            }
            next = set.range(k + 1..).next().copied();
        }
        for &k in &set {
            col.push(k);
            below[k].push((i, lev[k]));
            lev[k] = usize::MAX;
        }
        row_ptr.push(col.len());
    }
    (row_ptr, col)
}

struct Old {
    row_ptr: Vec<usize>,
    col: Vec<usize>,
    l: Vec<f64>,
    d: Vec<f64>,
    shift: f64,
    breakdowns: Vec<IcBreakdown>,
}

/// The former factorisation: the values of the matrix stay beside those of the factor.
fn old_factor(a: &CsrMatrix, level: usize, o: &IcOptions) -> Old {
    let n = a.n;
    let (row_ptr, col) = old_pattern(a, level);
    let mut diag = vec![0.0; n];
    let mut low = vec![0.0; col.len()];
    for i in 0..n {
        for k in a.row_ptr[i]..a.row_ptr[i + 1] {
            let j = a.col[k];
            if j == i {
                diag[i] = a.val[k];
            } else if j < i {
                let place = col[row_ptr[i]..row_ptr[i + 1]].binary_search(&j).unwrap();
                low[row_ptr[i] + place] = a.val[k];
            }
        }
    }
    let (mut shift, mut breakdowns) = (o.initial_shift, Vec::new());
    let (mut l, mut d) = (vec![0.0; col.len()], vec![0.0; n]);
    'attempt: for _ in 0..o.max_attempts {
        let mut marker = vec![usize::MAX; n];
        for i in 0..n {
            let row = row_ptr[i]..row_ptr[i + 1];
            row.clone().for_each(|p| marker[col[p]] = p);
            let shifted = (1.0 + shift) * diag[i];
            let mut di = shifted;
            for p in row.clone() {
                let k = col[p];
                let mut s = low[p];
                for q in row_ptr[k]..row_ptr[k + 1] {
                    let mp = marker[col[q]];
                    if mp != usize::MAX && mp < p {
                        s -= l[mp] * d[col[q]] * l[q];
                    }
                }
                let lik = s / d[k];
                l[p] = lik;
                di -= lik * lik * d[k];
            }
            row.for_each(|p| marker[col[p]] = usize::MAX);
            if di.is_nan() || di <= o.pivot_tolerance * shifted {
                breakdowns.push(IcBreakdown {
                    shift,
                    row: i,
                    pivot: di,
                    diagonal: shifted,
                });
                shift = (2.0 * shift).max(o.shift_step);
                continue 'attempt;
            }
            d[i] = di;
        }
        return Old {
            row_ptr,
            col,
            l,
            d,
            shift,
            breakdowns,
        };
    }
    panic!("no shift");
}

impl Old {
    fn apply(&self, r: &[f64]) -> Vec<f64> {
        let mut z = vec![0.0; r.len()];
        for i in 0..r.len() {
            let mut s = r[i];
            for p in self.row_ptr[i]..self.row_ptr[i + 1] {
                s -= self.l[p] * z[self.col[p]];
            }
            z[i] = s;
        }
        for (z, d) in z.iter_mut().zip(&self.d) {
            *z *= 1.0 / d;
        }
        for i in (0..r.len()).rev() {
            for p in self.row_ptr[i]..self.row_ptr[i + 1] {
                z[self.col[p]] -= self.l[p] * z[i];
            }
        }
        z
    }
}

fn bits(x: &[f64]) -> Vec<u64> {
    x.iter().map(|v| v.to_bits()).collect()
}

fn same(name: &str, a: &CsrMatrix, level: usize) -> usize {
    let o = IcOptions::default();
    let (old, new) = (
        old_factor(a, level, &o),
        IncompleteCholesky::with_fill(a, level, &o).unwrap(),
    );
    println!(
        "A {name}, level {level}: {} unknowns, {} entries, shift {:e} after {} breakdowns",
        a.n,
        new.fill_entries(),
        new.shift(),
        new.breakdowns().len()
    );
    assert_eq!(
        ic_fill_pattern(a, level),
        (old.row_ptr.clone(), old.col.clone()),
        "{name} {level}"
    );
    assert_eq!(new.fill_entries(), old.col.len());
    assert_eq!(new.shift().to_bits(), old.shift.to_bits(), "{name} {level}");
    assert_eq!(new.breakdowns(), old.breakdowns, "{name} {level}");
    assert_eq!(new.attempts(), old.breakdowns.len() + 1);
    assert_eq!(bits(new.pivots()), bits(&old.d), "{name} {level}");
    let r: Vec<f64> = (0..a.n).map(|i| (0.7 * i as f64).sin()).collect();
    let mut z = vec![0.0; a.n];
    new.apply(&r, &mut z);
    assert_eq!(bits(&z), bits(&old.apply(&r)), "{name} {level}");
    if level == 0 {
        let zero = IncompleteCholesky::new(a, &o).unwrap();
        zero.apply(&r, &mut z);
        assert_eq!(bits(&z), bits(&old.apply(&r)), "{name} new");
    }
    old.breakdowns.len()
}

#[test]
fn a_the_factor_has_the_bits_it_had() {
    let mut most = 0;
    for (element, divisions, poisson) in [
        ("tet10", [4, 3, 2], 0.3),
        ("tet10", [3, 3, 3], 0.45),
        ("hex8", [6, 4, 4], 0.3),
    ] {
        let s = block(element, divisions, poisson);
        let k = stiffness(&s.model).unwrap();
        let fixed = prescribed_equations(&s.model, &[]).unwrap();
        let system = reduce(&k, &vec![0.0; k.n], &fixed).unwrap();
        let order = block_rcm_order(&system.matrix, &node_blocks(system.free(), &s.model.dof_map()));
        for (name, a) in [
            ("natural", system.matrix.clone()),
            ("node_rcm", system.matrix.permute_symmetric(&order)),
        ] {
            for level in 0..=3 {
                most = most.max(same(&format!("{element} {poisson} {name}"), &a, level));
            }
        }
    }
    assert!(most >= 2, "no matrix broke down more than once");
    // entries stored on one side of the diagonal only, here or there
    let n = 60;
    let mut t: Vec<(usize, usize, f64)> = (0..n).map(|i| (i, i, 6.0 + (i % 3) as f64)).collect();
    for i in 0..n {
        for j in 0..i {
            let v = -0.1 * (1 + (i * j) % 5) as f64;
            match (7 * i + 11 * j) % 23 {
                0 => t.extend([(i, j, v), (j, i, v)]),
                1 => t.push((i, j, v)),
                2 => t.push((j, i, v)),
                _ => {}
            }
        }
    }
    let a = CsrMatrix::from_triplets(n, t);
    for level in 0..=3 {
        same("one-sided", &a, level);
    }
}

#[test]
fn b_the_reactions_have_the_bits_they_had() {
    let s = block("tet10", [4, 3, 2], 0.3);
    let k = stiffness(&s.model).unwrap();
    let pushed: Vec<Prescribed> = (s.model.mesh().node_set("xmax").unwrap().iter())
        .map(|&node| Prescribed {
            node,
            component: 0,
            value: 1e-5,
        })
        .collect();
    let fixed = prescribed_equations(&s.model, &pushed).unwrap();
    assert!(fixed.iter().any(|f| f.1 != 0.0));
    let u: Vec<f64> = (0..k.n).map(|i| 1e-5 * (0.3 * i as f64).cos()).collect();
    let f: Vec<f64> = (0..k.n).map(|i| (0.9 * i as f64).sin()).collect();
    let rows = prescribed_rows(&k, &fixed);
    println!(
        "B {} of {} entries for {} of {} rows",
        rows.nnz(),
        k.nnz(),
        fixed.len(),
        k.n
    );
    let (whole, kept) = (reactions(&k, &u, &f, &fixed), reactions(&rows, &u, &f, &fixed));
    assert_eq!(bits(&whole), bits(&kept));
    assert!(fixed.iter().all(|&(i, _)| whole[i] != 0.0));
}
