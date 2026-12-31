//! ADR 1785 (F-1730): the split of the three stages, the derivatives from the rate laws and the sparse factors.

use rcfd_reactor::mech::{Mechanism, P_STD, R_GAS};
use rcfd_reactor::ode::{radau_a, Linear};
use rcfd_reactor::reactors::*;
use rcfd_reactor::sparse::SparseBatch;
use rcfd_reactor::toy;
use std::time::Instant;

mod f1730_runs;
use f1730_runs::*;

const KINDS: [BatchKind; 2] = [BatchKind::ConstantVolume, BatchKind::ConstantPressure];

/// A small mechanism with every form of a rate; `D` weighs twice as much as the others.
fn every_form() -> Mechanism {
    let text = "ELEMENTS X/20.0/ END\nSPECIES A B C D N END\nREACTIONS\n\
        A + C <=> B + C  3.0E12 0.3 8000.0\n\
        A + M => B + M  2.0E15 -0.5 3000.0\nB/2.5/ C/0.0/\n\
        2A + M <=> D + M  1.0E16 0.0 1000.0\nREV / 4.0E13 0.0 9000.0 /\nD/3.0/\n\
        B (+M) <=> C (+M)  1.0E13 0.1 9000.0\nLOW / 5.0E17 -0.4 5000.0 /\nTROE / 0.6 100.0 1500.0 4000.0 /\nC/0.3/\n\
        A (+M) => C (+M)  1.0E12 0.0 7000.0\nLOW / 5.0E16 0.0 5000.0 /\nD/2.0/\n\
        C (+B) <=> A (+B)  2.0E12 0.0 6000.0\nLOW / 3.0E17 0.0 4000.0 /\n\
        A + B <=> 2C  1.0E1 0.0 0.0\nPLOG / 0.1 1.0E12 0.5 5000.0 /\nPLOG / 10.0 5.0E13 0.1 9000.0 /\n\
        D => 2B  1.0E8 0.0 2000.0\nFORD / D 0.7 /\n\
        END\n";
    let e = [
        ("A", 1.0, 0.0),
        ("B", 1.0, -1500.0),
        ("C", 1.0, -800.0),
        ("D", 2.0, -2500.0),
        ("N", 1.0, 0.0),
    ];
    let e = e.map(|(n, x, h)| (n, vec![("X", x)], 2.5 + x, h, 4.0));
    Mechanism::from_chemkin(text, Some(&toy::thermo_text(&e))).unwrap()
}

/// Every reaction lists a species twice on one of its sides, as `A + A` and not as `2A`.
fn listed_twice() -> Mechanism {
    let text = "ELEMENTS X/20.0/ END\nSPECIES A B C D N END\nREACTIONS\n\
        A + A <=> B + C  3.0E12 0.3 2000.0\n\
        B + N <=> C + C  2.0E12 0.0 1000.0\n\
        D + M <=> A + A + M  1.0E12 0.0 3000.0\n\
        END\n";
    let e = [
        ("A", 1.0, 0.0),
        ("B", 1.0, -1500.0),
        ("C", 1.0, -800.0),
        ("D", 2.0, -2500.0),
        ("N", 1.0, 0.0),
    ];
    let e = e.map(|(n, x, h)| (n, vec![("X", x)], 2.5 + x, h, 4.0));
    Mechanism::from_chemkin(text, Some(&toy::thermo_text(&e))).unwrap()
}

/// `param` of [`batch_rhs`] for a gas at 2 atm.
fn param(m: &Mechanism, kind: BatchKind, y: &[f64]) -> f64 {
    match kind {
        BatchKind::ConstantPressure => 2.0 * P_STD,
        BatchKind::ConstantVolume => 2.0 * P_STD * m.mean_w(&y[1..]) / (R_GAS * y[0]),
    }
}

const STATES: [[f64; 6]; 2] = [[1300.0, 0.3, 0.2, 0.15, 0.1, 0.25], [900.0, 0.05, 0.4, 0.3, 0.2, 0.05]];

#[test]
fn s1_the_derivatives_follow_the_right_hand_side() {
    follow(&every_form());
}

/// Added by addendum 1 of ADR 1785, after a fault that S1 did not find.
#[test]
fn s1_the_derivatives_of_a_species_listed_twice() {
    follow(&listed_twice());
}

fn follow(m: &Mechanism) {
    let mut worst = 0.0_f64;
    for (kind, energy) in KINDS
        .into_iter()
        .flat_map(|k| [(k, Energy::Adiabatic), (k, Energy::Isothermal)])
    {
        for y in STATES {
            let (n, p) = (y.len(), param(m, kind, &y));
            let j = SparseBatch::new(m, kind, energy, p).derivatives_full(&y);
            let mut d = vec![0.0; n * n];
            for k in 0..n {
                let h = 1e-5 * y[k];
                let side = |s: f64| {
                    let (mut v, mut f) = (y, vec![0.0; n]);
                    v[k] += s * h;
                    batch_rhs(m, kind, energy, p, &v, &mut f);
                    f
                };
                let (a, b) = (side(1.0), side(-1.0));
                (0..n).for_each(|i| d[i * n + k] = (a[i] - b[i]) / (2.0 * h));
            }
            for (i, (x, y)) in j.chunks(n).zip(d.chunks(n)).enumerate() {
                let size = y.iter().fold(1e-300_f64, |a, b| a.max(b.abs()));
                for (k, (a, b)) in x.iter().zip(y).enumerate() {
                    let e = (a - b).abs() / size;
                    if e > 1e-5 {
                        println!("S1 {kind:?} {energy:?}: row {i}, column {k}: {a:e} against {b:e}");
                    }
                    worst = worst.max(e);
                }
            }
        }
    }
    println!("S1 largest difference {worst:e}");
    assert!(worst <= 1e-5, "{worst:e}");
}

#[test]
fn s2_the_split_solution_solves_the_three_stages() {
    let m = every_form();
    let (a, mut worst) = (radau_a(), 0.0_f64);
    for (kind, h) in KINDS.into_iter().flat_map(|k| [(k, 1e-9), (k, 1e-6), (k, 1e-4)]) {
        let y = STATES[0];
        let n = y.len();
        let mut s = SparseBatch::new(&m, kind, Energy::Adiabatic, param(&m, kind, &y));
        let j = s.derivatives_full(&y);
        assert!(s.factor(h));
        let g: Vec<f64> = (0..3 * n).map(|i| ((i * 7 + 3) % 11) as f64 - 5.5).collect();
        let mut x = g.clone();
        s.solve(&mut x);
        for (r, want) in g.iter().enumerate() {
            let terms = (0..3 * n).map(|c| {
                let unit = if r == c { 1.0 } else { 0.0 };
                (unit - h * a[r / n][c / n] * j[(r % n) * n + c % n]) * x[c]
            });
            let (sum, size) = terms.fold((0.0, 0.0_f64), |(s, z), t| (s + t, z.max(t.abs())));
            worst = worst.max((sum - want).abs() / size.max(want.abs()));
        }
    }
    println!("S2 largest residual {worst:e}");
    assert!(worst <= 1e-10, "{worst:e}");
}

/// The chain of ADR 1785: `S0 -> S1 -> ... -> S599`, a catalyst `R` and an inert gas `Z` with the efficiency 3.
fn chain(links: usize) -> Mechanism {
    let mut text = String::from("ELEMENTS X/20.0/ END\nSPECIES\nR Z\n");
    (0..=links).for_each(|k| text.push_str(&format!("S{k}\n")));
    text.push_str("END\nREACTIONS\n");
    for k in 0..links {
        // with 40 percent Z the third body counts 1.8 times the total amount, the catalyst 0.1 times
        text.push_str(&if k % 2 == 0 {
            format!("S{k} + M => S{} + M  1.0E10 0.0 0.0\nZ/3.0/\n", k + 1)
        } else {
            format!("S{k} + R => S{} + R  1.8E11 0.0 0.0\n", k + 1)
        });
    }
    text.push_str("END\n");
    let names: Vec<String> = (0..=links).map(|k| format!("S{k}")).collect();
    let mut e = vec![
        ("R", vec![("X", 1.0)], 3.5, 0.0, 4.0),
        ("Z", vec![("X", 1.0)], 3.5, 0.0, 4.0),
    ];
    e.extend(
        names
            .iter()
            .enumerate()
            .map(|(k, n)| (n.as_str(), vec![("X", 1.0)], 3.5, -20.0 * k as f64, 4.0)),
    );
    Mechanism::from_chemkin(&text, Some(&toy::thermo_text(&e))).unwrap()
}

#[test]
fn s3_a_chain_of_600_species_follows_its_closed_form() {
    let m = chain(599);
    let ns = m.species.len();
    assert_eq!(ns, 602);
    let mut y0 = vec![0.0; ns + 1];
    y0[0] = 300.0;
    for (n, x) in [("R", 0.1), ("Z", 0.4), ("S0", 0.5)] {
        y0[1 + m.species_index(n).unwrap()] = x;
    }
    // links passed on average, from the frequency of one link
    let total = P_STD / (R_GAS * y0[0]);
    let mean = 300.0;
    let end = mean / (1.0e10 * 1e-6 * 1.8 * total);
    let tol = Tol {
        rtol: 1e-9,
        ..Tol::default()
    };
    let kind = BatchKind::ConstantVolume;
    let start = Instant::now();
    let run =
        |matrix| run_batch_with(&m, kind, Energy::Adiabatic, P_STD, &y0, end, tol, Stop::EndTime, matrix).unwrap();
    let (tr, stats) = run(Matrix::Auto);
    println!("S3 {stats:?} in {:.2} s", start.elapsed().as_secs_f64());
    let mut ln_fact = 0.0;
    let (mut worst, mut largest) = (0.0_f64, 0.0_f64);
    for k in 0..600 {
        if k > 0 {
            ln_fact += f64::ln(k as f64);
        }
        let exact = 0.5 * (k as f64 * f64::ln(mean) - mean - ln_fact).exp();
        let found = tr.last()[1 + m.species_index(&format!("S{k}")).unwrap()];
        worst = worst.max((found - exact).abs());
        largest = largest.max(exact);
    }
    // 20 K R for each link, taken up by 2.5 R
    let t = 300.0 + 0.5 * 20.0 * mean / 2.5;
    let et = tr.last()[0] / t - 1.0;
    println!(
        "S3 mole fractions {:e} of the largest, temperature {et:e}",
        worst / largest
    );
    assert!(worst <= 1e-6 * largest && et.abs() <= 1e-6);
}

/// Deviation of the internal energy over the heat released, and of the elements.
fn drift(m: &Mechanism, tr: &Trajectory) -> (f64, f64) {
    let (a, b) = (&tr.state[0], tr.last());
    let heat = m.cv_mass(b[0], &b[1..]) * (b[0] - a[0]);
    let u = (m.u_mass(b[0], &b[1..]) - m.u_mass(a[0], &a[1..])) / heat;
    let (za, zb) = (m.element_mass_fractions(&a[1..]), m.element_mass_fractions(&b[1..]));
    let z = za.iter().zip(&zb).filter(|(a, _)| **a > 0.0);
    (u.abs(), z.map(|(a, b)| (b / a - 1.0).abs()).fold(0.0, f64::max))
}

struct Timed {
    delay: f64,
    drift: (f64, f64),
    seconds: f64,
}

fn ignition(name: &str, m: &Mechanism, p: f64, y: &[f64], tol: Tol, matrix: Matrix) -> Timed {
    let (kind, stop) = (BatchKind::ConstantVolume, Stop::AfterIgnition { rise: 200.0 });
    let start = Instant::now();
    let (tr, stats) = run_batch_with(m, kind, Energy::Adiabatic, p, y, 0.1, tol, stop, matrix).unwrap();
    let seconds = start.elapsed().as_secs_f64();
    assert!(tr.last()[0] > y[0] + 200.0, "{name}: no ignition");
    let r = Timed {
        delay: tr.time_of_max_dtdt().unwrap(),
        drift: drift(m, &tr),
        seconds,
    };
    println!(
        "{name}, {} species, {matrix:?}: delay {:e} s, energy {:.1e}, elements {:.1e}, {seconds:.3} s, {stats:?}",
        m.species.len(),
        r.delay,
        r.drift.0,
        r.drift.1
    );
    r
}

/// S4 and S5 for one mixture; the ratio of the times.
fn compare(name: &str, m: &Mechanism, atm: f64, y: &[f64]) -> f64 {
    let [d, s] = [Matrix::Dense, Matrix::Sparse].map(|x| ignition(name, m, atm * P_STD, y, Tol::default(), x));
    let e = s.delay / d.delay - 1.0;
    println!(
        "S4 {name}: delay {e:+.2e}; S6 dense over sparse time {:.2}",
        d.seconds / s.seconds
    );
    assert!(e.abs() <= 1e-4, "S4 {name}: {e:e}");
    // ten times the dense value, but never below what rounding alone gives
    assert!(
        s.drift.0 <= 1e-5 && s.drift.0 <= 10.0 * d.drift.0.max(1e-12),
        "S5 {name}: energy"
    );
    assert!(
        s.drift.1 <= 1e-9 && s.drift.1 <= 10.0 * d.drift.1.max(1e-14),
        "S5 {name}: elements"
    );
    d.seconds / s.seconds
}

/// The part of a mechanism that lives on the species `keep`.
fn cut(m: &Mechanism, keep: &dyn Fn(&str) -> bool) -> Mechanism {
    let old: Vec<usize> = (0..m.species.len()).filter(|&k| keep(&m.species[k].name)).collect();
    let new = |k: usize| old.iter().position(|&o| o == k);
    let side = |l: &[(usize, f64)]| l.iter().map(|&(k, nu)| Some((new(k)?, nu))).collect::<Option<Vec<_>>>();
    let mut out = m.clone();
    out.species = old.iter().map(|&k| m.species[k].clone()).collect();
    out.reactions = Vec::new();
    for r in &m.reactions {
        let (Some(reactants), Some(products)) = (side(&r.reactants), side(&r.products)) else {
            continue;
        };
        let mut r = r.clone();
        (r.reactants, r.products) = (reactants, products);
        if let Some(k) = r.collider {
            let Some(k) = new(k) else { continue };
            r.collider = Some(k);
        }
        if !r.eff.is_empty() {
            r.eff = old.iter().map(|&k| r.eff[k]).collect();
        }
        out.reactions.push(r);
    }
    out
}

#[test]
fn s4_s5_s6_ignition_with_gri_mech_as_the_dense_way() {
    let Some(m) = gri() else { return };
    let small = ["H2", "H", "O", "O2", "OH", "H2O", "HO2", "H2O2", "N2", "AR"];
    let h2 = cut(&m, &|n| small.contains(&n));
    let no_nitrogen = cut(&m, &|n| n == "N2" || !n.contains('N'));
    compare("hydrogen, cut", &h2, 1.0, &state(&h2, "H2", 1100.0));
    compare("methane, cut", &no_nitrogen, 10.0, &state(&no_nitrogen, "CH4", 1400.0));
    compare("hydrogen", &m, 1.0, &state(&m, "H2", 1100.0));
    compare("methane", &m, 10.0, &state(&m, "CH4", 1400.0));
}

#[test]
fn s4_s5_s6_ignition_with_c3mechcore_as_the_dense_way() {
    let Some(m) = c3() else { return };
    compare("propane", &m, 8.0, &state(&m, "C3H8", 1300.0));
}

/// The files are a local input: no script fetches them, and they are not to be added (ADR 1785).
#[test]
#[ignore = "needs the Livermore iso-octane mechanism, put by hand into validation-data/data/f1684-livermore (ADR 1768, ADR 1785)"]
fn s8_s9_ignition_with_878_species() {
    let files = ("ic8_ver3_mech.txt", "prf_v3_therm_dat.txt");
    let Some(m) = load("Livermore iso-octane mechanism", "f1684-livermore", files.0, files.1) else {
        return;
    };
    let y = state(&m, "IC8H18", 900.0);
    let p = 40.0 * P_STD;
    let s = SparseBatch::new(&m, BatchKind::ConstantVolume, Energy::Adiabatic, 1.0);
    println!("S8 entries of the factors {}", s.entries());
    let a = ignition("S8", &m, p, &y, Tol::default(), Matrix::Auto);
    let d = Tol::default();
    let tol = Tol {
        rtol: 0.1 * d.rtol,
        atol_t: 0.1 * d.atol_t,
        atol_y: 0.1 * d.atol_y,
    };
    let b = ignition("S9", &m, p, &y, tol, Matrix::Auto);
    println!("S9 delay {:+.2e}", a.delay / b.delay - 1.0);
    assert!(a.seconds <= 120.0, "S8 {} s", a.seconds);
    assert!((a.delay / b.delay - 1.0).abs() <= 0.01);
    assert!(a.drift.0 <= 1e-5 && a.drift.1 <= 1e-9);
}

#[test]
fn the_case_file_chooses_the_matrix() {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("f1730_case");
    std::fs::create_dir_all(&dir).unwrap();
    let (text, thermo) = toy::isomer_texts(1.0e6, 10000.0, -2000.0, true);
    std::fs::write(dir.join("m.dat"), text).unwrap();
    std::fs::write(dir.join("t.dat"), thermo).unwrap();
    let run = |kind: &str, matrix: Option<&str>| {
        let mut r = serde_json::json!({"type": kind, "temperature": 1000, "pressure": P_STD, "end_time": 1e-3,
            "composition": {"mole": {"A": 1}}});
        if let Some(m) = matrix {
            r["matrix"] = m.into();
        }
        let doc = serde_json::json!({"mechanism": {"chemkin": "m.dat", "thermo": "t.dat"}, "reactor": r});
        rcfd_reactor::case::run_case(&doc, &dir).map(|r| r.summary["final_temperature"].as_f64().unwrap())
    };
    let volume = "constant_volume";
    let [none, auto, dense, sparse] =
        [None, Some("auto"), Some("dense"), Some("sparse")].map(|x| run(volume, x).unwrap());
    assert_eq!(none.to_bits(), dense.to_bits());
    assert_eq!(auto.to_bits(), dense.to_bits());
    assert_ne!(
        sparse.to_bits(),
        dense.to_bits(),
        "both ways give the same bits: is the key used?"
    );
    assert!((sparse / dense - 1.0).abs() < 1e-7);
    for (kind, matrix) in [(volume, "full"), ("equilibrium", "sparse")] {
        let e = run(kind, Some(matrix)).unwrap_err().join("; ");
        assert!(e.contains("reactor.matrix"), "{e}");
    }
}
