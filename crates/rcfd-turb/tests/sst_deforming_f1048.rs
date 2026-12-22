//! F-1048 (ADR 1295): k-omega SST on a mesh that moves or deforms (`step_ale_with_walls`) and on the rotor that turns while its
//! walls deform (`DeformingRotorJoin`). Checks F and FC (the decaying free stream of ADR 0931 D7), C (a channel whose
//! interior points move), B (the breathing cylinder), Z and K (no displacement), E (refusals). Limits as registered in ADR
//! 1295 before this code ran; each test prints its numbers and `met` or `MISSED` before its assertion.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::move_mesh;
use rcfd_fv::bc::{FixedValue, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::motion_mesh::{
    step_explicit, DeformingRotorJoin, FluidLoad, MeshTechnique, Pose, Prescribed, SlidingJoin, SlidingPair, StepData,
    WallDisplacement,
};
use rcfd_fv::pimple::closure::{SlidingClosure, SlidingMove};
use rcfd_fv::pimple::{OuterUpdate, PimpleSettings, PimpleSolver};
use rcfd_fv::smoothing::SmoothingMethod;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{box_2d_graded, box_mesh, cylinder_ogrid, Grading};
use rcfd_mesh::motion::Pose as Placement;
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_mesh::Mesh;
use rcfd_turb::sst::SstWallMode;
use rcfd_turb::wall::wall_distance;
use rcfd_turb::KOmegaSst;
use std::f64::consts::{PI, TAU};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

const Z: Vec3 = [0.0, 0.0, 1.0];
const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-13,
    max_iter: 5000,
};
const TIGHTER: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-14,
    max_iter: 5000,
};

type Shared = Arc<Mutex<KOmegaSst>>;

fn lock(m: &Shared) -> MutexGuard<'_, KOmegaSst> {
    m.lock().unwrap()
}

/// The model lent to the solver; `free` names a wall that keeps a zero gradient of omega (the free stream).
struct Lent {
    model: Shared,
    free: Option<&'static str>,
    /// The time of the moves to a new mesh [s].
    renewal: Arc<Mutex<f64>>,
}

impl SlidingClosure for Lent {
    fn install(&mut self, step: &SlidingMove) -> Result<Vec<f64>, String> {
        let mut m = lock(&self.model);
        let t = Instant::now();
        m.move_to(step).map_err(|e| e.to_string())?;
        *self.renewal.lock().unwrap() += t.elapsed().as_secs_f64();
        if let Some(wall) = self.free {
            m.omega.set_bc(step.geom, wall, Box::new(ZeroGradient)).unwrap();
        }
        Ok(m.nu_face())
    }
    fn sweep(&mut self, u: &VectorField, relative_flux: &[f64]) -> Vec<f64> {
        let mut m = lock(&self.model);
        m.update(u, relative_flux);
        m.nu_face()
    }
    fn save(&mut self) -> Result<(), String> {
        Err("not kept".into())
    }
    fn rewind(&mut self) -> Result<(), String> {
        Err("not kept".into())
    }
}

/// A solver with its model.
struct Run {
    s: PimpleSolver,
    model: Shared,
    free: Option<&'static str>,
    renewal: Arc<Mutex<f64>>,
}

impl Run {
    fn new(s: PimpleSolver, model: KOmegaSst, free: Option<&'static str>) -> Run {
        let mut model = model;
        model.solver = TIGHTER;
        if let Some(wall) = free {
            model.omega.set_bc(&s.geom, wall, Box::new(ZeroGradient)).unwrap();
        }
        Run {
            s,
            model: Arc::new(Mutex::new(model)),
            free,
            renewal: Arc::default(),
        }
    }

    /// One step on the mesh at rest, as the case tree takes it: the sweeps in the hook of the outer iterations.
    fn at_rest(&mut self, dt: f64) {
        let mut m = lock(&self.model);
        m.begin_step(dt, self.s.settings.time_scheme);
        self.s.nu_face = Some(m.nu_face());
        let mut hook = |u: &VectorField, phi: &[f64]| {
            m.update(u, phi);
            OuterUpdate {
                nu_face: Some(m.nu_face()),
                ..OuterUpdate::default()
            }
        };
        self.s.step_with(dt, Some(&mut hook));
    }

    /// One step `step` of the solver with the model lent.
    fn lent<T>(&mut self, dt: f64, step: impl FnOnce(&mut PimpleSolver) -> Result<T, String>) -> Result<T, String> {
        lock(&self.model).begin_step(dt, self.s.settings.time_scheme);
        let lent = Lent {
            model: self.model.clone(),
            free: self.free,
            renewal: self.renewal.clone(),
        };
        self.s.with_sliding_closure(Box::new(lent), step)
    }

    /// One moving-mesh step to the points `points`.
    fn moved(&mut self, dt: f64, points: Vec<Vec3>) {
        let st = move_mesh(&self.s.geom, points, dt).unwrap();
        self.lent(dt, |s| s.step_ale(dt, st.geom, st.mesh_flux)).unwrap();
    }

    fn fields(&self) -> [Vec<f64>; 3] {
        let m = lock(&self.model);
        [m.k.values.clone(), m.omega.values.clone(), m.nut.clone()]
    }

    /// The largest `abs(q - mean)/mean` of k and omega.
    fn spread(&self) -> f64 {
        let [k, w, _] = self.fields();
        let of = |q: &[f64]| {
            let mean = q.iter().sum::<f64>() / q.len() as f64;
            q.iter().fold(0.0, |a, x| larger(a, (x - mean).abs() / mean))
        };
        larger(of(&k), of(&w))
    }

    /// The largest relative difference of k and omega to those of `rest`.
    fn against(&self, rest: &Run) -> f64 {
        let ([k, w, _], [k0, w0, _]) = (self.fields(), rest.fields());
        let of = |a: &[f64], b: &[f64]| a.iter().zip(b).fold(0.0, |e, (x, y)| larger(e, (x - y).abs() / y));
        larger(of(&k, &k0), of(&w, &w0))
    }
}

/// NaN counts as infinite.
fn larger(a: f64, b: f64) -> f64 {
    if b.is_nan() {
        f64::INFINITY
    } else {
        a.max(b)
    }
}

fn worst(m: &mut f64, x: f64) {
    *m = larger(*m, x);
}

/// The largest difference over the largest value of `b`.
fn relative(a: &[f64], b: &[f64]) -> f64 {
    let e = a.iter().zip(b).fold(0.0, |e, (x, y)| larger(e, (x - y).abs()));
    e / b.iter().fold(0.0f64, |m, y| m.max(y.abs()))
}

fn flat(v: &[Vec3]) -> Vec<f64> {
    v.iter().flatten().copied().collect()
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

fn geom_of(m: &Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(m.clone())).unwrap())
}

fn settings(nu: f64, outer: usize, correctors: usize, scheme: ConvScheme) -> PimpleSettings {
    let mut s = if outer == 1 {
        PimpleSettings::piso(nu)
    } else {
        PimpleSettings::pimple(nu, outer)
    };
    s.convection = scheme;
    s.non_orth_correctors = correctors;
    s.momentum_solver = TIGHT;
    s.pressure_solver = TIGHT;
    s
}

/// The free stream `u0` on every patch of `mesh`, k = 1 and omega = 2, with the model's wall `wall`.
fn free_stream(mesh: &Mesh, u0: Vec3, wall: &'static str, set: PimpleSettings) -> Run {
    let g = geom_of(mesh);
    let mut u = VectorField::uniform("U", &g, u0);
    for p in g.mesh.patches().iter().filter(|p| !g.empty[p.start]) {
        u.set_bc(&g, &p.name, Box::new(FixedValue::vector(u0))).unwrap();
    }
    let p = ScalarField::uniform("p", &g, 0.0);
    let model = KOmegaSst::new(g.clone(), set.nu, &[wall], 1.0, 2.0).unwrap();
    Run::new(PimpleSolver::new(g, u, p, set), model, Some(wall))
}

// ---------------------------------------------------------------- F: the free stream under the deformations of G2

type Motion = Box<dyn Fn(&Mesh, f64) -> Vec<Vec3>>;

/// The motions of ADR 0033 G2.
fn motions() -> Vec<(&'static str, Motion)> {
    let centre = [0.5, 0.4, 0.3];
    let each = |f: Box<dyn Fn(Vec3, f64) -> Vec3>| -> Motion {
        Box::new(move |m: &Mesh, t: f64| m.points().iter().map(|&p| f(p, t)).collect())
    };
    vec![
        (
            "translation",
            each(Box::new(|p, t| vec3::add(p, vec3::scale([0.4, -0.3, 0.2], t)))),
        ),
        (
            "rotation",
            each(Box::new(move |p, t| {
                let pose = Placement {
                    origin: centre,
                    axis: Z,
                    angle: t,
                    translation: vec3::ZERO,
                };
                pose.apply(p)
            })),
        ),
        (
            "oscillation",
            each(Box::new(|p, t| vec3::add(p, [0.05 * (TAU * t / 0.5).sin(), 0.0, 0.0]))),
        ),
        (
            "expansion",
            each(Box::new(move |p, t| {
                let s = 1.0 + 0.2 * (TAU * t / 0.5).sin();
                vec3::add(centre, vec3::scale(vec3::sub(p, centre), s))
            })),
        ),
    ]
}

#[test]
fn f_free_stream_under_the_deformations_of_g2() {
    let mesh = box_mesh(
        [5, 4, 3],
        [1.0, 0.8, 0.6],
        [Grading::Expansion(2.0), Grading::Symmetric(2.0), Grading::Uniform],
    )
    .unwrap();
    let (u0, dt, steps) = ([1.0, 0.5, -0.25], 0.05, 10);
    let mut ok = true;
    for (alg, outer) in [("piso", 1), ("pimple", 3)] {
        let run = || free_stream(&mesh, u0, "xmin", settings(1e-3, outer, 1, ConvScheme::Central));
        let mut rest = run();
        (0..steps).for_each(|_| rest.at_rest(dt));
        for (name, motion) in motions() {
            let mut r = run();
            let mut spread = 0.0;
            for n in 1..=steps {
                r.moved(dt, motion(&mesh, n as f64 * dt));
                worst(&mut spread, r.spread());
            }
            let against = r.against(&rest);
            let [k, w, _] = r.fields();
            let s = 1.0 + 0.075 * 2.0 * steps as f64 * dt;
            let (we, ke) = (2.0 / s, s.powf(-0.09 / 0.075));
            let mut closed = 0.0;
            for c in 0..k.len() {
                worst(&mut closed, (k[c] / ke - 1.0).abs());
                worst(&mut closed, (w[c] / we - 1.0).abs());
            }
            let who = format!("{alg}, {name}");
            ok &= met("F1", spread <= 1e-10, format!("{who}: spread {spread:.2e} (1e-10)"));
            ok &= met(
                "F2",
                against <= 1e-12,
                format!("{who}: against rest {against:.2e} (1e-12)"),
            );
            ok &= met("F3", closed <= 5e-3, format!("{who}: closed form {closed:.2e} (5e-3)"));
        }
    }
    assert!(ok);
}

// ---------------------------------------------------------------- FC: the free stream under the composed motion

/// The pair of ADR 0216.
fn pair() -> SlidingInterface {
    let a = cylinder_ogrid(144, 8, 1.0, 1.5, Grading::Uniform, 0.1).unwrap();
    let b = cylinder_ogrid(120, 8, 1.5, 2.0, Grading::Uniform, 0.1).unwrap();
    SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap()
}

fn join_at(angle: f64, at_rest: bool, nu: f64) -> SlidingJoin {
    let iface = pair();
    let mut cur = iface.mesh_at(angle).unwrap();
    let n = cur.n_rotor_cells();
    cur.mesh.add_cell_zone("rotor", (0..n).collect()).unwrap();
    let walls = vec!["cylinder".to_string()];
    SlidingJoin::new(SlidingPair::Annulus { iface, cur }, walls, at_rest, 1.0, nu)
}

/// The deforming rotor of `join` that takes a turbulence closure.
fn deforming(join: SlidingJoin, d: WallDisplacement) -> DeformingRotorJoin {
    let wall = vec!["cylinder".to_string()];
    let mut j = DeformingRotorJoin::new(join, wall, d, &[], SmoothingMethod::Laplacian, TIGHTER, 0.0).unwrap();
    j.set_turbulence_closure(true);
    j
}

fn source(angle: impl Fn(f64) -> f64 + Send + Sync + 'static) -> Prescribed {
    Prescribed::new(vec3::ZERO, Z, Box::new(angle), Box::new(|_| vec3::ZERO))
}

fn radial(x: Vec3) -> Vec3 {
    vec3::unit([x[0], x[1], 0.0])
}

/// The wavy wall of ADR 1290.
fn wavy(x: Vec3, t: f64) -> Vec3 {
    let (s, phi, r) = ((4.0 * t).sin(), x[1].atan2(x[0]), radial(x));
    let radially = vec3::scale(r, 0.1 * s * (1.0 + 0.5 * (3.0 * phi).cos()));
    let around = vec3::scale(vec3::cross(Z, r), 0.05 * s * (2.0 * phi).sin());
    let d = vec3::add(radially, around);
    [d[0], d[1], 0.0]
}

/// Largest `abs(V1 - V0 - dt sum m) / V1`, formed here.
fn balance(m1: &Mesh, v0: &[f64], flux: &[f64], dt: f64) -> f64 {
    let mut s = vec![0.0; m1.n_cells()];
    for (f, x) in flux.iter().enumerate() {
        s[m1.owner()[f]] += x * dt;
        if f < m1.n_internal_faces() {
            s[m1.neighbour()[f]] -= x * dt;
        }
    }
    let v = m1.cell_volumes().iter().enumerate();
    v.fold(0.0, |e, (c, v1)| larger(e, (v1 - v0[c] - s[c]).abs() / v1))
}

/// A deforming rotor that records the volume balance and, with `through`, lets that uniform flow through its wall.
struct Watched {
    join: DeformingRotorJoin,
    through: Option<Vec3>,
    balance: f64,
}

impl MeshTechnique for Watched {
    fn step_data(&mut self, s: &mut PimpleSolver, pose: &Pose, dt: f64) -> Result<StepData, String> {
        let v0 = s.geom.mesh.cell_volumes().to_vec();
        let data = self.join.step_data(s, pose, dt)?;
        let (g, flux) = match &data {
            StepData::Sliding(st, _) => (st.geom.clone(), &st.mesh_flux),
            StepData::Moved { geom, mesh_flux, .. } => (geom.clone(), mesh_flux),
            _ => return Err("another step than the technique's".into()),
        };
        worst(&mut self.balance, balance(&g.mesh, &v0, flux, dt));
        let Some(u0) = self.through else {
            return Ok(data);
        };
        s.u.set_bc(&g, "cylinder", Box::new(FixedValue::vector(u0)))
            .map_err(|e| e.to_string())?;
        Ok(match data {
            StepData::Sliding(st, _) => StepData::Sliding(st, Vec::new()),
            other => other,
        })
    }
    fn load(&self, s: &PimpleSolver, about: Vec3) -> Result<FluidLoad, String> {
        self.join.load(s, about)
    }
    fn accept(&mut self) {
        self.join.accept();
    }
}

#[test]
fn fc_free_stream_under_the_composed_motion() {
    let (u0, dt, steps) = ([1.0, 0.5, 0.0], 0.01, 60);
    let mut tech = Watched {
        join: deforming(join_at(0.0, false, 1e-3), Box::new(wavy)),
        through: Some(u0),
        balance: 0.0,
    };
    let run = |m: &Mesh| free_stream(m, u0, "cylinder", settings(1e-3, 1, 6, ConvScheme::Central));
    let (mut r, mut rest) = (run(tech.join.mesh()), run(tech.join.mesh()));
    let first = lock(&r.model).wall_distance().to_vec();
    let mut src = source(|t| t + 0.3 * (5.0 * t).sin());
    let (mut spread, clock) = (0.0, Instant::now());
    for _ in 0..steps {
        r.lent(dt, |s| step_explicit(&mut src, &mut tech, s, dt)).unwrap();
        worst(&mut spread, r.spread());
    }
    let total = clock.elapsed().as_secs_f64() / steps as f64;
    (0..steps).for_each(|_| rest.at_rest(dt));
    let against = r.against(&rest);
    let now = lock(&r.model).wall_distance().to_vec();
    let fresh = wall_distance(&r.s.geom.mesh, &["cylinder"]).unwrap();
    let apart = |a: &[f64], b: &[f64]| a.iter().zip(b).fold(0.0, |e, (x, y)| larger(e, (x - y).abs()));
    let (stale, change) = (apart(&now, &fresh), apart(&now, &first));
    let mut ok = met("FC1", spread <= 1e-10, format!("spread {spread:.2e} (1e-10)"));
    ok &= met("FC2", against <= 1e-12, format!("against rest {against:.2e} (1e-12)"));
    ok &= met(
        "FC3",
        tech.balance <= 1e-12,
        format!("volume balance {:.2e} (1e-12)", tech.balance),
    );
    ok &= met(
        "FC4",
        stale <= 1e-12 && change >= 0.01,
        format!("wall distance {stale:.2e} m (1e-12), changed by {change:.3} m (at least 0.01)"),
    );
    let renewal = *r.renewal.lock().unwrap() / steps as f64;
    println!("FZ: the model's move to the new mesh {renewal:.2e} s of a step of {total:.2e} s (recorded)");
    assert!(ok);
}

// ---------------------------------------------------------------- C: a channel whose interior points move

/// The wall force and the shear of every face of both walls, per unit of density.
fn wall_shear(r: &Run) -> [Vec<f64>; 2] {
    let g = &r.s.geom;
    let nu = r.s.nu_face.as_ref().unwrap();
    ["ymin", "ymax"].map(|w| {
        let faces = g.mesh.patch(w).unwrap().faces();
        faces
            .map(|f| nu[f] * r.s.u.values[g.mesh.owner()[f]][0] / g.dn[f - g.n_internal])
            .collect()
    })
}

fn channel(name: &str, ny: usize, grading: Grading, nu: f64, mode: SstWallMode) -> bool {
    let (dt, start, steps) = (0.02, 600, 100);
    let mesh = box_2d_graded(40, ny, 4.0, 1.0, [Grading::Uniform, grading], false, false).unwrap();
    let run = || {
        let g = geom_of(&mesh);
        let mut u = VectorField::uniform("U", &g, [1.0, 0.0, 0.0]);
        for (patch, v) in [("xmin", 1.0), ("ymin", 0.0), ("ymax", 0.0)] {
            u.set_bc(&g, patch, Box::new(FixedValue::vector([v, 0.0, 0.0])))
                .unwrap();
        }
        let mut p = ScalarField::uniform("p", &g, 0.0);
        p.set_bc(&g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
        let (k0, w0) = (0.005, 5.0);
        let mut m = KOmegaSst::new(g.clone(), nu, &["ymin", "ymax"], k0, w0).unwrap();
        m.set_wall_mode(mode).unwrap();
        m.k.set_bc(&g, "xmin", Box::new(FixedValue::scalar(k0))).unwrap();
        m.omega.set_bc(&g, "xmin", Box::new(FixedValue::scalar(w0))).unwrap();
        let set = settings(nu, 3, 3, ConvScheme::LinearUpwind);
        Run::new(PimpleSolver::new(g, u, p, set), m, None)
    };
    let (mut r, mut rest) = (run(), run());
    for _ in 0..start {
        r.at_rest(dt);
        rest.at_rest(dt);
    }
    let before = wall_shear(&rest);
    let (mut force, mut face, mut height) = (0.0, 0.0, 0.0);
    let dn0 = rest.s.geom.dn.clone();
    for n in 1..=steps {
        let s = (PI * n as f64 * dt).sin();
        let at = |x: &Vec3| {
            let e = s * (PI * x[0] / 4.0).sin().powi(2) * (PI * x[1]).sin().powi(2);
            vec3::add(*x, [0.08 * e, 0.02 * e, 0.0])
        };
        r.moved(dt, mesh.points().iter().map(at).collect());
        rest.at_rest(dt);
        for (a, b) in wall_shear(&r).iter().zip(&wall_shear(&rest)) {
            let sum = |v: &[f64]| v.iter().sum::<f64>();
            worst(&mut force, (sum(a) / sum(b) - 1.0).abs());
            for (x, y) in a.iter().zip(b) {
                worst(&mut face, (x / y - 1.0).abs());
            }
        }
        for w in ["ymin", "ymax"] {
            for f in r.s.geom.mesh.patch(w).unwrap().faces() {
                let i = f - r.s.geom.n_internal;
                worst(&mut height, (r.s.geom.dn[i] / dn0[i] - 1.0).abs());
            }
        }
    }
    let after = wall_shear(&rest);
    let drift = relative(&flat2(&after), &flat2(&before));
    let y = lock(&rest.model).y_plus().iter().fold(0.0f64, |m, y| m.max(*y));
    println!(
        "{name}: largest y+ {y:.2}, wall-cell height changed by {height:.2e}, drift of the run at rest {drift:.2e}"
    );
    println!(
        "{name}: shear at rest of the lower wall {:.3e} to {:.3e}",
        after[0][0], after[0][39]
    );
    met("C1", force <= 1e-2, format!("{name}: wall force {force:.2e} (1e-2)"))
        & met("C2", face <= 3e-2, format!("{name}: worst wall face {face:.2e} (3e-2)"))
}

fn flat2(v: &[Vec<f64>; 2]) -> Vec<f64> {
    v.iter().flatten().copied().collect()
}

#[test]
fn c_channel_with_moving_interior_points() {
    let w = channel("CW", 16, Grading::Uniform, 1e-4, SstWallMode::Automatic);
    let l = channel("CL", 40, Grading::Symmetric(4.0), 1e-3, SstWallMode::LowRe);
    assert!(w & l);
}

// ---------------------------------------------------------------- B: the breathing cylinder

/// The solver of ADR 1290 on `mesh` from `start`: the wall at rest, a pressure outlet at the outer boundary.
fn cylinder(mesh: &Mesh, set: PimpleSettings, start: impl Fn(Vec3) -> Vec3) -> Run {
    let g = geom_of(mesh);
    let mut u = VectorField::from_fn("U", &g, start);
    u.set_bc(&g, "cylinder", Box::new(FixedValue::vector(vec3::ZERO)))
        .unwrap();
    u.set_bc(&g, "farfield", Box::new(ZeroGradient)).unwrap();
    let mut p = ScalarField::uniform("p", &g, 0.0);
    p.set_bc(&g, "farfield", Box::new(FixedValue::scalar(0.0))).unwrap();
    let model = KOmegaSst::new(g.clone(), set.nu, &["cylinder"], 0.01, 5.0).unwrap();
    Run::new(PimpleSolver::new(g, u, p, set), model, None)
}

#[test]
fn b_breathing_cylinder_with_sst() {
    let (dt, steps) = (1.0 / 800.0, 480);
    let a = |t: f64| 1.0 + 0.1 * (1.0 - (TAU * t).cos());
    let breathe = move |x: Vec3, t: f64| vec3::scale([x[0], x[1], 0.0], a(t) - 1.0);
    let mut tech = Watched {
        join: deforming(join_at(0.0, true, 1e-3), Box::new(breathe)),
        through: None,
        balance: 0.0,
    };
    let set = settings(1e-3, 2, 6, ConvScheme::LinearUpwind);
    let mut r = cylinder(tech.join.mesh(), set, |_| vec3::ZERO);
    let mut src = source(|t| 2.0 * t);
    let (mut k_flux, mut speed, mut sound) = (0.0, 0.0, true);
    for n in 1..=steps {
        r.lent(dt, |s| step_explicit(&mut src, &mut tech, s, dt)).unwrap();
        let [k, w, nut] = r.fields();
        sound &= (k.iter().chain(&w)).all(|x| *x > 0.0 && x.is_finite()) && nut.iter().all(|x| x.is_finite());
        worst(&mut k_flux, lock(&r.model).interface_k_balance().unwrap());
        let t = n as f64 * dt;
        let v = a(t) * 0.1 * TAU * (TAU * t).sin();
        for (u, x) in r.s.u.values.iter().zip(r.s.geom.mesh.cell_centres()) {
            let exact = vec3::scale(radial(*x), v / x[0].hypot(x[1]));
            worst(&mut speed, vec3::norm(vec3::sub(*u, exact)) / (0.2 * PI));
        }
    }
    let [k, _, nut] = r.fields();
    let top = |v: &[f64]| v.iter().fold(0.0f64, |m, x| m.max(*x));
    println!(
        "B3: velocity against a a'/r {speed:.3e} (recorded); at the end largest k {:.3e}, nu_t {:.3e}",
        top(&k),
        top(&nut)
    );
    let mut ok = met(
        "B1",
        tech.balance <= 1e-12,
        format!("volume balance {:.2e} (1e-12)", tech.balance),
    );
    ok &= met(
        "B2",
        sound && k_flux <= 1e-10,
        format!("k and omega positive and finite {sound}, k flux balance {k_flux:.2e} (1e-10)"),
    );
    assert!(ok);
}

// ---------------------------------------------------------------- Z, K: no displacement

/// A field without divergence, zero on both walls (ADR 1290).
fn vortices(x: Vec3) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let q = (r * r - 1.0) * (4.0 - r * r);
    let ur = 0.09 * q * q / r * (3.0 * t).cos();
    let ut = -0.12 * q * r * (5.0 - 2.0 * r * r) * (3.0 * t).sin();
    [ur * t.cos() - ut * t.sin(), ur * t.sin() + ut * t.cos(), 0.0]
}

/// Velocity, pressure, flux, k, omega, nu_t.
fn state(r: &Run) -> [Vec<f64>; 6] {
    let [k, w, nut] = r.fields();
    [flat(&r.s.u.values), r.s.p.values.clone(), r.s.phi.clone(), k, w, nut]
}

#[test]
fn z_zero_displacement_is_the_sliding_join() {
    let dt = 0.005;
    let set = || settings(1e-3, 2, 6, ConvScheme::Central);
    let mut plain = join_at(0.0, false, 1e-3);
    let mut a = cylinder(plain.mesh(), set(), vortices);
    let mut tech = deforming(join_at(0.0, false, 1e-3), Box::new(|_, _| vec3::ZERO));
    let mut b = cylinder(tech.mesh(), set(), vortices);
    for _ in 0..10 {
        a.lent(dt, |s| step_explicit(&mut source(|t| 2.0 * t), &mut plain, s, dt))
            .unwrap();
        b.lent(dt, |s| step_explicit(&mut source(|t| 2.0 * t), &mut tech, s, dt))
            .unwrap();
    }
    let bits = |r: &Run| -> Vec<u64> { state(r).iter().flatten().map(|x| x.to_bits()).collect() };
    assert!(met("Z", bits(&a) == bits(&b), "equal bits after 10 steps".into()));
}

#[test]
fn k_rotor_at_rest_with_the_kept_flux_is_the_frozen_join() {
    let (dt, angle) = (0.005, 0.0123);
    let mut join = join_at(angle, false, 1e-3);
    join.set_keep_interface_flux(true);
    let mut tech = deforming(join, Box::new(|_, _| vec3::ZERO));
    let set = || settings(1e-3, 2, 6, ConvScheme::Central);
    let mut a = cylinder(tech.mesh(), set(), vortices);
    let mut b = cylinder(tech.mesh(), set(), vortices);
    for _ in 0..10 {
        a.lent(dt, |s| step_explicit(&mut source(move |_| angle), &mut tech, s, dt))
            .unwrap();
        b.at_rest(dt);
    }
    let (x, y) = (state(&a), state(&b));
    let mut ok = true;
    for (i, name) in ["velocity", "pressure", "flux", "k", "omega", "nu_t"]
        .iter()
        .enumerate()
    {
        let e = relative(&x[i], &y[i]);
        if *name == "flux" {
            println!("K: flux {e:.2e} (recorded)");
            continue;
        }
        ok &= met("K", e <= 1e-12, format!("{name} {e:.2e} (1e-12)"));
    }
    assert!(ok);
}

// ---------------------------------------------------------------- E: refusals

#[test]
fn e_refusals_by_name() {
    let refused = |what: &str, r: Result<(), String>, parts: &[&str]| {
        let text = r.err().unwrap_or_else(|| "NOT REFUSED".into());
        met("E", parts.iter().all(|p| text.contains(p)), format!("{what}: {text}"))
    };
    let (dt, angle) = (0.005, 0.01);
    let set = || settings(1e-3, 1, 6, ConvScheme::Central);

    // BDF2 with a closure in the moving-mesh step
    let mesh = box_mesh([5, 4, 3], [1.0, 0.8, 0.6], [Grading::Uniform; 3]).unwrap();
    let mut r = free_stream(&mesh, [1.0, 0.5, -0.25], "xmin", set());
    r.s.set_moving_mesh_time_scheme(TimeScheme::Bdf2).unwrap();
    r.s.settings.time_scheme = TimeScheme::Bdf2;
    let points: Vec<Vec3> = mesh.points().iter().map(|p| vec3::add(*p, [0.01, 0.0, 0.0])).collect();
    let st = move_mesh(&r.s.geom, points, dt).unwrap();
    let (geom, before) = (r.s.geom.clone(), state(&r));
    let said = r.lent(dt, |s| s.step_ale(dt, st.geom, st.mesh_flux)).map(|_| ());
    let mut ok = refused("BDF2", said, &["BDF2", "turbulence"]);
    let same = Arc::ptr_eq(&geom, &r.s.geom) && before == state(&r) && r.s.time == 0.0;
    ok &= met("E", same, "the solver after the refusal".into());

    // the opt-in of the deforming rotor: off for a new join, and never for a face viscosity alone
    let mut tech = deforming(join_at(0.0, false, 1e-3), Box::new(wavy));
    let mut r = cylinder(tech.mesh(), set(), vortices);
    tech.set_turbulence_closure(false);
    let mut src = source(move |t| angle + t);
    let said = r.lent(dt, |s| step_explicit(&mut src, &mut tech, s, dt)).map(|_| ());
    ok &= refused("no opt-in", said, &["turbulence", "wall distance"]);
    tech.set_turbulence_closure(true);
    r.s.nu_face = Some(vec![1e-3; r.s.geom.mesh.n_faces()]);
    let said = step_explicit(&mut src, &mut tech, &mut r.s, dt).map(|_| ());
    ok &= refused("a face viscosity alone", said, &["turbulence", "wall distance"]);
    assert!(ok);
}
