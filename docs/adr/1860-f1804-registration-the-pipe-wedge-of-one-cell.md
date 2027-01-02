# ADR 1860: F-1804 registration: the pipe wedge of one cell that runs away

Status: **REGISTERED 2027-01-02 00:15 UTC, before any run and any code of this item.** What had been seen is under "Seen before".

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Rules: `docs/process/agent-rules.md`, version 10. Brief: `docs/adr/briefs/f1804-pipe-wedge-of-one-cell.md`.

Size (agent): open; 0; 0; 0; 0

## Seen before

From F-1796 (ADR 1852, amendment 5, on its branch) and its logs: pipe of radius 0.5 and length 40, core cut out at 0.01, 20 cells across and 100 along, Reynolds number 50,000, first cell at y+ 30, `k_omega_sst`, `simplec`, `alpha_u` 0.8.

* Wedges of 0.05, 0.0873, 0.2 and 0.35 rad run away, the first two within 17 iterations, 0.35 after about 50 quiet ones. 0.5 and 0.8 rad settle. `simple`, `upwind` and `alpha_u` 0.5 do not help.
* A slab of the same cells with both sides along an axis settles; a wedge with one side along an axis does not.
* Laminar wedges of 0.0873 rad neither run away nor settle in 600 iterations.
* Where the log names the largest swing of the pressure, it is in the innermost cells (0.023 from the axis).

Read in the code and the records:

* With both sides at plus and minus half the angle, the explicit cross terms `n_y n_z` of the two sides cancel. So the coupling that `solver.symmetry_coupling = "implicit"` (ADR 1573) makes implicit is zero in this mesh, apart from rounding. This speaks **against** the suspicion the item started with.
* The steady kernels form one momentum diagonal as the mean of the three. The sides raise that of the component across the wedge, by a factor that grows as 1/angle^2, so the pressure acts far too weakly on the other two. `solver.component_diagonal = "per_component"` (ADR 1506, opt-in, for `simple` and `simplec` too) gives each component its own, and its text names "a thin wedge or annulus, where the other two values can run away". **It was not tried on this wedge.**
* The centre of a side face lies farther from the axis than the centre of the cell: the line between them is off the normal by 73 and 62 degrees in the innermost cell at 0.05 and 0.0873 rad, 37 at 0.2 and 17 at 0.35. That is the second suspect, since the part of the friction along a slanted line is explicit.

## Suspects and how they are told apart

| Suspect | Test | It is the cause if |
|---|---|---|
| S1 the mean diagonal | `component_diagonal = "per_component"`, nothing else changed | all four angles settle |
| S2 the slanted side faces near the axis | core cut out at 0.2 in place of 0.01, default diagonal | 0.0873 and 0.2 rad settle although the mean diagonal is as bad |
| S3 the cross terms | the wedge turned by 0.3 rad about the axis against the one at plus and minus half the angle | the turned one grows faster; equal growth refutes it |

S1 and S2 can both hold: then the mean diagonal is the cause where S2's mesh still runs away.

## Table of checks

Growth: the largest pressure change of an iteration over that of the one before, mean over the ten iterations before the run is stopped or, where it settles, over iterations 100 to 200. Settled: `res_u` of the axial component or, where that cannot be had, axial velocity and pressure drop within 1e-4 over the last 500 iterations.

| Id | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| W1 | growth of today's form at 0.05, 0.0873, 0.2, 0.35 and 0.5 rad | above 1 for the first four, below 1 for the last | the logs of F-1796 | 4, 4, 2, 1.2; 0.9 | none | code verification |
| W2 | S1 at 0.05, 0.0873, 0.2, 0.35, 0.5 rad, `simplec` and `simple` | settled, all ten | the item asks for it | settled | none | code verification |
| W3 | friction at 30 to 38 diameters in W2 over the quarter pipe of bricks with the same cells across | 1 percent, each angle | the two bound the same flow; the flat outer face changes the area by 0.5 percent at 0.35 rad | 0.3 percent | 3 | solution verification |
| W4 | S2 at 0.0873 and 0.2 rad, today's form | reported | tells the suspects apart | runs away | none | code verification |
| W5 | S3 at 0.0873 rad: growth of the turned wedge over the other | reported | tells the suspects apart | 1.0 | none | code verification |
| W6 | sides as a rotational periodic pair, 0.0873 and 0.35 rad, today's form | settled, friction within 1 percent of W2 | the way without symmetry planes | settled | 3 | solution verification |
| W7 | laminar wedge at Reynolds number 500 with S1: settled, friction over 64/Re | 2 percent | exact solution, 20 cells across | 0.5 percent | 3 | validation |

## Rule

* W1 to W3 pass: the cure exists and is a key that the program has. Then nothing new is built but a hint before the run, for a steady case with a wedge whose mean diagonal is more than a limit above the others, that names the key, and a passage in the docs. The limit comes from W1 and is registered before the hint is written.
* W2 misses: S2 and S3 decide where to look; a new form is registered in an amendment before its code.
* No default changes.

## Expectation

W2 passes. I expect the rotational pair to settle as well, since no component is singled out there by a plane. I do not expect S3 to matter in this mesh.

## Amendment 1, 2027-01-02 00:16 UTC, before the first run

* The program reports the largest pressure, not the largest change. Growth is therefore formed from the change of the largest pressure from one iteration to the next.
* W2 and W6 judge "settled" by the spread of the pressure and that of the axial velocity over the volume (standard deviation), within 1e-4 over the last 500 of 3,000 iterations. `res_u` has no component of its own in the output, and the component across the wedge keeps it up where that is near zero.
* Friction in W3 and W6: pressure drop between 30 and 38 diameters, over the hydraulic diameter of each mesh with its flat faces. The quarter pipe has eight cells in angle and symmetry planes along the axes.
* W7 uses `nu` 2e-3, Reynolds number 500.

## Addendum 1, 2027-01-02 00:59 UTC: the 22 runs

Friction is the Darcy factor between 30 and 38 diameters; the quarter pipe of bricks gives 0.02139. "Moved" is the larger of the changes of the two spreads over the last 500 of 3,000 iterations.

| Angle, rad | Today: growth, end | `per_component`, `simplec`: growth, friction | over bricks | `per_component`, `simple`: growth, friction |
|---|---|---|---|---|
| 0.05 | 2.9, stopped at 16 | 0.836, 0.02135 | -0.2 % | 0.858, 0.02135 |
| 0.0873 | 5.0, stopped at 17 | 0.842, 0.02135 | -0.2 % | 0.871, 0.02135 |
| 0.2 | 4.3, stopped at 23 | 0.857, 0.02139 | 0.0 % | 0.874, 0.02139 |
| 0.35 | 1.77, stopped at 120 | 0.874, 0.02149 | +0.5 % | 0.880, 0.02149 |
| 0.5 | 0.88, settled, 0.02164 | 0.881, 0.02164 | +1.2 % | 0.889, 0.02164 |

| Id | Result | |
|---|---|---|
| W1 | above 1 for the first four, 0.88 at 0.5 rad | pass |
| W2 | all ten settled, moved below 1e-12 | pass |
| W3 | -0.2, -0.2, 0.0, +0.5, **+1.2 %** against a limit of 1 % | **miss at 0.5 rad**, the other four pass |
| W4 | core cut out at 0.2: 0.0873 rad does not settle in 3,000 iterations (moved 1.1), 0.2 rad settles | both suspects have a share, see below |
| W5 | turned wedge 2.1 against 5.0 | the turned one does not grow faster: S3 refuted |
| W6 | periodic pair: 0.35 rad settled (moved 5e-11), friction 0.02149 as in W2; **0.0873 rad moved 8.0e-4** against a limit of 1e-4, friction 0.02139, 0.2 % above W2 | **miss at 0.0873 rad** |
| W7 | 0.12906 over 0.128: +0.8 % | pass |

* **S1, the mean diagonal, is the cause by its own test:** with each component's own diagonal, and nothing else changed, all four angles settle that ran away. In the thinnest wedge with the slanted cells taken out (W4) today's form still does not settle.
* S2 is not excluded as a contribution: taking out the innermost cells makes the wedge of 0.2 rad settle with the mean diagonal. Those cells are both the most slanted and the thinnest, so W4 cannot separate the two there.
* The miss of W3 at 0.5 rad is not one of the key: today's form gives the same 0.02164 there. The difference grows with the angle, as one of the flat outer face would; that was not tested separately.
* The expectation for the periodic pair was wrong at 0.0873 rad: it does not run away, but it does not come to rest to the limit in 3,000 iterations either (growth 0.984).

**What the rule says.** It asks for W1 to W3, and W3 misses at one angle. So the rule does not open the way to the hint by itself. Nothing is built until the lead has decided.

## Amendment 2, 2027-01-02 01:01 UTC: decision of the lead on the hint, and one more run

Decision (lead): the hint and the passage in the docs are built although W3 missed. Reason: W3 asked whether the key harms the friction, and today's form gives the same 0.02164 at 0.5 rad, so the miss belongs to the wedge and not to the key. The limits stay, W3 and W6 stay misses, and the item ends partial.

**The friction that rises with the angle.** With one cell across, every face and volume of the wedge with a flat outer face equals that of a round pipe of radius `R cos(angle/2)`, times one common factor. Table W3 already divides by the hydraulic diameter of the flat face, so what is left should be the lower Reynolds number alone: by the formula of the smooth pipe +0.72 % from 0.05 to 0.5 rad. Measured: +1.36 %. By that estimate about half stays open.

Run `0.0873+pc+eq`: the wedge of 0.0873 rad with all radii times `cos(0.25)/cos(0.04365)`, the same inner radius to the flat face as at 0.5 rad. Limit: 0.02164 within 0.1 %. If met, the rise is explained by the flat face; if not, the docs give the numbers and no cause.

## Amendment 3, 2027-01-02 01:04 UTC: the flat face, the periodic pair with the key, and SV335, registered before its code

**The flat face explains the rise of the friction.** `0.0873+pc+eq` gives 0.02164 (five digits), against a limit of 0.02164 within 0.1 %: met. A wedge of 0.5 rad has the friction of a round pipe whose radius is the distance from the axis to the flat face, 3.1 % smaller. The estimate from the formula of the smooth pipe alone, +0.72 % for the lower Reynolds number, was only half of it; the run replaces it. The other part, such as the fewer diameters at the same length, was not separated.

**The periodic pair does not need the key.** One run more than registered, `0.0873+per` with `per_component`: the same as without it (growth 0.984, moved 8.0e-4, friction 0.02139). So nothing here speaks for naming the key at periodic sides, and today's form does not run away there.

**SV335**, a warning before the run, `solver`, path `solver.component_diagonal`, fix `per_component`. It speaks if all of these hold:

* `solver.algorithm` is `simple` or `simplec`, and the flow is solved (`solver.frozen_flow` off);
* `solver.component_diagonal` is not `per_component`, and nothing in the case refuses that value (the list of ADR 1506);
* some cell lies between two faces with `velocity = "symmetry"` whose planes meet at 0.01 to 0.35 rad. 0.35 rad is the largest angle that ran away (W1); 0.5 settled, and nothing between was run. Below 0.01 rad the two count as parallel: a slab settled in F-1796. Between 0.01 and 0.05 rad nothing was run, but the growth does not fall towards small angles.

It is silent for periodic sides, for `piso` and `pimple`, for `coupled` (which refuses such planes by default), and for a wedge with more than one cell across, of which nothing was measured. A wedge that starts away from the axis can settle without the key (W4, 0.2 rad); the text says "can".

Search before the code, over all cases, examples and tests on main with `velocity = "symmetry"` and `simple` or `simplec`: the sectors there have 30 degrees or more, the ramps under a symmetry plane have a wall on the other side, and the rest are parallel or at right angles. No case was found that the warning would reach.

| Id | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| H1 | SV335 at 0.05, 0.0873, 0.2, 0.35 rad, `simplec`, and at 0.0873 `simple` | given, with path and fix, the same from `validate_case` and from the start of a run | this amendment | given | none | code verification |
| H2 | 0.5 rad; 0.0873 with the key, with periodic sides, with `piso`, with `solver.frozen_flow`, as a gas of variable density with gravity (which refuses the key), or with two cells across; parallel planes | silent, each | this amendment | silent | none | code verification |
| H3 | the wedge of 0.0873 rad from the table, 20 cells across and 100 along: as it is, and with the fix of the warning applied | the first stops as diverged within 100 iterations; the second runs 300 with the axial velocity below 2 | 17 iterations; 1.00 mean speed | 17; 1.2 | 5 | code verification |
| H4 | existing tests of `rcfd-api`, `rcfd-cli`, `rcfd-mcp` that build a case with `velocity = "symmetry"` | none turns red | no default changes | none | none | code verification |

Planted fault: the upper angle set to 0.3 rad; H1 must fail.

## Addendum 2, 2027-01-02 06:35 UTC: hosted rows of SV335 and the older tests

On 82a710804, run 53227539641, Linux. Since then `main` was merged in; the checks of the request judge that state.

| Id | Result | |
|---|---|---|
| H1 | given at 0.05, 0.0873, 0.2 and 0.35 rad with `simplec` and at 0.0873 with `simple`, the same from `validate_case` and at the start of a run | pass |
| H2 | silent in every listed case | pass |
| H3 | diverged at iteration 17; with the fix applied 300 iterations, largest axial velocity 1.225 | pass |
| H4 | no test changed by the warning, as far as the run reached; see below | open for `rcfd-mcp` |
| planted fault | the upper angle 0.3 rad: H1 silent at 0.35 rad, caught | pass |

**H4.** `rcfd-cli`: green. `rcfd-api`: 241 files green, 13 red on Linux. Twelve of them are on the list of tests that are red on Linux. Run 53243826035 ran all 32 files of that list on one system, base 04f537b22 against 82a710804: the same output for every file. Its stored outputs were lost, because the upload refused its path; the log holds the verdicts alone. The thirteenth, `consistent_corrector_keys_f366` (row b0), is not on that list and was not in that run. Its three values equal those of a Linux run of 26 December 2026 without this change, and the roadmap records it as red on Linux.

`rcfd-mcp`: 62 files green and many red, because the workflow did not build the two programs that those tests start. That says nothing for or against the warning. The checks of the request build them.

**The item ends partial.** W3 missed at 0.5 rad and W6 at 0.0873 rad; the limits stay.

For the lead: roadmap entries

Status: partial.

> ADR 1860, 2027-01-02, partial: a pipe as a wedge of one cell between symmetry planes ran away in simple and simplec at 0.05 to 0.35 rad because the pressure acts through the mean of the three diagonals; solver.component_diagonal = per_component cures all four. In: the docs and the warning SV335, which names the key.

Gap:

> W3: at 0.5 rad the friction is 1.2 percent above the quarter pipe (limit 1); the flat outer face explains it, with and without the key. W6: the rotational periodic pair at 0.0873 rad still moved by 8e-4 over the last 500 of 3,000 iterations (limit 1e-4). Not measured: piso, pimple, variable density, more than one cell across.
