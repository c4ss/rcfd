//! F-1354 (ADR 1432): the sponge layer (ADR 0265, ADR 0344) and the mass-spring-damper wall of the compressible solver on a
//! moving mesh, from case files. T the tube of ADR 0265 on a translating mesh, H a wall whose support is shaken, Q the
//! wall at its resonance on a mesh that moves with the gas, W the case against a solver set up by hand, V the located
//! errors, K the hash and the written text. Every case is written to a file and loaded from it; the case text and the
//! tone fit follow `acoustic_boundary_keys_f330.rs`. Units: density, sound speed and `rho c` of the gas at rest are 1.
//! Limits are the registered ones of ADR 1432.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::compressible::{CompBc, CompSettings, CompressibleSolver, Gas, Prim};
use rcfd_fv::compressible_bc::{MsdWall, MsdWallFrame};
use rcfd_fv::sponge::{rate_max_for_reflection, Sponge, SpongeForm, SpongeFrame, SpongeLayer};
use rcfd_fv::FvGeometry;
use rcfd_mesh::motion::moved_mesh;
use serde_json::json;
use std::f64::consts::PI;
use std::path::PathBuf;
use std::sync::Arc;

const P0: f64 = 1.0 / 1.4;
const AMBIENT: &str = "compressible_bc = \"fixed\"\ndensity_value = 1.0\npressure_value = 0.7142857142857143\n";
const SLIP: &str = "compressible_bc = \"slip\"\n";
const RELEASE: &str = "compressible_bc = \"pressure_outlet\"\npressure_value = 0.7142857142857143\n";
const THOMPSON: &str =
    "compressible_bc = \"nonreflecting\"\npressure_value = 0.7142857142857143\nreflection_value = 0.0\n";

/// Wall M of ADR 0243 D8, resonance at `omega = 4 pi`.
fn wall_m() -> String {
    format!(
        "compressible_bc = \"mass_spring_damper\"\npressure_value = 0.7142857142857143\nwall_damping = 0.5\nwall_mass = {:?}\nwall_stiffness = {:?}\n",
        1.0 / PI,
        16.0 * PI
    )
}

const WALL_MESH: &str = "wall_frame = \"mesh\"\n";

fn sponge(form: &str, frame: &str) -> String {
    format!("sponge_form = \"{form}\"\nsponge_thickness = 0.2\nsponge_frame = \"{frame}\"\n")
}

/// The whole mesh moves.
fn rigid(x: &str, y: &str) -> String {
    format!(
        "[dynamic_mesh]\nenabled = true\ndeformation = \"rigid\"\ndisplacement_expression_x = \"{x}\"\ndisplacement_expression_y = \"{y}\"\n"
    )
}

/// `wave` is the pressure over the ambient pressure minus 1, over `size`, as an expression; the gas moves with `v` in x.
struct Set {
    cells: [usize; 2],
    lengths: [f64; 2],
    end: f64,
    wave: String,
    size: f64,
    v: f64,
    xmin: String,
    xmax: String,
    motion: String,
}

impl Set {
    fn tube(nx: usize, lx: f64, end: f64, wave: &str, xmin: &str, xmax: &str, motion: &str) -> Self {
        Self {
            cells: [nx, 1],
            lengths: [lx, lx / nx as f64],
            end,
            wave: wave.into(),
            size: 1e-4,
            v: 0.0,
            xmin: xmin.into(),
            xmax: xmax.into(),
            motion: motion.into(),
        }
    }

    fn text(&self) -> String {
        let Set {
            cells: [nx, ny],
            lengths: [lx, ly],
            end,
            wave,
            size,
            v,
            xmin,
            xmax,
            motion,
        } = self;
        format!(
            r#"
[mesh]
generator = "box_2d"
nx = {nx}
ny = {ny}
lx = {lx:?}
ly = {ly:?}

[solver]
algorithm = "compressible"
end_time = {end:?}

[compressible.initial]
mode = "expression"
density_expression = "1 [kg/m^3] * pow(ratio, 1 / 1.4)"
pressure_expression = "p0 * ratio"
velocity_expression_x = "{v:?} [m/s] + 5 [m/s] * (pow(ratio, 0.4 / 2.8) - 1)"

[compressible.initial.left]
density = 1.0
pressure = 0.7142857142857143
velocity = [{v:?}, 0.0, 0.0]

[expressions.p0]
definition = "0.7142857142857143 [Pa]"
[expressions.ratio]
definition = "1 + {size:?} * wave"
[expressions.wave]
definition = "{wave}"

[boundaries.xmin]
{xmin}
[boundaries.xmax]
{xmax}
{motion}
"#
        )
    }
}

fn from_file(name: &str, text: &str) -> Case {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1354_{name}"));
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

/// Set-up T: the largest `|p - p0|` at the probe after `t = 0.45` over that before, and the same ratio for the time
/// integrals of `p - p0`.
fn translating_tube(name: &str, xmax: &str) -> (f64, f64) {
    let set = Set::tube(
        240,
        1.2,
        1.6,
        "exp(-pow((x - 0.5 [m]) / 0.04 [m], 2))",
        AMBIENT,
        xmax,
        &rigid("-0.2 [m/s] * t", ""),
    );
    let mut s = start(name, &set.text());
    let probe = {
        let cc = s.geom.mesh.cell_centres();
        (0..cc.len()).find(|&c| (cc[c][0] - 0.7175).abs() < 1e-3).unwrap()
    };
    let (mut peak, mut sum) = ([0.0f64; 2], [0.0f64; 2]);
    while !s.is_done() {
        let before = s.solver_time();
        step(name, &mut s);
        let q = s.pressure().values[probe] - P0;
        let k = usize::from(s.time() > 0.45);
        peak[k] = peak[k].max(q.abs());
        sum[k] += q * (s.solver_time() - before);
    }
    let moved = s.geom.mesh.cell_centres()[probe][0];
    assert!((moved - (0.7175 - 0.32)).abs() < 1e-9, "{name}: the mesh is at {moved}");
    (peak[1] / peak[0], (sum[1] / sum[0]).abs())
}

/// T0 to T4: the tube check of ADR 0265 from a case file.
#[test]
fn t_tube_on_a_translating_mesh_from_a_case_file() {
    let (_, j) = translating_tube("T0", RELEASE);
    println!("T0 no sponge: ratio of the time integrals {j:.5} (>= 0.9)");
    let mut worst = 0.0f64;
    for (id, form, frame, behind) in [
        ("T1", "matched", "mesh", THOMPSON),
        ("T2", "matched", "mesh", RELEASE),
        ("T3", "plain", "mesh", RELEASE),
        ("T4", "matched", "mesh_lab_memory", RELEASE),
    ] {
        let (r, _) = translating_tube(id, &(behind.to_string() + &sponge(form, frame)));
        println!("{id} {form}, {frame}: R = {r:.3e} (<= 1e-2)");
        worst = worst.max(r);
    }
    assert!(j >= 0.9, "T0 {j}");
    assert!(worst <= 1e-2, "T {worst}");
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

/// The cells 0.1 to 0.6 from the wall at `x = wall`, with their distances.
fn probes(s: &Simulation, wall: f64) -> (Vec<usize>, Vec<f64>) {
    let cc = s.geom.mesh.cell_centres();
    (0..cc.len())
        .filter(|&c| (0.1..=0.6).contains(&(wall - cc[c][0])))
        .map(|c| (c, wall - cc[c][0]))
        .unzip()
}

/// H and H0: the sound of a wall whose support is shaken at the resonance.
#[test]
fn h_shaken_wall_from_a_case_file() {
    const A: f64 = 1e-5;
    let omega = 4.0 * PI;
    let motion = format!(
        "[dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nmoving_patches = [\"xmax\"]\nfixed_patches = [\"xmin\"]\ndisplacement_expression_x = \"{:?} [m] * (1 - cos(4 * pi * t / 1 [s]))\"\n",
        A / omega
    );
    let set = Set::tube(600, 3.0, 5.0, "0", THOMPSON, &(wall_m() + WALL_MESH), &motion);
    let mut s = start("H", &set.text());
    let (cells, dist) = probes(&s, 3.0);
    let mut fit = ToneFit::new(omega, cells.len());
    while !s.is_done() {
        step("H", &mut s);
        if s.time() >= 4.0 {
            let p = &s.pressure().values;
            fit.add(s.time(), cells.iter().map(|&c| p[c] - P0));
        }
    }
    let mut mean = (0.0, 0.0);
    for (p, &d) in fit.amplitudes().iter().zip(&dist) {
        let q = mul(*p, ((omega * d).cos(), (omega * d).sin()));
        mean = (mean.0 + q.0 / dist.len() as f64, mean.1 + q.1 / dist.len() as f64);
    }
    // p' = -u and W = A sin(omega t) = Re(-i A e^{i omega t}): u/W = P/(i A)
    let transfer = div(mean, (0.0, A));
    let d = deviation(transfer, div((0.5, -4.0), (1.5, 0.0)));
    let d0 = deviation(transfer, (1.0 / 3.0, 0.0));
    println!(
        "H: |u/W| = {:.5} (2.68742), phase {:+.6} (-1.446441); deviation {:.3e} (<= 2e-2), {:.3e} rad (<= 2e-2)",
        transfer.0.hypot(transfer.1),
        transfer.1.atan2(transfer.0),
        d.0,
        d.1
    );
    println!(
        "H0: against the form without the inertia of the frame {:.3} (>= 0.5)",
        d0.0
    );
    assert!(d.0 <= 2e-2 && d.1 <= 2e-2, "H {d:?}");
    assert!(d0.0 >= 0.5, "H0 {d0:?}");
}

/// Set-up Zf of ADR 1429 with mesh and gas moving at `v`.
fn resonance(name: &str, v: f64) -> C {
    let wave = "pow(sin(pi / 2 * clamp((x / 1 [m] - 0.25) / 0.5, 0, 1)), 2) * pow(sin(pi / 2 * clamp((7.5 - x / 1 [m]) / 0.5, 0, 1)), 2) * sin(4 * pi * x / 1 [m])";
    let (xmin, xmax, motion) = if v == 0.0 {
        (AMBIENT.to_string(), wall_m(), String::new())
    } else {
        (
            format!("{AMBIENT}velocity_value = [{v:?}, 0.0, 0.0]\n"),
            wall_m() + WALL_MESH,
            rigid(&format!("{v:?} [m/s] * t"), "") + "[dynamic_mesh.compressible]\ntime_step = \"mesh_speed\"\n",
        )
    };
    let mut set = Set::tube(1600, 8.0, 6.6, wave, &xmin, &xmax, &motion);
    set.v = v;
    let mut s = start(name, &set.text());
    let (cells, dist) = probes(&s, 8.0);
    let omega = 4.0 * PI;
    let mut fit = ToneFit::new(omega, cells.len());
    while !s.is_done() {
        step(name, &mut s);
        if s.time() >= 4.6 {
            let p = &s.pressure().values;
            fit.add(s.time(), cells.iter().map(|&c| p[c] - P0));
        }
    }
    fit.reflection(omega, &dist)
}

/// Q and Q2.
#[test]
fn q_resonance_on_a_moving_mesh_from_a_case_file() {
    let r = resonance("Q", 0.1);
    let fixed = resonance("Q2", 0.0);
    let d = deviation(r, (-1.0 / 3.0, 0.0));
    let d2 = deviation(r, fixed);
    println!(
        "Q: |R| = {:.6} (1/3), phase {:+.6}; deviation {:.3e} (<= 2e-2), {:.3e} rad (<= 2e-2)",
        r.0.hypot(r.1),
        r.1.atan2(r.0),
        d.0,
        d.1
    );
    println!(
        "Q2: against the run at rest {:.3e} (<= 1e-3), {:.3e} rad (<= 1e-3)",
        d2.0, d2.1
    );
    assert!(d.0 <= 2e-2 && d.1 <= 2e-2, "Q {d:?}");
    assert!(d2.0 <= 1e-3 && d2.1 <= 1e-3, "Q2 {d2:?}");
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

/// W and W0: the case gives the solver that the library calls give.
#[test]
fn w_the_case_is_the_solver_set_up_by_hand() {
    let ambient = Prim {
        rho: 1.0,
        u: [0.0; 3],
        p: P0,
    };
    let wall = MsdWall {
        p: P0,
        r: 0.5,
        m: 1.0 / PI,
        k: 16.0 * PI,
    };
    // the layer of 0.2 in front of xmin (`side` -1) or xmax (+1) of a box of length 1
    let layer = |s: &CompressibleSolver, side: f64, form: SpongeForm| {
        let l = SpongeLayer {
            origin: [0.5 + 0.3 * side, 0.0, 0.0],
            normal: [side, 0.0, 0.0],
            thickness: 0.2,
            rate_max: rate_max_for_reflection(0.2, 1.0, 1e-6, 2.0).unwrap(),
            exponent: 2.0,
        };
        Sponge {
            reference: ambient,
            rate: l.rates(&s.geom).unwrap(),
            form,
        }
    };
    let matched = SpongeForm::Matched {
        normal: [1.0, 0.0, 0.0],
    };
    let mut worst = 0.0f64;
    let mut states: Vec<Vec<Prim>> = Vec::new();
    for (what, xmin, xmax) in [
        (
            "matched, mesh",
            AMBIENT.to_string(),
            SLIP.to_string() + &sponge("matched", "mesh"),
        ),
        (
            "matched, mesh_lab_memory",
            AMBIENT.to_string(),
            SLIP.to_string() + &sponge("matched", "mesh_lab_memory"),
        ),
        ("wall", AMBIENT.to_string(), wall_m() + WALL_MESH),
        (
            "wall and plain sponge",
            AMBIENT.to_string() + &sponge("plain", "mesh"),
            wall_m() + WALL_MESH,
        ),
    ] {
        let set = Set {
            cells: [40, 20],
            lengths: [1.0, 0.5],
            end: 100.0,
            wave: "exp(-(pow(x - 0.75 [m], 2) + pow(y - 0.2 [m], 2)) / 0.01 [m^2])".into(),
            size: 1e-2,
            v: 0.0,
            xmin,
            xmax,
            motion: rigid("0.05 [m/s] * t", "0.2 [m/s] * t"),
        };
        let mut s = start("W", &set.text());
        let mesh0 = s.geom.mesh.clone();
        let mut h = CompressibleSolver::new((*s.geom).clone(), Gas { gamma: 1.4 }, CompSettings::default(), |x| {
            let r = 1.0 + 1e-2 * (-((x[0] - 0.75).powi(2) + (x[1] - 0.2).powi(2)) / 0.01).exp();
            Prim {
                rho: r.powf(1.0 / 1.4),
                u: [5.0 * (r.powf(0.4 / 2.8) - 1.0), 0.0, 0.0],
                p: P0 * r,
            }
        })
        .unwrap();
        h.set_bc("xmin", CompBc::Fixed(ambient)).unwrap();
        if what.starts_with("wall") {
            h.set_msd_wall("xmax", Some(wall)).unwrap();
            h.set_msd_wall_frame(MsdWallFrame::AttachedToMesh);
            if what.contains("sponge") {
                let sp = layer(&h, -1.0, SpongeForm::Plain);
                h.set_sponge_with_walls(sp).unwrap();
                h.set_sponge_frame(SpongeFrame::AttachedToMesh);
            }
        } else {
            let sp = layer(&h, 1.0, matched);
            h.set_sponge(Some(sp)).unwrap();
            h.set_sponge_frame(if what.contains("lab") {
                SpongeFrame::AttachedWithLabMemory
            } else {
                SpongeFrame::AttachedToMesh
            });
        }
        for _ in 0..100 {
            step("W", &mut s);
            let dt = h.max_dt();
            let t = h.time + dt;
            let points = mesh0
                .points()
                .iter()
                .map(|p| [p[0] + 0.05 * t, p[1] + 0.2 * t, p[2]])
                .collect();
            let g = FvGeometry::new(Arc::new(moved_mesh(&mesh0, points).unwrap())).unwrap();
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
        let top = state.iter().map(|p| (p.p / P0 - 1.0).abs()).fold(0.0, f64::max);
        println!(
            "W {what}: t = {:.3}, largest difference {d:.2e} (<= 1e-12); largest |p/p0 - 1| {top:.2e}, 1.0e-2 at the start",
            h.time
        );
        worst = worst.max(d);
        states.push(state);
    }
    let d0 = difference(&states[0], &states[1]);
    println!("W0 mesh against mesh_lab_memory: {d0:.2e} (>= 1e-9)");
    assert!(worst <= 1e-12, "W {worst}");
    assert!(d0 >= 1e-9, "W0 {d0}");
}

fn errors(text: &str) -> Vec<(String, String)> {
    match Case::parse_toml(text) {
        Err(d) => d.into_iter().map(|d| (d.path, d.message)).collect(),
        Ok(_) => Vec::new(),
    }
}

/// V: the located errors of D2 and D3, and the good cases.
#[test]
fn v_located_errors() {
    let case = |xmin: &str, xmax: &str, motion: &str| Set::tube(40, 1.0, 1.0, "0", xmin, xmax, motion).text();
    let shake = rigid("0.01 [m] * sin(t / 1 [s])", "");
    let layer = |form: &str, frame: &str| SLIP.to_string() + &sponge(form, frame);
    let wall = wall_m() + WALL_MESH;
    for (what, good) in [
        ("sponge, mesh", case(AMBIENT, &layer("matched", "mesh"), &shake)),
        (
            "sponge, lab memory",
            case(AMBIENT, &layer("matched", "mesh_lab_memory"), &shake),
        ),
        ("plain sponge", case(AMBIENT, &layer("plain", "mesh"), &shake)),
        ("wall", case(AMBIENT, &wall, &shake)),
        ("wall and sponge", case(&layer("plain", "mesh"), &wall, &shake)),
        ("frames without a motion", case(&layer("plain", "mesh"), &wall, "")),
    ] {
        assert!(errors(&good).is_empty(), "V good, {what}: {:?}", errors(&good));
        start("V", &good);
    }
    let boxed = |deformation: &str, xmin: &str| {
        let extra = if deformation == "remeshing" {
            "[dynamic_mesh.remeshing]\nh0 = 0.25\n"
        } else {
            ""
        };
        case(xmin, SLIP, "")
            .replace("generator = \"box_2d\"", "generator = \"box_3d\"\nnz = 1\nlz = 0.1")
            + &format!(
                "[dynamic_mesh]\nenabled = true\ndeformation = \"{deformation}\"\nmoving_patches = [\"xmax\"]\ndisplacement_expression_x = \"0.01 [m] * sin(t / 1 [s])\"\n{extra}"
            )
    };
    let mut missing = Vec::new();
    for (what, text, path, says) in [
        (
            "sponge in the default frame",
            case(AMBIENT, &layer("matched", "static"), &shake),
            "boundaries.xmax.sponge_form",
            "sponge_frame",
        ),
        (
            "wall in the default frame",
            case(AMBIENT, &wall_m(), &shake),
            "boundaries.xmax.compressible_bc",
            "wall_frame",
        ),
        (
            "sponge frame without a sponge",
            case(AMBIENT, &(SLIP.to_string() + "sponge_frame = \"mesh\"\n"), ""),
            "boundaries.xmax.sponge_frame",
            "sponge_form",
        ),
        (
            "wall frame without a wall",
            case(AMBIENT, &(SLIP.to_string() + WALL_MESH), ""),
            "boundaries.xmax.wall_frame",
            "mass_spring_damper",
        ),
        (
            "two frames",
            case(&layer("matched", "mesh"), &layer("matched", "mesh_lab_memory"), &shake),
            "boundaries.xmin.sponge_frame",
            "one frame",
        ),
        (
            "sponge with layering",
            boxed("layering", &layer("plain", "mesh")),
            "boundaries.xmin.sponge_frame",
            "layering",
        ),
        (
            "wall with layering",
            boxed("layering", &wall),
            "boundaries.xmin.wall_frame",
            "layering",
        ),
        (
            "sponge with remeshing",
            boxed("remeshing", &layer("plain", "mesh")),
            "boundaries.xmin.sponge_frame",
            "remeshing",
        ),
        (
            "wall with remeshing",
            boxed("remeshing", &wall),
            "boundaries.xmin.wall_frame",
            "remeshing",
        ),
    ] {
        let e = errors(&text);
        match e.iter().find(|e| e.0 == path && e.1.contains(says)) {
            Some(e) => println!("V {what}: {}: {}", e.0, e.1),
            None => missing.push(format!("{what}: no error at {path}, but {e:?}")),
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

/// K: the two keys at their defaults are in neither the hash nor the written text; at another value they are in both.
#[test]
fn k_the_keys_at_their_defaults_leave_hash_and_text() {
    let text = "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = 1\n[solver]\nalgorithm = \"compressible\"\nend_time = 1.0\n[boundaries.xmax]\ncompressible_bc = \"slip\"\n";
    let base = Case::parse_toml(text).unwrap();
    for (name, other) in [("sponge_frame", json!("mesh")), ("wall_frame", json!("mesh"))] {
        let path = format!("boundaries.xmax.{name}");
        assert!(
            !base.to_toml().contains(name) && !base.to_json_string().contains(name),
            "K {name}: in the text"
        );
        let mut c = Case::parse_toml(text).unwrap();
        c.set(&path, json!("static")).unwrap();
        assert_eq!(c.tree.content_hash(), base.tree.content_hash(), "K {name}: hash");
        assert_eq!(c.to_toml(), base.to_toml(), "K {name}: TOML");
        assert_eq!(c.to_json_string(), base.to_json_string(), "K {name}: JSON");
        c.set(&path, other.clone()).unwrap();
        assert_ne!(
            c.tree.content_hash(),
            base.tree.content_hash(),
            "K {name}: hash of another value"
        );
        assert!(c.to_toml().contains(name), "K {name}: not in the text");
    }
    let full = Set::tube(
        40,
        1.0,
        1.0,
        "0",
        &(SLIP.to_string() + &sponge("matched", "mesh_lab_memory")),
        &(wall_m() + WALL_MESH),
        &rigid("0.01 [m] * sin(t / 1 [s])", ""),
    );
    let c = Case::parse_toml(&full.text()).unwrap();
    let back = Case::parse_toml(&c.to_toml()).unwrap();
    assert_eq!(c.tree.content_hash(), back.tree.content_hash(), "K read back");
    assert_eq!(
        back.get("boundaries.xmin.sponge_frame").unwrap(),
        json!("mesh_lab_memory")
    );
}
