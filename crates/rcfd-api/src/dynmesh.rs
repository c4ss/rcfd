//! The `dynamic_mesh` section of the case tree (F-063, F-229, ADR 0033 D8): a prescribed rigid motion or a six-degree-of-
//! freedom body drives the moving patches of an incompressible PISO/PIMPLE run; the interior mesh follows rigidly or by
//! Laplacian / inverse-distance / inverse-volume (F-290, ADR 0203) smoothing. F-259 (ADR 0191): a prescribed motion also
//! moves the mesh of a transient
//! compressible run (the ALE step of ADR 0090), and `deformation = "layering"` runs ADR 0090's planar layer stack of a
//! piston. ADR 0257 (the rest of F-259): characteristic conditions on moving faces (F-258, ADR 0207), the opt-in mesh-speed
//! step `[dynamic_mesh.compressible] time_step`, and the extruded layer stack of `[mesh.box_3d] section` (F-257, ADR 0213)
//! for prism layers and for layering on the piso / pimple path. F-350 (ADR 0266): the optional table
//! `[dynamic_mesh.six_dof.coupling]` selects the strong body-flow coupling of `rcfd_fv::fsi::strong_step`. F-358 (ADR 0269):
//! its key `wall_pressure` selects the wall pressure of the body force (`rcfd_fv::sixdof::patch_force_moment_wall_gradient`
//! with the fixed-flux gradient vector of the last step, which the driver keeps). ADR 0346: that key and the one of
//! `[dynamic_mesh.force_reports]` (F-440, ADR 0342) default to `prescribed_gradient`. F-305 (ADR 1165):
//! `deformation = "remeshing"` with the optional table `[dynamic_mesh.remeshing]` runs the local remeshing of F-247
//! (ADR 0215) on the tetrahedral mesh of the `box_3d` box in a transient compressible run. F-1070 (ADR 1258):
//! `region_motion = <name>` moves the moving patches by a motion of `[motions]` with its `[connectors]`, loose or with the
//! strong coupling of the optional table `[dynamic_mesh.region_coupling]`.

use crate::case::{Case, Diagnostic};
use crate::motion_history::Recorder;
use crate::sim::{get_b, get_f, get_i, get_s, get_v};
use rcfd_core::expr::{Compiled, Expr};
use rcfd_core::settings::Schema;
use rcfd_core::units::Dimension;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::{move_mesh_cut, set_follow_conditions};
use rcfd_fv::compressible::{CompressibleSolver, Cons};
use rcfd_fv::fsi::{
    relaxation_from_added_mass, strong_step_motion, strong_step_with, BodyCoupling, CouplingStep, Relaxation,
    StrongCoupling, WallPressure,
};
use rcfd_fv::mesh_change::{Changed, MeshChange, LARGEST_WALL_DIFFERENCE, SPACE_TOLERANCE};
use rcfd_fv::motion_mesh::{
    step_explicit, BodyMotion, DofState, FluidLoad, MotionSource, MovingMesh, Prescribed, RigidMap, SolvedSource,
    TimeFn, WorstCell, WORST_CELL_LIMIT,
};
use rcfd_fv::pimple::{PimpleSolver, StepInfo};
use rcfd_fv::sixdof::{quat_from_axis_angle, quat_matrix, Body, BodySpec, BodyState, Integrator, Rotation};
use rcfd_fv::smoothing::{PatchClass, SmoothingMethod};
use rcfd_fv::uneven::{FalsePart, UnevenSteps};
use rcfd_fv::varden::{StepInfo as VdStepInfo, VarDensitySolver};
use rcfd_fv::FvGeometry;
use rcfd_io::native_mesh::{mesh_differences, LayerStackRecord};
use rcfd_linalg::SolveControl;
use rcfd_mesh::layering::{remap, remap_face_flux, ExtrudedStack, LayerChange, LayerStack, Section};
use rcfd_mesh::mesh::NO_VOLUME;
use rcfd_mesh::motion::{face_pyramids, moved_mesh, patch_points, EdgeCut};
use rcfd_mesh::overlap::{Fault, GapSpec};
use rcfd_mesh::remesh::{self, box_planes, RemeshSettings, TetRemesher};
use rcfd_mesh::surface::box_surface;
use rcfd_mesh::tetmesh::{tetrahedralize, TetOptions};
use rcfd_mesh::wall_shape::{ShapeGeometry, ShapeKind, WallDistance};
use rcfd_mesh::{Mesh, PatchKind};
use serde_json::Value;
use std::sync::Arc;

mod gaps;
mod motion_check;
use gaps::Gaps;
pub use motion_check::{can_check_motion, check_motion, Left, MotionCheck, Tried};

/// Removal threshold of the layer stack, ADR 0090 D3's registered value (ADR 0191 W2, Q1: no key).
pub const LAYER_REMOVAL_RATIO: f64 = 0.4;
/// Addition threshold of the layer stack, ADR 0090 D3's registered value (ADR 0191 W2, Q1: no key).
pub const LAYER_ADDITION_RATIO: f64 = 1.6;

/// Path of the cross-section of `box_3d` (ADR 0257 D2).
pub const SECTION: &str = "mesh.box_3d.section";
/// Path of the step choice of a moving compressible run (ADR 0257 D4).
pub const TIME_STEP: &str = "dynamic_mesh.compressible.time_step";

/// Path of the optional table of local remeshing (F-305, ADR 1165 D1).
pub const REMESHING: &str = "dynamic_mesh.remeshing";

/// Path of the optional table of the meshes that a run changes to (F-1509, ADR 1673).
pub const MESHES: &str = "dynamic_mesh.meshes";
/// Path of the part of the volume by which the round walls of two such meshes may differ.
const WALL_DIFFERENCE: &str = "dynamic_mesh.wall_difference";
/// Smallest part of `solver.dt` between a change of mesh and the start, the end or another change (ADR 1673, amendment 3).
const SHORTEST_STEP: f64 = 1e-3;

/// The key that repairs a tetrahedral mesh with a face above 85 degrees (F-1328, ADR 1405 D9).
const LIMIT_FACE_ANGLE: &str = "dynamic_mesh.remeshing.limit_face_angle";

/// [`rcfd_mesh::quality::check_mesh`] of the mesh of `case`, with [`name_limit_key`].
pub fn check_case_mesh(case: &Case, mesh: &rcfd_mesh::Mesh) -> rcfd_mesh::quality::QualityReport {
    name_limit_key(case, rcfd_mesh::quality::check_mesh(mesh))
}

/// When the mesh of `case` misses the angle limit and the case makes it with the tetrahedral mesher without the repair, the
/// error of its report names the key (ADR 1405 D10).
pub(crate) fn name_limit_key(
    case: &Case,
    mut q: rcfd_mesh::quality::QualityReport,
) -> rcfd_mesh::quality::QualityReport {
    let limit = rcfd_mesh::quality::Thresholds::default().non_orthogonality_error;
    if q.max_non_orthogonality > limit && remeshing_written(case) && !get_b(case, LIMIT_FACE_ANGLE) {
        if let Some(e) = q.errors.iter_mut().find(|e| e.starts_with("max non-orthogonality")) {
            e.push_str(&format!("; {LIMIT_FACE_ANGLE} = true repairs such faces"));
        }
    }
    q
}

/// True when the case writes the table `[dynamic_mesh.remeshing]`.
pub(crate) fn remeshing_written(case: &Case) -> bool {
    case.tree.to_json().pointer("/dynamic_mesh/remeshing").is_some()
}

/// The remesher of a `box_3d` case that writes `[dynamic_mesh.remeshing]` (ADR 1165 D1): ADR 0215 M0's recipe, the
/// Delaunay mesh of the box surface of `nx x ny x nz` squares with size `h0` and 3 quality sweeps, bounded by the six
/// planes of the box; `None` without the table.
pub(crate) fn remesher(case: &Case) -> Result<Option<TetRemesher>, Vec<Diagnostic>> {
    if !remeshing_written(case) {
        return Ok(None);
    }
    let h0 = get_f(case, &format!("{REMESHING}.h0"));
    if !(h0.is_finite() && h0 > 0.0) {
        return Err(vec![d(
            &format!("{REMESHING}.h0"),
            format!("h0 must be positive, got {h0}"),
        )]);
    }
    let n = |k: &str| get_i(case, k).max(1) as usize;
    let hi = [get_f(case, "mesh.lx"), get_f(case, "mesh.ly"), get_f(case, "mesh.lz")];
    let opt = TetOptions {
        size: Some(h0),
        quality_sweeps: 3,
        ..TetOptions::default()
    };
    let tm = tetrahedralize(
        &box_surface([0.0; 3], hi, [n("mesh.nx"), n("mesh.ny"), n("mesh.nz")]),
        // F-1328, ADR 1405 D9
        &TetOptions {
            limit_face_angle: get_b(case, LIMIT_FACE_ANGLE),
            ..opt
        },
    )
    .map_err(|e| vec![d(REMESHING, format!("the tetrahedral mesh of the box_3d box: {e}"))])?;
    // F-1233, ADR 1243 D3: the rule of the improvement collapse; the default is ADR 0215's
    let settings = RemeshSettings {
        collapse_made_edges: get_s(case, &format!("{REMESHING}.improvement_collapse")) == "made_edges",
        // F-1237, ADR 1449 D2
        absorbing_split: get_s(case, &format!("{REMESHING}.long_edge_split")) == "absorbing",
        ..RemeshSettings::for_size(h0)
    };
    TetRemesher::from_tet_mesh(&tm, box_planes([0.0; 3], hi), settings)
        .map(Some)
        .map_err(|e| vec![d(REMESHING, e.to_string())])
}

/// The extruded layer stack of a `box_3d` case whose `mesh.box_3d.section` is `rectangles` or `triangles` (ADR 0257 D2);
/// `None` for `box`, the uniform box of ADR 0191.
pub(crate) fn extruded_stack(case: &Case) -> Result<Option<ExtrudedStack>, Vec<Diagnostic>> {
    let section = get_s(case, SECTION);
    if section != "rectangles" && section != "triangles" {
        return Ok(None);
    }
    let n = get_i(case, "mesh.nx");
    if n < 2 {
        return Err(vec![d(
            "mesh.nx",
            format!("mesh.box_3d.section = \"{section}\" needs at least 2 layers (mesh.nx >= 2)"),
        )]);
    }
    let cross = [
        get_i(case, "mesh.ny").max(1) as usize,
        get_i(case, "mesh.nz").max(1) as usize,
    ];
    let size = [get_f(case, "mesh.ly"), get_f(case, "mesh.lz")];
    let sec = if section == "triangles" {
        Section::rect_triangles(cross, size)
    } else {
        Section::rect(cross, size)
    }
    .map_err(|e| vec![d(SECTION, e.to_string())])?;
    ExtrudedStack::uniform(
        sec,
        n as usize,
        get_f(case, "mesh.lx"),
        LAYER_REMOVAL_RATIO,
        LAYER_ADDITION_RATIO,
    )
    .map(Some)
    .map_err(|e| vec![d("mesh.nx", e.to_string())])
}

fn d(path: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path.into(),
        line: None,
        message: message.into(),
    }
}

/// Path of the optional table of the body-flow coupling (ADR 0266 D1).
pub const COUPLING: &str = "dynamic_mesh.six_dof.coupling";

/// Path of the key naming the motion of the moving patches (F-1070, ADR 1258).
pub const REGION_MOTION: &str = "dynamic_mesh.region_motion";

/// Path of the optional table of its coupling (F-1070, ADR 1258): the keys of [`COUPLING`].
pub const REGION_COUPLING: &str = "dynamic_mesh.region_coupling";

/// Path of the optional table of walls with motions of their own (F-1554, ADR 1662).
pub const WALL_MOTIONS: &str = "dynamic_mesh.wall_motions";

/// Path of the optional table of the walls that points slide along (F-1593, ADR 1678).
pub const SLIDE: &str = "dynamic_mesh.slide";

/// The keys that give a prescribed motion.
const MOTION_KEYS: [&str; 4] = [
    "displacement_expression_x",
    "displacement_expression_y",
    "displacement_expression_z",
    "rotation_angle_expression",
];

/// The motion that moves the moving patches (F-1070, ADR 1258), when the case names one.
fn region_motion(case: &Case) -> Option<String> {
    Some(get_s(case, REGION_MOTION)).filter(|n| !n.is_empty())
}

/// Whether a body or a solved motion moves the mesh, whose fluid load a coupling can iterate.
fn solved_drive(case: &Case) -> bool {
    match region_motion(case) {
        Some(n) => get_s(case, &format!("{}.{n}.kind", crate::motions::MOTIONS)) == "solved",
        None => get_s(case, "dynamic_mesh.motion") == "six_dof",
    }
}

/// The coupling table of the case: the motion's (F-1070, ADR 1258) or the six-DOF body's.
fn coupling_path(case: &Case) -> &'static str {
    if region_motion(case).is_some() {
        REGION_COUPLING
    } else {
        COUPLING
    }
}

/// F-1070, ADR 1258: the static checks of `region_motion` and `[dynamic_mesh.region_coupling]` (the section is enabled).
fn check_region_motion(case: &Case, out: &mut Vec<Diagnostic>) {
    let coupled = case.tree.to_json().pointer("/dynamic_mesh/region_coupling").is_some();
    let Some(name) = region_motion(case) else {
        if coupled {
            out.push(d(
                REGION_COUPLING,
                "the coupling of a named motion needs region_motion = <name> (a six-DOF body has [dynamic_mesh.six_dof.coupling])",
            ));
        }
        return;
    };
    let six = "dynamic_mesh.six_dof";
    let table = case.get(six).ok() != case.tree.schema_at(six).ok().map(Schema::default_value);
    if table || get_s(case, "dynamic_mesh.motion") == "six_dof" {
        out.push(d(
            REGION_MOTION,
            "region_motion and six_dof both move the patches: remove motion = \"six_dof\" and the keys of [dynamic_mesh.six_dof], or region_motion",
        ));
    }
    let all = crate::motions::names(case, crate::motions::MOTIONS);
    let p = |k: &str| format!("{}.{name}.{k}", crate::motions::MOTIONS);
    if !all.contains(&name) {
        let motions = all.join(", ");
        out.push(d(
            REGION_MOTION,
            format!("no motion '{name}' in [motions] (the motions: {motions})"),
        ));
        return;
    }
    if get_s(case, &p("kind")) == "fixed" {
        out.push(d(
            REGION_MOTION,
            format!(
                "the motion '{name}' is fixed and moves nothing; make it prescribed or solved, or remove region_motion"
            ),
        ));
    }
    if crate::comp::enabled(case) {
        out.push(d(
            REGION_MOTION,
            "a named motion moves the mesh of piso / pimple; with the compressible solver use the displacement expressions",
        ));
    }
    if !matches!(get_s(case, "dynamic_mesh.deformation").as_str(), "rigid" | "smoothing") {
        out.push(d(
            REGION_MOTION,
            "a named motion moves a mesh with deformation = \"rigid\" or \"smoothing\"; a layered or remeshed piston takes displacement_expression_x",
        ));
    }
    for k in [
        "displacement_expression_x",
        "displacement_expression_y",
        "displacement_expression_z",
        "rotation_angle_expression",
    ] {
        let key = format!("dynamic_mesh.{k}");
        if !get_s(case, &key).trim().is_empty() {
            out.push(d(
                &key,
                format!("the motion '{name}' of region_motion moves the patches; remove {k}"),
            ));
        }
    }
    if !get_s(case, &p("region")).is_empty() {
        out.push(d(
            &p("region"),
            "a dynamic mesh moves its moving_patches, not a cell zone: leave region empty",
        ));
    }
    if is_strong(case) && crate::motions::holds(case, &format!("{}.{name}", crate::motions::MOTIONS), "coupling") {
        out.push(d(
            &format!("{REGION_COUPLING}.scheme"),
            format!("strong, and [motions.{name}.coupling] asks for the explicit coupling; remove one"),
        ));
    }
}

/// The optional table `[dynamic_mesh.six_dof.coupling]` (F-350, ADR 0266 D1), whose keys
/// `[dynamic_mesh.region_coupling]` shares (F-1070, ADR 1258).
fn coupling_schema() -> Schema {
    Schema::object()
        .optional()
        .doc("Coupling of the six-DOF body with the flow (ADR 0266). Absent = the loose explicit coupling of ADR 0033 D7")
        .field(
            "scheme",
            Schema::enumeration("loose", &["loose", "strong"])
                .doc("loose: the flow force at the start of the step drives the body (ADR 0033 D7; unstable above an added-mass to body-mass ratio of about 2, ADR 0250 D3); strong: every step iterates body, mesh and flow on the force held over the step until it is converged (rcfd_fv::fsi::strong_step, ADR 0250)"),
        )
        .field(
            "relaxation",
            Schema::enumeration("aitken", &["aitken", "fixed"])
                .doc("strong: Aitken's dynamic factor (started from the factor of added_mass every step, capped at 2) or that fixed factor"),
        )
        .field("added_mass", Schema::float(0.0).doc("strong: estimate m' of the added mass [kg] (>= 0); the fixed factor, or the Aitken start, is 2M/(2M + m') (ADR 0250 D5); 0 gives 1"))
        .field("tolerance", Schema::float(1e-8).doc("strong: converged when |F_new - F|/max(|F_new|, force_scale) and the same for the moment are at most this (> 0)"))
        .field("force_scale", Schema::float(0.0).doc("strong: floor of the force norm in the convergence test [N] (>= 0), e.g. the largest spring force"))
        .field("moment_scale", Schema::float(0.0).doc("strong: floor of the moment norm in the convergence test [N m] (>= 0)"))
        .field("max_iterations", Schema::int(20).doc("strong: cap of the flow solves of one step (>= 1)"))
        .field(
            "at_cap",
            Schema::enumeration("stop", &["stop", "continue"])
                .doc("strong: a step that reaches max_iterations without converging stops the run with a located message (stop), or is kept and the run goes on with one warning (continue)"),
        )
        // F-358, ADR 0269 D1: acts with either scheme; default prescribed_gradient since ADR 0346 (ADR 0269 Q1)
        .field(
            "wall_pressure",
            Schema::enumeration("prescribed_gradient", &["extrapolated", "prescribed_gradient"])
                .doc("Wall pressure of the body force on the following (and resting) walls, loose or strong: prescribed_gradient (default, ADR 0346) = the normal part of the extrapolation from the fixed-flux pressure gradient of the last step (patch_force_moment_wall_gradient, ADR 0252, 0269); extrapolated = the cell value plus the cell gradient (patch_force_moment; first order there, low by 1/(4N) on a piston column of N cells, ADR 0252; the default before ADR 0346)"),
        )
}

/// Path of the optional table of the force reports on moving walls (F-440, ADR 0342 D1).
pub const FORCE_REPORTS: &str = "dynamic_mesh.force_reports";

/// The optional table `[dynamic_mesh.force_reports]` (F-440, ADR 0342 D1).
fn force_reports_schema() -> Schema {
    Schema::object()
        .optional()
        .doc("Wall pressure of the force, moment and force_coefficient reports on the moving walls (ADR 0342). Absent = prescribed_gradient (ADR 0346), except with layering or the compressible solver, where it is boundary_value")
        .field(
            "wall_pressure",
            Schema::enumeration("prescribed_gradient", &["boundary_value", "prescribed_gradient"])
                .doc("prescribed_gradient (default, ADR 0346) = on the following and resting walls the face pressure of rcfd_fv::sixdof::patch_force_moment_wall_gradient with the fixed-flux pressure gradient of the last step (ADR 0252, 0342); boundary_value = the stored face value of the pressure condition (the wall-cell value on a zero-gradient wall; low by 1/(2N) on an accelerated column of N cells, ADR 0269; the default before ADR 0346)"),
        )
}

/// True when the case writes the table `[dynamic_mesh.force_reports]`.
fn force_reports_written(case: &Case) -> bool {
    case.tree.to_json().pointer("/dynamic_mesh/force_reports").is_some()
}

/// True when the force reports take the corrected wall pressure (ADR 0342 D1). ADR 0346 D2: without the table the
/// default `prescribed_gradient` applies except where it is refused (layering, the compressible solver), which keep the
/// stored values silently.
fn report_wall_gradient(case: &Case) -> bool {
    get_s(case, &format!("{FORCE_REPORTS}.wall_pressure")) == "prescribed_gradient"
        && (force_reports_written(case)
            || (get_s(case, "dynamic_mesh.deformation") != "layering" && !crate::comp::enabled(case)))
}

/// ADR 0342 D3: the layered step keeps no wall gradient, and the compressible run has no following or resting walls.
/// Only a written table is refused (ADR 0346 D2: the default of an absent table falls back silently).
fn check_force_reports(case: &Case, out: &mut Vec<Diagnostic>) {
    if !force_reports_written(case) || get_s(case, &format!("{FORCE_REPORTS}.wall_pressure")) != "prescribed_gradient" {
        return;
    }
    let key = format!("{FORCE_REPORTS}.wall_pressure");
    if get_s(case, "dynamic_mesh.deformation") == "layering" {
        out.push(d(
            &key,
            "the layered piston keeps no wall pressure gradient: use wall_pressure = \"boundary_value\"",
        ));
    }
    if crate::comp::enabled(case) {
        out.push(d(
            &key,
            "the compressible solver has no following or resting walls and no force reports: use wall_pressure = \"boundary_value\"",
        ));
    }
}

/// True when the case writes its coupling table ([`coupling_path`]).
fn written(case: &Case) -> bool {
    let pointer = format!("/{}", coupling_path(case).replace('.', "/"));
    case.tree.to_json().pointer(&pointer).is_some()
}

/// The wall pressure of the body force (ADR 0269 D1; `prescribed_gradient` without the key since ADR 0346; with a
/// motion other than `six_dof` there is no body force and the key has no effect).
fn wall_pressure(case: &Case) -> WallPressure {
    if get_s(case, &format!("{}.wall_pressure", coupling_path(case))) == "prescribed_gradient" {
        WallPressure::PrescribedGradient
    } else {
        WallPressure::Extrapolated
    }
}

/// True when the case asks for the strong coupling (ADR 0266 D1).
fn is_strong(case: &Case) -> bool {
    get_s(case, &format!("{}.scheme", coupling_path(case))) == "strong"
}

/// ADR 0266 D3: the static checks of the coupling table, [`coupling_path`] (the section is enabled).
fn check_coupling(case: &Case, out: &mut Vec<Diagnostic>) {
    if !written(case) {
        return;
    }
    let path = coupling_path(case);
    let key = |k: &str| format!("{path}.{k}");
    let who = if path == COUPLING {
        "motion = \"six_dof\""
    } else {
        "a motion of kind = \"solved\""
    };
    if is_strong(case) {
        if !solved_drive(case) {
            out.push(d(
                &key("scheme"),
                format!("the strong coupling belongs to {who} (a prescribed motion has no body to couple)"),
            ));
        }
        if !strings(case, "dynamic_mesh.rest_patches").is_empty() {
            out.push(d(
                &key("scheme"),
                "the strong coupling sets the following walls only: remove rest_patches or use scheme = \"loose\"",
            ));
        }
        if get_s(case, "dynamic_mesh.six_dof.integrator") == "newmark" {
            out.push(d(
                &key("scheme"),
                "the strong coupling is derived and tested for integrator = \"rk4\" only (ADR 0250 Q6); use rk4",
            ));
        }
    }
    // ADR 0269 D3: a prescribed motion has no body force
    if wall_pressure(case) == WallPressure::PrescribedGradient && !solved_drive(case) {
        out.push(d(
            &key("wall_pressure"),
            format!("the wall pressure of the body force belongs to {who} (a prescribed motion has no body force)"),
        ));
    }
    let tol = get_f(case, &key("tolerance"));
    if !(tol.is_finite() && tol > 0.0) {
        out.push(d(
            &key("tolerance"),
            format!("the tolerance must be positive, got {tol}"),
        ));
    }
    for k in ["force_scale", "moment_scale", "added_mass"] {
        let v = get_f(case, &key(k));
        if !(v.is_finite() && v >= 0.0) {
            out.push(d(&key(k), format!("must be finite and not negative, got {v}")));
        }
    }
    let n = get_i(case, &key("max_iterations"));
    if n < 1 {
        out.push(d(
            &key("max_iterations"),
            format!("at least one iteration is needed, got {n}"),
        ));
    }
}

/// Schema of the `dynamic_mesh` section (all keys inert while `enabled = false`).
pub fn schema() -> Schema {
    let lst = |doc: &'static str| Schema::list(Schema::string("")).doc(doc);
    let nums = |doc: &'static str| Schema::list(Schema::float(0.0)).doc(doc);
    let expr = |doc: &'static str| Schema::string("").doc(doc);
    let smoothing = Schema::object()
        .doc("Interior mesh smoothing (deformation = smoothing)")
        .field(
            "method",
            Schema::enumeration("laplacian", &["laplacian", "inverse_distance", "inverse_volume"])
                .doc("Diffusivity of the point-displacement equation: 1 (laplacian), 1/l^exponent with l the distance to the nearest moving face (inverse_distance), or 1/V^exponent with V the mean initial volume of the two cells of a face, so small cells deform less (inverse_volume, ADR 0090 D4, F-290)"),
        )
        .field("exponent", Schema::float(1.0).range(0.0, 10.0).doc("Exponent of the inverse-distance or inverse-volume diffusivity"))
        .field("substeps", Schema::int(1).range(1.0, 1000.0).doc("Reserved; only 1 is implemented (the displacement from the initial mesh is solved once per step)"))
        .field("tolerance", Schema::float(1e-12).range(0.0, 1.0).doc("Relative tolerance of the displacement solve"))
        .field(
            "solves",
            Schema::enumeration("every_step", &["every_step", "once"])
                .doc("How often the displacement is solved (F-1600, ADR 1685): every_step (default, every earlier result), or once for each direction of a prescribed motion, at most five in a run (three shifts, two for a turn about a fixed axis), which are added up at every step. The points agree to the tolerance of the solve. Refused for bodies and solved motions and for every deformation but smoothing")
                .hash_omit_default()
                .write_omit_default(),
        );
    let six = Schema::object()
        .doc("Rigid body of motion = six_dof; the flow force on force_patches drives it (loose explicit coupling)")
        .field("mass", Schema::float(0.0).doc("Mass [kg] (> 0 required; 0 = unset)"))
        .field("inertia", nums("Principal moments [Ixx, Iyy, Izz] or the six components [xx, yy, zz, xy, xz, yz] about the centre of mass, kg m^2"))
        .field("position", nums("Initial centre of mass [x, y, z], m (empty = the origin)"))
        .field("velocity", nums("Initial velocity along the world's axes [m/s] (empty = at rest). A part along a locked axis is refused, and so is any velocity of a hinged body but the one that follows from its rate about the pivot (F-1307, ADR 1396)"))
        .field("angular_velocity", nums("Initial angular velocity along the body's axes, which are the world's without orientation_axis [rad/s] (empty = zero). With about_axis and hinge the start rate about the axis; a part across the axis, and any value with locked, are refused (F-1278, ADR 1330)"))
        .field("orientation_axis", nums("Axis of the initial orientation (empty = identity)"))
        .field("orientation_angle", Schema::float(0.0).doc("Angle of the initial orientation, rad"))
        .field("translation_locked", Schema::list(Schema::boolean(false)).doc("Locked world axes [x, y, z] (empty = all free)"))
        .field(
            "rotation",
            Schema::enumeration("locked", &["locked", "free", "about_axis", "hinge"])
                .doc("Rotational freedom: locked, free (Euler equations, RK4 only), about_axis (through the centre of mass, principal axis) or hinge (about axis through pivot)"),
        )
        .field("axis", nums("Rotation axis for about_axis / hinge"))
        .field("pivot", nums("A point on the hinge axis"))
        .field("stiffness", nums("Translational spring stiffness per world axis [N/m] (empty = none)"))
        .field("damping", nums("Translational damping per world axis [N s/m] (empty = none)"))
        .field("rest_position", nums("Rest position of the springs (empty = the origin)"))
        .field("torsion_stiffness", Schema::float(0.0).doc("Torsional spring stiffness, N m/rad (single-axis rotation)"))
        .field("torsion_damping", Schema::float(0.0).doc("Torsional damping, N m s/rad"))
        .field("torsion_rest_angle", Schema::float(0.0).doc("Rest angle of the torsional spring, rad"))
        .field("gravity", Schema::boolean(false).doc("Apply physics.gravity as the weight of the body"))
        .field("force_patches", lst("Patches the flow force is integrated on (empty = moving_patches)"))
        .field(
            "integrator",
            Schema::enumeration("rk4", &["rk4", "newmark"]).doc("Body integrator: rk4 or newmark (average acceleration; not for free rotation)"),
        )
        // F-350, ADR 0266 D1: an optional table, absent from every case that does not write it
        .field("coupling", coupling_schema());
    Schema::object()
        .doc("Dynamic mesh for incompressible piso / pimple runs (ADR 0033): prescribed rigid motion or a six-degree-of-freedom body; implicit Euler only, no energy / scalars / particles / sources / restart and no turbulence model except k_omega_sst with rigid or smoothing deformation (F-1259, F-1291, ADR 1354). Transient compressible runs (ADR 0191): prescribed motion with rigid, smoothing or layering deformation. Transient laminar runs with fluid.density = ideal_gas or real_gas (ADR 1663): prescribed motion with smoothing deformation, without gravity")
        .field("enabled", Schema::boolean(false).doc("Move the mesh during the run"))
        .field("motion", Schema::enumeration("prescribed", &["prescribed", "six_dof"]).doc("Where the motion of the moving patches comes from"))
        .field(
            "deformation",
            Schema::enumeration("rigid", &["rigid", "smoothing", "layering", "remeshing"])
                .doc("rigid: every point follows the motion; smoothing: the moving patches follow it and the interior points are smoothed (fixed_patches stay put, all other patches slide in their plane); layering: the piston xmax of a box_3d mesh moves by displacement_expression_x, only the layer next to it deforms, and a layer is removed below 0.4 or added above 1.6 times lx / nx (ADR 0090 D3; transient compressible runs only, F-259, ADR 0191); remeshing: the piston xmax of the tetrahedral box_3d mesh of [dynamic_mesh.remeshing] moves by displacement_expression_x with a band of 2 h0 behind it, and local operators repair the cells after every step with a conservative remap (F-247, ADR 0215; transient compressible runs only, F-305, ADR 1165)"),
        )
        .field("moving_patches", lst("Patches that carry the motion (required, except for a rigid prescribed motion)"))
        .field("follow_patches", lst("Patches whose velocity condition is the mesh velocity (empty = the moving patches); must have the default velocity condition"))
        .field("fixed_patches", lst("Smoothing only: patches whose points do not move"))
        .field(
            "rest_patches",
            lst("Rigid deformation only: walls at rest on the moving mesh (ADR 0183 P-B), face velocity (m_f/|S_f|) n_f with no tangential part, so no relative flux crosses them; not in moving_patches or follow_patches; velocity \"fixed\" with value 0")
                .hash_omit_default(),
        )
        .field("displacement_expression_x", expr("Prescribed displacement of the x direction, expression of t with unit m (empty = 0)"))
        .field("displacement_expression_y", expr("As displacement_expression_x, y direction"))
        .field("displacement_expression_z", expr("As displacement_expression_x, z direction"))
        .field("rotation_angle_expression", expr("Prescribed rotation angle (dimensionless, radian) as an expression of t (empty = 0)"))
        .field("rotation_origin", nums("Point on the rotation axis (empty = the origin)"))
        .field("rotation_axis", nums("Rotation axis (empty = z)"))
        .field("smoothing", smoothing)
        .field("six_dof", six)
        // F-259, ADR 0257 D4: an optional table, absent from every case that does not write it
        .field(
            "compressible",
            Schema::object()
                .optional()
                .doc("Options of a moving mesh with solver.algorithm = \"compressible\" (ADR 0257). Absent = the step of ADR 0191")
                .field(
                    "time_step",
                    Schema::enumeration("absolute", &["absolute", "mesh_speed"])
                        .doc("Stable step of a moving compressible run: absolute = from |u.n| + c (default, ADR 0191 W4); mesh_speed = from |u.n - w_n| + c with the normal mesh speed w_n of the last step (ADR 0207 M1, M2; the absolute step on the first step and on the step after a layer event)"),
                ),
        )
        // F-1655, ADR 1736: left out of the hash and the text at its default
        .field(
            "uneven_steps",
            Schema::enumeration(UNEVEN_DEFAULT, &["plain", "corrected"])
                .hash_omit_default()
                .write_omit_default()
                .doc("What a step does that is longer or shorter than the one before, beside a wall that speeds up or slows down (F-1655, ADR 1736). plain (default, every earlier result): the pressure of the wall's acceleration is (h1 + h2)/(2 h2) times too large in a step h2 after a step h1, however small the steps are; the velocities are right, and a run says it once in a warning. corrected: the pressure and the forces are right, for one more pressure-like solve in such a step. Steps of one length and steady walls: no difference. With piso / pimple, fluid.density = ideal_gas or real_gas and [mesh.overset]; not with solver.algorithm = compressible, which has no such error, and not with [mesh.sliding]"),
        )
        // F-1070, ADR 1258: left out of the hash and the text while empty; the table is absent unless written
        .field(
            "region_motion",
            Schema::string("")
                .hash_omit_default()
                .write_omit_default()
                .doc("The motion of [motions] that moves the moving patches (F-1070, ADR 1258): a prescribed or solved rotation, or a solved translation (dofs = [\"translation\"]), with the [connectors] on its DOF; its fluid load is that of its force_patches (empty = the moving patches). deformation = rigid or smoothing with piso / pimple; not with six_dof or the displacement and rotation expressions. Empty = motion"),
        )
        .field(
            "region_coupling",
            coupling_schema().doc("Coupling of the solved motion of region_motion with the flow (F-1070, ADR 1258): the keys of [dynamic_mesh.six_dof.coupling], added_mass being the added mass [kg] of a translation or the added inertia [kg m^2] of a rotation. Absent = the loose explicit coupling"),
        )
        // F-1044, ADR 1294 D1: an optional table, absent from every case that does not write it
        .field("wall_displacement", crate::sim::sliding_deforming::schema())
        // F-1554, ADR 1662: an optional table, absent from every case that does not write it
        .field(
            "wall_motions",
            Schema::named(
                Schema::object()
                    .doc("A prescribed motion and the walls it moves (F-1554, ADR 1662)")
                    .field("patches", lst("The patches this motion moves (required); a patch has one motion"))
                    .field("displacement_expression_x", expr("Displacement of the x direction from the first mesh, expression of t with unit m (empty = 0)"))
                    .field("displacement_expression_y", expr("As displacement_expression_x, y direction"))
                    .field("displacement_expression_z", expr("As displacement_expression_x, z direction"))
                    .field("rotation_angle_expression", expr("Rotation angle (dimensionless, radian) as an expression of t (empty = 0); the displacement is added after the rotation"))
                    .field("rotation_origin", nums("Point on the rotation axis (empty = the origin)"))
                    .field("rotation_axis", nums("Rotation axis (empty = z)")),
            )
            .optional()
            .doc("Several walls, each with its own prescribed motion, on one stretched mesh (F-1554, ADR 1662): named entries, in place of moving_patches and the displacement and rotation keys of the section. deformation = \"smoothing\" only. The run records the monitors worst_cell_ratio and worst_cell and ends before a cell turns over. Absent = one motion"),
        )
        // F-1593, ADR 1678: an optional table, absent from every case that does not write it
        .field(
            "slide",
            Schema::object()
                .optional()
                .doc("How the points of a wall that neither moves nor is fixed slide along it while deformation = \"smoothing\" stretches the mesh (F-1593, ADR 1678). With the table the run records the monitor wall_distance, the largest distance of a point from its wall. Absent = faces")
                .field(
                    "on",
                    Schema::enumeration("shape", &["shape", "faces"])
                        .doc("shape = on the true shape of the wall: plane, cylinder or cone, recognised from the first points or named in walls, else on the first triangles; faces = across the normals of the first faces, which leaves a curved wall (the way of a case without the table)"),
                )
                .field(
                    "walls",
                    Schema::named(
                        Schema::object()
                            .doc("The shape of the patch with this name")
                            .field(
                                "shape",
                                Schema::enumeration("auto", &["auto", "plane", "cylinder", "cone", "surface"])
                                    .doc("Shape of the whole patch; auto = recognised piece by piece; surface = the first triangles"),
                            )
                            .field("point", nums("A point on the plane or on the axis (empty, with axis and radius = fitted to the first points)"))
                            .field("axis", nums("Normal of the plane, or axis"))
                            .field("radius", Schema::float(0.0).doc("Radius at point [m]"))
                            .field("half_angle", Schema::float(0.0).doc("cone: half angle [rad]; the cone opens along axis")),
                    )
                    .optional()
                    .doc("Shapes of walls by the name of their patch, where the recognised one is not the right one"),
                ),
        )
        // F-1509, ADR 1673: an optional table and a key left out of the hash and the text at its default
        .field(
            "meshes",
            Schema::named(
                Schema::object()
                    .doc("A mesh that takes over during the run (F-1509, ADR 1673)")
                    .field("file", Schema::string("").doc("Mesh file (required), read as mesh.file with mesh.scale and mesh.transform. It holds the mesh as it is at its time, with the walls where the motion has brought them and the patches of the first mesh in the same order"))
                    .field("time", Schema::float(0.0).dim(Dimension::TIME).doc("Time at which this mesh takes over (after 0 and before solver.end_time); equal steps of at most solver.dt lead up to it"))
                    .field("closes", lst("The two walls between which this mesh leaves a narrow gap out: the space between them is gone and strips of wall shut its two mouths. A wall named here may have no faces in the file (ADR 1673 amendment 5)").hash_omit_default().write_omit_default())
                    .field("opens", lst("The two walls between which this mesh has a narrow gap that the mesh before left out").hash_omit_default().write_omit_default())
                    .field("gap_volume", Schema::float(0.0).hash_omit_default().write_omit_default().doc("Volume of that gap [m3], within 1e-6 of the volume of the mesh; at most 1 percent of the space at each mouth"))
                    .field("separates", Schema::boolean(true).hash_omit_default().write_omit_default().doc("The gap is the only way between two spaces, so shutting it parts them (default); false = there is a way round it")),
            )
            .optional()
            .doc("Meshes that the run changes to on the way (F-1509, ADR 1673): named entries, used in the order of their times. deformation = \"smoothing\", a prescribed motion, laminar, with piso / pimple or the variable-density solver with an ideal gas. Mass, momentum and energy are carried by the common volumes of the cells. The run records mesh_volume_step and mesh_pressure_step at each change. Absent = one mesh"),
        )
        .field(
            "wall_difference",
            Schema::float(SPACE_TOLERANCE)
                .range(0.0, LARGEST_WALL_DIFFERENCE)
                .hash_omit_default()
                .write_omit_default()
                .doc("Part of the volume by which a mesh of [dynamic_mesh.meshes] may differ from the one it takes over from, where round walls have other points (default 1e-6: the same points; largest 4e-3, a round wall of 41 faces). Elsewhere than at such walls a difference is refused"),
        )
        // F-440, ADR 0342 D1: an optional table, absent from every case that does not write it
        .field("force_reports", force_reports_schema())
        // F-305, ADR 1165 D1: an optional table, absent from every case that does not write it
        .field(
            "remeshing",
            Schema::object()
                .optional()
                .doc("Local remeshing of deformation = \"remeshing\" (F-305, ADR 1165): the mesh of mesh.generator = \"box_3d\" becomes the tetrahedral mesh of its box, remeshed during the run (ADR 0215)")
                .field(
                    "generator",
                    Schema::enumeration("tetrahedral", &["tetrahedral"])
                        .doc("tetrahedral: the Delaunay mesh of the box [0, lx] x [0, ly] x [0, lz] whose surface is cut into nx x ny x nz squares, with size h0 and 3 quality sweeps (ADR 0215 M0); patches xmin, xmax, ymin, ymax, zmin, zmax, all walls"),
                )
                .field("h0", Schema::float(0.0).doc("Target edge length [m] (> 0): edges are kept within [0.5 h0, 2 h0], the band behind the piston is 2 h0 wide (ADR 0215 S1)"))
                .field(
                    "improvement_collapse",
                    Schema::enumeration("cavity_edges", &["cavity_edges", "made_edges"])
                        .doc("Which edges refuse a collapse that would improve a poor cell when they are longer than 2 h0: cavity_edges = every edge of the cells it leaves (default, ADR 0215 amendment 2); made_edges = only the edges the collapse makes, so a long edge already in the cavity does not hold a poor cell (F-1233, ADR 1243)"),
                )
                .field(
                    "limit_face_angle",
                    Schema::boolean(true)
                        .hash_omit_default()
                        .write_omit_default()
                        .doc("Repair the first mesh when it has a face above 85 degrees non-orthogonality, the limit of the mesh check: the cells round such a face are filled again, the surface stays (F-1328, ADR 1405). A mesh within the limit is not changed (default). false = the mesh as the mesher leaves it"),
                )
                .field(
                    "long_edge_split",
                    Schema::enumeration("midpoint", &["midpoint", "absorbing"])
                        .hash_omit_default()
                        .write_omit_default()
                        .doc("How an edge longer than 2 h0 on an edge of the box is split: midpoint = at its midpoint, or not at all while a point beside it is in the way (default, ADR 0215); absorbing = then with that point drawn into the new one, or at a point of the edge clear of it (F-1237, ADR 1449)"),
                ),
        )
}

/// True when the section is enabled.
pub fn enabled(case: &Case) -> bool {
    get_b(case, "dynamic_mesh.enabled")
}

/// Whether the case runs k-omega SST on its dynamic mesh (F-1259, ADR 1309; F-1291, ADR 1354 D1): rigid or smoothing, with piso or
/// pimple, whatever moves the patches. The registry condition `dm_turbulence` says the same.
pub(crate) fn takes_sst(case: &Case) -> bool {
    enabled(case)
        && crate::turb::is_sst(case)
        && matches!(get_s(case, "solver.algorithm").as_str(), "piso" | "pimple")
        && matches!(get_s(case, "dynamic_mesh.deformation").as_str(), "rigid" | "smoothing")
}

pub(crate) fn strings(case: &Case, path: &str) -> Vec<String> {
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

/// The three numbers at `path`, or `def`.
fn vec_or(case: &Case, path: &str, def: Vec3) -> Vec3 {
    let v = floats(case, path);
    if v.len() == 3 {
        [v[0], v[1], v[2]]
    } else {
        def
    }
}

/// The body of `motion = "six_dof"` at its start.
fn six_dof_body(case: &Case) -> Result<Body, Vec<Diagnostic>> {
    let v3 = |k: &str, def: Vec3| vec_or(case, &format!("dynamic_mesh.{k}"), def);
    let p = |k: &str| format!("dynamic_mesh.six_dof.{k}");
    let inertia = floats(case, &p("inertia"));
    let mut spec = BodySpec::new(get_f(case, &p("mass")), [inertia[0], inertia[1], inertia[2]]);
    if inertia.len() == 6 {
        spec.inertia[0][1] = inertia[3];
        spec.inertia[1][0] = inertia[3];
        spec.inertia[0][2] = inertia[4];
        spec.inertia[2][0] = inertia[4];
        spec.inertia[1][2] = inertia[5];
        spec.inertia[2][1] = inertia[5];
    }
    let locked = case
        .tree
        .get(&p("translation_locked"))
        .ok()
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default();
    for (i, l) in spec.translation_locked.iter_mut().enumerate() {
        *l = locked.get(i).and_then(Value::as_bool).unwrap_or(false);
    }
    let axis = v3("six_dof.axis", [0.0, 0.0, 1.0]);
    spec.rotation = match get_s(case, &p("rotation")).as_str() {
        "free" => Rotation::Free,
        "about_axis" => Rotation::AboutAxis { axis },
        "hinge" => Rotation::Hinge {
            point: v3("six_dof.pivot", vec3::ZERO),
            axis,
        },
        _ => Rotation::Locked,
    };
    if get_b(case, &p("gravity")) {
        spec.gravity = get_v(case, "physics.gravity", vec3::ZERO);
    }
    spec.stiffness = v3("six_dof.stiffness", vec3::ZERO);
    spec.damping = v3("six_dof.damping", vec3::ZERO);
    spec.rest_position = v3("six_dof.rest_position", vec3::ZERO);
    spec.torsion_stiffness = get_f(case, &p("torsion_stiffness"));
    spec.torsion_damping = get_f(case, &p("torsion_damping"));
    spec.rest_angle = get_f(case, &p("torsion_rest_angle"));
    let mut st = BodyState::at(v3("six_dof.position", vec3::ZERO));
    st.v = v3("six_dof.velocity", vec3::ZERO);
    st.w = v3("six_dof.angular_velocity", vec3::ZERO);
    let oa = v3("six_dof.orientation_axis", vec3::ZERO);
    if vec3::norm(oa) > 0.0 {
        st.q = quat_from_axis_angle(oa, get_f(case, &p("orientation_angle")));
    }
    if st.w != vec3::ZERO {
        // F-1278, ADR 1330 E2: `Body` derives the rate of a single-axis rotation from `theta_dot`
        st.theta_dot = start_rate(spec.rotation, &st).map_err(|e| vec![d(START_RATE, e)])?;
    }
    Body::new(spec, st).map_err(|e| vec![d("dynamic_mesh.six_dof", e)])
}

const START_RATE: &str = "dynamic_mesh.six_dof.angular_velocity";

/// F-1278, ADR 1330 E1 to E4: the start rate about the axis (0 for a free rotation, which takes the vector `st.w` itself), or why
/// the body cannot turn as `st.w` says, and what to write instead.
fn start_rate(rotation: Rotation, st: &BodyState) -> Result<f64, String> {
    let (kind, axis) = match rotation {
        Rotation::Free => return Ok(0.0),
        Rotation::Locked => {
            return Err("with rotation = \"locked\" the body cannot turn; set rotation = \"free\", \"about_axis\" or \"hinge\", or leave the key out".into())
        }
        Rotation::AboutAxis { axis } => ("about_axis", vec3::unit(axis)),
        Rotation::Hinge { axis, .. } => ("hinge", vec3::unit(axis)),
    };
    let r = quat_matrix(st.q);
    let world = r.map(|row| vec3::dot(row, st.w));
    let rate = vec3::dot(axis, world);
    let along = vec3::scale(axis, rate);
    if vec3::norm(vec3::sub(world, along)) <= 1e-6 * vec3::norm(st.w) {
        return Ok(rate);
    }
    // back to the body's axes; no "-0.0" in the message
    let keep = [0, 1, 2].map(|j| (0..3).map(|i| r[i][j] * along[i]).sum::<f64>() + 0.0);
    Err(format!(
        "with rotation = \"{kind}\" the body turns about its axis only, and {:?} rad/s has a part across it; write {keep:?}",
        st.w
    ))
}

/// F-1307, ADR 1396 D1: why the body cannot start with the velocity `v` of its case, and what to write instead. Up to `1e-6 |v|`,
/// the rounding of typed numbers, the difference is dropped.
fn start_velocity(body: &Body, v: Vec3) -> Option<String> {
    let v0 = body.state.v.map(|x| x + 0.0); // no "-0.0" in the message
    let off = vec3::norm(vec3::sub(v, v0));
    if off <= 1e-6 * vec3::norm(v) {
        return None;
    }
    let hinge = matches!(body.spec.rotation, Rotation::Hinge { .. });
    let why = if hinge {
        "with rotation = \"hinge\" the velocity of the centre of mass follows from the rate about the pivot".to_string()
    } else {
        let held = ["x", "y", "z"].iter().zip(body.spec.translation_locked);
        let held: Vec<&str> = held.filter_map(|(n, l)| l.then_some(*n)).collect();
        format!("translation_locked holds the body along {}", held.join(", "))
    };
    // a body with a part left would start at rest without the key
    let or = if hinge || v0 == vec3::ZERO {
        " or leave the key out"
    } else {
        ""
    };
    Some(format!("{why}: it starts with {v0:?} m/s, not {v:?}; write {v0:?}{or}"))
}

pub(crate) fn compile_t(case: &Case, path: &str, dim: Dimension) -> Result<Option<Compiled>, Diagnostic> {
    let src = get_s(case, path);
    if src.trim().is_empty() {
        return Ok(None);
    }
    let ctx = crate::exprs::spatial_context(case);
    let e = Expr::parse(&src).map_err(|e| d(path, format!("{e}")))?;
    let c = e.compile(&ctx).map_err(|e| d(path, format!("{e}")))?;
    if c.dimension() != dim {
        return Err(d(
            path,
            format!("expression has dimension '{}' but '{dim}' is required", c.dimension()),
        ));
    }
    Ok(Some(c))
}

/// The checks of the displacement and rotation keys of the table `at`: the section itself or an entry of [`WALL_MOTIONS`].
fn check_expressions(case: &Case, at: &str, out: &mut Vec<Diagnostic>) {
    for k in ["x", "y", "z"] {
        if let Err(e) = compile_t(case, &format!("{at}.displacement_expression_{k}"), Dimension::LENGTH) {
            out.push(e);
        }
    }
    let rot = compile_t(case, &format!("{at}.rotation_angle_expression"), Dimension::NONE);
    let has_rot = match &rot {
        Ok(c) => c.is_some(),
        Err(e) => {
            out.push(e.clone());
            false
        }
    };
    let axis = floats(case, &format!("{at}.rotation_axis"));
    if !axis.is_empty() && axis.len() != 3 {
        out.push(d(&format!("{at}.rotation_axis"), "needs three components"));
    }
    if has_rot && axis.len() == 3 && vec3::norm([axis[0], axis[1], axis[2]]) == 0.0 {
        out.push(d(
            &format!("{at}.rotation_axis"),
            "the rotation axis must have non-zero length",
        ));
    }
    let origin = format!("{at}.rotation_origin");
    if !matches!(floats(case, &origin).len(), 0 | 3) {
        out.push(d(&origin, "needs three components"));
    }
}

/// The names of the entries of [`WALL_MOTIONS`].
pub(crate) fn wall_motions(case: &Case) -> Vec<String> {
    case.tree.names(WALL_MOTIONS).unwrap_or_default()
}

/// The patches that move with the mesh, under one motion or several.
pub(crate) fn moving_patches(case: &Case) -> Vec<String> {
    let own = wall_motions(case)
        .into_iter()
        .map(|n| format!("{WALL_MOTIONS}.{n}.patches"));
    std::iter::once("dynamic_mesh.moving_patches".to_string())
        .chain(own)
        .flat_map(|path| strings(case, &path))
        .collect()
}

/// F-1554, ADR 1662: the static checks of `[dynamic_mesh.wall_motions]` (the section is enabled).
fn check_wall_motions(case: &Case, out: &mut Vec<Diagnostic>) {
    let names = wall_motions(case);
    if names.is_empty() {
        return;
    }
    if get_s(case, "dynamic_mesh.deformation") != "smoothing" {
        out.push(d(
            WALL_MOTIONS,
            "walls with motions of their own stretch the mesh between them: set deformation = \"smoothing\" (rigid moves every point by one motion, layering and remeshing move one piston)",
        ));
    }
    if crate::sim::has_mesh_sliding(case) {
        out.push(d(
            WALL_MOTIONS,
            "not available with [mesh.sliding], whose rotor walls move by [dynamic_mesh.wall_displacement]",
        ));
    }
    if get_s(case, "dynamic_mesh.motion") == "six_dof" || region_motion(case).is_some() {
        out.push(d(
            WALL_MOTIONS,
            "a body (motion = \"six_dof\") or a motion of [motions] (region_motion) is not available beside walls with prescribed motions of their own",
        ));
    }
    if !strings(case, "dynamic_mesh.moving_patches").is_empty() {
        out.push(d(
            "dynamic_mesh.moving_patches",
            "every entry of [dynamic_mesh.wall_motions] names its own patches: remove moving_patches",
        ));
    }
    let given = |at: &str| {
        MOTION_KEYS
            .map(|k| format!("{at}.{k}"))
            .into_iter()
            .filter(|k| !get_s(case, k).trim().is_empty())
    };
    for key in given("dynamic_mesh") {
        out.push(d(
            &key,
            "the walls move by the entries of [dynamic_mesh.wall_motions]: write the expression there",
        ));
    }
    let fixed = strings(case, "dynamic_mesh.fixed_patches");
    let mut seen: Vec<(String, &str)> = Vec::new();
    for name in &names {
        let at = format!("{WALL_MOTIONS}.{name}");
        let key = format!("{at}.patches");
        let patches = strings(case, &key);
        if patches.is_empty() {
            out.push(d(&key, "name at least one patch that this motion moves"));
        }
        for p in patches {
            if let Some((_, other)) = seen.iter().find(|(q, _)| *q == p) {
                out.push(d(
                    &key,
                    format!("patch '{p}' is also moved by '{other}'; a wall has one motion"),
                ));
            } else if fixed.contains(&p) {
                out.push(d(
                    &key,
                    format!("patch '{p}' is also in fixed_patches, whose points do not move"),
                ));
            } else {
                seen.push((p, name));
            }
        }
        if given(&at).next().is_none() {
            out.push(d(
                &at,
                "this motion moves nothing: give it a displacement or a rotation, or list its patches in fixed_patches",
            ));
        }
        check_expressions(case, &at, out);
    }
}

/// Whether the case writes `[dynamic_mesh.slide]`.
fn slides(case: &Case) -> bool {
    case.tree
        .get("dynamic_mesh")
        .ok()
        .is_some_and(|m| m.get("slide").is_some())
}

/// The shapes of `[dynamic_mesh.slide.walls]`: patch, kind and the geometry when the case gives it.
fn slide_walls(case: &Case) -> Vec<(String, ShapeKind, Option<ShapeGeometry>)> {
    let names = case.tree.names(&format!("{SLIDE}.walls")).unwrap_or_default();
    let one = |n: String| {
        let at = format!("{SLIDE}.walls.{n}");
        let kind = match get_s(case, &format!("{at}.shape")).as_str() {
            "plane" => ShapeKind::Plane,
            "cylinder" => ShapeKind::Cylinder,
            "cone" => ShapeKind::Cone,
            "surface" => ShapeKind::Surface,
            _ => ShapeKind::Auto,
        };
        let given = !floats(case, &format!("{at}.axis")).is_empty();
        let geometry = given.then(|| ShapeGeometry {
            point: vec_or(case, &format!("{at}.point"), vec3::ZERO),
            axis: vec_or(case, &format!("{at}.axis"), [0.0, 0.0, 1.0]),
            radius: get_f(case, &format!("{at}.radius")),
            half_angle: get_f(case, &format!("{at}.half_angle")),
        });
        (n, kind, geometry)
    };
    names.into_iter().map(one).collect()
}

/// F-1593, ADR 1678: the static checks of `[dynamic_mesh.slide]` (the section is enabled).
fn check_slide(case: &Case, out: &mut Vec<Diagnostic>) {
    if !slides(case) {
        return;
    }
    if get_s(case, "dynamic_mesh.deformation") != "smoothing" {
        out.push(d(SLIDE, "only deformation = \"smoothing\" slides points along walls"));
    }
    if crate::sim::has_mesh_sliding(case) {
        out.push(d(SLIDE, "not available with [mesh.sliding]"));
    }
    for (name, kind, _) in slide_walls(case) {
        let at = format!("{SLIDE}.walls.{name}");
        let [point, axis] = ["point", "axis"].map(|k| floats(case, &format!("{at}.{k}")));
        for (k, v) in [("point", &point), ("axis", &axis)] {
            if !matches!(v.len(), 0 | 3) {
                out.push(d(&format!("{at}.{k}"), "needs three components"));
            }
        }
        if !axis.is_empty() && axis.iter().all(|a| *a == 0.0) {
            out.push(d(&format!("{at}.axis"), "the axis must have non-zero length"));
        }
        let [radius, angle] = ["radius", "half_angle"].map(|k| get_f(case, &format!("{at}.{k}")));
        let round = matches!(kind, ShapeKind::Cylinder | ShapeKind::Cone);
        let given = !point.is_empty() || !axis.is_empty() || radius != 0.0 || angle != 0.0;
        let whole = !point.is_empty() && !axis.is_empty() && (radius > 0.0) == round;
        if given && matches!(kind, ShapeKind::Auto | ShapeKind::Surface) {
            out.push(d(
                &format!("{at}.shape"),
                "point, axis, radius and half_angle belong to a plane, a cylinder or a cone",
            ));
        } else if given && !whole {
            out.push(d(
                &at,
                "give point and axis together, and with a cylinder or a cone a positive radius; or none of them, to fit the shape to the first points",
            ));
        }
        if angle != 0.0 && (kind != ShapeKind::Cone || angle.abs() >= std::f64::consts::FRAC_PI_2) {
            out.push(d(&format!("{at}.half_angle"), "the half angle of a cone, below pi / 2"));
        }
    }
}

/// F-1593, ADR 1678: the patches of `[dynamic_mesh.slide.walls]` are walls along which points of `mesh` slide.
fn check_slide_walls(
    mesh: &Mesh,
    classes: &[PatchClass],
    named: &[(String, ShapeKind, Option<ShapeGeometry>)],
) -> Result<(), Vec<Diagnostic>> {
    let mut errs = Vec::new();
    for (n, ..) in named {
        let at = format!("{SLIDE}.walls.{n}");
        match mesh.patches().iter().zip(classes).find(|(p, _)| p.name == *n) {
            None => errs.push(d(&at, format!("unknown patch '{n}'"))),
            Some((p, c)) if *c != PatchClass::Slip || matches!(p.kind, PatchKind::Empty | PatchKind::Cyclic) => {
                errs.push(d(
                    &at,
                    format!("no point slides along '{n}': it moves, is fixed or does not bound the flow"),
                ));
            }
            _ => {}
        }
    }
    if errs.is_empty() {
        Ok(())
    } else {
        Err(errs)
    }
}

/// The meshes of [`MESHES`] in the order of their times: name and time.
pub(crate) fn later_meshes(case: &Case) -> Vec<(String, f64)> {
    let names = case.tree.names(MESHES).unwrap_or_default();
    let mut out: Vec<(String, f64)> = names
        .into_iter()
        .map(|n| {
            let time = get_f(case, &format!("{MESHES}.{n}.time"));
            (n, time)
        })
        .collect();
    out.sort_by(|a, b| a.1.total_cmp(&b.1));
    out
}

/// The files that a run of `case` reads for its later meshes, in the order of their times: key and file as written. Empty
/// unless the section is enabled. A caller that confines `mesh.file` confines these too (ADR 1673 amendment 4).
pub fn later_mesh_files(case: &Case) -> Vec<(String, String)> {
    if !enabled(case) {
        return Vec::new();
    }
    let of = |(n, _): (String, f64)| {
        let key = format!("{MESHES}.{n}.file");
        let file = get_s(case, &key);
        (!file.trim().is_empty()).then_some((key, file))
    };
    later_meshes(case).into_iter().filter_map(of).collect()
}

/// F-1509, ADR 1673: the static checks of `[dynamic_mesh.meshes]` (the section is enabled).
fn check_meshes(case: &Case, out: &mut Vec<Diagnostic>) {
    let meshes = later_meshes(case);
    if meshes.is_empty() {
        if get_f(case, WALL_DIFFERENCE) != SPACE_TOLERANCE {
            out.push(d(
                WALL_DIFFERENCE,
                "this is the difference that a change of mesh allows, and the case has no [dynamic_mesh.meshes]",
            ));
        }
        return;
    }
    let real = crate::vd::real_gas(case);
    let turbulent = !matches!(get_s(case, "turbulence.model").as_str(), "" | "laminar");
    let body = get_s(case, "dynamic_mesh.motion") == "six_dof" || region_motion(case).is_some();
    let refused = [
        (
            get_s(case, "dynamic_mesh.deformation") != "smoothing",
            "dynamic_mesh.deformation",
            "a run changes its mesh with deformation = \"smoothing\" only",
        ),
        (
            body,
            MESHES,
            "a run changes its mesh with a prescribed motion only: where a body or a motion of [motions] will be at a later time is not known when the meshes are made",
        ),
        (
            crate::sim::has_mesh_sliding(case),
            MESHES,
            "not available with [mesh.sliding]",
        ),
        (
            crate::comp::enabled(case),
            MESHES,
            "not available with solver.algorithm = \"compressible\"; use pimple with fluid.density = \"ideal_gas\"",
        ),
        (turbulent, MESHES, "not available with a turbulence model"),
        (real, MESHES, "the variable-density solver changes its mesh with an ideal gas only"),
        (
            crate::timectl::requested(case),
            MESHES,
            "not available with the adaptive time step: use solver.dt, which is made shorter so that a step ends on each change",
        ),
    ];
    for (_, key, why) in refused.iter().filter(|(on, ..)| *on) {
        out.push(d(key, format!("{why} (ADR 1673)")));
    }
    let (dt, end) = (get_f(case, "solver.dt"), get_f(case, "solver.end_time"));
    let room = SHORTEST_STEP * dt;
    let mut before = (0.0, "the start of the run".to_string());
    for (n, time) in &meshes {
        let at = format!("{MESHES}.{n}");
        if get_s(case, &format!("{at}.file")).trim().is_empty() {
            out.push(d(&format!("{at}.file"), "name the mesh file"));
        }
        let key = format!("{at}.time");
        if !time.is_finite() || *time <= 0.0 || end - time < room {
            out.push(d(
                &key,
                format!("the change must lie after 0 and before solver.end_time = {end} s, got {time} s"),
            ));
        } else if time - before.0 < room {
            out.push(d(
                &key,
                format!("{time} s is less than a thousandth of solver.dt after {}", before.1),
            ));
        }
        before = (*time, format!("'{n}'"));
        check_gap(case, &at, out);
    }
}

/// ADR 1673 amendment 5: the static checks of the gap of the entry `at` of [`MESHES`].
fn check_gap(case: &Case, at: &str, out: &mut Vec<Diagnostic>) {
    let [closes, opens] = ["closes", "opens"].map(|k| strings(case, &format!("{at}.{k}")));
    let volume = get_f(case, &format!("{at}.gap_volume"));
    if !closes.is_empty() && !opens.is_empty() {
        out.push(d(
            &format!("{at}.opens"),
            "one change of mesh closes a gap or opens one, not both",
        ));
    }
    for (k, walls) in [("closes", &closes), ("opens", &opens)] {
        if !walls.is_empty() && (walls.len() != 2 || walls[0] == walls[1]) {
            out.push(d(&format!("{at}.{k}"), "name the two walls on the sides of the gap"));
        }
    }
    let named = !closes.is_empty() || !opens.is_empty();
    let key = format!("{at}.gap_volume");
    if named && (!volume.is_finite() || volume <= 0.0) {
        out.push(d(&key, "give the volume of the gap in m3, above 0"));
    } else if !named && volume != 0.0 {
        out.push(d(
            &key,
            "this is the volume of a gap: name its two walls in closes or opens",
        ));
    }
    if !named && !get_b(case, &format!("{at}.separates")) {
        out.push(d(
            &format!("{at}.separates"),
            "this belongs to a gap: name its two walls in closes or opens",
        ));
    }
}

/// The gap of the entry `name` of [`MESHES`].
fn gap_of(case: &Case, name: &str) -> Option<GapSpec> {
    let at = format!("{MESHES}.{name}");
    let [closes, opens] = ["closes", "opens"].map(|k| strings(case, &format!("{at}.{k}")));
    let walls = if opens.is_empty() { closes } else { opens.clone() };
    Some(GapSpec {
        opens: !opens.is_empty(),
        walls: walls.try_into().ok()?,
        volume: get_f(case, &format!("{at}.gap_volume")),
        separates: get_b(case, &format!("{at}.separates")),
    })
}

/// The keys of the gaps that open in a run of the low-Mach mode, whose two sides need nearly the same pressure by then.
pub(crate) fn low_mach_openings(case: &Case) -> Vec<String> {
    if !enabled(case) || !crate::vd::enabled(case) || get_s(case, "fluid.mode") != "low_mach" {
        return Vec::new();
    }
    let opens = |(n, _): (String, f64)| {
        let gap = gap_of(case, &n)?;
        (gap.opens && gap.separates).then(|| format!("{MESHES}.{n}.opens"))
    };
    later_meshes(case).into_iter().filter_map(opens).collect()
}

/// The walls that may have no faces in the first mesh: those of the first gap, when it opens.
fn bare_at_start(case: &Case) -> Vec<String> {
    let mut gaps = later_meshes(case).into_iter().filter_map(|(n, _)| gap_of(case, &n));
    gaps.next().filter(|g| g.opens).map_or(Vec::new(), |g| g.walls.to_vec())
}

/// The prescribed motion of the table `at`: the section itself or an entry of [`WALL_MOTIONS`].
fn prescribed(case: &Case, at: &str) -> Result<Prescribed, Vec<Diagnostic>> {
    let c = |k: &str, dim| compile_t(case, &format!("{at}.{k}"), dim).map_err(|e| vec![e]);
    let disp = [
        c("displacement_expression_x", Dimension::LENGTH)?,
        c("displacement_expression_y", Dimension::LENGTH)?,
        c("displacement_expression_z", Dimension::LENGTH)?,
    ];
    let an = c("rotation_angle_expression", Dimension::NONE)?;
    // F-1065, ADR 1232: the expressions at [0, 0, 0, t] as the prescribed source's angle and translation
    let angle: TimeFn<f64> = Box::new(move |t| an.as_ref().map_or(0.0, |c| c.eval(&[0.0, 0.0, 0.0, t])));
    let translation: TimeFn<Vec3> = Box::new(move |t| {
        let slots = [0.0, 0.0, 0.0, t];
        [0, 1, 2].map(|i| disp[i].as_ref().map_or(0.0, |c| c.eval(&slots)))
    });
    let origin = vec_or(case, &format!("{at}.rotation_origin"), vec3::ZERO);
    let axis = vec_or(case, &format!("{at}.rotation_axis"), [0.0, 0.0, 1.0]);
    Ok(Prescribed::new(origin, axis, angle, translation))
}

/// F-1554, ADR 1662: a mesh point on walls of two entries would have two places.
fn check_shared_points(mesh: &Mesh, walls: &[(String, Vec<String>)]) -> Result<(), Vec<Diagnostic>> {
    let mut of = vec![usize::MAX; mesh.n_points()];
    for (i, (name, patches)) in walls.iter().enumerate() {
        for q in patches.iter().filter_map(|p| patch_points(mesh, p)).flatten() {
            if of[q] != usize::MAX && of[q] != i {
                let [x, y, z] = mesh.points()[q];
                let other = &walls[of[q]].0;
                return Err(vec![d(
                    &format!("{WALL_MOTIONS}.{name}.patches"),
                    format!("the walls of '{name}' and '{other}' touch at ({x:.4e}, {y:.4e}, {z:.4e}), and a point has one motion: move them by one entry, or leave a gap between them"),
                )]);
            }
            of[q] = i;
        }
    }
    Ok(())
}

/// Path of the key for one smoothing solve per direction of motion (F-1600, ADR 1685).
const SOLVES: &str = "dynamic_mesh.smoothing.solves";

/// Whether the case solves its smoothing once per direction of motion.
fn solves_once(case: &Case) -> bool {
    get_s(case, SOLVES) == "once"
}

/// F-1600, ADR 1685: why a case with one solve per direction of motion is refused, if it is.
fn no_single_solve(case: &Case) -> Option<&'static str> {
    if crate::sim::has_mesh_sliding(case) {
        Some("[mesh.sliding] solves its own smoothing at every step: leave the key at \"every_step\"")
    } else if !enabled(case) {
        None
    } else if get_s(case, "dynamic_mesh.deformation") != "smoothing" {
        Some("one solve per direction of motion belongs to dynamic_mesh.deformation = \"smoothing\"")
    } else if solved_drive(case) {
        Some(
            "one solve per direction of motion needs a prescribed motion (shifts and a turn about a fixed axis), not a body or a \
             solved motion: leave the key at \"every_step\"",
        )
    } else {
        None
    }
}

/// Static checks of the `dynamic_mesh` section.
pub fn check(case: &Case) -> Vec<Diagnostic> {
    let mut out = check_tables(case);
    // F-1655, ADR 1736: where no code reads the key
    if uneven_steps(case) == UnevenSteps::Corrected {
        for (on, why) in [
            (
                crate::comp::enabled(case),
                "belongs to the implicit solvers; the explicit steps of solver.algorithm = \"compressible\" have no such error",
            ),
            (
                crate::sim::has_mesh_sliding(case),
                "is not available with [mesh.sliding]; its steps are equal but for a last step cut at end_time, so let end_time be a whole number of steps",
            ),
        ] {
            if on {
                out.push(d(UNEVEN, format!("uneven_steps = \"corrected\" {why}")));
            }
        }
    }
    out
}

/// The checks of the tables that move or change the mesh.
fn check_tables(case: &Case) -> Vec<Diagnostic> {
    // F-342, ADR 0262 D5: the static checks of [mesh.adapt] (empty without the table), with the other mesh-changing tables
    let mut out = crate::sim::adapt_check(case);
    // F-303, ADR 0637 D5: the static checks of [mesh.sliding] (empty without the table)
    out.extend(crate::sim::sliding_check(case));
    // F-1044, ADR 1294 D4: those of [dynamic_mesh.wall_displacement] (empty without the table)
    out.extend(crate::sim::sliding_deforming::check(case));
    // F-312, ADR 1163 D5: the static checks of [mesh.overset] (empty without the table)
    out.extend(crate::sim::overset_check(case));
    // ADR 0257 D5 N2: the cross-section belongs to the generator box_3d (checked with or without a moving mesh)
    let section = get_s(case, SECTION);
    if !section.is_empty()
        && section != "box"
        && (get_s(case, "mesh.source") == "file" || get_s(case, "mesh.generator") != "box_3d")
    {
        out.push(d(
            SECTION,
            format!("section = \"{section}\" belongs to mesh.generator = \"box_3d\"; remove the table [mesh.box_3d] or use that generator"),
        ));
    }
    // ADR 1165 D4 E2 to E4: the table belongs to a moving mesh with deformation = "remeshing"
    let remeshing = get_s(case, "dynamic_mesh.deformation") == "remeshing";
    if remeshing_written(case) {
        if !(enabled(case) && remeshing) {
            out.push(d(
                REMESHING,
                "the table [dynamic_mesh.remeshing] belongs to dynamic_mesh.enabled = true with deformation = \"remeshing\"",
            ));
        }
        let h0 = get_f(case, &format!("{REMESHING}.h0"));
        if !(h0.is_finite() && h0 > 0.0) {
            out.push(d(&format!("{REMESHING}.h0"), format!("h0 must be positive, got {h0}")));
        }
    }
    if let Some(why) = no_single_solve(case).filter(|_| solves_once(case)) {
        out.push(d(SOLVES, why));
    }
    if !enabled(case) {
        return out;
    }
    let motion = get_s(case, "dynamic_mesh.motion");
    let rigid = get_s(case, "dynamic_mesh.deformation") == "rigid";
    // F-259, ADR 0191 W5: the compressible solver and the layer stack branch off the incompressible checks
    let compressible = crate::comp::enabled(case);
    let layering = get_s(case, "dynamic_mesh.deformation") == "layering";
    // ADR 0183 P-B: a rigid prescribed motion moves every point and may have no moving (following) patch
    // (a solved region motion needs them for its load, ADR 1258)
    if strings(case, "dynamic_mesh.moving_patches").is_empty()
        && wall_motions(case).is_empty()
        && !(rigid && motion == "prescribed" && !(region_motion(case).is_some() && solved_drive(case)))
    {
        out.push(d("dynamic_mesh.moving_patches", "name at least one moving patch"));
    }
    let rest = !strings(case, "dynamic_mesh.rest_patches").is_empty();
    if rest && compressible {
        // ADR 0191 E4
        out.push(d(
            "dynamic_mesh.rest_patches",
            "walls at rest belong to piso / pimple; with the compressible solver a slip wall that moves with the mesh carries the mesh speed itself (ADR 0090 D2, ADR 0191)",
        ));
    } else if rest && !rigid {
        out.push(d(
            "dynamic_mesh.rest_patches",
            "walls at rest are available with deformation = \"rigid\" only (ADR 0183 P-B)",
        ));
    }
    check_expressions(case, "dynamic_mesh", &mut out);
    // F-1554, ADR 1662 (nothing without the table)
    check_wall_motions(case, &mut out);
    // F-1593, ADR 1678 (nothing without the table)
    check_slide(case, &mut out);
    // F-1509, ADR 1673 (nothing without the table)
    check_meshes(case, &mut out);
    if get_f(case, "dynamic_mesh.smoothing.exponent") < 0.0 {
        out.push(d("dynamic_mesh.smoothing.exponent", "must not be negative"));
    }
    if get_i(case, "dynamic_mesh.smoothing.substeps") != 1 {
        out.push(d("dynamic_mesh.smoothing.substeps", "only 1 is implemented"));
    }
    if motion == "six_dof" {
        if get_f(case, "dynamic_mesh.six_dof.mass") <= 0.0 {
            out.push(d("dynamic_mesh.six_dof.mass", "the mass must be positive"));
        }
        let inertia = floats(case, "dynamic_mesh.six_dof.inertia");
        if inertia.len() != 3 && inertia.len() != 6 {
            out.push(d(
                "dynamic_mesh.six_dof.inertia",
                "needs 3 principal moments or 6 components (xx, yy, zz, xy, xz, yz)",
            ));
        } else if inertia.iter().take(3).any(|&i| i <= 0.0) {
            out.push(d(
                "dynamic_mesh.six_dof.inertia",
                "the moments of inertia must be positive",
            ));
        }
        for k in [
            "position",
            "velocity",
            "angular_velocity",
            "orientation_axis",
            "stiffness",
            "damping",
            "rest_position",
            "axis",
            "pivot",
        ] {
            let n = floats(case, &format!("dynamic_mesh.six_dof.{k}")).len();
            if n != 0 && n != 3 {
                out.push(d(&format!("dynamic_mesh.six_dof.{k}"), "needs three components"));
            }
        }
        let rotation = get_s(case, "dynamic_mesh.six_dof.rotation");
        let axis = floats(case, "dynamic_mesh.six_dof.axis");
        if matches!(rotation.as_str(), "about_axis" | "hinge")
            && (axis.len() != 3 || vec3::norm([axis[0], axis[1], axis[2]]) == 0.0)
        {
            out.push(d(
                "dynamic_mesh.six_dof.axis",
                "a non-zero axis is required for this rotation",
            ));
        }
        if rotation == "hinge" && floats(case, "dynamic_mesh.six_dof.pivot").len() != 3 {
            out.push(d("dynamic_mesh.six_dof.pivot", "a hinge needs a pivot point"));
        }
        if rotation == "free" && get_s(case, "dynamic_mesh.six_dof.integrator") == "newmark" {
            out.push(d(
                "dynamic_mesh.six_dof.integrator",
                "newmark is not available for free rotation; use rk4",
            ));
        }
    }
    // F-1070, ADR 1258 (nothing without the key and the table)
    check_region_motion(case, &mut out);
    // F-350, ADR 0266 D3 (nothing without the table)
    check_coupling(case, &mut out);
    // F-440, ADR 0342 D3 (nothing without the key)
    check_force_reports(case, &mut out);
    let conflict = |what: &str| {
        d(
            "dynamic_mesh.enabled",
            format!("not supported together with {what} (ADR 0033 D2)"),
        )
    };
    if compressible {
        // ADR 0191 W5: the compressible checks (turbulence and energy are refused at their own keys by comp::check)
        check_compressible(case, &mut out);
    } else {
        if !matches!(get_s(case, "solver.algorithm").as_str(), "piso" | "pimple") {
            out.push(conflict("solver.algorithm other than piso / pimple"));
        }
        if get_s(case, "solver.time_scheme") != "euler" {
            out.push(conflict("solver.time_scheme other than euler"));
        }
        let tm = get_s(case, "turbulence.model");
        if !tm.is_empty() && tm != "laminar" && !takes_sst(case) {
            out.push(conflict(
                "a turbulence model, except k_omega_sst with deformation = \"rigid\" or \"smoothing\"",
            ));
        }
        if crate::vd::enabled(case) {
            // F-1504, ADR 1663: the variable-density solver carries its own energy equation
            check_gas(case, &mut out);
        } else if get_b(case, "energy.enabled") {
            out.push(conflict("the energy equation"));
        }
        // ADR 0257 D5 N5
        if get_s(case, TIME_STEP) == "mesh_speed" {
            out.push(d(
                TIME_STEP,
                "the mesh-speed step is the explicit step of the compressible solver (solver.algorithm = \"compressible\"); piso / pimple take solver.dt",
            ));
        }
    }
    if get_b(case, "statistics.enabled") {
        out.push(conflict("statistics"));
    }
    for (on, what) in [
        (crate::scalars::enabled(case), "passive scalars / species"),
        (crate::particles::enabled(case), "particles"),
        (crate::sources::enabled(case), "momentum sources"),
        (crate::rheology::enabled(case), "a rheology model"),
        (crate::restart::requested(case), "restart"),
    ] {
        if on {
            out.push(conflict(what));
        }
    }
    if layering {
        check_layering(case, compressible, &mut out);
    }
    if remeshing {
        check_remeshing(case, compressible, &mut out);
    }
    // F-1307, ADR 1396: last, and only for a body whose other keys are in order
    if out.is_empty() && motion == "six_dof" {
        let v = floats(case, "dynamic_mesh.six_dof.velocity");
        match (six_dof_body(case), &v[..]) {
            (Ok(body), &[x, y, z]) => {
                out.extend(start_velocity(&body, [x, y, z]).map(|e| d("dynamic_mesh.six_dof.velocity", e)));
            }
            // F-1278, ADR 1330 E3, E4; the other faults of the body are found when it is built for the run
            (Err(e), _) => out.extend(e.into_iter().filter(|e| e.path == START_RATE)),
            _ => {}
        }
    }
    out
}

/// ADR 1663: what a moving mesh does not take with the variable-density solver (`fluid.density` other than `constant`).
fn check_gas(case: &Case, out: &mut Vec<Diagnostic>) {
    if get_s(case, "dynamic_mesh.deformation") != "smoothing" {
        out.push(d(
            "dynamic_mesh.deformation",
            "the variable-density solver takes deformation = \"smoothing\" only (ADR 1663)",
        ));
    }
    if crate::turb::enabled(case) {
        out.push(d(
            "turbulence.model",
            "a turbulence model is not available with fluid.density other than \"constant\" on a moving mesh (ADR 1646)",
        ));
    }
    if solved_drive(case) {
        out.push(d(
            "dynamic_mesh.motion",
            "the variable-density solver takes a prescribed motion only, no body or motion that the flow drives (ADR 1663)",
        ));
    }
    if vec3::norm(get_v(case, "physics.gravity", vec3::ZERO)) > 0.0 {
        out.push(d(
            "physics.gravity",
            "gravity is not available with fluid.density other than \"constant\" on a moving mesh (ADR 1663)",
        ));
    }
    if force_reports_written(case) {
        out.push(d(
            FORCE_REPORTS,
            "the variable-density solver has no force reports: remove the table (ADR 1663)",
        ));
    }
}

/// ADR 1165 D4 E1 and E5 to E11: `deformation = "remeshing"`.
fn check_remeshing(case: &Case, compressible: bool, out: &mut Vec<Diagnostic>) {
    if !remeshing_written(case) {
        out.push(d(
            REMESHING,
            "remeshing needs the table [dynamic_mesh.remeshing] with h0, the target edge length of its tetrahedral mesh",
        ));
    }
    if !compressible {
        out.push(d(
            "dynamic_mesh.deformation",
            "remeshing is available with solver.algorithm = \"compressible\" (ADR 1165; the PISO/PIMPLE path has no face-flux map through an event, ADR 0215 Q3)",
        ));
    }
    if get_s(case, "mesh.source") == "file" {
        out.push(d(
            "mesh.source",
            "remeshing needs the generated mesh mesh.generator = \"box_3d\"",
        ));
    } else if get_s(case, "mesh.generator") != "box_3d" {
        out.push(d(
            "mesh.generator",
            "remeshing needs mesh.generator = \"box_3d\": the tetrahedral mesh of its box, whose side xmax is the piston (ADR 1165)",
        ));
    }
    let section = get_s(case, SECTION);
    if !section.is_empty() && section != "box" {
        out.push(d(
            SECTION,
            "remeshing builds its own tetrahedral mesh of the box: remove the table [mesh.box_3d]",
        ));
    }
    let moving = strings(case, "dynamic_mesh.moving_patches");
    if !moving.is_empty() && moving != ["xmax"] {
        out.push(d(
            "dynamic_mesh.moving_patches",
            "remeshing moves one piston, the patch xmax: moving_patches = [\"xmax\"]",
        ));
    }
    for k in [
        "displacement_expression_y",
        "displacement_expression_z",
        "rotation_angle_expression",
    ] {
        let key = format!("dynamic_mesh.{k}");
        if !get_s(case, &key).trim().is_empty() {
            out.push(d(
                &key,
                "remeshing moves the piston along x only (displacement_expression_x)",
            ));
        }
    }
    if !strings(case, "dynamic_mesh.fixed_patches").is_empty() {
        out.push(d(
            "dynamic_mesh.fixed_patches",
            "fixed_patches belongs to deformation = \"smoothing\"; under remeshing the piston moves its band and the other sides stay",
        ));
    }
    if crate::mesh_transform::rotation(case).is_some() {
        out.push(d(
            crate::mesh_transform::ANGLE,
            "remeshing keeps the sides of the box on axis-aligned planes; a rotated mesh (mesh.transform) is not available with it",
        ));
    }
}

/// ADR 0191 W5 E1 to E3: a moving mesh with the compressible solver (E4 is checked with `rest_patches` above).
fn check_compressible(case: &Case, out: &mut Vec<Diagnostic>) {
    if get_s(case, "compressible.mode") == "steady" {
        out.push(d(
            "dynamic_mesh.enabled",
            "a moving mesh needs compressible.mode = \"transient\" (ADR 0191)",
        ));
    }
    if get_s(case, "dynamic_mesh.motion") == "six_dof" {
        out.push(d(
            "dynamic_mesh.motion",
            "six-degree-of-freedom motion is not available with the compressible solver (F-244); use motion = \"prescribed\"",
        ));
    }
    if !strings(case, "dynamic_mesh.follow_patches").is_empty() {
        out.push(d(
            "dynamic_mesh.follow_patches",
            "following patches belong to piso / pimple; with the compressible solver a slip wall that moves with the mesh carries the mesh speed itself (ADR 0090 D2)",
        ));
    }
    // E5 of ADR 0191 (a characteristic condition on a patch that can move) is lifted by ADR 0257 D1: `step_ale` evaluates
    // those conditions in the frame of the moving face since F-258 (ADR 0207 M3)
}

/// The refusal of a mesh file under layering (ADR 1361 D5): the sentence of ADR 0191 W3 and what this file lacks.
fn not_layered(why: &str) -> Diagnostic {
    d(
        "mesh.source",
        format!(
            "layering needs the generated mesh mesh.generator = \"box_3d\" (ADR 0191 W3), or a mesh file that provides its layer stack: {why}"
        ),
    )
}

/// ADR 0191 W5 E6 to E12 and ADR 0257 D5 N4: `deformation = "layering"`.
fn check_layering(case: &Case, compressible: bool, out: &mut Vec<Diagnostic>) {
    // F-1094, ADR 1361 D4: a mesh file is taken by the layer stack it records, whose recipe then gives the section
    let built = (get_s(case, "mesh.source") == "file").then(|| crate::layer_record::of_file(case));
    let section = match &built {
        Some(Ok(recipe)) => get_s(recipe, SECTION),
        _ => get_s(case, SECTION),
    };
    if !compressible {
        if !matches!(get_s(case, "solver.algorithm").as_str(), "piso" | "pimple") {
            out.push(d(
                "dynamic_mesh.deformation",
                "layering is available with solver.algorithm = \"compressible\", \"piso\" or \"pimple\"",
            ));
        } else if !matches!(section.as_str(), "rectangles" | "triangles") {
            out.push(d(
                "dynamic_mesh.deformation",
                "layering with piso / pimple needs the extruded layer stack (F-257, ADR 0213): set [mesh.box_3d] section = \"rectangles\" or \"triangles\"",
            ));
        }
        if get_s(case, "dynamic_mesh.motion") == "six_dof" {
            out.push(d(
                "dynamic_mesh.motion",
                "layering moves the piston by displacement_expression_x: use motion = \"prescribed\"",
            ));
        }
    }
    if let Some(b) = &built {
        if let Err(why) = b {
            out.push(not_layered(why));
        }
    } else if get_s(case, "mesh.generator") != "box_3d" {
        out.push(d(
            "mesh.generator",
            "layering needs mesh.generator = \"box_3d\": a uniform stack of nx layers along x whose last plane, the patch xmax, is the piston (ADR 0191 W3)",
        ));
    }
    let moving = strings(case, "dynamic_mesh.moving_patches");
    if !moving.is_empty() && moving != ["xmax"] {
        out.push(d(
            "dynamic_mesh.moving_patches",
            "layering moves one piston, the patch xmax: moving_patches = [\"xmax\"]",
        ));
    }
    for k in [
        "displacement_expression_y",
        "displacement_expression_z",
        "rotation_angle_expression",
    ] {
        let key = format!("dynamic_mesh.{k}");
        if !get_s(case, &key).trim().is_empty() {
            out.push(d(
                &key,
                "layering moves the piston along x only (displacement_expression_x)",
            ));
        }
    }
    if get_i(case, "mesh.nx") < 2 {
        out.push(d("mesh.nx", "layering needs at least 2 layers (mesh.nx >= 2)"));
    }
    if !strings(case, "dynamic_mesh.fixed_patches").is_empty() {
        out.push(d(
            "dynamic_mesh.fixed_patches",
            "fixed_patches belongs to deformation = \"smoothing\"; under layering only the layer next to the piston deforms",
        ));
    }
    if crate::mesh_transform::rotation(case).is_some() {
        out.push(d(
            crate::mesh_transform::ANGLE,
            "layering stacks the layers along x; a rotated mesh (mesh.transform) is not available with it",
        ));
    }
}

/// The motion source of the dynamic mesh (F-1065, ADR 1232): the prescribed expressions or motion, the six-DOF body, or
/// the solved DOF of a named motion (F-1070, ADR 1258).
enum Drive {
    Prescribed(Prescribed),
    Body(Box<BodyMotion>),
    /// With the recorder of the run's motions (F-1298, ADR 1363).
    Solved(Box<dyn SolvedSource + Send + Sync>, Recorder),
}

/// The two layer stacks of the library behind one piston: ADR 0090's box stack and ADR 0213's extruded stack.
enum Stack {
    Box(LayerStack),
    Extruded(ExtrudedStack),
}

impl Stack {
    fn set_piston(&mut self, x: f64) -> Result<(), String> {
        match self {
            Stack::Box(s) => s.set_piston(x),
            Stack::Extruded(s) => s.set_piston(x),
        }
        .map_err(|e| e.to_string())
    }
    fn mesh(&self) -> Result<Mesh, String> {
        match self {
            Stack::Box(s) => s.mesh(),
            Stack::Extruded(s) => s.mesh(),
        }
        .map_err(|e| e.to_string())
    }
    fn adjust(&mut self) -> Option<LayerChange> {
        match self {
            Stack::Box(s) => s.adjust(),
            Stack::Extruded(s) => s.adjust(),
        }
    }
}

/// The layer stack of a `box_3d` generator case with at least 2 layers, as its mesh file records it (F-1094, ADR 1361 D3).
pub(crate) fn layer_stack(case: &Case) -> Result<LayerStackRecord, Vec<Diagnostic>> {
    Ok(match Layers::stack_of(case)? {
        Stack::Box(s) => LayerStackRecord::Planar(s),
        Stack::Extruded(s) => LayerStackRecord::Extruded(s),
    })
}

/// The layer stack of `deformation = "layering"` (ADR 0191 W2, ADR 0257 D2): a planar stack along x with the piston `xmax`.
struct Layers {
    stack: Stack,
    /// Initial piston position (`mesh.lx`); the piston is at `x0 + d_x(t)`.
    x0: f64,
}

impl Layers {
    /// The stack of a `box_3d` case, whose mesh must be the case's mesh bit for bit (ADR 0191 W3).
    fn from_case(case: &Case, mesh: &Mesh) -> Result<Self, Vec<Diagnostic>> {
        let stack = Self::stack_of(case)?;
        let m = stack.mesh().map_err(|e| vec![d("mesh.generator", e)])?;
        Self::same_mesh(&m, mesh)?;
        Ok(Layers {
            stack,
            x0: get_f(case, "mesh.lx"),
        })
    }

    /// The stack that the `recipe` of a built box gives, whose mesh must be the mesh of the case that names the file, bit
    /// for bit, with every patch's kind and partner and every zone (ADR 1361 D4).
    fn from_recipe(recipe: &Case, mesh: &Mesh) -> Result<Self, Vec<Diagnostic>> {
        let stack = Self::stack_of(recipe)?;
        let m = stack.mesh().map_err(|e| vec![not_layered(&e)])?;
        let diff = mesh_differences(mesh, &m);
        if Self::same_mesh(&m, mesh).is_err() || !diff.is_empty() {
            return Err(vec![not_layered(&format!(
                "the case's mesh is not the one that the file's recipe builds, bit for bit ({}); a scaled, transformed, paired or changed mesh has no layer stack",
                diff.first().map_or("another content hash", String::as_str)
            ))]);
        }
        Ok(Layers {
            stack,
            x0: get_f(recipe, "mesh.lx"),
        })
    }

    /// The uniform stack of a `box_3d` case.
    fn stack_of(case: &Case) -> Result<Stack, Vec<Diagnostic>> {
        let n = get_i(case, "mesh.nx");
        if n < 2 {
            return Err(vec![d("mesh.nx", "layering needs at least 2 layers (mesh.nx >= 2)")]);
        }
        Ok(match extruded_stack(case)? {
            Some(st) => Stack::Extruded(st),
            None => Stack::Box(Self::box_stack(case, n as usize, get_f(case, "mesh.lx"))?),
        })
    }

    /// ADR 0090's box stack with ADR 0191's thresholds.
    fn box_stack(case: &Case, n: usize, x0: f64) -> Result<LayerStack, Vec<Diagnostic>> {
        LayerStack::uniform(
            n,
            x0,
            [
                get_i(case, "mesh.ny").max(1) as usize,
                get_i(case, "mesh.nz").max(1) as usize,
            ],
            [get_f(case, "mesh.ly"), get_f(case, "mesh.lz")],
            LAYER_REMOVAL_RATIO,
            LAYER_ADDITION_RATIO,
        )
        .map_err(|e| vec![d("mesh.nx", e.to_string())])
    }

    /// The stack's mesh `m` is the case's mesh, bit for bit (ADR 0191 W3).
    fn same_mesh(m: &Mesh, mesh: &Mesh) -> Result<(), Vec<Diagnostic>> {
        let names = |m: &Mesh| m.patches().iter().map(|p| p.name.clone()).collect::<Vec<_>>();
        let same = m.content_hash() == mesh.content_hash()
            && names(m) == names(mesh)
            && m.points().len() == mesh.points().len()
            && m.points()
                .iter()
                .zip(mesh.points())
                .all(|(a, b)| (0..3).all(|k| a[k].to_bits() == b[k].to_bits()));
        if !same {
            return Err(vec![d(
                "mesh.generator",
                "layering needs the mesh of mesh.generator = \"box_3d\" unchanged (no mesh.transform): the case's mesh is not the layer stack's (ADR 0191 W3)",
            )]);
        }
        Ok(())
    }
}

/// The local remeshing of `deformation = "remeshing"` (ADR 1165 D3): the remesher, its piston plane `xmax`, the initial
/// piston position `lx` and the band `2 h0` of ADR 0215 amendment 2.
struct Remeshing {
    mesher: TetRemesher,
    piston: usize,
    x0: f64,
    band: f64,
}

/// Run-time state of the dynamic mesh.
pub struct DynMesh {
    /// The rigid or smoothed mesh technique of the interface (F-1065, ADR 1232): the initial mesh, the patches, the
    /// smoothing, the wall pressure of F-358 and the wall gradients of the last step.
    tech: MovingMesh,
    drive: Drive,
    /// The walls that another motion than `drive` moves (F-1554, ADR 1662).
    walls: Vec<(Vec<String>, Prescribed)>,
    /// The latest time the mesh was placed at.
    placed: f64,
    /// The distances of sliding points and of a moving rim that the run has last warned of (F-1593, ADR 1678).
    warned: [f64; 2],
    /// The distance is a monitor of the run.
    report_walls: bool,
    /// The meshes still to come, the next one last (F-1509, ADR 1673).
    later: Vec<LaterMesh>,
    /// The case names meshes to change to, also when all of them have taken over.
    changes: bool,
    /// The part of the volume by which their round walls may differ.
    wall_difference: f64,
    /// ADR 1673 amendment 5: what the run knows of its gaps; `None` when no change closes or opens one.
    gaps: Option<Gaps>,
    /// The layer stack of `deformation = "layering"` (ADR 0191; with piso / pimple the extruded stack, ADR 0257 D3).
    layers: Option<Layers>,
    /// ADR 0257 D4: the moving compressible step takes the mesh-speed step `max_dt_ale()`.
    mesh_speed_step: bool,
    /// F-305, ADR 1165 D3: the remesher of `deformation = "remeshing"`.
    remeshing: Option<Remeshing>,
    /// F-350, ADR 0266 D2: the strong coupling of the body (`scheme = "strong"`).
    strong: Option<StrongDrive>,
    /// The record of every strongly coupled step.
    records: Vec<CouplingRecord>,
    /// The located message of a step that reached the cap with `at_cap = "stop"`, until the run takes it.
    stop: Option<String>,
    /// The warning of the first step that reached the cap with `at_cap = "continue"`, until the run takes it.
    cap_warning: Option<serde_json::Value>,
    /// F-440, ADR 0342 D2: the force reports take the corrected wall pressure with `wall_dpdn`.
    report_wall_gradient: bool,
    /// The run records its worst cell: a case with `[dynamic_mesh.wall_motions]` or `[dynamic_mesh.meshes]`.
    report_cells: bool,
    /// A displacement that was not solved to its aim has been said (F-1688, ADR 1772).
    unsettled_said: bool,
    /// The pyramids of the initial mesh, once [`DynMesh::look`] has needed them (F-1686, ADR 1770).
    first: Option<Vec<[f64; 2]>>,
    /// The worst cell of the last mesh, whatever moves it (ADR 1770 D4).
    squeezed: Option<WorstCell>,
    /// The squeeze has been said.
    said: bool,
}

/// The time `left` in the fewest equal steps that are not longer than `dt`: the step and their number. `dt` itself where it goes
/// into `left` a whole number of times, up to 1e-6 of a step; the last step takes what is left. A short step beside a long one
/// would put a false force on a wall that is accelerated (ADR 1673 amendment 11).
fn even_step(left: f64, dt: f64) -> (f64, usize) {
    let n = (left / dt - 1e-6).ceil().max(1.0);
    let whole = n > 1.0 && (left / dt - n).abs() <= 1e-6;
    (if whole { dt } else { left / n }, n as usize)
}

/// A mesh of [`MESHES`] that waits for its time.
struct LaterMesh {
    name: String,
    time: f64,
    geom: Arc<FvGeometry>,
    /// The gap that it leaves out or opens.
    gap: Option<GapSpec>,
}

impl LaterMesh {
    /// The key that a refusal of its gap belongs to.
    fn key(&self, fault: Fault) -> String {
        let walls = if self.gap.as_ref().is_some_and(|g| g.opens) {
            "opens"
        } else {
            "closes"
        };
        let key = match fault {
            Fault::Walls => walls,
            Fault::Volume => "gap_volume",
            Fault::Spaces => "separates",
            Fault::Mesh => "file",
        };
        format!("{MESHES}.{}.{key}", self.name)
    }
}

/// What a change of mesh did, for the monitors of the run.
pub(crate) struct MeshChanged {
    /// The time of the change.
    pub time: f64,
    /// `V_old/V_new - 1`.
    pub volume_step: f64,
    /// Relative step of the mean absolute pressure.
    pub pressure_step: f64,
}

/// The two solvers that change their mesh (F-1509, ADR 1673).
pub(crate) trait ChangesMesh {
    /// Its time.
    fn now(&self) -> f64;
    /// Its present mesh.
    fn mesh(&self) -> Arc<FvGeometry>;
    /// The change.
    fn change(&mut self, change: &MeshChange) -> rcfd_core::Result<Changed>;
}

impl ChangesMesh for PimpleSolver {
    fn now(&self) -> f64 {
        self.time
    }
    fn mesh(&self) -> Arc<FvGeometry> {
        self.geom.clone()
    }
    fn change(&mut self, change: &MeshChange) -> rcfd_core::Result<Changed> {
        self.change_mesh(change)
    }
}

impl ChangesMesh for VarDensitySolver {
    fn now(&self) -> f64 {
        self.time
    }
    fn mesh(&self) -> Arc<FvGeometry> {
        self.geom.clone()
    }
    fn change(&mut self, change: &MeshChange) -> rcfd_core::Result<Changed> {
        self.change_mesh(change)
    }
}

/// The meshes of [`MESHES`], read as `mesh.file` is and checked against the first one, the next one last.
fn read_meshes(case: &Case, first: &Mesh) -> Result<Vec<LaterMesh>, Vec<Diagnostic>> {
    let mut out = Vec::new();
    let mut bare = bare_at_start(case);
    for (name, time) in later_meshes(case) {
        let gap = gap_of(case, &name);
        if let Some(g) = &gap {
            if let Some(w) = g.walls.iter().find(|w| first.patch(w).is_none()) {
                let key = if g.opens { "opens" } else { "closes" };
                return Err(vec![d(
                    &format!("{MESHES}.{name}.{key}"),
                    format!("unknown patch '{w}'"),
                )]);
            }
            bare.retain(|w| !g.walls.contains(w));
            if !g.opens {
                bare.extend(g.walls.iter().cloned());
            }
        }
        let key = format!("{MESHES}.{name}.file");
        let at = |e: String| vec![d(&key, e)];
        if let Some(root) = &case.sandbox {
            if let Some(e) = crate::case::outside_sandbox(root, &case.base_dir, &get_s(case, &key)) {
                return Err(at(e));
            }
        }
        let mut of = case.clone();
        for (k, v) in [("mesh.source", "file".to_string()), ("mesh.file", get_s(case, &key))] {
            of.set(k, Value::from(v)).map_err(|e| at(e.to_string()))?;
        }
        let mesh = crate::sim::build_mesh(&of).map_err(|e| {
            let all: Vec<String> = e.into_iter().map(|e| e.message).collect();
            at(all.join("; "))
        })?;
        let mesh = with_bare_walls(mesh, first, &bare).map_err(at)?;
        let quality = check_case_mesh(case, &mesh);
        if !quality.is_ok() {
            return Err(at(format!("the mesh check fails: {}", quality.errors.join("; "))));
        }
        let of = |m: &Mesh| {
            let p = m.patches().iter().map(|p| format!("{} ({:?})", p.name, p.kind));
            p.collect::<Vec<_>>().join(", ")
        };
        if of(&mesh) != of(first) {
            return Err(at(format!(
                "a mesh that takes over needs the patches of the first one in the same order: {} against {}",
                of(&mesh),
                of(first)
            )));
        }
        let geom = FvGeometry::new(Arc::new(mesh)).map_err(|e| at(e.to_string()))?;
        let geom = crate::upwind_gradient_opt::geometry(case, Arc::new(geom.with_spaces()));
        out.push(LaterMesh { name, time, geom, gap });
    }
    out.reverse();
    Ok(out)
}

/// `mesh` with those of the walls `bare` that it lacks, without faces, in the places they have in `first`. Another patch
/// without faces is refused where the first mesh has some.
fn with_bare_walls(mesh: Mesh, first: &Mesh, bare: &[String]) -> Result<Mesh, String> {
    let mut lacks = false;
    for p in first.patches() {
        let may = bare.contains(&p.name);
        match mesh.patch(&p.name) {
            None => lacks |= may,
            Some(q) if q.size == 0 && p.size > 0 && !may => {
                return Err(format!(
                    "the patch '{}' has no faces: only a wall named in closes may lose them, until its gap opens",
                    p.name
                ))
            }
            _ => {}
        }
    }
    if !lacks {
        return Ok(mesh);
    }
    let mut topo = mesh.topology().clone();
    for (i, p) in first.patches().iter().enumerate() {
        if bare.contains(&p.name) && mesh.patch(&p.name).is_none() {
            let i = i.min(topo.patches.len());
            let mut p = p.clone();
            p.start = topo.patches.get(i).map_or(topo.owner.len(), |q| q.start);
            p.size = 0;
            topo.patches.insert(i, p);
        }
    }
    Mesh::from_topology(topo).map_err(|e| e.to_string())
}

/// The share of its first size below which the worst cell of a stretched mesh is said (F-1686, ADR 1770 D3).
pub const SQUEEZE_LEVEL: f64 = 0.2;

/// The strong coupling of a six-DOF body (ADR 0266 D2) or of a solved motion (ADR 1258).
struct StrongDrive {
    /// The table of its keys ([`COUPLING`] or [`REGION_COUPLING`]).
    path: &'static str,
    coupling: BodyCoupling,
    settings: StrongCoupling,
    stop_at_cap: bool,
}

/// One strongly coupled step of the case driver (ADR 0266 D2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CouplingRecord {
    /// Flow solves of the step.
    pub iterations: usize,
    /// Whether the convergence test was met.
    pub converged: bool,
    /// The test quantity of the last iteration.
    pub residual: f64,
}

impl DynMesh {
    /// Build from the case when the section is enabled; located diagnostics otherwise.
    pub fn from_case(case: &Case, geom: &FvGeometry) -> Result<Option<DynMesh>, Vec<Diagnostic>> {
        // F-1044, ADR 1294 D3: beside [mesh.sliding] the walls deform in the sliding step
        if !enabled(case) || crate::sim::has_mesh_sliding(case) {
            return Ok(None);
        }
        let mesh = &geom.mesh;
        let known: Vec<String> = mesh.patches().iter().map(|p| p.name.clone()).collect();
        let mut errs = Vec::new();
        let mut list = |key: &str| {
            let v = strings(case, &format!("dynamic_mesh.{key}"));
            for n in &v {
                if !known.contains(n) {
                    errs.push(d(
                        &format!("dynamic_mesh.{key}"),
                        format!("unknown patch '{n}' (patches: {})", known.join(", ")),
                    ));
                }
            }
            v
        };
        let mut moving = list("moving_patches");
        // F-1554, ADR 1662: the walls with motions of their own
        let own: Vec<(String, Vec<String>)> = wall_motions(case)
            .into_iter()
            .map(|n| (n.clone(), list(&format!("wall_motions.{n}.patches"))))
            .collect();
        moving.extend(own.iter().flat_map(|(_, p)| p).cloned());
        let mut follow = list("follow_patches");
        let fixed = list("fixed_patches");
        let force_patches = list("six_dof.force_patches");
        let rest = list("rest_patches");
        let region = region_motion(case);
        // F-1070, ADR 1258: the loading walls of a named motion
        let force_patches = match &region {
            Some(n) => {
                let key = format!("{}.{n}.force_patches", crate::motions::MOTIONS);
                let v = strings(case, &key);
                for f in v.iter().filter(|f| !known.contains(f)) {
                    errs.push(d(&key, format!("unknown patch '{f}' (patches: {})", known.join(", "))));
                }
                v
            }
            None => force_patches,
        };
        // F-259, ADR 0191 W5: the compressible solver has no body, no following and no resting walls (also static checks)
        let compressible = crate::comp::enabled(case);
        let layering = get_s(case, "dynamic_mesh.deformation") == "layering";
        // F-1094, ADR 1361 D4: the recipe behind the layer stack of a mesh file
        let mut recipe = None;
        if layering && get_s(case, "mesh.source") == "file" {
            match crate::layer_record::of_file(case) {
                Ok(r) => recipe = Some(r),
                Err(why) => errs.push(not_layered(&why)),
            }
        }
        if compressible {
            if get_s(case, "dynamic_mesh.motion") == "six_dof" {
                errs.push(d(
                    "dynamic_mesh.motion",
                    "six-degree-of-freedom motion is not available with the compressible solver (F-244)",
                ));
            }
            if !follow.is_empty() {
                errs.push(d(
                    "dynamic_mesh.follow_patches",
                    "following patches belong to piso / pimple",
                ));
            }
            if !rest.is_empty() {
                errs.push(d("dynamic_mesh.rest_patches", "walls at rest belong to piso / pimple"));
            }
        } else if layering
            && !matches!(
                get_s(recipe.as_ref().unwrap_or(case), SECTION).as_str(),
                "rectangles" | "triangles"
            )
        {
            errs.push(d(
                "dynamic_mesh.deformation",
                "layering with piso / pimple needs [mesh.box_3d] section = \"rectangles\" or \"triangles\" (F-257, ADR 0213)",
            ));
        } else if layering && get_s(case, "dynamic_mesh.motion") == "six_dof" {
            errs.push(d(
                "dynamic_mesh.motion",
                "layering moves the piston by displacement_expression_x: use motion = \"prescribed\"",
            ));
        }
        if follow.is_empty() && !compressible {
            follow = moving.clone();
        }
        for n in &follow {
            let b = format!("boundaries.{n}");
            if known.contains(n) && get_s(case, &format!("{b}.velocity")) != "fixed" {
                errs.push(d(
                    &format!("{b}.velocity"),
                    "a patch that follows the mesh takes its velocity from the mesh motion; leave its velocity condition at \"fixed\" (its velocity_value only sets the flux of the initial state)",
                ));
            }
        }
        // ADR 0183 P-B: walls at rest on the moving mesh
        for n in &rest {
            if moving.contains(n) || follow.contains(n) {
                errs.push(d(
                    "dynamic_mesh.rest_patches",
                    format!("patch '{n}' is also a moving or following patch; a wall at rest does not follow the mesh"),
                ));
            }
            if !known.contains(n) {
                continue;
            }
            let b = format!("boundaries.{n}");
            if get_s(case, &format!("{b}.velocity")) != "fixed" {
                errs.push(d(
                    &format!("{b}.velocity"),
                    "a wall at rest takes its velocity from the mesh flux; leave its velocity condition at \"fixed\" with velocity_value 0",
                ));
            }
            if vec3::norm(get_v(case, &format!("{b}.velocity_value"), vec3::ZERO)) != 0.0 {
                errs.push(d(
                    &format!("{b}.velocity_value"),
                    "a wall at rest has velocity 0 (its face velocity on the moving mesh is the normal part that carries the swept volume)",
                ));
            }
            for k in ["x", "y", "z"] {
                let key = format!("{b}.velocity_expression_{k}");
                if case.tree.get(&key).is_ok() && !get_s(case, &key).trim().is_empty() {
                    errs.push(d(&key, "a wall at rest has no velocity expression"));
                }
            }
        }
        if !errs.is_empty() {
            return Err(errs);
        }
        // a run that starts with a gap shut has strips between two motions, which the rehearsal looks at (ADR 1673)
        if bare_at_start(case).is_empty() {
            check_shared_points(mesh, &own)?;
        }
        let rigid = get_s(case, "dynamic_mesh.deformation") == "rigid";
        let classes = mesh
            .patches()
            .iter()
            .map(|p| {
                if moving.contains(&p.name) {
                    PatchClass::Prescribed
                } else if fixed.contains(&p.name) {
                    PatchClass::Fixed
                } else {
                    PatchClass::Slip
                }
            })
            .collect();
        let exponent = get_f(case, "dynamic_mesh.smoothing.exponent");
        // ADR 0203 W2: the stiffness of the initial mesh, as the displacement is solved from it every step
        let method = match get_s(case, "dynamic_mesh.smoothing.method").as_str() {
            "inverse_distance" => SmoothingMethod::InverseDistance(exponent),
            "inverse_volume" => SmoothingMethod::InverseVolume(exponent),
            _ => SmoothingMethod::Laplacian,
        };
        let tol = get_f(case, "dynamic_mesh.smoothing.tolerance");
        let integrator = if get_s(case, "dynamic_mesh.six_dof.integrator") == "newmark" {
            Integrator::Newmark
        } else {
            Integrator::Rk4
        };
        let (drive, force_patches) = if get_s(case, "dynamic_mesh.motion") == "six_dof" {
            let body = six_dof_body(case)?;
            let fp = if force_patches.is_empty() {
                moving.clone()
            } else {
                force_patches
            };
            (Drive::Body(Box::new(BodyMotion::new(body, integrator))), fp)
        } else if let Some(name) = &region {
            // F-1070, ADR 1258
            let drive = match crate::motions::region_drive(case, name)? {
                crate::motions::RegionDrive::Prescribed(p) => Drive::Prescribed(p),
                crate::motions::RegionDrive::Solved(s, history) => Drive::Solved(s, history),
            };
            let fp = if force_patches.is_empty() {
                moving.clone()
            } else {
                force_patches
            };
            (drive, fp)
        } else {
            // F-1554, ADR 1662: the first entry of the table is the motion, the others go into `walls`
            let at = own.first().map(|(n, _)| format!("{WALL_MOTIONS}.{n}"));
            let motion = prescribed(case, at.as_deref().unwrap_or("dynamic_mesh"))?;
            (Drive::Prescribed(motion), Vec::new())
        };
        let mut walls = Vec::new();
        for (n, patches) in own.iter().skip(1) {
            walls.push((patches.clone(), prescribed(case, &format!("{WALL_MOTIONS}.{n}"))?));
        }
        // the moving patches must exist as point sets
        for n in &moving {
            if patch_points(mesh, n).is_none() {
                return Err(vec![d(
                    "dynamic_mesh.moving_patches",
                    format!("patch '{n}' has no points"),
                )]);
            }
        }
        // ADR 0191 W2, W3: the layer stack, whose mesh is the case's
        let layers = if layering {
            if moving != ["xmax"] {
                return Err(vec![d(
                    "dynamic_mesh.moving_patches",
                    "layering moves one piston, the patch xmax: moving_patches = [\"xmax\"]",
                )]);
            }
            Some(match &recipe {
                Some(r) => Layers::from_recipe(r, mesh)?,
                None => Layers::from_case(case, mesh)?,
            })
        } else {
            None
        };
        // ADR 1165 D3: the remesher, whose mesh is the case's (as the layer stack's, ADR 0191 W3)
        let remeshing = if get_s(case, "dynamic_mesh.deformation") == "remeshing" {
            if moving != ["xmax"] {
                return Err(vec![d(
                    "dynamic_mesh.moving_patches",
                    "remeshing moves one piston, the patch xmax: moving_patches = [\"xmax\"]",
                )]);
            }
            let Some(mesher) = remesher(case)? else {
                return Err(vec![d(REMESHING, "remeshing needs the table [dynamic_mesh.remeshing]")]);
            };
            let m = mesher.mesh().map_err(|e| vec![d(REMESHING, e.to_string())])?;
            Layers::same_mesh(&m, mesh)?;
            Some(Remeshing {
                piston: mesher.plane_index("xmax").unwrap_or(1),
                x0: get_f(case, "mesh.lx"),
                band: 2.0 * get_f(case, &format!("{REMESHING}.h0")),
                mesher,
            })
        } else {
            None
        };
        // F-350, ADR 0266 D2: the strong coupling of the body (the static checks N1 to N7 first; none without the table)
        let mut errs = Vec::new();
        check_coupling(case, &mut errs);
        check_meshes(case, &mut errs);
        if !errs.is_empty() {
            return Err(errs);
        }
        let path = coupling_path(case);
        let inertia = match &drive {
            Drive::Body(b) => Some(b.body.spec.mass),
            Drive::Solved(s, _) => Some(s.state().inertia),
            Drive::Prescribed(_) => None,
        };
        let strong = match inertia {
            Some(inertia) if is_strong(case) => {
                let key = |k: &str| format!("{path}.{k}");
                let w = relaxation_from_added_mass(inertia, get_f(case, &key("added_mass")));
                let settings = StrongCoupling {
                    relaxation: if get_s(case, &key("relaxation")) == "fixed" {
                        Relaxation::Fixed(w)
                    } else {
                        Relaxation::Aitken { initial: w, max: 2.0 }
                    },
                    tolerance: get_f(case, &key("tolerance")),
                    force_scale: get_f(case, &key("force_scale")),
                    moment_scale: get_f(case, &key("moment_scale")),
                    max_iterations: get_i(case, &key("max_iterations")).max(0) as usize,
                };
                settings.validate().map_err(|e| vec![d(path, e)])?;
                Some(StrongDrive {
                    path,
                    coupling: BodyCoupling {
                        rho: get_f(case, "physics.rho"),
                        nu: get_f(case, "physics.nu"),
                        force_patches: force_patches.clone(),
                        follow_patches: follow.clone(),
                        integrator,
                    },
                    settings,
                    stop_at_cap: get_s(case, &key("at_cap")) != "continue",
                })
            }
            _ => None,
        };
        let mut tech = MovingMesh::new(
            (*geom.mesh).clone(),
            FvGeometry::new(geom.mesh.clone()).map_err(|e| vec![d("dynamic_mesh", e.to_string())])?,
            rigid,
            moving,
            follow,
            rest,
            classes,
            method,
            SolveControl {
                tol_abs: 1e-16,
                tol_rel: tol.max(1e-14),
                max_iter: 5000,
            },
            force_patches,
            get_f(case, "physics.rho"),
            get_f(case, "physics.nu"),
            wall_pressure(case),
        );
        // F-1600, ADR 1685: off without the key
        tech.set_one_solve_per_motion(solves_once(case));
        let mut dm = DynMesh {
            report_wall_gradient: report_wall_gradient(case),
            strong,
            records: Vec::new(),
            stop: None,
            cap_warning: None,
            tech,
            drive,
            walls,
            placed: f64::NEG_INFINITY,
            warned: [0.0; 2],
            report_walls: false,
            later: read_meshes(case, mesh)?,
            changes: false,
            wall_difference: get_f(case, WALL_DIFFERENCE),
            gaps: Gaps::new(case, mesh),
            layers,
            remeshing,
            mesh_speed_step: compressible && get_s(case, TIME_STEP) == "mesh_speed",
            report_cells: !own.is_empty(),
            unsettled_said: false,
            first: None,
            squeezed: None,
            said: false,
        };
        dm.changes = !dm.later.is_empty();
        dm.report_cells |= dm.changes;
        let smooths = get_s(case, "dynamic_mesh.deformation") == "smoothing";
        // F-1688, ADR 1772: the explicit step of the gas shrinks with the smallest cell, so a run towards a flat one has no end
        if dm.report_cells || (compressible && smooths) {
            dm.tech.watch_cells();
        }
        if smooths {
            // F-1593, ADR 1678: measured in every case, held with the table
            let named = slide_walls(case);
            check_slide_walls(mesh, &dm.tech.classes, &named)?;
            dm.tech
                .watch_walls(named)
                .map_err(|(n, e)| vec![d(&format!("{SLIDE}.walls.{n}"), e)])?;
            dm.tech.hold = slides(case) && get_s(case, &format!("{SLIDE}.on")) == "shape";
            dm.report_walls = slides(case);
        }
        dm.rehearse()?;
        Ok(Some(dm))
    }

    /// F-1509, ADR 1673, amendment 3: every change of mesh is tried before the run, on the mesh that the motion will leave.
    fn rehearse(&mut self) -> Result<(), Vec<Diagnostic>> {
        if self.later.is_empty() {
            return Ok(());
        }
        let first = self.tech.geom0.clone();
        let mut from = 0.0;
        for i in (0..self.later.len()).rev() {
            self.rehearse_shut(i, from)?;
            let LaterMesh { name, time, geom, .. } = &self.later[i];
            let (time, new) = (*time, geom.clone());
            from = time;
            let key = format!("{MESHES}.{name}.file");
            let at = |e: String| vec![d(&key, format!("at {time} s: {e}"))];
            self.place_walls(time);
            let points = self.tech.watched_points(&self.map_at(time)).map_err(at)?;
            let left = moved_mesh(&self.tech.mesh0, points).map_err(|e| at(e.to_string()))?;
            let left = Arc::new(FvGeometry::new(Arc::new(left)).map_err(|e| at(e.to_string()))?);
            let gap = self.later[i].gap.as_ref();
            MeshChange::with_gap(left, new.clone(), self.wall_difference, gap)
                .map_err(|(fault, e)| vec![d(&self.later[i].key(fault), format!("at {time} s: {e}"))])?;
            self.start_from((*new).clone(), Some(time)).map_err(at)?;
        }
        self.rehearse_last(from)?;
        self.start_from(first, None).map_err(|e| vec![d(SLIDE, e)])?;
        Ok(())
    }

    /// Goes on from the mesh `geom`, whose walls stand where the motion has them at the time `t`; `None`: at the start.
    fn start_from(&mut self, geom: FvGeometry, t: Option<f64>) -> Result<(), String> {
        let misfit = |(n, e): (String, String)| format!("[{SLIDE}.walls.{n}]: {e}");
        self.tech.start_from(geom).map_err(misfit)?;
        // F-1593, ADR 1678 amendment 2: the distances are those from the new mesh
        self.warned = [0.0; 2];
        // F-1686, ADR 1770 amendment 3: and so are the shares of the cells
        self.first = None;
        self.squeezed = None;
        if let Drive::Prescribed(p) = &mut self.drive {
            p.start_at(t);
        }
        for (_, p) in &mut self.walls {
            p.start_at(t);
        }
        Ok(())
    }

    /// The step to take at the time `t` instead of `dt` (F-1509, ADR 1673 amendment 11): equal steps up to the next change of
    /// mesh, whose last one ends on it, and after the last change up to the end of the run.
    pub(crate) fn step_to_change(&self, t: f64, dt: f64, end: f64) -> f64 {
        match self.later.last() {
            Some(m) => even_step(m.time - t, dt).0,
            // the last step to the end is cut by the run itself
            None if self.changes && end - t > dt => even_step(end - t, dt).0,
            None => dt,
        }
    }

    /// Changes the mesh of the solver when its time has come (F-1509, ADR 1673); `None` when it has not.
    pub(crate) fn change_mesh(&mut self, s: &mut impl ChangesMesh) -> Result<Option<MeshChanged>, String> {
        let now = s.now();
        // the step before ended on the time, up to the rounding of the sum
        let due = |m: &LaterMesh| m.time - now <= 1e-12 * m.time;
        if !self.later.last().is_some_and(due) {
            return Ok(None);
        }
        let Some(LaterMesh { name, time, geom, gap }) = self.later.pop() else {
            return Ok(None);
        };
        let done = MeshChange::with_gap(s.mesh(), geom.clone(), self.wall_difference, gap.as_ref())
            .map_err(|(_, e)| e)
            .and_then(|c| s.change(&c))
            .map_err(|e| format!("change to the mesh '{name}': {e}"))?;
        self.start_from((*geom).clone(), Some(time))
            .map_err(|e| format!("change to the mesh '{name}': {e}"))?;
        if let Some(gaps) = &mut self.gaps {
            gaps.look(&geom.mesh, now);
        }
        Ok(Some(MeshChanged {
            time: now,
            volume_step: done.volume_step,
            pressure_step: done.pressure_step,
        }))
    }

    /// True when the run changes to other meshes on the way (F-1509, ADR 1673).
    pub(crate) fn changes_mesh(&self) -> bool {
        !self.later.is_empty()
    }

    /// F-1554, ADR 1662: the walls with motions of their own get their maps at the time `t`.
    fn place_walls(&mut self, t: f64) {
        self.tech.own = self.walls.iter().map(|(p, m)| (p.clone(), m.map_at(t))).collect();
    }

    /// The worst cell of the mesh of the last step (F-1554, ADR 1662); `None` without `[dynamic_mesh.wall_motions]` and
    /// `[dynamic_mesh.meshes]`.
    pub fn worst_cell(&self) -> Option<&WorstCell> {
        self.tech.worst.as_ref().filter(|_| self.report_cells)
    }

    /// The wall point that is farthest off its wall in the mesh of the last step (F-1593, ADR 1678).
    pub fn wall_distance(&self) -> Option<&WallDistance> {
        self.tech.wall_distance.as_ref()
    }

    /// The rim point of a moving patch that is farthest off the wall beside it (ADR 1678, amendment 1).
    pub fn rim_distance(&self) -> Option<&WallDistance> {
        self.tech.rim_distance.as_ref()
    }

    /// The value of the monitor `wall_distance`: with `[dynamic_mesh.slide]` only.
    pub(crate) fn wall_monitor(&self) -> Option<f64> {
        let both = [self.wall_distance(), self.rim_distance()];
        let far = both.into_iter().flatten().map(|w| w.distance).reduce(f64::max);
        far.filter(|_| self.report_walls)
    }

    /// The warnings of the last mesh: a displacement that was not solved to its aim, once; and points that have left their wall,
    /// those that slide and those of a moving rim: above the limit, and again each time the distance has doubled.
    pub(crate) fn take_wall_warnings(&mut self) -> Vec<Value> {
        let mut out: Vec<Value> = self.gaps.as_mut().and_then(Gaps::take_note).into_iter().collect();
        let left = self.tech.unsettled();
        if left != 0.0 && !self.unsettled_said {
            // F-1688, ADR 1772
            self.unsettled_said = true;
            out.push(serde_json::json!({
                "message": format!(
                    "dynamic_mesh: t = {:.6e}: the solve of the mesh displacement ended after {} iterations before the cells stand \
                     still: the next one would still move a cell by {left:.1e} of the wall's displacement, so cells can be squeezed \
                     more than they need to be. Raise dynamic_mesh.smoothing.tolerance, or lower dynamic_mesh.smoothing.exponent \
                     (said once)",
                    self.placed, self.tech.control.max_iter
                ),
                "kind": "displacement_unsettled", "time": self.placed, "left": left,
            }));
        }
        for (w, warned) in [&self.tech.wall_distance, &self.tech.rim_distance]
            .into_iter()
            .zip(&mut self.warned)
        {
            let Some(w) = w
                .as_ref()
                .filter(|w| w.distance > w.limit && w.distance >= 2.0 * *warned)
            else {
                continue;
            };
            *warned = w.distance;
            let [x, y, z] = w.position;
            let far = format!(
                "({x:.4e}, {y:.4e}, {z:.4e}) is {:.3e} m off (the limit is {:.3e} m)",
                w.distance, w.limit
            );
            let what = match &w.moved_by {
                Some(m) => format!(
                    "the motion of '{m}' takes its rim off the wall '{}' ({}): a point at {far}, so the wall no longer has its \
                     shape there; [{SLIDE}] does not change that. Give '{m}' a motion that keeps its rim on the wall, or leave \
                     a gap between them",
                    w.patch, w.shape
                ),
                None => {
                    let cure = if self.tech.hold {
                        "its points meet another wall there without an edge".to_string()
                    } else {
                        format!("write [{SLIDE}] on = \"shape\" to keep the points on it")
                    };
                    format!(
                        "the points of the wall '{}' ({}) have left it: one at {far}, so the volume of the mesh is wrong; {cure}",
                        w.patch, w.shape
                    )
                }
            };
            let mut body = serde_json::json!({
                "message": format!("dynamic_mesh: t = {:.6e}: {what}", self.placed),
                "kind": "wall_off_shape", "time": self.placed, "patch": w.patch, "shape": w.shape, "position": w.position,
                "distance": w.distance, "limit": w.limit,
            });
            if let Some(m) = &w.moved_by {
                body["moved_by"] = m.as_str().into();
            }
            out.push(body);
        }
        out
    }

    /// Measures the worst cell of the mesh `mesh` that a step has reached, and gives the one warning of the run at the first
    /// one below [`SQUEEZE_LEVEL`] (F-1686, ADR 1770). Only a mesh that smoothing stretches has one.
    pub(crate) fn look(&mut self, mesh: &Mesh, time: f64) -> Option<serde_json::Value> {
        let own_cells = self.layers.is_some() || self.remeshing.is_some();
        if self.tech.rigid || own_cells || mesh.n_points() != self.tech.mesh0.n_points() {
            return None;
        }
        let watched = self.tech.worst.clone();
        let worst = watched.unwrap_or_else(|| {
            let m = &self.tech.mesh0;
            let first = self.first.get_or_insert_with(|| face_pyramids(m, m.points()));
            self.tech.squeeze(first, mesh.points())
        });
        let warning = (worst.ratio < SQUEEZE_LEVEL && !self.said).then(|| {
            serde_json::json!({
                "message": format!(
                    "the moving mesh is squeezed: at t = {time:.6e} {}. A run can break down on such cells, and where \
                     they are guarded it ends at {WORST_CELL_LIMIT}; {} (notice level {SQUEEZE_LEVEL}; said once)",
                    squeeze_text(&worst), self.way_out()
                ),
                "kind": "squeezed_cell", "time": time, "cell": worst.cell, "ratio": worst.ratio,
                "position": worst.position, "wall": worst.wall,
            })
        });
        self.said |= warning.is_some();
        self.squeezed = Some(worst);
        warning
    }

    /// Whether the error `why` of this mesh says that a cell was pressed flat: the guard refused the mesh, or a cell of it has no
    /// volume left (F-1739, ADR 1795 D1).
    pub(crate) fn pressed_flat(&self, why: &str) -> bool {
        let own_cells = self.layers.is_some() || self.remeshing.is_some();
        why.starts_with(FAILURE) && !own_cells && (self.tech.refused || why.contains(NO_VOLUME))
    }

    /// What the message `failure` of a run that ended early lacks about its squeezed mesh (F-1686, ADR 1770 D2).
    /// `flat`: a cell of the mesh to come has no volume left, so the worst cell is named whatever it has left (ADR 1795 D4).
    pub(crate) fn squeeze_note(&self, flat: bool) -> Option<String> {
        if self.tech.refused {
            // the guard has named the cell and says to move less far or to leave more room
            return (self.tech.method == SmoothingMethod::Laplacian).then(|| self.way_out());
        }
        let w = self.squeezed.as_ref().filter(|w| flat || w.ratio < SQUEEZE_LEVEL)?;
        Some(format!(
            "the moving mesh is squeezed, and a run can break down on such cells: {}; {}",
            squeeze_text(w),
            self.way_out()
        ))
    }

    fn way_out(&self) -> String {
        match self.tech.method {
            SmoothingMethod::Laplacian => {
                "try dynamic_mesh.smoothing.method = \"inverse_volume\" with dynamic_mesh.smoothing.exponent = 1.0, or \
                 \"inverse_distance\" with the same; which one is better depends on the mesh"
                    .into()
            }
            _ => "let the walls move less far, or start from a mesh with more room between them".into(),
        }
    }

    /// The rigid map at `t_new` (F-1065, ADR 1232): the prescribed source's map, or the body's.
    fn map_at(&self, t_new: f64) -> RigidMap {
        match &self.drive {
            Drive::Prescribed(p) => p.map_at(t_new),
            Drive::Body(b) => RigidMap::Body(b.body.placement()),
            Drive::Solved(..) => {
                unreachable!("a solved motion has no map of the time alone (compressible runs refuse it)")
            }
        }
    }

    /// The point positions at `t_new` of a rigid or smoothed motion (ADR 0033 D4, D5): the technique's points of the map.
    fn new_points(&mut self, t_new: f64) -> Result<Vec<Vec3>, String> {
        self.place_walls(t_new);
        let map = self.map_at(t_new);
        let before = (
            self.tech.worst.clone(),
            self.tech.wall_distance.clone(),
            self.tech.rim_distance.clone(),
        );
        let points = self.tech.watched_points(&map)?;
        // a look at a time within the step (ADR 1469 DR2) is not the mesh of the step
        if t_new < self.placed {
            (self.tech.worst, self.tech.wall_distance, self.tech.rim_distance) = before;
        }
        self.placed = self.placed.max(t_new);
        Ok(points)
    }

    /// The prescribed x displacement at `t` (the piston of a layer stack sits at `lx` plus it).
    fn piston_displacement(&self, t: f64) -> f64 {
        match &self.drive {
            Drive::Prescribed(p) => p.translation_at(t)[0],
            Drive::Body(..) | Drive::Solved(..) => 0.0,
        }
    }

    /// How far a prescribed motion has carried the points it moves from where they stand at time 0, at the time `t`, and that distance
    /// over the size of the mesh (F-1473, ADR 1606 D2). `None` for a body and a solved motion, whose state is not a function of time.
    pub(crate) fn carried_at(&self, t: f64) -> Option<(f64, f64)> {
        let Drive::Prescribed(p) = &self.drive else {
            return None;
        };
        let points = self.tech.mesh0.points();
        let far = if self.layers.is_some() {
            (self.piston_displacement(t) - self.piston_displacement(0.0)).abs()
        } else {
            let way = |p: &Prescribed, x: &Vec3| {
                let (from, to) = (p.map_at(0.0), p.map_at(t));
                vec3::norm(vec3::sub(to.map_point(*x), from.map_point(*x)))
            };
            if self.tech.rigid {
                points.iter().map(|x| way(p, x)).fold(0.0, f64::max)
            } else {
                let of = |n: &String| self.walls.iter().find(|(l, _)| l.contains(n)).map_or(p, |(_, m)| m);
                let moved = self.tech.moving.iter().map(|n| {
                    let ids = patch_points(&self.tech.mesh0, n).unwrap_or_default();
                    ids.iter().map(|&q| way(of(n), &points[q])).fold(0.0, f64::max)
                });
                moved.fold(0.0, f64::max)
            }
        };
        let size = (0..3).map(|i| {
            let of = |f: fn(f64, f64) -> f64, start| points.iter().fold(start, |m, x| f(m, x[i]));
            of(f64::max, f64::NEG_INFINITY) - of(f64::min, f64::INFINITY)
        });
        Some((far, far / size.fold(1e-300, f64::max)))
    }

    /// ADR 0257 D4: true when `[dynamic_mesh.compressible] time_step = "mesh_speed"` asks for the mesh-speed step.
    pub(crate) fn mesh_speed_step(&self) -> bool {
        self.mesh_speed_step
    }

    /// The geometry at `t_new` of a compressible run's mesh (ADR 0191 W4): the moved points of a rigid or smoothed motion
    /// on the initial topology, or the layer stack with its piston at `lx + d_x(t_new)`.
    pub(crate) fn compressible_geometry(&mut self, t_new: f64) -> Result<FvGeometry, String> {
        let dx = self.piston_displacement(t_new);
        let mesh = if let Some(l) = self.layers.as_mut() {
            l.stack.set_piston(l.x0 + dx)?;
            l.stack.mesh()?
        } else if let Some(r) = self.remeshing.as_mut() {
            // ADR 1165 D3: the piston with its band (ADR 0215 amendment 2)
            r.mesher
                .move_plane_with_band(r.piston, r.x0 + dx, r.band)
                .map_err(|e| e.to_string())?;
            r.mesher.mesh().map_err(|e| e.to_string())?
        } else {
            let points = self.new_points(t_new)?;
            moved_mesh(&self.tech.mesh0, points).map_err(|e| e.to_string())?
        };
        FvGeometry::new(Arc::new(mesh)).map_err(|e| e.to_string())
    }

    /// The layer change after a compressible step (ADR 0191 W4 step 3, ADR 0090 D3): `None` without layering or when the
    /// piston layer is within the thresholds; else the geometry of the new stack and the state remapped onto it.
    /// F-305 (ADR 1165 D3): with remeshing, the event of ADR 0215 M7 when its trigger fires, and the conservative remap of
    /// `rcfd_mesh::remesh::remap` onto its mesh.
    pub(crate) fn layer_event(&mut self, s: &CompressibleSolver) -> Result<Option<(FvGeometry, Vec<Cons>)>, String> {
        if let Some(r) = self.remeshing.as_mut() {
            let Some(change) = r.mesher.remesh().map_err(|e| e.to_string())? else {
                return Ok(None);
            };
            let mesh = r.mesher.mesh().map_err(|e| e.to_string())?;
            let g = FvGeometry::new(Arc::new(mesh)).map_err(|e| e.to_string())?;
            let u = remesh::remap(&change, &s.u, s.geom.mesh.cell_volumes(), g.mesh.cell_volumes());
            return Ok(Some((g, u)));
        }
        let Some(l) = self.layers.as_mut() else {
            return Ok(None);
        };
        let Some(change) = l.stack.adjust() else {
            return Ok(None);
        };
        let mesh = l.stack.mesh()?;
        let g = FvGeometry::new(Arc::new(mesh)).map_err(|e| e.to_string())?;
        let u = remap(&change, &s.u, s.geom.mesh.cell_volumes(), g.mesh.cell_volumes());
        Ok(Some((g, u)))
    }

    /// One step of a layered piston on the piso / pimple path (ADR 0257 D3, the loop of ADR 0213): the piston at its
    /// position at the end of the step, the ALE step onto the stack's points, then the layer check; on an event the new
    /// mesh, the volume-weighted remap of `u` and `p`, the face-flux map of ADR 0213 M3 and `replace_mesh`.
    fn step_layered(&mut self, s: &mut PimpleSolver, dt: f64) -> Result<StepInfo, String> {
        s.undiverged()?;
        let (dx, before) = (self.piston_displacement(s.time + dt), self.piston_displacement(s.time));
        let Some(Layers {
            stack: Stack::Extruded(stack),
            x0,
        }) = self.layers.as_mut()
        else {
            return Err("layering with piso / pimple needs the extruded layer stack (mesh.box_3d.section)".into());
        };
        stack.set_piston(*x0 + dx).map_err(|e| e.to_string())?;
        let st = move_mesh_cut(&s.geom, stack.points(), dt, s.settings.edge_cut)?;
        let old = s.geom.mesh.clone();
        let walls = set_follow_conditions(&mut s.u, &st, &old, &self.tech.follow, dt)?;
        let info = s.step_ale_with_walls(dt, st.geom, st.mesh_flux, walls)?;
        if let Err(e) = s.undiverged() {
            // F-1336, ADR 1410 D5: the layers of the last good step
            stack.set_piston(*x0 + before).map_err(|e| e.to_string())?;
            return Err(e);
        }
        if let Some(change) = stack.adjust() {
            let old = s.geom.clone();
            let mesh = stack.mesh().map_err(|e| e.to_string())?;
            let sources = stack
                .face_sources(&change, &old.mesh, &mesh)
                .map_err(|e| e.to_string())?;
            let geom = Arc::new(old.followed_by(Arc::new(mesh), false).map_err(|e| e.to_string())?);
            let (vo, vn) = (old.mesh.cell_volumes(), geom.mesh.cell_volumes());
            let u = remap(&change, &s.u.values, vo, vn);
            let p1: Vec<[f64; 1]> = s.p.values.iter().map(|x| [*x]).collect();
            let p: Vec<f64> = remap(&change, &p1, vo, vn).into_iter().map(|x| x[0]).collect();
            let phi = remap_face_flux(&sources, &s.phi, &geom.mesh);
            s.replace_mesh(geom, u, p, phi)?;
        }
        Ok(info)
    }

    /// Advance the flow one step with the mesh moved to its position at the end of the step.
    pub fn step(&mut self, s: &mut PimpleSolver, dt: f64) -> Result<StepInfo, String> {
        if self.layers.is_some() {
            return self.step_layered(s, dt);
        }
        self.placed = s.time + dt;
        if self.strong.is_some() {
            return self.step_strong(s, dt);
        }
        self.place_walls(s.time + dt);
        // F-1065, ADR 1232: the explicit step of the interface (the body's load of the start of the step)
        let info = match &mut self.drive {
            Drive::Prescribed(p) => step_explicit(p, &mut self.tech, s, dt),
            Drive::Body(b) => step_explicit(b.as_mut(), &mut self.tech, s, dt),
            Drive::Solved(m, history) => history.step(m.as_mut(), &mut self.tech, s, dt),
        }?;
        if let Some(gaps) = &mut self.gaps {
            gaps.after_liquid(s, dt);
        }
        // F-1655, ADR 1736: the reports take the gradients that the step used
        if let Some(w) = s.retimed_walls() {
            self.tech.wall_dpdn = w.to_vec();
        }
        Ok(info)
    }

    /// Advance the variable-density solver one step with the mesh moved to its position at the end of the step (F-1504, ADR 1663).
    pub(crate) fn step_gas(&mut self, s: &mut VarDensitySolver, dt: f64) -> Result<VdStepInfo, String> {
        let points = self.new_points(s.time + dt)?;
        let mut u = s.u.clone();
        let (step, walls) = self.tech.moved(&s.geom, &mut u, points, dt, EdgeCut::ByNumber)?;
        s.u = u;
        let before = self.gaps.is_some().then(|| s.masses());
        let info = s.advance_moving(dt, step, walls).map_err(|e| e.to_string())?;
        if let (Some(gaps), Some(before)) = (&mut self.gaps, before) {
            gaps.after_gas(s, &before, dt);
        }
        Ok(info)
    }

    /// One strongly coupled step (F-350, ADR 0266 D2): `rcfd_fv::fsi::strong_step` with the points of the trial body. A
    /// step that reaches the cap is kept; with `at_cap = "stop"` it leaves the located message [`DynMesh::take_stop`].
    fn step_strong(&mut self, s: &mut PimpleSolver, dt: f64) -> Result<StepInfo, String> {
        let Some(sd) = &self.strong else {
            return Err("no strong coupling".into());
        };
        let step = match &mut self.drive {
            Drive::Body(b) => {
                // F-1065, ADR 1232: the trial body's points through the interface's map and technique
                let mut wall_dpdn = std::mem::take(&mut self.tech.wall_dpdn);
                let tech = &self.tech;
                // ADR 0269 D2: `strong_step` is `strong_step_with(.., Extrapolated, ..)`; the vector is carried on
                let step = strong_step_with(
                    s,
                    &mut b.body,
                    dt,
                    &sd.coupling,
                    &sd.settings,
                    tech.wall_pressure,
                    &mut wall_dpdn,
                    &mut |body| tech.points(&RigidMap::Body(body.placement())),
                )
                .inspect(|_| b.accept());
                self.tech.wall_dpdn = wall_dpdn;
                step?
            }
            // F-1070, ADR 1258: the same iteration on the solved DOF, recorded (F-1298, ADR 1363)
            Drive::Solved(m, history) => {
                let mut step = None;
                history.step_by(m.as_mut(), &mut self.tech, s, dt, |m, tech, s, dt| {
                    let done = strong_solved(m, tech, s, dt, sd)?;
                    let flow = done.flow;
                    step = Some(done);
                    Ok(flow)
                })?;
                step.ok_or("the strong coupling made no step")?
            }
            Drive::Prescribed(_) => return Err("the strong coupling needs a body or a solved motion".into()),
        };
        let residual = step.residuals.last().copied().unwrap_or(0.0);
        self.records.push(CouplingRecord {
            iterations: step.iterations,
            converged: step.converged,
            residual,
        });
        if !step.converged {
            let what = format!(
                "the strong coupling did not converge in {} iterations (test quantity {residual:.3e}, tolerance {:.3e})",
                step.iterations, sd.settings.tolerance
            );
            if sd.stop_at_cap {
                self.stop = Some(format!(
                    "{}.max_iterations: {what}; raise max_iterations, check added_mass and force_scale, or set at_cap = \"continue\"",
                    sd.path
                ));
            } else if self.cap_warning.is_none() && !self.records[..self.records.len() - 1].iter().any(|r| !r.converged)
            {
                self.cap_warning = Some(serde_json::json!({
                    "message": format!(
                        "{}: at step {}, {what}; the step is kept and the run goes on (at_cap = \"continue\")",
                        sd.path,
                        self.records.len()
                    ),
                    "kind": "coupling_cap", "step": self.records.len(), "iterations": step.iterations, "residual": residual,
                }));
            }
        }
        Ok(step.flow)
    }

    /// The located message of a strongly coupled step that reached the cap with `at_cap = "stop"` (ADR 0266 D2).
    pub(crate) fn take_stop(&mut self) -> Option<String> {
        self.stop.take()
    }

    /// The warning of the first capped step with `at_cap = "continue"` (ADR 0266 D2), once.
    pub(crate) fn take_cap_warning(&mut self) -> Option<serde_json::Value> {
        self.cap_warning.take()
    }

    /// The fixed-flux pressure gradient of the walls of the last step (ADR 0269 D2): one entry per boundary face, `NaN` off
    /// the following and resting walls; empty before the first step and for a layered piston.
    pub fn wall_gradients(&self) -> &[f64] {
        &self.tech.wall_dpdn
    }

    /// True when `[dynamic_mesh.force_reports] wall_pressure = "prescribed_gradient"` (ADR 0342 D2).
    pub fn report_wall_gradient(&self) -> bool {
        self.report_wall_gradient
    }

    /// The records of the strongly coupled steps (empty for the loose coupling).
    pub fn coupling_records(&self) -> &[CouplingRecord] {
        &self.records
    }

    /// True for `deformation = "layering"`.
    pub(crate) fn layered(&self) -> bool {
        self.layers.is_some()
    }

    /// The smoothing of the mesh does not depend on how the mesh is numbered (F-1268, ADR 1353 D5).
    pub(crate) fn set_independent_of_numbering(&mut self, on: bool) {
        self.tech.set_independent_of_numbering(on);
    }

    /// What of this dynamic mesh is not available with a turbulence model (F-1048, ADR 1295 D5).
    /// A body and a solved motion are available: their load has the turbulent wall shear (F-1260, ADR 1351 D3).
    pub(crate) fn refuses_turbulence(&self) -> Option<&'static str> {
        if self.changes_mesh() {
            return Some("other meshes on the way (the model's fields are sized to the cells)");
        }
        (self.layers.is_some() || self.remeshing.is_some())
            .then_some("layering or remeshing (the model's fields are sized to the cells)")
    }

    /// The body of a six-degree-of-freedom run.
    pub fn body(&self) -> Option<&Body> {
        match &self.drive {
            Drive::Body(b) => Some(&b.body),
            Drive::Prescribed { .. } | Drive::Solved(..) => None,
        }
    }

    /// The state of the solved DOF of `region_motion` (F-1070, ADR 1258): at the end of the last step, with the fluid load
    /// that step held.
    pub fn motion_state(&self) -> Option<DofState> {
        match &self.drive {
            Drive::Solved(s, _) => Some(s.state()),
            _ => None,
        }
    }

    /// The recorder of the solved motions (F-1298, ADR 1363); `None` for any other drive.
    pub(crate) fn history(&self) -> Option<&Recorder> {
        match &self.drive {
            Drive::Solved(_, history) => Some(history),
            _ => None,
        }
    }
}

/// The strongly coupled step of the solved motion `m` (F-1070, ADR 1258): its last trial is accepted, and `tech` keeps the
/// wall gradients of the last iterate.
fn strong_solved(
    m: &mut dyn MotionSource,
    tech: &mut MovingMesh,
    s: &mut PimpleSolver,
    dt: f64,
    sd: &StrongDrive,
) -> Result<CouplingStep, String> {
    let mut wall_dpdn = std::mem::take(&mut tech.wall_dpdn);
    let (t, about) = (s.time, m.moment_point());
    let step = strong_step_motion(
        s,
        about,
        dt,
        &sd.coupling,
        &sd.settings,
        tech.wall_pressure,
        &mut wall_dpdn,
        &mut |force, moment| {
            let pose = m.trial(t, dt, FluidLoad { force, moment })?;
            Ok((tech.points(&pose.map)?, pose.map.moment_point()))
        },
    )
    .inspect(|_| m.accept());
    tech.wall_dpdn = wall_dpdn;
    step
}

/// The key of F-1655 (ADR 1736).
const UNEVEN: &str = "dynamic_mesh.uneven_steps";

/// Its default, the one place that says it.
const UNEVEN_DEFAULT: &str = "plain";

/// What the case asks a step of another length to do (F-1655, ADR 1736).
pub(crate) fn uneven_steps(case: &Case) -> UnevenSteps {
    match get_s(case, UNEVEN).as_str() {
        "corrected" => UnevenSteps::Corrected,
        _ => UnevenSteps::Plain,
    }
}

/// The warning of a run whose step has a false part (F-1655, ADR 1736).
pub(crate) fn uneven_warning(p: &FalsePart) -> serde_json::Value {
    serde_json::json!({
        "message": format!(
            "{UNEVEN}: the step to t = {:.6e} s is {:.4e} s long after one of {:.4e} s; the pressure that belongs to the \
             acceleration of a moving wall is off by {:+.1} % in it, and so are the forces; later steps of uneven length have \
             the same error by their own lengths. {UNEVEN} = \"corrected\" takes it out",
            p.time, p.dt, p.dt_old, 100.0 * p.part
        ),
        "kind": "uneven_steps", "time": p.time, "dt": p.dt, "dt_old": p.dt_old, "false_part": p.part,
    })
}

/// How a message of [`failure_message`] begins.
pub(crate) const FAILURE: &str = "dynamic_mesh: ";

fn squeeze_text(w: &WorstCell) -> String {
    let [x, y, z] = w.position;
    format!(
        "cell {} at ({x:.4e}, {y:.4e}, {z:.4e}), next to the moving wall '{}', is down to {:.3e} of its first size",
        w.cell, w.wall, w.ratio
    )
}

/// Wrap a run-time failure into the message the run reports.
pub fn failure_message(step: usize, time: f64, e: &str) -> String {
    format!("{FAILURE}step {step}, t = {time:.6e}: {e}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T1 of ADR 1330: the body of a case text under a constant moment, against `theta = w0 t + M t^2 / (2 I)`.
    #[test]
    fn t1_start_rate_and_a_constant_moment() {
        let mut worst = 0.0f64;
        for (kind, inertia) in [("about_axis", 1.5), ("hinge", 2.0)] {
            let text = format!("[dynamic_mesh.six_dof]\nmass = 2.0\ninertia = [1.0, 1.0, 1.5]\nposition = [0.5, 0.0, 0.0]\nrotation = \"{kind}\"\naxis = [0.0, 0.0, 1.0]\npivot = [0.0, 0.0, 0.0]\nangular_velocity = [0.0, 0.0, 2.0]\n");
            let case = Case::parse_toml(&text).unwrap();
            for scheme in [Integrator::Rk4, Integrator::Newmark] {
                for moment in [0.0, 3.0] {
                    let mut body = six_dof_body(&case).unwrap();
                    assert_eq!(body.state.theta_dot, 2.0);
                    for n in 1..=200 {
                        body.advance(0.005, scheme, (vec3::ZERO, [0.0, 0.0, moment])).unwrap();
                        let t = 0.005 * f64::from(n);
                        let (rate, angle) = (2.0 + moment * t / inertia, 2.0 * t + moment * t * t / (2.0 * inertia));
                        worst = worst.max((body.state.theta_dot / rate - 1.0).abs());
                        worst = worst.max((body.state.theta / angle - 1.0).abs());
                    }
                }
            }
        }
        println!("T1: angle and rate off by {worst:e} (at most 1e-12)");
        assert!(worst <= 1e-12);
    }

    /// E3 of ADR 1772: a displacement that was not solved to its aim is said once.
    #[test]
    fn e3_a_displacement_that_is_not_solved_is_said_once() {
        // the wall turns, so its rim leaves the sides, and that has a warning of its own (amendment 3)
        let said = |dm: &mut DynMesh| {
            let mut all = dm.take_wall_warnings();
            all.retain(|w| w["kind"] == "displacement_unsettled");
            all
        };
        let mesh = rcfd_mesh::gen::box_2d(8, 8, 1.0, 1.0, false, false).unwrap();
        let geom = FvGeometry::new(Arc::new(mesh)).unwrap();
        for method in ["laplacian", "inverse_volume", "inverse_distance"] {
            let text = format!(
                "[dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nmoving_patches = [\"xmax\"]\n\
                 displacement_expression_x = \"0.1 [m/s] * t\"\nfixed_patches = [\"xmin\"]\n\
                 rotation_angle_expression = \"0.2 [1/s] * t\"\n[dynamic_mesh.smoothing]\nmethod = \"{method}\"\n\
                 [solver]\nalgorithm = \"piso\"\n[boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n"
            );
            let case = Case::parse_toml(&text).unwrap();
            let mut dm = DynMesh::from_case(&case, &geom).unwrap().unwrap();
            dm.new_points(0.1).unwrap();
            assert!(said(&mut dm).is_empty(), "{method}");
            dm.tech.control.max_iter = 2;
            dm.new_points(0.2).unwrap();
            let first = said(&mut dm);
            assert_eq!(first.len(), 1, "{method}: {first:?}");
            assert!(first[0]["left"].as_f64().unwrap() > 0.0);
            dm.new_points(0.3).unwrap();
            assert!(said(&mut dm).is_empty(), "{method}: said once");
        }
    }

    /// A1 of ADR 1396: the velocity of a hinge that starts with a rate.
    #[test]
    fn a1_the_velocity_of_a_turning_hinge() {
        let mut spec = BodySpec::new(1.0, [1.0; 3]);
        spec.rotation = Rotation::Hinge {
            point: vec3::ZERO,
            axis: [0.0, 0.0, 1.0],
        };
        let mut st = BodyState::at([0.5, 0.0, 0.0]);
        st.theta_dot = 2.0;
        let body = Body::new(spec, st).unwrap();
        for y in [1.0, 1.0 + 5e-7] {
            assert_eq!(start_velocity(&body, [0.0, y, 0.0]), None);
        }
        for y in [1.0 + 5e-6, -1.0, 0.0] {
            let e = start_velocity(&body, [0.0, y, 0.0]).unwrap();
            assert!(e.contains("\"hinge\"") && e.contains("write [0.0, 1.0, 0.0]"), "{e}");
        }
    }
}
