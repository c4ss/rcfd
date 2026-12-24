# ADR 1509: F-1400 registration: a case key for the pressure hierarchy without dominant rows

Status: **REGISTERED 2026-12-24, written before any code of F-1400 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1400-vof-dominant-rows-key.md) (`docs/adr/briefs/f1400-vof-dominant-rows-key.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1400-vof-dominant-rows-key` at e9f27d451 (f1393-vof-amg-key), called the base. All runs are hosted.

Size (agent): done; 0; 0; 1; 45101

## What was read

[ADR 1492](1492-f1386-registration-the-hierarchy-leaves-out-dominant-rows.md): with `LinearOptions::amg_dominant_rows_out` step 2 of the wedge venturi takes about 1 s with AMG on hosted runners, where it took 88 to 116 s. No case can ask for it. [ADR 1499](1499-f1393-registration-case-key-for-the-amg-of-the-vof-pressure-solve.md): the key `multiphase.pressure_amg`, which switches that AMG off.

## Design

**D1, the key.** `multiphase.pressure_amg_dominant_rows_out`, a boolean, `false` by default. At the default it enters neither the case hash nor the written text. It sets `linear.amg_dominant_rows_out` of the VOF solver and of no other solver: only there was the option run (ADR 1492).

**D2, located errors** at the key when it is `true` and nothing would read it: `multiphase.enabled = false`; `multiphase.pressure_amg = "off"`; `linear_solver.device = "cuda"`. With `pressure_amg = "auto"` and at most 2000 cells the AMG is off and the key has no effect; the check does not know the cell count, so the page says it.

**D3.** The page `docs/case-schema.md` names both ways for a cavitating venturi, and one row enters the Studio inventory. The comment at the library option no longer says that no key exists.

## Checks

New test file `crates/rcfd-api/tests/vof_dominant_rows_key_f1400.rs`, with the cases of ADR 1499: the low-pressure box with cavitation and the wedge venturi of 6900 cells from a mesh file, `sigma = 0.40`.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | absent = today | the box of 200 cells, 3 steps: without the key against `false`; the option that the solver holds | 0 differing bits in u, p, p_rgh, flux, alpha; `false` | tolerance table, bit-identity | 0 | exact | unchanged default output |
| K2 | base | digests and case hashes of the boxes of 200 and 2400 cells without the key, base against tip in one hosted job, the same added file in both | equal | as K1 | equal | exact | unchanged default output |
| K3 | hash | the case hash and the written text without the key and with `false` | equal, the key not in the text; `true` has another hash, and its text gives it back | acceptance | equal | exact | unchanged default output |
| K4 | the library option | the venturi, 2 steps: the key against a run whose `linear.amg_dominant_rows_out` is set in the library | 0 differing bits; the solver's AMG is on | as K1 | 0 | exact | code verification |
| K5 | located errors | the three wrong uses of D2; the key with `pressure_amg = "on"` | an error at the key for the three, none for the last | acceptance | | exact | code verification |
| K6 | same pressure | the venturi after 2 steps: the key against `pressure_amg = "off"`, largest difference of p over the largest p | `<= 1e-7` | ADR 1499 found 6.5e-9 between AMG and no AMG on this case | 7e-9 | 15 | code verification |
| T1 | time | the venturi with the key, 2 steps, 2 threads, hosted Windows | `<= 10 s` | tolerance table, a stated budget; ADR 1492 | 1.5 s | 6 | code verification |
| R1 | unchanged | unedited: `baseline_hashes`, `vof_pressure_amg_f1393`, `vof_tree`, `vof_wiring_tree`, `mixture_cavitation_tree`, `case_schema_page`, `docs_site` | 0 failed | rule 3 | 0 | exact | unchanged default output |
| Q | rules | rustfmt, clippy, `process_report.py --check`, `studio_counts.py`, `git apply --check` of all mutation patches | clean | rules 7, 9 | clean | exact | code verification |

### Mutations

MA the key is not passed on: K4 and T1. MB its default is `true`: K1 and K3. MC the check of D2 does nothing: K5. **MA is committed beside the test.**

## Decision rule

**done** when every row is met and MA to MC are caught. If T1 alone is missed, the item is **partial** and the key stays.

## Not covered

The option as a default; other solvers than VOF; device solvers; longer runs.
