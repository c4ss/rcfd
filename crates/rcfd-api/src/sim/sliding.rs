//! The case key `[mesh.sliding]` (F-303, ADR 0637): the rotor block of `mesh.generator = "annulus_3d_cylindrical_interface"`
//! turns against the stator block at `angular_velocity` about `+z`, and the interface is rebuilt every step by the sliding
//! interface of F-250 (`rcfd_mesh::sliding`, `rcfd_fv::sliding`, `PimpleSolver::step_sliding`, ADR 0216).
//!
//! With `mesh.generator = "annulus_3d_sector_cylindrical_interface"` (F-711, ADR 0646) the rotor sector turns against the
//! stator sector of the same pitch through the periodic sliding interface of F-304 and F-704 (`rcfd_mesh::sliding_periodic`,
//! `PeriodicSlidingInterface::mesh_turned`, `rcfd_fv::sliding_periodic`, `PimpleSolver::step_sliding_periodic`), any number
//! of pitches, the rotor re-imaged by one pitch whenever its turned angle passes one. A motion (`[mesh.sliding] motion`) may
//! turn it either way (F-1327, ADR 1398: `mesh_turned_either_way`).
//!
//! With `mesh.generator = "box_2d"` (`periodic_x = true`; F-729, ADR 1035) the periodic channel is cut at `y = ly / 2`
//! into a slider (the upper half) and a stator of the same period, and the slider slides along `+x` at
//! `[mesh.sliding.planar] slide_velocity` through the planar periodic sliding interface, any number of periods.
//!
//! A case without the table never reaches this module beyond [`present`]: `Simulation::new` builds the frozen join as
//! before.

use super::{diag, get_f, get_s, get_v, sliding_deforming, sliding_turb, Engine, Simulation};
use crate::case::{Case, Diagnostic};
use crate::motion_history::Recorder;
use rcfd_core::settings::Schema;
use rcfd_core::units::Dimension;
use rcfd_core::vec3;
use rcfd_fv::motion_coupling::{step_implicit, RotationCoupling};
use rcfd_fv::motion_mesh::{
    set_radial_inlet, step_explicit, MotionSource, Prescribed, SlidingJoin, SlidingPair, TimeFn,
};
use rcfd_fv::pimple::{PimpleSolver, StepInfo};
use rcfd_fv::sliding_periodic::{periodic_sliding_step, planar_slider_wall_conditions};
use rcfd_fv::FvGeometry;
use rcfd_mesh::mesh::MeshTopology;
use rcfd_mesh::non_conformal::{interface_non_orthogonality, CYLINDRICAL_INTERFACE_MAX_NON_ORTHOGONALITY_DEG};
use rcfd_mesh::sliding::{SlidingInterface, SlidingMesh};
use rcfd_mesh::sliding_periodic::{reduced_either_way, PeriodicSlidingInterface, PeriodicSlidingMesh, WRAP_A, WRAP_B};
use rcfd_mesh::{Mesh, Patch, PatchKind, Zone};
use std::sync::Arc;

/// Path of the table.
pub(crate) const TABLE: &str = "mesh.sliding";

/// The generator whose rotor and stator blocks slide (D1).
const GENERATOR: &str = "annulus_3d_cylindrical_interface";

/// The sector rotor-stator generator whose rotor sector slides against the stator sector (F-711, ADR 0646 G1).
pub(super) const SECTOR_GENERATOR: &str = "annulus_3d_sector_cylindrical_interface";

/// The generator whose periodic channel is cut into a slider and a stator (F-729, ADR 1035 G1p).
const PLANAR_GENERATOR: &str = "box_2d";

/// Path of the planar pair's table (F-729, ADR 1035 G2p).
const PLANAR: &str = "mesh.sliding.planar";

/// Schema of `[mesh.sliding]` (D1): an optional table, absent from every case that does not write it.
pub fn schema() -> Schema {
    Schema::object()
        .optional()
        .doc("Sliding rotor-stator interface (F-303, ADR 0637): the rotor block of mesh.generator = \"annulus_3d_cylindrical_interface\" (r_in <= r <= r_interface) turns about +z through the origin against the stator block, and the interface is rebuilt every step (the sliding interface of ADR 0216: the rotor faces' swept volumes, the interface mesh flux that closes the GCL, the old flux projected onto the new faces). With mesh.generator = \"annulus_3d_sector_cylindrical_interface\" (F-711, ADR 0646) the rotor sector turns against the stator sector of the same pitch through the periodic sliding interface (wrap pairs across the seams), any number of pitches (angular_velocity >= 0; the rotor is re-imaged by one pitch whenever its angle passes one; a non-zero fixed value on a patch with rotor faces must be axial). Transient piso / pimple with time_scheme = euler or, on the annulus and sector pairs, bdf2 (F-1047, ADR 1286; not with turning walls, a radial inlet, deforming walls, consistent correctors or a motion given by an angle_expression), laminar or (on the annulus and sector pairs) turbulence.model = k_omega_sst (F-1046, ADR 1273), constant properties, no sources, other models or expression boundary values. Patches with rotor faces: velocity fixed 0 is a wall of the rotor (rotor_walls), a non-zero uniform fixed value, symmetry and zero_gradient are kept as written (laboratory frame). Absent = the frozen join")
        .field(
            "angular_velocity",
            Schema::float(0.0)
                .dim(Dimension::ANGULAR_VELOCITY)
                .doc("Angular velocity Omega [rad/s] of the rotor block about +z (right-handed); the rotor angle after the time t is Omega t"),
        )
        .field(
            "rotor_walls",
            Schema::enumeration("rotating", &["rotating", "rest"])
                .doc("No-slip walls of the rotor block (patches with rotor faces and velocity = fixed 0): rotating = they turn with the rotor (a hub); rest = at rest in the laboratory frame. Stator faces of the same patch are at rest"),
        )
        .field(
            "coincidences",
            Schema::object()
                .optional()
                .doc("Node coincidences of the sector path (F-730, ADR 0654), annulus_3d_sector_cylindrical_interface only: on a step where rotor and stator nodes coincide the interface graph falls into parts; coupled = true couples them through the internal faces and seam pairs between them (periodic_sliding_step_coupled, ADR 0641) so that the remapped old flux stays divergence-free for flows without the node sets' symmetry, and writes the monitor sliding_flux_residual. Absent = the base periodic step. The full annulus is coupled always (F-710) and refuses this table")
                .field(
                    "coupled",
                    Schema::boolean(false)
                        .doc("Couple the parts of the sector's interface graph at node coincidences (ADR 0654 S1); off coincidences the step is the base step bit for bit"),
                ),
        )
        .field(
            "planar",
            Schema::object()
                .optional()
                .doc("The planar periodic slider (F-729, ADR 1035), mesh.generator = \"box_2d\" with periodic_x = true only: the periodic channel is cut at y = ly/2 into a slider (the upper half, nx x ny/2 cells, ny even, cell zone rotor) and a stator (the lower half, stator_nx x ny/2 cells) of the same period lx, joined through the planar periodic sliding interface (wrap pairs across the seams); the slider slides along +x any number of periods, re-imaged one period back whenever its offset passes one (monitors sliding_offset and sliding_image). Uniform cells only (grading 1, no wall layers), angular_velocity 0. Absent = slide_velocity 0, stator_nx = nx")
                .field(
                    "slide_velocity",
                    Schema::float(0.0)
                        .at_least(0.0)
                        .dim(Dimension::VELOCITY)
                        .doc("Velocity [m/s] of the slider along +x (forward only); the slider's offset after the time t is slide_velocity t"),
                )
                .field(
                    "stator_nx",
                    Schema::int(0)
                        .range(0.0, 100000.0)
                        .doc("Cells along x of the stator (the lower half); 0 = mesh.nx"),
                ),
        )
        .field(
            "radial_inlet",
            Schema::object()
                .optional()
                .doc("Radial inlet on the rotor's inner wall (F-1203, ADR 1155), annulus_3d_cylindrical_interface only: the patch inner (r = r_in, velocity = \"fixed\", its value replaced) carries velocity r_hat at its face centres, set again at the turned face centres every step; inner is then no rotor wall. Absent = none")
                .field(
                    "velocity",
                    Schema::float(0.0)
                        .dim(Dimension::VELOCITY)
                        .doc("Radial velocity [m/s] of the inlet at r = r_in (positive = away from the axis, into the domain)"),
                ),
        )
        .field(
            "interface",
            Schema::string("")
                .hash_omit_default()
                .doc("The interface pair that slides (F-1031, ADR 1114): with mesh.source = \"file\" the name of the one entry of mesh.interfaces (F-1030), whose rotor block turns about that entry's axis through its origin (as the full annulus); on a generator empty or rotor, the fixed name of the generator's own pair. Empty = the generator's pair"),
        )
        .field(
            "motion",
            Schema::string("")
                .hash_omit_default()
                .doc("The motion of [motions] that turns the rotor block (F-1069, ADR 1241): prescribed (its angular_velocity or angle_expression) or solved (the fluid torque on the rotor walls and the connectors; its coupling is explicit, ADR 1233, or implicit, ADR 1274); its region is the pair's rotor zone (rotor on a generator) and its axis the pair's. Not with angular_velocity other than 0. Empty = angular_velocity"),
        )
        .field(
            "keep_interface_flux",
            Schema::boolean(false)
                .hash_omit_default()
                .write_omit_default()
                .doc("Keep the old flux and its Rhie-Chow defect on the interface faces in a step in which the rotor does not turn (F-1257, ADR 1327; the opt-in of ADR 1292): a rotor at rest is then the run without [mesh.sliding]. A turning step is the same with and without it; the first turning step after a rest gets a pressure pulse that grows as 1/dt. On the annulus and sector pairs, with euler or bdf2, laminar or k_omega_sst; no effect with [dynamic_mesh.wall_displacement]. Not with the planar slider, solver.rhie_chow.step_consistent or time_advance = fractional_step. false = as before"),
        )
        .field(
            "carry_interface_defect",
            Schema::boolean(false)
                .hash_omit_default()
                .write_omit_default()
                .doc("Give the new interface faces of every step the old Rhie-Chow defect of the faces they overlap, per area (F-1289, ADR 1356; the opt-in of ADR 1340). With keep_interface_flux too, a rotor that starts smoothly after a rest has no pressure pulse that grows as 1/dt. On the annulus and sector pairs, with euler or bdf2, laminar or k_omega_sst. Not with the planar slider, [dynamic_mesh.wall_displacement], solver.rhie_chow.step_consistent or time_advance = fractional_step. false = the defect is dropped"),
        )
        .field(
            "sector_as_annulus",
            Schema::boolean(false)
                .hash_omit_default()
                .write_omit_default()
                .doc("Give the periodic faces of a sliding sector what the same faces have on the full annulus: the non-orthogonal correction and, on the side seams, the old Rhie-Chow defect (F-1293, ADR 1357; the two opt-ins of ADR 1350). The sector then equals the full annulus to the solvers' tolerance with convection = linear_upwind, quick, central, upwind or blended (with a pitch of 90 degrees also the limited schemes) and, for k_omega_sst, turbulence.periodic_seam.diffusivity = pair; the warning SV304 names the settings with which it does not. Sector pairs with solver.periodic_partner = implicit only. Not with solver.gradient_equations.momentum or pressure, the consistent correctors with non_orthogonal_correctors > 0, time_advance = fractional_step, keep_interface_flux or carry_interface_defect. false = as before"),
        )
        .field(
            "resting_walls",
            Schema::list(Schema::string(""))
                .hash_omit_default()
                .write_omit_default()
                .doc("No-slip walls of the rotor block that are at rest in the laboratory frame while the others turn (F-1049, ADR 1571): patches with rotor faces and velocity = fixed 0, surfaces of revolution about the pair's axis, such as the end wall of a housing whose cells turn with a disc. They do not load the motion. On the annulus and sector pairs, with rotor_walls = rotating only. Not with the planar slider or [dynamic_mesh.wall_displacement], nor named in force_patches of the motion. Empty = rotor_walls holds for all"),
        )
        .field(
            "pressure",
            Schema::object()
                .optional()
                .doc("The pressure equation of the sliding annulus (F-1199, ADR 1154), annulus_3d_cylindrical_interface only. Absent = as before")
                .field(
                    "conservative_non_orth_flux",
                    Schema::boolean(false)
                        .doc("The face flux of the pressure equation last solved (ADR 1122 D1): with non_orthogonal_correctors > 0 the continuity of a step is the residual of its last pressure solve. Not with the gradient options of the pressure equation, the coupled non-orthogonal correction, the pressure fallback, the consistent correctors or an immersed body")
                        .hash_omit_default(),
                )
                .field(
                    "turning_walls",
                    Schema::list(Schema::string(""))
                        .doc("Stator walls at rest whose surface turns in itself (velocity = moving_wall, velocity_value 0, wall_rotation_rate about wall_rotation_axis through wall_rotation_origin): their pressure gradient dp/dn = -n . a_w, a_w the centripetal acceleration of the wall's material point (ADR 1122 D2), in place of a zero normal gradient. A turning wall named in force_patches of the solved motion of [mesh.sliding] turns at the motion's speed and loads it (F-1224, ADR 1263)")
                        .hash_omit_default(),
                )
                .hash_omit_default(),
        )
}

/// Path of the radial inlet's table (F-1203, ADR 1155 D2).
pub(super) const RADIAL_INLET: &str = "mesh.sliding.radial_inlet";

/// The patch of the radial inlet: the rotor's inner wall `r = r_in` of the full annulus (ADR 1155 D2).
const INLET_PATCH: &str = "inner";

/// The radial inlet's velocity when the case writes `[mesh.sliding.radial_inlet]` (an optional table, ADR 1155 D2).
pub(super) fn radial_inlet(case: &Case) -> Option<f64> {
    case.tree
        .get("mesh")
        .ok()
        .is_some_and(|m| m.get("sliding").and_then(|s| s.get("radial_inlet")).is_some())
        .then(|| get_f(case, &format!("{RADIAL_INLET}.velocity")))
}

/// Path of the pressure table (F-1199, ADR 1154 K).
pub(super) const PRESSURE: &str = "mesh.sliding.pressure";

/// Whether the case writes `[mesh.sliding.pressure]` (an optional table, ADR 1154 K).
fn pressure_present(case: &Case) -> bool {
    case.tree
        .get("mesh")
        .ok()
        .is_some_and(|m| m.get("sliding").and_then(|s| s.get("pressure")).is_some())
}

/// Path of the key naming the sliding pair (F-1031, ADR 1114 D1).
const INTERFACE: &str = "mesh.sliding.interface";

/// The fixed name of the pair a sliding generator provides (ADR 1114 D2): the cell zone of its moving block.
const GENERATOR_PAIR: &str = "rotor";

/// The interface pair the mesh of `case` provides to `[mesh.sliding]` (ADR 1114 D2): a generator's own pair under
/// [`GENERATOR_PAIR`], the named pair of a mesh file, or none.
fn provided(case: &Case) -> Option<String> {
    let name = get_s(case, INTERFACE);
    if get_s(case, "mesh.source") == "file" {
        return (!name.is_empty()).then_some(name);
    }
    let g = get_s(case, "mesh.generator");
    (g == GENERATOR || g == SECTOR_GENERATOR || g == PLANAR_GENERATOR).then(|| GENERATOR_PAIR.to_string())
}

/// The name of the named pair of a mesh file that slides (ADR 1114 D2); `None` for a generator case.
pub(super) fn named(case: &Case) -> Option<String> {
    (get_s(case, "mesh.source") == "file").then(|| provided(case)).flatten()
}

/// Whether a named case declares a sector pair (F-1092, ADR 1231 D2): `mesh.periodic_pairs` holds a rotational entry.
pub(super) fn declares_sector(case: &Case) -> bool {
    use crate::periodic_pairs as pp;
    pp::names(case)
        .iter()
        .any(|n| get_s(case, &format!("{}.{n}.type", pp::TABLE)) == "rotational")
}

/// The named sector pair that slides in `case` (ADR 1231 D2), if there is one.
fn sliding_sector_name(case: &Case) -> Option<String> {
    named(case).filter(|_| present(case) && declares_sector(case))
}

/// The patches the periodic sliding join itself makes in [`checked_mesh`] (F-1270, ADR 1312 D1), which may be empty at offset
/// 0; none for a mesh that join did not make. The sector generator calls it with and without `[mesh.sliding]`.
pub(crate) fn join_patches(case: &Case) -> &'static [&'static str] {
    let generated = get_s(case, "mesh.source") != "file" && get_s(case, "mesh.generator") == SECTOR_GENERATOR;
    if generated || sliding_sector_name(case).is_some() {
        &[WRAP_A, WRAP_B]
    } else {
        &[]
    }
}

/// The mesh `validate_case` checks (F-1270, ADR 1312 D3): a sliding named sector pair joined at offset 0 as `new_sliding`
/// joins it, which `build_mesh` refuses; else `build_mesh`'s.
pub(crate) fn checked_mesh(case: &Case) -> Result<Mesh, Vec<Diagnostic>> {
    match sliding_sector_name(case) {
        Some(n) if check(case).is_empty() => {
            let me = |e: rcfd_core::Error| diag(TABLE, e.to_string());
            let cur = named_sector_pair(case, &n)?.mesh_turned(0.0).map_err(me)?;
            Ok(with_zone_sector(cur).map_err(|e| diag(TABLE, e))?.mesh)
        }
        _ => super::build_mesh(case),
    }
}

/// The solved motion of a sector pair whose coupling is implicit while the periodic partner is lagged (F-1253, ADR 1318 D3).
pub(crate) fn lagged_sector_motion(case: &Case) -> Option<String> {
    let sector = match named(case) {
        Some(_) => declares_sector(case),
        None => get_s(case, "mesh.source") != "file" && get_s(case, "mesh.generator") == SECTOR_GENERATOR,
    };
    let motion = get_s(case, MOTION);
    let p = |k: &str| format!("motions.{motion}.{k}");
    (present(case)
        && sector
        && !motion.is_empty()
        && get_s(case, &p("kind")) == "solved"
        && get_s(case, &p("coupling.scheme")) == "implicit"
        && !crate::turb::implicit_partner(case))
    .then_some(motion)
}

/// The checks of the named form (ADR 1114 D3): `interface` names the one entry of `mesh.interfaces`.
fn check_named(case: &Case, name: &str) -> Vec<Diagnostic> {
    let names = crate::mesh_interfaces::names(case);
    if !names.iter().any(|n| n == name) {
        return vec![at(
            INTERFACE,
            format!(
                "no interface pair '{name}' in mesh.interfaces (the pairs: {})",
                names.join(", ")
            ),
        )];
    }
    if names.len() > 1 {
        return vec![at(
            crate::mesh_interfaces::TABLE,
            format!("[mesh.sliding] turns one interface pair, '{name}'; a second pair is not covered: remove the other entries of mesh.interfaces ({})", names.join(", ")),
        )];
    }
    Vec::new()
}

/// Path of the key naming the motion (F-1069, ADR 1241).
pub(super) const MOTION: &str = "mesh.sliding.motion";

/// The origin and axis a sliding pair turns about (ADR 1232): a named pair's entry, else `+z` through the origin.
fn pair_frame(case: &Case, named: Option<&String>) -> ([f64; 3], [f64; 3]) {
    match named {
        Some(n) => {
            let p = |f: &str| format!("{}.{n}.{f}", crate::mesh_interfaces::TABLE);
            (
                get_v(case, &p("origin"), [0.0; 3]),
                get_v(case, &p("axis"), [0.0, 0.0, 1.0]),
            )
        }
        None => ([0.0; 3], [0.0, 0.0, 1.0]),
    }
}

/// Whether the uniform velocity `value` is off the direction `axis` (ADR 0646 D4s, ADR 1262 D2): exactly for an axis along
/// z, else by the relative tolerance 1e-6 of the off-axis rule RP104 (ADR 1083 D5), for an axis written in decimals.
fn off_axis(value: [f64; 3], axis: [f64; 3]) -> bool {
    use rcfd_core::vec3;
    if axis[0] == 0.0 && axis[1] == 0.0 {
        return value[0] != 0.0 || value[1] != 0.0;
    }
    let a = vec3::unit(axis);
    let normal = vec3::sub(value, vec3::scale(a, vec3::dot(value, a)));
    vec3::norm(normal) > 1e-6 * vec3::norm(value)
}

/// Whether the case writes `[mesh.sliding.planar]` (an optional table, ADR 1035 G2p).
fn planar_present(case: &Case) -> bool {
    case.tree
        .get("mesh")
        .ok()
        .is_some_and(|m| m.get("sliding").and_then(|s| s.get("planar")).is_some())
}

/// Path of the coincidence table (F-730, ADR 0654 S1).
const COINCIDENCES: &str = "mesh.sliding.coincidences";

/// Whether the case writes `[mesh.sliding.coincidences]` (an optional table, ADR 0654 S1).
fn coincidences_present(case: &Case) -> bool {
    case.tree
        .get("mesh")
        .ok()
        .is_some_and(|m| m.get("sliding").and_then(|s| s.get("coincidences")).is_some())
}

/// Whether the case writes the table (an absent optional table reads its defaults, so the data is looked at).
pub fn present(case: &Case) -> bool {
    case.tree.get("mesh").ok().is_some_and(|m| m.get("sliding").is_some())
}

pub(super) fn at(path: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path.into(),
        line: None,
        message: message.into(),
    }
}

pub(super) fn refused(path: &str, what: &str) -> Diagnostic {
    at(
        path,
        format!("{what} is not available with [mesh.sliding] (the sliding interface runs transient laminar constant-property piso / pimple with time_scheme = euler, ADR 0637); remove the table [mesh.sliding] or this setting"),
    )
}

/// Static checks of the table (D5, `rcfd validate`); empty without it.
pub(crate) fn check(case: &Case) -> Vec<Diagnostic> {
    if !present(case) {
        return Vec::new();
    }
    let mut out = Vec::new();
    let pair = provided(case);
    let named = named(case);
    // ADR 1114 D2: a named pair is a full annulus pair, or a sector pair when declared (ADR 1231 D2); every other case
    // keeps its generator's name and messages
    let generator = pair_generator(case, named.is_some());
    if let Some(n) = &named {
        out.extend(check_named(case, n));
    } else if get_s(case, "mesh.source") == "file" {
        out.push(refused("mesh.source", "a mesh file"));
    } else if pair.is_none() {
        out.push(refused(
            "mesh.generator",
            &format!("mesh.generator = \"{generator}\" ({GENERATOR} and {SECTOR_GENERATOR} are)"),
        ));
    } else {
        let name = get_s(case, INTERFACE);
        if !name.is_empty() && name != GENERATOR_PAIR {
            out.push(at(
                INTERFACE,
                format!("mesh.generator = \"{generator}\" provides one interface pair, under the fixed name '{GENERATOR_PAIR}'; interface = \"{name}\" names a pair of mesh.interfaces, which is for a mesh file (mesh.source = \"file\")"),
            ));
        }
    }
    let alg = get_s(case, "solver.algorithm");
    if alg != "piso" && alg != "pimple" {
        out.push(refused("solver.algorithm", &format!("solver.algorithm = \"{alg}\"")));
    }
    let ts = get_s(case, "solver.time_scheme");
    if ts == "bdf2" {
        out.extend(check_bdf2(case));
    } else if ts != "euler" {
        out.push(refused("solver.time_scheme", &format!("solver.time_scheme = \"{ts}\"")));
    }
    out.extend(check_keep_interface_flux(case));
    out.extend(check_carry_interface_defect(case));
    out.extend(check_sector_as_annulus(case, generator == SECTOR_GENERATOR));
    out.extend(check_resting_walls(case));
    // F-1044, ADR 1294 D1: only the walls of [dynamic_mesh.wall_displacement] deform beside the sliding
    if super::get_b(case, "dynamic_mesh.enabled") && !sliding_deforming::present(case) {
        out.push(refused("dynamic_mesh.enabled", "a dynamic mesh"));
    }
    if get_s(case, "solver.time_advance") == "fractional_step" {
        out.push(refused("solver.time_advance", "the fractional step"));
    }
    if !get_f(case, "mesh.sliding.angular_velocity").is_finite() {
        out.push(at(
            "mesh.sliding.angular_velocity",
            "the angular velocity must be finite",
        ));
    } else if generator == SECTOR_GENERATOR && get_f(case, "mesh.sliding.angular_velocity") < 0.0 {
        let whose = named
            .as_ref()
            .map_or(SECTOR_GENERATOR.to_string(), |n| format!("the interface pair '{n}'"));
        out.push(at(
            "mesh.sliding.angular_velocity",
            format!("the rotor sector of {whose} turns forwards only: angular_velocity >= 0 (the periodic sliding re-images the rotor one pitch forwards, ADR 0634, ADR 0646)"),
        ));
    }
    // F-1069, ADR 1241: the motion against its pair (the rotor zone of a named pair is its entry's)
    let motion = get_s(case, MOTION);
    if !motion.is_empty() {
        let zone = named.as_ref().map_or(GENERATOR_PAIR.to_string(), |n| {
            get_s(case, &format!("{}.{n}.rotor_zone", crate::mesh_interfaces::TABLE))
        });
        out.extend(crate::motions::check_sliding(
            case,
            &motion,
            (generator == PLANAR_GENERATOR, generator == SECTOR_GENERATOR),
            &zone,
            pair_frame(case, named.as_ref()),
        ));
        out.extend(check_shaft_walls(case, &motion, pair_frame(case, named.as_ref())));
    }
    // ADR 0654 S2: the full annulus is coupled at coincidences always (F-710)
    if generator != SECTOR_GENERATOR && generator != PLANAR_GENERATOR && coincidences_present(case) {
        out.push(at(
            COINCIDENCES,
            format!("[mesh.sliding.coincidences] is for {SECTOR_GENERATOR} only: the full annulus of {GENERATOR} is coupled at node coincidences always (F-710, ADR 0638); remove the table"),
        ));
    }
    // ADR 1155 D2: the radial inlet on the full annulus of the generator only (a named pair is read as that generator
    // above, but its patch names and its axis are its own: addendum 2)
    if let Some(v) = radial_inlet(case) {
        if generator != GENERATOR || named.is_some() {
            out.push(at(
                RADIAL_INLET,
                format!("[mesh.sliding.radial_inlet] is for mesh.generator = \"{GENERATOR}\" only (the rotor's inner wall inner, ADR 1155); remove the table"),
            ));
        } else if !v.is_finite() {
            out.push(at(
                &format!("{RADIAL_INLET}.velocity"),
                "the radial inlet velocity must be finite",
            ));
        }
    }
    if generator != GENERATOR && pressure_present(case) {
        out.push(at(
            PRESSURE,
            format!(
                "[mesh.sliding.pressure] is for mesh.generator = \"{GENERATOR}\" only (ADR 1154); remove the table"
            ),
        ));
    }
    if generator == PLANAR_GENERATOR {
        out.extend(check_planar(case));
    } else if planar_present(case) {
        out.push(at(
            PLANAR,
            format!("[mesh.sliding.planar] is for mesh.generator = \"{PLANAR_GENERATOR}\" only (the planar periodic slider, ADR 1035); remove the table"),
        ));
    }
    // F-1327, ADR 1398 D4: only where nothing else is wrong, so that every value read below is one a run would take
    if out.is_empty() {
        out.extend(check_images(case, &generator, named.is_some()));
    }
    out
}

/// The generator whose pair a case slides on: that of its kind for a named pair (`named`).
fn pair_generator(case: &Case, named: bool) -> String {
    if named && declares_sector(case) {
        SECTOR_GENERATOR.to_string()
    } else if named {
        GENERATOR.to_string()
    } else {
        get_s(case, "mesh.generator")
    }
}

/// The steps of a case whose motion is looked at before the run.
const IMAGE_STEPS: usize = 100_000;

/// A motion of a periodic rotor that is known before the run (F-1327, ADR 1398 D4).
struct KnownMotion {
    /// The key that gives it.
    key: String,
    /// The angle [rad] or the way [m] at a time.
    turned: TimeFn<f64>,
    /// The pitch [rad] or the period [m].
    period: f64,
}

/// The step at which a run stops, because its rotor moves over more than one period in it or its position is not finite.
struct Stop {
    step: usize,
    /// The time before and after the step.
    from: f64,
    to: f64,
    why: String,
}

/// The motion of a periodic pair with a constant speed or a prescribed motion and a fixed `solver.dt`. `generator` as [`check`]
/// reads it.
fn known_motion(case: &Case, generator: &str, named: bool) -> Option<KnownMotion> {
    use crate::periodic_pairs as pp;
    // a controlled step is not known before the run
    if crate::timectl::requested(case) || get_f(case, "solver.max_courant") != 0.0 {
        return None;
    }
    let period = if generator == PLANAR_GENERATOR {
        get_f(case, "mesh.lx")
    } else if generator != SECTOR_GENERATOR {
        return None;
    } else if named {
        let pair = pp::names(case)
            .iter()
            .map(|n| format!("{}.{n}", pp::TABLE))
            .find(|n| get_s(case, &format!("{n}.type")) == "rotational")?;
        get_f(case, &format!("{pair}.angle")).to_radians().abs()
    } else {
        get_f(case, "mesh.sector_angle").to_radians()
    };
    if !(period.is_finite() && period > 0.0) {
        return None;
    }
    let constant = |key: String| -> (String, TimeFn<f64>) {
        let speed = get_f(case, &key);
        (key, Box::new(move |t| speed * t))
    };
    let motion = get_s(case, MOTION);
    let (key, turned) = if generator == PLANAR_GENERATOR {
        constant(format!("{PLANAR}.slide_velocity"))
    } else if motion.is_empty() {
        constant("mesh.sliding.angular_velocity".into())
    } else {
        crate::motions::prescribed_angle(case, &motion)?
    };
    Some(KnownMotion { key, turned, period })
}

impl KnownMotion {
    /// The first of the `steps` first steps of `dt` to `end` at which the run stops, and whether they reach `end`.
    fn stop(&self, dt: f64, end: f64, steps: usize) -> (Option<Stop>, bool) {
        let (mut t, mut image) = (0.0, 0);
        for step in 1..=steps {
            if t >= end - 1e-12 {
                return (None, true);
            }
            let (d, last) = super::fixed_step(t, dt, end);
            let (from, to) = (t, t + d);
            t = to;
            let x = (self.turned)(t);
            let why = match reduced_either_way(x, self.period) {
                Err(_) => format!("the rotor's position at t = {t} s is {x}: it must be finite"),
                Ok((k, _)) if (k - image).abs() > 1 => format!("the step of {d} s to t = {t} s moves the rotor over {} periods of {}; a periodic rotor moves over at most one in a step (ADR 0634, ADR 1398): choose a smaller solver.dt or a slower motion", (k - image).abs(), self.period),
                Ok((k, _)) => {
                    image = k;
                    if last {
                        return (None, true);
                    }
                    continue;
                }
            };
            return (Some(Stop { step, from, to, why }), false);
        }
        (None, t >= end - 1e-12)
    }
}

/// `x > 0` rounded down to four significant digits.
fn rounded_down(x: f64) -> f64 {
    let unit = 10f64.powi(3 - x.log10().floor() as i32);
    (x * unit).floor() / unit
}

/// A periodic rotor moves over at most one period in a step (ADR 0634 R2, ADR 1398 D2). Where the motion is known before the
/// run, a case whose first step goes further is refused at the key that gives the motion (F-1327, ADR 1398 amendment 7): it can
/// make no step at all. For the later steps see [`late_stop`].
fn check_images(case: &Case, generator: &str, named: bool) -> Vec<Diagnostic> {
    let Some(m) = known_motion(case, generator, named) else {
        return Vec::new();
    };
    let (dt, end) = (get_f(case, "solver.dt"), get_f(case, "solver.end_time"));
    let stop = m.stop(dt, end, 1).0;
    stop.map(|s| at(&m.key, s.why)).into_iter().collect()
}

/// The key of the motion with which the run of `case` stops at one of its first [`IMAGE_STEPS`] steps but not at the first, and
/// what to say about it (ADR 1398 amendments 5 and 7, the warning `SV307`).
pub(crate) fn late_stop(case: &Case) -> Option<(String, String)> {
    if !present(case) {
        return None;
    }
    let named = named(case).is_some();
    let m = known_motion(case, &pair_generator(case, named), named)?;
    let (dt, end) = (get_f(case, "solver.dt"), get_f(case, "solver.end_time"));
    let s = m.stop(dt, end, IMAGE_STEPS).0.filter(|s| s.step > 1)?;
    let mut fix = format!("set solver.end_time to {} or less", rounded_down(s.from));
    // a step that keeps this place, and is then tried on the whole run
    let way = ((m.turned)(s.to) - (m.turned)(s.from)).abs();
    let smaller = rounded_down((s.to - s.from) * m.period / way);
    if way.is_finite() && smaller > 0.0 && matches!(m.stop(smaller, end, IMAGE_STEPS), (None, true)) {
        fix += &format!(", or solver.dt to {smaller}");
    }
    let what = format!(
        "the run would stop at step {}, at t = {} s: {}. To avoid it, {fix}",
        s.step, s.to, s.why
    );
    Some((m.key, what))
}

/// `solver.time_scheme = "bdf2"` with what is not checked with it (F-1047, ADR 1286, ADR 1308 D2); the registry condition
/// `sl_time_scheme` says the same. The step doubling, the adaptive corrector count and the fractional step are refused at
/// their own keys with every scheme.
fn check_bdf2(case: &Case) -> Option<Diagnostic> {
    // the registry's conditions cannot follow the name of the pair's motion, so any motion's expression counts (D3)
    let by_expression = !get_s(case, MOTION).is_empty()
        && crate::motions::names(case, crate::motions::MOTIONS)
            .iter()
            .any(|n| !get_s(case, &format!("{}.{n}.angle_expression", crate::motions::MOTIONS)).is_empty());
    let unchecked = [
        (is_planar(case), "the planar slider"),
        (sliding_deforming::present(case), "[dynamic_mesh.wall_displacement]"),
        (
            !crate::motions::strings(case, &format!("{PRESSURE}.turning_walls")).is_empty(),
            "mesh.sliding.pressure.turning_walls",
        ),
        (radial_inlet(case).is_some(), "[mesh.sliding.radial_inlet]"),
        (
            super::get_b(case, "solver.consistent_correctors.enabled"),
            "solver.consistent_correctors",
        ),
        (by_expression, "a motion with an angle_expression"),
    ];
    let (_, what) = unchecked.iter().find(|x| x.0)?;
    Some(at(
        "solver.time_scheme",
        format!("solver.time_scheme = \"bdf2\" together with {what} is not available with [mesh.sliding] (ADR 1286); use time_scheme = \"euler\" or remove that setting"),
    ))
}

/// Path of the key that keeps the interface flux of a rotor at rest (F-1257, ADR 1327).
const KEEP_INTERFACE_FLUX: &str = "mesh.sliding.keep_interface_flux";

/// `keep_interface_flux = true` with what ADR 1292 D4 refuses (ADR 1327 D2), each at the key; the registry condition
/// `sl_keep_interface_flux` says the same.
fn check_keep_interface_flux(case: &Case) -> Vec<Diagnostic> {
    if !super::get_b(case, KEEP_INTERFACE_FLUX) {
        return Vec::new();
    }
    [
        (is_planar(case), "the planar slider (mesh.generator = \"box_2d\")"),
        (
            super::get_b(case, "solver.rhie_chow.step_consistent"),
            "solver.rhie_chow.step_consistent = true",
        ),
        (
            get_s(case, "solver.time_advance") == "fractional_step",
            "solver.time_advance = \"fractional_step\"",
        ),
    ]
    .into_iter()
    .filter(|x| x.0)
    .map(|(_, what)| {
        at(
            KEEP_INTERFACE_FLUX,
            format!("keep_interface_flux = true together with {what} is not available (ADR 1292); remove keep_interface_flux or that setting"),
        )
    })
    .collect()
}

/// Path of the key that carries the interface defect over the turning steps (F-1289, ADR 1356).
const CARRY_INTERFACE_DEFECT: &str = "mesh.sliding.carry_interface_defect";

/// `carry_interface_defect = true` with what ADR 1340 D7 refuses (ADR 1356 D2), each at the key; the registry condition
/// `sl_carry_interface_defect` says the same. A run with deforming walls never reaches the library's switch.
fn check_carry_interface_defect(case: &Case) -> Vec<Diagnostic> {
    if !super::get_b(case, CARRY_INTERFACE_DEFECT) {
        return Vec::new();
    }
    [
        (is_planar(case), "the planar slider (mesh.generator = \"box_2d\")"),
        (
            sliding_deforming::present(case),
            "deforming rotor walls ([dynamic_mesh.wall_displacement])",
        ),
        (
            super::get_b(case, "solver.rhie_chow.step_consistent"),
            "solver.rhie_chow.step_consistent = true",
        ),
        (
            get_s(case, "solver.time_advance") == "fractional_step",
            "solver.time_advance = \"fractional_step\"",
        ),
    ]
    .into_iter()
    .filter(|x| x.0)
    .map(|(_, what)| {
        at(
            CARRY_INTERFACE_DEFECT,
            format!("carry_interface_defect = true together with {what} is not available (ADR 1340); remove carry_interface_defect or that setting"),
        )
    })
    .collect()
}

/// Path of the list of rotor walls at rest beside turning ones (F-1049, ADR 1571).
const RESTING_WALLS: &str = "mesh.sliding.resting_walls";

/// `resting_walls` with what it contradicts or does not cover (ADR 1571), each at the key; the registry condition
/// `sl_resting_walls` says the same but for `force_patches`. The names are checked against the mesh in [`new_sliding`].
fn check_resting_walls(case: &Case) -> Vec<Diagnostic> {
    let names = crate::motions::strings(case, RESTING_WALLS);
    if names.is_empty() {
        return Vec::new();
    }
    let motion = get_s(case, MOTION);
    let loads = if motion.is_empty() {
        Vec::new()
    } else {
        crate::motions::strings(case, &format!("{}.{motion}.force_patches", crate::motions::MOTIONS))
    };
    let list = names.join(", ");
    let mut out: Vec<Diagnostic> = [
        (
            get_s(case, "mesh.sliding.rotor_walls") == "rest",
            "rotor_walls = \"rest\", which holds every rotor wall at rest",
        ),
        (is_planar(case), "the planar slider (mesh.generator = \"box_2d\")"),
        (
            sliding_deforming::present(case),
            "deforming rotor walls ([dynamic_mesh.wall_displacement])",
        ),
    ]
    .into_iter()
    .filter(|x| x.0)
    .map(|(_, what)| {
        at(
            RESTING_WALLS,
            format!("resting_walls ({list}) together with {what} is not available (ADR 1571); remove resting_walls or change that setting"),
        )
    })
    .collect();
    out.extend(names.iter().filter(|n| loads.contains(n)).map(|n| {
        at(
            RESTING_WALLS,
            format!("resting wall '{n}' is in force_patches of the motion '{motion}': a wall at rest does not load it (ADR 1571)"),
        )
    }));
    out
}

/// The resting walls, taken out of `walls`, the no-slip walls with rotor faces.
fn take_resting_walls(
    case: &Case,
    mesh0: &rcfd_mesh::Mesh,
    is_rotor_face: &dyn Fn(usize) -> bool,
    walls: &mut Vec<String>,
) -> Result<Vec<String>, Vec<Diagnostic>> {
    let names = crate::motions::strings(case, RESTING_WALLS);
    let errs: Vec<Diagnostic> = names
        .iter()
        .filter(|n| !walls.contains(n))
        .map(|n| {
            let why = match mesh0.patch(n) {
                None => "is not a patch of the mesh",
                Some(p) if !p.faces().any(is_rotor_face) => {
                    "holds no rotor faces (a stator wall is at rest without the key)"
                }
                Some(_) => "is not a no-slip wall (velocity = \"fixed\" with value 0)",
            };
            at(RESTING_WALLS, format!("resting wall '{n}' {why} (ADR 1571)"))
        })
        .collect();
    if !errs.is_empty() {
        return Err(errs);
    }
    walls.retain(|w| !names.contains(w));
    Ok(names)
}

/// Path of the key that makes a sliding sector equal the full annulus (F-1293, ADR 1357).
const SECTOR_AS_ANNULUS: &str = "mesh.sliding.sector_as_annulus";

/// Whether the case asks for a sector that equals the full annulus.
pub(super) fn sector_as_annulus(case: &Case) -> bool {
    super::get_b(case, SECTOR_AS_ANNULUS)
}

/// `sector_as_annulus = true` where it does not apply or cannot hold (ADR 1357 D2, D4), each at the key; the registry condition
/// `sl_sector_as_annulus` says the same.
fn check_sector_as_annulus(case: &Case, sector: bool) -> Vec<Diagnostic> {
    if !sector_as_annulus(case) {
        return Vec::new();
    }
    let on = |path: &str| super::get_b(case, path);
    [
        (!sector, "a pair that is not a sector"),
        (
            !crate::turb::implicit_partner(case),
            "solver.periodic_partner = \"lagged\"",
        ),
        (
            on("solver.gradient_equations.momentum"),
            "solver.gradient_equations.momentum = true",
        ),
        (
            on("solver.gradient_equations.pressure"),
            "solver.gradient_equations.pressure = true",
        ),
        (
            on("solver.consistent_correctors.enabled") && super::get_i(case, "solver.non_orthogonal_correctors") > 0,
            "solver.consistent_correctors and solver.non_orthogonal_correctors > 0",
        ),
        (
            get_s(case, "solver.time_advance") == "fractional_step",
            "solver.time_advance = \"fractional_step\"",
        ),
        (on(KEEP_INTERFACE_FLUX), "keep_interface_flux = true"),
        (on(CARRY_INTERFACE_DEFECT), "carry_interface_defect = true"),
    ]
    .into_iter()
    .filter(|x| x.0)
    .map(|(_, what)| {
        at(
            SECTOR_AS_ANNULUS,
            format!("sector_as_annulus = true together with {what} is not available (ADR 1357); remove sector_as_annulus or change that setting"),
        )
    })
    .collect()
}

/// Whether the pitch of the sector pair takes the coordinate axes to coordinate axes: the scheme that limits each component of the
/// velocity by itself then turns with the sector (F-1322, ADR 1394 D4). The angle that a named pair leaves to the mesh counts as no.
fn pitch_keeps_axes(case: &Case) -> bool {
    use crate::periodic_pairs as pp;
    let right = |deg: f64| deg != 0.0 && (deg / 90.0 - (deg / 90.0).round()).abs() <= 1e-12;
    if named(case).is_none() {
        return right(get_f(case, "mesh.sector_angle"));
    }
    let p = |n: &str, f: &str| format!("{}.{n}.{f}", pp::TABLE);
    pp::names(case)
        .iter()
        .filter(|n| get_s(case, &p(n, "type")) == "rotational")
        .all(|n| {
            let axis = get_v(case, &p(n, "axis"), [0.0; 3]);
            right(get_f(case, &p(n, "angle"))) && axis.iter().filter(|x| **x != 0.0).count() == 1
        })
}

/// The settings of a case with `sector_as_annulus = true` that keep its sector from being the annulus (ADR 1357 D6): each path,
/// what the periodic faces do with it, the value (as TOML) that would keep the promise with the others that do, and the measured
/// difference (ADR 1357 W4).
pub(crate) fn sector_not_annulus(case: &Case) -> Vec<[&'static str; 4]> {
    if !present(case) || !sector_as_annulus(case) {
        return Vec::new();
    }
    let on = get_s(case, "solver.convection");
    let linear = ["upwind", "central", "blended", "linear_upwind", "quick"].contains(&on.as_str());
    let turned = !pitch_keeps_axes(case);
    let scheme = "it limits each component of the velocity by itself, which is not the same after a turn by this pitch, so the full \
                  annulus is not periodic by it either; a pitch of 90 degrees about a coordinate axis is";
    let sst = get_s(case, "turbulence.model") == "k_omega_sst";
    [
        (
            turned && !linear,
            [
                "solver.convection",
                scheme,
                "\"linear_upwind\" (or \"quick\", \"central\", \"upwind\", \"blended\")",
                "on a pitch of 60 degrees the sector is 3.8e-3 to 6.8e-3 of the rotor speed from the annulus, as far as the annulus is from itself",
            ],
        ),
        (
            turned && on == "linear_upwind" && get_s(case, "solver.linear_upwind_limiter") != "none",
            [
                "solver.linear_upwind_limiter",
                scheme,
                "\"none\"",
                "on a pitch of 60 degrees 1.0e-3 of the rotor speed, less than the annulus is from itself",
            ],
        ),
        (
            get_s(case, "solver.viscous_stress") == "full",
            [
                "solver.viscous_stress",
                "the full viscous stress is not the same on the periodic faces",
                "\"laplacian\"",
                "1.0e-2 of the rotor speed",
            ],
        ),
        (
            super::get_b(case, "solver.consistent_correctors.enabled"),
            [
                "solver.consistent_correctors.enabled",
                "the consistent correctors are not the same on the periodic faces",
                "false",
                "3.7e-5 of the rotor speed",
            ],
        ),
        (
            sst && get_s(case, crate::turb::PERIODIC_SEAM_KEY) != "pair",
            [
                crate::turb::PERIODIC_SEAM_KEY,
                "a periodic face takes the diffusivity of one side, an internal face the mean of both",
                "\"pair\"",
                "4.8e-5 of the rotor speed",
            ],
        ),
        (
            sst && super::get_b(case, "solver.gradient_equations.turbulence")
                && !matches!(get_s(case, "turbulence.convection").as_str(), "upwind" | "central" | "blended"),
            [
                "solver.gradient_equations.turbulence",
                "the periodic faces do not take the gradient options of k and omega, which act with this turbulence.convection",
                "false",
                "up to 3.8e-5 of the largest k",
            ],
        ),
    ]
    .into_iter()
    .filter(|x| x.0)
    .map(|x| x.1)
    .collect()
}

/// The turning walls that a case assigns to the solved motion `motion` by naming them in its `force_patches` (F-1224, ADR
/// 1263).
fn shaft_walls(case: &Case, motion: &str) -> Vec<String> {
    let loading = crate::motions::force_patches(case, motion);
    crate::motions::strings(case, &format!("{PRESSURE}.turning_walls"))
        .into_iter()
        .filter(|w| loading.contains(w))
        .collect()
}

/// The static checks of the walls on the shaft of `motion` (ADR 1263): no rate of their own, and the pair's axis.
fn check_shaft_walls(case: &Case, motion: &str, (origin, axis): ([f64; 3], [f64; 3])) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for w in shaft_walls(case, motion) {
        let p = |f: &str| format!("boundaries.{w}.{f}");
        let on = format!("the turning wall '{w}' is in motions.{motion}.force_patches");
        if get_f(case, &p("wall_rotation_rate")) != 0.0 {
            out.push(at(
                &p("wall_rotation_rate"),
                format!("{on} and turns at the motion's speed; remove wall_rotation_rate, or take the wall out of force_patches for a constant rate"),
            ));
        }
        let a = vec3::unit(get_v(case, &p("wall_rotation_axis"), [0.0, 0.0, 1.0]));
        let b = vec3::unit(axis);
        // the comparison of ADR 1241 of a motion's axis with its pair's
        if !(vec3::norm(vec3::cross(a, b)) <= 1e-12 && vec3::dot(a, b) > 0.0) {
            out.push(at(
                &p("wall_rotation_axis"),
                format!("{on}, whose axis is the sliding pair's, {axis:?}"),
            ));
        }
        let o = get_v(case, &p("wall_rotation_origin"), [0.0; 3]);
        if vec3::norm(vec3::cross(vec3::sub(o, origin), b)) > 1e-12 * (1.0 + vec3::norm(o)) {
            out.push(at(
                &p("wall_rotation_origin"),
                format!("{on}, whose axis is the sliding pair's, {axis:?} through {origin:?}"),
            ));
        }
    }
    out
}

/// The static checks of the planar pair (ADR 1035 G2p).
fn check_planar(case: &Case) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let why = "the planar periodic slider of [mesh.sliding] on box_2d (ADR 1035)";
    if !super::get_b(case, "mesh.periodic_x") {
        out.push(at(
            "mesh.periodic_x",
            format!("{why} needs periodic_x = true (the slide is along x, periodic in lx)"),
        ));
    }
    if super::get_b(case, "mesh.periodic_y") {
        out.push(at(
            "mesh.periodic_y",
            format!("{why} needs periodic_y = false (ymin and ymax are the channel's walls)"),
        ));
    }
    if (get_f(case, "mesh.grading") - 1.0).abs() > 1e-12 {
        out.push(at(
            "mesh.grading",
            format!("{why} has uniform cells: grading must be 1"),
        ));
    }
    if super::get_i(case, "mesh.wall_layers") > 0 {
        out.push(at(
            "mesh.wall_layers",
            format!("{why} has uniform cells: no wall layers"),
        ));
    }
    let ny = super::get_i(case, "mesh.ny");
    if ny % 2 != 0 {
        out.push(at(
            "mesh.ny",
            format!("{why} cuts the channel at y = ly/2 into two halves of ny/2 rows: ny must be even (got {ny})"),
        ));
    }
    if get_f(case, "mesh.sliding.angular_velocity") != 0.0 {
        out.push(at(
            "mesh.sliding.angular_velocity",
            format!("{why} slides at [mesh.sliding.planar] slide_velocity; angular_velocity must be 0"),
        ));
    }
    if coincidences_present(case) {
        out.push(at(
            COINCIDENCES,
            format!("[mesh.sliding.coincidences] is not available for {why}; remove the table"),
        ));
    }
    out
}

/// The planar pair of `box_2d` (ADR 1035 G1p): the slider (the upper half, `nx` x `ny/2` cells) and the stator (the lower
/// half, `stator_nx` x `ny/2`), each periodic in `x` with the period `lx`, of the thickness `lx / nx` of `box_2d`.
fn planar_pair(case: &Case) -> Result<PeriodicSlidingInterface, Vec<Diagnostic>> {
    use rcfd_mesh::gen::{self, Grading};
    super::check_mesh_options(case, PLANAR_GENERATOR)?;
    let me = |e: rcfd_core::Error| diag("mesh", e.to_string());
    let nx = super::get_i(case, "mesh.nx") as usize;
    let half = super::get_i(case, "mesh.ny") as usize / 2;
    let ns = match super::get_i(case, &format!("{PLANAR}.stator_nx")) as usize {
        0 => nx,
        n => n,
    };
    let (lx, ly) = (get_f(case, "mesh.lx"), get_f(case, "mesh.ly"));
    let dz = lx / nx as f64;
    let ys_s = gen::axis_coords(half, 0.5 * ly, Grading::Uniform).map_err(me)?;
    let ys_r: Vec<f64> = ys_s.iter().map(|y| 0.5 * ly + y).collect();
    let block = |n: usize, ys: &[f64]| -> rcfd_core::Result<rcfd_mesh::Mesh> {
        let xs = gen::axis_coords(n, lx, Grading::Uniform)?;
        let mut m = gen::box_2d_coords(&xs, ys, dz)?;
        m.set_periodic("xmin", "xmax")?;
        m.set_periodic("xmax", "xmin")?;
        Ok(m)
    };
    let slider = block(nx, &ys_r).map_err(me)?;
    let stator = block(ns, &ys_s).map_err(me)?;
    PeriodicSlidingInterface::planar(slider, "ymin", stator, "ymax", [lx, 0.0, 0.0], 1e-8).map_err(me)
}

/// Whether the run of `case` builds the planar pair (F-1147, ADR 1048 P): `[mesh.sliding]` written on a `box_2d`
/// generator mesh, with or without `[mesh.sliding.planar]`, as `new_sliding` decides.
pub fn is_planar(case: &Case) -> bool {
    present(case) && get_s(case, "mesh.source") != "file" && get_s(case, "mesh.generator") == PLANAR_GENERATOR
}

/// The cells of the planar pair of `case` (ADR 1048 P): the slider's `nx` and the stator's `stator_nx` (0 = `nx`)
/// columns, `ny / 2` rows each, as `planar_pair` builds them. None for a case without the pair.
pub fn planar_cells(case: &Case) -> Option<u64> {
    if !is_planar(case) {
        return None;
    }
    let n = |p: &str| super::get_i(case, p).max(0) as u64;
    let nx = n("mesh.nx");
    let ns = match n(&format!("{PLANAR}.stator_nx")) {
        0 => nx,
        s => s,
    };
    Some(nx.saturating_add(ns).saturating_mul(n("mesh.ny") / 2))
}

/// The mesh the run of a planar case starts on (ADR 1048 P): the pair at offset 0 with the zone `rotor`, as
/// `new_sliding` builds it, without the solver.
pub fn planar_mesh(case: &Case) -> Result<rcfd_mesh::Mesh, Vec<Diagnostic>> {
    let errs = check(case);
    if !errs.is_empty() {
        return Err(errs);
    }
    let iface = planar_pair(case)?;
    let cur = with_zone_sector(iface.mesh_turned(0.0).map_err(|e| diag(TABLE, e.to_string()))?)
        .map_err(|e| diag(TABLE, e))?;
    Ok(cur.mesh)
}

/// ADR 0112's pre-flight on the direct interface faces of a planar joined mesh (ADR 1035 G1p).
fn planar_preflight(m: &PeriodicSlidingMesh) -> Result<f64, String> {
    // ADR 1398 D5: at an offset of rounding below a whole period every part of the interface is a wrap pair
    if m.report.join.interface_faces.is_empty() {
        return Ok(0.0);
    }
    let q = interface_non_orthogonality(
        &m.mesh,
        &m.report.join.interface_faces,
        CYLINDRICAL_INTERFACE_MAX_NON_ORTHOGONALITY_DEG,
    )
    .map_err(|e| e.to_string())?;
    if q.exceeds {
        return Err(format!(
            "{}; more rows (mesh.ny) or fewer columns size them",
            q.message()
        ));
    }
    Ok(q.worst_deg)
}

/// The pair of a sliding run and its current joined mesh: the full annulus (F-303) or the sector (F-711, ADR 0646 P1).
enum Pair {
    Annulus {
        iface: SlidingInterface,
        cur: SlidingMesh,
    },
    Sector {
        iface: PeriodicSlidingInterface,
        cur: PeriodicSlidingMesh,
    },
    /// The planar periodic slider (F-729, ADR 1035 P1p).
    Planar {
        iface: PeriodicSlidingInterface,
        cur: PeriodicSlidingMesh,
    },
}

/// The sliding loop of a case (D3).
#[allow(clippy::large_enum_variant)]
pub(crate) enum SlidingRun {
    /// The annulus and the sector: the join of the interface of F-1065 (ADR 1232) turned by the constant-speed source of
    /// `angular_velocity` or by the source of the motion `motion` names (F-1069, ADR 1241); the sector step coupled at
    /// node coincidences with F-730's key (ADR 0654 S1).
    Turning {
        join: SlidingJoin,
        source: Box<dyn MotionSource + Send + Sync>,
        /// The recorder of the run's motions (F-1072, ADR 1260); `None` without `motion`.
        history: Option<Recorder>,
        /// The sub-iteration of a solved motion's step (F-1067, ADR 1274); `None`: explicit.
        coupling: Option<RotationCoupling>,
    },
    /// The planar slider (F-729, ADR 1035): its pair, the current joined mesh, the slide and wall speeds and the walls.
    Planar {
        iface: PeriodicSlidingInterface,
        cur: PeriodicSlidingMesh,
        speed: f64,
        wall_speed: f64,
        walls: Vec<String>,
    },
    /// The annulus whose rotor walls also deform (F-1044, ADR 1294).
    Deforming(sliding_deforming::DeformingRun),
}

/// `m` with the cell zone `rotor` of the generator (D2).
pub(super) fn with_zone(mut m: SlidingMesh) -> Result<SlidingMesh, String> {
    let n = m.n_rotor_cells();
    m.mesh
        .add_cell_zone("rotor", (0..n).collect())
        .map_err(|e| e.to_string())?;
    Ok(m)
}

/// The periodic mesh `m` with the cell zone `rotor` (ADR 0646 P1).
fn with_zone_sector(mut m: PeriodicSlidingMesh) -> Result<PeriodicSlidingMesh, String> {
    let n = m.n_rotor_cells();
    m.mesh
        .add_cell_zone("rotor", (0..n).collect())
        .map_err(|e| e.to_string())?;
    Ok(m)
}

/// The named pair `name` of `mesh.interfaces` as a sliding interface (ADR 1114 D4): the mesh read without the join,
/// F-1030's refusals and pre-flight at angle 0, its split, and the rotor block about the entry's axis through its origin.
fn named_pair(case: &Case, name: &str) -> Result<SlidingInterface, Vec<Diagnostic>> {
    let (a, b, origin, axis) = named_blocks(case, name, false)?;
    let p = |f: &str| format!("{}.{name}.{f}", crate::mesh_interfaces::TABLE);
    SlidingInterface::cylindrical(
        a,
        &get_s(case, &p("rotor_patch")),
        b,
        &get_s(case, &p("stator_patch")),
        origin,
        axis,
        1e-8,
    )
    .map_err(|e| diag(&format!("{}.{name}", crate::mesh_interfaces::TABLE), e.to_string()))
}

/// The named sector pair `name` as a periodic sliding interface (F-1092, ADR 1231 D3): the blocks with their periodic
/// pairs, a rotational pair of one pitch in each, the rotor sector about the entry's axis through its origin.
fn named_sector_pair(case: &Case, name: &str) -> Result<PeriodicSlidingInterface, Vec<Diagnostic>> {
    let entry = format!("{}.{name}", crate::mesh_interfaces::TABLE);
    let p = |f: &str| format!("{entry}.{f}");
    let (a, b, origin, axis) = named_blocks(case, name, true)?;
    // D3 step 4: the angle in size of a pair whose partner is in the block; None if there is none
    let pitch = |m: &Mesh| {
        m.patches()
            .iter()
            .find(|q| q.rotation.is_some() && q.periodic_with.as_ref().is_some_and(|w| m.patch(w).is_some()))
            .and_then(|q| q.rotation)
            .map(|r| r.angle.abs())
    };
    let (pa, pb) = (pitch(&a), pitch(&b));
    let Some(angle) = pa.filter(|_| pa == pb) else {
        return Err(vec![at(
            &entry,
            format!("a sector interface pair needs a rotational periodic pair of mesh.periodic_pairs in each block, of one pitch: the rotor block has {pa:?} rad, the stator block {pb:?} rad"),
        )]);
    };
    PeriodicSlidingInterface::sector(
        a,
        &get_s(case, &p("rotor_patch")),
        b,
        &get_s(case, &p("stator_patch")),
        origin,
        axis,
        angle,
        1e-8,
    )
    .map_err(|e| diag(&entry, e.to_string()))
}

/// The rotor block, the stator block, the origin and the axis of a named pair.
type Blocks = (Mesh, Mesh, [f64; 3], [f64; 3]);

/// The rotor and stator blocks of the named pair `name`, its origin and axis (ADR 1114 D4 steps 1 to 3): the mesh read
/// without the join, F-1030's refusals and pre-flight at angle 0, its split. With `sector` (ADR 1231 D3) F-1030's checks
/// run on the mesh read without its periodic pairs, which F-1030's join refuses, and the blocks keep their pairs.
fn named_blocks(case: &Case, name: &str, sector: bool) -> Result<Blocks, Vec<Diagnostic>> {
    use crate::mesh_interfaces as mi;
    use crate::periodic_pairs as pp;
    let entry = format!("{}.{name}", mi::TABLE);
    let p = |f: &str| format!("{entry}.{f}");
    let mut bare = case.clone();
    bare.tree
        .remove_named(mi::TABLE, name)
        .map_err(|e| diag(mi::TABLE, e.to_string()))?;
    let raw = super::build_untransformed_mesh(&bare)?;
    if sector {
        let mut plain = bare.clone();
        for n in pp::names(case) {
            plain
                .tree
                .remove_named(pp::TABLE, &n)
                .map_err(|e| diag(pp::TABLE, e.to_string()))?;
        }
        mi::apply(case, super::build_untransformed_mesh(&plain)?)?;
    } else {
        mi::apply(case, raw.clone())?;
    }
    let mut rotor = vec![false; raw.n_cells()];
    for &c in raw
        .cell_zone(&get_s(case, &p("rotor_zone")))
        .map_or(&[][..], |z| &z.ids)
    {
        if let Some(r) = rotor.get_mut(c) {
            *r = true;
        }
    }
    let me = |e: rcfd_core::Error| diag(&entry, e.to_string());
    let a = split_block(&raw, &rotor, true, sector).map_err(me)?;
    let b = split_block(&raw, &rotor, false, sector).map_err(me)?;
    let origin = get_v(case, &p("origin"), [0.0; 3]);
    let axis = get_v(case, &p("axis"), [0.0, 0.0, 1.0]);
    Ok((a, b, origin, axis))
}

/// One block of F-1030's split (ADR 1111 D3 step 5): the cells with `rotor[c] == keep`, with their internal faces, points,
/// boundary faces by patch and cell zones in the mesh's order; no face zones; the periodic data only with `periodic`
/// (ADR 1231 D3 step 3).
// shortcut: a copy of mesh_interfaces::block (F-1030's file, not editable on this branch); call it once it is pub(crate)
fn split_block(mesh: &Mesh, rotor: &[bool], keep: bool, periodic: bool) -> rcfd_core::Result<Mesh> {
    let mut cell = vec![usize::MAX; rotor.len()];
    let mut n = 0;
    for (c, r) in rotor.iter().enumerate() {
        if *r == keep {
            cell[c] = n;
            n += 1;
        }
    }
    let (own, nei) = (mesh.owner(), mesh.neighbour());
    // after F-1030's shared-node check both cells of an internal face are in one block
    let mut faces: Vec<usize> = (0..nei.len()).filter(|&f| rotor[own[f]] == keep).collect();
    let n_internal = faces.len();
    let mut patches = Vec::new();
    for pt in mesh.patches() {
        let start = faces.len();
        faces.extend(pt.faces().filter(|&f| rotor[own[f]] == keep));
        if faces.len() > start {
            patches.push(Patch {
                name: pt.name.clone(),
                kind: pt.kind.clone(),
                start,
                size: faces.len() - start,
                periodic_with: pt.periodic_with.clone().filter(|_| periodic),
                rotation: pt.rotation.filter(|_| periodic),
            });
        }
    }
    let mut used = vec![false; mesh.n_points()];
    for &f in &faces {
        for &q in mesh.face_points(f) {
            used[q] = true;
        }
    }
    let mut point = vec![usize::MAX; used.len()];
    let mut points = Vec::new();
    for (q, u) in used.iter().enumerate() {
        if *u {
            point[q] = points.len();
            points.push(mesh.points()[q]);
        }
    }
    let mut face_offsets = vec![0];
    let mut face_points = Vec::new();
    for &f in &faces {
        face_points.extend(mesh.face_points(f).iter().map(|&q| point[q]));
        face_offsets.push(face_points.len());
    }
    let cell_zones = mesh
        .cell_zones()
        .iter()
        .filter_map(|z| {
            let ids: Vec<usize> = z.ids.iter().filter(|&&c| rotor[c] == keep).map(|&c| cell[c]).collect();
            (!ids.is_empty()).then(|| Zone {
                name: z.name.clone(),
                ids,
            })
        })
        .collect();
    Mesh::from_topology(MeshTopology {
        points,
        face_offsets,
        owner: faces.iter().map(|&f| cell[own[f]]).collect(),
        neighbour: faces[..n_internal].iter().map(|&f| cell[nei[f]]).collect(),
        face_points,
        patches,
        cell_zones,
        face_zones: vec![],
    })
}

/// The simulation of a case with `[mesh.sliding]` (D2, D4, D5).
pub(crate) fn new_sliding(case: &Case) -> Result<Simulation, Vec<Diagnostic>> {
    let errs = check(case);
    if !errs.is_empty() {
        return Err(errs);
    }
    if crate::mesh_transform::rotation(case).is_some() {
        return Err(vec![refused("mesh.transform", "a rotation of the mesh")]);
    }
    let me = |e: rcfd_core::Error| diag(TABLE, e.to_string());
    // ADR 1114 D2: the pair the mesh provides; a named pair takes the full annulus path
    let named = named(case);
    // ADR 1231 D2: a named pair declared a sector takes the sector path
    let named_sector = named.is_some() && declares_sector(case);
    let sector = (named.is_none() && get_s(case, "mesh.generator") == SECTOR_GENERATOR) || named_sector;
    let planar = named.is_none() && get_s(case, "mesh.generator") == PLANAR_GENERATOR;
    let mut pair = if let Some(n) = named.as_ref().filter(|_| named_sector) {
        // ADR 1231 D3: F-1030's checks and pre-flight at angle 0 ran in `named_blocks`
        let iface = named_sector_pair(case, n)?;
        let cur = with_zone_sector(iface.mesh_turned(0.0).map_err(me)?).map_err(|e| diag(TABLE, e))?;
        Pair::Sector { iface, cur }
    } else if planar {
        // F-729, ADR 1035 G1p: the planar pair at offset 0
        let iface = planar_pair(case)?;
        let cur = with_zone_sector(iface.mesh_turned(0.0).map_err(me)?).map_err(|e| diag(TABLE, e))?;
        planar_preflight(&cur).map_err(|e| diag("mesh.ny", e))?;
        Pair::Planar { iface, cur }
    } else if sector {
        // F-711, ADR 0646 P1: the sector pair at turned angle 0 (the frozen sector join of the generator)
        let iface = super::sliding_sector_pair(case)?;
        let mut cur = iface.mesh_turned(0.0).map_err(me)?;
        let faces = cur.report.join.interface_faces.clone();
        super::sector_interface_finish(&mut cur.mesh, iface.n_rotor_cells(), &faces)?;
        Pair::Sector { iface, cur }
    } else if let Some(n) = &named {
        // ADR 1114 D4: F-1030's checks and pre-flight at angle 0 ran in `named_pair`
        let iface = named_pair(case, n)?;
        let cur = with_zone(iface.mesh_at(0.0).map_err(me)?).map_err(|e| diag(TABLE, e))?;
        Pair::Annulus { iface, cur }
    } else {
        let (a, b) = super::sliding_blocks(case)?;
        let iface =
            SlidingInterface::cylindrical(a, "outer", b, "inner", [0.0; 3], [0.0, 0.0, 1.0], 1e-8).map_err(me)?;
        let cur = iface.mesh_at(0.0).map_err(me)?;
        let cur = with_zone(cur).map_err(|e| diag(TABLE, e))?;
        let q = interface_non_orthogonality(
            &cur.mesh,
            &cur.report.interface_faces,
            CYLINDRICAL_INTERFACE_MAX_NON_ORTHOGONALITY_DEG,
        )
        .map_err(me)?;
        if q.exceeds {
            return Err(diag(
                "mesh.r_interface",
                format!("{}; mesh.isotropic_interface = true sizes them", q.message()),
            ));
        }
        Pair::Annulus { iface, cur }
    };
    // F-1044, ADR 1294 D3: the run starts on the mesh with the displacement at t = 0
    let deforming = match &mut pair {
        Pair::Annulus { iface, cur } => sliding_deforming::start(case, iface, cur)?,
        _ => None,
    };
    let mesh0 = match &pair {
        Pair::Annulus { cur, .. } => &cur.mesh,
        Pair::Sector { cur, .. } => &cur.mesh,
        Pair::Planar { cur, .. } => &cur.mesh,
    };
    let is_rotor_face = |f: usize| match &pair {
        Pair::Annulus { cur, .. } => cur.is_rotor_face(f),
        Pair::Sector { cur, .. } => cur.is_rotor_face(f),
        Pair::Planar { cur, .. } => cur.is_rotor_face(f),
    };
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh0.clone())).map_err(|e| diag("mesh", e.to_string()))?);
    let mut sim = Simulation::from_geometry(case, geom)?;
    // F-1269, ADR 1311 D2: `solver.pressure_lag_check` on the sliding steps too (read-only)
    if let Some(s) = sim.pimple_solver_mut() {
        s.settings.moving_mesh_lag = s.settings.pressure_lag_check.is_some();
    }
    let sst = sliding_turb::accepts(case, &sim, planar);
    let mut bad: Vec<Diagnostic> = models_on(case, &sim)
        .into_iter()
        // F-1046, ADR 1273 D6: k-omega SST runs on the annulus and sector pairs
        .filter(|(path, _)| !(sst && *path == "turbulence.model"))
        .map(|(path, what)| refused(path, what))
        .collect();
    bad.extend(sliding_turb::check(case, radial_inlet(case).map(|_| INLET_PATCH)));
    if !bad.is_empty() {
        return Err(bad);
    }
    // the pair's axis (F-1065, ADR 1232: a named pair's entry, else +z through the origin; ADR 1262 D2)
    let (origin, axis) = pair_frame(case, named.as_ref());
    // D4: the patches with rotor faces (ADR 0646 D4s: a cyclic seam is no wall; on a sector a non-zero fixed value must be
    // axial, the only uniform vector periodic under the pitch rotation)
    let mut walls = Vec::new();
    let mut errs = Vec::new();
    let inlet = radial_inlet(case);
    for patch in mesh0.patches() {
        // ADR 1035 D4p: on the planar pair the empty front and back of the 2D channel are no walls
        if patch.kind == PatchKind::Cyclic
            || (planar && patch.kind == PatchKind::Empty)
            || !patch.faces().any(is_rotor_face)
        {
            continue;
        }
        let b = format!("boundaries.{}", patch.name);
        let kind = get_s(case, &format!("{b}.velocity"));
        let value = get_v(case, &format!("{b}.velocity_value"), [0.0; 3]);
        // ADR 1155 D2: the radial inlet is no rotor wall
        if inlet.is_some() && patch.name == INLET_PATCH {
            if kind != "fixed" {
                errs.push(at(
                    &format!("{b}.velocity"),
                    format!("velocity = \"{kind}\" on patch '{INLET_PATCH}' with [mesh.sliding.radial_inlet]: the radial inlet needs velocity = \"fixed\" (its value is replaced, ADR 1155)"),
                ));
            }
            continue;
        }
        match kind.as_str() {
            "fixed" if value == [0.0; 3] => walls.push(patch.name.clone()),
            "fixed" if sector && off_axis(value, axis) => {
                let axial = if axis[0] == 0.0 && axis[1] == 0.0 {
                    "[0, 0, w]".to_string()
                } else {
                    format!("a multiple of the pair's axis {axis:?}")
                };
                errs.push(at(
                    &format!("{b}.velocity_value"),
                    format!("velocity_value = {value:?} on patch '{}', which holds rotor faces of a sector, is not axial: a uniform value is periodic under the pitch rotation only along the axis (ADR 0646 D4s); use {axial} or a wall", patch.name),
                ));
            }
            "fixed" | "symmetry" | "zero_gradient" => {}
            other => errs.push(at(
                &format!("{b}.velocity"),
                format!("velocity = \"{other}\" on patch '{}', which holds rotor faces, is not available with [mesh.sliding] (fixed, symmetry and zero_gradient are; ADR 0637 D4)", patch.name),
            )),
        }
    }
    if !errs.is_empty() {
        return Err(errs);
    }
    let resting = take_resting_walls(case, mesh0, &is_rotor_face, &mut walls)?;
    let omega = if planar {
        get_f(case, &format!("{PLANAR}.slide_velocity"))
    } else {
        get_f(case, "mesh.sliding.angular_velocity")
    };
    let wall_omega = if get_s(case, "mesh.sliding.rotor_walls") == "rest" {
        0.0
    } else {
        omega
    };
    let coupled = sector && super::get_b(case, &format!("{COINCIDENCES}.coupled"));
    // ADR 1155 D3: the inlet on the start's velocity, and the start's flux rebuilt from it (as ADR 1123's SW starts)
    if let Some(v) = inlet {
        let s = sim.pimple_solver_mut().expect("a transient solver, checked above");
        let g = s.geom.clone();
        set_radial_inlet(&mut s.u, &g, INLET_PATCH, v).map_err(|e| diag(RADIAL_INLET, e))?;
        let (u, p) = (s.u.values.clone(), s.p.values.clone());
        s.reinitialise(u, p, None, 0.0)
            .map_err(|e| diag(RADIAL_INLET, e.to_string()))?;
    }
    // F-1199, ADR 1154 K: the conservative flux and the turning walls at rest of [mesh.sliding.pressure]
    let mut turning_walls = pressure_keys(case, &mut sim, mesh0, &is_rotor_face)?;
    // F-1224, ADR 1263: the walls on the shaft of the motion turn at its speed, the others at their own rate
    let shaft = shaft_walls(case, &get_s(case, MOTION));
    turning_walls.retain(|w| !shaft.contains(&w.0));
    let at_rest = get_s(case, "mesh.sliding.rotor_walls") == "rest";
    let (rho, nu) = (get_f(case, "physics.rho"), get_f(case, "physics.nu"));
    let pair = match pair {
        Pair::Annulus { iface, cur } => (SlidingPair::Annulus { iface, cur }, None),
        Pair::Sector { iface, cur } => {
            let pitch = iface.period();
            (SlidingPair::Sector { iface, cur, coupled }, Some(pitch))
        }
        Pair::Planar { iface, cur } => {
            sim.sliding = Some(SlidingRun::Planar {
                iface,
                cur,
                speed: omega,
                wall_speed: wall_omega,
                walls,
            });
            return Ok(sim);
        }
    };
    let (pair, pitch) = pair;
    let mut join = SlidingJoin::new(pair, walls.clone(), at_rest, rho, nu)
        .with_resting_walls(resting)
        .with_turning_walls(turning_walls)
        .with_shaft_walls(shaft.clone())
        // ADR 1155 D2: set again at the turned face centres in the join's step
        .with_radial_inlet(inlet.map(|v| (INLET_PATCH.to_string(), v)));
    if let Some(d) = deforming {
        let source = Prescribed::constant_speed(origin, axis, omega);
        sim.sliding = Some(SlidingRun::Deforming(d.run(join, source)?));
        return Ok(sim);
    }
    // F-1069, ADR 1241: the motion's source in place of the constant speed
    let motion = get_s(case, MOTION);
    let (mut history, mut coupling) = (None, None);
    let source: Box<dyn MotionSource + Send + Sync> = if motion.is_empty() {
        Box::new(Prescribed::constant_speed(origin, axis, omega))
    } else {
        let drive = crate::motions::drive(case, &motion, origin, axis, pitch)?;
        if !drive.force_patches.is_empty() {
            if let Some(p) = drive
                .force_patches
                .iter()
                .find(|p| !walls.contains(p) && !shaft.contains(p))
            {
                return Err(diag(
                    &format!("{}.{motion}.force_patches", crate::motions::MOTIONS),
                    format!(
                        "'{p}' is not a rotor wall of the sliding pair (the rotor walls: {}) nor a turning wall of [{PRESSURE}]",
                        walls.join(", ")
                    ),
                ));
            }
            join = join.with_load_patches(drive.force_patches);
        }
        if drive.initial_speed != 0.0 {
            // ADR 1233: the load of the start of the first step is read from the wall values
            let s = sim.pimple_solver_mut().expect("a transient solver, checked above");
            join.set_wall_speed(s, drive.initial_speed)
                .map_err(|e| diag(MOTION, e))?;
        }
        history = Some(drive.history);
        coupling = drive.coupling;
        drive.source
    };
    sim.sliding = Some(SlidingRun::Turning {
        join,
        source,
        history,
        coupling: None,
    });
    // F-1047, ADR 1308 D1: the key is the library's switch
    if get_s(case, "solver.time_scheme") == "bdf2" {
        sim.set_sliding_time_scheme(rcfd_fv::ddt::TimeScheme::Bdf2)
            .map_err(|e| diag("solver.time_scheme", e))?;
    }
    // F-1257, ADR 1327 D1: this key too
    if super::get_b(case, KEEP_INTERFACE_FLUX) {
        sim.set_sliding_keep_interface_flux(true)
            .map_err(|e| diag(KEEP_INTERFACE_FLUX, e))?;
    }
    // F-1289, ADR 1356 D1: and this one
    if super::get_b(case, CARRY_INTERFACE_DEFECT) {
        sim.set_sliding_carry_interface_defect(true)
            .map_err(|e| diag(CARRY_INTERFACE_DEFECT, e))?;
    }
    // F-1067, ADR 1314: the motion's implicit coupling
    if let Some(run) = sim.sliding.as_mut().filter(|_| coupling.is_some()) {
        run.set_coupling(coupling).map_err(|e| diag(MOTION, e))?;
    }
    // F-1293, ADR 1357 D1: the two opt-ins of ADR 1350
    if let Some(s) = sim.pimple_solver_mut().filter(|_| sector_as_annulus(case)) {
        s.settings.coupled_non_orth = true;
        s.settings.sliding_seam_ddt = true;
        // F-1322, ADR 1394 D3: and the schemes with a gradient
        s.settings.coupled_convection = true;
    }
    if sector_as_annulus(case) && crate::turb::is_sst(case) {
        if let Some(m) = sim.turbulence_model_mut() {
            m.set_option("periodic_scheme", "internal")
                .map_err(|e| diag(SECTOR_AS_ANNULUS, e))?;
        }
    }
    Ok(sim)
}

/// The settings and models of `sim` that the moving-mesh tables refuse and that are on, as (path, what) in the order of
/// ADR 0637 D5 (shared with `[mesh.overset]`, ADR 1163 D5).
pub(crate) fn models_on(case: &Case, sim: &Simulation) -> Vec<(&'static str, &'static str)> {
    let others: [(bool, &'static str, &'static str); 22] = [
        (
            !matches!(sim.engine, Engine::Transient(_)),
            "solver.algorithm",
            "this solver (constant-density piso / pimple is needed)",
        ),
        (sim.energy.is_some(), "energy.enabled", "the energy equation"),
        (sim.turb.is_some(), "turbulence.model", "a turbulence model"),
        (sim.scalars.is_some(), "scalars", "transported scalars or species"),
        (sim.chem.is_some(), "chemistry", "chemistry"),
        (sim.rheology.is_some(), "rheology", "a rheology law"),
        (sim.sources.is_some(), "sources", "sources"),
        (sim.zone_sources.is_some(), "zone_sources", "zone sources"),
        (sim.components.is_some(), "components", "lumped components"),
        (sim.radiation.is_some(), "radiation", "radiation"),
        (sim.cht.is_some(), "solids", "conjugate heat transfer"),
        (sim.electric.is_some(), "electric", "the electric potential"),
        (sim.phase.is_some(), "phase_change", "phase change"),
        (
            sim.particles.is_some() || sim.two_way.is_some(),
            "particles",
            "particles",
        ),
        (sim.mixing.is_some(), "mixing_plane", "a mixing plane"),
        (
            !sim.expr_bcs.is_empty(),
            "boundaries",
            "expression or user-function boundary values",
        ),
        (!sim.marangoni.is_empty(), "boundaries", "Marangoni walls"),
        (!sim.udfs.is_empty(), "udf", "user functions"),
        (sim.base_body.is_some(), "physics.body_force", "a body force"),
        (sim.catalogue.is_some(), "boundaries", "boundary-catalogue conditions"),
        (
            sim.timectl.as_ref().is_some_and(|c| c.ctl.settings.error_tol > 0.0),
            "solver.error_tolerance",
            "adaptive time-step control",
        ),
        (
            get_s(case, "solver.corrector_control") == "adaptive",
            "solver.corrector_control",
            "the adaptive corrector count",
        ),
    ];
    others.iter().filter(|o| o.0).map(|o| (o.1, o.2)).collect()
}

/// `[mesh.sliding.pressure]` (ADR 1154 K): sets the conservative flux on the solver and returns the turning walls.
#[allow(clippy::type_complexity)]
fn pressure_keys(
    case: &Case,
    sim: &mut Simulation,
    mesh0: &rcfd_mesh::Mesh,
    is_rotor_face: &dyn Fn(usize) -> bool,
) -> Result<Vec<(String, [f64; 3], [f64; 3], f64)>, Vec<Diagnostic>> {
    if !pressure_present(case) {
        return Ok(Vec::new());
    }
    if super::get_b(case, &format!("{PRESSURE}.conservative_non_orth_flux")) {
        let key = format!("{PRESSURE}.conservative_non_orth_flux");
        let s = sim
            .pimple_solver_mut()
            .ok_or_else(|| diag(&key, "needs the transient solver"))?;
        // ADR 1122 D1: the combinations the library refuses
        if s.settings.gradient_pressure.is_some()
            || s.settings.coupled_non_orth
            || s.settings.pressure_ic_fallback
            || s.settings.consistent_flags().enabled
            || s.immersed.is_some()
        {
            return Err(diag(&key, "the flux of the pressure equation last solved is not available with the gradient options of the pressure equation, the coupled non-orthogonal correction, the pressure fallback, the consistent correctors or an immersed body (ADR 1122 D1)"));
        }
        s.settings.conservative_non_orth_flux = true;
    }
    let key = format!("{PRESSURE}.turning_walls");
    let names: Vec<String> = case
        .tree
        .get(&key)
        .ok()
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();
    let mut out = Vec::new();
    for name in names {
        let b = format!("boundaries.{name}");
        let why = match mesh0.patch(&name) {
            None => Some("is not a patch of the mesh"),
            Some(p) if p.faces().any(is_rotor_face) => Some("holds rotor faces (it moves)"),
            Some(_) if get_s(case, &format!("{b}.velocity")) != "moving_wall" => {
                Some("needs velocity = \"moving_wall\"")
            }
            Some(_) if get_v(case, &format!("{b}.velocity_value"), [0.0; 3]) != [0.0; 3] => {
                Some("needs velocity_value = [0, 0, 0] (a pure turning)")
            }
            Some(_) => None,
        };
        if let Some(why) = why {
            return Err(diag(&key, format!("turning wall '{name}' {why} (ADR 1154)")));
        }
        out.push((
            name,
            get_v(case, &format!("{b}.wall_rotation_origin"), [0.0; 3]),
            get_v(case, &format!("{b}.wall_rotation_axis"), [0.0, 0.0, 1.0]),
            get_f(case, &format!("{b}.wall_rotation_rate")),
        ));
    }
    Ok(out)
}

/// What one step of the loop reports for the monitors (D3).
pub(crate) struct SlidingRecord {
    pub angle: f64,
    pub interface_flux: f64,
    pub gcl: f64,
    pub non_orthogonality: f64,
    /// The image of a sector rotor (ADR 0646 P1); `None` for the full annulus.
    pub image: Option<i64>,
    /// The remapped old flux's residual of a coupled sector step (ADR 0654 S3); `None` otherwise.
    pub flux_residual: Option<f64>,
    /// A step of the planar slider (ADR 1035 P1p): `angle` is then the turned offset (monitor `sliding_offset`).
    pub planar: bool,
}

/// The end of a moving step whose flow has diverged (F-1336, ADR 1410 D6): the run takes the geometry of the failed step, on
/// which the solver's fields stand, and the guard's record of it.
pub(super) fn diverged_step(s: &PimpleSolver, geom: &mut Arc<FvGeometry>) -> StepInfo {
    *geom = s.geom.clone();
    s.diverged.as_ref().expect("the caller has asked").info
}

impl SlidingRun {
    /// One step of the loop (D3): for the annulus and the sector the explicit step of the interface of F-1065 (ADR 1232),
    /// the joined mesh at the source's angle of the end of the step, the step data, the wall conditions of the rotor and
    /// `step_sliding` or `step_sliding_periodic`; for the planar slider its own loop.
    pub(crate) fn step(&mut self, s: &mut PimpleSolver, dt: f64) -> Result<(StepInfo, SlidingRecord), String> {
        let (join, source, history) = match self {
            SlidingRun::Turning {
                join,
                source,
                history,
                coupling,
            } => {
                if let (Some(c), Some(h)) = (coupling, history.as_mut()) {
                    let info = h.step_by(source.as_mut(), join, s, dt, |source, join, s, dt| {
                        step_implicit(source, join, s, dt, c).map(|r| r.flow)
                    })?;
                    return Self::turned(join, s, info);
                }
                (join, source, history)
            }
            SlidingRun::Planar {
                iface,
                cur,
                speed,
                wall_speed,
                walls,
            } => return Self::step_planar(iface, cur, (*speed, *wall_speed), walls, s, dt),
            SlidingRun::Deforming(run) => return run.step(s, dt),
        };
        let info = match history {
            None => step_explicit(source.as_mut(), join, s, dt)?,
            Some(h) => h.step(source.as_mut(), join, s, dt)?,
        };
        Self::turned(join, s, info)
    }

    /// The record of a step of the turning join.
    fn turned(join: &SlidingJoin, s: &PimpleSolver, info: StepInfo) -> Result<(StepInfo, SlidingRecord), String> {
        let rec = *join.record().ok_or("[mesh.sliding]: no step was built")?;
        let direct: f64 = join.interface_faces().iter().map(|&f| s.phi[f]).sum();
        let interface_flux = match join.wrap_pairs() {
            None => direct,
            Some(w) => direct + w.iter().map(|&(a, _)| s.phi[a]).sum::<f64>(),
        };
        Ok((
            info,
            SlidingRecord {
                angle: rec.angle,
                interface_flux,
                gcl: rec.gcl,
                non_orthogonality: rec.non_orthogonality,
                image: join.image(),
                flux_residual: rec.flux_residual,
                planar: false,
            },
        ))
    }

    /// One step of ADR 0634's turned loop on the planar pair (ADR 1035 P1p, P2p): the joined mesh at the turned offset of
    /// the end of the step (any number of periods, `mesh_turned`), the step data, the wall conditions of the slider in its
    /// image, `step_sliding_periodic`.
    fn step_planar(
        iface: &PeriodicSlidingInterface,
        cur: &mut PeriodicSlidingMesh,
        (speed, wall_speed): (f64, f64),
        walls: &[String],
        s: &mut PimpleSolver,
        dt: f64,
    ) -> Result<(StepInfo, SlidingRecord), String> {
        s.undiverged()?;
        let turned = speed * (s.time + dt);
        let new = iface.mesh_turned(turned).map_err(|e| e.to_string())?;
        let new = with_zone_sector(new)?;
        let worst =
            planar_preflight(&new).map_err(|e| format!("[mesh.sliding] at the slide offset {turned} m: {e}"))?;
        let st = periodic_sliding_step(&s.geom, cur, &new, &s.phi, &s.u.values, dt)?;
        let gcl = st.gcl_residual;
        let g = s.geom.clone();
        let dpdn = if walls.is_empty() {
            Vec::new()
        } else {
            planar_slider_wall_conditions(&mut s.u, &st, &g, &new, walls, wall_speed, dt)?
        };
        let info = s.step_sliding_periodic(dt, st, dpdn)?;
        s.undiverged()?;
        *cur = new;
        let direct: f64 = cur.report.join.interface_faces.iter().map(|&f| s.phi[f]).sum();
        let wrap: f64 = cur.report.wrap_pairs.iter().map(|&(a, _)| s.phi[a]).sum();
        Ok((
            info,
            SlidingRecord {
                angle: turned,
                interface_flux: direct + wrap,
                gcl,
                non_orthogonality: worst,
                image: Some(cur.image),
                flux_residual: None,
                planar: true,
            },
        ))
    }

    /// Sub-iterate the steps of a solved motion (F-1067, ADR 1274), or step explicitly again with `None`.
    pub(crate) fn set_coupling(&mut self, new: Option<RotationCoupling>) -> Result<(), String> {
        match self {
            SlidingRun::Turning { source, coupling, .. } if source.system().is_some() => {
                if let Some(c) = &new {
                    c.validate()?;
                }
                *coupling = new;
                Ok(())
            }
            _ => Err("rotation coupling: [mesh.sliding] has no solved motion to couple".into()),
        }
    }

    /// Whether the steps of a solved motion are sub-iterated.
    pub(crate) fn is_coupled(&self) -> bool {
        matches!(self, SlidingRun::Turning { coupling: Some(_), .. })
    }

    /// Step the turning join with BDF2, or with implicit Euler again (F-1047, ADR 1286).
    pub(crate) fn set_bdf2(&mut self, on: bool) -> Result<(), String> {
        match self {
            SlidingRun::Turning { join, .. } => join.set_bdf2(on),
            SlidingRun::Planar { .. } if on => {
                Err("BDF2 on the sliding mesh is not available with the planar slider".into())
            }
            SlidingRun::Deforming(_) if on => {
                Err("BDF2 on the sliding mesh is not available with deforming rotor walls".into())
            }
            SlidingRun::Planar { .. } | SlidingRun::Deforming(_) => Ok(()),
        }
    }

    /// Keep the interface flux on the steps at rest, or not again (F-1251, ADR 1292).
    pub(crate) fn set_keep_interface_flux(&mut self, on: bool) -> Result<(), String> {
        match self {
            SlidingRun::Turning { join, .. } => join.set_keep_interface_flux(on),
            SlidingRun::Planar { .. } if on => {
                return Err("keeping the interface flux is not available with the planar slider".into())
            }
            // deforming walls: the step at rest is the deforming-mesh step, which keeps the flux already (ADR 1292 D4)
            SlidingRun::Planar { .. } | SlidingRun::Deforming(_) => {}
        }
        Ok(())
    }

    /// The smoothing of deforming rotor walls by the switch of `Simulation::set_independent_of_numbering` (F-1309, ADR 1409);
    /// nothing is smoothed in the other runs. The error is what stops it.
    pub(crate) fn set_independent_smoothing(&mut self, on: bool) -> Result<(), String> {
        match self {
            SlidingRun::Deforming(run) => run.set_independent_smoothing(on),
            SlidingRun::Turning { .. } | SlidingRun::Planar { .. } => Ok(()),
        }
    }

    /// Carry the interface defect over the turning steps, or not again (F-1258, ADR 1340).
    pub(crate) fn set_carry_interface_defect(&mut self, on: bool) -> Result<(), String> {
        let what = match self {
            SlidingRun::Turning { join, .. } => {
                join.set_carry_interface_defect(on);
                return Ok(());
            }
            SlidingRun::Planar { .. } => "the planar slider",
            SlidingRun::Deforming(_) => "deforming rotor walls",
        };
        if on {
            return Err(format!("carrying the interface defect is not available with {what}"));
        }
        Ok(())
    }

    /// The recorder of the run's motions; `None` without a motion.
    pub(crate) fn history(&self) -> Option<&Recorder> {
        match self {
            SlidingRun::Turning { history, .. } => history.as_ref(),
            SlidingRun::Planar { .. } | SlidingRun::Deforming(_) => None,
        }
    }

    /// Interface faces of the current joined mesh (the direct faces of a sector).
    pub(crate) fn interface_faces(&self) -> &[usize] {
        match self {
            SlidingRun::Turning { join, .. } => join.interface_faces(),
            SlidingRun::Planar { cur, .. } => &cur.report.join.interface_faces,
            SlidingRun::Deforming(run) => run.interface_faces(),
        }
    }

    /// The wrap pairs of the current joined mesh of a sector (ADR 0646 P1); `None` for the full annulus.
    pub(crate) fn wrap_pairs(&self) -> Option<&[(usize, usize)]> {
        match self {
            SlidingRun::Turning { join, .. } => join.wrap_pairs(),
            SlidingRun::Planar { cur, .. } => Some(&cur.report.wrap_pairs),
            SlidingRun::Deforming(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::off_axis;

    /// ADR 1262 U1: the axial test of a sector's fixed velocity, exact about z and by 1e-6 about another axis.
    #[test]
    fn u1_axial_velocity_about_the_pair_axis() {
        let (s, c) = 30f64.to_radians().sin_cos();
        let a = [0.0, -s, c];
        for z in [[0.0, 0.0, 1.0], [0.0, 0.0, -1.0]] {
            assert!(!off_axis([0.0, 0.0, 5.0], z));
            assert!(off_axis([1e-12, 0.0, 5.0], z));
        }
        assert!(!off_axis(a.map(|x| 2.0 * x), a));
        assert!(!off_axis(a.map(|x| (2e7 * x).round() / 1e7), a));
        assert!(off_axis([0.0, 0.0, 2.0], a));
    }
}
