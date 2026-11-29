//! F-405 (ADR 0873): `rcfd solid <case.toml>` against the library entry `run_solid_case_any`. B1, B2: the files of the
//! 17 registered cases (one per analysis family) byte for byte; B3: the summary with the increments; C1: `--check` solves
//! and writes nothing; E1 to E3: refusals with their exit codes, keys and lines; J1: the run's `--json`; X1: a flow case
//! with a `[solid]` table (ADR 0307) is not run.

use rcfd_api::solid_case::run_solid_case_any;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd-f405-cli-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Every file under `dir` (relative name, bytes); empty when `dir` does not exist.
fn files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                let rel = p.strip_prefix(dir).unwrap().to_string_lossy().replace('\\', "/");
                out.insert(rel, std::fs::read(&p).unwrap());
            }
        }
    }
    out
}

/// The case text of a third of the bar of ADR 0536 from `x0`, as `f616_superelement_case.rs` builds it.
fn box_text(x0: f64, clamp: bool, tip: bool, tail: &str) -> String {
    let mut t = format!(
        "[mesh]\nelement = \"hex8\"\norigin = [{x0:?}, 0.0, 0.0]\nlengths = [0.5, 0.1, 0.08]\ndivisions = [8, 2, 2]\n\n\
         [materials.steel]\nyoungs_modulus = 2.1e11\npoisson_ratio = 0.3\ndensity = 7850.0\n\n"
    );
    if clamp {
        t.push_str("[constraints.clamp]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n");
    }
    if tip {
        t.push_str("[loads.a_traction]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [1.0e6, 2.0e6, -3.0e6]\n\n");
    }
    t.push_str("[loads.b_gravity]\nkind = \"gravity\"\nacceleration = [0.0, -9.81, -9.81]\n\n");
    t.push_str(tail);
    t
}

/// The registered cases: (file under `crates/`, or a name of the two written cases; the analysis of D3).
const CASES: [(&str, &str); 17] = [
    ("rcfd-api/tests/solid_cases/cantilever_hex8.toml", "static"),
    ("rcfd-api/tests/solid_cases/gmsh_uniaxial.toml", "static"),
    ("rcfd-api/tests/solid_cases/bar_hex8.toml", "modal"),
    ("rcfd-api/tests/solid_cases_si/buckling_column.toml", "buckling"),
    (
        "rcfd-api/tests/solid_cases_si/prestressed_beam_tension.toml",
        "prestressed_modal",
    ),
    ("rcfd-api/tests/solid_cases_si/rotating_bar.toml", "rotating"),
    ("rcfd-api/tests/solid_cases_si/cyclic_ring.toml", "cyclic_modal"),
    ("rcfd-api/tests/solid_cases_si/harmonic_bar_tip.toml", "harmonic"),
    ("rcfd-api/tests/solid_cases_si/transient_bar.toml", "transient"),
    ("rcfd-api/tests/solid_cases_si/nonlinear_tolerances.toml", "nonlinear"),
    (
        "rcfd-api/tests/solid_cases_si/direct_harmonic_bar.toml",
        "direct_harmonic",
    ),
    (
        "rcfd-api/tests/solid_cases_si/visco_relaxation_cube.toml",
        "time_stepping",
    ),
    ("rcfd-api/tests/solid_cases_si/fatigue_cantilever.toml", "fatigue"),
    ("rcfd-api/tests/solid_cases_si/coriolis_block.toml", "rotating"),
    (
        "rcfd-api/tests/solid_cases_si/random_bar_force.toml",
        "random_vibration",
    ),
    ("part", "reduction"),
    ("host", "superelements"),
];

/// Places the 17 cases under `d` (each file at its path under `crates/`, with the mesh file `gmsh_uniaxial.toml` names;
/// the part case and the host case in `d/se`, the part file `a.cms` beside the host made by the library) and returns
/// their paths in the order of [`CASES`].
fn place(d: &Path) -> Vec<PathBuf> {
    let msh = "rcfd-io/tests/data/tet_v4.1_ascii.msh";
    std::fs::create_dir_all(d.join(msh).parent().unwrap()).unwrap();
    std::fs::copy(crates().join(msh), d.join(msh)).unwrap();
    let se = d.join("se");
    std::fs::create_dir_all(&se).unwrap();
    let part = se.join("part.toml");
    let reduction = "[reduction]\ninterface = \"xmax\"\nmodes = 5\nfile = \"a.cms\"\n";
    std::fs::write(&part, box_text(0.0, true, false, reduction)).unwrap();
    let host = se.join("host.toml");
    std::fs::write(
        &host,
        box_text(
            0.5,
            false,
            true,
            "[superelements.half]\nfile = \"a.cms\"\nset = \"xmin\"\n\n",
        ),
    )
    .unwrap();
    let parts = d.join("parts");
    std::fs::create_dir_all(&parts).unwrap();
    run_solid_case_any(&part, Some(&parts)).unwrap();
    std::fs::copy(parts.join("a.cms"), se.join("a.cms")).unwrap();
    CASES
        .iter()
        .map(|(f, _)| match *f {
            "part" => part.clone(),
            "host" => host.clone(),
            f => {
                let p = d.join(f);
                std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                std::fs::copy(crates().join(f), &p).unwrap();
                p
            }
        })
        .collect()
}

/// The library run of `case` into `d/out`, renamed to `d/<keep>`; returns its files and its report.
fn library(case: &Path, d: &Path, keep: &str) -> (BTreeMap<String, Vec<u8>>, Value) {
    let out = d.join("out");
    let _ = std::fs::remove_dir_all(&out);
    let _ = std::fs::remove_dir_all(d.join(keep));
    std::fs::create_dir_all(&out).unwrap();
    let run = run_solid_case_any(case, Some(&out)).unwrap_or_else(|e| panic!("{}: {e:?}", case.display()));
    drop(run);
    std::fs::rename(&out, d.join(keep)).unwrap();
    let f = files(&d.join(keep));
    let report = f
        .iter()
        .find(|(n, _)| n.ends_with(".json"))
        .map(|(_, b)| serde_json::from_slice(b).unwrap())
        .unwrap_or(Value::Null);
    (f, report)
}

/// B1, B3, C1 (ADR 0873): every family run by `rcfd solid --out` equals the library run, byte for byte; the summary;
/// `--check` writes nothing.
#[test]
fn b1_b3_c1_every_family_against_the_library() {
    let d = scratch("b1");
    let paths = place(&d);
    let mut same = 0;
    for (case, (name, analysis)) in paths.iter().zip(CASES) {
        let c = case.to_string_lossy().into_owned();
        let out = d.join("out");
        let out_s = out.to_string_lossy().into_owned();
        // C1: --check, with an --out that must not be made, and the case's folder unchanged
        let folder = files(case.parent().unwrap());
        let chk = d.join("chk");
        let o = rcfd(&["solid", &c, "--check", "--out", &chk.to_string_lossy()]);
        let (lib, report) = library(case, &d, "lib");
        let (nodes, elements) = (&report["mesh"]["nodes"], &report["mesh"]["elements"]);
        assert_eq!(o.status.code(), Some(0), "C1 {name}: {}", text(&o.stderr));
        assert_eq!(
            text(&o.stdout),
            format!("{c}: ok ({analysis}, {nodes} nodes, {elements} elements)\n"),
            "C1 {name}"
        );
        assert!(!chk.exists(), "C1 {name}: --check made its --out");
        // B1: the CLI run into the same folder string
        let o = rcfd(&["solid", &c, "--out", &out_s]);
        assert_eq!(o.status.code(), Some(0), "B1 {name}: {}", text(&o.stderr));
        let cli = files(&out);
        assert!(!lib.is_empty(), "B1 {name}: the library wrote no file");
        assert_eq!(
            cli.keys().collect::<Vec<_>>(),
            lib.keys().collect::<Vec<_>>(),
            "B1 {name}: the names"
        );
        for (f, b) in &lib {
            assert!(cli[f] == *b, "B1 {name}: {f} differs from the library's");
        }
        assert_eq!(
            files(case.parent().unwrap()),
            folder,
            "B1 {name}: the case's folder changed"
        );
        same += 1;
        // B3: the summary
        let stdout = text(&o.stdout);
        let lines: Vec<&str> = stdout.lines().collect();
        assert_eq!(
            lines[0],
            format!("{c}: {analysis} ({nodes} nodes, {elements} elements)"),
            "B3 {name}"
        );
        let incs = report["increments"].as_array().cloned().unwrap_or_default();
        assert_eq!(
            analysis == "nonlinear",
            !incs.is_empty(),
            "B3 {name}: increments in the report"
        );
        for (k, inc) in incs.iter().enumerate() {
            let want = format!(
                "increment {}: step {}, load factor {:?}, halvings {}, iterations {}, inertia not computed, retried false",
                k + 1,
                inc["step"],
                inc["load_factor"].as_f64().unwrap(),
                inc["halvings"],
                inc["iterations"]
            );
            assert_eq!(lines[1 + k], want, "B3 {name}");
        }
        let wrote: Vec<&str> = lines[1 + incs.len()..].to_vec();
        assert_eq!(wrote.len(), cli.len(), "B3 {name}: one wrote line per file: {stdout}");
        for w in &wrote {
            let p = w.strip_prefix("wrote ").unwrap_or_else(|| panic!("B3 {name}: {w}"));
            assert!(
                Path::new(p).starts_with(&out) && Path::new(p).is_file(),
                "B3 {name}: {p}"
            );
        }
        assert!(!text(&o.stderr).contains("warning:"), "B3 {name}: {}", text(&o.stderr));
        let _ = std::fs::remove_dir_all(&out);
    }
    assert_eq!(same, 17);
    // the control of B1: a library run with another folder string differs in its report (the paths are in it)
    let case = &paths[0];
    let other = d.join("other");
    std::fs::create_dir_all(&other).unwrap();
    run_solid_case_any(case, Some(&other)).unwrap();
    let (lib, _) = library(case, &d, "lib");
    let o = files(&other);
    assert!(
        o.iter().any(|(f, b)| lib[f] != *b),
        "B1 control: the report holds no path"
    );
    eprintln!("B1: {same} of 17 cases byte-identical; C1 and B3 held for each");
}

/// B2 (ADR 0873): without `--out` the files go beside the case, as the library's `None` puts them.
#[test]
fn b2_without_out_the_case_folder() {
    let d = scratch("b2");
    let host = place(&d)[16].clone();
    let se = host.parent().unwrap().to_path_buf();
    let before = files(&se);
    run_solid_case_any(&host, None).unwrap();
    let lib = files(&se);
    let added: Vec<String> = lib.keys().filter(|k| !before.contains_key(*k)).cloned().collect();
    assert!(!added.is_empty(), "B2: the library wrote beside the case");
    for f in &added {
        std::fs::remove_file(se.join(f)).unwrap();
    }
    assert_eq!(files(&se), before);
    let o = rcfd(&["solid", &host.to_string_lossy()]);
    assert_eq!(o.status.code(), Some(0), "B2: {}", text(&o.stderr));
    assert_eq!(
        files(&se),
        lib,
        "B2: the files beside the case differ from the library's"
    );
    eprintln!("B2: {} files beside the case, byte-identical", added.len());
}

/// A copy of `cantilever_hex8.toml` with `edit` applied, in `d`.
fn cantilever(d: &Path, name: &str, edit: impl Fn(&str) -> String) -> PathBuf {
    let t = std::fs::read_to_string(crates().join("rcfd-api/tests/solid_cases/cantilever_hex8.toml")).unwrap();
    let p = d.join(name);
    std::fs::write(&p, edit(&t)).unwrap();
    p
}

/// E1, E2, E3 (ADR 0873): exit 3 with the key and the line for a refused case, exit 1 for a failed run, exit 2 for a
/// usage error; nothing is written.
#[test]
fn e1_refusals_exit_codes_and_located_errors() {
    let d = scratch("e1");
    let out = d.join("out");
    let out_s = out.to_string_lossy().into_owned();
    // the control: the unchanged cantilever is accepted
    let good = cantilever(&d, "good.toml", |t| t.to_string());
    let o = rcfd(&["solid", &good.to_string_lossy(), "--check"]);
    assert_eq!(o.status.code(), Some(0), "E1 control: {}", text(&o.stderr));
    let cases = [
        (
            "unknown key",
            cantilever(&d, "unknown.toml", |t| {
                t.replacen("[mesh]\n", "[mesh]\ncolour = \"red\"\n", 1)
            }),
            "line 6: mesh.colour: unknown setting",
        ),
        (
            "missing key",
            cantilever(&d, "missing.toml", |t| t.replacen("youngs_modulus = 2.0e11\n", "", 1)),
            "line 20: materials.steel.youngs_modulus:",
        ),
        (
            "build refusal",
            cantilever(&d, "negative.toml", |t| {
                t.replacen("youngs_modulus = 2.0e11", "youngs_modulus = -1.0", 1)
            }),
            "line 20: materials.steel:",
        ),
    ];
    for (name, case, want) in &cases {
        let c = case.to_string_lossy().into_owned();
        for args in [vec!["solid", &c, "--check"], vec!["solid", &c, "--out", &out_s]] {
            let o = rcfd(&args);
            assert_eq!(o.status.code(), Some(3), "E1 {name} {args:?}: {}", text(&o.stderr));
            let err = text(&o.stderr);
            assert!(err.contains(&format!("{c}: {want}")), "E1 {name} {args:?}: {err}");
            assert!(!out.exists(), "E1 {name}: a file was written");
        }
    }
    // E2: a file that cannot be written: --check accepts the case, the run is exit 1 at output.vtu and its line
    let bad_out = cantilever(&d, "badout.toml", |t| {
        t.replacen("vtu = \"cantilever_hex8.vtu\"", "vtu = \"missing/result.vtu\"", 1)
    });
    let c = bad_out.to_string_lossy().into_owned();
    assert_eq!(rcfd(&["solid", &c, "--check"]).status.code(), Some(0), "E2 --check");
    let o = rcfd(&["solid", &c, "--out", &out_s]);
    assert_eq!(o.status.code(), Some(1), "E2: {}", text(&o.stderr));
    assert!(
        text(&o.stderr).contains(&format!("{c}: line 50: output.vtu:")),
        "E2: {}",
        text(&o.stderr)
    );
    let _ = std::fs::remove_dir_all(&out);
    // E3: usage errors
    let g = good.to_string_lossy().into_owned();
    for args in [
        vec!["solid"],
        vec!["solid", &g, &g],
        vec!["solid", &g, "--out"],
        vec!["solid", &g, "--frobnicate"],
    ] {
        assert_eq!(rcfd(&args).status.code(), Some(2), "E3 {args:?}");
    }
    assert_eq!(
        files(&d).keys().filter(|k| !k.ends_with(".toml")).count(),
        0,
        "E3: a file was written"
    );
    eprintln!("E1: 3 refusals exit 3 with key and line; E2 exit 1 at output.vtu; E3 4 usage errors exit 2");
}

/// J1 (ADR 0873): the run's `--json` holds the library's report, its paths, and no warning.
#[test]
fn j1_run_json() {
    let d = scratch("j1");
    let case = place(&d)[9].clone();
    let (lib, report) = library(&case, &d, "lib");
    let out = d.join("out");
    let o = rcfd(&[
        "solid",
        &case.to_string_lossy(),
        "--json",
        "--out",
        &out.to_string_lossy(),
    ]);
    assert_eq!(o.status.code(), Some(0), "J1: {}", text(&o.stderr));
    let v: Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["ok"], true);
    assert_eq!(v["exit_code"], 0);
    assert_eq!(v["analysis"], "nonlinear");
    assert_eq!(v["report"], report, "J1: the report");
    let written: Vec<String> = lib.keys().map(|f| out.join(f).to_string_lossy().into_owned()).collect();
    let mut got: Vec<String> = v["written"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap().to_string())
        .collect();
    got.sort();
    assert_eq!(got, written, "J1: the paths");
    assert_eq!(v["warnings"], serde_json::json!([]));
    assert_eq!(files(&out), lib, "J1: the files");
}

/// X1 (ADR 0873): a flow case with a `[solid]` table (ADR 0307) is refused by `rcfd solid` at `solid`, and `rcfd run`
/// refuses it too.
#[test]
fn x1_flow_case_with_a_solid_table_is_not_run() {
    let d = scratch("x1");
    let flow = "title = \"cli cavity\"\n[mesh]\ngenerator = \"cavity_2d\"\nnx = 8\nny = 8\n[physics]\nnu = 0.01\n\
                [boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\n\
                velocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 300\n\
                tolerance_u = 1e-5\ntolerance_p = 1e-5\n[solid]\ncase = \"beam.toml\"\n";
    let p = d.join("coupled.toml");
    std::fs::write(&p, flow).unwrap();
    let line = flow.lines().position(|l| l == "[solid]").unwrap() + 1;
    let c = p.to_string_lossy().into_owned();
    let o = rcfd(&["solid", &c, "--out", &d.join("out").to_string_lossy()]);
    assert_eq!(o.status.code(), Some(3), "X1: {}", text(&o.stderr));
    assert!(
        text(&o.stderr).contains(&format!("{c}: line {line}: solid: ")),
        "X1: {}",
        text(&o.stderr)
    );
    assert!(!d.join("out").exists());
    let o = rcfd(&["run", &c, "--check-only"]);
    assert_eq!(o.status.code(), Some(3), "X1 run: {}", text(&o.stderr));
    assert!(text(&o.stderr).contains("solid"), "X1 run: {}", text(&o.stderr));
}
