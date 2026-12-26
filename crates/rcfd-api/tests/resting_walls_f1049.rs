//! F-1049 (ADR 1571): `mesh.sliding.resting_walls`, no-slip walls of the rotor block at rest beside turning ones. Checks W1
//! (the flow between a turning and a resting plane against its closed form), W3 (its negative control), W2 (every rotor wall
//! listed is `rotor_walls = "rest"`, bit for bit, laminar on the annulus and with SST on the disc's sector), R1 (refusals)
//! and M1 (the Gmsh file of the disc). Limits as registered; each test prints its numbers before its assertion.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use std::path::{Path, PathBuf};

const KEY: &str = "mesh.sliding.resting_walls";

/// Height of the gap, and the exact swirl of the plane at z over `omega r`: `1 - z/h`.
const H: f64 = 0.1;

/// Two planes 0.1 apart in the rotor block, `omega h^2 / nu = 1e-3`: `zmin` turns with the rotor.
fn gap(scheme: &str, sliding: &str, zmax: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"{}\"\nnx = 144\nny = 10\nnz = 8\nnx_right = 120\nny_right = 2\nnz_right = 8\nr_in = 1.0\nr_interface = 2.0\nr_out = 2.2\nlz = 0.1\n\n[mesh.sliding]\nangular_velocity = 1.0\n{sliding}\n[physics]\nnu = 10.0\n\n[initial]\nvelocity = [0.0, 0.0, 0.0]\n\n[boundaries.inner]\nvelocity = \"symmetry\"\n\n[boundaries.outer]\nvelocity = \"fixed\"\n\n[boundaries.zmin]\nvelocity = \"fixed\"\n\n[boundaries.zmax]\n{zmax}\n\n[solver]\nalgorithm = \"pimple\"\nn_outer = 2\ntime_scheme = \"{scheme}\"\nconvection = \"central\"\nmomentum_rel_tol = 1e-11\npressure_rel_tol = 1e-9\ndt = 1.4e-5\nend_time = 1.0\n",
        "annulus_3d_cylindrical_interface"
    )
}

const WALL: &str = "velocity = \"fixed\"";

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data")
}

/// The case file of the disc with its key replaced by `sliding` and its scheme by `scheme`.
fn disc(scheme: &str, sliding: &str) -> String {
    let t = std::fs::read_to_string(data().join("f1049_disc_l0.toml"))
        .unwrap()
        .replace("\r\n", "\n");
    let (key, ts) = ("resting_walls = [\"end_wall\"]", "time_scheme = \"bdf2\"");
    assert!(t.contains(key) && t.contains(ts));
    t.replace(key, sliding)
        .replace(ts, &format!("time_scheme = \"{scheme}\""))
}

fn sim(text: &str) -> Simulation {
    let c = Case::parse_toml_in(text, &data()).unwrap_or_else(|d| panic!("{d:?}\n{text}"));
    Simulation::new(&c).unwrap_or_else(|d| panic!("{d:?}\n{text}"))
}

fn run(text: &str, steps: usize) -> Simulation {
    let mut s = sim(text);
    assert_eq!(s.run(steps), steps, "{:?}", s.failure());
    assert!(s.failure().is_none(), "{:?}", s.failure());
    s
}

/// The largest `abs(u_theta - omega r (1 - z/h)) / (omega r)` over the cells next to r = 1.5.
fn swirl_error(s: &Simulation) -> f64 {
    let (ux, uy) = (s.field("ux").unwrap(), s.field("uy").unwrap());
    let (mut worst, mut n) = (0.0f64, 0);
    for (c, x) in s.geom.mesh.cell_centres().iter().enumerate() {
        let r = x[0].hypot(x[1]);
        if (r - 1.5).abs() < 0.06 {
            let swirl = (x[0] * uy[c] - x[1] * ux[c]) / (r * r);
            worst = worst.max((swirl - (1.0 - x[2] / H)).abs());
            n += 1;
        }
    }
    assert_eq!(n, 2 * 144 * 8, "the cells next to r = 1.5");
    worst
}

const LISTED: &str = "resting_walls = [\"zmax\"]\n";

#[test]
fn w1_a_turning_and_a_resting_plane_in_the_rotor_block() {
    let mut ok = true;
    for scheme in ["euler", "bdf2"] {
        let e = swirl_error(&run(&gap(scheme, LISTED, WALL), 120));
        println!("W1 {scheme}: largest error of the swirl {e:.3e} (limit 1e-3)");
        ok &= e <= 1e-3;
    }
    assert!(ok);
}

#[test]
fn w3_without_the_key_the_fluid_turns_as_a_body() {
    let e = swirl_error(&run(&gap("euler", "", WALL), 120));
    println!("W3: largest error of the swirl {e:.3e} (at least 0.5)");
    assert!(e >= 0.5);
}

fn bits(s: &Simulation, names: &[&str]) -> Vec<u64> {
    let mut out: Vec<u64> = s.flux().iter().map(|x| x.to_bits()).collect();
    for f in names {
        out.extend(
            s.field(f)
                .unwrap_or_else(|_| panic!("no field {f}"))
                .iter()
                .map(|x| x.to_bits()),
        );
    }
    out
}

const FLOW: [&str; 4] = ["ux", "uy", "uz", "p"];

#[test]
fn w2_every_wall_listed_is_rotor_walls_rest() {
    let rest = "rotor_walls = \"rest\"\n";
    let mut same = Vec::new();
    for scheme in ["euler", "bdf2"] {
        let (a, b) = (
            run(&gap(scheme, "resting_walls = [\"zmin\", \"zmax\"]\n", WALL), 4),
            run(&gap(scheme, rest, WALL), 4),
        );
        same.push((format!("annulus, {scheme}"), bits(&a, &FLOW) == bits(&b, &FLOW)));
        let names = ["ux", "uy", "uz", "p", "k", "omega", "nut", "wall_distance"];
        let all = "resting_walls = [\"disc_face\", \"disc_rim\", \"hub\", \"end_wall\"]";
        let (a, b) = (run(&disc(scheme, all), 4), run(&disc(scheme, rest), 4));
        same.push((format!("disc with SST, {scheme}"), bits(&a, &names) == bits(&b, &names)));
        // the key does something here: with the end wall alone the disc drags the fluid
        let c = run(&disc(scheme, "resting_walls = [\"end_wall\"]"), 4);
        same.push((
            format!("disc with SST, {scheme}: the disc turning differs"),
            bits(&a, &names) != bits(&c, &names),
        ));
    }
    for (what, ok) in &same {
        println!("W2 {what}: {}", if *ok { "met" } else { "MISSED" });
    }
    assert!(same.iter().all(|x| x.1));
}

/// The diagnostics of parsing or building the case.
fn refusals(text: &str) -> Vec<(String, String)> {
    let d = match Case::parse_toml_in(text, &data()) {
        Err(d) => d,
        Ok(c) => {
            let sem = c.semantic_errors();
            if sem.is_empty() {
                Simulation::new(&c).err().unwrap_or_default()
            } else {
                sem
            }
        }
    };
    d.iter().map(|x| (x.path.clone(), x.message.clone())).collect()
}

#[test]
fn r1_refusals_name_the_patch_at_the_key() {
    let list = |n: &str| format!("resting_walls = [\"{n}\"]\n");
    let planar = format!(
        "[mesh]\ngenerator = \"{}\"\nnx = 8\nny = 8\nperiodic_x = true\n\n[mesh.sliding]\nresting_walls = [\"ymax\"]\n\n[physics]\nnu = 0.01\n\n[solver]\nalgorithm = \"piso\"\ntime_scheme = \"euler\"\n",
        "box_2d"
    );
    let motion = format!(
        "{}\n[motions.shaft]\nkind = \"solved\"\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\ninertia = 1.0\nforce_patches = [\"zmin\", \"zmax\"]\n",
        gap("euler", LISTED, WALL)
            .replace("angular_velocity = 1.0\n", "")
            .replace(LISTED, &format!("motion = \"shaft\"\n{LISTED}"))
    );
    let deforming = format!(
        "{}\n[dynamic_mesh.wall_displacement]\nx = \"0 [m]\"\n",
        gap("euler", LISTED, WALL)
    );
    let cases = [
        ("unknown", gap("euler", &list("lid"), WALL), "'lid' is not a patch"),
        (
            "stator wall",
            gap("euler", &list("outer"), WALL),
            "'outer' holds no rotor faces",
        ),
        (
            "slip wall",
            gap("euler", &list("inner"), WALL),
            "'inner' is not a no-slip wall",
        ),
        (
            "fixed velocity",
            gap(
                "euler",
                LISTED,
                "velocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 0.1]",
            ),
            "'zmax' is not a no-slip wall",
        ),
        (
            "rotor_walls",
            gap("euler", &format!("rotor_walls = \"rest\"\n{LISTED}"), WALL),
            "(zmax) together with rotor_walls = \"rest\"",
        ),
        ("planar", planar, "(ymax) together with the planar slider"),
        (
            "force_patches",
            motion,
            "'zmax' is in force_patches of the motion 'shaft'",
        ),
        ("deforming", deforming, "(zmax) together with deforming rotor walls"),
    ];
    let mut ok = true;
    for (what, text, message) in cases {
        let d = refusals(&text);
        let hit = d.iter().any(|(p, m)| p == KEY && m.contains(message));
        println!(
            "R1 {what}: {}",
            if hit { "met".into() } else { format!("MISSED: {d:?}") }
        );
        ok &= hit;
    }
    // and nothing is refused at the key without a reason
    let d = refusals(&gap("euler", LISTED, WALL));
    println!("R1 the listed plane alone: {d:?}");
    assert!(ok && d.is_empty());
}

#[test]
fn m1_the_gmsh_file_of_the_disc() {
    // the blocks as imported: the join replaces their chords at the interface by the overlap of both (ADR 1571 amendment 4)
    let m = rcfd_io::gmsh::read_file(data().join("f1049_disc_l0.msh")).unwrap();
    let zone = &m.cell_zone("rotor").expect("the rotor zone").ids;
    let vol = m.cell_volumes();
    let rotor: f64 = zone.iter().map(|&c| vol[c]).sum();
    let stator = vol.iter().sum::<f64>() - rotor;
    // the closed form of the script: rings of chords, the disc's space left out
    let a = 9.0625;
    let (z_disc, z_wall, housing) = (0.125 / a, 0.75 / a, 1.0 + 0.0625 / a);
    let (hub, face) = (1.0 / a, 0.5 * (1.0 + housing));
    let ring = |n: f64, r0: f64, r1: f64| 0.5 * n * (0.4f64.to_radians() / n).sin() * (r1 * r1 - r0 * r0);
    let want = [
        ring(2.0, hub, 1.0) * (z_wall - z_disc) + ring(2.0, 1.0, face) * z_wall,
        ring(3.0, face, housing) * z_wall,
    ];
    let e = [(rotor / want[0] - 1.0).abs(), (stator / want[1] - 1.0).abs()];
    println!(
        "M1: {} rotor cells of {}, volume errors {:.2e} and {:.2e} (limit 1e-9)",
        zone.len(),
        m.n_cells(),
        e[0],
        e[1]
    );
    for p in ["disc_face", "disc_rim", "hub", "end_wall", "shroud", "midplane"] {
        assert!(m.patch(p).is_some(), "no patch {p}");
    }
    assert_eq!((zone.len(), m.n_cells()), (468, 498));
    assert!(e[0] <= 1e-9 && e[1] <= 1e-9);
}
