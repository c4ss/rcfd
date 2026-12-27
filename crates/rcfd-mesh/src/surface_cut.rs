//! A box around a body that stands on its sides or goes through them (F-1539, ADR 1644): the fluid's surface is cut at the
//! plane of each such side and closed there by a flat cap.

use crate::predicates::orient3d;
use crate::surface::{edge_groups, TriSurface};
use crate::surface_volume::extent;
use rcfd_core::vec3::{norm, sub, Vec3};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Why a body cannot be cut at a side. Sides count 0 to 5: the lower and the upper one in x, in y and in z.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CutFault {
    /// The body ends nearer to a side than allowed without meeting it.
    Gap {
        /// The side.
        side: usize,
        /// The distance.
        gap: f64,
    },
    /// The body touches a side in a point or along a line only.
    Touches {
        /// The side.
        side: usize,
        /// Where.
        at: Vec3,
    },
    /// The rim of the cut meets or crosses itself.
    Rim {
        /// The side.
        side: usize,
        /// Where.
        at: Vec3,
    },
    /// Nothing is left of a side.
    Covered {
        /// The side.
        side: usize,
    },
}

/// What [`box_less_body`] did besides.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CutReport {
    /// The sides that were cut.
    pub sides: Vec<usize>,
    /// Vertices put onto a side.
    pub moved: usize,
    /// The longest way a vertex went.
    pub largest: f64,
}

/// The surface of the box from `lo` to `hi` less `body`, a closed surface that points outward. The sides get the tags
/// `first` to `first + 5` and edges of `size` or less. The body may meet sides; otherwise it keeps a distance of `gap`, and
/// its vertices within `gap / 100` of a side are put onto it.
pub fn box_less_body(
    body: &TriSurface,
    (lo, hi): (Vec3, Vec3),
    first: u32,
    size: f64,
    gap: f64,
) -> Result<(TriSurface, CutReport), CutFault> {
    let mut report = CutReport::default();
    let mut s = body.clone();
    put_onto(&mut s, |k| [lo[k], hi[k]], 0.01 * gap, &mut report);
    let (a, b) = extent(&s.points);
    let (mut far_lo, mut far_hi) = (lo, hi);
    for side in 0..6 {
        let k = side / 2;
        let room = if side % 2 == 0 { a[k] - lo[k] } else { hi[k] - b[k] };
        if room > 0.0 {
            if room < gap {
                return Err(CutFault::Gap { side, gap: room });
            }
            continue;
        }
        report.sides.push(side);
        let beyond = hi[k] - lo[k] - 2.0 * room;
        match side % 2 {
            0 => far_lo[k] = lo[k] - beyond,
            _ => far_hi[k] = hi[k] + beyond,
        }
    }
    s.flip_all();
    let longest = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max);
    let step = size.max(longest / 64.0);
    let lines = [0, 1, 2].map(|k| {
        let n = ((hi[k] - lo[k]) / step).ceil().max(1.0) as usize;
        let mut x: Vec<f64> = (0..n)
            .map(|i| lo[k] + (hi[k] - lo[k]) * (i as f64 / n as f64))
            .collect();
        x.push(hi[k]);
        if far_lo[k] < lo[k] {
            x.insert(0, far_lo[k]);
        }
        if far_hi[k] > hi[k] {
            x.push(far_hi[k]);
        }
        x
    });
    s.append(&grid_box(&lines, first));
    for &side in &report.sides {
        let k = side / 2;
        let plane = if side % 2 == 0 { lo[k] } else { hi[k] };
        s = cut(&s, side, plane, first + side as u32)?;
    }
    for side in 0..6 {
        if !s.tags.contains(&(first + side as u32)) {
            return Err(CutFault::Covered { side });
        }
    }
    divide(&mut s, first, step);
    Ok((s, report))
}

/// What of the closed surface `s`, which points outward, lies inside each of `planes`, closed there by flat caps with the tags
/// `first`, `first + 1` and so on (F-1542, ADR 1648). A plane is a side as in [`CutFault`] and its place: a lower side keeps
/// what is above. There must be more than `gap` of the surface on both sides of it.
pub fn cut_at_planes(
    s: &TriSurface,
    planes: &[(usize, f64)],
    first: u32,
    size: f64,
    gap: f64,
) -> Result<(TriSurface, CutReport), CutFault> {
    let mut report = CutReport::default();
    let mut s = s.clone();
    for &(side, plane) in planes {
        let on = |k: usize| if k == side / 2 { [plane; 2] } else { [f64::INFINITY; 2] };
        put_onto(&mut s, on, 0.01 * gap, &mut report);
    }
    for (&(side, plane), tag) in planes.iter().zip(first..) {
        let (a, b) = extent(&s.points);
        let room = (plane - a[side / 2]).min(b[side / 2] - plane);
        if room < gap {
            return Err(CutFault::Gap { side, gap: room });
        }
        s = cut(&s, side, plane, tag)?;
        report.sides.push(side);
    }
    let (a, b) = extent(&s.points);
    let longest = (0..3).map(|k| b[k] - a[k]).fold(0.0, f64::max);
    divide(&mut s, first, size.max(longest / 64.0));
    Ok((s, report))
}

/// Put the vertices nearer than `near` to one of the two planes of their direction onto it.
fn put_onto(s: &mut TriSurface, planes: impl Fn(usize) -> [f64; 2], near: f64, report: &mut CutReport) {
    for p in &mut s.points {
        let old = *p;
        for k in 0..3 {
            for plane in planes(k) {
                if (p[k] - plane).abs() < near {
                    p[k] = plane;
                }
            }
        }
        if *p != old {
            report.moved += 1;
            report.largest = report.largest.max(norm(sub(*p, old)));
        }
    }
}

/// The sides of a box with grid lines at `lines`, outward, tagged from `first`.
fn grid_box(lines: &[Vec<f64>; 3], first: u32) -> TriSurface {
    let mut id: BTreeMap<[usize; 3], usize> = BTreeMap::new();
    let mut s = TriSurface::new(Vec::new(), Vec::new());
    for side in 0..6 {
        let k = side / 2;
        // the two directions in which a turn from the first to the second is counter-clockwise seen from outside
        let (u, v) = across(side);
        let last = |d: usize| lines[d].len() - 1;
        for i in 0..last(u) {
            for j in 0..last(v) {
                let q = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(di, dj)| {
                    let mut at = [0; 3];
                    at[k] = if side % 2 == 0 { 0 } else { last(k) };
                    (at[u], at[v]) = (i + di, j + dj);
                    *id.entry(at).or_insert_with(|| {
                        s.points.push([0, 1, 2].map(|d| lines[d][at[d]]));
                        s.points.len() - 1
                    })
                });
                s.tris.extend([[q[0], q[1], q[2]], [q[0], q[2], q[3]]]);
                s.tags.extend([first + side as u32; 2]);
            }
        }
    }
    s
}

/// The two directions of a side; a turn from the first to the second is counter-clockwise seen from outside the box.
fn across(side: usize) -> (usize, usize) {
    let k = side / 2;
    match side % 2 {
        0 => ((k + 2) % 3, (k + 1) % 3),
        _ => ((k + 1) % 3, (k + 2) % 3),
    }
}

/// What of the closed surface `s` lies inside the plane of `side`, closed there by a cap with the tag `tag` (ADR 1644 D3).
fn cut(s: &TriSurface, side: usize, plane: f64, tag: u32) -> Result<TriSurface, CutFault> {
    let k = side / 2;
    // 1 inside, 0 in the plane, -1 outside
    let place: Vec<i32> = s
        .points
        .iter()
        .map(|p| {
            let d = (p[k] > plane) as i32 - (p[k] < plane) as i32;
            if side % 2 == 0 {
                d
            } else {
                -d
            }
        })
        .collect();
    let mut points = s.points.clone();
    let mut new: HashMap<(usize, usize), usize> = HashMap::new();
    let (mut tris, mut tags) = (Vec::new(), Vec::new());
    for (t, &g) in s.tris.iter().zip(&s.tags) {
        let at = t.map(|v| place[v]);
        if at.iter().all(|&d| d <= 0) {
            continue;
        }
        if at.iter().all(|&d| d >= 0) {
            tris.push(*t);
            tags.push(g);
            continue;
        }
        let mut part = Vec::with_capacity(4);
        for i in 0..3 {
            let (a, b) = (t[i], t[(i + 1) % 3]);
            if place[a] >= 0 {
                part.push(a);
            }
            if place[a] * place[b] < 0 {
                let e = (a.min(b), a.max(b));
                part.push(*new.entry(e).or_insert_with(|| {
                    let (p, q) = (s.points[e.0], s.points[e.1]);
                    let w = (plane - p[k]) / (q[k] - p[k]);
                    let mut x = [0, 1, 2].map(|d| p[d] + (q[d] - p[d]) * w);
                    x[k] = plane;
                    points.push(x);
                    points.len() - 1
                }));
            }
        }
        let long = |i: usize, j: usize| norm(sub(points[part[i]], points[part[j]]));
        let two = match part.len() {
            4 if long(1, 3) < long(0, 2) => vec![[0, 1, 3], [1, 2, 3]],
            4 => vec![[0, 1, 2], [0, 2, 3]],
            _ => vec![[0, 1, 2]],
        };
        for q in two {
            tris.push(q.map(|i| part[i]));
            tags.push(g);
        }
    }
    let flat = |v: usize| points[v][k] == plane;
    let mut next: BTreeMap<usize, usize> = BTreeMap::new();
    for (&(a, b), uses) in &edge_groups(&tris) {
        match uses[..] {
            // the cap runs along the edge the other way
            [(_, forward)] => {
                let (from, to) = if forward { (b, a) } else { (a, b) };
                if next.insert(from, to).is_some() {
                    return Err(CutFault::Rim { side, at: points[from] });
                }
            }
            _ if flat(a) && flat(b) => return Err(CutFault::Touches { side, at: points[a] }),
            _ => {}
        }
    }
    let used: BTreeSet<usize> = tris.iter().flatten().copied().collect();
    if let Some(&v) = used.iter().find(|v| flat(**v) && !next.contains_key(v)) {
        return Err(CutFault::Touches { side, at: points[v] });
    }
    let mut loops = Vec::new();
    while let Some((&start, _)) = next.first_key_value() {
        let mut one = Vec::new();
        let mut v = start;
        while let Some(to) = next.remove(&v) {
            one.push(v);
            v = to;
        }
        if v != start || one.len() < 3 {
            return Err(CutFault::Rim { side, at: points[v] });
        }
        loops.push(one);
    }
    let (u, v) = across(side);
    let seen: HashMap<usize, [f64; 2]> = loops
        .iter()
        .flatten()
        .map(|&i| (i, [points[i][u], points[i][v]]))
        .collect();
    let cap = fill(&loops, &|i| seen[&i]).map_err(|i| CutFault::Rim { side, at: points[i] })?;
    tags.resize(tris.len() + cap.len(), tag);
    tris.extend(cap);
    // only the vertices in use, in their order
    let mut now = vec![usize::MAX; points.len()];
    let mut kept = Vec::new();
    for v in tris.iter().flatten().copied().collect::<BTreeSet<_>>() {
        now[v] = kept.len();
        kept.push(points[v]);
    }
    let tris = tris.iter().map(|t| t.map(|v| now[v])).collect();
    Ok(TriSurface {
        points: kept,
        tris,
        tags,
    })
}

/// The exact side of `c` seen along `a` to `b`: 1 left, 0 in line, -1 right.
fn turn(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> i32 {
    let flat = |p: [f64; 2]| [p[0], p[1], 0.0];
    orient3d(flat(a), flat(b), flat(c), [a[0], a[1], 1.0])
}

/// Triangles that fill the flat region inside `loops`, by the numbers of their vertices, with the places `at`: a loop that
/// runs counter-clockwise bounds a part, one that runs clockwise a hole (ADR 1644 D4). The error is a vertex where the loops
/// meet or cross.
pub fn fill(loops: &[Vec<usize>], at: &dyn Fn(usize) -> [f64; 2]) -> Result<Vec<[usize; 3]>, usize> {
    let less = |a: usize, b: usize| at(a).partial_cmp(&at(b)).is_some_and(|o| o.is_lt());
    // the lowest vertex of a loop is an outer corner of it
    let mut parts: Vec<(Vec<usize>, Vec<usize>)> = Vec::new();
    let mut holes = Vec::new();
    for (i, l) in loops.iter().enumerate() {
        let n = l.len();
        let low = (0..n).fold(0, |m, j| if less(l[j], l[m]) { j } else { m });
        match turn(at(l[(low + n - 1) % n]), at(l[low]), at(l[(low + 1) % n])) {
            1 => parts.push((l.clone(), Vec::new())),
            -1 => holes.push(i),
            _ => return Err(l[low]),
        }
    }
    let area = |l: &[usize]| -> f64 {
        let o = at(l[0]);
        let edge = |i: usize| {
            let (p, q) = (at(l[i]), at(l[(i + 1) % l.len()]));
            (p[0] - o[0]) * (q[1] - o[1]) - (q[0] - o[0]) * (p[1] - o[1])
        };
        (0..l.len()).map(edge).sum()
    };
    for h in holes {
        let x = loops[h][0];
        let around = (0..parts.len()).filter(|&p| inside(&parts[p].0, x, at));
        let Some(p) = around.min_by(|&a, &b| area(&parts[a].0).total_cmp(&area(&parts[b].0))) else {
            return Err(x);
        };
        parts[p].1.push(h);
    }
    let mut out = Vec::new();
    for (mut ring, holes) in parts {
        // each hole from its farthest vertex, the farthest hole first
        let mut holes: Vec<Vec<usize>> = holes
            .iter()
            .map(|&h| {
                let l = &loops[h];
                let far = (0..l.len()).fold(0, |m, j| if less(l[m], l[j]) { j } else { m });
                [&l[far..], &l[..far]].concat()
            })
            .collect();
        holes.sort_by(|a, b| at(b[0]).partial_cmp(&at(a[0])).unwrap_or(std::cmp::Ordering::Equal));
        for i in 0..holes.len() {
            let h = holes[i][0];
            let mut to: Vec<usize> = (0..ring.len()).collect();
            let far = |j: &usize| {
                let (p, q) = (at(ring[*j]), at(h));
                (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)
            };
            to.sort_by(|a, b| far(a).total_cmp(&far(b)));
            let Some(j) = to.into_iter().find(|&j| sees(&ring, j, h, &holes[i..], at)) else {
                return Err(h);
            };
            let line = holes[i].iter().copied().chain([h, ring[j]]);
            let line: Vec<usize> = line.collect();
            ring.splice(j + 1..j + 1, line);
        }
        corners_off(ring, at, &mut out)?;
    }
    Ok(out)
}

/// Is vertex `x` inside the loop `l`? Counts the edges that a ray in the first direction meets.
fn inside(l: &[usize], x: usize, at: &dyn Fn(usize) -> [f64; 2]) -> bool {
    let p = at(x);
    let mut odd = false;
    for i in 0..l.len() {
        let (a, b) = (at(l[i]), at(l[(i + 1) % l.len()]));
        let up = a[1] <= p[1] && p[1] < b[1];
        let down = b[1] <= p[1] && p[1] < a[1];
        odd ^= (up && turn(a, b, p) > 0) || (down && turn(a, b, p) < 0);
    }
    odd
}

/// Does the line from vertex `h`, inside `ring`, to its vertex at `j` stay inside and clear of every edge?
fn sees(ring: &[usize], j: usize, h: usize, holes: &[Vec<usize>], at: &dyn Fn(usize) -> [f64; 2]) -> bool {
    let n = ring.len();
    let (p, x) = (at(ring[j]), at(h));
    let (before, after) = (at(ring[(j + n - 1) % n]), at(ring[(j + 1) % n]));
    // between the two edges at this place of the ring
    let (one, two) = (turn(p, after, x) > 0, turn(before, p, x) > 0);
    let open = if turn(before, p, after) > 0 {
        one && two
    } else {
        one || two
    };
    open && std::iter::once(ring).chain(holes.iter().map(|l| &l[..])).all(|l| {
        (0..l.len()).all(|i| {
            let (a, b) = (l[i], l[(i + 1) % l.len()]);
            let ends = [ring[j], h];
            match (ends.contains(&a), ends.contains(&b)) {
                (true, true) => false,
                // from a common end the edge may not run along the line
                (true, false) => !on(p, x, at(b)),
                (false, true) => !on(p, x, at(a)),
                (false, false) => !meet(p, x, at(a), at(b)),
            }
        })
    })
}

/// Is `c` on the line from `a` to `b`, ends included?
fn on(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> bool {
    turn(a, b, c) == 0 && (0..2).all(|k| a[k].min(b[k]) <= c[k] && c[k] <= a[k].max(b[k]))
}

/// Do the lines from `a` to `b` and from `c` to `d` have a point in common?
fn meet(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    let cross = turn(a, b, c) * turn(a, b, d) < 0 && turn(c, d, a) * turn(c, d, b) < 0;
    cross || on(a, b, c) || on(a, b, d) || on(c, d, a) || on(c, d, b)
}

/// Cut the corners off `ring` until a triangle is left.
fn corners_off(mut ring: Vec<usize>, at: &dyn Fn(usize) -> [f64; 2], out: &mut Vec<[usize; 3]>) -> Result<(), usize> {
    let mut i = 0;
    let mut tried = 0;
    while ring.len() > 3 {
        let n = ring.len();
        if tried == n {
            return Err(ring[i % n]);
        }
        let t = [ring[(i + n - 1) % n], ring[i % n], ring[(i + 1) % n]];
        if corner(&ring, t, at) {
            out.push(t);
            ring.remove(i % n);
            // on from the next vertex but one, so that the triangles do not all share a vertex
            i = i % n + 1;
            tried = 0;
        } else {
            i = i % n + 1;
            tried += 1;
        }
    }
    let t = [ring[0], ring[1], ring[2]];
    if turn(at(t[0]), at(t[1]), at(t[2])) <= 0 {
        return Err(t[0]);
    }
    out.push(t);
    Ok(())
}

/// Do the three vertices `t` in a row turn left, with no other vertex of `ring` in their closed triangle?
fn corner(ring: &[usize], t: [usize; 3], at: &dyn Fn(usize) -> [f64; 2]) -> bool {
    let [a, b, c] = t.map(at);
    if turn(a, b, c) <= 0 {
        return false;
    }
    let lo = [0, 1].map(|k| a[k].min(b[k]).min(c[k]));
    let hi = [0, 1].map(|k| a[k].max(b[k]).max(c[k]));
    !ring.iter().any(|v| {
        let p = at(*v);
        !t.contains(v)
            && (0..2).all(|k| lo[k] <= p[k] && p[k] <= hi[k])
            && turn(a, b, p) >= 0
            && turn(b, c, p) >= 0
            && turn(c, a, p) >= 0
    })
}

/// Halve the edges between two triangles tagged `first` or more until none is longer than `size`, the longest first.
fn divide(s: &mut TriSurface, first: u32, size: f64) {
    loop {
        let mut long: Vec<(f64, usize, usize, usize, usize)> = edge_groups(&s.tris)
            .iter()
            .filter(|(_, uses)| uses.len() == 2 && uses.iter().all(|&(t, _)| s.tags[t] >= first))
            .map(|(&(a, b), uses)| (norm(sub(s.points[a], s.points[b])), a, b, uses[0].0, uses[1].0))
            .filter(|e| e.0 > size)
            .collect();
        if long.is_empty() {
            return;
        }
        long.sort_by(|a, b| b.0.total_cmp(&a.0).then((a.1, a.2).cmp(&(b.1, b.2))));
        let mut done = BTreeSet::new();
        for (_, a, b, t, u) in long {
            if done.contains(&t) || done.contains(&u) {
                continue;
            }
            done.extend([t, u]);
            let m = s.points.len();
            let (p, q) = (s.points[a], s.points[b]);
            s.points
                .push([0, 1, 2].map(|k| if p[k] == q[k] { p[k] } else { 0.5 * (p[k] + q[k]) }));
            for t in [t, u] {
                let old = s.tris[t];
                s.tris[t] = old.map(|v| if v == b { m } else { v });
                s.tris.push(old.map(|v| if v == a { m } else { v }));
                s.tags.push(s.tags[t]);
            }
        }
    }
}
