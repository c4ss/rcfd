//! F-1787 (ADR 1843, amendment 7): a ring pressed into a pocket of a softer metal, with pressure on the ring and on the block,
//! uneven cells that do not match and a floor that opens over a part. Y1 to Y4 as in the ADR.

mod flat_section;

use flat_section::{quarter, ring_and_pocket_of, uneven, MM};
use rcfd_fem::contact::{self, ContactOptions, ContactPair, QuadraticContactor, Target};
use rcfd_fem::half_section::{hold_in_section, FlatKind, FlatMesh, LAYER_DEGREES};
use rcfd_fem::nonlinear::NewtonOptions;
use rcfd_fem::recover::{nodal_average, von_mises, IntegrationPointField};
use rcfd_fem::solve::DirectFactor;
use rcfd_fem::{Constraint, Load, Material, SolidMesh, SolidModel};
use std::f64::consts::PI;

const KINDS: [FlatKind; 4] = [FlatKind::Quad8, FlatKind::Tri6, FlatKind::Quad4, FlatKind::Tri3];
const PRESSURE: f64 = 12e6;

/// `value <= limit`, which a value that is no number fails.
fn within(what: &str, value: f64, limit: f64) {
    println!("{what}: {value:.3e} (limit {limit:.1e})");
    assert!(value <= limit, "{what}: {value:e} is not within {limit:e}");
}

fn section(kind: FlatKind) -> FlatMesh {
    let mut flat = ring_and_pocket_of(kind, 2, 1.3, 0.0);
    uneven(&mut flat, 0.12);
    flat
}

/// A steel ring in a block of a metal a third as stiff, held at its foot, under `pressure` from above.
fn model(mesh: SolidMesh, pressure: f64) -> SolidModel {
    let mut m = SolidModel::new(mesh);
    let metal = |e: f64, nu: f64| Material::isotropic_elastic(e, nu, 7800.0, 0.0).unwrap();
    m.add_material("ring.all", metal(200e9, 0.3)).unwrap();
    m.add_material("body.all", metal(70e9, 0.33)).unwrap();
    m.add_constraint(Constraint::displacement("body.foot", 1, 0.0)).unwrap();
    for set in ["ring.top", "body.right"] {
        m.add_load(Load::pressure(set, pressure)).unwrap();
    }
    m
}

fn half(flat: &FlatMesh, pressure: f64) -> SolidModel {
    let mut m = model(flat.turned(1, LAYER_DEGREES).unwrap(), pressure);
    hold_in_section(&mut m);
    m
}

struct Found {
    side: f64,
    floor: f64,
    /// The largest von Mises stress at a node of the fillet.
    fillet: f64,
    /// The share of the points of the floor that are closed.
    closed: f64,
}

/// The contact solve as a case file sets it up; `whole`: how often the model stands for the full body.
fn solved(m: &SolidModel, whole: f64, small: bool, steps: usize) -> rcfd_fem::Result<Found> {
    let mesh = m.mesh();
    let faces = mesh.surface_set("ring.side").unwrap();
    let size = faces.iter().map(|&f| mesh.face_size(f)).sum::<f64>() / faces.len() as f64;
    let options = ContactOptions::new(steps, 1e-6 * size)
        .newton(NewtonOptions::new(1).max_iterations(30))
        .factor(DirectFactor::SupernodalNestedDissection)
        .quadratic_contactor(QuadraticContactor::Mortar)
        .small_sliding(small);
    let penalty = 100.0 * 70e9 / size;
    let pairs = [
        ContactPair::new("ring.side", Target::Surface("body.side".into()), penalty).offset(-0.03 * MM),
        ContactPair::new("ring.bottom", Target::Surface("body.floor".into()), penalty).offset(-1e-7),
    ];
    let r = contact::solve(m, &[], &[], &pairs, &options)?;
    let of = |pair: usize| r.nodes.iter().filter(move |n| n.pair == pair);
    let force = |pair: usize| whole * of(pair).map(|n| n.force).sum::<f64>();
    let field = IntegrationPointField::from_result(m, &r.result)?;
    let nodal = nodal_average(m, &field, field.stress(), Some("body.all"))?;
    let fillet = mesh.node_set("body.fillet").unwrap().iter();
    Ok(Found {
        side: force(0),
        floor: force(1),
        fillet: fillet
            .filter_map(|&n| nodal[n].as_ref())
            .map(von_mises)
            .fold(0.0, f64::max),
        closed: of(1).filter(|n| n.force > 0.0).count() as f64 / of(1).count() as f64,
    })
}

fn whole(m: &SolidModel) -> f64 {
    m.mesh().half_section().unwrap().factor()
}

/// The force of the pressure on the top of the ring: what the floor has to bear without friction.
fn on_ring() -> f64 {
    PRESSURE * PI * (20.0f64.powi(2) - 12.0f64.powi(2)) * MM * MM
}

/// Y1: the solve ends with every kind of cell, and the floor bears the load of the ring.
#[test]
fn y_every_kind_of_cell_ends() {
    for kind in KINDS {
        let m = half(&section(kind), PRESSURE);
        for (small, limit) in [(true, 1e-3), (false, 3e-2)] {
            let f = solved(&m, whole(&m), small, 1).unwrap_or_else(|e| panic!("{kind:?} small {small}: {e}"));
            println!(
                "Y1 {kind:?} small {small}: side {:.1} N, floor {:.1} N, fillet {:.2} MPa, floor closed {:.3}",
                f.side,
                f.floor,
                f.fillet / 1e6,
                f.closed
            );
            within(
                &format!("Y1 {kind:?} small {small} floor"),
                (f.floor / on_ring() - 1.0).abs(),
                limit,
            );
            assert!(f.side > 0.0 && f.fillet > 0.0);
            if kind.quadratic() {
                assert!(f.closed > 0.0 && f.closed < 1.0, "the floor does not open over a part");
            }
        }
    }
}

/// Y2: with small sliding the answer does not depend on the load steps.
#[test]
fn y_ten_load_steps_give_the_same() {
    let m = half(&section(FlatKind::Quad8), PRESSURE);
    let [one, ten] = [1, 10].map(|steps| solved(&m, whole(&m), true, steps).unwrap());
    within("Y2 side", (ten.side / one.side - 1.0).abs(), 1e-4);
    within("Y2 fillet", (ten.fillet / one.fillet - 1.0).abs(), 1e-3);
}

/// Y3: the same section as a quarter in 3D.
#[test]
fn y_as_a_quarter_in_3d() {
    let flat = section(FlatKind::Quad8);
    let m = half(&flat, PRESSURE);
    let found = solved(&m, whole(&m), true, 1).unwrap();
    let cells = flat.element_sets["ring.all"].len();
    let [coarse, fine] = [6, 12].map(|bricks| {
        let mut mesh = quarter(&flat, bricks);
        let (ring, body) = (0..mesh.n_elements()).partition(|e| e % flat.n_elements() < cells);
        mesh.add_element_set("ring.all", ring).unwrap();
        mesh.add_element_set("body.all", body).unwrap();
        let mut m = model(mesh, PRESSURE);
        m.add_constraint(Constraint::displacement("plane_x", 0, 0.0)).unwrap();
        m.add_constraint(Constraint::displacement("plane_z", 2, 0.0)).unwrap();
        solved(&m, 4.0, true, 1).unwrap()
    });
    let mut rows = Vec::new();
    for (what, of, limit) in [
        ("side", (|f: &Found| f.side) as fn(&Found) -> f64, 1e-2),
        ("floor", |f: &Found| f.floor, 1e-2),
        ("fillet", |f: &Found| f.fillet, 3e-2),
    ] {
        let (six, twelve, own) = (of(&coarse), of(&fine), of(&found));
        println!("Y3 {what}: 6 bricks {six:e}, 12 bricks {twelve:e}, half section {own:e}");
        rows.push((format!("Y3 {what}"), (own / twelve - 1.0).abs(), limit));
    }
    for (what, e, limit) in rows {
        within(&what, e, limit);
    }
}

/// Y4: without the pressure nothing holds the ring on the floor, and the message says so.
#[test]
fn y_a_ring_that_nothing_holds_is_named() {
    let m = half(&section(FlatKind::Quad8), 0.0);
    let e = solved(&m, whole(&m), false, 1).err().expect("no answer").to_string();
    println!("Y4 {e}");
    for part in ["pair 1: it opened everywhere", "along the axis", "load that is missing"] {
        assert!(e.contains(part), "'{part}' is not in: {e}");
    }
    assert!(!e.contains("pair 0: it opened"), "{e}");
}
