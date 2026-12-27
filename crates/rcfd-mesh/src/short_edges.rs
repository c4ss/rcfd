//! Single short edges in a finished mesh (F-1606, ADR 1691): the measure that tells one ([`ShortEdge`], used by
//! [`crate::quality::check_mesh`]) and the repair that makes its two points one ([`close_edges`]).
//!
//! An edge is short when it is below [`SHORT`] of the shortest *other* edge of all cells that touch one of its ends (D1).
//! The neighbourhood, and not the cell, is asked because the short edges of a wall layer stand side by side.

use crate::mesh::{Mesh, MeshTopology, PatchKind, Zone};
use rcfd_core::cancel;
use rcfd_core::vec3::{self, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// An edge below this part of the next shortest around it is short (ADR 1691 D1).
pub const SHORT: f64 = 0.1;
/// Most points of a heap of short edges that counts as one fault (D1).
const HEAP: usize = 4;
/// Angle between two boundary faces above which their edge is a line of the shape, degrees (D4).
const LINE_ANGLE: f64 = 40.0;
/// Most places that [`ClosedEdges`] lists (D7).
const PLACES: usize = 10;

/// The shortest single short edge at the bad cells of a mesh (ADR 1691 D2), in the unit of the mesh.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShortEdge {
    /// Its length.
    pub length: f64,
    /// Its length over that of the shortest other edge around it.
    pub ratio: f64,
    /// Its middle.
    pub centre: Vec3,
    /// Its two points.
    pub points: [usize; 2],
    /// The patches that one of the points lies on, in mesh order.
    pub patches: Vec<String>,
    /// Both points lie on the boundary.
    pub on_boundary: bool,
    /// Other places with a short edge at the bad cells.
    pub others: usize,
    /// The measure whose bad cells hold it: `non_orthogonality`, `skewness`, `aspect_ratio` or `volume_ratio`.
    pub measure: String,
}

impl ShortEdge {
    /// The sentence that a message of the mesh check gets.
    pub fn text(&self) -> String {
        let c = self.centre;
        let mut s = format!(
            "an edge of {:.3e} ({:.4} of the next shortest around it) hangs on it at ({:.6e}, {:.6e}, {:.6e})",
            self.length, self.ratio, c[0], c[1], c[2]
        );
        let names: Vec<String> = self.patches.iter().map(|p| format!("'{p}'")).collect();
        match names.len() {
            0 => {}
            1 => s.push_str(&format!(", on patch {}", names[0])),
            _ => s.push_str(&format!(", on patches {}", names.join(" and "))),
        }
        if self.others > 0 {
            s.push_str(&format!(", and {} more such places", self.others));
        }
        if self.on_boundary {
            s.push_str(
                "; both ends lie on the boundary: where two seams or corners of the shape nearly meet, finer cells do \
                 not help: move the shape a little, or import with close_edges_below",
            );
        }
        s
    }
}

/// What [`close_edges`] did, in metres (ADR 1691 D7).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClosedEdges {
    /// The length given.
    pub below: f64,
    /// Edges closed.
    pub edges: usize,
    /// Cells that went.
    pub cells_removed: usize,
    /// Largest way of a point from its place in the file.
    pub largest_movement: f64,
    /// Volume before and after.
    pub volume: [f64; 2],
    /// Area of the boundary before and after.
    pub area: [f64; 2],
    /// The points that stayed, at most ten.
    pub places: Vec<Vec3>,
}

/// The cells of every point.
pub(crate) struct PointCells {
    start: Vec<usize>,
    cells: Vec<usize>,
}

impl PointCells {
    pub(crate) fn new(mesh: &Mesh) -> PointCells {
        let np = mesh.n_points();
        let each = |visit: &mut dyn FnMut(usize, usize)| {
            let mut last = vec![usize::MAX; np];
            for c in 0..mesh.n_cells() {
                cancel::step(c);
                for &f in mesh.cell_faces(c) {
                    for &p in mesh.face_points(f) {
                        if last[p] != c {
                            last[p] = c;
                            visit(p, c);
                        }
                    }
                }
            }
        };
        let mut start = vec![0; np + 1];
        each(&mut |p, _| start[p + 1] += 1);
        for p in 0..np {
            start[p + 1] += start[p];
        }
        let mut at = start.clone();
        let mut cells = vec![0; start[np]];
        each(&mut |p, c| {
            cells[at[p]] = c;
            at[p] += 1;
        });
        PointCells { start, cells }
    }

    fn of(&self, p: usize) -> &[usize] {
        &self.cells[self.start[p]..self.start[p + 1]]
    }
}

fn length(mesh: &Mesh, [a, b]: [usize; 2]) -> f64 {
    vec3::norm(vec3::sub(mesh.points()[a], mesh.points()[b]))
}

/// The edges of a face, lower point first.
fn face_edges(mesh: &Mesh, f: usize) -> impl Iterator<Item = [usize; 2]> + '_ {
    let ids = mesh.face_points(f);
    (0..ids.len()).map(move |i| {
        let (a, b) = (ids[i], ids[(i + 1) % ids.len()]);
        [a.min(b), a.max(b)]
    })
}

fn cell_edges(mesh: &Mesh, c: usize) -> impl Iterator<Item = [usize; 2]> + '_ {
    mesh.cell_faces(c).iter().flat_map(move |&f| face_edges(mesh, f))
}

/// The ratio of D1 of edge `e` and the points of its heap; `None` where more than [`HEAP`] points hang together.
fn measure(mesh: &Mesh, around: &PointCells, e: [usize; 2]) -> Option<(f64, Vec<usize>)> {
    let l = length(mesh, e);
    let mut heap = e.to_vec();
    let mut i = 0;
    while i < heap.len() {
        let p = heap[i];
        for &c in around.of(p) {
            for [a, b] in cell_edges(mesh, c).filter(|x| x.contains(&p)) {
                let q = if a == p { b } else { a };
                if !heap.contains(&q) && length(mesh, [a, b]) <= 2.0 * l {
                    heap.push(q);
                    if heap.len() > HEAP {
                        return None;
                    }
                }
            }
        }
        i += 1;
    }
    let mut other = f64::INFINITY;
    for &c in around.of(e[0]).iter().chain(around.of(e[1])) {
        for x in cell_edges(mesh, c) {
            let k = length(mesh, x);
            if k < other && !(k <= 2.0 * l && heap.contains(&x[0]) && heap.contains(&x[1])) {
                other = k;
            }
        }
    }
    (other > 0.0 && other.is_finite()).then(|| (l / other, heap))
}

/// The boundary faces that hold `p`, with their patch.
fn boundary_at(mesh: &Mesh, around: &PointCells, p: usize) -> Vec<(usize, usize)> {
    let ni = mesh.n_internal_faces();
    let mut out = BTreeSet::new();
    for &c in around.of(p) {
        for &f in mesh.cell_faces(c) {
            if f >= ni && mesh.face_points(f).contains(&p) {
                let patch = mesh.patches().iter().position(|q| q.faces().contains(&f));
                out.insert((f, patch.unwrap_or(usize::MAX)));
            }
        }
    }
    out.into_iter().collect()
}

/// The shortest short edge of `cells`, the bad cells of `measured` (D2).
pub(crate) fn hanging(
    mesh: &Mesh,
    around: &PointCells,
    cells: impl Iterator<Item = usize>,
    measured: &str,
) -> Option<ShortEdge> {
    let mut tried = BTreeSet::new();
    let mut found: Vec<(f64, [usize; 2], f64, Vec<usize>)> = Vec::new();
    for (i, c) in cells.enumerate() {
        cancel::step(i);
        let longest = cell_edges(mesh, c).map(|e| length(mesh, e)).fold(0.0, f64::max);
        for e in cell_edges(mesh, c) {
            let l = length(mesh, e);
            // an edge of this size in the same cell is another one, unless the whole cell is one heap
            if (l < SHORT * longest || longest <= 2.0 * l) && tried.insert(e) {
                if let Some((r, heap)) = measure(mesh, around, e).filter(|m| m.0 < SHORT) {
                    found.push((l, e, r, heap));
                }
            }
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut heaps: BTreeSet<usize> = BTreeSet::new();
    let mut places = 0;
    for (.., heap) in &found {
        if !heap.iter().any(|p| heaps.contains(p)) {
            places += 1;
        }
        heaps.extend(heap);
    }
    let &(length, points, ratio, _) = found.first()?;
    let ends = points.map(|p| boundary_at(mesh, around, p));
    let patches: BTreeSet<usize> = ends.iter().flatten().map(|x| x.1).collect();
    let [a, b] = points.map(|p| mesh.points()[p]);
    Some(ShortEdge {
        length,
        ratio,
        centre: vec3::scale(vec3::add(a, b), 0.5),
        points,
        patches: patches
            .iter()
            .filter_map(|&p| mesh.patches().get(p).map(|p| p.name.clone()))
            .collect(),
        on_boundary: ends.iter().all(|e| !e.is_empty()),
        others: places - 1,
        measure: measured.to_string(),
    })
}

/// Lengths and places of a message, in metres.
struct Said {
    unit: f64,
}

impl Said {
    fn len(&self, l: f64) -> String {
        format!("{:.3e} m", l * self.unit)
    }
    fn at(&self, mesh: &Mesh, [a, b]: [usize; 2]) -> String {
        let c = vec3::scale(vec3::add(mesh.points()[a], mesh.points()[b]), 0.5 * self.unit);
        format!("({:.6e}, {:.6e}, {:.6e})", c[0], c[1], c[2])
    }
    fn edge(&self, mesh: &Mesh, e: [usize; 2]) -> String {
        format!("the edge of {} at {}", self.len(length(mesh, e)), self.at(mesh, e))
    }
}

/// Make the two points of every single short edge below `below` metres one point (ADR 1691 D3 to D6). `unit` is the
/// length of one unit of the coordinates in metres; the mesh made keeps the unit of `mesh`.
///
/// The error names the edge, its place, the reason, the length that would have been needed, and what to do instead.
pub fn close_edges(mesh: &Mesh, below: f64, unit: f64) -> Result<(Mesh, ClosedEdges), String> {
    if !(below.is_finite() && below > 0.0 && unit.is_finite() && unit > 0.0) {
        return Err(format!("the length must be above 0, not {below}"));
    }
    let said = Said { unit };
    let limit = below / unit;
    let mut m = mesh.clone();
    // the first places of the points that were joined into a point, and where each joined point went
    let mut came: HashMap<usize, Vec<Vec3>> = HashMap::new();
    let mut went: BTreeMap<usize, usize> = BTreeMap::new();
    let mut moved = 0.0f64;
    let mut places = Vec::new();
    // ponytail: every step measures the whole mesh again; make it local if someone closes hundreds of edges
    loop {
        cancel::point();
        let mut shortest: Option<(f64, [usize; 2])> = None;
        let mut small: Vec<(f64, [usize; 2])> = Vec::new();
        for f in 0..m.n_faces() {
            cancel::step(f);
            for e in face_edges(&m, f) {
                let l = length(&m, e);
                if shortest.map_or(true, |s| l < s.0) {
                    shortest = Some((l, e));
                }
                if l < limit {
                    small.push((l, e));
                }
            }
        }
        if small.is_empty() {
            if !went.is_empty() {
                break;
            }
            let of = shortest.map_or(String::new(), |(_, e)| {
                format!(
                    ": the shortest is {}; only a larger length can close it, and only if it is short against the edges \
                     around it",
                    said.edge(&m, e)
                )
            });
            return Err(format!("no edge is shorter than {below:.3e} m{of}"));
        }
        small.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        small.dedup();
        let around = PointCells::new(&m);
        let short = small.iter().map(|&(_, e)| e);
        let Some(e) = short
            .clone()
            .find(|&e| measure(&m, &around, e).is_some_and(|r| r.0 < SHORT))
        else {
            let (l, e) = small[0];
            return Err(format!(
                "{} is shorter than {below:.3e} m, but edges of its size stand around it: a wall layer or a fine place, \
                 not a single short edge; give a length of at most {}",
                said.edge(&m, e),
                said.len(l)
            ));
        };
        let (next, keep, go) = step(&m, &around, e, limit, &said, &came)?;
        let stays = m.points()[keep];
        let mut from = came.remove(&go).unwrap_or_default();
        from.push(m.points()[go]);
        for p in &from {
            moved = moved.max(vec3::norm(vec3::sub(*p, stays)));
        }
        came.entry(keep).or_default().extend(from);
        went.insert(go, keep);
        places.push(vec3::scale(stays, unit));
        m = next;
    }
    let after = without_points(&m, mesh, &went)?;
    let area = |m: &Mesh| {
        (m.n_internal_faces()..m.n_faces())
            .map(|f| vec3::norm(m.face_area_vectors()[f]))
            .sum::<f64>()
            * unit
            * unit
    };
    let cube = unit * unit * unit;
    let report = ClosedEdges {
        below,
        edges: went.len(),
        cells_removed: mesh.n_cells() - after.n_cells(),
        largest_movement: moved * unit,
        volume: [mesh.total_volume() * cube, after.total_volume() * cube],
        area: [area(mesh), area(&after)],
        places: places.into_iter().take(PLACES).collect(),
    };
    Ok((after, report))
}

/// The mesh `m` without the points that `went` into others, with the node sets of `from`.
fn without_points(m: &Mesh, from: &Mesh, went: &BTreeMap<usize, usize>) -> Result<Mesh, String> {
    let stays = |mut p: usize| {
        while let Some(&q) = went.get(&p) {
            p = q;
        }
        p - went.range(..p).count()
    };
    let mut t = m.topology().clone();
    let mut p = 0;
    t.points.retain(|_| {
        p += 1;
        !went.contains_key(&(p - 1))
    });
    for x in &mut t.face_points {
        *x = stays(*x);
    }
    let mut out = Mesh::from_topology(t).map_err(|e| e.to_string())?;
    for z in from.node_sets() {
        out.add_node_set(&z.name, z.ids.iter().map(|&p| stays(p)).collect())
            .map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// The boundary faces at each edge of `p`, by the other end of the edge.
type Fan = BTreeMap<usize, Vec<(usize, usize)>>;

fn fan(mesh: &Mesh, around: &PointCells, p: usize) -> Fan {
    let mut out = Fan::new();
    for (f, patch) in boundary_at(mesh, around, p) {
        for [a, b] in face_edges(mesh, f).filter(|e| e.contains(&p)) {
            out.entry(if a == p { b } else { a }).or_default().push((f, patch));
        }
    }
    out
}

/// Whether an edge with these boundary faces is a line of the shape (D4).
fn is_line(mesh: &Mesh, faces: &[(usize, usize)]) -> bool {
    let &[(f, p), (g, q)] = faces else { return true };
    let [a, b] = [f, g].map(|x| vec3::unit(mesh.face_area_vectors()[x]));
    p != q || vec3::norm(vec3::cross(a, b)).atan2(vec3::dot(a, b)).to_degrees() > LINE_ANGLE
}

/// The rank of a point (D4): inside 0, on the boundary 1, on a line 2, a corner 3.
fn rank(mesh: &Mesh, fan: &Fan) -> u8 {
    match fan.values().filter(|f| is_line(mesh, f)).count() {
        _ if fan.is_empty() => 0,
        0 => 1,
        2 => 2,
        _ => 3,
    }
}

/// Close one edge: the new mesh, whose points keep their numbers, the point that stays and the one that goes.
fn step(
    m: &Mesh,
    around: &PointCells,
    e: [usize; 2],
    limit: f64,
    said: &Said,
    came: &HashMap<usize, Vec<Vec3>>,
) -> Result<(Mesh, usize, usize), String> {
    let refuse = |why: String| Err(format!("{} cannot be closed: {why}", said.edge(m, e)));
    let fans = e.map(|p| fan(m, around, p));
    for (_, patch) in fans.iter().flat_map(|f| f.values().flatten()) {
        let Some(p) = m.patches().get(*patch) else { continue };
        if p.kind == PatchKind::Cyclic || p.periodic_with.is_some() {
            return refuse(format!(
                "it touches the periodic patch '{}', whose partner would no longer match; move the shape a little",
                p.name
            ));
        }
    }
    let ranks = [rank(m, &fans[0]), rank(m, &fans[1])];
    if ranks[0] > 0 && ranks[1] > 0 {
        let Some(faces) = fans[0].get(&e[1]) else {
            return refuse(
                "both ends lie on the boundary and the edge crosses the shape between them, so two walls would touch in \
                 one point and the mesh would not be whole; move the shape a little, so that the gap is wider or gone"
                    .into(),
            );
        };
        if ranks[0] > 1 && ranks[1] > 1 && !is_line(m, faces) {
            return refuse(
                "its ends lie on two different lines or corners of the shape, one of which would be torn; move the \
                 shape a little, so that the two meet or stand further apart"
                    .into(),
            );
        }
    }
    let [a, b] = e;
    let ways: &[(usize, usize)] = match ranks[0].cmp(&ranks[1]) {
        std::cmp::Ordering::Greater => &[(a, b)],
        std::cmp::Ordering::Less => &[(b, a)],
        std::cmp::Ordering::Equal => &[(a, b), (b, a)],
    };
    let mut first = None;
    for &(keep, go) in ways {
        let to = m.points()[keep];
        let far = came
            .get(&go)
            .into_iter()
            .flatten()
            .map(|p| vec3::norm(vec3::sub(*p, to)))
            .fold(0.0, f64::max);
        let tried = if far > limit {
            Err(format!(
                "a point that was joined before would move {} from its place; give a length of at least that, or move \
                 the shape a little",
                said.len(far)
            ))
        } else {
            join(m, around, keep, go)
        };
        match tried {
            Ok(next) => return Ok((next, keep, go)),
            Err(why) => {
                first.get_or_insert(why);
            }
        }
    }
    refuse(first.unwrap_or_default())
}

/// Area vector of a face loop.
fn area_vector(points: &[Vec3], ids: &[usize]) -> Vec3 {
    let o = points[ids[0]];
    let mut s = vec3::ZERO;
    for w in ids[1..].windows(2) {
        s = vec3::add(s, vec3::cross(vec3::sub(points[w[0]], o), vec3::sub(points[w[1]], o)));
    }
    vec3::scale(s, 0.5)
}

/// Put `keep` for `go` in every face and take out what has no extent any more (D5).
fn join(m: &Mesh, around: &PointCells, keep: usize, go: usize) -> Result<Mesh, String> {
    const MOVE: &str = "; move the shape a little";
    let whole = |why: &str| format!("the mesh would not be whole: {why}{MOVE}");
    let fold = |why: &str| format!("a cell would fold: {why}{MOVE}");
    let t = m.topology();
    let ni = m.n_internal_faces();
    // the faces that hold `go`: their new loop, or `None` for a face that goes
    let mut loops: BTreeMap<usize, Option<Vec<usize>>> = BTreeMap::new();
    for &c in around.of(go) {
        for &f in m.cell_faces(c) {
            let old = m.face_points(f);
            if !old.contains(&go) || loops.contains_key(&f) {
                continue;
            }
            let mut new: Vec<usize> = old.iter().map(|&p| if p == go { keep } else { p }).collect();
            new.dedup();
            if new.len() > 1 && new.first() == new.last() {
                new.pop();
            }
            if new.len() < 3 {
                loops.insert(f, None);
                continue;
            }
            if new.iter().filter(|&&p| p == keep).count() > 1 {
                return Err(whole("a face would touch itself"));
            }
            if vec3::dot(area_vector(&t.points, old), area_vector(&t.points, &new)) <= 0.0 {
                return Err(fold("a face would turn by 90 degrees or more"));
            }
            loops.insert(f, Some(new));
        }
    }
    let loop_of = |f: usize| match loops.get(&f) {
        Some(l) => l.as_deref(),
        None => Some(m.face_points(f)),
    };
    let sorted = |f: usize| {
        let mut ids = loop_of(f).unwrap_or_default().to_vec();
        ids.sort_unstable();
        ids
    };
    // cells of which two faces with the same points are left; the two become one
    let mut owner = t.owner.clone();
    let mut neighbour = t.neighbour.clone();
    let mut turned = BTreeSet::new();
    let mut into: BTreeMap<usize, usize> = BTreeMap::new();
    let mut used = BTreeSet::new();
    let mut gone = BTreeSet::new();
    for &c in around.of(go).iter().filter(|c| around.of(keep).contains(c)) {
        let left: Vec<usize> = m
            .cell_faces(c)
            .iter()
            .copied()
            .filter(|&f| loop_of(f).is_some())
            .collect();
        let &[f, g] = left.as_slice() else { continue };
        if sorted(f) != sorted(g) {
            continue; // refused below: a cell of two faces
        }
        if !used.insert(f) || !used.insert(g) {
            return Err(whole("two cells side by side would both go"));
        }
        gone.insert(c);
        let beyond = |f: usize| if t.owner[f] == c { t.neighbour[f] } else { t.owner[f] };
        // the faces of a cell are not in the order of their numbers
        let (f, g) = (f.min(g), f.max(g));
        if f >= ni {
            return Err(format!(
                "a patch would change: cell {c}, which would go, has two faces on the boundary{MOVE}"
            ));
        }
        if g >= ni {
            // the face on the boundary stays there
            owner[g] = beyond(f);
            into.insert(f, g);
        } else {
            let (from, to) = if t.owner[f] == c {
                (beyond(g), beyond(f))
            } else {
                (beyond(f), beyond(g))
            };
            if from == to {
                return Err(whole("two cells would share two faces"));
            }
            owner[f] = from.min(to);
            neighbour[f] = from.max(to);
            if from > to {
                turned.insert(f);
            }
            into.insert(g, f);
        }
    }
    let cell = |c: usize| c - gone.range(..c).count();
    let stays = |f: &usize| !into.contains_key(f) && loop_of(*f).is_some();
    let mut order: Vec<usize> = (0..ni).filter(stays).collect();
    order.sort_by_key(|&f| (owner[f], neighbour[f]));
    if order
        .windows(2)
        .any(|w| (owner[w[0]], neighbour[w[0]]) == (owner[w[1]], neighbour[w[1]]))
    {
        return Err(whole("two cells would share two faces"));
    }
    let mut out = MeshTopology {
        points: t.points.clone(),
        face_offsets: vec![0],
        face_points: Vec::with_capacity(t.face_points.len()),
        neighbour: order.iter().map(|&f| cell(neighbour[f])).collect(),
        owner: Vec::with_capacity(t.owner.len()),
        patches: t.patches.clone(),
        cell_zones: Vec::new(),
        face_zones: Vec::new(),
    };
    for (new, old) in out.patches.iter_mut().zip(&t.patches) {
        new.start = order.len();
        order.extend(old.faces().filter(stays));
        new.size = order.len() - new.start;
        if new.size == 0 && old.size > 0 {
            return Err(format!(
                "a patch would change: '{}' would have no face left{MOVE}",
                old.name
            ));
        }
    }
    let mut number = vec![usize::MAX; t.owner.len()];
    let mut same = BTreeSet::new();
    let mut at_edge: BTreeMap<usize, usize> = BTreeMap::new();
    for (i, &f) in order.iter().enumerate() {
        number[f] = i;
        out.owner.push(cell(owner[f]));
        let ids = loop_of(f).unwrap_or_default();
        if turned.contains(&f) {
            out.face_points.push(ids[0]);
            out.face_points.extend(ids[1..].iter().rev());
        } else {
            out.face_points.extend_from_slice(ids);
        }
        out.face_offsets.push(out.face_points.len());
        if let Some(k) = ids.iter().position(|&p| p == keep) {
            if !same.insert(sorted(f)) {
                return Err(whole("two faces would have the same points"));
            }
            if f >= ni {
                for p in [ids[(k + 1) % ids.len()], ids[(k + ids.len() - 1) % ids.len()]] {
                    *at_edge.entry(p).or_default() += 1;
                }
            }
        }
    }
    if at_edge.values().any(|&n| n != 2) {
        return Err(whole("the boundary would touch itself along an edge"));
    }
    let ids_of = |z: &Zone, ids: Vec<usize>| Zone {
        name: z.name.clone(),
        ids,
    };
    for z in &t.cell_zones {
        let ids = z.ids.iter().filter(|c| !gone.contains(c)).map(|&c| cell(c));
        out.cell_zones.push(ids_of(z, ids.collect()));
    }
    for z in &t.face_zones {
        let ids: BTreeSet<usize> = z
            .ids
            .iter()
            .map(|f| number[*into.get(f).unwrap_or(f)])
            .filter(|&n| n != usize::MAX)
            .collect();
        out.face_zones.push(ids_of(z, ids.into_iter().collect()));
    }
    Mesh::from_topology(out).map_err(|e| {
        let e = e.to_string();
        if e.contains("volume") || e.contains("normal") {
            fold(&e)
        } else {
            whole(&e)
        }
    })
}
