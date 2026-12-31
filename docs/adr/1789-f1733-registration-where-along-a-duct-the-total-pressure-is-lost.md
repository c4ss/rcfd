# ADR 1789: F-1733 registration: where along a duct the total pressure is lost

Status: **REGISTERED 2026-12-31, written before any code of F-1733 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1733-total-pressure-along-a-line.md` ([the brief](briefs/f1733-total-pressure-along-a-line.md)). Rules: [agent-rules.md](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 10. Base: b4656dda6 of the main branch.

Size (agent): done; 0; 0; 1; 250000

## What is missing

A user wants to see where in a bent duct the total pressure is lost, from a run that has ended. Today that needs a script of their own. It weights with the speed in slabs along x, and such a slab does not lie across a duct that bends.

What is there already:

| Piece | What it does | What it lacks here |
|---|---|---|
| `sample_field` and `rcfd project sample` with `line: {from, to, n, mean: "plane"}` (ADR 1682 D5) | on a straight line, sections of the connected part, with flow out and back and a mass weighted mean | a line that bends, total pressure, reconstruction, another run |
| `rcfd_post::section` | the connected part of a plane cut that is nearest to a place | says nothing when the place is not on that part |
| `postprocessing.derived = ["total_pressure"]` | `p_total` for each cell | must be in the case before the run |
| `rcfd post derive --kind slice` | a picture | numbers |
| `solution.vtu` | every run writes it, with `U`, `p` and for a gas `T` | rcfd has no reader for it |

## Decisions

**D1, the form.** No new tool and no new command.

- `sample_field` and `rcfd project sample`: `line: {points: [[x, y, z], ...], n, mean: "flow", against: <run>}` with the field `p_total`. The run need not store that field.
- `rcfd post <results folder> --along <JSON or file>`, for a folder without a project, with `--cuts n`, `--against <folder>`, `--case <file>`, `--against-case <file>`, `--format text|json|csv`, `--json` for `--format json`, and `--out`. Without `--along` the command stays as it is.
- The description of the tool is not changed here: the list is near its limit and has a golden record. The addendum gives the words that would be added and their size.

**D2, the line.** Through the points goes a smooth curve: on each piece a cubic, with a direction at each inner point from its two chords, each weighted with the length of the other. At equal steps on a circle that is the tangent. At the ends the direction is that of the first chord, mirrored from the next point's. Two points, or points on a straight line, give the straight line. The cuts stand at equal steps along the length of the curve, square to it. `n` is 2 to 50, 20 when it is left out. The first and last cut lie 1e-6 of the length inside the ends, since a plane on the end face of a mesh has no cell on one side.

**D3, the duct.** Of a plane's cut only the connected part that holds the place on the line counts; `parts` says how many there are. When the place lies on none of them, by more than 1e-6 of the size of the mesh, the cut has no values and says why. The nearest part is not taken: it can be another duct.

**D4, ducts that join.** Where two ducts are one space, the cut goes through both, as one part, and its flow is that of both. Before the join each has its own cuts, so the flow steps there. That step is no error, and the spread of the flow counts it. The answer gives the area of each cut, which steps too. Whoever wants the spread of one branch ends the line before the join.

**D5, the weight.** `q = rho u . n dA`, with its sign, `n` along the line. `p_total` of a cut is `sum(q p_total) / sum(q)`. Given are `mass_flow` (net), `out`, `back` and `back_share`, the smaller of the two over the larger. The mean is null when the net flow is below 1e-12 of `out + back`. A `back_share` above 1 percent gives a note: the mean then stands for less than the whole exchange. If the net flow runs against the line, a note says so.

**D6, the measure of error.** `flow`: mean, least, greatest, and `spread`, the greatest less the least over the size of the mean. The velocity is that of the cells, not the solver's face flows, which the file does not have. So the spread holds the error of the cut as well as that of the run. For a run in time a note says that the flow may differ from cut to cut.

**D7, total pressure** by the density setting of the case the run was made with:

| Setting | Static pressure | Total pressure |
|---|---|---|
| constant density | `rho p`, `rho` = `physics.rho` | `p + rho u^2 / 2` |
| `fluid.density = "ideal_gas"` | `p_abs` | `p (1 + (gamma - 1)/2 M^2)^(gamma/(gamma - 1))`, `M^2 = u^2 / (gamma R T)`, density `p / (R T)`, or the stored `rho` |
| `solver.algorithm = "compressible"` | `p` | the same, with `compressible.gamma` and `compressible.gas_constant` |

These are the formulas of `derived.rs`. Refused with a sentence: `real_gas`, a multiphase run, a run in a rotating frame (its velocity is relative), an overset mesh (its cells lie over each other), a folder whose case is not known, and a file that lacks a field that is needed. With gravity in the case a note says that `p_total` changes with height too.

**D8, where the numbers come from.** `output/solution.vtu` of the run, its last state; the case is the run's own snapshot with its settings, or `--case`. A reader for the volume files that rcfd writes is added to `rcfd-io`. `snapshot`, `step`, `time` and `history` do not go with `mean: "flow"`.

**D9, two runs.** Both are cut at the same places of the same line. Given for each cut: `p_total`, `lost` (the first cut's less this one's) and both as this run less the other. The meshes may differ. Two runs with different density settings are compared all the same, and a note says so.

**D10, cell values or reconstruction.** Both are built. On the cases A and B, on hexahedra, tetrahedra and polyhedra, the errors of flow and total pressure are compared at the finer mesh. Linear reconstruction (least squares gradients of `u`, `p`, `T`, three points for each triangle) becomes the way when the largest of its errors is no greater than the largest of the cell values. The other way is not offered to users.

## Checks

New files `duct_line_f1733.rs` in `rcfd-post` (A to G), `vtu_volume_f1733.rs` in `rcfd-io` (H), `duct_line_f1733.rs` in `rcfd-cli` (I, J, N) and in `rcfd-mcp` (K, L, M). In A to F the fields are formulas at the cell centres. The walls are 32 cells apart, 16 for the coarser mesh. The height of a channel is `H`, its mean speed `U`.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A1 straight channel, parabola, pressure falling evenly: flow through each of 10 cuts against `U H`, on hexahedra, tetrahedra, polyhedra | 1e-3 relative | tolerance table, closed form of the continuum | 5e-4 (`h^2 / 2H^2`) | 2 | code verification |
| A2 the same: total pressure against `p + 27/35 rho U^2` | 1e-3 of the fall over the channel, taken as `20 rho U^2 / 2` | the same row | 1e-4 | 10 | code verification |
| A3 order of A1 from 16 to 32 cells, hexahedra | 1.5 or more | tolerance table, observed order | 2 | 0.5 | solution verification |
| B1 bend of 90 degrees, radius 1 to 2, `u = C/r`, line of 5 points on the middle radius: flow against `C ln 2` for unit width | 1e-3 relative | closed form of the continuum | 8e-4 | 1.2 | code verification |
| B2 the same: total pressure `P0 - k angle` | 1e-3 of the fall over the bend, taken as `2 rho (C/r1)^2` | the same | 5e-4 | 2 | code verification |
| C bend of 270 degrees: a cut meets the duct twice; `parts` 2, the flow of B1 and its sign | as B1 | the same | 8e-4 | 1.2 | code verification |
| D two ducts with a wall between them that ends half way, speed 1 everywhere: flow of one duct before, of both and the wall's gap after | 1e-9 relative | tolerance table, closed form exact for the discrete problem | 1e-13 | 1e4 | code verification |
| E speed from `-U/4` to `3U/4` across: `out`, `back`, `back_share` 1/9, the note | 1e-3 of `out` | closed form | 3e-4 | 3 | code verification |
| F gas in the bend of B with one total pressure and temperature, Mach 0.6 at the inner wall: `p_total` | 1e-3 relative | closed form of the continuum | 2e-4 | 5 | code verification |
| G the place off the mesh, a plane with no cells, a wrong line: no value and a sentence | each | D3 | each | exact | code verification |
| H the file of a mesh of each kind read back: points and fields equal, volumes and face areas | equal; 1e-12 relative | tolerance table, two routes | 1e-15 | 1e3 | code verification |
| I a laminar channel solved by rcfd, 40 x 16 cells, developed inlet: spread of the flow; loss between two cuts against `12 mu U L / H^2` | 1e-3; 1 percent | closed form; the error `1/(2 n^2)` = 2e-3 of the mesh and as much of the cut | 1e-4; 4e-3 | 2.5 | solution verification |
| J two runs, different meshes and known falls: the difference of `lost` | 1e-3 of the fall | as A2 | 1e-4 | 10 | code verification |
| K `sample_field` and `rcfd project sample` give the numbers of `rcfd post --along` | equal | D1 | equal | exact | code verification |
| L each refusal of D7 and D8 | each | D7 | each | exact | code verification |
| M the list of tools and every existing test, unedited | equal; 0 failed | rule 3 | 0 | exact | unchanged default output |
| N a sudden enlargement solved by rcfd: loss, against Borda and Carnot's `rho (U1 - U2)^2 / 2` | none, a report | the formula holds for even, turbulent flow | - | - | solution verification |

Planted fault, committed as a patch: all cuts take the direction of the first one, the mistake of slabs along x. B1 must fail.

A mesh of tetrahedra may miss A1: the estimate is that of hexahedra. A miss is reported with its number and the limit stays.

## Decision rule

**done** when A to M hold in a hosted run and the planted fault is caught; **partial** otherwise.

## Not covered

- A Studio screen for the row of cuts.
- A thin wall between two ducts whose two sides have the same points: in the file they are one face, so both ducts are one part.
- A mesh whose parts meet without common points, as at a sliding interface: a cut that crosses it may be taken as two parts.
- Snapshots in time, the solver's own face flows, and the turbulent energy, which is not in `p_total`.

## Open questions for the maintainer

1. Shall the description of `sample_field` name `mean: "flow"`? (a) Yes, with the words of the addendum and the golden record of the list; (b) no, only the documentation has it. Recommended: (a) when the size of the list allows it.

## Addendum 1: results (2026-12-31)

**partial**, by the rule above: A1 misses its limit on tetrahedra and polyhedra. Everything else holds. Hosted run 53028506818 (Linux, 17 test files by name, 0 failed) at 5aafc0d23. The rest of the suite has not been run.

| Check | Limit | Measured | Met |
|---|---|---|---|
| A1 flow, hexahedra | 1e-3 | 4.9e-4 | yes |
| A1 flow, tetrahedra / polyhedra | 1e-3 | 1.16e-3 / 1.13e-3 | **no** |
| A2 total pressure, hexahedra / tetrahedra / polyhedra | 1e-3 | 5.0e-5 / 1.2e-4 / 1.2e-4 | yes |
| A3 order | 1.5 | 2.00 | yes |
| B1 flow in the bend, the three kinds | 1e-3 | 2.9e-4 / 4.0e-5 / 3.6e-5 | yes |
| B2 total pressure in the bend | 1e-3 | 5.1e-5 / 2.9e-5 / 3.5e-5 | yes |
| C to H | as registered | hold | yes |
| I spread of the flow | 1e-3 | 5.0e-5 | yes |
| I loss, 2.2371 Pa against 2.2500 | 1 percent | 0.58 percent | yes |
| J, K, L | as registered | hold | yes |
| M list of tools; existing tests | equal; 0 failed | unchanged; the 13 neighbours that were run pass | as far as run |
| N sudden enlargement, a report | none | lost 0.838 Pa; less 0.567 of friction in the straight parts leaves 0.271; Borda and Carnot 0.156; spread of the flow 0.16 percent; largest `back_share` 0.06 | - |

The miss is an ignored test, `a1_flow_on_tetrahedra_and_polyhedra_known_miss`; the ordinary test holds the two kinds to 2e-3.

**N** is laminar with a parabola at both ends, for which the formula of even speeds does not hold; nothing is claimed from it.

**D10.** Linear reconstruction is used: its largest error over A and B is 1.16e-3, that of cell values 2.84e-3. Cell values are better in some cases, for example the flow of A on tetrahedra with 3.6e-4.

**What changed on the way.** The registration left open which cells the least squares go over. Three forms were run, all on A and B with the limits as they stand:

1. `cell_gradients` of `surfaces.rs`, over the cells across the faces: errors of 1e9 on tetrahedra. Where a tetrahedron's neighbours lie in one plane with it, the fit has no answer, and the check for that looks at the axes only.
2. All cells that share a point: A1 on hexahedra rose to 1.76e-3; tetrahedra 9.8e-4, polyhedra 1.13e-3.
3. The cells across the faces, and all that share a point where those are spread in some direction less than a tenth of the most. This is what is used. The second form was not kept, although tetrahedra pass with it: hexahedra then miss, and polyhedra miss with both.

Only `duct_line.rs` has the new fit. `cell_gradients` is unchanged and still has the fault for its other callers, see the follow-up.

The reader does not use `Mesh::from_cell_faces`. That guesses the outside of a cell from its shape and refuses the polyhedra of H, which are not all convex. The file gives each face as seen from outside, so nothing need be guessed.

**One addition.** A line from end to end of a duct is a little oblique to the end face as a rule, and its last cut then runs out of the mesh. In a trial it had half the area and flow, and the spread was 40 percent. When the first or last cut has at least 2 percent less area and less flow than its neighbour, a note now says so, and the documentation says to let the line end a little inside.

**Planted fault.** All cuts with the direction of the first: B1 fails with 0.59, and so do C and the comparison of D10. F does not see it, since its total pressure is the same everywhere.

**Time.** 1 million hexahedra on a busy desktop: about 10 s to read the file and 2.7 s for each cut.

Size, actual: partial; 0; 0; 1; about 300000.

## For the lead: roadmap entries

> F-1733 is not in the roadmap yet. Title: "Where along a duct the total pressure is lost". Status: partial.

> Note: ADR 1789, 2026-12-31, partial: `rcfd post <folder> --along <points>`, and `sample_field` and `rcfd project sample` with `line: {points, n, mean: "flow", against}`, cut a finished run square to a smooth line and give for each cut the total pressure weighted with the mass flow, what is lost since the first cut, the flow and how much flows back, and the difference to another run. Constant density and ideal gas by the run's own case; other settings are refused. On closed forms the flow is within 1e-3 on hexahedra; in a straight channel with 32 cells across it misses with 1.2e-3 on tetrahedra and polyhedra. Run 53028506818.

> Gap: the flow of A1 on tetrahedra and polyhedra, 1.16e-3 and 1.13e-3 against 1e-3.

> Follow-up: `rcfd_post::surfaces::cell_gradients` gives values without bound beside tetrahedra whose neighbours lie in one plane with them. Acceptance: the fit of a linear field is exact to 1e-9 in every cell of a tetrahedral box, and results on meshes without such cells keep every bit.

> Follow-up: a Studio screen for the row of cuts: the line drawn in the scene, the curve of `lost` and of the flow, and two runs together.

## The words for the tool's description

The list has 98,908 bytes of 99,200 now. These 171 bytes fit; they need the golden record of the list:

` line {points, n, mean: \"flow\", against: run} with field p_total: where along a duct total pressure is lost, on cuts square to a smooth line, with the flow through each.`

## Addendum 2: is this free of the fault of `cell_gradients`? (2026-12-31)

The lead asked. `duct_line.rs` does not call `cell_gradients`; it has a fit of its own.

- The fault itself, a division by a determinant that is zero but for rounding, cannot occur. The spread of the cells is measured along its own main directions, not along the axes, and a direction with less than 1e-6 of the largest spread gets no slope.
- The cells across the faces are used only when their least spread is a tenth of the largest or more. Otherwise all cells that share a point are taken.
- On the tetrahedra and polyhedra of A, B, E and F, corners and edges of the duct included, the errors are those of addendum 1.
- One gap stays. If the cells that share a point are themselves nearly in one plane, with a spread between 1e-6 and a tenth, the slope in that direction is still taken, and an error in the values can grow by up to the inverse root of the spread, 1000 at the worst. No mesh of the checks has such a cell. F-1740 (ADR 1796) takes this up with the shared function.

## Addendum 3: amendment, a solid part inside the duct, and where a duct parts (registered 2026-12-31, before its code and its runs)

A user's line ran along the axis of a duct with a stem in it. Those cuts got no value, and the line had to be set aside by hand. The lead asked for the gas round the solid part. With the line set aside the spread of the flow was several times that on the axis, most where the duct parts into two. The lead asked why.

**D11, the point in a solid part.** It replaces the last two sentences of D3 where gas lies round the point.

1. *Which pieces are one duct.* Take a ball about the point, with twice the distance to the farthest corner of the nearest piece as its radius. A piece of the cut belongs to the nearest one when the cells of the ball join the two both before and after the plane: the gas parts at the solid and meets again. All such pieces are taken together. This holds for a point in the gas as well, so a line beside a bar right across the duct gives the same cut as a line through the bar.
2. *When a point in no cell has a value.* When it lies within the smallest convex outline round the pieces taken: seen from the point, no gap between directions to the gas is wider than 180 degrees. One degree more is allowed, for a line on the mirror plane of half a duct.
3. *Otherwise* there is no value, as before: a point beside the duct, and a point in a wall between two ducts that do not meet on both sides near by.

The lead proposed the nearest piece within half the width of the duct. The rule here gives values in the same cases inside a duct, whatever the thickness of the solid part. It keeps a line that leaves the duct, or lies between two ducts, from getting the flow of one of them. A point inside the outline is at most 0.58 of its width from the gas.

**D12, what is said.** Each cut has `away`, the distance from the point to the gas (0 in the gas), and `taken`, how many of the `parts` are in it. A note says in how many cuts the line runs through a solid part and names the largest distance. Another says in how many cuts several pieces were taken together.

**D13, where a duct parts.** A piece of a plane cut ends at walls all round. In a flow without sources the flow through it is therefore that of one branch or of all together, never a part of a branch, however the plane is tilted or the line set aside. A difference well below one branch can have two causes only: a small piece that a solid part cuts off and that is left out, which D11 repairs; or the values in the cells, which are least sure where the flow changes most, as at the nose between two branches. U shows which size the second has. Two notes:

- when the flow of two neighbouring cuts differs by 10 percent or more: between which places, that a branch joins or leaves there, and that the spread counts this step;
- when there is no such step, the spread is above 0.2 percent, and the cut farthest from the mean flow has an area 10 percent off that of a neighbour: at which place, that the duct widens, narrows or parts there, and that the values are least sure there.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| O1 ring between radius 0.4 and 1, laminar profile, line on the axis: flow, hexahedra with 32 cells across | 1e-3 relative | tolerance table, closed form of the continuum | 7e-4 | 1.4 | code verification |
| O2 the same: total pressure | 1e-3 of the fall, `20 rho U^2 / 2` | the same row | 1e-4 | 10 | code verification |
| O3 the three kinds of cells: line on the axis against a line in the gas: area, flow, total pressure; `away` 0.4 | 1e-9 relative; 0.4 to 1e-3 | tolerance table, closed form exact for the discrete problem | 1e-13 | 1e4 | code verification |
| P half of that ring, line on the mirror plane against a line in the gas | as O3 | the same | 1e-13 | 1e4 | code verification |
| Q channel with a bar right across, speed 1 before and after and 4/3 beside it: flow of each cut, `taken` 2 at the bar; line through the bar and line beside it | 1e-9 relative | the same | 1e-13 | 1e4 | code verification |
| R no value: 0.02 of the width beside the duct; in a plate much longer than the duct is wide; the wall of D and the line of G | each | D11 | each | exact | code verification |
| S `rcfd post --along` says `away`, `taken` and both notes, in text, JSON and CSV | each | D12 | each | exact | code verification |
| T every test of F-1733 so far, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |
| U channel that parts into two at a blunt wall, potential flow without sources, 32 and 64 cells across; lines straight, set aside and oblique, 25 cuts each: flow of each cut against that of one branch or of both, whichever is nearer | 1 percent | acceptance: D13, one branch is 50 percent | 0.3 percent | 3 | code verification |
| U2 the largest error of U from 32 to 64 cells | falls | D13: an error of the values | half | - | solution verification |
| V the two notes of D13, and neither in a channel without branches | each | D13 | each | exact | code verification |

## Addendum 4: results of the amendment (2026-12-31)

O to V hold with the limits of addendum 3; the status of F-1733 stays **partial** because of A1. The numbers below are of the same functions run on a Windows desktop; the number of the hosted run is in the text of the pull request.

| Check | Limit | Measured | Met |
|---|---|---|---|
| O1 ring, flow | 1e-3 | 5.7e-4 | yes |
| O2 ring, total pressure | 1e-3 | 4.9e-5 | yes |
| O3, P line on the axis or on the mirror plane against a line in the gas, three kinds of cells | 1e-9 | within it | yes |
| Q bar right across | 1e-9 | within it | yes, after the change below |
| R, S, T, V | each | hold | yes |
| U channel that parts, 32 cells across: straight, set aside, a little oblique, oblique | 1 percent | 0.16, 0.16, 0.09, 0.05 percent | yes |
| U2 the largest error, 32 to 64 cells | falls | 1.63e-3 to 1.51e-3 | yes, barely |

**One change of D11 after the first run.** The ball had twice the distance from the point to the farthest corner of the nearest piece as its radius. For a line at a fifth of the height that is too short to reach round the bar, so Q failed there: the same bar gave one answer from the axis and another from beside it. The radius is now twice the diagonal of the box round the nearest piece, wherever the point lies in it. No limit was changed.

**Why the flow is less sure where a duct parts.** In U the velocity has no source in any cell, so all that is left is the error of the values between the cells. The largest is at the blunt nose between the branches in the two lines that are straight, and it is the same for the line set aside as for the straight one. It hardly falls with the mesh, since the flow has a sharp corner there. So a cut does not lose a part of a branch, and an oblique cut is no worse. A line set aside can still have a larger spread for the other reason of D13: beside a solid part the plane can have a small piece on its far side, which was left out before and is counted now. Which of the two it was in the user's run has not been looked at. In a run there is also the error of the solution, which U does not have.

The planted fault still fits the code; only the lines round it have changed.
