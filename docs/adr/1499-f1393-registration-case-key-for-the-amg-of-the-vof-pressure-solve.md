# ADR 1499: F-1393 registration: a case key for the AMG of the VOF pressure solve

Status: **REGISTERED 2026-12-24, written before any code of F-1393 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1393-vof-amg-key.md) (`docs/adr/briefs/f1393-vof-amg-key.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1393-vof-amg-key` at a9ab9a151 (lead-batch20-1223), called the base, scratch folder `E:/projects/cfd/w49i-work/f1393-scratch`.

Size (agent): done; 0; 0; 1; 77154

## What was read

[ADR 1482](1482-f1227-registration-cost-of-the-cavitation-re-linearisations.md): a cavitating step of the wedge venturi takes 81 to 147 s with the AMG and 0.8 to 1.2 s without. `VofState::new` sets `amg_pressure = n_cells > 2000`, and no key reaches it.

**The wedge venturi cannot be written as a case today.** Its side planes and axis strip are `symmetry` in the library, and `vof::check` refuses `symmetry` with `multiphase.enabled`. That refusal is not this item's to change. The case here uses ADR 1482's mesh (6900 cells, the same points) from a mesh file, with the side planes of the patch kind `empty` and the axis strip, whose radius is 1 % of the wall's, as a no-slip wall. **It is the same contour and mesh, not the same problem**: what it shows is the time of a cavitating case from a file, not ADR 1482's flow.

## Design

**D1, the key.** `multiphase.pressure_amg = "auto" | "on" | "off"`, default `"auto"`, which is today's rule. At the default it enters neither the case hash nor the written text (`hash_omit_default`, `write_omit_default`).

**D2, located errors** at the key when it is not `"auto"` and nothing would read it: `multiphase.enabled = false`; `linear_solver.device = "cuda"`, whose solve has its own preconditioner. With `device = "auto"` the CPU path is still possible and the key is allowed. An unknown value is refused by the schema.

**D3.** `Simulation::vof_solver` and `vof_solver_mut`, as they exist for the transient solver, so that a test can set the library's own setting.

**D4.** The page `docs/case-schema.md` gets the key and, in place of the sentence that a case file cannot follow the advice, how it can. One row in the Studio inventory.

## Checks

New test file `crates/rcfd-api/tests/vof_pressure_amg_f1393.rs`.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | absent = today | a VOF case of 200 and one of 2400 cells, 3 steps, with cavitation: without the key against `"auto"`; the setting that the solver holds | 0 differing bits in u, p, p_rgh, flux, alpha; `false` at 200, `true` at 2400 cells | tolerance table, bit-identity | 0 | exact | unchanged default output |
| K2 | base | digests of both cases without the key, base against tip, the same added file in both | equal | as K1 | equal | exact | unchanged default output |
| K3 | hash | the case hash and the written text without the key and with `"auto"`; base against tip | equal, the key not in the text; with `"off"` another hash, and the written text gives it back | acceptance | equal | exact | unchanged default output |
| K4 | the library setting | 2400 cells: `"off"` against a run without the key whose `amg_pressure` is set to `false` through D3; 200 cells: `"on"` against `true` | 0 differing bits; each differs from the default run | as K1 | 0 | exact | code verification |
| K5 | located errors | the two wrong uses of D2, an unknown value; `device = "auto"` with the key | an error at `multiphase.pressure_amg` for the three, none for the last | acceptance | | exact | code verification |
| T1 | time | the venturi case above with `"off"`, `sigma = 0.40`, 2 steps of 1e-5 s, 2 threads, on this machine at its present load; every value finite, and a cavity (a vapour fraction above the nuclei's) | `<= 10 s` for the 2 steps | tolerance table, a stated budget | 2 s | 5 | unchanged default output |
| R1 | unchanged | unedited: `baseline_hashes`; `--lib` of rcfd-api; `mixture_cavitation_tree`, `vof_tree`, `vof_wiring_tree`, `case_schema_page` | 0 failed; a failure is shown on the base too | rule 3 | 0 | exact | unchanged default output |
| Q | rules | rustfmt, clippy, `process_report.py --check`, `docs_site`, `studio_counts.py`, `git apply --check` of all mutation patches | clean, but for generated pages and the counts that a new key changes | rules 7, 9 | clean | exact | code verification |

**Recorded, not judged:** the same 2 steps with `"auto"`, so with the AMG, their time and the largest difference of p. This one is ignored as heavy.

### Mutations

MA `"off"` is read as `"auto"`: K4. MB the default of the key is `"off"`: K1. MC the check of D2 does nothing: K5. **MA is committed beside the test.**

## Decision rule

**done** when every row is met and MA to MC are caught. If the mesh of T1 cannot be taken as a case (the empty planes are oblique), T1 uses the plane venturi with the same contour and cell count, and the results say so. If T1 alone is missed, the key stays and the item is **partial**.

## Not covered

`symmetry` in VOF cases; the AMG itself (F-1386); a key for the two opt-ins of ADR 1493, whose defaults are decided with F-1392.

## Amendment 1 (2026-12-24): a cheaper large case in the committed test

Written after all rows of the new test file had run as registered and been met. K1 takes 97 s there, because the default run at 2400 cells builds the dense hierarchy of ADR 1482. The committed K1 and K4 use at 2400 cells the same box half full, with a tilted surface under gravity and without cavitation. Limits, sizes and steps stay. The results give both runs.

## Addendum 1 (2026-12-24): results

All runs on the local Windows machine, release, 2 threads.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| K1 | 0 differing bits; `false`, `true` | 0 in both cases; `false` at 200, `true` at 2400 cells, as registered (with cavitation, 97 s) and as committed (amendment 1) | yes |
| K2 | equal | base and tip equal with the registered cases: `387addeba8488502` (200 cells), `3c9f8f16282ccddc` (2400 cells) | yes |
| K3 | equal; round trip | equal; base and tip have the case hashes 4856876299472760304 and 429667090274101707; `"off"` has another hash and its text gives it back | yes |
| K4 | 0 differing bits; differs from the default | 0; both differ from the default run, as registered and as committed | yes |
| K5 | errors at the key | three errors, none with `device = "auto"` | yes |
| T1 | `<= 10 s` | **1.10 s, and 1.04 s in the second run**; all finite; largest vapour fraction 3.82e-3, nuclei 4.19e-4 | yes |
| R1 | 0 failed | rcfd-api `--lib` 180, `baseline_hashes` 3, the four named files 15 passed; 0 failed | yes |
| Q | clean | rustfmt, clippy with `-D warnings`, `docs_site` clean; all mutation patches apply; `studio_counts.py` corrected the counts of the new key (1085 case keys); `process_report.py --check` names only `docs/adr/index.md`, which the lead generates | yes |

**Recorded:** the same two steps with `"auto"`, so with the AMG, took 25.4 s, 25.2 s of them in step 2. Both runs take 40 and 77 re-linearisations. The largest difference of p is 9.6e-4 Pa, 6.5e-9 of the largest p. So the key saves a factor of 24 here; ADR 1482's 81 to 147 s belong to its own case and another load of the machine.

The mesh was accepted as a case with its `empty` side planes, although they are oblique (by 1 degree each); the plane venturi of the decision rule was not needed.

### Mutations

MA: K4 and T1. MB: K1, K3 and K4. MC: K5. All caught in their first run. MA is committed beside the test.

### Deviations and what was not run

Amendment 1. Not run: `device = "cuda"` or a machine with CUDA under `device = "auto"`, where the key has no effect on the device's solve; the Studio itself.

Size (agent), actual: done; 0; 0; 1; 77154

**Decision by the rule: done.** Every row is met and MA to MC are caught.

## Open questions for the maintainer

None that decides this item. One gap found on the way: a VOF case refuses `symmetry`, so the wedge venturi of ADR 1482 itself cannot be a case. The library solves it. It is proposed as a follow-up.

## For the lead: roadmap entries

Status proposed: done. The note and the follow-up are in `docs/roadmap/proposals/1499-F-1393.json`. F-1393 is not in the roadmap of this branch, so the check of the proposal ends with `unknown-item` here, and the lead sets `base`.

## Addendum 2 (2026-12-24): after the merge of the base

The branch was merged with lead-batch20-1223 at 9f405c31f. All results above were measured before that merge, at 7352a327d. On the merged tree clippy and rustfmt are clean, all mutation patches apply, and the counts (1086 case keys, with one key from the base) and the index are generated again. Tests of the merged tree run hosted; the pull request names the runs.
