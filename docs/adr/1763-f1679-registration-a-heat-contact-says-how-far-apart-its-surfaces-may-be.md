# ADR 1763: F-1679 registration: a heat contact says how far apart its surfaces may be, and --check finds it

Status: **REGISTERED 2026-12-31, written before any code of F-1679 and before any run of its checks.** The tables under "The problem" were made with the built program before the change. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1679-heat-contact-check](briefs/f1679-heat-contact-check.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: d0a3b2073, the solid work together.

Size (agent): done; 0; 0; 0; 178113

Read: `tie.rs`, `conduction.rs`, `preload.rs`, `contact.rs`, `contact/approach.rs`, `contact/fields.rs` and `mpc.rs` of `rcfd-fem`; `solid_case/temperature.rs`, `bodies.rs`, `stages.rs`, `states_contact.rs`, `solver.rs` and `cost.rs` of `rcfd-api`.

## The problem

A user's case with a bolted joint and calculated heat passed `--check` and stopped in the run: a point of the first surface of a `[temperature.contacts.<name>]` lay further from the second than 0.05 of its mean face size. The message named one point and no key, and there is no key.

**The cause** is the same as for the earlier gaps of this kind: what the run asks first is asked by the solver and not when the case is built. The rest of the class was looked for with small boxes, each with one fault, in `--check` and in the run.

| What the run ends with before its first solve | `--check` before | `--check` after |
| --- | --- | --- |
| heat: a point of a contact further away than the tolerance | silent | says it, all contacts at once |
| heat: the two surfaces of a contact share a node | silent | says it |
| heat: a node with two given temperatures | silent | says it |
| heat: a part with neither a given temperature nor a film | silent | says it |
| heat: an element with two conductivities, or none; beams and shells | silent | says it |
| an element with two materials, or none | silent (a contact surface without one was said) | says it |
| ties: linear equations that close a chain | silent | says it |
| the same on the model with its sections cut, while they are tightened or locked | silent | says it |
| values that are not finite, wrong counts, unknown sets and names | says it | same |
| ties: a node too far away, one on both surfaces | says it | same |
| contact: penalty, gap, mixed faces, distorted faces | says it | same |
| a set prescribed twice with different values | says it with a contact | also without |
| preload: no cut, two pieces, two sections that meet, a held or tied node on it | says it | same |
| a body that nothing holds, also while the sections are tightened | says it | same |
| stages, state paths, `open_start` with friction | says it | same |
| a reference or a uniform temperature outside a table | says it | same |

**What only the run can find,** and why:

- A temperature of the heat solution outside a table: it is known when the heat is solved, and looked at inside the cells.
- A file of `--continue-from` that belongs to another case: the option is of the run.
- A body that `condense` cannot hold by its contact nodes: found in the elimination; the run says so and goes on without.
- An `open_start` whose load moves a body away from every contact, and a contact that does not settle, also one that has the surfaces of a tie: these come from solves.
- Files that cannot be written.

**Points that lie apart on purpose.** The heat is integrated over the faces of the first surface; each of their points takes the nearest point of the second. A second surface may therefore be larger: what the first does not cover passes no heat. A first surface that goes beyond the second is refused at the points outside. No key leaves them out. A larger `tolerance` is not that: it joins such a point with the nearest edge of the second surface, and heat passes there that does not in reality. The ways are to name the smaller surface first, or a surface set of the part that lies opposite.

## Design

- **D1, the key.** `tolerance` of `[temperature.contacts.<name>]`, a length above 0. Absent: 0.05 of the mean face size of the second surface, as today. The search of the nearest point is the same; its buckets are at least as wide as the tolerance.
- **D2, one text.** The library gives for each contact the number of its points, how many are too far, the worst distance and its place, the tolerance, and whether that was given. The sentence is made once and names the key. The distance of a far point is the true one to the nearest face.
- **D3, the same questions when the case is built.** The preparation of the heat, the materials of the elements, and the prescribed values and linear equations of every model that the run will solve are asked for by the functions that the solves call first. So `--check`, the tools and the run say the same, and an invalid case ends with exit 3 and not after minutes. All faulty contacts are said together, and faults of heat, materials and equations together.
- **D4, for which cases.** Those with `[ties]`, `[contacts]`, `[preloads]` or `[temperature]`. Others keep their way.
- **D5.** The models and the solves do not change: a case that ran gives the same files.

## Checks

New files `crates/rcfd-fem/tests/conduction_apart_f1679.rs` and `crates/rcfd-api/tests/solid_case_check_f1679.rs`.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A two slabs with a gap of a known width and a resistance, the tolerance above it: the heat and the two wall temperatures against the series of three resistances (the gap has no own conductivity) | 1e-9 relative | closed form, exact in these cells | 1e-13 | 1e4 | code verification |
| B the same with the tolerance just below and just above the gap (1 part in 1e6) | refused; taken | D1 | met | exact | input refusal |
| C the message: number of points, worst distance, its place, tolerance, its source and the key, for a gap that opens like a wedge; the worst distance against the wedge | 1e-9 relative | geometry | 1e-13 | 1e4 | code verification |
| D two contacts with a fault each, and a node with two temperatures beside an element with two materials: every one is said by `--check` | all | D3 | all | exact | input refusal |
| E every row "says it" of the table that was silent, in static, states and preload where they apply: `--check` refuses, and the run says the same first message | equal | D3 | equal | exact | code verification |
| F a second surface larger than the first is taken, with the heat of A; the first larger is refused | 1e-9; refused | the text above | met | 1e4 | code verification |
| G a default tolerance and the same number written out: the same result file | bit for bit | D1, D5 | equal | exact | unchanged default output |
| H every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

**Planted faults,** two patches: the tolerance of the key is not handed on (A or B must fail); the equations of the cut model are not asked when the case is built (E must fail).

**Decision rule.** Done when A to H hold on every system the pull request runs on and both faults are caught; partial otherwise.

## Not covered

- The second list above.
- A key that leaves points out.
- Other analyses than static ones and states, which do not take these tables.

For the lead: roadmap entries

- F-1679: the proposal is `docs/roadmap/proposals/1763-F-1679.json`, written with the code.

## Addendum 1, 2026-12-31: a check of edges that miss each other

Written before a run of it. The limits above stay.

- **Check I.** Two flat faces that touch, of ten-node cells of two sizes, the upper face 6 mm shorter than the lower one. The check refuses at the key of the contact and the run says the same; the message names the worst point, which lies beyond the edge, and its distance, which is that to the edge within 1e-11 m (geometry). With `tolerance` 0.1 % below that distance it is refused, 0.1 % above it is taken and the run solves it. Kind: input refusal. In `solid_case_check_f1679.rs`.

## Addendum 2, 2026-12-31: check A missed by the fault of its own mesh

- Hosted runs 52967810603 and 52967814610 (Windows, Linux; commit 3225b9218) missed A: the closed form gave the second slab its full thickness, though it is thinner by the gap. Corrected.
- Runs 52980876543 and 52980881265 (commit 70f38f803) missed A again, by 1.325e-6 of the heat on both systems, limit 1e-9. The two slabs had 4 and 3 cells across the joint. The rule of points on the first surface does not integrate the shape functions of the second one exactly there, so the second slab is loaded a little unevenly and the series of three resistances is not exact. That is the reading of the code; the next run judges it. A and B now have 3 cells on both sides. **The limit stays.** F keeps cells that do not match, with a second slab of one temperature, where the series is exact.

## Addendum 3, 2026-12-31: check I missed by a fault of the program

- Runs 52988961746 and 52988965387 (Windows, Linux; commit 1ae54b81e): A to H held, and check A with it. I missed on both: the worst point, 5.788e-3 m straight from the edge, was said to be 6.202e-3 m away.
- **The cause.** For a point beyond a face the search took the closest point of the unbounded surface and set its face coordinates back to the edge. That is a point of the edge, though not the nearest one, unless the edges are square to each other in the coordinates and in space. The search was so since F-1575. It gave too large a distance, never too small a one: a contact could be refused that is within its tolerance, and a point beyond the edge exchanged its heat with a place of the edge a little aside.
- **D6, the repair.** A point whose closest point lies outside the face takes the nearest point of the edges, each found on its own, curved ones too. A closest point inside a face is taken as before, with the same bits; so a contact in which every point has one keeps its result. A contact with points beyond the edge within the tolerance changes a little.
- **Check J,** written before a run of it: the point rule of a small face beyond the slanted edge of a larger one, eight-node cells with a straight edge and twenty-node cells with an edge like a parabola; the worst distance against that to the curve, found in the test by a search of its own. Limit 1e-9 relative (estimate 1e-14, code verification). In `conduction_apart_f1679.rs`. The limits of I stay. A third planted fault, `conduction_apart_f1679.edge.mutation.patch`, puts the old distance back; J must fail.
- **Not changed:** ties and sectors that do not match use the same clamped point for a node beyond the edge of the other surface. Their results would change, so that is left and told.
