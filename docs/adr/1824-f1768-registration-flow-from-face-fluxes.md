# ADR 1824: F-1768 registration: the flow through each cut of a duct from the solver's face fluxes

Status: **REGISTERED 2027-01-01, written before the code and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1768-flow-from-face-fluxes.md` ([the brief](briefs/f1768-flow-from-face-fluxes.md)). Rules: [agent-rules.md](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 10. Base: 9900b228d of the main branch.

Size (agent): done; 0; 0; 0; 200000

## What is there

`rcfd post --along` (F-1733, ADR 1789) sums the velocity of the cells over each cut. That sum is not the flow the solver balanced: the solver balances the fluxes through the faces. So the flow differs from cut to cut by a few tenths of a percent also in a run that has settled, and the spread says more about the cut than about the run.

`restart.rcfd`, which `rcfd run` writes beside `solution.vtu` at its end, holds the mesh and the volume flux `phi` through every face, positive from the owner out. Steady `simple` and `simplec` runs and transient `piso` and `pimple` runs of constant density write it. Runs of a gas with variable density, the coupled and the compressible solver and runs with a dynamic mesh write none.

## One closed set of faces for a cut

The plane goes through cells. In each cell `c` it separates a part before it and a part behind it. What flows through the piece of plane in `c` flows out through the faces of the part behind the plane as well, since a cell keeps nothing. With the flux spread evenly over each face this gives

`q(c) = sum over the faces f of c of share(f) * out(f, c)`

where `share(f)` is the part of the area of `f` that lies after the plane and `out(f, c)` is the flux out of `c`. This needs the cell centre before the plane; for a centre after it the same sum is taken over the other parts, with the flux inwards. Both give the same number but for the cell's own imbalance.

The flow of the cut is the sum of `q(c)` over the cells that the counted pieces of the section cut.

- **It is closed.** A face inside the duct that the plane crosses has two cells, and both are cut. Its two shares add to the whole flux when the centres lie on either side, and cancel when they lie on the same side. So each inner face counts whole or not at all, and the faces that count form one staircase from wall to wall along the plane. No area goes in but that of outer faces.
- **It belongs to the counted pieces.** Another leg of the duct that the same plane meets has other cells. A face between a counted cell and one of another piece is not crossed by the plane, and counts for the counted cell only.
- **At the ends of the mesh** the plane may cross outer faces with flow. Their share by area counts, as for a plane that runs out of the mesh.
- **A plane that lies in faces**, as on a mesh of boxes. Points nearer to the plane than 1e-10 of the mesh's size count as lying after it, and the cells across a face in the plane are added. Each such face then counts once.

## Decisions

**D1, the answer.** Each cut with a value gets `face_flow` (kg/s, along the line) beside `mass_flow`. The run gets `face_flow` with `file`, `used: true`, `mean`, `min`, `max` and `spread`. `mass_flow`, `out`, `back`, `p_total`, `flow` and all notes stay as they are. `p_total` is still weighted with the velocity of the cells, because the face fluxes say nothing about where in the cut the flow is.

**D2, which was used.** `used: true` says that the face fluxes were. When the file lies there but is not used, `face_flow` is `used: false` with `why`, and the cuts have no such field. Without the file nothing is added, and the documentation says what that means. This cannot be said in the answer itself, which must keep every byte.

**D3, when the file counts.** It must be readable, hold a mesh with as many cells, the same cell centres (to 1e-9 of the mesh's size) and one flux for each face, and its velocity must be that of the solution in every cell (to 1e-9 of the largest). A file of another state, left by another run or by a periodic save, is so found out. The density must be constant. With `[mesh.sliding]` it is not used: the flux there may be counted relative to the moving mesh.

**D4, the forms.** JSON as in D1. CSV: the columns `face_flow` and, with `--against`, `against_face_flow` after the last one, each only where a run has it. Text: one more column `by faces` and one line with the spread. The same holds for `sample_field` and `rcfd project sample`.

**D5, place of the code.** A new module of `rcfd-post`; `cuts` keeps its form.

## Checks

New files `face_flow_f1768.rs` in `rcfd-post` and in `rcfd-cli`. "Random fluxes" are sums of random numbers on the edges round each face, so that each cell is balanced but neighbouring faces differ without order; edges on the outside carry only the uniform flow.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A uniform velocity on boxes, warped boxes, tetrahedra and polyhedra; planes square, oblique, through grid faces, and out of the open ends: flow against `rho U . A` of the cut | 1e-9 relative | tolerance table, closed form exact for the discrete problem | 1e-12 | 1e3 | code verification |
| B random fluxes as large as the uniform one on the same meshes, planes inside the duct: the same flow through each | 1e-9 relative | the same row | 1e-12 | 1e3 | code verification |
| C two legs side by side with different flows against each other, and a duct with a bar in it: each leg has its own flow, both sides of the bar count | 1e-9 relative | the same row | 1e-12 | 1e3 | code verification |
| D a laminar flow over a step that the program solves: `face_flow` of every cut against the flux through the inlet patch in the file | 1e-6 relative | the same row; each cell balanced to the solver's tolerance | 1e-8 | 1e2 | code verification |
| E the run of D with and without the file: JSON without the new fields, CSV without the last column, and the answer without the file against one made from the solution alone | equal | brief, point 4 | equal | exact | unchanged default output |
| F a file of another state, of another mesh, cut off in the middle, and a case with a sliding mesh: `used: false` with the reason, all else as without the file | equal | D3 | equal | exact | code verification |
| G existing tests of F-1733 and of the sections, unedited | 0 failed | brief, point 4 | 0 | exact | unchanged default output |

Planted fault, committed as a patch: the cells whose centre lies after the plane are left out. A must fail.

## Decision rule

**done** when A to G hold in a hosted run and the planted fault is caught; **partial** otherwise.

## Not covered

- A cell that the plane cuts in two pieces of which one only is counted: the whole cell counts.
- Gas with variable density, for which no restart file is written.
- Flow with and against the line apart (`out`, `back`) from the face fluxes: a staircase crosses the plane's own flow back and forth.

## For the lead: roadmap entries

> F-1768 is not in the roadmap yet. Title: "`rcfd post --along`: the flow through each cut from the solver's face fluxes". Status after this registration: in progress.

## Addendum, 2027-01-01: the first hosted run

Run 53123473888 on ubuntu-24.04, of 6a9a4b767: clippy clean; A, B and C (3 tests) passed, D and E (1 test) passed, the existing tests of G (F-1733 in three crates, F-1740, the command line, the tool lists, the readings and the documentation pages) passed unedited. The values themselves are not in the log of a test that passes.

F failed by a fault of the test: its case with a sliding interface was not a valid case, so it was refused before any file was looked at. The four parts of F before it, a file of another state, of another mesh, cut off in the middle and with a flux missing, held. The test now has a valid case with a sliding interface. No limit changed, and no code of the program.

D4 says "the columns `face_flow` and `against_face_flow` after the last one": they are two columns at most, in this order.

The corrected F and the planted fault are for the checks of the pull request.

> F-1768: status done by ADR 1824, provided that the checks of its pull request, which run the corrected F and the planted fault, are green. `rcfd post --along` gives the flow through each cut from the solver's face fluxes, where `restart.rcfd` belongs to the solution.

Size, actual: done; 0; 0; 0; about 250.
