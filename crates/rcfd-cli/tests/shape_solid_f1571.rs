//! F-1571 (ADR 1675, amendment 3): `rcfd shape` on a solid case and its result. V19 the growth of the bore of a ring under
//! pressure against the displacements in the `.vtu`. V20 `inspect_mesh` with `shape` gives the numbers of the command.

use rcfd_io::named_surface::displacement;
use rcfd_io::vtk::read_point_array;
use rcfd_project::Project;
use rcfd_workspace::Workspace;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;

/// A ring of bore 0.04 and wall 0.02 of Hex20 elements, held at one end, under pressure in its bore. The box closes on
/// itself at the plane y = 0, whose two sides stay in it.
const RING: &str = r#"title = "ring under pressure in its bore"
[mesh]
source = "generator"
generator = "box"
element = "hex8"
origin = [0.02, 0.0, 0.0]
lengths = [0.02, 6.283185307179586, 0.025]
divisions = [3, 48, 2]
[mesh_map]
kind = "polar"
hex20 = true
[materials.steel]
youngs_modulus = 2.0e11
poisson_ratio = 0.3
[constraints.zmin]
set = "zmin"
components = ["x", "y", "z"]
[constraints.seam_a]
set = "ymin"
components = ["y"]
[constraints.seam_b]
set = "ymax"
components = ["y"]
[loads.p]
kind = "pressure"
set = "xmin"
pressure = 1.0e6
"#;

fn rcfd(args: &[&str]) -> Vec<u8> {
    let out = Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap();
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{args:?}: {said}");
    out.stdout
}

fn shape(args: &[&str]) -> Value {
    serde_json::from_slice(&rcfd(&[&["shape"], args, &["--json"]].concat())).unwrap()
}

/// A project with the ring, its result in `out/`.
fn ring(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("shape_solid_f1571_{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, name, "test").unwrap();
    std::fs::write(dir.join("cases/ring.toml"), RING).unwrap();
    std::fs::create_dir_all(dir.join("out")).unwrap();
    rcfd(&["solid", &text(&dir, "cases/ring.toml"), "--out", &text(&dir, "out")]);
    dir
}

fn text(dir: &Path, file: &str) -> String {
    dir.join(file).to_string_lossy().into_owned()
}

/// The bore's sections as (height, diameter), upwards.
fn sections(r: &Value) -> Vec<(f64, f64)> {
    let s = r["round"][0]["sections"].as_array().unwrap();
    let mut s: Vec<(f64, f64)> = s
        .iter()
        .map(|s| (s["centre"][2].as_f64().unwrap(), s["diameter"].as_f64().unwrap()))
        .collect();
    s.sort_by(|a, b| a.0.total_cmp(&b.0));
    s
}

#[test]
fn v19_the_bore_of_a_ring_under_pressure_grows_by_the_displacement() {
    let dir = ring("v19");
    let case = text(&dir, "cases/ring.toml");
    let result = text(&dir, "out/result.vtu");
    // the two sides of the seam differ in their last digits
    let opts = [
        &case,
        "--unit",
        "m",
        "--weld",
        "1e-9",
        "--round",
        "xmin",
        "--sections",
        "5",
    ];
    let before = sections(&shape(&opts));
    let after = sections(&shape(&[&opts[..], &["--result", &result]].concat()));
    assert_eq!((before.len(), after.len()), (5, 5), "one ring of nodes in each section");

    let vtu = std::fs::read_to_string(&result).unwrap();
    let u = displacement(&vtu).unwrap();
    let points = points(&vtu);
    assert_eq!(points.len(), u.len());
    assert!(read_point_array(&vtu, "no such array").is_err());
    let mut largest = 0.0f64;
    let mut rows = Vec::new();
    for (k, (b, a)) in before.iter().zip(&after).enumerate() {
        let height = 0.025 * k as f64 / 4.0;
        // the nodes of the seam are there twice, each with half a share
        let (mut sum, mut shares) = (0.0, 0.0);
        for (p, u) in points.chunks_exact(3).zip(u.chunks_exact(3)) {
            let r = p[0].hypot(p[1]);
            if (r - 0.02).abs() < 1e-9 && (p[2] - height).abs() < 1e-9 {
                let share = if p[1].abs() < 1e-12 && p[0] > 0.0 { 0.5 } else { 1.0 };
                sum += share * (u[0] * p[0] + u[1] * p[1]) / r;
                shares += share;
            }
        }
        assert!(shares == 48.0 || shares == 96.0, "{shares} nodes at {height}");
        let (growth, exact) = (a.1 - b.1, 2.0 * sum / shares);
        println!("V19 height {height}: diameter {} grows by {growth}, nodes {exact}", b.1);
        largest = largest.max(exact.abs());
        rows.push((growth, exact));
    }
    assert!(largest > 1e-8, "the pressure widens the bore: {largest}");
    for (growth, exact) in rows {
        assert!((growth - exact).abs() <= 0.01 * largest, "{growth} against {exact}");
    }
}

/// The points of a `.vtu`.
fn points(vtu: &str) -> Vec<f64> {
    let (_, t) = vtu.split_once("<Points>").unwrap();
    let (t, _) = t.split_once("</DataArray>").unwrap();
    let (_, t) = t.split_once("<DataArray").unwrap();
    let (_, t) = t.split_once('>').unwrap();
    t.split_ascii_whitespace().map(|v| v.parse().unwrap()).collect()
}

const CAVITY: &str = "[mesh]\ngenerator = \"cavity_2d\"\nnx = 8\nny = 8\n[physics]\nnu = 0.01\n[boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\nvelocity = \"fixed\"\n";

const TETRA: &str = "v 0 0 0\nv 9 0 0\nv 0 9 0\nv 0 0 9\no floor\nf 1 3 2\no walls\nf 1 2 4\nf 1 4 3\nf 2 3 4\n";

#[test]
fn v20_the_tool_gives_the_numbers_of_the_command() {
    let dir = ring("v20");
    std::fs::write(dir.join("part.obj"), TETRA).unwrap();
    std::fs::write(dir.join("cases/cavity.toml"), CAVITY).unwrap();
    let tool = Workspace::open(&dir).unwrap();
    let ask = |args: Value| {
        tool.inspect_mesh(&args)
            .unwrap_or_else(|e| panic!("{args}: {}", e.message))
    };
    let same = |tool: Value, mut command: Value, file: &str| {
        // through its text, as the command's
        let mut tool: Value = serde_json::from_str(&tool.to_string()).unwrap();
        let regions = command["regions"].as_array().unwrap().len();
        assert_eq!(tool["file"], file);
        let o = tool.as_object_mut().unwrap();
        assert_eq!(o.remove("regions_total").unwrap(), json!(regions));
        assert_eq!(o.remove("offset").unwrap(), json!(0));
        assert_eq!(o.remove("next_offset").unwrap(), Value::Null);
        for v in [&mut tool, &mut command] {
            v.as_object_mut().unwrap().remove("file");
        }
        assert_eq!(tool, command, "{file}");
    };
    let part = text(&dir, "part.obj");
    let pull = [
        &part,
        "--unit",
        "mm",
        "--pull",
        "0,0,1",
        "--within",
        "3",
        "--between",
        "floor,walls",
    ];
    let wanted = json!({"unit": "mm", "pull": [0, 0, 1], "within": 3, "between": [["floor", "walls"]]});
    same(
        ask(json!({"path": "part.obj", "shape": wanted})),
        shape(&pull),
        "part.obj",
    );
    let cavity = text(&dir, "cases/cavity.toml");
    same(
        ask(json!({"case": "cases/cavity.toml", "shape": {"unit": "m"}})),
        shape(&[&cavity, "--unit", "m"]),
        "cases/cavity.toml",
    );
    let (case, result) = (text(&dir, "cases/ring.toml"), text(&dir, "out/result.vtu"));
    let wanted = json!({"unit": "m", "weld": 1e-9, "round": ["xmin"], "sections": 5, "result": "out/result.vtu"});
    let opts = [
        &case,
        "--unit",
        "m",
        "--weld",
        "1e-9",
        "--round",
        "xmin",
        "--sections",
        "5",
        "--result",
        &result,
    ];
    same(
        ask(json!({"case": "cases/ring.toml", "shape": wanted})),
        shape(&opts),
        "cases/ring.toml",
    );
    // one region at a time gives the same regions
    let whole = ask(json!({"path": "part.obj", "shape": {"unit": "mm"}}));
    let second = ask(json!({"path": "part.obj", "shape": {"unit": "mm"}, "offset": 1, "limit": 1}));
    assert_eq!(second["regions"][0], whole["regions"][1]);
    let first = ask(json!({"path": "part.obj", "shape": {"unit": "mm"}, "limit": 1}));
    assert_eq!((&first["next_offset"], &first["regions_total"]), (&json!(1), &json!(2)));
}
