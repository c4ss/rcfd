//! F-028 (ADR 1331): v on the horizontal centreline of the lid-driven cavity at Re 400 and 1000 against Table II of Ghia, Ghia and
//! Shin (1982), on the meshes of the u comparison (`cavity.rs`, ADR 0060). Limit: 0.02 of the lid speed at every point.
//!
//! The point Re 400, x = 0.9063 is a misprint of the printed table (ADR 0064) and is not scored. Where the copies of the table
//! differ, the error counts against the reading that is further away.

use rcfd_fv::convection::{ConvScheme, TvdLimiter};
use rcfd_fv::simple::{Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::{FixedValue, FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::cavity_2d;
use std::path::Path;
use std::sync::Arc;

const LIMIT: f64 = 0.02;
const MISPRINT: (f64, f64) = (400.0, 0.9063);
/// (Re, x, the other reading of the value) of ADR 0064.
const OTHER_READING: [(f64, f64, f64); 2] = [(400.0, 0.5, 0.05188), (1000.0, 0.9063, -0.515)];

/// The column of `re` of a table of the reference folder, as (station, value), without the walls.
fn table(name: &str, re: f64) -> Vec<(f64, f64)> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../validation-data/reference")
        .join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines();
    let head = lines.next().unwrap();
    let col = head.split(',').position(|h| h.ends_with(&format!("_Re{re}"))).unwrap();
    let rows = lines.filter(|l| !l.trim().is_empty()).map(|l| {
        let v: Vec<f64> = l.split(',').map(|x| x.trim().parse().unwrap()).collect();
        (v[0], v[col])
    });
    let inner: Vec<(f64, f64)> = rows.filter(|r| r.0 > 0.0 && r.0 < 1.0).collect();
    assert_eq!(inner.len(), 15, "{name}");
    inner
}

fn table_v(re: f64) -> Vec<(f64, f64)> {
    table("w31c_ghia1982_v_centerline_read.csv", re)
}

/// 4-point Lagrange interpolation on sorted abscissae, as in `cavity.rs`.
fn lagrange(xs: &[f64], ys: &[f64], x: f64) -> f64 {
    let n = xs.len();
    let j = xs.partition_point(|&v| v < x).saturating_sub(2).min(n - 4);
    let (px, py) = (&xs[j..j + 4], &ys[j..j + 4]);
    (0..4)
        .map(|a| {
            let others = (0..4).filter(|&b| b != a);
            py[a] * others.map(|b| (x - px[b]) / (px[a] - px[b])).product::<f64>()
        })
        .sum()
}

struct Run {
    re: f64,
    n: usize,
    /// Abscissae of a centreline: the walls and the cell centres.
    s: Vec<f64>,
    u: Vec<f64>,
    v: Vec<f64>,
}

impl Run {
    fn v_at(&self, x: f64) -> f64 {
        lagrange(&self.s, &self.v, x)
    }

    /// The error of v at a station, against the reading of the table that is further away.
    fn error(&self, x: f64, reference: f64) -> f64 {
        let v = self.v_at(x);
        let other = OTHER_READING.iter().filter(|o| o.0 == self.re && o.1 == x);
        other.map(|o| (v - o.2).abs()).fold((v - reference).abs(), f64::max)
    }

    /// The scored points: station, table value, value of the run, error.
    fn scored(&self) -> Vec<(f64, f64, f64, f64)> {
        let points = table_v(self.re).into_iter();
        points
            .filter(|p| (self.re, p.0) != MISPRINT)
            .map(|(x, r)| (x, r, self.v_at(x), self.error(x, r)))
            .collect()
    }

    fn u_error(&self) -> f64 {
        let points = table("w31c_ghia1982_u_centerline_read.csv", self.re).into_iter();
        points
            .map(|(y, r)| (lagrange(&self.s, &self.u, y) - r).abs())
            .fold(0.0, f64::max)
    }
}

/// Case and sampling of `cavity.rs` and `validation_cavity_ghia.rs`; row C: it converges.
fn solve(re: f64, n: usize) -> Run {
    let geom = Arc::new(FvGeometry::new(Arc::new(cavity_2d(n, 1.0).unwrap())).unwrap());
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    u.set_bc(&geom, "lid", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
        .unwrap();
    u.set_bc(&geom, "walls", Box::new(FixedValue::vector([0.0; 3])))
        .unwrap();
    let p = ScalarField::uniform("p", &geom, 0.0);
    let mut set = SimpleSettings::new(1.0 / re, Coupling::Simplec);
    set.convection = if re == 1000.0 {
        ConvScheme::Tvd(TvdLimiter::VanLeer)
    } else {
        ConvScheme::LinearUpwind
    };
    let mut solver = SimpleSolver::new(geom, u, p, set);
    let t0 = std::time::Instant::now();
    let sum = solver.run(12000, 1e-7);
    println!(
        "Re {re} n {n}: {} iterations, converged {}, max_du {:.2e}, {:.1} s",
        sum.iterations,
        sum.converged,
        sum.last.max_du,
        t0.elapsed().as_secs_f64()
    );
    assert!(sum.converged, "C: Re {re} n {n} did not converge");
    let centres = solver.geom.mesh.cell_centres();
    let h = 1.0 / n as f64;
    // the mean of the two cell lines beside 0.5 (n is even), between the wall values
    let line = |comp: usize, lid: f64| {
        let (along, across) = (1 - comp, comp);
        let mut out = vec![0.0; n + 2];
        for (c, x) in centres.iter().enumerate() {
            if (x[across] - 0.5).abs() < 0.75 * h {
                out[1 + (x[along] / h) as usize] += 0.5 * solver.u.values[c][comp];
            }
        }
        out[n + 1] = lid;
        out
    };
    let mut s: Vec<f64> = (0..n + 2).map(|i| (i as f64 - 0.5) * h).collect();
    (s[0], s[n + 1]) = (0.0, 1.0);
    let (u, v) = (line(0, 1.0), line(1, 0.0));
    Run { re, n, s, u, v }
}

/// Prints the points of a run and rows T and U; the largest error of v over the scored points.
fn report(r: &Run) -> f64 {
    let points = r.scored();
    assert_eq!(points.len(), if r.re == 400.0 { 14 } else { 15 });
    let (mut worst, mut at, mut sum) = (0.0, 0.0, 0.0);
    for &(x, reference, v, e) in &points {
        println!("  x {x:.4}: Ghia {reference:9.5}, v {v:9.5}, error {e:.5}");
        sum += e * e;
        if e > worst {
            (worst, at) = (e, x);
        }
    }
    if r.re == MISPRINT.0 {
        let printed = table_v(r.re).iter().find(|p| p.0 == MISPRINT.1).unwrap().1;
        let v = r.v_at(MISPRINT.1);
        println!(
            "  x {:.4}: misprint {printed:.5}, v {v:.5}, error {:.5}, not scored",
            MISPRINT.1,
            (v - printed).abs()
        );
    }
    let rms = (sum / points.len() as f64).sqrt();
    println!(
        "T Re {} n {}: v largest error {worst:.5} at x {at}, RMS {rms:.5}; u largest error {:.5}",
        r.re,
        r.n,
        r.u_error()
    );
    worst
}

/// Row T: the observed order of v from three meshes, by the RMS difference at the scored points.
fn order(runs: [&Run; 3]) {
    let d = |a: &Run, b: &Run| {
        let p = a.scored();
        (p.iter().map(|q| (q.2 - b.v_at(q.0)).powi(2)).sum::<f64>() / p.len() as f64).sqrt()
    };
    let (d1, d2) = (d(runs[0], runs[1]), d(runs[1], runs[2]));
    println!(
        "T Re {}: RMS differences of v between meshes {d1:.5}, {d2:.5}; observed order {:.2}",
        runs[0].re,
        (d1 / d2).log2()
    );
}

fn check(r: &Run, recorded_u: f64) {
    let worst = report(r);
    assert!(
        worst <= LIMIT,
        "V: Re {} n {}: v error {worst:.5} above {LIMIT}",
        r.re,
        r.n
    );
    let u = r.u_error();
    assert!(
        (u - recorded_u).abs() <= 1e-4,
        "U: u error {u:.5}, recorded {recorded_u}"
    );
}

#[test]
fn v4_re400_v_profile_on_the_mesh_of_the_item() {
    let r = solve(400.0, 80);
    check(&r, 0.00326);
    // N: the columns of the other Reynolds numbers are refused by the same measure
    for re in [100.0, 1000.0] {
        let e = table_v(re)
            .iter()
            .map(|p| (r.v_at(p.0) - p.1).abs())
            .fold(0.0, f64::max);
        println!("N: against the column of Re {re}: {e:.5}");
        assert!(e > LIMIT, "N: Re {re}");
    }
}

#[test]
#[ignore = "heavy: n = 128, 139 s beside other work; cargo test --release -p rcfd-fv --test cavity_v_profiles_f028 -- --ignored"]
fn v10_re1000_v_profile_with_the_mesh_sequence() {
    let runs = [32, 64, 128].map(|n| solve(1000.0, n));
    report(&runs[0]);
    report(&runs[1]);
    order([&runs[0], &runs[1], &runs[2]]);
    check(&runs[2], 0.00444);
}

#[test]
#[ignore = "heavy: n = 160; cargo test --release -p rcfd-fv --test cavity_v_profiles_f028 -- --ignored"]
fn v4_re400_v_profile_with_the_mesh_sequence() {
    let runs = [40, 80, 160].map(|n| solve(400.0, n));
    report(&runs[0]);
    report(&runs[1]);
    order([&runs[0], &runs[1], &runs[2]]);
    check(&runs[2], 0.00184);
}
