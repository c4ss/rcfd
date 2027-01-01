//! The bench of ADR 1679, `moving_compressible_bench`, with one smoothing solve per direction of motion (F-1600, ADR 1685 D4).
//! It prints the same line of JSON; the solve is counted in the run.
//!
//! `cargo run -p rcfd-api --release --example one_solve_bench -- <id>`, `<id>` one of `small`, `large` or `list`.

#[allow(dead_code)]
#[path = "moving_compressible_bench.rs"]
mod bench;

use bench::{digest, run, solver, technique, tet_box, SET};
use rcfd_fv::compressible::CompSettings;
use rcfd_fv::smoothing::SmoothingMethod;
use std::time::Instant;

fn main() {
    let id = std::env::args().nth(1).unwrap_or_else(|| "list".into());
    if id == "list" {
        println!("{}", SET.map(|s| s.0).join(" "));
        return;
    }
    let (_, n, steps) = *SET
        .iter()
        .find(|s| s.0 == id)
        .unwrap_or_else(|| panic!("unknown benchmark {id}"));
    let t0 = Instant::now();
    let mesh = tet_box(n);
    let mut tech = technique(&mesh, SmoothingMethod::Laplacian);
    tech.set_one_solve_per_motion(true);
    let mut s = solver(tech.geom0.clone(), CompSettings::default());
    let setup = t0.elapsed().as_secs_f64();
    let [max_dt, points, moved_mesh, geometry, step_ale] = run(&mut s, &tech, steps).map(|t| 1e3 * t / steps as f64);
    println!(
        "{{\"id\": \"{id}\", \"options\": \"solves=once\", \"steps\": {steps}, \"cells\": {}, \"digest\": \"{:016x}\", \"setup_s\": {setup:.6}, \"run_s\": {:.6}, \"parts_ms\": {{\"max_dt\": {max_dt:.4}, \"points\": {points:.4}, \"moved_mesh\": {moved_mesh:.4}, \"geometry\": {geometry:.4}, \"step_ale\": {step_ale:.4}}}}}",
        mesh.n_cells(),
        digest(&s),
        1e-3 * steps as f64 * (max_dt + points + moved_mesh + geometry + step_ale)
    );
}
