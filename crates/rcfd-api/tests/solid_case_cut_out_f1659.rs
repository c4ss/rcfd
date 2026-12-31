//! F-1659 (ADR 1741): a cut-out of a solid takes the displacements and temperature of a finished run. S1, S2, F1: the same
//! cells cut out; H1 to H4, N2: a plate with a hole, coarse as a whole and fine in the cut-out; C1, C2, C3: a finished run
//! with contact; T1: a hot block that is held; X1, X2: refusals, warnings and what was left out. Every value is printed. The
//! planted fault MU2 looks the nodes up in all bodies.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase, SolidOutcome, SolidRun};
use rcfd_fem::builders::tet_box;
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::mesh::FaceRef;
use rcfd_fem::recover::{von_mises, IntegrationPointField};
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::{SolidMesh, SolidResult};
use rcfd_io::vtk::{fe_vtu_string, FeArray, FeCellBlock};
use rcfd_post::solid_output::solid_fields;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

type Point = [f64; 3];

struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value <= limit, &format!("{value:.3e} (limit <= {limit:e})"));
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value > limit, &format!("{value:.3e} (limit > {limit:e})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1659").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(dir: &Path, name: &str, text: &str) -> Box<SolidRun> {
    let file = dir.join(format!("{name}.toml"));
    let text = format!("{text}\n[output]\nvtu = \"{name}.vtu\"\nreport = \"{name}.json\"\n");
    std::fs::write(&file, &text).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(r)) => r,
        Ok(_) => panic!("not a plain run"),
        Err(d) => panic!("{d:?}\n{text}"),
    }
}

fn result(r: &SolidRun) -> &SolidResult {
    match &r.outcome {
        SolidOutcome::Static { result, .. } => result,
        _ => panic!("not static"),
    }
}

fn distance(a: Point, b: Point) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

/// Finds points by their place to 1e-9 m.
struct Places(HashMap<[i64; 3], Vec<usize>>, Vec<Point>);

impl Places {
    fn new(points: Vec<Point>) -> Places {
        let mut map: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
        for (i, p) in points.iter().enumerate() {
            map.entry(p.map(|x| (x / 1e-6).floor() as i64)).or_default().push(i);
        }
        Places(map, points)
    }
    fn find(&self, p: Point) -> Option<usize> {
        let at = p.map(|x| (x / 1e-6).floor() as i64);
        let near = (0..27).filter_map(|i| {
            self.0
                .get(&[at[0] + i % 3 - 1, at[1] + i / 3 % 3 - 1, at[2] + i / 9 - 1])
        });
        near.flatten().copied().find(|&i| distance(self.1[i], p) < 1e-9)
    }
}

/// The largest component difference of the stress between a cut-out and the finished run on the same cells, over the largest
/// von Mises stress of the cut-out.
fn stress_apart(cut: &SolidRun, whole: &SolidRun) -> f64 {
    let field = |r: &SolidRun| IntegrationPointField::from_result(&r.setup.model, result(r)).unwrap();
    let (a, b) = (field(cut), field(whole));
    let places = Places::new(b.positions().to_vec());
    let (mut off, mut largest) = (0.0f64, 0.0f64);
    for (s, x) in a.stress().iter().zip(a.positions()) {
        let other = &b.stress()[places.find(*x).expect("the same cells")];
        largest = largest.max(von_mises(s));
        for k in 0..6 {
            off = off.max((s[k] - other[k]).abs());
        }
    }
    off / largest
}

/// Writes the linear tetrahedra of `parts` side by side as Gmsh 2.2 text; the sets are `<part>_<set>`, the volumes `<part>`.
fn write_msh(path: &Path, parts: &[(&str, &SolidMesh)]) {
    let mesh = assemble_parts(parts).unwrap();
    let mut names = String::new();
    let mut elements: Vec<String> = Vec::new();
    let mut line = |kind: usize, tag: usize, nodes: &[usize]| {
        let ids: Vec<String> = nodes.iter().map(|n| (n + 1).to_string()).collect();
        elements.push(format!("{kind} 2 {tag} {tag} {}", ids.join(" ")));
    };
    let mut tag = 0;
    for (part, own) in parts {
        for face in own.surface_set_names() {
            tag += 1;
            writeln!(names, "2 {tag} \"{part}_{face}\"").unwrap();
            for &f in mesh.surface_set(&format!("{part}.{face}")).unwrap() {
                line(2, tag, &mesh.face_nodes(f));
            }
        }
    }
    for (part, _) in parts {
        tag += 1;
        writeln!(names, "3 {tag} \"{part}\"").unwrap();
        for &e in mesh.element_set(&format!("{part}.all")).unwrap() {
            line(4, tag, mesh.element_nodes(e));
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
    s += "$EndElements\n";
    std::fs::write(path, s).unwrap();
}

/// Tetrahedra on a grid of `cells`, the node `(i, j, k)` of the grid at `place(i, j, k)`; the sets are those of a box.
fn mapped(cells: [usize; 3], place: impl Fn(usize, usize, usize) -> Point) -> SolidMesh {
    let flat = tet_box([0.0; 3], cells.map(|n| n as f64), cells).unwrap();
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

/// `[constraints.<n>]` of zero displacement, one per `(set, component)`.
fn held(sets: &[(&str, &str)]) -> String {
    let mut s = String::new();
    for (i, (set, k)) in sets.iter().enumerate() {
        writeln!(s, "[constraints.c{i}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n").unwrap();
    }
    s
}

const STEEL: &str = "[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\nexpansion = 1.2e-5\n\n";

/// A quarter of a ring from the bore at 20 mm outward: `rings` cells of 10 mm, 6 around, 2 through; sets `xmin` (bore),
/// `xmax`, `ymin` (y = 0), `ymax` (x = 0), `zmin`, `zmax`.
fn ring(kind: &str, rings: usize) -> String {
    let (element, hex20) = match kind {
        "Tet4" => ("tet4", false),
        "Tet10" => ("tet10", false),
        "Hex8" => ("hex8", false),
        _ => ("hex8", true),
    };
    format!(
        "[mesh]\nelement = \"{element}\"\norigin = [0.02, 0.0, 0.0]\nlengths = [{:?}, {:?}, 0.01]\n\
         divisions = [{rings}, 6, 2]\n\n[mesh_map]\nkind = \"polar\"\nhex20 = {hex20}\n\n{STEEL}{}\
         [loads.bore]\nkind = \"pressure\"\nset = \"xmin\"\npressure = 5.0e7\n\n",
        0.01 * rings as f64,
        PI / 2.0,
        held(&[("ymin", "y"), ("ymax", "x"), ("zmin", "z")])
    )
}

#[test]
fn s1_s2_f1_the_same_cells_cut_out() {
    let mut c = Checks(Vec::new());
    for kind in ["Tet4", "Hex8", "Tet10", "Hex20"] {
        let dir = scratch(&format!("same-{kind}"));
        let whole = format!(
            "{}[loads.pull]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [8.0e7, 0.0, 0.0]\n\n\
             [temperature]\nreference = 293.15\n\n[temperature.materials.steel]\nconductivity = [45.0]\n\n\
             [temperature.boundaries.hot]\nsurface = \"xmin\"\ntemperature = 500.0\n\n\
             [temperature.boundaries.cold]\nsurface = \"xmax\"\ntemperature = 300.0\n",
            ring(kind, 4)
        );
        let whole = run(&dir, "whole", &whole);
        assert!(whole
            .setup
            .model
            .mesh()
            .blocks()
            .iter()
            .all(|b| b.kind().name() == kind));
        let text = format!(
            "{}[cut_out]\nresult = \"whole.vtu\"\nsurfaces = [\"xmax\"]\n\n\
             [temperature]\nreference = 293.15\ncut_out = true\n",
            ring(kind, 2)
        );
        let cut = run(&dir, "cut", &text);
        c.at_most(&format!("S1 {kind}, stress"), stress_apart(&cut, &whole), 1e-8);
        let said = &cut.report["cut_out"];
        println!("S1 {kind}, report {said}");
        let at_cut = &said["surfaces"]["xmax"];
        c.at_most(
            &format!("S2 {kind}, stress at the cut"),
            at_cut["stress_difference"].as_f64().unwrap(),
            1e-8,
        );
        c.holds(
            &format!("S2 {kind}, warnings"),
            cut.report.get("warnings").is_none(),
            "none",
        );

        let (model, solved) = (&cut.setup.model, result(&cut));
        let (dofs, re) = (solved.dofs(), solved.reactions().unwrap());
        let load = nodal_load_vector(model, &[]).unwrap();
        let sum = |v: &[f64], k: usize, nodes: &mut dyn Iterator<Item = usize>| -> f64 {
            nodes.map(|n| v[dofs.equation(n, k).unwrap()]).sum()
        };
        let all = model.mesh().nodes().len();
        let size = 5.0e7 * 0.02 * 0.01;
        let left = (0..3).map(|k| (sum(re, k, &mut (0..all)) + sum(&load, k, &mut (0..all))).abs());
        c.at_most(
            &format!("F1 {kind}, sum of the forces"),
            left.fold(0.0, f64::max) / size,
            1e-9,
        );
        let nodes = model.mesh().surface_set_nodes("xmax").unwrap();
        let told = (0..3).map(|k| {
            let own = sum(re, k, &mut nodes.iter().copied());
            (at_cut["force"][k].as_f64().unwrap() - own).abs()
        });
        c.at_most(
            &format!("F1 {kind}, force of the report"),
            told.fold(0.0, f64::max) / size,
            1e-9,
        );
    }
    c.finish();
}

/// The radius of the hole.
const HOLE: f64 = 0.01;

/// A quarter of a plate with a hole, half width 10 radii, thickness half a radius: rings of cells at the radii `inner` (in
/// units of the hole), then `outer` rings to the edge of the plate. With `outer` the set `xmax` is split into `side` (x = 10
/// radii) and `top`.
fn plate(around: usize, inner: &[f64], outer: usize) -> SolidMesh {
    let last = inner.len() - 1;
    let place = |i: usize, j: usize, k: usize| {
        let phi = PI / 2.0 * j as f64 / around as f64;
        // exact on the planes of symmetry
        let (s, c) = (
            if j == 0 { 0.0 } else { phi.sin() },
            if j == around { 0.0 } else { phi.cos() },
        );
        let r = inner[i.min(last)];
        let edge = 10.0 / s.max(c);
        let r = if i > last {
            r + (edge - r) * (i - last) as f64 / outer as f64
        } else {
            r
        };
        [HOLE * r * c, HOLE * r * s, 0.5 * HOLE * k as f64]
    };
    let mesh = mapped([last + outer, around, 1], place);
    if outer == 0 {
        return mesh;
    }
    let mut out = SolidMesh::new(mesh.nodes().to_vec()).unwrap();
    for b in mesh.blocks() {
        out.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    out.add_element_set("all", mesh.element_set("all").unwrap().to_vec())
        .unwrap();
    for set in mesh.surface_set_names().filter(|s| *s != "xmax") {
        out.add_surface_set(set, mesh.surface_set(set).unwrap().to_vec())
            .unwrap();
    }
    let at_side = |f: &FaceRef| {
        let nodes = mesh.face_nodes(*f);
        nodes.iter().all(|&n| mesh.nodes()[n][0] > HOLE * (10.0 - 1e-9))
    };
    let (side, top) = mesh.surface_set("xmax").unwrap().iter().partition(|f| at_side(f));
    out.add_surface_set("side", side).unwrap();
    out.add_surface_set("top", top).unwrap();
    out
}

fn equal_rings(to: f64, n: usize) -> Vec<f64> {
    (0..=n).map(|i| 1.0 + (to - 1.0) * i as f64 / n as f64).collect()
}

fn plate_case(dir: &Path, name: &str, mesh: &SolidMesh, more: &str) -> String {
    write_msh(&dir.join(format!("{name}.msh")), &[("p", mesh)]);
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{name}.msh\"\nquadratic = true\n\n{STEEL}{}{more}",
        held(&[("p_ymin", "y"), ("p_ymax", "x"), ("p_zmin", "z")])
    )
}

/// The largest von Mises stress at a node of the edge of the hole.
fn peak(r: &SolidRun) -> f64 {
    let model = &r.setup.model;
    let stress = solid_fields(model, result(r)).unwrap().stress;
    let nodes = model.mesh().surface_set_nodes("p_xmin").unwrap();
    let at = |n: usize| von_mises(&std::array::from_fn(|k| stress[6 * n + k]));
    nodes.into_iter().map(at).fold(0.0, f64::max)
}

fn timed(dir: &Path, name: &str, text: &str) -> (Box<SolidRun>, f64) {
    let once = || {
        let start = Instant::now();
        (run(dir, name, text), start.elapsed().as_secs_f64())
    };
    let (_, first) = once();
    let (r, second) = once();
    (r, first.min(second))
}

fn warned(r: &SolidRun) -> bool {
    println!("warnings {}", r.report["warnings"]);
    let list = r.report["warnings"].as_array();
    list.is_some_and(|l| {
        l.iter()
            .any(|w| w.as_str().unwrap().contains("cut_out.surfaces: at 'p_xmax'"))
    })
}

fn difference_at_cut(r: &SolidRun) -> f64 {
    println!("report {}", r.report["cut_out"]);
    r.report["cut_out"]["surfaces"]["p_xmax"]["stress_difference"]
        .as_f64()
        .unwrap()
}

const PULL: &str = "[loads.pull]\nkind = \"traction\"\nset = \"p_side\"\ntraction = [1.0e8, 0.0, 0.0]\n";
const CUT: &str = "[cut_out]\nresult = \"coarse.vtu\"\nsurfaces = [\"p_xmax\"]\n";

#[test]
fn h1_h2_h3_h4_n2_a_plate_with_a_hole() {
    let mut c = Checks(Vec::new());
    let dir = scratch("plate");
    let coarse = plate(6, &[1.0, 2.0, 4.0], 3);
    let coarse = run(&dir, "coarse", &plate_case(&dir, "coarse", &coarse, PULL));
    let fine = plate(32, &equal_rings(4.0, 16), 54);
    let (fine, fine_time) = timed(&dir, "fine", &plate_case(&dir, "fine", &fine, PULL));
    let detail = plate(32, &equal_rings(4.0, 16), 0);
    let (cut, cut_time) = timed(&dir, "cut", &plate_case(&dir, "cut", &detail, CUT));
    let cells = |r: &SolidRun| r.setup.model.mesh().n_elements();
    println!(
        "H cells: coarse {}, fine {}, cut-out {}",
        cells(&coarse),
        cells(&fine),
        cells(&cut)
    );

    let best = peak(&fine);
    println!(
        "H1 peaks: fine {best:.5e}, cut-out {:.5e}, coarse {:.5e} Pa",
        peak(&cut),
        peak(&coarse)
    );
    c.at_most("H1", (peak(&cut) - best).abs() / best, 0.02);
    c.above("H2", (peak(&coarse) - best).abs() / best, 0.04);
    println!("H3 times: fine {fine_time:.2} s, cut-out {cut_time:.2} s");
    c.at_most("H3", cut_time / fine_time, 0.25);
    c.at_most("H4", difference_at_cut(&cut), 0.1);
    c.holds("H4 warning", !warned(&cut), "none");

    let close = plate(32, &equal_rings(1.1, 2), 0);
    let close = run(&dir, "close", &plate_case(&dir, "close", &close, CUT));
    println!("N2 peak {:.5e} Pa", peak(&close));
    c.above("N2", difference_at_cut(&close), 0.1);
    c.holds("N2 warning", warned(&close), "given");
    c.finish();
}

/// The interference of the fit.
const FIT: f64 = 2.0e-5;

/// A quarter of a cylinder between two radii, 3 cells along the radius, 16 around, `along` of 2.5 mm along the axis.
fn quarter(a: f64, b: f64, along: usize) -> SolidMesh {
    mapped([3, 16, along], |i, j, k| {
        let phi = PI / 2.0 * j as f64 / 16.0;
        let (s, c) = (
            if j == 0 { 0.0 } else { phi.sin() },
            if j == 16 { 0.0 } else { phi.cos() },
        );
        let r = a + (b - a) * i as f64 / 3.0;
        [r * c, r * s, 0.0025 * k as f64]
    })
}

const FIT_CONTACT: &str = "[contacts.fit]\nsurfaces = [\"shaft_xmax\", \"ring_xmin\"]\ninterference = 2.0e-5\n\n";

fn fit_case(dir: &Path, name: &str, parts: &[(&str, &SolidMesh)], more: &str) -> String {
    write_msh(&dir.join(format!("{name}.msh")), parts);
    let mut s = format!("[mesh]\nsource = \"file\"\nfile = \"{name}.msh\"\nquadratic = true\n\n");
    for (part, _) in parts {
        let e = if *part == "ring" { 7.0e10 } else { 2.1e11 };
        writeln!(
            s,
            "[materials.{part}]\nelement_set = \"{part}\"\nyoungs_modulus = {e:?}\npoisson_ratio = 0.3\n"
        )
        .unwrap();
        for (set, k) in [("ymin", "y"), ("ymax", "x"), ("zmin", "z")] {
            writeln!(
                s,
                "[constraints.{part}_{set}]\nset = \"{part}_{set}\"\ncomponents = [\"{k}\"]\n"
            )
            .unwrap();
        }
    }
    s + more
}

/// The mean of `contact_pressure` over the nodes of the shaft's surface below the height `below`.
fn mean_pressure(dir: &Path, name: &str, r: &SolidRun, below: f64) -> f64 {
    let vtu = std::fs::read_to_string(dir.join(format!("{name}.vtu"))).unwrap();
    let at = vtu.find("Name=\"contact_pressure\"").unwrap();
    let body = &vtu[at + vtu[at..].find('>').unwrap() + 1..];
    let p: Vec<f64> = body[..body.find('<').unwrap()]
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    let mesh = r.setup.model.mesh();
    let mut nodes = mesh.surface_set_nodes("shaft_xmax").unwrap();
    nodes.retain(|&n| mesh.nodes()[n][2] < below);
    nodes.iter().map(|&n| p[n]).sum::<f64>() / nodes.len() as f64
}

#[test]
fn c1_c2_c3_a_finished_run_with_contact() {
    let mut c = Checks(Vec::new());
    let dir = scratch("fit");
    let radii = [0.02, 0.04, 0.07];
    let bodies = |along| [quarter(radii[0], radii[1], along), quarter(radii[1], radii[2], along)];
    let [shaft, ring] = bodies(2);
    let whole = fit_case(&dir, "whole", &[("shaft", &shaft), ("ring", &ring)], FIT_CONTACT);
    let whole = run(&dir, "whole", &whole);

    let cut = "[cut_out]\nresult = \"whole.vtu\"\nsurfaces = [\"ring_xmin\"]\n";
    let cut = run(&dir, "cut", &fit_case(&dir, "cut", &[("ring", &ring)], cut));
    println!("C1 report {}", cut.report["cut_out"]);
    c.at_most("C1", stress_apart(&cut, &whole), 1e-8);

    let mesh = whole.setup.model.mesh();
    let u = result(&whole);
    let of = |set: &str| {
        let nodes = mesh.surface_set_nodes(set).unwrap();
        let places = Places::new(nodes.iter().map(|&n| mesh.nodes()[n]).collect());
        (nodes, places)
    };
    let (ring_side, shaft_side) = (of("ring_xmin"), of("shaft_xmax"));
    let (mut own, mut other) = (0.0f64, f64::INFINITY);
    let small = cut.setup.model.mesh();
    for n in small.surface_set_nodes("ring_xmin").unwrap() {
        let x = small.nodes()[n];
        let at = |(nodes, places): &(Vec<usize>, Places)| u.displacement(nodes[places.find(x).unwrap()]).to_vec();
        let mine = result(&cut).displacement(n);
        let apart = |v: Vec<f64>| distance([mine[0], mine[1], mine[2]], [v[0], v[1], v[2]]);
        own = own.max(apart(at(&ring_side)));
        other = other.min(apart(at(&shaft_side)));
    }
    c.at_most("C2 from the ring", own, 1e-12);
    c.above("C2 from the shaft", other, 1e-6);
    println!("C2: the interference is {FIT:e} m");

    let [shaft, ring] = bodies(1);
    let more = format!("{FIT_CONTACT}[cut_out]\nresult = \"whole.vtu\"\nsurfaces = [\"shaft_zmax\", \"ring_zmax\"]\n");
    let half = run(
        &dir,
        "half",
        &fit_case(&dir, "half", &[("ring", &ring), ("shaft", &shaft)], &more),
    );
    println!(
        "C3 contacts: whole {}, half {}",
        whole.report["contacts"], half.report["contacts"]
    );
    let below = 0.0025 - 1e-9;
    let [all, part] = [("whole", &whole), ("half", &half)].map(|(n, r)| mean_pressure(&dir, n, r, below));
    println!("C3 mean pressure: whole {all:.6e}, half {part:.6e} Pa");
    c.at_most("C3", (part - all).abs() / all, 0.01);
    c.finish();
}

/// A block from the box generator.
fn block(element: &str, origin: Point, lengths: Point, divisions: [usize; 3]) -> String {
    format!(
        "[mesh]\nelement = \"{element}\"\norigin = {origin:?}\nlengths = {lengths:?}\ndivisions = {divisions:?}\n\n{STEEL}"
    )
}

/// Writes a finished run on the tetrahedra of `mesh` with the displacement `u` and the temperature `t`, if there is one.
fn write_finished(path: &Path, mesh: &SolidMesh, u: impl Fn(Point) -> Point, t: Option<fn(Point) -> f64>) {
    let x = mesh.nodes();
    let u: Vec<f64> = x.iter().flat_map(|&p| u(p)).collect();
    let t: Vec<f64> = t.iter().flat_map(|t| x.iter().map(|&p| t(p))).collect();
    let mut arrays = vec![FeArray {
        name: "displacement",
        components: 3,
        values: &u,
    }];
    if !t.is_empty() {
        arrays.push(FeArray {
            name: "temperature",
            components: 1,
            values: &t,
        });
    }
    let cells = [FeCellBlock {
        cell_type: 10,
        connectivity: mesh.blocks()[0].connectivity(),
    }];
    std::fs::write(path, fe_vtu_string(x, &cells, &arrays, &[]).unwrap()).unwrap();
}

#[test]
fn t1_a_hot_block_that_is_held_everywhere() {
    let mut c = Checks(Vec::new());
    let dir = scratch("hot");
    let size = [0.1, 0.05, 0.05];
    let mesh = tet_box([0.0; 3], size, [3, 2, 2]).unwrap();
    write_finished(&dir.join("hot.vtu"), &mesh, |_| [0.0; 3], Some(|_| 400.0));
    let text = format!(
        "{}[cut_out]\nresult = \"hot.vtu\"\nsurfaces = [\"xmin\", \"xmax\", \"ymin\", \"ymax\", \"zmin\", \"zmax\"]\n\n\
         [temperature]\nreference = 300.0\ncut_out = true\n",
        block("hex8", [0.0; 3], size, [4, 3, 5])
    );
    let r = run(&dir, "cut", &text);
    let want = -2.0e11 * 1.2e-5 * 100.0 / (1.0 - 2.0 * 0.3);
    let field = IntegrationPointField::from_result(&r.setup.model, result(&r)).unwrap();
    let off = field.stress().iter().flat_map(|s| {
        let direct = (0..3).map(|k| (s[k] - want).abs());
        direct.chain((3..6).map(|k| s[k].abs()))
    });
    println!("T1 closed form {want:.6e} Pa, first point {:?}", field.stress()[0]);
    c.at_most("T1", off.fold(0.0, f64::max) / want.abs(), 1e-8);
    c.finish();
}

fn refused(dir: &Path, text: &str) -> String {
    let file = dir.join("refused.toml");
    std::fs::write(&file, text).unwrap();
    let said = match SolidCase::load(&file) {
        Err(d) => d,
        Ok(case) => case.build().map(|_| ()).expect_err(text),
    };
    said.iter().map(|d| format!("{}: {}\n", d.path, d.message)).collect()
}

#[test]
fn x1_refusals_and_a_detail_that_the_finished_mesh_does_not_have() {
    let mut c = Checks(Vec::new());
    let dir = scratch("refusals");
    let size = [0.1, 0.1, 0.1];
    let mesh = tet_box([0.0; 3], size, [2, 2, 2]).unwrap();
    let stretch = |p: Point| [1e-3 * p[0], 0.0, 0.0];
    write_finished(&dir.join("cold.vtu"), &mesh, stretch, None);
    write_finished(&dir.join("hot.vtu"), &mesh, stretch, Some(|p| 300.0 + 1000.0 * p[0]));
    std::fs::copy(dir.join("cold.vtu"), dir.join("cold.not-a-solution.vtu")).unwrap();
    let cold = std::fs::read_to_string(dir.join("cold.vtu")).unwrap();
    std::fs::write(dir.join("bare.vtu"), cold.replace("\"displacement\"", "\"velocity\"")).unwrap();
    std::fs::write(dir.join("words.vtu"), "solid").unwrap();
    std::fs::write(dir.join("binary.vtu"), cold.replace("\"ascii\"", "\"binary\"")).unwrap();
    let infinite = |p: Point| [if p[0] > 0.09 { f64::INFINITY } else { 0.0 }, 0.0, 0.0];
    write_finished(&dir.join("infinite.vtu"), &mesh, infinite, None);
    let line = [FeCellBlock {
        cell_type: 3,
        connectivity: &[0, 1],
    }];
    let zero = [FeArray {
        name: "displacement",
        components: 3,
        values: &[0.0; 6],
    }];
    let beam = fe_vtu_string(&[[0.0; 3], [0.1, 0.0, 0.0]], &line, &zero, &[]).unwrap();
    std::fs::write(dir.join("beam.vtu"), beam).unwrap();
    // two blocks that touch at x = 0.1 and share no node
    let right = tet_box([0.1, 0.0, 0.0], size, [2, 2, 2]).unwrap();
    let both = assemble_parts(&[("a", &mesh), ("b", &right)]).unwrap();
    let joined: Vec<usize> = both.blocks().iter().flat_map(|b| b.connectivity().to_vec()).collect();
    let mut one_block = SolidMesh::new(both.nodes().to_vec()).unwrap();
    one_block.add_block(mesh.blocks()[0].kind(), joined).unwrap();
    write_finished(&dir.join("two.vtu"), &one_block, |_| [0.0; 3], None);

    let own = block("hex8", [0.05, 0.0, 0.0], [0.05, 0.1, 0.1], [2, 3, 3]);
    let table = |file: &str| format!("[cut_out]\nresult = \"{file}\"\nsurfaces = [\"xmin\"]\n");
    let good = format!("{own}{}", table("cold.vtu"));
    let with = |more: &str| format!("{good}\n{more}");
    let wide = |file: &str| {
        let own = block("hex8", [0.05, 0.0, 0.0], [0.1, 0.1, 0.1], [4, 3, 3]);
        format!("{own}[cut_out]\nresult = \"{file}\"\nsurfaces = [\"ymin\"]\n")
    };
    let load = "[loads.pull]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [1.0e6, 0.0, 0.0]\n";
    let contact = "[contacts.a]\nsurfaces = [\"xmax\", \"ymax\"]\n";
    let cases: Vec<(&str, String, &[&str])> = vec![
        (
            "no result",
            own.clone() + "[cut_out]\nsurfaces = [\"xmin\"]\n",
            &["cut_out.result: required"],
        ),
        (
            "no surfaces",
            own.clone() + "[cut_out]\nresult = \"cold.vtu\"\n",
            &["cut_out.surfaces: required"],
        ),
        (
            "no such file",
            format!("{own}{}", table("missing.vtu")),
            &["cut_out.result: "],
        ),
        (
            "no such surface",
            good.replace("[\"xmin\"]", "[\"top\"]"),
            &["cut_out.surfaces: ", "'top'"],
        ),
        ("distance", with("distance = -1.0\n"), &["cut_out.distance: "]),
        (
            "no displacement",
            format!("{own}{}", table("bare.vtu")),
            &["cut_out.result: ", "'displacement'"],
        ),
        (
            "no vtu",
            format!("{own}{}", table("words.vtu")),
            &["cut_out.result: ", "not a .vtu"],
        ),
        (
            "binary",
            format!("{own}{}", table("binary.vtu")),
            &["cut_out.result: ", "not ASCII"],
        ),
        (
            "not finite",
            format!("{own}{}", table("infinite.vtu")),
            &["cut_out.result: ", "not finite"],
        ),
        (
            "beams",
            format!("{own}{}", table("beam.vtu")),
            &["cut_out.result: ", "VTK type 3"],
        ),
        (
            "not a solution",
            format!("{own}{}", table("cold.not-a-solution.vtu")),
            &["cut_out.result: ", "did not converge"],
        ),
        (
            "heat left out",
            format!("{own}{}", table("hot.vtu")),
            &[
                "cut_out.result: ",
                "temperature.cut_out = true",
                "cut_out.temperature = false",
            ],
        ),
        (
            "no heat to take",
            with("[temperature]\nreference = 300.0\ncut_out = true\n"),
            &["temperature.cut_out: "],
        ),
        (
            "heat without a cut-out",
            own.clone() + "[temperature]\nreference = 300.0\ncut_out = true\n",
            &["cut_out: required"],
        ),
        (
            "two sources of heat",
            with("[temperature]\nreference = 300.0\nuniform = 400.0\ncut_out = true\n"),
            &["temperature.cut_out: one field"],
        ),
        (
            "a node of the cut outside",
            wide("cold.vtu"),
            &["cut_out.surfaces: node ", "0.15", "5.000e-2 m outside", "limit"],
        ),
        (
            "two bodies",
            wide("two.vtu"),
            &["cut_out.surfaces: one body", "two of the finished run"],
        ),
        (
            "a constraint that differs",
            with("[constraints.fix]\nset = \"xmin\"\ncomponents = [\"x\"]\n"),
            &["constraints.fix: node ", "cut face"],
        ),
        (
            "modal",
            with("[analysis]\ntype = \"modal\"\nmodes = 3\n"),
            &["cut_out: does not apply to [analysis]"],
        ),
        (
            "nonlinear",
            with("[nonlinear]\n"),
            &["cut_out: does not apply with [nonlinear]"],
        ),
        (
            "excluded",
            good.replace("\n\n[materials", "\nexcluded_sets = [\"all\"]\n\n[materials"),
            &["mesh.excluded_sets"],
        ),
        (
            "rigid",
            with("[rigid_sets.r]\nset = \"xmax\"\nreference = [0.0, 0.0, 0.0]\n"),
            &["cut_out: does not apply with [rigid_sets]"],
        ),
        (
            "linear",
            with("[linear_constraints.l]\nset = \"xmax\"\ndirection = [1.0, 0.0, 0.0]\n"),
            &["cut_out: does not apply with [linear_constraints]"],
        ),
        (
            "stages",
            with(&format!("{load}\n{contact}\n[contact_solver]\nstages = [[\"pull\"]]\n")),
            &["contact_solver.stages: does not apply"],
        ),
        (
            "friction",
            with(&format!("{contact}friction = 0.1\n")),
            &["contacts.a.friction: does not apply"],
        ),
        (
            "fatigue states",
            with(&format!("{load}\n[fatigue.states]\nlow = []\nhigh = [\"pull\"]\n")),
            &["cut_out: does not apply with [fatigue]"],
        ),
        (
            "a table that heat refuses",
            with("[reduction]\ninterface = \"xmax\"\nmodes = 1\n"),
            &["cut_out: does not apply with [reduction]"],
        ),
        (
            "preload",
            with("[preloads.p]\n"),
            &["cut_out: does not apply with [preloads]"],
        ),
    ];
    for (name, text, want) in cases {
        let said = refused(&dir, &text);
        c.holds(
            &format!("X1 {name}"),
            want.iter().all(|w| said.contains(w)),
            said.trim_end(),
        );
    }

    // the same case as "a node of the cut outside", with a distance that allows it: the field is linear and goes on
    let r = run(&dir, "allowed", &format!("{}distance = 0.06\n", wide("cold.vtu")));
    let said = &r.report["cut_out"];
    let (count, away) = (
        said["nodes_outside"].as_u64(),
        said["largest_distance"].as_f64().unwrap(),
    );
    c.holds(
        "X1 allowed outside",
        count == Some(8) && (away - 0.05).abs() < 1e-9,
        &said.to_string(),
    );
    let mesh = r.setup.model.mesh();
    let off = mesh.surface_set_nodes("ymin").unwrap().into_iter().map(|n| {
        let u = result(&r).displacement(n);
        distance([u[0], u[1], u[2]], stretch(mesh.nodes()[n]))
    });
    c.at_most("X1 its displacement goes on", off.fold(0.0, f64::max) / 1.5e-4, 1e-10);

    // the cut-out is longer than the finished block: the added nodes take the temperature of its end
    let own = block("hex8", [0.05, 0.0, 0.0], [0.1, 0.1, 0.1], [4, 3, 3]);
    let heat = "\n[temperature]\nreference = 300.0\ncut_out = true\n";
    let r = run(&dir, "longer", &format!("{own}{}{heat}", table("hot.vtu")));
    println!("X1 longer {}", r.report["cut_out"]);
    let vtu = rcfd_io::vtu_read::read_fe_vtu(dir.join("longer.vtu"), &["temperature"]).unwrap();
    let t = &vtu.point_data["temperature"].1;
    let want = |p: &Point| 300.0 + 1000.0 * p[0].min(0.1);
    let off = vtu.points.iter().zip(t).map(|(p, t)| (t - want(p)).abs());
    c.at_most("X1 temperature of an added detail", off.fold(0.0, f64::max), 1e-9);
    let away = r.report["cut_out"]["temperature"]["largest_distance"].as_f64().unwrap();
    c.at_most("X1 its distance in the report", (away - 0.05).abs(), 1e-9);
    c.finish();
}

#[test]
fn x2_what_the_cut_out_leaves_out() {
    let mut c = Checks(Vec::new());
    let dir = scratch("left-out");
    let hold = held(&[("xmin", "x"), ("ymin", "y"), ("zmin", "z")]);
    let heat = |reference: f64| format!("[temperature]\nreference = {reference:?}\n");
    let whole = format!(
        "{}{hold}[loads.end]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [1.0e7, 0.0, 0.0]\n\n\
         [loads.weight]\nkind = \"gravity\"\nacceleration = [0.0, 0.0, -9.81]\n\n\
         [node_sets.point]\nbox_min = [-1.0, -1.0, 0.09]\nbox_max = [1.0, 1.0, 1.0]\n\n\
         [loads.knock]\nkind = \"nodal_force\"\nset = \"point\"\nforce = [0.0, 0.0, 10.0]\n\n{}uniform = 350.0\n",
        block("hex8", [0.0; 3], [0.1; 3], [2, 2, 2]).replace("expansion", "density = 7800.0\nexpansion"),
        heat(293.15)
    );
    run(&dir, "whole", &whole);
    let cut = |rows: &str, reference: f64, e: &str| {
        let own = block("hex8", [0.05, 0.0, 0.0], [0.05, 0.1, 0.1], [2, 2, 2]).replace("2.0e11", e);
        let hold = held(&[("ymin", "y"), ("zmin", "z")]);
        let own = own.replace("expansion", "density = 7800.0\nexpansion");
        format!(
            "{own}{hold}[loads.weight]\nkind = \"gravity\"\nacceleration = [0.0, 0.0, -9.81]\n\n\
             [cut_out]\nresult = \"whole.vtu\"\nsurfaces = [\"xmin\"]\n{rows}\n{}cut_out = true\n",
            heat(reference)
        )
    };
    let r = run(&dir, "silent", &cut("", 293.15, "2.0e11"));
    let said = r.report["cut_out"]["left_out"].to_string();
    c.holds("X2 without the case", said.contains("not looked at"), &said);

    let r = run(&dir, "named", &cut("case = \"whole.toml\"\n", 293.15, "2.0e11"));
    let want = serde_json::json!([
        {"table": "loads", "name": "end", "sets": ["xmax"], "sets_in_this_mesh": ["xmax"]},
        {"table": "loads", "name": "knock", "sets": ["point"], "sets_in_this_mesh": []},
    ]);
    let said = &r.report["cut_out"]["left_out"];
    c.holds("X2 with the case", *said == want, &said.to_string());
    let none = r.report.get("warnings").is_none();
    println!("X2 warnings {}", r.report["warnings"]);
    c.holds(
        "X2 no word on equal values",
        none || !r.report["warnings"].to_string().contains("materials"),
        "none",
    );

    let r = run(&dir, "other", &cut("case = \"whole.toml\"\n", 300.0, "1.9e11"));
    let said = r.report["warnings"].to_string();
    let both = said.contains("materials.steel") && said.contains("temperature.reference");
    c.holds("X2 other values", both, &said);

    let nonlinear = whole.replace(
        "[temperature]\nreference = 293.15\nuniform = 350.0\n",
        "[nonlinear]\nsteps = 1\n",
    );
    std::fs::write(dir.join("nonlinear.toml"), nonlinear).unwrap();
    let said = refused(&dir, &cut("case = \"nonlinear.toml\"\n", 293.15, "2.0e11"));
    c.holds(
        "X2 a nonlinear run",
        said.contains("cut_out.case: ") && said.contains("a run with [nonlinear]"),
        said.trim_end(),
    );
    c.finish();
}
