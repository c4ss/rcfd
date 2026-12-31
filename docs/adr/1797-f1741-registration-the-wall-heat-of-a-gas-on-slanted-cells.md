# ADR 1797: F-1741 registration: the wall heat of a gas without species on slanted cells

Status: **REGISTERED 2026-12-31, before the code and the runs.**

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Branch `f1741-slanted-wall-heat`, on top of F-1697 (ADR 1782).

Size (agent): small, one pull request

## Why

`reports.<name>.type = "heat_flow"` with `fluid.density = "ideal_gas"` or `"real_gas"` sums `k dT/dn |S|` over the faces of the patch, with the slope from the cell centre to the face. Where the line from the centre to the face is not normal to it, as on nearly every tetrahedron at a wall, that slope holds a part along the wall. The energy equation takes this part out with the gradient of the cell; the report does not. **So the run is right and the number printed for it is not, and nothing says so.** The error was found while the balance of ADR 1780 (amendment 5) was made exact: there it was 1.7e-4 of the energy. F-1555 (ADR 1693, amendment 8) has repaired it for a gas of several species.

## Decision

**D1.** `heat_flow_out` takes the slanted part into account as the energy equation does: on faces with a given temperature, with the least-squares gradient of the temperature.

**D2.** Only with an energy scheme for which the equation has this part (`linear_upwind`, the TVD schemes, `quick`). With `upwind`, `central` and `blended` the equation leaves it out as well, so there the report agrees with a flow that is itself wrong on slanted cells. That is another fault, in the equation; it is not repaired here, and the page says so.

**D3.** A face whose slant is below 1e-12 of its area counts as straight, so on boxes no bit moves.

**D4.** No existing test, stored value or golden is edited. If the hosted run shows one that moves, the repair stops and the list goes to the maintainer.

## What can move, by reading

A value moves only if it is a wall heat of this solver, on cells slanted at the wall, with one of the schemes of D1.

| Reader of `heat_flow_out` in main | Mesh | Expected |
|---|---|---|
| `varden_cavity.rs` | graded box | no change (D3) |
| `varden_limits.rs`, `linear_upwind` | graded box | no change (D3) |
| `varden_transient.rs`, `central` | box | no change (D2, D3) |
| `varden_transient_cavity.rs` | graded box | no change (D3) |
| `report_conductivity_vd.rs` | nozzle | reads the case only, no number |
| goldens and examples with `ideal_gas` and a `heat_flow` report | none found | |

The fields of a run do not depend on this function. The balance of ADR 1780 does, and keeps its own sum.

| Row | Check | Limit | Source of the limit | Estimate | Kind |
|---|---|---|---|---|---|
| H1 | box of tetrahedra, two walls at given temperatures, the exact linear temperature put in: heat through both walls against `k dT/L A`, `linear_upwind` | 1e-10 | a gradient by least squares is exact for a linear field | 1e-14 | code verification |
| H1c | the same with `upwind`, which D2 leaves alone: relative error | at least 1e-3 | shows that H1 can fail | unknown | control |
| H2 | the same box closed, gas of 300 K, walls 400 K, 20 steps in time: the heat reported at the end of each step times its length against the energy gained | 1e-5 | the balance of ADR 1780 reached 2.6e-8 with the slope of the total enthalpy; the slope of the temperature leaves out the kinetic energy | 1e-7 | code verification |
| H3 | every test in the table above and the hash tables of the solver | unedited, green | D4 | green | no regression |

**Planted fault:** the slanted part with the other sign. H1 must fail.

**Not claimed:** that the gradient at the wall is well resolved, or anything about measured heat transfer.
