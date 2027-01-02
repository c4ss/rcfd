//! F-1573 (ADR 1757): `rcfd_mesh::morph`, the displacement fields (P1 and the lattice) and the search for a move that
//! works on a mesh small enough to know the answer.

use rcfd_core::vec3::{norm, sub, Vec3};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::morph::{edges_of, settle, Field, FlowCells};
use rcfd_mesh::reshape::Hold;
use rcfd_mesh::Mesh;

/// P1: the points method takes the given displacement at each place, adds up what is given twice, and is 0 beyond.
#[test]
fn p1_the_points_method_takes_the_given_displacements() {
    let places = [[0.0, 0.0, 0.0], [0.3, 0.1, 0.0], [0.0, 0.5, 0.2], [0.35, 0.1, 0.05]];
    let moves = [[0.1, 0.0, 0.0], [0.0, -0.2, 0.05], [0.02, 0.03, 0.0], [0.0, 0.0, 0.1]];
    let mut given: Vec<(Vec3, Vec3)> = places.into_iter().zip(moves).collect();
    given.push((places[2], [0.0, 0.0, 0.4]));
    let field = Field::points(0.8, &given).unwrap();
    for (p, m) in places.iter().zip(moves) {
        let want = if *p == places[2] { [0.02, 0.03, 0.4] } else { m };
        let off = norm(sub(field.at(*p).unwrap(), want)) / norm(want);
        println!("P1: at {p:?} off by {off:e}");
        assert!(off <= 1e-12);
    }
    for far in [[-0.81, 0.0, 0.0], [0.0, 1.4, 0.2], [3.0, 3.0, 3.0]] {
        assert_eq!(field.at(far), Some([0.0; 3]), "P1: {far:?} lies beyond every place");
    }
    let close = [([0.0; 3], [1.0; 3]), ([1e-9, 0.0, 0.0], [0.0; 3])];
    let e = Field::points(1.0, &close).unwrap_err().to_string();
    assert!(e.contains("too near another one"), "{e}");
}

/// D2: with two control points along each axis the lattice is linear along each, and it ends at its box.
#[test]
fn the_lattice_is_linear_between_two_control_points() {
    let (lo, hi) = ([-1.0, 0.0, 2.0], [1.0, 3.0, 4.0]);
    let mut given = Vec::new();
    for i in 0..8usize {
        let at = [i & 1, i >> 1 & 1, i >> 2];
        let p: Vec3 = std::array::from_fn(|d| if at[d] == 0 { lo[d] } else { hi[d] });
        given.push((at, [0.2 * p[0] + 0.1 * p[1], -0.3 * p[1], 0.05 * p[0] + 0.4 * p[2]]));
    }
    let field = Field::lattice(lo, hi, [2, 2, 2], &given).unwrap();
    for p in [[0.0, 1.0, 3.0], [0.7, 2.9, 2.1], [-1.0, 0.0, 4.0]] {
        let want = [0.2 * p[0] + 0.1 * p[1], -0.3 * p[1], 0.05 * p[0] + 0.4 * p[2]];
        assert!(norm(sub(field.at(p).unwrap(), want)) <= 1e-14, "{p:?}");
    }
    assert_eq!(field.at([1.01, 1.0, 3.0]), None);
    assert!(
        Field::lattice(lo, hi, [2, 2, 1], &given).is_err(),
        "a point outside the lattice"
    );
}

fn column() -> Mesh {
    box_mesh([1, 1, 4], [1.0, 1.0, 1.0], [Grading::Uniform; 3]).unwrap()
}

/// Moves the top of a column of four cells down by `down` while its bottom stays and its sides slide.
fn press(mesh: &Mesh, down: f64) -> Result<Vec<Vec3>, f64> {
    let z = |i: usize| mesh.points()[i][2];
    let n = mesh.n_points();
    let hold = |i: usize| {
        if z(i) == 0.0 {
            Hold::Fixed
        } else {
            Hold::Line([0.0, 0.0, 1.0])
        }
    };
    let hold: Vec<Hold> = (0..n).map(hold).collect();
    let top: Vec<(usize, Vec3)> = (0..n)
        .filter(|&i| z(i) > 0.999)
        .map(|i| (i, [0.0, 0.0, -down]))
        .collect();
    let r = settle(mesh.points(), &edges_of(mesh), &hold, &top, &FlowCells::new(mesh)).unwrap();
    r.map(|s| s.points).map_err(|no| no.share)
}

/// A column can be pressed flat but not further, whatever the size of the move; the bits are the same each time (B1).
#[test]
fn a_column_is_pressed_until_nothing_is_left() {
    let mesh = column();
    let half = press(&mesh, 0.5).unwrap();
    for (p, q) in mesh.points().iter().zip(&half) {
        assert!(
            (q[2] - 0.5 * p[2]).abs() <= 1e-10,
            "every cell gives its half: {p:?} {q:?}"
        );
        assert_eq!([p[0], p[1]], [q[0], q[1]]);
    }
    assert_eq!(half, press(&mesh, 0.5).unwrap());
    for down in [1.5, 4.0, 40.0] {
        let share = press(&mesh, down).unwrap_err();
        println!("pressed by {down}: {share} works");
        assert!(
            share * down <= 1.0 && (share + 0.0021) * down >= 0.999,
            "{share} of {down}"
        );
        assert!(share == 0.0 || press(&mesh, 0.999 * share * down).is_ok());
    }
}
