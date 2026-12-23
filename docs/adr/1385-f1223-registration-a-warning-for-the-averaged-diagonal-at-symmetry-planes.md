# ADR 1385: F-1223 registration: a warning for the averaged diagonal at symmetry planes

Status: **REGISTERED 2026-12-23, written before any code of F-1223 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief [f1223-symmetry-diagonal-warning](briefs/f1223-symmetry-diagonal-warning.md) (`docs/adr/briefs/f1223-symmetry-diagonal-warning.md`) and under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1223-symmetry-diagonal-warning` from a018fda6e (the base). Scratch folder `E:/projects/cfd/w49i-work/f1223-symmetry-diagonal-warning-scratch`.

Size (agent): done; 0; 0; 1; 250000

## Acceptance

- **a1** `validate_case` gives a coded warning when a transient `piso` or `pimple` case has patches with `velocity = symmetry` and `solver.component_diagonal = averaged`; it names the key and the patches, with the fix `corrected`.
- **a2** The annulus of [ADR 1233](1233-f1066-registration-solved-rotation-on-the-sliding-join-explicit.md) with `averaged` shows the torque of its probe 2 (`2.69 c` at `lz` 0.1, `nu` 1, `dt` 0.01) and the warning; with `corrected` the torque is within T0's limit of `c` and there is no warning.
- **a3** A case without symmetry patches has no warning.
- **a4** No default changes and every case keeps its bits.
- **Amended 2026-12-23** by the lead: **a5** also steady `simple` and `simplec` and the variable-density kernel, and every condition that acts on one velocity component; not where the key does not act. **a6** The same warning at the start of `rcfd run`. **a7** It is given by a size
  estimate with the level 0.01, which is not moved after the runs. No case with a measured change above 1 % stays silent, no case below 0.1 % warns; what lies between is reported. **a8** Where `corrected` is refused the text does not recommend it. **a9** The rule reads the value in force, not whether the key is written.

"Every transient case with a symmetry patch" (a1) becomes "every such case in which it matters" by a7: the lead asked that a coarse free-stream top stay silent.

## What was read

The pages of the brief; ADRs 0074, 0172, 0214, 0455, 0613 as quoted in [component-diagonal-default.md](../component-diagonal-default.md); ADR 1356 and the amendments of ADR 1382 on the branch of F-1313. Code, on the base:

| Kernel or path | Does the key act? | Where |
|---|---|---|
| steady `simple`, `simplec` | yes; with an MRF zone always corrected | `simple.rs` 1043 to 1125; `sim.rs` 4168 |
| `piso`, `pimple`, iterative | yes | `pimple.rs` 2658, 3252 |
| `piso`, `pimple`, `time_advance = "fractional_step"` | no: no `H/a_P` is formed | `pimple/fractional.rs` |
| variable density | yes | `vd.rs` 487, `varden.rs` 1298 to 1350 |
| VOF | no, it has a key of its own, `corrected` by default | `vof.rs` 818 |
| coupled, density-based | no, never read | `sim.rs` 2141 to 2183 |

`corrected` is refused with `solver.consistent_correctors.enabled` (`sim.rs` 2681), with `[mesh.adapt]` (`sim/adapt.rs` 285) and with `[mesh.overset]` (`overset.rs` 891).

Conditions whose coefficients differ between the components (`bc.rs`): `Symmetry`; `SlipWall`, which is `shear`, `partial_slip` and `marangoni`; and `Directed` with `Switched`, the openings of the `bc_kind` catalogue. The last two are left out: there the convection through the face sets the difference
and "a partial wall" would be the wrong picture. The documentation says so.

Existing tests: `rotor_walls_f1250` (W3) and `inertia_inside_project_f1261` (E1) hash every diagnostic of cases that must now warn. Their two one-line edits are the maintainer's; they stay a patch in the scratch folder (question 1).

## The estimate

**The false sink.** The momentum equation of component `k` has the diagonal `a_k`; the pressure step divides by the mean `a_P` of the active components. The converged velocity then feels an extra drag `(a_P - a_k) u_k`, per volume the rate `(a_P - a_k)/V`. Convection, time term and the
other faces give every component the same diagonal. What differs is, for a face of area `S`, viscosity `nu_f` and coefficients `du/dn = c_k u_P + d_k` of an impermeable plane, `-nu_f S c_k`. So in a cell beside such planes

`s = max over k of [ mean_j(D_j) - D_k ] / V`, `D_k = sum over the plane faces of -nu_f S c_k`.

In a cell between two planes a distance `dz` apart, `D_z = 2 nu S/(dz/2)` and `D_x = D_y = 0`, so `s = 4 nu/(3 dz^2)`: the value of ADR 0650 and of F-1313. The steady kernels build `H/a_P` with the relaxed diagonals, all divided by `alpha_u`: there `s` is divided by `alpha_u`.
In the transient kernel few correctors carry less than all of it, and a relaxed PIMPLE loop can turn its sign (ADR 0613), so `s` is there an upper bound.

**How long it acts.** Fluid that spends the time `T` beside the plane loses at most the share `1 - exp(-s T) <= s T` of its velocity; exchange with the inner cells only lowers the loss there. `T = V_total/Q`, the volume of the domain over its inflow at the start; without an inflow there is no such limit. A transient run
cannot lose more than in its own length, so there `T` is at most `end_time`.

**What it competes with.** In a driven flow (steady, or with an inflow) a drag `K` that is there anyway bounds the change by `s/K`: `(1/T + K) u' = s u`. `K` is the porous drag of the cell at the velocity of the start, plus `k_w = nu (A_w/V_total)^2`, the friction of the no-slip walls (area `A_w`); for a channel between two walls that is
a third of the laminar value, so it is on the safe side. In a transient flow without an inflow nothing drives the flow back and `K` is not used.

**`Da = s / (1/T + K)`**, the largest over the cells; a warning at **`Da >= 0.01`**. It bounds the change of the velocity. The pressure goes with the square of the velocity, or balances the drag, and may change by about twice as much. The level 0.01 is the lead's word and a design constant, no limit of a check.

`nu_f` is the face viscosity the first step would use: the laminar one, the viscosity law's, or with a turbulence model the sum with the eddy viscosity of the start.

## Design

- **D1** `crates/rcfd-api/src/sim/symmetry_sink.rs`, a new child module of `sim`: `Simulation::symmetry_sink() -> Option<SymmetrySink>` with `Da`, `s`, `T`, the worst cell and the patches whose own largest value reaches the level; it reads only. `None` where the key does not act, where its value in force is not `averaged`, and without such patches.
  It takes the value from the case tree, which holds the schema's default when the key is absent (a9). One `mod` line in `sim.rs`; nothing else there.
- **D2** `rules.rs`: `SV305`, severity warning, category `solver`, path `solver.component_diagonal`, fix `corrected`. `SimFacts` gets the estimate, so the one list of ADR 0172 has the warning: `rcfd check`, `rcfd run`, `run.check`, `run.headless` and the chain. `validate_case` takes it from the simulation it builds anyway. `rcfd validate` builds none and does not show it, as with SV301.
- **D3** The text: the patches, the size (`up to about N % of the velocity beside them`, "more than half" above 0.5), what it is (the flow along them is slowed as by a partial wall), that neither smaller time steps nor finer cells help, and the fix.
- **D4** Where `corrected` is refused, no `fix`. The text names the setting that refuses it and the two ways out: give up that setting and set `corrected`; or keep it and take the results beside these planes as no better than the size given.
- **D5, the second look.** In a turbulent through-flow the eddy viscosity beside the plane can grow by decades after the start, and no estimate before the run sees that. `runctl::drive` makes the estimate again on the state at the end; if it reaches the level and the one at the start of this `drive` did not, one `warning` event with
  the same code goes out before `finish`, saying that it was found at the end. `validate_case` cannot see such a case: a known gap, said in the documentation.

No default, key, schema text or number of a run changes. Nothing here is taken from a vendor document.

## Checks

T is `crates/rcfd-api/tests/symmetry_sink_f1223.rs`. Every case is a case text run through `Simulation`, twice: `averaged` and `corrected`, both written out. **The change** of a pair: the volume-weighted root mean square of the difference over that of the corrected run, for the velocity; for the pressure the same with the mean taken off and the
divisor at least `U^2/2`, `U` the root mean square velocity. Steady pairs run until the velocity changes by less than 1e-9 of its maximum per iteration or to the cap named here; a pair that ends at the cap is reported as such.

| Case | Set-up | Expected `Da` | Side |
|---|---|---|---|
| C1 | the block of ADR 1356: `annulus_3d` 72 x 16 x 1, `r` 1 to 2, `lz` 0.1, walls at rest, planes `symmetry`, start from the stream function `0.03 (r^2-1)^2 (4-r^2)^2 r^3 sin 3 theta`, `piso`, central, `dt` 0.01, `end_time` 1, `nu` 0.01 | 1.3 | above |
| C2 | C1 with `nu` 1e-4 | 1.3e-2 | above |
| C3 | C1 with `nu` 6e-5 | 8e-3 | below |
| C4 | C1 with `nu` 1e-6 | 1.3e-4 | below |
| C5 | the annulus of ADR 1233 probe 2: its case text with 144 x 16 and 120 x 8 cells, `[mesh.sliding]` at 1 rad/s, `nu` 1, `dt` 0.01, 200 steps from the Couette field | 260 | above |
| C6 | laminar half channel: `box_2d` 4 x 40, periodic, `ymin` wall, `ymax` symmetry, `nu` 0.01, body force 1, `simplec`; cap 60000 | 2e3 | above |
| C7 | SST half channel, Re_tau 395: `cases/channel/sst_channel.toml` cut at the centre line (`ly` 1, 30 rows, layers at the lower wall); cap 9000 | above 10 | above |
| C8 | `cases/packed_bed/packed_bed.toml`, cap 1700 | 3e-5 | below |
| C9 | coarse free-stream top: `box_2d` 40 x 40, `lx` 2, `ly` 1, 16 wall layers, `U` 1, `nu` 2e-7, SST, `simplec`, inlet at intensity 0.1 % and a viscosity ratio of 1; cap 3000 | 1e-4 | below |
| C10 | turbulent through-flow: half channel `box_2d` 40 x 10, `lx` 20, `ly` 1, `U` 1, `nu` 1e-6, SST, inlet at 5 % and a length of 0.1 m, start `k` and `omega` with an eddy viscosity of `0.01 nu`; `simplec`, cap 3000 | 3e-3 at the start, above 1 at the end | below, then above |
| C11 | variable density: low-Mach ideal gas at one temperature, `box_2d` 20 x 10, `lx` 2, `ly` 1, inflow 1 m/s, `ymin` wall, `ymax` symmetry, `nu` near 0.01, `simplec`; cap 3000 | 0.5 or more | above |

| Row | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| M1 | a7 | C1 to C11: no silent case has a velocity change above 1 % | 0 cases | the acceptance (a7) | 0 | exact | code verification |
| M2 | a7 | C1 to C11: no case that warns has both changes, velocity and pressure, below 0.1 % | 0 cases | the acceptance (a7) | 0 | exact | code verification |
| M3 | a7 | the velocity change of C1 to C5 and C8 to C9 against `Da` at the start | change `<= Da` | the derivation above (`1 - exp(-sT) <= sT`) | half of `Da` or less | 2 | code verification |
| M4 | a7 | the side of each case is the one of the table; C10 is silent at the start and warns at the end, once | 11 of 11 | the acceptance (a7), the lead's message (2) | 11 | exact | code verification |
| T1 | a2 | C5 `averaged`: mean of `-T_z/c` over the last 100 steps, and SV305 from `validate_case` | within 2 % of 2.69 | the acceptance (a2); tolerance table, "a result on a known front or optimum" | 2.69 | 1 at 2 % | code verification |
| T2 | a2 | C5 `corrected`: `abs(-T_z/c - 1)`, and no SV305 | `<= 2.35e-2` | the acceptance (a2): T0 of ADR 1233 | 1.6e-2 | 1.45 | code verification |
| K1 | a1, a5 | for `simple`, `simplec`, `piso`, `pimple` and the variable-density `simplec`, a small channel with each of `symmetry`, `shear`, `partial_slip`, `marangoni` (`marangoni` not with variable density if it is refused there) at `averaged`: SV305 names the patch, the key and the fix; at `corrected`: none | all | the acceptance (a1, a5) | all | exact | code verification |
| K2 | a3 | the same five without such a condition: none | 0 | the acceptance (a3) | 0 | exact | code verification (negative control) |
| K3 | a5 | MRF zone (steady), VOF, coupled, density-based, fractional step, each with a symmetry patch: `averaged` and `corrected` give equal bits after 5 steps or iterations, and no SV305 | equal; none | the acceptance (a5): the key does not act there | equal | exact | code verification (negative control) |
| K4 | a8 | with consistent correctors, `[mesh.adapt]`, `[mesh.overset]`: the warning has no `fix`, names the setting, and does not say to set `corrected` with it kept | 3 of 3 | the acceptance (a8) | 3 | exact | code verification |
| K5 | a9 | C1's text without the key: SV305 is there exactly if the default read from the schema is `averaged` | agrees | the acceptance (a9) | agrees | exact | code verification |
| K6 | a6 | the real `rcfd run` and `rcfd run --check-only` or `rcfd check` on C1 with three steps: the message on the error output and a `warning` event with `rule` SV305 after `start`; the same text as from `validate_case`; with `corrected` none | as stated | the acceptance (a6) | as stated | exact | code verification |
| K7 | a5 | an oblique plane in 2-D at 45 degrees, where both components have the same diagonal: none | 0 | the derivation: `D_x = D_y` | 0 | exact | code verification (negative control) |
| B1 | a4 | C1, C6 and C10 driven by `runctl::drive`: the fields' bits against the same number of plain `step()` calls | equal | rule 3 | equal | exact | unchanged default output |
| B2 | a4 | `baseline_hashes`, `case_hashes_w48u`, `component_diagonal`, `setup_warnings_w49j`, `sv301_service_w48z`, `periodic_partner_key_f1253`, `motion_diagnostics_f1077`, `validate_case_sliding_join_f1270`, `sliding_turned_axis_f1209`, `feature_registry_f1111`, `--lib` of `rcfd-api`; `w49j_warnings`, `w48v_coupling_warning` of `rcfd-cli`; `sv301_mcp_w48z`, `case_revisions_f1034`, `setup_graph_f1076`, `validate_case_f1032` of `rcfd-mcp` | 0 failed, unedited | rule 3 | 0 | exact | unchanged default output |
| B3 | a4 | `rotor_walls_f1250` and `inertia_inside_project_f1261`, in a copy with the patch of question 1 | 0 failed | the lead's message (1) | 0 | exact | unchanged default output |
| B4 | a4 | the same two on the branch | exactly two tests fail: `w1_w3_...` and `e1_...` | the lead's message (1) | two | exact | code verification (negative control) |

T1's limit has the margin 1 at the edge because the record has three digits and was made with a probe's own stepping. T, C1 to C11 are run once each, in the release profile with two build jobs and two test threads; a case above two minutes is an ignored heavy record with C1 as its fast stand-in. `cargo check` and a compile of T are no runs.
Afterwards clippy, rustfmt, `docs_site`, the mutation patches and `process_report.py --check`.

## Mutations

| Id | Mutation | Caught by |
|---|---|---|
| MU1 (committed) | `s` is not taken from the plane faces' coefficients but is 0 for `partial_slip` | K1 |
| MU2 | the porous drag is left out of `K` | M2, M4 (C8) |
| MU3 | the second look is not made | M1, M4 (C10) |
| MU4 | the warning asks whether the key is written, not its value | K1 or K5 |
| MU5 | the fractional step is not left out | K3 |

## Decision rule

**Done** if every row is met in its one run, every mutation is caught and the two edits of question 1 are approved. Until that word **partial**, with these edits as the only gap. Also **partial** if M1 to M4 fail for a case whose cause is diagnosed; the level is not moved. **Todo** otherwise.

## What is not covered

The openings of the `bc_kind` catalogue. A viscosity that a user function sets (the laminar one is used). A flow that starts at rest behind pressure openings: it has no inflow at the start, so the estimate has no `T` and may warn where the running flow would not. Regions where the flow stays longer than `V/Q`. Pressure changes between 1 and 2 % below the level.

## Open questions for the maintainer

1. **Two existing tests** hash all diagnostics of cases that now warn. May SV305 be left out before the hash, by one line each: in `rotor_walls_f1250.rs` `ds.retain(|d| d["code"] != "SV305"); // F-1223` after `let mut ds = diagnostics(&dir, text);`, and in `validate` of `inertia_inside_project_f1261.rs`
   `r.diagnostics.retain(|d| d["code"] != "SV305"); // F-1223`? The recorded digests stay. (a) Yes (recommended). (b) No: the item lands only with F-738, whose default ends the warning for these cases.

## Amendment 1, 2026-12-23, written after the first run at d21486023 and before the corrected one

The first run (`t.log`) met every row it reached, with three exceptions.

- **M3 is missed at C2.** The velocity changes by 1.503e-2, the estimate is 1.333e-2. The registered limit stands and the miss is recorded. C2 stopped the test, so C3 and C4 were not run; they run now, M3 is expected to be missed there by the same factor of about 1.13, and M1, M2 and M4 to be met.
  *Suspected cause:* the derivation bounds what a fluid parcel loses. The measure compares two flows at the same points, and a slower flow also carries its vortices less far, which adds to the difference.
  *Consequence:* `Da` is an estimate, not an upper bound. The message, the documentation and the code comments say so from now on. The level stays 0.01, so a transient flow with `Da` between about 0.009 and 0.01 can change by slightly more than 1 % and stay silent. That is a known gap of a7.
- **K3, VOF:** a VOF case with a `symmetry` patch is refused when the case is read, as are the three other conditions. The row now checks that refusal, and the equal bits on the same case with walls.
- **K4:** with `[mesh.adapt]` the value `corrected` is refused when the case is read, not when the simulation is built. The test accepts either.

| Row | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| M3d | a7 | C2 with a hundredth of the velocity, so that almost nothing is carried in the run: the velocity change against `Da` | change `<= Da` | the derivation; it tests the suspected cause | 1.32e-2 against 1.33e-2 | 1.007 | code verification |

If M3d is missed the cause is not the one above, and it is reported as unknown. M3 at C2, C3 and C4 becomes an ignored known-miss test with its limit unchanged. All of T is run again, since the message changes.

**MU4** is made as "the value of the key is not looked at": the case tree always holds the default, so a rule in it cannot ask whether the key is written.

## Amendment 2, 2026-12-23, written after the second run at b10cb25ab and before the corrected one

No limit, level or product code changes. Three set-ups were wrong:

- **K3**, density-based: the outlet is called `pressure_outlet`, not `subsonic_outlet`. The case was refused when it was read, and the row for the fractional step after it was not reached; so **MU5** is not judged yet and runs again.
- **K6**: `rcfd run --check-only` prints rule diagnostics with `--json` only, those of every rule alike. The test now passes `--json`. Its part on the real run was met.
- **B2**, the files of `rcfd-mcp`: `rcfd-runner` was not built, and nine tests stop without it. The run builds it first.

## Addendum 1: results (2026-12-23)

Third run at a223023fe (T, K6, the `rcfd-mcp` files of B2, MU5); the rest of B2, B3, B4 and MU1 to MU4 from the second at b10cb25ab, whose product code is the same. The numbers of C1 to C11 are the same in both.

| Case | `Da` | Change of velocity | Change of pressure | Warned | Ran |
|---|---|---|---|---|---|
| C1 block, `nu` 0.01 | 1.33 | 7.33e-1 | 9.11e-1 | yes | 100 steps |
| C2 block, `nu` 1e-4 | 1.333e-2 | 1.503e-2 | 2.56e-2 | yes | 100 steps |
| C3 block, `nu` 6e-5 | 8.00e-3 | 9.06e-3 | 1.55e-2 | no | 100 steps |
| C4 block, `nu` 1e-6 | 1.33e-4 | 1.52e-4 | 2.60e-4 | no | 100 steps |
| C5 annulus of ADR 1233 | 267 | 4.49e-1 | 3.20e-1 | yes | 200 steps |
| C6 laminar half channel | 1780 | 7.00e-1 | 3.8e-4 | yes | 4000 / 32148 iterations, settled |
| C7 SST half channel | 85.8 | 7.39e-1 | 8.2e-4 | yes | 1435 / 3284, settled |
| C8 packed bed | 2.7e-5 | 7.7e-6 | 6.6e-6 | no | 17 / 16 |
| C9 coarse free-stream top | 1.3e-5 | 2.9e-7 | 2.1e-7 | no | 320 / 303, settled |
| C10 turbulent through-flow | 2.2e-3, at the end 26.5 | 1.07e-1 | 7.0e-2 | at the end only | both at the cap of 3000, not settled |
| C11 variable density | 2.18 | 3.38e-2 | 1.90e-2 | yes | 132 / 128, settled |

| Row | Result | Verdict |
|---|---|---|
| M1 | no silent case above 1 %, C10 through the look at the end; the nearest is C3 with 0.91 % | met |
| M2 | no warned case with both changes below 0.1 % | met |
| M3 | C1, C5, C8, C9 met; C2, C3, C4 change by 1.127, 1.132 and 1.140 times `Da` | **missed**; known miss `m3_block_known_miss` |
| M3d | 1.324e-2 against 1.333e-2 | met; it agrees with the suspected cause |
| M4 | 11 of 11 | met |
| T1, T2 | 2.6893 c; 1 - 1.540e-2 | met |
| K1 | 20 of 20 pairs; `marangoni` is accepted with variable density | met |
| K2, K3, K4, K5, K7 | as registered (K3, K4 with the set-ups of the amendments) | met |
| K6 | one event after `start`, the text of `validate_case` on the error output; none with `corrected` | met |
| B1, B2 | equal bits; 0 failed | met |
| B3, B4 | with the patch 0 failed; without it exactly `w1_w3_the_values_of_rotor_walls_are_no_patches` and `e1_cases_inside_the_project_keep_their_bytes` fail | met |
| MU1 to MU5 | caught by K1; C8; C10; C1, C2, K1 and others; K3 | 5 of 5 |

**Verdict: partial**, by the decision rule. Open are the maintainer's word on question 1 and M3.

What follows from M3: a transient flow with `Da` between about 0.009 and 0.01 can change by slightly more than 1 % without a warning. The level was not to be moved and was not. In the seven other cases judged at the start the change is below the estimate, mostly far below it.

The pressure of the block changes by about twice `Da` or less: C3 is silent with 1.5 %. The rule of a7 was read for the velocity (M1), as registered.

**Seen on the way:** `rcfd run --check-only` prints no rule diagnostic of any kind without `--json`, SV301 included. Not changed here.

After the third run the marks `ignore = "heavy"` of C5, C6, C7 and C9 were taken off: the whole file takes 35 s.

Size (actual): partial; 0; 2; 1; 300000

### For the lead: roadmap entries

> F-1223: partial. ADR 1385, 2026-12-23: SV305 warns where solver.component_diagonal = averaged slows the flow along symmetry, shear, partial_slip or marangoni patches, in simple, simplec, piso, pimple and the variable-density solver, from an estimate with the level 0.01. It is shown by validate_case, rcfd check, rcfd run, the run service and the chain, and once more at the end of a run whose start did not show it. No default and no bit of a run changes.

## Amendment 3, 2026-12-23, written before any run of it: where `corrected` is refused, after F-738 and F-366

SV305 comes to a tree in which two of the refusals of D4 have changed.

- **`[mesh.overset]`.** The row of K4 was right when it was written. Since F-738 (ADR 1386 D3) the overset solver takes `corrected`, so the row is wrong, and so was the message. The merge took the
  refusal out of `symmetry_sink.rs`; K4 as registered fails on the merged tree ("corrected is accepted"), which is recorded here. The row now asks that `corrected` is accepted and that the warning has the fix.
- **`solver.consistent_correctors.component_diagonal = true`** (ADR 0258 X2, ADR 1404) accepts `corrected` beside the consistent correctors, but not with periodic patches or on a moving mesh. By reading, the message says
  "refused" there in every case. Row K4b settles it by a run, first on the unchanged code. If the message is wrong, the refusal is taken from the function that makes it, `ConsistentCorrectors::conflicts`.

| Row | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K4o | a8 | the overset case of K4: `corrected` is accepted; the warning at `averaged` has the fix and says to set it | as stated | the acceptance (a8) | as stated | exact | code verification |
| K4b | a8 | the consistent-corrector case of K4 with `component_diagonal = true`: `corrected` is accepted, the warning has the fix. The same between periodic patches with `periodic = true`: `corrected` is refused, the warning has no fix and names `solver.consistent_correctors.enabled` | 2 of 2 | the acceptance (a8) | the first fails on the unchanged code | exact | code verification |

No limit, level or default changes. The whole of T is run again.

## Addendum 2 (2026-12-23): the edits of question 1 are made; results of amendment 3

**Question 1** is answered with (a): the maintainer's answer of 2026-12-23, item 33 (as the lead's list of that day records it). The two lines are in `rotor_walls_f1250.rs` and
`inertia_inside_project_f1261.rs`, and the SV305 row is back in `check_only_rules_f1320.rs` (commit 5476988e3). Their recorded digests stay, and all three files pass.

**Amendment 3**, on the batch 4d899adb1 with F-738 and F-366:

| Row | On the code as merged | After the correction (41c1daf89) | Verdict |
|---|---|---|---|
| K4 as registered | fails on the overset case: `corrected` is accepted | replaced by K4o | the row was right before F-738 and is wrong since |
| K4o | met | met | met |
| K4b, no periodic patches | **missed**: `corrected` is accepted, and the message says it is refused, without a fix | the warning has the fix and says to set it | met, after the correction |
| K4b, periodic patches | not reached | `corrected` is refused; no fix; the message names `solver.consistent_correctors.enabled` | met |

So the message was wrong wherever the flag `component_diagonal` of the consistent correctors makes `corrected` available. The rule now asks `ConsistentCorrectors::conflicts`, the function that makes the refusal. The third part of that
refusal, a moving mesh, goes the same way and has no row here.

All of T passes, 18 of 18 that are not ignored, and so do the files of B2, B3 and K6, `baseline_hashes` and `case_hashes_w48u` among them. MU1 is caught by K1 again; MU2 to MU5 were not run again. Clippy and rustfmt are clean.

**Verdict: partial**, by the decision rule. The edits of question 1 are made, so M3, the known miss of the estimate, is the only gap.

### For the lead: roadmap entries

As in `docs/roadmap/proposals/1385-F-1223.json`; it replaces the entry of addendum 1.
