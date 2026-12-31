//! F-1663 (ADR 1745, addendum 2): a layout and a growing surface beside the memory limit (F-1668), the stop file (F-1661) and
//! the contacts of the other solid work. J1: a layout under `--max-memory`, stopped and continued; J2: its memory is that of
//! its own solver; J3 and J4: what is refused.

use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const LAYOUT: &str = "[layout]\nvolume_share = 0.4\nsmallest_wall = 0.003\nrounds = 40\n";

fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1663-joint").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A block of cells of 1 mm, held at one end and loaded at the other.
fn block(divisions: [usize; 3], more: &str) -> String {
    let lengths = divisions.map(|n| 0.001 * n as f64);
    format!(
        "[mesh]\nlengths = {lengths:?}\ndivisions = {divisions:?}\n\n\
         [materials.steel]\nyoungs_modulus = 200e9\npoisson_ratio = 0.3\n\n\
         [constraints.wall]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [loads.push]\nkind = \"surface_force\"\nset = \"xmax\"\nforce = [0.0, 0.0, -100.0]\n\n{more}"
    )
}

fn solid(dir: &Path, text: &str, more: &[&str]) -> Command {
    std::fs::write(dir.join("case.toml"), text).unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd"));
    c.current_dir(dir).args(["solid", "case.toml"]).args(more);
    c
}

fn text(o: &Output) -> String {
    let [a, b] = [&o.stdout, &o.stderr].map(|t| String::from_utf8_lossy(t).into_owned());
    a + &b
}

#[test]
fn j1_a_layout_with_a_memory_limit_is_stopped_and_continued() {
    let dir = folder("j1");
    let case = block([24, 12, 12], LAYOUT);
    let limit = ["--json", "--max-memory", "1GB", "--out"];
    let whole = solid(&dir, &case, &[&limit[..], &["whole"]].concat()).output().unwrap();
    assert_eq!(whole.status.code(), Some(0), "{}", text(&whole));

    let args = [&limit[..], &["first", "--stop-file", "stop"]].concat();
    let mut run = solid(&dir, &case, &args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut seen = false;
    for line in BufReader::new(run.stderr.take().unwrap()).lines().map_while(Result::ok) {
        if line.starts_with("layout: round 2 of 40") {
            std::fs::write(dir.join("stop"), "").unwrap();
            seen = true;
        }
    }
    let o = run.wait_with_output().unwrap();
    assert!(seen, "no second round");
    let v: Value = serde_json::from_slice(&o.stdout).unwrap();
    let l = &v["report"]["layout"];
    let round = l["rounds"].as_u64().unwrap();
    println!("J1 stopped after round {round}, exit {:?}", o.status.code());
    assert_eq!(o.status.code(), Some(7));
    assert_eq!(
        (&v["ok"], &v["exit_code"], &v["stopped"]),
        (&false.into(), &7.into(), &true.into())
    );
    assert!(l["ended"] == "stopped" && (2..40).contains(&round), "{l}");

    let on = case.replace("rounds = 40", "rounds = 40\ncontinue_from = \"first/layout.state\"");
    let o = solid(&dir, &on, &[&limit[..], &["second"]].concat()).output().unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    for name in ["layout.state", "result.vtu"] {
        let read = |out: &str| std::fs::read(dir.join(out).join(name)).unwrap();
        assert!(
            !read("whole").is_empty() && read("whole") == read("second"),
            "J1 {name}"
        );
        println!("J1 {name}: equal bytes");
    }
}

#[test]
fn j2_the_memory_of_a_layout_is_that_of_its_own_solver() {
    let dir = folder("j2");
    let divisions = [60, 30, 30];
    let check = |more: &str, limit: &str| {
        let o = solid(&dir, &block(divisions, more), &["--check", "--max-memory", limit])
            .output()
            .unwrap();
        println!("J2 {limit}: {:?} {}", o.status.code(), text(&o).trim());
        (o.status.code(), text(&o))
    };
    let (code, said) = check("", "1GB");
    // by the estimate, or by the watch on the memory while the check counts the factor
    let refused = said.contains("does not start") || said.contains("it has ended itself");
    assert!(code == Some(9) && refused, "a direct solve: {said}");
    let (code, said) = check(LAYOUT, "1GB");
    assert_eq!(code, Some(0), "{said}");
    let o = solid(
        &dir,
        &block(divisions, LAYOUT),
        &["--max-memory", "100MB", "--out", "none"],
    )
    .output()
    .unwrap();
    println!("J2 100MB: {:?} {}", o.status.code(), text(&o).trim());
    assert_eq!(o.status.code(), Some(9), "{}", text(&o));
    assert!(!dir.join("none").exists());
}

/// The lines of an invalid case.
fn refused(dir: &Path, case: &str) -> String {
    let o = solid(dir, case, &["--check"]).output().unwrap();
    let t = text(&o);
    println!("{t}");
    assert_eq!(o.status.code(), Some(3), "{t}");
    t
}

fn at(said: &str, key: &str, why: &str) {
    assert!(
        said.lines().any(|l| l.contains(key) && l.contains(why)),
        "{key}: {said}"
    );
}

#[test]
fn j3_a_surface_that_grows_on_a_part_with_contact_is_refused() {
    let body = |name: &str, x: f64| {
        format!("[bodies.{name}]\norigin = [{x}, 0.0, 0.0]\nlengths = [0.01, 0.01, 0.01]\ndivisions = [2, 2, 2]\n\n")
    };
    let case = format!(
        "{}{}[materials.steel]\nyoungs_modulus = 200e9\npoisson_ratio = 0.3\n\n\
         [constraints.wall]\nset = \"a.xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [contacts.c]\nsurfaces = [\"a.xmax\", \"b.xmin\"]\n\n\
         [loads.push]\nkind = \"surface_force\"\nset = \"b.xmax\"\nforce = [-100.0, 0.0, 0.0]\n\n\
         [growth]\nsurface = \"a.zmax\"\n",
        body("a", 0.0),
        body("b", 0.01)
    );
    let said = refused(&folder("j3"), &case);
    for key in ["bodies", "contacts"] {
        at(&said, key, "does not apply with [growth]");
    }
}

#[test]
fn j4_a_layout_and_a_growing_surface_in_one_case_are_refused() {
    let more = format!("{LAYOUT}\n[growth]\nsurface = \"zmax\"\n");
    let said = refused(&folder("j4"), &block([24, 12, 12], &more));
    at(&said, "growth", "does not apply with [layout]");
    at(&said, "layout", "does not apply with [growth]");
}
