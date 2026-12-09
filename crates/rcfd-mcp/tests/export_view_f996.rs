//! ADR 0848 (F-996): `export_view` draws a process panel, through the `rcfd-mcp` binary, on the f996 project (ADR 0848
//! D3: a copy of quick-start with a case of no steps, the edited cavity-re100 with its finished run, and a case with a
//! failed run written by the test and a reason of 600 code points). R1: the pages of V0 to V3 are written, one
//! `ol.cv-process` per process panel with as many steps as `read_view` gives, one `view_exported` line each. R2: each
//! step's hooks and texts are those the Studio's `ProcessPanel` writes from `read_view`'s steps (its rules written again
//! here from Canvas.tsx and activity.ts). R3: no page refers to anything outside it. G1: the pages obey G22's quiet
//! invariants. R4: each process panel names its files with their hashes. R6: two invalid process panels are refused and
//! nothing is written. No runner is started.

mod common;

use common::Mcp;
use rcfd_workspace::view::{page_quiet_violations, page_references, EXPORT_CSP, VIEW_EXPORTED};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const RE100: &str = "cases/cavity-re100.toml";
const QUIET: &str = "cases/quiet-cavity.toml";
const FAILED: &str = "cases/failed-cavity.toml";
const F8C2: &str = "r-20261028T152641-f8c2";
const FA11: &str = "r-20261128T120000-fa11";

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let t = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &t);
        } else {
            std::fs::copy(e.path(), t).unwrap();
        }
    }
}

fn d(dir: &Path) -> String {
    dir.display().to_string()
}

/// ADR 0848 D3: the reason of 600 code points.
fn long_reason() -> String {
    "F-996: a long reason é ".chars().cycle().take(600).collect()
}

/// ADR 0848 D3, items 1 and 3 (the files): the f996 project before the tools' edits.
fn f996(tag: &str) -> PathBuf {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = common::scratch(&format!("f996-{tag}")).join("quick-start");
    copy_dir(&repo.join("example-projects/quick-start"), &dir);
    std::fs::copy(dir.join(RE100), dir.join(QUIET)).unwrap();
    std::fs::copy(dir.join(RE100), dir.join(FAILED)).unwrap();
    let (from, to) = (dir.join("runs").join(F8C2), dir.join("runs").join(FA11));
    copy_dir(&from, &to);
    let mut run: Value = serde_json::from_slice(&std::fs::read(to.join("run.json")).unwrap()).unwrap();
    run["id"] = json!(FA11);
    run["case"] = json!(FAILED);
    std::fs::write(to.join("run.json"), serde_json::to_string_pretty(&run).unwrap()).unwrap();
    let mut status: Value = serde_json::from_slice(&std::fs::read(to.join("status.json")).unwrap()).unwrap();
    status["state"] = json!("failed");
    std::fs::write(to.join("status.json"), serde_json::to_string_pretty(&status).unwrap()).unwrap();
    let events = std::fs::read_to_string(from.join("events.jsonl")).unwrap();
    let mut lines: Vec<String> = events.lines().take(4).map(String::from).collect();
    for v in [
        json!({"kind": "warning", "event": "warning", "message": "the residual of p rose for 20 steps", "t": "2026-10-28T15:26:42.500000000Z"}),
        json!({"kind": "stop", "event": "stop", "reason": "diverged", "t": "2026-10-28T15:26:42.600000000Z"}),
        json!({"kind": "state", "event": "state", "from": "running", "to": "failed", "state": "failed",
            "reason": "diverged: the residual of p rose above 1e+10", "t": "2026-10-28T15:26:42.700000000Z"}),
    ] {
        lines.push(v.to_string());
    }
    std::fs::write(to.join("events.jsonl"), lines.join("\n") + "\n").unwrap();
    dir
}

fn ok(r: &Value) -> Value {
    assert_eq!(
        r["isError"],
        false,
        "{}",
        &r.to_string()[..r.to_string().len().min(800)]
    );
    r["structuredContent"].clone()
}

fn error_of(r: &Value) -> Value {
    assert_eq!(r["isError"], true, "{r}");
    r["structuredContent"]["error"].clone()
}

fn edit(c: &mut Mcp, path: &str, set: Value, reason: Option<&str>) {
    let hash = ok(&c.call("read_project_file", json!({"path": path})))["hash"].clone();
    let mut args = json!({"path": path, "base_hash": hash, "set": set});
    if let Some(r) = reason {
        args["reason"] = json!(r);
    }
    ok(&c.call("edit_case", args));
}

/// ADR 0848 D3, items 2 and 3 (through the tools).
fn prepare(c: &mut Mcp) {
    edit(c, RE100, json!({"physics.nu": 0.02}), Some("F-996: set-up"));
    edit(c, RE100, json!({"solver.max_iterations": 400}), None);
    let hash = ok(&c.call("read_project_file", json!({"path": RE100})))["hash"].clone();
    ok(&c.call(
        "refine_case_mesh",
        json!({"case": RE100, "factor": 2, "base_hash": hash, "reason": "F-996: mesh"}),
    ));
    edit(c, FAILED, json!({"physics.nu": 0.005}), Some(&long_reason()));
}

fn process(case: &str, title: Option<&str>) -> Value {
    let mut p = json!({"kind": "process", "case": case});
    if let Some(t) = title {
        p["title"] = json!(t);
    }
    p
}

/// ADR 0848 D3: V0 to V3.
fn views() -> Vec<(&'static str, Value)> {
    let v = |panels: Vec<Value>| json!({"version": 1, "title": "Process", "panels": panels});
    let (p0, p1, p2) = (
        process(QUIET, None),
        process(RE100, Some("Cavity")),
        process(FAILED, None),
    );
    let mut v3 = v(vec![p0.clone(), p1.clone(), p2.clone()]);
    v3["layout"] = json!({"columns": 3});
    vec![
        ("V0", v(vec![p0])),
        ("V1", v(vec![p1])),
        ("V2", v(vec![p2])),
        ("V3", v3),
    ]
}

fn journal(dir: &Path) -> Vec<u8> {
    std::fs::read(dir.join(".rcfd/edits.jsonl")).unwrap_or_default()
}

fn unescape(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// The value of the first attribute `name` in `s`.
fn attr(s: &str, name: &str) -> Option<String> {
    let key = format!(" {name}=\"");
    let at = s.find(&key)? + key.len();
    let end = s[at..].find('"')?;
    Some(unescape(&s[at..at + end]))
}

/// The text of `s` without its tags, unescaped.
fn text_of(s: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    unescape(&out)
}

/// Each element of `s` that starts with `open`, to its first `close`.
fn blocks<'a>(s: &'a str, open: &str, close: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(at) = rest.find(open) {
        let after = &rest[at..];
        let end = after.find(close).map_or(after.len(), |e| e + close.len());
        out.push(&after[..end]);
        rest = &after[end..];
    }
    out
}

/// ADR 0848 amendment 3: the named attributes of an element, in order, absent as `None`.
type Attrs = Vec<(&'static str, Option<String>)>;

/// One step as the page wrote it, or as the Studio writes it: its attributes, pick text, change line and facts.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    attrs: Attrs,
    pick: String,
    change: Option<(Attrs, String)>,
    facts: Vec<String>,
}

const LI: [&str; 7] = [
    "data-step",
    "data-step-kind",
    "data-phase",
    "data-source",
    "data-seq",
    "data-run",
    "data-t",
];
const CHANGE: [&str; 4] = ["data-actor", "data-pid", "data-why", "data-reason-cut"];

fn page_rows(panel: &str) -> Vec<Row> {
    blocks(panel, "<li class=\"cv-step\"", "</li>")
        .into_iter()
        .map(|li| {
            let tag = &li[..li.find('>').unwrap()];
            let pick = blocks(li, "<p class=\"cv-step-text\">", "</p>")
                .first()
                .map(|p| text_of(p))
                .unwrap_or_default();
            let change = blocks(li, "<p class=\"cv-change\"", "</p>").first().map(|p| {
                let t = &p[..p.find('>').unwrap()];
                (CHANGE.iter().map(|k| (*k, attr(t, k))).collect(), text_of(p))
            });
            Row {
                attrs: LI.iter().map(|k| (*k, attr(tag, k))).collect(),
                pick,
                change,
                facts: blocks(li, "<p class=\"cv-step-fact\">", "</p>")
                    .into_iter()
                    .map(text_of)
                    .collect(),
            }
        })
        .collect()
}

/// A number as this test writes it (Rust's shortest text); numbers are compared as numbers (R2).
fn n(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::String(s) => s.clone(),
        Value::Number(x) => x
            .as_u64()
            .map(|u| u.to_string())
            .unwrap_or_else(|| x.as_f64().unwrap().to_string()),
        other => other.to_string(),
    }
}

/// ADR 0837 D2, `whyOf` of apps/studio-web/src/renderer/project/activity.ts, written again here.
fn why_of(reason: &Value) -> (String, bool, bool) {
    match reason.as_str() {
        Some(r) if !r.trim().is_empty() => {
            let points: Vec<char> = r.chars().collect();
            if points.len() <= 500 {
                (r.to_string(), true, false)
            } else {
                (format!("{}…", points[..500].iter().collect::<String>()), true, true)
            }
        }
        _ => ("not given".into(), false, false),
    }
}

/// The Studio's row of step `s` (`ProcessPanel` and `stepFacts` of apps/studio-web/src/renderer/canvas/Canvas.tsx).
fn studio_row(s: &Value) -> Row {
    let opt = |k: &str| s.get(k).filter(|v| !v.is_null()).map(n);
    let attrs = vec![
        ("data-step", opt("i")),
        ("data-step-kind", opt("step")),
        ("data-phase", opt("phase")),
        ("data-source", opt("source")),
        ("data-seq", opt("seq")),
        ("data-run", opt("run")),
        ("data-t", opt("t")),
    ];
    let pick = format!("{} {}", n(&s["phase"]), n(&s["text"]));
    let client = s["actor"]["client"].as_str().map(String::from);
    let pid = s["actor"]["instance"]["pid"].as_u64();
    let change = if s["source"] == "journal" {
        let (text, given, cut) = why_of(&s["reason"]);
        let by = client
            .as_ref()
            .map(|c| format!("by {c}{}; ", pid.map(|p| format!(" (pid {p})")).unwrap_or_default()))
            .unwrap_or_default();
        Some((
            vec![
                ("data-actor", client.clone()),
                ("data-pid", pid.map(|p| p.to_string())),
                ("data-why", Some(if given { "given" } else { "none" }.to_string())),
                ("data-reason-cut", cut.then(|| "true".to_string())),
            ],
            format!("{by}why: {text}"),
        ))
    } else {
        let reason = s["reason"].as_str().filter(|r| !r.is_empty());
        ((client.is_some() || reason.is_some()) && s["step"] != "state").then(|| {
            (
                CHANGE.iter().map(|k| (*k, None)).collect(),
                format!(
                    "{}{}",
                    client.as_ref().map(|c| format!("by {c}")).unwrap_or_default(),
                    reason.map(|r| format!(" : {r}")).unwrap_or_default()
                ),
            )
        })
    };
    let mut facts = Vec::new();
    for c in s["changes"].as_array().into_iter().flatten() {
        let j = |k: &str| serde_json::to_string(c.get(k).unwrap_or(&Value::Null)).unwrap();
        facts.push(format!("{}: {} to {}", n(&c["path"]), j("old"), j("new")));
    }
    if s["step"] == "state" {
        if let Some(r) = s["reason"].as_str().filter(|r| !r.is_empty()) {
            facts.push(r.to_string());
        }
    }
    for (k, v) in s["last"].as_object().into_iter().flatten() {
        facts.push(format!("{k} {} at step {}", n(&v[1]), n(&v[0])));
    }
    if let Some(f) = s["fields"].as_array() {
        let names: Vec<String> = f.iter().map(n).collect();
        facts.push(format!(
            "fields {} at the last of {} snapshots",
            names.join(", "),
            s.get("snapshots").map(n).unwrap_or_else(|| "0".into())
        ));
    }
    Row {
        attrs,
        pick,
        change,
        facts,
    }
}

/// R2 (amendment 1): two texts agree when equal, or else word for word, a word that reads as a number on both sides
/// equal as `f64`, and the page's integral numbers below 1e21 written with no `.` and no `e` (JavaScript's `String`).
fn agree(page: &str, want: &str) -> bool {
    if page == want {
        return true;
    }
    let (a, b): (Vec<&str>, Vec<&str>) = (page.split(' ').collect(), want.split(' ').collect());
    a.len() == b.len()
        && a.iter().zip(&b).all(|(x, y)| {
            let num = |s: &str| s.trim_end_matches(',').parse::<f64>().ok();
            match (num(x), num(y)) {
                (Some(p), Some(w)) => {
                    let plain = !(p.fract() == 0.0 && p.abs() < 1e21) || !x.contains(['.', 'e']);
                    (p == w || (p.is_nan() && w.is_nan())) && plain
                }
                _ => x == y,
            }
        })
}

/// R2: the differences of a page's rows against the Studio's.
fn differences(tag: &str, page: &[Row], want: &[Row]) -> Vec<String> {
    let mut out = Vec::new();
    if page.len() != want.len() {
        out.push(format!("{tag}: {} steps against {}", page.len(), want.len()));
    }
    for (i, (p, w)) in page.iter().zip(want).enumerate() {
        if p.attrs != w.attrs {
            out.push(format!(
                "{tag} step {i}: attributes {:?} against {:?}",
                p.attrs, w.attrs
            ));
        }
        if p.pick != w.pick {
            out.push(format!("{tag} step {i}: text {:?} against {:?}", p.pick, w.pick));
        }
        match (&p.change, &w.change) {
            (None, None) => {}
            (Some((pa, pt)), Some((wa, wt))) if pa == wa && pt == wt => {}
            (x, y) => out.push(format!("{tag} step {i}: change {x:?} against {y:?}")),
        }
        if p.facts.len() != w.facts.len() || p.facts.iter().zip(&w.facts).any(|(a, b)| !agree(a, b)) {
            out.push(format!("{tag} step {i}: facts {:?} against {:?}", p.facts, w.facts));
        }
    }
    out
}

/// ADR 0848 R1, R2, R3, G1, R4: the pages of V0 to V3 against `read_view`'s steps and the Studio's rules.
#[test]
#[ignore = "ADR 0848 amendment 2: a record; its edit_case reason of 600 code points is refused by the tools (at most 500)"]
fn r1_r2_r3_g1_r4_the_process_pages_of_the_registered_set() {
    let dir = f996("r1");
    let mut c = Mcp::start(&["--project", &d(&dir)]);
    let mut studio = Mcp::start(&["--project", &d(&dir), "--client", "studio", "--read-only", "--canvas"]);
    studio.request("tools/list", json!({}));
    prepare(&mut c);
    let (mut r1, mut r2, mut r3, mut g1, mut r4) = (0, 0, 0, 0, 0);
    let mut misses: Vec<String> = Vec::new();
    let (mut cut_seen, mut failed_seen) = (false, false);
    for (tag, view) in views() {
        ok(&c.call("show_view", json!({"view": view, "reason": format!("F-996 {tag}")})));
        let read = ok(&studio.call("read_view", json!({})));
        let lines_before = String::from_utf8_lossy(&journal(&dir)).matches(VIEW_EXPORTED).count();
        let t0 = std::time::Instant::now();
        let r = ok(&c.call("export_view", json!({"view": view, "reason": format!("F-996 {tag}")})));
        let ms = t0.elapsed().as_millis();
        let page = std::fs::read_to_string(dir.join(r["path"].as_str().unwrap())).unwrap();
        let lines_after = String::from_utf8_lossy(&journal(&dir)).matches(VIEW_EXPORTED).count();
        let panels: Vec<&str> = page.split("<div class=\"cv-panel\"").skip(1).collect();
        let n_panels = view["panels"].as_array().unwrap().len();
        // R1
        let mut counts = Vec::new();
        let mut want_counts = Vec::new();
        let mut held_r1 = r["exported"] == true && panels.len() == n_panels && lines_after == lines_before + 1;
        for (k, p) in panels.iter().enumerate() {
            let steps = read["process"]
                .as_array()
                .unwrap()
                .iter()
                .find(|x| x["panel"] == json!(k))
                .map(|x| x["steps"].as_array().unwrap().clone())
                .unwrap_or_default();
            let lists = p.matches("<ol class=\"cv-process\"").count();
            let got = attr(p, "data-steps");
            held_r1 &= lists == 1 && got == Some(steps.len().to_string());
            counts.push(got.unwrap_or_default());
            want_counts.push(steps.len());
            // R2
            let page_r = page_rows(p);
            let want_r: Vec<Row> = steps.iter().map(studio_row).collect();
            let diff = differences(&format!("{tag} panel {k}"), &page_r, &want_r);
            if diff.is_empty() {
                r2 += 1;
            }
            misses.extend(diff);
            for w in &page_r {
                if let Some((a, t)) = &w.change {
                    if a.iter()
                        .any(|(k, v)| *k == "data-reason-cut" && v.as_deref() == Some("true"))
                    {
                        // amendment 1: the code points after `why: `
                        let words = t.split_once("why: ").map_or("", |x| x.1);
                        cut_seen |= words.chars().count() == 501 && words.ends_with('…');
                    }
                }
                failed_seen |= w.attrs.contains(&("data-step-kind", Some("state".into())))
                    && w.facts
                        .iter()
                        .any(|f| f == "diverged: the residual of p rose above 1e+10");
            }
            // R4
            let sources = attr(p, "data-sources").unwrap();
            let hashes = attr(p, "data-hashes").unwrap();
            let mut want_src = vec![view["panels"][k]["case"].as_str().unwrap().to_string()];
            if steps.iter().any(|s| s["source"] == "journal") {
                want_src.push(".rcfd/edits.jsonl".into());
            }
            let mut runs: Vec<String> = Vec::new();
            for s in steps.iter().filter(|s| s["source"] == "run") {
                let r = s["run"].as_str().unwrap().to_string();
                if !runs.contains(&r) {
                    runs.push(r);
                }
            }
            for r in &runs {
                let of = |k: &str| steps.iter().any(|s| s["run"] == json!(r) && s["step"] == k);
                want_src.push(format!("runs/{r}/events.jsonl"));
                if of("residuals") {
                    want_src.push(format!("runs/{r}/residuals.jsonl"));
                }
                if of("results") {
                    want_src.push(format!("runs/{r}/fields/store.rts"));
                }
            }
            let listed: Vec<&str> = sources.split(' ').collect();
            let mut held_r4 = listed == want_src.iter().map(String::as_str).collect::<Vec<_>>();
            for (s, h) in listed.iter().zip(hashes.split(' ')) {
                let got = if *s == ".rcfd/edits.jsonl" {
                    // amendment 1: the journal as the page read it, before the export's own line
                    let bytes = journal(&dir);
                    let body = &bytes[..bytes.len() - 1];
                    let cut = body.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
                    json!(rcfd_workspace::project::records::hash_bytes(&bytes[..cut]))
                } else {
                    ok(&c.call("hash_project_file", json!({"path": s})))["hash"].clone()
                };
                held_r4 &= dir.join(s).exists() && got == json!(h);
            }
            eprintln!("R4 {tag} panel {k}: {} files {listed:?}, held {held_r4}", listed.len());
            if held_r4 {
                r4 += 1;
            }
        }
        eprintln!(
            "R1 {tag}: {} bytes in {ms} ms; panels {}; data-steps {counts:?} against read_view {want_counts:?}; view_exported lines {lines_before} to {lines_after}; held {held_r1}",
            page.len(),
            panels.len()
        );
        if held_r1 {
            r1 += 1;
        }
        // R3
        let refs = page_references(&page);
        let csp = page.contains(&format!(
            "<meta http-equiv=\"Content-Security-Policy\" content=\"{EXPORT_CSP}\">"
        ));
        eprintln!("R3 {tag}: references {refs:?}; CSP {csp}");
        if refs.is_empty() && csp {
            r3 += 1;
        }
        // G1
        let quiet = page_quiet_violations(&page);
        eprintln!("G1 {tag}: {quiet:?}");
        if quiet.is_empty() {
            g1 += 1;
        }
    }
    for m in &misses {
        eprintln!("R2 MISS {m}");
    }
    eprintln!(
        "R1 {r1} of 4; R2 {r2} of 6 panels equal (cut seen {cut_seen}, failed state seen {failed_seen}); R3 {r3} of 4; G1 {g1} of 4; R4 {r4} of 6 panels"
    );
    drop(c);
    drop(studio);
    assert_eq!(r1, 4, "R1");
    assert!(misses.is_empty(), "R2: {misses:?}");
    assert_eq!(r2, 6, "R2: every process panel");
    assert!(cut_seen && failed_seen, "R2: V2's cut reason and failed state");
    assert_eq!(r3, 4, "R3");
    assert_eq!(g1, 4, "G1");
    assert_eq!(r4, 6, "R4");
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

/// ADR 0848 amendment 2: D3 items 2 and 3, the long reason in a journal line written by hand.
fn prepare_a2(c: &mut Mcp, dir: &Path) {
    edit(c, RE100, json!({"physics.nu": 0.02}), Some("F-996: set-up"));
    edit(c, RE100, json!({"solver.max_iterations": 400}), None);
    let hash = ok(&c.call("read_project_file", json!({"path": RE100})))["hash"].clone();
    ok(&c.call(
        "refine_case_mesh",
        json!({"case": RE100, "factor": 2, "base_hash": hash, "reason": "F-996: mesh"}),
    ));
    edit(c, FAILED, json!({"physics.nu": 0.005}), Some("F-996: failed set-up"));
    let text = String::from_utf8(journal(dir)).unwrap();
    let last: Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();
    let line = json!({"kind": "edit", "t": last["t"], "seq": last["seq"].as_u64().unwrap() + 1, "path": FAILED,
        "who": "edit_case", "actor": {"client": "mcp", "instance": {"pid": 4242, "started": "2026-11-28T00:00:00Z"}},
        "changes": [{"path": "physics.nu", "old": 0.005, "new": 0.004}], "reason": long_reason()});
    std::fs::write(dir.join(".rcfd/edits.jsonl"), format!("{text}{line}\n")).unwrap();
}

/// ADR 0848 amendment 2: R1, R2, R3, G1, R4 as registered, the f996 project prepared with the long reason written by
/// hand.
#[test]
fn r1_r2_r3_g1_r4_a2_the_process_pages_of_the_registered_set() {
    let dir = f996("r1a2");
    let mut c = Mcp::start(&["--project", &d(&dir)]);
    let mut studio = Mcp::start(&["--project", &d(&dir), "--client", "studio", "--read-only", "--canvas"]);
    studio.request("tools/list", json!({}));
    prepare_a2(&mut c, &dir);
    let (mut r1, mut r2, mut r3, mut g1, mut r4) = (0, 0, 0, 0, 0);
    let mut misses: Vec<String> = Vec::new();
    let (mut cut_seen, mut failed_seen) = (false, false);
    for (tag, view) in views() {
        ok(&c.call("show_view", json!({"view": view, "reason": format!("F-996 {tag}")})));
        let read = ok(&studio.call("read_view", json!({})));
        let lines_before = String::from_utf8_lossy(&journal(&dir)).matches(VIEW_EXPORTED).count();
        let t0 = std::time::Instant::now();
        let r = ok(&c.call("export_view", json!({"view": view, "reason": format!("F-996 {tag}")})));
        let ms = t0.elapsed().as_millis();
        let page = std::fs::read_to_string(dir.join(r["path"].as_str().unwrap())).unwrap();
        let lines_after = String::from_utf8_lossy(&journal(&dir)).matches(VIEW_EXPORTED).count();
        let panels: Vec<&str> = page.split("<div class=\"cv-panel\"").skip(1).collect();
        let n_panels = view["panels"].as_array().unwrap().len();
        // R1
        let mut counts = Vec::new();
        let mut want_counts = Vec::new();
        let mut held_r1 = r["exported"] == true && panels.len() == n_panels && lines_after == lines_before + 1;
        for (k, p) in panels.iter().enumerate() {
            let steps = read["process"]
                .as_array()
                .unwrap()
                .iter()
                .find(|x| x["panel"] == json!(k))
                .map(|x| x["steps"].as_array().unwrap().clone())
                .unwrap_or_default();
            let lists = p.matches("<ol class=\"cv-process\"").count();
            let got = attr(p, "data-steps");
            held_r1 &= lists == 1 && got == Some(steps.len().to_string());
            counts.push(got.unwrap_or_default());
            want_counts.push(steps.len());
            // R2
            let page_r = page_rows(p);
            let want_r: Vec<Row> = steps.iter().map(studio_row).collect();
            let diff = differences(&format!("{tag} panel {k}"), &page_r, &want_r);
            if diff.is_empty() {
                r2 += 1;
            }
            misses.extend(diff);
            for w in &page_r {
                if let Some((a, t)) = &w.change {
                    if a.iter()
                        .any(|(k, v)| *k == "data-reason-cut" && v.as_deref() == Some("true"))
                    {
                        // amendment 1: the code points after `why: `
                        let words = t.split_once("why: ").map_or("", |x| x.1);
                        cut_seen |= words.chars().count() == 501 && words.ends_with('…');
                    }
                }
                failed_seen |= w.attrs.contains(&("data-step-kind", Some("state".into())))
                    && w.facts
                        .iter()
                        .any(|f| f == "diverged: the residual of p rose above 1e+10");
            }
            // R4
            let sources = attr(p, "data-sources").unwrap();
            let hashes = attr(p, "data-hashes").unwrap();
            let mut want_src = vec![view["panels"][k]["case"].as_str().unwrap().to_string()];
            if steps.iter().any(|s| s["source"] == "journal") {
                want_src.push(".rcfd/edits.jsonl".into());
            }
            let mut runs: Vec<String> = Vec::new();
            for s in steps.iter().filter(|s| s["source"] == "run") {
                let r = s["run"].as_str().unwrap().to_string();
                if !runs.contains(&r) {
                    runs.push(r);
                }
            }
            for r in &runs {
                let of = |k: &str| steps.iter().any(|s| s["run"] == json!(r) && s["step"] == k);
                want_src.push(format!("runs/{r}/events.jsonl"));
                if of("residuals") {
                    want_src.push(format!("runs/{r}/residuals.jsonl"));
                }
                if of("results") {
                    want_src.push(format!("runs/{r}/fields/store.rts"));
                }
            }
            let listed: Vec<&str> = sources.split(' ').collect();
            let mut held_r4 = listed == want_src.iter().map(String::as_str).collect::<Vec<_>>();
            for (s, h) in listed.iter().zip(hashes.split(' ')) {
                let got = if *s == ".rcfd/edits.jsonl" {
                    // amendment 1: the journal as the page read it, before the export's own line
                    let bytes = journal(&dir);
                    let body = &bytes[..bytes.len() - 1];
                    let cut = body.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
                    json!(rcfd_workspace::project::records::hash_bytes(&bytes[..cut]))
                } else {
                    ok(&c.call("hash_project_file", json!({"path": s})))["hash"].clone()
                };
                held_r4 &= dir.join(s).exists() && got == json!(h);
            }
            eprintln!("R4 {tag} panel {k}: {} files {listed:?}, held {held_r4}", listed.len());
            if held_r4 {
                r4 += 1;
            }
        }
        eprintln!(
            "R1 {tag}: {} bytes in {ms} ms; panels {}; data-steps {counts:?} against read_view {want_counts:?}; view_exported lines {lines_before} to {lines_after}; held {held_r1}",
            page.len(),
            panels.len()
        );
        if held_r1 {
            r1 += 1;
        }
        // R3
        let refs = page_references(&page);
        let csp = page.contains(&format!(
            "<meta http-equiv=\"Content-Security-Policy\" content=\"{EXPORT_CSP}\">"
        ));
        eprintln!("R3 {tag}: references {refs:?}; CSP {csp}");
        if refs.is_empty() && csp {
            r3 += 1;
        }
        // G1
        let quiet = page_quiet_violations(&page);
        eprintln!("G1 {tag}: {quiet:?}");
        if quiet.is_empty() {
            g1 += 1;
        }
    }
    for m in &misses {
        eprintln!("R2 MISS {m}");
    }
    eprintln!(
        "R1 {r1} of 4; R2 {r2} of 6 panels equal (cut seen {cut_seen}, failed state seen {failed_seen}); R3 {r3} of 4; G1 {g1} of 4; R4 {r4} of 6 panels"
    );
    drop(c);
    drop(studio);
    assert_eq!(r1, 4, "R1");
    assert!(misses.is_empty(), "R2: {misses:?}");
    assert_eq!(r2, 6, "R2: every process panel");
    assert!(cut_seen && failed_seen, "R2: V2's cut reason and failed state");
    assert_eq!(r3, 4, "R3");
    assert_eq!(g1, 4, "G1");
    assert_eq!(r4, 6, "R4");
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}

/// ADR 0848 R6: two invalid process panels are refused at `panels[0].case`, and nothing is written.
#[test]
fn r6_invalid_process_panels_write_nothing() {
    let dir = f996("r6");
    let mut c = Mcp::start(&["--project", &d(&dir)]);
    let mut held = 0;
    for p in [
        json!({"kind": "process"}),
        json!({"kind": "process", "case": "cases/nope.toml"}),
    ] {
        let before = journal(&dir);
        let e = error_of(&c.call("export_view", json!({"view": {"version": 1, "panels": [p]}})));
        let ok = e["code"] == 1003
            && e["data"]["errors"][0]["key"] == "panels[0].case"
            && !dir.join("exports").exists()
            && journal(&dir) == before;
        eprintln!("R6 {p}: {e}; held {ok}");
        held += usize::from(ok);
    }
    drop(c);
    assert_eq!(held, 2, "R6");
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}
