//! F-1261 (ADR 1303): behind the project sandbox the solid case of a motion's `inertia_from`, its mesh file and its superelement
//! files are read from inside the project only. Checks C1 to C4, E1 and E2 of the registration, seeds S1 to S9; every row
//! prints its numbers and `met` or `MISSED` before the one assertion of its test. The file names nothing that the base
//! commit does not have, so that the digests of E1 and E2 can be recorded there.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::Simulation;
use rcfd_api::solid_case::run_solid_case_any;
use rcfd_api::validate_case::{validate, Input};
use rcfd_fem::builders::hex_box;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const KEY: &str = "motions.rotor.inertia_from.solid_case";
const OUTSIDE: &str = "outside the sandbox";
/// In every file outside the project that does not read.
const MARKER: &str = "zq7marker";
/// Recorded from the base commit 590cd5763: the reports and the runs of E1, the runs and the error texts of E2.
const RECORDED: [u64; 4] = [
    0x9f83_5819_9057_8137,
    0x1528_73bd_65c5_e08f,
    0xf0e4_4194_83db_9539,
    0x4c8e_1910_48a2_83a8,
];

/// Prints the rows and fails with every one that is not met.
fn report(id: &str, rows: &[(String, bool)]) {
    for (t, ok) in rows {
        println!("{id}: {t}: {}", if *ok { "met" } else { "MISSED" });
    }
    assert!(rows.iter().all(|r| r.1), "{id}");
}

/// FNV-1a 64.
fn digest(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// The digest `d` against `want` of the base. The bits of a run were recorded on Windows; elsewhere the mathematics library
/// may round otherwise, and a run's digest is printed only.
fn row(what: &str, d: u64, want: u64) -> (String, bool) {
    let same = d == want || (what.contains("runs") && !cfg!(windows));
    (format!("{what}: digest {d:#018x} (base {want:#018x})"), same)
}

// ---- the cases ----

/// The flow case: a solved rotor on the cylindrical-interface annulus with its inertia from `set` of `file`.
fn flow(file: &str, set: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"annulus_3d_cylindrical_interface\"\nnx = 48\nnx_right = 40\nny = 3\nnz = 1\nny_right = 3\nnz_right = 1\n\
         r_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n\n[mesh.sliding]\nmotion = \"rotor\"\nrotor_walls = \"rotating\"\n\n\
         [physics]\nnu = 1.0\n\n[boundaries.inner]\nvelocity = \"fixed\"\n\n[boundaries.outer]\nvelocity = \"fixed\"\n\n\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\n\
         [solver]\ncomponent_diagonal = \"averaged\"\nalgorithm = \"piso\"\ndt = 0.005\nend_time = 1.0\n\n\
         [motions.rotor]\nregion = \"rotor\"\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\n\n\
         [motions.rotor.initial]\nangular_velocity = 1.0\n\n\
         [motions.rotor.inertia_from]\nsolid_case = {}\nset = {}\n",
        json!(file),
        json!(set)
    )
}

const STEEL: &str = "\n[materials.steel]\nyoungs_modulus = 2.1e11\npoisson_ratio = 0.3\ndensity = 7.85\n";

/// A bar of `8 x 2 x 2` cells from `x0`, made by the solid case itself, then `tail`.
fn bar(x0: f64, tail: &str) -> String {
    format!(
        "[mesh]\nelement = \"hex8\"\norigin = [{x0:?}, 0.0, 0.0]\nlengths = [0.5, 0.1, 0.08]\ndivisions = [8, 2, 2]\n{STEEL}{tail}"
    )
}

fn hold(set: &str) -> String {
    format!("\n[constraints.c]\nset = \"{set}\"\ncomponents = [\"x\", \"y\", \"z\"]\n")
}

/// The solid case on the mesh file `mesh`.
fn on_mesh(mesh: &str, key: &str) -> String {
    format!(
        "[mesh]\nsource = \"file\"\nfile = {}\n{key}{STEEL}{}",
        json!(mesh),
        hold("xmin")
    )
}

/// The solid case that carries the reduced part `part`.
fn with_part(part: &str) -> String {
    bar(
        0.5,
        &format!("\n[superelements.half]\nfile = {}\nset = \"xmin\"\n", json!(part)),
    )
}

// ---- the folder ----

/// `project` (`cases`, `solids`, `meshes`) and `outside` in a folder of the test's own.
struct Folder(PathBuf);

impl Folder {
    fn new(tag: &str) -> Folder {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("f1261_{}_{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for d in ["project/cases", "project/solids", "project/meshes", "outside"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        let f = Folder(dir);
        let mut m = hex_box([0.0; 3], [0.5, 0.1, 0.08], [8, 2, 2]).unwrap();
        m.add_element_set("tip", vec![0, 1]).unwrap();
        let native = NativeMesh {
            solid: Some(m),
            ..Default::default()
        };
        let part = "\n[reduction]\ninterface = \"xmax\"\nmodes = 3\nfile = \"part.cms\"\n";
        f.put("outside/part.toml", &bar(0.0, &(hold("xmin") + part)));
        run_solid_case_any(f.0.join("outside/part.toml"), None).unwrap();
        write_file(f.0.join("outside/bar.rcfdmesh"), &native).unwrap();
        for (from, to) in [
            ("outside/part.cms", "project/solids/part.cms"),
            ("outside/bar.rcfdmesh", "project/meshes/bar.rcfdmesh"),
        ] {
            std::fs::copy(f.0.join(from), f.0.join(to)).unwrap();
        }
        let plain = bar(0.0, &hold("xmin"));
        for at in ["outside", "project/cases", "project/solids"] {
            f.put(&format!("{at}/plain.toml"), &plain);
        }
        f.put("project/solids/meshed.toml", &on_mesh("../meshes/bar.rcfdmesh", ""));
        f.put("project/solids/carrier.toml", &with_part("part.cms"));
        let bad = format!("{MARKER} = = {MARKER}\n{MARKER} {MARKER}\n");
        for n in ["bad.toml", "bad.msh", "bad.cms"] {
            f.put(&format!("outside/{n}"), &bad);
        }
        f
    }

    fn put(&self, name: &str, text: &str) {
        std::fs::write(self.0.join(name), text).unwrap();
    }

    /// The absolute path of `name` with `/`.
    fn absolute(&self, name: &str) -> String {
        self.0.join(name).to_string_lossy().replace('\\', "/")
    }

    fn root(&self) -> PathBuf {
        self.0.join("project")
    }

    /// The seeds S1 to S9: the solid case each flow case names.
    fn seeds(&self) -> Vec<(&'static str, String)> {
        let own = |id: &str, text: String| {
            self.put(&format!("project/cases/{id}.toml"), &text);
            format!("{id}.toml")
        };
        vec![
            ("S1 case ../..", "../../outside/plain.toml".into()),
            ("S2 case absolute", self.absolute("outside/plain.toml")),
            ("S3 case unreadable", "../../outside/bad.toml".into()),
            ("S4 mesh ../..", own("s4", on_mesh("../../outside/bar.rcfdmesh", ""))),
            (
                "S5 mesh absolute",
                own("s5", on_mesh(&self.absolute("outside/bar.rcfdmesh"), "")),
            ),
            ("S6 mesh unreadable", own("s6", on_mesh("../../outside/bad.msh", ""))),
            ("S7 part ../..", own("s7", with_part("../../outside/part.cms"))),
            (
                "S8 part absolute",
                own("s8", with_part(&self.absolute("outside/part.cms"))),
            ),
            ("S9 part unreadable", own("s9", with_part("../../outside/bad.cms"))),
        ]
    }

    fn validate(&self, text: &str) -> (Vec<Value>, String) {
        let mut r = validate(&Input {
            text,
            is_json: false,
            solid: false,
            base_dir: &self.root().join("cases"),
            root: &self.root(),
            confine: &|_, _| Ok(()),
        });
        r.diagnostics
            .retain(|d| d["code"] != "SV305" && d["check"] != "time_step"); // F-1223, F-1081
        let whole = json!([r.kind, r.diagnostics, r.spec, r.setup_graph]).to_string();
        (r.diagnostics, whole)
    }

    fn simulation(&self, text: &str, sandbox: Option<&Path>) -> Result<Simulation, Vec<Diagnostic>> {
        Simulation::new(&Case::parse_toml_with(text, &self.root().join("cases"), sandbox).unwrap())
    }

    /// The errors of a run behind the sandbox `root`; empty when it is accepted.
    fn refusal(&self, file: &str, root: &Path) -> Vec<Diagnostic> {
        self.simulation(&flow(file, "all"), Some(root))
            .err()
            .unwrap_or_default()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The bits of the fields and of the angle after two steps.
fn two_steps(mut sim: Simulation) -> Vec<u8> {
    for _ in 0..2 {
        sim.step();
        assert!(sim.failure().is_none(), "{:?}", sim.failure());
    }
    let s = sim.pimple_solver().unwrap();
    let u = s.u.values.iter().flat_map(|u| [u[0], u[1], u[2]]);
    let all = u.chain(s.p.values.iter().copied()).chain(s.phi.iter().copied());
    let angle = sim.monitors.get("sliding_angle").unwrap().y.clone();
    all.chain(angle).flat_map(|x| x.to_bits().to_le_bytes()).collect()
}

/// `link` to the folder `target` (a junction on Windows, which needs no privilege).
fn dir_link(target: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    {
        let native = |p: &Path| p.to_string_lossy().replace('/', "\\");
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J", &native(link), &native(target)])
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
    }
}

// ---- the rows ----

#[test]
fn c1_validate_case_refuses_each_outside_file_at_its_key() {
    let f = Folder::new("c1");
    let mut out = Vec::new();
    for (name, file) in f.seeds() {
        let (ds, whole) = f.validate(&flow(&file, "all"));
        let errors: Vec<&Value> = ds.iter().filter(|d| d["severity"] == "error").collect();
        let at: Vec<String> = errors.iter().map(|d| format!("{} {}", d["code"], d["path"])).collect();
        let text = errors.first().map_or("", |d| d["message"].as_str().unwrap());
        let quoted = whole.matches(MARKER).count();
        let ok = errors.len() == 1
            && errors[0]["code"] == "VC120"
            && errors[0]["path"] == KEY
            && text.contains(OUTSIDE)
            && quoted == 0;
        out.push((format!("{name}: {at:?} {text:?}, marker {quoted} times"), ok));
    }
    report("C1", &out);
}

#[test]
fn c2_a_run_refuses_each_outside_file_at_its_key() {
    let f = Folder::new("c2");
    let svc = Service::new(ServiceConfig {
        root: Some(f.root()),
        ..Default::default()
    });
    let call = |method: &str, params: Value| {
        svc.handle_request(&json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}))
            .unwrap()
    };
    let mut out = Vec::new();
    for (name, file) in f.seeds() {
        let text = flow(&file, "all");
        let ds = f.refusal(&file, &f.root());
        let ok =
            ds.len() == 1 && ds[0].path == KEY && ds[0].message.contains(OUTSIDE) && !ds[0].message.contains(MARKER);
        out.push((format!("{name}: simulation {ds:?}"), ok));
        let made = call("session.create", json!({"toml": text, "base_dir": "cases"}));
        let r = call("run.initialize", json!({"session": made["result"]["session"]}));
        let e = &r["error"];
        let ok = e["code"] == 1003
            && e["data"]["diagnostics"][0]["path"] == KEY
            && e["data"]["diagnostics"][0]["message"]
                .as_str()
                .unwrap()
                .contains(OUTSIDE)
            && !r.to_string().contains(MARKER);
        out.push((format!("{name}: service {}", e["code"]), ok));
    }
    report("C2", &out);
}

#[test]
fn c3_the_kinds_of_path() {
    let f = Folder::new("c3");
    let root = f.root();
    dir_link(&f.0.join("outside"), &root.join("cases/away"));
    dir_link(&root.join("solids"), &root.join("cases/near"));
    let mut accepted = vec![
        ("..", "../solids/plain.toml".to_string()),
        ("./x/..", "./../cases/plain.toml".to_string()),
        ("absolute", f.absolute("project/solids/plain.toml")),
        ("link inside", "near/plain.toml".to_string()),
    ];
    let mut refused = vec![
        ("link outside", "away/plain.toml".to_string()),
        ("missing outside", "../../outside/none.toml".to_string()),
        ("missing outside, absolute", f.absolute("outside/none/none.toml")),
        ("missing behind a link", "away/none.toml".to_string()),
    ];
    if cfg!(windows) {
        accepted.push(("another case", "../SOLIDS/Plain.TOML".to_string()));
        accepted.push((
            "another case, absolute",
            f.absolute("project/solids/plain.toml").to_uppercase(),
        ));
        for (n, p) in [
            ("UNC", "\\\\127.0.0.1\\f1261none\\plain.toml"),
            ("UNC with /", "//127.0.0.1/f1261none/plain.toml"),
            ("device", "\\\\.\\f1261none"),
        ] {
            refused.push((n, p.to_string()));
        }
    }
    let mut out = Vec::new();
    for (name, file) in &accepted {
        let ds = f.refusal(file, &root);
        out.push((format!("{name} accepted: {ds:?}"), ds.is_empty()));
    }
    let of = |file: &str| {
        f.refusal(file, &root)
            .first()
            .map_or(String::new(), |d| d.message.clone())
    };
    for (name, file) in &refused {
        let (got, want) = (of(file), format!("{file}: file '{file}' is {OUTSIDE}"));
        out.push((format!("{name} refused: {got:?}"), got == want));
    }
    let there = "../../outside/plain.toml";
    let (exists, missing) = (of(there), of("../../outside/none.toml"));
    let same = !exists.is_empty() && exists.replace("plain", "none") == missing;
    out.push(("a missing file outside has the text of one that exists".into(), same));
    let inside = of("../solids/none.toml");
    let ok = inside.contains("cannot read") && !inside.contains(OUTSIDE);
    out.push((format!("missing inside: {}", ok), ok));
    let ds = f.refusal("plain.toml", &f.0.join("no-such-root"));
    let ok = ds.len() == 1 && ds[0].path == KEY && ds[0].message.contains("cannot be resolved");
    out.push((format!("a root that does not resolve: {} diagnostics", ds.len()), ok));
    report("C3", &out);
}

#[test]
fn c4_the_check_vc264_reads_no_outside_mesh() {
    let f = Folder::new("c4");
    let mut out = Vec::new();
    for (name, mesh, limit) in [
        ("outside", "../../outside/bar.rcfdmesh", 0),
        ("inside", "../meshes/bar.rcfdmesh", 1),
    ] {
        f.put("project/cases/cut.toml", &on_mesh(mesh, "excluded_sets = [\"tip\"]\n"));
        let (ds, _) = f.validate(&flow("cut.toml", "tip"));
        let n = ds.iter().filter(|d| d["code"] == "VC264").count();
        out.push((format!("mesh {name}: {n} VC264 (limit {limit})"), n == limit));
    }
    report("C4", &out);
}

#[test]
fn e1_cases_inside_the_project_keep_their_bytes() {
    let f = Folder::new("e1");
    let (mut reports, mut runs, mut errors) = (Vec::new(), Vec::new(), 0);
    for file in ["plain.toml", "../solids/meshed.toml", "../solids/carrier.toml"] {
        let text = flow(file, "all");
        let (ds, whole) = f.validate(&text);
        errors += ds.iter().filter(|d| d["severity"] == "error").count();
        reports.extend(whole.into_bytes());
        runs.extend(two_steps(f.simulation(&text, Some(&f.root())).unwrap()));
    }
    let (a, b) = (digest(&reports), digest(&runs));
    report(
        "E1",
        &[
            (format!("{errors} errors (limit 0)"), errors == 0),
            row("3 reports", a, RECORDED[0]),
            row("3 runs of 2 steps", b, RECORDED[1]),
        ],
    );
}

#[test]
fn e2_without_a_sandbox_nothing_changes() {
    let f = Folder::new("e2");
    let (mut runs, mut texts, mut n) = (Vec::new(), String::new(), [0, 0]);
    for (_, file) in f.seeds() {
        match f.simulation(&flow(&file, "all"), None) {
            Ok(sim) => {
                n[0] += 1;
                runs.extend(two_steps(sim));
            }
            Err(ds) => {
                n[1] += 1;
                texts += &json!(ds).to_string();
            }
        }
    }
    // the folder's name, in both spellings, taken out
    let base = f.0.to_string_lossy().into_owned();
    let quoted = json!(base).to_string();
    let texts = texts
        .replace(&quoted[1..quoted.len() - 1], "D")
        .replace(&f.absolute(""), "D/");
    let texts = texts.replace("\\\\", "/");
    println!("E2 texts: {texts}");
    let (a, b) = (digest(&runs), digest(texts.as_bytes()));
    report(
        "E2",
        &[
            (format!("{} run, {} refused (limit 6, 3)", n[0], n[1]), n == [6, 3]),
            row("6 runs of 2 steps", a, RECORDED[2]),
            row("error texts", b, RECORDED[3]),
        ],
    );
}
