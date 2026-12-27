//! ADR 1671, F-1588: boundary values over time, from a table or an expression, in the compressible and the variable-density
//! solver, through the case schema. The rows F1 to F9 and their limits are those of the registration.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

const R: f64 = 287.0;
const GAMMA: f64 = 1.4;
const P0: f64 = 1.0e5;
const T0: f64 = 300.0;
/// Time of the fillings [s].
const TAU: f64 = 0.1;
const FIELDS: [&str; 6] = ["p", "rho", "T", "ux", "uy", "uz"];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Solver {
    Compressible,
    VariableDensity,
}
use Solver::{Compressible, VariableDensity};

const BOX: &str = "[mesh]\ngenerator = \"box_3d\"\nnx = 10\nny = 2\nnz = 2\nlx = 0.02\nly = 0.004\nlz = 0.004\n";
const DUCT: &str = "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 4\nlx = 0.2\nly = 0.04\n";

/// A case that starts at rest at `P0`, `T0`: the mesh, the settings of the solver, the keys of `xmin`, those of `xmax` (empty: a
/// wall), and walls elsewhere.
fn case(solver: Solver, mesh: &str, end: f64, steps: usize, xmin: &str, xmax: &str) -> String {
    let mut s = mesh.to_string();
    let wall = match solver {
        Compressible => {
            s += &format!(
                "[solver]\nalgorithm = \"compressible\"\nend_time = {end}\n[compressible]\ngas_constant = {R}\ngamma = {GAMMA}\n\
                 [compressible.initial.left]\ndensity = {:?}\npressure = {P0:?}\n",
                P0 / (R * T0)
            );
            "compressible_bc = \"slip\"\n"
        }
        VariableDensity => {
            s += &format!(
                "[solver]\nalgorithm = \"pimple\"\ntime_scheme = \"euler\"\ndt = {:?}\nend_time = {end}\nalpha_u = 0.9\nalpha_p = 1.0\n\
                 momentum_rel_tol = 1e-10\nmomentum_max_iter = 2000\npressure_rel_tol = 1e-10\npressure_max_iter = 20000\n\
                 [fluid]\ndensity = \"ideal_gas\"\ngas_constant = {R}\ngamma = {GAMMA}\nviscosity = 1e-9\nreference_pressure = {P0:?}\n\
                 inner_iterations = 100\ninner_tolerance = 1e-12\n[energy]\nenabled = true\nrelax = 1.0\n\
                 [initial]\ntemperature = {T0:?}\npressure = {P0:?}\n",
                end / steps as f64
            );
            "velocity = \"symmetry\"\n"
        }
    };
    let sides: &[&str] = if mesh == BOX {
        &["ymin", "ymax", "zmin", "zmax"]
    } else {
        &["ymin", "ymax"]
    };
    let xmax = if xmax.is_empty() { wall } else { xmax };
    s += &format!("[boundaries.xmin]\n{xmin}[boundaries.xmax]\n{xmax}");
    for n in sides {
        s += &format!("[boundaries.{n}]\n{wall}");
    }
    s
}

/// The mouth of a volume at the pressure `key_value` of the solver's kind, at `T0`.
fn mouth(solver: Solver, expression: &str) -> String {
    match solver {
        Compressible => {
            format!("compressible_bc = \"fixed\"\ntemperature_value = {T0:?}\npressure_expression = \"{expression}\"\n")
        }
        VariableDensity => {
            format!(
                "inlet = \"stagnation\"\ntemperature_value = {T0:?}\ntotal_pressure_expression = \"{expression}\"\n"
            )
        }
    }
}

/// `tables.ramp` over `t` with the rows of `(t, p)`.
fn ramp(rows: &[(f64, f64)], extrapolation: &str) -> String {
    let rows: Vec<String> = rows.iter().map(|(t, p)| format!("{t:?}, {p:?}")).collect();
    format!(
        "[tables.ramp]\ninputs = [\"t\"]\nextrapolation = \"{extrapolation}\"\ndata = \"\"\"\nt, p [Pa]\n{}\n\"\"\"\n",
        rows.join("\n")
    )
}

fn start(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn run(text: &str) -> Simulation {
    let mut sim = start(text);
    while !sim.is_done() {
        sim.step();
    }
    sim
}

/// Volume, mass and mean pressure.
fn state(sim: &Simulation) -> [f64; 3] {
    let vol = sim.geom.mesh.cell_volumes();
    let (rho, p) = (sim.field("rho").unwrap(), sim.field("p").unwrap());
    let v: f64 = vol.iter().sum();
    let sum = |f: &[f64]| f.iter().zip(vol).map(|(a, b)| a * b).sum::<f64>();
    [v, sum(&rho), sum(&p) / v]
}

fn bits(sim: &Simulation) -> Vec<Vec<u64>> {
    FIELDS
        .iter()
        .map(|f| sim.field(f).unwrap().iter().map(|x| x.to_bits()).collect())
        .collect()
}

/// F1 and F2: a volume filled through its mouth by a pressure that rises by 20 percent in `TAU`, by a table and by the expression
/// of the same line.
fn filling(solver: Solver) {
    // the table goes on to 2 TAU, so that the rounding of the last time does not meet its edge
    let (p1, end) = (1.4 * P0, 2.0 * TAU);
    let by_table = run(&format!(
        "{}{}",
        case(solver, BOX, TAU, 400, &mouth(solver, "ramp(t)"), ""),
        ramp(&[(0.0, P0), (end, p1)], "error")
    ));
    let line = format!("(1 - t / ({end:?} [s])) * {P0:?} [Pa] + (t / ({end:?} [s])) * {p1:?} [Pa]");
    let by_expression = run(&case(solver, BOX, TAU, 400, &mouth(solver, &line), ""));
    assert!((by_table.time() - TAU).abs() < 1e-9, "{:?}", by_table.stop_reason());

    let [v, mass, p] = state(&by_table);
    let rise = 0.2 * P0;
    let gained = mass - P0 / (R * T0) * v;
    let e_p = ((p - P0) / rise - 1.0).abs();
    let e_m = (gained / (v * rise / (GAMMA * R * T0)) - 1.0).abs();
    println!("F1 {solver:?}: pressure rise {e_p:.3e}, mass gained {e_m:.3e} (limit 5e-3)");
    let equal = bits(&by_table) == bits(&by_expression);
    println!("F2 {solver:?}: table and expression equal bits: {equal}");
    assert!(e_p <= 5e-3, "pressure rise {e_p}");
    assert!(e_m <= 5e-3, "mass gained {e_m}");
    assert!(equal, "table and expression differ");
}

#[test]
fn f1c_f2_filling_by_a_rising_pressure_compressible() {
    filling(Compressible);
}

#[test]
fn f1v_f2_filling_by_a_rising_total_pressure_variable_density() {
    filling(VariableDensity);
}

#[test]
fn f3_periodic_table_repeats() {
    let (low, high) = (P0, 1.01 * P0);
    for solver in [Compressible, VariableDensity] {
        let text = |rows: &[(f64, f64)], extrapolation| {
            format!(
                "{}{}",
                case(solver, BOX, 0.06, 240, &mouth(solver, "ramp(t)"), ""),
                ramp(rows, extrapolation)
            )
        };
        let a = run(&text(&[(0.0, low), (0.01, high), (0.02, low)], "periodic"));
        let rows: Vec<(f64, f64)> = (0..=8)
            .map(|i| (0.01 * i as f64, if i % 2 == 0 { low } else { high }))
            .collect();
        let b = run(&text(&rows, "error"));
        assert!((a.time() - 0.06).abs() < 1e-9, "{:?}", a.stop_reason());
        let worst = ["p", "rho"]
            .iter()
            .flat_map(|f| {
                let (x, y) = (a.field(f).unwrap(), b.field(f).unwrap());
                x.into_iter().zip(y).map(|(x, y)| (x / y - 1.0).abs())
            })
            .fold(0.0, f64::max);
        println!("F3 {solver:?}: largest relative difference {worst:.3e} (limit 1e-10)");
        assert!(worst <= 1e-10, "{solver:?}: {worst}");
    }
}

#[test]
fn f4_a_time_outside_the_table_ends_the_run_before_the_step() {
    for solver in [Compressible, VariableDensity] {
        let sim = run(&format!(
            "{}{}",
            case(solver, BOX, 0.02, 80, &mouth(solver, "ramp(t)"), ""),
            ramp(&[(0.0, P0), (0.01, 1.01 * P0)], "error")
        ));
        let reason = sim.stop_reason().unwrap_or("").to_string();
        println!("F4 {solver:?}: t = {}, {reason}", sim.time());
        for part in [
            "boundaries.xmin.",
            "pressure_expression",
            "'ramp'",
            "t = 0 to 0.01",
            "at t = 0.01",
        ] {
            assert!(reason.contains(part), "{part} not in {reason}");
        }
        assert!(
            sim.time() > 0.009 && sim.time() <= 0.01 * (1.0 + 1e-9),
            "{}",
            sim.time()
        );
        for f in FIELDS {
            assert!(sim.field(f).unwrap().iter().all(|x| x.is_finite()), "{f}");
        }
    }
}

/// A value constant in space and time that is not a constant for the program.
fn held(v: f64, unit: &str) -> String {
    format!("{v:?} [{unit}] * (1 + 0 * t / (1 [s]) + 0 * x / (1 [m]))")
}

#[test]
fn f5_constant_expressions_have_the_bits_of_the_constants() {
    let (p, p0, t) = (1.001e5, 1.02e5, 310.0);
    let out = "compressible_bc = \"extrapolate\"\n";
    let open = "velocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 1.0e5\n";
    let pressure = |unit_value: f64| {
        [
            format!("pressure_value = {unit_value:?}\n"),
            format!("pressure_expression = \"{}\"\n", held(unit_value, "Pa")),
        ]
    };
    let temperature = [
        format!("temperature_value = {t:?}\n"),
        format!("temperature_expression = \"{}\"\n", held(t, "K")),
    ];
    let total = [
        format!("total_pressure_value = {p0:?}\n"),
        format!("total_pressure_expression = \"{}\"\n", held(p0, "Pa")),
    ];
    let flow = [
        "mass_flow_value = 0.02\n".to_string(),
        "mass_flow_expression = \"0.02 [kg/s] * (1 + 0 * t / (1 [s]))\"\n".to_string(),
    ];
    let velocity = [
        "velocity_value = [3.0, 0.5, 0.0]\n".to_string(),
        format!(
            "velocity_expression_x = \"{}\"\nvelocity_expression_y = \"{}\"\n",
            held(3.0, "m/s"),
            held(0.5, "m/s")
        ),
    ];
    // the condition, then each of its values as a constant and as an expression
    type Row = (Solver, &'static str, &'static str, Vec<[String; 2]>, &'static str);
    let rows: Vec<Row> = vec![
        (
            Compressible,
            "fixed",
            "compressible_bc = \"fixed\"\n",
            vec![pressure(p), temperature.clone(), velocity.clone()],
            out,
        ),
        (
            Compressible,
            "pressure_outlet",
            "compressible_bc = \"pressure_outlet\"\n",
            vec![pressure(p)],
            "",
        ),
        (
            Compressible,
            "nonreflecting",
            "compressible_bc = \"nonreflecting\"\nreflection_value = 0.3\n",
            vec![pressure(p)],
            "",
        ),
        (
            Compressible,
            "farfield",
            "compressible_bc = \"farfield\"\nmach_value = 0.1\nflow_angle = 3.0\n",
            vec![pressure(p), temperature.clone()],
            out,
        ),
        (
            Compressible,
            "total_inlet",
            "compressible_bc = \"total_inlet\"\n",
            vec![total.clone(), temperature.clone()],
            out,
        ),
        (
            Compressible,
            "mass_flow",
            "compressible_bc = \"mass_flow\"\n",
            vec![flow.clone(), temperature.clone()],
            out,
        ),
        (
            VariableDensity,
            "pressure",
            "velocity = \"zero_gradient\"\npressure = \"fixed\"\ntemperature = \"fixed\"\n",
            vec![pressure(p), temperature.clone()],
            open,
        ),
        (
            VariableDensity,
            "velocity",
            "velocity = \"fixed\"\ntemperature = \"fixed\"\n",
            vec![velocity, temperature.clone()],
            open,
        ),
        (
            VariableDensity,
            "stagnation",
            "inlet = \"stagnation\"\n",
            vec![total, temperature.clone()],
            open,
        ),
        (
            VariableDensity,
            "mass_flow",
            "inlet = \"mass_flow\"\ntemperature = \"fixed\"\n",
            vec![flow, temperature],
            open,
        ),
    ];
    for (solver, name, head, values, xmax) in rows {
        let text = |which: usize| {
            let keys: String = values.iter().map(|v| v[which].as_str()).collect();
            case(solver, DUCT, 2e-4, 10, &format!("{head}{keys}"), xmax)
        };
        let (a, b) = (run(&text(0)), run(&text(1)));
        assert!((a.time() - 2e-4).abs() < 1e-12, "{name}: {:?}", a.stop_reason());
        let moved = a.field("ux").unwrap().iter().any(|u| *u != 0.0);
        let equal = bits(&a) == bits(&b);
        println!("F5 {solver:?} {name}: equal bits {equal}, flow {moved}");
        assert!(moved, "{solver:?} {name}: the condition moves nothing");
        assert!(equal, "{solver:?} {name}");
    }
}

#[test]
fn f6_mass_flow_rising_from_zero() {
    for solver in [Compressible, VariableDensity] {
        let v = 0.02 * 0.004 * 0.004;
        let mass0 = P0 / (R * T0) * v;
        // a tenth of the first mass enters
        let m1 = 0.2 * mass0 / TAU;
        let head = match solver {
            Compressible => "compressible_bc = \"mass_flow\"\n",
            VariableDensity => "inlet = \"mass_flow\"\ntemperature = \"fixed\"\n",
        };
        let keys =
            format!("{head}temperature_value = {T0:?}\nmass_flow_expression = \"{m1:?} [kg/s] * t / ({TAU:?} [s])\"\n");
        let text = case(solver, BOX, TAU, 400, &keys, "");
        let before = state(&start(&text));
        let sim = run(&text);
        assert!((sim.time() - TAU).abs() < 1e-9, "{:?}", sim.stop_reason());
        let after = state(&sim);
        let gained = after[1] - before[1];
        let (want, limit) = match solver {
            Compressible => (0.5 * m1 * TAU, 1e-10),
            VariableDensity => (0.5 * m1 * (TAU + TAU / 400.0), 1e-6),
        };
        let e_m = (gained / want - 1.0).abs();
        let e_p = ((after[2] - before[2]) / (GAMMA * R * T0 * gained / v) - 1.0).abs();
        println!("F6 {solver:?}: mass gained {e_m:.3e} (limit {limit:e}), pressure rise {e_p:.3e} (limit 5e-3)");
        assert!(e_m <= limit, "{solver:?}: mass gained {e_m}");
        assert!(e_p <= 5e-3, "{solver:?}: pressure rise {e_p}");
    }
}

/// A supersonic inflow whose pressure, temperature and velocity rise by a tenth in 20 ms; `shear` is the part by which the
/// velocity grows over the height. The largest relative difference of the first cells from the expressions at the end.
fn supersonic(shear: f64) -> f64 {
    let (end, u0) = (0.02, 700.0);
    let grow = "(1 + 0.1 * t / (0.02 [s]))";
    let xmin = format!(
        "compressible_bc = \"fixed\"\npressure_expression = \"{P0:?} [Pa] * {grow}\"\n\
         temperature_expression = \"{T0:?} [K] * {grow}\"\n\
         velocity_expression_x = \"{u0:?} [m/s] * {grow} * (1 + {shear:?} * y / (0.04 [m]))\"\n"
    );
    let text = case(Compressible, DUCT, end, 1, &xmin, "compressible_bc = \"extrapolate\"\n").replace(
        "[compressible.initial.left]\n",
        &format!("[compressible.initial.left]\nvelocity = [{u0:?}, 0.0, 0.0]\n"),
    );
    let sim = run(&text);
    assert!((sim.time() - end).abs() < 1e-9, "{:?}", sim.stop_reason());
    let [p, t, u] = ["p", "T", "ux"].map(|f| sim.field(f).unwrap());
    let mut worst: f64 = 0.0;
    let mut first = 0;
    for (c, x) in sim.geom.mesh.cell_centres().iter().enumerate() {
        if x[0] < 0.01 {
            first += 1;
            let want = [1.1 * P0, 1.1 * T0, 1.1 * u0 * (1.0 + shear * x[1] / 0.04)];
            for (have, want) in [p[c], t[c], u[c]].iter().zip(want) {
                worst = worst.max((have / want - 1.0).abs());
            }
        }
    }
    assert_eq!(first, 4, "the first column of cells");
    worst
}

#[test]
fn f7c_f8_supersonic_inflow_follows_time_and_place() {
    let (even, sheared) = (supersonic(0.0), supersonic(0.05));
    println!("F7c: {even:.3e}, F8: {sheared:.3e} (limit 5e-3)");
    assert!(even <= 5e-3, "F7c {even}");
    assert!(sheared <= 5e-3, "F8 {sheared}");
}

#[test]
fn f7v_channel_inlet_follows_time() {
    let xmin = "velocity = \"fixed\"\ntemperature = \"fixed\"\n\
                velocity_expression_x = \"2 [m/s] * (1 + 0.1 * t / (0.2 [s]))\"\n\
                temperature_expression = \"300 [K] * (1 + 0.1 * t / (0.2 [s]))\"\n";
    let xmax = "velocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 1.0e5\n";
    let text = case(VariableDensity, DUCT, 0.2, 200, xmin, xmax)
        .replace("[initial]\n", "[initial]\nvelocity = [2.0, 0.0, 0.0]\n")
        + "[reports.inflow]\ntype = \"mass_flow\"\npatch = \"xmin\"\n";
    let sim = run(&text);
    assert!((sim.time() - 0.2).abs() < 1e-9, "{:?}", sim.stop_reason());
    let mesh = &sim.geom.mesh;
    let area: f64 = mesh
        .patch("xmin")
        .unwrap()
        .faces()
        .map(|f| mesh.face_area_vectors()[f][0].abs())
        .sum();
    let have = sim.monitors.last("inflow").unwrap().abs();
    let want = P0 * 2.2 / (R * 330.0) * area;
    let e = (have / want - 1.0).abs();
    println!("F7v: mass flow at the inlet {e:.3e} (limit 5e-3)");
    assert!(e <= 5e-3, "{e}");
}

/// The message at `path` of a case that is refused.
fn refusal(text: &str, path: &str) -> String {
    let errs = Case::parse_toml(text)
        .err()
        .unwrap_or_else(|| panic!("accepted:\n{text}"));
    errs.iter()
        .find(|d| d.path == path)
        .unwrap_or_else(|| panic!("nothing at {path}: {errs:?}"))
        .message
        .clone()
}

#[test]
fn f9_refusals_name_the_key() {
    let has = |text: &str, path: &str, part: &str| {
        let m = refusal(text, path);
        assert!(m.contains(part), "{path}: '{part}' not in '{m}'");
    };
    let constant =
        "[mesh]\ngenerator = \"box_2d\"\n[boundaries.xmin]\npressure = \"fixed\"\npressure_expression = \"1 [Pa]\"\n";
    has(constant, "boundaries.xmin.pressure_expression", "needs compressible_bc");
    let c = |xmin: &str| case(Compressible, BOX, 1e-3, 1, xmin, "");
    has(
        &c("compressible_bc = \"slip\"\npressure_expression = \"1 [Pa]\"\n"),
        "boundaries.xmin.pressure_expression",
        "needs compressible_bc",
    );
    has(
        &c("compressible_bc = \"pressure_outlet\"\npressure_value = 1e5\ntotal_pressure_expression = \"1 [Pa]\"\n"),
        "boundaries.xmin.total_pressure_expression",
        "total_inlet",
    );
    has(
        &c("compressible_bc = \"mass_flow\"\nmass_flow_expression = \"1 [kg/s] * x / (1 [m])\"\n"),
        "boundaries.xmin.mass_flow_expression",
        "the time t only",
    );
    has(
        &c("compressible_bc = \"mass_flow\"\nmass_flow_value = -1.0\n"),
        "boundaries.xmin.mass_flow_value",
        ">= 0",
    );
    has(
        &c("compressible_bc = \"fixed\"\npressure_value = 1e5\ndensity_value = 1.0\ntemperature_expression = \"300 [K]\"\n"),
        "boundaries.xmin.temperature_expression",
        "not both",
    );
    has(
        &c("compressible_bc = \"fixed\"\npressure_expression = \"1 [K]\"\n"),
        "boundaries.xmin.pressure_expression",
        "dimension",
    );
    let jump = c(&mouth(Compressible, "ramp(t)")) + &ramp(&[(0.0, 1e5), (0.01, 1.1e5)], "periodic");
    has(&jump, "tables.ramp.data", "equal first and last values along t");

    // a pressure that falls below zero on the way
    let falling = "if(t < 0.001 [s], 100000 [Pa], -1 [Pa])";
    for solver in [Compressible, VariableDensity] {
        let sim = run(&case(solver, BOX, 0.002, 40, &mouth(solver, falling), ""));
        let reason = sim.stop_reason().unwrap_or("").to_string();
        println!("F9 {solver:?}: {reason}");
        assert!(reason.contains("pressure_expression is not positive"), "{reason}");
        assert!(reason.contains("at t = "), "{reason}");
        assert!(sim.time() <= 0.001 * (1.0 + 1e-9), "{}", sim.time());
    }
}

/// The text of every diagnostic of `validate_case` that names a stagnation rule of the feature registry.
fn stagnation_reports(text: &str) -> Vec<String> {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let report = rcfd_api::validate_case::validate(&rcfd_api::validate_case::Input {
        text,
        is_json: false,
        solid: false,
        base_dir: here,
        root: here,
        confine: &|_, _| Ok(()),
    });
    report
        .diagnostics
        .iter()
        .map(|d| d.to_string())
        .filter(|d| d.contains("bp_vd_stagnation") || d.contains("stagnation inlet needs"))
        .collect()
}

/// Row F11 of addendum 2.
#[test]
fn f11_validate_case_accepts_a_stagnation_inlet_with_only_expressions() {
    let inlet = |values: &str| {
        case(
            VariableDensity,
            BOX,
            TAU,
            400,
            &format!("inlet = \"stagnation\"\n{values}"),
            "",
        )
    };
    let constants = "total_pressure_value = 0.0\ntemperature_value = 0.0\n";
    let refused = stagnation_reports(&inlet(constants));
    assert!(!refused.is_empty(), "the constants alone are refused");
    let expressions =
        format!("{constants}total_pressure_expression = \"{P0:?} [Pa]\"\ntemperature_expression = \"{T0:?} [K]\"\n");
    let text = inlet(&expressions);
    let left = stagnation_reports(&text);
    assert!(left.is_empty(), "{left:?}");
    assert!(Case::parse_toml(&text).is_ok());
}
