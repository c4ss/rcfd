# ADR 1399: F-1325 registration: mesh.fan names a first cell height that fits when the wall layers do not fit the tip gap

Status: **REGISTERED 2026-12-23, written before any code of F-1325 and before any run of its checks.** Files were read; nothing was compiled or run.
Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, for the brief [f1325-fan-tip-gap-message](briefs/f1325-fan-tip-gap-message.md),
by [the rules](../process/agent-rules.md), version 7. Branch `f1325-fan-tip-gap-message`, base 8d897164342cc5e1ea4d907f78c6bba52ce35764 (B).
Scratch folder `E:/projects/cfd/w49i-work/f1325-scratch`.

Size (agent): done; 0; 0; 0; 200000

## What a user meets

[ADR 1381](1381-f1312-registration-first-flow-of-the-computer-fan.md): both 120 mm library fans with every key of `mesh.fan` at its default stop at `mesh.fan.n_gap` with "the boundary-layer cells (total 2.93e-3) fill the whole
length 1e-3; reduce the layers or the first cell height". No key is named and no value.

Read in the code:

- `h_slit` (the default) and the `c_grid` constructions `pursuit` and `smoothed` put `n_bl` cells `h1 g^q` on the blade tip and again on the shroud. `camber_seam`, `camber_seam_h` and `offset_seam` lower the first cell in the gap by themselves
  and fail only when `n_gap` leaves no cell between the two stacks.
- `graded_cells` (`h_slit`) fills the cells between the stacks with one ratio between 0.02 and 30. So a first cell can be too thick, but with two cells or few between the stacks also too thin. The span and the axial lines along the chord have the same two limits.
- **No existing test pins the words.** A search of `crates/*/tests`, `apps` and `scripts` for the texts of both functions finds none. `fan01_validation.rs`, `fan01_attempt1_registered_mesh_rule_is_not_runnable`, pins two other things: a case with this
  misfit still **parses**, and the build's error has the path `mesh.fan.n_gap`. Both are kept: the path stays, and the check does not become a rule of the parser.
- `rcfd check` (`runctl::check_only`) sets the run up, which builds the mesh first. What `fan_case::build` says before it calls a generator is therefore what the check says before a mesh exists.

## Design

**D1, no generator is touched.** A new module `rcfd_mesh::fan_gap` answers one question for a fan, its counts and the kind of the radial grading: do the span and the gap divide? It calls the generators' own functions with their own arguments. If the span divides and the gap does not, it returns the misfit and a proposal.
If anything else is wrong (geometry, counts, span), it returns nothing and the generator speaks as today.

**D2, the value.** With `S = sum g^q` over the `n_bl` cells, `L` the clearance and `M = n_gap - 2 n_bl` cells between the stacks, the proposal is `h = L / (2 S + M g^n_bl)`: the middle cells continue the growth of the stacks once and stay equal. It is the
height that `camber_seam` takes by itself (ADR 0079 part 1). It is rounded down to two digits. For `h_slit` a height must also lie in the window of every line it is used on (gap, span, axial lines), `L/(2S + g^n_bl k(30)) < h < L/(2S + g^n_bl k(0.02))` with `k(r)` the sum of the middle
cells for ratio r; where the rounded value lies outside, the nearest value inside with the fewest digits is taken. The value is tried with the generators' functions before it is named.

**D3, when no height fits.** The same search with `n_bl - 1`, `n_bl - 2` and so on; the first that has a height is the largest `n_bl` that does. The message says that no first cell height fits with the given `n_bl`, names that number, and the height to go with it unless the present one fits. Without any, it asks for more cells in `n_gap`.
(With `n_gap = 2 n_bl` exactly one height fills the gap, to 1e-9; `h_slit` accepts it if a user gives it. It is not counted as a height that fits, because no cell is left between the stacks.)

**D4, y+.** The case has what is needed when a RANS wall treatment runs (`k_epsilon`, `k_omega_sst`, `spalart_allmaras`; not compressible, not variable density), `physics.nu > 0`, and exactly one `rotating_frame` or `mrf` source has a non-zero `angular_velocity` about the fan's axis (z through the origin). Then the message adds the range of y+ at the first
cell centre over the blade from hub to tip: `y+ = h u_tau / (2 nu)`, `u_tau` from the flat-plate correlation that `mesh.fan.y_plus` already uses, at the speed `omega r` and the chord there; the axial speed is left out, and the message calls it an estimate. The keys `ref_speed` and `nu` of `mesh.fan` are not used: they have defaults that belong to another fan.
What the range means: below 5 the viscous sublayer, from 30 the log layer, else between them. Spalding's law (used in `rcfd-turb`, kappa 0.41, B 5.0 to 5.5) gives the reason: at y+ = 5 it is within 3 % of `u+ = y+`, at y+ = 30 within 6 % of the log law. Two settings contradict a range and are named: `k_epsilon` with `wall_function = "standard"` below 30, and `k_omega_sst` with
`wall_omega = "low_re"` above 5 (its schema text: "needs y+ of order 1"). Otherwise nothing is added about y+.

**D5, one place.** `fan_case::build` puts the question first and returns the message at `mesh.fan.n_gap`. `rcfd check`, the run, `build_mesh` of a project and the preview all go through it, so the words are the same. The schema, defaults and rule file do not change. `docs/case-schema.md` gets two sentences.

## Checks (rule 14)

New tests: `crates/rcfd-api/tests/fan_tip_gap_message_f1325.rs` (all but W) and `crates/rcfd-mesh/tests/fan_gap_f1325.rs` (W). "Kinds" are `h_slit`, `h_slit` with `span_grading = "capped"`, `c_grid` with `pursuit` and with `smoothed`.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | default keys, `tip_clearance = 0.001`: the message names `first_cell_height`, `n_bl` and a height; the case with that height builds | as stated | the acceptance | 2.8e-5 m | exact | code verification |
| A2 | `git diff --stat B..HEAD`: no change in `fan.rs`, `fan_mesh.rs`, `fan_cgrid.rs`, `fan_offset.rs`, no existing test, golden or hash table; existing tests `rcfd-mesh/fan`, `rcfd-mesh/fan_cgrid`, `rcfd-api/fan_sector`, `rcfd-api/fan01_validation`, `rcfd-workspace/span_grading_f1266` | none changed; all pass | the acceptance; rule 3 | as stated | exact | unchanged default output |
| A3 | both 120 mm library fans, every other key at its default: the message, then the build with its value | builds, 2 of 2 | the lead's words | 2.8e-5 m | exact | code verification |
| T1 | table: clearance 0.5, 1 and 2 mm; `n_bl` 1, 2 and 5; 1, 2 and 4 cells between the stacks; `h_slit`, small counts: 27 cases. A message is given exactly where the generator stops at `n_gap`, and every proposed set builds | 27 of 27 | the lead's words | 27 | exact | code verification |
| T2 | the same for the other three kinds at 1 mm, `n_bl` 2 and 5, 4 cells between: 6 cases | 6 of 6 | as T1 | 6 | exact | code verification |
| N1 | `n_gap = 7`, `n_bl = 5`, 1 mm, `h_slit` and `offset_seam`: the message says that no first cell height fits and names `n_bl = 3`; the `h_slit` case with the proposal builds | as stated | the lead's words | 3 | exact | code verification |
| N2 | `n_gap = 2`: the message names no `n_bl` and asks for `n_gap` of at least 3 | as stated | D3 | holds | exact | code verification |
| W | the window against `graded_cells` itself, for 1, 2, 3 and 6 middle cells and `n_bl` 1, 3, 5: 400 heights over eight decades; the function accepts a height exactly when it is inside the window, edges within 1e-9 left out; and for N1's gap no height is accepted with `n_bl` 4 and 5 | no disagreement | exact statement about the same formula | 0 | exact | code verification |
| Y1 | the 120 mm fan with a frame at 3000 rpm, nu 1.5e-5 and SST: the two y+ numbers against the formula written out in the test | the printed two digits | the message prints two digits | about 0.4 and 1.0 | exact | code verification |
| Y2 | no y+ sentence without a frame, laminar, with two frames, or with an axis other than z | none, 4 of 4 | the lead's words | none | exact | code verification |
| Y3 | `k_epsilon` standard, and SST `low_re` with a height that gives more than 5, name the setting; SST automatic does not | as stated | D4 | holds | exact | code verification |
| C1 | `runctl::check_only` gives path and words of the build, exit code of an invalid case; with `n_up`, `n_chord` and `n_down` at 100000, whose mesh has more than 1e11 cells, it still answers | equal text; answers within 10 s | the lead's words; no mesh of that size can be built in any time | under 1 s | 10 | code verification |
| C2 | the program: `rcfd check` prints the words with the key on standard error | contains them | the lead's words | holds | exact | code verification |

**Negative control** of A1: the case with 1.25 times `L / (2 S)`, just too thick, still stops at `n_gap`.

**Mutations (rule 16)**, each after an unmutated control: MU1 (committed as `fan_tip_gap_message_f1325.mutation.patch`): the proposal counts one stack instead of two, `L / (S + M g^n_bl)` without the trial and the window, must fail T1; MU2: the search for `n_bl` runs upwards from 1, must fail N1; MU3: y+ without the factor 2 of the cell centre, must fail Y1.

Runs: here, release, 2 jobs, 2 test threads. Nothing heavy.

## Decision rule

Done if every row holds with no amendment. Otherwise partial, with the row named.

## Not covered

The quality of the mesh with the proposed value, and whether a flow on it converges. A thinner first cell applies at every wall, so the cells become flatter; ADR 1381 used 5e-5 m with another topology. Other lines that do not divide (span, chord, wake) keep their words.

## Open questions

None.

## Addendum 1, 2026-12-23: results

Run here, release, 2 jobs, 2 test threads. No amendment.

| Id | Limit | Measured | Met |
|---|---|---|---|
| A1 | the message names both keys and a height; it builds | `first_cell_height = 2.8e-5`, `n_bl = 5`; 138192 cells | yes |
| A2 | no generator, test, golden or hash table changed; existing tests pass | none changed; `fan` 8, `fan_cgrid` 7, `fan_sector` 7, `fan01_validation` 6, `span_grading_f1266` 1 passed, none failed | yes |
| A3 | 2 of 2 build | 2 of 2 with 2.8e-5 m, 138192 cells each | yes |
| T1 | 27 of 27 | 27 of 27; 15 with a message, whose proposals build | yes |
| T2 | 6 of 6 | 6 of 6; 3 with a message | yes |
| N1 | names 3; builds | `n_bl = 3` with 1.1e-4 m for `h_slit`, which builds; `n_bl = 3` alone for `offset_seam` | yes |
| N2 | no `n_bl`; asks for 3 | "n_gap must be at least 3" | yes |
| W | no disagreement | none in 4020 heights inside and 5664 outside | yes |
| Y1 | the printed two digits | 0.43 to 0.99, in the viscous sublayer | yes |
| Y2 | none, 4 of 4 | none, 4 of 4 | yes |
| Y3 | names the setting | named for `standard` and `low_re`, not for `automatic` | yes |
| C1 | equal text; within 10 s | equal; 1.7 to 2.3 s for 2.9e12 cells | yes |
| C2 | the words with the key | printed on standard error | yes |

The negative control of A1 still stops at `n_gap`. Mutations, after a passing control: MU1 (committed as a patch) fails T1, because the first proposal of the table no longer fits; MU2 fails N1 (it names 1 instead of 3); MU3 fails Y1.

What a user reads on the default 120 mm fan with a frame at 3000 rpm and SST:

> the wall layers do not fit the tip clearance of 1e-3 m: n_bl = 5 cells on the blade tip and 5 on the shroud, from a first cell of 1.97e-4 m (from y_plus, ref_speed and nu, because first_cell_height is 0), take 2.93e-3 m and leave 8 of the n_gap = 18 cells between them. Set first_cell_height = 2.8e-5: it fits with n_bl = 5. The first cell height holds at every wall of the passage. On the blade its centre lies at y+ of about 0.43 to 0.99 (hub to tip at 3.14e2 rad/s, flat-plate estimate without the axial speed), in the viscous sublayer

**Deviations and what went wrong on the way.**

- Y1 and Y3 failed twice before they passed. First the test's cases did not parse (a RANS case needs a wall patch and an inflow); the set-up was completed. Then they found an error in the new code: an unset `rotation_axis` reads as an empty list and was taken for unknown, so no y+ was printed. The code was corrected; no check or limit changed. Y2 was run again after the correction.
- C1 also sets `n_side` to 100000. With the three registered counts alone the mesh has 6e8 cells, not the 1e11 that the registration says.
- D2 says that a value is tried with the generators' functions before it is named. That holds for the gap and the span; the axial lines are judged by their windows, which W compares with the generator's function, because trying them took too many operations for the counts of C1.
- The key of the error is `mesh.fan.n_gap`, as before, because an existing test pins it; `first_cell_height` and `n_bl` are named in the words.
- `fan_sector`, `fan01_validation` and `span_grading_f1266` ran before the correction of the axis, which touches only the text about y+.

**Not run:** a flow on the mesh with the proposed height; `baseline_hashes` (no solver file is touched).

**Decision by the rule:** every row holds with no amendment, so done.

Actual size: done; 0 further registrations; 0 heavy runs; 0 questions for the maintainer; the bytes read were not measured.

### For the lead: roadmap entries

Proposed status: done.

> ADR 1399, 2026-12-23, done: when the wall layers do not fit the tip gap, mesh.fan names a first_cell_height that fits, or the largest n_bl that does. With default keys and a 1 mm clearance, as on both 120 mm library fans, it says 2.8e-5 m, and the case builds with it; so do all proposals of a table of 33 cases. With a rotating frame and a RANS model it adds the y+ range on the blade (0.43 to 0.99 at 3000 rpm) and names a wall treatment that contradicts it. rcfd check says the same before a mesh is built. No generator and no default changed.
