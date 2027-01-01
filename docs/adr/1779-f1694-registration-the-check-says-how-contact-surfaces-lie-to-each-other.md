# ADR 1779: F-1694 registration: the check says how contact surfaces lie to each other

Status: **REGISTERED 2026-12-31, written before any code of F-1694 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: cfb6a3cc5, the branch of F-1681.

Size (agent): done; 0; 0; 0; 150000

Read: `tie.rs`, `contact.rs` and `contact/place.rs` of `rcfd-fem`; `solid_case/bodies.rs`, `before.rs` and `mesh_order.rs` of `rcfd-api`; `cmd_solid.rs`; `solid.rs` of `rcfd-mcp`; ADR 1720, 1763 and 1765.

## The problem

In a user's joint the outlines of two contact surfaces did not match, by up to several cells, and nothing said so. A contact point that lies more than 1 % of a face beyond the other surface finds no face there and bears nothing. The pressure at its neighbours is then too high. `--check` says nothing about how the surfaces lie to each other.

F-1681 (ADR 1765, D13) warns after a run of another thing: points at most 5 % of a face beyond the edge that would bear in the solved state and do not. That number needs the solution. The one here is of the undeformed meshes alone, and it has another name, so that the two are not taken for one.

## Design

- **D1, what is measured.** One function of `rcfd-fem` takes two surface sets and looks at each node of the first and its nearest point on the second, edges included ([ADR 1763](1763-f1679-registration-a-heat-contact-says-how-far-apart-its-surfaces-may-be.md) has that search).
- **D2, beyond the outline.** The outline of a surface is made of the edges that only one of its faces has; a hole has an outline too. Where the nearest point lies on the outline, the part of the way to it that is at right angles to the normal there is the overhang. A node with more than 1 % of the mean edge of that face lies beyond the outline and has no partner. 1 % is the limit of the search in the solve, which counts it in the coordinates of the face; so near the limit the two can differ.
- **D3, the gap.** The distance of the other nodes along the normal of the second surface, below 0 for an overlap: the smallest and the largest, with their places. It is the gap of the meshes. The keys `gap` and `interference` come on top, and the text says so when they are given.
- **D4, how far from parallel.** At the middle of each face of the first surface, the angle between its normal and the reversed normal at the nearest point: the largest with its place, and the mean by area. Faces whose middle lies beyond the outline are left out. Two surfaces divided differently around a curve show the angle of their facets.
- **D5, what is said.** For each contact and each tie:
  - `--check` prints one line with the numbers, and `--json` has them under `contacts` and `ties`. The tool `solid_check` has the same.
  - When nodes of the first surface lie beyond the outline there is a warning: how many of the edge points of the surface, how many of all its points, by how much in metres and in edges of the face there, where, that the pressure near them is not reliable, and the ways out.
  - The warning goes the way of the other warnings of the mesh, so the run and its `report.json` have it too. The numbers are not in `report.json`.
  - A tie refuses points that are farther than its tolerance already. With a tolerance wide enough, the warning says that such points are tied to the edge.
- **D6, the other way round.** Where the second surface goes beyond the first, no point of the solve is lost: this is a block on a larger plate. The number of such nodes and the largest overhang are given without a warning, since the outlines may have been meant to match.
- **D7.** Models and solves do not change.

## Checks

New files `crates/rcfd-fem/tests/surface_fit_f1694.rs` (F1 to F7) and `crates/rcfd-cli/tests/solid_contact_fit_f1694.rs` (F8 to F10).

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| F1 two parallel planes apart, and overlapping; the second larger | gap 1e-12 of the length of the block; angle 1e-6 degrees; 0 beyond | geometry | 1e-16 | 1e4 | code verification |
| F2 the first tilted by 1 degree: smallest and largest gap with their places, largest and mean angle | 1e-9 relative | `x sin(a)` | 1e-14 | 1e5 | code verification |
| F3 a flat surface above a parabolic one of faces with 8 nodes, which hold it exactly: gap and angle | 1e-8 relative | the nearest point on a parabola, a cubic solved in the test | 1e-13 | 1e5 | code verification |
| F4 equal outlines, with cells that match and that do not | 0 beyond either way, overhang 0, no sentence | geometry | exact | exact | code verification |
| F5 the second shifted by 0.005, 0.02, 0.3, 1 and 2.4 cells along one side, and by 0.3 and 0.4 along both, with a gap of 0.1 cells; faces with 4, 8 and 6 nodes | the number of points and of edge points exact; overhang 1e-9 relative | counted by hand from the shift | exact; 1e-14 | exact; 1e5 | code verification |
| F6 a hole in the second larger than that in the first | as F5 | the same | exact | exact | code verification |
| F7 the time for 100 000 nodes of faces with 6 nodes against as many, both ways | 20 s, hosted, release | a guess: 20 µs a node | 4 s | 5 | cost |
| F8 `--check`, `--check --json` and the run of a small joint with a shift of 1 cell | the numbers of F5; the same sentence in all three | D5 | equal | exact | code verification |
| F9 the same with equal outlines: numbers, no warning. A case without contacts and ties: no `contacts` and no `ties` | met | D5, D7 | met | exact | code verification |
| F10 every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

**Planted fault,** a patch: the overhang is the whole way to the nearest point, the gap included. F5 must fail.

**Decision rule.** Done when F1 to F10 hold on every system the pull request runs on and the fault is caught; partial otherwise.

## Not covered

- Rigid targets and heat contacts, which have a message of their own (ADR 1763).
- How wrong the pressure near such points is.
- Points that come to lie beyond the outline under load: ADR 1765.

For the lead: roadmap entries

- F-1694: the proposal is `docs/roadmap/proposals/1779-F-1694.json`, written with the code.

## Addendum 1, 2026-12-31: before any run of the tests

By hand, with the built program on Windows. The numbers of the checks come from the hosted run.

- **Two boxes** with cells of 0.1 by 0.05 m, the upper one shifted by 0.1 m: 3 of the 12 edge points and 3 of all 15 beyond, by 0.1 m or 1.33 mean edges of the face, as counted by hand; the same sentence in the check, on the error stream of the run and in its report. Shifted by 0.24 m with cells of 10-node tetrahedra: 25 of 45, as counted. By 0.0005 m, equal outlines, and equal outlines with other cells: no warning.
- **The time** for 100 489 nodes on each side, 6 to a face, shifted by 2.5 cells and with other cells: 2.9 s. A first form took 9.6 to 10.6 s on a busy machine. It put a margin of a quarter of its size around each curved face; the margin is now twice the largest offset of a middle node, which holds the face.
- **A mortar tie** whose first surface goes beyond the second is refused by the tie before this check looks at it, as before. So the warning concerns ties by nodes, and mortar ties whose points go over by little.

### What changed against the design

- `validate_case` has the warning as `MG009`, with the rule `surface_fit`.
- An angle below 0.0005 degrees is printed as "parallel"; `--json` has the number.
- In `--json` and `solid_check` the keys of a joint are `mesh_gap`, `angle_from_parallel`, `first_over_second` and `second_over_first`.

## Amendment 1 (2026-12-31, after hosted run 53014341492, before the next one)

**The run on Linux** (be4aa868a, 37 names): 186 tests passed, F1 to F9 and the existing tests among them, 3 failed, all in `solid_cost_joint_f1680` of F-1680:

- `a_the_peak_of_a_joint_against_the_estimate`: known, repaired by F-1680 with a commit that this branch does not have. Not of this item.
- `c_small_cases` counted two lines in the answer of `--check`. The third is the line of D5. The test is not in main yet, so it follows: it now wants exactly one line "contacts.c: gap of the meshes" where the case has the contact and none where it has only a preload, and still two others.
- `e_the_limit_beside_the_estimate` found a flaw. With `--check` and a limit of 40 MB under a need of more, the answer was that the run "has ended itself" and not that it does not start. The program watches its memory from its first moment and keeps a third of a small limit as reserve; here it came that near while it was still reading and counting. **A run has the same flaw:** up to the refusal it takes the same way, and in this test it only happened to get through.

**What changes:**

- **The refusal by the estimate comes before the look at the joints**, in `rcfd solid`, its `--check` and both ways of a project run. `SolidCase::build` still does both; for a case with `fits_later` it leaves the look to `joint_fits`.
- **Where reading and counting alone come near the limit** the answer is that the run does not start, with what was held. Moving the look cannot rule this case out, since a count takes memory too. From the refusal on, a run ends itself with the same words as before. The exit code is 9 in every case.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| F11 a small case with a contact under limits of 8, 20 and 30 MB, ten times each, the check and the run | exit code 9, "does not start", never "ended itself" | this amendment | met | exact | regression |

`e_the_limit_beside_the_estimate` stays as it is and must pass.

**Planted fault,** a second patch: the answer while the program counts is the old one. F11 must fail, under 8 MB on every system.

## Results (2026-12-31, Linux, hosted runs 53014341492, 53025899973 and 53025903475)

- **F1 to F9** hold (53014341492, be4aa868a, 37 names; amendment 1 has its three failures).
- **After amendment 1** (53025899973, 9ede2877f, 14 names): 34 of 35 tests pass, F8, F9 and F11 among them, and `c_small_cases` and `e_the_limit_beside_the_estimate` of F-1680. `a_the_peak_of_a_joint_against_the_estimate` fails on Linux as before; its repair, 47a6ab0f9 of F-1680, is not in this branch.
- **Both planted faults were caught** (53025903475). With the whole way as the overhang F5 fails, and F4 and F6 with it. With the old words while the program counts F11 fails in the first turn, under 8 MB.
- **F10:** no existing test that was run fails by this item. The tests of all other names run with the joint branch.

No limit was changed. **Decision:** done on Linux.

**What the check cannot see:** it looks at the undeformed mesh. It says nothing of points that slide beyond an edge under load, of rigid targets and heat contacts, or of how wrong the pressure is.

## Amendment 2 (2026-12-31, a proposal, before any change of the code)

**The fault.** The seat of a bolt head over a clearance hole always gives the warning of D5: the hole is wider than the shank, so the inner ring of the seat hangs over it, and since the plate goes beyond the head too, no order of the surfaces cures it. A warning that comes with every bolted joint is not read any more.

**The general case.** A quarter of a head, a ring from 5 to 9 mm in cells of 0.4 by 0.7 mm of linear tetrahedra, on a plate with a hole, meshed on its own; the program of 9ede2877f:

| Hole, radius | Points of the seat beyond the plate | Of them on the outline of the seat | What it is |
| --- | --- | --- | --- |
| 5.5 mm | 34 of 187, by up to 0.50 mm | 19 of 52 | more than a whole face over the hole: geometry |
| 5.1 mm | 17 of 187, by up to 0.10 mm | 17 of 52 | a quarter of a face over the hole: most of its area lies on the plate and is lost |

Both give the same warning today. Only the second should.

**The rule.** The measure is the face and not a length, so cells that are longer one way than the other count rightly.

- **D8, geometry.** A point on the outline of the first surface that lies beyond the second, and with it the middle of each face of its own surface that it belongs to, is a real overhang: about half a face or more. It stays in the line with the counts and lengths, with the words that the edge of the other surface carries there. No warning.
- **D9, a little beside.** A point on the outline that lies beyond while the middle of one of its faces lies opposite the second surface: more than about half of that face is on the other body, and its force goes to the points beside it. This is the warning, with the number of such points, the largest distance among them and a place, and the cure: the same outline for both, or half a face of difference or more. The border is the one that the run names.
- **D10, inside the outline.** Behind a real overhang one row of points lies beyond by a part of a face. Those count for the warning only when they are at most 5 % of a face beyond, which is the border of the run (ADR 1765 D13). So the check names the points that the run names, but for those that slide.
- **D11, two numbers explained.** The line counts all points beyond the outline; the warning and the run count those that lose an area that should bear. The text for users says so. `--json` gets `a_little_beside` in `first_over_second` with the number, the largest distance and its place. The keys that are there stay.
- **D12, ties.** The same rule: a point a little beside is tied to the edge.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| F12 the head over the hole of 5.5 mm: points beyond, points a little beside, warnings; faces of 3, 4, 6 and 8 nodes | 34 and 0 for 3 nodes, by hand for the others; none | the radii of the rings | equal | exact | code verification |
| F13 the same with 5.1 mm | all 17 of the inner ring; one warning | the radii of the rings | equal | exact | code verification |
| F14 two boxes shifted by 0.2, 0.45, 0.55 and 1 cell | warning, warning, none, none | the border of half a face | met | 0.05 cells | code verification |
| F15 a row inside the outline at 3 % and at 10 % of a face beyond | warning, none | D10 | met | exact | code verification |

F8 shifts by a whole cell and expects the warning. That becomes geometry: the test, which is not in main, then asks for the line without a warning, and has a shift of 0.2 cells for the warning in check, run and report.

**What the rule gives up.** The row behind a real overhang loses up to half its area too. In the case above the rows stand 0.1 mm beyond the edge with either hole, and the points beside them carry the same part too much. For the geometry this can only be cured by a ring of nodes at the edge of the hole, so it is said in the text for users and not in a warning. Where two outlines cross, one or two points at each crossing are a little beside and give the warning; that is true, and small.

## Amendment 3 (2026-12-31, before the first run of the code of amendment 2)

The lead agreed to amendment 2, with D13. Two parts of it are made exact.

- **D9, which points of the outline are a little beside.** "The middle of one of its faces" fails where the first surface is cut by a plane of symmetry: a point on that cut behind a real overhang has one face beyond and one opposite, so every half or quarter model would warn. And the middle of a triangle lies at a third of its depth, which moves the border. So the point looked at belongs to an edge of the outline: from the middle of the edge at right angles into its face, by half the depth of the face. A point of the outline is a little beside when it lies beyond and every edge of the outline at it has the second surface opposite there. A point of the outline that is not falls under D10 like one inside.
- **D13, the line of a real overhang** also says that single pressures (for a tie, stresses) in the row at that edge are not reliable either, and that the mean and the points further in are.
- **F14** runs with faces of 3 and 4 nodes as registered. Faces of 6 and 8 nodes take 0.65 for 0.55, since between 0.5 and 0.55 cells their middle nodes lie beyond by less than 5 % and D10 warns rightly. F12 by hand: 34 points and 19 on the outline for 3 and 4 nodes, 99 and 37 for 6, 83 and 37 for 8.

**Planted fault,** a third patch: a point of the outline is a little beside whatever lies opposite its edges. F12 and F14 must fail. No limit changes.

By hand on Windows with the head of amendment 2: over the hole of 5.5 mm 34 of 187 points beyond and none a little beside, the line and no warning; over that of 5.1 mm all 17 a little beside and one warning, the same in the check and in the report. The reports of the two runs differ from those before in their warnings alone. The tests have not run yet.

## Results of amendments 2 and 3 (2026-12-31, Linux, hosted runs 53040764201 and 53044702186)

- **F1 to F9 and F11 to F15** hold (3a8005e5b, 20 names, 95 of 96 tests). The one that fails is `a_the_peak_of_a_joint_against_the_estimate`, as before; its repair is not in this branch.
- **The third planted fault** was caught: F12 and F14 fail, and F15 with them.

No limit was changed. **Decision:** done on Linux.

## Amendment 4 (2027-01-01): the planted fault of F11 is judged on Linux

On Windows F11 passes with its planted fault (hosted run 53165991510): none of the 60 turns meets the watch of the memory while the program counts. Without the watch there are no wrong words. From reading the code, not measured: on Windows a second program reads the memory, and it starts too late for so short a run. On Linux the fault was caught (53025903475).

`UBUNTU_PATCHES` of `scripts/pr_check.py` names the patch now, so that the check before a merge judges it on Linux ([ADR 1527](1527-f1418-registration-a-planted-fault-windows-cannot-judge-runs-on-ubuntu.md)). F11, its limits and the fault stay as they are. On Windows F11 therefore proves the refusal by the estimate, and not the words of the watch.
