# ADR 1560: F-1428 registration: why the momentum residual stalls with the compensated wall

Status: **REGISTERED 2026-12-25, written before any code of F-1428 and before any run.** Results go in addenda at the end; nothing above them is changed after a run.

Brief: `docs/adr/briefs/f1428-simplec-wall-stall.md`. Rules: `docs/process/agent-rules.md`, version 8. Deps: F-1419 ([ADR 1539](1539-f1419-registration-simplec-with-a-body-force-comes-to-rest.md)).

Size (agent): done; 1; 0; 1; 200000

## The finding to explain

Test G5 of `revolved_sector_w45b.rs` ([ADR 0117](0117-wave45c-cyclic-partner-coefficient-in-h1-on-the-fan01-path.md)): solid-body rotation in an annulus, `mrf` zone all, `simplec`, `tolerance_u` 1e-10. ADR 1539 measured the reported momentum residual `res_u`:

| Case | key off | key on | `simple` |
| --- | --- | --- | --- |
| 40 degree sector, periodic seams | 1e-10 after 349 | 3e-7 to 6e-7 from 500 to 6000 | 1e-10 after 732 |
| full annulus | 1e-10 after 316 | 1e-10 after 538 | 1e-8 to 3e-8 up to 6000 |

`res_p` is 1e-13 in the stall. `simple` has no compensation and no lagged ratio and stalls too, in the case without seams. So whatever holds the residual need not be in the compensation.

## What the code says

- `res_u` is the largest over x, y and z of `sum|b - A x| / sum(|A x - A xbar| + |b - A xbar|)`: **each component is divided by its own variation**.
- In this flow `u_z` is exactly zero: symmetry planes at both ends, nothing drives it. What is left in z is noise, divided by noise. [ADR 0023](0023-wave17a-convergence.md) found stalls of this kind in ducts and added `solver.residual_norm = "scaled"` (one common scale for all components). The norm is only reported; it does not enter the iteration.
- The compensation is `(rAtU - rAU) f_n |S|` with the `rAtU` and `rAU` of the same iteration as the pressure equation, and a wall gradient `f_n` without a lagged factor. Read, it uses no coefficient of another sweep. Its only lagged input is the force, which `Simulation::step` evaluates from the velocity before the iteration, with the key and without.
- The momentum equation is solved to 1e-3 of its initial residual or 1e-12 absolute, the pressure equation to 1e-3 or 1e-14.

## Candidates and the run that tells them apart

All runs: the G5 case with the key, 3000 iterations, on the sector unless stated. Printed every 250 iterations: for each component the numerator, the reference denominator and the common scale (`ResidualParts`); the largest change of each component in the iteration; the largest `|u_z|`.

| Id | Candidate | Telling run | It is the cause if |
| --- | --- | --- | --- |
| H1 | the norm: z has no flow, its residual is noise over noise | components apart; then the same run with `residual_norm = "scaled"`, which changes the reported number and nothing else | x and y are at or below 1e-10 while z holds the maximum; the fields of both runs have equal bits; the second converges |
| H2 | a limit cycle in a lagged term | the change of x and y per iteration | x or y keep changing by more than 1e-10 of `Omega r_out` |
| H3 | the compensation uses a coefficient of another sweep than the pressure correction | the same x and y numbers, and the key off at the same iterations | x or y stand above 1e-10 with the key and not without |
| H4 | the explicit rotation source | as H2: the source has no z part and acts in x and y only | x or y stand above 1e-10 |
| H5 | the periodic pair | the full annulus with the key and with `simple`, components apart | the annulus shows no component that stands |
| H6 | the tolerance of the linear solvers | `momentum_rel_tol` and `pressure_rel_tol` 1e-8, absolute limits 1e-20 where a key exists | the stall goes or falls by a factor of 100 |

**My estimate: H1**; x and y below 1e-10 before iteration 700. H6 may set the size of the noise in z, and so may be the reason why one run stalls and another does not. Then the two are separated by asking which one, removed alone, takes the stall away.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| T1 | negative control: the stall is reproduced: `res_u` of the sector with the key after 3000 iterations | `>= 1e-8` | ADR 1539 | 4e-7 | 40 | code verification |
| T2 | control that removes only the named cause: the sector with the key converges | `res_u <= 1e-10`, `res_p <= 1e-9` within 3000 iterations | acceptance of F-1428 | 600 iterations | 5 | code verification |
| T3 | T2's velocity against the sector with `simple`, over `Omega r_out` | `<= 1e-8` | tolerances.md, two routes | 1e-10 | 100 | code verification |
| B1 | every run without the key; `baseline_hashes`, `simplec_wall_force_f1419` (both), `revolved_sector_w45b` | pass, unedited | rule 3 | pass | exact | unchanged default output |

Amendment 1 follows the diagnosis: it names the cause, says how T2 removes it, and whether any code changes. If H1 holds, no kernel code changes. If a change is needed, it acts only with the key, and the amendment lists the results of ADR 1539 it touches.

**Mutation**, committed beside the test: it plants the named cause again, or takes the control away. T2 must fail.

Runs: hosted only, one job at a time, at most 6 job hours together.

## Decision rule

**done** if one candidate is named by its row above, T1 to T3 and B1 are met and the mutation is caught; or if it is shown by a run why 1e-10 cannot be reached. **partial** if more than one candidate remains. The default of the key is not decided here.
