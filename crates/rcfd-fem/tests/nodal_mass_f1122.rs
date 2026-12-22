//! F-1122 (ADR 1282, P2 and the library's part of R2): the point masses of a model in the mass matrix and in the gravity,
//! centrifugal and Euler loads, and the refusals of the matrices that do not take them. Every value is printed.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::loads::{angular_acceleration_load_vector, nodal_load_vector};
use rcfd_fem::mass::consistent;
use rcfd_fem::rotating::{coriolis_matrix, spin_softening_mass};
use rcfd_fem::{Load, Material, SolidModel};

const MASSES: [(usize, f64); 3] = [(0, 3.0), (7, 0.25), (11, 40.0)];
const AXIS: Vec3 = [0.0, 0.0, 2.0];
const ORIGIN: Vec3 = [0.3, -0.2, 0.1];

fn models() -> (SolidModel, SolidModel) {
    let mesh = hex_box([0.0; 3], [2.0, 1.0, 1.0], [2, 1, 1]).unwrap();
    let mut plain = SolidModel::new(mesh);
    plain
        .add_material("all", Material::isotropic_elastic(1e9, 0.3, 10.0, 0.0).unwrap())
        .unwrap();
    let mut with = plain.clone();
    for (n, m) in MASSES {
        with.add_nodal_mass(n, m).unwrap();
    }
    assert_eq!(with.nodal_masses(), MASSES);
    (plain, with)
}

/// The largest difference of `with - without` from the expected force of each point mass, over the largest expected one.
fn against(name: &str, with: &[f64], without: &[f64], model: &SolidModel, a: impl Fn(Vec3) -> Vec3) {
    let mut expected = vec![0.0; with.len()];
    for (n, m) in MASSES {
        let v = a(model.mesh().nodes()[n]);
        for c in 0..3 {
            expected[3 * n + c] += m * v[c];
        }
    }
    let scale = expected.iter().fold(0.0f64, |s, v| s.max(v.abs()));
    let worst = (0..with.len()).fold(0.0f64, |s, i| s.max((with[i] - without[i] - expected[i]).abs()));
    println!("P2 {name}: {:.3e} (limit <= 1e-12), scale {scale:e}", worst / scale);
    assert!(scale > 0.0 && worst / scale <= 1e-12, "{name}");
}

#[test]
fn p2_the_point_masses_in_the_loads_and_the_mass_matrix() {
    let (plain, with) = models();
    let load = |m: &SolidModel, l: Load| {
        let mut m = m.clone();
        m.add_load(l).unwrap();
        nodal_load_vector(&m, &[]).unwrap()
    };
    let g = [1.0, -9.81, 2.5];
    let l = Load::gravity(g);
    against("gravity", &load(&with, l.clone()), &load(&plain, l), &plain, |_| g);
    let l = Load::centrifugal(AXIS, ORIGIN, 30.0);
    against("centrifugal", &load(&with, l.clone()), &load(&plain, l), &plain, |x| {
        [900.0 * (x[0] - ORIGIN[0]), 900.0 * (x[1] - ORIGIN[1]), 0.0]
    });
    // -a x r with a = z: (r_y, -r_x, 0).
    let euler = |m: &SolidModel| angular_acceleration_load_vector(m, AXIS, ORIGIN).unwrap();
    against("Euler", &euler(&with), &euler(&plain), &plain, |x| {
        [x[1] - ORIGIN[1], -(x[0] - ORIGIN[0]), 0.0]
    });
    let (a, b) = (consistent(&with).unwrap(), consistent(&plain).unwrap());
    assert_eq!((&a.row_ptr, &a.col), (&b.row_ptr, &b.col));
    let mut worst = 0.0f64;
    for i in 0..a.n {
        for k in a.row_ptr[i]..a.row_ptr[i + 1] {
            let m: f64 = MASSES.iter().filter(|(n, _)| *n == i / 3).map(|m| m.1).sum();
            let expected = if a.col[k] == i { m } else { 0.0 };
            worst = worst.max((a.val[k] - b.val[k] - expected).abs() / 40.0);
        }
    }
    println!("P2 mass matrix: {worst:.3e} (limit <= 1e-12)");
    assert!(worst <= 1e-12);
}

#[test]
fn r2_the_matrices_that_do_not_take_point_masses_refuse_them() {
    let (plain, with) = models();
    assert!(spin_softening_mass(&plain, AXIS, None).is_ok() && coriolis_matrix(&plain, AXIS, None).is_ok());
    for e in [
        spin_softening_mass(&with, AXIS, None).unwrap_err(),
        coriolis_matrix(&with, AXIS, None).unwrap_err(),
    ] {
        println!("R2 library: {e}");
        assert!(e.to_string().contains("does not take the nodal masses"));
    }
    let mut m = plain;
    for (n, v) in [(99, 1.0), (0, 0.0), (0, -1.0), (0, f64::NAN)] {
        println!("R2 add_nodal_mass({n}, {v}): {}", m.add_nodal_mass(n, v).unwrap_err());
    }
}
