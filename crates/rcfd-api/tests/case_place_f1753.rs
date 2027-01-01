//! ADR 1809 (F-1753): where a setting goes in the file, and that every other line stays as it is.

use rcfd_api::case_place::{place, Blocked};
use rcfd_api::feature_toggle::document;
use serde_json::{json, Map, Value};

fn map(v: Value) -> Map<String, Value> {
    v.as_object().unwrap().clone()
}

/// `text` with `set`, which can all be written.
fn placed(text: &str, set: Value) -> String {
    let (out, blocked) = place(text, false, &map(set));
    assert_eq!(blocked, [], "{out}");
    out
}

fn blocked(text: &str, set: Value) -> Vec<Blocked> {
    place(text, false, &map(set)).1
}

const KIN: &str = "\
# all of it
title = \"t\"

[mesh]
nx = 4 # cells

[reports.a]
type = \"force\"
rows = [
  [1, 2],
  # a comment in a list
  [3, 4],
]

# ---- numbers
# of the solver
[solver]
tol = 1e-6
[solver.time]
dt = 0.1
";

#[test]
fn g_a_new_table_goes_behind_its_kin() {
    // the same parent; the comment block above the next header stays with it
    let want = KIN.replace(
        "]\n\n# ---- numbers",
        "]\n\n[reports.b]\nn = 1\ntype = \"x\"\n\n# ---- numbers",
    );
    assert_eq!(placed(KIN, json!({"reports.b": {"n": 1, "type": "x"}})), want);
    // the fields one by one
    assert_eq!(placed(KIN, json!({"reports.b.n": 1, "reports.b.type": "x"})), want);
    // a grandparent only, at the end of the file
    let want = format!("{KIN}\n[solver.linear.p]\nkind = \"cg\"\n");
    assert_eq!(placed(KIN, json!({"solver.linear.p": {"kind": "cg"}})), want);
    // no kin
    let want = format!("{KIN}\n[output]\nformat = \"vtu\"\n");
    assert_eq!(placed(KIN, json!({"output.format": "vtu"})), want);
    // no blank line above the next header
    let text = "[a.x]\nn = 1\n[b]\nn = 2\n";
    assert_eq!(
        placed(text, json!({"a.y.n": 3})),
        "[a.x]\nn = 1\n\n[a.y]\nn = 3\n\n[b]\nn = 2\n"
    );
}

#[test]
fn g_tables_in_a_table_are_their_own() {
    let set = json!({"s": {"list": [{"k": 1}], "m": {"deep": {}, "n": 2}, "z": true}});
    let want = "a = 1\n\n[s]\nlist = [{ k = 1 }]\nz = true\n\n[s.m]\nn = 2\n\n[s.m.deep]\n";
    assert_eq!(placed("a = 1\n", set), want);
    let set = json!({"s": {"one": {"n": 1}, "two": {"n": 2}}});
    assert_eq!(placed("", set), "\n[s.one]\nn = 1\n\n[s.two]\nn = 2\n");
}

#[test]
fn g_a_new_line_in_a_table_with_rows_and_below_it_a_comment_block() {
    let want = KIN.replace("  [3, 4],\n]\n", "  [3, 4],\n]\nn = 1\n");
    assert_eq!(placed(KIN, json!({"reports.a.n": 1})), want);
    // only comments in the table
    assert_eq!(
        placed("[a]\n# nothing\n\n[b]\n", json!({"a.n": 1})),
        "[a]\n# nothing\nn = 1\n\n[b]\n"
    );
    // a long string with lines that look like a header and a setting
    let text = "[a]\ns = \"\"\"\n[b]\nn = 7\n\"\"\"\n\n[b]\nn = 1 # one\n";
    assert_eq!(placed(text, json!({"b.n": 2})), text.replace("1 # one", "2 # one"));
    assert_eq!(
        placed(text, json!({"a.n": 2})),
        text.replace("\"\"\"\n\n", "\"\"\"\nn = 2\n\n")
    );
}

#[test]
fn g_the_last_line_end_and_those_of_windows() {
    assert_eq!(placed("[a]\nn = 1", json!({"b.n": 2})), "[a]\nn = 1\n\n[b]\nn = 2\n");
    assert_eq!(placed("[a]\nn = 1", json!({"a.m": 2})), "[a]\nn = 1\nm = 2\n");
    let crlf = |s: &str| s.replace('\n', "\r\n");
    let set = json!({"mesh.ny": 5, "reports.b": {"n": 1, "type": "x"}, "title": "new"});
    assert_eq!(placed(&crlf(KIN), set.clone()), crlf(&placed(KIN, set)));
}

#[test]
fn b_only_the_differences_of_a_table_are_written() {
    let text = "[r.a]\nx = 1.0 # one\ny = [1.0, 2.0]\n\n[r.b] # b\nz = \"1 m\"\n";
    let same = json!({"r": {"a": {"x": 1, "y": [1, 2.0]}, "b": {"z": "1 m"}}});
    assert_eq!(placed(text, same), text);
    let more = json!({"r": {"a": {"x": 3.5, "y": [1, 2]}, "b": {"z": "1 m"}, "c": {"n": 1}}});
    assert_eq!(
        placed(text, more),
        text.replace("1.0 # one", "3.5 # one") + "\n[r.c]\nn = 1\n"
    );
    // an inline table on one line is replaced there
    let text = "[a]\nt = { n = 1, m = 2 } # both\n";
    assert_eq!(placed(text, json!({"a.t": {"n": 3}})), "[a]\nt = { n = 3 } # both\n");
}

#[test]
fn d_each_setting_that_cannot_be_written_has_its_reason() {
    let text = "long = [\n  1,\n]\nn = 1\nd.x = 1\nlist = [1, 2]\n[t]\ni = { a = 1 }\nj = 2\n";
    let set = json!({"d.y": 1, "list.0": 3, "long": [2], "n": 2, "n.x": 1, "t": {"i": {"a": 1}}, "t.i.b": 2,
        "u": {"a": [null]}});
    let all = blocked(text, set);
    let want = [
        ("d.y", "the file writes 'd.x' as it does on line 5, and edit_case adds nothing beside a dotted key"),
        ("list.0", "'list' is a list; give 'list' as a whole"),
        ("long", "its value is written over several lines (from line 1)"),
        ("n.x", "'n' holds a value and not a table"),
        (
            "t",
            "the value leaves out 't.j', which the file has, and edit_case takes nothing out; give only what is new or changes, by its own path such as 't.<name>'",
        ),
        (
            "t.i.b",
            "'t.i' is written as one value on line 8; give 't.i' as a whole, with its other settings",
        ),
        ("u", "null is not a value of a TOML file, and edit_case takes no setting out"),
    ];
    let got: Vec<(&str, &str)> = all.iter().map(|b| (b.setting.as_str(), b.reason.as_str())).collect();
    assert_eq!(got, want);
    // the one that can be written was
    assert!(place(text, false, &map(json!({"long": [2], "n": 2})))
        .0
        .contains("\nn = 2\n"));
}

/// A fixed row of numbers.
struct Row(u64);

impl Row {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) % n
    }
}

fn set_at(doc: &mut Value, path: &str, v: Value) {
    let (head, rest) = path.split_once('.').unwrap_or((path, ""));
    let m = doc.as_object_mut().unwrap();
    if rest.is_empty() {
        m.insert(head.into(), v);
    } else {
        set_at(m.entry(head).or_insert(json!({})), rest, v);
    }
}

#[test]
fn h_every_other_line_of_a_generated_file_stays() {
    let mut r = Row(1753);
    let (mut edits, mut added) = (0, 0);
    while edits < 400 {
        // a file of up to six tables, with comments, blank lines and lists over several lines
        let mut text = String::from("# a file\ntop = 1 # first\n");
        for t in 0..1 + r.below(6) {
            let name = ["a", "b"][r.below(2) as usize];
            if r.below(2) == 0 {
                text += "\n";
            }
            if r.below(3) == 0 {
                text += &format!("# about {t}\n");
            }
            text += &format!("[{name}.t{t}] # table\n");
            for k in 0..r.below(4) {
                text += &match r.below(3) {
                    0 => format!("k{k} = {} # note {t} {k}\n", r.below(9)),
                    1 => format!("k{k} = [\n  [{t}, {k}],\n  # row\n]\n"),
                    _ => format!("# k{k}\nk{k} = \"{t} # [x]\"\n"),
                };
            }
        }
        let old = document(&text, false).unwrap();
        for _ in 0..4 {
            edits += 1;
            let (a, t, k) = (["a", "b", "c"][r.below(3) as usize], r.below(9), r.below(6));
            let (path, v) = match r.below(3) {
                0 => (format!("{a}.n{t}"), json!({"x": k, "y": {"z": [t]}})),
                1 => (format!("{a}.t{t}.k{k}"), json!(100 + k)),
                _ => ("top".to_string(), json!(100 + t)),
            };
            let (out, no) = place(&text, false, &map(json!({path.clone(): v.clone()})));
            if let Some(b) = no.first() {
                assert!(b.reason.contains("over several lines"), "{path}: {}\n{text}", b.reason);
                assert_eq!(out, text);
                continue;
            }
            let mut want = old.clone();
            set_at(&mut want, &path, v);
            assert_eq!(document(&out, false).unwrap(), want, "{path}\n{text}\n->\n{out}");
            // the old lines, in their order, but for at most the one that holds the setting
            let mut new = out.lines();
            let lost: Vec<&str> = text.lines().filter(|l| !new.by_ref().any(|n| n == *l)).collect();
            if old.pointer(&format!("/{}", path.replace('.', "/"))).is_none() {
                assert!(lost.is_empty(), "{path}: {lost:?}\n{text}\n->\n{out}");
                added += 1;
            } else {
                assert_eq!(out.lines().count(), text.lines().count());
                let changed = text.lines().zip(out.lines()).filter(|(a, b)| a != b).count();
                assert_eq!(changed, 1, "{path}\n{text}\n->\n{out}");
            }
        }
    }
    println!("{edits} edits, {added} of them added something");
    assert!(added > 150);
}
