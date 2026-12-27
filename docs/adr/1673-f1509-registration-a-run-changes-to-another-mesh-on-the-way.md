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
