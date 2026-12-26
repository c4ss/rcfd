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

## Amendment 1 (2026-12-25): the cause, before the tests are written

Hosted run 51814365664 (ubuntu-24.04), the runs of the table above, with a print added to the kernel on the runner only. State after 3000 iterations; "own" is the residual over the component's own variation, the reported `reference` norm:

| Run | own x | own y | own z | z numerator | z denominator | largest `u_z` (m/s) | first at 1e-10 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| sector, key | 2.1e-14 | 8.3e-15 | **1.8e-7** | 2.6e-12 | **1.5e-5** | 1.4e-6 | never |
| the same, `scaled` | equal bits | equal bits | equal bits | | | | **232** |
| the same, linear solvers 1e-8 | 4.3e-16 | 9.4e-16 | 4.5e-9 | 6.5e-14 | 1.5e-5 | 1.4e-6 | never |
| sector, key off | 2.7e-14 | 9.9e-15 | 1.4e-10 | 3.6e-12 | **2.6e-2** | 2.7e-3 | 349 |
| sector, `simple` | 3.5e-16 | 8.7e-16 | 8.4e-17 | 1.2e-21 | 1.5e-5 | 1.4e-6 | 732 |
| annulus, key | 2.2e-16 | 2.2e-16 | 1.2e-16 | 1.5e-20 | 1.3e-4 | 1.4e-6 | 538 |
| annulus, `simple` | 1.2e-15 | 1.2e-15 | 4.5e-8 | 5.7e-12 | 1.3e-4 | 1.4e-6 | never |
| the same, `scaled` | | | | | | | 207 |

**The cause is H1, the norm.** x and y are at 1e-13 or below from iteration 500 on. Only z stands. It has almost no flow of its own: 1.4e-6 m/s beside 38 m/s. (I had written "exactly zero"; it is this small discrete flow, the same in all converged runs.) A numerator at noise level is divided by that. Changing the norm alone, with equal bits in the velocity, takes the stall away.

**Why the default converges and the key does not.** The noise in z is the same in both, 3e-12 to 1e-11. The default has a denominator 1700 times larger, because its false flow is there: `u_z` of 2.7e-3 m/s, the error that the key removes. The default passes 1e-10 once, on its way down, and then stands at 1.3e-10 to 3e-10 itself.

**The others.** H2, H3, H4: out by their rows, x and y do not stand. H5: out, the annulus without a pair stalls with `simple`. H6 sets the size of the noise: tighter solvers lower the stall by a factor of about 100, which is the letter of its row, but the run still never reaches 1e-10. By the rule stated under the candidates, the cause is the one whose removal alone takes the stall away: H1.

**Remedy: no code.** `solver.residual_norm = "scaled"` exists ([ADR 0023](0023-wave17a-convergence.md)). T2 is the sector with the key and this norm. No registered result of ADR 1539 changes. The text of the two keys in `docs/case-schema.md` gets the cause and the advice.

T3 stays as registered, at the iteration where T2 stops. From the decay of 8 % per iteration I now expect about 1.2e-8 there, just over the limit, because `scaled` divides y by a number 15 times larger and so stops earlier at the same target. If it misses it is recorded as a known miss. Added:

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| T4 | T3 after 3000 iterations | `<= 1e-8` | tolerances.md, two routes | 1.7e-13 | 1e4 | code verification |
| T5 | the control changes the number only: velocity, pressure and flux after 3000 iterations with `reference` and with `scaled` | equal bits | the claim "removes only it" | equal | exact | code verification |
| T6 | the false flow makes the denominator: largest `u_z` without the key over that with it | `>= 100` | run above, 1900 | 1900 | 19 | code verification |

**Mutation**: the `scaled` norm divides each component by its own scale again. T2 must fail.

## Addendum 1 (2026-12-25): results

**The flow converges with the key; the reported number does not.** The `reference` norm divides each velocity component by its own size, and the axial one is almost zero in this case. With `solver.residual_norm = "scaled"`, which changes the reported number and no bit of the flow, the sector with the key reaches 1e-10 after 232 iterations. No code of the solver changes.

Hosted run 51815665105, ubuntu-24.04, release (diagnosis: 51814365664, amendment 1).

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| T1 | `>= 1e-8` | 1.82e-7 after 3000, never converged | yes |
| T2 | `res_u <= 1e-10` within 3000 | after 232; 1.3e-15 after 3000 | yes |
| T3 | `<= 1e-8` | 1.16e-8 where T2 stops | **no** |
| T4 | `<= 1e-8` | 1.7e-13 after 3000 | yes |
| T5 | equal bits | velocity, pressure and flux equal | yes |
| T6 | `>= 100` | 1970: 2.70e-3 against 1.37e-6 m/s | yes |
| Mutation | T2 fails | it does: `res_u` 1.0e-7 after 3000 | yes |

B1 runs in the required check of the pull request; its result stands there.

T3 is the expected miss: `scaled` divides by a larger number, so the same target stops the run earlier. A user who wants the last digits sets a lower target. T3 stays as an ignored known miss; T4 shows that the converged flows agree.

**Is it a weakness of the key?** No. `simple` stalls in the full annulus for the same reason, and the default would too: it stands at 1.4e-10 and passed 1e-10 only because its false axial flow, 2000 times larger, stands in the denominator.

Registered results of ADR 1539 that change: none. The text of both keys in `docs/case-schema.md` now names the cause and the remedy.

### What is not proven

- One geometry and one flow. Elsewhere a stall with the key may have another cause.
- With the `reference` norm the stall lies at 2e-7 to 7e-7, near the default tolerance of 1e-6. A case with still less flow in one component could miss the default tolerance too. Not measured.
- Why the noise in z dies out in some runs (`simple` on the sector) and stays in others was not looked into. The tolerance of the linear solvers sets its size.

Existing tests, goldens and mutation patches edited: none. Settings, registry rows and inventories: none added.

Verdict by the registered rule: **partial**, because the rule asks for T3 and T3 missed by 16 %. The acceptance of F-1428 itself does not ask for T3: the cause is named, and the sector reaches 1e-10 with the key.

Size (actual): partial; 1; 1; 0; not measured

## Open questions for the maintainer

Q1. Should `solver.simplec_wall_compensation` be on by default? This is Q1 of ADR 1539 again; the stall was the reason to wait. (a) No, opt-in with SV313. (b) On for every steady `simplec` case with a force. Recommendation: **(b)**, as an item of its own. The default is a wrong fixed point, and the stall is no defect of the key. What then moves, from ADR 1539:

| What moves | What it needs |
| --- | --- |
| `baseline_hashes.rs`, `heated-simplec`: `7d35b1f2f7fcc4b7` becomes `3e77e7c5808fd8aa` | an approved new value |
| `pressure_interp_f246.rs`: `t2_t3_c1_without_correctors`, `t2_t3_c2_with_a_corrector` | the tests set the library key too |
| `laminar_restart_f1317.rs`: `br_the_wall_pressure_of_an_oblique_driver_needs_the_ratio` | the test sets the key to `false`, where the ratio is read |
| `revolved_sector_w45b.rs`: `g5_solid_body_rotation_sector_against_the_full_annulus` | **new: one line, `residual_norm = "scaled"`**; not run for the annulus with the key and this norm |
| stored runs of the two heated cavities in `example-projects` and `example-projects-linux` | stored anew: Nu 1.11879 to 1.11877, 2.25718 to 2.25701; velocity up to 0.47 % and 0.89 % |

Before (b), the shipped steady `simplec` cases with a force should be run once with the key, to see whether each still meets its own tolerance.

Q2. Should `scaled` become the default norm? (a) No. (b) Yes. Recommendation: **(a)**. It changes the iteration at which every steady run stops, and so every stored steady result; the option and its text are enough.

## For the lead: roadmap entries

> Note and status: `docs/roadmap/proposals/1560-F-1428.json`.

## Addendum 2 (2026-12-26): Q1 answered

The key is on by default through the value `auto`, except in cases with a face of fixed pressure. What a user sees and how to get the old behaviour: [ADR 1565](1565-f1428-registration-a-residual-norm-that-knows-what-rounding-can-resolve.md), addendum 2. `scaled` did not become the default norm (Q2).
