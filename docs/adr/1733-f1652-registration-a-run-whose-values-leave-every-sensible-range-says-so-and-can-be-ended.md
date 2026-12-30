# ADR 1733: F-1652 registration: a run whose values leave every sensible range says so, and can be ended

Status: **REGISTERED 2026-12-28, written before any code of F-1652 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1652-value-range](briefs/f1652-value-range.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: f2f96662a, the branch of F-1650, on 30110e43e of the main branch.

Size (agent): done; 0; 0; 0; 400000

Read: the files of the brief's reading list, the steady guard in `simple.rs`, the settings of the variable-density, free-surface and compressible solvers.

## What is missing

A run of the constant-density solvers is ended when its values run away and stay finite (ADR 0067 and ADR 0077). The variable-density, the free-surface and the compressible solver have no such guard. Seen on the work of F-1650: six steady low-Mach runs on a drum of tetrahedra stood at a continuity error of about 1e17 to 1e18 m/s and ended as `not_converged`, 5. By the code, such a run in time would end as `finished`, 0.

## Design

- **D1, the watch.** After every iteration or step of one of these three solvers the largest speed, temperature, density and mass error are held against a limit: 1000 times a reference that start, boundaries and physics explain. 1000 is the factor of the watch of the turbulence quantities (ADR 1415). The reference is the largest so far of what is given; no computed value enters it after the start, so a run cannot lift its own limit.
  - Speed `U`: the speeds of the start and of its boundary faces, the prescribed speeds of every step, the speed of sound (gases) of the hottest given temperature, and the speeds that a given pressure difference, gravity over the size of the mesh with the ratio of the densities, and the surface tension over the smallest cell can drive.
  - Temperature: the largest of start, prescribed values and total temperatures of inlets, and `U^2 / (2 cp)`.
  - Density: the largest of the start and of the largest given pressure at the lowest given temperature. Free surface: none, its densities are given.
  - Mass error (variable density and free surface): the solver's `continuity`, a speed, against `U`. The compressible solver is conservative and has none.
  - A reference of zero switches its criterion off. Low values are not looked at: a strong expansion comes close to vacuum in a good run.
- **D2, by default it warns and nothing else changes.** A reference can miss a drive, such as a momentum or a heat source, a user function or a volume source. So no limit can be proven never to end a run that ends well today, and the brief then asks for a warning. The first step outside gives one `warning` event, `kind` `value_range`. If the last step is still outside, `reason` of the `finish` event ends with the sentence and the event has `value_range`. State, exit code and every bit of the results stay.
- **D3, a key ends the run.** `solver.value_range_guard`: `"warn"` (default), `"stop"`, `"off"`. With `"stop"` the run ends at the first step outside, as `diverged` with exit code 6 and the sentence; `divergence` has `kind` `value_range`, quantity, value, limit, cell, place and step. The key is left out of the settings hash and of a written case where it has its default, so no hash moves. For the other solvers the key has no effect; they have guards of their own.
- **D4, the text.** "<quantity> is out of range: <value> at step <n>, in cell <c> at (x, y, z); the limit <L> is 1000 times what the start, the boundary values and the physics of the case explain; the numbers of this run are then not a solution". A step that ends with a message of its own keeps it, so the text of the variable-density solver, which F-1649 changes, is not touched.

To end by default would be a change of a default and is left to the maintainer, with the margins of row C.

## Checks

New file `crates/rcfd-api/tests/value_range_f1652.rs`.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A steady low-Mach drums of F-1650 (six meshes): the default ends as before, with one warning, the sentence and `value_range`; `"stop"` ends as `diverged`, 6, with `divergence.kind` `value_range`; `"off"` says nothing | 6 of 6 | D2, D3 | 6 | exact | code verification |
| B the watch alone, with made-up values for each solver: silent at 999 times and speaking at 1001 times each reference, for speed, temperature, density and mass error; a reference of zero is silent; a value that rises from step to step does not lift its limit | all | D1 | all | exact | code verification |
| C every run of the existing tests of these solvers that ends well: the largest ratio of a value to its reference | 100, a tenth of the limit | brief, point 2 | below 10 | 10 | measured in the hosted run |
| D the fields of a run in time and of a steady run of each solver with `"warn"`, `"stop"` and `"off"` | equal bits | D2 | equal | exact | unchanged default output |
| E the hash of a case without the key and with `"warn"` is that of before; `"stop"` has its own | met | D3 | met | exact | unchanged default output |
| F existing tests, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

Mutation: `value_range_f1652.mutation.patch`, the computed speed enters the reference: B must fail.

## Decision rule

**done** when A to F hold in the pull request and the mutation is caught. If a good run of row C is above 100, the factor is not changed: the item is **partial** and names the run.

## Not covered

A runaway that ends below 1000 times its reference. Low temperatures and densities. A run whose reference is zero.

## Amendment 1 (2026-12-28, before any hosted run of a check)

A small case that explodes on any system was found while the texts of the test were tried: a heated cavity of 10 by 10 cells, steady, variable density, with the default relaxation factors. Its speed grows with every iteration, is out of range at iteration 15 and stands at a continuity error of 1e75 m/s at iteration 300; with `alpha_u` 0.7 and `alpha_p` 0.3 the same case converges in 84 iterations. Check A takes it as a seventh case, and check D the converging one. No limit changes.

A run in time that explodes and stays finite was looked for and not found: twelve drums and five cavities with coarse steps and few inner iterations stayed bounded. So the exit code 0 of such a run is known from the code only.

## Results 1 (2026-12-30, Windows, hosted run 52848989785, 57 test files by name)

365 tests passed, 59 are ignored in the source and 2 failed. The mutation was caught. An earlier run, 52287077749, ended at the format step and ran no test.

| Check | Result |
| --- | --- |
| A, B, D, E | hold |
| C | 180 readings outside the test file of this item. The largest ratio in a run that ends well is 9.5, the speed in the venturi of the free-surface solver. One reading is above 100, see below |
| F | **missed**: two tests of F-1650 failed by a fault of this item |

**The fault.** With the default `"warn"`, a run that the solver itself ended with a message was given `divergence.kind` `value_range` as soon as an earlier step had been outside the range. D2 and D4 promise that the default changes nothing and that a step with a message of its own keeps it. The watch now names the kind only where it ended the run itself. The tests of F-1650 found it and are unchanged. They and the tests of this item run again before the pull request.

**The reading above 100.** `p3_variable_density_mach_and_isentropic_total_pressure` of `postprocessing` reaches 281 times the reference of the density. The test stops its nozzle after 3 iterations and compares two formulas on that state. The same case run by the program ends as `not_converged`, 5, after 3, 20 and 100 iterations, and diverges at iteration 172. So it is no run that ends well, and by its own words row C does not count it: C holds. It is named here since it was looked into only after its number was seen. It shows no warning, as 281 is below the limit of 1000.

For the maintainer's choice of a default: with `"stop"` as the default none of these 180 would have ended differently. Between the good runs and the limit is a factor of about 100. Drives that the reference does not know, as named in D2, are not among these tests in number.

## Results 2 (2026-12-30, Windows, hosted run 52857641099, 57 test files by name, with main 63609d721 merged in)

367 tests passed and 59 are ignored in the source; none failed. The two tests of F-1650 that had found the fault pass unchanged, so F holds, and with it A to F on Windows. The mutation was caught in run 52848989785; the correction since then is not in the lines it changes. Every other test and system run in the pull request.
