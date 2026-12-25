# ADR 1498: F-1392 registration: a collapsing cell in the cavitation coupling

Status: **REGISTERED 2026-12-24, written before any code of F-1392 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1392-collapsing-cell.md) (`docs/adr/briefs/f1392-collapsing-cell.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1392-collapsing-cell` at a9ab9a151 (lead-batch20-1223), called the base, scratch folder `E:/projects/cfd/w49i-work/f1392-scratch`.

Size (agent): done; 0; 0; 2; 71403

## The cause, from ADR 1493 G1

`d = p - p_sat`. A condensing cell loses vapour until its bubbles are nuclei again; from the pressure `d_lo` on, its source stays at the lower bound `lo`. With the radius update of `Cavitation::advance`,

`d_lo = (3 rho_l / 2) ((R - R_0) / (f_cond dt))^2`.

The true source falls from evaporation (`d < 0`) through 0 to `lo` at `d_lo`, and is flat after that. The coupling uses two straight lines: flat at `lo` when the last pressure was above `d_lo`, and the chord through `(p_sat, 0)` when it was below saturation. **If the solution lies between 0 and `d_lo`, each line leads to the other**: the flat one takes away too much volume and the pressure falls below saturation; the chord of evaporation is so shallow that the pressure lands beyond `d_lo`. Neither pressure is ever inside the interval, so its steep line is never used.

## Design

**D1, `VofSettings::cavitation_collapse_chord`, `false` by default.** When a cell goes from its lower bound to `d < 0`, or the other way, from one re-linearisation to the next, its line in the next solve is the one through `(p_sat, 0)` and `(p_sat + d_lo, lo)`. The solve after that uses the lines as now.

For one cell with `a d = b + S(d)`, `a > 0`, this ends the cycle. The line leads into the interval if the solution is there. If it leads beyond `d_lo`, the flat line leads there too, and if it leads below 0, so does the chord of evaporation. For coupled cells this is no proof, only the reason to expect it.

**D2, the same switch: the edge of the band.** Above saturation the band's straight line ends at 1e-3 Pa with the source of that pressure. When `d_lo` is smaller, that source is `lo`, and the law of ADR 1493's `cavitation_band_law` jumps at `d_lo` from `lo d_lo / 1e-3` to `lo`. A cell whose solution lies in the jump has none. ADR 0056 saw such cells in N5: "p about p_sat with tiny bounds". With the switch the line ends at the smaller of the band and `d_lo`, in the linearisation and in the comparison, so the law is continuous.

A cell whose `|lo|` is at most the tolerance of 1e-9 keeps today's lines: its error is below the tolerance, and its slope would be needlessly steep.

**D3.** `Cavitation::collapse_pressure` gives `d_lo`.

The upper bound (no liquid left) is reached by the radius law only at an infinite radius, so it has no such edge and is not treated.

## Checks

New test file `crates/rcfd-fv/tests/cavitation_collapse_f1392.rs`; case of ADR 1493, `sigma = 0.40`, no AMG.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | 20 steps | both opt-ins on: re-linearisations and last difference of each corrector of steps 1 to 20 | every one `< 60` and `<= 1e-9` | acceptance | 15 to 40 | | code verification |
| K2 | control | only `cavitation_band_law`: the same for steps 1 to 5 | step 5 has a corrector at 60 and above 1e-9 | ADR 1493 | as there | exact | code verification |
| K3 | same solution | after step 4, where both runs of K1 and K2 have ended: largest difference of p over the largest p, and of alpha | `<= 1e-6` each | the coupling's 1e-9 per step, 12 correctors, a factor of about 80 | 1e-9 | 1000 | code verification |
| K4 | D3 | `advance` for a vapour fraction of 0.001, 0.01 and 0.5: at `1.0001 d_lo` the nuclei's fraction, at `0.99 d_lo` more than it; at the nuclei `d_lo = 0` | relative `1e-12`; above it by at least a relative 1e-6 of the change | derivation | | exact | code verification |
| K5 | N5 | ADR 0056's corrected venturi (`dt` 5e-5 s, 6000 steps), both opt-ins on: the worst global balance, its step, and the steps above 1e-9 | recorded against 1e-6; the run is finite | acceptance | below 1e-6 if every step ends | | code verification |
| K6 | base | digests of steps 1 and 2 with the defaults, without and with AMG | equal to ADR 1493's four | tolerance table, bit-identity | equal | exact | unchanged default output |
| R1 | unchanged | unedited: `baseline_hashes`, `--lib` of rcfd-fv, `cavitation`, `cavitating_venturi`, `cavitation_stall_f1387`, `cavitation_cost_f1227` | 0 failed; a failure is shown on the base too | rule 3 | 0 | exact | unchanged default output |
| Q | rules | rustfmt, clippy, `process_report.py --check`, `docs_site`, `git apply --check` of all mutation patches | clean, but for generated pages | rules 7, 9 | clean | exact | code verification |

**Recorded, not judged:** K1 with the new switch alone; K5 with neither switch and with `cavitation_band_law` alone, so that each switch's part in N5 is seen; wall times; N4' of ADR 0056 (its 16 sign violations) in the same runs.

### Mutations

MA the change of side is not seen (D1 off): K1. MB `d_lo` without the factor 3/2: K4. MC D2 left out of the comparison: K1 or K5; if neither catches it, D2 is shown to have no effect in these cases, and the results say so. **MA is committed beside the test.**

## Decision rule

**done** when K1 to K4, K6, R1 and Q are met, K5 is recorded, and MA and MB are caught. If K1 misses in some corrector, the cells are named as in ADR 1493 G1 and one amendment may register a further step before its code; if it still misses, the item is **partial**. K5 decides nothing here: whether N5 is met is a matter for F-127. A differing bit in K6 stops the change.

## Not covered

The change of a default: the results end with one recommendation on both opt-ins for the maintainer. Other `sigma`, meshes and time steps; N3 and N4 of F-127; the AMG.

## Amendment 1 (2026-12-24): K5 is missed, the venturi of N5 diverges with the new switch

Written after the first run of every row and before any further code. Nothing above is changed.

K1 to K4, K6 and R1 are met. **K5 is missed: with `cavitation_collapse_chord` the run of N5 does not stay finite**, with `cavitation_band_law` and without it. It ends with a phase-fraction Courant number of 3.4e3 and 4.2e4. With neither switch, and with the band law alone, it takes its 6000 steps (worst balance 4.888e-6 in both). A switch that lets a run diverge that is stable without it is not finished, whatever K1 says, so the item is not done as it stands.

| Id | Recorded | What it decides |
| --- | --- | --- |
| G1 | both switches, N5's case until it fails: for each step with a corrector above 1e-9 its re-linearisations and last differences, the global balance, the largest speed, and the worst cell of the last re-linearisation with pressure, sources and lower bound | the guess below holds when the first step whose balance is above 1e-4 has a corrector at the cap whose worst cell has a linearised source, before clipping, beyond its lower bound |

**The guess:** the pressure solve uses the line without its bound, and only the delivered source is clipped. A corrector that ends at the cap right after a steep line has a flux with a sink far beyond the bound, which the vapour does not deliver. Today's lines do this too, but they are shallow.

If the guess holds, the repair to be registered next must make a corrector at the cap harmless. If it does not, the cells of G1 say what to look at.

## Amendment 2 (2026-12-24): the guess of amendment 1 is wrong; what makes the speed run away

Written after G1's record and before the code and the runs of the rows below. Nothing above is changed. From here no test runs on the local machine (the maintainer's word of this day); the rows below run hosted. G1's own run was stopped for that reason at step 1492, before its end by itself.

**G1: the guess does not hold.** Up to step 1492 the global balance is never above 2.5e-12, so the rule's step with 1e-4 does not come. In steps 1488 to 1491 every corrector ends below 1e-9, in at most 44 re-linearisations, while the largest speed grows from 42 to 66, 102 and 161 m/s. The coupling is solved, and the flow runs away. The few correctors at the cap before (steps 1385, 1401, 1469) miss by at most 3.7e-7: free cells near their lower bound that converge slowly, not a cycle.

**The second guess:** the time step. A cell is 2.5 mm long and a step 5e-5 s, so 50 m/s is a flow Courant number of 1. ADR 0056's first run of this case, with 2.5e-4 s, was lost the same way when the first cavity collapsed. The run may then depend on how hard each collapse is, which any small change moves, and not on the switch as such.

| Id | Recorded | What it decides |
| --- | --- | --- |
| G2a | `dt` 5e-5, arms neither, band law, both: finished or not, largest speed and Courant number with their step, steps above 1e-9, worst balance; for each step above 25 m/s the fastest cell with its vapour fraction before and after and its pressure | the controls on the same machine |
| G2b | the same three arms at `dt` 2.5e-5, to the same end time | the guess holds if "both" finishes |
| G2c | `dt` 5e-5, arms band law and both, with the inlet speed larger by a relative 1e-9, 1e-7 and 1e-5 | the case itself is at its limit if a run with the band law alone is lost too; the switch is to blame if only "both" is lost, in most of its runs |

If G2b's "both" is lost while the other two finish, the second guess is wrong as well, and the switch gives a solution that the scheme cannot follow. Whatever comes out, K5 stays a miss of this item at the registered time step.

## Amendment 3 (2026-12-24): what G2 shows, and a run that can catch MC

Written after G2 (hosted run 51581339883) and before the runs of the row below. Nothing above is changed; G2's numbers are in the results.

G2b: "both" finishes at half the time step, so the second guess holds by its rule. G2c: a run with the band law alone is lost too, with the inlet speed larger by a relative 1e-9, so the case itself is at its limit at 5e-5 s.

**MC has not been caught.** K1 passes under it. K5 fails under it, but K5 also fails without any mutation, so that says nothing. At half the time step the run finishes, and there D2 can be seen.

| Id | Recorded | What it decides |
| --- | --- | --- |
| G3 | MC, both switches, `dt` 2.5e-5: finished or not, steps above 1e-9 | D2 has an effect in this case if the run has at least 10 times the 5 steps above 1e-9 of G2b; otherwise D2 is shown to have none here, as the registration foresaw |

In the same job, on the branch merged with the current base: the test file, MA and MB again, and the digests of K6 for base and tip.

## Addendum 1 (2026-12-24): results

K1 to K4, K6, R1 and the first mutations ran on the local Windows machine (release, 2 threads) before the maintainer's word that tests run hosted; G2 and G3 ran hosted (`windows-latest`, 2 threads): runs 51581339883 and 51592949341. The second one repeats K1 to K4, K6, MA and MB on the branch merged with lead-batch20-1223 at 9f405c31f (70b2b7113).

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| K1 | every corrector `< 60` and `<= 1e-9` | **10 to 42 re-linearisations in all 60 correctors of the 20 steps**, the largest last difference 9.96e-10; step 5: 34, 26, 19; step 15: 24, 17, 13 | yes |
| K2 | step 5 has a corrector at 60 | 34, 60, 60 with 5.9e-6 and 9.2e-6, as in ADR 1493 | yes |
| K3 | `<= 1e-6` each | p 3.9e-10 of the largest, alpha 2.5e-12 | yes |
| K4 | as stated | beyond `d_lo` the nuclei's fraction, before it more; `d_lo` 170 Pa, 5.35e3 Pa and 2.29e5 Pa; 0 below the nuclei | yes |
| K5 | recorded against 1e-6; the run is finite | **lost at step 1508 of 6000**; the worst balance is then 21; up to step 1492 at most 2.5e-12 | **no** |
| K6 | equal to the four digests | `55a8a97763d7de57`, `769d830c5e5d7d2a`; `98affcedc07096ec`, `4cc59218330af15e` | yes |
| R1 | 0 failed | hosted run 51599362583 on 70b2b7113: 28 tests in the ten named files, 0 failed (the files of R1, and `cavitation_dominant_rows_f1386`, `mixture_cavitation_tree`, `case_schema_page`, `docs_site`). `--lib` of rcfd-fv: 120 passed locally before the merge of the base; on the merged branch the unit tests of the pull request run it | yes |
| Q | clean | rustfmt, clippy with `-D warnings`, `process_report.py --check` clean; all mutation patches apply | yes |

### N5, every run

| Chord | Band law | `dt`, s | Inlet speed | End | Worst balance | Steps above 1e-9 | Fastest, m/s | Wrong signs (N4') | Re-linearisations |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| no | no | 5e-5 | as registered | finished | 4.888e-6 | 1541 of 6000 | 21.7 | 19 | 341 825 |
| no | yes | 5e-5 | as registered | finished | 4.888e-6 | 223 | 23.0 | 23 | 190 766 |
| yes | yes | 5e-5 | as registered | **lost, step 1508** | | 11 | | | |
| yes | no | 5e-5 | as registered | **lost** (local run) | | | | | |
| no | yes | 5e-5 | +1e-9 | **lost, step 1523** | | 158 | | | |
| yes | yes | 5e-5 | +1e-9 | **lost, step 1506** | | 6 | | | |
| no | yes | 5e-5 | +1e-7 | finished | 1.216e-5 | 183 | 24.1 | 10 | 162 280 |
| yes | yes | 5e-5 | +1e-7 | finished | 9.240e-4 | 5 | 23.3 | 0 | 159 892 |
| no | yes | 5e-5 | +1e-5 | finished | 1.530e-3 | 193 | 25.8 | 10 | 166 141 |
| yes | yes | 5e-5 | +1e-5 | **lost, step 1705** | | 22 | | | |
| no | no | 2.5e-5 | as registered | finished | 1.716e-4 | 2987 of 12 000 | 21.0 | 750 | 613 302 |
| no | yes | 2.5e-5 | as registered | finished | 3.953e-5 | 490 | 19.2 | 51 | 283 412 |
| yes | yes | 2.5e-5 | as registered | finished | 8.907e-4 | **5** | 21.7 | **0** | **222 300** |

**N5 stays missed in every run**; its limit is 1e-6. ADR 0056 had 1.96e-5; with today's code the defaults give 4.888e-6.

What the runs show:

- **The coupling is closed by the two switches together.** In the finished runs 5 steps in 6000 or 12 000 are above 1e-9, against hundreds to thousands, and the wrong signs of N4' are gone. At half the time step 222 300 re-linearisations take the place of 613 302.
- **The first guess was wrong** (amendment 2): the loss does not come from correctors at the cap.
- **The second guess holds by its rule, but its mechanism was not quite as I wrote it.** The run-away does not start when the Courant number passes 1. It starts at 0.5 to 0.6, in the last column of cells before the outlet (column 79, row 12 twice, row 14 once), when the cavity reaches the outlet and such a cell is 97 % vapour or loses its vapour. From there the speed grows by a factor of 1.3 to 1.8 per step. Finished runs stay below 26 m/s.
- **Small changes decide which run is lost.** A change of the inlet speed by a relative 1e-9 loses the run with the band law alone, which finishes without it. So N5's case has no margin at 5e-5 s, with or without the new switch.
- **It is not shown that the switch has no part in it.** With it 3 of 4 runs with the band law are lost, without it 1 of 4. Eight runs are too few to tell this from chance. At half the time step there is one run for each arm.
- **The balance above 1e-6 is not always the coupling's.** In three finished runs the worst step has a coupling difference of 3e-19 and a balance of 9e-4 to 1.5e-3. There something else leaves the volume open, perhaps the tolerance of the pressure solve; it was not looked into. So even a closed coupling does not meet N5.

### The chord alone

On the wedge, 20 steps with the new switch and without the band law: every corrector from step 2 on ends at the cap with 2.6e-7 to 1.4e-6. The two causes are separate, and both switches are needed.

### Mutations

MA: K1, steps 5 and 15. MB: K4. MC: G3 (hosted run 51592949341), both switches at half the time step: 345 of 12 000 steps above 1e-9 in place of 5, 69 times as many against the 10 of the rule, and 265 819 re-linearisations in place of 222 300. So D2 has an effect; the run finishes either way. That is a record, not an assertion: **no test of the normal suite catches MC**. MA is committed beside the test.

### Deviations and what was not run

Amendments 1 to 3. G1's run was stopped at step 1492 when local tests ended. The function that finds the end of the band's line was rewritten once, because a committed mutation patch of ADR 1493 names lines that I had changed; the patch is untouched and applies. Not run: other cavitation numbers, meshes, the wedge beyond 20 steps, 3-D cases, a cause of the run-away at the outlet.

Size (agent), actual: done; 0; 0; 1; 71403

**Decision by the rule: partial.** The acceptance's own words are met: 20 steps with every corrector closed, N5 run and recorded against 1e-6, an opt-in with unchanged defaults. But the row K5 asked for a run that stays finite, and it does not at the registered time step. As amendment 1 says, that is not a finished switch.

## Open questions for the maintainer

1. The defaults of `cavitation_band_law` and `cavitation_collapse_chord`, together: (a) both stay opt-ins until the run-away at the outlet is understood. (b) Both become the default now. (c) Only the band law. **Recommendation: (a).** Together they close the coupling and save up to two thirds of its work, so they belong together, and one alone leaves the other stall. But as defaults they would lose ADR 0056's venturi at the time step of its existing test, which finishes today.

## For the lead: roadmap entries

Status proposed: partial. Note and follow-ups are in `docs/roadmap/proposals/1498-F-1392.json`. The check of the proposal ends with `unknown-item` until F-1392 is entered.
