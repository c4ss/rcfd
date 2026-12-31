//! ADR 1789 (F-1733), checks K and L: `sample_field` and `rcfd project sample` with `line: {points, mean: "flow"}` give the
//! numbers of `rcfd post --along`, by the density setting of the run's own case, and refuse with a sentence what they cannot tell.

mod common;

use common::Mcp;
use rcfd_io::vtk::{write_vtu, VtkField, VtkValues};
use rcfd_mesh::gen::{box_mesh, Grading};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Velocity, p, p_abs and T of the made results.
const U: f64 = 100.0;
const P: f64 = 1e5;
const P_ABS: f64 = 1.2e5;
const T: f64 = 320.0;

fn project(name: &str) -> PathBuf {
    common::project(&format!("f1733-{name}"))
}

/// A run of the cavity case with `more` settings, whose result is one state on a box of 2 x 1 x 1 m; p is `P` less `fall` for each
/// metre. Without `fall` there is no result file.
fn run(dir: &Path, more: &str, fall: Option<f64>) -> String {
    let text = common::cavity(12, 30);
    let text = match more.strip_prefix("[physics]\n") {
        Some(keys) => text.replace("[physics]\n", &format!("[physics]\n{keys}")),
        None => format!("{text}\n{more}"),
    };
    std::fs::write(dir.join("cases/cavity.toml"), text).unwrap();
    let p = rcfd_project::Project::open(dir).unwrap();
    let id = p.create_run("cases/cavity.toml", None, "test", json!({})).unwrap().id;
    if let Some(fall) = fall {
        let m = box_mesh([8, 4, 4], [2.0, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
        let u = vec![[U, 0.0, 0.0]; m.n_cells()];
        let scalar = |v: f64| m.cell_centres().iter().map(|c| v - fall * c[0]).collect::<Vec<f64>>();
        let (p, p_abs, t) = (scalar(P), scalar(P_ABS), vec![T; m.n_cells()]);
        let fields = [
            ("U", VtkValues::Vector(&u)),
            ("p", VtkValues::Scalar(&p)),
            ("p_abs", VtkValues::Scalar(&p_abs)),
            ("T", VtkValues::Scalar(&t)),
        ];
        let out = dir.join("runs").join(&id).join("output");
        std::fs::create_dir_all(&out).unwrap();
        let fields = fields.map(|(name, values)| VtkField { name, values });
        write_vtu(out.join("solution.vtu"), &m, &fields).unwrap();
    }
    id
}

fn line() -> Value {
    json!([[0.0, 0.5, 0.4], [1.0, 0.5, 0.4], [2.0, 0.5, 0.4]])
}

fn ask(run: &str) -> Value {
    json!({"run": run, "field": "p_total", "line": {"points": line(), "n": 5, "mean": "flow"}})
}

fn rcfd(args: &[&str]) -> Output {
    let rcfd = common::binaries().with_file_name(format!("rcfd{}", std::env::consts::EXE_SUFFIX));
    Command::new(rcfd).args(args).output().unwrap()
}

fn printed(o: &Output) -> Value {
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}

#[test]
fn k_the_tool_and_the_two_commands_say_the_same() {
    let d = project("k");
    let water = "[physics]\nrho = 1.25\n";
    let a = run(&d, water, Some(50.0));
    let b = run(&d, water, Some(20.0));
    let mut c = Mcp::start(&["--project", &d.display().to_string()]);
    let mut args = ask(&a);
    args["line"]["against"] = json!(b);
    let tool = common::ok(&c.call("sample_field", args.clone()));
    let cuts = tool["cuts"].as_array().unwrap();
    assert_eq!(cuts.len(), 5);
    for (cut, less) in cuts.iter().zip(tool["difference"].as_array().unwrap()) {
        let x = cut["point"][0].as_f64().unwrap();
        let exact = 1.25 * (P - 50.0 * x + 0.5 * U * U);
        assert!(
            (cut["p_total"].as_f64().unwrap() / exact - 1.0).abs() < 1e-9,
            "{cut} {exact}"
        );
        assert!((cut["mass_flow"].as_f64().unwrap() / 125.0 - 1.0).abs() < 1e-9, "{cut}");
        assert!(
            (less["p_total"].as_f64().unwrap() + 1.25 * 30.0 * x).abs() < 1e-6,
            "{less}"
        );
    }
    assert_eq!(tool["relation"], json!({"density": "constant", "rho": 1.25}));

    let dir = d.display().to_string();
    let l = args["line"].to_string();
    let sampled = printed(&rcfd(&["project", "sample", &dir, &a, "p_total", "--line", &l]));
    let at = |run: &str| d.join("runs").join(run).display().to_string();
    let (here, there, points) = (at(&a), at(&b), line().to_string());
    let post = [
        "post",
        &here,
        "--along",
        &points,
        "--cuts",
        "5",
        "--against",
        &there,
        "--json",
    ];
    let post = printed(&rcfd(&post));
    for key in ["cuts", "difference", "flow", "relation", "notes", "length"] {
        assert_eq!(tool[key], sampled[key], "{key}");
        assert_eq!(tool[key], post[key], "{key}");
    }
    assert_eq!(tool["against"]["cuts"], post["against"]["cuts"]);
}

#[test]
fn l_the_relation_is_that_of_the_run() {
    let d = project("gas");
    let vd = "[fluid]\ndensity = \"ideal_gas\"\ngamma = 1.3\ngas_constant = 250.0\n";
    let mut c = Mcp::start(&["--project", &d.display().to_string()]);
    let m2 = U * U / (1.3 * 250.0 * T);
    let total = |p: f64| p * (1.0 + 0.15 * m2).powf(1.3 / 0.3);
    let gas = run(&d, vd, Some(0.0));
    let v = common::ok(&c.call("sample_field", ask(&gas)));
    let cut = &v["cuts"][2];
    assert!(
        (cut["p_total"].as_f64().unwrap() / total(P_ABS) - 1.0).abs() < 1e-9,
        "{cut}"
    );
    let flow = P_ABS / (250.0 * T) * U;
    assert!((cut["mass_flow"].as_f64().unwrap() / flow - 1.0).abs() < 1e-9, "{cut}");
    let gas = run(&d, "[compressible]\ngamma = 1.3\ngas_constant = 250.0\n", Some(0.0));
    // the same case as a density-based run
    let p = rcfd_project::Project::open(&d).unwrap();
    let snapshot = p.run_dir(&gas).unwrap().join("case.snapshot");
    let text = std::fs::read_to_string(&snapshot).unwrap();
    std::fs::write(&snapshot, text.replace("\"simplec\"", "\"compressible\"")).unwrap();
    let v = common::ok(&c.call("sample_field", ask(&gas)));
    let cut = &v["cuts"][2];
    assert!(
        (cut["p_total"].as_f64().unwrap() / total(P) - 1.0).abs() < 1e-9,
        "{cut}"
    );
    assert!(v["notes"].to_string().contains("a run in time"), "{}", v["notes"]);
}

#[test]
fn l_what_is_refused_and_why() {
    let d = project("no");
    let mut c = Mcp::start(&["--project", &d.display().to_string()]);
    let mut no = |args: Value, part: &str| {
        let r = c.call("sample_field", args.clone());
        assert_eq!(r["isError"], true, "{args}: {r}");
        let said = r["structuredContent"]["error"]["message"].as_str().unwrap().to_string();
        assert!(said.contains(part), "{args}: {said}");
    };
    for (more, part) in [
        ("[fluid]\ndensity = \"real_gas\"\n", "real_gas"),
        ("[multiphase]\nenabled = true\n", "two fluids"),
        ("[sources.spin]\ntype = \"rotating_frame\"\n", "rotating frame"),
        ("[mesh.overset]\nn_theta = 64\n", "lie over each other"),
    ] {
        no(ask(&run(&d, more, Some(0.0))), part);
    }
    no(ask(&run(&d, "", None)), "writes it at its end");
    no(ask("20261231-nothing"), "no such run");
    let good = run(&d, "", Some(0.0));
    let with = |key: &str, v: Value| {
        let mut a = ask(&good);
        a[key] = v;
        a
    };
    no(with("field", json!("p")), "p_total only");
    no(with("snapshot", json!(0)), "'snapshot' does not go with");
    no(with("history", json!(true)), "'history' does not go with");
    let on_line = |key: &str, v: Value| {
        let mut a = ask(&good);
        a["line"][key] = v;
        a
    };
    no(on_line("n", json!(51)), "2 to 50 cuts");
    no(on_line("n", json!("five")), "whole number");
    no(on_line("points", json!([[0, 0, 0]])), "2 to 200 places");
    no(on_line("points", json!([[0, 0, 0], [0, 0, 0]])), "same place");
    no(on_line("from", json!([0, 0, 0])), "'line.from' does not go with");
    no(on_line("against", json!("20261231-nothing")), "no such run");
}
