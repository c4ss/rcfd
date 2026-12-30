//! A `rotating_frame` source whose speed comes from a motion of `[motions]` (F-1071, ADR 1259): `sources.<n>.motion =
//! <name>` on `pimple`. The frame's terms take the motion's speed at the end of each step, the momentum equation gains
//! `-dOmega/dt x r` in the time scheme's own difference, and the walls named by `laboratory_walls` stay at rest in the
//! laboratory (they move at `-Omega x r` in the frame).
//!
//! A source without the key never reaches this module beyond the empty name in [`check`].

use crate::case::{Case, Diagnostic};
use crate::motions::MOTIONS;
use crate::sim::{get_b, get_f, get_s, get_v};
use rcfd_core::units::Dimension;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{tangential_projection, FixedValue, Profile};
use rcfd_fv::ddt::{self, History};
use rcfd_fv::motion_mesh::{FluidLoad, MotionSource, TimeFn};
use rcfd_fv::pimple::PimpleSolver;
use rcfd_fv::simple::BodyForce;
use rcfd_fv::sixdof::{patch_force_moment_offset, WallLoad};
use rcfd_fv::sources::{face_mask, RotatingFrame};
use rcfd_fv::FvGeometry;
use rcfd_mesh::PatchKind;
use serde_json::Value;

/// The largest sine between a facet of a laboratory wall and the direction it moves in (ADR 1259).
const MAX_FACET_SINE: f64 = 0.1;

fn at(path: impl Into<String>, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path.into(),
        line: None,
        message: message.into(),
    }
}

/// The motion source `n` names; empty = none.
pub(crate) fn motion_of(case: &Case, n: &str) -> String {
    get_s(case, &format!("sources.{n}.motion"))
}

fn names(case: &Case, table: &str) -> Vec<String> {
    case.tree.names(table).unwrap_or_default()
}

fn list(case: &Case, path: &str) -> Vec<String> {
    let v = case.get(path).ok();
    let a = v.as_ref().and_then(Value::as_array);
    a.map_or(Vec::new(), |a| {
        a.iter().filter_map(|s| s.as_str().map(String::from)).collect()
    })
}

fn kind_of(case: &Case, motion: &str) -> String {
    get_s(case, &format!("{MOTIONS}.{motion}.kind"))
}

/// Whether the key `path` holds its default.
pub(crate) fn default(case: &Case, path: &str) -> bool {
    match (case.get(path), case.tree.schema_at(path)) {
        (Ok(v), Ok(s)) => v == s.default_value(),
        _ => true,
    }
}

/// A no-slip wall as written: `velocity = "fixed"` of value 0 without an expression.
fn plain_wall(case: &Case, patch: &str) -> bool {
    let b = format!("boundaries.{patch}");
    get_s(case, &format!("{b}.velocity")) == "fixed"
        && get_v(case, &format!("{b}.velocity_value"), [0.0; 3]) == [0.0; 3]
        && ["x", "y", "z"]
            .iter()
            .all(|c| get_s(case, &format!("{b}.velocity_expression_{c}")).trim().is_empty())
}

/// The checks of `motion` and `laboratory_walls` on source `n` that need the case alone.
pub(crate) fn check(case: &Case, n: &str) -> Vec<Diagnostic> {
    let p = |f: &str| format!("sources.{n}.{f}");
    let motion = motion_of(case, n);
    let walls = list(case, &p("laboratory_walls"));
    if motion.is_empty() {
        if walls.is_empty() {
            return Vec::new();
        }
        return vec![at(
            p("laboratory_walls"),
            "laboratory_walls is for a rotating_frame whose speed comes from a motion; set motion, or give the walls velocity = \"moving_wall\" at the rate -angular_velocity",
        )];
    }
    let (kind, moves) = (get_s(case, &p("type")), kind_of(case, &motion));
    let alg = get_s(case, "solver.algorithm");
    let all = names(case, MOTIONS);
    let solved = moves == "solved";
    let fault = if kind == "mrf" {
        Some("MO006: an mrf zone is a frozen rotor at a constant angular_velocity and cannot take a motion; use type = \"rotating_frame\" with solver.algorithm = \"pimple\", or [mesh.sliding] motion".to_string())
    } else if kind != "rotating_frame" {
        Some(format!(
            "motion is for type = \"rotating_frame\", not for type = \"{kind}\"; remove it"
        ))
    } else if matches!(alg.as_str(), "simple" | "simplec") {
        Some(format!("MO006: a motion needs time steps and solver.algorithm = \"{alg}\" is steady; use pimple, or angular_velocity in place of motion"))
    } else if !all.contains(&motion) {
        Some(format!(
            "no motion '{motion}' in [motions] (the motions: {})",
            all.join(", ")
        ))
    } else if moves == "fixed" {
        Some(format!("MO003: the motion '{motion}' is fixed and cannot turn the frame; make it prescribed or solved, or remove motion"))
    } else if solved && other_solved(case, n) {
        Some(format!("the solved motion '{motion}' is not the only solved motion a technique advances (one rotating frame or [mesh.sliding]); the connected motions are integrated together, by one technique"))
    } else if crate::restart::requested(case)
        && (solved
            || !get_s(case, &format!("{MOTIONS}.{motion}.angle_expression"))
                .trim()
                .is_empty())
    {
        Some("a restart file does not hold the state of a motion; remove restart.from (a prescribed constant angular_velocity restarts)".to_string())
    } else {
        None
    };
    if let Some(message) = fault {
        return vec![at(p("motion"), message)];
    }
    let mut out = Vec::new();
    if crate::motions::translates(case, &motion) {
        out.push(at(
            format!("{MOTIONS}.{motion}.dofs"),
            "a rotating frame turns; a translation moves a dynamic mesh (dynamic_mesh.region_motion)",
        ));
    }
    for key in ["angular_velocity", "rotation_axis", "rotation_origin"] {
        if !default(case, &p(key)) {
            out.push(at(
                p(key),
                format!("{key} is not used with motion: the speed, axis and origin are those of [{MOTIONS}.{motion}]; remove it"),
            ));
        }
    }
    let region = get_s(case, &format!("{MOTIONS}.{motion}.region"));
    let zone = (get_s(case, &p("zone")) == "cell_zone").then(|| get_s(case, &p("cell_zone")));
    if !region.is_empty() && zone.as_ref() != Some(&region) {
        out.push(at(
            format!("{MOTIONS}.{motion}.region"),
            format!("region = \"{region}\" is not the zone of the source '{n}'; leave it empty, or give the source zone = \"cell_zone\" and cell_zone = \"{region}\""),
        ));
    }
    let boundaries = names(case, "boundaries");
    for w in &walls {
        if !boundaries.contains(w) {
            out.push(at(
                p("laboratory_walls"),
                format!(
                    "'{w}' has no entry in [boundaries] (the entries: {})",
                    boundaries.join(", ")
                ),
            ));
        } else if !plain_wall(case, w) {
            out.push(at(
                p("laboratory_walls"),
                format!("'{w}' must be written velocity = \"fixed\" with value 0 and no expression: its velocity in the frame, -Omega x r, is set by the run"),
            ));
        }
    }
    if solved {
        if !get_b(case, &p("centrifugal")) {
            out.push(at(
                p("centrifugal"),
                "a solved motion reads the fluid load from the static pressure, which needs centrifugal = true",
            ));
        }
        let model = get_s(case, "turbulence.model");
        for (on, path) in [
            (!matches!(model.as_str(), "" | "laminar"), "turbulence.model"),
            (crate::rheology::enabled(case), "rheology.model"),
            (crate::properties::viscosity_enabled(case), "properties.viscosity.law"),
        ] {
            if on {
                out.push(at(
                    path,
                    format!("the frame of sources.{n} is turned by a solved motion, whose fluid torque is that of laminar flow with the constant viscosity physics.nu"),
                ));
            }
        }
    }
    out
}

/// Whether another technique than source `n` advances a solved motion.
fn other_solved(case: &Case, n: &str) -> bool {
    let sliding = crate::sim::has_mesh_sliding(case) && kind_of(case, &get_s(case, "mesh.sliding.motion")) == "solved";
    sliding
        || crate::sources::names(case)
            .iter()
            .any(|m| m != n && kind_of(case, &motion_of(case, m)) == "solved")
}

/// What gives the frame its speed.
enum Spin {
    /// A constant speed: the source as with `angular_velocity`, no derivative term.
    Constant,
    /// The angle as a function of time.
    Angle(TimeFn<f64>),
    /// A solved rotation (F-1066) under the fluid torque of the start of the step.
    Solved(Box<dyn MotionSource + Send + Sync>),
}

/// The state of one frame that a motion turns.
pub(crate) struct FrameMotion {
    /// The source's name.
    pub name: String,
    /// The frame at the speed of the end of the current step.
    pub frame: RotatingFrame,
    spin: Spin,
    angle: f64,
    /// `dOmega/dt` of the current step.
    rate: f64,
    /// The accepted speeds.
    hist: History,
    laboratory: Vec<String>,
    /// The faces of the laboratory walls.
    faces: Vec<usize>,
    /// The walls whose fluid torque loads a solved motion.
    load: Vec<String>,
    rho: f64,
    nu: f64,
}

/// The derivative at the end of the quartic through `f(t0 + k h)`, `k = 0..=4` (ADR 1259; `h < 0`: at the start of a step
/// from its end backwards).
fn end_slope(f: &TimeFn<f64>, t0: f64, h: f64) -> f64 {
    let v = |k: f64| f(t0 + k * h);
    (25.0 * v(4.0) - 48.0 * v(3.0) + 36.0 * v(2.0) - 16.0 * v(1.0) + 3.0 * v(0.0)) / (12.0 * h)
}

impl FrameMotion {
    /// The frame of source `n` on the cells `zone`; `None` when the source names no motion.
    pub fn from_case(
        case: &Case,
        n: &str,
        geom: &FvGeometry,
        zone: &[bool],
    ) -> Result<Option<FrameMotion>, Vec<Diagnostic>> {
        let motion = motion_of(case, n);
        if motion.is_empty() {
            return Ok(None);
        }
        let p = |f: &str| format!("sources.{n}.{f}");
        let m = |f: &str| format!("{MOTIONS}.{motion}.{f}");
        let origin = get_v(case, &m("origin"), [0.0; 3]);
        let axis = vec3::unit(get_v(case, &m("axis"), [0.0, 0.0, 1.0]));
        let laboratory = list(case, &p("laboratory_walls"));
        let inside = face_mask(geom, zone);
        let (cf, sf) = (geom.mesh.face_centres(), geom.mesh.face_area_vectors());
        let mut faces = Vec::new();
        for w in &laboratory {
            let Some(patch) = geom.mesh.patch(w) else {
                return Err(vec![at(p("laboratory_walls"), format!("the mesh has no patch '{w}'"))]);
            };
            if patch.faces().any(|f| !inside[f]) {
                return Err(vec![at(
                    p("laboratory_walls"),
                    format!("the patch '{w}' has faces outside the zone of the frame"),
                )]);
            }
            let turning: Vec<Vec3> = patch
                .faces()
                .map(|f| vec3::cross(axis, vec3::sub(cf[f], origin)))
                .collect();
            let areas: Vec<Vec3> = patch.faces().map(|f| sf[f]).collect();
            let sine = tangential_projection(&turning, &areas).1;
            if sine > MAX_FACET_SINE {
                return Err(vec![at(
                    p("laboratory_walls"),
                    format!("the patch '{w}' is no surface of revolution about the motion's axis (sine {sine:.2} between a facet and the turning direction, limit {MAX_FACET_SINE}): it cannot stay at rest in the laboratory on the mesh of a turning frame"),
                )]);
            }
            faces.extend(patch.faces());
        }
        let mut load = Vec::new();
        let expression = m("angle_expression");
        let (spin, omega) = if kind_of(case, &motion) == "solved" {
            let walls: Vec<String> = geom
                .mesh
                .patches()
                .iter()
                .filter(|q| {
                    !matches!(q.kind, PatchKind::Cyclic | PatchKind::Empty)
                        && q.faces().any(|f| inside[f])
                        && plain_wall(case, &q.name)
                        && !laboratory.contains(&q.name)
                })
                .map(|q| q.name.clone())
                .collect();
            // ADR 1233: a mesh of one sector carries one of `2 pi / pitch` equal sectors of the rotor
            let pitch = geom.mesh.patches().iter().find_map(|q| {
                let r = q.rotation.filter(|_| q.kind == PatchKind::Cyclic)?;
                (vec3::norm(vec3::cross(vec3::unit(r.axis), axis)) < 1e-9).then_some(r.angle.abs())
            });
            let drive = crate::motions::drive(case, &motion, origin, axis, pitch)?;
            if let Some(q) = drive.force_patches.iter().find(|q| !walls.contains(q)) {
                return Err(vec![at(
                    m("force_patches"),
                    format!(
                        "'{q}' is not a wall that turns with the frame (the walls: {})",
                        walls.join(", ")
                    ),
                )]);
            }
            if walls.is_empty() {
                return Err(vec![at(
                    p("motion"),
                    format!("no wall loads the solved motion '{motion}': the zone of the frame has no patch with velocity = \"fixed\" of value 0 that is not in laboratory_walls"),
                )]);
            }
            load = if drive.force_patches.is_empty() {
                walls
            } else {
                drive.force_patches
            };
            (Spin::Solved(drive.source), drive.initial_speed)
        } else if let Some(c) = crate::dynmesh::compile_t(case, &expression, Dimension::NONE).map_err(|e| vec![e])? {
            let f: TimeFn<f64> = Box::new(move |t| c.eval(&[0.0, 0.0, 0.0, t]));
            // the slope at the start of the first step, from its end backwards
            let dt = get_f(case, "solver.dt");
            let omega = end_slope(&f, dt, -0.25 * dt);
            (Spin::Angle(f), omega)
        } else {
            (Spin::Constant, get_f(case, &m("angular_velocity")))
        };
        Ok(Some(FrameMotion {
            name: n.to_string(),
            frame: RotatingFrame {
                origin,
                axis,
                omega,
                centrifugal: get_b(case, &p("centrifugal")),
            },
            spin,
            angle: 0.0,
            rate: 0.0,
            hist: History::new(vec![omega]),
            laboratory,
            faces,
            load,
            rho: get_f(case, "physics.rho"),
            nu: get_f(case, "physics.nu"),
        }))
    }

    /// Whether the speed changes in time (such a run has a state that a restart file does not hold).
    pub fn varies(&self) -> bool {
        !matches!(self.spin, Spin::Constant)
    }

    /// The angle [rad] and speed [rad/s] of the end of the step begun last.
    pub fn turn(&self) -> (f64, f64) {
        (self.angle, self.frame.omega)
    }

    /// The laboratory walls move at `-Omega x r` in the frame (the tangential part on each facet, ADR 0072).
    pub fn set_walls(&self, s: &mut PimpleSolver) -> Result<(), String> {
        let g = s.geom.clone();
        let (cf, sf) = (g.mesh.face_centres(), g.mesh.face_area_vectors());
        let w = vec3::scale(self.frame.axis, -self.frame.omega);
        for name in &self.laboratory {
            let patch = g.mesh.patch(name).ok_or_else(|| format!("no patch '{name}'"))?;
            let u: Vec<Vec3> = patch
                .faces()
                .map(|f| vec3::cross(w, vec3::sub(cf[f], self.frame.origin)))
                .collect();
            let areas: Vec<Vec3> = patch.faces().map(|f| sf[f]).collect();
            let u = tangential_projection(&u, &areas).0;
            s.u.set_bc(&g, name, Box::new(FixedValue(Profile::PerFace(u))))
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// The speed of the end of the step `dt` that `s` is about to take, its rate and the walls. A solved motion is advanced
    /// by the fluid torque of the start of the step and waits for [`FrameMotion::accept`].
    pub fn begin(&mut self, s: &mut PimpleSolver, dt: f64) -> Result<(), String> {
        match &mut self.spin {
            Spin::Constant => {
                self.angle = self.frame.omega * (s.time + dt);
                return Ok(());
            }
            Spin::Angle(f) => {
                self.angle = f(s.time + dt);
                self.frame.omega = end_slope(f, s.time, 0.25 * dt);
            }
            Spin::Solved(source) => {
                let about = source.moment_point();
                let load = WallLoad {
                    rho: self.rho,
                    nu: self.nu,
                    nu_face: None,
                    wall_dpdn: None,
                    wall_stress: s.settings.wall_stress,
                };
                let (force, moment) = patch_force_moment_offset(
                    &s.geom,
                    &s.u,
                    &s.p,
                    &load,
                    &self.load,
                    about,
                    s.settings.wall_cell_offset,
                )?;
                let pose = source.trial(s.time, dt, FluidLoad { force, moment })?;
                let turn = pose
                    .turn
                    .ok_or("the motion of a rotating frame needs a turn about its axis")?;
                self.angle = turn.angle;
                self.frame.omega = turn.speed;
            }
        }
        if !self.frame.omega.is_finite() {
            return Err(format!("the frame's speed is {} rad/s", self.frame.omega));
        }
        self.rate = ddt::rate(s.settings.time_scheme, &self.hist, dt, self.frame.omega);
        self.set_walls(s)
    }

    /// The step `dt` begun last was taken.
    pub fn accept(&mut self, dt: f64) {
        if self.varies() {
            self.hist.push(vec![self.frame.omega], dt);
        }
        if let Spin::Solved(source) = &mut self.spin {
            source.accept();
        }
    }

    /// The frame's terms at the velocity `u` (`ub` on the boundary faces), added to `out`.
    pub fn add_force(&self, geom: &FvGeometry, u: &[Vec3], ub: &[Vec3], zone: &[bool], out: &mut BodyForce) {
        if !self.varies() && self.faces.is_empty() {
            return self.frame.add_force(geom, u, ub, zone, out);
        }
        let mut own = BodyForce::uniform(geom, [0.0; 3]);
        self.frame.add_force(geom, u, ub, zone, &mut own);
        if self.varies() {
            self.frame.add_angular_acceleration(geom, self.rate, zone, &mut own);
        }
        // a wall at rest in the laboratory has no absolute acceleration, so the static pressure has no normal gradient there;
        // without the centrifugal term the solved pressure is p - Omega^2 r^2 / 2
        let (cf, sf) = (geom.mesh.face_centres(), geom.mesh.face_area_vectors());
        let (a, o2) = (self.frame.axis, self.frame.omega * self.frame.omega);
        for &f in &self.faces {
            own.face[f] = if self.frame.centrifugal {
                0.0
            } else {
                let r = vec3::sub(cf[f], self.frame.origin);
                let perp = vec3::sub(r, vec3::scale(a, vec3::dot(r, a)));
                -o2 * vec3::dot(perp, sf[f])
            };
        }
        out.add(&own);
    }
}
