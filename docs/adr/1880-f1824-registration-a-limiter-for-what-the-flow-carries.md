# ADR 1880: F-1824 registration: a limiter for what the flow carries

- Status: registered 2027-01-01, before any code of this item
- Item: F-1824
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`

Size (agent): three keys, one rule, one test file; 0; 0; 0; 41000

Brief: [docs/adr/briefs/f1824-a-limiter-for-what-the-flow-carries.md](briefs/f1824-a-limiter-for-what-the-flow-carries.md)

Built on the branch of F-1796 (ADR 1852), which brings the temperature of turbulent runs.

## The fault

`solver.linear_upwind_limiter = "barth_jespersen"` limits the slopes with which `linear_upwind` carries the velocity. Which carried quantities take it too, by reading the code:

| Quantity | Constant density | Gas of variable density |
|---|---|---|
| temperature, turbulent run | yes (ADR 1852 D5) | yes (ADR 1730) |
| temperature, laminar run, steady and in time | no | yes |
| `[scalars]` | no | refused there |
| `[species]` | no | refused there |
| turbulence quantities | no | no |

The documentation says that scalars and energy are not limited at constant density. The program says nothing when it runs such a case. And nobody can choose: the temperature of a turbulent run cannot do without the limiter that the speed needs, and a scalar cannot have it.

## What was seen

4374 tetrahedra pressed 4 to 1 and 7 to 1 (75 and 82 degrees), k-omega SST, `linear_upwind_gradient = "point_neighbours"`, `velocity_correction = "face_flux"`, equal turbulent Prandtl and Schmidt number, equal boundaries. Largest difference between temperature and scalar, over the range of the boundary values:

| Mesh | limiter `none` | limiter `barth_jespersen` |
|---|---|---|
| 75 degrees | below 0.0005 | 0.113 |
| 82 degrees | below 0.0005 | 0.119 |

**The limiter did not narrow the range there.** With boundary values 0 and 1, the largest temperature at 82 degrees was 1.076 with it and 1.036 without; at 75 degrees 1.029 and 1.030. At 75 degrees the flow with the limiter did not come to rest (residual of the speed 2.5e-4). The limiter bounds the value that convection takes to a face. It does not bound the slanted part of the diffusion (ADR 1858), and it does not promise a better answer. This item gives the choice and names the difference; it recommends neither.

## Design

- **D1.** Three keys: `solver.linear_upwind_limiter_temperature`, `solver.linear_upwind_limiter_scalars`, `solver.linear_upwind_limiter_species`. Each takes `auto` (default), `as_flow`, `none` or `barth_jespersen`. `auto` is what each does today: the temperature of a turbulent run as the flow, all else none. `as_flow` takes the value of `solver.linear_upwind_limiter`. Omitted from hash and written file at `auto`.
- **D2.** The limiter is the one that the turbulent temperature has: on the gradient of the convection only, the fitted one of `linear_upwind_gradient` where that is set. Steady and in time. The diffusion keeps its gradient.
- **D3.** A value other than `auto` is refused at its key: without the quantity; without `solver.convection = "linear_upwind"`; with variable density, VOF or `algorithm = "compressible"`. A value that would limit is also refused with `periodic_scheme = "internal"`, whose sweep knows no limiter, and with solids, where it was not tried.
- **D4.** SV334, a warning at set-up, constant density: the flow has the limiter, and a quantity that the flow carries does not, and its key is `auto`. It names every such quantity and its key. Scalars that the flow does not carry (`diffusive`, `poisson`, algebraic) do not count. It is silent when the key says `none`, since somebody chose that.
- **D5.** The range of a carried quantity is not printed on this branch. The open request for F-1797 prints residual, smallest and largest value of every carried quantity. That a value left its range gives no warning of its own there either, only growth does. The documentation says that `none` can overshoot and where to look.
- **D6.** Not covered: the turbulence quantities, and the gas solver, whose temperature stays as the flow.

## Checks

The mesh of L1 to L3 is a box of tetrahedra pressed 7 to 1, made by the test. Differences are over the range of the boundary values, largest over the cells.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| L1 | SST, limiter on, scalars and species `as_flow`, equal numbers: temperature against the scalar and the species; and the same with `auto` | 5e-4; with `auto` above 1e-2 | the lead's, from the pair above | not stated | code verification |
| L2 | the same flow, limiter on, temperature `none`: speed, pressure and eddy viscosity against the run with `auto` | the same bits | the temperature does not act on the flow | exact | code verification |
| L3 | L2: temperature against the scalar with `auto`, which the same flow carries without a limiter | 5e-4 | as L1 | not stated | code verification |
| L4 | laminar, steady, limiter on: temperature `as_flow` against scalar and species `as_flow`; temperature `as_flow` against `auto` | 1e-5; above 1e-3 | both settled | not stated | code verification |
| L5 | laminar, in time (`pimple`), 10 steps, as L4 | 1e-6; above 1e-3 | the linear solves, 1e-10 | not stated | code verification |
| L6 | keys absent against `auto`, every cell value; all tests and `baseline_hashes` that exist | the same bits, unedited | nothing is touched | exact | unchanged default output |
| L7 | the refusals of D3, each at its key | | the order | exact | code verification (behaviour) |
| L8 | SV334 names the quantities that lack the limiter and no other; silent for `none`, for `as_flow`, without a limiter of the flow, and for a scalar that the flow does not carry | | the order | exact | code verification (behaviour) |

**Planted faults.** The key of the temperature is not read (L3 must fail). Species take the key of the scalars (L8 or L1 must fail).

**Decision rule.** Done when L1 to L8 hold. A miss of L2 or L6 stops the item. If an existing test fails because of the new warning, that goes to the lead before anything is edited. No limit changes after a run.
