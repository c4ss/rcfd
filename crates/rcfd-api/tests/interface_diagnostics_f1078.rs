//! F-1078 (ADR 1329): the diagnostics of interface pairs and coupling pairs, CP002 to CP007, CP101 and CP102. V1 the seeds,
//! V2 their measured numbers, V3 the controls and the clean cases, V4 the same pairs from native, CGNS and OpenFOAM files,
//! V5 the case files of the repository, V6 the reports of the base. Every row prints its numbers and `met` or `MISSED`
//! before the one assertion of its test. The file names nothing that the base commit does not have, so that V6's digests
//! can be recorded there.

use rcfd_api::analysis_setup;
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_api::validate_case::{validate, Input};
use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::{FaceRef, SolidMesh};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{annulus_3d, annulus_3d_sector, channel, Grading};
use rcfd_mesh::{Mesh, PatchKind};
use serde_json::{json, Value};
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

/// V6's digests on the base commit 4032e551b: the clean cases of V3 and the files of V5. The mathematics library of another
/// system may round otherwise; there they are printed only.
const RECORDED: [u64; 2] = [0x2787_40e8_cc9a_71d9, 0xd005_5825_f266_28e7];

/// Prints the rows and fails with every one that is not met.
fn report(id: &str, rows: &[(String, bool)]) {
    for (t, ok) in rows {
        println!("{id}: {t}: {}", if *ok { "met" } else { "MISSED" });
    }
    let met = rows.iter().filter(|r| r.1).count();
    println!("{id}: {met} of {} rows met", rows.len());
    assert!(!rows.is_empty() && met == rows.len(), "{id}");
}

fn fnv(h: u64, text: &str) -> u64 {
    text.bytes()
        .fold(h, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

// ---- the fluid meshes ----

/// The new name of a boundary face from its patch and its centre.
type Naming<'a> = &'a dyn Fn(&str, Vec3) -> String;
/// A block, the names of its patches and whether it is in the zone `rotor`.
type Block<'a> = (&'a Mesh, Naming<'a>, bool);

/// The blocks in one mesh. Points where `weld` holds and that coincide become one point; the faces stay apart.
fn assemble(blocks: &[Block], weld: &dyn Fn(Vec3) -> bool) -> Mesh {
    let mut points: Vec<Vec3> = Vec::new();
    let (mut faces, mut owner, mut neighbour) = (Vec::new(), Vec::new(), Vec::new());
    type Group = (String, PatchKind, Vec<(Vec<usize>, usize)>);
    let mut groups: Vec<Group> = Vec::new();
    let mut rotor = Vec::new();
    let mut cells = 0;
    for (m, name, turns) in blocks {
        let before = points.len();
        let mut id = Vec::new();
        for &p in m.points() {
            let near = |q: &Vec3| (0..3).all(|i| (q[i] - p[i]).abs() < 1e-9);
            let old = if weld(p) {
                points[..before].iter().position(near)
            } else {
                None
            };
            id.push(old.unwrap_or(points.len()));
            if old.is_none() {
                points.push(p);
            }
        }
        let nodes = |f: usize| m.face_points(f).iter().map(|&q| id[q]).collect::<Vec<usize>>();
        for f in 0..m.n_internal_faces() {
            faces.push(nodes(f));
            owner.push(m.owner()[f] + cells);
            neighbour.push(m.neighbour()[f] + cells);
        }
        for p in m.patches() {
            for f in p.faces() {
                let n = name(&p.name, m.face_centres()[f]);
                let face = (nodes(f), m.owner()[f] + cells);
                match groups.iter_mut().find(|g| g.0 == n) {
                    Some(g) => g.2.push(face),
                    None => {
                        // the case declares the pair of a sector
                        let cyclic = p.kind == PatchKind::Cyclic;
                        let kind = if cyclic { PatchKind::Generic } else { p.kind.clone() };
                        groups.push((n, kind, vec![face]));
                    }
                }
            }
        }
        if *turns {
            rotor.extend(cells..cells + m.n_cells());
        }
        cells += m.n_cells();
    }
    let mut patches = Vec::new();
    for (n, kind, list) in groups {
        patches.push((n, kind, list.len()));
        for (f, c) in list {
            faces.push(f);
            owner.push(c);
        }
    }
    let mut out = Mesh::from_face_lists(points, faces, owner, neighbour, patches).unwrap();
    if !rotor.is_empty() {
        out.add_cell_zone("rotor", rotor).unwrap();
    }
    out
}

fn apart(_: Vec3) -> bool {
    false
}

fn same(n: &str, _: Vec3) -> String {
    n.into()
}

/// The names of a block inside the interface.
fn inside(n: &str, _: Vec3) -> String {
    if n == "outer" { "rotor_side" } else { n }.into()
}

/// The names of the block round it.
fn round(n: &str, _: Vec3) -> String {
    if n == "inner" { "stator_side" } else { n }.into()
}

/// A ring of `n` segments and 4 cells across.
fn ring(n: usize, r0: f64, r1: f64, nz: usize) -> Mesh {
    annulus_3d(n, 4, nz, r0, r1, 0.1 * nz as f64, 0.0, Grading::Uniform).unwrap()
}

/// `m` with its points moved.
fn moved(m: &Mesh, to: impl Fn(Vec3) -> Vec3) -> Mesh {
    let mut out = Mesh::from_face_lists(
        m.points().iter().map(|&p| to(p)).collect(),
        (0..m.n_faces()).map(|f| m.face_points(f).to_vec()).collect(),
        m.owner().to_vec(),
        m.neighbour().to_vec(),
        m.patches()
            .iter()
            .map(|p| (p.name.clone(), p.kind.clone(), p.faces().count()))
            .collect(),
    )
    .unwrap();
    for z in m.cell_zones() {
        out.add_cell_zone(&z.name, z.ids.clone()).unwrap();
    }
    out
}

/// The rotor ring from the radius 1 to 1.5 and the stator ring from `r` to 2.
fn stage_mesh(r: f64) -> Mesh {
    let (a, b) = (ring(48, 1.0, 1.5, 1), ring(40, r, 2.0, 1));
    assemble(&[(&a, &inside, true), (&b, &round, false)], &apart)
}

/// The same two rings of 48 segments and 2 layers, with common points where `weld` holds.
fn welded(weld: &dyn Fn(Vec3) -> bool) -> Mesh {
    let (a, b) = (ring(48, 1.0, 1.5, 2), ring(48, 1.5, 2.0, 2));
    assemble(&[(&a, &inside, true), (&b, &round, false)], weld)
}

/// The stage with a third ring from `r0` to `r1` in the zone `rotor`.
fn with_third(r0: f64, r1: f64) -> Mesh {
    let (a, b, c) = (ring(48, 1.0, 1.5, 1), ring(40, 1.5, 2.0, 1), ring(48, r0, r1, 1));
    let third = |n: &str, _: Vec3| match n {
        "inner" | "outer" => "cup".to_string(),
        n => n.into(),
    };
    assemble(&[(&a, &inside, true), (&b, &round, false), (&c, &third, true)], &apart)
}

/// The stage with the first row of stator cells named into the rotor zone.
fn misnamed() -> Mesh {
    let mut m = stage_mesh(1.5);
    let c = m.cell_centres();
    let ids = (0..m.n_cells()).filter(|&i| c[i][0].hypot(c[i][1]) < 1.6).collect();
    m.add_cell_zone("rotor", ids).unwrap();
    m
}

/// One conformal ring with the zone `rotor` inside the radius 1.5.
fn conformal() -> Mesh {
    let mut m = ring(24, 1.0, 2.0, 1);
    let c = m.cell_centres();
    let ids = (0..m.n_cells()).filter(|&i| c[i][0].hypot(c[i][1]) < 1.5).collect();
    m.add_cell_zone("rotor", ids).unwrap();
    m
}

/// A sector of 60 degrees of the stage.
fn sector_stage() -> Mesh {
    let part = |n, r0, r1| annulus_3d_sector(n, 4, 1, r0, r1, 0.1, 60f64.to_radians(), Grading::Uniform).unwrap();
    let (a, b) = (part(12, 1.0, 1.5), part(10, 1.5, 2.0));
    assemble(&[(&a, &inside, true), (&b, &round, false)], &apart)
}

/// The rotor of the coupled cases: 4 layers, its inner wall in two halves and its lower end `floor`.
fn rotor_mesh() -> Mesh {
    let (a, b) = (ring(48, 1.0, 1.5, 4), ring(40, 1.5, 2.0, 4));
    let halves = |n: &str, c: Vec3| match n {
        "inner" if c[1] > 0.0 => "inner_a".to_string(),
        "inner" => "inner_b".into(),
        "zmin" => "floor".into(),
        n => inside(n, c),
    };
    assemble(&[(&a, &halves, true), (&b, &round, false)], &apart)
}

/// Two channels 0.01 apart whose walls at the gap are `blade`.
fn slot() -> Mesh {
    let m = channel([10, 5, 10], [1.0, 0.5, 1.0], [Grading::Uniform; 3], false).unwrap();
    let up = moved(&m, |p| [p[0], p[1] + 0.51, p[2]]);
    let name = |n: &str, c: Vec3| {
        if n == "walls" && c[1] > 0.4 && c[1] < 0.6 {
            "blade"
        } else {
            n
        }
        .to_string()
    };
    assemble(&[(&m, &name, false), (&up, &name, false)], &apart)
}

/// A channel whose lower wall is `lower`.
fn long_wall() -> Mesh {
    let m = channel([20, 4, 20], [1.0, 1.0, 1.0], [Grading::Uniform; 3], false).unwrap();
    let name = |n: &str, c: Vec3| if n == "walls" && c[1] < 0.5 { "lower" } else { n }.to_string();
    assemble(&[(&m, &name, false)], &apart)
}

// ---- the solid meshes ----

/// Adds the faces as a surface set and their nodes as a node set.
fn add_faces(m: &mut SolidMesh, name: &str, faces: Vec<FaceRef>) {
    let mut ids: Vec<usize> = faces.iter().flat_map(|&f| m.face_nodes(f)).collect();
    ids.sort_unstable();
    ids.dedup();
    m.add_surface_set(name, faces).unwrap();
    m.add_node_set(name, ids).unwrap();
}

/// A closed ring of `n` segments from the radius `r0` to `r1`, `nz` layers of 0.1, all lengths times `size`. Its surface sets
/// are `bore`, `wet` (the outer surface), `wet_a` and `wet_b` (its halves), `most` (`wet` and 12 faces of the bore) and
/// `turned` (one half of `wet` and the other half of the bore).
fn solid_ring(n: usize, r0: f64, r1: f64, nz: usize, size: f64) -> SolidMesh {
    let a = hex_box([r0, 0.0, 0.0], [r1 - r0, 1.0, 0.1 * nz as f64], [2, n, nz]).unwrap();
    let (mut nodes, mut id): (Vec<Vec3>, Vec<usize>) = (Vec::new(), Vec::new());
    for p in a.nodes() {
        let t = 2.0 * PI * p[1];
        let x = [size * p[0] * t.cos(), size * p[0] * t.sin(), size * p[2]];
        let near = |q: &Vec3| (0..3).all(|i| (q[i] - x[i]).abs() < 1e-9 * size);
        id.push(nodes.iter().position(near).unwrap_or(nodes.len()));
        if id[id.len() - 1] == nodes.len() {
            nodes.push(x);
        }
    }
    let mut m = SolidMesh::new(nodes).unwrap();
    let conn = (0..a.n_elements()).flat_map(|e| a.element_nodes(e).iter().map(|&q| id[q]).collect::<Vec<usize>>());
    m.add_block(a.element_kind(0), conn.collect()).unwrap();
    m.add_element_set("all", (0..a.n_elements()).collect()).unwrap();
    let (bore, wet) = (
        a.surface_set("xmin").unwrap().to_vec(),
        a.surface_set("xmax").unwrap().to_vec(),
    );
    let low = |f: &FaceRef| {
        let y = a.face_nodes(*f).iter().map(|&q| a.nodes()[q][1]).sum::<f64>() / 4.0;
        y < 0.5
    };
    let half = |s: &[FaceRef], first: bool| s.iter().copied().filter(|f| low(f) == first).collect::<Vec<FaceRef>>();
    let most = [&wet[..], &bore[..bore.len().min(12)]].concat();
    let turned = [half(&wet, true), half(&bore, false)].concat();
    for (name, faces) in [
        ("wet_a", half(&wet, true)),
        ("wet_b", half(&wet, false)),
        ("most", most),
        ("turned", turned),
        ("bore", bore),
        ("wet", wet),
    ] {
        add_faces(&mut m, name, faces);
    }
    m
}

/// A box with the surface set `wet` of the box faces `sides`, and its face `xmin` as `bore`.
fn solid_box(origin: Vec3, lengths: Vec3, divisions: [usize; 3], sides: &[&str]) -> SolidMesh {
    let mut m = hex_box(origin, lengths, divisions).unwrap();
    let of = |s: &&str| m.surface_set(s).unwrap().to_vec();
    let (wet, bore) = (
        sides.iter().flat_map(of).collect(),
        m.surface_set("xmin").unwrap().to_vec(),
    );
    add_faces(&mut m, "wet", wet);
    add_faces(&mut m, "bore", bore);
    m
}

/// The file of the mesh `name`: a solid case knows a native file by its ending.
fn file(name: &str) -> String {
    if name.contains('.') {
        name.into()
    } else {
        format!("{name}.rcfdmesh")
    }
}

// ---- the case texts ----

fn stage() -> String {
    format!(
        "\n[mesh.interfaces.{}]\nrotor_zone = \"rotor\"\nrotor_patch = \"rotor_side\"\nstator_patch = \"stator_side\"\norigin = [0.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\n",
        "stage"
    )
}

fn seam() -> String {
    format!(
        "\n[mesh.periodic_pairs.{}]\na = \"theta_min\"\nb = \"theta_max\"\ntype = \"rotational\"\norigin = [0.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\nangle = 60.0\n",
        "seam"
    )
}

/// The sliding of `stage` by the prescribed motion `rotor` about `axis` through `origin`.
fn spun(axis: Vec3, origin: Vec3) -> String {
    format!(
        "\n[mesh.sliding]\ninterface = \"stage\"\nmotion = \"rotor\"\n\n[motions.rotor]\nregion = \"rotor\"\nkind = \"prescribed\"\naxis = {axis:?}\norigin = {origin:?}\nangular_velocity = {:?}\n",
        1.0
    )
}

const Z: Vec3 = [0.0, 0.0, 1.0];
const O: Vec3 = [0.0; 3];

/// A flow case on `mesh` with `fixed` walls and symmetry on `slip`.
fn flow(mesh: &str, tables: &str, fixed: &[&str], slip: &[&str]) -> String {
    let entry = |kind: &'static str| move |n: &&str| format!("\n[boundaries.{n}]\nvelocity = \"{kind}\"\n");
    let walls: String = fixed
        .iter()
        .map(entry("fixed"))
        .chain(slip.iter().map(entry("symmetry")))
        .collect();
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"../meshes/{}\"\n{tables}\n[physics]\nnu = 0.1\n\n[initial]\nvelocity = [0.1, 0.0, 0.0]\n{walls}\n[solver]\nalgorithm = \"piso\"\ndt = {:?}\nend_time = 1.0\n",
        file(mesh),
        0.002
    )
}

/// A sliding stage on `mesh`.
fn sliding(mesh: &str) -> String {
    flow(mesh, &(stage() + &spun(Z, O)), &["inner", "outer"], &["zmin", "zmax"])
}

/// The case on `mesh` with the zone `rotor` a steady rotating reference frame.
fn frozen(mesh: &str, tables: &str, fixed: &[&str]) -> String {
    let mrf = format!(
        "\n[sources.frame]\ntype = \"mrf\"\nzone = \"cell_zone\"\ncell_zone = \"rotor\"\nangular_velocity = {:?}\n",
        1.0
    );
    flow(mesh, &(tables.to_string() + &mrf), fixed, &["zmin", "zmax"]).replace("\"piso\"", "\"simple\"")
}

/// The solved rotor on the stage whose inertia is that of `cases/<file>`.
fn solved(mesh: &str, file: &str) -> String {
    let tables = format!(
        "{}\n[mesh.sliding]\ninterface = \"stage\"\nmotion = \"rotor\"\n\n[motions.rotor]\nregion = \"rotor\"\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\n\n[motions.rotor.inertia_from]\nsolid_case = \"{file}\"\nset = \"all\"\n",
        stage()
    );
    flow(mesh, &tables, &["inner", "outer"], &["zmin", "zmax"])
}

fn solid(mesh: &str, tables: &str) -> String {
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"../meshes/{}\"\n\n[materials.steel]\nyoungs_modulus = {:?}\npoisson_ratio = 0.3\ndensity = 7850.0\n\n[constraints.root]\nset = \"bore\"\ncomponents = [\"x\", \"y\", \"z\"]\n{tables}",
        file(mesh),
        2.0e11
    )
}

/// A centrifugal load about `axis` through `origin`.
fn spin(axis: Vec3, origin: Vec3) -> String {
    format!(
        "\n[loads.{}]\nkind = \"centrifugal\"\naxis = {axis:?}\norigin = {origin:?}\nspeed = 1.0\n",
        "spin"
    )
}

/// A pair of a set-up: its name, flow patch and solid set.
type Link<'a> = (&'a str, &'a str, &'a str);

// ---- the project ----

struct Project(PathBuf);

impl Project {
    fn new(tag: &str) -> Project {
        let name = format!("f1078_{}_{tag}", std::process::id());
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("meshes")).unwrap();
        std::fs::create_dir_all(dir.join("cases")).unwrap();
        Project(dir)
    }

    fn mesh(&self, name: &str, m: Mesh) {
        let native = NativeMesh {
            mesh: Some(m),
            ..Default::default()
        };
        write_file(self.0.join("meshes").join(file(name)), &native).unwrap();
    }

    fn part(&self, name: &str, m: SolidMesh) {
        let native = NativeMesh {
            solid: Some(m),
            ..Default::default()
        };
        write_file(self.0.join("meshes").join(file(name)), &native).unwrap();
    }

    /// The import sidecar of the mesh `name`, with the one key the checks read.
    fn unit(&self, name: &str, unit: &str) {
        let side = format!("{}.import.json", file(name));
        std::fs::write(
            self.0.join("meshes").join(side),
            json!({ "length_unit": unit }).to_string(),
        )
        .unwrap();
    }

    fn put(&self, name: &str, text: &str) {
        std::fs::write(self.0.join("cases").join(name), text).unwrap();
    }

    fn check(&self, text: &str) -> Vec<Value> {
        self.whole(text).0
    }

    /// The diagnostics of a flow case, and its whole report as text without the project's folder.
    fn whole(&self, text: &str) -> (Vec<Value>, String) {
        let r = validate(&Input {
            text,
            is_json: false,
            solid: false,
            base_dir: &self.0.join("cases"),
            root: &self.0,
            confine: &|_, _| Ok(()),
        });
        let all = json!([r.diagnostics, r.spec, r.setup_graph]).to_string();
        (r.diagnostics, neutral(&all, &self.0))
    }

    /// The set-up `x` of the two case files, the meshes `meshes` and the `pairs`.
    fn setup(&self, meshes: [&str; 2], cases: [&str; 2], pairs: &[Link]) -> Vec<Value> {
        let mut text = format!(
            "meshes = {}\n\n[analysis]\nmode = \"coupled\"\n\n[flow]\ncase = \"{}\"\n\n[solid]\ncase = \"{}\"\n",
            json!(meshes.map(file)),
            cases[0],
            cases[1]
        );
        for (n, a, b) in pairs {
            text += &format!(
                "\n[coupling.pairs.{n}]\nflow_patch = \"{a}\"\nsolid_set = \"{b}\"\nquantities = [\"force\"]\n"
            );
        }
        let input = analysis_setup::Input {
            text: &text,
            file: "cases/x.setup.toml",
            root: &self.0,
            confine: &|_, _| Ok(()),
        };
        analysis_setup::check(&input).diagnostics
    }

    /// A set-up of a flow text and a solid text on two meshes with one pair `wet`.
    fn wet(&self, meshes: [&str; 2], texts: [&str; 2], patch: &str, set: &str) -> Vec<Value> {
        self.put("f.toml", texts[0]);
        self.put("s.toml", texts[1]);
        self.setup(meshes, ["f.toml", "s.toml"], &[("wet", patch, set)])
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// `text` (JSON) without the folder `dir`, however it is written.
fn neutral(text: &str, dir: &Path) -> String {
    let plain = dir.to_string_lossy().to_string();
    let escaped = plain.replace('\\', "\\\\");
    let twice = escaped.replace('\\', "\\\\");
    let mut t = text.to_string();
    for p in [twice, escaped, plain.replace('\\', "/"), plain] {
        t = t.replace(&p, "<project>");
    }
    t
}

fn str_of<'v>(d: &'v Value, k: &str) -> &'v str {
    d[k].as_str().unwrap_or_default()
}

fn is_cp(d: &Value) -> bool {
    str_of(d, "code").starts_with("CP")
}

/// The CP diagnostics as `code severity path`; one without a line, the check `coupling` or a suggestion says so.
fn found(ds: &[Value]) -> Vec<String> {
    let row = |d: &Value| {
        let whole = d["line"].is_u64() && d["check"] == "coupling" && !str_of(d, "suggestion").is_empty();
        let mark = if whole { "" } else { " INCOMPLETE" };
        format!(
            "{} {} {}{mark}",
            str_of(d, "code"),
            str_of(d, "severity"),
            str_of(d, "path")
        )
    };
    ds.iter().filter(|d| is_cp(d)).map(row).collect()
}

/// The codes of the errors that are not CP codes.
fn others(ds: &[Value]) -> Vec<String> {
    let mut out: Vec<String> = ds
        .iter()
        .filter(|d| !is_cp(d) && d["severity"] == "error")
        .map(|d| format!("{}@{}", str_of(d, "code"), str_of(d, "path")))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// A case, its diagnostics and the CP rows it must give.
type Seed = (&'static str, Vec<Value>, Vec<&'static str>);

/// The meshes of the seeds and the controls.
fn meshes(p: &Project) {
    p.mesh("stage", stage_mesh(1.5));
    p.mesh("far", stage_mesh(1.515));
    p.mesh("near", stage_mesh(1.5 + 0.005 * 0.125));
    let (a, b) = (
        moved(&ring(48, 1.0, 1.5, 1), |x| [x[0] + 0.05, x[1], x[2]]),
        ring(40, 1.5, 2.0, 1),
    );
    p.mesh("off", assemble(&[(&a, &inside, true), (&b, &round, false)], &apart));
    let (a, b) = (ring(48, 1.0, 1.5, 1), ring(40, 1.5, 2.0, 1));
    // the rotor is the ring outside
    let (inner, outer) = (
        |n: &str, _: Vec3| if n == "outer" { "stator_side" } else { n }.to_string(),
        |n: &str, _: Vec3| if n == "inner" { "rotor_side" } else { n }.to_string(),
    );
    p.mesh("outside", assemble(&[(&a, &inner, false), (&b, &outer, true)], &apart));
    p.mesh("reach", with_third(1.6, 1.7));
    p.mesh("cup", with_third(2.2, 2.4));
    p.mesh("misnamed", misnamed());
    p.mesh("low", welded(&|x| x[2].abs() < 1e-9));
    p.mesh("all", welded(&|_| true));
    p.mesh("conformal", conformal());
    p.mesh("sector", sector_stage());
    p.mesh("rotor", rotor_mesh());
    p.mesh("ring3", ring(48, 1.0, 1.5, 3));
    p.mesh("ring4", ring(48, 1.0, 1.5, 4));
    p.mesh("ring4mm", moved(&ring(48, 1.0, 1.5, 4), |x| x.map(|c| 1000.0 * c)));
    p.mesh("coarse", ring(24, 1.0, 1.5, 4));
    let part = annulus_3d_sector(8, 4, 4, 1.0, 1.5, 0.4, 60f64.to_radians(), Grading::Uniform).unwrap();
    p.mesh("ring4s", assemble(&[(&part, &same, false)], &apart));
    p.mesh("slot", slot());
    p.mesh("long", long_wall());
    p.part("hub", solid_ring(48, 0.5, 1.0, 4, 1.0));
    p.part("hub17", solid_ring(17, 0.5, 1.0, 4, 1.0));
    p.part("hub1000", solid_ring(48, 0.5, 1.0, 4, 1000.0));
    p.part("shell", solid_ring(48, 0.98, 1.0, 4, 1.0));
    p.part(
        "blade",
        solid_box([0.0, 0.5, 0.0], [1.0, 0.01, 1.0], [10, 1, 10], &["ymin", "ymax"]),
    );
    p.part("plate", solid_box([0.4, -0.1, 0.4], [0.1; 3], [4, 4, 4], &["ymax"]));
    p.put("hub.toml", &solid("hub", ""));
    p.put("tilted.toml", &solid("hub", &spin([1e-3, 0.0, 1.0], O)));
    p.put("shifted.toml", &solid("hub", &spin(Z, [1e-3, 0.0, 0.0])));
    p.put("true.toml", &solid("hub", &spin([1e-8, 0.0, 1.0], [1e-8, 0.0, 0.0])));
    p.put("reversed.toml", &solid("hub", &spin([0.0, 0.0, -1.0], O)));
}

/// The flow round the ring `mesh`, whose inner wall is wet.
fn still(mesh: &str) -> String {
    flow(mesh, "", &["inner", "outer"], &["zmin", "zmax"])
}

/// The coupled rotor whose walls are `fixed`.
fn turning(fixed: &[&str], slip: &[&str]) -> String {
    flow("rotor", &(stage() + &spun(Z, O)), fixed, slip)
}

/// The meshes with and without import sidecars: `stage_mm` and `ring_mm` are `stage` and `ring4` said to be in mm.
fn sidecars(p: &Project) {
    p.mesh("stage_mm", stage_mesh(1.5));
    p.mesh("ring_mm", ring(48, 1.0, 1.5, 4));
    p.part("hub_m", solid_ring(48, 0.5, 1.0, 4, 1.0));
    for (n, u) in [("stage_mm", "mm"), ("ring_mm", "mm"), ("ring4mm", "mm"), ("hub_m", "m")] {
        p.unit(n, u);
    }
    p.put("hub_m.toml", &solid("hub_m", ""));
}

fn seeds(p: &Project) -> Vec<Seed> {
    let hub = solid("hub", "");
    let halves = ["inner_a", "inner_b", "outer"];
    p.put("turning.toml", &turning(&halves, &["floor", "zmin", "zmax"]));
    p.put(
        "three.toml",
        &turning(&["inner_a", "inner_b", "outer", "floor"], &["zmin", "zmax"]),
    );
    let rotor = |flow: &str, solid: &str, pairs: &[Link]| p.setup(["rotor", "hub"], [flow, solid], pairs);
    let both: [Link; 2] = [("a", "inner_a", "wet_a"), ("b", "inner_b", "wet_b")];
    let gap = "CP002 error mesh.interfaces.stage";
    let side = "CP003 error mesh.interfaces.stage.rotor_zone";
    let slide = "CP004 error motions.rotor.region";
    let dry = "CP005 error coupling.pairs.wet.solid_set";
    let axis = "CP007 error motions.rotor.axis";
    let turned = "CP102 warning coupling.pairs.wet";
    vec![
        (
            "CP002 1 stator 0.12 of a cell away",
            p.check(&sliding("far")),
            vec![gap],
        ),
        ("CP002 2 rotor 0.05 off centre", p.check(&sliding("off")), vec![gap]),
        (
            "CP003 1 a rotor ring in the stator",
            p.check(&sliding("reach")),
            vec![side],
        ),
        (
            "CP003 2 stator cells in the rotor zone",
            p.check(&frozen("misnamed", &stage(), &["inner", "outer"])),
            vec![side],
        ),
        ("CP004 1 common nodes at one end", p.check(&sliding("low")), vec![slide]),
        ("CP004 2 common nodes all along", p.check(&sliding("all")), vec![slide]),
        (
            "CP005 1 a quarter without a wall",
            p.wet(["ring3", "hub"], [&still("ring3"), &hub], "inner", "wet"),
            vec![dry],
        ),
        (
            "CP005 2 the wrong patch",
            p.wet(["ring4", "hub"], [&still("ring4"), &hub], "outer", "wet"),
            vec![dry],
        ),
        (
            "CP006 1 sidecars mm and m, the pair",
            p.wet(
                ["ring_mm", "hub_m"],
                [&still("ring_mm"), &solid("hub_m", "")],
                "inner",
                "wet",
            ),
            vec!["CP006 error coupling.pairs.wet"],
        ),
        (
            "CP006 1 sidecars mm and m, the motion",
            p.check(&solved("stage_mm", "hub_m.toml")),
            vec!["CP006 error motions.rotor.inertia_from.solid_case"],
        ),
        (
            "CP006 2 a solid 1000 times larger",
            p.wet(
                ["ring4", "hub1000"],
                [&still("ring4"), &solid("hub1000", "")],
                "inner",
                "wet",
            ),
            vec!["CP006 error coupling.pairs.wet"],
        ),
        (
            "CP007 1 a tilted axis, the motion",
            p.check(&solved("stage", "tilted.toml")),
            vec![axis],
        ),
        (
            "CP007 1 a tilted axis, the pair",
            rotor("turning.toml", "tilted.toml", &both),
            vec![axis],
        ),
        (
            "CP007 2 a shifted axis, the motion",
            p.check(&solved("stage", "shifted.toml")),
            vec![axis],
        ),
        (
            "CP007 2 a shifted axis, the pair",
            rotor("turning.toml", "shifted.toml", &both),
            vec![axis],
        ),
        (
            "CP101 1 two walls, one in the pair",
            rotor("turning.toml", "hub.toml", &both[..1]),
            vec!["CP101 warning boundaries.inner_b"],
        ),
        (
            "CP101 2 three walls, one in the pair",
            rotor("three.toml", "hub.toml", &both[..1]),
            vec!["CP101 warning boundaries.inner_b", "CP101 warning boundaries.floor"],
        ),
        (
            "CP102 1 the inner face of a shell",
            p.wet(
                ["ring4", "shell"],
                [&still("ring4"), &solid("shell", "")],
                "inner",
                "bore",
            ),
            vec![turned],
        ),
        (
            "CP102 2 half of the set turned",
            p.wet(
                ["ring4", "shell"],
                [&still("ring4"), &solid("shell", "")],
                "inner",
                "turned",
            ),
            vec![turned],
        ),
    ]
}

/// The controls that are flow cases.
fn flow_controls(p: &Project) -> Vec<(&'static str, String)> {
    let turned = [
        "\n[mesh.interfaces.stage]\nrotor_zone = \"rotor\"\n",
        "origin = [0.0, 0.0, 0.0]\naxis = [1.0, 0.0, 0.0]\n",
    ];
    // the stage with its axis along x
    p.mesh("along_x", moved(&stage_mesh(1.5), |x| [x[2], x[0], x[1]]));
    let along_x = format!(
        "{}rotor_patch = \"rotor_side\"\nstator_patch = \"stator_side\"\n{}",
        turned[0], turned[1]
    );
    let ends = ["inner", "outer"];
    let frame = format!(
        "\n[sources.frame]\ntype = \"rotating_frame\"\nzone = \"cell_zone\"\ncell_zone = \"rotor\"\nmotion = \"rotor\"\n\n[motions.rotor]\nregion = \"rotor\"\nkind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\nangular_velocity = {:?}\n",
        1.0
    );
    let mesh_moves = format!(
        "\n[dynamic_mesh]\nenabled = true\nmoving_patches = [\"inner\", \"outer\", \"zmin\", \"zmax\"]\ndeformation = \"rigid\"\nregion_motion = \"rotor\"\n\n[motions.rotor]\nkind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\nangular_velocity = {:?}\n",
        1.0
    );
    let scaled = still("ring4mm").replace(
        "\"../meshes/ring4mm.rcfdmesh\"\n",
        "\"../meshes/ring4mm.rcfdmesh\"\nscale = 0.001\n",
    );
    vec![
        ("the named annulus", sliding("stage")),
        ("the named sector", {
            let tables = stage() + &seam() + &spun(Z, O);
            flow("sector", &tables, &ends, &["zmin", "zmax"])
        }),
        ("a rotor outside its stator", sliding("outside")),
        (
            "the pair about x",
            flow(
                "along_x",
                &(along_x + &spun([1.0, 0.0, 0.0], O)),
                &ends,
                &["zmin", "zmax"],
            ),
        ),
        ("a frozen pair", frozen("stage", &stage(), &ends)),
        ("a conformal region under MRF", frozen("conformal", "", &ends)),
        ("a conformal region in a rotating frame", {
            flow("conformal", &frame, &ends, &["zmin", "zmax"]).replace("\"piso\"", "\"pimple\"")
        }),
        (
            "a conformal region on a dynamic mesh",
            flow("conformal", &mesh_moves, &["inner", "outer", "zmin", "zmax"], &[]),
        ),
        ("a mesh in mm with its scale", scaled),
        ("inertia of a part without an axis", solved("stage", "hub.toml")),
        ("inertia of a part about the same axis", solved("stage", "true.toml")),
        (
            "inertia of a part turning the other way",
            solved("stage", "reversed.toml"),
        ),
        // cases that do not run
        (
            "a cup-shaped rotor",
            flow(
                "cup",
                &(stage() + &spun(Z, O)),
                &["inner", "outer", "cup"],
                &["zmin", "zmax"],
            ),
        ),
        ("a gap of 0.005 of a cell", sliding("near")),
    ]
}

/// How many of [`flow_controls`], from the first, are run.
const RUN: usize = 12;

/// The sliding and frozen pairs that the generators make.
fn generated() -> Vec<(&'static str, String)> {
    let size = "nx = 48\nnx_right = 40\nny = 4\nnz = 1\nny_right = 4\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n";
    let made = |kind: &str, more: &str, tables: &str, algorithm: &str| {
        let head = format!("generator = \"{kind}\"\n{size}{more}");
        flow("x", tables, &["inner", "outer"], &["zmin", "zmax"])
            .replace("source = \"file\"\nfile = \"../meshes/x.rcfdmesh\"\n", &head)
            .replace("\"piso\"", algorithm)
    };
    let slides = format!("\n[mesh.sliding]\nangular_velocity = {:?}\n", 1.0);
    let (whole, part) = (
        "annulus_3d_cylindrical_interface",
        "annulus_3d_sector_cylindrical_interface",
    );
    vec![
        ("the generated annulus, sliding", made(whole, "", &slides, "\"piso\"")),
        (
            "the generated sector, sliding",
            made(part, "sector_angle = 60.0\n", &slides, "\"piso\""),
        ),
        ("the generated annulus, frozen", made(whole, "", "", "\"simple\"")),
        (
            "the generated sector, frozen",
            made(part, "sector_angle = 60.0\n", "", "\"simple\""),
        ),
    ]
}

/// The controls that are set-ups; none may give a CP row.
fn setup_controls(p: &Project) -> Vec<(&'static str, Vec<Value>)> {
    let hub = solid("hub", "");
    p.unit("hub", "unknown");
    let scaled = still("ring4mm").replace(
        "\"../meshes/ring4mm.rcfdmesh\"\n",
        "\"../meshes/ring4mm.rcfdmesh\"\nscale = 0.001\n",
    );
    let sector = flow("ring4s", &seam(), &["inner", "outer"], &["zmin", "zmax"]);
    let channel = |mesh: &str, wall: &str| {
        let ends = "\n[boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\n[boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n";
        flow(mesh, "", &[wall, "walls"], &["sides"]) + ends
    };
    p.put(
        "turning.toml",
        &turning(&["inner_a", "inner_b", "outer"], &["floor", "zmin", "zmax"]),
    );
    let both: [Link; 2] = [("a", "inner_a", "wet_a"), ("b", "inner_b", "wet_b")];
    let rotor = |solid: &str| p.setup(["rotor", "hub"], ["turning.toml", solid], &both);
    vec![
        (
            "one surface twice",
            p.wet(["ring4", "hub"], [&still("ring4"), &hub], "inner", "wet"),
        ),
        (
            "3 % without a wall",
            p.wet(["ring4", "hub"], [&still("ring4"), &hub], "inner", "most"),
        ),
        (
            "24 against 17 segments",
            p.wet(
                ["coarse", "hub17"],
                [&still("coarse"), &solid("hub17", "")],
                "inner",
                "wet",
            ),
        ),
        (
            "a whole part against a sector",
            p.wet(["ring4s", "hub"], [&sector, &hub], "inner", "wet"),
        ),
        (
            "mm with its scale against m",
            p.wet(["ring4mm", "hub_m"], [&scaled, &solid("hub_m", "")], "inner", "wet"),
        ),
        (
            "mm against an unknown unit",
            p.wet(["ring_mm", "hub"], [&still("ring_mm"), &hub], "inner", "wet"),
        ),
        (
            "a set on a wall ten times as long",
            p.wet(
                ["long", "plate"],
                [&channel("long", "lower"), &solid("plate", "")],
                "lower",
                "wet",
            ),
        ),
        (
            "a thin blade wet on both sides",
            p.wet(
                ["slot", "blade"],
                [&channel("slot", "blade"), &solid("blade", "")],
                "blade",
                "wet",
            ),
        ),
        ("all rotor walls in pairs, the stator's in none", rotor("hub.toml")),
        ("the same axis", rotor("true.toml")),
        ("the opposite sense", rotor("reversed.toml")),
    ]
}

/// Three steps without a failure, or what stopped them.
fn three_steps(p: &Project, text: &str) -> Result<(), String> {
    let case = Case::parse_toml_in(text, &p.0.join("cases")).map_err(|d| format!("{d:?}"))?;
    let mut sim = Simulation::new(&case).map_err(|d| format!("{d:?}"))?;
    let n = sim.run(3);
    match sim.failure() {
        Some(f) => Err(format!("{f}")),
        None if n != 3 => Err(format!("{n} steps")),
        None => Ok(()),
    }
}

// ---- the rows ----

#[test]
fn v1_the_seeds() {
    let p = Project::new("v1");
    meshes(&p);
    sidecars(&p);
    let rows: Vec<(String, bool)> = seeds(&p)
        .into_iter()
        .map(|(name, ds, want)| {
            let got = found(&ds);
            (
                format!("{name}: {got:?} (limit {want:?}); other errors {:?}", others(&ds)),
                got == want,
            )
        })
        .collect();
    report("V1", &rows);
}

#[test]
fn v2_the_numbers_of_the_seeds() {
    let p = Project::new("v2");
    meshes(&p);
    sidecars(&p);
    let all = seeds(&p);
    let value = |name: &str, code: &str, key: &str| {
        let ds = &all.iter().find(|s| s.0.starts_with(name)).unwrap().1;
        ds.iter()
            .find(|d| d["code"] == code)
            .and_then(|d| d[key].as_f64())
            .unwrap_or(f64::NAN)
    };
    // the outer surface of the part: 48 chords of the unit circle, 0.4 high
    let area = 96.0 * (PI / 48.0).sin() * 0.4;
    let mut rows = Vec::new();
    for (name, code, key, want) in [
        ("CP002 1", "CP002", "distance", 0.015),
        ("CP002 2", "CP002", "distance", 0.05),
        ("CP005 1", "CP005", "unmapped_area", 0.25 * area),
        ("CP005 1", "CP005", "area", area),
        ("CP005 2", "CP005", "unmapped_area", area),
        ("CP006 1", "CP006", "factor", 1000.0),
        ("CP006 2", "CP006", "factor", 1000.0),
        ("CP102 1", "CP102", "share", 1.0),
    ] {
        let got = value(name, code, key);
        let e = (got / want - 1.0).abs();
        rows.push((
            format!("{name} {key} {got:.12e} of {want:.12e}: {e:.2e} (limit 1e-6)"),
            e <= 1e-6,
        ));
    }
    report("V2", &rows);
}

#[test]
fn v3_the_controls_and_the_clean_cases() {
    let p = Project::new("v3");
    meshes(&p);
    sidecars(&p);
    let mut rows = Vec::new();
    let mut check = |name: &str, ds: &[Value], run: Option<Result<(), String>>| {
        let got = found(ds);
        let ok = got.is_empty() && run.as_ref().is_none_or(Result::is_ok);
        rows.push((
            format!(
                "{name}: {got:?} (limit none); other errors {:?}; 3 steps {run:?}",
                others(ds)
            ),
            ok,
        ));
    };
    for (k, (name, text)) in flow_controls(&p).iter().enumerate() {
        check(name, &p.check(text), (k < RUN).then(|| three_steps(&p, text)));
    }
    for (name, text) in generated() {
        check(name, &p.check(&text), Some(three_steps(&p, &text)));
    }
    for (name, ds) in setup_controls(&p) {
        check(name, &ds, None);
    }
    report("V3", &rows);
}

/// Amendment 1, A5: the set-up of a sliding named sector, which the check refused with SU120 before (the base's answer).
#[test]
fn a5_a_set_up_of_a_sliding_named_sector() {
    let p = Project::new("a5");
    p.mesh("sector", sector_stage());
    p.part("hub1", solid_ring(72, 0.5, 1.0, 1, 1.0));
    let tables = stage() + &seam() + &spun(Z, O);
    let text = flow("sector", &tables, &["inner", "outer"], &["zmin", "zmax"]);
    let ds = p.wet(["sector", "hub1"], [&text, &solid("hub1", "")], "inner", "wet");
    let all: Vec<String> = ds
        .iter()
        .map(|d| format!("{}: {}", str_of(d, "code"), str_of(d, "message")))
        .collect();
    let runs = three_steps(&p, &text);
    report(
        "A5",
        &[(
            format!("{all:?} (limit none); 3 steps {runs:?}"),
            all.is_empty() && runs.is_ok(),
        )],
    );
}

/// Amendment 4, A6: the count of the cells on the wrong side, with the rotor inside and outside its stator. In both cases it is
/// the third ring alone, 48 by 4 cells.
#[test]
fn a6_the_cells_on_the_wrong_side() {
    let p = Project::new("a6");
    p.mesh("reach", with_third(1.6, 1.7));
    let (a, b, c) = (ring(48, 1.0, 1.5, 1), ring(40, 1.5, 2.0, 1), ring(48, 1.2, 1.3, 1));
    let stator = |n: &str, _: Vec3| if n == "outer" { "stator_side" } else { n }.to_string();
    let rotor = |n: &str, _: Vec3| if n == "inner" { "rotor_side" } else { n }.to_string();
    let third = |n: &str, _: Vec3| if n.starts_with('z') { n } else { "cup" }.to_string();
    let blocks: [Block; 3] = [(&a, &stator, false), (&b, &rotor, true), (&c, &third, true)];
    p.mesh("reach_in", assemble(&blocks, &apart));
    let mut rows = Vec::new();
    for mesh in ["reach", "reach_in"] {
        let ds = p.check(&sliding(mesh));
        let cells: Vec<&Value> = ds
            .iter()
            .filter(|d| d["code"] == "CP003")
            .map(|d| &d["cells"])
            .collect();
        rows.push((
            format!("{mesh}: CP003 with {cells:?} cells (limit [192])"),
            cells == [&json!(192)],
        ));
    }
    report("A6", &rows);
}

#[test]
fn v4_the_pairs_from_other_files() {
    let p = Project::new("v4");
    p.part("hub", solid_ring(48, 0.5, 1.0, 4, 1.0));
    p.unit("hub", "m");
    let sector = stage() + &seam() + &spun(Z, O);
    let mut rows = Vec::new();
    for form in ["rcfdmesh", "cgns", "foam"] {
        let write = |name: &str, m: Mesh| {
            let file = format!("{name}.{form}");
            let at = p.0.join("meshes").join(&file);
            match form {
                "rcfdmesh" => p.mesh(&file, m),
                "cgns" => rcfd_io::cgns_write::write_file(&at, &m).unwrap(),
                _ => rcfd_io::openfoam::write_dir(&m, &at).unwrap(),
            }
            p.unit(&file, "m");
            file
        };
        let (a, s, r) = (
            write("a", stage_mesh(1.5)),
            write("s", sector_stage()),
            write("r", ring(48, 1.0, 1.5, 4)),
        );
        let wet = [still(&r), solid("hub", "")];
        for (name, ds) in [
            ("annulus", p.check(&sliding(&a))),
            (
                "sector",
                p.check(&flow(&s, &sector, &["inner", "outer"], &["zmin", "zmax"])),
            ),
            ("pair", p.wet([&r, "hub"], [&wet[0], &wet[1]], "inner", "wet")),
        ] {
            // no reader or recipe of rcfd gives a CGNS mesh a cell zone, so it has no interface pair
            if form == "cgns" && name != "pair" {
                continue;
            }
            let (got, other) = (found(&ds), others(&ds));
            // a case whose mesh is not read would be clean without a check
            rows.push((
                format!("{form} {name}: {got:?} (limit none); other errors {other:?}"),
                got.is_empty() && other.is_empty(),
            ));
        }
    }
    report("V4", &rows);
}

/// The case and set-up files under `dir`, in order.
fn case_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut all: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).collect();
    all.sort();
    for p in all {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if p.is_dir() {
            // `large`: three generated benchmarks of up to a million cells
            if !["target", "node_modules", "large"].contains(&name.as_str()) {
                case_files(&p, out);
            }
        } else if (name.ends_with(".toml") && name != "Cargo.toml") || name == "case.json" {
            out.push(p);
        }
    }
}

/// The diagnostics and the digest of every case file of the repository.
fn repository() -> Vec<(String, Vec<Value>, u64)> {
    let top = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let mut files = Vec::new();
    for d in [
        "bench",
        "cases",
        "crates",
        "docs",
        "example-projects",
        "example-projects-linux",
    ] {
        case_files(&top.join(d), &mut files);
    }
    let mut out = Vec::new();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        let folder = f.parent().unwrap();
        let name = f.strip_prefix(&top).unwrap().to_string_lossy().replace('\\', "/");
        let (ds, all) = if name.ends_with(".setup.toml") {
            let root = folder.parent().unwrap();
            let r = analysis_setup::check(&analysis_setup::Input {
                text: &text,
                file: &format!("cases/{}", f.file_name().unwrap().to_string_lossy()),
                root,
                confine: &|_, _| Ok(()),
            });
            let all = json!([r.diagnostics, r.regions]).to_string();
            (r.diagnostics, all)
        } else if name.ends_with(".json") || text.lines().any(|l| l.trim_start().starts_with("[mesh")) {
            let r = validate(&Input {
                text: &text,
                is_json: name.ends_with(".json"),
                solid: text.contains("[materials"),
                base_dir: folder,
                root: &top,
                confine: &|_, _| Ok(()),
            });
            let all = json!([r.diagnostics, r.spec, r.setup_graph]).to_string();
            (r.diagnostics, all)
        } else {
            continue;
        };
        let d = fnv(0xcbf2_9ce4_8422_2325, &neutral(&all, &top));
        out.push((name, ds, d));
    }
    out
}

#[test]
fn v5_v6_the_files_of_the_repository() {
    let all = repository();
    let bad: Vec<String> = all
        .iter()
        .filter(|f| f.1.iter().any(is_cp))
        .map(|f| format!("{}: {:?}", f.0, found(&f.1)))
        .collect();
    for (n, _, d) in &all {
        println!("V6 file {d:#018x} {n}");
    }
    let d = all
        .iter()
        .fold(0xcbf2_9ce4_8422_2325, |h, f| fnv(h, &format!("{} {:x}\n", f.0, f.2)));
    report(
        "V5",
        &[
            (
                format!("{} files, with a CP code {bad:?} (limit none)", all.len()),
                bad.is_empty() && all.len() > 200,
            ),
            (
                format!("V6: digest {d:#018x} (base {:#018x})", RECORDED[1]),
                d == RECORDED[1] || !cfg!(windows),
            ),
        ],
    );
}

#[test]
fn v6_the_reports_of_the_clean_cases() {
    let p = Project::new("v6");
    meshes(&p);
    sidecars(&p);
    let mut h = 0xcbf2_9ce4_8422_2325;
    let mut n = 0;
    for (name, text) in flow_controls(&p).into_iter().chain(generated()) {
        let one = p.whole(&text).1;
        println!("V6 case {:#018x} {name}", fnv(0xcbf2_9ce4_8422_2325, &one));
        h = fnv(h, &one);
        n += 1;
    }
    report(
        "V6",
        &[(
            format!("{n} cases: digest {h:#018x} (base {:#018x})", RECORDED[0]),
            h == RECORDED[0] || !cfg!(windows),
        )],
    );
}
