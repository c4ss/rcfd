//! ADR 0862 (F-1007): the show_view section of `docs/mcp-tools.md` names every panel kind and form that show_view's
//! description in the project-mode tool list names, with their keys. s1 the forms the description names (finding 1),
//! s2 every panel form of the live description in the section, s3 every view form, s4 the keys of the five forms added,
//! u1 the rest of the section as at 343292c8 byte for byte, n1 and n2 the negative controls: the section at 343292c8
//! misses the five forms, and a form added to the description is missed by the section.
//! Amendment 1 of ADR 0862: s2, s4, n1 and n2 missed on the section's line breaks and are kept as ignored
//! `*_known_miss` records; s2_flat, s4_flat, n1_flat and n2_flat are the same tests on the section with its whitespace
//! made single spaces.

mod common;

use common::{project, Mcp};
use rcfd_workspace::view::{KINDS, KINDS_F978, KINDS_F979, KINDS_F984};
use serde_json::{json, Value};

/// `docs/mcp-tools.md`, whose show_view section is checked.
const DOCS: &str = include_str!("../../../docs/mcp-tools.md");
/// The section's first words.
const START: &str = "The view specification of";
/// The words that follow the section.
const END: &str = "Which Studios have the project open";

/// The show_view section at 343292c8, before F-1007.
const OLD: &str = r#"The view specification of `show_view` (`rcfd-view`, version 1; checked by `crates/rcfd-workspace/src/view.rs`) is
`{version: 1, title?, layout?: {columns}, panels}`: `title` 1 to 200 characters, `columns` 1 to 4 (default the smaller of
2 and the number of panels; panels fill the grid row by row), `panels` 1 to 8, each `{kind, title?}` with the keys of its
kind and no other: `case` {`case`: a `.toml` or `.json` file under `cases/`}, `run` {`run`}, `field` {`run`, `field` (stored
in the run's field store), `snapshot`? (an index; default the last)}, `mesh` {`mesh`: an entry of `list_meshes`}, `plot`
{`run`: its residuals}, `monitor` {`run`, `monitor`: a name of its `monitors.<name>` series}, `table` {`runs`: 1 to 10
distinct run ids}. [ADR 0854](adr/0854-f984-registration-derived-pictures-and-a-mesh-picture-as-canvas-panels.md)
(F-984) adds `picture` {`run`, `field`, `snapshot`? (as `field`), `picture`: one of `iso` {`level`: inside the field's
range at the snapshot}, `slice` {`axis` (`x`, `y` or `z`), `at`}, `cut_surface` {`axis`?, `at`? (a cut plane, given
together), `keep`? (`below` or `above`), `vectors`? (a boolean, arrows); a cut or `vectors` true} or
`streamlines` {`axis`?, `seeds`? (1 to 1000)}}, a derived picture of `derive_picture` drawn by the field view, and
`mesh_picture` {`mesh`: an entry of `list_meshes` that reads as a mesh}; the page `export_view` writes draws both
([ADR 1070](adr/1070-f1006-registration-adr-1040-on-the-current-base.md), F-1006).
Each run, case, mesh, field, snapshot and monitor must exist. An error's `key` is the dotted path of
the value (`version`, `layout.columns`, `panels[2].kind`, `panels[1].colour` for a key that is not allowed). The Studio
draws each kind with its existing view: the case's and the mesh's rows of the project home, the run workspace, the field
view, the residual and monitor plots of the time panel, the project home's rows of the runs.

"#;

/// ADR 0862 D1: the text inserted.
const I: &str = r#"[ADR 0807](adr/0807-f979-registration-live-meshes-settings-and-monitors-on-the-canvas.md) (F-979) adds `mesh`
{`case`: a `.toml` or `.json` file under `cases/`, in place of `mesh`} (the mesh of that case), `monitor` {`case`,
`monitor`: a report of the case, `reports.<name>`, in place of `run`} (followed in the case's newest run) and
`setting` {`case`, `setting`: a dotted setting path of the case, as `edit_case` takes it, at most 200 characters}
(its value, which `read_view` gives under `settings`);
[ADR 0826](adr/0826-f978-registration-the-process-view-of-a-case.md) (F-978) adds `process` {`case`} (the case's
steps from its creation to its last result, which `read_view` gives as `process`, at most 1000 steps with
`steps_total` counting all; each step names the view of its state).
[ADR 0817](adr/0817-f977-registration-layouts-chosen-by-the-case-category.md) (F-977) adds a second form,
`{version: 1, run, title?, layout?}` without `panels`: a view of a run that takes the layout of its case's category
(the panels chosen for the category of the run's case); `run` and `panels` together are refused at `panels`.
[ADR 0859](adr/0859-f986-registration-plot-and-field-panels-that-follow-a-cases-newest-run.md) (F-986) adds `plot`
{`case`: a `.toml` or `.json` file under `cases/`, in place of `run`} (the residuals of the case's newest run) and
`field` {`case`, `field`: a field the case stores, in place of `run`, with no `snapshot`} (the latest snapshot of the
case's newest run, followed while it runs); the page `export_view` writes draws each for the case's newest run.
"#;

/// ADR 0862 finding 1: the panel forms of the description, (kind, first key), in order.
const FORMS: [(&str, &str); 15] = [
    ("case", "case"),
    ("run", "run"),
    ("field", "run"),
    ("field", "case"),
    ("mesh", "mesh"),
    ("mesh", "case"),
    ("plot", "run"),
    ("plot", "case"),
    ("monitor", "run"),
    ("monitor", "case"),
    ("table", "runs"),
    ("setting", "case"),
    ("process", "case"),
    ("picture", "run"),
    ("mesh_picture", "mesh"),
];

/// ADR 0862 D2: the five new forms with all their keys.
const NEW: [&str; 5] = [
    "`mesh` {`case`",
    "`monitor` {`case`, `monitor`",
    "`setting` {`case`, `setting`",
    "`process` {`case`}",
    "`{version: 1, run, title?, layout?}`",
];

/// The show_view section of `text`: from `START` to `END`, each found once.
fn section(text: &str) -> &str {
    assert_eq!(text.matches(START).count(), 1, "the section's start once");
    assert_eq!(text.matches(END).count(), 1, "the section's end once");
    let s = text.find(START).unwrap();
    let e = text.find(END).unwrap();
    &text[s..e]
}

/// The text of `text` between `a` and `b` (each found).
fn between<'a>(text: &'a str, a: &str, b: &str) -> &'a str {
    let s = text.find(a).unwrap_or_else(|| panic!("{a:?} not found")) + a.len();
    let e = s + text[s..].find(b).unwrap_or_else(|| panic!("{b:?} not found"));
    &text[s..e]
}

fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The panel forms of a description: every `{` at brace depth 0 of its list of kinds, as (the word before it, the first
/// key after it).
fn panel_forms(desc: &str) -> Vec<(String, String)> {
    let list = between(desc, "by kind: ", ". Checked against the project first");
    let mut out = Vec::new();
    let mut depth = 0usize;
    for (i, c) in list.char_indices() {
        match c {
            '{' => {
                if depth == 0 {
                    let before = list[..i].trim_end();
                    let start = before
                        .char_indices()
                        .rev()
                        .take_while(|(_, c)| is_word(*c))
                        .last()
                        .map_or(before.len(), |(j, _)| j);
                    let kind = before[start..].to_string();
                    let key: String = list[i + 1..].chars().take_while(|c| is_word(*c)).collect();
                    out.push((kind, key));
                }
                depth += 1;
            }
            '}' => depth -= 1,
            _ => {}
        }
    }
    out
}

/// The top-level keys of every brace group at depth 0 of `text` that begins `{version: 1`, each cut at `:`.
fn view_forms(text: &str) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(k) = text[from..].find("{version: 1") {
        let s = from + k;
        let mut depth = 0usize;
        let mut pieces = Vec::new();
        let mut piece = String::new();
        let mut end = text.len();
        for (j, c) in text[s..].char_indices() {
            match c {
                '{' | '[' => {
                    depth += 1;
                    if depth > 1 {
                        piece.push(c);
                    }
                }
                '}' | ']' => {
                    depth -= 1;
                    if depth == 0 {
                        pieces.push(std::mem::take(&mut piece));
                        end = s + j + 1;
                        break;
                    }
                    piece.push(c);
                }
                ',' if depth == 1 => pieces.push(std::mem::take(&mut piece)),
                _ => piece.push(c),
            }
        }
        out.push(
            pieces
                .iter()
                .map(|p| p.split(':').next().unwrap_or("").trim().to_string())
                .collect(),
        );
        from = end;
    }
    out
}

/// The view forms the description names (between `in one of two forms: ` and ` Each panel is`).
fn desc_view_forms(desc: &str) -> Vec<Vec<String>> {
    view_forms(between(desc, "in one of two forms: ", " Each panel is"))
}

/// The view forms a section names, inside code spans.
fn section_view_forms(sec: &str) -> Vec<Vec<String>> {
    sec.split('`')
        .skip(1)
        .step_by(2)
        .filter(|span| span.starts_with("{version: 1"))
        .flat_map(view_forms)
        .collect()
}

/// The panel forms of `desc` that `sec` does not name as `` `kind` {`key` ``.
fn missing_panel_forms(desc: &str, sec: &str) -> Vec<(String, String)> {
    panel_forms(desc)
        .into_iter()
        .filter(|(k, key)| !sec.contains(&format!("`{k}` {{`{key}`")))
        .collect()
}

/// The view forms of `desc` that no view form of `sec` matches key for key.
fn missing_view_forms(desc: &str, sec: &str) -> Vec<Vec<String>> {
    let have = section_view_forms(sec);
    desc_view_forms(desc)
        .into_iter()
        .filter(|f| !have.contains(f))
        .collect()
}

/// The phrases of `NEW` that `sec` does not contain.
fn missing_new(sec: &str) -> Vec<&'static str> {
    NEW.iter().copied().filter(|p| !sec.contains(p)).collect()
}

/// show_view's description in the live project-mode list.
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

/// ADR 0862 amendment 1: `text` with every run of whitespace (spaces and line breaks) made one space, as Markdown reads
/// a wrapped line.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn pairs(f: &[(&str, &str)]) -> Vec<(String, String)> {
    f.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}

/// s1: the description names the 13 forms of finding 1, of the 11 kinds of the engine, and two view forms.
#[test]
fn s1_description_forms_as_registered() {
    let desc = show_view_description("f1007s1");
    let forms = panel_forms(&desc);
    eprintln!("s1: {} forms {forms:?}", forms.len());
    assert_eq!(forms, pairs(&FORMS));
    let mut kinds: Vec<&str> = KINDS
        .iter()
        .chain(KINDS_F979.iter())
        .chain(KINDS_F978.iter())
        .chain(KINDS_F984.iter())
        .copied()
        .collect();
    kinds.sort_unstable();
    let mut named: Vec<&str> = FORMS.iter().map(|(k, _)| *k).collect();
    named.sort_unstable();
    named.dedup();
    eprintln!("s1: {} kinds", named.len());
    assert_eq!(named, kinds);
    let views = desc_view_forms(&desc);
    eprintln!("s1: view forms {views:?}");
    assert_eq!(views.len(), 2);
}

/// s2: every panel form of the live description is named in the section.
#[test]
#[ignore = "ADR 0862 amendment 1: known miss, 2 of 13 panel forms missing, (mesh, case) and (plot, run) (the section's line breaks); corrected by s2_flat"]
fn s2_section_names_every_panel_form_known_miss() {
    let desc = show_view_description("f1007s2");
    let miss = missing_panel_forms(&desc, section(DOCS));
    eprintln!(
        "s2: {} of {} panel forms missing {miss:?}",
        miss.len(),
        panel_forms(&desc).len()
    );
    assert!(miss.is_empty(), "the section misses {miss:?}");
}

/// s3: every view form of the live description is named in the section, key for key.
#[test]
fn s3_section_names_every_view_form() {
    let desc = show_view_description("f1007s3");
    let miss = missing_view_forms(&desc, section(DOCS));
    eprintln!(
        "s3: {} of {} view forms missing {miss:?}",
        miss.len(),
        desc_view_forms(&desc).len()
    );
    assert!(miss.is_empty(), "the section misses {miss:?}");
}

/// s4: the five new forms with all their keys.
#[test]
#[ignore = "ADR 0862 amendment 1: known miss, 2 of 5 phrases missing (the section's line breaks); corrected by s4_flat"]
fn s4_section_gives_the_keys_of_the_new_forms_known_miss() {
    let miss = missing_new(section(DOCS));
    eprintln!("s4: {} of {} missing {miss:?}", miss.len(), NEW.len());
    assert!(miss.is_empty(), "the section misses {miss:?}");
}

/// u1: I once, and the section without it is the section at 343292c8.
#[test]
fn u1_section_otherwise_as_before() {
    let sec = section(DOCS);
    assert_eq!(sec.matches(I).count(), 1, "I occurs once");
    let rest = sec.replacen(I, "", 1);
    eprintln!("u1: {} bytes, {} without I, OLD {}", sec.len(), rest.len(), OLD.len());
    assert_eq!(rest, OLD);
}

/// n1: the section at 343292c8 misses the four panel forms, the run form and the five phrases.
#[test]
#[ignore = "ADR 0862 amendment 1: known miss, 5 panel forms, (plot, run) beside the 4 registered (the section's line breaks); corrected by n1_flat"]
fn n1_old_section_misses_the_new_forms_known_miss() {
    let desc = show_view_description("f1007n1");
    let miss = missing_panel_forms(&desc, OLD);
    let views = missing_view_forms(&desc, OLD);
    let new = missing_new(OLD);
    eprintln!(
        "n1: {} panel forms {miss:?}, {} view forms {views:?}, {} of {} phrases",
        miss.len(),
        views.len(),
        new.len(),
        NEW.len()
    );
    assert_eq!(
        miss,
        pairs(&[
            ("mesh", "case"),
            ("monitor", "case"),
            ("setting", "case"),
            ("process", "case")
        ])
    );
    let run: Vec<String> = ["version", "run", "title?", "layout?"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(views, vec![run]);
    assert_eq!(new, NEW.to_vec());
}

/// n2: a form added to the description is missed by the section.
#[test]
#[ignore = "ADR 0862 amendment 1: known miss, missing (mesh, case), (plot, run) and (probe, run) (the section's line breaks); corrected by n2_flat"]
fn n2_added_form_is_missed_known_miss() {
    let desc = show_view_description("f1007n2");
    let added = desc.replacen(
        ". Checked against the project first",
        ", probe {run}. Checked against the project first",
        1,
    );
    let forms = panel_forms(&added);
    let miss = missing_panel_forms(&added, section(DOCS));
    eprintln!("n2: {} forms, missing {miss:?}", forms.len());
    assert_eq!(forms.len(), 14);
    assert_eq!(miss, pairs(&[("probe", "run")]));
}

/// ADR 0862 amendment 1: s2 with the section's whitespace made single spaces.
#[test]
fn s2_flat() {
    let desc = show_view_description("f1007s2f");
    let miss = missing_panel_forms(&desc, &flat(section(DOCS)));
    eprintln!(
        "s2_flat: {} of {} panel forms missing {miss:?}",
        miss.len(),
        panel_forms(&desc).len()
    );
    assert!(miss.is_empty(), "the section misses {miss:?}");
}

/// ADR 0862 amendment 1: s4 with the section's whitespace made single spaces.
#[test]
fn s4_flat() {
    let miss = missing_new(&flat(section(DOCS)));
    eprintln!("s4_flat: {} of {} missing {miss:?}", miss.len(), NEW.len());
    assert!(miss.is_empty(), "the section misses {miss:?}");
}

/// ADR 0862 amendment 1: n1 with the section's whitespace made single spaces.
#[test]
fn n1_flat() {
    let desc = show_view_description("f1007n1f");
    let miss = missing_panel_forms(&desc, &flat(OLD));
    let views = missing_view_forms(&desc, &flat(OLD));
    let new = missing_new(&flat(OLD));
    eprintln!(
        "n1_flat: {} panel forms {miss:?}, {} view forms {views:?}, {} of {} phrases",
        miss.len(),
        views.len(),
        new.len(),
        NEW.len()
    );
    assert_eq!(
        miss,
        pairs(&[
            ("field", "case"),
            ("mesh", "case"),
            ("plot", "case"),
            ("monitor", "case"),
            ("setting", "case"),
            ("process", "case")
        ])
    );
    let run: Vec<String> = ["version", "run", "title?", "layout?"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(views, vec![run]);
    assert_eq!(new, NEW.to_vec());
}

/// ADR 0862 amendment 1: n2 with the section's whitespace made single spaces.
#[test]
fn n2_flat() {
    let desc = show_view_description("f1007n2f");
    let added = desc.replacen(
        ". Checked against the project first",
        ", probe {run}. Checked against the project first",
        1,
    );
    let forms = panel_forms(&added);
    let miss = missing_panel_forms(&added, &flat(section(DOCS)));
    eprintln!("n2_flat: {} forms, missing {miss:?}", forms.len());
    assert_eq!(forms.len(), 16);
    assert_eq!(miss, pairs(&[("probe", "run")]));
}
