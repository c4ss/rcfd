//! Shared test helpers: the set-ups of the viscoelastic harmonic tests (ADR 0494 D2: the rods A, B and C of ADR 0491, their
//! models, the closed forms and the discrete chain with every nodal value, and the list of checks), and the small helpers
//! repeated byte for byte across the test files (materials, mesh rebuilds, vector arithmetic, FNV digests, refusal keys).
#![allow(dead_code)]

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::{hex_box, BOX_FACES};
use rcfd_fem::harmonic::HarmonicLoad;
use rcfd_fem::material::{PronyTerm, TimeTemperatureShift};
use rcfd_fem::{BlockProperty, Constraint, FemError, Material, SolidFormulation, SolidMesh, SolidModel};
use rcfd_linalg::complex::C64;
use rcfd_linalg::CsrMatrix;
use std::collections::BTreeSet;
use std::f64::consts::PI;

/// A list of measured values against their limits; every value is printed, the test fails at the end if any missed. A
/// value that is not finite is a miss.
pub struct Checks(pub Vec<String>);

impl Checks {
    pub fn new() -> Checks {
        Checks(Vec::new())
    }
    pub fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value <= limit;
        println!(
            "{name}: {value:.6e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    pub fn at_least(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value >= limit;
        println!(
            "{name}: {value:.6e} (limit >= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} < {limit:e}"));
        }
    }
    pub fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    pub fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

/// The largest of the values; infinite if any is not finite (a NaN must not hide behind `f64::max`).
pub fn worst(values: &[f64]) -> f64 {
    let mut w: f64 = 0.0;
    for &v in values {
        if !v.is_finite() {
            return f64::INFINITY;
        }
        w = w.max(v);
    }
    w
}

/// The smallest of the values; a non-finite value gives 0 (a miss of an `at_least`).
pub fn least(values: &[f64]) -> f64 {
    let mut w = f64::INFINITY;
    for &v in values {
        if !v.is_finite() {
            return 0.0;
        }
        w = w.min(v);
    }
    w
}

pub const L: f64 = 1.0;
pub const B: f64 = 0.05;
pub const A: f64 = B * B;
pub const RHO: f64 = 1200.0;
pub const E0: f64 = 2.0e9;
/// The total tip force, N.
pub const F: f64 = 1.0;
/// Rod A: equal weights.
pub const W_A: f64 = 2.0 / 21.0;
/// Rods B and C: unequal weights.
pub const G_B: f64 = 0.15;
pub const K_B: f64 = 0.05;
pub const NU_B: f64 = 0.3;
pub const T_REF: f64 = 373.0;
pub const T_RUN: f64 = 383.0;

pub fn g0(nu: f64) -> f64 {
    E0 / (2.0 * (1.0 + nu))
}

pub fn k0(nu: f64) -> f64 {
    E0 / (3.0 * (1.0 - 2.0 * nu))
}

pub fn base(nu: f64) -> Material {
    Material::isotropic_elastic(E0, nu, RHO, 0.0).unwrap()
}

/// The standard solid on the base `nu`: one term with the weights `g`, `k` and the time `tau`.
pub fn standard(nu: f64, g: f64, k: f64, tau: f64, shift: Option<TimeTemperatureShift>) -> Material {
    Material::viscoelastic(base(nu), vec![PronyTerm::new(g, k, tau).unwrap()], shift).unwrap()
}

pub fn wlf() -> TimeTemperatureShift {
    TimeTemperatureShift::wlf(T_REF, 17.44, 51.6).unwrap()
}

/// The branch factor `i x/(1 + i x)`, `x = omega tau`.
pub fn branch(w: f64, tau: f64) -> C64 {
    let ix = C64::new(0.0, w * tau);
    ix / (C64::ONE + ix)
}

/// `G*(omega)`, `K*(omega)` of the standard solid.
pub fn star(nu: f64, g: f64, k: f64, tau: f64, w: f64) -> (C64, C64) {
    let r = branch(w, tau);
    let gs = (C64::from_real(1.0 - g) + r.scale(g)).scale(g0(nu));
    let ks = (C64::from_real(1.0 - k) + r.scale(k)).scale(k0(nu));
    (gs, ks)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// Axial, the lateral motion held: modulus `K* + 4 G*/3`.
    Axial,
    /// Shear, `u_x = u_z = 0` held, the force along `y`: modulus `G*`.
    Shear,
}

/// A rod case of ADR 0491.
#[derive(Clone, Copy)]
pub struct Rod {
    pub kind: Kind,
    pub nu: f64,
    pub g: f64,
    pub k: f64,
    pub tau: f64,
    pub wc: f64,
}

impl Rod {
    pub fn new(kind: Kind, nu: f64, g: f64, k: f64) -> Rod {
        // the storage modulus at omega tau = 1
        let stored = match kind {
            Kind::Axial => k0(nu) * (1.0 - k / 2.0) + 4.0 / 3.0 * g0(nu) * (1.0 - g / 2.0),
            Kind::Shear => g0(nu) * (1.0 - g / 2.0),
        };
        let wc = PI / (2.0 * L) * (stored / RHO).sqrt();
        Rod {
            kind,
            nu,
            g,
            k,
            tau: 1.0 / wc,
            wc,
        }
    }
    pub fn material(&self) -> Material {
        standard(self.nu, self.g, self.k, self.tau, None)
    }
    /// The rod modulus at `w`.
    pub fn modulus(&self, w: f64) -> C64 {
        let (gs, ks) = star(self.nu, self.g, self.k, self.tau, w);
        match self.kind {
            Kind::Axial => ks + gs.scale(4.0 / 3.0),
            Kind::Shear => gs,
        }
    }
    /// The lateral modulus `K* - 2 G*/3` (the stress `sigma_yy = sigma_zz` per axial strain).
    pub fn lateral(&self, w: f64) -> C64 {
        let (gs, ks) = star(self.nu, self.g, self.k, self.tau, w);
        ks - gs.scale(2.0 / 3.0)
    }
    /// The rod modulus by the one-part route `E*/E_0` on the base modulus.
    pub fn wrong_modulus(&self, w: f64) -> C64 {
        let (gs, ks) = star(self.nu, self.g, self.k, self.tau, w);
        let young = (gs * ks).scale(9.0) / (ks.scale(3.0) + gs);
        young.scale(self.base_modulus() / E0)
    }
    /// The elastic base modulus of the rod state.
    pub fn base_modulus(&self) -> f64 {
        match self.kind {
            Kind::Axial => k0(self.nu) + 4.0 / 3.0 * g0(self.nu),
            Kind::Shear => g0(self.nu),
        }
    }
    /// The ten frequencies of ADR 0491.
    pub fn omegas(&self) -> Vec<f64> {
        (0..10).map(|k| self.wc * (0.9 + 0.2 * k as f64 / 9.0)).collect()
    }
    pub fn component(&self) -> usize {
        match self.kind {
            Kind::Axial => 0,
            Kind::Shear => 1,
        }
    }
}

pub fn rod_a() -> Rod {
    Rod::new(Kind::Axial, 0.0, W_A, W_A)
}

pub fn rod_b() -> Rod {
    Rod::new(Kind::Axial, NU_B, G_B, K_B)
}

pub fn rod_c() -> Rod {
    Rod::new(Kind::Shear, NU_B, G_B, K_B)
}

pub fn hold(m: &mut SolidModel, kind: Kind) {
    let (free, held) = match kind {
        Kind::Axial => (0, [1, 2]),
        Kind::Shear => (1, [0, 2]),
    };
    for c in held {
        m.add_constraint(Constraint::displacement("all", c, 0.0)).unwrap();
    }
    m.add_constraint(Constraint::displacement("xmin", free, 0.0)).unwrap();
}

pub fn rod_model(n: usize, kind: Kind, material: Material) -> SolidModel {
    let mesh = hex_box([0.0; 3], [L, B, B], [n, 1, 1]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", material).unwrap();
    hold(&mut m, kind);
    m
}

/// The two-material rod: elements `0 .. n/2` the material `left` (set `left`), the rest `right`.
pub fn two_rod(n: usize, kind: Kind, left: Material, right: Material) -> SolidModel {
    let mut mesh = hex_box([0.0; 3], [L, B, B], [n, 1, 1]).unwrap();
    mesh.add_element_set("left", (0..n / 2).collect()).unwrap();
    mesh.add_element_set("right", (n / 2..n).collect()).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("left", left).unwrap();
    m.add_material("right", right).unwrap();
    hold(&mut m, kind);
    m
}

pub fn tip_load(model: &SolidModel, component: usize) -> HarmonicLoad {
    let dofs = model.dof_map();
    let mut f = vec![0.0; dofs.n_equations()];
    for &a in model.mesh().node_set("xmax").unwrap() {
        f[dofs.equation(a, component).unwrap()] = F / 4.0;
    }
    HarmonicLoad::real(f).unwrap()
}

/// The nodal displacements of the 1-D chain of linear elements with consistent mass, the modulus of each element given,
/// clamped at node 0, the force `F` at the last node; complex Thomas algorithm (as ADR 0491, with every node returned).
pub fn chain_nodes(moduli: &[C64], w: f64) -> Vec<C64> {
    let n = moduli.len();
    let h = L / n as f64;
    let mm = RHO * A * h / 6.0;
    let mut diag = vec![C64::ZERO; n + 1];
    let mut off = vec![C64::ZERO; n + 1];
    for (e, &m) in moduli.iter().enumerate() {
        let kk = m.scale(A / h);
        let d = kk - C64::from_real(w * w * 2.0 * mm);
        diag[e] += d;
        diag[e + 1] += d;
        off[e] = -kk - C64::from_real(w * w * mm);
    }
    let mut dp: Vec<C64> = diag[1..].to_vec();
    let mut rp = vec![C64::ZERO; n];
    rp[n - 1] = C64::from_real(F);
    for j in 1..n {
        let m = off[j] / dp[j - 1];
        dp[j] -= m * off[j];
        let prev = rp[j - 1];
        rp[j] -= m * prev;
    }
    let mut x = vec![C64::ZERO; n + 1];
    x[n] = rp[n - 1] / dp[n - 1];
    for j in (1..n).rev() {
        x[j] = (rp[j - 1] - off[j] * x[j + 1]) / dp[j - 1];
    }
    x
}

/// The strain of each element of the chain, `(u_{e+1} - u_e)/h`.
pub fn element_strains(u: &[C64]) -> Vec<C64> {
    let h = L / (u.len() - 1) as f64;
    (0..u.len() - 1).map(|e| (u[e + 1] - u[e]).scale(1.0 / h)).collect()
}

pub fn rebuild(mesh: &SolidMesh, nodes: Vec<Vec3>) -> SolidMesh {
    let mut out = SolidMesh::new(nodes).unwrap();
    for b in mesh.blocks() {
        out.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for name in mesh.node_set_names() {
        out.add_node_set(name, mesh.node_set(name).unwrap().to_vec()).unwrap();
    }
    for name in mesh.element_set_names() {
        out.add_element_set(name, mesh.element_set(name).unwrap().to_vec())
            .unwrap();
    }
    for name in mesh.surface_set_names() {
        out.add_surface_set(name, mesh.surface_set(name).unwrap().to_vec())
            .unwrap();
    }
    out
}

pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

pub fn with_formulation(mut mesh: SolidMesh, f: SolidFormulation) -> SolidMesh {
    if f != SolidFormulation::Full {
        mesh.set_block_property(0, BlockProperty::solid(f)).unwrap();
    }
    mesh
}

pub fn digest_bytes<I: IntoIterator<Item = u8>>(bytes: I) -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    }
    h
}

pub fn boundary_nodes(mesh: &SolidMesh) -> BTreeSet<usize> {
    let mut s = BTreeSet::new();
    for f in BOX_FACES {
        s.extend(mesh.node_set(f).unwrap().iter().copied());
    }
    s
}

pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn rel(a: f64, b: f64) -> f64 {
    (a / b - 1.0).abs()
}

pub fn digest(v: &[f64]) -> u64 {
    digest_bytes(v.iter().flat_map(|x| x.to_bits().to_le_bytes()))
}

pub fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

pub fn fnv(words: impl IntoIterator<Item = u64>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for w in words {
        for b in w.to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

pub fn steel() -> Material {
    Material::isotropic_elastic(2.0e11, 0.3, 7850.0, 0.0).unwrap()
}

pub fn element_coords(mesh: &SolidMesh, e: usize) -> Vec<Vec3> {
    mesh.element_nodes(e).iter().map(|&n| mesh.nodes()[n]).collect()
}

pub fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

pub fn nodes_where(mesh: &SolidMesh, set: &str, keep: impl Fn(&Vec3) -> bool) -> Vec<usize> {
    mesh.node_set(set)
        .unwrap()
        .iter()
        .copied()
        .filter(|&n| keep(&mesh.nodes()[n]))
        .collect()
}

pub fn mv(m: &CsrMatrix, x: &[f64]) -> Vec<f64> {
    let mut y = vec![0.0; m.n];
    m.matvec(x, &mut y);
    y
}

pub fn key_of(e: &FemError) -> Option<&'static str> {
    match e {
        FemError::InvalidValue { key, .. } | FemError::FieldLength { key, .. } => Some(key),
        _ => None,
    }
}

pub fn refused_with<T>(r: rcfd_fem::Result<T>, key: &str) -> (bool, String) {
    match r {
        Ok(_) => (false, "accepted".to_string()),
        Err(e) => (key_of(&e) == Some(key), format!("{e}")),
    }
}

pub fn matvec(a: &CsrMatrix, x: &[f64]) -> Vec<f64> {
    let mut y = vec![0.0; a.n];
    a.matvec(x, &mut y);
    y
}

pub fn same_bits(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

pub fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn inf(v: &[f64]) -> f64 {
    v.iter().fold(0.0f64, |m, x| m.max(x.abs()))
}

pub fn symmetrise(a: &CsrMatrix) -> CsrMatrix {
    let mut t = Vec::with_capacity(2 * a.val.len());
    for r in 0..a.n {
        for p in a.row_ptr[r]..a.row_ptr[r + 1] {
            let c = a.col[p];
            t.push((r, c, 0.5 * a.val[p]));
            t.push((c, r, 0.5 * a.val[p]));
        }
    }
    CsrMatrix::from_triplets(a.n, t)
}

/// The builders of a [`rcfd_fem::nonlinear::TimeLoading`] (plain data: its lists in the order added).
pub trait Loading {
    fn load(self, history: rcfd_fem::transient::LoadHistory) -> Self;
    fn motion(self, history: rcfd_fem::transient::MotionHistory) -> Self;
}

impl Loading for rcfd_fem::nonlinear::TimeLoading {
    fn load(mut self, history: rcfd_fem::transient::LoadHistory) -> Self {
        self.loads.push(history);
        self
    }
    fn motion(mut self, history: rcfd_fem::transient::MotionHistory) -> Self {
        self.motions.push(history);
        self
    }
}

/// Node components with amplitudes scaled by a table.
pub fn motion_history(
    prescribed: Vec<rcfd_fem::constraint::Prescribed>,
    table: rcfd_fem::transient::LoadTable,
) -> rcfd_fem::transient::MotionHistory {
    rcfd_fem::transient::MotionHistory { prescribed, table }
}

/// Rayleigh damping of ratio `zeta` at `omega_1` and `omega_2`: `alpha = 2 zeta w1 w2/(w1 + w2)`, `beta = 2 zeta/(w1 + w2)`.
pub fn rayleigh_from_ratio(zeta: f64, omega_1: f64, omega_2: f64) -> rcfd_fem::transient::Rayleigh {
    let s = omega_1 + omega_2;
    rcfd_fem::transient::Rayleigh {
        mass: 2.0 * zeta * omega_1 * omega_2 / s,
        stiffness: 2.0 * zeta / s,
    }
}

/// The consistent nodal load `f_a = int N_a b(x) dV` of a body force per unit volume given by a function of position,
/// with each element's mass rule; one entry per node, in node order.
pub fn body_force_loads<F>(model: &SolidModel, b: F) -> rcfd_fem::Result<Vec<rcfd_fem::loads::NodalForceAt>>
where
    F: Fn(Vec3) -> Vec3,
{
    let mesh = model.mesh();
    let mut f = vec![0.0; 3 * mesh.nodes().len()];
    for e in 0..mesh.n_elements() {
        let element = rcfd_fem::element::element_for(mesh.element_kind(e));
        let nodes = mesh.element_nodes(e);
        let coords: Vec<Vec3> = nodes.iter().map(|&n| mesh.nodes()[n]).collect();
        let mut fe = vec![[0.0; 3]; nodes.len()];
        for ip in element.integration_points(&coords, element.mass_rule()).unwrap() {
            let bq = b(ip.geometry.x);
            assert!(bq.iter().all(|c| c.is_finite()), "body force {bq:?} is not finite");
            for (fa, na) in fe.iter_mut().zip(&ip.geometry.n) {
                for i in 0..3 {
                    fa[i] += ip.weight * na * bq[i];
                }
            }
        }
        for (&node, fa) in nodes.iter().zip(&fe) {
            for k in 0..3 {
                f[3 * node + k] += fa[k];
            }
        }
    }
    Ok(f.chunks(3)
        .enumerate()
        .map(|(node, c)| rcfd_fem::loads::NodalForceAt::new(node, [c[0], c[1], c[2]]))
        .collect())
}

/// The consistent nodal forces of a load `t(x, x_u x x_v)` on the Hex20 faces of a surface set (3 x 3 Gauss), sorted by
/// node.
fn hex20_set_loads<T>(mesh: &SolidMesh, set: &str, t: T) -> Vec<rcfd_fem::loads::NodalForceAt>
where
    T: Fn(Vec3, Vec3) -> Vec3,
{
    let faces = mesh.surface_set(set).unwrap();
    let mut acc: std::collections::BTreeMap<usize, Vec3> = std::collections::BTreeMap::new();
    for &face in faces {
        assert_eq!(mesh.element_kind(face.element), rcfd_fem::ElementKind::Hex20);
        let nodes = mesh.face_nodes(face);
        let coords: Vec<Vec3> = nodes.iter().map(|&n| mesh.nodes()[n]).collect();
        let mut fe = [[0.0; 3]; 8];
        for (uv, w) in rcfd_fem::hex20::face_rule() {
            let (n, d) = rcfd_fem::hex20::face_shape_functions(uv);
            let mut xu = [0.0; 3];
            let mut xv = [0.0; 3];
            let mut xq = [0.0; 3];
            for ((xa, da), na) in coords.iter().zip(&d).zip(&n) {
                for i in 0..3 {
                    xu[i] += xa[i] * da[0];
                    xv[i] += xa[i] * da[1];
                    xq[i] += xa[i] * na;
                }
            }
            let tq = t(xq, rcfd_core::vec3::cross(xu, xv));
            assert!(tq.iter().all(|c| c.is_finite()), "face load {tq:?} is not finite");
            for (fa, na) in fe.iter_mut().zip(&n) {
                for i in 0..3 {
                    fa[i] += w * na * tq[i];
                }
            }
        }
        for (&node, fa) in nodes.iter().zip(&fe) {
            let e = acc.entry(node).or_insert([0.0; 3]);
            for i in 0..3 {
                e[i] += fa[i];
            }
        }
    }
    acc.into_iter()
        .map(|(n, f)| rcfd_fem::loads::NodalForceAt::new(n, f))
        .collect()
}

/// The consistent nodal forces of a uniform pressure `p` on the Hex20 faces of a surface set.
pub fn pressure_loads(mesh: &SolidMesh, set: &str, p: f64) -> rcfd_fem::Result<Vec<rcfd_fem::loads::NodalForceAt>> {
    Ok(hex20_set_loads(mesh, set, |_, a| [-p * a[0], -p * a[1], -p * a[2]]))
}

/// The consistent nodal forces of a uniform traction `t` (force per area) on the Hex20 faces of a surface set.
pub fn traction_loads(mesh: &SolidMesh, set: &str, t: Vec3) -> rcfd_fem::Result<Vec<rcfd_fem::loads::NodalForceAt>> {
    Ok(hex20_set_loads(mesh, set, |_, a| {
        let s = rcfd_core::vec3::norm(a);
        [t[0] * s, t[1] * s, t[2] * s]
    }))
}

/// The consistent nodal forces of a traction given by a function of position on the Hex20 faces of a surface set.
pub fn traction_field_loads<F>(
    mesh: &SolidMesh,
    set: &str,
    t: F,
) -> rcfd_fem::Result<Vec<rcfd_fem::loads::NodalForceAt>>
where
    F: Fn(Vec3) -> Vec3,
{
    Ok(hex20_set_loads(mesh, set, |x, a| {
        let s = rcfd_core::vec3::norm(a);
        let v = t(x);
        [v[0] * s, v[1] * s, v[2] * s]
    }))
}

/// The table of the storage modulus `E'` and the loss factor `E''/E'` of a viscoelastic material at the frequencies
/// `frequencies` in Hz.
pub fn modulus_table(
    material: &Material,
    frequencies: &[f64],
    temperature: Option<f64>,
) -> rcfd_fem::Result<rcfd_fem::harmonic_direct::ModulusTable> {
    let mut storage = Vec::with_capacity(frequencies.len());
    let mut loss = Vec::with_capacity(frequencies.len());
    for &f in frequencies {
        let y = rcfd_fem::mat_visco::complex_moduli(material, 2.0 * PI * f, temperature)?.young;
        storage.push(y.re);
        loss.push(y.im / y.re);
    }
    rcfd_fem::harmonic_direct::ModulusTable::new(frequencies.to_vec(), storage, loss)
}

/// The phase `x` wrapped to `(-pi, pi]`.
pub fn wrap_phase(x: f64) -> f64 {
    let w = x.rem_euclid(2.0 * PI);
    if w > PI {
        w - 2.0 * PI
    } else {
        w
    }
}

fn norm2(v: &[f64]) -> f64 {
    v.iter().map(|t| t * t).sum::<f64>().sqrt()
}

/// Residual statistics of a solution `x` of `A x = b`. Norms are 2-norms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResidualStatistics {
    /// `|b - A x| / |b|` with the residual in working precision (`CsrMatrix::residual`).
    pub rho_w: f64,
    /// `|r_x| / |b|`, `r_x` the compensated residual: the true relative residual.
    pub rho_x: f64,
    /// `eps || |A| |x| || / |b|`: the evaluation floor of `rho_w`.
    pub phi_w: f64,
    /// `(u / sqrt 3) || (sum_j a_ij^2 x_j^2)^(1/2) || / |b|`, `u = eps / 2`: the representability floor of `rho_x`.
    pub phi_rep: f64,
    /// `|r_x| / (|| |A| |x| || + |b|)`: a normwise backward-error statistic.
    pub omega: f64,
}

/// The [`ResidualStatistics`] of `x`. A zero right-hand side gives zeros (and `omega` from the residual alone).
pub fn residual_statistics(a: &CsrMatrix, b: &[f64], x: &[f64]) -> ResidualStatistics {
    let bn = norm2(b);
    let mut rw = vec![0.0; a.n];
    a.residual(b, x, &mut rw);
    let rx = rcfd_fem::refine::residual_compensated(a, b, x);
    let mut abs_sum = vec![0.0; a.n];
    let mut rss = vec![0.0; a.n];
    for i in 0..a.n {
        let (mut t, mut q) = (0.0, 0.0);
        for k in a.row_ptr[i]..a.row_ptr[i + 1] {
            let v = a.val[k] * x[a.col[k]];
            t += v.abs();
            q += v * v;
        }
        abs_sum[i] = t;
        rss[i] = q.sqrt();
    }
    let (rwn, rxn, an, sn) = (norm2(&rw), norm2(&rx), norm2(&abs_sum), norm2(&rss));
    let rel = |v: f64| if bn > 0.0 { v / bn } else { 0.0 };
    let u = f64::EPSILON / 2.0;
    let den = an + bn;
    ResidualStatistics {
        rho_w: rel(rwn),
        rho_x: rel(rxn),
        phi_w: rel(f64::EPSILON * an),
        phi_rep: rel(u / 3f64.sqrt() * sn),
        omega: if den > 0.0 { rxn / den } else { 0.0 },
    }
}

/// The compensated dot product (`two_product` and `two_sum`, sequential).
fn dot2(x: &[f64], y: &[f64]) -> f64 {
    if x.is_empty() {
        return 0.0;
    }
    let (mut p, mut s) = rcfd_fem::refine::two_product(x[0], y[0]);
    for (&a, &b) in x.iter().zip(y).skip(1) {
        let (h, r) = rcfd_fem::refine::two_product(a, b);
        let (pn, q) = rcfd_fem::refine::two_sum(p, h);
        p = pn;
        s += q + r;
    }
    p + s
}

/// `|x^T r_x| / |b^T x|`, `r_x` the compensated residual: the energy defect of `x`.
pub fn energy_defect(a: &CsrMatrix, b: &[f64], x: &[f64]) -> f64 {
    let r = rcfd_fem::refine::residual_compensated(a, b, x);
    let num = dot2(x, &r).abs();
    let work = dot2(b, x);
    if num == 0.0 {
        0.0
    } else {
        num / work.abs()
    }
}
