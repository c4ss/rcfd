# ADR 1365: F-1266 registration: capped span cells bring the default h_slit fan passage inside the quality limits

Status: **REGISTERED 2026-12-22, written before any code of F-1266 on the branch and before the registered run.** The cause was found and the design tried in a
Python transcription of the generator first; that probe is disclosed below with its numbers. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1266-h-slit-quality.md` ([the brief](briefs/f1266-h-slit-quality.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1266-h-slit-quality` at 6cd356cb3.
Scratch folder `E:/projects/cfd/w49i-work/f1266-h-slit-quality-scratch`.

Size (agent): done; 0; 0; 0; 200000

## Why

The generator `axial_fan_sector` with every key of `mesh.fan` at its default gives 138192 cells with a skewness of 7.57 and a non-orthogonality of 73.4 degrees
([ADR 0065](0065-wave32a-fan-geometry-mesh.md) M4, [ADR 1253](1253-f1096-registration-axial-fan-passage-recipe-landed-on-main.md)); the rules SV102 and SV101 warn above 4 and 70. Acceptance of F-1266: an
opt-in key brings it to at most 4 and 70, or the ADR names the faces that prevent it; defaults keep their bits; every other limit is registered here.

## Diagnosis (disclosed probe)

`model.py` in the scratch folder writes the h_slit part of `fan_mesh.rs` and the measures of `quality.rs` again in Python. It gives what `rcfd check-mesh` of an existing release build gives: 138192 cells, 73.4 degrees, 7.567, aspect
ratio 810.48, volume ratio 77.16, smallest volume 1.923e-12; and for `n_mid = 1` 133104 cells, 68.3, 0.750, 404.98, 230.54. It also gives the recorded 86.07 degrees and the 85.37 degrees and 16.7 of the two 120 mm fans at the
specs of ADR 0118. Nothing of the item was built.

**Where.** Not the leading edge, not the tip gap, not the seams. All faces above a skewness of 2.02 and all four faces above 70 degrees lie in the first two axial columns behind the *trailing* plane (i = 46, 47), in the band behind the
blunt trailing face (j = 20 to 23), in the radial layers 14 to 16 at mid-span.

**Why.** The band there is 0.17 mm high in 3 cells of 58 um, and the two span cells at mid-span are **37.2 mm** long: `graded_cells` grows the 20 cells between the wall stacks by one ratio (1.6) up to the middle, without a cap. The height `h` of the
trailing face falls along the span (0.207, 0.174, 0.145 mm at three layers). A cell of length `L` whose height varies as `h(r)` has its centre at `L^2 h' / (12 h)` from its middle: 0.56 mm here, ten times the distance of 0.058 mm between two
band cells. The face between them has nearly constant height in the plane, so its centre stays at the middle. The line of centres then misses the face centre by about 0.44 mm: skewness 7.6. The same offset between a band cell and its neighbour outside the
band, whose height hardly varies, tilts their line of centres: 73.4 degrees. So both grow with the **square of the span cell**; the pitchwise count only enters through the height of a band cell.

Checks of the cause: equal hub and tip sections give 3.0 and 67.7 on the same mesh numbers; making only the chord and thickness ratio constant gives 3.4, only stagger, sweep or lean 7.0 to 7.7.

## Remedies tried in the transcription

| Remedy | Skewness | Non-orthogonality | Verdict |
| --- | --- | --- | --- |
| `n_mid = 1` (exists) | 0.75 | 68.3 | inside both limits, but rejected: the 37 mm cells stay, the margin in angle is 1.7 degrees, the volume ratio goes from 77 to 231 and raises another warning (limit 100), and the blunt base has one cell |
| `n_span` 40, 50 | 2.93, 1.42 | 61.1 | rejected: 21 and 41 percent more cells for what the distribution can give |
| `trunc_te` 0.02, 0.03 | 4.37, 3.07 | 72.5, 70.8 | rejected: misses the angle, and cuts more of the blade |
| `growth` 1.3; `n_bl` 3 | 6.2; 6.1 | 70.5; 70.4 | rejected: misses, and weakens the wall layers |
| `topology = "c_grid"` | 0.93 | 79.6 | rejected: misses the angle (ADR 1253) |
| span cells capped at 2.5, 2.0, 1.75, 1.5 times their mean | 3.7, 2.6, 2.1, 1.6 | 61.1 | **1.5 chosen**, see D1 |

## Design

**D1.** `mesh.fan.span_grading = "geometric"` (default, as before) or `"capped"`. `capped` places the span layers with `graded_two_sided` of `fan_cgrid.rs`, the distribution the C-grid has used since
[ADR 0068](0068-wave33a-mesh-quality-foundation.md): the same `n_bl` wall cells of exact growth at hub and tip, then a constant ratio that stops at 1.5 times the mean of the middle cells. No new formula, no new constant. The largest span cell goes from 37.2 to 14.8 mm,
the cell count stays. The price is the ratio next to the wall stack, 2.25 instead of 1.60; a cap of 2.0 would have 1.78 with a skewness of 2.6. 1.5 is taken because it exists and keeps a reserve for more band cells (`n_mid` 6: 3.2).
The tip gap (largest cell 1.2 mm) is not touched.

**D2.** `build_sector_mesh_with(fan, spec, &SectorOptions)` beside `build_sector_mesh`, which calls it with the default: `SectorSpec` is written out field by field in existing tests and gets no field.

**D3.** The key is left out of hash and written text at its default. With `topology = "c_grid"`, whose span is capped already, `capped` is refused at `mesh.fan.span_grading` instead of being ignored. `build_mesh` takes it as a
parameter of the family, as F-1096 asks for every key.

## Checks

Q, W, S, C, N in `crates/rcfd-api/tests/span_grading_f1266.rs` through case files; the passage is the generator with no other key of `mesh.fan`.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| Q1 | `capped`: largest skewness | `<= 4` | acceptance, SV102 | 1.597 | 2.5 | code verification |
| Q2 | `capped`: largest non-orthogonality | `<= 70` degrees | acceptance, SV101 | 61.1 | 9 degrees | code verification |
| Q3 | `capped`: aspect and volume ratio; warnings of the quality report | not above the default's (810.5, 77.2); none | no other measure pays for it | 405, 77.2; none | 2; equal | code verification |
| Q4 | cell count | equal to the default's 138192 | no quality by more cells | equal | exact | code verification |
| W1 | `capped`: smallest cell volume and shortest edge against the default's | each `>= (1 - 1e-9)` of it | the brief: no smaller time step | equal | exact | code verification |
| W2 | wall distance: the `n_bl` + 1 radii next to hub, below the tip, and every radius of the gap; the first-cell heights normal to hub and shroud | the default's, to 1e-12 m | the brief: no lost boundary layer | equal | exact | code verification |
| W3 | ratio of neighbouring span cells | `<= 2.5` | D1, the price is bounded | 2.25 | 1.1 | code verification |
| W4 | total volume against the default's | within 0.1 percent | the same passage | 5e-7 | 2000 | code verification |
| C1 | control: the default passage | skewness `> 7`, angle `> 73`, the largest skewness on a face whose centre is behind the trailing plane within 1 mm and at 0.15 to 0.25 m radius | the measures see the fault; the diagnosis | 7.57, 73.4 | exact | code verification |
| C2 | control: the default keys with equal hub and tip sections | skewness `<= 4` with `geometric` | the cause is the height that varies along the span | 3.02 | 1.3 | code verification |
| N1 | key absent, key `geometric` | equal mesh hash, settings hash and written text; `capped` differs in all three | defaults keep their bits | equal | exact | unchanged default output |
| N2 | `capped` with `c_grid`; an unknown value | refused at `mesh.fan.span_grading` | D3 | named | exact | code verification |
| N3 | `build_mesh` with `capped` | the mesh hash of the case | D3 | equal | exact | code verification |
| S1 | `cases/axial_fan_sector` with `capped`, run to its own tolerance | converged within its 6000 iterations; mass over all patches `<= 1e-8` of the inflow | the case's settings; ADR 0065 S3 measured 7e-16 | not probed | none stated | code verification |
| X | unedited: `baseline_hashes`, `case_hashes_w48u`, `fan`, `fan_design_w46a`, `f1096`'s two tests, `inspect_mesh_families_f1158`, `rules_w19c`, `f722_rom_reference_fan`, the inventory test and `docs_site` | 0 failed | rules 3 and 7 | 0 failed | exact | unchanged default output |

Reported without a limit: the 120 mm fans `ComputerFan::default()` and `rom_reference()` at the specs of ADR 0118, with and without the option (transcription: skewness 17.1 to 6.3 and 16.7 to 6.8, angle 86.1 to 81.0 and 85.4 to 81.8).

### Mutations

- MU1 the case key is not passed on: Q1. Committed beside the test.
- MU2 the wall stack of the capped span uses `growth` 1: W2.
- MU3 the cap factor is 3: Q1 or W3 must fail.
- MU4 the refusal with `c_grid` is taken out: N2.

## Decision rule

Every row with a limit met in its one registered run and each mutation caught: **done**. A row that misses is recorded with its limit and becomes an ignored `*_known_miss` test, and the item is **partial**.

## What is not covered

- **The computer fan's angle.** In an h_slit mesh the angle of a pitchwise face is that of the blade against the axis. The default passage has a stagger of 35 to 20 degrees; a 120 mm fan has 40 to 78, and its angle stays at 78 to 86 degrees whatever the
  span does. This key removes its skewness on a fine mesh (transcription: 3.5 to 0.75 at 119880 cells), not its angle. That needs lines along the blade, the C-grid of F-777 and the follow-up of ADR 1253.
- No accuracy is claimed: no row compares a solution with a measurement or with the default mesh. The mesh stays a lower-fidelity one with blunt edges.
- The default is not changed; whether `capped` should become it is the maintainer's to say.
- The gates of ADR 0065 M4 (skewness 2.0, aspect ratio 300) are not this item's; the second is still missed.

## Amendment 1 (2026-12-22, before any build and before the registered run)

Two additions the lead asked for; no row or limit above changes.

- **F1, information without a limit.** The flow of the shipped case (`cases/axial_fan_sector`: laminar, 20 rad/s, inflow 1 m/s) on the default passage and on the capped one, both 138192 cells, 300 steady iterations each. Every 50
  iterations the torque on the blade about the axis, the pressure rise (area average at the outlet less that at the inlet) and the residuals are printed side by side. It is an ignored test, `f1_the_flow_on_the_default_and_the_capped_passage_is_reported`,
  run once with the others. It says whether the key disturbs a solve; it is no evidence of which mesh is more accurate, and no estimate was made beforehand.
- **Docs.** `docs/meshing.md` says already that the key does not cure the angle of a strongly staggered 120 mm fan; `docs/case-schema.md` now says so too, beside the key.

## Addendum 1 (2026-12-22): results

Registered run on dd3211ec0, which holds this branch and F-1267; release, two test threads, own target folder. The test source was edited once after it, for clippy (`.err().expect` to `.expect_err` in N2), and passed again.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| Q1 | `<= 4` | 1.597 | yes |
| Q2 | `<= 70` degrees | 61.11 | yes |
| Q3 | not above 810.5, 77.2; none | 405.0, 77.2; none | yes |
| Q4 | 138192 | 138192 | yes |
| W1 | each `>= (1 - 1e-9)` | 1.922851e-12 m3 and 3.452704e-5 m, both equal | yes |
| W2 | 1e-12 m | 1.1e-16 m | yes |
| W3 | `<= 2.5` | 2.25 (default 1.60) | yes |
| W4 | 0.1 percent | 4.8e-7 | yes |
| C1 | `> 7`, `> 73`, place | 7.567 at r 0.2185 m, 0.09 mm behind the trailing plane; 73.44 | yes |
| C2 | `<= 4` | 3.02 | yes |
| N1, N2, N3 | as stated | met | yes |
| S1 | converged; `<= 1e-8` | 358 iterations; 1.7e-14 | yes |
| X | 0 failed | 0 failed; the inventory: see below | yes |

**Without a limit.** The 120 mm fans at the specs of ADR 0118: skewness 17.06 to 6.34 and 16.69 to 6.80, angle 86.1 to 81.0 and 85.4 to 81.8, volume ratio 59.5 to 165.1 and 61.4 to 183.3.

**F1, the flow**, 300 iterations on 138192 cells:

| Iteration | default: torque N m, pressure rise Pa, residual u | capped: the same |
| --- | --- | --- |
| 50 | -3.86e-3, -13.3, 4.2e-3 | -9.57e-3, -14.1, 3.2e-3 |
| 100 | 6.03e-3, -9.02, 4.8e-3 | -1.86e-2, -11.0, 1.5e-3 |
| 200 | 4.42e-1, 35.1, 6.4e-2 | -2.90e-2, -8.56, 7.0e-4 |
| 300 | 1.62, 174, 2.3e-1 | -3.63e-2, -7.71, 4.7e-4 |

On the default passage the residuals grow from iteration 100 on and torque and pressure rise run away; on the capped one the velocity residual falls, though it is not converged after 300 iterations. So the key does not disturb this solve, it steadies it. One case, one run, and why the default diverges was not looked into.

**Mutations**, on a scratch copy of 5cae278b4: the case key not passed on (Q, skewness 7.57); the cap on the end layers too (W2, 5.4e-4 m); the cap factor 3 (Q, skewness 4.66); the refusal on the C-grid removed (N2). 4 of 4 caught.

**Beside it:** clippy of `rcfd-mesh`, `rcfd-api`, `rcfd-workspace`, all targets, `-D warnings`: clean. `npm run capabilities` with this branch's own binaries: no change in `inventory.json` and `docs/studio-coverage.md`. The vitest unit test of the inventory was not run: the worktree has no `node_modules`.

Size (actual): done; 0; 0; 0; not measured

**Decision by the rule: done.** Every row with a limit is met in its one registered run and each mutation is caught.

### For the lead: roadmap entries

Proposed status: done.

> ADR 1365, 2026-12-22, done: mesh.fan.span_grading = "capped" brings the default h_slit passage from a skewness of 7.57 to 1.60 and from 73.4 to 61.1 degrees with the same 138192 cells, wall layers and smallest cell; defaults keep their bits. On 300 iterations of the shipped flow the default passage runs away and the capped one does not. A 120 mm fan stays at 81 to 82 degrees with this topology.

## Addendum 2 (2026-12-23): a follow-up for the default passage that runs away

Asked for by the lead after addendum 1; no work was done on it. Whether `capped` becomes the default moves results and is the maintainer's decision. The proposal file carries the same text.

> Follow-up: The flow on the default h_slit fan passage runs away: the cause, and whether capped span cells should be the default. Deps: F-1266. Acceptance: Every limit not stated here is registered in the ADR before the run. Measured in ADR 1365 F1: the axial_fan_sector passage with every key of mesh.fan at its default (138192 cells), run with the shipped set-up, has growing residuals from iteration 100 on, a torque of 1.6 N m and a pressure rise of 174 Pa at iteration 300; with span_grading = capped the velocity residual falls (torque -0.036 N m, pressure rise -7.7 Pa at iteration 300, not converged). The ADR names the cause, shown by runs that change one thing at a time: at least the skewness of the faces behind the trailing plane, the cell size jump along the span and the solver settings are separated, and the cells where the error grows first are located. Whether the solver stops the growing run with a clear message or reports a result is stated; if it reports one, that is proposed as an item of its own. The capped run is taken to convergence, or the reason why it does not converge is given. For the maintainer's decision, nothing is switched by this item: the ADR lists what making capped the default of mesh.fan.span_grading would move (every shipped case, example project, test, golden and registered hash that uses the h_slit passage without the key, with old and new values) and the change of torque and pressure rise on each shipped fan case, and recommends for or against. Default bits stay.
