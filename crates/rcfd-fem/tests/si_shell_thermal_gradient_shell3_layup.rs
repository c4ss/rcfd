//! F-687 (ADR 0626): a temperature gradient through the thickness of Shell3 and of Layup Shell4 shells
//! (`Load::ShellTemperatureGradient`). Checks L1 to L3, C1 to C3, F1 to F3, X1 and the negative controls N1' (the copy of ADR
//! 0612 N3 to N8), N9 to N12 of the registration (B1b is `si_shell_thermal_gradient_layup_bits.rs`, B1 the ADR 0612 file).

use rcfd_core::vec3::{dot, norm, Vec3};
use rcfd_fem::builders::hex_box;
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::nonlinear::{self, NewtonOptions};
use rcfd_fem::shell::{self, ShellStresses};
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::thermal::GRADIENT_FOLLOW_UP;
use rcfd_fem::{BlockProperty, Constraint, ElementKind, FemError, Load, Material, Ply, SolidMesh, SolidModel};

struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{name}: {value:.4e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

type M3 = [[f64; 3]; 3];

const E: f64 = 2.0e11;
const NU: f64 = 0.3;
const ALPHA: f64 = 1.2e-5;
const GRAD: f64 = 200.0;
// The CF ply (ADR 0626 checks).

fn steel() -> Material {
    Material::isotropic_elastic(E, NU, 7850.0, ALPHA).unwrap()
}

fn max_abs(v: impl IntoIterator<Item = f64>) -> f64 {
    v.into_iter().fold(0.0f64, |m, x| m.max(x.abs()))
}

// ------------------------------------------------------------------------------------------ the laminate, test side

// ------------------------------------------------------------------------------------------------ meshes and fields

fn rotation(axis: Vec3, angle: f64) -> M3 {
    let n = norm(axis);
    let a = [axis[0] / n, axis[1] / n, axis[2] / n];
    let (s, c) = angle.sin_cos();
    let k = [[0.0, -a[2], a[1]], [a[2], 0.0, -a[0]], [-a[1], a[0], 0.0]];
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            let kk: f64 = (0..3).map(|m| k[i][m] * k[m][j]).sum();
            r[i][j] = f64::from(u8::from(i == j)) + s * k[i][j] + (1.0 - c) * kk;
        }
    }
    r
}

struct Placement {
    q: M3,
    d: Vec3,
}

impl Placement {
    fn identity() -> Placement {
        Placement {
            q: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            d: [0.0; 3],
        }
    }
    fn inclined() -> Placement {
        Placement {
            q: rotation([1.0, 2.0, 3.0], 0.7),
            d: [0.3, -0.2, 0.5],
        }
    }
    fn place(&self, p: [f64; 2]) -> Vec3 {
        let v = [p[0], p[1], 0.0];
        [
            dot(self.q[0], v) + self.d[0],
            dot(self.q[1], v) + self.d[1],
            dot(self.q[2], v) + self.d[2],
        ]
    }
}

fn grid(a: f64, b: f64, nx: usize, ny: usize) -> (Vec<[f64; 2]>, Vec<[usize; 4]>) {
    let idx = |i: usize, j: usize| j * (nx + 1) + i;
    let mut nodes = Vec::new();
    for j in 0..=ny {
        for i in 0..=nx {
            nodes.push([a * i as f64 / nx as f64, b * j as f64 / ny as f64]);
        }
    }
    let mut el = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            el.push([idx(i, j), idx(i + 1, j), idx(i + 1, j + 1), idx(i, j + 1)]);
        }
    }
    (nodes, el)
}

/// TH: the ADR 0445 plate, 4 x 3 elements on `[0, 2] x [0, 1]`, interior nodes moved in plane.
fn th_plane() -> (Vec<[f64; 2]>, Vec<[usize; 4]>) {
    let (mut p, el) = grid(2.0, 1.0, 4, 3);
    for j in 1..3 {
        for i in 1..4 {
            let k = j * 5 + i;
            p[k][0] += 0.06 * (1.3 * k as f64 + 0.2).sin();
            p[k][1] += 0.05 * (0.9 * k as f64 + 0.4).cos();
        }
    }
    (p, el)
}

fn boundary_nodes() -> Vec<usize> {
    (0..20)
        .filter(|k| k % 5 == 0 || k % 5 == 4 || k / 5 == 0 || k / 5 == 3)
        .collect()
}

fn triangles(el: &[[usize; 4]]) -> Vec<usize> {
    el.iter().flat_map(|e| [e[0], e[1], e[2], e[0], e[2], e[3]]).collect()
}

/// A one-block shell model (material steel on every element), `clamped` the nodes with all six components held.
fn model(
    nodes: Vec<Vec3>,
    kind: ElementKind,
    conn: Vec<usize>,
    property: BlockProperty,
    clamped: &[usize],
) -> SolidModel {
    let n = nodes.len();
    let per = if kind == ElementKind::Shell3 { 3 } else { 4 };
    let ne = conn.len() / per;
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(kind, conn).unwrap();
    mesh.set_block_property(0, property).unwrap();
    mesh.add_element_set("all", (0..ne).collect()).unwrap();
    mesh.add_node_set("all", (0..n).collect()).unwrap();
    mesh.add_node_set("held", clamped.to_vec()).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    if !clamped.is_empty() {
        for comp in 0..6 {
            m.add_constraint(Constraint::displacement("held", comp, 0.0)).unwrap();
        }
    }
    m
}

/// The one-block model of [`model`] without the `held` node set and constraints (ADR 0626 amendment 2).
fn free_model(
    nodes: Vec<Vec3>,
    kind: ElementKind,
    conn: Vec<usize>,
    property: BlockProperty,
    _clamped: &[usize],
) -> SolidModel {
    let per = if kind == ElementKind::Shell3 { 3 } else { 4 };
    let ne = conn.len() / per;
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(kind, conn).unwrap();
    mesh.set_block_property(0, property).unwrap();
    mesh.add_element_set("all", (0..ne).collect()).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    m
}

fn placed(p: &[[f64; 2]], place: &Placement) -> Vec<Vec3> {
    p.iter().map(|&q| place.place(q)).collect()
}

fn shell3_plate(place: &Placement, t: f64, clamped: &[usize]) -> (SolidModel, Vec<[f64; 2]>) {
    let (p, el) = th_plane();
    let m = model(
        placed(&p, place),
        ElementKind::Shell3,
        triangles(&el),
        BlockProperty::shell(t).unwrap(),
        clamped,
    );
    (m, p)
}

fn uniform(n: usize) -> Load {
    Load::shell_temperature_gradient(vec![GRAD; n])
}

/// `M_s = D (1 + nu) alpha g` of steel.
fn steel_moment(t: f64, g: f64) -> f64 {
    E * t * t * t * ALPHA * g / (12.0 * (1.0 - NU))
}

/// `s_s = E alpha g t / (2 (1 - nu))` of steel.
fn steel_surface(t: f64, g: f64) -> f64 {
    E * ALPHA * g * t / (2.0 * (1.0 - NU))
}

fn worst<F: Fn(&ShellStresses) -> f64>(st: &[(usize, ShellStresses)], f: F) -> f64 {
    st.iter().map(|(_, s)| f(s)).fold(0.0, f64::max)
}

fn bits_equal(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

// -------------------------------------------------------------------------------------------------------------- L1

#[test]
#[ignore = "defective set-up of the registered run (ADR 0626 amendment 2): the helper adds an empty node set, refused before the checks; superseded by l1_shell3_load_on_a_triangle_after_amendment2"]
fn l1_shell3_load_on_a_triangle() {
    let mut c = Checks::new();
    let (a, b, t) = (0.5, 0.3, 0.02);
    let x = vec![[0.0, 0.0, 0.0], [a, 0.0, 0.0], [0.0, b, 0.0]];
    let g: Vec<f64> = x.iter().map(|q| 100.0 + 300.0 * q[0] - 150.0 * q[1]).collect();
    let mut m = model(
        x,
        ElementKind::Shell3,
        vec![0, 1, 2],
        BlockProperty::shell(t).unwrap(),
        &[],
    );
    m.add_load(Load::shell_temperature_gradient(g.clone())).unwrap();
    let f = nodal_load_vector(&m, &[]).unwrap();
    let gm = (g[0] + g[1] + g[2]) / 3.0;
    let ms = steel_moment(t, gm);
    let area = 0.5 * a * b;
    let nx = [-1.0 / a, 1.0 / a, 0.0];
    let ny = [-1.0 / b, 0.0, 1.0 / b];
    let dofs = m.dof_map();
    let mut exact = vec![0.0; dofs.n_equations()];
    for i in 0..3 {
        exact[dofs.equation(i, 4).unwrap()] = area * nx[i] * ms;
        exact[dofs.equation(i, 3).unwrap()] = -area * ny[i] * ms;
    }
    let fmax = max_abs(exact.iter().copied());
    let d = max_abs(f.iter().zip(&exact).map(|(x, y)| x - y));
    c.at_most(
        "L1 Shell3 triangle load against arithmetic 3, / max |f|",
        d / fmax,
        1e-12,
    );
    let zero = (0..3).all(|i| [0, 1, 2, 5].iter().all(|&k| f[dofs.equation(i, k).unwrap()] == 0.0));
    c.holds("L1 forces and theta_z exactly zero", zero, "");
    c.finish();
}

/// The corrected test of ADR 0626 amendment 2: the same model without the empty `held` set.
#[test]
fn l1_shell3_load_on_a_triangle_after_amendment2() {
    let mut c = Checks::new();
    let (a, b, t) = (0.5, 0.3, 0.02);
    let x = vec![[0.0, 0.0, 0.0], [a, 0.0, 0.0], [0.0, b, 0.0]];
    let g: Vec<f64> = x.iter().map(|q| 100.0 + 300.0 * q[0] - 150.0 * q[1]).collect();
    let mut m = free_model(
        x,
        ElementKind::Shell3,
        vec![0, 1, 2],
        BlockProperty::shell(t).unwrap(),
        &[],
    );
    m.add_load(Load::shell_temperature_gradient(g.clone())).unwrap();
    let f = nodal_load_vector(&m, &[]).unwrap();
    let gm = (g[0] + g[1] + g[2]) / 3.0;
    let ms = steel_moment(t, gm);
    let area = 0.5 * a * b;
    let nx = [-1.0 / a, 1.0 / a, 0.0];
    let ny = [-1.0 / b, 0.0, 1.0 / b];
    let dofs = m.dof_map();
    let mut exact = vec![0.0; dofs.n_equations()];
    for i in 0..3 {
        exact[dofs.equation(i, 4).unwrap()] = area * nx[i] * ms;
        exact[dofs.equation(i, 3).unwrap()] = -area * ny[i] * ms;
    }
    let fmax = max_abs(exact.iter().copied());
    let d = max_abs(f.iter().zip(&exact).map(|(x, y)| x - y));
    c.at_most(
        "L1 Shell3 triangle load against arithmetic 3, / max |f|",
        d / fmax,
        1e-12,
    );
    let zero = (0..3).all(|i| [0, 1, 2, 5].iter().all(|&k| f[dofs.equation(i, k).unwrap()] == 0.0));
    c.holds("L1 forces and theta_z exactly zero", zero, "");
    c.finish();
}

// -------------------------------------------------------------------------------------------------------------- L2

// -------------------------------------------------------------------------------------------------------------- L3

#[test]
fn l3_one_isotropic_ply_is_the_shell_block() {
    let mut c = Checks::new();
    let (p, el) = th_plane();
    let place = Placement::inclined();
    let conn: Vec<usize> = el.iter().flatten().copied().collect();
    let t = 0.1;
    let mut out = Vec::new();
    for property in [
        BlockProperty::shell(t).unwrap(),
        BlockProperty::layup(vec![Ply::new(steel(), t, 0.0).unwrap()]).unwrap(),
    ] {
        let mut m = model(placed(&p, &place), ElementKind::Shell4, conn.clone(), property, &[0]);
        m.add_load(uniform(p.len())).unwrap();
        let f = nodal_load_vector(&m, &[]).unwrap();
        let u = solve_static(&m, &StaticOptions::default())
            .unwrap()
            .displacement_values()
            .to_vec();
        let mut s = Vec::new();
        for (_, r) in shell::stresses(&m, &u).unwrap() {
            s.extend(r.axes.iter().flatten());
            s.extend(r.membrane);
            s.extend(r.bending);
            s.extend(r.shear);
            s.extend(r.top);
            s.extend(r.bottom);
        }
        out.push((f, u, s));
    }
    c.holds(
        "L3 one steel ply: load bitwise the Shell block's",
        bits_equal(&out[0].0, &out[1].0),
        "",
    );
    c.holds(
        "L3 one steel ply: displacement bitwise",
        bits_equal(&out[0].1, &out[1].1),
        "",
    );
    c.holds(
        "L3 one steel ply: stresses bitwise",
        bits_equal(&out[0].2, &out[1].2),
        "",
    );
    c.finish();
}

// -------------------------------------------------------------------------------------------------------------- C1

#[test]
fn c1_clamped_shell3_plate() {
    let mut c = Checks::new();
    let t = 0.1;
    for (name, place) in [("P", Placement::identity()), ("Q", Placement::inclined())] {
        let (mut m, p) = shell3_plate(&place, t, &boundary_nodes());
        m.add_load(uniform(p.len())).unwrap();
        let u = solve_static(&m, &StaticOptions::default())
            .unwrap()
            .displacement_values()
            .to_vec();
        let st = shell::stresses(&m, &u).unwrap();
        let (ms, ss) = (steel_moment(t, GRAD), steel_surface(t, GRAD));
        let dm = worst(&st, |s| max_abs([s.bending[0] + ms, s.bending[1] + ms, s.bending[2]]));
        let ds = worst(&st, |s| {
            max_abs([
                s.top[0] + ss,
                s.top[1] + ss,
                s.top[2],
                s.bottom[0] - ss,
                s.bottom[1] - ss,
                s.bottom[2],
            ])
        });
        let dn = worst(&st, |s| max_abs(s.membrane));
        c.at_most(
            &format!("C1 {name} centroids |M - (-M_s, -M_s, 0)| / M_s"),
            dm / ms,
            1e-12,
        );
        c.at_most(&format!("C1 {name} faces against -+s_s, / s_s"), ds / ss, 1e-12);
        c.at_most(&format!("C1 {name} |N| / (s_s t)"), dn / (ss * t), 1e-12);
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------------------ C2, C3, N11

// -------------------------------------------------------------------------------------------------------------- F1

#[test]
fn f1_free_shell3_plate() {
    let mut c = Checks::new();
    let t = 0.1;
    for (name, place) in [("P", Placement::identity()), ("Q", Placement::inclined())] {
        let (mut m, p) = shell3_plate(&place, t, &[0]);
        m.add_load(uniform(p.len())).unwrap();
        let u = solve_static(&m, &StaticOptions::default())
            .unwrap()
            .displacement_values()
            .to_vec();
        let st = shell::stresses(&m, &u).unwrap();
        let (ms, ss) = (steel_moment(t, GRAD), steel_surface(t, GRAD));
        c.at_most(
            &format!("F1 {name} max |M| / M_s"),
            worst(&st, |s| max_abs(s.bending)) / ms,
            1e-11,
        );
        c.at_most(
            &format!("F1 {name} max |N| / (s_s t)"),
            worst(&st, |s| max_abs(s.membrane)) / (ss * t),
            1e-11,
        );
    }
    c.finish();
}

// -------------------------------------------------------------------------------------------------------------- F2

// -------------------------------------------------------------------------------------------------------------- F3

// -------------------------------------------------------------------------------------------------------------- X1

// ------------------------------------------------------------------------------- N1' (ADR 0612 N3 to N8), N9 to N12

fn is_gradient_refusal(r: &Result<impl std::fmt::Debug, FemError>, kind: &str) -> bool {
    matches!(r, Err(FemError::Element { source, .. })
        if matches!(source.as_ref(), FemError::NotYetSupported { item, variant, package, .. }
            if *item == "shell temperature gradient" && *variant == kind && *package == GRADIENT_FOLLOW_UP))
}

/// The ADR 0612 TH plate of Shell4 (steel, a Shell block), node 0 clamped.
fn steel_plate(t: f64) -> SolidModel {
    let (p, el) = th_plane();
    let conn: Vec<usize> = el.iter().flatten().copied().collect();
    model(
        placed(&p, &Placement::identity()),
        ElementKind::Shell4,
        conn,
        BlockProperty::shell(t).unwrap(),
        &[0],
    )
}

/// The rows N3 to N8 of ADR 0612 `n1_to_n8_refusals_and_zero_fields`, unchanged (ADR 0626 preamble).
#[test]
fn n3_to_n8_after_adr_0626() {
    let mut c = Checks::new();
    let n = 20;
    // N3: two gradient loads.
    let mut m = steel_plate(0.1);
    m.add_load(uniform(n)).unwrap();
    m.add_load(uniform(n)).unwrap();
    let r = nodal_load_vector(&m, &[]);
    c.holds(
        "N3 two gradient loads refused",
        matches!(&r, Err(FemError::InvalidValue { key: "gradient", .. })),
        &format!("{:?}", r.err()),
    );
    // N4: length and finiteness.
    let mut m = steel_plate(0.1);
    let r = m.add_load(Load::shell_temperature_gradient(vec![GRAD; n - 1]));
    c.holds(
        "N4 n - 1 values refused",
        matches!(&r, Err(FemError::FieldLength { key: "gradient", .. })),
        &format!("{:?}", r.err()),
    );
    let mut v = vec![GRAD; n];
    v[3] = f64::NAN;
    let r = m.add_load(Load::shell_temperature_gradient(v));
    c.holds(
        "N4 a NaN refused",
        matches!(&r, Err(FemError::InvalidValue { key: "gradient", .. })),
        &format!("{:?}", r.err()),
    );
    // N5: a zero gradient.
    let mut m = steel_plate(0.1);
    m.add_load(Load::shell_temperature_gradient(vec![0.0; n])).unwrap();
    let f = nodal_load_vector(&m, &[]).unwrap();
    let r = solve_static(&m, &StaticOptions::default()).unwrap();
    c.holds(
        "N5 zero gradient: zero load and zero displacement",
        f.iter().all(|&v| v == 0.0) && r.displacement_values().iter().all(|&v| v == 0.0),
        &format!("max |f| {:e}", max_abs(f.iter().copied())),
    );
    // N6: a Hex8 box.
    let mesh = hex_box([0.0; 3], [2.0, 1.0, 1.0], [2, 1, 1]).unwrap();
    let nh = mesh.nodes().len();
    let mut plain = SolidModel::new(mesh.clone());
    plain.add_material("all", steel()).unwrap();
    let mut zero = SolidModel::new(mesh.clone());
    zero.add_material("all", steel()).unwrap();
    zero.add_load(Load::shell_temperature_gradient(vec![0.0; nh])).unwrap();
    let a = nodal_load_vector(&plain, &[]).unwrap();
    let b = nodal_load_vector(&zero, &[]).unwrap();
    c.holds(
        "N6 Hex8 with a zero gradient: the bits of the box without it",
        bits_equal(&a, &b),
        "",
    );
    let mut one = SolidModel::new(mesh);
    one.add_material("all", steel()).unwrap();
    let mut v = vec![0.0; nh];
    v[nh - 1] = 10.0;
    one.add_load(Load::shell_temperature_gradient(v)).unwrap();
    let r = nodal_load_vector(&one, &[]);
    c.holds(
        "N6 Hex8 with a non-zero value refused",
        is_gradient_refusal(&r, "Hex8"),
        &format!("{:?}", r.err()),
    );
    // N7 is a row of the ADR 0612 free-plate test (unchanged, running there).
    // N8: the nonlinear static solve.
    let mut m = steel_plate(0.1);
    m.add_load(uniform(n)).unwrap();
    let r = nonlinear::solve(&m, &[], &[], &NewtonOptions::new(1));
    c.holds(
        "N8 nonlinear static solve refused",
        matches!(&r, Err(FemError::InvalidValue { key: "nonlinear", reason }) if reason.contains("gradient")),
        &format!("{:?}", r.as_ref().err()),
    );
    c.finish();
}
