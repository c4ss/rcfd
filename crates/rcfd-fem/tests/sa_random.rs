//! F-417 (ADR 0477): random vibration by modal superposition. Checks S1 to S9, R1 to R3, M1 to M3, Q1 to Q5 and the negative
//! controls N1 to N4 of the registration; every value is printed.

mod common;
use common::rel;
use rcfd_fem::fatigue::spectral_rate;
use rcfd_fem::random::{spectral_response, ModalChannels, Quantity, SpectralOptions, Spectrum};
use std::f64::consts::PI;

const ZETA: f64 = 0.02;
/// `I_k(10) = int_0^10 r^k/D dr` (ADR 0477 arithmetic 5).
const I0: f64 = 39.26957079652609;
const I1: f64 = 38.77258066850795;
const I2: f64 = 39.16923599186199;
const I4: f64 = 49.006230409610886;
const IB: f64 = 39.33224157411308;
const NU0_RATIO: f64 = 0.9987216695502159;

/// A list of measured values against their limits; every value is printed, the test fails at the end if any missed.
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
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value > limit;
        println!(
            "{name}: {value:.6e} (expected > {limit:e}) {}",
            if ok { "as expected" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} <= {limit:e}"));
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

// --------------------------------------------------------------------------------------------------- one-mode system

const FN: f64 = 50.0;
const MASS: f64 = 2.0;
const G: f64 = 1e-2;

fn omega_n() -> f64 {
    2.0 * PI * FN
}

fn stiffness() -> f64 {
    MASS * omega_n() * omega_n()
}

/// The one-mode system as channels: force (gain 1/m) or base (gain -1, absolute 1).
fn one_mode(base: bool) -> ModalChannels {
    let w = omega_n();
    let gain = if base { -1.0 } else { 1.0 / MASS };
    let ch = ModalChannels::new(
        vec![w * w],
        vec![2.0 * ZETA * w],
        vec![vec![vec![gain]]],
        vec![vec![0.0]],
    )
    .unwrap();
    if base {
        ch.with_absolute(vec![1.0]).unwrap()
    } else {
        ch
    }
}

fn run(ch: &ModalChannels, spectra: &[Spectrum], q: Quantity, refinement: usize) -> rcfd_fem::random::ChannelResponse {
    spectral_response(
        ch,
        spectra,
        &SpectralOptions::default().quantity(q).refinement(refinement),
    )
    .unwrap()
}

#[test]
fn s1_to_s4_one_mode_force_and_base() {
    let mut c = Checks::new();
    let k = stiffness();
    let spec = [Spectrum::new(vec![0.0, 10.0 * FN], vec![G, G]).unwrap()];
    let q = 1.0 / (2.0 * ZETA);
    let force = one_mode(false);
    let base = one_mode(true);
    let exact_f = G * FN * I0 / (k * k);
    let exact_b = G * FN * IB;
    let mut ef = Vec::new();
    let mut eb = Vec::new();
    for r in [1, 2, 4] {
        let f = run(&force, &spec, Quantity::Displacement, r);
        let b = run(&base, &spec, Quantity::Acceleration, r);
        println!(
            "R = {r}: {} nodes, force m0 {:.15e}, base m0 {:.15e}",
            f.frequencies.len(),
            f.moments[0].m0,
            b.moments[0].m0
        );
        ef.push(rel(f.moments[0].m0, exact_f));
        eb.push(rel(b.moments[0].m0, exact_b));
        if r == 1 {
            let m = f.moments[0];
            c.at_most(
                "S1 force m0 against (pi/2) f_n Q G/k^2",
                rel(m.m0, PI / 2.0 * FN * q * G / (k * k)),
                5e-3,
            );
            c.at_most("S1x force m0 against G f_n I_0(10)/k^2", ef[0], 1e-6);
            let bm = b.moments[0].m0;
            c.at_most(
                "S2 base m0 against (pi/2) f_n Q G",
                rel(bm, PI / 2.0 * FN * q * G),
                5e-3,
            );
            c.at_most("S2x base m0 against G f_n (I_0 + 4 zeta^2 I_2)", eb[0], 1e-6);
            c.above(
                "N1 base m0 against the force form G f_n I_0(10)",
                rel(bm, G * FN * I0),
                1e-3,
            );
            let nu0 = m.zero_crossing_rate().unwrap();
            c.at_most("S4 nu_0/f_n - 1", rel(nu0, FN), 1e-2);
            c.at_most("S4x nu_0 against f_n sqrt(I_2/I_0)", rel(nu0, FN * NU0_RATIO), 1e-6);
            c.at_most("Q3 m1", rel(m.m1, G * FN.powi(2) * I1 / (k * k)), 1e-6);
            c.at_most("Q3 m2", rel(m.m2, G * FN.powi(3) * I2 / (k * k)), 1e-6);
            c.at_most("Q3 m4", rel(m.m4, G * FN.powi(5) * I4 / (k * k)), 1e-6);
            let wn = omega_n();
            let v = run(&force, &spec, Quantity::Velocity, 1).moments[0].m0;
            let a = run(&force, &spec, Quantity::Acceleration, 1).moments[0].m0;
            c.at_most("Q3 velocity m0", rel(v, G * wn.powi(2) * FN * I2 / (k * k)), 1e-6);
            c.at_most("Q3 acceleration m0", rel(a, G * wn.powi(4) * FN * I4 / (k * k)), 1e-6);
            c.holds(
                "Q4 zero_crossing_rate is fatigue::spectral_rate",
                nu0.to_bits() == spectral_rate(m.m0, m.m2).unwrap().1.to_bits(),
                &format!("{nu0:e}"),
            );
        }
    }
    for (name, e) in [("force", &ef), ("base", &eb)] {
        println!("S3 {name} errors e_1, e_2, e_4: {:e}, {:e}, {:e}", e[0], e[1], e[2]);
        c.holds(&format!("S3 {name} e_1 > e_2 > e_4"), e[0] > e[1] && e[1] > e[2], "");
        for (k, o) in [(1, (e[0] / e[1]).log2()), (2, (e[1] / e[2]).log2())] {
            c.holds(
                &format!("S3 {name} observed order {k} (>= 4)"),
                o >= 4.0,
                &format!("{o:.4}"),
            );
        }
    }
    c.finish();
}

#[test]
fn s5_two_well_separated_modes() {
    let mut c = Checks::new();
    let (f1, f2) = (50.0, 150.0);
    let (u1, u2) = (1.0, 3f64.powf(1.5));
    let w = |f: f64| 2.0 * PI * f;
    let spec = [Spectrum::new(vec![0.0, 1500.0], vec![1.0, 1.0]).unwrap()];
    let two = ModalChannels::new(
        vec![w(f1).powi(2), w(f2).powi(2)],
        vec![2.0 * ZETA * w(f1), 2.0 * ZETA * w(f2)],
        vec![vec![vec![u1, u2]]],
        vec![vec![0.0]],
    )
    .unwrap();
    let single = |f: f64, u: f64| {
        let ch = ModalChannels::new(
            vec![w(f).powi(2)],
            vec![2.0 * ZETA * w(f)],
            vec![vec![vec![u]]],
            vec![vec![0.0]],
        )
        .unwrap();
        run(&ch, &spec, Quantity::Displacement, 1).moments[0].m0
    };
    let m = run(&two, &spec, Quantity::Displacement, 1).moments[0].m0;
    let q = 1.0 / (2.0 * ZETA);
    let closed = |f: f64, u: f64| u * u * PI / 2.0 * f * q / w(f).powi(4);
    let sum = closed(f1, u1) + closed(f2, u2);
    println!("S5 m0 {m:.15e}, closed sum {sum:.15e} (registered 4.031441804149936e-07)");
    c.at_most("S5 m0 against C_1 + C_2", rel(m, sum), 1e-2);
    c.at_most(
        "S5x m0 against the exact 4.035601798182644e-07",
        rel(m, 4.035601798182644e-07),
        1e-6,
    );
    let r = m / (single(f1, u1) + single(f2, u2)) - 1.0;
    c.holds(
        "N2 cross term resolved: ratio - 1 in [5e-4, 2e-3]",
        (5e-4..=2e-3).contains(&r),
        &format!("{r:.6e}"),
    );
    c.finish();
}

#[test]
fn s6_band_limited_and_q1_q2_spectra() {
    let mut c = Checks::new();
    let w = 2.0 * PI * FN;
    let ch = ModalChannels::new(
        vec![w * w],
        vec![2.0 * ZETA * w],
        vec![vec![vec![w * w]]],
        vec![vec![0.0]],
    )
    .unwrap();
    let lin = Spectrum::new(vec![30.0, 40.0, 55.0, 75.0], vec![0.0, 1.0, 1.0, 0.5]).unwrap();
    let ll = Spectrum::log_log(vec![20.0, 45.0, 60.0, 100.0], vec![1.0, 4.0, 4.0, 0.5]).unwrap();
    let ml = run(&ch, std::slice::from_ref(&lin), Quantity::Displacement, 1).moments[0].m0;
    let mll = run(&ch, std::slice::from_ref(&ll), Quantity::Displacement, 1).moments[0].m0;
    println!("S6 linear m0 {ml:.15e}, log-log m0 {mll:.15e}");
    c.at_most(
        "S6 band-limited linear against 1886.2401793570568",
        rel(ml, 1886.2401793570568),
        1e-6,
    );
    c.at_most(
        "S6b band-limited log-log against 7584.40095699183",
        rel(mll, 7584.40095699183),
        1e-6,
    );
    c.at_most("Q1 mean_square linear against 35", rel(lin.mean_square(), 35.0), 1e-12);
    c.at_most(
        "Q1 mean_square log-log against 180.92544802681783",
        rel(ll.mean_square(), 180.92544802681783),
        1e-12,
    );
    let pass = ModalChannels::new(vec![], vec![], vec![vec![vec![]]], vec![vec![1.0]]).unwrap();
    let pl = run(&pass, std::slice::from_ref(&lin), Quantity::Displacement, 1).moments[0].m0;
    let pll = run(&pass, std::slice::from_ref(&ll), Quantity::Displacement, 1).moments[0].m0;
    c.at_most(
        "Q2 pass-through linear against mean_square",
        rel(pl, lin.mean_square()),
        1e-13,
    );
    c.at_most(
        "Q2 pass-through log-log against mean_square",
        rel(pll, ll.mean_square()),
        1e-5,
    );
    c.finish();
}

// --------------------------------------------------------------------------------------------------------- the bar B

// ---------------------------------------------------------------------------------------------- the cantilever C

// --------------------------------------------------------------------------------------------------------- refusals
