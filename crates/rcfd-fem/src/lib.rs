//! Finite-element structural solver (basic tier; ADR 0290, intermediate tier).
//!
//! This crate holds the data model of a solid model: the mesh of finite elements with its node, element and surface
//! sets ([`mesh`]), the materials, constraints, loads, the model and its result ([`model`]), and the structured
//! builders ([`builders`]). The other modules hold the element kinds, materials and analyses: the intermediate tier
//! (the elements [`hex20`], [`hex8x`], [`beam`], [`shell`], the constraints [`mpc`], [`cyclic`], and [`geometric`],
//! [`buckling`], [`rotating`], [`nonlinear`], [`transient`], [`harmonic`]) and the advanced tier (the materials
//! [`mat_ortho`], [`mat_table`], [`mat_visco`], [`mat_creep`], [`mat_j2`], [`mat_hyper`]; [`shell3`], [`laminate`],
//! [`geometric_struct`], [`nonlinear_md`], [`nl_transient`], [`harmonic_direct`], [`gyro`], [`rotor`], [`random`], [`fatigue`], [`cms`]). A combination a path does not take is refused with
//! [`FemError::NotYetSupported`] naming the follow-up.
//!
//! Conventions (ADR 0270 section 2.2): SI units, global Cartesian axes; unknowns are numbered through
//! [`model::DofMap`]; symmetric tensors are six numbers in the order xx, yy, zz, xy, yz, zx, strains with engineering
//! shear; a surface set's normal points out of the solid; every refusal is an error naming the element, node, set or
//! key.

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
// Allowed pedantic lints, one reason each:
// numeric casts between counts and f64 are the formulas themselves; rewriting them would change no value but add noise
#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
#![allow(clippy::cast_possible_wrap, clippy::cast_lossless)]
// the names follow the notation of the formulas (x, y, z, e1, e2, k_g, k_s)
#![allow(clippy::many_single_char_names, clippy::similar_names)]
// exact float comparisons are deliberate (bit-identical paths, exact zeros of the input)
#![allow(clippy::float_cmp)]
// every fallible function returns this crate's Result whose variants document the refusals
#![allow(clippy::missing_errors_doc, clippy::missing_panics_doc)]
// #[must_use] on every pure function and builder is noise for a library whose results are all used
#![allow(clippy::must_use_candidate, clippy::return_self_not_must_use)]
// doc comments name formulas and keys, not code items
#![allow(clippy::doc_markdown)]
// tables over the element kinds and materials list every variant in the enum's order, one arm each
#![allow(clippy::match_same_arms)]
// local constants and helpers sit next to the one statement that uses them
#![allow(clippy::items_after_statements)]

#[allow(
    clippy::pedantic,
    clippy::expect_used,
    clippy::wildcard_enum_match_arm,
    clippy::match_wildcard_for_single_variants,
    clippy::too_many_lines,
    clippy::cognitive_complexity
)] // restored library-first module, not yet reworked to the strict set
pub mod arclength;
pub mod assemble;
pub mod beam;
#[allow(
    clippy::pedantic,
    clippy::expect_used,
    clippy::wildcard_enum_match_arm,
    clippy::match_wildcard_for_single_variants,
    clippy::too_many_lines,
    clippy::cognitive_complexity
)] // restored library-first module, not yet reworked to the strict set
pub mod beam_warping;
pub mod buckling;
pub mod builders;
pub mod cms;
pub mod constraint;
#[allow(
    clippy::pedantic,
    clippy::expect_used,
    clippy::wildcard_enum_match_arm,
    clippy::match_wildcard_for_single_variants,
    clippy::too_many_lines,
    clippy::cognitive_complexity
)] // restored library-first module, not yet reworked to the strict set
pub mod contact;
pub mod convert;
pub mod cyclic;
pub mod damped;
pub mod element;
pub mod error;
#[allow(
    clippy::pedantic,
    clippy::expect_used,
    clippy::wildcard_enum_match_arm,
    clippy::match_wildcard_for_single_variants,
    clippy::too_many_lines,
    clippy::cognitive_complexity
)] // restored library-first module, not yet reworked to the strict set
pub mod estimate;
pub mod fatigue;
#[allow(
    clippy::pedantic,
    clippy::expect_used,
    clippy::wildcard_enum_match_arm,
    clippy::match_wildcard_for_single_variants,
    clippy::too_many_lines,
    clippy::cognitive_complexity
)] // restored library-first module, not yet reworked to the strict set
pub mod follower;
#[allow(
    clippy::pedantic,
    clippy::expect_used,
    clippy::wildcard_enum_match_arm,
    clippy::match_wildcard_for_single_variants,
    clippy::too_many_lines,
    clippy::cognitive_complexity
)] // restored library-first module, not yet reworked to the strict set
pub mod fracture;
pub mod free_motions;
pub mod geometric;
pub mod geometric_struct;
pub mod gyro;
pub mod harmonic;
pub mod harmonic_direct;
pub mod hex20;
#[allow(
    clippy::pedantic,
    clippy::expect_used,
    clippy::wildcard_enum_match_arm,
    clippy::too_many_lines
)] // frozen
pub mod hex8x;
pub mod laminate;
pub mod loads;
pub mod mass;
pub mod mat_creep;
pub mod mat_hyper;
pub mod mat_j2;
pub mod mat_ortho;
pub mod mat_table;
pub mod mat_visco;
pub mod material;
pub mod mesh;
pub mod modal;
pub mod model;
pub mod mpc;
#[allow(
    clippy::pedantic,
    clippy::expect_used,
    clippy::wildcard_enum_match_arm,
    clippy::too_many_lines
)] // frozen
pub mod nl_incompatible;
pub mod nl_transient;
pub mod nonlinear;
pub mod nonlinear_md;
pub mod quadrature;
pub mod random;
pub mod recover;
pub mod refine;
pub mod rotating;
pub mod rotor;
pub mod shell;
pub mod shell3;
#[allow(
    clippy::pedantic,
    clippy::expect_used,
    clippy::wildcard_enum_match_arm,
    clippy::match_wildcard_for_single_variants,
    clippy::too_many_lines,
    clippy::cognitive_complexity
)] // restored library-first module, not yet reworked to the strict set
pub mod shell3_curvature;
pub mod shell_corot;
pub mod solve;
pub mod thermal;
#[allow(
    clippy::pedantic,
    clippy::expect_used,
    clippy::wildcard_enum_match_arm,
    clippy::match_wildcard_for_single_variants,
    clippy::too_many_lines,
    clippy::cognitive_complexity
)] // restored library-first module, not yet reworked to the strict set
pub mod tie;
pub mod transient;
pub mod wedge;

pub use error::{FemError, Result, SetKind};
pub use mesh::{
    BeamSection, BlockProperty, ElementBlock, ElementKind, FaceRef, Ply, ShellMembrane, SolidFormulation, SolidMesh,
};
pub use model::{Constraint, DofMap, ElasticSupport, LinearTerm, Load, Material, SolidModel, SolidResult, SolverStats};
