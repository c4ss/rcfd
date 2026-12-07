//! F-547 (ADR 0465): the pre-stressed modes on the transformation with a cyclic constraint and the orthotropic or the
//! tabulated material of ADR 0452. Checks P1, P1t, P2 (the index-0 pre-stressed modes of a sector against the harmonic-0
//! modes of the full rotor), A1, A2 (axes variants inside the coincidence test), R1 (other axes refused by name), R2 (no
//! cyclic constraint: the check does not refuse) and the negative controls NC0 (the record of the gap on the base), NC1,
//! NC2 of the registration.

mod common;
use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::geometric::{prestressed_modes, Prestress};
use rcfd_fem::hex20::upgrade_to_hex20_mapped;
use rcfd_fem::material::MaterialAxes;
use rcfd_fem::modal::ModalOptions;
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{Constraint, Load, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use std::f64::consts::PI;

struct Checks {
    failed: Vec<String>,
}

impl Checks {
    fn new() -> Checks {
        Checks { failed: Vec::new() }
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {} ({detail})", if ok { "holds" } else { "FAILS" });
        if !ok {
            self.failed.push(format!("{name}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.failed.is_empty(), "failed: {:?}", self.failed);
    }
}

const AXIS: Vec3 = [0.0, 0.0, 1.0];
const ORIGIN: Vec3 = [0.0; 3];
const E_O: [f64; 3] = [1.4e11, 1.0e10, 1.0e10];
const NU_O: [f64; 3] = [0.3, 0.3, 0.45];
const G_O: [f64; 3] = [5.0e9, 5.0e9, 3.5e9];
const RHO_O: f64 = 1600.0;
const T_REF: f64 = 293.0;
/// The number of sectors of the disc D.
const N: usize = 12;
/// The speed of the centrifugal pre-stress `CEN` (arithmetic 4), rad/s.
const OMEGA: f64 = 680.0;

// ------------------------------------------------------------------------------------------------------------ materials

fn cyl(origin: Vec3, axis: Vec3) -> MaterialAxes {
    MaterialAxes::cylindrical(origin, axis).unwrap()
}

fn ortho(axes: MaterialAxes) -> Material {
    Material::orthotropic(E_O, NU_O, G_O, RHO_O, [0.0; 3], axes).unwrap()
}

/// `ORTHO_C` of D8.
fn ortho_c() -> Material {
    ortho(cyl(ORIGIN, AXIS))
}

// ------------------------------------------------------------------------------------------------------------ models

fn mesh_d() -> SolidMesh {
    let a = 2.0 * PI / N as f64;
    let b = hex_box([0.25, 0.0, -0.1], [0.75, a, 0.2], [3, 2, 1]).unwrap();
    upgrade_to_hex20_mapped(&b, |p| [p[0] * p[1].cos(), p[0] * p[1].sin(), p[2]])
        .unwrap()
        .0
}

/// The field of `TAB_O`: `T = 293 + 250 (r - 0.25)/0.75 + 200 z`.
fn field_value(x: Vec3) -> f64 {
    T_REF + 250.0 * ((x[0] * x[0] + x[1] * x[1]).sqrt() - 0.25) / 0.75 + 200.0 * x[2]
}

fn clamp(m: &mut SolidModel) {
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
}

/// The sector D with `mat` on `"all"`, `xmin` clamped, the cyclic constraint (index `J`) and, with `field`, the field.
fn sector(mat: Material, field: bool) -> SolidModel {
    let mesh = mesh_d();
    let t: Vec<f64> = mesh.nodes().iter().map(|&x| field_value(x)).collect();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", mat).unwrap();
    clamp(&mut m);
    m.add_constraint(Constraint::cyclic("ymin", "ymax", AXIS, ORIGIN, N))
        .unwrap();
    if field {
        m.add_load(Load::temperature(t, T_REF)).unwrap();
    }
    m
}

/// `CEN` of D8: the pre-stress of the static solve of `m` with the centrifugal load at `OMEGA` about the cyclic axis.
fn cen(m: &SolidModel) -> Prestress {
    let mut c = m.clone();
    c.add_load(Load::centrifugal(AXIS, ORIGIN, OMEGA)).unwrap();
    let r = solve_static(&c, &StaticOptions::default()).unwrap();
    Prestress::from_static(&c, &r).unwrap()
}

fn opts(n: usize) -> ModalOptions {
    ModalOptions::new(n)
        .residual_test(ResidualTest::Backward)
        .tolerance(1e-12)
}

fn same(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x == y)
}

// ------------------------------------------------------------------------------------------------- the procedure of D6

// --------------------------------------------------------------------------------------------------- P1, P1t, NC1, NC2

// --------------------------------------------------------------------------------------------------- P2

// --------------------------------------------------------------------------------------------------- A1, A2

#[test]
fn a1_a2_axes_variants_inside_the_test() {
    let mut ch = Checks::new();
    let base = sector(ortho_c(), false);
    let p = cen(&base);
    let r0 = prestressed_modes(&base, &p, &opts(3)).unwrap();
    for (name, axes) in [
        ("axis (0, 0, -1)", cyl(ORIGIN, [0.0, 0.0, -1.0])),
        ("origin (0, 0, 0.3)", cyl([0.0, 0.0, 0.3], AXIS)),
    ] {
        let v = sector(ortho(axes), false);
        match prestressed_modes(&v, &p, &opts(3)) {
            Ok(r) => {
                let modes_same =
                    r.modes.len() == r0.modes.len() && r.modes.iter().zip(&r0.modes).all(|(x, y)| same(x, y));
                ch.holds(
                    &format!("A1 {name}"),
                    same(&r.eigenvalues, &r0.eigenvalues) && modes_same,
                    "eigenvalues and modes equal as numbers",
                );
            }
            Err(e) => ch.holds(&format!("A1 {name}"), false, &format!("{e:?}")),
        }
    }
    let t = sector(ortho(cyl(ORIGIN, [0.0, 1e-11, 1.0])), false);
    let r = prestressed_modes(&t, &p, &opts(3));
    ch.holds("A2 axis (0, 1e-11, 1) solves", r.is_ok(), &format!("{:?}", r.err()));
    ch.finish();
}

// --------------------------------------------------------------------------------------------------- R1, R2

// --------------------------------------------------------------------------------------------------- NC0
