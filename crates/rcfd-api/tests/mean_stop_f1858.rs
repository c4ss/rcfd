// ADR 1914: the record of this file, the primary ADR of its tests.
//! F-1858 (ADR 1914): a steady run that stops on its mean, and means of wall values. R1 the stop of a run, R2 the run is the same
//! without the condition, W1 the sums on the walls, W3 the run is the same without `walls`, W4 refusals.

use rcfd_api::case::Case;
use rcfd_api::postproc::{wall_arrays, wall_patch_names};
use rcfd_api::runctl::write_results;
use rcfd_api::sim::Simulation;
use rcfd_post::series::settled_mean;
use std::path::{Path, PathBuf};

const CASE: &str = r#"
[mesh]
generator = "cavity_2d"
nx = 10
ny = 10
[physics]
nu = 0.01
[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "simplec"
convection = "upwind"
max_iterations = 400
tolerance_u = 1e-14
tolerance_p = 1e-14
[reports.drag]
type = "force"
patch = "lid"
direction = [1.0, 0.0, 0.0]
"#;

const STOP: &str = r#"
[convergence.drag_mean]
monitor = "drag"
type = "mean_change"
window = 10
tolerance = 1e-3
relative = true
"#;

const WALLS: &str = "[iteration_means]\nfrom = 11\nwalls = [\"wall_shear\"]\n";

fn sim(t: &str) -> Simulation {
    let c = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn steps(s: &mut Simulation, n: usize) {
    for _ in 0..n {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1858_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn same_state(a: &Simulation, b: &Simulation) {
    for name in ["ux", "uy", "p"] {
        let bits = |s: &Simulation| s.field(name).unwrap().iter().map(|x| x.to_bits()).collect::<Vec<u64>>();
        assert_eq!(bits(a), bits(b), "{name}");
    }
    assert_eq!(a.monitors, b.monitors);
}

/// The numbers of a named array of a VTK text file; `None` if the file has no such array.
fn array(file: &Path, name: &str) -> Option<Vec<f64>> {
    let text = std::fs::read_to_string(file).unwrap();
    let rest = &text[text.find(&format!("Name=\"{name}\""))?..];
    let body = &rest[rest.find('>')? + 1..rest.find("</DataArray>")?];
    Some(body.split_whitespace().map(|t| t.parse().unwrap()).collect())
}

#[test]
fn r1_r2_a_run_stops_on_its_mean() {
    let mut s = sim(&format!("{CASE}{STOP}"));
    let n = s.run(400);
    let reason = s.stop_reason().unwrap_or_default().to_string();
    println!("R1: {n} iterations: {reason}");
    assert!(s.is_done() && s.is_converged() && n < 400, "{n}: {reason}");
    assert!(
        reason.contains("'drag_mean'") && reason.contains("mean of drag"),
        "{reason}"
    );
    let mut plain = sim(CASE);
    steps(&mut plain, n);
    same_state(&s, &plain);
    let y = &plain.monitors.get("drag").unwrap().y;
    let first = (1..=n).find(|k| settled_mean(&y[..*k], 10, 1e-3, true).is_some());
    assert_eq!(first, Some(n));
}

#[test]
fn w1_w3_means_of_the_wall_shear() {
    let mut s = sim(&format!("{CASE}{WALLS}"));
    let mut plain = sim(CASE);
    let patches = wall_patch_names(&s.case, &s.geom.mesh);
    assert!(patches.len() >= 2, "{patches:?}");
    let mut sums: Vec<Vec<f64>> = vec![Vec::new(); patches.len()];
    for i in 1..=40 {
        steps(&mut s, 1);
        steps(&mut plain, 1);
        if i < 11 {
            assert!(s.iteration_means().unwrap().wall_means().is_empty(), "iteration {i}");
            continue;
        }
        for (sum, patch) in sums.iter_mut().zip(&patches) {
            let tau = wall_arrays(&plain, patch).unwrap().0.concat();
            sum.resize(tau.len(), 0.0);
            sum.iter_mut().zip(tau).for_each(|(a, b)| *a += b);
        }
    }
    same_state(&s, &plain);
    let (with, without) = (tmp("with"), tmp("without"));
    write_results(&s, &with).unwrap();
    write_results(&plain, &without).unwrap();
    for (sum, patch) in sums.iter().zip(&patches) {
        let file = with.join(format!("wall_{patch}.vtp"));
        let mean = array(&file, "wall_shear_iteration_mean").expect("the mean is in the file");
        assert!(array(&file, "wall_shear").is_none(), "only the mean was asked for");
        assert_eq!(mean.len(), sum.len());
        assert!(sum.iter().any(|v| *v != 0.0), "{patch}: a shear");
        for (a, b) in mean.iter().zip(sum) {
            assert!(
                (a - b / 30.0).abs() <= 1e-12 * (b / 30.0).abs(),
                "{patch}: {a} and {}",
                b / 30.0
            );
        }
        assert!(!without.join(format!("wall_{patch}.vtp")).exists());
    }
    let vtu = |d: &Path| std::fs::read(d.join("solution.vtu")).unwrap();
    assert!(vtu(&with) == vtu(&without), "solution.vtu");
    for d in [with, without] {
        std::fs::remove_dir_all(d).unwrap();
    }
}

#[test]
fn w4_refusals() {
    let turbulent = format!("{CASE}[turbulence]\nmodel = \"k_epsilon\"\n{WALLS}");
    let rows = [
        (
            format!("{CASE}[iteration_means]\nlast = 5\nwalls = [\"wall_shear\"]\n"),
            "iteration_means.walls",
        ),
        (
            format!("{CASE}[iteration_means]\nfrom = 5\nwalls = [\"nonsense\"]\n"),
            "iteration_means.walls",
        ),
        (turbulent, "iteration_means.walls"),
        (
            format!("{CASE}{}", STOP.replace("window = 10", "window = 1")),
            "convergence.drag_mean.window",
        ),
    ];
    for (text, path) in rows {
        let found = match Case::parse_toml(&text) {
            Err(d) => d,
            Ok(c) => Simulation::new(&c)
                .err()
                .unwrap_or_else(|| panic!("not refused:\n{text}")),
        };
        assert!(found.iter().any(|d| d.path == path), "{path}: {found:?}");
    }
}
