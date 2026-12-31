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
