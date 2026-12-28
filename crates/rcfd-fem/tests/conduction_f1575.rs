//! F-1575 (ADR 1669): steady heat conduction in the library. S2: a slab with a flux and a film; J1: two blocks in series
//! whose nodes do not meet at the joint; C2: heat in and out; X1: what `conduction` refuses. Every value is printed.

use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::conduction::{Boundary, Conduction, ConductionResult, Conductivity, HeatContact};
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::SolidMesh;

struct Checks(Vec<String>);

impl Checks {
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{name}: {value:.3e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name}: {value:.3e}"));
        }
    }
    fn balance(&mut self, name: &str, r: &ConductionResult) {
        self.at_most(name, (r.heat_in() - r.heat_out()).abs() / r.heat_in(), 1e-10);
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

/// The largest difference of the nodal temperatures to `exact(x)`, over `span`.
fn far(mesh: &SolidMesh, r: &ConductionResult, exact: impl Fn(usize, f64) -> f64, span: f64) -> f64 {
    let nodes = mesh.nodes().iter().zip(&r.temperature).enumerate();
    nodes.fold(0.0, |m, (n, (p, t))| m.max((t - exact(n, p[0])).abs() / span))
}

fn constant(set: &str, k: f64) -> (String, Conductivity) {
    (set.to_string(), Conductivity::constant(k).unwrap())
}

const FILM: Boundary = Boundary::Film {
    coefficient: 400.0,
    gas_temperature: 320.0,
};

#[test]
fn s2_c2_a_slab_with_a_flux_and_a_film() {
    let mut c = Checks(Vec::new());
    let (l, k, q) = (0.1, 25.0, 4.0e4);
    let size = ([0.0; 3], [l, 0.04, 0.03], [5, 2, 2]);
    let (h, gas) = (400.0, 320.0);
    let tet = tet_box(size.0, size.1, size.2).unwrap();
    for (name, mesh) in [
        ("Hex8", hex_box(size.0, size.1, size.2).unwrap()),
        ("Tet4", tet.clone()),
        ("Tet10", upgrade_to_tet10(&tet).unwrap().0),
    ] {
        let heat = Conduction {
            conductivity: vec![constant("all", k)],
            boundaries: vec![("xmin".into(), Boundary::Flux(q)), ("xmax".into(), FILM)],
            contacts: Vec::new(),
        };
        let r = heat.solve(&mesh).unwrap();
        let exact = |_, x: f64| gas + q / h + q * (l - x) / k;
        c.at_most(&format!("S2 {name}"), far(&mesh, &r, exact, q / h + q * l / k), 1e-9);
        c.at_most(
            &format!("S2 {name} heat"),
            (r.heat[0] - q * 0.04 * 0.03).abs() / r.heat[0],
            1e-9,
        );
        c.balance(&format!("C2 {name}"), &r);
    }
    c.finish();
}

/// Two blocks of 0.05 m in x with 8 x 8 and 3 x 3 cells on the joint.
fn two_blocks() -> SolidMesh {
    let left = hex_box([0.0; 3], [0.05, 0.04, 0.04], [4, 8, 8]).unwrap();
    let right = hex_box([0.05, 0.0, 0.0], [0.05, 0.04, 0.04], [4, 3, 3]).unwrap();
    assemble_parts(&[("a", &left), ("b", &right)]).unwrap()
}

fn joined(resistance: f64) -> Conduction {
    Conduction {
        conductivity: vec![constant("a.all", 15.0), constant("b.all", 45.0)],
        boundaries: vec![
            ("a.xmin".into(), Boundary::Temperature(600.0)),
            ("b.xmax".into(), Boundary::Temperature(300.0)),
        ],
        contacts: vec![HeatContact {
            first: "a.xmax".into(),
            second: "b.xmin".into(),
            resistance,
        }],
    }
}

#[test]
fn j1_c2_two_blocks_whose_nodes_do_not_meet() {
    let mut c = Checks(Vec::new());
    let (mesh, rc) = (two_blocks(), 1e-3);
    let r = joined(rc).solve(&mesh).unwrap();
    let q = 300.0 / (0.05 / 15.0 + rc + 0.05 / 45.0);
    let of_a = mesh.node_set("a.all").unwrap();
    let exact = |n: usize, x: f64| match of_a.contains(&n) {
        true => 600.0 - q * x / 15.0,
        false => 300.0 + q * (0.1 - x) / 45.0,
    };
    c.at_most("J1 temperature", far(&mesh, &r, exact, 300.0), 0.005);
    let heat = q * 0.04 * 0.04;
    c.at_most("J1 heat", (r.heat[0] - heat).abs() / heat, 0.005);
    c.at_most(
        "C2 across the joint",
        (r.contact_heat[0] - r.heat[0]).abs() / heat,
        1e-10,
    );
    c.balance("C2 J1", &r);
    c.finish();
}

#[test]
fn x1_what_the_library_refuses() {
    let mesh = two_blocks();
    let base = joined(1e-3);
    let with = |f: &dyn Fn(&mut Conduction)| {
        let mut h = base.clone();
        f(&mut h);
        h
    };
    let rows = [
        (
            "level is free",
            with(&|h| {
                h.contacts.clear();
                h.boundaries[1].1 = Boundary::Flux(1.0);
            }),
        ),
        (
            "level is free",
            with(&|h| h.boundaries.iter_mut().for_each(|b| b.1 = Boundary::Flux(1.0))),
        ),
        ("has no conductivity", with(&|h| h.conductivity.truncate(1))),
        (
            "two conductivities",
            with(&|h| h.conductivity.push(constant("a.all", 1.0))),
        ),
        (
            "two given temperatures",
            with(&|h| h.boundaries.push(("a.ymin".into(), Boundary::Temperature(1.0)))),
        ),
        ("is farther than", with(&|h| h.contacts[0].second = "b.xmax".into())),
        ("is on both surfaces", with(&|h| h.contacts[0].second = "a.ymin".into())),
        ("resistance", with(&|h| h.contacts[0].resistance = 0.0)),
        ("nowhere", with(&|h| h.boundaries[0].0 = "nowhere".into())),
        (
            "outside the table",
            with(&|h| h.conductivity[0].1 = Conductivity::table(vec![400.0, 500.0], vec![15.0, 15.0]).unwrap()),
        ),
    ];
    let mut missed = 0;
    for (what, heat) in rows {
        let said = heat.solve(&mesh).map_or_else(|e| e.to_string(), |_| "accepted".into());
        println!("X1 {what}: {said}");
        missed += usize::from(!said.contains(what));
    }
    for k in [
        Conductivity::constant(0.0),
        Conductivity::table(vec![1.0, 1.0], vec![1.0, 1.0]),
        Conductivity::table(vec![1.0, 2.0], vec![1.0]),
        Conductivity::table(vec![1.0, 2.0], vec![1.0, -1.0]),
    ] {
        missed += usize::from(k.is_ok());
    }
    assert_eq!(missed, 0);
}
