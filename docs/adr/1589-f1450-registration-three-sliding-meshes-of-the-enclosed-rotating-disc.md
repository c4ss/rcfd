# ADR 1589: F-1450 registration: three sliding meshes of the enclosed rotating disc

Status: **REGISTERED 2026-12-26, before any run of F-1450.** The runs on L1 and L2 and the control are those of ADR 1571, and **their values were known when this was written.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1450-disc-mesh-study.md` ([the brief](briefs/f1450-disc-mesh-study.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 8. Branch `f1450-disc-mesh-study` from `f1049-rotating-disc`.

Size (agent): done; 0; 0; 0; 150000

## The acceptance

The follow-up `rotating-disc-gci` of ADR 1571 ([the record](1571-f1049-registration-an-enclosed-rotating-disc-on-a-sliding-mesh.md)), which the lead enters as F-1450:

> Every limit not stated here is registered in the ADR before the run. The sliding run of ADR 1571 on its mesh L3, unchanged in settings, joins the runs on L1 and L2: the moment coefficients change monotonically and give a GCI of at most 5.8 percent on L3, and the sliding run differs from the control on L3 (0.0037377) by at most 1.5 times that GCI. The wall-distance search of ADR 1578 is on main first; a timing trial says whether the run fits one hosted job.

## What is known

F-1049 lost its GCI because its coarsest mesh, LC, diverged. From its records (`docs/investigations/f1049-rotating-disc/results.json`), Cm at the end of a turn:

| | turn 12 | turn 13 | turn 14 | turn 16 |
|---|---|---|---|---|
| sliding, L1 (3 252 cells) | 0.0036992 | 0.0036971 | 0.0036956 | 0.0036935 |
| sliding, L2 (10 899 cells) | 0.0037529 | 0.0037510 | 0.0037495 | 0.0037476 |

The control on L3 gave 0.0037377. The last turn changes Cm by 0.07 to 0.08 percent at turn 12 and by a factor of about 0.75 less in each further turn. The measured value is 0.003836 with a standard deviation of 5.8 percent.

ADR 1578 made the wall distance faster with equal bits, so the old runs stand beside a new one.

## The run

**Sliding on L3** (40 450 cells) from `scripts/f1049_rotating_disc.py`, mesh and settings as in ADR 1571 amendment 7: 0.36 degrees a step, BDF2, 2 pressure correctors, 3 outer iterations.

**A trial first**, no moment read: 400 steps with 3 and with 5 outer iterations. A setting is *bounded* if it does not diverge, the largest speed stays below 1.0 of the rim's, and the Courant number at step 400 is at most 3 percent above that at step 300. On L1 and L2 that rise was 1.0 and 0.8 percent. The trial decides by this rule:

- 3 outer iterations if bounded; else 5 if bounded; else the work stops and the lead is told.
- Turns: as many whole turns, from 12 to 16, as fit into 5.4 hours by the time of the steps 100 to 400. If 12 do not fit, the work stops and the lead is told.

**T** is the last whole turn that the L3 run completes. The three meshes are compared at the same T, so that what is left of the start is about equal in them.

**With 5 outer iterations on L3** the meshes do not differ by the mesh alone. Then L1 is run with 5 as well, to the same T, and O1 below applies.

**The history is written as it goes:** the status stream with every report at every step, a numbered solution file each turn, and an upload of both about every 50 minutes. A sliding run writes no restart file, so a run that ends early cannot be continued; its whole turns count if there are at least 12.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| G1 | monotone, GCI | Cm of the sliding runs on L1, L2, L3 at turn T; order p from the ratio 1.5; GCI = 1.25 abs(Cm3 - Cm2) / (1.5^min(p,1) - 1), as in ADR 1571 | both changes of one sign, p above 0, GCI at most 5.8 percent of Cm on L3 | the acceptance | 2.5 percent | 2.3 | solution verification |
| C1 | sliding against control | abs(Cm sliding at T - 0.0037377) on L3 | 1.5 GCI, absolute | the acceptance | 1 percent against 3.7 | 3.7 | solution verification |
| V1 | validation | Cm of the sliding run on L3 at T against 0.003836 | 5.8 percent | ADR 1571, V1 | 1.5 percent | 3.9 | validation |
| S1 | settled | change of Cm over turn T, on L1, L2 and L3 | 0.1 percent | ADR 1571, amendment 1 | 0.05 percent | 2 | solution verification |
| S2 | settled | sum of the torques on all walls over the disc's, L3, at T | 1 percent | ADR 1571, S2 | 0.9 percent | 1.1 | solution verification |
| O1 | only with 5 outer iterations on L3 | change of Cm at T on L1 between 3 and 5 outer iterations | a third of the GCI, absolute | the brief | 0.05 percent | 15 | solution verification |
| Y1 | y+ | average, least and largest on the disc and the end wall, L3 | reported | ADR 1571 | 29 on average | none (reported) | solution verification |
| Q1 | rule 7 | the hosted checks of the pull request; `process_report.py --check` | pass | rule 7 | pass | exact | code verification |

**What each outcome means.** G1 missed: the meshes give no error bound, whatever the values. C1 missed with G1 met: the sliding path and the moving wall differ by more than the mesh explains. O1 missed: the GCI mixes the mesh with the outer iterations, and the result says so. A run that diverges or completes fewer than 12 turns misses G1, C1, V1, S1 and S2. **No mesh, setting or limit is changed after the long run has started.**

A caution fixed now: the order from three meshes this coarse can be far from that of the scheme; the wall cell is the same on all of them by design. The GCI is thus a bound of the interior error at this wall treatment.

**Test:** `crates/rcfd-api/tests/rotating_disc_f1450.rs` judges the committed records, without a solver. **Mutation** (committed): Cm of the L3 record lowered by 3 percent; G1 must fail, since the three are then not monotone.

## Cost

Trial 0.5 job hours, the long run at most 5.9, L1 with 5 outer iterations 0.7 if needed: about 7 of 20.

## Decision rule

**Done** if G1, C1, V1, S1, S2 and Q1 hold, with O1 where it applies, and the mutation is caught. **Partial** otherwise.

## Not covered

What ADR 1571 leaves out: the thin sector, half the cavity, the tip gap's slots, the shaft side, laminar flow near the hub. Another wall cell, another step, a full annulus. The control is not run again.

## Addendum 1 (2026-12-26): the trial, and the stop

Hosted run 51931627413 (ubuntu-24.04, four threads), 400 steps on L3 with each setting:

| Outer iterations | Largest speed at step 400 | Courant number at 300 and 400 | Rise (limit 3 percent) | Bounded | Seconds a step, steps 100 to 400 | 12 turns |
|---|---|---|---|---|---|---|
| 3 | 0.730 | 3.740, 3.910 | **4.5 percent** | **no** | 1.89 | 6.3 hours |
| 5 | 0.732 | 3.731, 3.759 | 0.7 percent | yes | 2.27 | **7.6 hours** |

**By the registered rule 5 outer iterations are taken, and with them only 8 whole turns fit into 5.4 hours. 12 are the least, so the work stops here and the lead is told.** The long run was not started. The estimate of 1.2 to 1.5 seconds a step, scaled from L2, was too low. With 3 outer iterations 12 turns would not have fitted either.

"No moment read" was not kept to the letter: the script printed the last event of the status stream, moments included. They give Cm = 0.00376 with 3 and 0.00378 with 5 outer iterations after 0.4 turns, inside the start-up, where Cm still falls by several percent. They decided nothing.

## Amendment 1 (2026-12-26, before the long run)

A sliding run can now go on from its restart file with the same bits (F-1452, ADR 1591, pull request 1444, whose checks cover this case's kind of run: `pimple`, BDF2, SST, a named pair on a sector, resting walls). **The lead allows the long run in two jobs.** What changes:

- **Turns.** The rule stays, with twice the time: as many whole turns, from 12 to 16, as fit into 2 times 5.4 hours at the 2.27 seconds a step of the trial. That is 17, so **16 turns, 8 in each job** (5.0 hours each). The outer iterations are 5, by the trial.
- **The first job** is stopped by its own time limit at 5.4 hours at the latest and keeps the restart files of its last two whole turns. It goes 10 steps beyond turn 8. **The second job** continues from the last whole turn of the first.
- **A new check, X1:** the first 10 steps of the second job against the same steps of the first, every report and monitor in the status stream: equal numbers. If one differs, the long run is not one run, and nothing of the second job is read.
- **T** stays the last whole turn completed. If the first job completes fewer than 8, or the second fewer than planned, T is what there is, and at least 12.
- **L1 with 5 outer iterations** runs to 16 turns in one job, and O1 applies.

Limits, mesh, settings and the other checks are unchanged. Cost: 0.5 job hours used, about 11.5 to come, of 20.

## Amendment 2 (2026-12-26, X1 has missed; before the runs that say why)

**X1 missed.** All 10 steps that both jobs computed differ, from the first one on, by 5e-15 at most (relative) in the moments and 2e-14 in y+ at step 8001, and by 5e-13 at most in either by step 8010. By the rule above nothing of the second job is read. To make the check at step 8010, its values up to step 10539 were already downloaded and Cm at turns 9 and 10 was printed (0.0037520 and 0.0037474). They decide nothing here.

Both jobs had the same commit, runner image, thread count and case, and each built its own program. The processors were not logged. So the check could not tell two causes apart: a state that the file lacks, or two machines that round differently.

**The deciding runs,** in one job with one program: L1 whole over 30 steps against 15 and 15; then L1 from the file of step 15000 and L3 from the file of step 8000, each 10 steps whole, with one thread, and cut after 5. Limit: equal bits in every report, monitor and residual and in the restart file of the end.

- **All equal:** the restart is right and the machine is the cause. X1 is then replaced by X1m: on L3, whole against cut in one job, equal bits, as just described; and the two jobs of the long run differ over their 10 common steps by at most 1e-9 (relative) in every report. The estimate is the 5e-13 above, **which was known when this limit was written**; the limits that the moment is read for are 1e-3 and wider. The second job is then read.
- **Any cut run differs:** it is a fault of the restart. The second job is not used, and F-1452 is repaired first.

## Amendment 3 (2026-12-26, after turns 9 and 10 were read and the deciding runs were done; before the run it describes)

**This changes a registered rule after two values of the second job, turns 9 and 10, had been read** (amendment 2 prints them). The lead decided it, for the cost of a new long run (about 11 job hours).

**The deciding runs** (hosted 52000664803, one job, one program): the cut runs differ on L1 and on L3; a repeat, one thread, and L1 on another machine give equal bits. So the restart file is at fault and not the machine. By reading, it lacks the velocity of the end wall (`resting_walls`), whose normal part is the rounding of the mesh flux, about 1e-16; F-1452 mends it (amendment 3 of ADR 1591, where a run has yet to confirm the cause). The mended code refuses the file of the first job.

**X1 stays missed.** By amendment 2 the second job would not be used. **Instead it is used if X2 holds.** Over the 10 steps that both jobs computed the moments differ by 4e-13 at most (relative), but the difference grew from 5e-15 in those steps, so they say nothing about 8 turns. X2 measures the growth over the whole length on the cheap mesh:

| Id | Check | Limit | Estimate | Kind |
|---|---|---|---|---|
| X2 | L1 with 5 outer iterations and the code of the long run, without the repair: cut at turn 8 and continued to turn 16 against the whole run. Largest difference of the disc's moment, as Cm, over all steps from 8001 to 16000 | the smaller of 3.7e-9 (1e-6 of Cm) and one hundredth of the smallest difference of Cm between two of the meshes L1, L2 and L3 at turn T | 1e-15 to 1e-12 if the flow forgets it, as the settling of the moment suggests | solution verification |

The whole run is the one of job `outer` (run 51948015032). It counts only if the first 8000 steps of the new run have its bits in every report; if not, the whole run is made again beside the cut one. The second part of the limit needs Cm of L3 at turn T, so it is judged when the second job is read; the first part decides whether it is read at all.

**If X2 misses, the second job is not used,** and G1, C1, V1, S1 and S2 are missed with 8 turns.

**What X2 cannot show:** L3 is finer than L1 and may amplify a disturbance that L1 damps. The 10 common steps on L3 are all there is on that mesh.

**The item is partial at most,** also if every other check holds, unless the 16 turns are run again with the mended restart. Cost of X2: about 0.8 job hours.

## Addendum 2 (2026-12-27): the result

**Partial.** The three meshes give no GCI: Cm rises from L1 to L2 and falls from L2 to L3.

### X2, and what the second job may be used for

Hosted run 52015333223 (one job; Intel Xeon 6975P-C). **The job is red, and the registered limit is met.** The new run has the bits of job `outer` in every report over the first 8000 steps, so the comparison counts. Largest difference of Cm between the cut and the whole run on L1, in each turn:

| Turn | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 |
|---|---|---|---|---|---|---|---|---|
| Difference, 1e-17 | 1.07 | 1.30 | 1.30 | 1.14 | 1.22 | 1.37 | 1.37 | 1.14 |

The largest is 1.372e-17, at step 13888, against 3.7e-9. It does not grow from turn 9 to turn 16. The second part of the limit, one hundredth of the smallest difference between two meshes, is 1.1e-7 (L2 to L3), so the first part is the smaller one and governs.

The job is red because its last command compares the two restart files of step 16000 byte by byte, and they differ from byte 80 on. **Byte equality was not reached. That is what X1 asked for, and X1 stays missed.** X2 replaces it for one purpose only: to read the second job. It was written after turns 9 and 10 had been read (amendment 3), and it says nothing about growth on L3 beyond the 10 common steps.

### The values

Run 51948015032: job `outer` (L1, 5 outer iterations) and the jobs `first` and `second` (L3, 5 outer iterations, turns 1 to 8 and 9 to 16). T is 16. The records are in `docs/investigations/f1450-disc-mesh-study/results.json`. The rows with 3 outer iterations are the records of F-1049 (`docs/investigations/f1049-rotating-disc/results.json`; ADR 1571, first table of addendum 1, that is table 1 there).

| Cm at turn | 12 | 13 | 14 | 15 | 16 |
|---|---|---|---|---|---|
| L3, 5 outer | 0.0037414 | 0.0037395 | 0.0037381 | 0.0037370 | **0.0037362** |
| L1, 5 outer | 0.0037103 | 0.0037084 | 0.0037069 | 0.0037058 | 0.0037050 |
| L2, 3 outer (ADR 1571) | 0.0037529 | 0.0037510 | 0.0037495 | | 0.0037476 |
| L1, 3 outer (ADR 1571) | 0.0036992 | 0.0036971 | 0.0036956 | | 0.0036935 |

| Id | Limit | Measured | Met |
|---|---|---|---|
| G1 | monotone, GCI at most 5.8 percent | changes +5.41e-5 (L1 to L2) and -1.14e-5 (L2 to L3): not monotone, no order, no GCI | **no** |
| C1 | 1.5 GCI | difference 1.5e-6, 0.04 percent; no GCI | **no** |
| V1 | 5.8 percent | -2.60 percent | yes |
| S1 | 0.1 percent | 0.024 (L1), 0.023 (L2), 0.022 (L3) | yes |
| S2 | 1 percent | 0.23 | yes |
| O1 | a third of the GCI | Cm on L1 moves by 1.15e-5, 0.31 percent; no GCI | **no** |
| X1 | equal numbers over 10 steps | at most 5e-13, relative | **no** |
| X2 | 3.7e-9 in Cm | 1.4e-17 | yes |
| Y1 | reported | disc face 28.8 on average, 7.1 to 38.6; end wall 24.2, 7.1 to 32.8 | reported |

V1, S1 on L3 and S2 rest on the second job, so on X2.

### What it means

**The meshes give no error bound, whatever the values.** The small difference to the control on L3 has no registered limit to stand against.

**The outer iterations are as large an effect as the last refinement.** Going from 3 to 5 moves Cm on L1 by +1.15e-5; going from L2 with 3 to L3 with 5 moves it by -1.14e-5. So the sign of the last change cannot be put down to the mesh. Whether three runs with 5 would be monotone is not known: L2 was not run with 5, and no run is added after the result.

**All values lie close together.** The sliding runs on L1 to L3 are between 0.0036935 and 0.0037476, a spread of 1.5 percent, and 2.3 to 3.7 percent below the measured value. This is a description, not an error bound.

### Test and mutation

G1, C1 and O1 are kept as ignored `*_known_miss` tests with their limits. **The registered mutation (Cm of L3 lowered by 3 percent, G1 must fail) shows nothing on these records,** since G1 fails without it. Two things take its place, both chosen after the result: a test that the judge of G1 finds the order of a made-up series and refuses it with the finest value lowered by 3 percent; and the committed patch, which lowers Cm of L3 at turn 16 by 4 percent, so that V1 must fail (6.5 percent below the measured value). The hosted checks of the pull request run them; no test ran on the machine where this was written.

Existing tests: none edited. Reference values: none new.

One correction above this addendum: in amendment 1 the link to the file of ADR 1591 became the number of its pull request, because the file is not in main yet and the link would be broken. No other word was changed.

Hosted time: trial 0.5, L1 0.8, L3 5.2 and 5.5, deciding run 0.2, X2 0.6: **12.8 job hours of 20.**

**To repeat the continued runs, F-1452 (pull request 1444) must be in main.** With the restart of the present main a cut run is not the whole run to the last bit; with that change the file of the first job here is refused, and L3 starts from turn 0.

Size, actual: partial; 0; 0; 0; not recorded.

## For the lead: roadmap entries

F-1450: partial. Note:

> ADR 1589, 2026-12-27, partial: the sliding run of the enclosed disc on L3 (40 450 cells, 5 outer iterations, 16 turns in two jobs) gives Cm 0.0037362, 2.6 % below the measured 0.003836 and 0.04 % below the control. L1, L2 and L3 (0.0036935, 0.0037476, 0.0037362) are not monotone, so there is no order and no GCI. The second job continued from a restart file that lacked the velocity of the resting walls; on L1 the same cut changes Cm by 1.4e-17 at most over 8 turns.

Gap:

> No GCI of the moment coefficient: L3 ran with 5 outer iterations, L1 and L2 with 3, and on L1 that change moves Cm as much as the refinement from L2 to L3 does. The run on L3 is not one run to the last bit (X1).

Follow-up `rotating-disc-gci-one-setting`, "The enclosed rotating disc on three meshes with the same outer iterations", deps F-1450, F-1452:

> Every limit not stated here is registered in the ADR before the run. L2 runs with 5 outer iterations to 16 turns, and L3 again in two jobs with the restart of F-1452, whose common steps have equal numbers; with the run of ADR 1589 on L1 the moment coefficients change monotonically and give a GCI of at most 5.8 percent on L3, and the sliding run differs from the control on L3 by at most 1.5 times that GCI.
