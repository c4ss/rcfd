//! ADR 1124 (F-043): the k-omega SST and BSL models in a fully developed channel, solved a second time in one dimension from the
//! equations of the NASA Turbulence Modeling Resource pages (https://tmbwg.github.io/turbmodels/sst.html, sections SST and
//! SST-2003; https://tmbwg.github.io/turbmodels/bsl.html), without any function of `rcfd-turb` (the replica), and compared with
//! the finite-volume code.
//!
//! K0 the replica solves its own equations; K1s, K1b the code equals the replica on the Re_tau = 395 mesh of `channel_sst.rs`
//! with the wall values of the page (`SstWallMode::LowRe`); N1 the negative control of K1; K3a, K3b the replica alone at
//! Re_tau = 1e6 against the TMR CFL3D channel data vendored by ADR 0070; K4 printed only. The limits are those registered in
//! ADR 1124 before this code was written.

use rcfd_fv::bc::FixedValue;
use rcfd_fv::simple::{BodyForce, Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_2d_graded, Grading};
use rcfd_turb::sst::{SstVariant, SstWallMode};
use rcfd_turb::KOmegaSst;
use std::sync::{Arc, OnceLock};

const KM_TMR: &str = include_str!("../../../validation-data/reference/w33c_tmr_sst_channel_km_cfl3d.csv");

/// Constants of a model as the pages print them; index 0 is the inner set, 1 the outer.
#[derive(Clone, Copy)]
struct Model {
    beta_star: f64,
    a1: f64,
    sigma_k: [f64; 2],
    sigma_w: [f64; 2],
    beta: [f64; 2],
    gamma: [f64; 2],
    /// BSL: `nu_t = k/omega`.
    bsl: bool,
}

/// SST-2003 (sst.html: constants of the SST section, gamma_1 = 5/9 and gamma_2 = 0.44 of the SST-2003 section).
fn sst() -> Model {
    Model {
        beta_star: 0.09,
        a1: 0.31,
        sigma_k: [0.85, 1.0],
        sigma_w: [0.5, 0.856],
        beta: [0.075, 0.0828],
        gamma: [5.0 / 9.0, 0.44],
        bsl: false,
    }
}

/// BSL (bsl.html): sigma_k1 = 0.5, `gamma_i = beta_i/beta* - sigma_wi kappa^2/sqrt(beta*)` with kappa = 0.41.
fn bsl() -> Model {
    let mut m = sst();
    m.sigma_k = [0.5, 1.0];
    for i in 0..2 {
        m.gamma[i] = m.beta[i] / m.beta_star - m.sigma_w[i] * 0.41 * 0.41 / m.beta_star.sqrt();
    }
    m.bsl = true;
    m
}

/// The cells of a channel between two walls from its y-nodes.
struct Cells {
    /// Centres.
    c: Vec<f64>,
    /// Heights.
    h: Vec<f64>,
    /// Weight of the lower cell in the linear interpolation to the face between cells `i - 1` and `i` (index `i`, 1..n).
    wl: Vec<f64>,
    /// Channel height.
    height: f64,
}

impl Cells {
    fn new(y: &[f64]) -> Cells {
        let n = y.len() - 1;
        let c: Vec<f64> = (0..n).map(|i| 0.5 * (y[i] + y[i + 1])).collect();
        let h: Vec<f64> = (0..n).map(|i| y[i + 1] - y[i]).collect();
        let mut wl = vec![0.0; n];
        for i in 1..n {
            wl[i] = (c[i] - y[i]) / (c[i] - c[i - 1]);
        }
        Cells { c, h, wl, height: y[n] }
    }

    fn n(&self) -> usize {
        self.c.len()
    }

    /// Distance of a centre to the nearer wall.
    fn d(&self, i: usize) -> f64 {
        self.c[i].min(self.height - self.c[i])
    }

    /// Distance of the first centre to its wall, bottom and top.
    fn d1(&self) -> (f64, f64) {
        (0.5 * self.h[0], 0.5 * self.h[self.n() - 1])
    }

    /// Linear interpolation of cell values to the internal face `i` (between cells `i - 1` and `i`).
    fn face(&self, a: &[f64], i: usize) -> f64 {
        self.wl[i] * a[i - 1] + (1.0 - self.wl[i]) * a[i]
    }

    /// Green-Gauss gradient: difference of the two face values over the cell height, with the wall values `lo`, `hi`.
    fn grad(&self, a: &[f64], lo: f64, hi: f64) -> Vec<f64> {
        let n = self.n();
        (0..n)
            .map(|i| {
                let below = if i == 0 { lo } else { self.face(a, i) };
                let above = if i == n - 1 { hi } else { self.face(a, i + 1) };
                (above - below) / self.h[i]
            })
            .collect()
    }

    /// Conductances of the faces of a diffusion term: internal faces `nu + interpolated cell part` over the centre distance
    /// (index 1..n), the two wall faces `wall.0`, `wall.1` over the first-centre distance (index 0 and n).
    fn conductance(&self, nu: f64, cell: &[f64], wall: (f64, f64)) -> Vec<f64> {
        let n = self.n();
        let (dlo, dhi) = self.d1();
        let mut g = vec![0.0; n + 1];
        g[0] = wall.0 / dlo;
        g[n] = wall.1 / dhi;
        for i in 1..n {
            g[i] = (nu + self.face(cell, i)) / (self.c[i] - self.c[i - 1]);
        }
        g
    }
}

/// The functions of the model at the cell centres for a state `(u, k, w)`.
struct Terms {
    /// Strain magnitude `|du/dy|`.
    s: Vec<f64>,
    f1: Vec<f64>,
    f2: Vec<f64>,
    /// `2 sigma_w2 / omega  k' omega'`.
    cd: Vec<f64>,
    /// Eddy viscosity of the state.
    nut: Vec<f64>,
    /// Limited production.
    p: Vec<f64>,
}

fn wall_omega(m: &Model, nu: f64, d1: f64) -> f64 {
    10.0 * 6.0 * nu / (m.beta[0] * d1 * d1)
}

fn nut_of(m: &Model, k: f64, w: f64, s: f64, f2: f64) -> f64 {
    if m.bsl {
        k / w
    } else {
        m.a1 * k / (m.a1 * w).max(s * f2)
    }
}

fn terms(m: &Model, g: &Cells, nu: f64, u: &[f64], k: &[f64], w: &[f64]) -> Terms {
    let n = g.n();
    let (dlo, dhi) = g.d1();
    let gu = g.grad(u, 0.0, 0.0);
    let gk = g.grad(k, 0.0, 0.0);
    let gw = g.grad(w, wall_omega(m, nu, dlo), wall_omega(m, nu, dhi));
    let mut t = Terms {
        s: gu.iter().map(|v| v.abs()).collect(),
        f1: vec![0.0; n],
        f2: vec![0.0; n],
        cd: vec![0.0; n],
        nut: vec![0.0; n],
        p: vec![0.0; n],
    };
    for i in 0..n {
        let d = g.d(i);
        t.cd[i] = 2.0 * m.sigma_w[1] / w[i] * gk[i] * gw[i];
        let a = (k[i].sqrt() / (m.beta_star * w[i] * d)).max(500.0 * nu / (d * d * w[i]));
        let b = 4.0 * m.sigma_w[1] * k[i] / (t.cd[i].max(1e-10) * d * d);
        t.f1[i] = a.min(b).powi(4).tanh();
        let a2 = (2.0 * k[i].sqrt() / (m.beta_star * w[i] * d)).max(500.0 * nu / (d * d * w[i]));
        t.f2[i] = (a2 * a2).tanh();
        t.nut[i] = nut_of(m, k[i], w[i], t.s[i], t.f2[i]);
        t.p[i] = (t.nut[i] * t.s[i] * t.s[i]).min(10.0 * m.beta_star * k[i] * w[i]);
    }
    t
}

fn mix(f1: f64, a: [f64; 2]) -> f64 {
    f1 * a[0] + (1.0 - f1) * a[1]
}

/// Solve `-lo[i] x[i-1] + di[i] x[i] - up[i] x[i+1] = b[i]` (Thomas).
fn tridiagonal(lo: &[f64], di: &[f64], up: &[f64], b: &[f64]) -> Vec<f64> {
    let n = b.len();
    let (mut cp, mut dp) = (vec![0.0; n], vec![0.0; n]);
    cp[0] = -up[0] / di[0];
    dp[0] = b[0] / di[0];
    for i in 1..n {
        let den = di[i] + lo[i] * cp[i - 1];
        cp[i] = -up[i] / den;
        dp[i] = (b[i] + lo[i] * dp[i - 1]) / den;
    }
    let mut x = vec![0.0; n];
    x[n - 1] = dp[n - 1];
    for i in (0..n - 1).rev() {
        x[i] = dp[i] - cp[i] * x[i + 1];
    }
    x
}

/// One implicit solve of `sum_faces g (x_nb - x_i) + src_i - sink_i x_i = 0` with the wall values `lo`, `hi` and the implicit
/// under-relaxation `alpha` about `old`.
fn diffuse(g: &[f64], src: &[f64], sink: &[f64], wall: (f64, f64), alpha: f64, old: &[f64]) -> Vec<f64> {
    let n = src.len();
    let (mut lo, mut di, mut up, mut b) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    for i in 0..n {
        di[i] = g[i] + g[i + 1] + sink[i];
        b[i] = src[i];
        if i == 0 {
            b[i] += g[0] * wall.0;
        } else {
            lo[i] = g[i];
        }
        if i == n - 1 {
            b[i] += g[n] * wall.1;
        } else {
            up[i] = g[i + 1];
        }
        b[i] += (1.0 - alpha) / alpha * di[i] * old[i];
        di[i] /= alpha;
    }
    tridiagonal(&lo, &di, &up, &b)
}

/// The replica's solution.
struct Replica {
    u: Vec<f64>,
    k: Vec<f64>,
    w: Vec<f64>,
    nut: Vec<f64>,
    sweeps: usize,
    change: f64,
}

/// For each of the momentum, k and omega equations: the largest cell residual over the sum of the absolute values of that
/// cell's terms, and its cell; everything is evaluated from `(u, k, w)` alone (the eddy viscosity is that of the state).
fn residuals(m: &Model, g: &Cells, nu: f64, u: &[f64], k: &[f64], w: &[f64]) -> [(f64, usize); 3] {
    let n = g.n();
    let t = terms(m, g, nu, u, k, w);
    let (dlo, dhi) = g.d1();
    let sk: Vec<f64> = (0..n).map(|i| mix(t.f1[i], m.sigma_k) * t.nut[i]).collect();
    let sw: Vec<f64> = (0..n).map(|i| mix(t.f1[i], m.sigma_w) * t.nut[i]).collect();
    let gu = g.conductance(nu, &t.nut, (nu, nu));
    let gk = g.conductance(nu, &sk, (nu + sk[0], nu + sk[n - 1]));
    let gw = g.conductance(nu, &sw, (nu + sw[0], nu + sw[n - 1]));
    let ww = (wall_omega(m, nu, dlo), wall_omega(m, nu, dhi));
    let mut out = [(0.0f64, 0usize); 3];
    for i in 0..n {
        let flux = |gc: &[f64], x: &[f64], wall: (f64, f64)| {
            let below = if i == 0 { wall.0 } else { x[i - 1] };
            let above = if i == n - 1 { wall.1 } else { x[i + 1] };
            (gc[i] * (below - x[i]), gc[i + 1] * (above - x[i]))
        };
        let beta = mix(t.f1[i], m.beta);
        let gamma = mix(t.f1[i], m.gamma);
        let cells: [Vec<f64>; 3] = [
            {
                let (a, b) = flux(&gu, u, (0.0, 0.0));
                vec![a, b, g.h[i]]
            },
            {
                let (a, b) = flux(&gk, k, (0.0, 0.0));
                vec![a, b, t.p[i] * g.h[i], -m.beta_star * w[i] * k[i] * g.h[i]]
            },
            {
                let (a, b) = flux(&gw, w, ww);
                vec![
                    a,
                    b,
                    gamma * t.p[i] / t.nut[i] * g.h[i],
                    -beta * w[i] * w[i] * g.h[i],
                    (1.0 - t.f1[i]) * t.cd[i] * g.h[i],
                ]
            },
        ];
        for (e, c) in cells.iter().enumerate() {
            let r = c.iter().sum::<f64>().abs() / c.iter().map(|v| v.abs()).sum::<f64>();
            if r > out[e].0 {
                out[e] = (r, i);
            }
        }
    }
    out
}

/// When the replica's sweeps stop.
#[derive(Clone, Copy)]
enum Stop {
    /// The largest relative change of any unknown in a sweep is below 1e-13, or 1 000 000 sweeps (as registered).
    Change,
    /// All three K0 residuals, evaluated every 1000 sweeps, are at most 5e-11, or 200 000 sweeps (ADR 1124 amendment 1).
    Residual,
}

/// Sweeps from the uniform state `(u0, 1, 1/(10 nu))` until `stop`.
fn replica(m: &Model, g: &Cells, nu: f64, u0: f64, stop: Stop) -> Replica {
    let max_sweeps = match stop {
        Stop::Change => 1_000_000,
        Stop::Residual => 200_000,
    };
    let n = g.n();
    let (dlo, dhi) = g.d1();
    let ww = (wall_omega(m, nu, dlo), wall_omega(m, nu, dhi));
    let mut r = Replica {
        u: vec![u0; n],
        k: vec![1.0; n],
        w: vec![1.0 / (10.0 * nu); n],
        nut: vec![10.0 * nu; n],
        sweeps: 0,
        change: f64::INFINITY,
    };
    let rel = |a: &[f64], b: &[f64]| {
        a.iter()
            .zip(b)
            .map(|(x, y)| (x - y).abs() / x.abs().max(y.abs()).max(1e-300))
            .fold(0.0, f64::max)
    };
    for sweep in 0..max_sweeps {
        let t = terms(m, g, nu, &r.u, &r.k, &r.w);
        let sk: Vec<f64> = (0..n).map(|i| mix(t.f1[i], m.sigma_k) * t.nut[i]).collect();
        let sw: Vec<f64> = (0..n).map(|i| mix(t.f1[i], m.sigma_w) * t.nut[i]).collect();
        let gk = g.conductance(nu, &sk, (nu + sk[0], nu + sk[n - 1]));
        let gw = g.conductance(nu, &sw, (nu + sw[0], nu + sw[n - 1]));
        // k
        let src: Vec<f64> = (0..n).map(|i| t.p[i] * g.h[i]).collect();
        let sink: Vec<f64> = (0..n).map(|i| m.beta_star * r.w[i] * g.h[i]).collect();
        let k = diffuse(&gk, &src, &sink, (0.0, 0.0), 0.7, &r.k);
        // omega: a negative cross-diffusion goes to the diagonal
        let (mut src, mut sink) = (vec![0.0; n], vec![0.0; n]);
        for i in 0..n {
            let cdc = (1.0 - t.f1[i]) * t.cd[i];
            src[i] = (mix(t.f1[i], m.gamma) * t.p[i] / t.nut[i] + cdc.max(0.0)) * g.h[i];
            sink[i] = (mix(t.f1[i], m.beta) * r.w[i] + (-cdc).max(0.0) / r.w[i]) * g.h[i];
        }
        let w = diffuse(&gw, &src, &sink, ww, 0.7, &r.w);
        // eddy viscosity of the new k and omega with the strain and F2 of this sweep, relaxed
        let nut: Vec<f64> = (0..n)
            .map(|i| 0.5 * nut_of(m, k[i], w[i], t.s[i], t.f2[i]) + 0.5 * r.nut[i])
            .collect();
        // momentum
        let gu = g.conductance(nu, &nut, (nu, nu));
        let u = diffuse(&gu, &g.h, &vec![0.0; n], (0.0, 0.0), 1.0, &r.u);
        r.change = rel(&u, &r.u)
            .max(rel(&k, &r.k))
            .max(rel(&w, &r.w))
            .max(rel(&nut, &r.nut));
        (r.u, r.k, r.w, r.nut) = (u, k, w, nut);
        r.sweeps = sweep + 1;
        let done = match stop {
            Stop::Change => r.change < 1e-13,
            Stop::Residual => {
                r.sweeps % 1000 == 0 && residuals(m, g, nu, &r.u, &r.k, &r.w).iter().all(|x| x.0 <= 5e-11)
            }
        };
        if done {
            break;
        }
    }
    r
}

/// K0: the replica's residuals against 1e-10.
fn assert_k0(name: &str, m: &Model, g: &Cells, nu: f64, r: &Replica) {
    let res = residuals(m, g, nu, &r.u, &r.k, &r.w);
    println!(
        "{name}: replica {} sweeps, change {:.2e}; K0 residuals momentum {:.2e}, k {:.2e}, omega {:.2e}",
        r.sweeps, r.change, res[0].0, res[1].0, res[2].0
    );
    for (e, (v, i)) in res.iter().enumerate() {
        assert!(*v <= 1e-10, "K0 {name}: equation {e} residual {v:.3e} at cell {i}");
    }
}

/// The code's channel: its y-nodes and the column of smallest x, sorted by y, as `(u, k, omega, nu_t)`.
struct Code {
    y: Vec<f64>,
    col: Vec<[f64; 4]>,
}

fn nodes(geom: &FvGeometry) -> Vec<f64> {
    let mut y: Vec<f64> = geom.mesh.points().iter().map(|p| p[1]).collect();
    y.sort_by(|a, b| a.partial_cmp(b).unwrap());
    y.dedup_by(|a, b| (*a - *b).abs() < 1e-13);
    y
}

fn m395() -> Arc<FvGeometry> {
    let grading = Grading::WallLayers {
        first: 2.0 / 395.0,
        growth: 1.1,
        layers: 16,
        both: true,
    };
    let mesh = box_2d_graded(4, 60, 1.0, 2.0, [Grading::Uniform, grading], true, false).unwrap();
    Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap())
}

/// The run of `channel_sst.rs` in `LowRe` mode, stopped at `max_du < 1e-12` and nu_t change `< 1e-12` or 30000 iterations.
fn code(variant: SstVariant) -> Code {
    let nu = 1.0 / 395.0;
    let geom = m395();
    let mut u = VectorField::uniform("U", &geom, [17.0, 0.0, 0.0]);
    for w in ["ymin", "ymax"] {
        u.set_bc(&geom, w, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    let p = ScalarField::uniform("p", &geom, 0.0);
    let mut s = SimpleSettings::new(nu, Coupling::Simplec);
    s.alpha_u = 0.9;
    s.h_from_solution = true;
    let mut flow = SimpleSolver::new(geom.clone(), u, p, s);
    flow.body_force = Some(BodyForce::uniform(&geom, [1.0, 0.0, 0.0]));
    let mut model = KOmegaSst::new(geom.clone(), nu, &["ymin", "ymax"], 1.0, 1.0 / (10.0 * nu)).unwrap();
    model.variant = variant;
    model.set_wall_mode(SstWallMode::LowRe).unwrap();
    let (mut iterations, mut change, mut du) = (0, f64::INFINITY, f64::INFINITY);
    for it in 0..30000 {
        change = model.update(&flow.u, &flow.phi);
        flow.nu_face = Some(model.nu_face());
        du = flow.iterate().max_du;
        iterations = it + 1;
        if it > 10 && du < 1e-12 && change < 1e-12 {
            break;
        }
    }
    let cc = geom.mesh.cell_centres();
    let mut cells: Vec<usize> = (0..cc.len()).filter(|&c| cc[c][0] < 0.2).collect();
    cells.sort_by(|&a, &b| cc[a][1].partial_cmp(&cc[b][1]).unwrap());
    let col: Vec<[f64; 4]> = cells
        .iter()
        .map(|&c| {
            [
                flow.u.values[c][0],
                model.k.values[c],
                model.omega.values[c],
                model.nut[c],
            ]
        })
        .collect();
    let nut_max = col.iter().map(|c| c[3]).fold(0.0, f64::max);
    println!(
        "code {variant:?}: {iterations} iterations, max_du {du:.2e}, nu_t change {change:.2e}, {} cells, max nu_t/nu {:.1}",
        col.len(),
        nut_max / nu
    );
    assert!(nut_max < 1e5 * nu, "the cap of nu_t is active");
    Code { y: nodes(&geom), col }
}

fn code_sst() -> &'static Code {
    static C: OnceLock<Code> = OnceLock::new();
    C.get_or_init(|| code(SstVariant::Sst))
}

/// The K1 number of each of u, k, omega, nu_t: largest `abs(code - replica)/max(abs(code), abs(replica))`, with its cell.
fn k1_numbers(c: &Code, r: &Replica) -> [(f64, usize); 4] {
    let rep = [&r.u, &r.k, &r.w, &r.nut];
    let mut out = [(0.0f64, 0usize); 4];
    for (i, row) in c.col.iter().enumerate() {
        for q in 0..4 {
            let (a, b) = (row[q], rep[q][i]);
            let v = (a - b).abs() / a.abs().max(b.abs());
            if v > out[q].0 {
                out[q] = (v, i);
            }
        }
    }
    out
}

fn k1(name: &str, m: &Model, c: &Code) {
    let nu = 1.0 / 395.0;
    let g = Cells::new(&c.y);
    assert_eq!(g.n(), 60);
    assert_eq!(c.col.len(), 60);
    let r = replica(m, &g, nu, 17.0, Stop::Change);
    assert_k0(name, m, &g, nu, &r);
    // the replica's residuals on the code's fields, for the diagnosis of a miss
    let (cu, ck, cw): (Vec<f64>, Vec<f64>, Vec<f64>) = (
        c.col.iter().map(|x| x[0]).collect(),
        c.col.iter().map(|x| x[1]).collect(),
        c.col.iter().map(|x| x[2]).collect(),
    );
    let on_code = residuals(m, &g, nu, &cu, &ck, &cw);
    println!(
        "{name}: replica's residuals on the code's fields: momentum {:.2e} (cell {}), k {:.2e} (cell {}), omega {:.2e} (cell {})",
        on_code[0].0, on_code[0].1, on_code[1].0, on_code[1].1, on_code[2].0, on_code[2].1
    );
    let d = k1_numbers(c, &r);
    let mut fails = Vec::new();
    for (q, label) in ["u", "k", "omega", "nu_t"].iter().enumerate() {
        println!(
            "{name}: K1 {label}: {:.3e} at cell {} (y+ {:.2})",
            d[q].0,
            d[q].1,
            g.c[d[q].1] * 395.0
        );
        if d[q].0.is_nan() || d[q].0 > 1e-8 {
            fails.push(format!("{label} {:.3e}", d[q].0));
        }
    }
    assert!(fails.is_empty(), "K1 {name}: above 1e-8: {}", fails.join(", "));
}

/// K1s (ADR 1124): the code's SST channel equals the replica to 1e-8 in u, k, omega and nu_t.
#[test]
fn k1_sst_low_re_channel_equals_the_replica() {
    k1("SST", &sst(), code_sst());
}

/// K1b (ADR 1124): the same for BSL.
#[test]
fn k1_bsl_low_re_channel_equals_the_replica() {
    k1("BSL", &bsl(), &code(SstVariant::Bsl));
}

/// N1 (ADR 1124): the replica with beta* = 0.0901 differs from the code's SST channel by at least 1e-6 in u.
#[test]
fn n1_replica_with_another_beta_star_differs_from_the_code() {
    let c = code_sst();
    let mut m = sst();
    m.beta_star = 0.0901;
    let r = replica(&m, &Cells::new(&c.y), 1.0 / 395.0, 17.0, Stop::Change);
    let d = k1_numbers(c, &r);
    println!(
        "N1: K1 number of u with beta* 0.0901: {:.3e} ({} sweeps)",
        d[0].0, r.sweeps
    );
    assert!(d[0].0 >= 1e-6, "N1: {:.3e}", d[0].0);
}

fn km_tmr() -> Vec<(f64, f64, f64)> {
    KM_TMR
        .lines()
        .skip(1)
        .map(|l| {
            let c: Vec<f64> = l.split(',').map(|v| v.parse().unwrap()).collect();
            (c[0], c[1], c[2])
        })
        .collect()
}

/// Linear interpolation in log10 y+ of the Karman measure of the TMR table.
fn tmr_km_at(tab: &[(f64, f64, f64)], yp: f64) -> f64 {
    let i = tab.partition_point(|r| r.0 < yp).clamp(1, tab.len() - 1);
    let (a, b) = (tab[i - 1], tab[i]);
    let t = (yp.log10() - a.0.log10()) / (b.0.log10() - a.0.log10());
    a.2 * (1.0 - t) + b.2 * t
}

/// Linear interpolation in ln x of `(x, y)` points sorted by x.
fn at_ln(p: &[(f64, f64)], x: f64) -> f64 {
    let i = p.partition_point(|r| r.0 < x).clamp(1, p.len() - 1);
    let (a, b) = (p[i - 1], p[i]);
    let t = (x.ln() - a.0.ln()) / (b.0.ln() - a.0.ln());
    a.1 * (1.0 - t) + b.1 * t
}

/// Least-squares line `y = slope x + intercept`.
fn lsq(p: &[(f64, f64)]) -> (f64, f64) {
    let n = p.len() as f64;
    let (mx, my) = (
        p.iter().map(|q| q.0).sum::<f64>() / n,
        p.iter().map(|q| q.1).sum::<f64>() / n,
    );
    let slope =
        p.iter().map(|q| (q.0 - mx) * (q.1 - my)).sum::<f64>() / p.iter().map(|q| (q.0 - mx).powi(2)).sum::<f64>();
    (slope, my - slope * mx)
}

const HEIGHTS: [f64; 5] = [100.0, 316.0, 1000.0, 3000.0, 10000.0];

/// Of a replica solution at Re_tau = 1e6: KM at the five heights, the slopes over 50..300 and 1000..10000; prints K4.
fn log_layer(name: &str, g: &Cells, r: &Replica) -> ([f64; 5], f64, f64) {
    let re_tau = 1.0e6;
    let half: Vec<usize> = (0..g.n()).filter(|&i| g.c[i] < 1.0).collect();
    let up: Vec<(f64, f64)> = half.iter().map(|&i| (g.c[i] * re_tau, r.u[i])).collect();
    let km: Vec<(f64, f64)> = (1..up.len() - 1)
        .map(|i| {
            let d = (up[i + 1].1 - up[i - 1].1) / (up[i + 1].0.ln() - up[i - 1].0.ln());
            (up[i].0, 1.0 / d)
        })
        .collect();
    let slope = |lo: f64, hi: f64| {
        let p: Vec<(f64, f64)> = up
            .iter()
            .filter(|p| p.0 >= lo && p.0 <= hi)
            .map(|p| (p.0.ln(), p.1))
            .collect();
        lsq(&p).0
    };
    let kms = HEIGHTS.map(|yp| at_ln(&km, yp));
    let (s1, s2) = (slope(50.0, 300.0), slope(1000.0, 10000.0));
    // K4: the eddy viscosity in wall units and its line over y+ 100..1000
    let nutp: Vec<(f64, f64)> = half.iter().map(|&i| (g.c[i] * re_tau, r.nut[i] * re_tau)).collect();
    let line: Vec<(f64, f64)> = nutp.iter().filter(|p| p.0 >= 100.0 && p.0 <= 1000.0).copied().collect();
    let (kappa_fit, b) = lsq(&line);
    println!(
        "K4 {name} ({} cells, first centre y+ {:.3}): slope 50..300 {s1:.4}, 1000..10000 {s2:.4}; KM {:.4} {:.4} {:.4} {:.4} {:.4}; \
         nu_t+ at 100, 316, 1000: {:.2} {:.2} {:.2}; line over 100..1000: nu_t+ = {kappa_fit:.4} (y+ - {:.2})",
        g.n(),
        up[0].0,
        kms[0],
        kms[1],
        kms[2],
        kms[3],
        kms[4],
        at_ln(&nutp, 100.0),
        at_ln(&nutp, 316.0),
        at_ln(&nutp, 1000.0),
        -b / kappa_fit
    );
    (kms, s1, s2)
}

/// K3a, K3b as registered in ADR 1124. KNOWN MISS, DEFECTIVE SET-UP: with the registered stop rule of the replica (change of a
/// sweep below 1e-13) the run stopped after 16621 sweeps with the K0 residual of the k equation at 1.286e-10 (limit 1e-10) in
/// the centre cell, before K3a and K3b were evaluated; the change of a sweep does not bound the residual on this mesh (ADR 1124
/// amendment 1). The corrected test is `k3c_published_equations_give_the_tmr_karman_measure_and_slopes`; the limits are unchanged.
#[test]
#[ignore = "known miss: K0 residual 1.286e-10 against 1e-10 with the registered stop rule (ADR 1124 amendment 1)"]
fn k3_published_equations_give_the_tmr_karman_measure_and_slopes_known_miss() {
    k3(Stop::Change);
}

/// K3a, K3b (ADR 1124 amendment 1, corrected set-up: the replica swept until its K0 residuals are at most 5e-11): the replica
/// alone at Re_tau = 1e6 against the TMR CFL3D SST channel data, with the limits of ADR 0070 P3a and P3b.
#[test]
fn k3c_published_equations_give_the_tmr_karman_measure_and_slopes() {
    k3(Stop::Residual);
}

/// K0, K3a, K3b on M1e6; K4 printed for this mesh and for the mesh with every cell halved.
fn k3(stop: Stop) {
    let nu = 1.0e-6;
    let grading = Grading::WallLayers {
        first: 2.0e-6,
        growth: 1.1,
        layers: 100,
        both: true,
    };
    let mesh = box_2d_graded(4, 300, 1.0, 2.0, [Grading::Uniform, grading], true, false).unwrap();
    let y = nodes(&FvGeometry::new(Arc::new(mesh)).unwrap());
    let g = Cells::new(&y);
    assert_eq!(g.n(), 300);
    let m = sst();
    let r = replica(&m, &g, nu, 20.0, stop);
    assert_k0("K3 M1e6", &m, &g, nu, &r);
    let (kms, s1, s2) = log_layer("M1e6", &g, &r);
    let tab = km_tmr();
    let mut fails = Vec::new();
    for (yp, v) in HEIGHTS.iter().zip(kms) {
        let t = tmr_km_at(&tab, *yp);
        println!("K3a y+ {yp:7.0}: KM {v:.4}  TMR {t:.4}  ({:+.4})", v - t);
        if (v - t).abs().is_nan() || (v - t).abs() > 0.02 {
            fails.push(format!("K3a: KM({yp}) {v:.4} vs TMR {t:.4} outside 0.02"));
        }
    }
    for (label, s, reference, tol) in [("50..300", s1, 2.693, 0.04), ("1000..10000", s2, 2.443, 0.03)] {
        let dev = s / reference - 1.0;
        println!("K3b slope {label}: {s:.4} vs {reference} ({:+.2} %)", 100.0 * dev);
        if dev.is_nan() || dev.abs() > tol {
            fails.push(format!(
                "K3b: slope {label} {s:.4} vs {reference} outside {} %",
                100.0 * tol
            ));
        }
    }
    // K4, printed only: every cell halved
    let mut y2 = Vec::with_capacity(2 * y.len());
    for i in 0..y.len() - 1 {
        y2.push(y[i]);
        y2.push(0.5 * (y[i] + y[i + 1]));
    }
    y2.push(y[y.len() - 1]);
    let g2 = Cells::new(&y2);
    let r2 = replica(&m, &g2, nu, 20.0, stop);
    let converged = match stop {
        Stop::Change => r2.change < 1e-13,
        Stop::Residual => residuals(&m, &g2, nu, &r2.u, &r2.k, &r2.w).iter().all(|x| x.0 <= 5e-11),
    };
    if converged {
        log_layer("M1e6/2", &g2, &r2);
    } else {
        println!(
            "K4 M1e6/2: not converged in {} sweeps (change {:.2e})",
            r2.sweeps, r2.change
        );
    }
    assert!(fails.is_empty(), "registered limits missed:\n{}", fails.join("\n"));
}
