//! F-1262 (ADR 1304): with BDF2 on the sliding sector a uniform decaying k and omega stays uniform. Checks U1, U2 (the decaying
//! free stream US of ADR 1302), C (the k flux over the interface with BDF2) and D (a record of hashes). The cases are those of
//! `sst_true_seams_f1252.rs`. Limits as registered in ADR 1304 before the registered run; each test prints its numbers and
//! `met` or `MISSED` before its assertion.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::ZeroGradient;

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

/// BDF2 on both kinds of run.
fn bdf2(s: &mut Simulation, sliding: bool) {
    if sliding {
        s.set_sliding_time_scheme(TimeScheme::Bdf2).unwrap();
    } else {
        s.pimple_solver_mut().unwrap().settings.time_scheme = TimeScheme::Bdf2;
    }
}

#[test]
fn u_free_stream_with_bdf2() {
    let mut s = free(&stream(&turning(20.0)), true);
    let mut f = free(&stream(""), true);
    bdf2(&mut s, true);
    bdf2(&mut f, false);
    let (mut us, mut apart, mut images) = (0.0, 0.0, 0.0f64);
    for _ in 0..30 {
        step(&mut s);
        step(&mut f);
        images = images.max(last(&s, "sliding_image"));
        for q in ["k", "omega"] {
            worst(&mut us, spread(&s, q));
            worst(&mut apart, relative(&s.field(q).unwrap(), &f.field(q).unwrap()));
        }
    }
    assert_eq!(images, 1.0, "no re-imaging step");
    let k = s.field("k").unwrap()[0];
    assert!(k < 0.99, "k does not decay: {k}");
    let ok = met("U1", us <= 1e-10, format!("spread sliding {us:.2e} (1e-10)"))
        & met(
            "U2",
            apart <= 1e-12,
            format!("sliding against frozen {apart:.2e} (1e-12)"),
        );
    assert!(ok);
}

#[test]
fn c_k_flux_over_the_interface() {
    let mut s = sim(&flow(&turning(1.0), "automatic", PIMPLE_2));
    option(&mut s, "periodic_partner", "new_level");
    bdf2(&mut s, true);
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
fn hash(sliding: &str, three_level: bool) -> u64 {
    let mut s = sim(&flow(sliding, "automatic", PIMPLE_2));
    if three_level {
        bdf2(&mut s, !sliding.is_empty());
    }
    (0..10).for_each(|_| step(&mut s));
    let u: Vec<f64> = s.velocity().values.iter().flatten().copied().collect();
    let [p, k, omega] = ["p", "k", "omega"].map(|q| s.field(q).unwrap());
    (u.iter().chain(&p).chain(s.flux()).chain(&k).chain(&omega)).fold(0xcbf2_9ce4_8422_2325, |h, x| {
        (h ^ x.to_bits()).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// Prints the hashes; run by hand on this program and on the one before F-1262.
#[test]
#[ignore = "record D of ADR 1304: compared with the program of aa1cd0031"]
fn d_hashes() {
    for (name, sliding) in [("sliding", turning(1.0)), ("frozen", String::new())] {
        println!("D Euler {name}: {:016x}", hash(&sliding, false));
        println!("D BDF2 {name}: {:016x}", hash(&sliding, true));
    }
}
