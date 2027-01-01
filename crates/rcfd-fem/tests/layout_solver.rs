//! F-1663 (ADR 1745): the solver of the grid against the library's own matrix and direct solve (K1), the symmetry of its
//! cycle (K2), its iterations on a finer grid (K3), and the bits with one and with four threads (R2).

use rcfd_fem::assemble::stiffness;
use rcfd_fem::builders::hex_box;
use rcfd_fem::layout::{Grid, Keep, Layout, LoadCase, Options, Problem, State};
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{BlockProperty, Constraint, Load, Material, SolidFormulation, SolidModel};

const E: f64 = 200.0e9;
const NU: f64 = 0.3;

/// A block held at xmin with a force on the edge x = max, z = 0.
fn cantilever(n: [usize; 3], length: f64) -> Problem {
    let h = length / n[0] as f64;
    let grid = Grid {
        n,
        cell: [h; 3],
        origin: [0.0; 3],
    };
    let held = (0..3 * grid.nodes()).map(|i| (i / 3) % (n[0] + 1) == 0).collect();
    let mut force = vec![0.0; 3 * grid.nodes()];
    for j in 0..=n[1] {
        force[3 * grid.node_index([n[0], j, 0]) + 2] = -1000.0 / (n[1] + 1) as f64;
    }
    Problem {
        grid,
        keep: vec![Keep::Design; grid.cells()],
        held,
        cases: vec![LoadCase { weight: 1.0, force }],
        youngs_modulus: E,
        poisson_ratio: NU,
        volume_share: 0.3,
        smallest_wall: 4.0 * h,
    }
}

fn density(c: usize) -> f64 {
    [1.0, 0.02, 0.5, 0.0, 0.8][c * 7 % 5]
}

#[test]
fn k1_the_library_s_matrix_and_direct_solve() {
    let n = [9, 5, 6];
    let mut problem = cantilever(n, 0.09);
    let g = problem.grid;
    let empty = g.cell_index([4, 2, 2]);
    problem.keep[empty] = Keep::Empty;
    let layout = Layout::new(problem, Options::default()).unwrap();
    let rho: Vec<f64> = (0..g.cells()).map(density).collect();
    let own = layout.stiffness(&rho, 3.0).unwrap();

    let lengths = [0, 1, 2].map(|a| n[a] as f64 * g.cell[a]);
    let mut mesh = hex_box([0.0; 3], lengths, n).unwrap();
    mesh.set_block_property(0, BlockProperty::solid(SolidFormulation::Incompatible))
        .unwrap();
    for c in 0..g.cells() {
        mesh.add_element_set(&format!("c{c}"), vec![c]).unwrap();
    }
    let mut model = SolidModel::new(mesh);
    for (c, r) in rho.iter().enumerate() {
        // the empty cell has no stiffness in the grid; 1e-13 of it here, for the direct solve
        let factor = if c == empty {
            1e-13
        } else {
            1e-6 + r.powi(3) * (1.0 - 1e-6)
        };
        let material = Material::isotropic_elastic(factor * E, NU, 0.0, 0.0).unwrap();
        model.add_material(&format!("c{c}"), material).unwrap();
    }
    for d in 0..3 {
        model.add_constraint(Constraint::displacement("xmin", d, 0.0)).unwrap();
    }
    let force = &layout.problem().cases[0].force;
    let loads = (0..g.nodes())
        .filter(|&i| force[3 * i + 2] != 0.0)
        .map(|i| (i, [0.0, 0.0, force[3 * i + 2]]));
    model.add_load(Load::nodal_forces(loads.collect())).unwrap();

    let x: Vec<f64> = (0..3 * g.nodes())
        .map(|i| if own.out()[i] { 0.0 } else { (i * 31 % 17) as f64 - 8.0 })
        .collect();
    let mut theirs = vec![0.0; x.len()];
    stiffness(&model).unwrap().matvec(&x, &mut theirs);
    theirs.iter_mut().zip(own.out()).for_each(|(y, &out)| {
        if out {
            *y = 0.0
        }
    });
    let ours = own.apply(&x);
    let largest = theirs.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let off = ours.iter().zip(&theirs).fold(0.0f64, |m, (a, b)| m.max((a - b).abs())) / largest;

    let mut u = vec![0.0; x.len()];
    let solved = own.solve(force, &mut u, 1e-10).unwrap();
    let compliance: f64 = u.iter().zip(force).map(|(u, f)| u * f).sum();
    let direct = solve_static(&model, &StaticOptions::default()).unwrap();
    let work: f64 = direct.displacement_values().iter().zip(force).map(|(u, f)| u * f).sum();
    let work_off = (compliance / work - 1.0).abs();
    println!(
        "K1 product {off:.2e}, compliance {work_off:.2e} after {} iterations",
        solved.iterations
    );
    assert!(off <= 1e-12, "{off:e}");
    assert!(work_off <= 1e-7, "{work_off:e}");
}

/// A lattice of bars, a fifth of the length apart, the same body on every grid of the block.
fn lattice(g: &Grid) -> Vec<f64> {
    let size = g.n[2] as f64 * g.cell[2];
    (0..g.cells())
        .map(|c| {
            let p = g.centre(c);
            let on = (0..3).filter(|&a| (p[a] / size * 3.0).fract() < 0.36).count();
            if on >= 2 {
                1.0
            } else {
                0.0
            }
        })
        .collect()
}

#[test]
fn k2_the_cycle_is_symmetric() {
    for steps in [1, 2] {
        let options = Options {
            steps,
            ..Options::default()
        };
        let layout = Layout::new(cantilever([22, 13, 12], 0.22), options).unwrap();
        let own = layout.stiffness(&lattice(&layout.problem().grid), 3.0).unwrap();
        assert!(own.levels() >= 3);
        let vector = |k: usize| -> Vec<f64> {
            let free = own.out().iter().enumerate();
            free.map(|(i, &out)| if out { 0.0 } else { ((i * k) % 23) as f64 - 11.0 })
                .collect()
        };
        let (a, b) = (vector(7), vector(13));
        let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
        let (one, other) = (dot(&a, &own.cycle(&b)), dot(&b, &own.cycle(&a)));
        // both are small beside the size of their terms
        let size = (dot(&a, &own.cycle(&a)) * dot(&b, &own.cycle(&b))).sqrt();
        let off = (one - other).abs() / size;
        println!("K2 with {steps} steps: {off:.2e}");
        assert!(size > 0.0 && off <= 1e-10, "{off:e}");
    }
}

#[test]
fn k3_iterations_on_a_finer_grid() {
    let iterations = |n: [usize; 3]| {
        let layout = Layout::new(cantilever(n, 0.3), Options::default()).unwrap();
        let own = layout.stiffness(&lattice(&layout.problem().grid), 3.0).unwrap();
        let force = &layout.problem().cases[0].force;
        own.solve(force, &mut vec![0.0; force.len()], 1e-8).unwrap().iterations
    };
    let (coarse, fine) = (iterations([36, 18, 18]), iterations([72, 36, 36]));
    println!("K3 iterations: {coarse} on 36 x 18 x 18, {fine} on 72 x 36 x 36");
    assert!(fine as f64 <= 1.5 * coarse as f64, "{coarse}, {fine}");
}

#[test]
fn r2_the_bits_with_one_and_four_threads() {
    let run = |threads: usize| -> State {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            let options = Options {
                rounds: 10,
                ..Options::default()
            };
            let layout = Layout::new(cantilever([24, 12, 12], 0.24), options).unwrap();
            let mut state = layout.start();
            for _ in 0..10 {
                layout.round(&mut state).unwrap();
            }
            state
        })
    };
    let (one, four) = (run(1), run(4));
    assert_eq!(one.round, 10);
    assert!(one.x == four.x && one.displacements == four.displacements && one.history == four.history);
}
