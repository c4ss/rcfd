//! F-603 (ADR 0532): interface enrichment of the Craig-Bampton reduction of ADR 0474 by Krylov blocks of `(K_ii, M_ii)`
//! started from the constraint modes (`rcfd_fem::cms`, `CmsOptions::interface_enrichment`). The checks of ADR 0532 with their
//! registered limits (and Amendment 1); every measured number is printed. Every aggregated error is required finite before it
//! is compared.

mod common;
use common::same_bits;
use rcfd_fem::assemble::stiffness_with;
use rcfd_fem::builders::hex_box;
use rcfd_fem::cms::{self, reduce, CmsOptions, ReducedPart};
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::mass::consistent_with;
use rcfd_fem::{Constraint, Load, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::symmetric_eigen;
use rcfd_linalg::CsrMatrix;

/// The registered cutoff (ADR 0474, kept by ADRs 0511 and 0532).
const CUTOFF: f64 = 32964.0;

struct Checks {
    failed: Vec<String>,
}

impl Checks {
    fn new() -> Checks {
        Checks { failed: Vec::new() }
    }
    fn le(&mut self, id: &str, measured: f64, limit: f64) {
        let ok = measured.is_finite() && measured <= limit;
        println!(
            "{id}: {measured:.3e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.failed.push(format!("{id}: {measured:e} > {limit:e}"));
        }
    }
    fn ge(&mut self, id: &str, measured: f64, limit: f64) {
        let ok = measured.is_finite() && measured >= limit;
        println!(
            "{id}: {measured:.3e} (limit >= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.failed.push(format!("{id}: {measured:e} < {limit:e}"));
        }
    }
    fn holds(&mut self, id: &str, ok: bool, detail: &str) {
        println!("{id}: {} ({detail})", if ok { "met" } else { "MISSED" });
        if !ok {
            self.failed.push(format!("{id}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.failed.is_empty(), "{:?}", self.failed);
    }
}

/// Asserts that every entry is finite (an `f64::max` over NaN would hide the failure) and returns the slice.
fn finite<'a>(what: &str, v: &'a [f64]) -> &'a [f64] {
    assert!(v.iter().all(|x| x.is_finite()), "{what}: a non-finite entry");
    v
}

fn steel() -> Material {
    Material::isotropic_elastic(2.1e11, 0.3, 7850.0, 0.0).unwrap()
}

fn clamp(m: &mut SolidModel, set: &str) {
    for c in 0..3 {
        m.add_constraint(Constraint::displacement(set, c, 0.0)).unwrap();
    }
}

fn add_point_set(mesh: &mut SolidMesh, name: &str, p: [f64; 3]) {
    let s: Vec<usize> = (0..mesh.nodes().len()).filter(|&i| mesh.nodes()[i] == p).collect();
    assert_eq!(s.len(), 1, "one node at {p:?}");
    mesh.add_node_set(name, s).unwrap();
}

fn part_a_model() -> SolidModel {
    let mesh = hex_box([0.0; 3], [0.5, 0.1, 0.08], [8, 2, 2]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    clamp(&mut m, "xmin");
    m
}

/// Part B with the corner force `force`.
fn part_b_with(force: [f64; 3]) -> SolidModel {
    let mut mesh = hex_box([0.5, 0.0, 0.0], [0.5, 0.1, 0.08], [8, 2, 2]).unwrap();
    add_point_set(&mut mesh, "corner", [1.0, 0.1, 0.08]);
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    m.add_load(Load::nodal_force("corner", force)).unwrap();
    m
}

fn part_b_model() -> SolidModel {
    part_b_with([1.0, 1.0, 1.0])
}

fn unit(c: usize) -> [f64; 3] {
    let mut f = [0.0; 3];
    f[c] = 1.0;
    f
}

/// The pattern of component `c` of the corner force on B (a vector over B's mesh equations).
fn pattern_b(c: usize) -> Vec<f64> {
    nodal_load_vector(&part_b_with(unit(c)), &[]).unwrap()
}

fn patterns_b() -> Vec<Vec<f64>> {
    (0..3).map(pattern_b).collect()
}

/// The ADR 0474 option.
fn option_0474() -> CmsOptions {
    CmsOptions::new(0).cutoff(CUTOFF).residual_vectors(true).threads(1)
}

/// The ADR 0511 option on B: the ADR 0474 option and the three component patterns.
fn option_b() -> CmsOptions {
    option_0474().load_patterns(patterns_b())
}

fn cutoff_only() -> CmsOptions {
    CmsOptions::new(0).cutoff(CUTOFF).threads(1)
}

fn max_abs(v: &[f64]) -> f64 {
    v.iter().fold(0.0f64, |s, x| s.max(x.abs()))
}

/// E1: the ADR 0474 option and one block (the residual flexibility of the constraint modes).
fn e1() -> CmsOptions {
    option_0474().interface_enrichment(1)
}

/// E2: the ADR 0474 option and two Krylov blocks.
fn e2() -> CmsOptions {
    option_0474().interface_enrichment(2)
}

fn same_part(a: &ReducedPart, b: &ReducedPart) -> bool {
    a == b && same_bits(a.stiffness(), b.stiffness()) && same_bits(a.mass(), b.mass()) && a.to_text() == b.to_text()
}

// ------------------------------------------------------------------------------------------------------------- defaults

/// D7 (c6): the option asked with zero blocks.
#[test]
fn d7_zero_blocks() {
    let mut c = Checks::new();
    let bm = part_b_model();
    for (name, o) in [
        ("m = 5", CmsOptions::new(5).threads(1)),
        ("the ADR 0474 option", option_0474()),
        ("the ADR 0511 option", option_b()),
    ] {
        let plain = reduce(&bm, "xmin", &o).unwrap();
        let zero = reduce(&bm, "xmin", &o.clone().interface_enrichment(0)).unwrap();
        c.holds(
            &format!("D7 {name}: interface_enrichment(0) equals the part without"),
            same_part(&zero, &plain),
            "",
        );
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------------------- the vectors

/// The interior of a part model without constraints (B): the equation of each interior unknown, in the part's order.
fn interior_equations(model: &SolidModel, p: &ReducedPart) -> Vec<usize> {
    let dofs = model.dof_map();
    let n = dofs.n_equations();
    let mut is_b = vec![false; n];
    for b in p.boundary() {
        is_b[dofs.equation(b.node, b.component).unwrap()] = true;
    }
    let interior: Vec<usize> = (0..n).filter(|&e| !is_b[e]).collect();
    assert_eq!(interior.len(), p.n_interior());
    interior
}

/// B's interior blocks recomputed in the test: dense `K_ii` (its Cholesky factor), `M_ii`, `M_ib`.
struct Interior {
    ni: usize,
    nb: usize,
    l: Vec<f64>,
    mii: Vec<f64>,
    mib: Vec<f64>,
}

impl Interior {
    fn of(model: &SolidModel, p: &ReducedPart) -> Interior {
        let k = stiffness_with(model, Some(1)).unwrap();
        let m = consistent_with(model, Some(1)).unwrap();
        let ii = interior_equations(model, p);
        let dofs = model.dof_map();
        let bb: Vec<usize> = p
            .boundary()
            .iter()
            .map(|b| dofs.equation(b.node, b.component).unwrap())
            .collect();
        let dense = |a: &CsrMatrix, rows: &[usize], cols: &[usize]| -> Vec<f64> {
            let mut at = vec![usize::MAX; a.n.max(a.ncols)];
            for (j, &c) in cols.iter().enumerate() {
                at[c] = j;
            }
            let mut d = vec![0.0; rows.len() * cols.len()];
            for (ri, &r) in rows.iter().enumerate() {
                for q in a.row_ptr[r]..a.row_ptr[r + 1] {
                    if at[a.col[q]] != usize::MAX {
                        d[ri * cols.len() + at[a.col[q]]] += a.val[q];
                    }
                }
            }
            d
        };
        let (ni, nb) = (ii.len(), bb.len());
        let kii = dense(&k, &ii, &ii);
        let mut l = vec![0.0; ni * ni];
        for j in 0..ni {
            let mut s = kii[j * ni + j];
            for q in 0..j {
                s -= l[j * ni + q] * l[j * ni + q];
            }
            assert!(s > 0.0, "K_ii positive definite");
            let d = s.sqrt();
            l[j * ni + j] = d;
            for i in j + 1..ni {
                let mut v = kii[i * ni + j];
                for q in 0..j {
                    v -= l[i * ni + q] * l[j * ni + q];
                }
                l[i * ni + j] = v / d;
            }
        }
        Interior {
            ni,
            nb,
            l,
            mii: dense(&m, &ii, &ii),
            mib: dense(&m, &ii, &bb),
        }
    }
    fn solve(&self, b: &[f64]) -> Vec<f64> {
        let (n, l) = (self.ni, &self.l);
        let mut y = b.to_vec();
        for i in 0..n {
            let mut s = y[i];
            for q in 0..i {
                s -= l[i * n + q] * y[q];
            }
            y[i] = s / l[i * n + i];
        }
        for i in (0..n).rev() {
            let mut s = y[i];
            for q in i + 1..n {
                s -= l[q * n + i] * y[q];
            }
            y[i] = s / l[i * n + i];
        }
        y
    }
    fn m(&self, x: &[f64]) -> Vec<f64> {
        let n = self.ni;
        (0..n)
            .map(|r| (0..n).map(|c| self.mii[r * n + c] * x[c]).sum())
            .collect()
    }
    fn mdot(&self, x: &[f64], y: &[f64]) -> f64 {
        x.iter().zip(&self.m(y)).map(|(a, b)| a * b).sum()
    }
    /// The block-1 start vectors `K_ii^{-1} (M_ib e_j + M_ii Psi e_j)` with the part's `Psi`.
    fn block1(&self, p: &ReducedPart) -> Vec<Vec<f64>> {
        let (ni, nb) = (self.ni, self.nb);
        (0..nb)
            .map(|j| {
                let pj: Vec<f64> = (0..ni).map(|r| p.psi()[r * nb + j]).collect();
                let mp = self.m(&pj);
                let g: Vec<f64> = (0..ni).map(|r| self.mib[r * nb + j] + mp[r]).collect();
                self.solve(&g)
            })
            .collect()
    }
    /// The largest relative M-norm of the part of each `x` outside the span of the part's `[Phi, R]` (two projection
    /// passes on the part's M-orthonormal columns).
    fn outside(&self, p: &ReducedPart, xs: &[Vec<f64>]) -> f64 {
        let ni = self.ni;
        let (nm, np) = (p.modes(), p.residual_vectors());
        let mut basis: Vec<Vec<f64>> = (0..nm)
            .map(|k| (0..ni).map(|r| p.phi()[r * nm + k]).collect())
            .collect();
        basis.extend((0..np).map(|k| (0..ni).map(|r| p.residual()[r * np + k]).collect::<Vec<f64>>()));
        let mut worst = 0.0f64;
        for x in xs {
            let own = self.mdot(x, x).sqrt();
            let mut r = x.clone();
            for _pass in 0..2 {
                let mr = self.m(&r);
                let cs: Vec<f64> = basis
                    .iter()
                    .map(|q| q.iter().zip(&mr).map(|(a, b)| a * b).sum())
                    .collect();
                for (q, a) in basis.iter().zip(cs) {
                    for (v, w) in r.iter_mut().zip(q) {
                        *v -= a * w;
                    }
                }
            }
            let e = self.mdot(&r, &r).sqrt() / own;
            assert!(e.is_finite(), "outside: a non-finite ratio");
            worst = worst.max(e);
        }
        worst
    }
}

/// E-P1, E-P2, E-P3, NC-P3 (c1), E-SP, E-TH, E-FP (design).
#[test]
fn e_vectors_of_the_enrichment() {
    let mut c = Checks::new();
    let am = part_a_model();
    let bm = part_b_model();
    let a1 = reduce(&am, "xmax", &e1()).unwrap();
    let b1 = reduce(&bm, "xmin", &e1()).unwrap();
    let a2 = reduce(&am, "xmax", &e2()).unwrap();
    let b2 = reduce(&bm, "xmin", &e2()).unwrap();
    let b0e = reduce(&bm, "xmin", &cutoff_only().interface_enrichment(1)).unwrap();
    let a0e = reduce(&am, "xmax", &cutoff_only().interface_enrichment(1)).unwrap();
    for (name, p, want) in [
        ("E1 A", &a1, 27),
        ("E1 B", &b1, 28),
        ("E2 A", &a2, 54),
        ("E2 B", &b2, 55),
        ("cutoff alone, one block, B", &b0e, 27),
        ("cutoff alone, one block, A", &a0e, 27),
    ] {
        c.holds(
            &format!("E-P1 {name}: {want} vectors"),
            p.residual_vectors() == want,
            &format!("{}", p.residual_vectors()),
        );
    }
    // E-P2: M_qR and M_RR - I.
    for (name, p) in [("E1 A", &a1), ("E1 B", &b1), ("E2 A", &a2), ("E2 B", &b2)] {
        let (nb, nm, np, nr) = (p.n_boundary(), p.modes(), p.residual_vectors(), p.n_reduced());
        let o = nb + nm;
        let mut mq = 0.0f64;
        let mut mrr = 0.0f64;
        for j in 0..np {
            for q in 0..nm {
                mq = mq.max(finite("M_qR", &[p.mass()[(nb + q) * nr + o + j]])[0].abs());
            }
            for k in 0..np {
                let id = if j == k { 1.0 } else { 0.0 };
                mrr = mrr.max((finite("M_RR", &[p.mass()[(o + j) * nr + o + k]])[0] - id).abs());
            }
        }
        c.le(&format!("E-P2 {name}: largest |M_qR|"), mq, 1e-10);
        c.le(&format!("E-P2 {name}: largest |M_RR - I|"), mrr, 1e-10);
        let kq = (0..nm).fold(0.0f64, |m, q| {
            (0..np).fold(m, |m, j| m.max(p.stiffness()[(nb + q) * nr + o + j].abs()))
        });
        println!(
            "record {name}: |K_qR| over the largest K_r entry {:.3e}",
            kq / max_abs(finite("K_r", p.stiffness()))
        );
    }
    // E-P3, NC-P3: the start vectors recomputed in the test against the spans.
    {
        let it = Interior::of(&bm, &b1);
        let starts = it.block1(&b1);
        c.le(
            "E-P3 B E1: block-1 start vectors outside the span of [Phi, R]",
            it.outside(&b1, &starts),
            1e-8,
        );
        let ni = it.ni;
        let np = b2.residual_vectors();
        let block1: Vec<Vec<f64>> = (1..28)
            .map(|k| (0..ni).map(|r| b2.residual()[r * np + k]).collect())
            .collect();
        let starts2: Vec<Vec<f64>> = block1.iter().map(|r| it.solve(&it.m(r))).collect();
        c.le(
            "E-P3 B E2: block-2 start vectors outside the span of [Phi, R]",
            it.outside(&b2, &starts2),
            1e-8,
        );
        c.le(
            "E-P3 B E2: block-1 start vectors outside the span of [Phi, R]",
            it.outside(&b2, &it.block1(&b2)),
            1e-8,
        );
        let c1 = reduce(&bm, "xmin", &option_0474()).unwrap();
        c.ge(
            "NC-P3 B C1: block-1 start vectors outside the span of [Phi, R] without the enrichment",
            it.outside(&c1, &it.block1(&c1)),
            1e-6,
        );
    }
    // E-SP on B, E1 and E2.
    for (name, p) in [("E1 B", &b1), ("E2 B", &b2)] {
        let n = p.n_reduced();
        c.le(
            &format!("E-SP {name}: K_r asymmetry"),
            cms::relative_asymmetry(finite("K_r", p.stiffness()), n),
            1e-13,
        );
        c.le(
            &format!("E-SP {name}: M_r asymmetry"),
            cms::relative_asymmetry(finite("M_r", p.mass()), n),
            1e-13,
        );
        c.le(
            &format!("E-SP {name}: asymmetry before symmetrisation"),
            p.asymmetry(),
            1e-10,
        );
        let e = symmetric_eigen(p.mass(), n).unwrap();
        finite("M_r eigenvalues", &e.values);
        c.ge(
            &format!("E-SP {name}: lambda_min(M_r)/lambda_max(M_r)"),
            e.values[0] / e.values[n - 1],
            1e-12,
        );
    }
    // E-TH: threads 1 and 4.
    {
        let four = reduce(&bm, "xmin", &e2().threads(4)).unwrap();
        let same = same_bits(b2.stiffness(), four.stiffness())
            && same_bits(b2.mass(), four.mass())
            && same_bits(b2.load(), four.load())
            && same_bits(b2.psi(), four.psi())
            && same_bits(b2.phi(), four.phi())
            && same_bits(b2.residual(), four.residual());
        c.holds(
            "E-TH B E2, threads 1 and 4: K_r, M_r, load, Psi, Phi, R bit-identical",
            same,
            "",
        );
    }
    // E-FP: the file.
    {
        let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("sa_cms_enrich");
        std::fs::create_dir_all(&dir).unwrap();
        let text = b2.to_text();
        let path = dir.join("B-E2.part");
        b2.write(&path).unwrap();
        let q = ReducedPart::read(&path).unwrap();
        c.holds(
            "E-FP B E2 written and read: equal, every float in bits, header 2, 55 vectors",
            text.starts_with(&format!("{}\n", cms::FILE_HEADER_2))
                && same_part(&b2, &q)
                && same_bits(b2.residual(), q.residual())
                && q.residual_vectors() == 55,
            &format!("{}", q.residual_vectors()),
        );
    }
    c.finish();
}

// ---------------------------------------------------------------------------------------------------------- frequencies

// ------------------------------------------------------------------------------------------------------------ harmonic

// ------------------------------------------------------------------------------------------------------------- statics
