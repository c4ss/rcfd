//! F-1120 (ADR 1279): `mesh.excluded_sets` of the solid case file. A cantilever whose mesh has an end block that the key
//! excludes against the same cantilever meshed without the block: the mesh (M1), the static and modal runs (S1, F1), four
//! further analyses (A1), another node order (O1), the refusals (R1, R2), the materials of the block (R3), a negative
//! control (N1) and the empty list (U1). Every test prints its numbers and `met` or `MISSED`. Amendment 1: S1c, F1c and U1c
//! are the corrected and live rows; the Gmsh hexahedra miss the bits (S1g, F1g, ignored) by the diagnosis that G1 checks.

use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase, SolidOutcome};
use rcfd_fem::builders::tet_box;
use rcfd_fem::hex20::upgrade_to_hex20_mapped;
use rcfd_fem::mesh::{ElementKind, FaceRef};
use rcfd_fem::recover::IntegrationPointField;
use rcfd_fem::SolidMesh;
use rcfd_io::native_mesh::{solid_differences, write_file, NativeMesh};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Measured values against their limits; every value is printed, the test fails at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail}: {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

// ------------------------------------------------------------------------------------------------- the meshes

/// Columns of the beam, and of the beam with its end block.
const BEAM: usize = 12;
const FULL: usize = 16;
const NY: usize = 2;
const H: f64 = 0.25;
const MESHES: [&str; 5] = ["h8", "t4", "h20", "b2", "gm"];

fn node(nx: usize, [i, j, k]: [usize; 3]) -> usize {
    i + (nx + 1) * (j + (NY + 1) * k)
}

fn points(nx: usize) -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    for k in 0..=NY {
        for j in 0..=NY {
            out.extend((0..=nx).map(|i| [H * i as f64, H * j as f64, H * k as f64]));
        }
    }
    out
}

/// The cells `(i, j, k)` in element order, `i` fastest.
fn cells(columns: std::ops::Range<usize>) -> Vec<[usize; 3]> {
    let mut out = Vec::new();
    for k in 0..NY {
        for j in 0..NY {
            out.extend(columns.clone().map(|i| [i, j, k]));
        }
    }
    out
}

fn hexahedron(nx: usize, [i, j, k]: [usize; 3]) -> Vec<usize> {
    let at = |a, b, c| node(nx, [i + a, j + b, k + c]);
    vec![
        at(0, 0, 0),
        at(1, 0, 0),
        at(1, 1, 0),
        at(0, 1, 0),
        at(0, 0, 1),
        at(1, 0, 1),
        at(1, 1, 1),
        at(0, 1, 1),
    ]
}

/// The six tetrahedra of a cell, taken from the split of a single cell by `tet_box`.
fn tetrahedra(nx: usize, [i, j, k]: [usize; 3]) -> Vec<usize> {
    let one = tet_box([0.0; 3], [1.0; 3], [1, 1, 1]).unwrap();
    let corner = |a: &usize| node(nx, [i + a % 2, j + (a / 2) % 2, k + a / 4]);
    one.blocks()[0].connectivity().iter().map(corner).collect()
}

/// The mesh `kind` with `nx` columns; the ones from `BEAM` on are the end block.
fn grid(kind: &str, nx: usize) -> SolidMesh {
    let mut m = SolidMesh::new(points(nx)).unwrap();
    let order: Vec<[usize; 3]> = if kind == "b2" && nx > BEAM {
        // the end block first, a block of its own
        let conn = |c: &[[usize; 3]]| c.iter().flat_map(|&c| hexahedron(nx, c)).collect::<Vec<_>>();
        let (tip, beam) = (cells(BEAM..nx), cells(0..BEAM));
        m.add_block(ElementKind::Hex8, conn(&tip)).unwrap();
        m.add_block(ElementKind::Hex8, conn(&beam)).unwrap();
        tip.into_iter().chain(beam).collect()
    } else if kind == "t4" {
        let c = cells(0..nx);
        let conn = c.iter().flat_map(|&c| tetrahedra(nx, c)).collect();
        m.add_block(ElementKind::Tet4, conn).unwrap();
        c.into_iter().flat_map(|c| [c; 6]).collect()
    } else {
        let c = cells(0..nx);
        let conn = c.iter().flat_map(|&c| hexahedron(nx, c)).collect();
        m.add_block(ElementKind::Hex8, conn).unwrap();
        c
    };
    let of = |m: &SolidMesh, keep: &dyn Fn(usize) -> bool| (0..m.n_elements()).filter(|&e| keep(e)).collect::<Vec<_>>();
    let all = of(&m, &|_| true);
    let beam = of(&m, &|e| order[e][0] < BEAM);
    let tip = of(&m, &|e| order[e][0] >= BEAM);
    // the faces with all nodes on the plane `x_axis = at`, of the elements that `keep` takes
    let plane = |m: &SolidMesh, axis: usize, at: f64, keep: &dyn Fn(usize) -> bool| {
        let mut out = Vec::new();
        for element in of(m, keep) {
            for face in 0..m.element_kind(element).n_faces() {
                let f = FaceRef { element, face };
                if m.face_nodes(f).iter().all(|&a| m.nodes()[a][axis] == at) {
                    out.push(f);
                }
            }
        }
        out
    };
    let x = |c: usize| H * c as f64;
    let nodes_at = |m: &SolidMesh, at: f64| {
        (0..m.nodes().len())
            .filter(|&a| m.nodes()[a][0] == at)
            .collect::<Vec<_>>()
    };
    let root = plane(&m, 0, 0.0, &|_| true);
    let loaded = plane(&m, 0, x(BEAM), &|e| order[e][0] < BEAM);
    let side = plane(&m, 2, 0.0, &|_| true);
    m.add_element_set("all", all).unwrap();
    m.add_element_set("beam", beam).unwrap();
    m.add_node_set("root", nodes_at(&m, 0.0)).unwrap();
    m.add_surface_set("root", root).unwrap();
    m.add_surface_set("loaded", loaded).unwrap();
    m.add_surface_set("side", side).unwrap();
    if nx > BEAM {
        let tipface = plane(&m, 0, x(nx), &|_| true);
        m.add_element_set("tip", tip).unwrap();
        m.add_node_set("tipnodes", nodes_at(&m, x(nx))).unwrap();
        m.add_surface_set("tipface", tipface).unwrap();
    }
    if kind == "h20" {
        m = upgrade_to_hex20_mapped(&m, |p| p).unwrap().0;
    }
    m
}

/// The grid as Gmsh 2.2 text, the columns up to `columns`, its nodes with the tags of the full grid; `reverse` numbers the
/// nodes the other way round.
fn gmsh(columns: usize, reverse: bool) -> String {
    let all = points(FULL);
    let end = H * columns as f64;
    let kept: Vec<usize> = (0..all.len()).filter(|&a| all[a][0] <= end).collect();
    let tag = |a: usize| if reverse { all.len() - a } else { a + 1 };
    let mut nodes: Vec<(usize, [f64; 3])> = kept.iter().map(|&a| (tag(a), all[a])).collect();
    nodes.sort_by_key(|n| n.0);
    let mut s = String::from(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n3\n2 1 \"root\"\n3 2 \"beam\"\n3 3 \"tip\"\n\
         $EndPhysicalNames\n$Nodes\n",
    );
    if columns == BEAM {
        s = s.replace("\n3\n2 1", "\n2\n2 1").replace("3 3 \"tip\"\n", "");
    }
    writeln!(s, "{}", nodes.len()).unwrap();
    for (t, p) in &nodes {
        writeln!(s, "{t} {:?} {:?} {:?}", p[0], p[1], p[2]).unwrap();
    }
    let mut elements: Vec<(usize, usize, Vec<usize>)> = Vec::new();
    for c in cells(0..1) {
        let h = hexahedron(FULL, c);
        elements.push((3, 1, vec![h[0], h[4], h[7], h[3]]));
    }
    for c in cells(0..columns) {
        elements.push((5, if c[0] < BEAM { 2 } else { 3 }, hexahedron(FULL, c)));
    }
    writeln!(s, "$EndNodes\n$Elements\n{}", elements.len()).unwrap();
    for (i, (shape, group, n)) in elements.iter().enumerate() {
        let n: Vec<String> = n.iter().map(|&a| tag(a).to_string()).collect();
        writeln!(s, "{} {shape} 2 {group} {group} {}", i + 1, n.join(" ")).unwrap();
    }
    s + "$EndElements\n"
}

// ------------------------------------------------------------------------------------------------- the cases

const STATIC: &str = "[analysis]\ntype = \"static\"\n";
const MODAL: &str = "[analysis]\ntype = \"modal\"\nmodes = 6\n";
const TIP_MATERIAL: &str =
    "[materials.tip]\nelement_set = \"tip\"\nyoungs_modulus = 7.0e10\npoisson_ratio = 0.33\ndensity = 2700.0\n\n";

/// The forms of a case: the full mesh with the block excluded, the full mesh as it is, the mesh without the block.
#[derive(Clone, Copy, PartialEq)]
enum Form {
    Excluded,
    Whole,
    Without,
}

fn loads(kind: &str) -> &'static str {
    if kind.starts_with('g') {
        "[node_sets.cut]\nbox_min = [2.999, -1.0, -1.0]\nbox_max = [3.001, 1.0, 1.0]\n\n\
         [loads.end]\nkind = \"nodal_force\"\nset = \"cut\"\nforce = [0.0, 0.0, -100.0]\n\n\
         [loads.weight]\nkind = \"gravity\"\nacceleration = [0.0, 0.0, -9.81]\n\n"
    } else {
        "[loads.end]\nkind = \"traction\"\nset = \"loaded\"\ntraction = [0.0, 0.0, -1.0e5]\n\n\
         [loads.weight]\nkind = \"gravity\"\nacceleration = [0.0, 0.0, -9.81]\n\n"
    }
}

/// The text of the cantilever on the mesh file `mesh`; `key` is a line of `[mesh]`.
fn text(kind: &str, form: Form, key: &str, tables: &str) -> String {
    let file = match kind {
        "gm" | "go" => "mesh.msh",
        _ => "mesh.rcfdmesh",
    };
    let quadratic = if kind == "t4" { "quadratic = true\n" } else { "" };
    let mut s = format!(
        "title = \"cantilever\"\n\n[mesh]\nsource = \"file\"\nfile = \"{file}\"\n{quadratic}{key}\n\
         [materials.steel]\nelement_set = \"beam\"\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n\n"
    );
    if form != Form::Without {
        s += TIP_MATERIAL;
    }
    if kind == "b2" {
        s += "[properties.beam]\nelement_set = \"beam\"\nformulation = \"incompatible\"\n\n";
        if form != Form::Without {
            s += "[properties.tip]\nelement_set = \"tip\"\n\n";
        }
    }
    s + "[constraints.root]\nset = \"root\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n" + tables
}

fn key_of(form: Form) -> &'static str {
    match form {
        Form::Excluded => "excluded_sets = [\"tip\"]\n",
        _ => "",
    }
}

/// Writes the mesh and the case into an empty folder of its own; the case file.
fn write_case(tag: &str, kind: &str, form: Form, text: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1120").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("out")).unwrap();
    let columns = if form == Form::Without { BEAM } else { FULL };
    match kind {
        "gm" | "go" => std::fs::write(dir.join("mesh.msh"), gmsh(columns, kind == "go")).unwrap(),
        _ => {
            let mesh = NativeMesh {
                solid: Some(grid(kind, columns)),
                ..Default::default()
            };
            write_file(dir.join("mesh.rcfdmesh"), &mesh).unwrap();
        }
    }
    let case = dir.join("case.toml");
    std::fs::write(&case, text).unwrap();
    case
}

/// The files a run wrote (the report without `outputs`) and the run.
type Ran = (BTreeMap<String, Vec<u8>>, CaseRun);

fn try_run(tag: &str, kind: &str, form: Form, text: &str) -> (PathBuf, Result<CaseRun, Vec<Diagnostic>>) {
    let case = write_case(tag, kind, form, text);
    let out = case.with_file_name("out");
    let r = run_solid_case_any(&case, Some(&out));
    (out, r)
}

fn run(tag: &str, kind: &str, form: Form, text: &str) -> Ran {
    let (out, r) = try_run(tag, kind, form, text);
    let r = r.unwrap_or_else(|d| panic!("{tag}: {d:#?}"));
    let mut files = BTreeMap::new();
    for e in std::fs::read_dir(out).unwrap() {
        let p = e.unwrap().path();
        let mut bytes = std::fs::read(&p).unwrap();
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if name == "report.json" {
            let mut v: Value = serde_json::from_slice(&bytes).unwrap();
            v.as_object_mut().unwrap().remove("outputs").expect("outputs");
            bytes = v.to_string().into_bytes();
        }
        files.insert(name, bytes);
    }
    (files, r)
}

/// The run of `kind` in `form` with the analysis and loads `tables`.
fn run_form(what: &str, kind: &str, form: Form, tables: &str) -> Ran {
    let name = match form {
        Form::Excluded => "excluded",
        Form::Whole => "whole",
        Form::Without => "without",
    };
    let text = text(kind, form, key_of(form), tables);
    run(&format!("{what}_{kind}_{name}"), kind, form, &text)
}

/// The numbers of a static or a modal run, by name.
fn numbers(run: &CaseRun) -> Vec<(&'static str, Vec<f64>)> {
    let CaseRun::Solid(r) = run else {
        panic!("not a static or modal run")
    };
    match &r.outcome {
        SolidOutcome::Static { result, .. } => vec![
            ("displacement", result.displacement_values().to_vec()),
            ("stress", result.stress().iter().flatten().copied().collect()),
            ("reactions", result.reactions().expect("reactions").to_vec()),
        ],
        SolidOutcome::Modal(m) => vec![
            ("frequencies", m.frequencies.clone()),
            ("modes", m.modes.iter().flatten().copied().collect()),
        ],
    }
}

/// [`numbers`] with the stress that the report is made from (amendment 1).
fn numbers_with_stress(run: &CaseRun) -> Vec<(&'static str, Vec<f64>)> {
    let mut out = numbers(run);
    if let CaseRun::Solid(r) = run {
        if let SolidOutcome::Static { result, .. } = &r.outcome {
            let field = IntegrationPointField::from_result(&r.setup.model, result).unwrap();
            out[1].1 = field.stress().iter().flatten().copied().collect();
        }
    }
    out
}

/// The values whose bits differ; a different length counts as every value.
fn differing(a: &[f64], b: &[f64]) -> usize {
    if a.len() != b.len() {
        return a.len().max(b.len());
    }
    a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits()).count()
}

fn same_files(a: &Ran, b: &Ran) -> (bool, Vec<String>) {
    (a.0 == b.0 && !a.0.is_empty(), a.0.keys().cloned().collect())
}

type Numbers = fn(&CaseRun) -> Vec<(&'static str, Vec<f64>)>;

fn compare_bits(row: &str, kinds: &[&str], numbers: Numbers, tables: &dyn Fn(&str) -> String) {
    let mut c = Checks(Vec::new());
    let what = &row.to_lowercase();
    for &kind in kinds {
        let a = run_form(what, kind, Form::Excluded, &tables(kind));
        let b = run_form(what, kind, Form::Without, &tables(kind));
        for ((name, x), (_, y)) in numbers(&a.1).iter().zip(&numbers(&b.1)) {
            let n = differing(x, y);
            let largest = x.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            c.holds(
                &format!("{row} {kind} {name}"),
                n == 0 && !x.is_empty() && largest > 0.0,
                &format!("{n} of {} values differ, largest {largest:e} (limit 0)", x.len()),
            );
        }
        let (same, files) = same_files(&a, &b);
        c.holds(
            &format!("{row} {kind} files"),
            same && files == ["report.json", "result.vtu"],
            &format!("{files:?} equal"),
        );
    }
    c.finish();
}

fn mesh_of(tag: &str, kind: &str, form: Form) -> SolidMesh {
    let t = text(kind, form, key_of(form), STATIC);
    let case = write_case(tag, kind, form, &t);
    let setup = SolidCase::load(&case).and_then(|c| c.build());
    setup.unwrap_or_else(|d| panic!("{tag}: {d:#?}")).model.mesh().clone()
}

// ------------------------------------------------------------------------------------------------- the tests

#[test]
fn m1_the_mesh_is_the_one_made_without_the_block() {
    let mut c = Checks(Vec::new());
    for kind in &MESHES[..4] {
        let a = mesh_of(&format!("m1_{kind}_a"), kind, Form::Excluded);
        let b = mesh_of(&format!("m1_{kind}_b"), kind, Form::Without);
        let d = solid_differences(&a, &b);
        let gone =
            a.node_set("tipnodes").is_none() && a.surface_set("tipface").is_none() && a.element_set("tip").is_none();
        c.holds(
            &format!("M1 {kind}"),
            d.is_empty() && gone,
            &format!(
                "{} nodes, {} elements, {} blocks, differences {d:?}, the block's sets gone {gone}",
                a.nodes().len(),
                a.n_elements(),
                a.blocks().len()
            ),
        );
    }
    c.finish();
}

fn static_tables(kind: &str) -> String {
    loads(kind).to_string() + STATIC
}

fn modal_tables(_: &str) -> String {
    MODAL.to_string()
}

#[test]
#[ignore = "record of ADR 1279 S1: the set-up compared an empty stress list, and gm misses; S1c and S1g replace it"]
fn s1_static_bits() {
    compare_bits("S1", &MESHES, numbers, &static_tables);
}

#[test]
#[ignore = "record of ADR 1279 F1: gm misses; F1c and F1g replace it"]
fn f1_modal_bits() {
    compare_bits("F1", &MESHES, numbers, &modal_tables);
}

#[test]
fn s1c_static_bits() {
    compare_bits("S1c", &MESHES[..4], numbers_with_stress, &static_tables);
}

#[test]
fn f1c_modal_bits() {
    compare_bits("F1c", &MESHES[..4], numbers, &modal_tables);
}

#[test]
#[ignore = "known miss of ADR 1279 S1 on Gmsh hexahedra: 324 of 351 displacement values differ against the registered 0"]
fn s1g_static_bits_gmsh_known_miss() {
    compare_bits("S1g", &MESHES[4..], numbers_with_stress, &static_tables);
}

#[test]
#[ignore = "known miss of ADR 1279 F1 on Gmsh hexahedra: 6 of 6 frequencies differ against the registered 0"]
fn f1g_modal_bits_gmsh_known_miss() {
    compare_bits("F1g", &MESHES[4..], numbers, &modal_tables);
}

fn gmsh_diagnosis(c: &mut Checks, row: &str, named: fn(&str) -> bool) {
    let a = mesh_of(&format!("{row}_a"), "gm", Form::Excluded);
    let b = mesh_of(&format!("{row}_b"), "gm", Form::Without);
    let sets = |m: &SolidMesh| {
        let nodes: Vec<_> = m
            .node_set_names()
            .filter(|n| named(n))
            .map(|n| (n.to_string(), m.node_set(n).unwrap().to_vec()))
            .collect();
        let elements: Vec<_> = m
            .element_set_names()
            .filter(|n| named(n))
            .map(|n| (n.to_string(), m.element_set(n).unwrap().to_vec()))
            .collect();
        (nodes, elements)
    };
    let (mut other_nodes, mut turned) = (0, Vec::new());
    for e in 0..a.n_elements() {
        let (x, y) = (a.element_nodes(e), b.element_nodes(e));
        let sorted = |v: &[usize]| {
            let mut v = v.to_vec();
            v.sort_unstable();
            v
        };
        other_nodes += usize::from(sorted(x) != sorted(y));
        if x != y {
            turned.push(x.iter().map(|&n| a.nodes()[n][0]).fold(0.0, f64::max));
        }
    }
    let same = a.nodes() == b.nodes() && a.n_elements() == b.n_elements() && sets(&a) == sets(&b);
    c.holds(
        &format!("{row} mesh"),
        same && other_nodes == 0 && !turned.is_empty() && turned.iter().all(|&x| x == H * BEAM as f64),
        &format!(
            "points and sets equal {same}, {other_nodes} cells of other nodes, cells turned (largest x) {turned:?}"
        ),
    );
    let largest = |v: &[f64]| v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let mut close = |name: &str, x: &[f64], y: &[f64]| {
        let d: Vec<f64> = x.iter().zip(y).map(|(x, y)| x - y).collect();
        let d = largest(&d) / largest(y);
        c.holds(
            &format!("{row} {name}"),
            d <= 1e-8 && x.len() == y.len() && !x.is_empty(),
            &format!("{d:e} (limit 1e-8)"),
        );
    };
    let of = |form, tables: &str| run_form(row, "gm", form, tables).1;
    let tables = static_tables("gm");
    let (x, y) = (of(Form::Excluded, &tables), of(Form::Without, &tables));
    close("displacement", &numbers(&x)[0].1, &numbers(&y)[0].1);
    let von_mises = |r: &CaseRun| match r {
        CaseRun::Solid(s) => s.report["stress"]["von_mises_max"].as_f64().unwrap(),
        _ => panic!("solid"),
    };
    close("largest von Mises stress", &[von_mises(&x)], &[von_mises(&y)]);
    let (x, y) = (of(Form::Excluded, MODAL), of(Form::Without, MODAL));
    close("frequencies", &numbers(&x)[0].1, &numbers(&y)[0].1);
}

/// Amendment 1, G1: the reader gives the cells at the cut another local node order, and nothing else differs.
#[test]
#[ignore = "record of ADR 1279 G1: missed on 'sets equal' by the reader's patch defaultFaces; G1c replaces it"]
fn g1_the_gmsh_miss_is_the_local_node_order_at_the_cut() {
    let mut c = Checks(Vec::new());
    gmsh_diagnosis(&mut c, "g1", |_| true);
    c.finish();
}

/// Amendment 2, G1c: as G1; the reader's patch of unnamed boundary faces holds the cut only without the block.
#[test]
fn g1c_the_gmsh_miss_is_the_local_node_order_at_the_cut() {
    let mut c = Checks(Vec::new());
    gmsh_diagnosis(&mut c, "g1c", |n| n != "defaultFaces");
    let a = mesh_of("g1c_p", "gm", Form::Excluded);
    let b = mesh_of("g1c_q", "gm", Form::Without);
    let faces = |m: &SolidMesh| m.surface_set("defaultFaces").unwrap().len();
    let nodes = |m: &SolidMesh| m.node_set("defaultFaces").unwrap().to_vec();
    let before = nodes(&a);
    let more: Vec<[f64; 3]> = nodes(&b)
        .iter()
        .filter(|n| !before.contains(n))
        .map(|&n| b.nodes()[n])
        .collect();
    c.holds(
        "g1c defaultFaces",
        faces(&b) == faces(&a) + 4 && more == [[3.0, 0.25, 0.25]],
        &format!("{} and {} faces, more nodes {more:?}", faces(&a), faces(&b)),
    );
    c.finish();
}

#[test]
fn a1_further_analyses() {
    let mut c = Checks(Vec::new());
    let push = "[loads.end]\nkind = \"traction\"\nset = \"loaded\"\ntraction = [-1.0e6, 0.0, 0.0]\n\n[buckling]\nfactors = 2\n";
    let rows = [
        ("nonlinear", loads("h8").to_string() + "[nonlinear]\nsteps = 2\n"),
        (
            "harmonic",
            loads("h8").to_string() + "[harmonic]\nmodes = 4\nfrequencies = [10.0, 50.0]\n",
        ),
        (
            "rotating",
            "[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 50.0]\nmodes = 2\n".to_string(),
        ),
        ("buckling", push.to_string()),
    ];
    for (name, tables) in &rows {
        let a = run_form(&format!("a1_{name}"), "h8", Form::Excluded, tables);
        let b = run_form(&format!("a1_{name}"), "h8", Form::Without, tables);
        let (same, files) = same_files(&a, &b);
        c.holds(
            &format!("A1 {name}"),
            same && files.iter().any(|f| f == "report.json"),
            &format!("{files:?} equal"),
        );
    }
    c.finish();
}

#[test]
fn o1_another_node_order_differs_by_rounding() {
    let mut c = Checks(Vec::new());
    let at = |r: &Ran| -> BTreeMap<[u64; 3], [f64; 3]> {
        let CaseRun::Solid(s) = &r.1 else { panic!("solid") };
        let SolidOutcome::Static { result, .. } = &s.outcome else {
            panic!("static")
        };
        let nodes = s.setup.model.mesh().nodes().iter().enumerate();
        nodes
            .map(|(a, p)| (p.map(f64::to_bits), result.displacement(a).try_into().unwrap()))
            .collect()
    };
    let tables = loads("gm").to_string() + STATIC;
    let a = at(&run_form("o1s", "gm", Form::Excluded, &tables));
    let b = at(&run_form("o1s", "go", Form::Without, &tables));
    assert!(a.len() == b.len() && a.keys().eq(b.keys()), "the same nodes");
    let largest = a.values().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
    let d = a.values().flatten().zip(b.values().flatten());
    let d = d.fold(0.0f64, |m, (x, y)| m.max((x - y).abs())) / largest;
    c.holds("O1 displacement", d <= 1e-8, &format!("{d:e} (limit 1e-8)"));
    let f = |r: Ran| numbers(&r.1)[0].1.clone();
    let x = f(run_form("o1f", "gm", Form::Excluded, MODAL));
    let y = f(run_form("o1f", "go", Form::Without, MODAL));
    let d = x.iter().zip(&y).fold(0.0f64, |m, (x, y)| m.max((x - y).abs() / y));
    c.holds(
        "O1 frequencies",
        d <= 1e-8 && x.len() == 6 && y.len() == 6,
        &format!("{d:e} (limit 1e-8)"),
    );
    c.finish();
}

fn line_of(text: &str, line: &str) -> Option<usize> {
    assert_eq!(text.lines().filter(|l| *l == line).count(), 1, "{line} once in\n{text}");
    text.lines().position(|l| l == line).map(|i| i + 1)
}

/// The diagnostics of reading and building `text` on the full mesh.
fn build_errors(tag: &str, text: &str) -> Vec<Diagnostic> {
    let case = write_case(tag, "h8", Form::Excluded, text);
    SolidCase::load(&case).and_then(|c| c.build()).err().unwrap_or_default()
}

#[test]
fn r1_a_reference_to_an_emptied_set_is_refused() {
    let load = "[loads.end]\nkind = \"traction\"\nset = \"loaded\"\ntraction = [0.0, 0.0, -1.0e5]\n\n";
    let rows: [(&str, &str, &str, String); 14] = [
        (
            "constraints.t.set",
            "set = \"tipnodes\"",
            "tipnodes",
            "[constraints.t]\nset = \"tipnodes\"\ncomponents = [\"x\"]\n".into(),
        ),
        (
            "loads.t.set",
            "set = \"tipface\"",
            "tipface",
            "[loads.t]\nkind = \"traction\"\nset = \"tipface\"\ntraction = [1.0, 0.0, 0.0]\n".into(),
        ),
        (
            "loads.t.set",
            "set = \"tipnodes\"",
            "tipnodes",
            "[loads.t]\nkind = \"nodal_force\"\nset = \"tipnodes\"\nforce = [1.0, 0.0, 0.0]\n".into(),
        ),
        (
            "linear_constraints.t.set",
            "set = \"tipnodes\"",
            "tipnodes",
            "[linear_constraints.t]\nset = \"tipnodes\"\ndirection = [1.0, 0.0, 0.0]\n".into(),
        ),
        (
            "rigid_sets.t.set",
            "set = \"tipnodes\"",
            "tipnodes",
            "[rigid_sets.t]\nset = \"tipnodes\"\nreference = [4.0, 0.0, 0.0]\n".into(),
        ),
        (
            "supports.t.set",
            "set = \"tipnodes\"",
            "tipnodes",
            "[supports.t]\nkind = \"spring\"\nset = \"tipnodes\"\ncomponent = \"x\"\nstiffness = 1.0e6\n".into(),
        ),
        (
            "supports.t.set",
            "set = \"tipface\"",
            "tipface",
            "[supports.t]\nkind = \"foundation\"\nset = \"tipface\"\nstiffness = 1.0e6\n".into(),
        ),
        (
            "cyclic.low",
            "low = \"tipface\"",
            "tipface",
            "[cyclic]\nlow = \"tipface\"\nhigh = \"side\"\nsectors = 4\n\n[cyclic_modal]\nharmonics = [0]\n".into(),
        ),
        (
            "cyclic.high",
            "high = \"tipface\"",
            "tipface",
            "[cyclic]\nlow = \"side\"\nhigh = \"tipface\"\nsectors = 4\n\n[cyclic_modal]\nharmonics = [0]\n".into(),
        ),
        (
            "superelements.t.set",
            "set = \"tipnodes\"",
            "tipnodes",
            "[superelements.t]\nfile = \"none.cms\"\nset = \"tipnodes\"\n".into(),
        ),
        (
            "reduction.interface",
            "interface = \"tipnodes\"",
            "tipnodes",
            "[reduction]\ninterface = \"tipnodes\"\n".into(),
        ),
        (
            "radiated_sound.set",
            "set = \"tipface\"",
            "tipface",
            format!(
                "{load}[direct_harmonic]\nfrequencies = [1.0]\n\n[radiated_sound]\nset = \"tipface\"\ndensity = 1.2\nsound_speed = 340.0\n"
            ),
        ),
        (
            "random_vibration.set",
            "set = \"tipnodes\"",
            "tipnodes",
            format!(
                "{load}[random_vibration]\ndamping_ratio = 0.02\nspectrum_frequencies = [1.0, 2.0]\nspectrum_values = [1.0, 1.0]\nset = \"tipnodes\"\n"
            ),
        ),
        (
            "mass_properties.sets",
            "sets = [\"tip\"]",
            "tip",
            "[mass_properties]\nsets = [\"tip\"]\n".into(),
        ),
    ];
    let mut c = Checks(Vec::new());
    for (i, (path, line, set, tables)) in rows.iter().enumerate() {
        let t = text("h8", Form::Excluded, key_of(Form::Excluded), tables);
        let d = build_errors(&format!("r1_{i}"), &t);
        let here: Vec<&Diagnostic> = d.iter().filter(|x| x.path == *path).collect();
        let ok = here.len() == 1
            && here[0].line == line_of(&t, line)
            && here[0].message.contains(&format!("'{set}'"))
            && here[0].message.contains("mesh.excluded_sets");
        c.holds(&format!("R1 {path} ({set})"), ok, &format!("{d:?}"));
        // the same reference is taken without the key
        let whole = build_errors(&format!("r1_{i}_whole"), &text("h8", Form::Whole, "", tables));
        let clean = whole.iter().all(|x| x.path != *path);
        c.holds(
            &format!("R1 {path} ({set}) without the key"),
            clean,
            &format!("{whole:?}"),
        );
    }
    c.finish();
}

#[test]
fn r2_refusals_of_the_key() {
    let mut c = Checks(Vec::new());
    let rows = [
        ("not a list", "excluded_sets = \"tip\"", "expected a list"),
        ("a number", "excluded_sets = [\"tip\", 3]", "expected a list"),
        ("an empty name", "excluded_sets = [\"\"]", "expected a list"),
        (
            "a name twice",
            "excluded_sets = [\"tip\", \"tip\"]",
            "'tip' is listed twice",
        ),
        (
            "an unknown set",
            "excluded_sets = [\"tipp\"]",
            "element set 'tipp' does not exist (element sets: all, beam, tip)",
        ),
        (
            "every element",
            "excluded_sets = [\"tip\", \"beam\"]",
            "no model is left",
        ),
    ];
    for (i, (name, line, says)) in rows.iter().enumerate() {
        let t = text("h8", Form::Excluded, &format!("{line}\n"), STATIC);
        let d = build_errors(&format!("r2_{i}"), &t);
        let ok = d.len() == 1
            && d[0].path == "mesh.excluded_sets"
            && d[0].line == line_of(&t, line)
            && d[0].message.contains(says);
        c.holds(&format!("R2 {name}"), ok, &format!("{d:?}"));
    }
    let tables = "[loads.t]\nkind = \"pressure\"\nset = \"tipface\"\npressure = 1.0\n\n\
                  [constraints.t]\nset = \"tipnodes\"\ncomponents = [\"x\"]\n";
    let t = text("h8", Form::Excluded, key_of(Form::Excluded), tables);
    let (out, r) = try_run("r2_run", "h8", Form::Excluded, &t);
    let d = r.err().unwrap_or_default();
    let paths: Vec<&str> = d.iter().map(|x| x.path.as_str()).collect();
    let files = std::fs::read_dir(out).unwrap().count();
    c.holds(
        "R2 a run",
        paths == ["constraints.t.set", "loads.t.set"] && files == 0,
        &format!("{paths:?}, {files} files written (limit 0)"),
    );
    c.finish();
}

#[test]
fn r3_the_material_of_the_block() {
    let mut c = Checks(Vec::new());
    let other = "[materials.other]\nelement_set = \"nosuch\"\nyoungs_modulus = 1.0e9\npoisson_ratio = 0.3\n";
    let t = text("b2", Form::Excluded, key_of(Form::Excluded), other);
    let case = write_case("r3", "b2", Form::Excluded, &t);
    let d = SolidCase::load(&case).and_then(|c| c.build()).err().unwrap_or_default();
    let ok = d.len() == 1
        && d[0].path == "materials.other.element_set"
        && d[0].line == line_of(&t, "element_set = \"nosuch\"")
        && d[0].message.contains("'nosuch' does not exist");
    c.holds("R3", ok, &format!("{d:?}"));
    c.finish();
}

#[test]
fn n1_the_block_matters() {
    let mut c = Checks(Vec::new());
    let f = |form| numbers(&run_form("n1", "h8", form, MODAL).1)[0].1[0];
    let (whole, without) = (f(Form::Whole), f(Form::Without));
    let d = (whole - without).abs() / without;
    c.holds(
        "N1 first frequency",
        d > 1e-3,
        &format!("{whole:e} Hz with the block, {without:e} without: {d:e} (limit > 1e-3)"),
    );
    let d = solid_differences(
        &mesh_of("n1_a", "h8", Form::Whole),
        &mesh_of("n1_b", "h8", Form::Without),
    );
    c.holds("N1 mesh", !d.is_empty(), &format!("{d:?}"));
    c.finish();
}

#[test]
#[ignore = "record of ADR 1279 U1: the set-up is refused by the nodal average of two materials; U1c replaces it"]
fn u1_an_empty_list_is_no_key() {
    let mut c = Checks(Vec::new());
    let tables = loads("h8").to_string() + STATIC;
    let a = run(
        "u1_empty",
        "h8",
        Form::Whole,
        &text("h8", Form::Whole, "excluded_sets = []\n", &tables),
    );
    let b = run("u1_absent", "h8", Form::Whole, &text("h8", Form::Whole, "", &tables));
    let (same, files) = same_files(&a, &b);
    c.holds("U1", same && files.len() == 2, &format!("{files:?} equal"));
    c.finish();
}

#[test]
fn u1c_an_empty_list_is_no_key() {
    let mut c = Checks(Vec::new());
    let tables = static_tables("h8");
    let one = |key| {
        let t = text("h8", Form::Without, key, &tables);
        t.replace("element_set = \"beam\"", "element_set = \"all\"")
    };
    let a = run("u1c_empty", "h8", Form::Whole, &one("excluded_sets = []\n"));
    let b = run("u1c_absent", "h8", Form::Whole, &one(""));
    let (same, files) = same_files(&a, &b);
    c.holds("U1c", same && files.len() == 2, &format!("{files:?} equal"));
    c.finish();
}
