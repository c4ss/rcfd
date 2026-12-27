//! F-1571 (ADR 1675): the command `rcfd shape`. V11 one part as STL, OBJ and GLB gives the same numbers, a case gives its
//! patches, and the table has the numbers of the JSON. V12 what is refused, with the exit code and the thing named.

use serde_json::Value;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::process::{Command, Output};

/// An angle of two walls of 10, 40 by 40 by 40: corners (x, z), then the ends and sides as triangles.
const CORNERS: [[f64; 2]; 6] = [
    [0.0, 0.0],
    [40.0, 0.0],
    [40.0, 10.0],
    [10.0, 10.0],
    [10.0, 40.0],
    [0.0, 40.0],
];

/// Points, and the triangles of the regions `ends` and `sides`, counter-clockwise from outside.
fn angle() -> (Vec<[f64; 3]>, [Vec<[usize; 3]>; 2]) {
    let n = CORNERS.len();
    let mut points: Vec<[f64; 3]> = CORNERS.iter().map(|c| [c[0], 0.0, c[1]]).collect();
    points.extend(CORNERS.iter().map(|c| [c[0], 40.0, c[1]]));
    let mut ends = Vec::new();
    for k in 1..n - 1 {
        let (a, b, c) = (3, (3 + k) % n, (4 + k) % n);
        ends.extend([[a, b, c], [c + n, b + n, a + n]]);
    }
    let mut sides = Vec::new();
    for a in 0..n {
        let b = (a + 1) % n;
        sides.extend([[b, a, a + n], [b, a + n, b + n]]);
    }
    (points, [ends, sides])
}

fn stl(drop: usize) -> Vec<u8> {
    let (points, regions) = angle();
    let mut out = String::new();
    for (name, tris) in ["ends", "sides"].iter().zip(&regions) {
        let _ = writeln!(out, "solid {name}");
        for t in &tris[if *name == "ends" { drop } else { 0 }..] {
            let _ = writeln!(out, "facet normal 0 0 0\nouter loop");
            for &v in t {
                let p = points[v];
                let _ = writeln!(out, "vertex {} {} {}", p[0], p[1], p[2]);
            }
            let _ = writeln!(out, "endloop\nendfacet");
        }
        let _ = writeln!(out, "endsolid {name}");
    }
    out.into_bytes()
}

fn obj() -> Vec<u8> {
    let (points, regions) = angle();
    let mut out = String::new();
    for p in &points {
        let _ = writeln!(out, "v {} {} {}", p[0], p[1], p[2]);
    }
    for (name, tris) in ["ends", "sides"].iter().zip(&regions) {
        let _ = writeln!(out, "o {name}");
        for t in tris {
            let _ = writeln!(out, "f {} {} {}", t[0] + 1, t[1] + 1, t[2] + 1);
        }
    }
    out.into_bytes()
}

/// A binary glTF with one node per region.
fn glb() -> Vec<u8> {
    let (points, regions) = angle();
    let mut bin: Vec<u8> = points
        .iter()
        .flatten()
        .flat_map(|&x| (x as f32).to_le_bytes())
        .collect();
    let at = bin.len();
    for t in regions.iter().flatten().flatten() {
        bin.extend((*t as u32).to_le_bytes());
    }
    let (a, b) = (3 * regions[0].len(), 3 * regions[1].len());
    let mut json = serde_json::json!({
        "asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0, 1]}],
        "nodes": [{"name": "ends", "mesh": 0}, {"name": "sides", "mesh": 1}],
        "meshes": [
            {"primitives": [{"attributes": {"POSITION": 0}, "indices": 1}]},
            {"primitives": [{"attributes": {"POSITION": 0}, "indices": 2}]}
        ],
        "accessors": [
            {"bufferView": 0, "componentType": 5126, "count": points.len(), "type": "VEC3",
             "min": [0.0, 0.0, 0.0], "max": [40.0, 40.0, 40.0]},
            {"bufferView": 1, "componentType": 5125, "count": a, "type": "SCALAR"},
            {"bufferView": 1, "byteOffset": 4 * a, "componentType": 5125, "count": b, "type": "SCALAR"}
        ],
        "bufferViews": [
            {"buffer": 0, "byteOffset": 0, "byteLength": at},
            {"buffer": 0, "byteOffset": at, "byteLength": bin.len() - at}
        ],
        "buffers": [{"byteLength": bin.len()}]
    })
    .to_string()
    .into_bytes();
    while json.len() % 4 != 0 {
        json.push(b' ');
    }
    let mut out = b"glTF".to_vec();
    out.extend(2u32.to_le_bytes());
    out.extend(((12 + 8 + json.len() + 8 + bin.len()) as u32).to_le_bytes());
    for (kind, chunk) in [(b"JSON", &json), (b"BIN\0", &bin)] {
        out.extend((chunk.len() as u32).to_le_bytes());
        out.extend(kind);
        out.extend(chunk);
    }
    out
}

fn file(name: &str, bytes: &[u8]) -> String {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("shape_f1571");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path.to_string_lossy().into_owned()
}

fn shape(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd"))
        .arg("shape")
        .args(args)
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn json(args: &[&str]) -> Value {
    let out = shape(&[args, &["--json"]].concat());
    assert!(out.status.success(), "{args:?}: {}", text(&out.stderr));
    serde_json::from_slice(&out.stdout).unwrap()
}

/// Every number of `a` is that of `b` within `limit` relative to the size of the part, and everything else is equal.
fn same(at: &str, a: &Value, b: &Value, limit: f64) {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            assert!((x - y).abs() <= limit * x.abs().max(40.0), "{at}: {x} and {y}");
        }
        (Value::Array(x), Value::Array(y)) => {
            assert_eq!(x.len(), y.len(), "{at}");
            for (k, (x, y)) in x.iter().zip(y).enumerate() {
                same(&format!("{at}[{k}]"), x, y, limit);
            }
        }
        (Value::Object(x), Value::Object(y)) => {
            assert!(x.keys().eq(y.keys()), "{at}");
            for (k, x) in x {
                same(&format!("{at}.{k}"), x, &y[k], limit);
            }
        }
        _ => assert_eq!(a, b, "{at}"),
    }
}

#[test]
fn v11_the_formats_agree() {
    let opts = [
        "--unit",
        "mm",
        "--within",
        "15",
        "--pull",
        "0,0,1",
        "--between",
        "ends,sides",
    ];
    let run = |name: &str, bytes: &[u8]| {
        let path = file(name, bytes);
        json(&[&[path.as_str()], &opts[..]].concat())
    };
    let a = run("angle.stl", &stl(0));
    assert_eq!(a["format"], "rcfd-shape-report");
    assert_eq!((&a["unit"], &a["metres_per_unit"]), (&"mm".into(), &0.001.into()));
    assert_eq!(a["total"]["name"], Value::Null);
    let names: Vec<&str> = a["regions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["ends", "sides"]);
    // 40 (40^2 - 30^2), and 2 (40^2 - 30^2) + 40 (4 * 40)
    let whole = &a["total"];
    assert!((whole["volume"].as_f64().unwrap() / 28_000.0 - 1.0).abs() <= 1e-9);
    assert!((whole["area"].as_f64().unwrap() / 7_800.0 - 1.0).abs() <= 1e-9);
    assert_eq!(
        a["regions"][0]["volume"],
        Value::Null,
        "the ends are not closed by themselves"
    );
    assert_eq!(a["between"][0]["distance"], 0.0, "the ends touch the sides");
    for (name, bytes) in [("angle.obj", obj()), ("angle.glb", glb())] {
        let b = run(name, &bytes);
        for key in ["total", "regions", "between", "points", "spacing"] {
            same(&format!("{name} {key}"), &a[key], &b[key], 1e-6);
        }
    }
}

#[test]
fn v11_a_case_gives_its_patches() {
    let case = "[mesh]\ngenerator = \"cavity_2d\"\nnx = 8\nny = 8\n[physics]\nnu = 0.01\n\
                [boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\nvelocity = \"fixed\"\n";
    let r = json(&[&file("cavity.toml", case.as_bytes()), "--unit", "m"]);
    let regions = r["regions"].as_array().unwrap();
    let of = |name: &str| {
        regions
            .iter()
            .find(|e| e["name"] == name)
            .unwrap_or_else(|| panic!("no {name}"))
    };
    assert!(regions.iter().any(|e| e["name"] == "walls"));
    // a square of 1 by 1: its lid has the area of its depth, and so has its volume
    let (lid, volume) = (
        of("lid")["area"].as_f64().unwrap(),
        r["total"]["volume"].as_f64().unwrap(),
    );
    assert!((volume / lid - 1.0).abs() <= 1e-9, "{volume} and {lid}");
}

#[test]
fn v11_the_table_has_the_numbers_of_the_json() {
    let path = file("table.stl", &stl(0));
    let out = PathBuf::from(&path).with_extension("json");
    let args = [&path, "--unit", "mm", "--pull", "0,0,1", "--out", out.to_str().unwrap()];
    let run = shape(&args);
    assert!(run.status.success(), "{}", text(&run.stderr));
    let table = text(&run.stdout);
    println!("{table}");
    let doc: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    for title in ["whole surface", "region ends", "region sides"] {
        assert!(table.lines().any(|l| l == title), "{title}");
    }
    let row = |what: &str| -> f64 {
        let line = table.lines().find(|l| l.trim().starts_with(what)).unwrap();
        let value = line.trim()[what.len()..].split_whitespace().next().unwrap();
        value.parse().unwrap()
    };
    let whole = &doc["total"];
    for (what, value) in [
        ("volume", &whole["volume"]),
        ("least thickness", &whole["least_thickness"]["value"]),
        ("greatest thickness", &whole["greatest_thickness"]["value"]),
        ("undercut area  ", &whole["draft"]["undercut_area"]),
    ] {
        assert!((row(what) - value.as_f64().unwrap()).abs() <= 1e-6, "{what}: {value}");
    }
}

#[test]
fn v12_what_is_refused() {
    let good = file("good.stl", &stl(0));
    let open = file("open.stl", &stl(1));
    let cases: [(&[&str], i32, &str); 6] = [
        (&[&good], 2, "--unit"),
        (&[&good, "--unit", "kg"], 2, "'kg'"),
        (&[&good, "--unit", "mm", "--between", "ends,lid"], 2, "ends, sides"),
        (&[&open, "--unit", "mm"], 3, "not closed: 3 edges"),
        (&[&good, "--unit", "mm", "--pull", "0,0,0"], 2, "--pull '0,0,0'"),
        (&[&good, "--unit", "mm", "--within", "-1"], 2, "--within '-1'"),
    ];
    for (args, code, words) in cases {
        let out = shape(args);
        let said = text(&out.stderr);
        println!("V12 {:?} {said}", &args[1..]);
        assert_eq!(out.status.code(), Some(code), "{said}");
        assert!(said.contains(words), "{said}");
        assert!(out.stdout.is_empty());
    }
}
