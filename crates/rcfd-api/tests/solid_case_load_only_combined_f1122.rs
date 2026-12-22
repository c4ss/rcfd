//! F-1122 (ADR 1285): `[load_only.<name>]` together with `mesh.excluded_sets` and with a rigid set over a node set of the
//! case. The combined cases against the same case on a mesh made by hand without the excluded part (K, KT, KR, L2), against the
//! closed form of a bar with a tip mass (C1, C2, N1) and against a model made by library calls (G1, G2, N2), and the
//! refusals (Y, L1). Every value is printed.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase, SolidOutcome};
use rcfd_core::vec3::{cross, Vec3};
use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{Constraint, FaceRef, Load, Material, SolidMesh, SolidModel};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// A list of measured values against their limits; every value is printed, the test fails at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value <= limit, &format!("{value:.6e} (limit <= {limit:e})"));
    }
    fn at_least(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value >= limit, &format!("{value:.6e} (limit >= {limit:e})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

const E: f64 = 2e11;
const RHO: f64 = 7850.0;
const RHO_BLOCK: f64 = 39250.0;
const A: f64 = 0.01;
/// The cells of the section, unequal on purpose.
const Y: [f64; 4] = [0.0, 0.02, 0.05, 0.1];
const Z: [f64; 3] = [0.0, 0.04, 0.1];

// ---------------------------------------------------------------------------------------------------------- the meshes

/// Whether the element set `name` holds a cell with the centroid `c`.
fn in_set(name: &str, c: Vec3) -> bool {
    let x = |lo: f64, hi: f64| c[0] > lo && c[0] < hi;
    match name {
        "bar" => x(0.0, 1.0),
        "block" => x(1.0, 1.2),
        "near" => x(1.0, 1.1),
        "far" => x(1.1, 1.2),
        "lower" => x(1.0, 1.2) && c[2] < 0.04,
        "upper" => x(1.0, 1.2) && c[2] > 0.04,
        "cut" => x(0.9, 1.2) && c[2] > 0.04,
        "link" => x(0.9, 1.1),
        "mid" => x(0.4, 0.6),
        _ => panic!("no set {name}"),
    }
}

const SETS: [&str; 9] = ["bar", "block", "near", "far", "lower", "upper", "cut", "link", "mid"];

fn centroid(mesh: &SolidMesh, e: usize) -> Vec3 {
    let ids = mesh.element_nodes(e);
    let mut c = [0.0; 3];
    for &n in ids {
        for (c, x) in c.iter_mut().zip(mesh.nodes()[n]) {
            *c += x / ids.len() as f64;
        }
    }
    c
}

/// The bar with its block, without the cells of the set `without`: the elements that stay and their nodes in the old
/// order, every set made anew from what stays. This is the mesh by hand; the library's exclusion is not used.
fn mesh_without(tets: bool, without: Option<&str>) -> SolidMesh {
    let size = [1.2, 0.1, 0.1];
    let raw = if tets {
        upgrade_to_tet10(&tet_box([0.0; 3], size, [12, 3, 2]).unwrap())
            .unwrap()
            .0
    } else {
        hex_box([0.0; 3], size, [48, 3, 2]).unwrap()
    };
    // The section's grid lines moved to Y and Z, linear between them.
    let place = |v: f64, grid: &[f64]| {
        let t = v / 0.1 * (grid.len() - 1) as f64;
        let i = ((t + 1e-6) as usize).min(grid.len() - 2);
        let s = (2.0 * (t - i as f64)).round() / 2.0;
        grid[i] + s * (grid[i + 1] - grid[i])
    };
    let nodes: Vec<Vec3> = raw
        .nodes()
        .iter()
        .map(|p| [p[0], place(p[1], &Y), place(p[2], &Z)])
        .collect();
    let mut moved = SolidMesh::new(nodes.clone()).unwrap();
    let all: Vec<usize> = (0..raw.n_elements())
        .flat_map(|e| raw.element_nodes(e).to_vec())
        .collect();
    moved.add_block(raw.element_kind(0), all).unwrap();
    let stays: Vec<usize> = (0..raw.n_elements())
        .filter(|&e| without.is_none_or(|w| !in_set(w, centroid(&moved, e))))
        .collect();
    let mut used = vec![false; nodes.len()];
    for &e in &stays {
        moved.element_nodes(e).iter().for_each(|&n| used[n] = true);
    }
    let mut number = vec![usize::MAX; nodes.len()];
    let mut kept = Vec::new();
    for (n, p) in nodes.iter().enumerate().filter(|(n, _)| used[*n]) {
        number[n] = kept.len();
        kept.push(*p);
    }
    let conn = stays.iter().flat_map(|&e| moved.element_nodes(e)).map(|&n| number[n]);
    let mut out = SolidMesh::new(kept).unwrap();
    out.add_block(raw.element_kind(0), conn.collect()).unwrap();
    let faces = |name: &str, block: bool| -> Vec<FaceRef> {
        let of = raw.surface_set(name).unwrap().iter();
        of.filter(|f| !block || in_set("block", centroid(&moved, f.element)))
            .filter_map(|f| {
                let element = stays.binary_search(&f.element).ok()?;
                Some(FaceRef { element, face: f.face })
            })
            .collect()
    };
    for (name, from, block) in [("xmax", "xmax", false), ("side", "ymax", true)] {
        let set = faces(from, block);
        if !set.is_empty() {
            out.add_surface_set(name, set).unwrap();
        }
    }
    for (name, axis, at) in [("xmin", 0, 0.0), ("xmax", 0, 1.2), ("ymax", 1, 0.1)] {
        let on = |p: &Vec3| (p[axis] - at).abs() < 1e-9;
        let set: Vec<usize> = (0..out.nodes().len()).filter(|&n| on(&out.nodes()[n])).collect();
        if !set.is_empty() {
            out.add_node_set(name, set).unwrap();
        }
    }
    for name in SETS {
        let set: Vec<usize> = (0..out.n_elements())
            .filter(|&e| in_set(name, centroid(&out, e)))
            .collect();
        if !set.is_empty() {
            out.add_element_set(name, set).unwrap();
        }
    }
    out
}

fn at_tip(p: &Vec3) -> bool {
    (p[0] - 1.0).abs() < 1e-9
}

// ----------------------------------------------------------------------------------------------------------- the cases

const CLAMPED: &str = "[constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n";
/// The one-dimensional bar of ADR 1282: x at the root, y and z everywhere up to x = 1.
const BAR: &str = "[node_sets.line]\nbox_min = [-1.0, -1.0, -1.0]\nbox_max = [1.0001, 1.0, 1.0]\n\n\
                   [constraints.line]\nset = \"line\"\ncomponents = [\"y\", \"z\"]\n\n\
                   [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\"]\n";
const SIDE: &str = "[loads.side]\nkind = \"traction\"\nset = \"side\"\ntraction = [1.0e6, 2.0e6, -3.0e6]\n";
const WEIGHT: &str = "[loads.weight]\nkind = \"gravity\"\nacceleration = [0.0, 0.0, -9.81]\n";
const MODAL: &str = "[analysis]\ntype = \"modal\"\nmodes = 4\n";
const RIGID: &str = "[node_sets.end]\nbox_min = [0.9999, -1.0, -1.0]\nbox_max = [1.0001, 1.0, 1.0]\n\n\
                     [rigid_sets.end]\nset = \"end\"\nreference = [1.0, 0.05, 0.05]\n";

fn load_only(set: &str) -> String {
    format!("[load_only.tip]\nelement_set = \"{set}\" # tip\n")
}

/// A case on the mesh file with `excluded_sets` and the materials of the sets `materials`.
fn text(excluded: Option<&str>, materials: &[&str], parts: &[&str]) -> String {
    let mut out = String::from("[mesh]\nsource = \"file\"\nfile = \"bar.rcfdmesh\"\n");
    if let Some(x) = excluded {
        out += &format!("excluded_sets = [\"{x}\"]\n");
    }
    for name in materials {
        let density = if *name == "bar" { RHO } else { RHO_BLOCK };
        out += &format!(
            "\n[materials.{name}]\nelement_set = \"{name}\"\nyoungs_modulus = {E:?}\npoisson_ratio = 0.0\n\
             density = {density:?}\n"
        );
    }
    for p in parts {
        out += &format!("\n{p}");
    }
    out + "\n[output]\nvtu = \"result.vtu\"\n"
}

const BOTH: [&str; 2] = ["bar", "block"];

/// A folder of its own with the mesh and the case; its output folder is empty.
fn folder(tag: &str, mesh: &SolidMesh, text: &str) -> (PathBuf, PathBuf) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1122c").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let native = NativeMesh {
        solid: Some(mesh.clone()),
        ..Default::default()
    };
    write_file(dir.join("bar.rcfdmesh"), &native).unwrap();
    std::fs::write(dir.join("case.toml"), text).unwrap();
    (dir.join("case.toml"), out)
}

fn run(tag: &str, mesh: &SolidMesh, text: &str) -> (PathBuf, Result<CaseRun, Vec<Diagnostic>>) {
    let (case, out) = folder(tag, mesh, text);
    let r = run_solid_case_any(&case, Some(&out));
    (out, r)
}

fn report(run: CaseRun) -> Value {
    match run {
        CaseRun::Solid(r) => r.report,
        _ => panic!("another run"),
    }
}

/// The `.vtu` bytes, the numbering text and the report without it and without `outputs`.
fn results(tag: &str, mesh: &SolidMesh, text: &str) -> (Vec<u8>, String, Value) {
    let (out, r) = run(tag, mesh, text);
    let mut r = report(r.unwrap_or_else(|d| panic!("{tag}: {d:?}")));
    let numbering = r["load_only"]["numbering"].take().as_str().unwrap().to_string();
    r.as_object_mut().unwrap().remove("outputs").unwrap();
    (std::fs::read(out.join("result.vtu")).unwrap(), numbering, r)
}

/// K and KT for one case: with the exclusion on the whole mesh, and on the mesh by hand without the key.
fn same(c: &mut Checks, id: &str, tets: bool, excluded: &str, materials: [&[&str]; 2], parts: &[&str]) {
    let tag = id.replace(' ', "_");
    let with = text(Some(excluded), materials[0], parts);
    let (a, na, ra) = results(&format!("{tag}_key"), &mesh_without(tets, None), &with);
    let by_hand = text(None, materials[1], parts);
    let (b, nb, rb) = results(&format!("{tag}_hand"), &mesh_without(tets, Some(excluded)), &by_hand);
    c.holds(
        id,
        a == b && ra == rb,
        &format!(
            "{} and {} bytes, equal: {}; reports equal: {}; {}",
            a.len(),
            b.len(),
            a == b,
            ra == rb,
            ra["load_only"]["sets"]["tip"]
        ),
    );
    let says = |n: &str| n.contains("the excluded and the load-only elements");
    c.holds(&format!("KT {id}"), says(&na) && !says(&nb), &na);
}

/// K and KT; `tet10_modal`: what the modal cases on Tet10 add to `[analysis]`.
fn combinations(c: &mut Checks, tet10_modal: &str) {
    let far_held = CLAMPED.replace("xmin", "xmax");
    let kinds = [("hex8", false), ("tet10", true)];
    for (id, set, excluded, by_hand, held) in [
        ("K1", "near", "far", &BOTH[..], CLAMPED),
        ("K2", "block", "far", &BOTH[..], CLAMPED),
        ("K3", "block", "upper", &BOTH[..], CLAMPED),
        ("K4", "block", "cut", &BOTH[..], CLAMPED),
        ("K5", "lower", "upper", &BOTH[..], CLAMPED),
        ("K6", "near", "bar", &BOTH[1..], far_held.as_str()),
    ] {
        for (kind, tets) in kinds {
            let key = load_only(set);
            for (name, loads) in [("static", [SIDE, WEIGHT]), ("modal", [MODAL, ""])] {
                let mut first = loads[0].to_string();
                if tets && name == "modal" {
                    first += tet10_modal;
                }
                let parts = [key.as_str(), held, &first, loads[1]];
                same(
                    c,
                    &format!("{id} {kind} {name}"),
                    tets,
                    excluded,
                    [&BOTH, by_hand],
                    &parts,
                );
            }
        }
    }
}

#[test]
#[ignore = "ADR 1285 addendum 1: record of a set-up whose Tet10 modes miss the eigensolver's relative tolerance"]
fn k_kt_the_exclusion_gives_the_bits_of_the_mesh_by_hand() {
    let mut c = Checks(Vec::new());
    combinations(&mut c, "");
    c.finish();
}

#[test]
fn k_kt_kr_the_exclusion_corrected() {
    let mut c = Checks(Vec::new());
    combinations(&mut c, "residual_test = \"backward\"\n");
    let key = load_only("near");
    let parts = [key.as_str(), CLAMPED, MODAL];
    let refusal = |tag: &str, without: Option<&str>, excluded: Option<&str>| {
        let r = run(tag, &mesh_without(true, without), &text(excluded, &BOTH, &parts)).1;
        r.expect_err("refused by the eigensolver").remove(0).message
    };
    let (a, b) = (
        refusal("KR_key", None, Some("far")),
        refusal("KR_hand", Some("far"), None),
    );
    c.holds("KR", a == b, &format!("{a} | {b}"));
    c.finish();
}

#[test]
fn l1_l2_a_piece_left_loose() {
    let mut c = Checks(Vec::new());
    let key = load_only("block");
    let free = format!("{MODAL}free_free = true\n");
    same(
        &mut c,
        "L2 modal",
        false,
        "mid",
        [&BOTH, &BOTH],
        &[&key, CLAMPED, &free],
    );
    let parts = [key.as_str(), CLAMPED, SIDE, "[solver]\nmethod = \"direct\"\n"];
    let t = text(Some("mid"), &BOTH, &parts);
    let (_, by_hand) = run("L1_hand", &mesh_without(false, Some("mid")), &text(None, &BOTH, &parts));
    let by_hand = by_hand.expect_err("the mesh by hand is refused");
    println!("L1 by hand: {by_hand:?}");
    assert_eq!((by_hand.len(), by_hand[0].path.as_str()), (1, "solver"));
    refused(&mut c, "L1 static", &t, "solver", "[solver]", &by_hand[0].message);
    c.finish();
}

// ------------------------------------------------------------------------------------------------------ the closed form

fn first_frequency(tag: &str, excluded: Option<&str>) -> f64 {
    let t = text(excluded, &BOTH, &[&load_only("block"), BAR, MODAL]);
    let r = run(tag, &mesh_without(false, None), &t).1;
    report(r.unwrap_or_else(|d| panic!("{tag}: {d:?}")))["frequencies"][0]
        .as_f64()
        .unwrap()
}

#[test]
fn c1_c2_n1_the_bar_with_half_the_block() {
    let mut c = Checks(Vec::new());
    // kL tan(kL) = rho A L / M = 2, by bisection on (0, pi/2).
    let (mut lo, mut hi) = (0.0, 0.5 * std::f64::consts::PI);
    for _ in 0..200 {
        let m: f64 = 0.5 * (lo + hi);
        if m * m.tan() < 2.0 {
            lo = m;
        } else {
            hi = m;
        }
    }
    assert!((lo - 1.076873986).abs() < 1e-8, "{lo}");
    let exact = lo * (E / RHO).sqrt() / (2.0 * std::f64::consts::PI);
    let f = first_frequency("C1", Some("far"));
    println!("C1: {f} Hz, exact {exact} Hz");
    c.at_most("C1", (f / exact - 1.0).abs(), 1e-3);
    let whole = first_frequency("N1", None);
    c.at_least("N1", (whole / f - 1.0).abs(), 1e-3);

    let pull = "[loads.g]\nkind = \"gravity\"\nacceleration = [9.81, 0.0, 0.0]\n";
    let t = text(Some("far"), &BOTH, &[&load_only("block"), BAR, pull]);
    let Ok(CaseRun::Solid(r)) = run("C2", &mesh_without(false, None), &t).1 else {
        panic!("not a static run")
    };
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not a static run")
    };
    let exact = RHO * 9.81 / (2.0 * E) + 0.5 * RHO * A * 9.81 / (E * A);
    let tip = r
        .setup
        .model
        .mesh()
        .nodes()
        .iter()
        .enumerate()
        .filter(|(_, p)| at_tip(p));
    let errors: Vec<f64> = tip
        .map(|(n, _)| (result.displacement(n)[0] / exact - 1.0).abs())
        .collect();
    assert_eq!(errors.len(), 12);
    c.at_most("C2", errors.into_iter().fold(0.0, f64::max), 1e-9);
    c.finish();
}

// ------------------------------------------------------------------------------------------------------- the rigid set

/// The bar alone with its end a rigid set, made by library calls: the block's mass by the tributary shares, and the force
/// and the moment of the side's traction by hand; `moment` and `masses`: whether it has them.
fn rigid_by_hand(moment: bool, masses: bool) -> SolidModel {
    let mut mesh = mesh_without(false, Some("block"));
    let nodes = mesh.nodes().to_vec();
    let tip: Vec<usize> = (0..nodes.len()).filter(|&n| at_tip(&nodes[n])).collect();
    assert_eq!(tip.len(), 12);
    mesh.add_node_set("end", tip.clone()).unwrap();
    for &n in &tip {
        mesh.add_node_set(&format!("n{n}"), vec![n]).unwrap();
    }
    let mut m = SolidModel::new(mesh);
    let steel = Material::isotropic_elastic(E, 0.0, RHO, 0.0).unwrap();
    m.add_material("bar", steel).unwrap();
    for i in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", i, 0.0)).unwrap();
    }
    m.add_constraint(Constraint::rigid_set("end", [1.0, 0.05, 0.05]))
        .unwrap();
    // The tributary width of a grid line: half of each neighbouring cell.
    let width = |grid: &[f64], v: f64| {
        let i = grid.iter().position(|g| (*g - v).abs() < 1e-12).unwrap();
        0.5 * (grid[(i + 1).min(grid.len() - 1)] - grid[i.max(1) - 1])
    };
    let share = |n: usize| width(&Y, nodes[n][1]) * width(&Z, nodes[n][2]) / A;
    let arm = |n: usize| [0.0, nodes[n][1] - 0.05, nodes[n][2] - 0.05];
    let yy: f64 = tip.iter().map(|&n| share(n) * arm(n)[1].powi(2)).sum();
    let zz: f64 = tip.iter().map(|&n| share(n) * arm(n)[2].powi(2)).sum();
    let force = [2e4, 4e4, -6e4];
    let about = cross([0.1, 0.05, 0.0], force);
    let b = [about[0] / (yy + zz), about[1] / zz, about[2] / yy];
    for &n in &tip {
        let t = if moment { cross(b, arm(n)) } else { [0.0; 3] };
        let f = [0, 1, 2].map(|i| share(n) * (force[i] + t[i]));
        m.add_load(Load::nodal_force(&format!("n{n}"), f)).unwrap();
        if masses {
            m.add_nodal_mass(n, share(n) * RHO_BLOCK * 0.2 * A).unwrap();
        }
    }
    m.add_load(Load::gravity([0.0, 0.0, -9.81])).unwrap();
    m
}

#[test]
fn g1_g2_n2_a_rigid_set_on_the_shared_nodes() {
    let mut c = Checks(Vec::new());
    let mesh = mesh_without(false, None);
    let key = load_only("block");
    let t = text(None, &BOTH, &[&key, CLAMPED, RIGID, SIDE, WEIGHT]);
    let Ok(CaseRun::Solid(r)) = run("G1", &mesh, &t).1 else {
        panic!("not a static run")
    };
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not a static run")
    };
    let u = result.displacement_values();
    let difference = |moment: bool| {
        let s = solve_static(&rigid_by_hand(moment, true), &StaticOptions::default()).unwrap();
        let v = s.displacement_values();
        assert_eq!(u.len(), v.len());
        let size = v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
        println!("largest displacement by hand {size:e} m");
        u.iter().zip(v).fold(0.0f64, |m, (a, b)| m.max((a - b).abs())) / size
    };
    c.at_most("G1", difference(true), 1e-8);
    c.at_least("N2 without b", difference(false), 1e-8);

    let modal = MODAL.replace("modes = 4", "modes = 6");
    let (case, _) = folder("G2", &mesh, &text(None, &BOTH, &[&key, CLAMPED, RIGID, &modal]));
    let r = run_solid_case_any(&case, None).unwrap_or_else(|d| panic!("G2: {d:?}"));
    let report = report(r);
    let f: Vec<f64> = report["frequencies"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    let difference = |masses: bool| {
        let s = modal_analysis(&rigid_by_hand(true, masses), &ModalOptions::new(6)).unwrap();
        println!("G2: {f:?} against {:?}", s.frequencies);
        assert_eq!((f.len(), s.frequencies.len()), (6, 6));
        let pairs = f.iter().zip(&s.frequencies);
        pairs.fold(0.0f64, |m, (a, b)| m.max((a / b - 1.0).abs()))
    };
    c.at_most("G2", difference(true), 1e-8);
    c.at_least("N2 without masses", difference(false), 1e-8);
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------ refusals

/// One refusal on the whole mesh: the diagnostic at `path`, its line the one that reads `line`, its message holding `part`;
/// no file written.
fn refused(c: &mut Checks, id: &str, t: &str, path: &str, line: &str, part: &str) {
    let (out, r) = run(&id.replace(' ', "_"), &mesh_without(false, None), t);
    let files = std::fs::read_dir(out).unwrap().count();
    let Err(errs) = r else {
        c.holds(id, false, "not refused");
        return;
    };
    let expected = t.lines().position(|l| l == line).map(|i| i + 1);
    assert!(expected.is_some(), "{id}: no line '{line}'");
    let found = errs.iter().find(|d| d.path == path && d.message.contains(part));
    let ok = found.is_some_and(|d| d.line == expected) && files == 0;
    let shown = found.or(errs.first()).unwrap();
    c.holds(
        id,
        ok,
        &format!(
            "line {:?} (expected {expected:?}), {}: {}",
            shown.line, shown.path, shown.message
        ),
    );
}

#[test]
fn y_the_refusals() {
    let mut c = Checks(Vec::new());
    let key = "load_only.tip.element_set";
    let gone = "is not in the mesh that mesh.excluded_sets leaves";
    let share = "share no node with a deformable element";
    for (id, set, excluded, part) in [
        ("Y1 the same set", "block", "block", gone),
        ("Y2 inside the excluded set", "far", "block", gone),
        ("Y3 the neighbour excluded", "far", "near", share),
        ("Y4 the bar excluded", "block", "bar", share),
        ("Y5 the link excluded", "block", "link", share),
    ] {
        let t = text(Some(excluded), &BOTH, &[&load_only(set), CLAMPED, WEIGHT]);
        refused(&mut c, id, &t, key, &format!("element_set = \"{set}\" # tip"), part);
    }
    let block = load_only("block");
    let pull = "[loads.pull]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [1.0e6, 0.0, 0.0]\n";
    let t = text(Some("far"), &BOTH, &[&block, CLAMPED, pull]);
    refused(
        &mut c,
        "Y6 a load on the excluded end",
        &t,
        "loads.pull.set",
        "set = \"xmax\"",
        "mesh.excluded_sets",
    );
    let end = "[constraints.end]\nset = \"ymax\"\ncomponents = [\"y\"]\n";
    let alone = "belong to load-only elements alone";
    let t = text(Some("far"), &BOTH, &[&block, CLAMPED, WEIGHT, end]);
    refused(
        &mut c,
        "Y7 a constraint on the load-only side",
        &t,
        "constraints.end.set",
        "set = \"ymax\"",
        alone,
    );
    let rigid = RIGID.replace("[1.0001,", "[2.0,");
    let t = text(None, &BOTH, &[&block, CLAMPED, WEIGHT, &rigid]);
    refused(
        &mut c,
        "Y8 a rigid set over the block",
        &t,
        "rigid_sets.end.set",
        "set = \"end\"",
        alone,
    );
    // The case is one the parser takes, so the refusals above come from the build.
    assert!(SolidCase::load(folder("Y_load", &mesh_without(false, None), &t).0).is_ok());
    c.finish();
}
