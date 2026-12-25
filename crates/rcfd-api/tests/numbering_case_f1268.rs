//! ADR 1353, F-1268: `Simulation::set_independent_of_numbering` on runs from a case file. Rows K1 (a file and the same mesh with
//! its nodes and the first corners of its hexahedra in a random order give the same steady, transient, smoothed and strongly
//! coupled run), its control K2 with the corrected row K2b of amendment 3, K3 and K5 (the call reaches the layered step and the
//! smoothing, K5 by amendment 4), K6 (K1 for a hinged body that turns, amendment 5), K7 and K8 (a hinged
//! body with its control and a compressible case, amendment 7) and K4 (the coupled solver refuses it).
//! Each limit was registered before its row was written. The library rows are in `numbering_paths_f1268.rs` of rcfd-fv. The
//! case texts are assembled, so `rules_w19c` E2 does not evaluate them.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use std::f64::consts::PI;
use std::fmt::Write;

const SAME: f64 = 1e-12;
const APART: f64 = 1e-9;
const STEPS: usize = 10;
const N: [usize; 3] = [8, 6, 5];

fn met(what: &str, ok: bool, value: f64, limit: f64) -> bool {
    let said = if ok { "met" } else { "MISSED" };
    println!("{what}: {value:.3e} (limit {limit:.0e}) {said}");
    ok
}

/// The largest difference over the largest value of `b`; infinite with a NaN.
fn off(a: &[Vec3], b: &[Vec3]) -> f64 {
    assert_eq!(a.len(), b.len(), "not the same number of values");
    let (mut d, mut top) = (0.0f64, 0.0f64);
    for (x, y) in a.iter().zip(b) {
        let e = vec3::norm(vec3::sub(*x, *y));
        d = if e.is_nan() { f64::INFINITY } else { d.max(e) };
        top = top.max(vec3::norm(*y));
    }
    assert!(top > 0.0, "a field without values");
    d / top
}

/// A linear congruential generator, numbers in 0 to 1.
struct Random(u64);

impl Random {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() * n as f64) as usize
    }
}

/// The tilted box B of ADR 1353 as a Gmsh 2.2 file; with a seed its nodes in a random order and every element written from a
/// random corner, and with `upside_down` a random half of the hexahedra from their upper face.
fn gmsh(seed: Option<u64>, upside_down: bool) -> String {
    let [nx, ny, nz] = N;
    let id = |i: usize, j: usize, k: usize| i + (nx + 1) * (j + (ny + 1) * k);
    let count = (nx + 1) * (ny + 1) * (nz + 1);
    let mut r = seed.map(Random);
    let mut to: Vec<usize> = (0..count).collect();
    if let Some(r) = &mut r {
        for i in (1..count).rev() {
            to.swap(i, r.below(i + 1));
        }
    }
    let mut points = vec![vec3::ZERO; count];
    for k in 0..=nz {
        for j in 0..=ny {
            for i in 0..=nx {
                let (x, y) = (2.0 * i as f64 / nx as f64, j as f64 / ny as f64);
                let (z, s) = (0.8 * k as f64 / nz as f64, k as f64 / nz as f64);
                let tilted = [x + 0.3 * (PI * x / 2.0).sin() * s, y + 0.1 * (PI * y).sin() * s, z];
                points[to[id(i, j, k)]] = tilted;
            }
        }
    }
    let mut elements: Vec<(usize, usize, Vec<usize>)> = Vec::new();
    // each element from its first quad (and the one above it), started at a corner
    let mut add = |kind: usize, tag: usize, quads: &[[usize; 4]]| {
        let first = r.as_mut().map_or(0, |r| r.below(4));
        let turn = upside_down && quads.len() == 2 && r.as_mut().is_some_and(|r| r.below(2) == 1);
        let mut nodes: Vec<usize> = quads
            .iter()
            .flat_map(|q| (0..4).map(move |c| q[(first + c) % 4]))
            .collect();
        if turn {
            nodes.reverse();
        }
        elements.push((kind, tag, nodes.iter().map(|n| to[*n] + 1).collect()));
    };
    for j in 0..ny {
        for k in 0..nz {
            for (tag, i) in [(1, 0), (2, nx)] {
                add(
                    3,
                    tag,
                    &[[id(i, j, k), id(i, j + 1, k), id(i, j + 1, k + 1), id(i, j, k + 1)]],
                );
            }
        }
    }
    for i in 0..nx {
        for k in 0..nz {
            for (tag, j) in [(3, 0), (4, ny)] {
                add(
                    3,
                    tag,
                    &[[id(i, j, k), id(i + 1, j, k), id(i + 1, j, k + 1), id(i, j, k + 1)]],
                );
            }
        }
    }
    let level = |i: usize, j: usize, k: usize| [id(i, j, k), id(i + 1, j, k), id(i + 1, j + 1, k), id(i, j + 1, k)];
    for i in 0..nx {
        for j in 0..ny {
            for (tag, k) in [(5, 0), (6, nz)] {
                add(3, tag, &[level(i, j, k)]);
            }
        }
    }
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                add(5, 7, &[level(i, j, k), level(i, j, k + 1)]);
            }
        }
    }
    let mut s = "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n7\n".to_string();
    for (i, n) in ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"].iter().enumerate() {
        writeln!(s, "2 {} \"{n}\"", i + 1).unwrap();
    }
    writeln!(s, "3 7 \"fluid\"\n$EndPhysicalNames\n$Nodes\n{count}").unwrap();
    for (i, x) in points.iter().enumerate() {
        writeln!(s, "{} {:?} {:?} {:?}", i + 1, x[0], x[1], x[2]).unwrap();
    }
    write!(s, "$EndNodes\n$Elements\n{}\n", elements.len()).unwrap();
    for (i, (kind, tag, nodes)) in elements.iter().enumerate() {
        let n: Vec<String> = nodes.iter().map(usize::to_string).collect();
        writeln!(s, "{} {kind} 2 {tag} {tag} {}", i + 1, n.join(" ")).unwrap();
    }
    s + "$EndElements\n"
}

fn simulation(text: &str) -> Simulation {
    let c = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

/// The solver's keys: `algorithm` and `convection` and the tight linear solves of ADR 1353.
fn solver(algorithm: &str, convection: &str, dt: f64) -> String {
    let transient = format!("dt = {dt:?}\nend_time = 10.0\n");
    let relaxed = "alpha_u = 0.7\nalpha_p = 0.3\nmax_iterations = 1000\n";
    [
        format!(
            "\n[solver]\nalgorithm = \"{algorithm}\"\nconvection = \"{convection}\"\nnon_orthogonal_correctors = 2\n"
        ),
        "momentum_rel_tol = 1e-13\nmomentum_max_iter = 5000\n".into(),
        "pressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\npressure_max_iter = 5000\n".into(),
        if algorithm == "simple" {
            relaxed.into()
        } else {
            transient
        },
    ]
    .concat()
}

/// B on the mesh file `path`: a shear inflow, an outflow, a wall and three symmetry planes; `more` are the tables of the
/// solver and the motion.
fn case(path: &str, more: &str) -> String {
    let kind = |name: &str, more: &str| format!("\n[boundaries.{name}]\n{more}\n");
    [
        format!("[mesh]\nsource = \"file\"\nfile = \"{path}\"\n\n[physics]\nnu = 0.1\nrho = 1.0\n"),
        "\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n".into(),
        kind(
            "xmin",
            "velocity = \"fixed\"\nvelocity_expression_x = \"1 [m/s] + 0.5 [1/s] * y * cos(pi * z / 0.8 [m])\"",
        ),
        kind(
            "xmax",
            "velocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0",
        ),
        kind("ymin", "velocity = \"fixed\""),
        kind("ymax", "velocity = \"symmetry\""),
        kind("zmin", "velocity = \"symmetry\""),
        kind("zmax", "velocity = \"symmetry\""),
        more.into(),
    ]
    .concat()
}

/// Velocity and pressure after the steps, with the call or without it.
fn run(text: &str, independent: bool) -> [Vec<Vec3>; 2] {
    let mut s = simulation(text);
    if independent {
        s.set_independent_of_numbering(true).unwrap();
    }
    for _ in 0..STEPS {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
    let p = s.pressure().values.iter().map(|p| [*p, 0.0, 0.0]).collect();
    [s.velocity().values.clone(), p]
}

const SMOOTHED: &str = "\n[dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nmoving_patches = [\"ymin\"]\n";
const TURNING: &str = "rotation_angle_expression = \"0.1 * sin(4 [1/s] * t)\"\nrotation_origin = [1.0, 0.0, 0.0]\n";

/// The two files of K, B as it is and renumbered, for as long as `run` takes; `name` tells the tests' folders apart.
fn with_files(name: &str, run: impl FnOnce(&str, &str)) {
    with_files_of(name, false, run);
}

/// [`with_files`], the second file with a half of its hexahedra upside down if so asked.
fn with_files_of(name: &str, upside_down: bool, run: impl FnOnce(&str, &str)) {
    let dir = std::env::temp_dir().join(format!("rcfd_f1268_{name}_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = |name: &str, seed: Option<u64>| {
        let path = dir.join(name);
        std::fs::write(&path, gmsh(seed, upside_down)).unwrap();
        path.to_string_lossy().replace('\\', "/")
    };
    run(&file("first.msh", None), &file("other.msh", Some(1)));
    let _ = std::fs::remove_dir_all(&dir);
}

/// The four runs of K: their name and the tables of the solver and the motion.
fn kinds() -> [(&'static str, String); 4] {
    let piso = solver("piso", "central", 0.02);
    let body = [
        "motion = \"six_dof\"\n\n[dynamic_mesh.six_dof]\nmass = 1000.0\ninertia = [1000.0, 1000.0, 1000.0]\n",
        "position = [1.0, 0.0, 0.0]\nrotation = \"hinge\"\npivot = [1.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\n",
        "angular_velocity = [0.0, 0.0, 0.4]\n\n[dynamic_mesh.six_dof.coupling]\nscheme = \"strong\"\n",
        "tolerance = 1e-8\nforce_scale = 1.0\nmoment_scale = 1.0\nmax_iterations = 20\n",
    ]
    .concat();
    [
        ("steady", solver("simple", "linear_upwind", 0.02)),
        ("transient", piso.clone()),
        ("smoothed", format!("{piso}{SMOOTHED}{TURNING}")),
        ("hinged body", format!("{piso}{SMOOTHED}{body}")),
    ]
}

/// K2: without the call the two files give different velocities.
fn apart_without_the_call(id: &str, what: &str, more: &str, [first, other]: [&str; 2]) -> bool {
    let of = |path: &str| run(&case(path, more), false);
    let d = off(&of(other)[0], &of(first)[0]);
    met(&format!("{id} {what}: without the call"), d >= APART, d, APART)
}

#[test]
fn k1_k2_a_renumbered_file_gives_the_same_run() {
    with_files("k1", |first, other| {
        let mut ok = true;
        for (what, more) in &kinds() {
            let of = |path: &str| run(&case(path, more), true);
            let (a, b) = (of(other), of(first));
            for (field, (a, b)) in ["velocity", "pressure"].iter().zip(a.iter().zip(&b)) {
                let d = off(a, b);
                ok &= met(&format!("K1 {what}: {field}"), d <= SAME, d, SAME);
            }
            // the hinged body: K2b and the known miss below
            if *what != "hinged body" {
                ok &= apart_without_the_call("K2", what, more, [first, other]);
            }
        }
        assert!(ok);
    });
}

/// Without the call the coupling does not converge on either file, so its runs go on at the cap (ADR 1353, amendment 3).
#[test]
fn k2b_the_hinged_body_without_the_call() {
    with_files("k2b", |first, other| {
        let [.., (what, more)] = kinds();
        let more = more + "at_cap = \"continue\"\n";
        assert!(apart_without_the_call("K2b", what, &more, [first, other]));
    });
}

#[test]
#[ignore = "known miss of ADR 1353 K2: without the call the strong coupling stops in step 2, no difference to measure"]
fn k2_the_hinged_body_known_miss() {
    with_files("k2", |first, other| {
        let [.., (what, more)] = kinds();
        assert!(apart_without_the_call("K2", what, &more, [first, other]));
    });
}

#[test]
fn k3_the_call_reaches_the_layered_step() {
    let side = |name: &str| format!("\n[boundaries.{name}]\nvelocity = \"symmetry\"\n");
    let text = [
        "[mesh]\ngenerator = \"box_3d\"\nnx = 7\nny = 4\nnz = 3\nlx = 1.0\nly = 0.7\nlz = 0.9\n".to_string(),
        "\n[mesh.box_3d]\nsection = \"triangles\"\n\n[physics]\nnu = 0.1\nrho = 1.0\n\n[initial]\n".into(),
        "velocity_expression_y = \"0.5 [m/s] * sin(pi * y / 0.7 [m]) * cos(pi * z / 0.9 [m])\"\n".into(),
        "velocity_expression_z = \"-0.4 [m/s] * cos(pi * y / 0.7 [m]) * sin(pi * z / 0.9 [m])\"\n".into(),
        "\n[boundaries.xmin]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n".into(),
        "\n[boundaries.xmax]\nvelocity = \"fixed\"\n".into(),
        ["ymin", "ymax", "zmin", "zmax"].map(side).concat(),
        solver("piso", "central", 0.01),
        "\n[dynamic_mesh]\nenabled = true\ndeformation = \"layering\"\nmoving_patches = [\"xmax\"]\n".into(),
        "displacement_expression_x = \"-1 [m/s] * t\"\n".into(),
    ]
    .concat();
    let d = off(&run(&text, true)[0], &run(&text, false)[0]);
    assert!(met(
        "K3 the layered run with and without the call",
        d >= APART,
        d,
        APART
    ));
}

/// The points follow from the prescribed motion and the smoothing alone (ADR 1353, amendment 4).
#[test]
fn k5_the_call_reaches_the_smoothing() {
    with_files("k5", |first, _| {
        let text = case(first, &kinds()[2].1);
        let points = |independent: bool| {
            let mut s = simulation(&text);
            if independent {
                s.set_independent_of_numbering(true).unwrap();
            }
            for _ in 0..STEPS {
                s.step();
                assert!(s.failure().is_none(), "{:?}", s.failure());
            }
            s.geom.mesh.points().to_vec()
        };
        let d = off(&points(true), &points(false));
        assert!(met(
            "K5 the smoothed points with and without the call",
            d >= APART,
            d,
            APART
        ));
    });
}

/// The tables of the hinged body with a torsion spring in place of its initial speed.
fn turning_body() -> String {
    let [.., (_, more)] = kinds();
    let speed = "angular_velocity = [0.0, 0.0, 0.4]\n";
    assert!(more.contains(speed));
    more.replace(speed, "torsion_stiffness = 40000.0\ntorsion_rest_angle = 0.1\n")
}

/// The body of K1 hardly moved before F-1278 (ADR 1330), since a hinge dropped the initial angular velocity; here a torsion
/// spring turns it (ADR 1353, amendment 5).
#[test]
fn k6_a_hinged_body_that_turns() {
    with_files("k6", |first, other| {
        let more = turning_body();
        let of = |path: &str| {
            let mut s = simulation(&case(path, &more));
            s.set_independent_of_numbering(true).unwrap();
            let start = s.geom.mesh.points().to_vec();
            for _ in 0..STEPS {
                s.step();
                assert!(s.failure().is_none(), "{:?}", s.failure());
            }
            let p: Vec<Vec3> = s.pressure().values.iter().map(|p| [*p, 0.0, 0.0]).collect();
            (s.velocity().values.clone(), p, off(s.geom.mesh.points(), &start))
        };
        let (a, b) = (of(other), of(first));
        let (u, p) = (off(&a.0, &b.0), off(&a.1, &b.1));
        let mut ok = met("K6 the turning body: velocity", u <= SAME, u, SAME);
        ok &= met("K6 the turning body: pressure", p <= SAME, p, SAME);
        ok &= met("K6 the turning body: motion of the points", b.2 >= 1e-2, b.2, 1e-2);
        assert!(ok);
    });
}

/// K7: the tables of the turning body whose coupling converges without the call too (ADR 1353, amendment 7).
fn converging_body() -> String {
    let more = turning_body();
    assert!(more.contains("tolerance = 1e-8\n"));
    more.replace("tolerance = 1e-8\n", "tolerance = 1e-4\n")
}

/// K8: B as a box of gas between slip walls, its wall `ymin` turning and the points between smoothed.
fn gas(path: &str) -> String {
    [
        format!(
            "[mesh]\nsource = \"file\"\nfile = \"{path}\"\n\n[solver]\nalgorithm = \"compressible\"\nend_time = 10.0\n"
        ),
        "\n[compressible]\nflux = \"hllc\"\nreconstruction = \"tvd_van_leer\"\nrk_order = 3\ncfl = 0.4\ngamma = 1.4\n"
            .into(),
        "gas_constant = 1.0\n\n[compressible.initial.left]\ndensity = 1.0\npressure = 1.0\n".into(),
        "velocity = [0.3, 0.0, 0.0]\n".into(),
        ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"]
            .map(|name| format!("\n[boundaries.{name}]\ncompressible_bc = \"slip\"\n"))
            .concat(),
        SMOOTHED.into(),
        TURNING.into(),
    ]
    .concat()
}

#[test]
fn k7_a_hinged_body_that_converges_without_the_call() {
    with_files_of("k7", true, |first, other| {
        let more = converging_body();
        // a coupling that does not converge stops the run, which `run` does not let pass
        let of = |path: &str, on: bool| run(&case(path, &more), on);
        let d = off(&of(other, false)[0], &of(first, false)[0]);
        let mut ok = met("K7b without the call: velocity", d >= APART, d, APART);
        for (field, (a, b)) in ["velocity", "pressure"]
            .iter()
            .zip(of(other, true).iter().zip(&of(first, true)))
        {
            let d = off(a, b);
            ok &= met(&format!("K7c with the call: {field}"), d <= SAME, d, SAME);
        }
        assert!(ok);
    });
}

#[test]
fn k8_a_compressible_case() {
    with_files_of("k8", true, |first, other| {
        let of = |path: &str, on: bool| {
            let mut s = simulation(&gas(path));
            s.set_independent_of_numbering(on).unwrap();
            for _ in 0..STEPS {
                s.step();
                assert!(s.failure().is_none(), "{:?}", s.failure());
            }
            let scalar = |name: &str| -> Vec<Vec3> { s.field(name).unwrap().iter().map(|x| [*x, 0.0, 0.0]).collect() };
            [s.velocity().values.clone(), scalar("p"), scalar("rho")]
        };
        let d = off(&of(other, false)[0], &of(first, false)[0]);
        let mut ok = met("K8b without the call: velocity", d >= APART, d, APART);
        for (field, (a, b)) in ["velocity", "pressure", "density"]
            .iter()
            .zip(of(other, true).iter().zip(&of(first, true)))
        {
            let d = off(a, b);
            ok &= met(&format!("K8a with the call: {field}"), d <= SAME, d, SAME);
        }
        assert!(ok);
    });
}

#[test]
fn k4_the_coupled_solver_refuses_the_call() {
    let text = [
        "[mesh]\ngenerator = \"cavity_2d\"\nnx = 10\nny = 10\n\n[physics]\nnu = 0.01\n",
        "\n[boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n",
        "\n[boundaries.walls]\nvelocity = \"fixed\"\n\n[solver]\nalgorithm = \"coupled\"\nmax_iterations = 60\n",
    ]
    .concat();
    let (mut a, mut b) = (simulation(&text), simulation(&text));
    let e = a.set_independent_of_numbering(true).unwrap_err();
    assert!(e.contains("the coupled solver"), "{e}");
    for _ in 0..3 {
        a.step();
        b.step();
    }
    let bits = |s: &Simulation| {
        let values = s.velocity().values.iter().flatten().chain(&s.pressure().values);
        values.map(|x| x.to_bits()).collect::<Vec<u64>>()
    };
    assert_eq!(bits(&a), bits(&b));
}
