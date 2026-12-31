# ADR 1679: F-1594 registration: the compressible step on a moving mesh does less work and uses the threads it is given

Status: **REGISTERED 2026-12-27, written before any code of F-1594 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1594-compressible-moving-threads.md` ([the brief](briefs/f1594-compressible-moving-threads.md)). Rules: `docs/process/agent-rules.md`, version 10. Branch `compressible-moving-threads` at 56ed41d39, called the base.

Size (agent): partial; 0; 0; 1; 200000

## The acceptance, as the lead gave it

> Read the whole step and list where the time can go. Say what is serial and why, and what is computed again each step though it need not be. Results stay bit for bit the same for every thread count and against today's (baseline hashes never change). Use the pattern the pressure-based solvers already have, with the same serial limit for small meshes. Judge honestly which part of the step can gain at 4 threads and at about 100,000 cells. Checks: equal bits for 1, 2 and 4 threads with and without motion, plus a timing in the project's own timing form (F-1128 to F-1134, ADRs 1096 to 1100). Timing on hosted machines is noisy, so register a limit that this protocol can judge. Planted fault.

The complaint, in general words: a compressible run on a small mesh of tetrahedra with `deformation = "smoothing"` is slow and keeps one core busy with 4 threads given.

## The step, as read

`CompState::advance_moving`, in order. The milliseconds are **estimates by counting operations, not measurements**, for one thread and 105 000 tetrahedra (220 000 faces, 19 000 points); the bench of D6 measures them.

| Part | Where | Today | Again each step without need | ms |
| --- | --- | --- | --- | --- |
| stable step | `max_dt` | serial face loop | - | 4 |
| smoothing: solve | `smoothing.rs`: per direction up to 6 passes of assembly, CG with `Ic0`, gradients | on the pool from the limits of ADR 1473 | the matrix is that of the first mesh each time, only the right side changes | 700 |
| smoothing: diffusivity | the same | serial; with `inverse_distance` every face against every moving face | **all of it**: it belongs to the first mesh | 1; with `inverse_distance` some 1000 |
| smoothing: points | lists of the cells and faces round each point, then a fit | serial | **the lists** | 30 and 8 |
| moved mesh: geometry | `Mesh::compute_geometry` | serial | the faces of each cell | 25 |
| moved mesh: checks | `Mesh::validate`: sorts and searches the edges of every cell | serial | **all but closed areas, volumes and face directions**: the rest does not depend on the points | 110 |
| `FvGeometry::new` | weights, distances | serial | the addressing | 8 |
| swept volumes | `swept_volumes_cut` | serial | - | 13 |
| least-squares matrices | `ls_inverse` | serial | - | 5 |
| three stages | `flux_sum`: states, gradients, limiter, fluxes, update | **serial**: the face loop adds to two cells | - | 120 |
| changes, mass, shadow fields, monitors | `advance_moving`, `refresh` | serial | - | 10 |
| reports and writing | the case's own | serial | - | not counted |

So two things hold for the complaint. The compressible solver has no parallel loop at all, since F-1185 took up the pressure-based path only. And at a few thousand cells every loop of the project, the pressure-based ones included, stays on one thread by its limit (32 768 entries, 99 000 faces): **with the same limits a mesh of some thousand to some ten thousand cells will still use one core**, and gain by less work alone.

## Design

- **D1, moved mesh.** `Mesh::with_points`: the topology, the faces of each cell and the zones of a valid mesh are taken over, the geometry is computed as before, and only the checks that depend on points are made, in the same order with the same messages. `moved_mesh` calls it, so every moving mesh gains. The topological checks passed when the first mesh was built, and nothing can change the topology of a `Mesh` since.
- **D2, kept smoothing data.** `SmoothingPlan`: the diffusivity and the lists round each point. `MovingMesh` keeps it and makes it anew when the mesh, the classes or the method are others. `smooth_displacement` makes one for its call, as today.
- **D3, the flow step cell by cell**, as ADR 1131 and ADR 1473 D2 do it: where `run_serial` says so (32 768 entries, or one thread) today's loops over faces stay; else each face's flux is computed on the pool, and each cell adds the terms of its faces in ascending order, the order in which the loop over faces adds them. Likewise the gradients, the least-squares matrices and the sums of the stable step. States and stage updates write one entry each. The boundary states stay serial (few faces, and an error leaves the loop).
- **D4.** Swept volumes face by face on the pool, by a function of one face that `swept_volumes_cut` uses too. The fit of each point by `map_costly`, which exists for work of about a microsecond an entry and starts at 256 entries.
- **D5.** The shadow fields and the changes of a step in `comp.rs` by the same helpers. `dynmesh.rs` is not changed.
- **D6, the bench.** `crates/rcfd-api/examples/moving_compressible_bench.rs`, in the form of `large_mesh_bench` (ADR 1096): one line of JSON with the digest of the state and the times of the parts. A warped box of tetrahedra whose end wall moves; `small` 4374 cells, `large` 105 456. It uses only what the base has, so the same file builds there.

Not done: threads inside `rcfd-mesh`, which has no thread pool (geometry of the moved mesh, some 35 ms with `FvGeometry::new`); a kept `Ic0`, worth two or three of about sixty CG iterations.

## What can gain at 4 threads and 105 000 cells

By the estimates the base takes 1030 ms on one thread, and the tip 890. The smoothing solve goes at the 0.57 to 0.68 that ADR 1473 measured on 2 cores with 4 logical processors, the flow part at about 0.55; some 45 ms stay serial. That gives 0.62 for the tip at 4 threads over itself at 1. The solve is most of the step: threads bring a factor below 2 on such a machine, and no more follows while the displacement is solved anew each step.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| B1 | threads, motion | tetrahedra above the serial limit, one wall moving, one pressure outlet: 3 steps through `MovingMesh`, `moved_mesh` and `step_ale` at 1, 2 and 4 threads; state, mesh speeds, stable step | 0 values with other bits | tolerance table, bit-identity | 0 | exact | code verification |
| B2 | threads, no motion | the same mesh, `step`, with a limiter and first order; and a sector with coupled periodic faces | 0 | as B1 | 0 | exact | code verification |
| B3 | against today, mesh | `moved_mesh` against `Mesh::from_topology` of the same points: areas, centres, volumes, faces of cells | 0 | as B1 | 0 | exact | code verification |
| B4 | against today, errors | an inverted cell | the message of `Mesh::from_topology` | as B1 | equal | exact | code verification |
| B5 | against today, smoothing | `MovingMesh::points` with its kept plan against `smooth_displacement`, three methods, two poses each, the method changed on one technique | 0 | as B1 | 0 | exact | code verification |
| B6 | against today, all | digests of the bench, base at 1 thread against tip at 1, 2 and 4, `small` and `large` | equal | acceptance | equal | exact | unchanged default output |
| R1 | unchanged | unedited: `baseline_hashes`, and the tests of the pull request's check | pass | rule 3 | pass | exact | unchanged default output |
| T1 | threads | `large`, tip at 4 threads over tip at 1 | `<= 0.75` | the 4-thread limit of ADR 1473, V4M | 0.62 | 1.2 | unchanged default output |
| T2 | less work | `small`, tip at 1 thread over base at 1 | `<= 0.95` | tolerance table, run time, a stated budget | 0.80 | 1.19 | unchanged default output |
| T3 | one thread not slower | `large`, tip at 1 over base at 1 | `<= 1.05` | ADR 1473, V1 | 0.87 | 1.21 | unchanged default output |
| Q | rules | rustfmt, clippy, `process_report.py --check`, links, all mutation patches apply | clean | rules 7, 9 | clean | exact | code verification |

T1 to T3 follow ADR 1473: hosted, 6 jobs, base and tip built in each, 5 rounds with the order reversed every round, the median of each job's ratio of medians, digests compared in every run. A ratio inside one job does not see how fast the machine is, and the median of six jobs left 1.02 and 0.97 for equal code there; the margins are above that. Recorded, not judged: 2 threads, the base at 4, the parts. These runs need the lead's word.

### Planted faults

1. A cell adds its fluxes in the order of `cell_faces` instead of ascending: B1 must fail.
2. The kept plan is used without comparing the method: B5 must fail.
3. The volume check left out of `with_points`: B4 must fail.

All three are committed beside the tests.

## Decision rule

**done** when every row is met. Without T1 to T3 the item is **partial**. A value with other bits stops the change that made it. A missed time leaves the change in, as the bits are the same, and the item partial with the number.

## Open questions for the maintainer

1. For one prescribed translation the smoothed displacement is, but for rounding, the displacement of a unit motion times its size: one solve for a whole run instead of one a step, which would take away most of the step. It changes bits, so it cannot be the default without your word. (a) An opt-in key, as an item of its own; (b) leave it. **Recommended: (a).**
2. Meshes of 5 000 to 30 000 cells stay on one core by the limits chosen for loops of a few nanoseconds an entry; a flux takes some hundred. (a) A lower limit for the fluxes, measured first; (b) leave it. **Recommended: (a), after T1 to T3 have run.**

## Not covered

The layered and the remeshed piston beyond what they share; sponge and wall terms, which stay serial; the join that slides and deforms; reports and writing; more than 4 threads; several processes.

## Addendum 1: results (2026-12-31)

B1 to B5 are met on both systems (runs 52917205757 and 52917208443). The bench ran in 52973576151 (Windows) and 52973579928 (Ubuntu 24.04), one job per system with five rounds and a fixed order of base and tip. That is less than the protocol asks (six jobs, order reversed), so the times say which way it goes and are no judgement by the rule. B6 is met: within a system all digests are equal, base and tip, 1 and 4 threads.

| Id | Ratio of the run times | Linux | Windows | Limit | |
|---|---|---|---|---|---|
| T1 | `large`, tip, 4 threads over 1 | **1.10** | **1.25** | 0.75 | **missed** |
| T2 | `small`, 1 thread, tip over base | 0.954 | 0.950 | 0.95 | missed by a hair |
| T3 | `large`, 1 thread, tip over base | 0.984 | 0.976 | 1.05 | met |
| - | `large`, 4 threads, tip over base | 0.930 | 0.935 | - | |

One step of `large`, median, in ms:

| Part | base, 1 | tip, 1 | base, 4 | tip, 4 |
|---|---|---|---|---|
| points (the smoothing solve), Linux | 1342 | 1339 | 1591 | 1594 |
| moved mesh, Linux | 45.8 | 10.9 | 46.1 | 10.9 |
| flow step, Linux | 169 | 182 | 169 | 74.5 |
| points, Windows | 1421 | 1409 | 1938 | 1915 |
| moved mesh, Windows | 66.5 | 16.1 | 61.8 | 16.0 |
| flow step, Windows | 172 | 191 | 174 | 103 |

**What this item brings.** The flow step takes 0.41 to 0.54 of its time with 4 threads, and the moved mesh a quarter at any number. Both are the small part. The smoothing solve is 85 to 95 percent of a step, the estimate had 68, and it takes 19 to 36 percent *longer* with 4 threads than with one on these machines, on main too. So a whole run on 100 000 cells gains 6 to 7 percent at 4 threads and is fastest with one. On one thread the flow step alone is 7 to 11 percent slower than before.

What would help such a run is to solve less often: `[dynamic_mesh.smoothing] solves = "once"` (ADR 1685), whose gain is not measured yet, and a smoothing solve that does not lose with threads, proposed as a follow-up. By the decision rule the change stays, as the bits are the same, and the item is **partial**.
