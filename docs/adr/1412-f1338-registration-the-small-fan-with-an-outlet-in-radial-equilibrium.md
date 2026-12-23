# ADR 1412: F-1338 registration: the small 120 mm fan with an outlet in radial equilibrium, mesh study and stall point

Status: **REGISTERED 2026-12-23, written before any code of F-1338 and before any of its runs.** Two meshes were probed beforehand without a flow; that is disclosed below. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1338-fan-radial-outlet.md` ([the brief](briefs/f1338-fan-radial-outlet.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1338-fan-radial-outlet`, base 5f1b4f3c2 (B). Scratch folder `E:/projects/cfd/w49i-work/f1338-scratch`. The page [on fan flow](../fan-flow.md) of this item was committed before this file, as the lead allowed (4452717e1).

Size (agent): done; 0; 9; 0; 250000

**No validation.** No measured data of these fans exist. This item changes no solver code, no default, no shipped case and no recorded number.

## What is known

- [ADR 1402](1402-f1326-registration-the-cycle-of-the-small-fan-outlet-or-blade.md): with one outlet pressure the steady run of `ComputerFan::rom_reference()` cycles. With `radial_equilibrium_outlet` it settles after about 800 iterations on mesh C: torque 2.90296e-3 N m, static rise 15.597 Pa, total rise 29.415 Pa, efficiency 0.592, backflow 1.3 %. One mesh, one point, `upwind`.
- [ADR 1381](1381-f1312-registration-first-flow-of-the-computer-fan.md): the same fan with one outlet pressure settles on none of its meshes. On mesh H, which has faces of 81 degrees, setting G (gradient correction) diverged after 12 iterations and F (`face_flux`) did not. `ComputerFan::default()` settled at its design point on mesh M: torque 0.012556 N m, total rise 47.79 Pa, static rise 4.08 Pa, efficiency 0.788, backflow 0.8 %.
- There, 15 % of the torque of the default fan on M did not come from the walls, and in the cycle of the small fan 39 to 65 %. The cause was the `upwind` scheme.
- ADR 1397 (F-1324, branch `f1324-fan-convection-scheme`) compares schemes on the default fan. Its runs end now; its results were not read for this registration.

## Meshes

Mesh H of ADR 1381 is of **another type** (`h_slit`) than C and M (C-grid with `offset_seam`). Three meshes give an order and a band only if they are one family, so C, M and H cannot. The band comes from C, M and a finer mesh F with the counts that ADR 1397 uses for the default fan. H runs beside them, as the acceptance asks, and shows what the type of the mesh does.

Counts: `n_up`, `n_chord`, `n_down`, `n_side`, `n_nose`, `n_core`, `n_span`, `n_gap`, `n_bl`; growth 1.2.

| Mesh | Counts | First cell [m] | Cells | Ratio in length to the one before |
|---|---|---|---|---|
| C | 10, 28, 14, 10, 3, 2, 21, 9, 3 | 7e-5 | 43305 | |
| M | 14, 40, 20, 14, 4, 2, 30, 12, 4 | 5e-5 | 121572 | 1.411 |
| F | 20, 56, 28, 20, 6, 3, 42, 17, 5 | 3.5e-5 | 341600 | 1.411 |
| H | defaults of `h_slit` | 5e-5 | 138192 | (another type) |

Probed with `rcfd run --check-only`: M and F of `rom_reference` are accepted without a warning.

## The runs

The case of ADR 1381 (steady, `simplec`, k-omega SST, 3000 rpm, start from the uniform inflow) with the outlet of ADR 1402: `radial_equilibrium_outlet`, area average 0, `radial_frame_rate` that of the frame.

| Run | Fan, point | Mesh | Otherwise |
|---|---|---|---|
| `design/C` | `rom_reference`, 0.01836835 m^3/s | C | the control: the run `radial` of ADR 1402 again, now with the balance of the angular momentum |
| `design/M`, `design/F` | the same | M, F | |
| `design/H` | the same | H | `velocity_correction = "face_flux"`, because G diverged there; on C and M both gave the same means |
| `stall/C`, `stall/M` | the same, 0.0113036 m^3/s | C, M | |
| `design/C/far` | as `design/C` | C | outlet 80 mm behind the frame, `n_down` 24: the mesh of the run `far` of ADR 1402 |
| `default/M` | `ComputerFan::default()`, 0.065025 m^3/s | M of ADR 1381, 102420 cells | the only change against ADR 1381 is the outlet |
| `design/M/scheme` | `rom_reference`, design | M | the scheme that ADR 1397 favours, see below |

**The scheme** is taken by a rule, so that no result of this item can choose it: the winner of ADR 1397; without a winner, what it calls the better arm; if none settles there on M, `tvd_minmod`. A change of the relaxation that ADR 1397 needs for it comes along and is named. The run starts from the solution of `design/M` (restart file), as the runs there do. It waits for the addendum of ADR 1397; the others do not.

**Length.** A run stops at 3000 iterations if it is settled then. Otherwise it goes on to 6000 iterations or 330 minutes. A run that the time cuts before 2000 iterations is continued once from its restart file. Below 1e-9 a run is done. Each run is made once.

Hosted, `ubuntu-24.04`, four threads, a temporary workflow on `gate/f1338-fan-radial-outlet`, at most six jobs at a time. Time from ADR 1381: about 0.6 s per iteration on C, 1.5 on M and H, 4.5 on F.

## Definitions

- **Settled, not settled, diverged; torque, total rise, static rise, efficiency, backflow, false part of the torque**: as in ADR 1381. Values are means over the last 1000 iterations; the last value below 1e-9. The scale of the static rise is the model's total rise: 32.64 Pa at the design point, 45.87 Pa towards stall, 69.32 Pa for the default fan.
- **Error band** of `rom_reference` at the design point, if C, M and F settle: the grid convergence index as ADR 1397 registers it. With `r` = 1.411, `d1 = f_M - f_F`, `d2 = f_C - f_M`: order `p = ln(d2/d1)/ln r`, at most 2, and `1.25 abs(d1/f_F) / (r^p - 1)`. If `d2/d1 <= 1` there is no order and the index is `3 abs(d1/f_F) / (r^2 - 1)`. Source: NASA Glenn, "Examining Spatial (Grid) Convergence", NPARC tutorial, as read and cited there. The band of the static rise is given in Pa as well.
- **"Matters"**, for the place of the outlet, the scheme and the outlet of the default fan: a change of more than 3 % in torque, total rise or efficiency, or of the static rise by more than 3 % of its scale. Source: 3 % is the band that ADR 1397 asks of a mesh; a choice that moves the result by more belongs in the error of the number.

## Checks

`crates/rcfd-api/tests/fan_radial_outlet_f1338.rs`; what is needed of the harness of ADR 1402 is repeated there, and that file is not edited.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| R1 every run: verdict, torque, static and total rise, efficiency, backflow, false part | stated for 9 of 9 | acceptance | below | none | solution verification |
| G1 the error band of torque, total rise, static rise and efficiency | stated, or which of C, M, F did not settle | acceptance | 2 to 6 %; static rise 1 to 3 Pa | none | solution verification |
| H1 H against M | stated | acceptance; no part of the band | torque 20 to 40 % lower | none | solution verification |
| F1 `design/C/far` against `design/C`: does the place matter | stated by the definition | acceptance | static rise 0.5 Pa lower; no | none | solution verification |
| S1 `design/M/scheme` against `design/M`: does the scheme matter; false part of both | stated by the definition | the lead's addition 1 | static rise by 1 to 3 Pa; yes | none | solution verification |
| D1 `default/M` against ADR 1381: does the outlet matter | stated by the definition | addition 2 | static rise +1 Pa; no | none | solution verification |
| C1 `design/C` against ADR 1402: torque, static and total rise | `<= 1e-3` relative | both stand still to 1e-5; same case and mesh | 1e-5 | 100 | code verification |
| C2 the case text of `design/C` and `design/C/far` against the harness of ADR 1402: the first byte for byte equal to its `radial`, the second equal to its `far` but for the keys of the outlet | equal | rule 3 | equal | exact | unchanged default output |
| A1 mass balance; efficiency of every settled run | `<= 1e-3`; above 0, at most 1 | ADR 1381, A2 and A3 | 1e-7; 0.6 | 1e4; 0.4 | solution verification |
| P1 every case is accepted, survives a round trip and differs from `design/C` in the keys of its row and in no other | as said | the table of runs | as said | exact | code verification |
| P2 the index on the example of the NASA page (0.97050, 0.96854, 0.96178, ratio 2) | order 1.786170, index 0.103083 % | the published digits | equal | exact | code verification |
| P3 the criterion and the two rules on made-up numbers: settled, drifting, swinging, residual too high; "matters" just above and just below; no order when the differences grow | as said | negative controls of R1, G1, F1, S1, D1 | as said | exact | code verification |

P1 to P3 stay in the suite. The flow runs are one ignored test, chosen by the environment. C2 compares files that the two harnesses write in the hosted job; for `far` the differing lines are printed.

**Mutations** (hosted, on a copy): MU1 the outlet keeps its rate at 0, P1 must fail (committed); MU2 the index leaves out 1.25, P2 must fail; MU3 "matters" compares the static rise with itself in place of the scale, P3 must fail.

## What I expect

C, M, F settle; the static rise grows with the finer mesh, to about 17 Pa, because less false swirl reaches the outlet. H settles with a much lower torque. Towards stall C settles and M may not. Least certain: `stall/M` and G1 of the static rise, a small difference of large numbers. The default fan hardly notices, since its backflow was 0.8 %.

## Decision rule

**Done** if R1, G1, H1, F1, S1 and D1 are stated for the runs named in them, C1, C2, A1 and P1 to P3 are met, and the page on fan flow carries the results. A run that does not settle is a result, not a miss; if C, M or F is one, G1 is met by naming it, and no band is given. **Partial** otherwise, with what is missing named. Nothing is tuned.

Beside this the addendum proposes, and does not build, whether a set-up rule should warn when a rotating case has one uniform outlet pressure, and lists the tracked cases on which it would fire.

## Not covered

Validation; a fan curve; the default fan on C and F or towards stall with this outlet; a fan that blows into a free room; a transient run; the wall cells (ADR 1397 varies them); transition.

## Open questions

None.

## Addendum 1 (2026-12-23): should a set-up rule warn about one outlet pressure in a rotating case?

Written while the runs go; none of their results is used. Nothing is built.

**What the rule would see.** The rules for rotor set-ups are `crates/rcfd-api/rules/rotor_rules.json` (RP101 to RP105), with facts that `rotor_rules.rs` computes from the mesh. A rule RP106 needs one new fact: outlets with `pressure = "fixed"` (or `pressure_outlet` with `pressure_average = "none"`) that are normal to the axis of a rotor, span a range of radii and lie downstream of its zone or in it. Proposed text: "the flow behind a rotor swirls, and its pressure grows with the radius; this outlet holds one pressure over all radii. If the run does not settle or air enters through the outlet, try `radial_equilibrium_outlet`."

**On what it would fire** (by reading the tracked files; no rule was run):

| Files | Known about the flow |
|---|---|
| `cases/axial_fan_cgrid/axial_fan_cgrid.toml`, `cases/axial_fan_sector/axial_fan_sector.toml` | laminar smoke cases at 20 rad/s |
| `example-projects/axial-fan/cases/fan01-passage-upwind.toml` and its copy in `example-projects-linux` | the shipped fan example; no cycle is reported for it |
| seeds a0, a1, a2, t1, t2, t3, t4 in `crates/rcfd-mcp/tests/rotor_rules_f1033` | tests that compare the diagnostics |
| seeds b05, b06 in `validate_case_f1032`, and the same two in `validate_case_corrected_f1032` | the same |

It would not fire on `cases/rotating_channel` (no outlet) or on the sliding annulus cases (no such outlet). The seeds are existing tests: a new finding in them may need the maintainer's yes.

**For it.** The set-up gives no other sign, and in ADR 1402 it cost a run that never settles.

**Against it.** Two fans are known. One cycles (ADR 1402); the other, `ComputerFan::default()`, settles with one pressure (ADR 1381). Before a run nothing in the case tells them apart: the cause is air that comes back through the outlet, and that is known only from the flow. So the rule would warn on all four shipped fan cases without a known fault in any.

**Recommendation: no set-up rule now.** Put the hint where the evidence is, in the diagnosis of a run that does not settle: a rotor, one outlet pressure, and air coming in through that outlet. It fires on no case before a run and needs no edit of an existing test as far as I can see. One result can turn this: if D1 finds that the outlet matters for the default fan too, a set-up that settles also gives a wrong number, only a warning before the run reaches the user, and RP106 is worth its false alarms. The addendum with the results says which of the two holds.

## Addendum 2 (2026-12-23): the lead's answer to addendum 1, and the scheme of the ninth run

**The lead decided:** no set-up rule now. The hint in the diagnosis becomes a follow-up of this item. Its acceptance, to go into the proposal file with the results:

> A steady run with a rotor that does not settle names one outlet pressure as a possible cause. Every limit not stated here is registered in the ADR before the run. When the diagnosis of a steady run that has not settled is formed, and the case has a rotating frame, an `mrf` zone or a sliding rotor, an outlet with one pressure over all radii and air that enters through that outlet, the diagnosis says so and names `radial_equilibrium_outlet`. It says so for the run `base` of ADR 1402 (one pressure, cycles) and not for its run `radial`, nor for a run that settles, nor for a case without a rotor. No shipped case gets a new message, no default changes, no existing test is edited.

**The scheme of `design/M/scheme` is `tvd_minmod`**, by the rule registered above: it is the winner of ADR 1397 (addendum 1, section 4, commit 0ab6ce5ce). It needs no change of the relaxation there. The run starts from the restart file of `design/M` when that run has ended.

## Addendum 3 (2026-12-23): the seven runs that have ended

Hosted run 51326642646. `design/F` still goes there, and `design/M/scheme` was started today (run 51379826742). So the error band (G1), the scheme (S1) and the decision are open, and a last addendum gives them. No measured data of these fans exist; nothing here is a validation.

| Run | Verdict, iterations | Torque [N m] | Total rise [Pa] | Static rise [Pa] | Efficiency | Backflow | False part of the torque |
|---|---|---|---|---|---|---|---|
| `design/C` | settled, 3000 | 2.90296e-3 | 29.415 | 15.597 | 0.592 | 1.3 % | 0.53 |
| `design/M` | settled at 6000, not yet at 3000 | 3.01764e-3 | 28.861 | 15.878 | 0.559 | 5.5 % | 0.37 |
| `design/H` | settled, converged at 2161 | 1.41909e-3 | 16.356 | 2.125 | 0.674 | 0.02 % | 2.37 |
| `design/C/far` | settled, 3000 | 3.03402e-3 | 32.918 | 18.160 | 0.634 | 0 | 0.59 |
| `stall/C` | **not settled**, 6000 | 3.27786e-3 | 44.856 | 24.042 (23.81 to 24.33) | 0.492 | 0 | 0.30 |
| `stall/M` | settled, 3000 | 3.37920e-3 | 47.294 | 27.608 | 0.504 | 0 | 0.22 |
| `default/M` | settled, converged at 713 | 1.254351e-2 | 48.236 | 7.732 | 0.796 | 0 | 0.12 |

| id | Limit | Result | Met |
|---|---|---|---|
| R1 | stated for 9 of 9 | 7 of 9 | open |
| G1 | stated | waits for `design/F` | open |
| H1 | stated | against M: torque 53 % lower, total rise 43 % lower, static rise 2.1 against 15.9 Pa | stated |
| F1 | stated by the definition | **matters**: torque +4.5 %, total rise +11.9 %, efficiency +7.1 %, static rise +2.56 Pa (7.9 % of the scale) | stated |
| S1 | stated by the definition | waits for `design/M/scheme` | open |
| D1 | stated by the definition | **matters**: static rise 7.73 against 4.08 Pa, +3.65 Pa (5.3 % of the scale, limit 2.08 Pa); torque -0.1 %, total rise +0.9 %, efficiency +1.0 % | stated |
| C1 | `<= 1e-3` | below 2e-5 for all three | yes |
| C2 | equal | equal; `far` differs in the keys of the outlet only | yes |
| A1 | `<= 1e-3`; 0 to 1 | at most 2e-8; 0.50 to 0.80 | yes, for 7 |
| P1 to P3 | as said | pass; MU1 to MU3 caught | yes |

### Where my expectations failed

- **F1, the place of the outlet.** I expected 0.5 Pa less static rise and no effect that matters. It is 2.56 Pa more, and every number moves by more than its limit. Why was not examined. Two things differ between the runs: with the near outlet 1.3 % of the flow comes back, with the far one none; and the part of the torque that no wall supplies grows from 0.53 to 0.59.
- **D1, the default fan.** I expected no effect that matters, because its backflow was only 0.8 %. A run that settles with one outlet pressure can still give a wrong static rise.
- **H1.** Expected 20 to 40 % less torque; it is 53 %.
- **Towards stall** I expected C to settle and M perhaps not. It is the other way round.

### What the place of the outlet means for a figure that a user reads off

The static rise of the small fan on mesh C is 15.6 Pa with the outlet of ADR 1402 and 18.2 Pa with one 80 mm behind the frame. The difference is 16 % of the figure and is caused by the user's choice of the domain, not by the fan. The step from mesh C to M moves the same figure by 0.28 Pa only. So a small change under refinement says nothing about this error. Which place is right for a fan in a case is not answered here; F-1339 asks it. Until then a static rise needs the place of its outlet beside it, and two fans may be compared only with the outlet at the same place.

### Mesh type H

`h_slit` settles best of all and gives the worst answer: half the torque, a seventh of the static rise, and a torque balance in which 2.4 times the torque of the walls comes from no wall. Its efficiency, 0.67, is the highest of the design runs of this fan, so it even looks good. **Nobody should design with it.** The page on fan flow says so.

### The set-up rule

Addendum 1 named the case that would turn its recommendation, and D1 is that case. The lead reopened the rule: F-1345, ADR 1419, warning RP106. The hint in the diagnosis (addendum 2) stays a follow-up of this item.

## Addendum 4 (2026-12-23): `design/F`, and a correction to addendum 3

| Run | Verdict, iterations | Torque [N m] | Total rise [Pa] | Static rise [Pa] | Efficiency | Backflow | False part of the torque |
|---|---|---|---|---|---|---|---|
| `design/F` | **not settled**, stopped by the time at 3403 | 3.03929e-3 | 31.986 | 21.198 (20.95 to 21.42) | 0.615 | 0 | 0.29 |

The run repeats itself every 53 iterations. The torque swings by 1.35 %, above the limit of the criterion; the static rise by 0.47 Pa. The mass balance is 4e-10 (A1 met).

**G1: no error band.** The rule asks that C, M and F settle, and F did not. G1 is met by naming it. The differences, which are no band: from C to M the static rise changes by +0.28 Pa, from M to F by +5.32 Pa; the total rise by -0.55 and +3.13 Pa; the torque by +4.0 % and +0.7 %. The changes of both rises grow with refinement. **Neither the static nor the total rise of this fan is converged on these meshes.** The backflow goes 1.3 %, 5.5 %, 0.

**Correction.** Addendum 3 says that the step from C to M moves the static rise by only 0.28 Pa and draws from it that refinement does not show the error of the outlet's place. The number is right, the conclusion is not: the next step moves it by 5.3 Pa, twice the effect of the place. C and M agree by chance. Both errors are there, and neither is bounded. The page on fan flow is corrected with this addendum.

## Addendum 5 (2026-12-23): results of all checks, the scheme, the decision

Hosted run 51379826742, on the binary and the restart file of run 51326642646.

| Run | Verdict, iterations | Torque [N m] | Total rise [Pa] | Static rise [Pa] | Efficiency | Backflow | False part of the torque |
|---|---|---|---|---|---|---|---|
| `design/M/scheme` (`tvd_minmod`) | **not settled**, 6000 | 3.15649e-3 | 29.684 | 15.278 (13.63 to 16.56) | 0.550 | 12.2 % | 0.056 |

The run repeats itself every 71 iterations, also with the outlet in radial equilibrium. The torque swings by 8 %. The mass balance is 1.5e-9.

**S1: the scheme matters**, by the torque: +4.6 % (limit 3 %). Total rise +2.9 %, efficiency -1.7 %, static rise -0.60 Pa (1.8 % of the scale) stay below their limits. These are means over a cycle, and an iteration is no time step; they answer S1 by its definition and are no result for the fan. The false part falls from 0.37 to 0.056, as ADR 1397 found for the default fan. I expected the static rise to move by 1 to 3 Pa; it moved less.

So the outlet removes the cycle of ADR 1402 only together with `upwind`, and on the finest mesh not quite even then. `upwind` damps, and part of what looks settled may be its work. That is a guess, not a finding.

| id | Limit | Result | Met |
|---|---|---|---|
| R1 | stated for 9 of 9 | 9 of 9 (addenda 3 to 5) | yes |
| G1 | stated, or which did not settle | no band: `design/F` did not settle | yes |
| H1 | stated | addendum 3. Against C: torque 51 % lower, total rise 44 % lower, static rise 2.1 against 15.6 Pa | yes |
| F1 | stated by the definition | matters (addendum 3) | yes |
| S1 | stated by the definition | matters | yes |
| D1 | stated by the definition | matters (addendum 3) | yes |
| C1, C2 | `<= 1e-3`; equal | below 2e-5; equal | yes |
| A1 | `<= 1e-3`; 0 to 1 | at most 2e-8 for all nine; 0.50 to 0.80 | yes |
| P1 to P3 | as said | pass; MU1 to MU3 caught | yes |

**Deviations.** `design/F` was stopped by the registered 330 minutes at iteration 3403, not at 6000; its cycle had repeated without change for more than 1000 iterations. The ninth run was made by a second hosted workflow while `design/F` still went. Otherwise none.

**Not run:** nothing that was registered.

**Decision by the rule: done.** Every row is stated or met, and the page on fan flow carries the results. Done does not mean that the numbers are good: the pressure rise of this fan is not converged.

Actual size: done; 0; 9; 0; 250000

### For the lead: roadmap entries

Status: done.

> ADR 1412, 2026-12-23, done: the small 120 mm fan (rom_reference) with radial_equilibrium_outlet, nine runs. At the design point meshes C and M settle (static rise 15.6 and 15.9 Pa), the finest mesh F does not (21.2 Pa, a small cycle), so no error band can be given and the pressure rise is not converged. The outlet 80 mm behind the frame gives 2.6 Pa more static rise (16 percent of the figure), against the expectation. Mesh type h_slit gives half the torque and 2.1 Pa: not for design. With tvd_minmod the run on M cycles again; the torque that comes from no wall falls from 37 to 6 percent of the wall torque. Towards stall M settles and C does not. The default fan settles with either outlet, but its static rise is 7.7 instead of 4.1 Pa; this reopened the set-up rule (F-1345). The page on fan flow says which outlet to use and which numbers are not for design. No validation, no default changed.

Follow-ups, with their acceptances in `docs/roadmap/proposals/1412-F-1338.json`:

1. A steady run with a rotor that does not settle names one outlet pressure as a possible cause (addendum 2).
2. The small 120 mm fan on meshes of `offset_seam_refinable`: does its pressure rise converge?
