//! F-1600 (ADR 1685), rows C7 to C9: the key `dynamic_mesh.smoothing.solves` changes nothing at its default, `"once"` gives the
//! mesh of a solve at every step to the tolerance of the solve, and it is refused where the motion or the mesh does not allow it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};

const KEY: &str = "dynamic_mesh.smoothing.solves";
const DEFAULT: &str = "solves = \"every_step\"\n";
const ONCE: &str = "solves = \"once\"\n";
/// C8: distance of a point over the largest displacement of a point.
const PLACE: f64 = 1e-9;

/// A box of 10 x 4 cells whose wall shifts and turns, with `piso` or the compressible solver; `more` ends the smoothing table.
fn text(compressible: bool, more: &str) -> String {
    let (flow, wall) = if compressible {
        (
            r#"
[solver]
algorithm = "compressible"
end_time = 1.0
[compressible]
flux = "hllc"
reconstruction = "tvd_van_leer"
rk_order = 3
cfl = 0.4
gamma = 1.4
[compressible.initial.left]
density = 1.0
pressure = 1.0
velocity = []
[boundaries.xmin]
compressible_bc = "pressure_outlet"
pressure_value = 1.0
"#,
            ["xmax", "xmin"],
        )
    } else {
        (
            r#"
[physics]
nu = 0.01
rho = 1.0
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.ymin]
velocity = "zero_gradient"
[boundaries.ymax]
velocity = "zero_gradient"
[solver]
algorithm = "piso"
convection = "central"
dt = 0.005
end_time = 0.5
"#,
            ["xmin", "xmax"],
        )
    };
    let [moving, fixed] = wall;
    format!(
        r#"
[mesh]
generator = "box_2d"
nx = 10
ny = 4
lx = 1.0
ly = 0.4
{flow}
[dynamic_mesh]
enabled = true
deformation = "smoothing"
moving_patches = ["{moving}"]
fixed_patches = ["{fixed}"]
displacement_expression_x = "0.4 [m/s] * t"
rotation_angle_expression = "0.5 [1/s] * t"
rotation_origin = [0.5, 0.1, 0.0]
rotation_axis = [0.0, 0.0, 1.0]
[dynamic_mesh.smoothing]
method = "laplacian"
{more}"#
    )
}

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:?}\n{text}"))
}

/// The points of the last mesh and the bits of the pressure after `n` steps.
fn after(text: &str, n: usize) -> (Vec<Vec3>, Vec<u64>) {
    let mut s = Simulation::new(&case(text)).unwrap_or_else(|d| panic!("{d:?}\n{text}"));
    for _ in 0..n {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
    let p = s.field("p").unwrap();
    (s.geom.mesh.points().to_vec(), p.iter().map(|x| x.to_bits()).collect())
}

fn bits(points: &[Vec3]) -> Vec<u64> {
    points.iter().flatten().map(|x| x.to_bits()).collect()
}

fn gap(a: &[Vec3], b: &[Vec3]) -> f64 {
    assert_eq!(a.len(), b.len());
    let pairs = a.iter().zip(b);
    pairs.map(|(x, y)| vec3::norm(vec3::sub(*x, *y))).fold(0.0, f64::max)
}

#[test]
fn c7_at_its_default_the_key_changes_nothing() {
    for compressible in [false, true] {
        let [out, default, once] = ["", DEFAULT, ONCE].map(|k| text(compressible, k));
        let [a, b, c] = [&out, &default, &once].map(|t| case(t));
        assert_eq!(
            a.tree.content_hash(),
            b.tree.content_hash(),
            "C7 compressible {compressible}"
        );
        assert!(!b.to_toml().contains("solves"), "C7 compressible {compressible}");
        let ((p, f), (q, g)) = (after(&out, 5), after(&default, 5));
        assert_eq!((bits(&p), f), (bits(&q), g), "C7 compressible {compressible}");
        assert_ne!(
            a.tree.content_hash(),
            c.tree.content_hash(),
            "C8 compressible {compressible}"
        );
        assert!(c.to_toml().contains(ONCE.trim()), "C8 compressible {compressible}");
    }
}

#[test]
fn c8_once_gives_the_mesh_of_a_solve_at_every_step() {
    for compressible in [false, true] {
        let first = Simulation::new(&case(&text(compressible, ""))).unwrap();
        let first = first.geom.mesh.points().to_vec();
        let ((each, _), (once, _)) = (after(&text(compressible, ""), 5), after(&text(compressible, ONCE), 5));
        let (far, moved) = (gap(&each, &once), gap(&each, &first));
        println!("C8 compressible {compressible}: {:.2e} of {moved:.3e} m", far / moved);
        assert!(moved > 1e-3, "C8 compressible {compressible}: the mesh hardly moves");
        assert!(far <= PLACE * moved, "C8 compressible {compressible}: {far:.3e} m");
        assert_ne!(
            bits(&each),
            bits(&once),
            "C8 compressible {compressible}: nothing reads the key"
        );
    }
}

/// What is said at the key.
fn at_key(text: &str) -> Vec<String> {
    let all = match Case::parse_toml(text) {
        Err(d) => d,
        Ok(c) => c.semantic_errors(),
    };
    all.into_iter().filter(|d| d.path == KEY).map(|d| d.message).collect()
}

#[test]
fn c9_the_key_is_refused_where_one_solve_does_not_hold() {
    const SMOOTHING: &str = "deformation = \"smoothing\"";
    let with = |line: &str, tables: &str, key: &str| {
        let t = text(false, key).replace(SMOOTHING, &format!("{SMOOTHING}\n{line}"));
        format!("{t}\n{tables}")
    };
    let other = |d: &str, key: &str| text(true, key).replace(SMOOTHING, &format!("deformation = \"{d}\""));
    let flap = "[motions.flap]\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\norigin = [0.5, 0.1, 0.0]\ninertia = 0.5\n";
    let by = |method: &str, key: &str| text(true, key).replace("\"laplacian\"", &format!("\"{method}\""));
    let build = |key: &str| {
        [
            ("rigid", other("rigid", key), "= \"smoothing\""),
            ("layering", other("layering", key), "= \"smoothing\""),
            ("remeshing", other("remeshing", key), "= \"smoothing\""),
            ("body", with("motion = \"six_dof\"", "", key), "prescribed motion"),
            (
                "solved motion",
                with("region_motion = \"flap\"", flap, key),
                "prescribed motion",
            ),
            (
                "sliding",
                with("", "[mesh.sliding]\nangular_velocity = 1.0\n", key),
                "[mesh.sliding]",
            ),
            // amendment 3
            ("inverse distance", by("inverse_distance", key), "inverse_volume"),
        ]
    };
    for (id, t, why) in build(ONCE) {
        let said = at_key(&t);
        assert_eq!(said.len(), 1, "C9 {id}: {said:?}");
        assert!(said[0].contains(why), "C9 {id}: {}", said[0]);
    }
    for (id, t, _) in build(DEFAULT) {
        assert!(at_key(&t).is_empty(), "C9 {id}: refused at the default");
    }
    let flap = flap
        .replace("solved", "prescribed")
        .replace("inertia = 0.5", "angle_expression = \"0.1\"");
    for t in [text(false, ONCE), text(true, ONCE), by("inverse_volume", ONCE)] {
        assert!(at_key(&t).is_empty(), "C9: refused where it holds");
    }
    let turned = with("region_motion = \"flap\"", &flap, ONCE);
    assert!(
        at_key(&turned).is_empty(),
        "C9: refused for a prescribed motion of [motions]"
    );
}
