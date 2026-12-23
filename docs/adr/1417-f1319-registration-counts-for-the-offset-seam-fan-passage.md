# ADR 1417: F-1319 registration: counts for the offset-seam fan passage

Status: **REGISTERED 2026-12-23, before any test and before the registered run.** The survey below was made first and is disclosed. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1319-offset-seam-coarser.md` ([the brief](briefs/f1319-offset-seam-coarser.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1319-offset-seam-coarser`. Scratch folder `E:/projects/cfd/w49i-work/f1319-scratch`.

Size (agent): done; 0; 0; 0; 200000

## Survey (disclosed)

The generator of [ADR 1368](1368-f1300-registration-fan-passage-seams-that-match-with-an-offset.md) as it is, called from a program in the scratch folder; 76 meshes of the two fans, each read by `check_mesh`. "Default" is `ComputerFan::default()`, "rom" is `rom_reference()`; angles in degrees.

**Coarser meshes are not the difficulty.** ADR 1368 found 72.5 degrees at 14813 cells and concluded that coarse counts fail. When all counts shrink together, they do not. The counts of F-1300 (M) times `l`, first cell 5e-5 m over `l`:

| `l` | Default: cells, angle, skewness | Rom: cells, angle, skewness |
|---|---|---|
| 0.50 | 12804, 68.7, 1.03 | 15072, 58.0, 1.05 |
| 0.60 | 20618, 68.8, 0.91 | 24818, 55.3, 1.55 |
| 0.70 | 35198, 66.5, 0.83 | 41607, 57.0, 1.21 |
| 0.75 | 46579, 68.0, 1.52 | 55699, 57.4, 1.95 |
| 0.80 | 52344, 68.7, 1.49 | 62034, 57.3, 2.00 |
| 0.85 | 64822, 65.5, 1.47 | 77674, 57.6, 1.53 |
| 0.90 | 77313, 66.7, 1.45 | 91525, 58.9, 2.08 |
| 0.95 | 87385, 66.7, 1.42 | 104865, 59.0, 1.81 |
| 1.00 (M) | 102420, 67.4, 1.41 | 121572, 59.0, 2.29 |
| 1.05 | 124469, 67.4, 1.65 | 149039, 59.7, 2.07 |
| 1.10 | 132415, 68.3, 1.37 | 157531, 58.9, 2.08 |
| 1.15 | 158662, 68.9, 1.35 | 190218, 61.4, 1.96 |
| 1.20 | 177180, 69.6, 1.34 | 210530, 61.8, 2.29 |
| 1.30 | 224774, **70.2**, 1.97 | 267399, 62.0, 2.32 |

So it is the **finer** meshes of the default fan that leave the limit.

**One count changed, the others as in M.** What leaves the limits: `n_side` 12 and 10 (default 70.3 and 70.6); `n_down` 12 (default 72.6, rom skewness 6.5); `n_side` 20 (rom skewness 4.4). Inside them: `n_up` 8 and 24, `n_chord` 30 to 54, `n_down` 28, `n_side` 17, `n_nose` 2 to 6, `n_span` 15 to 45, `n_gap` 20, `n_bl` 3, first cell 2.5e-5 and 1e-4 m. The coarse counts of ADR 0118 that ADR 1368 tried have `n_down` 8 beside `n_chord` 24.

**The faces.** The suspected end-wall faces, warped over long span cells, are not it. Faces between layers have at most 31 degrees (48.5 in one mesh of 76), and the default fan has 67.39 with 15, 20, 30 and 45 span cells. The largest angle is always at a face inside a layer. In meshes with the proportions of M it is in one of two places:

- at the hub, in the outer rows of the C block, in the column next to suction node `u_s`, where the front block and the seam begin: three blocks meet there. This one grows with refinement (67.4 at M, 70.8 at F).
- at the tip, near the pressure node `u_p` where the seam's other side begins. This one is the largest on coarse meshes and with few cells across.

**The meshes of the fan studies** (C, M, F of [ADR 1381](1381-f1312-registration-first-flow-of-the-computer-fan.md) and ADR 1412, ratio 1.41):

| Mesh | Default | Rom |
|---|---|---|
| C | 36675, 66.4, 1.55 | 43305, 57.0, 1.55 |
| M | 102420, 67.4, 1.41 | 121572, 59.0, 2.29 |
| F | 287438, **70.8**, 1.93 | 341600, 62.6, 1.98 |

They are one family, and for `rom_reference()` it stays inside the limits. For the default fan F is above by 0.8 degrees.

**A family that stays inside for both.** Fewer cells along the chord help the default fan. M with `n_chord` 30 in place of 40, times 0.707, 1 and 1.414: default 62.8, 66.0, 69.5; rom 57.9, 62.7, 66.5; skewness at most 2.1. Tried beside it and not taken: `n_chord` 34 (70.2 at the finest), the same with `n_up` 12 (70.04), and 36 with `n_side` 12 (70.9).

## Decision

**No change of the generator.** The acceptance is met by counts that keep their proportions, so no mesh that a user can build changes, and F-1300's mesh keeps its hash by construction. Built are a test and the page on meshing, whose sentence "coarser meshes come out above 70 degrees" is wrong.

The rule of a family, for a scale `l`: each count is the base count times `l`, rounded, halves up; `n_down` is twice the rounded half; at least 1; the first cell is that of the base over `l`; growth 1.2.

| Set | Base, `l` | `n_up`, `n_chord`, `n_down`, `n_side`, `n_nose`, `n_core`, `n_span`, `n_gap`, `n_bl` | First cell [m] |
|---|---|---|---|
| A1 | M, 0.75 | 11, 30, 16, 11, 3, 2, 23, 9, 3 | 6.67e-5 |
| A2 | M, 0.90 | 13, 36, 18, 13, 4, 2, 27, 11, 4 | 5.56e-5 |
| A3 | M, 1.10 | 15, 44, 22, 15, 4, 2, 33, 13, 4 | 4.55e-5 |
| S1 | study, 0.707 | 10, 21, 14, 10, 3, 1, 21, 8, 3 | 7.07e-5 |
| S2 | study, 1 | 14, 30, 20, 14, 4, 2, 30, 12, 4 | 5e-5 |
| S3 | study, 1.414 | 20, 42, 28, 20, 6, 3, 42, 17, 6 | 3.54e-5 |

## Checks

`crates/rcfd-api/tests/offset_seam_counts_f1319.rs`, meshes built from a case.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| Q1 | A1, A2, A3, S1, S2, S3, both fans: largest non-orthogonality | `<= 70` degrees | acceptance, SV101 | 69.6 (S3) | 0.4 degrees | code verification |
| Q2 | the same: largest skewness | `<= 4` | acceptance, SV102 | 2.1 | 1.9 | code verification |
| Q3 | the same: angle across the seam pairs | `<= 70` | row Q3 of ADR 1368; `check_mesh` does not see it | 50 to 60, not probed | 10 | code verification |
| Q4 | the same: aspect ratio; errors of the quality report | `<= 1000`; none | SV103 | 206; none | 4.8 | code verification |
| Q5 | A1, A2, A3, both fans: cells | 40000 to 200000 | acceptance | 46579 to 157531 | 16 % | code verification |
| Q6 | S1, S2, S3, both fans: ratio in length (cube root of the ratio of cells) between neighbours | 1.35 to 1.48 | a constant ratio within 5 % of 1.414, the tolerance chosen here | 1.41 to 1.43 | 3.5 % | code verification |
| W1 | **held out**: scales that were not probed, both fans: M at 0.72, 0.78, 0.83, 0.88, 0.93, 0.97, 1.03, 1.08, 1.13, 1.17; study at 0.77, 0.84, 0.92, 1.1, 1.2, 1.3: rows Q1 and Q2 | 32 of 32 | whether the rule holds between the sets | 32 of 32; 69.5 at most | small | code verification |
| P1 | where the largest angle lies, every mesh of Q and W1: block, column, layer | printed; and faces between layers `<= 60` | the claim about the faces; 60 leaves it clearly below the limit | 31, once 48.5 | 11 degrees | code verification |
| H1 | mesh hash of F-1300's counts, both fans, on the base and on the tip; difference of the crates' sources | equal; none | acceptance | equal | exact | unchanged default output |
| H2 | `offset_seam_f1300`, `baseline_hashes`, `docs_site`, unedited | 0 failed | rules 3 and 7 | 0 | exact | unchanged default output |

W1 is ignored in the suite because of its time and runs once for this record.

**Mutations** of `fan_offset.rs`: MU1 the offset may overshoot by 0 degrees instead of 20; MU2 the energy sums `mu` instead of `mu^3`. Q1 must fail for each. MU1 is committed beside the test.

## Decision rule

Every row met in its one registered run and both mutations caught: **done**. A missed row becomes an ignored `*_known_miss` test and the item is **partial**; no set is exchanged after the run.

## Not covered

- Accuracy: no flow is run. The studies that use C, M and F keep them.
- Other fans. The rule was looked at on two blades.
- F of the default fan at 70.8 degrees: named, not repaired. A change of the generator would change meshes that exist.

## Open questions

None.

## Amendment 1 (2026-12-23, before any test was written): the survey counted again by a script

No set, limit, mutation or rule changes. Three statements of the survey were wrong or too broad:

- It holds **100** different meshes, not 76. Four more were refused, since `n_gap` could not hold two wall stacks (`n_gap` 8 with `n_bl` 4, `n_bl` 6 with `n_gap` 12, both fans).
- Faces between layers: at most 32.3 degrees in 98 meshes, and 36.1 and 48.5 in the other two.
- Where the largest angle lies. The column next to `u_s` at the hub holds for the default fan only, from M upwards. In its coarser meshes, and with few cells across, the largest angle is in the topmost layer of the gap within three columns of the pressure node `u_p`. For `rom_reference()` it is up to eight columns from `u_p` towards the nose, at the hub or at mid-span. Exceptions: `n_down` 12 on the default fan (at the tail, 72.6 degrees), the set 36/12 times 1.414 of `rom_reference()` (at the tail, 68.5), and a first cell of 2.5e-5 m there (at the edge of the tip-gap core, 60.1).

[ADR 1397](1397-f1324-registration-convection-scheme-of-the-computer-fan.md), which came with the lead branch, gives the same 70.8 degrees for F of the default fan and says that thirteen sets near its counts lie between 70.6 and 71.2. S3 has the same `n_side` with 42 cells along the chord instead of 56, and 233624 cells instead of 287438.

## Addendum 1 (2026-12-23): results

Registered run on b1de6f1ac, release, Windows, two test threads. Each cell: default fan, `rom_reference()`.

| Set | Cells | Angle | Skewness | Across the seam | Aspect ratio | Between layers |
|---|---|---|---|---|---|---|
| A1 | 46579, 55699 | 67.98, 57.41 | 1.52, 1.95 | 52.4, 46.4 | 111, 157 | 29.5, 27.3 |
| A2 | 77313, 91525 | 66.70, 58.93 | 1.45, 2.08 | 54.4, 47.2 | 120, 172 | 29.4, 27.5 |
| A3 | 132415, 157531 | 68.32, 58.94 | 1.37, 2.08 | 55.7, 52.5 | 118, 174 | 29.4, 28.1 |
| S1 | 28617, 34040 | 62.84, 57.85 | 1.04, 1.18 | 50.1, 38.6 | 117, 171 | 30.8, 27.0 |
| S2 | 83364, 99492 | 66.00, 62.68 | 1.52, 1.95 | 53.9, 47.8 | 115, 173 | 30.8, 28.9 |
| S3 | 233624, 279762 | 69.55, 66.48 | 2.08, 2.08 | 56.1, 52.9 | 155, 205 | 31.1, 29.5 |

| Id | Result | Met |
|---|---|---|
| Q1 to Q5 | as in the table | yes |
| Q6 | 1.428, 1.410 and 1.430, 1.411 | yes |
| W1 | **31 of 32**. The default fan with M times 0.88 (12, 35, 18, 12, 4, 2, 26, 11, 4; 68469 cells) has **70.16 degrees**. Otherwise at most 69.05 (M) and 68.81 (study); skewness at most 2.62 | **no** |
| P1 | faces between layers at most 31.2 degrees, once 58.2 (`rom_reference()`, M times 1.17) | yes |
| H1 | a091b087d35e75bc and 717833af4abd7082 on 3dd52149d and on this branch; no file under a `src` folder differs | yes |
| H2 | 6, 3 and 2 tests pass | yes |

**The miss.** The largest angle is at the tip, beside the pressure node `u_p`: the place that suffers when there are few cells across. 14 times 0.88 is 12.3, so `n_side` rounds down to 12 while `n_chord` is 35. Looked at after the run: with `n_side` 13 the same mesh has 66.3 degrees. The rule of the family is not changed; the page on meshing says to round `n_side` up. The missed mesh is the ignored test `w1_the_default_fan_at_088_known_miss`.

**P1 has less margin than thought**: 58.2 against 60 in one mesh, where the largest angle (69.0) lies at the tail of the pressure side. Such single meshes are why `rcfd check-mesh` stays necessary.

**Mutations.** MU1: caught, 73.1 degrees on A1 of the default fan; the study family passes with it. MU2: caught, but not by Q1 as registered: the generator refuses S2 and A1 as folded before anything is measured. MU1 is committed as `offset_seam_counts_f1319.mutation.patch`.

**For the fan studies.** C, M and F of `rom_reference()` are one family with a constant ratio and have 57.0, 59.0 and 62.6 degrees, all inside. For the default fan they have 66.4, 67.4 and 70.8. S1, S2 and S3 stay inside for both, with fewer cells; the third differs from F by 42 cells along the chord in place of 56.

**Deviation.** After the run the missed mesh was taken out of W1's loop into a test of its own; no limit, count or other mesh changed.

**Decision by the rule: partial**, because W1 has one miss. The acceptance of the item is met: three registered sets between 40000 and 200000 cells inside both limits for both fans, and the hash kept.

Size (agent), actual: partial; 1; 0; 0; 200000

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1417, 2026-12-23, partial: the acceptance is met without a change of the generator. With the counts of F-1300 times 0.75, 0.90 and 1.10 both 120 mm fans have at most 68.3 degrees and a skewness of 2.1 on 46579 to 157531 cells. A family for mesh studies, n_chord 30 beside n_side 14, each mesh 1.41 times as fine as the one before, has 62.8, 66.0, 69.5 (default) and 57.9, 62.7, 66.5 degrees (rom_reference). Coarse meshes failed because single counts were too small; the largest angle is inside a layer, and faces between layers have 31 degrees. Partial by the registered rule: of 32 scales that were not probed before, one missed, 70.16 degrees where n_side rounds down to 12. The mesh of F-1300 keeps its hash.

> Gap: One of 32 held-out meshes misses: the default fan with F-1300's counts times 0.88 has 70.16 degrees, because n_side rounds down to 12 (66.3 with 13). The angle of the default fan grows with refinement, 70.8 degrees at 287438 cells with the counts of the fan studies.

> Follow-up: The angle of an offset-seam mesh does not grow with refinement. Deps: F-1319. Acceptance: behind a new opt-in, the default fan with the counts M of ADR 1417 times 1, 1.41 and 2 stays at or below 68 degrees and a skewness of 4; the cause at the block corner by suction node u_s is named; every mesh without the opt-in keeps its hash; every limit not stated here is registered in the ADR before the run.
