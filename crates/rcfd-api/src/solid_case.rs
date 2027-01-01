//! A solid case file of its own (F-386, ADR 0438; stub ADR 0287) and the library entry that runs it.
//!
//! A TOML file describes a linear solid model of `rcfd-fem`: the mesh (the box generator of `rcfd_fem::builders` or a Gmsh
//! `.msh` file read by `rcfd_io::gmsh`), node sets selected by a box, materials, displacement constraints and loads on named
//! sets, a static or modal analysis, the linear solver and the outputs. [`run_solid_case_file`] reads, builds and runs it and
//! writes the `.vtu` (`rcfd_post::solid_output::write_solid_vtu`; for a modal analysis [`modal_vtu_string`]) and a JSON
//! report (displacement and stress extremes, reactions per constraint, frequencies, solver statistics).
//!
//! The file has its own schema ([`schema`]), separate from the flow case schema: nothing here changes a flow case, its schema,
//! its hashes, the CLI or the MCP tool list. Every problem is a [`Diagnostic`] with the dotted key and, where the key or its
//! table is in the file, the line, all problems of a file returned together (as the flow reader, `crate::case`).
//!
//! Named tables (`[constraints.<name>]`, ...) are processed in ascending order of their names. The format is documented in
//! `docs/solid-case-file.md`.
//!
//! Two opt-in tables of F-616 (ADR 0785), run by [`run_solid_case_any`]: `[superelements.<name>]` attaches reduced part
//! files of ADR 0469 to the model at node sets (`rcfd_fem::cms::superelement`, ADR 0536) for the static solve and the modal
//! analysis; `[reduction]` reduces the model to a part file instead of solving it, with the interface enrichment of ADR
//! 0532 by its key `interface_enrichment`, the cutoff and the load's residual vector of ADR 0474 by `cutoff` and
//! `residual_vectors`, and the load patterns of ADR 0511 by `load_patterns` (F-889, ADR 0797). A case without them takes the
//! paths it took before, bit for bit.
//!
//! F-593 (ADR 0852): the mesh source `generator = "fan_blade"` (`fan`, `blade`, `divisions`: blade `blade` of a fan design by
//! `rcfd_fem::builders::computer_fan_blade_tet10`) and the load `kind = "centrifugal"` (`axis`, `origin`, `speed` in rad/s).
//!
//! F-403 (ADR 0863): three analyses built on a pre-stress, each an optional table checked against a schema of its own
//! ([`intermediate_schema`]; [`schema`] is unchanged) and run by [`run_solid_case_any`]: `[buckling]` (linear buckling of
//! the case's static load, ADR 0390), `[prestressed_modal]` (the modes about that load's pre-stress, ADR 0390) and
//! `[rotating]` (the modes of the part spinning at each speed of a list and its Campbell table, ADR 0403).
//!
//! F-621 (ADR 0864): the material `kind = "hyperelastic"` (`energy` neo_hookean or mooney_rivlin, `mu`, `kappa`, `c10`,
//! `c01`) and its block formulation `formulation = "bbar"`. Every analysis of the file takes it as its small-strain tangent
//! (the linearised material of ADR 0555 D1). F-1010 (ADR 1066): the elastic kind takes `formulation = "bbar"` too.
//!
//! F-435 part 1 (ADR 0869): `[orthotropic_materials.<name>]` (an orthotropic material with fixed axes, ADR 0452),
//! `[direct_harmonic]` (the direct harmonic solve with a loss factor, ADR 0448) and `[radiated_sound]` (its equivalent
//! radiated power, ADR 0468), checked by [`intermediate_schema`] and run by [`run_solid_case_any`].
//!
//! F-435 part 2 (ADR 0872): `[viscoelastic_materials.<name>]` and `[creep_materials.<name>]` on `[time_stepping]` (the
//! quasi-static time-stepping driver, ADR 0489), `[fatigue]` (a mean and an alternating case, ADR 0449), the option
//! `coriolis` of `[rotating]` (the split modes, ADR 0472) and `[random_vibration]` (ADR 0477). F-533 (ADR 1271):
//! `fatigue.fields` writes the life, damage rate and safety factor at the nodes into the `.vtu`. F-565 (ADR 1278): the
//! tables and the correlated patterns of `[random_vibration]`, and `[analysis] type = "random"` beside it. F-605 (ADR 1537):
//! `[fatigue]` with `method`, the spectral damage rate and life of the stress of `[random_vibration]`.
//!
//! F-1028 (ADR 0949): `node_sets.<name>.by` selects a node set by `box` (the default, `box_min` and `box_max`),
//! `cylinder` (`origin`, `axis`, `radius`, `axial`), `radius_band` (`origin`, `axis`, `r_min`, `r_max`) or `surface` (the
//! nodes of the faces of a surface set of the mesh). A set without `by` takes the box code as before.
//!
//! F-1142 (ADR 1002): `[nonlinear]` with `study = "transient"` runs the nonlinear transient integrator of ADR 0479 with the
//! step of `step` (`method` or `energy_momentum`, ADR 0514), `time_step` and a start `initial` (`undeformed` or the
//! `steady_spin` of ADR 0479 D5 with `spin_speed`, `spin_origin` and `initial_velocity`), by [`run_nl_transient`]. A case
//! without these keys takes the path it took before.
//!
//! F-1121 (ADR 1280): `rigid_sets.<name>.element_set` makes an element set rigid, about `reference` or its centre of mass.
//!
//! F-1120 (ADR 1279): `mesh.excluded_sets` lists element sets left out of the model with the nodes only they use.
//!
//! F-1122 (ADR 1282): `[load_only.<name>]` with `element_set` makes an element set carry loads and mass but no stiffness
//! ([`load_only_schema`]).
//!
//! F-1040 (ADR 1288): `[shell_sections.<name>]` gives an element set of shells a thickness and a material or a layup, and
//! `constraints.<name>.rotations` holds the rotations of shell nodes ([`shell_sections_schema`]). F-1041 (ADR 1293): the
//! ply stresses and failure indices of a layup, `strengths` of a ply material and `loads.<name>.torque_free`.
//!
//! F-1619 (ADR 1700): `[loads.<name>] kind = "surface_force"` is a total force on a surface set, a uniform traction over its
//! area.
//!
//! F-1054 (ADR 1581): `[mode_stress]` writes the stress and strain of one mode at a stated amplitude, beside the mean state
//! ([`mode_stress_schema`]).
//!
//! F-1575 (ADR 1669): `[temperature]` is a temperature field as a load of the static analysis, given or from the case's own
//! steady heat solution, with tables of the materials over temperature ([`temperature_schema`]).
//!
//! F-1666 (ADR 1748): `[flat_faces.<name>]` keeps a face flat while it moves freely along a direction ([`flat_faces_schema`]).
//!
//! F-1640 (ADR 1721): a state of `[fatigue.states]` takes that field, with strengths over temperature ([`Strengths`]).
//!
//! F-1657 (ADR 1739): `[stress_error]` gives the likely error of the stress and judges the place of the largest one
//! ([`stress_error_schema`]).

use crate::case::{collect_errors, locate_line, Diagnostic};
use rcfd_core::cancel::point;
use rcfd_core::settings::{Schema, SettingsTree};
use rcfd_core::units::Dimension;
use rcfd_core::vec3::Vec3;
use rcfd_fem::buckling::{factors, BucklingOptions, BucklingResult};
use rcfd_fem::builders::{computer_fan_blade_tet10, hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::cms::superelement::{SuperModes, SuperStatic, SuperelementModel};
use rcfd_fem::cms::{reduce, CmsOptions, ReducedPart, MATCH_TOLERANCE};
use rcfd_fem::cyclic::{modal_analysis_harmonic, HarmonicModes};
use rcfd_fem::fatigue::{
    Equivalent, FatigueField, FatigueSpec, MeanStress, MeanStressCorrection, PointFatigue, SnCurve, StatesFatigue,
};
use rcfd_fem::geometric::{prestressed_modes, Prestress};
use rcfd_fem::gyro::{SectorSplitCampbell, SplitCampbell, SplitModes};
use rcfd_fem::harmonic::{HarmonicLoad, HarmonicOptions, HarmonicResponse, HarmonicSolver, ModalBasis, ModalDamping};
use rcfd_fem::harmonic_direct::{DirectHarmonic, DirectHarmonicOptions, LossFactor};
use rcfd_fem::hex20::upgrade_to_hex20_mapped;
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::mass::consistent;
use rcfd_fem::material::{HyperelasticEnergy, MaterialAxes, PronyTerm};
use rcfd_fem::modal::{modal_analysis, ModalOptions, ModalResult};
use rcfd_fem::mpc::modal_analysis_mpc;
use rcfd_fem::nl_incompatible::IncompatibleStabilisation;
use rcfd_fem::nonlinear::{self, solve_in_time, NewtonOptions, NonlinearResult, TimeHistory, TimeSteppingOptions};
use rcfd_fem::random::{Excitation, Quantity, RandomRequest, RandomResponse, RandomSolver, Spectrum};
use rcfd_fem::recover::{von_mises, IntegrationPointField};
use rcfd_fem::rotating::{CampbellTable, RotatingOptions, RotatingPart, RotatingSector};
use rcfd_fem::solve::{
    solve_static, solve_static_kept, solve_static_report, CgPreconditioner, DirectFactor, IcOrdering, KeptFactor,
    SolveReport, StaticOptions, StaticSolver,
};
use rcfd_fem::transient::{Integrator, LoadHistory, LoadTable, Method, TransientOptions};
use rcfd_fem::{
    BlockProperty, Constraint, ElasticSupport, ElementKind, FemError, LinearTerm, Load, Material, SolidFormulation,
    SolidMesh, SolidModel, SolidResult, SolverStats,
};
use rcfd_linalg::amg_elastic::ElasticAmgSettings;
use rcfd_linalg::eigen::{taking_at_floor, ResidualTest};
use rcfd_linalg::precond::IcOptions;
use rcfd_linalg::CsrMatrix;
use rcfd_mesh::fan_design::ComputerFan;
use rcfd_post::solid_acoustic::{equivalent_radiated_power, ErpReport, VibratingSurface};
use rcfd_post::solid_output::{own_nodes, own_points, own_values, solid_fields, vtk_cells, vtk_from_fem};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

mod nl_transient;
pub use nl_transient::{nl_transient_vtu_string, run_nl_transient, NlTransientRun, NlTransientSetup};
mod motion_reference;
mod speed_history;
mod stages;
pub(crate) use motion_reference::CP007;
pub use speed_history::{speed_history_loads, SpeedHistory};
pub mod cost;
mod excluded_sets;
mod fatigue_fields;
mod fatigue_states;
pub mod memory;
pub use fatigue_states::{FatigueState, SolvedState};
mod mass_props;
mod mode_stress;
pub use mass_props::{mass_properties_schema, MASS_PROPERTIES_FORMAT};
pub use mode_stress::{
    mode_stress_of, mode_stress_schema, ModeStressOutput, ModeStressSetup, MEANING as MODE_STRESS_MEANING,
};
mod nl_retry;
pub use nl_retry::increment_warnings;
mod load_only;
mod mesh_order;
mod random_fatigue;
pub use random_fatigue::{SpectralFatigue, SpectralMethod, SpectralPoint, SpectralStress};
mod random_keys;
pub use load_only::load_only_schema;
mod rigid_region;
mod shell_sections;
mod surface_force;
pub use shell_sections::shell_sections_schema;
mod mean_measure;
pub use mean_measure::{BothMeasures, Lower};
mod places;
pub use places::{Deciding, Places};
mod damage;
pub use damage::{damage_schema, DamageBlock, DamageResult, DamageSetup};
mod strength;
pub use strength::Strengths;
mod states_contact;
mod temperature;
pub use temperature::{temperature_schema, TemperatureSetup};
mod cut_out;
pub use cut_out::{cut_out_schema, CutOutSetup};
mod growth;
mod reshape;
pub use growth::{growth_schema, GrowthRun, GrowthSetup};
mod layout;
pub use layout::{layout_schema, LayoutRun, LayoutSetup};
/// F-1787 (ADR 1843): `[half_section]`.
mod half_section;
pub use half_section::half_section_schema;
mod bodies;
pub use bodies::{bodies_schema, BodiesSetup};
// F-1694 (ADR 1779)
mod fits;
pub use fits::JointFit;
mod by_material;
pub use by_material::{cell_labels, with_labels};
mod progress;
pub use progress::{watching, write_last_state, SolveLine};
mod place_gaps;
mod preloads;
pub use preloads::PreloadSetup;
mod stress_error;
pub use stress_error::{stress_error_schema, StressErrorSetup};
mod yield_verdict;
mod yielding;
pub use yielding::{yielding_schema, YieldingSetup};
mod checkpoint;
pub use checkpoint::{takes_checkpoint, with_checkpoint, Checkpoint};
mod flat_faces;
mod node_set_body;
mod solver;
// F-1679 (ADR 1763)
mod before;
pub use flat_faces::{flat_faces_schema, FlatFace};

/// Format name written into the report.
pub const REPORT_FORMAT: &str = "rcfd-solid-report/1";

/// A list of three lengths.
fn len3() -> Schema {
    Schema::list(Schema::float(0.0).dim(Dimension::LENGTH))
}

/// A scalar or a list that a file without it does not hold: neither its settings text nor its hash gains the default (ADR
/// 1307 D1).
fn opt_in(s: Schema) -> Schema {
    s.hash_omit_default().write_omit_default()
}

/// The table `mesh.fan` (F-593, ADR 0852 D1): the fields of `rcfd_mesh::fan_design::ComputerFan` as its serde form has
/// them, plain SI numbers and degrees, with the values of `ComputerFan::default()` shown as defaults. The values used are
/// those of the fan design's own reader (every field required but `deviation`); this mirror reports unknown keys and wrong
/// types with their dotted key.
fn fan_schema() -> Schema {
    let cf = ComputerFan::default();
    let num = |v: f64, d: &str| Schema::float(v).doc(d);
    let m = |v: f64, d: &str| Schema::float(v).unit("m").doc(d);
    let deg = |v: f64, d: &str| Schema::float(v).unit("deg").doc(d);
    let station = Schema::object()
        .doc("A spanwise control point")
        .field("span", num(0.0, "Span fraction (r - r_hub) / (r_tip - r_hub)"))
        .field("chord", m(0.0, "Chord"))
        .field("stagger_deg", deg(0.0, "Stagger from the axis"))
        .field("camber", num(0.0, "Maximum camber (chord fraction)"))
        .field("camber_pos", num(0.0, "Chordwise position of the maximum camber"))
        .field("thickness", num(0.0, "Maximum thickness (chord fraction)"))
        .field("sweep", m(0.0, "Axial shift of the leading edge"))
        .field("skew_deg", deg(0.0, "Circumferential position of the leading edge"));
    let hub = Schema::object()
        .doc("The motor hub")
        .field(
            "z_start",
            m(cf.hub.z_start, "Axial position of the hub's upstream face"),
        )
        .field("length", m(cf.hub.length, "Axial length of the hub"));
    let frame = Schema::object()
        .doc("The frame")
        .field("side", m(cf.frame.side, "Outer side of the square outline"))
        .field("depth", m(cf.frame.depth, "Axial depth"))
        .field(
            "inlet_bell_radius",
            m(cf.frame.inlet_bell_radius, "Radius of the inlet bell (0 = sharp)"),
        )
        .field(
            "n_struts",
            Schema::int(cf.frame.n_struts as i64).doc("Number of motor struts"),
        )
        .field(
            "strut_width",
            m(cf.frame.strut_width, "Circumferential width of a strut"),
        )
        .field("strut_depth", m(cf.frame.strut_depth, "Axial depth of a strut"));
    let blade = Schema::object()
        .doc("The manufacturing error of one blade")
        .field("stagger_deg", deg(0.0, "Stagger error of this blade"))
        .field("chord_rel", num(0.0, "Relative chord error"))
        .field("thickness_rel", num(0.0, "Relative error of the absolute thickness"))
        .field("mass_rel", num(0.0, "Relative mass error"))
        .field("roughness_ks", m(0.0, "Equivalent sand-grain roughness of this blade"));
    let deviation = Schema::object()
        .doc("Manufacturing errors of this specimen (absent: nominal)")
        .field("stagger_common_deg", deg(0.0, "Stagger error common to all blades"))
        .field("tip_gap_delta", m(0.0, "Error of the nominal tip gap"))
        .field(
            "eccentricity",
            m(0.0, "Offset of the rotation axis from the bore centre"),
        )
        .field("eccentricity_angle_deg", deg(0.0, "Direction of that offset"))
        .field(
            "blades",
            Schema::list(blade).doc("Per-blade errors (empty, or one per blade)"),
        )
        .optional();
    Schema::object()
        .doc(
            "generator = fan_blade: the fan design (rcfd_mesh::fan_design::ComputerFan, every field but deviation required); \
             absent: ComputerFan::default()",
        )
        .field("n_blades", Schema::int(cf.n_blades as i64).doc("Blade count"))
        .field("r_hub", m(cf.r_hub, "Hub (blade root) radius"))
        .field("r_tip", m(cf.r_tip, "Blade tip radius"))
        .field("tip_gap", m(cf.tip_gap, "Nominal radial tip gap"))
        .field("z_le_root", m(cf.z_le_root, "Axial position of the root leading edge"))
        .field(
            "family",
            Schema::enumeration("naca4", &["naca4", "circular_arc"]).doc("Section family"),
        )
        .field("stations", Schema::list(station).doc("Spanwise control points"))
        .field("hub", hub)
        .field("frame", frame)
        .field("density", Schema::float(cf.density).unit("kg/m^3").doc("Rotor material density"))
        .field("roughness_ks", m(cf.roughness_ks, "Equivalent sand-grain roughness of the blades"))
        .field("deviation", deviation)
        .optional()
}

/// The schema of a solid case file (ADR 0438 D1). Separate from `crate::schema::case_schema`.
pub fn schema() -> Schema {
    let mesh = Schema::object()
        .doc("The mesh: the box generator or a Gmsh .msh file")
        .field(
            "source",
            Schema::enumeration("generator", &["generator", "file"]).doc("Where the mesh comes from"),
        )
        .field(
            "generator",
            Schema::enumeration("box", &["box", "fan_blade"])
                .doc("The generator (source = generator): the box [origin, origin + lengths]"),
        )
        .field(
            "element",
            Schema::enumeration("hex8", &["hex8", "tet4", "tet10"])
                .doc("Element of the box: hex8 (hex_box), tet4 (tet_box, six per cell), tet10 (tet_box upgraded)"),
        )
        .field(
            "origin",
            len3().doc("Lowest corner of the box (3 lengths); empty = the origin"),
        )
        .field(
            "lengths",
            len3().doc("Edge lengths of the box (3 lengths, required for the generator)"),
        )
        .field(
            "divisions",
            Schema::list(Schema::int(1).range(1.0, 1.0e6))
                .doc("Cells along x, y, z (3 integers, required for the generator)"),
        )
        .field(
            "file",
            Schema::string("").doc("Gmsh .msh file (source = file), relative to the case file"),
        )
        .field(
            "quadratic",
            Schema::boolean(false).doc("source = file: upgrade a mesh of Tet4 to Tet10 by mid-edge nodes"),
        )
        .field("fan", fan_schema())
        .field(
            "blade",
            Schema::int(0)
                .at_least(0.0)
                .doc("generator = fan_blade: the blade index (below the fan's n_blades)"),
        );
    let node_set = Schema::object()
        .doc("A node set: the nodes p with box_min <= p <= box_max componentwise (inclusive)")
        .field("box_min", len3().doc("Lower corner of the selection box (3 lengths)"))
        .field("box_max", len3().doc("Upper corner of the selection box (3 lengths)"))
        // F-1028 (ADR 0949 D1): the selectors beside the box; every key optional, `by` absent is today's box.
        .field(
            "by",
            Schema::enumeration("box", &["box", "cylinder", "radius_band", "surface"])
                .doc("The selector: box (box_min, box_max), cylinder, radius_band or surface (ADR 0949)"),
        )
        .field(
            "origin",
            len3().doc("cylinder, radius_band: a point on the axis (3 lengths); empty = the origin"),
        )
        .field(
            "axis",
            Schema::list(Schema::float(0.0))
                .doc("cylinder, radius_band: the axis direction (3 numbers, not zero); empty = [0, 0, 1]"),
        )
        .field(
            "radius",
            Schema::float(0.0)
                .dim(Dimension::LENGTH)
                .doc("cylinder: the nodes at distance <= radius from the axis (required, above 0)"),
        )
        .field(
            "axial",
            Schema::list(Schema::float(0.0).dim(Dimension::LENGTH))
                .doc("cylinder: [h0, h1], the nodes with h0 <= (p - origin) . axis <= h1; empty = unbounded"),
        )
        .field(
            "r_min",
            Schema::float(0.0)
                .dim(Dimension::LENGTH)
                .doc("radius_band: the nodes at distance >= r_min from the axis (required, >= 0)"),
        )
        .field(
            "r_max",
            Schema::float(0.0)
                .dim(Dimension::LENGTH)
                .doc("radius_band: the nodes at distance <= r_max from the axis (required, above r_min)"),
        )
        .field(
            "surface",
            Schema::string("").doc("surface: a surface set of the mesh; the nodes of its faces"),
        )
        .field(
            node_set_body::KEY,
            opt_in(Schema::list(Schema::string(""))).doc(
                "Only the nodes of these bodies: a name or a list of names of [bodies] or of element sets (ADR 1799); \
                 absent = of every body",
            ),
        );
    let material = Schema::object()
        .doc("An isotropic linear elastic material on an element set")
        .field("element_set", Schema::string("all").doc("The element set"))
        .field(
            "youngs_modulus",
            Schema::float(0.0)
                .dim(Dimension::PRESSURE)
                .doc("Young's modulus (required)"),
        )
        .field("poisson_ratio", Schema::float(0.0).doc("Poisson ratio (required)"))
        .field("density", Schema::float(0.0).dim(Dimension::DENSITY).doc("Density"))
        .field(
            "expansion",
            Schema::float(0.0)
                .unit("1/K")
                .doc("Thermal expansion coefficient (a plain number per kelvin)"),
        )
        // ADR 0864 D1: the hyperelastic material and the block formulation.
        .field(
            "kind",
            Schema::enumeration("elastic", &["elastic", "hyperelastic"])
                .doc("The material: elastic (isotropic linear elastic) or hyperelastic (ADR 0864)"),
        )
        .field(
            "energy",
            Schema::enumeration("neo_hookean", &["neo_hookean", "mooney_rivlin"])
                .doc("kind = hyperelastic: the strain energy"),
        )
        .field(
            "mu",
            Schema::float(0.0)
                .dim(Dimension::PRESSURE)
                .doc("energy = neo_hookean: the shear modulus (required)"),
        )
        .field(
            "kappa",
            Schema::float(0.0)
                .dim(Dimension::PRESSURE)
                .doc("kind = hyperelastic: the bulk modulus (required)"),
        )
        .field(
            "c10",
            Schema::float(0.0)
                .dim(Dimension::PRESSURE)
                .doc("energy = mooney_rivlin: the constant c10 (required)"),
        )
        .field(
            "c01",
            Schema::float(0.0)
                .dim(Dimension::PRESSURE)
                .doc("energy = mooney_rivlin: the constant c01 (required)"),
        )
        .field(
            "formulation",
            Schema::enumeration("full", &["full", "bbar"]).doc(
                "kind = hyperelastic: the formulation of the Hex8 blocks of the element set (bbar: mean dilatation)",
            ),
        );
    let constraint = Schema::object()
        .doc("A prescribed displacement of the components of a node set")
        .field("set", Schema::string("").doc("The node set (required)"))
        .field(
            "components",
            Schema::list(Schema::enumeration("x", &["x", "y", "z"])).doc("The components (required)"),
        )
        .field(
            "value",
            Schema::float(0.0)
                .dim(Dimension::LENGTH)
                .doc("The prescribed displacement"),
        );
    let load = Schema::object()
        .doc("A load")
        .field(
            "kind",
            Schema::enumeration(
                "traction",
                &["traction", "pressure", "nodal_force", "gravity", "centrifugal", "surface_force"],
            )
            .doc("The kind of load"),
        )
        .field(
            "set",
            Schema::string("").doc("A surface set (traction, pressure, surface_force) or a node set (nodal_force); none for gravity"),
        )
        .field(
            "traction",
            Schema::list(Schema::float(0.0).dim(Dimension::PRESSURE))
                .doc("kind = traction: the traction vector (3 pressures)"),
        )
        .field(
            "pressure",
            Schema::float(0.0)
                .dim(Dimension::PRESSURE)
                .doc("kind = pressure: the pressure, positive pressing on the solid"),
        )
        .field(
            "force",
            Schema::list(Schema::float(0.0).dim(Dimension::FORCE))
                .doc("kind = nodal_force: the force on each node (3 forces); kind = surface_force: the total force on the surface set, spread evenly over its area (3 forces)"),
        )
        .field(
            "acceleration",
            Schema::list(Schema::float(0.0).dim(Dimension::ACCELERATION))
                .doc("kind = gravity: the acceleration (3 accelerations)"),
        )
        .field(
            "axis",
            Schema::list(Schema::float(0.0))
                .doc("kind = centrifugal: the direction of the axis of rotation (3 numbers, not zero)"),
        )
        .field(
            "origin",
            len3().doc("kind = centrifugal: a point on the axis (3 lengths); empty = the origin"),
        )
        .field(
            "speed",
            Schema::float(0.0)
                .unit("rad/s")
                .doc("kind = centrifugal: the angular speed, a plain number in rad/s (required)"),
        );
    let analysis = Schema::object()
        .doc("The analysis")
        .field(
            "type",
            Schema::enumeration("static", &["static", "modal"]).doc("Static solve or the lowest modes"),
        )
        .field(
            "modes",
            Schema::int(6).range(1.0, 1.0e4).doc("modal: the number of modes"),
        )
        .field(
            "tolerance",
            Schema::float(1e-10)
                .range(0.0, 1.0)
                .doc("modal: the residual tolerance of each pair"),
        )
        .field(
            "residual_test",
            Schema::enumeration("relative", &["relative", "backward"]).doc("modal: the residual measure (ADR 0354)"),
        )
        .field(
            "free_free",
            Schema::boolean(false).doc(
                "modal: the case declares a free-free analysis (its free rigid-body modes are meant; validate_case raises \
                 no SD101)",
            ),
        );
    let solver = Schema::object()
        .doc("The linear solver of the static solve")
        .field(
            "method",
            Schema::enumeration("direct", &["direct", "cg"]).doc("direct (envelope LDL^T) or preconditioned CG"),
        )
        .field(
            "preconditioner",
            Schema::enumeration(
                "ic_fill",
                &[
                    "block_jacobi",
                    "ic0",
                    "ic_fill",
                    "amg",
                    "amg_quadratic",
                    "amg_quadratic_smoothed",
                ],
            )
            .doc("method = cg: the preconditioner (ADRs 0282, 0357, 0305, 0370, 0375)"),
        )
        .field(
            "fill_level",
            Schema::int(1)
                .range(0.0, 16.0)
                .doc("preconditioner = ic_fill: the level of fill"),
        )
        .field(
            "ordering",
            Schema::enumeration("natural", &["natural", "node_rcm"]).doc("preconditioner = ic_fill: the ordering"),
        )
        .field(
            "tolerance",
            Schema::float(1e-10)
                .range(0.0, 1.0)
                .doc("method = cg: the relative residual tolerance"),
        )
        .field(
            "max_iterations",
            Schema::int(20000)
                .range(1.0, 1.0e9)
                .doc("method = cg: the iteration cap"),
        );
    let output = Schema::object()
        .doc("Outputs, relative to the case file's directory (or the output directory of the run)")
        .field("vtu", Schema::string("result.vtu").doc("The .vtu file (empty: none)"))
        .field(
            "report",
            Schema::string("report.json").doc("The JSON report (empty: none)"),
        );
    let superelement = Schema::object()
        .doc("A reduced part of ADR 0469 attached to the model at a node set (ADR 0536)")
        .field(
            "file",
            Schema::string("").doc("The part file (required), relative to the case file"),
        )
        .field(
            "set",
            Schema::string("").doc("The node set of the model the part attaches to (required)"),
        );
    let reduction = Schema::object()
        .doc("Reduce the model to a part file instead of solving it (ADRs 0469 and 0532)")
        .field("interface", Schema::string("").doc("The interface node set (required)"))
        .field(
            "modes",
            Schema::int(0)
                .range(0.0, 1.0e4)
                .doc("Fixed-interface modes kept (0: static condensation)"),
        )
        .field(
            "interface_enrichment",
            Schema::int(0)
                .range(0.0, 1.0e4)
                .doc("Krylov blocks of the interface enrichment of ADR 0532 (0: none)"),
        )
        .field(
            "cutoff",
            Schema::float(0.0).unit("rad/s").doc(
                "Keep every fixed-interface mode below this angular frequency, a plain number in rad/s (ADR 0474; not \
                 given: no cutoff; modes must then be 0)",
            ),
        )
        .field(
            "residual_vectors",
            Schema::boolean(false).doc("Add the static residual vector of the interior load of the case (ADR 0474)"),
        )
        .field(
            "load_patterns",
            Schema::list(Schema::string("")).doc(
                "Names of loads of the case, each asking for its own static residual vector, in this order (ADR 0511)",
            ),
        )
        .field(
            "file",
            Schema::string("part.cms").doc("The part file written, in the output directory"),
        )
        .optional();
    Schema::object()
        .doc("A solid case file (F-386, ADR 0438)")
        .field("title", Schema::string("").doc("Title"))
        .field("mesh", mesh)
        .field("node_sets", Schema::named(node_set).doc("Node sets selected by a box"))
        .field("materials", Schema::named(material).doc("Materials"))
        .field("constraints", Schema::named(constraint).doc("Displacement constraints"))
        .field("loads", Schema::named(load).doc("Loads"))
        .field("analysis", analysis)
        .field("solver", solver)
        .field("output", output)
        .field(
            "superelements",
            Schema::named(superelement).doc("Reduced parts attached to the model (ADR 0785)"),
        )
        .field("reduction", reduction)
}

/// A parsed solid case file: the checked settings, the text (for the lines of later diagnostics) and the directory relative
/// paths resolve against.
#[derive(Debug, Clone)]
pub struct SolidCase {
    /// The settings (defaults filled in).
    pub tree: SettingsTree,
    /// The file's text.
    pub text: String,
    /// The directory of the case file.
    pub base_dir: PathBuf,
    raw: Value,
    /// The tables of ADR 0863 checked against [`intermediate_schema`]; `None` without them.
    intermediate: Option<SettingsTree>,
    /// The table `[nonlinear]` of ADR 0867 checked against [`nonlinear_schema`]; `None` without it.
    nonlinear: Option<SettingsTree>,
    /// F-1068 (ADR 1028 D2): `[mass_properties]` with its defaults; `None` without it.
    mass_properties: Option<Value>,
    /// F-1040 (ADR 1288 D1): the entries of `[shell_sections]` with units read; `None` without it.
    shell_sections: Option<Value>,
    /// F-1041 (ADR 1293 D1): the tables `materials` and `orthotropic_materials` with the `strengths` alone, units read.
    ply_strengths: Value,
    /// F-1054 (ADR 1581): `[mode_stress]` with its defaults and units read; `None` without it.
    mode_stress: Option<Value>,
    /// F-1575 (ADR 1669): `[temperature]` with its defaults and units read; `None` without it.
    temperature: Option<Value>,
    /// F-1576 (ADR 1677): `[bodies]`, `[ties]`, `[contacts]` and `[contact_solver]`; `None` without one of them.
    bodies: Option<Value>,
    /// F-1660 (ADR 1742): the expressions of `contacts.<name>.gap` and `.interference`, by the path of the key.
    gap_texts: BTreeMap<String, String>,
    /// F-1657 (ADR 1739): `[stress_error]` with its default; `None` without it.
    stress_error: Option<Value>,
    /// F-1738 (ADR 1794): `[yielding]` with its defaults; `None` without it.
    yielding: Option<Value>,
    /// F-1659 (ADR 1741): `[cut_out]` with its defaults and units read; `None` without it.
    cut_out: Option<Value>,
    /// `[damage]` (F-1658, ADR 1740).
    damage: Option<Value>,
    /// F-1666 (ADR 1748): the entries of `[flat_faces]` with units read; `None` without it.
    flat_faces: Option<Value>,
    /// F-1662 (ADR 1744): `[growth]` with its defaults and units read; `None` without it.
    growth: Option<Value>,
    /// F-1663 (ADR 1745): `[layout]` with its defaults and units read; `None` without it.
    layout: Option<Value>,
    /// F-1573 (ADR 1757): `[mesh.reshape]` with its defaults and units read; `None` without it.
    reshape: Option<Value>,
    /// [`SolidCase::fits_later`].
    fits_later: bool,
    /// F-1787 (ADR 1843): `[half_section]`; `None` without it.
    half_section: Option<Value>,
}

/// The analysis of a built case.
#[derive(Debug, Clone, PartialEq)]
pub enum SolidAnalysis {
    /// A static solve with these options.
    Static(StaticOptions),
    /// A modal analysis with these options.
    Modal(ModalOptions),
}

/// A built case: the model and what to do with it.
#[derive(Debug, Clone)]
pub struct SolidSetup {
    /// The model.
    pub model: SolidModel,
    /// The analysis.
    pub analysis: SolidAnalysis,
    /// The constraints by name: (name, node set).
    pub constraint_sets: Vec<(String, String)>,
    /// Title of the case.
    pub title: String,
    /// `output.vtu` as given.
    pub vtu: String,
    /// `output.report` as given.
    pub report: String,
    /// The reduced parts to attach, in ascending order of their names (ADR 0785); empty without the key.
    pub superelements: Vec<SuperelementEntry>,
    /// The reduction asked instead of an analysis (ADR 0785); `None` without the table.
    pub reduction: Option<ReductionSetup>,
    /// The analysis of a table of ADR 0863 (`[buckling]`, `[prestressed_modal]`, `[rotating]`); `None` without one.
    pub intermediate: Option<IntermediateAnalysis>,
    /// The analysis of a table of ADR 0866 (`[cyclic_modal]`, `[harmonic]`, `[transient]`); `None` without one.
    pub dynamic: Option<DynamicAnalysis>,
    /// The nonlinear static analysis of `[nonlinear]` (ADR 0867); `None` without the table.
    pub nonlinear: Option<NonlinearSetup>,
    /// The nonlinear transient study of `[nonlinear]` with `study = "transient"` (ADR 1002); `None` without it.
    pub nl_transient: Option<NlTransientSetup>,
    /// The analysis of `[direct_harmonic]` (ADR 0869); `None` without the table.
    pub advanced: Option<AdvancedAnalysis>,
    /// The analysis of ADR 0872 (`[time_stepping]`, `[fatigue]`, `[random_vibration]`, `[rotating]` coriolis); `None` without.
    pub time_random: Option<Part2Analysis>,
    /// The speed history of `[transient]` (ADR 1121); `None` without `[transient.speed_history]`.
    pub speed_history: Option<SpeedHistory>,
    /// What the report says of the motion history that `speed_history` was read from (ADR 1300); `None` for a table.
    pub speed_history_source: Option<Value>,
    /// What the report says of `[load_only]` (ADR 1282); `None` without the table.
    pub load_only: Option<Value>,
    /// What the report says of the loads `kind = "surface_force"` (ADR 1700); `None` without one.
    pub surface_forces: Option<Value>,
    /// What the report says of `[shell_sections]` (ADR 1288); `None` without the table.
    pub shell_sections: Option<Value>,
    /// The stress of a mode asked by `[mode_stress]` (ADR 1581); `None` without the table.
    pub mode_stress: Option<ModeStressSetup>,
    /// The temperature of `[temperature]` (ADR 1669); `None` without the table.
    pub temperature: Option<TemperatureSetup>,
    /// The ties and contacts of `[bodies]`, `[ties]` and `[contacts]` (ADR 1677); `None` without one of the tables.
    pub bodies: Option<BodiesSetup>,
    /// `[stress_error]` (ADR 1739); `None` without the table.
    pub stress_error: Option<StressErrorSetup>,
    /// `[yielding]` (ADR 1794); `None` without the table.
    pub yielding: Option<YieldingSetup>,
    /// The displacements of a finished run on the cut faces (ADR 1741); `None` without `[cut_out]`.
    pub cut_out: Option<CutOutSetup>,
    /// The faces of `[flat_faces]` (ADR 1748); empty without the table.
    pub flat_faces: Vec<FlatFace>,
    /// The surface that grows (ADR 1744); `None` without `[growth]`.
    pub growth: Option<GrowthSetup>,
    /// The models of `[growth.cases]`; empty without them.
    growth_cases: Vec<(String, SolidModel)>,
    /// The part to be cut out of the block (ADR 1745); `None` without `[layout]`.
    pub layout: Option<LayoutSetup>,
    /// The ply results the layups ask for (ADR 1293); empty without `ply_stresses`.
    ply_request: shell_sections::ply_results::PlyRequest,
    /// The names of the materials and bodies (ADR 1771).
    names: by_material::Names,
    /// What the mesh leaves out of its file, at the key that decides it (F-1651, ADR 1732); empty where nothing is left out.
    pub mesh_warnings: Vec<Diagnostic>,
    /// The element set and the name of every material table (ADR 1747 D6).
    material_names: Vec<(String, String)>,
    text: String,
}

/// One table `[superelements.<name>]`: a reduced part and the node set of the host it attaches to (ADR 0785).
#[derive(Debug, Clone)]
pub struct SuperelementEntry {
    /// The name of the table.
    pub name: String,
    /// `file` as given.
    pub file: String,
    /// The part file read.
    pub path: PathBuf,
    /// The node set of the host.
    pub set: String,
    /// The part.
    pub part: ReducedPart,
}

/// The table `[reduction]` (ADR 0785).
#[derive(Debug, Clone)]
pub struct ReductionSetup {
    /// The interface node set.
    pub interface: String,
    /// The options of `rcfd_fem::cms::reduce`: the mode count, the blocks of interface enrichment, the cutoff, the load's
    /// residual vector and the load patterns (ADR 0797).
    pub options: CmsOptions,
    /// `reduction.file` as given.
    pub file: String,
}

/// The outcome of a run with superelements.
#[derive(Debug, Clone)]
pub enum SuperOutcome {
    /// The static solution of the combined model.
    Static(SuperStatic),
    /// The lowest modes of the combined model.
    Modal(SuperModes),
}

/// A run with superelements: the setup (its model is the host), the combined model, its outcome, the report and the files
/// written.
#[derive(Debug, Clone)]
pub struct SuperRun {
    /// The setup.
    pub setup: SolidSetup,
    /// The host with the parts attached, in the order of `setup.superelements`.
    pub model: SuperelementModel,
    /// The outcome.
    pub outcome: SuperOutcome,
    /// The JSON report.
    pub report: Value,
    /// The files written.
    pub written: Vec<PathBuf>,
}

/// A reduction: the setup, the part, the report and the files written.
#[derive(Debug, Clone)]
pub struct ReductionRun {
    /// The setup.
    pub setup: SolidSetup,
    /// The reduced part.
    pub part: ReducedPart,
    /// The JSON report.
    pub report: Value,
    /// The files written.
    pub written: Vec<PathBuf>,
}

/// What [`run_solid_case_any`] ran.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum CaseRun {
    /// A case without the tables of ADR 0785.
    Solid(Box<SolidRun>),
    /// A case with `[superelements.<name>]`.
    Superelements(Box<SuperRun>),
    /// A case with `[reduction]`.
    Reduction(Box<ReductionRun>),
    /// A case with `[buckling]`, `[prestressed_modal]` or `[rotating]` (ADR 0863).
    Intermediate(Box<IntermediateRun>),
    /// A case with `[cyclic_modal]`, `[harmonic]` or `[transient]` (ADR 0866).
    Dynamic(Box<DynamicRun>),
    /// A case with `[nonlinear]` (ADR 0867).
    Nonlinear(Box<NonlinearRun>),
    /// A case with `[nonlinear]` and `study = "transient"` (ADR 1002).
    NlTransient(Box<NlTransientRun>),
    /// A case with `[direct_harmonic]` (ADR 0869).
    Advanced(Box<AdvancedRun>),
    /// A case with an analysis of ADR 0872.
    Part2(Box<Part2Run>),
    /// A case with `[growth]` (ADR 1744).
    Growth(Box<GrowthRun>),
    /// A case with `[layout]` (ADR 1745).
    Layout(Box<LayoutRun>),
}

impl CaseRun {
    /// The name of the analysis, from the report where it has one, and the report. A project run takes every run through
    /// here, and without a wildcard a new variant does not compile until it has its place (F-1472, ADR 1605 D3).
    pub fn analysis(&self) -> (String, &Value) {
        let (name, report) = match self {
            CaseRun::Solid(r) => ("solid", &r.report),
            CaseRun::Superelements(r) => ("superelements", &r.report),
            CaseRun::Reduction(r) => ("reduction", &r.report),
            CaseRun::Intermediate(r) => ("intermediate", &r.report),
            CaseRun::Dynamic(r) => ("dynamic", &r.report),
            CaseRun::Nonlinear(r) => ("nonlinear", &r.report),
            CaseRun::NlTransient(r) => ("nonlinear_transient", &r.report),
            CaseRun::Advanced(r) => ("direct_harmonic", &r.report),
            CaseRun::Part2(r) => ("time_or_random", &r.report),
            CaseRun::Growth(r) => ("growth", &r.report),
            CaseRun::Layout(r) => ("layout", &r.report),
        };
        let name = report["analysis"].as_str().unwrap_or(name).replace('_', " ");
        (name, report)
    }
}

/// The outcome of a run.
#[derive(Debug, Clone)]
pub enum SolidOutcome {
    /// A static solve.
    Static {
        /// The result.
        result: SolidResult,
        /// What the solver did.
        report: SolveReport,
    },
    /// A modal analysis.
    Modal(ModalResult),
}

/// A run: the setup, its outcome, the report and the files written.
#[derive(Debug, Clone)]
pub struct SolidRun {
    /// The setup.
    pub setup: SolidSetup,
    /// The outcome.
    pub outcome: SolidOutcome,
    /// The JSON report.
    pub report: Value,
    /// The files written.
    pub written: Vec<PathBuf>,
}

fn diag(text: &str, path: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic {
        path: path.to_string(),
        line: line_of(text, path),
        message: message.into(),
    }
}

/// The line of a dotted path: the line of the key without trailing list indices, else of its table header.
fn line_of(text: &str, path: &str) -> Option<usize> {
    let mut segs: Vec<&str> = path.split('.').filter(|s| !s.is_empty()).collect();
    while segs.len() > 1 && segs.last().is_some_and(|s| s.chars().all(|c| c.is_ascii_digit())) {
        segs.pop();
    }
    if segs.is_empty() {
        return None;
    }
    locate_line(text, &segs.join("."))
}

fn sorted_names(v: &Value) -> Vec<String> {
    let mut names: Vec<String> = v.as_object().map(|m| m.keys().cloned().collect()).unwrap_or_default();
    names.sort();
    names
}

fn f64_at(v: &Value, key: &str) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

fn str_at<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn floats(v: &Value, key: &str) -> Vec<f64> {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_f64).collect())
        .unwrap_or_default()
}

fn strings(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default()
}

fn vec3_of(x: &[f64]) -> Vec3 {
    [x[0], x[1], x[2]]
}

impl SolidCase {
    /// Parses TOML text; relative paths resolve against `base_dir`. Every schema problem is returned with its key and line.
    pub fn parse_toml_in(text: &str, base_dir: &Path) -> Result<SolidCase, Vec<Diagnostic>> {
        let mut raw: Value = toml::from_str(text).map_err(|e| {
            let line = e
                .span()
                .map(|s| text[..s.start.min(text.len())].matches('\n').count() + 1);
            vec![Diagnostic {
                path: String::new(),
                line,
                message: e.message().to_string(),
            }]
        })?;
        node_set_body::as_lists(&mut raw);
        // ADR 0863 D1: the tables of the intermediate analyses are taken out and checked against their own schema; a file
        // without them takes the path it took before.
        // ADR 0867 D1: the table `[nonlinear]` likewise, against its own schema.
        // F-1068 (ADR 1028 D2): `[mass_properties]` likewise, before the others.
        // F-1122 (ADR 1282 D1): `[load_only]` likewise, before all.
        // F-1040 (ADR 1288 D1, D5): `[shell_sections]` and `constraints.<name>.rotations` likewise.
        // F-1054 (ADR 1581): `[mode_stress]` likewise, first.
        // F-1575 (ADR 1669): `[temperature]` before it.
        // F-1576 (ADR 1677): `[bodies]`, `[ties]`, `[contacts]` and `[contact_solver]` before that.
        // F-1662 (ADR 1744): `[growth]` first of all.
        let (without_gr, gr) = growth::split(&raw);
        let rest = without_gr.as_ref().unwrap_or(&raw);
        // F-1573 (ADR 1757): `[mesh.reshape]` next.
        let (without_re, re) = reshape::split(rest);
        let rest = without_re.as_ref().unwrap_or(rest);
        // F-1663 (ADR 1745): `[layout]` next.
        let (without_la, la) = layout::split(rest);
        let rest = without_la.as_ref().unwrap_or(rest);
        let (without_ff, ff) = flat_faces::split(rest);
        let rest = without_ff.as_ref().unwrap_or(rest);
        // F-1658 (ADR 1740): `[damage]` after `[flat_faces]` (F-1666, ADR 1748), then F-1657 (ADR 1739): `[stress_error]` and F-1659 (ADR 1741): `[cut_out]`.
        let (without_da, da) = damage::split(rest);
        let rest = without_da.as_ref().unwrap_or(rest);
        let (without_se, se) = stress_error::split(rest);
        let rest = without_se.as_ref().unwrap_or(rest);
        let (without_co, co) = cut_out::split(rest);
        let rest = without_co.as_ref().unwrap_or(rest);
        // F-1738 (ADR 1794): `[yielding]` before the bodies, whose solve it takes even without one of their tables.
        let (without_ye, ye) = yielding::split(rest);
        let rest = without_ye.as_ref().unwrap_or(rest);
        let (without_bo, mut bo) = bodies::split(rest);
        let gap_texts = bo.as_mut().map(place_gaps::take_texts).unwrap_or_default();
        if ye.is_some() && bo.is_none() {
            bo = Some(json!({}));
        }
        let rest = without_bo.as_ref().unwrap_or(rest);
        let (without_hs, hs) = half_section::split(rest);
        let rest = without_hs.as_ref().unwrap_or(rest);
        let (without_te, te) = temperature::split(rest);
        let rest = without_te.as_ref().unwrap_or(rest);
        let (without_ms, ms) = mode_stress::split(rest);
        let rest = without_ms.as_ref().unwrap_or(rest);
        let (without_ss, ss) = shell_sections::split(rest);
        let rest = without_ss.as_ref().unwrap_or(rest);
        let (without_lo, lo) = load_only::split(rest);
        let rest = without_lo.as_ref().unwrap_or(rest);
        let (without_mp, mp) = mass_props::split(rest);
        let (without_nl, nl) = split_nonlinear(without_mp.as_ref().unwrap_or(rest));
        let base = without_nl.as_ref().unwrap_or(without_mp.as_ref().unwrap_or(rest));
        let (main, ext) = split_intermediate(base);
        let main = main.as_ref().unwrap_or(base);
        // F-565 (ADR 1278 D3): `[analysis] type = "random"` is read from the raw file.
        let without_random = random_keys::without_analysis(main);
        let main = without_random.as_ref().unwrap_or(main);
        // F-1120 (ADR 1279 D1): `mesh.excluded_sets` likewise.
        let without_excluded = excluded_sets::without_key(main);
        let main = without_excluded.as_ref().unwrap_or(main);
        // F-1160 (ADR 1153 D1): `mesh.prisms` is read from the raw file, outside the schema.
        // F-1651 (ADR 1732 A1): `mesh.element_order` likewise.
        let outside = ["prisms", mesh_order::KEY];
        let without_prisms = outside.iter().any(|k| main["mesh"].get(*k).is_some()).then(|| {
            let mut v = main.clone();
            if let Some(m) = v["mesh"].as_object_mut() {
                outside.iter().for_each(|k| drop(m.remove(*k)));
            }
            v
        });
        let main = without_prisms.as_ref().unwrap_or(main);
        // F-1663 (ADR 1745 D19): `output.surface` likewise.
        let without_surface = layout::without_surface(main);
        let main = without_surface.as_ref().unwrap_or(main);
        let mut errs = Vec::new();
        // F-1014 (ADR 0923 D1'): `activation` and `time_stepping.temperature` are read from the raw file.
        let ext = ext.map(without_creep_temperature);
        collect_errors(&schema(), main, "", &mut errs);
        if let Some(ext) = &ext {
            collect_errors(&intermediate_schema(), ext, "", &mut errs);
            fatigue_states::name_errors(ext, &mut errs);
        }
        if let Some(nl) = &nl {
            collect_errors(&nonlinear_schema(), nl, "", &mut errs);
        }
        if let Some(lo) = &lo {
            collect_errors(&load_only_schema(), lo, "", &mut errs);
        }
        if let Some(ss) = &ss {
            collect_errors(&shell_sections_schema(), ss, "", &mut errs);
        }
        if let Some(ms) = &ms {
            collect_errors(&mode_stress_schema(), ms, "", &mut errs);
        }
        if let Some(te) = &te {
            collect_errors(&temperature_schema(), te, "", &mut errs);
        }
        if let Some(bo) = &bo {
            collect_errors(&bodies_schema(), bo, "", &mut errs);
        }
        if let Some(hs) = &hs {
            collect_errors(&half_section_schema(), hs, "", &mut errs);
        }
        if let Some(se) = &se {
            collect_errors(&stress_error_schema(), se, "", &mut errs);
        }
        if let Some(ye) = &ye {
            collect_errors(&yielding_schema(), ye, "", &mut errs);
        }
        if let Some(co) = &co {
            collect_errors(&cut_out_schema(), co, "", &mut errs);
        }
        if let Some(da) = &da {
            collect_errors(&damage_schema(), da, "", &mut errs);
        }
        if let Some(ff) = &ff {
            collect_errors(&flat_faces_schema(), ff, "", &mut errs);
        }
        if let Some(gr) = &gr {
            collect_errors(&growth_schema(), gr, "", &mut errs);
        }
        if let Some(re) = &re {
            collect_errors(&reshape::table_schema(), re, "", &mut errs);
        }
        if let Some(la) = &la {
            collect_errors(&layout_schema(), la, "", &mut errs);
        }
        let mass_properties = mass_props::check(text, mp, &mut errs);
        if !errs.is_empty() {
            let mut errs = at_the_keys(&raw, errs);
            for e in &mut errs {
                e.line = line_of(text, &e.path);
            }
            return Err(errs);
        }
        let tree = SettingsTree::from_json(schema(), main).map_err(|e| vec![diag(text, "", e.to_string())])?;
        let intermediate = match &ext {
            Some(v) => Some(
                SettingsTree::from_json(intermediate_schema(), v).map_err(|e| vec![diag(text, "", e.to_string())])?,
            ),
            None => None,
        };
        let nonlinear = match &nl {
            Some(v) => {
                Some(SettingsTree::from_json(nonlinear_schema(), v).map_err(|e| vec![diag(text, "", e.to_string())])?)
            }
            None => None,
        };
        // F-1041 (ADR 1293 D1): with the strengths of the ply materials, which come out of their tables with it.
        let (shell_sections, ply_strengths) = match &ss {
            Some(v) => {
                let mut v = SettingsTree::from_json(shell_sections_schema(), v)
                    .map_err(|e| vec![diag(text, "shell_sections", e.to_string())])?
                    .to_json();
                (Some(v["shell_sections"].take()), v)
            }
            None => (None, Value::Null),
        };
        let mode_stress = match &ms {
            Some(v) => {
                let v = SettingsTree::from_json(mode_stress_schema(), v)
                    .map_err(|e| vec![diag(text, "mode_stress", e.to_string())])?;
                Some(v.to_json()["mode_stress"].take())
            }
            None => None,
        };
        let temperature = match &te {
            Some(v) => {
                let v = SettingsTree::from_json(temperature_schema(), v)
                    .map_err(|e| vec![diag(text, "temperature", e.to_string())])?;
                Some(v.to_json()["temperature"].take())
            }
            None => None,
        };
        let bodies = match &bo {
            Some(v) => Some(
                SettingsTree::from_json(bodies_schema(), v)
                    .map_err(|e| vec![diag(text, "bodies", e.to_string())])?
                    .to_json(),
            ),
            None => None,
        };
        let half_section = match &hs {
            Some(v) => {
                let v = SettingsTree::from_json(half_section_schema(), v)
                    .map_err(|e| vec![diag(text, "half_section", e.to_string())])?;
                Some(v.to_json()["half_section"].take())
            }
            None => None,
        };
        let yielding = match &ye {
            Some(v) => {
                let v = SettingsTree::from_json(yielding_schema(), v)
                    .map_err(|e| vec![diag(text, "yielding", e.to_string())])?;
                Some(v.to_json()["yielding"].take())
            }
            None => None,
        };
        let stress_error = match &se {
            Some(v) => {
                let v = SettingsTree::from_json(stress_error_schema(), v)
                    .map_err(|e| vec![diag(text, "stress_error", e.to_string())])?;
                Some(v.to_json()["stress_error"].take())
            }
            None => None,
        };
        let cut_out = match &co {
            Some(v) => {
                let v = SettingsTree::from_json(cut_out_schema(), v)
                    .map_err(|e| vec![diag(text, cut_out::TABLE, e.to_string())])?;
                Some(v.to_json()[cut_out::TABLE].take())
            }
            None => None,
        };
        let damage = match &da {
            Some(v) => {
                let v = SettingsTree::from_json(damage_schema(), v)
                    .map_err(|e| vec![diag(text, "damage", e.to_string())])?;
                Some(v.to_json()["damage"].take())
            }
            None => None,
        };
        let flat_faces = match &ff {
            Some(v) => {
                let v = SettingsTree::from_json(flat_faces_schema(), v)
                    .map_err(|e| vec![diag(text, "flat_faces", e.to_string())])?;
                Some(v.to_json()["flat_faces"].take())
            }
            None => None,
        };
        let growth = match &gr {
            Some(v) => {
                let v = SettingsTree::from_json(growth_schema(), v)
                    .map_err(|e| vec![diag(text, growth::TABLE, e.to_string())])?;
                Some(v.to_json()[growth::TABLE].take())
            }
            None => None,
        };
        let layout = match &la {
            Some(v) => {
                let v = SettingsTree::from_json(layout_schema(), v)
                    .map_err(|e| vec![diag(text, layout::TABLE, e.to_string())])?;
                Some(v.to_json()[layout::TABLE].take())
            }
            None => None,
        };
        let reshape = match &re {
            Some(v) => {
                let v = SettingsTree::from_json(reshape::table_schema(), v)
                    .map_err(|e| vec![diag(text, crate::mesh_reshape::TABLE, e.to_string())])?;
                Some(v.to_json()["mesh"]["reshape"].take())
            }
            None => None,
        };
        let case = SolidCase {
            tree,
            text: text.to_string(),
            base_dir: base_dir.to_path_buf(),
            raw,
            intermediate,
            nonlinear,
            mass_properties,
            shell_sections,
            ply_strengths,
            mode_stress,
            temperature,
            bodies,
            gap_texts,
            stress_error,
            yielding,
            cut_out,
            damage,
            flat_faces,
            growth,
            layout,
            reshape,
            fits_later: false,
            half_section,
        };
        let mut errs = case.semantic_errors();
        errs.extend(case.surface_force_errors());
        errs.extend(case.excluded_sets_errors());
        errs.extend(case.load_only_errors());
        errs.extend(case.shell_section_errors());
        errs.extend(case.mode_stress_errors());
        errs.extend(case.temperature_errors());
        errs.extend(case.bodies_errors());
        errs.extend(case.stress_error_errors());
        errs.extend(case.yielding_errors());
        errs.extend(case.cut_out_errors());
        errs.extend(case.damage_errors());
        errs.extend(case.flat_faces_errors());
        errs.extend(case.growth_errors());
        errs.extend(case.reshape_errors());
        errs.extend(case.layout_errors());
        errs.extend(case.half_section_errors());
        if case.intermediate.is_some() {
            errs.extend(case.intermediate_errors());
            errs.extend(case.dynamic_errors());
            errs.extend(case.advanced_errors());
            errs.extend(case.part2_errors());
            errs.extend(case.fatigue_fields_errors());
            errs.extend(case.spectral_fatigue_errors());
        }
        errs.extend(case.random_key_errors());
        if case.nonlinear.is_some() {
            errs.extend(case.nonlinear_errors());
        }
        if let Err(e) = case.speed_history() {
            errs.extend(e);
        }
        if errs.is_empty() {
            Ok(case)
        } else {
            Err(errs)
        }
    }

    /// Loads a solid case file.
    pub fn load(path: impl AsRef<Path>) -> Result<SolidCase, Vec<Diagnostic>> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path).map_err(|e| {
            vec![Diagnostic {
                path: String::new(),
                line: None,
                message: format!("cannot read {}: {e}", path.display()),
            }]
        })?;
        let base = path.parent().map(Path::to_path_buf).unwrap_or_default();
        Self::parse_toml_in(&text, &base)
    }

    fn data(&self) -> Value {
        self.tree.to_json()
    }

    /// `mesh.fan` read by the fan design's own reader (ADR 0852 D1); absent: `ComputerFan::default()`.
    fn fan(&self) -> Result<ComputerFan, String> {
        match self.raw.get("mesh").and_then(|m| m.get("fan")) {
            Some(v) => serde_json::from_value(v.clone()).map_err(|e| format!("not a fan design: {e}")),
            None => Ok(ComputerFan::default()),
        }
    }

    /// Whether the cells of a `.msh` file are read as they are: `mesh.prisms` (ADR 1153 D1) or `mesh.element_order` =
    /// "file" (F-1651, ADR 1732 A1), read from the raw file.
    fn prisms(&self) -> bool {
        self.raw["mesh"]["prisms"].as_bool().unwrap_or(false) || self.file_order()
    }

    fn given(&self, path: &str) -> bool {
        let mut v = &self.raw;
        for s in path.split('.') {
            match v.get(s) {
                Some(x) => v = x,
                None => return false,
            }
        }
        true
    }

    /// Problems the schema cannot see: required keys, keys of another kind, list lengths, the solver of a modal analysis.
    fn semantic_errors(&self) -> Vec<Diagnostic> {
        let t = &self.text;
        let d = self.data();
        let mut out = Vec::new();
        let need = |out: &mut Vec<Diagnostic>, path: &str, what: &str| {
            if !self.given(path) {
                out.push(diag(t, path, format!("required: {what}")));
            }
        };
        let len3 = |out: &mut Vec<Diagnostic>, path: &str, v: &Value, key: &str, empty_ok: bool| {
            let n = v.get(key).and_then(Value::as_array).map_or(0, Vec::len);
            if !(n == 3 || (empty_ok && n == 0)) {
                out.push(diag(t, path, format!("expected 3 values, got {n}")));
            }
        };
        let mesh = &d["mesh"];
        if self.given("bodies") {
            // F-1576 (ADR 1677): the bodies in the place of the mesh, judged by `bodies_errors`.
        } else if str_at(mesh, "source") == "generator" && str_at(mesh, "generator") == "fan_blade" {
            // ADR 0852 D1: the blade of a fan design.
            for k in ["element", "origin", "lengths"] {
                if self.given(&format!("mesh.{k}")) {
                    out.push(diag(t, &format!("mesh.{k}"), "applies to generator = box"));
                }
            }
            len3(&mut out, "mesh.divisions", mesh, "divisions", true);
            let div = mesh["divisions"].as_array().map_or(0, Vec::len);
            if div == 3 && mesh["divisions"][0].as_i64().is_some_and(|n| n < 2) {
                out.push(diag(
                    t,
                    "mesh.divisions",
                    "the blade needs n_c >= 2 cells along the chord ([n_c, n_t, n_s])",
                ));
            }
            if let Err(e) = self.fan() {
                out.push(diag(t, "mesh.fan", e));
            }
            for k in ["file", "quadratic", "prisms"] {
                if self.given(&format!("mesh.{k}")) {
                    out.push(diag(t, &format!("mesh.{k}"), "applies to source = file"));
                }
            }
        } else if str_at(mesh, "source") == "generator" {
            need(&mut out, "mesh.lengths", "the edge lengths of the box");
            need(&mut out, "mesh.divisions", "the divisions of the box");
            len3(&mut out, "mesh.origin", mesh, "origin", true);
            len3(&mut out, "mesh.lengths", mesh, "lengths", false);
            len3(&mut out, "mesh.divisions", mesh, "divisions", false);
            for k in ["fan", "blade"] {
                if self.given(&format!("mesh.{k}")) {
                    out.push(diag(t, &format!("mesh.{k}"), "applies to generator = fan_blade"));
                }
            }
            for k in ["file", "quadratic", "prisms"] {
                if self.given(&format!("mesh.{k}")) {
                    out.push(diag(t, &format!("mesh.{k}"), "applies to source = file"));
                }
            }
        } else {
            need(&mut out, "mesh.file", "the Gmsh .msh file");
            for k in ["generator", "element", "origin", "lengths", "divisions", "fan", "blade"] {
                if self.given(&format!("mesh.{k}")) {
                    out.push(diag(t, &format!("mesh.{k}"), "applies to source = generator"));
                }
            }
            // F-1160 (ADR 1153 D2): the key reads Gmsh files only.
            let is_msh = Path::new(str_at(mesh, "file"))
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("msh"));
            if self.given("mesh.prisms") && !is_msh {
                out.push(diag(
                    t,
                    "mesh.prisms",
                    "applies to a Gmsh .msh file (read by gmsh_solid::read_file_with_prisms)",
                ));
            }
        }
        if self.raw["mesh"].get("prisms").is_some_and(|v| !v.is_boolean()) {
            out.push(diag(t, "mesh.prisms", "expected true or false"));
        }
        out.extend(self.element_order_error("mesh", &self.raw["mesh"], self.raw["mesh"]["source"] == "file"));
        for name in sorted_names(&d["node_sets"]) {
            let v = &d["node_sets"][&name];
            let by = str_at(v, "by");
            if by == "box" {
                for k in ["box_min", "box_max"] {
                    let p = format!("node_sets.{name}.{k}");
                    need(&mut out, &p, "a corner of the selection box");
                    len3(&mut out, &p, v, k, false);
                }
            }
            // F-1028 (ADR 0949 D3): the keys of the other selectors.
            out.extend(self.selector_errors(&name, v));
        }
        if sorted_names(&d["materials"]).is_empty()
            && !["orthotropic_materials", "viscoelastic_materials", "creep_materials"]
                .iter()
                .any(|k| self.given(k))
        {
            out.push(diag(t, "materials", "required: at least one [materials.<name>] table"));
        }
        for name in sorted_names(&d["materials"]) {
            let v = &d["materials"][&name];
            if str_at(v, "kind") == "hyperelastic" {
                // ADR 0864 D1: the keys of the hyperelastic material.
                let p = |k: &str| format!("materials.{name}.{k}");
                for k in ["youngs_modulus", "poisson_ratio", "expansion"] {
                    if self.given(&p(k)) {
                        out.push(diag(t, &p(k), "applies to kind = elastic"));
                    }
                }
                need(&mut out, &p("kappa"), "the bulk modulus of a hyperelastic material");
                let energy = str_at(v, "energy");
                let (own, other, theirs): (&[&str], &[&str], &str) = if energy == "mooney_rivlin" {
                    (&["c10", "c01"], &["mu"], "neo_hookean")
                } else {
                    (&["mu"], &["c10", "c01"], "mooney_rivlin")
                };
                for k in own {
                    need(&mut out, &p(k), &format!("{k} of the energy {energy}"));
                }
                for k in other {
                    if self.given(&p(k)) {
                        out.push(diag(t, &p(k), format!("applies to energy = {theirs}")));
                    }
                }
                continue;
            }
            need(&mut out, &format!("materials.{name}.youngs_modulus"), "Young's modulus");
            need(
                &mut out,
                &format!("materials.{name}.poisson_ratio"),
                "the Poisson ratio",
            );
            // ADR 0864 D1: the keys of the hyperelastic material with the elastic kind; `formulation` applies to both
            // kinds (F-1010, ADR 1066).
            for k in ["energy", "mu", "kappa", "c10", "c01"] {
                let p = format!("materials.{name}.{k}");
                if self.given(&p) {
                    out.push(diag(t, &p, "applies to kind = hyperelastic"));
                }
            }
        }
        for name in sorted_names(&d["constraints"]) {
            need(&mut out, &format!("constraints.{name}.set"), "the node set");
            // F-1040 (ADR 1288 D5): a constraint of rotations alone has no components.
            if self.raw["constraints"][&name].get("rotations").is_none() {
                need(&mut out, &format!("constraints.{name}.components"), "the components");
            }
            let c = d["constraints"][&name]["components"].as_array().map_or(0, Vec::len);
            if self.given(&format!("constraints.{name}.components")) && c == 0 {
                out.push(diag(
                    t,
                    &format!("constraints.{name}.components"),
                    "at least one component",
                ));
            }
        }
        for name in sorted_names(&d["loads"]) {
            let v = &d["loads"][&name];
            let kind = str_at(v, "kind");
            let p = |k: &str| format!("loads.{name}.{k}");
            need(&mut out, &p("kind"), "the kind of load");
            let own = match kind {
                "traction" => "traction",
                "pressure" => "pressure",
                "nodal_force" | surface_force::KIND => "force",
                "centrifugal" => "axis",
                _ => "acceleration",
            };
            need(&mut out, &p(own), &format!("the {own} of a {kind} load"));
            if own != "pressure" {
                len3(&mut out, &p(own), v, own, false);
            }
            for k in ["traction", "pressure", "force", "acceleration"] {
                if k != own && self.given(&p(k)) {
                    out.push(diag(t, &p(k), format!("does not apply to kind = {kind}")));
                }
            }
            if kind == surface_force::KIND && floats(v, "force").iter().any(|c| !c.is_finite()) {
                out.push(diag(t, &p("force"), "not finite"));
            }
            // ADR 0852 D1: the centrifugal load and its keys.
            if kind == "centrifugal" {
                need(&mut out, &p("speed"), "the angular speed of a centrifugal load (rad/s)");
                len3(&mut out, &p("origin"), v, "origin", true);
                let axis = floats(v, "axis");
                if axis.len() == 3 && axis.iter().all(|&c| c == 0.0) {
                    out.push(diag(t, &p("axis"), "the axis is the zero vector"));
                }
                for k in ["axis", "origin"] {
                    if floats(v, k).iter().any(|c| !c.is_finite()) {
                        out.push(diag(t, &p(k), "not finite"));
                    }
                }
                if self.given(&p("speed")) && !f64_at(v, "speed").is_finite() {
                    out.push(diag(t, &p("speed"), "not finite"));
                }
            } else {
                for k in ["axis", "origin", "speed"] {
                    if self.given(&p(k)) {
                        out.push(diag(t, &p(k), format!("does not apply to kind = {kind}")));
                    }
                }
            }
            if kind == "gravity" || kind == "centrifugal" {
                if self.given(&p("set")) {
                    out.push(diag(t, &p("set"), format!("does not apply to kind = {kind}")));
                }
            } else {
                need(&mut out, &p("set"), "the set of the load");
            }
        }
        let modal = str_at(&d["analysis"], "type") == "modal";
        if !modal {
            for k in ["modes", "tolerance", "residual_test", "free_free"] {
                if self.given(&format!("analysis.{k}")) {
                    out.push(diag(t, &format!("analysis.{k}"), "applies to type = modal"));
                }
            }
        }
        let solver = &d["solver"];
        let method = str_at(solver, "method");
        if modal && method != "direct" {
            out.push(diag(
                t,
                "solver.method",
                "applies to type = static (the modal analysis has its own eigensolver)",
            ));
        }
        if method == "direct" {
            for k in [
                "preconditioner",
                "fill_level",
                "ordering",
                "tolerance",
                "max_iterations",
            ] {
                if self.given(&format!("solver.{k}")) {
                    out.push(diag(t, &format!("solver.{k}"), "applies to method = cg"));
                }
            }
        } else if str_at(solver, "preconditioner") != "ic_fill" {
            for k in ["fill_level", "ordering"] {
                if self.given(&format!("solver.{k}")) {
                    out.push(diag(t, &format!("solver.{k}"), "applies to preconditioner = ic_fill"));
                }
            }
        }
        // ADR 0785: the tables `superelements` and `reduction`.
        let parts = sorted_names(&d["superelements"]);
        for name in &parts {
            need(&mut out, &format!("superelements.{name}.file"), "the part file");
            need(
                &mut out,
                &format!("superelements.{name}.set"),
                "the node set of the model the part attaches to",
            );
        }
        let reduction = self.given("reduction");
        if !parts.is_empty() && !reduction && !modal && method != "direct" {
            out.push(diag(
                t,
                "solver.method",
                "with superelements the static solve is direct (the envelope factorisation)",
            ));
        }
        if reduction {
            need(&mut out, "reduction.interface", "the interface node set");
            for k in ["analysis", "solver"] {
                if self.given(k) {
                    out.push(diag(t, k, "does not apply to a reduction (nothing is solved)"));
                }
            }
            if let Some(first) = parts.first() {
                out.push(Diagnostic {
                    path: "superelements".to_string(),
                    line: line_of(t, &format!("superelements.{first}")),
                    message: "does not apply to a reduction (nothing is solved)".to_string(),
                });
            }
            if self.given("output.vtu") {
                out.push(diag(
                    t,
                    "output.vtu",
                    "does not apply to a reduction (no .vtu is written)",
                ));
            }
        }
        out
    }

    /// ADR 0864 D1 and ADR 1066 (F-1010): `formulation = "bbar"` of a material of either kind sets the mean-dilatation property
    /// (`rcfd_fem::nonlinear_md::block_property`) on every block that holds an element of its element set. Each such block
    /// must be a Hex8 block held whole by the set. An element set that does not exist is left to the material loop of
    /// [`SolidCase::build`].
    fn formulations(&self, d: &Value, mesh: &mut SolidMesh) -> Vec<Diagnostic> {
        let t = &self.text;
        let mut out = Vec::new();
        for name in sorted_names(&d["materials"]) {
            let v = &d["materials"][&name];
            if str_at(v, "formulation") != "bbar" {
                continue;
            }
            let path = format!("materials.{name}.formulation");
            let set_name = str_at(v, "element_set");
            let Some(set) = mesh.element_set(set_name) else {
                continue;
            };
            let mut held = vec![0usize; mesh.blocks().len()];
            for &e in set {
                held[mesh.block_of(e)] += 1;
            }
            let mut blocks = Vec::new();
            let mut problem = None;
            for (b, &n) in held.iter().enumerate().filter(|(_, &n)| n > 0) {
                let block = &mesh.blocks()[b];
                if block.kind() != ElementKind::Hex8 {
                    problem.get_or_insert(format!(
                        "bbar is a Hex8 formulation: element set '{set_name}' holds {} elements (block {b})",
                        block.kind().name()
                    ));
                } else if n != block.len() {
                    problem.get_or_insert(format!(
                        "a formulation is a property of a whole block: element set '{set_name}' holds {n} of the {} \
                         elements of block {b}",
                        block.len()
                    ));
                }
                blocks.push(b);
            }
            if let Some(m) = problem {
                out.push(diag(t, &path, m));
                continue;
            }
            for b in blocks {
                if let Err(e) = mesh.set_block_property(b, rcfd_fem::nonlinear_md::block_property()) {
                    out.push(diag(t, &path, e.to_string()));
                }
            }
        }
        out
    }

    /// The analysis and its options (ADR 0438 D5).
    pub fn analysis(&self) -> SolidAnalysis {
        let d = self.data();
        let a = &d["analysis"];
        if str_at(a, "type") == "modal" {
            let test = match str_at(a, "residual_test") {
                "backward" => ResidualTest::Backward,
                _ => ResidualTest::Relative,
            };
            let modes = a["modes"].as_i64().unwrap_or(6) as usize;
            return SolidAnalysis::Modal(
                ModalOptions::new(modes)
                    .tolerance(f64_at(a, "tolerance"))
                    .residual_test(test),
            );
        }
        let s = &d["solver"];
        let solver = match str_at(s, "method") {
            "cg" => {
                let preconditioner = match str_at(s, "preconditioner") {
                    "block_jacobi" => CgPreconditioner::BlockJacobi,
                    "ic0" => CgPreconditioner::IncompleteCholesky(IcOptions::default()),
                    "amg" => CgPreconditioner::SmoothedAggregation(ElasticAmgSettings::default()),
                    "amg_quadratic" => CgPreconditioner::SmoothedAggregation(ElasticAmgSettings::quadratic()),
                    "amg_quadratic_smoothed" => {
                        CgPreconditioner::SmoothedAggregation(ElasticAmgSettings::quadratic_smoothed())
                    }
                    _ => CgPreconditioner::IncompleteCholeskyFill {
                        options: IcOptions::default(),
                        level: s["fill_level"].as_i64().unwrap_or(1) as usize,
                        ordering: match str_at(s, "ordering") {
                            "node_rcm" => IcOrdering::NodeReverseCuthillMcKee,
                            _ => IcOrdering::Natural,
                        },
                    },
                };
                StaticSolver::PreconditionedCg {
                    preconditioner,
                    tolerance: f64_at(s, "tolerance"),
                    max_iterations: s["max_iterations"].as_i64().unwrap_or(20000) as usize,
                }
            }
            _ => StaticSolver::Direct,
        };
        SolidAnalysis::Static(StaticOptions::with_solver(solver))
    }

    /// The mesh of the case; what it leaves out of its file goes to `said` (F-1651, ADR 1732).
    fn mesh(&self, d: &Value, said: &mut Vec<Diagnostic>) -> Result<SolidMesh, Diagnostic> {
        if let Some(mesh) = self.section_mesh(d) {
            return mesh;
        }
        match self.body_mesh(d, said) {
            Some(mesh) => mesh,
            None => self.one_mesh(d, said),
        }
    }

    /// The mesh of `d["mesh"]`.
    fn one_mesh(&self, d: &Value, said: &mut Vec<Diagnostic>) -> Result<SolidMesh, Diagnostic> {
        let t = &self.text;
        let m = &d["mesh"];
        if str_at(m, "source") == "file" {
            let file = str_at(m, "file");
            let path = self.base_dir.join(file);
            let is_native = path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case(rcfd_io::native_mesh::EXTENSION));
            if is_native {
                // F-1087 (ADR 0944 D6): the solid mesh of a native mesh file; `mesh.quadratic` as for a .msh file.
                let mesh = rcfd_io::native_mesh::read_file(&path)
                    .map_err(|e| diag(t, "mesh.file", e.to_string()))?
                    .solid
                    .ok_or_else(|| {
                        diag(
                            t,
                            "mesh.file",
                            format!(
                                "{}: the native mesh file holds no solid mesh (section 'solid')",
                                path.display()
                            ),
                        )
                    })?;
                if m["quadratic"].as_bool().unwrap_or(false) {
                    return upgrade_to_tet10(&mesh)
                        .map(|(m, _)| m)
                        .map_err(|e| diag(t, "mesh.quadratic", e.to_string()));
                }
                return Ok(mesh);
            }
            let is_msh = path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("msh"));
            // F-1036 (ADR 0951 D8): an Exodus II file by its extension `.exo` or `.e`, converted as a .msh is.
            let is_exodus = path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| rcfd_io::exodus::EXTENSIONS.iter().any(|x| e.eq_ignore_ascii_case(x)));
            // F-1037 (ADR 0954 D7): a CalculiX input deck by its extension `.inp`, converted as a .msh is.
            let is_inp = rcfd_io::calculix::claims(&path);
            // F-1040 (ADR 1288 D2): with sections a .msh file is read with their sets as shells.
            if is_msh && self.has_shell_sections() {
                let mesh = self.read_with_shells(&path)?;
                self.curved_cells(&mesh, self.file_order(), said)?;
                if m["quadratic"].as_bool().unwrap_or(false) {
                    return upgrade_to_tet10(&mesh)
                        .map(|(m, _)| m)
                        .map_err(|e| diag(t, "mesh.quadratic", e.to_string()));
                }
                return Ok(mesh);
            }
            // F-1651 (ADR 1732 A1, B1, B3): with `element_order = "file"` of `[mesh]` or of a body by the same reader as with
            // `mesh.prisms`, and with the surfaces inside a body that `[preloads]` may name.
            let by_key = m[mesh_order::KEY] == "file" || self.file_order();
            if is_msh && (by_key || (self.prisms() && self.given("preloads"))) {
                let mesh = self.read_as_in_file(&path)?;
                self.curved_cells(&mesh, by_key, said)?;
                if m["quadratic"].as_bool().unwrap_or(false) {
                    return upgrade_to_tet10(&mesh)
                        .map(|(m, _)| m)
                        .map_err(|e| diag(t, "mesh.quadratic", e.to_string()));
                }
                return Ok(mesh);
            }
            if !is_msh && !is_exodus && !is_inp {
                return Err(diag(t, "mesh.file", format!("'{file}': only Gmsh .msh files are read")));
            }
            // F-1160 (ADR 1153 D3): with `mesh.prisms = true` a .msh file is read through the opt-in wedge entry.
            let mesh = if is_msh && self.prisms() {
                rcfd_io::gmsh_solid::read_file_with_prisms(&path, &rcfd_io::gmsh_solid::SolidImportOptions::default())
                    .map_err(|e| diag(t, "mesh.file", format!("{}: {e}", path.display())))?
                    .0
            } else {
                let fv = if is_inp {
                    rcfd_io::calculix::read_file(&path)
                } else if is_exodus {
                    rcfd_io::exodus::read_file(&path)
                } else {
                    rcfd_io::gmsh_solid::read_file_linear(&path).map(|(mesh, left)| {
                        said.extend(left.and_then(|l| self.nodes_left_out(m, &l)));
                        mesh
                    })
                }
                .map_err(|e| diag(t, "mesh.file", format!("{}: {e}", path.display())))?;
                let mut mesh = rcfd_fem::convert::from_mesh(&fv).map_err(|e| diag(t, "mesh.file", e.to_string()))?;
                if self.given("preloads") {
                    // F-1614 (ADR 1697): the named surfaces between elements, which no other table reads
                    rcfd_fem::convert::add_interior_surfaces(&fv, &mut mesh)
                        .map_err(|e| diag(t, "mesh.file", e.to_string()))?;
                }
                mesh
            };
            if is_msh && self.prisms() {
                self.curved_cells(&mesh, false, said)?;
            }
            if m["quadratic"].as_bool().unwrap_or(false) {
                return upgrade_to_tet10(&mesh)
                    .map(|(m, _)| m)
                    .map_err(|e| diag(t, "mesh.quadratic", e.to_string()));
            }
            return Ok(mesh);
        }
        if str_at(m, "generator") == "fan_blade" {
            // ADR 0852 D1: blade `blade` of the fan design, divisions [12, 2, 8] when not given.
            let fan = self.fan().map_err(|e| diag(t, "mesh.fan", e))?;
            let blade = m["blade"].as_i64().unwrap_or(0) as usize;
            let div: Vec<usize> = m["divisions"]
                .as_array()
                .map(|a| a.iter().filter_map(Value::as_i64).map(|i| i as usize).collect())
                .unwrap_or_default();
            let div = if div.len() == 3 {
                [div[0], div[1], div[2]]
            } else {
                [12, 2, 8]
            };
            return computer_fan_blade_tet10(&fan, blade, div).map_err(|e| match e {
                FemError::InvalidValue { key, .. } if ["divisions", "fan", "blade"].contains(&key) => {
                    diag(t, &format!("mesh.{key}"), e.to_string())
                }
                _ => diag(t, "mesh", e.to_string()),
            });
        }
        let origin = floats(m, "origin");
        let origin = if origin.is_empty() { [0.0; 3] } else { vec3_of(&origin) };
        let lengths = vec3_of(&floats(m, "lengths"));
        let div: Vec<usize> = m["divisions"]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_i64).map(|i| i as usize).collect())
            .unwrap_or_default();
        let div = [div[0], div[1], div[2]];
        let built = match str_at(m, "element") {
            "tet4" => tet_box(origin, lengths, div),
            "tet10" => tet_box(origin, lengths, div).and_then(|b| upgrade_to_tet10(&b).map(|(m, _)| m)),
            _ => hex_box(origin, lengths, div),
        };
        built.map_err(|e| diag(t, "mesh", e.to_string()))
    }

    /// F-1032 (ADR 1007 D7): the names of the node, element and surface sets a reference of the case can name, each sorted:
    /// those of the mesh as [`SolidCase::build`] reads and maps it, the node sets with the case's `node_sets` added. Used by
    /// `validate_case`; [`SolidCase::build`] does not call it.
    pub fn set_names(&self) -> Result<[Vec<String>; 3], Vec<Diagnostic>> {
        let d = self.data();
        let mesh = self.mesh(&d, &mut Vec::new()).map_err(|e| vec![e])?;
        point();
        let mesh = self.mapped(mesh).map_err(|e| vec![e])?;
        let mut nodes: Vec<String> = mesh.node_set_names().map(String::from).collect();
        nodes.extend(sorted_names(&d["node_sets"]));
        let mut elements: Vec<String> = mesh.element_set_names().map(String::from).collect();
        let mut surfaces: Vec<String> = mesh.surface_set_names().map(String::from).collect();
        for v in [&mut nodes, &mut elements, &mut surfaces] {
            v.sort();
            v.dedup();
        }
        Ok([nodes, elements, surfaces])
    }

    /// The mesh of [`SolidCase::build`] with the case's node sets added, before any material, constraint or load (F-1117,
    /// ADR 1276 D8).
    pub fn mesh_with_sets(&self) -> Result<SolidMesh, Vec<Diagnostic>> {
        self.mesh_saying(&mut Vec::new())
    }

    /// [`SolidCase::mesh_with_sets`]; what the mesh leaves out of its file goes to `said` (F-1651, ADR 1732).
    fn mesh_saying(&self, said: &mut Vec<Diagnostic>) -> Result<SolidMesh, Vec<Diagnostic>> {
        let t = &self.text;
        let d = self.data();
        let mesh = self.mesh(&d, said).map_err(|e| vec![e])?;
        point();
        let mut mesh = self.mapped(mesh).map_err(|e| vec![e])?;
        point();
        let mut errs = Vec::new();
        for name in sorted_names(&d["node_sets"]) {
            let v = &d["node_sets"][&name];
            if str_at(v, "by") != "box" {
                // F-1028 (ADR 0949 D2): a cylinder, a radius band or a surface; the box below is unchanged.
                let nodes = self.select_nodes(&mesh, &name, v);
                match nodes.and_then(|n| self.of_bodies(&mesh, &name, v, n)) {
                    Ok(mut nodes) => {
                        // ADR 1843 D4: of a half section its own nodes
                        nodes.retain(|&n| n < own_nodes(&mesh));
                        if let Err(e) = mesh.add_node_set(&name, nodes) {
                            errs.push(diag(t, &format!("node_sets.{name}"), e.to_string()));
                        }
                    }
                    Err(e) => errs.push(e),
                }
                continue;
            }
            let (lo, hi) = (floats(v, "box_min"), floats(v, "box_max"));
            let nodes: Vec<usize> = mesh
                .nodes()
                .iter()
                .enumerate()
                .take(own_nodes(&mesh))
                .filter(|(_, p)| (0..3).all(|c| p[c] >= lo[c] && p[c] <= hi[c]))
                .map(|(i, _)| i)
                .collect();
            if nodes.is_empty() {
                errs.push(diag(
                    t,
                    &format!("node_sets.{name}.box_min"),
                    format!("the box of node set '{name}' selects no node"),
                ));
                continue;
            }
            match self.of_bodies(&mesh, &name, v, nodes) {
                Ok(nodes) => {
                    if let Err(e) = mesh.add_node_set(&name, nodes) {
                        errs.push(diag(t, &format!("node_sets.{name}"), e.to_string()));
                    }
                }
                Err(e) => errs.push(e),
            }
        }
        if !errs.is_empty() {
            return Err(errs);
        }
        // the sets above are those of the mesh before the move (ADR 1757 D9)
        self.reshaped(mesh)
    }

    /// Builds the model by the library calls (ADR 0438 D4): mesh, node sets, materials, constraints, loads, each named table
    /// in ascending name order. A missing set, an empty selection, a duplicate name or a refusal of `rcfd-fem` is a
    /// diagnostic with the key and the line.
    pub fn build(&self) -> Result<SolidSetup, Vec<Diagnostic>> {
        let mut said = Vec::new();
        let mesh = self.mesh_saying(&mut said)?;
        let first = self.growth.is_some().then(|| mesh.clone());
        let mut setup = self.build_excluding(&mesh).unwrap_or_else(|| self.build_on(mesh))?;
        if let Some(first) = first {
            setup.growth = self.growth_setup(first, &setup)?;
        }
        setup.mesh_warnings = said;
        if !self.fits_later {
            self.joint_fits(&mut setup);
        }
        Ok(setup)
    }

    /// [`SolidCase::build`] on the mesh of the model (F-1120, ADR 1279 D2).
    fn build_on(&self, mut mesh: SolidMesh) -> Result<SolidSetup, Vec<Diagnostic>> {
        let t = &self.text;
        let d = self.data();
        let mut errs = Vec::new();
        errs.extend(self.shell_section_blocks(&mut mesh));
        errs.extend(self.formulations(&d, &mut mesh));
        errs.extend(self.nonlinear_formulation(&mut mesh));
        errs.extend(self.properties(&mut mesh));
        errs.extend(self.rigid_region_sets(&mut mesh));
        let list = |names: Vec<&str>| names.join(", ");
        let mut model = SolidModel::new(mesh);
        self.nonlinear_stabilisation(&mut model);
        for name in sorted_names(&d["materials"]) {
            let v = &d["materials"][&name];
            let set = str_at(v, "element_set");
            let path = format!("materials.{name}");
            if self.only_in_sections("materials", &name) {
                // ADR 1288 D3; a refusal of its values is reported here, at its key
                if let Err(e) = isotropic_material(v) {
                    errs.push(diag(t, &path, e.to_string()));
                }
                continue;
            }
            if model.mesh().element_set(set).is_none() {
                let known = list(model.mesh().element_set_names().collect());
                errs.push(diag(
                    t,
                    &format!("{path}.element_set"),
                    format!("element set '{set}' does not exist (element sets: {known})"),
                ));
                continue;
            }
            let hyper = str_at(v, "kind") == "hyperelastic";
            let mat = if hyper {
                // ADR 0864 D1: the energy of the hyperelastic material.
                let kappa = f64_at(v, "kappa");
                let energy = if str_at(v, "energy") == "mooney_rivlin" {
                    HyperelasticEnergy::mooney_rivlin(f64_at(v, "c10"), f64_at(v, "c01"), kappa)
                } else {
                    HyperelasticEnergy::neo_hookean(f64_at(v, "mu"), kappa)
                };
                energy.and_then(|e| Material::hyperelastic(e, f64_at(v, "density")))
            } else {
                isotropic_material(v)
            };
            // F-1575 (ADR 1669): the tables of `[temperature.materials.<name>]`.
            let mat = match mat.map(|m| self.with_tables(&name, m)) {
                Ok(Err(e)) => {
                    errs.push(e);
                    continue;
                }
                Ok(Ok(m)) => Ok(m),
                Err(e) => Err(e),
            };
            match mat.and_then(|m| model.add_material(set, m)) {
                Ok(()) => {}
                // ADR 0864 D1: a refusal of the energy at the key the library names.
                Err(e @ FemError::InvalidMaterial { key, .. })
                    if hyper && ["mu", "kappa", "c10", "c01"].contains(&key) =>
                {
                    errs.push(diag(t, &format!("{path}.{key}"), e.to_string()))
                }
                Err(e) => errs.push(diag(t, &path, e.to_string())),
            }
        }
        errs.extend(self.orthotropic_materials(&mut model));
        errs.extend(self.rate_materials(&mut model));
        errs.extend(self.shell_section_materials(&mut model));
        // F-1122 (ADR 1282 D2): the structure in place of the whole mesh.
        let load_only = match self.load_only(&mut model) {
            Ok(l) => l,
            Err(e) => {
                errs.extend(e);
                return Err(errs);
            }
        };
        let mut constraint_sets = Vec::new();
        for name in sorted_names(&d["constraints"]) {
            let v = &d["constraints"][&name];
            let set = str_at(v, "set");
            let path = format!("constraints.{name}");
            if model.mesh().node_set(set).is_none() {
                let known = list(model.mesh().node_set_names().collect());
                errs.push(diag(
                    t,
                    &format!("{path}.set"),
                    format!("node set '{set}' does not exist (node sets: {known})"),
                ));
                continue;
            }
            constraint_sets.push((name.clone(), set.to_string()));
            for c in v["components"].as_array().into_iter().flatten() {
                let component = match c.as_str() {
                    Some("y") => 1,
                    Some("z") => 2,
                    _ => 0,
                };
                if let Err(e) = model.add_constraint(Constraint::displacement(set, component, f64_at(v, "value"))) {
                    errs.push(diag(t, &path, e.to_string()));
                }
            }
            errs.extend(self.hold_rotations(&mut model, &name, set));
        }
        rcfd_fem::half_section::hold_in_section(&mut model);
        errs.extend(self.model_data(&mut model));
        errs.extend(self.advanced_sets(&model));
        // ADR 0797 D2: the model without its loads and the loads by name, for the load patterns of a reduction.
        let patterns = strings(&d["reduction"], "load_patterns");
        let by_name = self.given("fatigue")
            || self.given("random_vibration.patterns")
            || self.growth.is_some()
            || self.layout.is_some();
        let unloaded = (!patterns.is_empty() || by_name).then(|| model.clone());
        let mut named_loads: Vec<(String, Load)> = Vec::new();
        let mut surface_forces = Map::new();
        let before_loads = errs.len();
        for name in sorted_names(&d["loads"]) {
            let v = &d["loads"][&name];
            let set = str_at(v, "set");
            let path = format!("loads.{name}");
            let kind = str_at(v, "kind");
            let mesh = load_only::load_mesh(load_only.as_ref(), &model);
            let missing = match kind {
                "traction" | "pressure" | surface_force::KIND => mesh.surface_set(set).is_none().then(|| {
                    let known = list(mesh.surface_set_names().collect());
                    format!("surface set '{set}' does not exist (surface sets: {known})")
                }),
                "nodal_force" => mesh.node_set(set).is_none().then(|| {
                    let known = list(mesh.node_set_names().collect());
                    format!("node set '{set}' does not exist (node sets: {known})")
                }),
                _ => None,
            };
            if let Some(m) = missing {
                errs.push(diag(t, &format!("{path}.set"), m));
                continue;
            }
            let load = match kind {
                "traction" => Load::traction(set, vec3_of(&floats(v, "traction"))),
                "pressure" => Load::pressure(set, f64_at(v, "pressure")),
                "nodal_force" => Load::nodal_force(set, vec3_of(&floats(v, "force"))),
                surface_force::KIND => match surface_force::traction(mesh, set, vec3_of(&floats(v, "force"))) {
                    Ok((load, entry)) => {
                        surface_forces.insert(name.clone(), entry);
                        load
                    }
                    Err(m) => {
                        errs.push(diag(t, &format!("{path}.set"), m));
                        continue;
                    }
                },
                "centrifugal" => {
                    let origin = floats(v, "origin");
                    let origin = if origin.is_empty() { [0.0; 3] } else { vec3_of(&origin) };
                    Load::centrifugal(vec3_of(&floats(v, "axis")), origin, f64_at(v, "speed"))
                }
                _ => Load::gravity(vec3_of(&floats(v, "acceleration"))),
            };
            let load = match load_only::mapped(load_only.as_ref(), load) {
                Ok(l) => l,
                Err(m) => {
                    errs.push(diag(t, &format!("{path}.set"), m));
                    continue;
                }
            };
            if unloaded.is_some() {
                named_loads.push((name.clone(), load.clone()));
            }
            if let Err(e) = model.add_load(load) {
                errs.push(diag(t, &path, e.to_string()));
            }
        }
        let loads_built = errs.len() == before_loads;
        // F-1041 (ADR 1293 D6): `loads.<name>.torque_free`.
        if self.torque_free() {
            model.set_layup_first_moment_force(true);
        }
        // ADR 0785 D1, D3: the part files and the node sets they attach to, in ascending order of the names.
        let mut superelements = Vec::new();
        let names = sorted_names(&d["superelements"]);
        if !names.is_empty() {
            let mesh = model.mesh();
            let nodes = mesh.nodes();
            let tol = match_tolerance(mesh);
            let near = |p: &Vec3, h: usize| (0..3).all(|c| (nodes[h][c] - p[c]).abs() <= tol);
            for name in names {
                let v = &d["superelements"][&name];
                let path = format!("superelements.{name}");
                let (file, set) = (str_at(v, "file"), str_at(v, "set"));
                let file_path = self.base_dir.join(file);
                let part = match ReducedPart::read(&file_path) {
                    Ok(p) => Some(p),
                    Err(e) => {
                        errs.push(diag(
                            t,
                            &format!("{path}.file"),
                            format!("{}: {e}", file_path.display()),
                        ));
                        None
                    }
                };
                let Some(set_nodes) = mesh.node_set(set) else {
                    let known = list(mesh.node_set_names().collect());
                    errs.push(diag(
                        t,
                        &format!("{path}.set"),
                        format!("node set '{set}' does not exist (node sets: {known})"),
                    ));
                    continue;
                };
                let Some(part) = part else { continue };
                let boundary = part.boundary();
                if let Some(b) = boundary
                    .iter()
                    .find(|b| !set_nodes.iter().any(|&h| near(&b.position, h)))
                {
                    errs.push(diag(
                        t,
                        &format!("{path}.set"),
                        format!(
                            "the part's boundary node {} at {:?} has no node of the set '{set}' within {tol:e}",
                            b.node, b.position
                        ),
                    ));
                    continue;
                }
                let loose = set_nodes
                    .iter()
                    .filter(|&&h| !boundary.iter().any(|b| near(&b.position, h)))
                    .count();
                if loose > 0 {
                    errs.push(diag(
                        t,
                        &format!("{path}.set"),
                        format!(
                            "{loose} of the {} nodes of the set '{set}' are at no boundary node of the part: the part \
                             does not hold them",
                            set_nodes.len()
                        ),
                    ));
                    continue;
                }
                superelements.push(SuperelementEntry {
                    name,
                    file: file.to_string(),
                    path: file_path,
                    set: set.to_string(),
                    part,
                });
            }
        }
        // ADR 0785 D2: the reduction asked instead of an analysis.
        let reduction = if self.given("reduction") {
            let r = &d["reduction"];
            let interface = str_at(r, "interface");
            let interface_known = model.mesh().node_set(interface).is_some();
            if !interface_known {
                let known = list(model.mesh().node_set_names().collect());
                errs.push(diag(
                    t,
                    "reduction.interface",
                    format!("node set '{interface}' does not exist (node sets: {known})"),
                ));
            }
            let mut options = CmsOptions::new(r["modes"].as_i64().unwrap_or(0) as usize)
                .interface_enrichment(r["interface_enrichment"].as_i64().unwrap_or(0) as usize);
            // ADR 0797: the cutoff, the load's residual vector and the load patterns, in the order of the list.
            if self.given("reduction.cutoff") {
                options = options.cutoff(f64_at(r, "cutoff"));
            }
            let residual = r["residual_vectors"].as_bool().unwrap_or(false);
            options = options.residual_vectors(residual);
            let no_vector = |what: &str| {
                format!(
                    "{what} no interior part (nothing outside the interface and the constraints): there is no vector to add"
                )
            };
            if residual && interface_known && loads_built {
                // A refusal of the load vector is left to the reduction, which reports it.
                if nodal_load_vector(&model, &[]).is_ok_and(|f| !has_interior_part(&model, interface, &f)) {
                    errs.push(diag(
                        t,
                        "reduction.residual_vectors",
                        no_vector("the loads of the case have"),
                    ));
                }
            }
            let key = "reduction.load_patterns";
            for name in &patterns {
                if d["loads"].get(name).is_none() {
                    let known = sorted_names(&d["loads"]).join(", ");
                    errs.push(diag(t, key, format!("load '{name}' does not exist (loads: {known})")));
                    continue;
                }
                let load = named_loads.iter().find(|(n, _)| n == name).map(|(_, l)| l.clone());
                let (Some(load), Some(mut single), true) = (load, unloaded.clone(), loads_built) else {
                    continue;
                };
                match single.add_load(load).and_then(|()| nodal_load_vector(&single, &[])) {
                    Ok(p) if interface_known && !has_interior_part(&model, interface, &p) => {
                        errs.push(diag(t, key, no_vector(&format!("load '{name}' has"))));
                    }
                    Ok(p) => options = options.load_pattern(p),
                    Err(e) => errs.push(diag(t, key, e.to_string())),
                }
            }
            Some(ReductionSetup {
                interface: interface.to_string(),
                options,
                file: str_at(r, "file").to_string(),
            })
        } else {
            None
        };
        let mut time_random = self.part2_setup(&model, unloaded.as_ref(), &named_loads, &mut errs);
        if errs.is_empty() {
            errs = self.shell_model_errors(&model);
        }
        if !errs.is_empty() {
            return Err(errs);
        }
        let mut speed_history = self.speed_history()?;
        let mut speed_history_source = None;
        // F-1074 (ADR 1300 D1): the motion history it names is read here
        if let Some(h) = speed_history.clone().filter(|_| self.speed_history_is_reference()) {
            let (h, source) = self.read_reference(h, model.mesh()).map_err(|d| vec![d])?;
            (speed_history, speed_history_source) = (Some(h), Some(source));
        }
        let refused = speed_history::prestress_errors(&self.text, &model, speed_history.as_ref());
        if !refused.is_empty() {
            return Err(refused);
        }
        let shell_sections = self.shell_sections_report(model.mesh());
        let mode_stress = self.mode_stress_setup(&model)?;
        // F-1659 (ADR 1741): the finished run is looked up before its temperature is a load
        let (cut_out, heat) = self.cut_out_setup(&model, &constraint_sets)?.unzip();
        let temperature = self.temperature_setup(&mut model, heat.flatten())?;
        let held = cut_out.as_ref().map_or(&[][..], |c| &c.prescribed);
        let own = model.constraints().len();
        let mut flat_faces = self.flat_faces_setup(&mut model)?;
        let bodies = self.bodies_setup(&mut model, held)?;
        flat_faces::add_oblique(&mut flat_faces, &mut model, own)
            .map_err(|e| vec![bodies::at_table(t, flat_faces::TABLE, e.to_string())])?;
        if let Some(b) = bodies.as_ref().filter(|_| !flat_faces.is_empty()) {
            // the rows of the oblique faces were not there yet when the sections were looked at
            b.sections_on(t, &model)?;
        }
        flat_faces::carry_motions(&mut flat_faces, &model);
        flat_faces::neighbours(&mut flat_faces, &model);
        states_contact::prepare(&mut time_random, &model.constraints()[own..], bodies.as_ref())
            .and_then(|()| flat_faces::prepare(&mut time_random, &flat_faces))
            .map_err(|e| vec![diag(t, "fatigue.states", e.to_string())])?;
        let yielding = self.yielding_setup(&model)?;
        let growth_cases = self.growth_cases(unloaded.as_ref(), &named_loads)?;
        let field =
            rcfd_fem::thermal::temperature_field(&model).map_err(|e| vec![diag(t, "temperature", e.to_string())])?;
        let layout = self.layout_setup(unloaded.as_ref(), &named_loads, field)?;
        let o = &d["output"];
        let mut setup = SolidSetup {
            model,
            analysis: flat_faces::analysis(
                bodies::analysis(self.analysis(), bodies.as_ref(), self.half_section.is_some()),
                &flat_faces,
            ),
            constraint_sets,
            title: str_at(&d, "title").to_string(),
            vtu: str_at(o, "vtu").to_string(),
            report: str_at(o, "report").to_string(),
            superelements,
            reduction,
            intermediate: self.intermediate_analysis(),
            dynamic: self.dynamic_analysis(),
            nonlinear: self.nonlinear_setup(),
            nl_transient: self.nl_transient_setup(),
            advanced: self.advanced_analysis(),
            time_random,
            speed_history,
            speed_history_source,
            load_only: load_only.map(|l| l.report),
            surface_forces: (!surface_forces.is_empty()).then_some(Value::Object(surface_forces)),
            shell_sections,
            mode_stress,
            temperature,
            bodies,
            stress_error: self.stress_error_setup(),
            yielding,
            cut_out,
            flat_faces,
            growth: None,
            growth_cases,
            layout,
            ply_request: self.ply_request(),
            names: self.result_names(),
            mesh_warnings: Vec::new(),
            material_names: self.material_names(),
            text: self.text.clone(),
        };
        let mut refused = before::refused(&setup);
        refused.extend(solver::settle(&mut setup));
        if refused.is_empty() {
            refused.extend(before::strengths(&setup));
        }
        if refused.is_empty() {
            Ok(setup)
        } else {
            Err(refused)
        }
    }
}

/// The tolerance of the attachment of a part: `MATCH_TOLERANCE` of the largest extent of the host mesh (1 for a mesh
/// without extent), as `SuperelementModel::new` takes it (ADR 0536).
/// The keys of the node set selectors and the selectors each belongs to (F-1028, ADR 0949 D1).
const SELECTOR_KEYS: [(&str, &str); 9] = [
    ("box_min", "box"),
    ("box_max", "box"),
    ("origin", "cylinder or radius_band"),
    ("axis", "cylinder or radius_band"),
    ("radius", "cylinder"),
    ("axial", "cylinder"),
    ("r_min", "radius_band"),
    ("r_max", "radius_band"),
    ("surface", "surface"),
];

/// `(h, r)` of the point `p` about the unit axis `a` through `o`: `d = p - o`, `h = d . a`, `r = |d - h a|` (ADR 0949 D2,
/// the definition of F-1027's selectors).
fn axial_radial(p: Vec3, o: Vec3, a: Vec3) -> (f64, f64) {
    let d = [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
    let h = d[0] * a[0] + d[1] * a[1] + d[2] * a[2];
    let q = [d[0] - h * a[0], d[1] - h * a[1], d[2] - h * a[2]];
    (h, (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt())
}

/// `origin` (empty: the origin) and the unit `axis` (empty: `[0, 0, 1]`) of a cylinder or radius band node set.
fn origin_and_axis(v: &Value) -> (Vec3, Vec3) {
    let o = floats(v, "origin");
    let o = if o.len() == 3 { vec3_of(&o) } else { [0.0; 3] };
    let a = floats(v, "axis");
    let a = if a.len() == 3 { vec3_of(&a) } else { [0.0, 0.0, 1.0] };
    let n = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    (o, [a[0] / n, a[1] / n, a[2] / n])
}

impl SolidCase {
    /// The keys of a node set's selector (ADR 0949 D3): keys of another selector, missing and invalid parameters.
    fn selector_errors(&self, name: &str, v: &Value) -> Vec<Diagnostic> {
        self.selector_errors_at(&format!("node_sets.{name}"), v)
    }

    /// [`SolidCase::selector_errors`] for the selector `v` at the key `at`.
    fn selector_errors_at(&self, at: &str, v: &Value) -> Vec<Diagnostic> {
        let t = &self.text;
        let by = str_at(v, "by");
        let p = |k: &str| format!("{at}.{k}");
        let mut out = Vec::new();
        for (k, owners) in SELECTOR_KEYS {
            if self.given(&p(k)) && !owners.split(" or ").any(|o| o == by) {
                out.push(diag(t, &p(k), format!("applies to by = {owners}")));
            }
        }
        let need = |out: &mut Vec<Diagnostic>, k: &str, what: &str| {
            if !self.given(&p(k)) {
                out.push(diag(t, &p(k), format!("required: {what}")));
            }
        };
        let finite = |x: &[f64]| x.iter().all(|c| c.is_finite());
        if by == "cylinder" || by == "radius_band" {
            let o = floats(v, "origin");
            if !(o.is_empty() || o.len() == 3) {
                out.push(diag(t, &p("origin"), format!("expected 3 values, got {}", o.len())));
            } else if !finite(&o) {
                out.push(diag(t, &p("origin"), "not finite"));
            }
            let a = floats(v, "axis");
            if !(a.is_empty() || a.len() == 3) {
                out.push(diag(t, &p("axis"), format!("expected 3 values, got {}", a.len())));
            } else if !finite(&a) {
                out.push(diag(t, &p("axis"), "not finite"));
            } else if a.len() == 3 && a.iter().all(|&c| c == 0.0) {
                out.push(diag(t, &p("axis"), "the axis is the zero vector"));
            }
        }
        if by == "cylinder" {
            need(&mut out, "radius", "the radius of the cylinder");
            let r = f64_at(v, "radius");
            if self.given(&p("radius")) && !(r.is_finite() && r > 0.0) {
                out.push(diag(t, &p("radius"), "a finite radius above 0"));
            }
            if self.given(&p("axial")) {
                let h = floats(v, "axial");
                if !(h.len() == 2 && finite(&h) && h[0] < h[1]) {
                    out.push(diag(t, &p("axial"), "two finite lengths [h0, h1] with h0 < h1"));
                }
            }
        }
        if by == "radius_band" {
            need(&mut out, "r_min", "the inner radius of the band");
            need(&mut out, "r_max", "the outer radius of the band");
            let (lo, hi) = (f64_at(v, "r_min"), f64_at(v, "r_max"));
            if self.given(&p("r_min")) && !(lo.is_finite() && lo >= 0.0) {
                out.push(diag(t, &p("r_min"), "a finite radius of 0 or more"));
            } else if self.given(&p("r_max")) && !(hi.is_finite() && hi > lo) {
                out.push(diag(t, &p("r_max"), "a finite radius above r_min"));
            }
        }
        if by == "surface" {
            need(&mut out, "surface", "the name of a surface set of the mesh");
            if self.given(&p("surface")) && str_at(v, "surface").is_empty() {
                out.push(diag(t, &p("surface"), "the name of a surface set, not empty"));
            }
        }
        out
    }

    /// The nodes of a cylinder, radius band or surface node set (ADR 0949 D2), ascending; an empty selection or a surface
    /// set the mesh does not hold is a diagnostic at its key.
    fn select_nodes(&self, mesh: &SolidMesh, name: &str, v: &Value) -> Result<Vec<usize>, Diagnostic> {
        let t = &self.text;
        let p = |k: &str| format!("node_sets.{name}.{k}");
        let by = str_at(v, "by");
        if by == "surface" {
            let s = str_at(v, "surface");
            return mesh.surface_set_nodes(s).map_err(|_| {
                let known: Vec<&str> = mesh.surface_set_names().collect();
                diag(
                    t,
                    &p("surface"),
                    format!(
                        "node set '{name}': the mesh has no surface set '{s}' (it has: {})",
                        known.join(", ")
                    ),
                )
            });
        }
        let (o, a) = origin_and_axis(v);
        let cylinder = by == "cylinder";
        let radius = f64_at(v, "radius");
        let axial = floats(v, "axial");
        let axial = (axial.len() == 2).then(|| (axial[0], axial[1]));
        let (r_min, r_max) = (f64_at(v, "r_min"), f64_at(v, "r_max"));
        let nodes: Vec<usize> = mesh
            .nodes()
            .iter()
            .enumerate()
            .filter(|(_, x)| {
                let (h, r) = axial_radial(**x, o, a);
                if cylinder {
                    r <= radius
                        && match axial {
                            Some((h0, h1)) => h0 <= h && h <= h1,
                            None => true,
                        }
                } else {
                    r_min <= r && r <= r_max
                }
            })
            .map(|(i, _)| i)
            .collect();
        if nodes.is_empty() {
            let (what, key) = if cylinder {
                ("cylinder", "radius")
            } else {
                ("radius band", "r_min")
            };
            return Err(diag(
                t,
                &p(key),
                format!("the {what} of node set '{name}' selects no node"),
            ));
        }
        Ok(nodes)
    }
}

fn match_tolerance(mesh: &SolidMesh) -> f64 {
    let nodes = mesh.nodes();
    let mut extent = 0.0f64;
    for axis in 0..3 {
        let lo = nodes.iter().fold(f64::INFINITY, |a, p| a.min(p[axis]));
        let hi = nodes.iter().fold(f64::NEG_INFINITY, |a, p| a.max(p[axis]));
        if hi >= lo {
            extent = extent.max(hi - lo);
        }
    }
    MATCH_TOLERANCE * if extent > 0.0 { extent } else { 1.0 }
}

/// Whether a load vector over the mesh equations has a non-zero entry at an unknown that is neither of the interface nor
/// constrained (ADR 0797 D3: the interior load of a reduction).
fn has_interior_part(model: &SolidModel, interface: &str, load: &[f64]) -> bool {
    let mesh = model.mesh();
    let dofs = model.dof_map();
    let in_set = |set: &str, node: usize| mesh.node_set(set).is_some_and(|s| s.contains(&node));
    let held = |node: usize, c: usize| {
        in_set(interface, node)
            || model.constraints().iter().any(|k| {
                matches!(k, Constraint::Displacement { set, component, .. } if *component == c && in_set(set, node))
            })
    };
    load.iter()
        .enumerate()
        .any(|(e, v)| *v != 0.0 && dofs.node_component(e).is_some_and(|(node, c)| !held(node, c)))
}

/// The problem of a refusal of `reduce`: a refused cutoff at its key (ADR 0797 D3), any other at the table.
fn reduction_diag(text: &str, e: &FemError) -> Diagnostic {
    let path = match e {
        FemError::InvalidValue { key: "cutoff", .. } => "reduction.cutoff",
        _ => "reduction",
    };
    diag(text, path, e.to_string())
}

/// A problem at the key `superelements`, on the line of its first table.
fn superelements_diag(setup: &SolidSetup, message: String) -> Diagnostic {
    let first = setup.superelements.first().map_or("", |e| e.name.as_str());
    Diagnostic {
        path: "superelements".to_string(),
        line: line_of(&setup.text, &format!("superelements.{first}")),
        message,
    }
}

/// The refusal of a case with a table of ADR 0785 by an entry whose result cannot hold its outcome.
fn other_entry(setup: &SolidSetup) -> Option<Diagnostic> {
    let message =
        "this case is run by run_solid_case_any (the result of this entry holds a static or a modal outcome of \
                   the model alone)";
    if setup.growth.is_some() {
        return Some(diag(&setup.text, growth::TABLE, message));
    }
    if setup.layout.is_some() {
        return Some(diag(&setup.text, layout::TABLE, message));
    }
    if let Some(a) = &setup.time_random {
        return Some(diag(&setup.text, a.table(), message));
    }
    if let Some(a) = &setup.advanced {
        return Some(diag(&setup.text, a.table(), message));
    }
    if let Some(a) = &setup.dynamic {
        return Some(diag(&setup.text, a.table(), message));
    }
    if setup.nonlinear.is_some() {
        Some(diag(&setup.text, "nonlinear", message))
    } else if setup.reduction.is_some() {
        Some(diag(&setup.text, "reduction", message))
    } else if !setup.superelements.is_empty() {
        Some(superelements_diag(setup, message.to_string()))
    } else {
        setup
            .intermediate
            .as_ref()
            .map(|a| diag(&setup.text, a.table(), message))
    }
}

/// Runs a built case with superelements (no file written): the parts attached in their order, then the static solve or
/// the modal analysis of the combined model (ADR 0785 D4).
pub fn run_superelements(setup: SolidSetup) -> Result<SuperRun, Vec<Diagnostic>> {
    telling_floor(|| solve_superelements(setup), |r| &mut r.report)
}

fn solve_superelements(setup: SolidSetup) -> Result<SuperRun, Vec<Diagnostic>> {
    let mut model =
        SuperelementModel::new(setup.model.clone()).map_err(|e| vec![superelements_diag(&setup, e.to_string())])?;
    for entry in &setup.superelements {
        model.add_part(entry.part.clone()).map_err(|e| {
            vec![diag(
                &setup.text,
                &format!("superelements.{}", entry.name),
                e.to_string(),
            )]
        })?;
    }
    let outcome = match &setup.analysis {
        SolidAnalysis::Static(_) => SuperOutcome::Static(
            model
                .solve_static(None)
                .map_err(|e| vec![diag(&setup.text, "solver", e.to_string())])?,
        ),
        SolidAnalysis::Modal(o) => SuperOutcome::Modal(
            model
                .modal_analysis(o)
                .map_err(|e| vec![diag(&setup.text, "analysis", e.to_string())])?,
        ),
    };
    let report = super_report_json(&setup, &model, &outcome);
    Ok(SuperRun {
        setup,
        model,
        outcome,
        report,
        written: Vec::new(),
    })
}

/// The JSON report of a run with superelements (ADR 0785 D6).
fn super_report_json(setup: &SolidSetup, model: &SuperelementModel, outcome: &SuperOutcome) -> Value {
    let mesh = setup.model.mesh();
    let mut r = Map::new();
    r.insert("format".into(), json!(REPORT_FORMAT));
    r.insert("title".into(), json!(setup.title));
    r.insert(
        "mesh".into(),
        json!({"nodes": mesh.nodes().len(), "elements": mesh.n_elements()}),
    );
    surface_force::add_to_report(&mut r, setup);
    by_material::add_to_report(&mut r, setup);
    mesh_order::add_to_report(&mut r, setup);
    let parts: Vec<Value> = setup
        .superelements
        .iter()
        .enumerate()
        .map(|(p, e)| {
            json!({"name": e.name, "file": e.file, "set": e.set,
                   "boundary_unknowns": e.part.n_boundary(),
                   "generalised_coordinates": e.part.n_reduced() - e.part.n_boundary(),
                   "offset": model.part_offset(p)})
        })
        .collect();
    match outcome {
        SuperOutcome::Static(s) => {
            r.insert("analysis".into(), json!("static"));
            let dofs = setup.model.dof_map();
            let n = mesh.nodes().len();
            let at = |node: usize, c: usize| dofs.equation(node, c).map_or(0.0, |e| s.host_displacement[e]);
            let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
            for node in 0..n {
                for c in 0..3 {
                    lo[c] = lo[c].min(at(node, c));
                    hi[c] = hi[c].max(at(node, c));
                }
            }
            let (mag, mag_node) =
                max_by_index((0..n).map(|node| (0..3).map(|c| at(node, c).powi(2)).sum::<f64>().sqrt()));
            r.insert(
                "displacement".into(),
                json!({"max_magnitude": mag, "max_magnitude_node": mag_node, "min": lo, "max": hi}),
            );
            r.insert("solver".into(), json!({"name": "skyline-ldlt"}));
        }
        SuperOutcome::Modal(m) => {
            r.insert("analysis".into(), json!("modal"));
            let frequencies: Vec<f64> = m
                .eigenvalues
                .iter()
                .map(|l| l.max(0.0).sqrt() / (2.0 * std::f64::consts::PI))
                .collect();
            r.insert("frequencies".into(), json!(frequencies));
            r.insert("eigenvalues".into(), json!(m.eigenvalues));
            r.insert("solver".into(), json!({"name": "subspace"}));
        }
    }
    r.insert("superelements".into(), Value::Array(parts));
    r.insert("unknowns".into(), json!(model.n_unknowns()));
    Value::Object(r)
}

/// The `.vtu` text of a run with superelements: the host mesh with the point array `displacement` (static) or one array
/// `mode_<k>` per mode, the host's part of it (ADR 0785 D6).
pub fn super_vtu_string(run: &SuperRun) -> rcfd_core::Result<String> {
    let model = &run.setup.model;
    let dofs = model.dof_map();
    let n = model.mesh().nodes().len();
    let per_node = |x: &[f64]| -> Vec<f64> {
        (0..n)
            .flat_map(|node| (0..3).map(move |c| (node, c)))
            .map(|(node, c)| dofs.equation(node, c).map_or(0.0, |e| x[e]))
            .collect()
    };
    let (names, values): (Vec<String>, Vec<Vec<f64>>) = match &run.outcome {
        SuperOutcome::Static(s) => (vec!["displacement".to_string()], vec![per_node(&s.host_displacement)]),
        SuperOutcome::Modal(m) => (
            (1..=m.vectors.len()).map(|k| format!("mode_{k}")).collect(),
            m.vectors
                .iter()
                .map(|z| per_node(&run.model.host_displacement(z)))
                .collect(),
        ),
    };
    point_arrays_vtu(model, &names, &values)
}

/// The isotropic elastic material of a `[materials.<name>]` table.
fn isotropic_material(v: &Value) -> rcfd_fem::Result<Material> {
    Material::isotropic_elastic(
        f64_at(v, "youngs_modulus"),
        f64_at(v, "poisson_ratio"),
        f64_at(v, "density"),
        f64_at(v, "expansion"),
    )
}

/// How the warning of a result taken at the rounding floor begins (ADR 1607 D4).
pub const AT_FLOOR: &str = "the modes were taken at the rounding floor of the model";

/// Runs `solve`, which may take modes at the rounding floor of the model, and says it in the `warnings` of the report where
/// it did (ADR 1607 D4).
fn telling_floor<R>(
    solve: impl FnOnce() -> Result<R, Vec<Diagnostic>>,
    report: impl FnOnce(&mut R) -> &mut Value,
) -> Result<R, Vec<Diagnostic>> {
    let (run, taken) = taking_at_floor(solve);
    let mut run = run?;
    let worst = taken.iter().max_by(|a, b| a.residual.total_cmp(&b.residual));
    if let (Some(w), Value::Object(r)) = (worst, report(&mut run)) {
        let m = format!(
            "{AT_FLOOR}: after {} iterations their largest relative residual is \
             {:e}, above the tolerance {:e} asked; residual_test = \"backward\" measures it against the size of the matrices",
            w.iterations, w.residual, w.tolerance
        );
        shell_sections::warn(r, m);
    }
    Ok(run)
}

/// Runs a built case (no file written). A case with a table of ADR 0785 is refused: [`run_solid_case_any`] runs it.
/// So is one with `[mode_stress]`, whose fields are written with the files.
pub fn run(setup: SolidSetup) -> Result<SolidRun, Vec<Diagnostic>> {
    if setup.mode_stress.is_some() {
        return Err(vec![diag(
            &setup.text,
            "mode_stress",
            "this case is run by run_solid_case_any, which writes the stress of the mode",
        )]);
    }
    run_setup(setup)
}

fn run_setup(setup: SolidSetup) -> Result<SolidRun, Vec<Diagnostic>> {
    telling_floor(|| solve_setup(setup), |r| &mut r.report)
}

fn solve_setup(mut setup: SolidSetup) -> Result<SolidRun, Vec<Diagnostic>> {
    if let Some(d) = other_entry(&setup) {
        return Err(vec![d]);
    }
    temperature::solve_heat(&mut setup)?;
    flat_faces::add_forces(&mut setup)?;
    let contact = bodies::solve_contacts(&mut setup)?;
    let outcome = match &setup.analysis {
        SolidAnalysis::Static(o) => {
            let (result, report) = match contact {
                Some(solved) => solved,
                None => solve_static_report(&setup.model, cut_out::prescribed(&setup), &[], o)
                    .map_err(|e| vec![diag(&setup.text, temperature::key_of(&setup, &e), e.to_string())])?,
            };
            let result = half_section::whole_rings(&setup.model, result)
                .map_err(|e| vec![diag(&setup.text, "half_section", e.to_string())])?;
            SolidOutcome::Static { result, report }
        }
        SolidAnalysis::Modal(o) => SolidOutcome::Modal(
            modal_analysis(&setup.model, o).map_err(|e| vec![diag(&setup.text, "analysis", e.to_string())])?,
        ),
    };
    stress_error::of_static(&mut setup, &outcome)?;
    if let SolidOutcome::Static { result, .. } = &outcome {
        bodies::press_ties(&mut setup, result)?;
    }
    let report = report_json(&setup, &outcome).map_err(|e| vec![diag(&setup.text, "output.report", e)])?;
    Ok(SolidRun {
        setup,
        outcome,
        report,
        written: Vec::new(),
    })
}

fn max_by_index(values: impl Iterator<Item = f64>) -> (f64, Option<usize>) {
    let mut best = (f64::NEG_INFINITY, None);
    for (i, v) in values.enumerate() {
        if v.is_finite() && (best.1.is_none() || v > best.0) {
            best = (v, Some(i));
        }
    }
    best
}

/// The JSON report of a run (ADR 0438 D6).
fn report_json(setup: &SolidSetup, outcome: &SolidOutcome) -> Result<Value, String> {
    let model = &setup.model;
    let mesh = model.mesh();
    let mut r = Map::new();
    r.insert("format".into(), json!(REPORT_FORMAT));
    r.insert("title".into(), json!(setup.title));
    r.insert(
        "mesh".into(),
        json!({"nodes": own_nodes(mesh), "elements": mesh.n_elements()}),
    );
    half_section::add_to_report(&mut r, setup);
    surface_force::add_to_report(&mut r, setup);
    by_material::add_to_report(&mut r, setup);
    load_only::add_to_report(&mut r, setup);
    shell_sections::add_to_report(&mut r, setup);
    temperature::add_to_report(&mut r, setup);
    bodies::add_to_report(&mut r, setup);
    yielding::add_to_report(&mut r, setup);
    mesh_order::add_to_report(&mut r, setup);
    let faces = match outcome {
        SolidOutcome::Static { result, .. } => {
            let solved = (model, result.displacement_values(), result.reactions());
            flat_faces::report(&setup.flat_faces, Some(solved))
        }
        SolidOutcome::Modal(_) => flat_faces::report(&setup.flat_faces, None),
    };
    if let Some(v) = faces {
        r.insert("flat_faces".into(), v);
    }
    if let SolidOutcome::Static { result, .. } = outcome {
        let solved = (None, model, result.displacement_values());
        flat_faces::add_steps(&mut r, &setup.flat_faces, &[solved]);
    }
    match outcome {
        SolidOutcome::Static { result, report } => {
            r.insert("analysis".into(), json!("static"));
            let n = own_nodes(mesh);
            let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
            for node in 0..n {
                let u = result.displacement(node);
                for c in 0..3.min(u.len()) {
                    lo[c] = lo[c].min(u[c]);
                    hi[c] = hi[c].max(u[c]);
                }
            }
            let (mag, mag_node) = max_by_index((0..n).map(|node| {
                let u = result.displacement(node);
                u.iter().take(3).map(|x| x * x).sum::<f64>().sqrt()
            }));
            r.insert(
                "displacement".into(),
                json!({"max_magnitude": mag, "max_magnitude_node": mag_node, "min": lo, "max": hi}),
            );
            if setup.shell_sections.is_some() {
                r.insert("shell_resultants".into(), shell_sections::resultants(model, result)?);
                if let Some(v) = shell_sections::ply_results::report(setup, result)? {
                    r.insert("ply_results".into(), v);
                }
                shell_sections::warn_of_solids(&mut r, model);
            } else {
                let f = solid_fields(model, result).map_err(|e| e.to_string())?;
                let (vm, vm_node) = max_by_index(f.von_mises.iter().copied());
                let (evm, evm_el) = max_by_index(f.element_stress.chunks(6).map(|s| {
                    let s: [f64; 6] = [s[0], s[1], s[2], s[3], s[4], s[5]];
                    von_mises(&s)
                }));
                r.insert(
                    "stress".into(),
                    json!({"von_mises_max": vm, "von_mises_max_node": vm_node,
                           "element_von_mises_max": evm, "element_von_mises_max_element": evm_el}),
                );
                by_material::static_stress(&mut r, setup, result)?;
                stress_error::add_to_report(&mut r, setup.stress_error.as_ref());
            }
            let mut reactions = Map::new();
            if let Some(re) = result.reactions() {
                let dofs = result.dofs();
                let half = half_section::of(model);
                let sum = |nodes: &mut dyn Iterator<Item = usize>| {
                    let mut s = [0.0; 3];
                    for node in nodes {
                        for (c, sc) in s.iter_mut().enumerate() {
                            if let Some(eq) = dofs.equation(node, c) {
                                *sc += re[eq];
                            }
                        }
                    }
                    // ADR 1843 D8: the radial forces of a ring have no resultant
                    half.map_or(s, |h| [0, 1, 2].map(|c| if c == h.axis() { s[c] } else { 0.0 }))
                };
                for (name, set) in &setup.constraint_sets {
                    let nodes = mesh.node_set(set).unwrap_or(&[]);
                    reactions.insert(name.clone(), json!(sum(&mut nodes.iter().copied())));
                }
                reactions.insert("total".into(), json!(sum(&mut (0..n))));
            }
            r.insert("reactions".into(), Value::Object(reactions));
            if half_section::of(model).is_some() {
                r.insert("reactions_of".into(), json!(half_section::TURN));
            }
            cut_out::add_to_report(&mut r, setup, result)?;
            r.insert("unknowns".into(), json!(result.stats().map_or(0, |s| s.unknowns())));
            r.insert(
                "solver".into(),
                json!({"name": report.solver, "iterations": report.iterations, "restarts": report.restarts,
                       "relative_residual": report.relative_residual, "shift": report.shift,
                       "breakdowns": report.breakdowns.len()}),
            );
        }
        SolidOutcome::Modal(m) => {
            r.insert("analysis".into(), json!("modal"));
            r.insert("unknowns".into(), json!(m.unknowns));
            r.insert("frequencies".into(), json!(m.frequencies));
            r.insert("eigenvalues".into(), json!(m.eigenvalues));
            r.insert(
                "solver".into(),
                json!({"name": "subspace", "iterations": m.iterations, "shift": m.shift,
                       "residuals": m.residuals, "rigid_free": m.rigid_free}),
            );
        }
    }
    Ok(Value::Object(r))
}

/// The `.vtu` text of a static result, as [`run_solid_case_file`] writes it (with shell sections: ADR 1288 D7; with a
/// temperature: ADR 1669).
pub fn static_vtu_string(setup: &SolidSetup, result: &SolidResult) -> rcfd_core::Result<String> {
    temperature::static_vtu(setup, result).unwrap_or_else(|| shell_sections::static_vtu(setup, result))
}

/// The `.vtu` text of a modal result: the mesh with one point array `mode_<k>` (3 per node) per mode (ADR 0438 D6).
pub fn modal_vtu_string(model: &SolidModel, modal: &ModalResult) -> rcfd_core::Result<String> {
    let dofs = modal.dofs();
    let n = model.mesh().nodes().len();
    let names: Vec<String> = (1..=modal.modes.len()).map(|k| format!("mode_{k}")).collect();
    let values: Vec<Vec<f64>> = modal
        .modes
        .iter()
        .map(|phi| {
            (0..n)
                .flat_map(|node| (0..3).map(move |c| (node, c)))
                .map(|(node, c)| dofs.equation(node, c).map_or(0.0, |e| phi[e]))
                .collect()
        })
        .collect();
    point_arrays_vtu(model, &names, &values)
}

/// The `.vtu` text of the mesh of `model` with the named point arrays, three values per node.
fn point_arrays_vtu(model: &SolidModel, names: &[String], values: &[Vec<f64>]) -> rcfd_core::Result<String> {
    point_arrays_scalars_vtu(model, names, values, &[])
}

/// [`point_arrays_vtu`] with the point arrays `scalars`, one value per node, after the others (F-533).
fn point_arrays_scalars_vtu(
    model: &SolidModel,
    names: &[String],
    values: &[Vec<f64>],
    scalars: &[(&str, Vec<f64>)],
) -> rcfd_core::Result<String> {
    point_cell_arrays_vtu(model, names, values, scalars, &[])
}

/// [`point_arrays_scalars_vtu`] with the cell arrays `cells` (F-1041).
fn point_cell_arrays_vtu(
    model: &SolidModel,
    names: &[String],
    values: &[Vec<f64>],
    scalars: &[(&str, Vec<f64>)],
    cells: &[rcfd_io::vtk::FeArray],
) -> rcfd_core::Result<String> {
    use rcfd_io::vtk::FeArray;
    let point: Vec<FeArray> = names
        .iter()
        .zip(values)
        .map(|(name, v)| FeArray {
            name,
            components: 3,
            values: v,
        })
        .chain(scalars.iter().map(|(name, v)| FeArray {
            name,
            components: 1,
            values: v,
        }))
        .collect();
    fe_arrays_vtu(model, &point, cells)
}

/// The `.vtu` text of the mesh of `model` with the given point and cell arrays.
fn fe_arrays_vtu(
    model: &SolidModel,
    point: &[rcfd_io::vtk::FeArray],
    cells: &[rcfd_io::vtk::FeArray],
) -> rcfd_core::Result<String> {
    use rcfd_io::vtk::{fe_vtu_string, FeCellBlock};
    let mesh = model.mesh();
    let conns = vtk_cells(mesh)?;
    let point: Vec<_> = point.iter().map(|a| own_values(mesh, a)).collect();
    let blocks: Vec<FeCellBlock> = conns
        .iter()
        .map(|(ty, c)| FeCellBlock {
            cell_type: *ty,
            connectivity: c,
        })
        .collect();
    fe_vtu_string(own_points(mesh), &blocks, &point, cells)
}

/// A file that waits for the first write: its path, its text and the key an error names.
struct Waiting {
    path: PathBuf,
    text: String,
    case: String,
    key: &'static str,
}

/// Where the files of a run go (ADR 1416 D1). With `before` nothing is changed until the first file is written.
struct Output<'a> {
    /// `None` until the case is read: then its folder.
    dir: Option<PathBuf>,
    before: Option<&'a mut dyn FnMut() -> Result<(), Vec<Diagnostic>>>,
    first: Option<Waiting>,
    /// For a project run (F-1472, ADR 1605 D5, D6): each file is written whole or not at all, and lies in `dir`.
    whole: bool,
}

impl Output<'_> {
    /// An output that is open: every file is written when it is given.
    fn open_in(dir: Option<&Path>) -> Self {
        Output {
            dir: dir.map(Path::to_path_buf),
            before: None,
            first: None,
            whole: false,
        }
    }

    /// One file, which nothing holds back; an error names `key` of the case `t`.
    fn put(&self, path: &Path, text: &str, t: &str, key: &str) -> Result<(), Vec<Diagnostic>> {
        let done = if self.whole {
            let dir = self.dir.as_deref().unwrap_or(Path::new(""));
            let up = |c| c == std::path::Component::ParentDir;
            if !path.strip_prefix(dir).is_ok_and(|p| !p.components().any(up)) {
                let m = "the name leads out of the output folder of the run".to_string();
                return Err(vec![diag(t, key, m)]);
            }
            write_whole(path, text)
        } else {
            std::fs::write(path, text)
        };
        done.map_err(|e| vec![diag(t, key, format!("{}: {e}", path.display()))])
    }

    fn or_in(&mut self, base: &Path) {
        self.dir.get_or_insert_with(|| base.to_path_buf());
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.as_ref().expect("set when the case is read").join(name)
    }

    /// Give the file that is written before all others: now when the output is open, else at its opening.
    fn write_first(&mut self, file: Waiting) -> Result<(), Vec<Diagnostic>> {
        self.first = Some(file);
        match self.before {
            Some(_) => Ok(()),
            None => self.open(),
        }
    }

    /// The first change, once: `before`, then the file that waits.
    fn open(&mut self) -> Result<(), Vec<Diagnostic>> {
        if let Some(before) = self.before.take() {
            if let Err(e) = before() {
                self.first = None;
                return Err(e);
            }
        }
        match self.first.take() {
            Some(f) => self.put(&f.path, &f.text, &f.case, f.key),
            None => Ok(()),
        }
    }

    /// Write `text`, which is complete, to `path`; an error names `key` of the case `t`.
    fn write(&mut self, path: &Path, text: &str, t: &str, key: &str) -> Result<(), Vec<Diagnostic>> {
        self.open()?;
        self.put(path, text, t, key)
    }
}

/// Writes `text` as `<path>.part` and gives it its name when it is complete (F-1472, ADR 1605 D5): under `path` there is a
/// whole file or what was there before.
pub fn write_whole(path: &Path, text: &str) -> std::io::Result<()> {
    write_whole_bytes(path, text.as_bytes())
}

/// [`write_whole`] for bytes.
fn write_whole_bytes(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    let done = std::fs::write(&part, bytes).and_then(|()| std::fs::rename(&part, path));
    if done.is_err() {
        // the error is the answer; a part that cannot be removed either stays under its own name
        let _ = std::fs::remove_file(&part);
    }
    done
}

/// Reads, builds and runs a solid case file and writes its `.vtu` and JSON report (ADR 0438 D7), into `out_dir` when given,
/// else into the case file's directory. All problems are diagnostics with the key and the line.
pub fn run_solid_case_file(path: impl AsRef<Path>, out_dir: Option<&Path>) -> Result<SolidRun, Vec<Diagnostic>> {
    run_file(path.as_ref(), &mut Output::open_in(out_dir))
}

fn run_file(path: &Path, out: &mut Output) -> Result<SolidRun, Vec<Diagnostic>> {
    let case = SolidCase::load(path)?;
    let setup = case.build()?;
    run_plain(&case, setup, out)
}

/// `failed` with the place of the last state of a contact solve that ended without a solution, which goes into the folder of
/// `out` (ADR 1720 D4).
fn with_last_state(mut failed: Vec<Diagnostic>, vtu: &str, text: &str, out: &mut Output) -> Vec<Diagnostic> {
    progress::keep_last_state(&mut failed, vtu, |name, state| {
        let p = out.path(name);
        out.write(&p, state, text, "output.vtu")?;
        Ok(p.display().to_string())
    });
    failed
}

fn run_plain(case: &SolidCase, setup: SolidSetup, out: &mut Output) -> Result<SolidRun, Vec<Diagnostic>> {
    out.or_in(&case.base_dir);
    let t = case.text.as_str();
    let vtu = setup.vtu.clone();
    let mut run = run_setup(setup).map_err(|failed| with_last_state(failed, &vtu, t, out))?;
    let mut outputs = Map::new();
    if !run.setup.vtu.is_empty() {
        let p = out.path(&run.setup.vtu);
        let text = match &run.outcome {
            SolidOutcome::Static { result, .. } => static_vtu_string(&run.setup, result),
            SolidOutcome::Modal(m) => modal_vtu_string(&run.setup.model, m),
        }
        .and_then(|text| with_labels(&run.setup, text))
        .map_err(|e| vec![diag(t, "output.vtu", e.to_string())])?;
        out.write(&p, &text, t, "output.vtu")?;
        outputs.insert("vtu".into(), json!(p.to_string_lossy()));
        run.written.push(p);
    }
    if let SolidOutcome::Modal(m) = &run.outcome {
        let modes = mode_stress::Modes::Modal(m);
        mode_stress::write(&run.setup, &modes, &mut run.report, &mut outputs, &mut run.written, out)?;
    }
    if !run.setup.report.is_empty() {
        let p = out.path(&run.setup.report);
        outputs.insert("report".into(), json!(p.to_string_lossy()));
        if let Value::Object(m) = &mut run.report {
            m.insert("outputs".into(), Value::Object(outputs));
        }
        let text = serde_json::to_string_pretty(&run.report).expect("a JSON value serialises");
        out.write(&p, &text, t, "output.report")?;
        run.written.push(p);
    } else if let Value::Object(m) = &mut run.report {
        m.insert("outputs".into(), Value::Object(outputs));
    }
    Ok(run)
}

/// The report of a reduction (ADR 0785 D6).
fn reduction_report_json(setup: &SolidSetup, reduction: &ReductionSetup, part: &ReducedPart) -> Value {
    let mesh = setup.model.mesh();
    let mut r = json!({
        "format": REPORT_FORMAT,
        "title": setup.title,
        "mesh": {"nodes": mesh.nodes().len(), "elements": mesh.n_elements()},
        "analysis": "reduction",
        "reduction": {
            "interface": reduction.interface,
            "modes": part.modes(),
            "interface_enrichment": reduction.options.interface_blocks,
            "boundary_unknowns": part.n_boundary(),
            "interior_unknowns": part.n_interior(),
            "residual_vectors": part.residual_vectors(),
            "reduced_unknowns": part.n_reduced(),
        },
    });
    if let Value::Object(r) = &mut r {
        mesh_order::add_to_report(r, setup);
    }
    r
}

/// Writes the report of a run of ADR 0785 with its `outputs`, when the case asks for a report.
fn write_report_any(
    report: &mut Value,
    mut outputs: Map<String, Value>,
    name: &str,
    out: &mut Output,
    text: &str,
    written: &mut Vec<PathBuf>,
) -> Result<(), Vec<Diagnostic>> {
    let path = (!name.is_empty()).then(|| out.path(name));
    if let Some(p) = &path {
        outputs.insert("report".into(), json!(p.to_string_lossy()));
    }
    if let Value::Object(m) = report {
        m.insert("outputs".into(), Value::Object(outputs));
    }
    if let Some(p) = path {
        let json = serde_json::to_string_pretty(report).expect("a JSON value serialises");
        out.write(&p, &json, text, "output.report")?;
        written.push(p);
    }
    Ok(())
}

/// Reads, builds and runs any solid case file (ADR 0785 D5) and writes its files into `out_dir` when given, else into the
/// case file's directory: a case with `[reduction]` is reduced to its part file (and the report); a case with
/// `[superelements.<name>]` is solved with the parts attached (the `.vtu` of the host and the report); any other case is
/// run as [`run_solid_case_file`] runs it.
pub fn run_solid_case_any(path: impl AsRef<Path>, out_dir: Option<&Path>) -> Result<CaseRun, Vec<Diagnostic>> {
    run_any(path.as_ref(), &mut Output::open_in(out_dir))
}

/// [`run_solid_case_any`] that changes nothing before its first file is ready to be written (ADR 1416 D1): then `before`
/// is called once, and the files are written into `out_dir`, the mass properties first. A run that fails calls `before`
/// and writes the mass properties too. An error of `before` or of that file is the result, also of a run that failed.
pub fn run_solid_case_late(
    path: impl AsRef<Path>,
    out_dir: &Path,
    before: &mut dyn FnMut() -> Result<(), Vec<Diagnostic>>,
) -> Result<CaseRun, Vec<Diagnostic>> {
    let mut out = Output {
        dir: Some(out_dir.to_path_buf()),
        whole: false,
        before: Some(before),
        first: None,
    };
    let run = run_any(path.as_ref(), &mut out);
    out.open()?;
    run
}

/// [`run_solid_case_any`] for a case that is read and built, as a project run has it (F-1472, ADR 1605 D1): `before` is
/// called once, before the first file. Each file is written whole or not at all, and one whose name leads out of `out_dir`
/// is refused. A run that fails writes nothing but the last state of a contact solve, marked as no solution (ADR 1720 D4).
pub fn run_solid_case_read(
    case: &SolidCase,
    setup: SolidSetup,
    out_dir: &Path,
    before: &mut dyn FnMut() -> Result<(), Vec<Diagnostic>>,
) -> Result<CaseRun, Vec<Diagnostic>> {
    let mut out = Output {
        dir: Some(out_dir.to_path_buf()),
        before: Some(before),
        first: None,
        whole: true,
    };
    let run = run_built(case, setup, &mut out)?;
    out.open()?;
    Ok(run)
}

/// Whether [`run`] solves this case: a static or a modal analysis of the model alone (F-1472, ADR 1605 D1).
pub fn is_plain(setup: &SolidSetup) -> bool {
    setup.mode_stress.is_none() && setup.nl_transient.is_none() && other_entry(setup).is_none()
}

/// Writes the file of `[mass_properties]` into `dir`, whole or not at all; nothing without the table (ADR 1605 D2).
pub fn write_mass_properties(case: &SolidCase, setup: &SolidSetup, dir: &Path) -> Result<(), Vec<Diagnostic>> {
    let mut out = Output::open_in(Some(dir));
    out.whole = true;
    mass_props::write(case, setup, &mut out)
}

fn run_any(path: &Path, out: &mut Output) -> Result<CaseRun, Vec<Diagnostic>> {
    let case = SolidCase::load(path)?;
    let setup = case.build()?;
    run_built(&case, setup, out)
}

fn run_built(case: &SolidCase, setup: SolidSetup, out: &mut Output) -> Result<CaseRun, Vec<Diagnostic>> {
    out.or_in(&case.base_dir);
    let t = case.text.as_str();
    if setup.growth.is_some() {
        return growth::run(case, setup, out).map(|r| CaseRun::Growth(Box::new(r)));
    }
    if setup.layout.is_some() {
        return layout::run(setup, out).map(|r| CaseRun::Layout(Box::new(r)));
    }
    mass_props::write(case, &setup, out)?;
    if let Some(reduction) = setup.reduction.clone() {
        let part =
            reduce(&setup.model, &reduction.interface, &reduction.options).map_err(|e| vec![reduction_diag(t, &e)])?;
        let mut report = reduction_report_json(&setup, &reduction, &part);
        if let Some(r) = report.as_object_mut() {
            surface_force::add_to_report(r, &setup);
        }
        let mut written = Vec::new();
        let mut outputs = Map::new();
        let p = out.path(&reduction.file);
        let text = part.to_text();
        out.open()?;
        if out.whole {
            out.put(&p, &text, t, "reduction.file")?;
        } else {
            ReducedPart::write_text(&p, &text).map_err(|e| vec![diag(t, "reduction.file", e.to_string())])?;
        }
        outputs.insert("part".into(), json!(p.to_string_lossy()));
        written.push(p);
        write_report_any(&mut report, outputs, &setup.report, out, t, &mut written)?;
        return Ok(CaseRun::Reduction(Box::new(ReductionRun {
            setup,
            part,
            report,
            written,
        })));
    }
    if !setup.superelements.is_empty() {
        let mut run = run_superelements(setup)?;
        let mut outputs = Map::new();
        if !run.setup.vtu.is_empty() {
            let p = out.path(&run.setup.vtu);
            let text = super_vtu_string(&run)
                .and_then(|text| with_labels(&run.setup, text))
                .map_err(|e| vec![diag(t, "output.vtu", e.to_string())])?;
            out.write(&p, &text, t, "output.vtu")?;
            outputs.insert("vtu".into(), json!(p.to_string_lossy()));
            run.written.push(p);
        }
        let name = run.setup.report.clone();
        write_report_any(&mut run.report, outputs, &name, out, t, &mut run.written)?;
        return Ok(CaseRun::Superelements(Box::new(run)));
    }
    if setup.time_random.is_some() {
        let (vtu, touching) = (setup.vtu.clone(), setup.bodies.is_some());
        let run = run_part2(setup).map_err(|failed| match touching {
            true => with_last_state(failed, &vtu, t, out),
            false => failed,
        })?;
        return write_part2(run, out).map(|r| CaseRun::Part2(Box::new(r)));
    }
    if setup.advanced.is_some() {
        return write_advanced(run_advanced(setup)?, out).map(|r| CaseRun::Advanced(Box::new(r)));
    }
    if setup.dynamic.is_some() {
        return write_dynamic(run_dynamic(setup)?, out).map(|r| CaseRun::Dynamic(Box::new(r)));
    }
    if setup.intermediate.is_some() {
        return write_intermediate(run_intermediate(setup)?, out).map(|r| CaseRun::Intermediate(Box::new(r)));
    }
    // ADR 1002 D3: the nonlinear transient study before the static branch of `[nonlinear]`.
    if setup.nl_transient.is_some() {
        return nl_transient::write_nl_transient(run_nl_transient(setup)?, out)
            .map(|r| CaseRun::NlTransient(Box::new(r)));
    }
    if setup.nonlinear.is_some() {
        return write_nonlinear(run_nonlinear(setup)?, out).map(|r| CaseRun::Nonlinear(Box::new(r)));
    }
    run_plain(case, setup, out).map(|r| CaseRun::Solid(Box::new(r)))
}

// ------------------------------------------------------------------------------------------------------------------------
// F-403 (ADR 0863): buckling, pre-stressed modes and rotating modes with a Campbell table.

/// The top-level tables of ADR 0863, in ascending order of their names; at most one per case.
const INTERMEDIATE_TABLES: [&str; 3] = ["buckling", "prestressed_modal", "rotating"];

/// The schema of the tables of ADR 0863, checked beside [`schema`] (which does not know them): `[buckling]`,
/// `[prestressed_modal]` and `[rotating]`.
pub fn intermediate_schema() -> Schema {
    let test = |default: &str| {
        Schema::enumeration(default, &["relative", "backward"]).doc("The residual measure of each pair (ADR 0354)")
    };
    let buckling = Schema::object()
        .doc("Linear buckling of the static load of the case (ADR 0390): the lowest positive load factors")
        .field(
            "factors",
            Schema::int(2).range(1.0, 1.0e4).doc("The number of load factors"),
        )
        .field(
            "tolerance",
            Schema::float(1e-10)
                .range(0.0, 1.0)
                .doc("The residual tolerance of each pair"),
        )
        .field("residual_test", test("backward"))
        .optional();
    let prestressed = Schema::object()
        .doc("The lowest modes about the pre-stress of the static load of the case (ADR 0390)")
        .field("modes", Schema::int(6).range(1.0, 1.0e4).doc("The number of modes"))
        .field(
            "tolerance",
            Schema::float(1e-10)
                .range(0.0, 1.0)
                .doc("The residual tolerance of each pair"),
        )
        .field("residual_test", test("relative"))
        .optional();
    let rotating = Schema::object()
        .doc("The modes of the part spinning about an axis at each speed of a list, and its Campbell table (ADR 0403)")
        .field(
            "axis",
            Schema::list(Schema::float(0.0)).doc("The direction of the axis (3 numbers, not zero; required)"),
        )
        .field(
            "origin",
            len3().doc("A point on the axis (3 lengths); empty = the origin"),
        )
        .field(
            "speeds",
            Schema::list(Schema::float(0.0).unit("rad/s"))
                .doc("The speeds, plain numbers in rad/s, at least 0 and strictly increasing (required)"),
        )
        .field(
            "modes",
            Schema::int(4).range(1.0, 1.0e4).doc("The number of modes tracked"),
        )
        .field(
            "tolerance",
            Schema::float(1e-10)
                .range(0.0, 1.0)
                .doc("The residual tolerance of each pair"),
        )
        .field("residual_test", test("relative"))
        .field(
            "stress_stiffening",
            Schema::boolean(true).doc("The centrifugal pre-stress (stress stiffening)"),
        )
        .field("spin_softening", Schema::boolean(true).doc("The spin-softening mass"))
        .field(
            "coriolis",
            Schema::boolean(false).doc("The Coriolis matrix: the split modes of ADR 0472 (ADR 0872 D4)"),
        )
        .field(
            "orders",
            Schema::list(Schema::int(1).range(1.0, 1.0e4))
                .doc("The engine orders of the crossings (empty = 1, 2, 3, 4)"),
        )
        .field(
            "table",
            Schema::string("campbell.csv").doc("The CSV file of the Campbell table (empty: none)"),
        )
        // F-1016 (ADR 0920)
        .field(
            "campbell",
            opt_in(Schema::string("")).doc(
                "\"split\": the split Campbell table of a cyclic sector, with coriolis = true and [cyclic]; without the \
                 key the table is that of the analysis",
            ),
        )
        .optional();
    let s = Schema::object()
        .doc("The analyses of a solid case file built on a pre-stress (F-403, ADR 0863)")
        .field("buckling", buckling)
        .field("prestressed_modal", prestressed)
        .field("rotating", rotating);
    part2_fields(advanced_fields(dynamic_fields(s)))
}

/// The names a solid case file may have at its top level, of [`schema`] and of the tables read outside it (ADR 1696 D4), each
/// with whether it is a table of named entries.
pub fn top_level_names() -> std::collections::BTreeMap<String, bool> {
    use rcfd_core::settings::Kind;
    let schemas = [
        schema(),
        intermediate_schema(),
        nonlinear_schema(),
        load_only_schema(),
        shell_sections_schema(),
        mode_stress_schema(),
    ];
    let mut out = std::collections::BTreeMap::from([("mass_properties".to_string(), false)]);
    for s in schemas {
        if let Kind::Object(fields) = s.kind {
            let named = |k: &Kind| matches!(k, Kind::Named(_));
            out.extend(fields.into_iter().map(|f| (f.name, named(&f.schema.kind))));
        }
    }
    out
}

/// The parsed file split into the part [`schema`] checks and the tables of ADR 0863; `(None, None)` without them.
fn split_intermediate(raw: &Value) -> (Option<Value>, Option<Value>) {
    let Some(top) = raw.as_object() else {
        return (None, None);
    };
    // ADR 0866: its tables are taken out with those of ADR 0863.
    let tables = || {
        INTERMEDIATE_TABLES
            .iter()
            .chain(DYNAMIC_TABLES.iter())
            .chain(MODEL_DATA_TABLES.iter())
            .chain(ADVANCED_TABLES.iter())
            .chain(PART2_TABLES.iter())
    };
    if !tables().any(|k| top.contains_key(*k)) {
        return (None, None);
    }
    let mut main = top.clone();
    let mut ext = Map::new();
    for &k in tables() {
        if let Some(v) = main.remove(k) {
            ext.insert(k.to_string(), v);
        }
    }
    (Some(Value::Object(main)), Some(Value::Object(ext)))
}

/// The lists whose errors are told at the key and not at the item, which has no line of its own (ADR 1307 D3): the path, `*`
/// for a name, and what the list holds.
const TOLD_AT_THE_KEY: [(&str, &str); 7] = [
    ("fatigue.plane_normal", "3 numbers"),
    ("random_vibration.correlation", "rows of numbers"),
    ("random_vibration.patterns", "names of loads"),
    ("transient.speed_history.axis", "3 numbers"),
    ("transient.speed_history.origin", "3 lengths"),
    ("transient.speed_history.speeds", "numbers"),
    ("transient.speed_history.times", "numbers"),
];

/// The errors of the schema with those of [`TOLD_AT_THE_KEY`] at their key, one for each key, and the file names of
/// `[random_vibration]` with the text they had (ADR 1307 D3).
fn at_the_keys(raw: &Value, errs: Vec<Diagnostic>) -> Vec<Diagnostic> {
    let mut out: Vec<Diagnostic> = Vec::new();
    for mut e in errs {
        let segs: Vec<&str> = e.path.split('.').collect();
        let list = TOLD_AT_THE_KEY.iter().find_map(|(pattern, what)| {
            let n = pattern.split('.').count();
            let same = segs.len() > n && pattern.split('.').zip(&segs).all(|(p, s)| p == "*" || p == *s);
            same.then(|| (segs[..n].join("."), segs[n..].join(", "), *what))
        });
        if let Some((key, at, what)) = list {
            if out.iter().any(|d| d.path == key) {
                continue;
            }
            e.message = format!("expected a list of {what}: entry ({at}): {}", e.message);
            e.path = key;
        } else if let ["random_vibration", key @ ("table" | "stress_table")] = segs[..] {
            e.message = format!("expected a file name, got {}", raw["random_vibration"][key]);
        }
        out.push(e);
    }
    out
}

/// An analysis of ADR 0863 and its options.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum IntermediateAnalysis {
    /// `[buckling]`: the static solve of the load of the case, its pre-stress, then the load factors.
    Buckling {
        /// The options of the static solve (`[solver]`).
        static_options: StaticOptions,
        /// The options of the factors.
        options: BucklingOptions,
    },
    /// `[prestressed_modal]`: the static solve of the load of the case, its pre-stress, then the modes.
    PrestressedModal {
        /// The options of the static solve (`[solver]`).
        static_options: StaticOptions,
        /// The options of the modes.
        options: ModalOptions,
    },
    /// `[rotating]`: the modes at each speed and the Campbell table.
    Rotating {
        /// The axis.
        axis: Vec3,
        /// A point on the axis.
        origin: Vec3,
        /// The speeds, rad/s.
        speeds: Vec<f64>,
        /// The options (`static_options` from `[solver]`).
        options: RotatingOptions,
        /// The engine orders of the crossings.
        orders: Vec<u32>,
        /// `rotating.table` as given.
        table: String,
    },
}

impl IntermediateAnalysis {
    /// The name of the table.
    pub fn table(&self) -> &'static str {
        match self {
            IntermediateAnalysis::Buckling { .. } => "buckling",
            IntermediateAnalysis::PrestressedModal { .. } => "prestressed_modal",
            IntermediateAnalysis::Rotating { .. } => "rotating",
        }
    }
}

/// The outcome of an analysis of ADR 0863.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum IntermediateOutcome {
    /// The load factors and buckling modes.
    Buckling(BucklingResult),
    /// The pre-stressed modes.
    PrestressedModal(ModalResult),
    /// The Campbell table.
    Rotating(CampbellTable),
}

/// A run of ADR 0863: the setup, its outcome, the report and the files written.
#[derive(Debug, Clone)]
pub struct IntermediateRun {
    /// The setup.
    pub setup: SolidSetup,
    /// The outcome.
    pub outcome: IntermediateOutcome,
    /// The JSON report.
    pub report: Value,
    /// The files written.
    pub written: Vec<PathBuf>,
}

fn residual_test_of(v: &Value) -> ResidualTest {
    match str_at(v, "residual_test") {
        "backward" => ResidualTest::Backward,
        _ => ResidualTest::Relative,
    }
}

impl SolidCase {
    /// The refusals of ADR 0863 D2 (called only for a case with one of its tables).
    fn intermediate_errors(&self) -> Vec<Diagnostic> {
        let t = &self.text;
        let mut out = Vec::new();
        let given: Vec<&str> = INTERMEDIATE_TABLES.iter().copied().filter(|k| self.given(k)).collect();
        let Some(&table) = given.first() else {
            return out;
        };
        for k in given.iter().skip(1) {
            out.push(diag(t, k, format!("one analysis per case: [{table}] is given")));
        }
        if self.given("analysis") {
            out.push(diag(
                t,
                "analysis",
                format!("does not apply: the analysis is [{table}]"),
            ));
        }
        if self.given("reduction") {
            out.push(diag(t, table, "does not apply with [reduction] (nothing is solved)"));
        }
        if self.given("superelements") {
            out.push(diag(t, table, "does not apply with [superelements.<name>]"));
        }
        let d = self.data();
        let loads = sorted_names(&d["loads"]);
        if table != "rotating" {
            if loads.is_empty() {
                out.push(Diagnostic {
                    path: "loads".to_string(),
                    line: line_of(t, table),
                    message: format!("[{table}] requires the pre-stress load: at least one [loads.<name>]"),
                });
            }
            return out;
        }
        for name in &loads {
            out.push(diag(
                t,
                &format!("loads.{name}"),
                "does not apply: the pre-stress of a rotating part is its centrifugal load (the loads of the model \
                 are not part of it)",
            ));
        }
        if self.given("output.vtu") {
            out.push(diag(
                t,
                "output.vtu",
                "does not apply to [rotating] (the run writes the Campbell table and the report)",
            ));
        }
        let r = self
            .intermediate
            .as_ref()
            .map(SettingsTree::to_json)
            .unwrap_or_default();
        let r = &r["rotating"];
        if !self.given("rotating.axis") {
            out.push(diag(t, "rotating.axis", "required: the axis of rotation (3 numbers)"));
        } else {
            let axis = floats(r, "axis");
            if axis.len() != 3 {
                out.push(diag(
                    t,
                    "rotating.axis",
                    format!("expected 3 values, got {}", axis.len()),
                ));
            } else if !axis.iter().all(|x| x.is_finite()) || axis.iter().all(|&x| x == 0.0) {
                out.push(diag(t, "rotating.axis", "the axis is zero or not finite"));
            }
        }
        let origin = floats(r, "origin");
        if !(origin.is_empty() || origin.len() == 3) {
            out.push(diag(
                t,
                "rotating.origin",
                format!("expected 3 values, got {}", origin.len()),
            ));
        }
        if !self.given("rotating.speeds") {
            out.push(diag(t, "rotating.speeds", "required: the speeds in rad/s"));
        } else {
            let speeds = floats(r, "speeds");
            if speeds.is_empty() {
                out.push(diag(t, "rotating.speeds", "at least one speed"));
            }
            for (j, &w) in speeds.iter().enumerate() {
                if !w.is_finite() || w < 0.0 {
                    out.push(diag(
                        t,
                        "rotating.speeds",
                        format!("index {j} is {w}: a speed is finite and at least 0"),
                    ));
                } else if j > 0 && w <= speeds[j - 1] {
                    out.push(diag(
                        t,
                        "rotating.speeds",
                        format!("not increasing: index {j} is {w} after {}", speeds[j - 1]),
                    ));
                }
            }
        }
        out
    }

    /// The analysis of a table of ADR 0863, `None` without one.
    fn intermediate_analysis(&self) -> Option<IntermediateAnalysis> {
        let d = self.intermediate.as_ref()?.to_json();
        let static_options = match self.analysis() {
            SolidAnalysis::Static(o) => o,
            SolidAnalysis::Modal(_) => StaticOptions::with_solver(StaticSolver::Direct),
        };
        let count = |v: &Value, k: &str| v[k].as_i64().unwrap_or(1).max(1) as usize;
        if self.given("buckling") {
            let b = &d["buckling"];
            return Some(IntermediateAnalysis::Buckling {
                static_options,
                options: BucklingOptions::new(count(b, "factors"))
                    .tolerance(f64_at(b, "tolerance"))
                    .residual_test(residual_test_of(b)),
            });
        }
        if self.given("prestressed_modal") {
            let p = &d["prestressed_modal"];
            return Some(IntermediateAnalysis::PrestressedModal {
                static_options,
                options: ModalOptions::new(count(p, "modes"))
                    .tolerance(f64_at(p, "tolerance"))
                    .residual_test(residual_test_of(p)),
            });
        }
        if !self.given("rotating") {
            return None;
        }
        let r = &d["rotating"];
        let modes = count(r, "modes");
        let mut options = RotatingOptions::new(modes)
            .modal(
                ModalOptions::new(modes)
                    .tolerance(f64_at(r, "tolerance"))
                    .residual_test(residual_test_of(r)),
            )
            .stress_stiffening(r["stress_stiffening"].as_bool().unwrap_or(true))
            .spin_softening(r["spin_softening"].as_bool().unwrap_or(true));
        options.static_options = static_options;
        let origin = floats(r, "origin");
        let mut orders: Vec<u32> = r["orders"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_u64)
            .map(|k| k as u32)
            .collect();
        if orders.is_empty() {
            orders = vec![1, 2, 3, 4];
        }
        Some(IntermediateAnalysis::Rotating {
            axis: vec3_of(&floats(r, "axis")),
            origin: if origin.is_empty() { [0.0; 3] } else { vec3_of(&origin) },
            speeds: floats(r, "speeds"),
            options,
            orders,
            table: str_at(r, "table").to_string(),
        })
    }
}

/// Runs a built case with a table of ADR 0863 (no file written).
pub fn run_intermediate(setup: SolidSetup) -> Result<IntermediateRun, Vec<Diagnostic>> {
    telling_floor(|| solve_intermediate(setup), |r| &mut r.report)
}

fn solve_intermediate(setup: SolidSetup) -> Result<IntermediateRun, Vec<Diagnostic>> {
    let Some(analysis) = setup.intermediate.clone() else {
        return Err(vec![diag(
            &setup.text,
            "",
            "no table of ADR 0863 ([buckling], [prestressed_modal], [rotating]) in this case",
        )]);
    };
    let t = setup.text.as_str();
    let table = analysis.table();
    let err = |e: FemError| vec![diag(t, table, e.to_string())];
    let model = &setup.model;
    let prestress = |o: &StaticOptions| -> Result<Prestress, Vec<Diagnostic>> {
        let r = solve_static(model, o).map_err(err)?;
        Prestress::from_static(model, &r).map_err(err)
    };
    let outcome = match &analysis {
        IntermediateAnalysis::Buckling {
            static_options,
            options,
        } => IntermediateOutcome::Buckling(factors(model, &prestress(static_options)?, options).map_err(err)?),
        IntermediateAnalysis::PrestressedModal {
            static_options,
            options,
        } => IntermediateOutcome::PrestressedModal(
            prestressed_modes(model, &prestress(static_options)?, options).map_err(err)?,
        ),
        IntermediateAnalysis::Rotating {
            axis,
            origin,
            speeds,
            options,
            ..
        } => {
            let part = RotatingPart::new(model, *axis, *origin, options).map_err(err)?;
            IntermediateOutcome::Rotating(part.campbell(speeds).map_err(err)?)
        }
    };
    let report = intermediate_report(&setup, &analysis, &outcome);
    Ok(IntermediateRun {
        setup,
        outcome,
        report,
        written: Vec::new(),
    })
}

/// The JSON report of a run of ADR 0863 (D3).
fn intermediate_report(setup: &SolidSetup, analysis: &IntermediateAnalysis, outcome: &IntermediateOutcome) -> Value {
    let mesh = setup.model.mesh();
    let mut r = Map::new();
    r.insert("format".into(), json!(REPORT_FORMAT));
    r.insert("title".into(), json!(setup.title));
    r.insert(
        "mesh".into(),
        json!({"nodes": mesh.nodes().len(), "elements": mesh.n_elements()}),
    );
    surface_force::add_to_report(&mut r, setup);
    by_material::add_to_report(&mut r, setup);
    load_only::add_to_report(&mut r, setup);
    shell_sections::add_to_report(&mut r, setup);
    mesh_order::add_to_report(&mut r, setup);
    match outcome {
        IntermediateOutcome::Buckling(b) => {
            r.insert("analysis".into(), json!("buckling"));
            r.insert("unknowns".into(), json!(b.unknowns));
            r.insert("factors".into(), json!(b.factors));
            r.insert("exhausted".into(), json!(b.exhausted));
            r.insert(
                "solver".into(),
                json!({"name": "subspace", "iterations": b.iterations, "residuals": b.residuals,
                       "sturm_shift": b.sturm.shift, "sturm_counted": b.sturm.counted}),
            );
        }
        IntermediateOutcome::PrestressedModal(m) => {
            r.insert("analysis".into(), json!("prestressed_modal"));
            r.insert("unknowns".into(), json!(m.unknowns));
            r.insert("frequencies".into(), json!(m.frequencies));
            r.insert("eigenvalues".into(), json!(m.eigenvalues));
            r.insert(
                "solver".into(),
                json!({"name": "subspace", "iterations": m.iterations, "shift": m.shift,
                       "residuals": m.residuals, "rigid_free": m.rigid_free}),
            );
        }
        IntermediateOutcome::Rotating(table) => {
            r.insert("analysis".into(), json!("rotating_modal"));
            if let IntermediateAnalysis::Rotating {
                axis, origin, orders, ..
            } = analysis
            {
                r.insert("axis".into(), json!(axis));
                r.insert("origin".into(), json!(origin));
                r.insert("orders".into(), json!(orders));
                let campbell = serde_json::from_str(&table.to_json(orders)).unwrap_or(Value::Null);
                r.insert("campbell".into(), campbell);
            }
        }
    }
    Value::Object(r)
}

/// The `.vtu` text of a buckling result: the mesh with one point array `mode_<k>` (3 per node) per factor.
pub fn buckling_vtu_string(model: &SolidModel, result: &BucklingResult) -> rcfd_core::Result<String> {
    let dofs = result.dofs();
    let n = model.mesh().nodes().len();
    let names: Vec<String> = (1..=result.modes.len()).map(|k| format!("mode_{k}")).collect();
    let values: Vec<Vec<f64>> = result
        .modes
        .iter()
        .map(|phi| {
            (0..n)
                .flat_map(|node| (0..3).map(move |c| (node, c)))
                .map(|(node, c)| dofs.equation(node, c).map_or(0.0, |e| phi[e]))
                .collect()
        })
        .collect();
    point_arrays_vtu(model, &names, &values)
}

/// Writes the files of a run of ADR 0863 into the folder of `out`: the `.vtu` of the modes (buckling, pre-stressed) or the CSV table
/// (rotating), then the report.
fn write_intermediate(mut run: IntermediateRun, out: &mut Output) -> Result<IntermediateRun, Vec<Diagnostic>> {
    let t = run.setup.text.clone();
    let mut outputs = Map::new();
    let file = match (&run.outcome, &run.setup.intermediate) {
        (IntermediateOutcome::Rotating(table), Some(IntermediateAnalysis::Rotating { table: name, .. })) => {
            (!name.is_empty()).then(|| ("table", "rotating.table", name.clone(), Ok(table.to_csv())))
        }
        (IntermediateOutcome::Buckling(b), _) => (!run.setup.vtu.is_empty()).then(|| {
            (
                "vtu",
                "output.vtu",
                run.setup.vtu.clone(),
                buckling_vtu_string(&run.setup.model, b).and_then(|text| with_labels(&run.setup, text)),
            )
        }),
        (IntermediateOutcome::PrestressedModal(m), _) => (!run.setup.vtu.is_empty()).then(|| {
            (
                "vtu",
                "output.vtu",
                run.setup.vtu.clone(),
                modal_vtu_string(&run.setup.model, m).and_then(|text| with_labels(&run.setup, text)),
            )
        }),
        _ => None,
    };
    if let Some((key, path, name, text)) = file {
        let text = text.map_err(|e| vec![diag(&t, path, e.to_string())])?;
        let p = out.path(&name);
        out.write(&p, &text, &t, path)?;
        outputs.insert(key.into(), json!(p.to_string_lossy()));
        run.written.push(p);
    }
    let modes = match &run.outcome {
        IntermediateOutcome::PrestressedModal(m) => Some(mode_stress::Modes::Modal(m)),
        IntermediateOutcome::Rotating(c) => Some(mode_stress::Modes::Tracks(c)),
        _ => None,
    };
    if let Some(modes) = &modes {
        mode_stress::write(&run.setup, modes, &mut run.report, &mut outputs, &mut run.written, out)?;
    }
    let name = run.setup.report.clone();
    write_report_any(&mut run.report, outputs, &name, out, &t, &mut run.written)?;
    Ok(run)
}

// ------------------------------------------------------------------------------------------------------------------------
// F-973 (ADR 0867): the nonlinear static analysis, the optional table `[nonlinear]` with a schema of its own.

/// The schema of the table `[nonlinear]` of ADR 0867 D1, checked beside [`schema`] (which does not know it): the load steps
/// and the tolerances of `rcfd_fem::nonlinear::NewtonOptions`, the factor, the indefinite tangent, and the incompatible-mode
/// Hex8 with its stabilisation rule. The defaults are the library's.
pub fn nonlinear_schema() -> Schema {
    let nonlinear = Schema::object()
        .doc("The nonlinear static analysis (ADR 0867): rcfd_fem::nonlinear::solve in load steps")
        .field(
            "steps",
            Schema::int(1)
                .range(1.0, 1.0e6)
                .doc("Load steps of equal size (required)"),
        )
        .field(
            "max_iterations",
            Schema::int(20)
                .range(1.0, 1.0e6)
                .doc("Newton corrections allowed per attempt"),
        )
        .field(
            "residual_tolerance",
            Schema::float(1e-10).doc("The relative residual at convergence (positive)"),
        )
        .field(
            "energy_tolerance",
            Schema::float(1e-10).doc("The relative energy of the last correction at convergence (positive)"),
        )
        .field(
            "max_halvings",
            Schema::int(5)
                .range(0.0, 1.0e3)
                .doc("Halvings of the increment allowed per load step"),
        )
        .field(
            "factor",
            Schema::enumeration("envelope", &["envelope", "supernodal"])
                .doc("The factor of the tangent: envelope L D L^T (RCM) or supernodal L D L^T (nested dissection)"),
        )
        .field(
            "indefinite_tangent",
            Schema::boolean(false).doc("Accept a regular tangent that is not positive definite (ADR 0694 D2)"),
        )
        .field(
            "formulation",
            Schema::enumeration("full", &["full", "incompatible"])
                .doc("The formulation of every block: full, or the incompatible-mode Hex8"),
        )
        .field(
            "stabilisation",
            Schema::enumeration("off", &["off", "rest_stress", "deviatoric", "linear_stress"])
                .doc("formulation = incompatible: the stabilisation rule of the modes (ADR 0614, ADR 0630)"),
        );
    let nonlinear = nl_transient::fields(nonlinear.field("indefinite_retry", nl_retry::key())).optional();
    Schema::object()
        .doc("The nonlinear static analysis of a solid case file (F-973, ADR 0867)")
        .field("nonlinear", nonlinear)
}

/// The parsed file without `[nonlinear]` and that table alone (as `{"nonlinear": ...}`); `(None, None)` without it.
fn split_nonlinear(raw: &Value) -> (Option<Value>, Option<Value>) {
    let Some(top) = raw.as_object() else {
        return (None, None);
    };
    let Some(v) = top.get("nonlinear") else {
        return (None, None);
    };
    let mut main = top.clone();
    main.remove("nonlinear");
    (Some(Value::Object(main)), Some(json!({ "nonlinear": v })))
}

/// The options of the nonlinear static analysis (ADR 0867 D1).
#[derive(Debug, Clone, PartialEq)]
pub struct NonlinearSetup {
    /// The options of the driver.
    pub options: NewtonOptions,
    /// `nonlinear.factor` (or its default).
    pub factor: String,
    /// `nonlinear.formulation`.
    pub formulation: String,
    /// `nonlinear.stabilisation`.
    pub stabilisation: String,
}

/// A run of the nonlinear static analysis: the setup, the driver's result, the report and the files written.
#[derive(Debug, Clone)]
pub struct NonlinearRun {
    /// The setup.
    pub setup: SolidSetup,
    /// The result of `rcfd_fem::nonlinear::solve`.
    pub result: NonlinearResult,
    /// The JSON report.
    pub report: Value,
    /// The files written.
    pub written: Vec<PathBuf>,
}

/// The keys of the library's refusals of `NewtonOptions` and the key of `[nonlinear]` each is reported at (the library
/// names the factor `solver`).
const NONLINEAR_KEYS: [(&str, &str); 6] = [
    ("steps", "steps"),
    ("max_iterations", "max_iterations"),
    ("residual_tolerance", "residual_tolerance"),
    ("energy_tolerance", "energy_tolerance"),
    ("indefinite_tangent", "indefinite_tangent"),
    ("solver", "factor"),
];

fn stabilisation_of(name: &str) -> IncompatibleStabilisation {
    match name {
        "rest_stress" => IncompatibleStabilisation::RestStress,
        "deviatoric" => IncompatibleStabilisation::Deviatoric,
        "linear_stress" => IncompatibleStabilisation::LinearStress,
        _ => IncompatibleStabilisation::Off,
    }
}

impl SolidCase {
    fn nonlinear_data(&self) -> Option<Value> {
        self.nonlinear.as_ref().map(|t| t.to_json()["nonlinear"].clone())
    }

    /// The refusals of ADR 0867 D1 that the schema cannot see (called only for a case with `[nonlinear]`).
    fn nonlinear_errors(&self) -> Vec<Diagnostic> {
        let t = &self.text;
        let mut out = Vec::new();
        let Some(n) = self.nonlinear_data() else {
            return out;
        };
        if !self.given("nonlinear.steps") {
            out.push(diag(t, "nonlinear.steps", "required: the number of load steps"));
        }
        for k in ["residual_tolerance", "energy_tolerance"] {
            let v = f64_at(&n, k);
            if !(v > 0.0 && v.is_finite()) {
                out.push(diag(
                    t,
                    &format!("nonlinear.{k}"),
                    format!("{v:e}: must be positive and finite"),
                ));
            }
        }
        let incompatible = str_at(&n, "formulation") == "incompatible";
        if !incompatible && self.given("nonlinear.stabilisation") {
            out.push(diag(
                t,
                "nonlinear.stabilisation",
                "applies to formulation = incompatible",
            ));
        }
        let d = self.data();
        if incompatible {
            for name in sorted_names(&d["materials"]) {
                if str_at(&d["materials"][&name], "formulation") == "bbar" {
                    out.push(diag(
                        t,
                        "nonlinear.formulation",
                        format!("a block has one formulation: material '{name}' sets formulation = bbar"),
                    ));
                }
            }
        }
        for k in ["analysis", "solver", "reduction"] {
            if self.given(k) {
                let why = if k == "solver" {
                    "does not apply with [nonlinear] (the driver factors by nonlinear.factor)"
                } else {
                    "does not apply with [nonlinear]"
                };
                out.push(diag(t, k, why));
            }
        }
        if let Some(first) = sorted_names(&d["superelements"]).first() {
            out.push(Diagnostic {
                path: "superelements".to_string(),
                line: line_of(t, &format!("superelements.{first}")),
                message: "does not apply with [nonlinear]".to_string(),
            });
        }
        for k in INTERMEDIATE_TABLES {
            if self.given(k) {
                out.push(diag(t, k, "does not apply with [nonlinear]: one analysis per case"));
            }
        }
        out.extend(self.nl_transient_errors(&n));
        out.extend(self.retry_errors(&n));
        out
    }

    /// ADR 0867 D1: `formulation = "incompatible"` sets the incompatible-mode Hex8 on every block of the mesh; each block
    /// must be a Hex8 block. Nothing is set without `[nonlinear]` or with `formulation = "full"`.
    fn nonlinear_formulation(&self, mesh: &mut SolidMesh) -> Vec<Diagnostic> {
        let mut out = Vec::new();
        let Some(n) = self.nonlinear_data() else {
            return out;
        };
        if str_at(&n, "formulation") != "incompatible" {
            return out;
        }
        let path = "nonlinear.formulation";
        for (b, block) in mesh.blocks().iter().enumerate() {
            if block.kind() != ElementKind::Hex8 {
                out.push(diag(
                    &self.text,
                    path,
                    format!(
                        "incompatible is a Hex8 formulation: block {b} holds {} elements",
                        block.kind().name()
                    ),
                ));
            }
        }
        if !out.is_empty() {
            return out;
        }
        for b in 0..mesh.blocks().len() {
            if let Err(e) = mesh.set_block_property(b, BlockProperty::solid(SolidFormulation::Incompatible)) {
                out.push(diag(&self.text, path, e.to_string()));
            }
        }
        out
    }

    /// ADR 0867 D1: the stabilisation rule of the modes, set on the model of a case with `[nonlinear]`.
    fn nonlinear_stabilisation(&self, model: &mut SolidModel) {
        if let Some(n) = self.nonlinear_data() {
            model.set_incompatible_stabilisation(stabilisation_of(str_at(&n, "stabilisation")));
        }
    }

    /// The options of `[nonlinear]`, `None` without it.
    fn nonlinear_setup(&self) -> Option<NonlinearSetup> {
        let n = self.nonlinear_data()?;
        let int = |k: &str, d: i64| n[k].as_i64().unwrap_or(d).max(0) as usize;
        let factor = str_at(&n, "factor").to_string();
        let mut options = NewtonOptions::new(int("steps", 1))
            .indefinite_retry(self.indefinite_retry())
            .max_iterations(int("max_iterations", 20))
            .factor(if factor == "supernodal" {
                DirectFactor::SupernodalNestedDissection
            } else {
                DirectFactor::Envelope
            })
            .indefinite_tangent(n["indefinite_tangent"].as_bool().unwrap_or(false));
        options.residual_tolerance = f64_at(&n, "residual_tolerance");
        options.energy_tolerance = f64_at(&n, "energy_tolerance");
        options.max_halvings = int("max_halvings", 5);
        Some(NonlinearSetup {
            options,
            factor,
            formulation: str_at(&n, "formulation").to_string(),
            stabilisation: str_at(&n, "stabilisation").to_string(),
        })
    }
}

/// A refusal or failure of the driver: at the key of `[nonlinear]` the library names, else at the table.
fn nonlinear_diag(text: &str, e: &FemError) -> Diagnostic {
    let key = match e {
        FemError::InvalidValue { key, .. } => NONLINEAR_KEYS.iter().find(|(k, _)| k == key).map(|(_, own)| *own),
        _ => None,
    };
    match key {
        Some(k) => diag(text, &format!("nonlinear.{k}"), e.to_string()),
        None => diag(text, "nonlinear", e.to_string()),
    }
}

/// Runs a built case with `[nonlinear]` (no file written): `rcfd_fem::nonlinear::solve` of the model with its dead loads
/// and prescribed displacements in the load steps of the table (ADR 0867 D2).
pub fn run_nonlinear(setup: SolidSetup) -> Result<NonlinearRun, Vec<Diagnostic>> {
    let Some(nl) = setup.nonlinear.clone() else {
        return Err(vec![diag(&setup.text, "", "no table [nonlinear] in this case")]);
    };
    if setup.nl_transient.is_some() {
        return Err(vec![diag(
            &setup.text,
            "nonlinear.study",
            "study = transient is run by run_nl_transient or run_solid_case_any (ADR 1002)",
        )]);
    }
    let result =
        nonlinear::solve(&setup.model, &[], &[], &nl.options).map_err(|e| vec![nonlinear_diag(&setup.text, &e)])?;
    let report = nonlinear_report(&setup, &nl, &result).map_err(|e| vec![nonlinear_diag(&setup.text, &e)])?;
    Ok(NonlinearRun {
        setup,
        result,
        report,
        written: Vec::new(),
    })
}

/// The Cauchy stress of a nonlinear static result (F-1011, ADR 1011 D1): Voigt order xx, yy, zz, xy, yz, zx with tensor
/// shear, NaN where there is none.
struct CauchyStress {
    /// Per node, the mean of the extrapolated values of its elements weighted by their reference volumes; NaN at a node of
    /// no solid element, of wedges alone (ADR 1000 D5: no extrapolation) or between different materials.
    nodes: Vec<[f64; 6]>,
    /// Per element, the mean over its points weighted by the reference volume; NaN for a shell or a beam.
    elements: Vec<[f64; 6]>,
}

fn identity_plus(h: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    std::array::from_fn(|i| std::array::from_fn(|j| h[i][j] + if i == j { 1.0 } else { 0.0 }))
}

fn det3(f: &[[f64; 3]; 3]) -> f64 {
    f[0][0] * (f[1][1] * f[2][2] - f[1][2] * f[2][1]) - f[0][1] * (f[1][0] * f[2][2] - f[1][2] * f[2][0])
        + f[0][2] * (f[1][0] * f[2][1] - f[1][1] * f[2][0])
}

/// The push-forward `sigma = F S F^T / det F` of a second Piola-Kirchhoff stress (ADR 1011 arithmetic 1).
fn push_forward(f: &[[f64; 3]; 3], s: &[f64; 6]) -> [f64; 6] {
    let t = [[s[0], s[3], s[5]], [s[3], s[1], s[4]], [s[5], s[4], s[2]]];
    let j = det3(f);
    [(0, 0), (1, 1), (2, 2), (0, 1), (1, 2), (2, 0)].map(|(i, k)| {
        let mut v = 0.0;
        for (a, row) in t.iter().enumerate() {
            for (b, x) in row.iter().enumerate() {
                v += f[i][a] * x * f[k][b];
            }
        }
        v / j
    })
}

/// The reference volume `w det J` and the Cauchy stress at each point of the stiffness rule of the solid element `e`, from
/// the second Piola-Kirchhoff stress of the driver and the deformation gradient it belongs to (ADR 1011 finding 2): `F` for
/// Full, `F_bar` for BBar, `F` with the mode part for Incompatible.
fn point_cauchy_stress(
    model: &SolidModel,
    e: usize,
    material: &Material,
    result: &NonlinearResult,
) -> Result<(Vec<f64>, Vec<[f64; 6]>), FemError> {
    use rcfd_fem::element::element_for;
    use rcfd_fem::material::PointContext;
    use rcfd_fem::nl_incompatible::{modes_and_strains_with, point_gradients};
    let mesh = model.mesh();
    let kind = mesh.element_kind(e);
    let element = element_for(kind);
    let nodes = mesh.element_nodes(e);
    let coords: Vec<Vec3> = nodes.iter().map(|&n| mesh.nodes()[n]).collect();
    let u: Vec<f64> = nodes
        .iter()
        .flat_map(|&n| result.result.displacement(n)[..3].iter().copied())
        .collect();
    let state = &result.states[e];
    let points = element.integration_points(&coords, element.stiffness_rule())?;
    let weights: Vec<f64> = points.iter().map(|p| p.weight).collect();
    let compatible = || -> Vec<[[f64; 3]; 3]> {
        points
            .iter()
            .map(|p| {
                let mut h = [[0.0; 3]; 3];
                for (g, ua) in p.geometry.grad.iter().zip(u.chunks(3)) {
                    for (row, x) in h.iter_mut().zip(ua) {
                        for (v, gj) in row.iter_mut().zip(g) {
                            *v += x * gj;
                        }
                    }
                }
                identity_plus(&h)
            })
            .collect()
    };
    let formulation = if kind == ElementKind::Hex8 {
        mesh.blocks()[mesh.block_of(e)].formulation()
    } else {
        SolidFormulation::Full
    };
    let (gradients, stresses) = match formulation {
        SolidFormulation::Full => (
            compatible(),
            nonlinear::element_second_piola_kirchhoff(element, &coords, material, &u, state)?,
        ),
        SolidFormulation::BBar => {
            // ADR 0506 D1: F_bar = (J_bar / J)^(1/3) F with J_bar the volume mean of J.
            let mut f = compatible();
            let volume: f64 = weights.iter().sum();
            let mean = f.iter().zip(&weights).map(|(f, w)| w * det3(f)).sum::<f64>() / volume;
            for f in &mut f {
                let a = (mean / det3(f)).cbrt();
                *f = f.map(|row| row.map(|x| a * x));
            }
            (
                f,
                nonlinear::hex8_second_piola_kirchhoff(formulation, &coords, material, &u, state)?,
            )
        }
        SolidFormulation::Incompatible => {
            let context = PointContext::default();
            let rule = model.incompatible_stabilisation_rule();
            let (modes, strains) = modes_and_strains_with(&coords, material, &u, state, &context, rule)?;
            let f = point_gradients(&coords, &u, &modes)?
                .iter()
                .map(|(hc, fm)| identity_plus(&std::array::from_fn(|i| std::array::from_fn(|j| hc[i][j] + fm[i][j]))))
                .collect();
            let n = material.state_size();
            let s = strains
                .iter()
                .enumerate()
                .map(|(q, strain)| {
                    Ok(material
                        .stress(strain, &context, &state.values()[q * n..(q + 1) * n])?
                        .0)
                })
                .collect::<Result<Vec<_>, FemError>>()?;
            (f, s)
        }
        other => {
            return Err(FemError::InvalidValue {
                key: "formulation",
                reason: format!("no Cauchy stress of the {} formulation", other.name()),
            })
        }
    };
    let cauchy = gradients
        .iter()
        .zip(&stresses)
        .map(|(f, s)| push_forward(f, s))
        .collect();
    Ok((weights, cauchy))
}

/// The Cauchy stress at the elements and the nodes of a nonlinear static result (ADR 1011 D1), in element order.
fn cauchy_stress(model: &SolidModel, result: &NonlinearResult) -> Result<CauchyStress, FemError> {
    use rcfd_fem::recover::extrapolation_matrix;
    let mesh = model.mesh();
    let materials = model.material_indices()?;
    let n = mesh.nodes().len();
    let mut elements = vec![[f64::NAN; 6]; mesh.n_elements()];
    let mut sum = vec![[0.0; 6]; n];
    let mut weight = vec![0.0; n];
    let mut first: Vec<Option<usize>> = vec![None; n];
    let mut interface = vec![false; n];
    let add = |to: &mut [f64; 6], w: f64, v: &[f64; 6]| {
        for (t, x) in to.iter_mut().zip(v) {
            *t += w * x;
        }
    };
    for (e, value) in elements.iter_mut().enumerate() {
        let kind = mesh.element_kind(e);
        if !kind.is_solid() {
            continue;
        }
        let m = materials[e];
        let material = &model.materials()[m].1;
        let (weights, points) =
            point_cauchy_stress(model, e, material, result).map_err(|source| FemError::Element {
                element: e,
                source: Box::new(source),
            })?;
        let volume: f64 = weights.iter().sum();
        let mut mean = [0.0; 6];
        for (w, s) in weights.iter().zip(&points) {
            add(&mut mean, *w, s);
        }
        *value = mean.map(|x| x / volume);
        for &node in mesh.element_nodes(e) {
            let f = *first[node].get_or_insert(m);
            interface[node] |= model.materials()[f].1 != *material;
        }
        for (&node, row) in mesh.element_nodes(e).iter().zip(extrapolation_matrix(kind)) {
            let mut at_node = [0.0; 6];
            for (w, s) in row.iter().zip(&points) {
                add(&mut at_node, *w, s);
            }
            weight[node] += volume;
            add(&mut sum[node], volume, &at_node);
        }
    }
    let nodes = (0..n)
        .map(|i| {
            if interface[i] || weight[i] <= 0.0 {
                [f64::NAN; 6]
            } else {
                sum[i].map(|x| x / weight[i])
            }
        })
        .collect();
    Ok(CauchyStress { nodes, elements })
}

/// The JSON report of a nonlinear static run (ADR 0867 D2; `cauchy_stress` ADR 1011 D2).
fn nonlinear_report(setup: &SolidSetup, nl: &NonlinearSetup, run: &NonlinearResult) -> Result<Value, FemError> {
    let model = &setup.model;
    let mesh = model.mesh();
    let result = &run.result;
    let n = mesh.nodes().len();
    let mut r = Map::new();
    r.insert("format".into(), json!(REPORT_FORMAT));
    r.insert("title".into(), json!(setup.title));
    r.insert("mesh".into(), json!({"nodes": n, "elements": mesh.n_elements()}));
    surface_force::add_to_report(&mut r, setup);
    by_material::add_to_report(&mut r, setup);
    r.insert("analysis".into(), json!("nonlinear_static"));
    r.insert("unknowns".into(), json!(model.dof_map().n_equations()));
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for node in 0..n {
        let u = result.displacement(node);
        for c in 0..3.min(u.len()) {
            lo[c] = lo[c].min(u[c]);
            hi[c] = hi[c].max(u[c]);
        }
    }
    let (mag, mag_node) = max_by_index((0..n).map(|node| {
        let u = result.displacement(node);
        u.iter().map(|x| x * x).sum::<f64>().sqrt()
    }));
    r.insert(
        "displacement".into(),
        json!({"max_magnitude": mag, "max_magnitude_node": mag_node, "min": lo, "max": hi}),
    );
    let mut reactions = Map::new();
    if let Some(re) = result.reactions() {
        let rd = result.dofs();
        let sum = |nodes: &mut dyn Iterator<Item = usize>| {
            let mut s = [0.0; 3];
            for node in nodes {
                for (c, sc) in s.iter_mut().enumerate() {
                    if let Some(eq) = rd.equation(node, c) {
                        *sc += re[eq];
                    }
                }
            }
            s
        };
        for (name, set) in &setup.constraint_sets {
            let nodes = mesh.node_set(set).unwrap_or(&[]);
            reactions.insert(name.clone(), json!(sum(&mut nodes.iter().copied())));
        }
        reactions.insert("total".into(), json!(sum(&mut (0..n))));
    }
    r.insert("reactions".into(), Value::Object(reactions));
    let stress = cauchy_stress(model, run)?;
    let nodes_vm: Vec<f64> = stress.nodes.iter().map(von_mises).collect();
    let elements_vm: Vec<f64> = stress.elements.iter().map(von_mises).collect();
    let (vm, vm_node) = max_by_index(nodes_vm.iter().copied());
    let (evm, evm_el) = max_by_index(elements_vm.iter().copied());
    r.insert(
        "cauchy_stress".into(),
        json!({"von_mises_max": vm, "von_mises_max_node": vm_node,
               "element_von_mises_max": evm, "element_von_mises_max_element": evm_el,
               "nodes": stress.nodes, "nodes_von_mises": nodes_vm,
               "elements": stress.elements, "elements_von_mises": elements_vm}),
    );
    by_material::cauchy_stress(&mut r, setup, &nodes_vm, &elements_vm);
    let o = &nl.options;
    r.insert(
        "solver".into(),
        json!({"name": "newton", "factor": nl.factor, "steps": o.steps, "max_iterations": o.max_iterations,
               "residual_tolerance": o.residual_tolerance, "energy_tolerance": o.energy_tolerance,
               "max_halvings": o.max_halvings, "indefinite_tangent": o.indefinite_tangent,
               "formulation": nl.formulation, "stabilisation": nl.stabilisation}),
    );
    let increments: Vec<Value> = run
        .steps
        .iter()
        .map(|s| {
            json!({"step": s.step, "load_factor": s.load_factor, "halvings": s.halvings,
                   "iterations": s.energies.len(), "residuals": s.residuals, "energies": s.energies})
        })
        .collect();
    r.insert("increments".into(), Value::Array(increments));
    nl_retry::add_to_report(&mut r, o, &run.steps);
    mesh_order::add_to_report(&mut r, setup);
    Ok(Value::Object(r))
}

/// The `.vtu` text of a nonlinear static result: the mesh with the point array `displacement` (ADR 0867 D2), then the
/// point and the cell arrays `cauchy_stress` (6) and `cauchy_von_mises` (1) (ADR 1011 D3).
pub fn nonlinear_vtu_string(model: &SolidModel, result: &NonlinearResult) -> rcfd_core::Result<String> {
    use rcfd_io::vtk::{fe_vtu_string, FeArray, FeCellBlock};
    let mesh = model.mesh();
    let displacement: Vec<f64> = (0..mesh.nodes().len())
        .flat_map(|node| {
            let u = result.result.displacement(node);
            (0..3).map(move |c| u.get(c).copied().unwrap_or(0.0))
        })
        .collect();
    let stress = cauchy_stress(model, result).map_err(|e| rcfd_core::Error::InvalidValue {
        path: "cauchy_stress".into(),
        reason: e.to_string(),
    })?;
    let mut cells: Vec<(u8, Vec<usize>)> = Vec::with_capacity(mesh.blocks().len());
    for block in mesh.blocks() {
        let (ty, perm) = vtk_from_fem(block.kind())?;
        let connectivity = block.connectivity().chunks(block.kind().nodes_per_element());
        cells.push((ty, connectivity.flat_map(|c| perm.iter().map(|&a| c[a])).collect()));
    }
    let blocks: Vec<FeCellBlock> = cells
        .iter()
        .map(|(ty, c)| FeCellBlock {
            cell_type: *ty,
            connectivity: c,
        })
        .collect();
    fn array<'a>(name: &'a str, components: usize, values: &'a [f64]) -> FeArray<'a> {
        FeArray {
            name,
            components,
            values,
        }
    }
    let nodes: Vec<f64> = stress.nodes.iter().flatten().copied().collect();
    let elements: Vec<f64> = stress.elements.iter().flatten().copied().collect();
    let nodes_vm: Vec<f64> = stress.nodes.iter().map(von_mises).collect();
    let elements_vm: Vec<f64> = stress.elements.iter().map(von_mises).collect();
    fe_vtu_string(
        mesh.nodes(),
        &blocks,
        &[
            array("displacement", 3, &displacement),
            array("cauchy_stress", 6, &nodes),
            array("cauchy_von_mises", 1, &nodes_vm),
        ],
        &[
            array("cauchy_stress", 6, &elements),
            array("cauchy_von_mises", 1, &elements_vm),
        ],
    )
}

/// Writes the `.vtu` and the report of a nonlinear static run into the folder of `out`.
fn write_nonlinear(mut run: NonlinearRun, out: &mut Output) -> Result<NonlinearRun, Vec<Diagnostic>> {
    let t = run.setup.text.clone();
    let mut outputs = Map::new();
    if !run.setup.vtu.is_empty() {
        let p = out.path(&run.setup.vtu);
        let text = nonlinear_vtu_string(&run.setup.model, &run.result)
            .and_then(|text| with_labels(&run.setup, text))
            .map_err(|e| vec![diag(&t, "output.vtu", e.to_string())])?;
        out.write(&p, &text, &t, "output.vtu")?;
        outputs.insert("vtu".into(), json!(p.to_string_lossy()));
        run.written.push(p);
    }
    let name = run.setup.report.clone();
    write_report_any(&mut run.report, outputs, &name, out, &t, &mut run.written)?;
    Ok(run)
}

// ------------------------------------------------------------------------------------------------------------------------
// F-403 part 2 (ADR 0866): cyclic modes, harmonic response, linear transient; the mesh map, linear constraints, rigid
// sets, supports, the cyclic constraint and element properties.

/// The analysis tables of ADR 0866, in ascending order of their names (one analysis per case with those of ADR 0863).
const DYNAMIC_TABLES: [&str; 3] = ["cyclic_modal", "harmonic", "transient"];

/// The model-data tables of ADR 0866 D1.
const MODEL_DATA_TABLES: [&str; 6] = [
    "cyclic",
    "linear_constraints",
    "mesh_map",
    "properties",
    "rigid_sets",
    "supports",
];

/// The fields of ADR 0866 added to [`intermediate_schema`].
fn dynamic_fields(s: Schema) -> Schema {
    let test = |default: &str| {
        Schema::enumeration(default, &["relative", "backward"]).doc("The residual measure of each pair (ADR 0354)")
    };
    let tol = || {
        Schema::float(1e-10)
            .range(0.0, 1.0)
            .doc("The residual tolerance of each pair")
    };
    let set = |doc: &str| Schema::string("").doc(doc);
    let mesh_map = Schema::object()
        .doc("A map of the box generator's nodes (ADR 0866 D1)")
        .field(
            "kind",
            Schema::enumeration("polar", &["polar", "rotate_z"])
                .doc("polar: (r, phi, z) to (r cos phi, r sin phi, z); rotate_z: a turn about z (required)"),
        )
        .field(
            "angle",
            Schema::float(0.0).doc("rotate_z: the angle about z, degrees (required there)"),
        )
        .field(
            "hex20",
            Schema::boolean(false).doc("Upgrade the Hex8 box to Hex20 with every node placed by the map"),
        )
        .optional();
    let linear = Schema::object()
        .doc("u.n = value at every node of a node set (ADR 0296)")
        .field("set", set("The node set (required)"))
        .field(
            "direction",
            Schema::list(Schema::float(0.0)).doc("n, 3 numbers, not zero (required)"),
        )
        .field(
            "value",
            Schema::float(0.0)
                .dim(Dimension::LENGTH)
                .doc("The right-hand side, a length"),
        );
    let rigid = Schema::object()
        .doc("The nodes of a node set follow a reference point rigidly (ADR 0296)")
        .field("set", set("The node set (required)"))
        // F-1121 (ADR 1280)
        .field(
            "element_set",
            opt_in(Schema::string(""))
                .doc("An element set made rigid, in the place of set; reference is then optional"),
        )
        .field("reference", len3().doc("The reference point (required)"));
    let support = Schema::object()
        .doc("An elastic support to ground (ADR 0296)")
        .field(
            "kind",
            Schema::enumeration("spring", &["spring", "foundation"]).doc("spring: per node; foundation: per area"),
        )
        .field("set", set("spring: a node set; foundation: a surface set (required)"))
        .field(
            "component",
            Schema::enumeration("x", &["x", "y", "z"]).doc("spring: the component (required)"),
        )
        .field(
            "stiffness",
            Schema::float(0.0).doc("N/m per node (spring) or Pa/m (foundation), positive (required)"),
        );
    let cyclic = Schema::object()
        .doc("Cyclic symmetry of one sector (ADR 0386)")
        .field("low", Schema::string("ymin").doc("The surface set of the low boundary"))
        .field(
            "high",
            Schema::string("ymax").doc("The surface set of the high boundary"),
        )
        .field(
            "axis",
            Schema::list(Schema::float(0.0)).doc("The axis (3 numbers); empty = z"),
        )
        .field("origin", len3().doc("A point on the axis; empty = the origin"))
        .field(
            "sectors",
            Schema::int(0)
                .range(0.0, 1.0e6)
                .doc("The number of sectors, at least 2 (required)"),
        )
        .optional();
    let property = Schema::object()
        .doc("The property of the solid blocks of an element set (ADR 0291 D3)")
        .field("element_set", set("The element set (required)"))
        .field(
            "formulation",
            Schema::enumeration("full", &["full", "bbar", "incompatible"]).doc("The Hex8 formulation"),
        );
    let cyclic_modal = Schema::object()
        .doc("The modes of the sector by harmonic index (ADR 0386)")
        .field(
            "harmonics",
            Schema::list(Schema::int(0).range(0.0, 1.0e6))
                .doc("The harmonic indices, increasing, each at most N/2 (required)"),
        )
        .field(
            "modes",
            Schema::int(2).range(1.0, 1.0e4).doc("The modes per harmonic index"),
        )
        .field("tolerance", tol())
        .field("residual_test", test("relative"))
        .optional();
    let harmonic = Schema::object()
        .doc("The harmonic response by mode superposition (ADR 0391)")
        .field("modes", Schema::int(10).range(1.0, 1.0e4).doc("The modes of the basis"))
        .field("tolerance", tol())
        .field("residual_test", test("relative"))
        .field(
            "damping_ratio",
            Schema::float(0.0)
                .range(0.0, 1.0e3)
                .doc("The modal damping ratio of every mode"),
        )
        .field(
            "static_correction",
            Schema::boolean(true).doc("The static correction of the truncated modes"),
        )
        .field(
            "load",
            Schema::enumeration("model", &["model", "mode"]).doc("model: the case's loads; mode: M phi_mode"),
        )
        .field(
            "mode",
            Schema::int(1)
                .range(1.0, 1.0e4)
                .doc("load = mode: the mode of the basis"),
        )
        .field(
            "frequencies",
            Schema::list(Schema::float(0.0)).doc("The angular frequencies, positive and increasing (required)"),
        )
        .field(
            "relative_to_mode",
            Schema::int(0)
                .range(0.0, 1.0e4)
                .doc("0: frequencies in rad/s; m: in multiples of omega_m of the basis"),
        )
        .optional();
    let transient = Schema::object()
        .doc("Linear transient dynamics (ADR 0389)")
        .field(
            "time_step",
            Schema::float(0.0).doc("The time step, s; with relative_to_mode = m, omega_m dt (required)"),
        )
        .field(
            "relative_to_mode",
            Schema::int(0)
                .range(0.0, 1.0e4)
                .doc("0: time_step in s; m: dt = time_step / omega_m"),
        )
        .field(
            "steps",
            Schema::int(0)
                .range(0.0, 1.0e9)
                .doc("The number of steps, at least 1 (required)"),
        )
        .field(
            "method",
            Schema::enumeration("newmark", &["newmark", "generalised_alpha"]).doc("The integration method"),
        )
        .field("beta", Schema::float(0.25).doc("newmark: beta"))
        .field("gamma", Schema::float(0.5).doc("newmark: gamma"))
        .field(
            "rho_inf",
            Schema::float(1.0)
                .range(0.0, 1.0)
                .doc("generalised_alpha: the spectral radius at infinite frequency"),
        )
        .field(
            "initial",
            Schema::enumeration("rest", &["rest", "mode"]).doc("rest: u = v = 0; mode: u = amplitude phi_mode"),
        )
        .field("mode", Schema::int(1).range(1.0, 1.0e4).doc("initial = mode: the mode"))
        .field("amplitude", Schema::float(1.0).doc("initial = mode: the factor of phi"))
        .field(
            "modes",
            Schema::int(0)
                .range(0.0, 1.0e4)
                .doc("The modes computed (0 = the larger of mode and relative_to_mode)"),
        )
        .field("tolerance", tol())
        .field("residual_test", test("relative"))
        .field("speed_history", speed_history::table())
        .optional();
    s.field("cyclic", cyclic)
        .field("cyclic_modal", cyclic_modal)
        .field("harmonic", harmonic)
        .field(
            "linear_constraints",
            Schema::named(linear).doc("Linear constraints along a direction (ADR 0866)"),
        )
        .field("mesh_map", mesh_map)
        .field(
            "properties",
            Schema::named(property).doc("Element properties (ADR 0866)"),
        )
        .field("rigid_sets", Schema::named(rigid).doc("Rigid sets (ADR 0866)"))
        .field("supports", Schema::named(support).doc("Elastic supports (ADR 0866)"))
        .field("transient", transient)
}

/// An analysis of ADR 0866 and its options.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum DynamicAnalysis {
    /// `[cyclic_modal]`: the modes of the sector at each harmonic index.
    CyclicModal {
        /// The harmonic indices.
        harmonics: Vec<usize>,
        /// The options of each harmonic index.
        options: ModalOptions,
    },
    /// `[harmonic]`: the response by mode superposition at each frequency.
    Harmonic {
        /// The options of the modal basis.
        modal: ModalOptions,
        /// The modal damping ratio.
        damping_ratio: f64,
        /// The static correction.
        static_correction: bool,
        /// `Some(m)`: the load `M phi_m`; `None`: the case's loads.
        mode_load: Option<usize>,
        /// `frequencies` as given.
        frequencies: Vec<f64>,
        /// 0: rad/s; `m`: multiples of `omega_m`.
        relative_to_mode: usize,
    },
    /// `[transient]`: the integration from an initial state.
    Transient {
        /// The options of the modal analysis, when a mode is needed.
        modal: Option<ModalOptions>,
        /// `time_step` as given.
        time_step: f64,
        /// 0: seconds; `m`: `dt = time_step / omega_m`.
        relative_to_mode: usize,
        /// The number of steps.
        steps: u64,
        /// The method.
        method: Method,
        /// `Some((mode, amplitude))`: `u_0 = amplitude phi_mode`; `None`: at rest.
        initial: Option<(usize, f64)>,
    },
}

impl DynamicAnalysis {
    /// The name of the table.
    pub fn table(&self) -> &'static str {
        match self {
            DynamicAnalysis::CyclicModal { .. } => "cyclic_modal",
            DynamicAnalysis::Harmonic { .. } => "harmonic",
            DynamicAnalysis::Transient { .. } => "transient",
        }
    }
}

/// The sweep of a `[harmonic]` run.
#[derive(Debug, Clone)]
pub struct HarmonicSweep {
    /// The eigenvalues of the basis.
    pub eigenvalues: Vec<f64>,
    /// The angular frequencies evaluated, rad/s.
    pub omegas: Vec<f64>,
    /// The real load vector over the mesh equations.
    pub load: Vec<f64>,
    /// The response at each frequency.
    pub responses: Vec<HarmonicResponse>,
}

/// The history of a `[transient]` run, step 0 included.
#[derive(Debug, Clone)]
pub struct TransientHistory {
    /// The time step, s.
    pub time_step: f64,
    /// `omega_m` of `relative_to_mode`, else of the initial mode; `None` without a modal analysis.
    pub omega: Option<f64>,
    /// The time of each step.
    pub time: Vec<f64>,
    /// The kinetic energy of each step.
    pub kinetic: Vec<f64>,
    /// The strain energy of each step.
    pub strain: Vec<f64>,
    /// With `initial = "mode"`: `phi^T M u` of each step (empty otherwise).
    pub q: Vec<f64>,
    /// With `initial = "mode"`: `phi^T M v` of each step.
    pub p: Vec<f64>,
    /// The displacement of the last step, one value per mesh equation.
    pub displacement: Vec<f64>,
    /// The velocity of the last step, one value per mesh equation.
    pub velocity: Vec<f64>,
}

/// The outcome of an analysis of ADR 0866.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum DynamicOutcome {
    /// The modes of each harmonic index.
    CyclicModal(Vec<HarmonicModes>),
    /// The harmonic sweep.
    Harmonic(HarmonicSweep),
    /// The transient history.
    Transient(TransientHistory),
}

/// A run of ADR 0866: the setup, its outcome, the report and the files written.
#[derive(Debug, Clone)]
pub struct DynamicRun {
    /// The setup.
    pub setup: SolidSetup,
    /// The outcome.
    pub outcome: DynamicOutcome,
    /// The JSON report.
    pub report: Value,
    /// The files written.
    pub written: Vec<PathBuf>,
}

/// The nodes of a mesh moved by `map`, its blocks and sets kept.
fn remapped(mesh: &SolidMesh, map: impl Fn(Vec3) -> Vec3) -> rcfd_fem::Result<SolidMesh> {
    let mut out = SolidMesh::new(mesh.nodes().iter().map(|&p| map(p)).collect())?;
    for b in mesh.blocks() {
        out.add_block(b.kind(), b.connectivity().to_vec())?;
    }
    for n in mesh.node_set_names() {
        out.add_node_set(n, mesh.node_set(n).unwrap_or_default().to_vec())?;
    }
    for n in mesh.element_set_names() {
        out.add_element_set(n, mesh.element_set(n).unwrap_or_default().to_vec())?;
    }
    for n in mesh.surface_set_names() {
        out.add_surface_set(n, mesh.surface_set(n).unwrap_or_default().to_vec())?;
    }
    Ok(out)
}

fn component_of(s: &str) -> usize {
    match s {
        "y" => 1,
        "z" => 2,
        _ => 0,
    }
}

fn matvec(m: &CsrMatrix, x: &[f64]) -> Vec<f64> {
    let mut y = vec![0.0; m.n];
    m.matvec(x, &mut y);
    y
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Whether a list is 3 finite numbers, not all zero.
fn direction_ok(n: &[f64]) -> bool {
    n.len() == 3 && n.iter().all(|v| v.is_finite()) && n.iter().any(|&v| v != 0.0)
}

impl SolidCase {
    fn ext(&self) -> Value {
        self.intermediate
            .as_ref()
            .map(SettingsTree::to_json)
            .unwrap_or_default()
    }

    /// ADR 0866 D1: the box generator's mesh moved by `[mesh_map]` (the mesh itself without the table).
    fn mapped(&self, mesh: SolidMesh) -> Result<SolidMesh, Diagnostic> {
        if !self.given("mesh_map") {
            return Ok(mesh);
        }
        let x = self.ext();
        let m = &x["mesh_map"];
        let hex20 = m["hex20"].as_bool().unwrap_or(false);
        let built = if str_at(m, "kind") == "rotate_z" {
            let a = f64_at(m, "angle").to_radians();
            let (c, s) = (a.cos(), a.sin());
            let map = move |p: Vec3| [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]];
            if hex20 {
                upgrade_to_hex20_mapped(&mesh, map).map(|(m, _)| m)
            } else {
                remapped(&mesh, map)
            }
        } else {
            let map = |p: Vec3| [p[0] * p[1].cos(), p[0] * p[1].sin(), p[2]];
            if hex20 {
                upgrade_to_hex20_mapped(&mesh, map).map(|(m, _)| m)
            } else {
                remapped(&mesh, map)
            }
        };
        built.map_err(|e| diag(&self.text, "mesh_map", e.to_string()))
    }

    /// ADR 0866 D1: `[properties.<name>]` on the blocks of their element sets.
    fn properties(&self, mesh: &mut SolidMesh) -> Vec<Diagnostic> {
        let t = &self.text;
        let x = self.ext();
        let mut out = Vec::new();
        for name in sorted_names(&x["properties"]) {
            let v = &x["properties"][&name];
            let path = format!("properties.{name}");
            let set_name = str_at(v, "element_set");
            let Some(set) = mesh.element_set(set_name) else {
                let known: Vec<&str> = mesh.element_set_names().collect();
                out.push(diag(
                    t,
                    &format!("{path}.element_set"),
                    format!(
                        "element set '{set_name}' does not exist (element sets: {})",
                        known.join(", ")
                    ),
                ));
                continue;
            };
            let formulation = match str_at(v, "formulation") {
                "bbar" => SolidFormulation::BBar,
                "incompatible" => SolidFormulation::Incompatible,
                _ => SolidFormulation::Full,
            };
            let mut held = vec![0usize; mesh.blocks().len()];
            for &e in set {
                held[mesh.block_of(e)] += 1;
            }
            let mut blocks = Vec::new();
            let mut problem = None;
            for (b, &n) in held.iter().enumerate().filter(|(_, &n)| n > 0) {
                let block = &mesh.blocks()[b];
                if n != block.len() {
                    problem.get_or_insert(format!(
                        "a property is a property of a whole block: element set '{set_name}' holds {n} of the {} \
                         elements of block {b}",
                        block.len()
                    ));
                } else if block.property().is_some() {
                    problem.get_or_insert(format!("block {b} already has a property"));
                }
                blocks.push(b);
            }
            if let Some(m) = problem {
                out.push(diag(t, &path, m));
                continue;
            }
            for b in blocks {
                if let Err(e) = mesh.set_block_property(b, BlockProperty::solid(formulation)) {
                    out.push(diag(t, &format!("{path}.formulation"), e.to_string()));
                }
            }
        }
        out
    }

    /// ADR 0866 D1: the linear constraints, rigid sets, cyclic constraint and supports, in that order.
    fn model_data(&self, model: &mut SolidModel) -> Vec<Diagnostic> {
        let t = &self.text;
        let x = self.ext();
        let mut out = Vec::new();
        let node_set_missing = |model: &SolidModel, set: &str| {
            model.mesh().node_set(set).is_none().then(|| {
                let known: Vec<&str> = model.mesh().node_set_names().collect();
                format!("node set '{set}' does not exist (node sets: {})", known.join(", "))
            })
        };
        let surface_set_missing = |model: &SolidModel, set: &str| {
            model.mesh().surface_set(set).is_none().then(|| {
                let known: Vec<&str> = model.mesh().surface_set_names().collect();
                format!(
                    "surface set '{set}' does not exist (surface sets: {})",
                    known.join(", ")
                )
            })
        };
        for name in sorted_names(&x["linear_constraints"]) {
            let v = &x["linear_constraints"][&name];
            let path = format!("linear_constraints.{name}");
            let set = str_at(v, "set");
            if let Some(m) = node_set_missing(model, set) {
                out.push(diag(t, &format!("{path}.set"), m));
                continue;
            }
            let n = floats(v, "direction");
            if !direction_ok(&n) {
                continue;
            }
            let nodes = model.mesh().node_set(set).unwrap_or_default().to_vec();
            for a in nodes {
                let terms: Vec<LinearTerm> = (0..3)
                    .filter(|&c| n[c] != 0.0)
                    .map(|c| LinearTerm::new(a, c, n[c]))
                    .collect();
                if let Err(e) = model.add_constraint(Constraint::linear(terms, f64_at(v, "value"))) {
                    out.push(diag(t, &path, e.to_string()));
                    break;
                }
            }
        }
        for name in sorted_names(&x["rigid_sets"]) {
            let v = &x["rigid_sets"][&name];
            if let Some(region) = self.rigid_region(&name) {
                out.extend(self.add_rigid_region(model, &name, region));
                continue;
            }
            let path = format!("rigid_sets.{name}");
            let set = str_at(v, "set");
            if let Some(m) = node_set_missing(model, set) {
                out.push(diag(t, &format!("{path}.set"), m));
                continue;
            }
            let r = floats(v, "reference");
            if r.len() != 3 {
                continue;
            }
            if let Err(e) = model.add_constraint(Constraint::rigid_set(set, vec3_of(&r))) {
                out.push(diag(t, &path, e.to_string()));
            }
        }
        if self.given("cyclic") {
            let v = &x["cyclic"];
            let before = out.len();
            for key in ["low", "high"] {
                if let Some(m) = surface_set_missing(model, str_at(v, key)) {
                    out.push(diag(t, &format!("cyclic.{key}"), m));
                }
            }
            let axis = floats(v, "axis");
            let origin = floats(v, "origin");
            let sectors = v["sectors"].as_i64().unwrap_or(0).max(0) as usize;
            if out.len() == before && sectors >= 2 && (axis.is_empty() || direction_ok(&axis)) {
                let axis = if axis.is_empty() {
                    [0.0, 0.0, 1.0]
                } else {
                    vec3_of(&axis)
                };
                let origin = if origin.len() == 3 { vec3_of(&origin) } else { [0.0; 3] };
                let c = Constraint::cyclic(str_at(v, "low"), str_at(v, "high"), axis, origin, sectors);
                if let Err(e) = model.add_constraint(c) {
                    out.push(diag(t, "cyclic", e.to_string()));
                }
            }
        }
        for name in sorted_names(&x["supports"]) {
            let v = &x["supports"][&name];
            let path = format!("supports.{name}");
            let set = str_at(v, "set");
            let k = f64_at(v, "stiffness");
            let (missing, support) = if str_at(v, "kind") == "foundation" {
                (surface_set_missing(model, set), ElasticSupport::foundation(set, k))
            } else {
                (
                    node_set_missing(model, set),
                    ElasticSupport::nodal_spring(set, component_of(str_at(v, "component")), k),
                )
            };
            if let Some(m) = missing {
                out.push(diag(t, &format!("{path}.set"), m));
                continue;
            }
            if let Err(e) = model.add_support(support) {
                out.push(diag(t, &path, e.to_string()));
            }
        }
        out
    }

    /// The refusals of ADR 0866 D1 and D2 that need no mesh (called only for a case with a table checked by
    /// [`intermediate_schema`]).
    fn dynamic_errors(&self) -> Vec<Diagnostic> {
        let t = &self.text;
        let x = self.ext();
        let main = self.data();
        let mut out = Vec::new();
        let required = |out: &mut Vec<Diagnostic>, path: &str, what: &str| {
            if !self.given(path) {
                out.push(diag(t, path, format!("required: {what}")));
            }
        };
        // D1: the mesh map.
        if self.given("mesh_map") {
            let m = &main["mesh"];
            let mm = &x["mesh_map"];
            if str_at(m, "source") == "file" || str_at(m, "generator") == "fan_blade" {
                out.push(diag(t, "mesh_map", "applies to the box generator only"));
            } else if mm["hex20"].as_bool() == Some(true) && str_at(m, "element") != "hex8" {
                out.push(diag(
                    t,
                    "mesh_map.hex20",
                    format!("upgrades a hex8 box, not {}", str_at(m, "element")),
                ));
            }
            required(&mut out, "mesh_map.kind", "polar or rotate_z");
            if str_at(mm, "kind") == "rotate_z" {
                required(&mut out, "mesh_map.angle", "the angle about z in degrees");
                if !f64_at(mm, "angle").is_finite() {
                    out.push(diag(t, "mesh_map.angle", "the angle is not finite"));
                }
            } else if self.given("mesh_map.kind") {
                if self.given("mesh_map.angle") {
                    out.push(diag(t, "mesh_map.angle", "does not apply to kind = \"polar\""));
                }
                let r0 = floats(m, "origin").first().copied().unwrap_or(0.0);
                if r0.is_nan() || r0 <= 0.0 {
                    out.push(diag(
                        t,
                        "mesh_map.kind",
                        format!("polar: the inner radius mesh.origin[0] = {r0} must be positive"),
                    ));
                }
            }
        }
        // D1: the named tables of model data.
        for name in sorted_names(&x["linear_constraints"]) {
            let p = format!("linear_constraints.{name}");
            required(&mut out, &format!("{p}.set"), "a node set");
            required(&mut out, &format!("{p}.direction"), "the direction (3 numbers)");
            let n = floats(&x["linear_constraints"][&name], "direction");
            if self.given(&format!("{p}.direction")) && !direction_ok(&n) {
                out.push(diag(
                    t,
                    &format!("{p}.direction"),
                    "the direction is 3 finite numbers, not zero",
                ));
            }
        }
        for name in sorted_names(&x["rigid_sets"]) {
            if let Some(region) = self.rigid_region(&name) {
                out.extend(self.rigid_region_errors(&name, region));
                continue;
            }
            let p = format!("rigid_sets.{name}");
            required(&mut out, &format!("{p}.set"), "a node set");
            required(&mut out, &format!("{p}.reference"), "the reference point (3 lengths)");
            if self.given(&format!("{p}.reference")) && floats(&x["rigid_sets"][&name], "reference").len() != 3 {
                out.push(diag(t, &format!("{p}.reference"), "expected 3 values"));
            }
        }
        for name in sorted_names(&x["supports"]) {
            let p = format!("supports.{name}");
            let v = &x["supports"][&name];
            required(&mut out, &format!("{p}.set"), "a set");
            required(&mut out, &format!("{p}.stiffness"), "the stiffness");
            let k = f64_at(v, "stiffness");
            if self.given(&format!("{p}.stiffness")) && !(k.is_finite() && k > 0.0) {
                out.push(diag(
                    t,
                    &format!("{p}.stiffness"),
                    format!("{k} must be positive and finite"),
                ));
            }
            if str_at(v, "kind") == "foundation" {
                if self.given(&format!("{p}.component")) {
                    out.push(diag(
                        t,
                        &format!("{p}.component"),
                        "does not apply to a foundation (it acts along the normal)",
                    ));
                }
            } else {
                required(
                    &mut out,
                    &format!("{p}.component"),
                    "the component of the spring (x, y or z)",
                );
            }
        }
        for name in sorted_names(&x["properties"]) {
            required(&mut out, &format!("properties.{name}.element_set"), "an element set");
        }
        let sectors = x["cyclic"]["sectors"].as_i64().unwrap_or(0);
        if self.given("cyclic") {
            required(&mut out, "cyclic.sectors", "the number of sectors");
            if self.given("cyclic.sectors") && sectors < 2 {
                out.push(diag(t, "cyclic.sectors", format!("{sectors}: at least 2 sectors")));
            }
            if self.given("cyclic.axis") && !direction_ok(&floats(&x["cyclic"], "axis")) {
                out.push(diag(t, "cyclic.axis", "the axis is 3 finite numbers, not zero"));
            }
            if !self.given("cyclic_modal") && !self.split_campbell() {
                out.push(diag(
                    t,
                    "cyclic",
                    "requires [cyclic_modal] (the cyclic constraint is the model of the modes by harmonic index)",
                ));
            }
        }
        // D2: the analyses.
        let Some(&table) = DYNAMIC_TABLES.iter().find(|k| self.given(k)) else {
            return out;
        };
        let mut all: Vec<&str> = INTERMEDIATE_TABLES
            .iter()
            .chain(DYNAMIC_TABLES.iter())
            .copied()
            .filter(|k| self.given(k))
            .collect();
        all.sort_unstable();
        let first = all[0];
        for k in all.iter().skip(1) {
            if DYNAMIC_TABLES.contains(k) || DYNAMIC_TABLES.contains(&first) {
                out.push(diag(t, k, format!("one analysis per case: [{first}] is given")));
            }
        }
        if self.given("nonlinear") {
            out.push(diag(t, table, "does not apply with [nonlinear]: one analysis per case"));
        }
        if self.given("analysis") && !INTERMEDIATE_TABLES.iter().any(|k| self.given(k)) {
            out.push(diag(
                t,
                "analysis",
                format!("does not apply: the analysis is [{table}]"),
            ));
        }
        if self.given("reduction") {
            out.push(diag(t, table, "does not apply with [reduction] (nothing is solved)"));
        }
        if self.given("superelements") {
            out.push(diag(t, table, "does not apply with [superelements.<name>]"));
        }
        let loads = sorted_names(&main["loads"]);
        let increasing = |out: &mut Vec<Diagnostic>, path: &str, v: &[f64], positive: bool| {
            if v.is_empty() {
                out.push(diag(t, path, "at least one value"));
            }
            for (j, &w) in v.iter().enumerate() {
                if !w.is_finite() || (positive && w <= 0.0) {
                    out.push(diag(
                        t,
                        path,
                        format!("index {j} is {w}: a value is finite and positive"),
                    ));
                } else if j > 0 && w <= v[j - 1] {
                    out.push(diag(
                        t,
                        path,
                        format!("not increasing: index {j} is {w} after {}", v[j - 1]),
                    ));
                }
            }
        };
        if self.given("cyclic_modal") {
            if !self.given("cyclic") {
                out.push(Diagnostic {
                    path: "cyclic".to_string(),
                    line: line_of(t, "cyclic_modal"),
                    message: "[cyclic_modal] requires the cyclic constraint: [cyclic]".to_string(),
                });
            }
            required(&mut out, "cyclic_modal.harmonics", "the harmonic indices");
            if self.given("cyclic_modal.harmonics") {
                let h = floats(&x["cyclic_modal"], "harmonics");
                increasing(&mut out, "cyclic_modal.harmonics", &h, false);
                if sectors >= 2 {
                    let half = sectors / 2;
                    for k in h.iter().map(|&k| k as i64) {
                        if k > half {
                            out.push(diag(
                                t,
                                "cyclic_modal.harmonics",
                                format!("harmonic index {k} is above N/2 = {half} for N = {sectors} sectors"),
                            ));
                        }
                    }
                }
            }
            if self.given("output.vtu") {
                out.push(diag(
                    t,
                    "output.vtu",
                    "does not apply to [cyclic_modal] (the run writes the report)",
                ));
            }
        }
        if self.given("harmonic") {
            let h = &x["harmonic"];
            required(&mut out, "harmonic.frequencies", "the angular frequencies");
            if self.given("harmonic.frequencies") {
                increasing(&mut out, "harmonic.frequencies", &floats(h, "frequencies"), true);
            }
            let modes = h["modes"].as_i64().unwrap_or(1);
            if str_at(h, "load") == "mode" {
                for name in &loads {
                    out.push(diag(
                        t,
                        &format!("loads.{name}"),
                        "does not apply: the load of [harmonic] is M phi_mode (load = \"mode\")",
                    ));
                }
                if h["mode"].as_i64().unwrap_or(1) > modes {
                    out.push(diag(
                        t,
                        "harmonic.mode",
                        format!("above the {modes} modes of the basis"),
                    ));
                }
            } else {
                if loads.is_empty() {
                    out.push(Diagnostic {
                        path: "loads".to_string(),
                        line: line_of(t, "harmonic"),
                        message: "[harmonic] with load = \"model\" requires at least one [loads.<name>]".to_string(),
                    });
                }
                if self.given("harmonic.mode") {
                    out.push(diag(t, "harmonic.mode", "does not apply to load = \"model\""));
                }
            }
            if h["relative_to_mode"].as_i64().unwrap_or(0) > modes {
                out.push(diag(
                    t,
                    "harmonic.relative_to_mode",
                    format!("above the {modes} modes of the basis"),
                ));
            }
        }
        if self.given("transient") {
            let tr = &x["transient"];
            required(&mut out, "transient.time_step", "the time step");
            required(&mut out, "transient.steps", "the number of steps");
            let dt = f64_at(tr, "time_step");
            if self.given("transient.time_step") && !(dt.is_finite() && dt > 0.0) {
                out.push(diag(
                    t,
                    "transient.time_step",
                    format!("{dt}: the time step is positive and finite"),
                ));
            }
            if self.given("transient.steps") && tr["steps"].as_i64().unwrap_or(0) < 1 {
                out.push(diag(t, "transient.steps", "at least 1 step"));
            }
            let alpha = str_at(tr, "method") == "generalised_alpha";
            for (k, applies) in [("beta", !alpha), ("gamma", !alpha), ("rho_inf", alpha)] {
                if !applies && self.given(&format!("transient.{k}")) {
                    out.push(diag(
                        t,
                        &format!("transient.{k}"),
                        format!("does not apply to method = \"{}\"", str_at(tr, "method")),
                    ));
                }
            }
            let from_mode = str_at(tr, "initial") == "mode";
            if !from_mode {
                for k in ["mode", "amplitude"] {
                    if self.given(&format!("transient.{k}")) {
                        out.push(diag(
                            t,
                            &format!("transient.{k}"),
                            "does not apply to initial = \"rest\"",
                        ));
                    }
                }
            }
            let mode = if from_mode { tr["mode"].as_i64().unwrap_or(1) } else { 0 };
            let rel = tr["relative_to_mode"].as_i64().unwrap_or(0);
            let modes = tr["modes"].as_i64().unwrap_or(0);
            if modes > 0 {
                for (k, m) in [("mode", mode), ("relative_to_mode", rel)] {
                    if m > modes {
                        out.push(diag(
                            t,
                            &format!("transient.{k}"),
                            format!("above transient.modes = {modes}"),
                        ));
                    }
                }
            }
        }
        out
    }

    /// The analysis of a table of ADR 0866, `None` without one.
    fn dynamic_analysis(&self) -> Option<DynamicAnalysis> {
        let x = self.ext();
        let count = |v: &Value, k: &str, d: i64| v[k].as_i64().unwrap_or(d).max(0) as usize;
        let modal_of = |v: &Value, n: usize| {
            ModalOptions::new(n.max(1))
                .tolerance(f64_at(v, "tolerance"))
                .residual_test(residual_test_of(v))
        };
        if self.given("cyclic_modal") {
            let c = &x["cyclic_modal"];
            return Some(DynamicAnalysis::CyclicModal {
                harmonics: floats(c, "harmonics").iter().map(|&k| k as usize).collect(),
                options: modal_of(c, count(c, "modes", 2)),
            });
        }
        if self.given("harmonic") {
            let h = &x["harmonic"];
            return Some(DynamicAnalysis::Harmonic {
                modal: modal_of(h, count(h, "modes", 10)),
                damping_ratio: f64_at(h, "damping_ratio"),
                static_correction: h["static_correction"].as_bool().unwrap_or(true),
                mode_load: (str_at(h, "load") == "mode").then(|| count(h, "mode", 1)),
                frequencies: floats(h, "frequencies"),
                relative_to_mode: count(h, "relative_to_mode", 0),
            });
        }
        if !self.given("transient") {
            return None;
        }
        let tr = &x["transient"];
        let initial = (str_at(tr, "initial") == "mode").then(|| (count(tr, "mode", 1), f64_at(tr, "amplitude")));
        let rel = count(tr, "relative_to_mode", 0);
        let need = initial.map_or(0, |(m, _)| m).max(rel);
        let modes = match count(tr, "modes", 0) {
            0 => need,
            n => n,
        };
        let method = if str_at(tr, "method") == "generalised_alpha" {
            Method::GeneralisedAlpha {
                rho_inf: f64_at(tr, "rho_inf"),
            }
        } else {
            Method::Newmark {
                beta: f64_at(tr, "beta"),
                gamma: f64_at(tr, "gamma"),
            }
        };
        Some(DynamicAnalysis::Transient {
            modal: (need > 0).then(|| modal_of(tr, modes)),
            time_step: f64_at(tr, "time_step"),
            relative_to_mode: rel,
            steps: tr["steps"].as_i64().unwrap_or(1).max(1) as u64,
            method,
            initial,
        })
    }
}

/// Runs a built case with a table of ADR 0866 (no file written).
pub fn run_dynamic(setup: SolidSetup) -> Result<DynamicRun, Vec<Diagnostic>> {
    telling_floor(|| solve_dynamic(setup), |r| &mut r.report)
}

fn solve_dynamic(setup: SolidSetup) -> Result<DynamicRun, Vec<Diagnostic>> {
    let Some(analysis) = setup.dynamic.clone() else {
        return Err(vec![diag(
            &setup.text,
            "",
            "no table of ADR 0866 ([cyclic_modal], [harmonic], [transient]) in this case",
        )]);
    };
    let t = setup.text.as_str();
    let table = analysis.table();
    let err = |e: FemError| vec![diag(t, table, e.to_string())];
    let model = &setup.model;
    let outcome = match &analysis {
        DynamicAnalysis::CyclicModal { harmonics, options } => {
            let mut all = Vec::with_capacity(harmonics.len());
            for &k in harmonics {
                all.push(modal_analysis_harmonic(model, &[], k, options).map_err(|e| match e {
                    FemError::InvalidValue { key: "harmonic", .. } => {
                        vec![diag(t, "cyclic_modal.harmonics", e.to_string())]
                    }
                    _ => err(e),
                })?);
            }
            DynamicOutcome::CyclicModal(all)
        }
        DynamicAnalysis::Harmonic {
            modal,
            damping_ratio,
            static_correction,
            mode_load,
            frequencies,
            relative_to_mode,
        } => {
            let basis = ModalBasis::from_result(&modal_analysis(model, modal).map_err(err)?).map_err(err)?;
            let eigenvalues = basis.eigenvalues().to_vec();
            let scale = match *relative_to_mode {
                0 => 1.0,
                m => eigenvalues
                    .get(m - 1)
                    .map(|l| l.sqrt())
                    .ok_or_else(|| vec![diag(t, "harmonic.relative_to_mode", "above the modes found")])?,
            };
            let omegas: Vec<f64> = frequencies.iter().map(|w| w * scale).collect();
            let load = match mode_load {
                None => HarmonicLoad::from_model(model).map_err(err)?,
                Some(m) => {
                    let phi = basis
                        .modes()
                        .get(m - 1)
                        .ok_or_else(|| vec![diag(t, "harmonic.mode", "above the modes found")])?;
                    HarmonicLoad::real(matvec(&consistent(model).map_err(err)?, phi)).map_err(err)?
                }
            };
            let options =
                HarmonicOptions::new(ModalDamping::Ratio(*damping_ratio)).static_correction(*static_correction);
            let solver = HarmonicSolver::new(model, basis, &options).map_err(err)?;
            let responses = solver.sweep(&load, &omegas).map_err(err)?;
            DynamicOutcome::Harmonic(HarmonicSweep {
                eigenvalues,
                omegas,
                load: load.re().to_vec(),
                responses,
            })
        }
        DynamicAnalysis::Transient {
            modal,
            time_step,
            relative_to_mode,
            steps,
            method,
            initial,
        } => DynamicOutcome::Transient(
            run_transient(
                model,
                setup.speed_history.as_ref(),
                modal.as_ref(),
                *time_step,
                *relative_to_mode,
                *steps,
                *method,
                *initial,
            )
            .map_err(|e| match e {
                Ok(fe) => err(fe),
                Err(d) => vec![d(t)],
            })?,
        ),
    };
    let report = dynamic_report(&setup, &analysis, &outcome);
    Ok(DynamicRun {
        setup,
        outcome,
        report,
        written: Vec::new(),
    })
}

/// A problem of a transient run: a refusal of the library, or a diagnostic built from the text.
type TransientProblem = Result<FemError, fn(&str) -> Diagnostic>;

/// What a transient run starts from (ADR 0866 D2).
pub(crate) struct TransientStart {
    /// The time step, s.
    pub(crate) time_step: f64,
    omega: Option<f64>,
    /// `M phi` of the mode the run starts from.
    mphi: Option<Vec<f64>>,
    /// The displacement at time 0.
    pub(crate) displacement: Vec<f64>,
    /// The loads, held over the run.
    pub(crate) loads: Vec<LoadHistory>,
    /// The integrator's options.
    pub(crate) options: TransientOptions,
}

/// The start of `[transient]` for a run coupled with a flow (ADR 0307 D4) and its number of steps. The setup must have it.
pub(crate) fn coupled_start(setup: &SolidSetup) -> Result<(TransientStart, u64), Vec<Diagnostic>> {
    let t = setup.text.as_str();
    let Some(DynamicAnalysis::Transient {
        modal,
        time_step,
        relative_to_mode,
        steps,
        method,
        initial,
    }) = &setup.dynamic
    else {
        return Err(vec![diag(t, "transient", "a coupled run needs the table [transient]")]);
    };
    transient_start(
        &setup.model,
        modal.as_ref(),
        *time_step,
        *relative_to_mode,
        *steps,
        *method,
        *initial,
    )
    .map(|s| (s, *steps))
    .map_err(|e| {
        vec![match e {
            Ok(fe) => diag(t, "transient", fe.to_string()),
            Err(d) => d(t),
        }]
    })
}

/// The time step, the initial displacement and the loads of a transient run.
fn transient_start(
    model: &SolidModel,
    modal: Option<&ModalOptions>,
    time_step: f64,
    relative_to_mode: usize,
    steps: u64,
    method: Method,
    initial: Option<(usize, f64)>,
) -> Result<TransientStart, TransientProblem> {
    let n = model.dof_map().n_equations();
    // ADR 1334 D2: with a rigid set the mode over all unknowns, the motions of the reference points after the mesh's.
    let rigid = model
        .constraints()
        .iter()
        .any(|c| matches!(c, Constraint::RigidSet { .. }));
    let mut whole = Vec::new();
    let result = match modal {
        Some(o) if rigid => {
            let m = modal_analysis_mpc(model, &[], o).map_err(Ok)?;
            whole = m.expanded;
            Some(m.result)
        }
        Some(o) => Some(modal_analysis(model, o).map_err(Ok)?),
        None => None,
    };
    let eigen = |m: usize| result.as_ref().and_then(|r| r.eigenvalues.get(m - 1)).map(|l| l.sqrt());
    let mut omega = None;
    let dt = match relative_to_mode {
        0 => time_step,
        m => {
            let w = eigen(m).ok_or(Err(
                (|t: &str| diag(t, "transient.relative_to_mode", "above the modes found")) as fn(&str) -> Diagnostic,
            ))?;
            omega = Some(w);
            time_step / w
        }
    };
    let mut u0 = vec![0.0; n];
    let mut mphi = None;
    if let Some((m, amplitude)) = initial {
        let missing = (|t: &str| diag(t, "transient.mode", "above the modes found")) as fn(&str) -> Diagnostic;
        let w = eigen(m).ok_or(Err(missing))?;
        omega.get_or_insert(w);
        let phi = result.as_ref().and_then(|r| r.modes.get(m - 1)).ok_or(Err(missing))?;
        let start = whole.get(m - 1).unwrap_or(phi);
        u0 = start.iter().map(|x| amplitude * x).collect();
        mphi = Some(matvec(&consistent(model).map_err(Ok)?, phi));
    }
    let loads = if model.loads().is_empty() {
        Vec::new()
    } else {
        let t_end = (steps as f64 + 1.0) * dt;
        vec![LoadHistory::model_loads(model, LoadTable::constant(1.0, 0.0, t_end).map_err(Ok)?).map_err(Ok)?]
    };
    Ok(TransientStart {
        time_step: dt,
        omega,
        mphi,
        displacement: u0,
        loads,
        options: TransientOptions::new(dt).method(method),
    })
}

/// The transient run of ADR 0866 D2; with a speed history, ADR 1121.
#[allow(clippy::too_many_arguments)]
fn run_transient(
    model: &SolidModel,
    history: Option<&SpeedHistory>,
    modal: Option<&ModalOptions>,
    time_step: f64,
    relative_to_mode: usize,
    steps: u64,
    method: Method,
    initial: Option<(usize, f64)>,
) -> Result<TransientHistory, TransientProblem> {
    let n = model.dof_map().n_equations();
    let TransientStart {
        time_step: dt,
        omega,
        mphi,
        displacement: mut u0,
        loads,
        options,
    } = transient_start(model, modal, time_step, relative_to_mode, steps, method, initial)?;
    let mut it = match history {
        None => Integrator::new(model, &loads, &options).map_err(Ok)?,
        Some(h) => speed_history::integrator(model, loads, h, dt, steps, &options)?,
    };
    // ADR 1334 D1: one value per unknown of the integrator (no change without a rigid set).
    u0.resize(it.n_unknowns(), 0.0);
    it.start(0.0, &u0, &vec![0.0; u0.len()]).map_err(Ok)?;
    let mut h = TransientHistory {
        time_step: dt,
        omega,
        time: Vec::new(),
        kinetic: Vec::new(),
        strain: Vec::new(),
        q: Vec::new(),
        p: Vec::new(),
        displacement: Vec::new(),
        velocity: Vec::new(),
    };
    for s in 0..=steps {
        if s > 0 {
            it.step().map_err(Ok)?;
        }
        h.time.push(it.time().map_err(Ok)?);
        h.kinetic.push(it.kinetic_energy().map_err(Ok)?);
        h.strain.push(it.strain_energy().map_err(Ok)?);
        if let Some(mp) = &mphi {
            h.q.push(dot(mp, &it.displacement().map_err(Ok)?));
            h.p.push(dot(mp, &it.velocity().map_err(Ok)?));
        }
    }
    h.displacement = it.displacement().map_err(Ok)?;
    h.velocity = it.velocity().map_err(Ok)?;
    h.displacement.truncate(n);
    h.velocity.truncate(n);
    Ok(h)
}

/// The JSON report of a run of ADR 0866 (D2).
fn dynamic_report(setup: &SolidSetup, analysis: &DynamicAnalysis, outcome: &DynamicOutcome) -> Value {
    let mesh = setup.model.mesh();
    let dofs = setup.model.dof_map();
    let mut r = Map::new();
    r.insert("format".into(), json!(REPORT_FORMAT));
    r.insert("title".into(), json!(setup.title));
    r.insert(
        "mesh".into(),
        json!({"nodes": mesh.nodes().len(), "elements": mesh.n_elements()}),
    );
    surface_force::add_to_report(&mut r, setup);
    by_material::add_to_report(&mut r, setup);
    load_only::add_to_report(&mut r, setup);
    mesh_order::add_to_report(&mut r, setup);
    r.insert("analysis".into(), json!(analysis.table()));
    r.insert("unknowns".into(), json!(dofs.n_equations()));
    match outcome {
        DynamicOutcome::CyclicModal(all) => {
            r.insert("sectors".into(), json!(all.first().map_or(0, |h| h.sectors)));
            let list: Vec<Value> = all
                .iter()
                .map(|h| {
                    json!({"harmonic": h.harmonic, "multiplicity": h.multiplicity, "eigenvalues": h.eigenvalues,
                           "values": h.values, "frequencies": h.frequencies, "pair_splits": h.pair_splits,
                           "residuals": h.residuals, "iterations": h.iterations, "shift": h.shift})
                })
                .collect();
            r.insert("harmonics".into(), json!(list));
        }
        DynamicOutcome::Harmonic(s) => {
            r.insert("omegas".into(), json!(s.omegas));
            r.insert("eigenvalues".into(), json!(s.eigenvalues));
            let hz: Vec<f64> = s
                .eigenvalues
                .iter()
                .map(|l| l.max(0.0).sqrt() / (2.0 * std::f64::consts::PI))
                .collect();
            r.insert("frequencies".into(), json!(hz));
            let peaks: Vec<Value> = s
                .responses
                .iter()
                .map(|x| {
                    let mut best = (0usize, 0.0f64);
                    for j in 0..x.re.len() {
                        let a = x.amplitude(j);
                        if a > best.1 {
                            best = (j, a);
                        }
                    }
                    let (node, component) = dofs.node_component(best.0).unwrap_or((0, 0));
                    json!({"omega": x.omega, "amplitude": best.1, "node": node, "component": component,
                           "phase": x.phase(best.0)})
                })
                .collect();
            r.insert("peaks".into(), json!(peaks));
        }
        DynamicOutcome::Transient(h) => {
            r.insert("time_step".into(), json!(h.time_step));
            r.insert("omega".into(), json!(h.omega));
            r.insert("time".into(), json!(h.time));
            r.insert("kinetic".into(), json!(h.kinetic));
            r.insert("strain".into(), json!(h.strain));
            if let Some(s) = &setup.speed_history_source {
                r.insert("speed_history".into(), s.clone());
            }
            if !h.q.is_empty() {
                r.insert("modal_coordinate".into(), json!({"q": h.q, "p": h.p}));
            }
        }
    }
    Value::Object(r)
}

/// The values of a vector over the mesh equations as a point array of 3 per node (0 where a node has no equation).
fn node_array(model: &SolidModel, v: &[f64]) -> Vec<f64> {
    let dofs = model.dof_map();
    (0..model.mesh().nodes().len())
        .flat_map(|node| (0..3).map(move |c| (node, c)))
        .map(|(node, c)| dofs.equation(node, c).map_or(0.0, |e| v[e]))
        .collect()
}

/// The `.vtu` text of a run of ADR 0866: `re_<j>` and `im_<j>` per frequency (harmonic), `displacement` and `velocity` of
/// the last step (transient); `None` for cyclic modes.
pub fn dynamic_vtu_string(run: &DynamicRun) -> Option<rcfd_core::Result<String>> {
    let model = &run.setup.model;
    let (names, values): (Vec<String>, Vec<Vec<f64>>) = match &run.outcome {
        DynamicOutcome::CyclicModal(_) => return None,
        DynamicOutcome::Harmonic(s) => s
            .responses
            .iter()
            .enumerate()
            .flat_map(|(j, x)| {
                [
                    (format!("re_{}", j + 1), node_array(model, &x.re)),
                    (format!("im_{}", j + 1), node_array(model, &x.im)),
                ]
            })
            .unzip(),
        DynamicOutcome::Transient(h) => (
            vec!["displacement".to_string(), "velocity".to_string()],
            vec![node_array(model, &h.displacement), node_array(model, &h.velocity)],
        ),
    };
    Some(point_arrays_vtu(model, &names, &values))
}

/// Writes the files of a run of ADR 0866 into the folder of `out`: the `.vtu` (harmonic, transient), then the report.
fn write_dynamic(mut run: DynamicRun, out: &mut Output) -> Result<DynamicRun, Vec<Diagnostic>> {
    let t = run.setup.text.clone();
    let mut outputs = Map::new();
    if !run.setup.vtu.is_empty() {
        if let Some(text) = dynamic_vtu_string(&run) {
            let text = text
                .and_then(|text| with_labels(&run.setup, text))
                .map_err(|e| vec![diag(&t, "output.vtu", e.to_string())])?;
            let p = out.path(&run.setup.vtu);
            out.write(&p, &text, &t, "output.vtu")?;
            outputs.insert("vtu".into(), json!(p.to_string_lossy()));
            run.written.push(p);
        }
    }
    let name = run.setup.report.clone();
    write_report_any(&mut run.report, outputs, &name, out, &t, &mut run.written)?;
    Ok(run)
}

// ------------------------------------------------------------------------------------------------------------------------
// F-435 part 1 (ADR 0869): orthotropic materials, the direct harmonic solve with a loss factor and the radiated sound.

/// The top-level tables of ADR 0869, taken out with those of ADR 0863 and checked by [`intermediate_schema`].
const ADVANCED_TABLES: [&str; 3] = ["direct_harmonic", "orthotropic_materials", "radiated_sound"];

/// The fields of ADR 0869 added to [`intermediate_schema`].
fn advanced_fields(s: Schema) -> Schema {
    let moduli = |doc: &str| Schema::list(Schema::float(0.0).dim(Dimension::PRESSURE)).doc(doc);
    let numbers = |doc: &str| Schema::list(Schema::float(0.0)).doc(doc);
    let ortho = Schema::object()
        .doc("An orthotropic linear elastic material in material axes (ADR 0452, ADR 0869 D1)")
        .field(
            "element_set",
            Schema::string("all").doc("The element set of the material"),
        )
        .field("youngs_moduli", moduli("E1, E2, E3, pressures (required)"))
        .field("poisson_ratios", numbers("nu12, nu13, nu23 (required)"))
        .field("shear_moduli", moduli("G12, G13, G23, pressures (required)"))
        .field("density", Schema::float(0.0).dim(Dimension::DENSITY).doc("Density"))
        .field(
            "expansion",
            numbers("The expansion coefficients along the material axes, 1/K (3 numbers); empty = 0"),
        )
        .field(
            "axes",
            Schema::enumeration("global", &["global", "fixed"])
                .doc("global: the global axes; fixed: the rows axis_1, axis_2, axis_3"),
        )
        .field("axis_1", numbers("fixed: the first material axis in global components"))
        .field("axis_2", numbers("fixed: the second material axis"))
        .field("axis_3", numbers("fixed: the third material axis"));
    let direct = Schema::object()
        .doc("The direct harmonic solve with a loss factor (ADR 0448, ADR 0869 D2)")
        .field(
            "frequencies",
            Schema::list(Schema::float(0.0)).doc("The angular frequencies, rad/s, positive and increasing (required)"),
        )
        .field(
            "loss_factor",
            Schema::float(0.0).doc("The structural loss factor of every material, at least 0"),
        )
        .field(
            "rayleigh_alpha",
            Schema::float(0.0).doc("Rayleigh damping alpha M, 1/s, at least 0"),
        )
        .field(
            "rayleigh_beta",
            Schema::float(0.0).doc("Rayleigh damping beta K, s, at least 0"),
        )
        .field(
            "threads",
            Schema::int(0)
                .range(0.0, 1.0e4)
                .doc("Threads of the assembly (0 = the default); the result does not depend on it"),
        )
        .optional();
    let sound = Schema::object()
        .doc("The equivalent radiated power of a surface of the direct harmonic response (ADR 0468, ADR 0869 D3)")
        .field("set", Schema::string("").doc("The surface set (required)"))
        .field(
            "density",
            Schema::float(0.0).doc("The density of the fluid, kg/m^3, a plain number (required)"),
        )
        .field(
            "sound_speed",
            Schema::float(0.0).doc("The speed of sound, m/s, a plain number (required)"),
        )
        .optional();
    s.field("direct_harmonic", direct)
        .field(
            "orthotropic_materials",
            Schema::named(ortho).doc("Orthotropic materials (ADR 0869)"),
        )
        .field("radiated_sound", sound)
}

/// The direct harmonic analysis of ADR 0869 D2 and D3.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum AdvancedAnalysis {
    /// `[direct_harmonic]`, with `[radiated_sound]` if given.
    DirectHarmonic {
        /// The angular frequencies, rad/s.
        frequencies: Vec<f64>,
        /// The loss factor of every material.
        loss_factor: f64,
        /// `(alpha, beta)` of Rayleigh damping.
        rayleigh: (f64, f64),
        /// The threads of the assembly (`None`: the default).
        threads: Option<usize>,
        /// `(surface set, fluid density, speed of sound)` of `[radiated_sound]`.
        sound: Option<(String, f64, f64)>,
    },
}

impl AdvancedAnalysis {
    /// The name of the table.
    pub fn table(&self) -> &'static str {
        match self {
            AdvancedAnalysis::DirectHarmonic { .. } => "direct_harmonic",
        }
    }
}

/// The sweep of a `[direct_harmonic]` run.
#[derive(Debug, Clone)]
pub struct DirectSweep {
    /// The angular frequencies, rad/s.
    pub omegas: Vec<f64>,
    /// The response at each frequency.
    pub responses: Vec<HarmonicResponse>,
    /// The equivalent radiated power at each frequency, with `[radiated_sound]` (empty without).
    pub sound: Vec<ErpReport>,
}

/// The outcome of an analysis of ADR 0869.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum AdvancedOutcome {
    /// The direct harmonic sweep.
    DirectHarmonic(DirectSweep),
}

/// A run of ADR 0869: the setup, its outcome, the report and the files written.
#[derive(Debug, Clone)]
pub struct AdvancedRun {
    /// The setup.
    pub setup: SolidSetup,
    /// The outcome.
    pub outcome: AdvancedOutcome,
    /// The JSON report.
    pub report: Value,
    /// The files written.
    pub written: Vec<PathBuf>,
}

/// The constant lists of an orthotropic material table.
const ORTHO_LISTS: [(&str, &str); 3] = [
    ("youngs_moduli", "the moduli E1, E2, E3"),
    ("poisson_ratios", "the ratios nu12, nu13, nu23"),
    ("shear_moduli", "the moduli G12, G13, G23"),
];

/// The key of an orthotropic table that holds the constant the library names.
fn ortho_key(library_key: &str) -> &'static str {
    if library_key.starts_with("e_") {
        "youngs_moduli"
    } else if library_key.starts_with("g_") {
        "shear_moduli"
    } else if library_key.starts_with("nu_") {
        "poisson_ratios"
    } else if library_key == "expansion" {
        "expansion"
    } else if library_key == "density" {
        "density"
    } else {
        "axes"
    }
}

/// The material of an `[orthotropic_materials.<name>]` table; `None` where a list or an axis is not 3 numbers.
fn orthotropic_material(v: &Value) -> Option<rcfd_fem::Result<Material>> {
    let lists: Vec<Vec<f64>> = ORTHO_LISTS.iter().map(|(k, _)| floats(v, k)).collect();
    if lists.iter().any(|l| l.len() != 3) {
        return None;
    }
    let expansion = match floats(v, "expansion") {
        e if e.len() == 3 => three(&e),
        _ => [0.0; 3],
    };
    let axes = if str_at(v, "axes") == "fixed" {
        let rows: Vec<Vec<f64>> = ["axis_1", "axis_2", "axis_3"].iter().map(|k| floats(v, k)).collect();
        if rows.iter().any(|r| r.len() != 3) {
            return None;
        }
        MaterialAxes::fixed([three(&rows[0]), three(&rows[1]), three(&rows[2])])
    } else {
        MaterialAxes::fixed([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]])
    };
    Some(axes.and_then(|axes| {
        Material::orthotropic(
            three(&lists[0]),
            three(&lists[1]),
            three(&lists[2]),
            f64_at(v, "density"),
            expansion,
            axes,
        )
    }))
}

fn three(v: &[f64]) -> [f64; 3] {
    [v[0], v[1], v[2]]
}

impl SolidCase {
    /// ADR 0869 D1: the orthotropic materials, added after the `[materials.<name>]` of the case, in name order.
    fn orthotropic_materials(&self, model: &mut SolidModel) -> Vec<Diagnostic> {
        let t = &self.text;
        let x = self.ext();
        let mut out = Vec::new();
        for name in sorted_names(&x["orthotropic_materials"]) {
            let v = &x["orthotropic_materials"][&name];
            let path = format!("orthotropic_materials.{name}");
            let set = str_at(v, "element_set");
            if model.mesh().element_set(set).is_none() {
                let known: Vec<&str> = model.mesh().element_set_names().collect();
                out.push(diag(
                    t,
                    &format!("{path}.element_set"),
                    format!(
                        "element set '{set}' does not exist (element sets: {})",
                        known.join(", ")
                    ),
                ));
                continue;
            }
            // a list or an axis that is not 3 numbers is refused at its key by `advanced_errors`
            let Some(mat) = orthotropic_material(v) else { continue };
            let library = self.only_in_sections("orthotropic_materials", &name);
            // ADR 1288 D3: a material of shell sections alone is put on no set
            match mat.and_then(|m| if library { Ok(()) } else { model.add_material(set, m) }) {
                Ok(()) => {}
                Err(e @ FemError::InvalidMaterial { key, .. }) => {
                    out.push(diag(t, &format!("{path}.{}", ortho_key(key)), e.to_string()))
                }
                Err(e @ FemError::InvalidValue { key: "axes", .. }) => {
                    out.push(diag(t, &format!("{path}.axes"), e.to_string()))
                }
                Err(e) => out.push(diag(t, &path, e.to_string())),
            }
        }
        out
    }

    /// The refusals of ADR 0869 that need no mesh (called for a case with a table checked by [`intermediate_schema`]).
    fn advanced_errors(&self) -> Vec<Diagnostic> {
        let t = &self.text;
        let x = self.ext();
        let main = self.data();
        let mut out = Vec::new();
        let required = |out: &mut Vec<Diagnostic>, path: &str, what: &str| {
            if !self.given(path) {
                out.push(diag(t, path, format!("required: {what}")));
            }
        };
        let three_values = |out: &mut Vec<Diagnostic>, key: &str, n: usize| {
            if self.given(key) && n != 3 {
                out.push(diag(t, key, format!("expected 3 values, got {n}")));
            }
        };
        for name in sorted_names(&x["orthotropic_materials"]) {
            let p = format!("orthotropic_materials.{name}");
            let v = &x["orthotropic_materials"][&name];
            for (k, what) in ORTHO_LISTS {
                let key = format!("{p}.{k}");
                required(&mut out, &key, what);
                three_values(&mut out, &key, floats(v, k).len());
            }
            three_values(&mut out, &format!("{p}.expansion"), floats(v, "expansion").len());
            let fixed = str_at(v, "axes") == "fixed";
            for k in ["axis_1", "axis_2", "axis_3"] {
                let key = format!("{p}.{k}");
                if fixed {
                    required(&mut out, &key, "a row of the material axes (3 numbers)");
                    three_values(&mut out, &key, floats(v, k).len());
                } else if self.given(&key) {
                    out.push(diag(t, &key, "applies to axes = \"fixed\""));
                }
            }
        }
        if self.given("radiated_sound") {
            let r = &x["radiated_sound"];
            if !self.given("direct_harmonic") {
                out.push(diag(
                    t,
                    "radiated_sound",
                    "requires [direct_harmonic] (the radiated sound is a result of its response)",
                ));
            }
            required(&mut out, "radiated_sound.set", "the surface set");
            for (k, what) in [
                ("density", "the density of the fluid"),
                ("sound_speed", "the speed of sound"),
            ] {
                let key = format!("radiated_sound.{k}");
                required(&mut out, &key, what);
                let w = f64_at(r, k);
                if self.given(&key) && !(w.is_finite() && w > 0.0) {
                    out.push(diag(t, &key, format!("{w} must be positive and finite")));
                }
            }
        }
        if !self.given("direct_harmonic") {
            return out;
        }
        let table = "direct_harmonic";
        for other in INTERMEDIATE_TABLES
            .iter()
            .chain(DYNAMIC_TABLES.iter())
            .chain(["nonlinear"].iter())
        {
            if self.given(other) {
                out.push(diag(t, table, format!("one analysis per case: [{other}] is given")));
            }
        }
        if self.given("analysis") {
            out.push(diag(
                t,
                "analysis",
                format!("does not apply: the analysis is [{table}]"),
            ));
        }
        if self.given("reduction") {
            out.push(diag(t, table, "does not apply with [reduction] (nothing is solved)"));
        }
        if self.given("superelements") {
            out.push(diag(t, table, "does not apply with [superelements.<name>]"));
        }
        if sorted_names(&main["loads"]).is_empty() {
            out.push(Diagnostic {
                path: "loads".to_string(),
                line: line_of(t, table),
                message: "[direct_harmonic] requires at least one [loads.<name>]".to_string(),
            });
        }
        let h = &x["direct_harmonic"];
        let key = "direct_harmonic.frequencies";
        required(&mut out, key, "the angular frequencies");
        let w = floats(h, "frequencies");
        if self.given(key) && w.is_empty() {
            out.push(diag(t, key, "at least one value"));
        }
        for (j, &v) in w.iter().enumerate() {
            if !(v.is_finite() && v > 0.0) {
                out.push(diag(
                    t,
                    key,
                    format!("index {j} is {v}: a value is finite and positive"),
                ));
            } else if j > 0 && v <= w[j - 1] {
                out.push(diag(
                    t,
                    key,
                    format!("not increasing: index {j} is {v} after {}", w[j - 1]),
                ));
            }
        }
        for k in ["loss_factor", "rayleigh_alpha", "rayleigh_beta"] {
            let v = f64_at(h, k);
            if !(v.is_finite() && v >= 0.0) {
                out.push(diag(t, &format!("{table}.{k}"), format!("{v}: at least 0 and finite")));
            }
        }
        out
    }

    /// The analysis of ADR 0869, `None` without `[direct_harmonic]`.
    fn advanced_analysis(&self) -> Option<AdvancedAnalysis> {
        if !self.given("direct_harmonic") {
            return None;
        }
        let x = self.ext();
        let h = &x["direct_harmonic"];
        let r = &x["radiated_sound"];
        let threads = h["threads"].as_i64().unwrap_or(0).max(0) as usize;
        Some(AdvancedAnalysis::DirectHarmonic {
            frequencies: floats(h, "frequencies"),
            loss_factor: f64_at(h, "loss_factor"),
            rayleigh: (f64_at(h, "rayleigh_alpha"), f64_at(h, "rayleigh_beta")),
            threads: (threads > 0).then_some(threads),
            sound: self.given("radiated_sound").then(|| {
                (
                    str_at(r, "set").to_string(),
                    f64_at(r, "density"),
                    f64_at(r, "sound_speed"),
                )
            }),
        })
    }

    /// ADR 0869 D3: a surface set of `[radiated_sound]` that the mesh does not have.
    fn advanced_sets(&self, model: &SolidModel) -> Vec<Diagnostic> {
        let x = self.ext();
        let set = str_at(&x["radiated_sound"], "set");
        if !self.given("radiated_sound.set") || model.mesh().surface_set(set).is_some() {
            return Vec::new();
        }
        let known: Vec<&str> = model.mesh().surface_set_names().collect();
        vec![diag(
            &self.text,
            "radiated_sound.set",
            format!(
                "surface set '{set}' does not exist (surface sets: {})",
                known.join(", ")
            ),
        )]
    }
}

/// Runs a built case with `[direct_harmonic]` (no file written).
pub fn run_advanced(setup: SolidSetup) -> Result<AdvancedRun, Vec<Diagnostic>> {
    let Some(analysis) = setup.advanced.clone() else {
        return Err(vec![diag(
            &setup.text,
            "",
            "no table of ADR 0869 ([direct_harmonic]) in this case",
        )]);
    };
    let t = setup.text.as_str();
    let model = &setup.model;
    let outcome = match &analysis {
        AdvancedAnalysis::DirectHarmonic {
            frequencies,
            loss_factor,
            rayleigh,
            threads,
            sound,
        } => {
            let err = |e: FemError| vec![diag(t, "direct_harmonic", e.to_string())];
            let mut options = DirectHarmonicOptions::new();
            if *loss_factor > 0.0 {
                for (set, _) in model.materials() {
                    options = options.loss_factor(set, LossFactor::Constant(*loss_factor));
                }
            }
            if rayleigh.0 != 0.0 || rayleigh.1 != 0.0 {
                options = options.rayleigh(rayleigh.0, rayleigh.1);
            }
            if let Some(n) = threads {
                options = options.threads(*n);
            }
            let solver = DirectHarmonic::new(model, &options).map_err(err)?;
            let load = HarmonicLoad::from_model(model).map_err(err)?;
            let responses = solver.sweep(&load, frequencies).map_err(err)?;
            let mut erp = Vec::new();
            if let Some((set, rho, c)) = sound {
                let serr = |e: String| vec![diag(t, "radiated_sound", e)];
                for x in &responses {
                    let s = VibratingSurface::from_response(model, set, x).map_err(|e| serr(e.to_string()))?;
                    erp.push(equivalent_radiated_power(&s, *rho, *c).map_err(|e| serr(e.to_string()))?);
                }
            }
            AdvancedOutcome::DirectHarmonic(DirectSweep {
                omegas: frequencies.clone(),
                responses,
                sound: erp,
            })
        }
    };
    let report = advanced_report(&setup, &analysis, &outcome);
    Ok(AdvancedRun {
        setup,
        outcome,
        report,
        written: Vec::new(),
    })
}

fn advanced_report(setup: &SolidSetup, analysis: &AdvancedAnalysis, outcome: &AdvancedOutcome) -> Value {
    let mesh = setup.model.mesh();
    let dofs = setup.model.dof_map();
    let mut r = Map::new();
    r.insert("format".into(), json!(REPORT_FORMAT));
    r.insert("title".into(), json!(setup.title));
    r.insert(
        "mesh".into(),
        json!({"nodes": mesh.nodes().len(), "elements": mesh.n_elements()}),
    );
    surface_force::add_to_report(&mut r, setup);
    by_material::add_to_report(&mut r, setup);
    load_only::add_to_report(&mut r, setup);
    mesh_order::add_to_report(&mut r, setup);
    r.insert("analysis".into(), json!(analysis.table()));
    r.insert("unknowns".into(), json!(dofs.n_equations()));
    let AdvancedOutcome::DirectHarmonic(s) = outcome;
    r.insert("omegas".into(), json!(s.omegas));
    let peaks: Vec<Value> = s
        .responses
        .iter()
        .map(|x| {
            let mut best = (0usize, 0.0f64);
            for j in 0..x.re.len() {
                let a = x.amplitude(j);
                if a > best.1 {
                    best = (j, a);
                }
            }
            let (node, component) = dofs.node_component(best.0).unwrap_or((0, 0));
            json!({"omega": x.omega, "amplitude": best.1, "node": node, "component": component,
                   "phase": x.phase(best.0)})
        })
        .collect();
    r.insert("peaks".into(), json!(peaks));
    let AdvancedAnalysis::DirectHarmonic { sound, .. } = analysis;
    if let Some((set, ..)) = sound {
        let first = s.sound.first();
        let per: Vec<Value> = s
            .sound
            .iter()
            .zip(&s.omegas)
            .map(|(e, w)| json!({"omega": w, "power": e.power, "level_db": e.level_db}))
            .collect();
        r.insert(
            "radiated_sound".into(),
            json!({"set": set, "area": first.map(|e| e.area), "note": first.map(|e| e.note.clone()),
                   "frequencies": per}),
        );
    }
    Value::Object(r)
}

/// The `.vtu` text of a run of ADR 0869: `re_<j>` and `im_<j>` per frequency.
pub fn advanced_vtu_string(run: &AdvancedRun) -> rcfd_core::Result<String> {
    let model = &run.setup.model;
    let AdvancedOutcome::DirectHarmonic(s) = &run.outcome;
    let (names, values): (Vec<String>, Vec<Vec<f64>>) = s
        .responses
        .iter()
        .enumerate()
        .flat_map(|(j, x)| {
            [
                (format!("re_{}", j + 1), node_array(model, &x.re)),
                (format!("im_{}", j + 1), node_array(model, &x.im)),
            ]
        })
        .unzip();
    point_arrays_vtu(model, &names, &values)
}

/// Writes the files of a run of ADR 0869 into the folder of `out`: the `.vtu`, then the report.
fn write_advanced(mut run: AdvancedRun, out: &mut Output) -> Result<AdvancedRun, Vec<Diagnostic>> {
    let t = run.setup.text.clone();
    let mut outputs = Map::new();
    if !run.setup.vtu.is_empty() {
        let text = advanced_vtu_string(&run)
            .and_then(|text| with_labels(&run.setup, text))
            .map_err(|e| vec![diag(&t, "output.vtu", e.to_string())])?;
        let p = out.path(&run.setup.vtu);
        out.write(&p, &text, &t, "output.vtu")?;
        outputs.insert("vtu".into(), json!(p.to_string_lossy()));
        run.written.push(p);
    }
    let name = run.setup.report.clone();
    write_report_any(&mut run.report, outputs, &name, out, &t, &mut run.written)?;
    Ok(run)
}

// ------------------------------------------------------------------------------------------------------------------------
// F-435 part 2 (ADR 0872): viscoelastic and creep materials on `[time_stepping]`, `[fatigue]` with mean and alternating
// cases, the Coriolis option of `[rotating]` and `[random_vibration]`.

/// The top-level tables of ADR 0872, taken out with those of ADR 0863 and checked by [`intermediate_schema`].
const PART2_TABLES: [&str; 5] = [
    "creep_materials",
    "fatigue",
    "random_vibration",
    "time_stepping",
    "viscoelastic_materials",
];

/// Every analysis table of the file that ADR 0872 D6 keeps to one per case.
const ALL_ANALYSES: [&str; 11] = [
    "buckling",
    "prestressed_modal",
    "rotating",
    "cyclic_modal",
    "harmonic",
    "transient",
    "nonlinear",
    "direct_harmonic",
    "time_stepping",
    "fatigue",
    "random_vibration",
];

/// The fields of ADR 0872 added to [`intermediate_schema`].
fn part2_fields(s: Schema) -> Schema {
    let numbers = |doc: &str| Schema::list(Schema::float(0.0)).doc(doc);
    let base = |doc: &str| {
        Schema::object()
            .doc(doc)
            .field(
                "element_set",
                Schema::string("all").doc("The element set of the material"),
            )
            .field(
                "youngs_modulus",
                Schema::float(0.0)
                    .dim(Dimension::PRESSURE)
                    .doc("Young's modulus of the elastic base (required)"),
            )
            .field(
                "poisson_ratio",
                Schema::float(0.0).doc("Poisson's ratio of the elastic base (required)"),
            )
            .field("density", Schema::float(0.0).dim(Dimension::DENSITY).doc("Density"))
            .field("expansion", Schema::float(0.0).doc("The expansion coefficient, 1/K"))
    };
    let visco = base("A viscoelastic material: a Prony series on an elastic base (ADR 0485, ADR 0872 D1)")
        .field("shear_weights", numbers("The shear weights of the terms (required)"))
        .field("bulk_weights", numbers("The bulk weights of the terms (required)"))
        .field(
            "relaxation_times",
            numbers("The relaxation times of the terms, s, plain numbers (required)"),
        );
    let creep = base("A power-law creep material with time hardening (ADR 0489, ADR 0872 D1)")
        .field(
            "coefficient",
            Schema::float(0.0).doc("A of the creep rate A sigma^n t^m, a plain SI number (required)"),
        )
        .field(
            "stress_exponent",
            Schema::float(0.0).doc("n of the creep rate (required)"),
        )
        .field("time_exponent", Schema::float(0.0).doc("m of the creep rate"));
    let time = Schema::object()
        .doc("The quasi-static time-stepping solve (ADR 0489 D5, ADR 0872 D2)")
        .field(
            "time_step",
            Schema::float(0.0).doc("The step length, s, a plain number (required)"),
        )
        .field(
            "steps",
            Schema::int(1).range(1.0, 1.0e7).doc("The number of steps (required)"),
        )
        .field(
            "max_creep_increment",
            Schema::float(0.0).doc("The largest equivalent creep-strain increment of a sub-step (0 = no limit)"),
        )
        .field(
            "max_halvings",
            Schema::int(5).range(0.0, 1.0e3).doc("The halvings of one step"),
        )
        .field(
            "max_iterations",
            Schema::int(20)
                .range(1.0, 1.0e6)
                .doc("The Newton corrections of one attempt"),
        )
        .field(
            "residual_tolerance",
            Schema::float(1e-10).doc("The relative residual tolerance of Newton's method"),
        )
        .field(
            "energy_tolerance",
            Schema::float(1e-10).doc("The relative energy tolerance of Newton's method"),
        )
        .optional();
    let names = |doc: &str| Schema::list(Schema::string("")).doc(doc);
    let pressure = |doc: &str| Schema::float(0.0).dim(Dimension::PRESSURE).doc(doc);
    let fatigue = Schema::object()
        .doc(
            "High-cycle fatigue of a mean and an alternating load case (ADR 0449, ADR 0872 D3), or of two or more load \
             states in turn (ADR 1709)",
        )
        .field(
            "mean_loads",
            names("The loads of the mean (static) case (required without states)"),
        )
        .field(
            "alternating_loads",
            names("The loads of the alternating (harmonic) case (required without states)"),
        )
        .field("states", fatigue_states::key())
        .field(
            "frequency",
            Schema::float(0.0).doc(
                "The angular frequency of the alternating case, or how often the part goes through all states, rad/s \
                 (required)",
            ),
        )
        .field("fatigue_strength", pressure("sigma_f of the Basquin curve (required)"))
        .field(
            "fatigue_exponent",
            Schema::float(0.0).doc("b of the Basquin curve (required)"),
        )
        .field("endurance", pressure("An endurance limit (optional)"))
        .field(
            "mean_stress",
            Schema::enumeration("goodman", &["none", "goodman", "gerber", "soderberg"])
                .doc("The mean-stress correction"),
        )
        .field("ultimate_strength", pressure("goodman, gerber: the ultimate strength"))
        .field("yield_strength", pressure("soderberg: the yield strength"))
        .field(
            "equivalent",
            Schema::enumeration("von_mises", &["von_mises", "max_principal", "sines"]).doc(
                "The equivalent stress; sines: the von Mises amplitude with the sum of the normal stresses as the mean \
                 (ADR 1726)",
            ),
        )
        .field(
            "design_life",
            Schema::float(0.0).doc("A design life in cycles for the safety factor (optional)"),
        )
        .field("fields", fatigue_fields::key());
    let fatigue = random_fatigue::fields(fatigue).optional();
    let random = Schema::object()
        .doc("Random vibration by modal superposition (ADR 0477, ADR 0872 D5)")
        .field("modes", Schema::int(6).range(1.0, 1.0e4).doc("The modes of the basis"))
        .field(
            "tolerance",
            Schema::float(1e-10)
                .range(0.0, 1.0)
                .doc("The residual tolerance of each pair"),
        )
        .field(
            "residual_test",
            Schema::enumeration("relative", &["relative", "backward"]).doc("The residual measure of each pair"),
        )
        .field(
            "threads",
            Schema::int(0)
                .range(0.0, 1.0e4)
                .doc("Threads (0 = the default); the result does not depend on it"),
        )
        .field(
            "damping_ratio",
            Schema::float(0.0).doc("The modal damping ratio of every mode (required, positive)"),
        )
        .field(
            "static_correction",
            Schema::boolean(false).doc("The static correction of the omitted modes"),
        )
        .field(
            "excitation",
            Schema::enumeration("force", &["force", "base"])
                .doc("force: the loads of the case; base: a base acceleration along direction"),
        )
        .field(
            "direction",
            numbers("base: the direction of the base acceleration (3 numbers)"),
        )
        .field(
            "spectrum_frequencies",
            numbers("The frequencies of the spectrum, Hz, at least 0 and strictly increasing (required)"),
        )
        .field(
            "spectrum_values",
            numbers("The one-sided spectral density at each frequency, at least 0 (required)"),
        )
        .field(
            "interpolation",
            Schema::enumeration("linear", &["linear", "log_log"]).doc("The interpolation of the spectrum"),
        )
        .field("set", Schema::string("").doc("The node set of the outputs (required)"))
        .field(
            "components",
            Schema::list(Schema::enumeration("x", &["x", "y", "z"]))
                .doc("The components of the outputs (empty = x, y, z)"),
        )
        .field(
            "quantity",
            Schema::enumeration("displacement", &["displacement", "velocity", "acceleration"])
                .doc("The quantity of the outputs"),
        )
        .field(
            "refinement",
            Schema::int(1)
                .range(1.0, 1.0e3)
                .doc("The refinement of the frequency grid"),
        )
        .field("stress", Schema::boolean(false).doc("The root-mean-square stress"));
    let random = random_keys::fields(random).optional();
    s.field(
        "creep_materials",
        Schema::named(creep).doc("Creep materials (ADR 0872)"),
    )
    .field("fatigue", fatigue)
    .field("random_vibration", random)
    .field("time_stepping", time)
    .field(
        "viscoelastic_materials",
        Schema::named(visco).doc("Viscoelastic materials (ADR 0872)"),
    )
}

/// An analysis of ADR 0872 and its inputs.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Part2Analysis {
    /// `[time_stepping]`: the quasi-static time-stepping solve.
    TimeStepping {
        /// The step ends, s.
        times: Vec<f64>,
        /// The options of the driver.
        options: TimeSteppingOptions,
    },
    /// `[fatigue]`: the mean and the alternating case.
    Fatigue {
        /// The model with the mean loads.
        mean: Box<SolidModel>,
        /// The model with the alternating loads.
        alternating: Box<SolidModel>,
        /// The angular frequency of the alternating case, rad/s.
        frequency: f64,
        /// The curve, correction and equivalent stress.
        spec: FatigueSpec,
        /// `fatigue.fields`: the life, damage rate and safety factor at the nodes in the `.vtu` (F-533, ADR 1271 D1).
        fields: bool,
    },
    /// `[fatigue.states]`: two or more load states in turn (F-1628, ADR 1709).
    FatigueStates {
        /// The states, in the order of their names.
        states: Vec<FatigueState>,
        /// The options of the static solves (`[solver]`).
        solver: StaticOptions,
        /// The angular frequency of one pass through the states, rad/s.
        frequency: f64,
        /// The curve, correction and equivalent stress.
        spec: FatigueSpec,
        /// `fatigue.fields`, as above, with the worst pair of states at each node.
        fields: bool,
        /// The strengths over temperature; `None` without `[temperature]` (F-1640, ADR 1721).
        strengths: Option<Strengths>,
        /// `[damage]`: the blocks of states; `states` then holds theirs, and after them those without loads (F-1658, ADR
        /// 1740).
        damage: Option<DamageSetup>,
    },
    /// `[rotating]` with `coriolis = true`.
    Coriolis {
        /// The axis.
        axis: Vec3,
        /// A point on the axis.
        origin: Vec3,
        /// The speeds, rad/s.
        speeds: Vec<f64>,
        /// The options of ADR 0863 with the Coriolis matrix.
        options: RotatingOptions,
        /// `rotating.table` as given.
        table: String,
        /// `campbell = "split"` on a cyclic case: `RotatingSector::split_campbell` over every index `0 ..= N/2` (F-1016,
        /// ADR 0920 D4).
        sector: bool,
    },
    /// `[random_vibration]`.
    Random {
        /// The options of the modal basis.
        modal: ModalOptions,
        /// The options of the harmonic solver.
        harmonic: HarmonicOptions,
        /// The excitation.
        excitation: Excitation,
        /// The request.
        request: RandomRequest,
        /// `(node, component)` of each output.
        outputs: Vec<(usize, usize)>,
        /// `random_vibration.table`: the file of the outputs (F-565, ADR 1278 D6).
        table: Option<String>,
        /// `random_vibration.stress_table`: the file of the stresses at the integration points (F-565, ADR 1278 D1).
        stress_table: Option<String>,
        /// `[fatigue]` with `method` (F-605, ADR 1537).
        fatigue: Option<Box<SpectralFatigue>>,
    },
}

impl Part2Analysis {
    /// The name of the table.
    pub fn table(&self) -> &'static str {
        match self {
            Part2Analysis::TimeStepping { .. } => "time_stepping",
            Part2Analysis::Fatigue { .. } | Part2Analysis::FatigueStates { .. } => "fatigue",
            Part2Analysis::Coriolis { .. } => "rotating",
            Part2Analysis::Random { .. } => "random_vibration",
        }
    }

    /// The strengths at the `places` of `model`, whose loads hold the temperature field of the case.
    /// `heats`: the temperature of each state.
    fn hot<'a>(
        &'a self,
        model: &'a SolidModel,
        places: &'a Places,
        heats: Vec<strength::Heat<'a>>,
    ) -> Result<Option<strength::Hot<'a>>, FemError> {
        match self {
            Part2Analysis::FatigueStates { strengths: Some(s), .. } => strength::Hot::of(model, places, s, heats),
            _ => Ok(None),
        }
    }
}

/// The outcome of an analysis of ADR 0872.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Part2Outcome {
    /// The step ends.
    TimeStepping(TimeHistory),
    /// The two cases and the fatigue field at the nodes.
    Fatigue {
        /// The static solution of the mean case.
        mean: SolidResult,
        /// The response of the alternating case.
        response: HarmonicResponse,
        /// The fatigue result at every node.
        field: FatigueField,
        /// Where the part was judged (F-1665, ADR 1747).
        places: Places,
        /// The place that decides at every node.
        deciding: Deciding,
    },
    /// The solved states and the fatigue result of the worst pair at the nodes (F-1628, ADR 1709).
    FatigueStates {
        /// The states, in the order of their names.
        states: Vec<SolvedState>,
        /// The result at every node.
        result: StatesFatigue,
        /// The smallest safety against yield at every node and its state; empty without `[temperature]` and a yield
        /// strength (F-1640, ADR 1721 D8).
        yield_safety: Vec<(f64, usize)>,
        /// The safety by both measures of the mean, with `equivalent = "sines"` and a design life (F-1656, ADR 1737 D19).
        both: Option<BothMeasures>,
        /// The damage of the blocks of `[damage]` (F-1658, ADR 1740).
        damage: Option<DamageResult>,
        /// Where the part was judged (F-1665, ADR 1747).
        places: Places,
        /// The place that decides at every node.
        deciding: Deciding,
    },
    /// The split modes at each speed and the split Campbell table (`None` without `rotating.table`).
    Coriolis {
        /// The split modes, one entry per speed.
        speeds: Vec<SplitModes>,
        /// The table.
        campbell: Option<SplitCampbell>,
    },
    /// The split Campbell table of a cyclic sector over every index `0 ..= N/2` (F-1016, ADR 0920 D4).
    SectorCoriolis {
        /// The table.
        campbell: SectorSplitCampbell,
    },
    /// The basis frequencies (Hz) and the random response.
    Random {
        /// The frequencies of the basis, Hz.
        frequencies: Vec<f64>,
        /// The response.
        response: RandomResponse,
    },
}

/// A run of ADR 0872: the setup, its outcome, the report and the files written.
#[derive(Debug, Clone)]
pub struct Part2Run {
    /// The setup.
    pub setup: SolidSetup,
    /// The outcome.
    pub outcome: Part2Outcome,
    /// The JSON report.
    pub report: Value,
    /// The files written.
    pub written: Vec<PathBuf>,
    /// The damage rate and life per integration point of `[fatigue]` with `method` (F-605, ADR 1537).
    pub spectral_fatigue: Option<Vec<SpectralPoint>>,
}

/// The tables taken out without `activation` of every `[creep_materials.<name>]` and without
/// `time_stepping.temperature` (F-1014, ADR 0923 D1'); a file without them is returned as it is.
fn without_creep_temperature(mut ext: Value) -> Value {
    if let Some(m) = ext.get_mut("creep_materials").and_then(Value::as_object_mut) {
        for v in m.values_mut() {
            if let Some(o) = v.as_object_mut() {
                o.remove("activation");
            }
        }
    }
    if let Some(o) = ext.get_mut("time_stepping").and_then(Value::as_object_mut) {
        o.remove("temperature");
    }
    ext
}

/// The keys a material table of ADR 0872 D1 requires, with what they are.
fn rate_required(table: &str) -> &'static [(&'static str, &'static str)] {
    if table == "creep_materials" {
        &[
            ("youngs_modulus", "Young's modulus of the elastic base"),
            ("poisson_ratio", "Poisson's ratio of the elastic base"),
            ("coefficient", "the creep coefficient A"),
            ("stress_exponent", "the stress exponent n"),
        ]
    } else {
        &[
            ("youngs_modulus", "Young's modulus of the elastic base"),
            ("poisson_ratio", "Poisson's ratio of the elastic base"),
            ("shear_weights", "the shear weights of the terms"),
            ("bulk_weights", "the bulk weights of the terms"),
            ("relaxation_times", "the relaxation times of the terms"),
        ]
    }
}

impl SolidCase {
    /// Whether the case asks for the Coriolis option of `[rotating]` (ADR 0872 D4).
    fn coriolis(&self) -> bool {
        self.given("rotating") && self.ext()["rotating"]["coriolis"].as_bool().unwrap_or(false)
    }

    /// Whether `rotating.campbell` is the string `"split"` (F-1016, ADR 0920 D2).
    fn split_campbell(&self) -> bool {
        self.raw
            .get("rotating")
            .and_then(|r| r.get("campbell"))
            .and_then(Value::as_str)
            == Some("split")
    }

    /// ADR 0920 D2: the refusals of `rotating.campbell`.
    fn campbell_errors(&self) -> Vec<Diagnostic> {
        let t = &self.text;
        let mut out = Vec::new();
        if !self.given("rotating.campbell") {
            return out;
        }
        let key = "rotating.campbell";
        if !self.split_campbell() {
            let v = &self.raw["rotating"]["campbell"];
            out.push(diag(
                t,
                key,
                format!(
                    "{v}: unknown value: the one value is \"split\" (the split Campbell table of a cyclic sector); without \
                     the key the table is that of the analysis"
                ),
            ));
            return out;
        }
        if !self.coriolis() {
            out.push(diag(t, key, "\"split\" requires coriolis = true"));
        }
        if !self.given("cyclic") {
            out.push(diag(t, key, "\"split\" requires the cyclic constraint: [cyclic]"));
            return out;
        }
        let x = self.ext();
        let (r, c) = (&x["rotating"], &x["cyclic"]);
        let or_default = |v: Vec<f64>, d: [f64; 3]| if v.is_empty() { d.to_vec() } else { v };
        if floats(r, "axis") != or_default(floats(c, "axis"), [0.0, 0.0, 1.0]) {
            out.push(diag(
                t,
                "rotating.axis",
                "with campbell = \"split\" the sector turns about its cyclic axis: the axis of [cyclic]",
            ));
        }
        if or_default(floats(r, "origin"), [0.0; 3]) != or_default(floats(c, "origin"), [0.0; 3]) {
            out.push(diag(
                t,
                "rotating.origin",
                "with campbell = \"split\" the sector turns about its cyclic axis: the origin of [cyclic]",
            ));
        }
        out
    }

    /// The analysis table of ADR 0872 of the case, if any.
    fn part2_table(&self) -> Option<&'static str> {
        ["time_stepping", "fatigue", "random_vibration"]
            .into_iter()
            .find(|k| self.given(k) && !(*k == "fatigue" && self.spectral_fatigue()))
            .or_else(|| self.coriolis().then_some("rotating"))
    }

    /// The number at a dotted path of the raw file; `None` where it is absent or not a number (ADR 0923 D1').
    fn raw_number(&self, path: &str) -> Option<f64> {
        let mut v = &self.raw;
        for s in path.split('.') {
            v = v.get(s)?;
        }
        v.as_f64()
    }

    /// ADR 0872 D1: the viscoelastic, then the creep materials, each in name order.
    fn rate_materials(&self, model: &mut SolidModel) -> Vec<Diagnostic> {
        let t = &self.text;
        let x = self.ext();
        let mut out = Vec::new();
        for table in ["viscoelastic_materials", "creep_materials"] {
            for name in sorted_names(&x[table]) {
                let v = &x[table][&name];
                let path = format!("{table}.{name}");
                let set = str_at(v, "element_set");
                if model.mesh().element_set(set).is_none() {
                    let known: Vec<&str> = model.mesh().element_set_names().collect();
                    out.push(diag(
                        t,
                        &format!("{path}.element_set"),
                        format!(
                            "element set '{set}' does not exist (element sets: {})",
                            known.join(", ")
                        ),
                    ));
                    continue;
                }
                if !rate_required(table)
                    .iter()
                    .all(|(k, _)| self.given(&format!("{path}.{k}")))
                {
                    continue;
                }
                let base = Material::isotropic_elastic(
                    f64_at(v, "youngs_modulus"),
                    f64_at(v, "poisson_ratio"),
                    f64_at(v, "density"),
                    f64_at(v, "expansion"),
                );
                let mat = if table == "creep_materials" {
                    let (a, n, m) = (
                        f64_at(v, "coefficient"),
                        f64_at(v, "stress_exponent"),
                        f64_at(v, "time_exponent"),
                    );
                    // ADR 0922 D2: with `activation`, the Arrhenius factor of ADR 0558 D1.
                    if self.given(&format!("{path}.activation")) {
                        let q = self.raw_number(&format!("{path}.activation")).unwrap_or(f64::NAN);
                        base.and_then(|b| Material::creep_arrhenius(b, a, n, m, q))
                    } else {
                        base.and_then(|b| Material::creep(b, a, n, m))
                    }
                } else {
                    let (g, k, tau) = (
                        floats(v, "shear_weights"),
                        floats(v, "bulk_weights"),
                        floats(v, "relaxation_times"),
                    );
                    if g.len() != tau.len() || k.len() != tau.len() {
                        continue;
                    }
                    let terms: Result<Vec<PronyTerm>, FemError> =
                        (0..tau.len()).map(|i| PronyTerm::new(g[i], k[i], tau[i])).collect();
                    base.and_then(|b| terms.and_then(|terms| Material::viscoelastic(b, terms, None)))
                };
                match mat.and_then(|m| model.add_material(set, m)) {
                    Ok(()) => {}
                    // ADR 0922 D2: the activation's refusal at its key (as ADR 0864 D1).
                    Err(e @ FemError::InvalidMaterial { key: "activation", .. }) => {
                        out.push(diag(t, &format!("{path}.activation"), e.to_string()))
                    }
                    Err(e) => out.push(diag(t, &path, e.to_string())),
                }
            }
        }
        out
    }

    /// The refusals of ADR 0872 that need no mesh (called for a case with a table checked by [`intermediate_schema`]).
    fn part2_errors(&self) -> Vec<Diagnostic> {
        let t = &self.text;
        let x = self.ext();
        let main = self.data();
        let mut out = Vec::new();
        let required = |out: &mut Vec<Diagnostic>, path: &str, what: &str| {
            if !self.given(path) {
                out.push(diag(t, path, format!("required: {what}")));
            }
        };
        let positive = |out: &mut Vec<Diagnostic>, path: &str, v: f64| {
            if self.given(path) && !(v.is_finite() && v > 0.0) {
                out.push(diag(t, path, format!("{v} must be positive and finite")));
            }
        };
        // D1: the materials.
        for table in ["viscoelastic_materials", "creep_materials"] {
            for name in sorted_names(&x[table]) {
                let p = format!("{table}.{name}");
                for (k, what) in rate_required(table) {
                    required(&mut out, &format!("{p}.{k}"), what);
                }
                if table == "viscoelastic_materials" {
                    let v = &x[table][&name];
                    let n = ["shear_weights", "bulk_weights", "relaxation_times"].map(|k| floats(v, k).len());
                    if n[0] != n[2] || n[1] != n[2] {
                        out.push(diag(
                            t,
                            &format!("{p}.relaxation_times"),
                            format!(
                                "shear_weights, bulk_weights and relaxation_times have {}, {} and {} values: one per term",
                                n[0], n[1], n[2]
                            ),
                        ));
                    }
                }
                if !self.given("time_stepping") {
                    out.push(diag(
                        t,
                        &p,
                        "runs only on [time_stepping] (the linear analyses of the file refuse this material)",
                    ));
                } else if self.given(&format!("{p}.activation")) && !self.given("time_stepping.temperature") {
                    // ADR 0922 D3 (i).
                    out.push(diag(
                        t,
                        "time_stepping.temperature",
                        format!("required with {p}.activation: the Arrhenius factor needs the temperature in K"),
                    ));
                }
            }
        }
        out.extend(self.campbell_errors());
        // D6: one analysis per case.
        let Some(table) = self.part2_table() else {
            return out;
        };
        for other in ALL_ANALYSES {
            let spectral = other == "fatigue" && table == "random_vibration" && self.spectral_fatigue();
            if other != table && self.given(other) && !spectral {
                out.push(diag(t, table, format!("one analysis per case: [{other}] is given")));
            }
        }
        if table != "rotating" {
            if self.given("analysis") && !(table == "random_vibration" && self.random_type()) {
                out.push(diag(
                    t,
                    "analysis",
                    format!("does not apply: the analysis is [{table}]"),
                ));
            }
            if self.given("reduction") {
                out.push(diag(t, table, "does not apply with [reduction] (nothing is solved)"));
            }
            if self.given("superelements") {
                out.push(diag(t, table, "does not apply with [superelements.<name>]"));
            }
        }
        let loads = sorted_names(&main["loads"]);
        match table {
            "time_stepping" => {
                let v = &x["time_stepping"];
                required(&mut out, "time_stepping.time_step", "the step length in s");
                required(&mut out, "time_stepping.steps", "the number of steps");
                positive(&mut out, "time_stepping.time_step", f64_at(v, "time_step"));
                for k in ["residual_tolerance", "energy_tolerance"] {
                    positive(&mut out, &format!("time_stepping.{k}"), f64_at(v, k));
                }
                // ADR 0922 D3 (ii), ADR 0923 D1'.
                let temperature = self.raw_number("time_stepping.temperature").unwrap_or(f64::NAN);
                positive(&mut out, "time_stepping.temperature", temperature);
                let m = f64_at(v, "max_creep_increment");
                if !(m.is_finite() && m >= 0.0) {
                    out.push(diag(
                        t,
                        "time_stepping.max_creep_increment",
                        format!("{m}: at least 0 and finite (0 = no limit)"),
                    ));
                }
            }
            "fatigue" if self.fatigue_states() => {
                out.extend(self.fatigue_states_errors());
                out.extend(self.fatigue_curve_errors());
                out.extend(self.strength_errors());
            }
            "fatigue" => {
                let v = &x["fatigue"];
                let mut seen: Vec<String> = Vec::new();
                for (k, what) in [
                    ("mean_loads", "the loads of the mean case"),
                    ("alternating_loads", "the loads of the alternating case"),
                ] {
                    let key = format!("fatigue.{k}");
                    required(&mut out, &key, what);
                    let named = strings(v, k);
                    if self.given(&key) && named.is_empty() {
                        out.push(diag(t, &key, format!("at least one load: {what}")));
                    }
                    for n in named {
                        if main["loads"].get(&n).is_none() {
                            out.push(diag(
                                t,
                                &key,
                                format!("load '{n}' does not exist (loads: {})", loads.join(", ")),
                            ));
                        } else if seen.contains(&n) {
                            out.push(diag(t, &key, format!("load '{n}' is in both cases")));
                        }
                        seen.push(n);
                    }
                }
                // F-1633 (ADR 1714 D5): both cases are solved with a factor
                if str_at(&main["solver"], "method") == "cg" {
                    out.push(diag(
                        t,
                        "solver.method",
                        "cg does not apply to mean_loads and alternating_loads, which are solved with a factor: use \
                         direct, or [fatigue.states], whose states read [solver]",
                    ));
                }
                out.extend(self.fatigue_curve_errors());
            }
            "random_vibration" => {
                let v = &x["random_vibration"];
                required(&mut out, "random_vibration.damping_ratio", "the modal damping ratio");
                positive(&mut out, "random_vibration.damping_ratio", f64_at(v, "damping_ratio"));
                required(&mut out, "random_vibration.set", "the node set of the outputs");
                let fk = "random_vibration.spectrum_frequencies";
                let vk = "random_vibration.spectrum_values";
                required(&mut out, fk, "the frequencies of the spectrum in Hz");
                required(&mut out, vk, "the values of the spectrum");
                let f = floats(v, "spectrum_frequencies");
                let g = floats(v, "spectrum_values");
                if self.given(fk) && f.len() < 2 {
                    out.push(diag(t, fk, "at least two frequencies"));
                }
                for (j, &w) in f.iter().enumerate() {
                    if !(w.is_finite() && w >= 0.0) {
                        out.push(diag(
                            t,
                            fk,
                            format!("index {j} is {w}: a value is finite and at least 0"),
                        ));
                    } else if j > 0 && w <= f[j - 1] {
                        out.push(diag(
                            t,
                            fk,
                            format!("not increasing: index {j} is {w} after {}", f[j - 1]),
                        ));
                    }
                }
                if self.given(vk) && g.len() != f.len() {
                    out.push(diag(
                        t,
                        vk,
                        format!("{} values for {} frequencies: one per frequency", g.len(), f.len()),
                    ));
                }
                for (j, &w) in g.iter().enumerate() {
                    if !(w.is_finite() && w >= 0.0) {
                        out.push(diag(
                            t,
                            vk,
                            format!("index {j} is {w}: a value is finite and at least 0"),
                        ));
                    }
                }
                let dk = "random_vibration.direction";
                if str_at(v, "excitation") == "base" {
                    required(&mut out, dk, "the direction of the base acceleration (3 numbers)");
                    let d = floats(v, "direction");
                    if self.given(dk) && (d.len() != 3 || !direction_ok(&d)) {
                        out.push(diag(t, dk, "expected 3 finite numbers, not all zero"));
                    }
                    if !loads.is_empty() {
                        out.push(diag(t, "loads", "does not apply with excitation = base"));
                    }
                } else {
                    if self.given(dk) {
                        out.push(diag(t, dk, "applies to excitation = base"));
                    }
                    if loads.is_empty() {
                        out.push(Diagnostic {
                            path: "loads".to_string(),
                            line: line_of(t, table),
                            message: format!("[{table}] with excitation = force requires at least one [loads.<name>]"),
                        });
                    }
                }
            }
            _ => {}
        }
        out
    }

    /// The refusals of the frequency, the curve and the correction of `[fatigue]`.
    fn fatigue_curve_errors(&self) -> Vec<Diagnostic> {
        let t = &self.text;
        let v = &self.ext()["fatigue"];
        let mut out = Vec::new();
        let states = self.fatigue_states();
        let of = if states {
            "one pass through the states"
        } else {
            "the alternating case"
        };
        let frequency = format!("the angular frequency of {of}");
        let required = |out: &mut Vec<Diagnostic>, key: &str, what: &str| {
            if !self.given(key) {
                out.push(diag(t, key, format!("required: {what}")));
            }
        };
        required(&mut out, "fatigue.frequency", &frequency);
        let w = f64_at(v, "frequency");
        if self.given("fatigue.frequency") && !(w.is_finite() && w > 0.0) {
            out.push(diag(t, "fatigue.frequency", format!("{w} must be positive and finite")));
        }
        if self.strength_number_needed("fatigue_strength") {
            required(&mut out, "fatigue.fatigue_strength", "sigma_f of the Basquin curve");
        }
        if self.strength_number_needed(strength::EXPONENT) {
            required(&mut out, "fatigue.fatigue_exponent", "b of the Basquin curve");
        }
        let kind = str_at(v, "mean_stress");
        for (k, applies) in [
            ("ultimate_strength", kind == "goodman" || kind == "gerber"),
            ("yield_strength", kind == "soderberg"),
        ] {
            let key = format!("fatigue.{k}");
            if applies {
                if self.strength_number_needed(k) {
                    required(&mut out, &key, "the strength of the mean-stress correction");
                }
            } else if self.given(&key) {
                out.push(diag(t, &key, format!("does not apply to mean_stress = {kind}")));
            }
        }
        out
    }

    /// The analysis of ADR 0872 with what needs the model: the cases of `[fatigue]` from the model without loads and the
    /// loads by name, the outputs and the pattern of `[random_vibration]`. `None` without one of its tables.
    fn part2_setup(
        &self,
        model: &SolidModel,
        unloaded: Option<&SolidModel>,
        named_loads: &[(String, Load)],
        errs: &mut Vec<Diagnostic>,
    ) -> Option<Part2Analysis> {
        match self.part2_table()? {
            "time_stepping" => Some(self.time_stepping_setup()),
            "fatigue" => self.fatigue_setup(unloaded?, named_loads, errs),
            "rotating" => match self.intermediate_analysis()? {
                IntermediateAnalysis::Rotating {
                    axis,
                    origin,
                    speeds,
                    options,
                    table,
                    ..
                } => Some(Part2Analysis::Coriolis {
                    axis,
                    origin,
                    speeds,
                    options: options.coriolis(true).shells(self.has_shell_sections()),
                    table,
                    sector: self.split_campbell(),
                }),
                _ => None,
            },
            _ => self.random_setup(model, unloaded, named_loads, errs),
        }
    }

    /// ADR 0872 D2.
    fn time_stepping_setup(&self) -> Part2Analysis {
        let x = self.ext();
        let v = &x["time_stepping"];
        let dt = f64_at(v, "time_step");
        let steps = v["steps"].as_i64().unwrap_or(1).max(1) as usize;
        let limit = match f64_at(v, "max_creep_increment") {
            m if m > 0.0 => m,
            _ => f64::INFINITY,
        };
        let mut newton = NewtonOptions::new(1).max_iterations(v["max_iterations"].as_i64().unwrap_or(20) as usize);
        newton.residual_tolerance = f64_at(v, "residual_tolerance");
        newton.energy_tolerance = f64_at(v, "energy_tolerance");
        let mut options = TimeSteppingOptions::new(limit)
            .newton(newton)
            .max_halvings(v["max_halvings"].as_i64().unwrap_or(5) as usize);
        // ADR 0922 D4: the uniform temperature of every point.
        if self.given("time_stepping.temperature") {
            options = options.temperature(self.raw_number("time_stepping.temperature").unwrap_or(f64::NAN));
        }
        Part2Analysis::TimeStepping {
            times: (1..=steps).map(|k| k as f64 * dt).collect(),
            options,
        }
    }

    /// ADR 0872 D3.
    fn fatigue_setup(
        &self,
        unloaded: &SolidModel,
        named_loads: &[(String, Load)],
        errs: &mut Vec<Diagnostic>,
    ) -> Option<Part2Analysis> {
        let t = &self.text;
        let x = self.ext();
        let v = &x["fatigue"];
        let case = |key: &str| -> Result<SolidModel, Diagnostic> {
            let mut names = strings(v, key);
            names.sort();
            let mut m = unloaded.clone();
            for n in names {
                if let Some((_, load)) = named_loads.iter().find(|(name, _)| *name == n) {
                    m.add_load(load.clone())
                        .map_err(|e| diag(t, &format!("fatigue.{key}"), e.to_string()))?;
                }
            }
            Ok(m)
        };
        let kind = match str_at(v, "mean_stress") {
            "none" => MeanStress::None,
            "gerber" => MeanStress::Gerber {
                ultimate: self.any_strength("ultimate_strength"),
            },
            "soderberg" => MeanStress::Soderberg {
                yield_strength: self.any_strength("yield_strength"),
            },
            _ => MeanStress::Goodman {
                ultimate: self.any_strength("ultimate_strength"),
            },
        };
        let curve = SnCurve::basquin(self.any_strength("fatigue_strength"), self.any_exponent()).and_then(|c| {
            let limit = self.any_strength("endurance");
            if self.given("fatigue.endurance") || limit > 0.0 {
                c.with_endurance(limit)
            } else {
                Ok(c)
            }
        });
        let equivalent = match str_at(v, "equivalent") {
            "max_principal" => Equivalent::MaxPrincipal,
            "sines" => Equivalent::Sines,
            _ => Equivalent::VonMises,
        };
        let spec = match curve {
            Ok(c) => {
                let s = FatigueSpec::new(c, MeanStressCorrection::new(kind), equivalent);
                if self.given("fatigue.design_life") {
                    s.with_design_life(f64_at(v, "design_life"))
                } else {
                    s
                }
            }
            Err(e) => {
                errs.push(diag(t, "fatigue", e.to_string()));
                return None;
            }
        };
        if self.fatigue_states() {
            return self.fatigue_states_setup(unloaded, named_loads, spec, errs);
        }
        match (case("mean_loads"), case("alternating_loads")) {
            (Ok(mean), Ok(alternating)) => Some(Part2Analysis::Fatigue {
                mean: Box::new(mean),
                alternating: Box::new(alternating),
                frequency: f64_at(v, "frequency"),
                spec,
                fields: self.fatigue_fields(),
            }),
            (a, b) => {
                errs.extend(a.err());
                errs.extend(b.err());
                None
            }
        }
    }

    /// ADR 0872 D5.
    fn random_setup(
        &self,
        model: &SolidModel,
        unloaded: Option<&SolidModel>,
        named_loads: &[(String, Load)],
        errs: &mut Vec<Diagnostic>,
    ) -> Option<Part2Analysis> {
        let t = &self.text;
        let x = self.ext();
        let v = &x["random_vibration"];
        let set = str_at(v, "set");
        let Some(nodes) = model.mesh().node_set(set) else {
            let known: Vec<&str> = model.mesh().node_set_names().collect();
            errs.push(diag(
                t,
                "random_vibration.set",
                format!("node set '{set}' does not exist (node sets: {})", known.join(", ")),
            ));
            return None;
        };
        let mut components: Vec<usize> = strings(v, "components").iter().map(|c| component_of(c)).collect();
        if components.is_empty() {
            components = vec![0, 1, 2];
        }
        let dofs = model.dof_map();
        let held: Vec<usize> = rcfd_fem::constraint::prescribed_equations(model, &[])
            .map(|p| p.into_iter().map(|(e, _)| e).collect())
            .unwrap_or_default();
        let mut outputs = Vec::new();
        let mut equations = Vec::new();
        for &n in nodes {
            for &c in &components {
                let Some(e) = dofs.equation(n, c).filter(|e| !held.contains(e)) else {
                    errs.push(diag(
                        t,
                        "random_vibration.components",
                        format!("component {c} of node {n} of '{set}' is prescribed: it has no response"),
                    ));
                    return None;
                };
                outputs.push((n, c));
                equations.push(e);
            }
        }
        let (f, g) = (floats(v, "spectrum_frequencies"), floats(v, "spectrum_values"));
        let spectrum = if str_at(v, "interpolation") == "log_log" {
            Spectrum::log_log(f, g)
        } else {
            Spectrum::new(f, g)
        };
        let excitation = spectrum.and_then(|s| {
            if str_at(v, "excitation") == "base" {
                Excitation::base(vec3_of(&floats(v, "direction")), s)
            } else {
                self.random_forces(model, unloaded, named_loads, s)
            }
        });
        let excitation = match excitation {
            Ok(e) => e,
            Err(e) => {
                errs.push(diag(t, "random_vibration", e.to_string()));
                return None;
            }
        };
        let threads = v["threads"].as_i64().unwrap_or(0).max(0) as usize;
        let mut modal = ModalOptions::new(v["modes"].as_i64().unwrap_or(6).max(1) as usize)
            .tolerance(f64_at(v, "tolerance"))
            .residual_test(residual_test_of(v));
        let mut harmonic = HarmonicOptions::new(ModalDamping::Ratio(f64_at(v, "damping_ratio")))
            .static_correction(v["static_correction"].as_bool().unwrap_or(false));
        if threads > 0 {
            modal = modal.threads(threads);
            harmonic = harmonic.threads(threads);
        }
        let quantity = match str_at(v, "quantity") {
            "velocity" => Quantity::Velocity,
            "acceleration" => Quantity::Acceleration,
            _ => Quantity::Displacement,
        };
        let request = RandomRequest::new(equations)
            .quantity(quantity)
            .refinement(v["refinement"].as_i64().unwrap_or(1).max(1) as usize)
            .stress(v["stress"].as_bool().unwrap_or(false));
        Some(Part2Analysis::Random {
            modal,
            harmonic,
            excitation,
            request,
            outputs,
            table: self.random_table("table"),
            stress_table: self.random_table("stress_table"),
            fatigue: self.spectral_fatigue_setup().map(Box::new),
        })
    }
}

/// Runs a built case with an analysis of ADR 0872 (no file written).
pub fn run_part2(setup: SolidSetup) -> Result<Part2Run, Vec<Diagnostic>> {
    telling_floor(|| solve_part2(setup), |r| &mut r.report)
}

fn solve_part2(mut setup: SolidSetup) -> Result<Part2Run, Vec<Diagnostic>> {
    temperature::solve_heat(&mut setup)?;
    let Some(analysis) = setup.time_random.clone() else {
        return Err(vec![diag(
            &setup.text,
            "",
            "no analysis of ADR 0872 ([time_stepping], [fatigue], [random_vibration], [rotating] coriolis) in this case",
        )]);
    };
    let states_in_contact = states_contact::solve(&mut setup, &analysis)?;
    let t = setup.text.as_str();
    let table = analysis.table();
    let err = |e: FemError| vec![diag(t, table, e.to_string())];
    let model = &setup.model;
    let mut harmonic_stress = None;
    let outcome = match &analysis {
        Part2Analysis::TimeStepping { times, options } => {
            Part2Outcome::TimeStepping(solve_in_time(model, &[], times, options).map_err(err)?)
        }
        Part2Analysis::Fatigue {
            mean,
            alternating,
            frequency,
            spec,
            ..
        } => {
            let result = solve_static(mean, &StaticOptions::default()).map_err(err)?;
            let field = IntegrationPointField::from_result(mean, &result).map_err(err)?;
            let solver =
                DirectHarmonic::new(alternating, &DirectHarmonicOptions::new().real_undamped(true)).map_err(err)?;
            let load = HarmonicLoad::from_model(alternating).map_err(err)?;
            let response = solver.response(&load, *frequency).map_err(err)?;
            let stress = solver.stress(alternating, &response).map_err(err)?;
            let places = Places::of(mean).map_err(err)?;
            let refused = |m: String| vec![diag(t, table, m)];
            let nodal = |values: &[[f64; 6]]| places.stress(mean, &field, values).map_err(refused);
            let (nm, nr, ni) = (nodal(field.stress())?, nodal(&stress.re)?, nodal(&stress.im)?);
            let hz = frequency / (2.0 * std::f64::consts::PI);
            let mut fatigue = FatigueField::harmonic(spec, Some(&nm), &nr, &ni, hz)
                .map_err(|e| refused(places.error(mean, &setup.material_names, e.to_string())))?;
            let deciding = places.to_nodes(&mut fatigue);
            harmonic_stress = Some((field, stress));
            Part2Outcome::Fatigue {
                mean: result,
                response,
                field: fatigue,
                places,
                deciding,
            }
        }
        Part2Analysis::FatigueStates {
            states,
            solver,
            frequency,
            spec,
            damage,
            ..
        } => {
            let places = Places::of(model).map_err(err)?;
            let failed =
                |(key, m): (String, String)| vec![diag(t, &key, places.error(model, &setup.material_names, m))];
            let solved = match states_in_contact {
                Some(solved) => solved,
                None => {
                    let heats = damage::heats(states.iter().map(|s| (&s.loads[..], s.field.as_ref())));
                    let hot = analysis.hot(model, &places, heats).map_err(err)?;
                    fatigue_states::solve(states, solver, hot.as_ref(), (model, &places)).map_err(failed)?
                }
            };
            let mut solved = solved;
            let unloaded = damage.as_ref().map_or_else(Vec::new, |d| solved.split_off(d.states));
            // the solved model has more nodes where sections are cut
            let heats: Vec<(Vec<String>, Option<Vec<f64>>)> =
                solved.iter().map(|s| (s.loads.clone(), s.field.clone())).collect();
            let hot = analysis
                .hot(
                    model,
                    &places,
                    damage::heats(heats.iter().map(|(l, f)| (&l[..], f.as_ref()))),
                )
                .map_err(err)?;
            fatigue_states::judge(
                (solved, unloaded),
                damage.as_ref(),
                *frequency,
                spec,
                hot.as_ref(),
                &places,
            )
            .map_err(failed)?
        }
        Part2Analysis::Coriolis {
            speeds,
            options,
            sector: true,
            ..
        } => {
            // ADR 0920 D4: the sector turns about its cyclic axis, every index 0 ..= N/2.
            let rs = RotatingSector::new(model, options).map_err(err)?;
            let harmonics: Vec<usize> = (0..=rs.sectors() / 2).collect();
            Part2Outcome::SectorCoriolis {
                campbell: rs.split_campbell(&harmonics, speeds).map_err(err)?,
            }
        }
        Part2Analysis::Coriolis {
            axis,
            origin,
            speeds,
            options,
            table: csv,
            ..
        } => {
            let part = RotatingPart::new(model, *axis, *origin, options).map_err(err)?;
            let per = speeds
                .iter()
                .map(|&w| part.split_modes(w))
                .collect::<Result<Vec<_>, _>>()
                .map_err(err)?;
            let campbell = if csv.is_empty() {
                None
            } else {
                Some(part.split_campbell(speeds).map_err(err)?)
            };
            Part2Outcome::Coriolis { speeds: per, campbell }
        }
        Part2Analysis::Random {
            modal,
            harmonic,
            excitation,
            request,
            ..
        } => {
            let modes = modal_analysis(model, modal).map_err(err)?;
            let basis = ModalBasis::from_result(&modes).map_err(err)?;
            let solver = RandomSolver::new(model, basis, harmonic).map_err(err)?;
            Part2Outcome::Random {
                frequencies: modes.frequencies.clone(),
                response: solver.response(model, excitation, request).map_err(err)?,
            }
        }
    };
    let own = stress_error::of_fatigue(&setup, &analysis, &outcome)
        .map_err(|e| vec![diag(t, "stress_error", e.to_string())])?;
    let mut report = part2_report(&setup, &analysis, &outcome);
    if let Value::Object(r) = &mut report {
        stress_error::add_to_report(r, own.as_ref());
    }
    mean_measure::add_to_report(&mut report, &analysis, &outcome).map_err(err)?;
    let mut spectral_fatigue = None;
    if let (Part2Outcome::Random { response, .. }, Part2Analysis::Random { fatigue: Some(f), .. }) =
        (&outcome, &analysis)
    {
        if let Some(s) = &response.stress {
            let points = f.evaluate(s).map_err(|m| vec![diag(t, "fatigue.method", m)])?;
            report["fatigue"] = f.report(&points);
            spectral_fatigue = Some(points);
        }
    }
    if let Value::Object(r) = &mut report {
        // ADR 1771
        match (&analysis, &outcome) {
            (Part2Analysis::Fatigue { mean, spec, .. }, Part2Outcome::Fatigue { field: found, .. }) => {
                if let Some((field, s)) = &harmonic_stress {
                    let values = [field.stress(), &s.re, &s.im];
                    by_material::harmonic_fatigue(r, &setup, mean, field, values, (spec, found.frequency_hz))
                        .map_err(err)?;
                }
            }
            (_, Part2Outcome::FatigueStates { states: solved, .. }) => {
                by_material::states_fatigue(r, &setup, &analysis, solved).map_err(err)?;
            }
            (_, Part2Outcome::Random { response, .. }) => {
                if let Some(s) = &response.stress {
                    by_material::random_stress(r, &setup, s, spectral_fatigue.as_deref()).map_err(err)?;
                }
            }
            _ => {}
        }
    }
    if own.is_some() {
        setup.stress_error = own;
    }
    Ok(Part2Run {
        setup,
        outcome,
        report,
        written: Vec::new(),
        spectral_fatigue,
    })
}

/// The largest displacement magnitude and its node.
fn largest_displacement(model: &SolidModel, u: &[f64]) -> Value {
    let a = node_array(model, u);
    let (mut best, mut node) = (0.0f64, 0usize);
    for (n, v) in a.chunks(3).enumerate() {
        let m = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if m > best {
            (best, node) = (m, n);
        }
    }
    json!({"magnitude": best, "node": node})
}

/// `largest_damage` of the report of `[fatigue]`: the result at node `p`.
fn damage_entry(mesh: &SolidMesh, field: &FatigueField, p: usize) -> Value {
    let x = &field.points[p];
    let life = if x.life.is_finite() {
        json!(x.life)
    } else {
        json!("infinite")
    };
    json!({"node": p, "position": mesh.nodes()[p], "amplitude": x.amplitude, "mean": x.mean,
           "equivalent_amplitude": x.equivalent_amplitude, "life": life,
           "damage_per_cycle": x.damage_per_cycle, "damage_rate": field.damage_rate(p),
           "safety_factor": x.safety_factor})
}

fn part2_report(setup: &SolidSetup, analysis: &Part2Analysis, outcome: &Part2Outcome) -> Value {
    let model = &setup.model;
    let mesh = model.mesh();
    let mut r = Map::new();
    r.insert("format".into(), json!(REPORT_FORMAT));
    r.insert("title".into(), json!(setup.title));
    r.insert(
        "mesh".into(),
        json!({"nodes": mesh.nodes().len(), "elements": mesh.n_elements()}),
    );
    surface_force::add_to_report(&mut r, setup);
    by_material::add_to_report(&mut r, setup);
    shell_sections::add_to_report(&mut r, setup);
    mesh_order::add_to_report(&mut r, setup);
    r.insert("unknowns".into(), json!(model.dof_map().n_equations()));
    match outcome {
        Part2Outcome::TimeStepping(h) => {
            r.insert("analysis".into(), json!("time_stepping"));
            let steps: Vec<Value> = h
                .steps
                .iter()
                .map(|s| {
                    json!({"time": s.time, "halvings": s.halvings, "substeps": s.substeps, "iterations": s.iterations,
                           "max_creep_increment": s.max_creep_increment,
                           "displacement": largest_displacement(model, &s.u)})
                })
                .collect();
            r.insert("steps".into(), json!(steps));
        }
        Part2Outcome::Fatigue {
            field,
            places,
            deciding,
            ..
        } => {
            r.insert("analysis".into(), json!("fatigue"));
            r.insert("frequency_hz".into(), json!(field.frequency_hz));
            if let Some(p) = field.largest_damage() {
                r.insert("largest_damage".into(), damage_entry(mesh, field, p));
            }
            places.add_to_report(&mut r, model, &setup.material_names, deciding, |_| true);
        }
        Part2Outcome::FatigueStates {
            states,
            result,
            yield_safety,
            both,
            damage,
            places,
            deciding,
        } => {
            temperature::add_to_report(&mut r, setup);
            let heats = damage::heats(states.iter().map(|s| (&s.loads[..], s.field.as_ref())));
            let hot = analysis.hot(model, places, heats).ok().flatten();
            let hot = match (&hot, analysis) {
                (Some(h), Part2Analysis::FatigueStates { spec, .. }) => Some((h, spec)),
                _ => None,
            };
            fatigue_states::report(
                &mut r,
                (model, &setup.flat_faces),
                states,
                (result, deciding),
                hot,
                yield_safety,
                both.as_ref(),
            );
            let numbers = |entry: usize| !hot.is_some_and(|(h, _)| !h.uses_numbers(entry));
            places.add_to_report(&mut r, model, &setup.material_names, deciding, numbers);
            states_contact::add_to_report(&mut r, setup);
            if let (Some(result), Part2Analysis::FatigueStates { damage: Some(d), .. }) = (damage, analysis) {
                let material = |place: usize| places.material(model, &setup.material_names, place);
                if let Some(v) = result.entry(d, mesh, states, hot.is_some(), material) {
                    r.insert("damage".into(), v);
                }
            }
        }
        Part2Outcome::Coriolis { speeds, .. } => {
            r.insert("analysis".into(), json!("rotating_split"));
            if let Part2Analysis::Coriolis { axis, origin, .. } = analysis {
                r.insert("axis".into(), json!(axis));
                r.insert("origin".into(), json!(origin));
            }
            let per: Vec<Value> = speeds
                .iter()
                .map(|s| {
                    let modes: Vec<Value> = s
                        .modes
                        .iter()
                        .map(|m| {
                            json!({"frequency": m.frequency, "omega": m.omega, "growth": m.growth, "whirl": m.whirl,
                                   "direction": format!("{:?}", m.direction)})
                        })
                        .collect();
                    json!({"speed": s.speed, "basis": s.basis.map(|b| format!("{b:?}")),
                           "stability": s.stability.map(|b| format!("{b:?}")),
                           "loss": s.loss.as_ref().map(|b| format!("{b:?}")), "modes": modes})
                })
                .collect();
            r.insert("speeds".into(), json!(per));
        }
        Part2Outcome::SectorCoriolis { campbell } => {
            r.insert("analysis".into(), json!("rotating_sector_split"));
            if let Part2Analysis::Coriolis { axis, origin, .. } = analysis {
                r.insert("axis".into(), json!(axis));
                r.insert("origin".into(), json!(origin));
            }
            r.insert("sectors".into(), json!(campbell.sectors));
            r.insert("harmonics".into(), json!(campbell.harmonics));
            r.insert("multiplicities".into(), json!(campbell.multiplicities));
            let families: Vec<Value> = campbell
                .harmonics
                .iter()
                .zip(&campbell.multiplicities)
                .zip(&campbell.families)
                .map(|((k, m), f)| {
                    let per: Vec<Value> = f
                        .speeds
                        .iter()
                        .map(|s| {
                            json!({"speed": s.speed, "basis": s.basis.map(|b| format!("{b:?}")),
                                   "stability": s.stability.map(|b| format!("{b:?}")),
                                   "loss": s.loss.as_ref().map(|b| format!("{b:?}"))})
                        })
                        .collect();
                    json!({"harmonic": k, "multiplicity": m, "unstable": f.unstable(), "speeds": per})
                })
                .collect();
            r.insert("families".into(), json!(families));
        }
        Part2Outcome::Random { frequencies, response } => {
            r.insert("analysis".into(), json!("random_vibration"));
            r.insert("frequencies".into(), json!(frequencies));
            if let Part2Analysis::Random { outputs, .. } = analysis {
                let per: Vec<Value> = outputs
                    .iter()
                    .zip(&response.moments)
                    .map(|((n, c), m)| {
                        json!({"node": n, "component": c, "m0": m.m0, "rms": m.rms(),
                               "zero_crossing_rate": m.zero_crossing_rate().ok()})
                    })
                    .collect();
                // ADR 1306: not `outputs`, which `write_report_any` sets to the map of the written files
                r.insert("response".into(), json!(per));
            }
            if let Some(s) = &response.stress {
                let (mut best, mut point) = (0.0f64, 0usize);
                for p in 0..s.covariance.len() {
                    let v = s.rms_von_mises(p);
                    if v > best {
                        (best, point) = (v, p);
                    }
                }
                r.insert(
                    "stress".into(),
                    json!({"rms_von_mises": best, "point": point, "position": s.positions.get(point)}),
                );
            }
        }
    }
    Value::Object(r)
}

/// The `.vtu` text of a run of ADR 0872: `displacement` of the last step end (time stepping); `mean_displacement`, `re_1`,
/// `im_1` (fatigue; with `fatigue.fields` then `life`, `damage_rate`, `safety_factor`), or with `[fatigue.states]`
/// `displacement_<state>` (with the fields then also `state_1`, `state_2`); `None` for the other analyses.
pub fn part2_vtu_string(run: &Part2Run) -> Option<rcfd_core::Result<String>> {
    let model = &run.setup.model;
    // F-1657 (ADR 1739 D7)
    let errors = || -> Vec<(&'static str, Vec<f64>)> {
        let of = run.setup.stress_error.iter().flat_map(|s| s.arrays());
        of.map(|(name, v)| (name, v.clone())).collect()
    };
    match &run.outcome {
        Part2Outcome::TimeStepping(h) => {
            let last = h.steps.last()?;
            Some(point_arrays_vtu(
                model,
                &["displacement".to_string()],
                &[node_array(model, &last.u)],
            ))
        }
        Part2Outcome::Fatigue {
            mean, response, field, ..
        } => {
            let mut scalars = match &run.setup.time_random {
                Some(Part2Analysis::Fatigue { fields: true, .. }) => fatigue_fields::arrays(field),
                _ => Vec::new(),
            };
            scalars.extend(errors());
            Some(point_arrays_scalars_vtu(
                model,
                &["mean_displacement".to_string(), "re_1".to_string(), "im_1".to_string()],
                &[
                    node_array(model, mean.displacement_values()),
                    node_array(model, &response.re),
                    node_array(model, &response.im),
                ],
                &scalars,
            ))
        }
        Part2Outcome::FatigueStates {
            states,
            result,
            yield_safety,
            both,
            damage,
            ..
        } => {
            let (fields, blocks) = match &run.setup.time_random {
                Some(Part2Analysis::FatigueStates { fields, damage, .. }) => (*fields, damage.as_ref()),
                _ => (false, None),
            };
            let field = rcfd_fem::thermal::temperature_field(model).ok().flatten().map(|f| f.0);
            let mut more = states_contact::arrays(&run.setup, states);
            if let (true, Some(result), Some(d)) = (fields, damage, blocks) {
                more.extend(result.arrays(d));
            }
            more.extend(errors().into_iter().map(|(name, v)| (name.to_string(), v)));
            Some(fatigue_states::vtu(
                model,
                states,
                result,
                fields,
                (yield_safety, both.as_ref()),
                field,
                &more,
            ))
        }
        _ => None,
    }
}

/// Writes the files of a run of ADR 0872 into the folder of `out`: the `.vtu` or the split Campbell table, then the report.
fn write_part2(mut run: Part2Run, out: &mut Output) -> Result<Part2Run, Vec<Diagnostic>> {
    let t = run.setup.text.clone();
    let mut outputs = Map::new();
    if !run.setup.vtu.is_empty() {
        if let Some(text) = part2_vtu_string(&run) {
            let text = text
                .and_then(|text| with_labels(&run.setup, text))
                .map_err(|e| vec![diag(&t, "output.vtu", e.to_string())])?;
            let p = out.path(&run.setup.vtu);
            out.write(&p, &text, &t, "output.vtu")?;
            outputs.insert("vtu".into(), json!(p.to_string_lossy()));
            run.written.push(p);
        }
    }
    if let (Part2Outcome::Coriolis { campbell: Some(c), .. }, Some(Part2Analysis::Coriolis { table, .. })) =
        (&run.outcome, &run.setup.time_random)
    {
        let p = out.path(table);
        out.write(&p, &c.to_csv(), &t, "rotating.table")?;
        outputs.insert("table".into(), json!(p.to_string_lossy()));
        run.written.push(p);
    }
    if let (Part2Outcome::SectorCoriolis { campbell }, Some(Part2Analysis::Coriolis { table, .. })) =
        (&run.outcome, &run.setup.time_random)
    {
        if !table.is_empty() {
            let p = out.path(table);
            out.write(&p, &sector_split_csv(campbell), &t, "rotating.table")?;
            outputs.insert("table".into(), json!(p.to_string_lossy()));
            run.written.push(p);
        }
    }
    if let Part2Outcome::Coriolis { speeds, .. } = &run.outcome {
        let modes = mode_stress::Modes::Split(speeds);
        mode_stress::write(&run.setup, &modes, &mut run.report, &mut outputs, &mut run.written, out)?;
    }
    for (key, name, text) in random_keys::tables(&run) {
        let p = out.path(&name);
        out.write(&p, &text, &t, &format!("random_vibration.{key}"))?;
        outputs.insert(key.into(), json!(p.to_string_lossy()));
        run.written.push(p);
    }
    if let (Some(points), Some(Part2Analysis::Random { fatigue: Some(f), .. })) =
        (&run.spectral_fatigue, &run.setup.time_random)
    {
        let p = out.path(&f.table);
        out.write(&p, &random_fatigue::csv(points), &t, "fatigue.table")?;
        outputs.insert("fatigue_table".into(), json!(p.to_string_lossy()));
        run.written.push(p);
    }
    let name = run.setup.report.clone();
    write_report_any(&mut run.report, outputs, &name, out, &t, &mut run.written)?;
    Ok(run)
}

/// ADR 0920 D5: the family tables of a sector one after another, each the lines of [`SplitCampbell::to_csv`] with a first
/// column, `harmonic` on the family's header line and the index on its rows.
fn sector_split_csv(t: &SectorSplitCampbell) -> String {
    let mut s = String::new();
    for (k, f) in t.harmonics.iter().zip(&t.families) {
        for (j, line) in f.to_csv().lines().enumerate() {
            if j == 0 {
                s.push_str("harmonic,");
            } else {
                s.push_str(&k.to_string());
                s.push(',');
            }
            s.push_str(line);
            s.push('\n');
        }
    }
    s
}
