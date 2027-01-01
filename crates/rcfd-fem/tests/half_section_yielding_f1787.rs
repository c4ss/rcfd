//! F-1787 (ADR 1843, amendment 5): metal that yields in a half section: no locking, the thin ring and the thick tube
//! against closed forms, a press fit in a hub that yields, and a pressed-in ring against a quarter in 3D. The checks have
//! the letters of the ADR.

mod flat_section;

use flat_section::{quarter, rectangle, ring_and_pocket, MM};
use rcfd_fem::contact::friction::Stage;
use rcfd_fem::contact::yielding::{solve_stages, Curve, Hardening, Law, Solved};
use rcfd_fem::contact::{self, ContactOptions, ContactPair, QuadraticContactor, Target};
use rcfd_fem::half_section::{hold_in_section, FlatKind, FlatMesh, LAYER_DEGREES};
use rcfd_fem::nonlinear::NewtonOptions;
use rcfd_fem::recover::{nodal_average, IntegrationPointField};
use rcfd_fem::solve::{solve_static_report, DirectFactor, StaticOptions, StaticSolver};
use rcfd_fem::{Constraint, Load, Material, SolidModel, SolidResult};
use std::f64::consts::PI;

const E: f64 = 200e9;
const NU: f64 = 0.3;
/// The yield strength.
const SY: f64 = 200e6;
/// Of every ring and tube here; the outer radius is twice as large.
const A: f64 = 10.0 * MM;
const B: f64 = 2.0 * A;
/// The height of a thin ring.
const THIN: f64 = 0.02 * A;

/// `value <= limit`, which a value that is no number fails.
fn within(what: &str, value: f64, limit: f64) {
    println!("{what}: {value:.3e} (limit {limit:.1e})");
    assert!(value <= limit, "{what}: {value:e} is not within {limit:e}");
}

fn steel(nu: f64) -> Material {
    Material::isotropic_elastic(E, nu, 7800.0, 0.0).unwrap()
}

/// The model of the layer of `flat` about y, a material on each of `sets`.
fn model(flat: &FlatMesh, degrees: f64, nu: f64, sets: &[&str]) -> SolidModel {
    let mut m = SolidModel::new(flat.turned(1, degrees).unwrap());
    for set in sets {
        m.add_material(set, steel(nu)).unwrap();
    }
    m
}

fn held(m: &mut SolidModel, set: &str, component: usize, value: f64) {
    m.add_constraint(Constraint::displacement(set, component, value))
        .unwrap();
}

fn law(strength: f64, hardening: f64) -> Law {
    Law {
        strength: Curve::constant(strength),
        hardening: Curve::constant(hardening),
        rule: Hardening::Isotropic,
    }
}

/// The options that a case file gives a contact.
fn contact_options(m: &SolidModel, set: &str) -> (f64, ContactOptions) {
    let mesh = m.mesh();
    let faces = mesh.surface_set(set).unwrap();
    let size = faces.iter().map(|&f| mesh.face_size(f)).sum::<f64>() / faces.len() as f64;
    (100.0 * E / size, options(1e-6 * size))
}

fn options(tolerance: f64) -> ContactOptions {
    ContactOptions::new(1, tolerance)
        .newton(NewtonOptions::new(1).max_iterations(60))
        .factor(DirectFactor::SupernodalNestedDissection)
        .quadratic_contactor(QuadraticContactor::Mortar)
}

/// The stress at each node of the section, with the plastic strain of `s`.
fn stress(m: &SolidModel, s: &Solved) -> Vec<[f64; 6]> {
    let mut m = m.clone();
    m.set_plastic_strain(s.yielded.plastic.clone()).unwrap();
    let field = IntegrationPointField::from_result(&m, &s.contact.result).unwrap();
    let nodal = nodal_average(&m, &field, field.stress(), None).unwrap();
    let n = m.mesh().half_section().unwrap().nodes();
    nodal[..n].iter().map(|s| s.expect("a node of the section")).collect()
}

/// The largest `|u_r - exact|` over the largest `|exact|` of a tube of elastic metal with held ends under `p`.
fn lame(flat: &FlatMesh, r: &SolidResult, nu: f64, p: f64) -> f64 {
    let k = p * A * A / (B * B - A * A);
    let exact = |r: f64| (1.0 + nu) / E * k * ((1.0 - 2.0 * nu) * r + B * B / r);
    let off = flat.nodes.iter().enumerate();
    let off = off.map(|(n, x)| (r.displacement(n)[0] - exact(x[0])).abs());
    off.fold(0.0, |m, v| if v <= m { m } else { v }) / exact(A)
}

/// A tube with held ends under the pressure `p`.
fn tube(kind: FlatKind, n: usize, nu: f64, p: f64) -> (FlatMesh, SolidModel) {
    let flat = rectangle(kind, [A, B], [0.0, 0.25 * A], [n, n.div_ceil(4)]);
    let mut m = model(&flat, LAYER_DEGREES, nu, &["all"]);
    held(&mut m, "bottom", 1, 0.0);
    held(&mut m, "top", 1, 0.0);
    hold_in_section(&mut m);
    m.add_load(Load::pressure("left", p)).unwrap();
    (flat, m)
}

/// R1 and R2: a metal that hardly changes its volume, with the fit over the cells and without it.
#[test]
fn r_the_cells_do_not_lock() {
    let (nu, p) = (0.499999, 10e6);
    // a metal with a law that it never reaches takes the cells of one that yields
    let strong = [(0, law(1e15, 0.0))];
    for (kind, n, limit) in [
        (FlatKind::Quad4, 32, 1e-2),
        (FlatKind::Quad8, 4, 1e-3),
        (FlatKind::Tri6, 16, 1e-2),
    ] {
        let (flat, m) = tube(kind, n, nu, p);
        let s = solve_stages(&[Stage::new(&m, 1)], &[], &options(0.0), &strong, None, false).unwrap();
        within(
            &format!("R1 {kind:?} {n} cells"),
            lame(&flat, &s.contact.result, nu, p),
            limit,
        );
    }
    let (flat, m) = tube(FlatKind::Quad8, 4, nu, p);
    let o = StaticOptions::with_solver(StaticSolver::SupernodalDirect);
    let r = solve_static_report(&m, &[], &[], &o).unwrap().0;
    let off = lame(&flat, &r, nu, p);
    println!("R2 without the fit: {off:.3e} (above 0.5)");
    assert!(off > 0.5, "{off:e}");
}

/// The thin ring of ADR 1794 without hardening, plastic up to `c`: the pressure, the growth of its outer radius, and the
/// stress round the axis at a radius.
struct Ring {
    c: f64,
    k: f64,
    fc: f64,
}

impl Ring {
    fn new(c: f64) -> Ring {
        let fc = (3.0f64.sqrt() * B * B / (c * c)).atan();
        Ring {
            c,
            k: 2.0 * SY / 3.0f64.sqrt(),
            fc,
        }
    }
    /// The angle at the radius `r <= c`, by halving; it grows inwards.
    fn angle(&self, r: f64) -> f64 {
        let off =
            |f: f64| (r / self.c).ln() + 3.0f64.sqrt() / 2.0 * (f - self.fc) + 0.5 * (f.sin() / self.fc.sin()).ln();
        let (mut low, mut high) = (self.fc, 5.0 * PI / 6.0);
        for _ in 0..200 {
            let mid = 0.5 * (low + high);
            if off(mid) < 0.0 {
                low = mid;
            } else {
                high = mid;
            }
        }
        0.5 * (low + high)
    }
    fn radial(&self, f: f64) -> f64 {
        self.k * (f + PI / 6.0).cos()
    }
    fn pressure(&self) -> f64 {
        -self.radial(self.angle(A))
    }
    fn growth(&self) -> f64 {
        let q = -self.radial(self.fc);
        2.0 * q * self.c * self.c * B / (E * (B * B - self.c * self.c))
    }
    fn round(&self, r: f64) -> f64 {
        if r < self.c {
            return self.k * (self.angle(r) - PI / 6.0).cos();
        }
        let q = -self.radial(self.fc);
        q * self.c * self.c / (B * B - self.c * self.c) * (1.0 + B * B / (r * r))
    }
}

/// S1 and S2: the thin ring under a pressure that makes it plastic up to 1.5 of its inner radius, and unloaded.
#[test]
fn s_a_thin_ring_partly_plastic_and_unloaded() {
    let exact = Ring::new(1.5 * A);
    let p = 0.70224 * SY;
    assert!((exact.pressure() / p - 1.0).abs() < 1e-4, "{}", exact.pressure() / SY);
    let n = 12;
    for kind in [FlatKind::Quad8, FlatKind::Tri6] {
        let flat = rectangle(kind, [A, B], [0.0, THIN], [n, 1]);
        let models = [p, 0.0].map(|p| {
            let mut m = model(&flat, LAYER_DEGREES, NU, &["all"]);
            held(&mut m, "bottom", 1, 0.0);
            hold_in_section(&mut m);
            m.add_load(Load::pressure("left", p)).unwrap();
            m
        });
        let stages = [Stage::new(&models[0], 10), Stage::new(&models[1], 2)];
        let run = |n: usize| solve_stages(&stages[..n], &[], &options(0.0), &[(0, law(SY, 0.0))], None, false).unwrap();
        let s = run(1);
        let outer = flat.node_sets["right"].iter();
        let growth = outer.map(|&n| (s.contact.result.displacement(n)[0] / exact.growth() - 1.0).abs());
        within(&format!("S1 {kind:?} growth"), growth.fold(0.0, f64::max), 1e-2);
        let found = stress(&models[0], &s);
        let cell = (B - A) / n as f64;
        let away = flat
            .nodes
            .iter()
            .zip(&found)
            .filter(|(x, _)| (x[0] - exact.c).abs() > 1.001 * cell);
        let off = away.map(|(x, s)| (s[2] - exact.round(x[0])).abs() / SY);
        within(
            &format!("S1 {kind:?} stress round the axis"),
            off.fold(0.0, |m, v| if v <= m { m } else { v }),
            1e-2,
        );
        let rest = stress(&models[1], &run(2));
        let bore = flat.node_sets["left"]
            .iter()
            .map(|&n| (rest[n][2] / SY + 0.72769).abs());
        within(
            &format!("S2 {kind:?} rest stress"),
            bore.fold(0.0, |m, v| if v <= m { m } else { v }),
            2e-2,
        );
    }
}

/// S3: the load at which a tube with held ends flows throughout.
#[test]
fn s3_the_limit_load_of_a_tube() {
    let limit = 2.0 / 3.0f64.sqrt() * 2.0f64.ln() * SY;
    for (kind, n) in [(FlatKind::Quad4, 32), (FlatKind::Quad8, 8), (FlatKind::Tri6, 8)] {
        let run = |share: f64| {
            let (_, m) = tube(kind, n, NU, share * limit);
            solve_stages(
                &[Stage::new(&m, 10)],
                &[],
                &options(0.0),
                &[(0, law(SY, 0.0))],
                None,
                false,
            )
        };
        let s = run(0.98).unwrap_or_else(|e| panic!("S3 {kind:?}: 0.98 of the limit load is not borne: {e}"));
        let last = s.yielded.stages.last().unwrap();
        let share = last.iter().filter(|a| **a > 0.0).count() as f64 / last.len() as f64;
        println!("S3 {kind:?}: 0.98 borne, {share:.2} of the points yield");
        let said = run(1.02)
            .err()
            .unwrap_or_else(|| panic!("S3 {kind:?}: 1.02 of the limit load is borne"));
        println!("S3 {kind:?}: 1.02 refused: {said}");
        let said = said.to_string();
        assert!(said.contains("stage 1") && said.contains("the share"), "{said}");
    }
}

/// A solid shaft in a thin hub, the overlap in parts of `SY A / E`.
fn shaft_in_hub(degrees: f64, overlap: f64) -> (FlatMesh, SolidModel, ContactPair, ContactOptions) {
    let shaft = rectangle(FlatKind::Quad8, [0.0, A], [0.0, THIN], [8, 1]);
    let hub = rectangle(FlatKind::Quad8, [A, B], [0.0, THIN], [12, 1]);
    let flat = FlatMesh::assembled(&[("shaft", shaft), ("hub", hub)]);
    let mut m = model(&flat, degrees, NU, &["shaft.all", "hub.all"]);
    held(&mut m, "shaft.bottom", 1, 0.0);
    held(&mut m, "hub.bottom", 1, 0.0);
    hold_in_section(&mut m);
    let (penalty, o) = contact_options(&m, "shaft.right");
    let pair =
        ContactPair::new("shaft.right", Target::Surface("hub.left".into()), penalty).offset(-overlap * SY * A / E);
    (flat, m, pair, o)
}

/// The mean pressure over the joint.
fn mean_pressure(m: &SolidModel, r: &contact::ContactResult) -> f64 {
    let whole = m.mesh().half_section().unwrap().factor();
    whole * r.nodes.iter().map(|n| n.force).sum::<f64>() / (2.0 * PI * A * THIN)
}

fn pressed(m: &SolidModel, pair: &ContactPair, o: &ContactOptions) -> Solved {
    let pairs = std::slice::from_ref(pair);
    solve_stages(&[Stage::new(m, 10)], pairs, o, &[(1, law(SY, 0.0))], None, false).unwrap()
}

/// T1, T2 and V: the press fit of an elastic shaft in a hub that yields.
#[test]
fn t_a_press_fit_in_a_hub_that_yields() {
    let partly = [LAYER_DEGREES, 1.0].map(|degrees| {
        let (flat, m, pair, o) = shaft_in_hub(degrees, 2.3);
        let s = pressed(&m, &pair, &o);
        let outer = &flat.node_sets["hub.right"];
        let growth = outer.iter().map(|&n| s.contact.result.displacement(n)[0]).sum::<f64>() / outer.len() as f64;
        (mean_pressure(&m, &s.contact), growth)
    });
    // the radius up to which a ring of this growth is plastic
    let (pressure, growth) = partly[0];
    let (mut low, mut high) = (A, B * (1.0 - 1e-9));
    for _ in 0..200 {
        let mid = 0.5 * (low + high);
        if Ring::new(mid).growth() < growth {
            low = mid;
        } else {
            high = mid;
        }
    }
    println!(
        "T1 plastic up to {:.4} of the inner radius, {:.5} of the yield strength",
        low / A,
        pressure / SY
    );
    assert!(low > 1.1 * A && low < 1.8 * A, "the hub is not partly plastic");
    within(
        "T1 pressure on the curve",
        (pressure / Ring::new(low).pressure() - 1.0).abs(),
        1e-2,
    );
    within("V pressure at 1 degree", (partly[1].0 / pressure - 1.0).abs(), 1e-3);
    within("V growth at 1 degree", (partly[1].1 / growth - 1.0).abs(), 1e-3);

    let (_, m, pair, o) = shaft_in_hub(LAYER_DEGREES, 8.0);
    let full = mean_pressure(&m, &pressed(&m, &pair, &o).contact) / (0.76976 * SY);
    within(
        "T2 pressure of the hub that is plastic throughout",
        (full - 1.0).abs(),
        1e-2,
    );
    let elastic = contact::solve(&m, &[], &[], std::slice::from_ref(&pair), &o).unwrap();
    let elastic = mean_pressure(&m, &elastic) / (0.76976 * SY);
    println!("T2 without yielding: {elastic:.3} (above 1.2)");
    assert!(elastic > 1.2, "{elastic}");
}

/// What U compares after each stage: the force at the side and the largest plastic strain.
fn ring_values(models: &[SolidModel], pairs: &[ContactPair], o: &ContactOptions) -> Vec<[f64; 2]> {
    let whole = models[0].mesh().half_section().map_or(4.0, |h| h.factor());
    let stages: Vec<Stage> = models.iter().map(|m| Stage::new(m, 5)).collect();
    let s = solve_stages(&stages, pairs, o, &[(1, law(SY, 0.05 * E))], None, false).unwrap();
    let of = |i: usize| {
        let end = s
            .contact
            .steps
            .iter()
            .rfind(|s| s.stage == i + 1)
            .expect("a step of the stage");
        let side: f64 = end.nodes.iter().filter(|n| n.pair == 0).map(|n| n.force).sum();
        [whole * side, s.yielded.stages[i].iter().copied().fold(0.0, f64::max)]
    };
    (0..models.len()).map(of).collect()
}

/// U: a ring pressed into a pocket of metal that yields, then pressure on and off, against a quarter in 3D.
#[test]
fn u_a_ring_pressed_in_and_loaded_against_a_quarter_in_3d() {
    let flat = ring_and_pocket(1, 4.0);
    // pressed in, pressure on the ring, pressure off
    let loads = [0.0, 60e6, 0.0];
    let load = |m: &mut SolidModel, p: f64| {
        held(m, "body.foot", 1, 0.0);
        m.add_load(Load::pressure("ring.top", 5e6 + p)).unwrap();
    };
    let halves = loads.map(|p| {
        let mut m = model(&flat, LAYER_DEGREES, NU, &["ring.all", "body.all"]);
        load(&mut m, p);
        hold_in_section(&mut m);
        m
    });
    let (penalty, o) = contact_options(&halves[0], "ring.side");
    let pairs = [
        ContactPair::new("ring.side", Target::Surface("body.side".into()), penalty).offset(-0.04 * MM),
        ContactPair::new("ring.bottom", Target::Surface("body.floor".into()), penalty).offset(-1e-8),
    ];
    let found = ring_values(&halves, &pairs, &o);
    let cells = flat.element_sets["ring.all"].len();
    let [coarse, fine] = [12, 24].map(|bricks| {
        let models = loads.map(|p| {
            let mut mesh = quarter(&flat, bricks);
            let n = mesh.n_elements();
            let of_ring = |e: &usize| e % flat.n_elements() < cells;
            let (ring, body): (Vec<usize>, Vec<usize>) = (0..n).partition(of_ring);
            mesh.add_element_set("ring.all", ring).unwrap();
            mesh.add_element_set("body.all", body).unwrap();
            let mut m = SolidModel::new(mesh);
            m.add_material("ring.all", steel(NU)).unwrap();
            m.add_material("body.all", steel(NU)).unwrap();
            held(&mut m, "plane_x", 0, 0.0);
            held(&mut m, "plane_z", 2, 0.0);
            load(&mut m, p);
            m
        });
        ring_values(&models, &pairs, &o)
    });
    let mut all = Vec::new();
    for (i, stage) in ["pressed in", "pressure on", "pressure off"].iter().enumerate() {
        for (k, what, limit) in [(0, "force at the side", 1e-2), (1, "largest plastic strain", 5e-2)] {
            let end = fine[i][k] + (fine[i][k] - coarse[i][k]) / 3.0;
            println!(
                "U {stage}, {what}: 12 bricks {:e}, 24 bricks {:e}, limit {end:e}, half section {:e}",
                coarse[i][k], fine[i][k], found[i][k]
            );
            assert!(end > 0.0, "nothing to compare");
            all.push((format!("U {stage}, {what}"), (found[i][k] / end - 1.0).abs(), limit));
        }
    }
    for (what, value, limit) in all {
        within(&what, value, limit);
    }
}

/// D11: triangles of 3 nodes are refused where metal yields.
#[test]
fn x_triangles_of_3_nodes_are_refused() {
    let (_, m) = tube(FlatKind::Tri3, 4, NU, 1e6);
    let e = solve_stages(
        &[Stage::new(&m, 1)],
        &[],
        &options(0.0),
        &[(0, law(SY, 0.0))],
        None,
        false,
    )
    .unwrap_err();
    assert!(e.to_string().contains("triangles of 3 nodes lock"), "{e}");
}
