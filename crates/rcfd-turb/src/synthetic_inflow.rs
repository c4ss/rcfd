//! Synthetic turbulent inflow from random Fourier modes (F-207 part P1, ADR 1181).
//!
//! Each step draws an independent isotropic field of N random Fourier modes with a modified von Karman spectrum
//! (L. Davidson, Adv. Appl. Fluid Mech. 1 (2007) 1-35, Eqs. 3 and 4, Table 1; angles by Eqs. J.1 and J.3 of his MTF270
//! notes), scaled so its covariance is the identity, correlates it in time with the asymmetric filter of Davidson's
//! Eq. 5, and maps it onto the target Reynolds-stress tensor by its Cholesky factor (ADR 1181 D3 to D5). The output is
//! the fluctuation only; the caller adds the mean velocity. Seeded and bit-reproducible.

use rcfd_core::rng::Rng;
use std::f64::consts::PI;

/// Inputs of the generator (ADR 1181 D2 to D5).
#[derive(Debug, Clone)]
pub struct InflowSpec {
    /// Target Reynolds-stress tensor `<u_i u_j>`, symmetric positive definite.
    pub reynolds_stress: [[f64; 3]; 3],
    /// Turbulent length scale `L_t`: `kappa_e = 1.453 * 9 pi / (55 L_t)`, the lowest wavenumber `kappa_e / 2`.
    pub length_scale: f64,
    /// Grid spacing `Delta`: the highest wavenumber is `pi / Delta`.
    pub spacing: f64,
    /// Number of Fourier modes N.
    pub modes: usize,
    /// Turbulent time scale T of the filter.
    pub time_scale: f64,
    /// Time step.
    pub dt: f64,
    /// Seed of the random stream.
    pub seed: u64,
}

/// The generator: [`SyntheticInflow::step`] gives the velocity fluctuation at each face for the next time step.
#[derive(Debug, Clone)]
pub struct SyntheticInflow {
    faces: Vec<[f64; 3]>,
    chol: [[f64; 3]; 3],
    kappa: Vec<f64>,
    amp: Vec<f64>,
    a: f64,
    b: f64,
    rng: Rng,
    filtered: Vec<[f64; 3]>,
    started: bool,
    out: Vec<[f64; 3]>,
}

/// Davidson's Eq. 4 without the dissipative factor, up to a constant.
fn von_karman(kappa: f64, kappa_e: f64) -> f64 {
    let r = kappa / kappa_e;
    r.powi(4) / (1.0 + r * r).powf(17.0 / 6.0)
}

/// Lower Cholesky factor of a symmetric 3 x 3 tensor; `None` unless positive definite.
fn cholesky(r: &[[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let mut l = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..=i {
            let s = r[i][j] - (0..j).map(|k| l[i][k] * l[j][k]).sum::<f64>();
            if i == j {
                if s.is_nan() || s <= 0.0 {
                    return None;
                }
                l[i][i] = s.sqrt();
            } else {
                l[i][j] = s / l[j][j];
            }
        }
    }
    Some(l)
}

impl SyntheticInflow {
    /// Generator for the face centres `faces`.
    pub fn new(faces: &[[f64; 3]], spec: &InflowSpec) -> Result<Self, String> {
        let r = &spec.reynolds_stress;
        if (0..3).any(|i| (0..3).any(|j| r[i][j] != r[j][i])) {
            return Err("synthetic inflow: the Reynolds-stress tensor is not symmetric".into());
        }
        let chol = cholesky(r).ok_or("synthetic inflow: the Reynolds-stress tensor is not positive definite")?;
        let positive = |x: f64| x.is_finite() && x > 0.0;
        if spec.modes == 0
            || ![spec.length_scale, spec.spacing, spec.time_scale, spec.dt]
                .into_iter()
                .all(positive)
        {
            return Err("synthetic inflow: modes, length scale, spacing, time scale and dt must be positive".into());
        }
        let kappa_e = 1.453 * 9.0 * PI / (55.0 * spec.length_scale);
        let (k1, kmax) = (kappa_e / 2.0, PI / spec.spacing);
        if kmax <= k1 {
            return Err("synthetic inflow: the spacing resolves no wavenumber above kappa_e / 2".into());
        }
        let dk = (kmax - k1) / spec.modes as f64;
        let kappa: Vec<f64> = (0..spec.modes).map(|n| k1 + (n as f64 + 0.5) * dk).collect();
        let e: Vec<f64> = kappa.iter().map(|&k| von_karman(k, kappa_e)).collect();
        let total: f64 = e.iter().sum();
        // u_n^2 summing to 3/2 gives the isotropic field unit covariance (ADR 1181 D3)
        let amp = e.iter().map(|&x| (1.5 * x / total).sqrt()).collect();
        let a = (-spec.dt / spec.time_scale).exp();
        Ok(SyntheticInflow {
            faces: faces.to_vec(),
            chol,
            kappa,
            amp,
            a,
            b: (1.0 - a * a).sqrt(),
            rng: Rng::new(spec.seed),
            filtered: vec![[0.0; 3]; faces.len()],
            started: false,
            out: vec![[0.0; 3]; faces.len()],
        })
    }

    /// The fluctuation at each face (in the order given to `new`) for the next time step.
    pub fn step(&mut self) -> &[[f64; 3]] {
        let mut field = vec![[0.0; 3]; self.faces.len()];
        for (&k, &u) in self.kappa.iter().zip(&self.amp) {
            let phi = self.rng.range(0.0, 2.0 * PI);
            let alpha = self.rng.range(0.0, 2.0 * PI);
            let psi = self.rng.range(0.0, 2.0 * PI);
            let theta = (1.0 - 2.0 * self.rng.uniform()).acos();
            let (st, ct) = theta.sin_cos();
            let (sp, cp) = phi.sin_cos();
            let (sa, ca) = alpha.sin_cos();
            let kv = [k * st * cp, k * st * sp, k * ct];
            let sigma = [cp * ct * ca - sp * sa, sp * ct * ca + cp * sa, -st * ca];
            for (f, x) in field.iter_mut().zip(&self.faces) {
                let c = 2.0 * u * (kv[0] * x[0] + kv[1] * x[1] + kv[2] * x[2] + psi).cos();
                for i in 0..3 {
                    f[i] += c * sigma[i];
                }
            }
        }
        let (a, b) = if self.started { (self.a, self.b) } else { (0.0, 1.0) };
        self.started = true;
        for ((w, f), o) in self.filtered.iter_mut().zip(&field).zip(self.out.iter_mut()) {
            for i in 0..3 {
                w[i] = a * w[i] + b * f[i];
            }
            let l = &self.chol;
            *o = [
                l[0][0] * w[0],
                l[1][0] * w[0] + l[1][1] * w[1],
                l[2][0] * w[0] + l[2][1] * w[1] + l[2][2] * w[2],
            ];
        }
        &self.out
    }
}

/// Inlet condition from the generator (F-207 part P3, ADR 1183 D1): each call of [`InflowBc::next_bc`] steps the generator
/// once and gives the face values `mean + scale * u'` (Davidson's Eq. 6, `scale` his ramp to zero at the wall), to be set
/// on the inlet patch with `VectorField::set_bc` before each time step.
#[derive(Debug, Clone)]
pub struct InflowBc {
    gen: SyntheticInflow,
    mean: Vec<[f64; 3]>,
    scale: Vec<f64>,
}

impl InflowBc {
    /// Adapter for the generator's faces; `mean` and `scale` are given per face, in the generator's order.
    pub fn new(gen: SyntheticInflow, mean: Vec<[f64; 3]>, scale: Vec<f64>) -> Result<Self, String> {
        if mean.len() != gen.faces.len() || scale.len() != gen.faces.len() {
            return Err("synthetic inflow: mean and scale need one value per face".into());
        }
        Ok(InflowBc { gen, mean, scale })
    }

    /// The inlet values of the next time step.
    pub fn next_bc(&mut self) -> rcfd_fv::bc::FixedValue {
        let u = self.gen.step();
        let v = u
            .iter()
            .zip(&self.mean)
            .zip(&self.scale)
            .map(|((u, m), &s)| [m[0] + s * u[0], m[1] + s * u[1], m[2] + s * u[2]])
            .collect();
        rcfd_fv::bc::FixedValue(rcfd_fv::bc::Profile::PerFace(v))
    }
}
