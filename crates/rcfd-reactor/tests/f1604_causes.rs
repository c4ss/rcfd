//! ADR 1689, addendum 1 (F-1604): what makes the flat flame differ from other codes and from measurements. The limits and the
//! reading of a miss are registered there. All checks need the mechanisms and the reference that
//! `validation-data/f1604_reference_flames.py` computes with Cantera, and skip without them. K0 to K2 are in
//! `f1604_flame_against_other_codes.rs`.

use rcfd_reactor::flame::*;
use rcfd_reactor::flame_table::fresh_mixture;
use rcfd_reactor::mech::{Mechanism, P_STD, R_GAS};
use rcfd_reactor::transport::Transport;
use serde_json::Value;
use std::path::PathBuf;

#[path = "../../rcfd-io/tests/data_gate/mod.rs"]
mod data_gate;

const AIR: [(&str, f64); 2] = [("O2", 0.21), ("N2", 0.79)];
const BAR: f64 = 1e5;

type Loaded = (Mechanism, Model, Value);

fn load(name: &str, dir: &str, files: [&str; 3]) -> Option<Loaded> {
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../validation-data/data");
    let read = |f: String| std::fs::read_to_string(data.join(f)).ok();
    let all = files.map(|f| read(format!("{dir}/{f}")));
    let [Some(kin), Some(thermo), Some(tran)] = all else {
        return data_gate::missing(name);
    };
    let reference = read("f1604-reference/reference.json".into()).or_else(|| data_gate::missing("F-1604 reference"))?;
    let m = Mechanism::from_chemkin(&kin, Some(&thermo)).expect(name);
    let model = Model::Mixture(Transport::from_text(&m, &tran).expect(name));
    Some((m, model, serde_json::from_str(&reference).unwrap()))
}

fn gri() -> Option<Loaded> {
    let files = [
        "berkeley-grimech30.dat",
        "berkeley-thermo30.dat",
        "berkeley-transport.dat",
    ];
    load("GRI-Mech 3.0", "gri-mech-30", files)
}

fn c3() -> Option<Loaded> {
    let files = [
        "C3MechCoreV4.2.0_IC.MECH",
        "C3MechCoreV4.2.0.THERM",
        "C3MechCoreV4.2.0.TRAN",
    ];
    load("C3MechCore 4.2.0", "f1683-c3mechcore", files)
}

fn premixed(m: &Mechanism, fuel: &str, p: f64, phi: f64) -> Fresh {
    fresh_mixture(m, &[(fuel, 1.0)], &AIR, p, 300.0, phi, 0.0).unwrap()
}

/// The propane mixtures of ADR 1767.
fn propane(m: &Mechanism, atm: f64, phi: f64) -> Fresh {
    let list = if phi == 0.8 {
        [3.25, 20.33, 76.42]
    } else if phi == 1.1 {
        [4.42, 20.08, 75.50]
    } else {
        [5.18, 19.92, 74.90]
    };
    let mut x = vec![0.0; m.species.len()];
    for (n, v) in ["C3H8", "O2", "N2"].iter().zip(list) {
        x[m.species_index(n).unwrap()] = v;
    }
    let t = if atm == 1.0 { 298.0 } else { 300.0 };
    Fresh {
        p: atm * P_STD,
        t,
        y: m.x_to_y(&x),
    }
}

/// Our speeds against the reference with the same transport model; `limit(reference)` in cm/s. All rows are printed first.
fn against(what: &str, (m, model, reference): &Loaded, rows: &[(String, Fresh)], limit: impl Fn(f64) -> f64) {
    let mut missed = Vec::new();
    for (name, fresh) in rows {
        let r = &reference["flames"][name];
        let s = 100.0 * solve(m, model, fresh, &FlameOptions::default()).unwrap().speed();
        let Some(same) = r["mix"]["speed"].as_f64() else {
            missed.push(format!("{name}: no reference, {}", r["mix"]));
            continue;
        };
        let met = (s - same).abs() <= limit(same);
        println!(
            "{what} {name}: rcfd {s:.3} cm/s, same model {same:.3}, difference {:+.3}, limit {:.3}, met {met}; multicomponent {}, with thermal diffusion {}",
            s - same,
            limit(same),
            r["multi"]["speed"],
            r["multi+soret"]["speed"]
        );
        if !met {
            missed.push(name.clone());
        }
        if let Some(fine) = r["mix fine"]["speed"].as_f64() {
            println!(
                "K13 {name}: fine {fine:.3} cm/s on {} nodes, rcfd {:+.3}",
                r["mix fine"]["nodes"],
                s - fine
            );
            if (s - fine).abs() > limit(fine) {
                missed.push(format!("{name} (fine)"));
            }
        }
    }
    assert!(missed.is_empty(), "{what}: missed {missed:?}");
}

#[test]
fn k1_k4_methane_against_the_same_model() {
    let Some(l) = gri() else { return };
    let row = |n: &str, p, phi| (format!("CH4 {n} {phi}"), premixed(&l.0, "CH4", p, phi));
    let mut rows: Vec<_> = [0.8, 1.2, 1.4, 1.45].map(|r| row("1bar", BAR, r)).into();
    rows.extend([0.8, 1.1, 1.3].map(|r| row("5atm", 5.0 * P_STD, r)));
    against("K4", &l, &rows, |_| 0.45);
}

#[test]
fn k4_propane_against_the_same_model() {
    let Some(l) = c3() else { return };
    let mut rows = Vec::new();
    for atm in [1.0, 5.0] {
        for phi in [0.8, 1.1, 1.3] {
            rows.push((format!("C3H8 {atm}atm {phi}"), propane(&l.0, atm, phi)));
        }
    }
    against("K4", &l, &rows, |_| 0.45);
}

const HYDROGEN: [(f64, f64); 4] = [(1.0, 1.0), (1.0, 2.0), (5.0, 1.0), (1.0, 0.6)];

fn hydrogen_against_the_same_model(states: &[(f64, f64)]) {
    let Some(l) = gri() else { return };
    let row = |&(atm, phi): &(f64, f64)| {
        let fresh = premixed(&l.0, "H2", atm * P_STD, phi);
        (format!("H2 {atm}atm {phi:?}"), fresh)
    };
    against("K5", &l, &states.iter().map(row).collect::<Vec<_>>(), |s| 0.015 * s);
}

#[test]
fn k5_hydrogen_against_the_same_model() {
    hydrogen_against_the_same_model(&HYDROGEN[..3]);
}

#[test]
#[ignore = "known miss of ADR 1689, addendum 3: 83.16 against 80.31 cm/s, 3.5 percent, limit 1.5"]
fn k5_hydrogen_at_ratio_0_6_known_miss() {
    hydrogen_against_the_same_model(&HYDROGEN[3..]);
}

/// K6: our run of Cantera against its published speeds, read from source B of ADR 1689.
#[test]
#[ignore = "known miss of ADR 1689, addenda 2 and 3: version 3.2.0 is 0.21 to 0.67 cm/s above the published 2.3.0, limit 0.2"]
fn k6_the_reference_repeats_published_speeds_known_miss() {
    let Some((_, _, reference)) = gri() else { return };
    let mut met = Vec::new();
    for (phi, published) in [(0.8, 26.86), (1.2, 32.85), (1.4, 13.67), (1.45, 11.44)] {
        let c = reference["flames"][format!("CH4 1bar {phi}")]["mix"]["speed"]
            .as_f64()
            .unwrap_or(f64::NAN);
        println!(
            "K6 {phi}: our run of Cantera {c:.3} cm/s, published {published}, {:+.3}",
            c - published
        );
        met.push((c - published).abs() <= 0.2);
    }
    assert!(!met.contains(&false), "K6 {met:?}");
}

/// The same flame on a domain three times as long, with the old nodes kept.
fn longer(f: &Flame) -> Flame {
    let mut g = f.clone();
    let (first, last) = (f.x[0], f.x[f.x.len() - 1]);
    let mut d = f.x[1] - f.x[0];
    while g.x[0] > 3.0 * first {
        d *= 1.3;
        g.x.insert(0, g.x[0] - d);
        g.t.insert(0, f.t[0]);
        g.y.insert(0, f.y[0].clone());
        g.m.insert(0, f.m[0]);
        g.anchor += 1;
    }
    let n = f.x.len() - 1;
    d = f.x[n] - f.x[n - 1];
    while g.x[g.x.len() - 1] < 3.0 * last {
        d *= 1.3;
        g.x.push(g.x[g.x.len() - 1] + d);
        g.t.push(f.t[n]);
        g.y.push(f.y[n].clone());
        g.m.push(f.m[n]);
    }
    g
}

/// K7 and K8 for one flame: the speed over the grid and over the length of the domain.
fn grid_and_domain(name: &str, m: &Mechanism, model: &Model, fresh: &Fresh, twice: bool) {
    let o = FlameOptions::default();
    let f = solve(m, model, fresh, &o).unwrap();
    let h = halved(m, model, &f, &o).unwrap();
    let share = |g: &Flame| g.speed() / f.speed() - 1.0;
    println!(
        "K7 {name}: {} nodes {:.4} cm/s, {} nodes {:+.3e}",
        f.x.len(),
        100.0 * f.speed(),
        h.x.len(),
        share(&h)
    );
    if twice {
        let q = halved(m, model, &h, &o).unwrap();
        println!("K7 {name}: {} nodes {:+.3e}", q.x.len(), share(&q));
    }
    let l = solve_on(m, model, &longer(&f), &o).unwrap();
    let ends = |g: &Flame| (g.x[0], g.x[g.x.len() - 1]);
    println!("K8 {name}: from {:?} to {:?} m, {:+.3e}", ends(&f), ends(&l), share(&l));
    assert!(share(&h).abs() <= 5e-3, "K7 {name}");
    assert!(share(&l).abs() <= 2e-3, "K8 {name}");
}

#[test]
fn k7_k8_methane_over_the_grid_and_the_domain() {
    let Some((m, model, _)) = gri() else { return };
    for atm in [1.0, 5.0] {
        let fresh = premixed(&m, "CH4", atm * P_STD, 0.8);
        grid_and_domain(&format!("CH4 {atm} atm 0.8"), &m, &model, &fresh, true);
    }
}

#[test]
fn k7_k8_propane_at_1_atm_over_the_grid_and_the_domain() {
    let Some((m, model, _)) = c3() else { return };
    grid_and_domain("C3H8 1 atm 0.8", &m, &model, &propane(&m, 1.0, 0.8), false);
}

#[test]
fn k7_k8_propane_at_5_atm_over_the_grid_and_the_domain() {
    let Some((m, model, _)) = c3() else { return };
    grid_and_domain("C3H8 5 atm 0.8", &m, &model, &propane(&m, 5.0, 0.8), false);
}

/// K13 and K14: our hydrogen flames from a better first speed, over the grid, and against the reference on its fine grid.
fn hydrogen_from_a_better_start(states: &[(f64, f64)]) {
    let Some((m, model, reference)) = gri() else { return };
    let o = FlameOptions {
        speed_guess: 2.5,
        ..FlameOptions::default()
    };
    let mut missed = Vec::new();
    for &(atm, phi) in states {
        let name = format!("H2 {atm}atm {phi:?}");
        let f = match solve(&m, &model, &premixed(&m, "H2", atm * P_STD, phi), &o) {
            Ok(f) => f,
            Err(e) => {
                println!("K14 {name}: {e}");
                missed.push(name);
                continue;
            }
        };
        let h = halved(&m, &model, &f, &o).unwrap();
        let grid = h.speed() / f.speed() - 1.0;
        let r = &reference["flames"][&name];
        let fine = r["mix fine"]["speed"].as_f64().unwrap_or(f64::NAN);
        let d = 100.0 * f.speed() / fine - 1.0;
        println!(
            "K14 {name}: rcfd {:.3} cm/s on {} nodes, halved {grid:+.2e}; K13 reference {}, fine {}, rcfd against fine {d:+.4}",
            100.0 * f.speed(),
            f.x.len(),
            r["mix"]["speed"],
            r["mix fine"]
        );
        if grid.abs() > 5e-3 || d.is_nan() || d.abs() > 0.015 {
            missed.push(name);
        }
    }
    assert!(missed.is_empty(), "K13, K14 missed {missed:?}");
}

#[test]
fn k13_k14_hydrogen_from_a_better_start() {
    hydrogen_from_a_better_start(&HYDROGEN[..3]);
}

#[test]
#[ignore = "known miss of ADR 1689, addendum 3: 83.13 against 81.18 cm/s, 2.4 percent, limit 1.5"]
fn k13_hydrogen_at_ratio_0_6_known_miss() {
    hydrogen_from_a_better_start(&HYDROGEN[3..]);
}

/// K15: the default start finds the flame that it did not find before.
#[test]
fn k15_hydrogen_at_ratio_1_from_the_default_start() {
    let Some((m, model, _)) = gri() else { return };
    let fresh = premixed(&m, "H2", P_STD, 1.0);
    let speed = |o: FlameOptions| solve(&m, &model, &fresh, &o).unwrap().speed();
    let mut o = FlameOptions::default();
    let default = speed(o);
    o.speed_guess = 2.5;
    let better = speed(o);
    println!("K15 default start {default} m/s, from 2.5 m/s {better}");
    assert!((default / better - 1.0).abs() <= 1e-3, "{default} against {better}");
}

/// K9 and K10: single rates and transport properties at the states of the reference.
fn rates_and_properties(key: &str, (m, model, reference): &Loaded) {
    let r = &reference["states"][key];
    let list = |v: &Value| -> Vec<f64> { v.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect() };
    let names: Vec<String> = r["species"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_uppercase())
        .collect();
    assert_eq!(
        names,
        m.species.iter().map(|s| s.name.to_uppercase()).collect::<Vec<_>>()
    );
    assert_eq!(r["equations"].as_array().unwrap().len(), m.reactions.len());
    let n = m.species.len();
    let mut wrong = 0;
    for s in r["states"].as_array().unwrap() {
        let (t, p) = (s["t"].as_f64().unwrap(), s["p"].as_f64().unwrap());
        let c = vec![p / (R_GAS * t) / n as f64; n];
        let mut q = vec![0.0; m.reactions.len()];
        m.rates_of_progress(t, &c, &mut q);
        let (net, size) = (list(&s["net"]), list(&s["size"]));
        let mut e: Vec<(f64, usize)> = (0..q.len())
            .map(|i| ((q[i] - net[i]).abs() / size[i].max(1e-300), i))
            .collect();
        e.sort_by(|a, b| b.0.total_cmp(&a.0));
        let over = e.iter().filter(|e| e.0.is_nan() || e.0 > 1e-3).count();
        wrong += over;
        println!("K9 {key} {t} K {p} Pa: {over} of {} over 1e-3", q.len());
        for (d, i) in e.iter().take(8) {
            let x = &m.reactions[*i];
            println!(
                "   {d:.2e} line {} {} ({:?}, {} pressures)",
                x.line,
                x.equation,
                x.kind,
                x.plog.len()
            );
        }
        let Model::Mixture(tr) = model else { unreachable!() };
        let mut d = vec![0.0; n];
        let l = tr.mixture(t, p, &vec![1.0 / n as f64; n], &mut d);
        let mut e: Vec<(f64, &str)> = d
            .iter()
            .zip(list(&s["d"]))
            .zip(&m.species)
            .map(|((a, b), s)| (a / b - 1.0, &s.name[..]))
            .collect();
        e.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
        let shown = ["H", "H2", "O2", "H2O", "CH4", "C3H8"].map(|k| e.iter().find(|e| e.1 == k).map(|e| (k, e.0)));
        println!(
            "K10 {key} {t} K: conductivity {:+.4}, diffusivities largest {:?}, {shown:?}",
            l / s["lambda"].as_f64().unwrap() - 1.0,
            &e[..5]
        );
    }
    assert_eq!(wrong, 0, "K9 {key}");
}

#[test]
fn k9_k10_rates_and_properties_of_gri_mech() {
    let Some(l) = gri() else { return };
    rates_and_properties("gri", &l);
}

#[test]
fn k9_k10_rates_and_properties_of_c3mechcore() {
    let Some(l) = c3() else { return };
    rates_and_properties("c3", &l);
}
