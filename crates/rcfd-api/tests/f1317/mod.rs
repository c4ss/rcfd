//! The small cases of F-1317 (ADR 1395), for the tests of `rcfd-api` and `rcfd-cli`.
#![allow(dead_code)]

/// One small case per state that a restart file has to hold (ADR 1395).
pub fn channel(inlet: &str, outlet: &str, physics: &str, solver: &str, extra: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"channel_2d\"\nnx = 20\nny = 8\nlx = 2.0\nly = 1.0\ndepth = 0.1\n[physics]\nrho = 1.0\n{physics}\n\
         [boundaries.inlet]\n{inlet}\n[boundaries.outlet]\n{outlet}\n[boundaries.walls]\nvelocity = \"fixed\"\n[solver]\n{solver}\n{extra}\n"
    )
}
pub const NU: &str = "nu = 0.1";
pub const V_IN: &str = "velocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]";
pub const P_OUT: &str = "velocity = \"zero_gradient\"\npressure = \"fixed\"";
pub const SOLVE: &str = "convection = \"upwind\"\nmomentum_rel_tol = 1e-8\npressure_rel_tol = 1e-8\npressure_max_iter = 2000\nmax_iterations = 100000\ntolerance_u = 1e-14\ntolerance_p = 1e-14\n";

pub fn simplec() -> String {
    format!("algorithm = \"simplec\"\n{SOLVE}")
}
pub fn simple() -> String {
    format!("algorithm = \"simple\"\n{SOLVE}")
}
pub fn piso(extra: &str) -> String {
    format!(
        "algorithm = \"piso\"\ntime_scheme = \"bdf2\"\nconvection = \"upwind\"\ndt = 0.01\nend_time = 1000.0\n{extra}"
    )
}

/// A transient run with two outer iterations.
pub const PIMPLE: &str = "algorithm = \"pimple\"\nn_outer = 2\nconvection = \"upwind\"\ndt = 0.02\nend_time = 1000.0\n";

pub fn rotating(solver: &str, more: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nny = 6\nnx_right = 20\nny_right = 6\nsector_angle = 60.0\nnz = 3\nnz_right = 3\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.5\n\
         [physics]\nnu = 0.05\n[initial]\nvelocity = [0.0, 0.0, 1.0]\n[boundaries.inner]\nvelocity = \"fixed\"\n[boundaries.outer]\nvelocity = \"fixed\"\n\
         [boundaries.zmin]\nvelocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]\n[boundaries.zmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [sources.frame]\ntype = \"rotating_frame\"\nrotation_axis = [0.0, 0.0, 1.0]\nangular_velocity = 0.5\ncentrifugal = true\n[solver]\n{solver}\n{more}"
    )
}

pub fn bulk(solver: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 6\nny = 12\nlx = 1.0\nly = 1.0\nperiodic_x = true\n[physics]\nnu = 0.1\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n[solver]\n{solver}bulk_velocity = 1.0\n"
    )
}

pub fn closed_box(physics: &str, walls: [&str; 4], solver: &str, extra: &str) -> String {
    let [a, b, c, d] = walls;
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 12\nny = 12\nlx = 1.0\nly = 1.0\n[physics]\nrho = 1.0\n{physics}\n[boundaries.xmin]\nvelocity = \"fixed\"\n{a}\n\
         [boundaries.xmax]\nvelocity = \"fixed\"\n{b}\n[boundaries.ymin]\nvelocity = \"fixed\"\n{c}\n[boundaries.ymax]\nvelocity = \"fixed\"\n{d}\n[solver]\n{solver}\n{extra}\n"
    )
}

pub fn buoyant(solver: &str) -> String {
    let physics = "nu = 0.71\ncp = 1.0\nconductivity = 1.0\nthermal_expansion = 1.0\ngravity = [0.0, -710.0, 0.0]\nreference_temperature = 0.5";
    let hot = "temperature = \"fixed\"\ntemperature_value = 1.0";
    let cold = "temperature = \"fixed\"\ntemperature_value = 0.0";
    closed_box(
        physics,
        [hot, cold, "", ""],
        solver,
        "[energy]\nenabled = true\nbuoyancy = true\nrelax = 0.9\n[initial]\ntemperature = 0.5\n",
    )
}

pub fn cavity(solver: &str, extra: &str) -> String {
    closed_box(
        "nu = 0.01",
        ["", "", "", "velocity_value = [1.0, 0.0, 0.0]"],
        solver,
        extra,
    )
}

pub const FAN: &str = "[components.fan]\ntype = \"fan\"\nzone = \"box\"\nbox_min = [0.42, -1.0, -1.0]\nbox_max = [0.58, 2.0, 1.0]\ndirection = [1.0, 0.0, 0.0]\ncurve_flow = [0.0, 0.1, 0.2]\ncurve_pressure = [2.0, 1.4, 0.0]\nrelax = 0.3\n";
pub const JUMP: &str = "[components.jump]\ntype = \"porous_jump\"\nzone = \"box\"\nbox_min = [1.22, -1.0, -1.0]\nbox_max = [1.38, 2.0, 1.0]\ndirection = [1.0, 0.0, 0.0]\nthickness = 0.02\npermeability = 1e-2\ninertial_resistance = 10.0\n";
pub const FAN_BOUNDARY: &str = "[components.fan]\ntype = \"fan_boundary\"\npatch = \"inlet\"\ncurve_flow = [0.0, 0.1, 0.2]\ncurve_pressure = [2.0, 1.4, 0.0]\nreference_pressure = 0.0\nrelax = 0.3\n";
pub const NETWORK: &str = "[components.net]\ntype = \"network_outlet\"\npatch = \"outlet\"\nreference_pressure = 0.0\nresistance_linear = 10.0\n";
pub const TARGET: &str = "bc_kind = \"target_mass_flow_outlet\"\ntarget_mass_flow = 0.1\nbc_pressure = 0.0\npressure_update = \"guarded_secant\"";
pub const TOTAL: &str = "bc_kind = \"total_pressure_inlet\"\nbc_pressure = 0.5";

/// Each case whose restart file holds the whole state after ADR 1395, or did before.
pub fn held() -> Vec<(&'static str, String)> {
    let run = |inlet: &str, outlet: &str, extra: &str| channel(inlet, outlet, NU, &simplec(), extra);
    let pseudo = |c: &str| {
        channel(
            V_IN,
            P_OUT,
            NU,
            &format!("{}pseudo_mode = \"local\"\npseudo_control = \"{c}\"\n", simplec()),
            "",
        )
    };
    vec![
        ("rotating frame", rotating(&simplec(), "")),
        ("bulk velocity simplec", bulk(&simplec())),
        ("bulk velocity simple", bulk(&simple())),
        ("bulk velocity, oblique", bulk(&format!("{}bulk_direction = [1.0, 0.2, 0.0]\nsimplec_wall_compensation = false\n", simplec()))),
        ("mixing plane", mixing(&simplec(), "")),
        ("mixing plane, every 5", mixing(&simplec(), "every = 5\n")),
        ("transient mixing plane, pimple", mixing(PIMPLE, "transient_coupled = true\n")),
        ("transient mixing plane, pimple, every 5", mixing(PIMPLE, "transient_coupled = true\nevery = 5\n")),
        ("transient mixing plane, piso", mixing(&piso(""), "transient_coupled = true\n")),
        ("transient mixing plane, piso, every 5", mixing(&piso(""), "transient_coupled = true\nevery = 5\n")),
        ("buoyancy", buoyant(&simplec())),
        ("body force", channel(V_IN, P_OUT, "nu = 0.1\nbody_force = [0.0, -1.0, 0.0]", &simplec(), "")),
        ("pseudo control ser", pseudo("ser")),
        ("pseudo control ser2", pseudo("ser2")),
        ("fan", run(P_OUT, P_OUT, FAN)),
        ("porous jump", run(V_IN, P_OUT, JUMP)),
        ("fan boundary", run(P_OUT, P_OUT, FAN_BOUNDARY)),
        ("network", run(V_IN, P_OUT, NETWORK)),
        ("vent", run(V_IN, "bc_kind = \"vent\"\nloss_coefficient = 0.5", "")),
        ("opening", run("bc_kind = \"opening\"\nbc_pressure = 0.0", &format!("{P_OUT}\npressure_value = -2.0"), "")),
        ("total pressure", run(TOTAL, P_OUT, "")),
        ("target mass flow", run(TOTAL, TARGET, "")),
        ("rheology relax", channel(V_IN, P_OUT, NU, &simplec(), "[rheology]\nmodel = \"power_law\"\nconsistency_index = 0.1\npower_index = 0.6\nmax_viscosity = 100.0\nmin_viscosity = 1e-4\nrelax = 0.5\n")),
        ("radial equilibrium", radial()),
        ("solids, prescribed flow", solids()),
        ("rosseland", radiation("rosseland")),
        ("transient fan", channel(P_OUT, P_OUT, NU, &piso(""), FAN)),
    ]
}

pub fn radial() -> String {
    let wall = "velocity = \"fixed\"\nvelocity_expression_x = \"-0.4 [m/s] * y * 1 [m] / (x * x + y * y)\"\nvelocity_expression_y = \"0.4 [m/s] * x * 1 [m] / (x * x + y * y)\"\nvelocity_expression_z = \"1 [m/s]\"";
    format!(
        "[mesh]\ngenerator = \"annulus_3d\"\nnx = 24\nny = 5\nnz = 6\nr_in = 0.5\nr_out = 1.0\nlz = 0.8\n[physics]\nnu = 0.1\nrho = 1.0\n[initial]\nvelocity = [0.0, 0.0, 1.0]\n\
         [boundaries.inner]\n{wall}\n[boundaries.outer]\n{wall}\n[boundaries.zmin]\n{wall}\n[boundaries.zmax]\nbc_kind = \"radial_equilibrium_outlet\"\nswirl_axis = [0.0, 0.0, 1.0]\nbc_pressure = 0.0\n[solver]\n{}",
        simplec()
    )
}

pub fn solids() -> String {
    let physics = "nu = 0.01\ncp = 1.0\nconductivity = 0.1";
    let (hot, cold) = (
        "temperature = \"fixed\"\ntemperature_value = 400.0",
        "temperature = \"fixed\"\ntemperature_value = 300.0",
    );
    closed_box(physics, [hot, cold, "", ""], &format!("{}frozen_flow = true\n", simple()),
        "[energy]\nenabled = true\nrelax = 0.9\n[initial]\ntemperature = 350.0\n[solids.a]\nzone = \"box\"\nbox_min = [-10.0, -10.0, -10.0]\nbox_max = [0.5, 10.0, 10.0]\nconductivity = 1.0\ndensity = 3.0\nspecific_heat = 1.0\n")
}

pub fn radiation(model: &str) -> String {
    let inlet = format!("{V_IN}\ntemperature = \"fixed\"\ntemperature_value = 1000.0\nemissivity = 1.0");
    let physics = "nu = 0.1\ncp = 1005.0\nconductivity = 50.0";
    let extra = format!("[energy]\nenabled = true\nbuoyancy = false\nrelax = 0.9\n[initial]\ntemperature = 750.0\n[radiation]\nmodel = \"{model}\"\nabsorption_coefficient = 1.0\nscattering_coefficient = 0.0\n");
    channel(&inlet, P_OUT, physics, &simplec(), &extra)
        .replace("[boundaries.walls]\nvelocity = \"fixed\"", "[boundaries.walls]\nvelocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = 500.0\nemissivity = 1.0")
}

pub fn chemistry(mech: &str, thermo: &str, b0: f64, d: f64, extra: &str) -> String {
    let fixed = |n: &str, v: f64| format!("[species.{n}.boundaries.inlet]\ntype = \"fixed\"\nvalue = {v}\n");
    channel(V_IN, P_OUT, NU, &simplec(), &format!(
        "[species.A]\ndiffusivity = {d}\ninitial = {}\n{}[species.B]\nremainder = true\ninitial = {b0}\n[chemistry]\nmechanism_text = '''\n{mech}'''\nthermo_text = '''\n{thermo}'''\nmodel = \"finite_rate\"\ndensity = 1.0\ntemperature = 1000.0\n{extra}",
        1.0 - b0, fixed("A", 1.0)))
}

pub fn plug() -> String {
    format!("[mesh]\ngenerator = \"channel_2d\"\nnx = 40\nny = 1\nlx = 2.0\nly = 0.5\ndepth = 0.1\n[physics]\nnu = 1e-3\nrho = 1.0\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n[boundaries.inlet]\n{V_IN}\n[boundaries.outlet]\n{P_OUT}\n[boundaries.walls]\n{V_IN}\n[solver]\n{}h_operator = \"from_solution\"\n\
        [particles]\nenabled = true\ntwo_way = true\ntwo_way_relax = 0.5\ntwo_way_tolerance = 1e-10\ndensity = 1000.0\ndrag = \"stokes\"\nintegration = \"analytic\"\ngravity = false\nend_time = 6.0\ndt = 0.02\n[particles.injection.p]\nkind = \"surface\"\npatch = \"inlet\"\nvelocity_mode = \"given\"\nvelocity = [0.0, 0.0, 0.0]\ndiameter = 3.0e-3\nrate = 2000.0\nstart_time = 0.0\nend_time = 0.5\nmass_flow = 0.02\n", simplec())
}

pub fn mixing(solver: &str, key: &str) -> String {
    let swirl = "velocity = \"fixed\"\nvelocity_expression_x = \"-0.4 [m/s] * y * 1 [m] / (x * x + y * y)\"\nvelocity_expression_y = \"0.4 [m/s] * x * 1 [m] / (x * x + y * y)\"\n";
    let w = "velocity_expression_z = \"1 [m/s]\"";
    let wd = "velocity_expression_z = \"1 [m/s] * (1 + 0.3 * x / sqrt(x * x + y * y))\"";
    format!("[mesh]\ngenerator = \"annulus_3d_stage\"\nnx = 24\nny = 5\nnz = 4\nnz_right = 4\nr_in = 0.5\nr_out = 1.0\nlz = 0.8\n[physics]\nnu = 0.1\nrho = 1.0\n[initial]\nvelocity_expression_z = \"1 [m/s]\"\n[boundaries.inner]\n{swirl}{w}\n[boundaries.outer]\n{swirl}{w}\n[boundaries.zmin]\n{swirl}{wd}\n\
        [boundaries.plane_out]\n{P_OUT}\n[boundaries.plane_in]\nvelocity = \"fixed\"\nvelocity_value = [0.0, 0.0, 1.0]\n[boundaries.zmax]\n{P_OUT}\n[solver]\n{solver}\n[mixing_plane]\nenabled = true\nupstream_patch = \"plane_out\"\ndownstream_patch = \"plane_in\"\nbands = 5\nrelax = 0.5\ntolerance = 1e-12\n{key}")
}

pub fn electric() -> String {
    let (l, r) = (
        "temperature = \"fixed\"\ntemperature_value = 300.0\nelectric = \"potential\"\nelectric_potential = 2.0",
        "temperature = \"fixed\"\ntemperature_value = 300.0\nelectric = \"potential\"\nelectric_potential = 0.0",
    );
    closed_box("nu = 0.01\ncp = 1.0\nconductivity = 1.0", [l, r, "", ""], &format!("{}frozen_flow = true\n", simple()),
        "[energy]\nenabled = true\nrelax = 0.9\n[initial]\ntemperature = 300.0\n[electric]\nenabled = true\nconductivity = 100.0\n")
}

/// Each case whose restart file lacks the state of another equation.
pub fn lacking() -> Vec<(&'static str, String)> {
    let (m, t) = rcfd_reactor::toy::isomer_texts(5.0, 0.0, 0.0, false);
    let scalar = "[scalars.c]\ndiffusivity = 0.1\ninitial = 0.5\n";
    vec![
        ("scalar", channel(V_IN, P_OUT, NU, &simplec(), &format!("{scalar}[scalars.c.boundaries.inlet]\ntype = \"fixed\"\nvalue = 1.0\n[scalars.c.boundaries.walls]\ntype = \"fixed\"\nvalue = 0.0\n"))),
        ("scalar, sink", closed_scalar(2.0)),
        ("chemistry", chemistry(&m, &t, 0.0, 0.1, "")),
        ("p1 radiation", radiation("p1")),
        ("two-way particles", plug()),
        ("electric potential", electric()),
    ]
}

/// A closed cavity whose scalar has no fixed value: a source everywhere and a linear sink `k` in one half.
pub fn closed_scalar(k: f64) -> String {
    let zones = format!("[scalars.c]\ndiffusivity = 0.1\ninitial = 0.5\n[zone_sources.all]\ntarget = \"c\"\nvalue = 1.0\n[zone_sources.half]\ntarget = \"c\"\nzone = \"box\"\nbox_min = [-1.0, -1.0, -1.0]\nbox_max = [0.5, 2.0, 2.0]\nlinear_coefficient = {k:?}\n");
    cavity(&simplec(), &zones)
}

/// A closed cavity with a species that only the chemistry can hold.
pub fn closed_chemistry() -> String {
    let (m, t) = rcfd_reactor::toy::isomer_texts(5.0, 0.0, 0.0, false);
    cavity(&simplec(), &format!("[species.A]\ndiffusivity = 0.1\ninitial = 1.0\n[species.B]\nremainder = true\ninitial = 0.0\n[chemistry]\nmechanism_text = '''\n{m}'''\nthermo_text = '''\n{t}'''\nmodel = \"finite_rate\"\ndensity = 1.0\ntemperature = 1000.0\n"))
}

/// A closed cavity whose scalar only the user function in `file` can hold.
pub fn closed_udf(file: &str) -> String {
    let extra =
        format!("[scalars.c]\ndiffusivity = 0.1\ninitial = 0.5\nsource_udf = \"s\"\n[udf.s]\nfile = \"{file}\"\n");
    cavity(&simplec(), &extra)
}

/// A small turning sector, the case of the file `f1317/old_rotating.rcfd`.
pub fn small_rotating() -> String {
    rotating(&simplec(), "")
        .replace(
            "nx = 24\nny = 6\nnx_right = 20\nny_right = 6",
            "nx = 12\nny = 2\nnx_right = 10\nny_right = 2",
        )
        .replace("nz = 3\nnz_right = 3", "nz = 1\nnz_right = 1")
}
