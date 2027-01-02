//! F-1782, ADR 1838: the case key `turbulence.periodic_seam.wall_distance`. A column of bricks with one left out, the periodic sides
//! one brick below the gap; the key off, named and on, and the models that refuse it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use std::fmt::Write;

/// Gmsh 2.2: 4 by 6 bricks, the one at (1, 1) left out and its faces the wall `body`; `ymin` and `ymax` are periodic.
fn mesh() -> String {
    let (nx, ny) = (4, 6);
    let id = |i: usize, j: usize, k: usize| 1 + i + (nx + 1) * (j + (ny + 1) * k);
    let names = ["inlet", "outlet", "ymin", "ymax", "sides", "body"];
    let mut out = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n7\n");
    for (i, n) in names.iter().enumerate() {
        writeln!(out, "2 {} \"{n}\"", i + 1).unwrap();
    }
    out += "3 7 \"fluid\"\n$EndPhysicalNames\n$Nodes\n";
    writeln!(out, "{}", 2 * (nx + 1) * (ny + 1)).unwrap();
    for k in 0..2 {
        for j in 0..=ny {
            for i in 0..=nx {
                writeln!(out, "{} {} {} {}", id(i, j, k), i, j, k).unwrap();
            }
        }
    }
    let solid = |i: usize, j: usize| i == 1 && j == 1;
    let mut elements: Vec<String> = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            if solid(i, j) {
                continue;
            }
            let p = |a: usize, b: usize, c: usize| id(i + a, j + b, c);
            let mut quad = |tag: usize, n: [usize; 4]| {
                elements.push(format!("3 2 {tag} {tag} {} {} {} {}", n[0], n[1], n[2], n[3]));
            };
            let left = [p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0)];
            let right = [p(1, 0, 0), p(1, 1, 0), p(1, 1, 1), p(1, 0, 1)];
            let low = [p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)];
            let high = [p(0, 1, 0), p(0, 1, 1), p(1, 1, 1), p(1, 1, 0)];
            if i == 0 {
                quad(1, left);
            } else if solid(i - 1, j) {
                quad(6, left);
            }
            if i + 1 == nx {
                quad(2, right);
            } else if solid(i + 1, j) {
                quad(6, right);
            }
            if j > 0 && solid(i, j - 1) {
                quad(6, low);
            } else if j == 0 {
                quad(3, low);
            }
            if solid(i, j + 1) {
                quad(6, high);
            } else if j + 1 == ny {
                quad(4, high);
            }
            quad(5, [p(0, 0, 0), p(0, 1, 0), p(1, 1, 0), p(1, 0, 0)]);
            quad(5, [p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)]);
            let n = [
                p(0, 0, 0),
                p(1, 0, 0),
                p(1, 1, 0),
                p(0, 1, 0),
                p(0, 0, 1),
                p(1, 0, 1),
                p(1, 1, 1),
                p(0, 1, 1),
            ];
            elements.push(format!("5 2 7 7 {}", n.map(|x| x.to_string()).join(" ")));
        }
    }
    writeln!(out, "$EndNodes\n$Elements\n{}", elements.len()).unwrap();
    for (i, e) in elements.iter().enumerate() {
        writeln!(out, "{} {e}", i + 1).unwrap();
    }
    out + "$EndElements\n"
}

fn text(file: &str, model: &str, seam: &str) -> String {
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n[mesh.periodic_pairs.y]\na = \"ymin\"\nb = \"ymax\"\n\
         type = \"translational\"\noffset = [0.0, 6.0, 0.0]\n[physics]\nnu = 1e-3\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n\
         [boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\nturbulence_length = 0.1\n\
         [boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[boundaries.sides]\nvelocity = \"symmetry\"\n\
         [boundaries.body]\nvelocity = \"fixed\"\n[turbulence]\nmodel = \"{model}\"\n{seam}\n"
    )
}

#[test]
fn the_key_counts_the_wall_behind_the_side() {
    let dir = std::env::temp_dir().join(format!("rcfd-f1782-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("gap.msh");
    std::fs::write(&file, mesh()).unwrap();
    let file = file.to_str().unwrap().replace('\\', "/");
    let distance = |model: &str, value: &str| {
        let seam = match value {
            "" => String::new(),
            v => format!("periodic_seam = {{ wall_distance = \"{v}\" }}"),
        };
        let case = Case::parse_toml(&text(&file, model, &seam)).unwrap_or_else(|e| panic!("{e:?}"));
        let sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{model}: {e:?}"));
        let d = sim.field("wall_distance").unwrap();
        // two bricks at the upper side: below the gap of the next period, and two over from that
        let x = sim.geom.mesh.cell_centres();
        let at = |p: [f64; 2]| {
            x.iter()
                .position(|c| (c[0] - p[0]).abs() + (c[1] - p[1]).abs() < 1e-9)
                .unwrap()
        };
        (d.clone(), d[at([1.5, 5.5])], d[at([3.5, 5.5])])
    };
    let results: Vec<_> = ["k_omega_sst", "k_epsilon", "spalart_allmaras"]
        .map(|m| (m, distance(m, ""), distance(m, "inside"), distance(m, "across")))
        .into();
    std::fs::remove_dir_all(&dir).unwrap();
    for (model, none, inside, across) in results {
        assert!(
            none.0.iter().zip(&inside.0).all(|(a, b)| a.to_bits() == b.to_bits()),
            "{model}"
        );
        println!(
            "{model}: inside {:.4} {:.4}, across {:.4} {:.4}",
            inside.1, inside.2, across.1, across.2
        );
        // the gap is the square from (1, 1) to (2, 2), and that from (1, 7) in the next period
        let (dx, far, near) = (1.5f64, 3.5f64, 1.5f64);
        for (got, want) in [
            (inside.1, far),
            (inside.2, dx.hypot(far)),
            (across.1, near),
            (across.2, dx.hypot(near)),
        ] {
            assert!((got - want).abs() < 1e-12, "{model}: {got} against {want}");
        }
        assert!(across.0.iter().zip(&inside.0).all(|(a, b)| a <= b), "{model}");
    }
}

#[test]
fn models_without_the_distance_refuse_the_key() {
    for model in ["laminar", "rsm", "k_omega_wilcox"] {
        let case = text("gap.msh", model, "periodic_seam = { wall_distance = \"across\" }");
        let errors = Case::parse_toml(&case).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|d| d.path == "turbulence.periodic_seam.wall_distance"),
            "{model}: {errors:?}"
        );
    }
}
