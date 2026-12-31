# ADR 1705: F-1624 registration: the old upwind pressure of the variable-density solver

Status: **REGISTERED 2026-12-28, before any code of F-1624.** Every check holds (addendum 2).

There is no brief file: the item comes from ADR 1704, where the fault was found, and the lead's answer to it. Rules:
[agent-rules.md](../process/agent-rules.md), version 10. The branch stands on that of F-1623.

Size (agent): done; 0; 0; 0; 30000

## Fault

In compressible mode the mass flux of an inner face is linearised about the pressure of its upwind cell, `m = m* + phi_d (p_up - p_up*)`, with
`phi_d = psi v` and `v` the volume flux of the previous iteration. The matrix takes the cell `up` by the sign of `phi_d`, thus of `v`, and the flux
correction does the same. The old value `p_up*` on the right-hand side is taken by the sign of `q`, the flux predicted without the new pressure
gradient. The two signs can differ at a settled state too, because the pressure gradient that turns the flow round is in `v` and not in `q`. Then the equation that
is solved has a term `phi_d (p_o - p_n)` that the flux does not get, and the flux of the two cells does not close.

Measured with an existing build, linear solvers at 1e-8, all runs reported as converged. The imbalance is that of the worst cell over the largest face
and the largest density (the `continuity` of the status), beside an inlet at 40 m/s:

| Case | `compressible` | `low_mach` |
|---|---|---|
| channel, 30 x 10 cells, SIMPLEC, `upwind` / `linear_upwind` | 8.1e-4 / 3.2e-3 m/s | not run |
| the same, SIMPLE | 1e-11 / 3.3e-3 m/s | not run |
| the widening of ADR 1704, viscosity 0.018, SIMPLEC / SIMPLE | 2.3e-3 / 1.9e-3 m/s | 4e-12 m/s / not run |
| the widening, inlet 80 m/s, viscosity 0.05, SIMPLEC | 3.0e-2 m/s | not run |

The error is small, at most 4e-4 of the inlet speed. The whole domain balances to 1e-12, because what one cell loses its neighbour gets. So no total shows it.

## Decision

**D1.** `VdSettings::pressure_upwind_of_flux`, case key `fluid.pressure_upwind = "predicted" | "flux"`. With `flux` the cell of `p_up*` and of `psi` is
taken by the sign of `v`. Boundary faces have one value and do not change. In `low_mach` mode the term does not exist and the key has no effect.

**D2.** Default `predicted`, bit-identical: steady results that count as converged would move.

**D3.** The upwind density of `density_faces` goes by the sign of `q` as well. That is a choice of interpolation, not a mass error, and stays.

## Checks

`crates/rcfd-api/tests/pressure_upwind_f1624.rs`. Hosted runs only.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S1 | the channel, `flux`, SIMPLE and SIMPLEC, `upwind` and `linear_upwind`, viscosity 0.02: the run converges, and its `continuity` | 1e-7 m/s | tol. | 1e-11, as `low_mach` | 1e4 | code verification |
| S2 | the same without the key, `linear_upwind`: `continuity` | at least 1e-4 m/s | this record | 3e-3 | 30 | code verification |
| S3 | S1 against S2, `linear_upwind`: the largest change of the speed | 1 percent of the inlet speed | this record | 0.1 percent: the imbalance is 1e-4 of the speed, and the flow passes 30 cells | 10 | code verification |
| S4 | `predicted` against a case without the key; `varden_ideal_hash.rs` | same bits | D2 | equal | exact | code verification |
| S5 | in time, the channel, 20 steps of 1e-3 s, `flux`: the largest departure from uniform temperature and density is finite and the run ends at its end time | as stated | D1 | as stated | exact | code verification |

Committed mutation: the sign of `q` with `flux`; S1 must fail.

Done if every row holds. Not covered: a moving mesh by a check of its own (`q` and `v` are both relative to the moving faces there), a flow above the
speed of sound, and what the key would move as a default.

## Addendum 1: the code (2026-12-28)

Built as registered. A case with constant density refuses the key like the other keys of the gas. No existing test, golden, patch or count was edited.
**No test has run**; the results follow with the pull request.

## Addendum 2: results (2026-12-28)

Hosted Windows run 52195160951. Every row holds. The committed mutation has not run yet.

| Row | Result | Limit |
|---|---|---|
| S1 | worst cell 7.5e-12 to 2.6e-11 m/s, all four runs converged | 1e-7 m/s |
| S2 | 3.2e-3 (SIMPLEC) and 3.3e-3 m/s (SIMPLE) | at least 1e-4 m/s |
| S3 | the speed moves by 1.9e-5 and 2.9e-5 of the inlet speed | 1e-2 |
| S4, `varden_ideal_hash.rs` | same bits | same bits |
| S5 | ends at 0.02 s, all values finite | as stated |

A second run, 52202451619, on the code with amendment 2 of ADR 1704 gives the same numbers.

### For the lead: roadmap entries

Proposed status: done, once the committed mutation has failed as it must.

> ADR 1705, 2026-12-28, done on condition that the committed mutation fails as it must in the pull request: with fluid.pressure_upwind = "flux" the mass of every cell closes in a converged run of the variable-density solver, to 3e-11 m/s where it was 3e-3 m/s; off by default.
