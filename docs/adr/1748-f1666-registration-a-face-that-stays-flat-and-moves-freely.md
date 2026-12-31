# ADR 1748: F-1666 registration: a face that stays flat and moves freely along a direction

Status: **REGISTERED 2026-12-31, written before any code of F-1666 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1666-free-flat-face](briefs/f1666-free-flat-face.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 8aa4596a7, the branch of F-1656. Scope: ADR 1738.

Size (agent): done; 0; 0; 0; 200000

Read: ADR 1677, 1697, 1709 and 1737; `mpc.rs`, `preload.rs`, `contact.rs` and `contact/fields.rs` of `rcfd-fem`; `solid_case/bodies.rs`, `states_contact.rs`, `fatigue_states.rs` and `temperature.rs`.

## The problem

A slice out of a long part or a row is cut at two planes. By symmetry both stay flat, but the slice may grow along the cut's normal, by heat or by a force. Today a user can hold the face, which gives a stress that is not there, or leave it free, which lets it warp. The way round is two runs with given displacements and an interpolation to no force. A rigid set is no way round: it stops the motion within the face too.

## The table

```text
[flat_faces.cut]
set = "xmax"                    # a node set
direction = [1.0, 0.0, 0.0]     # of any length above 0
force = 0.0                     # N, the total force along the direction; default 0
```

- **D1, a table of its own** with a schema of its own, as `[temperature]` has. No stored digest of the solid settings moves.
- **D2, the equations.** With `d` the direction at length 1 and `n0` one node of the set, `d . u_n = d . u_n0` for every other node of the set. Nothing is said of the motion across `d`. `force` is a force `F d` on `n0`. Since all nodes of the set share `d . u`, its work is `F` times the shared displacement, wherever on the face it acts; so the choice of `n0` does not change the result.
- **D3, the choice of `n0`:** the first node of the set that is on no tie surface and in no other flat face, or the first node if there is none. The rows are added before those of the ties. Each row is solved for the first component of `d` with at least a tenth of the largest one.
- **D4, forces and loads.** `force` acts in every state of `[fatigue.states]` and in every stage of the contact, not while a preload is tightened. A load of `[loads]` on the same face, a surface force for example, adds to it by its share along `d`. That is the way to a different force in each state.
- **D5, held already.** If the constraints at a node of the set, with the directions of other flat faces there, already fix `d . u`, the face is not free: refused, with the node.

## Where it applies

- **D6, taken:** `[analysis] type = "static"` and `[fatigue.states]`, each also with `[temperature]`, `[bodies]`, `[ties]`, `[contacts]` and `[preloads]`; `type = "modal"` without a `force`; beside them `[linear_constraints]` and `[supports]` where these are taken today. The equations are the same linear rows that ties have.
- **D7, refused by name:** every other analysis; `[cyclic]`, `[rigid_sets]`, `[superelements]`, `[reduction]`, `[load_only]`, `[shell_sections]`, `[mode_stress]`, `[radiated_sound]` and `mesh.excluded_sets`; `force` with modes. A section of a preload through a node of the face is refused by the preload itself.
- **D8, the solver.** Where the case would take the direct solver with the envelope, it takes the supernodal one, as a case with ties does. A solver that does not go with linear equations is refused as before.

## What comes out

- **D9, the report** has `flat_faces`: per name `direction`, `nodes`, `displacement` (m, along `d`), `given_force` and `force` (N); under `[fatigue.states]` this stands in the entry of each state. With modes only `direction` and `nodes`.
- **D10, `force` is measured,** not copied: the given force plus what the solution's constraint forces do on a virtual motion. That motion is 1 along `d` at every node of the face and 0 elsewhere, and across `d` it is chosen so that the other constraints of the node do no work on it. For a face that is free it equals `given_force` to rounding. If a tie joins the face to nodes off the face in a way that this motion would open, the force cannot be separated from that of the tie, and `force` is `null`.

## Checks

New file `crates/rcfd-api/tests/solid_case_flat_face_f1666.rs`. `T` is the heating, `a` the expansion, `L` the length, `A` the area.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A a block heated evenly between a symmetry plane and the face, Poisson 0.3: the stress; the displacement `a T L`; the force | 1e-9 of `E a T`; 1e-9 relative; 1e-9 of `E a T A` | acceptance criterion | 1e-13 | 10000 | closed form |
| A2 the same with the face held by a constraint | a stress above 0.5 of `E a T` | negative control | 1 | 2 | negative control |
| B the same block with a given force, cold and hot: the stress `F/A` at every node, the displacement `F L/(E A) + a T L`, the force found | 1e-9 relative | acceptance criterion | 1e-13 | 10000 | closed form |
| C a block of two materials with different expansion, heated: the free run against the interpolation to no force between two runs with given displacements: displacement and stress at every node | 1e-9 of the largest value | acceptance criterion | 1e-12 | 1000 | code verification |
| C2 the same with an oblique direction, given by `[linear_constraints]` in the two runs, while two sides of the face are held across: also the force found | 1e-9 of the largest value; 1e-9 of the force in the held run | acceptance criterion; D10 | 1e-12 | 1000 | code verification |
| C3 the face without the table, wholly free | differs from C by more than 1 % of the largest displacement | negative control | 10 % | 10 | negative control |
| D `[fatigue.states]` with a load, heat and a given force: each state against its own static case, displacement, force found and stress | 1e-9 relative | acceptance criterion | 1e-12 | 1000 | code verification |
| E two blocks in line with a contact between them, pressed by a given force, hot: the displacement | 1e-5 relative | closed form plus the tolerance of the contact, as check B of F-1656 | 1e-7 | 100 | closed form |
| F two bars side by side, both on the face, one of them with a preload, then a given force: displacement, force in the section | 1e-6 relative | springs side by side; limits of check C of F-1656 | 1e-10 | 10000 | closed form |
| G two tied blocks side by side of different stiffness on one face, Poisson 0: the displacement under a force | 1e-9 relative | springs side by side | 1e-12 | 1000 | closed form |
| H modes with every node held across: the first frequency of a bar of one element, `omega^2 = 3 E/(rho L^2)`; then a block of several elements: the shared motion at every node of the face in each mode | 1e-9 relative; 1e-9 of the largest value | consistent mass; D2 | 1e-12 | 1000 | closed form |
| I the block on springs at the face: `F/(E A/L + k)` | 1e-9 relative | springs side by side | 1e-13 | 10000 | closed form |
| J the refusals of D5 and D7 at their keys, an unknown set, an empty direction, a force that is not finite | all | the table | all | exact | input refusal |
| K every existing test, unedited, with the digests of the schemas of the base | 0 failed | rule 3 | 0 | exact | unchanged default output |

**Planted faults,** a patch each: (1) one node is left out of the equations: C must fail. (2) the given force does not reach the states: D must fail. (3) the virtual motion of D10 is `d` alone: C2 must fail.

**Decision rule.** Done when A to K hold on every system the pull request runs on, A2 and C3 miss as stated and the three faults are caught; partial otherwise.

## Not covered

- A face that may also turn, or that stays flat without a given direction.
- A pair of cuts that move against each other, as in a periodic slice. One of the two is held here.
- Large displacements: the direction stays as given.
- The analyses and tables of D7.
- The bending moment that the flat face carries. A slice that would bend is kept straight, and the report does not give that moment.

For the lead: roadmap entries

- F-1666: the proposal is `docs/roadmap/proposals/1748-F-1666.json`, written with the code.

## Amendment 1 (2026-12-31, before any run of the checks)

Small runs of the built program with the cases of the table showed three things. No limit changes.

- **D10, across a tie.** The text lets the virtual motion be 0 off the face. A tie between meshes that do not match has nodes near the face that follow nodes on it, so `force` was `null` for two tied bodies that both end on the face, which is a common slice. The motion is now carried on to the nodes that follow. `force` is `null` only if a constraint still does work on it. A `mortar` tie of meshes that do not match does: there a node on the face follows nodes off it. The displacement is found all the same.
- **D4, the field of a heat solution.** It joins the loads when the case runs, and the stages of a contact find their loads by their place. So the given force is added after it. Check E has its heat from a heat solution and is run with and without `stages` for that reason.
- **Check H, the bar.** The mode solver wants more unknowns than modes, so the bar has two elements. With `m = omega^2 rho (L/2)^2/(6 E)` its first mode has `m = (sqrt(2) - 1)/(1 + 2 sqrt(2))`.

The two materials of check C are two bodies with a tie of matching meshes, since a box has no element sets.

## Results 1 (2026-12-31, Windows, hosted run 52871457496, 33 test files by name)

183 tests passed, 6 are ignored in the source, none failed. The three planted faults were caught.

| Check | Result |
| --- | --- |
| A to J with their limits, A2 and C3 as negative controls | hold |
| K, the existing tests of the solid case file, unedited | hold, for the 32 files named; the whole list has not run |

The log of a passed test keeps no values, so none are given here. In the run with the third fault the displacement of C2, which that fault leaves alone, was 1.0e-15 off its reference (limit 1e-9).

**Decision.** Partial: Linux and the whole list have not run. Both run in the pull request.
