//! F-405 (ADR 0873): the MCP tools `solid_check` and `solid_run` against the library entry `run_solid_case_any`. T1:
//! the check of the 17 registered cases; T2: the run's report and files equal the library run's; J1: `rcfd solid --check
//! --json` gives the value of `solid_check`; T3: refusals with key and line; T4: the sandbox; T5: permissions and
//! descriptors; X1: a flow case with a `[solid]` table (ADR 0307) is not run; G1, G2: the tool lists are the goldens with
//! exactly the two tools added after `design_sobol`.

mod common;

use common::{err_code, ok, rpc_call, Mcp};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::solid_case::run_solid_case_any;
use rcfd_mcp::policy::{Policy, PERMISSION_DENIED};
use rcfd_mcp::McpServer;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

const DEFAULT: &str = include_str!("golden/tools_list_default.json");
const PROJECT: &str = include_str!("golden/tools_list_project_f270.json");

/// The two tools of this item, in the order of the list.
const NEW: [&str; 2] = ["solid_check", "solid_run"];

fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd-f405-mcp-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn server(root: &Path, policy: Policy) -> McpServer {
    let cfg = ServiceConfig {
        root: Some(root.to_path_buf()),
        ..Default::default()
    };
    McpServer::new(Service::new(cfg), policy)
}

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

/// As `solid_cli_f405.rs` (and `f616_superelement_case.rs`) build it.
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

/// The registered cases of ADR 0873 and the analysis of D3.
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

/// The library run of `case` into `d/out`, renamed to `d/lib`: its files, its report and the paths it wrote.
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
        "{} missing: J1 needs it next to rcfd-mcp (cargo build -p rcfd-cli)",
        p.display()
    );
    p
}

fn sorted(v: &Value) -> Vec<String> {
    let mut s: Vec<String> = v
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap().to_string())
        .collect();
    s.sort();
    s
}

/// T1, T2, J1 (ADR 0873): every family through the two tools against the library run, and the CLI's `--check --json`.
#[test]
fn t1_t2_j1_every_family_against_the_library() {
    let d = scratch("t1");
    let paths = place(&d);
    let s = server(&d, Policy::default());
    let rcfd = rcfd_bin();
    let out = d.join("out");
    let mut same = 0;
    for (case, (name, analysis)) in paths.iter().zip(CASES) {
        let c = case.to_string_lossy().into_owned();
        let folder = files(case.parent().unwrap());
        let (lib, report, lib_paths) = library(case, &d);
        // T1
        let chk = ok(&rpc_call(&s, "solid_check", json!({"path": c}))["result"]);
        assert_eq!(
            chk,
            json!({"ok": true, "exit_code": 0, "analysis": analysis,
                   "mesh": {"nodes": report["mesh"]["nodes"], "elements": report["mesh"]["elements"]},
                   "diagnostics": []}),
            "T1 {name}"
        );
        assert!(!out.exists(), "T1 {name}: a file was written");
        assert_eq!(
            files(case.parent().unwrap()),
            folder,
            "T1 {name}: the case's folder changed"
        );
        // J1: the CLI's --check --json is the same value
        let o = Command::new(&rcfd)
            .args(["solid", &c, "--check", "--json"])
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(0), "J1 {name}");
        let cli: Value = serde_json::from_slice(&o.stdout).unwrap();
        assert_eq!(cli, chk, "J1 {name}");
        // T2
        let r = rpc_call(&s, "solid_run", json!({"path": c, "out_dir": out.to_string_lossy()}));
        let v = ok(&r["result"]);
        assert_eq!(v["ok"], true, "T2 {name}");
        assert_eq!(v["analysis"], analysis, "T2 {name}");
        assert!(
            v["report"] == report,
            "T2 {name}: the report differs from the library's"
        );
        assert_eq!(sorted(&v["written"]), lib_paths, "T2 {name}: the paths");
        assert!(files(&out) == lib, "T2 {name}: the files differ from the library's");
        assert_eq!(
            files(case.parent().unwrap()),
            folder,
            "T2 {name}: the case's folder changed"
        );
        std::fs::remove_dir_all(&out).unwrap();
        same += 1;
    }
    assert_eq!(same, 17);
    eprintln!("T1, J1, T2: {same} of 17 cases");
}

fn cantilever(d: &Path, name: &str, edit: impl Fn(&str) -> String) -> PathBuf {
    let t = std::fs::read_to_string(crates().join("rcfd-api/tests/solid_cases/cantilever_hex8.toml")).unwrap();
    let p = d.join(name);
    std::fs::write(&p, edit(&t)).unwrap();
    p
}

/// T3, X1 (ADR 0873): the refusals of E1 and E2 and the flow case with `[solid]` through the tools.
#[test]
fn t3_x1_refusals_with_key_and_line() {
    let d = scratch("t3");
    let s = server(&d, Policy::default());
    let out = d.join("out");
    let good = cantilever(&d, "good.toml", |t| t.to_string());
    assert_eq!(
        ok(&rpc_call(&s, "solid_check", json!({"path": good.to_string_lossy()}))["result"])["ok"],
        true
    );
    let flow = "title = \"cli cavity\"\n[mesh]\ngenerator = \"cavity_2d\"\nnx = 8\nny = 8\n[physics]\nnu = 0.01\n\
                [boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\n\
                velocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 300\n\
                tolerance_u = 1e-5\ntolerance_p = 1e-5\n[solid]\ncase = \"beam.toml\"\n";
    let coupled = d.join("coupled.toml");
    std::fs::write(&coupled, flow).unwrap();
    let solid_line = flow.lines().position(|l| l == "[solid]").unwrap() + 1;
    let cases = [
        (
            "E1 (i)",
            cantilever(&d, "unknown.toml", |t| {
                t.replacen("[mesh]\n", "[mesh]\ncolour = \"red\"\n", 1)
            }),
            "mesh.colour",
            6,
        ),
        (
            "E1 (ii)",
            cantilever(&d, "missing.toml", |t| t.replacen("youngs_modulus = 2.0e11\n", "", 1)),
            "materials.steel.youngs_modulus",
            20,
        ),
        (
            "E1 (iii)",
            cantilever(&d, "negative.toml", |t| {
                t.replacen("youngs_modulus = 2.0e11", "youngs_modulus = -1.0", 1)
            }),
            "materials.steel",
            20,
        ),
        ("X1", coupled, "solid", solid_line),
    ];
    let has = |diags: &Value, key: &str, line: usize| {
        diags
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["path"] == key && x["line"] == json!(line))
    };
    for (name, case, key, line) in &cases {
        let c = case.to_string_lossy().into_owned();
        let v = ok(&rpc_call(&s, "solid_check", json!({"path": c}))["result"]);
        assert_eq!(v["ok"], false, "T3 {name}");
        assert_eq!(v["exit_code"], 3, "T3 {name}");
        assert!(has(&v["diagnostics"], key, *line), "T3 {name}: {v}");
        let r = rpc_call(&s, "solid_run", json!({"path": c, "out_dir": out.to_string_lossy()}))["result"].clone();
        assert_eq!(err_code(&r), 1003, "T3 {name}");
        assert!(
            has(&r["structuredContent"]["error"]["data"]["diagnostics"], key, *line),
            "T3 {name}: {r}"
        );
        assert!(!out.exists(), "T3 {name}: a file was written");
    }
    // E2 through the tools: the check accepts, the run is -32000 naming output.vtu
    let bad = cantilever(&d, "badout.toml", |t| {
        t.replacen("vtu = \"cantilever_hex8.vtu\"", "vtu = \"missing/result.vtu\"", 1)
    });
    let c = bad.to_string_lossy().into_owned();
    assert_eq!(
        ok(&rpc_call(&s, "solid_check", json!({"path": c}))["result"])["ok"],
        true,
        "T3 E2 check"
    );
    let r = rpc_call(&s, "solid_run", json!({"path": c, "out_dir": out.to_string_lossy()}))["result"].clone();
    assert_eq!(err_code(&r), -32000, "T3 E2");
    let e = &r["structuredContent"]["error"];
    assert!(has(&e["data"]["diagnostics"], "output.vtu", 50), "T3 E2: {r}");
    assert!(!out.join("missing").exists());
    eprintln!("T3: 3 refusals and X1 with key and line through both tools; E2 -32000 at output.vtu");
}

/// T4 (ADR 0873): every path through the sandbox.
#[test]
fn t4_the_sandbox() {
    let d = scratch("t4");
    let root = d.join("root");
    std::fs::create_dir_all(&root).unwrap();
    let s = server(&root, Policy::default());
    let msh = "rcfd-io/tests/data/tet_v4.1_ascii.msh";
    std::fs::copy(crates().join(msh), d.join("outside.msh")).unwrap();
    let good = cantilever(&root, "good.toml", |t| t.to_string());
    let evil = cantilever(&root, "evil.toml", |t| {
        t.replacen("vtu = \"cantilever_hex8.vtu\"", "vtu = \"../../evil.vtu\"", 1)
    });
    let gmsh = std::fs::read_to_string(crates().join("rcfd-api/tests/solid_cases/gmsh_uniaxial.toml")).unwrap();
    let outside = root.join("outside.toml");
    std::fs::write(
        &outside,
        gmsh.replacen("../../../rcfd-io/tests/data/tet_v4.1_ascii.msh", "../outside.msh", 1),
    )
    .unwrap();
    // the control: the unchanged case runs inside the root
    let r = rpc_call(&s, "solid_run", json!({"path": "good.toml", "out_dir": "out"}))["result"].clone();
    assert_eq!(ok(&r)["ok"], true, "T4 control");
    std::fs::remove_dir_all(root.join("out")).unwrap();
    let before_root = files(&root);
    let before_d: Vec<String> = files(&d).keys().cloned().collect();
    let calls = [
        ("solid_check", json!({"path": "../x.toml"}), "../x.toml"),
        ("solid_run", json!({"path": "../x.toml"}), "../x.toml"),
        (
            "solid_run",
            json!({"path": good.to_string_lossy(), "out_dir": "../out"}),
            "../out",
        ),
        (
            "solid_run",
            json!({"path": evil.to_string_lossy(), "out_dir": "out"}),
            "output.vtu",
        ),
        ("solid_check", json!({"path": outside.to_string_lossy()}), "mesh.file"),
        (
            "solid_run",
            json!({"path": outside.to_string_lossy(), "out_dir": "out"}),
            "mesh.file",
        ),
    ];
    for (tool, args, named) in &calls {
        let r = rpc_call(&s, tool, args.clone())["result"].clone();
        assert_eq!(err_code(&r), 1004, "T4 {tool} {args}: {r}");
        let m = r["structuredContent"]["error"]["message"].as_str().unwrap();
        assert!(m.contains(named), "T4 {tool} {args}: {m}");
    }
    assert_eq!(files(&root), before_root, "T4: a file was written in the root");
    assert_eq!(
        files(&d).keys().cloned().collect::<Vec<_>>(),
        before_d,
        "T4: a file was written outside"
    );
    eprintln!("T4: {} calls refused with 1004", calls.len());
}

/// T5 (ADR 0873): the read-only server, the descriptors, an unknown argument.
#[test]
fn t5_permissions_and_descriptors() {
    let d = scratch("t5");
    let good = cantilever(&d, "good.toml", |t| t.to_string());
    let c = good.to_string_lossy().into_owned();
    let ro = server(&d, Policy::read_only());
    assert_eq!(
        ok(&rpc_call(&ro, "solid_check", json!({"path": c}))["result"])["ok"],
        true,
        "T5 read-only check"
    );
    let r = rpc_call(&ro, "solid_run", json!({"path": c, "out_dir": "out"}))["result"].clone();
    assert_eq!(err_code(&r), PERMISSION_DENIED, "T5 read-only run");
    assert!(!d.join("out").exists());
    let s = server(&d, Policy::default());
    let list = s.tool_list();
    let tool = |n: &str| {
        list["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == n)
            .unwrap()
            .clone()
    };
    let (chk, run) = (tool("solid_check"), tool("solid_run"));
    assert_eq!(chk["_meta"]["rcfd/access"], "read");
    assert_eq!(chk["_meta"]["rcfd/needsApproval"], false);
    assert_eq!(chk["annotations"]["readOnlyHint"], true);
    assert_eq!(run["_meta"]["rcfd/access"], "write_files");
    assert_eq!(run["_meta"]["rcfd/needsApproval"], true);
    assert_eq!(run["annotations"]["readOnlyHint"], false);
    for t in [&chk, &run] {
        assert_eq!(t["inputSchema"]["additionalProperties"], false);
        assert_eq!(t["inputSchema"]["required"], json!(["path"]));
    }
    let r = rpc_call(&s, "solid_check", json!({"path": c, "frobnicate": 1}));
    assert_eq!(r["error"]["code"], -32602, "T5 unknown argument: {r}");
}

/// `tools/list` of an `rcfd-mcp` process started with `args`.
fn live_list(args: &[&str]) -> Vec<Value> {
    let mut m = Mcp::start(args);
    let r = m.request("tools/list", json!({}));
    r["result"]["tools"].as_array().unwrap().clone()
}

fn names(v: &[Value]) -> Vec<String> {
    v.iter().map(|t| t["name"].as_str().unwrap().to_string()).collect()
}

/// G1, G2 (ADR 0873): the lists are the goldens with exactly the two tools added right after `design_sobol`.
#[test]
#[ignore = "record of the registered run of ADR 0873 (9ab932a0): G1 held; G2 failed at design_run_operating_map, a defective set-up (the project golden holds the class write_files of the three tools of ADR 0196); corrected by amendment 1 as g2_project_list_after_amendment_1"]
fn g1_g2_the_lists_are_the_goldens_with_the_two_tools() {
    let gold: Value = serde_json::from_str(DEFAULT).unwrap();
    let gold = gold["tools"].as_array().unwrap().clone();
    let mut entries: Option<Vec<Value>> = None;
    for args in [&[][..], &["--root", "."][..], &["--read-only"][..]] {
        let live = live_list(args);
        let n = names(&live);
        let at = n.iter().position(|x| x == "design_sobol").unwrap();
        assert_eq!(n[at + 1..at + 3], NEW, "G1 {args:?}: the two after design_sobol");
        let two: Vec<Value> = live[at + 1..at + 3].to_vec();
        if let Some(e) = &entries {
            assert_eq!(e, &two, "G1 {args:?}");
        }
        entries = Some(two);
        let rest: Vec<Value> = live
            .iter()
            .filter(|t| !NEW.contains(&t["name"].as_str().unwrap()) && t["name"] != "create_project")
            .cloned()
            .collect();
        assert!(
            serde_json::to_string(&rest).unwrap() == serde_json::to_string(&gold).unwrap(),
            "G1 {args:?}: the list without the three differs from the golden"
        );
    }
    let entries = entries.unwrap();
    // G2: with a project
    let dir = common::project("f405-g2");
    let live = live_list(&["--project", &dir.to_string_lossy()]);
    let n = names(&live);
    let at = n.iter().position(|x| x == "design_sobol").unwrap();
    assert_eq!(n[at + 1..at + 3], NEW, "G2: the two after design_sobol");
    assert_eq!(
        live[at + 1..at + 3].to_vec(),
        entries,
        "G2: the descriptors of the list without a project"
    );
    let pg: Value = serde_json::from_str(PROJECT).unwrap();
    let pg = pg["tools"].as_array().unwrap();
    let mut compared = 0;
    for t in live.iter().filter(|t| !NEW.contains(&t["name"].as_str().unwrap())) {
        let g = pg
            .iter()
            .find(|g| g["name"] == t["name"])
            .unwrap_or_else(|| panic!("G2: {} is not in the project golden", t["name"]));
        assert_eq!(
            t.to_string(),
            g.to_string(),
            "G2: {} differs from the project golden",
            t["name"]
        );
        compared += 1;
    }
    eprintln!(
        "G1: {} golden tools + 2 + create_project; G2: {} live tools, {compared} compared with the project golden",
        gold.len(),
        live.len()
    );
}

/// G2 as amendment 1 of ADR 0873 corrects it: the project list holds the two right after `design_sobol` with the
/// descriptors of the list without a project; every live name is in the project golden; the golden's entries after its
/// first 52 are live byte for byte; every live tool of the default golden is that golden's entry but the class `execute`
/// of the three tools of ADR 0196.
#[test]
#[ignore = "record of ADR 0873 amendment 1 (2a8f0d50): held on the branch; with the additive edit (G3) part (c) slices the golden at an index the edit moves; corrected by amendment 2 as g2_project_list_after_amendment_2"]
fn g2_project_list_after_amendment_1() {
    let plain = live_list(&[]);
    let pn = names(&plain);
    let pa = pn.iter().position(|x| x == "design_sobol").unwrap();
    let entries: Vec<Value> = plain[pa + 1..pa + 3].to_vec();
    assert_eq!(names(&entries), NEW);
    let dir = common::project("f405-g2a1");
    let live = live_list(&["--project", &dir.to_string_lossy()]);
    let n = names(&live);
    let at = n.iter().position(|x| x == "design_sobol").unwrap();
    // (a)
    assert_eq!(n[at + 1..at + 3], NEW, "G2 (a): the two after design_sobol");
    assert_eq!(
        live[at + 1..at + 3].to_vec(),
        entries,
        "G2 (a): the descriptors of the list without a project"
    );
    let rest: Vec<&Value> = live
        .iter()
        .filter(|t| !NEW.contains(&t["name"].as_str().unwrap()))
        .collect();
    let pg: Value = serde_json::from_str(PROJECT).unwrap();
    let pg = pg["tools"].as_array().unwrap();
    // (b)
    for t in &rest {
        assert!(
            pg.iter().any(|g| g["name"] == t["name"]),
            "G2 (b): {} is not in the project golden",
            t["name"]
        );
    }
    // (c)
    for g in &pg[52..] {
        let l = rest
            .iter()
            .find(|t| t["name"] == g["name"])
            .unwrap_or_else(|| panic!("G2 (c): {} is not listed", g["name"]));
        assert_eq!(
            l.to_string(),
            g.to_string(),
            "G2 (c): {} differs from the project golden",
            g["name"]
        );
    }
    // (d)
    let dg: Value = serde_json::from_str(DEFAULT).unwrap();
    let mut kept = 0;
    for g in dg["tools"].as_array().unwrap() {
        let Some(l) = rest.iter().find(|t| t["name"] == g["name"]) else {
            continue;
        };
        let mut want = g.clone();
        if ["design_run_study", "design_evaluate", "design_run_operating_map"].contains(&g["name"].as_str().unwrap()) {
            want["_meta"]["rcfd/access"] = json!("execute");
        }
        assert_eq!(
            l.to_string(),
            want.to_string(),
            "G2 (d): {} differs from the default golden",
            g["name"]
        );
        kept += 1;
    }
    eprintln!(
        "G2: {} live tools, the two after design_sobol; {} golden entries after 52 compared; {kept} kept session tools",
        live.len(),
        pg.len() - 52
    );
}

/// G2 as amendment 2 of ADR 0873 corrects amendment 1's part (c), which held an index of the golden: the project list holds the two right after `design_sobol` with the
/// descriptors of the list without a project; every live name is in the project golden; the golden's entries after its
/// first 52 are live byte for byte; every live tool of the default golden is that golden's entry but the class `execute`
/// of the three tools of ADR 0196.
#[test]
fn g2_project_list_after_amendment_2() {
    let plain = live_list(&[]);
    let pn = names(&plain);
    let pa = pn.iter().position(|x| x == "design_sobol").unwrap();
    let entries: Vec<Value> = plain[pa + 1..pa + 3].to_vec();
    assert_eq!(names(&entries), NEW);
    let dir = common::project("f405-g2a2");
    let live = live_list(&["--project", &dir.to_string_lossy()]);
    let n = names(&live);
    let at = n.iter().position(|x| x == "design_sobol").unwrap();
    // (a)
    assert_eq!(n[at + 1..at + 3], NEW, "G2 (a): the two after design_sobol");
    assert_eq!(
        live[at + 1..at + 3].to_vec(),
        entries,
        "G2 (a): the descriptors of the list without a project"
    );
    let rest: Vec<&Value> = live
        .iter()
        .filter(|t| !NEW.contains(&t["name"].as_str().unwrap()))
        .collect();
    let pg: Value = serde_json::from_str(PROJECT).unwrap();
    // amendment 2: the two taken out of the golden before (c) slices it, so the index holds after the re-recording
    let pg: Vec<Value> = pg["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|g| !NEW.contains(&g["name"].as_str().unwrap()))
        .cloned()
        .collect();
    // (b)
    for t in &rest {
        assert!(
            pg.iter().any(|g| g["name"] == t["name"]),
            "G2 (b): {} is not in the project golden",
            t["name"]
        );
    }
    // (c)
    for g in &pg[52..] {
        let l = rest
            .iter()
            .find(|t| t["name"] == g["name"])
            .unwrap_or_else(|| panic!("G2 (c): {} is not listed", g["name"]));
        assert_eq!(
            l.to_string(),
            g.to_string(),
            "G2 (c): {} differs from the project golden",
            g["name"]
        );
    }
    // (d)
    let dg: Value = serde_json::from_str(DEFAULT).unwrap();
    let mut kept = 0;
    for g in dg["tools"].as_array().unwrap() {
        let Some(l) = rest.iter().find(|t| t["name"] == g["name"]) else {
            continue;
        };
        let mut want = g.clone();
        if ["design_run_study", "design_evaluate", "design_run_operating_map"].contains(&g["name"].as_str().unwrap()) {
            want["_meta"]["rcfd/access"] = json!("execute");
        }
        assert_eq!(
            l.to_string(),
            want.to_string(),
            "G2 (d): {} differs from the default golden",
            g["name"]
        );
        kept += 1;
    }
    eprintln!(
        "G2: {} live tools, the two after design_sobol; {} golden entries after 52 compared; {kept} kept session tools",
        live.len(),
        pg.len() - 52
    );
}
