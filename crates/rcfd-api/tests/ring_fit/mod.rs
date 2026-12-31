//! Two thick rings pressed into each other: the closed form and the meshes, shared by the tests of a tie with an interference
//! (F-1737, ADR 1793) and of press fits by contact (F-1736).
//!
//! The rings are quarters between the mirror planes `y = 0` and `x = 0`; the axial displacement is held on both ends, so the
//! axial strain is 0. The interference is the overlap of the two radii.
#![allow(dead_code)]

use rcfd_fem::builders::hex_box;
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::{Constraint, ElementKind, FaceRef, Load, Material, SolidMesh, SolidModel};
use std::collections::HashMap;
use std::f64::consts::FRAC_PI_2;
use std::fmt::Write as _;

/// An elastic material with a thermal expansion.
#[derive(Debug, Clone, Copy)]
pub struct Elastic {
    pub youngs_modulus: f64,
    pub poisson_ratio: f64,
    pub expansion: f64,
}

/// The fit: radii (hole, fit, outside), the material inside and outside, and the overlap of the radii.
#[derive(Debug, Clone, Copy)]
pub struct Fit {
    pub radii: [f64; 3],
    pub inner: Elastic,
    pub outer: Elastic,
    pub interference: f64,
}

/// The fit of ADR 1793: steel in aluminium.
pub const FIT: Fit = Fit {
    radii: [0.02, 0.03, 0.05],
    inner: Elastic {
        youngs_modulus: 2.1e11,
        poisson_ratio: 0.3,
        expansion: 1.2e-5,
    },
    outer: Elastic {
        youngs_modulus: 7.0e10,
        poisson_ratio: 0.33,
        expansion: 2.3e-5,
    },
    interference: 2.5e-5,
};

/// The height of the rings.
pub const HEIGHT: f64 = 0.008;

/// Which of the two rings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Inner,
    Outer,
}

impl Fit {
    /// `A` and `B` of `s_r = A - B/r^2`, `s_t = A + B/r^2` for the pressure 1.
    fn lame(&self, side: Side) -> [f64; 2] {
        let [a, b, c] = self.radii.map(|r| r * r);
        match side {
            Side::Inner => [-b / (b - a), -a * b / (b - a)],
            Side::Outer => [b / (c - b), b * c / (c - b)],
        }
    }

    fn material(&self, side: Side) -> Elastic {
        match side {
            Side::Inner => self.inner,
            Side::Outer => self.outer,
        }
    }

    /// The radial displacement at `r` under the pressure 1, and by a rise of 1 K without pressure.
    fn parts(&self, side: Side, r: f64) -> [f64; 2] {
        let m = self.material(side);
        let nu = m.poisson_ratio;
        let [a, b] = self.lame(side);
        [
            (1.0 + nu) / m.youngs_modulus * ((1.0 - 2.0 * nu) * a * r + b / r),
            (1.0 + nu) * m.expansion * r,
        ]
    }

    /// The pressure in the fit after a temperature rise; below 0 the fit would be open.
    pub fn pressure(&self, rise: f64) -> f64 {
        let b = self.radii[1];
        let ([pi, ti], [po, to]) = (self.parts(Side::Inner, b), self.parts(Side::Outer, b));
        (self.interference - rise * (to - ti)) / (po - pi)
    }

    /// The radial displacement of a ring at the radius `r`.
    pub fn displacement(&self, side: Side, r: f64, rise: f64) -> f64 {
        let [p, t] = self.parts(side, r);
        p * self.pressure(rise) + t * rise
    }

    /// The radial, the hoop and the axial stress of a ring at the radius `r`.
    pub fn stress(&self, side: Side, r: f64, rise: f64) -> [f64; 3] {
        let m = self.material(side);
        let [a, b] = self.lame(side).map(|x| x * self.pressure(rise));
        let axial = 2.0 * m.poisson_ratio * a - m.youngs_modulus * m.expansion * rise;
        [a - b / (r * r), a + b / (r * r), axial]
    }
}

/// How a ring is meshed.
#[derive(Debug, Clone, Copy)]
pub struct Cells {
    /// Cells along the radius, round the quarter and along the axis.
    pub divisions: [usize; 3],
    /// Tet4, Tet10, Hex8 or Hex20.
    pub kind: ElementKind,
    /// The mid-edge nodes of Tet10 and Hex20 on the cylinders, not at the middle of straight edges.
    pub curved: bool,
    /// The nodes of the fit moved within the cylinder by up to a quarter of a cell in a fixed pattern (the ring follows,
    /// less and less towards its other radius), and the diagonals of tetrahedra in both directions.
    pub irregular: bool,
}

impl Cells {
    pub fn new(divisions: [usize; 3], kind: ElementKind) -> Cells {
        Cells {
            divisions,
            kind,
            curved: false,
            irregular: false,
        }
    }
    pub fn curved(mut self, curved: bool) -> Cells {
        self.curved = curved;
        self
    }
    pub fn irregular(mut self, irregular: bool) -> Cells {
        self.irregular = irregular;
        self
    }
}

/// The surface sets of a ring: the fit, the free cylinder, the mirror planes `y = 0` and `x = 0`, and the two ends. Node sets
/// of the same names go with them.
pub const SETS: [&str; 6] = ["fit", "free", "y0", "x0", "low", "high"];

/// A fixed pattern of numbers from 0 to 1.
fn pattern(i: usize, j: usize, k: usize, which: u64) -> f64 {
    let mut h = which.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    for x in [i, j, k] {
        h = (h ^ (x as u64 + 1)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 29;
    }
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// One ring of `fit` between the heights `z`. Two rings of the same cells round the quarter and along the axis have the same
/// nodes and the same diagonals on the fit, also irregular ones; `z` of one of them may stand back.
pub fn ring(fit: &Fit, side: Side, z: [f64; 2], cells: &Cells) -> SolidMesh {
    let [hole, middle, outside] = fit.radii;
    let (a, b) = match side {
        Side::Inner => (hole, middle),
        Side::Outer => (middle, outside),
    };
    let n = cells.divisions;
    let lengths = [b - a, FRAC_PI_2, z[1] - z[0]];
    let step = [0, 1, 2].map(|c| lengths[c] / n[c] as f64);
    let origin = [a, 0.0, z[0]];
    let boxed = hex_box(origin, lengths, n).unwrap();
    // the place of each node in the grid, the first counted from the fit
    let place = |x: &[f64; 3]| {
        let mut g = [0, 1, 2].map(|c| ((x[c] - origin[c]) / step[c]).round() as usize);
        if side == Side::Inner {
            g[0] = n[0] - g[0];
        }
        g
    };
    let grid: Vec<[usize; 3]> = boxed.nodes().iter().map(place).collect();
    let mut nodes = boxed.nodes().to_vec();
    if cells.irregular {
        for (x, &[i, j, k]) in nodes.iter_mut().zip(&grid) {
            let fade = 1.0 - i as f64 / n[0] as f64;
            for (c, at, which) in [(1, j, 1), (2, k, 2)] {
                if at > 0 && at < n[c] {
                    x[c] += 0.5 * (pattern(0, j, k, which) - 0.5) * step[c] * fade;
                }
            }
        }
    }
    let mut elements: Vec<Vec<usize>> = Vec::new();
    let hexes = boxed.blocks()[0].connectivity().chunks(8);
    let quadratic = matches!(cells.kind, ElementKind::Tet10 | ElementKind::Hex20);
    let linear = if matches!(cells.kind, ElementKind::Tet4 | ElementKind::Tet10) {
        // each hexahedron from its first corner to the faces that do not have it, each face cut from its own first corner:
        // neighbours cut a common face alike
        let order = |&v: &usize| {
            let [i, j, k] = grid[v];
            let first = if cells.irregular { pattern(i, j, k, 3) } else { 0.0 };
            (first.to_bits(), i, j, k)
        };
        for h in hexes {
            let top = *h.iter().min_by_key(|v| order(v)).unwrap();
            for face in ElementKind::Hex8.faces() {
                let f: Vec<usize> = face.iter().map(|&l| h[l]).collect();
                if f.contains(&top) {
                    continue;
                }
                let s = (0..4).min_by_key(|&s| order(&f[s])).unwrap();
                for t in [1, 2] {
                    let mut e = vec![f[s], f[(s + t) % 4], f[(s + t + 1) % 4], top];
                    let edge = |q: usize| [0, 1, 2].map(|c| nodes[e[q]][c] - nodes[e[0]][c]);
                    let (u, v, w) = (edge(1), edge(2), edge(3));
                    let volume = u[0] * (v[1] * w[2] - v[2] * w[1])
                        + u[1] * (v[2] * w[0] - v[0] * w[2])
                        + u[2] * (v[0] * w[1] - v[1] * w[0]);
                    if volume < 0.0 {
                        e.swap(1, 2);
                    }
                    elements.push(e);
                }
            }
        }
        ElementKind::Tet4
    } else {
        elements.extend(hexes.map(<[usize]>::to_vec));
        ElementKind::Hex8
    };
    let round = |p: [f64; 3]| [p[0] * p[1].cos(), p[0] * p[1].sin(), p[2]];
    let corners = nodes.len();
    let mut places: Vec<[f64; 3]> = nodes.iter().map(|&p| round(p)).collect();
    if quadratic {
        let mut middles: HashMap<[usize; 2], usize> = HashMap::new();
        for e in &mut elements {
            for [p, q] in linear.edges() {
                let (p, q) = (e[*p], e[*q]);
                let node = *middles.entry([p.min(q), p.max(q)]).or_insert_with(|| {
                    let mean = |x: &[[f64; 3]]| [0, 1, 2].map(|c| 0.5 * (x[p][c] + x[q][c]));
                    let at = mean(&nodes);
                    let straight = mean(&places);
                    nodes.push(at);
                    places.push(if cells.curved { round(at) } else { straight });
                    places.len() - 1
                });
                e.push(node);
            }
        }
    }
    let mut mesh = SolidMesh::new(places).unwrap();
    mesh.add_block(cells.kind, elements.concat()).unwrap();
    mesh.add_element_set("all", (0..elements.len()).collect()).unwrap();
    let on = |set: &str, p: &[f64; 3]| {
        let (c, at) = match set {
            "fit" => (0, middle),
            "free" => (0, if side == Side::Inner { hole } else { outside }),
            "y0" => (1, 0.0),
            "x0" => (1, FRAC_PI_2),
            "low" => (2, z[0]),
            _ => (2, z[1]),
        };
        (p[c] - at).abs() < 1e-9 * lengths[c]
    };
    for set in SETS {
        let mut faces = Vec::new();
        for (element, e) in elements.iter().enumerate() {
            for (face, local) in cells.kind.faces().iter().enumerate() {
                if local.iter().all(|&l| e[l] >= corners || on(set, &nodes[e[l]])) {
                    faces.push(FaceRef { element, face });
                }
            }
        }
        mesh.add_surface_set(set, faces).unwrap();
        let of_set = mesh.surface_set_nodes(set).unwrap();
        mesh.add_node_set(set, of_set).unwrap();
    }
    mesh
}

/// Both rings side by side, their sets named `inner.<set>` and `outer.<set>`.
pub fn both(inner: &SolidMesh, outer: &SolidMesh) -> SolidMesh {
    assemble_parts(&[("inner", inner), ("outer", outer)]).unwrap()
}

/// The held sets with their components: the mirror planes and both ends of each ring.
pub fn held() -> Vec<(String, usize)> {
    let of = |ring: &str| {
        let sets = [("y0", 1), ("x0", 0), ("low", 2), ("high", 2)];
        sets.map(|(set, c)| (format!("{ring}.{set}"), c))
    };
    [of("inner"), of("outer")].concat()
}

/// The model of [`both`] with its materials, held as [`held`] says, `rise` warmer than when it was made. The fit itself, a tie
/// or a contact of `inner.fit` with `outer.fit`, is added by the caller.
pub fn model(fit: &Fit, inner: &SolidMesh, outer: &SolidMesh, rise: f64) -> SolidModel {
    let mesh = both(inner, outer);
    let n = mesh.nodes().len();
    let mut model = SolidModel::new(mesh);
    for (set, m) in [("inner.all", fit.inner), ("outer.all", fit.outer)] {
        let m = Material::isotropic_elastic(m.youngs_modulus, m.poisson_ratio, 0.0, m.expansion).unwrap();
        model.add_material(set, m).unwrap();
    }
    for (set, c) in held() {
        model.add_constraint(Constraint::displacement(&set, c, 0.0)).unwrap();
    }
    if rise != 0.0 {
        model.add_load(Load::temperature(vec![rise; n], 0.0)).unwrap();
    }
    model
}

/// The nodes of the fit of the ring `ring` in the mesh of [`both`] that are on none of its outlines.
pub fn inner_nodes(mesh: &SolidMesh, ring: &str) -> Vec<usize> {
    let set = |s: &str| mesh.node_set(&format!("{ring}.{s}")).unwrap();
    let edge = |p: &usize| ["y0", "x0", "low", "high"].iter().any(|s| set(s).contains(p));
    set("fit").iter().copied().filter(|p| !edge(p)).collect()
}

/// The radial value of a vector at the place `x`.
pub fn radial(x: &[f64; 3], v: &[f64]) -> f64 {
    (x[0] * v[0] + x[1] * v[1]) / x[0].hypot(x[1])
}

/// The radial and the hoop component of a stress `(xx, yy, zz, xy, yz, zx)` at the place `x`.
pub fn turned(x: &[f64; 3], s: &[f64]) -> [f64; 2] {
    let r = x[0].hypot(x[1]);
    let (c, d) = (x[0] / r, x[1] / r);
    let shear = 2.0 * s[3] * c * d;
    [s[0] * c * c + s[1] * d * d + shear, s[0] * d * d + s[1] * c * c - shear]
}

/// Gmsh 2.2 text of linear rings (Tet4 or Hex8) in the frame of [`both`]; the groups are `inner_<set>` and `outer_<set>`, the
/// volumes `inner` and `outer`.
pub fn msh(mesh: &SolidMesh) -> String {
    let (mut names, mut elements, mut tag) = (String::new(), Vec::new(), 0);
    let mut line = |kind: usize, tag: usize, nodes: &[usize]| {
        let ids: Vec<String> = nodes.iter().map(|n| (n + 1).to_string()).collect();
        elements.push(format!("{kind} 2 {tag} {tag} {}", ids.join(" ")));
    };
    for ring in ["inner", "outer"] {
        for set in SETS {
            tag += 1;
            writeln!(names, "2 {tag} \"{ring}_{set}\"").unwrap();
            for &f in mesh.surface_set(&format!("{ring}.{set}")).unwrap() {
                let nodes = mesh.face_nodes(f);
                line(if nodes.len() == 3 { 2 } else { 3 }, tag, &nodes);
            }
        }
    }
    for ring in ["inner", "outer"] {
        tag += 1;
        writeln!(names, "3 {tag} \"{ring}\"").unwrap();
        for &e in mesh.element_set(&format!("{ring}.all")).unwrap() {
            let nodes = mesh.element_nodes(e);
            line(if nodes.len() == 4 { 4 } else { 5 }, tag, nodes);
        }
    }
    let mut s = format!("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n{tag}\n{names}$EndPhysicalNames\n");
    writeln!(s, "$Nodes\n{}", mesh.nodes().len()).unwrap();
    for (n, p) in mesh.nodes().iter().enumerate() {
        writeln!(s, "{} {:?} {:?} {:?}", n + 1, p[0], p[1], p[2]).unwrap();
    }
    writeln!(s, "$EndNodes\n$Elements\n{}", elements.len()).unwrap();
    for (e, l) in elements.iter().enumerate() {
        writeln!(s, "{} {l}", e + 1).unwrap();
    }
    s + "$EndElements\n"
}
