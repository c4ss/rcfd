//! F-1250 (ADR 1301): `validate_case` on the sliding cases of ADR 1114 and ADR 1262 does not read the enumeration
//! `mesh.sliding.rotor_walls` as a patch name (corrected by F-1111, ADR 1266 D3). Rows W1 to W3 of the registration. The case
//! texts and the mesh file are those of `sliding_named_interface_f1031.rs` and `sliding_turned_axis_f1209.rs`.

use rcfd_api::validate_case::{validate, Input};
use rcfd_core::vec3::{self, Vec3};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{annulus_3d, Grading};
use rcfd_mesh::Mesh;
use serde_json::Value;
use std::path::{Path, PathBuf};

const KEY: &str = "mesh.sliding.rotor_walls";
const SHIFT: Vec3 = [0.7, -0.4, 1.1];
/// W3: the digests of the diagnostics of the ten cases on the base with the wrong attachment put back, less its VC200.
const RECORDED: [u64; 10] = [
    0x2940_8f30_0d7c_78bc,
    0x2940_8f30_0d7c_78bc,
    0x0961_2b07_b5ec_b5a5,
    0x0961_2b07_b5ec_b5a5,
    0x0961_2b07_b5ec_b5a5,
    0x2940_8f30_0d7c_78bc,
    0x2940_8f30_0d7c_78bc,
    0x0961_2b07_b5ec_b5a5,
    0x0961_2b07_b5ec_b5a5,
    0x0961_2b07_b5ec_b5a5,
];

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
        "\n[physics]\nnu = 0.01\n\n[initial]\nvelocity_expression_x = \"0.5 [1/s] * x\"\nvelocity_expression_y = \"-0.5 [1/s] * y\"\n\n[boundaries.inner]\nvelocity = \"fixed\"\n\n[boundaries.outer]\nvelocity = \"fixed\"\n\n[boundaries.zmin]\nvelocity = \"symmetry\"\n\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\n[solver]\nalgorithm = \"piso\"\nconvection = \"central\"\nnon_orthogonal_correctors = 6\nmomentum_rel_tol = 1e-13\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\nmomentum_max_iter = 5000\npressure_max_iter = 5000\ndt = {}\nend_time = 1.0\n",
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
        "[mesh]\ngenerator = \"{}\"\nnx = 24\nnx_right = 20\nsector_angle = 60.0\nny = 8\nnz = 1\nny_right = 8\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n\n[mesh.sliding]\nangular_velocity = {}\nrotor_walls = \"rotating\"\n\n[physics]\nnu = 0.01\n\n[initial]\nvelocity = [0.0, 0.0, 0.0]\n\n[boundaries.inner]\nvelocity = \"fixed\"\n\n[boundaries.outer]\nvelocity = \"fixed\"\n\n[boundaries.zmin]\nvelocity = \"symmetry\"\n\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\n[solver]\nalgorithm = \"piso\"\nconvection = \"central\"\nnon_orthogonal_correctors = 6\nmomentum_rel_tol = 1e-13\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\nmomentum_max_iter = 5000\npressure_max_iter = 5000\ndt = 0.005\nend_time = 10.0\n",
        "annulus_3d_sector_cylindrical_interface", omega
    )
}

/// PL: the planar case of `sliding_planar_case_f729.rs` (`sliding("rotating")`, walls fixed, `cw_initial(true)`).
fn pl() -> String {
    let px = " + 0.5 [m/s] * sin(2 * pi * x / 1 [m]) * 2 * (y / 1 [m]) * (1 - y / 1 [m]) * (1 - 2 * y / 1 [m])";
    let py = " - 0.5 [m/s] * 2 * pi * cos(2 * pi * x / 1 [m]) * (y / 1 [m])^2 * (1 - y / 1 [m])^2";
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 16\nlx = 1.0\nly = 1.0\nperiodic_x = true\n\n[mesh.sliding]\nrotor_walls = \"rotating\"\n\n[mesh.sliding.planar]\nslide_velocity = 1.0\nstator_nx = 16\n\n[physics]\nnu = 0.1\n\n[initial]\nvelocity_expression_x = \"1 [m/s] * y / 1 [m]{}\"\nvelocity_expression_y = \"0 [m/s]{}\"\n\n[boundaries.ymin]\nvelocity = \"fixed\"\n\n[boundaries.ymax]\nvelocity = \"fixed\"\n\n[solver]\nalgorithm = \"piso\"\nconvection = \"central\"\nnon_orthogonal_correctors = 6\nmomentum_rel_tol = 1e-13\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\nmomentum_max_iter = 5000\npressure_max_iter = 5000\ndt = 0.00493\nend_time = 10.0\n",
        px, py
    )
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

/// (sin, cos) of the turn of 30 degrees about x.
fn sc() -> (f64, f64) {
    30f64.to_radians().sin_cos()
}

/// `R v`.
fn turn(v: Vec3) -> Vec3 {
    let (s, c) = sc();
    [v[0], c * v[1] - s * v[2], s * v[1] + c * v[2]]
}

/// F of ADR 1114, or with `turned` the file of ADR 1262, its points moved by `X -> R X + s`; in `dir`.
fn file(dir: &Path, turned: bool) -> PathBuf {
    let block = |n: usize, r0: f64, r1: f64| {
        let m = annulus_3d(n, 8, 1, r0, r1, 0.1, 0.0, Grading::Uniform).unwrap();
        if !turned {
            return m;
        }
        let points = m.points().iter().map(|&p| vec3::add(turn(p), SHIFT)).collect();
        rcfd_mesh::motion::moved_mesh(&m, points).unwrap()
    };
    let path = dir.join(if turned { "turned.rcfdmesh" } else { "f.rcfdmesh" });
    let native = NativeMesh {
        mesh: Some(two_blocks(&block(144, 1.0, 1.5), &block(120, 1.5, 2.0))),
        ..Default::default()
    };
    write_file(&path, &native).unwrap();
    path
}

/// The five cases, each with the value `walls`.
fn cases(dir: &Path, walls: &str) -> Vec<(String, String)> {
    let valued = |t: String| t.replace("rotor_walls = \"rotating\"", &format!("rotor_walls = \"{walls}\""));
    let axis = turn([0.0, 0.0, 1.0]);
    let turned = nf(&file(dir, true), walls)
        .replace("origin = [0.0, 0.0, 0.0]", &format!("origin = {SHIFT:?}"))
        .replace("axis = [0.0, 0.0, 1.0]", &format!("axis = {axis:?}"));
    [
        ("annulus", na(walls)),
        ("sector", valued(se("1.0"))),
        ("planar", valued(pl())),
        ("named pair", nf(&file(dir, false), walls)),
        ("named pair, turned", turned),
    ]
    .into_iter()
    .map(|(n, t)| (format!("{n}, {walls}"), t))
    .collect()
}

fn diagnostics(dir: &Path, text: &str) -> Vec<Value> {
    validate(&Input {
        text,
        is_json: false,
        solid: false,
        base_dir: dir,
        root: dir,
        confine: &|_, _| Ok(()),
    })
    .diagnostics
}

fn folder(tag: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("f1250_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Prints the rows and fails with every one that is not met.
fn report(id: &str, rows: &[(String, bool)]) {
    for (t, ok) in rows {
        println!("{id}: {t}: {}", if *ok { "met" } else { "MISSED" });
    }
    assert!(rows.iter().all(|r| r.1), "{id}");
}

fn digest(ds: &[&Value]) -> u64 {
    let step = |h: u64, b: u8| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
    let text = serde_json::to_string(ds).unwrap();
    assert!(!text.contains("f1250_"), "a path of this run in a diagnostic");
    text.bytes().fold(0xcbf2_9ce4_8422_2325, step)
}

#[test]
fn w1_w3_the_values_of_rotor_walls_are_no_patches() {
    let dir = folder("w1");
    let (mut w1, mut w3) = (Vec::new(), Vec::new());
    let all = [cases(&dir, "rotating"), cases(&dir, "rest")].concat();
    for ((name, text), recorded) in all.iter().zip(RECORDED) {
        assert!(text.contains("rotor_walls = "), "{name}");
        let mut ds = diagnostics(&dir, text);
        ds.retain(|d| d["code"] != "SV305" && d["code"] != "SV316"); // F-1223, F-1460
        let (wrong, others): (Vec<&Value>, Vec<&Value>) =
            ds.iter().partition(|d| d["code"] == "VC200" && d["path"] == KEY);
        let codes: Vec<&str> = others.iter().filter_map(|d| d["code"].as_str()).collect();
        w1.push((
            format!("W1 {name}: {} VC200 at {KEY} (limit 0)", wrong.len()),
            wrong.is_empty(),
        ));
        let d = digest(&others);
        w3.push((
            format!("W3 {name}: others {codes:?}, digest {d:#018x} (base {recorded:#018x})"),
            d == recorded,
        ));
    }
    std::fs::remove_dir_all(&dir).unwrap();
    report("F-1250", &[w1, w3].concat());
}

#[test]
fn w2_an_unknown_patch_is_still_reported() {
    let dir = folder("w2");
    let text = na("rotating") + "\n[boundaries.nope]\nvelocity = \"fixed\"\n";
    let ds = diagnostics(&dir, &text);
    let n = ds
        .iter()
        .filter(|d| d["code"] == "VC200" && d["path"] == "boundaries.nope")
        .count();
    std::fs::remove_dir_all(&dir).unwrap();
    report(
        "F-1250",
        &[(format!("W2: {n} VC200 at boundaries.nope (limit 1)"), n == 1)],
    );
}
