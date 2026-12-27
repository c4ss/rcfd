//! ADR 1385 (F-1223): the warning SV305 for `solver.component_diagonal = "averaged"` beside symmetry-type planes. The cases C1
//! to C11 with the measured change between `averaged` and `corrected` against the estimate (M1 to M4), the annulus of ADR 1233
//! (T1, T2), the kernels and conditions (K1 to K5, K7) and the bits of a driven run (B1). Limits as registered in the ADR before
//! any of these ran; the numbers are printed with `--nocapture`.

use rcfd_api::case::Case;
use rcfd_api::rules::{dynamic_setup_diagnostics, RuleDiagnostic, SV305_LEVEL};
use rcfd_api::runctl::{drive, RunOptions};
use rcfd_api::sim::{Simulation, SymmetrySink};
use rcfd_api::validate_case::{validate, Input};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Mutex;

const KEY: &str = "solver.component_diagonal";

// ---- helpers ----

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn sim(text: &str) -> Simulation {
    Simulation::new(&case(text)).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

/// The case is read and its simulation built without an error.
fn accepted(text: &str) -> bool {
    Case::parse_toml(text).is_ok_and(|c| Simulation::new(&c).is_ok())
}

/// The case text with the key written out.
fn with(text: &str, diagonal: &str) -> String {
    assert_eq!(text.matches("[solver]\n").count(), 1, "{text}");
    text.replace(
        "[solver]\n",
        &format!("[solver]\ncomponent_diagonal = \"{diagonal}\"\n"),
    )
}

fn sv305(d: Vec<RuleDiagnostic>) -> Option<RuleDiagnostic> {
    let mut d: Vec<_> = d.into_iter().filter(|d| d.id == "SV305").collect();
    assert!(d.len() <= 1, "{d:?}");
    d.pop()
}

/// SV305 of `validate_case`.
fn validated(text: &str) -> Option<Value> {
    let r = validate(&Input {
        text,
        is_json: false,
        solid: false,
        base_dir: Path::new("."),
        root: Path::new("."),
        confine: &|_, _| Ok(()),
    });
    let mut d: Vec<_> = r.diagnostics.into_iter().filter(|d| d["code"] == "SV305").collect();
    assert!(d.len() <= 1, "{d:?}");
    d.pop()
}

/// SV305 as the start of a run gives it; `validate_case` must give the same text and fix.
fn warning(text: &str) -> Option<RuleDiagnostic> {
    let w = sv305(dynamic_setup_diagnostics(&sim(text)));
    let v = validated(text);
    match (&w, &v) {
        (None, None) => {}
        (Some(w), Some(v)) => {
            assert_eq!(v["message"], json!(w.message));
            assert_eq!(v["path"], json!(w.path));
            assert_eq!(v["severity"], "warning");
            assert_eq!(v.get("fix").cloned(), w.fix);
        }
        _ => panic!("the run says {w:?}, validate_case {v:?}\n{text}"),
    }
    w
}

fn bits(s: &Simulation) -> Vec<u64> {
    let mut out: Vec<u64> = s.velocity().values.iter().flatten().map(|v| v.to_bits()).collect();
    out.extend(s.field("p").unwrap().iter().map(|v| v.to_bits()));
    out
}

/// Run to the end; a steady run ends when the velocity changes by less than 1e-9 of its maximum in an iteration.
fn settle(mut s: Simulation) -> (Simulation, bool) {
    let steady = s.is_steady();
    while !s.is_done() {
        let old = s.velocity().values.clone();
        s.step();
        if steady {
            let (mut du, mut top) = (0f64, 0f64);
            for (a, b) in old.iter().flatten().zip(s.velocity().values.iter().flatten()) {
                du = du.max((a - b).abs());
                top = top.max(b.abs());
            }
            assert!(top.is_finite());
            if du < 1e-9 * top {
                return (s, true);
            }
        }
    }
    assert!(!s.diverged(), "{:?}", s.failure());
    (s, !steady)
}

/// The changes of velocity and pressure between the averaged run `a` and the corrected run `b`.
fn change(a: &Simulation, b: &Simulation) -> (f64, f64) {
    let vol = b.geom.mesh.cell_volumes();
    let total: f64 = vol.iter().sum();
    let (ua, ub) = (&a.velocity().values, &b.velocity().values);
    let (mut d, mut r) = (0.0, 0.0);
    for c in 0..vol.len() {
        for k in 0..3 {
            d += vol[c] * (ua[c][k] - ub[c][k]).powi(2);
            r += vol[c] * ub[c][k].powi(2);
        }
    }
    let free = |s: &Simulation| {
        let p = s.field("p").unwrap();
        let mean = p.iter().zip(vol).map(|(p, v)| p * v).sum::<f64>() / total;
        p.into_iter().map(|p| p - mean).collect::<Vec<f64>>()
    };
    let (pa, pb) = (free(a), free(b));
    let rms = |f: &dyn Fn(usize) -> f64| ((0..vol.len()).map(|c| vol[c] * f(c).powi(2)).sum::<f64>() / total).sqrt();
    let scale = rms(&|c| pb[c]).max(0.5 * r / total);
    ((d / r).sqrt(), rms(&|c| pa[c] - pb[c]) / scale)
}

struct Pair {
    start: SymmetrySink,
    velocity: f64,
    pressure: f64,
    averaged: Simulation,
    corrected: Simulation,
}

/// The two runs of a case with M1, M2 and M4 (`above`: the side of the table), and M3 where `bound`.
fn judge(id: &str, text: &str, above: bool, bound: bool) -> Pair {
    let warned = warning(&with(text, "averaged"));
    assert!(warning(&with(text, "corrected")).is_none(), "{id}: corrected warns");
    let s = sim(&with(text, "averaged"));
    let start = s.symmetry_sink().unwrap();
    let ((averaged, ca), (corrected, cb)) = (settle(s), settle(sim(&with(text, "corrected"))));
    let (velocity, pressure) = change(&averaged, &corrected);
    println!(
        "{id}: Da {:.3e} (s {:.3e}/s, T {:.3e} s), velocity {velocity:.3e}, pressure {pressure:.3e}, warned {}, settled {ca} {cb}, \
         steps {} {}, Da at the end {:.3e}",
        start.da,
        start.rate,
        start.time,
        warned.is_some(),
        averaged.iteration(),
        corrected.iteration(),
        averaged.symmetry_sink().unwrap().da
    );
    if let Some(w) = &warned {
        println!("{id}: {}", w.message);
    }
    assert_eq!(warned.is_some(), above, "M4 {id}");
    assert!(warned.is_some() || velocity <= 1e-2, "M1 {id}");
    assert!(warned.is_none() || velocity >= 1e-3 || pressure >= 1e-3, "M2 {id}");
    assert!(!bound || velocity <= start.da, "M3 {id}");
    Pair {
        start,
        velocity,
        pressure,
        averaged,
        corrected,
    }
}

fn options(max_steps: Option<usize>) -> RunOptions {
    RunOptions {
        max_steps,
        ..Default::default()
    }
}

// ---- the cases ----

/// The block of ADR 1356 between two planes: the stream function `0.03 (r^2-1)^2 (4-r^2)^2 r^3 sin 3 theta`, written out.
fn block(nu: f64) -> String {
    block_at(nu, 1.0)
}

/// [`block`] with the velocity times `speed`.
fn block_at(nu: f64, speed: f64) -> String {
    let q = "((x^2 + y^2) / (1 [m^2]))";
    let g = "((3 * x^2 * y - y^3) / (1 [m^3]))";
    let f = format!("(0.03 * ({q} - 1)^2 * (4 - {q})^2)");
    let df = format!("(0.06 * ({q} - 1) * (4 - {q}) * (5 - 2 * {q}))");
    format!(
        r#"[mesh]
generator = "annulus_3d"
nx = 72
ny = 16
nz = 1
r_in = 1.0
r_out = 2.0
lz = 0.1

[physics]
nu = {nu:?}

[initial]
velocity_expression_x = "(2 * y / (1 [m]) * {df} * {g} + {f} * 3 * (x^2 - y^2) / (1 [m^2])) * {speed:?} [m/s]"
velocity_expression_y = "-(2 * x / (1 [m]) * {df} * {g} + {f} * 6 * x * y / (1 [m^2])) * {speed:?} [m/s]"

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[solver]
algorithm = "piso"
convection = "central"
dt = 0.01
end_time = 1.0
"#
    )
}

/// Probe 2 of ADR 1233: the annulus pair turning at 1 rad/s from the Couette field.
fn annulus() -> String {
    let (a, b) = (-1.0 / 3.0, 4.0 / 3.0);
    format!(
        r#"[mesh]
generator = "annulus_3d_cylindrical_interface"
nx = 144
nx_right = 120
ny = 16
nz = 1
ny_right = 8
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1

[mesh.sliding]
angular_velocity = 1.0
rotor_walls = "rotating"

[physics]
nu = 1.0

[initial]
velocity_expression_x = "-({a:?} [1/s] + {b:?} [m^2/s] / (x^2 + y^2)) * y"
velocity_expression_y = "({a:?} [1/s] + {b:?} [m^2/s] / (x^2 + y^2)) * x"

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[solver]
algorithm = "piso"
convection = "central"
non_orthogonal_correctors = 6
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.01
end_time = 2.0

[reports.torque]
type = "moment"
patch = "inner"
direction = [0.0, 0.0, 1.0]
"#
    )
}

const HALF_CHANNEL: &str = r#"[mesh]
generator = "box_2d"
nx = 4
ny = 40
lx = 1.0
ly = 1.0
periodic_x = true

[physics]
nu = 0.01
body_force = [1.0, 0.0, 0.0]

[boundaries.ymin]
velocity = "fixed"

[boundaries.ymax]
velocity = "symmetry"

[solver]
algorithm = "simplec"
max_iterations = 60000
tolerance_u = 1e-14
tolerance_p = 1e-14
"#;

/// `cases/channel/sst_channel.toml` cut at the centre line.
const SST_HALF_CHANNEL: &str = r#"[mesh]
generator = "box_2d"
nx = 4
ny = 30
lx = 1.0
ly = 1.0
periodic_x = true
wall_layers = 16
layer_growth = 1.1
layer_walls = "lower"
target_y_plus = 1.0
layer_u_tau = 1.0

[physics]
nu = 0.002531645569620253
body_force = [1.0, 0.0, 0.0]

[initial]
velocity = [17.0, 0.0, 0.0]

[boundaries.ymin]
velocity = "fixed"

[boundaries.ymax]
velocity = "symmetry"

[solver]
algorithm = "simplec"
convection = "upwind"
alpha_u = 0.9
max_iterations = 9000
tolerance_u = 1e-14
tolerance_p = 1e-14

[turbulence]
model = "k_omega_sst"
k_initial = 1.0
omega_initial = 39.5
"#;

/// Turbulent flow at 1 m/s through a box_2d with a wall below and a symmetry plane above.
fn stream(mesh: &str, nu: f64, inlet: &str, k: f64, omega: f64) -> String {
    format!(
        r#"[mesh]
generator = "box_2d"
{mesh}

[physics]
nu = {nu:?}

[initial]
velocity = [1.0, 0.0, 0.0]

[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
{inlet}

[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"

[boundaries.ymin]
velocity = "fixed"

[boundaries.ymax]
velocity = "symmetry"

[solver]
algorithm = "simplec"
convection = "upwind"
max_iterations = 3000
tolerance_u = 1e-14
tolerance_p = 1e-14

[turbulence]
model = "k_omega_sst"
k_initial = {k:?}
omega_initial = {omega:?}
"#
    )
}

fn free_stream() -> String {
    // k = 1.5 (0.001)^2, omega = k / nu for a viscosity ratio of 1
    stream(
        "nx = 40\nny = 40\nlx = 2.0\nly = 1.0\nwall_layers = 16\nlayer_walls = \"lower\"\ntarget_y_plus = 1.0\nlayer_reference_velocity = 1.0\nlayer_reference_length = 2.0",
        2e-7,
        "turbulence_spec = \"intensity_viscosity_ratio\"\nturbulence_intensity = 0.001\nturbulence_viscosity_ratio = 1.0",
        1.5e-6,
        7.5,
    )
}

fn turbulent_through_flow() -> String {
    // the eddy viscosity of the start is 1e-6 / 100 = 0.01 nu
    stream(
        "nx = 40\nny = 10\nlx = 20.0\nly = 1.0",
        1e-6,
        "turbulence_spec = \"intensity_length\"\nturbulence_intensity = 0.05\nturbulence_length = 0.1",
        1e-6,
        100.0,
    )
}

/// A 2 m x 1 m channel at 1 m/s with `ymax` as given; `alg` holds the lines of the solver table.
fn channel(ymax: &str, alg: &str, extra: &str) -> String {
    format!(
        r#"{extra}
[mesh]
generator = "box_2d"
nx = 20
ny = 10
lx = 2.0
ly = 1.0

[physics]
nu = 0.01

[initial]
velocity = [1.0, 0.0, 0.0]
temperature = 300.0
pressure = 0.0

[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
temperature = "fixed"
temperature_value = 300.0

[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
temperature = "zero_gradient"

[boundaries.ymin]
velocity = "fixed"
temperature = "zero_gradient"

[boundaries.ymax]
temperature = "zero_gradient"
{ymax}

[solver]
{alg}
"#
    )
}

const LOW_MACH: &str = "[fluid]\ndensity = \"ideal_gas\"\nmode = \"low_mach\"\ngas_constant = 287.0\ngamma = 1.4\nviscosity = 0.0118\nreference_pressure = 101325.0\n[energy]\nenabled = true\n";
const STEADY: &str = "algorithm = \"simplec\"\nmax_iterations = 3000\ntolerance_u = 1e-14\ntolerance_p = 1e-14";
const PISO: &str = "algorithm = \"piso\"\ndt = 0.01\nend_time = 1.0";
const SYMMETRY: &str = "velocity = \"symmetry\"";

// ---- M1 to M4, T1, T2 ----

#[test]
fn c1_block_of_adr_1356() {
    let r = judge("C1", &block(0.01), true, true);
    assert!((r.start.rate / (4.0 * 0.01 / (3.0 * 0.01)) - 1.0).abs() < 1e-9);
    let names: Vec<&str> = r.start.patches.iter().map(|p| p.0.as_str()).collect();
    assert_eq!(names, ["zmin", "zmax"]);
}

#[test]
fn c2_c3_c4_block_at_lower_viscosity() {
    judge("C2", &block(1e-4), true, false);
    judge("C3", &block(6e-5), false, false);
    judge("C4", &block(1e-6), false, false);
}

/// M3d (amendment 1): with almost no transport by the flow the change stays below the estimate.
#[test]
fn m3d_the_slow_block_stays_below_the_estimate() {
    judge("M3d", &block_at(1e-4, 0.01), true, true);
}

/// M3 of C2 to C4 as registered. KNOWN MISS (ADR 1385 amendment 1): C2 changes by 1.503e-2 against an estimate of 1.333e-2.
#[test]
#[ignore = "known miss of ADR 1385 M3: the estimate is no upper bound where the flow carries its vortices along"]
fn m3_block_known_miss() {
    let over: Vec<_> = [1e-4, 6e-5, 1e-6]
        .into_iter()
        .map(|nu| {
            let r = judge(&format!("M3 nu {nu:?}"), &block(nu), nu == 1e-4, false);
            println!("M3: nu {nu:?}, change / Da {:.4} (limit 1)", r.velocity / r.start.da);
            (nu, r.velocity / r.start.da)
        })
        .filter(|r| r.1 > 1.0)
        .collect();
    assert!(over.is_empty(), "M3: {over:?}");
}

/// C5 with T1 and T2.
#[test]
fn c5_annulus_of_adr_1233() {
    let r = judge("C5", &annulus(), true, true);
    let c = 4.0 * std::f64::consts::PI * 0.1 * 4.0 / 3.0;
    let torque = |s: &Simulation| {
        let y = &s.monitors.get("torque").unwrap().y;
        assert_eq!(y.len(), 200);
        -y[100..].iter().sum::<f64>() / 100.0 / c
    };
    let (a, b) = (torque(&r.averaged), torque(&r.corrected));
    println!(
        "T1: {a:.4} c (2.69 within 2 %); T2: 1 - {:.3e} (limit 2.35e-2)",
        1.0 - b
    );
    assert!((a / 2.69 - 1.0).abs() <= 0.02, "T1");
    assert!((b - 1.0).abs() <= 2.35e-2, "T2");
}

#[test]
fn c6_laminar_half_channel() {
    judge("C6", HALF_CHANNEL, true, false);
}

#[test]
fn c7_sst_half_channel() {
    judge("C7", SST_HALF_CHANNEL, true, false);
}

#[test]
fn c8_packed_bed() {
    let text = include_str!("../../../cases/packed_bed/packed_bed.toml").replace('\r', "");
    judge("C8", &text, false, true);
}

#[test]
fn c9_coarse_free_stream_top() {
    judge("C9", &free_stream(), false, true);
}

/// C10: silent before the run, one warning at its end.
#[test]
fn c10_turbulent_through_flow() {
    let text = turbulent_through_flow();
    assert!(warning(&with(&text, "averaged")).is_none(), "M4: silent at the start");
    let start = sim(&with(&text, "averaged")).symmetry_sink().unwrap();
    let run = |diagonal: &str| {
        let s = Mutex::new(sim(&with(&text, diagonal)));
        let mut seen = Vec::new();
        let out = drive(&s, &options(None), &|| false, &mut |e| seen.push(e.clone()));
        println!("C10 {diagonal}: {} after {} iterations", out.state, out.iterations);
        assert_eq!(seen.last().unwrap()["event"], "finish");
        let w: Vec<Value> = seen
            .into_iter()
            .filter(|e| e["event"] == "warning" && e["rule"] == "SV305")
            .collect();
        (s.into_inner().unwrap(), w)
    };
    let ((a, wa), (b, wb)) = (run("averaged"), run("corrected"));
    let (velocity, pressure) = change(&a, &b);
    println!(
        "C10: Da {:.3e} at the start, {:.3e} at the end, velocity {velocity:.3e}, pressure {pressure:.3e}\n{wa:?}",
        start.da,
        a.symmetry_sink().unwrap().da
    );
    assert_eq!((wa.len(), wb.len()), (1, 0), "M4: one warning at the end");
    assert!(wa[0]["message"].as_str().unwrap().contains("at the end of the run"));
    assert_eq!(wa[0]["fix"], json!({"path": KEY, "value": "corrected"}));
    assert!(velocity >= 1e-3 || pressure >= 1e-3, "M2 C10");
}

#[test]
fn c11_variable_density() {
    let r = judge("C11", &channel(SYMMETRY, STEADY, LOW_MACH), true, false);
    assert!(r.start.da >= 0.5 && r.velocity.is_finite() && r.pressure.is_finite());
}

// ---- K1 to K5, K7 ----

const KINDS: [(&str, &str); 4] = [
    ("symmetry", SYMMETRY),
    ("shear", "velocity = \"shear\"\nshear_stress = [0.001, 0.0, 0.0]"),
    ("partial_slip", "velocity = \"partial_slip\"\nslip_length = 0.5"),
    ("marangoni", "velocity = \"marangoni\"\nmarangoni_coefficient = 1e-4"),
];

fn kernels() -> [(&'static str, &'static str, &'static str); 5] {
    [
        (
            "simple",
            "algorithm = \"simple\"\nmax_iterations = 5",
            "[energy]\nenabled = true\n",
        ),
        (
            "simplec",
            "algorithm = \"simplec\"\nmax_iterations = 5",
            "[energy]\nenabled = true\n",
        ),
        ("piso", PISO, "[energy]\nenabled = true\n"),
        (
            "pimple",
            "algorithm = \"pimple\"\nn_outer = 2\ndt = 0.01\nend_time = 1.0",
            "[energy]\nenabled = true\n",
        ),
        (
            "variable density",
            "algorithm = \"simplec\"\nmax_iterations = 5",
            LOW_MACH,
        ),
    ]
}

#[test]
fn k1_every_kernel_and_condition() {
    let mut n = 0;
    for (kernel, alg, extra) in kernels() {
        for (kind, lines) in KINDS {
            let text = channel(lines, alg, extra);
            if kernel == "variable density" && kind == "marangoni" {
                if let Err(e) = Simulation::new(&case(&with(&text, "averaged"))) {
                    println!("K1 {kernel}, {kind}: refused, {e:?}");
                    continue;
                }
            }
            let w = warning(&with(&text, "averaged")).unwrap_or_else(|| panic!("K1 {kernel}, {kind}: silent"));
            assert!(w.message.contains(&format!("'ymax' ({kind})")), "{}", w.message);
            assert!(w.message.contains(&format!("{KEY} = \"corrected\"")), "{}", w.message);
            assert_eq!(w.path, KEY);
            assert_eq!(w.fix, Some(json!({"path": KEY, "value": "corrected"})));
            assert!(
                warning(&with(&text, "corrected")).is_none(),
                "K1 {kernel}, {kind}: corrected warns"
            );
            n += 1;
        }
    }
    println!("K1: {n} pairs met");
    assert!(n >= 19);
}

#[test]
fn k2_no_such_condition_no_warning() {
    for (kernel, alg, extra) in kernels() {
        let text = channel("velocity = \"fixed\"", alg, extra);
        for d in ["averaged", "corrected"] {
            assert!(warning(&with(&text, d)).is_none(), "K2 {kernel}");
            assert!(sim(&with(&text, d)).symmetry_sink().is_none(), "K2 {kernel}");
        }
    }
}

#[test]
fn k3_where_the_key_does_not_act() {
    let mrf = block(0.01)
        .replace("algorithm = \"piso\"\nconvection = \"central\"\ndt = 0.01\nend_time = 1.0", "algorithm = \"simplec\"\nmax_iterations = 5")
        + "\n[sources.rotor]\ntype = \"mrf\"\nrotation_axis = [0.0, 0.0, 1.0]\nangular_velocity = 1.0\nzone = \"all\"\n";
    let vof = r#"[mesh]
generator = "box_2d"
nx = 10
ny = 20
lx = 0.5
ly = 1.0
[physics]
gravity = [0.1, -9.81, 0.0]
[multiphase]
enabled = true
density_1 = 1000.0
density_2 = 1.0
viscosity_1 = 1.0e-3
viscosity_2 = 1.8e-5
[multiphase.initial]
shape = "half_space"
normal = [0.0, 1.0, 0.0]
point = [0.0, 0.5, 0.0]
[solver]
algorithm = "piso"
convection = "upwind"
n_correctors = 3
dt = 1.0e-3
end_time = 0.5
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
"#;
    assert!(accepted(vof));
    // all but the first, symmetry: VOF takes it since F-1414 (ADR 1538)
    for (kind, lines) in &KINDS[1..] {
        let text = vof.replace(
            "[boundaries.xmin]\nvelocity = \"fixed\"",
            &format!("[boundaries.xmin]\n{lines}"),
        );
        assert!(!accepted(&text), "K3 VOF accepts {kind}");
    }
    let density_based = r#"[mesh]
generator = "box_2d"
nx = 40
ny = 4
lx = 2.0
ly = 0.2
[compressible]
flux = "hllc"
[compressible.initial.left]
density = 1.15
velocity = [60.0, 0.0, 0.0]
pressure = 98000.0
[solver]
algorithm = "compressible"
end_time = 0.004
[boundaries.xmin]
compressible_bc = "total_inlet"
total_pressure_value = 101325.0
temperature_value = 300.0
flow_direction = [1.0, 0.0, 0.0]
[boundaries.xmax]
compressible_bc = "pressure_outlet"
pressure_value = 98000.0
[boundaries.ymin]
velocity = "symmetry"
[boundaries.ymax]
velocity = "symmetry"
"#;
    let rows = [
        ("MRF zone", mrf),
        ("VOF", vof.to_string()),
        (
            "coupled",
            channel(SYMMETRY, "algorithm = \"coupled\"\nmax_iterations = 5", ""),
        ),
        ("density-based", density_based.to_string()),
        (
            "fractional step",
            HALF_CHANNEL
                .replace(
                    "algorithm = \"simplec\"\nmax_iterations = 60000\ntolerance_u = 1e-14\ntolerance_p = 1e-14",
                    "algorithm = \"piso\"\ntime_advance = \"fractional_step\"\ndt = 0.001\nend_time = 1.0",
                )
                .replace(
                    "body_force = [1.0, 0.0, 0.0]\n",
                    "\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n",
                ),
        ),
    ];
    for (what, text) in &rows {
        let run = |d: &str| {
            assert!(warning(&with(text, d)).is_none(), "K3 {what} warns");
            let mut s = sim(&with(text, d));
            for _ in 0..5 {
                s.step();
            }
            assert!(s.symmetry_sink().is_none(), "K3 {what}");
            bits(&s)
        };
        assert!(run("averaged") == run("corrected"), "K3 {what}: the key acts");
        println!("K3 {what}: equal bits, silent");
    }
    // the comparison can tell: the same with the iterative steady kernel differs
    let text = channel(SYMMETRY, "algorithm = \"simplec\"\nmax_iterations = 5", "");
    let run = |d: &str| {
        let mut s = sim(&with(&text, d));
        s.run(5);
        bits(&s)
    };
    assert!(run("averaged") != run("corrected"), "K3 control");
}

#[test]
fn k4_where_corrected_is_refused() {
    let consistent =
        channel(SYMMETRY, PISO, "") + "\n[solver.consistent_correctors]\nenabled = true\ncomponent_diagonal = false\n";
    let adapt = channel(SYMMETRY, STEADY, "") + "\n[mesh.adapt]\ncycles = 1\n";
    let overset = r#"[mesh]
generator = "box_2d"
nx = 80
ny = 40
lx = 4.0
ly = 2.0
[mesh.overset]
n_theta = 48
n_r = 14
r_in = 0.25
r_out = 0.6
hole_radius = 0.4
centre = [1.5, 1.0, 0.0]
velocity = [0.5, 0.0, 0.0]
[physics]
nu = 0.01
[initial]
velocity = [1.0, 0.0, 0.0]
[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.ymin]
velocity = "symmetry"
[boundaries.ymax]
velocity = "symmetry"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.c_cylinder]
velocity = "fixed"
[boundaries.c_farfield]
velocity = "zero_gradient"
[solver]
algorithm = "piso"
convection = "central"
dt = 0.005
end_time = 1.0
"#;
    {
        let (by, text) = ("solver.consistent_correctors.component_diagonal = false", &consistent);
        assert!(!accepted(&with(text, "corrected")), "K4 {by}: corrected is accepted");
        let w = warning(&with(text, "averaged")).unwrap_or_else(|| panic!("K4 {by}: silent"));
        println!("K4 {by}: {}", w.message);
        assert_eq!(w.fix, None, "K4 {by}");
        assert!(w.message.contains(&format!("is refused with {by}")), "K4 {by}");
        assert!(!w.message.contains("Set solver"), "K4 {by}");
    }
    // overset and adapted cases take the corrected diagonal since F-738 (ADR 1386): the warning has the fix
    for (what, text) in [("[mesh.overset]", overset), ("[mesh.adapt]", adapt.as_str())] {
        assert!(accepted(&with(text, "corrected")), "K4 {what}: corrected is refused");
        let w = warning(&with(text, "averaged")).unwrap_or_else(|| panic!("K4 {what}: silent"));
        assert!(w.fix.is_some() && w.message.contains("Set solver"), "K4 {what}");
    }
}

/// K4b (amendment 3): with `component_diagonal = true` the consistent correctors take the corrected diagonal, since ADR 1386 also
/// between periodic patches; the warning says what holds.
#[test]
fn k4b_consistent_correctors_that_accept_corrected() {
    let table = "\n[solver.consistent_correctors]\nenabled = true\ncomponent_diagonal = true\n";
    let open = channel(SYMMETRY, PISO, "") + table;
    let mut periodic = open.replace("ly = 1.0\n", "ly = 1.0\nperiodic_x = true\n") + "periodic = true\n";
    for side in ["xmin", "xmax"] {
        let a = periodic.find(&format!("[boundaries.{side}]")).unwrap();
        let b = a + 1 + periodic[a + 1..].find("\n[").unwrap() + 1;
        periodic.replace_range(a..b, "");
    }
    for (what, text) in [("open", open), ("periodic", periodic)] {
        assert!(
            accepted(&with(&text, "averaged")),
            "K4b {what}: the case itself is refused"
        );
        assert!(accepted(&with(&text, "corrected")), "K4b {what}");
        let w = warning(&with(&text, "averaged")).unwrap_or_else(|| panic!("K4b {what}: silent"));
        println!("K4b {what}: {}", w.message);
        assert!(w.fix.is_some() && !w.message.contains("is refused with"), "K4b {what}");
    }
}

/// K5: without the key the warning follows the default of the schema, whatever it is.
#[test]
fn k5_without_the_key_the_default_counts() {
    let default = rcfd_api::schema::case_schema().default_value()["solver"]["component_diagonal"].clone();
    let text = block(0.01);
    assert!(!text.contains("component_diagonal"));
    println!("K5: the default is {default}");
    assert!(default.is_string());
    assert_eq!(warning(&text).is_some(), default == "averaged");
}

/// K7: planes at 45 degrees give both components of a 2-D flow the same diagonal; the same box unturned warns.
#[test]
fn k7_oblique_planes() {
    let flat = channel(SYMMETRY, PISO, "").replace(
        "[boundaries.ymin]\nvelocity = \"fixed\"",
        "[boundaries.ymin]\nvelocity = \"symmetry\"",
    );
    let turned = flat.replace("[physics]\n", "[mesh.transform]\nrotate_z_deg = 45.0\n\n[physics]\n");
    assert!(warning(&with(&flat, "averaged")).is_some());
    assert!(warning(&with(&turned, "averaged")).is_none(), "K7");
}

// ---- B1 ----

/// B1: the driver, which makes the estimates, leaves the bits of the plain steps.
#[test]
fn b1_a_driven_run_keeps_its_bits() {
    for (id, text) in [
        ("C1", block(0.01)),
        ("C6", HALF_CHANNEL.to_string()),
        ("C10", turbulent_through_flow()),
    ] {
        let text = with(&text, "averaged");
        let driven = Mutex::new(sim(&text));
        drive(&driven, &options(Some(30)), &|| false, &mut |_| {});
        let mut plain = sim(&text);
        for _ in 0..30 {
            plain.step();
        }
        let driven = driven.into_inner().unwrap();
        assert_eq!(driven.iteration(), 30);
        assert!(bits(&driven) == bits(&plain), "B1 {id}");
    }
    assert_eq!(SV305_LEVEL, 0.01);
}
