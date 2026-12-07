//! F-412 (ADR 0448): the direct harmonic solve. Checks H1 to H9, S1 (as amendment 1), SW1 and the refusals R1 to R11 of
//! the registration.

mod common;
use rcfd_fem::builders::hex_box;
use rcfd_fem::harmonic::{HarmonicLoad, HarmonicResponse};
use rcfd_fem::harmonic_direct::{DirectHarmonic, DirectHarmonicOptions, LossFactor, ModulusTable};
use rcfd_fem::{Constraint, Material, SolidModel};
use rcfd_linalg::complex::C64;
use std::f64::consts::PI;

const E_MOD: f64 = 2e11;
const RHO: f64 = 7850.0;
const B: f64 = 0.04;
const A: f64 = B * B;
const L: f64 = 1.0;
const ETA: f64 = 0.02;
/// The registered mesh of the bar (ADR 0448, from the 1-D chain).
const N: usize = 80;

struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{name}: {value:.6e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

// ------------------------------------------------------------------------------------------------ complex functions

fn csin(z: C64) -> C64 {
    C64::new(z.re.sin() * z.im.cosh(), z.re.cos() * z.im.sinh())
}

fn ccos(z: C64) -> C64 {
    C64::new(z.re.cos() * z.im.cosh(), -z.re.sin() * z.im.sinh())
}

fn csqrt(z: C64) -> C64 {
    let r = z.abs();
    let re = ((r + z.re) / 2.0).sqrt();
    let im = ((r - z.re) / 2.0).sqrt().copysign(z.im);
    C64::new(re, im)
}

fn wrap(x: f64) -> f64 {
    let mut y = x % (2.0 * PI);
    if y > PI {
        y -= 2.0 * PI;
    }
    if y <= -PI {
        y += 2.0 * PI;
    }
    y
}

// ------------------------------------------------------------------------------------------------------------ bars

fn c0() -> f64 {
    (E_MOD / RHO).sqrt()
}

fn w1() -> f64 {
    PI * c0() / (2.0 * L)
}

fn steel(e: f64, nu: f64) -> Material {
    Material::isotropic_elastic(e, nu, RHO, 0.0).unwrap()
}

fn bar_with(cells: usize, e: f64) -> SolidModel {
    let mesh = hex_box([0.0; 3], [L, B, B], [cells, 1, 1]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel(e, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("all", 1, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("all", 2, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("xmin", 0, 0.0)).unwrap();
    m
}

fn bar() -> SolidModel {
    bar_with(N, E_MOD)
}

fn tip_load(model: &SolidModel) -> HarmonicLoad {
    let dofs = model.dof_map();
    let mut f = vec![0.0; dofs.n_equations()];
    for &a in model.mesh().node_set("xmax").unwrap() {
        f[dofs.equation(a, 0).unwrap()] = 0.25;
    }
    HarmonicLoad::real(f).unwrap()
}

fn tip_equation(model: &SolidModel) -> usize {
    let node = model.mesh().node_set("xmax").unwrap()[0];
    model.dof_map().equation(node, 0).unwrap()
}

fn tip(model: &SolidModel, r: &HarmonicResponse) -> C64 {
    let j = tip_equation(model);
    C64::new(r.re[j], r.im[j])
}

fn rel(a: C64, b: C64) -> f64 {
    (a - b).abs() / b.abs()
}

/// The response at the tip of the 1-D chain of `N` linear elements with consistent mass (the reference of H2): complex
/// modulus `es`, tip dashpot `c`, tip force `f`, base displacement `g` at node 0; solved by the Thomas algorithm.
fn chain_tip(cells: usize, es: C64, w: f64, c: f64, f: f64, g: C64) -> C64 {
    let h = L / cells as f64;
    let kk = es.scale(A / h);
    let mm = RHO * A * h / 6.0;
    let n = cells; // unknowns 1..=cells
    let diag: Vec<C64> = (1..=n)
        .map(|j| {
            if j < n {
                kk.scale(2.0) - C64::from_real(w * w * 4.0 * mm)
            } else {
                kk - C64::from_real(w * w * 2.0 * mm) + C64::new(0.0, w * c)
            }
        })
        .collect();
    let off = -kk - C64::from_real(w * w * mm);
    let mut rhs = vec![C64::ZERO; n];
    rhs[n - 1] += C64::from_real(f);
    rhs[0] -= off * g;
    // forward elimination
    let mut dp = diag.clone();
    let mut rp = rhs.clone();
    for j in 1..n {
        let m = off / dp[j - 1];
        dp[j] -= m * off;
        let r_prev = rp[j - 1];
        rp[j] -= m * r_prev;
    }
    let mut x = vec![C64::ZERO; n];
    x[n - 1] = rp[n - 1] / dp[n - 1];
    for j in (0..n - 1).rev() {
        x[j] = (rp[j] - off * x[j + 1]) / dp[j];
    }
    x[n - 1]
}

fn bits(r: &HarmonicResponse) -> Vec<(u64, u64)> {
    r.re.iter()
        .zip(&r.im)
        .map(|(a, b)| (a.to_bits(), b.to_bits()))
        .collect()
}

// ----------------------------------------------------------------------------------------------------- H1, H2, H7

#[test]
fn h1_h2_h7_loss_factor_bar() {
    let mut c = Checks::new();
    let model = bar();
    let load = tip_load(&model);
    let lossy = DirectHarmonicOptions::new().loss_factor("all", LossFactor::Constant(ETA));
    let solver = DirectHarmonic::new(&model, &lossy).unwrap();
    let table = ModulusTable::new(vec![0.0, 1e5], vec![E_MOD, E_MOD], vec![ETA, ETA]).unwrap();
    let tabled = DirectHarmonic::new(
        &model,
        &DirectHarmonicOptions::new().loss_factor("all", LossFactor::Table(table)),
    )
    .unwrap();
    let es = C64::new(E_MOD, E_MOD * ETA);
    for (tag, r) in [("a", 0.5), ("b", 1.0), ("c", 1.5)] {
        let w = r * w1();
        let resp = solver.response(&load, w).unwrap();
        let xh = tip(&model, &resp);
        let ks = csqrt(C64::from_real(RHO) / es).scale(w);
        let exact = csin(ks.scale(L)) / (ccos(ks.scale(L)) * es.scale(A) * ks);
        let amp = (xh.abs() - exact.abs()).abs() / exact.abs();
        let dphi = wrap(xh.arg() - exact.arg()).abs();
        println!(
            "H1 {r} w1: tip {xh} exact {exact} (|X| {:e}, arg {:.6})",
            exact.abs(),
            exact.arg()
        );
        c.at_most(&format!("H1{tag} amplitude error at {r} w1"), amp, 5e-3);
        c.at_most(
            &format!("H1 phase error / |arg X| at {r} w1"),
            dphi / exact.arg().abs(),
            5e-3,
        );
        c.at_most(&format!("H1 complex error at {r} w1"), rel(xh, exact), 5e-3);
        println!("H1 (report) phase error at {r} w1: {dphi:e} rad");
        let chain = chain_tip(N, es, w, 0.0, 1.0, C64::ZERO);
        c.at_most(
            &format!("H2 loss-factor bar against the chain at {r} w1"),
            rel(xh, chain),
            1e-8,
        );
        // H7: the constant table
        let rt = tabled.response(&load, w).unwrap();
        let dmax = rt
            .re
            .iter()
            .zip(&rt.im)
            .zip(resp.re.iter().zip(&resp.im))
            .fold(0.0f64, |m, ((a, b), (p, q))| m.max(C64::new(a - p, b - q).abs()));
        let xmax = (0..resp.re.len()).fold(0.0f64, |m, j| m.max(resp.amplitude(j)));
        c.at_most(
            &format!("H7 constant table against Constant at {r} w1"),
            dmax / xmax,
            1e-12,
        );
    }
    c.finish();
}

#[test]
fn h7b_table_interpolation() {
    let mut c = Checks::new();
    let model = bar();
    let load = tip_load(&model);
    let w = 0.5 * w1();
    let fq = w / (2.0 * PI);
    let table = ModulusTable::new(vec![0.0, 2.0 * fq], vec![E_MOD, 2.0 * E_MOD], vec![0.0, 2.0 * ETA]).unwrap();
    let rt = DirectHarmonic::new(
        &model,
        &DirectHarmonicOptions::new().loss_factor("all", LossFactor::Table(table)),
    )
    .unwrap()
    .response(&load, w)
    .unwrap();
    let stiff = bar_with(N, 1.5 * E_MOD);
    let rc = DirectHarmonic::new(
        &stiff,
        &DirectHarmonicOptions::new().loss_factor("all", LossFactor::Constant(ETA)),
    )
    .unwrap()
    .response(&load, w)
    .unwrap();
    let dmax = (0..rc.re.len()).fold(0.0f64, |m, j| {
        m.max(C64::new(rt.re[j] - rc.re[j], rt.im[j] - rc.im[j]).abs())
    });
    let xmax = (0..rc.re.len()).fold(0.0f64, |m, j| m.max(rc.amplitude(j)));
    c.at_most(
        "H7b table at the midpoint against 1.5 E with Constant(0.02)",
        dmax / xmax,
        1e-10,
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------------- S1, SW1

#[test]
#[ignore = "known miss of ADR 0448 S1 (registered run): 1.99958e-2 against 1e-3, HarmonicResponse::stress lacks the loss part i eta D eps; SW1 met in the same run; S1b, S1c and sw1_sweep_bit_equal of amendment 2"]
fn s1_sw1_stress_and_sweep_known_miss() {
    let mut c = Checks::new();
    let model = bar();
    let load = tip_load(&model);
    let solver = DirectHarmonic::new(
        &model,
        &DirectHarmonicOptions::new().loss_factor("all", LossFactor::Constant(ETA)),
    )
    .unwrap();
    let w = 0.5 * w1();
    let resp = solver.response(&load, w).unwrap();
    let st = resp.stress(&model).unwrap();
    let es = C64::new(E_MOD, E_MOD * ETA);
    let ks = csqrt(C64::from_real(RHO) / es).scale(w);
    let h = L / N as f64;
    let (mut dmax, mut smax) = (0.0f64, 0.0f64);
    for (p, pos) in st.positions.iter().enumerate() {
        let xc = h * ((pos[0] / h).floor() + 0.5);
        let exact = ccos(ks.scale(xc)) / ccos(ks.scale(L)).scale(A);
        let got = C64::new(st.re[p][0], st.im[p][0]);
        dmax = dmax.max((got - exact).abs());
        smax = smax.max(exact.abs());
    }
    c.at_most("S1 stress at the element centres (amendment 1)", dmax / smax, 1e-3);
    let ws = [0.5 * w1(), w1(), 1.5 * w1()];
    let sweep = solver.sweep(&load, &ws).unwrap();
    let same = ws
        .iter()
        .zip(&sweep)
        .all(|(&w, s)| bits(s) == bits(&solver.response(&load, w).unwrap()));
    c.holds("SW1 sweep bit-equal to response", same, "three frequencies");
    c.finish();
}

// ---------------------------------------------------------------------------------------------------------- H3

// ------------------------------------------------------------------------------------------------------ H4 to H6

// ---------------------------------------------------------------------------------------------------------- H8

// ---------------------------------------------------------------------------------------------------------- H9

// ------------------------------------------------------------------------------------------------------ refusals

// ADR 0448 amendment 2: R8 corrected (R8b); the other rows unchanged.

// ------------------------------------------------------------------------------------------- amendment 2: S1b, S1c, SW1

#[test]
fn s1b_s1c_stress_with_the_loss_part() {
    let mut c = Checks::new();
    let model = bar();
    let load = tip_load(&model);
    let solver = DirectHarmonic::new(
        &model,
        &DirectHarmonicOptions::new().loss_factor("all", LossFactor::Constant(ETA)),
    )
    .unwrap();
    let w = 0.5 * w1();
    let resp = solver.response(&load, w).unwrap();
    let st = solver.stress(&model, &resp).unwrap();
    let es = C64::new(E_MOD, E_MOD * ETA);
    let ks = csqrt(C64::from_real(RHO) / es).scale(w);
    let h = L / N as f64;
    let (mut dmax, mut smax) = (0.0f64, 0.0f64);
    for (p, pos) in st.positions.iter().enumerate() {
        let xc = h * ((pos[0] / h).floor() + 0.5);
        let exact = ccos(ks.scale(xc)) / ccos(ks.scale(L)).scale(A);
        let got = C64::new(st.re[p][0], st.im[p][0]);
        dmax = dmax.max((got - exact).abs());
        smax = smax.max(exact.abs());
    }
    c.at_most("S1b DirectHarmonic::stress at the element centres", dmax / smax, 1e-3);
    let plain = DirectHarmonic::new(&model, &DirectHarmonicOptions::new()).unwrap();
    let r0 = plain.response(&load, w).unwrap();
    let a = plain.stress(&model, &r0).unwrap();
    let b = r0.stress(&model).unwrap();
    c.holds(
        "S1c without loss factor equal to HarmonicResponse::stress",
        a.re == b.re && a.im == b.im,
        "every component",
    );
    c.finish();
}

#[test]
fn sw1_sweep_bit_equal() {
    let mut c = Checks::new();
    let model = bar();
    let load = tip_load(&model);
    let solver = DirectHarmonic::new(
        &model,
        &DirectHarmonicOptions::new().loss_factor("all", LossFactor::Constant(ETA)),
    )
    .unwrap();
    let ws = [0.5 * w1(), w1(), 1.5 * w1()];
    let sweep = solver.sweep(&load, &ws).unwrap();
    let same = ws
        .iter()
        .zip(&sweep)
        .all(|(&w, s)| bits(s) == bits(&solver.response(&load, w).unwrap()));
    c.holds("SW1 sweep bit-equal to response", same, "three frequencies");
    c.finish();
}
