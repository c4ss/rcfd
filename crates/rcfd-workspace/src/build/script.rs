//! F-1572 (ADR 1758): a Gmsh script (`.geo`) as the file of the family `surface`. Its mesh is taken as Gmsh makes it, with
//! the numbers of the script that the call gives.
//!
//! A Gmsh script can start any program, so one runs only from the folders of [`FOLDERS_VAR`], which is a setting of the
//! user's environment. Nothing of a call or of the project may ever set or widen that list.

use super::surface::{at, native_bytes, quality, SurfaceBuild, NAME};
use super::{cad, Built, Refusal, RCFD_VERSION};
use crate::{RpcError, Workspace};
use rcfd_io::gmsh;
use rcfd_mesh::surface_volume::extent;
use rcfd_project::records::hash_bytes;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// The user's list of folders whose scripts may run, written like `PATH`.
const FOLDERS_VAR: &str = "RCFD_GMSH_SCRIPTS";
/// The largest script, bytes.
const MAX_SCRIPT: u64 = 16 << 20;
/// The words that bring in another file (ADR 1758 D5).
const OTHER_FILES: [&str; 3] = ["Include", "Merge", "ShapeFromFile"];

/// Whether `file` has the ending of a script.
pub(super) fn is_script(file: &str) -> bool {
    rcfd_api::built::is_script(file)
}

/// The real place of the script at `path`, if the user allows the scripts of a folder that it lies in.
fn allowed(path: &Path) -> Result<PathBuf, String> {
    let how = format!(
        "a Gmsh script can start any program, so it runs only from a folder that you trust: set {FOLDERS_VAR} in the \
         environment of rcfd to the absolute path of that folder (several as in PATH) and start rcfd again; no tool \
         and no file of a project can set it"
    );
    let list = std::env::var_os(FOLDERS_VAR).filter(|v| !v.is_empty());
    let list = list.ok_or_else(|| format!("no Gmsh script is allowed to run; {how}"))?;
    // the real places, so that neither a link nor `..` leads out of a folder
    let real = path.canonicalize().map_err(|e| e.to_string())?;
    let inside = std::env::split_paths(&list)
        .filter(|d| d.is_absolute())
        .filter_map(|d| d.canonicalize().ok())
        .any(|d| d.is_dir() && real.starts_with(&d));
    match inside {
        true => Ok(real),
        false => Err(format!("it lies in no folder of {FOLDERS_VAR}; {how}")),
    }
}

/// `text` with comments and strings blanked; the lines stay.
fn code(text: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let mut until: Option<&[char]> = None;
    while i < c.len() {
        let here = |w: &[char]| c[i..].starts_with(w);
        match until {
            Some(end) => {
                if here(end) {
                    until = None;
                    i += end.len() - 1;
                }
                out.push(if c[i] == '\n' { '\n' } else { ' ' });
            }
            None => {
                until = match c[i] {
                    '"' => Some(&['"']),
                    '/' if here(&['/', '/']) => Some(&['\n']),
                    '/' if here(&['/', '*']) => Some(&['*', '/']),
                    _ => None,
                };
                if until == Some(&['*', '/']) {
                    out.push(' ');
                    i += 1;
                }
                out.push(if until.is_some() { ' ' } else { c[i] });
            }
        }
        i += 1;
    }
    out
}

fn is_name(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Where the word `w` stands in `code`.
fn word(code: &str, w: &str) -> Vec<usize> {
    let part = |c: char| c.is_ascii_alphanumeric() || c == '_';
    code.match_indices(w)
        .map(|(i, _)| i)
        .filter(|&i| !code[..i].ends_with(part) && !code[i + w.len()..].starts_with(part))
        .collect()
}

/// The names that the `DefineConstant` lists of `code` define.
fn numbers(code: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for i in word(code, "DefineConstant") {
        let Some(list) = code[i..].split_once('[').map(|(_, l)| l) else {
            continue;
        };
        let (mut depth, mut item) = (0, String::new());
        for c in list.chars() {
            match c {
                ']' if depth == 0 => break,
                ',' if depth == 0 => out.push(std::mem::take(&mut item)),
                _ => {
                    depth += i32::from("[{(".contains(c)) - i32::from("]})".contains(c));
                    item.push(c);
                }
            }
        }
        out.push(item);
    }
    let name = |item: String| item.split('=').next().unwrap_or_default().trim().to_string();
    out.into_iter().map(name).filter(|n| is_name(n)).collect()
}

/// The numbers of the call that the script takes, or what is wrong with them and with the script.
fn given(params: &Map<String, Value>, text: &str) -> Result<Vec<(String, f64)>, Vec<Refusal>> {
    let code = code(text);
    let mut bad: Vec<Refusal> = Vec::new();
    for w in OTHER_FILES {
        for i in word(&code, w) {
            let line = 1 + code[..i].matches('\n').count();
            let m = format!("line {line}: {w} brings in another file; write the shape in one script");
            bad.push((at("file"), m));
        }
    }
    let known = numbers(&code);
    let mut out = Vec::new();
    for (k, v) in params.iter().filter(|(k, _)| !matches!(k.as_str(), "file" | "unit")) {
        match v.as_f64().filter(|x| x.is_finite()) {
            _ if !known.contains(k) => {
                let list = match known.is_empty() {
                    true => "it has none".to_string(),
                    false => format!("it has {}", known.join(", ")),
                };
                let m = format!("the script has no number '{k}' in a DefineConstant[ {k} = ... ]; {list}");
                bad.push((at(k), m));
            }
            Some(x) => out.push((k.clone(), x)),
            None => bad.push((at(k), format!("{k}: a number of the script, not {v}"))),
        }
    }
    match bad.is_empty() {
        true => Ok(out),
        false => Err(bad),
    }
}

fn arguments(numbers: &[(String, f64)]) -> Vec<String> {
    let mut a: Vec<String> = ["in.geo", "-3", "-format", "msh41", "-v", "2", "-nt", "1"]
        .map(String::from)
        .into();
    for (name, x) in numbers {
        a.extend(["-setnumber".to_string(), name.clone(), x.to_string()]);
    }
    a.extend(["-o", "out.msh"].map(String::from));
    a
}

/// Build the mesh of the script `params.file`.
pub(super) fn build(ws: &Workspace, what: &str, params: &Map<String, Value>) -> Result<SurfaceBuild, RpcError> {
    let refused = |l: Vec<Refusal>| super::refused("refused", l);
    let file = params["file"].as_str().unwrap_or_default();
    let no = |m: String| refused(vec![(at("file"), format!("{file}: {m}"))]);
    let path = ws.project.resolve(file).map_err(|e| no(e.to_string()))?;
    let path = allowed(&path).map_err(no)?;
    let len = std::fs::metadata(&path).map_err(|e| no(e.to_string()))?.len();
    if len > MAX_SCRIPT {
        return Err(no(format!("{len} bytes; a script has at most {MAX_SCRIPT}")));
    }
    let bytes = std::fs::read(&path).map_err(|e| no(e.to_string()))?;
    let text = std::str::from_utf8(&bytes).map_err(|e| no(format!("not UTF-8 text ({e})")))?;
    let unit = params.get("unit").and_then(Value::as_str).unwrap_or_default();
    let factor = rcfd_io::common::length_factor(unit).map_err(|e| {
        let m = format!("unit is required: the length unit of the script (m, mm, cm, in, ft); {e}");
        refused(vec![(at("unit"), m)])
    })?;
    let numbers = given(params, text).map_err(refused)?;
    let gmsh = cad::program_for(ws.project.root(), "a Gmsh script is run", "").map_err(no)?;
    let limit = cad::time_limit().map_err(no)?;
    let made = cad::start(
        (&gmsh, limit),
        ("in.geo", &bytes),
        &arguments(&numbers),
        ("out.msh", "mesh"),
    )
    .map_err(no)?;
    let (mesh, report) = gmsh::read_bytes_with_report(&made.bytes)
        .map_err(|e| no(made.failed(&format!("wrote no usable mesh of volume cells ({e})"))))?;
    let unnamed: Vec<&str> = mesh
        .patches()
        .iter()
        .filter(|p| p.size > 0 && (p.name == "defaultFaces" || p.name.starts_with("entity_2_")))
        .map(|p| p.name.as_str())
        .collect();
    if !unnamed.is_empty() {
        return Err(no(format!(
            "surfaces without a name ({}); name every outer surface with Physical Surface(\"...\")",
            unnamed.join(", ")
        )));
    }
    let mesh = match factor == 1.0 {
        true => mesh,
        false => rcfd_mesh::gen::warp(&mesh, |p| p.map(|x| x * factor)).map_err(|e| no(e.to_string()))?,
    };
    ws.within_limit(what, Some(mesh.n_cells() as u64))?;
    let quality = quality(&mesh).map_err(refused)?;
    let mut recorded = Map::new();
    for k in ["file", "unit"] {
        recorded.insert(k.into(), json!({"value": params[k], "default": false}));
    }
    for (k, x) in &numbers {
        recorded.insert(k.clone(), json!({"value": x, "default": false}));
    }
    let sources = json!([{"path": file, "hash": hash_bytes(&bytes)}]);
    let converter = json!({"program": "gmsh", "version": made.version});
    let recipe = json!({
        "form": 1,
        "steps": [{
            "kind": "build", "family": NAME, "params": recorded, "sources": sources, "converter": converter,
            "rcfd_version": RCFD_VERSION,
        }],
    });
    let bytes = native_bytes(&mesh, &recipe).map_err(refused)?;
    let (lo, hi) = extent(mesh.points());
    Ok(SurfaceBuild {
        surface: json!({
            "sources": sources, "unit": unit, "converter": converter, "bounds": {"min": lo, "max": hi},
            "notes": report.notes,
        }),
        quality,
        built: Built {
            mesh,
            params: recorded,
            recipe,
            bytes,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "// Include \"no.geo\";\n/* Merge\n */ DefineConstant[ a = {1, Name \"shape, ] a\", Min 0},\n  \
                        b = 2 ];\nc = 3; Printf(\"Merge\");\nDefineConstant[ d_1 = 4 ];\n";

    #[test]
    fn b2_the_numbers_of_a_script() {
        assert_eq!(numbers(&code(TEXT)), ["a", "b", "d_1"]);
        assert_eq!(code(TEXT).lines().count(), TEXT.lines().count());
        let ask = |v: Value| given(v.as_object().unwrap(), TEXT);
        assert_eq!(
            ask(json!({"file": "x", "unit": "m", "b": 5})),
            Ok(vec![("b".into(), 5.0)])
        );
        for bad in [
            json!({"c": 1}),
            json!({"nobody": 1}),
            json!({"a": "1"}),
            json!({"size": 1}),
        ] {
            assert!(ask(bad.clone()).is_err(), "{bad}");
        }
    }

    #[test]
    fn b2_another_file_is_named_with_its_line() {
        for w in OTHER_FILES {
            let e = given(&Map::new(), &format!("a = 1;\n\n{w} \"x.geo\";\n")).unwrap_err();
            assert!(e[0].1.contains("line 3") && e[0].1.contains(w), "{e:?}");
        }
        assert_eq!(given(&Map::new(), "Merged = 1; NoInclude = 2;"), Ok(vec![]));
    }
}
