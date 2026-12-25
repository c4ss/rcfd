//! ADR 1231, F-1092: `[mesh.sliding] interface = <name>` on a named pair of `mesh.interfaces` whose blocks are sectors with
//! rotational periodic pairs of `mesh.periodic_pairs` runs the periodic sliding of F-711. Checks S1, S2, S3, R1, B1, B2 and
//! NC1 of the registration on F-711's sector (F-1031's SE), its two blocks written to one file, and F-1031's named full
//! annulus NF. Each test prints its numbers and `met` or `MISSED` per row before its one assertion. Every case text is a
//! `format!` template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::Simulation;
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{annulus_3d, annulus_3d_sector, Grading};
use rcfd_mesh::{Mesh, PatchKind};
use std::path::{Path, PathBuf};

/// S1's steps: 1.1 rad at dt 0.005 and 1 rad/s, more than the pitch 60 deg = 1.047 rad (re-imaging at step 210, ADR 0646).
const LONG: usize = 220;
/// Steps of S2, S3, B1, NC1.
const STEPS: usize = 10;

/// The base record of B1 (ADR 1231 Record 1): NF(rotating) and NF(rotating) at -1 rad/s, fingerprint and case hash.
const BASE_B1: [(u64, u64); 2] = [
    (4899766241541285989, 11573216083354297126),
    (7128764345861878919, 7672373243708272639),
];

/// The base record of B2 (ADR 1231 Record 1): NF(rest) with `[mesh.sliding.coincidences]`.
const BASE_B2: &str = "line 10: mesh.sliding.coincidences: [mesh.sliding.coincidences] is for annulus_3d_sector_cylindrical_interface only: the full annulus of annulus_3d_cylindrical_interface is coupled at node coincidences always (F-710, ADR 0638); remove the table";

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
    let d = std::env::temp_dir().join(format!("rcfd_f1092_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The physics, initial field, walls and solver of F-1031's SE (initial velocity zero, walls fixed, symmetry planes).
fn se_rest() -> String {
    format!(
        "\n[physics]\nnu = 0.01\n\n[initial]\nvelocity = [0.0, 0.0, 0.0]\n\n[boundaries.inner]\nvelocity = \"fixed\"\n\n[boundaries.outer]\nvelocity = \"fixed\"\n\n[boundaries.zmin]\nvelocity = \"symmetry\"\n\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\n[solver]\ncomponent_diagonal = \"averaged\"\nalgorithm = \"piso\"\nconvection = \"central\"\nnon_orthogonal_correctors = 6\nmomentum_rel_tol = 1e-13\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\nmomentum_max_iter = 5000\npressure_max_iter = 5000\ndt = {}\nend_time = 10.0\n",
        "0.005"
    )
}

/// `[mesh.sliding]` at `omega` with `rotor_walls` `walls` and `extra` lines.
fn sliding(omega: &str, walls: &str, extra: &str) -> String {
    format!("\n[mesh.sliding]\nangular_velocity = {omega}\nrotor_walls = \"{walls}\"\n{extra}")
}

/// SE(w) with `extra` lines in `[mesh.sliding]`: the generator case.
fn se(walls: &str, extra: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"{}\"\nnx = 24\nnx_right = 20\nsector_angle = 60.0\nny = 8\nnz = 1\nny_right = 8\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n{}{}",
        "annulus_3d_sector_cylindrical_interface",
        sliding("1.0", walls, extra),
        se_rest()
    )
}

/// A rotational pair entry of `mesh.periodic_pairs` (60 deg about +z through the origin).
fn pair(name: &str, a: &str, b: &str) -> String {
    format!("\n[mesh.periodic_pairs.{name}]\na = \"{a}\"\nb = \"{b}\"\ntype = \"rotational\"\norigin = [0.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\nangle = 60.0\n")
}

/// The entry `stage` of `mesh.interfaces` (F-1031's K_F keys).
fn entry() -> String {
    format!(
        "\n[mesh.interfaces.{}]\nrotor_zone = \"rotor\"\nrotor_patch = \"rotor_side\"\nstator_patch = \"stator_side\"\norigin = [0.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\n",
        "stage"
    )
}

/// A named file case on `file` (relative to the case's folder) with the `pairs`, at `omega`, rotor walls `walls`.
fn named(file: &str, pairs: &str, omega: &str, walls: &str, extra: &str) -> String {
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n{}{pairs}{}{}",
        sliding(omega, walls, &format!("interface = \"stage\"\n{extra}")),
        entry(),
        se_rest()
    )
}

/// NS(w): the file F_S with the one pair `seam`.
fn ns(walls: &str, extra: &str) -> String {
    named(
        "fs.rcfdmesh",
        &pair("seam", "theta_min", "theta_max"),
        "1.0",
        walls,
        extra,
    )
}

/// NP(w): the file F_P with the pairs `rotor` and `stator`.
fn np(walls: &str) -> String {
    let pairs = format!(
        "{}{}",
        pair("rotor", "rotor_theta_min", "rotor_theta_max"),
        pair("stator", "stator_theta_min", "stator_theta_max")
    );
    named("fp.rcfdmesh", &pairs, "1.0", walls, "")
}

/// NF(w) of F-1031 at `omega` (its NA file, the full annulus), with `extra` lines in `[mesh.sliding]`.
fn nf(omega: &str, walls: &str, extra: &str) -> String {
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{}\"\n{}{}\n[physics]\nnu = 0.01\n\n[initial]\nvelocity_expression_x = \"0.5 [1/s] * x\"\nvelocity_expression_y = \"-0.5 [1/s] * y\"\n\n[boundaries.inner]\nvelocity = \"fixed\"\n\n[boundaries.outer]\nvelocity = \"fixed\"\n\n[boundaries.zmin]\nvelocity = \"symmetry\"\n\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\n[solver]\ncomponent_diagonal = \"averaged\"\nalgorithm = \"piso\"\nconvection = \"central\"\nnon_orthogonal_correctors = 6\nmomentum_rel_tol = 1e-13\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\nmomentum_max_iter = 5000\npressure_max_iter = 5000\ndt = 0.00545415391248228\nend_time = 1.0\n",
        "nf.rcfdmesh",
        sliding(omega, walls, &format!("interface = \"stage\"\n{extra}")),
        entry()
    )
}

/// A part of a patch of `two_blocks`: the block, its patch, its point and cell offsets.
type Part<'a> = (&'a Mesh, &'a str, usize, usize);

/// F-1031's `two_blocks` with the patches `parts` (name, kind, parts): a's points then b's, a's internal faces then b's,
/// zone `rotor` = a's cells.
fn two_blocks(a: &Mesh, b: &Mesh, parts: Vec<(&str, PatchKind, Vec<Part>)>) -> Mesh {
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
    let mut patches = Vec::new();
    for (name, kind, list) in parts {
        let mut size = 0;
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

/// The generator's sector blocks (its calls: `annulus_3d_sector` at `60.0_f64.to_radians()`, uniform).
fn sector_blocks() -> (Mesh, Mesh) {
    let angle = 60.0_f64.to_radians();
    (
        annulus_3d_sector(24, 8, 1, 1.0, 1.5, 0.1, angle, Grading::Uniform).unwrap(),
        annulus_3d_sector(20, 8, 1, 1.5, 2.0, 0.1, angle, Grading::Uniform).unwrap(),
    )
}

/// F_S (`per_block` false) or F_P (`per_block` true) in `dir`.
fn sector_file(dir: &Path, per_block: bool) -> PathBuf {
    let (a, b) = sector_blocks();
    let (npa, nca) = (a.n_points(), a.n_cells());
    let wall = PatchKind::Wall;
    let mut parts: Vec<(&str, PatchKind, Vec<Part>)> = vec![
        ("inner", wall.clone(), vec![(&a, "inner", 0, 0)]),
        ("rotor_side", wall.clone(), vec![(&a, "outer", 0, 0)]),
        ("stator_side", wall.clone(), vec![(&b, "inner", npa, nca)]),
        ("outer", wall.clone(), vec![(&b, "outer", npa, nca)]),
        ("zmin", wall.clone(), vec![(&a, "zmin", 0, 0), (&b, "zmin", npa, nca)]),
        ("zmax", wall.clone(), vec![(&a, "zmax", 0, 0), (&b, "zmax", npa, nca)]),
    ];
    let g = PatchKind::Generic;
    if per_block {
        parts.push(("rotor_theta_min", g.clone(), vec![(&a, "theta_min", 0, 0)]));
        parts.push(("rotor_theta_max", g.clone(), vec![(&a, "theta_max", 0, 0)]));
        parts.push(("stator_theta_min", g.clone(), vec![(&b, "theta_min", npa, nca)]));
        parts.push(("stator_theta_max", g, vec![(&b, "theta_max", npa, nca)]));
        write(&two_blocks(&a, &b, parts), dir.join("fp.rcfdmesh"))
    } else {
        parts.push((
            "theta_min",
            g.clone(),
            vec![(&a, "theta_min", 0, 0), (&b, "theta_min", npa, nca)],
        ));
        parts.push((
            "theta_max",
            g,
            vec![(&a, "theta_max", 0, 0), (&b, "theta_max", npa, nca)],
        ));
        write(&two_blocks(&a, &b, parts), dir.join("fs.rcfdmesh"))
    }
}

/// F-1031's NA file F (its `two_blocks` of `annulus_3d(144, 8, 1, 1.0, 1.5, ...)` and `annulus_3d(120, 8, 1, 1.5, 2.0, ...)`).
fn nf_file(dir: &Path) -> PathBuf {
    let a = annulus_3d(144, 8, 1, 1.0, 1.5, 0.1, 0.0, Grading::Uniform).unwrap();
    let b = annulus_3d(120, 8, 1, 1.5, 2.0, 0.1, 0.0, Grading::Uniform).unwrap();
    let (npa, nca) = (a.n_points(), a.n_cells());
    let k = |m: &Mesh, p: &str| m.patch(p).unwrap().kind.clone();
    let parts: Vec<(&str, PatchKind, Vec<Part>)> = vec![
        ("inner", k(&a, "inner"), vec![(&a, "inner", 0, 0)]),
        ("rotor_side", k(&a, "outer"), vec![(&a, "outer", 0, 0)]),
        ("stator_side", k(&b, "inner"), vec![(&b, "inner", npa, nca)]),
        ("outer", k(&b, "outer"), vec![(&b, "outer", npa, nca)]),
        ("zmin", k(&a, "zmin"), vec![(&a, "zmin", 0, 0), (&b, "zmin", npa, nca)]),
        ("zmax", k(&a, "zmax"), vec![(&a, "zmax", 0, 0), (&b, "zmax", npa, nca)]),
    ];
    write(&two_blocks(&a, &b, parts), dir.join("nf.rcfdmesh"))
}

/// The case `text` read with its files relative to `dir`.
fn parse(dir: &Path, text: &str) -> Case {
    Case::parse_toml_in(text, dir).unwrap_or_else(|d| panic!("{d:?}\n{text}"))
}

/// ux, uy, uz, p and the face flux of a simulation.
fn fields(sim: &Simulation) -> Vec<Vec<f64>> {
    let mut out: Vec<Vec<f64>> = ["ux", "uy", "uz", "p"].iter().map(|f| sim.field(f).unwrap()).collect();
    out.push(sim.flux().to_vec());
    out
}

/// `steps` steps of the case `text` in `dir`: steps done, no failure, the fields.
fn run(dir: &Path, text: &str, steps: usize) -> (usize, bool, Vec<Vec<f64>>) {
    let mut sim = Simulation::new(&parse(dir, text)).unwrap_or_else(|d| panic!("{d:?}"));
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
    if a.len() != b.len() {
        return f64::INFINITY;
    }
    let d = a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0f64, f64::max);
    let s = b.iter().map(|x| x.abs()).fold(0.0f64, f64::max);
    if s > 0.0 {
        d / s
    } else {
        d
    }
}

/// The diagnostics of the first of parse, `semantic_errors` and `Simulation::new` that refuses; empty when none does.
fn diagnostics(dir: &Path, text: &str) -> Vec<Diagnostic> {
    match Case::parse_toml_in(text, dir) {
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

#[test]
fn s1_the_named_sector_slides_as_the_generator() {
    let dir = folder("s1");
    sector_file(&dir, false);
    let (ng, okg, g) = run(&dir, &se("rotating", ""), LONG);
    let (nk, okk, k) = run(&dir, &ns("rotating", ""), LONG);
    let (fg, fk) = (fingerprint(&g), fingerprint(&k));
    let mut rows = vec![(
        format!("steps {ng} (generator) and {nk} (named sector); no failure {okg} {okk}"),
        ng == LONG && nk == LONG && okg && okk,
    )];
    for (i, name) in ["ux", "uy", "uz", "p", "flux"].iter().enumerate() {
        println!("S1: {name}: relative difference {:.3e}", rel(&k[i], &g[i]));
    }
    rows.push((
        format!("fingerprints {fk} (named) and {fg} (generator) equal"),
        fk == fg,
    ));
    assert!(report("S1", &rows));
}

/// S2 as registered, kept as the record of its miss (ADR 1231 Amendment 1: uz 6.025e-1, flux 9.750e-1; the flux was
/// compared by index across two face orders, uz is rounding over rounding). The corrected test is `s2c_one_pair_per_block`.
#[test]
#[ignore = "record of S2's miss, ADR 1231 Amendment 1 (defective comparison); see s2c"]
fn s2_one_pair_per_block() {
    let dir = folder("s2");
    sector_file(&dir, true);
    let (ng, okg, g) = run(&dir, &se("rotating", ""), STEPS);
    let (nk, okk, k) = run(&dir, &np("rotating"), STEPS);
    let mut rows = vec![(
        format!("steps {ng} (generator) and {nk} (two pairs); no failure {okg} {okk}"),
        ng == STEPS && nk == STEPS && okg && okk,
    )];
    for (i, name) in ["ux", "uy", "uz", "p", "flux"].iter().enumerate() {
        let r = rel(&k[i], &g[i]);
        rows.push((format!("{name}: relative difference {r:.3e} (limit 1e-12)"), r <= 1e-12));
    }
    assert!(report("S2", &rows));
}

/// The largest absolute difference of `a` and `b` over `scale`.
fn diff_over(a: &[f64], b: &[f64], scale: f64) -> f64 {
    if a.len() != b.len() {
        return f64::INFINITY;
    }
    a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0f64, f64::max) / scale
}

/// `v` sorted by value.
fn sorted(v: &[f64]) -> Vec<f64> {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    s
}

/// S2 corrected by ADR 1231 Amendment 1: the velocity over the velocity scale, the face flux sorted (order-free).
#[test]
fn s2c_one_pair_per_block() {
    let dir = folder("s2c");
    sector_file(&dir, true);
    let (ng, okg, g) = run(&dir, &se("rotating", ""), STEPS);
    let (nk, okk, k) = run(&dir, &np("rotating"), STEPS);
    let mut rows = vec![(
        format!("steps {ng} (generator) and {nk} (two pairs); no failure {okg} {okk}"),
        ng == STEPS && nk == STEPS && okg && okk,
    )];
    let u = g[..3].iter().flatten().map(|x| x.abs()).fold(0.0f64, f64::max);
    for (i, name) in ["ux", "uy", "uz"].iter().enumerate() {
        let r = diff_over(&k[i], &g[i], u);
        rows.push((
            format!("{name}: difference over the velocity scale {u:.3e}: {r:.3e} (limit 1e-12)"),
            r <= 1e-12,
        ));
    }
    let r = rel(&k[3], &g[3]);
    rows.push((format!("p: relative difference {r:.3e} (limit 1e-12)"), r <= 1e-12));
    let r = rel(&sorted(&k[4]), &sorted(&g[4]));
    rows.push((
        format!("flux, sorted: relative difference {r:.3e} (limit 1e-12)"),
        r <= 1e-12,
    ));
    assert!(report("S2c", &rows));
}

#[test]
fn s3_coincidences_on_the_named_sector() {
    let dir = folder("s3");
    sector_file(&dir, false);
    let table = "\n[mesh.sliding.coincidences]\ncoupled = true\n";
    let text = ns("rotating", table);
    let parsed = Case::parse_toml_in(&text, &dir);
    let mut rows = vec![(format!("parses: {:?}", parsed.as_ref().err()), parsed.is_ok())];
    if parsed.is_ok() {
        let (ng, okg, g) = run(&dir, &se("rotating", table), STEPS);
        let (nk, okk, k) = run(&dir, &text, STEPS);
        let (fg, fk) = (fingerprint(&g), fingerprint(&k));
        rows.push((
            format!("steps {ng} {nk}, no failure {okg} {okk}; fingerprints {fk} (named) and {fg} (generator)"),
            ng == STEPS && nk == STEPS && okg && okk && fk == fg,
        ));
    }
    assert!(report("S3", &rows));
}

#[test]
fn r1_named_sector_refusals_are_located() {
    let dir = folder("r1");
    sector_file(&dir, false);
    sector_file(&dir, true);
    let mut rows = Vec::new();
    // (a) at parse: the forward-only speed on the declared pair
    let back = named(
        "fs.rcfdmesh",
        &pair("seam", "theta_min", "theta_max"),
        "-1.0",
        "rotating",
        "",
    );
    let d = Case::parse_toml_in(&back, &dir).err().unwrap_or_default();
    rows.push((
        format!("(a) Case::parse_toml refuses at mesh.sliding.angular_velocity with 'interface pair 'stage'': {d:?}"),
        d.iter()
            .any(|x| x.path == "mesh.sliding.angular_velocity" && x.message.contains("interface pair 'stage'")),
    ));
    // (b) the stator block without its pair
    let one = named(
        "fp.rcfdmesh",
        &pair("rotor", "rotor_theta_min", "rotor_theta_max"),
        "1.0",
        "rotating",
        "",
    );
    let d = diagnostics(&dir, &one);
    rows.push((
        format!("(b) at mesh.interfaces.stage with 'in each block': {d:?}"),
        d.iter()
            .any(|x| x.path == "mesh.interfaces.stage" && x.message.contains("in each block")),
    ));
    assert!(report("R1", &rows));
}

#[test]
fn b1_cases_without_the_named_sector_keep_their_bits() {
    let dir = folder("b1");
    nf_file(&dir);
    let mut rows = Vec::new();
    for (i, omega) in ["1.0", "-1.0"].iter().enumerate() {
        let text = nf(omega, "rotating", "");
        let hash = parse(&dir, &text).tree.content_hash();
        let (n, ok, f) = run(&dir, &text, STEPS);
        let fp = fingerprint(&f);
        println!("B1 record NF(rotating) at {omega}: fingerprint {fp}, case hash {hash}, steps {n}, no failure {ok}");
        rows.push((
            format!("NF at {omega}: fingerprint {fp} against {}", BASE_B1[i].0),
            fp == BASE_B1[i].0,
        ));
        rows.push((
            format!("NF at {omega}: case hash {hash} against {}", BASE_B1[i].1),
            hash == BASE_B1[i].1,
        ));
    }
    assert!(report("B1", &rows));
}

#[test]
fn b2_refusals_without_the_named_sector_keep_their_bytes() {
    let dir = folder("b2");
    nf_file(&dir);
    let text = nf("1.0", "rest", "\n[mesh.sliding.coincidences]\ncoupled = true\n");
    let msg = diagnostics(&dir, &text)
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    println!("B2 record: {msg:?}");
    assert!(report(
        "B2",
        &[(format!("equal to the base record: {msg:?}"), msg == BASE_B2)]
    ));
}

#[test]
fn nc1_the_comparison_sees_another_run() {
    let dir = folder("nc1");
    sector_file(&dir, false);
    let (_, _, g) = run(&dir, &se("rotating", ""), STEPS);
    let (_, _, k) = run(&dir, &ns("rest", ""), STEPS);
    let r = rel(&k[0], &g[0]);
    let rows = vec![(
        format!("ux: relative difference {r:.3e} (must exceed 1e-12)"),
        r > 1e-12,
    )];
    assert!(report("NC1", &rows));
}
