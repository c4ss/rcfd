//! Node-to-surface search, tied non-matching meshes, shell and beam joints.
//!
//! A tie joins a slave surface set to a master surface set of parts meshed apart ([`assemble_parts`]). Every row it
//! makes is a [`Constraint::Linear`] of the transformation `x = T q + g`: nothing in the elimination changes.
//!
//! - [`TieMethod::NodeToSurface`]: each slave node is projected onto the nearest master face (a bucket grid of the master
//!   faces, Gauss-Newton on the face map) and its displacement is the master interpolation there, `u_s = sum N_a u_a`. It
//!   does not pass the patch test on non-matching meshes.
//! - [`TieMethod::Mortar`]: `int N_j (u_s - u_m) dA = 0` for each slave node `j` with the standard multiplier space (the
//!   slave face functions), integrated on the segments of each slave face cut by the master faces (Sutherland-Hodgman
//!   clipping in the slave face plane, a collapsed 4 x 4 Gauss rule per triangle); `D u_s = M u_m` is solved for the slave
//!   unknowns, `u_s = D^-1 M u_m`, per component with the prescribed slave components moved to the right side. It passes the
//!   patch test on flat interfaces with straight-edged faces.
//!
//! A slave node farther than the tolerance from every master face is refused ([`FemError::TieGap`]).
//!
//! Joints ([`beam_to_solid`], [`shell_to_solid`]): a node with six unknowns follows the least-squares rigid motion of a
//! set of solid nodes (unit weights), with the rows in solved form; for a set on one line (the column of a shell node)
//! the rotation about the line stays free. [`beam_to_solid_with`] and [`shell_to_solid_with`] couple to the faces
//! instead: by the L2 projection of the face field onto the reference motions ([`JointCoupling::Consistent`]: the
//! consistent nodal forces of a linear traction; a shell edge through its interpolation) or rigidly
//! ([`JointCoupling::Rigid`]).

// ------------------------------------------------------------------------------------------------------------ weights

// Four-point Gauss-Legendre rule on [0, 1].
