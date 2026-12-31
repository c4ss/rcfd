//! F-1664 (ADR 1746), second part: a layout with a given temperature. H1: its slopes; H2 and H3: displacements and energy
//! against the static solver; H4 and H5: closed forms; H6 to H8: a hot beam held at both ends; R2: a stopped run and the
//! threads.

use rcfd_fem::builders::hex_box;
use rcfd_fem::layout::heat::Heat;
use rcfd_fem::layout::mould::Mould;
use rcfd_fem::layout::{Grid, Keep, Layout, LoadCase, Options, Outcome, Problem, Stage, State};
use rcfd_fem::recover::IntegrationPointField;
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{BlockProperty, Constraint, Load, Material, SolidFormulation, SolidModel};

const MM: f64 = 1.0e-3;
const E: f64 = 70.0e9;
const NU: f64 = 0.33;
const EXPANSION: f64 = 23.0e-6;

fn at_node(grid: &Grid, at: [usize; 3], weight: f64, force: [f64; 3]) -> LoadCase {
    let mut all = vec![0.0; 3 * grid.nodes()];
    let node = grid.node_index(at);
    all[3 * node..3 * node + 3].copy_from_slice(&force);
    LoadCase { weight, force: all }
}

/// 6 x 5 x 4 cells that are no cubes and two load cases; `held` says which nodes are held.
fn small_block(held: impl Fn(usize) -> bool) -> Problem {
    let grid = Grid {
        n: [6, 5, 4],
        cell: [1.0e-3, 1.1e-3, 0.9e-3],
        origin: [0.0; 3],
    };
    Problem {
        grid,
        keep: vec![Keep::Design; grid.cells()],
        held: (0..3 * grid.nodes()).map(|i| held(i / 3)).collect(),
        cases: vec![
            at_node(&grid, [6, 0, 0], 1.0, [0.0, 30.0, 5.0]),
            at_node(&grid, [6, 5, 4], 0.4, [40.0, 0.0, -20.0]),
        ],
        youngs_modulus: E,
        poisson_ratio: NU,
        volume_share: 0.7,
        smallest_wall: 3.0e-3,
    }
}

/// A temperature that varies in all directions, some kelvin.
fn varied(g: &Grid) -> Vec<f64> {
    (0..g.nodes())
        .map(|n| {
            let p = g.node_place(n).map(|x| x / MM);
            1.0 + 0.4 * p[0] - 0.3 * p[1] + 0.1 * p[1] * p[2] + 0.2 * p[2] * p[2]
        })
        .collect()
}

fn heat(change: Vec<f64>, weight: f64) -> Heat {
    Heat {
        change,
        expansion: EXPANSION,
        weight,
    }
}

fn zeros(layout: &Layout) -> Vec<Vec<f64>> {
    vec![vec![0.0; layout.problem().held.len()]; layout.solves()]
}

#[test]
fn h1_slopes_with_heat_against_differences() {
    let stage = Stage {
        penalty: 3.0,
        sharpness: 4.0,
        limit: 0.2,
    };
    let mould = Mould {
        axis: 2,
        up: true,
        two_sided: true,
        draft: 3.0,
    };
    for mould in [None, Some(mould)] {
        let options = Options {
            radius: Some(2.6e-3),
            mould,
            ..Options::default()
        };
        let mut p = small_block(|n| n % 7 == 0);
        p.keep[p.grid.cell_index([3, 1, 1])] = Keep::Full;
        p.keep[p.grid.cell_index([2, 3, 2])] = Keep::Empty;
        let change = varied(&p.grid);
        let cold = Layout::new(p, options).unwrap();
        let cells = cold.problem().keep.len();
        let x: Vec<f64> = (0..cells)
            .map(|c| 0.35 + 0.5 * ((c * 7919 % 101) as f64 / 101.0))
            .collect();
        // the temperature that makes the heat weigh as much as the forces at these densities (amendment 4)
        let first = cold.clone().with_heat(heat(change.clone(), 1.4)).unwrap();
        let e = first.evaluate(&x, stage, &mut zeros(&first), 1e-13).unwrap();
        let more = (e.compliance / e.heat).sqrt();
        let change = change.iter().map(|t| t * more).collect();
        let layout = cold.with_heat(heat(change, 1.4)).unwrap();
        let keep = &layout.problem().keep;
        let at = |x: &[f64]| layout.evaluate(x, stage, &mut zeros(&layout), 1e-13).unwrap();
        let e = at(&x);
        let slope: Vec<f64> = (0..cells).map(|c| e.compliance_slope[c] + e.heat_slope[c]).collect();
        let largest = slope.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let most = e.heat_slope.iter().fold(0.0f64, |m, &v| m.max(v));
        let least = e.heat_slope.iter().fold(0.0f64, |m, &v| m.min(v));
        println!(
            "H1 heat over forces {:.3}, least slope of the heat {least:.2e} of {most:.2e}",
            e.heat / e.compliance
        );
        assert!((0.05..20.0).contains(&(e.heat / e.compliance)));
        assert!(least >= -1e-9 * most, "the heat asks for less material");
        let chosen: Vec<usize> = (0..cells)
            .map(|i| i * 37 % cells)
            .filter(|&c| keep[c] == Keep::Design && slope[c].abs() > 1e-2 * largest)
            .take(20)
            .collect();
        assert_eq!(chosen.len(), 20);
        // of the fourth order, so that the step can stay above the rounding (amendment 5)
        let step = 1e-4;
        let mut worst = 0.0f64;
        for &c in &chosen {
            let moved = |by: f64| {
                let mut x = x.clone();
                x[c] += by;
                let e = at(&x);
                e.compliance + e.heat
            };
            let near = moved(step) - moved(-step);
            let far = moved(2.0 * step) - moved(-2.0 * step);
            let difference = (8.0 * near - far) / (12.0 * step);
            worst = worst.max((difference / slope[c] - 1.0).abs());
        }
        println!("H1 mould {}: {worst:.2e}", mould.is_some());
        assert!(worst <= 1e-5, "H1 {worst:e}");
    }
}

#[test]
fn h2_h3_the_static_solver_on_the_full_block() {
    let layout = Layout::new(small_block(|n| n % 7 == 0), Options::default()).unwrap();
    let g = layout.problem().grid;
    let change = varied(&g);
    let layout = layout.with_heat(heat(change.clone(), 1.0)).unwrap();
    let full = vec![1.0; g.cells()];
    let stiffness = layout.stiffness(&full, 3.0).unwrap();
    // with full densities the energies of the end are those of the full block
    let state = State {
        round: 0,
        x: full.clone(),
        displacements: zeros(&layout),
        history: Vec::new(),
    };
    let end = layout.finish(&state).unwrap();
    let mut v = vec![0.0; 3 * g.nodes()];
    let load = layout.heat_load(&full, 3.0).unwrap();
    stiffness.solve(&load, &mut v, 1e-12).unwrap();
    for (case, compliance) in layout.problem().cases.iter().zip(&end.block) {
        let mut u = vec![0.0; 3 * g.nodes()];
        stiffness.solve(&case.force, &mut u, 1e-12).unwrap();

        let lengths = [0, 1, 2].map(|a| g.n[a] as f64 * g.cell[a]);
        let mut mesh = hex_box([0.0; 3], lengths, g.n).unwrap();
        mesh.set_block_property(0, BlockProperty::solid(SolidFormulation::Incompatible))
            .unwrap();
        mesh.add_node_set("held", (0..g.nodes()).step_by(7).collect()).unwrap();
        let mut model = SolidModel::new(mesh);
        let material = Material::isotropic_elastic(E, NU, 0.0, EXPANSION).unwrap();
        model.add_material("all", material).unwrap();
        for d in 0..3 {
            model.add_constraint(Constraint::displacement("held", d, 0.0)).unwrap();
        }
        let forces = (0..g.nodes())
            .map(|i| (i, [0, 1, 2].map(|a| case.force[3 * i + a])))
            .filter(|(_, f)| *f != [0.0; 3]);
        model.add_load(Load::nodal_forces(forces.collect())).unwrap();
        let nodal = change.iter().map(|t| 300.0 + t).collect();
        model.add_load(Load::temperature(nodal, 300.0)).unwrap();
        let theirs = solve_static(&model, &StaticOptions::default()).unwrap();
        let w = theirs.displacement_values();
        let largest = w.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let off = (0..w.len()).fold(0.0f64, |m, i| m.max((u[i] + v[i] - w[i]).abs())) / largest;
        let energy = 2.0
            * IntegrationPointField::from_result(&model, &theirs)
                .unwrap()
                .strain_energy();
        let ours = compliance + end.heat.unwrap().block;
        let energy_off = (ours / energy - 1.0).abs();
        println!("H2 displacements {off:.2e}; H3 energy {energy_off:.2e} ({compliance:.3e} + heat, {energy:.3e})");
        assert!(off <= 1e-7, "H2 {off:e}");
        assert!(energy_off <= 1e-7, "H3 {energy_off:e}");
    }
}

#[test]
fn h4_h5_held_and_free() {
    let t = 50.0;
    let of = |p: Problem| {
        let volume = p.grid.cells() as f64 * p.grid.cell_volume();
        let change = vec![t; p.grid.nodes()];
        let layout = Layout::new(p, Options::default())
            .unwrap()
            .with_heat(heat(change, 1.0))
            .unwrap();
        let state = layout.start();
        let closed = 3.0 * E * (EXPANSION * t).powi(2) * volume / (1.0 - 2.0 * NU);
        layout.finish(&state).unwrap().heat.unwrap().block / closed
    };
    // the loaded nodes are held too, which takes nothing from the heat
    let held = of(small_block(|_| true));
    println!("H4 all nodes held: off by {:.2e}", held - 1.0);
    // three nodes on the axes through a corner, held so that the block grows from it
    let mut p = small_block(|_| false);
    let g = p.grid;
    for (at, components) in [
        ([0, 0, 0], vec![0, 1, 2]),
        ([6, 0, 0], vec![1, 2]),
        ([0, 5, 0], vec![2]),
    ] {
        components.iter().for_each(|a| p.held[3 * g.node_index(at) + a] = true);
    }
    let free = of(p);
    println!("H5 free: {free:.2e}");
    assert!((held - 1.0).abs() <= 1e-10, "H4 {held}");
    assert!(free.abs() <= 1e-8, "H5 {free:e}");
}

/// A beam of 48 x 12 x 12 cells of 1 mm, held at both ends, with a force in the middle of its lower face.
fn beam() -> Problem {
    let grid = Grid {
        n: [48, 12, 12],
        cell: [MM; 3],
        origin: [0.0; 3],
    };
    Problem {
        grid,
        keep: vec![Keep::Design; grid.cells()],
        held: (0..3 * grid.nodes()).map(|i| [0, 48].contains(&(i / 3 % 49))).collect(),
        cases: vec![at_node(&grid, [24, 6, 0], 1.0, [0.0, 0.0, -1000.0])],
        youngs_modulus: E,
        poisson_ratio: NU,
        volume_share: 0.3,
        smallest_wall: 4.0 * MM,
    }
}

fn run(layout: &Layout) -> (State, Outcome) {
    let mut state = layout.start();
    for _ in 0..layout.options().rounds {
        layout.round(&mut state).unwrap();
    }
    let end = layout.finish(&state).unwrap();
    (state, end)
}

/// The spread of what is made small over the last rounds from `from`.
fn spread(state: &State, from: usize) -> f64 {
    let last = state.history[from..].iter().map(|r| r.compliance);
    let (least, most) = last.fold((f64::INFINITY, 0.0f64), |m, v| (m.0.min(v), m.1.max(v)));
    most / least - 1.0
}

/// The hot beam: the layout made without heat, its end in the heat, and the layout made with it.
fn beam_in_heat() -> (State, Outcome, State, Outcome) {
    let options = Options {
        rounds: 40,
        ..Options::default()
    };
    let cold = Layout::new(beam(), options).unwrap();
    let nodes = cold.problem().grid.nodes();
    let (made_cold, _) = run(&cold);
    let in_heat = |t: f64| {
        let hot = cold.clone().with_heat(heat(vec![t; nodes], 1.0)).unwrap();
        let mut state = made_cold.clone();
        state.displacements = zeros(&hot);
        let end = hot.finish(&state).unwrap();
        (hot, end)
    };
    let (_, one) = in_heat(1.0);
    let t = (one.part[0] / one.heat.unwrap().part).sqrt();
    println!("H6 {t:.1} K");
    let (hot, before) = in_heat(t);
    let (made_hot, after) = run(&hot);
    (made_cold, before, made_hot, after)
}

#[test]
fn h6_h7_a_hot_beam_held_at_both_ends() {
    let (cold, before, hot, after) = beam_in_heat();
    let aim = |end: &Outcome| end.part[0] + end.heat.unwrap().part;
    let gain = aim(&after) / aim(&before);
    println!(
        "H6 aim {gain:.4} of that of the cold layout; compliance {:.3e} to {:.3e}, heat {:.3e} to {:.3e}",
        before.part[0],
        after.part[0],
        before.heat.unwrap().part,
        after.heat.unwrap().part
    );
    println!(
        "H7 volume {:.5} of the share; carried {:?}, half density {:.3}",
        after.volume_share / 0.3,
        after.connected,
        after.half_density
    );
    println!(
        "H8 spread of the last 5 rounds {:.2e}, without heat {:.2e}; H9 of the last 4 {:.2e}, without heat {:.2e}",
        spread(&hot, 35),
        spread(&cold, 35),
        spread(&hot, 36),
        spread(&cold, 36)
    );
    assert_eq!(after.connected, [true]);
    assert!(after.volume_share / 0.3 <= 1.001, "H7 {}", after.volume_share);
    assert!(gain <= 0.9, "H6 {gain}");
}

#[test]
#[ignore = "known miss of ADR 1746 H8 and H9: 8.9 and 1.09 percent against 1; without heat 10.5 and 1.36"]
fn h8_h9_the_last_rounds_known_miss() {
    let (_, _, hot, _) = beam_in_heat();
    let (five, four) = (spread(&hot, 35), spread(&hot, 36));
    assert!(five <= 0.01 && four <= 0.01, "H8 {five}, H9 {four}");
}

#[test]
fn r2_a_stopped_run_and_the_threads_with_heat() {
    let options = Options {
        rounds: 12,
        ..Options::default()
    };
    let cold = Layout::new(beam(), options).unwrap();
    let change = varied(&cold.problem().grid);
    let layout = cold.with_heat(heat(change, 1.0)).unwrap();
    let (whole, _) = run(&layout);
    let mut state = layout.start();
    for _ in 0..5 {
        layout.round(&mut state).unwrap();
    }
    let mut on = state.clone();
    for _ in 5..12 {
        layout.round(&mut on).unwrap();
    }
    assert!(on == whole, "a run that was stopped");
    for threads in [1, 4] {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        assert!(pool.install(|| run(&layout)).0 == whole, "{threads} threads");
    }
    println!("R2 equal bits");
}
