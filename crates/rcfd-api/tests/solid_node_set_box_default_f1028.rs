//! F-1028 (ADR 1001): K2'', the check that `by = "box"` gives what a node set without `by` gives, on the nine files of
//! `tests/solid_cases/`, without depending on a line number of any source file. Diagnostics are compared by path and
//! message, and their lines through the shift of the inserted lines, which the test reads from the two texts it makes.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run, SolidCase};
use serde_json::Value;
use std::path::{Path, PathBuf};

fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn here() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn is_header(l: &str) -> bool {
    l.trim_start().starts_with("[node_sets.")
}

/// The node sets of the built model, by name.
type Sets = Vec<(String, Vec<usize>)>;

/// How a text ends: the report (its JSON text, `outputs` removed) or the diagnostics of read, build or run.
#[derive(Debug)]
enum Outcome {
    Report(String),
    Refused(Vec<Diagnostic>),
}

fn outcome(text: &str, dir: &Path) -> (Outcome, Sets) {
    let case = match SolidCase::parse_toml_in(text, dir) {
        Ok(c) => c,
        Err(e) => return (Outcome::Refused(e), Vec::new()),
    };
    let s = match case.build() {
        Ok(s) => s,
        Err(e) => return (Outcome::Refused(e), Vec::new()),
    };
    let mesh = s.model.mesh();
    let sets = mesh
        .node_set_names()
        .map(|n| (n.to_string(), mesh.node_set(n).unwrap().to_vec()))
        .collect();
    match run(s) {
        Ok(r) => {
            let mut rep = r.report.clone();
            if let Value::Object(m) = &mut rep {
                m.remove("outputs");
            }
            (Outcome::Report(serde_json::to_string(&rep).unwrap()), sets)
        }
        Err(e) => (Outcome::Refused(e), sets),
    }
}

fn digest(o: &Outcome) -> u64 {
    match o {
        Outcome::Report(t) => fnv(t.bytes()),
        Outcome::Refused(e) => fnv(format!("{e:?}").into_bytes()),
    }
}

/// K2'' as registered (ADR 1001). Missed in its one run on a00b5b72 on its set-up condition: 16 insertions in 7 files
/// against the registered 14 in 7 (the registration's count was wrong: 4 in `box_exact_bounds` and 2 in each of six
/// files); the comparison itself gave 9 of 9 equal in (a), (b) and (c). Kept as the record with its limits.
#[test]
#[ignore = "known miss of ADR 1001 K2'': set-up 16 insertions against the registered 14; comparison 9 of 9 equal"]
fn k2b_box_by_default_without_line_numbers_known_miss() {
    let dir = here().join("tests/solid_cases");
    let mut files: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".toml"))
        .collect();
    files.sort();
    let (mut equal, mut inserted, mut with_sets, mut by_read) = (0, 0, 0, true);
    for f in &files {
        let text = std::fs::read_to_string(dir.join(f)).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        // Header lines of O (1-based); shift(L) = L + the headers above L.
        let headers: Vec<usize> = lines
            .iter()
            .enumerate()
            .filter(|(_, l)| is_header(l))
            .map(|(i, _)| i + 1)
            .collect();
        let shift = |l: usize| l + headers.iter().filter(|&&h| h < l).count();
        let with: String = lines
            .iter()
            .flat_map(|l| {
                if is_header(l) {
                    vec![l.to_string(), "by = \"box\"".to_string()]
                } else {
                    vec![l.to_string()]
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        inserted += headers.len();
        with_sets += usize::from(!headers.is_empty());
        let raw: toml::Value = toml::from_str(&with).unwrap();
        if let Some(t) = raw.get("node_sets").and_then(toml::Value::as_table) {
            by_read &= t
                .values()
                .all(|s| s.get("by").and_then(toml::Value::as_str) == Some("box"));
        }
        let (a, sa) = outcome(&text, &dir);
        let (b, sb) = outcome(&with, &dir);
        let sets_equal = sa == sb && !sa.is_empty();
        let (ends_equal, lines_equal) = match (&a, &b) {
            (Outcome::Report(x), Outcome::Report(y)) => (x == y, true),
            (Outcome::Refused(x), Outcome::Refused(y)) => {
                let pm = |e: &[Diagnostic]| {
                    e.iter()
                        .map(|d| (d.path.clone(), d.message.clone()))
                        .collect::<Vec<_>>()
                };
                let lines_ok = x.len() == y.len() && x.iter().zip(y).all(|(d, e)| d.line.map(shift) == e.line);
                (pm(x) == pm(y), lines_ok)
            }
            _ => (false, false),
        };
        let same = sets_equal && ends_equal && lines_equal;
        let lines_shown = match (&a, &b) {
            (Outcome::Refused(x), Outcome::Refused(y)) => format!(
                ", lines {:?} / {:?}",
                x.iter().map(|d| d.line).collect::<Vec<_>>(),
                y.iter().map(|d| d.line).collect::<Vec<_>>()
            ),
            _ => String::new(),
        };
        println!(
            "K2'' {f}: {} insertions; {} digest {:#018x} / {:#018x}{lines_shown}; {} node sets; (a) {sets_equal} (b) {ends_equal} (c) {lines_equal}: {}",
            headers.len(),
            if matches!(a, Outcome::Report(_)) { "report" } else { "refused" },
            digest(&a),
            digest(&b),
            sa.len(),
            if same { "equal" } else { "DIFFERENT" }
        );
        equal += usize::from(same);
    }
    let setup = inserted == 14 && with_sets == 7 && by_read;
    println!(
        "K2'' set-up: {inserted} insertions in {with_sets} files (14 in 7), by = \"box\" read in every inserted set: {by_read}: {}",
        if setup { "met" } else { "MISSED" }
    );
    let ok = equal == 9 && files.len() == 9;
    println!(
        "K2'' by = box gives the same sets, outcome and shifted lines: {equal} of {}: {}",
        files.len(),
        if ok { "met" } else { "MISSED" }
    );
    assert!(setup && ok, "K2'': set-up {setup}, {equal} of {} equal", files.len());
}
