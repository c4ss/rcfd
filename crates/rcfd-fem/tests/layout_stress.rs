//! F-1664 (ADR 1746, amendment 8), step P3 of the study of a stress limit: the slopes of the compliance with the norm of the
//! stresses against central differences.

use rcfd_fem::layout::{Grid, Keep, Layout, LoadCase, Options, Problem, Stage};

/// 8 x 6 x 6 cells that are no cubes, held at one end, with two load cases.
fn block() -> Problem {
    let grid = Grid {
        n: [8, 6, 6],
        cell: [1.0e-3, 1.1e-3, 0.9e-3],
        origin: [0.0; 3],
    };
    let case = |at: [usize; 3], weight: f64, by: [f64; 3]| {
        let mut force = vec![0.0; 3 * grid.nodes()];
        let node = grid.node_index(at);
        force[3 * node..3 * node + 3].copy_from_slice(&by);
        LoadCase { weight, force }
    };
    let mut keep = vec![Keep::Design; grid.cells()];
    keep[grid.cell_index([3, 1, 1])] = Keep::Full;
    keep[grid.cell_index([2, 3, 2])] = Keep::Empty;
    Problem {
        grid,
        keep,
        held: (0..3 * grid.nodes()).map(|i| (i / 3) % 9 == 0).collect(),
        cases: vec![
            case([8, 0, 0], 1.0, [0.0, 30.0, 5.0]),
            case([8, 6, 6], 0.4, [40.0, 0.0, -20.0]),
        ],
        youngs_modulus: 70.0e9,
        poisson_ratio: 0.33,
        volume_share: 0.7,
        smallest_wall: 3.0e-3,
    }
}

#[test]
fn p3_slopes_with_the_stress_against_differences() {
    let stage = Stage {
        penalty: 3.0,
        sharpness: 4.0,
        limit: 0.2,
    };
    let options = Options {
        radius: Some(2.6e-3),
        ..Options::default()
    };
    let layout = Layout::new(block(), options).unwrap().with_stress(1.0).unwrap();
    let (cells, keep) = (layout.problem().keep.len(), &layout.problem().keep);
    let at = |x: &[f64]| {
        let mut u = vec![vec![0.0; layout.problem().held.len()]; layout.solves()];
        layout.evaluate(x, stage, &mut u, 1e-13).unwrap()
    };
    let x: Vec<f64> = (0..cells)
        .map(|c| 0.35 + 0.5 * ((c * 7919 % 101) as f64 / 101.0))
        .collect();
    let e = at(&x);
    println!("P3 stress over compliance {:.3}", e.stress[1] / e.compliance);
    assert!((0.05..20.0).contains(&(e.stress[1] / e.compliance)));
    let slope: Vec<f64> = (0..cells).map(|c| e.compliance_slope[c] + e.stress_slope[c]).collect();
    let largest = slope.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let chosen: Vec<usize> = (0..cells)
        .map(|i| i * 37 % cells)
        .filter(|&c| keep[c] == Keep::Design && slope[c].abs() > 1e-2 * largest)
        .take(20)
        .collect();
    assert_eq!(chosen.len(), 20);
    let step = 1e-4;
    let mut worst = 0.0f64;
    for &c in &chosen {
        let moved = |by: f64| {
            let mut x = x.clone();
            x[c] += by;
            let e = at(&x);
            e.compliance + e.stress[1]
        };
        let near = moved(step) - moved(-step);
        let far = moved(2.0 * step) - moved(-2.0 * step);
        worst = worst.max(((8.0 * near - far) / (12.0 * step) / slope[c] - 1.0).abs());
    }
    println!("P3 slopes: {worst:.2e}");
    assert!(worst <= 1e-5, "P3 {worst:e}");
}
