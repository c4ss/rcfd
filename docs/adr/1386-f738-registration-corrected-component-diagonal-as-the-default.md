# ADR 1386: F-738 registration: the corrected component diagonal as the default

Status: **REGISTERED 2026-12-23, written before any code of F-738 and before any run of its checks.** Before this text code, tests and records were read and nothing was built or run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f738-corrected-diagonal.md` ([the brief](briefs/f738-corrected-diagonal.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f738-corrected-diagonal` at
a018fda6e. Scratch folder `E:/projects/cfd/w49i-work/f738-scratch` (S below).

Size (agent): partial; 1; 0; 1; 160000

## The two decisions of the maintainer

- **2026-11-17**, on this item: "F-738: flip to corrected diagonal, guarded (option c of ADR 0650 Q1); re-register packed_bed, hashes, goldens; rerun the 11 tests + the un-run t3d test. Approved."
- **2026-11-18**, one day later, on other default changes (F-775, F-694, F-364, F-365 and others; for example [ADR 0254](0254-f355-registration-immersed-second-order-forcing-in-transient-piso.md)): "The default change is not approved now: it moves existing flow results, and it waits until the fan path needs it."

F-738 is not named in the second, so its approval was never withdrawn. The lead does not treat it as sure and asks again. Therefore **this branch does not change the default**. The flip and every re-recorded value are patches in S, applied only on a hosted branch that is named a measurement.

## Acceptance, by clause

| Clause | Text, shortened | Here |
| --- | --- | --- |
| a | the decision on ADR 0650 Q1 is applied | not on this branch: patch `flip.patch` in S |
| b | the transient split is guarded to cells whose component diagonals differ, so that symmetry-free 3-D transient results stay bit-identical | committed: D1, checks G1 to G5 |
| c | packed_bed, hash tables and goldens re-registered with approval | patch `records.patch` in S |
| d | the 11 tests of ADR 0650 B3 and the t3d test are rerun with their limits | hosted runs: E1, E3 |

## Why

The averaged diagonal gives the flow along a symmetry-type plane a sink `(a_P - a_t) u_t`. Known sizes: bulk velocity -73 % in an SST half channel and u_max 12.75 for 50 in a laminar one ([component-diagonal-default.md](../component-diagonal-default.md)); 20 % in velocity and 34 % in pressure on a sliding block, and first order in time where second is documented (F-1313, ADR 1382, quoted from the lead's brief). A case file does not say so.

## Design

**D1, the guard (committed).** In `PimpleSolver`'s corrector and in `lag_map`, `(a_P - a_k) u_k` is added only in cells where the diagonals of the active components are not all bit-equal, as `simple.rs` and `varden.rs` do. Elsewhere `HbyA = H/a_P`, the expression of `averaged`. It is right because a component's diagonal gets the same terms in the same order for every component except the boundary coefficient of a condition that acts on one component. In other cells the split is a rounding error `(a_P - a_k) u_k` of the mean of equal numbers. **It does change the last bits of a case that writes `corrected` in cells away from such planes.** So a recorded bit pattern of such a case can move: G6 looks for them.

**D2, library defaults stay.** `SimpleSolver::new`, `PimpleSettings`, `VdSettings` keep `false`; the case key hands its value over. A library caller chooses, its tests pin the averaged numbers, and no case goes through a library default: `sim.rs`, `vd.rs` set the field always. `design/adjoint.rs` builds its own `SimpleSettings`: it is a two-dimensional duct with walls; to be checked for symmetry planes (E4).

**D3, where `corrected` is refused today.** Three places, one more than the brief names. The rule: none of them may refuse a case that ran yesterday, and none may drop the correction in silence. So each gets support.

| Place | Why refused | Is the refusal needed | Decision |
| --- | --- | --- | --- |
| consistent correctors, `sim.rs`, ADR 0223 E5 | the pair was not derived when the key was wired | no. [ADR 0258](0258-f322-registration-consistent-correctors-one-settings-value-and-extended-combinations.md) X2: the compensation cancels at `p = p*` whatever `HbyA` is, so the pair needs no term; periodic faces the same (ADR 0360). A moving mesh adds the mesh flux and the wall flux to `phiHbyA`, both free of `a_k`, so X2's argument holds there too. It was never tried | library opt-in `consistent_moving_component_diagonal` accepts the pair on a moving mesh (committed, check C1). The case key's refusal goes with the flip: an existing test asserts it |
| mesh adaptation, `sim/adapt.rs`, ADR 0262 | the loop builds a fresh `SimpleSolver` per mesh, and the correction was a field of the solver, not of its settings, so it would have been lost | no, once it is carried | `SimpleSettings::component_diagonal`, taken over by `SimpleSolver::new` (committed, check A1). The refusal, its row in `feature_registry.json` and that row's test go with the flip |
| overset, `rcfd-fv/src/overset.rs`, ADR 0219 S2 | its own corrector loop has no split | no; a `box_2d` background can have symmetry planes | the split with the guard in the loop and in its lag estimate (committed, checks O1, O2) |

**D4, an old and a new run never look identical.** The settings tree holds every default as data.

- *Settings hash and study fingerprint*: they contain the key's value. A file without the key gets another hash after the flip, a study made before refuses with "the base case changed" and its stored evaluations are not reused. A file that writes `averaged` has the hash it had. Nothing to build; checked by H1.
- *Saved cases*: `Case::save` and the container write every value, so a case the tool wrote says `averaged` and keeps its results. Only hand-written files without the key change.
- *Runs of a project*: `run.json` holds the hash of the case **text** and `rcfd <version>`. Both can be equal before and after, and a design study adopts a run by exactly these (ADR 0201 S1). This is a gap. **Built:** `rcfd_project::records::NUMERIC_DEFAULTS`, a counter of changes of default numerics, 0 today. When it is above 0 a new run records `settings.numeric_defaults`; a study adopts a run only if the recorded value (absent = 0) is the present one. The flip sets it to 1. With 0 no byte changes.
- *Restart files*: they hold no numerics. **Built:** `meta.component_diagonal`; the report of `restart_from` gets the field `component_diagonal` with both values when the file's value differs from the run's or is absent and the run has `corrected`. No refusal: a steady restart converges to the solution of its own setting, and a transient one continues with the new setting from the old state, which the report says.

**D5, the lag estimate** uses the frozen matrices with the same split, so it follows the step. With `corrected` it can choose another number of correctors in a case with symmetry planes; nothing else.

**D6, generators and recipes.** No template, example project, tutorial or Python recipe writes a symmetry-type condition (read by search). Shipped files that do: `cases/packed_bed/packed_bed.toml` and `bench/speed/c11_sliding_annulus.toml`.

**A risk, by hand.** In a corrector the component with the large diagonal takes `u <- (H + (a_P - a_n) u)/a_P`. An error of `u_n` is multiplied by `(a_P - a_n)/a_P`, between 0 and **-2** in three dimensions and between 0 and -1 in two. The predictor starts each step at the fixed point, so what is multiplied is the splitting error only, and the next predictor divides it by `a_n dt/V`. With 2 correctors that is at most 4, with 10 it is 1000. G4 measures it on a thin layer.

## Predictions

| What | Prediction | Size |
| --- | --- | --- |
| `baseline_hashes` | the row `packed_bed` alone, (60, 19e53df373637262) to (16, fb46cdfee5d0d781) as in ADR 0650 B1 | u_y 8e-7 to 0; 16 iterations for a stall |
| shipped cases | `packed_bed` and the bench case `c11_sliding_annulus` | c11: up to tens of percent near the planes |
| settings hashes | every case without the key; about 30 to 60 test files hold such a hash or a golden | text only, no flow result |
| tests of ADR 0650 B3 | 9 of the 11 move. c1 and c4 of `consistent_correctors_case_f301` pass, as the refusal is gone | c2 of that file fails instead, on its arm "component diagonal" |
| tests added since | `feature_registry_f1111` (row `am_component_diagonal`); some of the about 45 sliding files of F-1313 with recorded numbers | up to tens of percent |
| `transient_sources` t3d | passes, bit-identical: no symmetry-type condition is expected there | 0 |
| 3-D transient cases without such planes | bit-identical, against 1e-15 in ADR 0650 B2c | 0 |

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| G1 | b | 3-D box with walls, moving lid, `corrected` against `averaged`, 20 steps: piso Euler, piso BDF2, pimple with 3 relaxed outer iterations; every bit of u, p, phi | equal | tolerances.md, bit identity | equal | exact | unchanged default output |
| G2 | b | G1 on a moving mesh (`step_ale`, the box stretched in x) | equal | as G1 | equal | exact | unchanged default output |
| G3 | b | transient plug beside a symmetry plane, 40 steps, `corrected` | `<= 1e-10` | ADR 0074 A9 | 2e-16 | 5e5 | code verification |
| G3n | b | G3 with `averaged` (negative control) | `>= 0.1` | ADR 0074 (0.79), less a factor of 8 | 0.79 | 8 | code verification |
| G4 | b | one layer of cells between symmetry planes, `4 nu dt/lz^2` = 1, 10, 30, 1e4, uniform in-plane flow with a 1e-3 disturbance of u_z in alternate cells, 2 and 10 correctors, 50 steps: largest velocity component along z at the end, over that at the start | `<= 1` | the disturbance has no source; growth is instability | `<= 1e-10` | 1e10 | code verification |
| G5 | b | pressure-lag estimate of G1's case, `corrected` against `averaged` | equal bits | as G1 | equal | exact | unchanged default output |
| G6 | b | the full gate with D1 to D4 and the default unchanged: failures the base gate does not have | 0 | rule 3 | 0 to 3 (recorded bits of cases that write `corrected`) | none | unchanged default output |
| H | b | exact solutions through a case file that writes `corrected`: laminar half channel, wall shear and u_max against the discrete solution | relative `<= 1e-6` | tolerances.md, closed form | 1e-9 | 1e3 | code verification |
| H1 | c | two cases without and with `averaged` written: equal bits of u, p after 20 iterations and equal hash; with `corrected` another hash | exact | tolerances.md, bit identity | equal | exact | unchanged default output |
| C1 | a | consistent correctors with `corrected` on a moving mesh, from a steady state of the default correctors, against the default correctors: velocity | `<= 1e-10` U0 | ADR 0258 S1D | 4e-12 | 25 | code verification |
| C2 | a | the same pair without the opt-in | refused, as today | ADR 0258 V2 | refused | exact | unchanged default output |
| A1 | a | adaptive steady run of a half channel, `SimpleSettings::component_diagonal`, two cycles: x-velocity against the same solver run on the final mesh with the solver's own flag | `<= 1e-8` relative | tolerances.md, two routes | 1e-10 | 100 | code verification |
| A2 | b | adaptive cavity with walls, on against off | equal bits | as G1 | equal | exact | unchanged default output |
| O1 | a | overset: plug between symmetry planes on the background, component at the flow's speed, `corrected`, 20 steps | `<= 1e-10` | ADR 0074 A9 | 1e-13 | 1e3 | code verification |
| O2 | b | overset with walls only, on against off, with the lag estimate | equal bits | as G1 | equal | exact | unchanged default output |
| R1 | c | restart report: file without the meta key, with `averaged`, with `corrected`, into runs of both values | the field is there in exactly the cases of D4 | D4 | yes | exact | code verification |
| R2 | c | with a counter of 1 a study does not adopt a run without it, and adopts one with it | yes | D4 | yes | exact | code verification |
| E1 | c, d | hosted gate with the flip: every test whose outcome differs from the base gate, with its reason and size | complete list | acceptance | about 60 | none | unchanged default output |
| E2 | c | `baseline_hashes` in E1: rows that move | `packed_bed` alone | the decision of 2026-11-17 | 1 | exact | unchanged default output |
| E3 | d | t3d of `transient_sources` with the flip, its own limits | passes | acceptance | passes | none | unchanged default output |
| E4 | a | places that build a segregated solver outside the case key, by reading | listed | D2 | 3 | none | unchanged default output |

A half channel or plug through the **default** itself is a check of the flip: test file in `flip.patch`, same limits as H and G3.

**Mutations**, each committed as a patch beside its test: M1 the guard removed in the step (G1); M2 the guard inverted, the split only where the diagonals agree (G3); M3 `SimpleSolver::new` ignores the setting (A1); M4 the split left out of the overset loop (O1); M5 the study ignores the counter (R2).

## Order of work

1. Library and tests on the branch, `cargo check` only on this machine until the lead gives room.
2. Hosted gate of the branch as it is (G6).
3. S: `flip.patch` (schema default, the two refusals, registry row, counter), then a hosted gate on `gate/f738-<date>-measurement` (E1 to E3). `records.patch` holds what the decision of 2026-11-17 names; `outside.patch` holds every other edit, for the maintainer.
4. Docs that are true with the default unchanged are committed; the users' passage of the flip is in S.

## Decision rule

**done** only if the maintainer confirms the flip and it is merged. **partial** if every check of b is met, E1 to E3 are reported and the patches are ready: this is what this registration expects. **todo** if G1, G3 or G4 is missed, as the flip would then not be safe to propose.

## Not covered

VOF (its own key, corrected since ADR 0114), the coupled and the density-based solver, the fractional step (no component mean), how well the consistent correctors damp per component with unequal diagonals, user files outside the repository, tests marked ignored.

## Open questions for the maintainer

1. The default, asked by the lead with the result of E1. Options: (a) flip with this guard and support; (b) keep `averaged` and rely on the warning SV305 of F-1223. My recommendation before the run: (a).

## Amendment 1 (2026-12-23, after the first run of the new tests, before any run of O1b)

The first run of the new tests (run 51252196576 at f7dea9b3c) met every row it holds except O1 and R2.

* **O1 is missed**: 3.0e-3 against `<= 1e-10` (averaged: 0.41). A diagnosis run (51253920863) shows that the set-up is not a plug. The same case with `fixed` sides, where the key changes no digit, is 2.9e-3 off the uniform flow with either value, in a cell next to the component's cylinder wall. The registration assumed an exact solution there. The limit stays; the test stays as `o1_overset_plug_between_symmetry_planes_known_miss`, ignored. Why an O-grid cylinder that moves with the flow disturbs it is not examined here; it does not depend on this item.
* **O1b** (new, row a): the uniform flow of ADR 0219 U, whose component has no wall, with `u = (1, 0, 0)`, the component moving at `(1, 0)` and turning at 1 rad/s, `ymin` and `ymax` `Symmetry`, `corrected`, 20 steps of 0.01, over the cells that are not holes: largest velocity deviation `<= 1e-10`, ADR 0219 U1's limit. Control: `averaged` above 1e-4. Prediction: 1e-13. Mutation M4 is caught by O1b instead of O1.
* **R2**'s test wrote a `status.json` without the required fields `step` and `time`, so no run was read. The file is completed; the check and its limit are unchanged. The diagnosis run met it.

## Addendum 1: results (2026-12-23)

Hosted Windows runs; nothing was built or run on the maintainer's machine beyond `cargo check`.

| Check | Limit | Result | Met |
| --- | --- | --- | --- |
| G1, G2, G5 walls-only box, fixed and moving mesh, lag estimate | equal bits | equal | yes |
| G3; G3n plug beside a symmetry plane | `<= 1e-10`; `>= 0.1` | passed; passed | yes |
| G4 one layer between symmetry planes, eight set-ups | `<= 1` | passed | yes |
| G6 full gate, default unchanged (run 51252208796, f7dea9b3c) | 0 failures the base does not have | 8095 passed; the 2 failures are this item's own O1 and R2 (amendment 1) | yes, see deviation 1 |
| H half channel; H1 packed bed with a written value | `1e-6`; exact | passed; (60, 19e53df373637262) and (16, fb46cdfee5d0d781) | yes |
| C1, C2 consistent correctors on a moving mesh | `<= 1e-10`; refused | passed | yes |
| A1, A2 adaptive loop | `<= 1e-8`; equal bits | passed | yes |
| **O1** overset plug, component with a wall | `<= 1e-10` | **3.0e-3** | **no** |
| O1b overset uniform flow, component without a wall | `<= 1e-10` | passed; averaged 0.157 | yes |
| O2 overset with fixed sides | equal bits | equal | yes |
| R1, R2 restart report, study adoption | as D4 | passed | yes |
| E1 full gate with the flip (run 51252570818) | complete list | 39 of 8101 tests change outcome, below | yes |
| E2 rows of `baseline_hashes` that move | `packed_bed` alone | the test stops at `packed_bed`; with that row edited it passes, so the others stay | yes |
| E3 t3d of `transient_sources` with the flip | its own limits | passes (592 s; 325 s without the flip, on another hosted machine) | yes |
| E4 solvers built outside the case key | listed | `design/adjoint.rs` (no symmetry condition possible); the library's own defaults, unchanged | yes |

A passing test does not print its numbers in the gate's log, so the rows say "passed" where the number is not on record.

**Mutations**: M1 fails G1 (BDF2) and G2, M2 fails G3 (and G1, G2, C1), M3 fails A1, M4 fails O1b (0.157), M5 fails R2. Five of five.

### E1: what the flip moves

**Covered by the maintainer's answer of 2026-11-17 (19 tests, `records.patch`)**

| Test | What moves |
| --- | --- |
| `baseline_hashes::shipped_cases_match_registered_hashes` | packed_bed (60, 19e53df373637262) to (16, fb46cdfee5d0d781) |
| `component_diagonal::averaged_is_the_default...`, `w34c_component_diagonal_transient::w1` | name the default |
| `duct_diagnosis::a6` | the defect it shows is gone, 4.4e-13; `averaged` written |
| `lumped::z4_*` (2) | relative criterion on a zero pressure; floor 1e-4 m2/s2 for p |
| `cosim_case_f444::k2`, `k3` | the hand-built solver takes the case's value; 2.9e-3 of the amplitude without it |
| `film_gas_f292::d3`, `d3b` | settings hash |
| `case_hashes_w48u::h1` | 29 recorded lines: settings, TOML and JSON hash; no mesh hash |
| `dispersion_f255::d2` (2), `erosion_presets_f254::g8`, `inverse_volume_f290::d0`, `wall_pressure_defaults_flip::d0`, `sliding_deforming_case_f1044::d1` | settings hashes, 1, 2, 5, 3 and 3 cases |
| `participation_checks_f1118::e1`, `validate_case_shell_default_bits_f1247::b1` | digests of reports that contain the settings, 3 and 1 |

Of the 11 tests of ADR 0650 B3, `consistent_correctors_case_f301` c1 and c4 pass unedited, by D3.

**Not covered (20 tests, `outside.patch`, 14 files)**

| Test | Size of the change | Edit |
| --- | --- | --- |
| `sliding_named_interface_f1031::b1`, `sliding_sector_named_interface_f1092::b1`, `motion_mesh_bits_f1065::b1`, `b2` | recorded bits of braked sliding flow | `averaged` written in the case text; every recorded number stays |
| `inertia_inside_project_f1261::e1`, `e2` | the same | the same, and one digest of reports: the written key is in them |
| `sliding_defect_f1258::p` | keep alone: M 9.9e-3 and 2.1e-2 against 6.8e-3 and 1.4e-2 | `averaged` written |
| `symmetry_uniform_f712::a2_a3`, `a5_a6` | the drag they show is gone, 4.4e-16 | `averaged` written |
| `sliding_deforming_case_f1044::t1`, `t2`, `i3`, `sliding_point_numbering_f1044::k` | case against library: velocity 0.58 to 1.5, limit 1e-12 | `component_diagonal = true` in the library solver |
| `consistent_correctors_case_f301::c2` | the refusal is lifted | its arm removed |
| `feature_registry_f1111::z1`, `z2` (and the count of `z2b`) | one condition fewer | row removed; 125, 135, 270, 7154 to 124, 134, 268, 6960 |
| `build_mesh_2d_blocks_f1090::e3` | a copy of the packed_bed row | as `baseline_hashes` |
| `shipped_store_adr0748::d1` | store of packed_bed | one hash |
| `design_journal_f274::b` | 25 of 48 lines: 11 by the settings hash, 14 `run.json` by the counter as well | new lines |
| `continue_f287::r1c` | `run.json` has the key `numeric_defaults` | the key in the list |

With both patches applied the affected binaries pass (runs 51300590519 and 51304418908).

**Against the list of ADR 1382 addendum 1.** Its two recorded hash tables move as said. Of its 12 files of records only `sliding_defect_f1258` fails; of its 19 files of comparisons only `sliding_deforming_case_f1044` and `sliding_point_numbering_f1044`, both against a library run. The other files pass; numbers they print inside their limits, and their ignored records, belong to the braked flow and were not read or run again.

**What users have to do**, if the default is flipped: nothing for a case without a symmetry-type condition. Otherwise expect new, better results, or write `component_diagonal = "averaged"` under `[solver]` for the old ones, which also gives the old settings hash. Studies in a project run anew; `rcfd study` refuses to continue an older study unless its base case writes the old value. The text for the changelog is in `docs.patch`.

**Deviations.** (1) The base gate (51248597236) ended at its time limit after 6837 of 8084 tests, 0 failed; G6 is therefore judged by the branch's own run, which has no failure in an existing test. (2) That run is on f7dea9b3c; the commits after it change only this item's tests, documents and this record. (3) The first run of mutation set a stopped at the format check, as the patched lines were not in rustfmt's form; it ran again formatted. (4) Patch files of M4 and O1b were moved to `rcfd-fv` with amendment 1.

**Not run**: tests marked ignored (2122), with either default; a Linux gate; user files.

**Open.** The disturbance of O1, 2.9e-3 beside a cylinder wall that moves with the flow in an overset case, with either value. Studio does not show the counter `numeric_defaults`.

Size (actual): partial; 1; 1; 0; about 600000

Decision: **partial**, by the registered rule: the checks of group b are met, E1 to E3 are reported and the patches are ready. The flip, its records and the lifted refusals of the case tree wait for the maintainer.

### For the lead: roadmap entries

> status: partial

> ADR 1386, 2026-12-23, partial: solver.component_diagonal = corrected is ready to be the default, and the default is unchanged. The transient split acts only in cells whose component diagonals differ, so cases without a symmetry-type condition keep every bit with either value; the split also works on overset meshes, in the library's adaptive loop and with the consistent correctors on a moving mesh; restart reports name a changed value, and runs can record the numerical defaults they were made under. The full Windows gate with the default flipped changes 39 of 8101 tests: 19 are covered by the maintainer's answer of 2026-11-17, 20 are not. All pass after the edits kept as patches. The transient_sources t3d test passes with the flip. Sizes: packed_bed 1.3e-5 in velocity and 16 iterations instead of 1700; the sliding annulus of bench C11 29 percent in velocity. One registered check is missed, an overset plug whose set-up is not exact with either value.

> gap: The default is still averaged: the maintainer decides on the flip and on the edits of 20 tests that the answer of 2026-11-17 does not cover. Until then a case file with [mesh.adapt] or the consistent correctors still refuses corrected.

## Amendment 2 (2026-12-23, at the merge with batch 19, written before any run of the merged tree)

F-1314 (ADR 1383) and F-1317 (ADR 1395) rebuilt the restart file, and their tests hold the keys and the bytes of files without a gap. D4's entry `meta.component_diagonal` is therefore written only when it says something new:

* **Written** only when the run's value is not `averaged`, in one place for both writers and for files with and without a turbulence state. A run with today's default writes the file of F-1314 and F-1317 byte for byte.
* **Read:** a missing entry means `averaged`, always. That is true of every file without it: before this item `averaged` was the default, a run that wrote `corrected` left no entry (such a file is read as `averaged`, and the report then names a difference that is not there), and from now on `corrected` is entered.
* **The rule is tied to the word `averaged`, not to the default** (`OLD_DIAGONAL` in `sim/restart.rs`). If it followed the default, the flip would turn every older file into a `corrected` one without a word.
* **After the flip** the files of all cases that do not write `averaged` have the entry `corrected`; a case that writes `averaged` leaves none. An older file continued under the new default is reported as `{"file": "averaged", "run": "corrected"}`. Tests that hold the keys or the bytes of a default file then change; they are listed with the other edits outside the approval.
* An rcfd from before this item ignores the entry.

The report's `file` is now `averaged` for an older file, not null. R1 checks this and that `averaged` leaves no entry; its limit, "in exactly the cases of D4", is unchanged.

## Addendum 2: the merge with batch 19 (2026-12-23)

**The merged tree, default unchanged** (f8402f6ce, selected run 51308268679: this item's tests, both restart suites, `baseline_hashes`, the tests of the key, 20 binaries): no failure; format check and clippy pass. No test of F-1314 or F-1317 is edited.

**The merged tree with the flip and all edits of addendum 1** (full gate in four shards, run 51308874689): 8229 passed, 1 failed, 2163 ignored. t3d passes. The failure is new in batch 19. The list of E1 grows by two tests, both outside the answer of 2026-11-17:

| Test | What moves | Edit |
| --- | --- | --- |
| `outer_criterion_keys_f692::h_the_defaults_stay_out...` | settings hash of a case without the key | 11438527974260944534 to 17281688529199541600 |
| `turbulent_restart_f1314::f1_f3_the_kinds_the_keys_and_the_sections` | a file of a default run has the entry of amendment 2 | `component_diagonal` in two lists of keys; edited before the run, so its failure was not seen |

With both edits these binaries pass (run 51333894178).

**The sorting of addendum 1 is changed at the lead's request.** Six tests in four files leave the covered list, as the words of the answer do not clearly hold them: `lumped::z4_*` (2; a criterion changes, not a record), `cosim_case_f444::k2` and `k3`, `participation_checks_f1118::e1`, `validate_case_shell_default_bits_f1247::b1`. Now 13 tests are covered (11 files) and 28 are not (20 files), 41 in all.

**New tests that take the default beside a symmetry plane and pass with the flip**: `sector_as_annulus_case_f1293`, `sector_as_annulus_flow_f1293`, `sector_as_annulus_warning_f1293` (rcfd-cli), `steep_faces_f1316` and `the_block_case_steps_as_its_solver` of `time_order_f1313`. The numbers that the flow tests print, and those of ADR 1357 and its addenda taken with the default, belong to the braked flow and were not read again. The other arms of `time_order_f1313` set the value in the solver, and `carry_defect_accuracy_corrected_f1313` and `residual_beside_symmetry_f1331` write it, so they do not move. `laminar_restart_f1317` has no symmetry plane.

**Not run**: the 2163 ignored tests, a full gate of f8402f6ce with the default unchanged, a Linux gate.

## Amendment 3 (2026-12-23, on batch 20, written before any code of its flip part and before any run of its checks)

### Restart files older than the entry

A file without the entry comes from a run with `averaged`, or from any run of an rcfd before this item, which may have used `corrected` and did not record it. **Nothing in the file tells the two apart**: a file of a run with `averaged` has the keys, sections and versions of one written before the entry, on purpose (amendment 2). A mark for new files would change exactly the bytes that F-1314 and F-1317 hold.

* The rule for reading stays: no entry counts as `averaged`.
* The report no longer states a value the file does not name: `{"file": null, "run": "corrected", "note": ...}`, and the note gives both possibilities. This replaces the sentence of amendment 2 that `file` is `averaged` for an older file. R1 checks it.
* What cannot be reported: a file of an older rcfd from a run with `corrected`, continued with `averaged`.

### The flip and the case keys of F-366 (in `flip.patch` only)

F-366 (ADR 1404) gave the table `[solver.consistent_correctors]` a key `component_diagonal`, default `false`, without which `corrected` is refused, and it refuses the pair on periodic patches and moving meshes also with the key. With `corrected` as the default every case with `enabled = true` alone would stop at this refusal.

**D7. The default of the key becomes `true`**, as `periodic` and `body_force` have it: `enabled` alone accepts what the case has. The key only accepts; it has no effect on the numbers and none beside `averaged`. So a key that is not written follows `solver.component_diagonal` without the settings tree, which stores every default as data, having to know what was written.

* An explicit `false` beside `corrected` stays the refusal of F-366 at `solver.consistent_correctors.component_diagonal`; its text names `solver.component_diagonal`.
* An explicit `true` stays accepted. It is now the default, so it leaves the hash and the written text.
* The case tree takes the library's two opt-ins for the pair, `consistent_periodic_extensions` (F-367, ADR 0360, tested there) and `consistent_moving_component_diagonal` (D3, C1), and drops these two refusals. The other periodic and moving refusals of ADR 0258 (non-orthogonal correctors, face jumps) stay: the case tree makes them itself.
* A case with `enabled` alone and `non_orthogonal_correctors > 0` is refused today at `non_orthogonal`, and stays so. The arm N below therefore writes `non_orthogonal = true`.

**Arms** (small cases, `[solver.consistent_correctors] enabled = true`, no word on the diagonal; linear solvers at 1e-12 or closer, `alpha_u` not used by `piso`). Each has a symmetry plane; the *plain* form replaces it by a condition that is the same for all components.

* **P** periodic and body force: half channel, `periodic_x`, `nu` 0.1, a source of 1 m/s2, 10 rows.
* **B** body force without periodic faces: channel of 20 x 6 cells, inlet 1 m/s, one wall, one symmetry plane, a source of 2 m/s2.
* **N** non-orthogonal: `wedge_2d`, 20 x 10 cells, ramp of 15 degrees, one non-orthogonal corrector.
* **M** moving mesh: a piston at constant speed 0.5 m/s in a flow of that speed between two symmetry planes, `[dynamic_mesh]`.
* **S** sliding mesh: ADR 0650's uniform flow through a turning rotor between symmetry planes, on a coarser pair, no non-orthogonal correctors.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| K1 the five arms build and run under the flip; before it, the same texts with `corrected` are refused | all; all | D7 | all | exact | code verification |
| K2 the plain form of each arm, flip against today (`averaged` written), after 20 steps | 0 values differ | D1: the split acts only where the diagonals differ | 0 | exact | unchanged default output |
| K3 P, B, N steady: the flip with the correctors against the flip without them, velocity over its largest value | `<= 1e-8` | ADR 1404 S2 | 1e-11 | 1e3 | code verification |
| K4 P, B, N steady, **distance from today**: largest change of the velocity by the flip with the correctors, minus the same without them | `<= 2e-8` | twice K3: a settled step does not know the correctors, so the flip moves such a case exactly as far as the same case without them | 1e-11 | 1e3 | code verification |
| K5 P against the exact half channel; M and S against the uniform flow, 20 steps | `<= 1e-8` | exact solutions (ADR 0074 A; ADR 0650) | 1e-11 | 1e3 | code verification |
| K5n the same with `averaged` | P `>= 0.05`, M and S `>= 1e-4` | negative control | 0.7; 1e-2 | 10 | code verification (negative control) |
| K6 explicit `false` beside `corrected`: refused at the key, naming both keys; beside `averaged`: builds; explicit `true`: builds, with the hash of the case without the key | as stated | D7 | as stated | exact | code verification |

So today's result moves by nothing where no condition is component-specific, and otherwise by what the flip moves without the correctors: the size of the false drag, which has no small bound (K5n).

**Mutations of the flip** (in its scratch tree, not committed on this branch): MF1 the moving opt-in is not handed over: K1, K5. MF2 the default stays `false`: K1. MF3 the case tree keeps the periodic refusal: K1.

**Expected edits of existing tests**, all outside the approval: `consistent_corrector_keys_f366.rs` M1 and H (the default of one key), R and R2 (three arms), B0's hash; possibly tests that read the table's defaults.

Then the patches are cut again on batch 20 and the full gate runs once with the flip, in four shards. Its failures are the list; nothing in it has a limit.

## Amendment 4 (2026-12-23, after the first run of K1 to K6 in the scratch tree of the flip, before the corrected run)

**Met**: K1; K2 (0 values in all five arms); K3 (2e-15, 9e-15, 2e-14); K6; K5 for P (7e-13) and S (4e-15). **Not met**: K4 for B and N, K5 for M.

* **K4 is missed**: the difference is 4.2e-4 (B) and 7.8e-4 (N) of the largest velocity, limit 2e-8. The reasoning was wrong for one side. With `corrected` the steady flow does not know the correctors (K3), but with `averaged` it does. ADR 1382 found the same for the number of correctors. So the flip also removes this dependence, and its distance from today is not the same with and without the correctors. The limit stays; K4 is an ignored record, and K3 prints the distances: today's steady flow moves by 0.70 (P), 0.47 (B) and 0.57 (N) of the largest velocity on these coarse channels, by the false wall on one side.
* **K5 for M: a defect of the set-up.** The flow was 0.12 off the uniform one beside the piston with either diagonal, with and without the correctors. The case gave the moving wall no `velocity_value`, so the momentum equation saw a wall at rest. *Corrected*: `velocity_value = [0.5, 0, 0]` at `xmin`. A probe has shown 0.5 to four digits for the flip, so the corrected check is not blind there; its control with `averaged` was not run. K1, K2, K5 and K6 run again for this arm, with their limits.

## Amendment 5 (2026-12-24, on batch 20, before any test run of the flip on this tree)

**The two answers.** The flip and the edits of 41 existing tests rest on the maintainer's answer of 2026-12-23, item 32. The edits of F-366's tests (`consistent_corrector_keys_f366.rs`, its `_paths` mutation patch, the unit test in `consistent_opts.rs`) and row R1 of `component_diagonal_f738.rs` rest on the maintainer's answer of 2026-12-24, item 40. Their texts are the ones that were shown.

**One value has moved since.** In `case_hashes_6867e40.txt` the row of `cases/axial_fan_cgrid/axial_fan_cgrid.toml` got new hashes on batch 20 by F-1267 (ADR 1367 addendum 3). The approved row holds the old mesh with the new default, so it is right on neither tree. The row stays as batch 20 has it, and its value with both changes needs an answer of its own.

**No dependence on the held stack.** The approved values were recorded on trees without `approved-stack-1223`, and the flip merges without it.

**In the code** the two opt-ins of D7 are set before `set_consistent` and not after it, so that the mutation patch of F-1380 applies unchanged. `set_consistent` assigns another field, so the order has no effect.

**Tests** run hosted from now on. A local run of the edited and the newer tests, started on 2026-12-24, ran no test: the list of targets had a wrong line ending. It is not repeated.

## Amendment 6 (2026-12-24, after the first hosted run of the flip on batch 20, before the second)

Hosted Windows run 51580814046, a selected run of 101 test binaries (the edited tests and those that batch 20 added or changed since b29d1dccf): 698 passed, 5 failed, 95 ignored. The five:

| Test | Cause | Answer |
| --- | --- | --- |
| `case_hashes_w48u` h1 | the row of `axial_fan_cgrid` (amendment 5) | open: the maintainer |
| `turbulence_runaway_stop_f1349` h | a hash of an older build, which had `averaged` as the default | the test writes `averaged`; the value stays |
| `pressure_mode_notice_f1346` t1 | iteration numbers recorded with `averaged` (the ramp of 58 degrees stops at 94 instead of 125 with the flip) | the test writes `averaged`; the values stay |
| `symmetry_sink_f1223` k4, k4b | **a defect of the flip**: SV305 (ADR 1385) kept a list of its own of what refuses `corrected`, and D7 and the flip shorten that list | code and test |

**SV305.** With the flip, `[mesh.adapt]`, periodic patches and moving meshes take `corrected`. The rule went on to say that it is refused there and gave no fix. Now only `solver.consistent_correctors.component_diagonal = false`, written out, counts as a refusal, and the warning names that setting. K4 checks this row, and `[mesh.adapt]` moves to the cases with a fix; K4b expects the fix between periodic patches too. No limit changes.

Mutations, hosted run 51580894605: 5 of 5 caught (both of F-366, the one of the flip, F-1380's and SV305's). The five tests they turn red pass without the mutation in the run above.

## Addendum 3 (2026-12-24): results of the flip on batch 20

The default is `corrected` on this branch. All runs below are hosted.

**Checks of amendment 3.** K1, K2, K3, K5 and K6 are met and run in the gate. **K4 is missed** (4.2e-4 and 7.8e-4 of the largest velocity, limit 2e-8; amendment 4 has the reason) and stays an ignored record, as does **O1** (3.0e-3 against 1e-10, addendum 1: the set-up of the overset plug is not exact with either value).

| Run | What | Result |
| --- | --- | --- |
| 51580814046, Windows, 192ea746b | 101 test binaries: the edited ones and those that batch 20 added or changed | 698 passed, 5 failed (amendment 6) |
| 51590882089, Windows, 1826a46b1 | the binaries of the five, SV305 on the command line, the unit tests of rcfd-api, `baseline_hashes` | 213 passed, 1 failed: the row of `axial_fan_cgrid` |
| 51590886078, Windows, 0ae6ec8e6 | the two tests that now write `averaged`, default unchanged | 11 passed |
| 51594970525, Windows, 5752c4acf | the row of `axial_fan_cgrid`, a test on a gate branch | exactly one setting differs, and with `solver.component_diagonal` set back the settings, toml, json and mesh hashes are batch 20's |
| 51594974554, Linux, 1826a46b1 | the edited tests | 437 passed, 8 failed |
| 51601828708, Linux, 0ae6ec8e6 | the binaries of the eight, default unchanged | seven of the eight fail there too |
| 51580894605, Windows | five mutation patches | 5 of 5 caught |

**The row** now holds settings 7a3485270da41451, toml 2a1df49e9cf85f25, json 523d1edc6a8a87cb and mesh 301c95cd01e05077. It and rows k4 and k4b of `symmetry_sink_f1223.rs` rest on the maintainer's answer of 2026-12-24, item 80. The approved text of items 32 and 40 is unchanged in every other test file.

**Linux.** Six of the seven are on the list of records that hold on Windows only (`docs/investigations/f1311-linux-gate/skip-list.tsv`). The seventh, b0 of `consistent_corrector_keys_f366.rs`, is not on it: the hash of its fields was recorded on Windows, and Linux gives another one, the same with and without the flip. The eighth was the row above; that test does not compare meshes on Linux.

**Not proven.** No full gate has run with the flip on batch 20. The last one with the flip was on the tree of batch 19 (51308874689). A test that is neither edited here nor changed in batch 20 since b29d1dccf, but that another merge has changed in its result, would not have shown. The ignored tests did not run.

## Amendment 7 (2026-12-24, after the first CI run of pull request 84, before the second): the Studio and `numeric_defaults`

The Windows run 51603647748 (6e3a00885) of the edited tests is green: 441 passed, 0 failed. `case_hashes_w48u` h1 is green on Linux as well (51603652571). The CI of the pull request (51603654691) found **a defect of the flip**: `provenance.spec.ts` of the Studio failed on both systems. With `NUMERIC_DEFAULTS` at 1 the runner writes `settings.numeric_defaults` into `run.json` (D4). The Studio takes every setting without an option of `rcfd-runner start` for a gap, so it told the user of every new run that the shown command would not give the same result.

The Studio now knows the key: no gap when the number is the engine's, one gap in words when it is another, for the reproduce and the rerun command. The number is held twice, in `records.rs` and in `provenance.ts`.

| Check | Limit | Kind |
| --- | --- | --- |
| N1 the Studio's number is that of `records.rs` | equal | code verification |
| N2 a run under the present defaults: gaps of both commands; the command names the number | 0; no | code verification |
| N3 a run under another number: gaps of both commands | exactly 1, with both numbers | code verification |
| `provenance.spec.ts`, unchanged | passes on both systems | existing test |

Mutation: every written number is a gap; N2 fails.

**Not covered.** A run made before the change has no number in its record. It gets no gap although its result may differ now, because existing Studio tests expect none for a record without the key. The restart report has a note for the same situation; here it stays open for the maintainer.

## Amendment 8 (2026-12-24): the flip together with batch 21 and `per_component` (F-1234)

F-1234, with its ADR 1506, adds a third value, `per_component`, to `solver.component_diagonal`. It stays an opt-in and the default is `corrected`. The two meet only in the entry of the schema and in `docs/case-schema.md`. `per_component` with the consistent correctors or `[mesh.adapt]` stays refused, unlike `corrected`. The advice for the order in time of `bdf2` in `docs/case-schema.md` still called `averaged` the default and is corrected.

Hosted Windows run 51644750199 (bf533f2af, the flip merged into batch 21 at 7ae05728c), a selected run of 70 test binaries, the edited ones and those that batch 21 added or changed in `rcfd-api`, `rcfd-mcp`, `rcfd-fv` and `rcfd-fem`: 428 passed, 0 failed, 96 ignored. No recorded value of batch 21 moves and no further test was edited.

**What the flip does to thin layers.** Between planes 0.1 apart F-1234 measured (S3 of its record) for `simplec` an error of 0.33 of the wall speed with `averaged` and 2.0e-3 with `corrected`, neither converged; at 0.01 both run away. With `simple` at 0.01 `averaged` stays finite with an error of 0.90 and `corrected` runs away. There a case without the key now stops where it gave a wrong result before; `per_component` is the remedy.

**Not proven.** No full gate and no mutation run on this merge. The ignored tests did not run; among them the flow runs of F-1344 and of ADR 1505 F1, which were recorded with the old default and may move.

**After the batch moved on.** Batch 21 then took in more items (61534dad7), among them F-1081, whose checks of the time step run cases between symmetry planes. Hosted Windows run 51648449500 (c72486f59), 10 test binaries: those that this added or changed in `rcfd-api` and `rcfd-mcp`, and five of the flip and of F-1234: 64 passed, 0 failed, 5 ignored.
