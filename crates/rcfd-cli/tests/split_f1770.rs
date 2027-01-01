//! F-1770 (ADR 1826): the command `rcfd split`, and the two bodies in a solid case. K: what is refused, with the exit
//! code and no file; M: a thick-walled cylinder in one piece, and split and tied; N: the same with a mesh that does not
//! follow the radius, against the closed form; O: a shrink fit of the two bodies; R and S: a plug in a pocket, its gaps, a
//! contact under load and its temperature. Every value is printed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidOutcome, SolidRun};
use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::{tet_box, upgrade_to_tet10};
use rcfd_fem::contact::{ContactOptions, ContactPair, ContactSet, QuadraticContactor, Target};
use rcfd_fem::SolidMesh;
use rcfd_io::gmsh_write;
use rcfd_post::solid_output::solid_fields;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Bore, joint and outside of the cylinder, its width, and its material.
const A: f64 = 0.02;
const B: f64 = 0.03;
const C: f64 = 0.045;
const WIDTH: f64 = 0.005;
const E: f64 = 2.0e11;
const NU: f64 = 0.3;

fn at_most(name: &str, value: f64, limit: f64) {
    println!("{name}: {value:.3e} (limit <= {limit:e})");
    assert!(value <= limit, "{name}: {value:e} is above {limit:e}");
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("split_f1770").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A quarter of the cylinder: `xmin` is the bore, `xmax` the outside, `ymin` lies at y = 0 and `ymax` at x = 0. `shift`
/// moves the inner nodes at random, by up to that part of a cell.
fn quarter(n: [usize; 3], shift: f64) -> SolidMesh {
    let size = [C - A, PI / 2.0, WIDTH];
    let flat = tet_box([A, 0.0, 0.0], size, n).unwrap();
    let mut seed = 1u64;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        2.0 * shift * ((seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5)
    };
    let place = |p: &Vec3| -> Vec3 {
        let inner = (0..3).all(|k| {
            let t = (p[k] - [A, 0.0, 0.0][k]) / size[k];
            t > 1e-9 && t < 1.0 - 1e-9
        });
        let mut q = *p;
        for k in 0..3 {
            let d = random() * size[k] / n[k] as f64;
            if inner {
                q[k] += d;
            }
        }
        [q[0] * q[1].cos(), q[0] * q[1].sin(), q[2]]
    };
    let mut mesh = SolidMesh::new(flat.nodes().iter().map(place).collect()).unwrap();
    for b in flat.blocks() {
        mesh.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for s in flat.surface_set_names() {
        mesh.add_surface_set(s, flat.surface_set(s).unwrap().to_vec()).unwrap();
    }
    mesh.add_element_set("wall", (0..mesh.n_elements()).collect()).unwrap();
    mesh
}

fn write(dir: &Path, mesh: &SolidMesh) -> String {
    let path = dir.join("whole.msh");
    std::fs::write(&path, gmsh_write::to_string(mesh).unwrap()).unwrap();
    path.to_string_lossy().into_owned()
}

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd"))
        .arg("split")
        .args(args)
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Splits `whole` at the radius `B` into `inner` and `outer` (named `wall` still); the report.
fn split(dir: &Path, whole: &str) -> Value {
    let out = dir.join("two.msh").to_string_lossy().into_owned();
    let fit = format!("fit=0,0,0:0,0,1:{B}");
    let o = rcfd(&[
        whole,
        "--body",
        "wall",
        "--name",
        "inner",
        "--cylinder",
        &fit,
        "--out",
        &out,
        "--json",
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    let v: Value = serde_json::from_slice(&o.stdout).unwrap();
    println!("{}", v["report"]);
    v["report"].clone()
}

fn run(dir: &Path, mesh: &str, bodies: &[&str], rows: &str) -> Box<SolidRun> {
    // a file of ten-node cells keeps its middle nodes with `prisms`
    let middle = if mesh.starts_with("ten") { "prisms" } else { "quadratic" };
    let mut case = format!("[mesh]\nsource = \"file\"\nfile = \"{mesh}\"\n{middle} = true\n\n");
    for b in bodies {
        case += &format!("[materials.{b}]\nelement_set = \"{b}\"\nyoungs_modulus = {E:?}\npoisson_ratio = {NU:?}\n\n");
    }
    // the quarter of a ring ends at y = 90 degrees, the block with the quarter of a pocket at x = 0
    let x = if bodies.contains(&"plug") { "xmin" } else { "ymax" };
    for (set, k) in [("ymin", "y"), (x, "x"), ("zmin", "z")] {
        case += &format!("[constraints.{set}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n\n");
    }
    let file = dir.join(format!("{mesh}.toml"));
    std::fs::write(&file, case.clone() + rows).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(r)) => r,
        Ok(_) => panic!("not a plain run"),
        Err(d) => panic!("{d:?}\n{case}{rows}"),
    }
}

const PRESSURE: &str = "[loads.p]\nkind = \"pressure\"\nset = \"xmin\"\npressure = 1.0e8\n\n";
const TIE: &str = "[ties.joint]\nsurfaces = [\"inner.fit\", \"wall.fit\"]\nmethod = \"node_to_surface\"\n";

/// The displacement of each node of `set`, or of all.
fn moves(r: &SolidRun, set: Option<&str>) -> Vec<(Vec3, Vec3)> {
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    let mesh = r.setup.model.mesh();
    let nodes = set.map_or((0..mesh.nodes().len()).collect(), |s| {
        mesh.surface_set_nodes(s).unwrap()
    });
    nodes
        .into_iter()
        .map(|n| (mesh.nodes()[n], result.displacement(n).try_into().unwrap()))
        .collect()
}

/// The mean displacement along the radius.
fn outwards(r: &SolidRun, set: &str) -> f64 {
    let m = moves(r, Some(set));
    let all = m.iter().map(|(p, u)| (u[0] * p[0] + u[1] * p[1]) / p[0].hypot(p[1]));
    all.sum::<f64>() / m.len() as f64
}

#[test]
fn m_split_and_tied_is_the_whole() {
    let dir = scratch("m");
    // five cells of 5 mm; the joint is between the second and the third
    let file = write(&dir, &quarter([5, 12, 1], 0.0));
    let r = split(&dir, &file);
    assert_eq!([&r["moved_nodes"], &r["cut_edges"]], [0, 0]);
    let whole = run(&dir, "whole.msh", &["wall"], PRESSURE);
    let two = run(&dir, "two.msh", &["inner", "wall"], &format!("{PRESSURE}{TIE}"));
    let key = |p: &Vec3| p.map(|c| (c * 1e9).round() as i64);
    let at: BTreeMap<[i64; 3], Vec3> = moves(&whole, None).iter().map(|(p, u)| (key(p), *u)).collect();
    let (mut off, mut largest) = (0.0f64, 0.0f64);
    for (p, u) in moves(&two, None) {
        let w = at[&key(&p)];
        for k in 0..3 {
            off = off.max((u[k] - w[k]).abs());
            largest = largest.max(w[k].abs());
        }
    }
    at_most("M displacement", off / largest, 1e-6);
}

#[test]
fn n_tied_on_a_mesh_that_does_not_follow_the_joint() {
    let dir = scratch("n");
    let file = write(&dir, &quarter([7, 24, 2], 0.2));
    let r = split(&dir, &file);
    assert!(r["moved_nodes"].as_u64() > Some(0) && r["slivers"] == 0);
    let two = run(&dir, "two.msh", &["inner", "wall"], &format!("{PRESSURE}{TIE}"));
    let ratio = (C * C + A * A) / (C * C - A * A);
    let (bore, hoop) = (1.0e8 * A / E * (ratio + NU), 1.0e8 * ratio);
    at_most("N bore", (outwards(&two, "xmin") - bore).abs() / bore, 0.01);
    let SolidOutcome::Static { result, .. } = &two.outcome else {
        panic!("not static")
    };
    let stress = solid_fields(&two.setup.model, result).unwrap().stress;
    let mesh = two.setup.model.mesh();
    let nodes = mesh.surface_set_nodes("xmin").unwrap();
    let mean: f64 = nodes
        .iter()
        .map(|&n| {
            let (p, s) = (mesh.nodes()[n], &stress[6 * n..6 * n + 6]);
            let (x, y) = (p[0] / p[0].hypot(p[1]), p[1] / p[0].hypot(p[1]));
            s[0] * y * y + s[1] * x * x - 2.0 * s[3] * x * y
        })
        .sum::<f64>()
        / nodes.len() as f64;
    at_most("N hoop stress", (mean - hoop).abs() / hoop, 0.05);
}

#[test]
fn o_a_shrink_fit() {
    let dir = scratch("o");
    let file = write(&dir, &quarter([7, 24, 2], 0.2));
    split(&dir, &file);
    let fit = 2.0e-5;
    let rows = format!("[contacts.fit]\nsurfaces = [\"inner.fit\", \"wall.fit\"]\ninterference = {fit:?}\n");
    let r = run(&dir, "two.msh", &["inner", "wall"], &rows);
    let [a, b, c] = [A, B, C].map(|r| r * r);
    let exact = E * fit / (B * ((b + a) / (b - a) + (c + b) / (c - b)));
    let mesh = r.setup.model.mesh();
    let area: f64 = mesh
        .surface_set("inner.fit")
        .unwrap()
        .iter()
        .map(|&f| mesh.face_area(f))
        .sum();
    println!("O {}", r.report["contacts"]["fit"]);
    let mean = r.report["contacts"]["fit"]["normal_force"].as_f64().unwrap() / area;
    at_most("O mean pressure", (mean - exact).abs() / exact, 0.02);
    let outside = 2.0 * exact * b * C / (E * (c - b));
    at_most("O outside", (outwards(&r, "xmax") - outside).abs() / outside, 0.02);
}

/// A block of 50 mm whose inner nodes are shifted at random, with a quarter of a pocket at one edge split off as `plug`.
fn plug(dir: &Path, ten: bool) {
    let (n, size) = (10usize, 0.05);
    let cube = tet_box([0.0; 3], [size; 3], [n; 3]).unwrap();
    let mut seed = 1u64;
    let mut place = |p: &Vec3| -> Vec3 {
        let inner = p.iter().all(|c| *c > 1e-9 && *c < size - 1e-9);
        p.map(|c| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let d = 0.4 * ((seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * size / n as f64;
            c + if inner { d } else { 0.0 }
        })
    };
    let mut mesh = SolidMesh::new(cube.nodes().iter().map(&mut place).collect()).unwrap();
    for b in cube.blocks() {
        mesh.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for s in cube.surface_set_names() {
        mesh.add_surface_set(s, cube.surface_set(s).unwrap().to_vec()).unwrap();
    }
    if ten {
        mesh = upgrade_to_tet10(&mesh).unwrap().0;
    }
    let out = dir.join(if ten { "ten.msh" } else { "two.msh" });
    let (file, out) = (write(dir, &mesh), out.to_string_lossy().into_owned());
    let (side, floor) = ("side=0,0,0:0,0,1:0.031", "floor=0,0,0.0215:0,0,1");
    let o = rcfd(&[
        &file,
        "--name",
        "plug",
        "--cylinder",
        side,
        "--plane",
        floor,
        "--out",
        &out,
    ]);
    println!("{}{}", text(&o.stdout), text(&o.stderr));
    assert!(
        text(&o.stdout).contains("face zmax is on both bodies, and has a name for each part: plug.zmax and body.zmax")
    );
    assert_eq!(o.status.code(), Some(0));
}

/// The area of the outside at the top of the small body.
fn top_of_the_plug(r: &SolidRun) -> f64 {
    let mesh = r.setup.model.mesh();
    let own: BTreeSet<usize> = mesh.element_set("plug").unwrap().iter().copied().collect();
    let top = mesh
        .surface_set("zmax")
        .unwrap()
        .iter()
        .filter(|f| own.contains(&f.element));
    top.map(|&f| mesh.face_area(f)).sum()
}

/// The largest gap of a node of both pairs of the block before any load.
fn gap(r: &SolidRun) -> f64 {
    let pairs =
        ["side", "floor"].map(|f| ContactPair::new(&format!("plug.{f}"), Target::Surface(format!("body.{f}")), 1.0e15));
    let options = ContactOptions::new(1, 1.0e-9).quadratic_contactor(QuadraticContactor::Mortar);
    let set = ContactSet::new(&r.setup.model, &pairs, &options).unwrap();
    let nodes = set
        .evaluate(&vec![0.0; 3 * r.setup.model.mesh().nodes().len()])
        .unwrap();
    assert!(nodes.iter().all(|n| n.gap.is_some()), "a node has no face opposite");
    println!("R {} nodes", nodes.len());
    nodes.iter().filter_map(|n| n.gap).map(f64::abs).fold(0.0, f64::max)
}

#[test]
fn r_the_new_faces_are_contacts_as_they_are() {
    let dir = scratch("r");
    plug(&dir, false);
    let mut rows = String::from("[loads.p]\nkind = \"pressure\"\nset = \"zmax\"\npressure = 1.0e7\n\n");
    for f in ["side", "floor"] {
        rows += &format!("[contacts.{f}]\nsurfaces = [\"plug.{f}\", \"body.{f}\"]\ninterference = 1.0e-7\n\n");
    }
    let r = run(&dir, "two.msh", &["plug", "body"], &rows);
    at_most("R gap over the block", gap(&r) / 0.05, 1e-12);
    println!("R {}", r.report["contacts"]);
    let area = top_of_the_plug(&r);
    let borne = r.report["contacts"]["floor"]["force"][2].as_f64().unwrap();
    at_most("R floor", (borne.abs() - 1.0e7 * area).abs() / (1.0e7 * area), 1e-3);

    // ten-node cells, whose middle nodes are on the curved face
    plug(&dir, true);
    let ten = run(&dir, "ten.msh", &["plug", "body"], &rows);
    at_most("R ten nodes, gap over the block", gap(&ten) / 0.05, 1e-12);
    println!("R ten {}", ten.report["contacts"]);
    let area_ten = top_of_the_plug(&ten);
    let borne = ten.report["contacts"]["floor"]["force"][2].as_f64().unwrap();
    at_most(
        "R ten nodes, floor",
        (borne.abs() - 1.0e7 * area_ten).abs() / (1.0e7 * area_ten),
        1e-3,
    );

    // T: the same pressure on the top of the small body alone
    let r = run(
        &dir,
        "two.msh",
        &["plug", "body"],
        &rows.replace("\"zmax\"", "\"plug.zmax\""),
    );
    println!("T {} {}", r.report["contacts"]["floor"], r.report["reactions"]);
    let bottom = r.report["reactions"]["zmin"][2].as_f64().unwrap();
    at_most("T bottom", (bottom.abs() - 1.0e7 * area).abs() / (1.0e7 * area), 1e-3);
}

#[test]
fn s_the_temperature_of_the_small_body_stays_in_its_bounds() {
    let dir = scratch("s");
    plug(&dir, false);
    let mut rows = String::from("[output]\nvtu = \"heat.vtu\"\n\n[temperature]\nreference = 293.15\n\n");
    for b in ["plug", "body"] {
        rows += &format!("[temperature.materials.{b}]\nconductivity = [40.0]\nexpansion = [1.2e-5]\n\n");
    }
    rows += "[temperature.boundaries.gas]\nsurface = \"zmax\"\nfilm_coefficient = 5000.0\ngas_temperature = 1100.0\n\n";
    rows += "[loads.p]\nkind = \"pressure\"\nset = \"zmax\"\npressure = 1.0e7\n\n";
    rows += "[temperature.boundaries.cold]\nsurface = \"zmin\"\ntemperature = 350.0\n\n";
    for f in ["side", "floor"] {
        rows +=
            &format!("[temperature.contacts.{f}]\nsurfaces = [\"plug.{f}\", \"body.{f}\"]\nresistance = 1.0e-5\n\n");
        rows += &format!("[contacts.{f}]\nsurfaces = [\"plug.{f}\", \"body.{f}\"]\ninterference = 1.0e-7\n\n");
    }
    let r = run(&dir, "two.msh", &["plug", "body"], &rows);
    println!("S {}", r.report["temperature"]);
    let vtu = std::fs::read_to_string(dir.join("heat.vtu")).unwrap();
    let at = vtu.find("Name=\"temperature\"").unwrap();
    let body = &vtu[at + vtu[at..].find('>').unwrap() + 1..];
    let t: Vec<f64> = body[..body.find('<').unwrap()]
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    let mesh = r.setup.model.mesh();
    let mut around: BTreeMap<usize, [f64; 2]> = BTreeMap::new();
    for &e in mesh.element_set("plug").unwrap() {
        let c = mesh.element_nodes(e);
        for &n in c {
            let a = around.entry(n).or_insert([f64::INFINITY, f64::NEG_INFINITY]);
            for &m in c.iter().filter(|m| **m != n) {
                *a = [a[0].min(t[m]), a[1].max(t[m])];
            }
        }
    }
    let (lo, hi) = around
        .keys()
        .fold((f64::INFINITY, 0.0f64), |(lo, hi), &n| (lo.min(t[n]), hi.max(t[n])));
    println!("S the small body has {lo:.2} to {hi:.2} K");
    assert!(lo >= 350.0 && hi <= 1100.0);
    let out = around
        .iter()
        .map(|(&n, a)| (a[0] - t[n]).max(t[n] - a[1]).max(0.0))
        .fold(0.0, f64::max);
    at_most("S outside the neighbours, of 750 K", out / 750.0, 0.01);
}

#[test]
fn u_a_case_with_a_node_set_of_the_name_of_a_group() {
    let dir = scratch("u");
    let cube = tet_box([0.0; 3], [0.01; 3], [2; 3]).unwrap();
    let mut mesh = SolidMesh::new(cube.nodes().to_vec()).unwrap();
    for b in cube.blocks() {
        mesh.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for (name, sides) in [("walls", &["xmin", "ymin"][..]), ("inflow", &["xmin"])] {
        let faces = sides.iter().flat_map(|s| cube.surface_set(s).unwrap().to_vec());
        mesh.add_surface_set(name, faces.collect()).unwrap();
    }
    write(&dir, &mesh);
    let case = "[mesh]\nsource = \"file\"\nfile = \"whole.msh\"\n\n[materials.steel]\nyoungs_modulus = 2.0e11\n\
                poisson_ratio = 0.3\n\n[constraints.walls]\nset = \"walls\"\n\n[loads.p]\nkind = \"pressure\"\n\
                set = \"inflow\"\npressure = 1.0e5\n";
    let file = dir.join("case.toml");
    std::fs::write(&file, case).unwrap();
    let Ok(CaseRun::Solid(r)) = run_solid_case_any(&file, None) else {
        panic!("the group 'inflow' is not known")
    };
    assert_eq!(r.setup.model.mesh().surface_set("inflow").unwrap().len(), 8);
    let own = "\n[node_sets.inflow]\nbox_min = [-1.0, -1.0, -1.0]\nbox_max = [1.0, 1.0, 1.0]\n";
    std::fs::write(&file, case.to_string() + own).unwrap();
    let Err(told) = run_solid_case_any(&file, None) else {
        panic!("a node set of the name of a group was taken")
    };
    println!("U refused: {told:?}");
    assert!(format!("{told:?}").contains("inflow"));
}

#[test]
fn k_refusals_and_the_table() {
    let dir = scratch("k");
    let file = write(&dir, &quarter([4, 8, 1], 0.0));
    let path = |n: &str| dir.join(n).to_string_lossy().into_owned();
    let out = path("out.msh");
    let fit = format!("0,0,0:0,0,1:{B}");
    let usual = ["--name", "inner", "--out", &out];
    let says = |args: &[&str], code: i32, words: &str| {
        let o = rcfd(args);
        println!("K {}", text(&o.stderr).lines().next().unwrap_or(""));
        assert_eq!(o.status.code(), Some(code), "{args:?}");
        assert!(text(&o.stderr).contains(words), "{args:?}: {}", text(&o.stderr));
        assert!(!Path::new(&out).exists());
    };
    let with = |more: &[&str]| -> Vec<String> {
        let all = [&[file.as_str()][..], &usual, more].concat();
        all.into_iter().map(String::from).collect()
    };
    for (more, code, words) in [
        (vec![], 2, "at least one of --cylinder"),
        (vec!["--cylinder", "0,0,0:0,0,0:1"], 2, "the direction not all zero"),
        (vec!["--cylinder", "0,0,0:0,0,1:-1"], 2, "the radius above zero"),
        (vec!["--plane", "0,0:0,0,1"], 2, "expected x,y,z:nx,ny,nz"),
        (vec!["--surface", "part.txt"], 2, "expected a .stl"),
        (vec!["--surface", "none.stl"], 1, ""),
        (vec!["--name", "x", "--cylinder", &fit], 2, "given twice"),
        (vec!["--with", "x"], 2, "unknown option '--with'"),
        (vec!["--plane"], 2, "needs a value"),
        (vec!["--plane", "0,0,1:0,0,1"], 3, "nothing of it lies inside"),
        (
            vec!["--body", "rim", "--cylinder", &fit],
            3,
            "no body 'rim'; it has: wall",
        ),
    ] {
        let args = with(&more);
        says(&args.iter().map(String::as_str).collect::<Vec<_>>(), code, words);
    }
    says(&[&file, "--out", &out, "--cylinder", &fit], 2, "needs --name");
    says(&[&file, "--name", "inner", "--cylinder", &fit], 2, "needs --out");
    says(
        &[&file, "--name", "inner", "--out", "two.vtu", "--cylinder", &fit],
        2,
        "expected a .msh file",
    );
    says(
        &["--name", "inner", "--out", &out, "--cylinder", &fit],
        2,
        "exactly one mesh",
    );

    // a slab too thin for the cells, and the same file a second time
    let thin = |z: &str| {
        let plane = format!("{z}:0,0,-1");
        let o = rcfd(&[&file, "--name", "slab", "--out", &out, "--plane", &plane]);
        (o.status.code(), text(&o.stdout), text(&o.stderr))
    };
    let (code, table, warned) = thin("0,0,1.0e-4");
    println!("K {table}{warned}");
    assert_eq!(code, Some(0));
    assert!(table.contains("faces slab.plane and wall.plane: ") && table.contains("wrote "));
    assert!(warned.contains("slivers; the worst:\nwarning: cell ") && warned.contains("of 'slab' at ("));
    let (code, _, said) = thin("0,0,2.5e-3");
    assert_eq!(code, Some(3));
    assert!(said.contains("exists already"), "{said}");
}
