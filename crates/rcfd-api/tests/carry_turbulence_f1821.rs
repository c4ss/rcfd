// ADR 1877: the record of this file, the primary ADR of its tests.
//! F-1821 (ADR 1877): a steady turbulent run starts from the settled flow of another mesh of the same body.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_mesh::gen::{box_2d_graded, Grading};
use rcfd_post::interpolate::{InterpMode, Interpolator};
use rcfd_post::wall_point;
use serde_json::Value;
use std::path::{Path, PathBuf};

const SST: &str = "model = \"k_omega_sst\"\n";
const MODELS: [&str; 3] = ["k_epsilon", "k_omega_sst", "k_omega_wilcox"];
const SOLVER: &str = "[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 100000\n\
                      tolerance_u = 1e-14\ntolerance_p = 1e-14\n";

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn sim(text: &str) -> Simulation {
    Simulation::new(&case(text)).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1821_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn wall_force(patches: &[&str], dir: &str) -> String {
    patches
        .iter()
        .map(|p| format!("[reports.f_{p}]\ntype = \"force\"\npatch = \"{p}\"\ndirection = {dir}\n"))
        .collect()
}

/// K1: a periodic channel of height 1, Reynolds number 2e4.
fn channel(ny: usize) -> String {
    let layers = ny / 5;
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = {ny}\nlx = 0.4\nly = 1.0\nperiodic_x = true\nwall_layers = {layers}\n\
         first_layer_height = {}\nlayer_growth = 1.2\n[physics]\nnu = 5e-5\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n\
         [turbulence]\n{SST}[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n{SOLVER}\
         bulk_velocity = 1.0\n{}",
        0.08 / ny as f64,
        wall_force(&["ymin", "ymax"], "[1.0, 0.0, 0.0]"),
    )
}

/// K2: a periodic round pipe of diameter 1, Reynolds number 2e4, 4 `n` cells around.
fn pipe(model: &str, n: usize) -> String {
    format!(
        "[mesh]\ngenerator = \"pipe_sweep\"\nnx = {n}\nny = {}\nnz = 2\nr_out = 0.5\nlz = 0.2\nperiodic_z = true\ngrading = 0.05\n\
         [physics]\nnu = 5e-5\n[initial]\nvelocity = [0.0, 0.0, 1.0]\n[turbulence]\nmodel = \"{model}\"\n\
         [boundaries.wall]\nvelocity = \"fixed\"\n{SOLVER}bulk_velocity = 1.0\nbulk_direction = [0.0, 0.0, 1.0]\n{}",
        3 * n,
        wall_force(&["wall"], "[0.0, 0.0, 1.0]"),
    )
}

/// K3: a channel with inlet and outlet.
fn duct(nx: usize, ny: usize, lx: f64) -> String {
    format!(
        "[mesh]\ngenerator = \"channel_2d\"\nnx = {nx}\nny = {ny}\nlx = {lx}\nly = 1.0\nwall_layers = {}\n\
         first_layer_height = {}\nlayer_growth = 1.2\n[physics]\nnu = 5e-5\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n\
         [turbulence]\n{SST}[boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\nturbulence_length = 0.07\n\
         [boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[boundaries.walls]\nvelocity = \"fixed\"\n\
         {SOLVER}{}",
        ny / 6,
        0.08 / ny as f64,
        wall_force(&["walls"], "[1.0, 0.0, 0.0]"),
    )
}

fn steps(s: &mut Simulation, n: usize) {
    for _ in 0..n {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
}

fn friction(s: &Simulation) -> f64 {
    s.eval_all_reports().into_iter().map(|r| r.unwrap()).sum()
}

/// The friction of every iteration until it changes by less than 1e-6 of itself in 100 iterations, at most 8000, and the value it
/// settles at: the mean of the last 200 (amendment 5).
fn settle(s: &mut Simulation) -> (Vec<f64>, f64) {
    let mut h: Vec<f64> = Vec::new();
    while h.len() < 8000 {
        steps(s, 1);
        h.push(friction(s));
        let n = h.len();
        if n > 200 && (h[n - 1] - h[n - 101]).abs() < 1e-6 * h[n - 1].abs() {
            break;
        }
    }
    let last = &h[h.len() - 200..];
    let mean = last.iter().sum::<f64>() / 200.0;
    let waver = last.iter().map(|f| (f / mean - 1.0).abs()).fold(0.0, f64::max);
    println!(
        "settled at {mean:.6e} after {} iterations, wavers by {waver:.1e}",
        h.len()
    );
    let at = [1, 2, 5, 10, 20, 50, 100, 200, 300, 500, 800, 1200, 2000, 4000];
    let on_the_way: Vec<String> = (at.iter().filter(|&&i| i <= h.len()))
        .map(|&i| format!("{i}: {:.3e}", h[i - 1]))
        .collect();
    println!("  {}", on_the_way.join(", "));
    assert!(waver <= 1e-3, "the friction did not settle: it wavers by {waver:.1e}");
    (h, mean)
}

/// The iterations after which `h` stays within 0.5 % of `end`.
fn iterations(h: &[f64], end: f64) -> usize {
    h.iter()
        .rposition(|f| (f - end).abs() > 0.005 * end.abs())
        .map_or(0, |i| i + 1)
}

fn carried(coarse: &str, file: &Path, fine: &str) -> (Simulation, Value) {
    let mut s = sim(fine);
    let r = s.interpolate_from(&case(coarse), file, InterpMode::NonConservative);
    let r = r.unwrap_or_else(|e| panic!("{e}"));
    (s, r)
}

/// K1 to K3 with K4: the share of the iterations that the carried start needs.
fn acceptance(id: &str, coarse: &str, fine: &str) {
    let dir = tmp(id);
    let file = dir.join("coarse.rcfd");
    let mut c = sim(coarse);
    let (_, old) = settle(&mut c);
    c.save_restart(&file).unwrap();
    let (h, a) = settle(&mut sim(fine));
    let (mut s, report) = carried(coarse, &file, fine);
    let (g, b) = settle(&mut s);
    let (n, m) = (iterations(&h, a), iterations(&g, a));
    println!(
        "{id}: friction {old:.6e} coarse, {a:.6e} fine from the uniform start, {b:.6e} carried ({:.1e} apart); within 0.5 %: \
         {n} uniform, {m} carried, ratio {:.3}; {report}",
        (b / a - 1.0).abs(),
        m as f64 / n as f64
    );
    std::fs::remove_dir_all(&dir).unwrap();
    assert!((b / a - 1.0).abs() <= 1e-3, "K4 of {id}: {a} and {b}");
    assert!(2 * m <= n, "{id}: {m} of {n} iterations");
}

#[test]
fn k1_a_channel_settles_in_half_the_iterations() {
    acceptance("k1", &channel(40), &channel(80));
}

#[test]
fn k2_a_pipe_settles_in_half_the_iterations() {
    acceptance("k2", &pipe("k_omega_sst", 4), &pipe("k_omega_sst", 8));
}

#[test]
fn k3_a_channel_with_an_inlet_settles_in_half_the_iterations() {
    acceptance("k3", &duct(60, 24, 20.0), &duct(120, 48, 20.0));
}

#[test]
fn k5_omega_of_a_flat_wall_is_carried_exactly() {
    let mesh = |n: usize| {
        box_2d_graded(
            2 * n,
            10 * n,
            1.0,
            1.0,
            [Grading::Uniform, Grading::Symmetric(200.0)],
            false,
            false,
        )
        .unwrap()
    };
    let (a, b) = (mesh(2), mesh(4));
    let [da, db] = [&a, &b].map(|m| rcfd_turb::wall_distance(m, &["ymin", "ymax"]).unwrap());
    let mut map = Interpolator::near_first(&a, &b).unwrap();
    wall_point::by_wall_distance(&mut map, &a, &b, &da, &db).unwrap();
    let omega: Vec<f64> = da.iter().map(|d| 3.0 / (d * d)).collect();
    let got = wall_point::inverse_square(&map, &omega, &da, &db).unwrap();
    let worst = got
        .iter()
        .zip(&db)
        .map(|(w, d)| (w * d * d / 3.0 - 1.0).abs())
        .fold(0.0, f64::max);
    println!("K5: largest relative error {worst:.2e} of {} cells", got.len());
    assert!(worst <= 1e-10, "{worst}");
}

#[test]
fn k6_the_wall_layer_of_a_round_pipe_keeps_its_profile() {
    let [a, b] = [4, 8].map(|n| sim(&pipe("k_omega_sst", n)).geom.mesh.clone());
    let [da, db] = [&a, &b].map(|m| rcfd_turb::wall_distance(m, &["wall"]).unwrap());
    let plain = Interpolator::new(&a, &b).unwrap();
    let mut map = Interpolator::near_first(&a, &b).unwrap();
    let shift = wall_point::by_wall_distance(&mut map, &a, &b, &da, &db).unwrap();
    // the gap between the chords of 16 cells around and the circle
    let gap = 0.5 * (1.0 - (std::f64::consts::PI / 16.0).cos());
    let first = da.iter().copied().fold(f64::INFINITY, f64::min);
    let near: Vec<usize> = (0..db.len()).filter(|&i| db[i] > first && db[i] < gap).collect();
    assert!(near.len() > 50, "{}", near.len());
    let error = |m: &Interpolator| -> f64 {
        let v = m.scalar(&da, InterpMode::NonConservative).unwrap();
        near.iter().map(|&i| (v[i] / db[i] - 1.0).abs()).sum::<f64>() / near.len() as f64
    };
    let (by_wall, by_place) = (error(&map), error(&plain));
    println!(
        "K6: gap {gap:.3e}, first centre {first:.3e}, {} cells, largest move {shift:.3e}: mean relative error {by_wall:.4} by wall distance, {by_place:.4} by position",
        near.len()
    );
    assert!(by_wall <= 0.1 && 3.0 * by_wall <= by_place, "{by_wall} and {by_place}");
}

#[test]
fn k7_the_fields_of_three_models_stay_positive() {
    let dir = tmp("k7");
    for model in MODELS {
        for (from, to) in [(4, 8), (8, 4)] {
            let (a, b) = (pipe(model, from), pipe(model, to));
            let file = dir.join("a.rcfd");
            let mut s = sim(&a);
            steps(&mut s, 30);
            s.save_restart(&file).unwrap();
            let (mut s, report) = carried(&a, &file, &b);
            let names = report["carried"]["fields"].as_array().unwrap().clone();
            assert_eq!(names.len(), 2, "{report}");
            let least = |s: &Simulation| -> Vec<f64> {
                let of = |n: &Value| s.field(n.as_str().unwrap()).unwrap();
                let least = |v: Vec<f64>| {
                    v.into_iter()
                        .fold(f64::INFINITY, |a, x| if x.is_finite() { a.min(x) } else { f64::NAN })
                };
                names.iter().map(|n| least(of(n))).collect()
            };
            let start = least(&s);
            steps(&mut s, 20);
            let end = least(&s);
            println!("K7 {model} {from} to {to}: {names:?} least {start:?}, after 20 iterations {end:?}; {report}");
            assert!(start.iter().chain(&end).all(|x| *x > 0.0), "{model}: {start:?} {end:?}");
            assert!(s.field("uz").unwrap().iter().all(|x| x.is_finite()));
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn k8_what_stays_refused_says_it_in_the_words_it_had() {
    let dir = tmp("k8");
    let (coarse, fine) = (pipe("k_omega_sst", 4), pipe("k_omega_sst", 8));
    let file = dir.join("sst.rcfd");
    let mut s = sim(&coarse);
    steps(&mut s, 2);
    s.save_restart(&file).unwrap();
    let laminar = |n: usize| channel(n).replace(&format!("[turbulence]\n{SST}"), "");
    let plain = dir.join("laminar.rcfd");
    let mut s = sim(&laminar(20));
    steps(&mut s, 2);
    s.save_checkpoint(&plain).unwrap();
    let refused = |target: &str, source: &str, file: &Path| -> String {
        let e = sim(target).interpolate_from(&case(source), file, InterpMode::NonConservative);
        e.unwrap_err().to_string()
    };
    let old =
        "interpolation initialises velocity, pressure and temperature only; turbulence runs are not supported yet";
    for model in ["spalart_allmaras", "mixing_length\"\nlength_scale = \"0.5"] {
        let t = pipe(model, 8).replace("\"0.5\"", "0.5");
        let e = refused(&t, &coarse, &file);
        println!("K8 {model}: {e}");
        assert!(e.contains(old), "{e}");
    }
    let sgs = channel(20)
        .replace(SST, "model = \"smagorinsky\"\n")
        .replace("\"simplec\"", "\"piso\"\ndt = 0.01\nend_time = 1.0")
        .replace("max_iterations = 100000\n", "")
        .replace("bulk_velocity = 1.0\n", "");
    let e = refused(&sgs, &coarse, &file);
    println!("K8 smagorinsky: {e}");
    assert!(e.contains(old), "{e}");
    for (what, e, words) in [
        (
            "another model",
            refused(&pipe("k_epsilon", 8), &coarse, &file),
            "holds the state of the turbulence model k_omega_sst and the case uses k_epsilon",
        ),
        (
            "laminar file",
            refused(&channel(40), &laminar(20), &plain),
            "the file holds no turbulence state",
        ),
        (
            "laminar case",
            refused(&laminar(40), &coarse, &file),
            "the file holds a run with the turbulence model k_omega_sst",
        ),
        (
            "another source case",
            refused(&fine, &fine, &file),
            "was not written for the mesh of the given source case",
        ),
    ] {
        println!("K8 {what}: {e}");
        assert!(e.contains(words), "{what}: {e}");
    }
    let mut s = sim(&fine);
    let e = s
        .restart_from(&file, rcfd_post::remap::RemapMethod::Gradient, None)
        .unwrap_err();
    assert!(
        e.to_string()
            .contains("the state of a turbulence model is not transferred between meshes"),
        "{e}"
    );
    let e = s.load_restart(&file).unwrap_err().to_string();
    assert!(e.contains("mesh"), "{e}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn k9_cells_outside_are_counted_and_warned_of() {
    let dir = tmp("k9");
    let file = dir.join("a.rcfd");
    let old = duct(10, 24, 1.0);
    let mut s = sim(&old);
    steps(&mut s, 5);
    s.save_restart(&file).unwrap();
    let (mut s, r) = carried(&old, &file, &duct(25, 48, 1.25));
    let beyond = s.geom.mesh.cell_centres().iter().filter(|c| c[0] > 1.0).count();
    let w = s.take_runtime_warnings();
    println!("K9: {beyond} cells beyond the old mesh; {r}; {w:?}");
    assert_eq!(r["carried"]["outside"], beyond);
    assert!((r["carried"]["farthest"].as_f64().unwrap() - 0.225).abs() < 1e-9, "{r}");
    let warned = |w: &[Value]| w.iter().filter(|x| x["kind"] == "carried_outside").count();
    assert_eq!(warned(&w), 1, "{w:?}");
    let (mut s, r) = carried(&old, &file, &duct(20, 48, 1.0));
    assert_eq!(r["carried"]["outside"], 0, "{r}");
    assert_eq!(warned(&s.take_runtime_warnings()), 0);
    // a round wall: the finer mesh reaches beyond the chords of the coarser one, but not beyond its layers
    let old = pipe("k_omega_sst", 4);
    let mut s = sim(&old);
    steps(&mut s, 2);
    s.save_restart(&file).unwrap();
    let (mut s, r) = carried(&old, &file, &pipe("k_omega_sst", 8));
    println!("K9 pipe: {r}");
    assert_eq!(warned(&s.take_runtime_warnings()), 0, "{r}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The largest sum of the fluxes of a cell.
fn imbalance(s: &Simulation) -> f64 {
    let m = &s.geom.mesh;
    let mut sum = vec![0.0; m.n_cells()];
    for (f, q) in s.flux().iter().enumerate() {
        sum[m.owner()[f]] += q;
        if f < m.n_internal_faces() {
            sum[m.neighbour()[f]] -= q;
        }
    }
    sum.iter().fold(0.0, |a: f64, x| a.max(x.abs()))
}

#[test]
fn k11_the_first_pressure_solve_balances_the_fluxes() {
    let dir = tmp("k11");
    for (id, coarse, fine, judged) in [
        ("channel with inlet", duct(60, 24, 20.0), duct(120, 48, 20.0), true),
        ("pipe", pipe("k_omega_sst", 4), pipe("k_omega_sst", 8), false),
    ] {
        let file = dir.join("a.rcfd");
        let mut s = sim(&coarse);
        steps(&mut s, 200);
        s.save_restart(&file).unwrap();
        let (mut s, _) = carried(&coarse, &file, &fine);
        let before = imbalance(&s);
        steps(&mut s, 1);
        let first = imbalance(&s);
        steps(&mut s, 9);
        println!(
            "K11 {id}: imbalance {before:.3e} before, {first:.3e} after 1 iteration, {:.3e} after 10",
            imbalance(&s)
        );
        assert!(!judged || first <= 0.05 * before, "{first} of {before}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
