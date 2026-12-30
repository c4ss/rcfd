//! ADR 1688 (F-1603), C2: every text setting of the flow schema that speaks of a file, folder, directory or path is in
//! `rcfd_runner::files::FILE_KEYS`, or here with the reason why it names none.

use rcfd_runner::files::FILE_KEYS;
use serde_json::Value;

const NO_FILE: [(&str, &str); 4] = [
    ("boundaries.*.profile", "the name of a table"),
    ("mesh.sliding.interface", "the name of an interface pair"),
    ("study.parameters.*.path", "the name of a setting"),
    ("tables.*.data", "the text of a table itself"),
];
const WORDS: [&str; 6] = ["file", "files", "folder", "directory", "path", "paths"];

fn walk(node: &Value, key: &str, out: &mut Vec<String>) {
    let join = |k: &str| {
        if key.is_empty() {
            k.to_string()
        } else {
            format!("{key}.{k}")
        }
    };
    if node["type"] == "string" && node.get("enum").is_none() {
        let text = format!("{key} {}", node["description"].as_str().unwrap_or_default()).to_lowercase();
        if text
            .split(|c: char| !c.is_ascii_alphanumeric())
            .any(|w| WORDS.contains(&w))
        {
            out.push(key.to_string());
        }
    }
    for (k, n) in node["properties"].as_object().into_iter().flatten() {
        walk(n, &join(k), out);
    }
    for (k, name) in [("additionalProperties", "*"), ("items", "#")] {
        if node[k].is_object() {
            walk(&node[k], &join(name), out);
        }
    }
}

#[test]
fn c2_every_setting_that_names_a_file_is_in_the_table() {
    let mut keys = Vec::new();
    walk(&rcfd_api::schema::case_schema().to_json_schema(), "", &mut keys);
    let missing: Vec<&String> = keys
        .iter()
        .filter(|k| !FILE_KEYS.contains(&k.as_str()) && NO_FILE.iter().all(|(n, _)| n != k))
        .collect();
    let stale: Vec<&str> = FILE_KEYS
        .into_iter()
        .chain(NO_FILE.iter().map(|(n, _)| *n))
        .filter(|k| !keys.iter().any(|x| x == k))
        .collect();
    println!(
        "C2: {} settings; missing {missing:?}; not in the schema {stale:?}",
        keys.len()
    );
    assert!(missing.is_empty() && stale.is_empty(), "C2");
}
