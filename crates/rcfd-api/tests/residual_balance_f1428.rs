//! F-1428 (ADR 1565): `solver.residual_norm = "balance"`, the `reference` norm in which an imbalance that rounding cannot resolve
//! counts as zero. Fluids at rest under a force converge (rows C1 to C7), a slow flow beside a large force is not called converged
//! too early (F1), and where `reference` converges the runs stop at the same iteration (F3). W: when SV313 speaks for the closed
//! boxes. The numbers are printed with `--nocapture`.

use rcfd_api::case::Case;
use rcfd_api::rules::dynamic_setup_diagnostics;
use rcfd_api::runctl::{drive, RunOptions};
use rcfd_api::sim::Simulation;
use rcfd_fv::simple::ResidualParts;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const KEY: &str = "simplec_wall_compensation = true\n";
const BALANCE: &str = "residual_norm = \"balance\"\n";
const REFERENCE: &str = "residual_norm = \"reference\"\n";
const G: f64 = 9.81;

// ---- the cases ----

/// A closed box of n x n cells, the fluid pushed down.
fn cavity(n: usize, solver: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = {n}\nny = {n}\nlx = 1.0\nly = 1.0\n[physics]\nrho = 1.0\nnu = 0.01\nbody_force = [0.0, -1.0, 0.0]\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n[boundaries.ymin]\nvelocity = \"fixed\"\n\
         [boundaries.ymax]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 3000\n{solver}"
    )
}

/// The shipped cavity at Ra 1e4 with the two temperatures at the bottom and the top, its side walls adiabatic.
fn layer(bottom: f64, top: f64, solver: &str) -> String {
    let text = shipped("example-projects/quick-start/cases/heated-cavity-ra1e4.toml").0;
    let side = |name: &str, value: f64| {
        format!("[boundaries.{name}]\nvelocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = {value:?}\n")
    };
    let a = text.find("[boundaries.xmin]").unwrap();
    format!(
        "{}{}{}[boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n[solver]\nconvection = \"tvd_van_leer\"\n\
         max_iterations = 3000\n{solver}",
        &text[..a],
        side("ymin", bottom),
        side("ymax", top)
    )
}

/// The speed scale `sqrt(f L)` of the layer: Ra Pr = 7100 with the diffusivity and the height 1.
fn layer_speed() -> f64 {
    7100.0_f64.sqrt()
}

const SIMPLEC: &str = "algorithm = \"simplec\"\nalpha_u = 0.8\n";

/// A channel between two walls, periodic in x.
fn periodic(force: [f64; 2], convection: &str, solver: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = 40\nlx = 0.4\nly = 1.0\nperiodic_x = true\n[physics]\nnu = 0.1\nrho = 1.0\n\
         body_force = [{:?}, {:?}, 0.0]\n[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n\
         [solver]\nalgorithm = \"simplec\"\nconvection = \"{convection}\"\nmax_iterations = 3000\n{solver}",
        force[0], force[1]
    )
}

const W: f64 = 1486.0 * 2.0 * std::f64::consts::PI / 60.0;
const R_OUT: f64 = 0.25;

/// Solid-body rotation in an annulus or in 40 degrees of it, an `mrf` zone over all of it (G5 of ADR 0117).
fn rotation(sector: bool, solver: &str) -> String {
    let (generator, nx, angle, seams) = if sector {
        ("annulus_3d_sector", 8, "sector_angle = 40.0\n", "cyclic_seams = true\n")
    } else {
        ("annulus_3d", 72, "", "")
    };
    let wall = format!(
        "velocity = \"fixed\"\nvelocity_expression_x = \"-{W:?} [1/s] * y\"\nvelocity_expression_y = \"{W:?} [1/s] * x\"\n"
    );
    format!(
        "[mesh]\ngenerator = \"{generator}\"\nnx = {nx}\nny = 10\nnz = 24\nr_in = 0.124\nr_out = {R_OUT:?}\nlz = 0.4\n{angle}\
         [physics]\nnu = 0.49\nrho = 1.0\n[boundaries.inner]\n{wall}[boundaries.outer]\n{wall}\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\
         [sources.rotor]\ntype = \"mrf\"\nrotation_axis = [0.0, 0.0, 1.0]\nangular_velocity = {W:?}\nzone = \"all\"\n{seams}\
         [solver]\nconvection = \"central\"\nalpha_u = 0.8\ntolerance_u = 1e-10\ntolerance_p = 1e-9\nmax_iterations = 20000\n{solver}"
    )
}

/// A shipped case and its folder.
fn shipped(file: &str) -> (String, PathBuf) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(file);
    let text = std::fs::read_to_string(&path).unwrap().replace('\r', "");
    (text, path.parent().unwrap().to_path_buf())
}

// ---- helpers ----

fn sim(text: &str, dir: &Path) -> Simulation {
    let case = Case::parse_toml_in(text, dir).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

/// Steps until the run is converged, at most `cap` times: the state there and the iteration, if it converged.
fn stop(name: &str, text: &str, cap: usize) -> (Simulation, Option<usize>) {
    let mut s = sim(text, Path::new("."));
    let mut last = s.step();
    while !last.converged && last.index < cap {
        last = s.step();
    }
    let at = last.converged.then_some(last.index);
    println!(
        "{name}: converged at {at:?}, res_u {:.2e}, res_p {:.2e}",
        last.res_u, last.res_p
    );
    (s, at)
}

fn steps(text: &str, n: usize) -> Simulation {
    let mut s = sim(text, Path::new("."));
    for _ in 0..n {
        s.step();
    }
    s
}

fn velocity(s: &Simulation) -> Vec<f64> {
    s.velocity().values.concat()
}

fn largest(v: &[f64]) -> f64 {
    let size = |x: &f64| if x.is_finite() { x.abs() } else { f64::INFINITY };
    v.iter().map(size).fold(0.0, f64::max)
}

fn apart(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    largest(&a.iter().zip(b).map(|(x, y)| x - y).collect::<Vec<_>>())
}

// ---- C: what never converged converges, on the right flow ----

/// C1 and C6: converged, and at rest.
fn rests(name: &str, text: &str, scale: f64) -> Simulation {
    let (s, at) = stop(name, text, 3000);
    let speed = largest(&velocity(&s)) / scale;
    println!("  largest speed {speed:.2e} of sqrt(f L)");
    assert!(at.is_some(), "{name}: not converged");
    assert!(speed <= 1e-9, "{name}: {speed:e}");
    s
}

#[test]
fn c1_a_fluid_at_rest_in_a_closed_box_converges() {
    for n in [16, 32] {
        rests(&format!("C1 box {n}"), &cavity(n, &format!("{KEY}{BALANCE}")), 1.0);
    }
}

/// C1, C6 and F5: the temperature is the straight line of conduction too.
#[test]
fn c1_c6_f5_a_fluid_heated_from_above_converges_with_both_algorithms() {
    let simple = "algorithm = \"simple\"\nalpha_u = 0.7\nalpha_p = 0.3\n";
    for (name, solver) in [("C1 simplec", format!("{SIMPLEC}{KEY}")), ("C6 simple", simple.into())] {
        let s = rests(name, &layer(0.0, 1.0, &format!("{solver}{BALANCE}")), layer_speed());
        let line: Vec<f64> = s.geom.mesh.cell_centres().iter().map(|x| x[1]).collect();
        let off = apart(&s.field("T").unwrap(), &line);
        println!("  F5 temperature off the line by {off:.2e}");
        assert!(off <= 1e-3, "F5 {name}: {off:e}");
    }
}

/// The velocity where the run stops against the flow without the force across, run to rounding, over its largest speed.
fn beside_a_force(name: &str, along: f64, across: f64, convection: &str) -> (Option<usize>, f64) {
    let (s, at) = stop(
        name,
        &periodic([along, across], convection, &format!("{KEY}{BALANCE}")),
        3000,
    );
    let alone = velocity(&steps(&periodic([along, 0.0], convection, KEY), 6000));
    let off = apart(&velocity(&s), &alone) / largest(&alone);
    println!("  velocity off by {off:.2e} of {:.2e} m/s", largest(&alone));
    (at, off)
}

#[test]
fn c2_a_periodic_channel_with_a_force_across_converges() {
    for (across, convection) in [(-1.0, "upwind"), (-G, "linear_upwind")] {
        let (at, off) = beside_a_force(&format!("C2 {across} {convection}"), 1.0, across, convection);
        assert!(at.is_some() && off <= 1e-3, "{at:?} {off:e}");
    }
}

#[test]
fn c3_a_periodic_channel_without_a_pressure_converges() {
    let (mut s, at) = stop("C3", &periodic([1.0, 0.0], "upwind", BALANCE), 3000);
    let there = velocity(&s);
    for _ in 0..3 * s.iteration() {
        s.step();
    }
    let end = velocity(&s);
    let off = apart(&there, &end) / largest(&end);
    println!("  distance {off:.2e}");
    assert!(at.is_some() && off <= 1e-3, "{at:?} {off:e}");
}

#[test]
fn c4_c5_the_rotating_sector_and_the_full_annulus_converge_to_1e_10() {
    let simplec = format!("algorithm = \"simplec\"\nalpha_p = 1.0\n{KEY}{BALANCE}");
    let (sector, a) = stop("C4 sector", &rotation(true, &simplec), 3000);
    let simple = steps(&rotation(true, "algorithm = \"simple\"\nalpha_p = 0.3\n"), 3000);
    let off = apart(&velocity(&sector), &velocity(&simple)) / (W * R_OUT);
    println!("  against simple {off:.2e}");
    let (ring, b) = stop("C5 annulus", &rotation(false, &simplec), 3000);
    let (xs, xr) = (sector.geom.mesh.cell_centres(), ring.geom.mesh.cell_centres());
    let (us, ur) = (&sector.velocity().values, &ring.velocity().values);
    let mut seam = 0.0_f64;
    for (x, u) in xs.iter().zip(us) {
        let gap = |y: &[f64; 3]| (0..3).map(|k| (x[k] - y[k]).powi(2)).sum::<f64>();
        let j = (0..xr.len())
            .min_by(|&i, &j| gap(&xr[i]).total_cmp(&gap(&xr[j])))
            .unwrap();
        assert!(
            gap(&xr[j]).sqrt() < 1e-9,
            "the cells of the sector are cells of the annulus"
        );
        seam = seam.max(apart(u, &ur[j]) / (W * R_OUT));
    }
    println!("  sector against annulus {seam:.2e}");
    assert!(a.is_some() && off <= 1e-8, "C4 {a:?} {off:e}");
    assert!(b.is_some() && seam <= 4.3e-4, "C5 {b:?} {seam:e}");
}

/// The default takes `balance` where the wall pressure of `simplec_wall_compensation` acts and nowhere else; a written norm wins.
#[test]
fn d_the_default_norm_is_balance_only_where_a_force_pushes_on_a_wall() {
    let last = |text: &str| {
        let mut s = sim(text, Path::new("."));
        let r = (0..300).map(|_| s.step()).last().unwrap();
        (r.res_u.to_bits(), r.res_p.to_bits())
    };
    let [auto, balance, reference] = ["", BALANCE, REFERENCE].map(|n| last(&cavity(16, n)));
    assert_eq!(auto, balance);
    assert_ne!(auto, reference);
    let along = |n: &str| last(&periodic([1.0, 0.0], "upwind", n));
    assert_eq!(along(""), along(REFERENCE));
    let off = "simplec_wall_compensation = false\n";
    assert_eq!(last(&cavity(16, off)), last(&cavity(16, &format!("{off}{REFERENCE}"))));
}

/// A box at rest under gravity, open at the top: walls below and beside, fixed pressure above.
fn open_top(n: usize, solver: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = {n}\nny = {n}\nlx = 1.0\nly = 1.0\n[physics]\nnu = 0.01\nrho = 1.0\nbody_force = [0.0, -1.0, 0.0]\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n[boundaries.ymin]\nvelocity = \"fixed\"\n\
         [boundaries.ymax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\n\
         max_iterations = 1000\n{solver}"
    )
}

/// The default repairs the walls only where `simplec` leaves no other flux correction out: beside an open top the repair alone ends
/// "converged" with a false flow.
#[test]
fn d_the_default_repairs_no_wall_of_an_open_box_unless_the_opening_is_repaired_too() {
    let run = |solver: &str| {
        let s = Mutex::new(sim(&open_top(8, solver), Path::new(".")));
        let state = drive(&s, &RunOptions::default(), &|| false, &mut |_| {})
            .state
            .to_string();
        let u = velocity(&s.into_inner().unwrap());
        println!("open box, {}: {state}, {:.2e} m/s", solver.trim(), largest(&u));
        (state, u)
    };
    let auto = run("");
    assert_eq!(auto, run("simplec_wall_compensation = false\n"));
    assert_eq!(auto.0, "not_converged");
    let walls = run(KEY);
    assert!(walls.0 == "converged" && largest(&walls.1) > 0.1, "the danger is gone");
    let both = run("simplec_boundary_compensation = true\n");
    assert!(both.0 == "converged" && largest(&both.1) < 1e-9);
    let named = |solver: &str| {
        let d = dynamic_setup_diagnostics(&sim(&open_top(8, solver), Path::new(".")));
        d.iter()
            .any(|d| d.id == "SV313" && d.message.contains("simplec_boundary_compensation"))
    };
    assert!(named("") && !named(KEY));
}

// ---- F: no false convergence ----

#[test]
fn f1_a_slow_flow_beside_a_large_force_is_not_called_converged_too_early() {
    let runs = [1e-4, 1e-6].map(|share| {
        let name = format!("F1 drive {share:e} of the force");
        beside_a_force(&name, share * G, -G, "linear_upwind")
    });
    for (at, off) in runs {
        assert!(at.is_some() && off <= 1e-3, "{at:?} {off:e}");
    }
}

/// How a run ends, the reports and the velocity of its end.
fn end(text: &str, dir: &Path) -> (String, usize, Vec<u64>, Simulation) {
    let s = Mutex::new(sim(text, dir));
    let out = drive(&s, &RunOptions::default(), &|| false, &mut |_| {});
    let s = s.into_inner().unwrap();
    let bits = velocity(&s).iter().map(|x| x.to_bits()).collect();
    (out.state.to_string(), out.iterations, bits, s)
}

fn with(text: &str, solver: &str) -> String {
    assert_eq!(text.matches("[solver]\n").count(), 1, "{text}");
    text.replace("[solver]\n", &format!("[solver]\n{solver}"))
}

/// F3: the run ends where it ends with `reference`.
fn stops_as_before(files: &[&str]) {
    for file in files {
        let (text, dir) = shipped(file);
        for key in ["simplec_wall_compensation = false\n", KEY] {
            let a = end(&with(&text, &format!("{key}{REFERENCE}")), &dir);
            let b = end(&with(&text, &format!("{key}{BALANCE}")), &dir);
            println!("F3 {file} {}: {} {} / {} {}", key.trim(), a.0, a.1, b.0, b.1);
            assert_eq!((&a.0, a.1), (&b.0, b.1), "{file}");
            assert!(a.2 == b.2, "{file}: velocity");
        }
    }
}

#[test]
fn f3_the_shipped_cases_stop_where_they_stopped() {
    stops_as_before(&[
        "example-projects/quick-start/cases/heated-cavity-ra1e3.toml",
        "example-projects/quick-start/cases/heated-cavity-ra1e4.toml",
        "cases/rotating_channel/rotating_channel.toml",
        "cases/channel/kepsilon_channel.toml",
        "cases/channel/sst_channel.toml",
    ]);
}

const BED: &str = "cases/packed_bed/packed_bed.toml";

/// The velocity across the bed is 1e-7 of that along it; `reference` still waits for it (ADR 1565, amendment 2).
#[test]
#[ignore = "known miss of ADR 1565, row F3: 14 iterations instead of 16"]
fn f3_the_packed_bed_stops_where_it_stopped_known_miss() {
    stops_as_before(&[BED]);
}

/// The packed bed where `balance` stops and after 3000 more iterations.
fn bed() -> [(Vec<f64>, Vec<f64>); 2] {
    let (text, dir) = shipped(BED);
    let mut s = end(&with(&text, BALANCE), &dir).3;
    let there = (velocity(&s), s.field("p").unwrap());
    for _ in 0..3000 {
        s.step();
    }
    [there, (velocity(&s), s.field("p").unwrap())]
}

#[test]
#[ignore = "known miss of ADR 1565, row F6: the cells beside the inlet are 43 % off the plug flow with every norm"]
fn f6_the_packed_bed_is_plug_flow_in_every_cell_known_miss() {
    let [(u, _), (end, _)] = bed();
    let off = |u: &[f64]| u.chunks(3).map(|u| apart(u, &[0.15, 0.0, 0.0])).fold(0.0, f64::max) / 0.15;
    println!("F6 {:.2e}, after 3000 iterations {:.2e}", off(&u), off(&end));
    assert!(off(&u) <= 1e-9, "{:e}", off(&u));
}

#[test]
fn f7_f8_the_packed_bed_has_its_final_flow_where_it_stops() {
    let [(u, p), (u_end, p_end)] = bed();
    let range = p_end.iter().copied().fold(f64::MIN, f64::max) - p_end.iter().copied().fold(f64::MAX, f64::min);
    let (dp, du) = (apart(&p, &p_end) / range, apart(&u, &u_end) / largest(&u_end));
    println!("F7 pressure off by {dp:.2e}, F8 velocity by {du:.2e}");
    assert!(dp <= 1e-6 && du <= 1e-8, "{dp:e} {du:e}");
}

#[test]
#[ignore = "heavy record of ADR 1565, row F3: three fan cases, four runs each"]
fn f3_the_shipped_fan_cases_stop_where_they_stopped() {
    stops_as_before(&[
        "cases/axial_fan_sector/axial_fan_sector.toml",
        "cases/axial_fan_cgrid/axial_fan_cgrid.toml",
        "example-projects/axial-fan/cases/fan01-passage-upwind.toml",
    ]);
}

#[test]
fn c7_a_turbulent_channel_with_gravity_across_converges() {
    let (text, dir) = shipped("cases/channel/sst_channel.toml");
    let along = "body_force = [1.0, 0.0, 0.0]";
    assert!(text.contains(along));
    let across = text.replace(along, "body_force = [1.0, -9.81, 0.0]");
    let mean = |s: &Simulation| s.monitors.last("u_mean").unwrap();
    let a = end(&text, &dir);
    let b = end(&with(&across, &format!("{KEY}{BALANCE}")), &dir);
    let off = (mean(&b.3) / mean(&a.3) - 1.0).abs();
    println!("C7 {} {} / {} {}, mean velocity off by {off:.2e}", a.0, a.1, b.0, b.1);
    assert_eq!(b.0, "converged");
    assert!(off <= 1e-3, "{off:e}");
}

#[test]
fn f4_what_is_not_finite_is_never_converged() {
    let parts = |num: f64| ResidualParts {
        num,
        norm_ref: 1.0,
        scale: 1.0,
    };
    assert!(parts(f64::NAN).res_balance(1.0).is_nan());
    assert!(parts(1.0).res_balance(f64::NAN) == parts(1.0).res_ref());
    for terms in [1.0, f64::INFINITY] {
        assert_eq!(parts(f64::INFINITY).res_balance(terms), f64::INFINITY);
        assert!(parts(1e-6).res_balance(terms) > 0.0);
    }
    assert_eq!(parts(1e-12).res_balance(1.0), 0.0);
    assert_eq!(parts(1.1e-12).res_balance(1.0), parts(1.1e-12).res_ref());
    assert_eq!(parts(0.0).res_balance(0.0), 0.0);
}

// ---- W: SV313 without the key ----

#[test]
fn w_sv313_speaks_once_for_each_closed_box() {
    for (n, first) in [(8, true), (16, true), (32, true), (64, false)] {
        let s = sim(&cavity(n, "simplec_wall_compensation = false\n"), Path::new("."));
        let before = dynamic_setup_diagnostics(&s).iter().any(|d| d.id == "SV313");
        let mut later = 0;
        drive(&Mutex::new(s), &RunOptions::default(), &|| false, &mut |e| {
            later += usize::from(e["event"] == "warning" && e["rule"] == "SV313");
        });
        println!("W box {n}: at the start {before}, in the run {later}");
        assert_eq!((before, later), (first, usize::from(!first)), "box {n}");
    }
}

// ---- information of ADR 1565, no limits ----

#[test]
#[ignore = "information of ADR 1565, I1 and I2: no limit"]
fn i_where_the_norm_ends() {
    for share in [1e-8, 1e-10] {
        beside_a_force(
            &format!("I1 drive {share:e} of the force"),
            share * G,
            -G,
            "linear_upwind",
        );
    }
    let below = layer(1.0, 0.0, &format!("{SIMPLEC}{KEY}{BALANCE}"));
    let (mut s, _) = stop("I2 heated from below", &below, 3000);
    println!(
        "  largest speed {:.2e} of sqrt(f L)",
        largest(&velocity(&s)) / layer_speed()
    );
    for _ in 0..20 {
        for _ in 0..500 {
            s.step();
        }
        println!("  {}: {:.2e}", s.iteration(), largest(&velocity(&s)) / layer_speed());
    }
}
