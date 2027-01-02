# ADR 1745: F-1663 registration: a part is cut out of a block by its loads

Status: **REGISTERED 2026-12-31, written before any code of F-1663 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under [the rules](../process/agent-rules.md), version 10. The scope is ADR 1738 (branch `scope-solid-gaps`), entry F-1663. Branch `solid-layout`. Base: 255e9abff (`solid-cut-out`, itself on `lead-batch49-1230`).

Size (agent): partial; 1; 0; 0; 900000

Acceptance of the item: from a block, its held places, several weighted load cases and a share of the volume rcfd keeps the material where it carries, with a smallest wall, and with places that stay full or empty. The gradient equals finite differences within 1e-5. A load at a distance from a wall is carried by two bars at 45 degrees, within 3 degrees. Two meshes, one twice as fine, give the same layout for the same smallest wall, with a stiffness within 3 percent of each other and no chequered pattern. Two load cases give a part whose weighted compliance is lower than that of either single-case part under both loads. The volume is held within 0.1 percent. The end is a closed smooth surface as a file with the report of F-1571, and a static run on a mesh of that surface has the stiffness of the last round within 10 percent. A planted fault is caught.

## Three pull requests

1. **The core and its table in the solid case file.** This registration covers it in full. The item stays partial after it.
2. **The closed smooth surface** as a file, with the report of F-1571. It needs PR 1531 in main. Its design comes as an amendment before its code; its limits are already S1 to S3 below.
3. **The static run on a mesh of that surface**, with the holds and loads carried over, if the second grows too large; else it is in the second.

## What was read

- Lazarov, Wang, Sigmund, "Length scale and manufacturability in density-based topology optimization", Archive of Applied Mechanics 2016, doi 10.1007/s00419-015-1106-4, the authors' version at orbit.dtu.dk: section 1.3 (mesh dependence and chequers), section 7.1 with equations 41 to 43 (for compliance the most eroded design is always the worst, so one solve is enough; the volume constraint makes the problem punish half density by itself). Called LWS.
- Ferrari, Sigmund, "A new generation 99 line Matlab code for compliance topology optimization and its extension to 3D", arXiv 2005.05436v1: equations 1 (projection), 2 (filter), 3 to 7 (problem, stiffness law, gradient), 9, 10 and 11 (update). Called FS. Equation 8 there writes the chain in another order than the one derived in D4; D4 is used, and G1 decides.
- Amir, Aage, Lazarov, "On multigrid-CG for efficient topology optimization", the authors' version at structopt.net.technion.ac.il, doi 10.1007/s00158-013-1015-5: section 4.1 and example 5.2 (80 x 40 x 40 cells, 50 rounds, 18 iterations a round on average). Called AAL. The numbers of its figure 2 did not survive the conversion to text and are not used.
- The paper of the 88 line code could not be read: its host has a broken certificate, which was not worked around.
- In the repository: ADR 0305 and 0370 (numbers of `amg`), ADR 1713 amendment 6 (what `cg` with `ic_fill` holds), `hex8x`, `hex_box`, the solid case, its progress lines and the cancel tokens.

The program texts printed in FS and AAL are not used. The code is written from the equations.

## Design

- **D1, where it stands.** A new analysis `[layout]` of the solid case file, on a box mesh of Hex8. Constraints, loads, node sets and the one material are those the file has. Library: `rcfd_fem::layout`, which knows only a grid of equal cells.

  ```toml
  [layout]
  volume_share = 0.3      # of the block without its empty places; full places count
  smallest_wall = 0.004   # m
  rounds = 80             # default
  continue_from = ""      # the state file of a run that was stopped

  [layout.cases.pull]     # none given: one case with all loads
  loads = ["bearing"]     # names of [loads] and of [layout.forces]
  weight = 1.0

  [layout.forces.bearing] # a total force on a node set, with the moment it has about its own middle
  set = "seat"
  force = ["2 kN", 0, 0]
  at = [0.0, 0.0, 0.05]   # optional: the point it goes through
  moment = [0, 0, 0]      # optional, N m, added

  [layout.full.seat]      # box, cylinder, radius_band as a node set has them, or a closed surface file
  [layout.empty.bore]
  ```

  A cell belongs to a place if its centre does. Empty wins over full. Cells that touch a loaded node are kept full, unless they are empty.
- **D2, forces.** The nodes of the set get `f_n = F/N + w x (x_n - c)`, with `c` their mean and `w` from the 3 x 3 system that makes the moment about `c` exact. So force and moment are exact for any set of nodes that do not lie on one line; on one line a moment is refused.
- **D3, density to stiffness.** Each design cell has a number `x` in [0, 1]. The filtered field is `y_e = sum h_ei x_i / sum h_ei`, `h = max(0, R - distance)` (FS 2). It is projected by `H(y, eta, beta)` (FS 1) twice: `eta = 0.5` gives the part, `eta = 0.65` the part with a skin taken off. Stiffness `E_min + rho^p (E - E_min)` (FS 6), `E_min = 1e-6 E`. A full cell has density 1 in both, an empty cell has no stiffness at all, and nodes without a cell are left out.
- **D4, what is made small.** `J = sum w_l f_l . u_l` of the part **without its skin**; the volume is that **of the part**. A wall that vanishes when the skin is taken off costs volume and carries nothing, so it goes away. This is LWS 7.1 with the volume put on the part itself and not on the dilated one. The price: the smallest gap is not set, only the smallest wall. The loads do not depend on the density, so `dJ/d rho_e = -p rho^(p-1) (E - E_min) sum w_l u_l^T K0 u_l`, and `dJ/dx = F^T (H'(y) dJ/d rho)`, with `F` the filter matrix.
- **D5, the radius from the wall.** Derived here. For the cone `h` and a plate of half thickness `t`, the share of the weight inside is `2 C(t/R)`, `C(s) = s - s^3 + s^4/2`, since the cone's weight over a cut at `z` is `2 pi (1/6 - z^2/2 + z^3/3)`. The thinnest plate that keeps its middle at `eta = 0.65` has `t = 0.3646 R`. Its surface at `eta = 0.5` lies where `C(d + t) - C(d - t) = 0.5`, which gives a thickness `2d = 0.6868 R`. So `R = smallest_wall / 0.6868`. This is for a plate; for a rod and a corner it is tested and not derived. A wall below 3 cells is refused.
- **D6, the edge of the block.** Outside the block there is nothing, so its cells count as empty in the filter; else a wall along the edge could be half as thick. The exception is a face whose four nodes are all held along its normal, as a clamped wall or a plane of symmetry: there the outside is left out of the sum, so that the part goes on through it.
- **D7, the update** is FS 10 and 11 with the multiplier found by search so that the volume of the part is met, each trial with the filter applied. Move limit 0.2, later 0.1 and 0.05. The start is one density everywhere that meets the volume.
- **D8, the schedule.** The penalty goes 1, 1.5, 2, 2.5, 3 in the first half of the rounds with `beta = 1`, then `beta` = 2, 4, 8, 16, 32. The number of rounds is what the user wrote, so that the time is known. If a check shows that the steps of the schedule must be others, an amendment says so with the numbers of the run that showed it. No limit moves.
- **D9, the solve.** `cg` from the last solution of the same load case, to a relative residual of 1e-5, and 1e-8 for the final values. The element is the incompatible Hex8 of `hex8x`, because a wall of 3 cells that bends is too stiff by some percent with the plain one. All cells share one matrix `K0`, so no large matrix is stored.
- **D10, the preconditioner is chosen by T0.** The candidate written here is multigrid on the grid itself: cells are joined 2 x 2 x 2, also at an odd end; each coarse cell has the 24 x 24 matrix `sum P^T K P` of its eight parts, so the coarse levels are exact Galerkin levels; one or two damped Jacobi steps with 3 x 3 blocks before and after; Cholesky on the last level. Held and unused components are masked in `P`.
- **D11, threads.** The product goes over layers of cells, first the even and then the odd ones, each pair of node layers on one thread. Sums go over fixed pieces. The bits do not depend on the number of threads.
- **D12, what the user sees.** Before the first round: cells, unknowns, memory, and the time expected, from a timed cycle. After each round one line: round, `J`, volume, change, iterations, seconds, time left. It uses the way of F-1639, so it is on the command line, in the log and in the status stream.
- **D13, a stop keeps the last round.** After each round the file `layout.state` is written beside the old one and then renamed: the numbers `x`, the displacements and the round. A stop of a project run ends after the round and writes all files. A killed `rcfd solid` leaves `layout.state`. `continue_from` goes on with it, or with all rounds done only writes the files. It is refused if grid, places, loads or numbers of the case differ.
- **D14, the end.** The part (`eta = 0.5`) is solved once more for each case. The report has the compliance of each case, for the part and without its skin, for the full block as a measure, the volume, the mass, the share of cells of half density, and the loop's history. `layout.vtu` has the density of each cell. The report says: "This is the start of a design and not a finished part. Stress, buckling, fatigue and contact were not looked at."
- **D15, refused by name.** Another mesh than a Hex8 box, longest over shortest cell edge above 2, more than one material or one that is not isotropic and elastic, a prescribed displacement other than zero, loads by weight or spin (they change with the material taken away), every table that is not named in D1, a volume share that the full places exceed, a load on a node without a cell, a block that is not held.
- **D16.** A case without `[layout]` keeps every byte.

## How F-1664 fits in later

- **Mould direction.** The way from `x` to `rho` is a chain of steps, each with a forward map and its transpose for the gradient. A mould step (what lies above a cell along the pull is not less dense than below) goes between filter and projection as one more step. Nothing else sees it. The grid may then have to stand along the pull, which the box can.
- **Heat.** `f_l` becomes `f_l0 + sum E(rho) a dT g_e`, with one constant vector `g_e` per cell. The gradient gets `2 u . df/d rho`. The solver is unchanged. The sum may then have either sign, for which D7 is not made; the update is one function of `x`, the gradients and the limits, and can be replaced.
- **Stress limit.** It needs a second solve with another right side and an update for several limits. The solver takes any right side.

## Checks

New tests only, hosted on Windows and Linux. "Slab" is a grid one cell thick, held across its thickness.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| G1 `dJ/dx` against central differences: 6 x 5 x 4 cells, two weighted cases, a full and an empty place, `beta` 4, penalty 3, 20 cells with a gradient above 1e-3 of the largest: largest relative difference | 1e-5 | acceptance | 1e-7 | 100 | code verification |
| G2 the same for the volume | 1e-5 | acceptance | 1e-8 | 1e3 | code verification |
| B1 two bars: slab 60 x 132 x 1, wall held, force along the wall at the middle of the far side: angle of each bar, by a line through the middles of the part from 0.2 to 0.8 of the distance | 45 +- 3 degrees | acceptance; derived: two bars at full stress have the volume `2 P L / (s sin 2a)`, least at 45 degrees | 1 degree | 3 | closed form |
| B2 beam: slab 90 x 30 and 180 x 60, same wall: `J` of the part | 3 % | acceptance | 1.5 % | 2 | mesh convergence |
| B3 B2: cells in which the two parts differ, over the cells of the part | 10 % | "the same layout"; a surface that moves by half a coarse cell on walls of 4 cells gives up to 25 %, so this asks for less | 5 % | 2 | mesh convergence |
| B4 B2: holes of the part, counted | equal | the same layout | equal | exact | mesh convergence |
| B5 no chequers: groups of 2 x 2 cells full on one diagonal and empty on the other, B1 and B2 | 0 | acceptance | 0 | exact | behaviour |
| N1 B2 coarse without filter and projection: such groups | at least 10 | the filter must be what helps (LWS 1.3) | 50; the incompatible element may lower it | 5 | negative control |
| L1 two cases: weighted `J` of the common part over that of each single-case part, under both | below 1 | acceptance | 0.7 | - | behaviour |
| V1 volume in every run here | 0.1 % | acceptance | 0.01 % | 10 | conservation |
| W1 smallest wall, 3D 32 x 16 x 16: share of the part's cells that no ball with diameter wall less two cells inside the part covers | 3 % | D5; corners stay uncovered | 1 % | 3 | behaviour |
| N2 W1 with `eta = 0.5` for the solve too, the same radius | above twice W1 | LWS 7.1 | 3 times | 1.5; the least certain | negative control |
| W2 a plate at the wall of D5: thickness of the part; and a plate one cell thinner has no cell above 0.5 without its skin | one cell; all | D5 | half a cell | 2 | closed form |
| P1 full places have density 1, empty places 0, a surface file as place | equal | D3 | equal | exact | behaviour |
| F1 `a . F b = b . F^T a` | 1e-12 | D4 | 1e-15 | 1e3 | code verification |
| F2 forces of D2: sum and moment | 1e-12 | D2 | 1e-15 | 1e3 | closed form |
| K1 product with densities against the matrix `rcfd_fem::assemble` makes of the same cells; `J` against its direct solve | 1e-12; 1e-7 | D9 | 1e-15; 1e-9 | 100 | code verification |
| K2 the cycle is symmetric: `a . M b = b . M a` | 1e-10 | needed by `cg` | 1e-13 | 1e3 | code verification |
| K3 iterations to 1e-8 on a grid twice as fine, layout of B2 in 3D, over those on the coarse one | 1.5 | AAL: mesh independent | 1.1 | 1.4 | cost |
| T0 the choice of D10, below | - | - | - | - | trial |
| T1 a real case, 96 x 48 x 48 = 221 000 cells, 3 cases, 60 rounds, hosted machine: time | 60 min | "some hundred thousand cells, 50 to 100 rounds" | 15 to 25 min | 2.4 | cost |
| T2 T1: memory of `rcfd_fem::layout` as it counts it, and that of the process | 1.5 GB; 4 GB | F-1632 | 0.4; 1.5 | 2.7 | cost |
| T3 T1: time over the one said before the start | 0.5 to 2 | D12 | 1.3 | 1.5 | behaviour |
| R1 a run stopped after round `k` and continued, against one that ran through: `x` | equal bits | D13 | equal | exact | behaviour |
| R2 1 and 4 threads | equal bits | D11 | equal | exact | behaviour |
| R3 a stopped project run and its files; the reason it gives | whole, with the round | D13 | as said | exact | behaviour |
| C1 a case file against the library call: `x`; the lines, the report, the sentence of D14 | equal bits; all | D1 | equal | exact | behaviour |
| X1 every refusal of D15 and D13, each at its key | all | D15 | all | exact | behaviour |
| K9 the existing tests, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |
| S1 second part: every edge of the surface is walked once each way, and the report of F-1571 takes it | all | acceptance | all | exact | behaviour |
| S2 second part: volume of the surface against that of the part | 1 % | the level is chosen for it | 0.1 % | 10 | conservation |
| S3 second or third part: `J` of a static Tet10 run on a mesh of it against the last round | 10 % | acceptance | 5 % | 2 | mesh convergence |

**T0, the trial.** Layout: a fixed lattice of bars with 30 percent of the cells, all others at 1e-6 of the stiffness, on 48 x 24 x 24 and 96 x 48 x 48 cells, one end held, one force. To a residual of 1e-6 from zero, on the hosted Linux machine: `block_jacobi`, `ic0`, `ic_fill` at level 1 and `amg` of the library with its own matrix, and the multigrid of D10 with one and with two steps. Noted: setup, iterations, time and the counted memory. **Rule:** of those with at most 2 GB on the fine grid, the one with the least time for a setup and three solves; within 20 percent of each other the one with less memory. If it is not the multigrid of D10, an amendment changes D10 before the other checks run.

T0 and T1 take longer than two minutes. They are `#[ignore]`d and run once on a branch that is not merged.

Planted fault MU1: the gradient leaves out the slope of the projection; G1 must fail. Planted fault MU2: the filter counts the outside of the block as part of it everywhere; W2 must fail.

## Decision

- All of the first part met: the first part is done, and the item partial until S1 to S3.
- T1, T3, B3 or W1 missed: partial, with the value, as an ignored `*_known_miss`.
- N1 or N2 missed: the check it belongs to proves less than was thought; the addendum says so and the item is partial.
- A miss of G1, G2, B1, B2, B4, B5, L1, V1, W2, P1, F1, F2, K1, K2, R1, R2, C1 or X1: not merged as it is. No limit is changed.

## Not covered

F-1664. Contact: its forces come in as loads. Weight and spin as loads. A smallest gap. Meshes that are not boxes: a body of another shape is a box with a surface file as empty or full place. Several materials. Buckling, stress and natural frequency. That the result is the best possible one: for a penalty above 1 there are many local best layouts, and LWS and FS say the same.

Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation): the volume on the part and not on the dilated one (D4), and a fixed number of rounds (D8).

## Amendment 1, 2026-12-31: how the tests measure, written with them and before any run

No limit is changed.

- **T0** counts the memory as the most the whole process held (`VmHWM`), one candidate per process, since the library's preconditioners do not count theirs. The setup of a library solve is a solve to a residual of 0.999, assembly included.
- **D3, D7:** a design cell at zero grows in the update as if it had 0.001, else it could never come back.
- **D15** also refuses a block with a piece that can move: cells that hang together by their faces must hold all six rigid motions at their nodes. `cg` would not end, or only by chance.
- **D12:** the time expected counts 15 iterations for each solve. T3 judges it.
- **B2** is the half of a beam on two supports: symmetry on one side, the force at its top, the support at the lower end, half of the volume, wall 4 mm on cells of 1 mm and 0.5 mm. `J` of the fine slab, half as thick, is doubled. B4 counts pieces of empty cells that do not reach the edge.
- **L1:** both forces act on the middle of the top of a slab of 48 x 48 cells whose lower side is held, one sideways, one down with weight 2.
- **W1:** the wall is 4 cells, so the ball has a diameter of 2. That is a weak test for so coarse a grid; W2 has walls of 8.4 and 12.1 cells.
- **rayon** becomes a dependency of `rcfd-fem`, where it was one of its tests only. `rcfd-linalg`, on which it depends, has it already.

## Amendment 2, 2026-12-31: after the first hosted run

Run 52876334571 (Linux) was the first with the library. No limit is changed. The values it gave are all in the results addendum.

**T0 chooses the multigrid of D10 with one step.** On 96 x 48 x 48 cells, for a setup and three solves:

| Preconditioner | Iterations of one solve | Time, s | Most memory of the process, GB |
| --- | --- | --- | --- |
| multigrid of D10, one step | 38 | 8.4 | 0.22 |
| multigrid of D10, two steps | 29 | 10.7 | 0.22 |
| `amg` of the library | 28 | 38.0 | 5.63 |
| `ic0` | 579 | 227.8 | 2.53 |
| `block_jacobi` | 2584 | 288.8 | 1.89 |
| `ic_fill`, level 1 | 370 | 311.9 | 3.64 |

**A fault of the design (D6, D17), found by B2.** `J` of the fine beam was 1.60 times that of the coarse one, B3 0.266. At the edge of the block the filtered field of a full block is 0.5, and it reaches 0.65 only 0.155 `R` deeper. So the part without its skin never touches the edge. Only the one layer of cells at a load was kept full. On the fine grid that layer is thinner than the gap, and the load hung on nearly empty cells. The same held beside a support of 2 mm, and would hold at a bore. The two changes:

- **D6** now goes by the cell whose mean is taken: if a cell face within `R` of it is held along its normal, all that is outside the block on that side is left out of its sum. Before, only the cells straight beyond the held face were.
- **D17, new:** all cells whose middle is within half of the smallest wall of a loaded node stay full, and not only those that touch it. The same goes for a node that is held in all directions and touches an empty cell, as in a bolt hole.

**Mistakes of the tests.** F1 looked for a full mean at a cell that the filter reaches the edge from (7 cells of 0.8, radius 3.3); the grid is now 13 cells high. W2 had 24 cells across a filter that reaches 18 to each side, which is no wide plate; now 40.

**L1** asks for a ratio below 1 and got 1.0000002 against the part for the sideways force alone: that force decides the part by itself, so the case says little. It stays as it is. **L1b** is new, registered here before its run: 1000 N sideways and 4000 N down, both with weight 1; limit below 1 against each single part; estimate 0.8.

**W1** (0.059 against 0.03) and **N2** (1.2 times against 2) were missed. The change of D17 acts on them too, since the force of that case stands on one node. They run again as they are.

## Amendment 3, 2026-12-31: the hold of the part, found with B2

No limit is changed. After amendment 2 (run 52880350218) F1, W2, L1 and L1b were met. B2 was worse, 2.10. The program built from this branch then ran the two beams of B2 as case files on the development machine, to find the cause:

- **The load was cut off in both grids.** `J` was 3800 and 3983 J, where the full block has 0.51 and 0.26 J. B2 compared two parts that carry nothing. The pads of D17 were too narrow for the filter, and the beam ended one cell before its foot in the corner of the block.
- **D17 now:** for the cells within `R` of a pad, or of a support that covers a part of a side, everything where no material can be is left out of the sum: the outside of the block on every side, and empty places. A side that is held as a whole (a clamped end, a plane of symmetry, the faces of a slab) stays under D6. The price: near a load or such a support a wall along the edge can be thinner, down to half of the smallest wall. The user documentation says so.
- **D18, new: the report says if a part carries nothing.** For each case it is looked up whether all loaded nodes are on pieces of the part that cannot move. The report has `carried`, and a warning says what to do if it is false.
- **D6, the first half of the rounds.** While the projection is soft (`beta = 1`), the outside of the block is left out of every sum. With D6 from the start the material went away from the edges and did not come back.

The two beams of B2 on the development machine, 80 rounds:

| Variant | `J` coarse, J | 2 x `J` fine, J | B2 | B3 | Holes |
| --- | --- | --- | --- | --- | --- |
| amendment 2 | 3799 | 7966 | 2.10 | 0.251 | 2, 3 |
| D17 as above | 1.188 | 1.211 | 1.019 | 0.132 | 2, 2 |
| with the change of D6 as well | 1.175 | 1.198 | 1.020 | 0.111 | 2, 2 |

The last is kept. With 200 rounds in place of 80 the fine beam ends at 1.199, so the schedule of D8 stays.

- **D12:** T1 needed 28 iterations for each solve on average, not 15. The time expected now counts 28. T3 judges it as before.
- **P1** also looks at D18: a part that carries its load, and one of which only the pads are left.

## Amendment 4, 2026-12-31: three misses, and W1b before its run

Runs 52890814171 (Linux) and 52890817209 (Windows) with the library of amendment 3 missed three limits, with the same values on both:

- **B3**: 0.111 against 0.10. `J`, the holes and the picture agree; the surfaces differ by about half a coarse cell.
- **W1**: 0.080 against 0.03, and **N2**: 1.07 times W1 against 2. A look at the part of W1 on the development machine: of the 130 cells that the ball leaves out, 124 have two or three free faces, so they are at its edges and corners. Cubes of 2 x 2 x 2 cells cover 99.3 percent of the part. With a wall of 4 cells the measure cannot tell an edge from a thin wall, with or without the skin rule.

The limits stand. B3, W1 and N2 become ignored `known_miss` tests, and the item is partial for them.

**W1b, new, registered here before its run:** the block of W1 with cells of 0.5 mm, so that the wall of 4 mm has 8 cells: share of the part's cells that no ball with half of the wall as its diameter, inside the part, covers. Limit 3 %. Estimate 1 %, margin 3. It does not replace W1.

The report also says why the rounds ended (`ended`: `rounds` or `stopped`), a name agreed on with F-1662.

## Addendum 1, 2026-12-31: results of the first part

Library of amendment 3. Runs 52890814171 (Linux, with T0 and T1) and 52890817209 (Windows); again after the change of the tests in amendment 4: 52894633854 (Windows) and 52894636403 (Linux). One value stands for both systems where they agree to the digits shown; else Linux first.

| Check | Measured | Limit | Met |
| --- | --- | --- | --- |
| G1 slope of the compliance | 2.1e-7, 1.9e-7 | 1e-5 | yes |
| G2 slope of the volume | 1.9e-10, 1.4e-10 | 1e-5 | yes |
| B1 two bars | 46.65 and -46.65 degrees | 45 +- 3 | yes |
| B2 `J`, fine over coarse beam | 1.0197 | 3 % | yes |
| B3 cells that differ | 0.111 | 0.10 | **no** |
| B4 holes | 2 and 2 | equal | yes |
| B5 chequers, B1 and B2 | 0 | 0 | yes |
| N1 chequers without filter | 124 | at least 10 | yes |
| L1 common part over the part for the sideways force; for the force down | 0.974; 0.259 | below 1 | yes |
| L1b (amendment 2) the same | 0.924; 0.453 | below 1 | yes |
| V1 volume, worst run | 9.5e-7 | 1e-3 | yes |
| W1 thin places, wall of 4 cells | 0.080 | 0.03 | **no** |
| W1b (amendment 4), wall of 8 cells | 0.033 | 0.03 | **no** |
| N2 without the skin rule | 1.07 times W1 | above 2 times | **no** |
| W2 plate at walls of 8.39 and 12.12 cells: thickness; one cell thinner | 9 and 13 cells; nothing left | one cell; all | yes |
| P1 full and empty places; a surface file as place | equal | equal | yes |
| F1 | 6.7e-16 | 1e-12 | yes |
| F2 force; moment | 2.1e-15; 2.5e-15 | 1e-12 | yes |
| K1 product; `J` | 1.5e-14; 2.1e-11 | 1e-12; 1e-7 | yes |
| K2 | 1.9e-16 | 1e-10 | yes |
| K3 iterations, fine over coarse | 71 over 71 | 1.5 | yes |
| T0 | one step of the multigrid of D10, amendment 2; the same order in the second run (10.1 s; next in library `amg` 38.6 s with 5.4 GB) | - | chosen |
| T1 221 184 cells, 3 cases, 60 rounds | 9.0 min (7.0 min with the library before amendment 2) | 60 min | yes |
| T2 counted; process | 0.27 GB; 0.24 GB | 1.5 GB; 4 GB | yes |
| T3 time over the one said before | 1.07 | 0.5 to 2 | yes |
| R1 stopped and continued, library and state file | equal bits | equal | yes |
| R2 1 and 4 threads | equal bits | equal | yes |
| R3 stopped project run | files whole, reason names the round, a second run goes on | as said | yes |
| C1 case file against library | equal bits; lines, report, sentence there | equal; all | yes |
| X1 refusals | 29 cases at their keys, 3 for the state file, 6 in the library | all | yes |
| K9 existing tests | 9 test files of the solid case, its projects and its sandbox: 0 failed on Windows; on Linux one that fails without this change too, below. All others run in the pull request | 0 failed | so far |

What the numbers say beyond the limits:

- **The first design was wrong, and only B2 showed it.** All other checks passed while the load of the beam hung on nothing (amendments 2 and 3). `carried` and its warning are there so that a user does not have to notice it.
- **The smallest wall is shown for a plate and not for a whole part.** W1 counts edges (amendment 4), N2 shows no gain of the skin rule in this measure, and W1b misses by a tenth. Whoever needs a wall must measure it in the result.
- **The part does not use all of the block.** In both beams the upper chord stays up to 3 mm below the edge of a block 30 mm high. More rounds do not change it. A block a little larger than the space, with the rest as an empty place, was not tried.
- **B1** is 1.65 degrees off, more than the estimate. Before amendments 2 and 3 it was 0.23 degrees. The cause was not looked into.
- The part of T1 has 5.7 to 6.6 times the compliance of the full block with 20 percent of its volume.
- The time said beforehand is rough for small cases: C1 was told 2 to 26 s and took 1 to 9 s.

**K9 on Linux.** `solid_nl_transient_f1144`, D1, compares the output bytes of 34 case files with recorded digests. On Windows all 68 are equal (run 52899953766), so those cases keep every byte (D16). On Linux 2 of 68 are, with this change (run 52898945669) and on `solid-cut-out` without it (run 52899956813), and the digests of those two runs are the same line by line. So the digests hold on Windows only. The test is not edited.

Planted faults, each alone in a hosted build (Linux): MU1 failed G1 with 3.4e-1 (run 52879022942). MU2 failed W2, where a plate one cell below the wall at the edge kept its middle (run 52880450581). Both ran once more against the library of amendment 3: MU1 gave 4.2e-1 (run 52897036108), MU2 failed W2 the same way, and F1 with it (run 52897061923).

By the decision above: B3 and W1 missed, N2 missed, S1 to S3 open, so the item is **partial**. Nothing that the decision holds back from merging was missed.

Size (actual): partial; 4; 4; 1; 700000

**For the lead: roadmap entries**

> F-1663: partial, ADR 1745. `[layout]` in the solid case file cuts a part out of a block by its loads. Missed: B3 0.111 (0.10), W1 0.080 (0.03), W1b 0.033 (0.03), N2 1.07 (2). Open: the smooth surface as a file with the report of F-1571 and the static run on it (S1 to S3), after PR 1531. The proposal is `docs/roadmap/proposals/1745-F-1663.json`.

> F-1663 is not in the roadmap yet; the proposal can be checked only after the items of ADR 1738 are entered.

## Addendum 2, 2026-12-31: registered checks beside the other solid work

Written after the merge of F-1669, F-1662 and this item on the finished solid work (branch `solid-trial-8`), before any of these checks was run. The merge made these decisions:

- **M1.** The stop of a project run is that of F-1662 (ADR 1744 D9), which reads how a run in rounds ended from its report. The own version of this item is dropped.
- **M2.** `rcfd solid --stop-file` ends a stopped layout with exit 7 and `stopped` in its reply, as a growing surface.
- **M3.** The estimate (ADR 1713) of a case with `[layout]` is the memory that D13 already tells, with the mesh and the base of every run. Without this it counted a direct factor of the whole block, which a layout never makes, and `--max-memory` (ADR 1750) would have refused runs that fit. The time is told when the rounds begin.
- **M4.** `[layout]` and `[growth]` in one case are refused by both. `[growth]` refuses bodies and contacts (ADR 1744 D11).
- **M5.** A contact solve leaves its factor to the next load (ADR 1751) before its last state is saved (ADR 1743).
- **M6.** The planted fault of F-1669, `solid_case_cheaper_f1669.mutation.patch`, stands at its new lines, since F-1661 changed the lines beside it. The fault itself is the same, line by line, and one run shows that L5 still catches it.

New test file `crates/rcfd-cli/tests/solid_layout_joint_f1663.rs`:

| Check | Limit | Estimate | Kind |
| --- | --- | --- | --- |
| J1 a layout of 40 rounds under `--max-memory 1GB`, stopped by a file and continued: exit 7, the reply says so; state and `.vtu` against a run without a stop | equal bytes | equal | consistency |
| J2 a block of 54 000 cells under 1 GB: a direct solve is refused, its layout is not; under 100 MB the layout ends with exit 9 and writes nothing | 3 of 3 | 3 | refusal |
| J3 `[growth]` with bodies and a contact | refused at both keys | yes | refusal |
| J4 `[layout]` with `[growth]` | refused at both keys | yes | refusal |

The tests of F-1660 to F-1663, F-1668, F-1669 and F-1671 and those of the contact solves run with it, unedited, once on Windows and once on Linux.

## Addendum 3, 2026-12-31: results of the joint checks, first round

Commit a62a051d5: the branch with F-1662, F-1663 and F-1669, before F-1672, F-1667 and F-1649 were merged. 68 test files on Linux (run 52904310759), the same and one more on Windows (run 52904308159).

| Check | Measured, both systems | Met |
| --- | --- | --- |
| J1 stopped and continued with a memory limit | exit 7, `stopped` in the reply, equal bytes of `layout.state` and `result.vtu` | yes |
| J2 memory | the direct solve under 1 GB is refused with exit 9. The test ended there, since it wanted the sentence of the estimate, and the watch on the memory had ended the check first (0.7 GB held) | open |
| J3 a growing surface on bodies with contact | refused at both keys | yes |
| J4 a layout and a growing surface | refused at both keys | yes |

- **J2:** the test now takes either sentence with exit 9, which is what the check asks for. Its other two parts, the layout under 1 GB and under 100 MB, have not run yet. They come with the next run of the whole branch.
- **Windows:** 240 passed, 2 failed: J2 and `d1_other_cases_keep_their_output_bytes` of `solid_nl_transient_f1144`, which was red before and waits for the maintainer.
- **Linux:** 234 passed, 4 failed: J2 and three files of hashes recorded on Windows (`sa_contact_f601_default_bits`, `sa_contact_f615_default_bits`, `sa_contact_project_f604_default_bits`), which stand in the list of tests that do not hold on Linux (`docs/investigations/f1311-linux-gate/skip-list.tsv`).
- **The planted fault of F-1669** at its new lines, after the merge of F-1672: caught by the same test as before, `l5_a_further_load_through_one_handle` (run 52913091194). `l7_a_further_load_with_friction` fails too.

## Addendum 4, 2026-12-31: results of the joint checks, whole branch

Commit d1cf17f74, 79 test files: F-1662, F-1663 (first part), F-1664, F-1669, F-1672, F-1667, F-1649, F-1673 and F-1674 together.

- **J1 to J4 are met on both systems.** J2 ran to its end this time: under 1 GB the direct solve is refused with exit 9 and the layout of the same block runs; under 100 MB the layout ends with exit 9 and writes nothing.
- **Windows** (run 52924152675): 291 passed, 0 failed, 56 ignored.
- **Linux** (run 52924155759): 288 passed, 3 failed, 57 ignored. The three are the hashes recorded on Windows of addendum 3.
- `solid_nl_transient_f1144` was left out of both runs; its recorded values wait for the maintainer.

## Amendment 5, 2026-12-31: registration of the second part, the smooth surface, before any code of it

PR 1531 (F-1571) is in main. The limits S1 to S3 stand as they were written. Branch `solid-layout-surface`, on `solid-trial-8` d1cf17f74.

### Design

- **D19, the key.** `output.surface = "part.stl"`, empty by default. The run writes the part as an ASCII STL in metres with one solid for each region, with all digits, so that equal points are equal bits. `build_mesh` with the family `surface` (ADR 1623) and `rcfd shape` read it as it is. Library: `rcfd_fem::layout::surface`.
- **D20, the surface is a level of the filtered field.** The points of the lattice are the middles of the cells, with one ring of points outside the block. Each box of eight points is cut into the same six tetrahedra along one diagonal (Kuhn), which fit together. In each tetrahedron the surface is one or two triangles between the points inside and those outside; a point of the surface belongs to an edge of the lattice and is made once. So the surface is closed and every edge has two triangles, whatever the numbers are (marching tetrahedra; the repository has them for pictures in `rcfd_post::iso`, ADR 0738, on another cutting and without places). The triangle looks from the inner points to the outer ones.
- **D21, inside or not.** A full cell is inside. An empty cell and the ring are outside. A design cell is inside if its field is at least the level. The field is that before the projection, which falls over several cells, so the surface has no steps; the projected density has nothing but steps.
- **D22, the level is found** so that the volume of the surface is that of the part, `sum rho V`, by halving between 0.05 and 0.95, to 1e-6 of the volume.
- **D23, walls that are known are cut where they are.** Between a cell and the ring the point lies in the middle, which is the side of the block. Where the two ends of an edge differ in the places of the case (`layout.full`, `layout.empty`), the point is found on the edge by halving with the rule of the place itself. So a bore is round to the accuracy of its chords, and a flat pad is flat. Between other cells the point is where the field, taken as linear, has the level; a full cell that is no place of the case (at a load) counts with its field, at least the level and 0.05. A point stays 1 % of the edge away from both ends, so that no triangle has no area.
- **D24, pieces.** Pieces that hang together along the lattice are looked at: one without a loaded node and without a full cell carries nothing and is left out, with a warning that gives their number and volume. Closed hollows stay and are counted, with a warning: no mould and no powder leaves them.
- **D25, holds and loads go along as regions.** A triangle on the side of the block or on an empty place belongs to each node set of a constraint or a load that contains the grid node nearest to its middle, among nodes that touch a cell that is not empty. The region has the name of the set; of two sets, both names joined with `_and_`. The rest of these triangles is the region `fixed`, and the surface that the loads have shaped is `free`. A set without a triangle is named in a warning. So the mesh of the file has the patches on which the next case puts its holds and loads.
- **D26, the report.** `layout.surface`: file, triangles, volume, level, regions with their areas, pieces left out, hollows, and the numbers of the report of F-1571 for the whole and for the region `free`, with the direction of the mould if there is one.
- **D27.** Without the key nothing changes, not a byte.

### Checks

New test files `layout_surface.rs` (library) and `solid_case_layout_surface_f1663.rs` (case file). S1 to S3 use the beam W1 (32 x 16 x 16 cells, 40 rounds).

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| S1 as registered; and the same for random numbers with random full and empty cells | all edges once each way; taken | acceptance | all | exact | exact by construction |
| S2 as registered | 1 % | acceptance | 1e-4 | 100 | conservation |
| S3 as registered: Tet10 on a mesh of the file, edges of one cell; the end held, the force spread over its region; `J` over that of the part | 10 % | acceptance | 5 % | 2 | mesh convergence |
| S4 a field that falls linearly along a slanted direction: largest distance of the points from the plane, over the cell | 1e-9 | D20, linear on every edge | 1e-14 | large | exact by construction |
| S5 a block with a round bore as an empty place: points of the bore, distance from the cylinder over the cell | 1e-6, but for those held 1 % from an end: 0.02 | D23 | 1e-9 | - | closed form |
| S6 a held side and a loaded square: area of the regions over the area that their nodes stand for | 1 +- 0.1 | D25 | 1.0 | - | conservation |
| S7 an island without load is left out; a hollow is counted | both | D24 | both | exact | behaviour |
| S8 a case file: the file is there, read by `named_surface`, closed, with the regions; the same bits as from the library, and with 1 and 4 threads; without the key the report and the files have the bytes of before | all | D19, D26, D27 | all | exact | behaviour |
| S1 of ADR 1746: the beam with a mould of 3 degrees, one and two sided, region `free` | undercut 0; least draft 0.9 of that asked | ADR 1746 | 0; **0.6 and 0** | - | acceptance |

**Told before the run: the draft half of the last check will probably be missed.** A small trial outside the repository swept five random boxes and cut them as in D20. No triangle was undercut. The least draft of a single triangle was 0.53 to 0.64 of that asked with one side, on 0.1 % of the area at most 0.75. With two sides, 4 % of the area had less than half of it, down to 0: where the two halves meet, one cell high. The report of F-1571 gives the least triangle. The limit stays; a miss is a known miss of F-1664.

Planted fault MS1: the point on an edge is made from its first end alone, so that two triangles no longer share it; S1 must fail.

Decision: S1 to S7 met: the second part is done. The four misses of the first part stay, so F-1663 stays partial.

Not covered: a smoothing of the steps at round full places that a coarse grid gives, a CAD body, and the choice of the case file for the static run, which the user writes.

Size (agent): partial; 1; 0; 0; 400000

## Amendment 6, 2026-12-31: after the first hosted run of the second part, before the next one

Runs 52931279697 (Windows) and 52932368858 (Linux), commit 3a2efcc99, with the same numbers to six digits:

| Check | Measured | Met |
| --- | --- | --- |
| S1 the beam, random numbers, a plane, a bore, an island | every edge once each way; taken by the report | yes |
| S2 volume | 6.0e-7 | yes |
| S3 static run | none: the mesher of tetrahedra gave up on the surface | **no** |
| S4 slanted plane | 9.5e-3 cells, limit 1e-9 | **no** |
| S5, S6, S7 | 6.2e-13 cells; 1.086 and 1.000; one piece left out, one hollow | yes |
| S8 | the files and regions are right; a distance from the bore that the test adds was 0.0875 cells; the threads were not reached | open |
| S1 of ADR 1746 | undercut 37 mm^2 with one side, 38 mm^2 with two, least draft 0 | **no** |

**Two causes in the surface.**

1. **The rim (D20).** The ring lay half a cell outside. The edges that run slantwise to it cut the side half a cell beside the place where the free surface arrives. So every rim had small triangles that look back under the part.
2. **Tiny edges (D23).** Points held 1 % from an end of their edge lie 0.01 cells apart about a point of the lattice. The normals of such triangles are noise. The remesher takes them for sharp edges, keeps the points, and the mesher of tetrahedra runs out of points beside them.

**What changes.** Limits stay.

- **D28, the sides are part of the lattice.** The outermost points of the lattice lie on the sides of the block. Their field goes on along the line through the last two cells; with a mould only along the pull, and across it with the value of the cell, since lines of neighbouring columns can cross and give an undercut. What the part covers of a side is cut out of the side and closes the surface. This replaces the ring of D20 and the half way of D23.
- **D29, short edges are drawn together.** An edge below 0.3 cells is drawn into one of its ends if the surface stays closed, a point of a rim (between a side, a named region and the free surface) stays on that rim, no triangle turns by more than 45 degrees from the mean of its sheet about the point or loses its area, and, with a mould, the normals keep their range along the pull. All points stay where D20 puts them; there are fewer.
- **D30.** The volume in the report is that of the surface that is written.

**Tests, not limits:**

- S4 did not except the points held by D23, as S5 does. That was a fault of the registration. The check stays as it was registered, as a known miss. Beside it a new one takes the held points out: they are fewer than a fifth, and off by at most 0.01 of the longest edge, 0.0174 cells.
- S8 measured the bore on all points within 0.1 cells of it, and so also on the free surface that ends there. It now takes the triangles of `fixed` inside the block. The limit of 0.02 cells stays.
- S1 also asks that no triangle is without area.
- S1 of ADR 1746 is split by one and two sides, since the causes differ.

**Seen in a trial program outside the repository, before the run:** the beam gives 4850 triangles in place of 9768. Its mesh with edges of one cell takes 0.9 s, with 0.7 cells 2.9 s. With one side there is no undercut and the least draft is 2.1 degrees of the 3 asked. **With two sides 22 mm^2, 2 % of the free surface, stay an undercut.** Neighbouring columns part at different heights, and the surface between them waves about the vertical there. So S1 of ADR 1746 will be missed for two sides, and for the draft (2.7 asked) also with one. Both are known misses of F-1664.

Planted fault MS1 stays, at its new line.

Decision as before; a missed S4 makes the second part partial with that miss named.

## Amendment 7, 2026-12-31: after the second hosted run of the second part

Run 52945518988 (Linux, 42aa8f1da and the printed values): S1, S2, S4, S5, S7, S8 are met, and with a mould of one side there is no undercut. Two checks failed.

**S6, area of the held side 1.125, limit 1 +- 0.1.** By D25 a triangle belongs to the set of its nearest node. Nodes on an edge of the block lie on two sides, so the held end went on for half a cell round the edge onto the four sides beside it: 288 cells in place of 256. That holds the part where the case does not. The first run had 1.086 only because the rims were cut slantwise.

- **D31.** A node on an edge of the block counts for the side into which its set goes on from there. A set that goes on into neither side, such as a line or a single node on the edge, counts for both, as before.

**S3, `J` of the static run over that of the layout 0.8247, limit 1 +- 0.1.** This is a miss and stays one. The mesher works now (9887 nodes), and a finer mesh does not bring the two together. By the trial program outside the repository, on the same beam:

| | `J`, J |
| --- | --- |
| the layout, with grey cells at its surface | 9.82e-2 |
| the same volume of only full and empty cells | 8.95e-2 |
| Tet10 on the surface, edges of 1, 0.7 and 0.5 cells | 8.09e-2, 7.71e-2, 7.70e-2 |

So the static run has converged and the layout is too soft: a grey cell counts with its density for the volume and with the third power of it for the stiffness (9 %), and steps of cells carry less than a smooth surface of the same volume (the rest). **The part is stiffer than the layout says, by a fifth here.** For a choice between layouts on one grid that does not matter; as a number for the part it does, and the documentation now says to take the static run.

- **S3b, new and set after these numbers:** the static run goes through, and its `J` is between 0.7 and 1.1 of that of the layout. It guards the way from the surface to the run and proves no accuracy.
- **S4** is met as registered (6e-15 cells): D29 draws the held points of the plane into their neighbours. So the known miss that amendment 6 announced for it is not needed, and its second form is taken out.

Decision: with S3 missed, the second part is partial, and that miss is named beside the four of the first part.

## Addendum 5, 2026-12-31: results of the second part, the smooth surface

Commit 633459490 with the printed values: Windows 52950943965, Linux 52953440992. In both 17 passed, 0 failed, 3 ignored, which are the known misses. The systems agree to 5e-4.

| Check | Measured | Limit | Met |
| --- | --- | --- | --- |
| S1 beam, random numbers with random full and empty cells, plane, bore, island, two moulds | every edge once each way, no triangle without area, taken by the report | all | yes |
| S2 volume | 1.6e-3 | 1 % | yes |
| S3 `J` of the static run over that of the layout | 0.824 and 0.825 | 1 +- 0.1 | **no** |
| S3b (amendment 7) | 0.824 and 0.825 | 0.7 to 1.1 | yes |
| S4 slanted plane | 6.0e-15 cells | 1e-9 | yes |
| S5 round bore | 6.2e-13 cells; no point held near an end | 1e-6 | yes |
| S6 held side; loaded square | 1.0000; 1.0000 | 1 +- 0.1 | yes |
| S7 island; hollow | one left out; one counted | both | yes |
| S8 case file | file, regions and bits equal to the library, with 1 and 4 threads; bore 6e-13 cells; nothing new without the key | all | yes |
| S1 of ADR 1746 | [addendum 2 there](1746-f1664-registration-a-part-cut-out-by-its-loads-can-be-cast.md) | | **no** |

- **Planted fault MS1** (one point for all edges that begin at a point of the lattice): S1 fails with 45 458 wrong edges (run 52937801771, on 42aa8f1da).
- **The first form of the surface** (amendment 5) failed S3, S4 and S8, the second (amendment 6) S3 and S6. Their numbers stand in amendments 6 and 7.
- **S2** is 1.6e-3 and not 6e-7 as at first, since D29 moves the surface a little. The report gives the volume of the file.

**Decision:** S3 is missed, so the second part is partial, and F-1663 stays partial with five misses.

Size (actual): partial; 2 further registrations (amendments 6 and 7); 0 heavy runs on the shared machine; 0 questions; bytes read not measured. The trial program outside the repository was run about fifteen times, for at most two minutes each.

**For the lead: roadmap entries**

> F-1663: partial, ADR 1745. `[layout]` cuts a part out of a block by its loads, and `output.surface` writes it as a closed smooth STL with a region for each hold and load, which `build_mesh` and `rcfd shape` read. Missed: B3 0.111 (0.10), W1 0.080 (0.03), W1b 0.033 (0.03), N2 1.07 (2), S3 0.82 (1 +- 0.1: the part is stiffer than the layout says). The proposal is `docs/roadmap/proposals/1745-F-1663.json`.

## Amendment 8, 2026-12-31: a surface with a bore does not mesh; before any hosted run of the repair

**Found by the study of ADR 1746, amendment 7** (run 52937267032, Windows, on 42aa8f1da): a block with a round bore gave a closed surface, and the mesher of tetrahedra gave up on it as it had on the first form. So S3, on a beam without places, says too little about "it can be meshed as it is". The two parts of that study, a bracket on a bolt and an L-shaped one, both fail.

**The cause, by the trial program outside the repository.** The surface has no fault: no triangle cuts another one, and it is a closed manifold. The recovery of the boundary in `rcfd_mesh::tetmesh` halves every edge of the surface that the tetrahedra lack. If the edge is a diagonal that is not the Delaunay one, the halves make thinner triangles whose edges are missing in turn, without end. ADR 1468 found this for flat faces and turns their diagonals. The triangles of a lattice, and the remesher, which turns edges to even out the number of neighbours, leave many such diagonals on faces that are nearly flat, and there ADR 1468 does nothing.

Three other causes were looked at first and are not the cause: folds of 180 degrees that a collapse of the remesher makes in one of the two parts (without them the mesher gave up as before), the short edges that D29 leaves, and halving at powers of two of the length instead of in the middle.

- **D32, `TetOptions::nearly_flat`**, in degrees, 0 and off by default. With it, the ways of today stop when the recovery has added 2 points for each point of the surface and 10 000. Then the surface is tried with the Delaunay diagonals of all pairs of triangles of one tag, if both new triangles stay within that angle of the larger of the two old ones, and only if that fails too do the ways of today go on to their end. So the mesh changes only where the recovery alone needed more points than that; the parts here need 2 to 944 for some thousands. (Without the early stop a try goes on to 100 points for each, and the first of the two parts had no mesh after six and a half minutes.) The points stay; between them the surface can move, and an edge of the shape between two badly shaped triangles can be cut off a little. `TetReport::edges_turned` counts it.
- `volume_mesh`, and with it `build_mesh` of the family `surface`, uses 40 degrees and says in the notes of the mesh that edges were turned. Keeping the edges of the shape that turn by more than 40, 78 or 100 degrees was tried: then up to five of the six trials failed.

In the trial, without the refinement, both parts mesh with edges of 1.4, 1 and 0.7 cells, with 2 to 204 points added on the surface; before, the mesher stopped at 10 000 and more. The limits below were written after these six trials. Then `volume_mesh` itself, with its refinement, meshed both parts with edges of 1 and 0.7 cells in 21 to 107 seconds, with 142 to 284 edges turned, the volume 0.2 to 0.7 % too small and no face above the limit of 85 degrees. So S9 confirms on both systems what the trial has shown.

| Check | Limit | Source | Estimate | Kind |
| --- | --- | --- | --- | --- |
| S9 the two parts, cut out by their loads: `volume_mesh` with edges of one cell and of 0.7 cells | all four give a mesh; its volume within 1 % of the surface; a patch for each region | "it can be meshed as it is" | all; 0.7 % | behaviour |
| S10 a beam of S1: `volume_mesh` and the same call with `nearly_flat` 0 | equal cells and points, no edge turned | D32 | exact | behaviour |

Planted fault MS2: the try with turned edges gets the surface as it is given. S9 must fail.

If S9 is missed, the case is named and the documentation says so.

## Addendum 6, 2026-12-31: results of the repair of the mesher

S9: Windows 52975610066, Linux 52975614580. S10: Linux 52978175541, Windows 52982992383, on 06e911abb with the printed values.

| Check | Measured | Limit | Met |
| --- | --- | --- | --- |
| S9 the part with a bore, edges of 1 and 0.7 cells | a mesh in both; volume off by 3.3e-3 and 1.7e-3; a patch for each region | a mesh, 1 %, all | yes |
| S9 the L-shaped part, the same | a mesh in both; 6.6e-3 and 3.3e-3; a patch for each region | the same | yes |
| S10 the beam | equal meshes, no edge turned | equal | yes |

- **MS2** is caught by both tests of S9 (run 52978502966).
- **S10 failed at first through its test**: that had another beam than the one of S1, and the mesher gives up on it without the new option, in both runs of S9. The test now has the beam that is registered; the limit is as it was.
- The tests of the mesher, of ADR 1468 and of `build_mesh` that are on `main` pass in both runs of S9.
- **It does not repair every surface.** The study of ADR 1746 wanted twelve more meshes of parts of its own. On one the mesher gave up, and on another the test reached its limit of an hour, most likely in the mesher as well. Another edge length can help; the documentation says so.

The decision of addendum 5 stands: partial, for its five misses. S9 and S10 add none.

Size (actual): partial; 1 further registration (amendment 8); 0 heavy runs on the shared machine; 0 questions; bytes read not measured.

## Amendment 9, 2026-12-31: `output.surface` is read outside the schema

D19 had put the key into the settings of the solid case file, as a field of `[output]` that is always there. That changes the settings text, the hash and the schema of every solid case, which `solid_keys_in_schema_f1074` (G1 and D1) holds. No run of the second part is recorded with the file of that test. Found by reading at the merge of batch 54, before a run.

The key is now read from the case file itself, as `mesh.element_order` is, and the settings of a solid case are those of main again. What the key does, its two refusals and all limits stay. A value that is no text is refused at the key. The checks of S8 and X1 and `solid_keys_in_schema_f1074` have not run on this form yet; the pull request runs them.

## Amendment 10, 2027-01-01, before its code and any run of its checks: the block from a file

The pull request check 53186850159 is red in an existing test: `build_mesh_solid_f1097` (ADR 1012, S2) writes the mesh of every solid case of the repository to a file and builds the case from that file. D15 refuses `[layout]` with every mesh from a file, so `solid_cases_si/layout_block.toml` and the example of the guide fail there. The test is right: a project keeps its meshes as files, and `[layout]` had no use in it.

- **D33.** With `source = "file"` in `[mesh]`, `[layout]` takes the mesh if it is a box of `hex8` as the generator makes it: one block of cells, the same numbers of nodes and cells, the same places bit for bit. Any other mesh is refused at `mesh` with the words of D15. The file is not turned or numbered anew.
- **D34.** The number of cells along each axis is counted from the nodes. The length of a side is the shortest decimal number that gives every node of that side its bits. From the origin 0 that is the length itself. From another origin more than one length can give the same nodes, and the result can then differ in the last digits from that of the generator.
- Cases on the generator keep their way and their bits.

| Check | Limit | Source | Estimate | Kind |
| --- | --- | --- | --- | --- |
| F1 the bracket of C1 on the generator and on the file of the same mesh, from the origin 0 and from another: every file of the run, the report without the names of the files | the same bytes | D33, D34 | the same | code verification |
| F2 refused at `mesh` with the words of D15: one node moved by the last bit; two cells in the other order; one cell left out; a box of `tet4` | all four | D33 | all | code verification |
| F3 boxes with sides of 1/3, 0.1 and 2/7 m from the origins 0, 0.1 and -7.3: taken | all 27 | D34 | all | code verification |
| S2 of ADR 1012, unedited | pass | the red test | pass | unchanged test |

Planted fault MF1: the nodes are not compared with the box. F2 must fail.
