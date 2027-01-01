//! F-1754, ADR 1810: `turbulence.corner_wall`, the rows C1 to C5 with the limits of the registration. Every case text is a `format!`
//! template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

const FASTER: &str = "corner_wall = \"faster\"\n";
const N: usize = 32;

/// A folder of this test that goes away with it.
struct Folder(std::path::PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let f = std::env::temp_dir().join(format!("rcfd_f1754_{name}_{}", std::process::id()));
        std::fs::create_dir_all(&f).unwrap();
        Folder(f)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// How the box is laid out: shifted by a part of its side, its width times `wide`, its side `size`.
#[derive(Clone, Copy)]
struct Layout {
    shift: [f64; 2],
    wide: f64,
    size: f64,
}

const PLAIN: Layout = Layout {
    shift: [0.0, 0.0],
    wide: 1.0,
    size: 1.0,
};

/// The box of D5: 32 x 32 square cells, flow in through the left side and out through the right one; a gmsh 2.2 file.
fn box_mesh(at: Layout) -> String {
    let id = |i: usize, j: usize, k: usize| 1 + i + (N + 1) * (j + (N + 1) * k);
    let names = ["xmin", "xmax", "ymin", "ymax", "in", "out", "zmin", "zmax"];
    let mut quads: Vec<(usize, [usize; 4])> = Vec::new();
    for a in 0..N {
        let (left, right) = (
            if (12..20).contains(&a) { 5 } else { 1 },
            if (4..12).contains(&a) { 6 } else { 2 },
        );
        for (side, i) in [(left, 0), (right, N)] {
            quads.push((side, [id(i, a, 0), id(i, a + 1, 0), id(i, a + 1, 1), id(i, a, 1)]));
        }
        for (side, j) in [(3, 0), (4, N)] {
            quads.push((side, [id(a, j, 0), id(a + 1, j, 0), id(a + 1, j, 1), id(a, j, 1)]));
        }
        for b in 0..N {
            for (side, k) in [(7, 0), (8, 1)] {
                quads.push((
                    side,
                    [id(a, b, k), id(a + 1, b, k), id(a + 1, b + 1, k), id(a, b + 1, k)],
                ));
            }
        }
    }
    let mut text = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n9\n");
    for (t, name) in names.iter().enumerate() {
        text += &format!("2 {} \"{name}\"\n", t + 1);
    }
    text += &format!("3 19 \"fluid\"\n$EndPhysicalNames\n$Nodes\n{}\n", 2 * (N + 1) * (N + 1));
    let h = at.size / N as f64;
    for k in 0..2 {
        for j in 0..=N {
            for i in 0..=N {
                let x = i as f64 * h * at.wide + at.shift[0] * at.size;
                let y = j as f64 * h + at.shift[1] * at.size;
                text += &format!("{} {x:?} {y:?} {:?}\n", id(i, j, k), k as f64 * h);
            }
        }
    }
    text += &format!("$EndNodes\n$Elements\n{}\n", quads.len() + N * N);
    let mut e = 0;
    for (side, q) in &quads {
        e += 1;
        text += &format!("{e} 3 2 {side} {side} {} {} {} {}\n", q[0], q[1], q[2], q[3]);
    }
    for j in 0..N {
        for i in 0..N {
            e += 1;
            text += &format!("{e} 5 2 19 19");
            for k in 0..2 {
                for (a, b) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
                    text += &format!(" {}", id(i + a, j + b, k));
                }
            }
            text += "\n";
        }
    }
    text + "$EndElements\n"
}

/// The lines of `[turbulence]`, the convection of the flow and whether the inlet takes turbulence values.
fn model(name: &str, size: f64) -> (String, &'static str, bool) {
    match name {
        "k_epsilon" => (
            format!(
                "model = \"k_epsilon\"\nk_initial = 0.01\nepsilon_initial = {:?}\n",
                0.01 / size
            ),
            "linear_upwind",
            true,
        ),
        "k_omega_sst" => (
            format!(
                "model = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = {:?}\n",
                10.0 / size
            ),
            "linear_upwind",
            true,
        ),
        "spalart_allmaras" => ("model = \"spalart_allmaras\"\n".into(), "upwind", true),
        "mixing_length" => (
            format!(
                "model = \"mixing_length\"\nlength_scale = {:?}\nwall_damping = \"van_driest\"\n",
                0.1 * size
            ),
            "upwind",
            false,
        ),
        other => panic!("{other}"),
    }
}

fn walls(text: &mut String, names: [(&str, [f64; 3]); 4]) {
    for (w, d) in names {
        *text += &format!(
            "[boundaries.{w}]\nvelocity = \"fixed\"\n[reports.{w}]\ntype = \"force\"\npatch = \"{w}\"\ndirection = {d:?}\n\
             component = \"viscous\"\n"
        );
    }
}

fn start(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn friction(sim: &Simulation, names: [&str; 4]) -> [f64; 4] {
    let all = sim.report_values();
    names.map(|n| all.iter().find(|r| r.0 == n).unwrap().1.as_ref().unwrap().value)
}

/// Friction of the four walls of the box over that of the lower wall, once the run has settled.
fn through_box(folder: &Folder, name: &str, key: &str, at: Layout) -> [f64; 4] {
    let file = folder.0.join("box.msh");
    std::fs::write(&file, box_mesh(at)).unwrap();
    let file = file.to_string_lossy().replace('\\', "/");
    let (lines, convection, inlet) = model(name, at.size);
    let values = if inlet {
        format!(
            "turbulence_spec = \"intensity_length\"\nturbulence_intensity = 0.05\nturbulence_length = {:?}\n",
            0.02 * at.size
        )
    } else {
        String::new()
    };
    let (x, y) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let mut text = format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n[physics]\nnu = {:?}\nrho = 1.0\n\
         [solver]\nalgorithm = \"simplec\"\nalpha_u = 0.8\nconvection = \"{convection}\"\nmax_iterations = 3000\n\
         tolerance_u = 1e-8\ntolerance_p = 1e-8\n[turbulence]\n{lines}{key}\
         [boundaries.in]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n{values}\
         [boundaries.out]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n",
        2e-5 * at.size
    );
    walls(&mut text, [("xmin", y), ("xmax", y), ("ymin", x), ("ymax", x)]);
    let mut sim = start(&text);
    sim.run(3000);
    let last = sim.last().unwrap();
    assert!(
        sim.failure().is_none() && last.res_u < 1e-8,
        "{name}: not settled, {}",
        last.res_u
    );
    let f = friction(&sim, ["xmin", "xmax", "ymin", "ymax"]);
    f.map(|v| v / f[2].abs())
}

fn change(a: [f64; 4], b: [f64; 4]) -> f64 {
    (0..4).map(|i| (a[i] - b[i]).abs()).fold(0.0, f64::max)
}

/// C1 and C3 for one model. `seen`: what turning every corner does without the key, at least.
fn box_rows(name: &str, seen: f64) {
    let folder = Folder::new(name);
    let at = |shift, wide, size| Layout { shift, wide, size };
    let (x_walls, y_walls) = (at([0.0; 2], 1.0 - 1e-9, 1.0), at([0.0; 2], 1.0 + 1e-9, 1.0));
    let first = change(
        through_box(&folder, name, "", x_walls),
        through_box(&folder, name, "", y_walls),
    );
    let run = |l: Layout| through_box(&folder, name, FASTER, l);
    let plain = run(PLAIN);
    let turned = change(run(x_walls), run(y_walls));
    let shifted = change(plain, run(at([1.0 / 3.0, 1.0 / 7.0], 1.0, 1.0)));
    let large = change(plain, run(at([0.0; 2], 1.0, 1000.0)));
    println!("{name}: turned {turned:.1e}, shifted {shifted:.1e}, large {large:.1e}; without the key {first:.1e}");
    assert!(first > seen, "the box does not show the fault: {first:.1e}");
    for (row, v) in [("C1 turned", turned), ("C1 shifted", shifted), ("C3", large)] {
        assert!(v <= 1e-6, "{row}: {v:.1e}");
    }
}

#[test]
fn c1_c3_k_omega_sst() {
    box_rows("k_omega_sst", 1e-3);
}

#[test]
fn c1_c3_k_epsilon() {
    box_rows("k_epsilon", 1e-6);
}

#[test]
fn c1_c3_spalart_allmaras() {
    box_rows("spalart_allmaras", 1e-6);
}

#[test]
fn c1_c3_mixing_length() {
    box_rows("mixing_length", 1e-6);
}

/// A duct of 12 x 12 square cells, or with `walls_z = false` a channel, driven along x.
fn duct(name: &str, key: &str, walls_z: bool) -> String {
    let (lines, _, _) = model(name, 1.0);
    let lines = lines.replace("k_initial = 0.01", "k_initial = 1.0");
    let x = [1.0, 0.0, 0.0];
    let mut text = format!(
        "[mesh]\ngenerator = \"box_3d\"\nnx = 2\nny = 12\nnz = 12\nlx = {:?}\nly = 1.0\nlz = 1.0\n\
         [mesh.periodic_pairs.x]\na = \"xmin\"\nb = \"xmax\"\ntype = \"translational\"\noffset = [{:?}, 0.0, 0.0]\n\
         [physics]\nnu = 5e-4\nrho = 1.0\nbody_force = [4.0, 0.0, 0.0]\n[initial]\nvelocity = [18.0, 0.0, 0.0]\n\
         [solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\nmax_iterations = 300\n\
         tolerance_u = 1e-8\ntolerance_p = 1e-8\n[turbulence]\n{lines}{key}",
        1.0 / 6.0,
        1.0 / 6.0
    );
    walls(&mut text, [("ymin", x), ("ymax", x), ("zmin", x), ("zmax", x)]);
    if walls_z {
        return text;
    }
    let fixed = |w: &str| format!("[boundaries.{w}]\nvelocity = \"fixed\"\n");
    let open = |w: &str| format!("[boundaries.{w}]\nvelocity = \"symmetry\"\n");
    text.replace(&fixed("zmin"), &open("zmin"))
        .replace(&fixed("zmax"), &open("zmax"))
}

const MODELS: [&str; 4] = ["k_epsilon", "k_omega_sst", "spalart_allmaras", "mixing_length"];

#[test]
fn c2_the_four_walls_of_a_duct_agree() {
    for name in MODELS {
        let mut sim = start(&duct(name, FASTER, true));
        sim.run(300);
        let f = friction(&sim, ["ymin", "ymax", "zmin", "zmax"]);
        let off = change(f, [f[0]; 4]) / f[0].abs();
        println!("C2 {name}: {off:.1e}");
        assert!(off <= 1e-6, "C2 {name}: {off:.1e}");
    }
}

#[test]
fn c4_c5_the_default_and_a_channel_keep_every_bit() {
    let bits = |text: &str| {
        let mut sim = start(text);
        sim.run(30);
        let u = sim.velocity().values.iter().flatten().map(|x| x.to_bits());
        u.collect::<Vec<_>>()
    };
    let hash = |text: &str| Case::parse_toml(text).unwrap().tree.content_hash();
    for name in MODELS {
        let (absent, first) = (duct(name, "", true), duct(name, "corner_wall = \"first\"\n", true));
        assert_eq!(bits(&absent), bits(&first), "C4 {name}");
        assert_eq!(hash(&absent), hash(&first), "C4 {name}");
        // halfway between the walls of the channel the damping meets two walls with the same friction
        assert_eq!(
            bits(&duct(name, "", false)),
            bits(&duct(name, FASTER, false)),
            "C5 {name}"
        );
    }
}

#[test]
fn models_that_do_not_choose_a_wall_refuse_the_key() {
    for lines in [
        "model = \"k_omega_wilcox\"\n",
        "model = \"smagorinsky\"\n",
        "model = \"wale\"\n",
    ] {
        let text = duct("k_omega_sst", FASTER, true).replace("model = \"k_omega_sst\"\n", lines);
        let refused = match Case::parse_toml(&text) {
            Err(e) => format!("{e:?}"),
            Ok(case) => match Simulation::new(&case) {
                Err(e) => format!("{e:?}"),
                Ok(_) => panic!("{lines} takes the key"),
            },
        };
        assert!(refused.contains("turbulence.corner_wall"), "{refused}");
    }
}
