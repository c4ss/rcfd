//! ADR 1167 (F-041): the Spalart-Allmaras flat plate against the power law, with the two deviations of ADR 0014 removed
//! (a symmetry run-up ahead of the plate; linear-upwind nuTilde convection) and a mesh study on the nested NASA TMR grids.
//!
//! Runner: `flat_plate_sa.rs` (ADR 0014), copied; that file is not changed. Mesh builder, run-up and TMR axes: copied from
//! `w34c_sst_plate_hypotheses.rs` (ADR 0074). Every limit is registered in ADR 1167; a test that misses becomes a
//! `*_known_miss` record with its limits intact (rule 2).

use rcfd_core::vec3::Vec3;
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::simple::{Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, Symmetry, VectorField, ZeroGradient};
use rcfd_mesh::gen::{axis_coords, box_2d_graded, Grading};
use rcfd_mesh::layers::{first_cell_height_from_y_plus, flat_plate_u_tau};
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use rcfd_turb::SpalartAllmaras;
use std::sync::Arc;
use std::time::Instant;

const NU: f64 = 2.0e-7;
const TMR_AXES: &str = include_str!("../../../validation-data/reference/w34c_tmr_flatplate_545x385_axes.csv");
/// ADR 0014: CFL3D SA, `FlatPlate/SA/cf_cfl3d.dat` at x = 0.97.
const TMR_SA_CF_097: f64 = 2.70565e-3;
/// ADR 0014 measured Cf(0.97) on its 140 x 110 mesh, as printed.
const ADR0014_CF_097: f64 = 2.786e-3;
/// TMR `FlatPlate/SA/cf_convergence.dat` (ADR 1167): x station and Cf of CFL3D and FUN3D on 816, 3264, 13056 cells.
const X_CONV: f64 = 0.970084071;
const CFL3D: [f64; 3] = [2.79568508e-3, 2.72834697e-3, 2.71115173e-3];
const FUN3D: [f64; 3] = [2.66737774e-3, 2.69497594e-3, 2.70215403e-3];

fn power(x: f64) -> f64 {
    0.0576 * (x / NU).powf(-0.2)
}

fn white(x: f64) -> f64 {
    0.455 / (0.06 * x / NU).ln().powi(2)
}

struct Plate {
    /// (x, Cf, first-cell y+) of the plate's wall cells, sorted by x
    cf: Vec<(f64, f64, f64)>,
    iterations: usize,
    du: f64,
    change: f64,
    cells: usize,
    seconds: f64,
}

impl Plate {
    fn converged(&self) -> bool {
        self.change < 1e-6 && self.du < 1e-9
    }
    /// ADR 0014's `at`: linear interpolation between wall-cell centres.
    fn at(&self, x: f64) -> f64 {
        let i = self.cf.partition_point(|c| c.0 < x).clamp(1, self.cf.len() - 1);
        let (a, b) = (self.cf[i - 1], self.cf[i]);
        let t = (x - a.0) / (b.0 - a.0);
        a.1 * (1.0 - t) + b.1 * t
    }
}

/// ADR 0014's wall-normal grading of the 140 x 110 mesh.
fn adr0014_y_grading() -> Grading {
    let h1 = first_cell_height_from_y_plus(0.5, flat_plate_u_tau(1.0, NU, 2.0), NU);
    Grading::WallLayers {
        first: h1,
        growth: 1.1,
        layers: 70,
        both: false,
    }
}

/// 2-D mesh from node coordinates; the bottom faces with x-centre < 0 form the patch `run_up`, the others `ymin`.
fn mesh_from_axes(xs: &[f64], ys: &[f64]) -> Mesh {
    let (nx, ny) = (xs.len() - 1, ys.len() - 1);
    let pid = |i: usize, j: usize, k: usize| i + (nx + 1) * (j + (ny + 1) * k);
    let mut points: Vec<Vec3> = Vec::new();
    for z in [0.0, 2.0 / nx as f64] {
        for &y in ys {
            for &x in xs {
                points.push([x, y, z]);
            }
        }
    }
    let names = ["xmin", "xmax", "ymin", "ymax", "frontAndBack", "run_up"];
    let mut specs: Vec<BoundarySpec> = names
        .iter()
        .map(|n| BoundarySpec {
            name: n.to_string(),
            kind: if *n == "frontAndBack" {
                PatchKind::Empty
            } else {
                PatchKind::Wall
            },
            faces: vec![],
        })
        .collect();
    let mut cells = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            let p: Vec<usize> = (0..8).map(|c| pid(i + (c & 1), j + ((c >> 1) & 1), c >> 2)).collect();
            let faces = vec![
                vec![p[0], p[2], p[6], p[4]],
                vec![p[1], p[3], p[7], p[5]],
                vec![p[0], p[1], p[5], p[4]],
                vec![p[2], p[3], p[7], p[6]],
                vec![p[0], p[1], p[3], p[2]],
                vec![p[4], p[5], p[7], p[6]],
            ];
            let free = [i == 0, i + 1 == nx, j == 0, j + 1 == ny, true, true];
            for (d, f) in faces.iter().enumerate() {
                if free[d] {
                    let slot = if d == 2 && 0.5 * (xs[i] + xs[i + 1]) < 0.0 {
                        5
                    } else {
                        d.min(4)
                    };
                    specs[slot].faces.push(f.clone());
                }
            }
            cells.push(faces);
        }
    }
    specs.retain(|s| !s.faces.is_empty());
    Mesh::from_cell_faces(points, &cells, &specs).unwrap()
}

/// `n_up` cells over [-1/3, 0], geometric, the cell next to x = 0 equal to the first plate cell.
fn with_run_up(xs: &[f64], n_up: usize) -> Vec<f64> {
    let (len, d0) = (1.0 / 3.0, xs[1] - xs[0]);
    let total = |r: f64| (0..n_up).map(|i| d0 * r.powi(i as i32)).sum::<f64>();
    let (mut lo, mut hi) = (1.0, 2.0);
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if total(mid) < len {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let r = 0.5 * (lo + hi);
    let mut up = vec![0.0];
    let mut x = 0.0;
    for i in 0..n_up {
        x -= d0 * r.powi(i as i32);
        up.push(x);
    }
    *up.last_mut().unwrap() = -len;
    up.reverse();
    up.extend_from_slice(&xs[1..]);
    up
}

/// TMR grid of `level` (2 = 137 x 97, 3 = 69 x 49, 4 = 35 x 25 nodes): every 2^level-th node of the vendored axes.
fn tmr_axes(level: u32) -> (Vec<f64>, Vec<f64>) {
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    for l in TMR_AXES.lines().skip(1) {
        let c: Vec<&str> = l.split(',').collect();
        let v: f64 = c[2].parse().unwrap();
        if c[0] == "x" {
            xs.push(v);
        } else {
            ys.push(v);
        }
    }
    let step = 1usize << level;
    let pick = |a: &[f64]| a.iter().step_by(step).copied().collect::<Vec<f64>>();
    (pick(&xs), pick(&ys))
}

/// ADR 0014's runner on `mesh`; with a `run_up` patch the run-up is a symmetry plane and the corrected component diagonal
/// is on (ADR 0074 amendment 1).
fn run(mesh: Mesh, turb_convection: ConvScheme, max_it: usize) -> Plate {
    let t0 = Instant::now();
    let has_run_up = mesh.patch("run_up").is_some();
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut u = VectorField::uniform("U", &geom, [1.0, 0.0, 0.0]);
    u.set_bc(&geom, "xmin", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
        .unwrap();
    u.set_bc(&geom, "ymin", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    u.set_bc(&geom, "ymax", Box::new(Symmetry)).unwrap();
    u.set_bc(&geom, "xmax", Box::new(ZeroGradient)).unwrap();
    if has_run_up {
        u.set_bc(&geom, "run_up", Box::new(Symmetry)).unwrap();
    }
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut st = SimpleSettings::new(NU, Coupling::Simplec);
    st.alpha_u = 0.8;
    st.convection = ConvScheme::LinearUpwind;
    let mut flow = SimpleSolver::new(geom.clone(), u, p, st);
    flow.component_diag_correction = has_run_up;
    let nt_in = 3.0 * NU;
    let mut model = SpalartAllmaras::new(geom.clone(), NU, &["ymin"], nt_in).unwrap();
    model.relax_turb = 0.6;
    model.convection = turb_convection;
    model
        .nutilde
        .set_bc(&geom, "xmin", Box::new(FixedValue::scalar(nt_in)))
        .unwrap();
    if has_run_up {
        model.nutilde.set_bc(&geom, "run_up", Box::new(ZeroGradient)).unwrap();
    }
    let (mut iterations, mut change, mut du) = (0, f64::INFINITY, f64::INFINITY);
    for it in 0..max_it {
        change = model.update(&flow.u, &flow.phi);
        flow.nu_face = Some(model.nu_face());
        let info = flow.iterate();
        iterations = it + 1;
        du = info.max_du;
        if !info.res_u.is_finite() {
            break;
        }
        if it > 200 && du < 1e-9 && change < 1e-6 {
            break;
        }
    }
    let wall: Vec<usize> = geom.mesh.patch("ymin").unwrap().faces().collect();
    let mut cf = Vec::new();
    for (&(f, nutw), &face) in model.wall_nut.iter().zip(&wall) {
        assert_eq!(f, face);
        let c = geom.mesh.owner()[f];
        let y = geom.dn[f - geom.n_internal];
        let tau = (NU + nutw) * flow.u.values[c][0] / y;
        cf.push((geom.mesh.cell_centres()[c][0], 2.0 * tau, tau.sqrt() * y / NU));
    }
    cf.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    Plate {
        cf,
        iterations,
        du,
        change,
        cells: geom.n_cells(),
        seconds: t0.elapsed().as_secs_f64(),
    }
}

fn adr0014_mesh() -> Mesh {
    box_2d_graded(
        140,
        110,
        2.0,
        1.0,
        [Grading::Expansion(8.0), adr0014_y_grading()],
        false,
        false,
    )
    .unwrap()
}

fn adr0014_mesh_with_run_up() -> Mesh {
    let xs = axis_coords(140, 2.0, Grading::Expansion(8.0)).unwrap();
    let ys = axis_coords(110, 1.0, adr0014_y_grading()).unwrap();
    mesh_from_axes(&with_run_up(&xs, 28), &ys)
}

/// The rows of one test: each prints its number and pass or MISS; `finish` asserts once.
#[derive(Default)]
struct Rows(Vec<String>);

impl Rows {
    fn row(&mut self, name: &str, ok: bool, text: String) {
        println!("[{name}] {text}: {}", if ok { "pass" } else { "MISS" });
        if !ok {
            self.0.push(format!("{name}: {text}"));
        }
    }
    fn converged(&mut self, name: &str, p: &Plate) {
        self.row(
            name,
            p.converged(),
            format!(
                "{} cells, {} iterations, du {:.2e}, dnut {:.2e}, {:.1} s",
                p.cells, p.iterations, p.du, p.change, p.seconds
            ),
        );
    }
    fn s1(&mut self, name: &str, p: &Plate) {
        let d = p.at(0.97) / TMR_SA_CF_097 - 1.0;
        self.row(
            &format!("{name} S1"),
            d.abs() < 0.05,
            format!("Cf(0.97) {:.6e}, {:+.3}% vs TMR SA", p.at(0.97), 100.0 * d),
        );
    }
    fn s2(&mut self, name: &str, p: &Plate) {
        for x in [0.4, 0.6, 1.0] {
            let d = p.at(x) / power(x) - 1.0;
            self.row(
                &format!("{name} S2"),
                d.abs() < 0.05,
                format!("x {x}: Cf {:.6e}, {:+.3}% vs power law", p.at(x), 100.0 * d),
            );
        }
    }
    fn s3(&mut self, name: &str, p: &Plate) {
        for x in [0.4, 0.6, 0.97, 1.0] {
            let d = p.at(x) / white(x) - 1.0;
            self.row(
                &format!("{name} S3"),
                d.abs() < 0.05,
                format!("x {x}: Cf {:.6e}, {:+.3}% vs White", p.at(x), 100.0 * d),
            );
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed rows: {:#?}", self.0);
    }
}

/// Reported, not asserted.
fn report(label: &str, p: &Plate) {
    for x in [0.4, 0.6, 0.97, 1.0, 1.4, 1.99] {
        let i = p.cf.partition_point(|c| c.0 < x).min(p.cf.len() - 1);
        println!(
            "[{label}] x {x:.2} Cf {:.6e} power {:+.2}% White {:+.2}% TMR SA {:+.2}% first-cell y+ {:.2}",
            p.at(x),
            100.0 * (p.at(x) / power(x) - 1.0),
            100.0 * (p.at(x) / white(x) - 1.0),
            100.0 * (p.at(x) / TMR_SA_CF_097 - 1.0),
            p.cf[i].2
        );
    }
}

/// The three TMR grids 816, 3264, 13056 cells (coarse first), run in parallel threads.
fn tmr_runs(turb_convection: ConvScheme) -> Vec<Plate> {
    let runs: Vec<Plate> = std::thread::scope(|s| {
        let hs: Vec<_> = [4u32, 3, 2]
            .iter()
            .map(|&l| {
                s.spawn(move || {
                    let (xs, ys) = tmr_axes(l);
                    run(mesh_from_axes(&xs, &ys), turb_convection, 14000)
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for (i, r) in runs.iter().enumerate() {
        report(&format!("TMR {} cells", r.cells), r);
        let c = r.at(X_CONV);
        println!(
            "[TMR {} cells] Cf({X_CONV}) {c:.6e}: {:+.3}% vs CFL3D, {:+.3}% vs FUN3D on the same grid",
            r.cells,
            100.0 * (c / CFL3D[i] - 1.0),
            100.0 * (c / FUN3D[i] - 1.0)
        );
    }
    runs
}

/// Monotone convergence and the Richardson value of a nested sequence (coarse first, ratio 2), ADR 1167 "Design".
fn richardson(f: [f64; 3]) -> Option<(f64, f64)> {
    let (e32, e21) = (f[1] - f[0], f[2] - f[1]);
    if e32 * e21 > 0.0 && e21.abs() < e32.abs() {
        let p = (e32 / e21).ln() / 2f64.ln();
        Some((p, f[2] - e21 / (2f64.powf(p) - 1.0)))
    } else {
        None
    }
}

fn tmr_s2(name: &str, turb_convection: ConvScheme) {
    let runs = tmr_runs(turb_convection);
    let mut rows = Rows::default();
    for r in &runs {
        rows.converged(&format!("{name} conv"), r);
    }
    for x in [X_CONV, 1.0] {
        let f = [runs[0].at(x), runs[1].at(x), runs[2].at(x)];
        let rich = richardson(f);
        rows.row(
            &format!("{name} monotone"),
            rich.is_some(),
            format!(
                "x {x}: {:.6e} {:.6e} {:.6e}, order and Richardson value {rich:?}",
                f[0], f[1], f[2]
            ),
        );
        if x == 1.0 {
            let ok = rich.is_some_and(|(_, v)| (v / power(1.0) - 1.0).abs() < 0.05);
            let d = rich.map(|(_, v)| 100.0 * (v / power(1.0) - 1.0));
            rows.row(
                &format!("{name} S2 Richardson"),
                ok,
                format!("x 1.0: {d:?} % vs power law"),
            );
        }
    }
    rows.s2(&format!("{name} finest"), &runs[2]);
    rows.finish();
}

fn tmr_s1_s3(name: &str, turb_convection: ConvScheme) {
    let runs = tmr_runs(turb_convection);
    let mut rows = Rows::default();
    for r in &runs {
        rows.converged(&format!("{name} conv"), r);
    }
    let d = runs[2].at(X_CONV) / CFL3D[2] - 1.0;
    rows.row(
        &format!("{name} same grid"),
        d.abs() <= 0.01,
        format!(
            "13056 cells: Cf({X_CONV}) {:.6e}, {:+.3}% vs CFL3D {:.6e}",
            runs[2].at(X_CONV),
            100.0 * d,
            CFL3D[2]
        ),
    );
    rows.s1(&format!("{name} finest"), &runs[2]);
    rows.s3(&format!("{name} finest"), &runs[2]);
    rows.finish();
}

/// R0 and NC1: ADR 0014's set-up gives its printed Cf(0.97), and the S2 check sees its miss at x = 1.0.
#[test]
fn f041_p0_adr0014_set_up_reproduced() {
    let p = run(adr0014_mesh(), ConvScheme::Upwind, 8000);
    report("P0", &p);
    let mut rows = Rows::default();
    rows.converged("P0 conv", &p);
    let c = p.at(0.97);
    rows.row(
        "P0 R0",
        (c - ADR0014_CF_097).abs() <= 5e-7,
        format!("Cf(0.97) {c:.7e} vs ADR 0014 {ADR0014_CF_097:e}"),
    );
    let d = p.at(1.0) / power(1.0) - 1.0;
    rows.row(
        "P0 NC1",
        d.abs() >= 0.05,
        format!("S2 at x 1.0 reports a miss: {:+.3}%", 100.0 * d),
    );
    rows.finish();
}

#[test]
fn f041_p1_run_up_s2_power_law() {
    let p = run(adr0014_mesh_with_run_up(), ConvScheme::Upwind, 14000);
    report("P1", &p);
    let mut rows = Rows::default();
    rows.converged("P1 conv", &p);
    rows.s2("P1", &p);
    rows.finish();
}

/// KNOWN MISS (ADR 1167, gate run 49899680203): converged (2024 iterations); S1 +1.300 % passes; S3 -6.247 / -5.477 /
/// -4.653 / -4.603 % at x 0.4 / 0.6 / 0.97 / 1.0 misses at 0.4 and 0.6. Limits unchanged.
#[test]
#[ignore = "KNOWN MISS: S3 against White at x 0.4 and 0.6, registered band 5 %"]
fn f041_p1_run_up_s1_s3_known_miss() {
    let p = run(adr0014_mesh_with_run_up(), ConvScheme::Upwind, 14000);
    report("P1", &p);
    let mut rows = Rows::default();
    rows.converged("P1 conv", &p);
    rows.s1("P1", &p);
    rows.s3("P1", &p);
    rows.finish();
}

/// KNOWN MISS (ADR 1167, gate run 49899680203): converged (2188 iterations); S2 +0.916 / +2.773 / +5.356 % at x 0.4 /
/// 0.6 / 1.0 misses at 1.0 (linear-upwind nuTilde alone moves Cf(0.97) by +1.8e-6). Limits unchanged.
#[test]
#[ignore = "KNOWN MISS: S2 against the power law at x 1.0, +5.356 %, registered band 5 %"]
fn f041_p2_linear_upwind_s2_power_law_known_miss() {
    let p = run(adr0014_mesh(), ConvScheme::LinearUpwind, 8000);
    report("P2", &p);
    let mut rows = Rows::default();
    rows.converged("P2 conv", &p);
    rows.s2("P2", &p);
    rows.finish();
}

#[test]
fn f041_p2_linear_upwind_s1_s3() {
    let p = run(adr0014_mesh(), ConvScheme::LinearUpwind, 8000);
    report("P2", &p);
    let mut rows = Rows::default();
    rows.converged("P2 conv", &p);
    let c = p.at(0.97);
    rows.row(
        "P2 scheme acts",
        (c - ADR0014_CF_097).abs() > 5e-7,
        format!("Cf(0.97) {c:.7e} vs ADR 0014 {ADR0014_CF_097:e}"),
    );
    rows.s1("P2", &p);
    rows.s3("P2", &p);
    rows.finish();
}

/// KNOWN MISS (ADR 1167, gate run 49899680203): the 816-cell grid ends in a limit cycle (14000 iterations, du 6.84e-4);
/// Cf(0.970084) 2.735235e-3 / 2.732871e-3 / 2.734063e-3 is not monotone, so no Richardson value; the finest grid passes S2
/// (-1.763 / +0.373 / +3.353 %). Limits unchanged.
#[test]
#[ignore = "KNOWN MISS: the 816-cell grid does not converge and the sequence is not monotone"]
fn f041_p3_tmr_grids_s2_power_law_known_miss() {
    tmr_s2("P3", ConvScheme::Upwind);
}

/// KNOWN MISS (ADR 1167, gate run 49899680203): the 816-cell grid does not converge (du 6.84e-4); finest grid +0.845 % against
/// CFL3D on the same grid and S1 +1.051 % pass; S3 -6.567 / -5.762 / -4.887 / -4.835 % misses at x 0.4 and 0.6. Limits unchanged.
#[test]
#[ignore = "KNOWN MISS: the 816-cell grid does not converge; S3 against White at x 0.4 and 0.6"]
fn f041_p3_tmr_grids_s1_s3_known_miss() {
    tmr_s1_s3("P3", ConvScheme::Upwind);
}

/// KNOWN MISS (ADR 1167, gate run 49899680203): the 816-cell grid does not converge (du 6.83e-4); every other row passes:
/// monotone, order 1.109 (x 0.970084) and 1.079 (x 1.0), Richardson value +3.168 % against the power law at x 1.0, finest grid
/// S2 -1.716 / +0.397 / +3.332 %. Limits unchanged.
#[test]
#[ignore = "KNOWN MISS: the 816-cell grid does not converge"]
fn f041_p4_tmr_grids_linear_upwind_s2_power_law_known_miss() {
    tmr_s2("P4", ConvScheme::LinearUpwind);
}

/// KNOWN MISS (ADR 1167, gate run 49899680203): the 816-cell grid does not converge (du 6.83e-4); finest grid +0.828 % against
/// CFL3D on the same grid and S1 +1.034 % pass; S3 -6.523 / -5.740 / -4.904 / -4.854 % misses at x 0.4 and 0.6. Limits unchanged.
#[test]
#[ignore = "KNOWN MISS: the 816-cell grid does not converge; S3 against White at x 0.4 and 0.6"]
fn f041_p4_tmr_grids_linear_upwind_s1_s3_known_miss() {
    tmr_s1_s3("P4", ConvScheme::LinearUpwind);
}
