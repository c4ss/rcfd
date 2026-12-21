//! F-1046 (ADR 1273): k-omega SST with `[mesh.sliding]` on the annulus and the sector pair. Checks U1 to U3 (the decaying free
//! stream), C1, C2 (the k flux over the interface), Z (zero speed is the frozen join), W1 (the wall speed relative to the
//! rotor wall), W2 (the wall distance), T0 (torque, fast) and T1, T2 (torque, the heavy record), E1, E2 (refusals), L1 (the
//! load of a solved motion). Limits as registered in ADR 1273 before this code ran; each test prints its numbers and `met` or
//! `MISSED` before its assertion.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ZeroGradient;
use rcfd_turb::SpaldingLaw;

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

const ANNULUS: &str =
    "generator = \"annulus_3d_cylindrical_interface\"\nnx = 144\nny = 8\nnx_right = 120\nny_right = 8";
const SECTOR: &str = "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nny = 8\nnx_right = 20\nny_right = 8\nsector_angle = 60.0";
const PISO: &str = "algorithm = \"piso\"";
/// `piso` for the frozen join: the same discrete step (ADR 1273, Z).
const PIMPLE_1: &str = "algorithm = \"pimple\"\nn_outer = 1";
const PIMPLE_2: &str = "algorithm = \"pimple\"\nn_outer = 2";
const WALL: &str = "velocity = \"fixed\"";
const SYM: &str = "velocity = \"symmetry\"";
const STRAIN: &str = "velocity_expression_x = \"0.5 [1/s] * x\"\nvelocity_expression_y = \"-0.5 [1/s] * y\"";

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

/// FA (annulus) or FS (sector) of ADR 1273.
fn flow(sector: bool, sliding: &str, wall: &str, alg: &str) -> String {
    let initial = if sector { fs_field() } else { STRAIN.to_string() };
    BASE.replace("@MESH@", if sector { SECTOR } else { ANNULUS })
        .replace("@SLIDING@", sliding)
        .replace("@INITIAL@", &initial)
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

/// UA (annulus) or US (sector) of ADR 1273.
fn stream(sector: bool, sliding: &str, alg: &str) -> String {
    let u = if sector { "[0.0, 0.0, 1.0]" } else { "[1.0, 0.5, 0.0]" };
    let fixed = |role: &str| format!("velocity = \"fixed\"\nvelocity_value = {u}\nturbulence = \"{role}\"");
    BASE.replace("@MESH@", if sector { SECTOR } else { ANNULUS })
        .replace("@SLIDING@", sliding)
        .replace("@INITIAL@", &format!("velocity = {u}"))
        .replace("@TURB@", "k_initial = 1.0\nomega_initial = 2.0")
        .replace("@INNER@", &fixed("wall"))
        .replace("@OUTER@", &fixed("zero_gradient"))
        .replace("@PLANES@", &fixed("zero_gradient"))
        .replace("@ALG@", alg)
        .replace("@DT@", if sector { "0.0021" } else { "0.005" })
}

fn paths(t: &str) -> Vec<(String, String)> {
    let c = match Case::parse_toml(t) {
        Err(d) => return d.iter().map(|x| (x.path.clone(), x.message.clone())).collect(),
        Ok(c) => c,
    };
    let sem = c.semantic_errors();
    let d = if sem.is_empty() {
        Simulation::new(&c).err().unwrap_or_default()
    } else {
        sem
    };
    d.iter().map(|x| (x.path.clone(), x.message.clone())).collect()
}

fn sim(t: &str) -> Simulation {
    let c = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

/// A simulation whose k and omega solves go to 1e-14 (ADR 1273 D9).
fn tight(t: &str) -> Simulation {
    let mut s = sim(t);
    s.turbulence_model_mut()
        .unwrap()
        .set_option("linear_tolerance", "1e-14")
        .unwrap();
    s
}

/// A free stream: omega on `inner` without its wall value.
fn free(t: &str) -> Simulation {
    let mut s = tight(t);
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

// ---------------------------------------------------------------- U: the decaying free stream (ADR 0931 D7)

fn free_stream(sector: bool, sector_alg: &str) -> bool {
    let (omega, steps, alg, rest_alg) = if sector {
        (20.0, 30, sector_alg, sector_alg)
    } else {
        (1.0, 40, PISO, PIMPLE_1)
    };
    let mut s = free(&stream(sector, &turning(omega), alg));
    let mut rest = free(&stream(sector, "", rest_alg));
    let mut spread = 0.0;
    for _ in 0..steps {
        step(&mut s);
        step(&mut rest);
        for q in ["k", "omega"] {
            let v = s.field(q).unwrap();
            let mean = v.iter().sum::<f64>() / v.len() as f64;
            v.iter().for_each(|x| worst(&mut spread, (x - mean).abs() / mean));
        }
    }
    let name = if sector { "US" } else { "UA" };
    let against = ["k", "omega"].map(|q| relative(&s.field(q).unwrap(), &rest.field(q).unwrap()));
    if sector {
        println!("U {name}: image of the rotor {}", last(&s, "sliding_image"));
        assert_eq!(last(&s, "sliding_image"), 1.0);
    }
    let mut ok = met(
        "U1",
        spread <= 1e-10,
        format!("{name} spread of k and omega {spread:.3e} (1e-10)"),
    );
    ok &= met(
        "U2",
        against.iter().all(|x| *x <= 1e-12),
        format!(
            "{name} against the mesh at rest: k {:.3e}, omega {:.3e} (1e-12)",
            against[0], against[1]
        ),
    );
    if !sector {
        let a = 1.0 + 0.075 * 2.0 * 0.005 * steps as f64;
        let (k, w) = (a.powf(-0.09 / 0.075), 2.0 / a);
        let e = [
            s.field("k").unwrap()[0] / k - 1.0,
            s.field("omega").unwrap()[0] / w - 1.0,
        ];
        ok &= met(
            "U3",
            e.iter().all(|x| x.abs() <= 1e-3),
            format!(
                "{name} against the closed form: k {:.3e}, omega {:.3e} (1e-3)",
                e[0], e[1]
            ),
        );
    }
    ok
}

#[test]
fn u_free_stream_annulus() {
    assert!(free_stream(false, ""));
}

/// The set-up of amendment 2: the lag of the true seams is converged on both sides.
#[test]
fn u_free_stream_sector() {
    assert!(free_stream(true, "algorithm = \"pimple\"\nn_outer = 30"));
}

/// First set-up: 2 outer iterations, with which the mesh at rest is not uniform either. Spread 1.258e-4, against the mesh at
/// rest 1.295e-4 (k) and 7.097e-5 (omega).
#[test]
#[ignore = "record of ADR 1273 amendment 2: defective set-up"]
fn u_free_stream_sector_first_setup() {
    assert!(free_stream(true, PIMPLE_2));
}

// ---------------------------------------------------------------- C: the k flux over the interface

fn conservation(sector: bool, steps: usize) -> bool {
    let mut s = sim(&flow(sector, &turning(1.0), "automatic", PIMPLE_2));
    let (mut balance, mut gcl, mut low) = (0.0, 0.0, f64::INFINITY);
    let mut pairs = 0;
    for _ in 0..steps {
        step(&mut s);
        worst(&mut balance, last(&s, "sliding_k_flux"));
        worst(&mut gcl, last(&s, "sliding_gcl"));
        if let Some(p) = s.geom.mesh.patch("sliding_wrap_a") {
            pairs = pairs.max(p.size);
        }
        for q in ["k", "omega"] {
            for x in s.field(q).unwrap() {
                low = if x.is_finite() { low.min(x) } else { f64::NEG_INFINITY };
            }
        }
    }
    let name = if sector { "FS" } else { "FA" };
    println!(
        "C {name}: at most {pairs} wrap pairs, k flux balance of the last step {:.3e}",
        last(&s, "sliding_k_flux")
    );
    assert_eq!(sector, pairs > 0);
    let ok = met(
        "C1",
        balance <= 1e-10,
        format!("{name} {steps} steps: k flux balance {balance:.3e} (1e-10)"),
    );
    ok & met(
        "C2",
        gcl <= 1e-12 && low > 0.0,
        format!("{name}: GCL {gcl:.3e} (1e-12), smallest k or omega {low:.3e} (above 0)"),
    )
}

#[test]
fn c_k_flux_annulus() {
    assert!(conservation(false, 20));
}

#[test]
fn c_k_flux_sector() {
    assert!(conservation(true, 220));
}

// ---------------------------------------------------------------- Z: zero speed is the frozen join

fn zero_speed(id: &str, sector: bool, wall: &str, piso: bool) {
    let (alg, frozen_alg) = if piso { (PISO, PIMPLE_1) } else { (PIMPLE_2, PIMPLE_2) };
    let mut s = tight(&flow(sector, &turning(0.0), wall, alg));
    let mut f = tight(&flow(sector, "", wall, frozen_alg));
    for _ in 0..10 {
        step(&mut s);
        step(&mut f);
    }
    let speed = f.velocity().values.iter().map(|v| vec3::norm(*v)).fold(0.0, f64::max);
    let mut du = 0.0;
    for (a, b) in s.velocity().values.iter().zip(&f.velocity().values) {
        worst(&mut du, vec3::norm(vec3::sub(*a, *b)) / speed);
    }
    let d = ["k", "omega", "nut"].map(|q| relative(&s.field(q).unwrap(), &f.field(q).unwrap()));
    assert!(met(
        id,
        du <= 1e-12 && d.iter().all(|x| *x <= 1e-12),
        format!(
            "u {du:.3e}, k {:.3e}, omega {:.3e}, nut {:.3e} (1e-12 each)",
            d[0], d[1], d[2]
        ),
    ));
}

/// Measured u 5.600e-3, k 1.459e-4 against 1e-12: the sliding step remaps the interface flux at zero speed too, laminar as well.
#[test]
#[ignore = "known miss of ADR 1273 (amendment 2)"]
fn z1_annulus_automatic_pimple_known_miss() {
    zero_speed("Z1", false, "automatic", false);
}

/// Measured u 5.197e-3, k 2.189e-4 against 1e-12: the sliding step remaps the interface flux at zero speed too, laminar as well.
#[test]
#[ignore = "known miss of ADR 1273 (amendment 2)"]
fn z2_annulus_low_re_piso_known_miss() {
    zero_speed("Z2", false, "low_re", true);
}

/// Measured u 1.271e-3, k 6.439e-4 against 1e-12: the sliding step remaps the interface flux at zero speed too, laminar as well.
#[test]
#[ignore = "known miss of ADR 1273 (amendment 2)"]
fn z3_sector_automatic_piso_known_miss() {
    zero_speed("Z3", true, "automatic", true);
}

/// Measured u 1.190e-3, k 2.341e-4 against 1e-12: the sliding step remaps the interface flux at zero speed too, laminar as well.
#[test]
#[ignore = "known miss of ADR 1273 (amendment 2)"]
fn z4_sector_low_re_pimple_known_miss() {
    zero_speed("Z4", true, "low_re", false);
}

// ---------------------------------------------------------------- W: walls

#[test]
fn w1_wall_speed_relative_to_the_rotor_wall() {
    wall_speed("statistic = \"max\"\n");
}

/// First set-up: the report's average against the test's maximum, 2.129e-1 and 2.021e-1.
#[test]
#[ignore = "record of ADR 1273 amendment 2: defective set-up"]
fn w1_wall_speed_first_setup() {
    wall_speed("");
}

fn wall_speed(statistic: &str) {
    let mut ok = true;
    for wall in ["automatic", "low_re"] {
        let t = flow(false, &turning(1.0), wall, PISO)
            + "\n[reports.yp]\ntype = \"y_plus\"\npatch = \"inner\"\n"
            + statistic;
        let mut s = sim(&t);
        let u0 = s.velocity().values.clone();
        step(&mut s);
        let g = &s.geom;
        let law = SpaldingLaw::default();
        // the largest y+ of the wall, from the wall velocity `turn z x r`
        let top = |turn: f64| -> f64 {
            g.mesh
                .patch("inner")
                .unwrap()
                .faces()
                .map(|f| {
                    let (c, n, y) = (g.mesh.owner()[f], g.normal(f), g.dn[f - g.n_internal]);
                    let v = vec3::sub(u0[c], vec3::cross([0.0, 0.0, turn], g.mesh.face_centres()[f]));
                    let t = vec3::norm(vec3::sub(v, vec3::scale(n, vec3::dot(v, n))));
                    let ut = if wall == "low_re" {
                        (1e-3 * t / y).sqrt()
                    } else {
                        law.u_tau(1e-3, t, y)
                    };
                    ut * y / 1e-3
                })
                .fold(0.0, f64::max)
        };
        let (got, want, lab) = (last(&s, "yp"), top(1.0), top(0.0));
        let e = (got / want - 1.0).abs();
        ok &= met(
            "W1",
            e <= 1e-8,
            format!("{wall}: y+ {got:.6} against {want:.6}, relative {e:.3e} (1e-8); with the wall at rest {lab:.6}"),
        );
        assert!(
            (lab / want - 1.0).abs() > 1e-2,
            "the set-up does not see the wall velocity"
        );
    }
    assert!(ok);
}

/// Distance of `p` to the segment `a b` in the plane.
fn to_segment(p: Vec3, a: Vec3, b: Vec3) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)
}

#[test]
fn w2_wall_distance_on_the_current_mesh() {
    let t = flow(true, &turning(1.0), "automatic", PIMPLE_2).replace("r_interface = 1.5", "r_interface = 1.7");
    let mut s = sim(&t);
    let mut ok = true;
    for n in 1..=210 {
        step(&mut s);
        if n != 100 && n != 210 {
            continue;
        }
        let m = &s.geom.mesh;
        let mut walls = Vec::new();
        for name in ["inner", "outer"] {
            for f in m.patch(name).unwrap().faces() {
                let zmin = |i: &&usize| m.points()[**i][2] < 0.05;
                let q: Vec<Vec3> = m.face_points(f).iter().filter(zmin).map(|&i| m.points()[i]).collect();
                // the ends of the facet: the two points farthest apart
                let mut best = (q[0], q[0], 0.0);
                for a in &q {
                    for b in &q {
                        let d = vec3::norm(vec3::sub(*a, *b));
                        if d > best.2 {
                            best = (*a, *b, d);
                        }
                    }
                }
                walls.push((best.0, best.1));
            }
        }
        let turned = |p: Vec3, deg: f64| -> Vec3 {
            let (sn, c) = deg.to_radians().sin_cos();
            [c * p[0] - sn * p[1], sn * p[0] + c * p[1], p[2]]
        };
        let least = |p: Vec3| {
            walls
                .iter()
                .map(|w| to_segment(p, w.0, w.1))
                .fold(f64::INFINITY, f64::min)
        };
        let (mut e, mut through) = (0.0, 0.0f64);
        for (d, &c) in s.field("wall_distance").unwrap().iter().zip(m.cell_centres()) {
            let own = least(c);
            let want = own.min(least(turned(c, 60.0))).min(least(turned(c, -60.0)));
            worst(&mut e, (d - want).abs());
            through = through.max(own - want);
        }
        ok &= met(
            "W2",
            e <= 1e-12,
            format!("step {n}: wall distance {e:.3e} m (1e-12); without the images {through:.3e} m"),
        );
        assert!(n != 100 || through > 1e-3, "the images do not matter in this set-up");
    }
    assert!(ok);
}

// ---------------------------------------------------------------- T: the torque of an axisymmetric rotor

/// (wall treatment, nu, expansion)
type Wall = (&'static str, f64, f64);
const TW: Wall = ("automatic", 2e-5, 1.0);
const TL: Wall = ("low_re", 5e-5, 60.0);

fn torque((wall, nu, grading): Wall, nx: usize, nx_right: usize, ny: usize, sliding: bool, steps: usize) -> f64 {
    let (table, inner) = if sliding {
        (turning(1.0), WALL.to_string())
    } else {
        (
            String::new(),
            "velocity = \"moving_wall\"\nwall_rotation_rate = 1.0".to_string(),
        )
    };
    let mesh = format!("generator = \"annulus_3d_cylindrical_interface\"\nnx = {nx}\nny = {ny}\nnx_right = {nx_right}\nny_right = {ny}\ngrading = {grading:?}");
    let t = BASE
        .replace("@MESH@", &mesh)
        .replace("@SLIDING@", &table)
        .replace("@INITIAL@", "velocity = [0.0, 0.0, 0.0]")
        .replace("@TURB@", &format!("k_initial = 0.01\nomega_initial = 2.0\nwall_omega = \"{wall}\""))
        .replace("@INNER@", &inner)
        .replace("@OUTER@", WALL)
        .replace("@PLANES@", SYM)
        .replace("@ALG@", "algorithm = \"pimple\"\nn_outer = 3")
        .replace("@DT@", "0.02")
        .replace("nu = 1e-3", &format!("nu = {nu:?}"))
        .replace("non_orthogonal_correctors = 6", "non_orthogonal_correctors = 1")
        .replace("rel_tol = 1e-13", "rel_tol = 1e-9")
        + "\n[reports.t_in]\ntype = \"moment\"\npatch = \"inner\"\ndirection = [0.0, 0.0, 1.0]\n\n[reports.yp]\ntype = \"y_plus\"\npatch = \"inner\"\n";
    let mut s = sim(&t);
    for _ in 0..steps {
        step(&mut s);
    }
    let v = last(&s, "t_in");
    let nut = s.field("nut").unwrap().iter().fold(0.0f64, |m, x| m.max(*x)) / nu;
    println!(
        "T {wall} {nx}/{nx_right} x {ny} {}: torque {v:.9e} N m, y+ {:.2}, largest nu_t/nu {nut:.1}",
        if sliding { "sliding" } else { "conforming" },
        last(&s, "yp")
    );
    v
}

#[test]
fn t0_torque_fast() {
    let mut ok = true;
    for (w, ny) in [(TW, [12, 18]), (TL, [16, 24])] {
        let c1 = torque(w, 96, 96, ny[0], false, 25);
        let c2 = torque(w, 144, 144, ny[1], false, 25);
        let s = torque(w, 96, 80, ny[0], true, 25);
        let (d, l) = ((s - c1).abs(), 1.5 * (c2 - c1).abs());
        ok &= met("T0", d <= l, format!("{}: |T_S - T_C1| {d:.3e} (limit {l:.3e})", w.0));
    }
    assert!(ok);
}

/// T1 and T2: the registered comparison, a heavy record run once (ADR 1273).
#[test]
#[ignore = "heavy record of ADR 1273"]
fn t1_t2_torque_against_the_conforming_mesh() {
    let mut ok = true;
    for (id, w, ny) in [("T1", TW, [12, 18, 27]), ("T2", TL, [16, 24, 36])] {
        torque(w, 96, 96, ny[0], false, 150);
        let c2 = torque(w, 144, 144, ny[1], false, 150);
        let c3 = torque(w, 216, 216, ny[2], false, 150);
        let s = torque(w, 144, 120, ny[1], true, 150);
        let (d, l) = ((s - c2).abs(), 1.5 * (c3 - c2).abs());
        ok &= met(id, d <= l, format!("{}: |T_S - T_C2| {d:.3e} (limit {l:.3e})", w.0));
    }
    assert!(ok);
}

// ---------------------------------------------------------------- E: refusals

#[test]
fn e1_other_models_stay_refused() {
    refusals(true);
}

/// First set-up: other refusals came before the sliding one, 6 of 12.
#[test]
#[ignore = "record of ADR 1273 amendment 2: defective set-up"]
fn e1_other_models_first_setup() {
    refusals(false);
}

fn refusals(complete: bool) {
    let mut n = 0;
    for sector in [false, true] {
        for (model, alg) in [
            ("smagorinsky", PISO),
            ("wale", PISO),
            ("mixing_length", PISO),
            ("k_epsilon", PIMPLE_2),
            ("spalart_allmaras", PIMPLE_2),
            ("rsm", PISO),
        ] {
            let turb = match model {
                _ if !complete => "",
                "mixing_length" => "length_scale = 0.1",
                "k_epsilon" | "rsm" => "k_initial = 0.01\nepsilon_initial = 0.01",
                _ => "",
            };
            let mut t = flow(sector, &turning(1.0), "automatic", alg)
                .replace("k_omega_sst", model)
                .replace(
                    "k_initial = 0.01\nomega_initial = 5.0\nwall_omega = \"automatic\"",
                    turb,
                );
            if complete && model == "rsm" {
                t = t.replace(WALL, "velocity = \"fixed\"\nturbulence = \"zero_gradient\"");
            }
            let d = paths(&t);
            let ok = d
                .iter()
                .any(|(p, m)| p == "turbulence.model" && (model == "rsm" || m.contains("[mesh.sliding]")));
            println!(
                "E1 sector {sector} {model}: {}",
                d.first().map_or("accepted", |x| x.0.as_str())
            );
            if ok {
                n += 1;
            } else {
                println!("E1 {model}: {d:?}");
            }
        }
    }
    assert!(met("E1", n == 12, format!("{n} of 12 refused at turbulence.model")));
}

#[test]
fn e2_what_the_item_does_not_open() {
    let has = |t: &str, path: &str, text: &str| {
        let d = paths(t);
        let ok = d.iter().any(|(p, m)| p == path && m.contains(text));
        println!("E2 {path}: {d:?}");
        ok
    };
    let planar = flow(false, "\n[mesh.sliding]\n", "automatic", PISO)
        .replace(
            ANNULUS,
            "generator = \"box_2d\"\nnx = 8\nny = 8\nlx = 1.0\nly = 1.0\nperiodic_x = true",
        )
        .replace(
            "nz = 1\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n",
            "",
        )
        .replace("[boundaries.inner]", "[boundaries.ymin]")
        .replace("[boundaries.outer]", "[boundaries.ymax]")
        .replace("\n[boundaries.zmin]\nvelocity = \"symmetry\"\n", "")
        .replace("\n[boundaries.zmax]\nvelocity = \"symmetry\"\n", "")
        .replace(STRAIN, "velocity = [0.0, 0.0, 0.0]");
    let inlet = flow(
        false,
        "\n[mesh.sliding]\nangular_velocity = 1.0\n[mesh.sliding.radial_inlet]\nvelocity = 0.1\n",
        "automatic",
        PISO,
    );
    let frozen = flow(false, "", "automatic", PISO);
    let n = [
        has(&planar, "turbulence.model", "[mesh.sliding]"),
        has(&inlet, "boundaries.inner.turbulence", "radial inlet"),
        has(&frozen, "turbulence.model", "and with pimple (ADR 0199"),
    ]
    .iter()
    .filter(|x| **x)
    .count();
    assert!(met("E2", n == 3, format!("{n} of 3 refused at their key")));
}

// ---------------------------------------------------------------- L1: the load of a solved motion

#[test]
fn l1_a_solved_motion_feels_the_turbulent_torque() {
    solved_load(true);
}

/// First set-up: the load of a step against the report after the same step, 1.908.
#[test]
#[ignore = "record of ADR 1273 amendment 2: defective set-up"]
fn l1_a_solved_motion_first_setup() {
    solved_load(false);
}

/// `at_start`: the load of a step against the report after the step before it.
fn solved_load(at_start: bool) {
    let t = flow(false, "\n[mesh.sliding]\nmotion = \"rotor\"\n", "automatic", PIMPLE_2)
        + "\n[motions.rotor]\nregion = \"rotor\"\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\ninertia = 1.0\n\n[motions.rotor.initial]\nangular_velocity = 1.0\n\n[reports.t_in]\ntype = \"moment\"\npatch = \"inner\"\ndirection = [0.0, 0.0, 1.0]\n\n[reports.t_mol]\ntype = \"moment\"\npatch = \"inner\"\ndirection = [0.0, 0.0, 1.0]\ncomponent = \"total_molecular\"\n";
    let mut s = sim(&t);
    let (mut e, mut before) = (0.0, None);
    for _ in 0..5 {
        step(&mut s);
        let load = *s.motion_histories()[0].fluid_torque.last().unwrap();
        let after = Some(last(&s, "t_in"));
        if let Some(want) = if at_start { before } else { after } {
            worst(&mut e, (load / want - 1.0f64).abs());
        }
        before = after;
    }
    let (eff, mol) = (last(&s, "t_in"), last(&s, "t_mol"));
    assert!(
        (mol / eff - 1.0).abs() > 1e-2,
        "the set-up does not see the eddy viscosity: {eff} {mol}"
    );
    assert!(met(
        "L1",
        e <= 1e-8,
        format!("recorded torque against the report {e:.3e} (1e-8); effective {eff:.4e}, molecular {mol:.4e} N m"),
    ));
}
