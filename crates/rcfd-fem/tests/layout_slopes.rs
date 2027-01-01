//! F-1663 (ADR 1745): G1 and G2, the slopes of the compliance and the volume against central differences.

use rcfd_fem::layout::{Grid, Keep, Layout, LoadCase, Options, Problem, Stage};

/// 6 x 5 x 4 cells of 1 mm x 1.1 mm x 0.9 mm, one end held, two load cases, a full and an empty place.
fn block() -> Problem {
    let grid = Grid {
        n: [6, 5, 4],
        cell: [1.0e-3, 1.1e-3, 0.9e-3],
        origin: [0.0; 3],
    };
    let mut keep = vec![Keep::Design; grid.cells()];
    keep[grid.cell_index([3, 1, 1])] = Keep::Full;
    keep[grid.cell_index([3, 1, 2])] = Keep::Full;
    keep[grid.cell_index([2, 3, 2])] = Keep::Empty;
    let held = (0..3 * grid.nodes()).map(|i| (i / 3) % 7 == 0).collect();
    let case = |at: [usize; 3], force: [f64; 3], weight: f64| {
        let mut all = vec![0.0; 3 * grid.nodes()];
        let node = grid.node_index(at);
        all[3 * node..3 * node + 3].copy_from_slice(&force);
        LoadCase { weight, force: all }
    };
    Problem {
        grid,
        keep,
        held,
        cases: vec![
            case([6, 0, 0], [0.0, 30.0, 5.0], 1.0),
            case([6, 5, 4], [40.0, 0.0, -20.0], 0.4),
        ],
        youngs_modulus: 70.0e9,
        poisson_ratio: 0.33,
        volume_share: 0.4,
        smallest_wall: 3.0e-3,
    }
}

const STAGE: Stage = Stage {
    penalty: 3.0,
    sharpness: 4.0,
    limit: 0.2,
};

#[test]
fn slopes_of_compliance_and_volume_against_differences() {
    let options = Options {
        radius: Some(2.6e-3),
        ..Options::default()
    };
    let layout = Layout::new(block(), options).unwrap();
    let cells = layout.problem().keep.len();
    let x: Vec<f64> = (0..cells)
        .map(|c| 0.35 + 0.5 * ((c * 7919 % 101) as f64 / 101.0))
        .collect();
    let zero = || vec![vec![0.0; layout.problem().held.len()]; 2];
    let at = |x: &[f64]| {
        let e = layout.evaluate(x, STAGE, &mut zero(), 1e-13).unwrap();
        (e.compliance, e.volume)
    };
    let e = layout.evaluate(&x, STAGE, &mut zero(), 1e-13).unwrap();
    let largest = e.compliance_slope.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let keep = &layout.problem().keep;
    let chosen: Vec<usize> = (0..cells)
        .map(|i| i * 37 % cells)
        .filter(|&c| keep[c] == Keep::Design && e.compliance_slope[c].abs() > 1e-3 * largest)
        .take(20)
        .collect();
    assert_eq!(chosen.len(), 20);
    let step = 1e-4;
    let (mut worst, mut worst_volume) = (0.0f64, 0.0f64);
    for &c in &chosen {
        let moved = |by: f64| {
            let mut x = x.clone();
            x[c] += by;
            at(&x)
        };
        let (up, down) = (moved(step), moved(-step));
        let slope = (up.0 - down.0) / (2.0 * step);
        let volume = (up.1 - down.1) / (2.0 * step);
        worst = worst.max((slope / e.compliance_slope[c] - 1.0).abs());
        worst_volume = worst_volume.max((volume / e.volume_slope[c] - 1.0).abs());
    }
    println!("G1 slope of the compliance: {worst:.2e}; G2 of the volume: {worst_volume:.2e}");
    assert!(worst <= 1e-5, "G1 {worst:e}");
    assert!(worst_volume <= 1e-5, "G2 {worst_volume:e}");
    for c in (0..cells).filter(|&c| keep[c] != Keep::Design) {
        assert_eq!((e.compliance_slope[c], e.volume_slope[c]), (0.0, 0.0));
    }
}
