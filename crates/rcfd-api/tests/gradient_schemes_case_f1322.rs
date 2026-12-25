//! F-1322 (ADR 1394): what `[mesh.sliding] sector_as_annulus = true` does with the convection schemes in a case file. W1: the warning
//! `SV304` fires for the limited schemes where the pitch does not take the axes to the axes, for no other scheme, and the value its
//! text names silences it. K1: `upwind`, `central` and `blended` keep the bits of ADR 1357's two settings. V: the library options that
//! keep a gradient are refused. The comparison with the full annulus is in `gradient_schemes_sector_f1322.rs`. Limits as registered
//! in ADR 1394 before this file existed. Every case text is a `format!` template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::rules::{check_case, RuleDiagnostic};
use rcfd_api::schema::CONVECTION_SCHEMES;
use rcfd_api::sim::Simulation;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// A sector of the generator with this pitch in degrees, or a named pair with this pitch and axis.
#[derive(Clone, Copy, Debug)]
enum Pair {
    Generated(f64),
    Named(f64, [f64; 3]),
}

fn mesh(pair: Pair) -> String {
    match pair {
        Pair::Generated(deg) => {
            let [nx, right] = [144.0, 120.0].map(|n| (n * deg / 360.0) as usize);
            format!("generator = \"annulus_3d_sector_cylindrical_interface\"\nsector_angle = {deg:?}\nnx = {nx}\nnx_right = {right}\nny = 8\nny_right = 8\nnz = 1\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n[mesh.sliding]\n")
        }
        Pair::Named(deg, axis) => {
            let place = format!("origin = [0.0, 0.0, 0.0]\naxis = {axis:?}\n");
            format!("source = \"file\"\nfile = \"fs.rcfdmesh\"\n[mesh.interfaces.stage]\nrotor_zone = \"rotor\"\nrotor_patch = \"rotor_side\"\nstator_patch = \"stator_side\"\n{place}[mesh.periodic_pairs.seam]\na = \"theta_min\"\nb = \"theta_max\"\ntype = \"rotational\"\n{place}angle = {deg:?}\n[mesh.sliding]\ninterface = \"stage\"\n")
        }
    }
}

fn text(pair: Pair, key: bool, solver: &str, turbulence: Option<&str>) -> String {
    let model = turbulence.map_or(String::new(), |t| {
        format!("[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 5.0\nwall_omega = \"automatic\"\n{t}[turbulence.periodic_seam]\ndiffusivity = \"pair\"\n")
    });
    format!(
        "[mesh]\n{}angular_velocity = 1.0\nsector_as_annulus = {key}\n[physics]\nnu = 0.01\n[initial]\nvelocity_expression_x = \"-0.5 [1/s] * y\"\nvelocity_expression_y = \"0.5 [1/s] * x\"\n{model}[boundaries.inner]\nvelocity = \"fixed\"\n[boundaries.outer]\nvelocity = \"fixed\"\n[boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n[solver]\nalgorithm = \"pimple\"\nn_outer = 2\nnon_orthogonal_correctors = 2\ncomponent_diagonal = \"corrected\"\nperiodic_partner = \"implicit\"\ndt = 0.005\nend_time = 10.0\n{solver}",
        mesh(pair)
    )
}

fn sv304(case: &Case) -> Vec<RuleDiagnostic> {
    check_case(case, None).into_iter().filter(|d| d.id == "SV304").collect()
}

/// `SV304` at `due` alone with the key, nowhere without it, and nowhere after the change that its text names.
fn holds(pair: Pair, solver: &str, turbulence: Option<&str>, due: Option<&str>) -> bool {
    let parse = |key: bool| {
        let t = text(pair, key, solver, turbulence);
        Case::parse_toml(&t).unwrap_or_else(|d| panic!("{d:#?}\n{t}"))
    };
    let mut case = parse(true);
    let found = sv304(&case);
    let paths: Vec<&str> = found.iter().map(|d| d.path.as_str()).collect();
    let mut ok = paths == due.into_iter().collect::<Vec<_>>() && sv304(&parse(false)).is_empty();
    for d in &found {
        let value = d.message.split_once(&format!("set {} = ", d.path)).map(|x| x.1);
        let value = value.and_then(|v| v.split([' ', ',', ';']).next()).unwrap_or("none");
        ok &= serde_json::from_str(value).is_ok_and(|v| case.set(&d.path, v).is_ok()) && sv304(&case).is_empty();
    }
    println!(
        "W1: {pair:?}, {}, {turbulence:?}: {paths:?} -> {}",
        solver.trim(),
        if ok { "met" } else { "MISSED" }
    );
    ok
}

#[test]
fn w1_the_warning_only_where_the_annulus_is_not_periodic() {
    let z = [0.0, 0.0, 1.0];
    let pairs = [
        (Pair::Generated(60.0), false),
        (Pair::Generated(120.0), false),
        (Pair::Generated(90.0), true),
        (Pair::Named(60.0, z), false),
        (Pair::Named(90.0, z), true),
        (Pair::Named(180.0, [0.0, 1.0, 0.0]), true),
        (Pair::Named(90.0, [0.0, 0.6, 0.8]), false),
    ];
    let mut ok = true;
    for (pair, axes) in pairs {
        for c in CONVECTION_SCHEMES {
            let line = format!("convection = \"{c}\"\n");
            let linear = ["upwind", "central", "blended", "linear_upwind", "quick"].contains(c);
            let due = (!linear && !axes).then_some("solver.convection");
            ok &= holds(pair, &line, None, due);
            // k and omega are scalars: every scheme, at every pitch
            ok &= holds(pair, "", Some(&line), None);
            let gradient = !["upwind", "central", "blended"].contains(c);
            let options = "gradient_face_correction = true\n[solver.gradient_equations]\nturbulence = true\n";
            let due = gradient.then_some("solver.gradient_equations.turbulence");
            ok &= holds(pair, options, Some(&line), due);
        }
        // the default scheme, also with its limiter
        ok &= holds(pair, "", None, None);
        let due = (!axes).then_some("solver.linear_upwind_limiter");
        ok &= holds(pair, "linear_upwind_limiter = \"barth_jespersen\"\n", None, due);
    }
    assert!(ok);
}

fn bits(s: &Simulation) -> Vec<u64> {
    let f = s.pimple_solver().unwrap();
    let mut out: Vec<u64> =
        f.u.values
            .iter()
            .flatten()
            .chain(&f.p.values)
            .chain(&f.phi)
            .map(|x| x.to_bits())
            .collect();
    for q in ["k", "omega", "nut"] {
        out.extend(s.field(q).into_iter().flatten().map(|x| x.to_bits()));
    }
    out
}

/// The run after six steps; `old` takes this item's two settings back.
fn run(solver: &str, turbulence: Option<&str>, old: bool) -> Vec<u64> {
    let case = Case::parse_toml(&text(Pair::Generated(60.0), true, solver, turbulence)).unwrap();
    let mut s = Simulation::new(&case).unwrap();
    assert!(s.pimple_solver().unwrap().settings.coupled_convection, "K1: the key");
    if old {
        s.pimple_solver_mut().unwrap().settings.coupled_convection = false;
        if let Some(m) = s.turbulence_model_mut() {
            m.set_option("periodic_scheme", "central").unwrap();
        }
    }
    for _ in 0..6 {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
    }
    bits(&s)
}

#[test]
fn k1_the_schemes_without_a_gradient_keep_their_bits() {
    let mut ok = true;
    for c in ["upwind", "central", "blended", "linear_upwind"] {
        let line = format!("convection = \"{c}\"\n");
        for sst in [None, Some(line.as_str())] {
            let same = run(&line, sst, false) == run(&line, sst, true);
            // the default scheme is the control
            let met = same == (c != "linear_upwind");
            println!(
                "K1 {c}, SST {}: equal bits {same} -> {}",
                sst.is_some(),
                if met { "met" } else { "MISSED" }
            );
            ok &= met;
        }
    }
    assert!(ok);
}

#[test]
fn v_a_kept_gradient_is_refused() {
    for limiter in [false, true] {
        let case = Case::parse_toml(&text(Pair::Generated(60.0), true, "", None)).unwrap();
        let mut s = Simulation::new(&case).unwrap();
        let st = &mut s.pimple_solver_mut().unwrap().settings;
        st.outer_frozen_limiter = limiter;
        st.outer_frozen_convection_gradient = !limiter;
        let e = catch_unwind(AssertUnwindSafe(|| s.step())).expect_err("V: not refused");
        let said = e
            .downcast_ref::<&str>()
            .map(|x| x.to_string())
            .or(e.downcast_ref::<String>().cloned());
        println!("V: {said:?}");
        assert!(
            said.is_some_and(|x| x.starts_with("coupled_convection: not supported with")),
            "V"
        );
    }
}
