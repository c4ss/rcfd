//! The part of the diffusion of a turbulence quantity that belongs to slanted cells, with a convection scheme that needs no gradient
//! (F-1746, ADR 1802).

use rcfd_fv::bc::FaceCoeffs;
use rcfd_fv::diffusion::{laplacian_opt, GradientOptions};
use rcfd_fv::gradient::least_squares;
use rcfd_fv::{FvGeometry, FvMatrix};

/// The value of the option `slanted_diffusion` of a model.
pub(crate) fn mode(value: &str) -> Result<bool, String> {
    match value {
        "by_scheme" => Ok(false),
        "always" => Ok(true),
        v => Err(format!("slanted_diffusion = '{v}': use by_scheme or always")),
    }
}

/// What the slanted part of `div(gamma grad q)` adds to each cell at the values `cells`.
pub(crate) fn part(
    g: &FvGeometry,
    gamma: &[f64],
    bc: &[FaceCoeffs],
    cells: &[f64],
    bvals: &[f64],
    options: Option<GradientOptions>,
) -> Vec<f64> {
    let grad = least_squares(g, cells, bvals);
    // without the given normal slopes the right side of the operator holds the slanted part alone
    let bare: Vec<FaceCoeffs> = bc.iter().map(|c| FaceCoeffs { d: 0.0, ..*c }).collect();
    laplacian_opt(g, gamma, &bare, Some(&grad), cells, bvals, options).b
}

/// Adds `part` to the equation of a quantity that can not be negative: what comes in to the right side, what goes out in proportion
/// to the new value. Once `cells` stand still this is the whole part, so the settled solution does not depend on it (ADR 1802 D2).
pub(crate) fn add_bounded(m: &mut FvMatrix, part: &[f64], cells: &[f64]) {
    for (c, (&p, &q)) in part.iter().zip(cells).enumerate() {
        if p >= 0.0 {
            m.b[c] += p;
        } else if q > 0.0 {
            m.a.diag[c] -= p / q;
        }
    }
}

#[cfg(test)]
mod tests {
    //! ADR 1802: B1 and B2.
    use super::*;
    use rcfd_fv::diffusion::{laplacian, uniform_gamma};
    use rcfd_fv::field::ScalarField;
    use rcfd_linalg::SolveControl;
    use rcfd_mesh::gen::{box_mesh, warp, Grading};
    use std::sync::Arc;

    /// An equation of diffusion and decay on leaning cells, its values, and a part `size` times as large, of both signs.
    fn system(size: f64) -> (FvMatrix, Vec<f64>, Vec<f64>) {
        let straight = box_mesh([6, 6, 6], [1.0; 3], [Grading::Uniform; 3]).unwrap();
        let lean = |x: [f64; 3]| [x[0] + 0.5 * x[1], x[1], x[2] + 0.3 * x[1]];
        let g = FvGeometry::new(Arc::new(warp(&straight, lean).unwrap())).unwrap();
        let q = ScalarField::from_fn("q", &g, |x| 1.0 + (7.0 * x[0]).sin().powi(2) + 20.0 * x[1]);
        let gamma = uniform_gamma(&g, 0.1);
        let mut m = laplacian(&g, &gamma, &q.boundary_coeffs(&g), None);
        m.a.diag.iter_mut().for_each(|d| *d += 1e-3);
        let (cells, sign) = (q.values.clone(), |c: usize| [1.0, -1.0, -1.0][c % 3]);
        let part = cells.iter().enumerate().map(|(c, q)| size * sign(c) * q).collect();
        (m, cells, part)
    }

    #[test]
    fn b1_nothing_falls_below_zero() {
        let (mut m, cells, part) = system(1e3);
        add_bounded(&mut m, &part, &cells);
        let mut new = cells.clone();
        m.solve(&mut new, &SolveControl::default());
        let least = new.iter().copied().fold(f64::MAX, f64::min);
        println!("B1 smallest value {least:.3e}");
        assert!(least > 0.0, "{least}");
    }

    #[test]
    fn b2_at_rest_it_is_the_whole_part() {
        let (m, cells, part) = system(1.0);
        let residual = |m: &FvMatrix| {
            let mut r = vec![0.0; cells.len()];
            m.a.matvec(&cells, &mut r);
            r.iter().zip(&m.b).map(|(a, b)| b - a).collect::<Vec<f64>>()
        };
        let (mut bounded, mut whole) = (m.clone(), m);
        add_bounded(&mut bounded, &part, &cells);
        whole.b.iter_mut().zip(&part).for_each(|(b, p)| *b += p);
        let (a, b) = (residual(&bounded), residual(&whole));
        let scale = part.iter().fold(0.0, |s: f64, p| s.max(p.abs()));
        let off = a.iter().zip(&b).fold(0.0, |s: f64, (a, b)| s.max((a - b).abs())) / scale;
        println!("B2 {off:.3e}");
        assert!(off <= 1e-12, "{off}");
    }
}
