//! The case table `[dynamic_mesh.wall_displacement]` (F-1044, ADR 1294): walls of the rotor of `[mesh.sliding]` also move by
//! a prescribed displacement in the rotor frame, an expression of the undeformed position and of the time, through the
//! library's `DeformingRotorJoin` (F-1043, ADR 1290). Full annulus only, of the generator or of a declared pair.

use super::sliding::{self, at, refused, SlidingRecord};
use super::{diag, get_b, get_f, get_s, get_v};
use crate::case::{Case, Diagnostic};
use crate::dynmesh::{compile_t, strings};
use rcfd_core::expr::Compiled;
use rcfd_core::settings::Schema;
use rcfd_core::units::Dimension;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::motion_mesh::{step_explicit, DeformingRotorJoin, Prescribed, SlidingJoin};
use rcfd_fv::pimple::{PimpleSolver, StepInfo};
use rcfd_fv::sliding_deforming::RotorDeformation;
use rcfd_fv::smoothing::SmoothingMethod;
use rcfd_linalg::SolveControl;
use rcfd_mesh::motion::patch_points;
use rcfd_mesh::sliding::{SlidingInterface, SlidingMesh};
use std::sync::Arc;

/// Path of the table.
const TABLE: &str = "dynamic_mesh.wall_displacement";
const MOVING: &str = "dynamic_mesh.moving_patches";
const FIXED: &str = "dynamic_mesh.fixed_patches";

/// Schema of `[dynamic_mesh.wall_displacement]` (D1): an optional table, absent from every case that does not write it.
pub(crate) fn schema() -> Schema {
    let expr = |doc: &'static str| Schema::string("").doc(doc);
    Schema::object()
        .optional()
        .doc("Prescribed displacement of the moving patches, walls of the rotor of [mesh.sliding], in the rotor frame (F-1044, ADR 1294): a wall point is at O + R(theta) (X - O + d(X, t)), X its undeformed position with the rotor at angle 0. Needs [mesh.sliding] on a full annulus, dynamic_mesh.enabled and deformation = \"smoothing\"; the interface points must not move. Absent = none")
        .field("x", expr("x component of d, along x of the mesh at rotor angle 0: expression of x, y, z (the position X) and t with unit m (empty = 0)"))
        .field("y", expr("As x, y component"))
        .field("z", expr("As x, z component"))
}

/// Whether the case writes the table.
pub(super) fn present(case: &Case) -> bool {
    case.tree
        .get("dynamic_mesh")
        .ok()
        .is_some_and(|m| m.get("wall_displacement").is_some())
}

/// Static checks of the table (D4); empty without it.
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if !present(case) {
        return Vec::new();
    }
    if !sliding::present(case) {
        return vec![at(
            TABLE,
            "[dynamic_mesh.wall_displacement] deforms walls of the rotor of [mesh.sliding], which the case does not have; without it use dynamic_mesh.displacement_expression_x, _y, _z",
        )];
    }
    let mut out = Vec::new();
    if !get_b(case, "dynamic_mesh.enabled") || get_s(case, "dynamic_mesh.deformation") != "smoothing" {
        out.push(at(
            TABLE,
            "[dynamic_mesh.wall_displacement] needs dynamic_mesh.enabled = true and deformation = \"smoothing\"",
        ));
    }
    let named = sliding::named(case);
    let sector = if named.is_some() {
        sliding::declares_sector(case)
    } else {
        get_s(case, "mesh.generator") == sliding::SECTOR_GENERATOR
    };
    if sector || sliding::is_planar(case) {
        let pair = if sector { "sector" } else { "planar" };
        out.push(at(
            TABLE,
            format!("deforming rotor walls are not available on a {pair} pair: the mesh smoothing does not support rotationally periodic (cyclic) patches (smoothing.rs:12); use a full annulus"),
        ));
    }
    for k in ["x", "y", "z"] {
        out.extend(compile_t(case, &format!("{TABLE}.{k}"), Dimension::LENGTH).err());
    }
    let instead = "the walls move by [dynamic_mesh.wall_displacement] and turn by [mesh.sliding]; remove it";
    if get_s(case, "dynamic_mesh.motion") != "prescribed" {
        out.push(at("dynamic_mesh.motion", format!("a rigid body: {instead}")));
    }
    for key in [
        "region_motion",
        "displacement_expression_x",
        "displacement_expression_y",
        "displacement_expression_z",
        "rotation_angle_expression",
    ] {
        let path = format!("dynamic_mesh.{key}");
        if !get_s(case, &path).trim().is_empty() {
            out.push(at(&path, format!("another motion: {instead}")));
        }
    }
    if !strings(case, "dynamic_mesh.follow_patches").is_empty() {
        out.push(at(
            "dynamic_mesh.follow_patches",
            "the walls of a rotor follow [mesh.sliding] rotor_walls; remove it",
        ));
    }
    // dynamic_mesh.rest_patches: refused by dynmesh::check, as with every deformation but rigid
    if case.tree.to_json().pointer("/dynamic_mesh/force_reports").is_some() {
        out.push(at(
            "dynamic_mesh.force_reports",
            "the wall pressure of force reports is not available on the deforming walls of a sliding rotor; remove the table",
        ));
    }
    let model = get_s(case, "turbulence.model");
    if !model.is_empty() && model != "laminar" {
        out.push(at(
            "turbulence.model",
            "a turbulence model is not available with deforming rotor walls: its wall distance would be that of the walls before they moved",
        ));
    }
    if !get_s(case, sliding::MOTION).is_empty() {
        out.push(at(
            sliding::MOTION,
            "a motion of [motions] is not available with deforming rotor walls (the fluid load on a deforming wall is not computed); use mesh.sliding.angular_velocity",
        ));
    }
    let turning = format!("{}.turning_walls", sliding::PRESSURE);
    if !strings(case, &turning).is_empty() {
        out.push(at(
            &turning,
            "turning walls at rest are not available with deforming rotor walls",
        ));
    }
    if sliding::radial_inlet(case).is_some() {
        out.push(refused(
            sliding::RADIAL_INLET,
            "a radial inlet with deforming rotor walls",
        ));
    }
    out
}

/// The displacement `d(X, t)` of the case.
#[derive(Clone)]
struct Displacement(Arc<[Option<Compiled>; 3]>);

impl Displacement {
    fn from_case(case: &Case) -> Result<Displacement, Vec<Diagnostic>> {
        let c = |k: &str| compile_t(case, &format!("{TABLE}.{k}"), Dimension::LENGTH).map_err(|e| vec![e]);
        Ok(Displacement(Arc::new([c("x")?, c("y")?, c("z")?])))
    }

    fn at(&self, x: Vec3, t: f64) -> Vec3 {
        let slots = [x[0], x[1], x[2], t];
        [0, 1, 2].map(|i| self.0[i].as_ref().map_or(0.0, |c| c.eval(&slots)))
    }
}

/// The deformation of a case, between the start mesh and the run (D2, D3).
pub(super) struct Deformation {
    displacement: Displacement,
    /// The points of the moving patches on the interface, where the displacement must be zero.
    held: Vec<Vec3>,
    moving: Vec<String>,
    slip: Vec<String>,
    method: SmoothingMethod,
    control: SolveControl,
    /// `solver.independent_of_numbering` (F-1309, ADR 1409 D4).
    independent: bool,
}

/// The deformation of the case on the pair `iface`, whose joined mesh `cur` at angle 0 gets the displacement at the start;
/// `None` without the table.
pub(super) fn start(
    case: &Case,
    iface: &SlidingInterface,
    cur: &mut SlidingMesh,
) -> Result<Option<Deformation>, Vec<Diagnostic>> {
    if !present(case) {
        return Ok(None);
    }
    let errs = check(case);
    if !errs.is_empty() {
        return Err(errs);
    }
    let (moving, fixed) = (strings(case, MOVING), strings(case, FIXED));
    let errs = check_patches(case, cur, &moving, &fixed);
    if !errs.is_empty() {
        return Err(errs);
    }
    let rotor = iface.rotor();
    let slip: Vec<String> = rotor
        .patches()
        .iter()
        .map(|p| p.name.clone())
        .filter(|n| n != iface.rotor_patch() && !moving.contains(n) && !fixed.contains(n))
        .collect();
    let on_interface = patch_points(rotor, iface.rotor_patch()).unwrap_or_default();
    let mut held: Vec<usize> = moving
        .iter()
        .flat_map(|n| patch_points(rotor, n).unwrap_or_default())
        .filter(|p| on_interface.contains(p))
        .collect();
    held.sort_unstable();
    held.dedup();
    let exponent = get_f(case, "dynamic_mesh.smoothing.exponent");
    let out = Deformation {
        displacement: Displacement::from_case(case)?,
        held: held.iter().map(|&p| rotor.points()[p]).collect(),
        moving,
        slip,
        // as DynMesh::from_case reads the smoothing of a dynamic mesh
        method: match get_s(case, "dynamic_mesh.smoothing.method").as_str() {
            "inverse_distance" => SmoothingMethod::InverseDistance(exponent),
            "inverse_volume" => SmoothingMethod::InverseVolume(exponent),
            _ => SmoothingMethod::Laplacian,
        },
        control: SolveControl {
            tol_abs: 1e-16,
            tol_rel: get_f(case, "dynamic_mesh.smoothing.tolerance").max(1e-14),
            max_iter: 5000,
        },
        independent: crate::numbering_opt::on(case),
    };
    for t in [0.0, get_f(case, "solver.dt")] {
        check_held(&out.displacement, &out.held, t).map_err(|e| diag(TABLE, e))?;
    }
    let deformed = RotorDeformation::new(iface.clone(), &out.moving, &out.slip, out.method, out.control)
        .and_then(|mut r| {
            r.set_independent_of_numbering(out.independent);
            r.displaced(|x| out.displacement.at(x, 0.0))
        })
        .map_err(|e| diag(TABLE, format!("at the start: {e}")))?;
    if let Some(pair) = deformed {
        let m = pair.mesh_at(0.0).map_err(|e| diag(TABLE, e.to_string()))?;
        *cur = sliding::with_zone(m).map_err(|e| diag(TABLE, e))?;
    }
    Ok(Some(out))
}

/// The moving and fixed patches against the joined mesh (D4).
fn check_patches(case: &Case, cur: &SlidingMesh, moving: &[String], fixed: &[String]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    if moving.is_empty() {
        out.push(at(MOVING, "name at least one moving patch"));
    }
    for (key, names) in [(MOVING, moving), (FIXED, fixed)] {
        for n in names {
            let Some(patch) = cur.mesh.patch(n) else {
                let known: Vec<&str> = cur.mesh.patches().iter().map(|p| p.name.as_str()).collect();
                out.push(at(
                    key,
                    format!(
                        "no patch '{n}' on the joined mesh, whose interface patches are internal faces (patches: {})",
                        known.join(", ")
                    ),
                ));
                continue;
            };
            let b = format!("boundaries.{n}");
            let wall = get_s(case, &format!("{b}.velocity")) == "fixed"
                && get_v(case, &format!("{b}.velocity_value"), [0.0; 3]) == [0.0; 3];
            let why = if !patch.faces().any(|f| cur.is_rotor_face(f)) {
                "has no face of the rotor zone"
            } else if key == FIXED {
                continue;
            } else if !patch.faces().all(|f| cur.is_rotor_face(f)) {
                "also has faces outside the rotor zone"
            } else if !wall {
                "is not a rotor wall (velocity = \"fixed\" with velocity_value 0)"
            } else {
                continue;
            };
            out.push(at(key, format!("patch '{n}' {why}")));
        }
    }
    out
}

/// Fails when the displacement at `t` moves a point of `held` (D4).
fn check_held(d: &Displacement, held: &[Vec3], t: f64) -> Result<(), String> {
    match held.iter().find(|x| d.at(**x, t) != vec3::ZERO) {
        None => Ok(()),
        Some(x) => Err(format!(
            "the displacement at t = {t} s moves the point {x:?}, which the moving patches share with the sliding interface; it must be zero there"
        )),
    }
}

impl Deformation {
    /// The run of `join`, which holds the start mesh, turned by `source`.
    pub(super) fn run(self, join: SlidingJoin, source: Prescribed) -> Result<DeformingRun, Vec<Diagnostic>> {
        let independent = self.independent;
        let run = self.without_the_key(join, source)?;
        if !independent {
            return Ok(run);
        }
        let join = run.join.with_independent_smoothing().map_err(|e| diag(TABLE, e))?;
        Ok(DeformingRun { join, ..run })
    }

    /// [`run`](Self::run) of a case without `solver.independent_of_numbering`.
    fn without_the_key(self, join: SlidingJoin, source: Prescribed) -> Result<DeformingRun, Vec<Diagnostic>> {
        let d = self.displacement.clone();
        let join = DeformingRotorJoin::new(
            join,
            self.moving,
            Box::new(move |x, t| d.at(x, t)),
            &self.slip,
            self.method,
            self.control,
            0.0,
        )
        .map_err(|e| diag(TABLE, e))?
        // an imported mesh gives the run of the generator (ADR 1297)
        .independent_of_numbering();
        Ok(DeformingRun {
            join,
            source,
            displacement: self.displacement,
            held: self.held,
        })
    }
}

/// The turning annulus whose rotor walls deform.
pub(crate) struct DeformingRun {
    join: DeformingRotorJoin,
    source: Prescribed,
    displacement: Displacement,
    held: Vec<Vec3>,
}

impl DeformingRun {
    /// The switch of the rotor's smoothing (F-1309, ADR 1409 D5); refused once the walls are displaced.
    pub(super) fn set_independent_smoothing(&mut self, on: bool) -> Result<(), String> {
        self.join.set_independent_smoothing(on)
    }

    /// One step of the loop; an error of the displacement names its table and leaves the solver as it was.
    pub(super) fn step(&mut self, s: &mut PimpleSolver, dt: f64) -> Result<(StepInfo, SlidingRecord), String> {
        check_held(&self.displacement, &self.held, s.time + dt).map_err(|e| format!("{TABLE}: {e}"))?;
        let info = step_explicit(&mut self.source, &mut self.join, s, dt).map_err(|e| {
            if e.starts_with("deforming rotor") {
                format!("{TABLE}: {e}")
            } else {
                e
            }
        })?;
        let rec = *self.join.record().ok_or("[mesh.sliding]: no step was built")?;
        Ok((
            info,
            SlidingRecord {
                angle: rec.angle,
                interface_flux: self.join.interface_faces().iter().map(|&f| s.phi[f]).sum(),
                gcl: rec.gcl,
                non_orthogonality: rec.non_orthogonality,
                image: None,
                flux_residual: rec.flux_residual,
                planar: false,
            },
        ))
    }

    /// The interface faces of the current joined mesh.
    pub(super) fn interface_faces(&self) -> &[usize] {
        self.join.interface_faces()
    }
}
