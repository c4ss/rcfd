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
use rcfd_fem::mat_ortho::FOLLOW_UP;
use rcfd_fem::material::{Axes, MaterialAxes};
use rcfd_fem::modal::ModalOptions;
use rcfd_fem::model::{ElasticSupport, LinearTerm};
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{Constraint, FemError, Load, Material, SolidMesh, SolidModel};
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

const I3: Axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
const AXIS: Vec3 = [0.0, 0.0, 1.0];
const ORIGIN: Vec3 = [0.0; 3];
const E_O: [f64; 3] = [1.4e11, 1.0e10, 1.0e10];
const NU_O: [f64; 3] = [0.3, 0.3, 0.45];
const G_O: [f64; 3] = [5.0e9, 5.0e9, 3.5e9];
const RHO_O: f64 = 1600.0;
const TABLE_T: [f64; 2] = [200.0, 600.0];
const T_REF: f64 = 293.0;
/// The number of sectors of the disc D.
const N: usize = 12;
/// The index of the cyclic constraint in the sector model (after the three clamps).
const J: usize = 3;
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

fn o_columns() -> Vec<(String, Vec<f64>)> {
    vec![
        ("e_1".to_string(), vec![1.4e11, 1.0e11]),
        ("g_12".to_string(), vec![5.0e9, 4.0e9]),
    ]
}

/// `TAB_F` of D8.
fn tab_f() -> Material {
    Material::tabulated(ortho(MaterialAxes::fixed(I3).unwrap()), TABLE_T.to_vec(), o_columns()).unwrap()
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

fn cyclic_refusal(r: &rcfd_fem::Result<()>, variant: &str) -> bool {
    let want = format!("material 0, element set 'all', with the cyclic constraint {J}");
    matches!(r, Err(FemError::NotYetSupported { item: "material", variant: v, location: l, package: p })
        if *v == variant && *l == want && *p == FOLLOW_UP)
}

/// The transformation block TRB of D8 (no cyclic constraint), with the field `T = 293 + 250 x` if `field`.
fn trb(mat: Material, field: bool) -> SolidModel {
    let mut mesh = hex_box([0.0; 3], [1.0, 0.4, 0.25], [5, 2, 1]).unwrap();
    let root: Vec<usize> = mesh.node_set("xmin").unwrap().to_vec();
    let tip: Vec<usize> = mesh.node_set("xmax").unwrap().to_vec();
    mesh.add_node_set("tip", tip).unwrap();
    let t: Vec<f64> = mesh.nodes().iter().map(|x| T_REF + 250.0 * x[0]).collect();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", mat).unwrap();
    m.add_constraint(Constraint::displacement("xmin", 0, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("xmin", 1, 0.0)).unwrap();
    for &n in &root {
        m.add_constraint(Constraint::linear(vec![LinearTerm::new(n, 2, 1.0)], 0.0))
            .unwrap();
    }
    m.add_support(ElasticSupport::nodal_spring("tip", 2, 5.0e7)).unwrap();
    if field {
        m.add_load(Load::temperature(t, T_REF)).unwrap();
    }
    m
}

#[test]
fn r1_r2_refusals_and_models_without_a_cyclic_constraint() {
    let mut ch = Checks::new();
    let cases: Vec<(&str, Material, bool, &str)> = vec![
        (
            "Fixed(I)",
            ortho(MaterialAxes::fixed(I3).unwrap()),
            false,
            "Orthotropic",
        ),
        (
            "tilted (0, 0.1, 1)",
            ortho(cyl(ORIGIN, [0.0, 0.1, 1.0])),
            false,
            "Orthotropic",
        ),
        (
            "tilted (0, 1e-9, 1)",
            ortho(cyl(ORIGIN, [0.0, 1e-9, 1.0])),
            false,
            "Orthotropic",
        ),
        (
            "origin (0.05, 0, 0)",
            ortho(cyl([0.05, 0.0, 0.0], AXIS)),
            false,
            "Orthotropic",
        ),
        (
            "PerElement",
            ortho(MaterialAxes::PerElement(vec![I3; 6])),
            false,
            "Orthotropic",
        ),
        ("Tabulated on Fixed(I)", tab_f(), true, "Tabulated"),
    ];
    for (name, mat, field, variant) in cases {
        let m = sector(mat, field);
        let r = prestressed_modes(&m, &Prestress::uniform(&m, [0.0; 6]).unwrap(), &ModalOptions::new(2)).map(|_| ());
        ch.holds(
            &format!("R1 {name}: prestressed_modes refused"),
            cyclic_refusal(&r, variant),
            &format!("{:?}", r.err()),
        );
    }
    for (name, mat, field) in [
        ("ORTHO Fixed(I)", ortho(MaterialAxes::fixed(I3).unwrap()), false),
        ("TAB_F with its field", tab_f(), true),
    ] {
        let b = trb(mat, field);
        let p = Prestress::uniform(&b, [2.0e8, 0.0, 0.0, 0.0, 0.0, 0.0]).unwrap();
        let r = prestressed_modes(&b, &p, &ModalOptions::new(3));
        ch.holds(
            &format!("R2 TRB {name}: prestressed_modes solves"),
            r.is_ok(),
            &format!("{:?}", r.err()),
        );
    }
    ch.finish();
}

// --------------------------------------------------------------------------------------------------- NC0
