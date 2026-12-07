//! F-553 (ADR 0536): reduced parts of ADR 0469 as superelements in an ordinary model (`rcfd_fem::cms::superelement`). The
//! checks of ADR 0536 with their registered limits; every measured number is printed. Every aggregated error must be finite.

use rcfd_core::vec3::Vec3;
use rcfd_fem::beam;
use rcfd_fem::builders::hex_box;
use rcfd_fem::cms::superelement::SuperelementModel;
use rcfd_fem::cms::{reduce, CmsOptions, ReducedPart};
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{BlockProperty, Constraint, ElementKind, FemError, Load, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::{generalized_eigen_dense, ResidualTest};
use rcfd_linalg::CsrMatrix;

struct Checks {
    failed: Vec<String>,
}

impl Checks {
    fn new() -> Checks {
        Checks { failed: Vec::new() }
    }
    /// `measured <= limit` and finite.
    fn le(&mut self, id: &str, measured: f64, limit: f64) {
        let ok = measured.is_finite() && measured <= limit;
        println!(
            "{id}: {measured:.3e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.failed.push(format!("{id}: {measured:e} (limit <= {limit:e})"));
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

/// The largest of `a` and `b`, NaN if either is NaN (so that a NaN reaches the check).
fn nan_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

fn max_abs(v: &[f64]) -> f64 {
    v.iter().fold(0.0, |s, x| nan_max(s, x.abs()))
}

fn rel_err(got: &[f64], want: &[f64]) -> f64 {
    assert_eq!(got.len(), want.len());
    got.iter().zip(want).fold(0.0, |s, (a, b)| nan_max(s, (a - b).abs())) / max_abs(want)
}

fn steel() -> Material {
    Material::isotropic_elastic(2.1e11, 0.3, 7850.0, 0.0).unwrap()
}

/// Which loads a set-up model carries.
#[derive(Clone, Copy, PartialEq)]
enum Case {
    /// The static loads of ADR 0536 (on the part of the model that holds them) and gravity.
    Static,
}

// --------------------------------------------------------------------------------------------------------- set-ups

/// A solid box `[x0, x0 + len] x 0.1 x 0.08`, `nx x 2 x 2`, clamped on `xmin` when `x0 = 0`, with the loads of `case`.
fn solid(x0: f64, len: f64, nx: usize, case: Case) -> SolidModel {
    let mut mesh = hex_box([x0, 0.0, 0.0], [len, 0.1, 0.08], [nx, 2, 2]).unwrap();
    let tip = x0 + len == 1.0;
    if tip {
        let c: Vec<usize> = (0..mesh.nodes().len())
            .filter(|&i| mesh.nodes()[i] == [1.0, 0.1, 0.08])
            .collect();
        assert_eq!(c.len(), 1);
        mesh.add_node_set("corner", c).unwrap();
    }
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    if x0 == 0.0 {
        for c in 0..3 {
            m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
        }
    }
    match case {
        Case::Static => {
            if tip {
                m.add_load(Load::traction("xmax", [1.0e6, 2.0e6, -3.0e6])).unwrap();
            }
            m.add_load(Load::gravity([0.0, -9.81, -9.81])).unwrap();
        }
    }
    m
}

type Build = fn(f64, f64, usize, Case) -> SolidModel;

/// One family of set-ups: its builder, the element counts of the full model, the interfaces of the halves and the
/// registered tolerances.
struct Family {
    build: Build,
    n_full: usize,
    iface_a: &'static str,
    iface_b: &'static str,
}

const SOLID: Family = Family {
    build: solid,
    n_full: 16,
    iface_a: "xmax",
    iface_b: "xmin",
};
const BEAM: Family = Family {
    build: beam_line,
    n_full: 16,
    iface_a: "xl",
    iface_b: "x0",
};

impl Family {
    fn full(&self, case: Case) -> SolidModel {
        (self.build)(0.0, 1.0, self.n_full, case)
    }
    fn half_a(&self, case: Case) -> SolidModel {
        (self.build)(0.0, 0.5, self.n_full / 2, case)
    }
    fn half_b(&self, case: Case) -> SolidModel {
        (self.build)(0.5, 0.5, self.n_full / 2, case)
    }
}

/// Arrangement I (A reduced, B the host) or II (A the host, B reduced).
#[derive(Clone, Copy, PartialEq)]
enum Arr {
    I,
    II,
}

impl Arr {
    fn tag(self) -> &'static str {
        match self {
            Arr::I => "I",
            Arr::II => "II",
        }
    }
}

/// The part's model, the reduced part and the host of an arrangement (the loads of `case`).
fn arrangement(f: &Family, arr: Arr, case: Case, modes: Option<usize>) -> (SolidModel, ReducedPart, SolidModel) {
    let (pm, iface, host) = match arr {
        Arr::I => (f.half_a(case), f.iface_a, f.half_b(case)),
        Arr::II => (f.half_b(case), f.iface_b, f.half_a(case)),
    };
    let m = match modes {
        Some(m) => m,
        None => reduce(&pm, iface, &CmsOptions::new(0).threads(1)).unwrap().n_interior(),
    };
    let part = reduce(&pm, iface, &CmsOptions::new(m).threads(1)).unwrap();
    (pm, part, host)
}

fn combined(host: SolidModel, part: ReducedPart) -> SuperelementModel {
    let mut s = SuperelementModel::new(host).unwrap();
    assert_eq!(s.add_part(part).unwrap(), 0);
    s
}

fn modal_opts() -> ModalOptions {
    ModalOptions::new(8)
        .tolerance(1e-12)
        .residual_test(ResidualTest::Backward)
        .threads(1)
}

fn omegas(values: &[f64]) -> Vec<f64> {
    values.iter().map(|l| l.signum() * l.abs().sqrt()).collect()
}

fn full_omegas(f: &Family) -> Vec<f64> {
    omegas(
        &modal_analysis(&f.full(Case::Static), &modal_opts())
            .unwrap()
            .eigenvalues,
    )
}

// ------------------------------------------------------------------------------------------------------------- statics

// --------------------------------------------------------------------------------------------------------------- modal

/// AM1 (c3): every fixed-interface mode kept.
#[test]
fn am1_every_mode_kept_is_exact() {
    let mut c = Checks::new();
    let wf = full_omegas(&SOLID);
    for arr in [Arr::I, Arr::II] {
        let (_, part, host) = arrangement(&SOLID, arr, Case::Static, None);
        let ni = part.n_interior();
        let s = combined(host, part);
        let w = omegas(&s.modal_analysis(&modal_opts()).unwrap().eigenvalues);
        let e = (0..8).fold(0.0, |m, k| nan_max(m, (w[k] / wf[k] - 1.0).abs()));
        c.le(&format!("AM1 {} m = n_i = {ni}", arr.tag()), e, 1e-8);
    }
    c.finish();
}

fn dense(a: &CsrMatrix) -> Vec<f64> {
    let n = a.n;
    let mut d = vec![0.0; n * n];
    for r in 0..n {
        for k in a.row_ptr[r]..a.row_ptr[r + 1] {
            d[r * n + a.col[k]] = a.val[k];
        }
    }
    d
}

/// C1 (design): the subspace solution of the combined pencil against its dense eigen-solution.
#[test]
fn c1_subspace_against_dense() {
    let mut c = Checks::new();
    let (_, part, host) = arrangement(&SOLID, Arr::I, Case::Static, Some(5));
    let s = combined(host, part);
    let mats = s.matrices(Some(1)).unwrap();
    let n = mats.stiffness.n;
    let d = generalized_eigen_dense(&dense(&mats.stiffness), &dense(&mats.mass), n).unwrap();
    let sub = s.modal_analysis(&modal_opts()).unwrap();
    let e = (0..8).fold(0.0, |m, k| nan_max(m, (sub.eigenvalues[k] / d.values[k] - 1.0).abs()));
    c.le(&format!("C1 (n = {n})"), e, 1e-9);
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------ harmonic

// ------------------------------------------------------------------------------------------------------------ refusals

fn refused<T: std::fmt::Debug>(r: Result<T, FemError>, needle: &str) -> (bool, String) {
    match r {
        Err(e) => {
            let s = format!("{e}");
            (s.contains(needle), s)
        }
        Ok(v) => (false, format!("taken: {v:?}")),
    }
}

/// X1 to X4 (refusals).
#[test]
fn x_refusals() {
    let mut c = Checks::new();
    let part_a = reduce(&SOLID.half_a(Case::Static), "xmax", &CmsOptions::new(5).threads(1)).unwrap();
    // X1: the host's interface nodes shifted by 1e-3 in x.
    let shifted = solid(0.501, 0.499, 8, Case::Static);
    let mut s = SuperelementModel::new(shifted).unwrap();
    let (ok, msg) = refused(s.add_part(part_a.clone()), "host nodes within");
    c.holds("X1 no host node at the position", ok, &msg);
    // X2: a beam part at a solid node.
    let beam_a = reduce(&BEAM.half_a(Case::Static), "xl", &CmsOptions::new(5).threads(1)).unwrap();
    let mut cube = SolidModel::new(hex_box([0.5, 0.0, 0.0], [0.5, 0.1, 0.08], [1, 1, 1]).unwrap());
    cube.add_material("all", steel()).unwrap();
    let mut s = SuperelementModel::new(cube).unwrap();
    let (ok, msg) = refused(s.add_part(beam_a), "component 3 of node");
    c.holds("X2 a component missing on the host node", ok, &msg);
    // X3: the interface fixed in the host.
    let mut hb = SOLID.half_b(Case::Static);
    for k in 0..3 {
        hb.add_constraint(Constraint::displacement("xmin", k, 0.0)).unwrap();
    }
    let mut s = SuperelementModel::new(hb).unwrap();
    let (ok, msg) = refused(s.add_part(part_a.clone()), "is fixed or the dependent");
    c.holds("X3 a host interface unknown fixed", ok, &msg);
    // X4: a non-zero prescribed value in the host.
    let mut hb = SOLID.half_b(Case::Static);
    hb.add_constraint(Constraint::displacement("xmax", 0, 1e-3)).unwrap();
    let (ok, msg) = refused(SuperelementModel::new(hb), "zero values only");
    c.holds("X4 a non-zero constraint value", ok, &msg);
    c.finish();
}

// -------------------------------------------------------------------------------------------------------------- design

/// Z1: the wrapper without a part against the ordinary static solve.
#[test]
fn z1_no_part_equals_the_static_solve() {
    let mut c = Checks::new();
    let mut hb = SOLID.half_b(Case::Static);
    for k in 0..3 {
        hb.add_constraint(Constraint::displacement("xmin", k, 0.0)).unwrap();
    }
    let want = solve_static(&hb, &StaticOptions::default()).unwrap();
    let s = SuperelementModel::new(hb).unwrap();
    let got = s.solve_static(Some(1)).unwrap();
    c.le("Z1", rel_err(&got.host_displacement, want.displacement_values()), 1e-10);
    c.finish();
}

/// T1: the combined matrices do not depend on the threads.
#[test]
fn t1_threads_bit_identical() {
    let mut c = Checks::new();
    let (_, part, host) = arrangement(&SOLID, Arr::I, Case::Static, Some(5));
    let s = combined(host, part);
    let a = s.matrices(Some(1)).unwrap();
    let b = s.matrices(Some(4)).unwrap();
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let same = a.stiffness.row_ptr == b.stiffness.row_ptr
        && a.stiffness.col == b.stiffness.col
        && bits(&a.stiffness.val) == bits(&b.stiffness.val)
        && a.mass.col == b.mass.col
        && bits(&a.mass.val) == bits(&b.mass.val)
        && bits(&a.load) == bits(&b.load);
    c.holds("T1 threads 1 and 4", same, "K, M, f");
    c.finish();
}

/// A Beam2 line on `[x0, x0 + len]`, `n` elements, the section of ADR 0536, clamped at x = 0 when `x0 = 0`, the static loads.
fn beam_line(x0: f64, len: f64, n: usize, _case: Case) -> SolidModel {
    let nodes: Vec<Vec3> = (0..=n).map(|i| [x0 + len * i as f64 / n as f64, 0.0, 0.0]).collect();
    let mut mesh = SolidMesh::new(nodes).unwrap();
    let conn: Vec<usize> = (0..n).flat_map(|i| [i, i + 1]).collect();
    mesh.add_block(ElementKind::Beam2, conn).unwrap();
    let s = beam::rectangle_section(0.1, 0.08, 9.2e-6, 5.0 / 6.0).unwrap();
    mesh.set_block_property(0, BlockProperty::beam(s, [0.0, 1.0, 0.0]).unwrap())
        .unwrap();
    mesh.add_element_set("all", (0..n).collect()).unwrap();
    mesh.add_node_set("x0", vec![0]).unwrap();
    mesh.add_node_set("xl", vec![n]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    if x0 == 0.0 {
        for c in 0..6 {
            m.add_constraint(Constraint::displacement("x0", c, 0.0)).unwrap();
        }
    }
    if x0 + len == 1.0 {
        m.add_load(Load::nodal_force("xl", [1.0e3, 2.0e3, -3.0e3])).unwrap();
        m.add_load(Load::nodal_moment("xl", [10.0, 20.0, -30.0])).unwrap();
    }
    m.add_load(Load::gravity([0.0, -9.81, -9.81])).unwrap();
    m
}
