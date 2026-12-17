//! ADR 1202 (F-054): the published one-step methane mechanism (orders by `FORD`) read by the CHEMKIN reader, and its
//! complete-combustion temperature in a constant-pressure adiabatic batch reactor against the same NASA-7 polynomials,
//! NIST-JANAF and the published value (Marzouk 2023, Table III). The limits are those registered in ADR 1202 before any
//! of these checks was run. The GRI-Mech 3.0 thermo and the JANAF tables are fetched data, read at run time; the tests
//! that need them skip when they are absent.

use rcfd_reactor::json::{from_json, to_json};
use rcfd_reactor::mech::{Kind, Mechanism, Species, P_STD, R_GAS};
use rcfd_reactor::reactors::*;
use rcfd_reactor::toy;
use std::path::PathBuf;

/// The mechanism of S9 of ADR 1201 (arXiv:2307.04286, p. 5, Eq. 17 and 18, citing Westbrook and Dryer 1984), N2 and AR inert.
const MECH: &str = "ELEMENTS C H O N AR END
SPECIES CH4 O2 CO2 H2O N2 AR END
REACTIONS KJOULES/MOLE
CH4 + 2O2 => CO2 + 2H2O  1.3E9 0.0 202.506
FORD /CH4 -0.3/
FORD /O2 1.3/
END
";

const T_PUBLISHED: f64 = 2330.55; // Marzouk (2023), Table III p. 11441, GRI-Mech 3.0 thermo, air of Eq. 5
const T_CEARUN: f64 = 2326.35; // the same table, CEARUN (other air and thermo; recorded, not checked)
const BAND: f64 = 4.20; // the same table: spread of the two complete-combustion values
const N2: f64 = 2.0 * 78.0 / 21.0; // Eq. 5, p. 11439: N2/O2/Ar 78/21/1 by mole
const AR: f64 = 2.0 / 21.0;

fn no_fords(text: &str) -> String {
    text.lines()
        .filter(|l| !l.starts_with("FORD"))
        .map(|l| format!("{l}\n"))
        .collect()
}

/// One entry of `toy::thermo_text`: `(name, atoms, cp/R, h0 K, s0)`.
type ToyEntry = (&'static str, Vec<(&'static str, f64)>, f64, f64, f64);

/// Constant-`cp` toy thermo (B0 of ADR 1202). No data of a published mechanism.
fn toy_entries() -> Vec<ToyEntry> {
    vec![
        ("CH4", vec![("C", 1.0), ("H", 4.0)], 4.0, 0.0, 4.0),
        ("O2", vec![("O", 2.0)], 3.5, 0.0, 4.0),
        ("CO2", vec![("C", 1.0), ("O", 2.0)], 5.0, -48000.0, 4.0),
        ("H2O", vec![("H", 2.0), ("O", 1.0)], 4.0, -29000.0, 4.0),
        ("N2", vec![("N", 2.0)], 3.5, 0.0, 4.0),
        ("AR", vec![("AR", 1.0)], 2.5, 0.0, 4.0),
    ]
}

fn toy_mech(text: &str) -> Result<Mechanism, String> {
    Mechanism::from_chemkin(text, Some(&toy::thermo_text(&toy_entries()))).map_err(|e| e.to_string())
}

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../validation-data/data")
}

fn idx(m: &Mechanism, n: &str) -> usize {
    m.species_index(n).unwrap()
}

/// State `[T, Y..]` from mole numbers.
fn state(m: &Mechanism, moles: &[(&str, f64)], t: f64) -> Vec<f64> {
    let mut x = vec![0.0; m.species.len()];
    for (n, v) in moles {
        x[idx(m, n)] = *v;
    }
    let mut s = vec![t];
    s.extend(m.x_to_y(&x));
    s
}

/// Largest relative drift of each element and largest `|sum Y - 1|` over a trajectory.
fn invariants(m: &Mechanism, tr: &Trajectory) -> (f64, f64) {
    let e0 = m.element_mass_fractions(&tr.state[0][1..]);
    let (mut de, mut ds) = (0.0_f64, 0.0_f64);
    for s in &tr.state {
        let e = m.element_mass_fractions(&s[1..]);
        for j in 0..e.len() {
            if e0[j] != 0.0 {
                de = de.max(((e[j] - e0[j]) / e0[j]).abs());
            }
        }
        ds = ds.max((s[1..].iter().sum::<f64>() - 1.0).abs());
    }
    (de, ds)
}

fn tol() -> Tol {
    Tol {
        rtol: 1e-10,
        atol_t: 1e-8,
        atol_y: 1e-14,
    }
}

const REACTANTS: [(&str, f64); 4] = [("CH4", 1.0), ("O2", 2.0), ("N2", N2), ("AR", AR)];
const PRODUCTS: [(&str, f64); 4] = [("CO2", 1.0), ("H2O", 2.0), ("N2", N2), ("AR", AR)];
const HALF: [(&str, f64); 6] = [
    ("CH4", 0.5),
    ("O2", 1.0),
    ("CO2", 0.5),
    ("H2O", 1.0),
    ("N2", N2),
    ("AR", AR),
];

fn run_to_completion(m: &Mechanism, s0: &[f64]) -> Trajectory {
    let tr = run_batch(
        m,
        BatchKind::ConstantPressure,
        Energy::Adiabatic,
        P_STD,
        s0,
        1.0,
        tol(),
        Stop::EndTime,
    )
    .unwrap();
    let end = tr.last();
    let (yf, yo) = (end[1 + idx(m, "CH4")], end[1 + idx(m, "O2")]);
    // guard of the run, not a check of the rate (ADR 1202 finding 4)
    assert!(
        yf.abs() <= 1e-10 && yo.abs() <= 1e-10,
        "not complete: Y_CH4 {yf:e}, Y_O2 {yo:e}"
    );
    tr
}

// ------------------------------------------------------------------------------------------------ A1 .. A4, no data

#[test]
fn a1_reader_reads_the_one_step_mechanism() {
    let m = toy_mech(MECH).unwrap();
    let names: Vec<&str> = m.species.iter().map(|s| s.name.as_str()).collect();
    let r = &m.reactions[0];
    let (f, o, c, w) = (idx(&m, "CH4"), idx(&m, "O2"), idx(&m, "CO2"), idx(&m, "H2O"));
    let ta = 202_506.0 / R_GAS;
    let rel = (r.arr[2] - ta).abs() / ta;
    println!(
        "A1 species {names:?}, reactions {}, reversible {}, kind {:?}, orders {:?}, arr {:?}, Ta rel {rel:.2e}",
        m.reactions.len(),
        r.reversible,
        r.kind,
        r.orders,
        r.arr
    );
    assert_eq!(names, ["CH4", "O2", "CO2", "H2O", "N2", "AR"]);
    assert_eq!(m.reactions.len(), 1);
    assert!(!r.reversible);
    assert_eq!(r.kind, Kind::Elementary);
    assert_eq!(r.reactants, vec![(f, 1.0), (o, 2.0)]);
    assert_eq!(r.products, vec![(c, 1.0), (w, 2.0)]);
    assert_eq!(r.orders, vec![(f, -0.3), (o, 1.3)]);
    assert_eq!(r.arr[0], 1.3e9);
    assert_eq!(r.arr[1], 0.0);
    assert!(rel <= 1e-12);
    assert_eq!(m.max_element_imbalance(), 0.0);
}

#[test]
fn a2_forward_orders_in_the_rate() {
    // holds for any A: the code's rate against the formula with the numbers the reader stored (ADR 1202 finding 4)
    let m = toy_mech(MECH).unwrap();
    let (f, o) = (idx(&m, "CH4"), idx(&m, "O2"));
    let t = 1500.0;
    let r = &m.reactions[0];
    let q_at = |cf: f64, co: f64| {
        let mut c = vec![1.0; m.species.len()];
        c[f] = cf;
        c[o] = co;
        let mut q = [0.0];
        m.rates_of_progress(t, &c, &mut q);
        q[0]
    };
    let expect = r.arr[0] * (-r.arr[2] / t).exp() * 2.0_f64.powf(-0.3) * 3.0_f64.powf(1.3);
    let q = q_at(2.0, 3.0);
    let rel = (q - expect).abs() / expect;
    let (z1, z2, z3) = (q_at(0.0, 3.0), q_at(-1e-12, 3.0), q_at(2.0, 0.0));
    println!(
        "A2 q {q:.15e} formula {expect:.15e} rel {rel:.2e}; q at c_CH4 = 0, -1e-12, c_O2 = 0: {z1:e} {z2:e} {z3:e}"
    );
    assert!(rel <= 1e-12);
    assert_eq!((z1, z2, z3), (0.0, 0.0, 0.0));
}

#[test]
fn a3_json_keeps_the_orders() {
    let m = toy_mech(MECH).unwrap();
    let back = from_json(&to_json(&m)).unwrap();
    let plain = to_json(&toy_mech(&no_fords(MECH)).unwrap());
    let has_key = plain["reactions"][0].get("orders").is_some();
    println!(
        "A3 round trip equal {}, orders {:?}; JSON without FORD has key orders: {has_key}",
        back == m,
        back.reactions[0].orders
    );
    assert!(back == m);
    assert!(!has_key);
}

#[test]
fn a4_reader_negative_controls() {
    let m = toy_mech(&no_fords(MECH)).unwrap();
    let a = 1.3e9 * 1e-12;
    let rel = (m.reactions[0].arr[0] - a).abs() / a;
    let unknown = toy_mech(&MECH.replace("FORD /O2 1.3/", "FORD /XX 1.0/"));
    let reversible = toy_mech(&MECH.replace("=>", "<=>"));
    let no_number = toy_mech(&MECH.replace("FORD /CH4 -0.3/", "FORD /CH4/"));
    println!(
        "A4 without FORD: orders {:?}, arr[0] {:e} (rel {rel:.2e}); unknown {unknown:?}; reversible {reversible:?}; no number {no_number:?}",
        m.reactions[0].orders, m.reactions[0].arr[0]
    );
    assert!(m.reactions[0].orders.is_empty());
    assert!(rel <= 1e-12);
    assert!(unknown.is_err() && reversible.is_err() && no_number.is_err());
}

// ------------------------------------------------------------------------------------------------ B0, E0, no data

#[test]
fn b0_toy_complete_combustion_closed_form() {
    let m = toy_mech(MECH).unwrap();
    let e = toy_entries();
    let coef = |n: &str| e.iter().find(|x| x.0 == n).map(|x| (x.2, x.3)).unwrap();
    let t0 = 1500.0;
    let sum = |mix: &[(&str, f64)], f: &dyn Fn((f64, f64)) -> f64| mix.iter().map(|(n, v)| v * f(coef(n))).sum::<f64>();
    // h = R (a1 T + h0) per mole, constant cp: the enthalpy balance is linear in T
    let closed =
        (sum(&REACTANTS, &|(a1, h0)| a1 * t0 + h0) - sum(&PRODUCTS, &|(_, h0)| h0)) / sum(&PRODUCTS, &|(a1, _)| a1);
    let tr = run_to_completion(&m, &state(&m, &REACTANTS, t0));
    let t_end = tr.last()[0];
    let rel = (t_end - closed).abs() / closed;
    let (de, ds) = invariants(&m, &tr);
    println!("B0 T_end {t_end:.9} K, closed form {closed:.9} K, rel {rel:.3e}; E0 element drift {de:.3e}, sum Y {ds:.3e}; steps {}", tr.t.len());
    assert!(rel <= 1e-6, "B0");
    assert!(de <= 1e-12, "E0 element");
    assert!(ds <= 1e-12, "E0 sum");
}

// ------------------------------------------------------------------------------------------------ B1 .. D1, fetched data

/// NASA-7 enthalpy (J/mol) and heat capacity of a species, evaluated here from its stored coefficients.
fn h_cp(s: &Species, t: f64) -> (f64, f64) {
    assert!(s.nasa9.is_none());
    let a = if t < s.t_mid { &s.low } else { &s.high };
    let h = R_GAS * t * (a[0] + t * (a[1] / 2.0 + t * (a[2] / 3.0 + t * (a[3] / 4.0 + t * a[4] / 5.0))) + a[5] / t);
    let cp = R_GAS * (a[0] + t * (a[1] + t * (a[2] + t * (a[3] + t * a[4]))));
    (h, cp)
}

/// Temperature at which `mix` has the enthalpy `h` (J per the moles of `mix`), Newton.
fn newton(m: &Mechanism, mix: &[(&str, f64)], h: f64, mut t: f64) -> f64 {
    for _ in 0..100 {
        let (hh, cp) = mix.iter().fold((0.0, 0.0), |(a, b), (n, v)| {
            let (h1, c1) = h_cp(&m.species[idx(m, n)], t);
            (a + v * h1, b + v * c1)
        });
        let dt = (hh - h) / cp;
        t -= dt;
        if dt.abs() < 1e-10 {
            return t;
        }
    }
    panic!("Newton did not converge");
}

fn enthalpy(m: &Mechanism, mix: &[(&str, f64)], t: f64) -> f64 {
    mix.iter().map(|(n, v)| v * h_cp(&m.species[idx(m, n)], t).0).sum()
}

/// NIST-JANAF table rows `(T, H-H(Tr), delta-f H)` in K and kJ/mol (columns 1, 5, 6 of the .txt tables).
fn janaf(file: &str) -> Option<Vec<(f64, f64, f64)>> {
    let text = std::fs::read_to_string(data().join("f054-nist-janaf-ch4-air-products").join(file)).ok()?;
    let rows = text
        .lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.split('\t').collect();
            Some((
                p.first()?.trim().parse().ok()?,
                p.get(4)?.trim().parse().ok()?,
                p.get(5)?.trim().parse().ok()?,
            ))
        })
        .collect();
    Some(rows)
}

/// Complete-combustion temperature of the same mixture from NIST-JANAF: delta-f H at 298.15 K, H - H(298.15)
/// interpolated linearly between table rows, Ar as a monatomic ideal gas, 5/2 R (T - 298.15). Also the bracketing rows.
fn janaf_t_ad() -> Option<(f64, (f64, f64))> {
    let tab = |f: &str| janaf(f);
    let (ch4, co2, h2o, n2) = (
        tab("C-067.txt")?,
        tab("C-095.txt")?,
        tab("H-064.txt")?,
        tab("N-023.txt")?,
    );
    tab("O-029.txt")?; // O2 is a reactant at 298.15 K only: delta-f H 0, H - H(Tr) 0
    let dfh = |t: &[(f64, f64, f64)]| t.iter().find(|r| r.0 == 298.15).unwrap().2;
    let dh = |t: &[(f64, f64, f64)], x: f64| {
        let i = t.iter().position(|r| r.0 >= x).unwrap();
        let (a, b) = (t[i - 1], t[i]);
        a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0)
    };
    let h_r = dfh(&ch4);
    let h_p = |t: f64| {
        dfh(&co2)
            + dh(&co2, t)
            + 2.0 * (dfh(&h2o) + dh(&h2o, t))
            + N2 * dh(&n2, t)
            + AR * 2.5 * R_GAS * (t - 298.15) / 1000.0
    };
    let (mut lo, mut hi) = (2000.0, 2600.0);
    while hi - lo > 1e-9 {
        let mid = 0.5 * (lo + hi);
        if h_p(mid) > h_r {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    let t = 0.5 * (lo + hi);
    let i = co2.iter().position(|r| r.0 >= t).unwrap();
    Some((t, (co2[i - 1].0, co2[i].0)))
}

#[test]
fn bcde_gri_one_step_complete_combustion() {
    let Ok(thermo) = std::fs::read_to_string(data().join("gri-mech-30").join("berkeley-thermo30.dat")) else {
        return println!("BCDE skipped: GRI-Mech data not fetched");
    };
    let m = Mechanism::from_chemkin(MECH, Some(&thermo)).unwrap();
    let h0 = enthalpy(&m, &REACTANTS, 298.15);
    let t_newton = newton(&m, &PRODUCTS, h0, 2000.0);
    let t0 = newton(&m, &HALF, h0, 1200.0);
    let tr = run_to_completion(&m, &state(&m, &HALF, t0));
    let t_end = tr.last()[0];
    let b1 = (t_end - t_newton).abs() / t_newton;
    let (e1, e2) = invariants(&m, &tr);
    let d1 = (t_end - T_PUBLISHED).abs();
    let air376 = [("CH4", 1.0), ("O2", 2.0), ("N2", 7.52)];
    let t376 = newton(
        &m,
        &[("CO2", 1.0), ("H2O", 2.0), ("N2", 7.52)],
        enthalpy(&m, &air376, 298.15),
        2000.0,
    );
    let n1 = (t376 - T_PUBLISHED).abs();
    let jan = janaf_t_ad();
    println!(
        "BCDE T0 {t0:.6} K, steps {}; B1 T_end {t_end:.6} K, Newton {t_newton:.6} K, rel {b1:.3e}; E1 element drift {e1:.3e}; E2 sum Y {e2:.3e}",
        tr.t.len()
    );
    println!("BCDE D1 |T_end - {T_PUBLISHED}| = {d1:.4} K; T_end - {T_CEARUN} (CEARUN, recorded) = {:.4} K; N1 3.76 N2 air {t376:.4} K, |T - {T_PUBLISHED}| = {n1:.4} K", t_end - T_CEARUN);
    let c1 = jan.map(|(tj, rows)| {
        let c1 = (t_end - tj).abs();
        println!(
            "BCDE C1 T_JANAF {tj:.4} K (rows {} and {} K), |T_end - T_JANAF| = {c1:.4} K",
            rows.0, rows.1
        );
        c1
    });
    if c1.is_none() {
        println!("BCDE C1 skipped: JANAF tables not fetched");
    }
    assert!(b1 <= 1e-6, "B1");
    assert!(e1 <= 1e-12, "E1");
    assert!(e2 <= 1e-12, "E2");
    assert!(c1.is_none_or(|c| c <= BAND), "C1");
    assert!(d1 <= BAND, "D1");
    assert!(n1 > BAND, "N1");
}
