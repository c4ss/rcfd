//! F-1254 (ADR 1352): the stress stiffening of a rigid set against closed forms. B1, N1, I1: a column with a rigid end; T1, T2:
//! the same beam vibrating in tension and compression; R1: a hinged rigid blade spinning; P1: a box held on a plane of
//! symmetry; F1: the refusals. Every value is printed.

use rcfd_core::vec3::Vec3;
use rcfd_fem::buckling::{factors, BucklingOptions};
use rcfd_fem::builders::hex_box;
use rcfd_fem::geometric::{prestressed_modes, Prestress};
use rcfd_fem::modal::ModalOptions;
use rcfd_fem::rotating::{RotatingOptions, RotatingPart};
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{
    BeamSection, BlockProperty, Constraint, ElasticSupport, ElementKind, LinearTerm, Load, Material, SolidMesh,
    SolidModel, SolidResult,
};
use std::f64::consts::PI;

struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn near(&mut self, name: &str, got: f64, want: f64, limit: f64) {
        let e = (got / want - 1.0).abs();
        self.holds(
            name,
            e <= limit,
            &format!("{got:.9e} against {want:.9e}: {e:.3e} (limit {limit:e})"),
        );
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

const E: f64 = 2.1e11;
const RHO: f64 = 7850.0;
const AREA: f64 = 1e-2;
const ARM: f64 = 0.5;

/// Beam2 along x through `xs`, a shear factor that leaves no shear deflection, and the rigid set of the nodes from `first`
/// on.
fn beam(xs: &[f64], first: usize, e: f64, (iy, iz): (f64, f64), reference: Vec3) -> SolidModel {
    let mut mesh = SolidMesh::new(xs.iter().map(|&x| [x, 0.0, 0.0]).collect()).unwrap();
    let n = xs.len();
    mesh.add_block(ElementKind::Beam2, (0..n - 1).flat_map(|i| [i, i + 1]).collect())
        .unwrap();
    let section = BeamSection::new(AREA, iy, iz, iy + iz, 1e6, 1e6).unwrap();
    mesh.set_block_property(0, BlockProperty::beam(section, [0.0, 1.0, 0.0]).unwrap())
        .unwrap();
    mesh.add_element_set("all", (0..n - 1).collect()).unwrap();
    mesh.add_node_set("root", vec![0]).unwrap();
    mesh.add_node_set("end", vec![n - 1]).unwrap();
    mesh.add_node_set("rigid", (first..n).collect()).unwrap();
    let mut model = SolidModel::new(mesh);
    model
        .add_material("all", Material::isotropic_elastic(e, 0.3, RHO, 0.0).unwrap())
        .unwrap();
    model.add_constraint(Constraint::rigid_set("rigid", reference)).unwrap();
    model
}

/// 16 elements over the unit length and the rigid extension, clamped, with the axial force `pull` at the far end.
fn cantilever(i: (f64, f64), pull: f64, reference: Vec3) -> SolidModel {
    let mut xs: Vec<f64> = (0..=16).map(|k| k as f64 / 16.0).collect();
    xs.push(1.0 + ARM);
    let mut model = beam(&xs, 16, E, i, reference);
    for c in 0..6 {
        model.add_constraint(Constraint::displacement("root", c, 0.0)).unwrap();
    }
    model.add_load(Load::nodal_force("end", [pull, 0.0, 0.0])).unwrap();
    model
}

fn prestress(model: &SolidModel, on: bool) -> Prestress {
    let r = solve_static(model, &StaticOptions::default()).unwrap();
    let p = Prestress::from_static(model, &r).unwrap();
    if on {
        p.with_rigid_sets(model, &r).unwrap()
    } else {
        p
    }
}

/// The root of `f` between `a` and `b`, where its sign changes.
fn root(f: impl Fn(f64) -> f64, mut a: f64, mut b: f64) -> f64 {
    let positive = f(a) > 0.0;
    assert_ne!(positive, f(b) > 0.0, "no change of sign between {a} and {b}");
    for _ in 0..200 {
        let m = 0.5 * (a + b);
        if (f(m) > 0.0) == positive {
            a = m;
        } else {
            b = m;
        }
    }
    0.5 * (a + b)
}

const COLUMN: (f64, f64) = (1e-8, 2e-8);
const AT_THE_JOINT: Vec3 = [1.0, 0.0, 0.0];

fn column_factors(reference: Vec3, on: bool) -> Vec<f64> {
    let model = cantilever(COLUMN, -1.0, reference);
    factors(&model, &prestress(&model, on), &BucklingOptions::new(2))
        .unwrap()
        .factors
}

#[test]
fn b1_n1_i1_the_column_with_a_rigid_end() {
    let mut c = Checks(Vec::new());
    let kl = root(|k| ARM * k * k.sin() - k.cos(), 0.1, 1.5);
    println!("B1 kL = {kl:.9}");
    let with = column_factors(AT_THE_JOINT, true);
    let without = column_factors(AT_THE_JOINT, false);
    let moved = column_factors([1.3, 0.2, -0.1], true);
    for (k, i) in [COLUMN.0, COLUMN.1].into_iter().enumerate() {
        c.near(&format!("B1 plane {k}"), with[k], E * i * kl * kl, 1e-6);
        c.near(&format!("N1 plane {k}"), without[k], E * i * PI * PI / 4.0, 1e-6);
        let ratio = without[k] / with[k];
        c.holds(
            &format!("N1 ratio {k}"),
            ratio >= 2.0,
            &format!("{ratio:.6} (limit >= 2)"),
        );
        c.near(&format!("I1 plane {k}"), moved[k], with[k], 1e-8);
    }
    c.finish();
}

/// The determinant of the end conditions of ADR 1352 at the angular frequency `w`.
fn end_determinant(ei: f64, t: f64, w: f64) -> f64 {
    let w2 = w * w;
    let m = RHO * AREA * ARM;
    let s = t / (2.0 * ei);
    let q = (s * s + RHO * AREA * w2 / ei).sqrt();
    let (a, b) = ((q + s).sqrt(), (q - s).sqrt());
    let (ch, sh, co, si) = (a.cosh(), a.sinh(), b.cos(), b.sin());
    // v and its three derivatives at the end of the beam, for the two shapes that are clamped at the root
    let shapes = [
        [
            ch - co,
            a * sh + b * si,
            a * a * ch + b * b * co,
            a.powi(3) * sh - b.powi(3) * si,
        ],
        [
            sh - a / b * si,
            a * ch - a * co,
            a * a * sh + a * b * si,
            a.powi(3) * ch + a * b * b * co,
        ],
    ];
    let [p, r] = shapes.map(|v| {
        [
            ei * v[2] + t * ARM * v[1] - w2 * (m * ARM / 2.0 * v[0] + m * ARM * ARM / 3.0 * v[1]),
            -ei * v[3] + t * v[1] - w2 * (m * v[0] + m * ARM / 2.0 * v[1]),
        ]
    });
    p[0] * r[1] - p[1] * r[0]
}

fn lowest_frequency(ei: f64, t: f64) -> f64 {
    let f = |w: f64| end_determinant(ei, t, w);
    let step = 0.01;
    let mut w = 0.05;
    while (f(w) > 0.0) == (f(w + step) > 0.0) {
        w += step;
        assert!(w < 100.0, "no root");
    }
    root(f, w, w + step)
}

#[test]
fn t1_t2_the_beam_with_a_rigid_end_in_tension_and_compression() {
    let mut c = Checks(Vec::new());
    let i = (1e-9, 4e-9);
    for (name, t) in [("T1", 1050.0), ("T2", -100.0)] {
        let model = cantilever(i, t, AT_THE_JOINT);
        let got = prestressed_modes(&model, &prestress(&model, true), &ModalOptions::new(2)).unwrap();
        for (k, iy) in [i.0, i.1].into_iter().enumerate() {
            let want = lowest_frequency(E * iy, t).powi(2);
            c.near(&format!("{name} plane {k}"), got.eigenvalues[k], want, 1e-5);
        }
    }
    c.finish();
}

#[test]
fn r1_the_hinged_rigid_blade_spinning() {
    let mut c = Checks(Vec::new());
    let (e, k, w) = (0.5, 1e5, 100.0);
    let xs: Vec<f64> = (0..=4).map(|n| e + 0.25 * n as f64).collect();
    let mut model = beam(&xs, 0, 2e6, (1e-10, 1e-10), [1.0, 0.0, 0.0]);
    for comp in 0..3 {
        model
            .add_constraint(Constraint::displacement("root", comp, 0.0))
            .unwrap();
        model
            .add_support(ElasticSupport::nodal_spring("root", 3 + comp, k))
            .unwrap();
    }
    let options = RotatingOptions::new(2).rigid_set_stiffening(true);
    let part = RotatingPart::new(&model, [0.0, 0.0, 1.0], [0.0; 3], &options).unwrap();
    let got = part.modes(w).unwrap();
    let got = &got.modes().expect("stiffness at this speed").eigenvalues;
    let inertia = RHO * AREA / 3.0;
    let lag = k / inertia + w * w * e * 1.5;
    c.near("R1 lag", got[0], lag, 1e-6);
    c.near("R1 flap", got[1], lag + w * w, 1e-6);
    c.finish();
}

/// The box of ADR 1280 on its springs, all of it rigid, pulled along x by the traction `t` at both ends.
fn box_on_springs(t: f64) -> SolidModel {
    let mut mesh = hex_box([-1.5, -1.0, -0.5], [3.0, 2.0, 1.0], [3, 2, 1]).unwrap();
    let n = mesh.nodes().len();
    mesh.add_node_set("every", (0..n).collect()).unwrap();
    let elements = (0..mesh.n_elements()).collect();
    mesh.add_element_set("every", elements).unwrap();
    // Two nodes on the line y = -1, z = -0.5.
    let line = (0..n)
        .filter(|&a| {
            let x = mesh.nodes()[a];
            x[1] == -1.0 && x[2] == -0.5 && x[0].abs() == 1.5
        })
        .collect();
    mesh.add_node_set("line", line).unwrap();
    let mut model = SolidModel::new(mesh);
    let steel = Material::isotropic_elastic(2e6, 0.3, RHO, 0.0).unwrap();
    model.add_material("every", steel).unwrap();
    model.add_constraint(Constraint::rigid_set("every", [0.0; 3])).unwrap();
    for (c, k) in [1e6, 2e6, 3e6].into_iter().enumerate() {
        model.add_support(ElasticSupport::nodal_spring("every", c, k)).unwrap();
    }
    model.add_load(Load::traction("xmax", [t, 0.0, 0.0])).unwrap();
    model.add_load(Load::traction("xmin", [-t, 0.0, 0.0])).unwrap();
    model
}

#[test]
fn p1_the_box_held_on_a_plane_of_symmetry() {
    let mut c = Checks(Vec::new());
    let mut model = box_on_springs(-1e7);
    model.add_constraint(Constraint::displacement("zmin", 2, 0.0)).unwrap();
    let got = prestressed_modes(&model, &prestress(&model, true), &ModalOptions::new(1)).unwrap();
    c.near("P1", got.eigenvalues[0], (76e6 - 6e7) / 51025.0, 1e-6);
    c.finish();
}

#[test]
fn f1_the_refusals() {
    let mut c = Checks(Vec::new());
    let solved = |model: &SolidModel| solve_static(model, &StaticOptions::default()).unwrap();
    let plain = box_on_springs(1e6);
    let result = solved(&plain);
    let zero = Prestress::uniform(&plain, [0.0; 6]).unwrap();
    let refusal = |model: &SolidModel, result: &SolidResult| match zero.with_rigid_sets(model, result) {
        Ok(_) => "accepted".to_string(),
        Err(e) => e.to_string(),
    };
    let mut rows: Vec<(&str, String, &str)> = Vec::new();

    let mut tied = plain.clone();
    let row = Constraint::linear(vec![LinearTerm::new(0, 2, 1.0)], 0.0);
    tied.add_constraint(row).unwrap();
    rows.push(("a linear constraint", refusal(&tied, &result), "(Linear) takes node 0"));

    let mut two = plain.clone();
    two.add_constraint(Constraint::rigid_set("line", [0.0; 3])).unwrap();
    rows.push(("a second rigid set", refusal(&two, &result), "(RigidSet) takes node"));

    let mut sector = plain.clone();
    let faces = Constraint::cyclic("ymin", "ymax", [0.0, 0.0, 1.0], [0.0; 3], 8);
    sector.add_constraint(faces).unwrap();
    rows.push((
        "a cyclic constraint",
        refusal(&sector, &result),
        "with a cyclic constraint",
    ));

    let bare = SolidResult::new(plain.dof_map(), vec![0.0; plain.dof_map().n_equations()]).unwrap();
    rows.push(("no reactions", refusal(&plain, &bare), "key 'reactions'"));

    let options = RotatingOptions::new(2)
        .stress_stiffening(false)
        .rigid_set_stiffening(true);
    let off = RotatingPart::new(&plain, [0.0, 0.0, 1.0], [0.0; 3], &options);
    rows.push((
        "stress stiffening off",
        off.err().map_or("accepted".to_string(), |e| e.to_string()),
        "rigid_set_stiffening",
    ));

    let mut held = plain.clone();
    held.add_constraint(Constraint::displacement("line", 0, 0.0)).unwrap();
    rows.push((
        "two nodes held along their line",
        refusal(&held, &solved(&held)),
        "undetermined",
    ));

    let mut met = 0;
    for (name, got, want) in &rows {
        let ok = got.contains(want);
        met += usize::from(ok);
        println!("F1 {name}: {got}: {}", if ok { "refused by name" } else { "NOT" });
    }
    c.holds("F1", met == 6, &format!("{met} of 6 refused by name"));
    c.finish();
}
