//! F-1237 (ADR 1449): a long edge on a box-edge line whose midpoint split a nearby point prevents. U: the absorbing and the shifted
//! split on made meshes. H: the held-out boxes, the remesher alone. Limits as registered in ADR 1449 before this file existed.

use rcfd_core::vec3::{norm, sub, Vec3};
use rcfd_mesh::remesh::{box_planes, remap, RemeshSettings, TetRemesher};
use rcfd_mesh::surface::box_surface;
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use std::collections::BTreeSet;
use std::f64::consts::PI;

/// Steps in a row that a rim edge may be longer than `l_max` (ADR 1449 c1).
const STREAK: usize = 50;

/// The points `p` lies on the planes of, as a bit mask.
fn planes_of(r: &TetRemesher, p: Vec3) -> u32 {
    let on = |(k, q): (usize, &rcfd_mesh::remesh::AxisPlane)| u32::from(p[q.axis] == q.value) << k;
    r.planes().iter().enumerate().map(on).sum()
}

/// The edges on two planes longer than `l_max`: the planes and the two ends.
fn long_rim(r: &TetRemesher) -> Vec<(u32, [Vec3; 2])> {
    let p = r.points();
    let mut edges = BTreeSet::new();
    for c in r.cells() {
        for i in 0..4 {
            for j in 0..i {
                edges.insert((c[i].min(c[j]), c[i].max(c[j])));
            }
        }
    }
    edges
        .into_iter()
        .filter(|&(a, b)| norm(sub(p[a], p[b])) > r.settings().l_max)
        .map(|(a, b)| (planes_of(r, p[a]) & planes_of(r, p[b]), [p[a], p[b]]))
        .filter(|e| e.0.count_ones() == 2)
        .collect()
}

/// The longest streak of a long rim edge over the steps.
#[derive(Default)]
struct Streaks {
    live: Vec<(u32, [Vec3; 2], usize)>,
    longest: usize,
}

impl Streaks {
    fn step(&mut self, r: &TetRemesher) {
        let near = 0.5 * r.settings().l_min;
        let next = long_rim(r).into_iter().map(|(line, e)| {
            // the coordinate along the line is the one in which the ends differ
            let along = (0..3).find(|&d| e[0][d] != e[1][d]).unwrap();
            let at = |e: &[Vec3; 2]| (e[0][along].min(e[1][along]), e[0][along].max(e[1][along]));
            let same = |o: &&(u32, [Vec3; 2], usize)| {
                let (x, y) = (at(&o.1), at(&e));
                o.0 == line && (x.0 - y.0).abs() < near && (x.1 - y.1).abs() < near
            };
            (line, e, self.live.iter().find(same).map_or(1, |o| o.2 + 1))
        });
        let next: Vec<_> = next.collect();
        self.longest = next.iter().map(|e| e.2).fold(self.longest, usize::max);
        self.live = next;
    }
}

fn settings(absorbing: bool, made: bool, h0: f64) -> RemeshSettings {
    RemeshSettings {
        absorbing_split: absorbing,
        collapse_made_edges: made,
        ..RemeshSettings::for_size(h0)
    }
}

/// A box `[0, w] x [0, 0.03] x [0, 0.1]`: its eight corners, the midpoints of its long edges but the one on `x = w, y = 0`, the
/// interior point `c` and, if given, a point `v` on the side `y = 0`. The cells are the cone of `c` over the surface, so the edge
/// without a midpoint is the only one longer than `l_max` = 0.07.
fn made_box(w: f64, c: Vec3, v: Option<Vec3>, s: RemeshSettings) -> TetRemesher {
    let hi = [w, 0.03, 0.1];
    let mut points: Vec<Vec3> = (0..8)
        .map(|i| [0, 1, 2].map(|d| if i >> d & 1 == 1 { hi[d] } else { 0.0 }))
        .collect();
    // 8, 9, 10: the midpoints of the edges 0-4, 2-6 and 3-7; 11: `c`; 12: `v`
    points.extend([[0.0, 0.0, 0.05], [0.0, 0.03, 0.05], [w, 0.03, 0.05], c]);
    let mut surface = vec![[0, 1, 2], [1, 2, 3], [4, 5, 6], [5, 6, 7]];
    surface.extend([[0, 2, 8], [8, 2, 9], [8, 9, 4], [4, 9, 6]]);
    surface.extend([[2, 3, 9], [9, 3, 10], [9, 10, 6], [6, 10, 7]]);
    surface.extend([[1, 5, 10], [1, 3, 10], [5, 7, 10]]);
    match v {
        None => surface.extend([[1, 5, 8], [0, 1, 8], [4, 5, 8]]),
        Some(v) => {
            points.push(v);
            surface.extend([[0, 1, 12], [1, 5, 12], [5, 4, 12], [4, 8, 12], [8, 0, 12]]);
        }
    }
    let cells = surface.iter().map(|t| {
        let mut c = [t[0], t[1], t[2], 11];
        if volume(&points, &c) < 0.0 {
            c.swap(0, 1);
        }
        c
    });
    let cells = cells.collect();
    TetRemesher::new(points, cells, box_planes([0.0; 3], hi), s).unwrap()
}

fn volume(p: &[Vec3], c: &[usize; 4]) -> f64 {
    let [a, b, d] = [1, 2, 3].map(|i| sub(p[c[i]], p[c[0]]));
    rcfd_core::vec3::dot(a, rcfd_core::vec3::cross(b, d)) / 6.0
}

fn volumes(r: &TetRemesher) -> Vec<f64> {
    r.cells().iter().map(|c| volume(r.points(), c)).collect()
}

/// One pass without its improvement step; the splits, and the largest relative error of the volume and of a field's total.
fn split_once(w: f64, c: Vec3, v: Option<Vec3>, absorbing: bool) -> (TetRemesher, usize, f64) {
    let s = RemeshSettings {
        q_good: 0.0,
        max_passes: 1,
        ..settings(absorbing, false, 0.035)
    };
    let mut r = made_box(w, c, v, s);
    assert_eq!(long_rim(&r).len(), 1);
    let before = volumes(&r);
    let Some(ch) = r.event().unwrap() else {
        return (r, 0, 0.0);
    };
    let after = volumes(&r);
    let u: Vec<[f64; 1]> = (0..before.len()).map(|i| [1.0 + i as f64]).collect();
    let u1 = remap(&ch, &u, &before, &after);
    let total = |u: &[[f64; 1]], v: &[f64]| u.iter().zip(v).map(|(u, v)| u[0] * v).sum::<f64>();
    let (a, b) = (total(&u, &before), total(&u1, &after));
    let volume = (after.iter().sum::<f64>() / (w * 0.03 * 0.1) - 1.0).abs();
    (r, ch.ops.splits, volume.max((a - b).abs() / a))
}

#[test]
fn u_a_point_beside_the_midpoint_is_absorbed_or_kept_clear_of() {
    let mut ok = true;
    // on the side y = 0, 0.004 from the line: absorbed. The midpoint of the opposite line, 0.0155 away, cannot be: kept clear of
    let beside = [0.026, 0.0, 0.05];
    for (what, w, c, v, points) in [
        ("absorbed", 0.03, [0.013, 0.018, 0.05], Some(beside), 13),
        ("clear of", 0.0155, [0.0078, 0.015, 0.06], None, 13),
    ] {
        let (off, none, _) = split_once(w, c, v, false);
        let (on, splits, carried) = split_once(w, c, v, true);
        println!(
            "U {what}: midpoint only {none} splits, {} long; absorbing {splits} splits, {} long, {} points ({points}), {} cells, \
             mean ratio {:.3} to {:.3}, carried {carried:.1e} (1e-13)",
            long_rim(&off).len(),
            long_rim(&on).len(),
            on.points().len(),
            on.cells().len(),
            off.min_quality(),
            on.min_quality()
        );
        ok &= none == 0 && long_rim(&off).len() == 1 && splits == 1 && long_rim(&on).is_empty();
        ok &= on.points().len() == points && !on.points().contains(&beside) && carried <= 1e-13;
    }
    assert!(ok);
}

/// U-Q of ADR 1449 (amendment 2): one pass without improvement, from every state of a run that keeps its long rim edges.
#[test]
fn u_the_quality_rule_holds_for_the_new_splits() {
    let (hi, h0) = ([1.0, 0.1, 0.1], 0.035);
    let opt = TetOptions {
        size: Some(h0),
        quality_sweeps: 3,
        ..TetOptions::default()
    };
    let tm = tetrahedralize(&box_surface([0.0; 3], hi, [20, 2, 2]), &opt).unwrap();
    let planes = box_planes([0.0; 3], hi);
    let mut r = TetRemesher::from_tet_mesh(&tm, planes, settings(false, true, h0)).unwrap();
    let (mut looked, mut split, mut worst) = (0, 0, f64::INFINITY);
    for i in 1..=7600 {
        let x = 1.0 - 0.3 * (1.0 - (PI * i as f64 / 7600.0).cos());
        r.move_plane_with_band(1, x, 2.0 * h0).unwrap();
        if !long_rim(&r).is_empty() {
            let pass = |absorbing: bool| {
                let s = RemeshSettings {
                    q_good: 0.0,
                    max_passes: 1,
                    ..settings(absorbing, true, h0)
                };
                let (p, c) = (r.points().to_vec(), r.cells().to_vec());
                let mut one = TetRemesher::new(p, c, r.planes().to_vec(), s).unwrap();
                let splits = one.event().unwrap().map_or(0, |ch| ch.ops.splits);
                (splits, one.min_quality())
            };
            let (on, q) = pass(true);
            looked += 1;
            split += usize::from(on > pass(false).0);
            worst = worst.min(q - r.min_quality().min(0.25));
        }
        r.remesh().unwrap();
    }
    println!("U-Q: {looked} passes, {split} with a new split (5), smallest margin over min(0.25, before) {worst:.4} (-1e-12)");
    assert!(split >= 5 && worst >= -1e-12);
}

/// The piston of a box in 7600 equal steps to full compression: the longest streak and the smallest mean ratio.
fn piston(hi: Vec3, n: [usize; 3], h0: f64, s: RemeshSettings) -> (usize, f64) {
    let opt = TetOptions {
        size: Some(h0),
        quality_sweeps: 3,
        ..TetOptions::default()
    };
    let tm = tetrahedralize(&box_surface([0.0; 3], hi, n), &opt).unwrap();
    let mut r = TetRemesher::from_tet_mesh(&tm, box_planes([0.0; 3], hi), s).unwrap();
    let mut streaks = Streaks::default();
    let mut q = r.min_quality();
    let stroke = if hi[0] == 0.8 { 0.24 } else { 0.3 };
    for i in 1..=7600 {
        let x = hi[0] - stroke * (1.0 - (PI * i as f64 / 7600.0).cos());
        r.move_plane_with_band(1, x, 2.0 * h0).unwrap();
        q = q.min(r.min_quality());
        r.remesh().unwrap();
        q = q.min(r.min_quality());
        streaks.step(&r);
    }
    (streaks.longest, q)
}

#[test]
fn h_the_held_out_boxes() {
    let mut ok = true;
    for (id, hi, n, h0) in [
        ("HO1", [1.0, 0.12, 0.08], [20, 3, 2], 0.035),
        ("HO2", [0.8, 0.1, 0.12], [16, 2, 3], 0.035),
        ("HO3", [1.0, 0.1, 0.1], [20, 2, 2], 0.045),
    ] {
        for made in [false, true] {
            let before = piston(hi, n, h0, settings(false, made, h0));
            let (streak, q) = piston(hi, n, h0, settings(true, made, h0));
            let met = streak <= STREAK && q >= 0.2;
            println!(
                "{id}, made edges {made}: streak {streak} ({STREAK}), mean ratio {q:.4} (0.2); without the key {} and {:.4} -> {}",
                before.0,
                before.1,
                if met { "met" } else { "MISSED" }
            );
            ok &= met;
        }
    }
    assert!(ok);
}
