//! A premixed flame in the variable-density solver (F-1682, ADR 1766).
//!
//! The gas is a [`GasMixture`](super::GasMixture) of two gases of fixed composition: burnt (index 0) and fresh (index 1, the
//! balance). The mass share `c` of burnt gas is the progress variable, with
//!
//! ```text
//! d(rho c)/dt + div(m c) = div(G grad c) + f W,   G = rho_u S L,   W = (2 rho_u S/L) c^2 (1 - c)
//! ```
//!
//! A plane front `c = 1/(1 + exp(-x/L))` of this equation burns `rho_u S`. The number `f` scales the source so that the whole flame
//! burns `rho_u S` for each square metre of its area, the integral of `|grad b|` with `b` the volume share of burnt gas; so neither
//! the thickness nor the curvature of the front changes the rate. `G` spreads the front numerically and carries no enthalpy. Heat
//! is set free by the enthalpies of formation of the two gases alone.

use super::{GasMixture, VarDensitySolver};
use crate::geometry::FvGeometry;
use crate::gradient::green_gauss;
use rcfd_core::vec3::{self, Vec3};

/// Index of the burnt gas in the mixture and in [`VarDensitySolver::y`].
pub const BURNT: usize = 0;
/// Index of the fresh gas.
pub const FRESH: usize = 1;

/// A ball of burnt gas that is formed at the start of a flame.
#[derive(Debug, Clone, PartialEq)]
pub struct Spark {
    /// Middle (m).
    pub position: Vec3,
    /// Radius of the burnt gas (m).
    pub radius: f64,
    /// Time at which it starts (s).
    pub time: f64,
    /// Time over which it is formed (s); 0 takes `radius/(sigma S)`, the time that the flame needs for the radius.
    pub duration: f64,
}

/// Settings of the flame.
#[derive(Debug, Clone, PartialEq)]
pub struct FlameSettings {
    /// Speed relative to the fresh gas at the reference state (m/s).
    pub speed: f64,
    /// Exponent of `p/p_ref`.
    pub pressure_exponent: f64,
    /// Exponent of `T_u/T_ref`.
    pub temperature_exponent: f64,
    /// Reference pressure (Pa).
    pub p_ref: f64,
    /// Reference temperature of the fresh gas (K).
    pub t_ref: f64,
    /// Cells across the front, `4 L/h`.
    pub cells: f64,
    /// Thickness `4 L` of the front (m) in place of [`cells`](Self::cells).
    pub thickness: Option<f64>,
    /// Sparks.
    pub sparks: Vec<Spark>,
    /// Start pressure (Pa) and temperature (K) of the fresh gas, the point on its isentrope.
    pub start: [f64; 2],
}

/// What the flame did in the last inner iteration.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FlameInfo {
    /// Area (m^2, for the depth of the mesh).
    pub area: f64,
    /// Speed relative to the fresh gas, mean over the area (m/s); 0 without a flame.
    pub speed: f64,
    /// The scale `f` of the source.
    pub factor: f64,
    /// Rate of burning (kg/s).
    pub rate: f64,
    /// Largest number of cells that the front passes in a step.
    pub courant: f64,
}

/// Temperature of the fresh gas on its isentrope and the ratio of the densities, over the pressure.
#[derive(Debug, Clone)]
pub struct FreshGas {
    r: f64,
    ln_p: f64,
    step: f64,
    t: Vec<f64>,
    sigma: Vec<f64>,
}

impl FreshGas {
    /// Steps of the table in `ln p`, from `p0 exp(-SPAN)` to `p0 exp(SPAN)`.
    const N: usize = 4000;
    const SPAN: f64 = 6.0;

    /// The table through the start state.
    pub fn new(mix: &GasMixture, [p0, t0]: [f64; 2]) -> Self {
        let only = |i: usize| move |k: usize| if k == i { 1.0 } else { 0.0 };
        let r = mix.r(only(FRESH));
        let rb = mix.r(only(BURNT));
        let step = 2.0 * Self::SPAN / Self::N as f64;
        // d ln T/d ln p = R/cp
        let slope = |ln_t: f64| r / mix.cp_h(ln_t.exp(), only(FRESH)).0;
        let mut t = vec![t0; Self::N + 1];
        for (range, h) in [
            ((Self::N / 2 + 1..=Self::N).collect::<Vec<_>>(), step),
            ((0..Self::N / 2).rev().collect(), -step),
        ] {
            let mut x = t0.ln();
            for i in range {
                let k1 = slope(x);
                let k2 = slope(x + 0.5 * h * k1);
                let k3 = slope(x + 0.5 * h * k2);
                let k4 = slope(x + h * k3);
                x += h / 6.0 * (k1 + 2.0 * k2 + 2.0 * k3 + k4);
                t[i] = x.exp();
            }
        }
        let sigma = t
            .iter()
            .map(|&t| {
                let h = mix.cp_h(t, only(FRESH)).1;
                rb * mix.t_from_h(h, 2000.0, only(BURNT)) / (r * t)
            })
            .collect();
        FreshGas {
            r,
            ln_p: p0.ln() - Self::SPAN,
            step,
            t,
            sigma,
        }
    }

    /// Temperature (K), density (kg/m^3) of the fresh gas and `rho_u/rho_b` at the pressure `p` (Pa).
    pub fn at(&self, p: f64) -> (f64, f64, f64) {
        let x = ((p.max(1e-300).ln() - self.ln_p) / self.step).clamp(0.0, Self::N as f64 - 1e-9);
        let (i, w) = (x as usize, x.fract());
        let of = |v: &[f64]| v[i] + w * (v[i + 1] - v[i]);
        let t = of(&self.t);
        (t, p / (self.r * t), of(&self.sigma))
    }
}

/// Mass share of burnt gas for its volume share `b`.
fn mass_share(b: f64, sigma: f64) -> f64 {
    b / (b + (1.0 - b) * sigma)
}

/// Volume share of burnt gas for its mass share `c`.
fn volume_share(c: f64, sigma: f64) -> f64 {
    sigma * c / (1.0 + (sigma - 1.0) * c)
}

/// Place of the middle of the front (`b = 1/2`) of a spark, over its radius, for every `L` over the radius: the ball with the smooth
/// front holds as much burnt gas as a sharp ball of the radius. Without this a ball of `L = 0.6 R` holds five times as much.
struct BallTable {
    /// Middle of the front over the radius at `L/R = k STEP`.
    middle: Vec<f64>,
}

impl BallTable {
    const STEP: f64 = 0.02;
    const N: usize = 500;

    /// The table in 1, 2 or 3 dimensions.
    fn new(dims: i32) -> Self {
        // volume over that of the sharp ball, by Simpson's rule up to where the front has faded
        let volume = |l: f64, m: f64| {
            let n = 400;
            let end = m.max(0.0) + 40.0 * l;
            let f = |x: f64| f64::from(dims) * x.powi(dims - 1) / (1.0 + ((x - m) / l).exp());
            let h = end / n as f64;
            let sum = |odd: usize| (odd..n).step_by(2).map(|i| f(i as f64 * h)).sum::<f64>();
            h / 3.0 * (f(0.0) + f(end) + 4.0 * sum(1) + 2.0 * sum(2))
        };
        let of = |k: usize| {
            let l = Self::STEP * k as f64;
            let (mut lo, mut hi) = (-60.0 * l, 1.5);
            for _ in 0..60 {
                let m = 0.5 * (lo + hi);
                if volume(l, m) > 1.0 {
                    hi = m;
                } else {
                    lo = m;
                }
            }
            0.5 * (lo + hi)
        };
        BallTable {
            middle: std::iter::once(1.0).chain((1..=Self::N).map(of)).collect(),
        }
    }

    /// The middle of the front of a ball of `radius` for the length `l`.
    fn middle(&self, radius: f64, l: f64) -> f64 {
        let x = (l / radius / Self::STEP).min(Self::N as f64 - 1e-9);
        let (i, w) = (x as usize, x.fract());
        radius * (self.middle[i] + w * (self.middle[i + 1] - self.middle[i]))
    }
}

/// The flame of a solver.
#[derive(Debug, Clone)]
pub struct Flame {
    /// Settings.
    pub settings: FlameSettings,
    /// Fresh gas over the pressure.
    pub fresh: FreshGas,
    /// `L` of every cell (m).
    length: Vec<f64>,
    /// Size of every cell (m).
    size: Vec<f64>,
    /// Profile of every spark: the cells with their share of burnt gas.
    balls: Vec<Vec<(usize, f64)>>,
    /// Cells that a spark leads up in the step in progress, with their target.
    lead: Vec<(usize, f64)>,
    /// Length of the step in progress (s).
    step: f64,
    /// Last iteration.
    pub info: FlameInfo,
}

/// Size of the cells: the larger of the cube root of the volume and twice the largest distance from the centre of a cell to the
/// centre of one of its faces; in 2D without the depth.
fn cell_sizes(g: &FvGeometry) -> Vec<f64> {
    let m = &g.mesh;
    let (vol, x, xf) = (m.cell_volumes(), m.cell_centres(), m.face_centres());
    let dims = g.active.iter().filter(|a| **a).count().max(1);
    // extent of the mesh along the directions that are not solved
    let mut depth = 1.0;
    for k in (0..3).filter(|&k| !g.active[k]) {
        let x = m.points().iter().map(|p| p[k]);
        let (lo, hi) = x.fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(v), h.max(v)));
        depth *= hi - lo;
    }
    (0..g.n_cells())
        .map(|c| {
            let faces = m.cell_faces(c).iter().filter(|&&f| !g.empty[f]);
            let far = faces.map(|&f| vec3::norm(vec3::sub(xf[f], x[c]))).fold(0.0, f64::max);
            (2.0 * far).max((vol[c] / depth).powf(1.0 / dims as f64))
        })
        .collect()
}

/// Unit normals of the front: the gradient, summed twice over the neighbours. The gradient of a cell scatters on a mesh that is not
/// regular; its part along a smooth normal does not add that scatter to the surface.
fn normals(g: &FvGeometry, grad: &[Vec3]) -> Vec<Vec3> {
    let vol = g.mesh.cell_volumes();
    let (own, nei) = (g.mesh.owner(), g.mesh.neighbour());
    let mut v: Vec<Vec3> = grad.iter().zip(vol).map(|(g, v)| vec3::scale(*g, *v)).collect();
    for _ in 0..2 {
        let mut sum = v.clone();
        for f in 0..g.n_internal {
            sum[own[f]] = vec3::add(sum[own[f]], v[nei[f]]);
            sum[nei[f]] = vec3::add(sum[nei[f]], v[own[f]]);
        }
        v = sum;
    }
    v.iter()
        .map(|v| {
            let size = vec3::norm(*v);
            if size > 0.0 {
                vec3::scale(*v, 1.0 / size)
            } else {
                *v
            }
        })
        .collect()
}

impl Flame {
    /// The flame on a mesh.
    pub fn new(g: &FvGeometry, mix: &GasMixture, settings: FlameSettings) -> Self {
        let fresh = FreshGas::new(mix, settings.start);
        let size = cell_sizes(g);
        let mut length: Vec<f64> = match settings.thickness {
            Some(t) => vec![t / 4.0; size.len()],
            None => size.iter().map(|h| settings.cells * h / 4.0).collect(),
        };
        if settings.thickness.is_none() {
            let (own, nei) = (g.mesh.owner(), g.mesh.neighbour());
            for _ in 0..2 {
                let mut sum: Vec<(f64, f64)> = length.iter().map(|l| (*l, 1.0)).collect();
                for f in 0..g.n_internal {
                    for (a, b) in [(own[f], nei[f]), (nei[f], own[f])] {
                        sum[a].0 += length[b];
                        sum[a].1 += 1.0;
                    }
                }
                length = sum.iter().map(|(s, n)| s / n).collect();
            }
        }
        let sigma = fresh.at(settings.start[0]).2;
        let dims = g.active.iter().filter(|a| **a).count().max(1);
        let table = BallTable::new(dims as i32);
        let balls = settings
            .sparks
            .iter()
            .map(|s| {
                let x = g.mesh.cell_centres();
                (0..x.len())
                    .filter_map(|c| {
                        // in 2D the ball is a disc: the depth of the mesh does not count
                        let d = vec3::sub(x[c], s.position);
                        let r = vec3::norm([0, 1, 2].map(|k| if g.active[k] { d[k] } else { 0.0 }));
                        let c_of = mass_share(
                            1.0 / (1.0 + ((r - table.middle(s.radius, length[c])) / length[c]).exp()),
                            sigma,
                        );
                        (c_of > 1e-4).then_some((c, c_of))
                    })
                    .collect()
            })
            .collect();
        Flame {
            settings,
            fresh,
            length,
            size,
            balls,
            lead: Vec::new(),
            step: 0.0,
            info: FlameInfo::default(),
        }
    }

    /// Temperature, density of the fresh gas, density ratio and speed of the flame at the pressure `p`.
    pub fn state(&self, p: f64) -> (f64, f64, f64, f64) {
        let s = &self.settings;
        let (t, rho, sigma) = self.fresh.at(p);
        let mut speed = s.speed;
        if s.pressure_exponent != 0.0 {
            speed *= (p / s.p_ref).powf(s.pressure_exponent);
        }
        if s.temperature_exponent != 0.0 {
            speed *= (t / s.t_ref).powf(s.temperature_exponent);
        }
        (t, rho, sigma, speed)
    }

    /// Fewest cells across the front, and the share of the cells with fewer than `limit`.
    pub fn resolution(&self, limit: f64) -> (f64, f64) {
        let across = self.length.iter().zip(&self.size).map(|(l, h)| 4.0 * l / h);
        let few = across.clone().filter(|n| *n < limit).count();
        (across.fold(f64::MAX, f64::min), few as f64 / self.size.len() as f64)
    }

    /// For each spark `L` in its middle and the number of cells it fills to a tenth of the volume at least.
    pub fn spark_fit(&self) -> Vec<(f64, usize)> {
        let sigma = self.fresh.at(self.settings.start[0]).2;
        self.balls
            .iter()
            .map(|b| {
                let most = b.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1));
                let lit = b.iter().filter(|(_, c)| volume_share(*c, sigma) >= 0.1).count();
                (most.map_or(f64::INFINITY, |(c, _)| self.length[c]), lit)
            })
            .collect()
    }

    /// The cells that the sparks lead up to a share of burnt gas in the step from `t0` to `t1`.
    pub(super) fn begin_step(&mut self, t0: f64, t1: f64, c_old: &[f64]) {
        let (_, _, sigma, speed) = self.state(self.settings.start[0]);
        self.step = t1 - t0;
        self.lead.clear();
        for (s, ball) in self.settings.sparks.iter().zip(&self.balls) {
            let duration = if s.duration > 0.0 {
                s.duration
            } else {
                s.radius / (sigma * speed)
            };
            // the step that holds the end of the spark is its last one
            let share = ((t1 - s.time) / duration).min(1.0);
            if share > 0.0 && t0 < s.time + duration {
                let up = ball.iter().map(|&(c, v)| (c, share * v));
                self.lead.extend(up.filter(|&(c, v)| v > c_old[c]));
            }
        }
    }
}

/// What the flame adds to the equation of the burnt gas.
pub(super) struct FlameTerms {
    /// `G` at the faces (kg/m/s).
    pub gamma: Vec<f64>,
    /// Addition to the diagonal.
    pub diag: Vec<f64>,
    /// Addition to the right-hand side.
    pub b: Vec<f64>,
}

impl VarDensitySolver {
    /// The source and the spreading of the flame at the present pressure and composition; `None` without a flame.
    pub(super) fn flame_terms(&mut self) -> Option<FlameTerms> {
        let flame = self.flame.as_ref()?;
        let g = &self.geom;
        let n = g.n_cells();
        let vol = g.mesh.cell_volumes();
        let c = &self.y[BURNT].values;
        // rho_u S, sigma, S
        let state: Vec<(f64, f64, f64)> = (0..n)
            .map(|i| {
                let (_, rho, sigma, speed) = flame.state(self.p.values[i]);
                (rho * speed, sigma, speed)
            })
            .collect();
        let b: Vec<f64> = (0..n).map(|i| volume_share(c[i], state[i].1)).collect();
        let own = g.mesh.owner();
        let edge: Vec<f64> = (g.n_internal..g.mesh.n_faces()).map(|f| b[own[f]]).collect();
        // no change along the normal of a boundary face: from the centre of the cell to that of the face only the way along it counts
        let first = green_gauss(g, &b, &edge, 0);
        let (sf, xf, xc) = (g.mesh.face_area_vectors(), g.mesh.face_centres(), g.mesh.cell_centres());
        let edge: Vec<f64> = (g.n_internal..g.mesh.n_faces())
            .map(|f| {
                let (i, way) = (own[f], vec3::sub(xf[f], xc[own[f]]));
                let out = vec3::scale(sf[f], 1.0 / vec3::norm(sf[f]).max(1e-300));
                let along = vec3::sub(way, vec3::scale(out, vec3::dot(way, out)));
                b[i] + vec3::dot(first[i], along)
            })
            .collect();
        let grad = green_gauss(g, &b, &edge, 1);
        let normal = normals(g, &grad);
        let (mut area, mut wanted, mut speed, mut shape, mut courant) = (0.0, 0.0, 0.0, 0.0, 0.0_f64);
        // the source for f = 1 and its slope, per volume
        let mut w = vec![(0.0, 0.0); n];
        for i in 0..n {
            let (m, sigma, s) = state[i];
            let k = 2.0 * m / flame.length[i];
            let x = c[i].clamp(0.0, 1.0);
            w[i] = (k * x * x * (1.0 - x), k * x * (2.0 - 3.0 * x));
            let slope = vec3::dot(grad[i], normal[i]);
            let a = slope * vol[i];
            area += a;
            wanted += m * a;
            speed += s * a;
            shape += w[i].0 * vol[i];
            if slope * flame.size[i] > 0.05 {
                courant = courant.max(sigma * s * flame.step / flame.size[i]);
            }
        }
        // the part of the front that a wall holds back, until 98 percent of the volume there is burnt
        for f in (g.n_internal..g.mesh.n_faces()).filter(|&f| !g.empty[f]) {
            let i = own[f];
            // the front moves against the gradient; below 0.2 the angle is one of the mesh
            let size = vec3::norm(sf[f]);
            let head_on = ((-vec3::dot(normal[i], sf[f]) / size - 0.2) / 0.8).max(0.0);
            let a = b[i] * ((1.0 - b[i]) / 0.02).clamp(0.0, 1.0) * head_on * size;
            area += a;
            wanted += state[i].0 * a;
            speed += state[i].2 * a;
        }
        let factor = if shape > 0.0 {
            if g.empty.is_empty() { wanted / shape } else { 1.0 }
        } else {
            1.0
        };
        let c0 = self.coef.map_or(0.0, |c| c.0);
        let (mut diag, mut rhs) = (vec![0.0; n], vec![0.0; n]);
        for i in 0..n {
            // linear in the new value, except where the slope would take the diagonal away
            let slope = (factor * w[i].1).min(0.5 * c0 * self.rho[i]);
            diag[i] = -vol[i] * slope;
            rhs[i] = vol[i] * (factor * w[i].0 - slope * c[i]);
        }
        for &(i, target) in &flame.lead {
            let pull = 1e3 * vol[i] * c0 * self.rho[i];
            diag[i] = pull;
            rhs[i] = pull * target;
        }
        let spread: Vec<f64> = (0..n).map(|i| state[i].0 * flame.length[i]).collect();
        let edge: Vec<f64> = (g.n_internal..g.mesh.n_faces()).map(|f| spread[own[f]]).collect();
        let gamma = self.face_values(&spread, &edge);
        let info = FlameInfo {
            area,
            speed: if area > 0.0 { speed / area } else { 0.0 },
            factor,
            rate: factor * shape,
            courant,
        };
        if let Some(f) = &mut self.flame {
            f.info = info;
        }
        Some(FlameTerms { gamma, diag, b: rhs })
    }

    /// What is wrong with the settings of the flame, if anything.
    pub(super) fn check_flame(&self) -> Option<String> {
        let s = self.settings.flame.as_ref()?;
        let positive = |v: f64| v > 0.0 && v.is_finite();
        if self.y.len() != 2 || self.settings.mixture.as_ref().map(|m| m.balance) != Some(FRESH) {
            return Some("a flame needs a gas of two parts, burnt and fresh, with the fresh gas as the balance".into());
        }
        if ![s.speed, s.p_ref, s.t_ref, s.start[0], s.start[1], s.cells]
            .into_iter()
            .all(positive)
            || s.thickness.is_some_and(|t| !positive(t))
        {
            return Some("a flame needs a positive speed, thickness, reference state and start state".into());
        }
        let spark = |s: &Spark| positive(s.radius) && s.time.is_finite() && s.duration >= 0.0 && s.duration.is_finite();
        (!s.sparks.iter().all(spark)).then(|| "a spark needs a positive radius, a time and a duration >= 0".into())
    }
}
