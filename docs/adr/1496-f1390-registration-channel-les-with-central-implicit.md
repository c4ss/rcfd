# ADR 1496: F-1390 registration: the channel LES against the log law with the central convection in the matrix

Status: **REGISTERED 2026-12-24, written before any code of F-1390 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1390-channel-les.md` ([the brief](briefs/f1390-channel-les.md)) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1390-channel-les` at c31a4b3e0. Scratch folder `E:/projects/cfd/w49i-work/f1390-scratch`.

Size (agent): done; 0; 1; 0; 130000

## Acceptance, by clause

- **A1** Every limit not stated by the acceptance is registered here before the run.
- **A2** The channel LES of [ADR 1183](1183-f207-registration-inflow-outflow-channel-les.md) (H1) is run once with `PimpleSettings::central_implicit` ([ADR 1471](1471-f1380-registration-bdf2-with-central-convection.md)), everything else as registered there, against the limits of H1.
- **A3** The text of ADR 1183 and its test stay as they are; a new test carries the setting.
- **A4** The result says whether the log law is met and gives the largest Courant number and speed over the run.

## What is known (not blind)

- The set-up without the option stops as diverged at step 231. With it, a scratch run of 400 steps on the full mesh had a largest speed of 23.3 and a largest Courant number of 1.47 (ADR 1471). That run took no averages, so **nothing is known of the mean profile.**
- ADR 1183 D7: the DNS profile itself lies up to 4.34 % above the log law, 0.66 % from the limit, and the sampling error is about 2 %. It called a miss as likely as a pass. I expect the same. The option does not change the scheme's truncation error in space, so it gives no reason to expect either.
- Nothing has shown that the run stays bounded beyond step 400.

## The case

D2 to D6 of ADR 1183, without a change: 128 x 64 x 32 cells on 8 pi x 2 x pi/2, `Re_tau` 178.12, step 0.005, `piso`, BDF2, central, WALE with its 0.325, the synthetic inflow with seed 1, 3000 steps, averages over steps 1001 to 3000 at the station x = 64.5 dx, both walls and the span, the friction velocity from the computed wall shear. **One setting is added: `central_implicit = true`.**

The new test `crates/rcfd-turb/tests/channel_les_f1390.rs` has its own copy of the set-up, as `channel_les_growth_f1380.rs` has. The averaging and the evaluation are written as in H1.

**Duration and parts.** 2.9 s a step on one local thread (ADR 1471) and 3.6 s on four (ADR 1184; threads gain nothing) make 2.4 to 3.0 h. A hosted machine may need up to twice that, too near the job limit of 6 h. So the run is made in **two parts of 1500 steps**, about 1.2 to 3 h each, in two jobs one after the other. The first writes the state (velocity, pressure, flux, their older levels, the sums), and the second goes on from it; the inflow generator is brought to the same place by drawing its first 1500 steps again. Check R1 shows that a run in parts has the bits of a run in one piece.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| H1 | A2 | The log law: the largest `abs(U+ / (ln(y+)/0.41 + 5.2) - 1)` over the station's rows with `y+ >= 30`, at least one row; the run not diverged in any of the 3000 steps | `<= 0.05` | ADR 1183 H1, F-207 | 0.043 if the LES equals the DNS, with 0.02 of sampling error | 1.15 | validation |
| V1 | A4 | The largest Courant number (`ddt::courant_numbers`) and the largest speed, each over all cells and all 3000 steps, with their steps | reported | acceptance | 1.5 to 2; 23 to 27 | - | report |
| R1 | A2 | 16 x 16 x 8 cells, averages from step 11: 40 steps in one piece against 20, written, read into a new case, 20 more: velocity, pressure, flux, every sum, both maxima | equal bits | A2 | equal | exact | code verification |
| S1 | A2 | The case of this test against the case of ADR 1183: all settings equal but `central_implicit` (compared as their printed text, with the option set back) | equal | A2 | equal | exact | code verification |
| Q | - | clippy of `rcfd-turb` with all targets, format, `docs_site`, every tracked mutation patch still applies, `process_report.py --check` (only `docs/adr/index.md` may be out of date), the proposal check | pass | rules 7, 9, 16 | pass | exact | code verification |

Also printed, without a limit, to judge H1: the friction velocity, every row, and the largest deviation in each of the four blocks of 500 steps of the window.

**A pass or a miss of H1 closes the item**, whose acceptance asks for the answer. F-207's clause is met only by a pass. No second run, seed, window or station is made after a miss. If the run stops as diverged, that is the result, with the step. A part that dies for a reason of the machine (time limit, lost runner) is repeated from its start state, and this is said.

**Order.** The test; R1 and S1 locally; the mutations; then the hosted run on `gate/f1390-channel-les`, with a workflow file that lives on that branch only.

## Mutations

| Id | Change (each committed as a patch of the test's own code) | Must be caught by |
| --- | --- | --- |
| 1 | the second part does not draw the first part's inflow again | R1 |
| 2 | the older velocity level is not read back | R1 |
| 3 | the option is not set | S1 |

No library code is changed.

## Not covered

The Reynolds stresses, a finer mesh, a second seed, the WALE constant (ADR 1184 names 0.5 as the published value; the case keeps 0.325 as registered), the outlet's influence. The case-file key is shown to give the library's bits by ADR 1471 and is not used here.

## Open questions for the maintainer

None before the work.

## Amendment 1 (2026-12-24, while the first part of the hosted run goes, no number of it read): the kind of one row

In the words of rule 14; no check and no limit changes.

| Id | Kind |
| --- | --- |
| V1 | validation |

## Addendum 1 (2026-12-24): results. The run is complete and bounded; the log law is missed

| Id | Result | |
| --- | --- | --- |
| H1 | 3000 of 3000 steps, not diverged. Largest deviation from the log law **0.0847**, at y+ 111, over 17 rows with `y+ >= 30` (limit 0.05) | **missed** |
| V1 | largest Courant number **1.98** at step 1343, largest speed **25.71** at step 2698 | reported |
| R1 | 40 steps in one piece and 20 + 20: equal bits | met |
| S1 | all settings of ADR 1183 but `central_implicit` | met |
| Q | clippy of `rcfd-turb` with all targets, format, every tracked mutation patch applies, the proposal check, `process_report.py --check` | met |
| Q, `docs_site` | runs hosted, see the pull request | open |

**The run.** Hosted run 51563409888 on Windows, commit ae84d0708 of the branch `gate/f1390-channel-les`, two jobs of 77 and 66 minutes, one after the other, nothing repeated. The second job is red because H1 missed. R1, S1 and the mutations ran locally before it.

| Rows (y+) | 31 | 39 | 49 | 61 | 75 | 91 | 111 | 135 | 164 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| deviation from the log law | 0.038 | 0.051 | 0.061 | 0.069 | 0.074 | 0.081 | 0.085 | 0.082 | 0.069 |

| Block of 500 steps | 1 | 2 | 3 | 4 | window |
| --- | --- | --- | --- | --- | --- |
| friction velocity (target 1) | 0.965 | 0.986 | 0.949 | 0.963 | 0.966 |
| largest deviation | 0.089 | 0.060 | 0.107 | 0.085 | 0.085 |

Every block misses the limit, so the miss is not one bad stretch of the average. All rows above y+ 25 lie above the log law.

**Seen after the run, not a check.** The friction velocity at the station is 3.4 % below the target, so the wall shear is 6.8 % too small. H1 divides by the computed friction velocity, as registered. With the target value 1 the same mean velocities would lie within 0.042 of the log law, which is about the distance of the DNS (0.043). So the miss goes with a wall shear that is too small. What makes it too small this run does not say. The limit and the verdict stay.

The test is now `h1_channel_les_with_central_implicit_against_the_log_law_known_miss`, ignored, with the number in its reason. Its body is unchanged since the run.

| Mutation (all committed) | Caught by |
| --- | --- |
| 1 the first part's inflow is not drawn again | R1 |
| 2 the older velocity level is not read back | R1 |
| 3 the option is not set | S1 |

**By clause.** A1: this text. A2: one run, no second seed, window or station. A3: ADR 1183 and its test are unchanged. A4: the log law is not met; Courant number and speed are V1. The option does what ADR 1471 promised: the same set-up without it stops as diverged at step 231.

**Not shown.** Why the wall shear is too small: the mesh, the length of the channel before the station, the inflow, the WALE constant of 0.325 and the average over 10 time units all remain possible. The Reynolds stresses. The outlet's influence. The faces of the periodic pair across the span ran without the time term of [ADR 1497](1497-f1391-registration-order-on-periodic-faces.md), as registered; its share in the miss is not known.

Size, actual: done; 0 further registrations, 1 amendment; 1 hosted run of 2.4 h; 0 questions; bytes read not measured

### For the lead: roadmap entries

> F-1390 done: the channel LES of ADR 1183 with the central convection in the matrix runs all 3000 steps (without it: diverged at step 231), largest Courant number 1.98, largest speed 25.71. The log law is missed: largest deviation 8.5 percent at y+ 111 against 5 percent. The friction velocity at the station is 3.4 percent below its target. F-207 stays partial, its channel clause not met.

> New item, deps F-1390, F-207: Why the wall shear of the channel LES is too small. Acceptance: Every limit not stated here is registered in the ADR before the run. The channel LES of ADR 1496 has a friction velocity 3.4 percent below its target at the station and misses the log law with 8.5 percent. The friction velocity is given along the whole channel, and at least three possible causes (the subgrid constant, the mesh, the inflow or the length before the station) are changed one at a time against that run, each in a run bounded over 3000 steps. The result names the change that moves the friction velocity most, or says that none does by more than the scatter of the blocks. No limit of ADR 1183 changes.

## Open questions for the maintainer after the work

None.

## Addendum 2 (2026-12-24): the hosted run of the light tests, row Q met

Run 51587929020 (Windows, commit a2b6fff2f, this branch with the base of its pull request merged in): R1, S1 and both tests of `docs_site`, 0 failed. The heavy run of H1 was made before that merge, on the library at c31a4b3e0; it was not repeated. The three mutations ran locally, also before it.
