# ADR 1846: F-1790 registration: a cut-out follows several states of the finished run

Status: **REGISTERED 2027-01-01, written before the code and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1790-cut-out-states.md` ([the brief](briefs/f1790-cut-out-states.md)). Rules: [agent-rules.md](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 10. Base: e389157cd, the branch of F-1772 (ADR 1828), since `[cut_out]` is not on the main branch.

Size (agent): done; 0; 0; 0; 400000

## What is there

- `[cut_out]` (ADR 1741, ADR 1828) reads one `.vtu` and prescribes its `displacement` on the cut faces. It is refused with every `[fatigue]` table, and with friction in the piece.
- `[fatigue.states]` (ADR 1709, ADR 1737) solves several states, with contact each from the start or, with friction, `"separate"` or in a `"cycle"`, and judges the fatigue of all pairs. Its `.vtu` has `displacement_<state>` for each state.
- The contact solve takes its own prescribed values at the end of each stage and goes in a straight line from those at its start. Nothing in the solver has to change for that.

## Decisions

**D1, the setting.**

```toml
[fatigue.states]
pressed = []
loaded = ["pressure"]

[cut_out]
surfaces = ["cut"]

[cut_out.states.pressed]
result = "whole.vtu"               # default: cut_out.result
field = "displacement_pressed"     # default: "displacement"

[cut_out.states.loaded]
result = "whole.vtu"
field = "displacement_loaded"
```

One run of the whole model with states serves them all, and so do several runs. A table for each state, so that a field of the temperature can be added later. Without the table every case keeps its bits and its refusals, except that the refusal of `[fatigue.states]` names the table as the way out.

**D2, all or none.** With `[cut_out]` and `[fatigue.states]` every state needs its entry; a missing or an unknown one is refused with the names. The table without `[fatigue.states]` is refused. `cut_out.result` is then required only where an entry has no `result`. `[damage]` and `[preloads]` stay refused.

**D3, each file is looked up once.** The bodies, distances and limits of ADR 1741 and ADR 1828 hold for each file. Files may have different meshes.

**D4, temperature.** One field for all states, as `[fatigue.states]` has it without `[damage]`. It is that of the first state in the order of names. A file whose temperature at the nodes of the piece differs from it by more than 1e-6 of the largest is refused: the heat strain of that state would be wrong, and nobody would see it. A later item can give each state its own.

**D5, the solve.** Each state has its loads and its prescribed values. Without contact the factor is kept for all states as today. With contact and no friction each state is solved on its own, from the bodies without load.

**D6, the report.** `cut_out.states.<name>` has for each state the file, the field and the entry `surfaces` of today (force, `stress_difference`, largest difference). A state above the 10 % of ADR 1741 gives the warning of today with its name.

**D7, the case of the finished run** (`cut_out.case`) may have `[fatigue.states]`.

**D8, friction, only after the measurement M below.** With `[cut_out.states]` the way is given, so friction in the piece can be allowed with `state_path` as today. A single field stays refused: one end state does not say how the contact slid. If `case` is given and a contact of it has no friction where the piece has, the report warns. If M shows that friction in the piece changes the largest stress on the fillet, or the difference between two states there, by less than 2 %, it is not built, and the record says why.

## Checks of part 1, without friction

New file `solid_case_cut_out_states_f1790.rs` in `rcfd-api`, with the general meshes of ADR 1828: the fit of shaft and ring, and the corner of its amendment 3. Two states: pressed, and pressed with a pressure in the bore.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A a piece without contact: each state against the static run of `[cut_out]` with that file, displacement over the largest | 1e-9 | tolerance table, same discrete problem by two routes | 1e-14 | 1e5 | code verification |
| B the same with contact and press fit, no friction | 1e-9 | as A | 1e-13 | 1e4 | code verification |
| C one file with two fields against two files with one each: displacement and safety factor | equal bits | D1 | equal | exact | code verification |
| D the piece with equal cells against the whole model in each state: displacement over the largest; safety factor at the nodes more than two cells from the cut | 1e-6 | tolerance table, same discrete problem; the contact solve ends at 1e-8 or so | 1e-9 | 1e3 | code verification |
| E every refusal of D1, D2 and D4, and of friction with a single field | as said | D1, D2, D4, D8 | as said | exact | code verification |
| F existing tests of `[cut_out]` and of `[fatigue.states]`, unedited | 0 failed | D1 | 0 | exact | unchanged default output |

Planted fault, committed as a patch: every state takes the field of the first. A must fail.

## The measurement M, before part 2

The corner with press fit, coefficient of friction 0.15. States in a cycle: pressed, loaded (pressure in the bore), pressed again under another name. Whole model coarse, piece fine, cut 4 fillet radii away. Written down for each state, and for the difference loaded less pressed: the largest von Mises stress of the outer part on the fillet, the largest contact slip, the grip (normal force).

| Whole model | Piece | What it shows |
| --- | --- | --- |
| without friction | without | part 1 |
| with | with | part 2 |
| with | without | whether friction is needed in the piece |
| without | with | how wrong cut faces from another mechanics are |

The reference is the whole model with the cells of the piece and with friction. No limit: this is a measurement. One more row has a state half way between pressed and loaded.

## Checks of part 2, if it is built

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| G piece with equal cells and friction against the whole model with friction, one load step for each state: displacement in each state over the largest | 1e-5 | tolerance table, same discrete problem by two routes; `repeat_tolerance` 1e-6 in both | 1e-7 | 1e2 | code verification |
| H the same with 8 load steps: the whole model goes its own way between the states, the piece in a straight line. Error at the fillet with a state half way against the error without | not larger | point 5 of the brief | half | 2 | solution verification |
| I the warning of D8 with and without friction in `case` | there; not there | D8 | as said | exact | code verification |

Planted fault for part 2: the cut faces of the last state are kept for all. G must fail.

## Decision rule

**done** when A to F hold in a hosted run, M is written down, D8 is decided by it and the checks of what is built hold, all planted faults caught. **partial** when part 1 alone stands. A miss of A, B, C or F: not merged.

## Not covered

- A temperature for each state.
- `[yielding]` over several states of the finished run.
- How the contact of the whole model moves between two states, except by more states.

## For the lead: roadmap entries

> F-1790 is not in the roadmap yet. Title: "`[cut_out]` follows several states of the finished run". Status after this registration: in progress. Depends on F-1772.

## Amendment 1, 2027-01-01: two points found while reading the code; before any code and any run

No limit is changed. First, `[fatigue.states]` refuses two states with the same loads, since they would be one state. In a piece they can differ by the cut faces alone, for example when the pressure acts outside of it. With `[cut_out.states]` the same loads are allowed. Second, the file of each state is checked against the project folder by the tools as `cut_out.result` is. Check E covers both; the second by a new test beside `cut_out_sandbox_f1659`.

## Amendment 2, 2027-01-01: a contact that the cut goes through, in states; before any run

The rule of ADR 1828, amendment 6, holds for each state by itself, with friction too: a condition of linear cells that the cut gives for the greater part is left out in every state where it misses the tolerance. A node can so bear in one state and not in another. It lies on the cut, where no stress is to be read. No limit changes.

## Amendment 3, 2027-01-01: friction in the piece is part of the item; before any run

The users need it: on a round part with a press fit, friction changes the swing of the stress at a detail by a large part. So D8 is decided without the 2 % rule, parts 1 and 2 are one item, and M only says how much each of its four combinations is off. Limits of A to I do not change. The base is now F-1772 with request D of the solid line, for the friction of ADR 1800.

**D9, stages.** A loading in order is `[fatigue.states]` with `state_path = "cycle"`: each state follows the one before with the friction it left, `temperature` is on or off by its name in the state, and the run ends when the cycle repeats. A run with `[contact_solver] stages` writes only its end, so it can not be the source, and no second way to write stages is made.

**D10, friction at the cut.** A condition that the cut gives for the greater part (ADR 1828, D11) bears no friction either: there a slip is given as the gap is, and would pull at the free nodes beside it. In a case with friction such a condition is left out whenever it bears, also when its gap is within the tolerance. What is lost is a force below the penalty times the tolerance.

**D11, the way on the cut** between two states is a straight line in `steps` equal steps, in the first pass from no displacement.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| J the fit with bricks of ADR 1828 amendment 6 (4 and 6 rows, and turned; `small`), friction 0.1, a cycle of four states: fitted, hot, loaded, unloaded; cut displacements from a whole model with 6 facets and 2 rows per 10 mm, against the whole model with the cells of the piece. In each state, deep in the piece: pressure by row; largest von Mises by row | 10 %; 10 % | P2 without friction has 5 %, and the slip adds to it | 4 % | 2.5 | solution verification |
| J2 the same rows, the swing of the von Mises stress loaded less unloaded, over the largest swing | 10 % | as J | 4 % | 2.5 | solution verification |
| J3 the conditions left out are named in every state, and no point left out has friction | there | D10 | as said | exact | code verification |

The heat of J is one temperature for all, 80 K above the reference, with different expansion of the two bodies. Third planted fault: conditions within the tolerance keep their friction. What it changes is not known yet, so it is made only if a run shows a difference above the limit of a check; otherwise the record says that the rule is not proven by a fault.

## Amendment 4, 2027-01-01: the warning at the cut, in states; before any run

The warning of ADR 1828, D14, holds for each state by itself: the report names the state, and `pressure_at_cut` stands in the contact of that state. Check J4: in the runs of J no state has it (limit none; the cut row bears next to nothing where its conditions are left out).

## Amendment 5, 2027-01-01: other cases for G, H, I and M; before any result of a check

The first hosted run was stopped after 90 minutes inside its first step, and its output was not read. The cases were then tried on a desktop, which should have come first. Three of them can not serve:

- The whole model of G, ten-node tetrahedra with friction 0.15, does not repeat to 1e-5: after 40 passes a state still changes by 1.4e-4 of the largest difference, and the run ends with an error. With bricks it repeats in 2 passes.
- M has a state again with the same loads, which a case without friction refuses.
- The fine whole model of M, ten-node tetrahedra, did not end in 25 minutes.

**What changes is the cases and not the limits.** All contacts are `small`, as ADR 1828, amendment 10, found necessary.

- **G and I** go through two states, pressed and loaded, each on its own (`state_path = "separate"`); the limit of 1e-5 stays. **G2** has the same in a cycle of three states with the default `repeat_tolerance` of 1e-3. Limit 1 % of the largest displacement; source: the states of both runs change by up to 1e-3 from pass to pass; estimate 0.2 %; margin 5, so wide since nobody has run it; kind code verification.
- **M and H** are of bricks, 10 on the fillet in the piece and 1 in the coarse whole model, and without friction they leave the state again out. M stays a measurement, and H keeps its limit.
- **J** stays as it is. Its finished run repeats after 2 passes.

## Amendment 6, 2027-01-01: where the cut goes through a round contact; after runs by hand, before the hosted run

All cases were run by hand on a desktop with the program of the branch. **D with the fit, and G and G2, can not hold in the form registered, and the friction is not the cause.** The piece of the round fit with equal tetrahedra is off by this, over the largest displacement:

| Cells | no friction: pressed, loaded | friction 0.15: pressed, loaded |
| --- | --- | --- |
| ten-node tetrahedra | 3.3e-3, 9.8e-4 | 3.4e-3, 1.8e-3 |
| four-node tetrahedra | 1.6e-3, 1.6e-3 | 1.3e-3, 5.1e-4 |

It is the same with either surface first, with and without `[cut_out.bodies]`, and with both kinds of sliding, but for four-node tetrahedra with the default sliding, which range from 1.7e-5 to 0.10. The cause is that of check N4 of ADR 1828: on the cut a node takes its gap from the faces on both sides in the whole model, and from one side in the piece. On a round contact in facets the two differ. So this is not the same discrete problem, which was the source of the limits.

**What changes is the cases and not the limits.** The cut of the brick slice of M goes through flat parts of the contact, where both sides agree:

| Check | Limit | By hand |
| --- | --- | --- |
| D2, in place of the fit in D: the slice without friction, two states | 1e-6, as D | 1.4e-7 with a contact tolerance of 1e-11 m; 6.1e-6 with 1e-9 m, which is the tolerance itself over the displacement |
| G the slice with friction 0.15, two states each on its own, one load step | 1e-5, as before | 1.0e-12 |
| G2 the same in a cycle of three states | 1e-5 in place of 1 %, now that the whole model repeats | 2.7e-12 |

D keeps the ring without contact. The round fits stay in the files as known misses against 1e-6 and 1e-5, so that their values are told. The round fit in a cycle (3.4e-3) holds the 1 % that G2 had, and not 1e-5.

These limits were set after the values of the last column were known. Their source is the one of the registration, and only the case is another.

**Found on the way: more than one load step with `"separate"`.** With 2, 8 and 32 steps the loaded state of G is off by 2.5, 3.8 and 4.1 %, and with one step by 1e-12. On its way from the bodies without load the whole model moves the cut by no straight line, and the friction keeps what the way was (D11). In a cycle that repeats the states were exact with 1 and with 8 steps. So the docs say to use a cycle, as a part in service needs anyway.

## Results by hand, 2027-01-01 (Windows, a desktop)

**J, J2, J3, J4 hold.** In all four pieces and all four states, 3 cells and more from the cut: pressure by row at most 0.36 % off (limit 10 %), von Mises at most 0.36 % of the largest, its swing 0.01 %. Between 1 and 6 conditions are left out, no state has the warning at the cut, and the finished runs repeat after 2 passes.

**M, the largest stress at the fillet, against the fine whole model with friction** (pressed 121.1, loaded 130.2, swing 16.2 MPa):

| Finished run | Piece | pressed | loaded | swing |
| --- | --- | --- | --- | --- |
| fine whole model without friction, no piece | | -15.6 % | +7.4 % | +135 % |
| coarse, without | without | -34.9 % | -15.1 % | +99 % |
| coarse, with | without | -32.1 % | -18.8 % | +47 % |
| coarse, without | with | -29.1 % | -22.9 % | +20 % |
| coarse, with | with | -24.9 % | -23.6 % | -17 % |
| fine, with | with | 0.0 % | 0.0 % | 0.0 % |

The fine whole model without friction has more than twice the swing, so a life from it is far off. **None of the pieces of the coarse run is accurate, the one with friction in both runs included.** Its -17 % is no sign of a good swing: both of its stresses are 24 % low, and the swing is the difference of the two. The coarse run has one flat face where the piece has ten, and the piece can not repair a finished run that is too coarse at the cut. The warning there is the sign: each of these pieces says that the stress at the cut differs by 12 to 81 %, by state and face, and the pieces of the fine run say nothing. **H holds:** a state half way changes nothing here (-24.9, -23.6 and -17 % with and without it), and nothing with equal cells.

**Where the error of the round fits is** (amendment 6, equal cells, ten-node tetrahedra, pressed): 2.3e-3 to 3.4e-3 of the largest displacement in the two rows of cells next to the cut, and 3e-4 to 7e-4 from three cells on. The docs say so.

**Decision: partial.** D with the fit, G and G2 as registered were missed (G2 by its later limit). The lead accepted amendment 6 on these terms on 2027-01-01. The hosted run of the tests is still to come.

## Amendment 8, 2027-01-01: the piece says when its friction is not that of the finished run; before its run

Amendment 7 stands in the branch that joins this item with F-1812. Until now only one direction of D8 was said: friction in the piece and none in the finished run. A piece without friction of a finished run with it was off without a word.

**D13.** With `cut_out.case` the piece warns for each contact whose coefficient of friction is not that of the contact of the same name in the finished run, with both numbers. Where the finished run has no contact of that name, it warns for a contact without friction when all contacts there have friction; the other direction stays as in D8. This holds for a cut-out with one field too. The values do not change. Without `case` the friction of the finished run is not known, and nothing is said of it.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| O the fit with friction 0.15 in the finished run and 0.15, 0.1 and 0 in the piece: none, one and one warning with both numbers; without `case` none | met | D13 | met | exact | code verification |

## Results, 2027-01-01: the hosted runs

Run 53186203611 on Linux. Clippy is clean, the older tests near this pass unedited, and the three planted faults are caught.

| Check | Limit | Hosted | Result |
| --- | --- | --- | --- |
| G, G2, D2 the slice of bricks, its cut through flat contact | 1e-5, 1e-5, 1e-6 | 1.2e-12, 3.8e-13, 2.7e-7 | met |
| J pressure, von Mises and swing, three cells and more from the cut | 10 % | 0.35 %, 0.30 %, 0.01 % | met |
| D the fit without friction, ten-node tetrahedra | 1e-6 | 2.8e-4 at `high`, where the test ends | missed, as known by hand |
| G the fit with friction 0.15, ten-node tetrahedra | 1e-5 | 3.4e-3 | missed, as known by hand |
| E the files of the states stay in the sandbox | met | failed | the case of the test had no `[fatigue.states]`, so it was refused before the files were read |

The test of D stops at the first state above the limit, `high`. By hand `low` is off by 3.0e-3, which is the number to keep in mind.

**E.** The test is repaired and not the program.

**M in the hosted run,** against the fine whole model with friction. Here the stress is taken at the nodes on the fillet (pressed 144.9, loaded 152.7, swing 16.5 MPa); by hand it was taken in the middle of the cells (121.1, 130.2, 16.2). So the two tables differ, and neither is wrong:

| Finished run | Piece | pressed | loaded | swing |
| --- | --- | --- | --- | --- |
| fine whole model without friction, no piece | | -15.4 % | +6.4 % | +146 % |
| coarse, without | without | -33.6 % | -14.0 % | +115 % |
| coarse, with | without | -30.5 % | -17.4 % | +57 % |
| coarse, without | with | -27.3 % | -21.7 % | +49 % |
| coarse, with | with | -23.4 % | -22.3 % | -15.6 % |
| fine, with | with | 0.0 % | 0.0 % | 0.0 % |

Both tables say the same: no piece of the coarse run is accurate, and a model without friction has more than twice the swing.

**Run 53192505684 on Linux,** on a branch that joins this item with F-1812 and others: E holds with the repaired case, O holds, and so do the older cut-out tests (F-1659) and those of F-1772. N of amendment 7 holds there too; it comes into this item when F-1812 is joined. Clippy failed in that branch for an unused import that the joining had left, which is not in this item.

M was not run a second time. On Windows the cases were run by hand, and the tests were not run.

**Decision: partial.** D with the fit, G with the fit and G2 as registered are missed, by the values above. Everything else holds on Linux.

Size, actual: partial; 0; 0; 0; about 1300.
