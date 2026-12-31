//! F-1571 (ADR 1675, amendment 5): the nearest search with the bound of D15. V23 it finds what the search without it finds,
//! to the bit and in ties; the old search is kept here only. V24 how many facets it measures. V25 the time per facet.

use rcfd_core::vec3::{add, cross, dot, norm, scale, sub, unit, Vec3};
use rcfd_mesh::box_tree::BoxTree;
use rcfd_mesh::shape_report::{shape_report, ShapeOptions};
use rcfd_mesh::surface::{icosphere, TriSurface};
use std::cell::Cell;
use std::f64::consts::PI;
use std::time::Instant;

/// The nearest point of a triangle to `p`, by the regions of its corners, edges and face.
fn closest(p: Vec3, [a, b, c]: [Vec3; 3]) -> Vec3 {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return add(a, scale(ab, d1 / (d1 - d3)));
    }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return add(a, scale(ac, d2 / (d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return add(b, scale(sub(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6))));
    }
    let part = 1.0 / (va + vb + vc);
    add(a, add(scale(ab, vb * part), scale(ac, vc * part)))
}

type Found = Option<(f64, usize, Vec3)>;

/// One surface with the tree that has the new bound and the tree that has boxes only, which is the old search.
struct Both<'a> {
    s: &'a TriSurface,
    new: BoxTree,
    old: BoxTree,
    /// Facets measured by the new and the old search.
    measured: [Cell<usize>; 2],
    queries: Cell<usize>,
}

impl<'a> Both<'a> {
    fn of(s: &'a TriSurface) -> Self {
        let (lo, hi) = s.points.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |(lo, hi), p| {
            let end = |a: Vec3, f: fn(f64, f64) -> f64| std::array::from_fn(|k| f(a[k], p[k]));
            (end(lo, f64::min), end(hi, f64::max))
        });
        let pad = 1e-9 * norm(sub(hi, lo));
        let old = BoxTree::new((0..s.n_tris()).collect(), |i| {
            let t = s.tri_points(i);
            let end = |f: fn(f64, f64) -> f64, by: f64| std::array::from_fn(|k| f(f(t[0][k], t[1][k]), t[2][k]) + by);
            (end(f64::min, -pad), end(f64::max, pad))
        });
        Both {
            s,
            new: old.clone().with_slabs(|i| s.tri_points(i), pad),
            old,
            measured: Default::default(),
            queries: Cell::new(0),
        }
    }

    /// The nearest facet to `p` nearer than `limit`, which both searches must give alike.
    fn nearest(&self, p: Vec3, limit: f64) -> Found {
        let find = |tree: &BoxTree, count: &Cell<usize>| -> Found {
            tree.nearest(p, limit * limit, |i| {
                count.set(count.get() + 1);
                let q = closest(p, self.s.tri_points(i));
                let d = sub(p, q);
                (dot(d, d), q)
            })
        };
        let new = find(&self.new, &self.measured[0]);
        let old = find(&self.old, &self.measured[1]);
        self.queries.set(self.queries.get() + 1);
        let bits = |f: &Found| f.map(|(d, i, q)| (d.to_bits(), i, q.map(f64::to_bits)));
        assert_eq!(bits(&new), bits(&old), "from {p:?}, limit {limit}");
        new
    }

    /// The centres that D5 visits from a point `p` of facet `t`, starting with the radius `r`.
    fn ball(&self, p: Vec3, t: usize, mut r: f64) {
        let n = unit(self.s.tri_area_vector(t));
        for _ in 0..100 {
            let Some((_, _, q)) = self.nearest(sub(p, scale(n, r)), r * (1.0 - 1e-9)) else {
                break;
            };
            let v = sub(q, p);
            let deep = -dot(v, n);
            let next = if deep > 0.0 { dot(v, v) / (2.0 * deep) } else { r };
            if next >= r {
                break;
            }
            r = next;
        }
    }

    /// Balls from the middle and from another point of every `step`-th facet, and points inside and outside.
    fn walk(&self, step: usize, start: f64) {
        for t in (0..self.s.n_tris()).step_by(step) {
            let [a, b, c] = self.s.tri_points(t);
            let at = |u: f64, v: f64| add(scale(a, 1.0 - u - v), add(scale(b, u), scale(c, v)));
            let (middle, other) = (at(1.0 / 3.0, 1.0 / 3.0), at(0.2, 0.7));
            self.ball(middle, t, start);
            self.ball(other, t, start);
            let n = unit(self.s.tri_area_vector(t));
            for by in [-1.5 * start, -start, -0.1 * start, 0.0, 0.3 * start, 4.0 * start] {
                self.nearest(add(other, scale(n, by)), f64::INFINITY);
            }
        }
    }

    /// Facets measured per query, new and old.
    fn per_query(&self) -> [f64; 2] {
        [0, 1].map(|k| self.measured[k].get() as f64 / self.queries.get() as f64)
    }
}

/// A round bar along z with `n` facets around and `m` along, its ends fans.
fn bar(r: f64, long: f64, n: usize, m: usize) -> TriSurface {
    let mut points = vec![[0.0; 3], [0.0, 0.0, long]];
    for j in 0..=m {
        points.extend((0..n).map(|i| {
            let a = 2.0 * PI * i as f64 / n as f64;
            [r * a.cos(), r * a.sin(), long * j as f64 / m as f64]
        }));
    }
    let id = |i: usize, j: usize| 2 + j * n + i % n;
    let mut tris = Vec::new();
    for i in 0..n {
        for j in 0..m {
            let (a, b, c, d) = (id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1));
            tris.extend([[a, b, c], [a, c, d]]);
        }
        tris.extend([[0, id(i + 1, 0), id(i, 0)], [1, id(i, m), id(i + 1, m)]]);
    }
    TriSurface::new(points, tris)
}

/// A plate of 16 by 16 by 2 in squares of 1: from its middle plane a facet above and one below are equally far.
fn plate() -> TriSurface {
    let mut soup = Vec::new();
    let mut face = |o: Vec3, u: Vec3, v: Vec3, nu: usize, nv: usize| {
        for i in 0..nu {
            for j in 0..nv {
                let at = |i: usize, j: usize| add(o, add(scale(u, i as f64), scale(v, j as f64)));
                let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
                soup.extend([[a, b, c], [a, c, d]]);
            }
        }
    };
    let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    face([0.0; 3], y, x, 16, 16);
    face([0.0, 0.0, 2.0], x, y, 16, 16);
    face([0.0; 3], x, z, 16, 2);
    face([0.0, 16.0, 0.0], z, x, 2, 16);
    face([0.0; 3], z, y, 2, 16);
    face([16.0, 0.0, 0.0], y, z, 16, 2);
    TriSurface::from_soup(&soup, 0.0)
}

/// Turned about (1, 2, 3) by 40 degrees.
fn turned(mut s: TriSurface) -> TriSurface {
    let k = scale([1.0, 2.0, 3.0], 1.0 / 14f64.sqrt());
    let (sin, cos) = 40f64.to_radians().sin_cos();
    for p in &mut s.points {
        *p = add(
            add(scale(*p, cos), scale(cross(k, *p), sin)),
            scale(k, dot(k, *p) * (1.0 - cos)),
        );
    }
    s
}

#[test]
fn v23_the_new_search_finds_what_the_old_one_finds() {
    let mut spheres = icosphere(10.0, 5);
    let mut other = icosphere(6.0, 5);
    other.points.iter_mut().for_each(|p| *p = add(*p, [12.0, -6.0, 12.0]));
    spheres.append(&other);
    let shapes = [
        ("the two spheres of V2", spheres, 211, 8.0),
        ("round bar", bar(10.0, 50.0, 96, 24), 23, 10.0),
        ("plate", plate(), 1, 1.0),
        ("plate, turned", turned(plate()), 1, 1.0),
    ];
    for (what, s, step, start) in shapes {
        let both = Both::of(&s);
        both.walk(step, start);
        // half way through and at the centre itself, where everything ties
        for r in [start, 10.0, 6.0] {
            for t in (0..s.n_tris()).step_by(8 * step) {
                both.ball(s.tri_points(t)[0], t, r);
            }
        }
        for p in [[0.0; 3], [12.0, -6.0, 12.0], [8.0, 8.0, 1.0], [0.0, 0.0, 25.0]] {
            both.nearest(p, f64::INFINITY);
        }
        let [new, old] = both.per_query();
        println!(
            "V23 {what}: {} queries equal to the bit; facets per query {new:.1} new, {old:.1} old",
            both.queries.get()
        );
        assert!(new <= old);
    }
}

#[test]
fn v24_the_facets_measured_grow_slower_than_the_facets() {
    let [small, large] = [4, 5].map(|level| {
        let s = icosphere(10.0, level);
        let both = Both::of(&s);
        for t in (0..s.n_tris()).step_by(s.n_tris() / 100) {
            let [a, b, c] = s.tri_points(t);
            both.ball(scale(add(a, add(b, c)), 1.0 / 3.0), t, 9.99);
        }
        let [new, old] = both.per_query();
        println!(
            "V24 sphere of {} facets: {new:.0} per query new, {old:.0} old",
            s.n_tris()
        );
        [new, old]
    });
    let growth = [large[0] / small[0], large[1] / small[1]];
    println!(
        "V24 four times the facets: new {:.2} times (limit below 3), old {:.2}; new over old {:.3} (limit 0.25)",
        growth[0],
        growth[1],
        large[0] / large[1]
    );
    assert!(growth[0] < 3.0);
    assert!(large[0] <= 0.25 * large[1]);
}

#[test]
fn v25_the_time_per_facet_at_two_sizes() {
    let names = ["sphere".to_string()];
    for level in [4, 5] {
        let s = icosphere(10.0, level);
        // no facet is halved, so there is one surface point for each
        let opt = ShapeOptions {
            spacing: Some(1.0),
            ..Default::default()
        };
        let start = Instant::now();
        let r = shape_report(&s, &names, &opt).unwrap();
        let time = start.elapsed().as_secs_f64();
        assert_eq!(r.points, s.n_tris());
        println!(
            "V25 sphere of {} facets: {time:.2} s, {:.1} microseconds per facet",
            s.n_tris(),
            1e6 * time / s.n_tris() as f64
        );
    }
}
