//! Linear algebra for the chemistry of large mechanisms (F-1730, ADR 1785): derivatives of the batch reactor from the rate laws,
//! the three stages of the integrator split into one real and one complex system, and sparse factors with a fixed order.
//!
//! Unknowns: the state `[T, Y_1 .. Y_n]` and the amount `s = sum(Y_k / W_k)`. With `s` a third body couples a reaction only to the
//! species whose efficiency is not one; `T` and `s` have full rows and columns and are eliminated last.

use crate::mech::{Kind, Mechanism, Slopes, R_GAS};
use crate::ode::{radau_a, Linear, Options};
use crate::reactors::{batch_rhs, BatchKind, Energy};
use std::collections::BTreeSet;
use std::ops::{Add, Mul, Sub};

/// Complex number.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Cplx {
    re: f64,
    im: f64,
}

impl Add for Cplx {
    type Output = Cplx;
    fn add(self, o: Cplx) -> Cplx {
        cplx(self.re + o.re, self.im + o.im)
    }
}

impl Sub for Cplx {
    type Output = Cplx;
    fn sub(self, o: Cplx) -> Cplx {
        cplx(self.re - o.re, self.im - o.im)
    }
}

impl Mul for Cplx {
    type Output = Cplx;
    fn mul(self, o: Cplx) -> Cplx {
        cplx(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
}

fn cplx(re: f64, im: f64) -> Cplx {
    Cplx { re, im }
}

/// What the factorisation needs of a number.
trait Number: Copy + Default + Sub<Output = Self> + Mul<Output = Self> + Add<Output = Self> {
    fn real(v: f64) -> Self;
    /// `None` for zero and for values that are not finite.
    fn inverse(self) -> Option<Self>;
}

impl Number for f64 {
    fn real(v: f64) -> f64 {
        v
    }
    fn inverse(self) -> Option<f64> {
        let r = 1.0 / self;
        (r.is_finite() && self.is_finite()).then_some(r)
    }
}

impl Number for Cplx {
    fn real(v: f64) -> Cplx {
        cplx(v, 0.0)
    }
    fn inverse(self) -> Option<Cplx> {
        let d = self.re * self.re + self.im * self.im;
        let r = cplx(self.re / d, -self.im / d);
        (r.re.is_finite() && r.im.is_finite() && d.is_finite()).then_some(r)
    }
}

/// Pattern of the factors, by rows in the order of elimination.
#[derive(Debug, Clone)]
struct Pattern {
    /// Row of each unknown.
    place: Vec<usize>,
    start: Vec<usize>,
    cols: Vec<usize>,
    /// Entry of the diagonal in each row.
    diag: Vec<usize>,
}

impl Pattern {
    /// Minimum degree on the symmetric graph `links`; the unknowns `last` have full rows and columns and are eliminated last.
    fn new(mut links: Vec<BTreeSet<usize>>, last: [usize; 2]) -> Pattern {
        let n = links.len();
        let mut place = vec![usize::MAX; n];
        let mut upper: Vec<Vec<usize>> = Vec::with_capacity(n);
        let mut left: Vec<usize> = (0..n).filter(|v| !last.contains(v)).collect();
        while let Some(i) = (0..left.len()).min_by_key(|&i| (links[left[i]].len(), left[i])) {
            let v = left.swap_remove(i);
            place[v] = upper.len();
            let near = std::mem::take(&mut links[v]);
            for &a in &near {
                links[a].extend(&near);
                links[a].remove(&a);
                links[a].remove(&v);
            }
            upper.push(near.into_iter().chain(last).collect());
        }
        for (i, &v) in last.iter().enumerate() {
            place[v] = upper.len();
            upper.push(last[i + 1..].to_vec());
        }
        let mut rows: Vec<Vec<usize>> = (0..n).map(|i| vec![i]).collect();
        for (i, u) in upper.iter().enumerate() {
            for &v in u {
                rows[i].push(place[v]);
                rows[place[v]].push(i);
            }
        }
        let (mut start, mut cols, mut diag) = (vec![0], Vec::new(), Vec::new());
        for (i, r) in rows.iter_mut().enumerate() {
            r.sort_unstable();
            diag.push(cols.len() + r.partition_point(|c| *c < i));
            cols.extend_from_slice(r);
            start.push(cols.len());
        }
        Pattern {
            place,
            start,
            cols,
            diag,
        }
    }

    /// Entry of row `i` and column `j` (unknowns). Every pair asked for is in the pattern.
    fn entry(&self, i: usize, j: usize) -> usize {
        let (r, c) = (self.place[i], self.place[j]);
        let row = &self.cols[self.start[r]..self.start[r + 1]];
        self.start[r]
            + row
                .binary_search(&c)
                .expect("an entry outside the pattern of the factors")
    }

    /// Factors of the values `a`, in place, without pivoting; the diagonal holds its inverse. `false` if a pivot fails.
    fn factor<N: Number>(&self, a: &mut [N]) -> bool {
        let mut w = vec![N::default(); self.diag.len()];
        for i in 0..self.diag.len() {
            let row = self.start[i]..self.start[i + 1];
            for p in row.clone() {
                w[self.cols[p]] = a[p];
            }
            for p in row.start..self.diag[i] {
                let k = self.cols[p];
                let m = w[k] * a[self.diag[k]];
                w[k] = m;
                let u = self.diag[k] + 1..self.start[k + 1];
                for (c, v) in self.cols[u.clone()].iter().zip(&a[u]) {
                    w[*c] = w[*c] - m * *v;
                }
            }
            for p in row {
                a[p] = w[self.cols[p]];
            }
            match a[self.diag[i]].inverse() {
                Some(r) => a[self.diag[i]] = r,
                None => return false,
            }
        }
        true
    }

    /// Solve with the factors, `b` in the order of the rows.
    fn solve<N: Number>(&self, a: &[N], b: &mut [N]) {
        let n = self.diag.len();
        for i in 0..n {
            let l = self.start[i]..self.diag[i];
            b[i] = self.cols[l.clone()]
                .iter()
                .zip(&a[l])
                .fold(b[i], |s, (c, v)| s - *v * b[*c]);
        }
        for i in (0..n).rev() {
            let u = self.diag[i] + 1..self.start[i + 1];
            let s = self.cols[u.clone()]
                .iter()
                .zip(&a[u])
                .fold(b[i], |s, (c, v)| s - *v * b[*c]);
            b[i] = s * a[self.diag[i]];
        }
    }
}

/// Eigenvalue of the inverse coefficient matrix with its right and left vectors, `left . right = 1`.
#[derive(Debug, Clone, Copy)]
struct Mode {
    value: Cplx,
    right: [Cplx; 3],
    left: [Cplx; 3],
}

/// The real mode and one of the complex pair.
fn modes(real: f64) -> [Mode; 2] {
    let a = radau_a();
    let cof = |i: usize, j: usize| {
        let (r, s, c, d) = ((i + 1) % 3, (i + 2) % 3, (j + 1) % 3, (j + 2) % 3);
        a[r][c] * a[s][d] - a[r][d] * a[s][c]
    };
    let det: f64 = (0..3).map(|j| a[0][j] * cof(0, j)).sum();
    let inv = |i: usize, j: usize| cof(j, i) / det;
    // sum and product of the eigenvalues are the trace and the determinant
    let half = 0.5 * (inv(0, 0) + inv(1, 1) + inv(2, 2) - real);
    let pair = cplx(half, (1.0 / (det * real) - half * half).sqrt());
    [cplx(real, 0.0), pair].map(|value| {
        let m = |i: usize, j: usize| cplx(inv(i, j), 0.0) - if i == j { value } else { Cplx::default() };
        // a vector normal to two rows is normal to the third; the largest of the three choices
        let null = |m: &dyn Fn(usize, usize) -> Cplx| -> [Cplx; 3] {
            let size = |v: &[Cplx; 3]| v.iter().map(|c| c.re * c.re + c.im * c.im).sum::<f64>();
            [(0, 1), (0, 2), (1, 2)]
                .map(|(r, s)| [(1, 2), (2, 0), (0, 1)].map(|(c, d)| m(r, c) * m(s, d) - m(r, d) * m(s, c)))
                .into_iter()
                .max_by(|x, y| size(x).total_cmp(&size(y)))
                .unwrap_or_default()
        };
        let (right, left) = (null(&m), null(&|i, j| m(j, i)));
        let dot = left.iter().zip(&right).fold(Cplx::default(), |s, (l, r)| s + *l * *r);
        let scale = dot.inverse().unwrap_or_default();
        Mode {
            value,
            right,
            left: left.map(|l| l * scale),
        }
    })
}

/// The derivative of a rate of progress to the concentration of a species.
#[derive(Debug, Clone, Copy)]
enum Part {
    /// Through this factor of the forward or the reverse product of concentrations; a species may be listed twice.
    Forward(usize),
    Reverse(usize),
    /// Through the third body, with this weight.
    Body(f64),
}

struct ReactionPart {
    /// Net amounts of the species that the reaction changes.
    net: Vec<(usize, f64)>,
    depends: Vec<(usize, Part)>,
    /// The third body holds the total concentration.
    total: bool,
}

/// The linear systems of a batch reactor with sparse factors.
pub struct SparseBatch<'a> {
    mech: &'a Mechanism,
    kind: BatchKind,
    energy: Energy,
    /// Pressure or density, as in [`batch_rhs`].
    param: f64,
    parts: Vec<ReactionPart>,
    /// Places in `domega` that the reactions add to, in the order of evaluation.
    target: Vec<usize>,
    /// Species changed, species it depends on, entry in the factors; one for each value of `domega`.
    pairs: Vec<(usize, usize, usize)>,
    domega: Vec<f64>,
    /// Derivative of the production to the total concentration.
    dtotal: Vec<f64>,
    pattern: Pattern,
    /// Entries of the factors in the full column of `T`, the full column of `s`, the row of `T` and the row of `s`.
    border: [Vec<usize>; 4],
    /// `-J` with the row of `s`; the shift goes on the diagonal.
    base: Vec<f64>,
    modes: [Mode; 2],
    real: Vec<f64>,
    complex: Vec<Cplx>,
    step: f64,
    error_step: f64,
    /// Real factors of a step that differs from `step`.
    other: Option<Vec<f64>>,
}

impl<'a> SparseBatch<'a> {
    /// `param` is the pressure (constant pressure) or the density (constant volume), as in [`batch_rhs`].
    pub fn new(mech: &'a Mechanism, kind: BatchKind, energy: Energy, param: f64) -> SparseBatch<'a> {
        let ns = mech.species.len();
        let mut parts = Vec::new();
        for r in &mech.reactions {
            let mut net: Vec<(usize, f64)> = Vec::new();
            let signed = r
                .reactants
                .iter()
                .map(|&(k, nu)| (k, -nu))
                .chain(r.products.iter().copied());
            for (k, nu) in signed {
                match net.iter_mut().find(|(i, _)| *i == k) {
                    Some(e) => e.1 += nu,
                    None => net.push((k, nu)),
                }
            }
            net.retain(|(_, nu)| *nu != 0.0);
            let forward = if r.orders.is_empty() { &r.reactants } else { &r.orders };
            let mut depends: Vec<_> = forward
                .iter()
                .enumerate()
                .map(|(i, e)| (e.0, Part::Forward(i)))
                .collect();
            if r.reversible {
                depends.extend(r.products.iter().enumerate().map(|(i, e)| (e.0, Part::Reverse(i))));
            }
            let body = r.kind != Kind::Elementary;
            match r.collider {
                Some(k) if body => depends.push((k, Part::Body(1.0))),
                None if body => {
                    let special = r.eff.iter().enumerate().filter(|(_, e)| **e != 1.0);
                    depends.extend(special.map(|(k, e)| (k, Part::Body(e - 1.0))));
                }
                _ => {}
            }
            parts.push(ReactionPart {
                net,
                depends,
                total: body && r.collider.is_none(),
            });
        }
        let mut columns = vec![BTreeSet::new(); ns];
        for p in &parts {
            for (i, _) in &p.net {
                columns[*i].extend(p.depends.iter().map(|d| d.0));
            }
        }
        let mut links = vec![BTreeSet::new(); ns + 2];
        for (i, c) in columns.iter().enumerate() {
            for &j in c.iter().filter(|j| **j != i) {
                links[1 + i].insert(1 + j);
                links[1 + j].insert(1 + i);
            }
        }
        let pattern = Pattern::new(links, [0, ns + 1]);
        let mut first = vec![0];
        let mut pairs = Vec::new();
        for (i, c) in columns.iter().enumerate() {
            pairs.extend(c.iter().map(|&j| (i, j, pattern.entry(1 + i, 1 + j))));
            first.push(pairs.len());
        }
        let mut target = Vec::new();
        for p in &parts {
            for (j, _) in &p.depends {
                for (i, _) in &p.net {
                    let row = &pairs[first[*i]..first[*i + 1]];
                    target.push(first[*i] + row.partition_point(|e| e.1 < *j));
                }
            }
        }
        let all = |f: &dyn Fn(usize) -> (usize, usize)| -> Vec<usize> {
            (0..ns + 2).map(|v| pattern.entry(f(v).0, f(v).1)).collect()
        };
        let border = [
            all(&|v| (v, 0)),
            all(&|v| (v, ns + 1)),
            all(&|v| (0, v)),
            all(&|v| (ns + 1, v)),
        ];
        SparseBatch {
            mech,
            kind,
            energy,
            param,
            domega: vec![0.0; pairs.len()],
            dtotal: vec![0.0; ns],
            base: vec![0.0; pattern.cols.len()],
            parts,
            target,
            pairs,
            pattern,
            border,
            modes: modes(crate::ode::radau_u1(&radau_a())),
            real: Vec::new(),
            complex: Vec::new(),
            step: 0.0,
            error_step: 0.0,
            other: None,
        }
    }

    /// Number of entries of the factors.
    pub fn entries(&self) -> usize {
        self.pattern.cols.len()
    }

    /// Derivatives of the production rates to the concentrations and to the total concentration.
    fn production(&mut self, t: f64, c: &[f64]) {
        self.domega.fill(0.0);
        self.dtotal.fill(0.0);
        let at = self.mech.at(t, c);
        let mut target = self.target.iter();
        for (r, part) in self.mech.reactions.iter().zip(&self.parts) {
            let mut s = Slopes::default();
            let (kf, kr) = self.mech.constants(r, &at, c, Some(&mut s));
            // the product of concentrations without one of its factors, times the derivative of that factor
            let slope = |list: &[(usize, f64)], one: usize| -> f64 {
                list.iter().enumerate().fold(1.0, |p, (at, &(i, nu))| {
                    let v = c[i].max(0.0);
                    p * match (at == one, nu == 1.0) {
                        (true, true) => 1.0,
                        (true, false) => nu * v.powf(nu - 1.0),
                        (false, true) => v,
                        (false, false) => v.powf(nu),
                    }
                })
            };
            let product = |list: &[(usize, f64)]| list.iter().map(|&(i, nu)| c[i].max(0.0).powf(nu)).product::<f64>();
            let forward = if r.orders.is_empty() { &r.reactants } else { &r.orders };
            let reverse = if r.reversible { product(&r.products) } else { 0.0 };
            let (pf, pr) = (product(forward), reverse);
            let body = s.kf_body * pf - s.kr_body * pr;
            for &(_, how) in &part.depends {
                let d = match how {
                    Part::Forward(i) => kf * slope(forward, i),
                    Part::Reverse(i) => -kr * slope(&r.products, i),
                    Part::Body(e) => body * e,
                };
                let d = if d.is_finite() { d } else { 0.0 };
                for (&(_, nu), &p) in part.net.iter().zip(target.by_ref()) {
                    self.domega[p] += nu * d;
                }
            }
            let whole = if part.total { body } else { 0.0 } + s.kf_total * pf - s.kr_total * pr;
            if whole != 0.0 && whole.is_finite() {
                for &(i, nu) in &part.net {
                    self.dtotal[i] += nu * whole;
                }
            }
        }
    }

    /// Fill `base` for the state `y` with the derivative `f`.
    fn linearise(&mut self, y: &[f64], f: &[f64]) {
        let (mech, ns) = (self.mech, self.mech.species.len());
        let sp = &mech.species;
        let t = y[0];
        let yk: Vec<f64> = y[1..].iter().map(|v| v.max(0.0)).collect();
        let s: f64 = yk.iter().zip(sp).map(|(y, k)| y / k.w).sum();
        // density, its relative change with s, and the change of the total concentration with s
        let (rho, dlnrho, dtotal) = match self.kind {
            BatchKind::ConstantPressure => (self.param / (R_GAS * t * s), -1.0 / s, 0.0),
            BatchKind::ConstantVolume => (self.param, 0.0, self.param),
        };
        let c: Vec<f64> = yk.iter().zip(sp).map(|(y, k)| rho * y / k.w).collect();
        self.production(t, &c);
        let mut u = y.to_vec();
        let dt = 1e-7 * t;
        u[0] += dt;
        let mut ft = vec![0.0; ns + 1];
        batch_rhs(mech, self.kind, self.energy, self.param, &u, &mut ft);
        self.base.fill(0.0);
        let [col_t, col_s, row_t, row_s] = &self.border;
        for i in 0..=ns {
            self.base[col_t[i]] -= (ft[i] - f[i]) / dt;
        }
        // production with s at fixed Y
        let mut ds: Vec<f64> = self.dtotal.iter().map(|d| d * dtotal).collect();
        for (&(i, j, e), &d) in self.pairs.iter().zip(&self.domega) {
            self.base[e] -= sp[i].w / sp[j].w * d;
            ds[i] += d * c[j] * dlnrho;
        }
        for i in 0..ns {
            self.base[col_s[1 + i]] -= sp[i].w / rho * ds[i] - f[1 + i] * dlnrho;
            self.base[row_s[1 + i]] = 1.0 / sp[i].w;
        }
        self.base[row_s[ns + 1]] = -1.0;
        if self.energy == Energy::Isothermal {
            return;
        }
        let volume = self.kind == BatchKind::ConstantVolume;
        let cx = if volume {
            mech.cv_mass(t, &yk)
        } else {
            mech.cp_mass(t, &yk)
        };
        let heat: Vec<f64> = sp
            .iter()
            .map(|k| (k.h_rt(t) - if volume { 1.0 } else { 0.0 }) * R_GAS * t / (rho * cx))
            .collect();
        for (&(i, j, _), &d) in self.pairs.iter().zip(&self.domega) {
            self.base[row_t[1 + j]] += heat[i] * d * rho / sp[j].w;
        }
        for j in 0..ns {
            self.base[row_t[1 + j]] += f[0] / cx * R_GAS * sp[j].cp_r(t) / sp[j].w;
        }
        let q: f64 = heat.iter().zip(&ds).map(|(h, d)| h * d).sum();
        // the heat capacity at constant volume is that at constant pressure less R s
        let capacity = if volume { f[0] * R_GAS / cx } else { 0.0 };
        self.base[row_t[ns + 1]] += q + f[0] * dlnrho - capacity;
    }

    /// The derivatives of [`batch_rhs`] at the state `y` as a full matrix by rows, for checks.
    pub fn derivatives_full(&mut self, y: &[f64]) -> Vec<f64> {
        let n = y.len();
        let mut f = vec![0.0; n];
        batch_rhs(self.mech, self.kind, self.energy, self.param, y, &mut f);
        self.linearise(y, &f);
        let mut j = vec![0.0; n * n];
        for (i, row) in j.chunks_mut(n).enumerate() {
            let r = self.pattern.place[i];
            let s = self.base[self.border[1][i]];
            for (k, v) in row.iter_mut().enumerate() {
                let cols = &self.pattern.cols[self.pattern.start[r]..self.pattern.start[r + 1]];
                if let Ok(p) = cols.binary_search(&self.pattern.place[k]) {
                    *v = -self.base[self.pattern.start[r] + p];
                }
                if k > 0 {
                    *v -= s / self.mech.species[k - 1].w;
                }
            }
        }
        j
    }

    /// Factors of `shift - J`.
    fn shifted<N: Number>(&self, shift: N) -> Option<Vec<N>> {
        let mut a: Vec<N> = self.base.iter().map(|v| N::real(*v)).collect();
        let s = self.mech.species.len() + 1;
        for v in 0..s {
            let d = self.pattern.diag[self.pattern.place[v]];
            a[d] = a[d] + shift;
        }
        self.pattern.factor(&mut a).then_some(a)
    }

    /// Solve `(shift - J) x = b` with the factors `a`, corrected once with the residual: without pivoting, and with the total
    /// concentration as an unknown of its own, the first solution can lose several digits (ADR 1785, addendum 1).
    fn solve_with<N: Number>(&self, a: &[N], shift: N, b: impl Fn(usize) -> N) -> Vec<N> {
        let pat = &self.pattern;
        let mut rest = vec![N::default(); pat.place.len()];
        for v in 0..rest.len() - 1 {
            rest[pat.place[v]] = b(v);
        }
        let mut x = rest.clone();
        pat.solve(a, &mut x);
        let total = pat.place[rest.len() - 1];
        for (i, r) in rest.iter_mut().enumerate() {
            for p in pat.start[i]..pat.start[i + 1] {
                *r = *r - N::real(self.base[p]) * x[pat.cols[p]];
            }
            if i != total {
                *r = *r - shift * x[i];
            }
        }
        pat.solve(a, &mut rest);
        x.iter().zip(&rest).map(|(x, d)| *x + *d).collect()
    }
}

impl Linear for SparseBatch<'_> {
    fn derivatives(
        &mut self,
        _rhs: &mut dyn FnMut(f64, &[f64], &mut [f64]),
        _t: f64,
        y: &mut [f64],
        f: &[f64],
        _opt: &Options,
    ) -> usize {
        self.linearise(y, f);
        1
    }

    fn factor(&mut self, h: f64) -> bool {
        self.step = h;
        self.other = None;
        let [r, c] = self.modes.map(|m| m.value * cplx(1.0 / h, 0.0));
        let (Some(real), Some(complex)) = (self.shifted(r.re), self.shifted(c)) else {
            return false;
        };
        (self.real, self.complex) = (real, complex);
        true
    }

    /// With the inverse coefficient matrix the system reads `(A^-1 / h - J) x = A^-1 g / h`; each mode is solved on its own.
    fn solve(&self, g: &mut [f64]) {
        let n = g.len() / 3;
        let [r, c] = self.modes;
        let project = |m: &Mode, i: usize| {
            let v = (0..3).fold(Cplx::default(), |s, k| s + m.left[k] * cplx(g[k * n + i], 0.0));
            v * m.value * cplx(1.0 / self.step, 0.0)
        };
        let shift = |m: &Mode| m.value * cplx(1.0 / self.step, 0.0);
        let x = self.solve_with(&self.real, shift(&r).re, |i| project(&r, i).re);
        let z = self.solve_with(&self.complex, shift(&c), |i| project(&c, i));
        for i in 0..n {
            let p = self.pattern.place[i];
            for k in 0..3 {
                g[k * n + i] = r.right[k].re * x[p] + 2.0 * (c.right[k] * z[p]).re;
            }
        }
    }

    fn factor_error(&mut self, h: f64) -> bool {
        self.other = None;
        self.error_step = h;
        if h != self.step {
            self.other = self.shifted(self.modes[0].value.re / h);
            return self.other.is_some();
        }
        true
    }

    fn solve_error(&self, b: &mut [f64]) {
        let shift = self.modes[0].value.re / self.error_step;
        let x = self.solve_with(self.other.as_ref().unwrap_or(&self.real), shift, |i| b[i]);
        for (i, b) in b.iter_mut().enumerate() {
            *b = x[self.pattern.place[i]];
        }
    }

    fn shorter_step_helps(&self) -> bool {
        true
    }
}
