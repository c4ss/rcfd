//! F-1055 (ADR 1576): lift, moment and pitch damping of a pitching thin section in laminar flow against Theodorsen's closed
//! form. T1 to T3 check the closed form alone; F1 is the fast flow run; the others are ignored records.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::{move_mesh, set_follow_conditions, set_follow_conditions_bdf2, FollowHistory};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::cosim::{FlowWall, Fluid, Participant};
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::pimple::{ConsistentCorrectors, PimpleSettings, PimpleSolver, PimpleState};
use rcfd_fv::sixdof::patch_face_forces;
use rcfd_fv::{Freestream, FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{cylinder_ogrid, expansion_for_end_cell, Grading};
use rcfd_mesh::motion::moved_mesh;
use rcfd_post::aerodamp_points::{converge_base, mode_result, BaseSettings, DriverSettings};
use rcfd_post::solid_aerodamp::{drive_wall_mode, WallMode};
use std::f64::consts::PI;
use std::sync::Arc;
use std::time::Instant;

/// Measured values against their limits; every value is printed, the test fails at the end if any missed.
#[derive(Default)]
struct Checks(Vec<String>);

impl Checks {
    fn row(&mut self, id: &str, ok: bool, text: String) {
        println!("{id}: {text} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{id}: {text}"));
        }
    }
    fn at_most(&mut self, id: &str, value: f64, limit: f64) {
        self.row(id, value <= limit, format!("{value:.4e} (limit {limit:.1e})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

// ---- complex numbers ----------------------------------------------------------------------------------------------------

type C = (f64, f64);
fn add(a: C, b: C) -> C {
    (a.0 + b.0, a.1 + b.1)
}
fn sub(a: C, b: C) -> C {
    (a.0 - b.0, a.1 - b.1)
}
fn mul(a: C, b: C) -> C {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}
fn scale(a: C, s: f64) -> C {
    (a.0 * s, a.1 * s)
}
fn div(a: C, b: C) -> C {
    scale(mul(a, (b.0, -b.1)), 1.0 / (b.0 * b.0 + b.1 * b.1))
}
fn abs(a: C) -> f64 {
    a.0.hypot(a.1)
}
fn deg(a: C) -> f64 {
    a.1.atan2(a.0).to_degrees()
}
fn sqrt(a: C) -> C {
    let r = abs(a).sqrt();
    let (s, c) = (0.5 * a.1.atan2(a.0)).sin_cos();
    (r * c, r * s)
}
const ONE: C = (1.0, 0.0);

// ---- the closed form (ADR 1576, "The closed form") ----------------------------------------------------------------------

/// `K1(z)/(K0(z) + K1(z))` from `K_n(z) = sqrt(2/z) e^-z int e^(-u^2) .. du`, by the trapezoid rule in `u`, whose
/// integrand is smooth and even. The step resolves the poles at `u = sqrt(-2 z)`, so it goes down with `|z|`.
fn theodorsen(z: C) -> C {
    let h = (0.05 * abs(z).sqrt()).min(0.01);
    let (mut a, mut b) = ((0.0, 0.0), (0.0, 0.0));
    for i in 0..(7.0 / h) as usize {
        let u = i as f64 * h;
        let w = if i == 0 { 0.5 * h } else { h } * (-u * u).exp();
        let r = div(ONE, sqrt(add(ONE, div((u * u, 0.0), scale(z, 2.0)))));
        a = add(a, scale(r, w));
        b = add(b, scale(r, 2.0 * u * u * w));
    }
    div(b, add(a, b))
}

/// Lift (up) and moment (nose up, about the axis `a`) per radian of pitch, with `h` half chords of heave (down) per radian,
/// for the time factor `z` (`i k`, or the symbol of a time scheme).
fn closed_form(z: C, h: C, a: f64) -> (C, C) {
    let (c, z2) = (theodorsen(z), mul(z, z));
    let q = add(add(mul(z, h), ONE), scale(z, 0.5 - a));
    let cq = mul(c, q);
    let lift = add(scale(sub(add(mul(z2, h), z), scale(z2, a)), PI), scale(cq, 2.0 * PI));
    let added = sub(sub(scale(mul(z2, h), a), scale(z, 0.5 - a)), scale(z2, 0.125 + a * a));
    (lift, add(scale(added, PI), scale(cq, 2.0 * PI * (a + 0.5))))
}

/// The symbol of a time scheme at `n` steps per cycle.
fn symbol(scheme: TimeScheme, k: f64, n: usize) -> C {
    let t = 2.0 * PI / n as f64;
    let (x, x2) = ((t.cos(), -t.sin()), ((2.0 * t).cos(), -(2.0 * t).sin()));
    let d = match scheme {
        TimeScheme::Bdf2 => add(sub((1.5, 0.0), scale(x, 2.0)), scale(x2, 0.5)),
        _ => sub(ONE, x),
    };
    scale(d, k / t)
}

#[test]
fn t_the_closed_form_has_its_limits() {
    let mut ch = Checks::default();
    let k = 1e-5;
    let slow = {
        // ln(i k/2) = ln(k/2) + i pi/2
        let l = ((k / 2.0f64).ln() + 0.577_215_664_901_532_9, PI / 2.0);
        add(ONE, mul((0.0, k), l))
    };
    ch.at_most("T1 slow", abs(sub(theodorsen((0.0, k)), slow)), 1e-6);
    let fast = add((0.5, 0.0), div(ONE, (0.0, 800.0)));
    ch.at_most("T1 fast", abs(sub(theodorsen((0.0, 100.0)), fast)), 1e-5);
    for a in [0.0, -0.5] {
        let (l, m) = closed_form((0.0, k), (0.0, 0.0), a);
        ch.at_most(
            &format!("T2 slow lift a={a}"),
            abs(sub(l, (2.0 * PI, 0.0))) / (2.0 * PI),
            1e-3,
        );
        let quasi = (2.0 * PI * (a + 0.5), 0.0);
        ch.at_most(&format!("T2 slow moment a={a}"), abs(sub(m, quasi)) / PI, 1e-3);
        let (_, m) = closed_form((0.0, 1e3), (0.0, 0.0), a);
        let mass = PI * (0.125 + a * a) * 1e6;
        ch.at_most(&format!("T2 fast moment a={a}"), abs(sub(m, (mass, 0.0))) / mass, 1e-2);
    }
    for (k, row) in [
        (0.2, [0.7466, -1.2, 2.4562, -16.0, 0.6782]),
        (0.5, [0.6826, 21.4, 2.2387, -20.6, 0.7892]),
        (1.0, [0.8920, 48.6, 2.4735, -24.8, 1.0385]),
    ] {
        let (l, m) = closed_form((0.0, k), (0.0, 0.0), 0.0);
        let got = [abs(l) / (2.0 * PI), deg(l), abs(m), deg(m), -m.1];
        let worst = got.iter().zip(&row).zip([1e-4, 0.1, 1e-4, 0.1, 1e-4]);
        let ok = worst.clone().all(|((x, y), e)| (x - y).abs() <= 0.501 * e);
        ch.row(&format!("T3 table k={k}"), ok, format!("{got:.4?}"));
        // the work as the sum of moment times turn over a cycle of cos(t), per alpha0^2
        let n = 64;
        let sum: f64 = (0..n)
            .map(|i| {
                let (s, c) = (2.0 * PI * i as f64 / n as f64).sin_cos();
                (m.0 * c - m.1 * s) * -s * 2.0 * PI / n as f64
            })
            .sum();
        ch.at_most(&format!("T3 work k={k}"), (sum / (PI * m.1) - 1.0).abs(), 1e-12);
    }
    let (l, m) = closed_form((0.0, 0.5), (0.0, 1.0), 0.0);
    let work = m.1 - mul(l, (0.0, -1.0)).1;
    ch.row("T3 pitch with heave", (work - 1.563).abs() < 5e-4, format!("{work:.4}"));
    ch.finish();
}

// ---- the flow -----------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Setup {
    /// The section: the image of the circle of radius `1 + e + d` about `-e` under `s + 1/s`.
    e: f64,
    d: f64,
    cells: (usize, usize),
    radius: f64,
    first: f64,
    reynolds: f64,
    alpha0: f64,
    n_outer: usize,
    n_correctors: usize,
    alpha_u: f64,
    scheme: TimeScheme,
    base: BaseSettings,
    cycles: usize,
}

const RECORD: Setup = Setup {
    e: 0.02,
    d: 0.02,
    cells: (256, 112),
    radius: 100.0,
    first: 0.004,
    reynolds: 4e4,
    alpha0: 0.5 * PI / 180.0,
    n_outer: 20,
    n_correctors: 2,
    alpha_u: 1.0,
    scheme: TimeScheme::Bdf2,
    base: BaseSettings {
        dt: 0.2,
        max_steps: 2000,
        settled_steps: 10,
        tolerance: 1e-4,
    },
    cycles: 5,
};

struct Saved {
    geom: Arc<FvGeometry>,
    u: VectorField,
    state: PimpleState,
    dpdn: Vec<f64>,
}

/// The section in a uniform stream; the mesh turns and moves with it near the wall and rests at the outer boundary.
struct Section {
    flow: PimpleSolver,
    reference: Vec<Vec3>,
    /// The share of the section's motion of every mesh point.
    weight: Vec<f64>,
    ids: Vec<usize>,
    faces: Vec<Vec<usize>>,
    nu: f64,
    history: FollowHistory,
    dpdn: Vec<f64>,
    saved: Option<Saved>,
}

const WALL: &str = "cylinder";

impl Section {
    fn new(s: &Setup) -> Self {
        let r0 = 1.0 + s.e + s.d;
        let ratio = expansion_for_end_cell(s.cells.1, s.radius - r0, s.first).unwrap();
        let plain = cylinder_ogrid(s.cells.0, s.cells.1, r0, s.radius, Grading::Expansion(1.0 / ratio), 1.0).unwrap();
        // the wall is rigid out to |s| = 5 and the far tenth is at rest
        let weight = plain
            .points()
            .iter()
            .map(|p| {
                let x = ((p[0].hypot(p[1]) - 5.0) / (0.9 * s.radius - 5.0)).clamp(0.0, 1.0);
                0.5 * (1.0 + (PI * x).cos())
            })
            .collect();
        let points = plain
            .points()
            .iter()
            .map(|p| {
                let z = (p[0] - s.e, p[1]);
                let w = add(z, div(ONE, z));
                [w.0, w.1, p[2]]
            })
            .collect();
        let mesh = moved_mesh(&plain, points).unwrap();
        let ids = FlowWall::point_ids(&mesh, WALL).unwrap();
        let faces = mesh
            .patch(WALL)
            .unwrap()
            .faces()
            .map(|f| {
                mesh.face_points(f)
                    .iter()
                    .map(|q| ids.binary_search(q).unwrap())
                    .collect()
            })
            .collect();
        let reference = mesh.points().to_vec();
        let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
        let chord = {
            let x: Vec<f64> = ids.iter().map(|&q| reference[q][0]).collect();
            x.iter().copied().fold(f64::MIN, f64::max) - x.iter().copied().fold(f64::MAX, f64::min)
        };
        let nu = chord / s.reynolds;
        let stream = [1.0, 0.0, 0.0];
        let mut u = VectorField::uniform("U", &geom, stream);
        let mut p = ScalarField::uniform("p", &geom, 0.0);
        let far = |value, fixed_on_inflow| {
            Box::new(Freestream {
                u_ref: stream,
                value,
                fixed_on_inflow,
            })
        };
        u.set_bc(&geom, "farfield", far(stream, true)).unwrap();
        p.set_bc(&geom, "farfield", far(vec3::ZERO, false)).unwrap();
        u.set_bc(
            &geom,
            WALL,
            Box::new(rcfd_fv::FixedValue(rcfd_fv::bc::Profile::Uniform(vec3::ZERO))),
        )
        .unwrap();
        let mut set = PimpleSettings::piso(nu);
        set.convection = ConvScheme::Central;
        set.central_implicit = true;
        set.n_outer = s.n_outer;
        set.n_correctors = s.n_correctors;
        set.alpha_u = s.alpha_u;
        set.consistent = ConsistentCorrectors {
            enabled: true,
            ..Default::default()
        };
        set.amg_pressure = true;
        set.momentum_solver.tol_rel = 1e-6;
        set.pressure_solver.tol_rel = 1e-5;
        let mut flow = PimpleSolver::new(geom, u, p, set);
        flow.set_moving_mesh_time_scheme(s.scheme).unwrap();
        Section {
            flow,
            reference,
            weight,
            ids,
            faces,
            nu,
            history: FollowHistory::new(),
            dpdn: Vec::new(),
            saved: None,
        }
    }
    /// The most forward and the most aft wall point.
    fn ends(&self) -> (usize, usize) {
        let x = |i: &usize| self.reference[self.ids[*i]][0];
        let all = 0..self.ids.len();
        (
            all.clone().min_by(|a, b| x(a).total_cmp(&x(b))).unwrap(),
            all.max_by(|a, b| x(a).total_cmp(&x(b))).unwrap(),
        )
    }
    /// Half chord and mid-chord.
    fn chord(&self) -> (f64, f64) {
        let (n, t) = self.ends();
        let (a, b) = (self.reference[self.ids[n]][0], self.reference[self.ids[t]][0]);
        (0.5 * (b - a), 0.5 * (a + b))
    }
    /// One radian of nose-up pitch about mid-chord, to first order.
    fn pitch(&self) -> Vec<Vec3> {
        let x0 = self.chord().1;
        self.ids
            .iter()
            .map(|&q| [self.reference[q][1], x0 - self.reference[q][0], 0.0])
            .collect()
    }
    /// One unit upward.
    fn heave(&self) -> Vec<Vec3> {
        vec![[0.0, 1.0, 0.0]; self.ids.len()]
    }
}

impl Participant for Section {
    fn name(&self) -> &str {
        "section"
    }
    fn time(&self) -> f64 {
        self.flow.time
    }
    fn checkpoint(&mut self) -> Result<(), String> {
        self.saved = Some(Saved {
            geom: self.flow.geom.clone(),
            u: self.flow.u.clone(),
            state: self.flow.snapshot(),
            dpdn: self.dpdn.clone(),
        });
        Ok(())
    }
    fn restore(&mut self) -> Result<(), String> {
        let s = self.saved.as_ref().ok_or("section: no checkpoint")?;
        self.flow.geom = s.geom.clone();
        self.flow.u = s.u.clone();
        self.flow.restore(&s.state).map_err(|e| e.to_string())?;
        self.dpdn.clone_from(&s.dpdn);
        self.history.clear();
        Ok(())
    }
}

impl Fluid for Section {
    fn point_coordinates(&self) -> Vec<Vec3> {
        self.ids.iter().map(|&q| self.reference[q]).collect()
    }
    fn face_points(&self) -> Vec<Vec<usize>> {
        self.faces.clone()
    }
    fn forces(&self) -> Result<Vec<Vec3>, String> {
        let dpdn = (!self.dpdn.is_empty()).then_some(self.dpdn.as_slice());
        patch_face_forces(
            &self.flow.geom,
            &self.flow.u,
            &self.flow.p,
            1.0,
            self.nu,
            &[WALL.into()],
            dpdn,
        )
    }
    /// The displacement must be a small pitch and heave of the whole section.
    fn advance(&mut self, dt: f64, d: &[Vec3]) -> Result<Vec<Vec3>, String> {
        let (n, t) = self.ends();
        let (half, x0) = self.chord();
        let (turn, up) = ((d[n][1] - d[t][1]) / (2.0 * half), 0.5 * (d[n][1] + d[t][1]));
        let points = self
            .reference
            .iter()
            .zip(&self.weight)
            .map(|(p, w)| [p[0] + w * turn * p[1], p[1] + w * (up + turn * (x0 - p[0])), p[2]])
            .collect();
        let old = self.flow.geom.clone();
        let step = move_mesh(&old, points, dt)?;
        let wall = [WALL.to_string()];
        self.dpdn = if self.flow.settings.time_scheme == TimeScheme::Bdf2 {
            set_follow_conditions_bdf2(&mut self.flow.u, &step, &old.mesh, &wall, dt, &mut self.history)?
        } else {
            set_follow_conditions(&mut self.flow.u, &step, &old.mesh, &wall, dt)?
        };
        self.flow
            .step_ale_with_walls(dt, step.geom, step.mesh_flux, self.dpdn.clone())?;
        self.flow.undiverged()?;
        self.forces()
    }
}

/// F-1055 trial runs (ADR 1576 D7): stability, iteration error and time only; no force is printed.
#[test]
#[ignore = "trial run of ADR 1576 D7"]
fn trial() {
    let var = |name: &str, default: f64| std::env::var(name).ok().map_or(default, |v| v.parse().unwrap());
    let mut s = RECORD;
    s.cells = (var("NT", 256.0) as usize, var("NR", 112.0) as usize);
    s.reynolds = var("RE", s.reynolds);
    s.first = var("FIRST", s.first);
    s.alpha_u = var("AU", s.alpha_u);
    s.n_correctors = var("CORR", 2.0) as usize;
    s.base.dt = var("DTB", s.base.dt);
    let base_steps = var("BASE", 100.0) as usize;
    let outers = [var("OUTER", 10.0) as usize, 2 * var("OUTER", 10.0) as usize];
    println!("trial {s:?}");
    let mut section = Section::new(&s);
    section.flow.settings.n_outer = outers[0];
    let rest = vec![vec3::ZERO; section.ids.len()];
    let norm = |a: &[Vec3], b: &[Vec3]| {
        a.iter()
            .zip(b)
            .map(|(x, y)| vec3::norm(vec3::sub(*x, *y)).powi(2))
            .sum::<f64>()
            .sqrt()
    };
    let (mut before, start) = (section.forces().unwrap(), Instant::now());
    for n in 1..=base_steps {
        let now = match section.advance(s.base.dt, &rest) {
            Ok(f) => f,
            Err(e) => {
                println!("base step {n}: STOPPED {e}");
                return;
            }
        };
        let i = *section.flow.history.last().unwrap();
        if n % 10 == 0 || n < 5 {
            println!(
                "base {n}: change {:.2e} courant {:.1} res_u {:.2e} res_p {:.2e} cont {:.1e} p_iters {} {:.1} s",
                norm(&now, &before) / norm(&now, &rest_like(&now)),
                i.courant,
                i.res_u,
                i.res_p,
                i.continuity,
                i.p_iters,
                start.elapsed().as_secs_f64()
            );
        }
        before = now;
    }
    section.checkpoint().unwrap();
    let k = var("K", 1.0);
    let n = var("N", 64.0) as usize;
    let steps = var("STEPS", 24.0) as usize;
    let dt = 2.0 * PI * section.chord().0 / (k * n as f64);
    let pitch = section.pitch();
    let mut runs = Vec::new();
    for outer in outers {
        section.restore().unwrap();
        section.flow.settings.n_outer = outer;
        let start = Instant::now();
        let mut out = Vec::new();
        for i in 1..=steps {
            let q = s.alpha0 * (2.0 * PI * i as f64 / n as f64).sin();
            let d: Vec<Vec3> = pitch.iter().map(|x| vec3::scale(*x, q)).collect();
            match section.advance(dt, &d) {
                Ok(f) => out.push(f),
                Err(e) => {
                    println!("outer {outer} step {i}: STOPPED {e}");
                    break;
                }
            }
        }
        let i = *section.flow.history.last().unwrap();
        println!(
            "outer {outer}: {} steps {:.1} s courant {:.1} res_u {:.2e} res_p {:.2e} p_iters {}",
            out.len(),
            start.elapsed().as_secs_f64(),
            i.courant,
            i.res_u,
            i.res_p,
            i.p_iters
        );
        runs.push(out);
    }
    // the unsteady part of the force against the difference of the two runs
    for (i, (a, b)) in runs[0].iter().zip(&runs[1]).enumerate() {
        println!(
            "step {}: difference over unsteady part {:.2e}",
            i + 1,
            norm(a, b) / norm(b, &before)
        );
    }
}

fn rest_like(f: &[Vec3]) -> Vec<Vec3> {
    vec![vec3::ZERO; f.len()]
}
