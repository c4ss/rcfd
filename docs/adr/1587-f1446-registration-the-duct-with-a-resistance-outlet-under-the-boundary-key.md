# ADR 1587: F-1446 registration: why the duct with a resistance outlet blows up under simplec_boundary_compensation

Status: **REGISTERED 2026-12-26, written before any code of F-1446 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers `docs/adr/briefs/f1446-resistance-outlet.md` and follows `docs/process/agent-rules.md`, version 8.

Size (agent): partial; 1; 1; 1; 400000

"The key" is `solver.simplec_boundary_compensation = true`. "Z3" is the duct of `duct_diagnosis.rs`: 100 x 2 cells, 2 m, walls of symmetry, a fan inside, a fixed pressure at the inlet, a network outlet with `R = 1000 Q + 40000 Q^2`, both with `relax = 0.02`.

## What is known

[ADR 1572](1572-f1428-diagnosis-the-cells-beside-an-inlet-into-a-porous-zone.md), amendment 2: with the key Z3 ends with an error of 4e43 in the flow; without it, it settles. [ADR 0102](0102-wave41b-simplec-boundary-compensation-forward-vent.md), R2: with the key a forward vent with `K = 10` becomes non-finite at iteration 2767, `K = 2.5` settles; the rows of cells at the vent drift apart. So "blows up with the key on" has at least two known cases, and they need not have one cause.

## By hand

In a duct of uniform flow every iteration of `simplec` with the key moves the mean velocity by `rAtU` times the pressure that is left over, divided by the length: a time step of `9 h/u` at `alpha_u = 0.9`. The two lagged pressures then form a loop with the gain `g K r`, `K = d(p_out - p_fan)/du = 148 m/s`, `r = 0.02`, `g = 9 h/(u L) = 0.045 s/m`: 0.13. The map `[p += r(K u - p), u -= g p]` has the determinant `1 - r` and is stable up to a gain of about 4. **So the loop of the total flow should not blow up by this estimate**, and the resistance outlet is a suspect only. The others: the fan's jump inside (a change of its rise acts with `rAtU`), the duct without loss (any velocity profile is steady there), a mode across the rows, the inlet cell, whose inflow is lagged (ADR 0042) and which therefore has `rAtU = rAU`.

## Design

**Stage 1, observation, no limit.** Hosted, on a throwaway branch, with a probe that prints the flow, the pressures, the largest difference between the rows and between the columns over the iterations. Each case with and without the key.

- *Parts of Z3, one changed at a time*: the network outlet as a fixed pressure at the operating point; the fan as a fixed pressure at the inlet; both; the inlet as a fixed velocity; one row of cells; a porous jump added; `relax` 0.002 and 0.2; `alpha_u` 0.7; the key acting at the inlet alone and at the outlet alone (a switch in the throwaway branch).
- *Other outlets*, in a channel with walls at rest and a channel with symmetry walls, driven by a fixed velocity and by a total pressure: fixed pressure, vent with `K` 1, 2.5 and 10, opening, fan boundary, target mass flow; in a swirling ring: radial equilibrium at two swirl rates and in a rotating frame.

**Stage 2, the control.** The cause found is written down in an amendment, before its run, with the one change that removes only it.

**Stage 3, the list.** The solver's switch is turned on for every steady `simplec` case that does not write the key, by a switch in the throwaway branch. The six files that ran out of time and the 32 that were not run (list of F-1428) run with it off and on. Then every other test binary whose crate reaches the steady solver, with it on, and off where it fails. Shipped cases not run before: `cavity-re400`, `heated-cavity-ra1e3`, the two `-rotated` wing cases. What does not fit into the budget is named.

**A repair** is built only if it is small, acts only with the key on and moves no existing test. It gets an amendment, a test and a planted fault first. Otherwise it is proposed.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| Q1 | Z3 with the key and only the named cause removed: flow against the operating point after 6000 iterations | `<= 5e-3` | the registered limit of Z3 (ADR 0012, `duct_diagnosis.rs`) | 1e-6 | 1000 | solution verification |
| Q2 | the same run: patch pressure against `R(Q)` | `<= 1e-4` | the same | 1e-6 | 100 | solution verification |
| Q3 | Z3 with the key, nothing removed: flow error at iteration 6000, or the run is not finite | `>= 1` | negative control of Q1; 4e43 measured | 1e43 | large | code verification (negative control) |
| Q4 | the named cause put into a duct that settles without it: it no longer settles (flow error, or change of the velocity over the last 300 of 6000 iterations, relative) | `>= 1e-2` | negative control: the cause is sufficient | 1 | 100 | code verification (negative control) |

## Decision rule

Cause named: Q1 to Q4 met, on Linux and Windows. Done: that, and the list complete, each file run or named with its reason. Partial: the cause named and the list with gaps, or the reverse. If no single change meets Q1, the record says so.

**Planned mutation**, only with a repair: the repair taken out behind the key; caught by its Q1 test.

## Not covered

`piso`, `pimple` and `coupled` do not take the key. No default changes. The open room of ADR 1570 and the porous inlet of F-1444 belong to other work.

## Open questions for the maintainer

None at registration.

## Amendment 1, 2026-12-26: stage 1, and the control

Run 51928027868 (ubuntu-24.04, commit in the branch `gate-f1446`, 84 cases). It ran before this amendment; what follows was written before the runs it registers.

**Parts of Z3** (6000 iterations; the operating flow is 3.879e-2 m3/s):

| Changed | Without the key | With the key |
|---|---|---|
| nothing | settles, 3.879039e-2 | **blows up**, -1.7e42 |
| network outlet replaced by a fixed pressure | grows, 1.1 | bounded, 3.45e-2, rows differ by 5e-3 |
| fan replaced by a fixed pressure at the inlet | **blows up**, 1.3e79 | **blows up**, 1.7e40 |
| inlet with a fixed velocity | settles | settles |
| one row of cells | settles | **blows up**, 7e76 |
| a porous jump added | settles | settles |
| `relax` 0.2 | settles | 3.87957e-2, rows still differ by 2.7e-2 |
| `alpha_u` 0.7 | settles | does not settle, no blow-up |
| the key at the inlet alone | | settles |
| the key at the outlet alone | | **blows up**, -3.3e47 |

So: the network outlet is needed, the fan and the rows are not; the flow must be free to follow (not a fixed inlet velocity) and the duct without loss; and the key does it through the **outlet faces**.

**How it starts.** With the key the flow overshoots to 6.7e-2 at iteration 10, falls through zero at iteration 20 and is -0.43 at iteration 25. Each pass through zero throws it further.

**What I take from it.** The time step of `simplec` in a duct is `9 h/u`. The lagged pressure of the outlet and the flow form an oscillator: the pressure follows the flow with `r = 0.02`, the flow answers the pressure through that time step. By the matrix of "By hand" its swing dies by only `r/2 = 1 %` per iteration, while one swing lasts some 17 iterations. That estimate looked at small swings only. The start is a large one, the pressures begin at 0: the flow swings through zero, where `h/u` has no bound, and is thrown out. This is why it is a matter of the resistance outlet, of a duct without loss, and of a small `relax`.

The key takes damping away. In the flux of an outlet face it subtracts `(rAtU - rAU)` times the gradient of the old pressure, but **with the new boundary pressure in that gradient**. A change of the outlet pressure then acts there with `rAU`, not with `rAtU` as a change of any inner pressure does. Without the key it acts with `rAtU`: the flow answers the change of the pressure at once, not only its level, and that damps the oscillator. So without the key the duct settles by the side effect of a fault; with the fan replaced by a fixed pressure even that is not enough.

**The control.** The correction, on the faces and in the cells (`hby_a`), takes the old pressure with the **boundary value that belonged to it**, that of the iteration before. Nothing else changes, and nothing at a fixed point, where both values are equal. A change of the boundary pressure then acts with `rAtU` everywhere.

| Id | Check | Prediction |
|---|---|---|
| Q1, Q2 | Z3 with the key and the control | met |
| Q3 | Z3 with the key | as registered |
| Q4 | the key at the outlet faces alone, in Z3, which settles without it | does not settle |
| O1 (observation) | Z3 with the key, both lagged pressures started at the operating point | settles: the start is the trigger, not the operating point. If it does not, the oscillator itself grows and the account above is wrong in this point |
| O2 (observation) | Z3 with the fan replaced, key and control | not predicted |
| O3 (observation) | all channels and rings of stage 1 with key and control | settle where the key alone settles, with the same flow to 1e-8 |
| O4 (observation) | vent with `K = 10`, key and control | not predicted; a second cause is possible |

If Q1 or Q2 is missed the cause is not named and stage 2 starts again with another amendment.

**The other outlets, from the same run.** Every case that settles without the key settles with it: fixed pressure, opening, fan boundary, target mass flow and radial equilibrium. With the key also settle: vent `K` 1 and 2.5 (blow up without it), opening and fixed pressure behind a total-pressure inlet (blow up or drift without it), fan boundary behind a total-pressure inlet between symmetry walls. With and without the key fail: vent `K = 10` (iterations 2269 to 2919 with it, 91 to 107 without), target mass flow behind a total-pressure inlet between symmetry walls, and the ring in a frame that turns with the fluid (4 rad/s), with radial equilibrium and with a fixed pressure alike.

## Amendment 2, 2026-12-26: the control's result, and the repair

Run 51928806212 (ubuntu-24.04, branch `gate-f1446`, control as in amendment 1).

| Id | Measured | Limit | Met |
|---|---|---|---|
| Q1 | 3.879039179545e-2 m3/s, the operating flow to all printed digits | `<= 5e-3` | yes |
| Q2 | patch pressure 98.97817162123, as the fan's rise there | `<= 1e-4` | yes |
| Q3 | -1.7e42 | `>= 1` | yes |
| Q4 | the key at the outlet faces alone: -3.3e47 | `>= 1e-2` | yes |
| O1 | started at the operating point: **blows up**, 1.0e46 | | prediction wrong, see below |
| O2 | fan replaced: 4.342e-2 with a rest of 7e-5 per iteration, rows differ; no blow-up | | |
| O3 | **wrong for the vents**: with the control vents of `K` 1 and 2.5 blow up, which settle with the key alone. All others settle, flows equal to 1e-10 | | no |
| O4 | vent `K = 10`: fails sooner, iteration 124 to 186 | | |

With the control also settle: Z3 with one row, with `relax` 0.2 and with `alpha_u` 0.7, which do not settle with the key alone.

**O1 does not decide what it was made for.** Only the two pressures were started at the operating point, the pressure field was 0, and the flow jumped to 1.04e-1 in the first iteration. That is no quiet start. It is replaced by O5: Z3 runs 3000 iterations without the key, settles, and gets the key then.

**The cause.** With the key, the correction at the outlet faces takes the old pressure with the new boundary pressure. For an outlet whose pressure is a lagged function of the **total flow** this removes the damping of the loop. Put right for the network outlet, the duct settles; the key at the outlet faces alone breaks a duct that settles.

**For a vent the same choice is right.** ADR 0102 needed it: its law reads the velocity of each cell at the outlet. So the control must not become the rule for all outlets.

**The repair.** It is small, so it is built. With the key, and at the patches of a `network_outlet` only, the correction on the faces and in the cells takes the boundary pressure of the iteration before. That value is the component's own `p_used` before its update, which a restart file already holds: no new state. `SimpleSolver` gets one public field, empty by default, set in `sim.rs` only with the key. Without the key, or without a network outlet, no bit moves. No existing test has both: the key is written `true` in six test files (`feature_registry_f1111`, `simplec_boundary_w41b`, `heat_exchanger`, `fan01_p10_w36d`, `open_room_f1438`, `default_passage_runaway_f1310`), none with a network outlet. The fan boundary keeps the key's rule: it settled in all four channels.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| Q5 | Z3 with the key and the repair in the product, two rows and one: flow, and patch pressure against `R(Q)` | `<= 5e-3`, `<= 1e-4` | as Q1, Q2 | 1e-10 | 1e6 | solution verification |
| Q6 | Z3 with a porous jump: flow with the key and the repair against the flow without the key, relative | `<= 1e-8` | the stationarity limit of `lumped.rs`; a duct of uniform flow has the same solution with and without the key | 1e-11 | 1000 | solution verification |
| Q7 | a run of 40 iterations against 20, a restart file, and 20 more, Z3 with the key: flow and pressures | `0` bits | [ADR 1395](1395-f1317-registration-restart-files-of-laminar-runs-that-hold-their-whole-state.md) | 0 | - | code verification |

O5 (observation): prediction, it settles; then the operating point is stable and the start is the trigger. If it does not, the operating point itself is unstable.

**Planted fault**: the repair's line in `sim.rs` taken out; Q5 catches it. Windows and Linux. Q3 and Q4 are run on Windows too, in the throwaway branch.
