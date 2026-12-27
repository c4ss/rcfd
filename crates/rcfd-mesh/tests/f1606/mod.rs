//! The shapes of F-1606 (ADR 1691): a body of revolution of tetrahedra, the split of one of its points into two that puts a
//! short edge in, and small fans of tetrahedra under one top. Shared by the tests of rcfd-mesh, rcfd-workspace and rcfd-cli.
#![allow(dead_code)]

use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use std::collections::BTreeMap;
use std::fmt::Write;

type Vec3 = [f64; 3];

// rcfd-workspace has no rcfd-core among its dependencies
fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: Vec3, s: f64) -> Vec3 {
    a.map(|x| x * s)
}
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    add(a, scale(b, -1.0))
}
fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: Vec3) -> f64 {
    dot(a, a).sqrt()
}

/// Sectors, rings and layers of the body.
const SECTORS: usize = 12;
const RINGS: usize = 3;
pub const LAYERS: usize = 10;
/// Length of the edge that a split puts in.
pub const GAP: f64 = 0.004;

/// Tetrahedra with their boundary triangles by patch.
#[derive(Clone)]
pub struct Tets {
    pub points: Vec<Vec3>,
    pub cells: Vec<[usize; 4]>,
    pub patches: Vec<(&'static str, Vec<[usize; 3]>)>,
}

fn sorted<const N: usize>(mut f: [usize; N]) -> [usize; N] {
    f.sort_unstable();
    f
}

fn triangles(q: [usize; 4]) -> [[usize; 3]; 4] {
    [
        [q[1], q[2], q[3]],
        [q[0], q[2], q[3]],
        [q[0], q[1], q[3]],
        [q[0], q[1], q[2]],
    ]
}

/// The cells of every triangle.
fn faces(cells: &[[usize; 4]]) -> BTreeMap<[usize; 3], Vec<usize>> {
    let mut out: BTreeMap<_, Vec<usize>> = BTreeMap::new();
    for (c, q) in cells.iter().enumerate() {
        for f in triangles(*q) {
            out.entry(sorted(f)).or_default().push(c);
        }
    }
    out
}

/// Number of the point in layer `z`, ring `r` (0 is the axis) and sector `s`.
pub fn at(z: usize, r: usize, s: usize) -> usize {
    z * (1 + RINGS * SECTORS) + if r == 0 { 0 } else { 1 + (r - 1) * SECTORS + s % SECTORS }
}

/// The body: radius 1 m up to z = 2, then a cone down to 0.5 at z = 4, with the layers at `heights`.
pub fn body_at(heights: &[f64]) -> Tets {
    let mut points = Vec::new();
    for &h in heights {
        let radius = if h <= 2.0 { 1.0 } else { 1.0 - (h - 2.0) / 4.0 };
        for r in 0..=RINGS {
            for s in 0..if r == 0 { 1 } else { SECTORS } {
                let t = std::f64::consts::TAU * s as f64 / SECTORS as f64;
                let q = radius * r as f64 / RINGS as f64;
                points.push([q * t.cos(), q * t.sin(), h]);
            }
        }
    }
    let up = at(1, 0, 0);
    let mut cells = Vec::new();
    for z in 0..heights.len() - 1 {
        for s in 0..SECTORS {
            let mut flat = vec![[at(0, 0, 0), at(0, 1, s), at(0, 1, s + 1)]];
            for r in 1..RINGS {
                let (a, b, c, d) = (at(0, r, s), at(0, r + 1, s), at(0, r + 1, s + 1), at(0, r, s + 1));
                flat.extend([[a, b, c], [a, c, d]]);
            }
            for t in flat {
                let lo = sorted(t).map(|p| p + z * up);
                let hi = lo.map(|p| p + up);
                cells.push([lo[0], lo[1], lo[2], hi[2]]);
                cells.push([lo[0], lo[1], hi[1], hi[2]]);
                cells.push([lo[0], hi[0], hi[1], hi[2]]);
            }
        }
    }
    let mut patches = vec![
        ("cylinder", vec![]),
        ("cone", vec![]),
        ("bottom", vec![]),
        ("top", vec![]),
    ];
    let last = heights[heights.len() - 1];
    for (f, c) in faces(&cells) {
        if c.len() == 1 {
            let h = f.map(|p| points[p][2]);
            let of = if h.iter().all(|&z| z == 0.0) {
                2
            } else if h.iter().all(|&z| z == last) {
                3
            } else {
                usize::from(h.iter().any(|&z| z > 2.0))
            };
            patches[of].1.push(f);
        }
    }
    Tets { points, cells, patches }
}

/// The body with its ten equal layers; the seam of cylinder and cone is layer 5.
pub fn body() -> Tets {
    body_at(&std::array::from_fn::<f64, { LAYERS + 1 }, _>(|z| {
        4.0 * z as f64 / LAYERS as f64
    }))
}

/// Split the point `v` into two: `v` and a new last point `gap` away along `along`. The cells around `v` on the side of
/// the direction with this elevation and azimuth (degrees) get the new point, and a tetrahedron on the edge fills each
/// opened face. New boundary faces are on `patch`; with an empty `patch` the new point lies inside, and a tetrahedron stands
/// on each boundary triangle that keeps `v`. The reverse of `close_edges`.
pub fn split(t: &Tets, v: usize, along: Vec3, [el, az]: [f64; 2], gap: f64, patch: &str) -> Tets {
    let (e, a) = (el.to_radians(), az.to_radians());
    let side = [e.cos() * a.cos(), e.cos() * a.sin(), e.sin()];
    let w = t.points.len();
    let mut out = t.clone();
    out.points.push(add(t.points[v], scale(along, gap / norm(along))));
    let over = |c: usize| {
        let sum = t.cells[c].iter().fold([0.0; 3], |s, &p| add(s, t.points[p]));
        dot(sub(scale(sum, 0.25), t.points[v]), side) > 0.0
    };
    for (c, q) in t.cells.iter().enumerate() {
        if q.contains(&v) && over(c) {
            out.cells[c] = q.map(|p| if p == v { w } else { p });
        }
    }
    let cells_of = faces(&t.cells);
    for (f, cells) in cells_of.iter().filter(|(f, _)| f.contains(&v)) {
        if let [c, d] = cells[..] {
            if over(c) != over(d) {
                let o: Vec<usize> = f.iter().copied().filter(|&p| p != v).collect();
                out.cells.push([v, w, o[0], o[1]]);
            }
        }
    }
    // the boundary: triangles of cells on the far side move to the new point, and a new one fills each opened edge
    let mut rim: BTreeMap<usize, Vec<bool>> = BTreeMap::new();
    for (_, list) in &mut out.patches {
        for f in list.iter_mut().filter(|f| f.contains(&v)) {
            let far = over(cells_of[&sorted(*f)][0]);
            for &p in f.iter().filter(|&&p| p != v) {
                rim.entry(p).or_default().push(far);
            }
            if far && patch.is_empty() {
                let o: Vec<usize> = f.iter().copied().filter(|&p| p != v).collect();
                out.cells.push([v, w, o[0], o[1]]);
            } else if far {
                *f = f.map(|p| if p == v { w } else { p });
            }
        }
    }
    let new = rim.iter().filter(|(_, s)| s[0] != s[1]).map(|(&p, _)| [v, w, p]);
    if let Some(list) = out.patches.iter_mut().find(|p| p.0 == patch) {
        list.1.extend(new);
    }
    out
}

/// The point on the seam of cylinder and cone that [`seam_split`] splits.
pub fn seam() -> usize {
    at(5, RINGS, 0)
}

/// The body with the point [`seam`] split; the new point lies on `cone` alone. Two cells more, worst angle 89.6 degrees.
pub fn seam_split(t: &Tets) -> Tets {
    split(t, seam(), [0.0, 0.2, 1.0], [30.0, 315.0], GAP, "cone")
}

/// Tetrahedra over flat (or bent) triangles, each with its patch, all with the last point `top`; the other faces are on
/// the patch `side`.
pub fn fan(base: &[Vec3], triangles: &[(&'static str, [usize; 3])], top: Vec3) -> Tets {
    let mut points = base.to_vec();
    points.push(top);
    let o = base.len();
    let cells: Vec<[usize; 4]> = triangles.iter().map(|(_, t)| [t[0], t[1], t[2], o]).collect();
    let mut patches: Vec<(&'static str, Vec<[usize; 3]>)> = Vec::new();
    for (name, t) in triangles {
        match patches.iter_mut().find(|p| p.0 == *name) {
            Some(p) => p.1.push(*t),
            None => patches.push((name, vec![*t])),
        }
    }
    let side = faces(&cells)
        .into_iter()
        .filter(|(f, c)| c.len() == 1 && f.contains(&o));
    patches.push(("side", side.map(|x| x.0).collect()));
    Tets { points, cells, patches }
}

impl Tets {
    pub fn scaled(mut self, by: f64) -> Tets {
        for p in &mut self.points {
            *p = scale(*p, by);
        }
        self
    }

    /// The finite-volume mesh; the patch `kind.0` is of kind `kind.1`, all others are walls.
    pub fn mesh_with(&self, kind: Option<(&str, PatchKind)>) -> Mesh {
        let cells: Vec<Vec<Vec<usize>>> = self
            .cells
            .iter()
            .map(|q| triangles(*q).iter().map(|f| f.to_vec()).collect())
            .collect();
        let boundary: Vec<BoundarySpec> = self
            .patches
            .iter()
            .map(|(name, list)| BoundarySpec {
                name: name.to_string(),
                kind: match &kind {
                    Some((n, k)) if n == name => k.clone(),
                    _ => PatchKind::Wall,
                },
                faces: list.iter().map(|f| f.to_vec()).collect(),
            })
            .collect();
        Mesh::from_cell_faces(self.points.clone(), &cells, &boundary).unwrap()
    }

    pub fn mesh(&self) -> Mesh {
        self.mesh_with(None)
    }

    /// A Gmsh 2.2 file with the patches and the zone `fluid` as physical groups.
    pub fn msh(&self) -> String {
        let n = self.patches.len();
        let mut s = format!("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n{}\n", n + 1);
        for (i, (name, _)) in self.patches.iter().enumerate() {
            writeln!(s, "2 {} \"{name}\"", i + 1).unwrap();
        }
        writeln!(
            s,
            "3 {} \"fluid\"\n$EndPhysicalNames\n$Nodes\n{}",
            n + 1,
            self.points.len()
        )
        .unwrap();
        for (i, p) in self.points.iter().enumerate() {
            writeln!(s, "{} {} {} {}", i + 1, p[0], p[1], p[2]).unwrap();
        }
        let faces: usize = self.patches.iter().map(|p| p.1.len()).sum();
        writeln!(s, "$EndNodes\n$Elements\n{}", faces + self.cells.len()).unwrap();
        let mut e = 0;
        for (i, (_, list)) in self.patches.iter().enumerate() {
            for f in list {
                e += 1;
                writeln!(s, "{e} 2 2 {0} {0} {1} {2} {3}", i + 1, f[0] + 1, f[1] + 1, f[2] + 1).unwrap();
            }
        }
        for q in &self.cells {
            e += 1;
            // Gmsh's order: the fourth point on the side the normal of the first three points to
            let [a, b, c, d] = q.map(|p| self.points[p]);
            let q = if dot(cross(sub(b, a), sub(c, a)), sub(d, a)) > 0.0 {
                *q
            } else {
                [q[1], q[0], q[2], q[3]]
            };
            let ids = q.map(|p| (p + 1).to_string()).join(" ");
            writeln!(s, "{e} 4 2 {0} {0} {ids}", n + 1).unwrap();
        }
        s + "$EndElements\n"
    }
}
