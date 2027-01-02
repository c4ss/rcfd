//! F-1784, ADR 1840, row S5: a cell at a periodic side gets the limiter factor that the same cell has inside the mesh.

use rcfd_core::vec3::Vec3;
use rcfd_fv::gradient::Limiter;
use rcfd_fv::pressure::CoupledNonOrth;
use rcfd_fv::FvGeometry;
use std::sync::Arc;

#[test]
fn s5_the_factor_does_not_know_the_side() {
    let n = 12;
    let mesh = rcfd_mesh::gen::box_2d(n, 4, 1.0, 1.0, true, false).unwrap();
    let g = FvGeometry::new(Arc::new(mesh)).unwrap();
    let cn = CoupledNonOrth::build(&g, |pi| g.periodic_partner[pi].is_some());
    assert!(!cn.is_empty());
    let (x, own) = (g.mesh.cell_centres(), g.mesh.owner());
    // a step-like wave, moved by whole cells
    let wave = |x: f64, y: f64| (8.0 * (std::f64::consts::TAU * x).sin()).tanh() + 0.3 * y * y;
    let factors = |shift: usize| {
        let at = |p: Vec3| [wave(p[0] - shift as f64 / n as f64, p[1]), 0.0, 0.0];
        let values: Vec<Vec3> = x.iter().map(|&p| at(p)).collect();
        let cells = [0, 1, 2].map(|k| values.iter().map(|v| v[k]).collect::<Vec<f64>>());
        // what the limiter must not use: the value of the cell itself on every side
        let bvals = [0, 1, 2].map(|k| {
            (g.n_internal..g.mesh.n_faces())
                .map(|f| values[own[f]][k])
                .collect::<Vec<f64>>()
        });
        let grads = cn.vector_gradients(&g, &values, &cells, &bvals);
        let slope = grads[0].as_ref().unwrap();
        cn.vector_limiter(&g, &values, 0, &bvals[0], slope, Limiter::BarthJespersen)
    };
    let here = factors(0);
    assert!(here.iter().any(|f| *f < 0.9), "nothing is limited");
    for shift in 1..n {
        let there = factors(shift);
        for (c, p) in x.iter().enumerate() {
            let to = (p[0] + shift as f64 / n as f64).fract();
            let q = (x.iter())
                .position(|q| (q[0] - to).abs() < 1e-9 && (q[1] - p[1]).abs() < 1e-9)
                .unwrap();
            assert!(
                (here[c] - there[q]).abs() <= 1e-12,
                "moved by {shift} cells: {} against {}",
                there[q],
                here[c]
            );
        }
    }
}
