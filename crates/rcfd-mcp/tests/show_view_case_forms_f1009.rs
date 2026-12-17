//! ADR 1147 (F-1009, F-1161): show_view's description and the show_view section of `docs/mcp-tools.md` name the forms
//! `plot {case}` and `field {case, field}` of ADR 0859 with their keys (c1, c2); the section says the exported page draws
//! the picture kinds (c3, ADR 1070) and so do the comments of `quiet-f995.spec.ts` (c4); n1 the negative controls.

mod common;

use common::{project, Mcp};
use serde_json::{json, Value};

const DOCS: &str = include_str!("../../../docs/mcp-tools.md");
const SPEC: &str = include_str!("../../../apps/studio-web/tests/e2e/quiet-f995.spec.ts");

/// ADR 1147 D1: the description's two phrases.
const DESC: [&str; 2] = [
    "plot {case} (the residuals of the case's newest run)",
    "field {case, field: a field the case stores, no snapshot} (the latest snapshot of the case's newest run)",
];
/// ADR 1147 D2: the section's two forms with their keys (whitespace made single spaces).
const SEC: [&str; 2] = [
    "`plot` {`case`: a `.toml` or `.json` file under `cases/`, in place of `run`}",
    "`field` {`case`, `field`: a field the case stores, in place of `run`, with no `snapshot`}",
];
/// ADR 1147 D2: F-1161's sentence, and the words it replaces.
const DRAWS: &str = "the page `export_view` writes draws both ([ADR 1070](adr/1070-f1006-registration-adr-1040-on-the-current-base.md), F-1006).";
const REFUSES: &str = "`export_view` refuses both";

fn section(text: &str) -> String {
    let s = text.find("The view specification of").expect("start");
    let e = text.find("Which Studios have the project open").expect("end");
    text[s..e].split_whitespace().collect::<Vec<_>>().join(" ")
}

fn missing<'a>(text: &str, phrases: &[&'a str]) -> Vec<&'a str> {
    phrases.iter().copied().filter(|p| !text.contains(p)).collect()
}

fn says_draws(sec: &str) -> bool {
    sec.contains(DRAWS) && !sec.contains(REFUSES)
}

fn show_view_description(name: &str) -> String {
    let dir = project(name);
    let d = dir.to_string_lossy().to_string();
    let mut m = Mcp::start(&["--project", &d]);
    let list = m.request("tools/list", json!({}));
    let tools: &Vec<Value> = list["result"]["tools"].as_array().unwrap();
    let e = tools
        .iter()
        .find(|t| t["name"] == "show_view")
        .expect("show_view listed");
    e["description"].as_str().unwrap().to_string()
}

#[test]
fn c1_description_names_plot_and_field_of_a_case() {
    let miss = missing(&show_view_description("f1009c1"), &DESC);
    eprintln!("c1: {} of {} missing {miss:?}", miss.len(), DESC.len());
    assert!(miss.is_empty());
}

#[test]
fn c2_section_names_them_with_their_keys() {
    let miss = missing(&section(DOCS), &SEC);
    eprintln!("c2: {} of {} missing {miss:?}", miss.len(), SEC.len());
    assert!(miss.is_empty());
}

#[test]
fn c3_section_says_the_page_draws_the_pictures() {
    assert!(says_draws(&section(DOCS)));
}

#[test]
fn c4_quiet_spec_comments_say_the_page_draws_them() {
    let counts = [
        SPEC.matches("ADR 1070").count(),
        SPEC.matches("shown in the Studio only").count(),
        SPEC.matches("export_view refuses them").count(),
    ];
    eprintln!("c4: {counts:?}");
    assert_eq!(counts, [3, 0, 0]);
}

#[test]
fn n1_negative_controls() {
    let desc = show_view_description("f1009n1");
    let cut = DESC.iter().fold(desc, |d, p| d.replacen(&format!(" or {p}"), "", 1));
    assert_eq!(missing(&cut, &DESC), DESC.to_vec());
    let sec = section(DOCS);
    let cut = SEC.iter().fold(sec.clone(), |s, p| s.replacen(p, "", 1));
    assert_eq!(missing(&cut, &SEC), SEC.to_vec());
    let old = sec.replacen(DRAWS, "`export_view` refuses both (1003 at `panels[i].kind`).", 1);
    assert!(!says_draws(&old));
}
