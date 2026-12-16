//! F-1073 (ADR 1121): a speed history on the solid case's transient path, `[transient.speed_history]`. Checks A1, B1, C1,
//! D1, E1 (with the negative controls N1 to N5), G2 and U2 of the registration, and H1 of registration 2 (B1 with its sign), on the rod of ADR 1121 (Hex8, 20 x 1 x 1,
//! from r0 = 0.5 to R = 1.5 on the x axis, clamped at the hub, turning about z through the origin).

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{
    run_dynamic, run_solid_case_any, speed_history_loads, CaseRun, DynamicOutcome, DynamicRun, SolidCase, SpeedHistory,
};
use rcfd_fem::assemble::stiffness;
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::rotating::{coriolis_matrix, spin_softening_mass};
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::transient::{Integrator, LoadHistory, Method, TransientOptions};
use rcfd_fem::{Load, SolidModel};
use serde_json::Value;
use std::path::{Path, PathBuf};

const E: f64 = 2.0e11;
const RHO: f64 = 7850.0;
const R0: f64 = 0.5;
const R: f64 = 1.5;
const W: f64 = 0.1;
const AREA: f64 = W * W;
const DT: f64 = 0.01;
const AXIS: [f64; 3] = [0.0, 0.0, 1.0];

/// Measured values against registered limits; every row is printed, the test fails at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value <= limit;
        println!(
            "{name}: {value:.3e} (limit <= {limit:.1e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(name.to_string());
        }
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(name.to_string());
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

fn cases() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("solid_cases_si")
}

/// The rod of ADR 1121 with `steps` steps and the lines of `[transient.speed_history]`.
fn rod(steps: u64, history: &str) -> String {
    format!(
        "title = \"F-1073 rod\"\n\n[mesh]\nelement = \"hex8\"\norigin = [0.5, -0.05, -0.05]\nlengths = [1.0, 0.1, 0.1]\n\
         divisions = [20, 1, 1]\n\n[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.0\ndensity = 7850.0\n\n\
         [constraints.hub]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n[transient]\ntime_step = 0.01\n\
         steps = {steps}\nmethod = \"generalised_alpha\"\nrho_inf = 0.0\n\n[transient.speed_history]\n{history}"
    )
}

const AXIS_LINE: &str = "axis = [0.0, 0.0, 1.0]\n";

fn run_text(text: &str) -> DynamicRun {
    let case = SolidCase::parse_toml_in(text, &cases()).unwrap_or_else(|d| panic!("{d:?}"));
    run_dynamic(case.build().unwrap_or_else(|d| panic!("{d:?}"))).unwrap_or_else(|d| panic!("{d:?}"))
}

fn last_displacement(run: &DynamicRun) -> Vec<f64> {
    match &run.outcome {
        DynamicOutcome::Transient(h) => h.displacement.clone(),
        _ => panic!("not a transient run"),
    }
}

fn history_of(run: &DynamicRun) -> SpeedHistory {
    run.setup.speed_history.clone().expect("a speed history")
}

/// `sum_j table_j(t) pattern_j`.
fn load_at(loads: &[LoadHistory], t: f64) -> Vec<f64> {
    let mut f = vec![0.0; loads[0].pattern.len()];
    for l in loads {
        let s = l.table.value(t).unwrap();
        for (fi, p) in f.iter_mut().zip(&l.pattern) {
            *fi += s * p;
        }
    }
    f
}

fn max_abs(v: &[f64]) -> f64 {
    v.iter().fold(0.0f64, |m, x| m.max(x.abs()))
}

fn rel_diff(a: &[f64], b: &[f64]) -> f64 {
    let d = a.iter().zip(b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs()));
    d / max_abs(b)
}

/// The model with only the centrifugal load at `omega`.
fn centrifugal_model(model: &SolidModel, omega: f64) -> SolidModel {
    let mut m = model.without_loads();
    m.add_load(Load::centrifugal(AXIS, [0.0; 3], omega)).unwrap();
    m
}

/// The mean of `u_x` over the nodes of each plane `x = r0 + k h`, k = 0 .. 20.
fn plane_means(model: &SolidModel, u: &[f64]) -> Vec<f64> {
    let h = (R - R0) / 20.0;
    let mut sum = [0.0; 21];
    let mut count = [0usize; 21];
    let dofs = model.dof_map();
    for (node, x) in model.mesh().nodes().iter().enumerate() {
        let k = ((x[0] - R0) / h).round() as usize;
        sum[k] += u[dofs.equation(node, 0).unwrap()];
        count[k] += 1;
    }
    sum.iter().zip(&count).map(|(s, &c)| s / c as f64).collect()
}

/// A1 and B1: the rod under `omega = 100 t` at 100, 200 and 300 rad/s.
fn ramp_runs() -> Vec<(f64, DynamicRun)> {
    let history = format!("times = [0.0, 3.0]\nspeeds = [0.0, 300.0]\n{AXIS_LINE}");
    [100u64, 200, 300]
        .into_iter()
        .map(|steps| (steps as f64, run_text(&rod(steps, &history))))
        .collect()
}

#[test]
fn a1_axial_force_at_each_speed() {
    let mut ck = Checks::new();
    let h = (R - R0) / 20.0;
    for (steps, run) in ramp_runs() {
        let omega = steps * DT * 100.0;
        let model = &run.setup.model;
        let means = plane_means(model, &last_displacement(&run));
        let c = RHO * AREA * omega * omega / 2.0;
        let mut worst = 0.0f64;
        for k in 0..20 {
            let n = E * AREA * (means[k + 1] - means[k]) / h;
            let r_mid = R0 + (k as f64 + 0.5) * h;
            let exact = c * (R * R - r_mid * r_mid - h * h / 12.0);
            worst = worst.max((n / exact - 1.0).abs());
        }
        ck.at_most(&format!("A1 omega = {omega} rad/s, worst slab"), worst, 1e-6);
    }
    ck.finish();
}

#[test]
fn b1_root_moment_under_constant_alpha() {
    let mut ck = Checks::new();
    let alpha = 100.0;
    let line = (R.powi(3) - R0.powi(3)) / 3.0 - R0 * (R * R - R0 * R0) / 2.0;
    // B1' (ADR 1121 registration 2): the d'Alembert sign; D6's sign gave -4585.708333 N m (addendum 1).
    let expected = RHO * alpha * (AREA * line + (R - R0) * W.powi(4) / 12.0);
    for (steps, run) in ramp_runs() {
        let model = &run.setup.model;
        let u = last_displacement(&run);
        let loads = speed_history_loads(model, &history_of(&run), DT, steps as u64).unwrap();
        let f = load_at(&loads, steps * DT);
        let k = stiffness(model).unwrap();
        let mut ku = vec![0.0; k.n];
        k.matvec(&u, &mut ku);
        let dofs = model.dof_map();
        let mut moment = 0.0;
        for &node in model.mesh().node_set("xmin").unwrap() {
            let e = dofs.equation(node, 0).unwrap();
            moment -= model.mesh().nodes()[node][1] * (ku[e] - f[e]);
        }
        println!("B1 t = {} s: M_z = {moment:.9e}, expected {expected:.9e}", steps * DT);
        ck.at_most(
            &format!("B1 t = {} s", steps * DT),
            (moment / expected - 1.0).abs(),
            1e-6,
        );
    }
    ck.finish();
}

#[test]
fn c1_constant_speed_settles_to_static() {
    let mut ck = Checks::new();
    let run = run_text(&rod(
        200,
        &format!("times = [0.0, 1.0, 2.0]\nspeeds = [0.0, 100.0, 100.0]\n{AXIS_LINE}"),
    ));
    let model = &run.setup.model;
    let u = last_displacement(&run);
    let result = solve_static(&centrifugal_model(model, 100.0), &StaticOptions::default()).unwrap();
    let dofs = model.dof_map();
    let mut want = vec![0.0; u.len()];
    for node in 0..model.mesh().nodes().len() {
        for c in 0..3 {
            if let Some(e) = dofs.equation(node, c) {
                want[e] = result.displacement(node)[c];
            }
        }
    }
    ck.at_most("C1 max |u - u_static| / max |u_static|", rel_diff(&u, &want), 1e-8);
    ck.finish();
}

#[test]
fn d1_load_equals_static_centrifugal() {
    let mut ck = Checks::new();
    let run = run_text(&rod(
        100,
        &format!("times = [0.0, 1.0]\nspeeds = [100.0, 100.0]\n{AXIS_LINE}"),
    ));
    let model = &run.setup.model;
    let loads = speed_history_loads(model, &history_of(&run), DT, 100).unwrap();
    let f = load_at(&loads, 50.0 * DT);
    let static_load = nodal_load_vector(&centrifugal_model(model, 100.0), &[]).unwrap();
    ck.at_most(
        "D1 load against the static centrifugal pattern",
        rel_diff(&f, &static_load),
        1e-12,
    );
    ck.finish();
}

/// The diagnostics of a text: of the reader, else of the build, else of the run; empty when all pass.
fn problems(text: &str) -> Vec<Diagnostic> {
    let case = match SolidCase::parse_toml_in(text, &cases()) {
        Err(d) => return d,
        Ok(c) => c,
    };
    match case.build() {
        Err(d) => d,
        Ok(setup) => run_dynamic(setup).err().unwrap_or_default(),
    }
}

fn line(text: &str, start: &str) -> Option<usize> {
    text.lines()
        .position(|l| l.trim_start().starts_with(start))
        .map(|i| i + 1)
}

fn refused(ck: &mut Checks, name: &str, text: &str, key: &str, at: &str) {
    let d = problems(text);
    let path = format!("transient.speed_history.{key}");
    let want = line(text, at);
    let hit = d.iter().any(|x| x.path == path && x.line == want);
    ck.holds(name, hit, &format!("{path} at line {want:?}: {d:?}"));
}

#[test]
fn e1_non_increasing_time_refused() {
    let mut ck = Checks::new();
    let ok = format!("speeds = [0.0, 1.0]\n{AXIS_LINE}");
    refused(
        &mut ck,
        "E1 times = [0.0, 1.0, 1.0]",
        &rod(
            10,
            &format!("times = [0.0, 1.0, 1.0]\nspeeds = [0.0, 1.0, 2.0]\n{AXIS_LINE}"),
        ),
        "times",
        "times",
    );
    refused(
        &mut ck,
        "N1 speeds of another length",
        &rod(
            10,
            &format!("times = [0.0, 1.0]\nspeeds = [0.0, 1.0, 2.0]\n{AXIS_LINE}"),
        ),
        "speeds",
        "speeds",
    );
    refused(
        &mut ck,
        "N2 no axis",
        &rod(10, "times = [0.0, 1.0]\nspeeds = [0.0, 1.0]\n"),
        "axis",
        "[transient.speed_history]",
    );
    refused(
        &mut ck,
        "N3 a run beyond the table",
        &rod(100, &format!("times = [0.0, 0.5]\n{ok}")),
        "times",
        "times",
    );
    refused(
        &mut ck,
        "N4 an unknown key",
        &rod(10, &format!("times = [0.0, 1.0]\n{ok}file = \"speed.csv\"\n")),
        "file",
        "file",
    );
    let supports = "\n[supports.tip]\nkind = \"spring\"\nset = \"xmax\"\ncomponent = \"x\"\nstiffness = 1.0e6\n";
    refused(
        &mut ck,
        "N5 coriolis on the transformation path",
        &(rod(10, &format!("times = [0.0, 1.0]\n{ok}coriolis = true\n")) + supports),
        "coriolis",
        "coriolis",
    );
    ck.finish();
}

#[test]
fn g2_case_equals_library_with_rotation() {
    let mut ck = Checks::new();
    let run = run_text(&rod(
        50,
        &format!("times = [0.0, 1.0]\nspeeds = [0.0, 100.0]\n{AXIS_LINE}coriolis = true\nspin_softening = true\n"),
    ));
    let model = &run.setup.model;
    let history = history_of(&run);
    let loads = speed_history_loads(model, &history, DT, 50).unwrap();
    let options = TransientOptions::new(DT).method(Method::GeneralisedAlpha { rho_inf: 0.0 });
    let c = coriolis_matrix(model, AXIS, None).unwrap();
    let p = spin_softening_mass(model, AXIS, None).unwrap();
    let mut it = Integrator::new(model, &loads, &options)
        .unwrap()
        .with_rotation(Some(&c), Some(&p), history.omega_table().unwrap())
        .unwrap();
    let n = model.dof_map().n_equations();
    it.start(0.0, &vec![0.0; n], &vec![0.0; n]).unwrap();
    it.run(50).unwrap();
    let want = it.displacement().unwrap();
    let got = last_displacement(&run);
    let same = got.iter().zip(&want).all(|(a, b)| a.to_bits() == b.to_bits());
    println!("G2 bit-identical: {same}");
    ck.at_most("G2 case against library", rel_diff(&got, &want), 1e-12);
    ck.finish();
}

fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[test]
fn u2_case_files_without_the_key_keep_their_bits() {
    let mut ck = Checks::new();
    let r0 = [
        ("transient_bar", [0xdd368854a166aba7u64, 0x25c60e9913afc2c0]),
        ("transient_bar_fine", [0x1ea51d8c7f1feaa9, 0x83760a19a45060fa]),
    ];
    let mut equal = 0;
    for (name, want) in r0 {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1073").join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let run = match run_solid_case_any(cases().join(format!("{name}.toml")), Some(&dir)) {
            Ok(CaseRun::Dynamic(r)) => r,
            other => panic!("{name}: {:?}", other.err()),
        };
        let mut report = run.report.clone();
        if let Value::Object(m) = &mut report {
            m.remove("outputs");
        }
        let mut files = Vec::new();
        for p in &run.written {
            if p.extension().is_some_and(|e| e != "json") {
                files.extend(std::fs::read(p).unwrap());
            }
        }
        let got = [fnv(serde_json::to_string(&report).unwrap().into_bytes()), fnv(files)];
        equal += (0..2).filter(|&k| got[k] == want[k]).count();
        println!("U2 {name}: [{:#018x}, {:#018x}]", got[0], got[1]);
    }
    ck.holds("U2", equal == 4, &format!("{equal} of 4 digests equal f1142's R0"));
    ck.finish();
}

/// H1 (ADR 1121 registration 2): under omega = 100 t the tip lags the hub, the mean u_y of the tip plane is negative.
#[test]
fn h1_tip_lags_the_hub() {
    let mut ck = Checks::new();
    let run = run_text(&rod(
        100,
        &format!("times = [0.0, 3.0]\nspeeds = [0.0, 300.0]\n{AXIS_LINE}"),
    ));
    let model = &run.setup.model;
    let u = last_displacement(&run);
    let dofs = model.dof_map();
    let tip = model.mesh().node_set("xmax").unwrap();
    let mean = tip.iter().map(|&n| u[dofs.equation(n, 1).unwrap()]).sum::<f64>() / tip.len() as f64;
    ck.holds(
        "H1",
        mean < 0.0,
        &format!("mean u_y of the tip plane {mean:.6e} (limit < 0)"),
    );
    ck.finish();
}
