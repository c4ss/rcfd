//! F-1283 (ADR 1342): `mesh.sliding.keep_interface_flux = true` together with `solver.periodic_partner = "implicit"` in the
//! case file of a sliding sector, Euler and BDF2, laminar and with k-omega SST: K (the bits of the library run, and the file
//! without each key) and R (a rotor at 0 rad/s is the run without the table, and the controls). Limits as registered in ADR
//! 1342 before this file existed. The case is the sector of `sliding_keep_flux_case_f1257.rs`; the comparison with the full
//! annulus and the sector held at an angle are in `sector_keep_flux_partner_f1283.rs` of rcfd-turb.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3;
use rcfd_fv::ddt::TimeScheme;

const CASE: &str = r#"[mesh]
generator = "annulus_3d_sector_cylindrical_interface"
nx = 24
nx_right = 20
sector_angle = 60.0
ny = 8
nz = 1
ny_right = 8
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1
@TABLE@
[physics]
nu = 1e-3

[initial]
velocity_expression_x = "@UX@"
velocity_expression_y = "@UY@"

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"
@SST@
[solver]
algorithm = "pimple"
n_outer = 2
@SOLVER@convection = "central"
non_orthogonal_correctors = 6
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.005
end_time = 1000.0
"#;

const SST: &str =
    "\n[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 5.0\nwall_omega = \"automatic\"\n";
const AT_REST: &str = "angular_velocity = 0.0\n";
const TURNING: &str = "angular_velocity = 1.0\n";
/// Three steps turning at 2 rad/s, four at rest, then turning again (ADR 1327).
const STOPS: &str = "motion = \"rotor\"\n\n[motions.rotor]\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\nkind = \"prescribed\"\nangle_expression = \"2 * min(t / 1 [s], 0.015) + 2 * max(0, t / 1 [s] - 0.035)\"\n";

/// The keys of a run.
#[derive(Clone, Copy)]
struct Keys {
    bdf2: bool,
    keep: bool,
    partner: bool,
}

/// The sector with the start of ADR 0646's FS (six waves around) and `[mesh.sliding]` with the keys `turn`; without the table
/// when `turn` is empty.
fn text(turn: &str, sst: bool, keys: Keys) -> String {
    let e = |s: &str| {
        s.replace('R', "sqrt((x / 1 [m])^2 + (y / 1 [m])^2)")
            .replace('T', "atan2(y / 1 [m], x / 1 [m])")
    };
    let ux = e("0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * cos(T) + 2 * R * (5 - 2 * R^2) * sin(6 * T) * sin(T))");
    let uy = e("0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * sin(T) - 2 * R * (5 - 2 * R^2) * sin(6 * T) * cos(T))");
    let table = if turn.is_empty() {
        assert!(!keys.keep, "the key needs the table");
        String::new()
    } else {
        let keep = if keys.keep { "keep_interface_flux = true\n" } else { "" };
        format!("\n[mesh.sliding]\nrotor_walls = \"rotating\"\n{keep}{turn}")
    };
    let scheme = if keys.bdf2 { "bdf2" } else { "euler" };
    let partner = if keys.partner {
        "periodic_partner = \"implicit\"\n"
    } else {
        ""
    };
    CASE.replace("@TABLE@", &table)
        .replace("@UX@", &ux)
        .replace("@UY@", &uy)
        .replace("@SST@", if sst { SST } else { "" })
        .replace("@SOLVER@", &format!("time_scheme = \"{scheme}\"\n{partner}"))
}

fn simulation(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

fn step(s: &mut Simulation) {
    s.step();
    assert!(s.failure().is_none(), "{:?}", s.failure());
}

// ---------------------------------------------------------------- K: the bits

/// The flow and the turbulence state after each of 12 steps.
fn followed(mut s: Simulation) -> Vec<f64> {
    let mut v = Vec::new();
    for _ in 0..12 {
        step(&mut s);
        let f = s.pimple_solver().unwrap();
        v.extend(f.u.values.iter().flatten());
        v.extend(f.p.values.iter().chain(&f.phi));
        v.extend(f.geom.mesh.points().iter().flatten());
        for q in ["k", "omega", "nut"] {
            v.extend(s.field(q).unwrap_or_default());
        }
    }
    v
}

/// How many values differ in their bits; a run of other length differs everywhere.
fn differing(a: &[f64], b: &[f64]) -> usize {
    if a.len() == b.len() {
        a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits()).count()
    } else {
        a.len().max(b.len())
    }
}

#[test]
fn k_both_keys_are_the_library_run() {
    let mut ok = true;
    for sst in [false, true] {
        for (name, turn, bdf2, rests) in [
            ("at rest", AT_REST, false, true),
            ("at rest", AT_REST, true, true),
            ("turning", TURNING, false, false),
            ("turning", TURNING, true, false),
            // BDF2 is refused with an angle expression (ADR 1308 D2)
            ("stops and starts", STOPS, false, true),
        ] {
            let run = |keep, partner| followed(simulation(&text(turn, sst, Keys { bdf2, keep, partner })));
            let by_keys = run(true, true);
            let mut library = simulation(&text(
                turn,
                sst,
                Keys {
                    bdf2: false,
                    keep: false,
                    partner: false,
                },
            ));
            if bdf2 {
                library.set_sliding_time_scheme(TimeScheme::Bdf2).unwrap();
            }
            library.set_sliding_keep_interface_flux(true).unwrap();
            library
                .pimple_solver_mut()
                .unwrap()
                .settings
                .rotational_periodic_implicit = true;
            if let Some(m) = library.turbulence_model_mut() {
                m.set_option("periodic_partner", "new_level").unwrap();
            }
            let same = differing(&by_keys, &followed(library));
            let remapped = differing(&by_keys, &run(false, true));
            let lagged = differing(&by_keys, &run(true, false));
            let hit = same == 0 && (remapped > 0) == rests && lagged > 0;
            println!(
                "K {name}, SST {sst}, BDF2 {bdf2}: of {} values differ K1 {same} (0), K2 without keep_interface_flux {remapped} ({}), K3 without periodic_partner {lagged} (> 0) -> {}",
                by_keys.len(),
                if rests { "> 0" } else { "0" },
                if hit { "met" } else { "MISSED" }
            );
            ok &= hit;
        }
    }
    assert!(ok);
}

// ---------------------------------------------------------------- R: a rotor at rest

/// NaN counts as infinite.
fn worst(m: &mut f64, x: f64) {
    *m = if x.is_nan() { f64::INFINITY } else { m.max(x) };
}

/// The velocity and the scalars after 10 steps, k and omega solved to `1e-14` (ADR 1273 D9).
fn ten(text: &str) -> (Vec<[f64; 3]>, Vec<Vec<f64>>) {
    let mut s = simulation(text);
    if let Some(m) = s.turbulence_model_mut() {
        m.set_option("linear_tolerance", "1e-14").unwrap();
    }
    (0..10).for_each(|_| step(&mut s));
    let q = ["p", "k", "omega", "nut"].iter().filter_map(|q| s.field(q).ok());
    (s.velocity().values.clone(), q.collect())
}

/// The largest difference of `a` and `b` over the largest value of `b`: the velocity, then each scalar.
fn apart(a: &(Vec<[f64; 3]>, Vec<Vec<f64>>), b: &(Vec<[f64; 3]>, Vec<Vec<f64>>)) -> Vec<f64> {
    assert_eq!((a.0.len(), a.1.len()), (b.0.len(), b.1.len()));
    let (mut d, mut top) = (0.0, 0.0);
    for (x, y) in a.0.iter().zip(&b.0) {
        worst(&mut d, vec3::norm(vec3::sub(*x, *y)));
        worst(&mut top, vec3::norm(*y));
    }
    let mut out = vec![d / top];
    for (a, b) in a.1.iter().zip(&b.1) {
        let (mut d, mut top) = (0.0, 0.0);
        for (x, y) in a.iter().zip(b) {
            worst(&mut d, (x - y).abs());
            worst(&mut top, y.abs());
        }
        out.push(d / top);
    }
    out
}

#[test]
fn r_a_rotor_at_rest_is_the_run_without_the_table() {
    let mut ok = true;
    for bdf2 in [false, true] {
        for sst in [false, true] {
            let run = |turn, keep, partner| ten(&text(turn, sst, Keys { bdf2, keep, partner }));
            let frozen = run("", false, true);
            let both = apart(&run(AT_REST, true, true), &frozen);
            let remapped = apart(&run(AT_REST, false, true), &frozen)[0];
            let lagged = apart(&run(AT_REST, true, false), &frozen)[0];
            let fields = if sst { 5 } else { 2 };
            let hit = both.len() == fields && both.iter().all(|e| *e <= 1e-12) && remapped >= 1e-6 && lagged >= 1e-6;
            let both: Vec<String> = both.iter().map(|e| format!("{e:.3e}")).collect();
            println!(
                "R BDF2 {bdf2}, SST {sst}: R1 u, p, k, omega, nu_t {both:?} (1e-12 each); velocity R2 without keep_interface_flux {remapped:.2e}, R3 without periodic_partner {lagged:.2e} (at least 1e-6 each) -> {}",
                if hit { "met" } else { "MISSED" }
            );
            ok &= hit;
        }
    }
    assert!(ok);
}
