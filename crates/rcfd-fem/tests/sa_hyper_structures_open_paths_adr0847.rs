//! F-666 (ADR 0847): a hyperelastic material on Beam2, Shell4 and Shell3 elements by default, on the paths that ADR 0746
//! opened and no registration had run: the whirl, the Campbell tables, the full rotor, the cms assembly and the
//! superelement, beam warping. Each against the isotropic twin of the same small-strain moduli (checks WH, WS, CA, CS,
//! FR, AS, SE, BW), the refusals for every material (N), the controls with the perturbed twin (C) and the removal of the
//! copy of the setting in `rotating.rs` (D). The builders are copies of `sa_hyper_structures_default_adr0746.rs` (ADR 0746,
//! ADR 0593 D3) and of the wheel sector W of ADR 0744; "by default" means the setter is never called on the model. Every
//! value is printed; a non-finite value, an error where a result is expected or a loss of stiffness is a miss.

use rcfd_core::vec3::Vec3;
use rcfd_fem::beam;
use rcfd_fem::beam_warping::{self, Warping, WarpingSection};
use rcfd_fem::buckling::BucklingOptions;
use rcfd_fem::cms::superelement::SuperelementModel;
use rcfd_fem::cms::{reduce, Assembly, CmsOptions};
use rcfd_fem::cyclic::{full_rotor, modal_analysis_harmonic, FullRotor};
use rcfd_fem::geometric::Prestress;
use rcfd_fem::mat_hyper;
use rcfd_fem::material::HyperelasticEnergy;
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::model::CyclicOptions;
use rcfd_fem::rotating::{
    CampbellTable, HarmonicSpeedModes, RotatingOptions, RotatingPart, RotatingSector, SpeedModes, WhirlCampbell,
    WhirlModes, WhirlSpeedModes,
};
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{BeamSection, BlockProperty, Constraint, ElementKind, Load, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use std::f64::consts::PI;

/// Measured values against their limits; every value is printed; a non-finite value is a miss; the test fails at the end if
/// any missed.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value <= limit;
        println!(
            "{name}: {value:.6e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} not <= {limit:e}"));
        }
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value > limit;
        println!(
            "{name}: {value:.6e} (expected > {limit:e}) {}",
            if ok { "as expected" } else { "NOT AS EXPECTED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} not > {limit:e}"));
        }
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn miss(&mut self, name: &str, detail: &str) {
        println!("{name}: {detail} MISSED");
        self.0.push(format!("{name}: {detail}"));
    }
    /// `at_most` for an acceptance row, `above` for a control.
    fn row(&mut self, name: &str, value: f64, control: bool) {
        if control {
            self.above(name, value, CONTROL);
        } else {
            self.at_most(name, value, LIMIT);
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

// ----------------------------------------------------------------------------------------------- materials (D2)

const RHO: f64 = 1000.0;
const LIMIT: f64 = 1e-10;
const CONTROL: f64 = 1e-8;

fn nhc() -> HyperelasticEnergy {
    HyperelasticEnergy::neo_hookean(1e6, 1e7).unwrap()
}
fn nhc_perturbed() -> HyperelasticEnergy {
    HyperelasticEnergy::neo_hookean(1e6 * (1.0 + 1e-6), 1e7).unwrap()
}
/// The isotropic twin of an energy: `E = 9 K G / s`, `nu = (3K - 2G) / (2 s)`, `s = 3K + G` (ADR 0584 D2).
fn twin_of(e: &HyperelasticEnergy) -> Material {
    let (g, k) = mat_hyper::small_strain_moduli(e);
    let s = 3.0 * k + g;
    Material::isotropic_elastic(9.0 * k * g / s, (3.0 * k - 2.0 * g) / (2.0 * s), RHO, 0.0).unwrap()
}

/// The material of a model.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Which {
    /// The hyperelastic material by default: the setter is never called.
    Hyper,
    /// The hyperelastic material with `set_hyperelastic_structures(true)` (D).
    HyperSet,
    /// The isotropic twin.
    Twin,
    /// The twin of the perturbed energy (C).
    Perturbed,
}

fn material(w: Which) -> Material {
    match w {
        Which::Hyper | Which::HyperSet => Material::hyperelastic(nhc(), RHO).unwrap(),
        Which::Twin => twin_of(&nhc()),
        Which::Perturbed => twin_of(&nhc_perturbed()),
    }
}

/// A new model on `mesh` with the material on the element set `all`; the setter only for `HyperSet`.
fn model_on(mesh: SolidMesh, w: Which) -> SolidModel {
    let mut m = SolidModel::new(mesh);
    m.add_material("all", material(w)).unwrap();
    if w == Which::HyperSet {
        m.set_hyperelastic_structures(true);
    }
    m
}

fn clamp(m: &mut SolidModel, set: &str) {
    for c in 0..6 {
        m.add_constraint(Constraint::displacement(set, c, 0.0)).unwrap();
    }
}

fn modal_opts(n: usize) -> ModalOptions {
    ModalOptions::new(n).residual_test(ResidualTest::Backward)
}

// ----------------------------------------------------------------------------------------------- set-ups (D3)

/// Beam B of ADR 0584 D3 on the nodes `x = i / 10`, `i = i0 ..= i1`; node sets `first`, `last`.
fn beam_mesh(i0: usize, i1: usize) -> SolidMesh {
    let nodes: Vec<Vec3> = (i0..=i1).map(|i| [i as f64 / 10.0, 0.0, 0.0]).collect();
    let n = i1 - i0;
    let mut mesh = SolidMesh::new(nodes).unwrap();
    let conn: Vec<usize> = (0..n).flat_map(|i| [i, i + 1]).collect();
    mesh.add_block(ElementKind::Beam2, conn).unwrap();
    let section = beam::rectangle_section(0.05, 0.03, 2.6e-7, 5.0 / 6.0).unwrap();
    mesh.set_block_property(0, BlockProperty::beam(section, [0.0, 1.0, 0.0]).unwrap())
        .unwrap();
    mesh.add_element_set("all", (0..n).collect()).unwrap();
    mesh.add_node_set("first", vec![0]).unwrap();
    mesh.add_node_set("last", vec![n]).unwrap();
    mesh
}

fn beam_tip_loads(m: &mut SolidModel, set: &str) {
    m.add_load(Load::nodal_force(set, [0.1, 0.2, 0.3])).unwrap();
    m.add_load(Load::nodal_moment(set, [0.01, 0.02, 0.03])).unwrap();
}

fn gravity(m: &mut SolidModel) {
    m.add_load(Load::gravity([0.0, 0.0, -9.81])).unwrap();
}

/// Beam B, clamped at `x = 0`, unloaded.
fn beam_b(w: Which) -> SolidModel {
    let mut m = model_on(beam_mesh(0, 10), w);
    clamp(&mut m, "first");
    m
}

const NX: usize = 10;
const NY: usize = 6;

/// The plate P4 (`tri = false`) or P3 of ADR 0584 D3 on the columns `i0 ..= i1`, translated by `z`; node sets `left` (the
/// column `i0`), `right` (the column `i1`), `c` (the node `(i1, NY)`); element set `all`.
fn plate_mesh(tri: bool, i0: usize, i1: usize, z: f64) -> SolidMesh {
    let (nodes, conn, ne) = plate_parts(tri, i0, i1, z, 0);
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(if tri { ElementKind::Shell3 } else { ElementKind::Shell4 }, conn)
        .unwrap();
    mesh.set_block_property(0, BlockProperty::shell(0.01).unwrap()).unwrap();
    mesh.add_element_set("all", (0..ne).collect()).unwrap();
    let cols = i1 - i0 + 1;
    let idx = |i: usize, j: usize| j * cols + i;
    mesh.add_node_set("left", (0..=NY).map(|j| idx(0, j)).collect())
        .unwrap();
    mesh.add_node_set("right", (0..=NY).map(|j| idx(i1 - i0, j)).collect())
        .unwrap();
    mesh.add_node_set("c", vec![idx(i1 - i0, NY)]).unwrap();
    mesh
}

/// The nodes, the connectivity (node numbers from `offset`) and the element count of the plate of `plate_mesh`.
fn plate_parts(tri: bool, i0: usize, i1: usize, z: f64, offset: usize) -> (Vec<Vec3>, Vec<usize>, usize) {
    let cols = i1 - i0 + 1;
    let idx = |i: usize, j: usize| offset + j * cols + i;
    let mut nodes = Vec::new();
    for j in 0..=NY {
        for i in i0..=i1 {
            nodes.push([i as f64 / NX as f64, 0.6 * j as f64 / NY as f64, z]);
        }
    }
    let mut conn = Vec::new();
    for j in 0..NY {
        for i in 0..(i1 - i0) {
            let (a, b, cc, d) = (idx(i, j), idx(i + 1, j), idx(i + 1, j + 1), idx(i, j + 1));
            if tri {
                conn.extend_from_slice(&[a, b, cc, a, cc, d]);
            } else {
                conn.extend_from_slice(&[a, b, cc, d]);
            }
        }
    }
    let ne = (i1 - i0) * NY * if tri { 2 } else { 1 };
    (nodes, conn, ne)
}

fn plate_corner_loads(m: &mut SolidModel) {
    m.add_load(Load::nodal_force("c", [0.1, 0.2, 0.3])).unwrap();
    m.add_load(Load::nodal_moment("c", [0.01, 0.02, 0.005])).unwrap();
}

/// The plate P4 or P3, the column `x = 0` clamped, unloaded.
fn plate(w: Which, tri: bool) -> SolidModel {
    let mut m = model_on(plate_mesh(tri, 0, NX, 0.0), w);
    clamp(&mut m, "left");
    m
}

/// The three parts of the part rows.
#[derive(Clone, Copy)]
enum Part {
    B,
    P4,
    P3,
}

impl Part {
    fn name(self) -> &'static str {
        match self {
            Part::B => "B",
            Part::P4 => "P4",
            Part::P3 => "P3",
        }
    }
    fn model(self, w: Which) -> SolidModel {
        match self {
            Part::B => beam_b(w),
            Part::P4 => plate(w, false),
            Part::P3 => plate(w, true),
        }
    }
    /// The rotating options of D3: the Coriolis matrix on, the beams option for Beam B, the shells option for a plate.
    fn options(self) -> RotatingOptions {
        let o = RotatingOptions::new(6).modal(modal_opts(6)).coriolis(true);
        match self {
            Part::B => o.beams(true),
            Part::P4 | Part::P3 => o.shells(true),
        }
    }
    /// The half A (`a`) or B of the cms rows (D3): A clamped at `x = 0` with the interface `xr` at `x = 0.5` and gravity;
    /// B with the interface `xl` at `x = 0.5`, the loads at `x = 1` and gravity.
    fn half(self, w: Which, a: bool) -> SolidModel {
        let (i0, i1) = if a { (0, 5) } else { (5, 10) };
        let mut m = match self {
            Part::B => {
                let mut mesh = beam_mesh(i0, i1);
                let (f, l) = (
                    mesh.node_set("first").unwrap().to_vec(),
                    mesh.node_set("last").unwrap().to_vec(),
                );
                if a {
                    mesh.add_node_set("x0", f).unwrap();
                    mesh.add_node_set("xr", l).unwrap();
                } else {
                    mesh.add_node_set("xl", f).unwrap();
                    mesh.add_node_set("tip", l).unwrap();
                }
                model_on(mesh, w)
            }
            Part::P4 | Part::P3 => {
                let mut mesh = plate_mesh(matches!(self, Part::P3), i0, i1, 0.0);
                let (f, l) = (
                    mesh.node_set("left").unwrap().to_vec(),
                    mesh.node_set("right").unwrap().to_vec(),
                );
                if a {
                    mesh.add_node_set("x0", f).unwrap();
                    mesh.add_node_set("xr", l).unwrap();
                } else {
                    mesh.add_node_set("xl", f).unwrap();
                }
                model_on(mesh, w)
            }
        };
        if a {
            clamp(&mut m, "x0");
        } else {
            match self {
                Part::B => beam_tip_loads(&mut m, "tip"),
                Part::P4 | Part::P3 => plate_corner_loads(&mut m),
            }
        }
        gravity(&mut m);
        m
    }
}

const PARTS: [Part; 3] = [Part::B, Part::P4, Part::P3];

// The frustum sector of `sa_cyclic_shells.rs` (ADR 0556 D3), and the wheel sector W of ADR 0744.

const N: usize = 6;
const NC: usize = 2;
const NA: usize = 3;
const ORIGIN: Vec3 = [0.3, -0.2, 0.5];

fn axis() -> Vec3 {
    [1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0]
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn ea() -> Vec3 {
    let l = 5.0f64.sqrt();
    [2.0 / l, -1.0 / l, 0.0]
}

fn eb() -> Vec3 {
    cross(axis(), ea())
}

/// `P(phi, r, z) = O + r (cos phi e_a + sin phi e_b) + z n`.
fn p(phi: f64, r: f64, z: f64) -> Vec3 {
    let (n, a, b) = (axis(), ea(), eb());
    let (s, c) = phi.sin_cos();
    [0, 1, 2].map(|k| ORIGIN[k] + r * (c * a[k] + s * b[k]) + z * n[k])
}

fn sector_node(i: usize, a: usize) -> usize {
    a * (NC + 1) + i
}

/// The sector Q4 (`Shell4`) or Q3 (`Shell3`), unloaded, row 0 clamped (`clamp`), the cyclic constraint with the shells
/// option.
fn frustum(w: Which, kind: ElementKind) -> SolidModel {
    let mut nodes = Vec::new();
    for a in 0..=NA {
        for i in 0..=NC {
            let s = a as f64 / NA as f64;
            nodes.push(p(2.0 * PI * i as f64 / (N * NC) as f64, 1.0 - 0.4 * s, 0.8 * s));
        }
    }
    let mut conn = Vec::new();
    for a in 0..NA {
        for i in 0..NC {
            let q = [
                sector_node(i, a),
                sector_node(i + 1, a),
                sector_node(i + 1, a + 1),
                sector_node(i, a + 1),
            ];
            match kind {
                ElementKind::Shell4 => conn.extend(q),
                _ => conn.extend([q[0], q[1], q[2], q[0], q[2], q[3]]),
            }
        }
    }
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(kind, conn).unwrap();
    mesh.set_block_property(0, BlockProperty::shell(0.05).unwrap()).unwrap();
    let ne = mesh.blocks()[0].len();
    mesh.add_element_set("all", (0..ne).collect()).unwrap();
    mesh.add_node_set("clamp", (0..=NC).map(|i| sector_node(i, 0)).collect())
        .unwrap();
    mesh.add_node_set("low", (0..=NA).map(|a| sector_node(0, a)).collect())
        .unwrap();
    mesh.add_node_set("high", (0..=NA).map(|a| sector_node(NC, a)).collect())
        .unwrap();
    let mut m = model_on(mesh, w);
    clamp(&mut m, "clamp");
    m.add_constraint(Constraint::cyclic_with(
        "low",
        "high",
        axis(),
        ORIGIN,
        N,
        CyclicOptions::new().shells(true),
    ))
    .unwrap();
    m
}

fn comb(a: f64, x: Vec3, b: f64, y: Vec3) -> Vec3 {
    [0, 1, 2].map(|k| a * x[k] + b * y[k])
}

/// The wheel sector W of ADR 0595 / ADR 0744: a ring of four Beam2 elements and a spoke of two, the hub clamped (`hub`), the
/// cyclic constraint with the shells option alone.
fn wheel(w: Which) -> SolidModel {
    let a = 2.0 * PI / N as f64;
    let nr = 4;
    let mut nodes: Vec<Vec3> = (0..=nr).map(|i| p(i as f64 * a / nr as f64, 1.0, 0.0)).collect();
    nodes.push(p(a / 2.0, 0.65, 0.125));
    nodes.push(p(a / 2.0, 0.3, 0.25));
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(ElementKind::Beam2, vec![0, 1, 1, 2, 2, 3, 3, 4])
        .unwrap();
    mesh.add_block(ElementKind::Beam2, vec![6, 5, 5, 2]).unwrap();
    let ring = BeamSection::new(1.8e-3, 1.35e-7, 5.4e-7, 3.7e-7, 5.0 / 6.0, 5.0 / 6.0).unwrap();
    let spoke = BeamSection::new(1.2e-3, 1.0e-7, 2.5e-7, 2.4e-7, 0.85, 0.75).unwrap();
    mesh.set_block_property(0, BlockProperty::beam(ring, comb(0.8, axis(), 0.6, ea())).unwrap())
        .unwrap();
    mesh.set_block_property(1, BlockProperty::beam(spoke, comb(0.6, eb(), 0.8, axis())).unwrap())
        .unwrap();
    mesh.add_element_set("all", (0..6).collect()).unwrap();
    mesh.add_node_set("low", vec![0]).unwrap();
    mesh.add_node_set("high", vec![nr]).unwrap();
    mesh.add_node_set("hub", vec![6]).unwrap();
    let mut m = model_on(mesh, w);
    clamp(&mut m, "hub");
    m.add_constraint(Constraint::cyclic_with(
        "low",
        "high",
        axis(),
        ORIGIN,
        N,
        CyclicOptions::new().shells(true),
    ))
    .unwrap();
    m
}

/// The three sectors of the sector rows.
#[derive(Clone, Copy)]
enum Sector {
    Q4,
    Q3,
    W,
}

impl Sector {
    fn name(self) -> &'static str {
        match self {
            Sector::Q4 => "Q4",
            Sector::Q3 => "Q3",
            Sector::W => "W",
        }
    }
    fn model(self, w: Which) -> SolidModel {
        match self {
            Sector::Q4 => frustum(w, ElementKind::Shell4),
            Sector::Q3 => frustum(w, ElementKind::Shell3),
            Sector::W => wheel(w),
        }
    }
    fn clamp_set(self) -> &'static str {
        match self {
            Sector::Q4 | Sector::Q3 => "clamp",
            Sector::W => "hub",
        }
    }
}

const SECTORS: [Sector; 3] = [Sector::Q4, Sector::Q3, Sector::W];

/// Beam Bw of D3 (the warping cantilever, or the fork with `fork`), with the plate P4 or P3 at `z = 1` in the same mesh
/// when `plate` is given (block 1, its column `x = 0` clamped); `loads` adds the static loads of Bw and gravity. Returns
/// the model and the warping section.
fn bw(w: Which, plate: Option<bool>, fork: bool, loads: bool) -> (SolidModel, WarpingSection) {
    let (section, ws) = WarpingSection::doubly_symmetric_i(0.1, 0.01, 0.18, 0.006, 5.0 / 6.0).unwrap();
    let n = 10;
    let mut nodes: Vec<Vec3> = (0..=n).map(|i| [i as f64 / n as f64, 0.0, 0.0]).collect();
    let pp = plate.map(|tri| plate_parts(tri, 0, NX, 1.0, n + 1));
    if let Some((pn, _, _)) = &pp {
        nodes.extend(pn.iter().copied());
    }
    let mut mesh = SolidMesh::new(nodes).unwrap();
    let conn: Vec<usize> = (0..n).flat_map(|i| [i, i + 1]).collect();
    mesh.add_block(ElementKind::Beam2, conn).unwrap();
    mesh.set_block_property(0, BlockProperty::beam(section, [0.0, 1.0, 0.0]).unwrap())
        .unwrap();
    let mut ne = n;
    if let (Some(tri), Some((_, pc, pne))) = (plate, pp) {
        mesh.add_block(if tri { ElementKind::Shell3 } else { ElementKind::Shell4 }, pc)
            .unwrap();
        mesh.set_block_property(1, BlockProperty::shell(0.01).unwrap()).unwrap();
        ne += pne;
        mesh.add_node_set("px0", (0..=NY).map(|j| n + 1 + j * (NX + 1)).collect())
            .unwrap();
    }
    mesh.add_element_set("all", (0..ne).collect()).unwrap();
    mesh.add_node_set("x0", vec![0]).unwrap();
    mesh.add_node_set("xl", vec![n]).unwrap();
    let mut m = model_on(mesh, w);
    if fork {
        for c in [0, 1, 2, 3] {
            m.add_constraint(Constraint::displacement("x0", c, 0.0)).unwrap();
        }
        for c in [1, 2, 3] {
            m.add_constraint(Constraint::displacement("xl", c, 0.0)).unwrap();
        }
    } else {
        clamp(&mut m, "x0");
    }
    if plate.is_some() {
        clamp(&mut m, "px0");
    }
    if loads {
        beam_tip_loads(&mut m, "xl");
        gravity(&mut m);
    }
    (m, ws)
}

// ----------------------------------------------------------------------------------------------- measures (D4)

/// `max_i |a_i - b_i| / max_i |b_i|`, NaN if any value is not finite or the lengths differ.
fn rel(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() || a.is_empty() || a.iter().chain(b).any(|v| !v.is_finite()) {
        return f64::NAN;
    }
    let d = a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max);
    let s = b.iter().map(|y| y.abs()).fold(0.0, f64::max);
    d / s
}

/// `max_k |a_k / b_k - 1|`, NaN if any value is not finite or the lengths differ.
fn ratio(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() || a.is_empty() || a.iter().chain(b).any(|v| !v.is_finite()) {
        return f64::NAN;
    }
    a.iter().zip(b).map(|(x, y)| (x / y - 1.0).abs()).fold(0.0, f64::max)
}

/// `max_k |a_k - b_k|`, NaN if any value is not finite or the lengths differ.
fn absolute(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() || a.is_empty() || a.iter().chain(b).any(|v| !v.is_finite()) {
        return f64::NAN;
    }
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max)
}

/// `max_k |phi_h,k - s_k phi_t,k|_inf / |phi_t,k|_inf`, `s_k = sign(phi_h,k . phi_t,k)`.
fn shapes(a: &[Vec<f64>], b: &[Vec<f64>]) -> f64 {
    if a.len() != b.len() || a.is_empty() {
        return f64::NAN;
    }
    let mut worst: f64 = 0.0;
    for (x, y) in a.iter().zip(b) {
        let dot: f64 = x.iter().zip(y).map(|(p, q)| p * q).sum();
        let s = if dot < 0.0 { -1.0 } else { 1.0 };
        let neg: Vec<f64> = y.iter().map(|q| s * q).collect();
        let e = rel(x, &neg);
        if !e.is_finite() {
            return f64::NAN;
        }
        worst = worst.max(e);
    }
    worst
}

/// `max_k e_u` per vector pair, without sign alignment.
fn per_vector(a: &[Vec<f64>], b: &[Vec<f64>]) -> f64 {
    if a.len() != b.len() || a.is_empty() {
        return f64::NAN;
    }
    a.iter()
        .zip(b)
        .map(|(x, y)| rel(x, y))
        .fold(0.0, |m, e| if e.is_nan() || m.is_nan() { f64::NAN } else { m.max(e) })
}

fn bits_equal(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && !a.is_empty() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

// ----------------------------------------------------------------------------------------------- the rows

fn rest_lambda(part: &RotatingPart) -> Option<f64> {
    match part.modes(0.0) {
        Ok(SpeedModes::Modes(r)) => r.eigenvalues.first().copied(),
        _ => None,
    }
}

/// `Omega = 0.2 sqrt(lambda_1)` of the reference part at rest (D3).
fn part_speed(c: &mut Checks, name: &str, reference: &RotatingPart) -> Option<f64> {
    match rest_lambda(reference) {
        Some(l1) => {
            let w = 0.2 * l1.sqrt();
            println!("{name}: lambda_1 at rest {l1:.10e}, Omega = {w:.10e} rad/s");
            Some(w)
        }
        None => {
            c.miss(name, "no modes at rest");
            None
        }
    }
}

/// `Omega` of a sector: `0.2 sqrt` of the smallest of the lowest rest eigenvalues of `k = 0 .. N/2` of the reference.
fn sector_speed(c: &mut Checks, name: &str, reference: &RotatingSector) -> Option<f64> {
    let rest: Option<Vec<f64>> = (0..=N / 2)
        .map(|k| match reference.modes(k, 0.0) {
            Ok(HarmonicSpeedModes::Modes(r)) => r.eigenvalues.first().copied(),
            _ => None,
        })
        .collect();
    match rest {
        Some(l) => {
            let l1 = l.iter().copied().fold(f64::INFINITY, f64::min);
            let w = 0.2 * l1.sqrt();
            println!("{name}: lowest rest eigenvalues {l:?}, Omega = {w:.10e} rad/s");
            Some(w)
        }
        None => {
            c.miss(name, "no modes at rest");
            None
        }
    }
}

fn omegas(m: &WhirlModes) -> Vec<f64> {
    m.modes.iter().map(|x| x.omega).collect()
}
fn kappas(m: &WhirlModes) -> Vec<f64> {
    m.modes.iter().map(|x| x.whirl).collect()
}
fn whirl_vectors(m: &WhirlModes) -> Vec<Vec<f64>> {
    m.modes
        .iter()
        .map(|x| x.re.iter().chain(&x.im).copied().collect())
        .collect()
}

/// `e_omega`, `e_kappa` and, with `with_shapes`, `e_w` of two sets of whirl modes; a control checks `e_omega` only.
fn whirl_cmp(c: &mut Checks, name: &str, a: &WhirlModes, b: &WhirlModes, with_shapes: bool, control: bool) {
    println!("{name}: omega {:?}, kappa {:?}", omegas(a), kappas(a));
    c.row(&format!("{name} e_omega"), ratio(&omegas(a), &omegas(b)), control);
    if control {
        return;
    }
    c.at_most(&format!("{name} e_kappa"), absolute(&kappas(a), &kappas(b)), LIMIT);
    if with_shapes {
        c.at_most(
            &format!("{name} e_w"),
            per_vector(&whirl_vectors(a), &whirl_vectors(b)),
            LIMIT,
        );
    }
}

/// The values of two Campbell tables at the same (track, speed) places, `(eigenvalues a, b, macs a, b)`; None if the
/// tracks or their places differ.
type Places = (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>);

fn table_places(a: &CampbellTable, b: &CampbellTable) -> Option<Places> {
    if a.tracks.len() != b.tracks.len() || a.tracks.is_empty() || a.losses.len() != b.losses.len() {
        return None;
    }
    let (mut la, mut lb, mut ma, mut mb) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (ta, tb) in a.tracks.iter().zip(&b.tracks) {
        for (x, y) in ta.eigenvalues.iter().zip(&tb.eigenvalues) {
            match (x, y) {
                (Some(x), Some(y)) => {
                    la.push(*x);
                    lb.push(*y);
                }
                (None, None) => {}
                _ => return None,
            }
        }
        for (x, y) in ta.mac.iter().zip(&tb.mac) {
            match (x, y) {
                (Some(x), Some(y)) => {
                    ma.push(*x);
                    mb.push(*y);
                }
                (None, None) => {}
                _ => return None,
            }
        }
    }
    Some((la, lb, ma, mb))
}

/// `e_lambda` and `e_mac` of two Campbell tables; a control checks `e_lambda` only.
fn table_cmp(c: &mut Checks, name: &str, a: &CampbellTable, b: &CampbellTable, control: bool) {
    match table_places(a, b) {
        Some((la, lb, ma, mb)) => {
            println!(
                "{name}: {} tracks, {} values, losses {}",
                a.tracks.len(),
                la.len(),
                a.losses.len()
            );
            c.row(&format!("{name} e_lambda"), ratio(&la, &lb), control);
            if !control {
                c.at_most(&format!("{name} e_mac"), absolute(&ma, &mb), LIMIT);
            }
        }
        None => c.miss(name, "the tables differ in their tracks, places or losses"),
    }
}

fn options_flat(v: &[Vec<Option<f64>>]) -> Option<Vec<f64>> {
    v.iter().flatten().copied().collect()
}

/// The whirl numbers of two whirl Campbell tables at the same places.
fn whirl_table_cmp(c: &mut Checks, name: &str, a: &WhirlCampbell, b: &WhirlCampbell) {
    table_cmp(c, name, &a.table, &b.table, false);
    let (ka, kb): (Vec<f64>, Vec<f64>) = a
        .whirl
        .iter()
        .flatten()
        .zip(b.whirl.iter().flatten())
        .filter_map(|(x, y)| match (x, y) {
            (Some(x), Some(y)) => Some((*x, *y)),
            _ => None,
        })
        .unzip();
    let same_places = a.whirl.iter().flatten().count() == b.whirl.iter().flatten().count()
        && a.whirl
            .iter()
            .flatten()
            .zip(b.whirl.iter().flatten())
            .all(|(x, y)| x.is_some() == y.is_some());
    if same_places {
        c.at_most(&format!("{name} e_kappa"), absolute(&ka, &kb), LIMIT);
    } else {
        c.miss(name, "the whirl numbers differ in their places");
    }
}

fn speeds(w: f64) -> [f64; 3] {
    [0.0, 0.5 * w, w]
}

// ----------------------------------------------------------------------------------------------- WH

#[test]
fn wh_whirl_on_the_part_by_default() {
    let mut c = Checks::new();
    for part in PARTS {
        let name = format!("WH-{}", part.name());
        let (h, t) = (part.model(Which::Hyper), part.model(Which::Twin));
        let o = part.options();
        let (ph, pt) = match (
            RotatingPart::new(&h, [0.0, 0.0, 1.0], [0.0; 3], &o),
            RotatingPart::new(&t, [0.0, 0.0, 1.0], [0.0; 3], &o),
        ) {
            (Ok(a), Ok(b)) => (a, b),
            (a, b) => {
                c.miss(&name, &format!("RotatingPart::new: {:?} / {:?}", a.err(), b.err()));
                continue;
            }
        };
        let Some(w) = part_speed(&mut c, &name, &pt) else {
            continue;
        };
        match (ph.whirl_modes(w), pt.whirl_modes(w)) {
            (Ok(WhirlSpeedModes::Modes(a)), Ok(WhirlSpeedModes::Modes(b))) => {
                whirl_cmp(&mut c, &name, &a, &b, true, false)
            }
            (a, b) => c.miss(&name, &format!("whirl_modes: {a:?} / {b:?}")),
        }
        match (ph.whirl_state(w), pt.whirl_state(w)) {
            (Ok(a), Ok(b)) => {
                let fa: Vec<f64> = a.eigenvalues.iter().flatten().copied().collect();
                let fb: Vec<f64> = b.eigenvalues.iter().flatten().copied().collect();
                println!(
                    "{name} state: {} eigenvalues, loss {:?} / {:?}",
                    a.eigenvalues.len(),
                    a.loss,
                    b.loss
                );
                if a.loss.is_some() || b.loss.is_some() {
                    c.miss(&format!("{name} state"), "a loss of stiffness");
                }
                c.at_most(&format!("{name} state e_s"), rel(&fa, &fb), LIMIT);
            }
            (a, b) => c.miss(
                &format!("{name} state"),
                &format!("whirl_state: {:?} / {:?}", a.err(), b.err()),
            ),
        }
    }
    c.finish();
}

// ----------------------------------------------------------------------------------------------- WS

#[test]
fn ws_whirl_on_the_sector_by_default() {
    let mut c = Checks::new();
    let o = RotatingOptions::new(3).modal(modal_opts(3)).coriolis(true);
    for s in SECTORS {
        let name = format!("WS-{}", s.name());
        let (h, t) = (s.model(Which::Hyper), s.model(Which::Twin));
        let (sh, st) = match (RotatingSector::new(&h, &o), RotatingSector::new(&t, &o)) {
            (Ok(a), Ok(b)) => (a, b),
            (a, b) => {
                c.miss(&name, &format!("RotatingSector::new: {:?} / {:?}", a.err(), b.err()));
                continue;
            }
        };
        let Some(w) = sector_speed(&mut c, &name, &st) else {
            continue;
        };
        for k in 0..=N / 2 {
            let row = format!("{name} k = {k}");
            match (sh.whirl_modes(k, w), st.whirl_modes(k, w)) {
                (Ok(a), Ok(b)) => match (a.modes(), b.modes()) {
                    (Some(a), Some(b)) => whirl_cmp(&mut c, &row, a, b, k == 0 || 2 * k == N, false),
                    _ => c.miss(&row, "a loss of stiffness"),
                },
                (a, b) => c.miss(&row, &format!("whirl_modes: {:?} / {:?}", a.err(), b.err())),
            }
        }
    }
    c.finish();
}

// ----------------------------------------------------------------------------------------------- CA

#[test]
fn ca_campbell_on_the_part_by_default() {
    let mut c = Checks::new();
    for part in PARTS {
        let name = format!("CA-{}", part.name());
        let (h, t) = (part.model(Which::Hyper), part.model(Which::Twin));
        let o = part.options();
        let (ph, pt) = match (
            RotatingPart::new(&h, [0.0, 0.0, 1.0], [0.0; 3], &o),
            RotatingPart::new(&t, [0.0, 0.0, 1.0], [0.0; 3], &o),
        ) {
            (Ok(a), Ok(b)) => (a, b),
            (a, b) => {
                c.miss(&name, &format!("RotatingPart::new: {:?} / {:?}", a.err(), b.err()));
                continue;
            }
        };
        let Some(w) = part_speed(&mut c, &name, &pt) else {
            continue;
        };
        let sp = speeds(w);
        match (ph.campbell(&sp), pt.campbell(&sp)) {
            (Ok(a), Ok(b)) => table_cmp(&mut c, &format!("{name} campbell"), &a, &b, false),
            (a, b) => c.miss(&name, &format!("campbell: {:?} / {:?}", a.err(), b.err())),
        }
        match (ph.whirl_campbell(&sp), pt.whirl_campbell(&sp)) {
            (Ok(a), Ok(b)) => whirl_table_cmp(&mut c, &format!("{name} whirl_campbell"), &a, &b),
            (a, b) => c.miss(&name, &format!("whirl_campbell: {:?} / {:?}", a.err(), b.err())),
        }
    }
    c.finish();
}

// ----------------------------------------------------------------------------------------------- CS

#[test]
fn cs_campbell_on_the_sector_by_default() {
    let mut c = Checks::new();
    let o = RotatingOptions::new(3).modal(modal_opts(3)).coriolis(true);
    let harmonics = [0, 1, 2, 3];
    for s in SECTORS {
        let name = format!("CS-{}", s.name());
        let (h, t) = (s.model(Which::Hyper), s.model(Which::Twin));
        let (sh, st) = match (RotatingSector::new(&h, &o), RotatingSector::new(&t, &o)) {
            (Ok(a), Ok(b)) => (a, b),
            (a, b) => {
                c.miss(&name, &format!("RotatingSector::new: {:?} / {:?}", a.err(), b.err()));
                continue;
            }
        };
        let Some(w) = sector_speed(&mut c, &name, &st) else {
            continue;
        };
        let sp = speeds(w);
        match (sh.campbell(&harmonics, &sp), st.campbell(&harmonics, &sp)) {
            (Ok(a), Ok(b)) if a.families.len() == b.families.len() => {
                for (fa, fb) in a.families.iter().zip(&b.families) {
                    table_cmp(
                        &mut c,
                        &format!("{name} campbell k = {}", fa.harmonic),
                        &fa.table,
                        &fb.table,
                        false,
                    );
                }
            }
            (a, b) => c.miss(&name, &format!("campbell: {:?} / {:?}", a.err(), b.err())),
        }
        match (sh.whirl_campbell(&harmonics, &sp), st.whirl_campbell(&harmonics, &sp)) {
            (Ok(a), Ok(b)) if a.families.len() == b.families.len() => {
                for (i, (fa, fb)) in a.families.iter().zip(&b.families).enumerate() {
                    whirl_table_cmp(&mut c, &format!("{name} whirl_campbell k = {}", a.harmonics[i]), fa, fb);
                }
                match (
                    a.stationary.iter().map(|f| options_flat(f)).collect::<Option<Vec<_>>>(),
                    b.stationary.iter().map(|f| options_flat(f)).collect::<Option<Vec<_>>>(),
                ) {
                    (Some(x), Some(y)) => {
                        let x: Vec<f64> = x.into_iter().flatten().collect();
                        let y: Vec<f64> = y.into_iter().flatten().collect();
                        c.at_most(&format!("{name} stationary e_lambda"), ratio(&x, &y), LIMIT);
                    }
                    _ => c.miss(&name, "a stationary frequency without a mode"),
                }
            }
            (a, b) => c.miss(&name, &format!("whirl_campbell: {:?} / {:?}", a.err(), b.err())),
        }
    }
    c.finish();
}

// ----------------------------------------------------------------------------------------------- FR

/// The full model on the mesh of `fr`: the material on `all`, the six components of `set` held.
fn full_model(fr: &FullRotor, w: Which, set: &str) -> SolidModel {
    let mut m = model_on(fr.mesh().clone(), w);
    clamp(&mut m, set);
    m
}

/// The expansions of every sector mode of index `k` of `sector` on its own full rotor.
fn expanded(sector: &SolidModel, fr: &FullRotor, full: &SolidModel, k: usize) -> rcfd_fem::Result<Vec<Vec<f64>>> {
    let r = modal_analysis_harmonic(sector, &[], k, &modal_opts(3))?;
    let (sd, fd) = (sector.dof_map(), full.dof_map());
    Ok(r.modes.iter().map(|m| fr.expand(&sd, &fd, k, m)).collect())
}

fn fr_row(c: &mut Checks, s: Sector, other: Which) {
    let control = other == Which::Perturbed;
    let name = format!("FR-{}", s.name());
    let (h, t) = (s.model(Which::Hyper), s.model(other));
    let (fh, ft) = match (full_rotor(&h), full_rotor(&t)) {
        (Ok(a), Ok(b)) => (a, b),
        (a, b) => return c.miss(&name, &format!("full_rotor: {:?} / {:?}", a.err(), b.err())),
    };
    let set = s.clamp_set();
    let (mh, mt) = (full_model(&fh, Which::Hyper, set), full_model(&fh, other, set));
    println!(
        "{name}: full mesh {} nodes, {} elements",
        fh.mesh().nodes().len(),
        fh.mesh().n_elements()
    );
    match (modal_analysis(&mh, &modal_opts(6)), modal_analysis(&mt, &modal_opts(6))) {
        (Ok(a), Ok(b)) => {
            println!("{name} full: lambda {:?}", a.eigenvalues);
            c.row(
                &format!("{name} full e_lambda"),
                ratio(&a.eigenvalues, &b.eigenvalues),
                control,
            );
        }
        (a, b) => c.miss(&name, &format!("modal_analysis: {:?} / {:?}", a.err(), b.err())),
    }
    if control {
        return;
    }
    let mt_own = full_model(&ft, other, set);
    for k in [0, N / 2] {
        match (expanded(&h, &fh, &mh, k), expanded(&t, &ft, &mt_own, k)) {
            (Ok(a), Ok(b)) => c.at_most(&format!("{name} expanded k = {k} e_u"), per_vector(&a, &b), LIMIT),
            (a, b) => c.miss(&format!("{name} k = {k}"), &format!("{:?} / {:?}", a.err(), b.err())),
        }
    }
}

#[test]
fn fr_full_rotor_by_default() {
    let mut c = Checks::new();
    for s in SECTORS {
        fr_row(&mut c, s, Which::Twin);
    }
    c.finish();
}

// ----------------------------------------------------------------------------------------------- AS, SE

fn as_row(c: &mut Checks, part: Part, other: Which) {
    let control = other == Which::Perturbed;
    let name = format!("AS-{}", part.name());
    let o = CmsOptions::new(4);
    let build = |w: Which| -> rcfd_fem::Result<Assembly> {
        let a = reduce(&part.half(w, true), "xr", &o)?;
        let b = reduce(&part.half(w, false), "xl", &o)?;
        Assembly::new(vec![a, b])
    };
    let (a, b) = match (build(Which::Hyper), build(other)) {
        (Ok(a), Ok(b)) => (a, b),
        (a, b) => return c.miss(&name, &format!("{:?} / {:?}", a.err(), b.err())),
    };
    println!("{name}: {} unknowns", a.n_unknowns());
    c.row(
        &format!("{name} stiffness e_u"),
        rel(a.stiffness(), b.stiffness()),
        control,
    );
    if control {
        return;
    }
    c.at_most(&format!("{name} mass e_u"), rel(a.mass(), b.mass()), LIMIT);
    c.at_most(&format!("{name} load e_u"), rel(a.load(), b.load()), LIMIT);
    match (a.eigen(), b.eigen()) {
        (Ok(x), Ok(y)) => c.at_most(&format!("{name} eigen e_lambda"), ratio(&x.values, &y.values), LIMIT),
        (x, y) => c.miss(&name, &format!("eigen: {:?} / {:?}", x.err(), y.err())),
    }
}

#[test]
fn as_cms_assembly_by_default() {
    let mut c = Checks::new();
    for part in PARTS {
        as_row(&mut c, part, Which::Twin);
    }
    c.finish();
}

#[test]
fn se_superelement_by_default() {
    let mut c = Checks::new();
    for part in PARTS {
        let name = format!("SE-{}", part.name());
        let build = |w: Which| -> rcfd_fem::Result<SuperelementModel> {
            let mut s = SuperelementModel::new(part.half(w, true))?;
            s.add_part(reduce(&part.half(w, false), "xl", &CmsOptions::new(4))?)?;
            Ok(s)
        };
        let (a, b) = match (build(Which::Hyper), build(Which::Twin)) {
            (Ok(a), Ok(b)) => (a, b),
            (a, b) => {
                c.miss(&name, &format!("{:?} / {:?}", a.err(), b.err()));
                continue;
            }
        };
        match (a.solve_static(None), b.solve_static(None)) {
            (Ok(x), Ok(y)) => {
                c.at_most(
                    &format!("{name} coordinates e_u"),
                    rel(&x.coordinates, &y.coordinates),
                    LIMIT,
                );
                c.at_most(
                    &format!("{name} host displacement e_u"),
                    rel(&x.host_displacement, &y.host_displacement),
                    LIMIT,
                );
            }
            (x, y) => c.miss(&name, &format!("solve_static: {:?} / {:?}", x.err(), y.err())),
        }
        match (a.modal_analysis(&modal_opts(6)), b.modal_analysis(&modal_opts(6))) {
            (Ok(x), Ok(y)) => {
                println!("{name}: lambda {:?}", x.eigenvalues);
                c.at_most(
                    &format!("{name} e_lambda"),
                    ratio(&x.eigenvalues, &y.eigenvalues),
                    LIMIT,
                );
                c.at_most(&format!("{name} e_phi"), shapes(&x.vectors, &y.vectors), LIMIT);
            }
            (x, y) => c.miss(&name, &format!("modal_analysis: {:?} / {:?}", x.err(), y.err())),
        }
    }
    c.finish();
}

// ----------------------------------------------------------------------------------------------- BW

fn bw_static(c: &mut Checks, name: &str, plate: Option<bool>, other: Which) {
    let control = other == Which::Perturbed;
    let run = |w: Which| {
        let (m, ws) = bw(w, plate, false, true);
        beam_warping::solve_static(&m, &Warping::new().block(0, ws).restrain("x0"), None)
    };
    match (run(Which::Hyper), run(other)) {
        (Ok(a), Ok(b)) => {
            println!("{name} static: {} equations", a.displacement.len());
            c.row(
                &format!("{name} static e_u"),
                rel(&a.displacement, &b.displacement),
                control,
            );
        }
        (a, b) => c.miss(name, &format!("solve_static: {:?} / {:?}", a.err(), b.err())),
    }
}

fn bw_modes(c: &mut Checks, name: &str, plate: Option<bool>) {
    let run = |w: Which| {
        let (m, ws) = bw(w, plate, false, false);
        beam_warping::modal_analysis(&m, &Warping::new().block(0, ws).restrain("x0"), &modal_opts(6))
    };
    match (run(Which::Hyper), run(Which::Twin)) {
        (Ok(a), Ok(b)) => {
            println!("{name} modes: lambda {:?}", a.eigenvalues);
            c.at_most(
                &format!("{name} modes e_lambda"),
                ratio(&a.eigenvalues, &b.eigenvalues),
                LIMIT,
            );
            c.at_most(&format!("{name} modes e_phi"), shapes(&a.modes, &b.modes), LIMIT);
        }
        (a, b) => c.miss(name, &format!("modal_analysis: {:?} / {:?}", a.err(), b.err())),
    }
}

#[test]
fn bw_beam_warping_by_default() {
    let mut c = Checks::new();
    bw_static(&mut c, "BW-Bw", None, Which::Twin);
    bw_modes(&mut c, "BW-Bw", None);
    let run = |w: Which| -> rcfd_fem::Result<Vec<f64>> {
        let (m, ws) = bw(w, None, true, false);
        let mut loaded = m.clone();
        loaded.add_load(Load::nodal_force("xl", [-1.0, 0.0, 0.0]))?;
        let r = solve_static(&loaded, &StaticOptions::default())?;
        let pre = Prestress::from_static(&loaded, &r)?;
        Ok(beam_warping::buckling_factors(&m, &pre, &Warping::new().block(0, ws), &BucklingOptions::new(2))?.factors)
    };
    match (run(Which::Hyper), run(Which::Twin)) {
        (Ok(a), Ok(b)) => {
            println!("BW-Bw buckling factors {a:?} / {b:?}");
            c.at_most("BW-Bw buckling e_lambda", ratio(&a, &b), LIMIT);
        }
        (a, b) => c.miss("BW-Bw buckling", &format!("{:?} / {:?}", a.err(), b.err())),
    }
    for (name, tri) in [("BW-Bw-P4", false), ("BW-Bw-P3", true)] {
        bw_static(&mut c, name, Some(tri), Which::Twin);
        bw_modes(&mut c, name, Some(tri));
    }
    c.finish();
}

// ----------------------------------------------------------------------------------------------- N

/// Both refused, the same error text, which does not name the hyperelastic material.
fn same_refusal<T: std::fmt::Debug>(c: &mut Checks, name: &str, a: rcfd_fem::Result<T>, b: rcfd_fem::Result<T>) {
    match (a, b) {
        (Err(x), Err(y)) => {
            let (x, y) = (format!("{x:?}"), format!("{y:?}"));
            c.holds(name, x == y && !x.contains("Hyperelastic"), &format!("{x} / {y}"));
        }
        (a, b) => c.miss(name, &format!("not both refused: {a:?} / {b:?}")),
    }
}

#[test]
fn n_refusals_for_every_material() {
    let mut c = Checks::new();
    for (part, name) in [(Part::B, "N-WH-B without beams"), (Part::P4, "N-WH-P4 without shells")] {
        let (h, t) = (part.model(Which::Hyper), part.model(Which::Twin));
        let o = RotatingOptions::new(6).modal(modal_opts(6)).coriolis(true);
        match (
            RotatingPart::new(&h, [0.0, 0.0, 1.0], [0.0; 3], &o),
            RotatingPart::new(&t, [0.0, 0.0, 1.0], [0.0; 3], &o),
        ) {
            (Ok(ph), Ok(pt)) => {
                if let Some(w) = part_speed(&mut c, name, &pt) {
                    same_refusal(&mut c, name, ph.whirl_modes(w), pt.whirl_modes(w))
                }
            }
            (a, b) => c.miss(name, &format!("RotatingPart::new: {:?} / {:?}", a.err(), b.err())),
        }
    }
    let run = |w: Which| {
        let (m, ws) = bw(w, Some(false), false, true);
        beam_warping::solve_static(&m, &Warping::new().block(1, ws), None)
    };
    same_refusal(
        &mut c,
        "N-BW-P4 block 1 as the warping block",
        run(Which::Hyper),
        run(Which::Twin),
    );
    c.finish();
}

// ----------------------------------------------------------------------------------------------- C

#[test]
fn c_perturbed_twin_is_seen_on_the_open_paths() {
    let mut c = Checks::new();
    // WH Beam B.
    let (h, t) = (Part::B.model(Which::Hyper), Part::B.model(Which::Perturbed));
    let o = Part::B.options();
    match (
        RotatingPart::new(&h, [0.0, 0.0, 1.0], [0.0; 3], &o),
        RotatingPart::new(&t, [0.0, 0.0, 1.0], [0.0; 3], &o),
    ) {
        (Ok(ph), Ok(pt)) => {
            if let Some(w) = part_speed(&mut c, "C-WH-B", &pt) {
                match (ph.whirl_modes(w), pt.whirl_modes(w)) {
                    (Ok(WhirlSpeedModes::Modes(a)), Ok(WhirlSpeedModes::Modes(b))) => {
                        whirl_cmp(&mut c, "C-WH-B", &a, &b, false, true)
                    }
                    (a, b) => c.miss("C-WH-B", &format!("{a:?} / {b:?}")),
                }
            }
        }
        (a, b) => c.miss("C-WH-B", &format!("{:?} / {:?}", a.err(), b.err())),
    }
    // CA P4.
    let (h, t) = (Part::P4.model(Which::Hyper), Part::P4.model(Which::Perturbed));
    let o = Part::P4.options();
    match (
        RotatingPart::new(&h, [0.0, 0.0, 1.0], [0.0; 3], &o),
        RotatingPart::new(&t, [0.0, 0.0, 1.0], [0.0; 3], &o),
    ) {
        (Ok(ph), Ok(pt)) => {
            if let Some(w) = part_speed(&mut c, "C-CA-P4", &pt) {
                match (ph.campbell(&speeds(w)), pt.campbell(&speeds(w))) {
                    (Ok(a), Ok(b)) => table_cmp(&mut c, "C-CA-P4", &a, &b, true),
                    (a, b) => c.miss("C-CA-P4", &format!("{:?} / {:?}", a.err(), b.err())),
                }
            }
        }
        (a, b) => c.miss("C-CA-P4", &format!("{:?} / {:?}", a.err(), b.err())),
    }
    // FR Q4, AS Beam B, BW Bw.
    fr_row(&mut c, Sector::Q4, Which::Perturbed);
    as_row(&mut c, Part::B, Which::Perturbed);
    bw_static(&mut c, "C-BW-Bw", None, Which::Perturbed);
    c.finish();
}

// ----------------------------------------------------------------------------------------------- D

#[test]
fn d_rotating_rs_no_longer_copies_the_setting() {
    let mut c = Checks::new();
    let source = include_str!("../src/rotating.rs");
    c.holds(
        "D rotating.rs names no hyperelastic_structures",
        !source.contains("hyperelastic_structures"),
        "",
    );
    let (h, s) = (beam_b(Which::Hyper), beam_b(Which::HyperSet));
    let o = Part::B.options();
    match (
        RotatingPart::new(&h, [0.0, 0.0, 1.0], [0.0; 3], &o),
        RotatingPart::new(&s, [0.0, 0.0, 1.0], [0.0; 3], &o),
    ) {
        (Ok(ph), Ok(ps)) => {
            let Some(w) = part_speed(&mut c, "D", &ph) else {
                return c.finish();
            };
            match (ph.whirl_modes(w), ps.whirl_modes(w)) {
                (Ok(WhirlSpeedModes::Modes(a)), Ok(WhirlSpeedModes::Modes(b))) => {
                    let flat = |m: &WhirlModes| -> Vec<f64> {
                        m.modes
                            .iter()
                            .flat_map(|x| {
                                [x.omega, x.whirl]
                                    .into_iter()
                                    .chain(x.re.iter().copied())
                                    .chain(x.im.iter().copied())
                            })
                            .collect()
                    };
                    let (fa, fb) = (flat(&a), flat(&b));
                    c.holds(
                        "D whirl_modes bits",
                        bits_equal(&fa, &fb),
                        &format!("{} values", fa.len()),
                    );
                }
                (a, b) => c.miss("D whirl_modes", &format!("{a:?} / {b:?}")),
            }
            match (ph.campbell(&speeds(w)), ps.campbell(&speeds(w))) {
                (Ok(a), Ok(b)) => match table_places(&a, &b) {
                    Some((la, lb, _, _)) => {
                        c.holds("D campbell bits", bits_equal(&la, &lb), &format!("{} values", la.len()))
                    }
                    None => c.miss("D campbell", "the tables differ in their tracks"),
                },
                (a, b) => c.miss("D campbell", &format!("{:?} / {:?}", a.err(), b.err())),
            }
        }
        (a, b) => c.miss("D", &format!("{:?} / {:?}", a.err(), b.err())),
    }
    c.finish();
}
