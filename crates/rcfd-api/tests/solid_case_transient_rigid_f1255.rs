//! F-1255 (ADR 1334): `[transient]` of the solid case with a rigid set. A bar with a rigid region from rest under a step
//! load (R1) and from its first mode (M1, T1 to T5, N1), a block whose rigid region turns (T6), and the region by `set`
//! against `element_set` (K1). The closed forms are those of the average-acceleration step. Every value is printed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, DynamicOutcome, DynamicRun, TransientHistory};
use rcfd_fem::builders::hex_box;
use rcfd_fem::SolidMesh;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use serde_json::Value;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

/// Measured values against registered limits; every row is printed, the test fails at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value <= limit, &format!("{value:.3e} (limit <= {limit:e})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

const E: f64 = 2e11;
const RHO: f64 = 7850.0;
const TRACTION: f64 = 1e6;

/// Hex8 of the unit section, 2 x 2, with the planes `xs`; from the plane `from` on the element set `region` and the node
/// set `zone`, before it the element set `soft`.
fn mesh(xs: &[f64], from: usize) -> SolidMesh {
    let n = xs.len() - 1;
    let unit = hex_box([0.0; 3], [n as f64, 1.0, 1.0], [n, 2, 2]).unwrap();
    let at = |p: &[f64; 3]| [xs[p[0].round() as usize], p[1], p[2]];
    let mut m = SolidMesh::new(unit.nodes().iter().map(at).collect()).unwrap();
    for b in unit.blocks() {
        m.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for s in unit.node_set_names() {
        m.add_node_set(s, unit.node_set(s).unwrap().to_vec()).unwrap();
    }
    for s in unit.surface_set_names() {
        m.add_surface_set(s, unit.surface_set(s).unwrap().to_vec()).unwrap();
    }
    let middle = |e: usize| unit.element_nodes(e).iter().map(|&a| unit.nodes()[a][0]).sum::<f64>() / 8.0;
    let (region, soft) = (0..unit.n_elements()).partition(|&e| middle(e) > from as f64);
    m.add_element_set("region", region).unwrap();
    m.add_element_set("soft", soft).unwrap();
    let zone = (0..unit.nodes().len()).filter(|&a| unit.nodes()[a][0] > from as f64 - 0.5);
    m.add_node_set("zone", zone.collect()).unwrap();
    m
}

fn material(set: &str, nu: f64, rho: f64) -> String {
    format!(
        "[materials.{set}]\nelement_set = \"{set}\"\nyoungs_modulus = {E:?}\npoisson_ratio = {nu:?}\ndensity = {rho:?}\n\n"
    )
}

const BY_ELEMENTS: &str = "[rigid_sets.r]\nelement_set = \"region\"\n";
const HOLD: &str = "[constraints.a]\nset = \"xmin\"\ncomponents = [\"x\"]\n\n\
                    [constraints.b]\nset = \"every\"\ncomponents = [\"y\", \"z\"]\n\n";

/// The bar of ADR 1334: `n` soft elements over 1/2, then the rigid region of length 2.
fn bar_mesh(n: usize) -> SolidMesh {
    let mut xs: Vec<f64> = (0..=n).map(|i| 0.5 * i as f64 / n as f64).collect();
    xs.extend([1.5, 2.5]);
    let mut m = mesh(&xs, n);
    m.add_node_set("every", (0..m.nodes().len()).collect()).unwrap();
    m
}

fn bar(rigid: &str) -> String {
    material("soft", 0.0, RHO) + &material("region", 0.0, RHO) + HOLD + rigid + "\n"
}

/// The block: a clamped layer of 1/16 and a rigid region of length 1 that is free to turn.
fn block_mesh() -> SolidMesh {
    mesh(&[0.0, 0.0625, 0.5625, 1.0625], 1)
}

fn block(rigid: &str) -> String {
    material("soft", 0.3, RHO)
        + &material("region", 0.3, 2700.0)
        + "[constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n"
        + rigid
        + "\n"
}

fn from_mode(omega_dt: f64, steps: usize) -> String {
    format!(
        "[transient]\ntime_step = {omega_dt:?}\nrelative_to_mode = 1\nsteps = {steps}\ninitial = \"mode\"\nmode = 1\nmodes = 2\n"
    )
}

/// `sqrt(k/m)` of the bar with one soft element and `k` (ADR 1334, Arithmetic 3).
fn single() -> (f64, f64) {
    let (h, k) = (0.5, E / 0.5);
    ((k / (2.0 * RHO + RHO * h / 3.0)).sqrt(), k)
}

fn from_rest(omega_dt: f64, steps: usize) -> String {
    let dt = omega_dt / single().0;
    format!(
        "[loads.end]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [{TRACTION:?}, 0.0, 0.0]\n\n\
         [transient]\ntime_step = {dt:?}\nsteps = {steps}\n"
    )
}

fn run(tag: &str, m: &SolidMesh, tables: &str) -> (PathBuf, Box<DynamicRun>) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1255").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let native = NativeMesh {
        solid: Some(m.clone()),
        ..Default::default()
    };
    write_file(dir.join("m.rcfdmesh"), &native).unwrap();
    let case = dir.join("case.toml");
    let text = format!("title = \"rigid set\"\n\n[mesh]\nsource = \"file\"\nfile = \"m.rcfdmesh\"\n\n{tables}");
    std::fs::write(&case, text).unwrap();
    match run_solid_case_any(&case, Some(&out)) {
        Ok(CaseRun::Dynamic(r)) => (out, r),
        Ok(_) => panic!("{tag}: not a run of ADR 0866"),
        Err(d) => panic!("{tag}: {d:?}"),
    }
}

fn history(r: &DynamicRun) -> &TransientHistory {
    match &r.outcome {
        DynamicOutcome::Transient(h) => h,
        _ => panic!("not a transient run"),
    }
}

/// The angle of one step of the average-acceleration method.
fn theta(omega_dt: f64) -> f64 {
    2.0 * (0.5 * omega_dt).atan()
}

/// The largest `|found_n - exact(n)|`; a NaN counts as infinite.
fn far(found: &[f64], exact: impl Fn(f64) -> f64) -> f64 {
    found.iter().enumerate().fold(0.0, |m, (n, x)| {
        let d = (x - exact(n as f64)).abs();
        m.max(if d.is_nan() { f64::INFINITY } else { d })
    })
}

/// The relative period error of `q_n` from its zero crossings (ADR 0389 A3).
fn period_error(q: &[f64], dt: f64, period: f64) -> f64 {
    let times: Vec<f64> = q
        .windows(2)
        .enumerate()
        .filter(|(_, w)| w[0] != 0.0 && (w[0] > 0.0) != (w[1] > 0.0))
        .map(|(n, w)| n as f64 * dt + dt * w[0] / (w[0] - w[1]))
        .collect();
    2.0 * (times[times.len() - 1] - times[0]) / (times.len() - 1) as f64 / period - 1.0
}

/// T1, T2 and T5 of a run from a mode.
fn free_vibration(c: &mut Checks, name: &str, h: &TransientHistory, omega_dt: f64, steps: usize) {
    c.holds(
        &format!("{name} steps"),
        h.q.len() == steps + 1,
        &format!("{}", h.q.len()),
    );
    let omega = h.omega.unwrap();
    let amplitude = |n: usize| h.q[n].hypot(h.p[n] / omega);
    let t1 = (amplitude(steps) / amplitude(0) - 1.0).abs();
    c.at_most(&format!("{name} T1 Omega {omega_dt}"), t1, 1e-9);
    let energy: Vec<f64> = h
        .kinetic
        .iter()
        .zip(&h.strain)
        .map(|(a, b)| (a + b) / (h.kinetic[0] + h.strain[0]))
        .collect();
    c.at_most(&format!("{name} T2 Omega {omega_dt}"), far(&energy, |_| 1.0), 1e-10);
    let q: Vec<f64> = h.q.iter().map(|x| x / h.q[0]).collect();
    let t5 = far(&q, |n| (n * theta(omega_dt)).cos());
    c.at_most(&format!("{name} T5 Omega {omega_dt}"), t5, 1e-9);
}

#[test]
fn r1_the_bar_from_rest_under_a_step_load() {
    let mut c = Checks(Vec::new());
    let m = bar_mesh(1);
    let (_, r) = run("r1", &m, &(bar(BY_ELEMENTS) + &from_rest(0.2, 500)));
    let h = history(&r);
    let k = single().1;
    let u = TRACTION / k;
    let t = theta(0.2);
    c.holds("R1 steps", h.strain.len() == 501, &format!("{}", h.strain.len()));
    let top = 2.0 * k * u * u;
    let strain = far(&h.strain, |n| 0.5 * k * (u * (1.0 - (n * t).cos())).powi(2));
    c.at_most("R1 strain energy", strain / top, 1e-9);
    let kinetic = far(&h.kinetic, |n| 0.5 * k * (u * (n * t).sin()).powi(2));
    c.at_most("R1 kinetic energy", kinetic / (0.5 * k * u * u), 1e-9);
    c.holds(
        "R1 length",
        h.displacement.len() == 3 * m.nodes().len(),
        &format!("{} values of the last displacement", h.displacement.len()),
    );
    let last = u * (1.0 - (500.0 * t).cos());
    let worst = m.nodes().iter().enumerate().fold(0.0f64, |w, (n, p)| {
        let want = if p[0] > 0.25 { last } else { 0.0 };
        w.max((h.displacement[3 * n] - want).abs())
    });
    c.at_most("R1 last displacement", worst / (2.0 * u), 1e-9);
    c.finish();
}

#[test]
fn m1_t1_to_t5_n1_the_bar_from_its_first_mode() {
    let mut c = Checks(Vec::new());
    // Arithmetic 2: the smaller root of det(K - lambda M) of the middle plane and the region.
    let h = 0.25;
    let (k, s, r) = (E / h, RHO * h / 6.0, 2.0 * RHO);
    let (a, b) = (
        4.0 * s * (2.0 * s + r) - s * s,
        2.0 * k * (2.0 * s + r) + 4.0 * k * s + 2.0 * k * s,
    );
    let exact = (2.0 * k * k / (b + (b * b - 4.0 * a * k * k).sqrt())).sqrt();
    let mut errors = Vec::new();
    for (omega_dt, steps) in [(0.2, 3142), (0.1, 6284)] {
        let tables = bar(BY_ELEMENTS) + &from_mode(omega_dt, steps);
        let (_, run) = run(&format!("m1_{steps}"), &bar_mesh(2), &tables);
        let h = history(&run);
        let omega = h.omega.unwrap();
        c.at_most(
            &format!("M1 omega {omega:.6} against {exact:.6}"),
            (omega / exact - 1.0).abs(),
            1e-9,
        );
        free_vibration(&mut c, "bar", h, omega_dt, steps);
        let e = period_error(&h.q, h.time_step, 2.0 * PI / omega);
        let t3 = (e / (omega_dt * omega_dt / 12.0) - 1.0).abs();
        c.at_most(&format!("T3 Omega {omega_dt}"), t3, 0.05);
        errors.push(e);
        if steps == 3142 {
            let q: Vec<f64> = h.q.iter().map(|x| x / h.q[0]).collect();
            let n1 = far(&q, |n| (n * omega_dt).cos());
            c.holds("N1", n1 >= 1e-3, &format!("{n1:.3e} (limit >= 1e-3)"));
        }
    }
    let order = (errors[0] / errors[1]).log2();
    c.holds("T4", order >= 1.9, &format!("{order:.4} (limit >= 1.9)"));
    c.finish();
}

#[test]
fn t6_the_block_whose_rigid_region_turns() {
    let mut c = Checks(Vec::new());
    let (_, r) = run("t6", &block_mesh(), &(block(BY_ELEMENTS) + &from_mode(0.2, 3142)));
    free_vibration(&mut c, "T6 block", history(&r), 0.2, 3142);
    c.finish();
}

/// The files of a run by name; the report without its `outputs` (they hold the folder).
fn files(tag: &str, m: &SolidMesh, tables: &str) -> Vec<(String, Vec<u8>)> {
    let (out, _) = run(tag, m, tables);
    let mut all: Vec<(String, Vec<u8>)> = std::fs::read_dir(out)
        .unwrap()
        .map(|e| {
            let p = e.unwrap().path();
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            let mut bytes = std::fs::read(&p).unwrap();
            if name == "report.json" {
                let mut v: Value = serde_json::from_slice(&bytes).unwrap();
                v.as_object_mut().unwrap().remove("outputs");
                bytes = serde_json::to_vec(&v).unwrap();
            }
            (name, bytes)
        })
        .collect();
    all.sort();
    all
}

#[test]
fn k1_the_region_by_set_and_by_element_set() {
    let mut c = Checks(Vec::new());
    let point = "reference = [1.25, 0.5, 0.25]\n";
    let elements = format!("{BY_ELEMENTS}{point}");
    let nodes = format!("[rigid_sets.r]\nset = \"zone\"\n{point}");
    for (name, m, case, analysis) in [
        ("rest", bar_mesh(1), bar as fn(&str) -> String, from_rest(0.2, 20)),
        ("mode", bar_mesh(2), bar, from_mode(0.2, 20)),
        ("block", block_mesh(), block, from_mode(0.2, 20)),
    ] {
        let a = files(&format!("k1_{name}_elements"), &m, &(case(&elements) + &analysis));
        let b = files(&format!("k1_{name}_set"), &m, &(case(&nodes) + &analysis));
        let list: Vec<String> = a.iter().map(|(n, v)| format!("{n} {} bytes", v.len())).collect();
        c.holds(
            &format!("K1 {name}"),
            a == b && a.len() == 2,
            &format!("{} equal: {}", list.join(", "), a == b),
        );
    }
    c.finish();
}
