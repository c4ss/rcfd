//! The last step of `tetrahedralize` (F-1328, ADR 1405): cells round a face above the 85 degree limit of `check_mesh` are
//! filled again from one apex until no such face is left. The angle is measured by its cosine with `+ - * / sqrt` only, so
//! that equal input points give equal bits on every system.

use super::*;

/// cos 85 degrees, the error limit of [`crate::quality::Thresholds`], as a number and not by the C library.
const COS_LIMIT: f64 = 0.087_155_742_747_658_17;

type Cell = [usize; 4];

/// A way to fill a region again: the cells removed, the new cells and, for a new vertex (numbered `pts.len()`), its place.
struct Refill {
    cos: f64,
    old: Vec<usize>,
    new: Vec<Cell>,
    point: Option<Vec3>,
}

/// A region of inside cells with its boundary faces: outward vertices and the centre of the cell behind, if it is inside.
struct Region {
    cells: Vec<usize>,
    hull: Vec<([usize; 3], Option<Vec3>)>,
    /// Smallest cosine over the faces of the region and its smallest volume quality.
    cos: f64,
    vol_q: f64,
}

fn face_cos([a, b, c]: [Vec3; 3], centre: Vec3, behind: Option<Vec3>) -> f64 {
    let n = cross(sub(b, a), sub(c, a));
    let to = behind.unwrap_or_else(|| centroid(&[a, b, c]));
    let d = sub(to, centre);
    let l = norm(n) * norm(d);
    if l > 0.0 {
        dot(n, d) / l
    } else {
        -1.0
    }
}

impl Region {
    /// The vertices of the boundary, in order.
    fn vertices(&self) -> Vec<usize> {
        let mut v: Vec<usize> = self.hull.iter().flat_map(|h| h.0).collect();
        v.sort_unstable();
        v.dedup();
        v
    }
}

impl Ctx {
    fn walled(&self, t: usize, i: usize) -> bool {
        let (v, f, n) = (self.d.tets[t], FACE[i], self.d.nb[t][i]);
        n == NONE || self.d.inside[n] != 1 || self.s.faces.contains(&sorted3(v[f[0]], v[f[1]], v[f[2]]))
    }

    fn cos_at(&self, t: usize, i: usize) -> f64 {
        let behind = (!self.walled(t, i)).then(|| centroid(&self.d.tp(self.d.nb[t][i])));
        face_cos(self.d.face_pts(t, i), centroid(&self.d.tp(t)), behind)
    }

    /// The faces above the limit, worst first: cosine, cell, face. Faces between two cells are listed once.
    fn steep(&self) -> Vec<(f64, usize, usize)> {
        let mut out = Vec::new();
        for t in 0..self.d.tets.len() {
            if !self.d.alive[t] || self.d.inside[t] != 1 {
                continue;
            }
            for i in 0..4 {
                if self.walled(t, i) || t < self.d.nb[t][i] {
                    let c = self.cos_at(t, i);
                    if c < COS_LIMIT {
                        out.push((c, t, i));
                    }
                }
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
        out
    }

    fn region(&self, cells: Vec<usize>) -> Region {
        let (mut hull, mut cos, mut vol_q) = (Vec::new(), f64::INFINITY, f64::INFINITY);
        for &t in &cells {
            let v = self.d.tets[t];
            vol_q = vol_q.min(self.d.vol_q(v));
            for (i, f) in FACE.iter().enumerate() {
                cos = cos.min(self.cos_at(t, i));
                let walled = self.walled(t, i);
                let n = self.d.nb[t][i];
                if walled || !cells.contains(&n) {
                    let behind = (!walled).then(|| centroid(&self.d.tp(n)));
                    hull.push(([v[f[0]], v[f[1]], v[f[2]]], behind));
                }
            }
        }
        Region {
            cells,
            hull,
            cos,
            vol_q,
        }
    }

    /// The region filled from `apex` (at `p`): the new cells and their smallest cosine, or `None` if a cell is not positive,
    /// the cells do not fit together, or the smallest volume quality falls below both the old one and `floor`.
    fn fill(&self, r: &Region, apex: usize, p: Vec3, floor: f64) -> Option<(f64, Vec<Cell>)> {
        let at = |v: usize| if v == apex { p } else { self.d.pts[v] };
        let mut new = Vec::new();
        for &([a, b, c], _) in &r.hull {
            if apex != a && apex != b && apex != c {
                let cell = [a, c, b, apex];
                let x = cell.map(at);
                if orient3d(x[0], x[1], x[2], x[3]) <= 0 || vol_q_pts(&x) < r.vol_q.min(floor) {
                    return None;
                }
                new.push(cell);
            }
        }
        // each hull face once, each other face twice
        let mut open: BTreeMap<[usize; 3], (usize, [usize; 3])> = BTreeMap::new();
        let hull: BTreeMap<[usize; 3], Option<Vec3>> =
            r.hull.iter().map(|&([a, b, c], n)| (sorted3(a, b, c), n)).collect();
        let centre: Vec<Vec3> = new.iter().map(|c| centroid(&c.map(at))).collect();
        let (mut met, mut cos) = (0, f64::INFINITY);
        for (k, c) in new.iter().enumerate() {
            for f in FACE {
                let v = [c[f[0]], c[f[1]], c[f[2]]];
                let key = sorted3(v[0], v[1], v[2]);
                if let Some(&behind) = hull.get(&key) {
                    met += 1;
                    cos = cos.min(face_cos(v.map(at), centre[k], behind));
                } else if let Some((k2, v2)) = open.remove(&key) {
                    cos = cos.min(face_cos(v2.map(at), centre[k2], Some(centre[k])));
                } else {
                    open.insert(key, (k, v));
                }
            }
        }
        (open.is_empty() && met == r.hull.len() && hull.len() == met).then_some((cos, new))
    }

    /// The regions round face `i` of `t` (ADR 1405 D3).
    fn regions(&self, t: usize, i: usize) -> Vec<Vec<usize>> {
        let mut pair = vec![t];
        if !self.walled(t, i) {
            pair.push(self.d.nb[t][i]);
        }
        let with_neighbours = |of: &[usize]| {
            let mut c = of.to_vec();
            for &x in of {
                for j in 0..4 {
                    if !self.walled(x, j) && !c.contains(&self.d.nb[x][j]) {
                        c.push(self.d.nb[x][j]);
                    }
                }
            }
            c
        };
        let mut out = vec![pair.clone(), with_neighbours(&pair)];
        for &x in &pair {
            out.push(with_neighbours(&[x]));
        }
        let mut verts: Vec<usize> = pair.iter().flat_map(|&x| self.d.tets[x]).collect();
        verts.sort_unstable();
        verts.dedup();
        for (k, &a) in verts.iter().enumerate() {
            let star = self.d.tets_around(a);
            for &b in &verts[k + 1..] {
                let ring: Vec<usize> = star
                    .iter()
                    .copied()
                    .filter(|&x| self.d.inside[x] == 1 && self.d.tets[x].contains(&b))
                    .collect();
                if ring.len() > 1 {
                    out.push(ring);
                }
            }
            let inner = star
                .iter()
                .all(|&x| (0..4).all(|j| self.d.tets[x][j] == a || !self.walled_at(x, j, a)));
            if inner {
                out.push(star);
            }
        }
        for c in &mut out {
            c.sort_unstable();
        }
        out.sort();
        out.dedup();
        out
    }

    /// The cells to remove for a new point at `p` near the cells `pair`: these, and each cell behind a face that `p` does not
    /// see or would make a cell of volume quality below `floor` with. `None` if a wall is not seen or the region grows large.
    fn seen_from(&self, pair: &[usize], p: Vec3, floor: f64) -> Option<Vec<usize>> {
        let mut cells = pair.to_vec();
        let mut k = 0;
        while k < cells.len() {
            let t = cells[k];
            k += 1;
            for i in 0..4 {
                let n = self.d.nb[t][i];
                let walled = self.walled(t, i);
                if !walled && cells.contains(&n) {
                    continue;
                }
                let [a, b, c] = self.d.face_pts(t, i);
                let q = vol_q_pts(&[a, c, b, p]);
                if walled && q <= 0.0 || cells.len() > 60 {
                    return None;
                }
                if !walled && q < floor {
                    cells.push(n);
                }
            }
        }
        cells.sort_unstable();
        Some(cells)
    }

    /// Places for a new point near the cells `pair`, set off from each of their faces along its normal (ADR 1405 amendment 3).
    fn places(&self, pair: &[usize]) -> Vec<Vec3> {
        let mut out = Vec::new();
        for &t in pair {
            for i in 0..4 {
                let [a, b, c] = self.d.face_pts(t, i);
                let n = cross(sub(b, a), sub(c, a));
                let l2 = [sub(b, a), sub(c, b), sub(a, c)]
                    .iter()
                    .map(|&e| dot(e, e))
                    .sum::<f64>();
                let l = (l2 / 3.0).sqrt() / norm(n);
                // inwards from a wall, to both sides of an inner face
                for s in [-1.0, -0.5, -0.25, 1.0, 0.5, 0.25] {
                    if s < 0.0 || !self.walled(t, i) {
                        out.push(add(centroid(&[a, b, c]), scale(n, s * l)));
                    }
                }
            }
        }
        out
    }

    /// True if face `j` of `x` holds the vertex `a` and bounds the inside.
    fn walled_at(&self, x: usize, j: usize, a: usize) -> bool {
        self.d.inside[x] != 1 || (self.d.tets[x][j] != a && self.walled(x, j))
    }

    /// The best way to fill a region round face `i` of `t` again, if one lowers the worst angle of its region.
    fn best_refill(&self, t: usize, i: usize, floor: f64) -> Option<Refill> {
        let mut best: Option<Refill> = None;
        let mut take = |r: &Region, cos: f64, new: Vec<Cell>, point: Option<Vec3>| {
            if cos > r.cos + 1e-9 && best.as_ref().map_or(true, |b| cos > b.cos) {
                best = Some(Refill {
                    cos,
                    old: r.cells.clone(),
                    new,
                    point,
                });
            }
        };
        for cells in self.regions(t, i) {
            let r = self.region(cells);
            let verts = r.vertices();
            for &a in &verts {
                if let Some((cos, new)) = self.fill(&r, a, self.d.pts[a], floor) {
                    take(&r, cos, new, None);
                }
            }
            let mean = centroid(&verts.iter().map(|&v| self.d.pts[v]).collect::<Vec<_>>());
            let (mut mass, mut sum) = (0.0, [0.0; 3]);
            for &x in &r.cells {
                let q = self.d.tp(x);
                let w = dot(cross(sub(q[1], q[0]), sub(q[2], q[0])), sub(q[3], q[0]));
                mass += w;
                sum = add(sum, scale(centroid(&q), w));
            }
            for start in [mean, scale(sum, 1.0 / mass)] {
                if let Some((cos, new, p)) = self.search(&r, start, floor) {
                    take(&r, cos, new, Some(p));
                }
            }
        }
        let mut pair = vec![t];
        if !self.walled(t, i) {
            pair.push(self.d.nb[t][i]);
        }
        for start in self.places(&pair) {
            if let Some(cells) = self.seen_from(&pair, start, floor) {
                let r = self.region(cells);
                if let Some((cos, new, p)) = self.search(&r, start, floor) {
                    take(&r, cos, new, Some(p));
                }
            }
        }
        best
    }

    /// Fill `r` from a new point near `start`, moved by a pattern search to lower the worst angle.
    fn search(&self, r: &Region, start: Vec3, floor: f64) -> Option<(f64, Vec<Cell>, Vec3)> {
        let apex = self.d.pts.len();
        let mut now = self.fill(r, apex, start, floor)?;
        let mut p = start;
        let far = |&v: &usize| norm(sub(self.d.pts[v], p));
        let mut step = 0.25 * r.vertices().iter().map(far).fold(0.0, f64::max);
        for _ in 0..8 {
            for k in 0..3 {
                for s in [step, -step] {
                    let mut q = p;
                    q[k] += s;
                    if let Some(x) = self.fill(r, apex, q, floor).filter(|x| x.0 > now.0) {
                        (now, p) = (x, q);
                    }
                }
            }
            step *= 0.5;
        }
        Some((now.0, now.1, p))
    }

    /// Fill regions again until no face is above the limit or nothing helps (ADR 1405 D3, D4). `floors` bound the smallest
    /// volume quality: a filling under the first counts if it lowers the worst angle, under the next, tried in order where
    /// there is none, only if it meets the limit (ADR 1444 D2).
    pub(super) fn limit_face_angle(&mut self, floors: &[f64]) {
        for _pass in 0..20 {
            let mut changed = false;
            for (_, t, i) in self.steep() {
                if !self.d.alive[t] || self.d.inside[t] != 1 || self.cos_at(t, i) >= COS_LIMIT {
                    continue;
                }
                let found = floors
                    .iter()
                    .enumerate()
                    .find_map(|(k, &floor)| self.best_refill(t, i, floor).filter(|b| k == 0 || b.cos >= COS_LIMIT));
                let Some(b) = found else {
                    continue;
                };
                if let Some(p) = b.point {
                    self.d.pts.push(p);
                    self.d.vtet.push(NONE);
                    self.rep.steiner_interior += 1;
                }
                self.d.replace(&b.old, &b.new, 1);
                self.rep.angle_changes += 1;
                changed = true;
            }
            if !changed {
                break;
            }
        }
    }
}

impl TetMesh {
    /// The faces of the solver mesh above the limit of `check_mesh`; all of them if it refuses the mesh.
    pub(super) fn faces_above_limit(&self) -> usize {
        let limit = crate::quality::Thresholds::default().non_orthogonality_error;
        match self.to_mesh(&BTreeMap::new()) {
            Ok(m) => {
                let q = crate::quality::compute_metrics(&m).non_orthogonality;
                q.iter().filter(|&&a| a > limit).count()
            }
            Err(_) => (4 * self.cells.len() + self.surface.tris.len()) / 2,
        }
    }
}
