# ADR 1744: F-1662 registration: a surface of a solid grows where the stress is high

Status: **REGISTERED 2026-12-31, written before any code of F-1662 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1662-surface-growth](briefs/f1662-surface-growth.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 14fd05ff7, the branch that joins the solid work, with the error estimate of F-1657 in it. Scope: ADR 1738.

Size (agent): partial; 1; 0; 0; 450000

Acceptance (the roadmap text of the scope): a named surface of an existing mesh moves outwards where its stress is above a target and inwards where it is below, within limits for the faces that stay, the smallest radius, the smallest wall and the largest move. A round hole in a plate under tension of 2 to 1 in two directions becomes the ellipse of axis ratio 2 to 1 whose edge stress is the same everywhere: the peak falls from 5 to 3 times the smaller tension within 5 percent, and the axis ratio is met within 5 percent. Two load states that need different shapes give a surface that serves both better than either alone. Every limit is held exactly. A cell that would turn over ends the round with its place. The result is repeated bit for bit. A planted fault is caught.

## What it stands on

- **F-1573 is not begun.** Its common part is built here as `rcfd_mesh::reshape`: points, edges and what holds each point go in, new places come out. It knows no finite elements and no stress, so F-1573 can use it on flow meshes. The lattice of control points, the wall layers and the case keys of F-1573 are not built.
- **F-1663** (branch `solid-layout`, not in this base) has a loop of rounds too. Asked for its way, and followed: a table of the case, `rounds`, `continue_from`, a first line with the size and a line for each round with `stage`, `round`, `rounds` and `seconds_left`, a state file written whole after every round, and `rounds`, `rounds_asked` and `history` in the report. New here is `ended`, the reason of the end, since this loop can end early.

## Design

- **D1, the table.**

  ```toml
  [growth]
  surface = "hole"            # a surface set (required)
  by = "von_mises"            # or "fatigue", with the table [fatigue]
  target = "300 MPa"          # with von_mises; without it: the mean over the surface
  target_safety = 1.5         # with fatigue; without it: the mean
  keep_volume = false         # true: the volume of the part stays, in place of a target
  rounds = 30
  even_within = 0.02          # ends when every free place is this near to the target
  stay = ["flange"]           # surface sets whose nodes do not move
  smallest_radius = "2 mm"    # 0 = no limit, as for the two below
  smallest_wall = "4 mm"
  largest_move = "5 mm"       # from the first mesh
  smoothing = "3 mm"          # default: 3 times the mean edge on the surface
  continue_from = ""          # growth.state of an earlier run

  [growth.cases.up]           # von_mises only; none = one case with all loads
  loads = ["pull"]
  ```

- **D2, a round** builds the case again on the moved mesh, with the sets as they were chosen on the first mesh, and solves it. So a pressure acts on the moved surface, a total force stays the same force, weight and conduction follow the shape. The value of a node is the largest von Mises stress over the cases, or 1 over its smallest safety against fatigue. Over the target it gives the ratio `q`.
- **D3, the step.** Derived here, no published law is used. A free edge under tension with a wave of height `a` and wave number `k` has the stress `1 + 2ka` in its valleys. Growth by `beta (q - 1)` changes `a` by the factor `1 - 2k beta`, so short waves grow without bound unless `beta` is about a cell. Instead the move `d` along the outward normal solves `(1 - r^2 L) d = r (q - 1)` on the surface, `L` its Laplacian and `r` = `smoothing`. The factor is then `1 - 2kr / (1 + k^2 r^2)`, which lies between 0 and 1 for every wave. The end does not depend on `r`, since `d = 0` only where `q = 1`. `q - 1` is cut to [-1, 1].
- **D4, where the surface ends.** A node that also lies on faces that do not move slides in them if they are flat, along the edge if two flat ones meet, and stays otherwise. A cylinder lets it slide along its generators by the same rule. Nodes of `stay` do not move at all.
- **D5, the mean as target** is weighted with the area and taken over the nodes that can move. With `keep_volume` the target is the number for which the volume after the move is the first one.
- **D6, limits.** `largest_move`: a node that would leave its ball is put on it. The other two are measured on the moved surface of every round, and a round that breaks them is not taken:
  - radius: 1 over the larger principal curvature, hollow or bulging, of a quadric fitted to the neighbours of a node in two rings;
  - wall: the way from a node of the surface along the inward normal to a wall that faces it within 45 degrees, as in ADR 1675 D4. A plane of symmetry counts as a wall, so there half the wall is given.

  Where a place breaks a limit, its source `r (q - 1)` is halved within the distance `r`, and the step is made again, up to 12 times; then the whole step is halved, up to 12 times. If nothing is left, the round moves nothing and the run ends. A first mesh that breaks a limit is refused with the place and the value.
- **D7, the inside.** Each component of the displacement from the first mesh solves a Laplace equation on the edges of the cells, with weights of 1 over the squared length, by conjugate gradients with one thread. Small cells so keep their shape better than large ones. Nodes on flat faces that stay slide in them; on other faces they stay. Mid-edge nodes inside are the middle of their edge plus what they were off it. The mesh depends only on the place of the surface and not on the way there.
- **D8, the cells.** `det J` at the nodes and at the points of the stiffness and mass rules, over the largest of the cell. Where it falls below a tenth of its first value the round is not taken and the run ends; the last good shape is written and the message names cell, place and round. A new mesh is the user's.
- **D9, saved.** After every round `growth.state` is written beside the old one and renamed: a line of JSON, then the places of the nodes. `continue_from` goes on from it with the same bits. It is refused with another mesh, other loads or other numbers of the case, by name; `rounds` and `even_within` may change. `--stop-file` and a stop of a project run end after the round with all files written and exit code 7, as F-1663 plans it.
- **D10, the end.** The files: the moved mesh as a native mesh file with the sets of the first (`growth.rcfdmesh` or what the format's ending is), which `[mesh] file` reads; the `.vtu` with the moved mesh, the move, the value over the target and the displacements; the report. It has `growth` with `rounds`, `rounds_asked`, `ended` (`even`, `rounds`, `limits`, `cell`, `stopped`), largest and mean value at the first and the last round, the volume, what each limit is at, the number of places held by a limit, and `history`. It says: "The surface was evened out for the loads of this case. It is not a proof of strength."
- **D11, refused by name:** contacts, ties, bodies, a cut-out, flat faces, shells, superelements, every other analysis than static and `[fatigue]`, a target beside `keep_volume`, a surface with no node that can move, a case without a load.
- **D12.** A case without `[growth]` keeps every byte.

## Checks

New tests only, hosted. The plate is a quarter of a square with a round hole of radius 1, half width 20, one layer of Tet10 thick, 24 cells along the quarter of the hole, tension 2 and 1 on its two outer faces, planes of symmetry, free in its thickness.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| E1 the first round: largest edge stress over the smaller tension, against 5 | 5 % | acceptance; the formula of the round hole, 3 S1 - S2 | 1.5 % | 3 | closed form |
| E2 the end: the same against 3 | 5 % | acceptance; the formula of the ellipse, S1 (1 + 2b/a) - S2 and its mirror, both S1 + S2 for a/b = S1/S2 | 2 % | 2.5 | closed form |
| E3 the axis ratio against 2 | 5 % | acceptance | 2 % | 2.5 | closed form |
| T1 two states, tension 2 to 1 and 1 to 2: largest stress over both, against that of the round hole | below 0.95 | the round hole has 5 in both; a rounder square must be better | 0.85 | 1.1; the least certain | behaviour |
| T2 the same against the ellipse for one state, under both states | below 1 | acceptance; that ellipse has 9 in the other state | 0.5 | 2 | behaviour |
| L1 largest move from the first mesh | `<= largest_move` (1 + 1e-12), reached | acceptance | equal | exact | behaviour |
| L2 smallest wall | `>= smallest_wall`, within 10 % of it at the end | acceptance | above | exact | behaviour |
| L3 smallest radius, limit 0.5 in the plate, where the ellipse has 0.35 | `>= 0.5`, within 10 % of it at the end | acceptance | above | exact | behaviour |
| L4 volume with `keep_volume`, by the quadrature of the cells | 1e-9 relative | acceptance | 1e-12 | 1000 | conservation |
| L5 nodes of `stay`: places | equal bits | acceptance | equal | exact | behaviour |
| G1 a first mesh that breaks the radius or the wall | refused, with the place | D6 | refused | exact | behaviour |
| Q1 the fitted radius of a cylinder and a sphere of the meshes used | 3 % | D6 | 1 % | 3 | closed form |
| C1 a target far below the stress on a coarse mesh: the run ends with cell and place, every cell of what is written is good | all | acceptance | all | exact | behaviour |
| F1 the plate with two states of `[fatigue]`, nothing and full load: smallest safety at the end over that at the start | at least 1.5 | both states are in proportion, so the peak decides: 5/3 | 1.63 | 1.09 | closed form |
| F2 the same: largest over smallest safety on the hole at the end | at most 1.08 | D1 | 1.04 | 2 | behaviour |
| R1 `reshape`: a displacement linear in the place, given on the outside of a uniform grid, inside | 1e-10 relative | exact for the uniform graph | 1e-13 | 1000 | code verification |
| R2 points that are held keep their bits; points on a skew plane stay in it | equal; 1e-12 of the size | D7 | equal; 1e-15 | 1000 | code verification |
| R3 no move | equal bits of all points | D7 | equal | exact | code verification |
| B1 the ellipse twice, and with 1 and 4 threads: places of the nodes | equal bits | acceptance | equal | exact | behaviour |
| S1 stopped after a round and continued, against one run | equal bits | D9 | equal | exact | behaviour |
| S2 a cut state file, another load, another mesh | refused by name | D9 | all | exact | behaviour |
| S3 a project run stopped by its stop file | exit 7, files whole, the round in the reason | D9 | as said | exact | behaviour |
| M1 a plain static case on the written mesh: largest stress on the surface against the report | 1e-9 relative | D10 | 1e-12 | 1000 | code verification |
| P1 one line for each round with its fields; the report | all | D10 | all | exact | behaviour |
| X1 every refusal of D11 at its key | all | D11 | all | exact | behaviour |
| K1 the existing tests, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

**Planted faults,** a patch each: (1) the surface moves the other way: E2 must fail. (2) the radius is not looked at after the step: L3 must fail.

## Decision

- E1 to E3, L1 to L5, B1, S1 or C1 missed: not merged as it is. No limit is changed.
- T1, F1, F2 or Q1 missed: partial, with the value.
- All met: partial until Linux and the whole test list have run in the pull request, then done.

## Not covered

- New holes and new layouts, which are F-1663. Meshing again when cells become bad.
- Contact and ties: the faces that touch would have to follow. Creep, plasticity and large displacements.
- That the result is the lightest or the strongest shape. An even stress is a rule of growth, not an optimum of a stated aim.
- With a limit at work the rest of the surface may stop before it is even: see D6.

Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation): the mean as target when none is given, 30 rounds, and that a bad cell ends the run.

## Amendment 1 (2026-12-31, after trials of the built program on the plates of the checks, before any run of a check)

No limit of a check is changed. The design changed where the trials showed a fault:

- **D6, `largest_move` and the wall are bounds of the smooth step.** Putting a node back on its ball after the step left a crease at the edge of the held places, and the stress there rose above that of the round hole. Now the step is the smooth one that respects the bounds, as a membrane over an obstacle, found by an active set.
- **D6, near a broken place** the source is halved up to 24 times, not 12. A place below a tenth of its step stays for the round, and the rest goes on. Before, one place at its smallest radius ended the whole run after 8 rounds.
- **D6, the wall is measured square to the wall it faces,** which is the way along the normal times the cosine between the two. A normal that leans a little made the way longer than the part is thick: a wall of 0.7998 passed for 0.8.
- **D10, a fifth end, `no_better`:** the free places came no nearer to the target in 10 rounds, by 1 % at least. The plate of E ends so, at 3.4 %. Its shape drifts slowly through the thickness, by less than the stress of these cells can tell. `history` has `uneven_where_free` for it.
- **D10, a warning** names the round after which the highest place was lower than at the end by more than 2 %. With limits at work the mean goes on falling while the held places rise.
- **D4, faces between two materials** hold the nodes inside like faces that stay.
- **D11** is kept as a list of the tables that may stand beside `[growth]`; every other is refused.
- **D9** does not notice when the content of a file that a table names, other than the mesh, has changed. The documentation says so.

What the trials gave, on Windows with the program and not with the tests, is an expectation and not a result: E1 5.03, E2 3.07, E3 1.996; T1 0.87; F1 1.64; F2 1.063; L2 0.8 to the last digits; L3 0.5004; L4 1e-13.

## Results 1 (2026-12-31, hosted: Windows 52896329109, Linux 52896332234, code of commit 3c7ea6438)

68 test files, those of this item and the existing ones near it. **Every check of this record except K1 holds on both systems.** The values are those of Windows.

| Check | Value | Limit |
| --- | --- | --- |
| E1 | 5.027 (0.5 %) | 5 within 5 % |
| E2 | 3.073 (2.4 %) | 3 within 5 % |
| E3 | 1.996 (0.2 %) | 2 within 5 % |
| T1 | 0.874 | below 0.95 |
| T2 | 0.503 | below 1 |
| L1 | 0.2 within 1e-15 | at most 0.2, reached |
| L2 | 0.8000000000000123 | 0.8 to 0.88 |
| L3 | 0.50039 | 0.5 to 0.55 |
| L4 | 3e-15 | 1e-9 |
| F1 | 1.636 | at least 1.5 |
| F2 | 1.063 | at most 1.08 |
| M1 | equal | 1e-9 |
| L5, G1, Q1, C1, R1 to R3, B1, S1 to S3, P1, X1 | hold | |

The ellipse ends after 26 rounds as `no_better`, at 3.4 % from even and not at the 2 % of the default. No check asks for that.

**Both planted faults are caught at their own assertion** (Windows): the surface that moves the other way at E2, the radius that is not looked at at L3.

**K1, existing tests, unedited:** Windows 278 passed and 1 failed, Linux 271 passed and 8 failed. None of the nine comes from this change:

- All eight test files print their digests. Each digest is the same as in the runs of the base without this change on the same system (b1300e28d, Windows 52885384944, Linux 52885396224).
- Windows, `solid_nl_transient_f1144` D1: two of 68 digests, both of cases with `cg`. The test hashes the error stream too, and `cg` writes lines about its progress there since F-1632. New values need the maintainer.
- Linux: the same one, and seven whose bytes were recorded on Windows. All eight are on the list of tests that the gate on Linux leaves out (docs/investigations/f1311-linux-gate/skip-list.tsv).

**Decision:** partial until the whole test list has run in the pull request.
