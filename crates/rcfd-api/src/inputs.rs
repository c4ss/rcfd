//! The files a case reads (ADR 0739 P4): what a run on another machine must carry with it, and what
//! `rcfd check <case> --inputs` lists.
//!
//! The rule follows the readers of the engine: `mesh.file` when `mesh.source = "file"` (a mesh file or an OpenFOAM
//! folder), `chemistry.mechanism` and `chemistry.thermo`, the `file` of every `tables.<name>`, the `file` of every
//! `udf.<name>` (WebAssembly modules), and `restart.from` with `restart.source_case` when the case asks for a restart. Then
//! the solid case of every `motions.<name>.inertia_from` with its mesh file and the files of its superelements (F-1274, ADR 1317
//! D7), each file once.
//! Each is resolved as its reader resolves it: an absolute path as it is, a relative one against the case's
//! `base_dir`. A key that is empty is not an input. Only such
//! a solid case is read here, and not when it lies outside the sandbox.

use crate::case::Case;
use crate::solid_case::SolidCase;
use std::path::{Component, Path, PathBuf};

/// One file (or folder) a case reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseInput {
    /// The case key that names it (`mesh.file`, `tables.t1.file`, ...).
    pub key: String,
    /// The value as the case writes it.
    pub file: String,
    /// Where the engine reads it.
    pub path: PathBuf,
}

fn s(case: &Case, key: &str) -> String {
    case.tree
        .get(key)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_default()
}

/// Why `input` of `case` is refused under the sandbox of the case; `None` without one and for a file inside (F-1264, ADR 1310).
pub fn refusal(case: &Case, input: &CaseInput) -> Option<String> {
    match input.key.as_str() {
        "mesh.file" => crate::restart::mesh_error(case),
        "restart.source_case" => crate::restart::source_case_errors(case).pop().map(|d| d.message),
        _ => crate::case::refused_file(case, &input.file, "file"),
    }
}

/// `p` with each `..` taken back by name: two names of one place are equal, two links to one file are not, for a site needs
/// the file at both.
fn plain(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::ParentDir if matches!(out.components().next_back(), Some(Component::Normal(_))) => {
                out.pop();
            }
            Component::CurDir => {}
            c => out.push(c),
        }
    }
    out
}

/// Every file `case` reads, in a fixed order (mesh, chemistry, tables, user functions, restart).
pub fn case_inputs(case: &Case) -> Vec<CaseInput> {
    let mut keys: Vec<String> = Vec::new();
    if s(case, "mesh.source") == "file" {
        keys.push("mesh.file".into());
    }
    keys.push("chemistry.mechanism".into());
    keys.push("chemistry.thermo".into());
    for n in case.tree.names("tables").unwrap_or_default() {
        keys.push(format!("tables.{n}.file"));
    }
    for n in case.tree.names("udf").unwrap_or_default() {
        keys.push(format!("udf.{n}.file"));
    }
    if crate::restart::requested(case) {
        keys.push("restart.from".into());
        keys.push("restart.source_case".into());
    }
    let input = |key: String, file: String| {
        let path = if Path::new(&file).is_absolute() {
            PathBuf::from(&file)
        } else {
            case.base_dir.join(&file)
        };
        CaseInput { key, file, path }
    };
    let mut out: Vec<CaseInput> = keys
        .into_iter()
        .map(|key| (s(case, &key), key))
        .filter(|(file, _)| !file.is_empty())
        .map(|(file, key)| input(key, file))
        .collect();
    let mut add = |i: CaseInput| {
        let new = !out.iter().any(|o| plain(&o.path) == plain(&i.path));
        if new {
            out.push(i);
        }
        new
    };
    for n in case.tree.names("motions").unwrap_or_default() {
        let key = format!("motions.{n}.inertia_from.solid_case");
        let file = s(case, &key);
        if file.is_empty() {
            continue;
        }
        let solid = input(key.clone(), file.clone());
        let path = solid.path.clone();
        if !add(solid) || crate::case::refused_file(case, &file, "file").is_some() {
            continue;
        }
        // a solid case that cannot be read is refused by the run
        let Ok(solid) = SolidCase::load(&path) else { continue };
        // as the flow case would write them: a site puts them where the solid case looks
        let folder = file.rfind(['/', '\\']).map_or("", |i| &file[..=i]);
        for (k, f) in crate::inertia_from::files_read(&solid) {
            let given = if Path::new(&f).is_absolute() {
                f
            } else {
                format!("{folder}{f}")
            };
            add(input(format!("{key}:{k}"), given));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "title = \"t\"\n[mesh]\ngenerator = \"cavity_2d\"\nnx = 4\nny = 4\n[physics]\nnu = 0.01\n\
        [boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\nvelocity = \"fixed\"\n";

    #[test]
    fn a_generator_case_reads_nothing_and_each_file_key_is_listed() {
        let dir = Path::new("base");
        let c = Case::parse_toml_in(BASE, dir).unwrap();
        assert!(case_inputs(&c).is_empty());
        let mut c = c;
        c.set("mesh.source", serde_json::json!("file")).unwrap();
        c.set("mesh.file", serde_json::json!("../m/a.msh")).unwrap();
        c.set("tables.t1.file", serde_json::json!("t.csv")).unwrap();
        c.set("tables.t1.inputs", serde_json::json!(["y"])).unwrap();
        c.set("udf.f.file", serde_json::json!("f.wasm")).unwrap();
        let got: Vec<(String, String, PathBuf)> =
            case_inputs(&c).into_iter().map(|i| (i.key, i.file, i.path)).collect();
        assert_eq!(
            got,
            vec![
                ("mesh.file".into(), "../m/a.msh".into(), dir.join("../m/a.msh")),
                ("tables.t1.file".into(), "t.csv".into(), dir.join("t.csv")),
                ("udf.f.file".into(), "f.wasm".into(), dir.join("f.wasm")),
            ]
        );
    }
}
