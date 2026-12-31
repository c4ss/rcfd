//! The case key `[mesh.overset]` (F-312, ADR 1163): one overset component, an O-grid about a circular cylinder, moving
//! rigidly over the static background of `mesh.generator = "box_2d"` through the overset coupling of F-134
//! (`rcfd_mesh::overset`, `rcfd_fv::overset::OversetSolver`, ADR 0219).
//!
//! A case without the table never reaches this module beyond [`present`].

use super::{diag, get_b, get_f, get_i, get_s, get_v, Engine, Simulation};
use crate::case::{Case, Diagnostic};
use rcfd_core::settings::Schema;
use rcfd_core::units::Dimension;
use rcfd_fv::overset::{MassMode, OversetCoupling, OversetInfo, OversetSolver};
use rcfd_fv::pimple::{Divergence, LagAction, PimpleSolver, StepInfo};
use rcfd_fv::FvGeometry;
use rcfd_mesh::gen::{self, Grading};
use rcfd_mesh::motion::{moved_mesh, Pose};
use rcfd_mesh::overset::{compose, Overset, OversetSpec};
use rcfd_mesh::PatchKind;
use std::sync::Arc;

/// Path of the table.
pub(crate) const TABLE: &str = "mesh.overset";

/// The background generator (D2).
const GENERATOR: &str = "box_2d";

/// Prefix of the component's patches and its outer (fringe) patch (D1).
const PREFIX: &str = "c_";
const OUTER: &str = "c_farfield";

/// Schema of `[mesh.overset]` (D1): an optional table, absent from every case that does not write it.
pub fn schema() -> Schema {
    let vec3 = |doc: &str| Schema::list(Schema::float(0.0)).doc(doc);
    Schema::object()
        .optional()
        .doc("Overset (chimera) component (F-312, ADR 1163; the coupling of F-134, ADR 0219): an O-grid about a circular cylinder (cylinder_ogrid, patches c_cylinder, c_farfield, c_frontAndBack) moves rigidly over the static mesh of mesh.generator = \"box_2d\" (not periodic); background cells within hole_radius of the component's axis are holes, the cells around them and the component's outer ring are interpolated, and one offset of the background fringe pressures conserves the mass of the domain. Write boundaries.c_cylinder (velocity fixed 0: a wall moving with the component) and boundaries.c_farfield (its values are interpolated). Transient laminar piso with time_scheme = euler and convection upwind, central or blended, no non-orthogonal correctors; no sources, models or expression boundary values; no restart. Absent = no component")
        .field("n_theta", Schema::int(64).range(3.0, 100000.0).doc("Cells of the O-grid around the cylinder"))
        .field("n_r", Schema::int(16).range(2.0, 100000.0).doc("Cells of the O-grid along the radius"))
        .field("r_in", Schema::float(0.5).dim(Dimension::LENGTH).doc("Radius [m] of the cylinder (the patch c_cylinder)"))
        .field("r_out", Schema::float(1.0).dim(Dimension::LENGTH).doc("Outer radius [m] of the O-grid (the patch c_farfield, interpolated from the background)"))
        .field("grading", Schema::float(1.0).doc("Ratio of the last to the first radial cell of the O-grid; 1 = uniform"))
        .field("hole_radius", Schema::float(0.75).dim(Dimension::LENGTH).doc("Background cells whose centre lies within this distance [m] of the component's axis are holes; r_in < hole_radius < r_out"))
        .field("centre", vec3("Position [m] of the component's axis at t = 0 (empty list = the origin)"))
        .field("velocity", vec3("Constant translation velocity [m/s] of the component (empty list = at rest)"))
        .field("angular_velocity", Schema::float(0.0).dim(Dimension::ANGULAR_VELOCITY).doc("Angular velocity [rad/s] of the component about +z through its axis (right-handed)"))
}

/// Whether the case writes the table.
pub fn present(case: &Case) -> bool {
    case.tree.get("mesh").ok().is_some_and(|m| m.get("overset").is_some())
}

fn at(path: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path.into(),
        line: None,
        message: message.into(),
    }
}

fn refused(path: &str, what: &str) -> Diagnostic {
    at(
        path,
        format!("{what} is not available with [mesh.overset] (the overset component runs transient laminar constant-property piso with time_scheme = euler on a box_2d background, ADR 1163); remove the table [mesh.overset] or this setting"),
    )
}

/// Static checks of the table (D5, `rcfd validate`); empty without it.
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if !present(case) {
        return Vec::new();
    }
    let mut out = Vec::new();
    let generator = get_s(case, "mesh.generator");
    if get_s(case, "mesh.source") == "file" {
        out.push(refused("mesh.source", "a mesh file"));
    } else if generator != GENERATOR {
        out.push(refused(
            "mesh.generator",
            &format!("mesh.generator = \"{generator}\" ({GENERATOR} is)"),
        ));
    }
    for p in ["mesh.periodic_x", "mesh.periodic_y"] {
        if get_b(case, p) {
            out.push(refused(p, "a periodic background"));
        }
    }
    let alg = get_s(case, "solver.algorithm");
    if alg != "piso" {
        out.push(refused("solver.algorithm", &format!("solver.algorithm = \"{alg}\"")));
    }
    let ts = get_s(case, "solver.time_scheme");
    if ts != "euler" {
        out.push(refused("solver.time_scheme", &format!("solver.time_scheme = \"{ts}\"")));
    }
    if get_b(case, "dynamic_mesh.enabled") {
        out.push(refused("dynamic_mesh.enabled", "a dynamic mesh"));
    }
    if get_s(case, "solver.time_advance") == "fractional_step" {
        out.push(refused("solver.time_advance", "the fractional step"));
    }
    if super::sliding::present(case) {
        out.push(refused("mesh.sliding", "a sliding interface ([mesh.sliding])"));
    }
    if super::adapt::present(case) {
        out.push(refused("mesh.adapt", "solution-adaptive refinement ([mesh.adapt])"));
    }
    let (r_in, r_out, h) = (
        get_f(case, "mesh.overset.r_in"),
        get_f(case, "mesh.overset.r_out"),
        get_f(case, "mesh.overset.hole_radius"),
    );
    if !(r_in > 0.0 && r_in < h && h < r_out && r_out.is_finite()) {
        out.push(at(
            "mesh.overset.hole_radius",
            format!("the radii must satisfy 0 < r_in < hole_radius < r_out (got r_in = {r_in}, hole_radius = {h}, r_out = {r_out})"),
        ));
    }
    let g = get_f(case, "mesh.overset.grading");
    if g.is_nan() || g <= 0.0 {
        out.push(at("mesh.overset.grading", "the grading must be positive"));
    }
    for k in ["centre", "velocity"] {
        let p = format!("{TABLE}.{k}");
        let ok = case
            .tree
            .get(&p)
            .ok()
            .and_then(|v| v.as_array().map(|a| a.is_empty() || a.len() == 3))
            .unwrap_or(true);
        if !ok {
            out.push(at(&p, "expected 3 components [x, y, z] (or an empty list for zero)"));
        }
    }
    out
}

/// The composite of the case (D2): the background of `build_mesh`, the O-grid of the table, its hole.
fn overset_of(case: &Case) -> Result<Overset, Vec<Diagnostic>> {
    let me = |e: rcfd_core::Error| diag(TABLE, e.to_string());
    let background = super::build_mesh(case)?;
    let g = get_f(case, "mesh.overset.grading");
    let grading = if g == 1.0 {
        Grading::Uniform
    } else {
        Grading::Expansion(g)
    };
    let component = gen::cylinder_ogrid(
        get_i(case, "mesh.overset.n_theta") as usize,
        get_i(case, "mesh.overset.n_r") as usize,
        get_f(case, "mesh.overset.r_in"),
        get_f(case, "mesh.overset.r_out"),
        grading,
        get_f(case, "mesh.lx") / get_i(case, "mesh.nx") as f64,
    )
    .map_err(me)?;
    let composite = compose(&background, &component, PREFIX).map_err(me)?;
    let h = get_f(case, "mesh.overset.hole_radius");
    let spec = OversetSpec {
        outer_patches: vec![OUTER.to_string()],
        hole: Arc::new(move |x| x[0] * x[0] + x[1] * x[1] < h * h),
    };
    Overset::new(composite, spec).map_err(me)
}

/// The simulation of a case with `[mesh.overset]` (D2, D3, D5).
pub(crate) fn new_overset(case: &Case) -> Result<Simulation, Vec<Diagnostic>> {
    let errs = check(case);
    if !errs.is_empty() {
        return Err(errs);
    }
    let overset = overset_of(case)?;
    let motion = Motion {
        centre: get_v(case, "mesh.overset.centre", [0.0; 3]),
        velocity: get_v(case, "mesh.overset.velocity", [0.0; 3]),
        omega: get_f(case, "mesh.overset.angular_velocity"),
    };
    let pose = motion.pose(0.0);
    let mesh = moved_mesh(&overset.composite.mesh, overset.composite.points_at(&pose))
        .map_err(|e| diag(TABLE, e.to_string()))?;
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).map_err(|e| diag("mesh", e.to_string()))?);
    let mut sim = Simulation::from_geometry(case, geom)?;
    let mut bad: Vec<Diagnostic> = super::sliding::models_on(case, &sim)
        .into_iter()
        .map(|(p, w)| refused(p, w))
        .collect();
    // D5: a component patch other than the outer one is a wall moving with the component
    let mut walls = Vec::new();
    for name in &overset.composite.component_patches {
        let Some(patch) = sim.geom.mesh.patch(name) else {
            continue;
        };
        if name == OUTER || patch.kind == PatchKind::Empty {
            continue;
        }
        let b = format!("boundaries.{name}");
        let kind = get_s(case, &format!("{b}.velocity"));
        if kind == "fixed" && get_v(case, &format!("{b}.velocity_value"), [0.0; 3]) == [0.0; 3] {
            walls.push(name.clone());
        } else {
            bad.push(at(
                &format!("{b}.velocity"),
                format!("velocity = \"{kind}\" on patch '{name}' of the overset component is not available: it is a wall that moves with the component (velocity = \"fixed\" with value 0, ADR 1163 D5)"),
            ));
        }
    }
    if !bad.is_empty() {
        return Err(bad);
    }
    let Engine::Transient(s) = &mut sim.engine else {
        unreachable!("checked above");
    };
    // D3: the library's overset path refuses amg_pressure (an internal choice of the tree, not a key)
    s.settings.amg_pressure = false;
    let mut solver = OversetSolver::new(
        s.geom.clone(),
        s.u.clone(),
        s.p.clone(),
        s.settings.clone(),
        MassMode::Conservative,
        Some(OversetCoupling { overset, pose }),
    )
    .map_err(|e| diag(TABLE, e))?;
    // F-1655, ADR 1736
    solver.set_uneven_steps(crate::dynmesh::uneven_steps(case));
    sim.overset = Some(OversetRun { solver, motion, walls });
    Ok(sim)
}

/// The prescribed motion of the component (D1).
struct Motion {
    centre: [f64; 3],
    velocity: [f64; 3],
    omega: f64,
}

impl Motion {
    /// The pose at time `t`: the turn `omega t` about +z through the reference origin, then `centre + velocity t`.
    fn pose(&self, t: f64) -> Pose {
        Pose {
            origin: [0.0; 3],
            axis: [0.0, 0.0, 1.0],
            angle: self.omega * t,
            translation: [
                self.centre[0] + self.velocity[0] * t,
                self.centre[1] + self.velocity[1] * t,
                self.centre[2] + self.velocity[2] * t,
            ],
        }
    }
}

/// The overset loop of a case (D4): the library's solver, the motion and the component's walls.
pub(crate) struct OversetRun {
    solver: OversetSolver,
    motion: Motion,
    walls: Vec<String>,
}

impl OversetRun {
    /// The first step with a false wall pressure, once (F-1655, ADR 1736).
    pub(crate) fn take_false_part(&mut self) -> Option<rcfd_fv::uneven::FalsePart> {
        self.solver.take_false_part()
    }

    /// One step of the library's overset solver to the pose at `time + dt` (D4); the tree solver `s` then holds its state.
    pub(crate) fn step(&mut self, s: &mut PimpleSolver, dt: f64) -> Result<(StepInfo, OversetInfo), String> {
        let ov = &mut self.solver;
        let pose = self.motion.pose(ov.time + dt);
        let info = ov.step(dt, pose, &self.walls)?;
        s.geom = ov.geom.clone();
        s.u = ov.u.clone();
        s.p = ov.p.clone();
        s.phi = ov.phi.clone();
        s.time = ov.time;
        // F-1273, ADR 1316: the estimates of `solver.pressure_lag_check`, reported as those of the tree solver
        s.lag_estimates.clone_from(&ov.lag_estimates);
        s.lag_warnings.clone_from(&ov.lag_warnings);
        let si = StepInfo {
            step: s.history.len() + 1,
            time: info.time,
            dt: info.dt,
            courant: info.courant,
            continuity: info.continuity,
            res_u: 0.0,
            res_p: 0.0,
            p_iters: info.p_iters,
        };
        s.history.push(si);
        let raise = (s.settings.pressure_lag_check).is_some_and(|c| c.action == LagAction::Raise);
        if let (true, Some(w)) = (raise, s.lag_warnings.last()) {
            s.diverged = Some(Divergence {
                step: w.step,
                outer: None,
                stage: "pressure-lag check",
                quantity: "lag amplification",
                cell: Some(w.cell),
                value: w.rho,
                limit: s.settings.divergence_courant_limit,
                diffusion: f64::NAN,
                info: si,
            });
        }
        Ok((si, info))
    }
}
