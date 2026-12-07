//! Follower pressure and its load stiffness, the deformation-dependent centrifugal load, buckling with the load
//! stiffness, and the modes about a nonlinear equilibrium.
//!
//! * [`FollowerPressure`]: a uniform pressure on the current (deformed) faces of a surface set of solid
//!   elements, `f_a = -p int N_a (x_u x x_v) du dv` with the rule and the functions of the dead `Load::Pressure`
//!   ([`crate::loads::face_rule`], [`crate::loads::face_shape_functions`]), so that at zero displacement it is the dead load
//!   bit for bit; its load stiffness `K_p = d f / d u` from `d(x_u x x_v)/d x_bj = N_b,u (e_j x x_v) + N_b,v (x_u x e_j)`
//!   ([`FollowerPressure::load_stiffness`], the full unsymmetric matrix). As a [`Contribution`] of the Newton driver it adds
//!   `-f` and the symmetric part `-(K_p + K_p^T)/2`: exact when the antisymmetric part, a term on the edges of the loaded
//!   surface, couples only held unknowns (a closed surface, or edges on symmetry planes with the normal component and the
//!   out-of-plane component held); elsewhere the iteration converges at a reduced rate to the same solution.
//! * [`FollowerPressure::on_shells`]: the follower form of the shell pressure on the current mid-surface of
//!   Shell4 and Shell3 elements, `f_a = +p int N_a (x_u x x_v) du dv` on the translations, with the same load stiffness; the
//!   Newton driver does not take shells yet, the linear buckling path does.
//! * [`CentrifugalFollower`]: the part `Omega^2 M_perp u` of the centrifugal load on the deformed position, with its
//!   load stiffness `-Omega^2 M_perp` (the spin softening of [`crate::rotating`]) for the model's `Load::Centrifugal`.
//! * [`buckling_factors`]: `(K + mu (K_sigma - K_p,sym)) x = 0` by the path of [`crate::buckling::factors`].
//! * [`tangent_modes`]: the modes of the tangent of a converged nonlinear state (with the contributions' tangents), `K_T
//!   phi = omega^2 M phi`, by the eigensolver of [`crate::geometric::prestressed_modes`].
//! * [`tangent_buckling_factors`]: `(K_T + mu K_sigma) x = 0` about a nonlinear state, the driver's
//!   tangent in place of the stiffness at rest of [`crate::buckling::factors`].
//! * [`tangent_buckling_factors_with`]: the same with the driver's contributions, their tangents at the
//!   state in `K_T` and their derivative with the load factor in the increment (the symmetric part of a follower load).
//! * [`tangent_modes_full`] and [`buckling_factors_full`]: the same with the full (unsymmetric) load
//!   stiffness, complex eigenvalues by the shift-invert Arnoldi solver of [`rcfd_linalg::eigen_pencil`]: the flutter of
//!   follower loads (Beck's column).
//! * [`tangent_buckling_factors_full_with`]: the buckling factors about a nonlinear state with the full
//!   (unsymmetric) tangents of the contributions, complex in general, by the same pencil solver.
//! * [`FollowerTipForce`] and [`prestressed_modes_full`]: a tangential follower force on Beam2 nodes,
//!   turning with the node rotation, with its load stiffness `K_f`, and the complex modes of `(K + lambda (K_sigma - K_f))
//!   phi = omega^2 M phi` about a linear pre-stress (no Newton tangent, so beams take it).
