//! ADR 1114, F-1031: `[mesh.sliding] interface = <name>` turns the rotor block of a named pair of `mesh.interfaces`
//! (F-1030); the generators provide their pair under the fixed name `rotor`. Checks S1, B1, B2, R1, R2, K1, K2 and NC1 of
//! the registration on F-303's NA case (`sliding_case_f303.rs`), the generator's two blocks written to one file, the sector
//! case of F-711 and the planar case of F-729. Each test prints its numbers and `met` or `MISSED` per row before its one
//! assertion. Every case text is a `format!` template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::Simulation;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{annulus_3d, Grading};
use rcfd_mesh::Mesh;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Steps of every run but R2: 10 dt = 0.0545 rad, more than the stator pitch 2 pi / 120 = 0.0524 rad.
const STEPS: usize = 10;

/// The base record of B1 (ADR 1114 Record 1): per case NA(rest), SE, PL the run's fingerprint and the case hash.
const BASE_B1: [(u64, u64); 3] = [
    (11186865759136972582, 6688750532161004841),
    (16608260886077392413, 3444203486367179336),
    (10757785024073653563, 8207399666259432670),
];

/// The base record of B2 (ADR 1114 Record 1): the refusals (i) to (v).
const BASE_B2: [&str; 5] = [
    "line 2: mesh.generator: mesh.generator = \"annulus_3d\" (annulus_3d_cylindrical_interface and annulus_3d_sector_cylindrical_interface are) is not available with [mesh.sliding] (the sliding interface runs transient laminar constant-property piso / pimple with time_scheme = euler, ADR 0637); remove the table [mesh.sliding] or this setting",
    "line 2: mesh.source: a mesh file is not available with [mesh.sliding] (the sliding interface runs transient laminar constant-property piso / pimple with time_scheme = euler, ADR 0637); remove the table [mesh.sliding] or this setting",
    "line 16: mesh.sliding.angular_velocity: the rotor sector of annulus_3d_sector_cylindrical_interface turns forwards only: angular_velocity >= 0 (the periodic sliding re-images the rotor one pitch forwards, ADR 0634, ADR 0646)",
    "line 18: mesh.sliding.coincidences: [mesh.sliding.coincidences] is for annulus_3d_sector_cylindrical_interface only: the full annulus of annulus_3d_cylindrical_interface is coupled at node coincidences always (F-710, ADR 0638); remove the table",
    "line 18: mesh.sliding.planar: [mesh.sliding.planar] is for mesh.generator = \"box_2d\" only (the planar periodic slider, ADR 1035); remove the table",
];

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn report(id: &str, rows: &[(String, bool)]) -> bool {
    for (t, ok) in rows {
        println!("{id}: {t}: {}", met(*ok));
    }
    rows.iter().all(|r| r.1)
}

/// A fresh folder for one test's files.
fn folder(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1031_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// G: NA's generator mesh section (`sliding_case_f303.rs`).
fn g_mesh() -> String {
    format!(
        "[mesh]\ngenerator = \"{}\"\nnx = 144\nny = 8\nnz = 1\nnx_right = 120\nny_right = 8\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n",
        "annulus_3d_cylindrical_interface"
    )
}

/// The mesh section of a file case naming `file`.
fn file_mesh(file: &Path) -> String {
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{}\"\n",
        file.to_string_lossy().replace('\\', "/")
    )
}

/// The entry `name` of `mesh.interfaces` with K_F's keys of F-1030 (or `rotor_patch`, `stator_patch`).
fn entry(name: &str, rotor_patch: &str, stator_patch: &str) -> String {
    format!(
        "\n[mesh.interfaces.{}]\nrotor_zone = \"rotor\"\nrotor_patch = \"{}\"\nstator_patch = \"{}\"\norigin = [0.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\n",
        name, rotor_patch, stator_patch
    )
}

/// `[mesh.sliding]` with `rotor_walls` `walls` and `extra` lines.
fn sliding(walls: &str, extra: &str) -> String {
    format!(
        "\n[mesh.sliding]\nangular_velocity = 1.0\nrotor_walls = \"{}\"\n{}",
        walls, extra
    )
}

/// NA of ADR 0637 after its mesh tables (the strain field, both walls fixed, symmetry planes).
fn na_rest() -> String {
    format!(
        "\n[physics]\nnu = 0.01\n\n[initial]\nvelocity_expression_x = \"0.5 [1/s] * x\"\nvelocity_expression_y = \"-0.5 [1/s] * y\"\n\n[boundaries.inner]\nvelocity = \"fixed\"\n\n[boundaries.outer]\nvelocity = \"fixed\"\n\n[boundaries.zmin]\nvelocity = \"symmetry\"\n\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\n[solver]\ncomponent_diagonal = \"averaged\"\nalgorithm = \"piso\"\nconvection = \"central\"\nnon_orthogonal_correctors = 6\nmomentum_rel_tol = 1e-13\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\nmomentum_max_iter = 5000\npressure_max_iter = 5000\ndt = {}\nend_time = 1.0\n",
        "0.00545415391248228"
    )
}

/// NA(w): the generator case.
fn na(walls: &str) -> String {
    format!("{}{}{}", g_mesh(), sliding(walls, ""), na_rest())
}

/// NF(w): the file F through `interface = "stage"`.
fn nf(file: &Path, walls: &str) -> String {
    format!(
        "{}{}{}{}",
        file_mesh(file),
        sliding(walls, "interface = \"stage\"\n"),
        entry("stage", "rotor_side", "stator_side"),
        na_rest()
    )
}

/// SE: the sector case of `sliding_sector_case_f711.rs` (initial velocity zero, walls fixed, symmetry planes).
fn se(omega: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"{}\"\nnx = 24\nnx_right = 20\nsector_angle = 60.0\nny = 8\nnz = 1\nny_right = 8\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n\n[mesh.sliding]\nangular_velocity = {}\nrotor_walls = \"rotating\"\n\n[physics]\nnu = 0.01\n\n[initial]\nvelocity = [0.0, 0.0, 0.0]\n\n[boundaries.inner]\nvelocity = \"fixed\"\n\n[boundaries.outer]\nvelocity = \"fixed\"\n\n[boundaries.zmin]\nvelocity = \"symmetry\"\n\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\n[solver]\ncomponent_diagonal = \"averaged\"\nalgorithm = \"piso\"\nconvection = \"central\"\nnon_orthogonal_correctors = 6\nmomentum_rel_tol = 1e-13\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\nmomentum_max_iter = 5000\npressure_max_iter = 5000\ndt = 0.005\nend_time = 10.0\n",
        "annulus_3d_sector_cylindrical_interface", omega
    )
}

/// PL: the planar case of `sliding_planar_case_f729.rs` (`sliding("rotating")`, walls fixed, `cw_initial(true)`).
fn pl() -> String {
    let px = " + 0.5 [m/s] * sin(2 * pi * x / 1 [m]) * 2 * (y / 1 [m]) * (1 - y / 1 [m]) * (1 - 2 * y / 1 [m])";
    let py = " - 0.5 [m/s] * 2 * pi * cos(2 * pi * x / 1 [m]) * (y / 1 [m])^2 * (1 - y / 1 [m])^2";
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 16\nlx = 1.0\nly = 1.0\nperiodic_x = true\n\n[mesh.sliding]\nrotor_walls = \"rotating\"\n\n[mesh.sliding.planar]\nslide_velocity = 1.0\nstator_nx = 16\n\n[physics]\nnu = 0.1\n\n[initial]\nvelocity_expression_x = \"1 [m/s] * y / 1 [m]{}\"\nvelocity_expression_y = \"0 [m/s]{}\"\n\n[boundaries.ymin]\nvelocity = \"fixed\"\n\n[boundaries.ymax]\nvelocity = \"fixed\"\n\n[solver]\ncomponent_diagonal = \"averaged\"\nalgorithm = \"piso\"\nconvection = \"central\"\nnon_orthogonal_correctors = 6\nmomentum_rel_tol = 1e-13\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\nmomentum_max_iter = 5000\npressure_max_iter = 5000\ndt = 0.00493\nend_time = 10.0\n",
        px, py
    )
}

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:?}\n{text}"))
}

/// A part of a patch of `two_blocks`: the block, its patch, its point and cell offsets.
type Part<'a> = (&'a Mesh, &'a str, usize, usize);

/// F-1030's `two_blocks`: a's points then b's, a's internal faces then b's, the patches `inner` (a's inner), `rotor_side`
/// (a's outer), `stator_side` (b's inner), `outer` (b's outer), `zmin` and `zmax` (a's faces then b's), zone `rotor`.
fn two_blocks(a: &Mesh, b: &Mesh) -> Mesh {
    let (npa, nca) = (a.n_points(), a.n_cells());
    let mut points = a.points().to_vec();
    points.extend_from_slice(b.points());
    let (mut faces, mut owner, mut neighbour) = (Vec::new(), Vec::new(), Vec::new());
    for (m, dp, dc) in [(a, 0, 0), (b, npa, nca)] {
        for f in 0..m.n_internal_faces() {
            faces.push(m.face_points(f).iter().map(|q| q + dp).collect::<Vec<usize>>());
            owner.push(m.owner()[f] + dc);
            neighbour.push(m.neighbour()[f] + dc);
        }
    }
    let parts: [(&str, Vec<Part>); 6] = [
        ("inner", vec![(a, "inner", 0, 0)]),
        ("rotor_side", vec![(a, "outer", 0, 0)]),
        ("stator_side", vec![(b, "inner", npa, nca)]),
        ("outer", vec![(b, "outer", npa, nca)]),
        ("zmin", vec![(a, "zmin", 0, 0), (b, "zmin", npa, nca)]),
        ("zmax", vec![(a, "zmax", 0, 0), (b, "zmax", npa, nca)]),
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
    out
}

fn write(m: &Mesh, path: PathBuf) -> PathBuf {
    write_file(
        &path,
        &NativeMesh {
            mesh: Some(m.clone()),
            ..Default::default()
        },
    )
    .unwrap();
    path
}

/// F: G's blocks (the generator's calls) in one file, in `dir`.
fn f_file(dir: &Path) -> PathBuf {
    let a = annulus_3d(144, 8, 1, 1.0, 1.5, 0.1, 0.0, Grading::Uniform).unwrap();
    let b = annulus_3d(120, 8, 1, 1.5, 2.0, 0.1, 0.0, Grading::Uniform).unwrap();
    write(&two_blocks(&a, &b), dir.join("f.rcfdmesh"))
}

/// ux, uy, uz, p and the face flux of a simulation.
fn fields(sim: &Simulation) -> Vec<Vec<f64>> {
    let mut out: Vec<Vec<f64>> = ["ux", "uy", "uz", "p"].iter().map(|f| sim.field(f).unwrap()).collect();
    out.push(sim.flux().to_vec());
    out
}

/// `steps` steps of the case `text`: steps done, no failure, the fields.
fn run(text: &str, steps: usize) -> (usize, bool, Vec<Vec<f64>>) {
    let mut sim = Simulation::new(&parse(text)).unwrap_or_else(|d| panic!("{d:?}"));
    let n = sim.run(steps);
    if let Some(f) = sim.failure() {
        println!("failure: {f}");
    }
    (n, sim.failure().is_none(), fields(&sim))
}

/// FNV-1a 64 over the bit patterns of the fields in order.
fn fingerprint(f: &[Vec<f64>]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for x in f.iter().flatten() {
        for b in x.to_bits().to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}

/// The largest absolute difference over the largest absolute value of `b`.
fn rel(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    let d = a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0f64, f64::max);
    let s = b.iter().map(|x| x.abs()).fold(0.0f64, f64::max);
    if s > 0.0 {
        d / s
    } else {
        d
    }
}

/// The diagnostics of the first of parse, `semantic_errors` and `Simulation::new` that refuses, joined; "no error".
fn refusal(text: &str) -> String {
    let join = |d: &[Diagnostic]| d.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n");
    match Case::parse_toml(text) {
        Err(d) => join(&d),
        Ok(c) => {
            let sem = c.semantic_errors();
            if !sem.is_empty() {
                return join(&sem);
            }
            match Simulation::new(&c) {
                Err(d) => join(&d),
                Ok(_) => "no error".into(),
            }
        }
    }
}

#[test]
fn s1_the_named_pair_slides_as_the_generator() {
    let dir = folder("s1");
    let f = f_file(&dir);
    let (ng, okg, g) = run(&na("rotating"), STEPS);
    let (nk, okk, k) = run(&nf(&f, "rotating"), STEPS);
    let mut rows = vec![(
        format!("steps {ng} (generator) and {nk} (named pair); no failure {okg} {okk}"),
        ng == STEPS && nk == STEPS && okg && okk,
    )];
    for (i, name) in ["ux", "uy", "uz", "p", "flux"].iter().enumerate() {
        let r = rel(&k[i], &g[i]);
        rows.push((format!("{name}: relative difference {r:.3e} (limit 1e-12)"), r <= 1e-12));
    }
    assert!(report("S1", &rows));
}

#[test]
fn b1_generator_sliding_runs_keep_their_bits() {
    let mut rows = Vec::new();
    for (i, (name, text)) in [("NA(rest)", na("rest")), ("SE", se("1.0")), ("PL", pl())]
        .iter()
        .enumerate()
    {
        let hash = parse(text).tree.content_hash();
        let (n, ok, f) = run(text, STEPS);
        let fp = fingerprint(&f);
        println!("B1 record {name}: fingerprint {fp}, case hash {hash}, steps {n}, no failure {ok}");
        rows.push((
            format!("{name}: fingerprint {fp} against {}", BASE_B1[i].0),
            fp == BASE_B1[i].0,
        ));
        rows.push((
            format!("{name}: case hash {hash} against {}", BASE_B1[i].1),
            hash == BASE_B1[i].1,
        ));
    }
    assert!(report("B1", &rows));
}

#[test]
fn b2_refused_generator_cases_keep_their_message_bytes() {
    let dir = folder("b2");
    let f = f_file(&dir);
    let cases = [
        na("rest").replace(
            "generator = \"annulus_3d_cylindrical_interface\"",
            "generator = \"annulus_3d\"",
        ),
        format!("{}{}{}", file_mesh(&f), sliding("rest", ""), na_rest()),
        se("-1.0"),
        format!(
            "{}{}{}",
            g_mesh(),
            sliding("rest", "\n[mesh.sliding.coincidences]\ncoupled = true\n"),
            na_rest()
        ),
        format!(
            "{}{}{}",
            g_mesh(),
            sliding("rest", "\n[mesh.sliding.planar]\nslide_velocity = 1.0\n"),
            na_rest()
        ),
    ];
    let mut rows = Vec::new();
    for (i, t) in cases.iter().enumerate() {
        let msg = refusal(t);
        println!("B2 record ({}): {msg:?}", i + 1);
        rows.push((format!("({}) equal to the base record", i + 1), msg == BASE_B2[i]));
    }
    assert!(report("B2", &rows));
}

/// R1 as registered, kept as the record of its miss (ADR 1114 Amendment 3: 1 of 4; the matcher did not allow the
/// `line <n>: ` prefix of a located diagnostic). The corrected test is `r1c_named_form_refusals_are_located`.
#[test]
#[ignore = "record of R1's miss, ADR 1114 Amendment 3 (defective matcher); see r1c"]
fn r1_named_form_refusals_are_located() {
    let dir = folder("r1");
    let f = f_file(&dir);
    let c = {
        let mut m = annulus_3d(24, 4, 2, 0.5, 1.0, 0.4, 0.0, Grading::Uniform).unwrap();
        let ids: Vec<usize> = (0..m.n_cells())
            .filter(|&i| m.cell_centres()[i][0].hypot(m.cell_centres()[i][1]) < 0.75)
            .collect();
        m.add_cell_zone("rotor", ids).unwrap();
        write(&m, dir.join("c.rcfdmesh"))
    };
    let at = |msg: &str, path: &str, needle: &str| {
        msg.lines()
            .any(|l| l.starts_with(&format!("{path}: ")) && l.contains(needle))
    };
    let checks = [
        (
            "(a) an unknown name",
            nf(&f, "rest").replace("interface = \"stage\"", "interface = \"nope\""),
            "mesh.sliding.interface",
            "stage",
        ),
        (
            "(b) a name on the generator",
            format!(
                "{}{}{}",
                g_mesh(),
                sliding("rest", "interface = \"stage\"\n"),
                na_rest()
            ),
            "mesh.sliding.interface",
            "rotor",
        ),
        (
            "(c) a second entry",
            format!("{}{}", nf(&f, "rest"), entry("other", "rotor_side", "stator_side")),
            "mesh.interfaces",
            "stage",
        ),
        (
            "(d) blocks that share nodes",
            format!(
                "{}{}{}{}",
                file_mesh(&c),
                sliding("rest", "interface = \"stage\"\n"),
                entry("stage", "inner", "outer"),
                na_rest()
            ),
            "mesh.interfaces.stage",
            "share 72 nodes",
        ),
    ];
    let mut rows = Vec::new();
    for (name, text, path, needle) in &checks {
        let msg = refusal(text);
        rows.push((
            format!("{name}: at {path} with '{needle}': {msg:?}"),
            at(&msg, path, needle),
        ));
    }
    assert!(report("R1", &rows));
}

/// The diagnostics of the first of parse, `semantic_errors` and `Simulation::new` that refuses; empty when none does.
fn diagnostics(text: &str) -> Vec<Diagnostic> {
    match Case::parse_toml(text) {
        Err(d) => d,
        Ok(c) => {
            let sem = c.semantic_errors();
            if !sem.is_empty() {
                return sem;
            }
            Simulation::new(&c).err().unwrap_or_default()
        }
    }
}

/// R1 corrected by ADR 1114 Amendment 3: the same cases, paths and needles, matched on the `path` and `message` fields.
#[test]
fn r1c_named_form_refusals_are_located() {
    let dir = folder("r1c");
    let f = f_file(&dir);
    let c = {
        let mut m = annulus_3d(24, 4, 2, 0.5, 1.0, 0.4, 0.0, Grading::Uniform).unwrap();
        let ids: Vec<usize> = (0..m.n_cells())
            .filter(|&i| m.cell_centres()[i][0].hypot(m.cell_centres()[i][1]) < 0.75)
            .collect();
        m.add_cell_zone("rotor", ids).unwrap();
        write(&m, dir.join("c.rcfdmesh"))
    };
    let checks = [
        (
            "(a) an unknown name",
            nf(&f, "rest").replace("interface = \"stage\"", "interface = \"nope\""),
            "mesh.sliding.interface",
            "stage",
        ),
        (
            "(b) a name on the generator",
            format!(
                "{}{}{}",
                g_mesh(),
                sliding("rest", "interface = \"stage\"\n"),
                na_rest()
            ),
            "mesh.sliding.interface",
            "rotor",
        ),
        (
            "(c) a second entry",
            format!("{}{}", nf(&f, "rest"), entry("other", "rotor_side", "stator_side")),
            "mesh.interfaces",
            "stage",
        ),
        (
            "(d) blocks that share nodes",
            format!(
                "{}{}{}{}",
                file_mesh(&c),
                sliding("rest", "interface = \"stage\"\n"),
                entry("stage", "inner", "outer"),
                na_rest()
            ),
            "mesh.interfaces.stage",
            "share 72 nodes",
        ),
    ];
    let mut rows = Vec::new();
    for (name, text, path, needle) in &checks {
        let d = diagnostics(text);
        rows.push((
            format!("{name}: at {path} with '{needle}': {d:?}"),
            d.iter().any(|x| x.path == *path && x.message.contains(needle)),
        ));
    }
    assert!(report("R1c", &rows));
}

#[test]
fn r2_the_fixed_name_of_the_generator_pair() {
    let (n0, ok0, a) = run(&na("rest"), 2);
    let named = format!(
        "{}{}{}",
        g_mesh(),
        sliding("rest", "interface = \"rotor\"\n"),
        na_rest()
    );
    let (n1, ok1, b) = run(&named, 2);
    let (fa, fb) = (fingerprint(&a), fingerprint(&b));
    let rows = vec![(
        format!("steps {n0} {n1}, no failure {ok0} {ok1}; fingerprints {fa} and {fb}"),
        n0 == 2 && n1 == 2 && ok0 && ok1 && fa == fb,
    )];
    assert!(report("R2", &rows));
}

#[test]
fn k1_the_key_is_an_optional_string() {
    let js = rcfd_api::schema::case_schema().to_json_schema();
    let k = &js["properties"]["mesh"]["properties"]["sliding"]["properties"]["interface"];
    let d = Case::new();
    let rows = vec![
        (
            format!("type {} default {}", k["type"], k["default"]),
            k["type"] == json!("string") && k["default"] == json!(""),
        ),
        (
            "Case::new() holds no mesh.sliding".into(),
            d.tree.to_json()["mesh"].get("sliding").is_none(),
        ),
    ];
    assert!(report("K1", &rows));
}

/// `schemaLeaves` of `apps/studio-web/tests/support/capabilities.ts` (lines 89 to 116), as F-1030's K2: (path, type).
fn leaves(node: &Value, at: &mut Vec<String>, out: &mut Vec<(String, Value)>) {
    let mut inner = false;
    if let Some(props) = node.get("properties").and_then(Value::as_object) {
        for (k, v) in props {
            if v.is_object() {
                inner = true;
                at.push(k.clone());
                leaves(v, at, out);
                at.pop();
            }
        }
    }
    if let Some(ap) = node.get("additionalProperties").filter(|v| v.is_object()) {
        inner = true;
        at.push("*".into());
        leaves(ap, at, out);
        at.pop();
    }
    if let Some(items) = node.get("items").filter(|v| v.is_object()) {
        if items.get("properties").is_some_and(Value::is_object)
            || items.get("additionalProperties").is_some_and(Value::is_object)
        {
            inner = true;
            at.push("[]".into());
            leaves(items, at, out);
            at.pop();
        }
    }
    if !inner && !at.is_empty() {
        let ty = node
            .get("type")
            .filter(|t| t.is_string() || t.is_array())
            .cloned()
            .unwrap_or(Value::Null);
        out.push((at.join("."), ty));
    }
}

#[test]
#[ignore = "record of K2 as registered, met before the inventory edit (local run at fa2ffbb4c, gate run 49818462580); restated as K2b by ADR 1114 Amendment 5"]
fn k2_the_inventory_gains_only_the_new_keys() {
    let js = rcfd_api::schema::case_schema().to_json_schema();
    let mut live = Vec::new();
    leaves(&js, &mut Vec::new(), &mut live);
    let live: BTreeSet<String> = live.iter().map(|(p, t)| format!("case:{p} {t}")).collect();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/studio-web/capabilities/inventory.json");
    let inv: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let committed: BTreeSet<String> = inv["capabilities"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["kind"] == json!("case_key"))
        .map(|c| {
            format!(
                "{} {}",
                c["id"].as_str().unwrap(),
                c.get("type").cloned().unwrap_or(Value::Null)
            )
        })
        .collect();
    let want: BTreeSet<String> = [
        "case:mesh.interfaces.*.axis \"array\"",
        "case:mesh.interfaces.*.origin \"array\"",
        "case:mesh.interfaces.*.rotor_patch \"string\"",
        "case:mesh.interfaces.*.rotor_zone \"string\"",
        "case:mesh.interfaces.*.stator_patch \"string\"",
        "case:mesh.sliding.interface \"string\"",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let added: BTreeSet<String> = live.difference(&committed).cloned().collect();
    let removed: BTreeSet<String> = committed.difference(&live).cloned().collect();
    let rows = vec![
        (format!("live minus committed {added:?}"), added == want),
        (format!("committed minus live {removed:?}"), removed.is_empty()),
    ];
    assert!(report("K2", &rows));
}

/// K2b (ADR 1114 Amendment 5): after the maintainer's additive edit, the committed inventory holds the live `case_key`
/// rows, `case:mesh.sliding.interface` among them.
#[test]
fn k2b_the_inventory_holds_the_new_key() {
    let js = rcfd_api::schema::case_schema().to_json_schema();
    let mut live = Vec::new();
    leaves(&js, &mut Vec::new(), &mut live);
    let live: BTreeSet<String> = live.iter().map(|(p, t)| format!("case:{p} {t}")).collect();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/studio-web/capabilities/inventory.json");
    let inv: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let committed: BTreeSet<String> = inv["capabilities"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["kind"] == json!("case_key"))
        .map(|c| {
            format!(
                "{} {}",
                c["id"].as_str().unwrap(),
                c.get("type").cloned().unwrap_or(Value::Null)
            )
        })
        .collect();
    let row = "case:mesh.sliding.interface \"string\"";
    println!("K2b: live {} rows, committed {} rows", live.len(), committed.len());
    let rows = vec![
        ("live equals committed".to_string(), live == committed),
        (format!("the row present: {row}"), committed.contains(row)),
    ];
    assert!(report("K2b", &rows));
}

#[test]
fn nc1_the_comparison_sees_another_run() {
    let dir = folder("nc1");
    let f = f_file(&dir);
    let (_, _, g) = run(&na("rotating"), STEPS);
    let (_, _, k) = run(&nf(&f, "rest"), STEPS);
    let r = rel(&k[0], &g[0]);
    let rows = vec![(
        format!("ux: relative difference {r:.3e} (must exceed 1e-12)"),
        r > 1e-12,
    )];
    assert!(report("NC1", &rows));
}
