//! A narrow gap that one of two meshes leaves out, and the separate spaces of a mesh (F-1509, ADR 1673, amendments 5 and 6).
//!
//! The *open* mesh has cells in the gap, the *shut* one has walls across its two mouths: strips, faces of one of the two walls
//! that lie on no wall of the open mesh. What the gap holds goes to, or comes from, the cells nearest to each mouth on a way
//! through cells, so that nothing passes a thin wall.

use super::{by_a_chord, pieces, place, volume_and_centre, without, Overlap, Piece, Wall, LACK, SLACK};
use crate::mesh::{Mesh, PatchKind};
use rcfd_core::vec3::{add, dot, norm, scale, sub, Vec3};
use rcfd_core::Error;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

/// Part of the whole volume within which the volume of a gap must be the declared one, and what may lie elsewhere.
const VOLUME: f64 = 1e-6;
/// The cells next to a mouth that take or give the state hold this many times the volume of the gap at that mouth.
const NEAR: f64 = 100.0;

/// The separate spaces of a mesh: cells that hang together through inner faces.
#[derive(Debug, Clone, PartialEq)]
pub struct Spaces {
    /// Space of every cell, numbered by their first cells.
    pub of: Vec<usize>,
    /// Volume of every space.
    pub volume: Vec<f64>,
}

impl Spaces {
    /// The spaces of `mesh`.
    pub fn new(mesh: &Mesh) -> Spaces {
        let mut of = vec![usize::MAX; mesh.n_cells()];
        let mut volume = Vec::new();
        for start in 0..mesh.n_cells() {
            if of[start] != usize::MAX {
                continue;
            }
            let space = volume.len();
            of[start] = space;
            let (mut stack, mut v) = (vec![start], 0.0);
            while let Some(c) = stack.pop() {
                v += mesh.cell_volumes()[c];
                for d in mesh.cell_neighbours(c) {
                    if of[d] == usize::MAX {
                        of[d] = space;
                        stack.push(d);
                    }
                }
            }
            volume.push(v);
        }
        Spaces { of, volume }
    }

    /// Their number.
    pub fn count(&self) -> usize {
        self.volume.len()
    }
}

/// What a case says about a gap.
#[derive(Debug, Clone, PartialEq)]
pub struct GapSpec {
    /// The new mesh has the gap, the old one leaves it out.
    pub opens: bool,
    /// The two walls on its sides.
    pub walls: [String; 2],
    /// Its volume (m3).
    pub volume: f64,
    /// The gap is the only way between two spaces.
    pub separates: bool,
}

/// What a gap that is refused disagrees with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// The two walls.
    Walls,
    /// The volume.
    Volume,
    /// The number of spaces.
    Spaces,
    /// The mesh itself.
    Mesh,
}

/// The part of a gap that belongs to one of its mouths.
#[derive(Debug, Clone, PartialEq)]
pub struct GapSide {
    /// Its cells of the open mesh, each with its volume in the gap.
    pub cells: Vec<(usize, f64)>,
    /// Their volume in the gap.
    pub volume: f64,
    /// The cells of the new mesh, outside the gap, that share in what it holds.
    pub near: Vec<usize>,
    /// The space of the shut mesh at this mouth.
    pub space: usize,
}

/// A gap between two walls that one of two meshes leaves out.
#[derive(Debug, Clone, PartialEq)]
pub struct Gap {
    /// The new mesh has the gap.
    pub opens: bool,
    /// Of every cell of the open mesh, its volume in the gap.
    pub volume: Vec<f64>,
    /// The two mouths.
    pub sides: [GapSide; 2],
}

type Refused = (Fault, Error);

fn no<T>(fault: Fault, why: String) -> Result<T, Refused> {
    Err((fault, Error::Mesh(why)))
}

impl Gap {
    /// Finds the gap `spec` between the meshes `old` and `new` and sets [`Overlap::left_out`]. `allowed` is the part of the
    /// volume by which round walls may differ, and `None` when both meshes have the same points on them. What differs elsewhere
    /// than in the gap is refused as without one.
    pub fn find(
        overlap: &mut Overlap,
        old: &Mesh,
        new: &Mesh,
        spec: &GapSpec,
        allowed: Option<f64>,
    ) -> Result<Gap, Refused> {
        let (open, shut) = if spec.opens { (new, old) } else { (old, new) };
        let mesh_fault = |e: Error| (Fault::Mesh, e);
        for w in &spec.walls {
            if open.patch(w).map_or(0, |p| p.size) == 0 {
                return no(
                    Fault::Walls,
                    format!("the mesh with the gap has no face on the wall '{w}'"),
                );
            }
        }
        // the cells of the shut mesh in every cell of the open one, and what they leave of it
        let mut cover: Vec<Vec<usize>> = vec![Vec::new(); open.n_cells()];
        for (c, list) in overlap.parts.iter().enumerate() {
            for p in list {
                if spec.opens {
                    cover[c].push(p.old);
                } else {
                    cover[p.old].push(c);
                }
            }
        }
        let lack: Vec<f64> = if spec.opens {
            let filled = overlap.parts.iter().map(|l| l.iter().map(|p| p.volume).sum::<f64>());
            new.cell_volumes().iter().zip(filled).map(|(v, w)| v - w).collect()
        } else {
            let of = old.cell_volumes().iter().zip(&overlap.covered);
            of.map(|(v, w)| v - w).collect()
        };
        let (a, b) = (Wall::new(open), Wall::new(shut));
        let mut volume = vec![0.0; open.n_cells()];
        for (c, v) in volume.iter_mut().enumerate() {
            if lack[c] > LACK * open.cell_volumes()[c] {
                *v = match allowed {
                    None => lack[c],
                    Some(_) => beyond_chords(c, &cover[c], (open, &a), (shut, &b)).map_err(mesh_fault)?,
                };
            }
        }

        // the largest part that hangs together is the gap
        let inside = |v: &[f64], c: usize| v[c] > VOLUME * open.cell_volumes()[c];
        let mut part = vec![usize::MAX; open.n_cells()];
        let mut sums: Vec<f64> = Vec::new();
        for start in 0..open.n_cells() {
            if part[start] != usize::MAX || !inside(&volume, start) {
                continue;
            }
            part[start] = sums.len();
            let (mut stack, mut sum) = (vec![start], 0.0);
            while let Some(c) = stack.pop() {
                sum += volume[c];
                for d in open.cell_neighbours(c) {
                    if part[d] == usize::MAX && inside(&volume, d) {
                        part[d] = sums.len();
                        stack.push(d);
                    }
                }
            }
            sums.push(sum);
        }
        let Some(gap) = (0..sums.len()).max_by(|&i, &j| sums[i].total_cmp(&sums[j]).then(j.cmp(&i))) else {
            let why = "the two meshes fill the same space: no gap is left out".to_string();
            return no(Fault::Volume, why + &thin(allowed, &a, &b));
        };
        let whole = open.total_volume();
        let others: f64 = sums.iter().enumerate().filter(|(i, _)| *i != gap).map(|(_, s)| s).sum();
        if others > VOLUME * whole {
            return no(
                Fault::Mesh,
                format!(
                    "the meshes differ in {} places that do not hang together: one of {:.6e} m3 and {others:.6e} m3 elsewhere; a \
                     change shuts or opens one gap",
                    sums.len(),
                    sums[gap]
                ),
            );
        }
        for (v, p) in volume.iter_mut().zip(&part) {
            if *p != gap {
                *v = 0.0;
            }
        }
        if (sums[gap] - spec.volume).abs() > VOLUME * whole {
            return no(
                Fault::Volume,
                format!(
                    "the gap that the meshes leave between them has {:.6e} m3, the case says {:.6e} m3, and {:.1e} m3 may differ{}",
                    sums[gap],
                    spec.volume,
                    VOLUME * whole,
                    thin(allowed, &a, &b)
                ),
            );
        }
        for w in &spec.walls {
            let touches = |p: &crate::mesh::Patch| p.faces().any(|f| volume[open.owner()[f]] > 0.0);
            if !open.patch(w).is_some_and(touches) {
                return no(
                    Fault::Walls,
                    format!("the gap between the meshes does not touch the wall '{w}'"),
                );
            }
        }
        // what is left must be what a change without a gap may leave
        let (missing, extra) = (overlap.missing, overlap.extra);
        let rest = |d: f64, is_gap: bool| if is_gap { d - sums[gap] } else { d };
        let worst = rest(missing, !spec.opens).max(rest(extra, spec.opens));
        if worst > allowed.unwrap_or(VOLUME) * whole {
            return no(
                Fault::Mesh,
                format!("beside the gap the two meshes differ by {worst:.6e} m3 of {whole:.6e} m3"),
            );
        }
        if allowed.is_some() {
            let names = ["of the old mesh is not covered", "of the new mesh was not there before"];
            let (open_is, shut_is) = if spec.opens {
                (names[1], names[0])
            } else {
                (names[0], names[1])
            };
            for c in (0..open.n_cells()).filter(|&c| volume[c] == 0.0) {
                place(c, lack[c], &cover[c], (open, &a), (shut, &b), open_is).map_err(mesh_fault)?;
            }
            let mut back: Vec<Vec<usize>> = vec![Vec::new(); shut.n_cells()];
            let mut filled = vec![0.0; shut.n_cells()];
            for (c, list) in overlap.parts.iter().enumerate() {
                for p in list {
                    let (s, o) = if spec.opens { (p.old, c) } else { (c, p.old) };
                    back[s].push(o);
                    filled[s] += p.volume;
                }
            }
            for s in 0..shut.n_cells() {
                let lack = shut.cell_volumes()[s] - filled[s];
                place(s, lack, &back[s], (shut, &b), (open, &a), shut_is).map_err(mesh_fault)?;
            }
        }

        let mouths = mouths(shut, spec, (open, &a), &b, allowed.is_some())?;
        let of_shut = Spaces::new(shut);
        let of_open = Spaces::new(open).count();
        let space = [0, 1].map(|m| of_shut.of[shut.owner()[mouths[m][0]]]);
        let more = of_shut.count() as i64 - of_open as i64;
        if more != i64::from(spec.separates) || (spec.separates && space[0] == space[1]) {
            let why = if spec.separates {
                "with separates = true the gap is the only way between two spaces: there is another way round it, or the mesh \
                 differs in more than the gap"
            } else {
                "with separates = false a way round the gap leaves the number of spaces as it is"
            };
            return no(
                Fault::Spaces,
                format!(
                    "{why}. The mesh with the gap has {of_open} spaces, the one without it {}",
                    of_shut.count()
                ),
            );
        }

        // the cells of the gap go to the nearest mouth, the cells next to a mouth share in what it holds
        let mut from = Vec::new();
        for m in &mouths {
            let seeds = seeds(shut, m, open, &volume).map_err(mesh_fault)?;
            from.push(nearest_cells(open, &seeds, |c| volume[c] > 0.0, |_| true));
        }
        let mut far = [vec![f64::INFINITY; open.n_cells()], vec![f64::INFINITY; open.n_cells()]];
        for (far, from) in far.iter_mut().zip(&from) {
            from.iter().for_each(|&(c, d)| far[c] = d);
        }
        let mut sides = Vec::new();
        for m in 0..2 {
            let mine = |c: usize| volume[c] > 0.0 && (far[m][c] < far[1 - m][c] || (m == 0 && far[0][c] == far[1][c]));
            let cells: Vec<(usize, f64)> = (0..open.n_cells())
                .filter(|&c| mine(c))
                .map(|c| (c, volume[c]))
                .collect();
            let held: f64 = cells.iter().map(|c| c.1).sum();
            let room = of_shut.volume[space[m]];
            if held * NEAR > room {
                return no(
                    Fault::Volume,
                    format!(
                        "the space at one mouth has {room:.3e} m3 and the gap gives it {held:.3e} m3, more than 1 percent: shut the \
                         gap when it is narrower, or open it earlier"
                    ),
                );
            }
            let mut sum = 0.0;
            let mut near = Vec::new();
            if held > 0.0 {
                // every cell counts until enough is there
                let mut take = |c: usize, v: f64| {
                    if v > 0.0 {
                        near.push(c);
                        sum += v;
                    }
                    sum < NEAR * held
                };
                if spec.opens {
                    let start: Vec<(usize, f64)> = from[m].iter().filter(|(c, _)| mine(*c)).copied().collect();
                    let own = |c: usize| volume[c] == 0.0 || mine(c);
                    let free = |c: usize| if volume[c] > 0.0 { 0.0 } else { open.cell_volumes()[c] };
                    nearest_cells(open, &start, own, |c| take(c, free(c)));
                } else {
                    let start = mouths[m].iter().map(|&f| {
                        let c = shut.owner()[f];
                        (c, norm(sub(shut.cell_centres()[c], shut.face_centres()[f])))
                    });
                    let start: Vec<(usize, f64)> = start.collect();
                    nearest_cells(shut, &start, |_| true, |c| take(c, shut.cell_volumes()[c]));
                }
            }
            sides.push(GapSide {
                cells,
                volume: held,
                near,
                space: space[m],
            });
        }
        let second = sides.pop();
        let (Some(first), Some(second)) = (sides.pop(), second) else {
            return no(Fault::Walls, "the gap has no two mouths".into());
        };
        if !spec.opens {
            overlap.left_out = volume.clone();
        }
        Ok(Gap {
            opens: spec.opens,
            volume,
            sides: [first, second],
        })
    }
}

/// What to add when a gap may be hidden by the difference that round walls are allowed.
fn thin(allowed: Option<f64>, a: &Wall, b: &Wall) -> String {
    match allowed {
        Some(_) => format!(
            ". The faces of the round walls explain differences up to {:.3e} m thick, and a gap as thin as that cannot be told \
             from them: shut it earlier",
            a.deepest + b.deepest
        ),
        None => String::new(),
    }
}

/// The volume of cell `c` of `mesh` that the cells `cover` of `other` leave and the chords of a round wall do not explain.
fn beyond_chords(
    c: usize,
    cover: &[usize],
    (mesh, wall): (&Mesh, &Wall),
    (other, other_wall): (&Mesh, &Wall),
) -> rcfd_core::Result<f64> {
    let volume = mesh.cell_volumes()[c];
    let (mut own, mut taken) = (Vec::new(), Vec::new());
    pieces(mesh, c, &mut own)?;
    for &q in cover {
        pieces(other, q, &mut taken)?;
    }
    let slack = SLACK * volume.cbrt();
    let reach = wall.deepest + other_wall.deepest + slack;
    let mut sum = 0.0;
    for part in own.iter().flat_map(|p| without(p, &taken, 1e-3 * LACK * volume)) {
        let (v, centre) = volume_and_centre(&part);
        let chord = |&x: &Vec3| by_a_chord(x, reach, slack, (mesh, wall), (other, other_wall));
        if !part.iter().flatten().chain([&centre]).all(chord) {
            sum += v;
        }
    }
    Ok(sum)
}

/// The two mouths: the strips of the shut mesh, those that share a point together.
fn mouths(
    shut: &Mesh,
    spec: &GapSpec,
    (open, wall): (&Mesh, &Wall),
    shut_wall: &Wall,
    round: bool,
) -> Result<[Vec<usize>; 2], Refused> {
    let depth: HashMap<usize, f64> = shut_wall
        .faces
        .iter()
        .copied()
        .zip(shut_wall.bound.iter().copied())
        .collect();
    let on_a_wall = |f: usize| {
        let slack = 1e3 * SLACK * shut.face_area(f).sqrt();
        let own = if round {
            depth.get(&f).copied().unwrap_or(0.0)
        } else {
            0.0
        };
        let reach = own + slack + if round { wall.deepest } else { 0.0 };
        let near = wall.near(open, shut.face_centres()[f], reach);
        near.iter()
            .any(|(d, h)| *d <= own + slack + if round { *h } else { 0.0 })
    };
    let strips: Vec<usize> = (spec.walls.iter())
        .filter_map(|w| shut.patch(w))
        .filter(|p| p.kind != PatchKind::Empty)
        .flat_map(|p| p.faces())
        .filter(|&f| !on_a_wall(f))
        .collect();
    let mut at: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, &f) in strips.iter().enumerate() {
        for &q in shut.face_points(f) {
            at.entry(q).or_default().push(i);
        }
    }
    let mut seen = vec![false; strips.len()];
    let mut found: Vec<Vec<usize>> = Vec::new();
    for start in 0..strips.len() {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let (mut stack, mut of) = (vec![start], Vec::new());
        while let Some(i) = stack.pop() {
            of.push(strips[i]);
            for &j in shut.face_points(strips[i]).iter().flat_map(|q| &at[q]) {
                if !seen[j] {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        of.sort_unstable();
        found.push(of);
    }
    let n = found.len();
    <[Vec<usize>; 2]>::try_from(found).or_else(|_| {
        no(
            Fault::Walls,
            format!(
                "a gap has two mouths, each closed by strips of '{}' or '{}' in the mesh without it, and {n} are found there",
                spec.walls[0], spec.walls[1]
            ),
        )
    })
}

/// The cells of the gap behind the strips `mouth`, each with its distance from its strip.
fn seeds(shut: &Mesh, mouth: &[usize], open: &Mesh, gap: &[f64]) -> rcfd_core::Result<Vec<(usize, f64)>> {
    let mut all: Vec<Piece> = Vec::new();
    for c in (0..open.n_cells()).filter(|&c| gap[c] > 0.0) {
        pieces(open, c, &mut all)?;
    }
    let mut out = Vec::new();
    for &f in mouth {
        let (x, s) = (shut.face_centres()[f], shut.face_area_vectors()[f]);
        // a little way out of the shut mesh, into the gap
        let size = norm(s).sqrt();
        let y = add(x, scale(s, 1e-3 * size / norm(s).max(1e-300)));
        let holds = |p: &&Piece| p.planes.iter().all(|(n, d)| dot(*n, y) - d <= 1e-9 * size);
        let far = |c: usize| norm(sub(open.cell_centres()[c], x));
        let nearest = || {
            let cells = all.iter().map(|p| p.cell);
            cells.min_by(|&i, &j| far(i).total_cmp(&far(j)).then(i.cmp(&j)))
        };
        if let Some(c) = all.iter().find(holds).map(|p| p.cell).or_else(nearest) {
            out.push((c, far(c)));
        }
    }
    Ok(out)
}

/// Cells of `mesh` by their distance from `seeds` (cell and distance) on a way through the centres of cells and inner faces,
/// the nearest first; ties by number. The way stays in the cells `inside`, and ends with the first cell for which `more` is
/// false.
pub fn nearest_cells(
    mesh: &Mesh,
    seeds: &[(usize, f64)],
    inside: impl Fn(usize) -> bool,
    mut more: impl FnMut(usize) -> bool,
) -> Vec<(usize, f64)> {
    let mut best: HashMap<usize, f64> = HashMap::new();
    let mut done: HashSet<usize> = HashSet::new();
    // the bits of numbers that are not negative rise with them
    let mut heap: BinaryHeap<Reverse<(u64, usize)>> = BinaryHeap::new();
    for &(c, d) in seeds {
        if inside(c) && best.get(&c).map_or(true, |b| d < *b) {
            best.insert(c, d);
            heap.push(Reverse((d.to_bits(), c)));
        }
    }
    let mut out = Vec::new();
    while let Some(Reverse((bits, c))) = heap.pop() {
        if !done.insert(c) {
            continue;
        }
        let d = f64::from_bits(bits);
        out.push((c, d));
        if !more(c) {
            break;
        }
        for &f in mesh.cell_faces(c).iter().filter(|&&f| f < mesh.n_internal_faces()) {
            let next = mesh.owner()[f] + mesh.neighbour()[f] - c;
            if done.contains(&next) || !inside(next) {
                continue;
            }
            let x = mesh.face_centres()[f];
            let far = |c: usize| norm(sub(mesh.cell_centres()[c], x));
            let e = d + far(c) + far(next);
            if best.get(&next).map_or(true, |b| e < *b) {
                best.insert(next, e);
                heap.push(Reverse((e.to_bits(), next)));
            }
        }
    }
    out
}
