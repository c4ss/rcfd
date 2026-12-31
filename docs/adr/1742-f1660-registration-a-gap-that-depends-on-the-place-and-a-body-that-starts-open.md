# ADR 1742: F-1660 registration: a gap that depends on the place, and a body that starts without touching

Status: **REGISTERED 2026-12-31, before any code was written and before any check was run.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under [the rules](../process/agent-rules.md), version 10. Branch `f1660-contact-gap`, on `f1657-stress-error`. The scope is that of ADR 1738.

Acceptance (F-1660): "gap and interference of a contact take an expression of the coordinates or a table, also about a given axis. A constant expression gives the bits of the number. A press fit of two rings whose interference varies along the axis, once by the expression and once by moved nodes of the mesh, gives the same contact force within 0.5 percent and the same largest pressure within 2 percent. The report gives the smallest and the largest value; one larger than a registered share of the cell size is warned of. A pin with clearance in a hole, held by nothing but the contact and starting open, is brought to touch by its load on one mesh for two opposite directions, and gives the contact force and largest pressure of a mesh moved into touch by hand within 0.5 and 2 percent; what held it until then carries at most 1e-6 of the load in the result. A body whose load moves it away from every contact is refused by name. An expression that is not finite at a contact point is refused with the place. A planted fault is caught."

## The keys

```text
[contacts.fit]
surfaces = ["shaft.outside", "ring.bore"]
interference = "2e-5 [m] * (1 + 0.3 * s / 5 [mm])"   # an expression, or a length as before
axis = [0.0, 0.0, 1.0]          # optional: gives r, theta and s
axis_point = [0.0, 0.0, 0.0]    # default: the origin
# or, in the place of gap and interference:
table = "crown.csv"             # columns: one or two of the coordinates, and gap or interference

[contact_solver]
open_start = true               # default false
```

## Decisions: the gap by the place

- **D1, the expression.** The language is that of the other expressions of rcfd (`rcfd_core::expr`), with units. It knows `x`, `y`, `z`, and with `axis` also `r`, `theta` and `s`: the distance from the axis, the angle about it (rad, from -pi to pi, by the right hand, 0 towards `x`, or towards `y` when the axis is along `x`) and the length along it from `axis_point`. The value is a length. A text that reads as a length, such as `"20 um"`, stays a length. An expression may be negative at some places; a gap below 0 is an interference.
- **D2, the table.** A CSV file as in the other tables of rcfd (`rcfd_core::table`), linear between its rows. A point outside its range is refused with the place.
- **D3, where.** The value is taken at the points of the first surface in the undeformed place: at the nodes for linear cells, at the points of the face for quadratic ones, and there it is averaged with the weights that the gap itself has. When all points of a node have the same value the node has that value, so a constant gives the bits of the number.
- **D4, the report** has `given_gap` or `given_interference` for such a contact, with `smallest` and `largest` over the points. A largest size above 0.05 of the mean face size of the first surface is a warning: such a shape belongs into the mesh. The share is that of the tolerance of a tie (ADR 1677). A contact with a plain length has neither, and its report keeps its bytes.
- **D5, the library.** `ContactPair::place_gap` takes a function of the place and a text that says what it is. The text, with the content of a table, stands in the `Debug` form of the pair, from which F-1661 makes the fingerprint of the contacts. So a run is not continued with another gap.

## Decisions: a body that starts open

- **D6, a key.** Until now such a body is refused before the solve, and an existing test holds that. So the way is asked for by `open_start`. A body on no contact surface is refused as before, also with the key.
- **D7, the way.** Each body that nothing holds at the start gets a weak spring at each of its nodes, fixed to the place where the body is now. The case is solved with its whole load, the springs are fixed anew to the place reached, and so on. This is the proximal point method (Rockafellar, *SIAM J. Control Optim.* 14 (1976) 877, known to me and not read again): its rest is the solution without springs. The springs of a body together have the stiffness `F/d`, with `F` the largest load on such a body and `d` the largest of the smallest gaps, at most a quarter of a face, so one solve moves a body by about `d` and can not carry it past a surface. While a body touches nothing `d` doubles up to the quarter of a face. Once the springs carry less than a tenth of the load they get ten times softer in each solve.
- **D8, what held it carries nothing.** When the springs carry at most 1e-6 of the load and every body is held by closed contacts, constraints and ties, they are taken away and the case is solved once more from there, without them. That solve is the result. The report has `open_start`: the bodies with the distance each moved, the number of solves, `share_held` (what the springs carried of the load in the last solve that had them) and `share_held_in_result`, which is 0 because there are none.
- **D9, refused by name.** A body that touches nothing when every opposite face is out of reach or after 60 solves; its load moves it away or does not move it. A body that touches and can still move as a whole, such as a pin that nothing keeps from turning.
- **D10, not with friction or `stages`.** The result with friction depends on the path, and it is open what the path of a body is before it touches. Refused at the key.
- **D11, with a preload.** While the sections are tightened the other loads do not act. A body that is still free then stays on its springs, with the stiffness it has under its loads, and its share is not judged, since it bears no load. Under load D7 and D8 hold.
- **D12, together with F-1643 (condensed bodies) and F-1661 (states kept).** The springs are entries on the diagonal of the stiffness of the linear bodies and forces on the right side, not a contribution of their own, which F-1643 refuses. So a held solve can be condensed as any other; the stiffness changes with each softer spring and is then condensed anew, at most about ten times, and the last solve is that of the case without springs. In `contact.rs` this takes one field of a stage and two lines in the driver, and the gap by the place a few lines in `ContactSet::new`; everything else is in the new `contact/approach.rs`. Each solve ends by the tests it has today. For F-1661 the solves are a row of solves, each with its own loads, as with a preload.
- **D13.** Without the keys no bit changes.

## Checks

New test file `solid_case_contact_gap_f1660.rs` (rcfd-api), run hosted on Linux and Windows with the existing tests of contact.

The fit is that of ADR 1677: a ring pressed on a shaft, a quarter of each, radii 20, 40 and 70 mm, 5 mm long, Tet10, meshes that do not match along the axis, interference 20 um. The pin: radius 10 mm less 20 um, bore 4 mm, in a ring to 20 mm, the half with `x >= 0`, 32 cells round it, Tet10; `x = 0` and the end faces are planes of symmetry, so its load along `y` is held by the contact alone. The blocks: boxes of 0.1 x 0.1 m between two walls, `nu` = 0, with a gap to each side.

| Check | Limit | Source | Estimate | Kind |
| --- | --- | --- | --- | --- |
| G1 the fit with `interference = "2.0e-5 [m] * 1.0"` against the number: every array of the `.vtu` and the report less `given_interference` | equal bytes | acceptance | equal | exact |
| G2 the fit with an interference that grows along the axis by 30 %, by the expression against moved nodes of the shaft: force; largest pressure | 0.5 %; 2 % | acceptance | 0.1 %; 0.5 % | consistency |
| G3 the same interference by `s` about the axis and by a table against that by `z`; one that varies with `theta` against the same in `x` and `y`: displacement | 1e-9 relative | the same function | 1e-12 | exact |
| G4 the report of G2: smallest and largest value against the expression at the ends, which the points do not quite reach | between 1 and 1.3 times 20 um, and within 5 % of the ends | D4 | 1 % | consistency |
| G5 the warning: at 0.2 of the face size there, at G2 (0.007) not | as said | D4 | as said | exact |
| X1 refused at the key: not finite at a contact point, with the place; a syntax error; a value that is no length; `r` without `axis`; `gap` with `interference`; `table` with `gap`; a table without a coordinate; a point outside the table | all | acceptance, D1, D2 | all | refusal |
| O1 one block between two walls, pushed one way and the other on one mesh: contact force against the load; displacement of the pushed end against `gap + compression` | 1e-6; 1e-6 relative | closed form | 1e-9 | closed form |
| O2 two loose blocks in a row, the first pushed: force of both contacts against the load | 1e-6 | equilibrium | 1e-9 | closed form |
| O3 the pin, load up and down on one mesh, against a pin moved into touch by hand without the key: force; largest pressure | 0.5 %; 2 % | acceptance | 0.01 %; 0.5 % | consistency |
| O4 in O1 to O3: `share_held`; the reactions of the constraints against the load | 1e-6; 1e-6 | acceptance | 1e-7; 1e-9 | closed form |
| O5 a block between a held section with a preload and a wall, starting open: contact force against the load; force of the locked section against its preload | 1e-6; 1e-6 | equilibrium; the load does not pass through the section | 1e-9 | closed form |
| X2 refused by name: a block pulled away from its only wall; a block with no load; a pin that can turn; `open_start` with friction and with `stages`; a loose body on no contact | all | acceptance, D9, D10 | all | refusal |
| E1 the existing tests of bodies, preload, friction, light load and the contact of the library, unedited | 0 failed | D13 | 0 | unchanged default output |

Planted faults: MU1, the gap by the place is taken at the first point of a node instead of averaged and with the other sign; G2 must fail. MU2, the springs stay fixed to the first place; O1 must fail.

Decision: all met on Linux and Windows and both faults caught: done, once the checks of the pull request are green. Any miss: not merged as done, no limit changed.

## Not covered

- Friction and stages with a body that starts open (D10).
- A pin that only the roundness of the hole keeps from moving sideways: it is held once two or more points with different normals are closed. On a coarse mesh with one closed row of points it is refused as free to move.
- A condensed solve with springs is not tested here, since F-1643 is not in this base. The first of the two branches to be merged after the other gets that test.
- The approach is a chain of solves of the size of the case, by estimate 8 to 20 of them, since a body has to find its place. Moving the mesh by hand stays the quicker way when only one direction is needed.

## Addendum 1, 2026-12-31: results

Hosted runs of commit 6b0212f50: the new file, eight other files of solid cases and the contact and tie tests of the library. Windows 52872653742: 138 passed, 0 failed. Linux 52872650059: 134 passed, 4 failed: `sa_contact_f601_default_bits`, `sa_contact_f615_default_bits`, `sa_contact_project_f604_default_bits` (`b1_contact_default_bits`) and `sa_tie_default_bits`. Their hashes were recorded on Windows and they stand in the list of tests that do not hold on Linux (`docs/investigations/f1311-linux-gate/skip-list.tsv`, class A); the full gate leaves them out there, a selected run does not. To see that this change is not the cause, the same four ran on the base without it (baca5cd54, Linux, run 52877640676): they fail there too, and all 40 lines of hashes they print are the same.

A passing test keeps its values out of the log of a hosted run, so the values are from the same tests' code run as a program on one computer (Windows), after the registration and before the hosted runs. After that run the lines of `ContactSet::new` that add the gap by the place moved behind the initial gaps of single nodes, so that an existing planted fault still applies; no check uses both. The hosted runs are of the final code.

| Check | Value | Limit | Linux, Windows |
| --- | --- | --- | --- |
| G1 a constant expression against the number | equal bytes | equal | met |
| G2 force; largest pressure | 2.8e-5; 4.5e-4 | 5e-3; 2e-2 | met |
| G3 by `s`; by a table; by `theta` | 2.0e-14; 7.7e-14; 4.2e-14 | 1e-9 | met |
| G4 smallest and largest over 20 um | 1.017; 1.298 | 1 to 1.05; 1.235 to 1.3 | met |
| G5 the warning | at 20 %, not at G2 | as said | met |
| X1 refusals | 8 of 8 | all | met |
| O1 force; displacement, both ways | at most 7.5e-14; 3.9e-13 | 1e-6 | met |
| O2 both contacts | at most 2.2e-13 | 1e-6 | met |
| O3 force; largest pressure, up and down | at most 1.7e-13; 4.0e-3 | 5e-3; 2e-2 | met |
| O4 `share_held`; reactions | at most 1.9e-7; 1.7e-13 | 1e-6 | met |
| O5 contact force; preload | 4.3e-14; 2.2e-16 | 1e-6 | met |
| X2 refusals | 7 of 7 | all | met |
| E1 existing tests | as said above | 0 failed | met on Windows; on Linux but for the four known ones |

An approach took 5 to 8 solves with springs and one without. In X2 the body that can turn is a block held along one line and pressed with its flat end on a wall, in the place of a round pin; a block that can slide is tested besides.

Planted faults (Linux, run 52877583337): both are caught. With the wrong sign and no average the fit of G2 opens and its force is off by the whole; with the springs left at the first place O1 is refused.

Further limit, seen while writing: `F` of D7 is the largest load on a loose body, for all of them. A loose body whose own load is far smaller than that of another one moves slowly, and may be refused after 60 solves or as one that no load moves. It is refused, not given a wrong result.

Open: the other existing tests of solid cases run with the pull request.
