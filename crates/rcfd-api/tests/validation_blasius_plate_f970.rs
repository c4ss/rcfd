//! Laminar flat plate against the Blasius solution in a test the gate runs: ADR 0060's checks B1 to B4 as the
//! registered successors B0' to B4' of ADR 1023 (F-970), on the mesh sequence n = 40, 80, 160.
//!
//! Reference: `validation-data/reference/blasius_lal_martin_2022.csv` (arXiv:2204.02215, Lal and Martin 2022, as
//! recorded in docs/reference-data.md, section "Wave 30B: incompressible validation data actually read"):
//! f''(0), f'(eta) at eta = 1..5, the displacement thickness coefficient; Cf sqrt(Re_x) = 2 f''(0).
//! Set-up: ADR 0060 V3 with its corrected upstream section (a shear-free moving wall of length 0.5 ahead of the plate),
//! copied from `validation_blasius_plate.rs`, which is not changed. U = 1, plate length 1, nu = 1e-5, open top at y = 0.3.

mod validation_common;

use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::simple::{Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::{Freestream, FvGeometry, ScalarField, VectorField, ZeroGradient};
use rcfd_mesh::gen::{box_2d_graded, Grading};
use std::sync::Arc;
use validation_common::*;

const NU: f64 = 1.0e-5;
const H: f64 = 0.3;
/// Length of the shear-free section upstream of the plate (ADR 0060's corrected set-up).
const BELT: f64 = 0.5;
/// The registered sequence of ADR 1023.
const MESHES: [usize; 3] = [40, 80, 160];
const STATIONS: [f64; 4] = [0.25, 0.5, 0.75, 0.9];

struct Plate {
    n: usize,
    /// (x, Cf) along the plate, sorted
    cf: Vec<(f64, f64)>,
    /// (y, u, dy) of the mean of the two cell columns bracketing x = 0.5
    column: Vec<(f64, f64, f64)>,
    iterations: usize,
    converged: bool,
    seconds: f64,
}

fn run(n: usize, belt: f64) -> Plate {
    let nx = n + (belt * n as f64).round() as usize;
    let mesh = box_2d_graded(
        nx,
        n,
        1.0 + belt,
        H,
        [Grading::Uniform, Grading::Expansion(60.0)],
        false,
        false,
    )
    .unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let uinf = [1.0, 0.0, 0.0];
    let mut u = VectorField::uniform("U", &geom, uinf);
    u.set_bc(&geom, "xmin", Box::new(FixedValue::vector(uinf))).unwrap();
    let wall_prof: Vec<[f64; 3]> = geom
        .mesh
        .patch("ymin")
        .unwrap()
        .faces()
        .map(|f| {
            if geom.mesh.face_centres()[f][0] < belt {
                uinf
            } else {
                [0.0; 3]
            }
        })
        .collect();
    u.set_bc(
        &geom,
        "ymin",
        Box::new(FixedValue(rcfd_fv::Profile::PerFace(wall_prof))),
    )
    .unwrap();
    u.set_bc(&geom, "xmax", Box::new(ZeroGradient)).unwrap();
    u.set_bc(
        &geom,
        "ymax",
        Box::new(Freestream {
            u_ref: uinf,
            value: uinf,
            fixed_on_inflow: true,
        }),
    )
    .unwrap();
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    p.set_bc(
        &geom,
        "ymax",
        Box::new(Freestream {
            u_ref: uinf,
            value: [0.0; 3],
            fixed_on_inflow: false,
        }),
    )
    .unwrap();
    let mut st = SimpleSettings::new(NU, Coupling::Simplec);
    st.convection = ConvScheme::LinearUpwind;
    st.h_from_solution = true;
    let mut flow = SimpleSolver::new(geom.clone(), u, p, st);
    let t0 = std::time::Instant::now();
    let sum = flow.run(6000, 1e-7);
    let seconds = t0.elapsed().as_secs_f64();
    println!(
        "plate n={n} belt={belt}: {} iterations, converged {}, max_du {:.2e}, {seconds:.1} s",
        sum.iterations, sum.converged, sum.last.max_du
    );
    let cc = geom.mesh.cell_centres();
    let mut cf: Vec<(f64, f64)> = geom
        .mesh
        .patch("ymin")
        .unwrap()
        .faces()
        .map(|f| {
            let c = geom.mesh.owner()[f];
            let dn = geom.dn[f - geom.n_internal];
            (cc[c][0] - belt, 2.0 * NU * flow.u.values[c][0] / dn)
        })
        .filter(|c| c.0 > 0.0)
        .collect();
    cf.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    // the two cell columns bracketing plate x = 0.5 (n is even), averaged
    let dx = 1.0 / n as f64;
    let hi = ((belt + 0.5) * n as f64).round() as usize;
    let mut cols: Vec<Vec<(f64, f64)>> = vec![vec![], vec![]];
    for c in 0..geom.n_cells() {
        let i = (cc[c][0] / dx).floor() as usize;
        if i + 1 == hi {
            cols[0].push((cc[c][1], flow.u.values[c][0]));
        } else if i == hi {
            cols[1].push((cc[c][1], flow.u.values[c][0]));
        }
    }
    for col in cols.iter_mut() {
        col.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    }
    assert_eq!(cols[0].len(), cols[1].len());
    let mut column = Vec::new();
    let mut lo = 0.0;
    for k in 0..cols[0].len() {
        let y = cols[0][k].0;
        let top = 2.0 * y - lo;
        column.push((y, 0.5 * (cols[0][k].1 + cols[1][k].1), top - lo));
        lo = top;
    }
    Plate {
        n,
        cf,
        column,
        iterations: sum.iterations,
        converged: sum.converged,
        seconds,
    }
}

fn cf_at(p: &Plate, x: f64) -> f64 {
    let i = p.cf.partition_point(|c| c.0 < x).clamp(1, p.cf.len() - 1);
    let (a, b) = (p.cf[i - 1], p.cf[i]);
    a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0)
}

/// Cf sqrt(Re_x) at plate position `x`.
fn cf_sqrt_re(p: &Plate, x: f64) -> f64 {
    cf_at(p, x) * (x / NU).sqrt()
}

/// u/U at height `y` of the column (linear between cell centres, 0 at the wall).
fn u_at(p: &Plate, y: f64) -> f64 {
    let mut prev = (0.0, 0.0);
    for &(yc, u, _) in &p.column {
        if y <= yc {
            return prev.1 + (u - prev.1) * (y - prev.0) / (yc - prev.0);
        }
        prev = (yc, u);
    }
    prev.1
}

/// (f''(0), [(eta, f'(eta))], displacement thickness coefficient) from the stored table.
fn reference() -> (f64, Vec<(f64, f64)>, f64) {
    let mut fpp0 = f64::NAN;
    let mut fp = vec![];
    let mut dstar = f64::NAN;
    for r in read_rows(&reference_dir().join("blasius_lal_martin_2022.csv")) {
        let v: f64 = r[2].parse().unwrap();
        match r[0].as_str() {
            "fpp0" => fpp0 = v,
            "fp" => fp.push((r[1].parse().unwrap(), v)),
            "delta_star_coeff" => dstar = v,
            q => panic!("unknown quantity {q}"),
        }
    }
    assert_eq!(fp.len(), 5);
    (fpp0, fp, dstar)
}

/// ADR 1023 checks B0' to B4' (limits of ADR 0060's B1 to B4, unchanged) on n = 40, 80, 160 with the upstream
/// shear-free section. Prints every row, then asserts once.
#[test]
fn b1_b4_blasius_plate_f970_gate_sequence() {
    let t0 = std::time::Instant::now();
    let (fpp0, fp, dstar) = reference();
    let cf_coeff = 2.0 * fpp0;
    let m: Vec<Plate> = MESHES.iter().map(|&n| run(n, BELT)).collect();
    let mut c = Checks::default();
    for p in &m {
        c.is_true(
            &format!("B0' n={} converged", p.n),
            p.converged,
            &format!("{} iterations, {:.1} s", p.iterations, p.seconds),
        );
    }
    println!("Cf sqrt(Re_x) / {cf_coeff:.6} - 1 [%] per mesh at x = 0.25, 0.5, 0.75, 0.9:");
    for p in &m {
        let row: Vec<String> = STATIONS
            .iter()
            .map(|&x| format!("{:+.3}", pct(cf_sqrt_re(p, x), cf_coeff)))
            .collect();
        println!("   n = {:4}: {}", p.n, row.join("  "));
    }
    let fine = &m[2];
    for (id, x) in ["B1'a", "B1'b", "B1'c", "B1'd"].iter().zip(STATIONS) {
        c.at_most(
            &format!("{id} Cf sqrt(Re_x) at x={x} relative deviation"),
            (cf_sqrt_re(fine, x) / cf_coeff - 1.0).abs(),
            0.03,
        );
    }
    let scale = (0.5 / NU).sqrt() / 0.5; // eta = y sqrt(U/(nu x)) at x = 0.5
    println!("profile at x = 0.5 (n = {}): eta, u/U, Blasius f'", fine.n);
    let mut worst = 0.0f64;
    for (eta, f1) in &fp {
        let u = u_at(fine, eta / scale);
        println!("   eta {eta}: {u:.5} vs {f1:.5} ({:+.5})", u - f1);
        worst = worst.max((u - f1).abs());
    }
    c.at_most("B2' profile max abs(u/U - f')", worst, 0.02);
    let y_e = 10.0 / scale;
    let u_e = u_at(fine, y_e);
    println!("edge velocity at eta = 10: {u_e:.5}");
    let dstar_sim: f64 = fine
        .column
        .iter()
        .map(|&(y, u, dy)| {
            let (lo, hi) = (y - 0.5 * dy, (y + 0.5 * dy).min(y_e));
            (1.0 - u / u_e) * (hi - lo).max(0.0)
        })
        .sum();
    let coeff = dstar_sim * scale;
    println!(
        "delta* sqrt(U/(nu x)) = {coeff:.5} vs {dstar:.5} ({:+.3} %)",
        pct(coeff, dstar)
    );
    c.at_most("B3' delta* relative deviation", (coeff / dstar - 1.0).abs(), 0.03);
    let f: Vec<f64> = m.iter().map(|p| cf_sqrt_re(p, 0.5)).collect();
    let order = observed_order(f[0], f[1], f[2], 2.0);
    let gci = gci_fine(f[1], f[2], order, 2.0);
    println!(
        "Cf sqrt(Re_x)(0.5): {:.6}, {:.6}, {:.6}; observed order {order:.3}, GCI_fine {:.4} %",
        f[0],
        f[1],
        f[2],
        100.0 * gci
    );
    c.at_least("B4'p observed order", order, 1.0);
    c.at_most("B4'g GCI_fine", gci, 0.01);
    println!(
        "elapsed b1_b4_blasius_plate_f970_gate_sequence: {:.1} s",
        t0.elapsed().as_secs_f64()
    );
    c.finish();
}

/// ADR 1023 negative control NC1 (ignored, run once in the registered run): the plate starting at the fixed-velocity
/// inlet (no upstream section, ADR 0060's first set-up) on n = 160 must miss B1 at x = 0.5 (deviation above 0.03).
#[test]
#[ignore = "negative control of ADR 1023, run once: cargo test --release -p rcfd-api --test validation_blasius_plate_f970 -- --ignored nc1_"]
fn nc1_plate_at_inlet_misses_b1_f970() {
    let (fpp0, _, _) = reference();
    let p = run(MESHES[2], 0.0);
    let dev = (cf_sqrt_re(&p, 0.5) / (2.0 * fpp0) - 1.0).abs();
    println!("CHECK NC1 no upstream section n=160: B1 deviation at x=0.5 {dev:.5}, must exceed 0.03");
    assert!(dev > 0.03, "NC1: the control does not miss B1 ({dev})");
}
