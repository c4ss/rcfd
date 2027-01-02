//! What the layers of cells at a wall came to, by group and by area (F-1846, ADR 1902): their number and height, and the free
//! cell behind them over the last layer. Measured on any mesh, so that a mesh that was only read says the same as the build.

use crate::mesh::Mesh;
use rcfd_core::vec3::{dot, norm, sub, Vec3};
use std::collections::BTreeMap;

/// A free cell this many times the group's own middle value, over the last layer, is not expected (ADR 1902, amendment 1).
pub const FREE_LIMIT: f64 = 3.0;
/// Below this part of the height asked the layers are much lower than expected.
pub const HEIGHT_LIMIT: f64 = 0.5;
/// The share of a group's area from which on that is a warning.
pub const AREA_LIMIT: f64 = 0.01;
/// The ratios of the free cell to the last layer for which the table always has the area above (ADR 1902, amendment 3).
pub const STEPS: [f64; 2] = [5.0, 10.0];

/// The smallest, the tenth, the middle and the largest value by area.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spread {
    /// The smallest.
    pub least: f64,
    /// A tenth of the area has this or less.
    pub tenth: f64,
    /// Half of the area has this or less.
    pub middle: f64,
    /// The largest.
    pub largest: f64,
}

impl Spread {
    /// Of values with their areas; `None` without one.
    fn of(mut all: Vec<(f64, f64)>) -> Option<Spread> {
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let whole: f64 = all.iter().map(|x| x.1).sum();
        let at = |share: f64| {
            let mut sum = 0.0;
            let reached = all.iter().find(|x| {
                sum += x.1;
                sum >= share * whole
            });
            reached.or(all.last()).map(|x| x.0)
        };
        Some(Spread {
            least: all.first()?.0,
            tenth: at(0.1)?,
            middle: at(0.5)?,
            largest: all.last()?.0,
        })
    }
}

/// The free cell behind the layers over the last layer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FreeStep {
    /// The middle ratio by area.
    pub middle: f64,
    /// The largest ratio.
    pub largest: f64,
    /// The face between the two cells of the largest ratio.
    pub place: Vec3,
    /// The area with a ratio above [`FREE_LIMIT`] times the middle.
    pub above: f64,
    /// The areas with a ratio above each of [`STEPS`].
    pub over: [f64; 2],
    /// The smallest and the largest coordinates of the wall faces there; `None` without one.
    pub over_box: [Option<[Vec3; 2]>; 2],
}

/// The layers over one group.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupLayers {
    /// The name of the group.
    pub name: String,
    /// Its area.
    pub area: f64,
    /// The height of all layers that was asked for, if it is known.
    pub wanted: Option<f64>,
    /// The height of all layers; 0 over a face without layers.
    pub height: Spread,
    /// The number of layers; 0 over a face without layers.
    pub layers: Spread,
    /// The area without layers.
    pub without: f64,
    /// The area with less than [`HEIGHT_LIMIT`] of the height asked.
    pub below_half: Option<f64>,
    /// The face of the wall under the lowest layers.
    pub lowest: Vec3,
    /// The free cells.
    pub free: FreeStep,
}

impl GroupLayers {
    /// What a user does not expect of these layers (ADR 1902, amendment 1).
    pub fn warnings(&self) -> Vec<String> {
        let at = |p: Vec3| format!("({:.5e}, {:.5e}, {:.5e})", p[0], p[1], p[2]);
        let share = |a: f64| 100.0 * a / self.area;
        let much = |a: &f64| *a > AREA_LIMIT * self.area;
        let mut out = Vec::new();
        if let (Some(low), Some(wanted)) = (self.below_half.filter(much), self.wanted) {
            out.push(format!(
                "'{}': over {:.1} % of the area the layers reach less than half of the height asked ({wanted:.3e}); the lowest, \
                 {:.3e}, near {}",
                self.name,
                share(low),
                self.height.least,
                at(self.lowest)
            ));
        }
        if much(&self.free.above) {
            out.push(format!(
                "'{}': a place stands out on this wall: the free cell over the last layer is up to {:.1} times as high as that \
                 layer, near {}, and {:.1} times in the middle of the wall; over {:.1} % of the area it is more than \
                 {FREE_LIMIT} times the middle",
                self.name,
                self.free.largest,
                at(self.free.place),
                self.free.middle,
                share(self.free.above)
            ));
        }
        out
    }
}

/// The face of cell `c` opposite to `f`, if `c` is a prism on the triangle `f` or a hexahedron.
fn opposite(mesh: &Mesh, c: usize, f: usize) -> Option<usize> {
    let foot = mesh.face_points(f);
    let faces = mesh.cell_faces(c);
    let sides = |g: usize| mesh.face_points(g).len();
    let layer = match foot.len() {
        // a side is split where the next column has more layers
        3 => faces.len() >= 5 && faces.iter().filter(|&&g| sides(g) == 3).count() == 2,
        4 => faces.len() == 6 && faces.iter().all(|&g| sides(g) == 4),
        _ => false,
    };
    let far = |&g: &usize| sides(g) == foot.len() && mesh.face_points(g).iter().all(|p| !foot.contains(p));
    let mut all = faces.iter().copied().filter(far);
    match (layer, all.next(), all.next()) {
        (true, Some(g), None) => Some(g),
        _ => None,
    }
}

/// The layers over the boundary face `wall` from the wall on: each cell with its face on the far side.
pub fn column(mesh: &Mesh, wall: usize) -> Vec<(usize, usize)> {
    let (mut f, mut c, mut out) = (wall, mesh.owner()[wall], Vec::new());
    while let Some(g) = opposite(mesh, c, f) {
        out.push((c, g));
        if g >= mesh.n_internal_faces() || out.len() > mesh.n_cells() {
            break;
        }
        (f, c) = (g, mesh.owner()[g] + mesh.neighbour()[g] - c);
    }
    out
}

/// Whether `c` is a tetrahedron or a pyramid on a quadrilateral.
fn free_cell(mesh: &Mesh, c: usize) -> bool {
    let faces = mesh.cell_faces(c);
    let of = |n: usize| faces.iter().filter(|&&f| mesh.face_points(f).len() == n).count();
    matches!((faces.len(), of(3), of(4)), (4, 4, 0) | (5, 4, 1))
}

/// The layers over each boundary group of `mesh` that has some with free cells behind them, in the order of the groups.
/// `wanted` has the height of all layers asked for, by the name of the group.
pub fn layers_by_group(mesh: &Mesh, wanted: &BTreeMap<String, f64>) -> Vec<GroupLayers> {
    let (areas, centres) = (mesh.face_area_vectors(), mesh.face_centres());
    let away = |f: usize, c: usize| {
        let s = areas[f];
        (dot(sub(centres[f], mesh.cell_centres()[c]), s) / norm(s)).abs()
    };
    let inner = mesh.n_internal_faces();
    let of = |(name, faces): (&String, std::ops::Range<usize>)| {
        let (mut heights, mut counts, mut ratios) = (Vec::new(), Vec::new(), Vec::new());
        let (mut area, mut without, mut lowest) = (0.0, 0.0, (f64::INFINITY, [0.0; 3]));
        for wall in faces {
            let a = norm(areas[wall]);
            area += a;
            let (mut f, mut free) = (wall, None);
            let (mut height, mut count) = (0.0, 0);
            for (c, g) in column(mesh, wall) {
                height += 2.0 * away(f, c);
                count += 1;
                if g < inner {
                    let next = mesh.owner()[g] + mesh.neighbour()[g] - c;
                    if free_cell(mesh, next) {
                        free = Some((2.0 * away(g, next) / away(g, c), g));
                    }
                }
                f = g;
            }
            if count == 0 {
                without += a;
            }
            if height < lowest.0 {
                lowest = (height, centres[wall]);
            }
            heights.push((height, a));
            counts.push((count as f64, a));
            ratios.extend(free.map(|(r, g)| (r, a, g, wall)));
        }
        let middle = Spread::of(ratios.iter().map(|r| (r.0, r.1)).collect())?.middle;
        let most = ratios.iter().copied().max_by(|a, b| a.0.total_cmp(&b.0))?;
        // an empty sum is -0.0
        let beyond = |x: f64| ratios.iter().filter(|r| r.0 > x).map(|r| r.1).sum::<f64>() + 0.0;
        let around = |x: f64| {
            let walls = ratios.iter().filter(|r| r.0 > x).map(|r| r.3);
            let points = walls.flat_map(|f| mesh.face_points(f)).map(|&p| mesh.points()[p]);
            points.fold(None, |b: Option<[Vec3; 2]>, p| {
                let [lo, hi] = b.unwrap_or([p, p]);
                Some([[0, 1, 2].map(|i| lo[i].min(p[i])), [0, 1, 2].map(|i| hi[i].max(p[i]))])
            })
        };
        let wanted = wanted.get(name).copied();
        let below = |w: f64| {
            heights
                .iter()
                .filter(|h| h.0 < HEIGHT_LIMIT * w)
                .map(|h| h.1)
                .sum::<f64>()
                + 0.0
        };
        Some(GroupLayers {
            name: name.clone(),
            area,
            wanted,
            without,
            below_half: wanted.map(below),
            lowest: lowest.1,
            free: FreeStep {
                middle,
                largest: most.0,
                place: centres[most.2],
                above: beyond(FREE_LIMIT * middle),
                over: STEPS.map(beyond),
                over_box: STEPS.map(around),
            },
            layers: Spread::of(counts)?,
            height: Spread::of(heights)?,
        })
    };
    mesh.patches()
        .iter()
        .map(|p| (&p.name, p.faces()))
        .filter_map(of)
        .collect()
}
