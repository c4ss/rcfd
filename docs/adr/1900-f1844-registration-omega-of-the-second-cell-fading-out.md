# ADR 1900: F-1844 registration: omega of the second cell at a wall, set in the viscous layer and fading out

Status: **REGISTERED 2027-01-02 04:27 UTC, before any code and any run of this form.**

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Rules: `docs/process/agent-rules.md`, version 10. Brief: `docs/adr/briefs/f1844-second-cell-fading-out.md`.

Size (agent): open; 0; 0; 0; 0

## Seen before

F-1822 (ADR 1878, not on main when this was written) set omega to its viscous law, `6 nu / (beta_1 d^2)` with `beta_1` = 0.075, in every cell beyond the wall cell whose centre lies below y+ 3.5. y+ is that of a centre throughout. Friction against a fine mesh, first centre at 1.0: pipe from -8.0 to -1.3 percent, flat plate at x = 0.97 from -5.5 to -1.0, channel that narrows and widens from -8.3 to -3.3 in the mean of the lower wall. But with the first centre at 1.0 the plate and the channel did not settle, and the error jumped from -0.9 to -5 percent within six cells where the second centre crosses 3.5. **B1 and B2 below are therefore not blind for this item**; their results with the earlier form are known. The bend (B4) is.

## The form, and why

For a cell that shares a face with a wall cell and is none itself, the balance of omega is replaced by

`(1 - w) (balance of omega) + w D (omega - 6 nu / (beta_1 d^2)) = 0`,

`D` being the diagonal of the balance. The weight `w` is 1 up to y+ 3.5 of that cell's centre, falls in a straight line and is 0 from y+ 6 on. y+ comes from the present velocity at the nearest wall face, as in F-1822. Nothing is remembered.

Everything in this section comes from the script of ADR 1878, which solves the published equations along the radius of a pipe, and from the law itself. No number of B1 or B2 was used.

* **Why the second cell only.** What is wrong there is the flux between two centres whose distances from the wall differ by a factor of about 3.2. So omega there is 1.5 times too high for every first centre from 0.5 to 1.1, whatever the y+. From the third cell on the factor is 1.7 and less. Setting all cells below the limit does harm on fine meshes: with the same two values the script then ends 3.7 percent above the fine mesh at a first centre of 0.3. With the second cell alone the change goes to zero as the mesh is refined.
* **Why 3.5.** Up to there the converged omega lies within 9 percent of the viscous law (1.05 times at 2.5, 1.07 at 3.0, 1.09 at 3.5), and the equation is 50 percent off.
* **Why 6.** Above it the law would be farther off than the equation: at 6 the converged omega is 1.35 times the law, and the equation gives about 1.37 times the converged value.
* **What was weighed and left.** Full up to 2.5 (Wilcox's limit) and zero at 5 (the end of the viscous layer by convention): the script then has -5.3 percent at a first centre of 1.0, which would miss B1.

What the script says, friction against its fine mesh (first centre 0.05, growth 1.1):

| first centre | growth 1.2, today | growth 1.2, this form | growth 1.35, today | growth 1.35, this form |
|---|---|---|---|---|
| 0.05 | -0.6 % | -0.2 % | -1.8 % | -1.3 % |
| 0.1 | -1.5 % | -0.6 % | -2.7 % | -1.7 % |
| 0.3 | -4.0 % | -1.8 % | -5.4 % | -2.8 % |
| 0.5 | -6.0 % | -2.3 % | -7.4 % | -3.2 % |
| 0.7 | -7.4 % | -2.3 % | -8.7 % | -3.0 % |
| 1.0 | -9.1 % | -1.2 % | -9.8 % | -1.5 % |
| 1.1 | -9.4 % | -0.7 % | -10.4 % | -2.7 % |
| 1.2 | -9.6 % | -3.0 % | -11.0 % | -4.7 % |
| 1.5 | -10.7 % | -7.0 % | -11.3 % | -8.2 % |
| 1.75 | -10.7 % | -9.4 % | -10.9 % | -10.5 % |
| 2.0 and 3.0 | | as today | | as today |

So the gain is worth having up to a first centre of about 1.2 and gone at 2. From 1.1 to 1.5 the loss comes back fast, by about 2 points for each 0.1 of y+. There a run gets smooth but large differences along a wall.

## The key

`turbulence.second_cell_omega = "equation"` (default, every earlier result) or `"viscous"`. Off by default, left out of the hash and of the written case at its default. Only `k_omega_sst`, `simple` and `simplec`, smooth walls; refused by name elsewhere.

## Checks

Judge in every row: the same program in today's form with the first centre at y+ 0.05 and growth 1.1. Meshes, cases and the stop rule of B1 and B2 are those of ADR 1878, amendments 4 to 6, unchanged, with `upwind` for the speed in B2 and B4. "Today" and "this form" run with one and the same program.

| Id | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | key at its default: stored hashes and baselines, written case | no bit changes | opt-in rule of the project | no bit changes | none | unchanged default output |
| A2 | pipe, first centre 0.3, 0.5, 1.0, growth 1.2 and 1.35: error against the judge | -4 to +1 percent, and within 1.5 points of the script | ADR 1878 A2; the script was up to 1.5 points off for today's form | the table above | 1.2 | solution verification |
| A3 | pipe, growth 1.2, first centre 1.25, 1.5, 1.75, 2 and 3: size of the error | not larger than today's | the lead's order | smaller up to 1.75, no bit changes at 2 and 3 | none | solution verification |
| A4 | every run of A2, A3, B1, B2 and B4: iterations to settle by the stop rule | 1.5 times those of today's form on the same mesh | ADR 1878 A4 | 1.1 | 1.4 | solution verification |
| B1 | flat plate, first centre 1.0 and 0.5: error at x = 0.4, 0.97, 1.4, 1.8 | 3 percent, and half of today's | ADR 1878 B1 | -1 percent at 1.0, -1.5 at 0.5 | 1.3 (half of today's at 0.5) | solution verification |
| B2 | channel that narrows and widens, first centre 1.0 and 0.5: error along both walls | 4 percent mean, 8 worst, mean half of today's | ADR 1878 B2 | 2 percent mean | 1.3 | solution verification |
| B4 | a bend, not seen before by any form: as B2 | as B2 | as B2 | 2 percent mean | 1.3 | solution verification |
| B5 | B1 from x = 0.05 on, B2 and B4: largest change of the error over any six neighbouring cells along a wall | 2.5 points | the script's 2.3 points for 0.1 of y+, and 0.08 of y+ over six cells of B2 | 1.9 points | 1.3 | solution verification |
| T1 | omega of second cells with weight 1 over the viscous value, less one; cells of weight 0 | 1e-5; no bit changes in the first solve | ADR 1878 T1 | 4e-6 | 2.5 | code verification |
| A5 | refusals at the key, by name | one error each | schema rule of the project | one error each | none | code verification |
| A6 | continued against uninterrupted run | no bit changes | restart rule of the project | no bit changes | none | code verification |

**B4**: a channel of height 1 with a straight piece of length 1, a bend of 90 degrees with an inner radius of 1.5, and a straight piece of length 3. Even speed 1 at the inlet, k 0.004, omega 5, `nu` 2e-5; fixed pressure at the outlet. 120 cells along the flow, 24 over the core, stacks as in B2. One cell thick between symmetry planes. Places count from half a height behind the inlet to half a height before the outlet, and only where the friction of the judge is more than a fifth of its largest along that wall.

Planted faults: the weight 1 up to y+ 6 and 0 above, in place of falling, must be caught by T1's row for a cell in between, which is checked against the weighted balance; the key acting on every cell below y+ 6 must be caught by T1 on a third cell.

## What ends it

**One missed row closes the item: the key does not go in and no third form follows.** The losses and the hint of F-1822 stay as they are. If all rows pass, the key goes in, off by default, with the table above and the measured rows in the docs.

What stays open in either case: the heat (one row follows once F-1796 is in main, as for F-1822), rough walls, runs in time, and meshes of tetrahedra at the wall.

## Amendment 1, 2027-01-02 04:30 UTC, before any run: how T1 looks at the fade

The drawn row is checked against the weighted balance in a unit test beside the code (`a_drawn_row_is_the_weighted_balance`), on a row with given numbers, because the coefficients of a solve are not open to a test outside. The solved second cell near y+ 4.8 is only required to lie between the viscous value and today's, by a share from 0.01 to 0.99. The planted fault "weight 1 up to y+ 6" puts that share at zero. Limits unchanged.

`w` is applied after the under-relaxation of the balance, with the diagonal before it. The settled solution is the same as in the form above; the steps to it are not.

## Addendum 1, 2027-01-02 08:04 UTC: every flow row passes

Program of run 53248553013 (Windows, commit 24f21f7e3 with the code of the key and amendment 1), today's form and this form with the same file, two runs side by side. Error of the friction against the first centre at y+ 0.05. Every run settled by the stop rule.

**Pipe** (A2, A3, A4). "Script" is the forecast of the registration.

| first centre, growth | today | this form | script | iterations over today's |
|---|---|---|---|---|
| 0.3, 1.2 | -3.7 % | -1.8 % | -1.8 % | 1.00 |
| 0.3, 1.35 | -4.9 % | -2.7 % | -2.8 % | 1.00 |
| 0.5, 1.2 | -5.4 % | -2.3 % | -2.3 % | 1.00 |
| 0.5, 1.35 | -6.7 % | -3.2 % | -3.2 % | 1.01 |
| 1.0, 1.2 | -8.0 % | -1.3 % | -1.2 % | 1.01 |
| 1.0, 1.35 | -8.7 % | -1.5 % | -1.5 % | 1.05 |
| 1.25, 1.2 | -8.7 % | -3.0 % | -3.8 % | 1.11 |
| 1.5, 1.2 | -9.3 % | -5.5 % | -7.0 % | 1.12 |
| 1.75, 1.2 | -9.3 % | -7.8 % | -9.4 % | 1.10 |
| 2.0 and 3.0, 1.2 | -9.3 and -8.7 % | the same bytes of the result file | | 1.00 |

**Flat plate** (B1, B5), at x = 0.4, 0.97, 1.4, 1.8:

| first centre | today | this form | share of today's | largest change over six cells | iterations |
|---|---|---|---|---|---|
| 1.0 | -5.7, -5.5, -5.3, -5.3 % | -0.6, -1.1, -1.3, -1.4 % | 0.10 to 0.26 | 0.56 | 2,186 against 2,129 |
| 0.5 | -3.8, -3.6, -3.5, -3.4 % | -1.5, -1.6, -1.6, -1.6 % | 0.41 to 0.47 | 0.12 | 2,194 against 2,169 |

**Channel that narrows and widens** (B2, B5), lower and upper wall:

| first centre | today, mean | this form, mean | worst | share of today's mean | largest change over six cells | iterations |
|---|---|---|---|---|---|---|
| 1.0 | 8.3, 7.9 % | 2.1, 1.5 % | -3.5, -2.2 % | 0.25, 0.19 | 0.74, 0.38 | 5,493 against 5,620 |
| 0.5 | 5.6, 5.3 % | 2.6, 2.4 % | -3.4, -2.8 % | 0.47, 0.45 | 0.37, 0.16 | 5,575 against 5,684 |

**Bend** (B4, B5), not seen before. The rule "more than a fifth of its largest along that wall" was not clear: the largest lies at the inlet, outside the counted stretch, and then only 12 of 120 places count on the outer wall and 53 on the inner one. So both readings were formed, the second with the largest of the counted stretch (102 and 93 places). Both pass.

| first centre, reading | today, mean: outer, inner | this form, mean | worst | share of today's mean | largest change over six cells |
|---|---|---|---|---|---|
| 1.0, as written | 6.3, 7.8 % | 1.9, 3.6 % | -5.3, -5.6 % | 0.30, 0.46 | 0.56, 2.29 |
| 1.0, largest of the counted stretch | 7.3, 7.0 % | 1.8, 2.3 % | -5.3, -5.6 % | 0.25, 0.33 | 2.06, 2.29 |
| 0.5, as written | 4.3, 5.4 % | 1.9, 2.1 % | -3.8, -3.4 % | 0.44, 0.39 | 0.71, 1.81 |
| 0.5, largest of the counted stretch | 4.9, 4.6 % | 2.2, 1.7 % | -4.1, -3.4 % | 0.45, 0.38 | 1.63, 1.81 |

Iterations: 1,663 against 1,660, 1,687 against 1,683.

* A2, A3, A4, B1, B2, B4 and B5 **pass**. T1, A5 and A6 and both planted faults: run 53248553013, pass. A1 holds in its own test; the stored baselines are still to be run.
* The narrowest margins: "half of today's" at a first centre of 0.5 (0.47 on the plate and in the channel), and the jump in the bend (2.29 of 2.5). In the bend today's form jumps more at the same place (3.8 and 4.1): the large changes sit near the inlet and at the end of the bend, not where the fade begins.
* At 0.5 the gain is smaller than at 1.0, as forecast: only the second cell is mended, and the third to fifth cell lose their part as today.

## Amendment 2, before its code: what the key still needs to go in

* The gas solver with `k_omega_sst` (F-1503) came into `main` after the registration. It has its own omega equation, in which the key does not act. So `fluid.density = "ideal_gas"` refuses it by name. `algorithm = "coupled"` is refused too, as the registration says "only `simple` and `simplec`"; the code so far refused `piso` and `pimple` alone. Both are added to row A5.
* The hint SV336 of F-1822 names the key. With the key set it speaks for mean y+ between 1.1 and 5 only, where the loss comes back. New row A7: with the key on, silent at y+ 0.62 and speaking at 2.2. Planted fault: the key left out of the condition.
* The docs get the measured rows beside today's.
