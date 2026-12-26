# ADR 1584: F-1448 registration: the stability table with the measured share of the time step, and an onset along a schedule

Status: **REGISTERED 2026-12-26, written before any code of F-1448 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1448-measured-step-share.md`. Rules: `docs/process/agent-rules.md`, version 8. Branch `f1448-measured-step-share` from 09ba98801. Item: F-1448, the follow-up `aerodamp-step-extrapolation` of [ADR 1577](1577-f1053-registration-aeroelastic-stability-table-and-the-zero-crossing.md).

Size (agent): done; 0; 0; 0; 83042

## What was read

ADR 1577 (the table, its marks and what Theodorsen's section showed), [ADR 1575](1575-f1440-registration-the-cosimulation-fluid-in-a-rotating-frame.md) D6 and its demonstration, `aerodamp_extrapolation.rs` with its test, `stability_table.rs` with its test, `aerodamp_case.rs`.

**What is on main and is used as it is.** `run_point_extrapolated` and `run_case_points_extrapolated` drive a mode at `N` and `2 N` steps per cycle and give `Z = 2 Z(2N) - Z(N)`. Their `step_share` is a fraction of the damping ratio of the single run, `(zeta(N) - zeta)/zeta(N)`. The table needs the amount, `zeta(N) - zeta`, which also exists where `zeta(N)` is 0.

## Design

- **D1.** `stability_table_extrapolated(modes, points, results)` takes the results of the extrapolated driver and gives the same `StabilityTable`. All of ADR 1577 D4 to D6 holds: refusals, lines, crossings. A table is of one kind; the two are not mixed in one line, as their damping differs by the share.
- **D2. Row.** `zeta_a`, `W` and `k_a` are the extrapolated ones, so `zeta` is without the first order of the time step. The share is `zeta(N) - zeta_a`, measured. `w_eff^2 = w^2 + k_a/(m + m_a)` with the extrapolated values (ADR 1567 D4). `FLOW_CHANGES_FREQUENCY` is set if either run has it.
- **D3. Mark.** A measured row is marked `SINGLE_RUN_HAS_OTHER_SIGN` when `zeta` and the damping of the single run, `zeta + share`, differ in sign, zero being a sign of its own. It is another word than that of an estimated row on purpose: there the sign is in doubt, here it is settled up to the second order of the step. The crossings of the single run are reported beside those of `zeta`.
- **D4. The two kinds never look alike.** A measured table has the column `zeta_step_measured` in place of `zeta_step_estimate`, the column `zeta_single_run` in place of `zeta_without_step`, and a column `zeta_step_from` that says `measured` in every row; its JSON rows have the same keys; its files end in `_extrapolated`. `Damping::measured` says it in the library. A table of single runs keeps every byte: there the column's name says `estimate`, and no column is added.
- **D5. Schedule.** `Schedule` is a name, the name of its parameter, and points of the table with a rising value of the parameter (a wind speed, a power, a percentage: the user's). `StabilityTable::along(schedule)` gives per mode the crossings along it. **What an onset means there:** the place on the line through the computed points, joined by straight segments, where the interpolated damping is zero. `at` is the parameter, linear between two neighbouring points; both speeds and the frequency are interpolated by the same fraction and reported. Inside a segment the place does not depend on the choice of the parameter: any two parameters are a linear function of each other there. What the machine does between two points, if it does not follow the straight segment, is not known. The rules of ADR 1577 D6 hold: nothing beyond the points, nothing across a point without a result, zeros as there. Fewer than two points, a point that is not in the table, one named twice, or a parameter that does not rise are errors.
- **D6. Additive only.** No existing function changes its result. No key, command, tool, setting or schema entry. The page `docs/cosimulation-protocol.md` is extended.

## Set-ups

**Step-error mock.** One face, moved along y. With `theta = w dt` it takes the exact velocity over `w` of a harmonic motion, `r_n = (d_n cos(theta) - d_(n-1))/sin(theta)`, and returns `-(C + E theta) r_n`. The damping ratio at `N` steps is `(C + E 2 pi/N)/(2 w^2 m)`, exactly linear in the step, so the extrapolation must give `C/(2 w^2 m)` and the share `E 2 pi/(N 2 w^2 m)`. `w = 9`, `m = 2`, `N = 40`. `C` and `E` are set by the wished `zeta` and share: 3e-3 with 5e-3, 3e-3 with -2e-3, 3e-3 with -5e-3, -1e-3 with 4e-3, -1e-3 with -4e-3.

**Theodorsen's section** of ADR 1577 with the same data and points, its velocity taken from `w dt` so that it is exact at both steps. It has no error of the time step.

**Schedule.** The step-error mock with `zeta(U, O) = 0.02 - 1.2e-3 U - 5e-4 O`, share 3e-3, on a line like a turbine's: `(U, O)` = (4, 4), (7, 7), (10, 10), (13, 10), (17, 10). In the segment of rising rotation `zeta = 0.02 - 1.7e-3 U`, zero at `U = 11.76`, beyond its end at 10. In the segment of constant rotation `zeta = 0.015 - 1.2e-3 U`: **onset at `U = 12.5`, `O = 10`**. A second line, `zeta(U, O) = 0.02 - 2e-3 U - 5e-4 O` on the same points: onset at `U = O = 8`. The frequency of the track is `9/(2 pi)` at every speed of the first and second line, as the driver must run at it.

**Estimate of the rounding.** The fit of 40 to 80 samples keeps about 1e-15 of the largest force. For Theodorsen's section that force is the in-phase one, about 1e-3 in units of the damping ratio, so the measured share is about 1e-18, and at the point next to the onset, where `zeta_a` is 2.7e-8, up to 1e-10 of it is possible though 1e-11 is likely.

## Checks

`crates/rcfd-post/tests/stability_table_measured_f1448.rs`; B in `stability_table_single_runs_f1448.rs`, which also compiles on the base.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| E1 | step-error mock, five rows: `zeta_a` and the share, relative | `<= 1e-10` | the lead's goal; F-1448's text in ADR 1577 | 1e-13 | 1e3 | code verification |
| E2 | marks of the five rows: no, no, yes, yes, no; in the library, the CSV and the JSON | exact | D3 | met | exact | code verification |
| E3 | the same five rows as single runs: `zeta` is the closed form with the step's error in it | `<= 1e-10` | negative control of E1: the two tables differ by the share | 1e-13 | 1e3 | code verification |
| T1 | Theodorsen, extrapolated: onsets 247.877499901 and 289.728060649 m/s, one each | `<= 1e-6` | ADR 1577 T1 | 1.3e-7 | 7 | code verification |
| T2 | the same: no row is marked | exact | the lead's goal | met | exact | code verification |
| T3 | the same: largest share over `zeta_a` in a row | `<= 1e-10` | F-1448's text in ADR 1577 | 1e-11 | 10 | code verification |
| T4 | the same section as single runs: every row beyond the onset is marked, as in ADR 1577 | exact | the lead's goal, "single runs stay marked as today"; negative control of T2 | met | exact | code verification (negative control) |
| K1 | the two kinds: headers, keys, file names and `measured` differ as D4 says; no output of one kind holds the words of the other | exact | the lead's point 1 | met | exact | code verification |
| B1 | single runs: rows CSV, onset CSV and JSON of a small table equal the text written in the test, on the base commit and on the branch | exact | rule 3 | equal | exact | unchanged default output |
| L1 | schedule: both onsets by the closed form: parameter, inflow and rotation speed, relative | `<= 1e-10` | the lead's goal for the mock | 1e-13 | 1e3 | code verification |
| L2 | the same line with the parameter `s = 100, 130, 200, 210, 300`: the same speeds at the onset, relative; the parameter is another | `<= 1e-12` | [tolerances.md](../process/tolerances.md), only rounding separates the two | 1e-15 | 1e3 | code verification |
| L3 | the line that ends at (10, 10): no crossing in range; the line backwards: a return and no onset; a point without a result: not located; the four errors of D5 | exact | ADR 1577 D6, D5 | met | exact | code verification |
| Q1 | fmt, clippy, the pull request's checks; no existing test edited | pass | rules 3 and 7 | pass | exact | unchanged default output |

**Mutation**, committed: the measured share is replaced by the driver's estimate. E1 must catch it on Windows and on Linux.

**Decision rule.** Every row met: done. A miss of E1, T1, T2, B1 or L1: todo. Any other miss: partial.

**Not covered.** The second order of the step; a table that mixes both kinds; a command and a case file (F-1058); an onset inside a two-dimensional field of points that is neither on a line of equal speed nor on a schedule; any real flow.

## Amendment 1, 2026-12-26, before any run of the checks

F-1053 was taken out of main and comes back by a pull request of its own, see addendum 2 of ADR 1577. The three commits of this record are put on that branch as they were; the branch is now `f1448-step-share`. "The base commit" of row B1 is the tip of the returned F-1053, whose `stability_table.rs` equals that of 09ba98801. No limit, row or code changes.

## Addendum 1 (2026-12-26): results

**Every row is met on Linux and on Windows.** Hosted run 51960856536, `ubuntu-24.04` and `windows-2025`, on a throwaway branch with the code of this one.

| Id | Limit | Measured, the larger of the two systems | Met |
|---|---|---|---|
| E1 | `<= 1e-10` | `zeta_a` 3.9e-15, share 1.7e-15, over five rows | yes |
| E2 | exact | no, no, yes, yes, no | yes |
| E3 | `<= 1e-10` | 7.2e-16 | yes |
| T1 | `<= 1e-6` | 247.8774679 m/s, 1.29e-7; 289.7280532 m/s, 2.58e-8 | yes |
| T2 | exact | 0 rows marked | yes |
| T3 | `<= 1e-10` | 1.78e-12 on Linux, 1.27e-12 on Windows, in the rows beside the onset | yes |
| T4 | exact | 12 unstable rows, 12 marked | yes |
| K1 | exact | as registered | yes |
| B1 | exact | equal on the branch and with the `stability_table.rs` of the returned F-1053 | yes |
| L1 | `<= 1e-10` | 0; onsets at `U = 12.5`, `O = 10` and at `U = O = 8` | yes |
| L2 | `<= 1e-12` | 0; the onset lies at `s = 208.33` | yes |
| L3 | exact | as registered | yes |
| Q1 | pass | fmt, clippy of `rcfd-post` and process check pass; the rest in the pull request's checks | open until they end |

**Planted fault:** E1 fails on both systems, as registered; E2, K1, T2 and T3 fail with it. The estimate puts the share beside the onset at 5e3 times the damping there, where the true share is 0.

The seven tests of F-1053 and the test of the extrapolated driver pass in the same run.

### Deviations

None in the checks but amendment 1. The brief allowed one hosted job at a time; the Linux and the Windows job were started together, 6 minutes in all.

### What is not proven

The second order of the time step stays in the damping, and nothing here measures it. All damping is set by the test or by a closed form; no real flow was run. A schedule is taken as straight between its points.

**Existing tests touched:** none.

### Decision

**done** by the registered rule, if the pull request's checks are green.

Size (agent), actual: done; 0; 0; 1; not measured

### Open questions for the maintainer

None.

## For the lead: roadmap entries

F-1448: done. Note:

> ADR 1584, 2026-12-26, done: rcfd_post::stability_table_extrapolated makes the stability table of ADR 1577 from the driver that runs each point with N and 2 N steps per cycle (F-1440): the damping without the first order of the time step, and its measured share in place of the estimate. On a mock with a set step error both come back within 4e-15 (limit 1e-10). On Theodorsen's section, which has no such error, the largest share is 1.8e-12 of the damping, no row is marked, and the onsets stay within 1.3e-7; the table of single runs marks all 12 unstable rows there. A row is marked where the single run has the other sign. StabilityTable::along gives the onset along a schedule on which inflow and rotation change together. Tables of single runs keep every byte. Not done: the second order of the step, a command (F-1058), a real flow.
