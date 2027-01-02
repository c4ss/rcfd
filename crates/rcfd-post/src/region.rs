//! Sums over a part of the volume (F-1605, ADR 1690): a box, a cylinder or a cell zone. A cell on the edge of a box or a
//! cylinder counts with the part of its volume that lies in it: the cell is divided into tetrahedra from its centre over the
//! centres of its faces, as its volume is made, and they are clipped by the planes of the region. The value is that of the cell.
//! In the same way a face of a patch counts with the part of its area in the region ([`Region::faces`], F-1796, ADR 1852 D7).

use crate::port_flow::{angular_momentum, AngularMomentum};
use rcfd_core::vec3::{self, Vec3};
use rcfd_core::{Error, Result};
use rcfd_mesh::Mesh;
use std::f64::consts::PI;

/// Sides of the prism that stands for a cylinder. It has the area of the circle; its second moment about the axis is too large
/// by `(2 pi / SIDES)^4 / 180 = 5.2e-7`.
const SIDES: usize = 64;

/// A cell with a smaller share of its volume in the region is not in it.
const SHARE_MIN: f64 = 1e-12;

/// A corner of a face closer to a plane than this share of the size of the face lies on it: a face in the side of a box counts as
/// inside, whatever the last digits of its points are.
const ON_PLANE: f64 = 1e-9;

/// A part of the volume.
#[derive(Debug, Clone, PartialEq)]
pub enum Region {
    /// The box between two corners, sides along the axes.
    Box {
        /// Lower corner (m).
        min: Vec3,
        /// Upper corner (m).
        max: Vec3,
    },
    /// A circular cylinder with flat ends.
    Cylinder {
        /// One end of its axis (m).
        start: Vec3,
        /// The other end (m).
        end: Vec3,
        /// Radius (m).
        radius: f64,
    },
    /// The cells of a named zone of the mesh.
    Zone(String),
}

/// The half space `normal . x <= d`, `normal` of length one.
struct Plane {
    normal: Vec3,
    d: f64,
}

/// The planes of a region, and for a cylinder what tells whether its sides can be left out of the work.
struct Shape {
    planes: Vec<Plane>,
    sides: Vec<Plane>,
    /// A point on the axis, the axis, the radii of the circles in and around the prism.
    round: Option<(Vec3, Vec3, f64, f64)>,
}

impl Region {
    fn shape(&self) -> Result<Shape> {
        let bad = |m: String| Err(Error::Other(format!("region: {m}")));
        match self {
            Region::Box { min, max } => {
                if !(0..3).all(|k| min[k].is_finite() && max[k].is_finite() && min[k] < max[k]) {
                    return bad(format!("the corner {min:?} of the box is not below {max:?}"));
                }
                let planes = (0..3).flat_map(|k| {
                    let mut e = [0.0; 3];
                    e[k] = 1.0;
                    [
                        Plane { normal: e, d: max[k] },
                        Plane {
                            normal: vec3::scale(e, -1.0),
                            d: -min[k],
                        },
                    ]
                });
                Ok(Shape {
                    planes: planes.collect(),
                    sides: vec![],
                    round: None,
                })
            }
            Region::Cylinder { start, end, radius } => {
                let along = vec3::sub(*end, *start);
                let length = vec3::norm(along);
                if !(length.is_finite() && length > 0.0 && radius.is_finite() && *radius > 0.0) {
                    return bad(format!(
                        "a cylinder needs two different ends and a radius above zero, not {start:?}, {end:?} and {radius}"
                    ));
                }
                let a = vec3::scale(along, 1.0 / length);
                // the coordinate axis most normal to the cylinder gives the first side
                let k = (0..3).fold(0, |m, k| if a[k].abs() < a[m].abs() { k } else { m });
                let mut e = [0.0; 3];
                e[k] = 1.0;
                let e1 = vec3::unit(vec3::cross(a, e));
                let e2 = vec3::cross(a, e1);
                let half = PI / SIDES as f64;
                // N r^2 tan(half) = pi R^2
                let inner = radius * (half / half.tan()).sqrt();
                let sides = (0..SIDES).map(|i| {
                    let (s, c) = (2.0 * half * i as f64).sin_cos();
                    let normal = vec3::add(vec3::scale(e1, c), vec3::scale(e2, s));
                    Plane {
                        normal,
                        d: vec3::dot(normal, *start) + inner,
                    }
                });
                Ok(Shape {
                    planes: vec![
                        Plane {
                            normal: a,
                            d: vec3::dot(a, *end),
                        },
                        Plane {
                            normal: vec3::scale(a, -1.0),
                            d: -vec3::dot(a, *start),
                        },
                    ],
                    sides: sides.collect(),
                    round: Some((*start, a, inner, inner / half.cos())),
                })
            }
            Region::Zone(_) => unreachable!("a zone has no shape"),
        }
    }

    /// The cells of `mesh` in the region, in their order, on the points that the mesh has now. A region without a cell is an
    /// error, and so are a zone the mesh lacks and a box or cylinder without a volume.
    pub fn cells(&self, mesh: &Mesh) -> Result<Cells> {
        let vol = mesh.cell_volumes();
        let list: Vec<(usize, f64)> = if let Region::Zone(name) = self {
            let zone = mesh
                .cell_zone(name)
                .ok_or_else(|| Error::PathNotFound(format!("cell zone '{name}'")))?;
            zone.ids.iter().map(|&c| (c, vol[c])).collect()
        } else {
            let shape = self.shape()?;
            (0..mesh.n_cells())
                .map(|c| (c, shape.share(mesh, c)))
                .filter(|&(_, s)| s > SHARE_MIN)
                .map(|(c, s)| (c, s * vol[c]))
                .collect()
        };
        if list.is_empty() {
            let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
            for p in mesh.points() {
                for k in 0..3 {
                    lo[k] = lo[k].min(p[k]);
                    hi[k] = hi[k].max(p[k]);
                }
            }
            return Err(Error::Other(format!(
                "no cell of the mesh is in the region; the mesh reaches from {lo:?} to {hi:?}"
            )));
        }
        Ok(Cells(list))
    }

    /// The faces of `patch` in the region, in their order, on the points that the mesh has now, each with its area in it. For a
    /// zone these are the faces of its cells. A region without a face of the patch is an error.
    pub fn faces(&self, mesh: &Mesh, patch: &str) -> Result<Faces> {
        let p = mesh
            .patch(patch)
            .ok_or_else(|| Error::PathNotFound(format!("patch '{patch}'")))?;
        let area = |f: usize| vec3::norm(mesh.face_area_vectors()[f]);
        let list: Vec<(usize, f64)> = if let Region::Zone(name) = self {
            let zone = mesh
                .cell_zone(name)
                .ok_or_else(|| Error::PathNotFound(format!("cell zone '{name}'")))?;
            let mut inside = vec![false; mesh.n_cells()];
            zone.ids.iter().for_each(|&c| inside[c] = true);
            p.faces()
                .filter(|&f| inside[mesh.owner()[f]])
                .map(|f| (f, area(f)))
                .collect()
        } else {
            let shape = self.shape()?;
            p.faces()
                .map(|f| (f, shape.share_of_face(mesh, f)))
                .filter(|&(_, s)| s > SHARE_MIN)
                .map(|(f, s)| (f, s * area(f)))
                .collect()
        };
        if list.is_empty() {
            return Err(Error::Other(format!("no face of the patch '{patch}' is in the region")));
        }
        Ok(Faces(list))
    }
}

impl Shape {
    /// The share of the volume of cell `c` that is in the shape.
    fn share(&self, mesh: &Mesh, c: usize) -> f64 {
        let (x, xc) = (mesh.points(), mesh.cell_centres()[c]);
        // a ball around the centre with all points of the cell
        let ball = mesh.cell_faces(c).iter().flat_map(|&f| mesh.face_points(f));
        let ball = ball
            .map(|&p| vec3::sub(x[p], xc))
            .map(|r| vec3::dot(r, r))
            .fold(0.0, f64::max)
            .sqrt();
        let mut cut: Vec<&Plane> = vec![];
        for p in &self.planes {
            let s = vec3::dot(p.normal, xc) - p.d;
            if s >= ball {
                return 0.0;
            }
            if s > -ball {
                cut.push(p);
            }
        }
        if let Some((point, axis, inner, outer)) = self.round {
            let r = vec3::norm(vec3::cross(vec3::sub(xc, point), axis));
            if r - ball >= outer {
                return 0.0;
            }
            if r + ball > inner {
                cut.extend(self.sides.iter().filter(|p| vec3::dot(p.normal, xc) - p.d > -ball));
            }
        }
        if cut.is_empty() {
            return 1.0;
        }
        let (mut inside, mut whole) = (0.0, 0.0);
        for &f in mesh.cell_faces(c) {
            let (xf, loop_) = (mesh.face_centres()[f], mesh.face_points(f));
            let out = if mesh.owner()[f] == c { 1.0 } else { -1.0 };
            for (i, &a) in loop_.iter().enumerate() {
                let t = [xc, xf, x[a], x[loop_[(i + 1) % loop_.len()]]];
                let v = out * volume(&t);
                whole += v;
                inside += v.signum() * clipped(t, &cut);
            }
        }
        (inside / whole).clamp(0.0, 1.0)
    }
}

impl Shape {
    /// The share of the area of face `f` that is in the shape.
    fn share_of_face(&self, mesh: &Mesh, f: usize) -> f64 {
        let (x, xf, loop_) = (mesh.points(), mesh.face_centres()[f], mesh.face_points(f));
        let size = loop_
            .iter()
            .map(|&p| vec3::norm(vec3::sub(x[p], xf)))
            .fold(0.0, f64::max);
        let planes = self.planes.iter().chain(&self.sides);
        let cut: Vec<&Plane> = planes
            .filter(|p| vec3::dot(p.normal, xf) - p.d > -size * (1.0 + ON_PLANE))
            .collect();
        if cut.is_empty() {
            return 1.0;
        }
        let (mut inside, mut whole) = (0.0, 0.0);
        for (i, &a) in loop_.iter().enumerate() {
            let mut part = vec![xf, x[a], x[loop_[(i + 1) % loop_.len()]]];
            whole += polygon_area(&part);
            for p in &cut {
                part = clip_polygon(&part, p, ON_PLANE * size);
            }
            inside += polygon_area(&part);
        }
        (inside / whole).clamp(0.0, 1.0)
    }
}

/// Area of a flat convex polygon.
fn polygon_area(p: &[Vec3]) -> f64 {
    let mut sum = [0.0; 3];
    for k in 2..p.len() {
        sum = vec3::add(sum, vec3::cross(vec3::sub(p[k - 1], p[0]), vec3::sub(p[k], p[0])));
    }
    0.5 * vec3::norm(sum)
}

/// The part of a convex polygon behind the plane; a corner nearer to it than `near` lies on it.
fn clip_polygon(points: &[Vec3], p: &Plane, near: f64) -> Vec<Vec3> {
    let s: Vec<f64> = points.iter().map(|&x| vec3::dot(p.normal, x) - p.d).collect();
    let mut to = Vec::with_capacity(points.len() + 1);
    for i in 0..points.len() {
        let j = (i + 1) % points.len();
        if s[i] <= near {
            to.push(points[i]);
        }
        if (s[i] <= near) != (s[j] <= near) {
            let (a, b) = if s[i] <= near { (i, j) } else { (j, i) };
            let w = (s[a] / (s[a] - s[b])).max(0.0);
            to.push(vec3::add(points[a], vec3::scale(vec3::sub(points[b], points[a]), w)));
        }
    }
    to
}

/// Signed volume of a tetrahedron.
fn volume(t: &[Vec3; 4]) -> f64 {
    let e = |k: usize| vec3::sub(t[k], t[0]);
    vec3::dot(e(1), vec3::cross(e(2), e(3))) / 6.0
}

/// Volume of the part of the tetrahedron `t` that is behind all planes.
fn clipped(t: [Vec3; 4], planes: &[&Plane]) -> f64 {
    let (mut parts, mut next) = (vec![t], vec![]);
    for p in planes {
        for t in parts.drain(..) {
            clip(t, p, &mut next);
        }
        std::mem::swap(&mut parts, &mut next);
    }
    parts.iter().map(|t| volume(t).abs()).sum()
}

/// Adds the part of `t` behind the plane to `to`, as one or three tetrahedra.
fn clip(t: [Vec3; 4], p: &Plane, to: &mut Vec<[Vec3; 4]>) {
    let s = t.map(|x| vec3::dot(p.normal, x) - p.d);
    let (inside, out): (Vec<usize>, Vec<usize>) = (0..4).partition(|&k| s[k] <= 0.0);
    // the point of the plane between a corner inside and one outside
    let at = |i: usize, o: usize| {
        let w = s[i] / (s[i] - s[o]);
        vec3::add(t[i], vec3::scale(vec3::sub(t[o], t[i]), w))
    };
    // a prism with the corners `a[k]` and `b[k]` joined
    let mut prism = |a: [Vec3; 3], b: [Vec3; 3]| {
        to.push([a[0], a[1], a[2], b[0]]);
        to.push([a[1], a[2], b[0], b[1]]);
        to.push([a[2], b[0], b[1], b[2]]);
    };
    match (&inside[..], &out[..]) {
        ([], _) => {}
        (_, []) => to.push(t),
        (&[a], &[b, c, d]) => to.push([t[a], at(a, b), at(a, c), at(a, d)]),
        (&[a, b], &[c, d]) => prism([t[a], at(a, c), at(a, d)], [t[b], at(b, c), at(b, d)]),
        (&[a, b, c], &[d]) => prism([t[a], t[b], t[c]], [at(a, d), at(b, d), at(c, d)]),
        _ => unreachable!("four corners"),
    }
}

/// Faces of a patch and the area (m2) that each counts with. The sums of the parts of a patch add up to those of the whole.
#[derive(Debug, Clone, PartialEq)]
pub struct Faces(pub Vec<(usize, f64)>);

impl Faces {
    /// Every face of `patch` with its area.
    pub fn all(mesh: &Mesh, patch: &str) -> Result<Faces> {
        let p = mesh
            .patch(patch)
            .ok_or_else(|| Error::PathNotFound(format!("patch '{patch}'")))?;
        let sf = mesh.face_area_vectors();
        Ok(Faces(p.faces().map(|f| (f, vec3::norm(sf[f]))).collect()))
    }

    /// Area (m2).
    pub fn area(&self) -> f64 {
        self.0.iter().map(|&(_, a)| a).sum()
    }

    /// `sum A f` of boundary-face values (`f[face - first]`, `first` the first boundary face).
    pub fn integral(&self, first: usize, f: &[f64]) -> f64 {
        self.0.iter().map(|&(i, a)| a * f[i - first]).sum()
    }

    /// The values of the faces.
    pub fn values<'a>(&'a self, first: usize, f: &'a [f64]) -> impl Iterator<Item = f64> + 'a {
        self.0.iter().map(move |&(i, _)| f[i - first])
    }
}

/// Cells and the volume (m3) that each counts with. The sums of the parts of a mesh add up to those of the whole.
#[derive(Debug, Clone, PartialEq)]
pub struct Cells(pub Vec<(usize, f64)>);

impl Cells {
    /// Every cell of `mesh` with its volume.
    pub fn all(mesh: &Mesh) -> Cells {
        Cells(mesh.cell_volumes().iter().copied().enumerate().collect())
    }

    /// Volume (m3).
    pub fn volume(&self) -> f64 {
        self.0.iter().map(|&(_, v)| v).sum()
    }

    /// `sum V f` of a cell field.
    pub fn integral(&self, f: &[f64]) -> f64 {
        self.0.iter().map(|&(c, v)| v * f[c]).sum()
    }

    /// Volume mean of a cell field.
    pub fn mean(&self, f: &[f64]) -> f64 {
        self.integral(f) / self.volume()
    }

    /// `sum rho V f` of a cell field.
    pub fn mass_integral(&self, rho: &[f64], f: &[f64]) -> f64 {
        self.0.iter().map(|&(c, v)| rho[c] * v * f[c]).sum()
    }

    /// Mean of a cell field weighted by the mass of the cells.
    pub fn mass_mean(&self, rho: &[f64], f: &[f64]) -> f64 {
        self.mass_integral(rho, f) / self.integral(rho)
    }

    /// Angular momentum and moment of inertia about `axis` through `centre`, see [`angular_momentum`].
    pub fn angular_momentum(
        &self,
        mesh: &Mesh,
        rho: &[f64],
        u: &[Vec3],
        centre: Vec3,
        axis: Vec3,
    ) -> Result<AngularMomentum> {
        angular_momentum(mesh, rho, u, self.0.iter().copied(), centre, axis)
    }
}
