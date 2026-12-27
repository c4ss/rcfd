//! F-1118 (ADR 1301): the checks of region participation in `validate_case`, VC261 to VC265, and the older diagnostics that
//! already cover the rest of the acceptance. Rows P1 to P10 and E1 of the registration, on its meshes L, R, B and S, written
//! by the test. Every row prints its numbers and `met` or `MISSED` before the one assertion of its test. The file names
//! nothing that the base commit does not have, so that E1's digests can be recorded there.

use rcfd_api::analysis_setup;
use rcfd_api::validate_case::{validate, Input, Report};
use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::{FaceRef, SolidMesh};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{annulus_3d, box_2d, Grading};
use rcfd_mesh::{Mesh, PatchKind};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const NEW: [&str; 5] = ["VC261", "VC262", "VC263", "VC264", "VC265"];
/// E1's digests, recorded from the base commit dc8c198d6: the examples, the evaluation set, the generators.
const RECORDED: [u64; 3] = [0x39ea_9ad8_0b1b_3699, 0xe2d6_d6bb_b7d1_3896, 0x4719_8660_61ca_9a38];

/// Prints the rows and fails with every one that is not met.
fn report(id: &str, rows: &[(String, bool)]) {
    for (t, ok) in rows {
        println!("{id}: {t}: {}", if *ok { "met" } else { "MISSED" });
    }
    assert!(rows.iter().all(|r| r.1), "{id}");
}

// ---- the meshes ----

/// `m` with its boundary faces in the patches `name_of(old name, face centre)`.
fn repatched(m: &Mesh, name_of: impl Fn(&str, Vec3) -> String) -> Mesh {
    let mut groups: Vec<(String, PatchKind, Vec<usize>)> = Vec::new();
    for p in m.patches() {
        for f in p.faces() {
            let n = name_of(&p.name, m.face_centres()[f]);
            match groups.iter_mut().find(|g| g.0 == n) {
                Some(g) => g.2.push(f),
                None => groups.push((n, p.kind.clone(), vec![f])),
            }
        }
    }
    let mut order: Vec<usize> = (0..m.n_internal_faces()).collect();
    groups.iter().for_each(|g| order.extend(&g.2));
    Mesh::from_face_lists(
        m.points().to_vec(),
        order.iter().map(|&f| m.face_points(f).to_vec()).collect(),
        order.iter().map(|&f| m.owner()[f]).collect(),
        m.neighbour().to_vec(),
        groups.into_iter().map(|g| (g.0, g.1, g.2.len())).collect(),
    )
    .unwrap()
}

/// L: the plane 1.0 x 0.6 of 10 x 6 cells.
fn mesh_l() -> Mesh {
    let mut m = repatched(&box_2d(10, 6, 1.0, 0.6, false, false).unwrap(), |n, c| match n {
        "ymin" | "ymax" => format!("{n}_{}", if c[0] < 0.3 { "a" } else { "b" }),
        _ => n.into(),
    });
    let zones: [(&str, [f64; 4]); 5] = [
        ("front", [0.0, 0.3, 0.0, 0.6]),
        ("mid", [0.4, 0.6, 0.2, 0.4]),
        ("bar", [0.4, 0.6, 0.0, 0.6]),
        ("column", [0.7, 0.8, 0.0, 0.6]),
        ("low", [0.0, 0.3, 0.0, 0.1]),
    ];
    for (n, [x0, x1, y0, y1]) in zones {
        let inside = |c: &usize| {
            let x = m.cell_centres()[*c];
            x[0] > x0 && x[0] < x1 && x[1] > y0 && x[1] < y1
        };
        let ids = (0..m.n_cells()).filter(inside).collect();
        m.add_cell_zone(n, ids).unwrap();
    }
    m
}

type Part<'a> = (&'a Mesh, &'a str, usize, usize);

/// R: two annuli that meet at the radius 1.5 without common nodes, as F-1031's file.
fn mesh_r() -> Mesh {
    let a = annulus_3d(24, 3, 1, 1.0, 1.5, 0.1, 0.0, Grading::Uniform).unwrap();
    let b = annulus_3d(20, 3, 1, 1.5, 2.0, 0.1, 0.0, Grading::Uniform).unwrap();
    let (npa, nca) = (a.n_points(), a.n_cells());
    let mut points = a.points().to_vec();
    points.extend_from_slice(b.points());
    let (mut faces, mut owner, mut neighbour) = (Vec::new(), Vec::new(), Vec::new());
    for (m, dp, dc) in [(&a, 0, 0), (&b, npa, nca)] {
        for f in 0..m.n_internal_faces() {
            faces.push(m.face_points(f).iter().map(|q| q + dp).collect::<Vec<usize>>());
            owner.push(m.owner()[f] + dc);
            neighbour.push(m.neighbour()[f] + dc);
        }
    }
    let parts: [(&str, Vec<Part>); 6] = [
        ("inner", vec![(&a, "inner", 0, 0)]),
        ("rotor_side", vec![(&a, "outer", 0, 0)]),
        ("stator_side", vec![(&b, "inner", npa, nca)]),
        ("outer", vec![(&b, "outer", npa, nca)]),
        ("zmin", vec![(&a, "zmin", 0, 0), (&b, "zmin", npa, nca)]),
        ("zmax", vec![(&a, "zmax", 0, 0), (&b, "zmax", npa, nca)]),
    ];
    let mut patches = Vec::new();
    for (name, list) in parts {
        let mut size = 0;
        let kind = list[0].0.patch(list[0].1).unwrap().kind.clone();
        for (m, p, dp, dc) in list {
            for f in m.patch(p).unwrap().faces() {
                faces.push(m.face_points(f).iter().map(|q| q + dp).collect());
                owner.push(m.owner()[f] + dc);
                size += 1;
            }
        }
        patches.push((name.to_string(), kind, size));
    }
    let mut out = Mesh::from_face_lists(points, faces, owner, neighbour, patches).unwrap();
    out.add_cell_zone("rotor", (0..nca).collect()).unwrap();
    out.add_cell_zone("stator", (nca..nca + b.n_cells()).collect()).unwrap();
    out
}

fn centroid(m: &SolidMesh, e: usize) -> Vec3 {
    let ids = m.element_nodes(e);
    let sum = |i: usize| ids.iter().map(|&n| m.nodes()[n][i]).sum::<f64>() / ids.len() as f64;
    [sum(0), sum(1), sum(2)]
}

/// Adds the faces as a surface set and their nodes as a node set.
fn add_faces(m: &mut SolidMesh, name: &str, faces: Vec<FaceRef>) {
    let mut ids: Vec<usize> = faces.iter().flat_map(|&f| m.face_nodes(f)).collect();
    ids.sort_unstable();
    ids.dedup();
    m.add_surface_set(name, faces).unwrap();
    m.add_node_set(name, ids).unwrap();
}

/// B: a bar of 12 cells along x, and a block of 4 that shares no node with it.
fn mesh_b() -> SolidMesh {
    let a = hex_box([0.0; 3], [1.2, 0.1, 0.1], [12, 2, 2]).unwrap();
    let b = hex_box([2.0, 0.0, 0.0], [0.4, 0.1, 0.1], [4, 2, 2]).unwrap();
    let mut points = a.nodes().to_vec();
    points.extend_from_slice(b.nodes());
    let mut conn: Vec<usize> = Vec::new();
    for (m, d) in [(&a, 0), (&b, a.nodes().len())] {
        conn.extend((0..m.n_elements()).flat_map(|e| m.element_nodes(e).iter().map(move |n| n + d)));
    }
    let mut m = SolidMesh::new(points).unwrap();
    m.add_block(a.element_kind(0), conn).unwrap();
    for (n, lo, hi) in [
        ("bar", 0.0, 0.6),
        ("gap", 0.6, 0.8),
        ("tip", 0.8, 1.2),
        ("loose", 2.0, 2.4),
        ("main", 0.0, 1.2),
    ] {
        let x = |e: &usize| centroid(&m, *e)[0];
        let set = (0..m.n_elements()).filter(|e| x(e) > lo && x(e) < hi).collect();
        m.add_element_set(n, set).unwrap();
    }
    for (n, x) in [("root", 0.0), ("tipend", 1.2), ("looseend", 2.4)] {
        let all = (0..m.n_elements()).flat_map(|element| (0..6).map(move |face| FaceRef { element, face }));
        let on = |f: &FaceRef| m.face_nodes(*f).iter().all(|&a| (m.nodes()[a][0] - x).abs() < 1e-9);
        let faces = all.filter(on).collect();
        add_faces(&mut m, n, faces);
    }
    m
}

/// S: a sector of 30 degrees from the radius 1 to 2 in 6 rings, two each for `hub`, `web` and `rim`.
fn mesh_s() -> SolidMesh {
    let a = hex_box([1.0, 0.0, 0.0], [1.0, std::f64::consts::PI / 6.0, 0.1], [6, 3, 1]).unwrap();
    let polar = |p: &Vec3| [p[0] * p[1].cos(), p[0] * p[1].sin(), p[2]];
    let mut m = SolidMesh::new(a.nodes().iter().map(polar).collect()).unwrap();
    let conn = (0..a.n_elements()).flat_map(|e| a.element_nodes(e).to_vec()).collect();
    m.add_block(a.element_kind(0), conn).unwrap();
    let r = |e: usize| centroid(&a, e)[0];
    for (n, lo, hi) in [("hub", 1.0, 1.33), ("web", 1.33, 1.67), ("rim", 1.67, 2.0)] {
        let set = (0..a.n_elements()).filter(|&e| r(e) > lo && r(e) < hi).collect();
        m.add_element_set(n, set).unwrap();
    }
    for (n, side, lo) in [
        ("low", "ymin", 0.0),
        ("high", "ymax", 0.0),
        ("rim_low", "ymin", 1.67),
        ("rim_high", "ymax", 1.67),
        ("bore", "xmin", 0.0),
        ("outer", "xmax", 0.0),
    ] {
        let faces = a.surface_set(side).unwrap().iter().copied();
        let faces = faces.filter(|f| r(f.element) > lo).collect();
        add_faces(&mut m, n, faces);
    }
    m
}

// ---- the project ----

struct Project(PathBuf);

impl Project {
    fn new(tag: &str) -> Project {
        let name = format!("f1118_{}_{tag}", std::process::id());
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("meshes")).unwrap();
        std::fs::create_dir_all(dir.join("cases")).unwrap();
        let write = |n: &str, native: NativeMesh| write_file(dir.join("meshes").join(n), &native).unwrap();
        for (n, m) in [("l.rcfdmesh", mesh_l()), ("r.rcfdmesh", mesh_r())] {
            write(
                n,
                NativeMesh {
                    mesh: Some(m),
                    ..Default::default()
                },
            );
        }
        for (n, m) in [("b.rcfdmesh", mesh_b()), ("s.rcfdmesh", mesh_s())] {
            write(
                n,
                NativeMesh {
                    solid: Some(m),
                    ..Default::default()
                },
            );
        }
        Project(dir)
    }

    fn put(&self, name: &str, text: &str) {
        std::fs::write(self.0.join("cases").join(name), text).unwrap();
    }

    fn check_with(&self, text: &str, confine: &dyn Fn(&str, &str) -> Result<(), String>) -> Vec<Value> {
        validate(&Input {
            text,
            is_json: false,
            solid: text.contains("[materials."),
            base_dir: &self.0.join("cases"),
            root: &self.0,
            confine,
        })
        .diagnostics
    }

    fn check(&self, text: &str) -> Vec<Value> {
        self.check_with(text, &|_, _| Ok(()))
    }

    fn setup(&self, text: &str) -> Vec<Value> {
        let input = analysis_setup::Input {
            text,
            file: "cases/x.setup.toml",
            root: &self.0,
            confine: &|_, _| Ok(()),
        };
        analysis_setup::check(&input).diagnostics
    }

    fn files(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut out = BTreeMap::new();
        for d in ["meshes", "cases"] {
            for e in std::fs::read_dir(self.0.join(d)).unwrap().flatten() {
                out.insert(e.path(), std::fs::read(e.path()).unwrap());
            }
        }
        out
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn is_new(d: &Value) -> bool {
    NEW.iter().any(|c| d["code"] == *c)
}

/// The new diagnostics as `code severity path`.
fn found(ds: &[Value]) -> Vec<String> {
    let s = |d: &Value, k: &str| d[k].as_str().unwrap_or_default().to_string();
    ds.iter()
        .filter(|d| is_new(d))
        .map(|d| format!("{} {} {}", s(d, "code"), s(d, "severity"), s(d, "path")))
        .collect()
}

/// A case, its text and the new diagnostics it must give.
type Seed = (&'static str, String, Vec<&'static str>);

/// One row per seed: exactly its new diagnostics, and no error of any kind on a counterpart (a seed without any).
fn rows(p: &Project, seeds: &[Seed]) -> Vec<(String, bool)> {
    let row = |(name, text, want): &Seed| {
        let ds = p.check(text);
        let got = found(&ds);
        let errors = ds.iter().filter(|d| d["severity"] == "error").count();
        let mut others: BTreeMap<String, usize> = BTreeMap::new();
        for d in ds.iter().filter(|d| !is_new(d)) {
            let at = format!("{}@{}", d["code"].as_str().unwrap(), d["path"].as_str().unwrap());
            *others.entry(at).or_default() += 1;
        }
        let ok = got == *want && (!want.is_empty() || errors == 0);
        (
            format!("{name}: {got:?} (limit {want:?}); {errors} errors, others {others:?}"),
            ok,
        )
    };
    seeds.iter().map(row).collect()
}

// ---- the flow cases ----

fn list(names: &[&str]) -> String {
    json!(names).to_string()
}

fn walls(names: &[&str]) -> String {
    let wall = |n: &&str| format!("\n[boundaries.{n}]\nvelocity = \"fixed\"\n");
    names.iter().map(wall).collect()
}

fn flow(mesh: &str, excluded: &[&str], tables: &str, on: &[&str]) -> String {
    let exclude = match excluded {
        [] => String::new(),
        z => format!("\n[mesh.exclude]\nzones = {}\n", list(z)),
    };
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"../meshes/{mesh}.rcfdmesh\"\n{exclude}{tables}\n[physics]\nnu = 0.1\n\n[solver]\nalgorithm = \"simple\"\n{}",
        walls(on)
    )
}

const ALL_L: [&str; 6] = ["xmin", "xmax", "ymin_a", "ymin_b", "ymax_a", "ymax_b"];
const NO_FRONT: [&str; 4] = ["xmax", "ymin_b", "ymax_b", "front"];
const ALL_R: [&str; 4] = ["inner", "outer", "zmin", "zmax"];

fn pair(a: &str, b: &str, offset: &str) -> String {
    format!("\n[mesh.periodic_pairs.p]\na = \"{a}\"\nb = \"{b}\"\ntype = \"translational\"\noffset = {offset}\n")
}

fn front_pair() -> String {
    pair("ymin_a", "ymax_a", "[0.0, 0.6, 0.0]")
}

const STAGE: &str = "\n[mesh.interfaces.stage]\nrotor_zone = \"rotor\"\nrotor_patch = \"rotor_side\"\nstator_patch = \"stator_side\"\norigin = [0.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\n";
const PLANE: &str =
    "\n[mixing_plane]\nenabled = true\nupstream_patch = \"xmin\"\ndownstream_patch = \"xmax\"\nbands = 2\n";
const CHT: &str = "\n[energy]\nenabled = true\n\n[solids.s]\nzone = \"cell_zone\"\ncell_zone = \"front\"\nconductivity = 1.0\ndensity = 1.0\nspecific_heat = 1.0\n";
const PUSH: &str = "\n[sources.push]\ntype = \"acceleration\"\nzone = \"cell_zone\"\ncell_zone = \"front\"\nacceleration = [1.0, 0.0, 0.0]\n";

/// The case with its flow prescribed, as solid zones need it.
fn frozen(text: String) -> String {
    text.replace("algorithm = \"simple\"", "algorithm = \"simple\"\nfrozen_flow = true")
}

/// The case with `xmin` an outlet, as the upstream side of a mixing plane needs it.
fn outlet(text: String) -> String {
    let wall = "[boundaries.xmin]\nvelocity = \"fixed\"\n";
    text.replace(
        wall,
        "[boundaries.xmin]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n",
    )
}

fn with_mid() -> Vec<&'static str> {
    let mut v = ALL_L.to_vec();
    v.push("mid");
    v
}

fn p1_seeds() -> Vec<Seed> {
    let l = |ex: &[&str], t: &str, on: &[&str]| flow("l", ex, t, on);
    let unpaired = ["xmin", "xmax", "ymin_b", "ymax_b", "mid"];
    vec![
        (
            "periodic pair in the excluded zone",
            l(&["front"], &front_pair(), &NO_FRONT),
            vec![
                "VC261 error mesh.periodic_pairs.p.a",
                "VC261 error mesh.periodic_pairs.p.b",
            ],
        ),
        (
            "mixing plane",
            l(&["front"], PLANE, &NO_FRONT),
            vec!["VC261 error mixing_plane.upstream_patch"],
        ),
        (
            "interface, rotor",
            flow("r", &["rotor"], STAGE, &["outer", "zmin", "zmax", "rotor"]),
            vec!["VC261 error mesh.interfaces.stage.rotor_zone"],
        ),
        (
            "interface, stator",
            flow("r", &["stator"], STAGE, &["inner", "zmin", "zmax", "stator"]),
            vec!["VC261 error mesh.interfaces.stage.stator_patch"],
        ),
        (
            "conjugate solid",
            frozen(l(&["front"], CHT, &NO_FRONT)),
            vec!["VC261 error solids.s.cell_zone"],
        ),
        (
            "counterpart: periodic pair",
            l(&["mid"], &front_pair(), &unpaired),
            vec![],
        ),
        (
            "counterpart: mixing plane",
            outlet(l(&["mid"], PLANE, &with_mid())),
            vec![],
        ),
        ("counterpart: interface", flow("r", &[], STAGE, &ALL_R), vec![]),
        (
            "counterpart: conjugate solid",
            frozen(l(&["mid"], CHT, &with_mid())),
            vec![],
        ),
        ("counterpart: nothing", l(&[], "", &ALL_L), vec![]),
    ]
}

fn p6_seeds() -> Vec<Seed> {
    let mut all = ALL_L.to_vec();
    all.push("front");
    let mut low: Vec<&str> = ALL_L.iter().copied().filter(|n| *n != "ymin_a").collect();
    low.push("low");
    vec![
        (
            "boundaries",
            flow("l", &["front"], "", &all),
            vec![
                "VC265 error boundaries.xmin",
                "VC265 error boundaries.ymax_a",
                "VC265 error boundaries.ymin_a",
            ],
        ),
        (
            "source",
            flow("l", &["front"], PUSH, &NO_FRONT),
            vec!["VC265 error sources.push.cell_zone"],
        ),
        ("counterpart: mid", flow("l", &["mid"], PUSH, &with_mid()), vec![]),
        (
            "counterpart: patches that lose a part",
            flow("l", &["low"], PUSH, &low),
            vec![],
        ),
    ]
}

// ---- the solid cases ----

fn solid(mesh: &str, excluded: &[&str], materials: &[&str], tables: &str) -> String {
    let key = match excluded {
        [] => String::new(),
        s => format!("excluded_sets = {}\n", list(s)),
    };
    let steel = |s: &&str| {
        format!("\n[materials.{s}]\nelement_set = \"{s}\"\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n")
    };
    let materials: String = materials.iter().map(steel).collect();
    format!("[mesh]\nsource = \"file\"\nfile = \"../meshes/{mesh}.rcfdmesh\"\n{key}{materials}{tables}")
}

const PARTS: [&str; 4] = ["bar", "gap", "tip", "loose"];
const RINGS: [&str; 3] = ["hub", "web", "rim"];

fn b(excluded: &[&str], tables: &str) -> String {
    solid("b", excluded, &PARTS, tables)
}

fn hold(set: &str) -> String {
    format!("\n[constraints.{set}]\nset = \"{set}\"\ncomponents = [\"x\", \"y\", \"z\"]\n")
}

fn pull(set: &str) -> String {
    format!("\n[loads.pull]\nkind = \"traction\"\nset = \"{set}\"\ntraction = [0.0, 0.0, 1000.0]\n")
}

fn rigid(set: &str) -> String {
    format!("\n[rigid_sets.r]\nelement_set = \"{set}\"\n")
}

fn load_only(set: &str) -> String {
    format!("\n[load_only.q]\nelement_set = \"{set}\"\n")
}

fn cyclic(low: &str, high: &str) -> String {
    format!("\n[cyclic]\nlow = \"{low}\"\nhigh = \"{high}\"\nsectors = 12\n\n[cyclic_modal]\nharmonics = [0]\n")
}

fn sector(excluded: &[&str], tables: &str) -> String {
    solid("s", excluded, &RINGS, tables)
}

fn p3_seeds() -> Vec<Seed> {
    let rim = cyclic("rim_low", "rim_high");
    let side = cyclic("low", "high");
    let want = || vec!["VC262 error cyclic.low"];
    vec![
        ("pair on the cut rim", sector(&["web"], &(hold("bore") + &rim)), want()),
        (
            "pair on hub and cut rim",
            sector(&["web"], &(hold("bore") + &side)),
            want(),
        ),
        (
            "counterpart: nothing excluded",
            sector(&[], &(hold("bore") + &side)),
            vec![],
        ),
        (
            "counterpart: rim excluded",
            sector(&["rim"], &(hold("bore") + &side)),
            vec![],
        ),
        (
            "counterpart: rim held",
            sector(&["web"], &(hold("bore") + &hold("outer") + &side)),
            vec![],
        ),
        ("counterpart: never held", sector(&["web"], &side), vec![]),
    ]
}

fn p4_seeds() -> Vec<Seed> {
    let (root, loose) = (hold("root"), hold("looseend"));
    let modal = "\n[analysis]\ntype = \"modal\"\nmodes = 2\n";
    let nodes = "\n[node_sets.ln]\nbox_min = [1.9, -1.0, -1.0]\nbox_max = [2.5, 1.0, 1.0]\n\n[rigid_sets.r]\nset = \"ln\"\nreference = [2.2, 0.05, 0.05]\n";
    let springs: String = ["x", "y", "z"]
        .iter()
        .map(|c| format!("\n[supports.k{c}]\nset = \"looseend\"\ncomponent = \"{c}\"\nstiffness = 1.0e6\n"))
        .collect();
    let want = || vec!["VC263 error rigid_sets.r.element_set"];
    let r = rigid("loose");
    vec![
        ("alone, static", b(&[], &format!("{root}{r}{}", pull("tipend"))), want()),
        ("alone, modal", b(&[], &format!("{root}{r}{modal}")), want()),
        (
            "alone, by node set",
            b(&[], &format!("{root}{nodes}{}", pull("tipend"))),
            vec!["VC263 error rigid_sets.r.set"],
        ),
        (
            "its neighbour excluded",
            b(&["gap"], &format!("{root}{loose}{}{}", rigid("tip"), pull("root"))),
            want(),
        ),
        (
            "its neighbour load-only",
            b(
                &[],
                &format!("{root}{loose}{}{}{}", rigid("tip"), load_only("gap"), pull("root")),
            ),
            want(),
        ),
        ("counterpart: constrained", b(&[], &format!("{root}{r}{loose}")), vec![]),
        (
            "counterpart: on springs",
            b(&[], &format!("{root}{r}{springs}")),
            vec![],
        ),
        (
            "counterpart: on the bar",
            b(&[], &format!("{root}{loose}{}{}", rigid("tip"), pull("tipend"))),
            vec![],
        ),
        (
            "counterpart: free-free",
            b(&[], &format!("{root}{r}{modal}free_free = true\n")),
            vec![],
        ),
    ]
}

/// A solved rotor on R whose inertia is that of `set` in `cases/<file>`.
fn rotor(file: &str, set: &str) -> String {
    let tables = format!(
        "{STAGE}\n[mesh.sliding]\ninterface = \"stage\"\nmotion = \"rotor\"\n\n[motions.rotor]\nregion = \"rotor\"\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\n\n[motions.rotor.inertia_from]\nsolid_case = \"{file}\"\nset = \"{set}\"\n"
    );
    flow("r", &[], &tables, &ALL_R).replace(
        "algorithm = \"simple\"",
        "algorithm = \"piso\"\ndt = 0.001\nend_time = 0.01",
    )
}

fn put_solids(p: &Project) {
    let held = hold("root") + &hold("looseend");
    p.put("whole.toml", &b(&[], &held));
    p.put("cut.toml", &b(&["tip"], &held));
    p.put("carried.toml", &b(&[], &(held.clone() + &load_only("tip"))));
    let light = |set: &str| {
        format!("\n[materials.{set}]\nelement_set = \"{set}\"\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n")
    };
    p.put(
        "weightless.toml",
        &(solid("b", &[], &["main"], &held) + &light("loose")),
    );
    p.put(
        "weightless2.toml",
        &(solid("b", &[], &["loose"], &held) + &light("main")),
    );
}

fn p5_seeds() -> Vec<Seed> {
    let at = |s: &'static str| vec![s];
    vec![
        (
            "excluded",
            rotor("cut.toml", "tip"),
            at("VC264 error motions.rotor.inertia_from.set"),
        ),
        (
            "load-only",
            rotor("carried.toml", "tip"),
            at("VC264 error motions.rotor.inertia_from.set"),
        ),
        (
            "partly excluded",
            rotor("cut.toml", "main"),
            at("VC264 warning motions.rotor.inertia_from.set"),
        ),
        ("counterpart: another set excluded", rotor("cut.toml", "loose"), vec![]),
        ("counterpart: nothing excluded", rotor("whole.toml", "main"), vec![]),
    ]
}

// ---- the rows ----

#[test]
fn p1_pairs_with_an_excluded_region() {
    let p = Project::new("p1");
    report("P1", &rows(&p, &p1_seeds()));
}

#[test]
fn p2_the_coupling_pairs_of_a_set_up() {
    let p = Project::new("p2");
    p.put("flow.toml", &flow("l", &[], "", &ALL_L));
    p.put("flow_cut.toml", &flow("l", &["front"], "", &NO_FRONT));
    let held = hold("root") + &hold("looseend");
    p.put("solid.toml", &b(&[], &held));
    p.put("solid_tip.toml", &b(&["tip"], &held));
    p.put("solid_gap.toml", &b(&["gap"], &held));
    let text = |flow: &str, solid: &str| {
        format!("meshes = [\"l.rcfdmesh\", \"b.rcfdmesh\"]\n\n[analysis]\nmode = \"coupled\"\n\n[flow]\ncase = \"{flow}\"\n\n[solid]\ncase = \"{solid}\"\n\n[coupling.pairs.wet]\nflow_patch = \"xmin\"\nsolid_set = \"tipend\"\nquantities = [\"force\"]\n")
    };
    let mut out = Vec::new();
    for (name, flow, solid, want) in [
        ("clean", "flow.toml", "solid.toml", vec![]),
        (
            "solid side excluded",
            "flow.toml",
            "solid_tip.toml",
            vec!["VC261 error coupling.pairs.wet.solid_set"],
        ),
        (
            "solid side cut off",
            "flow.toml",
            "solid_gap.toml",
            vec!["VC262 error coupling.pairs.wet.solid_set"],
        ),
        (
            "flow side excluded",
            "flow_cut.toml",
            "solid.toml",
            vec!["VC261 error coupling.pairs.wet.flow_patch"],
        ),
    ] {
        let ds = p.setup(&text(flow, solid));
        let got = found(&ds);
        let codes: Vec<&Value> = ds.iter().map(|d| &d["code"]).collect();
        out.push((format!("{name}: {got:?} (limit {want:?}); all {codes:?}"), got == want));
    }
    report("P2", &out);
}

#[test]
fn p3_a_cyclic_pair_cut_off() {
    let p = Project::new("p3");
    report("P3", &rows(&p, &p3_seeds()));
}

#[test]
fn p4_a_rigid_region_alone() {
    let p = Project::new("p4");
    report("P4", &rows(&p, &p4_seeds()));
}

#[test]
fn p5_the_inertia_of_elements_left_out() {
    let p = Project::new("p5");
    put_solids(&p);
    report("P5", &rows(&p, &p5_seeds()));
}

#[test]
fn p6_boundaries_and_sources_on_an_excluded_region() {
    let p = Project::new("p6");
    report("P6", &rows(&p, &p6_seeds()));
}

#[test]
fn p7_the_faults_the_builds_refuse_keep_their_diagnostics() {
    let p = Project::new("p7");
    put_solids(&p);
    let held = hold("root") + &hold("looseend");
    let force = "\n[loads.pull]\nkind = \"nodal_force\"\nset = \"tipend\"\nforce = [0.0, 0.0, 1.0]\n";
    let across = pair("xmin", "xmax", "[1.0, 0.0, 0.0]");
    let bar = ["xmin", "xmax", "ymin_a", "ymin_b", "ymax_a", "ymax_b"];
    let seeds: [(&str, String, &str, &str); 12] = [
        (
            "one side",
            flow("l", &["low"], &front_pair(), &bar),
            "VC110",
            "mesh.exclude.zones",
        ),
        (
            "one side",
            flow("l", &["front"], &across, &bar),
            "VC110",
            "mesh.exclude.zones",
        ),
        ("split", flow("l", &["bar"], "", &bar), "VC110", "mesh.exclude.zones"),
        (
            "split",
            flow("l", &["column"], &front_pair(), &bar),
            "VC110",
            "mesh.exclude.zones",
        ),
        (
            "cyclic",
            sector(&["rim"], &(hold("bore") + &cyclic("rim_low", "rim_high"))),
            "VS110",
            "cyclic.low",
        ),
        (
            "cyclic",
            sector(&["web", "rim"], &(hold("bore") + &cyclic("rim_low", "rim_high"))),
            "VS110",
            "cyclic.low",
        ),
        (
            "load",
            b(&["tip"], &(held.clone() + &pull("tipend"))),
            "VS110",
            "loads.pull.set",
        ),
        ("load", b(&["tip"], &(held.clone() + force)), "VS110", "loads.pull.set"),
        (
            "no density",
            rotor("weightless.toml", "loose"),
            "VC120",
            "motions.rotor.inertia_from.set",
        ),
        (
            "no density",
            rotor("weightless2.toml", "main"),
            "VC120",
            "motions.rotor.inertia_from.set",
        ),
        (
            "load-only",
            b(&[], &(hold("root") + &load_only("loose"))),
            "VS110",
            "load_only.q.element_set",
        ),
        (
            "load-only",
            b(&["gap"], &(held + &load_only("tip"))),
            "VS110",
            "load_only.q.element_set",
        ),
    ];
    let mut out = Vec::new();
    for (name, text, code, path) in &seeds {
        let ds = p.check(text);
        let hit = ds.iter().find(|d| d["code"] == *code && d["path"] == *path);
        let message = hit.map_or("none".into(), |d| d["message"].to_string());
        out.push((format!("{name}: {code} at {path}: {message}"), hit.is_some()));
    }
    let all = [p1_seeds(), p3_seeds(), p4_seeds(), p5_seeds(), p6_seeds()].concat();
    let mut noisy = Vec::new();
    for (name, text, _) in all.iter().filter(|s| s.2.is_empty()) {
        for d in p.check(text) {
            if seeds.iter().any(|s| d["code"] == s.2 && d["path"] == s.3) {
                noisy.push(format!("{name}: {}", d["path"]));
            }
        }
    }
    out.push((
        format!("on the counterparts of P1 to P6: {noisy:?} (limit none)"),
        noisy.is_empty(),
    ));
    report("P7", &out);
}

/// The line of the key `path` in `text`, found by its table header.
fn line_of(text: &str, path: &str) -> Option<usize> {
    let (table, key) = path.rsplit_once('.')?;
    let lines: Vec<&str> = text.lines().collect();
    if let Some(i) = lines.iter().position(|l| *l == format!("[{path}]")) {
        return Some(i + 1);
    }
    let start = lines.iter().position(|l| *l == format!("[{table}]"))?;
    let i = lines[start..].iter().position(|l| l.starts_with(&format!("{key} =")))?;
    Some(start + i + 1)
}

#[test]
fn p8_p10_the_fields_and_the_other_families() {
    let p = Project::new("p8");
    put_solids(&p);
    let (mut out, mut doubled) = (Vec::new(), Vec::new());
    for (name, text, want) in [p1_seeds(), p3_seeds(), p4_seeds(), p5_seeds(), p6_seeds()].concat() {
        let ds = p.check(&text);
        for d in ds.iter().filter(|d| is_new(d)) {
            let path = d["path"].as_str().unwrap();
            let region = d["region"].as_str().unwrap_or_default();
            let names_it = path == format!("boundaries.{region}")
                || text
                    .lines()
                    .any(|l| l.contains(" = ") && l.ends_with(&format!("\"{region}\"")));
            let message = d["message"].as_str().unwrap();
            let line = line_of(&text, path);
            let excludes = ["mesh.exclude.zones", "mesh.excluded_sets", "load_only"]
                .iter()
                .any(|k| message.contains(k));
            let ok = line.is_some()
                && d["line"] == json!(line)
                && names_it
                && !region.is_empty()
                && d["check"] == "participation"
                && d["suggestion"].as_str().is_some_and(|s| !s.is_empty())
                && (d["code"] == "VC263" || excludes);
            out.push((format!("{name}: line {} region '{region}': {message}", d["line"]), ok));
            for o in &ds {
                let c = o["code"].as_str().unwrap();
                if ["MO", "CP", "SD", "TS"].iter().any(|f| c.starts_with(f)) && o["path"] == d["path"] {
                    doubled.push(format!("{name}: {c}"));
                }
            }
        }
        let n = ds.iter().filter(|d| is_new(d)).count();
        out.push((
            format!("{name}: {n} diagnostics (limit {})", want.len()),
            n == want.len(),
        ));
    }
    out.push((
        format!("P10 codes of ADR 0941 at the same path: {doubled:?} (limit none)"),
        doubled.is_empty(),
    ));
    report("P8", &out);
}

#[test]
fn p9_only_confined_files_are_read_and_none_is_written() {
    let p = Project::new("p9");
    put_solids(&p);
    let before = p.files();
    let text = rotor("cut.toml", "tip");
    let mut out = Vec::new();
    for (name, refused, limit) in [
        ("nothing", "?", 1),
        ("the solid case", "cut.toml", 0),
        ("its mesh", "b.rcfdmesh", 0),
    ] {
        let confine = |key: &str, file: &str| match file.ends_with(refused) {
            true => Err(format!("{key}: refused")),
            false => Ok(()),
        };
        let n = found(&p.check_with(&text, &confine)).len();
        out.push((format!("{name} refused: {n} VC264 (limit {limit})"), n == limit));
    }
    for (_, text, _) in [p1_seeds(), p3_seeds(), p4_seeds(), p5_seeds(), p6_seeds()].concat() {
        p.check(&text);
    }
    let same = p.files() == before;
    out.push((format!("{} files unchanged", before.len()), same));
    report("P9", &out);
}

// ---- E1 ----

const GENERATORS: [&str; 16] = [
    "cavity_2d",
    "box_2d",
    "channel_2d",
    "channel_2d_interface",
    "cylinder_ogrid",
    "wedge_2d",
    "nozzle_2d",
    "annulus_3d",
    "annulus_3d_interface",
    "annulus_3d_stage",
    "annulus_3d_cylindrical_interface",
    "annulus_3d_sector_cylindrical_interface",
    "annulus_3d_sector",
    "pipe_sweep",
    "axial_fan_sector",
    "box_3d",
];

fn whole_report(text: &str, base: &Path, is_json: bool) -> Report {
    let v: Option<Value> = if is_json {
        serde_json::from_str(text).ok()
    } else {
        toml::from_str(text).ok()
    };
    validate(&Input {
        text,
        is_json,
        solid: v.is_some_and(|v| v.get("materials").is_some()),
        base_dir: base,
        root: base,
        confine: &|_, _| Ok(()),
    })
}

/// FNV-1a 64 over the reports.
fn digest(reports: &[Report]) -> u64 {
    let step = |h: u64, b: u8| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
    // RP106 (ADR 1419) came after the recording: the shipped fan case has it, and nothing else may change
    let old = |r: &Report| -> Vec<Value> {
        let all = r.diagnostics.iter();
        all.filter(|d| d["code"] != "RP106").cloned().collect()
    };
    let all: Vec<Value> = reports
        .iter()
        .map(|r| json!([r.kind, old(r), r.spec, r.setup_graph]))
        .collect();
    let text = json!(all).to_string();
    assert!(!text.contains("rcfd-api"), "a path of this checkout in a report");
    text.bytes().fold(0xcbf2_9ce4_8422_2325, step)
}

#[test]
fn e1_clean_cases_keep_their_reports() {
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut cases: Vec<PathBuf> = Vec::new();
    for project in std::fs::read_dir(here.join("../../example-projects"))
        .unwrap()
        .flatten()
    {
        let Ok(files) = std::fs::read_dir(project.path().join("cases")) else {
            continue;
        };
        let read = |p: &PathBuf| p.extension().is_some_and(|x| x == "toml" || x == "json");
        cases.extend(files.flatten().map(|e| e.path()).filter(read));
    }
    cases.sort();
    let of = |c: &PathBuf| {
        let json = c.extension().is_some_and(|x| x == "json");
        whole_report(&std::fs::read_to_string(c).unwrap(), c.parent().unwrap(), json)
    };
    let examples: Vec<Report> = cases.iter().map(of).collect();
    let seeds = here.join("tests/validate_case_mesh_topology_f1079");
    let data = here.join("../rcfd-io/tests/data/region_roles");
    let evaluation: Vec<Report> = ["c01", "s00", "e_sector", "e_cad"]
        .iter()
        .map(|n| {
            let text = std::fs::read_to_string(seeds.join(format!("cases/{n}.toml"))).unwrap();
            whole_report(&text.replace("../meshes/", ""), &data, false)
        })
        .collect();
    let generators: Vec<Report> = GENERATORS
        .iter()
        .map(|g| {
            let plane =
                "\n[mixing_plane]\nenabled = true\nupstream_patch = \"plane_out\"\ndownstream_patch = \"plane_in\"\n";
            let more = if *g == "annulus_3d_stage" { plane } else { "" };
            whole_report(&format!("[mesh]\ngenerator = \"{g}\"\n{more}"), &here, false)
        })
        .collect();
    let mut out = Vec::new();
    for ((name, reports), recorded) in [
        ("examples", &examples),
        ("evaluation set", &evaluation),
        ("generators", &generators),
    ]
    .iter()
    .zip(RECORDED)
    {
        let new: usize = reports.iter().map(|r| found(&r.diagnostics).len()).sum();
        let unread = reports.iter().filter(|r| r.spec.is_empty()).count();
        let d = digest(reports);
        out.push((
            format!("{name}: {} reports, {unread} unread, {new} new codes (limit 0), digest {d:#018x} (base {recorded:#018x})", reports.len()),
            !reports.is_empty() && new == 0 && d == recorded,
        ));
    }
    report("E1", &out);
}
