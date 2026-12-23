//! The three small sectors of F-1353 (ADR 1431), for the tests of `rcfd-api` and `rcfd-cli`, and the files that the program wrote
//! for them on Windows and on Linux after 12 iterations or steps.
#![allow(dead_code)]

use std::path::PathBuf;

/// A sector of 60 degrees with cyclic seams in a rotating frame and a flow along its axis.
fn sector(solver: &str, inlet: &str, nu: &str, more: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 12\nny = 2\nnx_right = 10\nny_right = 2\nsector_angle = 60.0\nnz = 2\nnz_right = 2\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.5\n\
         [physics]\nnu = {nu}\n[initial]\nvelocity = [0.0, 0.0, 1.0]\n[boundaries.inner]\nvelocity = \"fixed\"\n[boundaries.outer]\nvelocity = \"fixed\"\n\
         [boundaries.zmin]\nvelocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]\n{inlet}\n[boundaries.zmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [sources.frame]\ntype = \"rotating_frame\"\nrotation_axis = [0.0, 0.0, 1.0]\nangular_velocity = 0.5\ncentrifugal = true\n\
         [solver]\n{solver}\n{more}\n"
    )
}

const STEADY: &str = "algorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 100000\ntolerance_u = 1e-14\ntolerance_p = 1e-14\nmomentum_rel_tol = 1e-10\npressure_rel_tol = 1e-10\npressure_max_iter = 2000";
const PIMPLE: &str = "algorithm = \"pimple\"\nn_outer = 2\nconvection = \"upwind\"\ndt = 0.02\nend_time = 1000.0\npressure_rel_tol = 1e-10\npressure_max_iter = 2000";
const SST: &str = "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 10.0";

pub fn steady() -> String {
    sector(STEADY, "", "0.05", "")
}
pub fn pimple() -> String {
    sector(PIMPLE, "", "0.05", "")
}
pub fn sst() -> String {
    sector(STEADY, "turbulence_length = 0.05", "1e-5", SST)
}

/// Name and case text.
pub fn all() -> Vec<(&'static str, String)> {
    vec![("steady", steady()), ("pimple", pimple()), ("sst", sst())]
}

pub const SYSTEMS: [&str; 2] = ["windows", "linux"];

/// The committed file of `name` that `system` wrote.
pub fn file(name: &str, system: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../rcfd-api/tests/f1353/{name}_{system}.rcfd"))
}
