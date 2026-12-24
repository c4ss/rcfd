//! F-1358 (ADR 1437) K1 and K3: a case whose implicit or strongly coupled step gives a flow that is not finite ends as diverged with
//! exit code 6 and says the step, the iteration and what the guard saw. A coupling that does not converge stays a failure.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::sim::Simulation;
use std::sync::Mutex;

const SOLVER: &str = "convection = \"central\"\ncomponent_diagonal = \"corrected\"\nmomentum_rel_tol = 1e-13\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\nmomentum_max_iter = 5000\npressure_max_iter = 5000\ndt = 0.005\nend_time = 0.05\n";

/// A solved rotor whose steps are sub-iterated at most `cap` times; `u` is the speed of the start.
fn implicit(cap: usize, u: &str, more: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"annulus_3d_cylindrical_interface\"\nnx = 48\nnx_right = 40\nny = 6\nny_right = 6\nnz = 1\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n
[mesh.sliding]\nmotion = \"rotor\"\n
[physics]\nnu = 0.01\n
[initial]\nvelocity_expression_x = \"-{u} [1/s] * y\"\nvelocity_expression_y = \"{u} [1/s] * x\"\n
[boundaries.inner]\nvelocity = \"fixed\"\n[boundaries.outer]\nvelocity = \"fixed\"\n[boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n
[solver]\nalgorithm = \"piso\"\nnon_orthogonal_correctors = 6\n{SOLVER}{more}
[motions.rotor]\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\nkind = \"solved\"\ninertia = 1.0\ncoupling = {{ scheme = \"implicit\", max_iterations = {cap} }}\n
[motions.rotor.initial]\nangular_velocity = 1.0\n"
    )
}

/// The piston on the box, its fluid load strongly coupled; `drive` is its dynamic mesh.
fn piston(drive: &str, u: &str, more: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 2\nlx = 1.0\nly = 0.2\n
[physics]\nnu = 0.01\nrho = 1.0\ngravity = [5.0, 0.0, 0.0]\n
[initial]\nvelocity = [{u}, 0.0, 0.0]\n
[boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n[boundaries.ymin]\nvelocity = \"zero_gradient\"\n[boundaries.ymax]\nvelocity = \"zero_gradient\"\n
[solver]\nalgorithm = \"piso\"\n{SOLVER}{more}
[dynamic_mesh]\nenabled = true\nmoving_patches = [\"xmin\"]\nfixed_patches = [\"xmax\"]\ndeformation = \"smoothing\"\n{drive}"
    )
}

fn body(u: &str, coupling: &str, more: &str) -> String {
    let drive = format!(
        "motion = \"six_dof\"\n[dynamic_mesh.six_dof]\nmass = 0.2\ninertia = [1.0, 1.0, 1.0]\ntranslation_locked = [false, true, true]\ngravity = true\n[dynamic_mesh.six_dof.coupling]\nscheme = \"strong\"\nadded_mass = 0.2\n{coupling}"
    );
    piston(&drive, u, more)
}

/// The same piston as a solved motion of `[motions]`.
fn region() -> String {
    let drive = "region_motion = \"piston\"\n[dynamic_mesh.region_coupling]\nscheme = \"strong\"\nadded_mass = 0.2\n
[motions.piston]\nkind = \"solved\"\ndofs = [\"translation\"]\naxis = [1.0, 0.0, 0.0]\norigin = [0.01, 0.0, 0.0]\ninertia = 0.2\n
[connectors.push]\ntype = \"constant\"\na = \"piston.translation\"\nvalue = 1.0\n";
    piston(drive, "0.0", "")
}

fn simulation(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn drive(s: Simulation) -> (RunOutcome, Simulation) {
    let s = Mutex::new(s);
    let opts = RunOptions {
        max_steps: Some(5),
        ..RunOptions::default()
    };
    let out = runctl::drive(&s, &opts, &|| false, &mut |_| {});
    (out, s.into_inner().unwrap())
}

#[test]
fn k1_a_third_step_that_is_not_finite_ends_as_diverged() {
    for (name, text, says) in [
        (
            "implicit",
            implicit(20, "0.2", ""),
            "[mesh.sliding] step 3 (t = 0.015): rotation coupling: step 3 ",
        ),
        (
            "strong body",
            body("0.0", "", ""),
            "dynamic_mesh: step 3, t = 1.500000e-2: strong coupling: non-finite ",
        ),
        (
            "strong region",
            region(),
            "dynamic_mesh: step 3, t = 1.500000e-2: strong coupling: non-finite ",
        ),
    ] {
        let mut s = simulation(&text);
        for _ in 0..2 {
            s.step();
            assert_eq!(s.failure(), None, "{name}");
        }
        assert!(!s.diverged() && s.divergence_json().is_none(), "{name}");
        let rows = |s: &Simulation| -> Vec<usize> {
            let names = s.monitors.names();
            names
                .iter()
                .filter(|n| n.starts_with("sliding_"))
                .map(|n| s.monitors.get(n).unwrap().x.len())
                .collect()
        };
        let before = rows(&s);
        s.pimple_solver_mut().unwrap().settings.nu = f64::NAN;
        let (out, s) = drive(s);
        println!("K1 {name}: {} {} \"{}\"", out.state, out.exit_code, out.reason);
        assert_eq!((out.state, out.exit_code), ("diverged", 6), "{name}");
        assert!(
            out.reason.starts_with(says) && out.reason.contains("iteration 1"),
            "{name}"
        );
        assert!(
            out.reason.contains("; PIMPLE divergence guard: ") && out.reason.contains("(not finite) at step 3"),
            "{name}"
        );
        let d = s.divergence_json().unwrap();
        println!("K1 {name}: {d}");
        assert!(
            d["kind"] == "non_finite" && d["step"] == 3 && d["last_good"] == 2,
            "{name}: {d}"
        );
        assert_eq!(rows(&s), before, "{name}: no row of the third step");
    }
}

#[test]
fn k3_a_coupling_that_does_not_converge_stays_a_failure() {
    for (name, text) in [
        ("implicit", implicit(2, "0.2", "")),
        (
            "strong body",
            body("0.0", "at_cap = \"stop\"\nmax_iterations = 2\n", ""),
        ),
    ] {
        let (out, s) = drive(simulation(&text));
        println!("K3 {name}: {} {} \"{}\"", out.state, out.exit_code, out.reason);
        assert_eq!((out.state, out.exit_code), ("failed", 1), "{name}");
        assert!(out.reason.contains("did not converge in 2 iterations"), "{name}");
        assert!(!s.diverged() && s.divergence_json().is_none(), "{name}");
    }
}
