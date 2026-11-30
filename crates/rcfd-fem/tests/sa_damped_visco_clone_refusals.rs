//! F-1015 (ADR 0913): the damped modes at a reference frequency refuse, each by its key, a viscoelastic material beside a
//! Beam2 block (RB), beside an orthotropic material on another set (RO) and beside a tabulated material on another set
//! (RT), as the clone check of ADR 0495 D1 does on main; the controls NC1 to NC4 of the registration. Each row is printed
//! with `met` or `MISSED`; the test fails at its end if any row missed. The `Checks` form and the material of rod B are
//! copied from `sa_damped_visco.rs` (ADR 0495), which is not touched.

use rcfd_fem::builders::hex_box;
use rcfd_fem::damped::{damped_modes, DampedModes, DampedOptions};
use rcfd_fem::material::{MaterialAxes, PronyTerm};
use rcfd_fem::{BeamSection, BlockProperty, Constraint, ElementKind, FemError, Material, SolidMesh, SolidModel};
use std::f64::consts::PI;

/// A list of rows; every row is printed, the test fails at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

/// The key of a refusal of `check_elements` (ADR 0913): item, variant, location and package, each compared for equality.
struct Key {
    item: &'static str,
    variant: &'static str,
    location: &'static str,
    package: &'static str,
}

/// Whether `r` is the refusal `key`, with the printed outcome.
fn refused_by(r: &rcfd_fem::Result<DampedModes>, key: &Key) -> (bool, String) {
    match r {
        Err(
            e @ FemError::NotYetSupported {
                item,
                variant,
                location,
                package,
            },
        ) => (
            *item == key.item && *variant == key.variant && location == key.location && *package == key.package,
            format!("refused: {e}"),
        ),
        Err(e) => (false, format!("refused by another error: {e}")),
        Ok(d) => (false, format!("accepted, {} roots", d.modes.len())),
    }
}

/// Whether `r` is accepted with at least one root, every root finite.
fn accepted(r: &rcfd_fem::Result<DampedModes>) -> (bool, String) {
    match r {
        Ok(d) => {
            let finite = d
                .modes
                .iter()
                .all(|m| m.eigenvalue.re.is_finite() && m.eigenvalue.im.is_finite());
            (
                !d.modes.is_empty() && finite,
                format!("accepted, {} roots, finite {finite}", d.modes.len()),
            )
        }
        Err(e) => (false, format!("refused: {e}")),
    }
}

// ------------------------------------------------------------------------------------------------- the material V

const L: f64 = 1.0;
const B: f64 = 0.05;
const RHO: f64 = 1200.0;
const E0: f64 = 2.0e9;
const G_B: f64 = 0.15;
const K_B: f64 = 0.05;
const NU_B: f64 = 0.3;

fn base() -> Material {
    Material::isotropic_elastic(E0, NU_B, RHO, 0.0).unwrap()
}

/// Rod B's `omega_c` of `sa_damped_visco.rs`: the first resonance of the clamped-free rod with the storage modulus at
/// `omega tau = 1` (ADR 0491 arithmetic 3).
fn omega_c() -> f64 {
    let g0 = E0 / (2.0 * (1.0 + NU_B));
    let k0 = E0 / (3.0 * (1.0 - 2.0 * NU_B));
    let stored = k0 * (1.0 - K_B / 2.0) + 4.0 / 3.0 * g0 * (1.0 - G_B / 2.0);
    PI / (2.0 * L) * (stored / RHO).sqrt()
}

/// V: rod B's standard solid, `tau = 1/omega_c`, no shift.
fn visco() -> Material {
    Material::viscoelastic(base(), vec![PronyTerm::new(G_B, K_B, 1.0 / omega_c()).unwrap()], None).unwrap()
}

fn orthotropic() -> Material {
    Material::orthotropic(
        [1.4e11, 1.0e10, 1.0e10],
        [0.3, 0.3, 0.45],
        [5.0e9, 5.0e9, 3.5e9],
        1600.0,
        [0.0; 3],
        MaterialAxes::fixed([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]).unwrap(),
    )
    .unwrap()
}

fn tabulated() -> Material {
    Material::tabulated(base(), vec![293.0, 693.0], vec![("e".to_string(), vec![E0, E0])]).unwrap()
}

fn options() -> DampedOptions {
    DampedOptions::new(2).viscoelastic_reference(omega_c(), None)
}

fn hold_xmin(m: &mut SolidModel) {
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
}

/// The solid with sets `left` (elements 0, 1) and `right` (2, 3) carrying the two materials, `xmin` held.
fn two_sets(left: Material, right: Material) -> SolidModel {
    let mut mesh = hex_box([0.0; 3], [L, B, B], [4, 1, 1]).unwrap();
    mesh.add_element_set("left", vec![0, 1]).unwrap();
    mesh.add_element_set("right", vec![2, 3]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("left", left).unwrap();
    m.add_material("right", right).unwrap();
    hold_xmin(&mut m);
    m
}

/// M-N2: the solid alone, `all` carrying V.
fn solid_alone() -> SolidModel {
    let mesh = hex_box([0.0; 3], [L, B, B], [4, 1, 1]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", visco()).unwrap();
    hold_xmin(&mut m);
    m
}

/// M-B: the solid as block 0 (set `solid`, V) and two Beam2 elements on three nodes of their own as block 1 (set `beam`,
/// V's base), the beam's first node held in its six components.
fn with_beam() -> SolidModel {
    let solid = hex_box([0.0; 3], [L, B, B], [4, 1, 1]).unwrap();
    let nh = solid.nodes().len();
    let mut nodes = solid.nodes().to_vec();
    nodes.extend_from_slice(&[[2.0, 0.0, 0.0], [2.5, 0.0, 0.0], [3.0, 0.0, 0.0]]);
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(ElementKind::Hex8, solid.blocks()[0].connectivity().to_vec())
        .unwrap();
    mesh.add_block(ElementKind::Beam2, vec![nh, nh + 1, nh + 1, nh + 2])
        .unwrap();
    let section = BeamSection::new(0.012, 3e-6, 5e-6, 4e-6, 0.85, 0.75).unwrap();
    mesh.set_block_property(1, BlockProperty::beam(section, [0.0, 0.0, 1.0]).unwrap())
        .unwrap();
    mesh.add_node_set("xmin", solid.node_set("xmin").unwrap().to_vec())
        .unwrap();
    mesh.add_node_set("beam_root", vec![nh]).unwrap();
    mesh.add_element_set("solid", vec![0, 1, 2, 3]).unwrap();
    mesh.add_element_set("beam", vec![4, 5]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("solid", visco()).unwrap();
    m.add_material("beam", base()).unwrap();
    hold_xmin(&mut m);
    for c in 0..6 {
        m.add_constraint(Constraint::displacement("beam_root", c, 0.0)).unwrap();
    }
    m
}

const KEY_B: Key = Key {
    item: "element kind",
    variant: "Beam2",
    location: "block 1",
    package: rcfd_fem::beam::FOLLOW_UP,
};

const KEY_O: Key = Key {
    item: "material",
    variant: "Orthotropic",
    location: "material 1, element set 'right'",
    package: rcfd_fem::mat_ortho::FOLLOW_UP,
};

const KEY_T: Key = Key {
    item: "material",
    variant: "Tabulated",
    location: "material 1, element set 'right'",
    package: rcfd_fem::mat_ortho::FOLLOW_UP,
};

#[test]
fn f1015_clone_refusals() {
    let mut c = Checks::new();
    let opt = options();

    // RB (c1)
    let rb = damped_modes(&with_beam(), &opt);
    let (ok, msg) = refused_by(&rb, &KEY_B);
    c.holds("RB Beam2 block beside a viscoelastic material", ok, &msg);

    // RO (c2)
    let ro = damped_modes(&two_sets(visco(), orthotropic()), &opt);
    let (ok, msg) = refused_by(&ro, &KEY_O);
    c.holds("RO orthotropic material on another set", ok, &msg);

    // RT (c3)
    let rt = damped_modes(&two_sets(visco(), tabulated()), &opt);
    let (ok, msg) = refused_by(&rt, &KEY_T);
    c.holds("RT tabulated material on another set", ok, &msg);

    // NC1, NC2: the same models without the block or material the rows name are accepted.
    let (ok, msg) = accepted(&damped_modes(&two_sets(visco(), base()), &opt));
    c.holds("NC1 isotropic material on the other set", ok, &msg);
    let (ok, msg) = accepted(&damped_modes(&solid_alone(), &opt));
    c.holds("NC2 the solid without the Beam2 block", ok, &msg);

    // NC3, NC4: the key comparison tells keys apart.
    let wrong_b = Key {
        package: rcfd_fem::mat_ortho::FOLLOW_UP,
        ..KEY_B
    };
    let (matched, msg) = refused_by(&rb, &wrong_b);
    c.holds("NC3 RB against a wrong package (expected false)", !matched, &msg);
    let (matched, msg) = refused_by(&ro, &KEY_T);
    c.holds("NC4 RO against RT's key (expected false)", !matched, &msg);

    c.finish();
}
