# ADR 1367: F-1267 registration: the opt-in that brings the C-grid fan passages below 70 degrees exists already, and the lower bound on a 120 mm fan

Status: **REGISTERED 2026-12-22, before the registered run.** The numbers below come from an existing release build and a Python transcription and are disclosed. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1267-c-grid-angle.md` ([the brief](briefs/f1267-c-grid-angle.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1267-c-grid-angle` at f7195d858.
Scratch folder `E:/projects/cfd/w49i-work/f1267-c-grid-angle-scratch`.

Size (agent): done; 0; 0; 0; 200000

## Why

`cases/axial_fan_cgrid` has 79.7 degrees of non-orthogonality and the `c_grid` passage with every other key of `mesh.fan` at its default 79.6 ([ADR 1253](1253-f1096-registration-axial-fan-passage-recipe-landed-on-main.md)); SV101 warns above 70, SV102 above
a skewness of 4. Acceptance of F-1267: an opt-in key brings both to at most 70 and 4, or the ADR names the faces that prevent it; defaults keep their bits; every other limit is registered here.

## Diagnosis (disclosed probe)

`cg.py` in the scratch folder writes the default construction (`pursuit`, [ADR 0068](0068-wave33a-mesh-quality-foundation.md)) of `fan_cgrid.rs` again in Python. It gives what `rcfd check-mesh` of an existing release build gives: 79.6 degrees with 1723 faces above 70 and an
aspect ratio of 176.65 for the default passage, 79.7 with 288 and 77.33 for the shipped case.

**Where.** In the C block only, in the fan of lines that leaves the nose for the front edge, and one line beside it at each end: lines 38 to 55 of 92, 20 to 29 of 48. The worst faces are on the two corner lines, which end where the front edge meets a seam: line 54 near the hub in the default
passage, line 20 near the tip in the shipped case. None is in the wake, on the blade side, in the inlet block or between span layers.

**Why.** The front edge is `front_gap` = 0.3 chords ahead of the blade but one whole pitch wide. The nose lines must spread over it: the corner line runs 36 to 54 mm upstream and 47 to 189 mm sideways, so it meets the front edge at 41 to 79 degrees (default) and 41 to 81 degrees (shipped) from its normal. The lines are placed one by
one, each from its own wall point to its own target; nothing relaxes the angle between them and the rows they cross.

## Remedies

| Remedy (measured with the existing build) | Default passage: angle, skewness | Shipped case | Verdict |
| --- | --- | --- | --- |
| **`c_grid_construction = "smoothed"`** ([ADR 0072](0072-wave34a-shroud-leak-cgrid-quality.md)) | **56.7, 0.99** | **53.8, 0.60** | **chosen**: it relaxes the same lines, seams and front edge by Winslow's equations and holds the wall layers |
| `"camber_seam"`, `"camber_seam_h"` | 63.8, 1.30 | 58.3, 0.76 | inside both limits, but worse on these two; they are for blades that straight seams cannot hold |
| `front_gap` 0.5; 1.0, 2.0 | 89.3, 2.18; refused (folded) | refused at all three | rejected: longer lines fold before they straighten |
| `n_nose` 2, 6, 12 | 89.8, 80.4, 85.8 | not tried | rejected |
| a new key | | | rejected: it would be a second name for the first row |

So the acceptance needs **no new code**: the key exists since ADR 0072. The follow-up of ADR 1253 measured the default construction only. What was missing is a check that holds these two passages to the limits, and a page that says which key to take.

**The price** is the aspect ratio, 177 to 436 and 77 to 129 (limit 1000 of SV103): cells at the irregular corner of the seam in the end-wall layers (ADR 0072). Count, smallest cell and volume ratio stay.

## The 120 mm fan

Two fans stand for the goal of `docs/fan-project-breakdown.md`: `ComputerFan::default()` (stagger 40, 52, 62 degrees at hub, middle, tip) and `rom_reference()` (69.8, 75.4, 77.6).

- `pursuit` and `smoothed` refuse both: the wake leaves the straight seams at the hub.
- `camber_seam_h` builds the first at 87.9 degrees on the coarse counts of [ADR 0118](0118-wave46a-computer-fan-schema-checker-perturbations.md) (12841 cells) and 81.4 on 123588 cells (skewness 1.4). It refuses the second (the nose fan folds).
- The library's construction of [ADR 0713](0713-f791-registration-one-growth-ratio-of-the-free-rows-across-the-span-layers.md), which has no case key, builds the second at 84.1.

**The lower bound.** Seam and image have the same node list, and a line leaves the suction side and one leaves the pressure side at the same chord station for the same seam node. A walk across the passage along these lines, from blade to next blade, therefore ends one pitch further in `s` and not
moved downstream in `z` (it moves upstream, by the blade thickness times `sin g`). Every step of the walk crosses a grid line that runs with the blade at the local stagger `g`, and the normal of that line stands at `g` from the `s` direction. If every step were within an angle `t < g` of the normal it crosses, every step would move in `z` to the same side, and the walk could not come back. So some
face has an angle of **at least the smallest `g` met on the walk**: with seams that follow the blade, about the stagger, whatever the cell count and smoothing. For the reference that is 75 degrees at mid-span and 77.6 at the tip: **70 cannot be reached by this route.** For the default fan it is 62: 70 is not excluded, but the best measured is 81.4.
The bound holds per layer in the plane and for seams that follow the blade; straight seams escape it, but do not hold these blades. ADR 0692 stated the same floor from measurements; the argument is new here.

**What would reach it.** Let the periodic pair match with an *offset*: the line from the suction side ends `m` seam nodes from where its partner from the pressure side does. The walk then moves along the blade, and `pitch (sin g - cos g tan 70)` is enough for 70 degrees: 10 mm at mid-span and 20 mm at the tip of the reference, 0.3 and 0.6
chords (51 mm would make the crossing square). Grids that give up the matching to lose the skew are published: Arnone, Liou and Povinelli, *Navier-Stokes solution of transonic cascade flows using nonperiodic C-type grids*, J. Propulsion and Power 8(2), 1992 ([NASA record](https://ntrs.nasa.gov/citations/19910011758); read in abstract only).
The solver needs no change: `FvGeometry` pairs seam faces by position, not by index. Only the generator does: the offset has to end somewhere, in the inlet block and in the wake. That is a new topology and the follow-up below.

## Design

**D1.** No product source changes. Tests, `docs/meshing.md` and `docs/case-schema.md`. The shipped case keeps its text: its mesh is held by hashes and it says itself that it has 79 degrees.

## Checks

In `crates/rcfd-api/tests/c_grid_angle_f1267.rs`. *Both* are the shipped case and the default passage, with `smoothed` and nothing else changed.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| Q1 | both: largest non-orthogonality | `<= 70` degrees | acceptance, SV101 | 53.8, 56.7 | 13 degrees | code verification |
| Q2 | both: largest skewness | `<= 4` | acceptance, SV102 | 0.60, 0.99 | 4 | code verification |
| Q3 | both: warnings and errors of the quality report; aspect ratio | none; `<= 1000` | SV103 | none; 129, 436 | 2.3 | code verification |
| Q4 | both: cell count; volume ratio of neighbours | equal to `pursuit`; `<= 1.01` times its | the brief | equal; 11.32 and 9.62 in both | exact; 1.01 | code verification |
| W1 | both: smallest cell volume; shortest edge | `>= 0.99`; `>= 0.9` of `pursuit`'s | the brief: no smaller time step | 1.0004 and 1.002; not probed | 1.01; not known | code verification |
| W2 | both: nodes of the `n_bl` wall cells on the blade lines in every layer; every layer radius | those of `pursuit`, to 1e-12 m | the brief: no lost boundary layer; ADR 0072 holds the stacks | equal | exact | code verification |
| W3 | both: total volume against `pursuit`'s | within 0.2 percent | the same passage | 0.13, 0.06 | 1.5 | code verification |
| W4 | both: step of the construction chain | 0, the full smoothing | a fallback step would be a weaker mesh | 0 | exact | code verification |
| C1 | control, `pursuit`: angle; faces above 70 | `> 79`; 288 and 1723 | the measures see the fault | 79.7, 79.6; equal | exact | code verification |
| C2 | control, `pursuit`: every internal face above 70 has a cell of the C block on lines `h_c - 1` to `n_i - h_c + 1`, outside the wall stack | all | the diagnosis | all | exact | code verification |
| X | unedited: `baseline_hashes`, `case_hashes_w48u`, `cgrid_case_w34a`, `cgrid_w34a`, `fan_cgrid`, `rules_w19c`, `docs_site`; `git diff` of `crates/*/src` against F-1266's tip | 0 failed; empty | rules 3 and 7, D1 | 0 failed; empty | exact | unchanged default output |

Without a limit, printed:

- **A1** both 120 mm fans at the counts of ADR 0118 and on about 124000 cells, with `camber_seam_h` and with the construction of ADR 0713: angle with the block, line and layer of its face, skewness, aspect and volume ratio, smallest volume; beside it the stagger at that layer, the lower bound.
- **A2** the shipped flow case to its own tolerance with `pursuit` and with `smoothed`: iterations, torque, pressure rise, residuals.

*Checked for degeneracy:* C1 and C2 show that the measures see the fault and where it is. All limits of Q were met by an existing build before this registration, so the run confirms and does not discover; W1's edge, W2, W4 and A were not measured before.

### Mutations

- MU1 the case value `smoothed` gives the default construction: Q1. Committed beside the test.
- MU2 the smoothing is skipped, the radial remap stays: Q1.
- MU3 the smoothing moves the last node of the wall stack: W2.

## Decision rule

Every row with a limit met in its one registered run and each mutation caught: **done**. A row that misses is recorded with its limit and becomes an ignored `*_known_miss` test, and the item is **partial**. A1 and A2 decide nothing.

## What is not covered

- No accuracy: no solution is compared with a measurement.
- `smoothed` is not claimed for other blades or counts; ADR 0072 found built meshes with a median of 74.5 degrees in its scan.
- The 120 mm fan stays above 70 degrees; see the bound.

## Follow-up proposed

> Follow-up: A C-grid passage whose periodic seams match with an offset, for a 120 mm fan. Deps: F-1267, F-791. Acceptance: Every limit not stated here is registered in the ADR before the run. A new opt-in construction of the axial fan passage lets a grid line end on the seam a given number of nodes away from the image of its partner's end, the number taken from pitch and stagger, with the offset taken up in the inlet block and in the wake; the seam pair stays an exact rotation image and FvGeometry accepts it unchanged. ComputerFan::default() and ComputerFan::rom_reference() (stagger up to 77.6 degrees, where matched seams cannot go below about the stagger, ADR 1367) build from a case file with at most 70 degrees, skewness at most 4 and aspect ratio at most 1000, with the wall layers of the blade kept, or the ADR names the faces that prevent it with their measured values. A uniform flow is reproduced across the offset seam, and the constructions that exist keep their bits.

## Amendment 1 (2026-12-22, before any build and before the registered run)

**A source stated as read was not.** "What would reach it" cites Arnone, Liou and Povinelli, J. Propulsion and Power 8(2), 1992, as "read in abstract only". Not even the abstract had been opened: the sentence came from a search summary. The journal paper is still not read and is no longer a source here.

Read now, in full text, is the report behind the NASA record that the sentence links: A. Arnone, M.-S. Liou and L. A. Povinelli, *Transonic cascade flow calculations using non-periodic C-type grids*, 1991 ([record 19910011758](https://ntrs.nasa.gov/citations/19910011758)). Pages are those of the PDF.

- Page 2: point-to-point matching is the easiest way to impose periodicity, but with high turning and an outlet flow far from axial it "results in highly distorted grids".
- Page 3: with an outlet flow angle above 70 degrees the authors found the shock system hard to reproduce on such grids. They "break the point-to-point grid correspondence". It can be removed on the outer part of the grid or on the wake, and one of the two is enough. They remove it on the **wake** and keep it on the outer part.
- Page 3: across the wake, flow quantities are found by linear interpolation. Page 5, figures 1 and 2 (page 11): a turbine rotor and a nozzle, with and without the matching.

So the sentence stands in its general sense, that published grids give up a point match to lose the skew. It does **not** support the remedy proposed here: the report has no offset with exact matching, its match is given up on the wake and not on the seam, and it interpolates there. It states no lower bound of the angle. The offset and the bound are this ADR's own argument. No row, limit or mutation changes.

## Addendum 1 (2026-12-22): results

Registered run on dd3211ec0, release, two test threads, own target folder.

| Id | Limit | Measured (shipped, default passage) | Met |
| --- | --- | --- | --- |
| Q1 | `<= 70` degrees | 53.82, 56.73 | yes |
| Q2 | `<= 4` | 0.596, 0.988 | yes |
| Q3 | none; `<= 1000` | none; 129.2, 436.5 | yes |
| Q4 | equal; `<= 1.01` times | 11536, 106062; equal to 1e-5 | yes |
| W1 | `>= 0.99`; `>= 0.9` | 1.0017, 1.0004; 1.000, 1.000 | yes |
| **W2** | `<= 1e-12` m in every layer | **7.0e-4, 6.8e-4 m** | **no** |
| W3 | 0.2 percent | 0.134, 0.055 | yes |
| W4 | step 0 | 0, 0 | yes |
| C1 | `> 79`; 288 and 1723 | 79.65, 79.63; 288 and 1723 | yes |
| C2 | all | all | yes |
| X | 0 failed; empty | 0 failed; empty | yes |

**The miss.** W2 asked for equal wall-layer nodes in *every* layer. Up to the blade tip (layers 0 to 14 and 0 to 30) every node is equal to 1e-12 m. Above it all lines have moved, more with each layer, 0.70 and 0.68 mm at the shroud. There the blade line is no wall. `smoothed` extrudes the tip section at constant angle, so arc lengths grow with the radius (the stack by
3 percent at the shroud); `pursuit` keeps the arc length. So the wall layers of the blade are kept, and the sentence behind the row, that the stacks are held in every layer, was wrong: my mistake in the registration, not a fault of the mesh. The limit stays as registered and the row stays missed, as the ignored test
`w2_the_lines_in_every_layer_known_miss`. A test for the layers up to the tip was added **after** this result; it is a guard, not evidence for the row.

The failed assertion stopped the test before W1 of the second passage, W3 and W4 were read; those values come from a second run of the same mesh code (a scratch test) with no limit changed.

**A1, the 120 mm fans** (angle, skewness, stagger at the worst face):

| Fan, cells | `camber_seam_h` | construction of ADR 0713 |
| --- | --- | --- |
| default, 12841 | 87.9, 16.9, 49 | 82.9, 2.78, 62 |
| default, 123588 | 81.4, 1.41, 62 | 86.5, 3.39, 53 |
| `rom_reference`, 12841 | refused, folded | 84.1, 2.54, 77.6 |
| `rom_reference`, fine | refused, folded | refused, folded |

No mesh is below the stagger at its worst face, as the bound says.

**A2, the shipped flow**, to its own tolerance: `pursuit` 358 iterations, torque -4.906e-2 N m, pressure rise -6.171 Pa; `smoothed` 352, -5.014e-2, -6.198. The torque differs by 2.2 percent, the pressure rise by 0.4. Which is nearer the truth is not known.

**Mutations**, on a scratch copy of 5cae278b4: `smoothed` giving the default construction (Q, 79.7 degrees); its smoothing off (Q, 79.7); the outermost stack line left free (W up to the tip, 7.8e-4 m). 3 of 3 caught; the third by the test added after the run, for the layers where the registered row had no miss.

**Beside it:** clippy as in ADR 1365, addendum 1: clean; the final sources of both tests (e7ede814b) passed again, 3 and 7.

Size (actual): partial; 0; 0; 0; not measured

**Decision by the rule: partial**, for W2 alone. Both limits of the acceptance are met with room.

### If the shipped case should use the key

Not done; the maintainer's to decide. The edit is one line after `topology = "c_grid"` in `cases/axial_fan_cgrid/axial_fan_cgrid.toml`:

    c_grid_construction = "smoothed"

and in its head comment "about 79 deg (rule SV101 warns above 70 deg)" becomes "about 54 deg". Tried on the scratch copy, without the comment's edit:

| Test | What moves |
| --- | --- |
| `rcfd-api` `case_hashes_w48u` `h1_…`, line of the case in `fixtures/case_hashes_6867e40.txt` | settings 127babbde665c974 to ea670721d35b4c8f; toml 7b9d4779520455de to bb7a4956b3e6b1d9; json 03e8f262e6603768 to 85a4e3a2808988f1; mesh 961115a048c56c94 to 301c95cd01e05077; cells stay 11536 |
| `rcfd-workspace` `shipped_store_adr0748` `d1_restated_under_the_default` | 0x03d18f072e9caca5 to 0x48413edbfde650b8; 0x5234e433bd8358f4 to 0xb5c71727cf892fad |
| the same file, `d1_axial_fan_cgrid_under_the_old_order` (`FAN_OLD`) | 0xe4539468a88f2746 to 0xfb482e411a499123; 0x5234e433bd8358f4 to 0xb5c71727cf892fad |
| `rcfd-api` `cgrid_case_w34a` `r1e_…` | no value: it adds the key itself and then meets "duplicate key"; it would have to use the file as it is |

`baseline_hashes` does not hold this case. Passed on the switched copy: `fan_cgrid_case`, `case_facts_estimate_cgrid_adr0846`, `case_facts_estimate_files_adr0844`, `seam_flux_w33a`, and in `rcfd-workspace` the library, `plans_record_f834`, `store_plan_f834` and `build_mesh_axial_fan_f1096`; in `rcfd-mcp` `case_revisions_f1034`, on its second start (the first lacked `rcfd.exe` beside it). Not tried: the ignored `fan01_validation`, the Studio's tests, `docs/component-diagonal-default.md`
(iterations 358 / 358), and the wiki page that names this case as the example of SV101. The checks of this item read the case without its construction since e7ede814b, so the switch does not touch them.

### For the lead: roadmap entries

Proposed status: partial.

> ADR 1367, 2026-12-22, partial: mesh.fan.c_grid_construction = "smoothed", which exists since ADR 0072, brings the shipped C-grid case from 79.7 to 53.8 degrees and the default passage from 79.6 to 56.7 with a skewness below 1, equal cell counts and equal wall layers on the blade; tests now hold it. The ADR states the lower bound of matching seams, about the stagger, which keeps a 120 mm fan above 70 degrees (F-1300).

Gap: the registered row W2 asked for equal line nodes in every layer; above the blade tip, where they are no wall, they move by up to 0.7 mm. The row's scope was wrong, the acceptance is met.

## Amendment 2 (2026-12-23): row W5, the wall lines from hub to blade tip on a passage not run before

Registered alone, before its test is written and before any run. The lead asked for it after addendum 1. **Its form was chosen knowing the result of W2**: the lines agree up to the tip and part above it on the shipped and on the default passage. So those two passages can no longer decide it, and W5 is asked on a third one, which nobody has built, with either construction. W2 keeps its limit and stays a known miss.

What is claimed: `smoothed` holds the wall-layer nodes on the blade lines of `pursuit` from the hub to the blade tip, where the blade is a wall. Above the tip the lines **may part**, since there is no wall: `smoothed` extrudes the tip section at constant angle, `pursuit` keeps the arc length.

**The passage**: the shipped case with these keys of `mesh.fan` changed and no other:

| Key | Shipped | Here |
| --- | --- | --- |
| `n_blades` | 5 | 7 |
| `hub_chord`, `tip_chord` | 0.10, 0.07 | 0.075, 0.055 |
| `hub_stagger`, `tip_stagger` | 35, 20 | 42, 25 |
| `n_chord`, `n_side` | 16, 10 | 20, 11 |
| `n_span`, `n_gap` | 14, 7 | 12, 6 |
| `first_cell_height` | 1e-3 | 8e-4 |

| Id | Check | Limit | Source | Estimate |
| --- | --- | --- | --- | --- |
| W5 | nodes of the `n_bl` wall cells on the blade lines in the layers 0 to `n_span`, and the radius of every layer, `smoothed` against `pursuit` | 1e-12 m | W2's limit | equal |
| W5b | control: the largest move of any C-block node in the same layers | `>= 1e-5` m | the smoothing must act there, or W5 is empty; a hundredth of the first cell and more | 1e-3 |
| W5c | control: step of the construction chain | 0 | W4 | 0 |

Printed without a limit: the largest move of the same lines above the tip, angle and skewness of both meshes.

**Mutation MU5**, which must make W5 fail: MU3's edit, the smoothing moves the last node of the wall stack (`j0` one smaller in `fan_cgrid.rs`), on this passage.

**Decision.** W5, W5b and W5c met in one run and MU5 caught by W5: F-1267 is **done**, with W2 recorded as missed. W5 missed: a second known miss, and the item stays partial. If either construction refuses the passage, the set-up is at fault, not the claim: the refusal is recorded and another passage is named in an amendment before it is run.

## Amendment 3 (2026-12-23): the passage of amendment 2 cannot be built with `pursuit`; how the next one is found

The run of W5 on 3c9ea5b7f stopped at the set-up: `pursuit` refuses the passage ("the line family is folded at layer 0", `mesh.fan.front_gap`); `smoothed` builds it. No row of W5 was measured. `docs/case-schema.md` says that most neighbouring combinations of `n_nose`, `n_side` and `n_chord` fold, and amendment 2 had changed two of them: my choice of set-up was poor. Those two keep the shipped values below.

To avoid a guess per run, the passage is found by this rule, fixed here before any of them is built: the **first** of the following list that both constructions build. The search (`rcfd check`) reads only "ok" or the refusal, never a distance between the two meshes. All have `n_span` 12, `n_gap` 6 and `first_cell_height` 8e-4; the rest is the shipped case.

| | `n_blades` | chord hub, tip | stagger hub, tip |
| --- | --- | --- | --- |
| P1 | 7 | 0.075, 0.055 | 42, 25 |
| P2 | 6 | 0.085, 0.06 | 40, 25 |
| P3 | 6 | 0.085, 0.06 | 30, 15 |
| P4 | 4 | 0.12, 0.08 | 40, 25 |
| P5 | 4 | 0.12, 0.08 | 30, 15 |

W5, W5b, W5c, their limits, MU5 and the decision are those of amendment 2. If none is built by both, W5 is recorded as not run and the item stays partial.

## Addendum 2 (2026-12-23): W5 met, and the switch of the shipped case as one patch

Run once on 9a2ad6c6e, release, own target folder, after the set-up failure of amendment 3. The search built P1 to P3; `pursuit` refuses P1 and P2 (the line family is folded at the hub), `smoothed` builds them. P3 is the first both build: six blades, chords 0.085 and 0.06, staggers 30 and 15 degrees, 9888 cells.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| W5 | `<= 1e-12` m, layers 0 to 12 and every radius | 0 | yes |
| W5b | `>= 1e-5` m | 4.4e-2 m | yes |
| W5c | step 0 | 0 | yes |

Without a limit: above the tip the same lines part by up to 4.1e-4 m; angle 78.96 to 52.34 degrees, skewness 0.60 to 0.66.

**MU5** on a scratch copy: caught by W5, 6.1e-4 m against 1e-12; W5b and W5c stay met.

**Decision by amendment 2: done.** W2 stays recorded as missed with its limit unchanged. What holds is the narrower statement: the wall lines are those of `pursuit` from the hub to the blade tip, on three passages, one of them chosen before it was run.

Addendum 1 missed one test among those the switch of the shipped case would break: `rcfd-cli` `tutorials` asks for SV101 in the check output that `docs/tutorials/gallery.md` shows. It also did not say that `unknown_construction_is_rejected` in `cgrid_case_w34a` would go on passing for a wrong reason (a duplicate key).

**The switch, not applied**, waits for the maintainer: one patch, handed to the lead, with the case key, the head comment, the two hash places, both tests of `cgrid_case_w34a` and the page `docs/tutorials/gallery.md`. No Studio test names the case. The patch applies to 9a2ad6c6e and is **not yet proved**: its hashes are those measured for addendum 1 on a copy with the case key alone, and the run of the edited tests waits for the machine.

What a user of the shipped case sees, to the case's own tolerance (A2):

| | Now | After |
| --- | --- | --- |
| largest non-orthogonality | 79.7 degrees, `rcfd check` warns SV101 | 53.8 degrees, no warning |
| iterations | 358 | 352 |
| torque on the blade | -4.906e-2 N m | -5.014e-2 N m (2.2 percent larger) |
| pressure rise | -6.171 Pa | -6.198 Pa (0.4 percent larger) |

Which torque is nearer the truth is not known; the case is a smoke case.

Size (actual): done; 2; 0; 1; not measured

### For the lead: roadmap entries

Proposed status: done; this replaces the entry of addendum 1.

> ADR 1367, 2026-12-23, done: mesh.fan.c_grid_construction = "smoothed", which exists since ADR 0072, brings the shipped C-grid case from 79.7 to 53.8 degrees and the default passage from 79.6 to 56.7 with a skewness below 1, equal cell counts and, from the hub to the blade tip, equal wall layers; tests now hold it. The first form of that last row asked for every layer and missed: above the tip, where there is no wall, the lines part by up to 0.7 mm. The ADR states the lower bound of matching seams, about the stagger, which keeps a 120 mm fan above 70 degrees (F-1300).

## Addendum 3 (2026-12-23): the switch patch proved on a scratch copy

With the whole patch applied to a copy, unignored tests, release: `rcfd-api` `case_hashes_w48u` 1, `cgrid_case_w34a` 2, `fan_cgrid_case` 5 and `c_grid_angle_f1267` 4 passed; `rcfd-workspace` `shipped_store_adr0748` 2; `rcfd-cli` `tutorials` 5 and `docs_site` 2; 0 failed. The hashes are those listed in addendum 1; nothing beyond the list moved in these files or in the ones tried for addendum 1. Not run: the full gate and the slow, ignored tutorial runs. The patch stays unapplied until the maintainer decides.

## Addendum 4 (2026-12-23): the shipped case uses the key

Approved: the maintainer's answer of 2026-12-23, item 28 (as the lead's list of that day records it). The switch patch of addendum 3 is applied unchanged in commit b1bbf6018.
`case_hashes_w48u`, `cgrid_case_w34a`, `fan_cgrid_case`, `c_grid_angle_f1267`, `shipped_store_adr0748`, `store_plan_f834`, `build_mesh_axial_fan_f1096` and `tutorials` pass on the merged tree with the
hashes of addendum 1. The item was done before and stays **done**.
