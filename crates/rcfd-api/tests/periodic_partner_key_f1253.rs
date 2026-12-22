//! ADR 1318 (F-1253, and F-1263 of ADR 1302): `solver.periodic_partner = "implicit"` hands the implicit periodic partner of ADR
//! 0664 (momentum) and of ADR 1302 (k and omega of SST) to the run, and `SV303` names the key where a solved motion with an
//! implicit coupling turns a sector pair without it. Checks K, D, U, W, R and H; the limits were registered before this file
//! existed. The laminar rotor is that of `approved_keys_f1306.rs`, the SST one that of `solved_rotation_implicit_sst_f1067.rs`,
//! the decay that of `solved_rotation_implicit_sector_f1067.rs`, the free stream that of `sst_true_seams_f1252.rs`.

use rcfd_api::case::Case;
use rcfd_api::rules::{check_case, RuleDiagnostic, Severity};
use rcfd_api::sim::Simulation;
use rcfd_api::validate_case::{validate, Input};
use rcfd_fv::ZeroGradient;
use serde_json::{json, Value};
use std::f64::consts::PI;
use std::path::Path;

const KEY: &str = "solver.periodic_partner";
const IMPLICIT: &str = "periodic_partner = \"implicit\"";

/// The pairs of every case; `@NY@` radial cells in the rotor block.
const BLOCKS: &str =
    "ny = @NY@\nnz = 1\nny_right = 8\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1";

const REST: &str = r#"
[mesh.sliding]
@SLIDING@
[physics]
nu = @NU@
[initial]
@INITIAL@
@TURBULENCE@
[boundaries.inner]
@INNER@
[boundaries.outer]
@OUTER@
[boundaries.zmin]
@PLANES@
[boundaries.zmax]
@PLANES@
[solver]
@KEY@
@ALG@
convection = "central"
non_orthogonal_correctors = 6
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = @DT@
end_time = 1000.0
@TABLES@"#;

fn mesh(sector: bool, ny: usize) -> String {
    let head = if sector {
        "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nnx_right = 20\nsector_angle = 60.0"
    } else {
        "generator = \"annulus_3d_cylindrical_interface\"\nnx = 144\nnx_right = 120"
    };
    format!("[mesh]\n{head}\n{}\n", BLOCKS.replace("@NY@", &ny.to_string()))
}

fn walls(text: &str) -> String {
    text.replace("@INNER@", "velocity = \"fixed\"")
        .replace("@OUTER@", "velocity = \"fixed\"")
        .replace("@PLANES@", "velocity = \"symmetry\"")
        .replace("@DT@", "0.005")
}

/// The solved rotor from speed 1, with the lines `coupling` after it.
fn motion(inertia: f64, coupling: &str) -> String {
    format!("[motions.rotor]\nkind = \"solved\"\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\ninertia = {inertia:?}\n[motions.rotor.initial]\nangular_velocity = 1.0\n{coupling}")
}

/// `c = 4 pi mu L R1^2 R2^2 / (R2^2 - R1^2)` (ADR 0941 D10), the torque floor of ADR 1274.
const C: f64 = 4.0 * PI * 0.1 * 4.0 / 3.0;

/// The implicit coupling of L.
fn least_squares() -> String {
    format!("[motions.rotor.coupling]\nscheme = \"implicit\"\nrelaxation = \"least_squares\"\ntorque_scale = {C:?}\n")
}

/// L of the ADR: the light rotor in a laminar Couette flow.
fn laminar(sector: bool, inertia: f64, coupling: &str, key: &str) -> String {
    let (a, b) = (-1.0 / 3.0, 4.0 / 3.0);
    let couette = format!(
        "velocity_expression_x = \"-({a:?} [1/s] + {b:?} [m^2/s] / (x^2 + y^2)) * y\"\nvelocity_expression_y = \"({a:?} [1/s] + {b:?} [m^2/s] / (x^2 + y^2)) * x\""
    );
    let text = REST
        .replace("@SLIDING@", "motion = \"rotor\"\nrotor_walls = \"rotating\"")
        .replace("@NU@", "1.0")
        .replace("@INITIAL@", &couette)
        .replace("@TURBULENCE@", "")
        .replace("@KEY@", key)
        .replace("@ALG@", "algorithm = \"piso\"\ncomponent_diagonal = \"corrected\"")
        .replace("@TABLES@", &motion(inertia, coupling));
    walls(&(mesh(sector, 16) + &text))
}

/// The implicit coupling of T.
const AITKEN: &str = "[motions.rotor.coupling]\nscheme = \"implicit\"\ntolerance = 1e-10\ntorque_scale = 1e-3\n";
const STRAIN: &str = "velocity_expression_x = \"0.5 [1/s] * x\"\nvelocity_expression_y = \"-0.5 [1/s] * y\"";

/// ADR 0646's FS field: the stream function `(1/12) (r^2 - 1)(4 - r^2) sin 6 theta`.
fn fs_field() -> String {
    let sub = |e: &str| {
        e.replace('R', "sqrt((x / 1 [m])^2 + (y / 1 [m])^2)")
            .replace('T', "atan2(y / 1 [m], x / 1 [m])")
    };
    let ux = "0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * cos(T) + 2 * R * (5 - 2 * R^2) * sin(6 * T) * sin(T))";
    let uy = "0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * sin(T) - 2 * R * (5 - 2 * R^2) * sin(6 * T) * cos(T))";
    format!(
        "velocity_expression_x = \"{}\"\nvelocity_expression_y = \"{}\"",
        sub(ux),
        sub(uy)
    )
}

const PIMPLE: &str = "algorithm = \"pimple\"\nn_outer = 2";

/// T of the ADR: the rotor with k-omega SST and 2 outer iterations.
fn sst(sector: bool, coupling: &str, key: &str) -> String {
    let text = REST
        .replace("@SLIDING@", "motion = \"rotor\"")
        .replace("@NU@", "1e-3")
        .replace("@INITIAL@", &if sector { fs_field() } else { STRAIN.to_string() })
        .replace(
            "@TURBULENCE@",
            "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 5.0\nwall_omega = \"automatic\"",
        )
        .replace("@KEY@", key)
        .replace("@ALG@", PIMPLE)
        .replace("@TABLES@", &motion(1e-3, coupling));
    walls(&(mesh(sector, 8) + &text))
}

/// US of the ADR: a decaying free stream along the axis on the turning sector.
fn stream(key: &str) -> String {
    let u = "[0.0, 0.0, 1.0]";
    let fixed = |role: &str| format!("velocity = \"fixed\"\nvelocity_value = {u}\nturbulence = \"{role}\"");
    let text = REST
        .replace("@SLIDING@", "angular_velocity = 20.0")
        .replace("@NU@", "1e-3")
        .replace("@INITIAL@", &format!("velocity = {u}"))
        .replace(
            "@TURBULENCE@",
            "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 1.0\nomega_initial = 2.0",
        )
        .replace("@INNER@", &fixed("wall"))
        .replace("@OUTER@", &fixed("zero_gradient"))
        .replace("@PLANES@", &fixed("zero_gradient"))
        .replace("@KEY@", key)
        .replace("@ALG@", PIMPLE)
        .replace("@DT@", "0.0021")
        .replace("@TABLES@", "");
    mesh(true, 8) + &text
}

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

fn simulation(text: &str) -> Simulation {
    Simulation::new(&case(text)).unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

/// The two library settings of the implicit partner, `[momentum, k and omega]`, on a run without the key.
fn library(text: &str, on: [bool; 2]) -> Simulation {
    let mut s = simulation(text);
    s.pimple_solver_mut().unwrap().settings.rotational_periodic_implicit = on[0];
    if on[1] {
        let m = s.turbulence_model_mut().unwrap();
        m.set_option("periodic_partner", "new_level").unwrap();
    }
    s
}

/// The flow, the turbulence state of an SST run and the history of the motion over 10 steps.
fn followed(mut s: Simulation) -> Vec<f64> {
    let mut v = Vec::new();
    for n in 1..=10 {
        s.step();
        assert!(s.failure().is_none(), "step {n}: {:?}", s.failure());
        let f = s.pimple_solver().unwrap();
        v.extend(f.u.values.iter().flatten());
        v.extend(f.p.values.iter().chain(&f.phi));
        v.extend(f.geom.mesh.points().iter().flatten());
        for q in ["k", "omega", "nut"] {
            v.extend(s.field(q).unwrap_or_default());
        }
    }
    let h = &s.motion_histories()[0];
    for c in [
        &h.time,
        &h.angle,
        &h.speed,
        &h.acceleration,
        &h.fluid_torque,
        &h.coupling_residual,
    ] {
        v.extend(c);
    }
    assert!(h.coupling_iterations.iter().any(|&i| i > 1), "no sub-iteration");
    v.extend(h.coupling_iterations.iter().map(|&i| f64::from(i)));
    v
}

fn differing(what: &str, a: &[f64], b: &[f64]) -> usize {
    assert_eq!(a.len(), b.len(), "{what}");
    let bad = a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits()).count();
    println!("{what}: {bad} of {} values differ", a.len());
    bad
}

#[test]
fn k_laminar_the_key_equals_the_library_setting() {
    for sector in [false, true] {
        let text = |key: &str| laminar(sector, 0.01, &least_squares(), key);
        let by_key = followed(simulation(&text(IMPLICIT)));
        let by_library = followed(library(&text(""), [true, false]));
        let without = followed(simulation(&text("")));
        let what = |id: &str| format!("{id} laminar, sector {sector}");
        assert_eq!(differing(&what("K1 (0)"), &by_key, &by_library), 0, "K1");
        if sector {
            assert!(differing(&what("K4 no key (> 0)"), &by_key, &without) > 0, "K4");
        } else {
            assert_eq!(differing(&what("K3 no key (0)"), &by_key, &without), 0, "K3");
        }
    }
}

#[test]
fn k_sst_the_key_equals_the_library_settings() {
    for sector in [false, true] {
        let text = |key: &str| sst(sector, AITKEN, key);
        let by_key = followed(simulation(&text(IMPLICIT)));
        let what = |id: &str| format!("{id} SST, sector {sector}");
        let by_library = followed(library(&text(""), [true, true]));
        assert_eq!(differing(&what("K2 (0)"), &by_key, &by_library), 0, "K2");
        let without = followed(library(&text(""), [false, false]));
        if !sector {
            assert_eq!(differing(&what("K3 no key (0)"), &by_key, &without), 0, "K3");
            continue;
        }
        assert!(differing(&what("K4 no key (> 0)"), &by_key, &without) > 0, "K4");
        for (id, on) in [
            ("K4 momentum alone (> 0)", [true, false]),
            ("K4 k and omega alone (> 0)", [false, true]),
        ] {
            let half = followed(library(&text(""), on));
            assert!(differing(&what(id), &by_key, &half) > 0, "{id}");
        }
    }
}

/// The largest deviation of a light rotor's speed from its slowest mode with the fluid, of rate `lambda`, over 0.5027 time
/// constants from step 60 (DL of ADR 1283), from the case file alone.
fn decay(sector: bool, inertia: f64, lambda: f64, key: &str) -> f64 {
    let dt = 0.005;
    let window = (0.5027 / lambda / dt).round() as usize;
    let mut s = simulation(&laminar(sector, inertia, &least_squares(), key));
    let (mut from, mut worst) = (0.0, 0f64);
    for n in 1..=60 + window {
        s.step();
        assert!(s.failure().is_none(), "step {n}: {:?}", s.failure());
        let speed = *s.motion_histories()[0].speed.last().unwrap();
        if n == 60 {
            from = speed;
        } else if n > 60 {
            let d = (speed / from / (-lambda * (n - 60) as f64 * dt).exp() - 1.0).abs();
            worst = if d.is_nan() { f64::INFINITY } else { worst.max(d) };
        }
    }
    println!("sector {sector}, key '{key}', I = {inertia}: {worst:.4e} over {window} steps (limit 2.15e-2)");
    worst
}

const LIMIT: f64 = 2.15e-2;

#[test]
fn d_a_light_rotor_on_a_sector_decays_from_the_case_file() {
    for (inertia, lambda) in [(0.01, 5.078_494_1), (0.02, 4.989_179_4)] {
        assert!(decay(true, inertia, lambda, IMPLICIT) <= LIMIT, "D1 I = {inertia}");
    }
    assert!(decay(true, 0.01, 5.078_494_1, "") > LIMIT, "D2");
    assert!(decay(false, 0.01, 5.078_494_1, "") <= LIMIT, "D3");
}

/// The largest departure of k and omega from their means over the means, 30 steps.
fn spread(key: &str) -> f64 {
    let mut s = simulation(&stream(key));
    let g = s.geom.clone();
    let m = s.turbulence_model_mut().unwrap();
    m.set_option("linear_tolerance", "1e-14").unwrap();
    for q in ["k", "omega"] {
        let f = m.scalar_mut(q).unwrap();
        f.set_bc(&g, "inner", Box::new(ZeroGradient)).unwrap();
    }
    let mut worst = 0f64;
    for _ in 0..30 {
        s.step();
        assert!(s.failure().is_none(), "{:?}", s.failure());
        for q in ["k", "omega"] {
            let v = s.field(q).unwrap();
            let mean = v.iter().sum::<f64>() / v.len() as f64;
            for x in v {
                let d = (x - mean).abs() / mean;
                worst = if d.is_nan() { f64::INFINITY } else { worst.max(d) };
            }
        }
    }
    println!("U key '{key}': {worst:.3e}");
    worst
}

#[test]
fn u_a_free_stream_stays_uniform_with_the_key() {
    assert!(spread(IMPLICIT) <= 1e-10, "U1");
    assert!(spread("") >= 1e-5, "U2");
}

fn sv303(text: &str) -> Vec<RuleDiagnostic> {
    let mut d = check_case(&case(text), None);
    d.retain(|x| x.id == "SV303");
    d
}

#[test]
fn w1_the_warning_and_only_where_it_is_due() {
    let (mut fired, mut cases) = (0, 0);
    for sector in [false, true] {
        for turbulent in [false, true] {
            for scheme in ["", "explicit", "implicit"] {
                for key in ["", "periodic_partner = \"lagged\"", IMPLICIT] {
                    let coupling = if scheme.is_empty() {
                        String::new()
                    } else {
                        format!("[motions.rotor.coupling]\nscheme = \"{scheme}\"\n")
                    };
                    let text = if turbulent {
                        sst(sector, &coupling, key)
                    } else {
                        laminar(sector, 0.01, &coupling, key)
                    };
                    let what = format!("sector {sector}, SST {turbulent}, coupling '{scheme}', key '{key}'");
                    let due = sector && scheme == "implicit" && key != IMPLICIT;
                    let d = sv303(&text);
                    assert_eq!(d.len(), usize::from(due), "W1 {what}: {d:?}");
                    if let Some(d) = d.first() {
                        assert_eq!((d.severity, d.path.as_str()), (Severity::Warning, KEY), "W1 {what}");
                        assert!(
                            d.message.contains(KEY) && d.message.contains("'rotor'"),
                            "W1 {what}: {}",
                            d.message
                        );
                        println!("W1 {what}: {}", d.message);
                    }
                    fired += d.len();
                    cases += 1;
                }
            }
        }
    }
    assert_eq!((cases, fired), (36, 4), "W1");
}

/// The laminar case on a named pair of a mesh file with a rotational pair in each block.
fn named(key: &str) -> String {
    let text = laminar(true, 0.01, &least_squares(), key);
    let rest = &text[text.find("[mesh.sliding]").unwrap()..];
    let pair = |n: &str| {
        format!("[mesh.periodic_pairs.{n}]\na = \"{n}_min\"\nb = \"{n}_max\"\ntype = \"rotational\"\norigin = [0.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\nangle = 60.0\n")
    };
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"f.rcfdmesh\"\n{}\n[mesh.interfaces.stage]\nrotor_zone = \"rotor\"\nrotor_patch = \"rotor_side\"\nstator_patch = \"stator_side\"\norigin = [0.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\n{}{}",
        rest.replace("motion = \"rotor\"", "motion = \"rotor\"\ninterface = \"stage\""),
        pair("a"),
        pair("b")
    )
}

#[test]
fn w2_a_prescribed_motion_and_a_named_sector_pair() {
    let solved = "kind = \"solved\"";
    let prescribed = laminar(true, 0.01, "", "")
        .replace(solved, "kind = \"prescribed\"\nangular_velocity = 1.0")
        .replace("inertia = 0.01\n[motions.rotor.initial]\nangular_velocity = 1.0\n", "");
    let found = [prescribed, named(""), named(IMPLICIT)].map(|t| sv303(&t).len());
    println!("W2 prescribed, named, named with the key: {found:?} (0, 1, 0)");
    assert_eq!(found, [0, 1, 0], "W2");
}

fn validated(text: &str) -> Vec<Value> {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    validate(&Input {
        text,
        is_json: false,
        solid: false,
        base_dir: here,
        root: here,
        confine: &|_: &str, _: &str| -> Result<(), String> { Ok(()) },
    })
    .diagnostics
}

/// `code path` of the errors.
fn errors(d: &[Value]) -> Vec<String> {
    let bad = d.iter().filter(|x| x["severity"] == "error");
    bad.map(|x| format!("{} {}", x["code"], x["path"])).collect()
}

/// The errors must be those of the case without any coupling: `MG002` of the two empty wrap patches (amendment 1).
#[test]
fn w3_validate_case_gives_the_warning_and_its_fix() {
    let base = errors(&validated(&laminar(true, 0.01, "", "")));
    println!("W3 errors of the case without a coupling: {base:?}");
    assert!(
        base.iter().all(|e| e.contains("MG002") && e.contains("sliding_wrap_")),
        "W3"
    );
    let d = validated(&laminar(true, 0.01, &least_squares(), ""));
    assert_eq!(errors(&d), base, "W3");
    let hit: Vec<&Value> = d.iter().filter(|x| x["code"] == "SV303").collect();
    println!("W3: {hit:#?}");
    assert_eq!(hit.len(), 1, "W3");
    assert_eq!(
        (&hit[0]["severity"], &hit[0]["path"]),
        (&json!("warning"), &json!(KEY)),
        "W3"
    );
    assert_eq!(hit[0]["fix"], json!({"path": KEY, "value": "implicit"}), "W3");
    let d = validated(&laminar(true, 0.01, &least_squares(), IMPLICIT));
    assert_eq!(errors(&d), base, "W3 with the fix");
    assert!(d.iter().all(|x| x["code"] != "SV303"), "W3 with the fix: {d:#?}");
}

/// A cavity-like box with the lines `solver` and the tables `tables`.
fn plain(solver: &str, tables: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = 4\n[physics]\nnu = 0.1\n[boundaries.xmin]\nvelocity = \"fixed\"\n[solver]\n{solver}\ndt = 0.01\nend_time = 1.0\n{tables}"
    )
}

#[test]
fn r_the_refusals_at_the_key() {
    let with = |alg: &str| format!("algorithm = \"{alg}\"\n{IMPLICIT}");
    let piso = |tables: &str| plain(&with("piso"), tables);
    let model = |m: &str| plain(&with("pimple"), &format!("[turbulence]\nmodel = \"{m}\"\n"));
    let value = |v: &str| plain(&format!("algorithm = \"piso\"\nperiodic_partner = {v}"), "");
    // the clean texts carry no diagnostic at the key
    case(&piso(""));
    let rows = [
        ("simple", plain(&with("simple"), "")),
        ("compressible", plain(&with("compressible"), "")),
        ("variable density", piso("[fluid]\ndensity = \"ideal_gas\"\n")),
        ("VOF", piso("[multiphase]\nenabled = true\n")),
        (
            "fractional step",
            plain(&format!("{}\ntime_advance = \"fractional_step\"", with("piso")), ""),
        ),
        ("k-epsilon", model("k_epsilon")),
        ("Spalart-Allmaras", model("spalart_allmaras")),
        ("RSM", model("rsm")),
        ("the value new_level", value("\"new_level\"")),
        ("the value true", value("true")),
    ];
    assert_eq!(rows.len(), 10);
    for (what, text) in &rows {
        let d = Case::parse_toml(text)
            .err()
            .unwrap_or_else(|| panic!("R {what}: not refused"));
        let hit = d.iter().find(|x| x.path == KEY);
        let hit = hit.unwrap_or_else(|| panic!("R {what}: nothing at {KEY}: {d:#?}"));
        println!("R {what}: {hit}");
        let line = text
            .lines()
            .position(|l| l.starts_with("periodic_partner"))
            .map(|l| l + 1);
        assert_eq!(hit.line, line, "R {what}");
    }
}

#[test]
fn h_a_case_without_the_key_keeps_its_hash_and_text() {
    let of = |key: &str| {
        let c = case(&laminar(true, 0.01, &least_squares(), key));
        (c.tree.content_hash(), c.to_toml())
    };
    let (none, lagged, implicit) = (of(""), of("periodic_partner = \"lagged\""), of(IMPLICIT));
    println!("H hashes: {} {} {}", none.0, lagged.0, implicit.0);
    assert_eq!(none, lagged, "H");
    assert!(!none.1.contains("periodic_partner"), "H: the written text");
    assert!(implicit.1.contains(IMPLICIT) && implicit.0 != none.0, "H: with the key");
}
