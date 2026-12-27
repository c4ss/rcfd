# ADR 1673: F-1509 registration: a run changes to another mesh on the way

Status: **REGISTERED 2026-12-27, before any code of F-1509 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/mesh-swaps.md` ([the brief](briefs/mesh-swaps.md)). Rules: `docs/process/agent-rules.md`, version 10. It builds on [ADR 1663](1663-f1504-registration-the-variable-density-solver-on-a-mesh-that-stretches.md), [ADR 0213](0213-f257-registration-prism-layering-and-incompressible-layering.md) and [ADR 0215](0215-f247-registration-local-remeshing-on-unstructured-tetrahedral-meshes.md). The formulas are derived here; no other source was used.

Size (agent): partial; 1; 3; 0; 450000

## In short

- At given times a run leaves its mesh for another one from a file. Each new cell takes from each old cell what lies in their common volume.
- Two solvers first: the incompressible `piso`/`pimple` and the variable-density solver with an ideal gas. Laminar, implicit Euler.
- A closing gap is a change to a mesh in which the gap is gone. The case must say so; otherwise missing space is an error.

## Three pull requests

| Part | Content | Waits for |
|---|---|---|
| A1 | the overlap, the carried state, the flux, `replace_mesh` of the variable-density solver, all in the library | F-1504 in main |
| A2 | the list of meshes in the case, the motion after a change, the oscillating cylinder | A1, and F-1554, which changes the same lines of `dynmesh.rs` |
| B | the gap that closes and opens | A2 |

The lead asked for the change of mesh first and the gap second. A is cut once more because A2 cannot be written before F-1554 is in main.

## Overlap (A1)

**Cells.** A cell whose faces are flat and which is convex is cut as it is. Any other cell is divided into tetrahedra about its centre and the middle of its faces. Two neighbours divide their common face in the same way, so the pieces fill the space once. A cell whose centre does not see all its faces is refused by number.

**Common volume.** One piece is clipped by the planes of the other, as in ADR 0215 M5, for any convex pieces. The volume and the centre of the common part are kept. Pairs come from a tree of bounding boxes.

**Same space.** Per change, two numbers: old volume that no new cell covers, and new volume that no old cell fills. If either is above `1e-6` of the whole volume, the change is refused, with both numbers. Two files of the same curved wall must therefore have the same points on it.

## What is carried

For a quantity `q` per volume with gradient `g_o` in old cell `o`, and common parts of volume `w` and centre `x`:

    Q_new = sum_o (V_o / W_o) w [ q_o + L_o g_o . (x - X_o) ],     W_o = sum w,   X_o = sum w x / W_o   over the parts of o

The division by `W_o` hands out each old cell completely, so each total is kept to rounding even where the two meshes differ by the tolerance above. `X_o` is the centre of the cell when it is fully covered, and the gradient term then adds nothing to the total. `L_o`, between 0 and 1, limits the gradient so that no part gets a value outside the range of the cell, its neighbours across a shared point and its boundary faces.

| Solver | Carried | Then |
|---|---|---|
| variable density, compressible | mass, momentum, `rho e + rho u^2/2` | `u` from momentum, `T` from the inner energy, `p = rho R T` |
| variable density, low Mach | mass, momentum; the uniform pressure so that `P V` is kept | `T = P/(rho R)` |
| incompressible | momentum | the pressure, which is no conserved quantity, as a volume mean |

Kinetic energy that the mixing takes away becomes heat; the total is kept. Uniform pressure stays uniform where temperature varies, because `rho e = p/(gamma - 1)` is what is carried. The library function takes any number of quantities; scalars are carried by it, but a run with scalars on a moving mesh is refused until F-1514.

**Cells with bent faces.** The mesh takes the volume of such a cell from a formula that is not exactly that of its pieces. Totals, with the volumes of the mesh, stay exact; a uniform state then changes by that small difference of volume. With flat faces, and so for tetrahedra, it does not.

## Face flux

The flux through a new face cannot be read from the old mesh. It is built from the new velocity, `phi* = rho_f u_f . S`, with the prescribed value on walls and inlets, and corrected:

    sum_f (gamma |S|/d)_f (psi_n - psi_c) = sum_f phi* - R_c,     phi = phi* - (gamma |S|/d) (psi_n - psi_c)

`psi` is zero on faces with given pressure and has no gradient on faces with given velocity. The flux is made from the same coefficients as the matrix, so its sum per cell is `R_c` to the tolerance of the linear solve.

- Incompressible: `R_c = 0`.
- Variable density: `R_c` is the rate of mass change that the last old step had, carried by overlap. `phi` is then the flux through faces at rest; the solver's next moving step takes it as such.
- If no face has a given pressure, `R` is shifted evenly to match the flux through the boundary.

## Time levels

Implicit Euler needs one old level: it is the carried state. The step before the change ends exactly on the time of change; it is made shorter if `dt` does not fit. Nothing of an older step is kept: the difference between flux and velocity comes from the corrected flux, the wall acceleration of the next step from the wall velocity, given to each new wall face from the nearest old face of the same patch. `bdf2` is refused.

## The motion after a change (A2)

A file holds the mesh as it is at its time. From then on a wall point `x` stands at `M(t) M(t_k)^-1 x`, with `M` the motion of its wall, and the interior is stretched from the new mesh. Patches must have the names and kinds of the old mesh. The mesh of each time is read and checked before the run starts.

The field store of F-1580 (branch `moving-mesh-field-store`) writes the whole mesh again when its connectivity changes and needs nothing from this item.

## The gap (B)

An entry of the list may say `closes = ["wall_a", "wall_b"]` and the volume that disappears, or `opens` with the volume that appears. Without that the change is refused as above. With it, these must hold, or the change is refused as a mesh error:

1. The uncovered old cells hang together, and the group touches both named walls.
2. The missing volume is the stated one within `1e-6` of the whole volume.
3. Everything else is covered as usual.

What was in the gap goes to the nearest new cells, first of all those that share a wall with it, so the totals are kept. An opening gap takes its state from the nearest old cells and the same amount away from them.

After closing, the two walls are ordinary walls of the new mesh, and no face joins the two sides. The flow may then be in separate volumes. Each volume that has no given pressure gets its own level: from its own mass with variable density, a pinned cell in the incompressible solver, which must refuse such a volume if the walls change its size. This is a change in the solvers and is why B is a pull request of its own. An amendment before the code of B gives its details.

## Checks

"acc." is the acceptance of F-1509, "tol." a row of `docs/process/tolerances.md`.

| Id | Part | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V1 | A1 | common volumes sum to each old and each new cell: tetrahedra on tetrahedra, on boxes, on hexahedra with bent inner faces | 1e-10 per cell | tol. two routes (1e-8), set tighter | 1e-13 | 1000 | code verification |
| V2 | A1 | totals of mass, momentum, energy and three scalars at a change, limited gradient | 1e-10 | acc. | 1e-14 | 1e4 | code verification |
| V3 | A1 | a linear field with its gradient, unlimited, tetrahedra to tetrahedra | 1e-9 of its range | tol. closed form, exact for the discrete problem | 1e-13 | 1e4 | code verification |
| V4 | A1 | order for a smooth field, limited, three pairs of meshes: L2 error of the means | 1.5 to 2.5 | tol. order | 2.0 | 0.5 | solution verification |
| V5 | A1 | no value outside the range of the old values and boundary values | 1e-12 of the range | limiter by design | 0 | 1e12 | code verification |
| V6 | A1 | uniform flow through the change and 5 moving steps after it, both solvers, both modes | 1e-10 | acc. (totals), F-1504 for the steps | 1e-12, from the linear solve of the flux | 100 | code verification |
| V7 | A1 | the corrected flux: `sum phi - R` over the largest flux | 1e-10 | tol. linear residual | 1e-12 | 100 | code verification |
| V8 | A1 | closed cylinder of tetrahedra pushed in, with three changes: `p V^gamma`; mass at each change and step | 2 percent; 1e-10 at a change, 1e-12 in a step | acc. of F-1504 and F-1509 | 0.4 percent; 1e-14 | 5; 100 | code verification |
| V9 | A1 | a mesh that lacks a piece: refused, with the difference of volume | the number within 1e-9 | acc. | exact | 1e3 | code verification |
| W1 | A2 | cylinder oscillating in a channel, with four changes and without: difference of the force history over its peak, root mean square and largest | 2 percent; 10 percent | acc., set here; the largest is one step after a change | 0.5; 3 percent | 3 | solution verification |
| W2 | A2 | the run of W1 from the case file; the steps end on the times of change | 1e-12 of the time | design | 0 | exact | code verification |
| G1 | B | plate that closes an orifice: flux through the shut place | 0, no face joins the sides | acc. | 0 | exact | code verification |
| G2 | B | mass at closing and at opening | 1e-10 | acc. | 1e-14 | 1e4 | code verification |
| G3 | B | an undeclared gap, a wrong volume, a wrong wall: refused | all | the section above | all | none | code verification |
| D1 | all | `baseline_hashes` and existing tests unchanged | 0 | tol. bit identity | 0 | none | unchanged default output |
| N1 | A1 | planted fault: gradient term with the wrong sign. V3 must fail | above 1e-9 | control of V3 | 0.1 | 1e8 | code verification |
| N2 | A1 | planted fault: flux left uncorrected. V7 must fail | above 1e-10 | control of V7 | 1e-2 | 1e8 | code verification |

**Decision rule.** All rows of a part met: the part is done. F-1509 is "done" with all three, "partial" before. A miss is reported as measured with its limit; a miss of D1 forbids a merge. If W1 misses because the meshes themselves differ, the run without changes is repeated on the second mesh as a named second control, and the limit stays.

**Heavy runs:** one hosted run per part at most, beyond the checks of the pull request.

## Not covered

- Turbulence, species, a real gas, particles, `bdf2`, bodies moved by the flow, sliding meshes, periodic patches. The explicit compressible solver has an exchange of mesh already and can take the overlap later.
- Walls whose points differ between files. They must match within the tolerance.
- Making the meshes. They come from files.
- Speed: the overlap runs on one thread. No limit is set; the time for the meshes of the checks is reported.

## Amendment 1 (2026-12-27, with the code of A1, before any run)

- "Cells with bent faces" above is wrong. The volume that the mesh gives a cell is exactly the sum of the tetrahedra about its centre and its face centres. A uniform state therefore stays uniform with bent faces too. What is only near is the centre of such a cell, so a linear field is kept exactly with flat faces only.
- The uniform pressure of the low-Mach mode keeps `P V` in a closed space. In an open one it is given and stays.
- V2 is measured over the sum of the sizes of the cell totals, because the test fields have both signs.

## Amendment 2 (2026-12-27, before the code of it and before any run)

On the lead's message. **What changes:** two files of the same round wall need not have the same points on it. When a mesh is left, stretching has moved its points along the wall, and a new file never has them. With cells of 2 mm on a radius of 40 mm two such files differ by about 4e-4 of the volume, and the rule above refused that. V1 to V9 and their limits stay.

**1. The allowed difference.** `1e-6` of the volume stays the default. A change may state more, `wall_difference` in the case (A2), up to `4e-3`. A round wall of `n` flat faces, each turned by `a = 2 pi/n` against the next, holds `sin(a)/a` of the circle and so lacks `a^2/6`. That is 4e-3 for 41 faces around. A coarser wall is refused.

**2. Where it may lie.** The volume alone could hide a missing piece. So with an allowance the difference itself is cut out: from each old cell that is not fully covered the new cells are taken away, and the same the other way round. What is left is a set of convex pieces. Every corner and the centre of each piece must lie near an old wall face `f` and a new wall face `g`, both within

    h_f + h_g,     h_f = max over its edges of (width of f from that edge) x (turn of the wall across the edge) / 3

The depth of a chord is 1/8 of width times turn on a cylinder with even faces and up to 1/4 with uneven ones, 1/4 on a sphere of squares and 1/3 on one of equal triangles. A turn above 30 degrees is a corner, not a round wall, and counts as none; so a flat wall allows nothing. This test was taken instead of face size times angle alone, because a long face on a cylinder is flat along its length. If a corner fails, the change is refused with its place, its depth and the depth allowed. A difference as thin as the bound, along a round wall, cannot be told from a chord and passes. Rounding: a cell that lacks less than 1e-9 of its volume is not cut, and the bound has a slack of 1e-6 of the cell size.

**3. What density and pressure do.** Handing out by `W_o` keeps the totals but is uneven. A cell of 1 mm at the wall that is filled to 99 percent would get 1 percent less density and pressure, about 1 kPa at 1 bar, next to one that gets more. That is noise of some 2 m/s (`dp/(rho c)`). So with an allowance the carried state is evened out after `W_o`:

- Each new cell takes the mean over its filled part: the carried density over the carried density of a field that is 1 everywhere.
- A new cell that nothing fills takes the state of a neighbour. An old cell that nothing covers gives nothing directly.
- All densities are multiplied by `V_old/V_new`. What then lacks in a total, from states that are not uniform and from uncovered cells, is spread evenly over the volume. Every total is exact again.

A uniform gas stays uniform. In a closed space pressure and density step by `V_old/V_new - 1` at constant temperature, 4e-4 or 40 Pa at 1 bar in the example. In low-Mach mode with a given pressure the pressure stays and the temperature takes the step. In the incompressible solver the velocity takes it, because momentum is what is kept, and the next step corrects it; its pressure is a mean and takes none. Each change reports `V_old/V_new - 1` and the measured step of the mean pressure. In `p V^gamma` a change leaves `(gamma - 1)` times the step, 1.6e-4 in the example.

Without an allowance the formula above is used unchanged.

**4. Checks added.**

| Id | Part | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V10a | A1 | round closed cylinder, 48 faces around against 56 turned by a third of a face: totals of eight fields | 1e-10 | acc. | 1e-14 | 1e4 | code verification |
| V10b | A1 | the same, gas at rest with uniform pressure and uneven temperature, both modes: pressure step in every cell against `V_old/V_new - 1` (7.6e-4) | 1e-9 of the pressure | tol. closed form, exact for the discrete problem | 1e-13 | 1e4 | code verification |
| V11 | A1 | a missing piece in one place, smaller than the allowance: inside, at the round wall, and as a layer on the flat end | refused, with a place and a depth | point 2 | refused | none | code verification |
| V12 | A1 | an allowance above 4e-3; the pair of V10 without an allowance | refused | points 1 and 2 | refused | none | code verification |
| N3 | A1 | planted fault: the place of the difference is not tested. V11 must fail | accepted | control of V11 | accepted | none | code verification |

V8 is run with other wall points in each of its files: 48, 52, 56 and 60 faces around, turned against each other.

**5. "Not covered"** changes: "Walls whose points differ between files" is now covered, up to 4e-3 of the volume, which is 41 faces around. Not covered: coarser round walls, a thin body with much wall and little volume that exceeds the 4e-3, and a missing layer along a round wall that is thinner than the bound of point 2.

## Amendment 3 (2026-12-27, before the code of A2 and before any run)

**1. The keys.** The list is a table of named entries, like the wall motions; the order is that of the times.

    [dynamic_mesh]
    wall_difference = 1e-4
    [dynamic_mesh.meshes.second]
    file = "second.msh"
    time = 0.4

A file is read as `mesh.file` is, with `mesh.scale` and `mesh.transform`. The first mesh may come from a generator. Times lie after 0 and before `solver.end_time`, and at least `solver.dt/1000` from both and from each other. A case without the table keeps its text, its hash and its result.

**2. Before the run.** The motion is prescribed, so the mesh that each change leaves is known. It is built at the start and compared in full with the mesh that takes over. A change that would be refused is thus refused before the first step, at the key of its file. This doubles the time of the overlap.

**3. The step.** `solver.dt` stays the step; the one before a change ends on it, longer by at most 1e-6 of itself or shorter. The change is made when the next step begins, so what is reported at `t_k` still belongs to the mesh that is left. A step shorter than 0.05 `dt` gives the warning `short_step_before_change`, as the last step of a run does (ADR 0145). The run records `mesh_volume_step` and `mesh_pressure_step` at each change, and `worst_cell_ratio` at each step, against the first size of the mesh in use.

**4. The motion.** With `M(t) x = o + R(a(t)) (x - o) + d(t)`, the map after a change is `o + R(a - a_k) (x - o) + d - R(a - a_k) d_k`: the same form, so nothing is composed step by step.

**5. Refused beside the table,** besides what a moving mesh refuses already: a deformation other than smoothing, a body or a motion of `[motions]`, `[mesh.sliding]`, turbulence, the explicit compressible solver, a real gas, the adaptive step (ADR 0050), and what is sized to the mesh and refused for layers (ADR 0257 D5): velocity expressions, catalogue conditions, lumped components, Marangoni stress, user functions.

**6. W1 and W2 in numbers.** Cylinder of diameter 1 at `y = 0.125 (1 - cos(pi t))` in a channel from -3 to 4 and from -3 to 3, inflow 1, Reynolds number 100, `dt` 0.01, end at 2; one layer of cells, 96 around and 28 out. Changes at 0.4, 0.805, 1.2 and 1.605; two of them are not on a multiple of `dt`. Each new mesh has its points on the cylinder turned by a third or two thirds of a face and another spacing outwards, with `wall_difference = 1e-4`. Both runs come from case files, so one test holds W1 and W2. The force is the total on the cylinder, both components. It is compared from 0.2 on, because the start of the flow gives a force of order `1/dt` that would set the peak; the peak is that of the run without changes after 0.2. Where the steps differ the run without changes is interpolated.

**7. Check added.**

| Id | Part | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| W3 | A2 | gas in the box of ADR 1663 C4, both ends moving, two changes to boxes with other numbers of cells, both modes: `p V^gamma`; mass per step and per change; ends in place | 2 percent; 1e-10; 1e-9 of the length | acc.; V2; C4 | 0.4 percent; 1e-13; 1e-15 | 5; 1000; 1e6 | code verification |
| W4 | A2 | each refusal of points 1 and 5, a file that lacks a patch, a file that does not fit its time: before the first step, at its key | all | design | all | none | code verification |
| N4 | A2 | planted fault: the motion after a change starts from its value at 0. W3 must fail | above the limit | control of W3 | refused or 0.1 | none | code verification |

## Amendment 4 (2026-12-27, before the code of it and before any run)

On the lead's message: two gaps of A2.

**1. Files outside the project.** `dynamic_mesh.meshes.<name>.file` is refused at that key, before the file is opened, wherever `mesh.file` is confined: `validate_case` and so the gate of `start_run`, `check_case_mesh`, `preview_mesh`, `edit_case`. `edit_case` also checks when it sets a key of `[dynamic_mesh]`, `start_run` when an entry of `set` does, a design study in the case of each run that it queues. The engine itself refuses such a file when the case was read with a sandbox, so a tool that builds a simulation by another way does not open it either. `list_meshes` counts a case as a user of its later files. Only an enabled `[dynamic_mesh]` counts, since otherwise nothing is read.

**2. What a run records.** `mesh_hash` of `run.json` stays the hash of the file `mesh`, because the Studio compares it with that file. The later files go to `settings.later_meshes` as `{<name>: {path, hash}}`, beside `settings.numeric_defaults`. Without the table the key is absent and the record keeps its bytes.

**3. What is compared.**

| Place | Compared before | With the table also |
|---|---|---|
| a design study takes over a finished run | text of the case, entries, versions | hashes of the later files and of `mesh.file`, now against the record |
| `fingerprint` of a case: `rcfd study --resume`, base of a design study | settings, numerical defaults | hashes of the later files and of `mesh.file` |
| Studio, "reproduce" and "rerun" | the hash of `mesh` | the hash of each later file |

A file that cannot be hashed never counts as the same run. `compare_runs` shows reported values and uses no hash; it stays. A case without the table gets the same fingerprint as before. Known and unchanged: without the table neither of the first two rows sees a changed content of `mesh.file`.

**4. Checks added.**

| Id | Part | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| W5 | A2 | project tools, a file by `..` and by an absolute path, both present outside the project: `validate_case`, `check_case_mesh`, `preview_mesh`, `edit_case`, `start_run` with the case and with `set` | each refused at the key, for its place and not for its content; nothing written or queued; the same case with a file inside passes the confinement | point 1 | all | none | code verification |
| W6 | A2 | only the second mesh file changes: the run is not taken over and the fingerprint differs; with the old content back both are as before | exact | point 3 | all | exact | code verification |
| W7 | A2 | cases without the table, generator and file: keys of `run.json`, `mesh_hash` and fingerprint against the formulas of before | equal | tol. bit identity | equal | none | unchanged default output |
| N5 | A2 | planted fault: `validate_case` does not confine the later files. W5 must fail | no refusal for the place | control of W5 | fails | none | code verification |
| N6 | A2 | planted fault: the later files are left out of the comparison. W6 must fail | taken over | control of W6 | fails | none | code verification |
