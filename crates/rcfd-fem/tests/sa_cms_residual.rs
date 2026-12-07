//! F-552 (ADR 0474): the residual vector of a part's interior load and the kept modes chosen by a cutoff, options of the
//! reduction of ADR 0469 (`rcfd_fem::cms`). The checks of ADR 0474 with their registered limits; every measured number is
//! printed.

mod common;
use common::same_bits;
use rcfd_fem::builders::hex_box;
use rcfd_fem::cms::{self, reduce, CmsOptions, ReducedPart};
use rcfd_fem::mass::consistent_with;
use rcfd_fem::{Constraint, Load, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::symmetric_eigen;

/// The registered cutoff (ADR 0474): four times the top of ADR 0469's H1 range.
const CUTOFF: f64 = 32964.0;

struct Checks {
    failed: Vec<String>,
}

impl Checks {
    fn new() -> Checks {
        Checks { failed: Vec::new() }
    }
    fn le(&mut self, id: &str, measured: f64, limit: f64) {
        let ok = measured <= limit;
        println!(
            "{id}: {measured:.3e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.failed.push(format!("{id}: {measured:e} > {limit:e}"));
        }
    }
    fn ge(&mut self, id: &str, measured: f64, limit: f64) {
        let ok = measured >= limit;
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

/// Part A: [0, 0.5], clamped on xmin, interface xmax, no load.
fn part_a_model() -> SolidModel {
    let mesh = hex_box([0.0; 3], [0.5, 0.1, 0.08], [8, 2, 2]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    clamp(&mut m, "xmin");
    m
}

/// Part B: [0.5, 1], free, interface xmin, the corner load.
fn part_b_model() -> SolidModel {
    let mut mesh = hex_box([0.5, 0.0, 0.0], [0.5, 0.1, 0.08], [8, 2, 2]).unwrap();
    add_point_set(&mut mesh, "corner", [1.0, 0.1, 0.08]);
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    m.add_load(Load::nodal_force("corner", [1.0, 1.0, 1.0])).unwrap();
    m
}

/// "The option" of ADR 0474: the registered cutoff and the residual vectors.
fn option() -> CmsOptions {
    CmsOptions::new(0).cutoff(CUTOFF).residual_vectors(true).threads(1)
}

/// Five modes with the residual vectors.
fn m5_vectors() -> CmsOptions {
    CmsOptions::new(5).residual_vectors(true).threads(1)
}

fn m5() -> CmsOptions {
    CmsOptions::new(5).threads(1)
}

fn max_abs(v: &[f64]) -> f64 {
    v.iter().fold(0.0f64, |s, x| s.max(x.abs()))
}

// ------------------------------------------------------------------------------------------------------------- defaults

/// D3 (a5): the option asked but inert.
#[test]
fn d3_option_inert() {
    let mut c = Checks::new();
    let am = part_a_model();
    let plain = reduce(&am, "xmax", &m5()).unwrap();
    let asked = reduce(&am, "xmax", &m5_vectors()).unwrap();
    c.holds(
        "D3 A with residual_vectors(true) (no interior load) equals A without",
        asked == plain && same_bits(asked.stiffness(), plain.stiffness()) && same_bits(asked.mass(), plain.mass()),
        &format!("{} vectors", asked.residual_vectors()),
    );
    c.holds("D3 A writes the same bytes", asked.to_text() == plain.to_text(), "");
    let mut explicit = CmsOptions::new(5).threads(1);
    explicit.residual_vectors = false;
    explicit.cutoff = None;
    let e = reduce(&am, "xmax", &explicit).unwrap();
    c.holds(
        "D3 modes 5 with the options set off equals CmsOptions::new(5)",
        e == plain && e.to_text() == plain.to_text(),
        "",
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------------- the vector

/// O1, O2 (a1), SP2 (a1), T2 (design): the residual vector of B.
#[test]
fn o_sp2_t2_the_residual_vector() {
    let mut c = Checks::new();
    let bm = part_b_model();
    let mass = consistent_with(&bm, Some(1)).unwrap();
    let dofs = bm.dof_map();
    for (name, o) in [("option", option()), ("m = 5 with the vectors", m5_vectors())] {
        let p = reduce(&bm, "xmin", &o).unwrap();
        let (nb, nm, np, nr) = (p.n_boundary(), p.modes(), p.residual_vectors(), p.n_reduced());
        c.holds(&format!("O1 {name}: one vector kept"), np == 1, &format!("{np}"));
        if np != 1 {
            continue;
        }
        let o_r = nb + nm;
        let mq = (0..nm).fold(0.0f64, |m, q| m.max(p.mass()[(nb + q) * nr + o_r].abs()));
        c.le(&format!("O1 {name}: largest |M_qR|"), mq, 1e-10);
        c.le(
            &format!("O1 {name}: |M_RR - 1|"),
            (p.mass()[o_r * nr + o_r] - 1.0).abs(),
            1e-10,
        );
        let kq = (0..nm).fold(0.0f64, |m, q| m.max(p.stiffness()[(nb + q) * nr + o_r].abs()));
        println!(
            "record {name}: |K_qR| over the largest K_r entry {:.3e}; K_RR {:.6e}",
            kq / max_abs(p.stiffness()),
            p.stiffness()[o_r * nr + o_r]
        );
        // O2: R against s - Phi Phi^T M_ii s normalised, recomputed here (B has no constraint: q is the equation).
        let n = dofs.n_equations();
        let mut is_b = vec![false; n];
        for b in p.boundary() {
            is_b[dofs.equation(b.node, b.component).unwrap()] = true;
        }
        let interior: Vec<usize> = (0..n).filter(|&e| !is_b[e]).collect();
        assert_eq!(interior.len(), p.n_interior());
        let full = |v: &[f64]| -> Vec<f64> {
            let mut x = vec![0.0; n];
            for (a, &e) in interior.iter().enumerate() {
                x[e] = v[a];
            }
            x
        };
        let mdot = |x: &[f64], y: &[f64]| -> f64 {
            let mut my = vec![0.0; n];
            mass.matvec(y, &mut my);
            x.iter().zip(&my).map(|(a, b)| a * b).sum()
        };
        let mut r = full(p.static_interior());
        let ni = p.n_interior();
        for k in 0..nm {
            let phik: Vec<f64> = (0..ni).map(|a| p.phi()[a * nm + k]).collect();
            let fk = full(&phik);
            let a = mdot(&fk, &r);
            for (x, y) in r.iter_mut().zip(&fk) {
                *x -= a * y;
            }
        }
        let norm = mdot(&r, &r).sqrt();
        let got = full(&(0..ni).map(|a| p.residual()[a]).collect::<Vec<_>>());
        let d = r.iter().zip(&got).fold(0.0f64, |m, (x, y)| m.max((x / norm - y).abs()));
        c.le(
            &format!("O2 {name}: R against the recomputed vector"),
            d / max_abs(&got),
            1e-8,
        );
        if name == "option" {
            let n = p.n_reduced();
            c.le("SP2 K_r asymmetry", cms::relative_asymmetry(p.stiffness(), n), 1e-13);
            c.le("SP2 M_r asymmetry", cms::relative_asymmetry(p.mass(), n), 1e-13);
            c.le("SP2 asymmetry before symmetrisation", p.asymmetry(), 1e-10);
            let e = symmetric_eigen(p.mass(), n).unwrap();
            c.ge(
                "SP2 lambda_min(M_r)/lambda_max(M_r)",
                e.values[0] / e.values[n - 1],
                1e-12,
            );
            let four = reduce(&bm, "xmin", &option().threads(4)).unwrap();
            let same = same_bits(p.stiffness(), four.stiffness())
                && same_bits(p.mass(), four.mass())
                && same_bits(p.load(), four.load())
                && same_bits(p.psi(), four.psi())
                && same_bits(p.phi(), four.phi())
                && same_bits(p.residual(), four.residual());
            c.holds(
                "T2 threads 1 and 4: K_r, M_r, load, Psi, Phi, R bit-identical",
                same,
                "",
            );
        }
    }
    c.finish();
}

// ---------------------------------------------------------------------------------------------------------- the cutoff

// ------------------------------------------------------------------------------------------------------------- statics

// ------------------------------------------------------------------------------------------------------------ harmonic

// ------------------------------------------------------------------------------------------------------------------ file

/// F3, F4 (format).
#[test]
fn f3_f4_file() {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("sa_cms_residual");
    std::fs::create_dir_all(&dir).unwrap();
    let mut c = Checks::new();
    let b = reduce(&part_b_model(), "xmin", &option()).unwrap();
    let text = b.to_text();
    c.holds(
        "F3 header 2",
        text.starts_with(&format!("{}\n", cms::FILE_HEADER_2)),
        &text[..text.find('\n').unwrap()],
    );
    let path = dir.join("B.part");
    b.write(&path).unwrap();
    let q = ReducedPart::read(&path).unwrap();
    let floats = same_bits(b.stiffness(), q.stiffness())
        && same_bits(b.mass(), q.mass())
        && same_bits(b.load(), q.load())
        && same_bits(b.static_interior(), q.static_interior())
        && same_bits(b.fixed_interface_eigenvalues(), q.fixed_interface_eigenvalues())
        && same_bits(b.psi(), q.psi())
        && same_bits(b.phi(), q.phi())
        && same_bits(b.residual(), q.residual())
        && b.omitted_eigenvalue().map(f64::to_bits) == q.omitted_eigenvalue().map(f64::to_bits)
        && b.asymmetry().to_bits() == q.asymmetry().to_bits();
    c.holds("F3 read back: every float in bits", floats, "");
    c.holds(
        "F3 read back: equal",
        b == q && q.residual_vectors() == 1,
        &format!("{}", q.residual_vectors()),
    );
    let path2 = dir.join("B-again.part");
    q.write(&path2).unwrap();
    c.holds(
        "F3 written again byte-identical",
        std::fs::read(&path).unwrap() == std::fs::read(&path2).unwrap(),
        "",
    );
    let cut = ReducedPart::from_text(&text[..text.len() / 2]);
    c.holds("F3 half file refused", cut.is_err(), &format!("{:?}", cut.err()));
    let one = text.replacen(cms::FILE_HEADER_2, cms::FILE_HEADER, 1);
    let hdr = ReducedPart::from_text(&one);
    c.holds(
        "F3 header 2 replaced by header 1 refused",
        hdr.is_err(),
        &format!("{:?}", hdr.err()),
    );
    let a = reduce(&part_a_model(), "xmax", &m5()).unwrap();
    c.holds(
        "F4 A (m = 5, no option): header 1",
        a.to_text().starts_with(&format!("{}\n", cms::FILE_HEADER)),
        "",
    );
    c.finish();
}
