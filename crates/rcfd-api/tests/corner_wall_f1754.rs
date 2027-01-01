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

/// Bricks as a gmsh 2.2 file: `n` of them, the corners at `point`; `side` names the patch of the outer face at the end `end` of the
/// axis `axis`, whose brick has the index `b`.
fn bricks(
    n: [usize; 3],
    point: impl Fn([usize; 3]) -> [f64; 3],
    side: impl Fn(usize, usize, [usize; 3]) -> usize,
) -> String {
    let id = |p: [usize; 3]| 1 + p[0] + (n[0] + 1) * (p[1] + (n[1] + 1) * p[2]);
    let grid = |m: [usize; 3]| (0..m[0] * m[1] * m[2]).map(move |c| [c % m[0], c / m[0] % m[1], c / m[0] / m[1]]);
    let mut elements: Vec<String> = Vec::new();
    for b in grid(n) {
        for axis in 0..3 {
            for (end, last) in [(0, 0), (1, n[axis] - 1)] {
                if b[axis] != last {
                    continue;
                }
                let corners = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(u, v)| {
                    let mut p = b;
                    p[axis] += end;
                    p[(axis + 1) % 3] += u;
                    p[(axis + 2) % 3] += v;
                    id(p).to_string()
                });
                let s = side(axis, end, b);
                elements.push(format!("3 2 {s} {s} {}", corners.join(" ")));
            }
        }
    }
    for b in grid(n) {
        let corners: Vec<String> = [
            [0, 0, 0],
            [1, 0, 0],
            [1, 1, 0],
            [0, 1, 0],
            [0, 0, 1],
            [1, 0, 1],
            [1, 1, 1],
            [0, 1, 1],
        ]
        .iter()
        .map(|o| id([b[0] + o[0], b[1] + o[1], b[2] + o[2]]).to_string())
        .collect();
        elements.push(format!("5 2 19 19 {}", corners.join(" ")));
    }
    let used: Vec<usize> = (1..=8)
        .filter(|s| elements.iter().any(|e| e.starts_with(&format!("3 2 {s} "))))
        .collect();
    let mut text = format!(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n{}\n",
        used.len() + 1
    );
    for &s in &used {
        text += &format!("2 {s} \"{}\"\n", NAMES[s - 1]);
    }
    let corners: Vec<[usize; 3]> = grid(n.map(|m| m + 1)).collect();
    text += &format!("3 19 \"fluid\"\n$EndPhysicalNames\n$Nodes\n{}\n", corners.len());
    for &p in &corners {
        let x = point(p);
        text += &format!("{} {:?} {:?} {:?}\n", id(p), x[0], x[1], x[2]);
    }
    text += &format!("$EndNodes\n$Elements\n{}\n", elements.len());
    for (e, line) in elements.iter().enumerate() {
        text += &format!("{} {line}\n", e + 1);
    }
    text + "$EndElements\n"
}

const NAMES: [&str; 8] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax", "in", "out"];

/// The box of D5: 32 x 32 square cells, flow in through the left side and out through the right one.
fn box_mesh(at: Layout) -> String {
    let h = at.size / N as f64;
    bricks(
        [N, N, 1],
        |p| {
            [
                p[0] as f64 * h * at.wide + at.shift[0] * at.size,
                p[1] as f64 * h + at.shift[1] * at.size,
                p[2] as f64 * h,
            ]
        },
        |axis, end, b| match (axis, end) {
            (0, 0) if (12..20).contains(&b[1]) => 7,
            (0, 1) if (4..12).contains(&b[1]) => 8,
            _ => 1 + 2 * axis + end,
        },
    )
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
fn duct(folder: &Folder, name: &str, key: &str, walls_z: bool) -> String {
    let file = folder.0.join("duct.msh");
    let mesh = bricks(
        [2, 12, 12],
        |p| p.map(|a| a as f64 / 12.0),
        |axis, end, _| 1 + 2 * axis + end,
    );
    std::fs::write(&file, mesh).unwrap();
    let file = file.to_string_lossy().replace('\\', "/");
    let (lines, _, _) = model(name, 1.0);
    let lines = lines.replace("k_initial = 0.01", "k_initial = 1.0");
    let x = [1.0, 0.0, 0.0];
    let mut text = format!(
        "[mesh]\nsource = \"file\"\nfile = \"{file}\"\n\
         [mesh.periodic_pairs.x]\na = \"xmin\"\nb = \"xmax\"\ntype = \"translational\"\noffset = [{:?}, 0.0, 0.0]\n\
         [physics]\nnu = 5e-4\nrho = 1.0\nbody_force = [4.0, 0.0, 0.0]\n[initial]\nvelocity = [18.0, 0.0, 0.0]\n\
         [solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\nmax_iterations = 6000\n\
         tolerance_u = 1e-8\ntolerance_p = 1e-8\n[turbulence]\n{lines}{key}",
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
    let folder = Folder::new("c2");
    for name in MODELS {
        let mut sim = start(&duct(&folder, name, FASTER, true));
        sim.run(6000);
        let f = friction(&sim, ["ymin", "ymax", "zmin", "zmax"]);
        let off = change(f, [f[0]; 4]) / f[0].abs();
        println!("C2 {name}: {off:.1e}");
        assert!(off <= 1e-6, "C2 {name}: {off:.1e}");
    }
}

#[test]
fn c4_c5_the_default_and_a_channel_keep_every_bit() {
    let folder = Folder::new("c4");
    let bits = |text: &str| {
        let mut sim = start(text);
        sim.run(30);
        let u = sim.velocity().values.iter().flatten().map(|x| x.to_bits());
        u.collect::<Vec<_>>()
    };
    let hash = |text: &str| Case::parse_toml(text).unwrap().tree.content_hash();
    for name in MODELS {
        let (absent, first) = (
            duct(&folder, name, "", true),
            duct(&folder, name, "corner_wall = \"first\"\n", true),
        );
        assert_eq!(bits(&absent), bits(&first), "C4 {name}");
        assert_eq!(hash(&absent), hash(&first), "C4 {name}");
        // halfway between the walls of the channel the damping meets two walls with the same friction
        assert_eq!(
            bits(&duct(&folder, name, "", false)),
            bits(&duct(&folder, name, FASTER, false)),
            "C5 {name}"
        );
    }
}

#[test]
fn models_that_do_not_choose_a_wall_refuse_the_key() {
    let folder = Folder::new("refuse");
    for lines in [
        "model = \"k_omega_wilcox\"\n",
        "model = \"smagorinsky\"\n",
        "model = \"wale\"\n",
    ] {
        let text = duct(&folder, "k_omega_sst", FASTER, true).replace("model = \"k_omega_sst\"\n", lines);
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
