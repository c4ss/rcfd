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

/// `K1(z)/(K0(z) + K1(z))` from `K0 = c int e^(-u^2)/r du` and `K1 = c int 2 u^2 e^(-u^2) r du` with `r = sqrt(1 + u^2/(2 z))`,
/// by the trapezoid rule, whose integrands are smooth and even. The step resolves the branch points at `u^2 = -2 z`, so it
/// goes down with `|z|`.
fn theodorsen(z: C) -> C {
    let h = (0.05 * abs(z).sqrt()).min(0.01);
    let (mut a, mut b) = ((0.0, 0.0), (0.0, 0.0));
    for i in 0..(7.0 / h) as usize {
        let u = i as f64 * h;
        let w = if i == 0 { 0.5 * h } else { h } * (-u * u).exp();
        let r = sqrt(add(ONE, div((u * u, 0.0), scale(z, 2.0))));
        a = add(a, scale(div(ONE, r), w));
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
    section.flow.settings.alpha_p = var("AP", 1.0);
    section.flow.settings.consistent.enabled = var("CONS", 1.0) > 0.0;
    section.flow.settings.central_implicit = var("IMPL", 0.0) > 0.0;
    section.flow.settings.amg_pressure = var("AMG", 1.0) > 0.0;
    section.flow.settings.ddt_correction = var("DDT", 1.0) > 0.0;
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
        let dt = if n <= 40 { 0.02 } else { s.base.dt };
        let now = match section.advance(dt, &rest) {
            Ok(f) => f,
            Err(e) => {
                println!("base step {n}: STOPPED {e}");
                return;
            }
        };
        let i = *section.flow.history.last().unwrap();
        if n % 20 == 0 || n < 5 {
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

/// One driven run: lift and moment per radian (`rho U^2 b`, `rho U^2 b^2`), `Xi`, and the two checks of the run itself.
#[derive(Debug, Clone, Copy)]
struct Run {
    lift: C,
    moment: C,
    xi: f64,
    faces: f64,
    change: f64,
}

/// The base state, kept as the checkpoint every driven run starts from.
fn based(s: &Setup) -> Section {
    let mut section = Section::new(s);
    let start = Instant::now();
    let (steps, change) = converge_base(&mut section, &s.base).unwrap();
    println!(
        "base: {steps} steps, last change {change:.1e}, {:.0} s",
        start.elapsed().as_secs_f64()
    );
    section.checkpoint().unwrap();
    section
}

/// Pitch about mid-chord at `k`, `n` steps per cycle; with `heave` the section also moves down by `i` half chords per radian.
fn driven(section: &mut Section, s: &Setup, label: &str, k: f64, n: usize, heave: bool) -> Run {
    section.restore().unwrap();
    section.flow.settings.n_outer = s.n_outer;
    section.flow.set_moving_mesh_time_scheme(s.scheme).unwrap();
    let start = Instant::now();
    let b = section.chord().0;
    let up = section.heave();
    let mode = WallMode {
        shape: section.pitch(),
        // h = i alpha is b cos(w t) down when alpha is sin(w t)
        shape_imag: heave.then(|| up.iter().map(|x| vec3::scale(*x, -b)).collect()),
        amplitude: s.alpha0,
        omega: k / b,
        steps_per_cycle: n,
        cycles: s.cycles,
    };
    let history = drive_wall_mode(section, &mode, &[up]).unwrap();
    let mut settings = DriverSettings::new(s.base.clone());
    settings.steps_per_cycle = n;
    settings.cycles = s.cycles;
    // recorded, not a limit
    settings.periodic_tolerance = 1.0;
    // the modal mass enters the frequency only, which is not used
    let r = mode_result(&history, 1e9, &settings).unwrap();
    let last = history.generalised.len() - 1;
    let lift = history.response(last, 1.0).unwrap().harmonic;
    let moment = history.response(0, 1.0).unwrap().harmonic;
    let out = Run {
        lift: scale((lift.in_phase, lift.quadrature), 1.0 / (s.alpha0 * b)),
        moment: scale((moment.in_phase, moment.quadrature), 1.0 / (s.alpha0 * b * b)),
        xi: -r.work_per_cycle / (PI * s.alpha0 * s.alpha0 * b * b),
        faces: (r.work_by_faces / r.work_per_cycle - 1.0).abs(),
        change: r.cycle_change,
    };
    println!(
        "run {label}: k {k} n {n}: lift/2pi {:.4} {:.2} deg, moment {:.4} {:.2} deg, Xi {:.4}, faces {:.1e}, cycle change {:.1e}, {:.0} s",
        abs(out.lift) / (2.0 * PI),
        deg(out.lift),
        abs(out.moment),
        deg(out.moment),
        out.xi,
        out.faces,
        out.change,
        start.elapsed().as_secs_f64()
    );
    out
}

/// `(4 fine - coarse)/3`.
fn extrapolated(coarse: &Run, fine: &Run) -> Run {
    let x = |a: f64, b: f64| (4.0 * b - a) / 3.0;
    let c = |a: C, b: C| (x(a.0, b.0), x(a.1, b.1));
    Run {
        lift: c(coarse.lift, fine.lift),
        moment: c(coarse.moment, fine.moment),
        xi: x(coarse.xi, fine.xi),
        ..*fine
    }
}

fn compare(ch: &mut Checks, id: &str, r: &Run, z: C, limits: [f64; 3]) {
    let (l, m) = closed_form(z, (0.0, 0.0), 0.0);
    for (what, got, want) in [("L1 lift", r.lift, l), ("M1 moment", r.moment, m)] {
        let q = div(got, want);
        ch.at_most(
            &format!("{what} amplitude {id} ({:+.4})", abs(q) - 1.0),
            (abs(q) - 1.0).abs(),
            limits[0],
        );
        ch.at_most(
            &format!("{what} phase {id} ({:+.3} deg)", deg(q)),
            deg(q).abs(),
            limits[1],
        );
    }
    let q = r.xi / -m.1;
    ch.at_most(
        &format!("X1 Xi {id} ({:.4} for {:.4})", r.xi, -m.1),
        (q - 1.0).abs(),
        limits[2],
    );
    ch.row(&format!("X1 sign {id}"), q > 0.0, format!("{q:.3}"));
}

/// 64 and 128 steps and their extrapolation against the closed form: L1, M1, X1, X2, S2.
fn frequency(ch: &mut Checks, section: &mut Section, s: &Setup, k: f64) -> (Run, Run) {
    let a = driven(section, s, "64", k, 64, false);
    let b = driven(section, s, "128", k, 128, false);
    let e = extrapolated(&a, &b);
    compare(ch, &format!("k={k}"), &e, (0.0, k), [0.1, 5.0, 0.1]);
    for r in [&a, &b] {
        ch.at_most(&format!("X2 work k={k}"), r.faces, 1e-2);
    }
    ch.at_most(&format!("S2 step k={k}"), (a.xi / b.xi - 1.0).abs(), 1e-2);
    (a, e)
}

fn differs(id: &str, r: &Run, base: &Run) -> f64 {
    let d = |a: C, b: C| abs(sub(div(a, b), ONE));
    let v = [
        d(r.lift, base.lift),
        d(r.moment, base.moment),
        (r.xi / base.xi - 1.0).abs(),
    ];
    println!(
        "{id}: change of lift {:.2e}, moment {:.2e}, Xi {:.2e}",
        v[0], v[1], v[2]
    );
    v[0].max(v[1]).max(v[2])
}

#[test]
#[ignore = "record of ADR 1576, hosted only"]
fn record_k02() {
    let mut ch = Checks::default();
    let mut section = based(&RECORD);
    let (a, _) = frequency(&mut ch, &mut section, &RECORD, 0.2);
    let s = Setup {
        radius: 0.5 * RECORD.radius,
        ..RECORD
    };
    let r = driven(&mut based(&s), &s, "V4 half the domain", 0.2, 64, false);
    differs("V4", &r, &a);
    ch.finish();
}

#[test]
#[ignore = "record of ADR 1576, hosted only"]
fn record_k05() {
    let mut ch = Checks::default();
    let mut section = based(&RECORD);
    let (a, _) = frequency(&mut ch, &mut section, &RECORD, 0.5);
    let r = driven(&mut section, &RECORD, "E1 with heave", 0.5, 64, true);
    let (l, m) = closed_form((0.0, 0.5), (0.0, 1.0), 0.0);
    let work = m.1 - mul(l, (0.0, -1.0)).1;
    ch.row("E1 the fluid gives energy", -r.xi > 0.0, format!("{:+.4}", -r.xi));
    ch.at_most(
        &format!("E1 value (closed form {work:+.4})"),
        (-r.xi / work - 1.0).abs(),
        0.1,
    );
    ch.at_most("X2 work E1", r.faces, 1e-2);
    let s = Setup {
        alpha0: 2.0 * RECORD.alpha0,
        ..RECORD
    };
    let r = driven(&mut section, &s, "V3 twice the amplitude", 0.5, 64, false);
    ch.at_most("V3", differs("V3", &r, &a), 2e-2);
    ch.finish();
}

#[test]
#[ignore = "record of ADR 1576, hosted only"]
fn record_k10() {
    let mut ch = Checks::default();
    let mut section = based(&RECORD);
    let (a, e) = frequency(&mut ch, &mut section, &RECORD, 1.0);
    let s = Setup {
        scheme: TimeScheme::ImplicitEuler,
        ..RECORD
    };
    let r = driven(&mut section, &s, "S1 Euler", 1.0, 64, false);
    let form = |z| closed_form(z, (0.0, 0.0), 0.0).0;
    let (got, want) = (
        div(r.lift, e.lift),
        div(form(symbol(TimeScheme::ImplicitEuler, 1.0, 64)), form((0.0, 1.0))),
    );
    println!("S1 ratio {got:.4?}, closed form {want:.4?}; Xi {:.4}", r.xi / e.xi);
    ch.at_most("S1", abs(sub(got, want)), 1e-2);
    let s = Setup {
        n_outer: 2 * RECORD.n_outer,
        ..RECORD
    };
    let r = driven(&mut section, &s, "I1 twice the outer iterations", 1.0, 64, false);
    let d = |x: C, y: C| abs(sub(div(x, y), ONE));
    ch.at_most("I1", d(r.lift, a.lift).max(d(r.moment, a.moment)), 1e-2);
    ch.finish();
}

#[test]
#[ignore = "record of ADR 1576, hosted only"]
fn record_section_and_reynolds() {
    let a = driven(&mut based(&RECORD), &RECORD, "64", 0.5, 64, false);
    let thick = Setup {
        e: 0.06,
        d: 0.04,
        ..RECORD
    };
    let r = driven(&mut based(&thick), &thick, "V1 thick", 0.5, 64, false);
    differs("V1", &r, &a);
    let slow = Setup {
        reynolds: 0.25 * RECORD.reynolds,
        ..RECORD
    };
    let r = driven(&mut based(&slow), &slow, "V2 a quarter of Re", 0.5, 64, false);
    differs("V2", &r, &a);
}

#[test]
#[ignore = "record of ADR 1576, hosted only"]
fn record_mesh() {
    let mut ch = Checks::default();
    let a = driven(&mut based(&RECORD), &RECORD, "64", 0.5, 64, false);
    let fine = Setup {
        cells: (RECORD.cells.0 * 3 / 2, RECORD.cells.1 * 3 / 2),
        first: RECORD.first / 1.5,
        ..RECORD
    };
    let r = driven(&mut based(&fine), &fine, "V5 fine", 0.5, 64, false);
    ch.at_most("V5", differs("V5", &r, &a), 3e-2);
    ch.finish();
}

#[test]
fn f1_a_short_coarse_run_is_near_the_closed_form() {
    let mut ch = Checks::default();
    let s = Setup {
        cells: (128, 48),
        radius: 40.0,
        cycles: 3,
        ..RECORD
    };
    let r = driven(&mut based(&s), &s, "F1", 1.0, 32, false);
    compare(&mut ch, "F1", &r, symbol(TimeScheme::Bdf2, 1.0, 32), [0.2, 10.0, 0.2]);
    ch.finish();
}
