//! Co-simulation participants from the case (F-444, ADR 0380): the optional table `[cosim]` names a moving wall patch of
//! an incompressible PISO/PIMPLE case as the fluid participant of `rcfd_fv::cosim` (`FlowWall`), which `rcfd serve
//! --cosim <case>` hosts under protocol `rcfd-cosim/1` ([`host`], `crate::cosim_service`).
//!
//! The case's mesh is the reference configuration; the flow starts at rest on that mesh moved by
//! `cosim.initial_displacement` (the smoothing of the interior), and every `advance` moves the wall to the displacement
//! it is given, smooths the interior (moving patch prescribed, `fixed_patches` fixed, every other patch sliding) and makes
//! one flow step. The participant advances the flow solver alone: a case whose simulation would also advance another
//! model is refused, naming it. A case without the table is not affected in any way.
//!
//! One source is accepted: a `rotating_frame` over the whole mesh at constant speed (F-1440, ADR 1575). The flow is then
//! solved in the frame, and displacements and loads are in its components. What a structure feels because its frame turns
//! is the structure's.

use crate::case::{Case, Diagnostic};
use crate::service::Service;
use crate::sim::{build_mesh, get_b, get_f, get_s, get_v, Simulation};
use rcfd_core::settings::Schema;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::cosim::{FlowWall, Fluid, MeshMotion};
use rcfd_fv::simple::BodyForce;
use rcfd_fv::smoothing::{smooth_displacement, PatchClass, SmoothingMethod};
use rcfd_fv::FvGeometry;
use rcfd_linalg::SolveControl;
use rcfd_mesh::motion::moved_mesh;
use rcfd_mesh::Mesh;
use rcfd_post::solid_fsi::ChannelMotion;
use serde_json::Value;
use std::rc::Rc;
use std::sync::Arc;

/// Schema of the optional table `[cosim]`.
pub fn schema() -> Schema {
    Schema::object()
        .optional()
        .doc("Co-simulation fluid participant (F-444, ADR 0380): the moving wall patch of an incompressible piso / pimple case, hosted by rcfd serve --cosim <case> under protocol rcfd-cosim/1 (docs/cosimulation-protocol.md) and driven by a coupler (rcfd_fv::cosim). The case is not run on its own. Absent = no participant")
        .field("patch", Schema::string("").doc("The moving wall patch: the participant's wall (required)"))
        .field(
            "participant",
            Schema::string("fluid").doc("Name under which rcfd serve hosts the participant (the participant parameter of cosim.open)"),
        )
        .field(
            "fixed_patches",
            Schema::list(Schema::string("")).doc("Smoothing: patches whose points do not move; every other patch except the moving one slides in its plane"),
        )
        .field(
            "smoothing_method",
            Schema::enumeration("laplacian", &["laplacian", "inverse_distance", "inverse_volume", "channel"])
                .doc("Diffusivity of the point-displacement equation, as dynamic_mesh.smoothing.method; channel (ADR 0307): no equation, a straight channel whose end face is the wall is stretched along its axis in proportion to the distance from the far end; the wall's displacement across the axis is not followed, and the exponent, the tolerance and fixed_patches are not used"),
        )
        .field(
            "smoothing_exponent",
            Schema::float(1.0).range(0.0, 10.0).doc("Exponent of the inverse-distance or inverse-volume diffusivity"),
        )
        .field(
            "smoothing_tolerance",
            Schema::float(1e-12).range(0.0, 1.0).doc("Relative tolerance of the displacement solve (absolute floor 1e-16, at most 5000 iterations)"),
        )
        .field(
            "initial_displacement",
            Schema::list(Schema::float(0.0)).doc("Displacement of the wall from the mesh at time 0 [m]: three numbers per wall point, the points of the patch in ascending mesh point index (the order of cosim.describe); empty = 0. The flow starts at rest on the mesh moved by it"),
        )
}

/// True when the case has the table `[cosim]`.
pub fn present(case: &Case) -> bool {
    case.tree.to_json().get("cosim").is_some()
}

fn d(path: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path.into(),
        line: None,
        message: message.into(),
    }
}

fn strings(case: &Case, path: &str) -> Vec<String> {
    case.tree
        .get(path)
        .ok()
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect()
}

fn floats(case: &Case, path: &str) -> Vec<f64> {
    case.tree
        .get(path)
        .ok()
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(Value::as_f64)
        .collect()
}

/// The checks that need no mesh (located errors; empty without the table).
pub fn check(case: &Case) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    if !present(case) {
        return out;
    }
    let patch = get_s(case, "cosim.patch");
    if patch.trim().is_empty() {
        out.push(d("cosim.patch", "name the moving wall patch of the fluid participant"));
    }
    if strings(case, "cosim.fixed_patches").contains(&patch) {
        out.push(d(
            "cosim.fixed_patches",
            format!("'{patch}' is the moving patch; it cannot also be fixed"),
        ));
    }
    if get_s(case, "cosim.smoothing_method") == "channel" && !strings(case, "cosim.fixed_patches").is_empty() {
        out.push(d(
            "cosim.fixed_patches",
            "does not apply to smoothing_method = \"channel\", whose far end is fixed",
        ));
    }
    if get_s(case, "cosim.participant").trim().is_empty() {
        out.push(d("cosim.participant", "the hosted participant needs a name"));
    }
    if floats(case, "cosim.initial_displacement")
        .iter()
        .any(|x| !x.is_finite())
    {
        out.push(d("cosim.initial_displacement", "the displacements must be finite"));
    }
    let alg = get_s(case, "solver.algorithm");
    if alg != "piso" && alg != "pimple" {
        out.push(d(
            "solver.algorithm",
            format!("a co-simulation fluid participant needs \"piso\" or \"pimple\", not \"{alg}\""),
        ));
    }
    if get_s(case, "solver.corrector_control") == "adaptive" {
        out.push(d(
            "solver.corrector_control",
            "the adaptive corrector count is not supported by the co-simulation fluid participant (the repeated steps would reset its schedule)",
        ));
    }
    if get_b(case, "dynamic_mesh.enabled") {
        out.push(d(
            "dynamic_mesh.enabled",
            "the co-simulation fluid participant moves the mesh itself; switch the dynamic mesh off",
        ));
    }
    if case.tree.get("mesh").ok().is_some_and(|m| m.get("adapt").is_some()) {
        out.push(d(
            "mesh.adapt",
            "mesh adaptation is not available for a co-simulation fluid participant",
        ));
    }
    out
}

/// The rotating frame of the case (ADR 1575 D3).
pub(crate) struct Frame {
    /// The name of its source.
    pub source: String,
    /// The key of its speed.
    pub speed_key: String,
    /// The speed about `axis` [rad/s].
    pub speed: f64,
    /// The unit vector of the axis.
    pub axis: Vec3,
    /// A point on the axis.
    pub origin: Vec3,
}

/// The rotating frame of the case, `None` without a source. Any other source is refused, located.
pub(crate) fn frame(case: &Case) -> Result<Option<Frame>, Vec<Diagnostic>> {
    let names = crate::sources::names(case);
    let Some(source) = names.first() else {
        return Ok(None);
    };
    let p = |f: &str| format!("sources.{source}.{f}");
    let one = |path: String, m: &str| Err(vec![d(&path, m)]);
    if names.len() > 1 || get_s(case, &p("type")) != "rotating_frame" {
        let culprit = names
            .iter()
            .find(|n| get_s(case, &format!("sources.{n}.type")) != "rotating_frame")
            .unwrap_or(&names[1.min(names.len() - 1)]);
        return one(
            format!("sources.{culprit}"),
            "a co-simulation fluid participant advances the incompressible flow alone; of the sources it takes one rotating_frame over the whole mesh",
        );
    }
    if get_s(case, &p("zone")) != "all" {
        return one(
            p("zone"),
            "the rotating frame of a co-simulation fluid participant is the whole mesh (zone = \"all\")",
        );
    }
    let motion = crate::frame_motion::motion_of(case, source);
    let [speed_key, axis, origin] = if motion.is_empty() {
        [p("angular_velocity"), p("rotation_axis"), p("rotation_origin")]
    } else {
        let m = |f: &str| format!("{}.{motion}.{f}", crate::motions::MOTIONS);
        if get_s(case, &m("kind")) != "prescribed" || !get_s(case, &m("angle_expression")).trim().is_empty() {
            return one(
                p("motion"),
                "the rotating frame of a co-simulation fluid participant turns at a constant speed: a prescribed motion with angular_velocity",
            );
        }
        [m("angular_velocity"), m("axis"), m("origin")]
    };
    let fixed = strings(case, "cosim.fixed_patches");
    if let Some(w) = strings(case, &p("laboratory_walls"))
        .iter()
        .find(|w| !fixed.contains(w))
    {
        return one(
            p("laboratory_walls"),
            &format!(
                "'{w}' must be in cosim.fixed_patches: a wall at rest in the laboratory keeps its place in the mesh"
            ),
        );
    }
    Ok(Some(Frame {
        source: source.clone(),
        speed: get_f(case, &speed_key),
        axis: vec3::unit(get_v(case, &axis, [0.0, 0.0, 1.0])),
        origin: get_v(case, &origin, vec3::ZERO),
        speed_key,
    }))
}

/// Refuses a velocity expression on a patch that the smoothing may move: its values are those of the reference mesh.
fn expressions_on_fixed_patches(case: &Case) -> Result<(), Vec<Diagnostic>> {
    let fixed = strings(case, "cosim.fixed_patches");
    for patch in case.tree.names("boundaries").unwrap_or_default() {
        for c in ["x", "y", "z"] {
            let key = format!("boundaries.{patch}.velocity_expression_{c}");
            if !get_s(case, &key).trim().is_empty() && !fixed.contains(&patch) {
                return Err(vec![d(
                    &key,
                    format!("a velocity expression beside [cosim] needs '{patch}' in cosim.fixed_patches"),
                )]);
            }
        }
    }
    Ok(())
}

/// The mesh motion of the participant: from the displacement of the wall points to every mesh point (the smoothing of
/// the reference mesh).
struct Smoothing {
    mesh0: Mesh,
    geom0: FvGeometry,
    classes: Vec<PatchClass>,
    wall: Vec<usize>,
    method: SmoothingMethod,
    control: SolveControl,
}

impl Smoothing {
    fn points(&self, displacement: &[Vec3]) -> Result<Vec<Vec3>, String> {
        let mut presc = vec![vec3::ZERO; self.mesh0.n_points()];
        for (&q, v) in self.wall.iter().zip(displacement) {
            presc[q] = *v;
        }
        let sm = smooth_displacement(&self.geom0, &self.classes, &presc, self.method, &self.control)
            .and_then(|s| s.settled(self.method))
            .map_err(|e| e.to_string())?;
        Ok(self
            .mesh0
            .points()
            .iter()
            .zip(&sm.displacement)
            .map(|(p, dd)| vec3::add(*p, *dd))
            .collect())
    }
}

/// `smoothing_method = "channel"` (ADR 0307 D2): the motion of ADR 0434 D5 along the axis of the patch's normal, over the
/// whole length of the mesh.
fn channel(mesh0: &Mesh, patch: &str, wall: &[usize]) -> Result<ChannelMotion, String> {
    let mut normal = vec3::ZERO;
    for f in mesh0.patch(patch).into_iter().flat_map(|p| p.faces()) {
        let ids = mesh0.face_points(f);
        let at = |i: usize| mesh0.points()[ids[i]];
        for i in 1..ids.len() - 1 {
            normal = vec3::add(
                normal,
                vec3::cross(vec3::sub(at(i), at(0)), vec3::sub(at(i + 1), at(0))),
            );
        }
    }
    let axis = (0..3).fold(0, |a, c| if normal[c].abs() > normal[a].abs() { c } else { a });
    let x_wall = wall.first().map_or(0.0, |&q| mesh0.points()[q][axis]);
    let length = mesh0
        .points()
        .iter()
        .fold(0.0f64, |m, p| m.max((p[axis] - x_wall).abs()));
    ChannelMotion::new(mesh0, patch, axis, length, 1e-9 * length)
}

/// The mesh points at a wall displacement, shared by the participants of one case.
type SharedMotion = Rc<dyn Fn(&[Vec3]) -> Result<Vec<Vec3>, String>>;

/// The fluid side of a case before its flow is built: the reference mesh and its motion.
pub(crate) struct Prepared {
    patch: String,
    mesh0: Mesh,
    n_wall: usize,
    motion: SharedMotion,
}

/// The fluid participant of the case: checks, the reference mesh, the mesh at the initial displacement, the flow solver
/// of the case on it and `FlowWall` with the smoothing as its mesh motion.
pub fn fluid_from_case(case: &Case) -> Result<FlowWall, Vec<Diagnostic>> {
    let prepared = prepare(case)?;
    let initial = floats(case, "cosim.initial_displacement");
    if !initial.is_empty() && initial.len() != 3 * prepared.n_wall {
        return Err(vec![d(
            "cosim.initial_displacement",
            format!(
                "{} numbers for {} wall points (three per point, or none)",
                initial.len(),
                prepared.n_wall
            ),
        )]);
    }
    let initial: Vec<Vec3> = initial.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
    prepared.participant(case, &initial)
}

/// The checks, the reference mesh and its motion.
pub(crate) fn prepare(case: &Case) -> Result<Prepared, Vec<Diagnostic>> {
    if !present(case) {
        return Err(vec![d("cosim", "the case has no table [cosim]")]);
    }
    let errs = check(case);
    if !errs.is_empty() {
        return Err(errs);
    }
    let patch = get_s(case, "cosim.patch");
    let mesh0 = build_mesh(case)?;
    let known: Vec<&str> = mesh0.patches().iter().map(|p| p.name.as_str()).collect();
    if mesh0.patch(&patch).is_none() {
        return Err(vec![d(
            "cosim.patch",
            format!("mesh has no patch '{patch}' (patches: {})", known.join(", ")),
        )]);
    }
    let fixed = strings(case, "cosim.fixed_patches");
    if let Some(f) = fixed.iter().find(|f| mesh0.patch(f).is_none()) {
        return Err(vec![d(
            "cosim.fixed_patches",
            format!("mesh has no patch '{f}' (patches: {})", known.join(", ")),
        )]);
    }
    let wall = FlowWall::point_ids(&mesh0, &patch).ok_or_else(|| vec![d("cosim.patch", "no points")])?;
    let n_wall = wall.len();
    if get_s(case, "cosim.smoothing_method") == "channel" {
        let motion = channel(&mesh0, &patch, &wall).map_err(|e| vec![d("cosim.smoothing_method", e)])?;
        return Ok(Prepared {
            patch,
            mesh0,
            n_wall,
            motion: Rc::new(move |dd| motion.positions(dd)),
        });
    }
    let geom0 = FvGeometry::new(Arc::new(mesh0.clone())).map_err(|e| vec![d("mesh", e.to_string())])?;
    let classes = mesh0
        .patches()
        .iter()
        .map(|p| {
            if p.name == patch {
                PatchClass::Prescribed
            } else if fixed.contains(&p.name) {
                PatchClass::Fixed
            } else {
                PatchClass::Slip
            }
        })
        .collect();
    let exponent = get_f(case, "cosim.smoothing_exponent");
    let method = match get_s(case, "cosim.smoothing_method").as_str() {
        "inverse_distance" => SmoothingMethod::InverseDistance(exponent),
        "inverse_volume" => SmoothingMethod::InverseVolume(exponent),
        _ => SmoothingMethod::Laplacian,
    };
    let smoothing = Smoothing {
        mesh0: mesh0.clone(),
        geom0,
        classes,
        wall,
        method,
        control: SolveControl {
            tol_abs: 1e-16,
            tol_rel: get_f(case, "cosim.smoothing_tolerance").max(1e-14),
            max_iter: 5000,
        },
    };
    Ok(Prepared {
        patch,
        mesh0,
        n_wall,
        motion: Rc::new(move |dd| smoothing.points(dd)),
    })
}

impl Prepared {
    /// The participant with the flow of `case` at rest on the mesh of the wall displaced by `initial` (empty: the reference).
    pub(crate) fn participant(&self, case: &Case, initial: &[Vec3]) -> Result<FlowWall, Vec<Diagnostic>> {
        let frame = frame(case)?;
        // a frame that does not turn is none: the bits are those of the case without it (ADR 1575 D4)
        let still = match &frame {
            Some(f) if f.speed == 0.0 => {
                let mut c = case.clone();
                c.tree
                    .remove_named("sources", &f.source)
                    .map_err(|e| vec![d("sources", e.to_string())])?;
                Some(c)
            }
            _ => None,
        };
        let turning = frame.is_some() && still.is_none();
        let case = still.as_ref().unwrap_or(case);
        if turning {
            expressions_on_fixed_patches(case)?;
        }
        let mesh0 = &self.mesh0;
        let geom = if initial.is_empty() {
            Arc::new(FvGeometry::new(Arc::new(mesh0.clone())).map_err(|e| vec![d("mesh", e.to_string())])?)
        } else {
            let points = (self.motion)(initial).map_err(|e| vec![d("cosim.initial_displacement", e)])?;
            let mesh = moved_mesh(mesh0, points).map_err(|e| vec![d("cosim.initial_displacement", e.to_string())])?;
            Arc::new(FvGeometry::new(Arc::new(mesh)).map_err(|e| vec![d("cosim.initial_displacement", e.to_string())])?)
        };
        let (flow, sources) = Simulation::from_geometry(case, geom)?
            .into_cosim_flow(turning)
            .map_err(|e| vec![d("cosim", e)])?;
        let motion: MeshMotion = {
            let m = self.motion.clone();
            Box::new(move |dd| m(dd))
        };
        let mut wall = FlowWall::new(
            flow,
            &self.patch,
            mesh0,
            get_f(case, "physics.rho"),
            get_f(case, "physics.nu"),
            motion,
        )
        .map_err(|e| vec![d("cosim", e)])?;
        wall.wall_stress = crate::wall_opts::wall_stress(case);
        if let Some(s) = sources {
            wall.set_acceleration(Box::new(move |g, u| {
                s.evaluate(g, u).0.unwrap_or_else(|| BodyForce::uniform(g, vec3::ZERO))
            }));
        }
        Ok(wall)
    }
}

/// Host the fluid participant of `case` in `svc` under the name `cosim.participant` (built on the participant's own
/// thread, ADR 0345 D1). Returns the name.
pub fn host(svc: &Service, case: &Case) -> Result<String, Vec<Diagnostic>> {
    if !present(case) {
        return Err(vec![d("cosim", "the case has no table [cosim]")]);
    }
    // ADR 0307 D5: the solid would be left out without a word
    if crate::solid_coupled::present(case) {
        return Err(vec![d(
            "solid",
            "a case with [solid] brings its own structure (rcfd_api::solid_coupled), it is not hosted for another one",
        )]);
    }
    let errs = check(case);
    if !errs.is_empty() {
        return Err(errs);
    }
    let name = get_s(case, "cosim.participant");
    let case = case.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    let result = svc.host_fluid(&name, move || match fluid_from_case(&case) {
        Ok(f) => Ok(Box::new(f) as Box<dyn Fluid>),
        Err(e) => {
            let text = e.iter().map(|x| x.to_string()).collect::<Vec<_>>().join("; ");
            let _ = tx.send(e);
            Err(text)
        }
    });
    match result {
        Ok(()) => Ok(name),
        Err(m) => Err(rx.try_recv().unwrap_or_else(|_| vec![d("cosim", m)])),
    }
}
