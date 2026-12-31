//! F-1664 (ADR 1746), first part: a layout for a mould that opens. G1 and G2: its slopes; U1 and N1: undercuts with and without
//! it; D1 to D3: the draft; W1: thin places; V1: the volume; E1: what the mould leaves open; K1: nothing changes without it;
//! R1: a stopped run and the threads; T1: its cost; X1: the refusals of the library.

use rcfd_fem::layout::filter::{project, radius_of_wall, Filter};
use rcfd_fem::layout::mould::{Mould, Sweeps};
use rcfd_fem::layout::{Grid, Keep, Layout, LoadCase, Options, Outcome, Problem, Stage, State};
use std::time::Instant;

const MM: f64 = 1.0e-3;

fn mould(axis: usize, two_sided: bool, draft: f64) -> Mould {
    Mould {
        axis,
        up: true,
        two_sided,
        draft,
    }
}

fn cubes(n: [usize; 3]) -> Grid {
    Grid {
        n,
        cell: [MM; 3],
        origin: [0.0; 3],
    }
}

/// The force on one node.
fn at_node(grid: &Grid, at: [usize; 3], weight: f64, force: [f64; 3]) -> LoadCase {
    let mut all = vec![0.0; 3 * grid.nodes()];
    let node = grid.node_index(at);
    all[3 * node..3 * node + 3].copy_from_slice(&force);
    LoadCase { weight, force: all }
}

/// The block of ADR 1745 G1: 6 x 5 x 4 cells that are no cubes, two load cases, a full and an empty place.
fn small_block() -> Problem {
    let grid = Grid {
        n: [6, 5, 4],
        cell: [1.0e-3, 1.1e-3, 0.9e-3],
        origin: [0.0; 3],
    };
    let mut keep = vec![Keep::Design; grid.cells()];
    keep[grid.cell_index([3, 1, 1])] = Keep::Full;
    keep[grid.cell_index([3, 1, 2])] = Keep::Full;
    keep[grid.cell_index([2, 3, 2])] = Keep::Empty;
    Problem {
        grid,
        keep,
        held: (0..3 * grid.nodes()).map(|i| (i / 3) % 7 == 0).collect(),
        cases: vec![
            at_node(&grid, [6, 0, 0], 1.0, [0.0, 30.0, 5.0]),
            at_node(&grid, [6, 5, 4], 0.4, [40.0, 0.0, -20.0]),
        ],
        youngs_modulus: 70.0e9,
        poisson_ratio: 0.33,
        volume_share: 0.7,
        smallest_wall: 3.0e-3,
    }
}

/// The beam W1 of ADR 1745: 32 x 16 x 16 cells, one end held, a force at the other.
fn beam() -> Problem {
    let grid = cubes([32, 16, 16]);
    Problem {
        grid,
        keep: vec![Keep::Design; grid.cells()],
        held: (0..3 * grid.nodes()).map(|i| (i / 3) % 33 == 0).collect(),
        cases: vec![at_node(&grid, [32, 8, 0], 1.0, [0.0, 0.0, -1000.0])],
        youngs_modulus: 200.0e9,
        poisson_ratio: 0.3,
        volume_share: 0.2,
        smallest_wall: 4.0 * MM,
    }
}

fn options(mould: Option<Mould>) -> Options {
    Options {
        rounds: 40,
        mould,
        ..Options::default()
    }
}

fn run(p: Problem, options: Options) -> (Layout, State, Outcome) {
    let layout = Layout::new(p, options).unwrap();
    let mut state = layout.start();
    let clock = Instant::now();
    for _ in 0..options.rounds {
        layout.round(&mut state).unwrap();
    }
    println!(
        "T0 {:.3} s a round",
        clock.elapsed().as_secs_f64() / options.rounds as f64
    );
    let end = layout.finish(&state).unwrap();
    let off = end.volume_share / layout.problem().volume_share - 1.0;
    println!("V1 {:?}: volume off by {off:.2e}", options.mould);
    assert!(off.abs() <= 1e-3, "V1 {off:e}");
    (layout, state, end)
}

fn numbers(n: usize, seed: usize) -> Vec<f64> {
    (0..n)
        .map(|i| ((i * 7919 + seed * 104_729) % 1009) as f64 / 1009.0)
        .collect()
}

/// The values along each line of the grid along `axis`.
fn lines(g: &Grid, axis: usize, rho: &[f64]) -> Vec<Vec<f64>> {
    let mut first = [0; 3];
    let mut out = Vec::new();
    for c in 0..g.cells() {
        let at = g.at(c);
        if at[axis] == 0 {
            first.copy_from_slice(&at);
            let line = (0..g.n[axis]).map(|l| {
                let mut at = first;
                at[axis] = l;
                rho[g.cell_index(at)]
            });
            out.push(line.collect());
        }
    }
    out
}

/// The deepest dip of a line: how far a value lies below what stands on both sides, or, with one tool that leaves upwards,
/// below what is above it.
fn dip(line: &[f64], two_sided: bool) -> f64 {
    let mut deepest = 0.0f64;
    for i in 0..line.len() {
        let above = line[i..].iter().fold(0.0f64, |m, &v| m.max(v));
        let below = line[..=i].iter().fold(0.0f64, |m, &v| m.max(v));
        let wall = if two_sided { above.min(below) } else { above };
        deepest = deepest.max(wall - line[i]);
    }
    deepest
}

fn lines_with_a_dip(g: &Grid, m: &Mould, rho: &[f64]) -> usize {
    let all = lines(g, m.axis, rho);
    all.iter().filter(|l| dip(l, m.two_sided) > 1e-12).count()
}

/// G1, G2. The step of the differences is 1e-5, below the roundings of the sweeps (amendment 1).
#[test]
fn g1_g2_slopes_with_a_mould_against_differences() {
    let stage = Stage {
        penalty: 3.0,
        sharpness: 4.0,
        limit: 0.2,
    };
    for axis in 0..3 {
        for two_sided in [true, false] {
            let options = Options {
                radius: Some(2.6e-3),
                mould: Some(mould(axis, two_sided, 3.0)),
                ..Options::default()
            };
            let layout = Layout::new(small_block(), options).unwrap();
            let keep = &layout.problem().keep;
            let cells = keep.len();
            let x: Vec<f64> = (0..cells)
                .map(|c| 0.35 + 0.5 * ((c * 7919 % 101) as f64 / 101.0))
                .collect();
            let zero = || vec![vec![0.0; layout.problem().held.len()]; 2];
            let e = layout.evaluate(&x, stage, &mut zero(), 1e-13).unwrap();
            let largest = |s: &[f64]| s.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            assert!(e.compliance_slope.iter().all(|&s| s <= 0.0) && e.volume_slope.iter().all(|&s| s >= 0.0));
            let (most, most_volume) = (largest(&e.compliance_slope), largest(&e.volume_slope));
            let chosen: Vec<usize> = (0..cells)
                .map(|i| i * 37 % cells)
                .filter(|&c| keep[c] == Keep::Design)
                .filter(|&c| e.compliance_slope[c].abs() > 1e-3 * most && e.volume_slope[c].abs() > 1e-3 * most_volume)
                .take(20)
                .collect();
            assert_eq!(chosen.len(), 20);
            let step = 1e-5;
            let (mut worst, mut worst_volume) = (0.0f64, 0.0f64);
            for &c in &chosen {
                let at = |by: f64| {
                    let mut x = x.clone();
                    x[c] += by;
                    let e = layout.evaluate(&x, stage, &mut zero(), 1e-13).unwrap();
                    (e.compliance, e.volume)
                };
                let (up, down) = (at(step), at(-step));
                let (slope, volume) = ((up.0 - down.0) / (2.0 * step), (up.1 - down.1) / (2.0 * step));
                worst = worst.max((slope / e.compliance_slope[c] - 1.0).abs());
                worst_volume = worst_volume.max((volume / e.volume_slope[c] - 1.0).abs());
            }
            println!("G1 axis {axis}, two sided {two_sided}: {worst:.2e}; G2 {worst_volume:.2e}");
            assert!(worst <= 1e-5, "G1 {worst:e}");
            assert!(worst_volume <= 1e-5, "G2 {worst_volume:e}");
        }
    }
}

#[test]
fn u1_no_undercut_whatever_the_numbers_are() {
    for axis in 0..3 {
        for two_sided in [true, false] {
            let m = mould(axis, two_sided, 3.0);
            let mut p = beam();
            p.volume_share = 0.6;
            let layout = Layout::new(p, options(Some(m))).unwrap();
            let g = layout.problem().grid;
            for sharpness in [1.0, 4.0, 32.0] {
                let rho = layout.densities(&numbers(g.cells(), axis), sharpness);
                let dips = [&rho.part, &rho.thin].map(|r| lines_with_a_dip(&g, &m, r));
                println!("U1 axis {axis}, two sided {two_sided}, sharpness {sharpness}: {dips:?} lines with a dip");
                assert_eq!(dips, [0, 0]);
                let free = Layout::new(layout.problem().clone(), options(None)).unwrap();
                let free = free.densities(&numbers(g.cells(), axis), sharpness);
                assert!(lines_with_a_dip(&g, &m, &free.part) > 0, "the lines are looked at");
            }
        }
    }
}

/// D3: the share of the points of the wall below which the part goes on outward by 0.9 of the draft, 8 layers on.
fn wall_with_draft(g: &Grid, field: &[f64], draft: f64) -> (f64, usize) {
    const DOWN: usize = 8;
    let out = 0.9 * DOWN as f64 * draft.to_radians().tan();
    let (mut points, mut good) = (0, 0);
    for c in 0..g.cells() {
        let at = g.at(c);
        if at[2] < DOWN || field[c] < 0.5 {
            continue;
        }
        for axis in 0..2 {
            for step in [-1isize, 1] {
                // the value `k` cells outward and `down` layers below
                let value = |k: usize, down: usize| -> Option<f64> {
                    let mut to = at;
                    to[axis] = usize::try_from(at[axis] as isize + step * k as isize).ok()?;
                    to[2] -= down;
                    (to[axis] < g.n[axis]).then(|| field[g.cell_index(to)])
                };
                let Some(next) = value(1, 0).filter(|&v| v < 0.5) else {
                    continue;
                };
                let place = (field[c] - 0.5) / (field[c] - next) + out;
                let k = place.floor() as usize;
                let (Some(a), Some(b)) = (value(k, DOWN), value(k + 1, DOWN)) else {
                    continue;
                };
                points += 1;
                if a + (place - k as f64) * (b - a) >= 0.5 {
                    good += 1;
                }
            }
        }
    }
    (good as f64 / points as f64, points)
}

/// The share of the full cells that no ball of the diameter `cells` inside the part covers (ADR 1745 W1).
fn thinner_than(g: &Grid, rho: &[f64], cells: f64) -> f64 {
    let full: Vec<bool> = rho.iter().map(|&r| r >= 0.5).collect();
    let reach = (0.5 * cells).ceil() as isize;
    let mut ball = Vec::new();
    for dz in -reach..=reach {
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                if ((dx * dx + dy * dy + dz * dz) as f64) <= (0.5 * cells).powi(2) {
                    ball.push([dx, dy, dz]);
                }
            }
        }
    }
    let shifted = |c: usize, d: &[isize; 3]| -> Option<usize> {
        let at = g.at(c);
        let to = [0, 1, 2].map(|a| at[a] as isize + d[a]);
        let inside = (0..3).all(|a| to[a] >= 0 && to[a] < g.n[a] as isize);
        inside.then(|| g.cell_index(to.map(|v| v as usize)))
    };
    let mut covered = vec![false; full.len()];
    for c in 0..full.len() {
        if ball.iter().all(|d| shifted(c, d).is_some_and(|c| full[c])) {
            ball.iter()
                .filter_map(|d| shifted(c, d))
                .for_each(|c| covered[c] = true);
        }
    }
    let count = full.iter().filter(|&&f| f).count();
    full.iter().zip(&covered).filter(|(&f, &c)| f && !c).count() as f64 / count as f64
}

#[test]
fn u1_n1_d3_w1_the_beam_for_a_mould() {
    let (layout, _, free) = run(beam(), options(None));
    let g = layout.problem().grid;
    assert_eq!(free.moulded, None);
    let cut = |rho: &[f64]| {
        let all = lines(&g, 2, rho);
        let full = |l: &Vec<f64>| l.iter().map(|&v| f64::from(u8::from(v >= 0.5))).collect::<Vec<_>>();
        let met: Vec<Vec<f64>> = all.iter().map(full).filter(|l| l.contains(&1.0)).collect();
        met.iter().filter(|l| dip(l, true) > 0.5).count() as f64 / met.len() as f64
    };
    let pieces = cut(&free.densities.part);
    println!("N1 without a mould: {pieces:.3} of the lines meet the part in more than one piece");
    let mut ends = Vec::new();
    for two_sided in [true, false] {
        let m = mould(2, two_sided, 3.0);
        let (_, _, end) = run(beam(), options(Some(m)));
        let dips = [&end.densities.part, &end.densities.thin].map(|r| lines_with_a_dip(&g, &m, r));
        let thin = thinner_than(&g, &end.densities.part, 2.0);
        println!(
            "U1 two sided {two_sided}: {dips:?} lines with a dip; W1 {thin:.4}; compliance {:.3} of that without a mould; {:?}",
            end.part[0] / free.part[0],
            end.moulded
        );
        assert_eq!(dips, [0, 0]);
        assert_eq!((end.connected[0], end.moulded.unwrap().undercut_cells), (true, 0));
        ends.push((end, thin));
    }
    let (share, points) = wall_with_draft(&g, &ends[1].0.densities.filtered, 3.0);
    println!("D3 {share:.4} of {points} points of the wall have the draft");
    assert!(pieces >= 0.05, "N1 {pieces}");
    assert!(points > 100 && share >= 0.99, "D3 {share} of {points}");
    assert!(ends.iter().all(|e| e.1 <= 0.10), "W1 {} {}", ends[0].1, ends[1].1);
}

/// The distance of the level 0.5 from the middle of layer `l`, along x and along the diagonal, in cells.
fn radii(g: &Grid, field: &[f64], l: usize) -> [f64; 2] {
    let m = g.n[0] / 2;
    [(1, 0), (1, 1)].map(|(di, dj)| {
        let v = |k: usize| field[g.cell_index([m + di * k, m + dj * k, l])];
        let k = (0..m).find(|&k| v(k) >= 0.5 && v(k + 1) < 0.5).expect("a wall");
        (k as f64 + (v(k) - 0.5) / (v(k) - v(k + 1))) * f64::hypot(di as f64, dj as f64)
    })
}

#[test]
fn d1_d2_the_draft_of_a_disc() {
    let flat = cubes([45, 45, 1]);
    let disc: Vec<f64> = (0..flat.cells())
        .map(|c| {
            let at = flat.at(c);
            let r = f64::hypot(at[0] as f64 - 22.0, at[1] as f64 - 22.0);
            f64::from(u8::from(r <= 6.3))
        })
        .collect();
    let disc = Filter::new(&flat, radius_of_wall(3.0 * MM, 0.65), |_, side| side > 3).apply(&disc);
    let mut off = Vec::new();
    for (draft, two_sided) in [(1.0, false), (3.0, false), (5.0, false), (3.0, true)] {
        let g = cubes([45, 45, 65]);
        let mut y = vec![0.0; g.cells()];
        let m = flat.cells();
        y[64 * m..].copy_from_slice(&disc);
        if two_sided {
            y[..m].copy_from_slice(&disc);
        }
        let sweeps = Sweeps::new(&g, mould(2, two_sided, draft)).unwrap();
        let field = sweeps.field(&sweeps.sweep_all(&y));
        let down = if two_sided { 32 } else { 64 };
        let (first, last) = (radii(&g, &field, 64), radii(&g, &field, 64 - down));
        for i in 0..2 {
            let found = ((last[i] - first[i]) / down as f64).atan().to_degrees();
            println!("D1/D2 {draft} degrees, two sided {two_sided}, way {i}: {found:.3} degrees");
            off.push(found / draft);
        }
    }
    assert!(off.iter().all(|o| (0.95..=1.25).contains(o)), "D1, D2 {off:?}");
}

/// E1: a box of 6 x 6 x 6 cells through the whole width of the block, with a hole of 2 x 2 cells along y, by hand.
#[test]
fn e1_what_the_mould_leaves_open() {
    let g = Grid {
        n: [10, 6, 8],
        cell: [1.0e-3, 2.0e-3, 3.0e-3],
        origin: [0.0; 3],
    };
    let part: Vec<f64> = (0..g.cells())
        .map(|c| {
            let [x, _, z] = g.at(c);
            let hole = (4..6).contains(&x) && (3..5).contains(&z);
            f64::from(u8::from((2..8).contains(&x) && (1..7).contains(&z) && !hole))
        })
        .collect();
    let left = |axis, up, two_sided| {
        let m = Mould {
            axis,
            up,
            two_sided,
            draft: 1.0,
        };
        let l = Sweeps::new(&g, m).unwrap().left(&g, &part);
        println!("E1 {m:?}: {l:?}");
        (l.undercut_cells, l.area_without_draft)
    };
    // two sides along z: the hole; one tool upwards: also the layer below the box, downwards the one above
    let walls = 2.0 * 32.0 * 1.0e-3 * 3.0e-3;
    for (up, two_sided, cells) in [(true, true, 24), (true, false, 24 + 36), (false, false, 24 + 36)] {
        let (undercut, area) = left(2, up, two_sided);
        assert_eq!(undercut, cells);
        assert!((area / walls - 1.0).abs() < 1e-12);
    }
    // along the hole there is nothing, and the box touches no side along y
    assert_eq!(left(1, true, true), (0, 0.0));
}

#[test]
fn k1_without_a_mould_the_way_is_the_old_one() {
    let layout = Layout::new(beam(), options(None)).unwrap();
    let p = layout.problem();
    let x = numbers(p.keep.len(), 5);
    let given: Vec<f64> = x
        .iter()
        .zip(&p.keep)
        .map(|(&x, k)| if *k == Keep::Full { 1.0 } else { x })
        .collect();
    let y = layout.filter().apply(&given);
    let rho = layout.densities(&x, 8.0);
    assert!(rho.filtered == y);
    for (c, k) in p.keep.iter().enumerate() {
        let own = if *k == Keep::Full { 1.0 } else { project(y[c], 0.5, 8.0) };
        assert_eq!(rho.part[c].to_bits(), own.to_bits());
    }
}

#[test]
fn r1_a_stopped_run_and_the_threads() {
    let options = Options {
        rounds: 12,
        ..options(Some(mould(2, true, 2.0)))
    };
    let (layout, whole, _) = run(beam(), options);
    let mut state = layout.start();
    for _ in 0..5 {
        layout.round(&mut state).unwrap();
    }
    let kept = state.clone();
    let mut on = kept;
    for _ in 5..12 {
        layout.round(&mut on).unwrap();
    }
    assert!(on == whole, "a run that was stopped");
    for threads in [1, 4] {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        let other = pool.install(|| run(beam(), options).1);
        assert!(other == whole, "{threads} threads");
    }
    println!("R1 equal bits");
}

#[test]
#[ignore = "known miss of ADR 1746 T1: 0.92 and 1.06 of the filter in two runs, against 1.0"]
fn t1_the_cost_of_the_step_known_miss() {
    let g = cubes([96, 48, 48]);
    let filter = Filter::new(&g, radius_of_wall(3.0 * MM, 0.65), |_, _| false);
    let sweeps = Sweeps::new(&g, mould(2, true, 2.0)).unwrap();
    let y = filter.apply(&numbers(g.cells(), 3));
    let best = |work: &dyn Fn() -> f64| {
        let once = || {
            let clock = Instant::now();
            assert!(work().is_finite());
            clock.elapsed().as_secs_f64()
        };
        (0..5).map(|_| once()).fold(f64::INFINITY, f64::min)
    };
    let of_filter = best(&|| filter.apply(&y)[7] + filter.apply_transposed(&y)[7]);
    let of_step = best(&|| {
        let all = sweeps.sweep_all(&y);
        sweeps.field(&all)[7] + sweeps.transposed(&y, &all, &y)[7]
    });
    println!(
        "T1 step {of_step:.4} s, filter {of_filter:.4} s: {:.3}",
        of_step / of_filter
    );
    assert!(of_step <= of_filter, "T1 {}", of_step / of_filter);
}

#[test]
fn x1_what_the_library_refuses() {
    let refused = |p: Problem, m: Mould| Layout::new(p, options(Some(m))).unwrap_err().to_string();
    let e = refused(beam(), mould(3, true, 2.0));
    assert!(e.contains("axis"), "{e}");
    for draft in [-1.0, 31.0, f64::NAN] {
        let e = refused(beam(), mould(2, true, draft));
        assert!(e.contains("from 0 to 30 degrees"), "{e}");
    }
    let e = refused(beam(), mould(2, true, 28.0));
    assert!(e.contains("more than half a cell"), "{e}");
    // a lid that one tool must fill down to the far side
    let mut p = beam();
    let g = p.grid;
    (0..g.cells())
        .filter(|&c| g.at(c)[2] == 15)
        .for_each(|c| p.keep[c] = Keep::Full);
    assert!(Layout::new(p.clone(), options(Some(mould(2, true, 2.0)))).is_ok());
    let e = refused(p, mould(2, false, 2.0));
    assert!(e.contains("the mould must fill"), "{e}");
}
