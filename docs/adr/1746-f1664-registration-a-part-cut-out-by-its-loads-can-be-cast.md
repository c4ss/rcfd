# ADR 1746: F-1664 registration: a part cut out by its loads can be cast, stands heat and keeps its strength

Status: **REGISTERED 2026-12-31 for its first part, the mould, written before any code of F-1664 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under [the rules](../process/agent-rules.md), version 10. The scope is ADR 1738 (branch `scope-solid-gaps`), entry F-1664. Branch `f1664-castable`. Base: 5bac168ae (`solid-trial-8`), which has `[layout]` of [ADR 1745](1745-f1663-registration-a-part-is-cut-out-of-a-block-by-its-loads.md).

Size (agent): partial; 1; 0; 0; 500000

Acceptance of the item: a mould direction, one or two sided, with a smallest draft leaves no undercut in the report of F-1571. Heat stress from a given temperature field enters with a load that falls with the material removed; its gradient equals finite differences within 1e-5. The lightest part under a stress limit is sought on a bracket with a re-entrant corner: the largest stress of a static run on a mesh of the resulting surface is at most 10 percent above the limit, or the study says why the method does not reach it. Each of the three is judged on its own. A planted fault is caught.

## Three parts

They do not hold together, so each is registered and judged by itself, in this order:

1. **The mould.** A step in the way from the numbers of the cells to the densities. Nothing else changes. This registration covers it in full.
2. **Heat.** It changes the load, the aim and the update. Its registration is an amendment here, before its code.
3. **The stress limit**, a study with an open end. It needs a second solve for each case and an update for several limits. Its registration comes after the second part.

The report of F-1571 needs a closed surface, and that is the second part of F-1663. So the acceptance of the mould is checked here on the cells and on the level of the field, and with the report later (S1).

## What was read

- Kim, Kwon, Kang, "CAST: Cast-admissible generative design and shape optimization with paired depth images", arXiv 2610.26309v1: section 3.1, equation 1 (free of undercuts between two halves of a mould: every line along the pull meets the body in nothing or in one piece); supplement S5.3, equation S1 (draft as a bound on the slope of the surface against the pull); section 3.4.2 (holes across the pull are made by side pins or drilled later). Called CAST.
- Oliver, Anwar, Tovar, "Topology optimization of plastic parts for injection molding", IMECE2019-11069, the authors' version at par.nsf.gov: sections 2.3 and 2.4 (an open mould: everything between the material and the open edge is filled; two plates: filled up to a parting plane from both sides). It fills cells after the update and has no gradient for it.
- Langelaar, "Topology optimization for multi-axis machining", CMAME 351 (2019) 226-252: only the abstract and the introduction could be read. They say that a filter in the chain is one of the known ways, beside limits between neighbours and new variables.
- For the second part: the open paper doi 10.1007/s00158-024-03929-1, sections 1, 4.1 and 5: with heat the smallest compliance is a bad aim, the elastic energy a better one; its gradient by a second solve.
- Not read: Gersborg and Andreasen (2011) and Pedersen and Pedersen (2012), of which only the abstracts are open, and a paper at core.ac.uk, whose host refused.

The steps M2 to M4 below are derived here and not taken from a source.

## Design

- **M1, the keys.**

  ```toml
  [layout.mould]
  direction = [0, 0, 1]   # required: the way the mould leaves the part, along an axis of the block
  sides = 2               # default. 2: a half leaves each way. 1: one tool leaves along direction, the back is flat
  draft = 2.0             # degrees, default 2, from 0 to 30
  ```

- **M2, the step.** Between the filter and the projection of ADR 1745 D3. `y` is the filtered field, 1 in full and 0 in empty places. The sweep goes against `direction` from layer to layer, from the side where the tool comes from: `A = y` in the first layer, then `A_i = smax(y_i, D(A_{i+1}))`. So nothing below is thinner than what is above it. For `sides = 1` the field is `A`: solid from its surface down to the far side of the block, as the open mould of Oliver. For `sides = 2` the same is done from the other side, `B`, and the field is `min(A, B)`: full where there is material both above and below. That is one piece on every line (CAST 1), and the parting surface lies where the part wants it.
- **M3, the draft.** `D` widens a layer by `r = d tan(1.1 draft)`, `d` the height of a layer: `D(a) = a + sqrt(g^2 + delta^2) - delta`, `g^2 = sum over the two axes across the pull of (r/h max(a_- - a, a_+ - a, 0))^2`, `delta = 1e-4`. This is the upwind step of a front that moves at the speed `r` along its normal. Since the filtered field falls over some cells, a front can move by a small part of a cell in each layer, where a rule on whole cells cannot.
- **M4, why it stays exact.** `smax(a, b) = (a + b + sqrt((a - b)^2 + e^2)) / 2`, `e = 1e-3`, is never below either of them, and `D(a) >= a`. So `A` never falls on the way down, and `min(A, B)`, taken exactly, has no dip on any line, whatever the numbers are. The projections rise with the field, so both parts, with and without the skin, are free of undercuts at every level. The price is that `A` grows by at most about `e sqrt(N/2)` over `N` layers. Values above 1 count as 1.
- **M5, the gradient.** The transpose goes through the sweeps backwards. All its factors are at least 0, so the sign of the slopes stays and the update of ADR 1745 D7 is right without a change.
- **M6, the factor 1.1.** A trial of the sweep alone, a small program outside the repository, on a filtered disc of 6.3 cells radius over 64 layers: asked 1, 3 and 5 degrees, found 0.91 to 0.94, 2.78 to 2.90 and 4.72 to 4.88, always too low; a rod of 2 cells radius 2.56 to 2.84 for 3. With the factor the draft is one that is reached.
- **M7, places.** Full places count in the sweep, so the mould gets round them. Empty places win over the mould: a hole across the pull stays, and needs a pin or a drill (CAST 3.4.2). The report counts these cells, `layout.mould.undercut_cells`, with a warning.
- **M8, the sides of the block.** Where the part touches a side of the block that is along the pull, it is cut off there and has no draft. The report gives that area, `layout.mould.area_without_draft`, with a warning that names the way out: a larger block, with the space around the part free.
- **M9, too much to fill.** If the full places and what the mould must fill below them already have the volume asked for, the case is refused before the first round.
- **M10, the rest.** The step stands in the state file by its keys, so another mould is refused by `continue_from`. Time and memory told before the start count it. Refused by name: a direction not along an axis, `sides` other than 1 or 2, a draft outside 0 to 30, and one whose layer moves the front by more than half a cell. A layout without `[layout.mould]` keeps every byte.

## Checks

New test files `layout_mould.rs` (library) and `solid_case_layout_mould_f1664.rs` (case file). "Beam" is the case W1 of ADR 1745: 32 x 16 x 16 cells, one end held, a force at the other, 40 rounds.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| G1 compliance, the test of ADR 1745 G1 with a mould of 3 degrees along each axis, one and two sided: largest relative difference to central differences | 1e-5 | acceptance of F-1663 | 1e-7 | 100 | code verification |
| G2 the same for the volume | 1e-5 | the same | 1e-7 | 100 | code verification |
| U1 random numbers and the beam, one and two sided: lines along the pull with a dip above 1e-12 in one of the two parts | 0 | M4, CAST 1 | 0 | exact | exact by construction |
| N1 the beam without a mould: lines through the part that meet it in more than one piece | at least 5 % | the step must be what helps | 30 % | 6 | negative control |
| D1 a disc in the first layer, 1, 3 and 5 degrees, 64 layers, along the axes and between them: angle found over angle asked | 0.95 to 1.25 | M6 | 1.0 to 1.08 | 0.05 | closed form |
| D2 two discs at the two ends, two sided, 3 degrees: the same from an end to the middle | 0.95 to 1.25 | M6 | 1.0 to 1.08 | 0.05 | closed form |
| D3 the beam, one sided, 3 degrees: points of the wall below which, 8 layers on, the part goes on outward by at least 0.9 of the draft; walls cut by a side of the block left out | 99 % | M3 | 100 % | 1 % | behaviour |
| W1 the beam with a mould, one and two sided: share of the part that no ball of the smallest wall less two cells covers | 0.10 | 0.080 without a mould (ADR 1745) | 0.08 | 1.2 | behaviour |
| V1 volume in every run here | 0.1 % | ADR 1745 | 0.01 % | 10 | conservation |
| E1 a block with a hole across the pull: `undercut_cells`; `area_without_draft`, both by hand | equal | M7, M8 | equal | exact | closed form |
| K1 a layout without the table: `x`, against the way without this step | equal bits | M10 | equal | exact | unchanged default output |
| T1 the step and its transpose over the filter and its transpose, 96 x 48 x 48 cells | 1.0 | "adds little" | 0.3 | 3 | cost |
| R1 a run stopped and continued; 1 and 4 threads | equal bits | ADR 1745 | equal | exact | behaviour |
| C1 a case file against the library: `x`; keys of the report; both warnings | equal bits; there | M1 | equal | exact | behaviour |
| X1 every refusal of M9 and M10 at its key | all | M10 | all | exact | behaviour |
| S1 later, with the surface of F-1663: undercut area and least draft in the report of F-1571, on the beam without empty places | 0; 0.9 of the draft asked | acceptance | 0; 1.0 | - | acceptance |

Told without a limit: the compliance of the beam with each mould over that without one.

Planted fault MU1: the transpose leaves out the way across the pull (M3); G1 must fail. Planted fault MU2: the second sweep goes the same way as the first; U1 must fail.

## Decision

- All met but S1: the mould is done but for S1, and the item stays partial for its other parts.
- D3, W1 or T1 missed: partial, with the value, as an ignored `*_known_miss`. N1 missed: the addendum says that U1 proves less.
- A miss of G1, G2, U1, D1, D2, V1, E1, K1, R1, C1 or X1: not merged as it is. No limit is changed.

## Not covered

A direction that is not along an axis of the block. More than two parts of a mould: slides and cores. A parting surface that must be flat: here it may step. The radii and the feeding of a casting. That the draft asked is the right one for a metal and a process: the number is the user's.

Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation): two sides as the default, because it asks less of the part, and 2 degrees as the default draft.

## Amendment 1, 2026-12-31, before any run

- G1 and G2 take their differences with a step of 1e-5 and not 1e-4. The step of the mould rounds the larger of two values over 1e-3 (M4), and a difference is only good if its step is small against that. The limit stays.
- The block of G1 asks for a volume share of 0.7 and not 0.4: it is very small, and M9 would refuse it. The share has no part in the slopes.
- D1 and D2 use a block of 45 x 45 x 65 cells, so that 64 steps lie between the first and the last layer.
- K1 is checked in two ways: the filtered field and the densities against the filter and the projection alone, and by the test files of ADR 1745, which stay as they are and must pass.

## Amendment 2, 2026-12-31: registration of the second part, heat, before any code of it

A temperature field is given and does not change with the part. The load of the heat falls with the material taken away.

### Design

- **T1, the load.** `F(rho) = sum of k(rho) g_e` over the cells, `k = E_min + rho^p (1 - E_min)` as for the stiffness, `g_e` the load of the full cell for its nodal temperatures, from the same routine as the static solver, so the element with incompatible modes is counted.
- **T2, what is made small.** The compliance is a bad aim with heat (the open paper, section 1): a part that grows against its supports makes it larger or smaller without a meaning. The aim here is twice the elastic energy. Let `K u = f`, the forces alone, and `K v = F`, the heat alone. The stress of `v` is in balance with itself, so its work on the strain of `u` is 0, and the energy of both together is the sum of the two:
  `J = sum w_l f_l . u_l + w_T (sum k c_e - F . v)`, `c_e = integral of e C e` over the full cell, `e = a dT`. The first term is the compliance of ADR 1745. This split is derived here; the paper has one second solve for the sum.
- **T3, the gradient.** `dJ/dk = - sum w_l u^T K0 u + w_T (c_e - 2 v . g_e + v^T K0 v)`. The second bracket is twice the elastic energy of the full cell under heat, so it is never negative. The heat always asks for less material and the forces always for more. The heat needs one more solve in a round, for all load cases together.
- **T4, the update.** The rule of ADR 1745 D7 gets the heat below: `x sqrt(a / (b + price v))`, `a` from the forces and `b` from the heat, both at least 0, with the same limits on the move. This is the minimum of the separable model `a x0^2 / x + (b + price v) x`. Without heat it is the old rule, bit for bit. The price is not below 0: if the volume stays under the share at a price of 0, the part is lighter than asked, the run says so and it is no error.
- **T5, the keys.** `[temperature]` with `reference` and `uniform` or `file`, and the `expansion` of the material, as in a static case. `layout.heat_weight` is `w_T`; not given, it is the sum of the weights of the cases, as if each acted on the hot part. Refused by name: `boundaries`, `contacts` and `cut_out` (that field depends on the part), values over temperature, a material without `expansion`, `heat_weight` without `[temperature]`.
- **T6, the rest.** The report has the energy of the heat for the part, for the part without its skin and for the full block. The state file has `v` too. A layout without `[temperature]` keeps every byte.

### Checks

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| H1 slope of `J` with forces and a temperature that varies in space, small block of G1, without and with a mould: largest relative difference to central differences | 1e-5 | acceptance | 1e-7 | 100 | code verification |
| H2 full block, two load cases, a temperature that varies: `u + v` against the static solver, relative to the largest | 1e-7 | the same element | 1e-9 | 100 | code against code |
| H3 the energy of that static run from its reactions and strains, against the sum of T2 | 1e-7 | T2 | 1e-9 | 100 | derived identity |
| H4 all nodes held, uniform: energy against `3 E (a dT)^2 V / (1 - 2 nu)` | 1e-10 | closed form | 1e-13 | 1000 | closed form |
| H5 a block that can grow freely, uniform: energy over that of H4 | 1e-8 | closed form, 0 | 1e-12 | 1000 | closed form |
| H6 a beam held at both ends with a force in the middle, hot so that the energy of the heat in the layout made without heat is as large as its compliance: `J` of the layout made with heat over `J` of that one, both with the same volume share | 0.9 | the method must gain by it | 0.7 | - | behaviour |
| H7 the same, volume over the share asked | at most 1.001 | T4 | 1.0 | - | behaviour |
| H8 the same, `J` in the last 5 rounds, spread | 1 % | the update must settle | 0.2 % | 5 | behaviour |
| K2 a layout without `[temperature]`: the test files of ADR 1745 and of the first part | pass | T6 | pass | exact | unchanged default output |
| R2 stopped and continued; 1 and 4 threads, with heat | equal bits | ADR 1745 | equal | exact | behaviour |
| C2 a case file, `uniform` and `file`, against the library | equal bits | T5 | equal | exact | behaviour |
| X2 every refusal of T5 at its key | all | T5 | all | exact | behaviour |

Planted fault MU3: `2 v . g_e` counted once; H1 must fail.

Decision: H6 or H8 missed: partial, with the value, as an ignored `*_known_miss`. A miss of any other: not merged as it is. No limit is changed.

Not covered: a temperature that changes with the part, a stiffness or expansion that changes with temperature, stress as a limit (the third part). A small energy of the heat does not say that the largest stress is small.

Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation): the elastic energy as the aim, and the sum of the weights as the default of `heat_weight`.

## Amendment 3, 2026-12-31, before any run of the second part

- **T2:** `c_e` is not only the integral of `e C e`. The element has inner modes that follow the heat, also with all nodes held, so their part `f_a . K_aa^-1 f_a` is taken off. For a uniform temperature it is 0, and H4 stays the closed form.
- H1 takes its differences with a step of 1e-5, as amendment 1 does for G1, and looks at cells whose slope is above 1e-2 of the largest, since the two parts of the slope can cancel each other.
- H3 takes the energy of the static run from its strains and stresses at the integration points.
- H6 is a beam of 48 x 12 x 12 cells of 1 mm, volume share 0.3, smallest wall 4 mm, 40 rounds, a uniform temperature. The aim is taken for the part with its skin.

## Amendment 4, 2026-12-31, after the first run (Windows 52909268086)

T1 was 1.81 against 1.0 and H8 8.9 % against 1 %: both missed. H1 stopped at a guard of the test before any difference was taken. The limits stay.

- **T1.** The code of the sweeps is made faster: it divided whole numbers for each cell to find its place. The arithmetic of the numbers is the same. The check runs again; if it misses, it is a known miss.
- **H8** stays a known miss with its value. The five rounds hold the change of the projection from 16 to 32, which moves the energy by itself. **H9** is added, with the limit of H8: the spread of the last 4 rounds, all with the last sharpness, at most 1 %. It was written after the result of H8 was known, and its own value is not known yet. The same spreads are told for the beam without heat.
- **H1.** At the densities of the test the energy of the heat was below 0.001 of the compliance, since one goes with the stiffness and the other against it. The temperature is now scaled so that both are equal at the start.

## Amendment 5, 2026-12-31, after the second run (Windows 52911463589)

- **H9** is 1.09 % against 1 % and so a known miss too, in one ignored test with H8. The beam without heat has 1.36 % there and 10.5 % in H8: the schedule of ADR 1745 settles that slowly, and the heat does not make it worse.
- **H1** was met with 9.7e-6 against 1e-5, which is no margin. The error is that of the difference: at a step of 1e-5 the last digits of the energy count. The test now takes a difference of the fourth order with a step of 1e-4. The limit stays.

## Amendment 6, 2026-12-31, after the first run of the planted faults (Windows 52911721181)

- **MU2 was not caught by U1**, against what the registration says. With both sweeps the same way the part is that of one tool, and such a part has no undercut either: U1 is right to pass. Other tests caught it: G1, the beam (the part does not carry its load) and X1 of the library. The committed fault now names X1. **MU4** is added for U1: the field of two sides is the larger of the two sweeps and not the smaller one, which leaves a dip between them; U1 must fail.
- **T1** was 0.92 of the filter in run 52911463589 and 1.06 in this one, with steps of the same cost. It is on the limit and counts as missed: a known miss, ignored, because a time so near its limit says nothing in a gate. The time of a whole round with and without a mould is told beside it, T0, without a limit.
- **MU3** was caught by H1.

## Addendum 1, 2026-12-31: results of the mould and of the heat

Windows: run 52911463589, for H1 the later run 52920247246. Linux: run 52913930387. Planted faults: 52911721181, 52913091194 and 52915463741. One value stands for both systems where they agree to the digits shown.

### The mould

| Check | Measured | Limit | Met |
| --- | --- | --- | --- |
| G1 slope of the compliance, three axes, one and two sided | 1.2e-7 to 7.1e-6 | 1e-5 | yes |
| G2 slope of the volume | at most 5.6e-8 | 1e-5 | yes |
| U1 lines with a dip: 18 cases of random numbers and the beam twice, the part and the part without its skin | 0 | 0 | yes |
| N1 the beam without a mould: lines in more than one piece | 34 % | at least 5 % | yes |
| D1 angle over that asked, 1, 3 and 5 degrees, along the axes and between them | 0.99 to 1.08 | 0.95 to 1.25 | yes |
| D2 the same, two sided, 3 degrees | 1.03 to 1.06 | 0.95 to 1.25 | yes |
| D3 points of the wall with the draft | 100 % of 102 | 99 % | yes |
| W1 thin places, two sided and one sided | 0.047, 0.078 | 0.10 | yes |
| V1 volume, largest | 1e-6 | 1e-3 | yes |
| E1 undercut cells and area without draft | equal to the count by hand, four cases | equal | yes |
| K1 without the table | equal bits; the test files of ADR 1745 pass unchanged | equal | yes |
| T1 step over filter | Windows first 1.81; after amendment 4 0.92 and 1.06; Linux 0.53 | 1.0 | **no** |
| R1 stopped and continued; 1 and 4 threads | equal bits | equal | yes |
| C1 case file against the library, report, warnings | equal bits; there | equal | yes |
| X1 refusals | 9 in the case file, 6 in the library, each at its key | all | yes |
| S1 the report of F-1571 on the surface | not run: it needs the second part of F-1663 | 0; 0.9 | open |

What the mould costs, told without a limit: the beam is 1.19 times as compliant with two sides and 2.72 times with one side. One side must be solid down to the back, which leaves little for the rest at 20 % of the volume.

### The heat

| Check | Measured | Limit | Met |
| --- | --- | --- | --- |
| H1 slope with forces and heat, without and with a mould | 1.4e-6 and 1.4e-6 on Linux, 1.4e-6 and 1.6e-6 on Windows; 9.7e-6 before amendment 5 | 1e-5 | yes |
| H2 displacements against the static solver, two cases | 1.2e-14 | 1e-7 | yes |
| H3 energy against that of the static run | 7.8e-15 | 1e-7 | yes |
| H4 all nodes held | 2.7e-15 | 1e-10 | yes |
| H5 free to grow | 1.6e-15 | 1e-8 | yes |
| H6 aim of the layout made with heat over that made without, both hot | 0.898 | 0.9 | yes, just |
| H7 volume over the share | 1.000 | 1.001 | yes |
| H8 spread of the last 5 rounds | 8.9 %; without heat 10.5 % | 1 % | **no** |
| H9 of the last 4 rounds (amendment 4) | 1.09 %; without heat 1.36 % | 1 % | **no** |
| K2 without `[temperature]` | the test files of ADR 1745 and of the mould pass | pass | yes |
| R2 stopped and continued; 1 and 4 threads | equal bits | equal | yes |
| C2 case file, `uniform` and `file` | equal bits | equal | yes |
| X2 refusals | 7, each at its key | all | yes |

In H6 the compliance went up by 0.3 % and the energy of the heat down by 21 %. So a fifth of the stress energy of the heat goes away at almost no loss of stiffness, but the gain in the sum is 10 % and not the 30 % that was estimated.

### Planted faults

| Fault | Caught by |
| --- | --- |
| MU1 the transpose without the way across the pull | G1 (0.027), and no other test |
| MU2 both sweeps the same way | not by U1 as registered (amendment 6); by X1 of the library, G1 and the beam |
| MU3 the work of the heat counted once | H1 (1.0) and H6 (0.98) |
| MU4 the larger of the two sweeps | U1 (207 lines with a dip, 0 allowed), and D1, G1, the beam and X1 of the library |

### Decision

By the rules above both parts are delivered as **partial**: T1, H8 and H9 are known misses, ignored in their tests, and no limit was changed. S1 of the mould waits for the surface (the second part of F-1663, after PR 1531). The third part, the stress limit, is judged by a static run on that surface too, so its study cannot be decided before it, and it is not registered yet. Read for it so far: Deng, Vulimiri, To, arXiv 2104.01210 (sections 2.1 and 2.2: relaxed stress, p-norm, too high a power makes the run swing), and McBane, Choi, Willcox, arXiv 2205.09629 (sections 3.3 and 4.2.1: several groups of cells, and a study in which the largest stress of the finished shape was above the limit in some runs).

Size (actual): partial; 0 further registrations, 6 amendments; 0 heavy runs on the shared machine; 0 questions; about 700000 bytes read.

**For the lead: roadmap entries**

> F-1664 (partial): `[layout.mould]` makes the part that is cut out of a block fit for a mould that opens along an axis, one or two sided with a smallest draft, and `[layout]` takes a given temperature, whose stress then counts beside the stiffness. Open: the report of F-1571 on the smooth surface (after the second part of F-1663), and the study of a stress limit, which needs the same surface. Known misses: the cost of the mould step (0.92 and 1.06 of the filter on Windows, 0.53 on Linux, limit 1.0) and how much the last rounds still move (1.09 %, limit 1 %, and 1.36 % without heat).

## Amendment 7, 2026-12-31: registration of the third part, the study of a stress limit, before any code and any run of it

The question: **at the same volume, does looking at the stress already in the layout give a part with a lower largest stress than what the program can do today?** Today a layout gives the shape, and `[growth]` (F-1662, ADR 1744) then evens the stress on its surface. The end is open: "no, use `[growth]`" is a result.

It judges by a static run of Tet10 on a mesh of the smooth surface (ADR 1745, amendment 5) and not by the cells, whose steps have no stress that means anything. If S3 of ADR 1745 is missed, the study waits until its cause is known.

### What was read

- Deng, Vulimiri, To, arXiv 2104.01210: equations 4 to 7 (the stress of the solid material times a power of the density, so that a cell that goes away has none), equations 8 and 9 (the p-norm of the cells stands for the largest stress and is above it), and the text after them (above p = 30 the way swings). Its examples in section 6 use the powers 3 and 0.5 and p = 10 with the update MMA. Its program is not used.
- McBane, Choi, Willcox, arXiv 2205.09629: section 3.3.1 (the same relaxation with the root of the density), and section 4.2.1 with table 1: the largest stress of the finished shape of an L-shaped bracket differs from that seen by the optimiser, and exceeds the limit in some runs. So the finished shape has to be computed again.

### The two cases

1. **L**: a block of 48 x 48 x 8 cells whose upper right part, from cell 20 on along both axes, is an empty place; the top held, a force down on a patch at the far end. The inner corner is where the stress of a stiff part stands.
2. **Bore**: a block of 48 x 24 x 8 cells with a round bore held at one end and a force across on a patch at the other.

Volume share 0.4, smallest wall 4 cells, 60 rounds.

### What is measured

- **Peak**: the largest nodal von Mises stress of the static run, without the nodes within 3 cells of a held region or a loaded one, where the way of holding makes the stress. Beside it the stress that 0.1 % of the nodes exceed.
- **Noise**: the peak on meshes with edges of 1 and of 0.7 cells; their difference over the finer one.
- `J` and volume of the same run.

### Steps and rules, in this order

| Step | What | Rule |
| --- | --- | --- |
| P1 | both cases with the layout as it is, on both meshes | noise above 15 % in a case: its peak cannot be judged. If that is so in both, the study ends with this |
| P2 | the surface of P1, then `[growth]` on the region `free`, 15 rounds, the volume kept | the peak at least 15 % lower in both cases: the documentation tells users to go this way |
| P3 | only after P1 and P2 are read: a term in the aim, `J / J_0 + w S / S_0`, with `S` the p-norm (p = 8) over the cells and load cases of `rho^0.5` times the von Mises stress of the solid material in the middle of the cell, `rho` without the skin; `w` 0.3 and 1; its slope by one more solve for each case; the update of T4, which takes slopes of both signs | slope against differences 1e-5, else no result counts |

**A key for the stress is made only if** for one `w` the peak of P3 is at least 15 % below P1 in both cases, by more than twice the noise, with `J` at most 10 % higher, **and** it is below the peak of P2, or as low with less time. Else there is no key, and the result says which way is the better one. A limit in MPa is promised in neither case: table 1 of the second source shows that the finished shape does not keep it.

P1 and P2 need no new code in the library, only a test that prints and is ignored in the gate. At most two hosted runs for P1 and P2, and two for P3.

Size (agent): partial; 1; 0; 0; 300000

## Addendum 2, 2026-12-31: S1, the report of F-1571 on the smooth surface

The beam with a mould of 3 degrees along z, 40 rounds; runs 52950943965 (Windows) and 52953440992 (Linux), equal to six digits. The surface is that of ADR 1745, amendments 6 and 7.

| Region `free` | One side | Two sides | Limit |
| --- | --- | --- | --- |
| undercut | **0** | 22.2 mm^2, 2.3 % of its area | 0 |
| least draft of a triangle | 2.11 degrees | 0 | 2.7 degrees |

- **One side** has no undercut on any triangle. In the trial 1 % of the area had less than the 2.7 degrees asked and none less than 2.
- **Two sides miss both.** Each column of cells has its own height where the halves part. Between two columns that part at different heights the wall is nearly vertical and waves a little to both sides, so some triangles lean the wrong way for either half. In the trial 1.6 % of the area had less than 1 degree. A single parting height, or a parting line that the user gives, would avoid it; that is a change of the sweep (M2) and not of the surface, and it is not registered here.

S1 is **missed**. The tests hold the half that is met; the others are the known misses `m1_two_sides_leave_no_undercut_known_miss` and `m1_the_least_draft_of_the_surface_known_miss`.

## Addendum 3, 2026-12-31: the first of the two runs of the study gave no number for P1 and P2

Run 52937267032 (Windows, on 42aa8f1da). The part on a bolt was cut out in 17 s, and then the mesher gave up on its surface. The L-shaped part reached the limit of one hour of the test. The cause of the first is a fault of the mesher and not of the study; ADR 1745, amendment 8, has it and the repair. The mesher also gives up on the L-shaped surface, but that this took the hour is a guess. The study now makes its meshes with the options of `build_mesh`. Its rules and limits stay as amendment 7 has them, and one run for P1 and P2 is left.

## Addendum 4, 2026-12-31: P1 and P2 of the study

Run 52975610066 (Windows, on a71ae6f9e with the study not ignored). Meshes of Tet10 with edges of 1 and 0.7 cells.

| | On a bolt | L-shaped |
| --- | --- | --- |
| nodes | 21 201 and 41 102 | 26 673 and 61 212 |
| `J` | 4.419e-2 and 4.447e-2 | 1.3294e-1 and 1.3259e-1 |
| peak, MPa | 129.4 and 132.6 | 349.0 and 401.5 |
| stress that 0.1 % of the nodes exceed, MPa | 121.3 and 122.7 | 260.7 and 282.6 |
| noise of the peak (limit 15 %) | 2.5 % | 13.1 % |
| P2: peak after `[growth]` over that before (limit 0.85) | **1.000** | **1.000** |

- **P1**: both peaks can be judged. That of the L stands at the edge of the empty corner, where the stress of a sharp corner grows with a finer mesh.
- **P2 is not met, since nothing moved.** `[growth]` ended before its first move with the reason "cell": it moves no surface when a cell would fall below its limit. The meshes of these surfaces have small angles. So the documentation must not tell users to put `[growth]` after `[layout]` as it is.

## Amendment 8, 2026-12-31: what P3 leaves open, before its code and any run of it

- `J_0` and `S_0` are those of the first round, on the even start; they stay fixed.
- `S` goes over all cells that are not empty and over all load cases without their weights.
- In the update the stress adds to the gain of a cell where its slope is negative and to its loss where it is positive, as the heat does in T4.
- The layout of P3 is made by the library, not by a case file, and one with `w = 0` goes the same way. If its peak differs from that of P1 by more than the noise, the two ways differ and P3 is not compared with P1 but with it.
- The slopes: central differences on a block of 8 x 6 x 6 cells with two load cases, for `J` and the stress together, limit 1e-5 as registered; planted fault MP: the part of the slope by the second solve is left out.
- The code stands on a branch of its own, `layout-stress-study`. It comes into the program only if the rule for a key is met.

## Addendum 5, 2026-12-31: P3, and the end of the study of a stress limit

Run 52979543344 (Windows), branch `layout-stress-study`. The slopes agree with differences within 4.1e-8 (limit 1e-5). The planted fault MP was not run, since the code is not merged.

| Over the layout without the term | Edges | On a bolt: peak, `J` | L-shaped: peak, `J` |
| --- | --- | --- | --- |
| `w` = 0.3 | 1 | 1.078, 1.021 | 1.269, 1.001 |
| `w` = 0.3 | 0.7 | 1.028, 1.017 | 0.990, 1.002 |
| `w` = 1 | 1 | 0.914, 0.983 | 1.410, 1.355 |
| `w` = 1 | 0.7 | the mesher gave up | not reached in the hour of the test |
| limit | | 0.85, 1.10 | 0.85, 1.10 |

The layout with `w` = 0 from the library has the peaks of P1 within 1.5 % on the bolt and 1.3 % on the L, inside the noise.

- **The rule for a key is not met by either weight.** With 0.3 no peak falls by more than 1 %. With 1 that of the bolt falls by 9 %, and that of the L grows by 41 % with a third less stiffness. The two numbers that are missing cannot change this: the rule asks for both parts, and the L misses it by its peak and by its `J`. So the second run is not made.
- **The answer to the question of amendment 7 is no**, for this norm, these weights and this update. Another norm, smaller steps or a start from the finished layout were not tried.
- **`[growth]` is not the better way as it is**, since it stops before its first move on these meshes: the first moved shape has a cell that it does not take. That the small angles of these meshes are the cause, as addendum 4 has it, was not measured. So there is no way today that lowers the largest stress of a layout by itself. The documentation says to compute the part and to look at its stress.

**Decision:** no key and no code; the branch is not merged. The study is ended.

Size (actual): study ended without a key; 1 further registration (amendment 8); 0 heavy runs on the shared machine; 0 questions; bytes read not measured. Hosted runs: two for P1 and P2, one for P3.

**For the lead: roadmap entries**

> F-1664: partial, ADR 1746. The mould and the heat are in `[layout]`. On the smooth surface a mould of one side leaves no undercut; its least draft is 2.1 degrees where 3 are asked (limit 2.7). A mould of two sides leaves undercuts on 2.3 % of the area. The study of a stress limit ended without a key. The proposal is `docs/roadmap/proposals/1746-F-1664.json`.
