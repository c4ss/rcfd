//! F-1503 (ADR 1646, amendment 8), row F3: friction and heat of a wall whose temperature is far from that of the gas beside it
//! follow the density and viscosity of the wall face, not those of the cell. One call of the model on a given state.

use rcfd_fv::bc::FixedValue;
use rcfd_fv::varden::EddyClosure;
use rcfd_fv::{FvGeometry, VectorField};
use rcfd_mesh::gen::box_2d;
use rcfd_turb::sst::variable_density::{GasState, VarDensitySst};
use std::sync::Arc;

const PR: f64 = 0.71;
const PR_T: f64 = 0.9;
const KAPPA: f64 = 0.41;
const E: f64 = 9.8;

/// `dy+/du+` of Spalding's law.
fn slope(u: f64) -> f64 {
    let ku = KAPPA * u;
    1.0 + KAPPA / E * (ku.exp() - 1.0 - ku - 0.5 * ku * ku)
}

/// `T+ = int_0^{u+} (dy+/du+) / (1/Pr + (dy+/du+ - 1)/Pr_t) du+` by Simpson's rule.
fn t_plus(u: f64) -> f64 {
    let n = 20_000;
    let h = u / n as f64;
    let sum: f64 = (0..=n)
        .map(|i| {
            let d = slope(i as f64 * h);
            let weight = if i == 0 || i == n {
                1.0
            } else {
                2.0 + 2.0 * (i % 2) as f64
            };
            weight * d / (1.0 / PR + (d - 1.0) / PR_T)
        })
        .sum();
    sum * h / 3.0
}

#[test]
fn f3_the_wall_law_takes_the_gas_at_the_wall_face() {
    let g = Arc::new(FvGeometry::new(Arc::new(box_2d(2, 2, 1.0, 1.0, false, false).unwrap())).unwrap());
    let (n, faces) = (g.n_cells(), g.mesh.n_faces());
    let wall = g.mesh.patch("ymin").unwrap().faces();
    let y = g.dn[wall.start - g.n_internal];
    let (rho_w, u_tau) = (1.2, 1.7);
    let (mut shear, mut heat) = (0.0f64, 0.0f64);
    for u_plus in [4.0, 12.0, 18.0] {
        let ku: f64 = KAPPA * u_plus;
        let y_plus = u_plus + (ku.exp() - 1.0 - ku - ku * ku / 2.0 - ku.powi(3) / 6.0) / E;
        let mu_w = rho_w * u_tau * y / y_plus;
        let speed = u_plus * u_tau;
        // the gas has half the absolute temperature of the wall
        let (rho, mu) = (2.0 * rho_w, mu_w * 0.5f64.powf(0.7));
        let at_wall = |f: usize, cell: f64, face: f64| if wall.contains(&f) { face } else { cell };
        let mu_face: Vec<f64> = (0..faces).map(|f| at_wall(f, mu, mu_w)).collect();
        let mut u = VectorField::uniform("U", &g, [speed, 0.0, 0.0]);
        u.set_bc(&g, "ymin", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        let mut model = VarDensitySst::with_walls(g.clone(), &["ymin"], 1.0, 100.0).unwrap();
        model.prandtl_t = PR_T;
        model.update(&GasState {
            rho: &vec![rho; n],
            rho_face: &(0..faces).map(|f| at_wall(f, rho, rho_w)).collect::<Vec<f64>>(),
            mu: &vec![mu; n],
            mu_face: &mu_face,
            u: &u,
            mass_flux: &vec![0.0; faces],
        });
        let (tau, q) = (model.mu_t_faces(), model.scalar_diffusivity(&mu_face, PR, PR_T));
        for (f, got) in model.y_plus() {
            let off = [
                (mu_w + tau[f]) * speed / y / (rho_w * u_tau * u_tau) - 1.0,
                got / y_plus - 1.0,
            ];
            let hot = q[f] / y / (rho_w * u_tau / t_plus(u_plus)) - 1.0;
            println!(
                "F3 u+ {u_plus}, y+ {y_plus:.1}: shear off by {:.2e}, y+ by {:.2e}, heat by {hot:.2e}",
                off[0], off[1]
            );
            for o in off {
                shear = if o.is_nan() { f64::INFINITY } else { shear.max(o.abs()) };
            }
            heat = if hot.is_nan() {
                f64::INFINITY
            } else {
                heat.max(hot.abs())
            };
        }
    }
    println!("F3 worst: shear and y+ {shear:.2e} (limit 1e-9), heat {heat:.2e} (limit 1e-6)");
    assert!(shear <= 1e-9, "{shear}");
    assert!(heat <= 1e-6, "{heat}");
}
