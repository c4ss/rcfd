# ADR 1818: F-1762 registration: the velocity of a symmetry plane at the centre of its face

Status: **REGISTERED 2027-01-01, written before any code of F-1762 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 0; 86326

A symmetry plane gives its face the speed of the cell. On tetrahedra the centre of that face does not lie straight in front of the cell centre, so a speed that changes along the plane comes out wrong there. F-1752 (ADR 1808, amendment 9, not on `main` yet) measured it with a plate that slides over fluid at rest between two symmetry planes: a cross flow of 1.4e-3 of the plate's speed that should be 0, and 1e-12 with the exact speed given at the same two planes.

## What the face gets today, read on `main`

With `x_P` the cell centre, `x_f` the face centre, `n` the normal out of the cell, `dn` the distance of the cell centre from the plane and `P = I - n n^T`:

| Quantity at a symmetry plane | Value of the face | Point where it holds |
|---|---|---|
| velocity (`Symmetry` in `bc.rs`) | `P u_P` | the foot point `x_P + dn n` |
| k, omega, epsilon, nu tilde, temperature, scalars | the cell value (`ZeroGradient`) | the foot point |
| pressure | the cell value, as at every face with a given flux, walls too | the foot point |

The error is the change over the way `e = x_f - x_P - dn n`, which lies in the plane. It is 0 on bricks.

`solver.symmetry_coupling` (ADR 1573) treats the cross terms of a tilted plane as unknowns, in piso and pimple. `solver.oblique_symmetry` (F-1333, ADR 1406) decides which planes the pressure equation closes. Neither touches the point.

Read by: the least-squares gradients of the cell (and through them linear upwind, the non-orthogonal part of the diffusion and the strain of the turbulence models), the Green-Gauss gradients of k and omega, and the reports. The mass flux through the plane is 0 either way.

**Other conditions with the same fault, named and not repaired here:** the slip walls `shear`, `partial_slip` and `marangoni`; the outlets with zero gradient, for velocity and scalars; a wall with a given heat flux (`FixedGradient`, the change along the wall); the pressure of every wall and inlet.

The pressure of a symmetry plane stays as it is. In a full model the plane is an internal face between a cell and its mirror image, and the pressure there is the mean of two equal cell values, so half and full model agree today.

## Design

**D1. The key.** `solver.symmetry_face_value` = `cell` (default, today's value bit for bit) | `face_centre`.

**D2. The value.** `u_f = P (u_P + G e)`, and for k, omega, epsilon, nu tilde, temperature and transported scalars `phi_f = phi_P + g . e` where their condition at the plane is a plain zero gradient. The normal derivative that the diffusion uses stays as it is: a shear along the plane has none.

**D3. The gradient.** A least-squares gradient of its own, formed for the cells at a symmetry plane only. In it a symmetry plane counts with its foot point, which is the same as the mirror image of the cell beyond the plane. Slip walls and zero-gradient conditions count with the foot point too, all other faces as in the usual fit. So the value of the face never enters the gradient it is made from, and nothing lags: it is a fixed sum over the neighbours of the cell, `u_f = P (u_P + sum_j w_j (u_j - u_P))`, with weights that depend on the mesh alone.

**D4. The bound.** F-1747 found that a correction of this sort can run away at layers that turn a corner with `velocity_correction = "face_flux"`, and its bound by the lever (the way against the distance of the faces) only delays that on a large mesh. That bound is not taken over. Here the sum itself is bounded: `S = sum_j |w_j|`; where `S > 1`, all weights of the face are divided by `S`. Then

`|u_f - P u_P| <= max_j |u_j - u_P|`

for every field: the face departs from its cell by no more than a neighbour does. This is one pass of the scheme; without the bound the factor is `S`. Arithmetic on the meshes at hand, no run: split bricks at most 0.90; a free mesh of tetrahedra 2.3, above 1 at 24 of 646 faces; the kinked duct of ADR 1803 with 22 layers of prisms **62**, above 1 at 127 of 2,688 faces, while the lever of the same cells stays at 0.81. So the lever does not see the sliver that the sum sees. At a face with `S > 1` a linear change is not exact any more; the number of such faces is told.

**D5. Solvers.** `simple` and `simplec` of constant density. Refused by name: all other algorithms, variable density, VOF, the compressible solver, overset, adapted, sliding and moving meshes, solids, the Reynolds stress model, a plugin model, and the adjoint. The key without a symmetry plane is allowed and changes nothing.

## Checks

"Keys of the others" are `face_velocity = "face_centre"` (F-1747) and `change_along_wall = "wall"` (F-1752). They are not on `main`, so the rows that need them run on a branch that merges them, and their tests come to `main` after them.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| F1 | a shear along the plane given in the cells, on split bricks with moved points, on prisms, and both turned by 31 degrees about a skew axis: velocity and a scalar at the faces, and the least-squares gradient of the cells at the plane | 1e-11 of the change over the box; with `cell` at least 1e-3; no face with `S > 1` on these meshes | D2, D3 | 1e-14 | 1000 | code verification |
| F2 | random values in the cells of the kinked duct: departure of the face from its cell | no more than the largest difference to a neighbour, times 1 + 1e-12; at least one face with `S > 1` | D4 | as stated | exact | code verification |
| F3 | the plate that slides, 4 x 8 x 4 bricks split in six, with the keys of the others | largest cross flow 1e-8 of the plate's speed (1.4e-3 without this key) | exact solution | 1e-11 | 1000 | verification against an exact solution |
| F4 | flow between plates on a free mesh of tetrahedra, side planes of symmetry, against the mesh mirrored at one of them, with the keys of the others; laminar, and k-omega SST at Re_tau 1000 | bulk speed within 0.2 percent laminar, 0.5 percent turbulent; nearer than with `cell` in the laminar case | half and full model are the same flow | 0.05 / 0.2 percent | 4 / 2.5 | consistency |
| F5 | cylinder at Re 20, a slab of free tetrahedra, half model against the mirrored mesh, with the keys of the others | drag within 0.5 percent | as F4 | 0.1 percent | 5 | consistency |
| F6 | the kinked duct, `velocity_correction = "face_flux"`, 1,500 iterations, this key alone | no failure; loss within 5 percent of the same run without the key | D4; the limit of ADR 1803 | 1 percent | 5 | robustness |
| F7 | F6 with the keys of the others as well | no failure; loss within 5 percent of the same run without this key | as F6 | 1 percent | 5 | robustness |
| F8 | key absent and `cell`: fields bit-identical and the same case hash; on bricks `face_centre` gives the same flow as `cell` | bits; 1e-12 | D1; `e = 0` on bricks | exact | exact | unchanged default output |
| F9 | every refusal of D5 | named message, before the run | D5 | as stated | exact | code verification |
| F10 | the existing tests | pass, none edited | rules | pass | exact | unchanged default output |

**Planted faults,** committed as patches: M1, the face value without the projection of D2 on a tilted plane (F1 must fail); M2, no bound (F2 must fail).

## Decision rule

**Done** if F1 to F10 are met and both faults are caught. **Partial** if F4 or F5 alone misses. **Todo** otherwise: with a miss in F6 or F7 the key is not offered. The default does not change in this item.

## Not covered

- The other conditions named above.
- piso, pimple and the other solvers of D5.
- Users' large cases: they can show the gain, and they are not in this repository.

## Amendment 1 (2027-01-01, before any run of this item; the code of D2 to D4 is written in part, not compiled)

New finding of F-1752's agent, handed on by the lead: a turbulent channel of split bricks, 8 cells across, k-omega SST, mean speed against bricks. With two symmetry planes at the sides -1.6, -5.7 and -4.3 percent for a width of 4, 8 and 16 cells; periodic across instead +10.3, +10.7 and +10.9 percent. y+ goes from 45 to 83 along the wall.

**What this says before a run.** A fault that sits in the cells at the planes alone should fade with the width: 16 cells are two channel heights. It does not fade. So D2 may not be the only cause, or not the main one. Candidates, each with what would show it:

| Candidate | It is right if |
|---|---|
| C1: the face value of the speed (D2), which puts a false change normal to the plane into the strain of the plane's cells, of the order of the true shear | the key moves the channel most of the way; the strain is wrong in the cells at the plane only |
| C2: the face values of k and omega | the speed alone at the face centre leaves a rest that the two scalars take away |
| C3: a flow across: the split of the bricks leans one way and pushes the fluid sideways. Periodic sides let it drift, planes turn it back into a roll that carries slow fluid off the walls | cross speed is uniform with periodic sides and a roll of the width of the channel with planes; it stays with the key, and it is smaller on a split that does not lean |
| C4: the flux through the planes | the sum of the flux over a plane is not 0 |
| C5: the pressure at the plane, which holds at the foot point | the pressure of the plane's cells differs from that of the cells inside by more than the roll explains |

| Row | Check | Limit | Source of the limit | Estimate | Kind |
|---|---|---|---|---|---|
| F11 | that channel, width 8 and 16 cells, planes with this key against periodic sides without it; without the keys of the others and with them | mean speed within 2 percent of each other in all four pairs | the lead: the two must agree; 2 percent is the scatter between two splits that are not the same mesh | C1 alone: 2; C3: not met | consistency |
| F12 | the same four channels: cross speed, flux through the planes, strain, k and omega by distance from the plane | recorded; it names which of C1 to C5 hold | diagnosis | none | diagnosis |

The decision rule gains F11: **done** needs it. If F11 misses because of C3, the item is **partial**, the cause is named with its numbers and goes to an item of its own.

## Amendment 2 (2027-01-01, before any run with the new key): F11 gets another mesh, the limit stays

C3 of amendment 1 holds, with the program as it is, without the new key. All bricks of that channel are split the same way, and the split pushes the fluid sideways. F-1752's agent finds with periodic sides, width 8, a mean speed across of -3.52 against 21.74 along. Between planes the fluid cannot drift: with the keys of the others off, the width 8 run has a roll (speeds across of 2.1 percent, mean across 0), and the mean speed along goes from 0.83 to 1.17 of the average from one plane to the other. So the two channels are different flows, and the 12 to 16 percent are not the fault of this item.

**F11 as it is now:** each brick is split as the mirror image of its neighbours, in all three directions. Such a mesh leans no way and repeats across an even number of bricks, so planes and periodic sides can use the very same mesh. Width 8 and 16 cells, points moved by 0.1 of a cell as before. Limit as before: 2 percent in all four pairs. The mean speed across is printed with each run.

F12 stays as the record of these channels.

## Amendment 3 (2027-01-01, before any run of F13)

**F-1747 is parked** (`solver.face_velocity`, ADR 1803 addendum 6, on its branch): two bounds did not stop its runaway on a large mesh, and the key does not come to `main`. So no one can set both keys on `main`. What changes here:

- F3, F7 and the pairs of F4, F5 and F11 "with the keys of the others" stay measured on the branch `gate/f1762-keys` with their limits, as the proof that the face value itself is right. Their tests do not come to `main`.
- F4, F5 and F11 are also run with this key alone, with the same limits. Those tests come to `main`. Seen before this amendment, by hand with this key alone: F4 laminar, 8 cells, half against whole +0.017 percent with the key and -0.221 without. The others are not seen.

**A new row, from what F-1747 learned.** Its last runaway stopped in a tetrahedron beside a symmetry plane, and a duct with long triangles runs away with its first bound: kinked by 60 degrees, 22 layers of prisms, wall triangles 8 times as long as high, 11,904 cells, symmetry planes at both sides (`f1747_long_triangles.msh`).

| Row | Check | Limit | Source of the limit | Estimate | Kind |
|---|---|---|---|---|---|
| F13 | that duct, settings of F6, 600 iterations, this key alone against the same mesh without it: largest speed and loss | both within 5 percent | V13 of ADR 1803 | 1 percent | robustness |

**What is bounded here and was not there.** In F-1747 the way to the face was bounded, and the gradient it is multiplied with was not. Here the product is: the sum of D4. Also, this value goes into gradients and explicit terms only, never into a mass flux, because nothing passes the plane. F-1747 changed the mass flux itself, and its runaway went through the pressure. The bound of D4 is not the one F-1747 asks for, a value between those of the cells around: a face may lie outside their range, by no more than the largest difference to a neighbour. To keep it inside would spoil F1, because the face of a tetrahedron lies outside the centres of its neighbours.

The decision rule gains F13. **Before the key is recommended to users** it is to be tried on a large mesh with layers, like the one F-1747 failed on; that is not part of this item's rows.

## Results (2027-01-01)

Hosted runs on Linux. **Key alone:** run 53078447769 (commit 44f42d8f7, the item and a workflow file), all tests, the planted faults and clippy green. **With the keys of the others:** run 53078428159 (commit cd4f1e09a of the run-only branch `gate/f1762-keys`), two tests red. No limit was moved.

| Row | Key alone | With the keys of the others | Limit | |
|---|---|---|---|---|
| F1 | at most 3.1e-15; at least 2.5e-2 with `cell` | | 1e-11; 1e-3 | met |
| F2 | 139 faces bounded, largest sum 73.3, no face beyond its neighbours | | as stated | met |
| F3 | | cross flow 1.07e-12; 1.37e-3 without this key | 1e-8 | met |
| F4 laminar | 1.7e-4; 2.2e-3 without | 7.9e-5; 1.3e-3 without | 2e-3 | met |
| F4 turbulent | 3.4e-4 | **2.0e-2** (22.905 half, 23.373 whole) | 5e-3 | met alone, **missed** with the others |
| F5 | -5.2e-4 | -4.4e-4 | 5e-3 | met |
| F6, F7 | loss +3.0e-4 | loss +1.9e-2 | 0.05 | met |
| F8 | same bits, same hash; 0 on bricks | | bits; 1e-12 | met |
| F9 | eight refusals | | as stated | met for these; see below |
| F11, width 8 | -5.7e-4 | **-2.5e-2** (16.435 planes, 16.852 periodic, mean speed across -0.605) | 2e-2 | met alone, **missed** with the others |
| F11, width 16 | -7.3e-3 | +1.8e-2 | 2e-2 | met |
| F13 | loss +2.8 percent, largest speed +0.5 percent | not a row | 5 percent | met |

M1 and M2 are caught. F10 is the check of the pull request.

**The two misses, looked at by hand afterwards** (one Windows program with all three keys, the same settings). They do not come from this key:

- F4 turbulent, half against whole: -1.86 percent with the keys of the others and *without* this key, -2.00 percent with it. With `turbulence.convection = "linear_upwind"` as well the two are -0.36 and -0.37 percent.
- F11, width 8, planes: 16.979 without this key, 16.998 with it. The periodic run does not settle with the keys of the others (residual 1.5e-3 after 8,000 iterations, against 1e-8 between planes), and it gave 16.94 here and 16.85 on the hosted machine. So that pair compares a steady flow with a moving state. Both have strong rolls, 15 to 19 percent of the mean speed, which are not there without the keys of the others. Why those keys make rolls on this mesh is not known.

**F12, the channel where the fault was reported.** C3 is the cause. All bricks split one way, width 8, no new key: 20.713 between planes (a roll of 2.1 percent, speed along from 0.83 to 1.17 of the average across the width) and 24.358 periodic (mean speed across 10.8 percent). The same bricks mirrored at a plane, periodic: 20.702, as between planes. Bricks split as mirror images: 23.669 and 23.645. So the 12 to 16 percent are two different flows, and no fault of the plane. C1 and C2 are therefore not the cause there. C4, C5 and the profiles of strain and omega by distance from the plane were not evaluated: that part of F12 is open.

**What the key does not show.**

- F3 with this key alone has no gain, 5.8e-3 before and 5.9e-3 after: on `main` the fault of F-1747 is larger and hides it.
- F4 turbulent by hand with this key alone: 8 cells -0.229 percent before, +0.034 after; 16 cells +0.063 before, **+0.310 after**. Within the limit, but no clear gain.

**Departures from the registration.**

- F3 uses bricks with points that are not moved, as the case it comes from. With points moved by 0.1 of a cell 3e-5 of cross flow remain, also with the exact speed given at the planes. F-1752's agent puts that down to the product of two linear speeds in the convection.
- The adjoint has nothing to refuse: it has a flow solver of its own and reads no case key. Moving meshes need `piso`, `pimple` or `compressible` and are refused by that.
- The hosted runs tested eight refusals of F9. The four of overset, adapted and sliding meshes and of solids were added to the test afterwards and run first in the pull request.

**Status by the decision rule: todo.** F4 and F11 both miss with the keys of the others, and the rule allows **partial** only for F4 or F5 alone or for F11 by C3, which is not shown for that pair. That the cause lies in two keys that are not on `main` was found after the run, so it does not change the rule's answer. Every row with this key alone is met, F6, F7 and F13 among them, so the key may be offered, default `cell`. Open: the two pairs, if those keys ever come to `main`; the rest of F12; the trial on a large mesh with layers, before anyone is advised to use the key.

## Amendment 4 (2027-01-01, after the runs): form only

The process check of the pull request asks for things this record lacked. No limit, check or result changes.

- The brief: [`docs/adr/briefs/f1762-symmetry-face-value.md`](briefs/f1762-symmetry-face-value.md), the lead's task, written down afterwards.
- The column "Margin" in the table of checks was added after the runs. It is the limit divided by the estimate of the same row.
- The last number of the line "Size (agent)", 86326, is the reading list of another brief, copied by mistake. The files read here sum to 50498. The line above is left as it was.
- The kinds in the words of the rules:

| Id | Kind |
|---|---|
| F3 | code verification |
| F4 | code verification |
| F5 | code verification |
| F6 | code verification |
| F7 | code verification |
| F11 | code verification |
| F13 | code verification |

## Decision of the lead (2027-01-01)

The key lands with the default `cell`, and the item is **partial** instead of the todo that the registered rule gives, because the code is there and every row with this key alone is met; open are the two rows with the keys of F-1747 and F-1752, both parked, a large mesh with thin layers, and the part of F12 that was not evaluated.
