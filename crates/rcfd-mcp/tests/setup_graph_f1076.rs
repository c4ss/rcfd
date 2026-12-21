//! F-1076 (ADR 1261): the field `setup_graph` of `validate_case`'s reply. G1 and G2 the nodes and edges of the cases of
//! ADR 1261's table, written out here; G3 the regions against `inspect_mesh`; G4 the form; G5 the keys of F-1070 and
//! F-1071; U1's recorder and U2 the existing fields; P1 and P2 the budget; W1 nothing written; NC the comparison itself.
//! Every case text is assembled from a template, so `rules_w19c` E2 does not evaluate it.

mod common;

use common::*;
use rcfd_api::solid_case::SolidCase;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_mesh::gen::{annulus_3d, box_mesh, Grading};
use rcfd_mesh::Mesh;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const BUDGET: usize = 36_000;

/// ADR 1241's case text (`motions_connectors_f1069.rs`), the mesh, the sliding table and the tables left open.
const TURNING: &str = r#"[mesh]
@MESH@

[mesh.sliding]
@SLIDING@
rotor_walls = "rotating"

[physics]
nu = 1.0

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "@ZMIN@"

[boundaries.zmax]
velocity = "symmetry"

[solver]
algorithm = "piso"
convection = "central"
component_diagonal = "corrected"
non_orthogonal_correctors = 6
dt = 0.005
end_time = 100.0
@TABLES@"#;

const BLOCKS: &str =
    "ny = 16\nnz = 1\nny_right = 8\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1";
const MOTION: &str = "motion = \"rotor\"";
const DRIVE: &str = "\n[connectors.drive]\ntype = \"constant\"\na = \"rotor.rotation\"\nvalue = 1.6755\n";

fn annulus() -> String {
    format!("generator = \"annulus_3d_cylindrical_interface\"\nnx = 144\nnx_right = 120\n{BLOCKS}")
}

fn sector() -> String {
    format!(
        "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nnx_right = 20\nsector_angle = 60.0\n{BLOCKS}"
    )
}

fn turning(mesh: &str, sliding: &str, tables: &str) -> String {
    TURNING
        .replace("@MESH@", mesh)
        .replace("@SLIDING@", sliding)
        .replace("@ZMIN@", "symmetry")
        .replace("@TABLES@", tables)
}

/// `[motions.rotor]`, solved, with the line `how` of its inertia.
fn rotor(how: &str) -> String {
    format!("\n[motions.rotor]\nregion = \"rotor\"\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\n{how}\n")
}

fn prescribed(name: &str) -> String {
    format!("\n[motions.{name}]\nregion = \"rotor\"\nkind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\nangular_velocity = 1.0\n")
}

/// `text` with `old` replaced by `new` (`old` must be there).
fn with(text: &str, old: &str, new: &str) -> String {
    assert!(text.contains(old), "the text has no {old:?}");
    text.replacen(old, new, 1)
}

/// E2 of ADR 1241: inertia 1 from rest under a constant torque.
fn driven(mesh: &str) -> String {
    turning(mesh, MOTION, &format!("{}{DRIVE}", rotor("inertia = 1.0")))
}

/// E6 of ADR 1241 on `file`.
fn named_pair(file: &str) -> String {
    turning(
        &format!("source = \"file\"\nfile = \"../meshes/{file}\""),
        &format!("interface = \"stage\"\n{MOTION}"),
        &format!(
            "\n[mesh.interfaces.stage]\nrotor_zone = \"rotor\"\nrotor_patch = \"rotor_side\"\nstator_patch = \"stator_side\"\naxis = [0.0, 0.0, 1.0]\n{}{DRIVE}",
            rotor("inertia = 1.0")
        ),
    )
}

const TABLE_LIMIT_BRAKE: &str = "\n[connectors.drive]\ntype = \"table\"\na = \"rotor.rotation\"\nagainst = \"time\"\npoints = [[0.0, 2.0], [0.2, 2.0], [0.4, 0.0]]\nextrapolation = \"hold\"\n\n[connectors.governor]\ntype = \"limit\"\na = \"rotor.rotation\"\nagainst = \"speed\"\nmax = 0.15\naction = \"stop\"\n\n[connectors.brake]\ntype = \"brake\"\na = \"rotor.rotation\"\ntorque = 0.5\n\n[connectors.brake.engage]\nat_time = 0.5\n";

const MOTOR: &str = "\n[motions.motor]\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\ninertia = 0.5\n\n[connectors.shaft]\ntype = \"spring\"\na = \"motor.rotation\"\nb = \"rotor.rotation\"\nstiffness = 50.0\n\n[connectors.shaft_damping]\ntype = \"damper\"\na = \"motor.rotation\"\nb = \"rotor.rotation\"\ndamping = 1.0\n\n[connectors.speed_control]\ntype = \"controller\"\na = \"motor.rotation\"\nmeasured = \"motor.rotation.speed\"\nsetpoint = 1.0\nkp = 2.0\nki = 5.0\noutput_limits = [-3.0, 3.0]\n\n[connectors.windage]\ntype = \"controller\"\na = \"motor.rotation\"\nlaw = \"expression\"\nexpression = \"-0.1 * motor.rotation.speed\"\n";

/// A transient case on `mesh` with the boundaries `walls` fixed and `tables`.
fn box_case(mesh: &str, walls: &[&str], tables: &str) -> String {
    let walls: String = walls
        .iter()
        .map(|w| format!("\n[boundaries.{w}]\nvelocity = \"fixed\"\n"))
        .collect();
    format!("[mesh]\n{mesh}\n\n[physics]\nnu = 0.1\n{walls}\n[solver]\nalgorithm = \"piso\"\nconvection = \"central\"\ndt = 0.005\nend_time = 1.0\n{tables}")
}

const BOX: &str = "generator = \"box_3d\"\nnx = 20\nny = 2\nnz = 2\nlx = 0.99\nly = 0.2\nlz = 0.2";
const SIDES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];

/// The stage of ADR 0059 (`mixing_plane_run.rs`), coarser.
fn stage() -> String {
    let swirl = "velocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]\n";
    format!(
        "[mesh]\ngenerator = \"{}\"\nnx = 24\nny = 4\nnz = 2\nnz_right = 3\nr_in = 0.5\nr_out = 1.0\nlz = 0.8\n\n[physics]\nnu = 0.1\n\n[boundaries.inner]\n{swirl}\n[boundaries.outer]\n{swirl}\n[boundaries.zmin]\n{swirl}\n[boundaries.plane_in]\n{swirl}\n[boundaries.plane_out]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\n[boundaries.zmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\n[solver]\nalgorithm = \"simplec\"\n\n[sources.rotor]\ntype = \"mrf\"\nrotation_axis = [0.0, 0.0, 1.0]\nangular_velocity = 5.0\nzone = \"box\"\nbox_min = [-2.0, -2.0, -1.0]\nbox_max = [2.0, 2.0, 0.4]\n\n[mixing_plane]\nenabled = true\nupstream_patch = \"plane_out\"\ndownstream_patch = \"plane_in\"\nbands = 4\n",
        "annulus_3d_stage"
    )
}

/// The planar slider of ADR 1035 (`sliding_planar_case_f729.rs`).
fn planar() -> String {
    format!(
        "[mesh]\ngenerator = \"{}\"\nnx = 20\nny = 16\nlx = 1.0\nly = 1.0\nperiodic_x = true\n\n[mesh.sliding]\nrotor_walls = \"rotating\"\n\n[mesh.sliding.planar]\nslide_velocity = 1.0\nstator_nx = 16\n\n[physics]\nnu = 0.1\n\n[boundaries.ymin]\nvelocity = \"fixed\"\n\n[boundaries.ymax]\nvelocity = \"fixed\"\n\n[solver]\nalgorithm = \"piso\"\nconvection = \"central\"\ndt = 0.00493\nend_time = 10.0\n",
        "box_2d"
    )
}

const PISTON: &str = "\n[dynamic_mesh]\nenabled = true\nmotion = \"six_dof\"\nmoving_patches = [\"xmin\"]\nfixed_patches = [\"xmax\"]\ndeformation = \"smoothing\"\n\n[dynamic_mesh.six_dof]\nmass = 0.04\ninertia = [1.0, 1.0, 1.0]\nposition = [0.01, 0.0, 0.0]\ntranslation_locked = [false, true, true]\nstiffness = [3.0, 0.0, 0.0]\n";

/// The cases written by the test: the name, the text.
fn texts() -> Vec<(&'static str, String)> {
    let e1 = turning(&annulus(), MOTION, &rotor("inertia = 20.0"));
    let e2 = driven(&annulus());
    let zmin_wall = with(
        &e2,
        "[boundaries.zmin]\nvelocity = \"symmetry\"",
        "[boundaries.zmin]\nvelocity = \"fixed\"",
    );
    vec![
        ("g01", e1.clone()),
        ("g02", driven(&sector())),
        (
            "g03",
            turning(&sector(), MOTION, &format!("{}{TABLE_LIMIT_BRAKE}", rotor("inertia = 1.0"))),
        ),
        (
            "g04",
            turning(&sector(), MOTION, &format!("{}{MOTOR}", rotor("inertia = 1.0"))),
        ),
        ("g05", named_pair("pair.rcfdmesh")),
        ("g06", turning(&annulus(), MOTION, &prescribed("rotor"))),
        (
            "g07",
            with(&zmin_wall, "inertia = 1.0\n", "inertia = 1.0\nforce_patches = [\"inner\"]\n"),
        ),
        ("g08", zmin_wall),
        (
            "g09",
            with(
                &e1,
                "inertia = 20.0",
                "inertia_from = { solid_case = \"blade.toml\", set = \"blade\" }",
            ),
        ),
        ("g10", with(&e2, "region = \"rotor\"", "region = \"rotr\"")),
        ("g11", with(&e2, "a = \"rotor.rotation\"", "a = \"rotr.rotation\"")),
        ("g12", with(&e2, MOTION, "motion = \"rotr\"")),
        ("g13", format!("{e2}{}", prescribed("second"))),
        ("g14", named_pair("absent.rcfdmesh")),
        ("g15", turning(&annulus(), "angular_velocity = 1.0", "")),
        ("g16", planar()),
        ("g17", box_case(BOX, &SIDES, PISTON)),
        ("g18", stage()),
        (
            "g20",
            box_case(BOX, &SIDES, "\n[cosim]\npatch = \"xmin\"\nfixed_patches = [\"xmax\"]\n"),
        ),
        (
            "g21",
            box_case(
                "source = \"file\"\nfile = \"../meshes/box.rcfdmesh\"",
                &SIDES[2..],
                "\n[mesh.periodic_pairs.along]\na = \"xmin\"\nb = \"xmax\"\ntype = \"translational\"\noffset = [0.99, 0.0, 0.0]\n",
            ),
        ),
    ]
}

/// The seeded cases of F-1032 (`validate_case_corrected_f1032/`), by their file names there.
const F1032: [&str; 17] = [
    "c01", "s00", "b01", "b02", "b03", "b04", "b05", "b06", "b07", "b08", "b09", "b10", "b11", "b12", "s01", "s02",
    "s03",
];

fn here() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn copy_dir(from: &Path, to: &Path, skip: &[&str]) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if skip.contains(&name.as_str()) {
            continue;
        }
        if e.path().is_dir() {
            copy_dir(&e.path(), &to.join(&name), &[]);
        } else {
            std::fs::copy(e.path(), to.join(&name)).unwrap();
        }
    }
}

/// Every file under `dir` with its bytes.
fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.insert(p.clone(), std::fs::read(&p).unwrap());
            }
        }
    }
    out
}

/// The annulus's two blocks one after the other in one mesh, not joined (`two_blocks` of `motions_connectors_f1069.rs`):
/// the patches `inner`, `rotor_side`, `stator_side`, `outer`, `zmin`, `zmax` and the cell zone `rotor`.
fn two_blocks() -> Mesh {
    let a = annulus_3d(144, 16, 1, 1.0, 1.5, 0.1, 0.0, Grading::Uniform).unwrap();
    let b = annulus_3d(120, 8, 1, 1.5, 2.0, 0.1, 0.0, Grading::Uniform).unwrap();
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
    let (ra, rb) = ((&a, 0, 0), (&b, npa, nca));
    let parts = [
        ("inner", vec![(ra, "inner")]),
        ("rotor_side", vec![(ra, "outer")]),
        ("stator_side", vec![(rb, "inner")]),
        ("outer", vec![(rb, "outer")]),
        ("zmin", vec![(ra, "zmin"), (rb, "zmin")]),
        ("zmax", vec![(ra, "zmax"), (rb, "zmax")]),
    ];
    let mut patches = Vec::new();
    for (name, list) in parts {
        let kind = list[0].0 .0.patch(list[0].1).unwrap().kind.clone();
        let mut size = 0;
        for ((m, dp, dc), p) in list {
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
    out
}

fn write_mesh(path: &Path, mesh: Mesh) {
    let native = NativeMesh {
        mesh: Some(mesh),
        ..Default::default()
    };
    write_file(path, &native).unwrap();
}

/// The project of the cases, and the names of its cases.
fn build_project(tag: &str) -> (PathBuf, Vec<String>) {
    let dir = scratch(tag).join("proj");
    rcfd_project::Project::create(&dir, tag, "test").unwrap();
    let meshes = dir.join("meshes");
    std::fs::create_dir_all(&meshes).unwrap();
    let roles = here().join("../rcfd-io/tests/data/region_roles");
    for m in ["rotor_sector", "rotor_stator_360"] {
        copy_dir(&roles.join(m), &meshes.join(m), &[]);
    }
    copy_dir(&roles.join("rotor_stator_360"), &meshes.join("rotor_stator_pairs"), &[]);
    let seeds = here().join("tests/validate_case_corrected_f1032");
    std::fs::copy(
        seeds.join("rotor_stator_pairs.boundary"),
        meshes.join("rotor_stator_pairs/boundary"),
    )
    .unwrap();
    for m in ["solid_blade.msh", "cad_export.msh"] {
        std::fs::copy(roles.join(m), meshes.join(m)).unwrap();
    }
    write_mesh(&meshes.join("pair.rcfdmesh"), two_blocks());
    write_mesh(
        &meshes.join("box.rcfdmesh"),
        box_mesh([20, 2, 2], [0.99, 0.2, 0.2], [Grading::Uniform; 3]).unwrap(),
    );
    let mut names = Vec::new();
    let mut put = |name: &str, text: &str| {
        std::fs::write(dir.join(format!("cases/{name}.toml")), text).unwrap();
        names.push(name.to_string());
    };
    for n in F1032 {
        put(n, &std::fs::read_to_string(seeds.join(format!("{n}.toml"))).unwrap());
    }
    put("blade", &std::fs::read_to_string(seeds.join("s00.toml")).unwrap());
    let ring = here().join("../rcfd-api/tests/solid_cases_si/cyclic_ring.toml");
    put("ring", &std::fs::read_to_string(ring).unwrap());
    put("cavity", &cavity(12, 30));
    for (n, t) in texts() {
        put(n, &t);
    }
    (dir, names)
}

/// Every page of the reply of `validate_case` on `rel`, as (page, text bytes).
fn pages(s: &McpServer, rel: &str, limit: Option<u64>) -> Vec<(Value, usize)> {
    let mut out = Vec::new();
    let mut offset = 0;
    loop {
        let mut a = json!({"case": rel, "offset": offset});
        if let Some(l) = limit {
            a["limit"] = json!(l);
        }
        let r = call(s, "validate_case", a);
        let v = ok(&r);
        let next = v["next_offset"].as_u64();
        out.push((v, result_bytes(&r)));
        match next {
            Some(n) => offset = n,
            None => return out,
        }
        assert!(out.len() < 1000, "{rel}: too many pages");
    }
}

/// U1's recorder: every page of every case at the default limit and at 500, and the example projects' cases, written as
/// one JSON file per case to the folder `RCFD_F1076_RECORD`, the project's path replaced.
#[test]
#[ignore = "ADR 1261 U1: records the replies to the folder RCFD_F1076_RECORD, run once on the base and once on the head"]
fn u1_record_the_replies() {
    let out = PathBuf::from(std::env::var("RCFD_F1076_RECORD").expect("RCFD_F1076_RECORD"));
    std::fs::create_dir_all(&out).unwrap();
    let mut projects = vec![("seeds".to_string(), build_project("f1076-u1"))];
    for p in ["axial-fan", "quick-start", "wind-tunnel"] {
        let copy = scratch(&format!("f1076-u1-{p}")).join("proj");
        copy_dir(&here().join("../../example-projects").join(p), &copy, &["runs"]);
        std::fs::create_dir_all(copy.join("runs")).unwrap();
        let mut names: Vec<String> = std::fs::read_dir(copy.join("cases"))
            .unwrap()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "toml"))
            .map(|e| e.path().file_stem().unwrap().to_string_lossy().into_owned())
            .collect();
        names.sort();
        projects.push((p.to_string(), (copy, names)));
    }
    let mut n = 0;
    for (project, (dir, names)) in projects {
        let s = server(&dir, Policy::default());
        for name in names {
            let rel = format!("cases/{name}.toml");
            let mut all = Vec::new();
            for limit in [None, Some(500)] {
                for (v, bytes) in pages(&s, &rel, limit) {
                    assert!(bytes <= BUDGET, "P2 {project}/{name}: a page of {bytes} bytes");
                    all.push(v);
                    n += 1;
                }
            }
            let mut text = serde_json::to_string_pretty(&all).unwrap();
            for d in [
                dir.to_string_lossy().replace('\\', "\\\\"),
                dir.to_string_lossy().replace('\\', "/"),
            ] {
                text = text.replace(&d, "<project>");
            }
            std::fs::write(out.join(format!("{project}-{name}.json")), text).unwrap();
        }
    }
    println!("U1: {n} pages recorded in {}", out.display());
}

// ---- the expected graphs (ADR 1261, "The cases") ----

/// What a case's graph holds: the regions of its mesh, the other nodes as `id=kind` (`id=state` for a region that is not
/// in the mesh, `id` for a node without either), the edges as `from role to`.
#[derive(Clone, Default)]
struct Want {
    regions: Vec<String>,
    nodes: Vec<String>,
    edges: Vec<String>,
}

fn own(x: &[&str]) -> Vec<String> {
    x.iter().map(ToString::to_string).collect()
}

impl Want {
    fn regions(list: &[&str]) -> Want {
        Want {
            regions: own(list),
            ..Want::default()
        }
    }
    fn plus(mut self, nodes: &[&str], edges: &[&str]) -> Want {
        self.nodes.extend(own(nodes));
        self.edges.extend(own(edges));
        self
    }
    fn less(mut self, nodes: &[&str], edges: &[&str]) -> Want {
        for (list, gone) in [(&mut self.nodes, nodes), (&mut self.edges, edges)] {
            for x in gone {
                let i = list.iter().position(|y| y == x).unwrap_or_else(|| panic!("no {x}"));
                list.remove(i);
            }
        }
        self
    }
}

const ANNULUS: [&str; 5] = [
    "cell_zone:rotor",
    "patch:inner",
    "patch:outer",
    "patch:zmin",
    "patch:zmax",
];
const SECTOR: [&str; 9] = [
    "cell_zone:rotor",
    "patch:inner",
    "patch:outer",
    "patch:zmin",
    "patch:zmax",
    "patch:theta_min",
    "patch:theta_max",
    "patch:sliding_wrap_a",
    "patch:sliding_wrap_b",
];
const STATOR_360: [&str; 8] = [
    "cell_zone:rotor",
    "cell_zone:stator",
    "patch:hub",
    "patch:rotor_interface",
    "patch:stator_interface",
    "patch:casing",
    "patch:inlet",
    "patch:outlet",
];
const BOX_REGIONS: [&str; 6] = [
    "patch:xmin",
    "patch:xmax",
    "patch:ymin",
    "patch:ymax",
    "patch:zmin",
    "patch:zmax",
];
const INNER_LOADS: &str = "patch:inner loads dof:rotor.rotation";

/// K of ADR 1261 on the regions `regions`.
fn k(regions: &[&str]) -> Want {
    Want::regions(regions).plus(
        &[
            "motion:rotor=solved",
            "dof:rotor.rotation=solved",
            "technique:mesh.sliding=sliding",
            "pair:mesh.generator=interface",
        ],
        &[
            "dof:rotor.rotation drives motion:rotor",
            "motion:rotor drives technique:mesh.sliding",
            "motion:rotor moves cell_zone:rotor",
            "technique:mesh.sliding moves cell_zone:rotor",
            "technique:mesh.sliding joins pair:mesh.generator",
            "pair:mesh.generator joins cell_zone:rotor",
            INNER_LOADS,
        ],
    )
}

/// S of ADR 1261.
fn s(w: Want) -> Want {
    w.plus(
        &[
            "pair:theta_max+theta_min=periodic",
            "pair:sliding_wrap_a+sliding_wrap_b=periodic",
        ],
        &[
            "pair:theta_max+theta_min joins patch:theta_max",
            "pair:theta_max+theta_min joins patch:theta_min",
            "pair:sliding_wrap_a+sliding_wrap_b joins patch:sliding_wrap_a",
            "pair:sliding_wrap_a+sliding_wrap_b joins patch:sliding_wrap_b",
        ],
    )
}

fn drive(w: Want) -> Want {
    w.plus(
        &["connector:drive=constant"],
        &["connector:drive loads dof:rotor.rotation"],
    )
}

/// K on the named pair `stage`.
fn stage_pair(regions: &[&str], state: &str) -> Want {
    drive(k(regions))
        .less(
            &["pair:mesh.generator=interface"],
            &[
                "technique:mesh.sliding joins pair:mesh.generator",
                "pair:mesh.generator joins cell_zone:rotor",
            ],
        )
        .plus(
            &[
                "pair:mesh.interfaces.stage=interface",
                &format!("patch:rotor_side={state}"),
                &format!("patch:stator_side={state}"),
            ],
            &[
                "technique:mesh.sliding joins pair:mesh.interfaces.stage",
                "pair:mesh.interfaces.stage joins cell_zone:rotor",
                "pair:mesh.interfaces.stage joins patch:rotor_side",
                "pair:mesh.interfaces.stage joins patch:stator_side",
            ],
        )
}

/// The cases with a motion entry (G1).
fn motion_cases() -> Vec<(&'static str, Want)> {
    let moves = "motion:rotor moves cell_zone:rotor";
    vec![
        ("g01", k(&ANNULUS)),
        ("g02", drive(s(k(&SECTOR)))),
        (
            "g03",
            s(k(&SECTOR)).plus(
                &[
                    "connector:drive=table",
                    "connector:governor=limit",
                    "connector:brake=brake",
                ],
                &[
                    "connector:drive loads dof:rotor.rotation",
                    "connector:governor loads dof:rotor.rotation",
                    "connector:brake loads dof:rotor.rotation",
                ],
            ),
        ),
        (
            "g04",
            s(k(&SECTOR)).plus(
                &[
                    "motion:motor=solved",
                    "dof:motor.rotation=solved",
                    "connector:shaft=spring",
                    "connector:shaft_damping=damper",
                    "connector:speed_control=controller",
                    "connector:windage=controller",
                ],
                &[
                    "dof:motor.rotation drives motion:motor",
                    "connector:shaft loads dof:motor.rotation",
                    "connector:shaft loads dof:rotor.rotation",
                    "connector:shaft_damping loads dof:motor.rotation",
                    "connector:shaft_damping loads dof:rotor.rotation",
                    "connector:speed_control loads dof:motor.rotation",
                    "dof:motor.rotation drives connector:speed_control",
                    "connector:windage loads dof:motor.rotation",
                    "dof:motor.rotation drives connector:windage",
                ],
            ),
        ),
        ("g05", stage_pair(&ANNULUS, "joined")),
        (
            "g06",
            k(&ANNULUS)
                .less(&["motion:rotor=solved", "dof:rotor.rotation=solved"], &[INNER_LOADS])
                .plus(&["motion:rotor=prescribed", "dof:rotor.rotation=prescribed"], &[]),
        ),
        ("g07", drive(k(&ANNULUS))),
        (
            "g08",
            drive(k(&ANNULUS)).plus(&[], &["patch:zmin loads dof:rotor.rotation"]),
        ),
        (
            "g09",
            k(&ANNULUS).plus(
                &["solid_case:blade.toml"],
                &["solid_case:blade.toml couples motion:rotor"],
            ),
        ),
        (
            "g10",
            drive(k(&ANNULUS))
                .less(&[], &[moves])
                .plus(&["cell_zone:rotr=missing"], &["motion:rotor moves cell_zone:rotr"]),
        ),
        (
            "g11",
            k(&ANNULUS).plus(
                &["connector:drive=constant", "dof:rotr.rotation=missing"],
                &["connector:drive loads dof:rotr.rotation"],
            ),
        ),
        (
            "g12",
            drive(k(&ANNULUS))
                .less(&[], &["motion:rotor drives technique:mesh.sliding", INNER_LOADS])
                .plus(&["motion:rotr=missing"], &["motion:rotr drives technique:mesh.sliding"]),
        ),
        (
            "g13",
            drive(k(&ANNULUS)).plus(
                &["motion:second=prescribed", "dof:second.rotation=prescribed"],
                &[
                    "dof:second.rotation drives motion:second",
                    "motion:second moves cell_zone:rotor",
                ],
            ),
        ),
        (
            "g14",
            stage_pair(&[], "unknown")
                .less(&[], &[INNER_LOADS])
                .plus(&["cell_zone:rotor=unknown"], &[]),
        ),
    ]
}

/// The cases without a motion entry (G2), the solid ones with the sets the solid case gives.
fn other_cases() -> Vec<(&'static str, Want)> {
    let sets = |name: &str| {
        let c = SolidCase::load(run().dir.join(format!("cases/{name}.toml"))).unwrap();
        let kinds = ["node_set", "element_set", "surface_set"];
        let mut out = Vec::new();
        for (kind, names) in kinds.iter().zip(c.set_names().unwrap()) {
            out.extend(names.iter().map(|n| format!("{kind}:{n}")));
        }
        assert!(!out.is_empty());
        Want {
            regions: out,
            ..Want::default()
        }
    };
    let sliding = [
        "technique:mesh.sliding moves cell_zone:rotor",
        "technique:mesh.sliding joins pair:mesh.generator",
        "pair:mesh.generator joins cell_zone:rotor",
    ];
    let turned = ["technique:mesh.sliding=sliding", "pair:mesh.generator=interface"];
    vec![
        ("g15", Want::regions(&ANNULUS).plus(&turned, &sliding)),
        (
            "g16",
            Want::regions(&[
                "patch:xmin",
                "patch:xmax",
                "patch:ymin",
                "patch:ymax",
                "patch:frontAndBack",
            ])
            .plus(&turned, &sliding)
            .plus(
                &["cell_zone:rotor=run", "pair:xmax+xmin=periodic"],
                &["pair:xmax+xmin joins patch:xmax", "pair:xmax+xmin joins patch:xmin"],
            ),
        ),
        (
            "g17",
            Want::regions(&BOX_REGIONS).plus(
                &["technique:dynamic_mesh=dynamic_mesh"],
                &[
                    "technique:dynamic_mesh moves patch:xmin",
                    "patch:xmin loads technique:dynamic_mesh",
                ],
            ),
        ),
        (
            "g18",
            Want::regions(&[
                "patch:inner",
                "patch:outer",
                "patch:zmin",
                "patch:plane_out",
                "patch:plane_in",
                "patch:zmax",
            ])
            .plus(
                &["technique:sources.rotor=mrf", "pair:mixing_plane=mixing_plane"],
                &[
                    "pair:mixing_plane joins patch:plane_out",
                    "pair:mixing_plane joins patch:plane_in",
                ],
            ),
        ),
        (
            "b05",
            Want::regions(&STATOR_360).plus(
                &["technique:sources.spin=rotating_frame", "cell_zone:rotr=missing"],
                &["technique:sources.spin moves cell_zone:rotr"],
            ),
        ),
        (
            "g20",
            Want::regions(&BOX_REGIONS).plus(
                &["coupling_surface:cosim"],
                &["coupling_surface:cosim couples patch:xmin"],
            ),
        ),
        (
            "g21",
            Want::regions(&BOX_REGIONS).plus(
                &["pair:mesh.periodic_pairs.along=periodic"],
                &[
                    "pair:mesh.periodic_pairs.along joins patch:xmin",
                    "pair:mesh.periodic_pairs.along joins patch:xmax",
                ],
            ),
        ),
        (
            "cavity",
            Want::regions(&["patch:lid", "patch:walls", "patch:frontAndBack"]),
        ),
        ("c01", Want::regions(&STATOR_360)),
        ("s00", sets("s00")),
        (
            "ring",
            sets("ring").plus(
                &["pair:cyclic=periodic"],
                &[
                    "pair:cyclic joins surface_set:ymin",
                    "pair:cyclic joins surface_set:ymax",
                ],
            ),
        ),
        ("b01", Want::default()),
    ]
}

// ---- the calls, made once ----

struct Run {
    dir: PathBuf,
    /// Every page of the reply of every case, with its text's bytes.
    replies: BTreeMap<String, Vec<(Value, usize)>>,
    /// The regions `inspect_mesh` lists, or its refusal.
    inventories: BTreeMap<String, Option<BTreeSet<String>>>,
    /// Files changed, added and removed by the calls.
    written: [usize; 3],
}

fn run() -> &'static Run {
    static RUN: OnceLock<Run> = OnceLock::new();
    RUN.get_or_init(|| {
        let (dir, names) = build_project("f1076");
        let before = snapshot(&dir);
        let server = server(&dir, Policy::default());
        let (mut replies, mut inventories) = (BTreeMap::new(), BTreeMap::new());
        for n in &names {
            let rel = format!("cases/{n}.toml");
            replies.insert(n.clone(), pages(&server, &rel, None));
            let mut offset = Some(0);
            let mut found = Some(BTreeSet::new());
            while let (Some(o), Some(list)) = (offset, &mut found) {
                let r = call(&server, "inspect_mesh", json!({"case": rel, "offset": o}));
                if r["isError"] == true {
                    found = None;
                    break;
                }
                let v = ok(&r);
                for x in v["regions"].as_array().unwrap() {
                    list.insert(format!("{}:{}", at(x, "entity"), at(x, "name")));
                }
                offset = v["next_offset"].as_u64();
            }
            inventories.insert(n.clone(), found);
        }
        drop(server);
        let after = snapshot(&dir);
        let changed = before
            .iter()
            .filter(|(p, b)| after.get(*p).is_some_and(|a| a != *b))
            .count();
        let added = after.keys().filter(|p| !before.contains_key(*p)).count();
        let removed = before.keys().filter(|p| !after.contains_key(*p)).count();
        Run {
            dir,
            replies,
            inventories,
            written: [changed, added, removed],
        }
    })
}

fn at<'v>(v: &'v Value, key: &str) -> &'v str {
    v[key].as_str().unwrap_or_else(|| panic!("no text {key} in {v}"))
}

fn list<'v>(v: &'v Value, key: &str) -> &'v [Value] {
    v[key].as_array().unwrap_or_else(|| panic!("no list {key} in {v}"))
}

fn graph_of(name: &str) -> &'static Value {
    let g = &run().replies[name][0].0["setup_graph"];
    assert!(g.get("omitted").is_none(), "{name}: the graph is cut");
    g
}

/// The differences of a graph from what is wanted; empty when they are equal as sets and nothing is there twice.
fn differences(graph: &Value, want: &Want) -> Vec<String> {
    let (mut nodes, mut edges) = (Vec::new(), Vec::new());
    for n in list(graph, "nodes") {
        let id = at(n, "id");
        let tag = if n["type"] == "region" { &n["state"] } else { &n["kind"] };
        nodes.push(match tag.as_str() {
            Some("mesh") => format!("{id} in the mesh"),
            Some(t) => format!("{id}={t}"),
            None => id.to_string(),
        });
    }
    for e in list(graph, "edges") {
        edges.push(format!("{} {} {}", at(e, "from"), at(e, "role"), at(e, "to")));
    }
    let mut wanted = want.nodes.clone();
    wanted.extend(want.regions.iter().map(|r| format!("{r} in the mesh")));
    let mut out = Vec::new();
    for (what, got, want) in [("node", nodes, wanted), ("edge", edges, want.edges.clone())] {
        let (g, w): (BTreeSet<_>, BTreeSet<_>) = (got.iter().collect(), want.iter().collect());
        if g.len() != got.len() {
            out.push(format!("a {what} is given twice"));
        }
        out.extend(w.difference(&g).map(|x| format!("missing {what}: {x}")));
        out.extend(g.difference(&w).map(|x| format!("unexpected {what}: {x}")));
    }
    out
}

fn compare(what: &str, cases: Vec<(&'static str, Want)>) {
    let mut bad = Vec::new();
    for (name, want) in &cases {
        let g = graph_of(name);
        let d = differences(g, want);
        println!(
            "{what} {name}: {} nodes, {} edges, {} differences",
            list(g, "nodes").len(),
            list(g, "edges").len(),
            d.len()
        );
        bad.extend(d.iter().map(|x| format!("{name}: {x}")));
    }
    assert!(bad.is_empty(), "{what}: {bad:#?}");
}

#[test]
fn g1_the_motion_cases_have_exactly_the_expected_graph() {
    compare("G1", motion_cases());
}

#[test]
fn g2_the_cases_without_a_motion_have_exactly_the_expected_graph() {
    compare("G2", other_cases());
}

/// NC: the comparison sees an edge removed, a node added and a state changed.
#[test]
fn nc_the_comparison_sees_a_difference() {
    let (_, want) = motion_cases().swap_remove(9);
    let g = graph_of("g10");
    assert!(differences(g, &want).is_empty());
    let mut a = g.clone();
    a["edges"].as_array_mut().unwrap().pop();
    let mut b = g.clone();
    b["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "motion:x", "type": "motion", "kind": "solved"}));
    let mut c = g.clone();
    for n in c["nodes"].as_array_mut().unwrap() {
        if n["state"] == "missing" {
            n["state"] = json!("mesh");
        }
    }
    let counts = [a, b, c].map(|x| differences(&x, &want).len());
    println!("NC: an edge removed, a node added, a state changed: {counts:?} differences (each must be > 0)");
    assert!(counts.iter().all(|n| *n > 0));
}

#[test]
fn g3_the_regions_are_those_of_inspect_mesh() {
    let r = run();
    let mut compared = Vec::new();
    for (name, found) in &r.inventories {
        let Some(found) = found else { continue };
        let got: BTreeSet<String> = list(graph_of(name), "nodes")
            .iter()
            .filter(|n| n["state"] == "mesh")
            .map(|n| at(n, "id").to_string())
            .collect();
        assert_eq!(&got, found, "G3 {name}");
        compared.push(name.as_str());
    }
    println!("G3: {} cases equal: {compared:?}", compared.len());
    for n in ["g01", "g02", "g05", "g16", "g18", "c01", "cavity"] {
        assert!(compared.contains(&n), "G3: inspect_mesh does not take {n}");
    }
}

#[test]
fn g4_every_edge_joins_two_nodes_and_names_its_key() {
    let types = [
        "region",
        "motion",
        "dof",
        "connector",
        "technique",
        "pair",
        "coupling_surface",
        "solid_case",
    ];
    let (mut nodes, mut edges) = (0, 0);
    for (name, pages) in &run().replies {
        let g = graph_of(name);
        let spec: Vec<&str> = pages
            .iter()
            .flat_map(|(p, _)| list(p, "spec"))
            .map(|e| at(e, "path"))
            .collect();
        let is_key = |p: &str| p == "mesh" || spec.iter().any(|s| *s == p || s.starts_with(&format!("{p}.")));
        let ids: BTreeSet<&str> = list(g, "nodes").iter().map(|n| at(n, "id")).collect();
        for n in list(g, "nodes") {
            assert!(types.contains(&at(n, "type")), "G4 {name}: {n}");
            assert!(n["type"] == "region" || is_key(at(n, "path")), "G4 {name}: {n}");
            nodes += 1;
        }
        for e in list(g, "edges") {
            assert!(
                ids.contains(at(e, "from")) && ids.contains(at(e, "to")),
                "G4 {name}: {e}"
            );
            assert!(
                ["moves", "drives", "loads", "joins", "couples"].contains(&at(e, "role")),
                "G4 {name}: {e}"
            );
            assert!(is_key(at(e, "path")), "G4 {name}: {e}");
            edges += 1;
        }
    }
    println!("G4: {nodes} nodes and {edges} edges of {} cases", run().replies.len());
}

#[test]
fn g5_the_motion_keys_of_the_other_techniques_are_read() {
    let settings = json!({
        "motions": {"rotor": {"kind": "prescribed", "region": "rotor", "dofs": []}},
        "dynamic_mesh": {"enabled": true, "motion": "prescribed", "moving_patches": ["hub"], "region_motion": "rotor"},
        "sources": {"spin": {"type": "rotating_frame", "zone": "cell_zone", "cell_zone": "rotor", "motion": "rotor"}},
    });
    let g = rcfd_api::validate_case::setup_graph::flow(&settings, None);
    let want = Want::default().plus(
        &[
            "motion:rotor=prescribed",
            "dof:rotor.rotation=prescribed",
            "technique:dynamic_mesh=dynamic_mesh",
            "technique:sources.spin=rotating_frame",
            "cell_zone:rotor=unknown",
            "patch:hub=unknown",
        ],
        &[
            "dof:rotor.rotation drives motion:rotor",
            "motion:rotor moves cell_zone:rotor",
            "motion:rotor drives technique:dynamic_mesh",
            "motion:rotor drives technique:sources.spin",
            "technique:dynamic_mesh moves patch:hub",
            "technique:sources.spin moves cell_zone:rotor",
        ],
    );
    let d = differences(&g, &want);
    println!("G5: {} differences", d.len());
    assert!(d.is_empty(), "G5: {d:#?}");
}

// ---- the page ----

/// A graph of `joined` pairs of patches and `lone` patches without an edge.
fn large_graph(joined: usize, lone: usize) -> Value {
    let region =
        |n: String| json!({"id": format!("patch:{n}"), "type": "region", "name": n, "kind": "patch", "state": "mesh"});
    let (mut nodes, mut edges) = (Vec::new(), Vec::new());
    for i in 0..joined {
        let id = format!("pair:p{i}");
        nodes.push(json!({"id": id, "type": "pair", "name": format!("p{i}"), "kind": "periodic", "path": "mesh"}));
        edges.push(json!({"from": id, "to": format!("patch:side{i}"), "role": "joins", "path": "mesh"}));
    }
    nodes.extend((0..joined).map(|i| region(format!("side{i}"))));
    nodes.extend((0..lone).map(|i| region(format!("lone{i}"))));
    json!({"nodes": nodes, "edges": edges})
}

fn report(diagnostics: usize, spec: usize, graph: Value) -> rcfd_api::validate_case::Report {
    rcfd_api::validate_case::Report {
        kind: "flow",
        diagnostics: (0..diagnostics)
            .map(|i| json!({"code": "VC210", "severity": "info", "message": format!("diagnostic {i} {}", "x".repeat(150))}))
            .collect(),
        spec: (0..spec)
            .map(|i| json!({"path": format!("a.b.key{i}"), "value": "y".repeat(100), "source": "default"}))
            .collect(),
        setup_graph: graph,
    }
}

/// U2 and P1 on every page of `r`: the replies' `setup_graph`, one per page.
fn paged(what: &str, mut r: rcfd_api::validate_case::Report, limit: usize) -> Vec<Value> {
    let graph = r.setup_graph.clone();
    let mut out = Vec::new();
    let (mut offset, mut largest) = (0, 0);
    loop {
        let mut v = rcfd_api::validate_case::page(&r, "cases/x.toml", offset, limit, BUDGET);
        let bytes = v.to_string().len();
        largest = largest.max(bytes);
        assert!(bytes <= BUDGET, "P1 {what}: a page of {bytes} bytes");
        let g = v.as_object_mut().unwrap().remove("setup_graph").expect("setup_graph");
        r.setup_graph = json!({"nodes": [], "edges": []});
        let mut bare = rcfd_api::validate_case::page(&r, "cases/x.toml", offset, limit, BUDGET);
        bare.as_object_mut().unwrap().remove("setup_graph");
        assert_eq!(v, bare, "U2 {what}: the existing fields at offset {offset}");
        r.setup_graph = graph.clone();
        out.push(g);
        match v["next_offset"].as_u64() {
            Some(n) => offset = n as usize,
            None => break,
        }
    }
    println!(
        "P1 {what}: {} pages, the largest {largest} bytes (limit {BUDGET})",
        out.len()
    );
    out
}

/// The nodes and edges kept, those left out counted, no edge without its nodes, the lone regions left out first.
fn check_cut(what: &str, whole: &Value, g: &Value) -> usize {
    if g.is_null() {
        println!("P1 {what}: null");
        return 0;
    }
    let (n, e) = (list(g, "nodes"), list(g, "edges"));
    let left = |k: &str| g["omitted"][k].as_u64().unwrap_or(0) as usize;
    println!(
        "P1 {what}: {} nodes and {} edges kept, {} and {} omitted",
        n.len(),
        e.len(),
        left("nodes"),
        left("edges")
    );
    assert_eq!(n.len() + left("nodes"), list(whole, "nodes").len());
    assert_eq!(e.len() + left("edges"), list(whole, "edges").len());
    assert_eq!(
        n,
        &list(whole, "nodes")[..n.len()],
        "P1 {what}: the kept nodes are the first"
    );
    let ids: BTreeSet<&str> = n.iter().map(|x| at(x, "id")).collect();
    assert!(e
        .iter()
        .all(|x| ids.contains(at(x, "from")) && ids.contains(at(x, "to"))));
    n.len()
}

#[test]
fn p1_and_u2_the_graph_takes_what_the_budget_has_left() {
    // 5 000 regions, 20 of them joined: the lone ones are cut, the joined ones and the pairs kept
    let many = large_graph(20, 4980);
    for g in paged("5000 regions", report(3, 40, many.clone()), 200) {
        assert!(check_cut("5000 regions", &many, &g) >= 40);
        assert_eq!(list(&g, "edges").len(), 20);
        assert!(g["omitted"]["nodes"].as_u64() > Some(0));
    }
    // a spec that fills the budget, and diagnostics that fill half of it
    for (what, d, spec) in [("full spec", 0, 2000), ("full diagnostics", 400, 2000)] {
        let mut kept = Vec::new();
        for g in paged(what, report(d, spec, many.clone()), 500) {
            kept.push(check_cut(what, &many, &g));
        }
        assert!(
            kept[0] < kept[kept.len() - 1],
            "P1 {what}: the last page has room: {kept:?}"
        );
    }
    // a small graph is whole where it fits, and a page of one spec entry has the room
    let small = large_graph(5, 5);
    assert_eq!(paged("small", report(1, 10, small.clone()), 200), vec![small.clone()]);
    let first = rcfd_api::validate_case::page(&report(400, 2000, small.clone()), "cases/x.toml", 0, 1, BUDGET);
    assert_eq!(first["setup_graph"], small);
}

/// ADR 1267 P1 and U2: each synthetic report at the default limit and at 500.
#[test]
fn p1_and_u2_at_both_limits() {
    let (many, small) = (large_graph(20, 4980), large_graph(5, 5));
    for (what, d, spec, graph) in [
        ("5000 regions", 3, 40, &many),
        ("full spec", 0, 2000, &many),
        ("full diagnostics", 400, 2000, &many),
        ("small", 1, 10, &small),
    ] {
        for limit in [200, 500] {
            let what = format!("{what} at {limit}");
            for g in paged(&what, report(d, spec, graph.clone()), limit) {
                check_cut(&what, graph, &g);
            }
        }
    }
}

#[test]
fn p2_every_page_is_under_the_budget() {
    let all = run()
        .replies
        .iter()
        .flat_map(|(n, p)| p.iter().map(move |(_, b)| (*b, n)));
    let (largest, name) = all.max().unwrap();
    println!("P2: the largest page {largest} bytes, of {name} (limit {BUDGET})");
    assert!(largest < BUDGET);
}

/// ADR 1261, addendum 2: the pages at the largest `limit`, which the graph fills.
#[test]
fn p2_every_page_at_the_largest_limit_is_under_the_budget() {
    let (dir, names) = build_project("f1076-p2");
    let s = server(&dir, Policy::default());
    let mut all = Vec::new();
    for n in names {
        for (_, bytes) in pages(&s, &format!("cases/{n}.toml"), Some(500)) {
            all.push((bytes, n.clone()));
        }
    }
    all.sort();
    let (largest, name) = all.last().unwrap();
    println!(
        "P2 at limit 500: {} pages, the largest {largest} bytes, of {name} (limit {BUDGET})",
        all.len()
    );
    assert!(*largest < BUDGET);
}

#[test]
fn w1_nothing_is_written() {
    println!("W1: files changed, added, removed: {:?}", run().written);
    assert_eq!(run().written, [0, 0, 0]);
}
