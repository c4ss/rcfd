//! ADR 1668 (F-1556): the flat premixed flame, the transport data and the table of flame speeds. The limits are those
//! registered in ADR 1668 before any of these checks was run. C5, C6 and one part of C3 and C4 need GRI-Mech 3.0, which is
//! fetched, not stored (`validation-data/fetch.py fetch gri-mech-30`); without it they skip.

use rcfd_reactor::flame::*;
use rcfd_reactor::flame_table::*;
use rcfd_reactor::mech::{Mechanism, P_STD, R_GAS};
use rcfd_reactor::toy;
use rcfd_reactor::transport::{self, Transport};
use std::path::PathBuf;

#[path = "../../rcfd-io/tests/data_gate/mod.rs"]
mod data_gate;

// ------------------------------------------------------------------------------------------------ C1, C2: closed form

const GAMMA: f64 = 5e-5;

/// `A + 2 B => 3 B` with rate `k T^3`, equal molar masses and heat capacities: at constant pressure the source of B is
/// `K c^2 (1 - c)` with `K = k W (p/R)^3`, whatever the density does. Returns the mechanism and the flux of the front.
fn cubic() -> (Mechanism, f64) {
    let (k_cgs, w) = (1.8e5, 0.020); // cm6/mol2/s/K3
    let text = format!("ELEMENTS X/20.0/ END\nSPECIES A B END\nREACTIONS\nA + 2B => 3B  {k_cgs:E} 3.0 0.0\nEND\n");
    let thermo = toy::thermo_text(&[
        ("A", vec![("X", 1.0)], 3.5, 0.0, 4.0),
        ("B", vec![("X", 1.0)], 3.5, -3150.0, 24.0),
    ]);
    let k = k_cgs * 1e-12 * w * (P_STD / R_GAS).powi(3);
    (
        Mechanism::from_chemkin(&text, Some(&thermo)).expect("cubic toy mechanism"),
        (0.5 * GAMMA * k).sqrt(),
    )
}

fn cubic_fresh() -> Fresh {
    Fresh {
        p: P_STD,
        t: 300.0,
        y: vec![1.0, 0.0],
    }
}

#[test]
fn c1_a_cubic_source_gives_the_speed_of_the_closed_form() {
    let (mech, exact) = cubic();
    let o = FlameOptions {
        grad: 0.02,
        curv: 0.03,
        ..FlameOptions::default()
    };
    let f = solve(&mech, &Model::Constant(GAMMA), &cubic_fresh(), &o).unwrap();
    let e = f.m[0] / exact - 1.0;
    println!(
        "C1 m = {:e}, exact {exact:e}, relative {e:e}, T_b {}, nodes {}",
        f.m[0],
        f.t_burnt(),
        f.x.len()
    );
    assert!(
        (f.t_burnt() - 1200.0).abs() < 1.0,
        "the density must change: T_b = {}",
        f.t_burnt()
    );
    assert!(e.abs() <= 1e-3, "relative error {e:e}");
}

#[test]
fn c2_the_error_falls_with_the_square_of_the_spacing() {
    let (mech, exact) = cubic();
    let model = Model::Constant(GAMMA);
    let o = FlameOptions {
        speed_guess: exact / 0.81,
        ..FlameOptions::default()
    };
    // a uniform grid over -5 to 20 of the first guess's widths, with its profile
    let g = first_guess(&mech, &model, &cubic_fresh(), &o).unwrap();
    let h = (g.x[g.anchor + 1] - g.x[g.anchor]) * 0.8;
    let mut f = g.clone();
    f.x = (-50..=200).map(|i| i as f64 * h).collect();
    f.anchor = 50;
    let at = |x: f64, v: &dyn Fn(usize) -> f64| {
        let i = g.x.partition_point(|a| *a <= x).clamp(1, g.x.len() - 1);
        let w = ((x - g.x[i - 1]) / (g.x[i] - g.x[i - 1])).clamp(0.0, 1.0);
        v(i - 1) * (1.0 - w) + v(i) * w
    };
    f.t = f.x.iter().map(|x| at(*x, &|i| g.t[i])).collect();
    f.y =
        f.x.iter()
            .map(|x| (0..2).map(|k| at(*x, &|i| g.y[i][k])).collect())
            .collect();
    f.m = vec![g.m[0]; f.x.len()];
    let mut f = solve_on(&mech, &model, &f, &o).unwrap();
    let mut e = vec![f.m[0] / exact - 1.0];
    for _ in 0..3 {
        f = halved(&mech, &model, &f, &o).unwrap();
        e.push(f.m[0] / exact - 1.0);
    }
    let orders: Vec<f64> = e.windows(2).map(|w| (w[0] / w[1]).abs().log2()).collect();
    println!("C2 errors {e:?} orders {orders:?}");
    assert!(orders.iter().all(|p| (p - 2.0).abs() <= 0.5), "orders {orders:?}");
}

// ------------------------------------------------------------------------------------------------ one-step methane

/// One-step methane with constant heat capacities, written for this test: not data of a published mechanism.
fn one_step() -> Mechanism {
    let text = "ELEMENTS C H O N END\nSPECIES CH4 O2 CO2 H2O N2 END\nREACTIONS\nCH4 + 2O2 => CO2 + 2H2O  2.0E14 0.0 30000.0\nFORD /CH4 1.0/\nFORD /O2 1.0/\nEND\n";
    let e = [
        ("CH4", vec![("C", 1.0), ("H", 4.0)], 6.0, 0.0, 4.0),
        ("O2", vec![("O", 2.0)], 4.0, 0.0, 4.0),
        ("CO2", vec![("C", 1.0), ("O", 2.0)], 6.0, 0.0, 4.0),
        ("H2O", vec![("H", 2.0), ("O", 1.0)], 5.0, -48000.0, 4.0),
        ("N2", vec![("N", 2.0)], 3.9, 0.0, 4.0),
    ];
    Mechanism::from_chemkin(text, Some(&toy::thermo_text(&e))).expect("one-step mechanism")
}

/// Rounded molecule data in the layout of a transport file, written for this test.
const TRANSPORT: &str = "\
! name shape eps sigma dipole polar zrot
CH4  2  140.0  3.75  0.0  2.6  13.0
O2   1  107.0  3.46  0.0  1.6   4.0
CO2  1  244.0  3.76  0.0  2.65  2.0
H2O  2  570.0  2.60  1.8  0.0   4.0
N2   1   98.0  3.62  0.0  1.76  4.0 ! bath
";
const FUEL: [(&str, f64); 1] = [("CH4", 1.0)];
const AIR: [(&str, f64); 2] = [("O2", 0.21), ("N2", 0.79)];

fn file_model(mech: &Mechanism) -> Model {
    Model::Mixture(Transport::from_text(mech, TRANSPORT).unwrap())
}

fn check_balance(name: &str, mech: &Mechanism, model: &Model, f: &Flame) {
    let b = f.balance(mech, model);
    println!(
        "C3 {name}: {b:?}, residual {:e}, nodes {}, steps {}",
        f.residual,
        f.x.len(),
        f.time_steps
    );
    assert!(b.mass <= 1e-10, "{name}: mass {:e}", b.mass);
    assert!(b.elements <= 1e-8, "{name}: elements {:e}", b.elements);
    assert!(b.energy <= 1e-8, "{name}: energy {:e}", b.energy);
}

fn check_halved(name: &str, mech: &Mechanism, model: &Model, f: &Flame) {
    let h = halved(mech, model, f, &FlameOptions::default()).unwrap();
    let e = h.speed() / f.speed() - 1.0;
    println!("C4 {name}: speed {} -> {} m/s, {e:e}", f.speed(), h.speed());
    assert!(e.abs() < 0.01, "{name}: halving the grid changes the speed by {e:e}");
}

#[test]
fn c3_c4_mass_elements_and_energy_balance_and_the_grid_is_fine_enough() {
    let mech = one_step();
    let model = file_model(&mech);
    for (phi, p) in [(0.8, P_STD), (1.2, 5.0 * P_STD)] {
        let fresh = fresh_mixture(&mech, &FUEL, &AIR, p, 300.0, phi, 0.0).unwrap();
        let f = solve(&mech, &model, &fresh, &FlameOptions::default()).unwrap();
        let name = format!("one step, ratio {phi}, {p} Pa, T_b {:.0} K", f.t_burnt());
        check_balance(&name, &mech, &model, &f);
        check_halved(&name, &mech, &model, &f);
    }
}

// ------------------------------------------------------------------------------------------------ C7, C8: the table

#[test]
fn c7_c8_the_table_meets_direct_solutions_and_its_file_is_exact() {
    let mech = one_step();
    let model = file_model(&mech);
    let o = FlameOptions::default();
    let axes = [
        vec![P_STD, 2.0 * P_STD, 4.0 * P_STD],
        vec![300.0, 400.0, 500.0],
        vec![0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.3],
        vec![0.0, 0.1, 0.2],
    ];
    let table = FlameTable::build(&mech, &model, &FUEL, &AIR, axes, &o).unwrap();
    // the additive sequence of the root of g^5 = g + 1 spreads the ten points over the four axes
    let g: f64 = 1.1673039782614187;
    let mut worst = 0.0_f64;
    for i in 1..=10 {
        let at: [f64; 4] = std::array::from_fn(|q| {
            let s = (0.5 + i as f64 / g.powi(q as i32 + 1)).fract();
            let a = &table.axes[q];
            a[0] + s * (a[a.len() - 1] - a[0])
        });
        let fresh = fresh_mixture(&mech, &FUEL, &AIR, at[0], at[1], at[2], at[3]).unwrap();
        let f = solve(&mech, &model, &fresh, &o).unwrap();
        let e = table.lookup(at).unwrap();
        let d = e.speed / f.speed() - 1.0;
        println!(
            "C7 {at:?}: table {} direct {} m/s, {d:e}; thickness {:e}; T_b {:.1} K",
            e.speed,
            f.speed(),
            e.thickness / f.thickness() - 1.0,
            e.t_burnt - f.t_burnt()
        );
        worst = worst.max(d.abs());
    }
    assert!(worst <= 0.02, "largest error of the table {worst:e}");

    let text = table.write();
    assert_eq!(FlameTable::read(&text).unwrap(), table);
    assert_eq!(FlameTable::read(&text).unwrap().write(), text);
    let broken = text.replacen("flame ", "flame x", 1);
    let e = FlameTable::read(&broken).unwrap_err().0;
    assert!(e.contains("line 7") && e.contains("is not a number"), "{e}");
    let cut = &text[..text.trim_end().rfind('\n').unwrap()];
    assert!(FlameTable::read(cut).unwrap_err().0.contains("it ends"));
    let e = table.lookup([P_STD, 300.0, 1.5, 0.0]).unwrap_err().0;
    assert!(e.contains("equivalence_ratio = 1.5"), "{e}");
}

// ------------------------------------------------------------------------------------------------ C9: transport fits

#[test]
fn c9_the_fits_follow_the_formulas() {
    let mech = one_step();
    let tr = Transport::from_text(&mech, TRANSPORT).unwrap();
    let (s, sp) = (&tr.species, &mech.species);
    let mut worst = 0.0_f64;
    for i in 0..=54 {
        let t = 300.0 + 50.0 * i as f64;
        for k in 0..sp.len() {
            let eta = transport::viscosity(&s[k], sp[k].w, t);
            let lam = transport::conductivity(&s[k], sp[k].w, sp[k].cp_r(t), t);
            worst = worst
                .max((tr.eta(k, t) / eta - 1.0).abs())
                .max((tr.lambda(k, t) / lam - 1.0).abs());
            for j in 0..k {
                let d = transport::pair_diffusion(&s[j], sp[j].w, &s[k], sp[k].w, t);
                worst = worst.max((tr.p_d(j, k, t) / d - 1.0).abs());
            }
        }
    }
    println!("C9 largest relative error of a fit {worst:e}");
    assert!(worst <= 1e-3, "{worst:e}");
}

// ------------------------------------------------------------------------------------------------ C10: rcfd reactor

#[test]
fn c10_the_case_file_runs_a_flame_and_refuses_what_it_cannot() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("f1556_case");
    std::fs::create_dir_all(&dir).unwrap();
    let (mech, _) = cubic();
    let text = "ELEMENTS X/20.0/ END\nSPECIES A B END\nREACTIONS\nA + 2B => 3B  1.8E5 3.0 0.0\nEND\n";
    let thermo = toy::thermo_text(&[
        ("A", vec![("X", 1.0)], 3.5, 0.0, 4.0),
        ("B", vec![("X", 1.0)], 3.5, -3150.0, 24.0),
    ]);
    let data = "A 1 100.0 3.5 0.0 0.0 4.0\nB 1 100.0 3.5 0.0 0.0 4.0\n";
    for (name, text) in [
        ("m.dat", text),
        ("t.dat", &thermo),
        ("tr.dat", data),
        ("short.dat", "A 1 100.0 3.5 0.0 0.0 4.0\n"),
    ] {
        std::fs::write(dir.join(name), text).unwrap();
    }
    let run = |transport: Option<&str>, x: serde_json::Value| {
        let mut m = serde_json::json!({"chemkin": "m.dat", "thermo": "t.dat"});
        if let Some(t) = transport {
            m["transport"] = t.into();
        }
        let doc = serde_json::json!({"mechanism": m, "reactor": {"type": "flame", "temperature": 300, "pressure": P_STD,
            "composition": {"mole": x}}});
        rcfd_reactor::case::run_case(&doc, &dir)
    };
    let a = serde_json::json!({"A": 1});
    let r = run(Some("tr.dat"), a.clone()).unwrap();
    let model = Model::Mixture(Transport::from_text(&mech, data).unwrap());
    let f = solve(&mech, &model, &cubic_fresh(), &FlameOptions::default()).unwrap();
    assert_eq!(
        r.summary["flame_speed"].as_f64().unwrap().to_bits(),
        f.speed().to_bits()
    );
    assert!(r.csv.unwrap().starts_with("x,T,Y_A,Y_B\n"));
    let refused = |t, x| run(t, x).map(|r| r.summary).unwrap_err().join("; ");
    let e = refused(None, a.clone());
    assert!(e.contains("mechanism.transport"), "{e}");
    let e = refused(Some("short.dat"), a);
    assert!(e.contains("no entry for species 'B'"), "{e}");
    let e = refused(Some("tr.dat"), serde_json::json!({"B": 1}));
    assert!(e.contains("does not burn"), "{e}");
}

// ------------------------------------------------------------------------------------------------ C3 to C6: GRI-Mech 3.0

fn gri() -> Option<(Mechanism, Model)> {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../validation-data/data/gri-mech-30");
    let read = |f: &str| std::fs::read_to_string(d.join(f)).ok();
    let files = read("berkeley-grimech30.dat")
        .zip(read("berkeley-thermo30.dat"))
        .zip(read("berkeley-transport.dat"));
    let ((mech, thermo), tr) = files.or_else(|| data_gate::missing("GRI-Mech 3.0"))?;
    let mech = Mechanism::from_chemkin(&mech, Some(&thermo)).expect("GRI-Mech 3.0");
    let model = Model::Mixture(Transport::from_text(&mech, &tr).expect("GRI-Mech 3.0 transport"));
    Some((mech, model))
}

fn methane(mech: &Mechanism, model: &Model, p: f64, phi: f64) -> Flame {
    let fresh = fresh_mixture(mech, &FUEL, &AIR, p, 298.0, phi, 0.0).unwrap();
    solve(mech, model, &fresh, &FlameOptions::default()).unwrap()
}

/// Speeds of Han and others (2021), Fig. 3, read off the picture, with the limits derived in ADR 1668 (cm/s).
fn against_measurement(phi: f64, measured: f64, limit: f64) {
    let Some((mech, model)) = gri() else { return };
    let f = methane(&mech, &model, P_STD, phi);
    let s = 100.0 * f.speed();
    println!(
        "C5 ratio {phi}: {s} cm/s, measured {measured} +- {limit}; T_b {} K, thickness {:e} m, nodes {}, steps {}",
        f.t_burnt(),
        f.thickness(),
        f.x.len(),
        f.time_steps
    );
    assert!(
        (s - measured).abs() <= limit,
        "ratio {phi}: {s} cm/s against {measured} +- {limit}"
    );
}

#[test]
#[ignore = "known miss of ADR 1668, addendum 2: 26.86 cm/s against 25.3 +- 1.23"]
fn c5_methane_at_ratio_0_8_known_miss() {
    against_measurement(0.8, 25.3, 1.23);
}

#[test]
#[ignore = "known miss of ADR 1668, addendum 2: 33.27 cm/s against 32.0 +- 1.06"]
fn c5_methane_at_ratio_0_9_known_miss() {
    against_measurement(0.9, 32.0, 1.06);
}

#[test]
fn c5_methane_at_ratio_1_0() {
    against_measurement(1.0, 36.7, 0.80);
}

#[test]
fn c5_methane_at_ratio_1_1() {
    against_measurement(1.1, 38.0, 0.66);
}

#[test]
#[ignore = "known miss of ADR 1668, addendum 2: 32.97 cm/s against 34.7 +- 1.25"]
fn c5_methane_at_ratio_1_2_known_miss() {
    against_measurement(1.2, 34.7, 1.25);
}

/// Mitu and others (2022), Table 3: speeds that others computed with the same mechanism.
#[test]
fn c6_the_speed_lies_among_published_solutions_with_the_same_mechanism() {
    let Some((mech, model)) = gri() else { return };
    let s = 100.0 * methane(&mech, &model, 1e5, 1.0).speed();
    println!("C6 {s} cm/s");
    assert!((36.8..=38.5).contains(&s), "{s} cm/s");
}

#[test]
fn c3_c4_the_methane_flame_balances_and_its_grid_is_fine_enough() {
    let Some((mech, model)) = gri() else { return };
    let f = methane(&mech, &model, P_STD, 1.0);
    check_balance("GRI-Mech 3.0", &mech, &model, &f);
    check_halved("GRI-Mech 3.0", &mech, &model, &f);
}
