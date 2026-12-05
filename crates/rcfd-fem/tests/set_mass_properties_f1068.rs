//! F-1068 (ADR 1028): the mass, centre of mass and inertia tensor of the elements of an element set
//! (`rcfd_fem::mass::set_mass_properties`) and the parallel-axis rule (`MassProperties::inertia_about`). Checks K1 to K4, M1,
//! M2, P1, R3 and R5 and the negative controls NC1 and NC2 of the registration; the closed forms are those of its A1, A2
//! and A4, the meshes those of its D6.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::element::element_for;
use rcfd_fem::mass::{set_mass_properties, MassProperties};
use rcfd_fem::mesh::{ElementKind, SolidMesh};
use rcfd_fem::{FemError, Material, SolidModel};
use std::f64::consts::PI;

const RHO: f64 = 7850.0;
const EXACT: f64 = 1e-12;
const MESH_LIMIT: f64 = 8e-3;

// The box of A1 (K1).
const BOX_O: Vec3 = [0.1, -0.2, 0.05];
const BOX_L: Vec3 = [0.3, 0.2, 0.5];
const BOX_DIV: [usize; 3] = [3, 2, 4];

// The cylinders of A2 and D6.
const N: usize = 48;
const R_OUT: f64 = 0.06;
const R_IN: f64 = 0.02;
const H: f64 = 0.025;
const SHIFT: Vec3 = [0.01, -0.02, 0.0];
const SQUARE: f64 = 0.025;
const LAYERS: usize = 3;
const Z_LAYERS: usize = 2;

fn steel(rho: f64) -> Material {
    Material::isotropic_elastic(2.0e11, 0.3, rho, 0.0).unwrap()
}

fn model_of(mesh: SolidMesh, rho: f64) -> SolidModel {
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel(rho)).unwrap();
    m
}

/// A1: the box `[o, o + l]` of density `rho`.
fn box_closed(o: Vec3, l: Vec3, rho: f64) -> MassProperties {
    let m = rho * l[0] * l[1] * l[2];
    MassProperties {
        mass: m,
        centre: [o[0] + l[0] / 2.0, o[1] + l[1] / 2.0, o[2] + l[2] / 2.0],
        inertia: [
            [m * (l[1] * l[1] + l[2] * l[2]) / 12.0, 0.0, 0.0],
            [0.0, m * (l[0] * l[0] + l[2] * l[2]) / 12.0, 0.0],
            [0.0, 0.0, m * (l[0] * l[0] + l[1] * l[1]) / 12.0],
        ],
    }
}

/// A4 combining bodies: the sum of masses, the mass-weighted centre and the tensors shifted to it.
fn combine(parts: &[MassProperties]) -> MassProperties {
    let mass: f64 = parts.iter().map(|p| p.mass).sum();
    let mut c = [0.0; 3];
    for p in parts {
        for i in 0..3 {
            c[i] += p.mass * p.centre[i];
        }
    }
    let c = [c[0] / mass, c[1] / mass, c[2] / mass];
    let mut inertia = [[0.0; 3]; 3];
    for p in parts {
        let d = [p.centre[0] - c[0], p.centre[1] - c[1], p.centre[2] - c[2]];
        let dd = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        for i in 0..3 {
            for j in 0..3 {
                let delta = if i == j { dd } else { 0.0 };
                inertia[i][j] += p.inertia[i][j] + p.mass * (delta - d[i] * d[j]);
            }
        }
    }
    MassProperties {
        mass,
        centre: c,
        inertia,
    }
}

/// A2: the cylinder (`polygon = None`) or the prism between the regular `n`-gons (`Some(n)`) of radii `r1 <= r2`, height
/// `h`, axis z, base centre `base`.
fn cylinder_closed(r1: f64, r2: f64, h: f64, base: Vec3, polygon: Option<usize>) -> MassProperties {
    let (area, polar) = match polygon {
        None => (PI * (r2 * r2 - r1 * r1), PI * (r2.powi(4) - r1.powi(4)) / 2.0),
        Some(n) => {
            let t = 2.0 * PI / n as f64;
            let a = |r: f64| n as f64 / 2.0 * r * r * t.sin();
            let j = |r: f64| n as f64 * r.powi(4) * t.sin() * (2.0 + t.cos()) / 12.0;
            (a(r2) - a(r1), j(r2) - j(r1))
        }
    };
    let m = RHO * area * h;
    let izz = RHO * h * polar;
    let ixx = RHO * (h * polar / 2.0 + area * h.powi(3) / 12.0);
    MassProperties {
        mass: m,
        centre: [base[0], base[1], base[2] + h / 2.0],
        inertia: [[ixx, 0.0, 0.0], [0.0, ixx, 0.0], [0.0, 0.0, izz]],
    }
}

/// The registration's comparison: mass relative, centre against `scale`, tensor against the largest diagonal entry.
/// Returns (mass, centre, tensor) errors.
fn errors(got: &MassProperties, want: &MassProperties, scale: f64) -> [f64; 3] {
    let em = (got.mass - want.mass).abs() / want.mass;
    let ec = (0..3)
        .map(|i| (got.centre[i] - want.centre[i]).abs())
        .fold(0.0, f64::max)
        / scale;
    let imax = (0..3).map(|i| want.inertia[i][i]).fold(0.0, f64::max);
    let mut et: f64 = 0.0;
    for i in 0..3 {
        for j in 0..3 {
            et = et.max((got.inertia[i][j] - want.inertia[i][j]).abs() / imax);
        }
    }
    [em, ec, et]
}

/// Relative errors of the mass and the three diagonal moments (M1, M2).
fn moment_errors(got: &MassProperties, want: &MassProperties) -> [f64; 4] {
    let r = |g: f64, w: f64| (g - w).abs() / w.abs();
    [
        r(got.mass, want.mass),
        r(got.inertia[0][0], want.inertia[0][0]),
        r(got.inertia[1][1], want.inertia[1][1]),
        r(got.inertia[2][2], want.inertia[2][2]),
    ]
}

/// The direct quadrature of `int rho r_perp^2` about the axis `axis` through `origin` over the set `all`, with each
/// element's mass rule (written here independently of `inertia_about`).
fn direct_about(model: &SolidModel, axis: Vec3, origin: Vec3) -> f64 {
    let mesh = model.mesh();
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    let n = [axis[0] / len, axis[1] / len, axis[2] / len];
    let mut sum = 0.0;
    for &e in mesh.element_set("all").unwrap() {
        let el = element_for(mesh.element_kind(e));
        let coords: Vec<Vec3> = mesh.element_nodes(e).iter().map(|&k| mesh.nodes()[k]).collect();
        let rho = model.material_of(e).unwrap().density();
        for ip in el.integration_points(&coords, el.mass_rule()).unwrap() {
            let y = [
                ip.geometry.x[0] - origin[0],
                ip.geometry.x[1] - origin[1],
                ip.geometry.x[2] - origin[2],
            ];
            let yn = y[0] * n[0] + y[1] * n[1] + y[2] * n[2];
            let yy = y[0] * y[0] + y[1] * y[1] + y[2] * y[2];
            sum += rho * ip.weight * (yy - yn * yn);
        }
    }
    sum
}

fn box_mesh(kind: ElementKind, o: Vec3, l: Vec3, div: [usize; 3]) -> SolidMesh {
    match kind {
        ElementKind::Hex8 => hex_box(o, l, div).unwrap(),
        ElementKind::Tet4 => tet_box(o, l, div).unwrap(),
        ElementKind::Tet10 => upgrade_to_tet10(&tet_box(o, l, div).unwrap()).unwrap().0,
        _ => unreachable!(),
    }
}

/// The quadrilaterals of the plane of D6 (counter-clockwise corners): the O-grid of the solid cylinder or the rings of
/// the hollow one.
fn quads(hollow: bool) -> Vec<[[f64; 2]; 4]> {
    let theta = 2.0 * PI / N as f64;
    let mut out = Vec::new();
    if hollow {
        let r = |k: usize| R_IN + k as f64 * (R_OUT - R_IN) / LAYERS as f64;
        let p = |k: usize, j: usize| {
            let a = j as f64 * theta;
            [r(k) * a.cos(), r(k) * a.sin()]
        };
        for k in 0..LAYERS {
            for j in 0..N {
                out.push([p(k, j), p(k + 1, j), p(k + 1, j + 1), p(k, j + 1)]);
            }
        }
        return out;
    }
    let q = N / 4;
    let t = |i: usize| (-PI / 4.0 + i as f64 * theta).tan();
    // The square.
    for i in 0..q {
        for j in 0..q {
            let s = |a: usize, b: usize| [SQUARE * t(a), SQUARE * t(b)];
            out.push([s(i, j), s(i + 1, j), s(i + 1, j + 1), s(i, j + 1)]);
        }
    }
    // The block on the side x = SQUARE, then its three quarter turns.
    let mut block = Vec::new();
    let node = |l: usize, j: usize| {
        let phi = -PI / 4.0 + j as f64 * theta;
        let f = l as f64 / LAYERS as f64;
        let sq = [SQUARE, SQUARE * t(j)];
        let ci = [R_OUT * phi.cos(), R_OUT * phi.sin()];
        [(1.0 - f) * sq[0] + f * ci[0], (1.0 - f) * sq[1] + f * ci[1]]
    };
    for l in 0..LAYERS {
        for j in 0..q {
            block.push([node(l, j), node(l + 1, j), node(l + 1, j + 1), node(l, j + 1)]);
        }
    }
    let turn = |p: [f64; 2]| [-p[1], p[0]];
    for _ in 0..4 {
        out.extend(block.iter().copied());
        for c in block.iter_mut() {
            *c = [turn(c[0]), turn(c[1]), turn(c[2]), turn(c[3])];
        }
    }
    out
}

fn signed_volume(p: [Vec3; 4]) -> f64 {
    let a = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
    let b = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
    let c = [p[3][0] - p[0][0], p[3][1] - p[0][1], p[3][2] - p[0][2]];
    a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])
}

/// The cylinder meshes of D6 (element soup), shifted by `SHIFT`, with the element set `all`.
fn cylinder_mesh(kind: ElementKind, hollow: bool) -> SolidMesh {
    let mut nodes: Vec<Vec3> = Vec::new();
    let mut conn: Vec<usize> = Vec::new();
    let at = |p: [f64; 2], z: f64| [p[0] + SHIFT[0], p[1] + SHIFT[1], z + SHIFT[2]];
    for quad in quads(hollow) {
        for k in 0..Z_LAYERS {
            let z0 = k as f64 * H / Z_LAYERS as f64;
            let z1 = (k + 1) as f64 * H / Z_LAYERS as f64;
            if kind == ElementKind::Hex8 {
                for z in [z0, z1] {
                    for c in quad {
                        conn.push(nodes.len());
                        nodes.push(at(c, z));
                    }
                }
            } else {
                for tri in [[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]] {
                    let (a, b, c) = (at(tri[0], z0), at(tri[1], z0), at(tri[2], z0));
                    let (a1, b1, c1) = (at(tri[0], z1), at(tri[1], z1), at(tri[2], z1));
                    for mut t in [[a, b, c, a1], [b, c, a1, b1], [c, a1, b1, c1]] {
                        if signed_volume(t) < 0.0 {
                            t.swap(1, 2);
                        }
                        for p in t {
                            conn.push(nodes.len());
                            nodes.push(p);
                        }
                    }
                }
            }
        }
    }
    let mut mesh = SolidMesh::new(nodes).unwrap();
    let block = if kind == ElementKind::Hex8 {
        ElementKind::Hex8
    } else {
        ElementKind::Tet4
    };
    mesh.add_block(block, conn).unwrap();
    let ne = mesh.n_elements();
    mesh.add_element_set("all", (0..ne).collect()).unwrap();
    if kind == ElementKind::Tet10 {
        upgrade_to_tet10(&mesh).unwrap().0
    } else {
        mesh
    }
}

const KINDS: [ElementKind; 3] = [ElementKind::Hex8, ElementKind::Tet4, ElementKind::Tet10];

#[test]
#[ignore = "ADR 1028 amendment 1: record of the registered run; NC1 moved an interior node, which does not change the meshed solid"]
fn k1_box_three_kinds() {
    let want = box_closed(BOX_O, BOX_L, RHO);
    let scale = 0.5;
    let mut ok = 0;
    for kind in KINDS {
        let model = model_of(box_mesh(kind, BOX_O, BOX_L, BOX_DIV), RHO);
        let got = set_mass_properties(&model, "all").unwrap();
        let e = errors(&got, &want, scale);
        println!(
            "K1 {kind:?}: mass {:e}, centre {:e}, tensor {:e}; mass {}",
            e[0], e[1], e[2], got.mass
        );
        if e.iter().all(|&x| x <= EXACT) {
            ok += 1;
        }
    }
    // NC1: one interior node of the Hex8 box moved by 1e-6 m along x: the comparator sees it.
    let mut mesh = hex_box(BOX_O, BOX_L, BOX_DIV).unwrap();
    let interior = mesh
        .nodes()
        .iter()
        .position(|p| (0..3).all(|i| p[i] > BOX_O[i] + 1e-9 && p[i] < BOX_O[i] + BOX_L[i] - 1e-9))
        .unwrap();
    let mut nodes = mesh.nodes().to_vec();
    nodes[interior][0] += 1e-6;
    let mut moved = SolidMesh::new(nodes).unwrap();
    for b in mesh.blocks() {
        moved.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    let ne = moved.n_elements();
    moved.add_element_set("all", (0..ne).collect()).unwrap();
    mesh = moved;
    let nc = errors(&set_mass_properties(&model_of(mesh, RHO), "all").unwrap(), &want, scale);
    println!(
        "NC1 moved node: mass {:e}, centre {:e}, tensor {:e}",
        nc[0], nc[1], nc[2]
    );
    assert!(
        nc[1] > EXACT || nc[2] > EXACT,
        "NC1: the comparator must see the moved node"
    );
    assert_eq!(ok, 3, "K1: {ok} of 3 kinds within {EXACT:e}");
}

#[test]
fn k2_two_materials() {
    let (o, l) = ([0.0, 0.0, 0.0], [0.4, 0.2, 0.5]);
    let (rho_lo, rho_hi) = (7850.0, 2700.0);
    let mut mesh = hex_box(o, l, [4, 2, 4]).unwrap();
    let (mut lo, mut hi) = (Vec::new(), Vec::new());
    for e in 0..mesh.n_elements() {
        let nodes = mesh.element_nodes(e);
        let x: f64 = nodes.iter().map(|&k| mesh.nodes()[k][0]).sum::<f64>() / nodes.len() as f64;
        if x < 0.2 {
            lo.push(e)
        } else {
            hi.push(e)
        }
    }
    mesh.add_element_set("lo", lo).unwrap();
    mesh.add_element_set("hi", hi).unwrap();
    let mut model = SolidModel::new(mesh);
    model.add_material("lo", steel(rho_lo)).unwrap();
    model.add_material("hi", steel(rho_hi)).unwrap();
    let half = [0.2, 0.2, 0.5];
    let want_lo = box_closed(o, half, rho_lo);
    let want_hi = box_closed([0.2, 0.0, 0.0], half, rho_hi);
    let want_all = combine(&[want_lo, want_hi]);
    let e_all = errors(&set_mass_properties(&model, "all").unwrap(), &want_all, 0.5);
    let e_hi = errors(&set_mass_properties(&model, "hi").unwrap(), &want_hi, 0.5);
    println!("K2 all: {e_all:?}; hi: {e_hi:?}");
    assert!(
        e_all.iter().chain(e_hi.iter()).all(|&x| x <= EXACT),
        "K2 above {EXACT:e}"
    );
}

#[test]
fn k3_to_m2_cylinders() {
    let mut fails = Vec::new();
    for (hollow, r1, name) in [(false, 0.0, "solid"), (true, R_IN, "hollow")] {
        let poly = cylinder_closed(r1, R_OUT, H, SHIFT, Some(N));
        let cyl = cylinder_closed(r1, R_OUT, H, SHIFT, None);
        for kind in KINDS {
            let got = set_mass_properties(&model_of(cylinder_mesh(kind, hollow), RHO), "all").unwrap();
            let k = errors(&got, &poly, 2.0 * R_OUT);
            let m = moment_errors(&got, &cyl);
            let mc = errors(&got, &cyl, 2.0 * R_OUT);
            // Products of the tensor against the cylinder: the off-diagonal entries only.
            let imax = cyl.inertia[0][0].max(cyl.inertia[2][2]);
            let mut products: f64 = 0.0;
            for i in 0..3 {
                for j in 0..3 {
                    if i != j {
                        products = products.max(got.inertia[i][j].abs() / imax);
                    }
                }
            }
            println!(
                "{} {name} {kind:?}: polygon mass {:e} centre {:e} tensor {:e}; cylinder mass {:e} Ixx {:e} Iyy {:e} Izz {:e}, centre {:e}, products {:e}",
                if hollow { "K4/M2" } else { "K3/M1" },
                k[0],
                k[1],
                k[2],
                m[0],
                m[1],
                m[2],
                m[3],
                mc[1],
                products
            );
            if !k.iter().all(|&x| x <= EXACT) {
                fails.push(format!("{name} {kind:?} against the polygon: {k:?}"));
            }
            if !(m.iter().all(|&x| x <= MESH_LIMIT) && mc[1] <= EXACT && products <= EXACT) {
                fails.push(format!(
                    "{name} {kind:?} against the cylinder: {m:?}, centre {:e}, products {products:e}",
                    mc[1]
                ));
            }
        }
    }
    // NC2: the Hex8 solid cylinder against the 47-gon.
    let got = set_mass_properties(&model_of(cylinder_mesh(ElementKind::Hex8, false), RHO), "all").unwrap();
    let nc = errors(&got, &cylinder_closed(0.0, R_OUT, H, SHIFT, Some(47)), 2.0 * R_OUT);
    println!("NC2 against the 47-gon: mass {:e}", nc[0]);
    assert!(nc[0] > EXACT, "NC2: the 47-gon must differ");
    assert!(fails.is_empty(), "K3, K4, M1, M2: {fails:#?}");
}

#[test]
fn p1_parallel_axis() {
    let mut fails = Vec::new();
    // (a) the Hex8 solid cylinder about z through (0.11, -0.02, 0), at 0.1 from its axis.
    let model = model_of(cylinder_mesh(ElementKind::Hex8, false), RHO);
    let props = set_mass_properties(&model, "all").unwrap();
    let (axis, origin) = ([0.0, 0.0, 1.0], [0.11, -0.02, 0.0]);
    let got = props.inertia_about(axis, origin).unwrap();
    let direct = direct_about(&model, axis, origin);
    let poly = cylinder_closed(0.0, R_OUT, H, SHIFT, Some(N));
    let closed = poly.inertia[2][2] + poly.mass * 0.1 * 0.1;
    // (b) the Tet10 box of K1 about (1, 2, 2)/3 through (0.2, 0.1, -0.3).
    let model_b = model_of(box_mesh(ElementKind::Tet10, BOX_O, BOX_L, BOX_DIV), RHO);
    let props_b = set_mass_properties(&model_b, "all").unwrap();
    let (axis_b, origin_b) = ([1.0, 2.0, 2.0], [0.2, 0.1, -0.3]);
    let got_b = props_b.inertia_about(axis_b, origin_b).unwrap();
    let direct_b = direct_about(&model_b, axis_b, origin_b);
    let bx = box_closed(BOX_O, BOX_L, RHO);
    let n = [1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0];
    let d = [
        bx.centre[0] - origin_b[0],
        bx.centre[1] - origin_b[1],
        bx.centre[2] - origin_b[2],
    ];
    let dn = d[0] * n[0] + d[1] * n[1] + d[2] * n[2];
    let dd = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
    let mut nin = 0.0;
    for i in 0..3 {
        nin += n[i] * bx.inertia[i][i] * n[i];
    }
    let closed_b = nin + bx.mass * (dd - dn * dn);
    for (what, g, w) in [
        ("(a) direct", got, direct),
        ("(a) closed form", got, closed),
        ("(b) direct", got_b, direct_b),
        ("(b) closed form", got_b, closed_b),
    ] {
        let e = (g - w).abs() / w.abs();
        println!("P1 {what}: {g} against {w}, relative {e:e}");
        if e > EXACT {
            fails.push(format!("{what}: {e:e}"));
        }
    }
    assert!(fails.is_empty(), "P1: {fails:?}");
}

#[test]
fn r3_r5_library_refusals() {
    // R3: K2's box with `hi` at density 0.
    let mut mesh = hex_box([0.0; 3], [0.4, 0.2, 0.5], [4, 2, 4]).unwrap();
    let (mut lo, mut hi) = (Vec::new(), Vec::new());
    for e in 0..mesh.n_elements() {
        let nodes = mesh.element_nodes(e);
        let x: f64 = nodes.iter().map(|&k| mesh.nodes()[k][0]).sum::<f64>() / nodes.len() as f64;
        if x < 0.2 {
            lo.push(e)
        } else {
            hi.push(e)
        }
    }
    mesh.add_element_set("lo", lo).unwrap();
    mesh.add_element_set("hi", hi).unwrap();
    let mut model = SolidModel::new(mesh);
    model.add_material("lo", steel(RHO)).unwrap();
    model.add_material("hi", steel(0.0)).unwrap();
    let all = set_mass_properties(&model, "all");
    println!("R3 all: {all:?}");
    let r3a = matches!(&all, Err(FemError::InvalidValue { key: "density", reason }) if reason.contains("'hi'"));
    let lo_props = set_mass_properties(&model, "lo").unwrap();
    let r3b = errors(&lo_props, &box_closed([0.0; 3], [0.2, 0.2, 0.5], RHO), 0.5)
        .iter()
        .all(|&x| x <= EXACT);
    println!("R3 lo accepted: {lo_props:?}");

    // R5: a Beam2 element in the set; an unknown set.
    let mut beam = SolidMesh::new(vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]).unwrap();
    beam.add_block(ElementKind::Beam2, vec![0, 1]).unwrap();
    beam.add_element_set("all", vec![0]).unwrap();
    let b = set_mass_properties(&SolidModel::new(beam), "all");
    println!("R5 beam: {b:?}");
    let r5a = matches!(&b, Err(FemError::InvalidValue { reason, .. }) if reason.contains("Beam2"));
    let u = set_mass_properties(&model, "nope");
    println!("R5 unknown: {u:?}");
    let r5b = matches!(&u, Err(FemError::UnknownSet { name, .. }) if name == "nope");
    assert!(r3a && r3b, "R3: {r3a} {r3b}");
    assert!(r5a && r5b, "R5: {r5a} {r5b}");
}

/// ADR 1028 amendment 1: K1 unchanged, with NC1' (the corner node `o + L` of the Hex8 box moved by 1e-6 m along +x).
#[test]
fn k1_box_three_kinds_nc1_corrected() {
    let want = box_closed(BOX_O, BOX_L, RHO);
    let scale = 0.5;
    let mut ok = 0;
    for kind in KINDS {
        let model = model_of(box_mesh(kind, BOX_O, BOX_L, BOX_DIV), RHO);
        let got = set_mass_properties(&model, "all").unwrap();
        let e = errors(&got, &want, scale);
        println!("K1 {kind:?}: mass {:e}, centre {:e}, tensor {:e}", e[0], e[1], e[2]);
        if e.iter().all(|&x| x <= EXACT) {
            ok += 1;
        }
    }
    let mesh = hex_box(BOX_O, BOX_L, BOX_DIV).unwrap();
    let corner = [BOX_O[0] + BOX_L[0], BOX_O[1] + BOX_L[1], BOX_O[2] + BOX_L[2]];
    let at = mesh
        .nodes()
        .iter()
        .position(|p| (0..3).all(|i| (p[i] - corner[i]).abs() < 1e-9))
        .unwrap();
    let mut nodes = mesh.nodes().to_vec();
    nodes[at][0] += 1e-6;
    let mut moved = SolidMesh::new(nodes).unwrap();
    for b in mesh.blocks() {
        moved.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    let ne = moved.n_elements();
    moved.add_element_set("all", (0..ne).collect()).unwrap();
    let nc = errors(
        &set_mass_properties(&model_of(moved, RHO), "all").unwrap(),
        &want,
        scale,
    );
    println!(
        "NC1' moved corner node: mass {:e}, centre {:e}, tensor {:e}",
        nc[0], nc[1], nc[2]
    );
    assert!(
        nc[1] > EXACT || nc[2] > EXACT,
        "NC1': the comparator must see the moved corner node"
    );
    assert_eq!(ok, 3, "K1: {ok} of 3 kinds within {EXACT:e}");
}
