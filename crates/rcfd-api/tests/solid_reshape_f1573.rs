//! F-1573 (ADR 1757): `[mesh.reshape]` in a solid case. Checks S1 and S2 of the registration.

use rcfd_api::solid_case::{run, SolidCase, SolidOutcome};
use rcfd_core::vec3::{norm, sub, Vec3};
use rcfd_fem::SolidMesh;
use std::path::Path;

/// A bar of Tet10 of this length, held at one end and pulled at the other; `table` goes behind `[mesh]`.
fn bar(length: f64, table: &str) -> String {
    format!(
        "title = \"bar\"\n[mesh]\nelement = \"tet10\"\nlengths = [{length:?}, 1.0, 1.0]\ndivisions = [8, 1, 1]\n{table}\
         [materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n[constraints.wall]\nset = \"xmin\"\n\
         components = [\"x\", \"y\", \"z\"]\n[loads.pull]\nkind = \"surface_force\"\nset = \"xmax\"\n\
         force = [1.0e6, 0.0, 2.0e5]\n[solver]\nmethod = \"direct\"\n"
    )
}

/// The end at x = 4 goes out by `value`; the other sides are stretched with it.
fn longer(value: f64) -> String {
    format!(
        "[mesh.reshape]\nsurfaces = [\"xmin\", \"xmax\", \"ymin\", \"ymax\", \"zmin\", \"zmax\"]\n\
         [mesh.reshape.numbers.length]\nvalue = {value:?}\nat = [[1, 0, 0], [1, 1, 0], [1, 0, 1], [1, 1, 1]]\n\
         move = [[1, 0, 0], [1, 0, 0], [1, 0, 0], [1, 0, 0]]\n"
    )
}

/// The end moves and the sides slide.
fn pushed(value: &str) -> String {
    format!(
        "[mesh.reshape]\nsurfaces = [\"xmax\"]\nslide = [\"ymin\", \"ymax\", \"zmin\", \"zmax\"]\n\
         [mesh.reshape.numbers.end]\nvalue = {value}\nat = [[0, 0, 0], [0, 1, 0], [0, 0, 1], [0, 1, 1]]\n\
         move = [[1, 0, 0], [1, 0, 0], [1, 0, 0], [1, 0, 0]]\n"
    )
}

fn parse(text: &str) -> SolidCase {
    SolidCase::parse_toml_in(text, Path::new(".")).unwrap_or_else(|d| panic!("{d:?}\n{text}"))
}

fn mesh(text: &str) -> SolidMesh {
    parse(text).mesh_with_sets().unwrap_or_else(|d| panic!("{d:?}"))
}

fn far(a: &[Vec3], b: &[Vec3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| norm(sub(*a, *b))).fold(0.0, f64::max)
}

/// S1: a bar made longer by its number is the bar meshed at that length.
#[test]
fn s1_a_longer_bar_is_the_bar_of_that_length() {
    let (made, want) = (bar(4.0, &longer(1.0)), bar(5.0, ""));
    let off = far(mesh(&made).nodes(), mesh(&want).nodes()) / 5.0;
    println!("S1: the nodes are off by {off:e} of the length");
    assert!(off <= 1e-12, "S1: places");
    let moves = |text: &str| -> Vec<Vec3> {
        let done = run(parse(text).build().unwrap_or_else(|d| panic!("{d:?}"))).unwrap();
        let SolidOutcome::Static { result, .. } = &done.outcome else {
            panic!("a static case")
        };
        (0..mesh(text).nodes().len())
            .map(|n| std::array::from_fn(|d| result.displacement(n)[d]))
            .collect()
    };
    let (a, b) = (moves(&made), moves(&want));
    let off = far(&a, &b) / b.iter().map(|u| norm(*u)).fold(0.0, f64::max);
    println!("S1: the displacements are off by {off:e} of the largest");
    assert!(off <= 1e-9, "S1: displacements");
}

/// S2: sets live through it, units are read, numbers of 0 change no bit, and a cell that is turned over is refused with the
/// share that works.
#[test]
fn s2_sets_and_refusals_of_a_solid_case() {
    let boxed = "[node_sets.half]\nby = \"box\"\nbox_min = [2.0, -1.0, -1.0]\nbox_max = [9.0, 2.0, 2.0]\n";
    let case = |table: &str| format!("{}{boxed}", bar(4.0, table));
    let first = mesh(&case(""));
    let same = mesh(&case(&pushed("0.0")));
    let bits = |m: &SolidMesh| m.nodes().iter().flatten().map(|x| x.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&first), bits(&same), "S2: numbers of 0");
    let new = mesh(&case(&pushed("\"500 mm\"")));
    assert!(far(first.nodes(), new.nodes()) >= 0.499999, "S2: the end moved");
    let end = |m: &SolidMesh| m.nodes().iter().map(|p| p[0]).fold(0.0, f64::max);
    assert!((end(&new) - 4.5).abs() <= 1e-12);
    assert_eq!(
        first.node_set("half"),
        new.node_set("half"),
        "S2: the box selects before the move"
    );
    for s in first.surface_set_names() {
        assert_eq!(first.surface_set(s), new.surface_set(s), "S2: {s}");
    }
    for (p, q) in first.nodes().iter().zip(new.nodes()).filter(|(p, _)| p[0] == 0.0) {
        assert_eq!(p.map(f64::to_bits), q.map(f64::to_bits), "S2: the held end stays");
    }
    let refused = |table: &str| parse(&case(table)).mesh_with_sets().unwrap_err();
    // the bar is 4 long: past two thirds of this move the end is behind the wall
    let e = refused(&pushed("-6.0"));
    println!("S2: {}", e[0].message);
    assert_eq!(e[0].path, "mesh.reshape.numbers");
    let message = &e[0].message;
    assert!(
        message.contains("it is turned over") && message.contains("spoils cell"),
        "{message}"
    );
    let at = message.find("still works is ").unwrap() + "still works is ".len();
    let share: f64 = message[at..at + 5].parse().unwrap();
    assert!((0.5..0.667).contains(&share), "S2: {share}");
    assert!(parse(&case(&pushed(&format!("{:?}", -6.0 * 0.999 * share))))
        .mesh_with_sets()
        .is_ok());
    let e = refused(&pushed("0.5").replace("\"ymax\", ", ""));
    assert_eq!(e[0].path, "mesh.reshape.slide", "{e:?}");
    assert!(e[0].message.contains("the surface set 'ymax', which stays"), "{e:?}");
    let e = refused(&pushed("0.5").replace("[\"xmax\"]", "[\"end\"]"));
    assert_eq!(e[0].path, "mesh.reshape.surfaces");
    assert!(e[0].message.contains("surface set 'end' does not exist"), "{e:?}");
    let e = SolidCase::parse_toml_in(
        &case(&pushed("0.5").replace("at = [[0, 0, 0], ", "at = [")),
        Path::new("."),
    );
    assert_eq!(e.unwrap_err()[0].path, "mesh.reshape.numbers.end.move");
}
