# Brief: F-1649, the default convection scheme of the variable-density solver on very flat cells

Branch: vd-linear-upwind-limiter
Items: F-1649
ADR: 1730
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-28
Size (lead): not given; not given; not given; not given; 149309

The lead gave this work as a message; the agent filed it here, shortened. The reading list and its sum are the agent's.

The default `linear_upwind` has no limiter in the variable-density solver. On very flat tetrahedra (up to about 85 degrees) it makes the inner iterations of momentum and energy grow, at rest too. Engine cylinders need this cured.

- (a) Allow `solver.linear_upwind_limiter` in the variable-density solver, where it is refused today, for momentum, energy and density; off by default, so that all bits stay.
- (b) Judge it on general cases: flat tetrahedra at rest, the closed cylinder of F-1504, and an order check on a smooth case, so that the limiter does not fall to first order everywhere.
- (c) A set-up rule that warns when `linear_upwind` without a limiter meets a gas case on cells above an angle that is measured.
- (d) The message of a divergence names `upwind`, a TVD scheme or the limiter in place of a smaller time step when that is the cause.

Registration first, limits before results, planted faults, no existing test edited.

## Reading list

- crates/rcfd-fv/src/varden.rs 76439
- crates/rcfd-fv/src/gradient.rs 33809
- docs/adr/0081-wave36b-solver-robustness-follow-ups.md 39061
