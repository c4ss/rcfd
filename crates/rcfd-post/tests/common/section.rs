//! The pitching section of F-1055 (ADR 1576) in laminar flow: its mesh, its motion, the driven run and the comparison with
//! the closed form.
#![allow(dead_code)]

use super::theodorsen::*;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::{move_mesh, set_follow_conditions, set_follow_conditions_bdf2, FollowHistory};
use rcfd_fv::bc::{Bc, BcCtx, FaceCoeffs, FixedValue, Profile};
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
pub struct Checks(pub Vec<String>);

impl Checks {
    pub fn row(&mut self, id: &str, ok: bool, text: String) {
        println!("{id}: {text} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{id}: {text}"));
        }
    }
    pub fn at_most(&mut self, id: &str, value: f64, limit: f64) {
        self.row(id, value <= limit, format!("{value:.4e} (limit {limit:.1e})"));
    }
    pub fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

/// The symbol of a time scheme at `n` steps per cycle.
pub fn symbol(scheme: TimeScheme, k: f64, n: usize) -> C {
    let t = 2.0 * PI / n as f64;
    let (x, x2) = ((t.cos(), -t.sin()), ((2.0 * t).cos(), -(2.0 * t).sin()));
    let d = match scheme {
        TimeScheme::Bdf2 => add(sub((1.5, 0.0), scale(x, 2.0)), scale(x2, 0.5)),
        _ => sub(ONE, x),
    };
    scale(d, k / t)
}

#[derive(Debug, Clone)]
pub struct Setup {
    /// The section: the image of the circle of radius `1 + e + d` about `-e` under `s + 1/s`.
    pub e: f64,
    pub d: f64,
    pub cells: (usize, usize),
    pub radius: f64,
    pub first: f64,
    pub reynolds: f64,
    pub alpha0: f64,
    pub n_outer: usize,
    pub scheme: TimeScheme,
    pub base: BaseSettings,
    pub cycles: usize,
    /// No viscosity and a slip wall (ADR 1586 D3).
    pub slip: bool,
    pub convection: ConvScheme,
    /// Velocity of the fluid far away, and that velocity seen from the section.
    pub far: Vec3,
    pub wind: Vec3,
    /// The whole mesh moves with the section.
    pub rigid: bool,
    /// Relative tolerance of the momentum solver; the pressure solver has ten times it.
    pub tolerance: f64,
}

pub const RECORD: Setup = Setup {
    e: 0.02,
    d: 0.02,
    cells: (256, 112),
    radius: 100.0,
    first: 0.004,
    reynolds: 4e4,
    alpha0: 0.5 * PI / 180.0,
    n_outer: 20,
    scheme: TimeScheme::Bdf2,
    base: BaseSettings {
        dt: 0.2,
        max_steps: 2000,
        settled_steps: 10,
        tolerance: 1e-4,
    },
    cycles: 5,
    slip: false,
    convection: ConvScheme::Central,
    far: [1.0, 0.0, 0.0],
    wind: [1.0, 0.0, 0.0],
    rigid: false,
    tolerance: 1e-6,
};

/// Impermeable moving wall without friction: the normal velocity of the wall, the tangential velocity of the cell.
/// The cell value enters explicitly: the pressure equation takes a face for impermeable only if its velocity has no implicit
/// part (`pressure::pressure_bc`), and without viscosity the implicit part does nothing.
#[derive(Debug, Clone)]
struct MovingSlip(Vec<Vec3>);

impl Bc for MovingSlip {
    fn type_name(&self) -> &'static str {
        "movingSlip"
    }
    fn coeffs(&self, ctx: &BcCtx, comp: usize) -> FaceCoeffs {
        let (n, w) = (ctx.normal, self.0[ctx.local_face]);
        let through = vec3::dot(n, vec3::sub(ctx.cell_value, w));
        FaceCoeffs::from_value(0.0, ctx.cell_value[comp] - n[comp] * through, ctx.dn)
    }
    fn clone_box(&self) -> Box<dyn Bc> {
        Box::new(self.clone())
    }
}

pub struct Saved {
    pub geom: Arc<FvGeometry>,
    pub u: VectorField,
    pub state: PimpleState,
    pub dpdn: Vec<f64>,
    pub wall: Vec<Vec3>,
}

/// The section in a uniform stream; the mesh turns and moves with it near the wall and rests at the outer boundary.
pub struct Section {
    pub flow: PimpleSolver,
    pub reference: Vec<Vec3>,
    /// The share of the section's motion of every mesh point.
    pub weight: Vec<f64>,
    pub ids: Vec<usize>,
    pub faces: Vec<Vec<usize>>,
    pub nu: f64,
    pub slip: bool,
    pub history: FollowHistory,
    pub dpdn: Vec<f64>,
    pub wall: Vec<Vec3>,
    pub saved: Option<Saved>,
}

pub const WALL: &str = "cylinder";

impl Section {
    pub fn new(s: &Setup) -> Self {
        let r0 = 1.0 + s.e + s.d;
        let ratio = expansion_for_end_cell(s.cells.1, s.radius - r0, s.first).unwrap();
        let plain = cylinder_ogrid(s.cells.0, s.cells.1, r0, s.radius, Grading::Expansion(1.0 / ratio), 1.0).unwrap();
        // the wall is rigid out to |s| = 5 and the far tenth is at rest
        let weight = plain
            .points()
            .iter()
            .map(|p| {
                let x = ((p[0].hypot(p[1]) - 5.0) / (0.9 * s.radius - 5.0)).clamp(0.0, 1.0);
                if s.rigid {
                    1.0
                } else {
                    0.5 * (1.0 + (PI * x).cos())
                }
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
        let nu = if s.slip { 1e-12 } else { chord / s.reynolds };
        let mut u = VectorField::uniform("U", &geom, s.far);
        let mut p = ScalarField::uniform("p", &geom, 0.0);
        let far = |value, fixed_on_inflow| {
            Box::new(Freestream {
                u_ref: s.wind,
                value,
                fixed_on_inflow,
            })
        };
        u.set_bc(&geom, "farfield", far(s.far, true)).unwrap();
        p.set_bc(&geom, "farfield", far(vec3::ZERO, false)).unwrap();
        u.set_bc(
            &geom,
            WALL,
            Box::new(FixedValue(Profile::Uniform(vec3::sub(s.far, s.wind)))),
        )
        .unwrap();
        let mut set = PimpleSettings::piso(nu);
        set.convection = s.convection;
        set.n_outer = s.n_outer;
        set.consistent = ConsistentCorrectors {
            enabled: true,
            ..Default::default()
        };
        set.amg_pressure = true;
        set.momentum_solver.tol_rel = s.tolerance;
        set.pressure_solver.tol_rel = 10.0 * s.tolerance;
        let mut flow = PimpleSolver::new(geom, u, p, set);
        flow.set_moving_mesh_time_scheme(s.scheme).unwrap();
        Section {
            flow,
            reference,
            weight,
            ids,
            faces,
            nu,
            slip: s.slip,
            wall: Vec::new(),
            history: FollowHistory::new(),
            dpdn: Vec::new(),
            saved: None,
        }
    }
    /// The most forward and the most aft wall point.
    pub fn ends(&self) -> (usize, usize) {
        let x = |i: &usize| self.reference[self.ids[*i]][0];
        let all = 0..self.ids.len();
        (
            all.clone().min_by(|a, b| x(a).total_cmp(&x(b))).unwrap(),
            all.max_by(|a, b| x(a).total_cmp(&x(b))).unwrap(),
        )
    }
    /// Half chord and mid-chord.
    pub fn chord(&self) -> (f64, f64) {
        let (n, t) = self.ends();
        let (a, b) = (self.reference[self.ids[n]][0], self.reference[self.ids[t]][0]);
        (0.5 * (b - a), 0.5 * (a + b))
    }
    /// One radian of nose-up pitch about mid-chord, to first order.
    pub fn pitch(&self) -> Vec<Vec3> {
        let x0 = self.chord().1;
        self.ids
            .iter()
            .map(|&q| [self.reference[q][1], x0 - self.reference[q][0], 0.0])
            .collect()
    }
    /// One unit upward.
    pub fn heave(&self) -> Vec<Vec3> {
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
            wall: self.wall.clone(),
        });
        Ok(())
    }
    fn restore(&mut self) -> Result<(), String> {
        let s = self.saved.as_ref().ok_or("section: no checkpoint")?;
        self.flow.geom = s.geom.clone();
        self.flow.u = s.u.clone();
        self.flow.restore(&s.state).map_err(|e| e.to_string())?;
        self.dpdn.clone_from(&s.dpdn);
        self.wall.clone_from(&s.wall);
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
        if self.slip && !self.wall.is_empty() {
            // the follow conditions read the velocity of the wall before the step, not that of the fluid along it
            let last = Box::new(FixedValue(Profile::PerFace(self.wall.clone())));
            self.flow.u.set_bc(&old, WALL, last).map_err(|e| e.to_string())?;
        }
        self.dpdn = if self.flow.settings.time_scheme == TimeScheme::Bdf2 {
            set_follow_conditions_bdf2(&mut self.flow.u, &step, &old.mesh, &wall, dt, &mut self.history)?
        } else {
            set_follow_conditions(&mut self.flow.u, &step, &old.mesh, &wall, dt)?
        };
        if self.slip {
            let all = self.flow.u.boundary_values(&step.geom);
            let ni = step.geom.n_internal;
            self.wall = step
                .geom
                .mesh
                .patch(WALL)
                .unwrap()
                .faces()
                .map(|f| all[f - ni])
                .collect();
            let slip = Box::new(MovingSlip(self.wall.clone()));
            self.flow.u.set_bc(&step.geom, WALL, slip).map_err(|e| e.to_string())?;
        }
        self.flow
            .step_ale_with_walls(dt, step.geom, step.mesh_flux, self.dpdn.clone())?;
        self.flow.undiverged()?;
        self.forces()
    }
}

/// One driven run: lift and moment per radian (`rho U^2 b`, `rho U^2 b^2`), `Xi`, and the two checks of the run itself.
#[derive(Debug, Clone, Copy)]
pub struct Run {
    pub lift: C,
    pub moment: C,
    pub xi: f64,
    pub faces: f64,
    pub change: f64,
}

/// The base state, kept as the checkpoint every driven run starts from.
pub fn based(s: &Setup) -> Section {
    let mut section = Section::new(s);
    let start = Instant::now();
    // the start of the stream at the wall needs a small step (amendment 1)
    let rest = vec![vec3::ZERO; section.ids.len()];
    for _ in 0..40 {
        section.advance(0.02, &rest).unwrap();
    }
    let (steps, change) = converge_base(&mut section, &s.base).unwrap();
    println!(
        "base: {steps} steps, last change {change:.1e}, {:.0} s",
        start.elapsed().as_secs_f64()
    );
    section.checkpoint().unwrap();
    section
}

/// Pitch about mid-chord at `k`, `n` steps per cycle; with `heave` the section also moves down by `i` half chords per radian.
pub fn driven(section: &mut Section, s: &Setup, label: &str, k: f64, n: usize, heave: bool) -> Run {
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
    let pitch = history.response(0, 1.0).unwrap();
    let moment = pitch.harmonic;
    // of the pitch alone; with heave `xi` below has the work of both
    let each = pitch
        .cycles
        .iter()
        .map(|c| format!("{:.4}", -c.quadrature / (s.alpha0 * b * b)));
    println!(
        "damping of the pitch, cycle by cycle: {}",
        each.collect::<Vec<_>>().join(" ")
    );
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
pub fn extrapolated(coarse: &Run, fine: &Run) -> Run {
    let x = |a: f64, b: f64| (4.0 * b - a) / 3.0;
    let c = |a: C, b: C| (x(a.0, b.0), x(a.1, b.1));
    Run {
        lift: c(coarse.lift, fine.lift),
        moment: c(coarse.moment, fine.moment),
        xi: x(coarse.xi, fine.xi),
        ..*fine
    }
}

pub fn compare(ch: &mut Checks, id: &str, r: &Run, z: C, limits: [f64; 3]) {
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
    if limits[2].is_finite() {
        ch.at_most(
            &format!("X1 Xi {id} ({:.4} for {:.4})", r.xi, -m.1),
            (q - 1.0).abs(),
            limits[2],
        );
    } else {
        println!("X1 Xi {id}: {:.4} for {:.4}, recorded", r.xi, -m.1);
    }
    ch.row(&format!("X1 sign {id}"), q > 0.0, format!("{q:.3}"));
}
