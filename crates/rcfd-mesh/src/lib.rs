//! Unstructured polyhedral mesh data structures, quality metrics, simple
//! block mesh generation and partitioning.
//!
//! Conventions (owner/neighbour face-addressing, as in standard FV texts):
//! * faces `0..n_internal_faces` are internal; each has an owner cell and a
//!   neighbour cell with `owner < neighbour`;
//! * the face normal (area vector) points from owner to neighbour;
//! * faces `n_internal_faces..n_faces` are boundary faces, grouped by patch,
//!   with the normal pointing out of the domain.

pub mod adapt;
pub mod boundary_layers;
pub mod box_tree;
pub mod crossings;
pub mod edit;
pub mod fan;
pub mod fan_cgrid;
pub mod fan_design;
pub mod fan_gap;
pub mod fan_mesh;
pub mod fan_offset;
pub mod gen;
pub mod inflate;
pub mod layer_table;
pub mod layering;
pub mod layers;
pub mod measures;
pub mod mesh;
pub mod morph;
pub mod motion;
pub mod narrow;
pub mod near_size;
pub mod nearly_plane;
pub mod non_conformal;
pub mod octree;
pub mod overlap;
pub mod overset;
pub mod partition;
pub mod polydual;
pub mod predicates;
pub mod quality;
pub mod rear_duct;
pub mod remesh;
pub mod reshape;
pub mod rotor_head;
pub mod shape_report;
pub mod shape_round;
pub mod sliding;
pub mod sliding_overlap;
pub mod sliding_periodic;
pub mod subset;
pub mod surface;
pub mod surface_remesh;
pub mod surface_volume;
pub mod sweep;
pub mod tetmesh;
pub mod transform;
pub mod wall_shape;

pub use mesh::{BoundarySpec, Mesh, Patch, PatchKind, PeriodicRotation, Zone};
