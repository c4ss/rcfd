//! ADR 1409, F-1309: the case key `solver.independent_of_numbering`, which makes the call
//! `Simulation::set_independent_of_numbering` (ADR 1353), and the smoothing of a rotor with deforming walls by the same switch.
//! Rows H1 to H3 (hash and text), K1 (the key gives the bits of the call), K2 (it acts), K3 (a renumbered file), A (an adapted
//! mesh), E (the located errors), R, R2 (restart files) and T1 to T3 (a tilted rotor from files of three numberings). Each
//! limit was registered before this file was written. The library rows are in `deforming_rotor_numbering_f1309.rs` of rcfd-fv.
//! The files and cases of the box are those of `numbering_case_f1268.rs`. The case texts are assembled, so `rules_w19c` E2
//! does not evaluate them.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_io::container::Container;
use rcfd_mesh::gen::{annulus_3d, Grading};
use rcfd_mesh::Mesh;
use rcfd_post::remap::RemapMethod;
use serde_json::{json, Value};
use std::f64::consts::PI;
use std::fmt::Write;

const KEY: &str = "solver.independent_of_numbering";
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

const SMOOTHED: &str = "\n[dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nmoving_patches = [\"ymin\"]\n";
const TURNING: &str = "rotation_angle_expression = \"0.1 * sin(4 [1/s] * t)\"\nrotation_origin = [1.0, 0.0, 0.0]\n";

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

/// The layered case K3 of ADR 1353.
fn layered() -> String {
    let side = |name: &str| format!("\n[boundaries.{name}]\nvelocity = \"symmetry\"\n");
    [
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
    .concat()
}

/// The case with the key.
fn keyed(text: &str) -> String {
    with_key(text, true)
}

fn with_key(text: &str, on: bool) -> String {
    assert_eq!(text.matches("[solver]\n").count(), 1);
    text.replace("[solver]\n", &format!("[solver]\nindependent_of_numbering = {on}\n"))
}

/// The piso case whose hinged body turns and whose coupling converges with and without the switch (K7 of ADR 1353).
fn body() -> String {
    [
        solver("piso", "central", 0.02),
        SMOOTHED.into(),
        "motion = \"six_dof\"\n\n[dynamic_mesh.six_dof]\nmass = 1000.0\ninertia = [1000.0, 1000.0, 1000.0]\n".into(),
        "position = [1.0, 0.0, 0.0]\nrotation = \"hinge\"\npivot = [1.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\n".into(),
        "torsion_stiffness = 40000.0\ntorsion_rest_angle = 0.1\n\n[dynamic_mesh.six_dof.coupling]\n".into(),
        "scheme = \"strong\"\ntolerance = 1e-4\nforce_scale = 1.0\nmoment_scale = 1.0\nmax_iterations = 20\n".into(),
    ]
    .concat()
}

/// The set-ups of the box, on the file `path` where they read one.
fn boxes(path: &str) -> [(&'static str, String); 6] {
    let piso = solver("piso", "central", 0.02);
    [
        ("steady", case(path, &solver("simple", "linear_upwind", 0.02))),
        ("piso", case(path, &piso)),
        ("smoothed", case(path, &format!("{piso}{SMOOTHED}{TURNING}"))),
        ("hinged body", case(path, &body())),
        ("compressible", gas(path)),
        ("layered", layered()),
    ]
}

/// A folder with the files `write` puts into it, for as long as `run` takes.
fn with_dir<T>(name: &str, run: impl FnOnce(&dyn Fn(&str, String) -> String) -> T) -> T {
    let dir = std::env::temp_dir().join(format!("rcfd_f1309_{name}_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = run(&|name, text| {
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_string_lossy().replace('\\', "/")
    });
    let _ = std::fs::remove_dir_all(&dir);
    out
}

/// Velocity, pressure, the cell centres and the points, and the density of a gas, after `steps`.
fn fields(mut s: Simulation, steps: usize) -> Vec<(&'static str, Vec<Vec3>)> {
    for _ in 0..steps {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
    let scalar = |v: &[f64]| v.iter().map(|x| [*x, 0.0, 0.0]).collect::<Vec<Vec3>>();
    let mesh = &s.geom.mesh;
    let mut out = vec![
        ("velocity", s.velocity().values.clone()),
        ("pressure", scalar(&s.field("p").unwrap())),
        ("cell centres", mesh.cell_centres().to_vec()),
        ("points", mesh.points().to_vec()),
    ];
    out.extend(s.field("rho").ok().map(|rho| ("density", scalar(&rho))));
    out
}

fn differing(a: &[(&str, Vec<Vec3>)], b: &[(&str, Vec<Vec3>)]) -> usize {
    assert_eq!(a.len(), b.len());
    let one = |(a, b): (&Vec<Vec3>, &Vec<Vec3>)| {
        assert_eq!(a.len(), b.len());
        let values = a.iter().flatten().zip(b.iter().flatten());
        values.filter(|(x, y)| x.to_bits() != y.to_bits()).count()
    };
    a.iter().zip(b).map(|(a, b)| one((&a.1, &b.1))).sum()
}

// ---------------------------------------------------------------- the tilted rotor

/// The blocks of ADR 1294's pair P3.
fn blocks() -> [Mesh; 2] {
    let block = |n: [usize; 3], a, b| annulus_3d(n[0], n[1], n[2], a, b, 0.4, 0.0, Grading::Uniform).unwrap();
    [block([48, 4, 2], 1.0, 1.5), block([40, 4, 3], 1.5, 2.0)]
}

/// The reference position of the tilted rotor (ADR 1409, TR with amendment 1): the interface and the end planes stay.
fn tilted([x, y, z]: Vec3) -> Vec3 {
    let (r, s) = (x.hypot(y), z / 0.4);
    let angle = y.atan2(x) + 0.15 * (1.5 - r) / 0.5 * s;
    let to = r - 0.08 * s * (PI * (r - 1.0) / 0.5).sin();
    [to * angle.cos(), to * angle.sin(), z]
}

/// The nodes of a hexahedron of [`annulus_3d`] from its lower and its upper face.
fn hexahedron(m: &Mesh, c: usize) -> [[usize; 4]; 2] {
    let p = m.points();
    let inside = |f: &usize| m.owner()[*f] == c || m.neighbour().get(*f) == Some(&c);
    let level = |f: &usize| m.face_points(*f).iter().all(|&i| p[i][2] == p[m.face_points(*f)[0]][2]);
    let mut flat: Vec<&[usize]> = (0..m.n_faces())
        .filter(inside)
        .filter(level)
        .map(|f| m.face_points(f))
        .collect();
    flat.sort_by(|a, b| p[a[0]][2].total_cmp(&p[b[0]][2]));
    let mut low: [usize; 4] = flat[0].try_into().unwrap();
    let turn = |i: usize| vec3::cross(p[low[i]], p[low[(i + 1) % 4]])[2];
    if (0..4).map(turn).sum::<f64>() < 0.0 {
        low.reverse();
    }
    let above = |i: usize| {
        let x = p[i];
        *flat[1].iter().find(|&&j| p[j][0] == x[0] && p[j][1] == x[1]).unwrap()
    };
    [low, low.map(above)]
}

/// The tilted rotor and its stator as a Gmsh 2.2 file; with a seed its nodes in a random order, every element from a random
/// corner and a random half of the hexahedra from their upper face.
fn stage(seed: Option<u64>) -> String {
    let blocks = blocks();
    let count = blocks[0].n_points() + blocks[1].n_points();
    let mut r = seed.map(Random);
    let mut to: Vec<usize> = (0..count).collect();
    if let Some(r) = &mut r {
        for i in (1..count).rev() {
            to.swap(i, r.below(i + 1));
        }
    }
    let mut points = vec![vec3::ZERO; count];
    for (i, x) in blocks[0].points().iter().enumerate() {
        points[to[i]] = tilted(*x);
    }
    for (i, x) in blocks[1].points().iter().enumerate() {
        points[to[blocks[0].n_points() + i]] = *x;
    }
    let mut elements: Vec<(usize, usize, Vec<usize>)> = Vec::new();
    for (k, b) in blocks.iter().enumerate() {
        let base = k * blocks[0].n_points();
        let mut add = |kind: usize, tag: usize, quads: &[[usize; 4]]| {
            let first = r.as_mut().map_or(0, |r| r.below(4));
            let turn = quads.len() == 2 && r.as_mut().is_some_and(|r| r.below(2) == 1);
            let mut nodes: Vec<usize> = quads
                .iter()
                .flat_map(|q| (0..4).map(move |c| q[(first + c) % 4]))
                .collect();
            if turn {
                nodes.reverse();
            }
            elements.push((kind, tag, nodes.iter().map(|n| to[base + n] + 1).collect()));
        };
        for (patch, tag) in [("inner", 1 + 2 * k), ("outer", 2 + 2 * k), ("zmin", 5), ("zmax", 6)] {
            for f in b.patch(patch).unwrap().faces() {
                add(3, tag, &[b.face_points(f).try_into().unwrap()]);
            }
        }
        for c in 0..b.n_cells() {
            add(5, 100 + k, &hexahedron(b, c));
        }
    }
    let mut s = "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n8\n".to_string();
    let tags = ["inner", "rotor_side", "stator_side", "outer", "zmin", "zmax"];
    for (i, n) in tags.iter().enumerate() {
        writeln!(s, "2 {} \"{n}\"", i + 1).unwrap();
    }
    writeln!(
        s,
        "3 100 \"rotor\"\n3 101 \"stator\"\n$EndPhysicalNames\n$Nodes\n{count}"
    )
    .unwrap();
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

/// TC (`wave` is `sin`) and TC0 (`cos`: displaced at the start) of ADR 1409 on the file `path`.
fn rotor(path: &str, wave: &str) -> String {
    let s = format!("{wave}(4 [1/s] * t)");
    let a = format!("0.1 [m] * {s} * (1 + 0.5 * cos(3 * atan2(y, x)))");
    let w = format!("0.03 [m] * {s} * sin(pi * z / 0.4 [m]) * cos(atan2(y, x))");
    [
        format!("[mesh]\nsource = \"file\"\nfile = \"{path}\"\n\n[mesh.sliding]\nangular_velocity = 1.0\n"),
        "rotor_walls = \"rotating\"\ninterface = \"stage\"\n\n[mesh.interfaces.stage]\nrotor_zone = \"rotor\"\n".into(),
        "rotor_patch = \"rotor_side\"\nstator_patch = \"stator_side\"\norigin = [0.0, 0.0, 0.0]\n".into(),
        "axis = [0.0, 0.0, 1.0]\n\n[dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\n".into(),
        "moving_patches = [\"inner\"]\n\n[dynamic_mesh.smoothing]\ntolerance = 1e-14\n".into(),
        format!("\n[dynamic_mesh.wall_displacement]\nx = \"{a} * (x / hypot(x, y))\"\n"),
        format!("y = \"{a} * (y / hypot(x, y))\"\nz = \"{w}\"\n"),
        "\n[physics]\nnu = 0.1\n\n[initial]\nvelocity_expression_x = \"0.5 [1/s] * x\"\n".into(),
        "velocity_expression_y = \"-0.5 [1/s] * y\"\n\n[boundaries.inner]\nvelocity = \"fixed\"\n".into(),
        "\n[boundaries.outer]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n".into(),
        "\n[boundaries.zmin]\nvelocity = \"symmetry\"\n\n[boundaries.zmax]\nvelocity = \"symmetry\"\n".into(),
        "\n[solver]\nalgorithm = \"piso\"\nconvection = \"central\"\nnon_orthogonal_correctors = 6\n".into(),
        "momentum_rel_tol = 1e-13\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\n".into(),
        "momentum_max_iter = 5000\npressure_max_iter = 5000\ndt = 0.02\nend_time = 10.0\n".into(),
    ]
    .concat()
}

const TURNS: usize = 25;

// ---------------------------------------------------------------- the rows

/// B0: printed, to be compared with a build of the base on the same machine; the bits depend on its sines.
#[test]
#[ignore = "prints hashes for a comparison of two builds on one machine"]
fn b0_print_the_bits_without_the_key() {
    let hash = |bytes: &[u8]| {
        bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h: u64, b| {
            (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
        })
    };
    // the files are named relative to a fixed place, so that hash and text do not hold the name of a folder
    let dir = std::path::PathBuf::from("target").join("f1309_b0");
    std::fs::create_dir_all(&dir).unwrap();
    let path = |name: &str| format!("target/f1309_b0/{name}");
    std::fs::write(path("first.msh"), gmsh(None, false)).unwrap();
    std::fs::write(path("stage.msh"), stage(None)).unwrap();
    let mut all: Vec<(&str, String, usize)> = Vec::new();
    all.extend(boxes(&path("first.msh")).map(|(what, text)| (what, text, STEPS)));
    all.push(("TC", rotor(&path("stage.msh"), "sin"), TURNS));
    all.push(("TC0", rotor(&path("stage.msh"), "cos"), TURNS));
    for (what, text, steps) in all {
        let c = Case::parse_toml(&text).unwrap();
        let of = fields(simulation(&text), steps);
        let bytes: Vec<u8> = of
            .iter()
            .flat_map(|(_, v)| v.iter().flatten())
            .flat_map(|x| x.to_bits().to_le_bytes())
            .collect();
        let (h, t) = (c.tree.content_hash(), hash(c.to_toml().as_bytes()));
        println!("B0 {what}: case {h:016x}, text {t:016x}, fields {:016x}", hash(&bytes));
        let mut s = simulation(&text);
        if ["steady", "piso"].contains(&what) {
            s.step();
            s.save_restart(&dir.join("r.rcfd")).unwrap();
            let file = std::fs::read(dir.join("r.rcfd")).unwrap();
            println!("B0 {what}: restart file {:016x}", hash(&file));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------- the rows with the key

/// H3: the content hash that a build of ccc79032e, which does not know the key, gives the piso case of B0.
const BASE_HASH: u64 = 0x79a2203079f5dba6;

#[test]
fn h_hash_and_text() {
    let text = case("target/f1309_b0/first.msh", &solver("piso", "central", 0.02));
    let of = |t: &str| Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}"));
    let (none, off, on) = (of(&text), of(&with_key(&text, false)), of(&keyed(&text)));
    assert_eq!(none.tree.content_hash(), off.tree.content_hash(), "H1");
    // that build had the averaged component diagonal as the default (ADR 1386)
    let averaged = of(&text.replace("[solver]\n", "[solver]\ncomponent_diagonal = \"averaged\"\n"));
    assert_eq!(averaged.tree.content_hash(), BASE_HASH, "H3");
    assert_eq!(none.to_toml(), off.to_toml(), "H1");
    assert_eq!(none.to_json_string(), off.to_json_string(), "H1");
    assert_ne!(none.tree.content_hash(), on.tree.content_hash(), "H2");
    let read = of(&on.to_toml());
    assert_eq!(read.tree.content_hash(), on.tree.content_hash(), "H2");
    assert_eq!(read.tree.get(KEY).unwrap(), json!(true), "H2");
}

#[test]
fn k1_k2_the_key_is_the_call() {
    with_dir("k1", |write| {
        let mut all: Vec<(&str, String, usize)> = Vec::new();
        all.extend(boxes(&write("first.msh", gmsh(None, false))).map(|(what, text)| (what, text, STEPS)));
        all.push(("TC", rotor(&write("stage.msh", stage(None)), "sin"), TURNS));
        let mut ok = true;
        for (what, text, steps) in all {
            let mut called = simulation(&text);
            called.set_independent_of_numbering(true).unwrap();
            let key = fields(simulation(&keyed(&text)), steps);
            let same = differing(&key, &fields(called, steps));
            let acts = differing(&key, &fields(simulation(&text), steps));
            println!("K1 {what}: {same} values differ from the call; K2: {acts} from the case without the key");
            ok &= same == 0 && acts > 0;
        }
        assert!(ok);
    });
}

/// The velocity, pressure and cell centres of `other` against `first`, each at most [`SAME`].
fn same(what: &str, other: &[(&str, Vec<Vec3>)], first: &[(&str, Vec<Vec3>)]) -> bool {
    let rows = other.iter().zip(first).filter(|(a, _)| a.0 != "points");
    rows.fold(true, |ok, (a, b)| {
        let d = off(&a.1, &b.1);
        met(&format!("{what}: {}", a.0), d <= SAME, d, SAME) && ok
    })
}

#[test]
fn k3_a_renumbered_file_gives_the_same_run() {
    with_dir("k3", |write| {
        let (first, other) = (
            write("first.msh", gmsh(None, true)),
            write("other.msh", gmsh(Some(1), true)),
        );
        let text = |path: &str| case(path, &solver("piso", "central", 0.02));
        let of = |text: String| fields(simulation(&text), STEPS);
        let mut ok = same("K3", &of(keyed(&text(&other))), &of(keyed(&text(&first))));
        let d = off(&of(text(&other))[0].1, &of(text(&first))[0].1);
        ok &= met("K3 without the key: velocity", d >= APART, d, APART);
        assert!(ok);
    });
}

const ADAPTED: &str = "[mesh]\ngenerator = \"cavity_2d\"\nnx = 8\nny = 8\n\n[mesh.adapt]\n\n[physics]\nnu = 0.01\n\n\
    [boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\n[boundaries.walls]\n\
    velocity = \"fixed\"\n\n[solver]\nalgorithm = \"simplec\"\nnon_orthogonal_correctors = 1\n\
    simplec_non_orthogonal_compensation = true\n";

#[test]
fn a_an_adapted_mesh_keeps_the_switch() {
    let mut refused = simulation(ADAPTED);
    let e = refused.set_independent_of_numbering(true).unwrap_err();
    assert!(e.contains(KEY) && e.contains("mesh.adapt"), "{e}");
    for (text, on) in [(keyed(ADAPTED), true), (ADAPTED.to_string(), false)] {
        let mut s = simulation(&text);
        let before = s.geom.n_cells();
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
        assert!(s.geom.n_cells() > before, "the mesh was not adapted");
        assert_eq!(s.simple_solver().unwrap().settings.rounded_symmetry, on);
        assert_eq!(s.independent_of_numbering(), on);
    }
}

fn errors(text: &str) -> Vec<Diagnostic> {
    Case::parse_toml(text).err().unwrap_or_default()
}

#[test]
fn e_the_solvers_without_the_switch_are_located_errors() {
    let walls = |names: &[&str]| -> String {
        let one = |n: &&str| format!("\n[boundaries.{n}]\nvelocity = \"fixed\"\n");
        names.iter().map(one).collect()
    };
    let sides = ["xmin", "xmax", "ymin", "ymax"];
    let square = "[mesh]\ngenerator = \"box_2d\"\nnx = 40\nny = 40\nlx = 4.0\nly = 4.0\n";
    let piso = "\n[solver]\nalgorithm = \"piso\"\ndt = 0.001\nend_time = 1.0\n";
    let cases = [
        (
            "overset",
            [
                square,
                "\n[mesh.overset]\nn_theta = 48\nn_r = 14\nr_in = 0.25\nr_out = 0.6\nhole_radius = 0.4\n",
                "centre = [2.0, 2.0, 0.0]\n\n[physics]\nnu = 0.01\n",
                &walls(&["xmin", "ymin", "ymax", "c_cylinder"]),
                "\n[boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n",
                "\n[boundaries.c_farfield]\nvelocity = \"zero_gradient\"\n",
                piso,
            ]
            .concat(),
        ),
        (
            "the coupled solver",
            [
                "[mesh]\ngenerator = \"cavity_2d\"\nnx = 10\nny = 10\n\n[physics]\nnu = 0.01\n",
                &walls(&["lid", "walls"]),
                "\n[solver]\nalgorithm = \"coupled\"\nmax_iterations = 60\n",
            ]
            .concat(),
        ),
        (
            "the VOF solver",
            [
                square,
                "\n[multiphase]\nenabled = true\ndensity_1 = 1000.0\ndensity_2 = 1.0\nviscosity_1 = 1e-3\n",
                "viscosity_2 = 1.8e-5\n\n[multiphase.initial]\nshape = \"half_space\"\nnormal = [0.0, 1.0, 0.0]\n",
                "point = [0.0, 0.5, 0.0]\n",
                &walls(&sides),
                piso,
            ]
            .concat(),
        ),
        (
            "the variable-density solver",
            [
                square,
                "\n[fluid]\ndensity = \"ideal_gas\"\ngas_constant = 287.0\n\n[energy]\nenabled = true\n",
                "\n[initial]\ntemperature = 300.0\npressure = 100000.0\n",
                &walls(&sides).replace("velocity = \"fixed\"", "velocity = \"symmetry\""),
                "\n[solver]\nalgorithm = \"simplec\"\n",
            ]
            .concat(),
        ),
        (
            "a co-simulation participant",
            [
                "[mesh]\ngenerator = \"box_3d\"\nnx = 4\nny = 3\nnz = 3\n\n[physics]\nnu = 0.01\n",
                "\n[cosim]\npatch = \"xmin\"\n",
                &walls(&["xmin", "ymin", "ymax", "zmin", "zmax"]),
                "\n[boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n",
                piso,
            ]
            .concat(),
        ),
    ];
    for (what, text) in cases {
        let without = errors(&text);
        assert!(without.is_empty(), "{what} without the key: {without:?}");
        let found: Vec<Diagnostic> = errors(&keyed(&text)).into_iter().filter(|d| d.path == KEY).collect();
        println!("E {what}: {found:?}");
        assert_eq!(found.len(), 1, "{what}");
        assert!(found[0].message.contains(what), "{what}");
    }
}

#[test]
fn r_restart_files_name_the_switch() {
    with_dir("r", |write| {
        let mesh = write("first.msh", gmsh(None, false));
        let meta = |path: &str| -> Value {
            let c = Container::read_file(std::path::Path::new(path)).unwrap();
            serde_json::from_slice(c.get("meta").unwrap()).unwrap()
        };
        const ENTRY: &str = "independent_of_numbering";
        for (what, text) in boxes(&mesh).into_iter().take(2) {
            let texts = [text.clone(), keyed(&text)];
            let written = |mut s: Simulation, name: &str| {
                let path = write(name, String::new());
                for _ in 0..2 {
                    s.step();
                }
                s.save_restart(std::path::Path::new(&path)).unwrap();
                path
            };
            let files = [
                written(simulation(&texts[0]), "off"),
                written(simulation(&texts[1]), "on"),
            ];
            assert_eq!(meta(&files[0]).get(ENTRY), None, "R {what}");
            assert_eq!(meta(&files[1]).get(ENTRY), Some(&json!(true)), "R {what}");
            let mut called = simulation(&text);
            called.set_independent_of_numbering(true).unwrap();
            let path = written(called, "called");
            assert_eq!(meta(&path).get(ENTRY), Some(&json!(true)), "R2 {what}");
            for (i, file) in files.iter().enumerate() {
                for (j, run) in texts.iter().enumerate() {
                    let mut s = simulation(run);
                    let path = std::path::Path::new(file);
                    let rep = s.restart_from(path, RemapMethod::Gradient, None).unwrap();
                    println!("R {what}: file {}, run {}: {}", i == 1, j == 1, rep[ENTRY]);
                    assert_eq!(rep["restart"], "exact");
                    let differs = json!({"file": i == 1, "run": j == 1});
                    assert_eq!(rep[ENTRY], if i == j { Value::Null } else { differs }, "R {what}");
                    s.step();
                    assert_eq!(s.independent_of_numbering(), j == 1, "R {what}");
                }
            }
        }
    });
}

#[test]
fn t_a_tilted_rotor_from_renumbered_files() {
    with_dir("t", |write| {
        let first = write("first.msh", stage(None));
        let others = [1, 2].map(|seed| write(&format!("other{seed}.msh"), stage(Some(seed))));
        let mut ok = true;
        for wave in ["sin", "cos"] {
            let of = |path: &str, on: bool| fields(simulation(&with_key(&rotor(path, wave), on)), TURNS);
            let (with, without) = (of(&first, true), of(&first, false));
            for (i, other) in others.iter().enumerate() {
                let what = format!("{wave}, file {}", i + 1);
                ok &= same(&format!("T1 {what}"), &of(other, true), &with);
                let d = off(&of(other, false)[2].1, &without[2].1);
                ok &= met(
                    &format!("T2 {what}, without the key: cell centres"),
                    d >= APART,
                    d,
                    APART,
                );
            }
        }
        let mut s = simulation(&rotor(&first, "cos"));
        let e = s.set_independent_of_numbering(true).unwrap_err();
        println!("T3: {e}");
        assert!(e.contains(KEY) && !s.independent_of_numbering(), "T3 {e}");
        assert!(ok);
    });
}
