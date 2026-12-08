//! Post-processing, checkpoint/restart, integrals, monitors, reports and rendering.

#![warn(
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::wildcard_enum_match_arm,
    clippy::match_wildcard_for_single_variants,
    clippy::fn_params_excessive_bools,
    clippy::struct_excessive_bools,
    clippy::too_many_lines,
    clippy::cognitive_complexity
)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]
// Numeric casts: mesh indices and counts convert to f64 and back throughout; every cast is in range by construction.
#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::cast_lossless
)]
// Naming: single-letter names follow the formulas they implement (x, y, z, u, v, w, a, b, c).
#![allow(clippy::many_single_char_names, clippy::similar_names)]

pub mod acoustics;
pub mod checkpoint;
pub mod compare;
pub mod convergence;
pub mod derived;
pub mod duct_modes;
pub mod fan_rom;
pub mod fwh;
pub mod glb_check;
pub mod gltf;
pub mod integrals;
pub mod interpolate;
pub mod iso;
pub mod monitors;
pub mod noise_proxies;
pub mod picture;
pub mod registers;
pub mod remap;
pub mod render;
pub mod rotor;
pub mod rotordyn;
pub mod solid_acoustic;
pub mod solid_aerodamp;
pub mod solid_coupling;
pub mod solid_dynamic;
pub mod solid_fsi;
pub mod solid_loads;
pub mod solid_output;
pub mod solid_rotor;
pub mod stats;
pub mod streamlines;
pub mod structural;
pub mod surface_series;
pub mod surfaces;
pub mod turbo;
pub mod wave_drive;
