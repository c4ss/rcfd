# ADR 1402: F-1326 registration: does the cycle of the small 120 mm fan belong to the outlet or to the blade

Status: **REGISTERED 2026-12-23, written before any code of F-1326 and before any of its runs.** Recorded tables of ADR 1381 were evaluated beforehand; that is disclosed below. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, for the brief [f1326-fan-cycle](briefs/f1326-fan-cycle.md), by [the rules](../process/agent-rules.md), version 7. Branch `f1326-fan-cycle`, base 574e7d907d0358b66eaa5e172e5d7dfe9c9f48e0 (B). Scratch folder `E:/projects/cfd/w49i-work/f1326-scratch`.

Size (agent): done; 0; 6; 0; 250000

**No validation.** No measured data of this fan exist. This item changes no solver code, no default, no shipped case and no recorded number.

## What is known

[ADR 1381](1381-f1312-registration-first-flow-of-the-computer-fan.md): the steady iteration of `ComputerFan::rom_reference()` does not settle on any mesh, with or without `face_flux`. The static rise swings by half of the model's total rise, the torque by a few per cent, and the flow runs back through the outlet, "a uniform pressure 40 mm behind the frame for a flow that swirls; no run separates it".

**Evaluated beforehand** from the recorded table of its run `rom_reference/design/C/G` (hosted run 51235447195), by the definitions below:

| Iterations | Static rise, mean and range [Pa] | Torque, mean [N m] and range | Period |
|---|---|---|---|
| 1001 to 2000 | 7.008; 17.29 | 2.96524e-3; 4.57 % | 163 |
| 2001 to 3000 | 6.948; 16.96 | 2.96456e-3; 4.46 % | 164 |

The correlation at one period is 0.999: this is a regular cycle, not noise. On mesh M the period is 112, towards stall on C 182. (ADR 1381 says "about 170"; 164 is the same cycle measured more closely.) The run took 1607 s for 3000 iterations on four threads.

ADR 1397 (F-1324, on its own branch) runs sharper schemes on the other fan. Read there: `tvd_minmod` keeps the full linear value at the seam and may need an `upwind` start.

## The runs

The case of ADR 1381: `rom_reference`, 0.01836835 m^3/s, 3000 rpm, mesh C (43305 cells), setting G, start from the uniform inflow. Each run has one change:

| Run | Change |
|---|---|
| `base` | none: the control |
| `radial` | the outlet is `radial_equilibrium_outlet`, area average 0, in the frame's rate (`radial_frame_rate`): `dp/dr = rho c_theta^2 / r` in place of one pressure. The average is the same as before, so the static rise keeps its meaning |
| `far` | the outlet 80 mm behind the frame in place of 40: `axial_extent` 0.135 m |
| `minmod` | `solver.convection = "tvd_minmod"` |
| `lowre` | `turbulence.wall_omega = "low_re"`; ADR 1381 used the default, `"automatic"` |

**The cells of `far`.** With the same 14 cells behind the blade the cells at the outlet would be twice as long and would damp the cycle by themselves. So `n_down` follows by a rule: the smallest even number above 14 with which the longest cell at the outlet is not longer than in `base`, the angle is at most 70 degrees and the skewness at most 4. The test finds it from meshes alone, before any flow. The wake strip gets longer with it, which cannot be avoided: `n_down` is one key for both.

**If `minmod` diverges from the uniform inflow** it is run once more from a restart file of 1000 iterations of `base` (`minmod-restarted`). That is the only conditional run.

**Length.** 6000 iterations each, or until both residuals are below 1e-9, or divergence. The verdict is given twice: after 3000 iterations, which is the criterion of ADR 1381 to the letter, and at the end, so that a change that only acts slowly is not missed. Each run is made once.

The runs are hosted: a temporary workflow on `gate/f1326-fan-cycle`, `ubuntu-24.04`, four threads, one build, at most three jobs at a time. About one hour each; two to three hours elapsed.

## Definitions

- **Settled, not settled, diverged; torque, static rise, backflow**: as in ADR 1381. The scale of the static rise is the model's total rise, 32.6437 Pa. The backflow is the flow that enters through the outlet as a share of the net flow; it is now recorded at every iteration.
- **Window**: iterations 2001 to 3000, and the last 1000.
- **Period**: the place of the largest autocorrelation of the static rise (window, mean taken off) between the first two of its zero crossings that enclose a positive stretch away from 0. It counts as a period if the correlation there is at least 0.5. A range below 5e-3 of the scale has none.
- **Swing of a cell**: the length of the vector (largest less smallest value over the window) of the three velocity components; for the pressure, largest less smallest.
- **Where the cycle sits**: the cells in order of their swing, from the largest, until they fill 1 % of the volume of the passage. The zone that holds most of that volume is the seat. The zones, with `s` the share of the span from hub to blade tip and `z0`, `z1` the ends of the blade:

| Zone | Cells |
|---|---|
| ahead | `z < z0` |
| hub corner | beside the blade, `s < 0.15` |
| tip | beside the blade, `s > 0.9`, gap included |
| blade | beside the blade, between them |
| wake | behind the blade, more than 15 mm before the outlet |
| outlet | the last 15 mm |

The same is given for the pressure, with the mean swing of every zone. For every zone the mean axial velocity and pressure are recorded at each iteration, so that the order in which the zones move can be seen. The place of the largest swing is where the flow reacts most; that it is also where the cycle arises is not shown by it. The five runs show that.

## Checks

`crates/rcfd-api/tests/fan_cycle_f1326.rs`. The harness of ADR 1381 is not edited; what is needed of it is repeated in the new file.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| R1 every run has its two verdicts, range of torque and static rise, backflow (mean and range) and period | stated for 5 of 5 | acceptance | below | none | solution verification |
| R2 the seat of the cycle for every run that does not settle | stated | the lead's words | below | none | solution verification |
| C1 the control: `base` over iterations 2001 to 3000 against the table above: mean torque, range of the static rise, period | 5e-3; 5 % of the range; 2 iterations | 5e-3: the range in which a settled run may move (ADR 1381); 5 %: five times the 1 % by which the swing of two halves differed there; 2: the period moved by 1 between two windows | 1e-5; 0.1 %; 0 | 500; 50; 2 | code verification |
| C2 the case text of `base` is that of ADR 1381, byte for byte, written by the two harnesses in the same hosted job | equal | rule 3 | equal | exact | unchanged default output |
| A1 mass balance of every run that did not diverge | `<= 1e-3` | ADR 1381 A2 | 1e-7 | 1e4 | solution verification |
| P1 every case is accepted, survives a round trip through its text, and differs from `base` in the keys of its change and in no other | as said | "one change per run" | as said | exact | code verification |
| P2 `far`: the rule finds an `n_down`; its outlet is 40 mm further; `n_down`, cells, angle, skewness and outlet cell are printed | found, below 41 | the rule above | 22 to 26 | exact | code verification |
| P3 on made-up series: a sine of period 164 with a slow drift gives 164 +- 1; noise and a constant give none; the criterion tells settled from drifting and swinging | as said | negative control of R1 | as said | exact | code verification |
| P4 a made-up swing set in the cells of one zone gives that zone, for each of the six on mesh C | 6 of 6 | negative control of R2 | 6 | exact | code verification |

P1 to P4 stay in the suite. The flow runs are one ignored test, chosen by the environment.

**Mutations** (hosted, on a copy): MU1 the change of `radial` is not passed on, P1 must fail (committed); MU2 the period is the first zero crossing, P3 must fail; MU3 hub corner and tip are exchanged, P4 must fail.

## To whom the cycle belongs

| Outcome | Said |
|---|---|
| `radial` or `far` settles, by either verdict | **the outlet** |
| neither settles, and in both the static rise still swings by at least half as much as in `base` | **not the outlet** |
| neither settles, and it swings less than that in one of them | **the outlet takes part**: undecided |
| one of them diverges and the other does not settle | undecided |

`minmod` and `lowre` say, in the same way, whether the scheme or the wall treatment removes it; they do not enter the table. If the answer is "not the outlet", the addendum proposes a transient run with a mean over time and its cost (time step, length, seconds per step from what these runs measure). No such run is made here.

## What I expect

`base` repeats. The cycle belongs to the outlet, 60 to 40: the torque hardly takes part, the backflow is large, and a uniform pressure contradicts the swirl. I expect `radial` to settle or to swing far less and `far` to swing on with a longer period. The seat is the wake near the hub or the outlet. `minmod` cycles or diverges; `lowre` cycles as `base` does.
What speaks against the outlet: the period falls with the cell size (164 to 112, close to the 1.41 of the meshes), as that of a numerical wave through the cells would, wherever it starts.

## Decision rule

**Done** if R1, R2, C1, C2, A1 and P1 to P4 are met and the table gives "the outlet" or "not the outlet", in the second case with the transient proposal. **Partial** otherwise, with what is missing named. Nothing is tuned and no run is repeated with another setting.

## Not covered

Validation; mesh M; the point towards stall; `ComputerFan::default()`; the two outlet changes together; an unsteady run; which outlet is right for a real fan.

## Open questions

None.

## Addendum 1, 2026-12-23: results

Hosted run 51290722443, `ubuntu-24.04`, four threads, at most three jobs at a time. All five flow runs went to 6000 iterations; none was cut off and none diverged, so `minmod-restarted` was not needed. No amendment.

**The runs.** The verdicts at 3000 and at 6000 iterations agree for every run. Values are of iterations 5001 to 6000; those of 2001 to 3000 differ in the mean static rise by at most 0.21 Pa, because the window does not hold a whole number of periods.

| Run | Verdict, both times | Torque [N m], range | Static rise [Pa], mean, range (share of the scale) | Backflow, mean, smallest to largest | Period |
|---|---|---|---|---|---|
| `base` | not settled | 2.9630e-3, 4.46 % | 6.74, 16.96 (0.520) | 0.368, 0.088 to 0.608 | 164 |
| `radial` | **settled** | 2.90296e-3, 0.001 % | 15.597, below 1e-4 | 0.0134, constant | none |
| `far` | not settled | 3.0718e-3, 0.91 % | 5.83, 16.07 (0.492) | 0.419, 0.166 to 0.640 | 193 |
| `minmod` | not settled | 3.2908e-3, 0.90 % | 11.72, 13.21 (0.405) | 0.385, 0.094 to 0.609 | 58 |
| `lowre` | not settled | 2.9641e-3, 4.39 % | 6.95, 16.79 (0.514) | 0.363, 0.091 to 0.604 | 166 |

**The checks.**

| Id | Limit | Measured | Met |
|---|---|---|---|
| R1 | stated for 5 of 5 | table above | yes |
| R2 | stated for the runs that do not settle | wake, 4 of 4: 0.75, 0.88, 1.00, 0.75 of the volume with the largest swing; the rest lies in the outlet zone | yes |
| C1 | 5e-3; 5 %; 2 iterations | mean torque 1.3e-6; range 16.9616 against 16.96 Pa; period 164 against 164 | yes |
| C2 | equal | equal, byte for byte | yes |
| A1 | `<= 1e-3` | at most 1.7e-7 at the end | yes |
| P1 | one change each | as said | yes |
| P2 | found, below 41 | `n_down` = 24: 57255 cells, 58.60 degrees, skewness 1.545, outlet cell 11.995 against 12.057 mm | yes |
| P3 | as said | 164; none for noise and constant; the criterion tells them apart | yes |
| P4 | 6 of 6 | 6 of 6, smallest share 0.70 | yes |

The three mutations were caught by the tests named above, MU1 as the committed patch.

**Decision by the table: the cycle belongs to the outlet**, because `radial` settles. It belongs to the condition there, not to its distance: `far` settles by neither verdict and swings almost as much as `base`. No transient run is proposed; the rule asks for one only for "not the outlet". The scheme changes the period and the wall treatment changes nothing; neither removes the cycle.

**Where it sits.** Velocity: near the hub (r 22 to 25 mm; the hub is at 21.5), where it swings by up to 8.1 m/s against a mean axial speed of 1.9 m/s. Pressure: the passage ahead of the outlet zone rises and falls almost as a whole, within 7 iterations of the backflow. The blade hardly takes part: the axial velocity beside it swings by 0.05 m/s in the mean, in the hub corner by 0.7.

**Seen beyond the registration**, from the recorded tables:

- The cell with the largest swing is 18 mm before the outlet in `base` and in `minmod`, and again 18 mm before it in `far`, where the outlet is 40 mm further back. The seat goes with the outlet, not with the blade. By the registered zones it is "wake", by 3 mm.
- The settled flow is another flow, not the mean of the cycle. Means of the last layer of cells, final field:

| r [mm] | `base`: axial, swirl [m/s], p [Pa] | `radial` |
|---|---|---|
| 24.4 | -5.3, 4.5, -4.5 | 4.0, 3.4, -15.9 |
| 38.1 | 0.0, 2.3, 0.1 | 3.3, 5.6, -6.8 |
| 52.4 | 5.7, 3.2, 3.0 | 0.1, 7.3, 9.8 |

  The swirling flow needs about 30 Pa between hub and casing. One uniform pressure does not allow it, and the flow comes back along the hub. The field of `base` is one moment of the cycle.
- `radial` stays within 5e-3 of the scale of its final static rise from iteration 790. Total rise 29.41 Pa, efficiency 0.592; the reduced-order model has 32.64 Pa and 0.549, static 22.38 Pa. That compares two models on one coarse mesh with `upwind`; it validates neither.
- Its residuals stop at 1.4e-6 (u) and 6.2e-6 (p), above the tolerance of 1e-9. One cell at the leading edge on the hub still moves by 0.18 m/s; torque and rise do not feel it. The criterion calls this settled.

**The static rise of ADR 1381 for this fan** (mean 7.0 Pa) is therefore bound to its uniform outlet pressure and is no property of the fan. Its record is not changed.

**The two findings of ADR 1403.** The fan case has neither. Its patches are an inlet, an outlet, three no-slip walls (the casing as a moving wall) and the periodic seam; there is no symmetry, slip, `shear`, `partial_slip` or `marangoni` patch, so no plane that `component_diagonal = "averaged"` could brake along and none that could be open. Checked: 20 iterations of `base` with `averaged` and with `corrected` give the same table and the same final fields bit for bit, so the diagonals never differ here (hosted run 51321725990).

**What I expected and what came.** Right: the outlet, `radial` settles, `far` goes on with a longer period, the seat near the hub, `lowre` as `base`. The period of `minmod` (58) was not foreseen.

**Deviations.** None from the plan. P1 lists `bc_pressure` among the keys that `radial` may change; it equals the default and does not differ. The base was moved after the runs: lead-batch19-1223 at 84d148ea8 is merged. The runs are of the tree before that. On the merged tree P1 to P4 and clippy pass, and the first 20 iterations of `base` equal the recorded ones bit for bit (hosted run 51321725990).

**Not run:** what "Not covered" names; above all a second mesh and the point towards stall with this outlet. That the cycle is gone there too is not shown.

**Decision by the rule:** all rows are met and the table gives "the outlet": done.

Actual size: done; 0 further registrations; 5 heavy runs (1.0 to 1.3 h each); 0 questions; the bytes read were not measured.

### For the lead: roadmap entries

Proposed status: done.

> ADR 1402, 2026-12-23, done: the steady cycle of the small 120 mm fan (rom_reference, design point, mesh C) belongs to the outlet condition. With radial_equilibrium_outlet in place of one uniform pressure the run settles after about 800 iterations; the outlet twice as far away does not stop it (static rise still swings by 16.1 Pa against 17.0), nor do tvd_minmod or wall_omega = low_re. The largest swing sits near the hub, 18 mm before the outlet, wherever the outlet is. The settled flow is another one: static rise 15.6 Pa against a mean of 6.7 to 6.9, backflow 1.3 percent against 36. One mesh, one operating point; no validation, no default changed.

One follow-up: the small fan with this outlet on three meshes and towards stall, and a word in the page on fans. File: `docs/roadmap/proposals/1402-F-1326.json`.
