# ADR 1690: F-1605 registration: reports over a part of the volume

Status: **REGISTERED 2026-12-27, written before any code of F-1605 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1605-reports-over-a-part-of-the-volume.md](briefs/f1605-reports-over-a-part-of-the-volume.md) (`docs/adr/briefs/f1605-reports-over-a-part-of-the-volume.md`). Rules: `docs/process/agent-rules.md`, version 10. Base: branch `engine-port-reports` after amendment 1 of [ADR 1624](1624-f1499-registration-port-flow-reports-in-the-case-file-on-any-mesh.md).

Size (agent): done; 0; 0; 0; 400000

## Acceptance

A report of the case gives the volume mean of a stored field, its mass weighted mean, or the angular momentum over a box, a cylinder or a cell zone, on a mesh of any source, during the run and at its end; a stop condition can watch it; a region without a cell is refused before the run; a case without the new keys keeps text, hash and bits; a planted fault is caught.

## What was read

`eval_report` and the monitors of `sim.rs`: every report is evaluated after every iteration or step on the current mesh, stored as a series, and drawn from there. `[convergence.<n>]` takes the name of any report as `monitor`, with the types `change`, `window_range`, `below` and `above`; nothing has to be added for it. `integrals.rs`: means are plain sums over the cells in their order. `decomp.rs`: the section `decomposition` partitions for inspection only, "the solver itself runs in one process". `rcfd-dist` evaluates no reports of a case. `surfaces.rs`: cuts of the mesh give surfaces, not volumes.

## Design

**D1. One optional table** `[reports.<n>.region]`, absent from a case that does not write it:

| Key | Shape | Meaning |
|---|---|---|
| `shape` | | `box`, `cylinder` or `zone`; must be named |
| `box_min`, `box_max` | box | two corners [m], sides along the axes |
| `start`, `end`, `radius` | cylinder | the two end points of its axis and its radius [m]; the ends are flat |
| `zone` | zone | name of a cell zone |

**D2. Three types take it**: `volume_average` (exists; without the table it is computed as before), `mass_average` (new, `sum m_c f_c / sum m_c`, with or without the table), `angular_momentum` (amendment 1, section D3, of ADR 1624). On another type the table is an error. The name `mass_weighted_average` is taken: it is the mean over a patch weighted by the flux.

**D3. A cell on the edge counts with the part of its volume that lies in the region.** The value is the one stored for the cell; no gradient is used. Two choices were weighed, for a mesh of spacing `h` and a region of length `l` across the edge, for a field with slope `g`:

- *Centre inside.* The volume of the region is wrong by up to `h/2` at each side, so the mean of a linear field is wrong by up to about `g h / 2` when cells are lost at one side only. First order. On a coarse mesh, or a moving one, the number jumps whenever a centre crosses the edge, and a stop condition would see the jump.
- *Cut part.* The volume is exact for a box. A cut cell stands for its part with the value at its own centre instead of that of the part. With a share `s` of the cell inside, the offset is `(1 - s) h / 2`, and the error at that side is `g s (1 - s) h^2 / 2 <= g h^2 / 8` per unit of area. So the mean is wrong by at most `g h^2 / (4 l)`, both sides together, on a mesh of boxes: second order, as the stored values are. The number moves without jumps as the mesh moves.

For 4 cells across the region the bounds are 12 % and 1.6 % of the change of the field over the region. The cut part is taken. It costs a test of the points of every cell at each evaluation, and the cutting of the cells at the edge.

The cut: a cell is divided into tetrahedra from its centre over the centre of each face to its edges, which is the division that gives the mesh its cell volumes, and they are clipped by the planes of the region. The side of the cylinder is a prism of 64 sides with the area of the circle. Its cross-section is then exact in area and centre, and its second moment about the axis is too large by `x^4 / 180` with `x = 2 pi / 64`, that is 5.2e-7. A cell that has less than 1e-12 of its volume in the region is not in it. A cell zone is made of whole cells.

**D4. A moving mesh.** A box and a cylinder stand still in space. The share of each cell is computed anew at every evaluation from the current points, so cells enter and leave. A zone moves with its cells. If at some time no cell is left in the region, the report is an error at that time, as for every report that cannot be evaluated, and the run goes on.

**D5. Refused before the run, at the path of the key**: `shape` not named; a key that the shape needs and that is not set, or one that it does not use; corners not in order; a radius that is not positive; ends that coincide; the table on another type; a zone that the mesh lacks; a region with no cell of the start mesh, with the extent of the mesh in the message; for `mass_average` and `angular_momentum` cells of a solid in the region and a multiphase run, by the rule in section D4 of ADR 1624. `angular_momentum` on a rotationally periodic sector keeps the rule of ADR 1624 on the axis.

**D6. Parts and threads.** The sum is made by one thread over the cells in their order, whatever the number of threads and whatever `decomposition` says, so the report has the same bits for the same solution. The library gives the sums (`sum V f`, `sum V`, `L`, `I`) and not only the quotients, so a program that holds the mesh in parts adds the parts; that is checked to rounding.

**D7.** A turned mesh (`mesh.transform`) does not turn the region. The warning MT101 names a box or a cylinder as it names a probe point.

## Checks

L: `crates/rcfd-post/tests/region_f1605.rs`. A: `crates/rcfd-api/tests/region_reports_f1605.rs`. Mesh H: boxes. Mesh W: H with its points shifted, so faces are not flat. Mesh T: H with every box divided into six tetrahedra. All of them fill the same block.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| V1 | L: volume of a box that cuts cells, on H, W and T, against its closed form; and of a box that reaches out of the mesh, against the common part | relative `<= 1e-12` | [tolerances.md](../process/tolerances.md): two routes, only rounding between them (D3: the tetrahedra fill the mesh) | 1e-15 | 1000 | code verification |
| V2 | L: volume of a slanted cylinder inside H, W and T against `pi R^2 l` | `<= 1e-12` | as V1 | 1e-14 | 100 | code verification |
| V3 | L: a box and its complement, two boxes that share a side, add up to the whole on H, W and T | `<= 1e-12` | as V1 | 1e-15 | 1000 | code verification |
| V4 | L: mean of `f = 1 + 2x - y + 0.5z` over a box that cuts H against the value at its centre | `<= sum over the axes of abs(g) h^2 / (4 l)` | the bound of D3 | a third of it | 3 | solution verification |
| V5 | L: the same with the rule "centre inside", computed in the test: negative control | error above the bound of V4 | D3 | 4 times | 4 | solution verification |
| V6 | L: rigid rotation at 3 rad/s about a slanted axis, cylinder region about another line: `L / I = 3` on H, W and T | `<= 1e-12` | exact for the discrete sums | 1e-15 | 1000 | code verification |
| V7 | L: `L` of the rigid rotation over a cylinder of radius R about the axis, density 1.2, against `rho w pi R^4 l / 2`, for `R / h` = 4 and 8 | relative `<= 2 h^2 / R^2` | the bound of D3 with the offset of a cell cut across its diagonal, `2R (2 h^2) / 8` per unit of area, over `R^4 pi / 2`; the inside of the cells adds `h^2 / (3 R^2)` with the other sign | 0.3 of it | 3 | solution verification |
| V8 | L: the cells split into 5 parts by `partition`, the sums of the parts added, against the sums of the whole: volume, mean, mass mean, `L`, `I` | `<= 1e-12` | as V1 | 1e-15 | 1000 | code verification |
| V9 | L: with the points of H moved through a fixed box, the volume is that of the common part and changes without jumps; when the mesh has left it, no cell is in it | `<= 1e-12`; error | as V1; D4 | 1e-15 | 1000 | code verification |
| A1 | A: constant-density run on the mesh file P of ADR 1624: `volume_average` of `p`, `mass_average` of `speed` and `angular_momentum` over a box, against sums that the test makes from the overlaps of boxes; over a zone against sums over its cells | `<= 1e-12` | as V1 | 1e-15 | 1000 | code verification |
| A2 | A: density-based run on P: `mass_average` of `T`, over a box and over all cells, against the test's own sums with the cell densities, and it differs from the volume mean | `<= 1e-12`; `> 1e-9` | as V1 | 1e-15; 1e-4 | 1000 | code verification |
| A3 | A: a moving mesh: at every step the report over a fixed box equals the test's sum from the current points; the set of cells at the end is not that of the start | `<= 1e-12`; exact | as V1 | 1e-15 | 1000 | code verification |
| A4 | A: `[convergence.settled]` with `type = "change"` on an `angular_momentum` over a region ends the run before its limit, names the condition, and holds on the stored series and not one sample before | exact | the acceptance | as stated | exact | code verification |
| A5 | A: `decomposition` with 4 parts, and thread pools of 1 and 3 threads: the reports of the same start state have the same bits | equal | D6 | equal | exact | code verification |
| E1 | A: every refusal of D5 names its path, and each case without the fault is accepted | exact | D5 | as stated | exact | code verification |
| K1 | A: a report without the table has no `region` in its data; the existing tests, goldens and hashes pass unedited | exact | rule 3 | equal | exact | unchanged default output |

**Mutations**, committed: a cut cell counts as a whole one (V1 must fail); the region is ignored by the reports (A1 must fail).

**Decision rule.** Done if every row holds and the mutations are caught. A miss is reported and the item is partial.

**Not covered.** Minimum, maximum, integral and deviation over a region; species and passive scalars; more than one shape in a region; a region that moves. The bound of V4 is for a mesh of boxes; on another mesh the order is the same and the constant is not shown. Whether the field itself is right on a coarse mesh is no question of the report. The time of the evaluation is not measured.

## Addendum 1: state at the opening of the pull request (2026-12-27), without results

The code (`crates/rcfd-post/src/region.rs`, `crates/rcfd-api/src/region_report.rs`), both tests, one mutation patch for each and the section "Reports over a part of the volume" of `docs/case-schema.md` stand. **No check of the table has run yet**: the pull request makes the first run. On the machine: clippy with warnings as errors on all targets of `rcfd-post` and `rcfd-api`, `cargo check --tests` of the crates that use them, `rustfmt --check`, `git apply --check` of the patches.

No existing test, golden or patch is edited. The Studio inventory gets rows for the new keys and one value of the report types (additive, approved in advance).

For A5 the test starts itself as a program of its own with `RAYON_NUM_THREADS` 1 and 3, because `rcfd-api` does not depend on the thread library.

Size (agent), actual so far: open until the run; 0; 0; 0; about 420000.

## For the lead: roadmap entry

It holds only if the checks of the pull request are green. Status: done. Text: `docs/roadmap/proposals/1690-F-1605.json`.

## Amendment 1 (2026-12-27), registered before the code it asks for: the cells of a report are kept

Written by Claude Opus 5.6 (`claude-opus-5-6`) after the lead's reading of the pull request. No check of this record had a known result when this was written.

**What changes.** D3 and D4 compute the share of every cell at every evaluation, also on a mesh that stands still. Now each report keeps its list of cells with their volumes and makes it again only when the mesh is another one.

**The sign of change** is one that the code has already. The mesh of a run is never changed in place: it is shared (`Arc<Mesh>`), and a step of a moving mesh, a refinement, a remeshing and a restart each put a new object in its place. A report keeps a weak reference to the mesh its list was made on and compares the addresses. While the reference lives, no other mesh can get that address, and a mesh that is referred to so cannot be changed in place. No points are compared.

Each report has a list of its own, so two regions cannot be mixed. The list has the same bits as one made anew, and D6 holds as before.

**New checks.** Limits of the others stay.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A6 | A: a moving mesh, read after every step: the report over a box and one over a cylinder have the bits of the value from a list that the test makes anew on the current mesh, and the list of the start gives another value at the end | equal; relative difference `> 1e-6` | rule 3; the negative control by its size | equal; 0.1 | exact; 1e5 | code verification |
| A7 | A: four reports of one field over four regions (two boxes, a cylinder, a zone), read after each of 5 iterations, in the order of the case and backwards: the bits of lists made anew; the four values differ | equal; relative difference `> 1e-9` | rule 3 | equal; 1e-2 | exact; 1e6 | code verification |
| A8 | unit test in `region_report.rs`: on the same mesh the second list is the same object; on another mesh with as many cells, and back on the first, the list is made again; a copy of the report shares it | exact | this amendment | as stated | exact | code verification |

**Mutation**, committed beside the others: the list is never made again; A6 must fail.

## Addendum 2: state after amendment 1 (2026-12-27), without results

The kept cells, the rows A6 to A8 and the mutation patch `region_reports_f1605.kept.mutation.patch` stand. **No check of either table has run yet.**
