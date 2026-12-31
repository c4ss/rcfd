//! The true shapes of the walls that the points of a stretched mesh slide along (F-1593, ADR 1678): a plane, a cylinder or a
//! cone, found from the starting points or given, and for any other wall its starting triangles.
//!
//! A patch is cut into pieces along edges sharper than [`FEATURE_ANGLE_DEG`]. [`WallShapes::hold`] puts every sliding point to
//! the nearest place where its distance from each shape it belongs to is the one of the start; [`WallShapes::measure`] tells how
//! far the points are off.

use crate::mesh::{polygon_geometry, Mesh};
use crate::surface_remesh::closest_on_triangle;
use crate::PatchKind;
use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, unit, Vec3, ZERO};
use std::collections::{BTreeMap, HashMap};

/// A patch is cut along edges sharper than this, the feature angle of the surface remesher.
pub const FEATURE_ANGLE_DEG: f64 = 40.0;
/// A shape is recognised when every point is within this share of the size of the piece.
const FOUND: f64 = 1e-5;
/// A shape named by the case may be off by this share.
const NAMED: f64 = 1e-3;
/// Fewer points say too little about a cylinder or a cone.
const ENOUGH: usize = 12;

/// The kinds of shape that a case can name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeKind {
    /// Found from the points, piece by piece.
    Auto,
    /// A plane.
    Plane,
    /// A circular cylinder.
    Cylinder,
    /// A circular cone.
    Cone,
    /// The starting triangles.
    Surface,
}

/// Where a named shape is: a point on the plane or on the axis, the normal or the axis, the radius at the point and the half
/// angle of a cone that opens along the axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShapeGeometry {
    /// Point on the plane or on the axis.
    pub point: Vec3,
    /// Normal or axis.
    pub axis: Vec3,
    /// Radius at `point`.
    pub radius: f64,
    /// Half angle [rad].
    pub half_angle: f64,
}

/// The shape of one piece of wall.
#[derive(Debug, Clone)]
enum Shape {
    Plane {
        point: Vec3,
        normal: Vec3,
    },
    // a cylinder has the slope 0
    Cone {
        point: Vec3,
        axis: Vec3,
        radius: f64,
        slope: f64,
    },
    Surface(Triangles),
}

impl Shape {
    fn name(&self) -> &'static str {
        match self {
            Shape::Plane { .. } => "plane",
            Shape::Cone { slope, .. } if *slope == 0.0 => "cylinder",
            Shape::Cone { .. } => "cone",
            Shape::Surface(_) => "surface",
        }
    }

    /// The distance of `x` from the shape and the direction in which it grows.
    fn distance(&self, x: Vec3) -> (f64, Vec3) {
        match self {
            Shape::Plane { point, normal } => (dot(*normal, sub(x, *point)), *normal),
            Shape::Cone {
                point,
                axis,
                radius,
                slope,
            } => {
                let w = sub(x, *point);
                let z = dot(w, *axis);
                let out = sub(w, scale(*axis, z));
                let rho = norm(out);
                let e = if rho > 0.0 { scale(out, 1.0 / rho) } else { ZERO };
                let c = 1.0 / (1.0 + slope * slope).sqrt();
                ((rho - radius - slope * z) * c, scale(sub(e, scale(*axis, *slope)), c))
            }
            Shape::Surface(t) => t.distance(x),
        }
    }

    fn farthest(&self, points: &[Vec3]) -> f64 {
        // a value that is no number stays, so that it is refused
        let far = points.iter().map(|&x| self.distance(x).0.abs());
        far.fold(0.0, |m, d| if d > m || d.is_nan() { d } else { m })
    }
}

/// Triangles in a grid of boxes at least as large as each of them.
#[derive(Debug, Clone)]
struct Triangles {
    tris: Vec<[Vec3; 3]>,
    size: f64,
    boxes: HashMap<[i64; 3], Vec<usize>>,
}

impl Triangles {
    fn new(tris: Vec<[Vec3; 3]>) -> Triangles {
        let range = |t: &[Vec3; 3], k: usize| {
            let v = [t[0][k], t[1][k], t[2][k]];
            (v[0].min(v[1]).min(v[2]), v[0].max(v[1]).max(v[2]))
        };
        let extent = |t: &[Vec3; 3]| (0..3).map(|k| range(t, k).1 - range(t, k).0).fold(0.0, f64::max);
        let size = tris.iter().map(extent).fold(0.0, f64::max).max(1e-300);
        let mut boxes: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
        for (i, t) in tris.iter().enumerate() {
            let [a, b, c] = [0, 1, 2].map(|k| {
                let (lo, hi) = range(t, k);
                (lo / size).floor() as i64..=(hi / size).floor() as i64
            });
            for x in a {
                for y in b.clone() {
                    for z in c.clone() {
                        boxes.entry([x, y, z]).or_default().push(i);
                    }
                }
            }
        }
        Triangles { tris, size, boxes }
    }

    fn distance(&self, x: Vec3) -> (f64, Vec3) {
        let home = x.map(|v| (v / self.size).floor() as i64);
        let mut best = (f64::INFINITY, ZERO, 0);
        let mut look = |i: usize| {
            let [a, b, c] = self.tris[i];
            let q = closest_on_triangle(x, a, b, c).0;
            let far = norm(sub(x, q));
            if far < best.0 {
                best = (far, q, i);
            }
            best.0
        };
        // a triangle outside the boxes up to `ring` is at least `ring` box sizes away
        let mut nearest = f64::INFINITY;
        for ring in 0..=32i64 {
            for i in -ring..=ring {
                for j in -ring..=ring {
                    for k in -ring..=ring {
                        if i.abs().max(j.abs()).max(k.abs()) == ring {
                            let here = [home[0] + i, home[1] + j, home[2] + k];
                            for &t in self.boxes.get(&here).into_iter().flatten() {
                                nearest = look(t);
                            }
                        }
                    }
                }
            }
            if nearest <= ring as f64 * self.size {
                break;
            }
        }
        if nearest > 32.0 * self.size {
            (0..self.tris.len()).for_each(|t| {
                look(t);
            });
        }
        let (far, q, i) = best;
        let [a, b, c] = self.tris[i];
        if far > 1e-12 * self.size {
            (far, scale(sub(x, q), 1.0 / far))
        } else {
            (far, unit(cross(sub(b, a), sub(c, a))))
        }
    }
}

/// Solves the square system `a x = b` by elimination with row pivoting; `None` when it is singular.
fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    let size = a.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
    for col in 0..n {
        let p = (col..n).max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))?;
        // written so that a value that is no number is refused too
        if a[p][col].abs() <= 1e-15 * size || !a[p][col].is_finite() {
            return None;
        }
        a.swap(col, p);
        b.swap(col, p);
        for r in col + 1..n {
            let f = a[r][col] / a[col][col];
            for c in col..n {
                a[r][c] -= f * a[col][c];
            }
            b[r] -= f * b[col];
        }
    }
    for r in (0..n).rev() {
        let s: f64 = (r + 1..n).map(|c| a[r][c] * b[c]).sum();
        b[r] = (b[r] - s) / a[r][r];
    }
    Some(b)
}

/// The least-squares solution of the rows `(coefficients, value)`.
fn least_squares(rows: impl Iterator<Item = (Vec<f64>, f64)>, n: usize) -> Option<Vec<f64>> {
    let (mut a, mut b) = (vec![vec![0.0; n]; n], vec![0.0; n]);
    for (row, v) in rows {
        for i in 0..n {
            for j in 0..n {
                a[i][j] += row[i] * row[j];
            }
            b[i] += row[i] * v;
        }
    }
    solve(a, b)
}

/// The centre and the largest extent of the points.
fn frame(points: &[Vec3]) -> (Vec3, f64) {
    let mean = scale(points.iter().fold(ZERO, |s, &p| add(s, p)), 1.0 / points.len() as f64);
    let far = points.iter().map(|&p| norm(sub(p, mean))).fold(0.0, f64::max);
    (mean, 2.0 * far)
}

/// The plane of the points with the mean normal of the faces.
fn plane(points: &[Vec3], areas: &[Vec3]) -> Option<Shape> {
    let sum = areas.iter().fold(ZERO, |s, &a| add(s, a));
    let total: f64 = areas.iter().map(|&a| norm(a)).sum();
    (norm(sum) > 1e-3 * total).then(|| Shape::Plane {
        point: frame(points).0,
        normal: unit(sum),
    })
}

/// The cylinder, or with `cone` the cone, nearest to the points. The axis starts as the direction in which the normals vary
/// least, the circle as the solution of the equation that is linear in its centre; Gauss-Newton steps follow.
fn round(points: &[Vec3], areas: &[Vec3], cone: bool) -> Option<Shape> {
    let (centre, size) = frame(points);
    let x: Vec<Vec3> = points.iter().map(|&p| scale(sub(p, centre), 1.0 / size)).collect();
    let total: f64 = areas.iter().map(|&a| norm(a)).sum();
    let mean = scale(areas.iter().fold(ZERO, |s, &a| add(s, a)), 1.0 / total);
    let mut spread = vec![vec![0.0; 3]; 3];
    for &a in areas {
        let (w, n) = (norm(a) / total, sub(unit(a), mean));
        for i in 0..3 {
            for j in 0..3 {
                spread[i][j] += w * n[i] * n[j];
            }
        }
    }
    (0..3).for_each(|i| spread[i][i] += 1e-12);
    let mut axis = unit([0.3, 0.5, 0.8]);
    for _ in 0..30 {
        let s = solve(spread.clone(), axis.to_vec())?;
        axis = unit([s[0], s[1], s[2]]);
    }
    let across = |axis: Vec3| {
        let least = (0..3)
            .min_by(|&i, &j| axis[i].abs().total_cmp(&axis[j].abs()))
            .unwrap_or(0);
        let mut e = ZERO;
        e[least] = 1.0;
        let u = unit(cross(axis, e));
        (u, cross(axis, u))
    };
    let (u, v) = across(axis);
    let n = if cone { 5 } else { 3 };
    let start = least_squares(
        x.iter().map(|&p| {
            let (a, b, z) = (dot(p, u), dot(p, v), dot(p, axis));
            let mut row = vec![a, b, 1.0, z, z * z];
            row.truncate(n);
            (row, a * a + b * b)
        }),
        n,
    )?;
    let mut c = add(scale(u, start[0] / 2.0), scale(v, start[1] / 2.0));
    let mut radius = (start[2] + dot(c, c)).max(0.0).sqrt();
    let mut slope = if cone { start[3] / (2.0 * radius) } else { 0.0 };
    for _ in 0..50 {
        let (u, v) = across(axis);
        let n = if cone { 6 } else { 5 };
        let step = least_squares(
            x.iter().map(|&p| {
                let w = sub(p, c);
                let z = dot(w, axis);
                let e = unit(sub(w, scale(axis, z)));
                let rho = dot(w, e);
                let turn = |t: Vec3| -z * dot(e, t) - slope * dot(w, t);
                let mut row = vec![-dot(e, u), -dot(e, v), turn(u), turn(v), -1.0, -z];
                row.truncate(n);
                (row, -(rho - radius - slope * z))
            }),
            n,
        )?;
        c = add(c, add(scale(u, step[0]), scale(v, step[1])));
        axis = unit(add(axis, add(scale(u, step[2]), scale(v, step[3]))));
        radius += step[4];
        slope += step.get(5).unwrap_or(&0.0);
        if step.iter().all(|s| s.abs() < 1e-15) {
            break;
        }
    }
    Some(Shape::Cone {
        point: add(centre, scale(c, size)),
        axis,
        radius: radius * size,
        slope,
    })
}

/// The shape of a piece from its points, those of them that are no [`corners`] left out for the second try, and the area vectors
/// of its faces; `None` when it is none of the three.
fn recognised(points: &[Vec3], corners: &[Vec3], areas: &[Vec3]) -> Option<Shape> {
    let near = |s: &Shape, of: &[Vec3]| s.farthest(of) <= FOUND * frame(of).1;
    if let Some(s) = plane(points, areas).filter(|s| near(s, points)) {
        return Some(s);
    }
    let fitted = |of: &[Vec3], cone| {
        let s = (of.len() >= ENOUGH).then(|| round(of, areas, cone))??;
        near(&s, of).then_some(s)
    };
    let one = |of| fitted(of, false).or_else(|| fitted(of, true));
    one(points).or_else(|| one(corners))
}

/// The points `ids` of `faces` without those in the middle of a straight edge or of a flat face. A volume mesher that splits an
/// edge or a face of its surface puts a point there: it is on the triangles, but not on the curved wall that they stand for. All
/// of `ids` when fewer than three are left.
fn corners(mesh: &Mesh, faces: &[usize], ids: &[usize]) -> Vec<Vec3> {
    /// The cosine of 1.4e-6 rad.
    const STRAIGHT: f64 = 1.0 - 1e-12;
    let mut around: BTreeMap<usize, (Vec<usize>, Vec<Vec3>)> = BTreeMap::new();
    for &f in faces {
        let (of, normal) = (mesh.face_points(f), unit(mesh.face_area_vectors()[f]));
        for (k, &q) in of.iter().enumerate() {
            let (edges, normals) = around.entry(q).or_default();
            for other in [of[(k + 1) % of.len()], of[(k + of.len() - 1) % of.len()]] {
                edges.push(other);
            }
            normals.push(normal);
        }
    }
    let kept = ids.iter().filter(|q| {
        let (edges, normals) = &around[q];
        let to: Vec<Vec3> = edges
            .iter()
            .map(|&o| unit(sub(mesh.points()[o], mesh.points()[**q])))
            .collect();
        let straight = to.iter().any(|a| to.iter().any(|b| dot(*a, *b) <= -STRAIGHT));
        // on the rim of the piece an edge has one face
        let rim = edges.iter().any(|o| edges.iter().filter(|p| *p == o).count() == 1);
        !straight && (rim || normals.iter().any(|n| dot(*n, normals[0]) < STRAIGHT))
    });
    let kept: Vec<Vec3> = kept.map(|&q| mesh.points()[q]).collect();
    if kept.len() < 3 {
        return ids.iter().map(|&q| mesh.points()[q]).collect();
    }
    kept
}

/// A piece of wall with its shape.
#[derive(Debug, Clone)]
struct Piece {
    patch: String,
    shape: Shape,
    limit: f64,
}

/// A point that slides: the pieces it belongs to with its first distance from each, and whether it is a corner of three.
#[derive(Debug, Clone)]
struct Slider {
    point: usize,
    on: Vec<(usize, f64)>,
    corner: bool,
}

/// The wall point that is farthest off, against the limit of its wall.
#[derive(Debug, Clone, PartialEq)]
pub struct WallDistance {
    /// The patch.
    pub patch: String,
    /// `plane`, `cylinder`, `cone` or `surface`.
    pub shape: &'static str,
    /// Where the point is.
    pub position: Vec3,
    /// How far it has left the shape [m].
    pub distance: f64,
    /// The distance above which a run warns [m].
    pub limit: f64,
    /// The moving patch whose motion took the point off; `None` for a point that slides.
    pub moved_by: Option<String>,
}

/// The shapes of the walls that points slide along.
#[derive(Debug, Clone)]
pub struct WallShapes {
    pieces: Vec<Piece>,
    sliders: Vec<Slider>,
    /// The points that a moving patch shares with a wall, with the place of that patch in `moving`.
    rims: Vec<(Slider, usize)>,
    moving: Vec<String>,
    /// Points, faces and cells of the mesh they were found in.
    mesh: [usize; 3],
}

impl WallShapes {
    /// The shapes of `walls` (patches with the shape that the case names; patches without faces that bound the flow are left
    /// out). The points in `held` do not slide; those of the patches `moving` among them are measured. An error names the patch and what is wrong with its named shape.
    pub fn new(
        mesh: &Mesh,
        walls: &[(String, ShapeKind, Option<ShapeGeometry>)],
        held: &[bool],
        moving: &[String],
    ) -> Result<WallShapes, (String, String)> {
        let mut pieces = Vec::new();
        let mut on: BTreeMap<usize, Vec<(usize, Vec3)>> = BTreeMap::new();
        for (name, kind, geometry) in walls {
            let Some(patch) = mesh.patch(name) else { continue };
            if matches!(patch.kind, PatchKind::Empty | PatchKind::Cyclic) || patch.faces().is_empty() {
                continue;
            }
            let faces: Vec<usize> = patch.faces().collect();
            let (group, links) = groups(mesh, &faces, *kind == ShapeKind::Auto);
            let n_groups = group.iter().max().map_or(0, |g| g + 1);
            for g in 0..n_groups {
                let of: Vec<usize> = (0..faces.len()).filter(|&i| group[i] == g).map(|i| faces[i]).collect();
                let mut ids: Vec<usize> = of.iter().flat_map(|&f| mesh.face_points(f)).copied().collect();
                ids.sort_unstable();
                ids.dedup();
                let points: Vec<Vec3> = ids.iter().map(|&q| mesh.points()[q]).collect();
                let areas: Vec<Vec3> = of.iter().map(|&f| mesh.face_area_vectors()[f]).collect();
                let shape = match named(&points, &corners(mesh, &of, &ids), &areas, *kind, *geometry)
                    .map_err(|e| (name.clone(), e))?
                {
                    Some(s) => s,
                    None => Shape::Surface(triangles(mesh, &of)),
                };
                let links = links.iter().filter(|l| group[l.0] == g && group[l.1] == g);
                let limit = limit(mesh, &areas, links.map(|&(a, b)| (faces[a], faces[b])));
                for &f in &of {
                    let area = mesh.face_area_vectors()[f];
                    for &q in mesh.face_points(f) {
                        let list = on.entry(q).or_default();
                        match list.iter_mut().find(|(p, _)| *p == pieces.len()) {
                            Some((_, n)) => *n = add(*n, area),
                            None => list.push((pieces.len(), area)),
                        }
                    }
                }
                pieces.push(Piece {
                    patch: name.clone(),
                    shape,
                    limit,
                });
            }
        }
        let mut mover = vec![usize::MAX; mesh.n_points()];
        for (i, p) in moving.iter().enumerate().filter_map(|(i, n)| Some((i, mesh.patch(n)?))) {
            for &q in p.faces().flat_map(|f| mesh.face_points(f)) {
                mover[q] = mover[q].min(i);
            }
        }
        let (mut sliders, mut rims) = (Vec::new(), Vec::new());
        for (point, list) in on {
            if held[point] && mover[point] == usize::MAX {
                continue;
            }
            let slider = {
                let mut base: Vec<Vec3> = Vec::new();
                for (_, n) in &list {
                    across_all(&base, unit(*n), 0.1).into_iter().for_each(|b| base.push(b));
                }
                let first = |p: usize| match &pieces[p].shape {
                    // the triangles are the shape: a point of theirs is on them
                    Shape::Surface(_) => 0.0,
                    s => s.distance(mesh.points()[point]).0,
                };
                Slider {
                    point,
                    corner: base.len() == 3,
                    on: list.iter().map(|&(p, _)| (p, first(p))).collect(),
                }
            };
            if held[point] {
                rims.push((slider, mover[point]));
            } else {
                sliders.push(slider);
            }
        }
        Ok(WallShapes {
            pieces,
            sliders,
            rims,
            moving: moving.to_vec(),
            mesh: [mesh.n_points(), mesh.n_faces(), mesh.n_cells()],
        })
    }

    /// Whether `mesh` has as many points, faces and cells as the mesh they were found in.
    pub fn belongs_to(&self, mesh: &Mesh) -> bool {
        self.mesh == [mesh.n_points(), mesh.n_faces(), mesh.n_cells()]
    }

    /// The pieces: patch, kind of shape, and for a cylinder or a cone its radius at `point`, axis and half angle.
    pub fn found(&self) -> Vec<(&str, &'static str, Option<ShapeGeometry>)> {
        let geometry = |s: &Shape| match s {
            Shape::Cone {
                point,
                axis,
                radius,
                slope,
            } => Some(ShapeGeometry {
                point: *point,
                axis: *axis,
                radius: *radius,
                half_angle: slope.atan(),
            }),
            _ => None,
        };
        let one = |p: &'_ Piece| (p.shape.name(), geometry(&p.shape));
        self.pieces
            .iter()
            .map(|p| (p.patch.as_str(), one(p).0, one(p).1))
            .collect()
    }

    /// Put the sliding points among `points`, whose first places are `first`, back on their walls: each to the nearest place
    /// that is as far from every shape it belongs to as it was. `active` are the directions of the mesh that are solved.
    pub fn hold(&self, first: &[Vec3], points: &mut [Vec3], active: [bool; 3]) {
        for s in &self.sliders {
            let from = first[s.point];
            let mut x = points[s.point];
            if s.corner {
                x = from;
            }
            for _ in 0..50 {
                if s.corner {
                    break;
                }
                // the shortest step that sets every distance right to first order
                let (mut step, mut base) = (ZERO, Vec::new());
                for &(p, far) in &s.on {
                    let (d, n) = self.pieces[p].shape.distance(x);
                    if let Some(q) = across_all(&base, n, 1e-3) {
                        step = add(step, scale(q, (far - d - dot(n, step)) / dot(n, q)));
                        base.push(q);
                    }
                }
                x = add(x, step);
                if norm(step) <= 4e-16 * norm(x) {
                    break;
                }
            }
            for k in 0..3 {
                points[s.point][k] = if active[k] { x[k] } else { from[k] };
            }
        }
    }

    /// The sliding point that is farthest off its shape, against the limit of its wall; `None` when no point slides.
    pub fn measure(&self, points: &[Vec3]) -> Option<WallDistance> {
        self.farthest(self.sliders.iter().map(|s| (s, None)), points)
    }

    /// The same for the points that a moving patch shares with a wall: its motion takes them off (ADR 1678, amendment 1).
    pub fn measure_rims(&self, points: &[Vec3]) -> Option<WallDistance> {
        self.farthest(self.rims.iter().map(|(s, m)| (s, Some(*m))), points)
    }

    fn farthest<'a>(
        &self,
        of: impl Iterator<Item = (&'a Slider, Option<usize>)>,
        points: &[Vec3],
    ) -> Option<WallDistance> {
        let mut worst: Option<(f64, usize, usize, f64, Option<usize>)> = None;
        for (s, mover) in of {
            for &(p, far) in &s.on {
                let off = (self.pieces[p].shape.distance(points[s.point]).0 - far).abs();
                let share = off / self.pieces[p].limit;
                if worst.map_or(true, |w| share > w.0) {
                    worst = Some((share, p, s.point, off, mover));
                }
            }
        }
        worst.map(|(_, p, q, distance, mover)| WallDistance {
            moved_by: mover.map(|m| self.moving[m].clone()),
            patch: self.pieces[p].patch.clone(),
            shape: self.pieces[p].shape.name(),
            position: points[q],
            distance,
            limit: self.pieces[p].limit,
        })
    }
}

/// The unit vector of the part of `n` across the orthonormal `base`; `None` when that part is not longer than `least`.
fn across_all(base: &[Vec3], n: Vec3, least: f64) -> Option<Vec3> {
    let rest = base.iter().fold(n, |r, &b| sub(r, scale(b, dot(r, b))));
    (norm(rest) > least).then(|| unit(rest))
}

/// The shape that the case names, or the one recognised; `None` for the triangles.
fn named(
    points: &[Vec3],
    corners: &[Vec3],
    areas: &[Vec3],
    kind: ShapeKind,
    geometry: Option<ShapeGeometry>,
) -> Result<Option<Shape>, String> {
    let shape = match (kind, geometry) {
        (ShapeKind::Auto, _) => return Ok(recognised(points, corners, areas)),
        (ShapeKind::Surface, _) => return Ok(None),
        (ShapeKind::Plane, Some(g)) => Some(Shape::Plane {
            point: g.point,
            normal: unit(g.axis),
        }),
        (ShapeKind::Plane, None) => plane(points, areas),
        (_, Some(g)) => Some(Shape::Cone {
            point: g.point,
            axis: unit(g.axis),
            radius: g.radius,
            slope: g.half_angle.tan(),
        }),
        (kind, None) => round(corners, areas, kind == ShapeKind::Cone),
    };
    let Some(shape) = shape else {
        return Err("the points of this patch do not determine such a shape: give point, axis and radius".into());
    };
    let (far, size) = (shape.farthest(corners), frame(points).1);
    // not `>`, so that a value that is no number is refused too
    if far.is_nan() || far > NAMED * size {
        return Err(format!(
            "a point of this patch is {far:.3e} m from that {}, more than {NAMED} of the size of the patch, {size:.3e} m",
            shape.name()
        ));
    }
    Ok(Some(shape))
}

/// The group of every face, and the pairs of neighbours (both by their place in `faces`). With `cut` faces that meet at an edge
/// sharper than [`FEATURE_ANGLE_DEG`] are no neighbours and the groups are what is connected; without it there is one group.
fn groups(mesh: &Mesh, faces: &[usize], cut: bool) -> (Vec<usize>, Vec<(usize, usize)>) {
    let mut edges: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for (i, &f) in faces.iter().enumerate() {
        let ids = mesh.face_points(f);
        for k in 0..ids.len() {
            let (a, b) = (ids[k], ids[(k + 1) % ids.len()]);
            edges.entry((a.min(b), a.max(b))).or_default().push(i);
        }
    }
    let least = FEATURE_ANGLE_DEG.to_radians().cos();
    let normal = |i: usize| unit(mesh.face_area_vectors()[faces[i]]);
    let links: Vec<(usize, usize)> = edges
        .values()
        .filter(|e| e.len() == 2 && dot(normal(e[0]), normal(e[1])) >= least)
        .map(|e| (e[0], e[1]))
        .collect();
    let mut beside = vec![Vec::new(); faces.len()];
    for &(a, b) in &links {
        beside[a].push(b);
        beside[b].push(a);
    }
    if !cut {
        return (vec![0; faces.len()], links);
    }
    let mut group = vec![usize::MAX; faces.len()];
    let mut n = 0;
    for i in 0..faces.len() {
        if group[i] != usize::MAX {
            continue;
        }
        group[i] = n;
        let mut open = vec![i];
        while let Some(a) = open.pop() {
            for &b in &beside[a] {
                if group[b] == usize::MAX {
                    group[b] = n;
                    open.push(b);
                }
            }
        }
        n += 1;
    }
    (group, links)
}

fn triangles(mesh: &Mesh, faces: &[usize]) -> Triangles {
    let x = |q: usize| mesh.points()[q];
    let fan = |&f: &usize| {
        let ids = mesh.face_points(f);
        (1..ids.len() - 1).map(move |k| [x(ids[0]), x(ids[k]), x(ids[k + 1])])
    };
    Triangles::new(faces.iter().flat_map(fan).collect())
}

/// The distance above which a run warns (ADR 1678): the smaller of what changes the volume of the mesh by 1e-3 when the whole
/// piece is off by it, and of what its faces are off a smooth shape anyway (at least 1e-3 of the distance of two faces).
fn limit(mesh: &Mesh, areas: &[Vec3], links: impl Iterator<Item = (usize, usize)>) -> f64 {
    let area: f64 = areas.iter().map(|&a| norm(a)).sum();
    let volume: f64 = mesh.cell_volumes().iter().sum();
    let centre = |f: usize| polygon_geometry(mesh.points(), mesh.face_points(f)).0;
    let (mut bow, mut sum, mut n) = (0.0f64, 0.0, 0);
    for (a, b) in links {
        let far = norm(sub(centre(a), centre(b)));
        let [na, nb] = [a, b].map(|f| unit(mesh.face_area_vectors()[f]));
        bow = bow.max(far * dot(na, nb).clamp(-1.0, 1.0).acos() / 8.0);
        sum += far;
        n += 1;
    }
    let spacing = if n > 0 { sum / n as f64 } else { area.sqrt() };
    (1e-3 * volume / area).min(bow.max(1e-3 * spacing))
}
