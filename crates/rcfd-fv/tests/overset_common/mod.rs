//! Helpers shared by the overset and ALE integration tests.
#![allow(dead_code)]

use rcfd_core::vec3;
use rcfd_core::vec3::Vec3;
use rcfd_fv::overset::FringeFlux;
use rcfd_fv::overset::OversetSolver;
use rcfd_fv::FvGeometry;
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::axis_coords;
use rcfd_mesh::gen::box_mesh;
use rcfd_mesh::gen::cylinder_ogrid;
use rcfd_mesh::gen::expansion_for_end_cell;
use rcfd_mesh::gen::warp;
use rcfd_mesh::gen::Grading;
use rcfd_mesh::overset::compose;
use rcfd_mesh::overset::CellKind;
use rcfd_mesh::overset::Connectivity;
use rcfd_mesh::overset::DonorInterpolation;
use rcfd_mesh::overset::Overset;
use rcfd_mesh::overset::OversetSpec;
use rcfd_mesh::overset::Stencil;
use rcfd_mesh::Mesh;
use std::f64::consts::PI;
use std::sync::Arc;

/// Depth of every 2-D mesh.
pub const DEPTH: f64 = 0.1;

/// Solver controls of every set-up (ADR 0219 PS).
pub const SOLVE: SolveControl = SolveControl {
    tol_abs: 1e-15,
    tol_rel: 1e-12,
    max_iter: 3000,
};

/// Records the failed checks and prints every check.
pub struct Checks(pub Vec<String>);

/// Displacement of the cylinder along x (ADR 0219 M10).
pub fn displacement(t: f64) -> f64 {
    if t <= 1.0 {
        -(0.5 * t - (PI * t).sin() / (2.0 * PI))
    } else {
        -(0.5 + (t - 1.0))
    }
}

/// Outer radius and grading of an O-grid of `n` radial cells from `r = 0.5` whose cells grow by 1.08 from 0.01 at the wall.
pub fn radial(n: usize) -> (f64, Grading) {
    let q: f64 = 1.08;
    let len = 0.01 * (q.powi(n as i32) - 1.0) / (q - 1.0);
    (0.5 + len, Grading::Expansion(q.powi(n as i32 - 1)))
}

pub fn bf_mesh() -> Mesh {
    let (r_out, g) = radial(66);
    cylinder_ogrid(96, 66, 0.5, r_out, g, DEPTH).unwrap()
}

/// Nodes from `x0` over `len` in `n` cells, the cell at the far end (`toward_end`) or at `x0` of size `h`.
pub fn graded(x0: f64, len: f64, n: usize, h: f64, toward_end: bool) -> Vec<f64> {
    let r = expansion_for_end_cell(n, len, h).unwrap();
    let r = if toward_end { r } else { 1.0 / r };
    axis_coords(n, len, Grading::Expansion(r))
        .unwrap()
        .into_iter()
        .map(|x| x0 + x)
        .collect()
}

pub fn walls_tr() -> Vec<String> {
    vec!["c_cylinder".to_string()]
}

/// Net flux through a patch.
pub fn patch_flux(geom: &FvGeometry, phi: &[f64], patch: &str) -> f64 {
    geom.mesh.patch(patch).unwrap().faces().map(|f| phi[f]).sum()
}

pub fn push(bytes: &mut Vec<u8>, x: f64) {
    bytes.extend_from_slice(&x.to_bits().to_le_bytes());
}

pub const U_FLOW: Vec3 = [1.0, 0.5, 0.0];

pub const DT_U: f64 = 0.01;

pub const T_END: f64 = 0.5;

/// Background cell size of level 1.
pub const H1: f64 = PI / 40.0;

/// Ring of every calculated component cell: 1 with a fringe face neighbour, `n + 1` with a face neighbour in ring `n`
/// (0 for every other cell).
pub fn rings(s: &OversetSolver) -> Vec<usize> {
    let n = s.geom.n_cells();
    let nb = s.conn.n_background_cells;
    let ov = &s.coupling.as_ref().unwrap().overset;
    let calc = |c: usize| c >= nb && s.conn.kind[c] == CellKind::Calculated;
    let mut ring = vec![0usize; n];
    let mut front: Vec<usize> = (nb..n)
        .filter(|&c| calc(c) && ov.neighbours(c).iter().any(|&q| s.conn.kind[q] == CellKind::Fringe))
        .collect();
    let mut k = 1;
    while !front.is_empty() {
        for &c in &front {
            ring[c] = k;
        }
        let mut next = Vec::new();
        for &c in &front {
            for &q in ov.neighbours(c) {
                if calc(q) && ring[q] == 0 && !next.contains(&q) {
                    next.push(q);
                }
            }
        }
        k += 1;
        front = next;
    }
    ring
}

pub const R2A: &str = "7aa14d1e2e2da052";

pub const R2B: &str = "75ac2daf13879872";

pub const Q: DonorInterpolation = DonorInterpolation::Quadratic;

pub const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-13,
    max_iter: 5000,
};

pub const HOLE: f64 = 3.1 * H1;

/// One set-up: the background at level `lb`, a component of half width `7.5 H` with `n_side` cells per side whose centre
/// lies at `(centre, centre)` (in units of `H`), `steps` steps to the time `end`.
#[derive(Clone, Copy)]
pub struct Case {
    pub lb: usize,
    pub n_side: usize,
    pub centre: f64,
    pub steps: usize,
    pub end: f64,
}

/// RE of ADR 0340: equal spacings, both fringes at the fraction 0.25 or 0.75 of a donor cell along the whole ring.
pub fn re(l: usize) -> Case {
    Case {
        lb: l,
        n_side: 15 * l,
        centre: 16.5 + 0.25 / l as f64,
        steps: 200 * l,
        end: 0.5,
    }
}

/// The stencil of the cell `c` in `conn`.
pub fn stencil_of(conn: &Connectivity, c: usize) -> Option<&Stencil> {
    conn.stencils.iter().find(|(k, _)| *k == c).map(|(_, s)| s)
}

pub fn same_stencil(a: &Stencil, b: &Stencil) -> bool {
    a.cells == b.cells
        && a.weights.len() == b.weights.len()
        && a.weights
            .iter()
            .zip(&b.weights)
            .all(|(x, y)| x.to_bits() == y.to_bits())
}

/// The background fringe stencils of `conn` replaced by those of `quad` (ADR 0340 Qb).
pub fn substitute_background_fringe(conn: &mut Connectivity, quad: &Connectivity) {
    let nb = conn.n_background_cells;
    for (c, stn) in conn.stencils.iter_mut() {
        if *c < nb {
            *stn = stencil_of(quad, *c)
                .expect("a fringe cell of both connectivities")
                .clone();
        }
    }
}

/// ADR 0340 QS on a substituted connectivity `conn` against the linear one `lin`: the number of component fringe stencils
/// that differ from the linear ones, and the number of background fringe stencils that do not have nine calculated
/// component cells with the linear donor first.
pub fn qs(conn: &Connectivity, lin: &Connectivity) -> (usize, usize) {
    let nb = conn.n_background_cells;
    let (mut comp_changed, mut bg_bad) = (0, 0);
    for (c, stn) in &conn.stencils {
        let l = stencil_of(lin, *c).expect("the same fringe cells");
        if *c >= nb {
            comp_changed += usize::from(!same_stencil(stn, l));
        } else {
            let ok = stn.cells.len() == 9
                && stn.cells[0] == l.cells[0]
                && stn
                    .cells
                    .iter()
                    .all(|&k| k >= nb && conn.kind[k] == CellKind::Calculated);
            bg_bad += usize::from(!ok);
        }
    }
    (comp_changed, bg_bad)
}

/// Times at which a run to `t = 0.5` keeps its state; every one is a whole number of steps at every level.
pub const TIMES: [f64; 5] = [0.0025, 0.025, 0.125, 0.25, 0.5];

/// Volume-weighted mean square.
#[derive(Default, Clone, Copy)]
pub struct Acc {
    pub w: f64,
    pub sum: f64,
    pub sq: f64,
}

impl Acc {
    pub fn add(&mut self, weight: f64, v: f64) {
        self.w += weight;
        self.sum += weight * v;
        self.sq += weight * v * v;
    }
    pub fn mean(&self) -> f64 {
        self.sum / self.w.max(1e-300)
    }
    pub fn rms(&self) -> f64 {
        (self.sq / self.w.max(1e-300)).sqrt()
    }
}

pub const STEPS: usize = 40;

/// A fixed pseudo-random number in [-1, 1] of a position.
pub fn jitter(x: Vec3, seed: f64) -> f64 {
    let v = (x[0] * 127.1 + x[1] * 311.7 + x[2] * 74.7 + seed).sin() * 43758.5453;
    2.0 * (v - v.floor()) - 1.0
}

pub fn distorted(mesh: &Mesh, lo: f64, hi: f64, dirs: &[usize], amp: f64, planar: bool) -> Mesh {
    let dirs = dirs.to_vec();
    warp(mesh, move |p| {
        let tol = 1e-9 * (hi - lo);
        if dirs.iter().any(|&d| p[d] - lo < tol || hi - p[d] < tol) {
            return p;
        }
        let key = if planar { [p[0], p[1], 0.0] } else { p };
        let mut q = p;
        for &d in &dirs {
            q[d] += amp * jitter(key, 1.0 + d as f64);
        }
        q
    })
    .unwrap()
}

pub const U0: Vec3 = [1.0, 0.5, 0.25];

pub const X0: Vec3 = [1.2, 1.2, 1.2];

pub const SHEAR: f64 = 0.5;

pub const PATCHES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];

/// The shear direction `a = (1, 2, 1) / sqrt(6)` and the gradient direction `b = (0, 1, -2) / sqrt(5)`.
pub fn dirs() -> (Vec3, Vec3) {
    (vec3::unit([1.0, 2.0, 1.0]), vec3::unit([0.0, 1.0, -2.0]))
}

/// The background of B3 (`distort`: of B3d).
pub fn background(distort: bool) -> Mesh {
    let bg = box_mesh([24; 3], [2.4; 3], [Grading::Uniform; 3]).unwrap();
    if distort {
        distorted(&bg, 0.0, 2.4, &[0, 1, 2], 0.015, false)
    } else {
        bg
    }
}

/// The component of B3 (`distort`: of B3d).
pub fn component(distort: bool) -> Mesh {
    let comp = box_mesh([14; 3], [1.4; 3], [Grading::Uniform; 3]).unwrap();
    if distort {
        distorted(&comp, 0.0, 1.4, &[0, 1, 2], 0.015, false)
    } else {
        comp
    }
}

/// The overset of ADR 0251 from a background and a component, with the donor interpolation `mode`.
pub fn overset(bg: &Mesh, comp: &Mesh, mode: DonorInterpolation) -> Overset {
    let spec = OversetSpec {
        outer_patches: ["c_xmin", "c_xmax", "c_ymin", "c_ymax", "c_zmin", "c_zmax"]
            .map(String::from)
            .to_vec(),
        hole: Arc::new(|x: Vec3| (0..3).map(|d| (x[d] - 0.7).abs()).fold(0.0, f64::max) < 0.15),
    };
    let mut ov = Overset::new(compose(bg, comp, "c_").unwrap(), spec).unwrap();
    if mode != DonorInterpolation::Linear {
        ov.set_donor_interpolation(mode);
    }
    ov
}

/// FNV-1a over bytes.
pub struct Fnv(pub u64);

impl Fnv {
    pub fn new() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
    pub fn bytes(&mut self, b: &[u8]) {
        for &x in b {
            self.0 ^= x as u64;
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    pub fn f64s(&mut self, v: impl IntoIterator<Item = f64>) {
        for x in v {
            self.bytes(&x.to_bits().to_le_bytes());
        }
    }
}

pub const G: FringeFlux = FringeFlux::PrescribedOwnGradient;

pub const DEFAULT: FringeFlux = FringeFlux::PressureEquation;

/// `RL(l, l)` of ADR 0246 with `200 l` steps to `t = 0.5`.
pub fn rl(l: usize) -> Case {
    Case {
        lb: l,
        n_side: 20 * l,
        centre: 16.5,
        steps: 200 * l,
        end: 0.5,
    }
}

pub const SIDES: [&str; 4] = ["xmin", "xmax", "ymin", "ymax"];

pub fn area_max(geom: &FvGeometry) -> f64 {
    geom.mesh
        .face_area_vectors()
        .iter()
        .map(|s| vec3::norm(*s))
        .fold(0.0, f64::max)
}

pub const UA_ACC: Vec3 = [2.0, 1.0, 0.0];

pub fn ua_u(t: f64) -> Vec3 {
    [1.0 + 2.0 * t, 0.5 + t, 0.0]
}

/// Measured once on the registration commit 4407610a (the library of main 56a14aa5) before any other run.
pub const B1_QUADRATIC: u64 = 0xe43a026a778e83b3;

pub const B1_LINEAR: u64 = 0x9c5ab1e5b21d5368;

pub const VA: f64 = 1.0;

pub const WZ: f64 = 0.5;

pub const QD: DonorInterpolation = DonorInterpolation::Quadratic;

pub const LD: DonorInterpolation = DonorInterpolation::Linear;

/// The couplings compared: the default, G of ADR 0347 (D5) and G with the second-order ring gradient of ADR 0409 (D6).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Default,
    G,
    Q,
}

pub fn apply(s: &mut OversetSolver, mode: Mode) {
    match mode {
        Mode::Default => {}
        Mode::G => s.set_fringe_flux(FringeFlux::PrescribedOwnGradient),
        Mode::Q => {
            s.set_fringe_flux(FringeFlux::PrescribedOwnGradient);
            s.set_second_order_ring_gradient(true);
        }
    }
}

pub fn mesh_a() -> Mesh {
    box_mesh(
        [5, 4, 3],
        [1.0, 0.8, 0.6],
        [Grading::Expansion(2.0), Grading::Symmetric(2.0), Grading::Uniform],
    )
    .unwrap()
}

pub type Motion = Box<dyn Fn(&Mesh, f64) -> Vec<Vec3>>;
