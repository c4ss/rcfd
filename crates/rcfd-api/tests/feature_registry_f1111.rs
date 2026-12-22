//! ADR 1266, F-1111: mesh motion, interfaces and coupling in the feature registry (group 3) and overset. Their
//! requirements and conflicts, taken from the checks the code makes today, against those checks on seeded cases (Z2) and
//! on every seed of the feature (Z2b); the entries (Z1); the inventory's case files at each feature's default and without
//! a violation (Z3a, Z3b); a probe turned on and off in each TOML case file (Z4); the mesh property of each feature (Z5);
//! the attachments of a sliding case (V1); negative controls (N1). Each test prints its numbers and `met` or `MISSED`
//! before its one assertion.

use rcfd_api::case::{Case, Diagnostic};
use rcfd_api::features::{
    switch_restore, switch_set, table_switch_restore, table_switch_set, Condition, Feature, FeatureRegistry, Off,
    BUILTIN_REGISTRY,
};
use rcfd_core::settings::SettingsTree;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const GROUP: &str = "F-1111";
/// The two lists and their numbers of conditions.
const LISTS: [(&str, usize); 2] = [("conditions_f1111", 125), ("conditions_f1111_overset", 10)];

/// The base case of each feature: (feature, settings).
const BASES: &[(&str, &str)] = &[
    (
        "dynamic_mesh",
        r#"{"dynamic_mesh": {"enabled": true, "moving_patches": ["w"]}, "solver": {"algorithm": "pimple"}}"#,
    ),
    (
        "six_dof",
        r#"{"dynamic_mesh": {"enabled": true, "moving_patches": ["w"], "motion": "six_dof", "six_dof": {"mass": 1.0, "inertia": [1.0, 1.0, 1.0]}}, "solver": {"algorithm": "pimple"}}"#,
    ),
    (
        "mesh_smoothing",
        r#"{"dynamic_mesh": {"enabled": true, "moving_patches": ["w"], "deformation": "smoothing"}, "solver": {"algorithm": "pimple"}}"#,
    ),
    (
        "layering",
        r#"{"mesh": {"generator": "box_3d", "nx": 4}, "dynamic_mesh": {"enabled": true, "moving_patches": ["xmax"], "deformation": "layering"}, "solver": {"algorithm": "compressible"}}"#,
    ),
    (
        "remeshing",
        r#"{"mesh": {"generator": "box_3d", "nx": 4}, "dynamic_mesh": {"enabled": true, "moving_patches": ["xmax"], "deformation": "remeshing", "remeshing": {"h0": 0.1}}, "solver": {"algorithm": "compressible"}}"#,
    ),
    (
        "sliding",
        r#"{"mesh": {"generator": "annulus_3d_cylindrical_interface", "sliding": {"angular_velocity": 1.0}}, "solver": {"algorithm": "pimple"}}"#,
    ),
    (
        "overset",
        r#"{"mesh": {"generator": "box_2d", "overset": {}}, "solver": {"algorithm": "piso"}}"#,
    ),
    (
        "mixing_plane",
        r#"{"mixing_plane": {"enabled": true, "upstream_patch": "u", "downstream_patch": "d", "bands": 2}, "solver": {"algorithm": "simple"}}"#,
    ),
    (
        "periodic_x",
        r#"{"mesh": {"generator": "box_2d", "nx": 4, "ny": 4, "periodic_x": true}}"#,
    ),
    (
        "periodic_y",
        r#"{"mesh": {"generator": "box_2d", "nx": 4, "ny": 4, "periodic_y": true}}"#,
    ),
    (
        "periodic_z",
        r#"{"mesh": {"generator": "pipe_sweep", "nx": 4, "ny": 4, "nz": 2, "periodic_z": true}}"#,
    ),
    (
        "periodic_pairs",
        r#"{"mesh": {"source": "file", "periodic_pairs": {"p": {"a": "a", "b": "b", "axis": [0.0, 0.0, 1.0], "angle": 40.0}}}}"#,
    ),
    (
        "interface_pairs",
        r#"{"mesh": {"source": "file", "interfaces": {"i": {"rotor_zone": "r", "rotor_patch": "a", "stator_patch": "b", "axis": [0.0, 0.0, 1.0]}}}}"#,
    ),
    (
        "adaptation",
        r#"{"mesh": {"generator": "cavity_2d", "adapt": {}}, "solver": {"algorithm": "simplec"}}"#,
    ),
    ("cosim", r#"{"cosim": {"patch": "w"}, "solver": {"algorithm": "piso"}}"#),
];

/// The seeds: (id, feature, change that fires, change that holds, diagnostic path, text of the message). A change is
/// merged into the feature's base case; `null` removes a key.
type Row = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);
const SEEDS: &[Row] = &[
    (
        "dm_alg",
        "dynamic_mesh",
        r#"{"solver": {"algorithm": "simplec"}}"#,
        r#"{"solver": {"algorithm": "piso"}}"#,
        "dynamic_mesh.enabled",
        r#"together with solver.algorithm other than piso / pimple"#,
    ),
    (
        "dm_time_scheme",
        "dynamic_mesh",
        r#"{"solver": {"time_scheme": "bdf2"}}"#,
        r#"{"solver": {"algorithm": "compressible", "time_scheme": "bdf2"}}"#,
        "dynamic_mesh.enabled",
        r#"together with solver.time_scheme other than euler"#,
    ),
    (
        "dm_turbulence",
        "dynamic_mesh",
        r#"{"turbulence": {"model": "k_omega_sst"}}"#,
        r#"{"solver": {"algorithm": "compressible"}, "turbulence": {"model": "k_omega_sst"}}"#,
        "dynamic_mesh.enabled",
        r#"together with a turbulence model"#,
    ),
    (
        "dm_energy",
        "dynamic_mesh",
        r#"{"energy": {"enabled": true}}"#,
        r#"{"solver": {"algorithm": "compressible"}, "energy": {"enabled": true}}"#,
        "dynamic_mesh.enabled",
        r#"together with the energy equation"#,
    ),
    (
        "dm_time_step",
        "dynamic_mesh",
        r#"{"dynamic_mesh": {"compressible": {"time_step": "mesh_speed"}}}"#,
        r#"{"solver": {"algorithm": "compressible"}, "dynamic_mesh": {"compressible": {"time_step": "mesh_speed"}}}"#,
        "dynamic_mesh.compressible.time_step",
        r#"the mesh-speed step is the explicit step of the compressible solver"#,
    ),
    (
        "dm_statistics",
        "dynamic_mesh",
        r#"{"statistics": {"enabled": true}}"#,
        r#"{}"#,
        "dynamic_mesh.enabled",
        r#"together with statistics"#,
    ),
    (
        "dm_scalars",
        "dynamic_mesh",
        r#"{"species": {"s": {}}}"#,
        r#"{}"#,
        "dynamic_mesh.enabled",
        r#"together with passive scalars / species"#,
    ),
    (
        "dm_particles",
        "dynamic_mesh",
        r#"{"particles": {"enabled": true}}"#,
        r#"{}"#,
        "dynamic_mesh.enabled",
        r#"together with particles"#,
    ),
    (
        "dm_sources",
        "dynamic_mesh",
        r#"{"sources": {"s": {"type": "porous"}}}"#,
        r#"{}"#,
        "dynamic_mesh.enabled",
        r#"together with momentum sources"#,
    ),
    (
        "dm_rheology",
        "dynamic_mesh",
        r#"{"rheology": {"model": "power_law"}}"#,
        r#"{}"#,
        "dynamic_mesh.enabled",
        r#"together with a rheology model"#,
    ),
    (
        "dm_restart",
        "dynamic_mesh",
        r#"{"restart": {"from": "r"}}"#,
        r#"{}"#,
        "dynamic_mesh.enabled",
        r#"together with restart"#,
    ),
    (
        "dm_steady",
        "dynamic_mesh",
        r#"{"solver": {"algorithm": "compressible"}, "compressible": {"mode": "steady"}}"#,
        r#"{"compressible": {"mode": "steady"}}"#,
        "dynamic_mesh.enabled",
        r#"a moving mesh needs compressible.mode"#,
    ),
    (
        "dm_rest_compressible",
        "dynamic_mesh",
        r#"{"solver": {"algorithm": "compressible"}, "dynamic_mesh": {"rest_patches": ["r"]}}"#,
        r#"{"dynamic_mesh": {"rest_patches": ["r"]}}"#,
        "dynamic_mesh.rest_patches",
        r#"walls at rest belong to piso / pimple"#,
    ),
    (
        "dm_follow_compressible",
        "dynamic_mesh",
        r#"{"solver": {"algorithm": "compressible"}, "dynamic_mesh": {"follow_patches": ["r"]}}"#,
        r#"{"dynamic_mesh": {"follow_patches": ["r"]}}"#,
        "dynamic_mesh.follow_patches",
        r#"following patches belong to piso / pimple"#,
    ),
    (
        "dm_force_reports",
        "dynamic_mesh",
        r#"{"solver": {"algorithm": "compressible"}, "dynamic_mesh": {"force_reports": {}}}"#,
        r#"{"solver": {"algorithm": "compressible"}}"#,
        "dynamic_mesh.force_reports.wall_pressure",
        r#"the compressible solver has no following or resting walls and no force reports"#,
    ),
    (
        "sd_compressible",
        "six_dof",
        r#"{"solver": {"algorithm": "compressible"}}"#,
        r#"{"solver": {"algorithm": "compressible"}, "dynamic_mesh": {"enabled": false}}"#,
        "dynamic_mesh.motion",
        r#"six-degree-of-freedom motion is not available with the compressible solver"#,
    ),
    (
        "sd_strong_rest",
        "six_dof",
        r#"{"dynamic_mesh": {"rest_patches": ["r"], "six_dof": {"coupling": {"scheme": "strong"}}}}"#,
        r#"{"dynamic_mesh": {"rest_patches": ["r"], "six_dof": {"coupling": {"scheme": "loose"}}}}"#,
        "dynamic_mesh.six_dof.coupling.scheme",
        r#"the strong coupling sets the following walls only"#,
    ),
    (
        "sm_rest",
        "mesh_smoothing",
        r#"{"dynamic_mesh": {"rest_patches": ["r"]}}"#,
        r#"{"solver": {"algorithm": "compressible"}, "dynamic_mesh": {"rest_patches": ["r"]}}"#,
        "dynamic_mesh.rest_patches",
        r#"walls at rest are available with deformation"#,
    ),
    (
        "ly_alg",
        "layering",
        r#"{"solver": {"algorithm": "simplec"}}"#,
        r#"{"solver": {"algorithm": "piso"}, "mesh": {"box_3d": {"section": "rectangles"}}}"#,
        "dynamic_mesh.deformation",
        r#"layering is available with solver.algorithm"#,
    ),
    (
        "ly_section",
        "layering",
        r#"{"solver": {"algorithm": "pimple"}}"#,
        r#"{"solver": {"algorithm": "pimple"}, "mesh": {"box_3d": {"section": "triangles"}}}"#,
        "dynamic_mesh.deformation",
        r#"needs the extruded layer stack"#,
    ),
    (
        "ly_six_dof",
        "layering",
        r#"{"solver": {"algorithm": "pimple"}, "dynamic_mesh": {"motion": "six_dof"}}"#,
        r#"{"dynamic_mesh": {"motion": "six_dof"}}"#,
        "dynamic_mesh.motion",
        r#"layering moves the piston by displacement_expression_x"#,
    ),
    (
        "ly_file",
        "layering",
        r#"{"mesh": {"source": "file"}}"#,
        r#"{"mesh": {"source": "file"}, "dynamic_mesh": {"enabled": false}}"#,
        "mesh.source",
        r#"layering needs the generated mesh"#,
    ),
    (
        "ly_generator",
        "layering",
        r#"{"mesh": {"generator": "box_2d"}}"#,
        r#"{"mesh": {"generator": "box_2d", "source": "file"}}"#,
        "mesh.generator",
        r#"layering needs mesh.generator"#,
    ),
    (
        "ly_moving",
        "layering",
        r#"{"dynamic_mesh": {"moving_patches": ["xmin"]}}"#,
        r#"{"dynamic_mesh": {"moving_patches": []}}"#,
        "dynamic_mesh.moving_patches",
        r#"layering moves one piston"#,
    ),
    (
        "ly_direction_y",
        "layering",
        r#"{"dynamic_mesh": {"displacement_expression_y": "t"}}"#,
        r#"{}"#,
        "dynamic_mesh.displacement_expression_y",
        r#"layering moves the piston along x only"#,
    ),
    (
        "ly_direction_z",
        "layering",
        r#"{"dynamic_mesh": {"displacement_expression_z": "t"}}"#,
        r#"{"dynamic_mesh": {"displacement_expression_y": "t"}}"#,
        "dynamic_mesh.displacement_expression_z",
        r#"layering moves the piston along x only"#,
    ),
    (
        "ly_rotation",
        "layering",
        r#"{"dynamic_mesh": {"rotation_angle_expression": "t"}}"#,
        r#"{}"#,
        "dynamic_mesh.rotation_angle_expression",
        r#"layering moves the piston along x only"#,
    ),
    (
        "ly_fixed",
        "layering",
        r#"{"dynamic_mesh": {"fixed_patches": ["xmin"]}}"#,
        r#"{}"#,
        "dynamic_mesh.fixed_patches",
        r#"fixed_patches belongs to deformation"#,
    ),
    (
        "ly_transform",
        "layering",
        r#"{"mesh": {"transform": {"rotate_z_deg": 10.0}}}"#,
        r#"{"mesh": {"transform": {"rotate_z_deg": 360.0}}}"#,
        "mesh.transform.rotate_z_deg",
        r#"layering stacks the layers along x"#,
    ),
    (
        "ly_layers",
        "layering",
        r#"{"mesh": {"nx": 1}}"#,
        r#"{"mesh": {"nx": 2}}"#,
        "mesh.nx",
        r#"layering needs at least 2 layers"#,
    ),
    (
        "ly_rest",
        "layering",
        r#"{"solver": {"algorithm": "pimple"}, "dynamic_mesh": {"rest_patches": ["r"]}}"#,
        r#"{"dynamic_mesh": {"rest_patches": ["r"]}}"#,
        "dynamic_mesh.rest_patches",
        r#"walls at rest are available with deformation"#,
    ),
    (
        "ly_force_reports",
        "layering",
        r#"{"dynamic_mesh": {"force_reports": {}}}"#,
        r#"{"dynamic_mesh": {"force_reports": {"wall_pressure": "boundary_value"}}}"#,
        "dynamic_mesh.force_reports.wall_pressure",
        r#"the layered piston keeps no wall pressure gradient"#,
    ),
    (
        "rm_table",
        "remeshing",
        r#"{"dynamic_mesh": {"remeshing": null}}"#,
        r#"{}"#,
        "dynamic_mesh.remeshing",
        r#"remeshing needs the table"#,
    ),
    (
        "rm_alg",
        "remeshing",
        r#"{"solver": {"algorithm": "pimple"}}"#,
        r#"{"solver": {"algorithm": "pimple"}, "dynamic_mesh": {"enabled": false}}"#,
        "dynamic_mesh.deformation",
        r#"remeshing is available with solver.algorithm"#,
    ),
    (
        "rm_file",
        "remeshing",
        r#"{"mesh": {"source": "file"}}"#,
        r#"{"mesh": {"source": "file"}, "dynamic_mesh": {"enabled": false}}"#,
        "mesh.source",
        r#"remeshing needs the generated mesh"#,
    ),
    (
        "rm_generator",
        "remeshing",
        r#"{"mesh": {"generator": "box_2d"}}"#,
        r#"{"mesh": {"generator": "box_2d", "source": "file"}}"#,
        "mesh.generator",
        r#"remeshing needs mesh.generator"#,
    ),
    (
        "rm_moving",
        "remeshing",
        r#"{"dynamic_mesh": {"moving_patches": ["xmin"]}}"#,
        r#"{"dynamic_mesh": {"moving_patches": []}}"#,
        "dynamic_mesh.moving_patches",
        r#"remeshing moves one piston"#,
    ),
    (
        "rm_direction_y",
        "remeshing",
        r#"{"dynamic_mesh": {"displacement_expression_y": "t"}}"#,
        r#"{}"#,
        "dynamic_mesh.displacement_expression_y",
        r#"remeshing moves the piston along x only"#,
    ),
    (
        "rm_direction_z",
        "remeshing",
        r#"{"dynamic_mesh": {"displacement_expression_z": "t"}}"#,
        r#"{"dynamic_mesh": {"displacement_expression_y": "t"}}"#,
        "dynamic_mesh.displacement_expression_z",
        r#"remeshing moves the piston along x only"#,
    ),
    (
        "rm_rotation",
        "remeshing",
        r#"{"dynamic_mesh": {"rotation_angle_expression": "t"}}"#,
        r#"{}"#,
        "dynamic_mesh.rotation_angle_expression",
        r#"remeshing moves the piston along x only"#,
    ),
    (
        "rm_fixed",
        "remeshing",
        r#"{"dynamic_mesh": {"fixed_patches": ["xmin"]}}"#,
        r#"{}"#,
        "dynamic_mesh.fixed_patches",
        r#"fixed_patches belongs to deformation"#,
    ),
    (
        "rm_transform",
        "remeshing",
        r#"{"mesh": {"transform": {"rotate_z_deg": 10.0}}}"#,
        r#"{"mesh": {"transform": {"rotate_z_deg": 360.0}}}"#,
        "mesh.transform.rotate_z_deg",
        r#"remeshing keeps the sides of the box on axis-aligned planes"#,
    ),
    (
        "rm_section",
        "remeshing",
        r#"{"mesh": {"box_3d": {"section": "rectangles"}}}"#,
        r#"{"mesh": {"box_3d": {"section": "box"}}}"#,
        "mesh.box_3d.section",
        r#"remeshing builds its own tetrahedral mesh"#,
    ),
    (
        "rm_rest",
        "remeshing",
        r#"{"solver": {"algorithm": "pimple"}, "dynamic_mesh": {"rest_patches": ["r"]}}"#,
        r#"{"dynamic_mesh": {"rest_patches": ["r"]}}"#,
        "dynamic_mesh.rest_patches",
        r#"walls at rest are available with deformation"#,
    ),
    (
        "sl_file",
        "sliding",
        r#"{"mesh": {"source": "file"}}"#,
        r#"{"mesh": {"source": "file", "interfaces": {"i": {"rotor_zone": "rotor"}}, "sliding": {"interface": "i"}}}"#,
        "mesh.source",
        r#"a mesh file is not available with [mesh.sliding]"#,
    ),
    (
        "sl_generator",
        "sliding",
        r#"{"mesh": {"generator": "annulus_3d"}}"#,
        r#"{"mesh": {"generator": "annulus_3d_sector_cylindrical_interface"}}"#,
        "mesh.generator",
        r#"is not available with [mesh.sliding]"#,
    ),
    (
        "sl_interface_name",
        "sliding",
        r#"{"mesh": {"source": "file", "sliding": {"interface": "k"}}}"#,
        r#"{"mesh": {"source": "file", "interfaces": {"i": {"rotor_zone": "rotor"}}, "sliding": {"interface": "i"}}}"#,
        "mesh.sliding.interface",
        r#"no interface pair"#,
    ),
    (
        "sl_one_interface",
        "sliding",
        r#"{"mesh": {"source": "file", "interfaces": {"i": {"rotor_zone": "rotor"}, "j": {"rotor_zone": "r2"}}, "sliding": {"interface": "i"}}}"#,
        r#"{"mesh": {"source": "file", "interfaces": {"i": {"rotor_zone": "rotor"}}, "sliding": {"interface": "i"}}}"#,
        "mesh.interfaces",
        r#"turns one interface pair"#,
    ),
    (
        "sl_generator_pair",
        "sliding",
        r#"{"mesh": {"sliding": {"interface": "i"}}}"#,
        r#"{"mesh": {"sliding": {"interface": "rotor"}}}"#,
        "mesh.sliding.interface",
        r#"provides one interface pair"#,
    ),
    (
        "sl_alg",
        "sliding",
        r#"{"solver": {"algorithm": "simplec"}}"#,
        r#"{"solver": {"algorithm": "piso"}}"#,
        "solver.algorithm",
        r#"is not available with [mesh.sliding]"#,
    ),
    (
        "sl_time_scheme",
        "sliding",
        r#"{"solver": {"time_scheme": "bdf2_bounded"}}"#,
        r#"{}"#,
        "solver.time_scheme",
        r#"is not available with [mesh.sliding]"#,
    ),
    (
        "sl_dynamic_mesh",
        "sliding",
        r#"{"dynamic_mesh": {"enabled": true}}"#,
        r#"{}"#,
        "dynamic_mesh.enabled",
        r#"a dynamic mesh is not available with [mesh.sliding]"#,
    ),
    (
        "sl_fractional_step",
        "sliding",
        r#"{"solver": {"time_advance": "fractional_step"}}"#,
        r#"{}"#,
        "solver.time_advance",
        r#"the fractional step is not available with [mesh.sliding]"#,
    ),
    (
        "sl_sector_forwards",
        "sliding",
        r#"{"mesh": {"generator": "annulus_3d_sector_cylindrical_interface", "sliding": {"angular_velocity": -1.0}}}"#,
        r#"{"mesh": {"sliding": {"angular_velocity": -1.0}}}"#,
        "mesh.sliding.angular_velocity",
        r#"turns forwards only"#,
    ),
    (
        "sl_motion_name",
        "sliding",
        r#"{"mesh": {"sliding": {"motion": "k"}}, "motions": {"m": {"kind": "prescribed", "region": "rotor", "axis": [0.0, 0.0, 1.0]}}}"#,
        r#"{"mesh": {"sliding": {"motion": "m", "angular_velocity": 0.0}}, "motions": {"m": {"kind": "prescribed", "region": "rotor", "axis": [0.0, 0.0, 1.0]}}}"#,
        "mesh.sliding.motion",
        r#"no motion '"#,
    ),
    (
        "sl_motion_speed",
        "sliding",
        r#"{"mesh": {"sliding": {"motion": "m"}}, "motions": {"m": {"kind": "prescribed", "region": "rotor", "axis": [0.0, 0.0, 1.0]}}}"#,
        r#"{"mesh": {"sliding": {"motion": "m", "angular_velocity": 0.0}}, "motions": {"m": {"kind": "prescribed", "region": "rotor", "axis": [0.0, 0.0, 1.0]}}}"#,
        "mesh.sliding.motion",
        r#"takes angular_velocity or motion, not both"#,
    ),
    (
        "sl_coincidences",
        "sliding",
        r#"{"mesh": {"sliding": {"coincidences": {}}}}"#,
        r#"{"mesh": {"generator": "annulus_3d_sector_cylindrical_interface", "sliding": {"coincidences": {}}}}"#,
        "mesh.sliding.coincidences",
        r#"[mesh.sliding.coincidences] is for"#,
    ),
    (
        "sl_radial_inlet",
        "sliding",
        r#"{"mesh": {"source": "file", "interfaces": {"i": {"rotor_zone": "rotor"}}, "sliding": {"interface": "i", "radial_inlet": {}}}}"#,
        r#"{"mesh": {"sliding": {"radial_inlet": {}}}}"#,
        "mesh.sliding.radial_inlet",
        r#"[mesh.sliding.radial_inlet] is for"#,
    ),
    (
        "sl_pressure",
        "sliding",
        r#"{"mesh": {"generator": "annulus_3d_sector_cylindrical_interface", "sliding": {"pressure": {}}}}"#,
        r#"{"mesh": {"source": "file", "interfaces": {"i": {"rotor_zone": "rotor"}}, "sliding": {"interface": "i", "pressure": {}}}}"#,
        "mesh.sliding.pressure",
        r#"[mesh.sliding.pressure] is for"#,
    ),
    (
        "sl_planar",
        "sliding",
        r#"{"mesh": {"sliding": {"planar": {}}}}"#,
        r#"{"mesh": {"generator": "box_2d", "periodic_x": true, "sliding": {"planar": {}, "angular_velocity": 0.0}}}"#,
        "mesh.sliding.planar",
        r#"[mesh.sliding.planar] is for"#,
    ),
    (
        "sl_planar_periodic_x",
        "sliding",
        r#"{"mesh": {"generator": "box_2d", "periodic_x": false, "sliding": {"angular_velocity": 0.0}}}"#,
        r#"{"mesh": {"generator": "box_2d", "periodic_x": true, "sliding": {"angular_velocity": 0.0}}}"#,
        "mesh.periodic_x",
        r#"needs periodic_x = true"#,
    ),
    (
        "sl_planar_periodic_y",
        "sliding",
        r#"{"mesh": {"generator": "box_2d", "periodic_x": true, "sliding": {"angular_velocity": 0.0}, "periodic_y": true}}"#,
        r#"{"mesh": {"generator": "box_2d", "periodic_x": true, "sliding": {"angular_velocity": 0.0}}}"#,
        "mesh.periodic_y",
        r#"needs periodic_y = false"#,
    ),
    (
        "sl_planar_grading",
        "sliding",
        r#"{"mesh": {"generator": "box_2d", "periodic_x": true, "sliding": {"angular_velocity": 0.0}, "grading": 2.0}}"#,
        r#"{"mesh": {"generator": "box_2d", "periodic_x": true, "sliding": {"angular_velocity": 0.0}}}"#,
        "mesh.grading",
        r#"has uniform cells: grading must be 1"#,
    ),
    (
        "sl_planar_wall_layers",
        "sliding",
        r#"{"mesh": {"generator": "box_2d", "periodic_x": true, "sliding": {"angular_velocity": 0.0}, "wall_layers": 2}}"#,
        r#"{"mesh": {"generator": "box_2d", "periodic_x": true, "sliding": {"angular_velocity": 0.0}}}"#,
        "mesh.wall_layers",
        r#"has uniform cells: no wall layers"#,
    ),
    (
        "sl_planar_speed",
        "sliding",
        r#"{"mesh": {"generator": "box_2d", "periodic_x": true, "sliding": {"angular_velocity": 1.0}}}"#,
        r#"{"mesh": {"generator": "box_2d", "periodic_x": true, "sliding": {"angular_velocity": 0.0}}}"#,
        "mesh.sliding.angular_velocity",
        r#"angular_velocity must be 0"#,
    ),
    (
        "sl_planar_coincidences",
        "sliding",
        r#"{"mesh": {"generator": "box_2d", "periodic_x": true, "sliding": {"angular_velocity": 0.0, "coincidences": {}}}}"#,
        r#"{"mesh": {"generator": "box_2d", "periodic_x": true, "sliding": {"angular_velocity": 0.0}}}"#,
        "mesh.sliding.coincidences",
        r#"[mesh.sliding.coincidences] is not available for"#,
    ),
    (
        "ov_file",
        "overset",
        r#"{"mesh": {"source": "file"}}"#,
        r#"{}"#,
        "mesh.source",
        r#"a mesh file is not available with [mesh.overset]"#,
    ),
    (
        "ov_generator",
        "overset",
        r#"{"mesh": {"generator": "cavity_2d"}}"#,
        r#"{"mesh": {"generator": "cavity_2d", "source": "file"}}"#,
        "mesh.generator",
        r#"is not available with [mesh.overset]"#,
    ),
    (
        "ov_periodic_x",
        "overset",
        r#"{"mesh": {"periodic_x": true}}"#,
        r#"{}"#,
        "mesh.periodic_x",
        r#"a periodic background is not available with [mesh.overset]"#,
    ),
    (
        "ov_periodic_y",
        "overset",
        r#"{"mesh": {"periodic_y": true}}"#,
        r#"{}"#,
        "mesh.periodic_y",
        r#"a periodic background is not available with [mesh.overset]"#,
    ),
    (
        "ov_alg",
        "overset",
        r#"{"solver": {"algorithm": "pimple"}}"#,
        r#"{}"#,
        "solver.algorithm",
        r#"is not available with [mesh.overset]"#,
    ),
    (
        "ov_time_scheme",
        "overset",
        r#"{"solver": {"time_scheme": "bdf2"}}"#,
        r#"{}"#,
        "solver.time_scheme",
        r#"is not available with [mesh.overset]"#,
    ),
    (
        "ov_dynamic_mesh",
        "overset",
        r#"{"dynamic_mesh": {"enabled": true}}"#,
        r#"{}"#,
        "dynamic_mesh.enabled",
        r#"a dynamic mesh is not available with [mesh.overset]"#,
    ),
    (
        "ov_fractional_step",
        "overset",
        r#"{"solver": {"time_advance": "fractional_step"}}"#,
        r#"{}"#,
        "solver.time_advance",
        r#"the fractional step is not available with [mesh.overset]"#,
    ),
    (
        "ov_sliding",
        "overset",
        r#"{"mesh": {"sliding": {}}}"#,
        r#"{}"#,
        "mesh.sliding",
        r#"a sliding interface ([mesh.sliding]) is not available with [mesh.overset]"#,
    ),
    (
        "ov_adapt",
        "overset",
        r#"{"mesh": {"adapt": {}}}"#,
        r#"{}"#,
        "mesh.adapt",
        r#"solution-adaptive refinement ([mesh.adapt]) is not available with [mesh.overset]"#,
    ),
    (
        "mx_frozen_flow",
        "mixing_plane",
        r#"{"solver": {"frozen_flow": true}}"#,
        r#"{}"#,
        "mixing_plane.enabled",
        r#"the mixing plane needs a solved flow"#,
    ),
    (
        "px_generator",
        "periodic_x",
        r#"{"mesh": {"generator": "cavity_2d"}}"#,
        r#"{"mesh": {"generator": "cavity_2d", "source": "file", "file": "none.msh"}}"#,
        "mesh.periodic_x",
        r#"does not use periodic pairs (box_2d only)"#,
    ),
    (
        "py_generator",
        "periodic_y",
        r#"{"mesh": {"generator": "cavity_2d"}}"#,
        r#"{"mesh": {"generator": "cavity_2d", "source": "file", "file": "none.msh"}}"#,
        "mesh.periodic_y",
        r#"does not use periodic pairs (box_2d only)"#,
    ),
    (
        "pz_generator",
        "periodic_z",
        r#"{"mesh": {"generator": "cavity_2d"}}"#,
        r#"{"mesh": {"generator": "cavity_2d", "source": "file", "file": "none.msh"}}"#,
        "mesh.periodic_z",
        r#"does not use a periodic z pair (pipe_sweep only)"#,
    ),
    (
        "pp_file",
        "periodic_pairs",
        r#"{"mesh": {"source": "generator"}}"#,
        r#"{}"#,
        "mesh.periodic_pairs.p",
        r#"periodic pairs are made for a mesh file or recipe"#,
    ),
    (
        "ip_file",
        "interface_pairs",
        r#"{"mesh": {"source": "generator"}}"#,
        r#"{}"#,
        "mesh.interfaces.i",
        r#"an interface pair is made for a mesh file or recipe"#,
    ),
    (
        "am_file",
        "adaptation",
        r#"{"mesh": {"source": "file"}}"#,
        r#"{}"#,
        "mesh.source",
        r#"a mesh file is not available with [mesh.adapt]"#,
    ),
    (
        "am_generator",
        "adaptation",
        r#"{"mesh": {"generator": "channel_2d"}}"#,
        r#"{"mesh": {"generator": "box_3d"}}"#,
        "mesh.generator",
        r#"is not available with [mesh.adapt]"#,
    ),
    (
        "am_grading",
        "adaptation",
        r#"{"mesh": {"generator": "box_2d", "grading": 2.0}}"#,
        r#"{"mesh": {"generator": "box_3d", "grading": 2.0}}"#,
        "mesh.grading",
        r#"a graded mesh is not available with [mesh.adapt]"#,
    ),
    (
        "am_wall_layers",
        "adaptation",
        r#"{"mesh": {"generator": "box_2d", "wall_layers": 2}}"#,
        r#"{"mesh": {"wall_layers": 2}}"#,
        "mesh.wall_layers",
        r#"boundary-layer inflation is not available with [mesh.adapt]"#,
    ),
    (
        "am_periodic_x",
        "adaptation",
        r#"{"mesh": {"generator": "box_2d", "periodic_x": true}}"#,
        r#"{"mesh": {"periodic_x": true}}"#,
        "mesh.periodic_x",
        r#"a periodic pair is not available with [mesh.adapt]"#,
    ),
    (
        "am_periodic_y",
        "adaptation",
        r#"{"mesh": {"generator": "box_2d", "periodic_y": true}}"#,
        r#"{"mesh": {"periodic_y": true}}"#,
        "mesh.periodic_y",
        r#"a periodic pair is not available with [mesh.adapt]"#,
    ),
    (
        "am_section",
        "adaptation",
        r#"{"mesh": {"generator": "box_3d", "box_3d": {"section": "triangles"}}}"#,
        r#"{"mesh": {"box_3d": {"section": "triangles"}}}"#,
        "mesh.box_3d.section",
        r#"is not available with [mesh.adapt]"#,
    ),
    (
        "am_transform",
        "adaptation",
        r#"{"mesh": {"transform": {"rotate_z_deg": 10.0}}}"#,
        r#"{"mesh": {"transform": {"rotate_z_deg": -360.0}}}"#,
        "mesh.transform.rotate_z_deg",
        r#"a mesh rotation is not available with [mesh.adapt]"#,
    ),
    (
        "am_alg",
        "adaptation",
        r#"{"solver": {"algorithm": "coupled"}}"#,
        r#"{"solver": {"algorithm": "simple"}}"#,
        "solver.algorithm",
        r#"is not available with [mesh.adapt]"#,
    ),
    (
        "am_register",
        "adaptation",
        r#"{"mesh": {"adapt": {"register": "k"}}, "registers": {"r": {}}}"#,
        r#"{"mesh": {"adapt": {"register": "r"}}, "registers": {"r": {}}}"#,
        "mesh.adapt.register",
        r#"unknown register"#,
    ),
    (
        "am_turbulence",
        "adaptation",
        r#"{"turbulence": {"model": "k_epsilon"}}"#,
        r#"{}"#,
        "turbulence.model",
        r#"a turbulence model is not available with [mesh.adapt]"#,
    ),
    (
        "am_energy",
        "adaptation",
        r#"{"energy": {"enabled": true}}"#,
        r#"{}"#,
        "energy.enabled",
        r#"the energy equation is not available with [mesh.adapt]"#,
    ),
    (
        "am_scalars",
        "adaptation",
        r#"{"scalars": {"s": {}}}"#,
        r#"{}"#,
        "scalars",
        r#"transported scalars is not available with [mesh.adapt]"#,
    ),
    (
        "am_chemistry",
        "adaptation",
        r#"{"chemistry": {"model": "finite_rate"}}"#,
        r#"{}"#,
        "chemistry.model",
        r#"chemistry is not available with [mesh.adapt]"#,
    ),
    (
        "am_cht",
        "adaptation",
        r#"{"boundaries": {"b": {"temperature": "convection"}}}"#,
        r#"{}"#,
        "solids",
        r#"conjugate heat transfer is not available with [mesh.adapt]"#,
    ),
    (
        "am_electric",
        "adaptation",
        r#"{"electric": {"enabled": true}}"#,
        r#"{}"#,
        "electric.enabled",
        r#"the electric potential is not available with [mesh.adapt]"#,
    ),
    (
        "am_phase_change",
        "adaptation",
        r#"{"phase_change": {"enabled": true}}"#,
        r#"{}"#,
        "phase_change.enabled",
        r#"phase change is not available with [mesh.adapt]"#,
    ),
    (
        "am_properties",
        "adaptation",
        r#"{"properties": {"viscosity": {"law": "sutherland"}}}"#,
        r#"{}"#,
        "properties",
        r#"temperature-dependent properties is not available with [mesh.adapt]"#,
    ),
    (
        "am_radiation",
        "adaptation",
        r#"{"radiation": {"model": "p1"}}"#,
        r#"{}"#,
        "radiation.model",
        r#"radiation is not available with [mesh.adapt]"#,
    ),
    (
        "am_rheology",
        "adaptation",
        r#"{"rheology": {"model": "power_law"}}"#,
        r#"{}"#,
        "rheology.model",
        r#"non-Newtonian rheology is not available with [mesh.adapt]"#,
    ),
    (
        "am_sources",
        "adaptation",
        r#"{"sources": {"s": {"type": "porous"}}}"#,
        r#"{}"#,
        "sources",
        r#"momentum sources is not available with [mesh.adapt]"#,
    ),
    (
        "am_components",
        "adaptation",
        r#"{"components": {"c": {"type": "fan"}}}"#,
        r#"{}"#,
        "components",
        r#"lumped components is not available with [mesh.adapt]"#,
    ),
    (
        "am_zone_sources",
        "adaptation",
        r#"{"zone_sources": {"z": {}}}"#,
        r#"{}"#,
        "zone_sources",
        r#"zone sources is not available with [mesh.adapt]"#,
    ),
    (
        "am_particles",
        "adaptation",
        r#"{"particles": {"enabled": true}}"#,
        r#"{}"#,
        "particles.enabled",
        r#"particle tracking is not available with [mesh.adapt]"#,
    ),
    (
        "am_mixing_plane",
        "adaptation",
        r#"{"mixing_plane": {"enabled": true}}"#,
        r#"{}"#,
        "mixing_plane.enabled",
        r#"a mixing plane is not available with [mesh.adapt]"#,
    ),
    (
        "am_statistics",
        "adaptation",
        r#"{"statistics": {"enabled": true}}"#,
        r#"{}"#,
        "statistics.enabled",
        r#"statistics is not available with [mesh.adapt]"#,
    ),
    (
        "am_dynamic_mesh",
        "adaptation",
        r#"{"dynamic_mesh": {"enabled": true}}"#,
        r#"{}"#,
        "dynamic_mesh.enabled",
        r#"a moving mesh is not available with [mesh.adapt]"#,
    ),
    (
        "am_density",
        "adaptation",
        r#"{"fluid": {"density": "ideal_gas"}}"#,
        r#"{}"#,
        "fluid.density",
        r#"a variable density is not available with [mesh.adapt]"#,
    ),
    (
        "am_multiphase",
        "adaptation",
        r#"{"multiphase": {"enabled": true}}"#,
        r#"{}"#,
        "multiphase.enabled",
        r#"multiphase flow is not available with [mesh.adapt]"#,
    ),
    (
        "am_udf",
        "adaptation",
        r#"{"udf": {"f": {}}}"#,
        r#"{}"#,
        "udf",
        r#"a user function is not available with [mesh.adapt]"#,
    ),
    (
        "am_body_force",
        "adaptation",
        r#"{"physics": {"body_force": [1.0, 0.0, 0.0]}}"#,
        r#"{"physics": {"body_force": [0.0, 0.0, 0.0]}}"#,
        "physics.body_force",
        r#"a body force is not available with [mesh.adapt]"#,
    ),
    (
        "am_bulk_velocity",
        "adaptation",
        r#"{"solver": {"bulk_velocity": 1.0}}"#,
        r#"{}"#,
        "solver.bulk_velocity",
        r#"a bulk-velocity driver is not available with [mesh.adapt]"#,
    ),
    (
        "am_limiter",
        "adaptation",
        r#"{"solver": {"linear_upwind_limiter": "barth_jespersen"}}"#,
        r#"{}"#,
        "solver.linear_upwind_limiter",
        r#"a linear-upwind limiter is not available with [mesh.adapt]"#,
    ),
    (
        "am_periodic_gradient",
        "adaptation",
        r#"{"solver": {"periodic_gradient": "partner_cell"}}"#,
        r#"{}"#,
        "solver.periodic_gradient",
        r#"the partner-cell periodic gradient is not available with [mesh.adapt]"#,
    ),
    (
        "am_velocity_correction",
        "adaptation",
        r#"{"solver": {"velocity_correction": "face_flux"}}"#,
        r#"{}"#,
        "solver.velocity_correction",
        r#"the face-flux velocity correction is not available with [mesh.adapt]"#,
    ),
    (
        "am_simplec_compensation",
        "adaptation",
        r#"{"solver": {"simplec_boundary_compensation": true}}"#,
        r#"{}"#,
        "solver.simplec_boundary_compensation",
        r#"the SIMPLEC boundary compensation is not available with [mesh.adapt]"#,
    ),
    (
        "am_pressure_interpolation",
        "adaptation",
        r#"{"solver": {"pressure_interpolation": "skew_corrected"}}"#,
        r#"{}"#,
        "solver.pressure_interpolation",
        r#"a pressure interpolation other than linear is not available with [mesh.adapt]"#,
    ),
    (
        "am_pseudo_mode",
        "adaptation",
        r#"{"solver": {"pseudo_mode": "auto"}}"#,
        r#"{}"#,
        "solver.pseudo_mode",
        r#"pseudo-time stepping is not available with [mesh.adapt]"#,
    ),
    (
        "am_pseudo_control",
        "adaptation",
        r#"{"solver": {"pseudo_control": "ser2"}}"#,
        r#"{}"#,
        "solver.pseudo_control",
        r#"the pseudo-time-step controller is not available with [mesh.adapt]"#,
    ),
    (
        "am_residual_norm",
        "adaptation",
        r#"{"solver": {"residual_norm": "scaled"}}"#,
        r#"{}"#,
        "solver.residual_norm",
        r#"a residual norm other than reference is not available with [mesh.adapt]"#,
    ),
    (
        "am_component_diagonal",
        "adaptation",
        r#"{"solver": {"component_diagonal": "corrected"}}"#,
        r#"{}"#,
        "solver.component_diagonal",
        r#"the corrected component diagonal is not available with [mesh.adapt]"#,
    ),
    (
        "am_initial",
        "adaptation",
        r#"{"initial": {"method": "potential"}}"#,
        r#"{}"#,
        "initial.method",
        r#"an initial method other than uniform is not available with [mesh.adapt]"#,
    ),
    (
        "am_convergence",
        "adaptation",
        r#"{"convergence": {"c": {}}}"#,
        r#"{}"#,
        "convergence.c",
        r#"a convergence condition"#,
    ),
    (
        "am_velocity_expression_x",
        "adaptation",
        r#"{"boundaries": {"b": {"velocity_expression_x": "1"}}}"#,
        r#"{"boundaries": {"b": {}}}"#,
        "boundaries.b.velocity_expression_x",
        r#"a velocity expression is not available with [mesh.adapt]"#,
    ),
    (
        "am_velocity_expression_y",
        "adaptation",
        r#"{"boundaries": {"b": {"velocity_expression_y": "1"}}}"#,
        r#"{"boundaries": {"b": {}}}"#,
        "boundaries.b.velocity_expression_y",
        r#"a velocity expression is not available with [mesh.adapt]"#,
    ),
    (
        "am_velocity_expression_z",
        "adaptation",
        r#"{"boundaries": {"b": {"velocity_expression_z": "1"}}}"#,
        r#"{"boundaries": {"b": {}}}"#,
        "boundaries.b.velocity_expression_z",
        r#"a velocity expression is not available with [mesh.adapt]"#,
    ),
    (
        "am_velocity_udf",
        "adaptation",
        r#"{"boundaries": {"b": {"velocity_udf": "f"}}}"#,
        r#"{"boundaries": {"b": {}}}"#,
        "boundaries.b.velocity_udf",
        r#"a user-function velocity is not available with [mesh.adapt]"#,
    ),
    (
        "am_marangoni",
        "adaptation",
        r#"{"boundaries": {"b": {"velocity": "marangoni"}}}"#,
        r#"{"boundaries": {"b": {"velocity": "symmetry"}}}"#,
        "boundaries.b.velocity",
        r#"a Marangoni stress is not available with [mesh.adapt]"#,
    ),
    (
        "am_bc_kind",
        "adaptation",
        r#"{"boundaries": {"b": {"bc_kind": "outflow"}}}"#,
        r#"{"boundaries": {"b": {"bc_kind": "none"}}}"#,
        "boundaries.b.bc_kind",
        r#"a boundary-condition catalogue entry is not available with [mesh.adapt]"#,
    ),
    (
        "cf_alg",
        "cosim",
        r#"{"solver": {"algorithm": "simplec"}}"#,
        r#"{"solver": {"algorithm": "pimple"}}"#,
        "solver.algorithm",
        r#"a co-simulation fluid participant needs"#,
    ),
    (
        "cf_corrector_control",
        "cosim",
        r#"{"solver": {"corrector_control": "adaptive"}}"#,
        r#"{}"#,
        "solver.corrector_control",
        r#"the adaptive corrector count is not supported"#,
    ),
    (
        "cf_dynamic_mesh",
        "cosim",
        r#"{"dynamic_mesh": {"enabled": true}}"#,
        r#"{}"#,
        "dynamic_mesh.enabled",
        r#"the co-simulation fluid participant moves the mesh itself"#,
    ),
    (
        "cf_adapt",
        "cosim",
        r#"{"mesh": {"adapt": {}}}"#,
        r#"{}"#,
        "mesh.adapt",
        r#"mesh adaptation is not available for a co-simulation"#,
    ),
];

/// The mesh need of each feature: (feature, property, checking function).
const NEEDS: &[(&str, Option<&str>, &str)] = &[
    ("dynamic_mesh", Some("patches"), "dynmesh.rs::from_case"),
    ("six_dof", Some("patches"), "dynmesh.rs::from_case"),
    ("mesh_smoothing", Some("patches"), "dynmesh.rs::from_case"),
    ("layering", Some("layer_stack"), "dynmesh.rs::check_layering"),
    ("remeshing", None, "dynmesh.rs::check_remeshing"),
    ("sliding", Some("interface_blocks"), "sim/sliding.rs::check"),
    ("mixing_plane", Some("patches"), "mixing_run.rs::check"),
    ("periodic_pairs", Some("patches"), "periodic_pairs.rs::check"),
    ("interface_pairs", Some("interface_blocks"), "mesh_interfaces.rs::check"),
    ("adaptation", Some("lattice"), "sim/adapt.rs::check"),
    ("cosim", Some("patches"), "cosim_case.rs::check"),
];

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn parsed(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|e| panic!("{text}: {e}"))
}

/// `b` merged into `a`: objects key by key, `null` removes the key, anything else replaces.
fn merge(a: &Value, b: &Value) -> Value {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            let mut o = x.clone();
            for (k, v) in y {
                if v.is_null() {
                    o.remove(k);
                } else {
                    let old = o.get(k).cloned().unwrap_or(json!({}));
                    o.insert(k.clone(), merge(&old, v));
                }
            }
            Value::Object(o)
        }
        _ => b.clone(),
    }
}

fn case_of(seed: &Value) -> Case {
    let tree = SettingsTree::from_json(rcfd_api::schema::case_schema(), seed)
        .unwrap_or_else(|e| panic!("seed {seed} is not valid settings: {e}"));
    Case {
        tree,
        base_dir: PathBuf::from("."),
        sandbox: None,
    }
}

/// The case of a seed's change on its feature's base.
fn seed_case(feature: &str, change: &str) -> Case {
    let base = BASES.iter().find(|b| b.0 == feature).expect("a base case").1;
    case_of(&merge(&parsed(base), &parsed(change)))
}

/// The group's features and `overset`.
fn group(reg: &FeatureRegistry) -> Vec<&Feature> {
    reg.features
        .iter()
        .filter(|f| f.group.as_deref() == Some(GROUP) || f.name == "overset")
        .collect()
}

/// What the check of a feature says of a case, through its public entry (`dynmesh.rs::check` calls those of `[mesh.adapt]`,
/// `[mesh.sliding]` and `[mesh.overset]`; `sim.rs::check_mesh_options` is the first step of `build_mesh`).
fn check(feature: &str, case: &Case) -> Vec<Diagnostic> {
    match feature {
        "mixing_plane" => rcfd_api::mixing_run::check(case),
        "cosim" => rcfd_api::cosim_case::check(case),
        "periodic_pairs" => rcfd_api::periodic_pairs::check(case),
        "interface_pairs" => rcfd_api::mesh_interfaces::check(case),
        "periodic_x" | "periodic_y" | "periodic_z" => rcfd_api::sim::build_mesh(case).err().unwrap_or_default(),
        _ => rcfd_api::dynmesh::check(case),
    }
}

fn refuses(diags: &[Diagnostic], s: &Row) -> bool {
    diags.iter().any(|d| d.path == s.4 && d.message.contains(s.5))
}

/// The feature and the condition (with its kind) of an id.
fn condition<'a>(reg: &'a FeatureRegistry, id: &str) -> Option<(&'a Feature, &'static str, &'a Condition)> {
    reg.features.iter().find_map(|f| {
        [("requires", &f.requires), ("conflicts", &f.conflicts)]
            .into_iter()
            .find_map(|(kind, l)| l.iter().find(|c| c.id.as_deref() == Some(id)).map(|c| (f, kind, c)))
    })
}

/// Whether a registry holding only this feature with only this condition reports a violation.
fn registry_fires(f: &Feature, kind: &str, c: &Condition, settings: &Value) -> bool {
    let mut one = f.clone();
    one.requires.clear();
    one.conflicts.clear();
    if kind == "requires" {
        one.requires.push(c.clone());
    } else {
        one.conflicts.push(c.clone());
    }
    let reg = FeatureRegistry {
        features: vec![one],
        not_features: Vec::new(),
    };
    !reg.violations(settings, None).is_empty()
}

/// Agreement of the registry and the check on both seeds of a condition: (seeds that agree, detail).
fn compare(reg: &FeatureRegistry, s: &Row) -> (usize, String) {
    let Some((f, kind, c)) = condition(reg, s.0) else {
        return (0, "not in the registry".into());
    };
    let (mut agree, mut detail) = (0, Vec::new());
    for (name, change) in [("fires", s.2), ("holds", s.3)] {
        let case = seed_case(s.1, change);
        let settings = case.tree.to_json();
        let on = FeatureRegistry::is_on(f, &settings);
        let fires = registry_fires(f, kind, c, &settings);
        let refused = refuses(&check(s.1, &case), s);
        let ok = f.name == s.1 && on && fires == refused && refused == (name == "fires");
        agree += usize::from(ok);
        detail.push(format!(
            "{name}: on {on}, registry {fires}, check {refused}{}",
            if ok { "" } else { " DIFFER" }
        ));
    }
    (agree, detail.join("; "))
}

#[test]
fn z1_entries_and_conditions() {
    let reg = FeatureRegistry::builtin();
    let g = group(&reg);
    let raw: Value = parsed(BUILTIN_REGISTRY);
    let mut problems = Vec::new();
    for f in &g {
        if f.checked_by.is_empty() {
            problems.push(format!("{}: no checked_by", f.name));
        }
    }
    let mut listed = Vec::new();
    for (list, n) in LISTS {
        let ids: Vec<&str> = raw[list]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| c["id"].as_str())
            .collect();
        if ids.len() != n {
            problems.push(format!("{list}: {} conditions, not {n}", ids.len()));
        }
        listed.extend(ids);
    }
    let listed: BTreeSet<&str> = listed.into_iter().collect();
    let seeded: BTreeSet<&str> = SEEDS.iter().map(|s| s.0).collect();
    for i in listed.symmetric_difference(&seeded) {
        problems.push(format!("condition {i} is not both listed and seeded"));
    }
    for s in SEEDS {
        match condition(&reg, s.0) {
            Some((f, _, c)) if f.name == s.1 && c.enforced_by.contains("::") => {}
            _ => problems.push(format!("condition {} is not merged into {}", s.0, s.1)),
        }
    }
    problems.extend(reg.schema_problems());
    problems.extend(reg.reference_problems(&repo_root()));
    for p in &problems {
        println!("Z1 problem: {p}");
    }
    let ok = g.len() == 15 && listed.len() == 135 && problems.is_empty();
    println!(
        "Z1: {} features (limit 14 + 1), {} conditions (limit 125 + 10), problems {} (limit 0): {}",
        g.len(),
        listed.len(),
        problems.len(),
        verdict(ok)
    );
    assert!(ok);
}

#[test]
fn z2_registry_fires_exactly_where_the_check_refuses() {
    let reg = FeatureRegistry::builtin();
    let mut agree = 0;
    for s in SEEDS {
        let (n, detail) = compare(&reg, s);
        agree += n;
        if n != 2 {
            println!("Z2 {}: {n} of 2 ({detail})", s.0);
        }
    }
    let total = 2 * SEEDS.len();
    let ok = agree == total && total == 270;
    println!("Z2: {agree} of {total} seeds agree (limit 270 of 270): {}", verdict(ok));
    assert!(ok);
}

#[test]
fn z2b_every_condition_on_every_seed_of_its_feature() {
    let reg = FeatureRegistry::builtin();
    let (mut agree, mut total, mut fired) = (0usize, 0usize, 0usize);
    for (feature, _) in BASES {
        let own: Vec<&Row> = SEEDS.iter().filter(|s| s.1 == *feature).collect();
        for seed in &own {
            for (name, change) in [("fires", seed.2), ("holds", seed.3)] {
                let case = seed_case(feature, change);
                let settings = case.tree.to_json();
                let diags = check(feature, &case);
                for s in &own {
                    total += 1;
                    let fires = condition(&reg, s.0).is_some_and(|(f, kind, c)| registry_fires(f, kind, c, &settings));
                    let refused = refuses(&diags, s);
                    fired += usize::from(fires);
                    if fires == refused {
                        agree += 1;
                    } else {
                        println!(
                            "Z2b {} on {} ({name}): registry {fires}, check {refused} DIFFER",
                            s.0, seed.0
                        );
                    }
                }
            }
        }
    }
    let ok = agree == total && total == 7154;
    println!(
        "Z2b: {agree} of {total} comparisons agree (limit 7154 of 7154), the registry fires in {fired}: {}",
        verdict(ok)
    );
    assert!(ok);
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut es: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
    es.sort();
    for p in es {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_dir() {
            if name != "runs" && name != "target" && name != "reference" {
                walk(&p, out);
            }
        } else if name.ends_with(".toml") || name.ends_with(".json") {
            out.push(p);
        }
    }
}

/// The files `case_hashes_w48u.rs` reads that parse as flow cases: (path, text, is TOML, resolved settings).
fn flow_cases() -> Vec<(PathBuf, String, bool, Value)> {
    let r = repo_root();
    let mut files = Vec::new();
    walk(&r.join("cases"), &mut files);
    for p in ["quick-start", "wind-tunnel"] {
        walk(&r.join("example-projects").join(p).join("cases"), &mut files);
        walk(&r.join("example-projects").join(p).join("meshes"), &mut files);
    }
    let mut crates: Vec<PathBuf> = std::fs::read_dir(r.join("crates"))
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    crates.sort();
    for c in crates {
        walk(&c.join("tests").join("fixtures"), &mut files);
    }
    let mut out = Vec::new();
    for p in files {
        let Ok(text) = std::fs::read_to_string(&p) else {
            continue;
        };
        let dir = p.parent().unwrap_or(Path::new(".")).to_path_buf();
        let toml = p.extension().and_then(|e| e.to_str()) == Some("toml");
        let case = if toml {
            Case::parse_toml_in(&text, &dir)
        } else {
            Case::parse_json_in(&text, &dir)
        };
        if let Ok(c) = case {
            out.push((p, text, toml, c.tree.to_json()));
        }
    }
    out
}

#[test]
fn z3a_features_at_their_default_in_the_inventory() {
    let reg = FeatureRegistry::builtin();
    let cases = flow_cases();
    let g = group(&reg);
    let mut met = 0;
    for f in &g {
        let n = cases.iter().filter(|c| !FeatureRegistry::is_on(f, &c.3)).count();
        met += usize::from(n >= 1);
        println!("Z3a {}: at its default in {n} of {} files", f.name, cases.len());
    }
    let ok = met == 15 && g.len() == 15;
    println!(
        "Z3a: {met} of {} features at the default in at least 1 file (limit 15 of 15): {}",
        g.len(),
        verdict(ok)
    );
    assert!(ok);
}

#[test]
fn z3b_no_violation_on_the_accepted_cases_of_the_inventory() {
    let reg = FeatureRegistry::builtin();
    let only = FeatureRegistry {
        features: group(&reg).into_iter().cloned().collect(),
        not_features: Vec::new(),
    };
    let cases = flow_cases();
    let (mut violations, mut on) = (0, 0);
    for (p, _, _, settings) in &cases {
        on += only
            .features
            .iter()
            .filter(|f| FeatureRegistry::is_on(f, settings))
            .count();
        for v in only.violations(settings, None) {
            violations += 1;
            println!("Z3b {}: {} {} {}", p.display(), v.feature, v.kind, v.enforced_by);
        }
    }
    let ok = violations == 0 && !cases.is_empty();
    println!(
        "Z3b: {violations} violations in {} files, features on {on} times (limit 0): {}",
        cases.len(),
        verdict(ok)
    );
    assert!(ok);
}

fn walk_value<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(v, |v, s| v.get(s))
}

/// The value that turns a feature on.
fn probe(f: &Feature) -> Value {
    match f.name.as_str() {
        "sliding" => json!({"angular_velocity": 1.0}),
        "overset" => json!({"r_in": 0.5}),
        "adaptation" => json!({"cycles": 1}),
        "cosim" => json!({"patch": "probe"}),
        "periodic_pairs" => json!({"f1111_probe": {"a": "probe"}}),
        "interface_pairs" => json!({"f1111_probe": {"rotor_zone": "probe"}}),
        _ => f.switch.on.clone().unwrap_or(json!(true)),
    }
}

type SetFn<'a> = &'a dyn Fn(&str, &Feature, &Value) -> Option<String>;
type RestoreFn<'a> = &'a dyn Fn(&str, &str, &Feature) -> Option<String>;

fn set_any(text: &str, f: &Feature, v: &Value) -> Option<String> {
    if f.switch.off == Off::Absent {
        table_switch_set(text, f, v)
    } else {
        switch_set(text, f, v)
    }
}

fn restore_any(text: &str, original: &str, f: &Feature) -> Option<String> {
    if f.switch.off == Off::Absent {
        table_switch_restore(text, original, f)
    } else {
        switch_restore(text, original, f)
    }
}

fn settings_of_text(text: &str) -> Result<Value, String> {
    let v: Value = toml::from_str(text).map_err(|e| format!("does not parse: {e}"))?;
    SettingsTree::from_json(rcfd_api::schema::case_schema(), &v)
        .map(|t| t.to_json())
        .map_err(|e| format!("not valid settings: {e}"))
}

/// One round trip on a TOML case text in which the feature is off: the probe set, the toggle comparison, the restore.
fn round_trip(text: &str, f: &Feature, set: SetFn, restore: RestoreFn) -> Result<(), String> {
    let middle = set(text, f, &probe(f)).ok_or("on edit not placed")?;
    let mid = settings_of_text(&middle).map_err(|e| format!("middle text {e}"))?;
    let held = match f.switch.off {
        Off::Empty => walk_value(&mid, &format!("{}.f1111_probe", f.switch.path)).is_some(),
        _ => true,
    };
    if !FeatureRegistry::is_on(f, &mid) || !held {
        return Err("not toggled: the middle text does not hold the probe turned on".into());
    }
    let last = restore(&middle, text, f).ok_or("restore not placed")?;
    if last != text {
        return Err("not byte-equal to the original".into());
    }
    Ok(())
}

#[test]
fn z4_on_and_off_restores_the_case_text() {
    let reg = FeatureRegistry::builtin();
    let g = group(&reg);
    let cases: Vec<_> = flow_cases().into_iter().filter(|c| c.2).collect();
    let (mut done, mut failed, mut skipped) = (vec![0usize; g.len()], 0usize, 0usize);
    for (path, text, _, settings) in &cases {
        for (k, f) in g.iter().enumerate() {
            if FeatureRegistry::is_on(f, settings) {
                skipped += 1;
                continue;
            }
            match round_trip(text, f, &set_any, &restore_any) {
                Ok(()) => done[k] += 1,
                Err(why) => {
                    failed += 1;
                    println!("Z4 failure: {}, {}: {why}", path.display(), f.name);
                }
            }
        }
    }
    let ok = failed == 0 && done.iter().all(|n| *n >= 1) && g.len() == 15;
    println!(
        "Z4: {} TOML flow case files, {} round trips byte-equal (per feature {done:?}), {skipped} with the feature already \
         on (not tried), {failed} failures (limit 0, at least 1 per feature): {}",
        cases.len(),
        done.iter().sum::<usize>(),
        verdict(ok)
    );
    assert!(ok);
}

#[test]
fn z5_mesh_property_of_each_feature() {
    let cat = rcfd_api::feature_catalogue::catalogue();
    let needs = |name: &str| -> Vec<Value> {
        cat.iter()
            .find(|e| e["name"] == name)
            .and_then(|e| e["mesh_needs"].as_array().cloned())
            .unwrap_or_default()
    };
    let mut n = 0;
    for (name, property, by) in NEEDS {
        let l = needs(name);
        let ok = l.len() == 1
            && l[0]["property"] == json!(property)
            && l[0]["checked_by"] == *by
            && l[0]["need"].as_str().is_some_and(|t| !t.is_empty());
        n += usize::from(ok);
        println!(
            "Z5 {name}: {ok}, property {}",
            l.first().map_or(&Value::Null, |m| &m["property"])
        );
    }
    for name in ["overset", "periodic_x", "periodic_y", "periodic_z"] {
        n += usize::from(needs(name).len() == 1);
    }
    let ok = n == 15 && NEEDS.len() == 11;
    println!(
        "Z5: {n} of 15 features with their mesh need (limit 15): {}",
        verdict(ok)
    );
    assert!(ok);
}

const SLIDING: &str = r#"[mesh]
generator = "annulus_3d_cylindrical_interface"
nx = 24
ny = 2
nz = 1
nx_right = 20
ny_right = 2
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1

[mesh.sliding]
angular_velocity = 1.0

[physics]
nu = 0.01

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[solver]
algorithm = "piso"
dt = 0.01
end_time = 1.0
"#;

/// The VC200 diagnostics at a path under `mesh.sliding`, and all diagnostics of severity error.
fn sliding_regions(text: &str) -> (usize, Vec<String>) {
    let here = repo_root();
    let rep = rcfd_api::validate_case::validate(&rcfd_api::validate_case::Input {
        text,
        is_json: false,
        solid: false,
        base_dir: &here,
        root: &here,
        confine: &|_, _| Ok(()),
    });
    let n = rep
        .diagnostics
        .iter()
        .filter(|d| d["code"] == "VC200" && d["path"].as_str().is_some_and(|p| p.starts_with("mesh.sliding")))
        .count();
    let errors = rep
        .diagnostics
        .iter()
        .filter(|d| d["severity"] == "error")
        .map(|d| d.to_string())
        .collect();
    (n, errors)
}

#[test]
fn v1_a_sliding_case_names_no_unknown_region() {
    let (n, errors) = sliding_regions(SLIDING);
    let wrong = SLIDING.replace(
        "angular_velocity = 1.0\n",
        "angular_velocity = 1.0\n\n[mesh.sliding.pressure]\nturning_walls = [\"nope\"]\n",
    );
    let (m, wrong_errors) = sliding_regions(&wrong);
    for e in errors.iter().chain(&wrong_errors) {
        println!("V1 error: {e}");
    }
    let ok = n == 0 && m == 1;
    println!(
        "V1: {n} VC200 under mesh.sliding on the correct case (limit 0), {m} with an unknown turning wall (limit 1): {}",
        verdict(ok)
    );
    assert!(ok);
}

fn edited(from: &str, to: &str) -> String {
    assert_eq!(BUILTIN_REGISTRY.matches(from).count(), 1, "{from}");
    BUILTIN_REGISTRY.replace(from, to)
}

#[test]
fn n1_wrong_inputs_are_refused() {
    let mut results: Vec<(&str, bool, String)> = Vec::new();
    let seed = SEEDS.iter().find(|s| s.0 == "cf_alg").expect("cf_alg");
    let base = FeatureRegistry::builtin();
    println!(
        "N1 baseline: cf_alg on the built-in registry: {} of 2",
        compare(&base, seed).0
    );
    let head = r#""id": "cf_alg", "feature": "cosim""#;
    let r = FeatureRegistry::parse(&edited(
        &format!(r#"{head}, "kind": "requires""#),
        &format!(r#"{head}, "kind": "conflicts""#),
    ))
    .expect("parses");
    let (n, detail) = compare(&r, seed);
    results.push(("a requirement read as a conflict", n == 0, detail));
    for (name, from, to, needle) in [
        (
            "b feature of group F-1110",
            head,
            r#""id": "cf_alg", "feature": "porous""#,
            "is of group F-1110",
        ),
        (
            "c id of conditions_f1110",
            r#""id": "cf_alg""#,
            r#""id": "po_alg""#,
            "duplicate id po_alg",
        ),
        (
            "d unknown key",
            head,
            r#""id": "cf_alg", "colour": 1, "feature": "cosim""#,
            "colour",
        ),
    ] {
        let e = FeatureRegistry::parse(&edited(from, to)).err().unwrap_or_default();
        results.push((name, e.contains(needle), e));
    }
    let f = base.feature("sliding").expect("sliding");
    let text = "title = \"n1\"\n\n[mesh]\ngenerator = \"cavity_2d\"\nnx = 4\nny = 4\n";
    let same = |t: &str, _: &Feature, _: &Value| Some(t.to_string());
    let e = round_trip(text, f, &same, &restore_any).err().unwrap_or_default();
    results.push(("e on edit that changes nothing", e.contains("not toggled"), e));
    let keep = |t: &str, _: &str, _: &Feature| Some(t.to_string());
    let e = round_trip(text, f, &set_any, &keep).err().unwrap_or_default();
    results.push(("f restore that keeps the probe", e.contains("not byte-equal"), e));

    let n = results.iter().filter(|r| r.1).count();
    for (name, ok, msg) in &results {
        println!(
            "N1 {name}: {} ({msg})",
            if *ok { "refused as stated" } else { "NOT REFUSED" }
        );
    }
    let ok = n == 6 && results.len() == 6;
    println!(
        "N1: {n} of {} refused as stated (limit 6 of 6): {}",
        results.len(),
        verdict(ok)
    );
    assert!(ok);
}
