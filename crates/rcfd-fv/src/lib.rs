//! Finite-volume discretisation on polyhedral meshes: geometry, fields and
//! boundary conditions, gradients, convection and diffusion operators,
//! time integration and the pressure-velocity coupled solvers.

pub mod acoustic_wave;
pub mod actuator;
pub mod adaptive;
pub mod ale;
pub mod bc;
pub mod cavitation;
pub mod cht;
pub mod compressible;
pub mod compressible_bc;
pub mod convection;
pub mod cosim;
pub mod coupled;
pub mod ddt;
pub mod diffusion;
pub mod electric;
pub mod energy;
pub mod field;
pub mod fsi;
pub mod fvmatrix;
pub mod geometry;
pub mod gradient;
pub mod harmonic_balance;
pub mod hx;
pub mod immersed;
pub mod immersed_motion;
pub mod immersed_start;
pub mod lorentz;
pub mod lumped;
pub mod masstransfer;
pub mod mesh_change;
pub mod mixing_plane;
pub mod mixture;
pub mod motion_coupling;
pub mod motion_mesh;
pub mod outlets;
pub mod overset;
mod own_rau;
pub mod pimple;
mod plane_coupling;
pub mod plane_fit;
pub mod point_fit;
pub mod popbal;
pub mod porous_edge;
pub mod potential;
pub mod pressure;
pub mod pressure_interp;
pub mod radiation;
pub mod realgas;
pub mod region_dof;
pub mod riemann;
pub mod rotating_zone;
pub mod rotor_interface;
pub mod scalar;
pub mod seam;
pub mod simple;
pub mod sixdof;
pub mod sliding;
pub mod sliding_check;
pub mod sliding_defect;
pub mod sliding_deforming;
pub mod sliding_periodic;
pub mod smoothing;
pub mod solidification;
pub mod sources;
pub mod sponge;
pub mod stepctl;
pub mod thermal_bc;
pub mod uneven;
pub mod varden;
pub mod viscoelastic;
pub mod vof;
pub mod wall_offset;
pub mod waves;
pub mod wetsteam;

pub use bc::{
    Bc, BcCtx, Directed, Empty, FaceCoeffs, FixedGradient, FixedValue, FrameChange, Freestream, Mixed, Periodic,
    Profile, Switched, Symmetry, ZeroGradient,
};
pub use field::{ScalarField, VectorField};
pub use fvmatrix::FvMatrix;
pub use geometry::{FvGeometry, PeriodicPair};
pub use thermal_bc::ConvectiveWall;
