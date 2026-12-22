//! The analysis set-up file (F-1123, ADR 1079): `cases/<name>.setup.toml` names the meshes of the project's `meshes/` it
//! uses, a flow case and a solid case (either may be absent for the mode that does not need it), `analysis.mode` (`cfd`,
//! `fea` or `coupled`) and the coupling pairs (flow patch, solid surface set, quantities). It has its own schema
//! ([`schema`]); neither case schema changes, and a flow or solid case still reads and runs alone exactly as before.
//!
//! [`check`] refuses, with located diagnostics, a set-up that does not read (SU100), a mesh entry that is not a mesh of
//! `meshes/` (SU110), a case file that cannot be read (SU120), a mode whose case is absent (SU130), a case that does not
//! name a mesh of the set-up (SU140) and a region name missing from that mesh (SU150: the pairs, and the case's own
//! references as `validate_case` finds them). The region checks do not read the mode, so the same region names serve the
//! three modes (ADR 1079 D5). Nothing runs and nothing is written: the only files read are the set-up's cases and meshes.
//!
//! F-1078 (ADR 1329): in mode `coupled` the surfaces of the pairs are compared: CP005 a wet surface without a wall, CP006
//! two length units, CP007 two axes, CP101 a wall in no pair and CP102 surfaces that do not face each other
//! ([`crate::validate_case`]'s `interface_checks`).

use crate::case::{collect_errors, locate_line, Diagnostic};
use crate::solid_case::SolidCase;
use crate::validate_case;
use crate::validate_case::interface_checks::{self, FlowSide};
use crate::validate_case::participation_checks::{ExcludedFlow, Solid};
use rcfd_core::settings::Schema;
use serde_json::{json, Value};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Component, Path};

/// The ending of a set-up file's name.
pub const SUFFIX: &str = ".setup.toml";
/// The analysis modes.
pub const MODES: [&str; 3] = ["cfd", "fea", "coupled"];
/// The quantities a coupling pair may name (ADR 1079 D1).
pub const QUANTITIES: [&str; 4] = ["force", "displacement", "temperature", "heat_flux"];
/// The most valid names a diagnostic lists (`valid_total` gives the count), as `validate_case`.
const MAX_VALID: usize = 50;

/// The schema of a set-up file (ADR 1079 D1).
pub fn schema() -> Schema {
    let case = |what: &str| {
        Schema::object()
            .optional()
            .doc(&format!("The {what} case of the set-up"))
            .field(
                "case",
                Schema::string("").doc(&format!(
                    "The {what} case file, relative to the set-up's folder; empty = none"
                )),
            )
    };
    let pair = Schema::object()
        .doc("A coupling pair: a patch of the flow case's mesh, a surface set of the solid case's mesh and what they exchange")
        .field("flow_patch", Schema::string("").doc("A patch of the flow case's mesh"))
        .field("solid_set", Schema::string("").doc("A surface set of the solid case's mesh"))
        .field(
            "quantities",
            Schema::list(Schema::enumeration("force", &QUANTITIES))
                .doc("What the pair exchanges: one or more of force, displacement, temperature, heat_flux"),
        );
    Schema::object()
        .doc("An analysis set-up (F-1123, ADR 1079): the meshes, the flow and solid cases, the mode and the coupling pairs")
        .field(
            "meshes",
            Schema::list(Schema::string("")).doc("The meshes the set-up uses: names of files or folders directly under meshes/"),
        )
        .field(
            "analysis",
            Schema::object().doc("The analysis").field(
                "mode",
                Schema::enumeration("cfd", &MODES).doc("cfd (the flow case), fea (the solid case) or coupled (both and the pairs); required"),
            ),
        )
        .field("flow", case("flow"))
        .field("solid", case("solid"))
        .field(
            "coupling",
            Schema::object()
                .optional()
                .doc("The coupling of a coupled analysis")
                .field("pairs", Schema::named(pair).doc("The coupling pairs, by name; one or more for coupled")),
        )
}

/// A coupling pair.
#[derive(Debug, Clone, PartialEq)]
pub struct Pair {
    /// The pair's name.
    pub name: String,
    /// A patch of the flow case's mesh.
    pub flow_patch: String,
    /// A surface set of the solid case's mesh.
    pub solid_set: String,
    /// What the pair exchanges.
    pub quantities: Vec<String>,
}

/// A set-up as read.
#[derive(Debug, Clone, PartialEq)]
pub struct Setup {
    /// The mesh entries, as written.
    pub meshes: Vec<String>,
    /// `cfd`, `fea` or `coupled`.
    pub mode: String,
    /// The flow case file (relative to the set-up's folder), if any.
    pub flow_case: Option<String>,
    /// The solid case file, if any.
    pub solid_case: Option<String>,
    /// The pairs, in name order.
    pub pairs: Vec<Pair>,
}

fn d(path: &str, line: Option<usize>, message: String) -> Diagnostic {
    Diagnostic {
        path: path.into(),
        line,
        message,
    }
}

fn str_at<'v>(v: &'v Value, path: &str) -> Option<&'v str> {
    let mut cur = v;
    for seg in path.split('.') {
        cur = cur.get(seg)?;
    }
    cur.as_str()
}

/// Read a set-up (ADR 1079 D2): the TOML parsed (an error with its line), checked against [`schema`], `analysis.mode`
/// required.
pub fn read(text: &str) -> Result<Setup, Vec<Diagnostic>> {
    let raw: Value = toml::from_str(text).map_err(|e| {
        let line = e
            .span()
            .map(|s| text[..s.start.min(text.len())].matches('\n').count() + 1);
        vec![d("", line, e.message().to_string())]
    })?;
    let mut errs = Vec::new();
    collect_errors(&schema(), &raw, "", &mut errs);
    if str_at(&raw, "analysis.mode").is_none() && !errs.iter().any(|e| e.path == "analysis.mode") {
        errs.push(d(
            "analysis.mode",
            None,
            "analysis.mode is required: cfd, fea or coupled".into(),
        ));
    }
    if !errs.is_empty() {
        return Err(errs);
    }
    let case = |key: &str| str_at(&raw, key).filter(|s| !s.is_empty()).map(String::from);
    let mut pairs = Vec::new();
    if let Some(ps) = raw
        .get("coupling")
        .and_then(|c| c.get("pairs"))
        .and_then(Value::as_object)
    {
        for (name, p) in ps {
            pairs.push(Pair {
                name: name.clone(),
                flow_patch: str_at(p, "flow_patch").unwrap_or_default().to_string(),
                solid_set: str_at(p, "solid_set").unwrap_or_default().to_string(),
                quantities: p
                    .get("quantities")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect())
                    .unwrap_or_default(),
            });
        }
    }
    pairs.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Setup {
        meshes: raw
            .get("meshes")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect())
            .unwrap_or_default(),
        mode: str_at(&raw, "analysis.mode").unwrap_or_default().to_string(),
        flow_case: case("flow.case"),
        solid_case: case("solid.case"),
        pairs,
    })
}

/// What [`check`] reads.
pub struct Input<'a> {
    /// The set-up file's text.
    pub text: &'a str,
    /// The set-up file's project-relative path (`cases/<name>.setup.toml`).
    pub file: &'a str,
    /// The project root.
    pub root: &'a Path,
    /// Refuses a file the set-up or one of its cases names (`key`, the file's project-relative path after the lexical
    /// normalisation, which has already refused a path above the root).
    pub confine: &'a dyn Fn(&str, &str) -> Result<(), String>,
}

/// The result of [`check`].
#[derive(Debug, Clone)]
pub struct Report {
    /// The mode, when the set-up reads.
    pub mode: Option<String>,
    /// The diagnostics, in the order of the checks.
    pub diagnostics: Vec<Value>,
    /// One object per case read: `{case, file, mesh, <kind>: [names]}`.
    pub regions: Vec<Value>,
}

impl Report {
    /// No error.
    pub fn ok(&self) -> bool {
        !self.diagnostics.iter().any(|d| d["severity"] == "error")
    }
}

/// The line of `path` in `text`, else of its nearest parent path that has one (ADR 1079 D4).
fn locate(text: &str, path: &str) -> Option<usize> {
    let mut p = path;
    loop {
        if p.is_empty() {
            return None;
        }
        if let Some(l) = locate_line(text, p) {
            return Some(l);
        }
        p = p.rsplit_once('.').map(|(a, _)| a).unwrap_or("");
    }
}

/// A diagnostic object (ADR 1079 D4).
#[allow(clippy::too_many_arguments)]
fn diag(
    code: &str,
    file: &str,
    path: &str,
    line: Option<usize>,
    region: Option<&str>,
    message: String,
    suggestion: &str,
) -> Value {
    let mut v = json!({"code": code, "severity": "error", "check": "setup", "file": file, "path": path,
                       "region": region, "message": message, "suggestion": suggestion});
    if let Some(l) = line {
        v["line"] = json!(l);
    }
    v
}

/// `parts` normalised lexically: `.` dropped, `..` removing one component; `None` above the start, or for a root or
/// prefix component.
fn normal(parts: &[&Path]) -> Option<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for p in parts {
        for c in p.components() {
            match c {
                Component::Normal(s) => out.push(s.to_string_lossy().into_owned()),
                Component::CurDir => {}
                Component::ParentDir => {
                    out.pop()?;
                }
                Component::Prefix(_) | Component::RootDir => return None,
            }
        }
    }
    Some(out)
}

/// One plain name: not empty, not `.` or `..`, no separator.
fn plain(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', ':'])
}

/// The region names of a case's mesh, by kind.
type Names = Vec<(&'static str, Vec<String>)>;

fn names_of<'n>(names: &'n Names, kind: &str) -> &'n [String] {
    names
        .iter()
        .find(|(k, _)| *k == kind)
        .map(|(_, v)| v.as_slice())
        .unwrap_or_default()
}

/// A case of the set-up, as read.
struct Read {
    /// Its project-relative path.
    rel: String,
    /// Its mesh, `meshes/<entry>`.
    mesh: String,
    /// The region names of its mesh.
    names: Names,
    /// What the case excludes (F-1118, ADR 1301 D6).
    excluded: Option<Excluded>,
    /// The flow case and its mesh (F-1078, ADR 1329); `None` for the solid case.
    flow: Option<FlowSide>,
    /// The text of the case file.
    text: String,
}

/// The excluded regions of a case, for the coupling pairs.
enum Excluded {
    Flow(ExcludedFlow),
    Solid(Solid),
}

/// SU120, SU140 and the lifted SU150 of one case (ADR 1079 D3); its region names when its mesh builds.
fn read_case(
    input: &Input,
    setup_dir: &[String],
    key: &str,
    name: &str,
    solid: bool,
    meshes: &[String],
    out: &mut Vec<Value>,
) -> Option<Read> {
    let (text, file) = (input.text, input.file);
    let su120 = |out: &mut Vec<Value>, m: String| {
        out.push(diag(
            "SU120",
            file,
            key,
            locate(text, key),
            None,
            m,
            "name a case file of the project, relative to the set-up's folder, that reads on its own (validate_case)",
        ));
    };
    let parts = setup_dir
        .iter()
        .map(Path::new)
        .chain([Path::new(name)])
        .collect::<Vec<_>>();
    let Some(rel_parts) = normal(&parts).filter(|p| !p.is_empty()) else {
        su120(out, format!("{key} = {name:?} leaves the project folder"));
        return None;
    };
    let rel = rel_parts.join("/");
    if let Err(m) = (input.confine)(key, &rel) {
        su120(out, m);
        return None;
    }
    let path = rel_parts.iter().fold(input.root.to_path_buf(), |p, s| p.join(s));
    let ctext = match std::fs::read(&path).map(String::from_utf8) {
        Ok(Ok(t)) => t,
        Ok(Err(e)) => {
            su120(out, format!("{rel} is not UTF-8 text ({e})"));
            return None;
        }
        Err(e) => {
            su120(out, format!("{rel}: {e}"));
            return None;
        }
    };
    let base = path.parent().unwrap_or(input.root).to_path_buf();
    let base_rel: Vec<String> = rel_parts[..rel_parts.len() - 1].to_vec();
    // a file the case names, as written, confined by the caller's rule after the lexical normalisation
    let confine = |k: &str, f: &str| {
        let parts = base_rel.iter().map(Path::new).chain([Path::new(f)]).collect::<Vec<_>>();
        match normal(&parts) {
            Some(p) if !p.is_empty() => (input.confine)(k, &p.join("/")),
            _ => Err(format!("{k} = {f:?} leaves the project folder")),
        }
    };
    let vinput = validate_case::Input {
        text: &ctext,
        is_json: false,
        solid,
        base_dir: &base,
        root: input.root,
        confine: &confine,
    };
    let report = validate_case::validate(&vinput);
    if let Some(first) = report
        .diagnostics
        .iter()
        .find(|v| v["code"] == "VC100" || v["code"] == "VS100")
    {
        su120(
            out,
            format!(
                "{rel} does not read as a {} case: {}",
                if solid { "solid" } else { "flow" },
                first["message"].as_str().unwrap_or_default()
            ),
        );
        return None;
    }
    // the case's mesh: a file of meshes/ the set-up names (SU140)
    let settings = if solid {
        SolidCase::parse_toml_in(&ctext, &base)
            .ok()
            .map(|c| (c.tree.to_json(), None))
    } else {
        validate_case::read_flow(&ctext, false, &base, Some(input.root))
            .ok()
            .map(|c| (c.tree.to_json(), Some(c)))
    };
    let Some((settings, flow)) = settings else {
        su120(out, format!("{rel} does not read"));
        return None;
    };
    let su140 = |out: &mut Vec<Value>, path: &str, m: String| {
        out.push(diag(
            "SU140",
            &rel,
            path,
            locate(&ctext, path),
            None,
            m,
            "point mesh.file of the case at a mesh the set-up lists in meshes (mesh.source = \"file\")",
        ));
    };
    let listed = meshes.join(", ");
    if str_at(&settings, "mesh.source") != Some("file") {
        su140(
            out,
            "mesh.source",
            format!(
                "the case does not name a mesh of the set-up: mesh.source is {:?}, not \"file\" (the set-up's meshes: {listed})",
                str_at(&settings, "mesh.source").unwrap_or_default()
            ),
        );
        return None;
    }
    let mfile = str_at(&settings, "mesh.file").unwrap_or_default().to_string();
    let mparts = base_rel
        .iter()
        .map(Path::new)
        .chain([Path::new(&mfile)])
        .collect::<Vec<_>>();
    let target = normal(&mparts).map(|p| p.join("/"));
    let entry = meshes
        .iter()
        .find(|m| target.as_deref() == Some(format!("meshes/{m}").as_str()));
    let Some(entry) = entry else {
        su140(
            out,
            "mesh.file",
            format!(
                "the case does not name a mesh of the set-up: mesh.file = {mfile:?} is {}, not one of meshes/{{{listed}}}",
                target.unwrap_or_else(|| "outside the project".into())
            ),
        );
        return None;
    };
    // the case's own region references (VC200, VC220) lifted to SU150
    for v in &report.diagnostics {
        let code = v["code"].as_str().unwrap_or_default();
        if code != "VC200" && code != "VC220" {
            continue;
        }
        let mut s = v.clone();
        s["code"] = json!("SU150");
        s["severity"] = json!("error");
        s["check"] = json!("setup");
        s["case_code"] = json!(code);
        s["file"] = json!(rel);
        if s.get("line").is_none_or(Value::is_null) {
            if let Some(l) = locate(&ctext, v["path"].as_str().unwrap_or_default()) {
                s["line"] = json!(l);
            }
        }
        out.push(s);
    }
    // the region names of the mesh
    let mut excluded = None;
    let mut side = None;
    let names: Result<Names, String> = if solid {
        let parsed = SolidCase::parse_toml_in(&ctext, &base);
        if let Ok(c) = &parsed {
            let of = catch_unwind(AssertUnwindSafe(|| Solid::of(c, &ctext)));
            excluded = of.ok().flatten().map(Excluded::Solid);
        }
        match parsed.map(|c| catch_unwind(AssertUnwindSafe(|| c.set_names()))) {
            Ok(Ok(Ok([nodes, elements, surfaces]))) => Ok(vec![
                ("node_set", nodes),
                ("element_set", elements),
                ("surface_set", surfaces),
            ]),
            Ok(Ok(Err(ds))) | Err(ds) => Err(ds.into_iter().map(|d| d.message).collect::<Vec<_>>().join("; ")),
            Ok(Err(_)) => Err("the solid mesh read panicked".into()),
        }
    } else {
        let case = flow.expect("a flow case");
        excluded = ExcludedFlow::of(&case).map(Excluded::Flow);
        match catch_unwind(AssertUnwindSafe(|| crate::sim::checked_mesh(&case))) {
            Ok(Ok(m)) => {
                let names = vec![
                    ("patch", m.patches().iter().map(|p| p.name.clone()).collect()),
                    ("cell_zone", m.cell_zones().iter().map(|z| z.name.clone()).collect()),
                    ("face_zone", m.face_zones().iter().map(|z| z.name.clone()).collect()),
                ];
                side = Some(FlowSide {
                    case,
                    settings,
                    mesh: m,
                });
                Ok(names)
            }
            Ok(Err(ds)) => Err(ds.into_iter().map(|d| d.message).collect::<Vec<_>>().join("; ")),
            Err(_) => Err("the mesh build panicked".into()),
        }
    };
    match names {
        Ok(names) => Some(Read {
            rel,
            mesh: format!("meshes/{entry}"),
            names,
            excluded,
            flow: side,
            text: ctext,
        }),
        Err(m) => {
            out.push(diag(
                "SU120",
                &rel,
                "mesh.file",
                locate(&ctext, "mesh.file"),
                None,
                format!("the mesh of the case does not build: {m}"),
                "point mesh.file at a mesh of the set-up that builds (inspect_mesh)",
            ));
            None
        }
    }
}

/// SU150 of a pair's name missing from its mesh.
fn pair_ref(out: &mut Vec<Value>, input: &Input, path: &str, name: &str, valid: &[String], kind: &str, side: &str) {
    if valid.iter().any(|n| n == name) {
        return;
    }
    let near = validate_case::nearest(name, valid);
    let listed: Vec<String> = valid.iter().take(MAX_VALID).cloned().collect();
    let mut v = diag(
        "SU150",
        input.file,
        path,
        locate(input.text, path),
        Some(name),
        format!(
            "the {side} case's mesh has no {kind} '{name}' ({kind}s: {}; nearest: {})",
            if listed.is_empty() {
                "none".to_string()
            } else {
                listed.join(", ")
            },
            near.join(", ")
        ),
        &match near.first() {
            Some(n) => format!("did you mean '{n}'? name a {kind} of the {side} case's mesh"),
            None => format!("the {side} case's mesh has no {kind}; give it one"),
        },
    );
    v["valid"] = json!(listed);
    v["valid_total"] = json!(valid.len());
    v["nearest"] = json!(near);
    out.push(v);
}

/// VC261 and VC262 of a coupling pair (F-1118, ADR 1301 D6).
fn pair_participation(out: &mut Vec<Value>, input: &Input, p: &Pair, flow: &Option<Read>, solid: &Option<Read>) {
    let mut report = |code: &str, key: &str, region: &str, message: String| {
        let path = format!("coupling.pairs.{}.{key}", p.name);
        let line = locate(input.text, &path);
        let fix = "name a region that the case keeps, or keep the excluded region in the case";
        let mut v = diag(code, input.file, &path, line, Some(region), message, fix);
        v["check"] = json!("participation");
        out.push(v);
    };
    if let Some(Excluded::Flow(ex)) = flow.as_ref().and_then(|r| r.excluded.as_ref()) {
        if let Some(why) = ex.patch(&p.flow_patch) {
            let m = format!("{why} of the flow case, so the pair has no fluid side");
            report("VC261", "flow_patch", &p.flow_patch, m);
        }
    }
    if let Some(Excluded::Solid(s)) = solid.as_ref().and_then(|r| r.excluded.as_ref()) {
        let set = &p.solid_set;
        let (cut, all) = s.cut_off(set);
        if s.surface_excluded(set) {
            let m = format!("every face of the surface set '{set}' is on an element that mesh.excluded_sets of the solid case takes out, so the pair has no solid side");
            report("VC261", "solid_set", set, m);
        } else if cut > 0 {
            let m = format!("{cut} of the {all} faces of the surface set '{set}' are on a part that only excluded elements (mesh.excluded_sets of the solid case) connected to what holds the model");
            report("VC262", "solid_set", set, m);
        }
    }
}

/// CP005 to CP007, CP101 and CP102 of the coupling pairs (F-1078, ADR 1329), but of a pair that has an error already.
fn pair_surfaces(out: &mut Vec<Value>, input: &Input, pairs: &[Pair], flow: &Option<Read>, solid: &Option<Read>) {
    let (Some(f), Some(s)) = (flow, solid) else { return };
    let (Some(side), Some(Excluded::Solid(part))) = (&f.flow, &s.excluded) else {
        return;
    };
    let refused = |p: &Pair| {
        let at = format!("coupling.pairs.{}.", p.name);
        out.iter()
            .any(|d| d["path"].as_str().is_some_and(|x| x.starts_with(&at)))
    };
    let sound: Vec<&Pair> = pairs.iter().filter(|p| !refused(p)).collect();
    // the import sidecars lie beside the meshes and are asked by their own names
    let may = |r: &Read| {
        (input.confine)(
            "mesh.file",
            &format!("{}{}", r.mesh, crate::rotor_rules::SIDECAR_SUFFIX),
        )
        .is_ok()
    };
    let meshes = [f, s].map(|r| input.root.join(&r.mesh));
    let files = (may(f) && may(s)).then_some([meshes[0].as_path(), meshes[1].as_path()]);
    let found = catch_unwind(AssertUnwindSafe(|| {
        interface_checks::coupled(&sound, side, part, files)
    }));
    for x in found.unwrap_or_default() {
        let (file, text) = if x.in_flow {
            (f.rel.as_str(), f.text.as_str())
        } else {
            (input.file, input.text)
        };
        let mut v = diag(
            x.code,
            file,
            &x.path,
            locate(text, &x.path),
            Some(&x.region),
            x.message,
            x.suggestion,
        );
        v["severity"] = json!(x.severity);
        v["check"] = json!("coupling");
        for (k, y) in x.extra {
            v[k] = y;
        }
        out.push(v);
    }
}

/// Check a set-up (ADR 1079 D3): every diagnostic located (D4), the region checks independent of the mode (D5). Nothing
/// is written and nothing runs.
pub fn check(input: &Input) -> Report {
    let mut out = Vec::new();
    let (text, file) = (input.text, input.file);
    let setup = match read(text) {
        Ok(s) => s,
        Err(ds) => {
            for e in ds {
                let line = e.line.or_else(|| locate(text, &e.path));
                out.push(diag(
                    "SU100",
                    file,
                    &e.path,
                    line,
                    None,
                    e.message,
                    "correct the setting against the set-up schema (meshes, analysis.mode, flow.case, solid.case, coupling.pairs)",
                ));
            }
            return Report {
                mode: None,
                diagnostics: out,
                regions: Vec::new(),
            };
        }
    };
    // SU110: the mesh entries
    let meshes_dir = input.root.join("meshes");
    let mut seen: Vec<&str> = Vec::new();
    for (i, m) in setup.meshes.iter().enumerate() {
        let path = format!("meshes.{i}");
        let why = if !plain(m) {
            Some(format!("{m:?} is not one plain name of a file or folder under meshes/"))
        } else if seen.contains(&m.as_str()) {
            Some(format!("{m:?} is listed twice"))
        } else if !meshes_dir.join(m).exists() {
            Some(format!("meshes/{m} does not exist"))
        } else {
            None
        };
        seen.push(m);
        if let Some(w) = why {
            out.push(diag(
                "SU110",
                file,
                &path,
                locate(text, &path),
                None,
                w,
                "list meshes of the project's meshes/ folder by name (list_meshes)",
            ));
        }
    }
    // SU130: the mode and its cases
    let mode_line = locate(text, "analysis.mode");
    let mut absent = |key: &str, m: String| {
        out.push(diag(
            "SU130",
            file,
            key,
            locate_line(text, key).or(mode_line),
            None,
            m,
            "name the case the mode needs, or choose the mode of the cases given (analysis.mode)",
        ));
    };
    let (need_flow, need_solid) = match setup.mode.as_str() {
        "cfd" => (true, false),
        "fea" => (false, true),
        _ => (true, true),
    };
    if need_flow && setup.flow_case.is_none() {
        absent(
            "flow.case",
            format!("mode {} needs a flow case (flow.case)", setup.mode),
        );
    }
    if need_solid && setup.solid_case.is_none() {
        absent(
            "solid.case",
            format!("mode {} needs a solid case (solid.case)", setup.mode),
        );
    }
    if setup.mode == "coupled" && setup.pairs.is_empty() {
        absent(
            "coupling.pairs",
            "mode coupled needs one or more coupling pairs (coupling.pairs.<name>)".into(),
        );
    }
    // the cases, read in every mode (D5)
    let setup_dir: Vec<String> = {
        let mut p: Vec<String> = file.split('/').map(String::from).collect();
        p.pop();
        p
    };
    let flow = setup
        .flow_case
        .as_ref()
        .and_then(|n| read_case(input, &setup_dir, "flow.case", n, false, &setup.meshes, &mut out));
    let solid = setup
        .solid_case
        .as_ref()
        .and_then(|n| read_case(input, &setup_dir, "solid.case", n, true, &setup.meshes, &mut out));
    for p in &setup.pairs {
        pair_participation(&mut out, input, p, &flow, &solid);
    }
    // SU150: the pairs against the meshes of the cases present
    for p in &setup.pairs {
        if let Some(f) = &flow {
            let path = format!("coupling.pairs.{}.flow_patch", p.name);
            pair_ref(
                &mut out,
                input,
                &path,
                &p.flow_patch,
                names_of(&f.names, "patch"),
                "patch",
                "flow",
            );
        }
        if let Some(s) = &solid {
            let path = format!("coupling.pairs.{}.solid_set", p.name);
            pair_ref(
                &mut out,
                input,
                &path,
                &p.solid_set,
                names_of(&s.names, "surface_set"),
                "surface set",
                "solid",
            );
        }
    }
    if setup.mode == "coupled" {
        pair_surfaces(&mut out, input, &setup.pairs, &flow, &solid);
    }
    let mut regions = Vec::new();
    for (case, r) in [("flow", &flow), ("solid", &solid)] {
        if let Some(r) = r {
            let mut v = json!({"case": case, "file": r.rel, "mesh": r.mesh});
            for (k, names) in &r.names {
                v[*k] = json!(names);
            }
            regions.push(v);
        }
    }
    Report {
        mode: Some(setup.mode),
        diagnostics: out,
        regions,
    }
}
