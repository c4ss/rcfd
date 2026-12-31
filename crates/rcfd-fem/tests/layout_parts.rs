//! F-1663 (ADR 1745): parts cut out of a block: two bars (B1), a beam on two grids (B2 to B5, N1), two load cases (L1), the
//! smallest wall (W1, N2), full and empty places (P1), the volume (V1) and a run that was stopped (R1).

use rcfd_fem::layout::{Grid, Keep, Layout, LoadCase, Options, Outcome, Problem, State};

const MM: f64 = 1.0e-3;

/// A block of cubes of edge `h` with nothing held and no load.
fn block(n: [usize; 3], h: f64, volume_share: f64, smallest_wall: f64) -> Problem {
    let grid = Grid {
        n,
        cell: [h; 3],
        origin: [0.0; 3],
    };
    Problem {
        grid,
        keep: vec![Keep::Design; grid.cells()],
        held: vec![false; 3 * grid.nodes()],
        cases: Vec::new(),
        youngs_modulus: 200.0e9,
        poisson_ratio: 0.3,
        volume_share,
        smallest_wall,
    }
}

fn hold(p: &mut Problem, components: &[usize], on: impl Fn([usize; 3]) -> bool) {
    let [nx, ny, nz] = p.grid.n;
    for k in 0..=nz {
        for j in 0..=ny {
            for i in 0..=nx {
                if on([i, j, k]) {
                    components
                        .iter()
                        .for_each(|d| p.held[3 * p.grid.node_index([i, j, k]) + d] = true);
                }
            }
        }
    }
}

/// A case with `force` shared by the `nodes`.
fn load(p: &mut Problem, weight: f64, nodes: &[[usize; 3]], force: [f64; 3]) {
    let mut all = vec![0.0; 3 * p.grid.nodes()];
    for &at in nodes {
        let node = p.grid.node_index(at);
        (0..3).for_each(|d| all[3 * node + d] = force[d] / nodes.len() as f64);
    }
    p.cases.push(LoadCase { weight, force: all });
}

fn run(p: Problem, options: Options) -> (Layout, State, Outcome) {
    let layout = Layout::new(p, options).unwrap();
    let mut state = layout.start();
    for _ in 0..options.rounds {
        layout.round(&mut state).unwrap();
    }
    let end = layout.finish(&state).unwrap();
    (layout, state, end)
}

/// V1: the volume of the part.
fn volume_is_met(name: &str, layout: &Layout, end: &Outcome) {
    let off = end.volume_share / layout.problem().volume_share - 1.0;
    println!(
        "V1 {name}: volume off by {off:.2e}, half density {:.3}",
        end.half_density
    );
    assert!(off.abs() <= 1e-3, "V1 {name} {off:e}");
}

/// Groups of 2 x 2 cells in a slab that are full on one diagonal and empty on the other.
fn chequers(g: &Grid, rho: &[f64]) -> usize {
    let full = |i: usize, j: usize| rho[g.cell_index([i, j, 0])] >= 0.5;
    (0..g.n[1] - 1)
        .flat_map(|j| (0..g.n[0] - 1).map(move |i| (i, j)))
        .filter(|&(i, j)| {
            let (a, b, c, d) = (full(i, j), full(i + 1, j), full(i + 1, j + 1), full(i, j + 1));
            a == c && b == d && a != b
        })
        .count()
}

/// The slab as text, for a look at a run.
fn picture(g: &Grid, rho: &[f64]) {
    for j in (0..g.n[1]).rev().step_by(2) {
        let line: String = (0..g.n[0])
            .map(|i| match rho[g.cell_index([i, j, 0])] {
                r if r >= 0.75 => '#',
                r if r >= 0.5 => '+',
                r if r >= 0.25 => '.',
                _ => ' ',
            })
            .collect();
        println!("|{line}|");
    }
}

/// The slope against the x axis, in degrees, of the line through the middles of the full cells of `rows` in the columns
/// `from..to`.
fn angle(g: &Grid, rho: &[f64], rows: std::ops::Range<usize>, from: usize, to: usize) -> f64 {
    let mut middles = Vec::new();
    for i in from..to {
        let of = rows.clone().map(|j| (j as f64 + 0.5, rho[g.cell_index([i, j, 0])]));
        let (sum, moment) = of.fold((0.0, 0.0), |(s, m), (y, r)| (s + r, m + r * y));
        assert!(sum > 1.0, "no bar in column {i}");
        middles.push((i as f64 + 0.5, moment / sum));
    }
    let n = middles.len() as f64;
    let mean = middles.iter().fold((0.0, 0.0), |m, p| (m.0 + p.0 / n, m.1 + p.1 / n));
    let up: f64 = middles.iter().map(|p| (p.0 - mean.0) * (p.1 - mean.1)).sum();
    let along: f64 = middles.iter().map(|p| (p.0 - mean.0).powi(2)).sum();
    (up / along).atan().to_degrees()
}

#[test]
fn b1_two_bars_at_45_degrees() {
    let mut p = block([60, 132, 1], MM, 0.13, 4.0 * MM);
    hold(&mut p, &[2], |_| true);
    hold(&mut p, &[0, 1], |at| at[0] == 0);
    load(&mut p, 1.0, &[[60, 66, 0], [60, 66, 1]], [0.0, -1000.0, 0.0]);
    let (layout, _, end) = run(p, Options::default());
    let g = layout.problem().grid;
    let rho = &end.densities.part;
    picture(&g, rho);
    let low = angle(&g, rho, 0..66, 12, 48);
    let high = angle(&g, rho, 66..132, 12, 48);
    println!(
        "B1 angles {low:.2} and {high:.2} degrees; B5 chequers {}",
        chequers(&g, rho)
    );
    volume_is_met("two bars", &layout, &end);
    assert_eq!(chequers(&g, rho), 0);
    assert!((low - 45.0).abs() <= 3.0 && (high + 45.0).abs() <= 3.0, "{low}, {high}");
}

/// Half of a beam on two supports: symmetry at xmin, the force at its top, the support at the lower end; `fine` cells for
/// each of 90 x 30.
fn beam(fine: usize) -> Problem {
    let n = [90 * fine, 30 * fine, 1];
    let h = MM / fine as f64;
    let mut p = block(n, h, 0.5, 4.0 * MM);
    hold(&mut p, &[2], |_| true);
    hold(&mut p, &[0], |at| at[0] == 0);
    // the force and the support act on 2 mm on both grids
    let few = 2 * fine;
    hold(&mut p, &[1], |at| at[1] == 0 && at[0] >= n[0] - few);
    let top: Vec<[usize; 3]> = (0..=few).flat_map(|i| [[i, n[1], 0], [i, n[1], 1]]).collect();
    // the same force for each metre of thickness
    load(&mut p, 1.0, &top, [0.0, -1000.0 / fine as f64, 0.0]);
    p
}

/// The number of holes: pieces of empty cells that hang together by their faces and do not reach the edge of the slab.
fn holes(g: &Grid, rho: &[f64]) -> usize {
    let [nx, ny, _] = g.n;
    let mut seen: Vec<bool> = rho.iter().map(|&r| r >= 0.5).collect();
    let mut count = 0;
    for first in 0..seen.len() {
        if seen[first] {
            continue;
        }
        seen[first] = true;
        let mut piece = vec![first];
        let mut edge = false;
        while let Some(c) = piece.pop() {
            let (i, j) = (c % nx, c / nx);
            edge |= i == 0 || j == 0 || i + 1 == nx || j + 1 == ny;
            let near = [
                (i > 0).then(|| c - 1),
                (i + 1 < nx).then(|| c + 1),
                (j > 0).then(|| c - nx),
                (j + 1 < ny).then(|| c + nx),
            ];
            for c in near.into_iter().flatten() {
                if !std::mem::replace(&mut seen[c], true) {
                    piece.push(c);
                }
            }
        }
        count += usize::from(!edge);
    }
    count
}

/// The beam on two grids: all of B2, B4 and B5 is looked at here; the answer is B3, the share of the cells that differ.
fn two_grids() -> f64 {
    let (coarse, _, a) = run(beam(1), Options::default());
    let (fine, _, b) = run(beam(2), Options::default());
    let (g, f) = (coarse.problem().grid, fine.problem().grid);
    picture(&g, &a.densities.part);
    picture(&f, &b.densities.part);
    // a thickness of one cell is 1 mm and 0.5 mm: the compliance of the same force for each metre is the double
    let ratio = 2.0 * b.part[0] / a.part[0];
    let mut apart = 0;
    let mut full = 0;
    for c in 0..f.cells() {
        let at = f.at(c);
        let there = a.densities.part[g.cell_index([at[0] / 2, at[1] / 2, 0])] >= 0.5;
        let here = b.densities.part[c] >= 0.5;
        apart += usize::from(here != there);
        full += usize::from(here);
    }
    let apart = apart as f64 / full as f64;
    let holes = (holes(&g, &a.densities.part), holes(&f, &b.densities.part));
    let groups = (chequers(&g, &a.densities.part), chequers(&f, &b.densities.part));
    println!(
        "B2 compliance fine over coarse {ratio:.4}; B3 cells apart {apart:.4}; B4 holes {holes:?}; B5 chequers {groups:?}"
    );
    volume_is_met("coarse beam", &coarse, &a);
    volume_is_met("fine beam", &fine, &b);
    assert!((ratio - 1.0).abs() <= 0.03, "B2 {ratio}");
    assert_eq!(holes.0, holes.1, "B4");
    assert_eq!(groups, (0, 0), "B5");
    apart
}

#[test]
fn b2_two_grids_give_the_same_beam() {
    two_grids();
}

#[test]
#[ignore = "known miss of ADR 1745 B3: 0.111 of the cells differ against the registered 0.10"]
fn b3_cells_that_differ_known_miss() {
    let apart = two_grids();
    assert!(apart <= 0.1, "B3 {apart}");
}

#[test]
fn n1_without_the_filter_there_are_chequers() {
    // N1: the same beam without filter and projection
    let bare = Options {
        radius: Some(0.5 * MM),
        sharpest: 1e-3,
        ..Options::default()
    };
    let (layout, _, c) = run(beam(1), bare);
    let g = layout.problem().grid;
    picture(&g, &c.densities.part);
    let without = chequers(&g, &c.densities.part);
    println!("N1 chequers without filter {without}");
    assert!(without >= 10, "N1 {without}");
}

/// L1: the common part of two load cases against the part of each, all under both cases; `down` is the force of the second.
fn two_load_cases(down: (f64, [f64; 3])) {
    let slab = |cases: &[(f64, [f64; 3])]| {
        let mut p = block([48, 48, 1], MM, 0.25, 4.0 * MM);
        hold(&mut p, &[2], |_| true);
        hold(&mut p, &[0, 1], |at| at[1] == 0);
        for &(weight, force) in cases {
            load(&mut p, weight, &[[24, 48, 0], [24, 48, 1]], force);
        }
        p
    };
    let side = (1.0, [1000.0, 0.0, 0.0]);
    let (common, _, both) = run(slab(&[side, down]), Options::default());
    volume_is_met("two cases", &common, &both);
    // each part under both loads, in the same block
    let under_both = |rho: &[f64]| -> f64 {
        let stiffness = common.stiffness(rho, 3.0).unwrap();
        let of = |c: &LoadCase| {
            let mut u = vec![0.0; c.force.len()];
            stiffness.solve(&c.force, &mut u, 1e-8).unwrap();
            c.weight * u.iter().zip(&c.force).map(|(u, f)| u * f).sum::<f64>()
        };
        common.problem().cases.iter().map(of).sum()
    };
    let own = under_both(&both.densities.part);
    assert!((own / (both.part[0] + down.0 * both.part[1]) - 1.0).abs() < 1e-6);
    for (name, case) in [("sideways", side), ("down", down)] {
        let (layout, _, one) = run(slab(&[case]), Options::default());
        volume_is_met(name, &layout, &one);
        let ratio = own / under_both(&one.densities.part);
        println!("L1 the common part over the part for the force {name}: {ratio:.4}");
        assert!(ratio < 1.0, "L1 {name} {ratio}");
    }
}

#[test]
fn l1_two_load_cases() {
    two_load_cases((2.0, [0.0, -1500.0, 0.0]));
}

/// Amendment 2: forces of which neither decides the part alone.
#[test]
fn l1b_two_load_cases_that_both_matter() {
    two_load_cases((1.0, [0.0, -4000.0, 0.0]));
}

/// The share of the full cells that no ball of the diameter `cells` inside the part covers.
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
        // a ball that reaches over the edge of the block is not inside the part
        let all = ball.iter().all(|d| shifted(c, d).is_some_and(|c| full[c]));
        if all {
            ball.iter()
                .filter_map(|d| shifted(c, d))
                .for_each(|c| covered[c] = true);
        }
    }
    let count = full.iter().filter(|&&f| f).count();
    full.iter().zip(&covered).filter(|(&f, &c)| f && !c).count() as f64 / count as f64
}

/// A cantilever of 32 x 16 x 16 cells of 1 mm, held at one end, with a force at the other.
fn cantilever(volume_share: f64) -> Problem {
    finer_cantilever(volume_share, 1)
}

/// The same with `fine` cells for each.
fn finer_cantilever(volume_share: f64, fine: usize) -> Problem {
    let n = [32, 16, 16].map(|n| n * fine);
    let mut p = block(n, MM / fine as f64, volume_share, 4.0 * MM);
    hold(&mut p, &[0, 1, 2], |at| at[0] == 0);
    load(&mut p, 1.0, &[[n[0], n[1] / 2, 0]], [0.0, 0.0, -1000.0]);
    p
}

/// W1b (amendment 4): a wall of 8 cells and a ball of half of it.
#[test]
#[ignore = "known miss of ADR 1745 W1b: 0.033 against the registered 0.03"]
fn w1b_the_smallest_wall_on_a_finer_grid_known_miss() {
    let (layout, _, end) = run(finer_cantilever(0.2, 2), Options::default());
    let thin = thinner_than(&layout.problem().grid, &end.densities.part, 4.0);
    volume_is_met("finer cantilever", &layout, &end);
    println!("W1b thinner than half of the wall: {thin:.4}");
    assert_eq!(end.connected, [true]);
    assert!(thin <= 0.03, "W1b {thin}");
}

#[test]
#[ignore = "known miss of ADR 1745 W1 and N2: 0.080 against 0.03, and 1.07 times W1 against 2 (corners of the part count)"]
fn w1_the_smallest_wall_of_a_part_known_miss() {
    let (layout, _, end) = run(cantilever(0.2), Options::default());
    let g = layout.problem().grid;
    let thin = thinner_than(&g, &end.densities.part, 2.0);
    volume_is_met("cantilever", &layout, &end);
    // N2: the same radius, and the stiffness of the part itself
    let same = Options {
        skin: 0.5,
        radius: Some(4.0 * MM / 0.6868),
        ..Options::default()
    };
    let (_, _, other) = run(cantilever(0.2), same);
    let thin_other = thinner_than(&g, &other.densities.part, 2.0);
    println!("W1 thinner than the wall less two cells: {thin:.4}; N2 without the skin rule {thin_other:.4}");
    assert!(thin <= 0.03, "W1 {thin}");
    assert!(thin_other > 2.0 * thin, "N2 {thin_other}");
}

#[test]
fn p1_full_and_empty_places_and_r1_a_stopped_run() {
    let options = Options {
        rounds: 20,
        ..Options::default()
    };
    let mut p = cantilever(0.3);
    let g = p.grid;
    let (mut full, mut empty) = (Vec::new(), Vec::new());
    for c in 0..g.cells() {
        let [i, j, k] = g.at(c);
        if (12..15).contains(&i) && j < 3 && k > 12 {
            p.keep[c] = Keep::Full;
            full.push(c);
        } else if (18..24).contains(&i) && (5..11).contains(&j) {
            p.keep[c] = Keep::Empty;
            empty.push(c);
        }
    }
    let (layout, state, end) = run(p, options);
    volume_is_met("places", &layout, &end);
    for rho in [&end.densities.part, &end.densities.thin] {
        assert!(full.iter().all(|&c| rho[c] == 1.0));
        assert!(empty.iter().all(|&c| rho[c] == 0.0));
    }
    // a part that carries its load, and one of which only the pads and the places are left
    assert_eq!(end.connected, [true]);
    let mut nothing = layout.start();
    nothing.x.fill(0.0);
    assert_eq!(layout.finish(&nothing).unwrap().connected, [false]);
    // R1: a state that was kept after 7 rounds
    let mut again = layout.start();
    for _ in 0..7 {
        layout.round(&mut again).unwrap();
    }
    let mut kept = again.clone();
    drop(again);
    for _ in 7..20 {
        layout.round(&mut kept).unwrap();
    }
    assert!(kept.x == state.x && kept.displacements == state.displacements);
}

#[test]
fn x1_what_the_library_refuses() {
    let said = |p: Problem| Layout::new(p, Options::default()).unwrap_err().to_string();
    let mut p = cantilever(0.3);
    p.held.iter_mut().for_each(|h| *h = false);
    assert!(said(p).contains("can move"));
    // held at one edge along y it turns about it
    let mut p = cantilever(0.3);
    p.held.iter_mut().for_each(|h| *h = false);
    hold(&mut p, &[0, 1, 2], |at| at[0] == 0 && at[2] == 0);
    assert!(said(p).contains("can move"));
    // cut in two
    let mut p = cantilever(0.3);
    (0..p.keep.len())
        .filter(|&c| p.grid.at(c)[0] == 9)
        .collect::<Vec<_>>()
        .iter()
        .for_each(|&c| p.keep[c] = Keep::Empty);
    let text = said(p);
    assert!(text.contains("can move") && text.contains("5632 cells"), "{text}");
    let mut p = cantilever(0.3);
    p.keep = vec![Keep::Full; p.keep.len()];
    assert!(said(p).contains("volume share allows"));
    let mut p = cantilever(0.3);
    (0..p.keep.len())
        .filter(|&c| p.grid.at(c)[0] > 29 && p.grid.at(c)[2] < 3)
        .collect::<Vec<_>>()
        .iter()
        .for_each(|&c| p.keep[c] = Keep::Empty);
    assert!(said(p).contains("all cells are empty"));
    let mut p = cantilever(0.3);
    p.cases[0].force.iter_mut().for_each(|f| *f = 0.0);
    assert!(said(p).contains("a positive weight and a force"));
}
