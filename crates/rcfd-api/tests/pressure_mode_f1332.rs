//! F-1332 (ADR 1414), stage 1: the growth factor of the period-two pressure mode of steady `simplec` (ADR 0084), estimated on the
//! solver before the run. In the suite: the estimate on the doubly periodic boxes of ADR 0084 (V1) and its linearity (V2). The
//! measurement is one ignored test, `measure`, steered by the environment: `F1332_LIST` (a file with one line `name<TAB>case file`
//! each, or `name<TAB>box:<degrees>`), `F1332_K0` (ordinary iterations before the estimate), `F1332_M` (vectors), `F1332_TOL`
//! (relative tolerance of the linear solves, `run` for the run's own).

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::Vec3;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::simple::{BodyForce, Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::eigen_general::general_eigen;
use rcfd_mesh::gen::{box_2d, warp};
use std::sync::Arc;
use std::time::Instant;

/// One iteration of a solver with everything but velocity and pressure held fixed: an affine map of `(u, p)`.
struct Frozen<'a> {
    s: &'a mut SimpleSolver,
    phi: Vec<f64>,
    lagged: (Vec<f64>, Vec<f64>),
    /// `F(0)`.
    offset: Vec<f64>,
}

impl<'a> Frozen<'a> {
    fn new(s: &'a mut SimpleSolver) -> Self {
        s.settings.convection = ConvScheme::Upwind;
        s.linear_upwind_limiter = None;
        s.driver = None;
        s.pseudo_control = None;
        let (phi, lagged) = (s.phi.clone(), s.lagged_state());
        let mut f = Frozen {
            s,
            phi,
            lagged,
            offset: Vec::new(),
        };
        f.offset = f.iterate(&vec![0.0; 4 * f.s.geom.n_cells()]);
        f
    }

    fn iterate(&mut self, x: &[f64]) -> Vec<f64> {
        let n = self.s.geom.n_cells();
        for (c, u) in self.s.u.values.iter_mut().enumerate() {
            *u = [x[3 * c], x[3 * c + 1], x[3 * c + 2]];
        }
        self.s.p.values.copy_from_slice(&x[3 * n..]);
        self.s.phi.copy_from_slice(&self.phi);
        self.s.set_lagged_state(self.lagged.0.clone(), self.lagged.1.clone());
        self.s.iterate();
        self.s.history.clear();
        let mut y: Vec<f64> = self.s.u.values.iter().flatten().copied().collect();
        y.extend_from_slice(&self.s.p.values);
        y
    }

    /// `T v`.
    fn apply(&mut self, v: &[f64]) -> Vec<f64> {
        let mut y = self.iterate(v);
        y.iter_mut().zip(&self.offset).for_each(|(y, c)| *y -= c);
        y
    }
}

/// The Ritz values of `T` after some number of vectors.
#[derive(Debug, Clone, Copy, Default)]
struct Ritz {
    vectors: usize,
    /// Largest modulus among the values of period two.
    g: f64,
    /// Residual of its vector.
    residual: f64,
    /// Largest modulus of all.
    any: f64,
}

fn ritz(h: &[Vec<f64>], m: usize) -> Ritz {
    let a: Vec<f64> = (0..m)
        .flat_map(|i| (0..m).map(move |j| (i, j)))
        .map(|(i, j)| h[j].get(i).copied().unwrap_or(0.0))
        .collect();
    let e = general_eigen(&a, m).unwrap();
    let mut out = Ritz {
        vectors: m,
        ..Ritz::default()
    };
    for (z, y) in e.values.iter().zip(&e.vectors) {
        let r = z.re.hypot(z.im);
        out.any = out.any.max(r);
        if z.re < 0.0 && z.im.abs() <= 0.2 * z.re.abs() && r > out.g {
            out.g = r;
            out.residual = h[m - 1][m] * y[m - 1].re.hypot(y[m - 1].im);
        }
    }
    out
}

struct Estimate {
    steps: Vec<Ritz>,
    linearity: f64,
}

/// Arnoldi's method on the frozen map (ADR 1414, "The quantity"); the Ritz values after each number of vectors in `at`.
fn estimate(s: &mut SimpleSolver, at: &[usize]) -> Estimate {
    let geom = s.geom.clone();
    let (cc, vol) = (geom.mesh.cell_centres(), geom.mesh.cell_volumes());
    let n = geom.n_cells();
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for c in cc {
        for k in 0..3 {
            lo[k] = lo[k].min(c[k]);
            hi[k] = hi[k].max(c[k]);
        }
    }
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut v = vec![0.0; 4 * n];
    for (c, x) in cc.iter().enumerate() {
        for k in 0..3 {
            let len = hi[k] - lo[k];
            if geom.active[k] && len > 0.0 {
                v[3 * n + c] += (std::f64::consts::PI * (k + 1) as f64 * (x[k] - lo[k]) / len).cos();
            }
        }
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        v[3 * n + c] += 0.1 * ((seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5);
    }
    let mut t = Frozen::new(s);
    let first = t.apply(&v);
    let twice = t.apply(&v.iter().map(|x| 2.0 * x).collect::<Vec<_>>());
    let part = |y: &[f64], pressure: bool| -> f64 {
        (0..n)
            .map(|c| {
                vol[c]
                    * if pressure {
                        y[3 * n + c].powi(2)
                    } else {
                        (0..3).map(|k| y[3 * c + k].powi(2)).sum()
                    }
            })
            .sum()
    };
    let scale2 = part(&first, true) / part(&first, false).max(1e-300);
    let dot = |a: &[f64], b: &[f64]| -> f64 {
        (0..n)
            .map(|c| {
                vol[c]
                    * ((0..3).map(|k| a[3 * c + k] * b[3 * c + k]).sum::<f64>() + a[3 * n + c] * b[3 * n + c] / scale2)
            })
            .sum()
    };
    let gap: Vec<f64> = twice.iter().zip(&first).map(|(a, b)| a - 2.0 * b).collect();
    let linearity = (dot(&gap, &gap) / dot(&twice, &twice)).sqrt();
    let norm = dot(&v, &v).sqrt();
    let mut q = vec![v.iter().map(|x| x / norm).collect::<Vec<f64>>()];
    let mut h: Vec<Vec<f64>> = Vec::new();
    let mut steps = Vec::new();
    for m in 1..=at.iter().copied().max().unwrap() {
        let mut w = t.apply(&q[m - 1]);
        let mut col = vec![0.0; m + 1];
        for _ in 0..2 {
            for (i, qi) in q.iter().enumerate() {
                let a = dot(&w, qi);
                col[i] += a;
                w.iter_mut().zip(qi).for_each(|(w, q)| *w -= a * q);
            }
        }
        col[m] = dot(&w, &w).sqrt();
        w.iter_mut().for_each(|x| *x /= col[m]);
        h.push(col);
        q.push(w);
        if at.contains(&m) {
            steps.push(ritz(&h, m));
        }
    }
    Estimate { steps, linearity }
}

fn tighten(s: &mut SimpleSettings, tol: f64) {
    for c in [&mut s.momentum_solver, &mut s.pressure_solver] {
        c.tol_rel = tol;
        c.tol_abs = 0.0;
        c.max_iter = 20000;
    }
}

/// The doubly periodic sheared box of ADR 0084 (`w37a_jacobian.rs`, K40): 40 x 10 cells on 4 x 1, viscosity 0.5, body force
/// `nu k^2 sin(k y)`.
fn sheared_box(degrees: f64) -> SimpleSolver {
    let t = degrees.to_radians().tan();
    let m = warp(&box_2d(40, 10, 4.0, 1.0, true, true).unwrap(), |p| {
        [p[0] + t * p[1], p[1], p[2]]
    })
    .unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(m)).unwrap());
    let mut st = SimpleSettings::new(0.5, Coupling::Simplec);
    (st.convection, st.alpha_u, st.alpha_p) = (ConvScheme::Upwind, 0.9, 1.0);
    let k = 2.0 * std::f64::consts::PI;
    let force: Vec<Vec3> = geom
        .mesh
        .cell_centres()
        .iter()
        .map(|c| [0.5 * k * k * (k * c[1]).sin(), 0.0, 0.0])
        .collect();
    let (u, p) = (
        VectorField::uniform("U", &geom, [0.0; 3]),
        ScalarField::uniform("p", &geom, 0.0),
    );
    let mut s = SimpleSolver::new(geom, u, p, st);
    s.body_force = Some(BodyForce::from_cells(&s.geom, force));
    s
}

#[test]
fn v1_v2_the_boxes_of_adr_0084() {
    for (degrees, rho) in [(60.0, 1.0586), (70.0, 1.4411)] {
        let mut s = sheared_box(degrees);
        tighten(&mut s.settings, 1e-9);
        let e = estimate(&mut s, &[10, 20, 28, 40, 60]);
        println!("V1 {degrees}: {:?}, linearity {:.1e}", e.steps, e.linearity);
        let g = e.steps.last().unwrap().g;
        assert!((g - rho).abs() <= 0.01, "{degrees}: {g} against {rho}");
        assert!(e.linearity <= 1e-5, "{degrees}: {:e}", e.linearity);
    }
}

#[test]
#[ignore = "the measurement of ADR 1414, stage 1, steered by the environment"]
fn measure() {
    let env = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k} is not set"));
    let k0: usize = env("F1332_K0").parse().unwrap();
    let m: usize = env("F1332_M").parse().unwrap();
    let at: Vec<usize> = [10, 15, 19, 20, 25, 28, 30, 40, 60]
        .into_iter()
        .filter(|&x| x <= m)
        .collect();
    for line in std::fs::read_to_string(env("F1332_LIST")).unwrap().lines() {
        let (name, file) = line.split_once('\t').unwrap();
        let mut sim = Simulation::new(&Case::load(std::path::Path::new(file)).unwrap())
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let old_rule = sim.steep_faces("simplec").is_some_and(|f| f.at_risk());
        let t0 = Instant::now();
        for _ in 0..k0 {
            sim.step();
        }
        let per_iteration = t0.elapsed().as_secs_f64() / k0 as f64;
        let s = sim.simple_solver_mut().unwrap();
        if env("F1332_TOL") != "run" {
            tighten(&mut s.settings, env("F1332_TOL").parse().unwrap());
        }
        let t1 = Instant::now();
        let e = estimate(s, &at);
        println!(
            "MODE {name}\tcells {}\tk0 {k0}\told {}\tlin {:.1e}\ts/it {per_iteration:.3}\ts/map {:.3}\t{}",
            s.geom.n_cells(),
            if old_rule { "warned" } else { "silent" },
            e.linearity,
            t1.elapsed().as_secs_f64() / (m + 3) as f64,
            e.steps
                .iter()
                .map(|r| format!("{}: {:.5} ({:.1e}) any {:.4}", r.vectors, r.g, r.residual, r.any))
                .collect::<Vec<_>>()
                .join("\t")
        );
    }
}

#[test]
#[ignore = "writes the sheared channels of ADR 1414 to the folder F1332_MESHES"]
fn write_channels() {
    use rcfd_mesh::gen::{channel, Grading};
    let dir = std::path::PathBuf::from(std::env::var("F1332_MESHES").unwrap());
    for degrees in [53.0_f64, 57.0, 60.0, 62.0] {
        let t = degrees.to_radians().tan();
        let m = channel([40, 10, 1], [4.0, 1.0, 0.1], [Grading::Uniform; 3], true).unwrap();
        let m = warp(&m, |p| [p[0] + t * p[1], p[1], p[2]]).unwrap();
        rcfd_io::openfoam::write_dir(&m, &dir.join(format!("chan{degrees}"))).unwrap();
    }
}

/// Runs every case of `F1332_LIST` with the lines `F1332_SET` added to `[solver]` and writes the record of each iteration to
/// `F1332_OUT`: residuals, the product of successive pressure changes, and the alternating and smooth parts of ADR 1377.
#[test]
#[ignore = "the flow runs of ADR 1414, stage 1, steered by the environment"]
fn flow() {
    use std::fmt::Write as _;
    let set = std::env::var("F1332_SET").unwrap_or_default();
    let out = std::path::PathBuf::from(std::env::var("F1332_OUT").unwrap());
    std::fs::create_dir_all(&out).unwrap();
    for line in std::fs::read_to_string(std::env::var("F1332_LIST").unwrap())
        .unwrap()
        .lines()
    {
        let (name, file) = line.split_once('\t').unwrap();
        let text = std::fs::read_to_string(file).unwrap();
        assert_eq!(text.matches("[solver]\n").count(), 1, "{name}");
        let text = text.replace("[solver]\n", &format!("[solver]\n{set}\n"));
        let mut sim = Simulation::new(&Case::parse_toml(&text).unwrap()).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let mut p0 = sim.pressure().values.clone();
        let mut d0 = vec![0.0; p0.len()];
        let mut csv = String::from("iteration,res_u,res_p,alternation,alternating_rms,smooth_rms\n");
        let t0 = Instant::now();
        let last = loop {
            let st = sim.step();
            let p = &sim.pressure().values;
            let d: Vec<f64> = p.iter().zip(&p0).map(|(a, b)| a - b).collect();
            let sum = |f: &dyn Fn(f64, f64) -> f64| d.iter().zip(&d0).map(|(a, b)| f(*a, *b)).sum::<f64>();
            let (aa, bb, ab) = (sum(&|a, _| a * a), sum(&|_, b| b * b), sum(&|a, b| a * b));
            let rms = |x: f64| (0.25 * x.max(0.0) / d.len() as f64).sqrt();
            let _ = writeln!(
                csv,
                "{},{:e},{:e},{:.4},{:e},{:e}",
                st.index,
                st.res_u,
                st.res_p,
                ab / (aa * bb).sqrt().max(1e-300),
                rms(aa + bb - 2.0 * ab),
                rms(aa + bb + 2.0 * ab)
            );
            (p0, d0) = (p.clone(), d);
            if st.done || sim.divergence_json().is_some() {
                break st;
            }
        };
        std::fs::write(out.join(format!("{}.csv", name.replace(':', "_"))), csv).unwrap();
        let end = if sim.divergence_json().is_some() {
            "stopped by the guard"
        } else if sim.is_converged() {
            "converged"
        } else {
            "not converged"
        };
        println!(
            "FLOW {name}\t{end}\t{}\tu {:.1e}\tp {:.1e}\t{:.0} s",
            last.index,
            last.res_u,
            last.res_p,
            t0.elapsed().as_secs_f64()
        );
    }
}
