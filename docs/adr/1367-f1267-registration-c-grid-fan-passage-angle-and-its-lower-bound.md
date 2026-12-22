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
