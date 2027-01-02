# Brief: F-1830, the gradient over point neighbours for gases of variable density (lead, 2027-01-02)

Branch: f1830-point-gradient-gas
Items: F-1830
ADR: 1886
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-02
Size (lead): not given; not given; not given; not given; 203130

The lead gave this work as a message; the agent filed it here. The reading list and its sizes are the agent's.

## Goal

/goal F-1830 lets `solver.linear_upwind_gradient = "point_neighbours"` and, for steady runs, `solver.velocity_correction = "face_flux"` act for a gas of variable density, or a registered reason why not is reported.

## Reading list

- docs/process/agent-rules.md 16513
- crates/rcfd-fv/src/varden.rs 101704
- crates/rcfd-fv/src/gradient.rs 36344
- crates/rcfd-api/src/upwind_gradient_opt.rs 4136
- docs/adr/1670-f1570-registration-why-steady-flow-on-tetrahedra-does-not-settle.md 44433

## Task

> Today `solver.linear_upwind_gradient = "point_neighbours"` is refused with `fluid.density = "ideal_gas"`, though it is what makes `linear_upwind` usable on tetrahedra, and a user who checked a mesh with it at constant density can't take the same scheme to the gas.
>
> Same key, no new one. All that `linear_upwind` extrapolates with takes it, so that one key means one scheme. Species, moving and changed meshes, turned periodic sides, sectors: say for each "served" or "refused", no silent fallback. Limiter: same bounds as on the incompressible side.
>
> Tests: linear field exact on tetrahedra; a gas with a tiny temperature difference and low Mach against the constant-density solver with the same key on tetrahedra; default bits unchanged; restart; a moving mesh row if served; planted faults for each place. SV320 should then speak for gases too.
>
> What would `face_flux` mean in the correction of the gas solver, and is it small? Small: take it along as a second part, steady first, registered with its own test: same converged fields as `gradient`, and a steep mesh where `gradient` runs away and it does not.
