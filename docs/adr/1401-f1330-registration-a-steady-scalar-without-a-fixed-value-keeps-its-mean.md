# ADR 1401: F-1330 registration: a steady scalar without a fixed value keeps its mean

Status: **REGISTERED 2026-12-23, written before any code of F-1330 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1330-closed-scalar.md` ([the brief](briefs/f1330-closed-scalar.md)) under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1330-closed-scalar` at c5e303f3e, the final tip of F-1317. Scratch folder `E:/projects/cfd/w49i-work/f1330-scratch`.

Size (agent): done; 0; 0; 0; 300000

## Acceptance, by clause

- **a** a steady run with a passive scalar in a closed domain without any fixed value keeps the volume mean of its start to round-off and converges, or is refused with the reason before it starts;
- **b** runs with a fixed value keep their bits;
- added by the lead: **c** `rcfd check` says it at the key; **d** the energy equation with all walls adiabatic, P1 radiation and the electric potential are looked at for the same drift, and shown sound or treated the same; **e** an existing test or golden that would change is reported with its text.

## What is known, from ADR 1395 and from the source

One run (ADR 1395, `log/03-measure.log`): the lid-driven cavity with `[scalars.c]`, diffusivity 0.1, start 0.5, nothing else. The scalar went to -5.6e31 in 2000 iterations and beyond the range of numbers in 20000. The exact solution is 0.5 in every cell.

From `crates/rcfd-fv/src/scalar.rs` and `crates/rcfd-api/src`:

- The sweep is conservative, so in a closed domain the columns of its matrix add up to zero: the matrix is singular, whatever the flux. The default of `scalars.<n>.relax` is 1, so nothing is added to the diagonal, and a singular system goes to the linear solver (BiCGStab with ILU(0)) once per iteration.
- With `relax` below 1 the matrix is regular, and the sum over the cells of diagonal times value is kept. That is a weighted mean, not the volume mean.
- The normalised residual divides by the variation of the field. The solution without a source is uniform, so numerator and denominator are both rounding: the run cannot meet its tolerance, whatever the level. ADR 1395 saw this in row C1 too.
- A net source, or gradients at the walls that do not add up to zero, has no steady solution at all.

**The other equations, by reading:**

| Equation | Level without a fixed value | To be shown |
| --- | --- | --- |
| energy, steady, all walls adiabatic | the same sweep; `energy.relax` is 0.9 by default and may be 1 | runs E1 to E3 |
| P1 radiation | the absorption adds `a V` to every diagonal, so the matrix is regular if `a > 0`, reflecting walls included | `a = 0` with scattering is accepted (`radiation.rs`, check); with reflecting walls only, the matrix is then singular, though `G` does not act on the temperature; run E4 |
| electric potential, `[electric]` | a case without a patch of `electric = "potential"` is refused. A conducting region cut off by insulating solids still has no level | run E5 |
| electric potential of a `lorentz` source | the first conducting cell is held if no patch has a potential | the same cut-off region, by reading |
| temperature of solids in a prescribed flow | as energy | run E3 |

## Stage 1: diagnosis, before the design is fixed

On the program of the base, one run each, 5000 iterations or convergence. Recorded: volume mean, smallest and largest value, residual, and the final state of the linear solver where it can be read. A reason is not named as the cause before the run that tells it from its rival.

| Run | Case | It tells |
| --- | --- | --- |
| D1 | the cavity above, `relax` 1 | the drift again |
| D2 | the same, `relax` 0.9 | whether the singular matrix is the cause: then no drift |
| D3 | D1 with `equation = "diffusive"` (symmetric matrix, CG) | whether BiCGStab is needed for the drift |
| D4 | D1 with a start that varies in x between 0 and 1 | drift of the mean from a start that is not uniform |
| D5 | a channel with an inlet and an outlet, neither with a fixed scalar | whether an open domain without an inlet value drifts too |
| D6 | D2 with a uniform source | the size of the drift that a missing balance gives |
| D7 | the channel of row C1 of ADR 1395: inlet value 1, nothing else fixed, start 0.5 | the noise of both residuals at a uniform solution that has a fixed value |
| E1 | the cavity with energy, all walls adiabatic, start 300 K, `energy.relax` 0.9 | energy, default |
| E2 | E1 with `energy.relax` 1 | energy, singular |
| E3 | solid beside fluid, prescribed flow, all walls adiabatic, 0.9 and 1 | solids |
| E4 | P1, all walls reflecting: `a` 1e-3, and `a` 0 with scattering 1 | P1 |
| E5 | two conducting parts with an insulating solid between them, potential on one side only | electric |

## Design, to be settled by an amendment after stage 1 and before any code

**D1, which scalars.** Steady, transported (not algebraic, not the balance species). Whether a value or a sink of the case sets the level is decided by `weakest_level` of ADR 1395 (amendments 4 and 5), which the restart file uses too. This item treats its class `Start`, nothing that can set the level. A scalar of the class `Open`, where chemistry or a user function may set it, is left as it is.

**D2, closed domain, sources in balance: the mean is kept.** Such a scalar is solved to its solution of the same mean: the singular system is made regular in a way that does not change the solution, and the volume mean of the start is restored after each sweep by a uniform shift. This applies to these scalars only.

**D2a, a run that has reached the answer says so.** The residual of a uniform solution is rounding over rounding, so the run never ends as converged, whatever its level; a scalar with one fixed value has the same fault (row C1 of ADR 1395: residual near 5e-3 at the exact solution). The residual itself is not changed, neither its value nor its record. Added is a second way to count a scalar as converged: its backward residual of ADR 0023, `sum|b - A x| / sum(sum|a||x| + |b|)`, which does not divide by the variation, is at the level of rounding. A case that converges today meets the old test first or at the same iteration, unless the new one is met earlier; then it would end earlier with other bits. So the new test counts only when the variation of the field is itself at the level of rounding, that is when the old residual has no meaning. Its two thresholds are fixed by an amendment after stage 1, from the noise of runs D2 and D7, before the code.

**D3, sources not in balance: refused** before the run, at the key, with the net source in the message.

**D4, open domain without an inlet value**: decided by D5. If it drifts it is refused or gets the treatment of D2; if not, it stays. `rcfd check` warns at `scalars.<n>.boundaries` in either case.

**D5, the other equations**: an equation that drifts gets D2 and D3; one that does not is shown by its run and stays as it is, bits included.

**D6, transient runs** are not changed: the time derivative makes the matrix regular and keeps the volume mean.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A1 | a | D1 and D4 with the new program: relative change of the volume mean, at every iteration | <= 1e-12 | tolerance table, "only rounding separates the two" | 1e-15 | 1000 | code verification |
| A2 | a | the same: largest distance of a cell from the start's mean when the run ends, over the mean | <= 1e-8 | tolerance table, "Same discrete problem by two routes" | 1e-12 | 1e4 | code verification |
| A3 | a | the same: the run ends converged, before its iteration cap | converged | acceptance | converged | exact | code verification |
| R1 | a, lead | a run that has reached a uniform answer ends as converged: D1 with the new program and D7 | converged, with every cell within 1e-8 of the answer | the lead's word; tolerance table, "Same discrete problem by two routes" | converged; 1e-12 | exact; 1e4 | code verification |
| R2 | b, lead | cases that converge today, with a scalar, species or energy (at least six, among them the existing tests of `scalars.rs`, `user_scalars.rs`, `zone_sources.rs`): number of iterations, every recorded residual and the end fields, old program against new | 0 differing bits, equal iteration count | the lead's word; "Bit-identity" | 0 | exact | unchanged default output |
| R3 | lead | negative control: a nearly uniform scalar that has not reached its answer (D1's start with a deviation of 1e-6 in one cell) does not count as converged while a cell is further than 1e-8 of the mean away | not converged | row R1 | not converged | exact | code verification (negative control) |
| A4 | a | a scalar with sources in balance (`source_expression` of zero mean, `equation = "poisson"`), against the closed form cos(pi x): order over three meshes | 1.5 to 2.5 | tolerance table, "Observed order of accuracy" | 2 | 0.5 | code verification |
| A5 | a, c | net source: `rcfd check` and `rcfd run` refuse it at the key, with the net source, before the first iteration | refused | acceptance | refused | exact | code verification |
| A6 | c | `rcfd check` for D1 and D5: the message is at the key of the scalar and says that no value is fixed and what the run does | as said | the lead's word | as said | exact | code verification |
| B1 | b | a scalar with a fixed value on a patch, in a zone, with a sink only, and the balance species: old program against new, 50 iterations | 0 differing bits | acceptance; "Bit-identity" | 0 | exact | unchanged default output |
| B2 | b | transient closed scalar, old against new | 0 | the same | 0 | exact | unchanged default output |
| E | d | each equation of the table: sound (mean within 1e-12 of the start, or level set by the equation), or A1 to A3 for it | as said | the lead's word | - | - | code verification |
| S | e | every existing test, golden and shipped case with a steady scalar, species or energy equation without a fixed value, listed and run unedited | unchanged; if one would change I stop with its text | rule 2 | see below | exact | unchanged default output |
| H | b | `baseline_hashes` | unchanged | rule 3 | unchanged | exact | unchanged default output |

**Read for S**: none of the shipped TOML cases has a scalar without a fixed value; two test inputs of `rcfd-mcp` (`f05.toml`, `f07.toml` of `validate_case_feature_rules_f1116`) have energy and no fixed temperature, and are validated only. In Rust tests a scalar without a fixed value appears in `cht_case.rs` (609), `f249_warm.rs` (372), `udf_hooks_w38a.rs` (484, 533) and `turbulent_restart_f1314.rs` (618); from the source each asserts a refusal, and the first three hold on the text of a message (`scalars`, "no 'scalar_source' export"); the runs of S must confirm them. A new warning in the answer of `rcfd check` can also reach a golden.

**Mutations**: MU1 the mean is not restored; MU2 the second convergence test is gone (R1); MU5 the second test counts whatever the variation (R3 or R2); MU3 a net source is not refused; MU4 the scalar with a sink counts as one without a level.

## Decision rule

**Done** if every row is met. **Partial** if an equation of clause d drifts and cannot be treated here; it is then named on the page and in `rcfd check`.

## Not covered

Compressible, variable-density and coupled flow; a species whose level is set by chemistry alone; how fast such a run converges.

## Open questions for the maintainer

None.

## Amendment 1 (2026-12-23, after stage 1; no code of F-1330 written)

### Stage 1, on the program of c5e303f3e

Each run once, 5000 iterations or convergence at 1e-10 (`log/01-stage1`, `log/02-e5b`). D4b, E3b and E5b were added while the cases were written and are diagnosis only. "Drift" is the change of the volume mean over its start.

| Run | Largest drift | End |
| --- | --- | --- |
| D1 closed, `relax` 1 | 4.8e67, above 1e-12 from the first iteration | grows, never converged |
| D2 the same, `relax` 0.9 | 5.9e-13 | 0.5 everywhere (range 1e-12), residual 2.4e-3, never converged |
| D3 `equation = "diffusive"`, `relax` 1 | 1 | **falls to 2e-32 and counts as converged after 180 iterations** |
| D4 start varying in x, `relax` 1 | 1.2e69 | grows |
| D4b the same, `relax` 0.9 | 2.2e-3 | uniform at 0.50104 instead of 0.5, never converged |
| D5 channel without an inlet value, `relax` 1 | not a number | NaN after 1269 iterations, no failure reported |
| D6 source 1, `relax` 0.9 | 1.6e3 | grows by about 0.16 per iteration |
| D7 channel with inlet value 1 | - | 1 everywhere (range 1.4e-13), residual 5.0e-3, never converged |
| E1 energy, adiabatic, `relax` 0.9 | 6.0e-13 | 300 K, residual 2.4e-3, never converged |
| E2 the same, `relax` 1 | 2.0e-3 | 299.4 K |
| E3 solid and fluid, `relax` 0.9 | 1.5e-15 | 300 K, residual 0.45, never converged |
| E3b the same, solid 400 K and fluid 300 K at the start | 0.12 | 390 K everywhere |
| E3, E3b, `relax` 1 | 1 | **temperature falls to 0 K and counts as converged after 179 and 197 iterations** |
| E4 P1, all patches `symmetry`, `a` 1e-3 | 2.2e-8 | grows by 4.5e-12 per iteration |
| E4 `a` 0, scattering 1 | not a number | `G` grows, `T` is NaN after 91 iterations, no failure reported |
| E5 cut-off conductor without a current | - | its potential stays at the start value 0: sound |
| E5b the same with a current of 1 A into it | - | potential 1e17 after one iteration; a failure is reported in the end |

**Cause, by the rivals**: the singular matrix. Without the diagonal term of `relax` the mean drifts whatever the linear solver, BiCGStab (D1) or CG (D3); with it there is no drift from a uniform start (D2, E1). It keeps a mean weighted with the matrix diagonal and not the volume mean (D4b, E3b). The residual at a uniform answer is noise between 2e-3 and 0.5, with a fixed value too (D7).

### Design

**D1** as registered, for scalars and for the temperature of a steady run. The temperature has a level if a patch has `fixed` or `convection`, or a zone source on it has `kind = "fixed_value"` or a `linear_coefficient` above 0. It is open, and left as it is, with chemistry, particles that give heat, exchanger components or a user energy source.

**D2, holding the mean.** For these the relaxation is at most 0.9, which makes the matrix regular, and after each iteration a uniform shift brings the mean back to that of the start. The shift is made only when the mean is off by more than 1e-12 of the largest value, so a run that does not drift today, such as E1, keeps its bits. For the temperature the mean is weighted with rho cp per cell, so that an adiabatic box of solid and fluid ends at the temperature that keeps its heat; for one material this is the volume mean.

**D2a, reaching a uniform answer.** Replaces the backward residual of the registration, which is not needed: a scalar or temperature without any source, sink or prescribed gradient has reached its answer when it is uniform, boundary values included. It counts as converged if (largest - smallest) over cells and boundary faces is at most **1e-9** of the largest magnitude. Measured noise is at most 5e-12 at the end of these runs, so the margin is 200, and the limit lies below the 1e-8 of row R1. An inlet value that has not spread yet is seen through the boundary faces. The recorded residual does not change.

**D3, refused before the run**, at the key: (i) closed domain, net source with prescribed gradients or heat fluxes above 1e-8 of the sum of their magnitudes; a smaller remainder is rounding of the cell sums and is taken out uniformly; (ii) an open domain without any value, with any source or gradient, since its balance cannot be stated; (iii) P1 with `a = 0` and no wall that emits; (iv) a current into a conducting region that no patch with a potential touches, if the currents into that region do not cancel.

**D4, open domain without an inlet value and without a source** (D5 drifts): the mean of the start is held too, since every uniform value is an answer. The message says that the inlet has no value.

**D6**, transient runs, as registered: unchanged. `equation = "poisson"` is solved without a time derivative there too, so it may fall to zero like D3; this is reported as a finding and not touched.

**Clause c**: a setup warning at `scalars.<n>.boundaries`, `species.<n>.boundaries` or `energy` says that nothing fixes the level and that the mean of the start is held.

### Rows changed or added

A1 to A3 also for D3, and for E1, E2, E3 and E3b (row E), the last against the heat-weighted mean. D4 with the new program must end at the volume mean 0.5. P1 with `a` 1e-3: A1 and A3.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A7 | a, d | D5 with the new program: mean held, uniform, converged | as A1 to A3 | acceptance | as A1 | as A1 | code verification |
| A8 | d | (iii) and (iv) are refused at the key; E5 and a cut-off region with currents that cancel are not | refused; accepted | the lead's word | as said | exact | code verification |

R3 now reads: a start of 0.5 with one cell at 0.5 (1 + 1e-6) does not count as converged while its range is above 1e-9. R2 and B1 stay. **Mutations** MU2: the uniform test is gone (R1). MU5: the uniform test leaves out the boundary faces (D7 would count as converged at its start). MU6: `relax` is not limited (A1).

Risk for clause e: steady energy tests with adiabatic walls and a heat source or heat flux would now be refused, or end earlier. Row S runs them unedited; if one changes I stop with its text.

## Amendment 2 (2026-12-23, by the lead's word; no code of F-1330 written)

Default results stay bit for bit unless the maintainer says otherwise. So the design of amendment 1 is split.

**(a) Repaired without a key: today's answer means nothing.** **(b) Left as it is, with a warning and an opt-in key: today's run ends at a plausible answer that is off.**

**How the code tells them apart: by the set-up, never by a result.** For a steady scalar or temperature without a level (D1), before the first iteration:

| Set-up | Today | Class | What the code does |
| --- | --- | --- | --- |
| relaxation factor of its equation exactly 1, no net source | the matrix is singular; drift, 0, 0 K or NaN whatever the start | a | the mean of the start is held (D2) |
| closed domain with a net source, any relaxation | grows without end; no steady solution exists | a | refused at the key (D3 i) |
| open domain without a value, with a source or gradient, any relaxation | no steady solution can be stated | a | refused at the key (D3 ii) |
| P1 with `a = 0` and no emitting wall | NaN | a | refused (D3 iii) |
| net current into a cut-off conductor | 1e17 V | a | refused (D3 iv) |
| relaxation factor below 1, no net source | regular matrix; ends uniform, or balanced, at a mean weighted with the matrix diagonal | b | bits unchanged; warning; key |

The factor 1 is the test because `relax` adds (1 - r) / r of the diagonal: nothing at 1, and a definite amount below it. Class b includes P1 with `a = 1e-3` of E4 (2.2e-8 in 5000 iterations, `energy.relax` 0.9) and D5 with a factor below 1. The remainder of D3 (i) is taken out only where the mean is held.

**The key**: `solver.level_without_value`, values `relaxed` (default: class b as today) and `start_mean` (class b is treated like class a). It is left out of the case hash and of written cases at its default. It does nothing where a value, a linear sink or an open source sets the level.

**The warning of class b** in `rcfd check`, at the same keys as clause c: nothing fixes the level; the relaxation keeps a mean weighted with the matrix diagonal, not the volume mean, or for the temperature not the heat; the key that holds the mean of the start. Class a gets the warning that the mean of the start is held.

**The uniform test (D2a)** applies whatever the class: it ends runs earlier that today go to the iteration limit. The bits up to there stay. Tracked cases whose count changes are listed; a recorded count or an existing test that moves stops this item with its text, and so does a refusal that hits one.

### Rows changed or added

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A1' | a | A1 to A3 for D1, D3, D4 (`relax` 1), D5, E2, E3 and E3b (`relax` 1) at the default of the key; for D4b, E1, E3b (`relax` 0.9) and E4 with `a` 1e-3 with `start_mean` | as A1 to A3 | the lead's word | as A1 | as A1 | code verification |
| B3 | b | class b at the default: D2, D4b, E1, E3, E3b (`relax` 0.9), old program against new, up to the iteration at which the new one ends | 0 differing bits | "Bit-identity" | 0 | exact | unchanged default output |
| B4 | b | the case hash and the written case of a case without the key: old against new | equal | rule 3 | equal | exact | unchanged default output |
| A9 | c | the two warnings: class a and class b, each at its key, once; none for a scalar with a value, a linear sink or chemistry | as said | the lead's word | as said | exact | code verification |
| W | lead | a table for the maintainer: what moves if `start_mean` were the default, old and new end values, for D4b, E3b and every tracked case of class b | measured | the lead's word | - | none | solution verification |
| L | lead | every tracked steady case and test in class a or b or touched by the uniform test, found by a temporary log in the set-up while the suites run, not by reading | listed | the lead's word | - | none | unchanged default output |
| T1 | lead | transient closed cavity, `equation = "poisson"`, no value, start 0.5, today's program, 200 steps: one run | measured | the lead's word | falls to 0 | none | solution verification |

**Mutations**: MU7 class b is treated as class a (B3); MU8 the key does nothing (A1').

**Follow-up to propose** after T1: "A transient Poisson scalar without a fixed value keeps its mean". Acceptance: a transient run with `equation = "poisson"` and no value keeps the volume mean of its start to 1e-12 in every step, or is refused at the key if its source does not balance; runs with a value keep their bits.

## Amendment 3 (2026-12-23, code written and only compiled, nothing run)

Four points settled while writing the code:

1. A held equation with a relaxation factor of exactly 1 uses 0.9; a factor below 1 stays as the user set it, since it makes the matrix regular. Amendment 1 said "at most 0.9".
2. P1 with absorption adds a positive term to the matrix of the temperature, so a factor of 1 is no singular case there: class b whatever the factor. With P1 and a patch that is not `symmetry`, an adiabatic wall still exchanges radiation; that temperature counts as open and is left as it is, without a warning.
3. With P1 the uniform test also asks that in every cell the incident radiation equals the emission `4 n^2 sigma T^4` to 4e-9, four times 1e-9 for the fourth power.
4. The warnings are `SV305` (class a, or the key: the mean of the start is held) and `SV306` (class b), at `energy`, `scalars.<n>` or `species.<n>`. They need the case only.

R3 is run on the temperature with prescribed flow, solid 300.0003 K and fluid 300 K, because there no other equation can delay convergence and make the row empty. A cut-off region with currents that cancel must keep a finite potential: its largest magnitude stays below 10 times the voltage I L / (sigma A) of the currents.

## Amendment 4 (2026-12-23, after the first run of the new tests)

The first run met every row but the second half of A8 (10 of 11 tests, `log/10-new`): currents that cancel in a cut-off conductor. Its potential grew to 1e103 V in 50 iterations and was 0 everywhere after 200, so today's program has the same fault there, and I had only assumed that it was sound. The limit stays. The code now holds one cell of each such region at 0 V, which a potential without a reference allows; the currents and the heat do not depend on it. A cut-off conductor without a current keeps its bits. With that all 11 pass (`log/13-new`); the potential of the row lies between -0.13 V and 2.0 V, limit 2.88 V.

## Amendment 5 (2026-12-23, on merging a71c80fc5)

The two warnings are now `SV310` (the mean of the start is held; amendment 3 said `SV305`) and `SV311` (the relaxation keeps another mean; `SV306`), because `SV305` to `SV309` are taken by other items. Only the names change.

## Addendum 1: results (2026-12-23)

Tree: this branch with batches 19 and 20 (7dcfefaa8) merged. Old program: c5e303f3e, the base of the item. New program for the comparisons: the same F-1330 code before the merges.

| Row | Result |
| --- | --- |
| A1 | mean off by at most 9.2e-13 at any iteration (limit 1e-12), for D1, D3, D4, D5, E2, E3 and E3b, and with the key for D4b, E1, E3b and E4. The margin is 1.1 because the code shifts from 1e-12 on, as amendment 1 says |
| A2 | cells off the start's mean by at most 7.3e-10 (E3b), otherwise 5.3e-12; limit 1e-8 |
| A3, R1, A7 | all converge, D7 with a fixed inlet value too (183 iterations, cells 1 within 1e-8) |
| R2, B1 | 9 cases that converge today and 4 of row B1: 0 differing bits in fields and history, equal iteration counts |
| B2 | 3 transient cases, one of them `poisson`: 0 differing bits in 50 steps |
| B3 | D2, D4b, E1, E3, E3b at the default: 0 differing bits up to the end of the new run (180, 180, 180, 1, 123 iterations) |
| B4 | the hash does not change at the default; it does with `start_mean` |
| R3 | 300.0003 K beside 300 K: 44 iterations above 1e-9 without converging, then converged at 9.4e-10 |
| A4 | order 2.01 and 2.00 on 8, 16 and 32 cells; 183, 247 and 996 iterations |
| A5 | 7 set-ups refused at their key by the set-up; `rcfd check` and `rcfd run` for the source: exit 3, no iteration |
| A6, A9 | met; `rcfd check` prints `SV310` at `scalars.c`, exit 0 |
| A8 | first run missed (amendment 4), met since: -0.13 V to 2.0 V, limit 2.88 V |
| T1 | today's program: a transient `poisson` scalar falls from 0.5 to 1.4e-35 in 200 steps. Not changed here |
| H | `baseline_hashes` unchanged: 3 passed, 1 ignored |
| S | API 792 passed, solver 141, CLI 47, MCP 44, workspace 7, runner 3; 0 failed, 130 ignored. The whole solver suite passed before the merges (1363). Clippy and rustfmt clean |

On the first run on the tree with batch 20 the machine ran out of virtual memory; what that stopped was repeated and is not counted.

**Mutations**: 11 of 11 caught: MU1 to MU8, MU9 the cut-off region is not held at 0 V, MU10 the uniform test at 1e-5, MU11 volume instead of heat for the solid. MU5 was missed at first: the case of its test had not stayed uniform long enough to decide. I replaced it by a channel whose walls are at another value; there too the diffusivity had to go from 1e-14 to 1e-17 for the cells to stay uniform. No registered limit was moved.

### Row W, for the maintainer: what would move if `start_mean` were the default

| Case | Mean of the start | End today | End with `start_mean` |
| --- | --- | --- | --- |
| D4b, closed cavity, scalar x at the start, `relax` 0.9 | 0.5 | 0.50104 | 0.5 |
| E3b, solid 400 K (three times the heat capacity) beside fluid 300 K, `energy.relax` 0.9 | 375 K by heat | 390.28 K | 375 K |
| Tracked cases | - | none runs into it | none moves |

Only a start that varies in space moves; from a uniform start (D2, E1, E3) both end at the start within 1e-12.

### Row L: tracked cases and tests, found by a temporary log while the suites ran

- **Class a**: `f249_warm` (`scalars.c`), `turbulent_restart_f1314` (`scalars.dye`), `laminar_restart_f1317` (`scalars.c`). They test restart and seeding, and pass.
- **Class b**: `participation_checks_f1118`, `particles_case` pt14 and, in the MCP server, `excluded_role_f1117` and `region_roles_f1117`, all for the temperature. They check set-ups.
- **Refused**: one validated set-up of `region_roles_f1117` (a heat source with no value), whose test passes; and the second case of `r1b` in `laminar_restart_f1317`, a source of 1 with a sink of 0. The lead changed that source to 0 on batch 19 (a71c80fc5); the test had not reached `main`.
- **Touched by the uniform test**, so they may end earlier: runs of `electric_case` h9, `erosion_presets_f254` g3 and g6, `film_gas_f292` ct5, d2 and d2b, `rheology` (2 tests), `udf_hooks_w38a` c1, c5, c7 and c8, `wall_film_f253` c4b, `wall_interaction_f254` d3, d4 and e2. All pass unedited, so no recorded count moved.
- **Tracked case files** with a temperature or scalar: eight, none in either class.

The log covered the test files that name a temperature, scalar, species or potential, not every test of the repository.

**Studio inventory**: one row for the new key, counts 1064 and 1500, regenerated by its script. Nothing else changed, so the standing answer of 2026-12-17 for added rows covers it.

**Left as they are**: P1 beside a wall that emits, chemistry, particles, heat exchangers and user sources may set the level by themselves; the code does not judge them.

**Decision by the rule: done.** Every row is met.

Size (actual): done; 5 amendments; 0 heavy runs; 1 question; the bytes read were not measured.

### For the lead: roadmap entries

> status: done

> ADR 1401, 2026-12-23, done: a steady scalar, species or temperature that no value fixes keeps the mean of its start (for the temperature the heat) where its relaxation factor is 1. Before, the level drifted, or fell to 0 or 0 K and counted as converged. A set-up without a steady solution is refused at its key: sources or fluxes that do not cancel, P1 without absorption between symmetry planes, a current into a cut-off conductor. A uniform answer now counts as converged. With a factor below 1 results keep their bits and may end off the mean; rcfd check says so (SV311), and solver.level_without_value = "start_mean" holds the mean. Runs with a fixed value and transient runs keep their bits.
