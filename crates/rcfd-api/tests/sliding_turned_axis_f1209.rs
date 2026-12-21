//! ADR 1262, F-1209: `[mesh.sliding] interface = <name>` about an axis other than +z. F-1031's NA file turned by 30 degrees
//! about x and shifted slides as the generator case turned alike (S1, S2, NC1), and the rotor rules of ADR 1083 measure the
//! radius of the entry's rotor zone about the entry's axis (A1, A2) while the generators' rule output keeps its bytes (B1).
//! S0 records, without a limit, the same comparison under NA's own solver keys, whose symmetry planes depend on the frame
//! (ADR 1262 F2). Each test prints its numbers and `met` or `MISSED` before its assertion. Every case text is a `format!`
//! template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::rotor_rules;
use rcfd_api::sim::Simulation;
use rcfd_api::validate_case::{validate, Input};
use rcfd_core::vec3::{self, Vec3};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{annulus_3d, Grading};
use rcfd_mesh::Mesh;
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Steps of every run: 10 dt = 0.0545 rad, more than the stator pitch 2 pi / 120 = 0.0524 rad.
const STEPS: usize = 10;
/// The shift of the turned file [m].
const SHIFT: Vec3 = [0.7, -0.4, 1.1];
/// S1's limit (the tolerance table, "Same discrete problem by two routes").
const LIMIT: f64 = 1e-8;

/// The base record of B1 (ADR 1262 Record 1): the RP diagnostics of GA, GS and GP.
const BASE_B1: [&str; 3] = [
    r#"[{"check":"rotor","code":"RP103","line":15,"message":"mesh.sliding: the angular velocity is read as rad/s and gives a tip speed above 102 m/s (tip Mach number 0.3 in air); read as rpm it gives a tip speed of 5 to 102 m/s (radius 1.5000 m: 150.0000 m/s read as rad/s, 15.7080 m/s read as rpm)","path":"mesh.sliding.angular_velocity","region":null,"severity":"warning","suggestion":"write the rate with its unit, e.g. \"3000 rpm\", or check the value in rad/s"},{"check":"rotor","code":"RP105","line":46,"message":"mesh.sliding: the rotor turns more than 5 degrees per time step (Ellis et al. 2023, arXiv:2305.03840, section II-C.1) (31.2500 degrees per step)","path":"solver.dt","region":null,"severity":"warning","suggestion":"lower solver.dt so that the rotor turns at most 5 degrees per step"}]"#,
    r#"[{"check":"rotor","code":"RP103","line":16,"message":"mesh.sliding: the angular velocity is read as rad/s and gives a tip speed above 102 m/s (tip Mach number 0.3 in air); read as rpm it gives a tip speed of 5 to 102 m/s (radius 1.5000 m: 150.0000 m/s read as rad/s, 15.7080 m/s read as rpm)","path":"mesh.sliding.angular_velocity","region":null,"severity":"warning","suggestion":"write the rate with its unit, e.g. \"3000 rpm\", or check the value in rad/s"},{"check":"rotor","code":"RP105","line":46,"message":"mesh.sliding: the rotor turns more than 5 degrees per time step (Ellis et al. 2023, arXiv:2305.03840, section II-C.1) (28.6479 degrees per step)","path":"solver.dt","region":null,"severity":"warning","suggestion":"lower solver.dt so that the rotor turns at most 5 degrees per step"}]"#,
    r#"[]"#,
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
    let d = std::env::temp_dir().join(format!("rcfd_f1209_{}_{tag}", std::process::id()));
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
/// (a's outer), `stator_side` (b's inner), `outer` (b's outer), `zmin` and `zmax` (a's faces then b's), zone `zone`.
fn two_blocks(a: &Mesh, b: &Mesh, zone: &str) -> Mesh {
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
    out.add_cell_zone(zone, (0..nca).collect()).unwrap();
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

/// (sin, cos) of the turn of 30 degrees about x.
fn sc() -> (f64, f64) {
    30f64.to_radians().sin_cos()
}

/// `R v`.
fn turn(v: Vec3) -> Vec3 {
    let (s, c) = sc();
    [v[0], c * v[1] - s * v[2], s * v[1] + c * v[2]]
}

/// `R^T v`.
fn back(v: Vec3) -> Vec3 {
    let (s, c) = sc();
    [v[0], c * v[1] + s * v[2], -s * v[1] + c * v[2]]
}

/// NA's own solver keys (`sliding_named_interface_f1031.rs`).
const OWN: &str = "algorithm = \"piso\"\n";

/// The solver keys of S1, under which a step does not depend on the frame (ADR 1262 F2).
const FRAME_FREE: &str =
    "algorithm = \"pimple\"\nn_outer = 20\nalpha_u = 1.0\nalpha_p = 1.0\ncomponent_diagonal = \"corrected\"\n";

/// NA of ADR 0637 after its mesh tables, the initial velocity expressions `init` and the solver keys `keys`.
fn rest(init: &str, keys: &str) -> String {
    format!(
        "\n[physics]\nnu = 0.01\n\n[initial]\n{init}\n[boundaries.inner]\nvelocity = \"fixed\"\n\n[boundaries.outer]\nvelocity = \"fixed\"\n\n[boundaries.zmin]\nvelocity = \"symmetry\"\n\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\n[solver]\n{keys}convection = \"central\"\nnon_orthogonal_correctors = 6\nmomentum_rel_tol = 1e-13\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\nmomentum_max_iter = 5000\npressure_max_iter = 5000\ndt = 0.00545415391248228\nend_time = 1.0\n"
    )
}

/// The generator case at `omega`.
fn generator(omega: &str, keys: &str) -> String {
    let init = "velocity_expression_x = \"0.5 [1/s] * x\"\nvelocity_expression_y = \"-0.5 [1/s] * y\"\n";
    format!(
        "{}\n[mesh.sliding]\nangular_velocity = {omega}\nrotor_walls = \"rotating\"\n{}",
        g_mesh(),
        rest(init, keys)
    )
}

/// The turned file case: `interface = "stage"` with the entry's origin and axis turned alike, the initial velocity
/// `R U(R^T (x - s))` of NA's strain field.
fn turned(file: &Path, zone: &str, omega: &str, walls: &str, keys: &str) -> String {
    let (s, c) = sc();
    let a = turn([0.0, 0.0, 1.0]);
    // Y = c (y - s_y) + s (z - s_z); U = (0.5 X, -0.5 Y, 0), so R U = (0.5 X, -0.5 c Y, -0.5 s Y)
    let y = format!(
        "({c:?} * (y - ({:?}) * 1 [m]) + {s:?} * (z - ({:?}) * 1 [m]))",
        SHIFT[1], SHIFT[2]
    );
    let init = format!(
        "velocity_expression_x = \"0.5 [1/s] * (x - ({:?}) * 1 [m])\"\nvelocity_expression_y = \"-0.5 [1/s] * {c:?} * {y}\"\nvelocity_expression_z = \"-0.5 [1/s] * {s:?} * {y}\"\n",
        SHIFT[0]
    );
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{}\"\n\n[mesh.sliding]\nangular_velocity = {omega}\nrotor_walls = \"{walls}\"\ninterface = \"stage\"\n\n[mesh.interfaces.stage]\nrotor_zone = \"{zone}\"\nrotor_patch = \"rotor_side\"\nstator_patch = \"stator_side\"\norigin = {SHIFT:?}\naxis = {a:?}\n{}",
        file.to_string_lossy().replace('\\', "/"),
        rest(&init, keys)
    )
}

/// F-1031's file F with its points moved by `X -> R X + s`, the rotor's cells in the zone `zone`, in `dir`.
fn turned_file(dir: &Path, zone: &str) -> PathBuf {
    let mv = |m: Mesh| {
        let pts = m.points().iter().map(|&p| vec3::add(turn(p), SHIFT)).collect();
        rcfd_mesh::motion::moved_mesh(&m, pts).unwrap()
    };
    let a = mv(annulus_3d(144, 8, 1, 1.0, 1.5, 0.1, 0.0, Grading::Uniform).unwrap());
    let b = mv(annulus_3d(120, 8, 1, 1.5, 2.0, 0.1, 0.0, Grading::Uniform).unwrap());
    write(&two_blocks(&a, &b, zone), dir.join(format!("{zone}.rcfdmesh")))
}

/// STEPS steps of the case `text`: steps done, no failure, the simulation.
fn run(text: &str) -> (usize, bool, Simulation) {
    let case = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:?}\n{text}"));
    let mut sim = Simulation::new(&case).unwrap_or_else(|d| panic!("{d:?}"));
    let n = sim.run(STEPS);
    if let Some(f) = sim.failure() {
        println!("failure: {f}");
    }
    let ok = sim.failure().is_none();
    (n, ok, sim)
}

/// The largest difference over the largest value of `b`.
fn rel(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() {
        return f64::INFINITY;
    }
    let d = a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0f64, f64::max);
    d / b.iter().map(|x| x.abs()).fold(f64::MIN_POSITIVE, f64::max)
}

/// `max_c |R^T u_t(c) - u_g(c)| / max_c |u_g(c)|`.
fn velocity(t: &Simulation, g: &Simulation) -> f64 {
    let (a, b) = (&t.velocity().values, &g.velocity().values);
    if a.len() != b.len() {
        return f64::INFINITY;
    }
    let d = a
        .iter()
        .zip(b)
        .map(|(x, y)| vec3::norm(vec3::sub(back(*x), *y)))
        .fold(0.0f64, f64::max);
    d / b.iter().map(|x| vec3::norm(*x)).fold(f64::MIN_POSITIVE, f64::max)
}

#[test]
fn s1_s2_the_turned_pair_slides_as_the_generator() {
    let dir = folder("s1");
    let f = turned_file(&dir, "rotor");
    let (ng, okg, g) = run(&generator("1.0", FRAME_FREE));
    let (nt, okt, t) = run(&turned(&f, "rotor", "1.0", "rotating", FRAME_FREE));
    let (mg, mt) = (&g.geom.mesh, &t.geom.mesh);
    let same = mg.owner() == mt.owner()
        && mg.neighbour() == mt.neighbour()
        && g.sliding_interface_faces() == t.sliding_interface_faces();
    let mut rows = vec![
        (
            format!("S1 steps {ng} (generator) and {nt} (turned); no failure {okg} {okt}"),
            ng == STEPS && nt == STEPS && okg && okt,
        ),
        (
            format!(
                "S1 owners, neighbours and interface faces equal {same} ({} faces, {} interface faces)",
                mg.n_faces(),
                g.sliding_interface_faces().map_or(0, <[usize]>::len)
            ),
            same,
        ),
    ];
    for (name, d) in [
        ("velocity", velocity(&t, &g)),
        ("pressure", rel(&t.pressure().values, &g.pressure().values)),
        ("face flux", rel(t.flux(), g.flux())),
    ] {
        rows.push((format!("S1 {name}: difference {d:.3e} (limit {LIMIT:e})"), d <= LIMIT));
    }
    let vol = mt
        .cell_volumes()
        .iter()
        .zip(mg.cell_volumes())
        .map(|(a, b)| (a - b).abs() / b)
        .fold(0.0f64, f64::max);
    let centre = mt
        .cell_centres()
        .iter()
        .zip(mg.cell_centres())
        .map(|(a, b)| vec3::norm(vec3::sub(back(vec3::sub(*a, SHIFT)), *b)))
        .fold(0.0f64, f64::max);
    rows.push((format!("S2 cell volume: {vol:.3e} (limit 1e-12)"), vol <= 1e-12));
    rows.push((format!("S2 cell centre: {centre:.3e} m (limit 1e-12)"), centre <= 1e-12));
    assert!(report("S", &rows));
}

#[test]
fn nc1_the_comparison_sees_another_run() {
    let dir = folder("nc1");
    let f = turned_file(&dir, "rotor");
    let (_, _, g) = run(&generator("1.0", FRAME_FREE));
    let rows: Vec<(String, bool)> = [("1.0", "rest"), ("-1.0", "rotating")]
        .iter()
        .map(|(omega, walls)| {
            let (_, _, t) = run(&turned(&f, "rotor", omega, walls, FRAME_FREE));
            let d = velocity(&t, &g);
            (
                format!("angular_velocity {omega}, rotor_walls {walls}: velocity {d:.3e} (must exceed {LIMIT:e})"),
                d > LIMIT,
            )
        })
        .collect();
    assert!(report("NC1", &rows));
}

/// Record S0 of ADR 1262 (no limit): the comparison of S1 under NA's own solver keys, sliding and at rest.
#[test]
fn s0_record_of_the_default_keys() {
    let dir = folder("s0");
    let f = turned_file(&dir, "rotor");
    for omega in ["1.0", "0.0"] {
        let (ng, okg, g) = run(&generator(omega, OWN));
        let (nt, okt, t) = run(&turned(&f, "rotor", omega, "rotating", OWN));
        println!(
            "S0 angular_velocity {omega}: steps {ng} {nt}, no failure {okg} {okt}, velocity {:.3e}, pressure {:.3e}",
            velocity(&t, &g),
            rel(&t.pressure().values, &g.pressure().values)
        );
    }
}

/// The RP diagnostics of `validate_case` on the case `text` in `dir`.
fn rules(dir: &Path, text: &str) -> Vec<Value> {
    let input = Input {
        text,
        is_json: false,
        solid: false,
        base_dir: dir,
        root: dir,
        confine: &|_, _| Ok(()),
    };
    let r = validate(&input);
    for d in r.diagnostics.iter().filter(|d| d["severity"] == "error") {
        println!("error: {d}");
    }
    r.diagnostics
        .into_iter()
        .filter(|d| d["code"].as_str().is_some_and(|c| c.starts_with("RP")))
        .collect()
}

#[test]
fn a1_a2_the_rules_measure_about_the_pair_axis() {
    let dir = folder("a");
    let f = turned_file(&dir, "wheel");
    let text = turned(&f, "wheel", "100.0", "rotating", FRAME_FREE);
    let case = Case::parse_toml_in(&text, &dir).unwrap_or_else(|d| panic!("{d:?}"));
    let mesh = rcfd_api::sim::build_mesh(&case).unwrap_or_else(|d| panic!("{d:?}"));
    let input = Input {
        text: &text,
        is_json: false,
        solid: false,
        base_dir: &dir,
        root: &dir,
        confine: &|_, _| Ok(()),
    };
    let facts = rotor_rules::facts(&input, &case.tree.to_json(), Some(&mesh));
    let r = facts["rotors"]["mesh.sliding"]["radius"].as_f64().unwrap_or(f64::NAN);
    let e = (r - 1.5).abs() / 1.5;
    let fires = |omega: &str| {
        let d = rules(&dir, &turned(&f, "wheel", omega, "rotating", FRAME_FREE));
        println!("A2 record at {omega} rad/s: {d:?}");
        d.iter()
            .filter(|d| d["code"] == "RP103" && d["path"] == "mesh.sliding.angular_velocity")
            .map(|d| d["message"].as_str().unwrap_or("").to_string())
            .collect::<Vec<_>>()
    };
    let (hi, lo) = (fires("100.0"), fires("60.0"));
    let rows = vec![
        (format!("A1 radius {r} m, relative {e:.3e} (limit 1e-9)"), e <= 1e-9),
        (
            format!("A2 at 100 rad/s: {hi:?}"),
            hi.len() == 1 && hi[0].contains("radius 1.5000 m"),
        ),
        (format!("A2 at 60 rad/s: {} RP103", lo.len()), lo.is_empty()),
    ];
    assert!(report("A", &rows));
}

#[test]
fn b1_the_generators_keep_their_rule_output() {
    let dir = folder("b1");
    let cases = [("GA", generator("100.0", OWN)), ("GS", se("100.0")), ("GP", pl())];
    let mut rows = Vec::new();
    for (i, (name, text)) in cases.iter().enumerate() {
        let got = Value::Array(rules(&dir, text)).to_string();
        println!("B1 record {name}: {got}");
        rows.push((format!("{name}: equal to the base record"), got == BASE_B1[i]));
    }
    assert!(report("B1", &rows));
}
