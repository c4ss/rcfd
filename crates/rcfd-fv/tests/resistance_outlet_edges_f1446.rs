//! F-1446 (ADR 1587, amendment 3): the repair of the resistance outlet beside the porous edges of F-1445. The gradient taken with
//! the outlet pressure of the iteration before holds the same steps at the edges as the gradient of the momentum equation.

use rcfd_fv::convection::ConvScheme;
use rcfd_fv::porous_edge::EdgeRepair;
use rcfd_fv::simple::{Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::{FixedValue, FvGeometry, ScalarField, Symmetry, VectorField, ZeroGradient};
use rcfd_mesh::gen::box_2d;
use std::sync::Arc;

/// Outlet pressure (kinematic) of the mean speed `u`; with the loss `400 u` of the zone and 500 at the inlet the speed is 1.
fn resistance(u: f64) -> f64 {
    40.0 * u + 60.0 * u * u.abs()
}

struct Duct {
    run: SimpleSolver,
    geom: Arc<FvGeometry>,
    p_out: f64,
}

impl Duct {
    fn new() -> Self {
        let geom = Arc::new(FvGeometry::new(Arc::new(box_2d(40, 4, 1.0, 0.1, false, false).unwrap())).unwrap());
        let mut u = VectorField::uniform("U", &geom, [0.5, 0.0, 0.0]);
        for end in ["xmin", "xmax"] {
            u.set_bc(&geom, end, Box::new(ZeroGradient)).unwrap();
        }
        for side in ["ymin", "ymax"] {
            u.set_bc(&geom, side, Box::new(Symmetry)).unwrap();
        }
        let mut p = ScalarField::uniform("p", &geom, 0.0);
        p.set_bc(&geom, "xmin", Box::new(FixedValue::scalar(500.0))).unwrap();
        p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
        let mut set = SimpleSettings::new(1e-3, Coupling::Simplec);
        set.convection = ConvScheme::Upwind;
        set.component_diagonal = true;
        set.resistance_at_edges = EdgeRepair::Both;
        let mut run = SimpleSolver::new(geom.clone(), u, p, set);
        run.simplec_boundary_compensation = true;
        let porous = |c: &[f64; 3]| if (0.3..0.7).contains(&c[0]) { 1000.0 } else { 0.0 };
        run.sink = Some(geom.mesh.cell_centres().iter().map(porous).collect());
        Duct { run, geom, p_out: 0.0 }
    }

    fn mean_speed(&self) -> f64 {
        let faces = self.geom.mesh.patch("xmax").unwrap().faces();
        let (q, a) = faces.fold((0.0, 0.0), |(q, a), f| {
            (
                q + self.run.phi[f],
                a + rcfd_core::vec3::norm(self.geom.mesh.face_area_vectors()[f]),
            )
        });
        q / a
    }

    /// As `network_outlet` does it: the pressure follows the flow with `relax = 0.02`, and the solver gets the value before.
    fn steps(&mut self, n: usize) {
        let outlet = self.geom.mesh.patch("xmax").unwrap().faces();
        for _ in 0..n {
            self.run.lagged_outlet_pressure = vec![(outlet.clone(), self.p_out)];
            self.p_out += 0.02 * (resistance(self.mean_speed()) - self.p_out);
            let bc = Box::new(FixedValue::scalar(self.p_out));
            self.run.p.set_bc(&self.geom, "xmax", bc).unwrap();
            self.run.iterate();
        }
    }

    fn bits(&self) -> Vec<u64> {
        let u = self.run.u.values.iter().flatten();
        u.chain(&self.run.p.values)
            .chain(&self.run.phi)
            .map(|x| x.to_bits())
            .collect()
    }
}

#[test]
fn q8_a_duct_with_a_porous_zone_meets_the_operating_point() {
    let mut d = Duct::new();
    d.steps(6000);
    let u = d.mean_speed();
    let (eu, ep) = ((u - 1.0).abs(), (d.p_out / resistance(u) - 1.0).abs());
    let cells = d.run.u.values.iter().map(|v| (v[0] - 1.0).abs());
    let ec = cells.fold(0.0, |a: f64, b| if b.is_nan() { b } else { a.max(b) });
    println!(
        "Q8: speed off by {eu:.2e} (limit 5e-3), outlet pressure by {ep:.2e} (limit 1e-4), cells by {ec:.2e} (limit 5e-3)"
    );
    assert!(eu <= 5e-3 && ep <= 1e-4 && ec <= 5e-3, "{eu:e} {ep:e} {ec:e}");
}

/// With the outlet pressure of the iteration before equal to the present one the two gradients are one, so the value may be left out.
#[test]
fn q9_an_outlet_pressure_that_stands_changes_no_bit() {
    for n in [50, 6000] {
        let [with, without] = [true, false].map(|given| {
            let mut d = Duct::new();
            d.steps(n);
            let outlet = d.geom.mesh.patch("xmax").unwrap().faces();
            d.run.lagged_outlet_pressure = if given { vec![(outlet, d.p_out)] } else { Vec::new() };
            d.run.iterate();
            d.bits()
        });
        let other = with.iter().zip(&without).filter(|(a, b)| a != b).count();
        println!(
            "Q9 after {n} iterations: {other} of {} values with other bits (limit 0)",
            with.len()
        );
        assert_eq!(other, 0, "after {n} iterations");
    }
}
