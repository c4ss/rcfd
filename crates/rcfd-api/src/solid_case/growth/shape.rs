//! The part whose surface moves (F-1662, ADR 1744): what holds each node (D4), one step (D3, D5), its limits (D6), the
//! nodes inside (D7) and the cells (D8).

use rcfd_core::cancel::point;
use rcfd_core::vec3::{add, axpy, dot, norm, scale, sub, unit, Vec3};
use rcfd_fem::element::element_for;
use rcfd_fem::mesh::FaceRef;
use rcfd_fem::SolidMesh;
use rcfd_mesh::reshape::{follow, Hold, Least, Patch};
use std::collections::BTreeSet;

/// How often a step is halved near a broken limit (D6).
const TRIES: usize = 24;
/// Below this share of the step a place stays.
const LEAST_WEIGHT: f64 = 0.1;
/// How often a step is halved as a whole, when that did not help.
const HALVINGS: usize = 12;
/// A cell is bad below this share of its first `det J` (D8).
pub(in crate::solid_case) const LEFT_OF_CELL: f64 = 0.1;
/// The volume is kept within this share.
const VOLUME: f64 = 1e-13;

/// The limits of `[growth]`; 0 is no limit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Limits {
    pub radius: f64,
    pub wall: f64,
    pub r#move: f64,
}

/// The part and its moving surface.
#[derive(Debug, Clone)]
pub(super) struct Shape {
    first: SolidMesh,
    pub patch: Patch,
    /// The whole outside.
    skin: Vec<[usize; 3]>,
    /// What each node may do.
    holds: Vec<Hold>,
    /// Edges between corners.
    edges: Vec<[usize; 2]>,
    /// Mid-edge nodes with the ends of their edges.
    middles: Vec<[usize; 3]>,
    /// The first [`Shape::cell`] of every element.
    cells: Vec<f64>,
    pub limits: Limits,
    /// `r` of D3.
    pub smoothing: f64,
}

/// What is measured on a surface.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Measured {
    pub radius: Option<Least>,
    pub wall: Option<Least>,
    pub r#move: f64,
}

/// A step and what held it back.
#[derive(Debug, Clone)]
pub(super) struct Step {
    /// The new places of all nodes.
    pub nodes: Vec<Vec3>,
    /// The ratio of the value to the target at every node of the patch.
    pub ratio: Vec<f64>,
    /// The target used.
    pub target: f64,
    /// Whether the patch's nodes are held by a limit.
    pub limited: Vec<bool>,
    /// The largest move of this step.
    pub largest: f64,
}

/// The target of a step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Aim {
    Value(f64),
    Even,
    Volume(f64),
}

/// The triangles of a face, counter-clockwise from outside: `nodes` are its corners and then its mid-edge nodes.
fn triangles(nodes: &[usize], corners: usize) -> Vec<[usize; 3]> {
    let n = nodes;
    match (corners, n.len()) {
        (3, 3) => vec![[n[0], n[1], n[2]]],
        (3, _) => vec![
            [n[0], n[3], n[5]],
            [n[1], n[4], n[3]],
            [n[2], n[5], n[4]],
            [n[3], n[4], n[5]],
        ],
        (_, 4) => vec![[n[0], n[1], n[2]], [n[0], n[2], n[3]]],
        _ => vec![
            [n[0], n[4], n[7]],
            [n[1], n[5], n[4]],
            [n[2], n[6], n[5]],
            [n[3], n[7], n[6]],
            [n[4], n[5], n[6]],
            [n[4], n[6], n[7]],
        ],
    }
}

/// The edges between corners, and the mid-edge nodes each with the ends of its edge; both ascending.
pub(in crate::solid_case) fn edges_and_middles(mesh: &SolidMesh) -> (Vec<[usize; 2]>, Vec<[usize; 3]>) {
    let (mut edges, mut middles) = (BTreeSet::new(), BTreeSet::new());
    for e in 0..mesh.n_elements() {
        let (kind, n) = (mesh.element_kind(e), mesh.element_nodes(e));
        let quadratic = n.len() > kind.corners();
        for &[a, b] in kind.edges() {
            let (a, b) = (n[a].min(n[b]), n[a].max(n[b]));
            edges.insert([a, b]);
        }
        if quadratic {
            // the middle of an edge is the node whose shape reference lies between the ends
            let x = kind.reference_nodes();
            for &[a, b] in kind.edges() {
                let middle = scale(add(x[a], x[b]), 0.5);
                if let Some(m) = (kind.corners()..n.len()).find(|&m| norm(sub(x[m], middle)) < 1e-9) {
                    middles.insert([n[m], n[a].min(n[b]), n[a].max(n[b])]);
                }
            }
        }
    }
    (edges.into_iter().collect(), middles.into_iter().collect())
}

impl Shape {
    /// The part `first` with the surface `faces`; `stay` are nodes that do not move, `material` that of each element. The
    /// error says why the surface cannot move.
    pub fn new(
        first: SolidMesh,
        faces: &[FaceRef],
        stay: &[usize],
        material: &[usize],
        limits: Limits,
        smoothing: Option<f64>,
    ) -> Result<Shape, String> {
        let moving: BTreeSet<FaceRef> = faces.iter().copied().collect();
        let tris = |f: FaceRef| {
            let corners = first.element_kind(f.element).corners_of_face(f.face);
            triangles(&first.face_nodes(f), corners)
        };
        let (mut skin, mut own) = (Vec::new(), Vec::new());
        let mut normals: Vec<Vec<Vec3>> = vec![Vec::new(); first.nodes().len()];
        for at in first.face_incidence().values() {
            let moves = at.iter().any(|f| moving.contains(f));
            let outside = at.len() == 1;
            if moves && !outside {
                return Err("it has a face inside the part".into());
            }
            let between = at.windows(2).any(|w| material[w[0].element] != material[w[1].element]);
            if !(outside || between) {
                continue;
            }
            for t in tris(at[0]) {
                if moves {
                    own.push(t);
                } else {
                    let [a, b, c] = t.map(|n| first.nodes()[n]);
                    let n = unit(rcfd_core::vec3::cross(sub(b, a), sub(c, a)));
                    t.iter().for_each(|&i| normals[i].push(n));
                }
                if outside {
                    skin.push(t);
                }
            }
        }
        let mut holds: Vec<Hold> = normals.iter().map(|n| Hold::of(n)).collect();
        stay.iter().for_each(|&n| holds[n] = Hold::Fixed);
        let (edges, middles) = edges_and_middles(&first);
        let patch = Patch::new(own);
        let smoothing = smoothing.unwrap_or_else(|| 3.0 * patch.mean_edge(first.nodes()));
        let mut out = Shape {
            cells: Vec::new(),
            first,
            patch,
            skin,
            holds,
            edges,
            middles,
            limits,
            smoothing,
        };
        out.cells = (0..out.first.n_elements()).map(|e| cell(&out.first, e)).collect();
        if out.ways(out.first.nodes()).iter().all(Option::is_none) {
            return Err("none of its nodes can move: all are held by faces that stay".into());
        }
        Ok(out)
    }

    /// The first mesh.
    pub fn first(&self) -> &SolidMesh {
        &self.first
    }

    /// The direction in which each node of the patch grows (D3, D4); `None` where it stays.
    fn ways(&self, nodes: &[Vec3]) -> Vec<Option<Vec3>> {
        let one = |(&n, normal): (&usize, Vec3)| {
            let way = self.holds[n].through(normal);
            // across a face that stays there is nowhere to go
            (norm(way) > 0.1).then(|| unit(way))
        };
        self.patch
            .nodes()
            .iter()
            .zip(self.patch.normals(nodes))
            .map(one)
            .collect()
    }

    /// The nodes of the patch that can move.
    pub fn free(&self, nodes: &[Vec3]) -> Vec<bool> {
        self.ways(nodes).iter().map(Option::is_some).collect()
    }

    /// The mean of `values` over the nodes of the patch that can move, by their area (D5).
    pub fn mean(&self, nodes: &[Vec3], values: &[f64]) -> f64 {
        let areas = self.patch.areas(nodes);
        let (mut sum, mut area) = (0.0, 0.0);
        for ((a, v), _) in areas.iter().zip(values).zip(self.free(nodes)).filter(|(_, free)| *free) {
            sum += a * v;
            area += a;
        }
        sum / area
    }

    /// All nodes with the patch at the places `moved` (D7).
    fn with_surface(&self, moved: &[Vec3]) -> Result<Vec<Vec3>, String> {
        let first = self.first.nodes();
        let given: Vec<(usize, Vec3)> = self
            .patch
            .nodes()
            .iter()
            .zip(moved)
            .map(|(&n, p)| (n, sub(*p, first[n])))
            .collect();
        let mut u = follow(first, &self.edges, &self.holds, &given).map_err(|e| e.to_string())?;
        let on_patch = |n: usize| self.patch.nodes().binary_search(&n).is_ok();
        for &[m, a, b] in self.middles.iter().filter(|m| !on_patch(m[0])) {
            u[m] = self.holds[m].through(scale(add(u[a], u[b]), 0.5));
        }
        let mut out: Vec<Vec3> = first.iter().zip(&u).map(|(p, u)| add(*p, *u)).collect();
        // to the bit the places that were judged
        self.patch.nodes().iter().zip(moved).for_each(|(&n, p)| out[n] = *p);
        Ok(out)
    }

    /// The volume of the part at these places.
    pub fn volume(&self, nodes: &[Vec3]) -> Result<f64, String> {
        let mesh = self.first.with_nodes(nodes.to_vec()).map_err(|e| e.to_string())?;
        Ok((0..mesh.n_elements()).map(|e| mesh.element_volume(e)).sum())
    }

    /// The limits measured at these places (D6).
    pub fn measure(&self, nodes: &[Vec3]) -> Measured {
        let first = self.first.nodes();
        let far = self.patch.nodes().iter().map(|&n| norm(sub(nodes[n], first[n])));
        Measured {
            radius: self.patch.least(&self.patch.radii(nodes)),
            wall: self.patch.least(&self.patch.walls(nodes, &self.skin)),
            r#move: far.fold(0.0, f64::max),
        }
    }

    /// The nodes of the patch where the places break a limit.
    fn broken(&self, nodes: &[Vec3]) -> Vec<bool> {
        let mut out = vec![false; self.patch.nodes().len()];
        let mut look = |least: f64, values: &dyn Fn() -> Vec<Option<f64>>| {
            if least > 0.0 {
                let bad = values().into_iter().map(|v| v.is_some_and(|v| v < least));
                out.iter_mut().zip(bad).for_each(|(o, b)| *o |= b);
            }
        };
        look(self.limits.radius, &|| self.patch.radii(nodes));
        look(self.limits.wall, &|| self.patch.walls(nodes, &self.skin));
        out
    }

    /// How far each node of the patch may go along its way: not further than `largest_move` from its first place, and not
    /// nearer to the wall behind it than `smallest_wall`.
    fn bounds(&self, nodes: &[Vec3], ways: &[Option<Vec3>]) -> Vec<[f64; 2]> {
        let first = self.first.nodes();
        let most = self.limits.r#move;
        let walls = match self.limits.wall > 0.0 {
            true => self.patch.walls(nodes, &self.skin),
            false => vec![None; ways.len()],
        };
        let one = |((&n, way), wall): ((&usize, &Option<Vec3>), Option<f64>)| {
            let Some(way) = way else { return [0.0; 2] };
            let mut b = [f64::NEG_INFINITY, f64::INFINITY];
            if most > 0.0 {
                // the ends of the ball on the line of the way
                let u = sub(nodes[n], first[n]);
                let along = dot(u, *way);
                let root = (along * along + (most * most - dot(u, u)).max(0.0)).sqrt();
                b = [(-along - root).min(0.0), (root - along).max(0.0)];
            }
            if let Some(w) = wall {
                b[0] = b[0].max((self.limits.wall - w).min(0.0));
            }
            b
        };
        self.patch.nodes().iter().zip(ways).zip(walls).map(one).collect()
    }

    /// One step from the places `nodes` with the value at every node of the patch (D3, D5, D6). A step that no share of
    /// keeps the limits moves nothing, and `limited` says where they broke.
    pub fn step(&self, nodes: &[Vec3], values: &[f64], aim: Aim) -> Result<Step, String> {
        let ways = self.ways(nodes);
        let free = self.bounds(nodes, &ways);
        let r = self.smoothing;
        let mean = self.mean(nodes, values);
        if !(mean > 0.0 && mean.is_finite()) {
            return Err(format!("the mean value over the surface is {mean}: nothing loads it"));
        }
        let mut weights = vec![1.0; values.len()];
        let mut whole = 1.0;
        let mut target = mean;
        let mut bad = Vec::new();
        for k in 0..TRIES + HALVINGS {
            point();
            // where nothing helped the surface stays
            let bounds: Vec<[f64; 2]> = free
                .iter()
                .zip(&weights)
                .map(|(b, w)| if *w < LEAST_WEIGHT { [0.0; 2] } else { *b })
                .collect();
            let surface = |target: f64| -> Result<(Vec<Vec3>, Vec<f64>), String> {
                let source = values
                    .iter()
                    .zip(&weights)
                    .map(|(v, w)| w * r * (v / target - 1.0).clamp(-1.0, 1.0));
                let source: Vec<f64> = source.collect();
                let d = self
                    .patch
                    .smooth(nodes, r, &source, &bounds)
                    .map_err(|e| e.to_string())?;
                let place = |((&n, way), d): ((&usize, &Option<Vec3>), &f64)| {
                    let mut p = nodes[n];
                    if let Some(way) = way {
                        axpy(&mut p, whole * d, *way);
                    }
                    p
                };
                let moved = self.patch.nodes().iter().zip(&ways).zip(&d).map(place).collect();
                Ok((moved, d))
            };
            target = match aim {
                Aim::Value(t) => t,
                Aim::Even => mean,
                Aim::Volume(v) => self.target_for_volume(nodes, mean, v, &surface)?,
            };
            let (moved, d) = surface(target)?;
            let all = self.with_surface(&moved)?;
            bad = self.broken(&all);
            if bad.contains(&true) {
                if k < TRIES {
                    self.halve_near(nodes, &bad, &mut weights);
                } else {
                    whole *= 0.5;
                }
                continue;
            }
            let far = self.patch.nodes().iter().map(|&n| norm(sub(all[n], nodes[n])));
            let at_bound = d.iter().zip(&free).map(|(d, b)| *d <= b[0] || *d >= b[1]);
            return Ok(Step {
                largest: far.fold(0.0, f64::max),
                ratio: values.iter().map(|v| v / target).collect(),
                target,
                limited: at_bound.zip(&weights).map(|(b, w)| b || *w < 1.0).collect(),
                nodes: all,
            });
        }
        Ok(Step {
            largest: 0.0,
            ratio: values.iter().map(|v| v / target).collect(),
            target,
            limited: bad,
            nodes: nodes.to_vec(),
        })
    }

    /// Halves the weights within `r` of the broken places.
    fn halve_near(&self, nodes: &[Vec3], bad: &[bool], weights: &mut [f64]) {
        let own = self.patch.nodes();
        let broken: Vec<Vec3> = own
            .iter()
            .zip(bad)
            .filter(|(_, b)| **b)
            .map(|(&n, _)| nodes[n])
            .collect();
        for (w, &n) in weights.iter_mut().zip(own) {
            if broken.iter().any(|p| norm(sub(nodes[n], *p)) <= self.smoothing) {
                *w *= 0.5;
            }
        }
    }

    /// The target for which the volume after the step is `volume` (D5), by the secant rule in 1 over the target. The volume
    /// inside the surface does not depend on the nodes within, so they stay here.
    fn target_for_volume(
        &self,
        nodes: &[Vec3],
        mean: f64,
        volume: f64,
        surface: &dyn Fn(f64) -> Result<(Vec<Vec3>, Vec<f64>), String>,
    ) -> Result<f64, String> {
        let excess = |x: f64| -> Result<f64, String> {
            let mut all = nodes.to_vec();
            let (moved, _) = surface(1.0 / x)?;
            self.patch.nodes().iter().zip(moved).for_each(|(&n, p)| all[n] = p);
            Ok(self.volume(&all)? / volume - 1.0)
        };
        let (mut a, mut b) = (1.0 / mean, 1.001 / mean);
        let (mut fa, mut fb) = (excess(a)?, excess(b)?);
        for _ in 0..30 {
            if fb.abs() <= VOLUME || fb == fa {
                break;
            }
            let x = (b - fb * (b - a) / (fb - fa)).clamp(0.5 * b, 2.0 * b);
            (a, fa) = (b, fb);
            (b, fb) = (x, excess(x)?);
        }
        if fa.abs() < fb.abs() {
            (b, fb) = (a, fa);
        }
        if fb.abs() > 1e-10 {
            return Err(format!(
                "no target keeps the volume: it is off by {:.1e} of it; the limits leave too few places to give and take",
                fb
            ));
        }
        Ok(1.0 / b)
    }

    /// The first cell that became bad at these places (D8): the element and its middle.
    pub fn bad_cell(&self, mesh: &SolidMesh) -> Option<(usize, Vec3)> {
        let bad = |e: &usize| {
            let now = cell(mesh, *e);
            now.is_nan() || now <= LEFT_OF_CELL * self.cells[*e]
        };
        let e = (0..mesh.n_elements()).find(bad)?;
        let nodes = mesh.element_nodes(e);
        let mut middle = [0.0; 3];
        nodes
            .iter()
            .for_each(|&n| axpy(&mut middle, 1.0 / nodes.len() as f64, mesh.nodes()[n]));
        Some((e, middle))
    }
}

/// The least `det J` of a cell over its largest, at its nodes and at the points where it is summed.
pub(in crate::solid_case) fn cell(mesh: &SolidMesh, element: usize) -> f64 {
    let kind = mesh.element_kind(element);
    let of = element_for(kind);
    let mut at = mesh.jacobians_at_nodes(element);
    at.extend(mesh.jacobians_at(element, of.stiffness_rule().points()));
    at.extend(mesh.jacobians_at(element, of.mass_rule().points()));
    let most = at.iter().fold(f64::NEG_INFINITY, |m, j| m.max(*j));
    let least = at.iter().fold(f64::INFINITY, |m, j| m.min(*j));
    if most > 0.0 {
        least / most
    } else {
        -1.0
    }
}
