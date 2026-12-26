//! F-1249 (ADR 1573): `solver.symmetry_coupling = "implicit"`. The runs G0 and T0 of ADR 1262 (F-1031's NA case, and its file
//! turned by 30 degrees about x and shifted; `piso` with one outer iteration) agree, sliding and at rest (G, GF), and do not with the
//! default (NG) or another motion (NW). The default and the aligned case keep their bits (D2 to D4); what is refused (L). The
//! set-ups are those of `sliding_turned_axis_f1209.rs`. Every case text is a `format!` template, so `rules_w19c` E2 does not
//! evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{annulus_3d, Grading};
use rcfd_mesh::Mesh;
use std::path::{Path, PathBuf};

/// Steps of every run: 10 dt = 0.0545 rad, more than the stator pitch 2 pi / 120 = 0.0524 rad.
const STEPS: usize = 10;
/// The shift of the turned file [m].
const SHIFT: Vec3 = [0.7, -0.4, 1.1];
/// The acceptance's limit.
const LIMIT: f64 = 1e-8;

/// A fresh folder for one test's files.
fn folder(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1249_{}_{tag}", std::process::id()));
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

/// The key of this item.
const IMPLICIT: &str = "symmetry_coupling = \"implicit\"\n";

/// FNV-1a over the bits of velocity, pressure and face flux.
fn digest(s: &Simulation) -> u64 {
    let v = s
        .velocity()
        .values
        .iter()
        .flatten()
        .chain(&s.pressure().values)
        .chain(s.flux());
    v.flat_map(|x| x.to_bits().to_le_bytes())
        .fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

/// G0 and T0 with `more` solver keys: the differences of velocity, pressure and face flux, and the two runs.
fn pair(file: &Path, omega: &str, more: &str) -> ([f64; 3], Simulation, Simulation) {
    let keys = format!("{OWN}{more}");
    let (ng, okg, g) = run(&generator(omega, &keys));
    let started = std::time::Instant::now();
    let (nt, okt, t) = run(&turned(file, "rotor", omega, "rotating", &keys));
    println!("T0: {:.2} s", started.elapsed().as_secs_f64());
    assert!(ng == STEPS && nt == STEPS && okg && okt, "{ng} {nt} {okg} {okt}");
    let d = [
        velocity(&t, &g),
        rel(&t.pressure().values, &g.pressure().values),
        rel(t.flux(), g.flux()),
    ];
    (d, g, t)
}

#[test]
fn g_the_turned_case_is_the_generator_case() {
    let dir = folder("g");
    let f = turned_file(&dir, "rotor");
    let mut ok = true;
    for omega in ["1.0", "0.0"] {
        let ([u, p, phi], g, _) = pair(&f, omega, IMPLICIT);
        println!(
            "G angular_velocity {omega}: velocity {u:.3e}, pressure {p:.3e}, face flux {phi:.3e} (limit {LIMIT:e})"
        );
        ok &= u <= LIMIT && p <= LIMIT && phi <= LIMIT;
        if omega == "1.0" {
            let t = run(&turned(&f, "rotor", "-1.0", "rotating", &format!("{OWN}{IMPLICIT}"))).2;
            let d = velocity(&t, &g);
            println!("NW angular_velocity -1: velocity {d:.3e} (must exceed {LIMIT:e})");
            ok &= d > LIMIT;
        }
    }
    assert!(ok);
}

#[test]
fn ng_d_the_default_differs_and_keeps_its_bits() {
    let dir = folder("ng");
    let f = turned_file(&dir, "rotor");
    let mut ok = true;
    for omega in ["1.0", "0.0"] {
        let ([u, p, _], g, t) = pair(&f, omega, "");
        println!("NG angular_velocity {omega}: velocity {u:.3e} (at least 1e-4), pressure {p:.3e}");
        println!("D2 record: {:016x} {:016x}", digest(&g), digest(&t));
        let written = pair(&f, omega, "symmetry_coupling = \"lagged\"\n");
        let d3 = digest(&written.1) == digest(&g) && digest(&written.2) == digest(&t);
        let implicit = run(&generator(omega, &format!("{OWN}{IMPLICIT}"))).2;
        let d4 = digest(&implicit) == digest(&g);
        println!("D3 lagged written, equal bits: {d3}; D4 the generator case with implicit, equal bits: {d4}");
        ok &= u >= 1e-4 && d3 && d4;
    }
    let case = |more: &str| Case::parse_toml(&generator("1.0", &format!("{OWN}{more}"))).unwrap();
    let (none, lagged, implicit) = (case(""), case("symmetry_coupling = \"lagged\"\n"), case(IMPLICIT));
    assert_eq!(none.tree.content_hash(), lagged.tree.content_hash());
    assert_ne!(none.tree.content_hash(), implicit.tree.content_hash());
    assert_eq!(none.to_toml(), lagged.to_toml());
    assert!(ok);
}

#[test]
fn l_what_is_refused() {
    let key = "solver.symmetry_coupling";
    let base = format!("[mesh]\ngenerator = \"{}\"\n[solver]\n{IMPLICIT}", "cavity_2d");
    let found = |more: &str| {
        let d = match Case::parse_toml(&format!("{base}{more}")) {
            Ok(c) => c.semantic_errors(),
            Err(d) => d,
        };
        d.into_iter()
            .filter(|d| d.path == key)
            .map(|d| d.message)
            .collect::<Vec<_>>()
    };
    for ok in ["algorithm = \"piso\"\n", "algorithm = \"pimple\"\nn_outer = 3\n"] {
        assert!(found(ok).is_empty(), "{ok}: {:?}", found(ok));
    }
    for (more, name) in [
        ("algorithm = \"simple\"\n", "\"simple\""),
        ("algorithm = \"simplec\"\n", "\"simplec\""),
        ("algorithm = \"coupled\"\n", "\"coupled\""),
        ("algorithm = \"compressible\"\n", "\"compressible\""),
        (
            "algorithm = \"piso\"\ntime_advance = \"fractional_step\"\n",
            "fractional_step",
        ),
        (
            "algorithm = \"piso\"\ncomponent_diagonal = \"averaged\"\n",
            "\"averaged\"",
        ),
        (
            "algorithm = \"piso\"\ncomponent_diagonal = \"per_component\"\n",
            "\"per_component\"",
        ),
        (
            "algorithm = \"piso\"\nperiodic_partner = \"implicit\"\n",
            "periodic_partner",
        ),
        ("algorithm = \"piso\"\n[multiphase]\nenabled = true\n", "VOF"),
        (
            "algorithm = \"piso\"\n[fluid]\ndensity = \"ideal_gas\"\n",
            "variable-density",
        ),
        ("algorithm = \"piso\"\n[mesh.overset]\nn_theta = 32\n", "overset"),
        ("algorithm = \"piso\"\n[mesh.adapt]\n", "adapted"),
        ("algorithm = \"piso\"\n[cosim]\n", "co-simulation"),
        ("algorithm = \"piso\"\n[components.fan]\n", "lumped"),
        (
            "algorithm = \"piso\"\n[solver.consistent_correctors]\nenabled = true\n",
            "consistent_correctors",
        ),
        (
            "algorithm = \"piso\"\n[solver.rhie_chow]\nstep_consistent = true\n",
            "rhie_chow",
        ),
    ] {
        let m = found(more);
        println!("L {name}: {m:?}");
        assert!(m.iter().any(|m| m.contains(name)), "{name}: {m:?}");
    }
}
