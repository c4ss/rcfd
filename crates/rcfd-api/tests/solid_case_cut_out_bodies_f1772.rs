//! ADR 1828 (F-1772), checks A to I, K and L of amendment 3, N of amendment 4, P and Q of amendments 6 and 9, R of
//! amendment 10: the bodies of a cut-out named by the user. "The fit" is a quarter of a shaft in a ring on a coarse mesh; the
//! piece is its lower half with both bodies, 1, 2 or 3 times as fine.

use rcfd_api::solid_case::{
    run_solid_case_any, watching, CaseRun, SolidCase, SolidOutcome, SolidRun, SolidSetup, SolveLine,
};
use rcfd_fem::builders::{hex_box, tet_box};
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::{Load, SolidMesh};
use rcfd_io::vtk::{fe_vtu_string, with_cell_labels, CellLabels, FeArray, FeCellBlock};
use rcfd_io::vtu_read::{read_cell_labels, read_fe_vtu};
use rcfd_post::solid_output::solid_fields;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::rc::Rc;

type Point = [f64; 3];

const NAMES: [&str; 2] = ["shaft", "ring"];
/// The radii of the fit, and its height.
const RADII: [f64; 3] = [0.03, 0.04, 0.05];
const HIGH: f64 = 0.02;

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1772").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Linear tetrahedra on a grid of `cells`, the node `(i, j, k)` of the grid at `place(i, j, k)`; the sets are those of a box.
fn mapped(cells: [usize; 3], place: impl Fn(usize, usize, usize) -> Point) -> SolidMesh {
    bent(tet_box([0.0; 3], cells.map(|n| n as f64), cells).unwrap(), place)
}

/// `flat`, a box with cells of size 1, with the node `(i, j, k)` of its grid at `place(i, j, k)`.
fn bent(flat: SolidMesh, place: impl Fn(usize, usize, usize) -> Point) -> SolidMesh {
    let at = |p: &Point| {
        let [i, j, k] = p.map(|x| x.round() as usize);
        place(i, j, k)
    };
    let mut mesh = SolidMesh::new(flat.nodes().iter().map(at).collect()).unwrap();
    for b in flat.blocks() {
        mesh.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    mesh.add_element_set("all", flat.element_set("all").unwrap().to_vec())
        .unwrap();
    for set in flat.surface_set_names() {
        mesh.add_surface_set(set, flat.surface_set(set).unwrap().to_vec())
            .unwrap();
    }
    mesh
}

/// A quarter of a cylinder between two radii and up to `high`, `k` times as fine as 6 cells along the radius, 3 around and
/// 10 mm along the axis.
fn quarter(a: f64, b: f64, high: f64, k: usize) -> SolidMesh {
    let cells = [6 * k, 3 * k, k * (high / 0.01).round() as usize];
    mapped(cells, round(a, b, high, cells))
}

/// The places of the nodes of a quarter of a cylinder on a grid of `cells`.
fn round(a: f64, b: f64, high: f64, cells: [usize; 3]) -> impl Fn(usize, usize, usize) -> Point {
    move |i, j, l| {
        let phi = PI / 2.0 * j as f64 / cells[1] as f64;
        let s = if j == 0 { 0.0 } else { phi.sin() };
        let c = if j == cells[1] { 0.0 } else { phi.cos() };
        let r = a + (b - a) * i as f64 / cells[0] as f64;
        [r * c, r * s, high * l as f64 / cells[2] as f64]
    }
}

/// Shaft and ring; the drawing of the shaft is `over` larger than the bore of the ring.
fn fit(high: f64, k: usize, over: f64) -> [SolidMesh; 2] {
    [
        quarter(RADII[0], RADII[1] + over, high, k),
        quarter(RADII[1], RADII[2], high, k),
    ]
}

/// Writes linear tetrahedra or bricks as Gmsh 2.2 text; the sets are `<part>_<set>`, the volumes `<part>`.
fn write_msh(path: &Path, parts: &[(&str, &SolidMesh)]) {
    let mesh = assemble_parts(parts).unwrap();
    let (mut names, mut elements, mut tag) = (String::new(), Vec::new(), 0);
    let ids = |nodes: &[usize]| nodes.iter().map(|n| (n + 1).to_string()).collect::<Vec<_>>().join(" ");
    for (part, own) in parts {
        for face in own.surface_set_names() {
            tag += 1;
            writeln!(names, "2 {tag} \"{part}_{face}\"").unwrap();
            for &f in mesh.surface_set(&format!("{part}.{face}")).unwrap() {
                let nodes = mesh.face_nodes(f);
                elements.push(format!("{} 2 {tag} {tag} {}", nodes.len() - 1, ids(&nodes)));
            }
        }
    }
    for (part, _) in parts {
        tag += 1;
        writeln!(names, "3 {tag} \"{part}\"").unwrap();
        for &e in mesh.element_set(&format!("{part}.all")).unwrap() {
            let nodes = mesh.element_nodes(e);
            let kind = if nodes.len() == 8 { 5 } else { 4 };
            elements.push(format!("{kind} 2 {tag} {tag} {}", ids(nodes)));
        }
    }
    let mut s = format!("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n{tag}\n{names}$EndPhysicalNames\n");
    writeln!(s, "$Nodes\n{}", mesh.nodes().len()).unwrap();
    for (n, p) in mesh.nodes().iter().enumerate() {
        writeln!(s, "{} {:?} {:?} {:?}", n + 1, p[0], p[1], p[2]).unwrap();
    }
    writeln!(s, "$EndNodes\n$Elements\n{}", elements.len()).unwrap();
    for (e, l) in elements.iter().enumerate() {
        writeln!(s, "{} {l}", e + 1).unwrap();
    }
    std::fs::write(path, s + "$EndElements\n").unwrap();
}

/// The mesh and the two materials of a case.
fn base(dir: &Path, name: &str, parts: [&SolidMesh; 2]) -> String {
    write_msh(
        &dir.join(format!("{name}.msh")),
        &[(NAMES[0], parts[0]), (NAMES[1], parts[1])],
    );
    let material = |(part, e): (&str, f64)| {
        format!(
            "[materials.{part}]\nelement_set = \"{part}\"\nyoungs_modulus = {e:?}\npoisson_ratio = 0.3\nexpansion = 1.2e-5\n\n"
        )
    };
    let head = format!("[mesh]\nsource = \"file\"\nfile = \"{name}.msh\"\nquadratic = true\n\n");
    head + &material(("shaft", 2.1e11)) + &material(("ring", 7.0e10))
}

/// `[cut_out.bodies]` with the given `finished` of shaft and ring.
fn named(shaft: &str, ring: &str) -> String {
    let entry = |(part, of): (&str, &str)| format!("[cut_out.bodies.{part}]\nelement_set = \"{part}\"\n{of}\n\n");
    entry(("shaft", shaft)) + &entry(("ring", ring))
}

const RIGHT: [&str; 2] = ["finished = \"shaft\"", "finished = \"ring\""];

fn cut(more: &str) -> String {
    format!("[cut_out]\nresult = \"whole.vtu\"\nsurfaces = [\"shaft_zmax\", \"ring_zmax\"]\n{more}\n")
}

const WARM: &str = "[temperature]\nreference = 300.0\ncut_out = true\n\n";

fn built(dir: &Path, text: &str) -> Result<SolidSetup, String> {
    let file = dir.join("piece.toml");
    std::fs::write(&file, text).unwrap();
    let built = SolidCase::load(&file).and_then(|c| c.build());
    built.map_err(|d| d.iter().map(|d| format!("{}: {}\n", d.path, d.message)).collect())
}

/// The case is refused, and what it says has all of `parts`.
fn refused(dir: &Path, text: &str, parts: &[&str]) {
    let said = built(dir, text).map(|_| ()).expect_err("refused");
    println!("refused: {said}");
    assert!(parts.iter().all(|p| said.contains(p)), "{parts:?}: {said}");
}

fn run(dir: &Path, name: &str, text: &str) -> Box<SolidRun> {
    let file = dir.join(format!("{name}.toml"));
    let out = format!("[output]\nvtu = \"{name}.vtu\"\nreport = \"{name}.json\"\n");
    std::fs::write(&file, format!("{text}\n{out}")).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(r)) => r,
        Ok(_) => panic!("not a plain run"),
        Err(d) => panic!("{d:?}"),
    }
}

/// A result as its file has it, and for each node 0 in the shaft, 1 in the ring.
struct Field {
    points: Vec<Point>,
    u: Vec<f64>,
    t: Vec<f64>,
    body: Vec<usize>,
}

fn field(path: &Path) -> Field {
    let mut f = read_fe_vtu(path, &["displacement", "temperature"]).unwrap();
    let labels = read_cell_labels(path).unwrap();
    let of = labels.iter().find(|l| l.name == "material").unwrap();
    let ring = of.names.iter().find(|n| n.0 == "ring").unwrap().1;
    let mut body = vec![usize::MAX; f.points.len()];
    let [(_, cells)] = &f.blocks[..] else {
        panic!("one kind of cell")
    };
    for (cell, number) in cells.chunks_exact(cells.len() / of.values.len()).zip(&of.values) {
        cell.iter().for_each(|&n| body[n] = usize::from(*number == ring));
    }
    Field {
        u: f.point_data.remove("displacement").unwrap().1,
        t: f.point_data.remove("temperature").map_or(Vec::new(), |t| t.1),
        points: f.points,
        body,
    }
}

impl Field {
    fn find(&self, body: usize, x: Point) -> usize {
        let near = |p: &Point| (0..3).all(|k| (p[k] - x[k]).abs() < 1e-9);
        let all = 0..self.points.len();
        let mut found = all.filter(|&n| self.body[n] == body && near(&self.points[n]));
        found.next_back().expect("a corner that both meshes have")
    }
    fn at(&self, n: usize) -> Point {
        [0, 1, 2].map(|k| self.u[3 * n + k])
    }
}

fn apart(a: Point, b: Point) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

/// The corners of the cells of the piece with equal cells, each with its body.
fn corners() -> Vec<(usize, Point)> {
    let parts = fit(HIGH / 2.0, 1, 0.0);
    let of = |b: usize| parts[b].nodes().iter().map(|p| (b, *p)).collect::<Vec<_>>();
    [of(0), of(1)].concat()
}

/// What acts on the fit and on the piece: the planes of symmetry, pressure in the bore and the contact.
fn acts(interference: f64) -> String {
    let mut s = String::new();
    for part in NAMES {
        for (set, k) in [("ymin", "y"), ("ymax", "x"), ("zmin", "z")] {
            writeln!(
                s,
                "[constraints.{part}_{set}]\nset = \"{part}_{set}\"\ncomponents = [\"{k}\"]\n"
            )
            .unwrap();
        }
    }
    s + "[loads.bore]\nkind = \"pressure\"\nset = \"shaft_xmin\"\npressure = 5.0e7\n\n"
        + &format!("[contacts.fit]\nsurfaces = [\"shaft_xmax\", \"ring_xmin\"]\ninterference = {interference:?}\n\n")
}

/// The heat through the fit, with a jump of the temperature at the contact.
const HEAT: &str = "[temperature]\nreference = 300.0\n\n\
    [temperature.materials.shaft]\nconductivity = [45.0]\n\n[temperature.materials.ring]\nconductivity = [150.0]\n\n\
    [temperature.boundaries.hot]\nsurface = \"shaft_xmin\"\ntemperature = 400.0\n\n\
    [temperature.boundaries.cold]\nsurface = \"ring_xmax\"\ntemperature = 300.0\n\n\
    [temperature.contacts.fit]\nsurfaces = [\"shaft_xmax\", \"ring_xmin\"]\nresistance = 1.0e-4\n\n";

/// Runs the fit as `whole` in `dir`.
fn whole(dir: &Path, interference: f64) -> Field {
    let [shaft, ring] = fit(HIGH, 1, 0.0);
    let text = base(dir, "whole", [&shaft, &ring]) + &acts(interference) + HEAT;
    run(dir, "whole", &text);
    field(&dir.join("whole.vtu"))
}

fn piece(dir: &Path, name: &str, k: usize, interference: f64, names: &str) -> Box<SolidRun> {
    let [shaft, ring] = fit(HIGH / 2.0, k, 0.0);
    let text = base(dir, name, [&shaft, &ring]) + &acts(interference) + WARM + &cut(names);
    run(dir, name, &text)
}

#[test]
fn a_equal_cells_give_the_same_with_and_without_names() {
    let (dir, other) = (scratch("a"), scratch("a-named"));
    whole(&dir, 2e-5);
    std::fs::copy(dir.join("whole.vtu"), other.join("whole.vtu")).unwrap();
    let without = piece(&dir, "piece", 1, 2e-5, "");
    let with = piece(&other, "piece", 1, 2e-5, &named(RIGHT[0], RIGHT[1]));
    let file = |d: &Path| std::fs::read(d.join("piece.vtu")).unwrap();
    assert!(file(&dir) == file(&other), "the result files differ");
    let mut report = with.report.clone();
    let bodies = report["cut_out"].as_object_mut().unwrap().remove("bodies").unwrap();
    println!("A bodies {bodies}");
    for (k, v) in without.report.as_object().unwrap() {
        if k != "outputs" {
            assert_eq!(&report[k], v, "{k}");
        }
    }
    assert!(without.report["cut_out"].get("bodies").is_none());
    for part in NAMES {
        assert_eq!(bodies[part]["cells_outside"], 0);
        assert_eq!(bodies[part]["found_as"], "element_set");
    }
}

/// Writes `whole.vtu` by hand: `u` and `t` of a place in each body, on the linear tetrahedra of `parts`.
fn write_finished(
    dir: &Path,
    parts: [&SolidMesh; 2],
    of: impl Fn(usize, Point) -> (Point, f64),
    labels: &[(&str, [&str; 2])],
) {
    let mesh = assemble_parts(&[(NAMES[0], parts[0]), (NAMES[1], parts[1])]).unwrap();
    let first = parts[0].nodes().len();
    let values = mesh
        .nodes()
        .iter()
        .enumerate()
        .map(|(n, p)| of(usize::from(n >= first), *p));
    let (u, t): (Vec<Point>, Vec<f64>) = values.unzip();
    let u = u.concat();
    let cells: Vec<usize> = mesh.blocks().iter().flat_map(|b| b.connectivity().to_vec()).collect();
    let arrays = [("displacement", 3, &u), ("temperature", 1, &t)];
    let arrays = arrays.map(|(name, components, values)| FeArray {
        name,
        components,
        values,
    });
    let cells = [FeCellBlock {
        cell_type: 10,
        connectivity: &cells,
    }];
    let text = fe_vtu_string(mesh.nodes(), &cells, &arrays, &[]).unwrap();
    let n = [parts[0].n_elements(), parts[1].n_elements()];
    let labels: Vec<CellLabels> = labels
        .iter()
        .map(|(name, names)| CellLabels {
            name: name.to_string(),
            values: [vec![1; n[0]], vec![2; n[1]]].concat(),
            names: names.iter().map(|n| n.to_string()).zip(1..).collect(),
        })
        .collect();
    std::fs::write(dir.join("whole.vtu"), with_cell_labels(&text, &labels).unwrap()).unwrap();
}

/// The shaft turned about its axis and hot, the ring at rest and cold.
fn turned(body: usize, x: Point) -> (Point, f64) {
    match body {
        0 => ([-1e-3 * x[1], 1e-3 * x[0], 2e-5], 400.0),
        _ => ([0.0; 3], 300.0),
    }
}

/// For each node with a value from the finished run whether it is in the ring, its place, its displacement where it is on the
/// cut, and its temperature.
fn taken(setup: &SolidSetup) -> Vec<(usize, Point, Option<Point>, f64)> {
    let model = &setup.model;
    let mesh = model.mesh();
    let mut u = vec![None; mesh.nodes().len()];
    for p in &setup.cut_out.as_ref().unwrap().prescribed {
        u[p.node].get_or_insert([0.0; 3])[p.component] = p.value;
    }
    let heat = model.loads().iter().find_map(|l| match l {
        Load::Temperature { nodal, .. } => Some(nodal.clone()),
        _ => None,
    });
    let heat = heat.expect("a temperature");
    let mut body = vec![0; mesh.nodes().len()];
    for &e in mesh.element_set("ring").unwrap() {
        mesh.element_nodes(e).iter().for_each(|&n| body[n] = 1);
    }
    let all = 0..mesh.nodes().len();
    all.map(|n| (body[n], mesh.nodes()[n], u[n], heat[n])).collect()
}

#[test]
fn b_c_g_each_body_takes_its_own_field() {
    for (drawn, over) in [("touching", 0.0), ("overlapping", 2e-4)] {
        let dir = scratch(&format!("c-{drawn}"));
        let [shaft, ring] = fit(HIGH, 1, over);
        write_finished(&dir, [&shaft, &ring], turned, &[("element_set", NAMES)]);
        for k in 1..=3 {
            let [shaft, ring] = fit(HIGH / 2.0, k, over);
            let with = |more: &str| base(&dir, "piece", [&shaft, &ring]) + WARM + &cut(more);
            if k > 1 {
                refused(&dir, &with(""), &["cut_out.surfaces: one body", "cut_out.bodies"]);
            }
            let setup = built(&dir, &with(&named(RIGHT[0], RIGHT[1]))).unwrap();
            let (mut worst, mut on_cut) = ([0.0f64; 2], 0);
            for (body, x, u, t) in taken(&setup) {
                let (own, warm) = turned(body, x);
                worst[1] = worst[1].max((t - warm).abs() / 400.0);
                if let Some(u) = u {
                    on_cut += 1;
                    worst[0] = worst[0].max(apart(u, own) / (1e-3 * RADII[1]));
                }
            }
            println!(
                "C {drawn}, {k} times: {on_cut} nodes, displacement {:.1e}, temperature {:.1e}",
                worst[0], worst[1]
            );
            assert!(on_cut > 100 && worst[0] <= 1e-9 && worst[1] <= 1e-9, "{worst:?}");

            let swapped = named(RIGHT[1], RIGHT[0]);
            for distance in ["", "distance = 1.0\n"] {
                refused(
                    &dir,
                    &with(&format!("{distance}{swapped}")),
                    &["cut_out.bodies.", "is it the right one?"],
                );
            }
        }
    }
}

#[test]
fn d_e_f_a_finer_piece_of_a_solved_fit() {
    for (name, interference) in [("touching", 0.0), ("pressed", 2e-5)] {
        let dir = scratch(&format!("d-{name}"));
        let finished = whole(&dir, interference);
        let names = named(RIGHT[0], RIGHT[1]);
        piece(&dir, "equal", 1, interference, &names);
        let equal = field(&dir.join("equal.vtu"));
        let largest = (0..equal.points.len())
            .map(|n| apart(equal.at(n), [0.0; 3]))
            .fold(0.0, f64::max);
        for k in [2, 3] {
            let file = format!("finer{k}");
            let r = piece(&dir, &file, k, interference, &names);
            let bodies = &r.report["cut_out"]["bodies"];
            let fine = field(&dir.join(format!("{file}.vtu")));
            let (mut cut, mut inner, mut warm, mut jump) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
            let mut steps = [f64::INFINITY; 2];
            for (body, x) in corners() {
                let (a, b) = (fine.find(body, x), equal.find(body, x));
                warm = warm.max((fine.t[a] - equal.t[b]).abs() / 400.0);
                let off = apart(fine.at(a), equal.at(b)) / largest;
                if x[2] < HIGH / 2.0 - 1e-9 {
                    inner = inner.max(off);
                    continue;
                }
                cut = cut.max(off);
                if body == 0 && (x[0].hypot(x[1]) - RADII[1]).abs() < 1e-9 {
                    let other = fine.find(1, x);
                    let whole = [0, 1].map(|b| finished.find(b, x));
                    let step = |f: &Field, n: [usize; 2]| [0, 1, 2].map(|k| f.at(n[1])[k] - f.at(n[0])[k]);
                    let (own, exact) = (step(&fine, [a, other]), step(&finished, whole));
                    jump = jump.max(apart(own, exact) / largest);
                    steps[0] = steps[0].min(apart(own, [0.0; 3]));
                    steps[1] = steps[1].min(fine.t[a] - fine.t[other]);
                }
            }
            println!(
                "{name}, {k} times: D displacement on the cut {cut:.1e}, temperature {warm:.1e}; E inside {inner:.2e}; \
                 F jump {jump:.1e}, least step {:.2e} m and {:.1} K; {bodies}",
                steps[0], steps[1]
            );
            assert!(cut <= 1e-8 && warm <= 1e-8 && jump <= 1e-8, "{cut:e} {warm:e} {jump:e}");
            assert!(inner <= 0.02, "{inner}");
            // the jump is there
            assert!(
                steps[1] > 1.0 && (interference == 0.0 || steps[0] > 0.5 * interference),
                "{steps:?}"
            );
        }
    }
}

/// How high the ridge is over the plane between the nodes of the coarse mesh beside it.
const RIDGE: f64 = 1e-3;

/// Two blocks one on the other, 20 x 10 x `high` mm each, whose contact at y = 10 mm has a ridge at x = 5 and 15 mm.
fn ridged(high: f64, k: usize) -> [SolidMesh; 2] {
    let cells = [2 * k, 2 * k, k * (high / 0.01).round() as usize];
    [0, 1].map(|body| {
        mapped(cells, |i, j, l| {
            let x = 0.02 * i as f64 / cells[0] as f64;
            let up = (x / 0.005).round() as usize;
            let at_ridge = (x - 0.005 * up as f64).abs() < 1e-9 && up % 2 == 1;
            let middle = 0.01 + if at_ridge { RIDGE } else { 0.0 };
            let s = j as f64 / cells[1] as f64;
            let y = if body == 0 {
                middle * s
            } else {
                middle + (0.02 - middle) * s
            };
            [x, y, high * l as f64 / cells[2] as f64]
        })
    })
}

#[test]
fn h_how_far_a_node_lies_and_where() {
    let dir = scratch("h");
    let [low, top] = ridged(0.02, 1);
    write_finished(&dir, [&low, &top], turned, &[("element_set", NAMES)]);
    let [low, top] = ridged(0.01, 2);
    let with = |more: &str| {
        let names = named(RIGHT[0], RIGHT[1]);
        base(&dir, "piece", [&low, &top]) + WARM + &cut(&format!("{more}{names}"))
    };
    let r = run(&dir, "ridge", &with(""));
    let bodies = &r.report["cut_out"]["bodies"];
    println!("H {bodies}");
    let (own, other) = (&bodies["shaft"], &bodies["ring"]);
    let far = own["largest_distance"].as_f64().unwrap();
    assert!((far / RIDGE - 1.0).abs() <= 1e-9, "{far}");
    let at: Vec<f64> = own["largest_distance_at"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_f64().unwrap())
        .collect();
    let x = (at[0] - 0.005).abs().min((at[0] - 0.015).abs());
    assert!(
        x < 1e-9 && (at[1] - 0.01 - RIDGE).abs() < 1e-9 && (at[2] - 0.01).abs() < 1e-9,
        "{at:?}"
    );
    assert!(own["nodes_outside"].as_u64().unwrap() >= 2 && far < own["limit"].as_f64().unwrap());
    assert_eq!(
        (&other["nodes_outside"], &other["largest_distance"]),
        (&Value::from(0), &Value::from(0.0))
    );
    let warm = own["temperature"]["largest_distance"].as_f64().unwrap();
    assert!((warm / RIDGE - 1.0).abs() <= 1e-9, "{warm}");
    refused(
        &dir,
        &with("distance = 0.5e-3\n"),
        &[
            "cut_out.surfaces: node",
            "1.000e-3 m outside",
            "cut_out.bodies.shaft",
            "5.000e-4 m",
        ],
    );
}

#[test]
fn i_the_ways_to_name_a_body_and_what_is_refused() {
    let dir = scratch("i");
    let [shaft, ring] = fit(HIGH, 1, 2e-4);
    let kinds = [
        ("material", ["steel", "iron"]),
        ("body", ["b1", "b <2>"]),
        ("element_set", NAMES),
    ];
    write_finished(&dir, [&shaft, &ring], turned, &kinds);
    let parts = fit(HIGH / 2.0, 2, 2e-4);
    let with = |more: &str| base(&dir, "piece", [&parts[0], &parts[1]]) + WARM + &cut(more);
    let places = [
        "finished_at = [0.025, 0.025, 0.005]",
        "finished_at = [0.0, 0.045, 0.005]",
    ];
    let mut first = None;
    for [a, b] in [
        RIGHT,
        ["finished = \"steel\"", "finished = \"iron\""],
        ["finished = \"b1\"", "finished = \"b <2>\""],
        places,
    ] {
        let now = taken(&built(&dir, &with(&named(a, b))).unwrap());
        assert!(*first.get_or_insert_with(|| now.clone()) == now, "{a}");
    }
    let entry = |more: &str| with(&format!("[cut_out.bodies.a]\n{more}\n"));
    let cases: [(&str, &[&str]); 9] = [
        ("finished = \"ring\"", &["cut_out.bodies.a.element_set: required"]),
        ("element_set = \"ring\"", &["cut_out.bodies.a.finished: required"]),
        (
            "element_set = \"ring\"\nfinished = \"ring\"\nfinished_at = [0.0, 0.045, 0.005]",
            &["cut_out.bodies.a.finished: required", "not both"],
        ),
        (
            "element_set = \"ring\"\nfinished_at = [0.0, 0.05]",
            &["cut_out.bodies.a.finished_at: expected 3 values, got 2"],
        ),
        (
            "element_set = \"rings\"\nfinished = \"ring\"",
            &["cut_out.bodies.a.element_set: element set 'rings' does not exist", "shaft"],
        ),
        (
            "element_set = \"ring\"\nfinished = \"rings\"",
            &["cut_out.bodies.a.finished: ", "no body, element set or material 'rings'", "b <2>, b1, iron, ring, shaft, steel"],
        ),
        (
            "element_set = \"ring\"\nfinished_at = [1.0, 0.0, 0.0]",
            &["cut_out.bodies.a.finished_at: ", "lies in no body"],
        ),
        (
            "element_set = \"ring\"\nfinished_at = [0.0401, 0.0, 0.0]",
            &["cut_out.bodies.a.finished_at: ", "lies in 2 bodies"],
        ),
        (
            "element_set = \"ring\"\nfinished = \"ring\"\n[cut_out.bodies.b]\nelement_set = \"ring\"\nfinished = \"shaft\"",
            &["cut_out.bodies.b.element_set: ", "cut_out.bodies.a"],
        ),
    ];
    for (more, said) in cases {
        refused(&dir, &entry(more), said);
    }
    write_finished(&dir, [&shaft, &ring], turned, &[]);
    refused(
        &dir,
        &with(&named(RIGHT[0], RIGHT[1])),
        &["cut_out.bodies.ring.finished: ", "has no names", "finished_at"],
    );
    let now = taken(&built(&dir, &with(&named(places[0], places[1]))).unwrap());
    assert!(first.unwrap() == now);
}

/// The corner of amendment 3: half the width of the insert, and the radius of its fillet.
const HALF: f64 = 0.04;
const FILLET: f64 = 0.004;

/// The distances from a fillet along the straight faces, and from the contact into both bodies, of the coarse mesh.
const COARSE: [&[f64]; 2] = [&[0.0, 0.018, 0.036], &[0.0, 0.01, 0.02]];
/// The same of the fine mesh; each cut of check L is one of them.
const FINE: [&[f64]; 2] = [
    &[
        0.0, 0.0006, 0.0013, 0.0023, 0.0037, 0.0055, 0.008, 0.012, 0.016, 0.024, 0.036,
    ],
    &[0.0, 0.00057, 0.0012, 0.0021, 0.0034, 0.0053, 0.008, 0.012, 0.016, 0.02],
];
/// Cells on the fillet of the fine mesh: each 1/10 of the one flat face that the coarse mesh has there.
const ROUND: usize = 10;

/// Insert and outer part as far as `to` from the fillet and from the contact, with `round` cells on the fillet.
fn corner([along, into]: [&[f64]; 2], round: usize, to: f64, high: f64, layers: usize) -> [SolidMesh; 2] {
    let within = |v: &[f64]| -> Vec<f64> { v.iter().copied().filter(|x| *x <= to + 1e-12).collect() };
    let (along, into) = (within(along), within(into));
    let straight = HALF - FILLET;
    let first = along.iter().rev().map(|d| [HALF, straight - d]);
    let arc = (1..round).map(|k| {
        let (s, c) = (PI / 2.0 * k as f64 / round as f64).sin_cos();
        [straight + FILLET * c, straight + FILLET * s]
    });
    let last = along.iter().map(|d| [straight - d, HALF]);
    let edge: Vec<[f64; 2]> = first.chain(arc).chain(last).collect();
    let inner: Vec<f64> = into.iter().rev().map(|d| 1.0 - d / HALF).collect();
    let outer: Vec<f64> = into.iter().map(|d| 1.0 + d / HALF).collect();
    [inner, outer].map(|scale| {
        mapped([scale.len() - 1, edge.len() - 1, layers], |i, j, k| {
            let [x, y] = edge[j];
            // a straight face ends in the plane of symmetry itself
            let flat = |v: f64| if v.abs() < 1e-12 { 0.0 } else { v };
            [scale[i] * flat(x), scale[i] * flat(y), high * k as f64 / layers as f64]
        })
    })
}

#[test]
fn k_a_fillet_with_cells_of_a_tenth() {
    let dir = scratch("k");
    let [shaft, ring] = corner(COARSE, 1, 1.0, HIGH, 2);
    write_finished(&dir, [&shaft, &ring], turned, &[("element_set", NAMES)]);
    // 30 layers of 0.02 mm at the contact, and two cells beyond them
    let packed: Vec<f64> = (0..=30).map(|k| 0.00002 * f64::from(k)).chain([0.0012, 0.02]).collect();
    let many: [&[f64]; 2] = [&[0.0, 0.036], &packed];
    for (name, lines, round) in [("a tenth", FINE, ROUND), ("packed", many, 60)] {
        let [shaft, ring] = corner(lines, round, 1.0, HIGH / 2.0, 1);
        let with = |names: &str| base(&dir, "piece", [&shaft, &ring]) + WARM + &cut(names);
        let setup = built(&dir, &with(&named(RIGHT[0], RIGHT[1]))).unwrap();
        let (mut worst, mut on_cut) = ([0.0f64; 2], 0);
        for (body, x, u, t) in taken(&setup) {
            let (own, warm) = turned(body, x);
            worst[1] = worst[1].max((t - warm).abs() / 400.0);
            if let Some(u) = u {
                on_cut += 1;
                worst[0] = worst[0].max(apart(u, own) / (1e-3 * HALF));
            }
        }
        println!(
            "K {name}: {on_cut} nodes, displacement {:.1e}, temperature {:.1e}",
            worst[0], worst[1]
        );
        assert!(on_cut > 400 && worst[0] <= 1e-9 && worst[1] <= 1e-9, "{worst:?}");
        refused(
            &dir,
            &with(&named(RIGHT[1], RIGHT[0])),
            &["cut_out.bodies.", "is it the right one?"],
        );
        if name == "packed" {
            // the cells of the insert at the cut with their centre beyond the flat face of the coarse mesh
            let top = shaft.surface_set("zmax").unwrap().iter().map(|f| f.element);
            let (mut n, mut beyond, mut all, mut outside) = (0, 0, 0.0, 0.0);
            for e in top {
                let nodes = shaft.element_nodes(e).iter().map(|&n| shaft.nodes()[n]);
                let (v, sum) = (shaft.element_volume(e), nodes.map(|p| p[0] + p[1]).sum::<f64>() / 4.0);
                let out = sum > 2.0 * HALF - FILLET;
                (n, all) = (n + 1, all + v);
                if out {
                    (beyond, outside) = (beyond + 1, outside + v);
                }
            }
            println!(
                "K2 {beyond} of {n} cells lie outside, {:.2e} of their volume",
                outside / all
            );
            assert!(
                2 * beyond > n && outside < 0.05 * all,
                "{beyond} of {n}, {outside} of {all}"
            );
        }
    }
}

/// The largest von Mises stress of the outer part on the fillet.
fn at_fillet(r: &SolidRun) -> f64 {
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    let model = &r.setup.model;
    let (mesh, stress) = (model.mesh(), solid_fields(model, result).unwrap().von_mises);
    let straight = HALF - FILLET;
    let on = |p: Point| {
        let d = [p[0] - straight, p[1] - straight];
        d[0] > -1e-9 && d[1] > -1e-9 && (d[0].hypot(d[1]) - FILLET).abs() < 1e-9
    };
    let ring = mesh.element_set("ring").unwrap().iter();
    let nodes = ring
        .flat_map(|&e| mesh.element_nodes(e))
        .filter(|&&n| on(mesh.nodes()[n]));
    nodes.map(|&n| stress[n]).fold(0.0, f64::max)
}

#[test]
fn l_how_far_from_a_fillet_to_cut() {
    const THICK: f64 = 0.004;
    let dir = scratch("l");
    let contact = "[contacts.fit]\nsurfaces = [\"ring_xmin\", \"shaft_xmax\"]\ninterference = 2e-5\n\n";
    let held = |sets: &[(&str, &str)]| {
        let of = |part: &str, (set, k): &(&str, &str)| {
            format!("[constraints.{part}_{set}]\nset = \"{part}_{set}\"\ncomponents = [\"{k}\"]\n\n")
        };
        let each = NAMES.iter().flat_map(|part| sets.iter().map(move |s| of(part, s)));
        each.collect::<String>()
    };
    let slice = [("zmin", "z"), ("zmax", "z")];
    let load = "[loads.bore]\nkind = \"pressure\"\nset = \"shaft_xmin\"\npressure = 5.0e7\n\n";
    let of_all = held(&slice) + &held(&[("ymin", "y"), ("ymax", "x")]) + load + contact;
    let [shaft, ring] = corner(COARSE, 1, 1.0, THICK, 1);
    let coarse = run(&dir, "whole", &(base(&dir, "whole", [&shaft, &ring]) + &of_all));
    drop(coarse);
    let [shaft, ring] = corner(FINE, ROUND, 1.0, THICK, 1);
    let exact = at_fillet(&run(&dir, "fine", &(base(&dir, "fine", [&shaft, &ring]) + &of_all)));
    let peaks = [2.0, 3.0, 4.0].map(|k| {
        let name = format!("piece{k}");
        let [shaft, ring] = corner(FINE, ROUND, k * FILLET, THICK, 1);
        let sides = [
            "shaft_xmin",
            "shaft_ymin",
            "shaft_ymax",
            "ring_xmax",
            "ring_ymin",
            "ring_ymax",
        ];
        let cut = format!(
            "[cut_out]\nresult = \"whole.vtu\"\nsurfaces = {sides:?}\n\n{}",
            named(RIGHT[0], RIGHT[1])
        );
        let r = run(
            &dir,
            &name,
            &(base(&dir, &name, [&shaft, &ring]) + &held(&slice) + contact + &cut),
        );
        for part in NAMES {
            let outside = r.report["cut_out"]["bodies"][part]["volume_outside"].as_f64().unwrap();
            assert!((0.0..0.05).contains(&outside), "{part}: {outside}");
        }
        at_fillet(&r)
    });
    let off = peaks.map(|p| p / exact - 1.0);
    let moved = peaks[1] / peaks[2] - 1.0;
    let said = format!(
        "L peak {exact:.4e} Pa; cut at 2, 3, 4 radii off by {off:.4?}; from 4 to 3 radii it moves by {moved:.4}"
    );
    println!("{said}");
    assert!(moved.abs() <= 0.05, "L: {said}");
    assert!(off[2].abs() <= 0.10, "L2: {said}");
}

/// The sliding of the contacts of a case.
fn sliding(way: &str) -> String {
    format!("[contact_solver]\nsliding = \"{way}\"\n\n")
}

/// Runs `text` with linear cells; also the notes of the run.
fn run_linear(dir: &Path, name: &str, text: &str) -> (Box<SolidRun>, Vec<String>) {
    let notes: Rc<RefCell<Vec<String>>> = Rc::default();
    let kept = notes.clone();
    let text = text.replace("quadratic = true", "quadratic = false");
    let r = watching(
        move |l: &SolveLine| kept.borrow_mut().extend(l.value["note"].as_str().map(str::to_string)),
        || run(dir, name, &text),
    );
    let notes = notes.take();
    (r, notes)
}

/// The finished run of N, linear tetrahedra with the sliding `way`.
fn n_whole(dir: &Path, way: &str) {
    let [shaft, ring] = fit(HIGH, 1, 0.0);
    let text = base(dir, "whole", [&shaft, &ring]) + &acts(2e-5) + &sliding(way);
    run_linear(dir, "whole", &text);
}

/// A piece of N, `k` times as fine: its result, the number of the nodes left out and what the run says of them.
fn n_piece(dir: &Path, name: &str, k: usize, solver: &str) -> (Field, Option<u64>, Vec<String>) {
    let [shaft, ring] = fit(HIGH / 2.0, k, 0.0);
    let text = base(dir, name, [&shaft, &ring]) + &acts(2e-5) + solver + &cut(&named(RIGHT[0], RIGHT[1]));
    let (r, notes) = run_linear(dir, name, &text);
    let told = &r.report["contacts"]["fit"]["nodes_with_given_gap"];
    let given = told["number"].as_u64();
    let largest = told["largest"].as_f64();
    println!("N {name}: largest {largest:?}");
    assert!(
        given.is_none() || largest.is_some_and(|g| g > 0.0 && g < 2e-5) && told["area"].as_f64() > Some(0.0),
        "{name}: {largest:?}"
    );
    let said: Vec<String> = notes.into_iter().filter(|n| n.contains("are left out")).collect();
    println!("N {name}: {given:?} {said:?}");
    (field(&dir.join(format!("{name}.vtu"))), given, said)
}

/// Missed since amendment 8: two nodes are left out.
#[test]
#[ignore = "misses its limit (ADR 1828, amendment 10)"]
fn n4_equal_cells_known_miss() {
    let dir = scratch("n4");
    n_whole(&dir, "finite");
    let (_, given, said) = n_piece(&dir, "equal", 1, "");
    assert!(given.is_none() && said.is_empty(), "N4: {given:?} {said:?}");
}

#[test]
fn n_a_cut_through_both_bodies_of_a_contact() {
    let dir = scratch("n");
    n_whole(&dir, "small");
    let piece = |name: &str, k: usize, solver: &str| n_piece(&dir, name, k, solver);
    let (equal, ..) = piece("equal", 1, "");
    let largest = (0..equal.points.len())
        .map(|n| apart(equal.at(n), [0.0; 3]))
        .fold(0.0, f64::max);
    for (name, k, solver) in [
        ("finer2", 2, ""),
        ("finer3", 3, ""),
        ("finer4", 4, ""),
        ("steps", 2, "[contact_solver]\nsteps = 3\n\n"),
        ("small", 2, "[contact_solver]\nsliding = \"small\"\n\n"),
    ] {
        let (fine, given, said) = piece(name, k, solver);
        // the nodes of the shaft on the cut at the contact
        let most = 3 * k as u64 + 1;
        assert!(given.is_some_and(|n| n > 0 && n <= most), "{name}: {given:?} of {most}");
        assert_eq!(said.len(), 1, "{name}: {said:?}");
        let inside = corners().into_iter().filter(|(_, x)| x[2] < HIGH / 2.0 - 1e-9);
        let off = inside.map(|(b, x)| apart(fine.at(fine.find(b, x)), equal.at(equal.find(b, x))) / largest);
        let off = off.fold(0.0, f64::max);
        println!("N3 {name}: inside {off:.2e}");
        assert!(off <= 0.05, "{name}: {off}");
    }
}

/// What stands in each row of nodes at the contact of a run, by the height of the row in um.
struct Rows {
    /// The mean pressure on the first surface, Pa.
    pressure: BTreeMap<i64, f64>,
    /// The largest von Mises stress of each body, Pa.
    stress: [BTreeMap<i64, f64>; 2],
}

fn rows(path: &Path, first: usize) -> Rows {
    let body = field(path).body;
    let f = read_fe_vtu(path, &["contact_pressure", "von_mises"]).unwrap();
    let (p, s) = (&f.point_data["contact_pressure"].1, &f.point_data["von_mises"].1);
    let (mut sums, mut stress) = (BTreeMap::new(), [BTreeMap::new(), BTreeMap::new()]);
    for (n, x) in f.points.iter().enumerate() {
        if (x[0].hypot(x[1]) - RADII[1]).abs() > 1e-9 {
            continue;
        }
        let row = (x[2] * 1e6).round() as i64;
        let most: &mut f64 = stress[body[n]].entry(row).or_insert(0.0);
        *most = most.max(s[n]);
        if body[n] == first {
            let (sum, count) = sums.entry(row).or_insert((0.0, 0.0));
            (*sum, *count) = (*sum + p[n], *count + 1.0);
        }
    }
    let pressure = sums.into_iter().map(|(row, (sum, n))| (row, sum / n)).collect();
    Rows { pressure, stress }
}

/// The largest part by which a row of `a` up to the height `to`, um, is off the same row of `b`.
fn rows_off(a: &BTreeMap<i64, f64>, b: &BTreeMap<i64, f64>, to: i64) -> f64 {
    a.range(..=to).map(|(z, x)| (x / b[z] - 1.0).abs()).fold(0.0, f64::max)
}

/// The mean of the rows up to the height `to`, um.
fn mean_to(a: &BTreeMap<i64, f64>, to: i64) -> f64 {
    let v: Vec<f64> = a.range(..=to).map(|e| *e.1).collect();
    v.iter().sum::<f64>() / v.len() as f64
}

#[test]
fn p_bricks_with_other_cells_on_the_two_sides_of_a_contact_that_is_cut() {
    let missed = bricks_missed("small");
    assert!(missed.is_empty(), "{missed:#?}");
}

/// Missed on Linux: with this sliding the finished run has several answers.
#[test]
#[ignore = "misses its limit (ADR 1828, amendment 10)"]
fn p_bricks_with_the_default_sliding_in_the_finished_run_known_miss() {
    let missed = bricks_missed("finite");
    assert!(missed.is_empty(), "{missed:#?}");
}

/// The checks P, Q2 and R2 that miss their limits, with the sliding `finished` in the finished runs.
fn bricks_missed(finished: &str) -> Vec<String> {
    let dir = scratch(&format!("p-{finished}"));
    let bricks = |high: f64, cells: [[usize; 3]; 2]| {
        [0, 1].map(|b| {
            let flat = hex_box([0.0; 3], cells[b].map(|n| n as f64), cells[b]).unwrap();
            bent(flat, round(RADII[b], RADII[b + 1], high, cells[b]))
        })
    };
    let turned = "surfaces = [\"ring_xmin\", \"shaft_xmax\"]";
    let acting = |first: usize, way: &str| {
        let text = acts(2e-5) + &sliding(way);
        if first == 1 {
            text.replace("surfaces = [\"shaft_xmax\", \"ring_xmin\"]", turned)
        } else {
            text
        }
    };
    let solve = |name: &str, parts: &[SolidMesh; 2], more: &str| {
        let text = base(&dir, name, [&parts[0], &parts[1]]) + more;
        run_linear(&dir, name, &text)
    };
    // the finished runs: 3 and 6 facets on the quarter
    for (name, around) in [("coarse", 3), ("whole", 6)] {
        solve(name, &bricks(HIGH, [[6, around, 4]; 2]), &acting(0, finished));
    }
    let names = named(RIGHT[0], RIGHT[1]);
    // 3 cells of the coarser body from the cut, um
    let deep = 2500;
    let mut missed = Vec::new();
    let mut check = |what: String, value: f64, limit: f64| {
        println!("{what}: {value:.4}, limit {limit}");
        if value.is_nan() || value > limit {
            missed.push(format!("{what}: {value:.4} above {limit}"));
        }
    };
    for (pair, along) in [("4 and 6 rows", [4, 6]), ("6 and 4 rows", [6, 4])] {
        let cells = |k: usize| along.map(|n| [6, 6, k * n]);
        let mut means: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
        for first in [0, 1] {
            let fine = format!("fine{}{first}", along[0]);
            solve(&fine, &bricks(HIGH, cells(2)), &acting(first, "small"));
            let fine = rows(&dir.join(fine + ".vtu"), first);
            let piece = |name: &str, whole: &str, sliding: &str| {
                let more = acting(first, sliding) + &cut(&names).replace("whole.vtu", whole);
                let (r, notes) = solve(name, &bricks(HIGH / 2.0, cells(1)), &more);
                let said = notes.iter().filter(|n| n.contains("are left out")).count();
                (rows(&dir.join(format!("{name}.vtu")), first), r, said)
            };
            for (sliding, limits) in [("small", [0.05, 0.05, 0.05]), ("finite", [0.40, 0.12, 0.25])] {
                let of = format!("{pair}, first {}, {sliding}", NAMES[first]);
                let (got, r, said) = piece(&format!("p{}{first}{sliding}", along[0]), "whole.vtu", sliding);
                let fit = &r.report["contacts"]["fit"];
                let told = &fit["nodes_with_given_gap"];
                println!("P1 {of}: {told}, {said} lines");
                let (number, area) = (
                    told["number"].as_u64().unwrap_or(0),
                    told["area"].as_f64().unwrap_or(0.0),
                );
                let row = fit["area"].as_f64().unwrap() / along[first] as f64;
                let fair = (1..=7).contains(&number) && area > 0.0 && area <= 0.5 * row * (1.0 + 1e-9) && said == 1;
                check(format!("P1 {of}"), f64::from(u8::from(!fair)), 0.0);
                println!("   pressure by row {:.0?}", got.pressure);
                println!("   of the whole    {:.0?}", fine.pressure);
                let high = fit["pressure_at_cut"].is_object();
                check(format!("Q2 {of}: a warning"), f64::from(u8::from(high)), 0.0);
                let p = rows_off(&got.pressure, &fine.pressure, deep);
                check(format!("P2/P3 pressure, {of}"), p, limits[0]);
                let mut stress: f64 = 0.0;
                for b in [0, 1] {
                    println!("   von Mises {}: {:.0?}", NAMES[b], got.stress[b]);
                    stress = stress.max(rows_off(&got.stress[b], &fine.stress[b], deep));
                }
                check(format!("P2/P3 von Mises, {of}"), stress, limits[1]);
                let last = got.pressure[&0];
                let far = got.pressure.iter().filter(|(_, x)| (*x / last - 1.0).abs() > 0.1);
                let lowest = far.map(|(z, _)| *z).min();
                println!("   lowest row off the deepest by 10 %, um: {lowest:?} of 10000");
                means.entry(sliding).or_default().push(mean_to(&got.pressure, deep));
                if let [a, b] = means[sliding][..] {
                    check(format!("P4 {pair}, {sliding}"), (a / b - 1.0).abs(), limits[2]);
                }
                if sliding == "small" {
                    let near = got.pressure.iter().rev().take(2);
                    let near = near.map(|(z, x)| x / fine.pressure[z]).fold(0.0, f64::max);
                    check(format!("P5 {of}"), near, 1.5);
                    let (from3, ..) = piece(&format!("c{}{first}", along[0]), "coarse.vtu", sliding);
                    if finished == "small" {
                        let off = |b: usize| rows_off(&from3.stress[b], &fine.stress[b], deep);
                        check(format!("R2 von Mises, {of}"), off(0).max(off(1)), 0.05);
                        let off = rows_off(&from3.pressure, &fine.pressure, deep);
                        check(format!("R2 pressure, {of}"), off, 0.05);
                    }
                    let from3 = rows_off(&from3.pressure, &fine.pressure, deep);
                    check(format!("P6 {of}: with 6 facets over with 3"), p / from3, 1.0);
                }
            }
        }
    }
    missed
}

/// The piece of Q3 with `interference` beside a finished run with 2e-5: its entry `pressure_at_cut`, the lines of the run
/// about it, and whether the report warns.
fn q3(name: &str, interference: f64) -> (serde_json::Value, usize, bool) {
    let dir = scratch(name);
    let [shaft, ring] = fit(HIGH, 1, 0.0);
    run(&dir, "whole", &(base(&dir, "whole", [&shaft, &ring]) + &acts(2e-5)));
    let [shaft, ring] = fit(HIGH / 2.0, 2, 0.0);
    let text = base(&dir, name, [&shaft, &ring]) + &acts(interference) + &cut(&named(RIGHT[0], RIGHT[1]));
    let notes: Rc<RefCell<Vec<String>>> = Rc::default();
    let kept = notes.clone();
    let r = watching(
        move |l: &SolveLine| kept.borrow_mut().extend(l.value["note"].as_str().map(str::to_string)),
        || run(&dir, name, &text),
    );
    let lines = notes
        .take()
        .iter()
        .filter(|n| n.contains("mean pressure on the cut"))
        .count();
    let warned = r.report["warnings"].to_string().contains("mean pressure on the cut");
    let at = r.report["contacts"]["fit"]["pressure_at_cut"].clone();
    println!("Q3 {name}: {at}, {lines} lines, warned {warned}");
    (at, lines, warned)
}

#[test]
fn q3_a_piece_with_another_interference_than_the_finished_run() {
    let (at, lines, warned) = q3("more", 3e-5);
    assert!(at["mean"].as_f64() > at["inside"].as_f64().map(|p| 2.0 * p) && lines == 1 && warned);
}

/// Missed: quadratic cells keep their conditions at the cut, and the nodes that bear there have 2.5 times the pressure.
#[test]
#[ignore = "misses its limit (ADR 1828, addendum to amendment 9)"]
fn q3_a_piece_with_the_same_interference_known_miss() {
    let (at, lines, warned) = q3("same", 2e-5);
    assert!(at.is_null() && lines == 0 && !warned);
}

/// The warnings of a run about the sliding of the finished run.
fn about_sliding(r: &SolidRun) -> Vec<String> {
    let all = r.report["warnings"].as_array().cloned().unwrap_or_default();
    let all = all.iter().filter_map(Value::as_str).map(str::to_string);
    all.filter(|w| w.contains("With the default sliding")).collect()
}

#[test]
fn r4_the_piece_says_that_the_finished_run_had_the_default_sliding() {
    let dir = scratch("r4");
    let names = named(RIGHT[0], RIGHT[1]);
    let piece = |name: &str, more: &str| {
        let [shaft, ring] = fit(HIGH / 2.0, 1, 0.0);
        let text =
            base(&dir, name, [&shaft, &ring]) + &acts(2e-5) + &sliding("small") + &cut(&(more.to_string() + &names));
        let said = about_sliding(&run_linear(&dir, name, &text).0);
        println!("R4 {name}: {said:?}");
        said
    };
    let case = "case = \"whole.toml\"\n";
    n_whole(&dir, "finite");
    let said = piece("default", case);
    assert!(said.len() == 1 && said[0].starts_with("contacts.fit: the finished run has the default sliding"));
    let said = piece("no-case", "");
    assert!(said.len() == 1 && said[0].contains("is not known: give cut_out.case"));
    n_whole(&dir, "small");
    assert!(piece("small", case).is_empty());

    // a finished run whose bodies are tied has no contact
    let [shaft, ring] = fit(HIGH, 1, 0.0);
    let tied = acts(2e-5)
        .replace("[contacts.fit]", "[ties.fit]")
        .replace("interference = 2e-5\n", "");
    run_linear(&dir, "whole", &(base(&dir, "whole", [&shaft, &ring]) + &tied));
    assert!(piece("tied", case).is_empty());
    assert!(piece("tied-no-case", "").is_empty());
}

#[test]
fn r4_a_flat_contact_away_from_the_cut_needs_no_word() {
    let dir = scratch("r4-flat");
    // a block on a block; the piece has the upper half of the lower one
    let text = |name: &str, low: f64| {
        let lower = hex_box([0.0, 0.0, low], [0.01, 0.01, 0.02 - low], [2, 2, 2]).unwrap();
        let upper = hex_box([0.0, 0.0, 0.02], [0.01, 0.01, 0.01], [2, 2, 2]).unwrap();
        let mut s = base(&dir, name, [&lower, &upper]);
        for part in NAMES {
            for (set, k) in [("xmin", "x"), ("ymin", "y")] {
                writeln!(
                    s,
                    "[constraints.{part}_{set}]\nset = \"{part}_{set}\"\ncomponents = [\"{k}\"]\n"
                )
                .unwrap();
            }
        }
        s + "[loads.top]\nkind = \"pressure\"\nset = \"ring_zmax\"\npressure = 1.0e7\n\n\
             [contacts.fit]\nsurfaces = [\"shaft_zmax\", \"ring_zmin\"]\n\n"
    };
    let foot = "[constraints.foot]\nset = \"shaft_zmin\"\ncomponents = [\"z\"]\n\n";
    run_linear(&dir, "whole", &(text("whole", 0.0) + foot));
    let cut = "[cut_out]\nresult = \"whole.vtu\"\ncase = \"whole.toml\"\nsurfaces = [\"shaft_zmin\"]\n\n";
    let said = about_sliding(&run_linear(&dir, "piece", &(text("piece", 0.01) + cut)).0);
    println!("R4 flat: {said:?}");
    assert!(said.is_empty());
}
