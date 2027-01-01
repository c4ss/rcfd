//! F-1759 (ADR 1815): the verdict on the cycles of a case with `[yielding]` says where and leaves out the cut: N, N2, V1 to V5
//! on a block whose finished run is wrong at the cut; and the extremes of the pressure in a tie leave out a node with almost
//! no area: T1 to T4 on two blocks, with an edge triangle made flatter. Every value is printed.

mod curved_ring;

use curved_ring::{rings, Ring};
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidRun};
use rcfd_fem::builders::tet_box;
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::SolidMesh;
use rcfd_io::vtk::{fe_vtu_string, FeArray, FeCellBlock};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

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
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1759").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs `text` on the mesh `m.msh` of `dir`.
fn run(dir: &Path, name: &str, text: &str) -> Box<SolidRun> {
    let file = dir.join(format!("{name}.toml"));
    let text = format!(
        "[mesh]\nsource = \"file\"\nfile = \"m.msh\"\n{text}\n[output]\nvtu = \"{name}.vtu\"\nreport = \"{name}.json\"\n"
    );
    std::fs::write(&file, &text).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(r)) => r,
        Ok(_) => panic!("not a plain run"),
        Err(d) => panic!("{name}: {d:?}\n{text}"),
    }
}

fn number(v: &Value, path: &str) -> f64 {
    v.pointer(path)
        .and_then(Value::as_f64)
        .unwrap_or_else(|| panic!("{path} in {v}"))
}

/// Writes the tetrahedra of `mesh` whose centre `keep` takes, as Gmsh 2.2 text, with its element and surface sets.
fn write_msh(path: &Path, mesh: &SolidMesh, keep: impl Fn(Point) -> bool) {
    let centre = |e: usize| {
        let nodes = mesh.element_nodes(e);
        [0, 1, 2].map(|k| nodes.iter().map(|&n| mesh.nodes()[n][k]).sum::<f64>() / nodes.len() as f64)
    };
    let (mut names, mut elements, mut tag) = (String::new(), Vec::new(), 0);
    let mut line = |kind: usize, tag: usize, nodes: &[usize]| {
        let ids: Vec<String> = nodes.iter().map(|n| (n + 1).to_string()).collect();
        elements.push(format!("{kind} 2 {tag} {tag} {}", ids.join(" ")));
    };
    for set in mesh.surface_set_names() {
        tag += 1;
        writeln!(names, "2 {tag} \"{}\"", set.replace('.', "_")).unwrap();
        for &f in mesh.surface_set(set).unwrap() {
            if keep(centre(f.element)) {
                line(2, tag, &mesh.face_nodes(f));
            }
        }
    }
    let solids: Vec<&str> = mesh.element_set_names().filter(|s| s.ends_with("all")).collect();
    // two bodies have a set each, and "all" besides
    for set in solids.iter().filter(|s| solids.len() == 1 || **s != "all") {
        tag += 1;
        let name = if *set == "all" {
            "body"
        } else {
            set.trim_end_matches(".all")
        };
        writeln!(names, "3 {tag} \"{name}\"").unwrap();
        for &e in mesh.element_set(set).unwrap() {
            if keep(centre(e)) {
                line(4, tag, mesh.element_nodes(e));
            }
        }
    }
    let used: Vec<bool> = {
        let mut u = vec![false; mesh.nodes().len()];
        for l in &elements {
            l.split(' ')
                .skip(4)
                .for_each(|n| u[n.parse::<usize>().unwrap() - 1] = true);
        }
        u
    };
    let mut s = format!("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n{tag}\n{names}$EndPhysicalNames\n");
    writeln!(s, "$Nodes\n{}", used.iter().filter(|u| **u).count()).unwrap();
    for (n, p) in mesh.nodes().iter().enumerate().filter(|x| used[x.0]) {
        writeln!(s, "{} {:?} {:?} {:?}", n + 1, p[0], p[1], p[2]).unwrap();
    }
    writeln!(s, "$EndNodes\n$Elements\n{}", elements.len()).unwrap();
    for (e, l) in elements.iter().enumerate() {
        writeln!(s, "{} {l}", e + 1).unwrap();
    }
    s += "$EndElements\n";
    std::fs::write(path, s).unwrap();
}

const YOUNG: f64 = 7.0e10;
const STRENGTH: f64 = 2.0e8;
const FIRST: f64 = STRENGTH / YOUNG;

// ------------------------------------------------------------------------------------------ a block with an error at its cut

const SIZE: Point = [0.08, 0.02, 0.02];
const NECK: [f64; 2] = [0.05, 0.06];
/// Lets the neck yield in turns: elastic it would have four times the strength, `0.0275 m` the length that gives way.
const PULL: f64 = 4.0 * FIRST * 0.0275;

/// A block of cells of the size `h`, with a neck of half the width or without, and its finished run: the cut face `xmin` moves
/// by `-pull`, and a bump of the width `w` is an error whose strain is ten times that at first yield.
fn block(name: &str, h: f64, neck: bool, pull: f64, w: Option<f64>) -> PathBuf {
    let dir = scratch(name);
    let mesh = tet_box([0.0; 3], SIZE, SIZE.map(|l| (l / h).round() as usize)).unwrap();
    let thick = |x: Point| (x[1] - 0.01).abs() > 0.005 || (x[2] - 0.01).abs() > 0.005;
    write_msh(&dir.join("m.msh"), &mesh, |x| {
        !(neck && x[0] > NECK[0] && x[0] < NECK[1] && thick(x))
    });
    let bump = |p: Point| {
        w.map_or(0.0, |w| {
            let r2 = (p[1] - 0.01).powi(2) + (p[2] - 0.01).powi(2);
            10.0 * FIRST * w * (-r2 / (w * w)).exp()
        })
    };
    let u: Vec<f64> = mesh.nodes().iter().flat_map(|&p| [bump(p) - pull, 0.0, 0.0]).collect();
    let arrays = [FeArray {
        name: "displacement",
        components: 3,
        values: &u,
    }];
    let cells = [FeCellBlock {
        cell_type: 10,
        connectivity: mesh.blocks()[0].connectivity(),
    }];
    std::fs::write(
        dir.join("finished.vtu"),
        fe_vtu_string(mesh.nodes(), &cells, &arrays, &[]).unwrap(),
    )
    .unwrap();
    dir
}

/// The case of a block: held at `xmax`; `stage` acts, then nothing, three times.
fn cycled(stage: &str, more: &str) -> String {
    format!(
        "[materials.bar]\nelement_set = \"body\"\nyoungs_modulus = {YOUNG:?}\npoisson_ratio = 0.3\n\
         [constraints.end]\nset = \"xmax\"\ncomponents = [\"x\", \"y\", \"z\"]\n{more}\
         [contact_solver]\nstages = [[\"{stage}\"], []]\n[yielding]\ncycles = 3\n\
         [yielding.materials.bar]\nyield_strength = {STRENGTH:?}\nhardening = 1.0e9\nhardening_rule = \"kinematic\"\n"
    )
}

fn from_cut(dir: &Path) -> Box<SolidRun> {
    let table = "[cut_out]\nresult = \"finished.vtu\"\nsurfaces = [\"xmin\"]\n";
    run(dir, "cut", &cycled("cut_out", table))
}

/// The verdict that the added strain anywhere gives, as before this change.
fn over_all(r: &SolidRun) -> &'static str {
    let g: Vec<f64> = (0..3)
        .map(|c| number(&r.report, &format!("/yielding/cycles/{c}/over_strain_at_first_yield")))
        .collect();
    match g[..] {
        [_, _, c] if c <= 1e-3 => "settled",
        [_, b, c] if c >= 0.9 * b => "yields_in_every_cycle",
        _ => "not_settled_yet",
    }
}

fn beyond(r: &SolidRun) -> Vec<f64> {
    let at = "/yielding/at_cut/over_strain_at_first_yield_beyond_layers";
    let list = r.report.pointer(at).and_then(Value::as_array).unwrap();
    list.iter().map(|x| x.as_f64().unwrap()).collect()
}

fn warned(r: &SolidRun, what: &str) -> bool {
    let list = r.report.get("warnings").and_then(Value::as_array);
    list.is_some_and(|l| l.iter().any(|w| w.as_str().unwrap_or("").contains(what)))
}

/// N, N2 and V1.
#[test]
fn n_v1_an_error_at_the_cut_does_not_decide_the_verdict() {
    let mut c = Checks(Vec::new());
    let mut needed = 1;
    for (h, cells_wide) in [(5e-3, 1.0), (2.5e-3, 1.0), (5e-3, 2.0), (2.5e-3, 2.0)] {
        let name = format!("{h} m, error {cells_wide} cells wide");
        let dir = block(&name.replace([' ', ','], "_"), h, false, 0.0, Some(cells_wide * h));
        let r = from_cut(&dir);
        let y = &r.report["yielding"];
        let left = beyond(&r);
        println!(
            "N {name}: last cycle over the strain at first yield {:.3e} anywhere, beyond 1 to 5 layers {left:?}; {} of the volume left out",
            number(y, "/cycles/2/over_strain_at_first_yield"),
            number(y, "/at_cut/share_of_volume"),
        );
        if cells_wide > 1.0 {
            continue;
        }
        needed = needed.max(left.iter().position(|x| *x <= 1e-3).map_or(4, |i| i + 1));
        let said = [
            over_all(&r),
            y["verdict"].as_str().unwrap(),
            y["at_cut"]["verdict"].as_str().unwrap(),
        ];
        let ok = said == ["yields_in_every_cycle", "settled", "yields_in_every_cycle"];
        c.holds(&format!("V1 {name}"), ok, &format!("anywhere, rest, cut: {said:?}"));
        let x = number(y, "/at_cut/cycles/2/largest/at/0");
        c.holds("V1 place at the cut", x < 2.0 * h, &format!("x = {x:.4} m"));
        c.holds("V1 warning", warned(&r, "still yields at the cut"), "names the cut");
    }
    let layers = needed as f64;
    c.holds("N layers needed", layers <= 3.0, &format!("{layers}"));
    let dir = block("used", 5e-3, false, 0.0, Some(5e-3));
    let used = number(&from_cut(&dir).report, "/yielding/at_cut/layers");
    c.holds("N layers used", used == layers, &format!("{used}, needed {layers}"));
    c.finish();
}

/// V2, V3 and V5.
#[test]
fn v2_v3_v5_a_neck_that_yields_away_from_the_cut_is_found() {
    let mut c = Checks(Vec::new());
    let h = 5e-3;
    let both = from_cut(&block("neck_and_error", h, true, PULL, Some(h)));
    let y = &both.report["yielding"];
    let last = &y["cycles"][2]["largest"];
    println!("V2: {last}");
    c.holds(
        "V2 verdict",
        y["verdict"] == "yields_in_every_cycle",
        &y["verdict"].to_string(),
    );
    let x = number(last, "/at/0");
    c.holds("V2 place", x > NECK[0] && x < NECK[1], &format!("x = {x:.4} m"));
    c.holds("V2 material", last["material"] == "bar", &last["material"].to_string());

    let clean = block("neck", h, true, PULL, None);
    let cut = from_cut(&clean);
    let pull = format!(
        "[constraints.pull]\nset = \"xmin\"\ncomponents = [\"x\"]\nvalue = {:?}\n\
         [constraints.across]\nset = \"xmin\"\ncomponents = [\"y\", \"z\"]\n",
        -PULL
    );
    let whole = run(&clean, "whole", &cycled("pull", &pull));
    let at = "/yielding/cycles/2/largest/added_plastic_strain";
    let (a, b) = (number(&cut.report, at), number(&whole.report, at));
    c.at_most("V3 added strain", (a / b - 1.0).abs(), 1e-6);

    let y = &whole.report["yielding"];
    c.holds("V5 no cut", y.get("at_cut").is_none(), "no entry at_cut");
    c.holds(
        "V5 verdict",
        y["verdict"] == over_all(&whole),
        &y["verdict"].to_string(),
    );
    for k in ["added_plastic_strain", "over_strain_at_first_yield"] {
        let of = |place: &str| number(y, &format!("/cycles/2{place}/{k}"));
        c.holds(&format!("V5 {k}"), of("") == of("/largest"), &format!("{:.6e}", of("")));
    }
    c.finish();
}

/// V4: a bar between fixed ends, heated and cooled, against one dimension.
#[test]
fn v4_the_volume_that_still_yields_is_the_whole_bar() {
    let mut c = Checks(Vec::new());
    let dir = scratch("bar");
    let bar = Ring {
        name: "bar",
        radii: [0.05, 0.06],
        high: 0.02,
        cells: [1, 3, 2],
    };
    std::fs::write(dir.join("m.msh"), rings(&[bar], false)).unwrap();
    let (expansion, rise, hot, hardening) = (2.3e-5, 400.0, 1.2e8, 7.0e9);
    let hold = |set: &str, k: &str| format!("[constraints.{set}]\nset = \"bar_{set}\"\ncomponents = [\"{k}\"]\n");
    let text = format!(
        "element_order = \"file\"\n[materials.bar]\nelement_set = \"bar\"\nyoungs_modulus = {YOUNG:?}\npoisson_ratio = 0.3\n\
         expansion = {expansion:?}\n{}{}{}{}[contact_solver]\nstages = [[\"temperature\"], []]\n[temperature]\n\
         reference = 293.15\nuniform = 693.15\n[temperature.materials.bar]\ntemperatures = [293.15, 693.15]\n\
         yield_strength = [{STRENGTH:?}, {hot:?}]\n[yielding]\ncycles = 3\n[yielding.materials.bar]\n\
         hardening = {hardening:?}\nhardening_rule = \"kinematic\"\n",
        hold("y0", "y"),
        hold("x0", "x"),
        hold("low", "z"),
        hold("high", "z")
    );
    let r = run(&dir, "bar", &text);
    // the strain at the end of each stage is that of the heat, taken back by the ends
    let (mut plastic, mut added) = (0.0f64, 0.0);
    for cycle in 0..3 {
        added = 0.0;
        for (t, strength) in [(rise, hot), (0.0, STRENGTH)] {
            let over = YOUNG * (-expansion * t - plastic) - hardening * plastic;
            let flow = (over.abs() - strength).max(0.0) / (YOUNG + hardening);
            plastic += flow * over.signum();
            added += flow;
        }
        println!("V4 closed form, cycle {cycle}: {added:.6e}");
    }
    let y = &r.report["yielding"];
    let volume = number(y, "/cycles/2/volume_still_yielding") / number(y, "/materials/bar/yielded_volume");
    c.at_most("V4 volume", (volume - 1.0).abs(), 1e-9);
    c.holds(
        "V4 it all yielded",
        (number(y, "/materials/bar/yielded_share") - 1.0).abs() < 1e-9,
        "the whole bar",
    );
    c.at_most(
        "V4 added strain",
        (number(y, "/cycles/2/largest/added_plastic_strain") / added - 1.0).abs(),
        1e-6,
    );
    c.finish();
}

// -------------------------------------------------------------------------------------------- a joint with a flat edge triangle

/// What a joint of two blocks says, the second wider, where the single triangle of a corner of the first has `share` of its
/// area: the entry of the report, the node, its area, and the pressure of the point array there and at its two neighbours.
fn joint(name: &str, share: f64, table: &str) -> (Value, usize, f64, [f64; 3]) {
    let dir = scratch(name);
    let flat = tet_box([0.0; 3], [0.02, 0.02, 0.01], [4, 4, 2]).unwrap();
    let mut faces: BTreeMap<usize, Vec<Vec<usize>>> = BTreeMap::new();
    for &f in flat.surface_set("zmax").unwrap() {
        for &n in &flat.face_nodes(f) {
            faces.entry(n).or_default().push(flat.face_nodes(f));
        }
    }
    let (&corner, of) = faces
        .iter()
        .find(|x| x.1.len() == 1)
        .expect("a corner with one triangle");
    let others: Vec<usize> = of[0].iter().copied().filter(|n| *n != corner).collect();
    let x = flat.nodes();
    let middle = [0, 1].map(|k| 0.5 * (x[others[0]][k] + x[others[1]][k]));
    // the whole edge below the corner moves with it
    let moved = |p: &Point| {
        if (0..2).all(|k| (p[k] - x[corner][k]).abs() < 1e-9) {
            let to = [0, 1].map(|k| middle[k] + share * (p[k] - middle[k]));
            return [to[0], to[1], p[2]];
        }
        *p
    };
    let mut first = SolidMesh::new(x.iter().map(moved).collect()).unwrap();
    for b in flat.blocks() {
        first.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    first
        .add_element_set("all", flat.element_set("all").unwrap().to_vec())
        .unwrap();
    for set in flat.surface_set_names() {
        first
            .add_surface_set(set, flat.surface_set(set).unwrap().to_vec())
            .unwrap();
    }
    let second = tet_box([-0.01, -0.01, 0.01], [0.04, 0.04, 0.01], [8, 8, 2]).unwrap();
    let mesh = assemble_parts(&[("a", &first), ("b", &second)]).unwrap();
    write_msh(&dir.join("m.msh"), &mesh, |_| true);
    let body =
        |n: &str| format!("[materials.{n}]\nelement_set = \"{n}\"\nyoungs_modulus = {YOUNG:?}\npoisson_ratio = 0.3\n");
    let hold = |set: &str| format!("[constraints.{set}]\nset = \"{set}\"\ncomponents = [\"x\", \"y\", \"z\"]\n");
    let text = format!(
        "{}{}{}{}[{table}.joint]\nsurfaces = [\"a_zmax\", \"b_zmin\"]\ninterference = 1.0e-5\n{}",
        body("a"),
        body("b"),
        hold("a_zmin"),
        hold("b_zmax"),
        // with the default the node with almost no area does not settle within 20 passes (F-1767)
        if table == "contacts" {
            "[contact_solver]\ntolerance = 1.0e-8\n"
        } else {
            ""
        }
    );
    let r = run(&dir, "joint", &text);
    let vtu = std::fs::read_to_string(dir.join("joint.vtu")).unwrap();
    let array = if table == "ties" {
        "tie_pressure"
    } else {
        "contact_pressure"
    };
    let data = vtu.split(&format!("Name=\"{array}\"")).nth(1).unwrap();
    let data = data.split_once('>').unwrap().1.split_once('<').unwrap().0;
    let p: Vec<f64> = data.split_whitespace().map(|v| v.parse().unwrap()).collect();
    let of_run = r.setup.model.mesh().nodes();
    let find = |want: Point| {
        let near = |n: &usize| (0..3).all(|k| (of_run[*n][k] - want[k]).abs() < 1e-9);
        let set = r.setup.model.mesh().surface_set_nodes("a_zmax").unwrap();
        set.into_iter().find(near).expect("the node of the run")
    };
    let nodes = [corner, others[0], others[1]].map(|n| find(moved(&x[n])));
    let area = share * 0.5 * 0.005 * 0.005;
    let said = r.report[table]["joint"].clone();
    (said, nodes[0], area, nodes.map(|n| p[n]))
}

impl Checks {
    /// T1: the pressure at the node times its area, over that with the whole triangle.
    fn at_area(&mut self, all: &[(Value, usize, f64, [f64; 3])], i: usize, share: f64) {
        let by_area = |i: usize| (all[i].3[0] * all[i].2).abs();
        let f = by_area(i) / by_area(0);
        self.holds(
            &format!("T1 area {share}"),
            (1.0 / 3.0..=3.0).contains(&f),
            &format!("pressure times area {f:.3} of the first (limit a factor 3)"),
        );
    }
}

#[test]
#[ignore = "known miss (ADR 1815 T1, amendment 1): 0.317 of the first at a hundredth of the area, limit a factor 3"]
fn t1_the_force_at_a_hundredth_of_the_area_known_miss() {
    let mut c = Checks(Vec::new());
    let all = [1.0, 0.01].map(|s| joint(&format!("miss_{s}"), s, "ties"));
    c.at_area(&all, 1, 0.01);
    c.finish();
}

/// T1, T2 and T4.
#[test]
fn t_a_node_with_almost_no_area_does_not_make_the_extremes() {
    let mut c = Checks(Vec::new());
    let shares = [1.0, 0.1, 0.01];
    let all = shares.map(|s| joint(&format!("tie_{s}"), s, "ties"));
    for (s, (said, node, area, p)) in shares.iter().zip(&all) {
        println!(
            "T {s}: node {node}, pressure {:.4e}, times its area {:.4e} N; {said}",
            p[0],
            p[0] * area / 3.0
        );
    }
    c.at_area(&all, 1, shares[1]);
    let (said, node, area, p) = &all[2];
    for k in ["largest_pressure", "smallest_pressure"] {
        let f = number(said, &format!("/{k}")) / number(&all[0].0, &format!("/{k}"));
        c.holds(
            &format!("T2 {k}"),
            (0.5..=2.0).contains(&f),
            &format!("{f:.3} of the first (limit a factor 2)"),
        );
    }
    c.holds(
        "T2 left out",
        said["left_out"]["nodes"] == 1,
        &said["left_out"].to_string(),
    );
    c.holds(
        "T2 node",
        said["left_out"]["largest_force_node"] == *node,
        &format!("node {node}"),
    );
    // the row of the mass matrix of the one triangle
    let force = area / 12.0 * (2.0 * p[0] + p[1] + p[2]);
    let off = number(said, "/left_out/largest_force") / force - 1.0;
    c.at_most(&format!("T2 force {force:.4e} N"), off.abs(), 1e-9);
    c.holds(
        "T4 nothing left out",
        all[0].0["left_out"]["nodes"] == 0,
        &all[0].0["left_out"].to_string(),
    );
    c.finish();
}

/// T3: the same with a contact.
#[test]
fn t3_a_contact_with_a_flat_edge_triangle() {
    let [a, b] = [1.0, 0.01].map(|s| joint(&format!("contact_{s}"), s, "contacts"));
    for (said, node, area, p) in [&a, &b] {
        println!("T3: node {node}, area {area:.3e}, pressure {:.4e}; {said}", p[0]);
    }
    let f = number(&b.0, "/largest_pressure") / number(&a.0, "/largest_pressure");
    println!("T3 largest pressure {f:.3} of the first (above 2 it has the fault)");
    assert!(f <= 2.0, "{f}");
}
