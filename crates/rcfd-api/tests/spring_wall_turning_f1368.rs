//! F-1368 (ADR 1452): the mass-spring-damper wall on a moving mesh, from case files. O an oblique wave (the first transverse
//! mode of a duct) on a mesh that moves with the gas against the mesh at rest, C a turning mesh against a solver set up by
//! hand, V the set-up rule SV312 (a matched sponge layer that turns with the mesh). The tone fit and the comparison are
//! copies of `acoustic_keys_moving_mesh_f1354.rs`, the duct of `acoustic_boundary_keys_f330.rs`. Units: density, sound speed
//! and `rho c` of the gas at rest are 1. Limits are the registered ones of ADR 1452.

use rcfd_api::case::Case;
use rcfd_api::rules::{check_case, RuleDiagnostic, Severity};
use rcfd_api::sim::Simulation;
use rcfd_fv::compressible::{CompBc, CompSettings, CompressibleSolver, Gas, Prim};
use rcfd_fv::compressible_bc::{MsdWall, MsdWallFrame};
use rcfd_fv::FvGeometry;
use rcfd_mesh::motion::moved_mesh;
use serde_json::json;
use std::f64::consts::PI;
use std::path::PathBuf;
use std::sync::Arc;

const P0: f64 = 1.0 / 1.4;
const AMBIENT: &str = "compressible_bc = \"fixed\"\ndensity_value = 1.0\npressure_value = 0.7142857142857143\n";
const SLIP: &str = "compressible_bc = \"slip\"\n";

/// Wall M of ADR 0243 D8, resonance at `omega = 4 pi`.
fn wall_m() -> String {
    format!(
        "compressible_bc = \"mass_spring_damper\"\npressure_value = 0.7142857142857143\nwall_damping = 0.5\nwall_mass = {:?}\nwall_stiffness = {:?}\n",
        1.0 / PI,
        16.0 * PI
    )
}

fn from_file(name: &str, text: &str) -> Case {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1368_{name}"));
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("case.toml");
    std::fs::write(&f, text).unwrap();
    Case::load(&f).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn start(name: &str, text: &str) -> Simulation {
    Simulation::new(&from_file(name, text)).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn step(name: &str, s: &mut Simulation) {
    s.step();
    if let Some(r) = s.stop_reason() {
        assert!(!r.contains("failed"), "{name}: {r}");
    }
}

/// A complex number `(re, im)`.
type C = (f64, f64);

fn mul(a: C, b: C) -> C {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn div(a: C, b: C) -> C {
    let d = b.0 * b.0 + b.1 * b.1;
    ((a.0 * b.0 + a.1 * b.1) / d, (a.1 * b.0 - a.0 * b.1) / d)
}

/// (relative difference of the magnitude, difference of the phase on the circle in rad).
fn deviation(r: C, cf: C) -> (f64, f64) {
    let q = div(r, cf);
    ((q.0.hypot(q.1) - 1.0).abs(), q.1.atan2(q.0).abs())
}

/// Least-squares fit of `Re(P e^{i omega t}) + const` at several probes.
struct ToneFit {
    omega: f64,
    n: [[f64; 3]; 3],
    rhs: Vec<[f64; 3]>,
}

impl ToneFit {
    fn new(omega: f64, probes: usize) -> Self {
        Self {
            omega,
            n: [[0.0; 3]; 3],
            rhs: vec![[0.0; 3]; probes],
        }
    }

    fn add(&mut self, t: f64, q: impl Iterator<Item = f64>) {
        let b = [(self.omega * t).cos(), (self.omega * t).sin(), 1.0];
        for i in 0..3 {
            for j in 0..3 {
                self.n[i][j] += b[i] * b[j];
            }
        }
        for (r, q) in self.rhs.iter_mut().zip(q) {
            for i in 0..3 {
                r[i] += b[i] * q;
            }
        }
    }

    /// `P` of every probe.
    fn amplitudes(&self) -> Vec<C> {
        let det = |a: &[[f64; 3]; 3]| {
            a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1]) - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
                + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0])
        };
        let d = det(&self.n);
        self.rhs
            .iter()
            .map(|r| {
                let part = |col: usize| {
                    let mut a = self.n;
                    for i in 0..3 {
                        a[i][col] = r[i];
                    }
                    det(&a) / d
                };
                (part(0), -part(1))
            })
            .collect()
    }

    /// `B/A` of `P_j = A e^{i k s_j} + B e^{-i k s_j}` at the distances `s` from the wall (ADR 0243 DR7).
    fn reflection(&self, k: f64, s: &[f64]) -> C {
        let n = s.len() as f64;
        let (mut see, mut sfp, mut sep) = ((0.0, 0.0), (0.0, 0.0), (0.0, 0.0));
        for (&s, p) in s.iter().zip(self.amplitudes()) {
            let e = ((k * s).cos(), (k * s).sin());
            for (sum, x) in [
                (&mut see, mul(e, e)),
                (&mut sfp, mul((e.0, -e.1), p)),
                (&mut sep, mul(e, p)),
            ] {
                sum.0 += x.0;
                sum.1 += x.1;
            }
        }
        let (t, u) = (mul((see.0, -see.1), sep), mul(see, sfp));
        div((n * sep.0 - u.0, n * sep.1 - u.1), (n * sfp.0 - t.0, n * sfp.1 - t.1))
    }
}

/// `(Z cos - 1)/(Z cos + 1)` with the impedance `Z` of wall M (ADR 0233 DR2, ADR 0243 DR1).
fn wall_m_reflection(omega: f64, cos: f64) -> C {
    let (re, im) = (0.5 * cos, (omega / PI - 16.0 * PI / omega) * cos);
    div((re - 1.0, im), (re + 1.0, im))
}

/// Conserved variables over their ambient scales (1, `rho c`, the total energy at rest).
fn conserved(p: &Prim) -> [f64; 5] {
    let e = p.p / 0.4 + 0.5 * p.rho * (p.u[0] * p.u[0] + p.u[1] * p.u[1] + p.u[2] * p.u[2]);
    [p.rho, p.rho * p.u[0], p.rho * p.u[1], p.rho * p.u[2], e / (P0 / 0.4)]
}

/// The largest difference of two states.
fn difference(a: &[Prim], b: &[Prim]) -> f64 {
    a.iter()
        .zip(b)
        .flat_map(|(a, b)| conserved(a).into_iter().zip(conserved(b)).map(|(a, b)| (a - b).abs()))
        .fold(0.0, f64::max)
}

/// O, O2, On: set-up O30 of ADR 1429 on 512 x 40 cells, with mesh and gas moving at `v`; the reflection coefficient.
fn duct(name: &str, v: [f64; 2]) -> C {
    let (ny, h) = (40, 0.625);
    let k = 2.0 * PI / 0.625;
    let (kx, ky) = (k * (PI / 6.0).cos(), k / 2.0);
    let ramp = "pow(sin(pi / 2 * clamp((x / 1 [m] - 0.2) / 1.5, 0, 1)), 2) * pow(sin(pi / 2 * clamp((7.9 - x / 1 [m]) / 1.5, 0, 1)), 2)";
    let (ambient, wall, motion) = if v == [0.0; 2] {
        (AMBIENT.to_string(), wall_m(), String::new())
    } else {
        (
            format!("{AMBIENT}velocity_value = [{:?}, {:?}, 0.0]\n", v[0], v[1]),
            wall_m() + "wall_frame = \"mesh\"\n",
            format!(
                "[dynamic_mesh]\nenabled = true\ndeformation = \"rigid\"\ndisplacement_expression_x = \"{:?} [m/s] * t\"\ndisplacement_expression_y = \"{:?} [m/s] * t\"\n[dynamic_mesh.compressible]\ntime_step = \"mesh_speed\"\n",
                v[0], v[1]
            ),
        )
    };
    let text = format!(
        r#"
[mesh]
generator = "box_2d"
nx = 512
ny = {ny}
lx = 8.0
ly = {h:?}

[solver]
algorithm = "compressible"
end_time = 6.1

[compressible.initial]
mode = "expression"
density_expression = "1 [kg/m^3] * pow(ratio, 1 / 1.4)"
pressure_expression = "p0 * ratio"
velocity_expression_x = "{:?} [m/s] + {:?} [m/s] * 1e-4 / 1.4 * wave"
velocity_expression_y = "{:?} [m/s] + {:?} [m/s] * 1e-4 / 1.4 * {ramp} * sin({ky:?} * y / 1 [m]) * cos({kx:?} * x / 1 [m])"

[compressible.initial.left]
density = 1.0
pressure = 0.7142857142857143

[expressions.p0]
definition = "0.7142857142857143 [Pa]"
[expressions.ratio]
definition = "1 + 0.0001 * wave"
[expressions.wave]
definition = "{ramp} * cos({ky:?} * y / 1 [m]) * sin({kx:?} * x / 1 [m])"

[boundaries.xmin]
{ambient}
[boundaries.xmax]
{wall}
[boundaries.ymin]
{SLIP}
[boundaries.ymax]
{SLIP}
{motion}
"#,
        v[0],
        kx / k,
        v[1],
        ky / k
    );
    let mut s = start(name, &text);
    // per column of cells near the wall: distance, cells with their weight cos(ky y)
    type Column = (f64, Vec<(usize, f64)>);
    let columns: Vec<Column> = {
        let mut by_x: std::collections::BTreeMap<i64, Column> = Default::default();
        for (c, x) in s.geom.mesh.cell_centres().iter().enumerate() {
            let d = 8.0 - x[0];
            if (0.1..=0.6).contains(&d) {
                let e = by_x.entry((d * 1e6).round() as i64).or_insert((d, Vec::new()));
                e.1.push((c, (ky * x[1]).cos()));
            }
        }
        by_x.into_values().collect()
    };
    assert!(
        columns.len() == 32 && columns.iter().all(|c| c.1.len() == ny),
        "{}",
        columns.len()
    );
    let mut fit = ToneFit::new(k, columns.len());
    while !s.is_done() {
        step(name, &mut s);
        if s.time() >= 4.85 {
            let p = &s.pressure().values;
            fit.add(
                s.time(),
                columns
                    .iter()
                    .map(|(_, cells)| cells.iter().map(|&(c, w)| w * (p[c] - P0)).sum::<f64>()),
            );
        }
    }
    let dist: Vec<f64> = columns.iter().map(|c| c.0).collect();
    let r = fit.reflection(kx, &dist);
    let d = deviation(r, wall_m_reflection(k, (PI / 6.0).cos()));
    println!(
        "O2 {name}: |R| = {:.6} (0.783381), phase {:+.6} (-1.092212); deviation {:.3e} (<= 5e-2), {:.3e} rad (<= 5e-2)",
        r.0.hypot(r.1),
        r.1.atan2(r.0),
        d.0,
        d.1
    );
    assert!(d.0 <= 5e-2 && d.1 <= 5e-2, "O2 {name} {d:?}");
    r
}

#[test]
#[ignore = "heavy: two runs of 20480 cells, 3 min, release"]
fn o_oblique_wave_on_a_mesh_that_moves_with_the_gas() {
    let rest = duct("rest", [0.0; 2]);
    let moving = duct("moving", [0.1, 0.05]);
    let d = deviation(moving, rest);
    let normal = deviation(moving, wall_m_reflection(2.0 * PI / 0.625, 1.0));
    println!(
        "O: moving against rest {:.3e} (<= 1e-3), {:.3e} rad (<= 1e-3)",
        d.0, d.1
    );
    println!("On: against normal incidence {:.3e} rad (>= 0.1)", normal.1);
    assert!(d.0 <= 1e-3 && d.1 <= 1e-3, "O {d:?}");
    assert!(normal.1 >= 0.1, "On {normal:?}");
}

/// C: a turning mesh with a wall, the case against the library set up by hand.
#[test]
fn c_turning_case_is_the_solver_set_up_by_hand() {
    let text = format!(
        r#"
[mesh]
generator = "box_2d"
nx = 40
ny = 20
lx = 1.0
ly = 0.5
[solver]
algorithm = "compressible"
end_time = 100.0
[compressible.initial]
mode = "expression"
density_expression = "1 [kg/m^3] * pow(ratio, 1 / 1.4)"
pressure_expression = "0.7142857142857143 [Pa] * ratio"
[compressible.initial.left]
density = 1.0
pressure = 0.7142857142857143
[expressions.ratio]
definition = "1 + 0.01 * exp(-(pow(x - 0.75 [m], 2) + pow(y - 0.2 [m], 2)) / 0.01 [m^2])"
[boundaries.xmin]
{AMBIENT}
[boundaries.xmax]
{}wall_frame = "mesh"
[dynamic_mesh]
enabled = true
deformation = "rigid"
rotation_angle_expression = "0.4 * sin(t / 1 [s])"
"#,
        wall_m()
    );
    let mut s = start("C", &text);
    let mesh0 = s.geom.mesh.clone();
    let mut h = CompressibleSolver::new((*s.geom).clone(), Gas { gamma: 1.4 }, CompSettings::default(), |x| {
        let r = 1.0 + 1e-2 * (-((x[0] - 0.75).powi(2) + (x[1] - 0.2).powi(2)) / 0.01).exp();
        Prim {
            rho: r.powf(1.0 / 1.4),
            u: [0.0; 3],
            p: P0 * r,
        }
    })
    .unwrap();
    let ambient = Prim {
        rho: 1.0,
        u: [0.0; 3],
        p: P0,
    };
    h.set_bc("xmin", CompBc::Fixed(ambient)).unwrap();
    let wall = MsdWall {
        p: P0,
        r: 0.5,
        m: 1.0 / PI,
        k: 16.0 * PI,
    };
    h.set_msd_wall("xmax", Some(wall)).unwrap();
    h.set_msd_wall_frame(MsdWallFrame::AttachedToMesh);
    for _ in 0..100 {
        step("C", &mut s);
        let dt = h.max_dt();
        let (sin, cos) = (0.4 * (h.time + dt).sin()).sin_cos();
        let points = mesh0
            .points()
            .iter()
            .map(|p| [cos * p[0] - sin * p[1], sin * p[0] + cos * p[1], p[2]])
            .collect();
        let g = FvGeometry::new(Arc::new(moved_mesh(&mesh0, points).unwrap())).unwrap();
        if h.msd_start_open() {
            // the start of a case since F-1378 (ADR 1469 DR2)
            let (sin, cos) = (0.4 * (0.5 * dt).sin()).sin_cos();
            let points = mesh0
                .points()
                .iter()
                .map(|p| [cos * p[0] - sin * p[1], sin * p[0] + cos * p[1], p[2]])
                .collect();
            let mid = moved_mesh(&mesh0, points).unwrap();
            let (a, m, b) = (mesh0.face_centres(), mid.face_centres(), g.mesh.face_centres());
            let w: Vec<[f64; 3]> = (g.n_internal..b.len())
                .map(|f| std::array::from_fn(|k| (4.0 * m[f][k] - 3.0 * a[f][k] - b[f][k]) / dt))
                .collect();
            h.set_msd_start_velocity(&w).unwrap();
        }
        h.step_ale(g, dt).unwrap();
    }
    let rho = s.field("rho").unwrap();
    let state: Vec<Prim> = (0..rho.len())
        .map(|c| Prim {
            rho: rho[c],
            u: s.velocity().values[c],
            p: s.pressure().values[c],
        })
        .collect();
    let d = difference(&state, &h.primitives()).max((s.solver_time() - h.time).abs());
    println!("C: t = {:.3}, largest difference {d:.2e} (<= 1e-12)", h.time);
    assert!(h.msd_wall_state("xmax").unwrap()[0][0].abs() > 1e-6);
    assert!(d <= 1e-12, "C {d}");
}

/// V: the rule SV312.
#[test]
fn v_matched_layer_that_turns_with_the_mesh_warns() {
    let case = |form: &str, frame: &str, motion: &str| {
        let text = format!(
            "[mesh]\ngenerator = \"box_2d\"\nnx = 40\nny = 4\nlx = 1.0\nly = 0.1\n[solver]\nalgorithm = \"compressible\"\nend_time = 1.0\n[boundaries.xmin]\n{SLIP}[boundaries.xmax]\n{SLIP}sponge_form = \"{form}\"\nsponge_thickness = 0.2\nsponge_frame = \"{frame}\"\n{motion}"
        );
        Case::parse_toml(&text).unwrap_or_else(|e| panic!("{form} {frame} {motion}: {e:?}"))
    };
    let found =
        |c: &Case| -> Vec<RuleDiagnostic> { check_case(c, None).into_iter().filter(|d| d.id == "SV312").collect() };
    let motion = |deformation: &str, rest: &str| {
        format!("[dynamic_mesh]\nenabled = true\ndeformation = \"{deformation}\"\n{rest}")
    };
    let turn = "rotation_angle_expression = \"0.1 * sin(t / 1 [s])\"\n";
    let smooth = |patch: &str| {
        let other = if patch == "xmax" { "xmin" } else { "xmax" };
        motion(
            "smoothing",
            &format!("moving_patches = [\"{patch}\"]\nfixed_patches = [\"{other}\"]\n{turn}"),
        )
    };
    for (what, mut c) in [
        ("mesh", case("matched", "mesh", &motion("rigid", turn))),
        ("lab memory", case("matched", "mesh_lab_memory", &motion("rigid", turn))),
        ("smoothing", case("matched", "mesh", &smooth("xmax"))),
    ] {
        let d = found(&c);
        assert_eq!(d.len(), 1, "V {what}: {d:?}");
        assert_eq!(
            (d[0].severity, d[0].path.as_str()),
            (Severity::Warning, "boundaries.xmax.sponge_form")
        );
        println!("V {what}: {}", d[0].message);
        let fix = d[0].fix.as_ref().unwrap();
        assert_eq!(fix, &json!({"path": "boundaries.xmax.sponge_form", "value": "plain"}));
        c.set(fix["path"].as_str().unwrap(), fix["value"].clone()).unwrap();
        assert!(found(&c).is_empty(), "V {what}: the fix");
    }
    for (what, c) in [
        ("plain", case("plain", "mesh", &motion("rigid", turn))),
        (
            "translation",
            case(
                "matched",
                "mesh",
                &motion("rigid", "displacement_expression_x = \"0.01 [m] * sin(t / 1 [s])\"\n"),
            ),
        ),
        (
            "a number",
            case(
                "matched",
                "mesh",
                &motion("rigid", "rotation_angle_expression = \"0.1\"\n"),
            ),
        ),
        ("another patch", case("matched", "mesh", &smooth("xmin"))),
        ("no motion", case("matched", "mesh", "")),
    ] {
        assert!(found(&c).is_empty(), "V {what}: {:?}", found(&c));
    }
}
