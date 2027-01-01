# ADR 1800: F-1744 registration: friction on a round surface of irregular flat faces

Status: **REGISTERED 2026-12-31, before any hosted run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1744-round-surface-normals.md` ([the brief](briefs/f1744-round-surface-normals.md)). Rules: `docs/process/agent-rules.md`, version 10. Base: the branch of F-1699 ([ADR 1784](1784-f1699-registration-a-contact-node-beyond-the-outline-carries-what-lies-opposite.md)). The rings are those of ADR 1792 ([ADR 1792](1792-f1736-registration-a-press-fit-gives-the-right-pressure.md)).

Size (agent): done; 0; 0; 0; 129000

## The problem

Flat faces on a round surface lean against it, irregular ones along the axis too: by 1.6 degrees (root mean square) with 12 cells round the quarter. A ring that slides along the axis rides up on the faces that lean against its way. The pressure there grows, and its share along the axis comes on top of the friction. After 50 µm, twice the interference, the force was 25 % too high with the same 12 cells on both sides and 39 % with 10 opposite, and a push of 1.1 times the friction held.

## The way taken

- D1. For the contacts that F-1699 cuts (`sliding = "small"`, first surfaces of 3- and 4-node faces against a surface) the normal is a field without jumps. At each corner of a face of the second surface it is the normal of a quadratic surface through that node, nearest to the nodes round it (least squares, each with the weight of one over its distance). Between the corners it is interpolated with the shape functions. At an outline with fewer than 6 neighbours the next row counts too.
- D2. **An edge inside the surface stays an edge.** For the normal at a corner of a face only faces count that lean against this face by less than 30 degrees at the node in question. So the two sides of an edge have their own normals.
- D3. Where the fit does not follow from the nodes, or leans more against the mean normal than any face up to the next nodes does, the mean normal is taken: the weighted mean over the faces round the node with the weights `sin a / (|p| |q|)`, `a` the angle between the edges `p` and `q`. On a sphere it is exact.
- D4. The pressure and the friction use the same normals. The gap stays the one along the normal of the face; only its direction of change is new. With `drawn_distance = "ignore"` the distance left out stays the same.
- D5. A solve that does not meet the gap tolerance while all closed points of a contact slide says so: friction may not stop the body.
- D6. Without `sliding = "small"`, with ten-node first surfaces and against a rigid plane, cylinder or sphere nothing changes.

### Why not the mean normal alone

By hand, the geometry alone, 12 irregular cells: the faces lean along the axis by 2.9e-2, the mean normals by 3.5e-3 and the quadratic ones by 2.9e-4 (root mean square). With cells of half the size the mean gains a factor of 2, the quadratic one of 10 to 12. In the first trial the mean was used for the pressure and the faces still for the friction: 4.7 % too much after 50 µm with the same cells, 5.9 % against 10 cells, and the push of 1.1 times ended after 400 augmentations and up to 8 minutes without a reason that a user can read. The way taken gives 2.2 % and 2.7 %, as regular cells do, and refuses the push in 8 seconds.

### At a real edge

A roof with an edge inside the contact has a closed form (E1, E2 below). From 30 degrees on the normals are those of the faces and the pressure is right. A flatter edge is taken as round. Beside it the normal is then up to half of the angle off, and it comes right within one face. The pressure at the edge, by hand:

| Angle between the two faces | 5° | 10° | 20° | 29° |
| --- | --- | --- | --- | --- |
| pressure off by | 0.07 % | 0.27 % | 1.1 % | 2.3 % |

The force across the edge has the error of the angle itself, so up to 0.25 of the force of that row at 29 degrees. A flat edge that matters needs a contact of its own on each side. The other way round, a round surface with 3 cells or fewer round the quarter has 30 degrees between its faces and keeps their normals.

## Checks

New test files `crates/rcfd-api/tests/solid_case_press_fit_slide_f1744.rs` (N) and `crates/rcfd-fem/tests/sa_contact_ridge_f1744.rs` (E). Rings of ADR 1792, tetrahedra, irregular; the pairs that do not match leave out the drawn distance.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| N1 | the lean of the normals along the axis, root mean square, 12, 24 and 48 cells, also against 10, 20 and 40; each against the one before | 1e-3; 1e-4; 1e-5; 0.25 | a cylinder | 5.1e-4; 5.3e-5; 4.8e-6; 0.11 | 4.9e-4; 4.7e-5; 5.2e-6; 0.14 | code verification |
| N2 | 12 against 12, 12 against 10, 24 against 20 cells, moved by 5 and 50 µm: the force over the closed form; the part of it by faces that lean | 5 %, 5 %, 2 %; 0.5 % | closed form | 2.2 %, 2.7 %, 0.7 %; 0.01 % | 2.8 %, 2.3 %, 1.3 %; 0.49 % | code verification |
| N3 | the same pairs, pushed by 0.9 times the friction: solved; by 1.1 times: refused, with the word friction | yes | closed form | yes | none | code verification |
| E1 | a roof of 31, 45, 90 and 120 degrees between its faces inside the contact: the pressure at each node | 0.1 % | closed form | 0.005 % | 0.095 % | code verification |
| E2 | the same with 0, 5, 10, 20 and 29 degrees, a record of what D2 costs | 0.1 %; 0.2 %; 0.5 %; 2 %; 4 % | closed form | 0.003 %; 0.07 %; 0.27 %; 1.1 %; 2.3 % | 0.1 %; 0.13 %; 0.23 %; 0.9 %; 1.7 % | code verification |
| E3 | a contact that slides as a whole and does not meet its tolerance names the friction; one that does not slide does not | yes | D5 | yes | none | code verification |
| R | the tests of F-1681, F-1699 and F-1736, unedited, among them friction on regular faces | pass | D4 | pass | none | code verification |
| B | the other tests of contact, unedited | pass | D6 | pass | none | unchanged default output |

48 cells are in N1 alone: the slide itself takes 2 to 3 minutes with 24 cells already.

The push of 0.9 was not tried by hand before this text. The pair of 24 against 24 cells gave 0.6 % by hand and is left out of N2 for its time.

Planted faults, each a patch: the normals of the single faces are used (N2 must fail); the mean in place of the quadratic surface (N1 must fail); an edge is taken as round at any angle (E1 must fail).

## What else changes

The largest pressure off the outline of the rings, irregular cells, by hand, over the closed form: 1.17, 1.08 (12 and 24 cells, the same opposite), 1.30 and 1.30 (12 against 10, 24 against 20), after 1.17, 1.11, 1.37 and 1.34 with F-1699 alone. The search for the normals takes about 10 µs for each face.

Not covered: contacts without `sliding = "small"`, ten-node first surfaces, surfaces that slide along their own slope.

## Amendment 1 (2027-01-01, before any hosted result was read)

Nothing in the checks or limits changes.

**Known limit: a flat edge is taken as round.** Where faces of the second surface meet under less than 30 degrees at an edge that is meant, the normals beside it are wrong as in the table above: up to half the angle in direction, and up to 2.3 % in the pressure at the edge. The advice in `docs/solid-case-file.md`: make each side of such an edge a contact of its own.

**No warning for it yet.** The angle alone does not tell an edge from a round surface: 12 cells round the quarter have 7.5 degrees between their faces, and 6 cells have 15. A warning for surfaces with many angles between 5 and 30 degrees would come with every coarse round surface. What tells an edge is a row of angles far above those of the faces next to it. That needs its own measure and cases without an edge, so it is proposed as an item.

**Off by default.** The new normals come only with `sliding = "small"`, which is off unless a case asks for it. To see what a new default would move, one more hosted run looks at the tests of contact as F-1698 did. Its branch is never merged. It counts a test as touched when a contact of linear first faces against a surface without `sliding = "small"` has a normal that would turn by more than 1e-9, or a node whose area would change by more than 1e-9 of it (F-1699). No result of a test is changed by it.

## Results, 2027-01-01

Status: **DONE.** Code of f9de2305b; later commits change only the layout of the code, this text and the context of patches.

**Linux** (run 53060179969): all new tests and those of F-1699, F-1681 and F-1736 pass, and each of the ten planted faults is caught by a check that misses its limit.

**Windows** (run 53060211766, 73 groups of tests of the solid cases, the contact of the solver, the program and the projects): 316 tests pass, none fails, those with recorded bits among them. The values of N1, N2, E1 and E2 are the same as on Linux to the figures given.

| Check | Worst value, Linux | Limit |
| --- | --- | --- |
| N1, lean along the axis, 12; 24; 48 cells | 5.0e-4; 5.3e-5; 4.8e-6 | 1e-3; 1e-4; 1e-5 |
| N2, friction over the closed form, 12 cells; 24 | 2.7 %; 0.67 % | 5 %; 2 % |
| N2, of it by faces that lean | 7.2e-5 | 5e-3 |
| N3, a push of 0.9 holds, of 1.1 is refused with its reason | yes | yes |
| E1, a true edge of 31, 45, 90, 120 degrees | 5.3e-5 | 1e-3 |
| E2, roofs of 0; 5; 10; 20; 29 degrees | 2.5e-5; 6.9e-4; 2.7e-3; 1.1e-2; 2.3e-2 | 1e-3; 2e-3; 5e-3; 2e-2; 4e-2 |

**The tests that a new default would touch** (amendment 1; run 53067793994, 71 test files, Linux). 22 files have a contact that the new normals or the part of F-1699 would change. A test is named here when one of its contacts would change, whatever its limits would say then.

- By the normals:
  - `solid_case_contact_circle_f1681`: m1, m2, m3, w1
  - `solid_case_press_fit_f1736`: p1, p2, p3, k1, k2, w1, w2
  - `solid_case_press_fit_friction_f1736`: f1, f3
  - `sa_contact_fit_f599`: dg1 to dg7, i3pe
  - `sa_contact_hub_f604`: all three that run
  - `sa_contact_friction_f1615`: t1
  - `sa_contact_search_f601`: eq1, eq2, bt_ns
  - `sa_contact_supernodal_f615`, `sa_newton_supernodal_f618`: two each
  - `sa_contact_line_search_f684`, `sa_contact_tl_fallback_f639`, `sa_contact_unamended_f427`: one each
  - recorded bits: `sa_contact_f601_default_bits`, `sa_contact_f615_default_bits`, `sa_contact_project_f604_default_bits`, `sa_newton_f618_default_bits`
- Only by the nodes past the outline (F-1699):
  - `solid_case_contact_sliding_f1681`: u2, u3, u4, u6
  - `solid_case_contact_outline_f1699`: a1, a2, a3
  - `solid_contact_fit_f1694`: one case of the program
  - `sa_contact`, `sa_contact_faces_f601`: the test of the tangents in each
  - `sa_contact_covered_f1699`: o5

27 of the other files have no contact of linear first faces. The tests that are ignored were not looked at. In this run four files with recorded bits failed, all four on the list of tests whose bits were recorded on Windows; and one test of `solid_cost_joint_f1680`, which ADR 1779 found failing on Linux before.

So a new default would change four records of bits and most tests of a fit on a round surface. It stays off.

Size (actual): six commits of the agent; three hosted runs; not measured.

Correction to the list: of `sa_contact_supernodal_f615` one test is named, v2; a second line of its log came from a thread without a name.

## Amendment 2, 2027-01-01, after the results: a false alarm

A press fit without friction seemed to have a fault at its edges: with these normals the movements of both sides added up to 0.186 and 0.213 mm there, with an interference of 0.200 mm. The ring was loose: nothing held it along the axis, and it had moved 165 mm, of which the run had warned; held by 1 MPa it gives 0.200 mm at every height, as the normals of the faces do.

Without these normals the lean of the faces holds such a ring by chance. So a case that seemed to work can now show that a body in it is loose. This reaches users only together with F-1763 (ADR 1819), which is to end such a run with the reason.

To come before F-1744 lands, with its limits registered before its run: the movements of both sides add up to the interference at every height, the edges included, for cells that match and do not, elastic and yielding, with and without friction, and with the normals of the faces as the comparison.

## Amendment 3, 2027-01-01, before its run: the sum of the movements

New test file `crates/rcfd-api/tests/solid_case_press_fit_sum_f1744.rs`: the two rings of N2, both held at their low end only, so that the ring is not loose.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| N4 | what the bore widens and what the ring narrows, mean over each of the five rows of nodes along the fit, against the interference. Cells 12 against 12 and 12 against 10; elastic (0.025 mm), and with an outer ring that yields (0.2 mm); friction 0 and 0.2; and for 12 against 12 the normals of the single faces (`"finite"`) | 2 % | a closed contact has no gap | 0.5 % | 4 | code verification |

For cells that do not match, the normals of the faces cannot be the comparison, since only `sliding = "small"` leaves the drawn distance out. By hand, on a finer general case with the ring held, they gave 0.1995 to 0.2001 mm for 0.2 mm at all heights.

## Amendment 4, 2027-01-01, after the first run of N4, before the next one

In run 53093883737 the four elastic cases of N4 met the limit: at most 0.24 %, and 0.37 % with the normals of the faces. The first case that yields was refused, because the test gave the yield strength in the wrong table. Nothing was solved. The test now gives it under `[yielding.materials.outer]`. Limits and cases stay. By hand, a ring in a seat with a floor that yields, held by 1 MPa: 0.2001 to 0.2006 mm for 0.2 mm, with and without friction.

## Amendment 5, 2027-01-01: which cases get other numbers

The new normals have no key of their own: they come with `sliding = "small"`, for linear first faces against a surface of the mesh, and with nothing else. Neither `[yielding]` nor an interference switches them on. The main branch does not know `sliding = "small"` yet, so no case that runs there today gets other numbers. Cases run with a trial build that has the key do: the normal forces of the press fit of ADR 1814 moved by up to 5.9e-4 of the force when pressed in; the friction and single pressures move by more, as the results above say.

## Results of N4, 2027-01-01

N4 is met on Linux and Windows (runs 53093883737 and 53101506248). Largest deviation of the sum from the interference over the five heights, limit 2 %: elastic 0.17 % with cells alike, 0.23 % with cells that do not match, 0.24 % with friction; 0.37 % with the normals of the faces; where the outer ring yields, 0.25 %, and 0.27 % with friction. The edges are no worse than the middle.
