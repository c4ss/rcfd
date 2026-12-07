//! Flexible rotor on bearings in the stationary frame: shaft, discs, bearings; whirl, critical speeds, stability,
//! unbalance response.
//!
//! A [`RotorModel`] is a list of stations along the spin axis `z` with four unknowns each in stationary axes, `(u_x,
//! u_y, theta_x, theta_y)`, spinning at `Omega >= 0` about `+z`. Shaft elements are the F-391 Timoshenko element of one
//! bending plane in each of the planes `X = (u_x, theta_y)` and `Y = (u_y, -theta_x)` (`beam::plane_stiffness`,
//! `beam::plane_mass`), with the gyroscopic matrix `G = [[0, P], [-P, 0]]`, `P = int rho I_p N_psi^T N_psi` from the
//! same section-rotation functions; rigid discs (mass, transverse and polar inertia); bearings with 2 x 2 stiffness and
//! damping matrices (cross-coupling allowed); pins and clamps. The equations are `M q_tt + (C + Omega G) q_t + K q =
//! f`.
//!
//! Massless undamped unknowns are condensed statically. [`RotorModel::whirl`] solves the quadratic problem by the
//! solver in the scaled time and labels each mode forward or backward by the sense of its orbit, the mass-weighted
//! whirl number of D5 (`Whirl`); degenerate roots are resolved into circular orbits. The speed is flagged unstable by
//! the rule and no unstable mode is dropped. [`RotorModel::critical_speeds`] solves the undamped synchronous problem `K
//! z = Omega^2 (M - i G) z` by a Hermitian Jacobi method; [`RotorModel::harmonic_response`] and
//! [`RotorModel::unbalance_response`] the complex dynamic stiffness; [`RotorModel::campbell`] tracks the modes over the
//! speeds by the complex-line tracker into the split Campbell table.

use crate::beam::{plane_mass, plane_stiffness};
use crate::error::invalid;
use crate::error::{FemError, Result};
use crate::mesh::BeamSection;
use crate::model::Material;
use crate::rotating::Whirl;
pub use rcfd_linalg::complex::C64;

/// Roots (or critical-speed eigenvalues) within this relative distance form a degenerate cluster.
pub const CLUSTER_TOLERANCE: f64 = 1e-8;

/// The off-diagonal Frobenius norm at which the Hermitian Jacobi method stops, relative to the whole.
const JACOBI_TOLERANCE: f64 = 1e-15;

/// Sweeps of the Hermitian Jacobi method before the solve is refused.
const JACOBI_SWEEPS: usize = 100;

/// A rigid disc at a station.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Disc {
    /// Mass, kg.
    pub mass: f64,
    /// Transverse moment of inertia about the station, kg m^2.
    pub transverse: f64,
    /// Polar moment of inertia, kg m^2.
    pub polar: f64,
}

/// A bearing at a station: the force on the rotor is `f = -k u - c u_t` on `(u_x, u_y)`. `k[0][1] != k[1][0]` is a
/// cross-coupled stiffness; `k = 0` is an external damper.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bearing {
    /// Stiffness `[[kxx, kxy], [kyx, kyy]]`, N/m.
    pub k: [[f64; 2]; 2],
    /// Damping `[[cxx, cxy], [cyx, cyy]]`, N s/m.
    pub c: [[f64; 2]; 2],
}

impl Bearing {
    /// A bearing with the given matrices.
    pub fn new(k: [[f64; 2]; 2], c: [[f64; 2]; 2]) -> Bearing {
        Bearing { k, c }
    }
    /// An isotropic bearing `k I`, `c I`.
    pub fn isotropic(k: f64, c: f64) -> Bearing {
        Bearing {
            k: [[k, 0.0], [0.0, k]],
            c: [[c, 0.0], [0.0, c]],
        }
    }
}

/// A bearing whose coefficients are a table in the spin: knots `speeds` (finite, `>= 0`, strictly increasing) with one
/// [`Bearing`] per knot, interpolated linearly in the spin, entry by entry, and held at the end values outside
/// `[speeds[0], speeds[last]]` (clamped). A one-knot table is a constant bearing.
#[derive(Debug, Clone, PartialEq)]
pub struct SpeedBearing {
    speeds: Vec<f64>,
    bearings: Vec<Bearing>,
}

impl SpeedBearing {
    /// A table (key `"speed_bearing"`: empty, lengths differ, speeds not finite or `< 0` or not strictly increasing, a
    /// non-finite entry).
    pub fn new(speeds: Vec<f64>, bearings: Vec<Bearing>) -> Result<SpeedBearing> {
        if speeds.is_empty() || speeds.len() != bearings.len() {
            return Err(invalid(
                "speed_bearing",
                format!(
                    "a table needs one bearing per knot and at least one knot (got {} speeds, {} bearings)",
                    speeds.len(),
                    bearings.len()
                ),
            ));
        }
        for (i, s) in speeds.iter().enumerate() {
            if !(s.is_finite() && *s >= 0.0) || (i > 0 && *s <= speeds[i - 1]) {
                return Err(invalid(
                    "speed_bearing",
                    format!("knot {i} at {s} rad/s is not finite, >= 0 and above the previous knot"),
                ));
            }
        }
        if bearings
            .iter()
            .any(|b| b.k.iter().chain(b.c.iter()).flatten().any(|v| !v.is_finite()))
        {
            return Err(invalid("speed_bearing", "a table entry is not finite".to_string()));
        }
        Ok(SpeedBearing { speeds, bearings })
    }

    /// The knots, rad/s.
    pub fn speeds(&self) -> &[f64] {
        &self.speeds
    }

    /// The bearings at the knots.
    pub fn bearings(&self) -> &[Bearing] {
        &self.bearings
    }

    /// The bearing at `speed`: a knot gives the stored bearing unchanged, identical neighbours give the first,
    /// otherwise linear interpolation; outside the table the end bearing.
    pub fn at(&self, speed: f64) -> Bearing {
        let n = self.speeds.len();
        if speed.is_nan() || speed <= self.speeds[0] {
            return self.bearings[0];
        }
        if speed >= self.speeds[n - 1] {
            return self.bearings[n - 1];
        }
        let i = self.speeds.partition_point(|&s| s <= speed) - 1;
        if speed == self.speeds[i] {
            return self.bearings[i];
        }
        let (a, b) = (&self.bearings[i], &self.bearings[i + 1]);
        let same = |p: &[[f64; 2]; 2], q: &[[f64; 2]; 2]| {
            p.iter()
                .flatten()
                .zip(q.iter().flatten())
                .all(|(u, v)| u.to_bits() == v.to_bits())
        };
        if same(&a.k, &b.k) && same(&a.c, &b.c) {
            return *a;
        }
        let t = (speed - self.speeds[i]) / (self.speeds[i + 1] - self.speeds[i]);
        let lerp = |p: &[[f64; 2]; 2], q: &[[f64; 2]; 2]| {
            let mut o = [[0.0; 2]; 2];
            for r in 0..2 {
                for c in 0..2 {
                    o[r][c] = p[r][c] + t * (q[r][c] - p[r][c]);
                }
            }
            o
        };
        Bearing {
            k: lerp(&a.k, &b.k),
            c: lerp(&a.c, &b.c),
        }
    }
}

/// One shaft element of a [`RotorModel`].
#[derive(Debug, Clone, PartialEq)]
pub struct ShaftElement {
    /// The two stations.
    pub nodes: [usize; 2],
    /// The (axisymmetric) section.
    pub section: BeamSection,
    /// The isotropic elastic material.
    pub material: Material,
}

/// A flexible rotor on bearings.
#[derive(Debug, Clone, PartialEq)]
pub struct RotorModel {
    z: Vec<f64>,
    shafts: Vec<ShaftElement>,
    discs: Vec<(usize, Disc)>,
    bearings: Vec<(usize, Bearing)>,
    speed_bearings: Vec<(usize, SpeedBearing)>,
    fixed: Vec<bool>,
}

/// The dense matrices of a [`RotorModel`] on all `4 N` station unknowns (row-major), with the fixed unknowns marked.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RotorMatrices {
    /// `4 N`.
    pub n: usize,
    /// Mass.
    pub m: Vec<f64>,
    /// Stiffness (not symmetric with cross-coupled bearings).
    pub k: Vec<f64>,
    /// Bearing damping.
    pub c: Vec<f64>,
    /// The gyroscopic matrix per unit spin, skew bit for bit.
    pub g: Vec<f64>,
    /// Whether each unknown is fixed (pins, clamps).
    pub fixed: Vec<bool>,
}

/// An undamped critical speed.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CriticalSpeed {
    /// The spin at which a whirl frequency equals the spin, rad/s.
    pub speed: f64,
    /// The whirl number of the synchronous mode.
    pub whirl: f64,
    /// Forward (reached by unbalance), backward or neutral (a straight-line orbit of anisotropic bearings).
    pub direction: Whirl,
    /// The shape per station.
    pub shape: Vec<[C64; 4]>,
}

fn finite_nonneg(v: f64) -> bool {
    v.is_finite() && v >= 0.0
}

impl RotorModel {
    /// A model with stations at the axial positions `z` (finite, strictly increasing; key `"nodes"`).
    pub fn new(z: Vec<f64>) -> Result<RotorModel> {
        if z.is_empty() {
            return Err(invalid("nodes", "the rotor has no station".to_string()));
        }
        for (i, v) in z.iter().enumerate() {
            if !v.is_finite() {
                return Err(invalid("nodes", format!("station {i} at {v} is not finite")));
            }
            if i > 0 && *v <= z[i - 1] {
                return Err(invalid(
                    "nodes",
                    format!(
                        "station {i} at {v} m does not follow station {} at {} m",
                        i - 1,
                        z[i - 1]
                    ),
                ));
            }
        }
        let n = z.len();
        Ok(RotorModel {
            z,
            shafts: Vec::new(),
            discs: Vec::new(),
            bearings: Vec::new(),
            speed_bearings: Vec::new(),
            fixed: vec![false; 4 * n],
        })
    }

    fn check_node(&self, node: usize) -> Result<()> {
        if node < self.z.len() {
            Ok(())
        } else {
            Err(invalid(
                "node",
                format!("station {node} does not exist ({} stations)", self.z.len()),
            ))
        }
    }

    /// The axial positions of the stations, m.
    pub fn stations(&self) -> &[f64] {
        &self.z
    }
    /// The shaft elements.
    pub fn shafts(&self) -> &[ShaftElement] {
        &self.shafts
    }
    /// The discs with their stations.
    pub fn discs(&self) -> &[(usize, Disc)] {
        &self.discs
    }
    /// The bearings with their stations.
    pub fn bearings(&self) -> &[(usize, Bearing)] {
        &self.bearings
    }

    /// A shaft element between stations `a` and `b`: the section must be axisymmetric (`I_y == I_z`, `shear_y ==
    /// shear_z`; key `"section"`), the material isotropic elastic (key `"material"`).
    pub fn add_shaft(&mut self, a: usize, b: usize, section: BeamSection, material: &Material) -> Result<()> {
        self.check_node(a)?;
        self.check_node(b)?;
        if a == b {
            return Err(invalid("node", format!("a shaft element joins station {a} to itself")));
        }
        if section.i_y() != section.i_z() || section.shear_y() != section.shear_z() {
            return Err(invalid(
                "section",
                format!(
                    "the section is not axisymmetric (I_y {:e}, I_z {:e}, shear factors {}, {}): a non-axisymmetric shaft has \
                     time-varying matrices in the stationary frame",
                    section.i_y(),
                    section.i_z(),
                    section.shear_y(),
                    section.shear_z()
                ),
            ));
        }
        if !matches!(material, Material::IsotropicElastic { .. }) {
            return Err(invalid(
                "material",
                format!("the shaft takes an isotropic elastic material, not {}", material.name()),
            ));
        }
        let (lo, hi) = if a < b { (a, b) } else { (b, a) };
        self.shafts.push(ShaftElement {
            nodes: [lo, hi],
            section,
            material: material.clone(),
        });
        Ok(())
    }

    /// A rigid disc at a station (each value finite and `>= 0`; key `"disc"`).
    pub fn add_disc(&mut self, node: usize, disc: Disc) -> Result<()> {
        self.check_node(node)?;
        if !(finite_nonneg(disc.mass) && finite_nonneg(disc.transverse) && finite_nonneg(disc.polar)) {
            return Err(invalid(
                "disc",
                format!("the disc at station {node} needs a finite mass and inertias >= 0: {disc:?}"),
            ));
        }
        self.discs.push((node, disc));
        Ok(())
    }

    /// A bearing at a station (finite entries; key `"bearing"`).
    pub fn add_bearing(&mut self, node: usize, bearing: Bearing) -> Result<()> {
        self.check_node(node)?;
        if bearing
            .k
            .iter()
            .chain(bearing.c.iter())
            .flatten()
            .any(|v| !v.is_finite())
        {
            return Err(invalid(
                "bearing",
                format!("the bearing at station {node} has a non-finite entry: {bearing:?}"),
            ));
        }
        self.bearings.push((node, bearing));
        Ok(())
    }

    /// The speed-dependent bearings.
    pub fn speed_bearings(&self) -> &[(usize, SpeedBearing)] {
        &self.speed_bearings
    }

    /// The dense matrices on all station unknowns.
    ///
    /// With speed-dependent bearings these are the matrices at spin 0 ([`matrices_at`](Self::matrices_at)).
    pub fn matrices(&self) -> RotorMatrices {
        self.matrices_at(0.0)
    }

    /// The dense matrices at the spin `spin`, rad/s: the speed-dependent bearings are evaluated there. Without speed
    /// bearings this is [`matrices`](Self::matrices) for every `spin`.
    pub fn matrices_at(&self, spin: f64) -> RotorMatrices {
        let n = 4 * self.z.len();
        let mut m = vec![0.0; n * n];
        let mut k = vec![0.0; n * n];
        let mut c = vec![0.0; n * n];
        let mut g = vec![0.0; n * n];
        for s in &self.shafts {
            let [a, b] = s.nodes;
            let l = self.z[b] - self.z[a];
            let e = s.material.youngs_modulus();
            let gm = e / (2.0 * (1.0 + s.material.poisson_ratio()));
            let rho = s.material.density();
            let sec = &s.section;
            let ei = e * sec.i_y();
            let ks = sec.shear_y() * gm * sec.area();
            let kp = plane_stiffness(ei, ks, l);
            let mp = plane_mass(rho * sec.area(), rho * sec.i_y(), ei, ks, l);
            let pp = plane_mass(0.0, rho * (sec.i_y() + sec.i_z()), ei, ks, l);
            let px = [4 * a, 4 * a + 3, 4 * b, 4 * b + 3];
            let py = [4 * a + 1, 4 * a + 2, 4 * b + 1, 4 * b + 2];
            let sy = [1.0, -1.0, 1.0, -1.0];
            for i in 0..4 {
                for j in 0..4 {
                    k[px[i] * n + px[j]] += kp[i][j];
                    m[px[i] * n + px[j]] += mp[i][j];
                    k[py[i] * n + py[j]] += sy[i] * sy[j] * kp[i][j];
                    m[py[i] * n + py[j]] += sy[i] * sy[j] * mp[i][j];
                    let v = pp[i][j] * sy[j];
                    g[px[i] * n + py[j]] += v;
                    g[py[j] * n + px[i]] -= v;
                }
            }
        }
        for (node, d) in &self.discs {
            let o = 4 * node;
            m[o * n + o] += d.mass;
            m[(o + 1) * n + o + 1] += d.mass;
            m[(o + 2) * n + o + 2] += d.transverse;
            m[(o + 3) * n + o + 3] += d.transverse;
            g[(o + 2) * n + o + 3] += d.polar;
            g[(o + 3) * n + o + 2] -= d.polar;
        }
        let mut add_bearing = |node: usize, br: &Bearing| {
            let o = 4 * node;
            for a in 0..2 {
                for b in 0..2 {
                    k[(o + a) * n + o + b] += br.k[a][b];
                    c[(o + a) * n + o + b] += br.c[a][b];
                }
            }
        };
        for (node, br) in &self.bearings {
            add_bearing(*node, br);
        }
        for (node, table) in &self.speed_bearings {
            add_bearing(*node, &table.at(spin));
        }
        RotorMatrices {
            n,
            m,
            k,
            c,
            g,
            fixed: self.fixed.clone(),
        }
    }

    fn free(&self) -> Vec<usize> {
        (0..self.fixed.len()).filter(|&i| !self.fixed[i]).collect()
    }

    /// The undamped critical speeds, ascending, each with its direction. Refuses a stiffness that is not symmetric
    /// (`"cross_coupling"`) or not positive definite (`"stiffness"`).
    pub fn critical_speeds(&self) -> Result<Vec<CriticalSpeed>> {
        self.critical_speeds_with(&self.matrices())
    }

    #[allow(clippy::too_many_lines)] // one pass over the steps of the method; a split would only move them
    fn critical_speeds_with(&self, mats: &RotorMatrices) -> Result<Vec<CriticalSpeed>> {
        let free = self.free();
        let nf = free.len();
        if nf == 0 {
            return Err(invalid("stiffness", "every unknown is fixed".to_string()));
        }
        let nt = mats.n;
        let mut mf = vec![0.0; nf * nf];
        let mut kf = vec![0.0; nf * nf];
        let mut gf = vec![0.0; nf * nf];
        for (i, &p) in free.iter().enumerate() {
            for (j, &q) in free.iter().enumerate() {
                mf[i * nf + j] = mats.m[p * nt + q];
                kf[i * nf + j] = mats.k[p * nt + q];
                gf[i * nf + j] = mats.g[p * nt + q];
            }
        }
        for i in 0..nf {
            for j in 0..i {
                if kf[i * nf + j].to_bits() != kf[j * nf + i].to_bits() {
                    return Err(invalid(
                        "cross_coupling",
                        format!(
                            "the stiffness is not symmetric at unknowns {}, {} ({:e} against {:e}): a cross-coupled rotor has \
                             no real critical-speed problem; use whirl and its stability",
                            free[i],
                            free[j],
                            kf[i * nf + j],
                            kf[j * nf + i]
                        ),
                    ));
                }
            }
        }
        let zero = |i: usize| -> bool {
            (0..nf).all(|j| {
                mf[i * nf + j] == 0.0 && mf[j * nf + i] == 0.0 && gf[i * nf + j] == 0.0 && gf[j * nf + i] == 0.0
            })
        };
        let cond = Condensation::new(&kf, nf, &(0..nf).map(zero).collect::<Vec<_>>())?;
        let na = cond.kept.len();
        let mut ka = cond.k.clone();
        for i in 0..na {
            for j in 0..i {
                let s = 0.5 * (ka[i * na + j] + ka[j * na + i]);
                ka[i * na + j] = s;
                ka[j * na + i] = s;
            }
        }
        let l = cholesky_real(&ka, na).ok_or_else(|| {
            invalid(
                "stiffness",
                "the stiffness is not positive definite (a free rotor or a mechanism): no critical speed".to_string(),
            )
        })?;
        let pick = |a: &[f64]| -> Vec<f64> {
            let mut o = vec![0.0; na * na];
            for (i, &p) in cond.kept.iter().enumerate() {
                for (j, &q) in cond.kept.iter().enumerate() {
                    o[i * na + j] = a[p * nf + q];
                }
            }
            o
        };
        let am = congruence(&l, &pick(&mf), na);
        let ag = congruence(&l, &pick(&gf), na);
        // A = L^-1 (M - i G) L^-T, Hermitian.
        let mut a = vec![C64::ZERO; na * na];
        for i in 0..na {
            for j in 0..na {
                let re = 0.5 * (am[i * na + j] + am[j * na + i]);
                let im = -0.5 * (ag[i * na + j] - ag[j * na + i]);
                a[i * na + j] = C64::new(re, im);
            }
        }
        let (mu, y) = hermitian_jacobi(&a, na)?;
        let sense = sense_matrix(mats);
        let mut found: Vec<(f64, Vec<C64>)> = Vec::new();
        for (k, &m) in mu.iter().enumerate() {
            if m.is_nan() || m <= 0.0 {
                continue;
            }
            // z = L^-T y
            let mut z: Vec<C64> = (0..na).map(|i| y[i * na + k]).collect();
            for i in (0..na).rev() {
                let mut s = z[i];
                for p in i + 1..na {
                    s -= z[p].scale(l[p * na + i]);
                }
                z[i] = s.scale(1.0 / l[i * na + i]);
            }
            found.push((m, to_full(&cond.expand(&z), &free, nt)));
        }
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut vecs: Vec<Vec<C64>> = found.iter().map(|f| f.1.clone()).collect();
        let mut i = 0;
        while i < found.len() {
            let mut j = i + 1;
            while j < found.len() && (found[j].0 - found[i].0).abs() <= CLUSTER_TOLERANCE * found[i].0 {
                j += 1;
            }
            if j - i > 1 {
                resolve_cluster(&mut vecs[i..j], &mats.m, &sense, nt);
            }
            i = j;
        }
        let mut out: Vec<CriticalSpeed> = found
            .iter()
            .zip(vecs)
            .map(|((m, _), x)| {
                let kappa = whirl_number(&x, &mats.m, &sense, nt);
                CriticalSpeed {
                    speed: 1.0 / m.sqrt(),
                    whirl: kappa,
                    direction: Whirl::of(kappa),
                    shape: stations(&x),
                }
            })
            .collect();
        out.sort_by(|a, b| a.speed.total_cmp(&b.speed).then(b.whirl.total_cmp(&a.whirl)));
        Ok(out)
    }
}

fn stations(x: &[C64]) -> Vec<[C64; 4]> {
    x.chunks(4).map(|c| [c[0], c[1], c[2], c[3]]).collect()
}

fn to_full(x: &[C64], free: &[usize], nt: usize) -> Vec<C64> {
    let mut o = vec![C64::ZERO; nt];
    for (v, &p) in x.iter().zip(free) {
        o[p] = *v;
    }
    o
}

/// The skew sense matrix `S` on all station unknowns (dense, row-major): `S[(i, cx), (j, dy)] = -t P_m`, `S[(i, cy),
/// (j, dx)] = s P_m`, `P_m = (M_X + M_Y)/2` between the plane-`X` unknowns, `(cx, cy, s)` in `{(u_x, u_y, 1), (theta_y,
/// theta_x, -1)}`.
fn sense_matrix(mats: &RotorMatrices) -> Vec<f64> {
    let n = mats.n;
    let ns = n / 4;
    let pairs = [(0usize, 1usize, 1.0), (3, 2, -1.0)];
    let mut s = vec![0.0; n * n];
    for i in 0..ns {
        for j in 0..ns {
            for &(cx, cy, si) in &pairs {
                for &(dx, dy, tj) in &pairs {
                    let mx = mats.m[(4 * i + cx) * n + 4 * j + dx];
                    let my = si * tj * mats.m[(4 * i + cy) * n + 4 * j + dy];
                    let pm = 0.5 * (mx + my);
                    s[(4 * i + cx) * n + 4 * j + dy] += -tj * pm;
                    s[(4 * i + cy) * n + 4 * j + dx] += si * pm;
                }
            }
        }
    }
    s
}

/// `x^H A y` for a real dense `A`.
fn form(x: &[C64], a: &[f64], y: &[C64], n: usize) -> C64 {
    let mut s = C64::ZERO;
    for i in 0..n {
        if x[i] == C64::ZERO {
            continue;
        }
        let mut r = C64::ZERO;
        for j in 0..n {
            let v = a[i * n + j];
            if v != 0.0 {
                r += y[j].scale(v);
            }
        }
        s += x[i].conj() * r;
    }
    s
}

/// The whirl number `2 Re(x)^T S Im(x) / x^H M x`.
fn whirl_number(x: &[C64], m: &[f64], s: &[f64], n: usize) -> f64 {
    let den = form(x, m, x, n).re;
    // x^H (-i S) x = 2 Re^T S Im for a real skew S.
    let num = (C64::new(0.0, -1.0) * form(x, s, x, n)).re;
    if den > 0.0 {
        num / den
    } else {
        0.0
    }
}

/// Resolves a degenerate cluster: the eigenvectors of the Hermitian pencil `(Z^H (-i S) Z, Z^H M Z)`.
fn resolve_cluster(z: &mut [Vec<C64>], m: &[f64], s: &[f64], n: usize) {
    let p = z.len();
    let mut hm = vec![C64::ZERO; p * p];
    let mut hs = vec![C64::ZERO; p * p];
    let mi = C64::new(0.0, -1.0);
    for a in 0..p {
        for b in 0..p {
            hm[a * p + b] = form(&z[a], m, &z[b], n);
            hs[a * p + b] = mi * form(&z[a], s, &z[b], n);
        }
    }
    // Hermitian parts (rounding).
    for a in 0..p {
        for b in 0..=a {
            let v = (hm[a * p + b] + hm[b * p + a].conj()).scale(0.5);
            hm[a * p + b] = v;
            hm[b * p + a] = v.conj();
            let w = (hs[a * p + b] + hs[b * p + a].conj()).scale(0.5);
            hs[a * p + b] = w;
            hs[b * p + a] = w.conj();
        }
    }
    let Some(l) = cholesky_complex(&hm, p) else {
        return;
    };
    // B = L^-1 Hs L^-H
    let linv = lower_inverse(&l, p);
    let mut t = vec![C64::ZERO; p * p];
    for a in 0..p {
        for b in 0..p {
            let mut v = C64::ZERO;
            for c in 0..p {
                v += linv[a * p + c] * hs[c * p + b];
            }
            t[a * p + b] = v;
        }
    }
    let mut bm = vec![C64::ZERO; p * p];
    for a in 0..p {
        for b in 0..p {
            let mut v = C64::ZERO;
            for c in 0..p {
                v += t[a * p + c] * linv[b * p + c].conj();
            }
            bm[a * p + b] = v;
        }
    }
    let Ok((_, w)) = hermitian_jacobi(&bm, p) else {
        return;
    };
    // Z' = Z L^-H W
    let mut coef = vec![C64::ZERO; p * p];
    for a in 0..p {
        for k in 0..p {
            let mut v = C64::ZERO;
            for c in 0..p {
                v += linv[c * p + a].conj() * w[c * p + k];
            }
            coef[a * p + k] = v;
        }
    }
    let old: Vec<Vec<C64>> = z.to_vec();
    for (k, zk) in z.iter_mut().enumerate() {
        for (e, v) in zk.iter_mut().enumerate() {
            let mut s = C64::ZERO;
            for a in 0..p {
                s += old[a][e] * coef[a * p + k];
            }
            *v = s;
        }
    }
}

/// The static condensation of the flagged unknowns.
struct Condensation {
    n: usize,
    kept: Vec<usize>,
    dropped: Vec<usize>,
    /// The condensed stiffness on `kept`.
    k: Vec<f64>,
    /// `R = -K_bb^-1 K_ba`, `|dropped| x |kept|` row-major.
    r: Vec<f64>,
}

impl Condensation {
    fn new(k: &[f64], n: usize, drop: &[bool]) -> Result<Condensation> {
        let kept: Vec<usize> = (0..n).filter(|&i| !drop[i]).collect();
        let dropped: Vec<usize> = (0..n).filter(|&i| drop[i]).collect();
        let (na, nb) = (kept.len(), dropped.len());
        let mut kaa = vec![0.0; na * na];
        for (i, &p) in kept.iter().enumerate() {
            for (j, &q) in kept.iter().enumerate() {
                kaa[i * na + j] = k[p * n + q];
            }
        }
        if nb == 0 {
            return Ok(Condensation {
                n,
                kept,
                dropped,
                k: kaa,
                r: Vec::new(),
            });
        }
        let mut kbb = vec![0.0; nb * nb];
        for (i, &p) in dropped.iter().enumerate() {
            for (j, &q) in dropped.iter().enumerate() {
                kbb[i * nb + j] = k[p * n + q];
            }
        }
        // X = K_bb^-1 K_ba (nb x na), column by column.
        let lu = RealLu::new(kbb, nb).ok_or_else(|| {
            invalid(
                "stiffness",
                "the massless unknowns form a singular block (an unsupported massless part)".to_string(),
            )
        })?;
        let mut r = vec![0.0; nb * na];
        for (j, &q) in kept.iter().enumerate() {
            let col: Vec<f64> = dropped.iter().map(|&p| k[p * n + q]).collect();
            let x = lu.solve(&col);
            for i in 0..nb {
                r[i * na + j] = -x[i];
            }
        }
        // K* = K_aa + K_ab R
        for (i, &p) in kept.iter().enumerate() {
            for j in 0..na {
                let mut s = 0.0;
                for (b, &q) in dropped.iter().enumerate() {
                    s += k[p * n + q] * r[b * na + j];
                }
                kaa[i * na + j] += s;
            }
        }
        Ok(Condensation {
            n,
            kept,
            dropped,
            k: kaa,
            r,
        })
    }

    /// The vector on all `n` unknowns from its kept part.
    fn expand(&self, xa: &[C64]) -> Vec<C64> {
        let na = self.kept.len();
        let mut x = vec![C64::ZERO; self.n];
        for (i, &p) in self.kept.iter().enumerate() {
            x[p] = xa[i];
        }
        for (b, &p) in self.dropped.iter().enumerate() {
            let mut s = C64::ZERO;
            for j in 0..na {
                s += xa[j].scale(self.r[b * na + j]);
            }
            x[p] = s;
        }
        x
    }
}

/// Dense real LU with partial pivoting.
struct RealLu {
    n: usize,
    a: Vec<f64>,
    piv: Vec<usize>,
}

impl RealLu {
    fn new(mut a: Vec<f64>, n: usize) -> Option<RealLu> {
        let scale = a.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
        let mut piv = (0..n).collect::<Vec<_>>();
        for k in 0..n {
            let p = (k..n).max_by(|&i, &j| a[i * n + k].abs().total_cmp(&a[j * n + k].abs()))?;
            let pv = a[p * n + k].abs();
            if pv.is_nan() || pv <= f64::EPSILON * scale * n as f64 {
                return None;
            }
            if p != k {
                for c in 0..n {
                    a.swap(k * n + c, p * n + c);
                }
                piv.swap(k, p);
            }
            let d = a[k * n + k];
            for i in k + 1..n {
                let f = a[i * n + k] / d;
                a[i * n + k] = f;
                if f != 0.0 {
                    for c in k + 1..n {
                        a[i * n + c] -= f * a[k * n + c];
                    }
                }
            }
        }
        Some(RealLu { n, a, piv })
    }

    fn solve(&self, b: &[f64]) -> Vec<f64> {
        let n = self.n;
        let mut x: Vec<f64> = self.piv.iter().map(|&p| b[p]).collect();
        for i in 0..n {
            for c in 0..i {
                x[i] -= self.a[i * n + c] * x[c];
            }
        }
        for i in (0..n).rev() {
            for c in i + 1..n {
                x[i] -= self.a[i * n + c] * x[c];
            }
            x[i] /= self.a[i * n + i];
        }
        x
    }
}

/// Real Cholesky `A = L L^T` (L row-major lower); `None` if not positive definite.
fn cholesky_real(a: &[f64], n: usize) -> Option<Vec<f64>> {
    let mut l = vec![0.0; n * n];
    for j in 0..n {
        let mut s = a[j * n + j];
        for p in 0..j {
            s -= l[j * n + p] * l[j * n + p];
        }
        // A pivot below 1e-12 of its diagonal is a (numerically) singular stiffness: a free rotor or a mechanism.
        if s.is_nan() || s <= 1e-12 * a[j * n + j].abs() {
            return None;
        }
        let d = s.sqrt();
        l[j * n + j] = d;
        for i in j + 1..n {
            let mut v = a[i * n + j];
            for p in 0..j {
                v -= l[i * n + p] * l[j * n + p];
            }
            l[i * n + j] = v / d;
        }
    }
    Some(l)
}

/// `L^-1 X L^-T` for a real `X`.
fn congruence(l: &[f64], x: &[f64], n: usize) -> Vec<f64> {
    let fwd = |b: &[f64]| -> Vec<f64> {
        let mut w = b.to_vec();
        for col in 0..n {
            for i in 0..n {
                let mut s = w[i * n + col];
                for p in 0..i {
                    s -= l[i * n + p] * w[p * n + col];
                }
                w[i * n + col] = s / l[i * n + i];
            }
        }
        w
    };
    let w = fwd(x);
    let mut wt = vec![0.0; n * n];
    for i in 0..n {
        for j in 0..n {
            wt[j * n + i] = w[i * n + j];
        }
    }
    let u = fwd(&wt);
    let mut out = vec![0.0; n * n];
    for i in 0..n {
        for j in 0..n {
            out[j * n + i] = u[i * n + j];
        }
    }
    out
}

/// Complex Cholesky `A = L L^H` of a Hermitian positive definite `A`; `None` otherwise.
fn cholesky_complex(a: &[C64], n: usize) -> Option<Vec<C64>> {
    let mut l = vec![C64::ZERO; n * n];
    let scale = (0..n).map(|i| a[i * n + i].re.abs()).fold(0.0, f64::max);
    for j in 0..n {
        let mut s = a[j * n + j].re;
        for p in 0..j {
            s -= l[j * n + p].norm_sqr();
        }
        if s.is_nan() || s <= 1e-12 * scale {
            return None;
        }
        let d = s.sqrt();
        l[j * n + j] = C64::from_real(d);
        for i in j + 1..n {
            let mut v = a[i * n + j];
            for p in 0..j {
                v -= l[i * n + p] * l[j * n + p].conj();
            }
            l[i * n + j] = v.scale(1.0 / d);
        }
    }
    Some(l)
}

/// The inverse of a lower triangular complex matrix.
fn lower_inverse(l: &[C64], n: usize) -> Vec<C64> {
    let mut inv = vec![C64::ZERO; n * n];
    for col in 0..n {
        for i in col..n {
            let mut s = if i == col { C64::ONE } else { C64::ZERO };
            for p in col..i {
                s -= l[i * n + p] * inv[p * n + col];
            }
            inv[i * n + col] = s / l[i * n + i];
        }
    }
    inv
}

/// The cyclic Jacobi method for a Hermitian matrix: the eigenvalues (unsorted) and the unitary matrix of the
/// eigenvectors (columns, row-major).
fn hermitian_jacobi(a: &[C64], n: usize) -> Result<(Vec<f64>, Vec<C64>)> {
    let mut a = a.to_vec();
    let mut v = vec![C64::ZERO; n * n];
    for i in 0..n {
        v[i * n + i] = C64::ONE;
    }
    let total: f64 = a.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
    let off = |a: &[C64]| -> f64 {
        let mut s = 0.0;
        for i in 0..n {
            for j in 0..n {
                if i != j {
                    s += a[i * n + j].norm_sqr();
                }
            }
        }
        s.sqrt()
    };
    let mut sweeps = 0;
    while total > 0.0 && off(&a) > JACOBI_TOLERANCE * total {
        if sweeps == JACOBI_SWEEPS {
            return Err(FemError::Solver {
                solver: "hermitian_jacobi",
                reason: format!("not converged after {JACOBI_SWEEPS} sweeps"),
            });
        }
        sweeps += 1;
        for p in 0..n {
            for q in p + 1..n {
                let apq = a[p * n + q];
                let r = apq.abs();
                if r == 0.0 {
                    continue;
                }
                // D = diag(1, e^{-i phi}) makes the pivot real: e^{-i phi} = conj(apq)/r.
                let ph = apq.conj().scale(1.0 / r);
                let (app, aqq) = (a[p * n + p].re, a[q * n + q].re);
                let tau = (aqq - app) / (2.0 * r);
                let t = if tau >= 0.0 {
                    1.0 / (tau + (1.0 + tau * tau).sqrt())
                } else {
                    -1.0 / (-tau + (1.0 + tau * tau).sqrt())
                };
                let c = 1.0 / (1.0 + t * t).sqrt();
                let s = t * c;
                // U = D R, R = [[c, s], [-s, c]]: U_pp = c, U_pq = s, U_qp = -s ph, U_qq = c ph.
                let (upp, upq, uqp, uqq) = (C64::from_real(c), C64::from_real(s), ph.scale(-s), ph.scale(c));
                // A <- A U (columns p, q)
                for i in 0..n {
                    let (aip, aiq) = (a[i * n + p], a[i * n + q]);
                    a[i * n + p] = aip * upp + aiq * uqp;
                    a[i * n + q] = aip * upq + aiq * uqq;
                    let (vip, viq) = (v[i * n + p], v[i * n + q]);
                    v[i * n + p] = vip * upp + viq * uqp;
                    v[i * n + q] = vip * upq + viq * uqq;
                }
                // A <- U^H A (rows p, q)
                for j in 0..n {
                    let (apj, aqj) = (a[p * n + j], a[q * n + j]);
                    a[p * n + j] = upp.conj() * apj + uqp.conj() * aqj;
                    a[q * n + j] = upq.conj() * apj + uqq.conj() * aqj;
                }
                a[p * n + q] = C64::ZERO;
                a[q * n + p] = C64::ZERO;
                a[p * n + p] = C64::from_real(a[p * n + p].re);
                a[q * n + q] = C64::from_real(a[q * n + q].re);
            }
        }
    }
    Ok(((0..n).map(|i| a[i * n + i].re).collect(), v))
}
