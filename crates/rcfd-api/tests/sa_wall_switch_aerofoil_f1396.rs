//! ADR 1530 (F-1396): the NACA 0012 at 15 degrees with `turbulence.sa.destruction = "newton"` (the case D-NW-a15 of ADR 1484)
//! does not meet the target of the turbulence equation: one wall cell sits at the switch of the wall mode `auto` at y+ 5. Heavy
//! records on the unchanged product; the fast test of the switch is `sa_wall_switch_f1396` in `rcfd-turb`.
//!
//! They need the mesh M1w-far500 (`python scripts/w49d_aoa_sweep_fixed.py mesh <rcfd> <work>`) in the folder `F1396_MESH_DIR`:
//! `cargo test --release -p rcfd-api --test sa_wall_switch_aerofoil_f1396 -- --ignored --nocapture`

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use std::collections::BTreeMap;

const NU: f64 = 1.0 / 6e6;
/// The case's own residual targets.
const TARGET: f64 = 1e-6;

fn simulation(wall_mode: &str) -> Simulation {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/investigations/f1384-sa-destruction/cases/D-NW-a15.toml"
    );
    let dir = std::env::var("F1396_MESH_DIR")
        .expect("F1396_MESH_DIR")
        .replace('\\', "/");
    let key = "sa.destruction = \"newton\"";
    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.contains(key));
    let text = text
        .replace("../meshes/M1w-far500", &format!("{dir}/M1w-far500"))
        .replace(key, &format!("{key}\nsa.wall_mode = \"{wall_mode}\""));
    Simulation::new(&Case::parse_toml(&text).unwrap()).unwrap_or_else(|e| panic!("{e:?}"))
}

/// G5: in the last 400 of 2400 iterations one wall cell holds the largest change, and its y+ goes back and forth across 5.
#[test]
#[ignore = "heavy: 32768 cells, needs F1396_MESH_DIR (ADR 1530, G5)"]
fn g5_one_wall_cell_alternates_across_y_plus_5() {
    let mut s = simulation("auto");
    s.run(2000);
    assert_eq!(s.iteration(), 2000, "the run ended by itself");
    let owner: Vec<usize> = s.geom.mesh.owner().to_vec();
    let mut count: BTreeMap<usize, usize> = BTreeMap::new();
    let mut y_plus: Vec<Vec<f64>> = Vec::new();
    let mut worst = 0f64;
    let mut old = s.turbulence_model_mut().unwrap().nut().to_vec();
    for k in 0..400 {
        s.step();
        let m = s.turbulence_model_mut().unwrap();
        let new = m.nut().to_vec();
        let (c, d) = (new.iter().zip(&old))
            .map(|(a, b)| (a - b).abs() / (b + NU))
            .enumerate()
            .fold((0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
        *count.entry(c).or_default() += 1;
        worst = worst.max(d);
        y_plus.push(m.y_plus_faces());
        if k >= 392 {
            println!("[G5] iteration {}: change {d:.5e} in cell {c}", s.iteration());
        }
        old = new;
    }
    let (&cell, &n) = count.iter().max_by_key(|(_, n)| **n).unwrap();
    let faces = s.turbulence_model_mut().unwrap().wall_faces();
    let share = n as f64 / 400.0;
    println!("[G5] cell {cell}, share {share:.3}, largest change {worst:.4e}");
    assert!(worst > TARGET && share >= 0.5, "G5: share {share}, change {worst:.3e}");
    let i = (faces.iter().position(|&f| owner[f] == cell)).expect("the cell is not a wall cell");
    let range = y_plus
        .iter()
        .fold((f64::MAX, f64::MIN), |r, y| (r.0.min(y[i]), r.1.max(y[i])));
    let above = y_plus.iter().filter(|y| y[i] > 5.0).count();
    println!("[G5] y+ {:.6} to {:.6}, above 5 in {above} of 400", range.0, range.1);
    assert!(range.0 <= 5.0 && range.1 > 5.0, "G5: y+ {range:?}");
}

/// X2, reported: the wall mode without a switch, from the uniform start.
#[test]
#[ignore = "heavy: 32768 cells, needs F1396_MESH_DIR (ADR 1530, X2: a printed record)"]
fn x2_the_wall_mode_without_a_switch() {
    let mut s = simulation("auto_sa_law");
    s.run(8000);
    let of = |n: &str| s.step_report_values().into_iter().find(|v| v.0 == n).unwrap().1;
    println!(
        "[X2] auto_sa_law: {} iterations, converged {}, cl_eff {:.9}, cd_eff {:.9}",
        s.iteration(),
        s.is_converged(),
        of("cl_eff"),
        of("cd_eff")
    );
    assert!(of("cl_eff").is_finite());
}
