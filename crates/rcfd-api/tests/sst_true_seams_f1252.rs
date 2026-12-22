//! F-1252 (ADR 1302): `periodic_partner = new_level` of k-omega SST on the sector pair, sliding and frozen. Checks U1 to U4 (the
//! decaying free stream with 2 outer iterations), Z1, Z2 (zero speed is the frozen join), C (the k flux over the interface), D1,
//! D2 (default bits) and P (a record of the cost). The cases are those of ADR 1273 (`sliding_sst_f1046.rs`). Limits as registered
//! in ADR 1302 before this code ran; each test prints its numbers and `met` or `MISSED` before its assertion.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::ZeroGradient;
use std::time::Instant;

const BASE: &str = r#"[mesh]
@MESH@
nz = 1
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1
@SLIDING@
[physics]
nu = 1e-3

[initial]
@INITIAL@

[turbulence]
model = "k_omega_sst"
@TURB@

[boundaries.inner]
@INNER@

[boundaries.outer]
@OUTER@

[boundaries.zmin]
@PLANES@

[boundaries.zmax]
@PLANES@

[solver]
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
"#;

const SECTOR: &str = "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nny = 8\nnx_right = 20\nny_right = 8\nsector_angle = 60.0";
const PISO: &str = "algorithm = \"piso\"";
/// `piso` for the frozen join: the same discrete step (ADR 1273, Z).
const PIMPLE_1: &str = "algorithm = \"pimple\"\nn_outer = 1";
const PIMPLE_2: &str = "algorithm = \"pimple\"\nn_outer = 2";
const WALL: &str = "velocity = \"fixed\"";
const SYM: &str = "velocity = \"symmetry\"";
fn turning(omega: f64) -> String {
    format!("\n[mesh.sliding]\nangular_velocity = {omega:?}\n")
}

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

/// FS of ADR 1273.
fn flow(sliding: &str, wall: &str, alg: &str) -> String {
    BASE.replace("@MESH@", SECTOR)
        .replace("@SLIDING@", sliding)
        .replace("@INITIAL@", &fs_field())
        .replace(
            "@TURB@",
            &format!("k_initial = 0.01\nomega_initial = 5.0\nwall_omega = \"{wall}\""),
        )
        .replace("@INNER@", WALL)
        .replace("@OUTER@", WALL)
        .replace("@PLANES@", SYM)
        .replace("@ALG@", alg)
        .replace("@DT@", "0.005")
}

const US_DT: f64 = 0.0021;

/// US of ADR 1273 with 2 outer iterations.
fn stream(sliding: &str) -> String {
    let u = "[0.0, 0.0, 1.0]";
    let fixed = |role: &str| format!("velocity = \"fixed\"\nvelocity_value = {u}\nturbulence = \"{role}\"");
    BASE.replace("@MESH@", SECTOR)
        .replace("@SLIDING@", sliding)
        .replace("@INITIAL@", &format!("velocity = {u}"))
        .replace("@TURB@", "k_initial = 1.0\nomega_initial = 2.0")
        .replace("@INNER@", &fixed("wall"))
        .replace("@OUTER@", &fixed("zero_gradient"))
        .replace("@PLANES@", &fixed("zero_gradient"))
        .replace("@ALG@", PIMPLE_2)
        .replace("@DT@", &US_DT.to_string())
}

fn sim(t: &str) -> Simulation {
    let c = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn option(s: &mut Simulation, name: &str, value: &str) {
    s.turbulence_model_mut().unwrap().set_option(name, value).unwrap();
}

/// A simulation whose k and omega solves go to 1e-14 (ADR 1273 D9).
fn tight(t: &str, new_level: bool) -> Simulation {
    let mut s = sim(t);
    option(&mut s, "linear_tolerance", "1e-14");
    if new_level {
        option(&mut s, "periodic_partner", "new_level");
    }
    s
}

/// A free stream: k and omega on `inner` without their wall values.
fn free(t: &str, new_level: bool) -> Simulation {
    let mut s = tight(t, new_level);
    let g = s.geom.clone();
    let m = s.turbulence_model_mut().unwrap();
    for q in ["k", "omega"] {
        m.scalar_mut(q)
            .unwrap()
            .set_bc(&g, "inner", Box::new(ZeroGradient))
            .unwrap();
    }
    s
}

fn step(s: &mut Simulation) {
    s.step();
    assert!(s.failure().is_none(), "{:?}", s.failure());
}

fn last(s: &Simulation, name: &str) -> f64 {
    *s.monitors
        .get(name)
        .unwrap_or_else(|| panic!("no monitor {name}"))
        .y
        .last()
        .unwrap()
}

/// NaN counts as infinite.
fn worst(m: &mut f64, x: f64) {
    *m = if x.is_nan() { f64::INFINITY } else { m.max(x) };
}

fn relative(a: &[f64], b: &[f64]) -> f64 {
    let top = b.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let mut w = 0.0;
    a.iter().zip(b).for_each(|(x, y)| worst(&mut w, (x - y).abs() / top));
    w
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

/// The largest departure from the mean over the mean.
fn spread(s: &Simulation, q: &str) -> f64 {
    let v = s.field(q).unwrap();
    let mean = v.iter().sum::<f64>() / v.len() as f64;
    let mut w = 0.0;
    v.iter().for_each(|x| worst(&mut w, (x - mean).abs() / mean));
    w
}

// ---------------------------------------------------------------- U: the decaying free stream

/// `[k, omega]` of a uniform field after each step, by the sweeps of the model in one cell (the coefficients of F1 = 1).
fn one_cell(bdf2: bool, steps: usize, sweeps: usize) -> Vec<[f64; 2]> {
    let mut q = vec![[1.0, 2.0]];
    for n in 0..steps {
        let (c, rhs) = if bdf2 && n > 0 {
            (1.5, [0, 1].map(|i| 2.0 * q[n][i] - 0.5 * q[n - 1][i]))
        } else {
            (1.0, q[n])
        };
        let mut now = q[n];
        for _ in 0..sweeps {
            let w = now[1];
            now = [rhs[0] / (c + 0.09 * w * US_DT), rhs[1] / (c + 0.075 * w * US_DT)];
        }
        q.push(now);
    }
    q
}

/// U1 to U3 of one time scheme: whether the frozen sector meets its limits, and whether the sliding one does.
fn free_stream(bdf2: bool) -> [bool; 2] {
    let mut s = free(&stream(&turning(20.0)), true);
    let mut f = free(&stream(""), true);
    if bdf2 {
        s.set_sliding_time_scheme(TimeScheme::Bdf2).unwrap();
        f.pimple_solver_mut().unwrap().settings.time_scheme = TimeScheme::Bdf2;
    }
    let cell = one_cell(bdf2, 30, 2);
    let (mut us, mut uf, mut apart, mut exact, mut images) = (0.0, 0.0, 0.0, 0.0, 0.0f64);
    for want in &cell[1..] {
        step(&mut s);
        step(&mut f);
        images = images.max(last(&s, "sliding_image"));
        for (i, q) in ["k", "omega"].into_iter().enumerate() {
            worst(&mut us, spread(&s, q));
            worst(&mut uf, spread(&f, q));
            let v = f.field(q).unwrap();
            worst(&mut apart, relative(&s.field(q).unwrap(), &v));
            v.iter().for_each(|x| worst(&mut exact, (x / want[i] - 1.0).abs()));
        }
    }
    assert_eq!(images, 1.0, "no re-imaging step");
    let name = if bdf2 { "BDF2" } else { "Euler" };
    let sliding = met("U1", us <= 1e-10, format!("{name}: spread sliding {us:.2e} (1e-10)"))
        & met(
            "U2",
            apart <= 1e-12,
            format!("{name}: sliding against frozen {apart:.2e} (1e-12)"),
        );
    let frozen = met("U1", uf <= 1e-10, format!("{name}: spread frozen {uf:.2e} (1e-10)"))
        & met(
            "U3",
            exact <= 1e-12,
            format!("{name}: frozen against one cell {exact:.2e} (1e-12)"),
        );
    [frozen, sliding]
}

#[test]
fn u_free_stream_with_two_outer_iterations() {
    assert_eq!(free_stream(false), [true; 2]);
}

#[test]
fn u_bdf2_free_stream_on_the_frozen_sector() {
    assert!(free_stream(true)[0]);
}

/// Met since F-1262 (ADR 1304); its name is that of the record. Before, measured 2.98e-10 against 1e-10 (U1) and 1e-12 (U2). It is the same without the option and with 30 outer iterations: the
/// BDF2 sliding step takes its sources over a volume that is exact only for a k and omega linear in time (ADR 1286 D6).
#[test]
fn u_bdf2_free_stream_on_the_sliding_sector_known_miss() {
    assert!(free_stream(true)[1]);
}

#[test]
fn u4_without_the_option_the_stream_is_not_uniform() {
    let mut f = free(&stream(""), false);
    let mut w = 0.0;
    for _ in 0..30 {
        step(&mut f);
        worst(&mut w, spread(&f, "k"));
    }
    assert!(met("U4", w >= 1e-5, format!("spread of k {w:.2e} (at least 1e-5)")));
}

// ---------------------------------------------------------------- Z: zero speed is the frozen join

/// u, p, k, omega and nu_t of the sector at 0 rad/s against the frozen join after 10 steps.
fn zero_speed(wall: &str, piso: bool, keep: bool, new_level: bool) -> [f64; 5] {
    let (alg, frozen_alg) = if piso { (PISO, PIMPLE_1) } else { (PIMPLE_2, PIMPLE_2) };
    let mut s = tight(&flow(&turning(0.0), wall, alg), new_level);
    let mut f = tight(&flow("", wall, frozen_alg), new_level);
    if keep {
        s.set_sliding_keep_interface_flux(true).unwrap();
    }
    for _ in 0..10 {
        step(&mut s);
        step(&mut f);
    }
    let (mut du, mut top) = (0.0, 0.0);
    for (a, b) in s.velocity().values.iter().zip(&f.velocity().values) {
        worst(&mut du, vec3::norm(vec3::sub(*a, *b)));
        worst(&mut top, vec3::norm(*b));
    }
    let [p, k, omega, nut] = ["p", "k", "omega", "nut"].map(|q| relative(&s.field(q).unwrap(), &f.field(q).unwrap()));
    [du / top, p, k, omega, nut]
}

fn show(v: &[f64]) -> String {
    v.iter().map(|x| format!("{x:.3e}")).collect::<Vec<_>>().join(" ")
}

const Z: [(&str, &str, bool); 2] = [("Z3", "automatic", true), ("Z4", "low_re", false)];

#[test]
fn z1_kept_flux_at_rest_is_the_frozen_join() {
    let mut ok = true;
    for (id, wall, piso) in Z {
        let d = zero_speed(wall, piso, true, true);
        ok &= met(
            "Z1",
            d.iter().all(|x| *x <= 1e-12),
            format!("{id}: u, p, k, omega, nut {} (1e-12 each)", show(&d)),
        );
    }
    assert!(ok);
}

#[test]
fn z2_default_flux_is_as_close_as_without_the_option() {
    let mut ok = true;
    for (id, wall, piso) in Z {
        let on = zero_speed(wall, piso, false, true);
        let off = zero_speed(wall, piso, false, false);
        let ratio = [0, 2, 3, 4].map(|i| on[i] / off[i]);
        ok &= met(
            "Z2",
            ratio.iter().all(|x| *x <= 1.1),
            format!(
                "{id}: u, k, omega, nut with {}, without {} (p second), ratios {ratio:.4?} (1.1)",
                show(&on),
                show(&off)
            ),
        );
    }
    assert!(ok);
}

// ---------------------------------------------------------------- C, D, P: the flow FS

#[test]
fn c_k_flux_over_the_interface() {
    let mut s = sim(&flow(&turning(1.0), "automatic", PIMPLE_2));
    option(&mut s, "periodic_partner", "new_level");
    let (mut balance, mut low, mut pairs) = (0.0, f64::INFINITY, 0);
    for _ in 0..40 {
        step(&mut s);
        worst(&mut balance, last(&s, "sliding_k_flux"));
        pairs = pairs.max(s.sliding_wrap_pairs().map_or(0, <[_]>::len));
        for x in ["k", "omega"].iter().flat_map(|q| s.field(q).unwrap()) {
            low = if x.is_finite() { low.min(x) } else { f64::NEG_INFINITY };
        }
    }
    assert!(met(
        "C",
        balance <= 1e-10 && pairs > 0 && low > 0.0,
        format!("k flux balance {balance:.2e} (1e-10), at most {pairs} wrap pairs, smallest k or omega {low:.2e}"),
    ));
}

/// FNV-1a over the bits of u, p, flux, k and omega after 10 steps of FS.
fn hash(sliding: &str, lagged: bool) -> u64 {
    let mut s = sim(&flow(sliding, "automatic", PIMPLE_2));
    if lagged {
        option(&mut s, "periodic_partner", "lagged");
    }
    (0..10).for_each(|_| step(&mut s));
    let u: Vec<f64> = s.velocity().values.iter().flatten().copied().collect();
    let [p, k, omega] = ["p", "k", "omega"].map(|q| s.field(q).unwrap());
    (u.iter().chain(&p).chain(s.flux()).chain(&k).chain(&omega)).fold(0xcbf2_9ce4_8422_2325, |h, x| {
        (h ^ x.to_bits()).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[test]
fn d1_lagged_is_the_default() {
    let mut ok = true;
    for (name, sliding) in [("sliding", turning(1.0)), ("frozen", String::new())] {
        let (a, b) = (hash(&sliding, false), hash(&sliding, true));
        ok &= met("D1", a == b, format!("{name}: default {a:016x}, lagged {b:016x}"));
    }
    assert!(ok);
}

/// Prints the hashes of the default; run by hand on this program and on the one before F-1252.
#[test]
#[ignore = "record D2 of ADR 1302: compared with the program of 4e0ecdb68"]
fn d2_hashes_of_the_default() {
    println!("D2: sliding {:016x}", hash(&turning(1.0), false));
    println!("D2: frozen {:016x}", hash("", false));
}

#[test]
#[ignore = "record P of ADR 1302: a time"]
fn p_cost_of_a_step() {
    for round in 0..3 {
        for value in ["lagged", "new_level"] {
            let mut s = sim(&flow(&turning(1.0), "automatic", PIMPLE_2));
            option(&mut s, "periodic_partner", value);
            step(&mut s);
            let t = Instant::now();
            (0..20).for_each(|_| step(&mut s));
            let ms = t.elapsed().as_secs_f64() / 20.0 * 1e3;
            println!("P round {round}, {value}: {ms:.1} ms per step");
        }
    }
}
