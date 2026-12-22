//! F-1265 (ADR 1310): the tool `solid_run` asks the sandbox for every file the run writes, from the one list
//! `rcfd_api::solid_case::OUTPUT_KEYS`. Checks O1 to O4 of the registration; every row prints its numbers and `met` or
//! `MISSED` before the one assertion of its test.

mod common;

use common::{err_code, ok, rpc_call};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::solid_case::OUTPUT_KEYS;
use rcfd_api::solid_case::{
    intermediate_schema, load_only_schema, mass_properties_schema, nonlinear_schema, schema, shell_sections_schema,
};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn report(id: &str, rows: &[(String, bool)]) {
    for (t, ok) in rows {
        println!("{id}: {t}: {}", if *ok { "met" } else { "MISSED" });
    }
    assert!(rows.iter().all(|r| r.1), "{id}");
}

fn server(root: &Path) -> McpServer {
    let cfg = ServiceConfig {
        root: Some(root.to_path_buf()),
        ..Default::default()
    };
    McpServer::new(Service::new(cfg), Policy::default())
}

/// Every file and folder below `dir`, a file with its bytes.
fn entries(dir: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            let name = p.strip_prefix(dir).unwrap().to_string_lossy().replace('\\', "/");
            if p.is_dir() {
                out.insert(name, None);
                stack.push(p);
            } else {
                out.insert(name, Some(std::fs::read(&p).unwrap()));
            }
        }
    }
    out
}

const BAR: &str = "[mesh]\nelement = \"hex8\"\nlengths = [1.0, 0.1, 0.1]\ndivisions = [6, 1, 1]\n\n\
    [materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.0\ndensity = 7850.0\n\n\
    [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n";
const TIP: &str = "\n[loads.tip]\nkind = \"nodal_force\"\nset = \"xmax\"\nforce = [0.25, 0.0, 0.0]\n";

/// A case whose key `key` names the file `file`; its other output files keep their own names.
fn case(key: &str, file: &str) -> String {
    let file = json!(file);
    let random = |extra: String| {
        format!(
            "{BAR}{TIP}\n[random_vibration]\nmodes = 1\ndamping_ratio = 0.02\nthreads = 1\nspectrum_frequencies = [0.0, 12619.67]\n\
             spectrum_values = [1.0, 1.0]\nset = \"xmax\"\ncomponents = [\"x\"]\n{extra}"
        )
    };
    match key {
        "output.vtu" => format!("{BAR}{TIP}\n[output]\nvtu = {file}\n"),
        "output.report" => format!("{BAR}{TIP}\n[output]\nreport = {file}\n"),
        "reduction.file" => format!("{BAR}{TIP}\n[reduction]\ninterface = \"xmax\"\nmodes = 2\nfile = {file}\n"),
        "rotating.table" => {
            format!("{BAR}\n[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 10.0]\nmodes = 2\ntable = {file}\n")
        }
        "mass_properties.file" => {
            format!("{BAR}{TIP}\n[mass_properties]\nsets = [\"all\"]\nfile = {file}\n")
        }
        "random_vibration.table" => random(format!("table = {file}\n")),
        "random_vibration.stress_table" => random(format!("stress = true\nstress_table = {file}\n")),
        _ => panic!("no case for the output key {key}"),
    }
}

#[test]
fn o1_solid_run_refuses_an_outside_output_before_it_writes() {
    let dir = common::scratch("f1265-o1");
    let root = dir.join("root");
    std::fs::create_dir_all(&root).unwrap();
    let absolute = dir.join("evil.bin").to_string_lossy().replace('\\', "/");
    let mut seeds = Vec::new();
    for key in [
        "mass_properties.file",
        "random_vibration.table",
        "random_vibration.stress_table",
    ] {
        seeds.push((key, "../../evil.bin"));
        seeds.push((key, absolute.as_str()));
    }
    for key in ["output.vtu", "output.report", "reduction.file", "rotating.table"] {
        seeds.push((key, "../../evil.bin"));
    }
    for (i, (key, file)) in seeds.iter().enumerate() {
        std::fs::write(root.join(format!("s{i}.toml")), case(key, file)).unwrap();
    }
    let s = server(&root);
    let before = entries(&dir);
    let mut out = Vec::new();
    for (i, (key, file)) in seeds.iter().enumerate() {
        let args = json!({"path": format!("s{i}.toml"), "out_dir": "out"});
        let r = rpc_call(&s, "solid_run", args)["result"].clone();
        let e = &r["structuredContent"]["error"];
        let text = e["message"].as_str().unwrap_or("no error").to_string();
        out.push((
            format!("O1 {key} = {file:?}: {} {text:?}", e["code"]),
            e["code"] == 1004 && text.contains(key),
        ));
        if e["code"] == 1004 {
            assert_eq!(err_code(&r), 1004);
        }
    }
    let after = entries(&dir);
    out.push((
        format!("O1 {} entries before, {} after", before.len(), after.len()),
        before == after,
    ));
    let _ = std::fs::remove_dir_all(&dir);
    report("O1", &out);
}

/// The paths of the string keys of a JSON schema that are not enumerations; `*` for a name or an index.
fn strings(v: &Value, path: &str, out: &mut BTreeSet<String>) {
    let join = |k: &str| {
        if path.is_empty() {
            k.to_string()
        } else {
            format!("{path}.{k}")
        }
    };
    if v["type"] == "string" && v.get("enum").is_none() {
        out.insert(path.to_string());
    }
    for (k, x) in v["properties"].as_object().into_iter().flatten() {
        strings(x, &join(k), out);
    }
    for k in ["additionalProperties", "items"] {
        if v[k].is_object() {
            strings(&v[k], &join("*"), out);
        }
    }
}

/// The files a solid case reads.
const READ: [&str; 2] = ["mesh.file", "superelements.*.file"];

/// The string keys that name no file: a set, a material, a load, a criterion, a title. A new string key goes here, into
/// `READ` or into `OUTPUT_KEYS`.
const NAMES: [&str; 27] = [
    "constraints.*.set",
    "creep_materials.*.element_set",
    "cyclic.high",
    "cyclic.low",
    "fatigue.alternating_loads.*",
    "fatigue.mean_loads.*",
    "linear_constraints.*.set",
    "load_only.*.element_set",
    "loads.*.set",
    "mass_properties.sets.*",
    "materials.*.element_set",
    "node_sets.*.surface",
    "orthotropic_materials.*.element_set",
    "properties.*.element_set",
    "radiated_sound.set",
    "random_vibration.set",
    "reduction.interface",
    "reduction.load_patterns.*",
    "rigid_sets.*.set",
    "shell_sections.*.criteria.*",
    "shell_sections.*.element_set",
    "shell_sections.*.material",
    "shell_sections.*.plies.*.material",
    "superelements.*.set",
    "supports.*.set",
    "title",
    "viscoelastic_materials.*.element_set",
];

#[test]
fn o2_every_string_key_of_the_schemas_is_known() {
    let mut keys = BTreeSet::new();
    for s in [
        schema(),
        intermediate_schema(),
        nonlinear_schema(),
        load_only_schema(),
        shell_sections_schema(),
    ] {
        strings(&s.to_json_schema(), "", &mut keys);
    }
    let m = mass_properties_schema().to_json_schema();
    let at = if m["properties"].get("mass_properties").is_some() {
        ""
    } else {
        "mass_properties"
    };
    strings(&m, at, &mut keys);
    let mut out = Vec::new();
    let unknown: Vec<&String> = keys
        .iter()
        .filter(|k| !OUTPUT_KEYS.contains(&k.as_str()) && !READ.contains(&k.as_str()))
        .filter(|k| !NAMES.contains(&k.as_str()))
        .collect();
    out.push((
        format!(
            "O2 {} string keys, not an output, an input or a name: {unknown:?}",
            keys.len()
        ),
        unknown.is_empty() && !keys.is_empty(),
    ));
    // read outside the schema (ADR 1278 D4); O3 holds them
    let raw = ["random_vibration.table", "random_vibration.stress_table"];
    let missing: Vec<&&str> = OUTPUT_KEYS
        .iter()
        .chain(&READ)
        .filter(|k| !keys.contains(**k) && !raw.contains(*k))
        .collect();
    out.push((format!("O2 not in a schema: {missing:?}"), missing.is_empty()));
    report("O2", &out);
}

/// The dotted keys quoted in `text`; `{key}` stands for the two tables of `[random_vibration]`.
fn quoted(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for s in text.split('"').skip(1).step_by(2) {
        let word = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_lowercase() || c == '_');
        match s.split_once('.') {
            Some((t, "{key}")) if word(t) => {
                out.extend(["table", "stress_table"].map(|k| format!("{t}.{k}")));
            }
            Some((a, b)) if word(a) && word(b) => {
                out.insert(s.to_string());
            }
            _ => {}
        }
    }
    out
}

#[test]
fn o3_every_write_of_the_solid_case_is_at_a_known_key() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-api/src");
    let mut files = vec![src.join("solid_case.rs")];
    let mut dirs = vec![src.join("solid_case")];
    while let Some(d) = dirs.pop() {
        for p in std::fs::read_dir(d).unwrap().flatten().map(|e| e.path()) {
            if p.is_dir() {
                dirs.push(p);
            } else {
                files.push(p);
            }
        }
    }
    files.sort();
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let mut sites = 0;
    for f in &files {
        let text = std::fs::read_to_string(f).unwrap().replace("\r\n", "\n");
        let lines: Vec<&str> = text.lines().collect();
        for (i, l) in lines.iter().enumerate() {
            let code = l.trim_start();
            let writes = ["fs::write(", ".write(&p", "File::create", "write_file(", "OpenOptions"];
            if code.starts_with("//") || !writes.iter().any(|w| code.contains(w)) {
                continue;
            }
            sites += 1;
            // the statement, else the function above it
            let end = (i..lines.len())
                .find(|&j| lines[j].trim_end().ends_with(';') || lines[j].starts_with('}'))
                .unwrap_or(i);
            let mut keys = quoted(&lines[i..=end].join("\n"));
            if keys.is_empty() {
                let start = (0..=i)
                    .rev()
                    .find(|&j| lines[j].starts_with("fn ") || lines[j].starts_with("pub"))
                    .unwrap_or(0);
                keys = quoted(&lines[start..=end].join("\n"));
            }
            let unknown: Vec<&String> = keys.iter().filter(|k| !OUTPUT_KEYS.contains(&k.as_str())).collect();
            out.push((
                format!(
                    "O3 {}:{}: {keys:?}, not in the list: {unknown:?}",
                    f.file_name().unwrap().to_string_lossy(),
                    i + 1
                ),
                !keys.is_empty() && unknown.is_empty(),
            ));
            seen.extend(keys);
        }
    }
    let unwritten: Vec<&&str> = OUTPUT_KEYS.iter().filter(|k| !seen.contains(**k)).collect();
    out.push((
        format!("O3 {sites} writes; never written: {unwritten:?}"),
        unwritten.is_empty(),
    ));
    report("O3", &out);
}

/// The same run with the file named through `..` and by its plain name (ADR 1310 amendment 2); `spelled` reads the path that a
/// report repeats from the case as the plain one (amendment 3).
fn o4(tag: &str, spelled: bool) {
    let dir: PathBuf = common::scratch(tag);
    let s = server(&dir);
    let mut out = Vec::new();
    for (i, key) in OUTPUT_KEYS.iter().enumerate() {
        // up and down again: inside the root through `..`; the folder is the same for both, as a report may name it
        let made = ["../o/named.bin", "named.bin"].map(|file| {
            let _ = std::fs::remove_dir_all(dir.join("o"));
            std::fs::write(dir.join(format!("c{i}.toml")), case(key, file)).unwrap();
            let args = json!({"path": format!("c{i}.toml"), "out_dir": "o"});
            let r = rpc_call(&s, "solid_run", args)["result"].clone();
            let mut made = entries(&dir.join("o"));
            for bytes in made.values_mut().flatten().filter(|_| spelled) {
                if let Ok(t) = std::str::from_utf8(bytes) {
                    *bytes = t.replace("../o/named.bin", "named.bin").into_bytes();
                }
            }
            (ok(&r)["ok"] == true, made)
        });
        let [(done, through), (plain_done, plain)] = &made;
        let differ: Vec<&String> = through.keys().filter(|k| through.get(*k) != plain.get(*k)).collect();
        out.push((
            format!(
                "O4 {key}: ran {done} and {plain_done}, files {:?} and {:?}, different {differ:?}",
                through.keys().collect::<Vec<_>>(),
                plain.keys().collect::<Vec<_>>()
            ),
            *done && *plain_done && through.contains_key("named.bin") && through == plain,
        ));
    }
    let _ = std::fs::remove_dir_all(&dir);
    report("O4", &out);
}

#[test]
#[ignore = "ADR 1310 amendment 3: faulty comparison, a report repeats the path as the case wrote it; corrected in o4_corrected"]
fn o4_files_inside_the_root_keep_their_bytes() {
    o4("f1265-o4", false);
}

#[test]
fn o4_corrected_files_inside_the_root_keep_their_bytes() {
    o4("f1265-o4c", true);
}
