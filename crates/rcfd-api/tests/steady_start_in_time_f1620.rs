// ADR 1701: the record of this file, the primary ADR of its tests.
//! F-1620 (ADR 1701): a run in time that starts from the restart file of a steady run. A1, A2 a steady solution stays put; A3 (heavy) a
//! cylinder at Re 100 reaches the period of a cold start; A4 what is refused; A5 what the file lacks is named; N1, N2 controls.
//! Every case text is a `format!` template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_io::container::Container;
use rcfd_post::remap::RemapMethod;
use serde_json::Value;
use std::path::{Path, PathBuf};

const STAYS: f64 = 1e-8;
const SEEN: f64 = 1e-2;
const STEADY: &str = "algorithm = \"simplec\"\nmax_iterations = 20000\ntolerance_u = 1e-13\ntolerance_p = 1e-13\n";
const HEAT: &str = "[energy]\nenabled = true\nbuoyancy = false\n";
const SST: &str = "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 10.0\n";
const KE: &str = "[turbulence]\nmodel = \"k_epsilon\"\nk_initial = 0.01\nepsilon_initial = 0.01\n";

/// The folder of one test, removed at its end.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("rcfd_f1620_{name}_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn in_time(algorithm: &str, scheme: &str) -> String {
    format!("algorithm = \"{algorithm}\"\ntime_scheme = \"{scheme}\"\nn_outer = 2\ndt = 0.02\nend_time = 1.0\n")
}

/// A channel between two walls, periodic along the flow and driven by its upper wall: the flow does not change along it. A run in
/// time takes no `physics.body_force`. With `wall` 0 it is a wall at rest, which every turbulence model takes.
fn channel(ny: usize, nu: f64, wall: f64, tables: &str, solver: &str) -> String {
    let (warm, cold, start) = if tables.contains("[energy]") {
        (
            "temperature = \"fixed\"\ntemperature_value = 1.0\n",
            "temperature = \"fixed\"\ntemperature_value = 0.0\n",
            "temperature = 0.5\n",
        )
    } else {
        ("", "", "")
    };
    let moves = if wall == 0.0 { "fixed" } else { "moving_wall" };
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 6\nny = {ny}\nlx = 1.0\nly = 1.0\nperiodic_x = true\n\
         [physics]\nnu = {nu}\nrho = 1.0\ncp = 1.0\nconductivity = 0.1\n\
         [initial]\nvelocity = [0.5, 0.0, 0.0]\n{start}\
         [boundaries.ymin]\nvelocity = \"fixed\"\n{warm}[boundaries.ymax]\nvelocity = \"{moves}\"\n\
         velocity_value = [{wall:?}, 0.0, 0.0]\n{cold}\
         {tables}[solver]\n{solver}"
    )
}

fn laminar(tables: &str, solver: &str) -> String {
    channel(12, 0.1, 1.0, tables, solver)
}

fn turbulent(tables: &str, solver: &str) -> String {
    channel(12, 1e-4, 1.0, tables, solver)
}

fn sim(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn to_the_end(s: &mut Simulation) {
    while !s.is_done() {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
}

/// The steady run of `text` to its end, written to `file`.
fn steady(text: &str, file: &Path) -> Simulation {
    let mut s = sim(text);
    to_the_end(&mut s);
    println!("steady: {:?}", s.last());
    s.save_restart(file).unwrap();
    s
}

/// The largest difference of each field from `from` over all 50 steps of the run `text` that starts from `file`, over the
/// largest value of that field.
fn change(from: &Simulation, text: &str, file: &Path, names: &[&str]) -> Vec<f64> {
    let mut s = sim(text);
    let report = s.restart_from(file, RemapMethod::Gradient, None).unwrap();
    assert_eq!(report["restart"], "initialised", "{report}");
    assert_eq!(s.time(), 0.0);
    let start: Vec<Vec<f64>> = names.iter().map(|n| from.field(n).unwrap()).collect();
    let mut worst = vec![0.0_f64; names.len()];
    for _ in 0..50 {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
        for ((w, n), a) in worst.iter_mut().zip(names).zip(&start) {
            let b = s.field(n).unwrap();
            let most = a.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
            let off = a.iter().zip(&b).fold(0.0_f64, |m, (x, y)| m.max((x - y).abs()));
            *w = w.max(off / most);
        }
    }
    worst
}

/// `file` with the section `name` set to `value` everywhere.
fn with_uniform(file: &Path, name: &str, value: f64, to: &Path) {
    let c = Container::read_file(file).unwrap();
    let mut out = Container::new();
    for n in c.names() {
        if n == name {
            out.put_f64s(n, &vec![value; c.get_f64s(n).unwrap().len()]);
        } else {
            out.put(n, c.get(n).unwrap().to_vec());
        }
    }
    out.write_file(to).unwrap();
}

#[test]
fn a1_a_steady_laminar_flow_with_heat_stays_put() {
    let f = Folder::new("a1");
    let (file, cold) = (f.file("s.rcfd"), f.file("cold.rcfd"));
    let a = steady(&laminar(HEAT, STEADY), &file);
    with_uniform(&file, "T", 0.5, &cold);
    for scheme in ["euler", "bdf2"] {
        let text = laminar(HEAT, &in_time("piso", scheme));
        let off = change(&a, &text, &file, &["ux", "T"]);
        println!("A1 {scheme}: ux {:.2e}, T {:.2e}", off[0], off[1]);
        assert!(off.iter().all(|x| *x <= STAYS), "A1 {scheme}: {off:?}");
        let off = change(&a, &text, &cold, &["T"]);
        println!("N1 {scheme}: T {:.2e}", off[0]);
        assert!(off[0] > SEEN, "N1 {scheme}: {off:?}");
    }
}

#[test]
fn a2_a_steady_sst_flow_stays_put() {
    let f = Folder::new("a2");
    let file = f.file("s.rcfd");
    let a = steady(&turbulent(SST, STEADY), &file);
    let text = turbulent(SST, &in_time("pimple", "bdf2"));
    let names = ["ux", "k", "omega"];
    let off = change(&a, &text, &file, &names);
    println!("A2: ux {:.2e}, k {:.2e}, omega {:.2e}", off[0], off[1], off[2]);
    assert!(off.iter().all(|x| *x <= STAYS), "A2: {off:?}");
    let (k, fresh) = (a.field("k").unwrap(), sim(&text).field("k").unwrap());
    let most = k.iter().fold(0.0_f64, |m, x| m.max(*x));
    let away = k.iter().zip(&fresh).fold(0.0_f64, |m, (x, y)| m.max((x - y).abs())) / most;
    println!("N2: k of a fresh run {away:.2e}");
    assert!(away > SEEN, "N2: {away}");
}

#[test]
fn a4_what_is_refused_says_why() {
    let f = Folder::new("a4");
    let write = |name: &str, text: &str| {
        let file = f.file(name);
        let mut s = sim(text);
        s.step();
        s.save_restart(&file).unwrap();
        file
    };
    let sst = write("sst.rcfd", &turbulent(SST, STEADY));
    let plain = write("plain.rcfd", &turbulent("", STEADY));
    let pimple = in_time("pimple", "bdf2");
    for (what, text, file, why) in [
        (
            "another mesh",
            channel(14, 1e-4, 1.0, SST, &pimple),
            &sst,
            "another mesh",
        ),
        (
            "another model",
            channel(12, 1e-4, 0.0, KE, &pimple),
            &sst,
            "k_omega_sst",
        ),
        ("no model", turbulent("", &pimple), &sst, "k_omega_sst"),
        ("a laminar file", turbulent(SST, &pimple), &plain, "no turbulence state"),
    ] {
        let e = sim(&text).restart_from(file, RemapMethod::Gradient, None);
        let e = e.unwrap_err().to_string();
        assert!(e.contains(why), "A4 {what}: {e}");
    }
    for (what, tables, file) in [("sst", SST, &sst), ("laminar", "", &plain)] {
        let e = sim(&turbulent(tables, &pimple))
            .load_restart(file)
            .unwrap_err()
            .to_string();
        assert!(e.contains("--restart-from"), "A4 continue, {what}: {e}");
    }
}

#[test]
fn a5_what_the_file_lacks_is_named() {
    let f = Folder::new("a5");
    let file = f.file("s.rcfd");
    let mut a = sim(&laminar("", STEADY));
    a.step();
    a.save_restart(&file).unwrap();
    let said = |tables: &str| -> (Value, Vec<Value>) {
        let mut b = sim(&laminar(tables, &in_time("piso", "euler")));
        let report = b.restart_from(&file, RemapMethod::Gradient, None).unwrap();
        let all = b.take_runtime_warnings().into_iter();
        (report, all.filter(|w| w["kind"] == "restart_state_missing").collect())
    };
    let (report, warnings) = said(&format!("{HEAT}[scalars.dye]\ndiffusivity = 0.1\n"));
    assert_eq!(report["missing"].as_array().map(Vec::len), Some(2), "{report}");
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    let message = warnings[0]["message"].as_str().unwrap();
    assert!(
        message.contains("temperature") && message.contains("scalars"),
        "{message}"
    );
    let (report, warnings) = said("");
    assert!(report.get("missing").is_none(), "{report}");
    assert!(warnings.is_empty(), "{warnings:?}");
}

/// The times at which `v` crosses its mean upwards.
fn crossings(t: &[f64], v: &[f64]) -> Vec<f64> {
    let mean = v.iter().sum::<f64>() / v.len() as f64;
    (1..v.len())
        .filter(|&i| v[i - 1] < mean && v[i] >= mean)
        .map(|i| t[i - 1] + (mean - v[i - 1]) / (v[i] - v[i - 1]) * (t[i] - t[i - 1]))
        .collect()
}

#[test]
#[ignore = "heavy (about 10 minutes): cargo test --release -p rcfd-api --test steady_start_in_time_f1620 -- --ignored a3"]
fn a3_a_cylinder_from_a_steady_run_reaches_the_period_of_a_cold_start() {
    let f = Folder::new("a3");
    let file = f.file("s.rcfd");
    let time = include_str!("f1145_data/cylinder_adr0763.toml").replace("end_time = 160.0", "end_time = 240.0");
    let still = time.replace("algorithm = \"piso\"", "algorithm = \"simplec\"\nmax_iterations = 300");
    assert!(time.contains("end_time = 240.0") && still != time);
    steady(&still, &file);
    let mut s = sim(&time);
    s.restart_from(&file, RemapMethod::Gradient, None).unwrap();
    let centres = s.geom.mesh.cell_centres().to_vec();
    let off = |i: usize| (centres[i][0] - 3.0).powi(2) + centres[i][1].powi(2);
    let probe = (0..centres.len()).min_by(|&a, &b| off(a).total_cmp(&off(b))).unwrap();
    let (mut t, mut v) = (Vec::new(), Vec::new());
    while !s.is_done() {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
        if s.time() > 170.0 {
            t.push(s.time());
            v.push(s.velocity().values[probe][1]);
        }
    }
    let up = crossings(&t, &v);
    let k = up.len();
    assert!(k > 8, "A3: {k} crossings");
    let st = 8.0 / (up[k - 1] - up[k - 9]);
    let swing = v.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    println!("A3: St {st:.5}, {k} crossings, largest cross velocity {swing:.3}");
    assert!((st / 0.16169 - 1.0).abs() <= 5e-3, "A3: St {st}");
    assert!((0.16005..=0.16995).contains(&st), "A3: St {st}");
}
