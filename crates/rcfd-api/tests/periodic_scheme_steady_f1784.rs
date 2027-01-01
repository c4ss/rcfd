//! F-1784, ADR 1840: `solver.periodic_scheme = "internal"` in `simple` and `simplec`. S1 a row of blocks across a laminar stream, S2 a
//! block in a 90 degree sector, each with the periodic sides at two places; S6 the default. The bricks are bent, so no side is
//! orthogonal. Every case text is a `format!` template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use std::f64::consts::{FRAC_PI_2, TAU};
use std::fmt::Write;
use std::path::{Path, PathBuf};

const NX: usize = 14;
const NY: usize = 8;

/// The block that is left out, in the numbering of the pattern.
fn solid(i: usize, j: usize) -> bool {
    (4..6).contains(&i) && (2..4).contains(&(j % NY))
}

fn place(ring: bool, [x, y, z]: [f64; 3]) -> [f64; 3] {
    let wave = (TAU * y).sin();
    if ring {
        let t = FRAC_PI_2 * (y + 0.03 * wave + 0.1 * x);
        let r = 1.0 + 0.8 * z + 0.05 * z * (1.0 - z) * wave;
        [r * t.cos(), r * t.sin(), 4.0 * x + 0.1 * wave]
    } else {
        [
            3.5 * x + 0.06 * wave,
            2.0 * (y + 0.05 * wave + 0.04 * (TAU * x).sin()),
            0.25 * z,
        ]
    }
}

/// Gmsh 2.2, the periodic sides `first` cells further on. Also the brick `(i, j, k)` of the pattern for every cell, in file order.
fn mesh(ring: bool, first: usize) -> (String, Vec<[usize; 3]>) {
    let nz = if ring { 4 } else { 1 };
    let id = |i: usize, j: usize, k: usize| 1 + i + (NX + 1) * (j + (NY + 1) * k);
    let mut out = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n8\n");
    for (i, n) in ["inlet", "outlet", "ymin", "ymax", "low", "high", "body"]
        .iter()
        .enumerate()
    {
        writeln!(out, "2 {} \"{n}\"", i + 1).unwrap();
    }
    out += "3 8 \"fluid\"\n$EndPhysicalNames\n$Nodes\n";
    writeln!(out, "{}", (NX + 1) * (NY + 1) * (nz + 1)).unwrap();
    for k in 0..=nz {
        for j in 0..=NY {
            for i in 0..=NX {
                let part = |i: usize, n: usize| i as f64 / n as f64;
                let p = place(ring, [part(i, NX), part(j + first, NY), part(k, nz)]);
                writeln!(out, "{} {:?} {:?} {:?}", id(i, j, k), p[0], p[1], p[2]).unwrap();
            }
        }
    }
    let (mut quads, mut bricks, mut places) = (Vec::new(), Vec::new(), Vec::new());
    for k in 0..nz {
        for j in 0..NY {
            for i in 0..NX {
                let at = j + first;
                if solid(i, at) {
                    continue;
                }
                let p = |a: usize, b: usize, c: usize| id(i + a, j + b, k + c);
                // the face, whether the block is behind it, whether the mesh ends there, and its patch
                let faces = [
                    (
                        [p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0)],
                        i > 0 && solid(i - 1, at),
                        i == 0,
                    ),
                    (
                        [p(1, 0, 0), p(1, 1, 0), p(1, 1, 1), p(1, 0, 1)],
                        solid(i + 1, at),
                        i + 1 == NX,
                    ),
                    (
                        [p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)],
                        solid(i, at + NY - 1),
                        j == 0,
                    ),
                    (
                        [p(0, 1, 0), p(0, 1, 1), p(1, 1, 1), p(1, 1, 0)],
                        solid(i, at + 1),
                        j + 1 == NY,
                    ),
                    ([p(0, 0, 0), p(0, 1, 0), p(1, 1, 0), p(1, 0, 0)], false, k == 0),
                    ([p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)], false, k + 1 == nz),
                ];
                for (s, (q, block, edge)) in faces.into_iter().enumerate() {
                    if block || edge {
                        let tag = if block { 7 } else { s + 1 };
                        quads.push(format!("3 2 {tag} {tag} {} {} {} {}", q[0], q[1], q[2], q[3]));
                    }
                }
                let b = [
                    (0, 0, 0),
                    (1, 0, 0),
                    (1, 1, 0),
                    (0, 1, 0),
                    (0, 0, 1),
                    (1, 0, 1),
                    (1, 1, 1),
                    (0, 1, 1),
                ]
                .map(|(a, b, c)| p(a, b, c).to_string());
                bricks.push(format!("5 2 8 8 {}", b.join(" ")));
                places.push([i, at % NY, k]);
            }
        }
    }
    writeln!(out, "$EndNodes\n$Elements\n{}", quads.len() + bricks.len()).unwrap();
    for (i, e) in quads.iter().chain(&bricks).enumerate() {
        writeln!(out, "{} {e}", i + 1).unwrap();
    }
    (out + "$EndElements\n", places)
}

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("rcfd-f1784-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn text(ring: bool, algorithm: &str, solver: &str) -> String {
    let (stream, pair, side) = if ring {
        (
            "[0.0, 0.0, 1.0]",
            "type = \"rotational\"\naxis = [0.0, 0.0, 1.0]\norigin = [0.0, 0.0, 0.0]\nangle = 90.0",
            "fixed",
        )
    } else {
        (
            "[1.0, 0.0, 0.0]",
            "type = \"translational\"\noffset = [0.0, 2.0, 0.0]",
            "symmetry",
        )
    };
    let relax = if algorithm == "simple" {
        "alpha_u = 0.7\nalpha_p = 0.3"
    } else {
        "alpha_u = 0.7"
    };
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"m.msh\"\n[mesh.periodic_pairs.y]\na = \"ymin\"\nb = \"ymax\"\n{pair}\n\
         [physics]\nnu = 0.025\n[initial]\nvelocity = {stream}\n[boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = {stream}\n\
         [boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[boundaries.low]\nvelocity = \"{side}\"\n\
         [boundaries.high]\nvelocity = \"{side}\"\n[boundaries.body]\nvelocity = \"fixed\"\n\
         [solver]\nalgorithm = \"{algorithm}\"\nconvection = \"linear_upwind\"\nnon_orthogonal_correctors = 2\n{relax}\n\
         tolerance_u = 1e-12\ntolerance_p = 1e-12\n{solver}\n"
    )
}

fn simulation(dir: &Path, text: &str) -> Simulation {
    let case = Case::parse_toml_in(text, dir).unwrap_or_else(|e| panic!("{e:?}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The velocity of every cell, turned back by the angle of its cell in the ring, with the brick of the pattern.
fn flow(ring: bool, first: usize, algorithm: &str, solver: &str) -> Vec<([usize; 3], [f64; 3])> {
    let (mesh, places) = mesh(ring, first);
    let dir = Folder::new(&format!("{ring}-{first}-{algorithm}-{}", solver.len()));
    std::fs::write(dir.0.join("m.msh"), mesh).unwrap();
    let mut sim = simulation(&dir.0, &text(ring, algorithm, solver));
    sim.run(3000);
    assert!(sim.failure().is_none(), "{:?}", sim.failure());
    let before = sim.velocity().values.clone();
    sim.step();
    let u = &sim.velocity().values;
    let moved = u
        .iter()
        .zip(&before)
        .flat_map(|(a, b)| [0, 1, 2].map(|k| (a[k] - b[k]).abs()));
    assert!(moved.fold(0.0, f64::max) < 1e-11, "the flow still moves");
    // the program may number the cells anew, so a cell is found by its centre
    let centre = |p: &[usize; 3]| {
        let nz = if ring { 4.0 } else { 1.0 };
        let j = (p[1] + NY - first % NY) % NY + first;
        let mid = [
            (p[0] as f64 + 0.5) / NX as f64,
            (j as f64 + 0.5) / NY as f64,
            (p[2] as f64 + 0.5) / nz,
        ];
        place(ring, mid)
    };
    let cells = sim.geom.mesh.cell_centres();
    let mut met = vec![false; cells.len()];
    (places.iter())
        .map(|p| {
            let x = centre(p);
            let d2 = |c: &[f64; 3]| (0..3).map(|k| (c[k] - x[k]).powi(2)).sum::<f64>();
            let c = (0..cells.len())
                .min_by(|&a, &b| d2(&cells[a]).total_cmp(&d2(&cells[b])))
                .unwrap();
            assert!(!std::mem::replace(&mut met[c], true), "a cell met twice");
            let v = u[c];
            // the bricks beyond the first 90 degrees were turned by one pitch
            let turned = ring && (p[1] + NY - first % NY) % NY + first >= NY;
            (*p, if turned { [v[1], -v[0], v[2]] } else { v })
        })
        .collect()
}

/// The largest difference between the flows with the sides at two places, over the largest speed.
fn apart(ring: bool, algorithm: &str, solver: &str) -> f64 {
    let (a, b) = (flow(ring, 0, algorithm, solver), flow(ring, 3, algorithm, solver));
    assert_eq!(a.len(), b.len());
    let (mut far, mut most) = (0.0f64, 0.0f64);
    for (p, u) in &a {
        let (_, v) = b.iter().find(|(q, _)| q == p).unwrap();
        for k in 0..3 {
            far = far.max((u[k] - v[k]).abs());
            most = most.max(u[k].abs());
        }
    }
    far / most
}

fn rows(name: &str, ring: bool, algorithm: &str) {
    for limiter in ["none", "barth_jespersen"] {
        let with = |key: &str| {
            let solver = format!("linear_upwind_limiter = \"{limiter}\"\nperiodic_scheme = \"{key}\"");
            apart(ring, algorithm, &solver)
        };
        let (central, internal) = (with("central"), with("internal"));
        println!("{name} {algorithm}, limiter {limiter}: central {central:.2e}, internal {internal:.2e}");
        assert!(
            internal <= 1e-9,
            "{name} {algorithm}, limiter {limiter}: {internal:.2e}"
        );
        assert!(central > 1e-3, "the sides do not show without the key");
    }
}

#[test]
fn s1_a_row_of_blocks_simple() {
    rows("S1", false, "simple");
}

#[test]
fn s1_a_row_of_blocks_simplec() {
    rows("S1", false, "simplec");
}

#[test]
fn s2_a_sector_simple() {
    rows("S2", true, "simple");
}

#[test]
fn s2_a_sector_simplec() {
    rows("S2", true, "simplec");
}

#[test]
fn s6_the_default_keeps_every_bit() {
    let dir = Folder::new("default");
    std::fs::write(dir.0.join("m.msh"), mesh(false, 3).0).unwrap();
    let run = |solver: &str| {
        let text = text(false, "simplec", solver);
        let mut sim = simulation(&dir.0, &text);
        for _ in 0..20 {
            sim.step();
        }
        let bits: Vec<u64> = (sim.velocity().values.iter())
            .flat_map(|v| v.map(f64::to_bits))
            .collect();
        (bits, Case::parse_toml_in(&text, &dir.0).unwrap().tree.content_hash())
    };
    let (absent, central, internal) = (
        run(""),
        run("periodic_scheme = \"central\""),
        run("periodic_scheme = \"internal\""),
    );
    assert!(absent == central, "the default written out changes the run or its hash");
    assert!(absent.0 != internal.0, "the key does nothing");
}

#[test]
fn the_steady_solvers_refuse_what_the_key_cannot_serve() {
    for (solver, says) in [
        ("periodic_gradient = \"partner_cell\"", "leave that key out"),
        (
            "pressure_interpolation = \"body_force_weighted\"",
            "body_force_weighted",
        ),
    ] {
        let text = text(false, "simplec", &format!("{solver}\nperiodic_scheme = \"internal\""));
        let errors = Case::parse_toml(&text).unwrap_err();
        assert!(
            (errors.iter()).any(|d| d.path == "solver.periodic_scheme" && d.message.contains(says)),
            "{solver}: {errors:?}"
        );
    }
}
