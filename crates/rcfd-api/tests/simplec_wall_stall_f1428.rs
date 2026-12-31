//! F-1428 (ADR 1560): why the momentum residual stands at 3e-7 with `solver.simplec_wall_compensation` in the rotating sector of
//! ADR 0117 (case G5 of `revolved_sector_w45b.rs`, copied here). The axial velocity is almost zero, 1.4e-6 m/s beside 38 m/s, and
//! the `reference` norm divides its rounding noise by its own size. `solver.residual_norm = "scaled"` divides by one scale for all
//! components and changes nothing else. Rows T1 to T6; the numbers are printed with `--nocapture`.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use std::sync::OnceLock;

const KEY: &str = "simplec_wall_compensation = true\n";
const REFERENCE: &str = "residual_norm = \"reference\"\n";
const SCALED: &str = "residual_norm = \"scaled\"\n";
const STEPS: usize = 3000;
const R_OUT: f64 = 0.25;

fn omega() -> f64 {
    1486.0 * 2.0 * std::f64::consts::PI / 60.0
}

/// Solid-body rotation of a 40 degree sector with periodic seams, an `mrf` zone over all of it.
fn sector(algorithm: &str, alpha_p: f64, extra: &str) -> Simulation {
    let w = omega();
    let wall = format!(
        "velocity = \"fixed\"\nvelocity_expression_x = \"-{w:?} [1/s] * y\"\nvelocity_expression_y = \"{w:?} [1/s] * x\"\n"
    );
    let text = format!(
        "[mesh]\ngenerator = \"annulus_3d_sector\"\nnx = 8\nny = 10\nnz = 24\nr_in = 0.124\nr_out = {R_OUT:?}\nlz = 0.4\nsector_angle = 40.0\n\
         [physics]\nnu = 0.49\nrho = 1.0\n[boundaries.inner]\n{wall}[boundaries.outer]\n{wall}\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n\
         [sources.rotor]\ntype = \"mrf\"\nrotation_axis = [0.0, 0.0, 1.0]\nangular_velocity = {w:?}\nzone = \"all\"\ncyclic_seams = true\n\
         [solver]\nalgorithm = \"{algorithm}\"\nconvection = \"central\"\nalpha_u = 0.8\nalpha_p = {alpha_p:?}\n\
         tolerance_u = 1e-10\ntolerance_p = 1e-9\nmax_iterations = 20000\n{extra}"
    );
    let case = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The state after [`STEPS`] iterations, and what was seen on the way.
struct Run {
    u: Vec<[f64; 3]>,
    p: Vec<f64>,
    flux: Vec<f64>,
    /// Last momentum residual.
    res_u: f64,
    /// First converged iteration and the velocity there.
    first: Option<(usize, Vec<[f64; 3]>)>,
}

fn run(mut sim: Simulation) -> Run {
    let (mut res_u, mut first) = (f64::NAN, None);
    for n in 1..=STEPS {
        let r = sim.step();
        res_u = r.res_u;
        if r.converged && first.is_none() {
            first = Some((n, sim.velocity().values.to_vec()));
        }
    }
    let at = first.as_ref().map(|f| f.0);
    println!("  res_u {res_u:.2e} after {STEPS}, first converged at {at:?}");
    Run {
        u: sim.velocity().values.to_vec(),
        p: sim.field("p").unwrap(),
        flux: sim.flux().to_vec(),
        res_u,
        first,
    }
}

fn reference() -> &'static Run {
    static R: OnceLock<Run> = OnceLock::new();
    R.get_or_init(|| run(sector("simplec", 1.0, &format!("{KEY}{REFERENCE}"))))
}

fn scaled() -> &'static Run {
    static R: OnceLock<Run> = OnceLock::new();
    R.get_or_init(|| run(sector("simplec", 1.0, &format!("{KEY}{SCALED}"))))
}

fn simple() -> &'static Run {
    static R: OnceLock<Run> = OnceLock::new();
    R.get_or_init(|| run(sector("simple", 0.3, "")))
}

/// Largest difference of a velocity component over the speed of the outer wall.
fn difference(a: &[[f64; 3]], b: &[[f64; 3]]) -> f64 {
    let d = a.iter().flatten().zip(b.iter().flatten());
    d.map(|(x, y)| (x - y).abs()).fold(0.0, f64::max) / (omega() * R_OUT)
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

#[test]
fn t1_the_reference_norm_stalls_with_the_key() {
    let r = reference();
    assert!(r.first.is_none(), "the stall of ADR 1539 is gone");
    assert!(r.res_u >= 1e-8, "{:e}", r.res_u);
}

#[test]
fn t2_with_one_scale_for_all_components_the_sector_converges_to_1e_10() {
    assert!(scaled().first.is_some(), "res_u {:e}", scaled().res_u);
}

/// Measured 1.16e-8: at the same target `scaled` stops earlier than `reference` (ADR 1560, addendum 1). T4 is the converged state.
#[test]
#[ignore = "known miss of ADR 1560, row T3"]
fn t3_the_velocity_where_it_stops_is_that_of_simple_known_miss() {
    let d = difference(&scaled().first.as_ref().expect("T2").1, &simple().u);
    println!("T3 {d:.2e}");
    assert!(d <= 1e-8, "{d:e}");
}

#[test]
fn t4_the_converged_velocity_is_that_of_simple() {
    let d = difference(&scaled().u, &simple().u);
    println!("T4 {d:.2e}");
    assert!(d <= 1e-8, "{d:e}");
}

#[test]
fn t5_the_norm_changes_the_reported_number_only() {
    let (a, b) = (reference(), scaled());
    assert_eq!(bits(&a.u.concat()), bits(&b.u.concat()), "velocity");
    assert_eq!(bits(&a.p), bits(&b.p), "pressure");
    assert_eq!(bits(&a.flux), bits(&b.flux), "flux");
}

/// Without the key the false flow is axial too: it makes the denominator large, so the default passes 1e-10.
#[test]
fn t6_the_false_flow_without_the_key_is_what_the_default_divides_by() {
    let largest = |r: &Run| r.u.iter().map(|v| v[2].abs()).fold(0.0, f64::max);
    let off = run(sector("simplec", 1.0, "simplec_wall_compensation = false\n"));
    assert!(off.first.is_some());
    let (a, b) = (largest(&off), largest(reference()));
    println!("T6 largest axial speed: {a:.2e} without the key, {b:.2e} with it");
    assert!(a >= 100.0 * b, "{a:e} {b:e}");
}
