//! The mesh file a case reads (ADR 0734 P4, Q4 (a)): `mesh.file` of a case whose `mesh.source` is `"file"`, after the
//! run's `--set` entries, resolved against the case's folder as `rcfd run --case-dir` resolves it. A generator case has
//! none, so its `run.json` keeps `mesh` and `mesh_hash` absent.
//!
//! The case is read as TOML or JSON only for these two keys; whatever else it says is the solver's business.

use serde_json::Value;
use std::path::{Path, PathBuf};

/// The case text as JSON, `None` when it does not parse: read by the case's extension (`.json` JSON, else TOML), else as the
/// other of the two, because the solver goes by the text (ADR 1688 amendment 2). No text is a case in both.
pub(crate) fn case_value(text: &[u8], name: &Path) -> Option<Value> {
    let text = std::str::from_utf8(text).ok()?;
    let read = |json: bool| -> Option<Value> {
        if json {
            serde_json::from_str(text).ok()
        } else {
            let t: toml::Table = toml::from_str(text).ok()?;
            serde_json::to_value(t).ok()
        }
    };
    let json = name.extension().is_some_and(|e| e.eq_ignore_ascii_case("json"));
    read(json).or_else(|| read(!json))
}

/// The value a `--set path=value` entry gives (`rcfd_api::chain::apply_set`: JSON, else the bare text).
pub(crate) fn set_value(v: &str) -> Value {
    let v = v.trim();
    serde_json::from_str(v).unwrap_or_else(|_| Value::String(v.to_string()))
}

/// The mesh file or folder of the case `text` (file name `name`, for its format) with the run's `set` entries, its
/// relative path joined to `case_dir`; `None` for a generator case or a case that does not read.
pub fn case_mesh(text: &[u8], name: &Path, case_dir: &Path, set: &[String]) -> Option<PathBuf> {
    let mut case = case_value(text, name)?;
    set.iter().for_each(|e| crate::files::apply(&mut case, e));
    let mesh = &case["mesh"];
    if mesh["source"].as_str() != Some("file") {
        return None;
    }
    let file = mesh["file"].as_str().filter(|f| !f.is_empty())?;
    let p = Path::new(file);
    Some(if p.is_absolute() {
        p.to_path_buf()
    } else {
        case_dir.join(p)
    })
}

/// Whether `path` names a mesh recipe: its file name ends in `.recipe.json`, ASCII case ignored.
pub(crate) fn is_recipe(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.len() > ".recipe.json".len() && n.to_ascii_lowercase().ends_with(".recipe.json"))
}

/// The `mesh_hash` of a run record (ADR 0734 P4) for the mesh path `path`. A mesh recipe (F-1027, ADR 0946 D6: a file
/// whose name ends in `.recipe.json`, ASCII case ignored) has `fnv64:` of `recipe\0<recipe hash>\nsource\0<source
/// hash>\n`, the source being the recipe's `source.path` joined to the recipe's folder; `None` when the recipe does not
/// parse or either cannot be hashed. Any other path has the hash of [`rcfd_project::filehash::hash_path`], as before.
pub fn mesh_hash(path: &Path) -> Option<String> {
    use rcfd_project::filehash::hash_path;
    if !is_recipe(path) {
        return hash_path(path).ok().map(|h| h.hash);
    }
    let r = hash_path(path).ok()?.hash;
    let text = std::fs::read(path).ok()?;
    let v: Value = serde_json::from_slice(&text).ok()?;
    let source = v["source"]["path"].as_str()?;
    let s = hash_path(&path.parent()?.join(source)).ok()?.hash;
    Some(rcfd_project::records::hash_bytes(
        format!("recipe\0{r}\nsource\0{s}\n").as_bytes(),
    ))
}

/// Key of `settings` in `run.json` with the meshes that the run changes to (F-1509, ADR 1673 amendment 4): `{<name>: {path,
/// hash}}`. Absent without the table `[dynamic_mesh.meshes]`.
pub const LATER_MESHES: &str = "later_meshes";

/// The meshes that a run of the case changes to on the way, read as [`case_mesh`] reads the first one: names and paths. Empty
/// unless `[dynamic_mesh]` is enabled.
pub fn later_meshes(text: &[u8], name: &Path, case_dir: &Path, set: &[String]) -> Vec<(String, PathBuf)> {
    let Some(mut case) = case_value(text, name) else {
        return Vec::new();
    };
    for (k, v) in set.iter().filter_map(|e| e.split_once('=')) {
        if !k.trim().starts_with("dynamic_mesh") {
            continue;
        }
        let mut at = &mut case;
        for part in k.trim().split('.') {
            if !at.is_object() {
                *at = Value::Object(Default::default());
            }
            at = &mut at[part];
        }
        *at = set_value(v);
    }
    let moving = &case["dynamic_mesh"];
    let Some(meshes) = moving["meshes"].as_object().filter(|_| moving["enabled"] == true) else {
        return Vec::new();
    };
    let of = |(n, m): (&String, &Value)| {
        let file = m["file"].as_str().filter(|f| !f.trim().is_empty())?;
        // `join` keeps an absolute file as it is
        Some((n.clone(), case_dir.join(file)))
    };
    meshes.iter().filter_map(of).collect()
}

/// Whether the run `rec` of this case read the meshes that a run of it would read now (ADR 1673 amendment 4). A case without
/// later meshes is not judged by its mesh, as before; with them, a file that cannot be hashed is never the same.
pub fn same_meshes(rec: &rcfd_project::RunRecord, text: &[u8], name: &Path, case_dir: &Path, set: &[String]) -> bool {
    let was = &rec.settings[LATER_MESHES];
    let now = later_meshes(text, name, case_dir, set);
    if now.is_empty() {
        return was.is_null();
    }
    let same = |path: &Path, was: Option<&str>| was.is_some() && mesh_hash(path).as_deref() == was;
    was.as_object().is_some_and(|w| w.len() == now.len())
        && now.iter().all(|(n, p)| same(p, was[n.as_str()]["hash"].as_str()))
        && case_mesh(text, name, case_dir, set).map_or(true, |m| same(&m, rec.mesh_hash.as_deref()))
}

/// ADR 0840 D1: whether case text `text` (file name `name`, for its format) is a solid case file: read as
/// [`case_value`] reads it, it has a top-level table of materials, which the solid schemas have and the flow schema has
/// not (so `rcfd run` refuses every such text as an unknown setting). A table of materials is a key that is `materials`
/// or ends in `_materials` (ADR 1559 D2): the schemas are in `rcfd-api`, on which this crate does not depend, and
/// `solid_case_recognition_f1102.rs` holds the rule against them.
pub fn solid_case(text: &[u8], name: &Path) -> bool {
    case_value(text, name).is_some_and(|v| {
        v.as_object()
            .is_some_and(|o| o.keys().any(|k| k == "materials" || k.ends_with("_materials")))
    })
}

/// The program of the solid runs of ADR 0840 D2: `rcfd-solid-run` next to the current executable (as `rcfd` is).
pub const SOLID_DRIVER: &str = "rcfd-solid-run";

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR 0840 R1: the 9 solid case files of the repository are solid; the 13 case files of example-projects are not.
    #[test]
    fn r1_f990_solid_case_files_are_told_from_flow_cases() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut solid = 0;
        for e in std::fs::read_dir(repo.join("crates/rcfd-api/tests/solid_cases"))
            .unwrap()
            .flatten()
        {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "toml") {
                assert!(solid_case(&std::fs::read(&p).unwrap(), &p), "{} is solid", p.display());
                solid += 1;
            }
        }
        let mut flow = 0;
        for proj in std::fs::read_dir(repo.join("example-projects")).unwrap().flatten() {
            let Ok(cases) = std::fs::read_dir(proj.path().join("cases")) else {
                continue;
            };
            for e in cases.flatten() {
                let p = e.path();
                assert!(
                    !solid_case(&std::fs::read(&p).unwrap(), &p),
                    "{} is not solid",
                    p.display()
                );
                flow += 1;
            }
        }
        println!("R1: {solid} solid, {flow} flow");
        assert_eq!((solid, flow), (9, 13), "R1 counts");
    }

    #[test]
    fn only_a_file_mesh_names_one_and_set_entries_apply() {
        let d = Path::new("/p/cases");
        let gen = b"[mesh]\nnx = 4\n";
        assert_eq!(case_mesh(gen, Path::new("a.toml"), d, &[]), None);
        let file = b"[mesh]\nsource = \"file\"\nfile = \"../meshes/a.msh\"\n";
        assert_eq!(
            case_mesh(file, Path::new("a.toml"), d, &[]),
            Some(d.join("../meshes/a.msh"))
        );
        assert_eq!(
            case_mesh(file, Path::new("a.toml"), d, &["mesh.file=\"b.msh\"".into()]),
            Some(d.join("b.msh"))
        );
        assert_eq!(
            case_mesh(
                gen,
                Path::new("a.toml"),
                d,
                &["mesh.source=file".into(), "mesh.file=c.msh".into()]
            ),
            Some(d.join("c.msh"))
        );
        let json = br#"{"mesh": {"source": "file", "file": "m"}}"#;
        assert_eq!(case_mesh(json, Path::new("a.json"), d, &[]), Some(d.join("m")));
        assert_eq!(case_mesh(b"not a case [", Path::new("a.toml"), d, &[]), None);
    }
}
