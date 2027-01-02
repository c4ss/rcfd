# ADR 1878: F-1822 registration: the height of the first cell and the friction of k_omega_sst

Status: **REGISTERED 2027-01-01 22:51 UTC, before any code of this item.** What had been seen is under "Seen before".

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): open; 0; 0; 0; 0

## Seen before

Measured under F-1808 (ADR 1864, addenda 16 to 22, not on main when this was written). y+ is that of the **centre** of the first cell throughout, half of its height.

* Developed round pipe at Re about 50,000, bricks. Friction over the formula: first centre at y+ 0.97, 0.933; at 0.30, 0.970 (the same growth of 1.35) and 0.988 (growth 1.15).
* A script that solves the published SST equations along the radius alone gives the last two within 0.6 percent, predicted before the runs. It agrees with a public OpenFOAM pipe (friction 0.995 of the formula in both, with that case's first cell) and with U+ of the CFL3D flat plate of the NASA Turbulence Modeling Resource.
* On a fine grid the equations end at 1.031 of the formula at Re 46,500, 1.023 at 190,000 and 1.017 at about 940,000. The formula agrees with measurements within 0.3 percent up to Re 1e5. So **refining the wall cell takes SST from 7 percent below the measured friction through the right value near y+ 0.3 to 2 to 3 percent above it.** Agreement at y+ 0.3 is partly chance. "Finer is better" holds for the equations, not for the distance to the measurement.
* Cause: omega falls as 1/y^2 at the wall. Lloyd, Peakall, Burns, Keevil and Dorrell ("Numerical errors at the wall", White Rose Research Online 229033) find the same in a channel: 9.7 percent too little friction at y+ 1.14, and omega more than 50 percent too high in the second cell.
* No key does anything about it: `wall_omega_production` changed nothing, `wall_omega_rows` (F-1794, not on main) concerns the solve at wall functions.

## Two candidates, compared in the script

Error against the converged equations, lowest to highest over three Reynolds numbers (46,500, 190,000, about 940,000) and growth 1.2 and 1.35:

| first centre | today | omega set below y+ 2.5 | below 3.5 | power law in flux and destruction |
|---|---|---|---|---|
| 0.3 | -6.4 to -4.2 % | -2.5 to -1.5 % | -0.8 to -0.7 % | +1.4 to +3.5 % |
| 0.5 | -8.4 to -5.7 % | -4.3 to -2.8 % | -1.3 to -1.1 % | +1.6 to +3.8 % |
| 0.75 | -10.1 to -7.1 % | -10.1 to -2.7 % | -3.9 to -2.7 % | +1.8 to +4.2 % |
| 1.0 | -10.8 to -8.2 % | as today | -2.6 to -2.0 % | +2.3 to +4.4 % |
| 1.5 | -12.3 to -9.6 % | as today | as today | +3.4 to +6.3 % |

* 2.5 is Wilcox's limit and published. It does nothing at a centre of y+ 1, since the second centre lies above 3.
* **3.5 is ours.** It was found on stacks of one pipe. What speaks for it beside the fit: in the converged solution omega lies 3 percent above 6 nu / (beta y^2) at y+ 2.5, 5 at 3.0, 7.5 at 3.5, 11 at 4.0 and 16 at 4.5. So up to 3.5 the formula is wrong by less than 8 percent, where the second cell is wrong by more than 50 without it.
* The power law (omega between two neighbours follows the power of y that their values give) has no number to tune and works above y+ 1 too. It ends above the converged value, more so with a larger growth, and farther from the measured friction.

**Choice: the limit of 3.5**, since it is nearer to the converged equations up to y+ 1, and simpler. The power law is the fallback if the limit fails below.

## What is to be built

**D1, the docs.** In `docs/case-schema.md` at `k_omega_sst` and in the mesh advice: the sentence on the height of the first cell, with "centre", with the numbers above, and with the plain statement that y+ 0.3 is right partly by chance.

**D2, a hint at the end of a run**, rule SV333, `k_omega_sst` with the first cells in the viscous layer: when the area mean of y+ on a wall lies between 0.5 and 5, one line names the wall, its y+ of the centre, and that friction and heat are likely low: in the script 4 percent of friction at 0.5 and 7 at 1 against the smooth-pipe formula. Nothing changes in the results. Silent where D3 acts on that wall.

**D3, a key, off by default.** `turbulence.wall_omega_near = "first_cell"` (default, today's form) or `"viscous"`: in every cell **beyond** the wall cell whose centre lies below y+ 3.5 of its nearest wall face, omega is set to 6 nu / (beta_1 d^2). The wall cell keeps today's form. Above the limit nothing is set. Smooth walls and `k_omega_sst`, steady, constant density; a located error elsewhere. Left out of the hash and of the written case at its default.

Danger named now: the limit depends on the friction, so a cell near it may switch to and fro and keep the run from settling. Then a cell that has been set stays set until y+ passes 4.

## Limits, before the code

The judge is the same program on a fine mesh (first centre at or below y+ 0.05, today's form), **not** the formula and not a measurement. "Error" is the friction coefficient over that, less one.

| Id | Case | Limit for the key |
|---|---|---|
| A1 | key at its default: every stored hash and baseline | unchanged, bit for bit |
| A2 | developed pipe, bricks, first centre 0.3, 0.5 and 1.0, growth 1.2 and 1.35, Re 50,000 (the case it was found on, so a check of the code and no proof) | error within -4 to +1 percent, and within 1 percent of the script |
| **B1** | flat plate of the Turbulence Modeling Resource, Re 5 million per length, first centre 0.5 and 1.0, growth 1.2; at x = 0.97 and three more stations | error within 3 percent at each, and at most half of today's |
| **B2** | a plane channel that narrows and widens smoothly, so that friction rises and falls, attached; first centre 0.5 and 1.0 | along both walls, where the friction is more than a fifth of its largest: error within 4 percent in the mean and 8 at the worst, and the mean at most half of today's |
| B3 | B2 made steep enough to separate | the place of separation no farther from the fine mesh than today's, plus one cell |
| A3 | A2's pipe with first centre at 1.5 and at y+ 30 | 1.5: changed by less than 0.1 percent, since no second cell lies below the limit; 30: bit for bit |
| A4 | all of A2, B1 and B2 | settle to the same tolerance as today's form, in at most 1.5 times its iterations |

**Rule.** The key is offered when A1 to A4, B1 and B2 pass. If B1 or B2 fails, the limit was fitted to the pipe: the key is not written into main, the power law is registered as the next candidate with the same B1 and B2, and D1 and D2 go in alone. B3 is reported and does not decide. No default changes in this item.

**Expectation.** B1: -2 percent with the key against -7 to -9 today at a centre of 1. B2: passes in the accelerated part, close to the limit where the flow slows down, because there the viscous law ends at a lower y+.

## Amendment 1, 2027-01-02 00:02 UTC, before the first build

Written without a build, since none was to be had on the machine. Details the registration left open:

* The cells beyond the wall cell take the friction velocity of their nearest wall face, handed on from cell to cell with growing wall distance, and the law of the wall gives it from the present velocity. The state file therefore holds nothing new, and a continued run must give the bits of the uninterrupted one (A6).
* The cells are set in the same way as the wall cells above y+ 5, by a diagonal 1e8 times larger.
* With the key the hint SV333 is silent up to a mean y+ of 1.1, where the second centre of a stack with growth 1.2 reaches the limit.
* The key is refused for models other than `k_omega_sst`, for `piso` and `pimple`, and with wall roughness.

Rows added, code checks only: T1, the cells below the limit hold the viscous value within 1e-5 and those above do not; T2, off or without such cells not a bit changes; A5, refusals by name; A6, continued runs; A7, where the hint speaks. Planted faults: the limit at 2.0 in place of 3.5, T1 must fail; the hint without regard to the key, A7 must fail. A2, B1 and B2 follow with the built program.

## Amendment 2, 2027-01-02 00:07 UTC, before the first build: the table of checks in full

Brief: `docs/adr/briefs/f1822-height-of-the-first-cell.md`. The limits are those of the registration, unchanged; source, margin and kind are added. Margin: limit over expected value.

| Id | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | key at its default: stored hashes and baselines | no bit changes | opt-in rule of the project | no bit changes | none | unchanged default output |
| A2 | pipe, error against the fine mesh, centre 0.3 to 1.0 | -4 to +1 percent; 1 percent from the script | the script's table above | -2.6 percent at worst | 1.5 | solution verification |
| B1 | flat plate, error at four stations | 3 percent, and half of today's | the script's table above | 2 percent | 1.5 | solution verification |
| B2 | channel that narrows and widens, error along both walls | 4 percent mean, 8 worst, mean half of today's | the script's table above, doubled for the worst place | 3 percent mean | 1.3 | solution verification |
| B3 | the same, separated: place of separation | no farther from the fine mesh than today's, plus one cell | today's form on the same mesh; does not decide | no farther | none | solution verification |
| A3 | pipe, first centre at 1.5 and at y+ 30 | 0.1 percent; no bit changes | no second cell below the limit | no bit changes in both | none | unchanged default output |
| A4 | iterations to the same tolerance | 1.5 times those of today's form | today's form on the same mesh | 1.0 | 1.5 | solution verification |
| T1 | omega of the cells below the limit over the viscous value, less one | 1e-5 | weight 1e8 of the diagonal, and the tolerance 1e-6 of the linear solve | 4e-6 | 2.5 | code verification |
| T2 | option off, or no cell below the limit | no bit changes | opt-in rule of the project | no bit changes | none | unchanged default output |
| A5 | refusals at the key, by name | one error each | schema rule of the project | one error each | none | code verification |
| A6 | continued against uninterrupted run | no bit changes | restart rule of the project | no bit changes | none | code verification |
| A7 | hint SV333 for first centres from y+ 0.25 to 25 | speaks from 0.5 to 5 only | D2 above | as the limit | none | code verification |

## Amendment 3, 2027-01-02 01:52 UTC: the hint is SV336

SV333 belongs to the hint of F-1815. The hint of D2, which the text above calls SV333, is **SV336** from here on: in the code, in row A7 and in the docs. Nothing but the name changes, neither where it speaks nor what it says. Hosted run 53221469228, made before this amendment, prints and tests it as SV333. In that run T1, T2, A5, A6, A7 and the check of the key at its default passed, and both planted faults were caught; A1 on the stored hashes, A2 to A4 and B1 to B3 are open.

## Amendment 4, 2027-01-02 02:48 UTC, before the runs of A2 and A3: their meshes and what the script says

Periodic quarter pipe of ADR 1864, its bricks (12 around, 24 over the core, the stack of layers 0.08 to 0.09 diameters), fixed body force, the program built by run 53221469228. All runs with `convection = "upwind"` for k and omega. Number of layers: growth 1.2 has 23, 20, 17 and 15 for a centre at 0.3, 0.5, 1.0 and 1.5; growth 1.35 has 16, 14 and 12. The judge is a mesh with the first centre at y+ 0.05 and growth 1.1 (56 layers), today's form.

Friction is taken over the smooth-pipe formula at the run's own Reynolds number, since the force is fixed and the speed is not; error is that over the same of the judge, less one. By the script (judge 1.020):

| first centre, growth | today | with the key |
|---|---|---|
| 0.3, 1.2 | -4.0 % | +0.3 % |
| 0.5, 1.2 | -6.0 % | -0.1 % |
| 1.0, 1.2 | -9.1 % | -1.2 % |
| 0.3, 1.35 | -5.4 % | +0.4 % |
| 0.5, 1.35 | -7.4 % | -0.1 % |
| 1.0, 1.35 | -9.8 % | -1.5 % |
| 1.5, 1.2 (A3) | -10.7 % | the same |

A2 passes when each error of the program with the key lies within -4 to +1 percent and within 1 percentage point of the right column. The judge has an error of its own: the script ends at about 1.031 on a grid without end, so the judge is about 1 percent low, and that falls on the key's side. It stays the judge, as registered.

A4 for these runs: the iteration at which friction and heat, as means of two neighbouring iterations, have moved by less than 1e-4 over the last 1,500, read from the stored curve without the floor of 6,000 iterations.

## Amendment 5, 2027-01-02 02:50 UTC, before the first run of A2: friction only

This branch stands on a main that refuses heat together with `k_omega_sst` (the heat is in F-1796, not merged). So A2 and A3 run without the energy equation, and the stop rule and A4 look at the friction alone. No limit concerns the heat, none changes. What the key does to the heat stays unmeasured in this item. The first start, with the heat in the case, ended at the check of the case and gave no number.

## Addendum 1, 2027-01-02 03:05 UTC: A2 and A3 pass, and A4 on the pipe

Judge (first centre y+ 0.05, growth 1.1, today's form): friction 1.0211 of the formula; the script said 1.0201.

| first centre, growth | today | with the key | script, with the key | iterations to settle, today / key |
|---|---|---|---|---|
| 0.3, 1.2 | -3.7 % | **+0.2 %** | +0.3 % | 7,674 / 7,581 |
| 0.5, 1.2 | -5.4 % | **-0.2 %** | -0.1 % | 7,474 / 7,405 |
| 1.0, 1.2 | -8.0 % | **-1.3 %** | -1.2 % | 7,038 / 7,144 |
| 0.3, 1.35 | -4.9 % | **+0.5 %** | +0.4 % | 7,056 / 6,971 |
| 0.5, 1.35 | -6.7 % | **-0.1 %** | -0.1 % | 6,831 / 6,843 |
| 1.0, 1.35 | -8.7 % | **-1.5 %** | -1.5 % | 6,443 / 6,788 |
| 1.5, 1.2 (A3) | -9.3 % | the same | the same | 6,557 in both |
| 30, 1.2 (A3) | +3.0 % | the same | | 6,752 in both |

* **A2 passed**: every error within -4 to +1 percent and within 0.1 of a point of the script.
* **A3 passed**: at 1.5 and at 30 the written fields and the curves are the same byte for byte.
* **A4 passed on the pipe**: 1.05 times the iterations at most. No cell switched to and fro.

As registered, this is a check of the code and no proof: the limit of 3.5 was found on this pipe. B1 and B2 decide.

## Amendment 6, 2027-01-02 03:05 UTC, before any run of B1 or B2 with the key: their set-ups

Both are one cell thick between two symmetry planes, structured, with the same cells along the flow in every run.

* **B1**: plate from x = 0 to 2, run-up of 0.333 in front, height 1, `nu` 2e-7, speed 1, k 2.25e-7 and omega 125 at the inlet (the values of the Resource for Mach 0.2), constant density. 130 cells along x. Growth 1.2 from the wall until 3e-4, then even to y = 0.03, then 1.2. First centre for a friction velocity of 0.038: 0.5 and 1.0. Judge: 0.05 with growth 1.1, the rest the same. Stations: x = 0.4, **0.97**, 1.4, 1.8. Speed by `linear_upwind`.
* **B2**: channel of height 1, periodic over a length of 5; the lower wall rises as a cosine to 0.15 and falls again, the upper one is flat. Mean speed 1 at the seam, `nu` 2e-5. 100 cells along x, 24 over the core between two stacks of growth 1.2 up to 0.02. First centre 0.5 and 1.0 for a friction velocity of 0.05; judge 0.05 with growth 1.1.
* **B2 takes `upwind` for the speed.** A first try with today's form showed that `linear_upwind`, with and without limiter, at less relaxation and with a fixed force in place of the mean speed, and `tvd_van_leer` do not settle on it (changes of 0.2 to 0.8 after 2,000 iterations); `upwind` does. The scheme is the same in the judge, so the height of the first cell stays what is compared. Why the others do not settle there is not looked into here.
* With today's form at 1.0 the friction on the lower wall varies by a factor of 2.5 and nowhere changes sign, so the flow is attached and every place counts.
* Friction at a place: `nu` times the speed along the wall of the wall cell over its wall distance. Its sum agrees with the force the program reports within 0.02 percent.
* Each run ends by the stop rule, on the friction force of each wall, not before 6,000 iterations.

## Amendment 7, 2027-01-02 03:08 UTC, before the result of B1 and B2: one row with heat later

If B1 and B2 pass, one row with heat follows once F-1796 is in main: the pipe of A2 with the first centre at 1.0 and growth 1.2, today and with the key, heated evenly, against the judge mesh. It is reported and does not decide, since no limit of this item concerns the heat.

That B2 settles neither with `linear_upwind` nor with `tvd_van_leer` in today's form is followed in F-1840, ADR 1896.

## Addendum 2, 2027-01-02 04:19 UTC: B1 and B2 pass, A4 fails; the key is not offered

**B1, flat plate.** Error of the friction against the judge (0.002705 at x = 0.97; its first centre lies at y+ 0.046 to 0.052):

| first centre | form | x = 0.4 | **0.97** | 1.4 | 1.8 | iterations to settle |
|---|---|---|---|---|---|---|
| 1.0 | today | -5.7 % | -5.5 % | -5.3 % | -5.3 % | 2,129 |
| 1.0 | key | -0.3 % | **-1.0 %** | -1.2 % | -1.3 % | **not within 24,000** |
| 0.5 | today | -3.8 % | -3.6 % | -3.5 % | -3.4 % | 2,169 |
| 0.5 | key | +0.1 % | **-0.2 %** | -0.3 % | -0.4 % | 2,212 |

**B2, channel that narrows and widens.** All 100 places of each wall count; the judge took 8,566 iterations:

| first centre | form | lower wall, mean / worst | upper wall, mean / worst | iterations to settle |
|---|---|---|---|---|
| 1.0 | today | 8.3 / -10.7 % | 7.9 / -9.2 % | 5,620 |
| 1.0 | key | **3.3 / -7.3 %** | **2.0 / -2.9 %** | **not within 24,000** |
| 0.5 | today | 5.6 / -7.2 % | 5.3 / -6.2 % | 5,684 |
| 0.5 | key | **0.5 / -1.2 %** | **0.3 / -0.7 %** | 5,597 |

* **B1 passed**: within 3 percent everywhere and below half of today's.
* **B2 passed**: mean within 4, worst within 8, mean below half of today's. The worst place on the lower wall is close to the limit (7.3 of 8).
* **A4 failed.** With the first centre at 1.0 neither flow settles by the stop rule within 24,000 iterations, where 1.5 times today's would be 3,194 and 8,430. The friction force goes on wandering within 2.8e-4 (plate) and 1.9e-4 (channel) of its mean, without growing. At 0.5 both settle as today.
* So by the rule **the key is not offered**: it needs A1 to A4, B1 and B2. A1 on the stored hashes is still open and does not change that.

**Why it does not settle, and a part of the registration that was not built.** The place where the second centre crosses y+ 3.5 lies inside these flows: on the plate at x = 0.14, in the channel on both sides of the crest. There the setting ends from one cell to the next, and with it the cure. In the channel the error goes from -0.9 to -5 percent over six cells, and the omega of the second cell from 1.0 to 1.5 times the viscous value. A cell that is switched off lowers the friction and with it its own y+, which switches it on again. The pipe could not show this, since y+ is the same everywhere there.

The registration named this danger and its remedy: a cell that has been set stays set until y+ passes 4. **The program of these runs does not have that hold.** Amendment 1 said that the state file holds nothing new and did not say that the hold was left out with it; that was an omission of the agent, found only now while looking for the cause. So A4 failed for the key as built. Whether it fails with the hold is not known. The hold would not take away the step in the friction along the wall, and a run would then depend on its history.

**What it says about the limit of 3.5.** That it was fitted to the pipe is not borne out: B1 and B2 pass on two other flows. What fails is the sharp end. Away from the crossing (the 28 places between x = 1.3 and 2.7 left out) the lower wall has -0.9 to -3.5 percent at a centre of 1.0.

**Today's form on new flows.** With a first centre near 1 the friction is 5.5 percent low on the plate and 8 percent in the channel; near 0.5 it is 3.6 and 5.4 percent. These numbers go into D1 and D2.

B3 was not run: it does not decide, and the key it would describe is not offered.

## Addendum 3, 2027-01-02 04:21 UTC: F-1822 closes as a diagnosis with its advice

The lead's decision on addendum 2. What goes into main: **D1**, the section "Height of the first cell" in `docs/case-schema.md` with the losses measured on three flows, and **D2**, the hint SV336, which warns and changes no result.

**D3, the key `turbulence.wall_omega_near`, does not go in.** A2, A3, B1 and B2 passed, A4 was missed, and the hold of the registration was not built, so its effect is unknown. Code, schema entry and tests T1, T2, A1 in part, A5 and A6 are taken out of the branch and kept on a local branch of their own. Form D3 that fades out between two values of y+ in place of ending is F-1844, ADR 1900.

With the key gone, row A7 is checked without it, in `crates/rcfd-api/tests/first_cell_hint_f1822.rs`: silent at y+ 0.25 and 25, speaking at 0.62 and 2.2, silent with `k_epsilon`. New planted fault: the band begins at 0.7 in place of 0.5, and A7 must fail. The fault of amendment 1, the hint without regard to the key, has lost its object.

Two rows of the table in the docs are calculated and not run: 0.2 (-2.8 percent) and 0.1 (-1.5 percent, growth 1.2), by the script. On the seven rows of today's form that were run, the script is 0.5 to 1.5 points lower than the program.

## Addendum 4, 2027-01-02 06:24 UTC: hosted rows of what goes into main, and the older tests

* **Hint and docs alone** (11706dc55, run 53247828805): format and clippy clean for `rcfd-api` and `rcfd-cli`; A7 holds: silent at y+ 0.25 and 25, speaking at 0.62 and 2.20, naming both walls, silent with `k_epsilon`; the page of the case keys agrees with the schema; the planted fault is caught.
* **Older tests that name k-omega SST, the page or the inventory** (23750b8ba, with the key still in; run 53221469228): `rcfd-turb` and `rcfd-cli` green; of `rcfd-api` five files red on Linux: `f286_default_bits`, `f294_default_bits`, `f295_seam_diffusivity`, `f885_kept_gradient_lag`, `sliding_named_interface_f1031`. All five are on the list of tests that are red on Linux.
* **The same five and the rest of that list, base c2652723b against 23750b8ba on one system** (run 53243826035): the same output on both sides, except that the sliding file prints 1,173 rows of the inventory in place of 1,172. That was the row of the key, which is out again. The stored outputs were lost, because the upload refused its path; the log holds the verdicts alone.

So D1 and D2 go into main and change no result.

For the lead: roadmap entries

Status: done, as a diagnosis.

> ADR 1878, 2027-01-02, done: a diagnosis. With the centre of the first cell at y+ 1 the friction of k_omega_sst is 5.5 (plate), 8 (channel) and 8 to 9 percent (pipe) below that at y+ 0.05, at 0.5 still 3.5 to 7. In: the table in the docs and the hint SV336. A key that sets omega there passed its rows for friction, but two runs did not settle (A4), so it is not in; F-1844 tries one that fades out.
