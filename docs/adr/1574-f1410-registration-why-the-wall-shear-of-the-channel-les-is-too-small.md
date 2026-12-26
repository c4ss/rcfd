# ADR 1574: F-1410 registration: why the wall shear of the channel LES is too small

Status: **REGISTERED 2026-12-26, written before any code of F-1410 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1410-les-wall-shear.md` ([the brief](briefs/f1410-les-wall-shear.md)) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 8. Branch `f1410-les-wall-shear`, base 395fde9c1.

Size (agent): done; 0; 5; 0; 94912

## Acceptance, by clause

- **A1** Every limit not stated by the acceptance is registered here before the run.
- **A2** The friction velocity is given along the whole channel.
- **A3** At least three possible causes are changed one at a time against the run of [ADR 1496](1496-f1390-registration-channel-les-with-central-implicit.md), each in a run bounded over 3000 steps.
- **A4** The result names the change that moves the friction velocity most, or says that none does by more than the scatter of the blocks.
- **A5** No limit of [ADR 1183](1183-f207-registration-inflow-outflow-channel-les.md) changes.

## The balance by hand (arithmetic on the record, no new run)

**What fixes the wall shear here.** In a channel driven by a given pressure gradient, the gradient fixes the mean wall shear, and a wrong scheme shows in the flow rate. This channel is the other kind: the inlet fixes the flow rate, and the pressure gradient follows from the shear. So the mean shear is a true result of the run; nothing forces it to 1.

**The target is not 1 either.** The inlet carries Reichardt's profile, whose bulk velocity on this mesh is 15.488. The DNS (`chan180.means`, all 65 rows, trapezoidal rule) has 15.679 at the same Re_tau. With Dean's friction law, `u_tau ~ U_b^0.875`, a perfect simulation at our flow rate gives **0.989**. That is 1.1 of the 3.4 percent.

**Sampling.** The four blocks of ADR 1496 (0.965, 0.986, 0.949, 0.963) have mean 0.9656 and standard deviation 0.0153. The mean's standard error is 0.0076 if the blocks are independent. The remaining 2.4 percent are 3.1 standard errors; with 3 degrees of freedom that is on the edge of 5 percent (3.18). So chance alone is unlikely, but not excluded.

**Development or scheme.** The mean profile of that run at the same flow rate lies below the DNS from the wall to y+ 60 (by 0.39 of 10.5 at y+ 14) and above it from y+ 65 to the centre (by 0.18 at y+ 115): too little momentum is carried to the wall. Both too weak turbulence behind the inlet and a mesh too coarse to carry the near-wall motion (35 wall units in x, second order) look like this. The balance cannot tell them apart; the friction velocity along the channel and the runs below can. My guess, written before any run: the mesh.

## The runs

Base and one change each. Everything else is the case of ADR 1496: 128 x 64 x 32 cells on 8 pi x 2 x pi/2, step 0.005, PISO, BDF2, central in the matrix, WALE, the inflow with seed 1.

| Run | Change | Why this size | Cells |
| --- | --- | --- | --- |
| B | none; repeated, because the old run kept only one station | - | 262 144 |
| S | WALE constant 0.5 instead of 0.325 | the value its authors set ([ADR 1184](1184-f207-diagnosis-channel-les-step-time.md), section Cw); 2.4 times the subgrid viscosity | 262 144 |
| M | 192 x 64 x 48 cells: x and z finer by 1.5, y and the inflow as they were | takes away 56 percent of a second-order error of the mesh in x and z | 589 824 |
| L | channel 12 pi long with 192 cells in x | a second station 12.57 further from the inlet and as far from the outlet as B's | 393 216 |
| I | time scale of the inflow 0.22/4 instead of 0.22/12 | the other case Davidson (2007) reports to reach the friction velocity (Fig. 9): fluctuations that last three times as long | 262 144 |

Each run makes **6000 steps**; averages from step 1001, so 25 time units instead of 10. The slowest movement here is an eddy as large as the half height, which lives about 1 time unit; the flow needs 0.8 to reach the station and 1.6 to pass the channel.

**Measured quantity.** The friction velocity of a block: the square root of the wall shear averaged over the block, both walls, the span, and all columns of cells whose centre is within 1.5 of the station (12.6645; second station of L: 25.231). The single column of ADR 1496 is also given.

**The blocks.** 500 steps (2.5 time units), ten of them. The integral time of the shear at the station (the autocorrelation summed up to its first zero) is computed for every run. If five times the largest of them is more than 2.5, blocks of 1000 steps are used for all runs.

**The scatter.** For two runs with block means `m1, m2` and standard deviations `s1, s2` over `n1, n2` blocks, the standard error of the difference is `sqrt(s1^2/n1 + s2^2/n2)`. A change **moves** the friction velocity if the difference is larger than the two-sided 99 percent value of Student's t (Welch's degrees of freedom, rounded down) times that error; 99 and not 95, since five differences are looked at. With the scatter of ADR 1496 this sees 2.0 percent and no less.

**The differences:** S - B, M - B, I - B, and from L: the second station against B's station (length), and the first station against B's (outlet).

## What each outcome means

| Outcome | Said |
| --- | --- |
| one difference moves | that change moves the friction velocity most |
| several move | the largest is named; if the two largest differ by less than their own scatter by the same rule, both are named and not ranked |
| none moves | none does by more than the scatter; the size that could have been seen is given |
| B itself lies within the scatter of 0.989 | the 3.4 percent were mostly the target and chance; said first |
| a run stops as diverged | that is its result, with the step; its cause counts as not answered |

A change that moves the friction velocity is a sensitivity, not yet the reason for the shortfall: only one that moves it up towards 0.989 can be that. The result says which it is.

## Cost and parts

ADR 1496: 3000 steps in 77 and 66 minutes on a hosted Windows machine, 2.86 s a step. For 6000 steps: B, S and I 4.8 h each, L 7.1, M 10.7, in all 32 h, with building and set-up **34 job hours**. That is below the 40 of the brief. If the machines are slower than expected, M, which ends last, is cut at the end of a block so that the total stays within 40; it makes at least 3000 steps.

At most two jobs at a time. A part writes its state (velocity, pressure, flux, their older levels, all sums) every 500 steps and stops by itself after a set time; the next part goes on from the file. Check R1 shows that this gives the bits of one piece.

## Checks

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| H1 | A3 | B, S, M, L, I: steps made without divergence | `>= 3000` each | the acceptance | 6000 | 2 | validation |
| H2 | A4 | the five differences by the rule above | a verdict by the table above | the acceptance | M largest, +1 to +2 percent | none (reported) | validation |
| H3 | A2 | friction velocity of every run along the channel, every 8th column of B and the two stations of L | given | the acceptance | - | none (reported) | validation |
| B1 | A4 | momentum balance of B from x = 11.2 to 20.1 over the averaged steps: the fall of the section mean of `p + u^2` against the integral of the measured wall shear (both walls, half height 1) | within 2 percent | first principles: steady in the mean, constant flow rate; viscous normal stresses left out | 0.5 percent | 4 | validation |
| V1 | A3 | largest Courant number and speed of each run; its largest deviation from the log law at the station column | reported, no verdict on H1 of ADR 1183 | A5 | - | none (reported) | validation |
| R1 | A3 | 16 x 16 x 8 cells: 40 steps in one piece against 20, written, read, 20 more: velocity, pressure, flux, all sums | equal bits | the brief | equal | exact | code verification |
| S1 | A3 | the set-up copied from `channel_les_f1390.rs` is its text; the base case made by this test's own builder has the bits of that set-up after 5 steps | equal | A3 | equal | exact | code verification |
| S2 | A3 | each run differs from B in exactly its one entry, and S and I change the velocity after 5 steps | as stated | A3 ("one at a time") | as stated | exact | code verification |
| C1 | A4 | the comparison on made numbers: two sets whose means, deviations and Welch's degrees of freedom are worked out by hand, one pair on each side of the limit; the integral time of a square wave | relative `<= 1e-12`; the verdicts as worked out | tolerances.md, only rounding separates the two | 1e-15 | 1e3 | code verification |
| Q | - | clippy of `rcfd-turb` with all targets, format, `docs_site`, every tracked patch applies, `process_report.py --check`, the proposal check | pass | rules 7, 9, 16 | pass | exact | code verification |

Reported beside them: whether B gives the block values of ADR 1496 for steps 1001 to 3000 at its column. The library has changed since; if the bits differ, B is a second sample of the same case, which is said.

New test file `crates/rcfd-turb/tests/channel_les_f1410.rs`; no library code changes. R1, S1, S2 and C1 run in the pull request; the heavy runs are ignored tests, started by a workflow file on a gate branch only.

Mutations, all committed: 1, the constant of S is not set (S2). 2, the sums are not read back (R1). 3, the standard error is divided by the number of blocks once more (C1).

## Decision rule

Done when H1 is met for B and at least three causes and H2 gives a verdict, whatever it is. B1 missed: the shear or its sum is in doubt, the verdict is withheld and the item is partial. Partial also when R1, S1, S2 or C1 is missed. No run is repeated with another seed, window or size after its result is known; a part lost by the machine goes on from its last file, and this is said.

## Not covered

The mesh in y, the time step, the domain width (pi/2, one or two streak spacings of the outer flow), the seed, the amplitude and length scale of the inflow, the coupled-face time term of [ADR 1497](1497-f1391-registration-order-on-periodic-faces.md). A cause that moves the friction velocity by less than about 2 percent stays unseen.

## Amendment 1 (2026-12-26, after the five runs and their comparison, before the run of B2)

**Not blind.** The five runs and H2 have been read (comparison run 51977854316). **B1 missed: 0.942 against 1 within 0.02.** By the decision rule the verdict is withheld and the item is partial. This amendment changes neither; it finds out what B1 saw.

**What the stored sums show.** In every run the mean velocity of the cells alternates from one column to the next in x, by about 0.005 around 15.5, more towards the outlet. That is little for the velocity, but `u^2` alternates by 0.13 and more, and B1 took one odd and one even column as its ends. With the mean of two neighbouring columns at each end, a choice made after seeing this, the ratios are 0.988 (B), 0.987 (S), 0.992 (I), 0.991 (L) and 0.992 (M). The solver itself moves momentum with the mean of two cells at a face, in which the alternation cancels.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| B2 | A4 | B goes on for 500 steps from its last state (6000). Balance of the cells between the face planes x = 57 and 103 columns, with the solver's own numbers: the momentum `sum phi_f u_f` and the pressure `sum p_f S_f` through the two planes (both with the mean of the two cells of a face) and the change of `sum V u` over the 500 steps, against the sum of the measured wall shear times the area | within 1 percent | first principles: what the discrete equations conserve; left out are the viscous normal stresses and the splitting error of a step | 0.3 percent | 3 | validation |

If B2 holds, the measured wall shear is the force the solver's flow feels, the miss of B1 lies in how B1 was built, and the comparison H2 can be read as it stands. B1 stays missed and the item stays partial. If B2 misses, the comparison stays without a verdict. One run, no repetition.

## Addendum 1 (2026-12-26): results. Four changes move the friction velocity, but the wall shear is not vouched for: no verdict

Runs: 51880244437 (the five runs, 11 jobs, 22.2 job hours), 51977854316 (H2, H3, B1, V1), 51979958406 (B2), all on Windows.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| H1 | `>= 3000` steps each | 6000 each, none diverged | yes |
| H2 | a verdict | numbers below; the verdict is withheld by the decision rule | **no** |
| H3 | given | below | yes |
| B1 | 1 within 0.02 | 0.942 | **no** |
| B2 | 1 within 0.01 | 1.016 | **no** |
| V1 | reported | below | - |
| R1, S1, S2, C1 | as registered | passed at the start of every one of the jobs | yes |
| Q | pass | see the pull request | |

**The base is the run of ADR 1496, bit for bit as far as printed**: the same four block values (0.96465, 0.98574, 0.94865, 0.96317) at its column, the same maxima at the same steps.

### The friction velocity along the channel (steps 1001 to 6000)

| x | 1.7 | 4.8 | 8.0 | 11.1 | 12.7 | 15.8 | 18.9 | 22.1 | 25.2 | 28.4 | 31.5 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| B | 0.996 | 0.949 | 0.940 | 0.952 | 0.960 | 0.971 | 0.983 | 0.993 | - | - | - |
| L | 0.996 | 0.949 | 0.940 | 0.951 | 0.960 | 0.973 | 0.986 | 0.994 | 0.994 | 0.994 | 0.993 |

The friction velocity falls behind the inlet, is lowest at x = 8, and is level only from x = 22 on. The station at 12.7 lies in the developing part; ADR 1183 had taken 10 half heights to be enough.

### The comparison, as measured

Longest integral time 0.234, so blocks of 500 steps, ten for each run.

| Run | Friction velocity | Deviation of the blocks | Minus B | Limit | More than the scatter | Largest deviation from the log law | Largest Courant number | Largest speed |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| B | 0.9594 | 0.0123 | - | - | - | 0.092 | 1.98 | 25.7 |
| S, WALE constant 0.5 | 0.9236 | 0.0119 | -0.0358 | 0.0156 | yes | 0.146 | 1.95 | 25.3 |
| L, second station (x = 25.2) | 0.9939 | 0.0105 | +0.0346 | 0.0148 | yes | not evaluated there | 1.98 | 27.1 |
| I, inflow three times slower | 0.9891 | 0.0119 | +0.0297 | 0.0157 | yes | 0.048 | 2.21 | 26.0 |
| M, mesh finer by 1.5 in x and z | 0.9863 | 0.0119 | +0.0269 | 0.0156 | yes | 0.057 | 2.59 | 25.3 |
| L, first station (outlet further away) | 0.9596 | 0.0118 | +0.0002 | 0.0156 | no | 0.091 | | |

If the balance had held, this would have been said: four changes move the friction velocity and their sizes (2.7 to 3.6 percent) cannot be ranked against each other; three move it up towards 0.989, the length, the inflow and the mesh; the larger constant moves it away. The program's own line on the two largest compares them with their signs (-0.0703), not their sizes; by size S and L differ by 0.0013.

My guess before the runs, the mesh, is not borne out as the one cause.

### Why there is no verdict

B1 compared one odd and one even column, and the mean velocity alternates from column to column (amendment 1). That was a fault of the check. B2 has no such fault and still misses: over 2.5 time units the solver's fluxes give 1.6 percent more force than the measured wall shear (momentum 4.600, pressure 21.770, stored -0.306, wall 26.254). In the friction velocity that is 0.8 percent, less than each of the four differences, and it would have to differ from run to run to change them. That is an argument, not the registered check. Not looked into: the convecting flux of the predictor against the corrected one, the older levels of BDF2 at the ends of the 500 steps, the splitting error at Courant numbers of 2.

**By clause.** A1 met. A2 met. A3 met: four changes, five comparisons. A4 not met: withheld. A5 met.

**Not shown.** What a longer channel does to the log law at its second station. Whether the changes add up. Where the alternation in x comes from; it grows towards the outlet.

Size, actual: partial; 0 further registrations, 1 amendment; 5 runs, 1 comparison, 1 balance; 0 questions; bytes read as in the brief

### For the lead: roadmap entries

> ADR 1574, 2026-12-26, partial: five runs of 6000 steps of the channel LES of ADR 1496 (base, WALE constant, mesh, length, inflow time scale), none diverged; the friction velocity along the channel is given: in the base it falls to 0.940 at x = 8 and climbs to 0.994 at x = 25 in the longer channel, so the station at 12.7 lies in the developing part. Four changes moved it by more than the scatter, but the registered balance of the wall shear missed, so no verdict is given.

> Gap: The comparison has no verdict: the momentum balance that was to vouch for the wall shear missed twice (B1 0.942 within 2 percent; B2, with the solver's own fluxes, 1.016 within 1 percent). Missing: where that 1.6 percent goes. Measured meanwhile, without a verdict: a station twice as far from the inlet +3.5 percent, WALE constant 0.5 -3.6, slower inflow +3.0, finer mesh in x and z +2.7, outlet 0.0; seen from 1.6 percent on.

> New item, deps F-1410: The momentum balance of the channel LES closes with the solver's own terms. Acceptance: Every limit not stated here is registered in the ADR before the run. In a run of the channel LES of ADR 1574 the momentum balance between two planes is closed within 0.5 percent of the wall shear, with every term the discrete step has (the convecting flux of the predictor, the older levels of BDF2, the correctors), or the term that is left open is named with its size. It is said whether the velocity that alternates from cell to cell in x (0.005 around 15.5, more towards the outlet) comes from the outlet. Then the comparison of ADR 1574 is given its verdict or is withdrawn.
