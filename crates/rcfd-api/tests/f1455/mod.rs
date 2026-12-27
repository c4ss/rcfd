//! The small cases of F-1455 (ADR 1601): runs in time with `bc_kind` patches, for the tests of `rcfd-api` and `rcfd-cli`.
#![allow(dead_code)]

/// A whole run, and where it is stopped.
pub const WHOLE: usize = 24;
pub const STOPS: [usize; 2] = [1, 12];

pub const PISO: &str = "algorithm = \"piso\"\ntime_scheme = \"bdf2\"\nconvection = \"upwind\"\nmomentum_rel_tol = 1e-8\npressure_rel_tol = 1e-8\ndt = 0.02\nend_time = 1000.0\n";
pub const PIMPLE: &str = "algorithm = \"pimple\"\nn_outer = 2\ntime_scheme = \"euler\"\nconvection = \"upwind\"\nmomentum_rel_tol = 1e-8\npressure_rel_tol = 1e-8\ndt = 0.02\nend_time = 1000.0\n";
pub const STEADY: &str = "algorithm = \"simplec\"\nconvection = \"upwind\"\nmomentum_rel_tol = 1e-8\npressure_rel_tol = 1e-8\nmax_iterations = 100000\ntolerance_u = 1e-10\ntolerance_p = 1e-10\n";
/// The tail of a case with `k_omega_sst`.
pub const SST: &str = "\n[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 10.0\n";

pub const P_OUT: &str = "velocity = \"zero_gradient\"\npressure = \"fixed\"";
pub const VENT: &str = "bc_kind = \"vent\"\nloss_coefficient = 0.5";
pub const TOTAL: &str = "bc_kind = \"total_pressure_inlet\"\nbc_pressure = 0.5";
pub const TARGET: &str = "bc_kind = \"target_mass_flow_outlet\"\ntarget_mass_flow = 0.08\nbc_pressure = 0.0\npressure_update = \"guarded_secant\"";

pub fn pimple_bdf2() -> String {
    PIMPLE.replace("euler", "bdf2")
}

/// A case: the kind under test, its patch and its text.
pub type Case = (&'static str, &'static str, String);

fn physics(sst: bool) -> &'static str {
    if sst {
        "nu = 1e-3"
    } else {
        "nu = 0.1"
    }
}

fn turbulent_in(sst: bool) -> &'static str {
    if sst {
        "turbulence_spec = \"values\"\nk_value = 0.01\nomega_value = 10.0"
    } else {
        ""
    }
}

/// The reports of a patch and the model.
fn tail(patch: &str, sst: bool) -> String {
    format!(
        "\n[reports.p]\ntype = \"area_average\"\npatch = \"{patch}\"\nfield = \"p\"\n[reports.m]\ntype = \"mass_flow\"\npatch = \"{patch}\"\n{}",
        if sst { SST } else { "" }
    )
}

/// A channel of 160 cells; `at` is the patch under test.
fn channel(inlet: &str, outlet: &str, at: &str, solver: &str, sst: bool) -> String {
    format!(
        "[mesh]\ngenerator = \"channel_2d\"\nnx = 20\nny = 8\nlx = 2.0\nly = 1.0\ndepth = 0.1\n[physics]\nrho = 1.0\n{}\n[boundaries.inlet]\n{inlet}\n{}\n\
         [boundaries.outlet]\n{outlet}\n[boundaries.walls]\nvelocity = \"fixed\"\n[solver]\n{solver}{}",
        physics(sst),
        turbulent_in(sst),
        tail(at, sst)
    )
}

/// A box of 144 cells with the conditions of its left, right, lower and upper side.
fn square(sides: [&str; 4], at: &str, solver: &str, sst: bool) -> String {
    let [a, b, c, d] = sides;
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 12\nny = 12\nlx = 1.0\nly = 1.0\n[physics]\nrho = 1.0\n{}\n[boundaries.xmin]\n{a}\n[boundaries.xmax]\n{b}\n\
         [boundaries.ymin]\n{c}\n[boundaries.ymax]\n{d}\n[solver]\n{solver}{}",
        if sst { "nu = 1e-3" } else { "nu = 0.01" },
        tail(at, sst)
    )
}

const V_IN: &str = "velocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]";

/// An annulus of 720 cells with swirl.
fn radial(solver: &str, sst: bool) -> String {
    let wall = "velocity = \"fixed\"\nvelocity_expression_x = \"-0.4 [m/s] * y * 1 [m] / (x * x + y * y)\"\nvelocity_expression_y = \"0.4 [m/s] * x * 1 [m] / (x * x + y * y)\"\nvelocity_expression_z = \"1 [m/s]\"";
    let side = if sst { "turbulence = \"wall\"" } else { "" };
    format!(
        "[mesh]\ngenerator = \"annulus_3d\"\nnx = 24\nny = 5\nnz = 6\nr_in = 0.5\nr_out = 1.0\nlz = 0.8\n[physics]\n{}\nrho = 1.0\n[initial]\n\
         velocity = [0.0, 0.0, 1.0]\n[boundaries.inner]\n{wall}\n{side}\n[boundaries.outer]\n{wall}\n{side}\n[boundaries.zmin]\n{wall}\n{}\n[boundaries.zmax]\n\
         bc_kind = \"radial_equilibrium_outlet\"\nswirl_axis = [0.0, 0.0, 1.0]\nbc_pressure = 0.0\n[solver]\n{solver}{}",
        physics(sst),
        turbulent_in(sst),
        tail("zmax", sst)
    )
}

/// R1: the four kinds whose pressure has a memory.
pub fn four(solver: &str, sst: bool) -> Vec<Case> {
    vec![
        ("vent", "outlet", channel(V_IN, VENT, "outlet", solver, sst)),
        (
            "total_pressure_inlet",
            "inlet",
            channel(TOTAL, P_OUT, "inlet", solver, sst),
        ),
        ("radial_equilibrium_outlet", "zmax", radial(solver, sst)),
        (
            "target_mass_flow_outlet",
            "outlet",
            channel(TOTAL, TARGET, "outlet", solver, sst),
        ),
    ]
}

/// R2: the other kinds.
pub fn others(solver: &str, sst: bool) -> Vec<Case> {
    let t = turbulent_in(sst);
    let outlet = |more: &str| format!("bc_kind = \"pressure_outlet\"\nbc_pressure = 0.0\n{more}");
    let drive = format!("{P_OUT}\npressure_value = -2.0");
    let wall = "velocity = \"fixed\"";
    let inlet = format!("{V_IN}\n{t}");
    let lid = format!("velocity = \"fixed\"\nvelocity_value = [-3.0, 0.0, 0.0]\n{t}");
    let feed = format!("bc_kind = \"mass_flow\"\nmass_flow_source_patch = \"xmax\"\nmass_flow_fraction = 0.3\n{t}");
    let open = "bc_kind = \"opening\"\nbc_pressure = 0.0";
    vec![
        ("opening", "inlet", channel(open, &drive, "inlet", solver, sst)),
        (
            "total backflow",
            "inlet",
            channel(
                &outlet("backflow_pressure = \"total\"\nbackflow_direction = \"zero_gradient\""),
                &drive,
                "inlet",
                solver,
                sst,
            ),
        ),
        (
            "area average",
            "outlet",
            channel(V_IN, &outlet("pressure_average = \"area\""), "outlet", solver, sst),
        ),
        (
            "prevent_reverse_flow",
            "xmax",
            square(
                [&inlet, &outlet("prevent_reverse_flow = true"), wall, &lid],
                "xmax",
                solver,
                sst,
            ),
        ),
        (
            "outflow",
            "outlet",
            channel(V_IN, "bc_kind = \"outflow\"", "outlet", solver, sst),
        ),
        (
            "mass_flow with a source",
            "ymax",
            square([&inlet, P_OUT, wall, &feed], "ymax", solver, sst),
        ),
    ]
}

/// R3: a sector in a rotating frame, periodic, as the passage of a fan.
pub fn passage() -> Case {
    let solver = format!(
        "{}n_correctors = 2\n[solver.consistent_correctors]\nenabled = true\n",
        pimple_bdf2()
    );
    let t = format!(
        "[mesh]\ngenerator = \"annulus_3d_sector\"\nsector_angle = 60.0\nnx = 8\nny = 5\nnz = 6\nr_in = 0.5\nr_out = 1.0\nlz = 0.8\n[physics]\nnu = 1e-3\n\
         rho = 1.0\n[initial]\nvelocity = [0.0, 0.0, 1.0]\n[boundaries.inner]\nvelocity = \"fixed\"\n[boundaries.outer]\nvelocity = \"fixed\"\n[boundaries.zmin]\n\
         velocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]\n{}\n[boundaries.zmax]\nbc_kind = \"radial_equilibrium_outlet\"\nradial_reference = \"area_average\"\n\
         swirl_axis = [0.0, 0.0, 1.0]\nbc_pressure = 0.0\nradial_frame_rate = 0.5\n[sources.frame]\ntype = \"rotating_frame\"\nrotation_axis = [0.0, 0.0, 1.0]\n\
         angular_velocity = 0.5\ncentrifugal = true\n[solver]\n{solver}{}",
        turbulent_in(true),
        tail("zmax", true)
    );
    ("passage", "zmax", t)
}

/// Amendments 3 and 4: the channel of the vent in [`four`] as a box, so that its two walls are two patches; the vent is at `xmax`.
pub fn vented_box(solver: &str) -> String {
    let wall = "velocity = \"fixed\"";
    let mut t = square([V_IN, VENT, wall, wall], "xmax", solver, false);
    for (from, to) in [
        ("nx = 12\nny = 12\nlx = 1.0\n", "nx = 20\nny = 8\nlx = 2.0\n"),
        ("nu = 0.01\n", "nu = 0.1\n"),
    ] {
        assert_eq!(t.matches(from).count(), 1, "{from}");
        t = t.replace(from, to);
    }
    t
}

/// The tail that moves the wall `ymax` of [`vented_box`].
pub const MOVING_WALL: &str = "\n[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymax\"]\ndeformation = \"smoothing\"\ndisplacement_expression_y = \"0.05 [m/s^2] * t^2\"\nfixed_patches = [\"ymin\"]\n";

/// [`passage`] with a frame whose speed changes in time.
pub fn passage_that_speeds_up() -> String {
    let t = passage().2;
    let steady = "rotation_axis = [0.0, 0.0, 1.0]\nangular_velocity = 0.5\n";
    assert_eq!(t.matches(steady).count(), 1);
    t.replace(steady, "motion = \"spin\"\n")
        + "\n[motions.spin]\nkind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\nangle_expression = \"0.25 * (t / 1 [s])^2\"\n"
}
