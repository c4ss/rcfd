//! ADR 0994 (F-1088): C7c, the corrected form of ADR 0988's C7b (E1 of ADR 0942 on the cavity cases of the inventory).
//! The built file read back equals the generator's mesh of the case without its `[mesh.transform]` (the tool builds no
//! transform), and the case on the built file has the content hash of the case on the generator, both with the case's
//! own `[mesh.transform]`. The inventory walk and the helpers are those of `build_mesh_f1088.rs`, written again here
//! unchanged (that file is an existing test and is not edited).

mod common;

use common::*;
use rcfd_api::case::Case;
use rcfd_mcp::policy::Policy;
use rcfd_mesh::Mesh;
use rcfd_workspace::project::Project;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

/// A fresh project; its canonical root.
fn setup(name: &str) -> PathBuf {
    let dir = project(&format!("f1088{name}"));
    Project::open(&dir).unwrap().root().to_path_buf()
}

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// The rule of `case_hashes_w48u.rs` `walk`, written again.
fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut es: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    es.sort();
    for p in es {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_dir() {
            if name != "runs" && name != "target" && name != "reference" {
                walk(&p, out);
            }
        } else if name.ends_with(".toml") || name.ends_with(".json") {
            out.push(p);
        }
    }
}

/// The fenced TOML blocks of `docs/**/*.md`: (file, block text), as `case_hashes_w48u.rs` reads them.
fn doc_blocks() -> Vec<(PathBuf, String)> {
    fn md(dir: &Path, out: &mut Vec<PathBuf>) {
        let mut es: Vec<PathBuf> = std::fs::read_dir(dir)
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect();
        es.sort();
        for p in es {
            if p.is_dir() {
                md(&p, out);
            } else if p.extension().is_some_and(|e| e == "md") {
                out.push(p);
            }
        }
    }
    let mut files = Vec::new();
    md(&repo().join("docs"), &mut files);
    let mut out = Vec::new();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        let mut block: Option<String> = None;
        for line in text.lines() {
            match &mut block {
                None if line.trim_start().starts_with("```toml") => block = Some(String::new()),
                Some(b) if line.trim_start().starts_with("```") => {
                    out.push((f.clone(), std::mem::take(b)));
                    block = None;
                }
                Some(b) => {
                    b.push_str(line);
                    b.push('\n');
                }
                None => {}
            }
        }
    }
    out
}

/// The five inline cavity cases of `baseline_hashes.rs` (its lines 16 to 20).
fn inline_cavity(alg: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"cavity_2d\"\nnx = 20\nny = 20\n[physics]\nnu = 0.01\n[boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"{alg}\"\nconvection = \"linear_upwind\"\nmax_iterations = 60\nend_time = 0.3\ndt = 0.01\n"
    )
}

const ALGS: [&str; 5] = ["simple", "simplec", "coupled", "piso", "pimple"];

/// The cavity cases of the inventory: (source, case).
fn inventory() -> Vec<(String, Case)> {
    let r = repo();
    let mut files = Vec::new();
    walk(&r.join("cases"), &mut files);
    for p in ["quick-start", "wind-tunnel"] {
        walk(&r.join("example-projects").join(p).join("cases"), &mut files);
        walk(&r.join("example-projects").join(p).join("meshes"), &mut files);
    }
    let mut crates: Vec<PathBuf> = std::fs::read_dir(r.join("crates"))
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    crates.sort();
    for c in crates {
        walk(&c.join("tests").join("fixtures"), &mut files);
    }
    let rel = |p: &Path| {
        p.strip_prefix(&r)
            .map(|q| q.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| p.display().to_string())
    };
    let mut out: Vec<(String, Case)> = Vec::new();
    let mut keep = |src: String, c: Result<Case, Vec<rcfd_api::case::Diagnostic>>| {
        if let Ok(c) = c {
            let s = |k: &str| {
                c.get(k)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_default()
            };
            let n = |k: &str| c.get(k).ok().and_then(|v| v.as_u64()).unwrap_or(0);
            if s("mesh.source") == "generator"
                && s("mesh.generator") == "cavity_2d"
                && n("mesh.nx") * n("mesh.ny") <= 400_000
            {
                out.push((src, c));
            }
        }
    };
    for f in &files {
        keep(rel(f), Case::load(f));
    }
    for (f, text) in doc_blocks() {
        let parsed = Case::parse_toml_in(&text, f.parent().unwrap());
        keep(format!("{} block {:016x}", rel(&f), fnv(text.as_bytes())), parsed);
    }
    for alg in ALGS {
        keep(
            format!("baseline_hashes inline {alg}"),
            Case::parse_toml(&inline_cavity(alg)),
        );
    }
    out
}

fn fnv(b: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for x in b {
        h ^= u64::from(*x);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// The case's JSON with `edit` applied to its `mesh` table, read again against the case's folder.
fn with_mesh(c: &Case, edit: impl FnOnce(&mut Map<String, Value>)) -> Case {
    let mut v = c.tree().to_json();
    if let Some(m) = v.get_mut("mesh").and_then(Value::as_object_mut) {
        edit(m);
    }
    Case::from_json_in(&v, &c.base_dir).expect("edited case reads")
}

/// The inventory built through the tool: (source, K, G0 the generator mesh of K less its transform, B's file).
fn built_inventory(tag: &str) -> Vec<(String, Case, Mesh, PathBuf)> {
    let root = setup(tag);
    let s = server(&root, Policy::default());
    let mut out = Vec::new();
    for (i, (src, k)) in inventory().into_iter().enumerate() {
        let get = |p: &str| k.get(&format!("mesh.{p}")).unwrap();
        let params = json!({"nx": get("nx"), "ny": get("ny"), "lx": get("lx"), "ly": get("ly")});
        let name = format!("k{i}");
        let r = call(
            &s,
            "build_mesh",
            json!({"family": "cavity_2d", "params": params, "name": name}),
        );
        assert_eq!(r["isError"], false, "{src}: {r}");
        let g_case = with_mesh(&k, |m| {
            m.remove("transform");
        });
        let g0 = rcfd_api::sim::build_mesh(&g_case).expect("legacy mesh");
        out.push((src, k, g0, root.join(format!("meshes/{name}.rcfdmesh"))));
    }
    out
}

/// K_file as a result: `Err` with the diagnostics when the case reader refuses it. Every key of K but the family's is
/// kept, `[mesh.transform]` included.
fn try_k_file(k: &Case, file: &Path) -> Result<Case, Vec<rcfd_api::case::Diagnostic>> {
    let mut v = k.tree().to_json();
    if let Some(m) = v.get_mut("mesh").and_then(Value::as_object_mut) {
        for key in ["generator", "nx", "ny", "lx", "ly"] {
            m.remove(key);
        }
        m.insert("source".into(), json!("file"));
        m.insert("file".into(), json!(file.to_string_lossy()));
    }
    Case::from_json_in(&v, &k.base_dir)
}

/// The out-of-scope refusals of C9b (F-1095, F-1099): adaptation or the coarse pre-solve on a mesh file.
fn out_of_scope(d: &[rcfd_api::case::Diagnostic]) -> bool {
    d.iter().any(|x| {
        (x.path == "mesh.source" && x.message.starts_with("a mesh file is not available with [mesh.adapt]"))
            || (x.path == "initial.method" && x.message.contains("an imported mesh (mesh.source = \"file\") has none"))
    })
}

const NAMED: [&str; 9] = [
    "baseline_hashes inline simple",
    "baseline_hashes inline simplec",
    "baseline_hashes inline coupled",
    "baseline_hashes inline piso",
    "baseline_hashes inline pimple",
    "crates/rcfd-workspace/tests/fixtures/legacy_runner_1248a76/cavity.toml",
    "example-projects/quick-start/cases/cavity-re100.toml",
    "example-projects/quick-start/cases/cavity-re400.toml",
    "cases/cavity/adapt_re100.toml",
];

/// C7c (E1, ADR 0994): the built file equals G0 in every case; the case on the built file has the hash of the case on
/// the generator, both with the case's `[mesh.transform]`, in every case in scope.
#[test]
fn c7c_e1_built_file_equals_the_generator_mesh_same_transform() {
    let t = std::time::Instant::now();
    let inv = built_inventory("c7c");
    let (mut bad, mut scope) = (0, Vec::new());
    for (src, k, g0, file) in &inv {
        let m = rcfd_io::native_mesh::read_file(file)
            .expect("built file reads")
            .mesh
            .expect("a mesh");
        let d = rcfd_io::native_mesh::mesh_differences(&m, g0);
        let with_transform = k.get("mesh.transform").map(|v| !v.is_null()).unwrap_or(false);
        let (good_case, via) = match try_k_file(k, file) {
            Ok(kf) => {
                let h_file = rcfd_api::sim::build_mesh(&kf).map(|x| x.content_hash());
                let h_gen = rcfd_api::sim::build_mesh(k).map(|x| x.content_hash());
                let good = matches!((&h_file, &h_gen), (Ok(a), Ok(b)) if a == b);
                (
                    good,
                    format!(
                        "{:?} against the generator case's {:?}",
                        h_file.map(|h| format!("{h:016x}")),
                        h_gen.map(|h| format!("{h:016x}"))
                    ),
                )
            }
            Err(e) if out_of_scope(&e) => {
                scope.push(src.clone());
                (true, "K_file out of scope (refused at its read)".to_string())
            }
            Err(e) => (false, format!("K_file refused: {e:?}")),
        };
        let good = d.is_empty() && good_case;
        bad += usize::from(!good);
        println!(
            "C7c {src}: {} cells, transform {with_transform}, file against G0 {:016x}: differences {d:?}; the K_file case's hash {via}: {}",
            g0.n_cells(),
            g0.content_hash(),
            met(good)
        );
    }
    let missing: Vec<&str> = NAMED
        .iter()
        .copied()
        .filter(|n| !inv.iter().any(|x| x.0 == *n))
        .collect();
    println!(
        "C7c: {} cases, {bad} with a difference or a refusal; out of scope for the K_file part {scope:?}; named cases missing {missing:?}: {} ({:.1} s)",
        inv.len(),
        met(bad == 0 && missing.is_empty()),
        t.elapsed().as_secs_f64()
    );
    assert!(bad == 0 && missing.is_empty());
}
