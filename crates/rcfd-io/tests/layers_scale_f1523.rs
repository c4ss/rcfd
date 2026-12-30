//! F-1523 (ADR 1627), P1: time and memory of the general mesher with and without layers at about 100 000 and 500 000 cells.
//! The numbers are a record; only the angle limit of `check_mesh` is asserted. The surface is the input of a cost
//! measurement and is handed over in memory.

use rcfd_mesh::boundary_layers::{tetrahedralize_with_layers, WallLayers};
use rcfd_mesh::quality::check_mesh;
use rcfd_mesh::surface::{box_surface, icosphere};
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_mesh::Mesh;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

/// The largest memory of this process so far in MB, on Linux.
fn peak() -> String {
    let read = || {
        let s = std::fs::read_to_string("/proc/self/status").ok()?;
        let l = s.lines().find(|l| l.starts_with("VmHWM:"))?;
        l.split_whitespace().nth(1)?.parse::<f64>().ok()
    };
    read().map_or("not measured".into(), |kb| format!("{:.0} MB", kb / 1024.0))
}

fn cost(what: &str, level: usize, squares: usize, size: f64) {
    let mut s = box_surface([0.0; 3], [1.0; 3], [squares; 3]);
    let mut ball = icosphere(0.25, level);
    ball.points.iter_mut().flatten().for_each(|x| *x += 0.5);
    ball.flip_all();
    ball.set_tag(1);
    s.append(&ball);
    let opt = TetOptions {
        size: Some(size),
        ..Default::default()
    };
    let names = BTreeMap::from([(0, "far".to_string()), (1, "ball".to_string())]);
    let say = |how: &str, m: &Mesh, seconds: f64| {
        let q = check_mesh(m);
        println!(
            "P1 {what} {how}: {} triangles, {} cells, {seconds:.1} s, {:.1} s per 100 000 cells, peak so far {}, angle {:.2}",
            s.n_tris(),
            m.n_cells(),
            seconds * 1e5 / m.n_cells() as f64,
            peak(),
            q.max_non_orthogonality
        );
        assert!(q.is_ok(), "P1 {what} {how}: {:?}", q.errors);
    };
    let t = Instant::now();
    let m = tetrahedralize(&s, &opt).unwrap().to_mesh(&names).unwrap();
    say("without layers", &m, t.elapsed().as_secs_f64());
    drop(m);
    let layers = WallLayers {
        first: 2e-4,
        growth: 1.3,
        count: 5,
    };
    let t = Instant::now();
    let made = tetrahedralize_with_layers(&s, &BTreeSet::from([1]), layers, &opt, &names).unwrap();
    say("with layers", &made.mesh, t.elapsed().as_secs_f64());
    println!("P1 {what}: {:?}", made.report);
}

#[test]
fn p1_about_100_000_cells() {
    cost("100k", 4, 24, 0.040);
}

#[test]
fn p1_about_500_000_cells() {
    cost("500k", 5, 40, 0.023);
}
