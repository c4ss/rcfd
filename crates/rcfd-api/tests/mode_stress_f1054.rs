//! F-1054 (ADR 1581): `[mode_stress]` of the solid case file and `rcfd_fem::mode_stress`. H1 to H3: the alternating and the
//! mean von Mises stress by hand and node by node; E1, E2: the energy identity; S1, S2: the Euler-Bernoulli beam; R1, R2: the
//! radial bar and its mean; A1, N1: the amplitude, the sign and the phase; C1, C2: complex modes; P1: the principal values;
//! V1: the file against the report; D2: the other files; X1: the refusals. Every value is printed.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{
    mode_stress_of, run, run_solid_case_any, CaseRun, Part2Analysis, Part2Outcome, SolidCase, MODE_STRESS_MEANING,
};
use rcfd_fem::mode_stress::{mode_stress, von_mises_of, About, Amplitude, Mode, ModeStress};
use rcfd_fem::recover::IntegrationPointField;
use rcfd_fem::rotating::RotatingPart;
use serde_json::Value;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

/// A list of measured values against their limits; every value is printed, the test fails at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value <= limit, &format!("{value:.6e} (limit <= {limit:e})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

// ------------------------------------------------------------------------------------------------------------ the cases

const STEEL: &str = "[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n\n";
const CLAMP: &str = "[constraints.clamp]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n";
const TIP: &str = "displacement = \"1 mm\"\nset = \"xmax\"\n";
/// 0.3 of the first frequency of the box 4:1:1 (3.2e3 rad/s by beam theory).
const SPEED: f64 = 900.0;

fn mesh(element: &str) -> String {
    format!("[mesh]\nelement = \"{element}\"\nlengths = [0.4, 0.1, 0.1]\ndivisions = [8, 2, 2]\n\n")
}

/// The clamped box 4:1:1.
fn a_box(element: &str) -> String {
    mesh(element) + STEEL + CLAMP
}

fn asked(mode: usize, rest: &str) -> String {
    format!("[mode_stress]\nmode = {mode}\n{rest}\n")
}

/// A shaft along x of the section `b` by 0.1, turning about its own axis with Coriolis.
fn shaft(b: f64) -> String {
    format!(
        "[mesh]\nelement = \"hex8\"\norigin = [0.0, {:?}, -0.05]\nlengths = [0.4, {b:?}, 0.1]\ndivisions = [8, 2, 2]\n\n\
         {STEEL}{CLAMP}[rotating]\naxis = [1.0, 0.0, 0.0]\nspeeds = [{SPEED:?}]\nmodes = 2\ncoriolis = true\n\n",
        -0.5 * b
    )
}

/// The radial bar of ADR 0403.
fn bar(speeds: &str) -> String {
    format!(
        "[mesh]\nelement = \"hex8\"\norigin = [0.0, -0.025, -0.025]\nlengths = [1.0, 0.05, 0.05]\ndivisions = [40, 1, 1]\n\n\
         [materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.0\ndensity = 7850.0\n\n{CLAMP}\
         [constraints.lateral]\nset = \"all\"\ncomponents = [\"y\", \"z\"]\n\n\
         [rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = {speeds}\nmodes = 2\n"
    )
}

const TENSION: &str = "[loads.tension]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [8.0e7, 0.0, 0.0]\n\n";

// -------------------------------------------------------------------------------------------------------------- running

fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd-f1054-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn messages(d: &[Diagnostic]) -> String {
    d.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ")
}

struct Ran {
    dir: PathBuf,
    run: CaseRun,
    report: Value,
}

impl Ran {
    fn stress(&self) -> &Value {
        &self.report["mode_stress"]
    }
    fn text(&self, file: &str) -> String {
        std::fs::read_to_string(self.dir.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
    }
    fn array(&self, file: &str, name: &str) -> Vec<Vec<f64>> {
        array(&self.text(file), name).unwrap_or_else(|| panic!("{file} has no array {name}"))
    }
    fn field(&self, name: &str) -> Vec<Vec<f64>> {
        self.array("mode_stress.vtu", name)
    }
}

impl Drop for Ran {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn ran(name: &str, text: &str) -> Ran {
    let dir = scratch(name);
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    let run = run_solid_case_any(&file, None).unwrap_or_else(|d| panic!("{name}: {}\n{text}", messages(&d)));
    let report = serde_json::from_str(&std::fs::read_to_string(dir.join("report.json")).unwrap()).unwrap();
    Ran { dir, run, report }
}

/// The rows of a point array of a `.vtu`.
fn array(vtu: &str, name: &str) -> Option<Vec<Vec<f64>>> {
    let at = vtu.find(&format!("Name=\"{name}\""))?;
    let head = &vtu[at..at + vtu[at..].find('>')?];
    let components = match head.find("NumberOfComponents=\"") {
        Some(k) => head[k + 20..].split('"').next()?.parse().ok()?,
        None => 1,
    };
    let body = &vtu[at + head.len() + 1..];
    let body = &body[..body.find('<')?];
    let values: Vec<f64> = body.split_whitespace().map(|x| x.parse().unwrap()).collect();
    Some(values.chunks(components).map(<[f64]>::to_vec).collect())
}

fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("no number: {v}"))
}

fn six(v: &[f64]) -> [f64; 6] {
    v.try_into().unwrap()
}

/// Von Mises of NASA/TM-2005-213886/REV2, equation (8), written out here on its own.
fn nasa(s: &[f64]) -> f64 {
    let n = (s[0] - s[1]).powi(2) + (s[1] - s[2]).powi(2) + (s[2] - s[0]).powi(2);
    ((n + 6.0 * (s[3].powi(2) + s[4].powi(2) + s[5].powi(2))) / 2.0).sqrt()
}

/// The largest `|a - b|` over the largest `|b|`.
fn apart<'a>(a: impl IntoIterator<Item = &'a f64>, b: impl IntoIterator<Item = &'a f64>) -> f64 {
    let (a, b): (Vec<f64>, Vec<f64>) = (a.into_iter().copied().collect(), b.into_iter().copied().collect());
    assert_eq!(a.len(), b.len());
    let top = b.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let d = a.iter().zip(&b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs()));
    if top > 0.0 {
        d / top
    } else {
        d
    }
}

fn rows_apart(a: &[Vec<f64>], b: &[Vec<f64>]) -> f64 {
    apart(a.iter().flatten(), b.iter().flatten())
}

// ------------------------------------------------------------------------------------------------------- the two stresses

/// H1, H2: numbers made by hand, in which each wrong reading gives another one.
#[test]
fn h1_the_alternating_stress_is_not_that_of_the_sum() {
    let mut c = Checks(Vec::new());
    let mean = [80.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let re = [0.0, 0.0, 0.0, 60.0 / 3f64.sqrt(), 0.0, 0.0];
    let (alternating, of_mean) = von_mises_of(Some(&mean), &re, None);
    let sum: Vec<f64> = mean.iter().zip(&re).map(|(a, b)| a + b).collect();
    println!(
        "H1 the wrong readings: of the sum {}, its difference to the mean {}",
        nasa(&sum),
        nasa(&sum) - 80.0
    );
    c.at_most("H1 alternating 60", (alternating / 60.0 - 1.0).abs(), 1e-12);
    c.at_most("H1 mean 80", (of_mean.unwrap() / 80.0 - 1.0).abs(), 1e-12);
    let re = [60.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let im = [0.0, 0.0, 0.0, 45.0 / 3f64.sqrt(), 0.0, 0.0];
    let in_phase: Vec<f64> = re.iter().zip(&im).map(|(a, b)| a + b).collect();
    println!("H2 the wrong reading: as if in phase {}", nasa(&in_phase));
    let (alternating, none) = von_mises_of(None, &re, Some(&im));
    c.at_most("H2 alternating 60", (alternating / 60.0 - 1.0).abs(), 1e-12);
    c.holds("H2 no mean", none.is_none(), "None");
    c.finish();
}

/// H3: at every node of a box under tension.
#[test]
fn h3_mean_and_alternating_at_every_node() {
    let mut c = Checks(Vec::new());
    let base = a_box("hex8") + TENSION;
    let r = ran(
        "h3",
        &format!("{base}[prestressed_modal]\nmodes = 4\n\n{}", asked(1, TIP)),
    );
    let still = ran("h3-static", &base);
    let stress = r.field("stress");
    let alternating = r.field("alternating_von_mises");
    let own: Vec<f64> = stress.iter().map(|s| nasa(s)).collect();
    c.at_most("H3 alternating", apart(alternating.iter().flatten(), &own), 1e-12);
    let mean = r.field("mean_stress");
    let of_mean = r.field("mean_von_mises");
    c.at_most(
        "H3 mean stress",
        rows_apart(&mean, &still.array("result.vtu", "stress")),
        1e-12,
    );
    let known = still.array("result.vtu", "von_mises");
    c.at_most("H3 mean von Mises", rows_apart(&of_mean, &known), 1e-12);
    let sum = |k: usize| -> Vec<f64> { stress[k].iter().zip(&mean[k]).map(|(a, b)| a + b).collect() };
    let off = (0..own.len())
        .filter(|&k| own[k] > 0.0 && (nasa(&sum(k)) / own[k] - 1.0).abs() > 0.1)
        .count();
    c.holds(
        "H3 the reading of the sum",
        off > 0,
        &format!("10 % off at {off} of {} nodes", own.len()),
    );
    let there = number(&r.stress()["alternating"]["von_mises_max"]["mean_von_mises_there"]);
    let node = r.stress()["alternating"]["von_mises_max"]["node"].as_u64().unwrap() as usize;
    c.holds(
        "H3 the mean beside it",
        there == of_mean[node][0],
        &format!("{there:e} at node {node}"),
    );
    c.finish();
}

// ---------------------------------------------------------------------------------------------------------- the energies

/// E1: every element, the springs, the pre-stress and the speed.
#[test]
fn e1_the_energy_of_the_mode() {
    let mut c = Checks(Vec::new());
    let modal = "[analysis]\ntype = \"modal\"\nmodes = 4\n\n";
    let formulation = |f: &str| format!("[properties.p]\nelement_set = \"all\"\nformulation = \"{f}\"\n\n");
    let rotating = format!("[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, {SPEED:?}]\nmodes = 4\n\n");
    let spring = "[supports.s]\nset = \"xmax\"\ncomponent = \"y\"\nstiffness = 1.0e7\n\n";
    let hex20 = "[mesh_map]\nkind = \"rotate_z\"\nangle = 0.0\nhex20 = true\n\n";
    let hex8 = a_box("hex8");
    let cases = [
        ("Hex8", format!("{hex8}{modal}"), None),
        ("Hex8 bbar", format!("{hex8}{}{modal}", formulation("bbar")), None),
        (
            "Hex8 incompatible",
            format!("{hex8}{}{modal}", formulation("incompatible")),
            None,
        ),
        ("Tet10", a_box("tet10") + modal, None),
        ("Hex20", format!("{hex8}{hex20}{modal}"), None),
        ("springs", format!("{hex8}{spring}{modal}"), None),
        (
            "pre-stressed",
            format!("{hex8}{TENSION}[prestressed_modal]\nmodes = 4\n\n"),
            None,
        ),
        ("rotating", format!("{hex8}{rotating}"), Some(SPEED)),
        ("Coriolis", format!("{hex8}{rotating}coriolis = true\n"), Some(SPEED)),
    ];
    let mut sprung = false;
    for (name, text, speed) in cases {
        for mode in 1..=4 {
            let at = speed.map_or(String::new(), |s| format!("speed = {s:?}\n"));
            let r = ran("e1", &format!("{text}\n{}", asked(mode, &format!("{at}{TIP}"))));
            let e = &r.stress()["energy"];
            println!("E1 {name} {mode}: {e}");
            c.at_most(&format!("E1 {name} {mode}"), number(&e["relative_difference"]), 1e-10);
            let part = |k: &str| number(&e[k]).abs() > 1e-6 * number(&e["modal"]);
            sprung |= part("supports");
            let expected = match name {
                "pre-stressed" => part("prestress"),
                "rotating" => part("prestress") && part("spin"),
                _ => true,
            };
            c.holds(&format!("E1 {name} {mode} has its part"), expected, "");
        }
    }
    c.holds("E1 the springs hold energy", sprung, "");
    c.finish();
}

// -------------------------------------------------------------------------------------------------------- closed forms

/// S1, S2, E2: the slender beam against Euler-Bernoulli.
#[test]
fn s1_the_root_stress_of_a_slender_beam() {
    let mut c = Checks(Vec::new());
    let (l, h, d, e) = (0.4, 0.01, 1e-3, 2e11);
    let text = format!(
        "[mesh]\nelement = \"hex8\"\nlengths = [0.4, 0.02, 0.01]\ndivisions = [40, 2, 2]\n\n[mesh_map]\nkind = \"rotate_z\"\nangle = 0.0\n\
         hex20 = true\n\n[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.0\ndensity = 7850.0\n\n{CLAMP}\
         [analysis]\ntype = \"modal\"\nmodes = 2\ntolerance = 1e-12\nresidual_test = \"backward\"\n\n{}",
        asked(1, TIP)
    );
    let r = ran("s1", &text);
    let CaseRun::Solid(s) = &r.run else {
        panic!("a modal run")
    };
    let nodes = s.setup.model.mesh().nodes().to_vec();
    let stress = r.field("stress");
    let at = |x: f64| {
        let on = nodes.iter().zip(&stress).filter(|(p, _)| (p[0] - x).abs() < 1e-9);
        on.map(|(_, s)| s[0].abs()).fold(0.0, f64::max)
    };
    let (bl, s) = (1.875_104_068_7_f64, 0.734_095_513_8_f64);
    let root = e * 0.5 * h * (bl / l).powi(2) * d;
    let share = |x: f64| {
        let b = bl * x / l;
        0.5 * (b.cosh() + b.cos() - s * (b.sinh() + b.sin()))
    };
    println!("S1 Euler-Bernoulli {root:e} Pa, measured {:e} Pa", at(0.0));
    c.at_most("S1 the root", (at(0.0) / root - 1.0).abs(), 0.02);
    println!(
        "S2 Euler-Bernoulli {:e} Pa, measured {:e} Pa",
        root * share(2.0 * h),
        at(2.0 * h)
    );
    c.at_most("S2 at 2h", (at(2.0 * h) / (root * share(2.0 * h)) - 1.0).abs(), 0.005);
    let e = number(&r.stress()["energy"]["relative_difference"]);
    c.at_most("E2 the energy of the slender beam", e, 1e-6);
    c.finish();
}

/// R1, R2: the radial bar: `rho Omega^2 L^2/2` and `E pi d/(2 L)` at the root.
#[test]
fn r1_the_radial_bar_and_its_mean() {
    let mut c = Checks(Vec::new());
    let at = |speed: &str, more: &str| {
        let ask = asked(
            1,
            &format!("speed = {speed}\ndisplacement = \"0.1 mm\"\nset = \"xmax\""),
        );
        ran("r1", &format!("{}{more}\n{ask}", bar("[50.0, 100.0]")))
    };
    let (fast, slow, plain) = (
        at("100.0", ""),
        at("50.0", ""),
        at("100.0", "stress_stiffening = false\n"),
    );
    let mean = |r: &Ran| number(&r.stress()["mean"]["von_mises_max"]["value"]);
    let alternating = number(&fast.stress()["alternating"]["von_mises_max"]["value"]);
    let (m, a) = (7850.0 * 1e4 / 2.0, 2e11 * PI * 1e-4 / 2.0);
    println!(
        "R1 mean {:e} of {m:e}, alternating {alternating:e} of {a:e}",
        mean(&fast)
    );
    c.at_most("R1 mean", (mean(&fast) / m - 1.0).abs(), 1e-3);
    c.at_most("R1 alternating", (alternating / a - 1.0).abs(), 2e-3);
    c.at_most("R2 four times", (mean(&fast) / mean(&slow) / 4.0 - 1.0).abs(), 1e-12);
    c.at_most("R2 without stiffening", (mean(&plain) / mean(&fast) - 1.0).abs(), 1e-12);
    c.finish();
}

// ----------------------------------------------------------------------------------------- the amplitude, sign and phase

/// The files of the two runs hold the same fields.
fn same_fields(c: &mut Checks, name: &str, a: &Ran, b: &Ran) {
    for f in ["stress", "strain", "displacement", "alternating_von_mises"] {
        c.at_most(&format!("{name} {f}"), rows_apart(&a.field(f), &b.field(f)), 1e-12);
    }
}

/// A1: the stated displacement is there, and the reported modal coordinate gives the same fields.
#[test]
fn a1_the_amplitude_is_the_stated_one() {
    let mut c = Checks(Vec::new());
    let base = a_box("hex8") + "[analysis]\ntype = \"modal\"\nmodes = 4\n\n";
    let r = ran("a1", &format!("{base}{}", asked(1, TIP)));
    let CaseRun::Solid(s) = &r.run else {
        panic!("a modal run")
    };
    let tip = s.setup.model.mesh().node_set("xmax").unwrap();
    let u = r.field("displacement");
    let size = |k: &usize| u[*k].iter().map(|x| x * x).sum::<f64>().sqrt();
    let largest = tip.iter().map(size).fold(0.0, f64::max);
    c.at_most("A1 the tip", (largest / 1e-3 - 1.0).abs(), 1e-12);
    let a = &r.stress()["amplitude"];
    println!("A1 {a}");
    let coordinate = number(&a["modal_coordinate"]);
    let k = a["positive_at"]["node"].as_u64().unwrap() as usize;
    let on = ["x", "y", "z"]
        .iter()
        .position(|x| a["positive_at"]["component"] == *x)
        .unwrap();
    c.holds(
        "A1 the reference is positive",
        u[k][on] > 0.0,
        &format!("{:e}", u[k][on]),
    );
    c.holds(
        "A1 the meaning is in the report",
        r.stress()["meaning"] == MODE_STRESS_MEANING,
        "",
    );
    c.holds("A1 no mean without one", r.stress()["mean"].is_null(), "null");
    let again = ran(
        "a1-again",
        &format!("{base}{}", asked(1, &format!("modal_coordinate = {coordinate:?}"))),
    );
    let k2 = again.stress()["amplitude"]["positive_at"].clone();
    println!("A1 the reference over all nodes: {k2}");
    same_fields(&mut c, "A1 modal coordinate", &again, &r);
    c.finish();
}

/// The first Coriolis mode of a shaft, and its stress with the mode times `e^{i turn}`.
fn turned(run: &CaseRun, turn: f64) -> ModeStress {
    let CaseRun::Part2(r) = run else {
        panic!("a Coriolis run")
    };
    let Part2Outcome::Coriolis { speeds, .. } = &r.outcome else {
        panic!("a Coriolis outcome")
    };
    let Some(Part2Analysis::Coriolis {
        axis, origin, options, ..
    }) = &r.setup.time_random
    else {
        panic!("a Coriolis analysis")
    };
    let part = RotatingPart::new(&r.setup.model, *axis, *origin, options).unwrap();
    let m = &speeds[0].modes[0];
    let (s, k) = turn.sin_cos();
    let re: Vec<f64> = m.re.iter().zip(&m.im).map(|(a, b)| k * a - s * b).collect();
    let im: Vec<f64> = m.re.iter().zip(&m.im).map(|(a, b)| k * b + s * a).collect();
    let mode = Mode {
        re: &re,
        im: Some(&im),
        eigenvalue: m.eigenvalue,
    };
    let amplitude = Amplitude::LargestDisplacement {
        set: "xmax".to_string(),
        value: 1e-3,
    };
    let about = About::Spin {
        part: &part,
        speed: SPEED,
        unit: part.unit_prestress(),
    };
    mode_stress(&r.setup.model, &mode, &amplitude, &about).unwrap()
}

/// N1: the sign and the phase of the solver do not reach the result.
#[test]
fn n1_sign_and_phase_of_the_mode_do_not_matter() {
    let mut c = Checks(Vec::new());
    let r = ran(
        "n1",
        &format!("{}{}", shaft(0.12), asked(1, &format!("speed = {SPEED:?}\n{TIP}"))),
    );
    let a = turned(&r.run, 0.0);
    let flat = |v: &[[f64; 6]]| v.iter().flatten().copied().collect::<Vec<f64>>();
    for turn in [0.7, PI, 2.5] {
        let b = turned(&r.run, turn);
        let (ia, ib) = (a.field_im.as_ref().unwrap(), b.field_im.as_ref().unwrap());
        let d = [
            apart(&b.re, &a.re),
            apart(b.im.as_ref().unwrap(), a.im.as_ref().unwrap()),
            apart(&flat(b.field_re.stress()), &flat(a.field_re.stress())),
            apart(&flat(ib.stress()), &flat(ia.stress())),
            (b.modal_coordinate / a.modal_coordinate - 1.0).abs(),
        ];
        println!("N1 turned by {turn}: {d:?}, reference {:?}", b.reference);
        c.at_most(
            &format!("N1 turned by {turn}"),
            d.iter().copied().fold(0.0, f64::max),
            1e-12,
        );
    }
    // a real mode with the other sign
    let CaseRun::Part2(p) = &r.run else {
        panic!("a Coriolis run")
    };
    let model = &p.setup.model;
    let Part2Outcome::Coriolis { speeds, .. } = &p.outcome else {
        panic!("a Coriolis outcome")
    };
    let phi = &speeds[0].modes[0].re;
    let minus: Vec<f64> = phi.iter().map(|x| -x).collect();
    let of = |re: &[f64]| {
        let mode = Mode {
            re,
            im: None,
            eigenvalue: 1e6,
        };
        mode_stress(model, &mode, &Amplitude::ModalCoordinate(1e-3), &About::Rest).unwrap()
    };
    c.at_most("N1 the other sign", apart(&of(&minus).re, &of(phi).re), 1e-12);
    c.finish();
}

// ------------------------------------------------------------------------------------------------------- complex modes

/// C1: amplitude and phase give the stress of the displacement at any instant.
#[test]
fn c1_amplitude_and_phase_over_the_cycle() {
    let mut c = Checks(Vec::new());
    let r = ran(
        "c1",
        &format!("{}{}", shaft(0.12), asked(1, &format!("speed = {SPEED:?}\n{TIP}"))),
    );
    let CaseRun::Part2(p) = &r.run else {
        panic!("a Coriolis run")
    };
    let model = &p.setup.model;
    let (ur, ui) = (r.field("displacement_re"), r.field("displacement_im"));
    let (amplitude, phase) = (r.field("stress_amplitude"), r.field("stress_phase"));
    let top = amplitude.iter().flatten().copied().fold(0.0, f64::max);
    let twisted = phase
        .iter()
        .flatten()
        .filter(|x| x.abs() > 1.0 && x.abs() < 179.0)
        .count();
    c.holds(
        "C1 the mode is complex",
        twisted > 0,
        &format!("{twisted} phases between"),
    );
    let dofs = model.dof_map();
    for wt in [0.0f64, 0.4, 1.3, 2.9, 5.0] {
        let mut u = vec![0.0; dofs.n_equations()];
        for (n, (a, b)) in ur.iter().zip(&ui).enumerate() {
            for k in 0..3 {
                // Re((re + i im) e^{i wt})
                u[dofs.equation(n, k).unwrap()] = a[k] * wt.cos() - b[k] * wt.sin();
            }
        }
        let f = IntegrationPointField::compute(model, &u).unwrap();
        let known = rcfd_fem::recover::nodal_average_per_material(model, &f, f.stress()).unwrap();
        let mut worst = 0.0f64;
        for (n, s) in known.iter().enumerate() {
            for k in 0..6 {
                let told = amplitude[n][k] * (wt + phase[n][k].to_radians()).cos();
                worst = worst.max((told - s[0][k]).abs() / top);
            }
        }
        c.at_most(&format!("C1 at {wt} rad"), worst, 1e-12);
    }
    c.finish();
}

/// C2: on a whirling square shaft the bending stress runs around the section.
#[test]
fn c2_the_stress_runs_around_a_whirling_shaft() {
    let mut c = Checks(Vec::new());
    let mut turns = Vec::new();
    for mode in [1, 2] {
        let r = ran(
            "c2",
            &format!("{}{}", shaft(0.1), asked(mode, &format!("speed = {SPEED:?}\n{TIP}"))),
        );
        let CaseRun::Part2(p) = &r.run else {
            panic!("a Coriolis run")
        };
        let nodes = p.setup.model.mesh().nodes();
        let near = |q: [f64; 3]| {
            let hit = |p: &[f64; 3]| (0..3).all(|k| (p[k] - q[k]).abs() < 1e-9);
            nodes.iter().position(hit).unwrap()
        };
        let (y, z) = (near([0.1, 0.05, 0.0]), near([0.1, 0.0, 0.05]));
        let (a, f) = (r.field("stress_amplitude"), r.field("stress_phase"));
        let turn = (f[z][0] - f[y][0]).to_radians();
        let turn = (turn + PI).rem_euclid(2.0 * PI) - PI;
        println!(
            "C2 mode {mode}: {} turn {turn}, amplitudes {:e} {:e}",
            r.stress()["whirl"],
            a[y][0],
            a[z][0]
        );
        c.at_most(
            &format!("C2 mode {mode} a quarter"),
            (turn.abs() - 0.5 * PI).abs(),
            1e-5,
        );
        c.at_most(
            &format!("C2 mode {mode} equal amplitudes"),
            (a[y][0] / a[z][0] - 1.0).abs(),
            1e-5,
        );
        turns.push(turn);
    }
    c.holds("C2 the other way", turns[0] * turns[1] < 0.0, &format!("{turns:?}"));
    c.finish();
}

// ------------------------------------------------------------------------------------------------- the file and the report

/// P1, V1: the principal values rebuild the tensors, and the report's extremes are those of the arrays.
#[test]
fn v1_the_file_and_the_report() {
    let mut c = Checks(Vec::new());
    let text = a_box("tet10") + TENSION + "[prestressed_modal]\nmodes = 4\n\n" + &asked(3, TIP);
    let r = ran("v1", &text);
    let rebuilt = |values: &str, directions: &str| -> Vec<Vec<f64>> {
        let v = r.field(values);
        let d: Vec<_> = (1..=3).map(|k| r.field(&format!("{directions}{k}"))).collect();
        let entry = |n: usize, i: usize, j: usize| (0..3).map(|k| v[n][k] * d[k][n][i] * d[k][n][j]).sum::<f64>();
        (0..v.len())
            .map(|n| {
                [(0, 0), (1, 1), (2, 2), (0, 1), (1, 2), (2, 0)]
                    .map(|(i, j)| entry(n, i, j))
                    .to_vec()
            })
            .collect()
    };
    let stress = r.field("stress");
    let strain: Vec<Vec<f64>> = r
        .field("strain")
        .iter()
        .map(|e| (0..6).map(|k| if k < 3 { e[k] } else { 0.5 * e[k] }).collect())
        .collect();
    c.at_most(
        "P1 stress",
        rows_apart(&rebuilt("principal_stress", "principal_direction_"), &stress),
        1e-12,
    );
    let of_strain = rebuilt("principal_strain", "principal_strain_direction_");
    c.at_most("P1 strain", rows_apart(&of_strain, &strain), 1e-12);
    let top = |v: &[Vec<f64>]| {
        let mut best = (f64::NEG_INFINITY, 0);
        for (n, x) in v.iter().enumerate() {
            if x[0] > best.0 {
                best = (x[0], n);
            }
        }
        best
    };
    let s = r.stress();
    for (name, told) in [
        ("alternating_von_mises", &s["alternating"]["von_mises_max"]),
        ("mean_von_mises", &s["mean"]["von_mises_max"]),
        ("equivalent_strain", &s["strain"]["equivalent_max"]),
    ] {
        let (value, node) = top(&r.field(name));
        let same = number(&told["value"]) == value && told["node"].as_u64() == Some(node as u64);
        c.holds(
            &format!("V1 {name}"),
            same,
            &format!("{value:e} at {node}, told {told}"),
        );
    }
    for (name, v, told) in [
        ("stress", &stress, &s["alternating"]["component_max"]),
        ("strain", &r.field("strain"), &s["strain"]["component_max"]),
    ] {
        let own: Vec<f64> = (0..6)
            .map(|k| v.iter().map(|x| x[k].abs()).fold(0.0, f64::max))
            .collect();
        c.holds(
            &format!("V1 {name} components"),
            *told == serde_json::json!(own),
            &format!("{own:?}"),
        );
    }
    let principal = r
        .field("principal_stress")
        .iter()
        .map(|p| p[0].max(-p[2]))
        .fold(0.0, f64::max);
    let told = number(&s["alternating"]["principal_max"]["value"]);
    c.holds(
        "V1 principal",
        told == principal,
        &format!("{principal:e}, told {told:e}"),
    );
    let again = mode_stress_of(&r.run).unwrap().unwrap();
    c.holds(
        "V1 asked again",
        again.vtu == r.text("mode_stress.vtu") && again.report == *s,
        "the same",
    );
    let sample = von_mises_of(None, &six(&stress[0]), None).0;
    c.holds(
        "V1 the library's number",
        sample == r.field("alternating_von_mises")[0][0],
        &format!("{sample:e}"),
    );
    c.finish();
}

/// D2: the table changes no other file and no other entry of the report.
#[test]
fn d2_the_other_files_stay() {
    let mut c = Checks(Vec::new());
    let modal = a_box("hex8") + "[analysis]\ntype = \"modal\"\nmodes = 4\n\n";
    let stiff = a_box("hex8") + TENSION + "[prestressed_modal]\nmodes = 4\n\n";
    let turning = bar("[50.0, 100.0]");
    let spin = "speed = 100.0\n";
    for (name, text, at, file) in [
        ("modal", &modal, "", "result.vtu"),
        ("pre-stressed", &stiff, "", "result.vtu"),
        ("rotating", &turning, spin, "campbell.csv"),
        ("Coriolis", &shaft(0.12), "speed = 900.0\n", "campbell.csv"),
    ] {
        let (with, without) = (
            ran("d2-with", &format!("{text}\n{}", asked(1, &format!("{at}{TIP}")))),
            ran("d2-without", text),
        );
        c.holds(
            &format!("D2 {name} {file}"),
            with.text(file) == without.text(file),
            "equal",
        );
        let (mut a, mut b) = (with.report.clone(), without.report.clone());
        let list = |v: &mut Value| -> Vec<String> {
            let o = v.as_object_mut().unwrap().remove("outputs").unwrap();
            o.as_object().unwrap().keys().cloned().collect()
        };
        let (mut la, lb) = (list(&mut a), list(&mut b));
        let had = a.as_object_mut().unwrap().remove("mode_stress").is_some();
        la.retain(|k| k != "mode_stress_vtu");
        c.holds(
            &format!("D2 {name} report"),
            had && a == b && la == lb,
            &format!("outputs {la:?}"),
        );
    }
    let quiet = ran("d2-quiet", &format!("{modal}{}", asked(1, &format!("{TIP}vtu = \"\""))));
    let none = !quiet.dir.join("mode_stress.vtu").exists() && !quiet.stress().is_null();
    c.holds("D2 an empty name", none, "the report alone");
    c.finish();
}

// ---------------------------------------------------------------------------------------------------------- the refusals

/// X1: every refusal at its key and line.
#[test]
fn x1_the_refusals() {
    let mut c = Checks(Vec::new());
    let modal = a_box("hex8") + "[analysis]\ntype = \"modal\"\nmodes = 4\n\n";
    let turning = bar("[0.0, 100.0]") + "\n";
    let cyclic = "[cyclic]\nsectors = 12\n\n[cyclic_modal]\nharmonics = [0]\n\n";
    let harmonic = "[harmonic]\nfrequencies = [100.0]\n\n";
    let buckling = "[buckling]\nfactors = 1\n\n";
    let hex8 = a_box("hex8");
    let table = "mode_stress";
    let cases: Vec<(&str, String, &str, &str)> = vec![
        (
            "no amplitude",
            format!("{modal}{}", asked(1, "")),
            table,
            "[mode_stress]",
        ),
        (
            "two amplitudes",
            format!("{modal}{}", asked(1, &format!("{TIP}modal_coordinate = 1.0"))),
            "mode_stress.modal_coordinate",
            "modal_coordinate",
        ),
        (
            "zero",
            format!("{modal}{}", asked(1, "modal_coordinate = 0.0")),
            "mode_stress.modal_coordinate",
            "modal_coordinate",
        ),
        (
            "negative",
            format!("{modal}{}", asked(1, "displacement = \"-1 mm\"\nset = \"xmax\"")),
            "mode_stress.displacement",
            "displacement",
        ),
        (
            "no set",
            format!("{modal}{}", asked(1, "displacement = \"1 mm\"")),
            "mode_stress.set",
            "[mode_stress]",
        ),
        (
            "unknown set",
            format!("{modal}{}", asked(1, "displacement = \"1 mm\"\nset = \"tip\"")),
            "mode_stress.set",
            "set = \"tip\"",
        ),
        (
            "set alone",
            format!("{modal}{}", asked(1, "modal_coordinate = 1.0\nset = \"xmax\"")),
            "mode_stress.set",
            "set = \"xmax\"",
        ),
        (
            "no mode",
            format!("{modal}[mode_stress]\n{TIP}"),
            "mode_stress.mode",
            "[mode_stress]",
        ),
        (
            "mode 0",
            format!("{modal}{}", asked(0, TIP)),
            "mode_stress.mode",
            "mode = 0",
        ),
        (
            "mode 5 of 4",
            format!("{modal}{}", asked(5, TIP)),
            "mode_stress.mode",
            "mode = 5",
        ),
        (
            "a speed at rest",
            format!("{modal}{}", asked(1, &format!("speed = 1.0\n{TIP}"))),
            "mode_stress.speed",
            "speed",
        ),
        (
            "no speed",
            format!("{turning}{}", asked(1, TIP)),
            "mode_stress.speed",
            "[mode_stress]",
        ),
        (
            "another speed",
            format!("{turning}{}", asked(1, &format!("speed = 99.0\n{TIP}"))),
            "mode_stress.speed",
            "speed = 99.0",
        ),
        (
            "unknown key",
            format!("{modal}{}", asked(1, &format!("{TIP}scale = 2.0"))),
            "mode_stress.scale",
            "scale",
        ),
        (
            "the name of the result",
            format!("{modal}{}", asked(1, &format!("{TIP}vtu = \"result.vtu\""))),
            "mode_stress.vtu",
            "vtu = \"result.vtu\"",
        ),
        (
            "the name of the table",
            format!(
                "{turning}{}",
                asked(1, &format!("speed = 100.0\n{TIP}vtu = \"campbell.csv\""))
            ),
            "mode_stress.vtu",
            "vtu = \"campbell.csv\"",
        ),
        (
            "static",
            format!("{hex8}{TENSION}{}", asked(1, TIP)),
            table,
            "[mode_stress]",
        ),
        (
            "buckling",
            format!("{hex8}{TENSION}{buckling}{}", asked(1, TIP)),
            table,
            "[mode_stress]",
        ),
        (
            "a sector",
            format!("{hex8}{cyclic}{}", asked(1, TIP)),
            table,
            "[mode_stress]",
        ),
        (
            "harmonic",
            format!("{hex8}{TENSION}{harmonic}{}", asked(1, TIP)),
            table,
            "[mode_stress]",
        ),
    ];
    for (name, text, path, marker) in cases {
        let refused = SolidCase::parse_toml_in(&text, Path::new(".")).and_then(|x| x.build().map(|_| ()));
        let Err(d) = refused else {
            c.holds(&format!("X1 {name}"), false, "not refused");
            continue;
        };
        // the line: that of the marker within the table
        let start = text.find("[mode_stress]").unwrap();
        let line = text[..start + text[start..].find(marker).unwrap()]
            .matches('\n')
            .count()
            + 1;
        let hit = d.iter().find(|x| x.path == path);
        let ok = hit.is_some_and(|x| x.line == Some(line));
        c.holds(
            &format!("X1 {name}"),
            ok,
            &format!("{} (line {line} expected)", messages(&d)),
        );
    }
    // after the solution: a loss of stiffness, a mode that grows; and the entry that writes no file
    let dir = scratch("x1");
    let file = dir.join("case.toml");
    let lost = bar("[0.0, 9000.0]") + "stress_stiffening = false\n\n" + &asked(1, &format!("speed = 9000.0\n{TIP}"));
    std::fs::write(&file, lost).unwrap();
    let d = run_solid_case_any(&file, None).err().unwrap_or_default();
    let ok = d.len() == 1 && d[0].path == "mode_stress.speed" && !dir.join("mode_stress.vtu").exists();
    c.holds("X1 a loss of stiffness", ok, &messages(&d));
    let _ = std::fs::remove_dir_all(&dir);
    let mut r = ran(
        "x1-grows",
        &format!("{}{}", shaft(0.12), asked(1, &format!("speed = {SPEED:?}\n{TIP}"))),
    );
    if let CaseRun::Part2(p) = &mut r.run {
        if let Part2Outcome::Coriolis { speeds, .. } = &mut p.outcome {
            speeds[0].modes[0].growth = 1.0;
        }
    }
    let d = mode_stress_of(&r.run).err().unwrap_or_default();
    c.holds(
        "X1 a mode that grows",
        d.len() == 1 && d[0].path == "mode_stress.mode",
        &messages(&d),
    );
    let text = format!("{modal}{}", asked(1, TIP));
    let setup = SolidCase::parse_toml_in(&text, Path::new("."))
        .unwrap()
        .build()
        .unwrap();
    let d = run(setup).err().unwrap_or_default();
    c.holds(
        "X1 the entry without files",
        d.len() == 1 && d[0].path == table,
        &messages(&d),
    );
    c.finish();
}
