//! Helpers shared by the immersed-boundary and DFG integration tests.
#![allow(dead_code)]

use crate::dfg_mesh::geo_start;
use crate::dfg_mesh::join;
use crate::dfg_mesh::uniform;
use rcfd_core::vec3::Vec3;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::courant_numbers;
use rcfd_fv::ddt::History;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::fvmatrix::FvMatrix;
use rcfd_fv::immersed::ImmersedForcing;
use rcfd_fv::pimple::PimpleSettings;
use rcfd_fv::pimple::PimpleSolver;
use rcfd_fv::pimple::PimpleState;
use rcfd_fv::pimple::PressureCapture;
use rcfd_fv::pimple::StepInfo;
use rcfd_fv::pressure::pressure_system_src;
use rcfd_fv::FixedValue;
use rcfd_fv::FvGeometry;
use rcfd_fv::ScalarField;
use rcfd_fv::VectorField;
use rcfd_mesh::gen::box_2d;
use std::io::Read;
use std::path::Path;
use std::sync::Arc;

pub const H: f64 = 0.41;

pub const NU: f64 = 1e-3;

pub const DIAM: f64 = 0.1;

pub const CENTRE: Vec3 = [0.2, 0.2, 0.0];

pub const DZ: f64 = 0.01;

pub const K_DFG: f64 = 1e7;

/// FeatFlow level 6 (docs/reference-data.md, the row "DFG 2D-2 set-up" of the F-219 section).
pub const CD_MAX_REF: f64 = 3.2200;

pub const CL_MAX_REF: f64 = 0.9859;

pub const ST_REF: f64 = 0.301_88;

/// ADR 0268 R3 (T2, bounded, D/80): max C_D and max C_L.
pub const T2_BOUNDED: (f64, f64) = (3.22439, 0.98762);

/// ADR 0268 R1's printed coefficients at t = 1 and t = 2.
pub const R1_PRINTED: [(usize, f64, f64); 2] = [(1000, 2.98321, -0.35990), (2000, 3.13571, -0.74178)];

/// ADR 0218 T mesh of 2D-2.
pub fn t_mesh() -> (Vec<f64>, Vec<f64>) {
    let xs = join(&[uniform(0.0, 0.6, 240, 0.2), geo_start(84, 1.6, 0.0025)], &[0.0, 0.6]);
    let ys = uniform(0.0, H, 164, 0.2);
    (xs, ys)
}

pub fn inflow_mean(um: f64, y1: f64, y2: f64) -> f64 {
    let prim = |y: f64| H * y * y / 2.0 - y * y * y / 3.0;
    4.0 * um / (H * H) * (prim(y2) - prim(y1)) / (y2 - y1)
}

pub fn inflow_point(um: f64, y: f64) -> f64 {
    4.0 * um * y * (H - y) / (H * H)
}

/// The settings of ADR 0268's `run_2d2`.
pub fn settings() -> PimpleSettings {
    let mut st = PimpleSettings::piso(NU);
    st.time_scheme = TimeScheme::Bdf2;
    st.convection = ConvScheme::LinearUpwind;
    st.amg_pressure = true;
    st.n_correctors = 2;
    st.momentum_solver.tol_rel = 1e-6;
    st.pressure_solver.tol_rel = 1e-6;
    st
}

pub const MAGIC: &[u8; 8] = b"F466CKP1";

pub struct In<'a>(&'a [u8], usize);

impl In<'_> {
    pub fn u64(&mut self) -> u64 {
        let v = u64::from_le_bytes(self.0[self.1..self.1 + 8].try_into().unwrap());
        self.1 += 8;
        v
    }
    pub fn f64(&mut self) -> f64 {
        f64::from_bits(self.u64())
    }
    pub fn vec(&mut self) -> Vec<f64> {
        let n = self.u64() as usize;
        (0..n).map(|_| self.f64()).collect()
    }
    pub fn opt_vec(&mut self) -> Option<Vec<f64>> {
        (self.u64() == 1).then(|| self.vec())
    }
    pub fn opt_f64(&mut self) -> Option<f64> {
        (self.u64() == 1).then(|| self.f64())
    }
    pub fn history(&mut self) -> History {
        History {
            old: self.vec(),
            older: self.opt_vec(),
            dt_old: self.opt_f64(),
            oldest: self.opt_vec(),
            dt_older: self.opt_f64(),
        }
    }
}

pub fn read_state(path: &Path) -> PimpleState {
    let mut bytes = Vec::new();
    std::fs::File::open(path).unwrap().read_to_end(&mut bytes).unwrap();
    assert_eq!(&bytes[..8], MAGIC, "{}: not a state file", path.display());
    let mut i = In(&bytes, 8);
    let flat = i.vec();
    let u: Vec<Vec3> = flat.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
    let p = i.vec();
    let phi = i.vec();
    let time = i.f64();
    let step_no = i.u64() as usize;
    let hist_u = [i.history(), i.history(), i.history()];
    let phi_hist = i.history();
    let last = (i.u64() == 1).then(|| StepInfo {
        step: i.u64() as usize,
        time: i.f64(),
        dt: i.f64(),
        courant: i.f64(),
        continuity: i.f64(),
        res_u: i.f64(),
        res_p: i.f64(),
        p_iters: i.u64() as usize,
    });
    assert_eq!(i.1, bytes.len(), "{}: trailing bytes", path.display());
    PimpleState {
        u,
        p,
        phi,
        time,
        step_no,
        hist_u,
        phi_hist,
        last,
    }
}

pub fn bits_equal(a: &[f64], b: &[f64]) -> usize {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits()).count()
}

pub fn flat(u: &[Vec3]) -> Vec<f64> {
    u.iter().flat_map(|v| v.iter().copied()).collect()
}

/// Number of differing values of `u`, `p`, `phi` between two solvers (0 = bit-equal).
pub fn state_diff(a: &PimpleSolver, b: &PimpleSolver) -> usize {
    bits_equal(&flat(&a.u.values), &flat(&b.u.values))
        + bits_equal(&a.p.values, &b.p.values)
        + bits_equal(&a.phi, &b.phi)
}

/// (step, Courant bits) of H1's CSV.
pub fn read_csv_courant(path: &Path) -> Vec<(usize, u64)> {
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .skip(1)
        .map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            (f[0].parse().unwrap(), u64::from_str_radix(f[2], 16).unwrap())
        })
        .collect()
}

pub fn system_of(g: &FvGeometry, c: &PressureCapture) -> FvMatrix {
    pressure_system_src(g, &c.gamma, &c.bc, &c.phi, &c.controls, c.src.as_deref()).expect("plain pressure path")
}

pub fn nonfinite(v: &[f64]) -> usize {
    v.iter().filter(|x| !x.is_finite()).count()
}

#[derive(Debug, Default)]
pub struct CgRec {
    pub iterations: usize,
    pub converged: bool,
    /// `r^T z` of the start residual, then after each iteration.
    pub rz: Vec<f64>,
}

pub const CD_MIN_REF: f64 = 3.1569;

pub const CD_MEAN_REF: f64 = 3.1884;

pub const CL_MIN_REF: f64 = -1.0206;

/// Upward crossings of `v - mean` (linear interpolation).
pub fn crossings(t: &[f64], v: &[f64], mean: f64) -> Vec<f64> {
    let mut out = Vec::new();
    for i in 1..v.len() {
        if v[i - 1] - mean < 0.0 && v[i] - mean >= 0.0 {
            let w = (mean - v[i - 1]) / (v[i] - v[i - 1]);
            out.push(t[i - 1] + w * (t[i] - t[i - 1]));
        }
    }
    out
}

/// The window statistics of ADR 0218 (its A3 and S2) of one pair of coefficient series.
#[derive(Debug, Clone, Copy)]
pub struct Window {
    pub crossings: usize,
    pub st: f64,
    pub period_spread: f64,
    pub max_spread: f64,
    pub amplitude: f64,
    pub cd_max: f64,
    pub cd_min: f64,
    pub cd_mean: f64,
    pub cl_max: f64,
    pub cl_min: f64,
}

pub fn pct(a: f64, r: f64) -> f64 {
    100.0 * (a - r) / r.abs()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct C {
    pub re: f64,
    pub im: f64,
}

impl C {
    const ZERO: C = C { re: 0.0, im: 0.0 };
    pub fn new(re: f64, im: f64) -> C {
        C { re, im }
    }
    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    pub fn conj(self) -> C {
        C::new(self.re, -self.im)
    }
    pub fn scale(self, a: f64) -> C {
        C::new(self.re * a, self.im * a)
    }
    pub fn div(self, o: C) -> C {
        let d = o.re * o.re + o.im * o.im;
        C::new(
            (self.re * o.re + self.im * o.im) / d,
            (self.im * o.re - self.re * o.im) / d,
        )
    }
    pub fn sqrt(self) -> C {
        let r = self.abs();
        if r == 0.0 {
            return C::ZERO;
        }
        let re = (0.5 * (r + self.re)).sqrt();
        let im = (0.5 * (r - self.re)).sqrt();
        C::new(re, if self.im < 0.0 { -im } else { im })
    }
}

impl std::ops::Add for C {
    type Output = C;
    fn add(self, o: C) -> C {
        C::new(self.re + o.re, self.im + o.im)
    }
}

impl std::ops::Sub for C {
    type Output = C;
    fn sub(self, o: C) -> C {
        C::new(self.re - o.re, self.im - o.im)
    }
}

impl std::ops::Mul for C {
    type Output = C;
    fn mul(self, o: C) -> C {
        C::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
}

/// The eigenvalue of `[[a, b], [c, d]]` nearest `d` (the Wilkinson shift).
pub fn wilkinson(a: C, b: C, c: C, d: C) -> C {
    let half = (a + d).scale(0.5);
    let q = (a - d).scale(0.5);
    let disc = (q * q + b * c).sqrt();
    let (l1, l2) = (half + disc, half - disc);
    if (l1 - d).abs() <= (l2 - d).abs() {
        l1
    } else {
        l2
    }
}

/// Eigenvalues of the real upper Hessenberg matrix `h` (`n x n`, row-major `h[i][j]`).
pub fn hess_eigs(h: &[Vec<f64>]) -> Vec<C> {
    let n = h.len();
    let mut a: Vec<Vec<C>> = h.iter().map(|r| r.iter().map(|&x| C::new(x, 0.0)).collect()).collect();
    let mut eig = Vec::with_capacity(n);
    let mut hi = n;
    let mut since = 0usize;
    let mut iters = 0usize;
    while hi > 0 {
        if hi == 1 {
            eig.push(a[0][0]);
            break;
        }
        // The start of the unreduced block that ends at hi - 1.
        let mut l = hi - 1;
        while l > 0 {
            let s = a[l - 1][l - 1].abs() + a[l][l].abs();
            if a[l][l - 1].abs() <= 1e-14 * s.max(f64::MIN_POSITIVE) {
                a[l][l - 1] = C::ZERO;
                break;
            }
            l -= 1;
        }
        if l == hi - 1 {
            eig.push(a[hi - 1][hi - 1]);
            hi -= 1;
            since = 0;
            continue;
        }
        iters += 1;
        assert!(iters < 100 * n.max(1), "hess_eigs: no convergence");
        since += 1;
        let mu = if since % 10 == 0 {
            a[hi - 1][hi - 1] + C::new(0.75 * a[hi - 1][hi - 2].abs(), 0.0)
        } else {
            wilkinson(
                a[hi - 2][hi - 2],
                a[hi - 2][hi - 1],
                a[hi - 1][hi - 2],
                a[hi - 1][hi - 1],
            )
        };
        for (i, row) in a.iter_mut().enumerate().take(hi).skip(l) {
            row[i] = row[i] - mu;
        }
        // QR of the block by Givens rotations G_k = [[conj c, conj s], [-s, c]] from the left ...
        let mut rots: Vec<(C, C)> = Vec::with_capacity(hi - l);
        for k in l..hi - 1 {
            let (x, y) = (a[k][k], a[k + 1][k]);
            let r = x.abs().hypot(y.abs());
            let (c, s) = if r == 0.0 {
                (C::new(1.0, 0.0), C::ZERO)
            } else {
                (x.scale(1.0 / r), y.scale(1.0 / r))
            };
            for j in k..hi {
                let (ak, ak1) = (a[k][j], a[k + 1][j]);
                a[k][j] = c.conj() * ak + s.conj() * ak1;
                a[k + 1][j] = c * ak1 - s * ak;
            }
            rots.push((c, s));
        }
        // ... then R Q: the conjugate transposes from the right.
        for (idx, k) in (l..hi - 1).enumerate() {
            let (c, s) = rots[idx];
            for row in a.iter_mut().take((k + 2).min(hi)).skip(l) {
                let (ak, ak1) = (row[k], row[k + 1]);
                row[k] = ak * c + ak1 * s;
                row[k + 1] = ak1 * c.conj() - ak * s.conj();
            }
        }
        for (i, row) in a.iter_mut().enumerate().take(hi).skip(l) {
            row[i] = row[i] + mu;
        }
    }
    eig
}

/// Solve the complex system `m y = b` by Gaussian elimination with partial pivoting (`m` consumed).
pub fn csolve(mut m: Vec<Vec<C>>, mut b: Vec<C>) -> Vec<C> {
    let n = b.len();
    for k in 0..n {
        let p = (k..n).max_by(|&i, &j| m[i][k].abs().total_cmp(&m[j][k].abs())).unwrap();
        m.swap(k, p);
        b.swap(k, p);
        let piv = if m[k][k].abs() == 0.0 {
            C::new(1e-300, 0.0)
        } else {
            m[k][k]
        };
        for i in k + 1..n {
            let f = m[i][k].div(piv);
            if f.abs() == 0.0 {
                continue;
            }
            for j in k..n {
                let t = m[k][j];
                m[i][j] = m[i][j] - f * t;
            }
            let t = b[k];
            b[i] = b[i] - f * t;
        }
    }
    let mut y = vec![C::ZERO; n];
    for k in (0..n).rev() {
        let mut s = b[k];
        for j in k + 1..n {
            s = s - m[k][j] * y[j];
        }
        let piv = if m[k][k].abs() == 0.0 {
            C::new(1e-300, 0.0)
        } else {
            m[k][k]
        };
        y[k] = s.div(piv);
    }
    y
}

pub fn cnormalise(y: &mut [C]) {
    let n = y.iter().map(|v| v.abs().powi(2)).sum::<f64>().sqrt();
    for v in y.iter_mut() {
        *v = v.scale(1.0 / n);
    }
}

/// The eigenvector of `h` (`m x m`) for the eigenvalue `theta` by two steps of inverse iteration (ADR 0392 D4).
pub fn inverse_iteration(h: &[Vec<f64>], theta: C) -> Vec<C> {
    let m = h.len();
    let shift = theta - C::new(1e-10 * theta.abs().max(1e-300), 0.0);
    let mat = || -> Vec<Vec<C>> {
        (0..m)
            .map(|i| {
                (0..m)
                    .map(|j| {
                        let v = C::new(h[i][j], 0.0);
                        if i == j {
                            v - shift
                        } else {
                            v
                        }
                    })
                    .collect()
            })
            .collect()
    };
    let mut y = csolve(mat(), vec![C::new(1.0, 0.0); m]);
    cnormalise(&mut y);
    let mut y = csolve(mat(), y);
    cnormalise(&mut y);
    y
}

pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

pub fn norm(a: &[f64]) -> f64 {
    dot(a, a).sqrt()
}

/// A fixed start vector: a linear congruential sequence with the given seed, entries uniform in `[-1, 1]`, normalised.
pub fn lcg_vector(n: usize, seed: u64) -> Vec<f64> {
    let mut s = seed;
    let mut v: Vec<f64> = (0..n)
        .map(|_| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((s >> 11) as f64 / (1u64 << 53) as f64) * 2.0 - 1.0
        })
        .collect();
    let nv = norm(&v);
    v.iter_mut().for_each(|x| *x /= nv);
    v
}

/// The Arnoldi basis `V` (`m + 1` vectors) and the Hessenberg matrix `H` (`(m + 1) x m`) of `apply` from `v1`.
pub fn arnoldi(apply: &mut dyn FnMut(&[f64]) -> Vec<f64>, v1: Vec<f64>, m: usize) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
    let mut v = vec![v1];
    let mut h = vec![vec![0.0; m]; m + 1];
    for j in 0..m {
        let mut w = apply(&v[j]);
        for _pass in 0..2 {
            for (i, vi) in v.iter().enumerate() {
                let c = dot(vi, &w);
                h[i][j] += c;
                w.iter_mut().zip(vi).for_each(|(x, y)| *x -= c * y);
            }
        }
        let nw = norm(&w);
        h[j + 1][j] = nw;
        if nw > 1e-300 {
            w.iter_mut().for_each(|x| *x /= nw);
        }
        v.push(w);
    }
    (v, h)
}

/// ADR 0392 D3: a Ritz value is real when `|Im theta| <= 1e-3 |theta|`.
pub fn is_real(theta: C) -> bool {
    theta.im.abs() <= 1e-3 * theta.abs()
}

/// The true residual `|J z - theta z| / (|theta| |z|)` of a Ritz pair; returns it with `J Re z`.
pub fn true_residual(
    apply: &mut dyn FnMut(&[f64]) -> Vec<f64>,
    theta: C,
    zr: &[f64],
    zi: Option<&[f64]>,
) -> (f64, Vec<f64>) {
    let jr = apply(zr);
    let (num, den) = match zi {
        None => {
            let r: f64 = jr.iter().zip(zr).map(|(a, b)| (a - theta.re * b).powi(2)).sum();
            (r, dot(zr, zr))
        }
        Some(zi) => {
            let ji = apply(zi);
            let mut r = 0.0;
            for i in 0..zr.len() {
                let re = jr[i] - (theta.re * zr[i] - theta.im * zi[i]);
                let im = ji[i] - (theta.re * zi[i] + theta.im * zr[i]);
                r += re * re + im * im;
            }
            (r, dot(zr, zr) + dot(zi, zi))
        }
    };
    ((num / den).sqrt() / theta.abs(), jr)
}

pub fn matvec(t: &[Vec<f64>], x: &[f64]) -> Vec<f64> {
    t.iter().map(|r| dot(r, x)).collect()
}

pub fn two_d_two_start(geom: &FvGeometry, u: &mut VectorField, um: f64) {
    let cc = geom.mesh.cell_centres();
    for (c, x) in cc.iter().enumerate() {
        let blob = 0.2 * (-((x[0] - 0.35).powi(2) + (x[1] - 0.2).powi(2)) / (0.05 * 0.05)).exp();
        u.values[c] = [inflow_point(um, x[1]), blob, 0.0];
    }
}

/// The layout of D1: `u_n` (active components per cell), `u_{n-1}`, `p_n`, `phi_n / |S|`, `phi_{n-1} / |S|` (non-empty faces).
pub struct Layout {
    pub comps: Vec<usize>,
    pub nc: usize,
    pub faces: Vec<usize>,
    pub area: Vec<f64>,
}

impl Layout {
    pub fn new(geom: &FvGeometry) -> Layout {
        let comps: Vec<usize> = (0..3).filter(|&k| geom.active[k]).collect();
        let faces: Vec<usize> = (0..geom.mesh.n_faces()).filter(|&f| !geom.empty[f]).collect();
        let area = faces.iter().map(|&f| geom.mesh.face_area(f)).collect();
        Layout {
            comps,
            nc: geom.n_cells(),
            faces,
            area,
        }
    }
    pub fn nu(&self) -> usize {
        self.comps.len() * self.nc
    }
    /// Block ranges: `u_n`, `u_{n-1}`, `p`, `phi_n`, `phi_{n-1}`.
    pub fn blocks(&self) -> [std::ops::Range<usize>; 5] {
        let (nu, nc, nf) = (self.nu(), self.nc, self.faces.len());
        [
            0..nu,
            nu..2 * nu,
            2 * nu..2 * nu + nc,
            2 * nu + nc..2 * nu + nc + nf,
            2 * nu + nc + nf..2 * nu + nc + 2 * nf,
        ]
    }
    pub fn len(&self) -> usize {
        2 * self.nu() + self.nc + 2 * self.faces.len()
    }
    pub fn pack(&self, st: &PimpleState) -> Vec<f64> {
        let nk = self.comps.len();
        let mut x = Vec::with_capacity(self.len());
        for c in 0..self.nc {
            for &k in &self.comps {
                x.push(st.u[c][k]);
            }
        }
        for c in 0..self.nc {
            for &k in &self.comps {
                x.push(st.hist_u[k].older.as_ref().expect("pack: no older level")[c]);
            }
        }
        debug_assert_eq!(x.len(), 2 * nk * self.nc);
        x.extend_from_slice(&st.p);
        for (i, &f) in self.faces.iter().enumerate() {
            x.push(st.phi[f] / self.area[i]);
        }
        let older = st.phi_hist.older.as_ref().expect("pack: no older flux");
        for (i, &f) in self.faces.iter().enumerate() {
            x.push(older[f] / self.area[i]);
        }
        x
    }
    /// `base + scale * dx` (D1): `u` and `hist_u[k].old` together, `phi` and `phi_hist.old` together.
    pub fn perturbed(&self, base: &PimpleState, dx: &[f64]) -> PimpleState {
        let mut st = base.clone();
        let nk = self.comps.len();
        let [bu, bo, bp, bf, bfo] = self.blocks();
        for c in 0..self.nc {
            for (j, &k) in self.comps.iter().enumerate() {
                let d = dx[bu.start + c * nk + j];
                st.u[c][k] += d;
                st.hist_u[k].old[c] += d;
                st.hist_u[k].older.as_mut().unwrap()[c] += dx[bo.start + c * nk + j];
            }
        }
        for c in 0..self.nc {
            st.p[c] += dx[bp.start + c];
        }
        for (i, &f) in self.faces.iter().enumerate() {
            let d = dx[bf.start + i] * self.area[i];
            st.phi[f] += d;
            st.phi_hist.old[f] += d;
            st.phi_hist.older.as_mut().unwrap()[f] += dx[bfo.start + i] * self.area[i];
        }
        st
    }
}

/// The linear solves of the map (D2): momentum and pressure `tol_rel = 1e-12`, `tol_abs = 0`.
pub fn tighten(s: &mut PimpleSolver) {
    s.settings.momentum_solver.tol_rel = 1e-12;
    s.settings.momentum_solver.tol_abs = 0.0;
    s.settings.pressure_solver.tol_rel = 1e-12;
    s.settings.pressure_solver.tol_abs = 0.0;
}

pub const EPS: f64 = 1e-4;

pub const M_ARNOLDI: usize = 40;

/// Per cell: fluid, and first fluid (a fluid cell with an interior face to a cell that is not fluid).
pub fn fluid_cells(geom: &FvGeometry, ib: &ImmersedForcing) -> (Vec<bool>, Vec<bool>) {
    let fluid: Vec<bool> = ib.body_of_cell.iter().map(|b| b.is_none()).collect();
    let mut first = vec![false; fluid.len()];
    let (own, nei) = (geom.mesh.owner(), geom.mesh.neighbour());
    for f in 0..geom.n_internal {
        let (a, b) = (own[f], nei[f]);
        if fluid[a] && !fluid[b] {
            first[a] = true;
        }
        if fluid[b] && !fluid[a] {
            first[b] = true;
        }
    }
    (fluid, first)
}

/// `S^k` from a state (D1): one restore, then `k` steps without a restore in between. A stop panics.
pub fn k_step_map(s: &mut PimpleSolver, lay: &Layout, st: &PimpleState, dt: f64, k: usize) -> Vec<f64> {
    s.restore(st).unwrap();
    for j in 0..k {
        s.step(dt);
        assert!(
            s.diverged.is_none(),
            "k-step map: stopped at step {j} of {k}: {:?}",
            s.diverged
        );
    }
    lay.pack(&s.snapshot())
}

/// `P_k v = (S^k(e v) - S^k(-e v)) / (2 e)` about `base` (D2).
#[allow(clippy::too_many_arguments)]
pub fn pkv(s: &mut PimpleSolver, lay: &Layout, base: &PimpleState, dt: f64, k: usize, v: &[f64], e: f64) -> Vec<f64> {
    let plus: Vec<f64> = v.iter().map(|x| e * x).collect();
    let minus: Vec<f64> = v.iter().map(|x| -e * x).collect();
    let sp = k_step_map(s, lay, &lay.perturbed(base, &plus), dt, k);
    let sm = k_step_map(s, lay, &lay.perturbed(base, &minus), dt, k);
    let two_e = 2.0 * e;
    sp.iter().zip(&sm).map(|(a, b)| (a - b) / two_e).collect()
}

/// The eigenvalue per step `abs(mu)^(1/k)` (ADR 0405).
pub fn per_step(mu: C, k: usize) -> f64 {
    mu.abs().powf(1.0 / k as f64)
}

/// The largest singular value of the `(m + 1) x m` Arnoldi matrix `Hbar_m` (D3): 4000 power iterations on `Hbar^T Hbar` from
/// the all-ones vector.
pub fn sigma_max(h: &[Vec<f64>], m: usize) -> f64 {
    let mut g = vec![vec![0.0; m]; m];
    for (i, gi) in g.iter_mut().enumerate() {
        for (j, gij) in gi.iter_mut().enumerate() {
            *gij = (0..=m).map(|r| h[r][i] * h[r][j]).sum();
        }
    }
    let mut x = vec![1.0; m];
    let mut lam = 0.0;
    for _ in 0..4000 {
        let y = matvec(&g, &x);
        let ny = norm(&y);
        if ny == 0.0 {
            return 0.0;
        }
        lam = dot(&x, &y) / dot(&x, &x);
        x = y.iter().map(|v| v / ny).collect();
    }
    lam.max(0.0).sqrt()
}

/// The largest cell Courant number of the present state and its cell (D4).
pub fn c_max(geom: &FvGeometry, s: &PimpleSolver, dt: f64) -> (f64, usize) {
    let c = courant_numbers(geom, &s.snapshot().phi, dt);
    let i = (0..c.len()).max_by(|&a, &b| c[a].total_cmp(&c[b])).unwrap();
    (c[i], i)
}

/// Per cell: solid (the forcing's body holds the cell centre).
pub fn solid_cells(ib: &ImmersedForcing) -> Vec<bool> {
    ib.body_of_cell.iter().map(|b| b.is_some()).collect()
}

/// The faces of the projection (D1 3): the open internal faces `(face, owner, neighbour, a_f)` and the outlet faces
/// `(face, owner, a_f)`; every other face is closed.
pub struct OpenFaces {
    pub internal: Vec<(usize, usize, usize, f64)>,
    pub outlet: Vec<(usize, usize, f64)>,
}

pub fn open_faces(geom: &FvGeometry, solid: &[bool]) -> OpenFaces {
    let mesh = &geom.mesh;
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let cc = mesh.cell_centres();
    let fc = mesh.face_centres();
    let closed = |f: usize| solid[own[f]] || solid[nei[f]];
    let mut internal = Vec::new();
    for f in 0..geom.n_internal {
        if closed(f) {
            continue;
        }
        let (o, n) = (own[f], nei[f]);
        let d = [cc[n][0] - cc[o][0], cc[n][1] - cc[o][1], cc[n][2] - cc[o][2]];
        let dist = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        internal.push((f, o, n, mesh.face_area(f) / dist));
    }
    let mut outlet = Vec::new();
    for f in mesh.patch("xmax").unwrap().faces() {
        let o = own[f];
        let d = [fc[f][0] - cc[o][0], fc[f][1] - cc[o][1], fc[f][2] - cc[o][2]];
        let dist = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        outlet.push((f, o, mesh.face_area(f) / dist));
    }
    OpenFaces { internal, outlet }
}

/// Per cell `sum_f phi_f` out of the cell (empty faces carry zero flux).
pub fn divergence(geom: &FvGeometry, phi: &[f64]) -> Vec<f64> {
    let mesh = &geom.mesh;
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let mut d = vec![0.0; geom.n_cells()];
    for f in 0..mesh.n_faces() {
        d[own[f]] += phi[f];
        if f < geom.n_internal {
            d[nei[f]] -= phi[f];
        }
    }
    d
}

/// S1: `max_P abs(sum_f phi_f) / max_P sum_f abs(phi_f)`.
pub fn divergence_ratio(geom: &FvGeometry, phi: &[f64]) -> f64 {
    let mesh = &geom.mesh;
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    let mut scale = vec![0.0; geom.n_cells()];
    for f in 0..mesh.n_faces() {
        scale[own[f]] += phi[f].abs();
        if f < geom.n_internal {
            scale[nei[f]] += phi[f].abs();
        }
    }
    let d = divergence(geom, phi);
    let dmax = d.iter().fold(0.0f64, |a, x| a.max(x.abs()));
    let smax = scale.iter().fold(0.0f64, |a, x| a.max(*x));
    dmax / smax
}

/// The projected start of D1 and what was measured on the way.
pub struct Start {
    pub u: Vec<Vec3>,
    pub phi: Vec<f64>,
    pub solid: Vec<bool>,
    pub open: OpenFaces,
    /// `sum abs(phi*)` over the fluid-solid faces before they are closed (the flow into the body of the old start).
    pub into_solid: f64,
    pub iters: usize,
}

/// S2: `u` zero in every solid cell and `phi` zero on every face with a solid cell on either side (exactly).
pub fn solid_is_closed(geom: &FvGeometry, st: &Start) -> bool {
    let (own, nei) = (geom.mesh.owner(), geom.mesh.neighbour());
    let cells = (0..geom.n_cells()).all(|c| !st.solid[c] || st.u[c] == [0.0; 3]);
    let faces = (0..geom.n_internal).all(|f| !(st.solid[own[f]] || st.solid[nei[f]]) || st.phi[f] == 0.0);
    cells && faces
}

pub const CC_C: Vec3 = [1.2, 1.2, 0.0];

pub const R1: f64 = 0.5;

pub const R2: f64 = 1.0;

pub const OMEGA: f64 = 1.0;

/// The exact Couette profile `A r + B/r`, at any radius (the smooth extension on either side of a surface).
pub fn cc_exact(x: Vec3) -> Vec3 {
    let (dx, dy) = (x[0] - CC_C[0], x[1] - CC_C[1]);
    let r = (dx * dx + dy * dy).sqrt();
    let a = -OMEGA * R1 * R1 / (R2 * R2 - R1 * R1);
    let b = OMEGA * R1 * R1 * R2 * R2 / (R2 * R2 - R1 * R1);
    let ut = a * r + b / r;
    [-ut * dy / r, ut * dx / r, 0.0]
}

pub fn lcg(seed: &mut u64) -> f64 {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    ((*seed >> 11) as f64) / ((1u64 << 53) as f64)
}

pub const X1: Vec3 = [0.3, -0.2, 0.1];

pub const X2: Vec3 = [-1.1, 0.7, 0.4];

pub const CD_REF: f64 = 5.579_535_233_84;

pub const CL_REF: f64 = 0.010_618_948_146;

pub const DT: f64 = 1e-3;

pub fn cc_geom(n: usize) -> (Arc<FvGeometry>, VectorField, ScalarField) {
    let geom = Arc::new(FvGeometry::new(Arc::new(box_2d(n, n, 2.4, 2.4, false, false).unwrap())).unwrap());
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    for w in ["xmin", "xmax", "ymin", "ymax"] {
        u.set_bc(&geom, w, FixedValue::vector([0.0; 3])).unwrap();
    }
    let p = ScalarField::uniform("p", &geom, 0.0);
    (geom, u, p)
}

/// `x - 2 w (w . x) / (w . w)` with `w = (1, 2, ..., n)`.
pub fn householder(x: &[f64]) -> Vec<f64> {
    let w: Vec<f64> = (1..=x.len()).map(|i| i as f64).collect();
    let c = 2.0 * dot(&w, x) / dot(&w, &w);
    x.iter().zip(&w).map(|(a, b)| a - c * b).collect()
}

/// Every expected eigenvalue matched by a distinct computed one; returns the largest distance.
pub fn match_eigs(expected: &[C], got: &[C]) -> f64 {
    assert_eq!(expected.len(), got.len());
    let mut used = vec![false; got.len()];
    let mut worst: f64 = 0.0;
    for e in expected {
        let (k, d) = got
            .iter()
            .enumerate()
            .filter(|(i, _)| !used[*i])
            .map(|(i, g)| (i, (*g - *e).abs()))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        used[k] = true;
        worst = worst.max(d);
    }
    worst
}

/// An entry `(row, column, value)` of a test matrix.
pub type Entry = (usize, usize, f64);

/// The step of the solver from a state, packed (D2). A stop panics.
pub fn step_map(s: &mut PimpleSolver, lay: &Layout, st: &PimpleState, dt: f64) -> Vec<f64> {
    s.restore(st).unwrap();
    s.step(dt);
    assert!(s.diverged.is_none(), "step map: the step stopped: {:?}", s.diverged);
    lay.pack(&s.snapshot())
}

/// `J v = (S(e v) - S(-e v)) / (2 e)` about `base` (D2).
pub fn jv(s: &mut PimpleSolver, lay: &Layout, base: &PimpleState, dt: f64, v: &[f64], e: f64) -> Vec<f64> {
    let plus: Vec<f64> = v.iter().map(|x| e * x).collect();
    let minus: Vec<f64> = v.iter().map(|x| -e * x).collect();
    let sp = step_map(s, lay, &lay.perturbed(base, &plus), dt);
    let sm = step_map(s, lay, &lay.perturbed(base, &minus), dt);
    sp.iter().zip(&sm).map(|(a, b)| (a - b) / (2.0 * e)).collect()
}

/// `a <= b`, false for a NaN.
pub fn le(a: f64, b: f64) -> bool {
    a <= b
}
