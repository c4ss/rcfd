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
