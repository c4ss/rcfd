//! ADR 1016, F-1144: `rcfd solid` and the MCP tool `solid_run` on the spinning bar case of ADR 1002 (a nonlinear transient
//! study) return its report and the files written, with analysis `nonlinear_transient`. C1 the CLI's `--json`; C2
//! `solid_run`; C3 the text and check forms; D1 the 34 case files of ADR 1002 B1 keep their CLI and tool output bytes
//! against the record R0 of the base 935e3fe3; N1 the spinning bar's outputs differ from R0 (control). Every row is
//! printed with its numbers and `met` or `MISSED`; a test fails at its end if a row missed.

use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::solid_case::run_solid_case_any;
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail}: {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(name.to_string());
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

/// The spinning bar as a solid case file (ADR 1002 D5), as `solid_case_nl_transient_f1142.rs` writes it (`bar_text` with
/// the energy-momentum step and 50 steps, and the `[output]` of its `file_run`).
fn case_text() -> String {
    let bar = "title = \"spinning bar (ADR 0514)\"\n\n[mesh]\nsource = \"generator\"\ngenerator = \"box\"\nelement = \"hex8\"\n\
         origin = [0.0, -0.01, -0.01]\nlengths = [1.0, 0.02, 0.02]\ndivisions = [10, 2, 2]\n\n[materials.steel]\n\
         element_set = \"all\"\nyoungs_modulus = 2.0e9\npoisson_ratio = 0.3\ndensity = 7850.0\n\n[nonlinear]\n\
         study = \"transient\"\nstep = \"energy_momentum\"\nsteps = 50\ntime_step = 0.01\nresidual_tolerance = 1e-7\n\
         initial = \"steady_spin\"\nspin_speed = 6.283185307179586\nspin_origin = [0.5, 0.0, 0.0]\n\
         initial_velocity = [0.5, 0.25, 0.1]\n";
    format!("{bar}\n[output]\nvtu = \"bar.vtu\"\nreport = \"bar.json\"\n")
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1144").join(name);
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

/// The library run of `case` into `d/out`, renamed to `d/lib`: its files, its report and the paths it wrote (as
/// `solid_tools_f405.rs` makes it).
fn library(case: &Path, d: &Path) -> (BTreeMap<String, Vec<u8>>, Value, Vec<String>) {
    let out = d.join("out");
    let _ = std::fs::remove_dir_all(&out);
    let _ = std::fs::remove_dir_all(d.join("lib"));
    std::fs::create_dir_all(&out).unwrap();
    run_solid_case_any(case, Some(&out)).unwrap_or_else(|e| panic!("{}: {e:?}", case.display()));
    let f = files(&out);
    let paths: Vec<String> = f.keys().map(|k| out.join(k).to_string_lossy().into_owned()).collect();
    std::fs::rename(&out, d.join("lib")).unwrap();
    let report = f
        .iter()
        .find(|(n, _)| n.ends_with(".json"))
        .map(|(_, b)| serde_json::from_slice(b).unwrap())
        .unwrap_or(Value::Null);
    (f, report, paths)
}

/// The `rcfd` binary next to `rcfd-mcp` (built by `cargo build -p rcfd-cli`).
fn rcfd_bin() -> PathBuf {
    let p = Path::new(env!("CARGO_BIN_EXE_rcfd-mcp")).with_file_name(format!("rcfd{}", std::env::consts::EXE_SUFFIX));
    assert!(
        p.is_file(),
        "{} missing: the CLI checks need it next to rcfd-mcp (cargo build -p rcfd-cli)",
        p.display()
    );
    p
}

fn rcfd_in(dir: Option<&Path>, args: &[&str]) -> Output {
    let mut c = Command::new(rcfd_bin());
    if let Some(d) = dir {
        c.current_dir(d);
    }
    c.args(args).output().unwrap()
}

fn server(root: &Path) -> McpServer {
    let cfg = ServiceConfig {
        root: Some(root.to_path_buf()),
        ..Default::default()
    };
    McpServer::new(Service::new(cfg), Policy::default())
}

/// `tools/call` through `handle`; the JSON-RPC response.
fn rpc(s: &McpServer, tool: &str, args: Value) -> Value {
    s.handle(&json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": tool, "arguments": args}}))
        .unwrap()
}

fn sorted(v: &Value) -> Vec<String> {
    let mut s: Vec<String> = v
        .as_array()
        .map(|a| a.iter().map(|x| x.as_str().unwrap_or_default().to_string()).collect())
        .unwrap_or_default();
    s.sort();
    s
}

/// The bar case written in `d`: its path.
fn bar_case(d: &Path) -> PathBuf {
    let case = d.join("bar.toml");
    std::fs::write(&case, case_text()).unwrap();
    case
}

/// C1 (ADR 1016): `rcfd solid --json` on the bar returns the library run's report and paths, with analysis
/// `nonlinear_transient`.
#[test]
fn c1_cli_json_returns_the_report() {
    let mut c = Checks::new();
    let d = scratch("c1");
    let case = bar_case(&d);
    let (lib, report, paths) = library(&case, &d);
    let out = d.join("out");
    let o = rcfd_in(
        None,
        &[
            "solid",
            &case.to_string_lossy(),
            "--json",
            "--out",
            &out.to_string_lossy(),
        ],
    );
    c.holds(
        "C1 exit code",
        o.status.code() == Some(0),
        &format!("{:?} (limit 0), stderr {:?}", o.status.code(), text(&o.stderr)),
    );
    let v: Value = serde_json::from_slice(&o.stdout).unwrap_or(Value::Null);
    c.holds(
        "C1 ok and exit_code",
        v["ok"] == true && v["exit_code"] == 0,
        &format!("ok {}, exit_code {}", v["ok"], v["exit_code"]),
    );
    c.holds(
        "C1 analysis",
        v["analysis"] == "nonlinear_transient",
        &format!("{}", v["analysis"]),
    );
    c.holds(
        "C1 report",
        !v["report"].is_null() && v["report"] == report && report["analysis"] == "nonlinear_transient",
        &format!(
            "null {}, equal to the library's {}, its analysis {}",
            v["report"].is_null(),
            v["report"] == report,
            v["report"]["analysis"]
        ),
    );
    let got = sorted(&v["written"]);
    c.holds(
        "C1 written",
        got == paths && paths.len() == 2,
        &format!("{got:?} against the library's {paths:?}"),
    );
    let cli = files(&out);
    c.holds(
        "C1 files",
        cli == lib && !lib.is_empty(),
        &format!("{} files, byte-identical to the library's {}", cli.len(), cli == lib),
    );
    c.holds("C1 warnings", v["warnings"] == json!([]), &format!("{}", v["warnings"]));
    c.finish();
}

/// C2 (ADR 1016): `solid_run` on the bar returns the library run's report and paths, with analysis
/// `nonlinear_transient`.
#[test]
fn c2_solid_run_returns_the_report() {
    let mut c = Checks::new();
    let d = scratch("c2");
    let case = bar_case(&d);
    let (lib, report, paths) = library(&case, &d);
    let out = d.join("out");
    let s = server(&d);
    let r = rpc(
        &s,
        "solid_run",
        json!({"path": case.to_string_lossy(), "out_dir": out.to_string_lossy()}),
    );
    let res = &r["result"];
    c.holds(
        "C2 no error",
        r.get("error").is_none() && res["isError"] == false,
        &format!("error {}, isError {}", r["error"], res["isError"]),
    );
    let v = &res["structuredContent"];
    c.holds("C2 ok", v["ok"] == true, &format!("{}", v["ok"]));
    c.holds(
        "C2 analysis",
        v["analysis"] == "nonlinear_transient",
        &format!("{}", v["analysis"]),
    );
    c.holds(
        "C2 report",
        !v["report"].is_null() && v["report"] == report && report["analysis"] == "nonlinear_transient",
        &format!(
            "null {}, equal to the library's {}, its analysis {}",
            v["report"].is_null(),
            v["report"] == report,
            v["report"]["analysis"]
        ),
    );
    let got = sorted(&v["written"]);
    c.holds(
        "C2 written",
        got == paths && paths.len() == 2,
        &format!("{got:?} against the library's {paths:?}"),
    );
    let run = files(&out);
    c.holds(
        "C2 files",
        run == lib && !lib.is_empty(),
        &format!("{} files, byte-identical to the library's {}", run.len(), run == lib),
    );
    c.finish();
}

/// C3 (ADR 1016): the text run, `--check`, `--check --json` and `solid_check` of the bar.
#[test]
fn c3_text_and_check_forms() {
    let mut c = Checks::new();
    let d = scratch("c3");
    let case = bar_case(&d);
    let (lib, report, _) = library(&case, &d);
    let (nodes, elements) = (&report["mesh"]["nodes"], &report["mesh"]["elements"]);
    let cs = case.to_string_lossy().into_owned();
    let out = d.join("out");
    let o = rcfd_in(None, &["solid", &cs, "--out", &out.to_string_lossy()]);
    let stdout = text(&o.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    let head = format!("{cs}: nonlinear_transient ({nodes} nodes, {elements} elements)");
    let wrote_ok = lines.len() == 1 + lib.len()
        && lines[1..].iter().all(|w| {
            w.strip_prefix("wrote ")
                .is_some_and(|p| Path::new(p).starts_with(&out) && Path::new(p).is_file())
        });
    c.holds(
        "C3 text run",
        o.status.code() == Some(0)
            && lines.first() == Some(&head.as_str())
            && wrote_ok
            && !text(&o.stderr).contains("warning:"),
        &format!(
            "exit {:?}, stdout {stdout:?}, stderr {:?}",
            o.status.code(),
            text(&o.stderr)
        ),
    );
    let o = rcfd_in(None, &["solid", &cs, "--check"]);
    let want = format!("{cs}: ok (nonlinear_transient, {nodes} nodes, {elements} elements)\n");
    c.holds(
        "C3 --check",
        o.status.code() == Some(0) && text(&o.stdout) == want,
        &format!("exit {:?}, stdout {:?}", o.status.code(), text(&o.stdout)),
    );
    let o = rcfd_in(None, &["solid", &cs, "--check", "--json"]);
    let cli: Value = serde_json::from_slice(&o.stdout).unwrap_or(Value::Null);
    let s = server(&d);
    let chk = rpc(&s, "solid_check", json!({"path": cs}))["result"]["structuredContent"].clone();
    c.holds(
        "C3 --check --json and solid_check",
        o.status.code() == Some(0) && cli == chk && chk["analysis"] == "nonlinear_transient",
        &format!("cli {cli}, solid_check {chk}"),
    );
    c.finish();
}

// ---- D1 and N1 against the record R0 of the base 935e3fe3 ----

/// FNV-1a 64 over bytes.
fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// The 34 case files of ADR 1002 B1: every `.toml` of `rcfd-api/tests/solid_cases` and `solid_cases_si` but
/// `nonlinear_block16` (the heavy block of ADR 0867 H1).
const CASES: [(&str, &str); 34] = [
    ("solid_cases", "bar_hex8"),
    ("solid_cases", "box_exact_bounds"),
    ("solid_cases", "cantilever_f381_hex8"),
    ("solid_cases", "cantilever_hex8"),
    ("solid_cases", "cantilever_tet10"),
    ("solid_cases", "cantilever_tet10_amg"),
    ("solid_cases", "cantilever_tet10_amg_1e8"),
    ("solid_cases", "gmsh_uniaxial"),
    ("solid_cases", "gmsh_uniaxial_v22"),
    ("solid_cases_si", "buckling_column"),
    ("solid_cases_si", "coriolis_block"),
    ("solid_cases_si", "creep_arrhenius_cube"),
    ("solid_cases_si", "creep_rotating_bar"),
    ("solid_cases_si", "cyclic_ring"),
    ("solid_cases_si", "direct_harmonic_bar"),
    ("solid_cases_si", "fatigue_cantilever"),
    ("solid_cases_si", "harmonic_bar_mode"),
    ("solid_cases_si", "harmonic_bar_tip"),
    ("solid_cases_si", "incompatible_cantilever"),
    ("solid_cases_si", "nonlinear_block8"),
    ("solid_cases_si", "nonlinear_tolerances"),
    ("solid_cases_si", "ortho_off_axis_30"),
    ("solid_cases_si", "prestressed_beam_compression"),
    ("solid_cases_si", "prestressed_beam_rest"),
    ("solid_cases_si", "prestressed_beam_tension"),
    ("solid_cases_si", "random_bar_force"),
    ("solid_cases_si", "rigid_end"),
    ("solid_cases_si", "rotating_bar"),
    ("solid_cases_si", "rotating_bar_full"),
    ("solid_cases_si", "skew_roller"),
    ("solid_cases_si", "spring_bar"),
    ("solid_cases_si", "transient_bar"),
    ("solid_cases_si", "transient_bar_fine"),
    ("solid_cases_si", "visco_relaxation_cube"),
];

/// R0: the CLI and tool digests of each case on the base 935e3fe3 (and of the bar, `("f1144", "bar")`, for N1), made
/// before any code edit of F-1144.
const R0: &[(&str, &str, [u64; 2])] = &[
    ("solid_cases", "bar_hex8", [0x62c9ee76dde0bb58, 0xa01032e02a6a5b6b]),
    (
        "solid_cases",
        "box_exact_bounds",
        [0xe77b03c53aa5fea4, 0xc95b03a67a7592e5],
    ),
    (
        "solid_cases",
        "cantilever_f381_hex8",
        [0xe0220708f893dc8b, 0xddfe5c4cff3c5233],
    ),
    (
        "solid_cases",
        "cantilever_hex8",
        [0xdad0aa764cc41e72, 0x5e49c100adadfc45],
    ),
    (
        "solid_cases",
        "cantilever_tet10",
        [0x03b2a8e42ac92ee6, 0xe5aad20788369765],
    ),
    (
        "solid_cases",
        "cantilever_tet10_amg",
        [0x50d441ae32c1630d, 0x4f79ae759f71badc],
    ),
    (
        "solid_cases",
        "cantilever_tet10_amg_1e8",
        [0x571b7d8583da5903, 0x8f24401121e39047],
    ),
    ("solid_cases", "gmsh_uniaxial", [0x56711feceb362094, 0x69947105538e7163]),
    (
        "solid_cases",
        "gmsh_uniaxial_v22",
        [0x77c7cbb5a6a66a8f, 0x6810d59369ee4839],
    ),
    (
        "solid_cases_si",
        "buckling_column",
        [0xbb177457052e0346, 0x265cc5e3997c24c1],
    ),
    (
        "solid_cases_si",
        "coriolis_block",
        [0x76fb612edcf83f7a, 0xaff6d430a34243e1],
    ),
    (
        "solid_cases_si",
        "creep_arrhenius_cube",
        [0x1e0e574e17c012f7, 0x04dee65ab56b4e4d],
    ),
    (
        "solid_cases_si",
        "creep_rotating_bar",
        [0xda765e7cd22cb54f, 0x9ccf6731e81c4635],
    ),
    (
        "solid_cases_si",
        "cyclic_ring",
        [0x3d0acf1619c85c8f, 0xf61560e184c2b733],
    ),
    (
        "solid_cases_si",
        "direct_harmonic_bar",
        [0x64c007c86c7aca1d, 0x930cc34a762c5705],
    ),
    (
        "solid_cases_si",
        "fatigue_cantilever",
        [0x97746569a1a629f7, 0xbd02c0f21af45f3b],
    ),
    (
        "solid_cases_si",
        "harmonic_bar_mode",
        [0x9deceb49ee2a6874, 0x86a365e57a49a163],
    ),
    (
        "solid_cases_si",
        "harmonic_bar_tip",
        [0xc7f71693ce31a7b4, 0x0d01608fa6d36d2b],
    ),
    (
        "solid_cases_si",
        "incompatible_cantilever",
        [0xf40ffceedf36d001, 0x2266955c25d06c61],
    ),
    (
        "solid_cases_si",
        "nonlinear_block8",
        [0xf15862e41baff311, 0x904ea3d806f2bc75],
    ),
    (
        "solid_cases_si",
        "nonlinear_tolerances",
        [0xa90289ec0104a01c, 0x1ce74f63a7902fbf],
    ),
    (
        "solid_cases_si",
        "ortho_off_axis_30",
        [0xe948e81cb8a7c222, 0x1a4a4b69d28a9e45],
    ),
    (
        "solid_cases_si",
        "prestressed_beam_compression",
        [0x6b7f9c855f6f2a19, 0x260ff188666eb865],
    ),
    (
        "solid_cases_si",
        "prestressed_beam_rest",
        [0xdb08e3003a470cce, 0x973e39184a6c1a65],
    ),
    (
        "solid_cases_si",
        "prestressed_beam_tension",
        [0x7e416fe692ba6e66, 0x817e07d339419171],
    ),
    (
        "solid_cases_si",
        "random_bar_force",
        [0x59275be56fb60613, 0x700375de2d97936d],
    ),
    ("solid_cases_si", "rigid_end", [0xdb60166b4cf4af80, 0xc33c19089508265f]),
    (
        "solid_cases_si",
        "rotating_bar",
        [0x26c33ad8d765c0e5, 0x5115b6c5633c8205],
    ),
    (
        "solid_cases_si",
        "rotating_bar_full",
        [0xc944823113ba6a17, 0x74e66c3a272ebec9],
    ),
    (
        "solid_cases_si",
        "skew_roller",
        [0xbba8f600ca2fce30, 0x239d1dffcfbfe583],
    ),
    ("solid_cases_si", "spring_bar", [0xcb413e7e08e5727d, 0x728a2f2f2c7db4ff]),
    (
        "solid_cases_si",
        "transient_bar",
        [0x32b841f94c8df96d, 0x7588eb8105209bc9],
    ),
    (
        "solid_cases_si",
        "transient_bar_fine",
        [0xa045efb6aa156899, 0x8a46349de8a9381b],
    ),
    (
        "solid_cases_si",
        "visco_relaxation_cube",
        [0xb89a50b67ac8b577, 0x50bb7bf8ef853e17],
    ),
    ("f1144", "bar", [0x4b86a7893c651af1, 0xe03d0ba96ca4c68b]),
];

/// Every string of `v` with the root `r` (raw and JSON-escaped) replaced by `<root>`.
fn scrub(v: &Value, r: &str) -> Value {
    let escaped = serde_json::to_string(r).unwrap();
    let escaped = &escaped[1..escaped.len() - 1];
    match v {
        Value::String(s) => Value::String(s.replace(escaped, "<root>").replace(r, "<root>")),
        Value::Array(a) => Value::Array(a.iter().map(|x| scrub(x, r)).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), scrub(x, r))).collect()),
        other => other.clone(),
    }
}

/// The CLI and tool digests of the case at `rel` (relative to `root`, with `/`), as ADR 1016 D1 makes them.
fn digests(root: &Path, s: &McpServer, rel: &str) -> [u64; 2] {
    let mut cli = Vec::new();
    for args in [
        vec!["solid", rel, "--check"],
        vec!["solid", rel, "--check", "--json"],
        vec!["solid", rel, "--out", "out"],
        vec!["solid", rel, "--json", "--out", "out"],
    ] {
        let o = rcfd_in(Some(root), &args);
        cli.extend(format!("{:?}", o.status.code()).into_bytes());
        cli.push(0);
        cli.extend(&o.stdout);
        cli.push(0);
        cli.extend(&o.stderr);
        cli.push(0);
        let _ = std::fs::remove_dir_all(root.join("out"));
    }
    let r = root.to_string_lossy().into_owned();
    let mut tool = Vec::new();
    for (name, args) in [
        ("solid_check", json!({"path": rel})),
        ("solid_run", json!({"path": rel, "out_dir": "out"})),
    ] {
        let res = scrub(&rpc(s, name, args)["result"], &r);
        tool.extend(serde_json::to_string(&res).unwrap().into_bytes());
        tool.push(0);
        let _ = std::fs::remove_dir_all(root.join("out"));
    }
    [fnv(cli), fnv(tool)]
}

fn r0_of(folder: &str, name: &str) -> Option<[u64; 2]> {
    R0.iter()
        .find(|(f, n, _)| *f == folder && *n == name)
        .map(|(_, _, d)| *d)
}

/// D1 and N1 (ADR 1016): the 34 case files keep their CLI and tool output bytes (R0); the bar's differ from R0.
#[test]
fn d1_other_cases_keep_their_output_bytes() {
    let mut c = Checks::new();
    let root = scratch("d1");
    for msh in [
        "rcfd-io/tests/data/tet_v4.1_ascii.msh",
        "rcfd-io/tests/data/tet_v2.2_bin.msh",
    ] {
        std::fs::create_dir_all(root.join(msh).parent().unwrap()).unwrap();
        std::fs::copy(crates().join(msh), root.join(msh)).unwrap();
    }
    for (folder, name) in CASES {
        let rel = format!("rcfd-api/tests/{folder}/{name}.toml");
        std::fs::create_dir_all(root.join(&rel).parent().unwrap()).unwrap();
        std::fs::copy(crates().join(&rel), root.join(&rel)).unwrap();
    }
    std::fs::create_dir_all(root.join("f1144")).unwrap();
    std::fs::write(root.join("f1144/bar.toml"), case_text()).unwrap();
    let s = server(&root);
    let mut equal = 0;
    for (folder, name) in CASES {
        let got = digests(&root, &s, &format!("rcfd-api/tests/{folder}/{name}.toml"));
        let want = r0_of(folder, name);
        let n = want.map_or(0, |w| (0..2).filter(|&k| got[k] == w[k]).count());
        equal += n;
        println!(
            "R0 (\"{folder}\", \"{name}\", [{:#018x}, {:#018x}]), {n} of 2 equal R0",
            got[0], got[1]
        );
    }
    c.holds(
        "D1",
        equal == 68,
        &format!("{equal} of 68 digests equal R0 (limit 68 of 68)"),
    );
    let got = digests(&root, &s, "f1144/bar.toml");
    let want = r0_of("f1144", "bar");
    let differ = want.map_or(0, |w| (0..2).filter(|&k| got[k] != w[k]).count());
    println!(
        "R0 (\"f1144\", \"bar\", [{:#018x}, {:#018x}]), {differ} of 2 differ from R0",
        got[0], got[1]
    );
    c.holds(
        "N1",
        differ == 2,
        &format!("{differ} of 2 digests of the bar differ from R0 (limit 2 of 2)"),
    );
    c.finish();
}
