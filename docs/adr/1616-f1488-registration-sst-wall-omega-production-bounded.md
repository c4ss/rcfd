# ADR 1616: F-1488 registration: the omega production of a wall cell is bounded by the strain when the eddy viscosity vanishes

Status: **REGISTERED 2026-12-27, written before any code of F-1488 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1488-wall-omega-bounded.md` ([the brief](briefs/f1488-wall-omega-bounded.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 0; 190000

## The acceptance, as the lead gave it

> Build the bounded production behind an opt-in key. An opt-in key that is off keeps every bit; the default is not changed. Limits before any run. With the key the three bases that run away and ring-piso end inside the explained range at the unchanged step. The finer bdf2 meshes (mesh2, mesh4, both2, both4), where a second way in is seen, are run with the key and with C4, and reported by name if they still run away. A flat plate and a channel at y+ about 1, 3, 5 and 30 show what the key moves (wall shear, in per cent), against the published correlation the existing cases use. One small fan passage with automatic walls: how many wall cells lie below y+ 5 and how far the torque and rise move, with and without the key. Restart and every solver that takes SST, or a refusal by name. A planted fault. Without the key: baseline_hashes and the default bits equal. Cap 6 job hours, the fan passage at most 2 of them.

## What was read

[ADR 1614](1614-f1486-registration-why-omega-runs-away-with-upwind.md), "Proposed repair", whose words are used here: a base, `Q`, "cured", "runs away", C4. `KOmegaSst::update` in `sst.rs`; how options reach the model (`model.rs`, `wall_opts.rs`, `turb.rs`); the plate, channel and fan cases named below. ADR 1614 names the public source, the page of the NASA Turbulence Modeling Resource on SST-2003; nothing else is used.

## By hand

**When the key acts.** In a wall cell below `y+` 5 the law of the wall gives `S = u_tau^2 / (nu D)` and `G = u_tau^2 (1 - 1/D) S`, with `D` = dy+/du+ of the law. The bound `S^2` is below `G / nu_t` exactly when `nu_t < nu (D - 1)`: when the eddy viscosity of the cell is smaller than that of the law. So the key says that a cell makes no more omega than it would if its eddy viscosity agreed with the law that gives its production. It can act in a settled flow too, and not only in a runaway.

**One cell of a runaway.** With k at 1e-12 and omega = 1000, a long step without the key solves `gamma 0.9 omega^2 = beta omega omega_new`, so omega grows up to 6.7 times in one sweep. With the key and `S` = 9 the source is 45 against a destruction of 7.5e4, and omega cannot grow.

**The channel.** The body force fixes the wall shear, so the friction coefficient `2 / U_b+^2` is what moves. At `y+` 1 the bound is 0.1 % of the destruction and at 3 it is 9 %; omega of one cell changes by less than that, and the wall face takes its viscosity from the law and not from the cell. I expect below 0.1 % at `y+` 1, below 1 % at 3 and below 2 % at 5.

**`y+` 30.** Omega is prescribed in every wall cell and its row is replaced, so no bit of the result may move.

**The fan.** ADR 1381 found a largest `y+` of 6.4 on the blade in a short run of its finer mesh, so most wall cells of such a passage lie below 5. The key may act in many of them.

## Design

- **D1, the key.** `turbulence.wall_omega_production`, `"limited"` (default, the form of today) or `"bounded"`: `P_omega = gamma min( min(G, 10 beta* k omega) / nu_t , S^2 )` in the cells that take their production from the law of the wall, with the `S` of that law. The k equation keeps its production. Left out, or at its default, it is in neither the case hash nor the written case.
- **D2, the way to the model.** The string option of `TurbulenceModel::set_option`, as `periodic_scheme` does it. The struct `WallOptions` gets no field: tests on main write it out in full.
- **D3, refusals by name.** Another model than `k_omega_sst`; `wall_omega = "low_re"`, where nothing takes its production from the law. Solvers that take no turbulence model (VOF, variable density, conjugate heat, compressible) refuse the model already.
- **D4, one place.** All flow solvers build the model in `TurbState::new`, so one call reaches all of them. K5 checks it and does not take it from this sentence.
- **D5.** The key is no state. A restart reads it from the case.

## The measured runs

**R, the runaway.** The probe of ADR 1614 on a throwaway branch, with the key through the case text: every sweep is watched. `bdf2`, ring and sector, `pimple` and `piso`: the four bases, and mesh2, mesh4, both2, both4 (cells x 2 and x 4 at the same step; the same with the step / 2 and / 4). Each with the key and with C4, 40 runs, and the four bases without either as control.

**V, the walls.** Each with and without the key.

| Case | Set-up | First cell, `y+` at its centre |
| --- | --- | --- |
| plate | `common/plate.rs` with its settings of the resource page: `Re` 5e6 per length, 140 cells along, growth 1.1; layers and cells across 63 and 103, 51 and 91, 46 and 86, 27 and 67, so that the outer mesh stays the same | 1, 3, 4.6, 30 at the end of the plate |
| channel | that of `channel_sst.rs`, `Re_tau` 395: first cell 2, 6 and 9.6 wall units with 16, 10 and 5 layers and 60, 60 and 54 cells; 14 equal cells | 1, 3, 4.8, 28.2 |

"About 5" is 4.6 and 4.8, because at 5 omega is prescribed and the key would do nothing. On the plate `y+` falls along the flow, so 4.6 at the end is about 4.8 at x = 0.97; nearer the leading edge the key is off.

The references are those of the existing cases. Plate: friction coefficient at x = 0.97 of the resource page, 0.00268299, and the power law `0.0576 Re_x^-0.2`. Channel: `U_c+` 20.13 and `U_b+` 17.4 of the DNS of Moser, Kim and Mansour. A run counts when it meets the stop of its existing case (plate 1e-9 and 1e-6, at most 8000 iterations; channel 1e-9 and 1e-8, at most 30000).

**F, the fan.** The `default` 120 mm fan of ADR 1381 at its design flow, mesh C (36675 cells), `simplec`, `upwind`, setting G: the smallest passage there that settled. The case file is the one the existing harness writes; the second run adds the key and nothing else. At most 3000 iterations and 55 minutes each. Reported: the wall cells of blade, hub and shroud with `y+` below 5 and all, where the bound acts at the end, rotor torque, total and static rise.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | the formula | one sweep, wall cells below `y+` 5, k 1e-12, omega 1000 at the wall value: growth of omega | without the key above 3; with it at most 1.05 | by hand | 6; 1.0 | 2; 0.05 | code verification |
| K2 | the default | key left out and key at its default | same bits of k, omega, velocity; same case hash; key not in the written case | acceptance | equal | exact | unchanged default output |
| K3 | the default | `f286_default_bits`, `f1191_linux_flow_results`, `case_hashes_w48u`, `w48v_case_hashes`, `baseline_hashes`, unedited | pass | acceptance | pass | exact | unchanged default output |
| K4 | refusals | `k_epsilon`; `low_re` | refused, and the message names the key | acceptance | - | exact | code verification |
| K5 | every solver | `simple`, `simplec`, `pimple`, `piso` on the sliding ring, a rotating frame: with and without the key on a mesh with wall cells below 5; the other kinds of run that accept SST are listed from the code in an amendment before their run | each runs, and the key changes omega; or a refusal by name | acceptance | changes | exact | code verification |
| K6 | restart | a run with the key stopped, saved and continued, steady and transient | bits of the uninterrupted run | acceptance | equal | exact | code verification |
| K7 | the bases, committed | ring and sector, `pimple`, 20 steps with the key; without it as control | the watch stays silent; without the key it speaks | acceptance | silent | 1e3 | code verification |
| R1 | the runaway | the four bases with the key, every sweep | omega at most `2 Q` | acceptance | 1.0 `Q` | 2 | code verification |
| R2 | the control | the four bases without the key | the numbers of ADR 1614 (8.7e9, 2.29, 1.7e5, 5.1e5 `Q`) within 1 % | ADR 1614 | same | 1 % | code verification |
| R3 | the finer meshes | mesh2, mesh4, both2, both4 with the key and with C4 | each named as cured, reduced or run away; no limit on the number cured | acceptance | some run away by the second way in | none (reported) | solution verification |
| R4 | the key against C4 | the rows of R3 | the key cures every row that C4 cures | by hand | same | exact | code verification |
| V1 | `y+` 1 | plate and channel, change of the friction coefficient by the key | at most 0.5 % | by hand | 0.1 % | 5 | solution verification |
| V2 | `y+` 1 | the references, with the key | within 5 % (plate), 10 % (channel), the bands of the existing cases | existing cases | as without | none new | validation |
| V3 | `y+` 3 and about 5 | the same change, and the distance from each reference with and without | the distance with the key at most 1 point larger than without | mine | change below 2 % | 1 point | validation |
| V4 | `y+` 30 | plate and channel | equal bits | by hand | equal | exact | code verification |
| F1 | the fan | both runs settle by the criterion of ADR 1381 | settled | ADR 1381 | settled | - | solution verification |
| F2 | the fan | wall cells below 5; torque, total and static rise with and without | reported, beside the spread between meshes of ADR 1381 (torque 1.2 %, total rise 1.8 %, static rise 0.85 Pa) | acceptance | torque below 1 % | none (reported) | solution verification |
| PQ | the documents | `process_report.py --check`, doc links, the page of the key | clean | rules 7, 9 | clean | exact | code verification |

The estimates of time: R 0.4 h, V 1.2 h, F 1 h, the gates 0.6 h; 3.2 h of the 6.

### Planted faults

1. The bound taken out of the sweep: K1 must fail, and K7.
2. The bound on by default: K2 must fail.

One of them is committed as a mutation patch beside each new test file.

## What the numbers are for

They do not decide the default. If V1 to V4 hold and F2 lies inside the spread between meshes, the question to the maintainer says that the key moves less than the mesh does. If F2 lies outside, it says so first.

## Decision rule

**done** when K1 to K7, R1, R2, R4, V1, V2 and V4 are met and R3, V3, F1 and F2 are reported, also if a finer mesh still runs away: it is then named, with the first cell and term, as open. **partial** when one of the first group is missed, or V3 or F1 is. **todo** when R1 is missed.

## Not covered

Another default; the second way in itself (the old levels of `bdf2`), which would be its own item; `k_omega_wilcox`; rough walls beyond what K5 runs; whether the fan numbers are right, for which no measurement exists.

## Open questions for the maintainer

None before the runs. After them: whether `"bounded"` becomes the default.

## Amendment 1 (2026-12-27, before any run of a check)

**K5, the list from the code.** `k_omega_sst` runs with `simple`, `simplec`, `pimple` (`turb::check`), `piso` and `pimple` on a sliding mesh (`sliding_turb::piso_allowed`), and `piso` and `pimple` on a dynamic mesh that is rigid or smoothing (`dynmesh::takes_sst`). A rotating frame is a source of any of them. The model is built in `TurbState::new` for all of them, and once more by `reconfigure_turbulence`, which changes the model of a run in progress. Added to K5: a dynamic mesh with `piso`, and `reconfigure_turbulence`.

**Refused with any turbulence model already**: VOF, variable density, conjugate heat, compressible (Euler). The key is refused there with the model.

**The start of K5 and K6.** In a cell that starts with an eddy viscosity larger than that of the law the bound does nothing. These cases therefore start with k = 1e-6 and omega = 200, on a mesh whose wall cells lie near `y+` 3 to 4. By hand the term of today is then `0.9 gamma 200^2 = 3.6e4 gamma` and the bound about `600 gamma`. No limit is moved.

## Addendum 1 (2026-12-27): the measured runs

Run [52092876751](https://github.com/c4ss/rcfd/actions/runs/52092876751), Linux, four jobs, 28 minutes in all, 21 of them for the fan. The instrumented code is on no branch that will be merged. K1 to K7 are tests of this branch and had not run when this was written.

**In short.** The key cures the runaway of ADR 1614 on its own mesh. **It does not cure every finer mesh**: at the same step seven of sixteen finer rows still run away and one is only reduced. There omega itself falls below zero first, and the key does not act on that. On the fan the key moves the torque by 0.015 %.

### R, the runaway

| Row | Without the key | With the key | With C4 |
| --- | --- | --- | --- |
| ring, `pimple` | runs away, 8.689e9 `Q` | cured, 0.19 | - |
| ring, `piso` | reduced, 2.289 | cured, 0.19 | - |
| sector, `pimple` | runs away, 1.732e5 | cured, 0.16 | - |
| sector, `piso` | runs away, 5.132e5 | cured, 0.16 | - |

The finer meshes, with the key; the verdict with C4 is the same in every row:

| Row | cells x 2 | cells x 4 | x 2, step / 2 | x 4, step / 4 |
| --- | --- | --- | --- | --- |
| ring, `pimple` | reduced, 113 `Q` | **runs away**, 1.7e7 | cured, 0.29 | cured, 0.43 |
| ring, `piso` | **runs away**, 1.9e6 | **runs away**, 8.8e4 | cured, 0.29 | **runs away**, 1.4e7 |
| sector, `pimple` | cured, 0.39 | **runs away**, 1.4e10 | cured, 0.26 | cured, 0.39 |
| sector, `piso` | **runs away**, 3.3e5 | **runs away**, 1.6e5 | cured, 0.26 | cured, 0.39 |

**The second way in.** In each of the eight rows that are not cured, the first value out of range is an omega below zero in a cell off the wall, at step 2, 3 or 4; the value above `2 Q` comes later. In the balance of that cell in that sweep the time term is the only one that pulls omega down. All others push it up:

| Row | cell, step | omega, step before to this one | time term | transport | the rest |
| --- | --- | --- | --- | --- | --- |
| ring, `piso`, x 2 | 925, 3 | 135.5 to -24.9 | -536 | +283 | +253 |
| ring, `piso`, x 4 | 3708, 3 | 152.8 to -743 | -11968 | +3455 | +8512 |
| ring, `piso`, x 4 and / 4 | 3725, 3 | 535.6 to -87.8 | -6047 | +2519 | +3527 |
| sector, `piso`, x 2 | 188, 4 | 20.2 to -0.95 | -102.8 | +97.1 | +5.7 |
| sector, `piso`, x 4 | 748, 3 | 151.6 to -459 | -8123 | +2891 | +5232 |
| ring, `pimple`, x 2 | 931, 2 | 0.857 to -0.229 | -2.86 | +2.75 | +0.10 |
| ring, `pimple`, x 4 | 4996, 2 | 0.283 to -1.05 | -2.29 | +2.04 | +0.25 |
| sector, `pimple`, x 4 | 726, 2 | 0.577 to -0.430 | -4.51 | +1.04 | +3.48 |

The time term of `bdf2` is `(2 w_1 - w_0 / 2 - 3 w / 2) / dt`. With `w` below zero its last part pushes up, so what pulls down is `2 w_1 - w_0 / 2`: it is negative as soon as omega fell to less than a quarter in one step, as it did in all eight cells. That is read from the balance. A control that changes only this term has not been run, so the cure is open.

### V, the walls

Change of the friction coefficient by the key, and the distance from the references without and with it:

| First cell, `y+` | Plate, x = 0.97 | from the page | from the power law | Channel | `U_b+` | `U_c+` |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | +0.07 % | -2.74, -2.67 % | -1.54, -1.46 % | +0.14 % | +4.41, +4.33 % | +1.63, +1.56 % |
| 3 | +1.12 % | -3.89, -2.81 % | -2.70, -1.61 % | +2.16 % | +5.13, +4.01 % | +2.23, +1.21 % |
| 4.6; 4.8 | +0.26 % | +0.96, +1.22 % | +2.21, +2.47 % | +0.71 % | +0.34, -0.02 % | -2.03, -2.35 % |
| 30; 28 | equal bits | +3.80 % | +5.09 % | equal bits | -2.76 % | -6.74 % |

All sixteen runs converged. **Two of my estimates were wrong**: I expected less than 1 % at `y+` 3, and the channel gives 2.2 %; and I expected the bound to act rarely in a settled flow. It acts in every wall cell of these runs that solves omega, but for one on the plate at 4.6.

**A band of the existing case that is missed with and without the key:** `flat_plate_sst.rs` also asks for 5 % from the power law at x = 0.4. At `y+` 1 the plate here is 5.86 % below it there, 5.77 % with the key. That case has a finer first cell (0.5). The registered place of V2 is x = 0.97.

### F, the fan

| | Without the key | With the key | Change | Spread between the meshes of ADR 1381 |
| --- | --- | --- | --- | --- |
| rotor torque | 0.0124015 N m | 0.0123997 N m | -0.015 % | 1.2 % |
| total rise | 46.942 Pa | 46.932 Pa | -0.02 % | 1.8 % |
| static rise | 3.231 Pa | 3.252 Pa | +0.022 Pa | 0.85 Pa |
| efficiency | 0.7835 | 0.7834 | | |

Both runs settled, residuals below 2e-11. Wall cells with `y+` below 5: blade 1175 of 1231, hub 1206 of 1206, shroud 1261 of 1261; so 98 % of 3698. Largest `y+` on the blade 6.13.

**The fan moves far less than the plate and the channel at `y+` 3, but not because the key does little there.** It acts in all but two of the wall cells that solve omega. The mean omega of the wall cells falls by 29 % on the blade, 25 % at the hub and 18 % at the shroud, and the mean k rises by 15, 58 and 26 %. The torque hardly follows. Why was not examined. The flow scheme is `upwind`; a finer scheme, a stalled point or a loss at the wall may show more.

### The rows

| Id | Measured | Verdict |
| --- | --- | --- |
| K1 to K7 | not run yet | open |
| R1 | at most 0.19 `Q` | met |
| R2 | 8.689e9, 2.289, 1.732e5, 5.132e5 | met |
| R3 | 7 run away, 1 reduced, 8 cured | reported |
| R4 | the same verdict in 16 of 16 | met |
| V1 | 0.07 % and 0.14 % | met |
| V2 | 2.7 and 1.5 %; 4.3 and 1.6 % | met |
| V3 | at most 0.33 points farther (`U_c+` at 4.8), closer in five of eight | met |
| V4 | equal bits | met |
| F1 | both settled | met |
| F2 | table above, inside the spread between meshes | reported |

### What this means for the key

- It is a repair of one formula and no promise of a run in range. The page of the key says so.
- With `bdf2` a step refined with the mesh and the key together kept seven of eight finer rows in range.
- The message of a runaway (F-1486) still names the cells at the wall as the start, also when the key is set. On the finer meshes that is then not the cause. Not changed here.

Job use: 28 minutes of 6 hours, the fan 21 minutes of 2.

## Addendum 2 (2026-12-27): K1 to K7

Run [52101436828](https://github.com/c4ss/rcfd/actions/runs/52101436828), Windows, 17 test files: 61 passed, **1 failed**, K5. No limit was changed.

| Id | Result | Verdict |
| --- | --- | --- |
| K1 | passed: growth above 3 without the key, at most 1.05 with it | met |
| K2 | passed, steady and transient | met |
| K3 | `f286_default_bits` 1, `f1191_linux_flow_results` 2, `case_hashes_w48u` 1, `baseline_hashes` 3 passed, all unedited | met by these four |
| K4 | passed, both refusals | met |
| K5 | the set-up of one member was refused before any member was compared | **open, nothing shown** |
| K6 | passed, steady and transient | met |
| K7 | passed: silent with the key on ring and sector, a runaway reported without it | met |

The log of a test that passes does not keep its output, so K1 and K7 are entered by their limits and not by their numbers.

**K5, a wrong set-up of mine.** The member "dynamic mesh, piso" had `time_scheme = "bdf2"`. A dynamic mesh takes `euler` only, and the case was refused for `dynamic_mesh.enabled` (`not supported together with solver.time_scheme other than euler`). The cases of the row are built together, so the test stopped there, and the run says nothing about the key in any kind of run. Corrected: that member steps with `euler`. Its mesh, start values, two steps and the assertion are as they were.

The other members were then checked by reading, not by a run:

| Member | Why it is accepted |
| --- | --- |
| `simple`, `simplec` | `turb::check` takes both; `simplec` on this channel ran in K2 |
| `pimple`, `bdf2` | ran in K2 and K6 |
| rotating frame | `sources.rs` refuses it with `piso` and with the fractional step; this member is `pimple`, iterative |
| dynamic mesh, `piso` | rigid, so `takes_sst` holds; both moving walls are `fixed`; none of the other keys that `dynmesh::check` refuses is set |
| sliding ring, `pimple` and `piso`, `bdf2` | the pair of K7 with other start values; `piso` by `piso_allowed`, and it ran in run 52092876751 |
| `reconfigure_turbulence` | refuses only a case without a model or with an error of `turb::check`; both cases ran in K2 |

Whether the key changes omega in each of them is what K5 asks. The checks of the pull request answer it.

**K3 names a file that checks nothing.** The only test in `w48v_case_hashes` is an ignored tool that prints hashes. It was not run. The equal case hash is shown by K2 for its two cases and by `case_hashes_w48u`.

**Not run:** the planted faults (one patch beside each new test file); the six ignored records of `f1191_linux_flow_results` and the one ignored test of `baseline_hashes`; K1 to K7 on Linux.

### Decision

**partial.** K5 is open. The registered rule would give **done** once K5 passes, because it allows finer meshes that still run away if they are named. The item stays partial even then: seven of sixteen finer rows run away with the key set, and a user who refines a mesh meets that. This is stricter than the rule, not a change of a limit. The follow-up is F-1490, ADR 1619.

### Open question for the maintainer

Whether `"bounded"` becomes the default. Not asked now, and nothing here changes it. The numbers for it are in addendum 1.

### Size

Job use: about 28 minutes for the measured runs and one hosted run of the tests, of 6 hours. Against F-1486 the branch adds one field and one option in the model, one key, its refusals, its page text and one row of the Studio inventory, and two test files with a patch each. No existing test is edited.

## For the lead: roadmap entries

> F-1488, partial, ADR 1616: `turbulence.wall_omega_production = "bounded"` keeps the production of omega in the wall cells of k-omega SST below y+ 5 at or below gamma S^2; opt-in, the default keeps every bit. It cures the four cases of ADR 1614. Seven of sixteen refined bdf2 runs still run away and one is only reduced. Gap: those meshes (F-1490), and the default, which is for the maintainer.

> F-1490, todo, ADR 1619, after F-1488: omega and k do not fall below zero from the old levels of bdf2. The acceptance is in `docs/roadmap/proposals/1616-F-1488.json`.
