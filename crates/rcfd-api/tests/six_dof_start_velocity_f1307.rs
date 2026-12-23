//! F-1307 (ADR 1396): `dynamic_mesh.six_dof.velocity` of a body whose freedoms cannot have it is refused at the key.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

const KEY: &str = "dynamic_mesh.six_dof.velocity";
const KINDS: [&str; 4] = ["hinge", "locked", "free", "about_axis"];

/// The ring of ADR 1313 with the inner cylinder as the body; `lines` go into the table of the body.
fn ring(kind: &str, mass: f64, lines: &str) -> String {
    let axis = match kind {
        "hinge" => "axis = [0.0, 0.0, 1.0]\npivot = [0.0, 0.0, 0.0]\n",
        "about_axis" => "axis = [0.0, 0.0, 1.0]\n",
        _ => "",
    };
    format!(
        r#"[mesh]
generator = "cylinder_ogrid"
nx = 24
ny = 6
r_in = 1.0
r_out = 2.0
depth = 0.1
[physics]
nu = 1.0
rho = 1.0
[boundaries.cylinder]
velocity = "fixed"
[boundaries.farfield]
velocity = "fixed"
[solver]
algorithm = "pimple"
n_outer = 3
n_correctors = 2
convection = "central"
dt = 0.005
end_time = 100.0
[dynamic_mesh]
enabled = true
motion = "six_dof"
moving_patches = ["cylinder"]
fixed_patches = ["farfield"]
deformation = "smoothing"
[dynamic_mesh.six_dof]
mass = {mass:?}
inertia = [1.0, 1.0, 1.0]
position = [0.5, 0.0, 0.0]
rotation = "{kind}"
{axis}{lines}
"#
    )
}

fn start(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

/// The refusal at the key: its text and the vector it tells to write.
fn refused(text: &str) -> (String, String) {
    let found = Case::parse_toml(text).expect_err(text);
    assert!(found.len() == 1 && found[0].path == KEY, "{found:#?}");
    let e = found[0].message.clone();
    println!("{e}");
    let vector = e
        .split("write ")
        .nth(1)
        .unwrap()
        .split(" or ")
        .next()
        .unwrap()
        .to_string();
    (e, vector)
}

#[test]
fn r1_a_hinge() {
    // that a hinge with a rate takes the agreeing velocity is row V of ADR 1330, in six_dof_initial_rate_f1278.rs
    for v in ["[0.0, 1.0, 0.0]", "[0.0, 0.0, 1.0]", "[1e-9, 0.0, 0.0]"] {
        let (e, vector) = refused(&ring("hinge", 1.0, &format!("velocity = {v}")));
        assert!(
            e.contains("rotation = \"hinge\"") && e.ends_with("or leave the key out"),
            "{e}"
        );
        start(&ring("hinge", 1.0, &format!("velocity = {vector}")));
    }
}

#[test]
fn r2_a_locked_axis() {
    for kind in &KINDS[1..] {
        for (locked, names, want) in [
            ("[true, false, false]", "along x:", [0.0, 0.5, 0.0]),
            ("[true, true, true]", "along x, y, z:", [0.0; 3]),
        ] {
            let of = |v: &str| ring(kind, 1.0, &format!("translation_locked = {locked}\nvelocity = {v}"));
            let (e, vector) = refused(&of("[1.0, 0.5, 0.0]"));
            assert!(e.contains(names), "{e}");
            // without the key the body starts at rest (amendment 1)
            assert_eq!(e.ends_with("or leave the key out"), want == [0.0; 3], "{e}");
            assert_eq!(start(&of(&vector)).dynamic_body().unwrap().state.v, want, "{kind}");
        }
    }
}

#[test]
fn u_a_velocity_along_a_free_axis_is_used() {
    let lines = "translation_locked = [true, false, true]\nvelocity = [0.0, 0.5, 0.0]";
    for kind in &KINDS[1..] {
        let mut s = start(&ring(kind, 1e9, lines));
        for _ in 0..20 {
            s.step();
            assert!(s.failure().is_none(), "{:?}", s.failure());
        }
        let b = s.dynamic_body().unwrap().state;
        let (v, x) = ((b.v[1] / 0.5 - 1.0).abs(), (b.x[1] / 0.05 - 1.0).abs());
        println!("U {kind}: velocity off by {v:e}, path by {x:e} (at most 1e-6)");
        assert!(v <= 1e-6 && x <= 1e-6);
    }
}

#[test]
fn z_a_body_at_rest_keeps_its_bits() {
    for kind in KINDS {
        let run = |line: &str| {
            let mut s = start(&ring(
                kind,
                1.0,
                &format!("stiffness = [1.0, 1.0, 1.0]\nrest_position = [0.0, 1.0, 0.0]\n{line}"),
            ));
            for _ in 0..10 {
                s.step();
                assert!(s.failure().is_none(), "{:?}", s.failure());
            }
            let b = s.dynamic_body().unwrap().state;
            let g = &s.pimple_solver().unwrap().geom;
            let vectors = [&s.velocity().values[..], g.mesh.points(), &[b.x, b.v, b.w]].concat();
            let mut all: Vec<u64> = vectors.iter().flatten().map(|x| x.to_bits()).collect();
            all.extend(s.pressure().values.iter().chain(&b.q).map(|x| x.to_bits()));
            (all, b)
        };
        let (without, b) = run("");
        // the spring pulls every body from its place, so the runs compared are not at rest
        assert!(b.v != [0.0; 3], "{kind}: {b:?}");
        for line in ["velocity = []", "velocity = [0.0, 0.0, 0.0]"] {
            let same = run(line).0 == without;
            println!("Z {kind}, {line}: same bits {same}");
            assert!(same);
        }
    }
}
