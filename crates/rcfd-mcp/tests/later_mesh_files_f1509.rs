//! F-1509, ADR 1673 amendment 4, check W5: the project tools refuse a later mesh (`dynamic_mesh.meshes.<name>.file`) outside
//! the project at its key, for its place and not for its content. The file is there each time and is no mesh: a tool that opened
//! it would say so, as `validate_case` does for the same file inside the project. The negative control N5 is the mutation patch
//! beside this file.

mod common;

use common::{call, err_code, ok, project, server};
use rcfd_mcp::policy::Policy;
use rcfd_project::records::hash_bytes;
use serde_json::{json, Value};

const KEY: &str = "dynamic_mesh.meshes.second.file";
const PLACE: &str = "the project folder";
/// The words of the rule for what an entry of `set` or an edit names (F-1603, ADR 1688).
const OUTSIDE: &str = "outside the sandbox";

/// A gas between two walls, one of which moves; at 0.02 s the run changes to the mesh `file`.
fn case(file: &str) -> String {
    let sides = ["ymin", "ymax", "zmin", "zmax"]
        .map(|n| format!("[boundaries.{n}]\nvelocity = \"symmetry\"\n"))
        .concat();
    format!(
        r#"[mesh]
generator = "box_3d"
nx = 6
ny = 3
nz = 3
lx = 0.1
ly = 0.03
lz = 0.03
[fluid]
density = "ideal_gas"
gas_constant = 287.0
gamma = 1.4
mode = "low_mach"
reference_pressure = 1e5
[energy]
enabled = true
relax = 1.0
[initial]
temperature = 300.0
pressure = 1e5
{sides}[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[solver]
algorithm = "pimple"
time_scheme = "euler"
dt = 1e-3
end_time = 0.05
[dynamic_mesh]
enabled = true
deformation = "smoothing"
[dynamic_mesh.wall_motions.left]
patches = ["xmin"]
displacement_expression_x = "0.02 [m] * t / 0.05 [s]"
[dynamic_mesh.meshes.second]
file = "{file}"
time = 0.02
"#
    )
}

/// The refusal of the call: its code. One of its diagnostics is at [`KEY`] and says `place`.
fn refused(what: &str, r: &Value, place: &str) -> i64 {
    let e = &r["structuredContent"]["error"];
    println!("W5 {what}: {e}");
    let found = e["data"]["diagnostics"]
        .as_array()
        .unwrap_or_else(|| panic!("{what}: {r}"));
    let found: Vec<&Value> = found.iter().filter(|d| d["path"] == KEY).collect();
    assert_eq!(found.len(), 1, "{what}: {r}");
    let text = found[0]["message"].as_str().unwrap();
    assert!(text.contains(place), "{what}: {text}");
    err_code(r)
}

#[test]
fn w5_a_later_mesh_outside_the_project_is_refused_at_its_key() {
    let dir = project("f1509-w5");
    let outside = dir.parent().unwrap().join("outside.msh");
    std::fs::write(&outside, "no mesh").unwrap();
    std::fs::create_dir_all(dir.join("meshes")).unwrap();
    std::fs::write(dir.join("meshes/inside.msh"), "no mesh").unwrap();
    let inside = case("../meshes/inside.msh");
    std::fs::write(dir.join("cases/inside.toml"), &inside).unwrap();
    let s = server(&dir, Policy::default());
    let runs = || std::fs::read_dir(dir.join("runs")).map_or(0, |d| d.count());
    let at_key = |name: &str| -> Vec<Value> {
        let v = ok(&call(&s, "validate_case", json!({"case": name})));
        let all = v["diagnostics"].as_array().unwrap().clone();
        all.into_iter().filter(|d| d["path"] == KEY).collect()
    };

    // control: the same file inside the project passes the confinement and is read
    let found = at_key("cases/inside.toml");
    assert_eq!(found.len(), 1, "{found:?}");
    let text = found[0]["message"].as_str().unwrap();
    println!("W5 inside: {text}");
    assert!(!text.contains(PLACE), "{text}");
    ok(&call(&s, "check_case_mesh", json!({"case": "cases/inside.toml"})));

    let absolute = outside.to_string_lossy().replace('\\', "/");
    for (how, file) in [("..", "../../outside.msh"), ("absolute", absolute.as_str())] {
        std::fs::write(dir.join("cases/out.toml"), case(file)).unwrap();
        let found = at_key("cases/out.toml");
        println!("W5 {how}, validate_case: {found:?}");
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0]["severity"], "error");
        let text = found[0]["message"].as_str().unwrap();
        assert!(text.contains(KEY) && text.contains(PLACE), "{text}");

        for tool in ["check_case_mesh", "preview_mesh"] {
            let r = call(&s, tool, json!({"case": "cases/out.toml"}));
            assert_eq!(refused(&format!("{how}, {tool}"), &r, PLACE), 1004);
        }
        let r = call(&s, "start_run", json!({"case": "cases/out.toml"}));
        assert_eq!(refused(&format!("{how}, start_run"), &r, PLACE), 1003);

        // a good place in the file, another one from the caller
        let set = json!([format!("{KEY}=\"{file}\"")]);
        let r = call(&s, "start_run", json!({"case": "cases/inside.toml", "set": set}));
        assert_eq!(refused(&format!("{how}, start_run with set"), &r, OUTSIDE), 1004);
        let mut edit = json!({"path": "cases/inside.toml", "base_hash": hash_bytes(inside.as_bytes()), "set": {}});
        edit["set"][KEY] = json!(file);
        let r = call(&s, "edit_case", edit);
        assert_eq!(refused(&format!("{how}, edit_case"), &r, OUTSIDE), 1004);
        let now = std::fs::read_to_string(dir.join("cases/inside.toml")).unwrap();
        assert_eq!(now, inside, "{how}: edit_case wrote");
        assert_eq!(runs(), 0, "{how}: a run was queued");
    }
}
