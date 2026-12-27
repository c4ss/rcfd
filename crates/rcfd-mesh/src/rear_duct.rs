//! What stands behind an axial-fan passage: a hub that ends, a shaft behind it and a casing contour such as a diffuser (F-880,
//! ADR 1563; `mesh.fan.rear_z` and its companions).
//!
//! The outlet of every fan passage is a plane `z = const`. [`add_rear_duct`] draws each face of it on in the axial direction.
//! The angles stay, the radii follow the casing. Behind the hub, whose end is that plane, the edges of the outlet on the hub are
//! drawn inwards to the shaft, and that block goes on through the same axial layers. Cells and nodes of the passage are not
//! touched. Not validated for fan performance prediction.

use crate::fan::FanError;
use crate::fan_cgrid::{capped_cells, graded_two_sided};
use crate::mesh::{BoundarySpec, Mesh, PatchKind};
use rcfd_core::vec3::Vec3;
use std::collections::HashMap;

/// The steepest casing [deg] against the axis that is drawn.
const STEEPEST_DEG: f64 = 45.0;

/// The rear duct and its cells.
#[derive(Debug, Clone, PartialEq)]
pub struct RearDuct {
    /// Corners of the casing behind the outlet plane: `(distance, radius)` [m]; the first piece starts at the casing of the
    /// passage, the last corner is the new outlet.
    pub casing: Vec<(f64, f64)>,
    /// Radius of the shaft [m] behind the hub, to the new outlet.
    pub shaft_radius: f64,
    /// Axial layers.
    pub n_axial: usize,
    /// Layers between hub radius and shaft.
    pub n_shaft: usize,
}

/// The passage a rear duct is put behind.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Passage {
    /// Hub radius [m].
    pub r_hub: f64,
    /// Casing radius [m].
    pub r_shroud: f64,
    /// First cell at a wall [m].
    pub first_cell: f64,
    /// Growth of the wall cells.
    pub growth: f64,
    /// Wall cells with that growth.
    pub n_bl: usize,
}

impl RearDuct {
    /// What is wrong with the contour and the counts; paths are the keys of `mesh.fan`.
    pub fn problems(&self, p: &Passage) -> Vec<FanError> {
        let mut out = Vec::new();
        let mut bad = |path: &str, m: String| out.push(FanError::new(path, m));
        let mut last = (0.0, p.r_shroud);
        for (i, &(z, r)) in self.casing.iter().enumerate() {
            if z.is_nan() || z <= last.0 {
                bad(
                    &format!("rear_z[{i}]"),
                    format!("{z} m does not lie behind {} m", last.0),
                );
            } else if r.is_nan() || r <= p.r_hub {
                bad(
                    &format!("rear_radius[{i}]"),
                    format!("{r} m is not above r_hub = {} m", p.r_hub),
                );
            } else if ((r - last.1).abs() / (z - last.0)).atan().to_degrees() > STEEPEST_DEG {
                bad(
                    &format!("rear_radius[{i}]"),
                    format!("the casing in front of it is steeper than {STEEPEST_DEG} degrees against the axis"),
                );
            }
            last = (z, r);
        }
        if !(self.shaft_radius > 0.0 && self.shaft_radius < p.r_hub) {
            bad(
                "shaft_radius",
                format!(
                    "{} m must lie between 0 and r_hub = {} m; the mesh has no cells on the axis itself",
                    self.shaft_radius, p.r_hub
                ),
            );
        }
        if self.n_axial <= self.casing.len() {
            bad(
                "n_rear",
                format!(
                    "{} layers do not hold the {} pieces of the casing",
                    self.n_axial,
                    self.casing.len()
                ),
            );
        }
        if self.n_shaft < 2 * p.n_bl + 1 {
            bad(
                "n_shaft",
                format!(
                    "needs at least 2 n_bl + 1 = {} layers, has {}",
                    2 * p.n_bl + 1,
                    self.n_shaft
                ),
            );
        }
        out
    }

    /// Cells behind an outlet of `pitch` times `radial` faces.
    pub fn cells(&self, pitch: usize, radial: usize) -> usize {
        pitch
            .saturating_mul(radial.saturating_add(self.n_shaft))
            .saturating_mul(self.n_axial)
    }

    /// Casing radius at a distance `z` behind the outlet plane.
    pub fn casing_radius(&self, p: &Passage, z: f64) -> f64 {
        let mut last = (0.0, p.r_shroud);
        for &(b, r) in &self.casing {
            if z <= b {
                return last.1 + (r - last.1) * ((z - last.0) / (b - last.0));
            }
            last = (b, r);
        }
        last.1
    }

    /// Distances of the axial layers: small at the end of the hub, with a layer on every corner of the casing.
    fn layers(&self, p: &Passage) -> Result<Vec<f64>, FanError> {
        let end = self.casing.last().map_or(0.0, |c| c.0);
        let even = capped_cells(end, self.n_axial, p.first_cell, false).map_err(|e| FanError::new("n_rear", e))?;
        let mut z = even.clone();
        let mut from = 0;
        for (i, &(corner, _)) in self.casing.iter().enumerate() {
            let left = self.casing.len() - 1 - i;
            // the nearest layer that leaves one for every other corner
            let to = (from + 1..=self.n_axial - left)
                .min_by(|a, b| (even[*a] - corner).abs().total_cmp(&(even[*b] - corner).abs()))
                .unwrap_or(self.n_axial);
            let (a, b) = (z[from], corner);
            let to = if left == 0 { self.n_axial } else { to };
            if i == 0 {
                // the first cell behind the hub keeps its height
                let front = capped_cells(corner, to, p.first_cell, false).map_err(|e| FanError::new("n_rear", e))?;
                z[..to].copy_from_slice(&front[..to]);
            } else {
                for q in from + 1..to {
                    z[q] = a + (b - a) * ((even[q] - even[from]) / (even[to] - even[from]));
                }
            }
            z[to] = corner;
            from = to;
        }
        Ok(z)
    }
}

/// Put the rear duct behind the passage `mesh`. The new outlet is `outlet`, the casing goes on as `shroud`; new are the walls
/// `hub_end` (the rear face of the hub) and `shaft`.
pub fn add_rear_duct(mesh: &Mesh, p: &Passage, duct: &RearDuct) -> Result<Mesh, Vec<FanError>> {
    let problems = duct.problems(p);
    if !problems.is_empty() {
        return Err(problems);
    }
    let one = |m: String| vec![FanError::new("rear_z", format!("rear duct: {m}"))];
    let names = ["seam_lo", "seam_hi", "hub", "shroud", "outlet", "shaft", "hub_end"];
    let mut on: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (s, name) in names.iter().enumerate().take(4) {
        let patch = mesh
            .patch(name)
            .ok_or_else(|| one(format!("the passage has no patch {name}")))?;
        for f in patch.faces() {
            for e in edges(mesh.face_points(f)) {
                on.entry(sorted(e)).or_default().push(s);
            }
        }
    }
    let outlet = mesh
        .patch("outlet")
        .ok_or_else(|| one("the passage has no patch outlet".into()))?;
    let outlet_faces: Vec<Vec<usize>> = outlet.faces().map(|f| mesh.face_points(f).to_vec()).collect();
    let z0 = mesh.points()[outlet_faces[0][0]][2];
    if outlet_faces
        .iter()
        .flatten()
        .any(|&n| (mesh.points()[n][2] - z0).abs() > 1e-12)
    {
        return Err(one("the outlet of the passage is not a plane z = const".into()));
    }

    // the outlet's nodes, then those behind the hub: column c has radius and direction, layer 0 is the outlet plane
    let mut points = mesh.points().to_vec();
    let mut column: HashMap<usize, usize> = HashMap::new();
    let mut columns: Vec<(f64, [f64; 2])> = Vec::new();
    let mut first: Vec<usize> = Vec::new();
    for &n in outlet_faces.iter().flatten() {
        column.entry(n).or_insert_with(|| {
            let x = mesh.points()[n];
            let r = x[0].hypot(x[1]);
            columns.push((r, [x[0] / r, x[1] / r]));
            first.push(n);
            columns.len() - 1
        });
    }
    let mut hub_edges: Vec<(usize, usize)> = Vec::new();
    for f in &outlet_faces {
        for e in edges(f) {
            if on.get(&sorted(e)).is_some_and(|s| s.contains(&2)) {
                hub_edges.push((column[&e.0], column[&e.1]));
            }
        }
    }
    if hub_edges.is_empty() {
        return Err(one("the outlet of the passage has no edge on the hub".into()));
    }
    let inwards = graded_two_sided(
        p.r_hub - duct.shaft_radius,
        duct.n_shaft,
        p.first_cell,
        p.growth,
        p.n_bl,
    )
    .map_err(|e| vec![FanError::new("n_shaft", e)])?;
    let mut below: HashMap<usize, Vec<usize>> = HashMap::new();
    for c in hub_edges.iter().flat_map(|e| [e.0, e.1]) {
        if below.contains_key(&c) {
            continue;
        }
        let dir = columns[c].1;
        let mut line = vec![c];
        for (q, x) in inwards.iter().enumerate().skip(1) {
            let r = if q == duct.n_shaft {
                duct.shaft_radius
            } else {
                p.r_hub - x
            };
            line.push(columns.len());
            columns.push((r, dir));
            first.push(points.len());
            points.push([r * dir[0], r * dir[1], z0]);
        }
        below.insert(c, line);
    }

    // the plane that is drawn on: polygons of columns, and the patch (of `names`) that each outer edge lies on
    let mut side: HashMap<(usize, usize), usize> = HashMap::new();
    let mut plane: Vec<Vec<usize>> = Vec::new();
    for f in &outlet_faces {
        for e in edges(f) {
            if let Some(s) = on.get(&sorted(e)).and_then(|s| s.iter().find(|s| **s != 2)) {
                side.insert(sorted((column[&e.0], column[&e.1])), *s);
            }
        }
        plane.push(f.iter().map(|n| column[n]).collect());
    }
    let annulus = plane.len();
    for &(a, b) in &hub_edges {
        let (la, lb) = (&below[&a], &below[&b]);
        for q in 0..duct.n_shaft {
            plane.push(vec![la[q], lb[q], lb[q + 1], la[q + 1]]);
        }
        side.insert(sorted((la[duct.n_shaft], lb[duct.n_shaft])), 5);
    }
    // an outlet edge at the foot of a seam starts a line of the core on the same seam
    for f in &outlet_faces {
        for e in edges(f) {
            let Some(s) = on.get(&sorted(e)).and_then(|s| s.iter().find(|s| **s < 2)) else {
                continue;
            };
            for c in [column[&e.0], column[&e.1]] {
                if let Some(line) = below.get(&c) {
                    for w in line.windows(2) {
                        side.insert(sorted((w[0], w[1])), *s);
                    }
                }
            }
        }
    }

    let layers = duct.layers(p).map_err(|e| vec![e])?;
    let mut nodes = vec![first];
    for &z in &layers[1..] {
        let casing = duct.casing_radius(p, z);
        let stretch = (casing - p.r_hub) / (p.r_shroud - p.r_hub);
        nodes.push(
            columns
                .iter()
                .map(|&(r, dir)| {
                    let r = if r >= p.r_shroud * (1.0 - 1e-12) {
                        casing
                    } else if r > p.r_hub {
                        p.r_hub + (r - p.r_hub) * stretch
                    } else {
                        r
                    };
                    points.push([r * dir[0], r * dir[1], z0 + z]);
                    points.len() - 1
                })
                .collect::<Vec<usize>>(),
        );
    }

    let mut cells: Vec<Vec<Vec<usize>>> = (0..mesh.n_cells())
        .map(|c| {
            mesh.cell_faces(c)
                .iter()
                .map(|&f| mesh.face_points(f).to_vec())
                .collect()
        })
        .collect();
    let mut faces: Vec<Vec<Vec<usize>>> = vec![Vec::new(); names.len()];
    for (k, two) in nodes.windows(2).enumerate() {
        for (q, poly) in plane.iter().enumerate() {
            let front: Vec<usize> = poly.iter().map(|&c| two[0][c]).collect();
            let back: Vec<usize> = poly.iter().map(|&c| two[1][c]).collect();
            let mut cell = Vec::with_capacity(poly.len() + 2);
            for v in 0..poly.len() {
                let w = (v + 1) % poly.len();
                let face = vec![front[v], front[w], back[w], back[v]];
                if let Some(&s) = side.get(&sorted((poly[v], poly[w]))) {
                    faces[s].push(face.clone());
                }
                cell.push(face);
            }
            if k == 0 && q >= annulus {
                faces[6].push(front.clone());
            }
            if k + 1 == duct.n_axial {
                faces[4].push(back.clone());
            }
            cell.push(front);
            cell.push(back);
            cells.push(cell);
        }
    }
    let mut specs: Vec<BoundarySpec> = mesh
        .patches()
        .iter()
        .map(|patch| {
            let mut list: Vec<Vec<usize>> = if patch.name == "outlet" {
                Vec::new()
            } else {
                patch.faces().map(|f| mesh.face_points(f).to_vec()).collect()
            };
            if let Some(s) = names.iter().position(|n| *n == patch.name) {
                list.append(&mut faces[s]);
            }
            BoundarySpec {
                name: patch.name.clone(),
                kind: patch.kind.clone(),
                faces: list,
            }
        })
        .collect();
    for s in [6, 5] {
        specs.push(BoundarySpec {
            name: names[s].into(),
            kind: PatchKind::Wall,
            faces: std::mem::take(&mut faces[s]),
        });
    }
    let failed = |e: rcfd_core::Error| one(e.to_string());
    let mut long = Mesh::from_cell_faces(points, &cells, &specs).map_err(failed)?;
    if let Some(r) = mesh.patch("seam_lo").and_then(|s| s.rotation) {
        long.set_periodic_rotation("seam_lo", "seam_hi", r.origin, r.axis, r.angle)
            .map_err(failed)?;
    }
    for zone in mesh.cell_zones() {
        let mut ids = zone.ids.clone();
        if zone.name == "rotor" {
            ids.extend(mesh.n_cells()..long.n_cells());
        }
        long.add_cell_zone(&zone.name, ids).map_err(failed)?;
    }
    // faces that no patch lists get a patch of their own there: a gap
    if long.patches().len() != mesh.patches().len() + 2 {
        return Err(one("it does not close".into()));
    }
    if let Some(c) = long.cell_volumes().iter().position(|&v| v.is_nan() || v <= 0.0) {
        return Err(one(format!("cell {c} has no volume")));
    }
    Ok(long)
}

fn sorted(e: (usize, usize)) -> (usize, usize) {
    (e.0.min(e.1), e.0.max(e.1))
}

/// The edges of a polygon, as pairs of neighbours.
fn edges(f: &[usize]) -> impl Iterator<Item = (usize, usize)> + '_ {
    (0..f.len()).map(|i| (f[i], f[(i + 1) % f.len()]))
}

/// The nodes of a patch.
pub fn patch_points(mesh: &Mesh, name: &str) -> Vec<Vec3> {
    let mut ids: Vec<usize> = mesh
        .patch(name)
        .into_iter()
        .flat_map(|p| p.faces())
        .flat_map(|f| mesh.face_points(f).iter().copied())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids.into_iter().map(|n| mesh.points()[n]).collect()
}
