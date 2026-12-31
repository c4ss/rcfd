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

## Amendment 5 (2026-12-27, the details of part B, before its code and before any run)

It replaces the section "The gap (B)" and the rows G1 to G3 where they differ.

**1. What "closed" means.** The walls do not touch. When the gap is narrow enough, the run changes to a mesh that leaves the space between the walls out. The two mouths of the gap become wall: narrow strips as high as the gap was. Opening is the same change the other way round, when the walls are that far apart again. So there is never a cell of no thickness, and the walls do not jump.

    [dynamic_mesh.meshes.shut]
    file = "shut.msh"
    time = 0.4
    closes = ["plate", "seat"]      # or: opens = [...]
    gap_volume = 2.5e-7             # m3, what disappears or appears
    separates = true                # default

**2. Patches.** Names, kinds and order stay those of the first mesh, with one exception: a wall named in `closes` may have no faces in the file, or be missing in it. It then stays in the list without faces, takes no force, and has faces again after `opens`. A strip belongs to one of the two walls, by choice of the file. No other patch may be empty.

A strip has points on both walls. ADR 1662 refuses two motions that share a point. While a shut mesh is in use, this is allowed if both motions put each shared point in the same place at the end of every step, within 1e-9 of the size of the mesh. Checked before the run. In words: a plate rests on its seat while it is shut, or both move together. Walls that slide along each other while shut are refused.

**3. Finding the gap.** The test of amendment 2, point 2, first takes out what is only the difference of round walls. The rest is the gap. It must hang together through faces of its mesh, touch both named walls, and have the volume `gap_volume` within `1e-6` of the whole volume. A gap that is as thin as the difference allowed at a round wall cannot be told from it and is refused with that reason; it must be closed earlier. One gap per change; a change does not close and open at once.

**4. The separate spaces.** Cells that hang together through inner faces form a space. The spaces of each mesh are counted.

| Change | Number of spaces |
|---|---|
| without `closes` or `opens` | must stay |
| `closes`, `separates = true` | one more, and the two mouths lie in different spaces |
| `opens`, `separates = true` | one less |
| `separates = false` | must stay (a way round the gap exists) |

`separates` is there because a second, forgotten way would leak without any other sign.

**5. What is conserved.** Totals are kept per side, not only in sum.

*Closing.* Each old cell of the gap belongs to the mouth that is nearest on a way through old cells. Straight distance, as registered before, could hand gas through a thin plate. The mass, momentum and energy of the cells of one mouth go to the new cells nearest to it, again on a way through cells: as many as hold 100 times the volume taken over, each in proportion to its volume. Given to the mouth cells alone it would double their density and start a pressure wave.

*Opening.* Each new cell of the gap belongs to the nearest mouth. The same number of nearest cells and the new ones share what the former held: all their densities fall by the same factor, and the new cells get the mean. The contact between the two states then lies inside the gap.

A side whose part of the gap is more than 1 percent of its volume is refused: close it later or open it earlier.

| Solver | Per side kept | Not kept |
|---|---|---|
| variable density, compressible | mass, momentum, total energy, to rounding | `p V^gamma`: the gas loses the volume without work, relative error `(gamma - 1)` times the part of the volume, at most 0.4 percent |
| variable density, low Mach | mass, momentum, `P V` | the same |
| incompressible | momentum | the mass of the gap, `rho` times `gap_volume`, since volume is mass here; reported |

**6. The pressure of each space.** This is the change in the solvers. What is one number for the whole mesh today becomes one per space:

| Today | Per space |
|---|---|
| "no given pressure anywhere" | decided for each space by its own boundary |
| compressible: level from the mass of the domain | from the mass of the space |
| low Mach: one uniform `P` | one `P` for each space |
| one pinned cell in the pressure equation | one in each space without given pressure |
| the shift that makes the new flux fit | one per space without given pressure |

With one space every formula is the present one and gives the same bits.

- *Incompressible.* A space without given pressure must keep its volume. Its walls are known in advance, so its volume is computed at the end of every step before the run, and a change above `1e-9` is refused. The pressure difference between such a space and another is not known; the force on a wall between them has no meaning. The run says so with the warning `pressure_level_not_known`.
- *Low Mach, opening.* One uniform `P` cannot hold two pressures. If they differ by more than 1 percent the run stops and names the compressible mode. Below, `P V` of both is added; if one side has a given pressure, that one holds and the temperature takes the step. This is not known before the run, so `validate_case` says it as a note.
- *Compressible, opening.* Any pressure difference is allowed. The first steps then carry a shock, and `dt` must suit it; the solver does not shorten it.

**7. How zero leakage is shown.** Three ways, each able to fail alone.

1. *By construction.* The spaces are counted from the faces. If no inner face has its cells in two spaces, there is no place where a flux between them could be stored. The test counts again with its own code, from the mesh file.
2. *By the balance of each side.* The mass of a space changes only by the flux through its own boundary. The run records `space_mass_error`, the largest difference between the two per step over the mass of that space, and `mesh_spaces`, their number. Both are there for any user, not only in the test.
3. *By influence.* The same run again with twice the pressure on the other side of the shut plate: nothing on this side may change beyond the tolerance of the linear solve. This also sees a coupling that carries no mass, such as a shared pressure level.

**8. Before the run.** All of points 2 to 5 is tried in the rehearsal of amendment 3 and refused at the key at fault.

**9. Checks.** They replace G1 to G3.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| G1a | plate that closes an orifice between two chambers: inner faces between the sides after closing, counted by the test | 0 | acc. | 0 | exact | code verification |
| G1b | the same, gas at 1 and 2 bar, 200 steps shut: change of mass of each closed side | 1e-10 in all | acc.; V8 | 1e-12, from the pressure solve | 100 | code verification |
| G1c | the same with 4 bar on the other side: change on this side of velocity over the speed of sound, pressure and temperature | 1e-8 | linear solve at 1e-10 | 1e-10 | 100 | code verification |
| G2 | closing and opening again, both modes: mass, momentum and energy (low Mach `P V`) of each side with its part of the gap | 1e-10 | acc. | 1e-14 | 1e4 | code verification |
| G3 | refused before the first step, each at its key: gap not declared; wrong volume; wrong wall; a second way with `separates = true`; an empty patch that is not named; walls that slide while shut; more than 1 percent of a side; an incompressible closed space that changes its volume | all | points 2 to 6 | all | none | code verification |
| G4 | shut, each chamber with its own moving end: `p V^gamma` on each side against its own volume | 2 percent | acc. of F-1504; point 5 | 0.8 percent | 2.5 | code verification |
| G5 | incompressible, one side with inlet and outlet, the other closed with a wall that moves as a whole: sum of fluxes per cell over the largest flux; the mean pressure of the closed side does not drift | 1e-10; 1e-8 | V7; pin | 1e-12; 1e-10 | 100 | code verification |
| G6 | closing at the gap heights 2h, h and h/2: mass caught on the closed side against the next finer one | second difference below 0.7 of the first | the gap goes to zero | 0.5 | 1.4 | solution verification |
| G7 | one space: runs of V8 and W3 before and after the change of the solvers | same bits | tol. bit identity | equal | none | unchanged default output |
| N7 | planted fault: the shut mesh keeps a slit one cell wide and `separates` is not tested. G1a and G1b must fail | mass changes by more than 1e-3 | control of G1 | 1e-2 | 10 | code verification |
| N8 | planted fault: the gap is handed out by straight distance. G2 must fail | above 1e-10 on one side | control of G2 | 1e-4 | 1e6 | code verification |
| N9 | planted fault: one pressure level for all spaces. G1c must fail | above 1e-8 | control of G1c | 1e-1 | 1e7 | code verification |

G6 is the check that says something about physics: how much the choice of the height at which the gap is shut matters.

**10. Not covered.** Contact, a gap of real height zero, walls that slide while shut, flow through a gap too narrow for the mesh (a leak model), two gaps in one change, turbulence, and what A leaves out. A shut gap is exactly tight; a real seat is not.

**11. Size.** One pull request: the spaces and the search for the gap in `rcfd-mesh`; the carrying per side and the pressure per space in `rcfd-fv`; keys, rehearsal and records in `rcfd-api`. If the pressure per space changes a bit of a run with one space (G7), it is cut out as its own item first.

## Amendment 6 (2026-12-27, what the base of part B brought with it, before its code and before any run)

Part B is built on F-1593 (walls that keep their shape, ADR 1678) and F-1600 (one smoothing solve per motion, ADR 1685). Neither knew a wall without faces or a strip that touches two walls. Points 1 to 3 say what holds there, points 4 to 7 fix what amendment 5 left open.

**1. A wall without faces keeps its place in every list and has no shape.** `watch_walls` leaves it out: nothing slides on it, nothing is measured on it, and a shape that `[dynamic_mesh.slide.walls]` names for it is not judged. When the gap opens, the new file has its faces again; `start_from` calls `watch_walls`, which finds the shape from the points of that file and judges the named one, as ADR 1678 amendment 2 says for every change. The distance is then measured from the new file.

**2. `solves = "once"` when a gap closes or opens.** New solves with the new mesh, as at every change of mesh; nothing is refused. The fields belong to one mesh, and the mesh of a shut valve is another one. While the valve rests on its seat its motion adds nothing, so a direction is solved when it is first needed. One thing must change: a point of a strip lies on walls of two motions, and the sum of the two fields would move the cells beside it twice. Such a point belongs to the first motion alone; by point 2 of amendment 5 both would put it in the same place.

**3. Where a file may lie.** The files of `[dynamic_mesh.meshes]` are confined by amendment 4. F-1603 has one rule for all such keys, in another pull request. When both are in the main branch, the key joins its table and the rule of amendment 4 goes. Part B adds no file key.

**4. How the mouths are found.** A strip face is a face of one of the two walls in the shut file that lies on no wall of the open one. Strip faces that share a point are one mouth. There must be two mouths; another number is refused with the number found.

**5. When the spaces are counted.** Only in a run with `[dynamic_mesh.meshes]`, and a solver is told of them only when a mesh has more than one. Every other run takes the present lines of code. This is how G7 is meant to hold; the check is still made.

**6. Which walls may be without faces.** Those that the last `closes` names, until an `opens`; before the first change, those that the first `opens` names, if the run starts shut.

**7. Which key a refusal names.** `closes` or `opens`: wrong walls, not two mouths, walls that slide while shut, a closed incompressible space that changes its volume. `gap_volume`: another volume, or more than 1 percent of a side. `separates`: the number of spaces. `file`: everything else, such as an empty patch that is not named or a gap that is not declared; the message then names `closes`.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| H1 | a cylinder wall without faces in the first mesh and with faces in the second: `watch_walls` and `start_from` accept it; afterwards the found radius over the true one; a wrong named radius is accepted before and refused after the change | 1e-12; refused | points 1; as C1 of ADR 1678 | 1e-15 | 1000 | code verification |
| H2 | strips between two walls that move together by two motions of the same law, `once` against `every_step`: largest difference of a point over the size of the mesh | 1e-8 | point 2; tolerance of the solve 1e-10 | 1e-10 | 100 | code verification |
| N10 | planted fault: the points of a strip count for both motions. H2 must fail | above 1e-4 | control of H2 | 1e-2 | 100 | code verification |

**What reading the code changed in the rows of amendment 5 (still before any run).**

- *N9 belongs to a new row.* In the compressible mode the pressure of every cell stands in its own mass balance, so one level for all spaces may do no harm once the step has converged, and G1c would not see it. In the low-Mach mode one uniform pressure for two spaces is wrong at once. G1c therefore gets a second half, G1d, and the planted fault N9 must fail there.
- *G5, second limit.* The mean pressure of the closed side follows the flow in it. What must stay is the level: the pressure of the cell where it is held, against the range of the pressure.
- *G5, first limit.* The sum of the fluxes of a cell is taken over the largest face area times the inlet speed.
- *G7* needs the printed numbers of V8 and W3 from two hosted runs, one on the base and one on this branch. It is not a test file.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| G1d | low Mach, shut, the wall of the other side at 600 K instead of 300 K, 20 steps: change on this side of velocity over the speed of sound, pressure and temperature; the pressure of the other side must rise by more than 1 percent | 1e-8 | as G1c | 1e-10 | 100 | code verification |
| N9 | planted fault: no separate spaces are given to the solver. G1d must fail | above 1e-4 | control of G1d | 1e-2 | 100 | code verification |

- *N7* changes only the mesh of the test: the slit is one cell high. With the change of mesh before it, the count of the mouths would refuse that mesh, and the run would not show the leak. G1b therefore starts on the shut mesh, and N7 must fail there. In G1a the refusal itself is the failure.

## Amendment 7 (2026-12-28, the merge with F-1588 and F-1333, before the code of it and before any run)

**1. Boundary values over time.** F-1588, ADR 1671, sets the values of a variable-density step before the step, on the mesh of the solver and for the end of the step. Beside a change of mesh that order is wrong twice: the values go to the mesh that is left, so the first step on the new one has the constants of the case, and a step that is shortened to end on a change gets the values of a later time. The change is therefore made first, then the length of the step is found, then the values are set. A run without `[dynamic_mesh.meshes]` keeps its bits: nothing is changed and the length is the same.

**2. Oblique symmetry planes.** The key `solver.oblique_symmetry` of ADR 1406 is kept with the velocity. The velocity on the new mesh takes it over.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| U1 | gas in a box, `mass_flow_expression` rising from 0 at one end, the other end moves in at 1 m/s; steps of 1 ms, one change to a mesh with other cells at 2.5 ms, end at 6 ms: mass gained in each of the 7 steps against `m(end of the step) dt` | 1e-5 of it | closed form of the discrete balance, as F6v of ADR 1671 for one step instead of 400 | 1e-7 | 100 | code verification |
| N11 | planted fault: the values are set for the end of a full step. U1 must fail | above 1e-2 | control of U1: 0.5 ms of 2.5 ms is 0.2 | 0.2 | 20 | code verification |

**First hosted run of U1 (52257136856): missed.** Five steps hold to 2e-14. The first step on each mesh takes in 4/9 of the mass: five of the nine inlet faces let nothing in.

*Cause.* `sealed_faces` of ADR 1663 takes a fixed face without a velocity for a wall at rest. The velocity of a mass flow inlet is found inside the step, so before the first one it is zero, and each face whose swept flux is not exactly zero but rounding was shut. The fault lies between F-1504 and F-1588 and needs no change of mesh: the first step of any variable-density run with a mass flow inlet on a moving mesh has it. ADR 1671 names that case as not tested.

*Repair, before its code and run.* A face with a given mass flow is never taken for a wall. U1 and its limit stay.

**Second hosted run (52258534364, Linux).**

| Check | Result |
|---|---|
| U1 | met: 3e-14 at most in all 7 steps |
| N11 | fails as it must: 0.20 in the shortened step |
| G7, W3 in both modes | same bits of all fields in all 102 steps, against the merge without part B |
| G7, V8 | same bits in the 3 steps that V8 makes; **open**, because V8 itself ends in step 4, on both sides |
| V8 | **missed**: the mass is not a number in step 4, before the first change of mesh. The same on e5f27ce90, so not from the merge with batch 41. With a viscosity of 0.018 it ends in step 1. Cause not known |
| V4 | **missed** on e5f27ce90: orders 2.46 and 2.57 against 1.5 to 2.5 |
| W3 | numbers met (`p V^gamma` 1.1e-3, mass 1e-15, ends 3e-16), but the test fails: it counts a change by the number of cells, and the first two meshes both have 108 |

The repair of the mass flow inlet belongs to F-1588 and has gone to its record: ADR 1671, amendment 1, with a check of its own without a change of mesh. The text above stays as it was written.

## Amendment 8 (2026-12-28, the three misses of run 52258534364, before the code of it and before its run)

No limit moves.

**1. V4: the meshes were too coarse.** A separate program does the same transfer on boxes: exact means of the field, least-squares gradient, limiter and common volumes. It gives the orders of the hosted run, 2.46 and 2.57, and splits the error by place. Beside the boundary the gradient is one-sided, so there the error of a new cell falls faster over the whole box (as `h^2.5`) than inside (`h^2`). With 6 cells on an edge that part is 7 times the inner one, with 24 cells 1.4 times, and with 48 cells it is the smaller. The limiter acts on at most 0.3 percent of the cells and is not the cause. The next pair, 48 and 56, has the order 2.18.

V4 therefore stays a recorded miss, with its test kept and ignored. V4a makes the same check where the order settles. Its result is known beforehand from the separate program (2.18 and 2.13), so it is a check of the code against that program and the theory, not a blind one.

**2. W3: the second mesh gets 10 x 4 x 3 = 120 cells** in place of 9 x 4 x 3 = 108, the number of the first. The count of changes by the number of cells then works. Limits stay.

**3. V8: a run to find the cause.** It decides no check. What reading and small cases have shut out: the terms of a symmetry plane that come from the last iterate. For planes whose normals lie in one plane they cannot grow, and a still cylinder of 2520 tetrahedra runs at up to 1e5 times the viscosity of air. What is asked: V8 without a change of mesh, by scheme of convection, by the explicit part of the viscous flux on skewed cells, and with the keys of ADR 1704. The repair, or the key, is written down in an amendment before its own run.

| Id | Part | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V4a | A1 | V4 with the pairs 24 and 28, 36 and 42, 54 and 63 cells on an edge | 1.5 to 2.5 | tol. order | 2.18; 2.13 | 0.3 | solution verification |
| W3 | A2 | as registered, second mesh 10 x 4 x 3 | as registered | as registered | 1.1e-3 | 18 | code verification |

## Amendment 9 (2026-12-28, the cause of V8, before the code of it and before its run)

Results of run 52263984963 (Windows): V4a met, orders 2.18 and 2.13. W3 met in both modes: `p V^gamma` 1.09e-3, mass 2e-15 at most per step, ends 3e-16, three meshes with 108, 120 and 105 cells. V4 as before.

**1. Why V8 ends.** The mesh of V8 has very flat tetrahedra: angles between a face and the line of its cells up to 84.6 degrees, the smallest cell 1/90 of the mean. The default scheme `linear_upwind` takes the face value from the gradient of the upwind cell and has no limiter, and this part is taken from the last inner iteration. On such cells the inner iterations shrink the error at first, then a mode grows by a few percent per iteration until the numbers overflow (step 6 on Windows, step 4 on Linux). It is the mechanism of ADR 0077 part B and ADR 0171, there with steady solvers. It is neither the motion of the mesh nor the change of mesh.

| V8 on its first mesh, 33 steps, no change of mesh | Ends in step |
|---|---|
| second order, no limiter, for velocity and energy (as registered) | 7 |
| the same with an own diagonal per component, SIMPLE, relaxation 0.7 or 0.5; a quarter of the step | 7 or 8; at 1/4 of the time |
| with `convective_diagonal = "kept"` of ADR 1704 (32 steps) | 7 |
| velocity first order, energy second | 12 |
| energy first order, velocity second | 7 |
| **first order for both, density second order as before** | **runs through, 29 inner iterations at most** |
| Van Leer for both | runs through, but reaches the cap of 200 inner iterations |

At rest too: gas stirred at 11.6 m/s in a still cylinder of tetrahedra whose inner points are shifted at random, 40 steps, program of the main branch. On all three meshes `linear_upwind` ends in compressible mode, on two of them in low-Mach mode; `upwind`, `tvd_minmod` and `tvd_van_leer` run through on all three in both modes. At a viscosity of 0.018 the explicit part of the viscous flux, formed with the same gradient, does the same in step 1; limited or left out, V8 passes it.

**2. The cure is a key that exists.** V8 takes first-order convection of velocity and energy (`solver.convection = "upwind"`). No limit moves: `p V^gamma` at a Mach number of 0.02 does not hang on the scheme. The closed cylinder of F-1504 takes the key as well, by amendment 2 of ADR 1663. A run that needs second order on such a mesh takes `tvd_minmod`.

**3. A second fault behind the first, in the change of mesh.** With the cure V8 comes to its first change, which is refused: "the shape of a round wall does not explain it", 7.4e-6 m from the wall. The bound of amendment 2 looks at the edges of one face. The mesher has divided flat facets of the cylinder further, and a face in the middle of a facet, with flat neighbours on all sides, gets the bound 0. V10 did not see it, since its faces are whole facets.

*Repair.* Neighbouring faces that turn by less than 1e-3 against each other are one facet. A face also gets the bound of its facet: at a round edge of the facet, `w x turn / 3` with the width `w` of the facet from that edge, but at most three times the width of the facet across the edge, and only for faces that lie whole within that distance of the edge. A flat wall that runs on into a round one therefore still allows nothing farther away than that.

| Id | Part | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V8 | A1 | as registered, with first-order convection of velocity and energy | as registered | as registered | as registered | - | code verification |
| V13a | A1 | V8's cylinders of tetrahedra at rest, 48 against 52, 56 and 60 faces around, both ways: accepted | accepted | point 3 | accepted | none | code verification |
| V13b | A1 | the same with the flat end 0.1 percent lower | refused, with a place | V11 | refused | none | code verification |
| V13c | A1 | a prism of tetrahedra with two flat sides that run into half circles; the second file has a dent of 1/100 of the radius in the middle of one flat side, 1e-3 of the volume | refused, with a place | point 3 | refused | none | code verification |
| N12 | A1 | planted fault: the bound of a facet holds at any distance from its round edge and for its whole width. V13c must fail | accepted | control of V13c | accepted | none | code verification |
| G7 | B | V8 with one space, before and after part B, with the changes of this amendment on both sides | same bits | as registered | equal | none | unchanged default output |

V8, the closed cylinder of F-1504 in both modes and V13 are run on Linux and on Windows.

## Amendment 10 (2026-12-28, run 52268799506 on Linux and Windows, before the code of it and before its run)

| Check | Linux | Windows |
|---|---|---|
| F-1504 C1, C3, closed cylinder, compressible | met, 3.63e-3 and 2.0482 (575 cells) | met, 3.63e-3 and 2.0482 (589 cells) |
| the same, low Mach | met, 3.63e-3 and 2.0482 | met, 3.63e-3 and 2.0482 |
| F-1504 C2, mass per step | met, 2.4e-15 at most | met, 2.6e-15 at most |
| V8 | met: `p V^gamma` 0.328 percent, mass 2.4e-15 at a change, all three changes (1861 cells) | **missed**: the first change is refused (1880 cells) |
| G7, V8 | met: same bits in all 32 steps | open, V8 ends at the first change on both sides |
| V13a | **missed**: 52 faces refused | met |
| V13b | not reached | met |
| V13c, N12 | **no result**: the mesher finds no mesh for the prism of the test | the same |

The cause of amendment 9 is confirmed for all three cases on both systems.

**1. A third fault: crumbs.** The refused pieces lie inside the gas, millimetres from a wall. They are left over by the arithmetic: common parts below 1e-12 of a cell are not cut away, and where some of them meet, what stays is just above that size. In a survey of 40 changes between cylinders of tetrahedra about half were refused, each for a piece of 1.0e-12 to 1.9e-12 of its cell. V10 has no thin cells and does not show it.

*Repair.* A piece that is left of a cell is looked at only above 1e-9 of the cell, the part below which amendment 2 does not look into a cell at all. The cutting stays as fine as it is.

**2. V13c** is made of hexahedra by the test itself, in place of tetrahedra. Shape, dent and limit stay.

| Id | Part | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V13d | A1 | V8's cylinder with 48 faces around against 50, 52, 56, 60 and 64, each turned by 0, 0.04, 0.08 and 0.12, both ways | all 40 accepted | the survey | accepted | none | code verification |

V8, G7 on V8, V13 and N12 are run again on both systems.

**Run 52271764957 (Linux and Windows).** Everything is met on both systems.

| Check | Linux | Windows |
|---|---|---|
| V8 | `p V^gamma` 0.328 percent; mass 2.4e-15 at most at a change (1861 cells) | 0.328 percent; 1.4e-15 at most (1880 cells) |
| G7, V8 | same bits in all 32 steps | same bits in all 32 steps |
| V4a | 2.18; 2.13 | 2.18; 2.13 |
| V13a | all three accepted, both ways | the same |
| V13b, V13c | refused, with a place, both ways | the same |
| V13d | 0 of 40 refused | 0 of 40 refused |
| N12 | V13c fails as it must: the dent is accepted | the same |
| V1 to V3, V5 to V7, V9 to V12 | met | met |
| F-1504 C1, C2, C3 in both modes | met, as in run 52268799506 | met, as there |

V4 stays the only recorded miss of part A1.

**Runs 52274675732 and 52275996377 (Linux and Windows): the checks of parts A2 and B**, first with the overlap of this branch, then with the overlap before amendment 9. W1, W2 and G3 to G6 had no hosted run before. Both runs and both systems give the same result.

| Check | Result |
|---|---|
| W1 | **missed**: 3.29 percent root mean square (limit 2), 26.9 percent at most (limit 10), at the end, 2 s |
| W2 | met: each step ends on the time of its change |
| W3, W4, U1 | met |
| G1 to G5, H1, H2 | met |
| G6 | **no result**: with the gap shut at 0.02 the mesh turns over at 0.14 s, before the change; the run refuses with the place |

Neither comes from the repairs of amendments 9 and 10. Their causes are not looked for yet. For W1 the decision rule asks for the second named control, the run without changes on the second mesh. It has not been run.

## Amendment 11 (2026-12-28, W1 and G6, before the code of it and before its hosted run)

Small runs with the program on one machine came before this amendment. Their numbers are named below, so W1, G6 and W8 are not blind checks. No limit moves.

**1. W1: the second control.** The run without changes on each of the other three meshes, against the one on the first mesh: 0.32, 0.37 and 0.21 percent root mean square, 0.8 percent at most. The meshes are not the cause, and the control does not excuse the miss. The run with four changes to the *same* mesh, only without the smoothing, misses as the registered one does: 3.25 percent and 26.9 percent. So what is carried over is not the cause either.

**2. The cause: one short step.** The differences are single steps: 0.805, 1.2, 1.605 and the end at 2, not 0.4. These are the steps cut short to end on a change, and the last one; 0.4 is a whole number of steps. With the Euler scheme the wall has over a step the mean speed of that step, which belongs to its middle. The solver divides the change of that speed by the length `h2` of the new step, but the middles are `(h1 + h2)/2` apart. The force of a wall with the acceleration `a` and the added mass `m` is then off by `m a (h1 - h2)/(2 h2)`. At the end that is `0.0785 x 1.234 x 0.5 = 0.0484`; found is 0.0486. A smaller `dt` does not help, the ratio of the steps counts.

*Repair.* The time to the next change, and from the last change to the end, is divided into equal steps, the fewest that are not longer than `solver.dt`. Steps now differ by about one part in the number of steps of a leg instead of by any factor. A leg that is a whole number of steps keeps `solver.dt`, and a run without `[dynamic_mesh.meshes]` takes the present lines. This replaces point 3 of amendment 3; the warning `short_step_before_change` is left for a leg that is itself shorter than 0.05 `dt`.

What stays: a run without changes whose `solver.end_time` is not a whole number of steps has the same error in the force on a moving wall in its last step. That is outside this item.

**3. U1** lists the ends of its steps. They become 0.833, 1.667, 2.5, 3.375, 4.25, 5.125 and 6 ms in place of 1, 2, 2.5, 3.5, 4.5, 5.5 and 6 ms.

**4. G6: the set-up, two faults.** (a) One mesh was moved from a gap of 0.16 to 0.02; beside the seat it turns over. The run now changes to an open mesh at each halving, 0.08 and 0.04, on the way to a smaller gap. (b) With the default convection the run then ends at 0.138 s with values that are not finite, as V8 did (amendment 9), here on boxes in a jet of more than 20 m/s through a narrow gap. G6 takes `solver.convection = "upwind"`.

*What G6 can say.* With one uniform pressure the mass caught follows from the volumes alone: at a fifth of the speed it is the same to all digits. The low-Mach row therefore checks the program and not the physics, against the remark in amendment 5. In the compressible mode the pressure on both sides differs, so the check is made there too.

| Id | Part | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| W1 | A2 | as registered | 2 percent; 10 percent | as registered | 0.5; 2 percent | 4 | solution verification |
| W8 | A2 | the run of W1: steps of one leg against each other; steps of a leg against the fewest not longer than `dt` | 1e-9; equal | point 2 | 1e-13; equal | 1e4 | code verification |
| N13 | A2 | planted fault: one short step before a change. W1 and W8 must fail | above the limits | control of W1 | 3.3 percent | 1.6 | code verification |
| G6 | B | as registered, set-up of point 4, low Mach | 0.7 | as registered | 0.518 | 1.35 | solution verification |
| G6c | B | the same, compressible | 0.7 | as G6 | 0.430 | 1.6 | solution verification |

**Run 52280974391 (Linux and Windows), first result.** The same on both systems: W1 0.530 percent root mean square and 2.80 percent at most; W8 1.6e-14, with 40, 41, 40, 41 and 40 steps; G6 0.518 and 0.430; U1 2.8e-13 at most. All other checks of the solvers are met. W6 had never run before and gives no result, see amendment 12. The planted faults of `rcfd-api` did not run, because the script of the run ended early.

## Amendment 12 (2026-12-28, the set-up of W6, before its code and before its run)

The case text of W6 names later meshes and nothing else. The case file is refused, because a change of mesh needs `deformation = "smoothing"` and a transient solver (amendment 3, point 5). The text gets both, with an end time after the change. What W6 compares, and its limits, stay. N5, N6 and the faults of `rcfd-api` are run with it.

**Run 52285270385 (Linux and Windows).** W5, W6 and W7 are met on both systems. The planted faults of U1, W3, W5 and W6 and N13 are caught on Linux, N13 by W8, which comes first in the test; W1 under that fault is the miss measured in runs 52274675732 and 52275996377. With run 52280974391 all 13 planted faults of this item are caught, and clippy is clean for the five packages.

**State of the item.** Every registered check of A1, A2 and B is met on both systems except V4, which stays a recorded miss (amendment 8). D1 is decided by the gate of the pull request.

## Amendment 13 (2026-12-31, one rule for files named by `set`, before its run)

F-1603 ([ADR 1688](1688-f1603-registration-files-named-by-set-stay-inside-the-project.md)) is in the main branch, so point 3 of amendment 11 applies: `dynamic_mesh.meshes.*.file` joins its table of settings that name a file, and the own check of `start_run` with `set` and of `edit_case` goes. Both still refuse at the key with code 1004, before the file is opened. The words are those of ADR 1688 ("outside the sandbox"), and W5 asks for these in the two rows. New with the table: a later mesh given as a recipe is judged with its source, and an entry that switches `[dynamic_mesh]` on is judged for the files that are then read.

A later mesh also takes the choice of `solver.linear_upwind_gradient` (ADR 1670): it is given to every later geometry, and a mesh that only moves keeps its separate spaces.
