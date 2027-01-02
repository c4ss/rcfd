//! ADR 1767 (F-1683): rates tabulated over pressure (`PLOG`) in the mechanism reader. The limits are those registered in
//! ADR 1767 before any of these checks was run. M1 to M4 need C3MechCore 4.2.0, which is fetched, not stored
//! (`validation-data/fetch.py --manifest validation-data/f1683-c3mech-manifest.json fetch`); without it they skip.

use rcfd_reactor::equil::equilibrium_tp;
use rcfd_reactor::flame::{solve, FlameOptions, Fresh, Model};
use rcfd_reactor::mech::{Mechanism, P_STD, R_GAS};
use rcfd_reactor::reactors::*;
use rcfd_reactor::toy;
use rcfd_reactor::transport::Transport;
use std::path::PathBuf;
use std::time::Instant;

#[path = "../../rcfd-io/tests/data_gate/mod.rs"]
mod data_gate;

const CAL: f64 = 4.184 / R_GAS;

/// Species A, B, C of equal molar mass; `h0` is the enthalpy offset of B in K.
fn mech(reactions: &str, h0: f64) -> Result<Mechanism, String> {
    let text = format!("ELEMENTS X/20.0/ END\nSPECIES A B C END\nREACTIONS\n{reactions}\nEND\n");
    let e = ["A", "B", "C"].map(|n| (n, vec![("X", 1.0)], 2.5, if n == "B" { h0 } else { 0.0 }, 4.0));
    Mechanism::from_chemkin(&text, Some(&toy::thermo_text(&e))).map_err(|e| e.to_string())
}

fn conc(p: f64, t: f64, x: [f64; 3]) -> Vec<f64> {
    x.iter().map(|x| x * p / (R_GAS * t)).collect()
}

/// `(p in atm, [A in cm3/mol/s, b, E in cal/mol])` of a second-order reaction.
type Line = (f64, [f64; 3]);
const TABLE: [Line; 7] = [
    (0.1, [1.0e12, 0.5, 5000.0]),
    (1.0, [3.0e12, 0.3, 8000.0]),
    (1.0, [2.0e10, 1.0, 1000.0]),
    (1.0, [7.0e14, -0.5, 15000.0]),
    (10.0, [5.0e13, 0.1, 9000.0]),
    (10.0, [4.0e9, 1.4, 2000.0]),
    (100.0, [8.0e15, -0.7, 12000.0]),
];

fn plog_text(eq: &str, lines: &[Line]) -> String {
    let mut s = format!("{eq}  1.0E1 0.0 0.0\n");
    for (p, [a, b, e]) in lines {
        s.push_str(&format!("PLOG / {p} {a:E} {b} {e} /\n"));
    }
    s
}

/// The definition of ADR 1767, written a second time: rate of a second-order table in m3/mol/s, `p` in atm.
fn table_rate(lines: &[Line], p: f64, t: f64) -> f64 {
    let mut ps: Vec<f64> = lines.iter().map(|l| l.0).collect();
    ps.dedup();
    let k = |q: f64| -> f64 {
        lines
            .iter()
            .filter(|l| l.0 == q)
            .map(|(_, [a, b, e])| a * 1e-6 * t.powf(*b) * (-e * CAL / t).exp())
            .sum()
    };
    let last = ps.len() - 1;
    if p <= ps[0] {
        return k(ps[0]);
    }
    if p >= ps[last] {
        return k(ps[last]);
    }
    let i = (0..last).find(|&i| p < ps[i + 1]).unwrap();
    let s = (p / ps[i]).ln() / (ps[i + 1] / ps[i]).ln();
    k(ps[i]).powf(1.0 - s) * k(ps[i + 1]).powf(s)
}

fn rate(m: &Mechanism, c: &[f64], t: f64) -> f64 {
    let mut q = vec![0.0; m.reactions.len()];
    m.rates_of_progress(t, c, &mut q);
    q[0]
}

#[test]
fn r1_the_rate_follows_the_table_at_between_and_outside_its_pressures() {
    let m = mech(&plog_text("A + C => B + C", &TABLE), 0.0).unwrap();
    let mut worst = 0.0_f64;
    for t in [500.0, 1000.0, 2000.0] {
        for i in -8..=20 {
            // four steps a decade from 0.001 to 10000 atm: every pressure of the table and three points between each pair
            let p = 10f64.powf(i as f64 / 4.0 - 1.0);
            let c = conc(p * P_STD, t, [0.2, 0.3, 0.5]);
            worst = worst.max((rate(&m, &c, t) / (table_rate(&TABLE, p, t) * c[0] * c[2]) - 1.0).abs());
        }
    }
    println!("R1 largest relative error {worst:e}");
    assert!(worst <= 1e-12, "{worst:e}");
}

#[test]
fn r2_the_order_of_the_pressures_does_not_matter() {
    let a = mech(&plog_text("A + C => B + C", &TABLE), 0.0).unwrap();
    let mut lines = TABLE;
    lines.sort_by(|x, y| y.0.total_cmp(&x.0)); // stable: the lines at one pressure keep their order
    assert_ne!(lines, TABLE);
    let b = mech(&plog_text("A + C => B + C", &lines), 0.0).unwrap();
    assert_eq!(a.reactions[0].plog, b.reactions[0].plog);
    for p in [0.01, 0.5, 1.0, 30.0, 500.0] {
        let c = conc(p * P_STD, 1100.0, [0.2, 0.3, 0.5]);
        assert_eq!(rate(&a, &c, 1100.0).to_bits(), rate(&b, &c, 1100.0).to_bits());
    }
}

#[test]
fn r3_the_net_rate_is_zero_at_equilibrium() {
    let rev = mech(&plog_text("A + C <=> B + C", &TABLE), -1500.0).unwrap();
    let fwd = mech(&plog_text("A + C => B + C", &TABLE), -1500.0).unwrap();
    for p in [0.3, 3.0, 30.0] {
        let t = 1200.0;
        let e = equilibrium_tp(&rev, &[0.5, 0.2, 0.3], t, p * P_STD).unwrap();
        let x = rev.y_to_x(&e.y);
        let c = conc(p * P_STD, t, [x[0], x[1], x[2]]);
        let net = rate(&rev, &c, t) / rate(&fwd, &c, t);
        println!("R3 {p} atm: x {x:?}, net over forward {net:e}");
        assert!(net.abs() <= 1e-8, "{net:e}");
    }
}

/// First-order `A => B` with the table `(p, [A in 1/s, b, E])`.
const FIRST: [Line; 3] = [
    (0.5, [2.0e7, 0.0, 20000.0]),
    (1.2, [9.0e7, 0.0, 22000.0]),
    (5.0, [4.0e8, 0.0, 23000.0]),
];

#[test]
fn r4_the_time_to_ignition_equals_the_integral() {
    let (t0, h0) = (1000.0, -1500.0);
    let m = mech(&plog_text("A => B", &FIRST), h0).unwrap();
    // constant volume, equal molar masses, cv = 1.5 R: yA = 1 - (T - t0) / dt_max and p = p0 T / t0
    let dt_max = -h0 / 1.5;
    let inv = |t: f64| {
        let k = table_rate(&FIRST, t / t0, t) * 1e6; // the helper converts a second-order unit; this one is first order
        1.0 / (k * (1.0 - (t - t0) / dt_max) * dt_max)
    };
    let simpson = |a: f64, b: f64| -> f64 {
        let (n, h) = (2000, (b - a) / 2000.0);
        let s: f64 = (0..=n)
            .map(|i| {
                let w = if i == 0 || i == n {
                    1.0
                } else {
                    2.0 + 2.0 * (i % 2) as f64
                };
                w * inv(a + i as f64 * h)
            })
            .sum();
        s * h / 3.0
    };
    // split where the pressure crosses 1.2 atm, a kink of the rate
    let exact = simpson(t0, 1200.0) + simpson(1200.0, 1400.0);
    let tol = Tol {
        rtol: 1e-10,
        atol_t: 1e-9,
        atol_y: 1e-14,
    };
    let y0 = [t0, 1.0, 0.0, 0.0];
    let kind = BatchKind::ConstantVolume;
    let end = 3.0 * exact;
    let tr = run_batch(&m, kind, Energy::Adiabatic, P_STD, &y0, end, tol, Stop::EndTime).unwrap();
    let e = tr.time_of_rise(400.0).unwrap() / exact - 1.0;
    println!("R4 time {exact:e} s, relative error {e:e}");
    assert!(e.abs() <= 1e-6, "{e:e}");
}

#[test]
fn r5_reactions_without_a_table_keep_every_bit() {
    let text = "A + C <=> B + C  3.0E12 0.3 8000.0\nA + M => B + M  2.0E15 -0.5 3000.0\nB/2.5/\n\
        A (+M) => B (+M)  1.0E13 0.1 30000.0\nLOW / 5.0E17 -0.4 25000.0 /\nTROE / 0.6 100.0 1500.0 4000.0 /\nC/0.3/";
    let m = mech(text, -1500.0).unwrap();
    for (t, p) in [(700.0, 0.2), (1300.0, 1.0), (2100.0, 40.0)] {
        let c = conc(p * P_STD, t, [0.2, 0.3, 0.5]);
        let mut q = vec![0.0; 3];
        m.rates_of_progress(t, &c, &mut q);
        // the expressions of mech.rs as they were before F-1683
        let ln_t = f64::ln(t);
        let arrh = |p: &[f64; 3]| p[0] * (p[1] * ln_t - p[2] / t).exp();
        let r = &m.reactions;
        let third = |i: usize| -> f64 { r[i].eff.iter().zip(&c).map(|(e, c)| e * c).sum() };
        let g: Vec<f64> = m.species.iter().map(|s| s.h_rt(t) - s.s_r(t)).collect();
        let dg = [g[1], g[2]].iter().sum::<f64>() - [g[0], g[2]].iter().sum::<f64>();
        let kf = arrh(&r[0].arr);
        let kr = kf / ((-dg).exp() * (P_STD / (R_GAS * t)).powf(0.0));
        assert_eq!(q[0].to_bits(), (kf * (c[0] * c[2]) - kr * (c[1] * c[2])).to_bits());
        assert_eq!(q[1].to_bits(), (arrh(&r[1].arr) * third(1) * c[0]).to_bits());
        let kinf = arrh(&r[2].arr);
        let pr = arrh(&r[2].low.unwrap()) * third(2) / kinf;
        let mut fc = (1.0 - 0.6) * (-t / 100.0).exp() + 0.6 * (-t / 1500.0).exp();
        fc += (-4000.0 / t).exp();
        let lfc = fc.max(1e-300).log10();
        let (cc, nn) = (-0.4 - 0.67 * lfc, 0.75 - 1.27 * lfc);
        let lp = pr.max(1e-300).log10() + cc;
        let f = 10f64.powf(lfc / (1.0 + (lp / (nn - 0.14 * lp)).powi(2)));
        assert_eq!(q[2].to_bits(), (kinf * pr / (1.0 + pr) * f * c[0]).to_bits());
    }
}

#[test]
fn r6_what_is_not_supported_is_refused_with_its_line() {
    let good = "PLOG / 1.0 1.0E9 0.0 0.0 /";
    let (third, falloff, plain) = ("A + M => B + M", "A (+M) => B (+M)", "A => B");
    for (eq, aux, line, words) in [
        (third, good.to_string(), 5, "PLOG with a third body"),
        (falloff, good.to_string(), 5, "PLOG with a third body"),
        (
            plain,
            format!("{good}\nREV / 1.0 0.0 0.0 /"),
            4,
            "PLOG with REV or FORD",
        ),
        (plain, format!("FORD / A 0.5 /\n{good}"), 4, "PLOG with REV or FORD"),
        (plain, "PLOG / 1.0 1.0E9 0.0 /".into(), 5, "PLOG needs 4"),
        (plain, "PLOG / 0.0 1.0E9 0.0 0.0 /".into(), 5, "PLOG needs a positive"),
        (plain, "PLOG / 1.0 -1.0E9 0.0 0.0 /".into(), 5, "PLOG needs a positive"),
        (falloff, "LOWMX / 1.0 0.0 0.0 /".into(), 5, "LOWMX"),
        (falloff, "LOWSP / C 1.0 0.0 0.0 /".into(), 5, "LOWSP"),
        (falloff, "TROEMX / 1.0 1.0 1.0 /".into(), 5, "TROEMX"),
        (falloff, "TROESP / C 1.0 1.0 1.0 /".into(), 5, "TROESP"),
    ] {
        let e = mech(&format!("{eq}  1.0 0.0 0.0\n{aux}"), 0.0).unwrap_err();
        assert!(
            e.starts_with(&format!("line {line}: ")) && e.contains(words),
            "{aux}: {e}"
        );
        assert!(e.contains("PLOG needs") || e.contains("not supported"), "{e}");
    }
}

#[test]
fn r7_a_case_file_runs_a_mechanism_with_tables() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("f1683_case");
    std::fs::create_dir_all(&dir).unwrap();
    let body = plog_text("A => B", &FIRST);
    let text = format!("ELEMENTS X/20.0/ END\nSPECIES A B C END\nREACTIONS\n{body}\nEND\n");
    let e = ["A", "B", "C"].map(|n| (n, vec![("X", 1.0)], 2.5, if n == "B" { -1500.0 } else { 0.0 }, 4.0));
    std::fs::write(dir.join("m.dat"), text).unwrap();
    std::fs::write(dir.join("t.dat"), toy::thermo_text(&e)).unwrap();
    let doc = serde_json::json!({"mechanism": {"chemkin": "m.dat", "thermo": "t.dat"},
        "reactor": {"type": "constant_volume", "temperature": 1000, "pressure": P_STD, "end_time": 1e-3,
            "composition": {"mole": {"A": 1}}}});
    let r = rcfd_reactor::case::run_case(&doc, &dir).unwrap();
    let m = mech(&body, -1500.0).unwrap();
    let (kind, y0, tol) = (BatchKind::ConstantVolume, [1000.0, 1.0, 0.0, 0.0], Tol::default());
    let tr = run_batch(&m, kind, Energy::Adiabatic, P_STD, &y0, 1e-3, tol, Stop::EndTime).unwrap();
    let last = tr.last()[0];
    assert!(last > 1001.0, "{last}");
    assert_eq!(
        r.summary["final_temperature"].as_f64().unwrap().to_bits(),
        last.to_bits()
    );
}

#[test]
fn r8_the_json_form_and_the_scaling_of_a_rate_keep_the_table() {
    let m = mech(&plog_text("A + C => B + C", &TABLE), 0.0).unwrap();
    let text = rcfd_reactor::json::to_json(&m).to_string();
    let back = rcfd_reactor::json::from_json(&serde_json::from_str(&text).unwrap()).unwrap();
    assert_eq!(back, m);
    let mut double = m.clone();
    rcfd_reactor::network::scale_reaction(&mut double, 0, 2.0);
    let c = conc(3.0 * P_STD, 1100.0, [0.2, 0.3, 0.5]);
    let e = rate(&double, &c, 1100.0) / rate(&m, &c, 1100.0) - 2.0;
    assert!(e.abs() <= 1e-12, "{e:e}");
    let plain = mech("A => B  1.0 0.0 0.0", 0.0).unwrap();
    assert!(!rcfd_reactor::json::to_json(&plain).to_string().contains("plog"));
}

// ------------------------------------------------------------------------------------------- M1 to M4: C3MechCore 4.2.0

fn c3() -> Option<(Mechanism, Model)> {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../validation-data/data/f1683-c3mechcore");
    let read = |f: &str| std::fs::read_to_string(d.join(f)).ok();
    let files = read("C3MechCoreV4.2.0_IC.MECH")
        .zip(read("C3MechCoreV4.2.0.THERM"))
        .zip(read("C3MechCoreV4.2.0.TRAN"));
    let ((m, thermo), tr) = files.or_else(|| data_gate::missing("C3MechCore 4.2.0"))?;
    let m = Mechanism::from_chemkin(&m, Some(&thermo)).expect("C3MechCore");
    let model = Model::Mixture(Transport::from_text(&m, &tr).expect("C3MechCore transport"));
    Some((m, model))
}

/// Mass fractions from shares by mole.
fn mixture(m: &Mechanism, list: &[(&str, f64)]) -> Vec<f64> {
    let mut x = vec![0.0; m.species.len()];
    for (n, v) in list {
        x[m.species_index(n).unwrap()] = *v;
    }
    m.x_to_y(&x)
}

#[test]
fn m1_the_propane_mechanism_is_read_whole() {
    let Some((m, _)) = c3() else { return };
    let tables = m.reactions.iter().filter(|r| !r.plog.is_empty()).count();
    let worst = m.max_element_imbalance();
    let found = (m.species.len(), m.reactions.len(), tables);
    println!("M1 species, reactions, tables {found:?}, imbalance {worst:e}");
    assert_eq!(found, (118, 1020, 215));
    assert!(worst <= 1e-6, "{worst:e}");
}

/// Propane and air of FFCM-2 (percent by mole), its measured speed and uncertainty in cm/s.
fn propane_speed(atm: f64, t: f64, x: [f64; 3], measured: f64, limit: f64) {
    let Some((m, model)) = c3() else { return };
    let fresh = Fresh {
        p: atm * P_STD,
        t,
        y: mixture(&m, &[("C3H8", x[0]), ("O2", x[1]), ("N2", x[2])]),
    };
    let start = Instant::now();
    let f = solve(&m, &model, &fresh, &FlameOptions::default()).unwrap();
    let s = 100.0 * f.speed();
    println!(
        "M2 {atm} atm, {t} K, C3H8 {} percent: {s} cm/s, measured {measured} +- {limit}; T_b {} K, nodes {}, steps {}; M4 {:.1} s",
        x[0],
        f.t_burnt(),
        f.x.len(),
        f.time_steps,
        start.elapsed().as_secs_f64()
    );
    assert!(
        (s - measured).abs() <= limit,
        "{s} cm/s, measured {measured} +- {limit}"
    );
}

const LEAN: [f64; 3] = [3.25, 20.33, 76.42];
const FAST: [f64; 3] = [4.42, 20.08, 75.50];
const RICH: [f64; 3] = [5.18, 19.92, 74.90];

#[test]
fn m2_propane_at_1_atm_ratio_0_8() {
    propane_speed(1.0, 298.0, LEAN, 29.35, 2.10);
}

#[test]
fn m2_propane_at_1_atm_ratio_1_1() {
    propane_speed(1.0, 298.0, FAST, 41.64, 2.09);
}

#[test]
#[ignore = "known miss of ADR 1767, amendment 2: 35.68 cm/s against 33.28 +- 2.10"]
fn m2_propane_at_1_atm_ratio_1_3_known_miss() {
    propane_speed(1.0, 298.0, RICH, 33.28, 2.10);
}

#[test]
#[ignore = "known miss of ADR 1767, amendment 2: 20.82 cm/s against 16.33 +- 2.0"]
fn m2_propane_at_5_atm_ratio_0_8_known_miss() {
    propane_speed(5.0, 300.0, LEAN, 16.33, 2.0);
}

#[test]
#[ignore = "known miss of ADR 1767, amendment 2: 29.51 cm/s against 25.57 +- 2.0"]
fn m2_propane_at_5_atm_ratio_1_1_known_miss() {
    propane_speed(5.0, 300.0, FAST, 25.57, 2.0);
}

#[test]
fn m2_propane_at_5_atm_ratio_1_3() {
    propane_speed(5.0, 300.0, RICH, 20.51, 2.0);
}

/// Burcat and others (1971) as listed by FFCM-2: T in K, p in atm, C3H8 and O2 in percent, delay in us, factor.
const DELAYS: [[f64; 6]; 22] = [
    [1352.0, 9.48, 3.22, 16.10, 120.0, 1.43],
    [1262.0, 8.27, 3.22, 16.10, 411.0, 1.36],
    [1442.0, 2.50, 1.60, 8.00, 194.0, 1.53],
    [1355.0, 2.25, 1.60, 8.00, 459.0, 1.58],
    [1436.0, 8.20, 0.48, 2.40, 167.0, 1.54],
    [1373.0, 7.63, 0.48, 2.40, 406.0, 1.58],
    [1364.0, 9.08, 1.60, 8.00, 190.0, 1.53],
    [1326.0, 8.64, 1.60, 8.00, 280.0, 1.52],
    [1339.0, 10.42, 3.85, 19.23, 130.0, 1.42],
    [1235.0, 8.89, 3.85, 19.23, 420.0, 1.33],
    [1476.0, 8.12, 0.80, 8.00, 62.0, 1.51],
    [1346.0, 6.96, 0.80, 8.00, 256.0, 1.57],
    [1506.0, 7.85, 0.84, 2.10, 203.0, 1.46],
    [1432.0, 7.23, 0.84, 2.10, 384.0, 1.50],
    [1456.0, 7.27, 0.41, 4.10, 109.0, 1.52],
    [1372.0, 6.60, 0.41, 4.10, 308.0, 1.58],
    [1475.0, 8.46, 1.60, 4.00, 208.0, 1.48],
    [1396.0, 7.70, 1.60, 4.00, 407.0, 1.51],
    [1376.0, 8.43, 0.41, 16.40, 64.0, 1.49],
    [1287.0, 7.51, 0.41, 16.40, 211.0, 1.49],
    [1395.0, 9.00, 0.80, 16.00, 74.0, 1.51],
    [1340.0, 8.41, 0.80, 16.00, 140.0, 1.51],
];

/// Time of the steepest rise of pressure at constant volume, s: the largest `dp/dt` over the accepted steps.
fn delay(m: &Mechanism, t: f64, p: f64, y: &[f64]) -> f64 {
    let mut y0 = vec![t];
    y0.extend(y);
    let kind = BatchKind::ConstantVolume;
    let stop = Stop::AfterIgnition { rise: 200.0 };
    let tr = run_batch(m, kind, Energy::Adiabatic, p, &y0, 0.02, Tol::default(), stop).unwrap();
    assert!(tr.last()[0] > t + 200.0, "no ignition within 20 ms at {t} K");
    let rho = p * m.mean_w(y) / (R_GAS * t);
    let mut best = (0.0, 0.0);
    let mut f = vec![0.0; y0.len()];
    // p = rho R T sum(Y/W)
    let moles = |y: &[f64]| -> f64 { m.species.iter().zip(y).map(|(s, y)| y / s.w).sum() };
    for (time, s) in tr.t.iter().zip(&tr.state) {
        batch_rhs(m, kind, Energy::Adiabatic, rho, s, &mut f);
        let dp = rho * R_GAS * (f[0] * moles(&s[1..]) + s[0] * moles(&f[1..]));
        if dp > best.0 {
            best = (dp, *time);
        }
    }
    best.1
}

/// How many of the 22 delays lie inside their factor, and the geometric mean of computed over measured.
fn delays() -> Option<(usize, f64)> {
    let (m, _) = c3()?;
    let (mut inside, mut sum) = (0, 0.0);
    let start = Instant::now();
    for [t, atm, fuel, o2, measured, factor] in DELAYS {
        let y = mixture(&m, &[("C3H8", fuel), ("O2", o2), ("AR", 100.0 - fuel - o2)]);
        let us = 1e6 * delay(&m, t, atm * P_STD, &y);
        let ratio = us / measured;
        let ok = ratio.max(1.0 / ratio) <= factor;
        println!("M3 {t} K, {atm} atm, C3H8 {fuel}, O2 {o2}: {us:.1} us, measured {measured}, ratio {ratio:.3}, factor {factor}, inside {ok}");
        inside += ok as usize;
        sum += ratio.ln();
    }
    let n = DELAYS.len() as f64;
    let mean = (sum / n).exp();
    let each = start.elapsed().as_secs_f64() / n;
    println!("M3 {inside} of {n} inside, geometric mean of the ratios {mean:.3}; M4 {each:.2} s for one delay");
    Some((inside, mean))
}

#[test]
fn m3_the_mean_of_the_ignition_delays_of_propane() {
    let Some((_, mean)) = delays() else { return };
    assert!((1.0 / 1.22..=1.22).contains(&mean), "geometric mean {mean}");
}

#[test]
#[ignore = "known miss of ADR 1767, amendment 2: 17 of 22 inside their factor, 18 registered"]
fn m3_single_ignition_delays_of_propane_known_miss() {
    let Some((inside, _)) = delays() else { return };
    assert!(inside >= 18, "{inside} of 22 inside their factor");
}
