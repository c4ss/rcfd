//! Steady flat premixed flame that travels freely into the fresh gas, with full chemistry (roadmap F-1556, ADR 1668).
//!
//! With the mass flux `m` (kg/m2/s) the balances are `d/dx (m Y_k + J_k) = W_k wdot_k` and, for the enthalpy of the mixture `h`,
//! `d/dx (m h + sum_k h_k J_k - lambda dT/dx) = 0`, at constant pressure. `J_k = -rho D_k (W_k/W) dX_k/dx` with a correction
//! `-Y_k sum_j J_j`, which makes the diffusion fluxes sum to zero (arXiv:1808.05463, Eqs. 7 to 9).
//!
//! Finite volumes around the nodes with face values as means of the two nodes: second order, and what leaves one cell enters the
//! next, so mass, elements and enthalpy balance to the tolerance of the solver. The inlet face carries the flux of the fresh gas;
//! at the outlet nothing changes any more. One temperature is held at one node (the anchor), which fixes the place of the flame, and
//! `m` is found with it; it is stored at every node, so that the Jacobian stays block tridiagonal. Newton's method with the damping
//! test on the next simplified step; implicit steps in time where it fails.

use crate::equil::{equilibrium, Constraint};
use crate::mech::{Mechanism, R_GAS};
use crate::ode::{lu_factor, lu_solve};
use crate::transport::Transport;

/// Error of the flame solver; the text names the cause.
#[derive(Debug, Clone, PartialEq)]
pub struct FlameError(pub String);

impl std::fmt::Display for FlameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for FlameError {}

/// Molecular transport of the flame.
#[derive(Debug, Clone)]
pub enum Model {
    /// Mixture-averaged, from a transport file.
    Mixture(Transport),
    /// `lambda/cp = rho D_k` = this constant (kg/m/s): Lewis number 1, for closed forms.
    Constant(f64),
}

/// The fresh gas.
#[derive(Debug, Clone, PartialEq)]
pub struct Fresh {
    /// Pressure, Pa.
    pub p: f64,
    /// Temperature, K.
    pub t: f64,
    /// Mass fractions.
    pub y: Vec<f64>,
}

/// Solver controls.
#[derive(Debug, Clone, Copy)]
pub struct FlameOptions {
    /// Guess of the speed, m/s: it sets the width of the first grid only.
    pub speed_guess: f64,
    /// Largest change of a quantity between two nodes, as a share of its range.
    pub grad: f64,
    /// Largest change of a slope at a node, as a share of the range of the slopes.
    pub curv: f64,
    /// Largest number of nodes.
    pub max_nodes: usize,
    /// Largest residual of a balance, as a share of the mass flux.
    pub tol: f64,
    /// Time steps on one grid.
    pub max_steps: usize,
}

impl Default for FlameOptions {
    fn default() -> Self {
        FlameOptions {
            speed_guess: 0.4,
            grad: 0.06,
            curv: 0.1,
            max_nodes: 500,
            tol: 1e-11,
            max_steps: 600,
        }
    }
}

/// A converged flame. Node 0 is on the fresh side.
#[derive(Debug, Clone, PartialEq)]
pub struct Flame {
    /// Fresh gas.
    pub fresh: Fresh,
    /// Nodes, m; the anchor is at 0.
    pub x: Vec<f64>,
    /// Temperature, K.
    pub t: Vec<f64>,
    /// Mass fractions, `y[node][species]`.
    pub y: Vec<Vec<f64>>,
    /// Mass flux at the nodes, kg/m2/s.
    pub m: Vec<f64>,
    /// Node of the held temperature.
    pub anchor: usize,
    /// Density of the fresh gas, kg/m3.
    pub rho_u: f64,
    /// Largest residual, as a share of the mass flux.
    pub residual: f64,
    /// Steps in time that were needed, over all grids.
    pub time_steps: usize,
}

/// Largest deviation of the fluxes through a flame from those of the fresh gas.
#[derive(Debug, Clone, PartialEq)]
pub struct Balance {
    /// Mass flux at the nodes, relative.
    pub mass: f64,
    /// Flux of each element at the faces, relative to its flux in the fresh gas.
    pub elements: f64,
    /// Enthalpy flux at the faces, relative to the mass flux times `cp_u (T_b - T_u)`.
    pub energy: f64,
}

impl Flame {
    /// Speed relative to the fresh gas, m/s.
    pub fn speed(&self) -> f64 {
        self.m[0] / self.rho_u
    }

    /// Temperature of the burnt gas, K.
    pub fn t_burnt(&self) -> f64 {
        self.t[self.t.len() - 1]
    }

    /// Thickness `(T_b - T_u) / max dT/dx`, m.
    pub fn thickness(&self) -> f64 {
        let s = (1..self.x.len())
            .map(|i| (self.t[i] - self.t[i - 1]) / (self.x[i] - self.x[i - 1]))
            .fold(0.0, f64::max);
        (self.t_burnt() - self.fresh.t) / s
    }

    /// Balance of mass, elements and energy over the flame.
    pub fn balance(&self, mech: &Mechanism, model: &Model) -> Balance {
        let pr = Problem::new(mech, model, &self.fresh, self.t_burnt(), self.t[self.anchor]);
        let n = pr.n;
        let u = self.state();
        let mut b = Balance {
            mass: 0.0,
            elements: 0.0,
            energy: 0.0,
        };
        let zu = mech.element_mass_fractions(&self.fresh.y);
        for i in 0..self.x.len() - 1 {
            let (a, c) = (
                &u[i * (n + 2)..(i + 1) * (n + 2)],
                &u[(i + 1) * (n + 2)..(i + 2) * (n + 2)],
            );
            let m = self.m[i];
            b.mass = b.mass.max((self.m[i + 1] / self.m[0] - 1.0).abs());
            let mut j = vec![0.0; n + 1];
            pr.diffusive(a, c, self.x[i + 1] - self.x[i], &pr.coefs(a, c), &mut j);
            let f: Vec<f64> = (0..n).map(|k| 0.5 * m * (a[k] + c[k]) + j[k]).collect();
            for (z, zu) in mech.element_mass_fractions(&f).iter().zip(&zu) {
                if *zu > 0.0 {
                    b.elements = b.elements.max((z / (m * zu) - 1.0).abs());
                }
            }
            let h = 0.5 * m * (mech.h_mass(a[n], &a[..n]) + mech.h_mass(c[n], &c[..n])) + j[n];
            b.energy = b.energy.max((h / m - pr.h_u).abs() / pr.hs);
        }
        b
    }

    fn state(&self) -> Vec<f64> {
        let mut u = Vec::new();
        for i in 0..self.x.len() {
            u.extend(&self.y[i]);
            u.push(self.t[i]);
            u.push(self.m[i]);
        }
        u
    }

    /// The same profile with a node put in the middle of every interval marked in `split`.
    fn split(&self, split: &[bool]) -> Flame {
        let mut f = self.clone();
        (f.x, f.t, f.y, f.m) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for i in 0..self.x.len() {
            if i == self.anchor {
                f.anchor = f.x.len();
            }
            f.x.push(self.x[i]);
            f.t.push(self.t[i]);
            f.y.push(self.y[i].clone());
            f.m.push(self.m[i]);
            if i + 1 < self.x.len() && split[i] {
                f.x.push(0.5 * (self.x[i] + self.x[i + 1]));
                f.t.push(0.5 * (self.t[i] + self.t[i + 1]));
                f.y.push(
                    (0..self.y[i].len())
                        .map(|k| 0.5 * (self.y[i][k] + self.y[i + 1][k]))
                        .collect(),
                );
                f.m.push(self.m[i]);
            }
        }
        f
    }

    /// Intervals that are too long for the options.
    fn marks(&self, o: &FlameOptions) -> Vec<bool> {
        let nn = self.x.len();
        let mut mark = vec![false; nn - 1];
        let ns = self.y[0].len();
        for c in 0..=ns {
            let v: Vec<f64> = (0..nn).map(|i| if c < ns { self.y[i][c] } else { self.t[i] }).collect();
            let range = |v: &[f64]| {
                let (lo, hi) = v.iter().fold((f64::MAX, f64::MIN), |(l, h), x| (l.min(*x), h.max(*x)));
                hi - lo
            };
            let r = range(&v);
            if c < ns && r < 1e-4 {
                continue;
            }
            let s: Vec<f64> = (1..nn)
                .map(|i| (v[i] - v[i - 1]) / (self.x[i] - self.x[i - 1]))
                .collect();
            let rs = range(&s);
            for i in 0..nn - 1 {
                mark[i] |= (v[i + 1] - v[i]).abs() > o.grad * r;
                if i > 0 && (s[i] - s[i - 1]).abs() > o.curv * rs {
                    mark[i] = true;
                    mark[i - 1] = true;
                }
            }
        }
        // neighbouring intervals differ by a factor of three at most
        for i in 0..nn - 1 {
            let d = self.x[i + 1] - self.x[i];
            mark[i] |= i > 0 && d > 3.0 * (self.x[i] - self.x[i - 1]);
            mark[i] |= i + 2 < nn && d > 3.0 * (self.x[i + 2] - self.x[i + 1]);
        }
        mark
    }
}

/// Transport coefficients of a face: `rho D_k W_k / W` and the conductivity.
struct Coefs {
    g: Vec<f64>,
    lam: f64,
}

struct Problem<'a> {
    mech: &'a Mechanism,
    model: &'a Model,
    fresh: &'a Fresh,
    n: usize,
    /// Species whose balance is replaced by `sum Y = 1`: the most abundant one of the fresh gas.
    bath: usize,
    h_u: f64,
    /// Scale of the enthalpy, `cp_u (T_b - T_u)`, and of the temperature.
    hs: f64,
    dt: f64,
    t_fix: f64,
}

/// A block tridiagonal matrix, factorised by block elimination; the rows are scaled.
struct Factors {
    nb: usize,
    scale: Vec<f64>,
    lo: Vec<Vec<f64>>,
    lu: Vec<(Vec<f64>, Vec<usize>)>,
    /// `D^-1 U` of each row.
    e: Vec<Vec<f64>>,
}

/// Solve for many right-hand sides, the columns of the row-major matrix `b`.
fn lu_solve_many(a: &[f64], n: usize, piv: &[usize], b: &mut [f64]) {
    for k in 0..n {
        if piv[k] != k {
            for j in 0..n {
                b.swap(k * n + j, piv[k] * n + j);
            }
        }
    }
    for i in 1..n {
        let (done, rest) = b.split_at_mut(i * n);
        for k in 0..i {
            let f = a[i * n + k];
            if f != 0.0 {
                rest[..n].iter_mut().zip(&done[k * n..]).for_each(|(r, d)| *r -= f * d);
            }
        }
    }
    for i in (0..n).rev() {
        let (head, done) = b.split_at_mut((i + 1) * n);
        let row = &mut head[i * n..];
        for k in i + 1..n {
            let f = a[i * n + k];
            if f != 0.0 {
                row.iter_mut()
                    .zip(&done[(k - i - 1) * n..])
                    .for_each(|(r, d)| *r -= f * d);
            }
        }
        let d = a[i * n + i];
        row.iter_mut().for_each(|r| *r /= d);
    }
}

impl Factors {
    fn new(nb: usize, blocks: Vec<[Vec<f64>; 3]>) -> Option<Factors> {
        let mut f = Factors {
            nb,
            scale: Vec::new(),
            lo: Vec::new(),
            lu: Vec::new(),
            e: Vec::new(),
        };
        for (i, [mut lo, mut d, mut up]) in blocks.into_iter().enumerate() {
            for r in 0..nb {
                let row = r * nb..(r + 1) * nb;
                let s = d[row.clone()].iter().fold(0.0_f64, |a, b| a.max(b.abs()));
                if !(s > 0.0 && s.is_finite()) {
                    return None;
                }
                for b in [&mut lo, &mut d, &mut up] {
                    b[row.clone()].iter_mut().for_each(|v| *v /= s);
                }
                f.scale.push(s);
            }
            if i > 0 {
                let e = &f.e[i - 1];
                for r in 0..nb {
                    for k in 0..nb {
                        let l = lo[r * nb + k];
                        if l != 0.0 {
                            let row = &mut d[r * nb..(r + 1) * nb];
                            row.iter_mut().zip(&e[k * nb..]).for_each(|(a, b)| *a -= l * b);
                        }
                    }
                }
            }
            let mut piv = vec![0; nb];
            if !lu_factor(&mut d, nb, &mut piv) {
                return None;
            }
            lu_solve_many(&d, nb, &piv, &mut up);
            f.lo.push(lo);
            f.lu.push((d, piv));
            f.e.push(up);
        }
        Some(f)
    }

    /// The solution of `J d = -r`.
    fn step(&self, r: &[f64]) -> Vec<f64> {
        let nb = self.nb;
        let mut d: Vec<f64> = r.iter().zip(&self.scale).map(|(r, s)| -r / s).collect();
        for i in 0..self.lu.len() {
            let (before, here) = d.split_at_mut(i * nb);
            if i > 0 {
                let prev = &before[(i - 1) * nb..];
                for a in 0..nb {
                    here[a] -= (0..nb).map(|b| self.lo[i][a * nb + b] * prev[b]).sum::<f64>();
                }
            }
            lu_solve(&self.lu[i].0, nb, &self.lu[i].1, &mut here[..nb]);
        }
        for i in (0..self.lu.len() - 1).rev() {
            let (here, after) = d.split_at_mut((i + 1) * nb);
            for a in 0..nb {
                here[i * nb + a] -= (0..nb).map(|b| self.e[i][a * nb + b] * after[b]).sum::<f64>();
            }
        }
        d
    }
}

/// Steps in time: the profile at the old time and the inverse of the step.
type Old<'a> = Option<(&'a [f64], f64)>;

impl<'a> Problem<'a> {
    fn new(mech: &'a Mechanism, model: &'a Model, fresh: &'a Fresh, t_b: f64, t_fix: f64) -> Problem<'a> {
        let y = &fresh.y;
        Problem {
            mech,
            model,
            fresh,
            n: y.len(),
            bath: (0..y.len()).max_by(|&a, &b| y[a].total_cmp(&y[b])).unwrap_or(0),
            h_u: mech.h_mass(fresh.t, y),
            hs: mech.cp_mass(fresh.t, y) * (t_b - fresh.t),
            dt: t_b - fresh.t,
            t_fix,
        }
    }

    fn coefs(&self, a: &[f64], b: &[f64]) -> Coefs {
        let n = self.n;
        let y: Vec<f64> = (0..n).map(|k| 0.5 * (a[k] + b[k])).collect();
        let t = 0.5 * (a[n] + b[n]);
        let w = self.mech.mean_w(&y);
        match self.model {
            Model::Constant(g) => Coefs {
                g: self.mech.species.iter().map(|s| g * s.w / w).collect(),
                lam: g * self.mech.cp_mass(t, &y),
            },
            Model::Mixture(tr) => {
                let x = self.mech.y_to_x(&y);
                let mut d = vec![0.0; n];
                let lam = tr.mixture(t, self.fresh.p, &x, &mut d);
                let rho = self.fresh.p * w / (R_GAS * t);
                Coefs {
                    g: d.iter()
                        .zip(&self.mech.species)
                        .map(|(d, s)| rho * d * s.w / w)
                        .collect(),
                    lam,
                }
            }
        }
    }

    /// Diffusion fluxes of the species and, last, the enthalpy they carry with the conducted heat, from node `a` to node `b`.
    fn diffusive(&self, a: &[f64], b: &[f64], dx: f64, c: &Coefs, out: &mut [f64]) {
        let n = self.n;
        let sp = &self.mech.species;
        let (wa, wb) = (self.mech.mean_w(&a[..n]), self.mech.mean_w(&b[..n]));
        let mut sum = 0.0;
        for k in 0..n {
            out[k] = -c.g[k] * (b[k] * wb - a[k] * wa) / (sp[k].w * dx);
            sum += out[k];
        }
        let t = 0.5 * (a[n] + b[n]);
        let mut q = -c.lam * (b[n] - a[n]) / dx;
        for k in 0..n {
            out[k] -= 0.5 * (a[k] + b[k]) * sum;
            q += out[k] * R_GAS * t * sp[k].h_rt(t) / sp[k].w;
        }
        out[n] = q;
    }

    /// Mass production of the species, kg/m3/s.
    fn source(&self, u: &[f64], s: &mut [f64]) {
        let n = self.n;
        let t = u[n];
        let rho = self.fresh.p * self.mech.mean_w(&u[..n]) / (R_GAS * t);
        let sp = &self.mech.species;
        let c: Vec<f64> = (0..n).map(|k| rho * u[k].max(0.0) / sp[k].w).collect();
        self.mech.production_rates(t, &c, s);
        for k in 0..n {
            s[k] *= sp[k].w;
        }
    }

    fn rho(&self, u: &[f64]) -> f64 {
        self.fresh.p * self.mech.mean_w(&u[..self.n]) / (R_GAS * u[self.n])
    }

    /// Residuals: balances as fluxes in kg/m2/s (the energy divided by `hs`), node by node.
    fn residual(&self, x: &[f64], anchor: usize, u: &[f64], old: Old) -> Vec<f64> {
        let (n, nb, nn) = (self.n, self.n + 2, x.len());
        let at = |i: usize| &u[i * nb..(i + 1) * nb];
        let mut face = vec![vec![0.0; n + 1]; nn - 1];
        for i in 0..nn - 1 {
            self.diffusive(
                at(i),
                at(i + 1),
                x[i + 1] - x[i],
                &self.coefs(at(i), at(i + 1)),
                &mut face[i],
            );
        }
        let h: Vec<f64> = (0..nn).map(|i| self.mech.h_mass(at(i)[n], &at(i)[..n])).collect();
        let mut r = vec![0.0; nn * nb];
        let mut s = vec![0.0; n];
        for i in 0..nn {
            let r = &mut r[i * nb..(i + 1) * nb];
            let v = at(i);
            let m = v[n + 1];
            if i == 0 {
                let w = at(1);
                for k in 0..n {
                    r[k] = m * (0.5 * (v[k] + w[k]) - self.fresh.y[k]) + face[0][k];
                }
                r[n] = (m * (0.5 * (h[0] + h[1]) - self.h_u) + face[0][n]) / self.hs;
            } else if i == nn - 1 {
                let w = at(i - 1);
                for k in 0..n {
                    r[k] = v[k] - w[k];
                }
                r[n] = (v[n] - w[n]) / self.dt;
            } else {
                let (a, b) = (at(i - 1), at(i + 1));
                let dx = 0.5 * (x[i + 1] - x[i - 1]);
                self.source(v, &mut s);
                for k in 0..n {
                    r[k] = 0.5 * m * (b[k] - a[k]) + face[i][k] - face[i - 1][k] - s[k] * dx;
                }
                r[n] = (0.5 * m * (h[i + 1] - h[i - 1]) + face[i][n] - face[i - 1][n]) / self.hs;
                if let Some((o, idt)) = old {
                    let o = &o[i * nb..(i + 1) * nb];
                    let c = self.rho(o) * dx * idt;
                    for k in 0..n {
                        r[k] += c * (v[k] - o[k]);
                    }
                    r[n] += c * (h[i] - self.mech.h_mass(o[n], &o[..n])) / self.hs;
                }
            }
            r[self.bath] = v[..n].iter().sum::<f64>() - 1.0;
            r[n + 1] = match i.cmp(&anchor) {
                std::cmp::Ordering::Less => m - at(i + 1)[n + 1],
                std::cmp::Ordering::Equal => (v[n] - self.t_fix) / self.dt,
                std::cmp::Ordering::Greater => m - at(i - 1)[n + 1],
            };
        }
        r
    }

    /// Add `sign` times the derivatives of the diffusive fluxes of the face `a`-`b` to the blocks of `a` and of `b`.
    fn face_jacobian(&self, a: &[f64], b: &[f64], dx: f64, sign: f64, da: &mut [f64], db: &mut [f64]) {
        let (n, nb) = (self.n, self.n + 2);
        let c0 = self.coefs(a, b);
        let (mut f0, mut f1) = (vec![0.0; n + 1], vec![0.0; n + 1]);
        self.diffusive(a, b, dx, &c0, &mut f0);
        for (side, block) in [(0, da), (1, db)] {
            let mut v = [a.to_vec(), b.to_vec()];
            for l in 0..=n {
                let keep = v[side][l];
                let d = if l < n { 1e-6 } else { 1e-6 * keep };
                v[side][l] = keep + d;
                // the dependence of the coefficients on the composition is left out of the Jacobian
                if l < n {
                    self.diffusive(&v[0], &v[1], dx, &c0, &mut f1);
                } else {
                    self.diffusive(&v[0], &v[1], dx, &self.coefs(&v[0], &v[1]), &mut f1);
                }
                v[side][l] = keep;
                for k in 0..=n {
                    let s = if k == n { sign / self.hs } else { sign };
                    block[k * nb + l] += s * (f1[k] - f0[k]) / d;
                }
            }
        }
    }

    /// Blocks `[d/du_{i-1}, d/du_i, d/du_{i+1}]` of node `i`.
    fn blocks(&self, x: &[f64], anchor: usize, u: &[f64], old: Old, i: usize) -> [Vec<f64>; 3] {
        let (n, nb, nn) = (self.n, self.n + 2, x.len());
        let at = |i: usize| &u[i * nb..(i + 1) * nb];
        let mut lo = vec![0.0; nb * nb];
        let mut di = vec![0.0; nb * nb];
        let mut up = vec![0.0; nb * nb];
        let v = at(i);
        let m = v[n + 1];
        // f times d(Y, h)/du of node w, into a block
        let convect = |block: &mut [f64], w: &[f64], f: f64| {
            for k in 0..n {
                block[k * nb + k] += f;
                block[n * nb + k] +=
                    f * R_GAS * w[n] * self.mech.species[k].h_rt(w[n]) / self.mech.species[k].w / self.hs;
            }
            block[n * nb + n] += f * self.mech.cp_mass(w[n], &w[..n]) / self.hs;
        };
        let h = |w: &[f64]| self.mech.h_mass(w[n], &w[..n]);
        if i == nn - 1 {
            for k in 0..n {
                di[k * nb + k] = 1.0;
                lo[k * nb + k] = -1.0;
            }
            di[n * nb + n] = 1.0 / self.dt;
            lo[n * nb + n] = -1.0 / self.dt;
        } else {
            let b = at(i + 1);
            self.face_jacobian(v, b, x[i + 1] - x[i], 1.0, &mut di, &mut up);
            convect(&mut up, b, 0.5 * m);
            if i == 0 {
                convect(&mut di, v, 0.5 * m);
                for k in 0..n {
                    di[k * nb + n + 1] = 0.5 * (v[k] + b[k]) - self.fresh.y[k];
                }
                di[n * nb + n + 1] = (0.5 * (h(v) + h(b)) - self.h_u) / self.hs;
            } else {
                let a = at(i - 1);
                self.face_jacobian(a, v, x[i] - x[i - 1], -1.0, &mut lo, &mut di);
                convect(&mut lo, a, -0.5 * m);
                for k in 0..n {
                    di[k * nb + n + 1] = 0.5 * (b[k] - a[k]);
                }
                di[n * nb + n + 1] = 0.5 * (h(b) - h(a)) / self.hs;
                let dx = 0.5 * (x[i + 1] - x[i - 1]);
                if let Some((o, idt)) = old {
                    convect(&mut di, v, self.rho(&o[i * nb..(i + 1) * nb]) * dx * idt);
                }
                let (mut s0, mut s1) = (vec![0.0; n], vec![0.0; n]);
                self.source(v, &mut s0);
                let mut w = v.to_vec();
                for l in 0..=n {
                    let d = if l < n {
                        1e-7 * v[l].abs().max(1e-6)
                    } else {
                        1e-7 * v[n]
                    };
                    w[l] = v[l] + d;
                    self.source(&w, &mut s1);
                    w[l] = v[l];
                    for k in 0..n {
                        di[k * nb + l] -= (s1[k] - s0[k]) / d * dx;
                    }
                }
            }
        }
        let q = self.bath * nb;
        for block in [&mut lo, &mut di, &mut up] {
            block[q..q + nb].iter_mut().for_each(|v| *v = 0.0);
        }
        di[q..q + n].iter_mut().for_each(|v| *v = 1.0);
        let q = (n + 1) * nb;
        match i.cmp(&anchor) {
            std::cmp::Ordering::Less => (di[q + n + 1], up[q + n + 1]) = (1.0, -1.0),
            std::cmp::Ordering::Equal => di[q + n] = 1.0 / self.dt,
            std::cmp::Ordering::Greater => (di[q + n + 1], lo[q + n + 1]) = (1.0, -1.0),
        }
        [lo, di, up]
    }

    fn factorise(&self, x: &[f64], anchor: usize, u: &[f64], old: Old) -> Option<Factors> {
        let nn = x.len();
        // the blocks are independent of each other, so the number of threads changes no bit
        let nt = if self.n < 10 {
            1
        } else {
            std::thread::available_parallelism().map_or(1, |v| v.get().min(8))
        };
        let blocks = std::thread::scope(|s| {
            let jobs: Vec<_> = (0..nt)
                .map(|t| {
                    let r = nn * t / nt..nn * (t + 1) / nt;
                    s.spawn(move || r.map(|i| self.blocks(x, anchor, u, old, i)).collect::<Vec<_>>())
                })
                .collect();
            jobs.into_iter().map(|j| j.join().ok()).collect::<Option<Vec<_>>>()
        })?;
        Factors::new(self.n + 2, blocks.into_iter().flatten().collect())
    }

    /// Damped Newton. Steady (`old` empty): until the residual is below `tol`; a step in time: until the step is small.
    fn newton(&self, x: &[f64], anchor: usize, u: &mut Vec<f64>, old: Old, tol: f64, iters: usize) -> Option<f64> {
        let (n, nb) = (self.n, self.n + 2);
        let mut scale = vec![1e-7_f64; nb];
        for v in u.chunks(nb) {
            for k in 0..n {
                scale[k] = scale[k].max(v[k]);
            }
        }
        scale[n] = self.dt;
        scale[n + 1] = u[n + 1];
        let size = |d: &[f64]| {
            d.chunks(nb)
                .flat_map(|v| v.iter().zip(&scale))
                .map(|(v, s)| (v / s).abs())
                .fold(0.0, |a: f64, b| if b.is_nan() { f64::INFINITY } else { a.max(b) })
        };
        let share = |r: &[f64], u: &[f64]| r.iter().fold(0.0_f64, |a, b| a.max(b.abs())) / u[n + 1].min(1.0);
        let steady = old.is_none();
        let mut r = self.residual(x, anchor, u, old);
        let mut fac = self.factorise(x, anchor, u, old)?;
        let mut fresh = true;
        let mut best = f64::INFINITY;
        let mut d = fac.step(&r);
        for _ in 0..iters {
            let dn = size(&d);
            if !dn.is_finite() {
                return None;
            }
            if steady {
                let rn = share(&r, u);
                if dn < 1e-6 && (rn <= tol || (rn <= 100.0 * tol && rn >= 0.5 * best)) {
                    return Some(rn);
                }
                best = best.min(rn);
            } else if dn < 1e-4 {
                u.iter_mut().zip(&d).for_each(|(a, b)| *a += b);
                return Some(dn);
            }
            // the longest step that keeps the state physical
            let mut lam: f64 = 1.0;
            for (v, s) in u.chunks(nb).zip(d.chunks(nb)) {
                for k in 0..nb {
                    let low = match k {
                        k if k < n => v[k].min(0.0) - 1e-3 * scale[k],
                        k if k == n => 0.7 * v[n],
                        _ => 0.3 * v[k],
                    };
                    let high = match k {
                        k if k < n => 1.05,
                        k if k == n => v[n] + 0.3 * self.dt,
                        _ => 3.0 * v[k],
                    };
                    if v[k] + lam * s[k] < low {
                        lam = (low - v[k]) / s[k];
                    }
                    if v[k] + lam * s[k] > high {
                        lam = (high - v[k]) / s[k];
                    }
                }
            }
            let mut accepted = false;
            while lam > 1e-3 {
                let ut: Vec<f64> = u.iter().zip(&d).map(|(a, b)| a + lam * b).collect();
                let rt = self.residual(x, anchor, &ut, old);
                let dt = fac.step(&rt);
                let nt = size(&dt);
                if nt < dn || (nt < 1e-9 && dn < 1e-6) {
                    *u = ut;
                    r = rt;
                    // keep the matrix while the steps shrink fast
                    fresh = false;
                    if nt > 0.2 * dn || lam < 1.0 {
                        fac = self.factorise(x, anchor, u, old)?;
                        fresh = true;
                        d = fac.step(&r);
                    } else {
                        d = dt;
                    }
                    accepted = true;
                    break;
                }
                if !fresh {
                    break;
                }
                lam *= 0.5;
            }
            if !accepted {
                if fresh {
                    return None;
                }
                fac = self.factorise(x, anchor, u, old)?;
                fresh = true;
                d = fac.step(&r);
            }
        }
        None
    }
}

/// Solve on the grid of `guess` without changing it. The guess gives the profiles, the anchor and the held temperature.
pub fn solve_on(mech: &Mechanism, model: &Model, guess: &Flame, opts: &FlameOptions) -> Result<Flame, FlameError> {
    let nn = guess.x.len();
    if nn < 5 || guess.anchor == 0 || guess.anchor + 1 >= nn {
        return Err(FlameError(format!(
            "flame grid: {nn} nodes with the anchor at {}",
            guess.anchor
        )));
    }
    let pr = Problem::new(mech, model, &guess.fresh, guess.t_burnt(), guess.t[guess.anchor]);
    let (n, nb, x, j) = (pr.n, pr.n + 2, &guess.x, guess.anchor);
    let mut u = guess.state();
    let mut steps = 0;
    let done = |u: Vec<f64>, residual: f64, steps: usize| {
        let mut f = guess.clone();
        for i in 0..nn {
            f.y[i].copy_from_slice(&u[i * nb..i * nb + n]);
            f.t[i] = u[i * nb + n];
            f.m[i] = u[i * nb + n + 1];
        }
        f.residual = residual;
        f.time_steps += steps;
        f
    };
    let mut v = u.clone();
    if let Some(r) = pr.newton(x, j, &mut v, None, opts.tol, 60) {
        return Ok(done(v, r, 0));
    }
    let mut dt = 1e-6;
    let mut good = 0;
    while steps < opts.max_steps {
        steps += 1;
        let mut v = u.clone();
        if pr.newton(x, j, &mut v, Some((&u, 1.0 / dt)), opts.tol, 12).is_none() {
            dt *= 0.25;
            if dt < 1e-13 {
                return Err(FlameError("flame: the steps in time became too small".into()));
            }
            continue;
        }
        u = v;
        good += 1;
        dt *= 1.7;
        if u[n + 1] < 1e-4 * guess.rho_u {
            return Err(FlameError(
                "flame: the speed went to zero, the mixture does not carry a flame".into(),
            ));
        }
        if good % 10 == 0 {
            let mut v = u.clone();
            if let Some(r) = pr.newton(x, j, &mut v, None, opts.tol, 60) {
                return Ok(done(v, r, steps));
            }
        }
    }
    Err(FlameError(format!(
        "flame: not converged after {steps} steps in time on {nn} nodes"
    )))
}

/// Temperature and mass fractions of the burnt gas, density of the fresh gas, and conductivity over heat capacity half way in
/// temperature.
fn ends(mech: &Mechanism, model: &Model, fresh: &Fresh) -> Result<(f64, Vec<f64>, f64, f64), FlameError> {
    if !(fresh.p > 0.0 && fresh.t > 0.0) || fresh.y.len() != mech.species.len() {
        return Err(FlameError(
            "flame: pressure and temperature must be positive, with one mass fraction for each species".into(),
        ));
    }
    let eq = equilibrium(mech, &mech.y_to_x(&fresh.y), fresh.t, fresh.p, Constraint::HP)
        .map_err(|e| FlameError(format!("flame: burnt state: {e}")))?;
    let rise = eq.t - fresh.t;
    if !(rise > 200.0) {
        return Err(FlameError(format!(
            "flame: the mixture does not burn: at equilibrium it is only {rise:.1} K warmer"
        )));
    }
    let rho_u = fresh.p * mech.mean_w(&fresh.y) / (R_GAS * fresh.t);
    let tm = 0.5 * (fresh.t + eq.t);
    let alpha = match model {
        Model::Constant(g) => *g,
        Model::Mixture(tr) => {
            tr.mixture(tm, fresh.p, &mech.y_to_x(&fresh.y), &mut vec![0.0; fresh.y.len()]) / mech.cp_mass(tm, &fresh.y)
        }
    };
    Ok((eq.t, eq.y, rho_u, alpha))
}

/// Rough speed of the flame from the heat release and the conductivity of the mixture, m/s (ADR 1776): the mass flux
/// `sqrt(2 (lambda/cp) * integral of w dc)` of a thin reaction zone (Zeldovich and Frank-Kamenetskii), where `w(c)` is the rate of heat
/// release over the heat of the whole reaction in a mixture of fresh gas and the share `c` of burnt gas at the same enthalpy.
pub fn rough_speed(mech: &Mechanism, model: &Model, fresh: &Fresh) -> Result<f64, FlameError> {
    const N: usize = 100;
    let (t_b, y_b, rho_u, alpha) = ends(mech, model, fresh)?;
    let h = mech.h_mass(fresh.t, &fresh.y);
    let heat = mech.h_mass(t_b, &y_b) - mech.h_mass(fresh.t, &y_b);
    let mut wdot = vec![0.0; fresh.y.len()];
    let mut sum = 0.0;
    for i in 0..N {
        let c = (i as f64 + 0.5) / N as f64;
        let y: Vec<f64> = fresh.y.iter().zip(&y_b).map(|(a, b)| a + c * (b - a)).collect();
        let mut t = fresh.t + c * (t_b - fresh.t);
        for _ in 0..20 {
            t += (h - mech.h_mass(t, &y)) / mech.cp_mass(t, &y);
        }
        let rho = fresh.p * mech.mean_w(&y) / (R_GAS * t);
        let conc: Vec<f64> = y.iter().zip(&mech.species).map(|(y, s)| rho * y / s.w).collect();
        mech.production_rates(t, &conc, &mut wdot);
        let q: f64 = wdot
            .iter()
            .zip(&mech.species)
            .map(|(w, s)| -w * R_GAS * t * s.h_rt(t))
            .sum();
        sum += q.max(0.0) / heat / N as f64;
    }
    Ok((2.0 * alpha * sum).sqrt() / rho_u)
}

/// A first speed for the search, from the mixture alone, m/s: six times [`rough_speed`]. A first grid that is too narrow for the flame
/// costs little and one that is too wide costs minutes, so it is on the high side (ADR 1776, addendum 1).
pub fn estimated_speed(mech: &Mechanism, model: &Model, fresh: &Fresh) -> Result<f64, FlameError> {
    let v = 6.0 * rough_speed(mech, model, fresh)?;
    if v.is_finite() && v > 0.0 {
        Ok(v)
    } else {
        Err(FlameError(format!(
            "flame: the estimate of the first speed gives {v} m/s"
        )))
    }
}

/// First profile: from the fresh gas to its equilibrium over the thickness that belongs to `opts.speed_guess`.
pub fn first_guess(mech: &Mechanism, model: &Model, fresh: &Fresh, opts: &FlameOptions) -> Result<Flame, FlameError> {
    if !(opts.speed_guess > 0.0) {
        return Err(FlameError("flame: the speed guess must be positive".into()));
    }
    let (t_b, y_b, rho_u, alpha) = ends(mech, model, fresh)?;
    let rise = t_b - fresh.t;
    let m = rho_u * opts.speed_guess;
    let width = 4.0 * alpha / m;
    // finest in the middle, stretched outwards to -5 and +20 widths
    let mut x: Vec<f64> = (-16..=24).map(|i| i as f64 / 8.0).collect();
    let (mut a, mut b) = (0.125, 0.125);
    while x[0] > -5.0 {
        a *= 1.3;
        x.insert(0, x[0] - a);
    }
    while x[x.len() - 1] < 20.0 {
        b *= 1.3;
        x.push(x[x.len() - 1] + b);
    }
    const HELD: f64 = 0.2;
    let shift = 0.25 * (1.0 / HELD - 1.0_f64).ln();
    let s: Vec<f64> = x.iter().map(|x| 1.0 / (1.0 + (-4.0 * (x - shift)).exp())).collect();
    Ok(Flame {
        fresh: fresh.clone(),
        anchor: x.iter().position(|x| *x == 0.0).unwrap_or(1),
        t: s.iter().map(|s| fresh.t + s * rise).collect(),
        y: s.iter()
            .map(|s| fresh.y.iter().zip(&y_b).map(|(a, b)| a + s * (b - a)).collect())
            .collect(),
        m: vec![m; x.len()],
        x: x.iter().map(|x| x * width).collect(),
        rho_u,
        residual: f64::INFINITY,
        time_steps: 0,
    })
}

/// The flame of the fresh gas, on a grid refined until it meets the options. If no flame is found from `opts.speed_guess`,
/// 4, 16, 1/4 and 1/16 times the guess are tried (ADR 1689, addendum 4) and then [`estimated_speed`] (ADR 1776); if all fail, the
/// error is that of the first.
pub fn solve(mech: &Mechanism, model: &Model, fresh: &Fresh, opts: &FlameOptions) -> Result<Flame, FlameError> {
    from_multiples(mech, model, fresh, opts).or_else(|e| {
        let estimate = || {
            let speed_guess = estimated_speed(mech, model, fresh).ok()?;
            let o = FlameOptions { speed_guess, ..*opts };
            refined(mech, model, &first_guess(mech, model, fresh, &o).ok()?, opts).ok()
        };
        estimate().ok_or(e)
    })
}

/// The search from `opts.speed_guess`, then from its multiples.
fn from_multiples(mech: &Mechanism, model: &Model, fresh: &Fresh, opts: &FlameOptions) -> Result<Flame, FlameError> {
    let start = first_guess(mech, model, fresh, opts)?;
    refined(mech, model, &start, opts).or_else(|e| {
        let again = |k: f64| {
            let mut o = *opts;
            o.speed_guess *= k;
            refined(mech, model, &first_guess(mech, model, fresh, &o).ok()?, opts).ok()
        };
        [4.0, 16.0, 0.25, 0.0625].into_iter().find_map(again).ok_or(e)
    })
}

/// Solve from the profile `start` and refine the grid until it meets the options.
fn refined(mech: &Mechanism, model: &Model, start: &Flame, opts: &FlameOptions) -> Result<Flame, FlameError> {
    let mut f = solve_on(mech, model, start, opts)?;
    loop {
        // the domain reaches 3 thicknesses into the fresh and 12 into the burnt gas, else it is stretched about the anchor
        let d = f.thickness();
        let need = (3.0 * d / -f.x[0]).max(12.0 * d / f.x[f.x.len() - 1]);
        if need > 1.0 {
            f.x.iter_mut().for_each(|x| *x *= 1.5 * need);
            f = solve_on(mech, model, &f, opts)?;
            continue;
        }
        let marks = f.marks(opts);
        if !marks.contains(&true) {
            return Ok(f);
        }
        let g = f.split(&marks);
        if g.x.len() > opts.max_nodes {
            return Err(FlameError(format!(
                "flame: the grid needs {} nodes, more than max_nodes = {}",
                g.x.len(),
                opts.max_nodes
            )));
        }
        f = solve_on(mech, model, &g, opts)?;
    }
}

/// The same flame with every interval halved, for the error of the grid.
pub fn halved(mech: &Mechanism, model: &Model, flame: &Flame, opts: &FlameOptions) -> Result<Flame, FlameError> {
    solve_on(mech, model, &flame.split(&vec![true; flame.x.len() - 1]), opts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reactors::{BatchKind, Energy};
    use crate::sparse::SparseBatch;
    use std::time::Instant;

    /// ADR 1785, S10: where the time of one factorisation of a flame goes.
    #[test]
    #[ignore = "a measurement with GRI-Mech 3.0; ADR 1785 says how it is run"]
    fn s10_time_of_one_node_of_a_flame() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../validation-data/data/gri-mech-30");
        let read = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap();
        let (kin, thermo) = (read("berkeley-grimech30.dat"), read("berkeley-thermo30.dat"));
        let mech = Mechanism::from_chemkin(&kin, Some(&thermo)).unwrap();
        let model =
            Model::Mixture(crate::transport::Transport::from_text(&mech, &read("berkeley-transport.dat")).unwrap());
        let mut x = vec![0.0; mech.species.len()];
        for (n, v) in [("CH4", 1.0), ("O2", 2.0), ("N2", 7.52)] {
            x[mech.species_index(n).unwrap()] = v;
        }
        let fresh = Fresh {
            p: 101325.0,
            t: 300.0,
            y: mech.x_to_y(&x),
        };
        let f = solve(&mech, &model, &fresh, &FlameOptions::default()).unwrap();
        let pr = Problem::new(&mech, &model, &f.fresh, f.t_burnt(), f.t[f.anchor]);
        let (u, nn) = (f.state(), f.x.len());
        let each = |s: Instant| 1e6 * s.elapsed().as_secs_f64() / nn as f64;
        let s = Instant::now();
        let blocks: Vec<_> = (0..nn).map(|i| pr.blocks(&f.x, f.anchor, &u, None, i)).collect();
        let all = each(s);
        let s = Instant::now();
        let mut src = vec![0.0; pr.n];
        for v in u.chunks(pr.n + 2) {
            (0..=pr.n).for_each(|_| pr.source(v, &mut src));
        }
        let differences = each(s);
        let s = Instant::now();
        assert!(Factors::new(pr.n + 2, blocks).is_some());
        let elimination = each(s);
        let mut chem = SparseBatch::new(&mech, BatchKind::ConstantPressure, Energy::Adiabatic, f.fresh.p);
        let states: Vec<Vec<f64>> = (0..nn)
            .map(|i| std::iter::once(f.t[i]).chain(f.y[i].clone()).collect())
            .collect();
        let s = Instant::now();
        let sum: f64 = states.iter().map(|y| chem.derivatives_full(y)[0]).sum();
        let laws = each(s);
        println!(
            "S10 {nn} nodes, microseconds for one node: blocks {all:.0}, of it the source by differences {differences:.0}; \
             elimination {elimination:.0}; source derivatives from the rate laws {laws:.0} ({sum:e})"
        );
    }
}
