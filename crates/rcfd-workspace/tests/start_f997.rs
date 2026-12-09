//! ADR 0865 (F-997): the Windows start with a handle list, its command line and its unsafe surface.
//! * Q1: `sys::windows_command_line` gives the lines derived by hand from std's quoting (ADR 0865 design Q), on every
//!   platform.
//! * Q2 (Windows): this test binary started through `sys::spawn_detached_env` and through std's `Command` with the same
//!   arguments reads the same arguments, equal to the inputs; the started helper's exit, read through
//!   `Started::try_wait`, is 0. The helper is `q2_helper_writes_its_arguments`, which does nothing without its
//!   environment.
//! * U1: the unsafe code of `rcfd-runner` is the registered surface alone, in `src/sys/win_start.rs`, and the crate's
//!   lint table copies the workspace's with `unsafe_code = "deny"`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const PROGRAM: &str = r"C:\x y\r.exe";

/// The arguments and expected lines of ADR 0865 design Q (the text after the program's quoted part).
fn q1_cases() -> Vec<(&'static str, Vec<String>, String)> {
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    vec![
        ("Q1.1", s(&[]), String::new()),
        (
            "Q1.2",
            s(&["serve", "--project", r"C:\p q\r"]),
            r#" serve --project "C:\p q\r""#.into(),
        ),
        ("Q1.3", s(&[""]), r#" """#.into()),
        ("Q1.4", s(&[r#"a"b"#]), r#" a\"b"#.into()),
        ("Q1.5", s(&[r#"a\\"b"#]), r#" a\\\\\"b"#.into()),
        ("Q1.6", s(&[r"a b\"]), r#" "a b\\""#.into()),
        ("Q1.7", s(&["t\th"]), " \"t\th\"".into()),
        ("Q1.8", s(&[r"a\b"]), r" a\b".into()),
        ("Q1.9", s(&["ü ñ"]), " \"ü ñ\"".into()),
        ("Q1.10", s(&[r"\\s\share\"]), r" \\s\share\".into()),
        ("Q1.11", s(&[r#"x "y z" \"#]), r#" "x \"y z\" \\""#.into()),
    ]
}

/// ADR 0865 Q1.
#[test]
fn q1_the_command_line_is_quoted_as_std_quotes_it() {
    let mut wrong = Vec::new();
    for (id, args, tail) in q1_cases() {
        let got = rcfd_workspace::runner::sys::windows_command_line(PROGRAM, &args);
        let want = format!("\"{PROGRAM}\"{tail}");
        eprintln!("{id}: {args:?} -> {got}");
        if got != want {
            wrong.push(format!("{id}: got {got:?}, want {want:?}"));
        }
    }
    eprintln!("Q1: {} cases, wrong {wrong:?}", q1_cases().len());
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Helper of Q2, not a check: writes its arguments (after the program) as JSON to the file `RCFD_Q2_OUT` names.
#[test]
#[ignore = "helper process of ADR 0865 Q2"]
fn q2_helper_writes_its_arguments() {
    if let Some(out) = std::env::var_os("RCFD_Q2_OUT") {
        let args: Vec<String> = std::env::args_os()
            .skip(1)
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        std::fs::write(out, serde_json::to_string(&args).unwrap()).unwrap();
    }
}

/// ADR 0865 Q2.
#[cfg(windows)]
#[test]
fn q2_a_started_process_reads_the_arguments_std_would_give_it() {
    use rcfd_workspace::runner::sys::{self, Stream};
    use std::time::{Duration, Instant};
    let dir = std::env::temp_dir().join(format!("rcfd_runner_q2_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let exe = std::env::current_exe().unwrap();
    let mut args: Vec<String> = ["--exact", "q2_helper_writes_its_arguments", "--ignored", "--nocapture"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    for (id, a, _) in q1_cases() {
        if id != "Q1.1" && id != "Q1.2" {
            args.extend(a);
        }
    }
    let read = |p: &Path| -> Option<Vec<String>> { serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok() };

    let mine = dir.join("mine.json");
    let file = |n: &str| Stream::File(std::fs::File::create(dir.join(n)).unwrap());
    let mut child = sys::spawn_detached_env(
        &exe,
        &args,
        file("out.txt"),
        file("err.txt"),
        &[("RCFD_Q2_OUT", Some(mine.display().to_string()))],
    )
    .expect("the helper starts");
    let t0 = Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait().unwrap() {
            break Some(s);
        }
        if t0.elapsed() > Duration::from_secs(30) {
            break None;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    if status.is_none() {
        sys::kill(child.id());
    }

    let theirs = dir.join("std.json");
    let std_status = std::process::Command::new(&exe)
        .args(&args)
        .env("RCFD_Q2_OUT", &theirs)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    let (got, std_got) = (read(&mine), read(&theirs));
    eprintln!(
        "Q2: pid {}, exit {status:?} after {:?} (std's start: {std_status}); arguments read: through the start {got:?}, \
         through std {std_got:?}",
        child.id(),
        t0.elapsed()
    );
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        status.is_some_and(|s| s.success()),
        "Q2: the started helper's exit {status:?}"
    );
    assert!(std_status.success(), "set-up: std's start of the helper failed");
    assert_eq!(std_got.as_ref(), Some(&args), "set-up: std's start");
    assert_eq!(got, std_got, "Q2: the start's arguments differ from std's");
}

/// The registered surface (ADR 0865 design): the functions of the module's `extern "system"` block.
const SURFACE: [&str; 7] = [
    "InitializeProcThreadAttributeList",
    "UpdateProcThreadAttribute",
    "DeleteProcThreadAttributeList",
    "CreateProcessW",
    "SetHandleInformation",
    "WaitForSingleObject",
    "GetExitCodeProcess",
];

/// `line` without its comment part and the text of its string literals (a rough cut: enough for this crate's sources).
fn code_of(line: &str) -> String {
    let t = line.trim_start();
    if t.starts_with("//") {
        return String::new();
    }
    let mut out = String::new();
    let mut in_str = false;
    let mut prev = ' ';
    let chars: Vec<char> = line.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        if !in_str && c == '/' && chars.get(i + 1) == Some(&'/') {
            break;
        }
        if c == '"' && prev != '\\' {
            in_str = !in_str;
        } else if !in_str {
            out.push(c);
        }
        prev = c;
    }
    out
}

fn has_word(code: &str, w: &str) -> bool {
    code.match_indices(w).any(|(i, _)| {
        let before = code[..i].chars().last();
        let after = code[i + w.len()..].chars().next();
        let id = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
        !id(before) && !id(after)
    })
}

/// Lines (1-based) of `text` whose code holds the word `word`.
fn word_lines(text: &str, word: &str) -> Vec<usize> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| has_word(&code_of(l), word))
        .map(|(i, _)| i + 1)
        .collect()
}

/// Lines (1-based) of `text` with an `unsafe` block whose comment block just above has no `SAFETY:`.
fn undocumented_blocks(text: &str) -> Vec<usize> {
    let lines: Vec<&str> = text.lines().collect();
    let kw = concat!("uns", "afe");
    let mut bad = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let code = code_of(l).replace(' ', "");
        if !code.contains(&format!("{kw}{{")) {
            continue;
        }
        let mut j = i;
        let mut documented = false;
        while j > 0 && lines[j - 1].trim_start().starts_with("//") {
            j -= 1;
            documented |= lines[j].contains("SAFETY:");
        }
        if !documented {
            bad.push(i + 1);
        }
    }
    bad
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// ADR 0865 U1.
#[test]
fn u1_the_unsafe_code_is_the_registered_surface_in_one_module() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let module = root.join("src").join("runner").join("sys").join("win_start.rs");
    let kw = concat!("uns", "afe");
    let allow = format!("allow({kw}_code)");
    let mut files = Vec::new();
    rs_files(&root.join("src"), &mut files);
    rs_files(&root.join("tests"), &mut files);
    let mut outside = Vec::new();
    let mut allows = Vec::new();
    for f in &files {
        let text = std::fs::read_to_string(f).unwrap();
        for n in word_lines(&text, kw) {
            if f != &module {
                outside.push(format!("{}:{n}", f.display()));
            }
        }
        for (i, l) in text.lines().enumerate() {
            if code_of(l).replace(' ', "").contains(&allow) {
                allows.push((f.clone(), i + 1, l.trim().to_string()));
            }
        }
    }
    let text = std::fs::read_to_string(&module).unwrap();
    let start = text.find("extern \"system\" {").expect("the module's extern block");
    let end = start + text[start..].find("\n}").unwrap();
    let declared: BTreeSet<String> = text[start..end]
        .lines()
        .filter_map(|l| l.trim().strip_prefix("fn "))
        .map(|l| l.split('(').next().unwrap().to_string())
        .collect();
    let surface: BTreeSet<String> = SURFACE.iter().map(|s| s.to_string()).collect();
    let blocks = text
        .lines()
        .filter(|l| code_of(l).replace(' ', "").contains(&format!("{kw}{{")))
        .count();
    let undocumented = undocumented_blocks(&text);

    let manifest: toml::Value = toml::from_str(&std::fs::read_to_string(root.join("Cargo.toml")).unwrap()).unwrap();
    let workspace: toml::Value =
        toml::from_str(&std::fs::read_to_string(root.join("../../Cargo.toml")).unwrap()).unwrap();
    let lints = &manifest["lints"];
    let mut lint_wrong = Vec::new();
    if lints.get("workspace").is_some() {
        lint_wrong.push("[lints] workspace".to_string());
    }
    if lints["rust"]
        .get(format!("{kw}_code").as_str())
        .and_then(|v| v.as_str())
        != Some("deny")
    {
        lint_wrong.push(format!("{kw}_code is not deny"));
    }
    for table in ["rust", "clippy"] {
        for (k, v) in workspace["workspace"]["lints"][table].as_table().unwrap() {
            if k != &format!("{kw}_code") && lints[table].get(k.as_str()) != Some(v) {
                lint_wrong.push(format!("{table}.{k}"));
            }
        }
    }
    eprintln!(
        "U1: {} files; the word outside the module {outside:?}; allows {allows:?}; declared {declared:?}; {blocks} blocks \
         in the module, undocumented {undocumented:?}; lint entries wrong {lint_wrong:?}",
        files.len()
    );
    assert!(files.len() > 20, "set-up: too few files under {}", root.display());
    assert!(outside.is_empty(), "U1: {kw} outside the module: {outside:?}");
    assert!(
        allows.len() == 1 && allows[0].0 == module && allows[0].2 == format!("#![{allow}]"),
        "U1: allows {allows:?}"
    );
    assert_eq!(declared, surface, "U1: the declared functions");
    assert!(
        blocks > 0 && undocumented.is_empty(),
        "U1: undocumented blocks {undocumented:?}"
    );
    assert!(lint_wrong.is_empty(), "U1: lint table {lint_wrong:?}");
    // negative control: the scanner finds a block and an undocumented one in another text, and skips comments and
    // strings
    let sample = format!("fn f() {{\n    // {kw} in a comment\n    let s = \"{kw}\";\n    {kw} {{ g() }}\n}}\n");
    assert_eq!(word_lines(&sample, kw), [4]);
    assert_eq!(undocumented_blocks(&sample), [4]);
    let documented = format!("fn f() {{\n    // SAFETY: none needed.\n    {kw} {{ g() }}\n}}\n");
    assert!(undocumented_blocks(&documented).is_empty());
}
