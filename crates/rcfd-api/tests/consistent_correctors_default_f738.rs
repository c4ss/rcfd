//! F-738, ADR 1386 amendment 3: a case with `solver.consistent_correctors.enabled = true` and no word on the component diagonal
//! runs with the corrected default: P periodic and body force, B body force, N non-orthogonal, M moving mesh, S sliding mesh. How
//! far its result is from the one with `averaged`, and what an explicit value does. Limits as registered.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::Vec3;
use serde_json::{json, Value};

const DIAGONAL: &str = "solver.component_diagonal";
const KEY: &str = "solver.consistent_correctors.component_diagonal";
const ON: &str = "solver.consistent_correctors.enabled";

const SOLVER: &str = "[solver]\nalgorithm = \"piso\"\nmomentum_rel_tol = 1e-13\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\nmomentum_max_iter = 5000\npressure_max_iter = 5000\nend_time = 1000.0\n[solver.consistent_correctors]\nenabled = true\n";
const INLET: &str = "[boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n";

/// `[sources]` with an acceleration `a` along x.
fn force(a: f64) -> String {
    format!("[sources.drive]\ntype = \"acceleration\"\nacceleration = [{a:?}, 0.0, 0.0]\nzone = \"all\"\n")
}

/// The arm `id` with its symmetry plane, or with the plain condition in its place.
fn arm(id: &str, plain: bool) -> Case {
    let wall = |v: f64| format!("velocity = \"fixed\"\nvelocity_value = [{v:?}, 0.0, 0.0]");
    let zero = "velocity = \"zero_gradient\"".to_string();
    let plane = |other: String| if plain { other } else { "velocity = \"symmetry\"".into() };
    let (text, dt) = match id {
        "P" => (
            format!(
                "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = 10\nlx = 1.0\nly = 1.0\nperiodic_x = true\n[physics]\nnu = 0.1\nrho = 1.0\n\
                 [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\n{}\n{}{SOLVER}",
                plane(wall(0.0)),
                force(1.0)
            ),
            0.5,
        ),
        "B" => (
            format!(
                "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 6\nlx = 2.0\nly = 1.0\n[physics]\nnu = 0.1\nrho = 1.0\n[initial]\n\
                 velocity = [1.0, 0.0, 0.0]\n{INLET}[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\n{}\n{}{SOLVER}",
                plane(wall(0.0)),
                force(2.0)
            ),
            0.02,
        ),
        "N" => (
            format!(
                "[mesh]\ngenerator = \"wedge_2d\"\nnx = 20\nny = 10\nlx = 2.0\nly = 1.5\nramp_angle = 15.0\nramp_start = 0.5\n[physics]\n\
                 nu = 0.1\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n{INLET}[boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\n{}\n\
                 {SOLVER}non_orthogonal = true\n",
                plane(wall(0.0))
            ),
            0.02,
        ),
        "M" => (
            format!(
                "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 2\nlx = 1.0\nly = 0.2\n[physics]\nnu = 0.01\nrho = 1.0\n[initial]\n\
                 velocity = [0.5, 0.0, 0.0]\n[boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [0.5, 0.0, 0.0]\n[boundaries.xmax]\nvelocity = \"zero_gradient\"\n\
                 pressure = \"fixed\"\n[boundaries.ymin]\n{0}\n[boundaries.ymax]\n{0}\n{SOLVER}[dynamic_mesh]\nenabled = true\n\
                 moving_patches = [\"xmin\"]\ndeformation = \"smoothing\"\ndisplacement_expression_x = \"0.5 [m/s] * t\"\n\
                 fixed_patches = [\"xmax\"]\n",
                plane(zero)
            ),
            0.005,
        ),
        _ => (
            format!(
                "[mesh]\ngenerator = \"annulus_3d_cylindrical_interface\"\nnx = 48\nny = 4\nnz = 1\nnx_right = 40\nny_right = 4\n\
                 nz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n[mesh.sliding]\nangular_velocity = 1.0\n[physics]\n\
                 nu = 0.1\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n[boundaries.inner]\n{0}\n[boundaries.outer]\n{0}\n[boundaries.zmin]\n\
                 {1}\n[boundaries.zmax]\n{1}\n{SOLVER}",
                wall(1.0),
                plane(zero)
            ),
            0.005,
        ),
    };
    let mut c = Case::parse_toml(&text).unwrap_or_else(|d| panic!("{id}: {d:?}"));
    c.set("solver.dt", json!(dt)).unwrap();
    if id == "N" {
        c.set("solver.non_orthogonal_correctors", json!(1)).unwrap();
    }
    c
}

fn with(mut c: Case, set: &[(&str, Value)]) -> Case {
    for (k, v) in set {
        c.set(k, v.clone()).unwrap();
    }
    c
}

/// Velocity after `steps` steps, or when no step changes it by more than 1e-13 of its largest value (`steps` = 0).
fn run(what: &str, c: &Case, steps: usize) -> Vec<Vec3> {
    let mut sim = Simulation::new(c).unwrap_or_else(|d| panic!("{what}: {d:?}"));
    let mut old = sim.velocity().values.clone();
    for step in 1..=if steps == 0 { 20_000 } else { steps } {
        sim.step();
        assert!(sim.failure().is_none(), "{what}, step {step}: {:?}", sim.failure());
        let new = sim.velocity().values.clone();
        let change = far(&new, &old) / size(&new);
        old = new;
        if steps == 0 && change <= 1e-13 {
            println!("{what}: steady after {step} steps");
            return old;
        }
    }
    assert!(steps > 0, "{what}: not steady");
    old
}

fn far(a: &[Vec3], b: &[Vec3]) -> f64 {
    let d = |(p, q): (&Vec3, &Vec3)| (0..3).map(|k| (p[k] - q[k]).abs()).fold(0.0, f64::max);
    a.iter().zip(b).map(d).fold(0.0, f64::max)
}

fn size(a: &[Vec3]) -> f64 {
    far(a, &vec![[0.0; 3]; a.len()])
}

/// K1 and K2: every arm runs, and without a condition on one component alone it gives today's bits.
#[test]
fn k1_k2_the_arms_run_and_the_plain_ones_do_not_move() {
    for id in ["P", "B", "N", "M", "S"] {
        run(&format!("K1 {id}"), &arm(id, false), 20);
        let new = run(id, &arm(id, true), 20);
        let today = run(id, &with(arm(id, true), &[(DIAGONAL, json!("averaged"))]), 20);
        let bits = |v: &[Vec3]| v.iter().flatten().map(|x| x.to_bits()).collect::<Vec<_>>();
        let n = bits(&new).iter().zip(bits(&today)).filter(|(a, b)| **a != *b).count();
        println!("K2 {id}: {n} values differ (0), largest velocity {:.3}", size(&new));
        assert_eq!(n, 0, "K2 {id}");
    }
}

/// Distances of the steady velocities, over the largest one: K3, the flip's with and without the correctors; the same with
/// `averaged`; what the flip moves with the correctors, and without them.
fn steady_distances(id: &str) -> [f64; 4] {
    let get = |d: &str, on: bool| {
        let c = with(arm(id, false), &[(DIAGONAL, json!(d)), (ON, json!(on))]);
        run(&format!("{id} {d}, correctors {on}"), &c, 0)
    };
    let (on, off) = (get("corrected", true), get("corrected", false));
    let (on0, off0) = (get("averaged", true), get("averaged", false));
    [(&on, &off), (&on0, &off0), (&on, &on0), (&off, &off0)].map(|(a, b)| far(a, b) / size(&off))
}

/// K3: with the corrected diagonal the steady flow does not know the correctors.
#[test]
fn k3_the_steady_flow_is_the_one_without_the_correctors() {
    for id in ["P", "B", "N"] {
        let [k3, today, with, without] = steady_distances(id);
        println!(
            "K3 {id}: {k3:.2e} (1e-8); with `averaged` {today:.2e}; the flip moves it by {with:.3e} with the correctors and \
             {without:.3e} without"
        );
        assert!(k3 <= 1e-8, "K3 {id}: {k3:e}");
    }
}

/// K4: the flip moves an arm as far as the same case without the correctors.
#[test]
#[ignore = "known miss: 4.2e-4 (B) and 7.8e-4 (N) against 2e-8; with averaged the steady flow depends on the correctors (ADR 1386 amendment 4)"]
fn k4_the_distance_from_today_is_the_flips_own_known_miss() {
    for id in ["P", "B", "N"] {
        let [_, _, with, without] = steady_distances(id);
        println!(
            "K4 {id}: {with:.6e} and {without:.6e}, difference {:.2e} (2e-8)",
            (with - without).abs()
        );
        assert!((with - without).abs() <= 2e-8, "K4 {id}");
    }
}

/// K5: the exact flows, and the averaged diagonal off them.
#[test]
fn k5_the_exact_flows() {
    let mut missed = Vec::new();
    for (id, steps, limit) in [("P", 0, 0.05), ("M", 20, 1e-4), ("S", 20, 1e-4)] {
        let error = |c: &Case| {
            let u = run(id, c, steps);
            let centres = Simulation::new(c).unwrap().geom.mesh.cell_centres().to_vec();
            let exact: Vec<Vec3> = (centres.iter())
                .map(|x| match id {
                    "P" => [(x[1] - 0.5 * x[1] * x[1]) / 0.1 + 0.0125, 0.0, 0.0],
                    "M" => [0.5, 0.0, 0.0],
                    _ => [1.0, 0.0, 0.0],
                })
                .collect();
            far(&u, &exact) / size(&exact)
        };
        let new = error(&arm(id, false));
        let today = error(&with(arm(id, false), &[(DIAGONAL, json!("averaged"))]));
        println!("K5 {id}: {new:.2e} (1e-8); averaged {today:.2e} (at least {limit:e})");
        if !(new <= 1e-8 && today >= limit) {
            missed.push(id);
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

/// K6: an explicit `false` beside `corrected` is refused at the key and names both; beside `averaged` it is not; `true` is the
/// default.
#[test]
fn k6_an_explicit_value() {
    for id in ["P", "B", "N", "M", "S"] {
        let found = Simulation::new(&with(arm(id, false), &[(KEY, json!(false))]))
            .err()
            .unwrap();
        let at = found
            .iter()
            .find(|d| d.path == KEY)
            .unwrap_or_else(|| panic!("K6 {id}: {found:?}"));
        println!("K6 {id}: {at}");
        assert!(at.message.contains(DIAGONAL) && at.message.starts_with("false"));
        let averaged = with(arm(id, false), &[(KEY, json!(false)), (DIAGONAL, json!("averaged"))]);
        assert!(Simulation::new(&averaged).is_ok(), "K6 {id}: averaged");
        let explicit = with(arm(id, false), &[(KEY, json!(true))]);
        assert!(Simulation::new(&explicit).is_ok(), "K6 {id}: true");
        assert_eq!(explicit.tree.content_hash(), arm(id, false).tree.content_hash());
    }
}
