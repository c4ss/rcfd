//! F-1699 (ADR 1784): with small sliding a node of the first surface that lies beyond the outline of the second bears what of its
//! area lies opposite. O1, O2: an elastic block, held against sideways motion, under a rigid one that overhangs it; the closed
//! form is `E d / H` at every node. O3: a common rotation presses nothing. O4: friction. O5: the areas. O6: two elastic
//! blocks: a thin sliver at the outline neither takes a large pressure nor hinders the solve.

use rcfd_fem::builders::{hex_box, tet_box};
use rcfd_fem::contact::{self, ContactNode, ContactOptions, ContactPair, ContactSet, Target};
use rcfd_fem::nonlinear::NewtonOptions;
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::{Constraint, Material, SolidMesh, SolidModel};

struct Checks(Vec<String>);

impl Checks {
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{name}: {value:.3e} (limit <= {limit:.0e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name}: {value:.3e}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

const CELLS: usize = 5;
const HEIGHT: f64 = 2.0;
const YOUNG: f64 = 2.0e11;
const DOWN: f64 = 1.0e-4;
const PRESSURE: f64 = YOUNG * DOWN / HEIGHT;

#[derive(Clone, Copy)]
struct Blocks {
    hex: bool,
    /// How far the upper block goes beyond the lower one at `x = 5` and `y = 5`, in its own cells.
    beyond: [f64; 2],
    /// The cells of the upper block over those of the lower one.
    size: f64,
    /// The nodes of both surfaces moved sideways, so that no face is a parallelogram.
    bent: bool,
    friction: f64,
    /// The upper block moves so far along x, m.
    aside: f64,
    /// Both blocks give, held at their outer faces.
    elastic: bool,
}

impl Blocks {
    fn new(hex: bool, beyond: [f64; 2]) -> Blocks {
        Blocks {
            hex,
            beyond,
            size: 1.0,
            bent: false,
            friction: 0.0,
            aside: 0.0,
            elastic: false,
        }
    }

    fn mesh(&self) -> SolidMesh {
        let block = |o: [f64; 3], l: [f64; 3], d: [usize; 3]| {
            let mesh = if self.hex { hex_box(o, l, d) } else { tet_box(o, l, d) }.unwrap();
            if !self.bent {
                return mesh;
            }
            let step = l[0] / d[0] as f64;
            // the outlines stay straight
            let bend = |x: &[f64; 3]| {
                let [a, b] = [0, 1].map(|c| (x[c] - o[c]) / l[c]);
                let wave = 0.25 * step * (7.0 * a).sin() * (5.0 * b).cos();
                let fade = 16.0 * a * (1.0 - a) * b * (1.0 - b);
                [x[0] + wave * fade, x[1] - 0.7 * wave * fade, x[2]]
            };
            let mut moved = SolidMesh::new(mesh.nodes().iter().map(bend).collect()).unwrap();
            for b in mesh.blocks() {
                moved.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
            }
            for set in ["zmin", "zmax"] {
                moved
                    .add_surface_set(set, mesh.surface_set(set).unwrap().to_vec())
                    .unwrap();
                moved.add_node_set(set, mesh.node_set(set).unwrap().to_vec()).unwrap();
            }
            moved
        };
        let n = CELLS;
        let lower = block([0.0; 3], [n as f64, n as f64, HEIGHT], [n, n, 2]);
        // one cell more than needed, so that the other two sides hang over as well
        let m = (n as f64 / self.size).ceil() as usize + 1;
        let l = m as f64 * self.size;
        let from = self.beyond.map(|s| n as f64 + s * self.size - l);
        let upper = block([from[0], from[1], HEIGHT], [l, l, 1.0], [m, m, 1]);
        let mut mesh = assemble_parts(&[("low", &lower), ("up", &upper)]).unwrap();
        let split = lower.nodes().len();
        mesh.add_element_set("every", (0..mesh.n_elements()).collect()).unwrap();
        mesh.add_node_set("lower", (0..split).collect()).unwrap();
        mesh.add_node_set("upper", (split..mesh.nodes().len()).collect())
            .unwrap();
        mesh
    }

    fn model(&self) -> SolidModel {
        let mut model = SolidModel::new(self.mesh());
        let poisson = if self.elastic { 0.3 } else { 0.0 };
        let steel = Material::isotropic_elastic(YOUNG, poisson, 0.0, 0.0).unwrap();
        model.add_material("every", steel).unwrap();
        let (lower, upper) = if self.elastic {
            ("low.zmin", "up.zmax")
        } else {
            ("lower", "upper")
        };
        for (set, k, value) in [
            (lower, 0, 0.0),
            (lower, 1, 0.0),
            ("low.zmin", 2, 0.0),
            (upper, 0, self.aside),
            (upper, 1, 0.0),
            (upper, 2, -DOWN),
        ] {
            model.add_constraint(Constraint::displacement(set, k, value)).unwrap();
        }
        model
    }

    fn pair(&self) -> ContactPair {
        ContactPair::new("up.zmin", Target::Surface("low.zmax".into()), 100.0 * YOUNG).friction(self.friction)
    }

    fn solve(&self) -> contact::ContactResult {
        contact::solve(&self.model(), &[], &[], &[self.pair()], &options()).unwrap()
    }
}

fn options() -> ContactOptions {
    ContactOptions::new(1, 1e-8)
        .small_sliding(true)
        .newton(NewtonOptions::new(1).max_iterations(60))
}

/// The largest error of the pressure at a node with something opposite, and that of the force, over the closed form.
fn errors(nodes: &[ContactNode]) -> [f64; 2] {
    let opposite = nodes.iter().filter(|n| n.gap.is_some());
    let worst = opposite
        .map(|n| (n.pressure / PRESSURE - 1.0).abs())
        .fold(0.0, f64::max);
    let force: f64 = nodes.iter().map(|n| n.force).sum();
    [worst, (force / (PRESSURE * (CELLS * CELLS) as f64) - 1.0).abs()]
}

const SHIFTS: [f64; 10] = [0.0, 0.01, 0.03, 0.1, 0.25, 0.4, 0.5, 0.6, 0.9, 1.0];

#[test]
fn o1_an_even_pressure_whatever_the_overhang() {
    let mut c = Checks(Vec::new());
    for hex in [true, false] {
        for s in SHIFTS {
            for beyond in [[s, 0.0], [s, 0.6]] {
                let [node, force] = errors(&Blocks::new(hex, beyond).solve().nodes);
                let name = format!("O1 {} {beyond:?}", if hex { "hexahedra" } else { "tetrahedra" });
                c.at_most(&format!("{name}: pressure at a node"), node, 1e-2);
                c.at_most(&format!("{name}: force"), force, 1e-3);
            }
        }
    }
    c.finish();
}

#[test]
fn o2_cells_that_do_not_match_and_faces_that_are_no_parallelograms() {
    let mut c = Checks(Vec::new());
    for hex in [true, false] {
        for (size, bent) in [(0.7, false), (1.3, false), (1.0, true), (0.7, true), (1.3, true)] {
            for beyond in [[0.25, 0.0], [0.5, 0.6]] {
                let blocks = Blocks {
                    size,
                    bent,
                    ..Blocks::new(hex, beyond)
                };
                let [node, force] = errors(&blocks.solve().nodes);
                let name = format!("O2 hexahedra {hex}, size {size}, bent {bent}, {beyond:?}");
                c.at_most(&format!("{name}: pressure at a node"), node, 1e-2);
                c.at_most(&format!("{name}: force"), force, 1e-3);
            }
        }
    }
    c.finish();
}

#[test]
fn o3_a_common_rotation_presses_nothing() {
    let mut c = Checks(Vec::new());
    for hex in [true, false] {
        let blocks = Blocks {
            size: 0.7,
            bent: true,
            ..Blocks::new(hex, [0.5, 0.6])
        };
        let model = blocks.model();
        let set = ContactSet::new(&model, &[blocks.pair()], &options()).unwrap();
        let turn = [1e-3, -2e-3, 0.5e-3];
        let mut u = vec![0.0; model.dof_map().n_equations()];
        for (v, x) in model.mesh().nodes().iter().enumerate() {
            let first = model.dof_map().equation(v, 0).unwrap();
            for k in 0..3 {
                let (a, b) = ((k + 1) % 3, (k + 2) % 3);
                u[first + k] = turn[a] * x[b] - turn[b] * x[a];
            }
        }
        let gaps = set.evaluate(&u).unwrap();
        let largest = gaps.iter().filter_map(|n| n.gap).fold(0.0, |m: f64, g| m.max(g.abs()));
        c.at_most(&format!("O3 hexahedra {hex}: gap, m"), largest, 1e-12);
    }
    c.finish();
}

#[test]
fn o4_friction_over_the_outline() {
    let mut c = Checks(Vec::new());
    for hex in [true, false] {
        for beyond in [[0.25, 0.0], [0.5, 0.6], [0.9, 0.0]] {
            let blocks = Blocks {
                friction: 0.2,
                aside: 0.05,
                ..Blocks::new(hex, beyond)
            };
            let r = blocks.solve();
            let [node, _] = errors(&r.nodes);
            let last = r.steps.last().unwrap();
            let friction: f64 = last.friction.iter().map(|f| f.force[0]).sum();
            let off = friction.abs() / (0.2 * PRESSURE * (CELLS * CELLS) as f64) - 1.0;
            c.at_most(&format!("O4 hexahedra {hex} {beyond:?}: friction"), off.abs(), 1e-3);
            c.at_most(
                &format!("O4 hexahedra {hex} {beyond:?}: pressure at a node"),
                node,
                1e-2,
            );
        }
    }
    c.finish();
}

#[test]
fn o5_the_covered_areas() {
    let mut c = Checks(Vec::new());
    for hex in [true, false] {
        for s in SHIFTS {
            let blocks = Blocks::new(hex, [s, 0.6]);
            let model = blocks.model();
            let of = |o: &ContactOptions| ContactSet::new(&model, &[blocks.pair()], o).unwrap();
            let covered = of(&options()).covered(0).unwrap();
            let sum: f64 = covered.iter().map(|(whole, share)| whole * share).sum();
            let name = format!("O5 hexahedra {hex} {s}");
            c.at_most(&format!("{name}: covered area"), (sum / 25.0 - 1.0).abs(), 1e-9);
            let whole: f64 = covered.iter().map(|c| c.0).sum();
            c.at_most(&format!("{name}: whole area"), (whole / 36.0 - 1.0).abs(), 1e-12);
            let beyond = covered.iter().map(|c| c.1 - 1.0).fold(f64::NEG_INFINITY, f64::max);
            c.at_most(&format!("{name}: no share above 1"), beyond, 1e-9);
            assert!(of(&options().small_sliding(false)).covered(0).is_none());
        }
    }
    c.finish();
}

/// The largest pressure of [`ContactSet::nodal_pressures`] over `PRESSURE`, and the solves of the augmentations.
fn told(blocks: &Blocks, tolerance: f64) -> (f64, usize) {
    let mut o = options();
    o.penetration_tolerance = tolerance;
    let model = blocks.model();
    let r = contact::solve(&model, &[], &[], &[blocks.pair()], &o).unwrap();
    let set = ContactSet::new(&model, &[blocks.pair()], &o).unwrap();
    let pressures = set.nodal_pressures(&r.nodes).unwrap();
    let largest = pressures.into_iter().fold(0.0, f64::max) / PRESSURE;
    (largest, r.steps.last().unwrap().solves.len())
}

#[test]
fn o6_a_sliver_does_not_spoil_the_solve() {
    let mut c = Checks(Vec::new());
    for hex in [true, false] {
        let blocks = |beyond, size| Blocks {
            elastic: true,
            size,
            ..Blocks::new(hex, beyond)
        };
        let (even, _) = told(&blocks([0.0, 0.0], 1.0), 1e-8);
        println!("O6 hexahedra {hex}, no overhang: {even:.3}");
        let shifts = SHIFTS.map(|s| ([s, 0.0], 1.0));
        for (beyond, size) in shifts
            .into_iter()
            .chain([([0.6, 0.9], 1.0), ([0.5, 0.0], 0.7), ([0.3, 0.6], 1.3)])
        {
            let (largest, solves) = told(&blocks(beyond, size), 1e-8);
            let name = format!("O6 hexahedra {hex} {beyond:?}, size {size}");
            c.at_most(
                &format!("{name}: largest pressure over that without overhang"),
                largest / even,
                1.2,
            );
            c.at_most(&format!("{name}: solves"), solves as f64, 6.0);
        }
    }
    c.finish();
}
