//! ADR 1809 (F-1753): `edit_case` adds tables and named entries, leaves every other line of the file as it is, and a
//! refusal names only the settings that cannot be written.

use rcfd_project::records::hash_bytes;
use rcfd_project::Project;
use rcfd_workspace::journal::Actor;
use rcfd_workspace::{person, Answer, RpcError, Workspace};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;

const CASE: &str = "cases/a.toml";

const FLOW: &str = r#"# a box with a moving lid
title = "box" # short

[mesh]
generator = "cavity_2d"
nx = 16
ny = 16

[physics]
nu = 0.01

[boundaries.lid] # moves
velocity = "fixed"
velocity_value = [
  1.0, # along x
  0.0,
  0.0,
]

[boundaries.walls]
velocity = "fixed"

[reports.lid_drag]
type = "force"
patch = "lid"
direction = [1.0, 0.0, 0.0]

# ---- numerics
[solver]
algorithm = "simplec"
convection = "upwind"
max_iterations = 600 # enough
"#;

const SOLID: &str = r#"# a bar
title = "bar"

[mesh]
element = "hex8"
lengths = [2.0, 0.5, 0.5]
divisions = [4, 1, 1]

[materials.steel]
youngs_modulus = "200 GPa" # from the data sheet
poisson_ratio = 0.3

# held at the wall
[constraints.clamp]
set = "xmin"
components = ["x", "y", "z"]

# what pulls
[loads.tip]
kind = "traction"
set = "xmax"
traction = [0.0, 0.0, -1.0e5] # down
"#;

struct Bench {
    dir: PathBuf,
    ws: Workspace,
}

impl Bench {
    fn new(name: &str, case: &str) -> Bench {
        let dir = std::env::temp_dir().join(format!("rcfd-ws-f1753-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Project::create(&dir, name, "test").unwrap();
        std::fs::create_dir_all(dir.join("cases")).unwrap();
        std::fs::write(dir.join(CASE), case).unwrap();
        let ws = Workspace::open(&dir).unwrap();
        Bench { dir, ws }
    }

    fn text(&self) -> String {
        std::fs::read_to_string(self.dir.join(CASE)).unwrap()
    }

    fn by(&self, ws: &Workspace, set: &Value) -> Result<Value, RpcError> {
        let args = json!({"path": CASE, "base_hash": hash_bytes(self.text().as_bytes()), "set": set});
        match ws.call("edit_case", &args).expect("a workspace command") {
            Ok(Answer::Value(v)) => Ok(v),
            Ok(other) => panic!("not a value: {other:?}"),
            Err(e) => Err(e),
        }
    }

    fn edit(&self, set: Value) -> Value {
        self.by(&self.ws, &set).unwrap_or_else(|e| panic!("{}", e.message))
    }

    fn files(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let (mut all, mut stack) = (BTreeMap::new(), vec![self.dir.clone()]);
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else {
                    all.insert(p.clone(), std::fs::read(&p).unwrap());
                }
            }
        }
        all
    }

    /// The error of an edit that must be refused and must leave every file as it was.
    fn refused(&self, set: Value) -> RpcError {
        let before = self.files();
        let e = self.by(&self.ws, &set).expect_err("refused");
        assert!(self.files() == before, "a file changed: {}", e.message);
        println!("{}: {}", e.code, e.message);
        assert_eq!(e.code, 1003);
        e
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn names(v: &Value) -> Vec<&str> {
    v.as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect()
}

#[test]
fn a_reports_and_an_optional_table_are_added_in_one_call() {
    let b = Bench::new("a", FLOW);
    let r = b.edit(json!({
        "reports.at_lid": {"direction": [0.0, 1.0, 0.0], "patch": "lid", "type": "force"},
        "reports.at_walls": {"direction": [1.0, 0.0, 0.0], "patch": "walls", "type": "force"},
        "solver.max_iterations": 900,
        "solver.wall_loads": {"stress": "wall_velocity"},
        "title": "box, longer",
    }));
    let want = FLOW
        .replace("\"box\"", "\"box, longer\"")
        .replace("600 # enough", "900 # enough")
        .replace(
            "\n# ---- numerics",
            "\n[reports.at_lid]\ndirection = [0.0, 1.0, 0.0]\npatch = \"lid\"\ntype = \"force\"\n\
             \n[reports.at_walls]\ndirection = [1.0, 0.0, 0.0]\npatch = \"walls\"\ntype = \"force\"\n\
             \n# ---- numerics",
        )
        + "\n[solver.wall_loads]\nstress = \"wall_velocity\"\n";
    assert_eq!(b.text(), want);
    assert_eq!(
        names(&r["new_entries"]),
        [
            "'reports.at_lid' is a new entry; the file has lid_drag",
            "'reports.at_walls' is a new entry; the file has lid_drag"
        ]
    );
    assert_eq!((&r["written"], &r["form"]), (&json!(true), &json!("minimal")));
    assert_eq!(r["new_hash"], hash_bytes(want.as_bytes()));
    // an edit without a new entry says nothing of them
    assert!(b.edit(json!({"title": "box"})).get("new_entries").is_none());
}

#[test]
fn b_the_whole_table_of_reports() {
    let b = Bench::new("b", FLOW);
    let lid = json!({"direction": [1.0, 0.0, 0.0], "patch": "lid", "type": "force"});
    let new = json!({"direction": [0.0, 1.0, 0.0], "patch": "lid", "type": "force"});
    b.edit(json!({"reports": {"lid_drag": lid, "up": new}}));
    let added = "\n[reports.up]\ndirection = [0.0, 1.0, 0.0]\npatch = \"lid\"\ntype = \"force\"\n\n# ---- numerics";
    let want = FLOW.replace("\n# ---- numerics", added);
    assert_eq!(b.text(), want);
    let turned = json!({"direction": [0.0, 0.0, 1.0], "patch": "lid", "type": "force"});
    b.edit(json!({"reports": {"lid_drag": turned, "up": new}}));
    assert_eq!(
        b.text(),
        want.replace("direction = [1.0, 0.0, 0.0]", "direction = [0.0, 0.0, 1.0]")
    );
}

#[test]
fn c_the_fields_one_by_one_give_the_same_file() {
    let (one, all) = (Bench::new("c1", FLOW), Bench::new("c2", FLOW));
    let fields =
        json!({"reports.up.direction": [0.0, 1.0, 0.0], "reports.up.patch": "lid", "reports.up.type": "force"});
    let r = one.edit(fields);
    let s = all.edit(json!({"reports.up": {"direction": [0.0, 1.0, 0.0], "patch": "lid", "type": "force"}}));
    assert_eq!(one.text(), all.text());
    assert_eq!(r["new_entries"], s["new_entries"]);
    assert_eq!(r["new_hash"], s["new_hash"]);
}

#[test]
fn d_a_refusal_names_only_what_cannot_be_written() {
    let b = Bench::new("d", FLOW);
    let e = b
        .refused(json!({"boundaries.lid.velocity_value": [2.0, 0.0, 0.0], "solver.max_iterations": 900, "title": "t"}));
    let data = e.data.as_ref().unwrap();
    assert_eq!(names(&data["settings"]), ["boundaries.lid.velocity_value"]);
    assert_eq!(names(&data["writable"]), ["solver.max_iterations", "title"]);
    let want = "cases/a.toml: edit_case cannot change [\"boundaries.lid.velocity_value\"] in the file's own lines: \
        'boundaries.lid.velocity_value': its value is written over several lines (from line 14); nothing was written, \
        [\"solver.max_iterations\", \"title\"] neither, which can be written: send them without the others, or edit the \
        file by hand";
    assert_eq!(e.message, want);
    // a table that leaves an entry out
    let e = b.refused(json!({"reports": {"up": {"patch": "lid", "type": "force"}}, "title": "t"}));
    assert!(e.message.contains("leaves out 'reports.lid_drag'"), "{}", e.message);
    assert_eq!(names(&e.data.unwrap()["settings"]), ["reports"]);
    // a setting in an inline table
    let b = Bench::new(
        "d2",
        &FLOW
            .replace("[physics]\nnu = 0.01\n", "")
            .replacen("\n\n", "\nphysics = { nu = 0.01 }\n\n", 1),
    );
    let e = b.refused(json!({"physics.nu": 0.02, "title": "t"}));
    let hint = "'physics' is written as one value on line 3; give 'physics' as a whole";
    assert!(e.message.contains(hint), "{}", e.message);
    b.edit(json!({"physics": {"nu": 0.02}}));
    assert!(b.text().contains("\nphysics = { nu = 0.02 }\n"));
}

#[test]
fn e_the_schema_decides_what_can_be_new() {
    let b = Bench::new("e", FLOW);
    for (set, says) in [
        (json!({"reports.up": {"patches": "lid"}}), "unknown setting 'patches'"),
        (
            json!({"reports.up and down": {"patch": "lid"}}),
            "invalid object name 'up and down'",
        ),
        (
            json!({"solver.up": {"patch": "lid"}}),
            "settings path not found: solver.up",
        ),
        (
            json!({"nothing.up": {"patch": "lid"}}),
            "settings path not found: nothing.up",
        ),
    ] {
        let e = b.refused(set);
        assert!(e.message.contains(says), "{}", e.message);
    }
    let e = b.refused(json!({"physics.nu": "thick", "solver.up": 1, "title": "t"}));
    let found = e.data.as_ref().unwrap()["diagnostics"].as_array().unwrap().clone();
    let paths: Vec<&str> = found.iter().map(|d| d["path"].as_str().unwrap()).collect();
    assert_eq!(paths, ["physics.nu", "solver.up"]);
    assert!(!e.message.contains("title"), "{}", e.message);
    // one alone is told as before
    let e = b.refused(json!({"solver.up": 1}));
    let want = "cases/a.toml: solver.up = 1 refused: solver.up: settings path not found: solver.up";
    assert_eq!(e.message, want);
}

#[test]
fn f_a_solid_case_too() {
    let b = Bench::new("f", SOLID);
    let push = json!({"kind": "pressure", "pressure": 1.0e4, "set": "zmax"});
    let r = b.edit(json!({
        "constraints.side": {"components": ["y"], "set": "ymin"},
        "loads.push": push,
        "materials.steel.youngs_modulus": "210 GPa",
    }));
    let want = SOLID.replace("200 GPa", "210 GPa").replace(
        "\n# what pulls",
        "\n[constraints.side]\ncomponents = [\"y\"]\nset = \"ymin\"\n\n# what pulls",
    ) + "\n[loads.push]\nkind = \"pressure\"\npressure = 10000.0\nset = \"zmax\"\n";
    assert_eq!(b.text(), want);
    assert_eq!(
        names(&r["new_entries"]),
        [
            "'constraints.side' is a new entry; the file has clamp",
            "'loads.push' is a new entry; the file has tip"
        ]
    );
    let mut bad = push;
    bad["set"] = json!("nowhere");
    let e = b.refused(json!({"loads.more": bad, "title": "t"}));
    let found = e.data.as_ref().unwrap()["diagnostics"].as_array().unwrap().clone();
    assert!(found.iter().any(|d| d["path"] == "loads.more.set"), "{found:?}");
}

#[test]
fn i_an_unread_change_of_the_person_in_a_solid_case_is_asked_for() {
    let b = Bench::new("i", SOLID);
    let studio = Workspace::open(&b.dir)
        .unwrap()
        .with_actor(Actor::this_process("studio"));
    b.by(&studio, &json!({"materials.steel.poisson_ratio": 0.28})).unwrap();
    let before = b.text();
    let e = b
        .by(&b.ws, &json!({"materials.steel.poisson_ratio": 0.31}))
        .unwrap_err();
    assert_eq!(e.code, person::ASK_PERSON, "{}", e.message);
    assert_eq!(b.text(), before);
    // another setting is not
    b.edit(json!({"title": "bar 2"}));
}
