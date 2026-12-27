//! The small cases of F-1473 (ADR 1606): runs whose mesh or frame moves, and the runs at rest whose files they are given.
#![allow(dead_code)]

use crate::f1452::{self, change};
use crate::f1455::{self, passage, passage_that_speeds_up, P_OUT, SST, STEADY, VENT};

/// Steps of a run at rest before its file is written.
pub const CUT: usize = 12;

/// A box with an inflow, 160 cells, at rest.
pub fn still_box(solver: &str, sst: bool) -> String {
    let t = change(&f1455::vented_box(solver), VENT, P_OUT);
    if !sst {
        return t;
    }
    let inflow = "velocity_value = [1.0, 0.0, 0.0]\n";
    let t = change(&t, "nu = 0.1\n", "nu = 1e-3\n");
    change(
        &t,
        inflow,
        &format!("{inflow}turbulence_spec = \"values\"\nk_value = 0.01\nomega_value = 10.0\n"),
    ) + SST
}

/// The tail for a wall that has moved by the time of the file.
pub const MOVED: &str = f1455::MOVING_WALL;

/// The tail for a wall that starts to move at the time of the file.
pub fn moves_later() -> String {
    change(MOVED, "t^2", "max(t - 0.24 [s], 0 [s])^2")
}

/// A ring whose outer wall slides past at 0.1 m/s; 144 cells.
pub fn ring() -> String {
    "[mesh]\ngenerator = \"cylinder_ogrid\"\nnx = 24\nny = 6\nr_in = 1.0\nr_out = 2.0\ndepth = 0.1\n[physics]\nnu = 1.0\nrho = 1.0\n\
     [boundaries.cylinder]\nvelocity = \"fixed\"\n[boundaries.farfield]\nvelocity = \"fixed\"\nvelocity_value = [0.1, 0.0, 0.0]\n[solver]\n\
     algorithm = \"pimple\"\nn_outer = 3\nn_correctors = 2\nconvection = \"central\"\ndt = 0.02\nend_time = 100.0\n"
        .into()
}

/// The tail that lets the inner cylinder of [`ring`] go.
pub const BODY: &str = "[dynamic_mesh]\nenabled = true\nmotion = \"six_dof\"\nmoving_patches = [\"cylinder\"]\nfixed_patches = [\"farfield\"]\n\
     deformation = \"smoothing\"\n[dynamic_mesh.six_dof]\nmass = 1.0\ninertia = [1.0, 1.0, 1.0]\n";

/// The sector of ADR 1601 with a fixed outlet pressure, in a frame at constant speed or one that speeds up.
pub fn sector(speeds_up: bool, sst: bool, steady: bool) -> String {
    let t = if speeds_up {
        passage_that_speeds_up()
    } else {
        passage().2
    };
    let radial = "bc_kind = \"radial_equilibrium_outlet\"\nradial_reference = \"area_average\"\nswirl_axis = [0.0, 0.0, 1.0]\nbc_pressure = 0.0\n\
                  radial_frame_rate = 0.5";
    let mut t = change(&t, radial, P_OUT);
    if !sst {
        t = change(&t, SST, "");
        t = change(
            &t,
            "turbulence_spec = \"values\"\nk_value = 0.01\nomega_value = 10.0\n",
            "\n",
        );
        t = change(&t, "nu = 1e-3", "nu = 0.1");
    }
    if steady {
        let from = t.find("[solver]\n").unwrap() + "[solver]\n".len();
        let to = t.find("\n[reports.p]").unwrap();
        t.replace_range(from..to, STEADY);
    }
    t
}

/// The channel of ADR 1386, row O1: at rest, or with a cylinder that moves with the flow.
pub fn background(solver: &str) -> String {
    let side = "velocity = \"symmetry\"";
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 40\nny = 20\nlx = 4.0\nly = 2.0\n[physics]\nnu = 0.05\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.ymin]\n{side}\n[boundaries.ymax]\n{side}\n\
         [boundaries.xmax]\n{P_OUT}\n[solver]\n{solver}"
    )
}

pub const OVERSET_PISO: &str = "algorithm = \"piso\"\nconvection = \"central\"\nmomentum_rel_tol = 1e-8\npressure_rel_tol = 1e-8\ndt = 0.02\nend_time = 1000.0\n";

pub fn overset() -> String {
    let t = change(
        &background(OVERSET_PISO),
        "[physics]\n",
        "[mesh.overset]\nn_theta = 32\nn_r = 8\nr_in = 0.25\nr_out = 0.7\nhole_radius = 0.45\ncentre = [1.5, 1.0, 0.0]\nvelocity = [0.5, 0.0, 0.0]\n[physics]\n",
    );
    change(
        &t,
        "[solver]\n",
        "[boundaries.c_cylinder]\nvelocity = \"fixed\"\n[boundaries.c_farfield]\nvelocity = \"zero_gradient\"\n[solver]\n",
    )
}

/// The annulus of ADR 1591 with its rotor at rest, in time or steady.
pub fn frozen(steady: bool) -> String {
    let t = change(&f1452::text(false), "[mesh.sliding]\nangular_velocity = 1.0\n\n", "");
    if !steady {
        return t;
    }
    let from = t.find("[solver]\n").unwrap() + "[solver]\n".len();
    format!("{}{STEADY}non_orthogonal_correctors = 2\n", &t[..from])
}
