# ADR 1908: F-1852 registration: the body force across joined ends

- Status: registered 2027-01-02, before any code of F-1852. The runs below used programs that exist
- Item: F-1852
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1852-force-across-joined-ends`

Size (agent): small, one pull request; the change of the default is an item of its own

Brief: [docs/adr/briefs/f1852-force-across-joined-ends.md](briefs/f1852-force-across-joined-ends.md)

## What is wrong

A steady run of constant density in a piece with joined (periodic) ends, driven by a force, can carry different mass flows through its two ends. It was seen on slanted cells. The cause is another one.

The flux through a face gets a part from the pressure and a part from the force. Both are multiplied by `rAU`, the inverse of the diagonal of the momentum equation. On joined faces the pressure part takes the mean of the two cells. The force part takes the cell that owns the face. So the two fluxes of a pair differ by `(rAU_a - rAU_b) f . S` wherever the two cells differ. That needs no slanted cells: bricks of different size at the two ends are enough.

[ADR 0071](0071-wave33d-rotating-frame-foundation.md) found this in rotating frames and [ADR 0080](0080-wave36a-transient-seam-body-force-pair-mean.md) in the solver in time. Both gave the library a switch, `coupled_body_pair_mean`. In a steady case it is on only with the sources `rotating_frame`, `acceleration`, `actuator_disk` and `lorentz`. A case with `physics.body_force`, `solver.bulk_velocity` or buoyancy cannot set it.

## What it does to a result

Half a laminar channel, 0.6 by 0.5 by 0.6 m, wall at 1 K, a heat source of 0.05 K/s, force along x, `simplec`, `linear_upwind`. Bricks whose steps grow four times from one end to the other, 4000 iterations:

| Mesh | Sum of the pair / flow | Heat at the wall, W (put in: 0.009) |
|---|---|---|
| 10 x 10 x 2 | 2.6e-3 | 0.00787 |
| 20 x 20 x 2 | 8.8e-4 | 0.00860 |
| 40 x 40 x 2 | 2.8e-4 | 0.00887 |
| 20 x 20 x 2, equal steps | 1e-12 | 0.00900 |
| 2895 prisms and tetrahedra, 1000 iterations | 1.5e-5 | 0.00901 |

**Where the mass goes.** The sum over each cell, from the flux in the restart file of the 10 x 10 x 2 run: 7.457e-4 in one cell and below 2e-15 in every other. The one cell is the one that holds the pressure (`solver.p_ref_cell`). Nothing in such a case fixes the pressure, so the equation has no solution for a surplus and leaves it in that cell. The slanted mesh shows the same: -4.125e-6 in that cell, below 4e-11 elsewhere.

**So the result depends on that cell.** With `p_ref_cell` at 0 the mean velocity of the 10 x 10 x 2 run is 0.970 m/s, at 95 it is 0.900. No user expects that from a pressure reference.

More iterations and tighter solves do not help, a finer mesh does. `simple` has it (2.2e-3) and `bulk_velocity` too (7.1e-4). The same force given as a source of `type = "acceleration"` has a sum of 0 and the right heat on the uneven and on the slanted mesh. That source also switches on the wall pressure treatment (`wall_pressure_trapezoid`), so it does not prove which of the two does it. Row P5 does.

## Decision

- **D1, the warning (part 1, no result changes).** A steady run of constant density looks at each pair of joined patches when it ends. Said if the sum of the two flows is above 1e-3 of the largest flow through a pair. Not judged: a pair flow that is rounding, below 1e-9 of the largest face flux. One `warning` event with `kind = "joined_flow"`, the sentence in `reason`, and `joined_flow` in the `finish` event. It names the key of D2, and the cell of `p_ref_cell` if no side fixes the pressure. State and exit code stay. The flows come from `FvGeometry::joined_flows`, the function that the heat notice of F-1850 uses, with the same text in both branches.
- **D2, the key (part 2).** `solver.periodic_body_force = "owner" | "pair_mean"`, default `owner`. `pair_mean` sets `coupled_body_pair_mean`. It is for `simple` and `simplec` of constant density. Refused at the key, as nothing reads it there: other algorithms, `fluid.density`, `multiphase`, `solver.frozen_flow`, `mesh.overset`, and a mesh without a periodic pair. The default does not enter the hash of the case.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| P1 | uneven bricks with `pair_mean`, `simple` and `simplec`, `body_force` and `bulk_velocity`: sum of the pair over the flow, and the largest sum over a cell over the flow, the cell of the pressure included | 1e-9 | the pressure solve; equal bricks reach 1e-12 | 1e-12 | 1000 | code verification (balance) |
| P2 | the same with `p_ref_cell` at 0, 5, 95 and 199, `pair_mean`: largest difference of the velocity over the largest speed | 1e-8 | the place of a pressure reference has no meaning | 1e-10 | 100 | code verification |
| P2o | P2 with `owner` | above 1e-2 | 7 % measured above | 7e-2 | 7 | code verification (control) |
| P3 | P1 with `body_force`: heat at the wall against the heat put in | 1e-6 | balance; 1e-8 seen with `acceleration` | 1e-8 | 100 | code verification (balance) |
| P4 | P1 with `body_force`: largest difference of the velocity along x over the largest speed | 1e-8 | the flow does not change along x | 1e-10 | 100 | code verification |
| P5 | the key against `type = "acceleration"`, force along the channel: largest difference of the velocity over the largest speed | 1e-8 | no wall lies across the force, so the wall treatment has nothing to do | 1e-10 | 100 | code verification |
| P5t | P5 with a force that also pushes against the wall: the differences between the key, the source and today | reported | what the wall treatment adds | not stated | not stated | code verification (comparison) |
| P6 | slanted bricks (40 degrees along the flow), `pair_mean`: the sums of P1 | 1e-9 | as P1 | 1e-12 | 1000 | code verification (balance) |
| P7 | equal bricks, `pair_mean` against `owner`: largest difference of the velocity over the largest speed | 1e-9 | both cells have the same `rAU` but for rounding | 1e-12 | 1000 | code verification |
| P8 | the key absent against `owner`, uneven and equal bricks, and `baseline_hashes` | equal bits | nothing is read | equal | exact | unchanged default output |
| P9 | each refused combination | an error at the key | D2 | all | exact | code verification (behaviour) |
| W1 | the warning on uneven bricks with `owner`; its event, `reason`, the key and the cell | said once | D1; 2.6e-3 | said | 2.6 | code verification (behaviour) |
| W2 | no warning: uneven with `pair_mean`, equal bricks, a flow at rest | silent | D1 | silent | exact | code verification (behaviour) |
| W3 | the sentence where a side fixes the pressure | names no cell | there the surplus leaves through that side | none | exact | code verification (behaviour) |

P7 is not equal bits: the two `rAU` are equal only to rounding, and a mean of them is a further rounding. The default is what keeps its bits.

**Planted faults.** The joined face takes the `rAU` of the other cell in place of the mean: P1 must fail. The warning measures the flow through the pair and not the sum: W2 must fail.

## The same part elsewhere

- **In time** (`piso`, `pimple`): the same term is there. `solver.periodic_ddt_correction = true` sets the mean; without it the fault is there (ADR 0080). `physics.body_force` is refused in time, so it takes buoyancy or a source to meet it. Not changed here.
- **Gas** (`varden.rs`): the force part of the face flux takes the cell that owns the face too, on main. The work on joined ends of a gas (F-1831) gives those faces the mean. Not changed here.
- Multiphase flow was not looked at.

## Decision rule

The item is done when P1 to P9 and W1 to W3 pass. A missed row is reported as missed; no limit changes after a run. If P2 or P8 misses, the key is not merged. The warning can be merged alone.

**The default.** `pair_mean` should become the default: with `owner` the answer depends on the place of the pressure reference. That changes results, so it is not done here. A branch that is never merged, `gate/f1852-default`, carries the other default, and the gate counts which existing tests change. The maintainer gets the count with the numbers.

## Sources

- The balance of the discrete flux: first principles, and ADR 0071 (C5) and ADR 0080 in this repository.
- The notice of F-1850 (ADR 1906) measures the same sum for the heat.

## Amendment 1, 2027-01-02, before the code was compiled or run

- **Two phases.** `vof.rs` takes the coefficient of the cell beside the face for its forces too, but the solver refuses a mesh with periodic patches, and so does the check of a case. There is nothing to cure.
- **Where else the two cells differ.** `rAU` depends on the flow as well as on the size of the cell. A turning zone (`type = "mrf"`) puts its force on the faces of a sector's sides, and the flow beside the two sides differs. It does not switch on the mean by itself. So such a case meets the fault also with equal cells.
- **What a new default can reach.** The default lives in the schema, so only tests that run a case can change. Tests of the library alone build the solver without the schema and keep their default. Found by a text search and by reading, in `crates/rcfd-api/tests`:
  - force along the flow and cells that differ: `wall_friction_balance_f1751`, `symmetry_face_value_half_f1762`, `corner_wall_f1754`;
  - turning zone and joined sides: `cyclic_partner_h1_w45c`, `fan_sector`, `frame_change_f1484`, `frame_motion_f1071`, `mesh_interfaces_f1030`, `mixing_plane_run`, `motion_diagnostics_f1077`, `mrf_cyclic_seams_w44c`, `residual_balance_f1428`, `revolved_sector_w45b`, `rotating_foundation`, `rotor_outlet_f1350`, `rotor_outlet_rule_f1345`, `simplec_wall_stall_f1428`, `w36b_limiter`;
  - a force and equal cells, where only the last digits can change: `baseline_hashes` (its channel cases), `component_diagonal_default_f738`, `component_diagonal_f738`, `init_methods`, `mhd`, `mixing_length_tree`, `periodic_pairs_f1029`, `physics_schema`, `points_across_seam_case_f1777`, `porous_inlet_f1444`, `realizable_a0`, `sources`, `steady_start_in_time_f1620`, `symmetry_sink_f1223`, `turb_models`, `turbulent_restart_f1314`, `wilcox_case_key_f1217`.
- The shipped fan passages use `type = "rotating_frame"`, which takes the mean already.
- **The branch with the other default** has to refuse the key only where a case writes it. Otherwise every run in time and every mesh without a pair would be refused.

## Amendment 2, 2027-01-02, before the code was compiled or run

**Equal bricks are not safe.** Another agent (F-1850) found it with a program that exists: a channel of 4 x 16 equal bricks with a porous block that touches one of the joined ends. The resistance of the block is in `rAU`. The flows differ by 2.9e-3 of the flow. Read from the restart file, the whole surplus (1.199e-5) is again in the cell that holds the pressure, and below 3e-15 in every other cell. With the block in the middle, away from both ends, a smaller surplus is left, 1.3e-4.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| P10 | 10 x 10 equal bricks with a porous block that touches one end, `pair_mean`: the sums of P1 | 1e-9 | as P1 | 1e-12 | 1000 | code verification (balance) |
| P10o | the same with `owner`: the sum of the pair | above 1e-4 | 2.9e-3 in the similar case above | 1e-3 | 10 | code verification (control) |

The decision rule now reads P1 to P10. The page on the key gets the porous block as a second way to meet the fault.

## Results by hand, 2027-01-02

The program of 937984cef (Windows, one thread; the log shows that its crates were compiled from this branch), with the case texts of the rows. The tests themselves run with the checks of the request.

| Row | Limit | By hand |
|---|---|---|
| P1 | 1e-9 | pair below 4e-17, cell below 2e-16, in all four |
| P2 | 1e-8 | 2e-13 |
| P2o | above 1e-2 | 0.008, 0.053 and 0.121 for cells 5, 55 and 99; the largest counts |
| P3 | 1e-6 | below 1e-10, `simple` and `simplec` |
| P4 | 1e-8 | 6e-11 and 7e-11 |
| P5 | 1e-8 | 7e-11; the key moves the velocity by 2.8 % |
| P5t | reported | key against source 7e-11, either against today 2.8 %: here the wall treatment adds nothing |
| P6 | 1e-9 | pair 4e-17, cell 4e-14 |
| P7 | 1e-9 | 2e-11 |
| P10 | 1e-9 | pair 0, cell 3e-13 |
| P10o | above 1e-4 | 3.2e-3; the heat at the wall is 3 % short |
| W1 | said | said, with the key and cell 55 |
| W2 | silent | silent in every run with `pair_mean`, with equal bricks and at rest |
| W3 | no cell named | none named; the pair differs by 2.2e-3 and the surplus leaves by the open side |

P8 and P9 were not run by hand.

**P5t answers the open question.** The `acceleration` source gives the right flow because it takes the mean, not because of its wall treatment. In `simplec` today's default already balances the force at a wall (ADR 1539). `simple` was not compared.

**A finding beside it: `bulk_velocity` does not settle on this channel.** The velocity swings without end, and `simplec` ends in a divergence: after 924 iterations with equal bricks, in the program of main to the same iteration, and after 5139 with uneven ones and the key. So it is neither this fault nor the key. It settles with ten times the viscosity. With `alpha_u = 0.5` or `upwind` the heat is right, but the residual still does not fall. P1 holds in every iteration, so its two `bulk_velocity` runs now take 300 iterations in the test and not 4000 and 6000; the limit stays. The cause was not looked for.

## Amendment 3, 2027-01-02, written after the rows by hand

**The run's sentence must fit equal bricks too.** P10o shows the fault with equal bricks and a porous block at one end, but the sentence of the run and both pages named only "cells that differ". They now name the resistance as well, and a row covers it:

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| W4 | the two runs of P10: with `owner` the run says so and names a porous zone and the key; with `pair_mean` it says nothing | said, silent | the limit of the notice, 1e-3 of the flow | gap 3.2e-3 (P10o by hand) | 3 | code verification |

**`bulk_velocity` on this channel: the cure exists.** F-1755 (ADR 1811) has the key `solver.bulk_velocity_control = "damped"`, which is not on main yet. It was run here with a program built by the lead on 2027-01-02 from branches that include flow-stack-0101 (#1843); it has that key and not the one of this record. Same cases as in the finding above, speed in m/s where the mean is 1:

| Case | `plain`, the default: change of the speed over the last 7 iterations | `damped` |
|---|---|---|
| equal bricks, `simplec` | diverged after 924 iterations | 3.5e-11 |
| equal bricks, `simple` | 2.0 | 5.9e-11 |
| uneven bricks, `simplec` | 28 | 1.3e-10 |
| uneven bricks, `simple` | 1.8 | 1.1e-10 |

So this channel is another case of F-1755, laminar this time, and needs no item of its own. The default residual still reads about 0.5 with `damped`, since it divides the rounding noise of the cross flow by itself. With `solver.residual_norm = "balance"` both `simple` runs end by their tolerance of 1e-9 after about 650 iterations; `simplec` keeps noise just above what that norm leaves out. The two `bulk_velocity` runs of P1 stay at 300 iterations until F-1755 is on main; then they may take the key, and the page on `bulk_velocity` gets one line on it.

**Both keys together, 2027-01-02.** Run with a scratch program that joins this branch (at fdea5f692) and flow-stack-0101. All runs have `damped` and hold the pressure once in cell 0 and once in cell 99. Heat is the heat at the wall over the heat put in; the last column is the largest change of the speed in any cell between the two places, with a mean speed of 1 m/s.

| Case | Key of this record | Heat at the wall | Change with the place of the pressure |
|---|---|---|---|
| equal bricks, `simplec` and `simple` | either | 1.00000000 | below 1e-10 |
| uneven bricks, `simplec` | `owner` | 0.8798 and 0.8780 | 8.8e-2 |
| uneven bricks, `simplec` | `pair_mean` | 1.00000000 | 1.2e-12 |
| uneven bricks, `simple` | `owner` | 0.8950 and 0.8937 | 7.3e-2 |
| uneven bricks, `simple` | `pair_mean` | 1.00000000 | 9.4e-11 |

With `pair_mean` the two ends differ by less than 1e-17 m^3/s, and every run has settled to 1.3e-10 over 7 iterations. So the two keys cure two faults that do not touch each other: `damped` makes the run settle, `pair_mean` makes what it settles to right.

**W4 by hand,** same program: `owner` says 0.32 percent and names a porous zone and the key; `pair_mean` says nothing.
