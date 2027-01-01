//! F-1810 (ADR 1866): two blocks of tetrahedra on each other, condensed to the nodes of both faces, with the factor in a file
//! and in memory. M1: the most memory; M2, M3: the sizes against the symbolic phase; T1: the time. Every size is printed.

use rcfd_fem::assemble::stiffness;
use rcfd_fem::builders::tet_box;
use rcfd_fem::{Material, SolidModel};
use rcfd_linalg::factor_file::{FactorFolder, FactorStore};
use rcfd_linalg::sparse_chol::{CondensedAnalysis, CondensedLdlt};
use rcfd_linalg::CsrMatrix;
use std::path::Path;
use std::time::Instant;

/// M1.
const MEMORY: f64 = 0.5;
/// T1.
const TIME: f64 = 2.0;
const PASSES: usize = 20;

/// The stiffness of a block, held at its far side, and its unknowns on the face `z = 0`.
fn block(divisions: [usize; 3], up: bool) -> (CsrMatrix, Vec<usize>) {
    let size = 0.1;
    let low = if up { 0.0 } else { -size };
    let mesh = tet_box([0.0, 0.0, low], [size; 3], divisions).unwrap();
    let z: Vec<f64> = mesh.nodes().iter().map(|p| p[2]).collect();
    let mut model = SolidModel::new(mesh);
    model
        .add_material("all", Material::isotropic_elastic(2.0e11, 0.3, 0.0, 0.0).unwrap())
        .unwrap();
    let k = stiffness(&model).unwrap();
    let far = if up { size } else { -size };
    let mut place = vec![None; k.n];
    let mut n = 0;
    let mut kept = Vec::new();
    for (i, p) in place.iter_mut().enumerate() {
        let z = z[i / 3];
        if (z - far).abs() > 1e-9 {
            if z.abs() < 1e-9 {
                kept.push(n);
            }
            *p = Some(n);
            n += 1;
        }
    }
    let mut t = Vec::new();
    for i in 0..k.n {
        for e in k.row_ptr[i]..k.row_ptr[i + 1] {
            if let (Some(r), Some(c)) = (place[i], place[k.col[e]]) {
                t.push((r, c, k.val[e]));
            }
        }
    }
    (CsrMatrix::from_triplets(n, t), kept)
}

/// Both blocks beside each other; the upper one has other cells along the joint.
fn both(divisions: [usize; 3]) -> (CsrMatrix, Vec<usize>) {
    let [i, j, k] = divisions;
    let (a, mut kept) = block(divisions, false);
    let (b, more) = block([i - 1, j - 1, k], true);
    kept.extend(more.iter().map(|e| e + a.n));
    let mut t = Vec::new();
    for (m, first) in [(&a, 0), (&b, a.n)] {
        for r in 0..m.n {
            t.extend((m.row_ptr[r]..m.row_ptr[r + 1]).map(|e| (first + r, first + m.col[e], m.val[e])));
        }
    }
    (CsrMatrix::from_triplets(a.n + b.n, t), kept)
}

#[test]
fn m1_m2_m3_t1_the_memory_and_the_time_of_a_factor_in_a_file() {
    let (a, kept) = both([26, 26, 18]);
    println!("{} unknowns, {} kept", a.n, kept.len());
    assert!((50_000..=100_000).contains(&a.n), "the size of the row");
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).to_path_buf();
    let in_file = FactorStore::File(FactorFolder {
        path: folder,
        free: |_| None,
    });
    let b: Vec<f64> = (0..a.n).map(|i| ((i * 31) % 97) as f64 - 48.0).collect();
    let mut took = Vec::new();
    for (name, store) in [("memory", FactorStore::Memory), ("file", in_file)] {
        let analysis = CondensedAnalysis::new(&a, &kept).unwrap();
        let used = name == "file";
        let (told, size, small) = (analysis.peak_bytes(used), analysis.file_bytes(), analysis.small_bytes());
        let begun = Instant::now();
        let f = CondensedLdlt::factor_in(analysis, &store).unwrap();
        let made = begun.elapsed().as_secs_f64();
        for _ in 0..PASSES {
            let (c, inner) = f.try_condense(&b).unwrap();
            f.try_expand(inner, &c).unwrap();
        }
        let seconds = begun.elapsed().as_secs_f64();
        println!(
            "{name}: most {} bytes, told {told}; factor {size} and small {small}, matrix at the contacts {}, fronts and pending {}; \
             {made:.2} s to condense, {seconds:.2} s with {PASSES} passes; file {:?}",
            f.peak_bytes(),
            8 * f.schur().len(),
            f.peak_front_bytes(),
            f.in_file()
        );
        assert_eq!(f.peak_bytes(), told, "M3 {name}");
        if let Some((bytes, _)) = f.in_file() {
            assert_eq!(bytes as usize, size, "M2");
        }
        assert_eq!(f.in_file().is_some(), used);
        took.push((f.peak_bytes() as f64, seconds));
    }
    let [memory, time] = [took[1].0 / took[0].0, took[1].1 / took[0].1];
    println!("M1 {memory:.3} (limit {MEMORY}), T1 {time:.3} (limit {TIME})");
    assert!(memory <= MEMORY, "M1: {memory}");
    assert!(time <= TIME, "T1: {time}");
}
