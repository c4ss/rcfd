# ADR 1363: F-1298 registration: a run on a dynamic mesh records the history of its solved motions, and a spin-up needs a final speed

Status: **REGISTERED 2026-12-22, written before any code of F-1298 and before any run.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1298-dynamic-mesh-history.md` ([the brief](briefs/f1298-dynamic-mesh-history.md)) under `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1298-dynamic-mesh-history`. Scratch folder `E:/projects/cfd/w49i-work/f1298-dynamic-mesh-history-scratch`.

Size (agent): done; 0; 1; 1; 250000

## What was read

ADR 1258, 1260 and 1362. In rcfd-api `motion_history.rs`, `motion_outcomes.rs`, `motions.rs`, `dynmesh.rs`, `sim/sliding.rs`, `runctl::write_results`; in rcfd-fv `motion_mesh.rs`, `fsi.rs` and the reads of `region_dof.rs`; `runner.rs` and `read_metrics`. The tests `motion_outcomes_f1072`,
`motion_history_f1072`, `motion_files_default_f1072`, `motion_metrics_f1072`, `region_motion_f1070`, `sprung_flap_f1084`. Nothing was built or run. The numbers on the F-1084 flap are those of ADR 1362 and its logs.

## Why `spin_up` fires on a flap that comes to rest

The flap of ADR 1362 at 1.3 times the slope starts at +0.003 rad/s, turns by 0.07 degrees, comes back and creeps to angle 0. Its speed is then neither steady (it still decays, so its range over the last fifth is far above 1 % of its mean) nor an oscillation. The
rule of ADR 1260 takes the **speed at the end of the run** as the final speed. That is a small remnant of the return, with the opposite sign of the start. In its direction

1. the start speed is negative, so it is "at most half the final speed";
2. on the return the speed passes half the remnant at once, and it stays beyond it, because the remnant is what is left of a speed that decays from above.

Both clauses hold. The rule asks that the speed rises to the final speed; it does not ask that the final speed is one: it may be ten thousand times smaller than the speeds before it. The same happens with a flap that ends at round-off, where the balance rule can take a speed
of 1e-18 rad/s for steady.

**The history alone tells the two apart.** A spin-up ends near its largest speed, a motion that comes to rest far below it. No fact beyond the history is needed, so the summary is not made to carry two readings.

## The new rule

ADR 1260's spin-up rule, with one clause added:

> The size of the final speed is at least a share of the largest `abs(Omega)` of the history: 0.5 when the final speed is the speed at the end of the run, 0.01 when it is a balance speed or the mean of an oscillation.

Both numbers are parameters ADR 1260 has: the first fraction (0.5) and `delta` (0.01). Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

- The two shares differ because the finals do. A balance speed is a speed the motion holds, so a large overshoot before it does not make it less of a final speed; only a remnant is refused. The end speed of a run that is not steady is a final speed only as far as the speed is still near its largest.
- The clause only takes `spin_up` away; it never adds an outcome, and it changes no other rule.
- **Outcomes that stay.** Every history on which an existing test expects `spin_up` rises to its final speed without passing it: HS, N3 and V1 (`motion_outcomes_f1072`) and the run O1 (`motion_history_f1072`), whose balance is approached from below. The share is 1 there. Every other test expects no `spin_up`. No existing test needs an edit.
- **What changes for users.** Two kinds of run lose the entry `spin_up` in `motions/summary.json` and in `read_metrics`: a motion that comes to rest or is on its way there, and a run that ends, not steady, at less than half its largest speed (a spin-up followed by a coast-down). The first was wrong. The second named the speed of the coast-down
  as the final speed. `speed.max` and the history still show the earlier rise.

## The recorder on a dynamic mesh

A run with `dynamic_mesh.region_motion = "<name>"` and a **solved** motion records every solved motion of the case, by the recorder of ADR 1260 (`Recorder::step`, `step_by`). It wraps the source to read it, and reads the wall load once more after the step.

**Files such a run gains**: `motions/<name>.csv` in the output directory for every solved motion of the case, `motions/summary.json`, and the key `motions` in the project run's `metrics.json`, which `read_metrics` returns. No other file changes. No case key is added.

- **Explicit coupling.** As on the sliding mesh: `coupling_iterations` is 1, the residual is `abs(T_end - T_held)`.
- **Strong coupling.** `coupling_iterations` is the `iterations` of the step's coupling record, by counting the trials. The record's `residual` is a pure number: the larger of the change of the force over `max(abs(F), force_scale)` and that of the moment over `max(abs(M), moment_scale)`, all three components. It cannot stand in a column in N m. The column
  is the numerator of that quantity along the motion's own axis, `abs(T_end - T_held)`, from the same last iterate and with the same wall load. K2 below compares the two where the test's scales make them the same number.
- **A solved translation is recorded with its own units.** The columns are `time_s, position_m, speed_m_s, acceleration_m_s2, fluid_force_n, connector.<c>_n, power_w, coupling_iterations, coupling_residual_n`. Its entry of the summary has `"dof": "translation"`, and its speeds are in m/s; that of a rotation has no such key and keeps its bytes. The rules
  of the outcomes are ratios of speeds and of loads and apply as they are.
- A solved translation beside the rotor of a sliding pair (a lumped motion) so far had a file with a header and no rows. It now has its rows.

**A prescribed motion on a dynamic mesh is not recorded.** The acceptance says "prescribed or solved"; the lead's later sentence says "a case without a solved motion keeps its files byte for byte", and a prescribed `region_motion` is such a case: its `metrics.json` would gain a key. The later and stricter sentence is followed. The recorder can take a
prescribed motion here as it does on the sliding mesh; the change is kept as a patch in the scratch folder for the lead's word, and until then this clause of the acceptance is **open by instruction**. Motions of `six_dof` and of the displacement expressions have no name and stay unrecorded.

## Checks

`crates/rcfd-api/tests/dynamic_mesh_history_f1298.rs` (H, K, T, O, S), `crates/rcfd-api/tests/dynamic_mesh_files_f1298.rs` (W), `crates/rcfd-mcp/tests/dynamic_mesh_metrics_f1298.rs` (Q). "Row n" is the row of the tolerance table ([the table](../process/tolerances.md)).

The runs. **Flap**: the plate of ADR 1362 on the coarse mesh (988 cells, `dt` 0.04 s) with the slope recorded there, `a` = 5.783888e-2 N m/rad: `r` = 0.7 to 3 degrees, `r` = 1.3 to 25 s. **Turning box**: the rigid box of ADR 1258 E1 (`box_2d`, 20 x 2 cells, `dt` 0.005 s) about its centre, inertia 0.5, a constant torque of 0.5 N m and a damper of
5 N m s, so a time constant of 0.1 s and a balance at 0.1 rad/s; to 1 s, a real spin-up. **Piston**: the spring-mounted piston of ADR 1258 P2 (explicit, mass 0.2) and P3 (strong, mass 0.01), 100 steps.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| H1 flap, both `r`: time, angle, speed, acceleration, fluid torque and both connectors of every recorded row against the rows made as in the test of ADR 1362; largest difference of a column over its largest value | `<= 1e-12`, same number of rows | acceptance ("row by row to round-off"); tolerances row 2 | 1e-14 (time), else 0 | 100 | code verification |
| H2 flap: `coupling_iterations` is 1 after the first row; the residual of row `n` equals `abs(T_(n+1) - T_n)` of the fluid torque | equal, bit for bit | ADR 1260 D2 | equal | exact | code verification |
| H3 control of H1: the rows of `r` = 1.3 made with a stiffness larger by 1e-6 | the spring's column `> 1e-12` | negative control of H1 | 1e-6 | 1e6 | code verification |
| O1 flap `r` = 0.7: `fired` in the written `summary.json` | exactly `runaway` | acceptance | as ADR 1362 D1 | exact | code verification |
| O2 flap `r` = 1.3: `fired` in the written `summary.json` | neither `runaway` nor `spin_up` | acceptance; the lead's clause | empty | exact | code verification |
| O3 turning box, a real spin-up: `fired` to 1 s, and of its rows up to 0.3 s, where the speed still rises | exactly `spin_up`, `balance`; exactly `spin_up`, of the end of the run | the lead's clause (the other case) | as stated | exact | code verification |
| O4 turning box: the balance speed against the torque over the damping, 0.1 rad/s | relative `<= 1e-2` | the fluid's moment (about 1e-5 N m of 0.5) and the balance rule's own band, `delta` | 1e-3 | 10 | code verification |
| S1 synthetic: a speed that rises to 1 and falls to `s` at the end, not steady, `s` = 0.51 and 0.49 | exactly `spin_up`; nothing | the new clause, both sides of 0.5 | as stated | exact | code verification |
| S2 synthetic: a speed that rises to 1 and settles in balance at `s` = 0.011 and 0.009 | exactly `spin_up`, `balance`; exactly `balance` | the new clause, both sides of 0.01 | as stated | exact | code verification |
| S3 synthetic: the kicked return `(1 - t) exp(-t)` cut at 64 times between 1.2 and 10, and its mirror | never `spin_up` | the lead's clause, at any end of the run | as stated | exact | code verification |
| K1 strong piston and strong flap (`r` = 1.3, 20 steps): `coupling_iterations` against the coupling records, step by step; some step has more than 1 | equal | acceptance | 2 to 6 | exact | code verification |
| K2 strong piston with `force_scale` = `moment_scale` = 1, larger than its force and moment: `coupling_residual_n` against the record's `residual` times 1 N | relative `<= 1e-12` | tolerances row 2; the force has one component | 1e-16 | 1e4 | code verification |
| K3 strong flap with both scales 1000: `coupling_residual_nm` against the record's `residual` times 1000 N m | not above, to `1e-12` relative | the axis component is at most the norm | below | none | code verification |
| T1 both pistons: position, speed, acceleration and fluid force of every row against `dynamic_motion()` after the step | equal, bit for bit | acceptance ("recorded with its own units") | equal | exact | code verification |
| T2 both pistons, first row included: mass times acceleration less the fluid force and the spring's force, over the largest force; the spring's force against `-k x` | `<= 1e-12`, both | tolerances row 2; ADR 1260 T1 | 1e-15 | 1000 | code verification |
| T3 the header of the piston's file, the key `dof`, and the CSV read back against the history | as stated above; equal | the design | equal | exact | code verification |
| W0 five steps of cases without a solved motion: a prescribed `region_motion` on the rigid and on the smoothed mesh, a displacement expression, a `six_dof` piston. Names of the files; hash of each against a build of the base's sources | the four files of today; equal | the lead ("byte for byte"); tolerances row 1 | equal | exact | unchanged default output |
| W1 five steps of the turning box and of both pistons: the files of today have the hashes of the base's build; the only further files are `motions/<name>.csv` and `motions/summary.json` | equal; as stated | acceptance ("keep their bits", "the files gained are named") | equal | exact | unchanged default output |
| Q1 the turning box as a project run: `read_metrics` returns under `motions` exactly the run's `summary.json`, `fired` = `spin_up` | equal | acceptance | equal | exact | code verification |
| X existing tests, unedited: rcfd-api `region_motion_f1070` (motion against `six_dof` to the bit, explicit and strong), `motion_mesh_bits_f1065`, `motion_mesh_f1065` where present, `motion_outcomes_f1072`, `motion_history_f1072`, `motion_files_default_f1072`, `solid_reads_motion_history_f1074`, `sprung_flap_f1084`, `approved_keys_f1306`, `baseline_hashes`, `case_hashes_w48u`, `rules_w19c`; rcfd-mcp `motion_metrics_f1072`; rcfd-cli `docs_site` | 0 failed | rules 3 and 7 | 0 failed | exact | unchanged default output |

W0 and W1 print a line per file; the script compares the lines of this branch with those of the same test file on the base's sources (this registration's commit), each tree with its own target folder. A file whose bytes differ between two runs of the base is compared by name and named. On the base the assertions on `motions/` fail, as they must: that is the
negative control of W1.

Record, ignored in the suite: H1, O1 and O2 on the base mesh of ADR 1362 (3952 cells, `dt` 0.02 s, `a` = 5.920760e-2), about five minutes.

**Mutations**, on a copy with a target folder of its own: MU1 the new clause is dropped (O2, S; committed); MU2 the share for the end of the run is 1.5 (O3); MU3 the load of a translation is read from the moment (T2); MU4 the recorder keeps the load of the first trial (K2, T1); MU5 the simulation does not hand out the dynamic mesh's recorder (Q1, H1); MU6 every run
writes the folder `motions` (W0).

## Decision rule

**Done** if every row meets its limit in the one registered run, every mutation is caught, and the lead settles the prescribed motion (accepted as unrecorded, or the patch applied with its own amendment first). **Partial** if a row misses or that clause stays open. A row that misses is recorded with its limit and becomes an ignored `*_known_miss` test.

## Not covered

`region_motion` beside `[mesh.sliding]` (F-1044), whose motion moves the walls inside the sliding step; a prescribed motion on a dynamic mesh (above); the balance rule at round-off speeds, which can still call a flap at rest steady; what the Studio shows. The history is written at the end of a run, as in ADR 1260.

## Open question for the maintainer

May the end speed of a spin-up be as low as half the largest speed? Recommended: yes, the fraction ADR 1260 already uses for "has come up".

## Amendment 1 (2026-12-22): solved motions only, chosen shares, and the outcomes before and after

Written before any build or run, on the lead's decision of 2026-12-22, which also accepts the new clause of the spin-up rule.

**Solved motions only.** The lead words the acceptance of F-1298, which is not on main yet: "prescribed or solved rotation" becomes "solved rotation" (ADR 1362, addendum 3, and its proposal). The reason: a prescribed motion is known from the case, and runs that exist keep their files byte for byte. The clause called open above is closed. The decision rule loses
its condition on the prescribed motion: **done** if every row meets its limit in the one registered run and every mutation is caught, else **partial**. To "Not covered" is added: a prescribed motion on a dynamic mesh. An untested change that would record one, `held-prescribed.patch` in the scratch folder, is not applied.

**The shares are chosen, not derived.** 0.5 and 0.01 are taken over from ADR 1260 because they are there; no theory or measurement gives them. `docs/case-schema.md` says so to users, with what they lose.

**The outcomes of the existing motion cases, measured.** "No existing test needs an edit" and "outcomes that stay" above are a reading of the tests. This row measures it:

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| O5 the outcomes of every motion history that the existing tests make, on the base's sources and on this branch: the outcome lines of the base that this branch does not have | exactly one: the flap of ADR 1362 at `r` = 1.3 (`sprung_flap_f1084`), `spin_up` on the base and nothing here | the lead's decision; tolerances row 1 | one | exact | unchanged default output |

How: in a copy of each source tree the same probe is added, by the script and never committed. `classify` prints a line with the test, the motion, the number of rows, the fired rules and the whole outcome (every number in full), and a recorder classifies its histories when it is dropped, so runs whose tests never ask for an outcome are measured too. The tests are the not
ignored ones of every existing rcfd-api test file that has a `[motions]` table or reads a history (29 files), unedited. Lines that only this branch has must come from runs on a dynamic mesh, which the base does not record; they are listed by test. The one expected difference is the control that the probe sees a change.

## Amendment 2 (2026-12-22): K2 missed, and a check in its place

Written after the registered run on 8c1c7d1e8 and before the mutations. **K2 missed**: 3.8e-6 against 1e-12. The registered limit stays, K2 stays missed, and it is kept as the ignored test `k2_the_residual_relative_to_itself_known_miss`.

Diagnosed on a scratch copy with the force of every iteration printed. K2 divides by the step's own residual, which the coupling takes down to 1e-15 N in some steps, and its source said "the force has one component". The solved force has round-off across the axis, about 1e-18 N. The record is the size of the whole vector, the column its part along the axis, so they
differ in the sixth digit of a number that is itself round-off (9.66241e-16 against 9.66245e-16 N); at residuals of 1e-11 N and more they agree in every digit. The recorder reads the same force as the coupling. The registered form of the check was wrong, not the code.

K2b takes its place in the suite. **Its result was known when it was written**, from the diagnosis, so it guards against a later change and is no independent evidence:

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| K2b as K2, the largest difference over the largest force of the run | `<= 1e-12` | tolerances row 2 | 2e-19 | 1e6 | code verification |

MU4 is run against K2b and T1 in place of K2 and T1.

## Addendum 1: results (2026-12-22)

The registered run was made once, on 8c1c7d1e8, release, 2 test threads, with no exploratory run before it. Build and clippy (`-D warnings`, rcfd-fv, rcfd-api, rcfd-mcp, all targets) were clean at the first try. K2b and the mutations ran on the commit of amendment 2, which changes a test file and this ADR only.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| H1 flap, `r` = 0.7 and 1.3, 403 and 626 rows | `<= 1e-12` | time 1.0e-14 and 1.4e-14, every other column 0 | yes |
| H2 | bit for bit | equal | yes |
| H3 | `> 1e-12` | 1.0e-6 | yes |
| O1 | exactly `runaway` | `runaway` | yes |
| O2 | neither | nothing fired | yes |
| O3 to 1 s; to 0.3 s | exact | `spin_up`, `balance`; `spin_up` of the end of the run | yes |
| O4 | `<= 1e-2` | 2.0e-4 | yes |
| O5 | exactly one | one of 459 lines, the flap at `r` = 1.3 | yes |
| S1, S2, S3 | exact | as registered | yes |
| K1 | equal | equal; 3 iterations (piston), 3 to 4 (flap) | yes |
| **K2** | `<= 1e-12` | **3.8e-6** | **no** |
| K3 | not above | not above | yes |
| T1, T3 | bit for bit | equal | yes |
| T2 | `<= 1e-12` | 1.5e-16 explicit, 4.4e-17 strong; the spring 0 | yes |
| W0, W1 | equal | the 28 files of the base have the same hashes here; 6 more, `motions/<name>.csv` and `motions/summary.json` of the three solved cases | yes |
| Q1 | equal | equal, `spin_up` | yes |
| X | 0 failed | 0 failed: 77 passed in rcfd-api, 1 in rcfd-mcp, 2 in `docs_site` | yes |
| Record on the base mesh, 805 and 1251 rows | as H1, O1, O2 | time 1.6e-14 and 1.8e-14, else 0; `runaway`; nothing | yes |
| K2b (amendment 2, result known before) | `<= 1e-12` | 2.1e-19 | yes |

- **O5**: the 29 files gave 459 outcome lines on the base and 484 here, 259 tests passed on each and none failed. The base's line that is missing has `spin_up` with a final speed of -1.06e-6 rad/s; the same history now has no outcome. The other 25 lines that only this branch has are of histories on a dynamic mesh, which the base does not record.
- **W1's control**: on the base its assertion on `motions/` failed, as it must. No file of the base differed between its two runs.
- In O2 the flap's largest return speed is 0.11 of the kick and its end speed 3.5e-4 of it, so either share would have refused the final speed at the end of this run. The larger share matters when a run is cut earlier (S3).

**Mutations**, on a scratch copy with a target folder of its own, after a clean control: MU1 caught by S1, S3 and O2; MU2 by O3 and S1; MU3 by T1; MU4 by T1 and K3; MU5 by W1, Q1 and every row that needs a history; MU6 by W0. In MU3 and MU4 the test stops at T1, so T2 and K2b were not reached.

**Verdict: partial** by the decision rule, for K2 alone. The cause is in amendment 2.

Size (actual): partial; 0; 1; 0; 300000

### For the lead: roadmap entries

> status: partial

> ADR 1363, 2026-12-22, partial: a run with a solved dynamic_mesh.region_motion, rotation or translation, explicit or strong coupling, writes motions/<name>.csv and motions/summary.json, and read_metrics returns the summary. For the sprung flap of ADR 1362 the recorded history equals the one its test makes (time to 1.8e-14, every other column to the bit); it is runaway at 0.7 times the slope and has no outcome at 1.3 times. The spin-up rule of ADR 1260 gained a clause: the final speed is at least 0.5 (end of the run) or 0.01 (balance, oscillation) of the largest speed; both shares are chosen, not derived. Of 459 outcome lines that the existing tests make, one changed, that flap's false spin_up. Files of today keep their bytes, with and without a solved motion. A translation has columns in m, m/s and N. Six of six mutations caught. Prescribed motions on a dynamic mesh are not recorded.

> gap: One registered row missed: K2, the residual column against the coupling record, relative to the residual itself, 3.8e-6 against 1e-12. The check was wrong, not the code: the residual falls to 1e-15 N, where transverse round-off counts. Over the largest force the two agree to 2.1e-19 (K2b, written with its result known). To close: register that form on a case not yet run.

The same entries are in `docs/roadmap/proposals/1363-F-1298.json`.

## Amendment 3 (2026-12-23): the residual against the record on a new case, and two mutations at the checks they were meant for

Written before any code or run of the rows below, on the lead's decision of 2026-12-22. K2 stays recorded as missed and stays ignored.

**The form of K4 was chosen knowing the results of K2 and K2b.** What is not known is the outcome on this case, which has not been run.

**The case.** The sprung plate again (coarse mesh, smoothed, `dt` 0.04 s), as a rotation with other numbers: stiffness 1.7, damping 0.4 and inertia 0.3 times the slope `a` = 5.783888e-2, rest angle -0.05 rad, start speed 0.02 rad/s, 60 steps (2.4 s), in which the plate turns towards its rest. The moment of the stream on the turning plate is no difference of two equal
sides. The hinge point is put at mid-depth, `origin = [0, 0, 0.05]`, so that the forces in the plane give no moment across the axis. Strong coupling with `relaxation = "fixed"` and `added_mass` 0.857 times the inertia, so a factor 0.7: with the plate's added inertia of about 0.14 of its inertia the change shrinks by about 4 an iteration instead of falling to round-off. `tolerance` 1e-7,
`moment_scale` 1 N m, above every moment of the run, `force_scale` 1e6 N, so that the force never decides: the record's residual is then the size of the last change of the moment vector in N m, expected between 2e-8 and 1e-7.

**The limit of K5, derived beforehand.** The column is `abs(r_z)`, the record `sqrt(r_z^2 + r_x^2 + r_y^2)`, of the same numbers. Their relative difference is `t^2 / (2 r^2)` with `t` the part across the axis, plus a few units of round-off `u` = 1.1e-16 for the root. Across the axis there is only round-off: a sum over `n` = 30 wall faces is wrong by at most `n u S`, `S` the sum of the sizes
of the face moments, and the difference of two such sums by twice that. With pressures of the order of `rho U^2` = 1 Pa on two sides of 0.1 m^2 at arms up to 0.5 m, `S <= 0.1` N m, so `t <= 7e-16` N m. For `r >= 1e-9` N m the relative difference is at most 2.4e-13. The limit is K2's 1e-12, a factor 4 above. The first five steps are left out: the plate starts into a moving
fluid, and the pressure of that start is far above `rho U^2`.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| K4 the new case, all 60 steps: the largest difference of `coupling_residual_nm` and the record's residual times 1 N m, over the largest fluid moment | `<= 1e-12` | tolerances row 2; K2's limit, K2b's form | 1e-18 | 1e6 | code verification |
| K5 the new case, steps 6 to 60 with a residual of at least 1e-9 N m: the difference over the record's residual | `<= 1e-12` | the derivation above; what K2 was meant to show | 1e-15 | 1000 | code verification |
| K6 the premise: the number of steps K5 looks at; the largest fluid moment | at least 30 of 55; `< 1` N m | the lead ("a good part of the history"); the scale must decide | 55; 5e-3 | 1.8 | code verification |
| K7 the new case: `coupling_iterations` against the records | equal, some step above 1 | as K1 | 6 to 8 | exact | code verification |

**Mutations.** MU3 and MU4 stopped at T1, so that T2 and K2b were never reached. T2 and K2b get test functions of their own, without T1 before them, and so do K4 to K7. One run each, on a scratch copy of the tip after a clean control: **MU3 must fail T2** (`t2_...`), and **MU4 must fail K2b** (`k2b_...`) **and K4** (`k4_...`).

**Decision.** K4 to K7 stand in for K2 in the decision rule: **done** if all four are met in the one registered run, both mutations fail where they must, and the file's other tests still pass. Otherwise **partial**, with what is missing in the gap.

## Addendum 2: results of amendment 3 (2026-12-23)

One registered run, on 0c414462b, with no run of the new case before it. Build and clippy (rcfd-api, all targets, `-D warnings`) were clean at the first try. The commit changes tests only, so the other rows of addendum 1 stand.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| K4 | `<= 1e-12` | 0, all 60 steps | yes |
| K5 | `<= 1e-12` | 0, steps 6 to 60 | yes |
| K6 | at least 30 of 55; `< 1` N m | 55, records from 2.3e-8 to 9.8e-8 N m; 6.2e-3 N m | yes |
| K7 | equal, some above 1 | equal; 5 to 8 iterations in the first 20 steps | yes |
| The file's other tests | pass | 10 passed, 0 failed; the known miss of K2 and the base-mesh record are ignored | yes |

The two numbers agree to the last bit here: where the residual is 1e-8 N m the round-off across the axis is lost in the sum of squares. In K2's piston the residual itself was round-off in some steps.

**Mutations**, one run each on a scratch copy of 0c414462b after a clean control of the same functions:

| Mutation | Must fail | Measured | Caught |
| --- | --- | --- | --- |
| MU3 the load of a translation read from the moment | T2 | equation of motion 0.19 against 1e-12 | yes |
| MU4 the recorder keeps the first trial's load | K2b | 0.75 against 1e-12 | yes |
| | K4 | 0.36 against 1e-12 (K5, printed before the assertion: 6.5e3) | yes |

**Verdict: done** by the decision rule of amendment 3. K2 stays recorded as missed. This entry replaces that of addendum 1.

Size (actual): done; 2; 2; 0; 350000

### For the lead: roadmap entries

> status: done

> ADR 1363, 2026-12-22, done: a run with a solved dynamic_mesh.region_motion, rotation or translation, explicit or strong coupling, writes motions/<name>.csv and motions/summary.json, and read_metrics returns the summary. For the sprung flap of ADR 1362 the recorded history equals the one its test makes (time to 1.8e-14, every other column to the bit); it is runaway at 0.7 times the slope and has no outcome at 1.3 times. The spin-up rule gained a clause: the final speed is at least 0.5 (end of the run) or 0.01 (balance, oscillation) of the largest speed; both shares are chosen, not derived. Of 459 outcome lines that the existing tests make, one changed, that flap's false spin_up. Existing files keep their bytes. A translation has columns in m, m/s and N. The coupling columns equal the coupling records on a turning plate, over the load and over the residual itself (limit 1e-12). The first form of that check (K2) missed on a residual that was itself round-off; it stays recorded as a known miss. Six of six mutations caught. Prescribed motions on a dynamic mesh are not recorded.

The same entries are in `docs/roadmap/proposals/1363-F-1298.json`.
