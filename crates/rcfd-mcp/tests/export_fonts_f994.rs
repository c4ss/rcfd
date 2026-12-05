//! ADR 1037 (F-994): the page of `export_view` carries the Studio's Archivo faces (400, 500, 700) as data, through the
//! `rcfd-mcp` binary, on the f994 project (a copy of quick-start with `meshes/box.msh`) and view X1 of ADR 0823. K1: nine
//! `@font-face` rules, each payload the bytes of the file the Studio's build wrote into
//! `apps/studio-web/src/renderer/canvas/export-fonts/`, read at the time of the test, with that file's weight and
//! unicode-range in `archivo.css`. K2: the page refers to nothing outside it and its CSP allows fonts from `data:` only.
//! K3: the page carries the fonts' licence. Z1: the sizes are printed.

mod common;

use common::Mcp;
use rcfd_workspace::view::page_references;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const RUN: &str = "r-20261028T152641-3900";
const OTHER: &str = "r-20261028T152641-5cc1";
const RE100: &str = "cases/cavity-re100.toml";
/// ADR 1037 K2: the page's CSP, written here and not taken from the constant.
const CSP: &str = "default-src 'none'; style-src 'unsafe-inline'; img-src data:; font-src data:";
/// The line before the font faces in the page's style (ADR 1037 D2).
const FONTS_HEAD: &str = "/* apps/studio-web/src/renderer/canvas/export-fonts/archivo.css";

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

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// ADR 1037: the f994 project.
fn f994(tag: &str) -> PathBuf {
    let dir = common::scratch(&format!("f994-{tag}")).join("quick-start");
    copy_dir(&repo().join("example-projects/quick-start"), &dir);
    std::fs::write(dir.join("meshes/box.msh"), "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n").unwrap();
    dir
}

/// X1 of ADR 0823: ADR 0805 V2's view.
fn x1() -> Value {
    json!({"version": 1, "title": "Cavity", "layout": {"columns": 2}, "panels": [
        {"kind": "case", "case": RE100},
        {"kind": "run", "run": RUN},
        {"kind": "field", "run": RUN, "field": "p"},
        {"kind": "mesh", "mesh": "meshes/box.msh"},
        {"kind": "plot", "run": RUN},
        {"kind": "monitor", "run": RUN, "monitor": "nu_hot"},
        {"kind": "table", "runs": [RUN, OTHER]}
    ]})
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

/// Standard base64 (padded) to bytes.
fn unbase64(s: &str) -> Vec<u8> {
    let val = |c: u8| -> u32 {
        match c {
            b'A'..=b'Z' => (c - b'A') as u32,
            b'a'..=b'z' => (c - b'a') as u32 + 26,
            b'0'..=b'9' => (c - b'0') as u32 + 52,
            b'+' => 62,
            b'/' => 63,
            _ => panic!("not base64: {c}"),
        }
    };
    let mut out = Vec::with_capacity(s.len() / 4 * 3);
    for q in s.as_bytes().chunks(4) {
        assert_eq!(q.len(), 4, "base64 of a length not a multiple of 4");
        let pad = q.iter().filter(|c| **c == b'=').count();
        let n = q
            .iter()
            .map(|c| if *c == b'=' { 0 } else { val(*c) })
            .fold(0u32, |a, v| (a << 6) | v);
        out.push((n >> 16) as u8);
        if pad < 2 {
            out.push((n >> 8) as u8);
        }
        if pad < 1 {
            out.push(n as u8);
        }
    }
    out
}

/// One `@font-face` rule: the name of its leading comment and its declarations.
#[derive(Debug)]
struct Rule {
    name: String,
    decl: BTreeMap<String, String>,
}

/// The `@font-face` rules of `css`, each with the name of the comment `/* <name> */` before it, one declaration a line.
fn rules(css: &str) -> Vec<Rule> {
    let mut out = Vec::new();
    let mut rest = css;
    while let Some(at) = rest.find("@font-face {") {
        let before = &rest[..at];
        let name = before
            .rfind("/* ")
            .map(|c| before[c + 3..].split(" */").next().unwrap().trim().to_string())
            .unwrap_or_default();
        let body_start = at + "@font-face {".len();
        let end = body_start + rest[body_start..].find('}').unwrap();
        let mut decl = BTreeMap::new();
        // one declaration a line (a data: source holds `;`)
        for d in rest[body_start..end].lines() {
            if let Some((k, v)) = d.trim().trim_end_matches(';').split_once(':') {
                decl.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
        out.push(Rule { name, decl });
        rest = &rest[end + 1..];
    }
    out
}

/// ADR 1037 K1, K2, K3 and Z1 on the page of X1.
#[test]
#[ignore = "ADR 1037 amendment 1: a record; it read the style only to the text <style> in a comment of base.css"]
fn k1_k2_k3_z1_the_page_carries_the_studio_fonts_as_data() {
    let dir = f994("k");
    let mut c = Mcp::start(&["--project", &dir.display().to_string()]);
    let r = ok(&c.call("export_view", json!({"view": x1(), "reason": "F-994"})));
    let page = std::fs::read_to_string(dir.join(r["path"].as_str().unwrap())).unwrap();
    drop(c);
    let fonts_dir = repo().join("apps/studio-web/src/renderer/canvas/export-fonts");

    // K1: the faces of the page against the files the Studio's build wrote
    let style = page.split("<style>").nth(1).unwrap().split("</style>").next().unwrap();
    let from = style
        .find(FONTS_HEAD)
        .expect("K1: the font faces' head line in the style");
    let faces_css = &style[from..];
    let page_rules = rules(faces_css);
    let file_rules: BTreeMap<String, Rule> = rules(&std::fs::read_to_string(fonts_dir.join("archivo.css")).unwrap())
        .into_iter()
        .map(|r| (r.name.clone(), r))
        .collect();
    let mut on_disk: Vec<String> = std::fs::read_dir(&fonts_dir)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with(".woff2"))
        .collect();
    on_disk.sort();
    let mut named = Vec::new();
    let mut held = 0;
    let mut weights = BTreeMap::new();
    let mut payload_bytes = 0usize;
    for pr in &page_rules {
        let file = format!("{}.woff2", pr.name);
        let src = pr.decl.get("src").cloned().unwrap_or_default();
        let b64 = src
            .strip_prefix("url(data:font/woff2;base64,")
            .and_then(|s| s.strip_suffix(") format('woff2')"));
        let bytes = b64.map(unbase64);
        let disk = std::fs::read(fonts_dir.join(&file)).ok();
        let fr = file_rules.get(&pr.name);
        let same_bytes = bytes.is_some() && disk.is_some() && bytes == disk;
        let w = pr.decl.get("font-weight").cloned().unwrap_or_default();
        let same_decl = fr.is_some_and(|fr| {
            fr.decl.get("font-weight") == Some(&w)
                && fr.decl.get("unicode-range") == pr.decl.get("unicode-range")
                && fr.decl.get("font-style") == pr.decl.get("font-style")
        });
        let ok = pr.decl.get("font-family").map(String::as_str) == Some("'Archivo'")
            && pr.decl.get("font-style").map(String::as_str) == Some("normal")
            && ["400", "500", "700"].contains(&w.as_str())
            && same_bytes
            && same_decl;
        payload_bytes += b64.map_or(0, str::len);
        eprintln!(
            "K1 {file}: weight {w}, {} bytes decoded against {} on disk, bytes equal {same_bytes}, weight and range as archivo.css {same_decl}: {}",
            bytes.as_ref().map_or(0, Vec::len),
            disk.as_ref().map_or(0, Vec::len),
            if ok { "held" } else { "MISS" }
        );
        if ok {
            held += 1;
            *weights.entry(w).or_insert(0) += 1;
        }
        named.push(file);
    }
    named.sort();
    eprintln!(
        "K1: {held} of {} rules held; weights {weights:?}; named {named:?}; folder {on_disk:?}",
        page_rules.len()
    );

    // K2: nothing outside the page; fonts from data: only
    let refs = page_references(&page);
    let csp_meta = format!("<meta http-equiv=\"Content-Security-Policy\" content=\"{CSP}\">");
    let has_csp = page.contains(&csp_meta);
    let control = page_references("@font-face { src: url(./archivo-latin-400-normal.woff2) format('woff2'); }");
    eprintln!("K2: references {refs:?}; CSP meta {has_csp}; control found {control:?}");

    // K3: the licence
    let open = "<details class=\"xv-audit xv-fonts\"><summary>Fonts</summary><pre>";
    let n_details = page.matches(open).count();
    let licence = page
        .split(open)
        .nth(1)
        .and_then(|s| s.split("</pre></details>").next())
        .map(|s| {
            s.replace("&#58;", ":")
                .replace("&quot;", "\"")
                .replace("&#39;", "'")
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&amp;", "&")
        })
        .unwrap_or_default();
    let want = std::fs::read_to_string(fonts_dir.join("LICENSE")).unwrap();
    eprintln!(
        "K3: {n_details} details.xv-fonts; licence {} bytes against LICENSE {} bytes, equal {}",
        licence.len(),
        want.len(),
        licence == want
    );

    // Z1
    eprintln!(
        "Z1: page {} bytes (reply {}); font faces {} bytes of which base64 {}; the licence's details {} bytes",
        page.len(),
        r["bytes"],
        faces_css.len(),
        payload_bytes,
        page.split(open)
            .nth(1)
            .and_then(|s| s.split("</details>").next())
            .map_or(0, |s| s.len() + open.len() + "</details>".len())
    );
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());

    assert_eq!(page_rules.len(), 9, "K1: the rules");
    assert_eq!(held, 9, "K1: the rules held");
    assert_eq!(named, on_disk, "K1: the files named are the folder's");
    assert!(refs.is_empty(), "K2: {refs:?}");
    assert!(has_csp, "K2: the CSP meta {csp_meta}");
    assert!(!control.is_empty(), "K2: the control");
    assert_eq!(n_details, 1, "K3: details.xv-fonts");
    assert_eq!(licence, want, "K3: the licence");
}

/// ADR 1037 amendment 1: K1, K2, K3 and Z1 on the page of X1, the style read from its first `<style>` to its `</style>`.
#[test]
fn k1_k2_k3_z1_a1_the_page_carries_the_studio_fonts_as_data() {
    let dir = f994("ka1");
    let mut c = Mcp::start(&["--project", &dir.display().to_string()]);
    let r = ok(&c.call("export_view", json!({"view": x1(), "reason": "F-994"})));
    let page = std::fs::read_to_string(dir.join(r["path"].as_str().unwrap())).unwrap();
    drop(c);
    let fonts_dir = repo().join("apps/studio-web/src/renderer/canvas/export-fonts");

    // K1: the faces of the page against the files the Studio's build wrote
    let at = page.find("<style>").unwrap() + "<style>".len();
    let style = &page[at..at + page[at..].find("</style>").unwrap()];
    let from = style
        .find(FONTS_HEAD)
        .expect("K1: the font faces' head line in the style");
    let faces_css = &style[from..];
    let page_rules = rules(faces_css);
    let file_rules: BTreeMap<String, Rule> = rules(&std::fs::read_to_string(fonts_dir.join("archivo.css")).unwrap())
        .into_iter()
        .map(|r| (r.name.clone(), r))
        .collect();
    let mut on_disk: Vec<String> = std::fs::read_dir(&fonts_dir)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with(".woff2"))
        .collect();
    on_disk.sort();
    let mut named = Vec::new();
    let mut held = 0;
    let mut weights = BTreeMap::new();
    let mut payload_bytes = 0usize;
    for pr in &page_rules {
        let file = format!("{}.woff2", pr.name);
        let src = pr.decl.get("src").cloned().unwrap_or_default();
        let b64 = src
            .strip_prefix("url(data:font/woff2;base64,")
            .and_then(|s| s.strip_suffix(") format('woff2')"));
        let bytes = b64.map(unbase64);
        let disk = std::fs::read(fonts_dir.join(&file)).ok();
        let fr = file_rules.get(&pr.name);
        let same_bytes = bytes.is_some() && disk.is_some() && bytes == disk;
        let w = pr.decl.get("font-weight").cloned().unwrap_or_default();
        let same_decl = fr.is_some_and(|fr| {
            fr.decl.get("font-weight") == Some(&w)
                && fr.decl.get("unicode-range") == pr.decl.get("unicode-range")
                && fr.decl.get("font-style") == pr.decl.get("font-style")
        });
        let ok = pr.decl.get("font-family").map(String::as_str) == Some("'Archivo'")
            && pr.decl.get("font-style").map(String::as_str) == Some("normal")
            && ["400", "500", "700"].contains(&w.as_str())
            && same_bytes
            && same_decl;
        payload_bytes += b64.map_or(0, str::len);
        eprintln!(
            "K1 {file}: weight {w}, {} bytes decoded against {} on disk, bytes equal {same_bytes}, weight and range as archivo.css {same_decl}: {}",
            bytes.as_ref().map_or(0, Vec::len),
            disk.as_ref().map_or(0, Vec::len),
            if ok { "held" } else { "MISS" }
        );
        if ok {
            held += 1;
            *weights.entry(w).or_insert(0) += 1;
        }
        named.push(file);
    }
    named.sort();
    eprintln!(
        "K1: {held} of {} rules held; weights {weights:?}; named {named:?}; folder {on_disk:?}",
        page_rules.len()
    );

    // K2: nothing outside the page; fonts from data: only
    let refs = page_references(&page);
    let csp_meta = format!("<meta http-equiv=\"Content-Security-Policy\" content=\"{CSP}\">");
    let has_csp = page.contains(&csp_meta);
    let control = page_references("@font-face { src: url(./archivo-latin-400-normal.woff2) format('woff2'); }");
    eprintln!("K2: references {refs:?}; CSP meta {has_csp}; control found {control:?}");

    // K3: the licence
    let open = "<details class=\"xv-audit xv-fonts\"><summary>Fonts</summary><pre>";
    let n_details = page.matches(open).count();
    let licence = page
        .split(open)
        .nth(1)
        .and_then(|s| s.split("</pre></details>").next())
        .map(|s| {
            s.replace("&#58;", ":")
                .replace("&quot;", "\"")
                .replace("&#39;", "'")
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&amp;", "&")
        })
        .unwrap_or_default();
    let want = std::fs::read_to_string(fonts_dir.join("LICENSE")).unwrap();
    eprintln!(
        "K3: {n_details} details.xv-fonts; licence {} bytes against LICENSE {} bytes, equal {}",
        licence.len(),
        want.len(),
        licence == want
    );

    // Z1
    eprintln!(
        "Z1: page {} bytes (reply {}); font faces {} bytes of which base64 {}; the licence's details {} bytes",
        page.len(),
        r["bytes"],
        faces_css.len(),
        payload_bytes,
        page.split(open)
            .nth(1)
            .and_then(|s| s.split("</details>").next())
            .map_or(0, |s| s.len() + open.len() + "</details>".len())
    );
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());

    assert_eq!(page_rules.len(), 9, "K1: the rules");
    assert_eq!(held, 9, "K1: the rules held");
    assert_eq!(named, on_disk, "K1: the files named are the folder's");
    assert!(refs.is_empty(), "K2: {refs:?}");
    assert!(has_csp, "K2: the CSP meta {csp_meta}");
    assert!(!control.is_empty(), "K2: the control");
    assert_eq!(n_details, 1, "K3: details.xv-fonts");
    assert_eq!(licence, want, "K3: the licence");
}
