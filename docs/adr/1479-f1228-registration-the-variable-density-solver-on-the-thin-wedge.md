# ADR 1479: F-1228 registration: the variable-density solver on the thin wedge

REGISTERED 2026-12-24, before any code or run of F-1228. Brief: `docs/adr/briefs/f1228-wedge-density.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-127.

## What is known

ADR 1195's rows B2 and B10: `VarDensitySolver`, low-Mach, uniform 300 K, `rho` 1000, `mu` 1, exact Poiseuille start, on wedges of 2 and 10 degrees (20 x 8 x 1 cells, side planes `Symmetry`), 200 steps of 0.01 s. Both are non-finite from step 6. In the VOF host the same flow diverged because the pressure acts through the mean `a_p` of the three component diagonals, which the side planes raise 1149 times (2 degrees) and 47 times (10 degrees) above the axial and radial ones; ADR 1196 cured it there by one coefficient per component.

F-127 is partial. Its open points: the venturi, the bubble column, Euler-Euler, and the VOF wedge at nr 16, which still diverges with ADR 1196's option. Only the last touches this item: nr 16 is therefore measured here, without a limit. F-1234 asks for the same coupling in all three single-phase kernels; what is built here covers its variable-density part only.

By reading, F-1333 is not the cause: `effective_pbc` closes every `symmetry` face at any angle since ADR 0005. Row Z checks it.

## The hypothesis

In `iterate` the solver forms, for each component `k`, `a_kk u_k = H_k - V g_k` with `g = grad p`, and then puts the mean `a_p` in place of `a_kk` in three places:

1. `HbyA_k = H_k / a_p`, without the correction of ADR 0010 (`component_diag_correction`, default off);
2. the face coefficient of the pressure equation, `V / a_p`, with `simplec` `V / (a_p - H1)`, `H1` the mean of the off-diagonal sums;
3. the cell correction with the same coefficient.

Where the diagonals differ 1000 times, the pressure acts on the axial and radial velocity 1000 times too weakly.

## Part A: one switch at a time, no library change

The set-up of B2 and B10, copied. Each row changes one thing. "W" is ADR 1195's limit: finite at each of 200 steps, largest Courant number `<= 1`.

| Row | Switch | Candidate |
| --- | --- | --- |
| A0 | none | reproduces ADR 1195 |
| A1 | side planes hold the exact velocity instead of `Symmetry` | the inflated diagonal, at the same mesh |
| A2 | `dt` = 2e-7 s (at 10 degrees 5e-6 s) | the same, `nu dt / w^2` below 1/4 |
| A3 | `component_diag_correction` on | place 1 alone |
| A4 | `simple` in place of `simplec` | `H1` and the lagged pressure part |
| A5 | `alpha_u` = 1 | relaxation inside a step |
| A6 | `Upwind` for velocity, energy, density | convection and density schemes |
| A7 | linear solvers to 1e-12, 5000 iterations | unconverged linear solves |
| A8 | `max_inner` 5 and 100 | too few inner iterations |
| A9 | a flat layer: box of the wedge's length and radius, one cell of the wedge's axis-cell width `w` thick, planes along the axes, half-channel profile | the wedge shape: if the flat layer diverges too, angle and taper are not needed |
| Z | A0, steps 1 to 5: flux through `ymin`, `zmin`, `zmax` | F-1333's open planes |
| T | A0, steps 1 to 5: largest change of temperature and density | energy and density coupling |
| G | A0, step 1: change of `u` from one inner iteration to the next, printed | where the growth starts |

## Part B: the opt-in

`VdSettings::per_component_rau`, `false` by default; with `false` no existing expression is changed. With `true`, per active component

    rAU_k = V / a_kk,    rAtU_k = V / max(a_kk - H1_k, 1e-3 a_kk)  (simplec)  or  rAU_k  (simple),
    HbyA_k = H_k / a_kk - (rAU_k - rAtU_k) g_k,    u_k = HbyA_k - rAtU_k (grad p_new)_k,

and on a face with unit normal `n`, projecting the same equation as ADR 1196 does, every place that took `interp(rAU)` or `interp(rAtU)` takes `sum_k n_k^2 interp(rAU_k)` or `sum_k n_k^2 interp(rAtU_k)`: the pressure coefficient, the `simplec` flux term, and the old-flux term of a time step. With equal diagonals the formulas are the present ones. `component_diag_correction` has no effect with it, as in ADR 1196. With gravity the solver uses reconstructed forces, for which this is not derived: the option together with gravity is refused by name. No case key: the lead's F-1234 decides on one for the whole family.

The three places can be switched one at a time by mutations of the option: Q1 the option is not read; Q2 the face coefficients stay averaged; Q3 the cell correction stays averaged; Q4 `HbyA_k = H_k / a_p`. In ADR 1196, Q4 was not caught by W alone and `E(8)` rose to 0.48. So `E(8)`, the largest error of the axial velocity over `2U` for `0.03 <= x <= 0.07`, has a limit here.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| A0 | base, both angles | non-finite at step 6 | ADR 1195 | step 6 | exact | code verification |
| A1 | exact sides, both angles | W | ADR 1193, 1195: stable in VOF | finite | none | code verification |
| A2 | small step, both angles | W | ADR 1195 D2 | finite | none | code verification |
| A3 to A8 | each switch, both angles | first non-finite step and Courant number recorded; read by the rule below | - | A4 to A8 diverge; A3 open | - | code verification |
| A9 | flat layer at `w` of 2 and 10 degrees | as A3 | hypothesis | diverges | - | code verification |
| Z | flux through the three planes over inflow | `<= 1e-14` | they are prescribed | 0 | - | code verification |
| T | change of T over 300 K, of density over 1000 | `<= 1e-6` | T is uniform; the energy equation has no source | 1e-9 | 1e3 | code verification |
| B2, B10 | the option, both angles | W | roadmap | finite, Courant 4e-2 | 25 | code verification |
| E | the option: `E(8)`, both angles | `<= 3e-2` | ADR 1196: 8.4e-3 and 2.8e-3 with VOF | 1e-2 | 3 | solution verification |
| M | the option: largest imbalance of the total flux over inflow, steps 1 to 200 | `<= 1e-6` | pressure solver at 1e-3 relative, 30 inner iterations | 1e-9 | 1e3 | code verification |
| F | the option on A9's flat layers | W | as B2 | finite | - | code verification |
| N16 | the option at nr 16, both angles; W and `E` printed | - | ADR 1196: VOF still diverges | open | - | code verification |
| Q | the option where all diagonals are equal (lid cavity 12 x 12, walls all round, `simple` and `simplec`, 50 iterations): difference to the present path, relative | `<= 1e-10` | the formulas coincide | 1e-13 | 1e3 | code verification |
| R | option and gravity | refused by name | design | as said | exact | code verification |
| D | default: B2 for 5 steps, the cavity, `varden_ideal_hash` and `baseline_hashes`, equal bits to the base | equal | the lead's rule | equal | exact | unchanged default output |
| X | `rcfd-fv` suite, and the `rcfd-api` tests that use the solver | no failure that the base does not have | the lead's rule | 0 | exact | unchanged default output |

D for B2 and the cavity compares with hashes taken from the base commit before the library is changed.

Mutations Q1 to Q4 must each fail B2, B10 or E. Q1 and Q4 are committed as patches.

Tests: `crates/rcfd-fv/tests/wedge_density_f1228.rs`.

## How the cause is decided

**Located in the averaged diagonal** if A0 reproduces, A1 and A2 are met, B2 and B10 are met, and Q2 or Q3 brings the divergence back: then the same mesh, sides, step and schemes diverge and do not diverge by this one term.

A candidate of A3 to A8 is **not the cause** if it diverges at either angle. One that meets W at both angles is reported beside the cause as a second way to stay finite, with its `E(8)`; it does not undo the finding. If B2 or B10 is missed, the averaged diagonal is **not the whole cause**, and the rows A3 to A9 and G name what is left.

## Decision rule

**done** if the cause is located by this rule or B2 and B10 are met, and A0, Z, T, Q, R, D and X are met. **partial** if B2 or B10 is missed and no cause is located, or if one of Q, R, D or X is missed. Every other miss is recorded as a miss and does not change the verdict. Limits are not changed after a run.

Size (agent): done; 0; 0; 0; 200000

## Not covered

`simple`, `piso` and `pimple` of constant density, a case key (F-1234); gravity with the option; the compressible mode with the option beyond the unchanged defaults; meshes finer than nr 16.

## Amendment 1 (2026-12-24, before the runs it governs)

Seen so far: parts A and B and the four mutations. Z and T are missed on the base, because by step 2 its flow is a thousand times faster than the inflow both are measured by (figures in the addendum). They stay missed. Two rows are added, on a flow that stays bounded:

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| Z2 | the option, both angles, steps 1 to 200: flux through the three planes over inflow | `<= 1e-14` | as Z | 1e-16 | 100 | code verification |
| T2 | the option, both angles, steps 1 to 200: change of T over 300 K, of density over 1000 | `<= 1e-6` | as T | 1e-9 | 1e3 | code verification |

They do not replace Z and T in the decision rule.
