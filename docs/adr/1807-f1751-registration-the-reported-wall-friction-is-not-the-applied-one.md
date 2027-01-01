# ADR 1807: F-1751 registration: the reported wall friction is not the applied one

- Status: registered 2027-01-01, before any code of F-1751
- Item: F-1751
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1751-wall-friction`, from bde202011

Size (agent): small, one pull request

Brief: [docs/adr/briefs/f1751-reported-wall-friction.md](briefs/f1751-reported-wall-friction.md)

## The fault

In a steady channel driven by a given force the friction on the walls must equal that force. On tetrahedra the report does not show that, although the flow is settled.

Channel of height 1, periodic, `simplec`, `linear_upwind`, bricks split into six tetrahedra, 8 cells across, velocity residual 1e-8 (laminar) and at most 5e-7 (k-omega SST). The parts of the laminar friction were computed from the written velocity by a separate script, in percent of the force:

| part | size | in the momentum equation | in the default report |
|---|---|---|---|
| slope between wall and cell centre | 102.68 | yes | yes |
| change of the velocity along the wall, where the cell centre does not lie above the face centre | -2.68 | yes | **no** |
| transposed velocity gradient, read from the wall cell | -1.49 | no | **yes** |
| sum | | 100.00 | 101.19 |

So the equation balances and the report does not. It leaves one part out and adds one that is zero on a flat wall at rest. With a wall function both parts are multiplied by the viscosity of the wall function: the report is 14.3 to 15.8 percent above the force. On bricks nothing is off.

The first part is known since [ADR 1583](1583-f1447-registration-the-wall-shear-of-skewed-wall-cells.md), the second since [ADR 1313](1313-f1271-registration-the-wall-velocity-stress-in-loads-reports-and-wall-files.md). Each has a key, and each record looked at walls that turn. What was not seen: that both are needed together, on walls at rest, for every mesh of tetrahedra, and how large it is with a wall function.

    [solver]
    wall_loads = { stress = "wall_velocity", cell_offset = "corrected" }

With both keys: 100.00 percent laminar, 99.91 to 99.93 with SST. One alone gives 98.5 or 102.7 laminar.

These figures were made before this record. They are its cause and no test of it.

## Which outputs show friction

| Output | Viscosity | Follows both keys |
|---|---|---|
| reports `force`, `force_coefficient`, `moment`, components `total` and `viscous` | that of the momentum equation, wall function included | yes |
| the same, `viscous_molecular` | molecular, by its name | yes |
| `total_second_order` | molecular; refused with a turbulence model | yes |
| load on a solved body on a moving mesh | that of the momentum equation | yes |
| load on a solved rotating frame, wall of `[cosim]` | molecular; a turbulence model is refused | yes |
| `wall_shear`, `wall_y_plus` in `wall_<patch>.vtp` | molecular; refused with a turbulence model | yes |
| report and field `y_plus` | law of the wall in the turbulence model; it does not use the slope | no need |

`monitors.csv`, `monitors.json`, `report.html` and the text of the program show the reports, not values of their own.

## Design

- **D1.** No new key and no changed default. Whether both keys become the default is the maintainer's decision; this record prepares the list of the existing tests that would move.
- **D2.** A set-up hint, `SV327`, severity `info`: a report shows friction on a wall whose cells stand aside of their faces, and the two keys are not both set. "Aside" means that the way along the wall from face centre to cell centre, over the height of the cell centre, is at least 0.25 in the mean over the area of the patch. It is about 1 on tetrahedra and 0 on bricks and prisms that stand upright. The hint names the patch, the reports and the line to write. It says nothing for solvers that refuse the keys.
- **D3.** The docs say what the report shows on tetrahedra, when to set the keys, and that a periodic case with a turbulence model needs `turbulence.periodic_seam = { diffusivity = "pair" }` before its friction can balance.

## Checks

`crates/rcfd-api/tests/wall_friction_balance_f1751.rs`. Meshes: split bricks and a free mesh of tetrahedra, 8 cells across; 14 layers of prisms from y+ 1 at each wall with tetrahedra between them; bricks.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| B1 | laminar, split bricks and free mesh, both keys: friction over force, minus 1 | 1e-3 | settling at 1e-8 leaves far less | 3e-5 | not stated | code verification |
| B1c | the same, default | at least 5e-3 on split bricks | shows that B1 can fail | 1.2e-2 | not stated | code verification (control) |
| B2 | SST, split bricks and free mesh, both keys, `point_neighbours`, seam `pair` | 5e-3 | five times what was seen | 1e-3 | not stated | code verification |
| B2c | the same, default | at least 0.10 on split bricks | shows that B2 can fail | 0.15 | not stated | code verification (control) |
| B3 | SST with layers, both keys | 5e-3 | as B2 | 1e-3 | not stated | code verification |
| B4 | laminar, bricks: with both keys against default, relative | 1e-9 | nothing is aside of anything; the runs stop at 1e-9 | 1e-12 | not stated | unchanged default output |
| B5 | `force_coefficient` and `moment` of the run of B1: against `force`, by the arithmetic of their definition | 1e-3 | as B1 | 3e-5 | not stated | code verification |
| B6 | the hint: shown on both kinds of tetrahedra; not with both keys, not for `component = "pressure"`, not on bricks, not on layers, not with `compressible` | exact | D2 | | not stated | code verification (behaviour) |
| B7 | `baseline_hashes`, the case hashes, the existing tests of the rules | unedited, green | D1 | green | not stated | unchanged default output |

**Planted fault:** the sign of the change along the wall in the reports reversed. B1 must fail.

**The list:** a run-only branch in which both keys are on wherever they are allowed runs the tests of `rcfd-api`; every test that fails there and not without the change is on the list.

**Decision rule.** Done when every row holds and the list exists. A miss of B1, B2 or B4 leaves the item todo; any other miss makes it partial.

**Not claimed:** that the flow itself is right on tetrahedra. Its errors are F-1746, F-1747 and F-1752. A friction that equals the driving force says nothing about the speed.

## Amendment 1, 2027-01-01, before the first run: the number of the hint

The hint was registered as SV326. That number belongs to F-1745 (ADR 1801), so it is SV327 here, changed above as well. Nothing else changed.

## Note on the form, 2027-01-01

The lines "Size (agent)" and "Brief", the column "Margin" and the wording of the column "Kind" were brought into the form of `docs/process/agent-rules.md` after the registration. No check, limit, source or expectation was changed. The margins were not stated when the rows were registered.

## Amendment 2, 2027-01-01: first run

Hosted run 53069694939 (ubuntu): B1 to B5 hold, and so do the tests of B7 that were run (`baseline_hashes`, the rules of F-1570 and F-1649). B6 failed on the order of the names alone: the message says "ymax, ymin", the test wanted "ymin, ymax". The order means nothing to the reader, so the test now asks for both names.

## Amendment 3, 2027-01-01: the planted fault

Hosted run 53075607364 (ubuntu, run-only branch, since deleted): with the sign of the change along the wall reversed, B1 fails as registered, 5.35e-2 on split bricks against the limit 1e-3. B2 fails on both meshes (0.316 on split bricks, 0.207 on the free mesh) and B5 fails as well. B3, B4 and B6 hold, as they should: layers stand upright at the wall, bricks are not aside of anything, and the hint does not read the friction. B6 is the test corrected in amendment 2, so it is green for the first time here.

The list of tests is made by the run-only branch `gate/f1751-list`: every test binary of `rcfd-api`, both keys on wherever the case allows them. It cannot tell a test that writes the old value of a key from one that leaves the key out. The tests of the two keys themselves (ADR 1313, ADR 1583) can therefore appear on the list without being moved by a new default; they are marked there.

## Addendum, 2027-01-01: the list of tests that would move

**Runs (ubuntu).** 53076857533, branch `gate/f1751-list` (226d72bfb, since deleted): all 633 test binaries of `rcfd-api` with both keys on wherever a case allows them; 80 tests red. 53091259407, the same 55 binaries with a red test, on this branch without the change: 40 of the 80 are red there too, none else. So **40 tests move**.

**The more important result: a new default would also change the flow.** `stress` moves reports and loads alone. `cell_offset = "corrected"` also completes the momentum equation where nothing else does: with `upwind`, `central` and every other scheme without a gradient at `non_orthogonal_correctors = 0`, and with the coupled solver. That is described in the docs and in ADR 1583, and is meant. But "friction alone is reported better" does not hold for such cases. One runaway case of the tests now converges, another ends in NaN at iteration 47 where it ran to its cap.

**1. Moved because they read the setting itself (17).** They compare the setting with its default, or are controls that need the default. The list run cannot tell a test that writes the old value from one that leaves the key out, so some of these would stay green with a real new default.

| Binary | Tests |
|---|---|
| `wall_loads_key_f1271` | `the_key_is_the_setter`, `the_key_reaches_the_wall_of_a_coupling` |
| `wall_offset_case_f1447` | `k1_the_key_is_the_setter_and_reaches_every_solver`, `k1_the_key_reaches_the_wall_of_a_coupling`, `r2_the_forces_on_the_smoothed_mesh_agree` |
| `wall_velocity_consumers_f1271` | `h_the_reports_against_the_formula`, `l1_a_body_with_the_loose_coupling`, `l2_a_body_with_the_strong_coupling`, `l3_a_sliding_rotor`, `l4_a_rotating_frame`, `l5_the_wall_of_a_coupling`, `m_a_wall_that_turns_with_the_mesh`, `s_a_wall_that_turns_over_a_fixed_mesh` |
| `wall_velocity_stress_f1246` | `f_fast_rotation_against_the_discrete_closed_form` |
| `cosim_case_f444` | `k2_the_case_built_participant_starts_as_the_hand_built_one` |
| `wall_friction_balance_f1751` (this item) | the controls of `b1_…` and `b2_…` |

**2. Moved by friction, as intended (9).** Only a load, or a motion that follows the load, is different.

| Binary | Tests |
|---|---|
| `cosim_frame_case_f1440` | `s_the_participant_is_the_case_without_the_table` (forces 3.6e-2; velocity and pressure equal to 1e-14) |
| `f1145_wall_force_report_component` | `c1_…`, `c2_…` (7.2e-3) |
| `f870_time_march_b1`, `f885_check_h_outer_record` | the short runs of a pump, torque 2e-5 and 2e-4 off the record |
| `postprocessing` | `p4_wall_shear_and_y_plus_of_couette_flow` (the last digit) |
| `turning_wall_shaft_f1224` | `sa_…`, `sd_…`, `so_…` (speed of a shaft that the friction drives) |

**3. Moved because the flow changes (9).** All use `upwind` or `central` without a corrector, or the coupled solver.

| Binary | Tests | Change |
|---|---|---|
| `baseline_hashes` | `cavity_paths_match_registered_hashes` | the coupled cavity has other bits, same number of steps |
| `outer_criterion_keys_f692` | `b1_…` | bits |
| `wall_pressure_defaults_flip` | `x1_explicit_old_value_equals_the_old_default` | bits |
| `porous_edge_f1445` | `a7_a_strong_resistance` | `simplec` ends 1.7e-6 off |
| `pressure_mode_near_faces_f1346` | `e1a_the_whole_mesh_as_a_part` | growth factor in the fifth digit |
| `pressure_mode_notice_f1346` | `t1_…` | runs away at step 132, not 125 |
| `residual_growth_f1315` | `a5_…`, `a6_…` | **converges** after 226 iterations, where the test needs a run that does not |
| `w35b_steady_guard` | `a6_…` | **NaN at iteration 47**, where the test needs a run that reaches its cap |

**4. Not separated (5).** `si_solid_coupled` (3 tests), `six_dof_initial_rate_f1278` (`s1_…`) and `motion_mesh_bits_f1065` (`d2_…`) use `central` without a corrector and a body that moves. Load and momentum equation can both have changed; the log does not say which.

**5. Red without the change too (40).** 27 of them print exactly the same with and without it: solid cases, optimiser records, sliding meshes. **13 print something else with it**, so they would move too where they are green today: `f249_default_bits`, `f286_default_bits`, `f294_default_bits`, `f295_default_bits`, `f295_seam_diffusivity`, `f296_default_bits`, `f296_seam_diffusivity`, `f300_default_bits`, `f302_default_bits`, `f302_seam_diffusivity` (bits of turbulent channels), `f885_kept_gradient_lag`, and two of `naca0012_17_degrees_steady_f884` (lift 2e-4 and 2e-5 apart). Why these 40 are red on GitHub at all was not looked at; most compare bits that were recorded on another machine.

**What I take from it.** With gradient schemes the two keys repair the report and nothing else. Making both the default is a change of the flow for `upwind`, `central` and the coupled solver, edits at least one line of `baseline_hashes.rs`, and turns two runaway cases into other ones. `stress` alone as a default would not change a flow, but alone it is worse than the default in the laminar channel (2.7 percent too much, against 1.2). The decision is the maintainer's; my recommendation is to leave the default and keep the hint.

**Not covered:** other crates, and ignored tests. Also, the report does not follow `solver.periodic_gradient = "partner_cell"` (ADR 1825, addendum 3; F-1774).

**Checks.** In run 53091259407 (ubuntu) B1 to B6 and `baseline_hashes` hold on the final code of this branch.

**Decision, 2027-01-01.** The lead, on the maintainer's standing instruction of 2026-11-11 (take the recommendation): the default of `solver.wall_loads` stays as it is, and the hint SV327 stays. Ground: the list above, 40 moved tests, among them 9 whose flow changes and one steady run that then ends in NaN.

**Windows, 2027-01-01.** Run 53100720923: B1 to B6, `baseline_hashes` and the page of the case schema hold (commit 2549cb14b, before main was merged into the branch).
