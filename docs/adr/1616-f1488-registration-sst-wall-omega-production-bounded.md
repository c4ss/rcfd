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
