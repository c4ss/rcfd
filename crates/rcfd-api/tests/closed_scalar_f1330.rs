//! ADR 1401 (F-1330): a steady scalar, species or temperature that no value fixes keeps the mean of its start where the matrix
//! would let it drift (rows A1 to A5, A7, A8), a uniform answer counts as converged (R1, R3), a set-up without a steady solution
//! is refused at its key, and the check of a case names what holds the level (A6, A9). Limits as registered in the ADR and its
//! amendments 1 to 3 before this file existed; every number is computed here.

mod f1317;

use f1317::{cavity, channel, simple, simplec, NU, P_OUT, V_IN};
use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::rules::check_case;
use rcfd_api::sim::Simulation;

const C: &str = "[scalars.c]\ndiffusivity = 0.1\ninitial = 0.5\n";
const VARY: &str = "initial_expression = \"x / 1 [m]\"\n";
const INLET: &str = "[scalars.c.boundaries.inlet]\ntype = \"fixed\"\nvalue = 1.0\n";
const SOLID: &str = "[solids.a]\nzone = \"box\"\nbox_min = [-10.0, -10.0, -10.0]\nbox_max = [0.5, 10.0, 10.0]\nconductivity = 1.0\ndensity = 3.0\nspecific_heat = 1.0\n";

/// The case with the tolerance of the registration.
fn at_tolerance(text: &str) -> Case {
    Case::parse_toml(&text.replace("1e-14", "1e-10")).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn scalar(more: &str) -> String {
    cavity(&simplec(), &format!("{C}{more}"))
}

fn start_mean(text: &str) -> String {
    let t = text.replacen("algorithm =", "level_without_value = \"start_mean\"\nalgorithm =", 1);
    assert_ne!(t, text);
    t
}

fn energy(relax: &str, solver: &str, more: &str) -> String {
    let extra =
        format!("[energy]\nenabled = true\nbuoyancy = false\nrelax = {relax}\n[initial]\ntemperature = 300.0\n{more}");
    cavity(solver, &extra).replace("nu = 0.01", "nu = 0.01\ncp = 1.0\nconductivity = 0.1")
}

fn frozen() -> String {
    format!("{}frozen_flow = true\n", simple())
}

/// Solid and fluid in a prescribed flow, the solid at `t` and the fluid at 300 K.
fn solid(relax: &str, t: &str) -> String {
    energy(relax, &frozen(), &format!("{SOLID}initial_temperature = {t}\n"))
}

/// P1 between symmetry planes.
fn p1(absorption: &str, scattering: &str) -> String {
    let r = format!(
        "[radiation]\nmodel = \"p1\"\nabsorption_coefficient = {absorption}\nscattering_coefficient = {scattering}\n"
    );
    energy("0.9", &simplec(), &r)
        .replace("velocity = \"fixed\"", "velocity = \"symmetry\"")
        .replace("velocity_value = [1.0, 0.0, 0.0]\n", "")
}

/// The mean of `field` weighted with volume and, for the solid, its capacity 3 (the fluid has 1).
fn mean(s: &Simulation, field: &str, capacity: bool) -> f64 {
    let v = s.field(field).expect("field");
    let (vol, cc) = (s.geom.mesh.cell_volumes(), s.geom.mesh.cell_centres());
    let w = |c: usize| {
        if capacity && cc[c][0] < 0.5 {
            3.0 * vol[c]
        } else {
            vol[c]
        }
    };
    (0..v.len()).map(|c| w(c) * v[c]).sum::<f64>() / (0..v.len()).map(w).sum::<f64>()
}

fn range(s: &Simulation, field: &str) -> (f64, f64) {
    let v = s.field(field).expect("field");
    v.iter().fold((f64::MAX, f64::MIN), |a, x| (a.0.min(*x), a.1.max(*x)))
}

/// Rows A1 to A3: the mean of the start at every iteration, a uniform end at that mean, and convergence.
fn held(id: &str, text: &str, field: &str, capacity: bool) {
    let mut s = Simulation::new(&at_tolerance(text)).unwrap_or_else(|e| panic!("{id}: {e:?}"));
    let start = mean(&s, field, capacity);
    let mut worst = 0.0f64;
    let mut n = 0;
    while n < 5000 && !s.is_converged() {
        s.step();
        n += 1;
        let off = ((mean(&s, field, capacity) - start) / start).abs();
        assert!(off <= 1e-12, "A1 {id}: mean off by {off:.2e} at iteration {n}");
        worst = worst.max(off);
    }
    let (lo, hi) = range(&s, field);
    let far = (hi - start).abs().max((start - lo).abs()) / start;
    println!("{id}: {n} iterations, mean {start:.10} off by at most {worst:.1e}, cells off by {far:.1e}");
    assert!(far <= 1e-8, "A2 {id}: cells off by {far:.2e}");
    assert!(s.is_converged(), "A3 {id}: not converged");
}

/// A1 to A3 and A7 at the default of the key: set-ups whose matrix is singular.
#[test]
fn a_singular_equation_keeps_the_mean_of_its_start() {
    held("D1 closed", &scalar(""), "c", false);
    held("D3 diffusive", &scalar("equation = \"diffusive\"\n"), "c", false);
    held("D4 varying start", &scalar(VARY), "c", false);
    held(
        "D5 channel without inlet value",
        &channel(V_IN, P_OUT, NU, &simplec(), C),
        "c",
        false,
    );
    held("E2 temperature", &energy("1.0", &simplec(), ""), "T", false);
    held("E3 solid", &energy("1.0", &frozen(), SOLID), "T", true);
    held("E3b hot solid", &solid("1.0", "400.0"), "T", true);
}

/// A1' of amendment 2: the key holds the mean where the relaxation keeps another one.
#[test]
fn the_key_keeps_the_mean_of_the_start() {
    held(
        "D4b varying start",
        &start_mean(&scalar(&format!("{VARY}relax = 0.9\n"))),
        "c",
        false,
    );
    held(
        "E1 temperature",
        &start_mean(&energy("0.9", &simplec(), "")),
        "T",
        false,
    );
    held("E3b hot solid", &start_mean(&solid("0.9", "400.0")), "T", true);
    held("E4 P1", &start_mean(&p1("1e-3", "0.0")), "T", false);
}

/// Without the key a regular equation ends where it ended before F-1330, off the mean of its start.
#[test]
fn without_the_key_a_regular_equation_is_left_alone() {
    for (id, text, field, capacity, least) in [
        ("D4b", scalar(&format!("{VARY}relax = 0.9\n")), "c", false, 1e-3),
        ("E3b", solid("0.9", "400.0"), "T", true, 1e-2),
    ] {
        let mut s = Simulation::new(&at_tolerance(&text)).expect("builds");
        let start = mean(&s, field, capacity);
        for _ in 0..5000 {
            if s.is_converged() {
                break;
            }
            s.step();
        }
        let end = mean(&s, field, capacity);
        println!("{id}: mean {start:.6} ends at {end:.6}");
        assert!(
            ((end - start) / start).abs() > least && s.is_converged(),
            "{id}: {start} {end}"
        );
    }
}

/// R1: a uniform answer that a fixed value sets converges too; and it does not before the value has spread.
#[test]
fn a_uniform_answer_converges() {
    let text = channel(V_IN, P_OUT, NU, &simplec(), &format!("{C}{INLET}"));
    let mut s = Simulation::new(&at_tolerance(&text)).expect("builds");
    let mut n = 0;
    while n < 5000 && !s.is_converged() {
        s.step();
        n += 1;
    }
    let (lo, hi) = range(&s, "c");
    println!("D7: {n} iterations, {lo:.12} to {hi:.12}");
    assert!(
        s.is_converged() && (lo - 1.0).abs().max((hi - 1.0).abs()) <= 1e-8,
        "{n}: {lo} {hi}"
    );
}

/// R1, the boundary: cells at one value beside walls at another have not reached a uniform answer, although the diffusivity is so
/// small that the cells do not notice.
#[test]
fn a_boundary_value_that_has_not_spread_is_not_an_answer() {
    let fixed = |p: &str, v: &str| format!("[scalars.c.boundaries.{p}]\ntype = \"fixed\"\nvalue = {v}\n");
    let c = "[scalars.c]\ndiffusivity = 1e-17\ninitial = 0.5\nrelax = 0.9\n";
    let run = |wall: &str| {
        let more = format!("{c}{}{}", fixed("inlet", "0.5"), fixed("walls", wall));
        let mut s = Simulation::new(&at_tolerance(&channel(V_IN, P_OUT, NU, &simplec(), &more))).expect("builds");
        for _ in 0..400 {
            if s.is_converged() {
                break;
            }
            s.step();
        }
        let (lo, hi) = range(&s, "c");
        println!(
            "walls at {wall}: {} iterations, cells {lo:.12} to {hi:.12}",
            s.iteration()
        );
        assert!((hi - 0.5).abs().max((lo - 0.5).abs()) <= 2.5e-10, "{lo} {hi}");
        s.is_converged()
    };
    assert!(run("0.5"), "uniform with its boundaries");
    assert!(!run("1.0"), "converged with cells at 0.5 and walls at 1");
}

/// R3: a deviation of 1e-6 is not a uniform answer.
#[test]
fn a_small_deviation_is_not_converged() {
    let mut s = Simulation::new(&at_tolerance(&solid("1.0", "300.0003"))).expect("builds");
    let mut above = 0;
    for _ in 0..5000 {
        s.step();
        let (lo, hi) = range(&s, "T");
        if s.is_converged() {
            println!("R3: {above} iterations above the limit, then {:.2e}", (hi - lo) / hi);
            assert!(above > 10 && hi - lo <= 1e-9 * hi, "{above} {lo} {hi}");
            return;
        }
        above += usize::from(hi - lo > 1e-9 * hi);
    }
    panic!("R3: never converged");
}

/// A4: a balanced source; -D c'' = cos(pi x) between insulated walls has c = mean + cos(pi x) / (D pi^2).
#[test]
fn a_balanced_source_keeps_the_mean_and_converges_with_order_two() {
    use std::f64::consts::PI;
    let source = "equation = \"diffusive\"\nsource_expression = \"cos(3.141592653589793 * x / 1 [m]) / 1 [s]\"\n";
    let mut errors = Vec::new();
    for n in [8, 16, 32] {
        let text = scalar(source);
        let mut c = at_tolerance(&text);
        for key in ["mesh.nx", "mesh.ny"] {
            c.set(key, serde_json::json!(n)).expect("mesh key");
        }
        let mut s = Simulation::new(&c).unwrap_or_else(|e| panic!("A4: {e:?}"));
        let mut its = 0;
        while its < 20000 && !s.is_converged() {
            s.step();
            its += 1;
            assert!((mean(&s, "c", false) - 0.5).abs() <= 1e-12, "A4 {n}: mean at {its}");
        }
        let (cc, v) = (s.geom.mesh.cell_centres(), s.field("c").expect("c"));
        let e = (0..v.len()).map(|i| (v[i] - 0.5 - (PI * cc[i][0]).cos() / (0.1 * PI * PI)).powi(2));
        let e = (e.sum::<f64>() / v.len() as f64).sqrt();
        println!(
            "A4 {n}: {its} iterations, converged {}, error {e:.3e}",
            s.is_converged()
        );
        assert!(s.is_converged(), "A4 {n}");
        errors.push(e);
    }
    for w in errors.windows(2) {
        let order = (w[0] / w[1]).log2();
        println!("A4 order {order:.2}");
        assert!((1.5..=2.5).contains(&order), "A4: order {order}");
    }
}

fn refused(id: &str, text: &str) -> Vec<Diagnostic> {
    match Simulation::new(&at_tolerance(text)) {
        Ok(_) => panic!("{id}: not refused"),
        Err(d) => d,
    }
}

/// A cavity with a conductor that an insulator cuts off, `right` on its patch xmax and `top` on ymax.
fn cut_off(right: &str, top: &str) -> String {
    let x = "[solids.a]\nzone = \"box\"\nbox_min = [0.4, -10.0, -10.0]\nbox_max = [0.6, 10.0, 10.0]\nconductivity = 1.0\ndensity = 3.0\nspecific_heat = 1.0\nelectrical_conductivity = 0.0\n[electric]\nenabled = true\nconductivity = 100.0\n";
    let patch = |t: String, name: &str, add: &str| {
        let head = format!("[boundaries.{name}]\n");
        assert!(t.contains(&head), "{name}");
        t.replacen(&head, &format!("{head}{add}"), 1)
    };
    let t = energy("0.9", &frozen(), x);
    let ground =
        "electric = \"potential\"\nelectric_potential = 2.0\ntemperature = \"fixed\"\ntemperature_value = 300.0\n";
    patch(patch(patch(t, "xmin", ground), "xmax", right), "ymax", top)
}

/// A5 and A8: no steady solution, refused at the key before the run.
#[test]
fn a_set_up_without_a_steady_solution_is_refused_at_its_key() {
    let current = "electric = \"current\"\nelectric_current = 1.0\n";
    let gradient = "[scalars.c.boundaries.xmin]\ntype = \"gradient\"\nvalue = 1.0\n";
    let open = channel(V_IN, P_OUT, NU, &simplec(), &format!("{C}source = 1.0\n"));
    let heated = energy("0.9", &simplec(), "").replacen(
        "[boundaries.xmin]\n",
        "[boundaries.xmin]\ntemperature = \"heat_flux\"\nheat_flux_value = 5.0\n",
        1,
    );
    for (id, text, key) in [
        (
            "source, relax 0.9",
            scalar("source = 1.0\nrelax = 0.9\n"),
            "scalars.c.source",
        ),
        ("source, relax 1", scalar("source = 1.0\n"), "scalars.c.source"),
        ("gradient", scalar(gradient), "scalars.c.boundaries.xmin"),
        ("open domain", open, "scalars.c.source"),
        ("heat flux", heated, "boundaries.xmin.temperature"),
        (
            "P1 without absorption",
            p1("0.0", "1.0"),
            "radiation.absorption_coefficient",
        ),
        (
            "cut-off current",
            cut_off(current, ""),
            "boundaries.xmax.electric_current",
        ),
    ] {
        let d = refused(id, &text);
        println!("{id}: {} {}", d[0].path, d[0].message);
        assert!(
            d.len() == 1 && d[0].path == key && d[0].message.contains("F-1330"),
            "{id}: {d:?}"
        );
    }
    // the same source with a value, a linear sink or in time is not refused
    let sink = "[zone_sources.s]\ntarget = \"c\"\nkind = \"source\"\nzone = \"box\"\nbox_min = [-9.0, -9.0, -9.0]\nbox_max = [9.0, 9.0, 9.0]\nlinear_coefficient = 1.0\n";
    for (id, text) in [
        (
            "value",
            scalar("source = 1.0\n[scalars.c.boundaries.xmin]\ntype = \"fixed\"\nvalue = 1.0\n"),
        ),
        ("sink", scalar(&format!("source = 1.0\n{sink}"))),
        ("time", cavity(&f1317::piso(""), &format!("{C}source = 1.0\n"))),
        ("no current", cut_off("", "")),
    ] {
        let s = Simulation::new(&at_tolerance(&text));
        assert!(s.is_ok(), "{id}: {:?}", s.err());
    }
}

/// A8: currents that cancel in a region without a potential have a solution, and it stays finite.
#[test]
fn balanced_currents_in_a_cut_off_region_are_solved() {
    // xmax feeds 1 A and ymax takes what enters the region: ymax also crosses the grounded part and the insulator
    let one = "electric = \"current\"\nelectric_current = 1.0\n";
    let d = refused("one current", &cut_off(one, ""));
    assert_eq!(d[0].path, "boundaries.xmax.electric_current");
    // 16 of 40 % of the cells of ymax lie in the cut-off part; its share of the current follows from the mesh
    let probe = Simulation::new(&at_tolerance(&cut_off("", ""))).expect("builds");
    let (own, fc) = (probe.geom.mesh.owner(), probe.geom.mesh.face_centres());
    let cc = probe.geom.mesh.cell_centres();
    let top = probe.geom.mesh.patch("ymax").expect("ymax");
    let share = top.faces().filter(|&f| cc[own[f]][0] > 0.6).count() as f64 / top.faces().count() as f64;
    assert!(share > 0.0 && share < 1.0, "{share} {:?}", fc[0]);
    let back = format!("electric = \"current\"\nelectric_current = {:?}\n", -1.0 / share);
    let mut s = Simulation::new(&at_tolerance(&cut_off(one, &back))).unwrap_or_else(|e| panic!("{e:?}"));
    // I L / (sigma A) with the full current, a length of 1 m and the depth of the mesh
    let area: f64 = {
        let sf = s.geom.mesh.face_area_vectors();
        let p = s.geom.mesh.patch("xmax").expect("xmax");
        p.faces().map(|f| sf[f][0].abs()).sum()
    };
    let limit = 10.0 * (1.0 / share) / (100.0 * area);
    for n in 1..=200 {
        s.step();
        let (lo, hi) = range(&s, "electric_potential");
        let largest = hi.abs().max(lo.abs()).max(2.0) - 2.0;
        assert!(largest <= limit, "iteration {n}: {lo} {hi}, limit {limit}");
        if n == 200 {
            println!("balanced currents: {lo:.3e} to {hi:.3e} V, limit {limit:.3e}");
        }
    }
}

/// A6 and A9: the two warnings, each once at its key, and none where something sets the level.
#[test]
fn the_check_names_what_holds_the_level() {
    let found = |text: &str| -> Vec<(String, String)> {
        let d = check_case(&at_tolerance(text), None).into_iter();
        d.filter(|d| d.id == "SV310" || d.id == "SV311")
            .map(|d| {
                assert!(d.message.contains("F-1330"), "{}", d.message);
                assert_eq!(d.fix.is_some(), d.id == "SV311");
                (d.id, d.path)
            })
            .collect()
    };
    let one = |id: &str, path: &str| vec![(id.to_string(), path.to_string())];
    assert_eq!(found(&scalar("")), one("SV310", "scalars.c"));
    assert_eq!(
        found(&channel(V_IN, P_OUT, NU, &simplec(), C)),
        one("SV310", "scalars.c")
    );
    assert_eq!(found(&scalar("relax = 0.9\n")), one("SV311", "scalars.c"));
    assert_eq!(found(&start_mean(&scalar("relax = 0.9\n"))), one("SV310", "scalars.c"));
    assert_eq!(found(&energy("0.9", &simplec(), "")), one("SV311", "energy"));
    assert_eq!(found(&solid("1.0", "400.0")), one("SV310", "energy"));
    let sink = "[zone_sources.s]\ntarget = \"c\"\nkind = \"source\"\nzone = \"box\"\nbox_min = [-9.0, -9.0, -9.0]\nbox_max = [9.0, 9.0, 9.0]\nlinear_coefficient = 1.0\n";
    for text in [
        channel(V_IN, P_OUT, NU, &simplec(), &format!("{C}{INLET}")),
        scalar(sink),
        cavity(&f1317::piso(""), C),
        f1317::closed_chemistry(),
    ] {
        assert_eq!(found(&text), vec![], "{text}");
    }
}

/// B4: the key is left out of the hash at its default and changes it otherwise.
#[test]
fn the_default_of_the_key_is_not_in_the_hash() {
    let base = at_tolerance(&scalar(""));
    let mut same = base.clone();
    same.set("solver.level_without_value", serde_json::json!("relaxed"))
        .expect("key");
    let mut other = base.clone();
    other
        .set("solver.level_without_value", serde_json::json!("start_mean"))
        .expect("key");
    assert_eq!(base.tree.content_hash(), same.tree.content_hash());
    assert_ne!(base.tree.content_hash(), other.tree.content_hash());
}
