//! ADR 1555 (F-1102): the project tool `migrate_case`, a generator case translated to a built mesh file and a `mesh.file`
//! case. C1 the family table against both schemas and the refused families; C2 every flow case file of the inventory runs
//! with the original's bits, C3 every solid one (heavy records beside fast tests of the same path); C4 the built mesh of
//! every enabled family is the generator's; C5 comments and other keys byte for byte; C6 no file is replaced; C7 a failed
//! write and C8 a cancel leave nothing half-written; C9 what cannot be translated is refused and nothing written.

use rcfd_api::cancel::{self, Token};
use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::Simulation;
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase};
use rcfd_io::native_mesh::{mesh_differences, read_file, solid_differences};
use rcfd_project::Project;
use rcfd_workspace::build::migrate::{translate, Source, FAMILIES};
use rcfd_workspace::{RpcError, Workspace};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

type Files = BTreeMap<String, Vec<u8>>;

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// A fresh project; its canonical root and its workspace.
fn setup(tag: &str) -> (PathBuf, Workspace) {
    let dir = std::env::temp_dir().join(format!("rcfd-f1102-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    Project::create(&dir.join("proj"), tag, "test").unwrap();
    let root = Project::open(&dir.join("proj")).unwrap().root().to_path_buf();
    let ws = Workspace::open(&root).unwrap();
    (root, ws)
}

/// Every file under `root` with its bytes (relative paths with `/`).
fn snapshot(root: &Path) -> Files {
    fn go(root: &Path, dir: &Path, out: &mut Files) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                go(root, &p, out);
            } else {
                let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                out.insert(rel, std::fs::read(&p).unwrap_or_default());
            }
        }
    }
    let mut out = Files::new();
    go(root, root, &mut out);
    out
}

/// The files that differ, without the journal and the kept revisions of `.rcfd/`.
fn changed(a: &Files, b: &Files) -> Vec<String> {
    let mut keys: Vec<&String> = a.keys().chain(b.keys()).collect();
    keys.sort();
    keys.dedup();
    let differs = |k: &&String| !k.starts_with(".rcfd/") && a.get(*k) != b.get(*k);
    keys.into_iter().filter(differs).cloned().collect()
}

/// A refusal: its code, first path and message.
fn refusal(r: Result<Value, RpcError>) -> (i64, String, String) {
    match r {
        Ok(v) => (0, String::new(), format!("not refused: {v}")),
        Err(e) => {
            let d = e.data.unwrap_or_default();
            let path = d["diagnostics"][0]["path"].as_str().unwrap_or_default().to_string();
            (e.code, path, e.message)
        }
    }
}

/// `text` translated by the library onto the file `../meshes/t.rcfdmesh`.
fn planned(text: &str, is_json: bool) -> String {
    planned_of(text, is_json, false)
}

fn planned_of(text: &str, is_json: bool, solid: bool) -> String {
    let src = Source {
        text,
        is_json,
        solid,
        base: &std::env::temp_dir(),
        sandbox: None,
        max_cells: usize::MAX,
    };
    translate(&src, "../meshes/t.rcfdmesh")
        .unwrap_or_else(|e| panic!("{} {:?}\n{text}", e.message, e.data))
        .text
}

// ------------------------------------------------------------------------------------------------------ the inventory

/// A case file of the inventory: its name in the repository, its text, its folder.
struct K {
    src: String,
    text: String,
    base: PathBuf,
    is_json: bool,
}

fn sorted(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    v.sort();
    v
}

/// The case files under `dir`, by the rule of `case_hashes_w48u.rs`.
fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for p in sorted(dir) {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_dir() {
            if !["runs", "target", "reference", "node_modules"].contains(&name.as_str()) {
                walk(&p, out);
            }
        } else if name.ends_with(".toml") || name.ends_with(".json") {
            out.push(p);
        }
    }
}

/// The TOML blocks of the pages under `dir`.
fn doc_blocks(dir: &Path, out: &mut Vec<(PathBuf, String)>) {
    for p in sorted(dir) {
        if p.is_dir() {
            doc_blocks(&p, out);
        } else if p.extension().is_some_and(|e| e == "md") {
            let text = std::fs::read_to_string(&p).unwrap();
            let mut block: Option<String> = None;
            for line in text.lines() {
                match &mut block {
                    None if line.trim_start().starts_with("```toml") => block = Some(String::new()),
                    Some(b) if line.trim_start().starts_with("```") => {
                        out.push((p.clone(), std::mem::take(b)));
                        block = None;
                    }
                    Some(b) => b.push_str(&format!("{line}\n")),
                    None => {}
                }
            }
        }
    }
}

/// The case files whose mesh comes from an enabled generator: flow or solid ones.
fn inventory(solid: bool) -> Vec<K> {
    let r = repo();
    let mut files = Vec::new();
    if solid {
        for d in ["cases", "example-projects", "bench", "crates"] {
            walk(&r.join(d), &mut files);
        }
        files.retain(|f| f.extension().is_some_and(|e| e == "toml"));
    } else {
        walk(&r.join("cases"), &mut files);
        for p in sorted(&r.join("example-projects")) {
            walk(&p.join("cases"), &mut files);
            walk(&p.join("meshes"), &mut files);
        }
        for c in sorted(&r.join("crates")) {
            walk(&c.join("tests").join("fixtures"), &mut files);
        }
    }
    let rel = |p: &Path| p.strip_prefix(&r).unwrap().to_string_lossy().replace('\\', "/");
    let mut all: Vec<K> = files
        .iter()
        .filter_map(|f| {
            Some(K {
                src: rel(f),
                text: std::fs::read_to_string(f).ok()?,
                base: f.parent()?.to_path_buf(),
                is_json: f.extension().is_some_and(|e| e == "json"),
            })
        })
        .collect();
    let mut blocks = Vec::new();
    doc_blocks(&r.join("docs"), &mut blocks);
    all.extend(blocks.into_iter().enumerate().map(|(i, (f, text))| K {
        src: format!("{} block {i}", rel(&f)),
        text,
        base: f.parent().unwrap().to_path_buf(),
        is_json: false,
    }));
    all.retain(|k| {
        let mesh = if solid {
            SolidCase::parse_toml_in(&k.text, &k.base).map(|c| c.tree.to_json()["mesh"].clone())
        } else if k.is_json {
            Case::parse_json_with(&k.text, &k.base, None).map(|c| c.get("mesh").unwrap())
        } else {
            Case::parse_toml_with(&k.text, &k.base, None).map(|c| c.get("mesh").unwrap())
        };
        mesh.is_ok_and(|m| {
            let enabled = |g: &Value| {
                FAMILIES
                    .iter()
                    .any(|f| f.solid == solid && f.enabled && *g == f.generator)
            };
            m["source"] == "generator" && enabled(&m["generator"])
        })
    });
    all
}

// ------------------------------------------------------------------------------------------- the test's own text reader

/// The comment of a line, a `#` outside quotes.
fn comment(line: &str) -> Option<&str> {
    let mut quote = None;
    for (i, c) in line.char_indices() {
        match (quote, c) {
            (None, '#') => return Some(line[i..].trim_end()),
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), c) if c == q => quote = None,
            _ => {}
        }
    }
    None
}

/// Whether `new` is `old` with only lines of the keys `removed` gone, their comments kept in place, and two lines more.
/// TOML of the inventory: one key per line, a list over several lines at most. The first fault is named.
fn only_cut(old: &str, new: &str, removed: &[String]) -> Result<(), String> {
    let mut new = new.lines().peekable();
    let mut added = 0;
    let mut table = String::new();
    let mut inside = false;
    for line in old.lines() {
        while new
            .peek()
            .is_some_and(|n| *n != line && (n.contains("source = \"file\"") || n.contains("file = \"../../meshes/")))
        {
            new.next();
            added += 1;
        }
        let code = line[..line.len() - comment(line).map_or(0, str::len)].trim();
        let header = !inside && code.starts_with('[');
        if header {
            table = code.trim_matches(['[', ']']).to_string();
        }
        let key = code.split('=').next().unwrap_or_default().trim();
        let path = match (header, table.is_empty()) {
            (true, _) => table.clone(),
            (_, true) => key.to_string(),
            _ => format!("{table}.{key}"),
        };
        let cut =
            inside || (!code.is_empty() && removed.iter().any(|r| path == *r || path.starts_with(&format!("{r}."))));
        if cut {
            let open = code.matches('[').count() as i64 - code.matches(']').count() as i64;
            inside = !header && (if inside { open >= 0 } else { open > 0 });
            if let Some(c) = comment(line) {
                if new.next().map(str::trim) != Some(c) {
                    return Err(format!("the comment is lost: {line}"));
                }
            }
        } else if new.next() != Some(line) {
            return Err(format!("the line is not kept: {line}"));
        }
    }
    let rest: Vec<&str> = new.collect();
    // without a [mesh] header left the new table stands at the end, after an empty line
    let at_end = rest.len() == 4 && rest[1] == "[mesh]" && added == 0;
    if (added == 2 && rest.is_empty()) || at_end {
        Ok(())
    } else {
        Err(format!("{added} lines added, at the end {rest:?}"))
    }
}

// ------------------------------------------------------------------------------------------------------------ C2 and C3

fn fnv(values: &[f64], h: &mut u64) {
    for b in values.iter().flat_map(|v| v.to_bits().to_le_bytes()) {
        *h = (*h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
}

/// The run of a flow case file: steps and the hash of its fields and face flux, or the diagnostics of a case that does not
/// start.
fn run_flow(path: &Path) -> Result<(usize, u64), Vec<String>> {
    let words = |d: Vec<Diagnostic>| {
        d.into_iter()
            .map(|d| format!("{}: {}", d.path, d.message))
            .collect::<Vec<_>>()
    };
    let case = Case::load(path).map_err(words)?;
    let adapted = case
        .get("mesh")
        .is_ok_and(|m| m["adapt"]["cycles"].as_f64() > Some(0.0));
    let mut sim = Simulation::new(&case).map_err(words)?;
    // ADR 1555: 60 steps; a case that adapts its mesh runs to its end (its first step is the whole adaptive loop)
    let n = sim.run(if adapted { usize::MAX } else { 60 });
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for f in ["ux", "uy", "uz", "p", "T", "k", "omega", "epsilon", "nut", "rho"] {
        if let Ok(v) = sim.field(f) {
            fnv(&v, &mut h);
        }
    }
    fnv(sim.flux(), &mut h);
    Ok((n, h))
}

/// The output files of a solid run (a JSON report without its list of output paths), or its diagnostics.
fn run_solid(path: &Path, out: &Path) -> Result<Files, Vec<String>> {
    std::fs::create_dir_all(out).unwrap();
    let run = run_solid_case_any(path, Some(out)).map_err(|d| {
        d.into_iter()
            .map(|d| format!("{}: {}", d.path, d.message))
            .collect::<Vec<_>>()
    })?;
    let mut files = snapshot(out);
    // a case that switches its files off: the report it returns
    let returned = match &run {
        CaseRun::Solid(r) => Some(&r.report),
        CaseRun::Intermediate(r) => Some(&r.report),
        CaseRun::Dynamic(r) => Some(&r.report),
        CaseRun::Nonlinear(r) => Some(&r.report),
        _ => None,
    };
    if let (true, Some(report)) = (files.is_empty(), returned) {
        files.insert("returned report".into(), serde_json::to_vec(report).unwrap());
    }
    for bytes in files.values_mut() {
        if let Ok(Value::Object(mut m)) = serde_json::from_slice(bytes) {
            m.remove("outputs");
            *bytes = serde_json::to_vec(&m).unwrap();
        }
    }
    assert!(!files.is_empty(), "{} wrote nothing", path.display());
    Ok(files)
}

/// C2 or C3 over the cases that `keep` accepts, and C5 and C6 on each. The number compared.
fn same_runs(tag: &str, solid: bool, keep: impl Fn(&str) -> bool) -> usize {
    let t = Instant::now();
    let (root, ws) = setup(tag);
    let (mut n, mut ran, mut bad) = (0, 0, Vec::new());
    for (i, k) in inventory(solid).into_iter().filter(|k| keep(&k.src)).enumerate() {
        // the case with the files beside it, in a folder of its own
        let dir = root.join(format!("cases/c{i}"));
        std::fs::create_dir_all(&dir).unwrap();
        for f in sorted(&k.base).iter().filter(|f| f.is_file()) {
            std::fs::copy(f, dir.join(f.file_name().unwrap())).unwrap();
        }
        let ext = if k.is_json { "json" } else { "toml" };
        let old = dir.join(format!("original_f1102.{ext}"));
        std::fs::write(&old, &k.text).unwrap();
        let args = json!({"case": format!("cases/c{i}/original_f1102.{ext}"), "name": format!("t{i}")});
        n += 1;
        let r = match ws.migrate_case(&args) {
            Ok(r) => r,
            Err(e) => {
                println!("{}: refused: {}: MISSED", k.src, e.message);
                bad.push(k.src);
                continue;
            }
        };
        let new = root.join(r["case"].as_str().unwrap());
        let text = std::fs::read_to_string(&new).unwrap();
        let removed: Vec<String> = serde_json::from_value(r["removed"].clone()).unwrap();
        let cut = if k.is_json {
            Ok(())
        } else {
            only_cut(&k.text, &text, &removed)
        };
        let kept = std::fs::read(&old).unwrap() == k.text.as_bytes();
        let (same, runs, what) = if solid {
            let (a, b) = (
                run_solid(&old, &root.join(format!("runs-a{i}"))),
                run_solid(&new, &root.join(format!("runs-b{i}"))),
            );
            let what = a.as_ref().map(|f| f.keys().cloned().collect::<Vec<_>>());
            (a == b, a.is_ok(), format!("{what:?}"))
        } else {
            let (a, b) = (run_flow(&old), run_flow(&new));
            (a == b, a.is_ok(), format!("{a:x?} and {b:x?}"))
        };
        ran += usize::from(runs);
        let ok = same && kept && cut.is_ok();
        println!(
            "{} ({}): {what}, text {cut:?}, original kept {kept}: {}",
            k.src,
            r["family"],
            met(ok)
        );
        if !ok {
            bad.push(k.src);
        }
    }
    println!(
        "{tag}: {n} cases, {ran} of them run, {} differ, {:.1} s",
        bad.len(),
        t.elapsed().as_secs_f64()
    );
    assert!(bad.is_empty(), "{bad:?}");
    n
}

#[test]
#[ignore = "ADR 1555 C2: heavy record, every flow case file run twice; c2_fast is the test of the same path"]
fn c2_every_flow_case_file_runs_with_the_bits_of_the_original_heavy() {
    assert!(same_runs("c2", false, |_| true) >= 20);
}

#[test]
fn c2_fast_five_flow_case_files_run_with_the_bits_of_the_original() {
    let files = [
        "example-projects/quick-start/cases/cavity-re100.toml",
        "example-projects/wind-tunnel/cases/step-re400.toml",
        "cases/channel/profile_inlet.toml",
        "cases/axial_fan_sector/axial_fan_sector.toml",
        "cases/sod/sod.toml",
    ];
    assert_eq!(same_runs("c2f", false, |s| files.contains(&s)), files.len());
}

#[test]
#[ignore = "ADR 1555 C3: heavy record, every solid case file run twice; c3_fast is the test of the same path"]
fn c3_every_solid_case_file_runs_with_the_bits_of_the_original_heavy() {
    assert!(same_runs("c3", true, |_| true) >= 30);
}

#[test]
fn c3_fast_four_solid_case_files_run_with_the_bits_of_the_original() {
    let files = [
        "bar_hex8.toml",
        "rotating_bar.toml",
        "cantilever_tet10.toml",
        "visco_relaxation_cube.toml",
    ];
    let n = same_runs("c3f", true, |s| files.iter().any(|f| s.ends_with(&format!("/{f}"))));
    assert!(n >= files.len(), "{n}");
}

// --------------------------------------------------------------------------------------------------------- C1 and C4

/// The values that a schema allows for `mesh.generator`.
fn generators(schema: &Value) -> Vec<String> {
    let v = &schema["properties"]["mesh"]["properties"]["generator"]["enum"];
    let mut v: Vec<String> = serde_json::from_value(v.clone()).unwrap_or_default();
    v.sort();
    v
}

#[test]
fn c1_every_generator_of_both_schemas_has_its_state_and_a_disabled_one_is_refused() {
    let flow = rcfd_api::schema::case_schema().to_json_schema();
    let solid = rcfd_api::solid_case::schema().to_json_schema();
    for (of_solid, schema, count) in [(false, flow, 16), (true, solid, 2)] {
        let mut table: Vec<String> = FAMILIES
            .iter()
            .filter(|f| f.solid == of_solid)
            .map(|f| f.generator.to_string())
            .collect();
        table.sort();
        let want = generators(&schema);
        println!(
            "C1 solid {of_solid}: {} rows of {}: {}",
            table.len(),
            want.len(),
            met(table == want)
        );
        assert_eq!((want.len(), table), (count, want));
    }
    let (root, ws) = setup("c1");
    let mut refused = 0;
    for f in FAMILIES.iter().filter(|f| !f.enabled) {
        let text = format!(
            "[mesh]\ngenerator = \"{}\"\nnx = 24\nnx_right = 20\nny = 3\nnz = 1\nny_right = 3\nnz_right = 1\nr_in = 0.5\nr_interface = 0.75\nr_out = 1.0\nlz = 0.4\n[physics]\nnu = 0.1\n",
            f.generator
        );
        std::fs::write(root.join("cases/k.toml"), text).unwrap();
        let before = snapshot(&root);
        let (code, path, message) = refusal(ws.migrate_case(&json!({"case": "cases/k.toml"})));
        println!("C1 {}: {code} {path}: {message}", f.generator);
        assert_eq!((code, path.as_str()), (1004, "mesh.generator"));
        assert!(message.contains(f.item) && f.item == "F-1093", "{message}");
        assert_eq!(snapshot(&root), before);
        refused += 1;
    }
    assert_eq!(refused, 2);
}

/// The mesh settings of one case per enabled family, away from their defaults.
fn off_defaults(generator: &str) -> String {
    let ring = "nx = 24\nny = 4\nnz = 3\nr_in = 0.4\nr_out = 1.1\nlz = 0.6\ngrading = 1.5\n";
    match generator {
        "cavity_2d" => "nx = 7\nny = 5\nlx = 2.0\nly = 0.5\n".into(),
        "box_2d" => "nx = 7\nny = 9\nlx = 2.0\nly = 0.5\ngrading = 2.0\nperiodic_x = true\n".into(),
        "channel_2d" => "nx = 7\nny = 9\nlx = 2.0\nly = 0.5\ndepth = 0.2\ngrading = 2.0\n".into(),
        "channel_2d_interface" => {
            "nx = 6\nny = 5\nnx_right = 7\nny_right = 8\nlx = 2.0\nly = 0.5\ndepth = 0.2\n".into()
        }
        "wedge_2d" => "nx = 12\nny = 6\nlx = 2.0\nly = 1.5\nramp_angle = 12.0\nramp_start = 0.4\n".into(),
        "nozzle_2d" => "nx = 12\nny = 6\nlx = 3.0\nly = 1.0\nthroat_height = 0.6\nexit_height = 1.2\n".into(),
        "cylinder_ogrid" => "nx = 24\nny = 6\nr_in = 0.5\nr_out = 4.0\ngrading = 3.0\ndepth = 0.3\n".into(),
        "annulus_3d" => ring.into(),
        "annulus_3d_interface" => format!("{ring}ny_right = 5\nnz_right = 4\n"),
        "annulus_3d_stage" => format!("{ring}nx_right = 18\nny_right = 5\nnz_right = 4\n"),
        "annulus_3d_sector" => format!("{ring}sector_angle = 50.0\n"),
        "pipe_sweep" => "nx = 16\nny = 5\nnz = 4\nr_out = 0.8\nlz = 1.5\ngrading = 1.5\n".into(),
        "box_3d" => "nx = 5\nny = 4\nnz = 3\nlx = 2.0\nly = 0.5\nlz = 0.7\n".into(),
        "box" => {
            "element = \"tet10\"\nlengths = [2.0, 0.5, 0.4]\ndivisions = [5, 2, 3]\norigin = [0.1, 0.2, 0.3]\n".into()
        }
        "fan_blade" => "blade = 1\ndivisions = [8, 2, 6]\n".into(),
        other => panic!("no case for {other}"),
    }
}

#[test]
fn c4_the_mesh_of_every_enabled_family_is_the_generators() {
    let (root, ws) = setup("c4");
    let mut bad = Vec::new();
    let enabled: Vec<_> = FAMILIES.iter().filter(|f| f.enabled).collect();
    for f in &enabled {
        let tail = if f.solid {
            "[materials.a]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n"
        } else {
            "[physics]\nnu = 0.01\n"
        };
        let text = if f.generator == "axial_fan_sector" {
            let shipped = std::fs::read_to_string(repo().join("cases/axial_fan_sector/axial_fan_sector.toml")).unwrap();
            shipped.replace("n_blades = 5", "n_blades = 7")
        } else {
            format!(
                "[mesh]\ngenerator = \"{}\"\n{}{tail}",
                f.generator,
                off_defaults(f.generator)
            )
        };
        let name = format!("k_{}", f.generator);
        let old = root.join(format!("cases/{name}.toml"));
        std::fs::write(&old, &text).unwrap();
        let r = match ws.migrate_case(&json!({"case": format!("cases/{name}.toml")})) {
            Ok(r) => r,
            Err(e) => {
                println!("C4 {}: refused: {}: MISSED", f.generator, e.message);
                bad.push(f.generator);
                continue;
            }
        };
        let built = read_file(root.join(r["mesh"].as_str().unwrap())).unwrap();
        let differences = if f.solid {
            let case = SolidCase::parse_toml_in(&text, &root).unwrap().build().unwrap();
            solid_differences(&built.solid.expect("a solid mesh"), case.model.mesh())
        } else {
            let mesh = rcfd_api::sim::build_mesh(&Case::load(&old).unwrap()).unwrap();
            mesh_differences(&built.mesh.expect("a flow mesh"), &mesh)
        };
        let v = ws.build_mesh(&json!({"name": format!("{name}-built"), "verify": true}));
        let equal = v.as_ref().is_ok_and(|v| v["equal"] == true);
        let ok = differences.is_empty() && equal;
        println!(
            "C4 {}: differences {differences:?}, verify equal {equal}: {}",
            f.generator,
            met(ok)
        );
        if !ok {
            bad.push(f.generator);
        }
    }
    println!("C4: {} families, {} missed", enabled.len(), bad.len());
    assert_eq!(enabled.len(), 16);
    assert!(bad.is_empty(), "{bad:?}");
}

// ---------------------------------------------------------------------------------------------------------------- C5

const OLD: &str = r##"# head
title = "a # b"   # the title
physics.nu = 1.0e-2   # as written

# about the mesh
[mesh]   # its table
# which generator
generator = "box_2d"   # a box
nx = 6 # along x
  'ny' = 12	# along y, by a tab
layer_walls = 'lower'   # the lower "wall"
wall_layers=3
first_layer_height = 1e-2
depth = 0.50   # read by no box

# about the lid
[boundaries."ymax"]
velocity = "fixed"
velocity_value = [ 1.0, # u
  0.0, 0.0 ]
"##;

const NEW: &str = r##"# head
title = "a # b"   # the title
physics.nu = 1.0e-2   # as written

# about the mesh
[mesh]   # its table
# which generator
source = "file"
file = "../meshes/t.rcfdmesh"
# a box
# along x
  # along y, by a tab
# the lower "wall"
depth = 0.50   # read by no box

# about the lid
[boundaries."ymax"]
velocity = "fixed"
velocity_value = [ 1.0, # u
  0.0, 0.0 ]
"##;

#[test]
fn c5_comments_and_all_other_keys_keep_their_bytes() {
    let crlf = |s: &str| s.replace('\n', "\r\n");
    let bare = |s: &str| s.trim_end().to_string();
    for (what, old, new) in [
        ("LF", OLD.to_string(), NEW.to_string()),
        ("CRLF", crlf(OLD), crlf(NEW)),
        ("no final newline", bare(OLD), bare(NEW)),
    ] {
        let got = planned(&old, false);
        println!("C5 {what}: {}", met(got == new));
        assert_eq!(got, new, "{what}");
    }
    // the last line of the text is a cut one
    assert_eq!(
        planned(
            "[physics]\nnu = 0.01\n[mesh]\ngenerator = \"cavity_2d\"\nnx = 4 # n",
            false
        ),
        "[physics]\nnu = 0.01\n[mesh]\nsource = \"file\"\nfile = \"../meshes/t.rcfdmesh\"\n# n\n"
    );
    // dotted keys, and no mesh settings at all
    assert_eq!(
        planned(
            "mesh.generator = \"cavity_2d\" # g\nmesh.nx = 4\nphysics.nu = 0.01\n",
            false
        ),
        "mesh.source = \"file\"\nmesh.file = \"../meshes/t.rcfdmesh\"\n# g\nphysics.nu = 0.01\n"
    );
    assert_eq!(
        planned("[physics]\nnu = 0.01 # n\n", false),
        "[physics]\nnu = 0.01 # n\n\n[mesh]\nsource = \"file\"\nfile = \"../meshes/t.rcfdmesh\"\n"
    );
    // a list over several lines, and a table of its own that goes
    let tail = "[materials.a]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n";
    let solid = format!("[mesh]\ngenerator = \"box\"\nlengths = [ 2.0, # long\n  # and\n  0.5, 0.4 ] # thin\ndivisions = [\n  4,\n  2, 2\n]\n{tail}");
    assert_eq!(
        planned_of(&solid, false, true),
        format!("[mesh]\nsource = \"file\"\nfile = \"../meshes/t.rcfdmesh\"\n# long\n# and\n# thin\n{tail}")
    );
    let json_old = "{\n  \"mesh\": {\n    \"generator\": \"cavity_2d\",\n    \"nx\": 4,\n    \"depth\": 5.0e-1\n  },\n  \"physics\": {\"nu\":   1E-2}\n}\n";
    let json_new = "{\n  \"mesh\": {\n    \"source\": \"file\",\n    \"file\": \"../meshes/t.rcfdmesh\",\n    \"depth\": 5.0e-1\n  },\n  \"physics\": {\"nu\":   1E-2}\n}\n";
    assert_eq!(planned(json_old, true), json_new);
    println!("C5 last line cut, dotted keys, no mesh table, JSON: met");
}

// ------------------------------------------------------------------------------------------------------- C6, C7 and C8

const CAVITY: &str = "# a cavity\n[mesh]\ngenerator = \"cavity_2d\" # square\nnx = 40\nny = 40\n[physics]\nnu = 0.01\n";

#[test]
fn c6_no_file_is_replaced() {
    let (root, ws) = setup("c6");
    std::fs::write(root.join("cases/a.toml"), CAVITY).unwrap();
    for taken in [
        "cases/a-built.toml",
        "cases/a-built.json",
        "cases/A-BUILT.toml",
        "meshes/a-built.rcfdmesh",
        "meshes/A-Built.rcfdmesh",
        "meshes/a-built.recipe.json",
        "meshes/a-built.RECIPE.json",
    ] {
        std::fs::create_dir_all(root.join("meshes")).unwrap();
        std::fs::write(root.join(taken), "of the user").unwrap();
        let before = snapshot(&root);
        let (code, path, message) = refusal(ws.migrate_case(&json!({"case": "cases/a.toml"})));
        let ok = code == 1004 && path == "name" && snapshot(&root) == before;
        println!("C6 {taken}: {message}: {}", met(ok));
        assert!(ok, "{taken}: {code} {path} {message}");
        std::fs::remove_file(root.join(taken)).unwrap();
    }
    let before = snapshot(&root);
    let r = ws
        .migrate_case(&json!({"case": "cases/a.toml", "reason": "c6"}))
        .unwrap();
    let after = snapshot(&root);
    assert_eq!(
        changed(&before, &after),
        [
            "cases/a-built.toml",
            "meshes/a-built.rcfdmesh",
            "meshes/a-built.recipe.json"
        ]
    );
    let journal = String::from_utf8(after[".rcfd/edits.jsonl"].clone()).unwrap();
    let kinds: Vec<Value> = journal
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap()["kind"].take())
        .collect();
    assert!(
        kinds.ends_with(&[json!("mesh_built"), json!("case_created")]),
        "{kinds:?}"
    );
    assert_eq!(after["cases/a.toml"], CAVITY.as_bytes());
    let again = refusal(ws.migrate_case(&json!({"case": "cases/a.toml"})));
    let now = refusal(ws.migrate_case(&json!({"case": r["case"], "name": "b"})));
    println!("C6 repeated: {again:?}; the new case: {now:?}");
    assert_eq!((again.0, now.0, now.1.as_str()), (1004, 1004, "mesh.source"));
    assert_eq!(snapshot(&root), after);
}

/// Take away or give back the right to make files in `dir`: its mode, on Windows an entry of its access list for everyone.
fn can_write(dir: &Path, yes: bool) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = if yes { 0o755 } else { 0o555 };
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(mode)).unwrap();
    }
    #[cfg(windows)]
    {
        let entry = if yes {
            ["/remove:d", "*S-1-1-0"]
        } else {
            ["/deny", "*S-1-1-0:(WD)"]
        };
        // icacls does not take the form `\\?\` of a canonical path
        let dir = dir.to_string_lossy().replace(r"\\?\", "");
        let o = std::process::Command::new("icacls")
            .arg(dir)
            .args(entry)
            .output()
            .unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stdout));
    }
}

/// The case cannot be written, after the mesh and its recipe were: a folder without the right to write.
#[test]
fn c7_a_failed_write_leaves_no_new_file() {
    let (root, ws) = setup("c7");
    let dir = root.join("cases");
    std::fs::write(dir.join("a.toml"), CAVITY).unwrap();
    let before = snapshot(&root);
    can_write(&dir, false);
    let probe_written = std::fs::write(dir.join("probe"), "").is_ok();
    let r = refusal(ws.migrate_case(&json!({"case": "cases/a.toml"})));
    can_write(&dir, true);
    let after = snapshot(&root);
    println!(
        "C7: {r:?}; changed {:?}: {}",
        changed(&before, &after),
        met(before == after)
    );
    assert!(!probe_written, "this test needs a user whom the folder's rights bind");
    assert_ne!(r.0, 0, "{r:?}");
    assert_eq!(after, before);
    // the same call goes through once the folder can be written
    ws.migrate_case(&json!({"case": "cases/a.toml"})).unwrap();
}

#[test]
fn c8_a_cancel_leaves_all_three_files_or_none() {
    let (root, ws) = setup("c8");
    std::fs::write(root.join("cases/a.toml"), CAVITY).unwrap();
    let t = Instant::now();
    ws.migrate_case(&json!({"case": "cases/a.toml", "name": "whole"}))
        .unwrap();
    let whole = t.elapsed();
    let want = snapshot(&root);
    let (mut none, mut all) = (0, 0);
    for i in 0..60u32 {
        let name = format!("n{i}");
        let before = snapshot(&root);
        let token = Token::new();
        let r = std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(whole * i / 45);
                token.cancel();
            });
            cancel::run(&token, || {
                ws.migrate_case(&json!({"case": "cases/a.toml", "name": name}))
                    .map(|_| ())
            })
        });
        let after = snapshot(&root);
        let new = changed(&before, &after);
        if new.is_empty() {
            none += 1;
            assert!(r.is_none(), "call {i} was answered and wrote nothing");
            continue;
        }
        all += 1;
        let files = [
            format!("cases/{name}.toml"),
            format!("meshes/{name}.rcfdmesh"),
            format!("meshes/{name}.recipe.json"),
        ];
        assert_eq!(new, files, "call {i}");
        assert_eq!(after[&files[1]], want["meshes/whole.rcfdmesh"], "call {i}");
        assert_eq!(after[&files[2]], want["meshes/whole.recipe.json"], "call {i}");
        let text = String::from_utf8(after[&files[0]].clone()).unwrap();
        assert_eq!(
            text.replace(&name, "whole").as_bytes(),
            want["cases/whole.toml"],
            "call {i}"
        );
    }
    println!("C8: a call takes {whole:?}; cancelled at 60 moments: {none} left nothing, {all} all three files");
    assert_eq!(none + all, 60);
    assert!(none > 0, "no cancel came in time");
    assert!(whole > Duration::ZERO);
}

// ---------------------------------------------------------------------------------------------------------------- C9

#[test]
fn c9_what_cannot_be_translated_is_refused_and_nothing_written() {
    let (root, ws) = setup("c9");
    let remeshing = "[mesh]\ngenerator = \"box_3d\"\nnx = 20\nny = 2\nnz = 2\nlx = 1.0\nly = 0.1\nlz = 0.1\n[solver]\nalgorithm = \"compressible\"\nend_time = 2.0\n[compressible]\nflux = \"hllc\"\nreconstruction = \"tvd_van_leer\"\nrk_order = 3\ncfl = 0.4\ngamma = 1.4\n[compressible.initial.left]\ndensity = 1.0\npressure = 1.0\n[dynamic_mesh]\nenabled = true\ndeformation = \"remeshing\"\nmoving_patches = [\"xmax\"]\ndisplacement_expression_x = \"-0.3 [m] * (1 - cos(pi * t / 4 [s]))\"\n[dynamic_mesh.remeshing]\nh0 = 0.035\n";
    for (what, text, path) in [
        (
            "on a file",
            "[mesh]\nsource = \"file\"\nfile = \"none.msh\"\n[physics]\nnu = 0.01\n".to_string(),
            "mesh",
        ),
        ("scale", CAVITY.replace("nx = 40", "nx = 40\nscale = 2.0"), "mesh.scale"),
        ("remeshing", remeshing.to_string(), "mesh.source"),
        ("not valid", CAVITY.replace("nx = 40", "nx = -4"), "mesh"),
        (
            "inline table",
            "mesh = {generator = \"cavity_2d\", nx = 4}\nphysics = {nu = 0.01}\n".to_string(),
            "mesh",
        ),
    ] {
        std::fs::write(root.join("cases/k.toml"), text).unwrap();
        let before = snapshot(&root);
        let (code, at, message) = refusal(ws.migrate_case(&json!({"case": "cases/k.toml"})));
        let ok = code != 0 && at.starts_with(path) && snapshot(&root) == before;
        println!("C9 {what}: {code} at {at}: {message}: {}", met(ok));
        assert!(ok, "{what}");
        if what == "remeshing" {
            assert!(message.contains("not valid on a mesh file"), "{message}");
        }
    }
}
