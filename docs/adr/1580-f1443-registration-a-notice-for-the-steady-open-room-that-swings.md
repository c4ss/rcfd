# ADR 1580: F-1443 registration: a notice for the steady open room that swings

Status: **REGISTERED 2026-12-26, written before any code of F-1443 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1443-open-room-notice.md` ([the brief](briefs/f1443-open-room-notice.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 8. Branch `f1443-open-room-notice`, base 9d1cb3b2f. Scratch folder `E:/projects/cfd/w49i-work/f1443-scratch`.

Size (agent): done; 1; 3; 0; 60000

## The question

[ADR 1570](1570-f1438-registration-why-the-steady-room-around-a-free-standing-fan-diverges.md): steady `simplec` leaves out its flux correction at faces where the program sets the pressure. An open room can then swing, grow and break; `solver.simplec_boundary_compensation = true` cures the cases that were tried. The user hears of the key only after the break. The watch of [ADR 1421](1421-f1346-registration-the-pressure-mode-near-the-steep-faces-and-a-notice-during-the-run.md) sees the swing of the room, but is silent on a mesh without faces of 45 degrees, because its advice would not hold there.

## What the old series say

Read again for this registration, no new run: the 40 series of ADR 1570 (`swing_p`, the root mean square swing of the pressure per iteration).

- `body/s1`: the judge of ADR 1421, fed from iteration 801, was met at 3008. So the room needs no new judge, only the right words.
- `box20` (400 cells) breaks at iteration 100. Its changes do not flip their sign at every iteration, so that judge asks for a streak it may never get. It needs a second form.

**The second form**, tried on the series: the swing is at least `K` times the largest swing of iterations 3 to 12, and at least twice that of 10 iterations before. With `K` = 100:

| Series | Met at | Ends |
|---|---|---|
| `box20`, `box40` | 44, 47 | break at 100, 101 |
| the same with nu = 1e-4, 20, 40, 80 cells | 21, 21, 47 | break at 44, 47, 66 |
| `box` with one opening as plain pressure: `xmax`, `ymin`, `ymax` | 145, 54, 125 | break at 168, 66, 129 |
| `box+flux` | 165 | breaks at 167 |
| all 10 series with the key | never | hold |
| `box80`, `box+simple`, `room2` without the key, which hold | never | hold |
| `room1` | never; the first judge has it | breaks at 4531 |

`K` = 10 gives earlier notices and no false one here, but the largest later swing of a series that holds is 0.91 of its start (`room1+outer`), and 12 in `room1+zmin`, which stands at 0.2 Pa. 100 keeps a distance. **These series chose the rule, so they do not test it**; the test is the set of cases at rest (N5), which has not been looked at.

## What will be made

1. The second form in `crates/rcfd-api/src/pressure_mode.rs`, with one more condition: the swing is at least 1 % of the spread (root mean square about the mean) of the pressure over the cells. It keeps a case quiet whose first iterations hardly move. In the series the swing was 16 % or more of the pressure at the jet when the form was met.
2. The new notice comes when either form is met, the run is a steady `simplec` run with the key off, and a face of a patch that is not empty and not periodic has its pressure set by the program (the test of `solver.simplec_boundary_compensation`'s hint after a divergence, ADR 0105, without its periodic faces). It is the event `kind = "pressure_mode"` with the same fields; `fix` and `message` name `solver.simplec_boundary_compensation = true`.
3. On a mesh with faces of 45 degrees or more and the gradient correction, only the old judge speaks, with its old words, at its old iteration.
4. With `velocity_correction = "face_flux"` the old notice stays silent. The new one can come, on any mesh.
5. With `steady_divergence_guard = "residual_growth"` nothing is said, as before.

Once per run, as before. The run is only read: no result, default or recorded number changes.

## Existing tests whose recorded text could move

Looked through before any code: all tests that read a `warning` event, a log or the error stream.

| Test | Why it cannot move |
|---|---|
| `pressure_mode_notice_f1346` T1, T7, the session | meshes of 58 and 60 degrees keep the old judge and words. T7's `face_flux` ramp comes to rest or does not grow a hundredfold: **this is measured, not certain**. T7's made-up swing on 20 degrees uses `ModeWatch::default()`, which knows no open boundary and stays silent |
| `residual_growth_f1315` A5 (no `warning` at all) | opt-in stop: silent. The other counts name their own kind or sentence |
| `residual_growth_cli_f1315` (last line of the error stream) | steep mesh, old judge; a notice comes during the run, not at its end |
| `turbulence_range_f1340`, `turbulence_runaway_*` | count `turbulence_range` alone; 3 to 5 iterations |
| `setup_warnings_w49j`, `sv301_service_w48z`, `store_plan_f834`, `fieldstore_w48d` (no `warning` at all) | 2 or 3 iterations, or a closed cavity, or a run in time; no form can be met before iteration 13 |
| `adapt_store_f476`, `shipped_store_f834`, `laminar_restart_f1317`, `particle_run`, `symmetry_sink_cli_f1223`, `w49j_warnings`, `w19c_run_control` | filter by their own words or rule |
| `open_room_f1438` | writes the notice into its record and asserts nothing about it |
| `diverged-f1367.spec.ts` (Studio) | closed cavity |

None needs an edit. If a run shows otherwise, the work stops there and the lead is told the lines.

## Checks

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| N1 `box20`: one notice, its `fix` and sentence name the key | once, before the run breaks | acceptance | iteration 44, break at 100 | 56 iterations | code verification |
| N2 `box20` with the key | silent, converged | acceptance | 941 iterations | | code verification |
| N3 `body/s1` as it was | notice before iteration 3100 | acceptance | 3008 | 3 % | solution verification |
| N4 `body/s1` with the key, 6000 iterations | silent | acceptance | swing falls | | solution verification |
| N5 the 20 shipped steady `simple` and `simplec` cases and the further ones named below, each to its own end | every one that comes to rest is silent; at least 10 come to rest, at least 5 of them with a set pressure and the key off | acceptance; the 5 are mine | none noticed | | code verification |
| N6 the made-up swing on a ramp of 20 degrees | old watch silent; with an open boundary the new words; on 60 degrees the old words with an open boundary | this ADR | | | code verification |
| N7 `pressure_mode_notice_f1346`, `residual_growth_f1315`, `residual_growth_cli_f1315`, the unit tests of `pressure_mode` | pass, not edited | acceptance | | | code verification |
| N8 `rcfd-api/baseline_hashes` | pass, not recorded again | rule 7 | equal | none | unchanged default output |
| N9 `rcfd-cli/docs_site`; the hosted checks of the pull request | pass | rule 7 | | | code verification |

**Further cases of N5**, plane boxes of 40 x 20 cells, 4 m by 1 m, inflow 1 m/s at `xmin`, walls at `ymin` and `ymax`, nu = 0.01, `simplec`, `upwind`: the other end as `pressure_outlet`, as `opening`, as `vent`, as plain fixed pressure; the plain one with `linear_upwind`; the plain one going on from its own converged file. They are chosen because they are ordinary cases of the four kinds that the notice names. A shipped case that is not at rest at its own `max_iterations` does not count for the 10, and its notice, if any, is reported.

**Planned mutation.** MU1: the second form asks for twice the swing of ten iterations before *at every* iteration of the start and so never comes (`OPEN` factor 100 to 1e300); caught by N1. On Windows and Linux.

Hours: a build with the suite 0.6, the room 0.4 (N3, N4), the cases 1, the Windows and Linux job 0.8: about 3, at most 5; at most two jobs at a time.

## Decision

- **Done**: N1 to N9 are met.
- **Partial** otherwise, with the miss named.

## What I expect, and the risks

I expect all to pass. The risks: the judge of ADR 1421 was silent on every mesh below 45 degrees until now, so a shipped case on such a mesh may meet its slow form while it comes to rest (a growth of ten times in 100 swinging iterations can end by itself); N5 would show it. The real watch reads the room from its first iteration and not from 801, so its iteration may differ from 3008. A run that starts from a saved file with a very quiet start could meet the second form by an ordinary change; the 1 % is against that.

## Not covered

Whether the key cures the case that gets the notice: ADR 1570 showed it for one room and six boxes, and the sentence says so with care. Runs without a swing that grow (the box with plain pressures of ADR 1570), `coupled`, runs in time, periodic faces. The cost of the watch is not measured again; it reads the pressure once per iteration, as before.

## Open questions

None for the maintainer.

## Amendment 1 (2026-12-26, after run 51904088910, before the run that it asks for)

Known when this was written: N1 to N6 are met on Linux. No limit is changed. One thing helps nobody: on `body/s1` the notice names `theta_max` as the nearest patch, the periodic side of the slice. For the new notice periodic faces no longer count as the nearest patch; the old notice keeps its choice. New check **N10**: on a periodic channel the made-up swing in a corner cell, which lies nearer to the seam than to the outlet, names the outlet (exact, code verification). N3 is not run again: the patch does not enter the judgement.

## Addendum 1 (2026-12-26): results

**A user whose steady open room starts to swing is now told so before it breaks, with the key that stops it: `solver.simplec_boundary_compensation = true`. The box of 400 cells is warned at iteration 44 and breaks at 100; the fan's room is warned at 3008 and breaks at 4531. Both are silent with the key. No case that comes to rest was warned, of 25 looked at. All limits are met.**

Hosted runs 51904088910 (the flow cases, `ubuntu-24.04`) and 51909456340 (suites, hashes, mutations, `ubuntu-24.04` and `windows-latest`); 1.2 job hours of 5.

| Limit | Measured | Met |
|---|---|---|
| N1 `box20` one notice before the break | iteration 44, growth 101 since 10; breaks at 100; `fix` and sentence name the key | yes |
| N2 with the key | silent, converged at 941 | yes |
| N3 `body/s1` before 3100 | 3008 of this run (the counter goes on from the 6000 of `body/0` and says 9008); swing 10 times that of 1880 | yes |
| N4 with the key, 6000 iterations | silent; swing 9e-9 Pa at the end | yes |
| N5 cases at rest | 19 of the 20 shipped cases converge, all silent; 11 of them have a set pressure and the key off. The six channels converge, all silent. `fan01-passage-upwind` is not at rest after its 1500 iterations, silent | yes |
| N6 mesh and boundary choose the words | as said; on 60 degrees at iteration 39 as before | yes |
| N7 the older tests of the notice, not edited | pass on both systems, with T7 | yes |
| N8 `baseline_hashes` | pass on both, not recorded again | yes |
| N9 `docs_site` | passes; the hosted checks are those of the pull request | yes |
| N10 (amendment 1) no seam as nearest patch | names the outlet | yes |

MU1 is caught by N1, and the older planted fault of `pressure_mode_notice_f1346` still by its unit test, on both systems. No existing test, golden entry or planted fault was edited, and none moved.

**Expectation**: as expected, N3 to the iteration. The risk that the old judge would speak in a shipped case below 45 degrees did not come true.

**What this does not show.** The rule was chosen on the series of ADR 1570 and tested for false notices on 25 cases at rest; for true ones only the room and the box were run. A swing in another room can be too slow for the first form or not steep enough for the second. That the key cures the case that is warned is shown for one room and the boxes of ADR 1570. A growing flow without a swing is not noticed.

**Deviations**: amendment 1.

**Not run:** none of the registered checks. The cost of the watch was not measured (said under *Not covered*).

**Decision by the rule: done.**

Actual size: done; 1; 2; 0; 60000

### For the lead: roadmap entries

Status: done (the proposal says partial, because an ADR with an amendment cannot propose done; the lead writes it).

> ADR 1580, 2026-12-26, done: a steady simplec run whose boundary sets the pressure is warned once when its pressure swings and grows, on any mesh, and the warning names solver.simplec_boundary_compensation = true. The box of 400 cells is warned at iteration 44 and breaks at 100, the room of the free-standing fan at 3008 and 4531. Silent with the key, and in 25 cases that come to rest (19 shipped, 6 channels). On steep faces the notice keeps its words and iteration. No result, default or hash changed.

Gap: All registered limits are met and the rule of the ADR says done; the entry is partial only because ADR 1580 has an amendment and the lead writes done. Open: true notices were tried on one room and one box only.

Follow-ups: none.
