# ADR 1587: F-1446 registration: why the duct with a resistance outlet blows up under simplec_boundary_compensation

Status: **REGISTERED 2026-12-26, written before any code of F-1446 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers `docs/adr/briefs/f1446-resistance-outlet.md` and follows `docs/process/agent-rules.md`, version 8.

Size (agent): partial; 1; 1; 1; 400000

"The key" is `solver.simplec_boundary_compensation = true`. "Z3" is the duct of `duct_diagnosis.rs`: 100 x 2 cells, 2 m, walls of symmetry, a fan inside, a fixed pressure at the inlet, a network outlet with `R = 1000 Q + 40000 Q^2`, both with `relax = 0.02`.

## What is known

[ADR 1572](1572-f1428-diagnosis-the-cells-beside-an-inlet-into-a-porous-zone.md), amendment 2: with the key Z3 ends with an error of 4e43 in the flow; without it, it settles. [ADR 0102](0102-wave41b-simplec-boundary-compensation-forward-vent.md), R2: with the key a forward vent with `K = 10` becomes non-finite at iteration 2767, `K = 2.5` settles; the rows of cells at the vent drift apart. So "blows up with the key on" has at least two known cases, and they need not have one cause.

## By hand

In a duct of uniform flow every iteration of `simplec` with the key moves the mean velocity by `rAtU` times the pressure that is left over, divided by the length: a time step of `9 h/u` at `alpha_u = 0.9`. The two lagged pressures then form a loop with the gain `g K r`, `K = d(p_out - p_fan)/du = 148 m/s`, `r = 0.02`, `g = 9 h/(u L) = 0.045 s/m`: 0.13. The map `[p += r(K u - p), u -= g p]` has the determinant `1 - r` and is stable up to a gain of about 4. **So the loop of the total flow should not blow up by this estimate**, and the resistance outlet is a suspect only. The others: the fan's jump inside (a change of its rise acts with `rAtU`), the duct without loss (any velocity profile is steady there), a mode across the rows, the inlet cell, whose inflow is lagged (ADR 0042) and which therefore has `rAtU = rAU`.

## Design

**Stage 1, observation, no limit.** Hosted, on a throwaway branch, with a probe that prints the flow, the pressures, the largest difference between the rows and between the columns over the iterations. Each case with and without the key.

- *Parts of Z3, one changed at a time*: the network outlet as a fixed pressure at the operating point; the fan as a fixed pressure at the inlet; both; the inlet as a fixed velocity; one row of cells; a porous jump added; `relax` 0.002 and 0.2; `alpha_u` 0.7; the key acting at the inlet alone and at the outlet alone (a switch in the throwaway branch).
- *Other outlets*, in a channel with walls at rest and a channel with symmetry walls, driven by a fixed velocity and by a total pressure: fixed pressure, vent with `K` 1, 2.5 and 10, opening, fan boundary, target mass flow; in a swirling ring: radial equilibrium at two swirl rates and in a rotating frame.

**Stage 2, the control.** The cause found is written down in an amendment, before its run, with the one change that removes only it.

**Stage 3, the list.** The solver's switch is turned on for every steady `simplec` case that does not write the key, by a switch in the throwaway branch. The six files that ran out of time and the 32 that were not run (list of F-1428) run with it off and on. Then every other test binary whose crate reaches the steady solver, with it on, and off where it fails. Shipped cases not run before: `cavity-re400`, `heated-cavity-ra1e3`, the two `-rotated` wing cases. What does not fit into the budget is named.

**A repair** is built only if it is small, acts only with the key on and moves no existing test. It gets an amendment, a test and a planted fault first. Otherwise it is proposed.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| Q1 | Z3 with the key and only the named cause removed: flow against the operating point after 6000 iterations | `<= 5e-3` | the registered limit of Z3 (ADR 0012, `duct_diagnosis.rs`) | 1e-6 | 1000 | solution verification |
| Q2 | the same run: patch pressure against `R(Q)` | `<= 1e-4` | the same | 1e-6 | 100 | solution verification |
| Q3 | Z3 with the key, nothing removed: flow error at iteration 6000, or the run is not finite | `>= 1` | negative control of Q1; 4e43 measured | 1e43 | large | code verification (negative control) |
| Q4 | the named cause put into a duct that settles without it: it no longer settles (flow error, or change of the velocity over the last 300 of 6000 iterations, relative) | `>= 1e-2` | negative control: the cause is sufficient | 1 | 100 | code verification (negative control) |

## Decision rule

Cause named: Q1 to Q4 met, on Linux and Windows. Done: that, and the list complete, each file run or named with its reason. Partial: the cause named and the list with gaps, or the reverse. If no single change meets Q1, the record says so.

**Planned mutation**, only with a repair: the repair taken out behind the key; caught by its Q1 test.

## Not covered

`piso`, `pimple` and `coupled` do not take the key. No default changes. The open room of ADR 1570 and the porous inlet of F-1444 belong to other work.

## Open questions for the maintainer

None at registration.

## Amendment 1, 2026-12-26: stage 1, and the control

Run 51928027868 (ubuntu-24.04, commit in the branch `gate-f1446`, 84 cases). It ran before this amendment; what follows was written before the runs it registers.

**Parts of Z3** (6000 iterations; the operating flow is 3.879e-2 m3/s):

| Changed | Without the key | With the key |
|---|---|---|
| nothing | settles, 3.879039e-2 | **blows up**, -1.7e42 |
| network outlet replaced by a fixed pressure | grows, 1.1 | bounded, 3.45e-2, rows differ by 5e-3 |
| fan replaced by a fixed pressure at the inlet | **blows up**, 1.3e79 | **blows up**, 1.7e40 |
| inlet with a fixed velocity | settles | settles |
| one row of cells | settles | **blows up**, 7e76 |
| a porous jump added | settles | settles |
| `relax` 0.2 | settles | 3.87957e-2, rows still differ by 2.7e-2 |
| `alpha_u` 0.7 | settles | does not settle, no blow-up |
| the key at the inlet alone | | settles |
| the key at the outlet alone | | **blows up**, -3.3e47 |

So: the network outlet is needed, the fan and the rows are not; the flow must be free to follow (not a fixed inlet velocity) and the duct without loss; and the key does it through the **outlet faces**.

**How it starts.** With the key the flow overshoots to 6.7e-2 at iteration 10, falls through zero at iteration 20 and is -0.43 at iteration 25. Each pass through zero throws it further.

**What I take from it.** The time step of `simplec` in a duct is `9 h/u`. The lagged pressure of the outlet and the flow form an oscillator: the pressure follows the flow with `r = 0.02`, the flow answers the pressure through that time step. By the matrix of "By hand" its swing dies by only `r/2 = 1 %` per iteration, while one swing lasts some 17 iterations. That estimate looked at small swings only. The start is a large one, the pressures begin at 0: the flow swings through zero, where `h/u` has no bound, and is thrown out. This is why it is a matter of the resistance outlet, of a duct without loss, and of a small `relax`.

The key takes damping away. In the flux of an outlet face it subtracts `(rAtU - rAU)` times the gradient of the old pressure, but **with the new boundary pressure in that gradient**. A change of the outlet pressure then acts there with `rAU`, not with `rAtU` as a change of any inner pressure does. Without the key it acts with `rAtU`: the flow answers the change of the pressure at once, not only its level, and that damps the oscillator. So without the key the duct settles by the side effect of a fault; with the fan replaced by a fixed pressure even that is not enough.

**The control.** The correction, on the faces and in the cells (`hby_a`), takes the old pressure with the **boundary value that belonged to it**, that of the iteration before. Nothing else changes, and nothing at a fixed point, where both values are equal. A change of the boundary pressure then acts with `rAtU` everywhere.

| Id | Check | Prediction |
|---|---|---|
| Q1, Q2 | Z3 with the key and the control | met |
| Q3 | Z3 with the key | as registered |
| Q4 | the key at the outlet faces alone, in Z3, which settles without it | does not settle |
| O1 (observation) | Z3 with the key, both lagged pressures started at the operating point | settles: the start is the trigger, not the operating point. If it does not, the oscillator itself grows and the account above is wrong in this point |
| O2 (observation) | Z3 with the fan replaced, key and control | not predicted |
| O3 (observation) | all channels and rings of stage 1 with key and control | settle where the key alone settles, with the same flow to 1e-8 |
| O4 (observation) | vent with `K = 10`, key and control | not predicted; a second cause is possible |

If Q1 or Q2 is missed the cause is not named and stage 2 starts again with another amendment.

**The other outlets, from the same run.** Every case that settles without the key settles with it: fixed pressure, opening, fan boundary, target mass flow and radial equilibrium. With the key also settle: vent `K` 1 and 2.5 (blow up without it), opening and fixed pressure behind a total-pressure inlet (blow up or drift without it), fan boundary behind a total-pressure inlet between symmetry walls. With and without the key fail: vent `K = 10` (iterations 2269 to 2919 with it, 91 to 107 without), target mass flow behind a total-pressure inlet between symmetry walls, and the ring in a frame that turns with the fluid (4 rad/s), with radial equilibrium and with a fixed pressure alike.

## Amendment 2, 2026-12-26: the control's result, and the repair

Run 51928806212 (ubuntu-24.04, branch `gate-f1446`, control as in amendment 1).

| Id | Measured | Limit | Met |
|---|---|---|---|
| Q1 | 3.879039179545e-2 m3/s, the operating flow to all printed digits | `<= 5e-3` | yes |
| Q2 | patch pressure 98.97817162123, as the fan's rise there | `<= 1e-4` | yes |
| Q3 | -1.7e42 | `>= 1` | yes |
| Q4 | the key at the outlet faces alone: -3.3e47 | `>= 1e-2` | yes |
| O1 | started at the operating point: **blows up**, 1.0e46 | | prediction wrong, see below |
| O2 | fan replaced: 4.342e-2 with a rest of 7e-5 per iteration, rows differ; no blow-up | | |
| O3 | **wrong for the vents**: with the control vents of `K` 1 and 2.5 blow up, which settle with the key alone. All others settle, flows equal to 1e-10 | | no |
| O4 | vent `K = 10`: fails sooner, iteration 124 to 186 | | |

With the control also settle: Z3 with one row, with `relax` 0.2 and with `alpha_u` 0.7, which do not settle with the key alone.

**O1 does not decide what it was made for.** Only the two pressures were started at the operating point, the pressure field was 0, and the flow jumped to 1.04e-1 in the first iteration. That is no quiet start. It is replaced by O5: Z3 runs 3000 iterations without the key, settles, and gets the key then.

**The cause.** With the key, the correction at the outlet faces takes the old pressure with the new boundary pressure. For an outlet whose pressure is a lagged function of the **total flow** this removes the damping of the loop. Put right for the network outlet, the duct settles; the key at the outlet faces alone breaks a duct that settles.

**For a vent the same choice is right.** ADR 0102 needed it: its law reads the velocity of each cell at the outlet. So the control must not become the rule for all outlets.

**The repair.** It is small, so it is built. With the key, and at the patches of a `network_outlet` only, the correction on the faces and in the cells takes the boundary pressure of the iteration before. That value is the component's own `p_used` before its update, which a restart file already holds: no new state. `SimpleSolver` gets one public field, empty by default, set in `sim.rs` only with the key. Without the key, or without a network outlet, no bit moves. No existing test has both: the key is written `true` in six test files (`feature_registry_f1111`, `simplec_boundary_w41b`, `heat_exchanger`, `fan01_p10_w36d`, `open_room_f1438`, `default_passage_runaway_f1310`), none with a network outlet. The fan boundary keeps the key's rule: it settled in all four channels.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| Q5 | Z3 with the key and the repair in the product, two rows and one: flow, and patch pressure against `R(Q)` | `<= 5e-3`, `<= 1e-4` | as Q1, Q2 | 1e-10 | 1e6 | solution verification |
| Q6 | Z3 with a porous jump: flow with the key and the repair against the flow without the key, relative | `<= 1e-8` | the stationarity limit of `lumped.rs`; a duct of uniform flow has the same solution with and without the key | 1e-11 | 1000 | solution verification |
| Q7 | a run of 40 iterations against 20, a restart file, and 20 more, Z3 with the key: flow and pressures | `0` bits | [ADR 1395](1395-f1317-registration-restart-files-of-laminar-runs-that-hold-their-whole-state.md) | 0 | - | code verification |

O5 (observation): prediction, it settles; then the operating point is stable and the start is the trigger. If it does not, the operating point itself is unstable.

**Planted fault**: the repair's line in `sim.rs` taken out; Q5 catches it. Windows and Linux. Q3 and Q4 are run on Windows too, in the throwaway branch.

## Addendum 1, 2026-12-26: the repair's results, and the list

**Repair**, run 51929803696 (throwaway branch `gate-f1446-b`), Linux and Windows, equal to all printed digits:

| Id | Measured | Limit | Met |
|---|---|---|---|
| Q3, Q4 on Windows | -1.7e42; -3.3e47 | `>= 1`; `>= 1e-2` | yes |
| Q5 | flow off by 6.6e-14 (two rows) and 1.4e-13 (one); patch pressure by 1.1e-13 and 2.5e-13 | 5e-3; 1e-4 | yes |
| Q6 | 6.9e-13 | 1e-8 | yes |
| Q7 | 0 bits | 0 | yes |
| planted fault | Q5 fails, flow off by 4.4e43 | | caught |

O5: the settled duct gets the key at iteration 3000, without the repair, and stays at 3.879039179545e-2 to iteration 9000. As predicted: the operating point holds, the swing of the start is the trigger.

`baseline_hashes`, `simplec_boundary_w41b`, `lumped`, `duct_diagnosis` and `laminar_restart_f1317` pass unchanged on both systems. The cause is named by the rule of this record.

**How the list was made.** A switch in a throwaway branch turns the key on in every steady `simplec` run that is built from a case, also where the case writes `false`; what failed ran again with it off. All 788 test binaries of `rcfd-api`, `rcfd-cli`, `rcfd-mcp` and `rcfd-workspace` ran: run 51928609036 on Linux, then run 51947114005 for the 10 that ran out of 240 s, for those that need the runner program, and on Windows for the 34 of `rcfd-api` that fail on Linux with the key off as well. The first of these runs had no repair; the second, and the shipped cases (run 51931850775), had it.

**With the repair the three duct tests of the old list pass with the key on**: `z3_network_outlet_follows_the_lumped_resistance` and the two `z3_…` tests of `duct_diagnosis.rs`.

**Tests that the key would move as a default** (fail with it, pass without it):

| File | Test | Why |
|---|---|---|
| `baseline_hashes` | `shipped_cases_match_registered_hashes` | `packed_bed` 16 to 25 iterations, `da65e99432b08d16`; the test stops there |
| `f249_default_bits` | `v0b_default_maps` | recorded bits |
| `f286_default_bits`, `f294_default_bits`, `f295_default_bits`, `f296_default_bits`, `f300_default_bits`, `f302_default_bits` | `v0b_default_paths_are_bit_identical_to_main` | recorded bits of steady `simplec` channels |
| `f296_seam_diffusivity` | `v0c_explicit_owner_and_no_seam` | the same |
| `f302_seam_diffusivity` | `v0c_explicit_owner` | the same |
| `component_diagonal_f738` | `h1_a_written_value_keeps_its_result_and_its_hash` | recorded bits |
| `fan01_stall_w43c` | `w45a_p5_defaults_are_bit_identical_to_main` | recorded bits |
| `rcfd-workspace/shipped_store_adr0748` | `d1_axial_fan_cgrid_under_the_old_order`, `d1_restated_under_the_default` | recorded bits of shipped cases |
| `rcfd-mcp/build_mesh_2d_blocks_f1090` | `e3_runs_on_the_built_file_give_the_generator_bits` | recorded bits |
| `f870_fan01_design_point` | `f870_b3_short_run_holds_the_state` | torque and pressure rise of the short run |
| `f878_fan01_lda_profiles` | `f878_b3_short_run_holds_the_profiles` | profile numbers |
| `f882_fan01_rotor_loss` | `f882_b3_short_run_holds_the_budget` | 104.21 to 105.92 in the first number, and the others |
| `naca0012_17_degrees_steady_f884` | `f884_ft_g_…`, `f884_ft_s_…`, `f884_ft_t_fast_run_keeps_its_lift` | short runs at 17 degrees: lift 0.057 to 4.31, 1.420 to 0.569, 0.685 to 0.765 |
| `coupled_iteration_cost_f1192` | `c4_coupled_route_to_1e8_and_the_default_fields` | the `simplec` fields are 2.4e-3 from the reference, limit 1e-6 |
| `particles_two_way` | `plug_b_pl2b_pl3b_and_record_identity` | its row PL2b becomes 1.1e-3 |
| `open_room_notice_f1443` | `n1_n2_the_open_box_is_noticed_before_it_breaks_and_silent_with_the_key`, `n5_channels_that_come_to_rest_are_silent`, `only_simplec_without_the_key_and_with_a_set_pressure_can_be_noticed` | they need the key off |
| `physics_schema`, `sst_schema`, `wilcox_case_key_f1217` | `kepsilon_channel_from_the_settings_tree_equals_the_library_run`, `sst_channel_from_the_tree_equals_the_library_run`, `t_the_case_equals_the_library_loop` | a case against a library run that has the key off |
| `gradient_equations_f291` | `g2_g3_p1_steady_pressure_all_sets`, `g2_g3_p2_all_sets_supplementary`, `g2_g3_p2_p3_compensation_and_transient_pressure_c2` | the same |
| `residual_growth_f1315` | `a5_the_message_is_the_default_and_the_early_stop_an_option`, `a6_the_answers_of_the_service_hold_the_sentence` | the drifting run ends otherwise |
| `rcfd-cli/residual_growth_cli_f1315`, `rcfd-mcp/residual_growth_f1315` | `a4_the_last_words_of_a_run_that_left_its_solution`, `a6_the_answers_of_the_project_tools_hold_the_sentence` | the same case |
| `pressure_mode_notice_f1346` | `t1_the_two_ramps_are_noticed_once_before_the_guard` | diverges earlier |
| `heat_exchanger`, `open_room_f1438`, `simplec_boundary_w41b` | `d1_diverging_simplec_vent_names_the_compensation_key`; `s1_an_open_box_diverges_and_comes_to_rest_with_the_flux_correction_at_its_openings`; `b1_fixed_pressure_outlet_simplec_fixed_point_equals_simple`, `b2_periodic_seam_simplec_fixed_point_equals_simple` | they show the fault of today's default and would write `false` |

**Tests that stop because mesh adaptation refuses the key** (a default would have to leave such cases out, then none of them moves): `adapt_case_f342` (5: `e1_…`, both `e2_…`, `l_located_errors`, `z_zero_cycles_…`), `adapt_preview_f475` `d1_…`, `adapt_store_f476` (`a1_…`, `d3_…`, `n1_…`), `cell_limit_before_build_f1359` `s4_…`, `component_diagonal_default_f738` `an_adapted_case_…`, `mesh_preview_adr0732` (`m1_…`, `m2_…`), `numbering_key_f1309` `a_an_adapted_mesh_…`, `steep_faces_f1316` `s1_…`, `symmetry_sink_f1223` `k4_…`; `rcfd-cli`: `adapt_case_f342` `x1_…`, `tutorials` `cli_tutorials_run`; `rcfd-mcp`: `adapt_built_lattice_f1095` (`e2_…` twice, `p1_…`, `r1_…`, `v1_…`, `w1_…`), `old_built_box_f1095` `o2_…`; `rcfd-workspace`: `shipped_store_f834` `sf2_…`. For `adapt_built_lattice_f1095` and `old_built_box_f1095` that is the message of a part of the tests; the others of these two files print only that a check failed.

The test files that came to main while the list ran (`mode_stress_f1054`, `open_room_notice_f1443`, `resting_walls_f1049`, `rotating_disc_f1049`, `small_fan_in_time_f1431`, `wall_search_f1442`) ran in run 51951811128 on the merged branch, with the key on and off, and are in the tables. That run also gives the duct tests and `baseline_hashes` on the merged branch: all pass with the key off. `solid_nl_transient_f1144` of `rcfd-mcp` fails on Linux with the key on and off alike and has no flow; it was not run on Windows. `particles_two_way` `pl1_…`, on the older list, passes here: that list had the wall key on as well.

**Shipped cases**, largest change of the velocity (iterations without and with the key):

| Case | Change |
|---|---|
| `fan01-passage-upwind` | 14 % (1500, 1500; does not converge either way) |
| `axial_fan_cgrid`, `axial_fan_sector` | 3.4 % (352, 363), 1.7 % (356, 358) |
| `profile_inlet`, `packed_bed`, `kepsilon_inlet` | 0.67 % (172, 173), 0.23 % (16, 25), 0.11 % (232, 232) |
| `step-re400`, `step-re800` | 0.10 % (429, 430), 0.013 % (740, 740) |
| `naca0012-aoa2`, `naca0012-aoa2-rotated` | 0.068 % each (230, 230) |
| `naca0012-aoa4`, `naca0012-aoa4-rotated` | 0.094 %, 0.092 % (409, 412) |
| `rotating_channel`, `kepsilon_channel`, `sst_channel` | below 3e-11, not to the bit |
| `cavity-re100`, `cavity-re400`, `heated-cavity-ra1e3`, `heated-cavity-ra1e4`, `cylinder-re100`, `cylinder-re200`, `sod`, `wedge` | none, to the bit |
| `cavity/adapt_re100` | refused |

**Stored runs that would have to be stored again**, in `example-projects` and `example-projects-linux`, one each: `fan01-passage-upwind`, `step-re400`, `step-re800`, `naca0012-aoa2`, `naca0012-aoa4` and the two `-rotated` cases; 14 runs.

**Not run, by name.** Tests marked `ignored`: long studies and known misses. The mutation patches with the key on. Library tests that build `SimpleSolver` themselves: a default of the case file does not reach them. The case files of `docs/investigations/` (`f868-naca0012-lift-curve`, `f884-naca0012-17-steady`, `f887-naca0012-lift-curve-relax-nut`, `f1384-sa-destruction`): the far field there takes a pressure, so their stored numbers can move; the short runs of `f884` above say by how much at 17 degrees. The files of `bench/`.

### Decision

**done** by the registered rule, if the pull request's checks are green: Q1 to Q7 met on Linux and Windows, except Q1 and Q2 as a separate control, which ran on Linux only; Q5 is the same check on both. The list is complete but for what "Not run" names. No default changes.

**For the fan runs with the key on**: fixed pressure, radial equilibrium, fan boundary, opening and target mass flow settled wherever they settled without it. A resistance outlet needs this repair. A vent of `K = 10` fails with and without the key. The wing at 17 degrees shows that a run cut short, or one that has no steady flow, can end elsewhere with the key.

Size (agent), actual: done; 0; 0; 1; not measured. About 3.8 job hours.

### Open questions for the maintainer

None. The default stays.

## For the lead: roadmap entries

F-1446: done. Note:

> ADR 1587, 2026-12-26, done: with solver.simplec_boundary_compensation = true a duct without loss and with a resistance outlet blew up, because the correction at the outlet faces took the old pressure with the new boundary pressure and so lost the damping of the loop between flow and lagged network pressure. Shown by a control that changes only that, and built as a repair for network outlets, only with the key: flow and pressure at the operating point to 1e-12, restart to the bit, Linux and Windows. Other outlets settle with the key wherever they settle without it; a vent of K = 10 fails both ways. List of what the key would move as a default: 41 tests, 12 shipped cases above 1e-4, 14 stored runs, and the tests of mesh adaptation, which refuses the key. No default changed.

Follow-up `strong-vent-with-boundary-key`, "Why a vent with a loss coefficient of 10 fails with simplec, also with the boundary key", deps F-1446:

> Every limit not stated here is registered in the ADR before the run. Measured in ADR 1587: with solver.simplec_boundary_compensation = true a channel with a vent of loss coefficient 10 becomes non-finite between iterations 2269 and 2919, without the key between 91 and 107; K = 1 and 2.5 settle with the key. The control of ADR 1587 (the old boundary pressure) makes it worse, so the cause is another one. The cause is named and shown by a control that removes only it, or the set-up refuses or warns of such a vent with simplec in one message that names the value of K. K = 1 and 2.5 keep their result. No default changes and no bit without the key.

## Amendment 3, 2026-12-26: beside the porous edges of F-1445

Written before the code and before any run of these rows. F-1445 comes to main first (`resistance_at_edges`, ADR of number 1588). It adds the pressure steps at the edges of a porous zone to the cell gradient that the compensation of the cells takes. The repair of this record builds a second gradient with the outlet pressure of the iteration before, which would lack those steps. With both, "nothing changes at a fixed point" would be false. The lead found this while reading the pull request.

**Repair of the repair.** The second gradient gets the same steps, from the same field, after the jumps. Of F-1445's other parts, the division of the flux and of the face coefficient acts on internal faces and takes no pressure, and the steps after the pressure solve belong to the new pressure; neither meets the old outlet pressure. The slopes of F-1444 are put into the pressure conditions before these are copied, at faces of prescribed velocity, which the repair leaves alone.

**Where it can be met.** A case file cannot reach it today: `solver.porous_pressure_gradient` is refused beside `[components]`, and a `network_outlet` is one. So the rows are at library level, `crates/rcfd-fv/tests/resistance_outlet_edges_f1446.rs`.

**Set-up.** Channel of 1 m by 0.1 m, 40 x 4 cells, symmetry on the sides, `K = 1000 1/s` for `0.3 < x < 0.7`, fixed pressure 500 m2/s2 at the inlet, at the outlet `R(U) = 40 U + 60 U |U|` of the mean speed, followed with `relax = 0.02` as the component does. The loss is `400 U`, so the operating point is `U = 1`. `simplec`, both keys on, start at `U = 0.5`, outlet pressure 0.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| Q8 | after 6000 iterations: mean speed against 1; outlet pressure against `R(U)`; every cell's velocity against 1 | `<= 5e-3`; `<= 1e-4`; `<= 5e-3` | as Q5; the last because F-1445 makes this flow uniform | 1e-8 | 1e4 | solution verification |
| Q9 | one iteration with the outlet pressure of the iteration before set to the present one, against one iteration without that value: velocity, pressure and flux, after 50 iterations and after 6000 | `0` bits | the two gradients are then the same sum | 0 | - | code verification |

**Planted fault**: the added steps taken out; Q9 catches it. What Q8 does then is printed, not judged. Linux and Windows. A miss of Q8 or Q9: not done, and the pull request says so.

## Addendum 2, 2026-12-26: results of amendment 3

Hosted run 51977989212, Linux and Windows, equal to all printed digits, on the branch merged with F-1444 and F-1445:

| Id | Measured | Limit | Met |
|---|---|---|---|
| Q8 | mean speed off by 5.0e-12, outlet pressure by 6.4e-12, the worst cell by 1.7e-10 | 5e-3; 1e-4; 5e-3 | yes |
| Q9 | 0 of 1324 values with other bits, after 50 and after 6000 iterations | 0 | yes |

**Planted fault**, the added steps taken out: Q9 fails on both systems (16 values after 50 iterations). Q8 fails too: the mean speed is off by 2.5 %, and the worst cell by 44 times the mean speed. So this was no small matter; the repair as it stood in addendum 1 would have gone wrong beside such an edge, had a case file allowed the two together.

In the same run pass: Q5 to Q7 with the numbers of addendum 1, `lumped`, `duct_diagnosis`, `simplec_boundary_w41b`, `baseline_hashes`, `porous_inlet_f1444`, `porous_edge_f1445` of both crates.

**The list of addendum 1** stands for main as of 84303c547. These test files came to main later and were not run with the key switched on: `porous_edge_f1445`, `porous_inlet_f1444`, `porous_edge_f1445`, `protocol_version_f1459`, `stability_table_f1053`.

The decision of addendum 1 stands: **done**, if the pull request's checks are green.
