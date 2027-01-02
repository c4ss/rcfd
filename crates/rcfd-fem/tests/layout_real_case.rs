//! F-1663 (ADR 1745): T0, the trial that chooses the preconditioner, and T1 to T3, a case of 221 000 cells. All are ignored:
//! they take minutes and gigabytes, and run once on a branch of their own.

use rcfd_fem::builders::hex_box;
use rcfd_fem::layout::{Grid, Keep, Layout, LoadCase, Options, Problem};
use rcfd_fem::solve::{solve_static_report, CgPreconditioner, IcOrdering, StaticOptions, StaticSolver};
use rcfd_fem::{BlockProperty, Constraint, Load, Material, SolidFormulation, SolidModel};
use std::time::Instant;

/// The most memory this process held, in GB (Linux; 0 elsewhere).
fn most_memory() -> f64 {
    let text = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let line = text.lines().find(|l| l.starts_with("VmHWM"));
    line.and_then(|l| l.split_whitespace().nth(1)?.parse::<f64>().ok())
        .map_or(0.0, |kb| kb / 1e6)
}

/// A block held at xmin, with `cases` forces at the far end.
fn block(n: [usize; 3], cases: usize) -> Problem {
    let h = 0.2 / n[0] as f64;
    let grid = Grid {
        n,
        cell: [h; 3],
        origin: [0.0; 3],
    };
    let held = (0..3 * grid.nodes()).map(|i| (i / 3) % (n[0] + 1) == 0).collect();
    let forces = [[0.0, 0.0, -1000.0], [0.0, 1000.0, 0.0], [500.0, 0.0, 700.0]];
    let case = |f: &[f64; 3]| {
        let mut force = vec![0.0; 3 * grid.nodes()];
        for j in 0..=n[1] {
            let node = grid.node_index([n[0], j, n[2] / 2]);
            (0..3).for_each(|d| force[3 * node + d] = f[d] / (n[1] + 1) as f64);
        }
        LoadCase { weight: 1.0, force }
    };
    Problem {
        grid,
        keep: vec![Keep::Design; grid.cells()],
        held,
        cases: forces[..cases].iter().map(case).collect(),
        youngs_modulus: 200.0e9,
        poisson_ratio: 0.3,
        volume_share: 0.2,
        smallest_wall: 4.0 * h,
    }
}

/// A lattice of bars with about 30 percent of the cells.
fn lattice(g: &Grid) -> Vec<bool> {
    let size = g.n[2] as f64 * g.cell[2];
    (0..g.cells())
        .map(|c| {
            let p = g.centre(c);
            (0..3).filter(|&a| (p[a] / size * 3.0).fract() < 0.36).count() >= 2
        })
        .collect()
}

const COARSE: [usize; 3] = [48, 24, 24];
const FINE: [usize; 3] = [96, 48, 48];

fn say(name: &str, n: [usize; 3], iterations: usize, set_up: f64, solve: f64) {
    println!(
        "T0 {name} {n:?}: {iterations} iterations, set up {set_up:.2} s, solve {solve:.2} s, with three solves {:.2} s, \
         most memory {:.2} GB",
        set_up + 3.0 * solve,
        most_memory()
    );
}

fn grid_solver(steps: usize) {
    for n in [COARSE, FINE] {
        let options = Options {
            steps,
            ..Options::default()
        };
        let layout = Layout::new(block(n, 1), options).unwrap();
        let rho: Vec<f64> = lattice(&layout.problem().grid)
            .iter()
            .map(|&b| f64::from(u8::from(b)))
            .collect();
        let clock = Instant::now();
        let stiffness = layout.stiffness(&rho, 3.0).unwrap();
        let set_up = clock.elapsed().as_secs_f64();
        let force = &layout.problem().cases[0].force;
        let clock = Instant::now();
        let solved = stiffness.solve(force, &mut vec![0.0; force.len()], 1e-6).unwrap();
        say(
            &format!(
                "grid multigrid, {steps} steps, counted {:.2} GB",
                stiffness.bytes() as f64 / 1e9
            ),
            n,
            solved.iterations,
            set_up,
            clock.elapsed().as_secs_f64(),
        );
    }
}

fn library_solver(name: &str, preconditioner: CgPreconditioner) {
    for n in [COARSE, FINE] {
        let p = block(n, 1);
        let g = p.grid;
        let lengths = [0, 1, 2].map(|a| n[a] as f64 * g.cell[a]);
        let mut mesh = hex_box([0.0; 3], lengths, n).unwrap();
        mesh.set_block_property(0, BlockProperty::solid(SolidFormulation::Incompatible))
            .unwrap();
        let bars = lattice(&g);
        for (set, on) in [("bars", true), ("rest", false)] {
            mesh.add_element_set(set, (0..g.cells()).filter(|&c| bars[c] == on).collect())
                .unwrap();
        }
        let mut model = SolidModel::new(mesh);
        for (set, e) in [("bars", 200.0e9), ("rest", 200.0e3)] {
            model
                .add_material(set, Material::isotropic_elastic(e, 0.3, 0.0, 0.0).unwrap())
                .unwrap();
        }
        for d in 0..3 {
            model.add_constraint(Constraint::displacement("xmin", d, 0.0)).unwrap();
        }
        let force = &p.cases[0].force;
        let loads = (0..g.nodes()).map(|i| (i, [force[3 * i], force[3 * i + 1], force[3 * i + 2]]));
        model
            .add_load(Load::nodal_forces(loads.filter(|(_, f)| f[2] != 0.0).collect()))
            .unwrap();
        // with a residual of 0.999 only the assembly and the set-up are left
        let run = |tolerance: f64| {
            let solver = StaticSolver::PreconditionedCg {
                preconditioner: preconditioner.clone(),
                tolerance,
                max_iterations: 20_000,
            };
            let clock = Instant::now();
            let r = solve_static_report(&model, &[], &[], &StaticOptions::with_solver(solver));
            (r.map(|r| r.1.iterations), clock.elapsed().as_secs_f64())
        };
        let (_, set_up) = run(0.999);
        match run(1e-6) {
            (Ok(iterations), all) => say(name, n, iterations, set_up, all - set_up),
            (Err(e), all) => println!("T0 {name} {n:?}: no solution after {all:.1} s: {e}"),
        }
    }
}

#[test]
#[ignore = "T0: minutes and gigabytes"]
fn t0_grid_one_step() {
    grid_solver(1);
}

#[test]
#[ignore = "T0: minutes and gigabytes"]
fn t0_grid_two_steps() {
    grid_solver(2);
}

#[test]
#[ignore = "T0: minutes and gigabytes"]
fn t0_block_jacobi() {
    library_solver("block_jacobi", CgPreconditioner::BlockJacobi);
}

#[test]
#[ignore = "T0: minutes and gigabytes"]
fn t0_ic0() {
    library_solver("ic0", CgPreconditioner::IncompleteCholesky(Default::default()));
}

#[test]
#[ignore = "T0: minutes and gigabytes"]
fn t0_ic_fill() {
    let fill = CgPreconditioner::IncompleteCholeskyFill {
        options: Default::default(),
        level: 1,
        ordering: IcOrdering::Natural,
    };
    library_solver("ic_fill", fill);
}

#[test]
#[ignore = "T0: minutes and gigabytes"]
fn t0_amg() {
    library_solver("amg", CgPreconditioner::SmoothedAggregation(Default::default()));
}

#[test]
#[ignore = "T1: a quarter of an hour"]
fn t1_a_real_case() {
    let options = Options {
        rounds: 60,
        ..Options::default()
    };
    let layout = Layout::new(block(FINE, 3), options).unwrap();
    let counted = layout.bytes().unwrap() as f64 / 1e9;
    let mut state = layout.start();
    let expected = layout.expected_seconds(&state).unwrap();
    let clock = Instant::now();
    for _ in 0..60 {
        let r = layout.round(&mut state).unwrap();
        println!(
            "T1 round {}: {:.5e} J, volume {:.5}, change {:.4}, {} iterations, {:.0} s",
            state.round,
            r.compliance,
            r.volume,
            r.change,
            r.iterations,
            clock.elapsed().as_secs_f64()
        );
    }
    let end = layout.finish(&state).unwrap();
    let took = clock.elapsed().as_secs_f64();
    let memory = most_memory();
    println!(
        "T1 {took:.0} s; T2 counted {counted:.2} GB, process {memory:.2} GB; T3 {:.2} of the {expected:.0} s expected; \
         volume {:.5}, half density {:.3}, compliance {:?} J of the full block {:?} J",
        took / expected,
        end.volume_share,
        end.half_density,
        end.part,
        end.block
    );
    assert!(took <= 3600.0, "T1 {took}");
    assert!(counted <= 1.5 && memory <= 4.0, "T2 {counted} {memory}");
    assert!((0.5..=2.0).contains(&(took / expected)), "T3 {took} {expected}");
}
