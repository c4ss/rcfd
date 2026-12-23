// ADR 1377: the record of this file, the primary ADR of its tests.
//! F-1310 (ADR 1377): why the flow of `cases/axial_fan_sector` grows on the `h_slit` passage with every key of `mesh.fan` at its
//! default. In the suite: the meshes of the study (P1), the locator of the growing cells (N1) and that every variant is a valid
//! case. The flow runs are one ignored test, `run_one_variant`, that reads the variant from the environment:
//!
//! `F1310_RUN` (a name of [`variant`], several joined by `+`), `F1310_MESH` (`M1`, `M2`, `M3`, `D`, `S`), `F1310_ITER`,
//! `F1310_OUT` (folder of the record), `F1310_MINUTES` (the run stops itself), `F1310_START` (checkpoint to go on from),
//! `F1310_CASE_ONLY` (write the case and stop).

use rcfd_api::case::Case;
use rcfd_api::fan_case::spec_of;
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_core::vec3::Vec3;
use rcfd_mesh::quality::check_mesh;
use std::fmt::Write as _;
use std::path::PathBuf;

const SHIPPED: &str = include_str!("../../../cases/axial_fan_sector/axial_fan_sector.toml");

const FAN01: &str = include_str!("../../../example-projects/axial-fan/cases/fan01-passage-upwind.toml");

/// Reports added to every case: torque on the blade about the axis, pressure at inlet and outlet (as in ADR 1365 F1).
const REPORTS: &str = "\n[reports.torque]\ntype = \"moment\"\npatch = \"blade\"\ndirection = [0.0, 0.0, 1.0]\n[reports.p_in]\ntype = \"area_average\"\npatch = \"inlet\"\n[reports.p_out]\ntype = \"area_average\"\npatch = \"outlet\"\n";

/// The `mesh.fan` lines of a mesh of the study. `S` is the shipped case's own mesh.
fn mesh_lines(mesh: &str) -> String {
    let counts = |u: usize, c: usize, d: usize, s: usize, g: usize| {
        format!("n_up = {u}\nn_chord = {c}\nn_down = {d}\nn_side = {s}\nn_gap = {g}\nn_span = 22\nn_bl = 2\n")
    };
    match mesh {
        "M3" => counts(8, 10, 8, 8, 8),
        "M2" => counts(10, 12, 10, 10, 8),
        "M1" => counts(14, 16, 14, 12, 10),
        "D" => String::new(),
        "S" => {
            let (_, rest) = SHIPPED.split_once("[mesh.fan]").unwrap();
            rest.split_once("[physics]").unwrap().0.to_string()
        }
        // n_up-n_chord-n_down-n_side-n_gap-n_span-n_bl
        m => {
            let v: Vec<&str> = m.split('-').collect();
            assert_eq!(v.len(), 7, "unknown mesh {m}");
            let keys = ["n_up", "n_chord", "n_down", "n_side", "n_gap", "n_span", "n_bl"];
            keys.iter().zip(v).map(|(k, v)| format!("{k} = {v}\n")).collect()
        }
    }
}

/// The one change of each run of the table of ADR 1377: a line for `mesh.fan`, a line for `solver`, or an edit of the flow.
#[derive(Default)]
struct Change {
    fan: &'static str,
    solver: &'static str,
    edits: &'static [(&'static str, &'static str)],
}

/// The mesh of the study.
const STUDY: &str = "D";

const VARIANTS: [&str; 17] = [
    "G", "C", "G1", "C1", "T", "K1", "K2", "K2a", "K3", "K4", "K5", "K6", "K7", "K8", "K9", "K10", "R0",
];

fn variant(name: &str) -> Change {
    let fan = |fan| Change {
        fan,
        ..Change::default()
    };
    let solver = |solver| Change {
        solver,
        ..Change::default()
    };
    let edits = |edits| Change {
        edits,
        ..Change::default()
    };
    match name {
        "G" => Change::default(),
        "C" => fan("span_grading = \"capped\"\n"),
        "G1" => fan("n_mid = 1\n"),
        "C1" => fan("n_mid = 1\nspan_grading = \"capped\"\n"),
        "T" => fan("trunc_te = 0.03\n"),
        "K1" => solver("velocity_correction = \"face_flux\"\n"),
        "K2" => solver("alpha_p = 0.5\n"),
        "K2a" => solver("alpha_p = 0.95\n"),
        "K3" => solver("pressure_interpolation = \"skew_corrected\"\n"),
        "K4" => solver("simplec_boundary_compensation = true\n"),
        "K5" => solver("non_orthogonal_correctors = 2\nsimplec_non_orthogonal_compensation = true\n"),
        "K6" => Change {
            solver: "alpha_u = 0.7\nalpha_p = 0.3\n",
            edits: &[("algorithm = \"simplec\"", "algorithm = \"simple\"")],
            ..Change::default()
        },
        "K7" => solver("alpha_u = 0.7\n"),
        // set on the solver, see `tight`
        "K8" => Change::default(),
        "K9" => solver("pseudo_mode = \"physical\"\npseudo_dt = 0.05\n"),
        "K10" => edits(&[("centrifugal = true", "centrifugal = false")]),
        "R0" => edits(&[
            ("\"20.0 [1/s] * y\"", "\"0.0 [1/s] * y\""),
            ("\"-20.0 [1/s] * x\"", "\"0.0 [1/s] * x\""),
            ("angular_velocity = 20.0", "angular_velocity = 0.0"),
        ]),
        n => panic!("unknown run {n}"),
    }
}

/// The case text of the run `names` (joined by `+`) on `mesh`.
fn case_text(names: &str, mesh: &str) -> String {
    if mesh == "U" {
        // the example project's own case, its settings and reports untouched but for the solver line of the run
        let solver: String = names.split('+').map(|n| variant(n).solver).collect();
        assert_eq!(FAN01.matches("[solver]\n").count(), 1);
        return FAN01.replace("[solver]\n", &format!("[solver]\n{solver}"));
    }
    let (head, rest) = SHIPPED.split_once("[mesh.fan]").unwrap();
    let (_, flow) = rest.split_once("[physics]").unwrap();
    let (mut fan, mut flow, mut solver) = (mesh_lines(mesh), flow.to_string(), String::new());
    for c in names.split('+').map(variant) {
        fan.push_str(c.fan);
        solver.push_str(c.solver);
        for (a, b) in c.edits {
            assert_eq!(flow.matches(a).count(), 1, "{names}: {a}");
            flow = flow.replace(a, b);
        }
    }
    let flow = flow.replace("[solver]\n", &format!("[solver]\n{solver}"));
    format!("{head}[mesh.fan]\n{fan}[physics]{flow}{REPORTS}")
}

fn case(names: &str, mesh: &str) -> Case {
    Case::parse_toml(&case_text(names, mesh)).unwrap_or_else(|e| panic!("{names} on {mesh}: {e:?}"))
}

const REGIONS: [&str; 9] = [
    "te_band",
    "le_band",
    "tip_gap",
    "hub_layer",
    "tip_layer",
    "blade_wall",
    "seam",
    "in_out",
    "rest",
];

/// Structured indices and region of every cell, in the generator's order (k, then j, then i, the blade left out).
struct Locator {
    ijk: Vec<[usize; 3]>,
    region: Vec<usize>,
}

impl Locator {
    fn new(case: &Case) -> Locator {
        let s = spec_of(case);
        let (n_i, n_j, n_k) = (
            s.n_up + s.n_chord + s.n_down,
            2 * s.n_side + s.n_mid,
            s.n_span + s.n_gap,
        );
        let te = s.n_up + s.n_chord;
        let band = s.n_side..s.n_side + s.n_mid;
        let (mut ijk, mut region) = (Vec::new(), Vec::new());
        for k in 0..n_k {
            for j in 0..n_j {
                for i in 0..n_i {
                    let chord = i >= s.n_up && i < te;
                    if chord && band.contains(&j) && k < s.n_span {
                        continue;
                    }
                    let near = j + s.n_bl >= band.start && j < band.end + s.n_bl;
                    let r = if k >= s.n_span {
                        "tip_gap"
                    } else if (te..te + 2).contains(&i) && band.contains(&j) {
                        "te_band"
                    } else if i < s.n_up && i + 2 >= s.n_up && band.contains(&j) {
                        "le_band"
                    } else if k < s.n_bl {
                        "hub_layer"
                    } else if k + s.n_bl >= s.n_span {
                        "tip_layer"
                    } else if chord && near {
                        "blade_wall"
                    } else if j == 0 || j == n_j - 1 {
                        "seam"
                    } else if i == 0 || i == n_i - 1 {
                        "in_out"
                    } else {
                        "rest"
                    };
                    ijk.push([i, j, k]);
                    region.push(REGIONS.iter().position(|x| *x == r).unwrap());
                }
            }
        }
        Locator { ijk, region }
    }

    /// The cell of the largest value of `d` (squared changes) and the share of each region in their sum.
    fn locate(&self, d: &[f64]) -> (usize, [f64; 9]) {
        let mut best = 0;
        let mut share = [0.0; 9];
        for (c, v) in d.iter().enumerate() {
            if *v > d[best] {
                best = c;
            }
            share[self.region[c]] += v;
        }
        let sum: f64 = share.iter().sum();
        if sum > 0.0 {
            share.iter_mut().for_each(|s| *s /= sum);
        }
        (best, share)
    }
}

/// Of one iteration: the share of each region, the alternation and the cell of the largest change of velocity.
type Place = ([f64; 9], f64, usize);

/// The class of a run by the registered thresholds, the mean growth per iteration from 2 to 10 times the smallest residual, and
/// the iterations of that window.
fn classify(res_u: &[f64], tripped: bool) -> (&'static str, Option<(f64, usize, usize)>) {
    let mut least = f64::INFINITY;
    let mut from = None;
    for (n, &r) in res_u.iter().enumerate() {
        if r < least {
            least = r;
            from = None;
        }
        if r >= 2.0 * least && from.is_none() {
            from = Some((n, r));
        }
        if r >= 10.0 * least || !r.is_finite() {
            let (a, ra) = from.unwrap_or((n, r));
            let rate = if n > a {
                (r / ra).powf(1.0 / (n - a) as f64)
            } else {
                f64::INFINITY
            };
            return ("grows", Some((rate, a + 1, n + 1)));
        }
    }
    let end = res_u.last().copied().unwrap_or(f64::NAN);
    if tripped {
        ("grows", None)
    } else if res_u.len() > 50 && end <= 0.2 * res_u[49] {
        ("settles", None)
    } else {
        ("stalls", None)
    }
}

fn quality(run: &str, mesh: &str) -> (f64, f64) {
    let r = check_mesh(&build_mesh(&case(run, mesh)).unwrap_or_else(|e| panic!("{run} on {mesh}: {e:?}")));
    println!(
        "P1 {mesh} {run}: {} cells, skewness {:.3}, non-orthogonality {:.2}",
        r.n_cells, r.max_skewness, r.max_non_orthogonality
    );
    (r.max_skewness, r.max_non_orthogonality)
}

/// The mesh of the study keeps the skewness of the default passage and loses it with capped span cells.
/// The factor of a series per iteration over `[a, b)`: ten blocks, the mean of their slopes of the logarithm and its 95 %
/// interval (ADR 1377 amendment 2).
fn factor(x: &[f64], a: usize, b: usize) -> (f64, f64, f64) {
    let len = (b - a) / 10;
    assert!(len >= 3, "window {a}..{b}");
    let slopes: Vec<f64> = (0..10)
        .map(|k| {
            let from = b - (10 - k) * len;
            let mean_n = (len - 1) as f64 / 2.0;
            let y: Vec<f64> = x[from..from + len].iter().map(|v| v.max(1e-300).ln()).collect();
            let mean_y = y.iter().sum::<f64>() / len as f64;
            let num: f64 = y
                .iter()
                .enumerate()
                .map(|(i, y)| (i as f64 - mean_n) * (y - mean_y))
                .sum();
            num / (0..len).map(|i| (i as f64 - mean_n).powi(2)).sum::<f64>()
        })
        .collect();
    let mean = slopes.iter().sum::<f64>() / 10.0;
    let sd = (slopes.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / 9.0).sqrt();
    let half = 2.262 * sd / 10f64.sqrt();
    (mean.exp(), (mean - half).exp(), (mean + half).exp())
}

/// The window of amendment 2, as indices of the series: before the first speed over 60 m/s (100 iterations), before the floor
/// of 1e-6 of the tenth value, else the last 200.
fn window(alt: &[f64], speed: &[f64]) -> (usize, usize) {
    if let Some(n) = speed.iter().position(|s| s.is_nan() || *s > 60.0) {
        return (n.saturating_sub(100).max(10), n);
    }
    let floor = 1e-6 * alt[9];
    let end = alt
        .iter()
        .skip(10)
        .position(|x| *x < floor)
        .map_or(alt.len(), |n| n + 10);
    (end.saturating_sub(200).max(10), end)
}

/// The verdict on the mode from the root mean squares of the alternating and of the smooth part.
fn verdict(alt: &[f64], smooth: &[f64], speed: &[f64]) -> (&'static str, String) {
    let (a, b) = window(alt, speed);
    if b < a + 30 {
        return ("no window", format!("{a}..{b}"));
    }
    let (g, s) = (factor(alt, a, b), factor(smooth, a, b));
    let v = if g.1 > 1.0 {
        "growing"
    } else if g.2 < 1.0 && s.2 < 1.0 {
        "stopped"
    } else {
        "undecided"
    };
    (
        v,
        format!(
            "alternating {:.5} [{:.5}, {:.5}], smooth {:.5} [{:.5}, {:.5}], window {}..{b}",
            g.0,
            g.1,
            g.2,
            s.0,
            s.1,
            s.2,
            a + 1
        ),
    )
}

#[test]
fn the_measure_tells_a_slower_growth_from_a_stop() {
    let series = |g: f64, floor: f64| -> Vec<f64> {
        (1..=600)
            .map(|n| 0.3 * g.powi(n) * (1.0 + 0.001 * (n as f64).sin()) + floor)
            .collect()
    };
    let drift: Vec<f64> = (1..=600).map(|n| (-0.02 * n as f64).exp()).collect();
    let slow = vec![6.0; 600];
    for (g, want) in [(1.002, "growing"), (0.998, "stopped"), (1.03, "growing")] {
        let x = series(g, 0.0);
        assert_eq!(verdict(&x, &drift, &slow).0, want, "{g}");
        let f = factor(&x, 400, 600);
        assert!(f.1 <= g && g <= f.2, "{g}: {f:?}");
    }
    // a floor of the linear solves is not a mode that stands still
    assert_eq!(verdict(&series(0.9, 1e-9), &drift, &slow).0, "stopped");
    // a growing drift is not a cure
    assert_eq!(verdict(&series(0.9, 0.0), &series(1.01, 0.0), &slow).0, "undecided");
    // the window ends where the speed passes 60 m/s
    let mut fast = slow.clone();
    fast[299..].fill(61.0);
    assert_eq!(window(&series(1.03, 0.0), &fast), (199, 299));
}

#[test]
fn p1_the_study_mesh_keeps_the_skewness_of_the_default() {
    let (g, c) = (quality("G", STUDY).0, quality("C", STUDY).0);
    assert!(g >= 6.0, "P1 {STUDY}: geometric {g}");
    assert!(c <= 4.0, "P1 {STUDY}: capped {c}");
}

#[test]
#[ignore = "record: the quality of the meshes named in F1310_SCAN, no flow (ADR 1377)"]
fn the_mesh_candidates_are_measured() {
    for mesh in std::env::var("F1310_SCAN").expect("F1310_SCAN").split_whitespace() {
        for run in ["G", "C", "G1", "C1", "T"] {
            quality(run, mesh);
        }
    }
}

#[test]
fn every_variant_is_a_valid_case() {
    for v in VARIANTS {
        let c = case(v, "M3");
        assert_eq!(Case::parse_toml(&c.to_toml()).unwrap().to_toml(), c.to_toml(), "{v}");
        Simulation::new(&c).unwrap_or_else(|e| panic!("{v}: {e:?}"));
    }
}

#[test]
fn n1_the_locator_names_the_cell_that_was_changed() {
    let c = case("G", "M3");
    let l = Locator::new(&c);
    let n = build_mesh(&c).unwrap().n_cells();
    assert_eq!(l.ijk.len(), n);
    for (r, name) in REGIONS.iter().enumerate() {
        let cells: Vec<usize> = (0..n).filter(|&x| l.region[x] == r).collect();
        assert!(!cells.is_empty(), "{name}");
        let hit = cells[cells.len() / 2];
        let mut d = vec![1e-12; n];
        d[hit] = 1.0;
        let (best, share) = l.locate(&d);
        assert_eq!(best, hit, "{name}");
        assert!(share[r] > 0.99, "{name}: {share:?}");
    }
}

#[test]
fn the_classes_are_told_apart() {
    let run = |f: &dyn Fn(f64) -> f64| (1..=600).map(|n| f(n as f64)).collect::<Vec<f64>>();
    let grow = run(&|n| 1e-2 * (-0.1 * n).exp() + 1e-4 * 1.03f64.powf(n));
    let (class, rate) = classify(&grow, false);
    assert_eq!(class, "grows");
    let (rate, a, b) = rate.unwrap();
    assert!((rate - 1.03).abs() < 5e-3 && a < b, "{rate} {a} {b}");
    assert_eq!(classify(&run(&|n| 0.1 / n), false).0, "settles");
    assert_eq!(classify(&run(&|_| 1e-2), false).0, "stalls");
    assert_eq!(classify(&run(&|n| 0.1 / n), true).0, "grows");
}

/// `x = 2 Omega V / a` of every cell, `a` the unrelaxed upwind and diffusion diagonal (ADR 0110 R-x).
fn frame_ratio(sim: &Simulation, omega: f64, nu: f64) -> Vec<f64> {
    let g = &sim.geom;
    let phi = &sim.simple_solver().unwrap().phi;
    let mut a = vec![0.0; g.n_cells()];
    for (f, &o) in g.mesh.owner().iter().enumerate() {
        a[o] += phi[f].max(0.0) + nu * g.lap_coeff[f];
        if f < g.n_internal {
            a[g.mesh.neighbour()[f]] += (-phi[f]).max(0.0) + nu * g.lap_coeff[f];
        }
    }
    a.iter()
        .zip(g.mesh.cell_volumes())
        .map(|(a, v)| 2.0 * omega * v / a)
        .collect()
}

#[test]
#[ignore = "one flow run of ADR 1377, chosen by the environment"]
fn run_one_variant() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let run = env("F1310_RUN").expect("F1310_RUN");
    let mesh = env("F1310_MESH").expect("F1310_MESH");
    let iterations: usize = env("F1310_ITER").map_or(600, |v| v.parse().unwrap());
    let minutes: f64 = env("F1310_MINUTES").map_or(f64::INFINITY, |v| v.parse().unwrap());
    let out = PathBuf::from(env("F1310_OUT").expect("F1310_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    let tag = format!("{run}-{mesh}");
    let c = case(&run, &mesh);
    std::fs::write(out.join(format!("{tag}.toml")), case_text(&run, &mesh)).unwrap();
    if env("F1310_CASE_ONLY").is_some() {
        return;
    }
    let mut sim = Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}"));
    if run.split('+').any(|r| r == "K8") {
        let s = &mut sim.simple_solver_mut().unwrap().settings;
        s.momentum_solver.tol_rel = 1e-8;
        s.pressure_solver.tol_rel = 1e-8;
        s.momentum_solver.max_iter = 2000;
        s.pressure_solver.max_iter = 20000;
    }
    if let Some(p) = env("F1310_START") {
        sim.load_checkpoint(&PathBuf::from(p)).unwrap();
    }
    let n = sim.geom.n_cells();
    let l = if mesh == "U" {
        Locator {
            ijk: (0..n).map(|c| [c, 0, 0]).collect(),
            region: vec![8; n],
        }
    } else {
        Locator::new(&c)
    };
    assert_eq!(l.ijk.len(), n);
    let q = check_mesh(&sim.geom.mesh);
    println!(
        "RUN {tag}: {n} cells, skewness {:.3}, non-orthogonality {:.2}, {} {}",
        q.max_skewness,
        q.max_non_orthogonality,
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    let centres: Vec<Vec3> = sim.geom.mesh.cell_centres().to_vec();
    let mut csv = format!(
        "iteration,res_u,res_p,continuity,torque,rise,max_speed,du,du_i,du_j,du_k,du_region,dp,dp_i,dp_j,dp_k,dp_region,alternation,alternating_rms,smooth_rms,{}\n",
        REGIONS.join(",")
    );
    let (mut u0, mut p0) = {
        let s = sim.simple_solver().unwrap();
        (s.u.values.clone(), s.p.values.clone())
    };
    let mut dp0 = vec![0.0; n];
    let mut res = Vec::new();
    let mut parts = (Vec::new(), Vec::new(), Vec::new());
    let mut sums: Vec<Place> = Vec::new();
    let t0 = std::time::Instant::now();
    let mut stopped = "iterations";
    for _ in 0..iterations {
        let st = sim.step();
        let s = sim.simple_solver().unwrap();
        let du: Vec<f64> =
            s.u.values
                .iter()
                .zip(&u0)
                .map(|(a, b)| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum())
                .collect();
        let dp: Vec<f64> = s.p.values.iter().zip(&p0).map(|(a, b)| a - b).collect();
        let dp2: Vec<f64> = dp.iter().map(|d| d * d).collect();
        let dot: f64 = dp.iter().zip(&dp0).map(|(a, b)| a * b).sum();
        let norm = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
        let alternation = dot / (norm(&dp) * norm(&dp0)).max(1e-300);
        let rms = |sign: f64| {
            let q: f64 = dp.iter().zip(&dp0).map(|(a, b)| (0.5 * (a + sign * b)).powi(2)).sum();
            (q / n as f64).sqrt()
        };
        let (alt_rms, smooth_rms) = (rms(-1.0), rms(1.0));
        let (cu, share) = l.locate(&du);
        let (cp, _) = l.locate(&dp2);
        let speed =
            s.u.values
                .iter()
                .map(|v| v.iter().map(|x| x * x).sum::<f64>())
                .fold(0.0, f64::max)
                .sqrt();
        let m = |k: &str| sim.monitors.last(k).unwrap_or(f64::NAN);
        let (iu, ip) = (l.ijk[cu], l.ijk[cp]);
        let _ = write!(
            csv,
            "{},{:e},{:e},{:e},{:e},{:e},{speed:e},{:e},{},{},{},{},{:e},{},{},{},{},{alternation:.4},{alt_rms:e},{smooth_rms:e}",
            st.index,
            st.res_u,
            st.res_p,
            st.continuity,
            m("torque"),
            m("p_out") - m("p_in"),
            du[cu].sqrt(),
            iu[0],
            iu[1],
            iu[2],
            REGIONS[l.region[cu]],
            dp2[cp].sqrt(),
            ip[0],
            ip[1],
            ip[2],
            REGIONS[l.region[cp]],
        );
        share.iter().for_each(|x| {
            let _ = write!(csv, ",{x:.4}");
        });
        csv.push('\n');
        res.push(st.res_u);
        parts.0.push(alt_rms);
        parts.1.push(smooth_rms);
        // the limit of 60 m/s is ten times the shroud's 6 m/s; the shroud of the example fan runs at 38.91 m/s
        parts.2.push(if mesh == "U" { speed * 6.0 / 38.91 } else { speed });
        sums.push((share, alternation, cu));
        if st.index % 50 == 0 || st.done {
            println!(
                "{tag} {:5}: torque {:.6e} N m, rise {:.6e} Pa, u {:.3e} p {:.3e} c {:.2e} | du {:.2e} at {iu:?} {} | alternation {alternation:.3} | {:.0} s",
                st.index,
                m("torque"),
                m("p_out") - m("p_in"),
                st.res_u,
                st.res_p,
                st.continuity,
                du[cu].sqrt(),
                REGIONS[l.region[cu]],
                t0.elapsed().as_secs_f64()
            );
        }
        u0.clone_from(&s.u.values);
        p0.clone_from(&s.p.values);
        dp0 = dp;
        if st.done {
            stopped = if st.converged { "converged" } else { "done" };
            break;
        }
        if !st.res_u.is_finite() || sim.steady_divergence().is_some() {
            stopped = "tripped";
            break;
        }
        if t0.elapsed().as_secs_f64() > 60.0 * minutes {
            stopped = "time";
            break;
        }
    }
    std::fs::write(out.join(format!("{tag}.csv")), &csv).unwrap();
    if res.len() > 60 {
        let (v, how) = verdict(&parts.0, &parts.1, &parts.2);
        println!("MODE {tag}: {v}, {how}");
    }
    let (class, rate) = classify(&res, stopped == "tripped");
    // the window of the rate, or the last fifth of a run that does not grow
    let (a, b) = rate.map_or((res.len() - res.len() / 5, res.len()), |(_, a, b)| (a, b));
    let window = &sums[a.saturating_sub(1)..b];
    let mean = |f: &dyn Fn(&Place) -> f64| window.iter().map(f).sum::<f64>() / window.len().max(1) as f64;
    let mut shares: Vec<(f64, &str)> = (0..9).map(|r| (mean(&|w| w.0[r]), REGIONS[r])).collect();
    shares.sort_by(|x, y| y.0.total_cmp(&x.0));
    println!(
        "CLASS {tag}: {class}, rate {}, window {a}..{b}, stop {stopped} after {}, alternation {:.3}, regions {}",
        rate.map_or("-".into(), |r| format!("{:.5}", r.0)),
        res.len(),
        mean(&|w| w.1),
        shares[..4]
            .iter()
            .map(|(s, n)| format!("{n} {s:.3}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let mut count = std::collections::BTreeMap::new();
    window.iter().for_each(|w| *count.entry(w.2).or_insert(0usize) += 1);
    let mut top: Vec<(usize, usize)> = count.into_iter().map(|(c, k)| (k, c)).collect();
    top.sort_by(|x, y| y.cmp(x));
    for (k, c) in top.iter().take(6) {
        println!(
            "CELL {tag}: {:?} {} at {:?}, r {:.4}, largest change in {k} of {} iterations",
            l.ijk[*c],
            REGIONS[l.region[*c]],
            centres[*c],
            centres[*c][0].hypot(centres[*c][1]),
            window.len()
        );
    }
    if mesh == "U" {
        return;
    }
    let x = frame_ratio(&sim, 20.0, 0.02);
    let worst = (0..n).max_by(|&a, &b| x[a].total_cmp(&x[b])).unwrap();
    println!(
        "FRAME {tag}: largest 2 Omega V / a {:.3} at {:?} {}, above 1.1 in {} cells",
        x[worst],
        l.ijk[worst],
        REGIONS[l.region[worst]],
        x.iter().filter(|v| **v > 1.1).count()
    );
    if let Some(d) = sim.steady_divergence_message() {
        println!("GUARD {tag}: {d}");
    }
    sim.save_checkpoint(&out.join(format!("{tag}.ckpt"))).unwrap();
}
