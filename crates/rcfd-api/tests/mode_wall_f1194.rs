//! ADR 1151, F-1194: mode shapes mapped to a CFD wall from 6-node and 8-node faces by their quadratic shape functions
//! (`rcfd_api::mode_wall::map_modes_quadratic`). Checks Q1 to Q6 and the negative controls N1 to N3 of the registration;
//! every value is printed.

use rcfd_api::mode_wall::{map_modes, map_modes_quadratic, modal_shapes, ModeShapes, WallModes};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::hex20::{upgrade_to_hex20, upgrade_to_hex20_mapped};
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::modal::ModalOptions;
use rcfd_fem::rotating::{RotatingOptions, RotatingPart, SpeedModes};
use rcfd_fem::{Constraint, ElementKind, FaceRef, Load, Material, SolidMesh, SolidModel};
use rcfd_fv::cosim::{MapMethod, MapSettings, Unmapped};
use rcfd_linalg::eigen::ResidualTest;
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use rcfd_mesh::Mesh;
use std::collections::HashMap;
use std::f64::consts::PI;

struct Checks(Vec<String>);

impl Checks {
    fn new() -> Self {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{name}: {value:.4e} (limit {limit:.1e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name}: {value:e} > {limit:e}"));
        }
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value > limit;
        println!(
            "{name}: {value:.4e} (above {limit:.1e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name}: {value:e} <= {limit:e}"));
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

// ------------------------------------------------------------------------------------- the twisted strip and its copies

const CHORD: f64 = 0.05;
const THICK: f64 = 0.001;
const SPAN: f64 = 0.15;
const ORIGIN: Vec3 = [-0.5 * CHORD, 0.0, -0.5 * THICK];
const CELLS: [usize; 3] = [12, 36, 1];

/// The mid-surface point and unit normal at span `r`, chord `s` (ADR 1120's strip, ADR 0473 arithmetic 7).
fn surface(r: f64, s: f64) -> (Vec3, Vec3) {
    let th = (PI / 6.0) * r / SPAN;
    let dth = (PI / 6.0) / SPAN;
    let x = [r, s * th.cos(), s * th.sin()];
    let n = [-s * dth, -th.sin(), th.cos()];
    let l = vec3::norm(n);
    (x, [n[0] / l, n[1] / l, n[2] / l])
}

/// The map of parameters `(chord, span, thickness)` to space (ADR 1120's `strip()`).
fn place(p: Vec3) -> Vec3 {
    let (x, n) = surface(p[1], p[0]);
    vec3::sub(x, vec3::scale(n, p[2]))
}

/// A strip: the model and the parameters of every node.
struct Strip {
    name: &'static str,
    model: SolidModel,
    params: Vec<Vec3>,
}

fn model(mesh: SolidMesh) -> SolidModel {
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(2.0e11, 0.3, 7850.0, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("ymin", c, 0.0)).unwrap();
    }
    m
}

/// `mesh` with every node moved by `place`, blocks and sets kept.
fn remap(mesh: &SolidMesh) -> SolidMesh {
    let mut out = SolidMesh::new(mesh.nodes().iter().map(|&p| place(p)).collect()).unwrap();
    for b in mesh.blocks() {
        out.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for n in mesh.node_set_names() {
        out.add_node_set(n, mesh.node_set(n).unwrap().to_vec()).unwrap();
    }
    for n in mesh.element_set_names() {
        out.add_element_set(n, mesh.element_set(n).unwrap().to_vec()).unwrap();
    }
    for n in mesh.surface_set_names() {
        out.add_surface_set(n, mesh.surface_set(n).unwrap().to_vec()).unwrap();
    }
    out
}

/// H: the Hex20 strip of ADR 1120.
fn strip_hex20() -> Strip {
    let base = hex_box(ORIGIN, [CHORD, SPAN, THICK], CELLS).unwrap();
    Strip {
        name: "Hex20",
        model: model(upgrade_to_hex20_mapped(&base, place).unwrap().0),
        params: upgrade_to_hex20(&base).unwrap().0.nodes().to_vec(),
    }
}

/// T: its Tet10 copy (the Kuhn split of the same box, mid-edge nodes at the parameter midpoints, then moved).
fn strip_tet10() -> Strip {
    let t10 = upgrade_to_tet10(&tet_box(ORIGIN, [CHORD, SPAN, THICK], CELLS).unwrap())
        .unwrap()
        .0;
    Strip {
        name: "Tet10",
        model: model(remap(&t10)),
        params: t10.nodes().to_vec(),
    }
}

/// W: its Wedge15 copy (two wedges per cell over the parameter triangles `(c00, c10, c11)`, `(c00, c11, c01)`); set `zmax`
/// is the top face (face 1) of every wedge.
fn strip_wedge15() -> Strip {
    let [nx, ny, _] = CELLS;
    let (dx, dy) = (CHORD / nx as f64, SPAN / ny as f64);
    let mut params = Vec::new();
    for k in 0..2 {
        for j in 0..=ny {
            for i in 0..=nx {
                params.push([ORIGIN[0] + i as f64 * dx, j as f64 * dy, ORIGIN[2] + k as f64 * THICK]);
            }
        }
    }
    let id = |i: usize, j: usize, k: usize| (k * (ny + 1) + j) * (nx + 1) + i;
    let edges = [[0, 1], [1, 2], [2, 0], [3, 4], [4, 5], [5, 3], [0, 3], [1, 4], [2, 5]];
    let mut mids: HashMap<(usize, usize), usize> = HashMap::new();
    let mut conn = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            for tri in [
                [(i, j), (i + 1, j), (i + 1, j + 1)],
                [(i, j), (i + 1, j + 1), (i, j + 1)],
            ] {
                let mut v: Vec<usize> = (0..2)
                    .flat_map(|k| tri.iter().map(move |&(a, b)| id(a, b, k)))
                    .collect();
                for [a, b] in edges {
                    let key = (v[a].min(v[b]), v[a].max(v[b]));
                    let node = *mids.entry(key).or_insert_with(|| {
                        let (p, q) = (params[key.0], params[key.1]);
                        params.push(vec3::scale(vec3::add(p, q), 0.5));
                        params.len() - 1
                    });
                    v.push(node);
                }
                conn.extend(v);
            }
        }
    }
    let mut mesh = SolidMesh::new(params.iter().map(|&p| place(p)).collect()).unwrap();
    mesh.add_block(ElementKind::Wedge15, conn).unwrap();
    let ne = mesh.n_elements();
    mesh.add_element_set("all", (0..ne).collect()).unwrap();
    mesh.add_node_set("ymin", (0..params.len()).filter(|&n| params[n][1] == 0.0).collect())
        .unwrap();
    mesh.add_surface_set("zmax", (0..ne).map(|element| FaceRef { element, face: 1 }).collect())
        .unwrap();
    Strip {
        name: "Wedge15",
        model: model(mesh),
        params,
    }
}

/// W200 and W50: ADR 1120's wall, 10 x `n` x 1 cells on the fluid side of `zmax`, patch `zmin`.
fn strip_wall(n: usize) -> Mesh {
    strip_wall_cells(10, n)
}

/// W40x400 (ADR 1151 amendment 1): the same wall with `nc` cells along the chord and `n` along the span.
fn strip_wall_cells(nc: usize, n: usize) -> Mesh {
    let b = box_mesh([nc, n, 1], [CHORD, SPAN, 0.01], [Grading::Uniform; 3]).unwrap();
    warp(&b, |p| {
        let (x, n) = surface(p[1], p[0] - 0.5 * CHORD);
        vec3::sub(x, vec3::scale(n, p[2] + 0.5 * THICK))
    })
    .unwrap()
}

/// The test's own face functions of the `zmax` face that holds the parameter point `(s, r)`: its nodes and weights
/// (Tri6 `L_i (2 L_i - 1)`, `4 L_i L_j` from the barycentric coordinates of the parameter triangle; the 8-node serendipity
/// functions from the parameter rectangle).
fn locate(st: &Strip, s: f64, r: f64) -> (Vec<usize>, Vec<f64>) {
    let mesh = st.model.mesh();
    let q = |n: usize| [st.params[n][0], st.params[n][1]];
    for &f in mesh.surface_set("zmax").unwrap() {
        let v = mesh.face_nodes(f);
        let (c0, c1, c2) = (q(v[0]), q(v[1]), q(v[2]));
        if v.len() == 6 {
            let det = (c1[0] - c0[0]) * (c2[1] - c0[1]) - (c2[0] - c0[0]) * (c1[1] - c0[1]);
            let l1 = ((s - c0[0]) * (c2[1] - c0[1]) - (c2[0] - c0[0]) * (r - c0[1])) / det;
            let l2 = ((c1[0] - c0[0]) * (r - c0[1]) - (s - c0[0]) * (c1[1] - c0[1])) / det;
            let l = [1.0 - l1 - l2, l1, l2];
            if l.iter().all(|&x| x >= -1e-9) {
                let w = vec![
                    l[0] * (2.0 * l[0] - 1.0),
                    l[1] * (2.0 * l[1] - 1.0),
                    l[2] * (2.0 * l[2] - 1.0),
                    4.0 * l[0] * l[1],
                    4.0 * l[1] * l[2],
                    4.0 * l[2] * l[0],
                ];
                return (v, w);
            }
        } else {
            let c3 = q(v[3]);
            let (e1, e2) = ([c1[0] - c0[0], c1[1] - c0[1]], [c3[0] - c0[0], c3[1] - c0[1]]);
            let d = [s - c0[0], r - c0[1]];
            let u = 2.0 * (d[0] * e1[0] + d[1] * e1[1]) / (e1[0] * e1[0] + e1[1] * e1[1]) - 1.0;
            let t = 2.0 * (d[0] * e2[0] + d[1] * e2[1]) / (e2[0] * e2[0] + e2[1] * e2[1]) - 1.0;
            if u.abs() <= 1.0 + 1e-9 && t.abs() <= 1.0 + 1e-9 {
                let corner = |a: f64, b: f64| (1.0 + u * a) * (1.0 + t * b) * (u * a + t * b - 1.0) / 4.0;
                let w = vec![
                    corner(-1.0, -1.0),
                    corner(1.0, -1.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                    (1.0 - u * u) * (1.0 - t) / 2.0,
                    (1.0 + u) * (1.0 - t * t) / 2.0,
                    (1.0 - u * u) * (1.0 + t) / 2.0,
                    (1.0 - u) * (1.0 - t * t) / 2.0,
                ];
                return (v, w);
            }
        }
    }
    panic!("{}: no face of zmax holds ({s}, {r})", st.name)
}

/// Won: the 10 x 50 x 1 box warped so that its `zmin` points lie on the FE's own quadratic surface; with the test's own
/// face functions at each of those points, keyed by the bits of the point.
type Expected = HashMap<[u64; 3], (Vec<usize>, Vec<f64>)>;

fn wall_on(st: &Strip) -> (Mesh, Expected) {
    let b = box_mesh([10, 50, 1], [CHORD, SPAN, 0.01], [Grading::Uniform; 3]).unwrap();
    let nodes = st.model.mesh().nodes();
    let on = |p: Vec3| {
        let (s, r) = (p[0] - 0.5 * CHORD, p[1]);
        let (v, w) = locate(st, s, r);
        let x = v
            .iter()
            .zip(&w)
            .fold(vec3::ZERO, |a, (&n, &wa)| vec3::add(a, vec3::scale(nodes[n], wa)));
        (vec3::sub(x, vec3::scale(surface(r, s).1, p[2])), v, w)
    };
    let mut expected = HashMap::new();
    for &p in b.points() {
        if p[2] == 0.0 {
            let (x, v, w) = on(p);
            expected.insert(x.map(f64::to_bits), (v, w));
        }
    }
    (warp(&b, |p| on(p).0).unwrap(), expected)
}

// ---------------------------------------------------------------------------------------------------------- the fields

fn lcg(seed: u64) -> impl FnMut() -> f64 {
    let mut s = seed;
    move || {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (s >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
}

/// Two modes of LCG nodal fields (seed 1194), `re` and `im`.
fn lcg_shapes(n: usize) -> ModeShapes {
    let mut next = lcg(1194);
    let mut field = || -> Vec<Vec3> { (0..n).map(|_| [next(), next(), next()]).collect() };
    let re = vec![field(), field()];
    let im = vec![field(), field()];
    ModeShapes {
        frequencies: vec![0.0, 0.0],
        index: vec![0, 1],
        re,
        im: Some(im),
    }
}

/// An LCG force per wall face (seed 1194).
fn forces(n: usize) -> Vec<Vec3> {
    let mut next = lcg(1194);
    (0..n).map(|_| [next(), next(), next()]).collect()
}

fn max_diff(a: &[Vec3], b: &[Vec3]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(p, q)| vec3::norm(vec3::sub(*p, *q)))
        .fold(0.0, f64::max)
}

fn largest(v: &[Vec3]) -> f64 {
    v.iter().map(|p| vec3::norm(*p)).fold(0.0, f64::max)
}

fn quadratic(st: &Strip, s: &ModeShapes, wall: &Mesh) -> WallModes {
    map_modes_quadratic(&st.model, s, "zmax", wall, "zmin", &MapSettings::projection(1e-5)).unwrap()
}

// ------------------------------------------------------------------------------------------------------------------ Q1

/// The largest difference, relative to the largest nodal value, between every mapped field of `w` and the test's own
/// evaluation at the points of Won.
fn q1_defect(w: &WallModes, s: &ModeShapes, expected: &Expected) -> f64 {
    let mut worst: f64 = 0.0;
    let im = s.im.as_ref().unwrap();
    let wim = w.im.as_ref().unwrap();
    for k in 0..s.re.len() {
        for (field, got) in [(&s.re[k], &w.re[k]), (&im[k], &wim[k])] {
            let want: Vec<Vec3> = w
                .points
                .iter()
                .map(|p| {
                    let (v, wt) = &expected[&p.map(f64::to_bits)];
                    v.iter()
                        .zip(wt)
                        .fold(vec3::ZERO, |a, (&n, &x)| vec3::add(a, vec3::scale(field[n], x)))
                })
                .collect();
            worst = worst.max(max_diff(got, &want) / largest(field));
        }
    }
    worst
}

#[test]
fn q1_values_at_the_nearest_point_of_the_curved_face() {
    let mut c = Checks::new();
    for st in [strip_hex20(), strip_tet10(), strip_wedge15()] {
        let s = lcg_shapes(st.model.mesh().nodes().len());
        let (wall, expected) = wall_on(&st);
        let w = quadratic(&st, &s, &wall);
        c.holds(
            &format!("Q1 {} points", st.name),
            w.points.len() == expected.len(),
            &format!("{} wall points, {} evaluated", w.points.len(), expected.len()),
        );
        println!("Q1 {}: largest distance {:.4e} m", st.name, w.largest_distance);
        c.at_most(&format!("Q1 {}", st.name), q1_defect(&w, &s, &expected), 1e-12);
        if st.name == "Hex20" {
            let d = map_modes(&st.model, &s, "zmax", &wall, "zmin", &MapSettings::projection(1e-5)).unwrap();
            c.above("N1 Hex20 default map", q1_defect(&d, &s, &expected), 1e-12);
        }
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------------ Q2

fn rigid(x: Vec3) -> Vec3 {
    let (t, w, o) = ([0.3, -0.2, 0.5], [0.4, 0.1, -0.7], [0.07, 0.02, -0.01]);
    vec3::add(t, vec3::cross(w, vec3::sub(x, o)))
}

fn rigid_defect(w: &WallModes, model: &SolidModel) -> f64 {
    let nodal: Vec<Vec3> = model.mesh().nodes().iter().map(|&x| rigid(x)).collect();
    let d = w.map_nodal(&nodal).unwrap();
    let o = [0.07, 0.02, -0.01];
    let r = w
        .points
        .iter()
        .map(|&p| vec3::norm(vec3::sub(p, o)))
        .fold(0.0, f64::max);
    let scale = vec3::norm([0.3, -0.2, 0.5]) + vec3::norm([0.4, 0.1, -0.7]) * r;
    let want: Vec<Vec3> = w.points.iter().map(|&p| rigid(p)).collect();
    max_diff(&d, &want) / scale
}

#[test]
fn q2_rigid_motions() {
    let mut c = Checks::new();
    let wall = strip_wall(200);
    for st in [strip_hex20(), strip_tet10(), strip_wedge15()] {
        let s = lcg_shapes(st.model.mesh().nodes().len());
        let w = quadratic(&st, &s, &wall);
        println!("Q2 {}: largest distance {:.4e} m", st.name, w.largest_distance);
        c.at_most(&format!("Q2 {}", st.name), rigid_defect(&w, &st.model), 1e-12);
        if st.name == "Hex20" {
            let plain = MapSettings {
                method: MapMethod::Projection { correct_offset: false },
                max_distance: 1e-5,
                unmapped: Unmapped::Refuse,
            };
            let w = map_modes_quadratic(&st.model, &s, "zmax", &wall, "zmin", &plain).unwrap();
            c.above(
                "N2 Hex20 without the offset correction",
                rigid_defect(&w, &st.model),
                1e-12,
            );
        }
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------------ Q3

/// `|Q - sum_f F_f . d_f| / sum_f |F_f| |d_f|` per mode and part.
fn conservation(w: &WallModes, f: &[Vec3]) -> Vec<(f64, f64)> {
    let q = w.generalised_forces(f).unwrap();
    let work = |pts: &[Vec3]| {
        let (mut sum, mut abs) = (0.0, 0.0);
        for (face, ff) in w.faces.iter().zip(f) {
            let d = vec3::scale(
                face.iter().fold([0.0; 3], |a, &p| vec3::add(a, pts[p])),
                1.0 / face.len() as f64,
            );
            sum += vec3::dot(*ff, d);
            abs += vec3::norm(*ff) * vec3::norm(d);
        }
        (sum, abs)
    };
    let im = w.im.as_ref().unwrap();
    (0..w.re.len())
        .map(|k| {
            let (s, a) = work(&w.re[k]);
            let (si, ai) = work(&im[k]);
            ((q[k].0 - s).abs() / a, (q[k].1 - si).abs() / ai)
        })
        .collect()
}

#[test]
fn q3_generalised_force_conserved() {
    let mut c = Checks::new();
    let wall = strip_wall(200);
    for st in [strip_hex20(), strip_tet10(), strip_wedge15()] {
        let s = lcg_shapes(st.model.mesh().nodes().len());
        let w = quadratic(&st, &s, &wall);
        for (k, (re, im)) in conservation(&w, &forces(w.faces.len())).into_iter().enumerate() {
            c.at_most(&format!("Q3 {} mode {} re", st.name, k + 1), re, 1e-12);
            c.at_most(&format!("Q3 {} mode {} im", st.name, k + 1), im, 1e-12);
        }
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------- Q4, Q5

/// Four modes of the strip at 240 rad/s about z through the origin (ADR 1120's options).
fn strip_shapes(m: &SolidModel) -> ModeShapes {
    let o = RotatingOptions::new(6).modal(
        ModalOptions::new(6)
            .residual_test(ResidualTest::Backward)
            .tolerance(1e-10),
    );
    let r = match RotatingPart::new(m, [0.0, 0.0, 1.0], [0.0; 3], &o)
        .unwrap()
        .modes(240.0)
        .unwrap()
    {
        SpeedModes::Modes(r) => r,
        SpeedModes::LossOfStiffness(l) => panic!("loss {l:?}"),
    };
    let mut s = modal_shapes(m, &r);
    s.frequencies.truncate(4);
    s.index.truncate(4);
    s.re.truncate(4);
    println!("strip at 240 rad/s, Hz: {:?}", s.frequencies);
    s
}

/// `Q_FE,k`: the modes against the FE consistent load of `p` on `zmax` (`nodal_load_vector` of a copy of the model).
fn fe_forces(m: &SolidModel, s: &ModeShapes, p: f64) -> Vec<f64> {
    let mut ml = m.clone();
    ml.add_load(Load::pressure("zmax", p)).unwrap();
    let f = nodal_load_vector(&ml, &[]).unwrap();
    let dofs = ml.dof_map();
    s.re.iter()
        .map(|phi| {
            phi.iter()
                .enumerate()
                .map(|(n, v)| {
                    (0..3)
                        .map(|c| dofs.equation(n, c).map_or(0.0, |e| v[c] * f[e]))
                        .sum::<f64>()
                })
                .sum()
        })
        .collect()
}

/// `max_k |Q_map,k - Q_FE,k| / max_j |Q_FE,j|` of a uniform pressure through `w`.
fn pressure_error(name: &str, w: &WallModes, wall: &Mesh, fe: &[f64], p: f64) -> f64 {
    let patch = wall.patch("zmin").unwrap();
    let f: Vec<Vec3> = (patch.start..patch.start + patch.size)
        .map(|i| vec3::scale(wall.face_area_vectors()[i], p))
        .collect();
    let q = w.generalised_forces(&f).unwrap();
    let top = fe.iter().fold(0.0_f64, |a, q| a.max(q.abs()));
    let mut worst: f64 = 0.0;
    for k in 0..fe.len() {
        let e = (q[k].0 - fe[k]).abs() / top;
        println!(
            "{name} mode {}: Q_map {:.10e}, Q_FE {:.10e}, e {e:.4e}",
            k + 1,
            q[k].0,
            fe[k]
        );
        worst = worst.max(e);
    }
    worst
}

/// Q4, N3 and R1 as registered. Missed in the local run of ADR 1151 amendment 1: Q4 5.43e-4 (limit 2e-4), N3 0.20
/// (registered: at least 2), R1 1.40e-4; a defective set-up (W200 leaves the chordwise quadrature error of the wall, about
/// 5.9e-4); kept as the record with its limits, corrected by `q4b_hex20_strip_pressure`.
#[test]
#[ignore = "known miss of ADR 1151 checks Q4 and N3 (wall W200 not refined across the chord), recorded in amendment 1"]
fn q4_hex20_strip_pressure_known_miss() {
    q4_rows(strip_wall(200), "W200");
}

/// Q4, N3 and R1 with the wall W40x400 of ADR 1151 amendment 1, limits as registered.
#[test]
fn q4b_hex20_strip_pressure() {
    q4_rows(strip_wall_cells(40, 400), "W40x400");
}

fn q4_rows(w200: Mesh, wn: &str) {
    let mut c = Checks::new();
    let st = strip_hex20();
    let s = strip_shapes(&st.model);
    let p = 1000.0;
    let fe = fe_forces(&st.model, &s, p);
    let e = pressure_error(
        &format!("Q4 Hex20 {wn} quadratic"),
        &quadratic(&st, &s, &w200),
        &w200,
        &fe,
        p,
    );
    c.at_most(&format!("Q4 Hex20 {wn} quadratic max e_k"), e, 2e-4);
    let w50 = strip_wall(50);
    let r1 = pressure_error("R1 Hex20 W50 quadratic", &quadratic(&st, &s, &w50), &w50, &fe, p);
    println!("R1 Hex20 W50 quadratic max e_k: {r1:.4e} (recorded, no limit)");
    let d = map_modes(&st.model, &s, "zmax", &w200, "zmin", &MapSettings::projection(1e-5)).unwrap();
    let n3 = pressure_error(&format!("N3 Hex20 {wn} default"), &d, &w200, &fe, p);
    c.above(
        &format!("N3 default over quadratic max e_k on {wn}"),
        n3 / e,
        2.0 - f64::EPSILON,
    );
    c.finish();
}

/// Q5 as registered. Missed in the local run of ADR 1151 amendment 1: 5.40e-4 (limit 2e-4), the set-up defect of Q4;
/// kept as the record with its limit, corrected by `q5b_tet10_strip_pressure`.
#[test]
#[ignore = "known miss of ADR 1151 check Q5 (wall W200 not refined across the chord), recorded in amendment 1"]
fn q5_tet10_strip_pressure_known_miss() {
    q5_rows(strip_wall(200), "W200");
}

/// Q5 with the wall W40x400 of ADR 1151 amendment 1, limit as registered.
#[test]
fn q5b_tet10_strip_pressure() {
    q5_rows(strip_wall_cells(40, 400), "W40x400");
}

fn q5_rows(w200: Mesh, wn: &str) {
    let mut c = Checks::new();
    let st = strip_tet10();
    let s = strip_shapes(&st.model);
    let p = 1000.0;
    let fe = fe_forces(&st.model, &s, p);
    let e = pressure_error(
        &format!("Q5 Tet10 {wn} quadratic"),
        &quadratic(&st, &s, &w200),
        &w200,
        &fe,
        p,
    );
    c.at_most(&format!("Q5 Tet10 {wn} quadratic max e_k"), e, 2e-4);
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------------ Q6

#[test]
fn q6_refusals() {
    let mut c = Checks::new();
    let st = strip_hex20();
    let s = lcg_shapes(st.model.mesh().nodes().len());
    let wall = strip_wall(200);
    let mut refused = |name: &str, r: Result<WallModes, String>, words: &[&str]| {
        let e = r.err().unwrap_or_default();
        c.holds(name, !e.is_empty() && words.iter().all(|w| e.contains(w)), &e);
    };
    let m = &st.model;
    refused(
        "Q6 radial basis",
        map_modes_quadratic(m, &s, "zmax", &wall, "zmin", &MapSettings::radial_basis(0.01, 1e-5)),
        &["radial basis"],
    );
    refused(
        "Q6 unknown set",
        map_modes_quadratic(m, &s, "nope", &wall, "zmin", &MapSettings::projection(1e-5)),
        &["'nope'"],
    );
    refused(
        "Q6 unknown patch",
        map_modes_quadratic(m, &s, "zmax", &wall, "nope", &MapSettings::projection(1e-5)),
        &["'nope'"],
    );
    refused(
        "Q6 max_distance",
        map_modes_quadratic(m, &s, "zmax", &wall, "zmin", &MapSettings::projection(1e-14)),
        &["wall point", "max_distance"],
    );
    c.finish();
}
