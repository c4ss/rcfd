//! F-1792, ADR 1848: the warning SV330 where a wall function acts on tetrahedra, or on one layer of prisms with tetrahedra behind
//! it, and its silence elsewhere. Every case text is a `format!` template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::rules::{dynamic_setup_diagnostics, RuleDiagnostic};
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::Vec3;
use rcfd_mesh::mesh::{BoundarySpec, Mesh, PatchKind};
use std::path::PathBuf;

/// Squares along x and along z, and layers along y.
const N: usize = 4;

/// The unit cube cut into prisms that stand on `ymin`; above the lowest `prisms` layers each is cut into three tetrahedra.
fn mesh(prisms: usize) -> Mesh {
    let id = |i: usize, k: usize, j: usize| i + (N + 1) * (k + (N + 1) * j);
    let mut points: Vec<Vec3> = Vec::new();
    for j in 0..=N {
        for k in 0..=N {
            for i in 0..=N {
                points.push([i, j, k].map(|q| q as f64 / N as f64));
            }
        }
    }
    let mut cells: Vec<Vec<Vec<usize>>> = Vec::new();
    for q in 0..N.pow(3) {
        let (i, k, j) = (q % N, q / N % N, q / (N * N));
        // the corners of each triangle in rising order, so that neighbours cut their common side alike
        for corner in [[1, 0], [0, 1]] {
            let foot = [(i, k), (i + corner[0], k + corner[1]), (i + 1, k + 1)];
            let [a, b] = [j, j + 1].map(|level| foot.map(|(i, k)| id(i, k, level)));
            if j < prisms {
                let side = |p: usize, q: usize| vec![a[p], a[q], b[q], b[p]];
                cells.push(vec![a.to_vec(), b.to_vec(), side(0, 1), side(1, 2), side(0, 2)]);
            } else {
                for v in [
                    [a[0], a[1], a[2], b[2]],
                    [a[0], a[1], b[1], b[2]],
                    [a[0], b[0], b[1], b[2]],
                ] {
                    let face = |out: usize| (0..4).filter(|&i| i != out).map(|i| v[i]).collect();
                    cells.push((0..4).map(face).collect());
                }
            }
        }
    }
    let sides: Vec<BoundarySpec> = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"]
        .iter()
        .enumerate()
        .map(|(side, name)| {
            let at = (side % 2) as f64;
            let on = |f: &&Vec<usize>| f.iter().all(|&p| points[p][side / 2] == at);
            BoundarySpec {
                name: (*name).into(),
                kind: PatchKind::Wall,
                faces: cells.iter().flatten().filter(on).cloned().collect(),
            }
        })
        .collect();
    Mesh::from_cell_faces(points, &cells, &sides).unwrap()
}

/// The mesh on disk, removed at the end of the test.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, prisms: usize) -> Self {
        let dir = std::env::temp_dir().join(format!("rcfd_f1792_{name}_{}", std::process::id()));
        rcfd_io::openfoam::write_dir(&mesh(prisms), &dir).unwrap();
        Folder(dir)
    }

    /// Flow from `xmin` to `xmax` with the speed 1 over the wall `ymin`; the other sides are symmetry planes.
    fn case(&self, nu: f64, solver: &str, turbulence: &str) -> String {
        let sides: String = ["ymax", "zmin", "zmax"]
            .iter()
            .map(|s| format!("[boundaries.{s}]\nvelocity = \"symmetry\"\n"))
            .collect();
        let level = if turbulence.contains("k_") {
            "turbulence_intensity = 0.05\nturbulence_length = 0.1\n"
        } else {
            ""
        };
        format!(
            "[mesh]\nsource = \"file\"\nfile = {:?}\n[physics]\nnu = {nu:?}\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n\
             [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n{level}\
             [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
             [boundaries.ymin]\nvelocity = \"fixed\"\n{sides}\
             [solver]\nalgorithm = \"simplec\"\nmax_iterations = 10\n{solver}\n[turbulence]\n{turbulence}\n",
            self.0.to_string_lossy()
        )
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn found(text: &str, id: &str) -> Option<RuleDiagnostic> {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let mut all: Vec<_> = dynamic_setup_diagnostics(&sim)
        .into_iter()
        .filter(|d| d.id == id)
        .collect();
    assert!(all.len() < 2, "{id} {} times", all.len());
    all.pop()
}

const SST: &str = "model = \"k_omega_sst\"";
const KEY: &str = "linear_upwind_gradient = \"point_neighbours\"";
/// The tetrahedra at the wall have their centres at 1/16, so y+ is estimated as 62.5.
const NU: f64 = 5e-5;

#[test]
fn t1_t5_tetrahedra_at_the_wall() {
    let f = Folder::new("t1", 0);
    for (key, says) in [("", true), (KEY, false)] {
        let text = f.case(NU, key, SST);
        let d = found(&text, "SV330").expect("SV330").to_json();
        assert_eq!(
            (&d["severity"], &d["path"]),
            (&"warning".into(), &"turbulence.model".into())
        );
        let message = d["message"].as_str().unwrap();
        println!("T1: {message}");
        for part in [
            "the wall ymin are tetrahedra",
            "(y+ about 62)",
            "straight test channel",
            "10 to 28 percent",
            "solver.linear_upwind_gradient = \"point_neighbours\"",
            "from y+ 1",
        ] {
            assert!(message.contains(part), "{part} is not in {message}");
        }
        assert_eq!(message.contains("without that key"), says, "{message}");
        assert_eq!(found(&text, "SV320").is_some(), says);
    }
}

#[test]
fn t2_one_layer_of_prisms() {
    let f = Folder::new("t2", 1);
    for (key, says) in [("", true), (KEY, false)] {
        let d = found(&f.case(NU, key, SST), "SV330").expect("SV330");
        println!("T2: {}", d.message);
        assert!(d
            .message
            .starts_with("one layer of cells lies between the wall ymin and tetrahedra"));
        assert!(d.message.contains("10 to 17 percent") && !d.message.contains("10 to 28"));
        assert_eq!(d.message.contains("without that key"), says, "{}", d.message);
    }
}

#[test]
fn t3_silent_elsewhere() {
    let f = Folder::new("t3", 0);
    for (what, nu, solver, turbulence) in [
        ("laminar", NU, KEY, "model = \"laminar\""),
        ("low_re", NU, KEY, "model = \"k_omega_sst\"\nwall_omega = \"low_re\""),
        (
            "enhanced",
            NU,
            KEY,
            "model = \"k_epsilon\"\nwall_function = \"enhanced\"",
        ),
        (
            "resolved",
            NU,
            KEY,
            "model = \"spalart_allmaras\"\n[turbulence.sa]\nwall_mode = \"resolved\"",
        ),
        ("y+ about 1", 60.0 * NU, KEY, SST),
        ("upwind", NU, "convection = \"upwind\"", SST),
    ] {
        assert!(found(&f.case(nu, solver, turbulence), "SV330").is_none(), "{what}");
    }
    let start = format!("{SST}\nk_initial = 1e-3\nomega_initial = 10.0");
    let still = (f.case(NU, KEY, &start)).replace("velocity = [1.0, 0.0, 0.0]", "velocity = [0.0, 0.0, 0.0]");
    let still = still.replace(
        "velocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]",
        "velocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 1.0",
    );
    assert!(found(&still, "SV330").is_none(), "no speed at the start");
    for prisms in [2, 3, N] {
        let f = Folder::new(&format!("t3_{prisms}"), prisms);
        assert!(found(&f.case(NU, KEY, SST), "SV330").is_none(), "{prisms} layers");
    }
    let bricks = format!(
        "[mesh]\ngenerator = \"{}\"\nnx = 8\nny = 8\n[physics]\nnu = {NU:?}\n[boundaries.lid]\nvelocity = \"fixed\"\n\
         velocity_value = [1.0, 0.0, 0.0]\nturbulence = \"wall\"\n[boundaries.walls]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\n\
         [turbulence]\n{start}\n",
        "cavity_2d"
    );
    assert!(found(&bricks, "SV330").is_none(), "bricks");
}

#[test]
fn t4_the_other_models_with_a_wall_function() {
    let f = Folder::new("t4", 0);
    for model in ["k_epsilon", "spalart_allmaras"] {
        assert!(
            found(&f.case(NU, KEY, &format!("model = \"{model}\"")), "SV330").is_some(),
            "{model}"
        );
    }
}
