//! F-1770 (ADR 1826): the command `rcfd split`, and the two bodies in a solid case. K: what is refused, with the exit
//! code and no file; M: a thick-walled cylinder in one piece, and split and tied; N: the same with a mesh that does not
//! follow the radius, against the closed form; O and W: a shrink fit of the two bodies, W with nodes off the cylinder; R and S: a plug in a pocket, its gaps, a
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

/// The contact of `inner` and `wall` of `file` with the interference `fit`: the normal force, the largest pressure, and
/// the largest stress of von Mises on the two faces.
fn fitted(dir: &Path, file: &str, fit: f64) -> [f64; 3] {
    let rows = format!("[contacts.fit]\nsurfaces = [\"inner.fit\", \"wall.fit\"]\ninterference = {fit:?}\n");
    let r = run(dir, file, &["inner", "wall"], &rows);
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    let stress = solid_fields(&r.setup.model, result).unwrap().stress;
    let mesh = r.setup.model.mesh();
    let nodes = ["inner.fit", "wall.fit"]
        .map(|s| mesh.surface_set_nodes(s).unwrap())
        .concat();
    let mises = nodes.iter().map(|&n| {
        let s = &stress[6 * n..6 * n + 6];
        let d = (s[0] - s[1]).powi(2) + (s[1] - s[2]).powi(2) + (s[2] - s[0]).powi(2);
        (0.5 * d + 3.0 * (s[3] * s[3] + s[4] * s[4] + s[5] * s[5])).sqrt()
    });
    let said = &r.report["contacts"]["fit"];
    println!("W {file}: {said}");
    let of = |key: &str| said[key].as_f64().unwrap();
    [of("normal_force"), of("largest_pressure"), mises.fold(0.0, f64::max)]
}

#[test]
fn w_a_shrink_fit_through_nodes_off_the_cylinder() {
    let dir = scratch("w");
    // ten cells of 2.5 mm; the joint is between the fourth and the fifth
    let r = split(&dir, &write(&dir, &quarter([10, 24, 2], 0.0)));
    assert_eq!([&r["moved_nodes"], &r["cut_edges"]], [0, 0]);
    let bytes = std::fs::read(dir.join("two.msh")).unwrap();
    let (mesh, _) = rcfd_io::gmsh_solid::read_bytes_with_prisms(&bytes, &Default::default()).unwrap();
    let places: BTreeSet<[u64; 3]> = mesh
        .surface_set_nodes("inner.fit")
        .unwrap()
        .iter()
        .map(|&n| mesh.nodes()[n].map(|c| (c + 0.0).to_bits()))
        .collect();
    // every eighth place in and out in turn, on both bodies alike, by the most that the cut may leave
    let edge = (PI / 2.0 * B / 24.0).min(WIDTH / 2.0).min((C - A) / 10.0);
    let moves: BTreeMap<[u64; 3], f64> = places
        .iter()
        .step_by(8)
        .enumerate()
        .map(|(i, p)| (*p, if i % 2 == 0 { 0.25 } else { -0.25 } * edge / B))
        .collect();
    let place = |p: &Vec3| {
        let by = 1.0 + moves.get(&p.map(|c| (c + 0.0).to_bits())).unwrap_or(&0.0);
        [p[0] * by, p[1] * by, p[2]]
    };
    let mut off = SolidMesh::new(mesh.nodes().iter().map(place).collect()).unwrap();
    for b in mesh.blocks() {
        off.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for s in mesh.element_set_names().filter(|n| *n != "all") {
        off.add_element_set(s, mesh.element_set(s).unwrap().to_vec()).unwrap();
    }
    for s in mesh.surface_set_names().filter(|n| *n != "all") {
        off.add_surface_set(s, mesh.surface_set(s).unwrap().to_vec()).unwrap();
    }
    std::fs::write(dir.join("off.msh"), gmsh_write::to_string(&off).unwrap()).unwrap();
    println!(
        "W {} of {} nodes are {:.3e} off",
        moves.len(),
        places.len(),
        0.25 * edge
    );
    let (on, off) = (fitted(&dir, "two.msh", 2.0e-5), fitted(&dir, "off.msh", 2.0e-5));
    println!("W on the cylinder {on:?}, off it {off:?}");
    let change = |k: usize| (off[k] / on[k] - 1.0).abs();
    at_most("W force", change(0), 0.02);
    // the two peaks are printed before either is judged
    println!("W peaks change by {:.3} and {:.3}", change(1), change(2));
    at_most("W largest pressure", change(1), 0.3);
    at_most("W largest stress", change(2), 0.15);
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
    let cube = tet_box([0.0; 3], [0.01; 3], [2; 3]).unwrap();
    let file = |dir: &Path, groups: &[(&str, &[&str])]| {
        let mut mesh = SolidMesh::new(cube.nodes().to_vec()).unwrap();
        for b in cube.blocks() {
            mesh.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
        }
        for (name, sides) in groups {
            let faces = sides.iter().flat_map(|s| cube.surface_set(s).unwrap().to_vec());
            mesh.add_surface_set(name, faces.collect()).unwrap();
        }
        write(dir, &mesh);
    };
    let solve = |dir: &Path, rows: &str| {
        let case = "[mesh]\nsource = \"file\"\nfile = \"whole.msh\"\n".to_string() + rows;
        std::fs::write(dir.join("case.toml"), case).unwrap();
        run_solid_case_any(dir.join("case.toml"), None).map(|r| match r {
            CaseRun::Solid(r) => r,
            _ => panic!("not a plain run"),
        })
    };
    let steel =
        "\n[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n[constraints.walls]\nset = \"walls\"\ncomponents = [\"x\", \"y\", \"z\"]\n";
    let load = |kind: &str, set: &str| format!("\n[loads.p]\nkind = \"{kind}\"\nset = \"{set}\"\n");
    let push = load("pressure", "inflow") + "pressure = 1.0e5\n";
    let pull = load("nodal_force", "inflow") + "force = [0.0, 0.0, 100.0]\n";
    let own = "\n[node_sets.inflow]\nbox_min = [-1.0, -1.0, 0.009]\nbox_max = [1.0, 1.0, 1.0]\n";
    let walls: (&str, &[&str]) = ("walls", &["xmin", "ymin"]);
    let (with, without) = (scratch("u"), scratch("u_without"));
    file(&with, &[walls, ("inflow", &["xmin"])]);
    file(&without, &[walls]);

    for prisms in ["", "prisms = true\n"] {
        // the group is a set now
        let r = solve(&with, &format!("{prisms}{steel}{push}")).unwrap();
        assert_eq!(r.setup.model.mesh().surface_set("inflow").unwrap().len(), 8);
        assert!(r.report.get("warnings").is_none());

        // the set of the case wins: the same bits as with a file without the group, and one line
        let rows = format!("{prisms}{steel}{pull}{own}");
        let (now, was) = (solve(&with, &rows).unwrap(), solve(&without, &rows).unwrap());
        let bits = |r: &SolidRun| -> Vec<[u64; 3]> { moves(r, None).iter().map(|m| m.1.map(f64::to_bits)).collect() };
        assert!(moves(&now, None).iter().any(|m| m.1[2] > 0.0));
        assert_eq!(bits(&now), bits(&was));
        let sets = |r: &SolidRun| -> Vec<String> {
            let m = r.setup.model.mesh();
            m.node_set_names()
                .chain(m.surface_set_names())
                .map(String::from)
                .collect()
        };
        assert_eq!(sets(&now), sets(&was));
        let mut report = now.report.clone();
        let told = report.as_object_mut().unwrap().remove("warnings").unwrap();
        println!("U told: {told}");
        assert_eq!(told.as_array().unwrap().len(), 1);
        assert!(told[0].as_str().unwrap().contains("surface group 'inflow'"));
        assert!(was.report.get("warnings").is_none());
        assert_eq!(report, was.report);
    }

    // a name that is a set without this stays refused
    let taken = own.replace("inflow", "walls");
    let Err(told) = solve(&with, &format!("{steel}{push}{taken}")) else {
        panic!("a name of the mesh was taken")
    };
    println!("U refused: {told:?}");
    assert!(format!("{told:?}").contains("walls"));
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
