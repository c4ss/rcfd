//! F-1571 (ADR 1675, amendments 3 and 4), V21: `inspect_mesh` with `shape` reads only files of the project, and names what
//! is wrong with the request.

mod common;

use common::{call, err_code, ok, project, server};
use rcfd_mcp::policy::Policy;
use serde_json::{json, Value};
use std::path::Path;

const SECRET: &str = "outer-secret-7391";
const TETRA: &str = "v 0 0 0\nv 9 0 0\nv 0 9 0\nv 0 0 9\no floor\nf 1 3 2\no walls\nf 1 2 4\nf 1 4 3\nf 2 3 4\n";

/// The tetrahedron as a glTF with its numbers in the file `uri`.
fn gltf(uri: &str) -> String {
    json!({
        "asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}],
        "nodes": [{"name": "part", "mesh": 0}],
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "indices": 1}]}],
        "accessors": [
            {"bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [0, 0, 0], "max": [9, 9, 9]},
            {"bufferView": 1, "componentType": 5125, "count": 12, "type": "SCALAR"}
        ],
        "bufferViews": [
            {"buffer": 0, "byteOffset": 0, "byteLength": 48},
            {"buffer": 0, "byteOffset": 48, "byteLength": 48}
        ],
        "buffers": [{"byteLength": 96, "uri": uri}]
    })
    .to_string()
}

fn numbers() -> Vec<u8> {
    let points = [[0f32, 0.0, 0.0], [9.0, 0.0, 0.0], [0.0, 9.0, 0.0], [0.0, 0.0, 9.0]];
    let tris = [[0u32, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
    let mut b: Vec<u8> = points.iter().flatten().flat_map(|x| x.to_le_bytes()).collect();
    b.extend(tris.iter().flatten().flat_map(|x| x.to_le_bytes()));
    b
}

fn link(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    return std::os::unix::fs::symlink(target, link).is_ok();
    #[cfg(not(unix))]
    {
        let _ = (target, link);
        false
    }
}

#[test]
fn v21_the_files_named_stay_in_the_project() {
    let dir = project("f1571-files");
    let outer = dir.parent().unwrap();
    std::fs::write(outer.join("outer.obj"), format!("{TETRA}# {SECRET}\n")).unwrap();
    std::fs::write(outer.join("outer.vtu"), SECRET).unwrap();
    std::fs::write(outer.join("outer.bin"), numbers()).unwrap();
    std::fs::create_dir_all(dir.join("parts")).unwrap();
    std::fs::write(dir.join("parts/part.obj"), TETRA).unwrap();
    std::fs::write(dir.join("parts/numbers.bin"), numbers()).unwrap();
    std::fs::write(dir.join("parts/good.gltf"), gltf("numbers.bin")).unwrap();
    std::fs::write(dir.join("parts/up.gltf"), gltf("../../outer.bin")).unwrap();
    let absolute = outer.join("outer.obj").to_string_lossy().into_owned();
    let s = server(&dir, Policy::default());
    let ask = |args: Value| call(&s, "inspect_mesh", args);

    for good in ["parts/part.obj", "parts/good.gltf"] {
        let r = ok(&ask(json!({"path": good, "shape": {"unit": "mm"}})));
        let v = r["total"]["volume"].as_f64().unwrap();
        println!("V21 {good}: volume {v} against 121.5");
        assert!((v / 121.5 - 1.0).abs() <= 1e-9);
    }
    let refused = |what: &str, code: i64, args: Value| {
        let r = ask(args);
        println!("V21 {what}: {r}");
        assert_eq!(err_code(&r), code, "{what}");
        assert!(!r.to_string().contains(SECRET), "{what}");
    };
    let unit = json!({"unit": "mm"});
    refused("path ..", 1004, json!({"path": "../outer.obj", "shape": unit}));
    refused("path absolute", 1004, json!({"path": absolute, "shape": unit}));
    refused("case ..", 1004, json!({"case": "../outer.toml", "shape": unit}));
    let result = |f: &str| json!({"case": "cases/cavity.toml", "shape": {"unit": "mm", "result": f}});
    refused("result ..", 1004, result("../outer.vtu"));
    refused("result absolute", 1004, result(&absolute));
    refused("glTF ..", 1003, json!({"path": "parts/up.gltf", "shape": unit}));

    if link(&outer.join("outer.obj"), &dir.join("parts/link.obj")) {
        assert!(link(&outer.join("outer.vtu"), &dir.join("parts/link.vtu")));
        assert!(link(&outer.join("outer.bin"), &dir.join("parts/link.bin")));
        std::fs::write(dir.join("parts/link.gltf"), gltf("link.bin")).unwrap();
        refused("path link", 1004, json!({"path": "parts/link.obj", "shape": unit}));
        refused("result link", 1004, result("parts/link.vtu"));
        refused("glTF link", 1004, json!({"path": "parts/link.gltf", "shape": unit}));
    } else if cfg!(unix) {
        panic!("no symbolic link could be made");
    }
}

#[test]
fn v21_a_wrong_request_names_its_key() {
    let dir = project("f1571-keys");
    std::fs::write(dir.join("part.obj"), TETRA).unwrap();
    let s = server(&dir, Policy::default());
    let cases = [
        (json!({}), "shape.unit"),
        (json!({"unit": "kg"}), "shape.unit"),
        (json!({"unit": "mm", "puls": [0, 0, 1]}), "shape.puls"),
        (json!({"unit": "mm", "pull": [0, 0, 0]}), "shape.pull"),
        (json!({"unit": "mm", "pull": [0, 1]}), "shape.pull"),
        (json!({"unit": "mm", "within": -1}), "shape.within"),
        (json!({"unit": "mm", "sections": 0}), "shape.sections"),
        (json!({"unit": "mm", "size": 0}), "shape.size"),
        (json!({"unit": "mm", "round": ["lid"]}), "there are: floor, walls"),
        (
            json!({"unit": "mm", "between": [["floor", "lid"]]}),
            "there are: floor, walls",
        ),
        (json!({"unit": "mm", "result": "part.obj"}), "displacement"),
    ];
    for (shape, words) in cases {
        let r = common::rpc_call(&s, "inspect_mesh", json!({"path": "part.obj", "shape": shape}));
        println!("V21 {shape}: {r}");
        let failed = r.get("error").is_some() || r["result"]["isError"] == true;
        assert!(failed && r.to_string().contains(words), "{shape}: {r}");
    }
}

/// A step of 2 x 1 x 1 whose upper half is set back by 0.05 has one ledge (F-1765, ADR 1821): with `size` the tool names it, as
/// `rcfd shape --size` does, and the rest of the answer stays.
#[test]
fn v26_narrow_places_for_a_cell_size() {
    let dir = project("f1571-narrow");
    let p = [[0.0, 0.0], [2.0, 0.0], [2.0, 0.5], [1.95, 0.5], [1.95, 1.0], [0.0, 1.0]];
    let n = p.len();
    let mut step = String::new();
    for z in [0, 1] {
        for [x, y] in p {
            step += &format!("v {x} {y} {z}\n");
        }
    }
    step += "o ends\n";
    for i in 2..n {
        step += &format!("f 1 {} {i}\nf {} {} {}\n", i + 1, n + 1, n + i, n + i + 1);
    }
    step += "o sides\n";
    for i in 1..=n {
        let j = i % n + 1;
        step += &format!("f {i} {j} {}\nf {i} {} {}\n", n + j, n + j, n + i);
    }
    std::fs::write(dir.join("step.obj"), step).unwrap();
    let s = server(&dir, Policy::default());
    let ask = |shape: Value| ok(&call(&s, "inspect_mesh", json!({"path": "step.obj", "shape": shape})));
    let plain = ask(json!({"unit": "mm"}));
    let mut with = ask(json!({"unit": "mm", "size": 0.25}));
    let narrow = with.as_object_mut().unwrap().remove("narrow").unwrap();
    println!("V26 {narrow}");
    assert_eq!(plain, with);
    assert_eq!((&narrow["total"], &narrow["size"]), (&json!(1), &json!(0.25)));
    let place = &narrow["places"][0];
    assert_eq!((&place["kind"], &place["groups"]), (&json!("ledge"), &json!(["sides"])));
    assert!((place["width"].as_f64().unwrap() - 0.05).abs() < 1e-9);
}
