//! Unstructured polyhedral mesh data structures, quality metrics, simple
//! block mesh generation and partitioning.
//!
//! Conventions (owner/neighbour face-addressing, as in standard FV texts):
//! * faces `0..n_internal_faces` are internal; each has an owner cell and a
//!   neighbour cell with `owner < neighbour`;
//! * the face normal (area vector) points from owner to neighbour;
//! * faces `n_internal_faces..n_faces` are boundary faces, grouped by patch,
//!   with the normal pointing out of the domain.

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

pub mod adapt;
pub mod edit;
pub mod fan;
pub mod fan_cgrid;
pub mod fan_design;
pub mod fan_mesh;
pub mod gen;
pub mod inflate;
pub mod layering;
pub mod layers;
pub mod measures;
pub mod mesh;
pub mod motion;
pub mod non_conformal;
pub mod octree;
pub mod overset;
pub mod partition;
pub mod polydual;
pub mod predicates;
pub mod quality;
pub mod remesh;
pub mod sliding;
pub mod sliding_periodic;
pub mod surface;
pub mod surface_remesh;
pub mod sweep;
pub mod tetmesh;
pub mod transform;

pub use mesh::{BoundarySpec, Mesh, Patch, PatchKind, PeriodicRotation, Zone};
