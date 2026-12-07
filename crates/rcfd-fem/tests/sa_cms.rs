//! F-430 (ADR 0469): static condensation and the Craig-Bampton reduction (`rcfd_fem::cms`). The checks of ADR 0469 with
//! their registered limits; every measured number is printed.

mod common;
use common::same_bits;
use rcfd_fem::builders::hex_box;
use rcfd_fem::cms::{reduce, CmsOptions, ReducedPart};
use rcfd_fem::{Constraint, Load, Material, SolidMesh, SolidModel};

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

/// The node at `p` (bit-equal coordinates) as a one-node set.
fn add_point_set(mesh: &mut SolidMesh, name: &str, p: [f64; 3]) {
    let s: Vec<usize> = (0..mesh.nodes().len()).filter(|&i| mesh.nodes()[i] == p).collect();
    assert_eq!(s.len(), 1, "one node at {p:?}");
    mesh.add_node_set(name, s).unwrap();
}

/// The small model S of ADR 0469 with the node set `mid` (x = 0.2).
fn small() -> SolidModel {
    let mut mesh = hex_box([0.0; 3], [0.4, 0.1, 0.08], [4, 2, 2]).unwrap();
    let mid: Vec<usize> = (0..mesh.nodes().len())
        .filter(|&i| (mesh.nodes()[i][0] - 0.2).abs() < 1e-12)
        .collect();
    assert_eq!(mid.len(), 9);
    mesh.add_node_set("mid", mid).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    clamp(&mut m, "xmin");
    m.add_load(Load::traction("xmax", [1.0e6, 2.0e6, -3.0e6])).unwrap();
    m.add_load(Load::gravity([0.0, -9.81, -9.81])).unwrap();
    m
}

/// Part A: [0, 0.5], clamped on xmin, interface xmax.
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

/// The free part R.
fn free_part_model() -> SolidModel {
    let mesh = hex_box([0.0; 3], [0.2, 0.1, 0.08], [4, 2, 2]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    m
}

fn opts(modes: usize) -> CmsOptions {
    CmsOptions::new(modes).threads(1)
}

fn bar_parts(modes: usize) -> (ReducedPart, ReducedPart) {
    let a = reduce(&part_a_model(), "xmax", &opts(modes)).unwrap();
    let b = reduce(&part_b_model(), "xmin", &opts(modes)).unwrap();
    (a, b)
}

fn omegas_of(values: &[f64]) -> Vec<f64> {
    values.iter().map(|l| l.signum() * l.abs().sqrt()).collect()
}

// ------------------------------------------------------------------------------------------------------------- statics

// ------------------------------------------------------------------------------------------------------------ all modes

// ------------------------------------------------------------------------------------------------------------------ bar

// ------------------------------------------------------------------------------------- symmetry, mass, rigid motions

fn rigid_ratio(p: &ReducedPart) -> (f64, f64) {
    let v = p.eigen().unwrap().values;
    let l7 = v[6];
    let worst = v[..6].iter().fold(0.0f64, |m, l| m.max((l.abs() / l7).sqrt()));
    (worst, l7)
}

/// R1 (a10): the free part R keeps six zero frequencies; record R' (part B, free).
#[test]
fn r1_free_part_rigid_motions() {
    let mut c = Checks::new();
    let r = reduce(&free_part_model(), "xmin", &opts(5)).unwrap();
    let (worst, l7) = rigid_ratio(&r);
    c.holds("R1 lambda_7 > 0", l7 > 0.0, &format!("{l7:e}"));
    c.le("R1 largest |f_k|/f_7, k <= 6", worst, 1e-6);
    let b = reduce(&part_b_model(), "xmin", &opts(5)).unwrap();
    let (wb, lb) = rigid_ratio(&b);
    println!("record R': part B free, largest |f_k|/f_7 = {wb:.3e}, lambda_7 = {lb:e}");
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------- harmonic

// ------------------------------------------------------------------------------------------------------------------ file

/// F1, F2 (a12).
#[test]
fn f_file_round_trip() {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("sa_cms");
    std::fs::create_dir_all(&dir).unwrap();
    let mut c = Checks::new();
    let (a, _) = bar_parts(5);
    let r = reduce(&free_part_model(), "xmin", &opts(5)).unwrap();
    for (name, p) in [("A", a), ("R", r)] {
        let path = dir.join(format!("{name}.part"));
        p.write(&path).unwrap();
        let q = ReducedPart::read(&path).unwrap();
        let floats = same_bits(p.stiffness(), q.stiffness())
            && same_bits(p.mass(), q.mass())
            && same_bits(p.load(), q.load())
            && same_bits(p.static_interior(), q.static_interior())
            && same_bits(p.fixed_interface_eigenvalues(), q.fixed_interface_eigenvalues())
            && same_bits(p.psi(), q.psi())
            && same_bits(p.phi(), q.phi())
            && p.omitted_eigenvalue().map(f64::to_bits) == q.omitted_eigenvalue().map(f64::to_bits)
            && p.asymmetry().to_bits() == q.asymmetry().to_bits()
            && p.boundary()
                .iter()
                .zip(q.boundary())
                .all(|(x, y)| x.node == y.node && x.component == y.component && same_bits(&x.position, &y.position));
        let ints = p.boundary().len() == q.boundary().len()
            && p.modes() == q.modes()
            && p.n_interior() == q.n_interior()
            && p == q;
        c.holds(&format!("F1 {name} floats bit-equal"), floats, "");
        c.holds(&format!("F1 {name} integers equal"), ints, "");
        let path2 = dir.join(format!("{name}-again.part"));
        q.write(&path2).unwrap();
        let same_file = std::fs::read(&path).unwrap() == std::fs::read(&path2).unwrap();
        c.holds(&format!("F1 {name} file written again byte-identical"), same_file, "");
        let text = std::fs::read_to_string(&path).unwrap();
        let cut = ReducedPart::from_text(&text[..text.len() / 2]);
        c.holds(
            &format!("F2 {name} half file refused"),
            cut.is_err(),
            &format!("{:?}", cut.err()),
        );
        let other = text.replacen("rcfd-cms-part 1", "rcfd-cms-part 2", 1);
        let hdr = ReducedPart::from_text(&other);
        c.holds(
            &format!("F2 {name} header 2 refused"),
            hdr.is_err(),
            &format!("{:?}", hdr.err()),
        );
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------ refusals

// ------------------------------------------------------------------------------------------------------ paths, threads

/// C1: the subspace path against the dense path.
#[test]
fn c1_subspace_and_dense_paths_agree() {
    let s = small();
    let d = reduce(&s, "xmax", &opts(5)).unwrap();
    let p = reduce(&s, "xmax", &opts(5).dense_limit(0)).unwrap();
    let mut c = Checks::new();
    let mut worst = 0.0f64;
    for (x, y) in d
        .fixed_interface_eigenvalues()
        .iter()
        .zip(p.fixed_interface_eigenvalues())
    {
        worst = worst.max((x / y - 1.0).abs());
    }
    worst = worst.max((d.omitted_eigenvalue().unwrap() / p.omitted_eigenvalue().unwrap() - 1.0).abs());
    c.le("C1 fixed-interface eigenvalues", worst, 1e-9);
    let fd = omegas_of(&d.eigen().unwrap().values);
    let fp = omegas_of(&p.eigen().unwrap().values);
    let wf = fd.iter().zip(&fp).fold(0.0f64, |m, (x, y)| m.max((x / y - 1.0).abs()));
    c.le("C1 frequencies of the part", wf, 1e-9);
    c.finish();
}

/// T1: 1 and 4 threads give the same bits.
#[test]
fn t1_threads_bit_identical() {
    let m = part_a_model();
    let one = reduce(&m, "xmax", &CmsOptions::new(5).threads(1)).unwrap();
    let four = reduce(&m, "xmax", &CmsOptions::new(5).threads(4)).unwrap();
    let mut c = Checks::new();
    let same = same_bits(one.stiffness(), four.stiffness())
        && same_bits(one.mass(), four.mass())
        && same_bits(one.load(), four.load())
        && same_bits(one.psi(), four.psi())
        && same_bits(one.phi(), four.phi());
    c.holds("T1 K_r, M_r, load, Psi, Phi bit-identical", same, "");
    c.finish();
}
