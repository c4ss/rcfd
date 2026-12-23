# ADR 1390: F-1320 registration: `rcfd run --check-only` shows the rule diagnostics in plain output

Status: **REGISTERED 2026-12-23, written before any code of F-1320 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief [f1320-check-only-warnings](briefs/f1320-check-only-warnings.md) (`docs/adr/briefs/f1320-check-only-warnings.md`) and under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1320-check-only-warnings` from bcf8ca219, the tip of F-1223 (the base). Scratch folder `E:/projects/cfd/w49i-work/f1320-check-only-warnings-scratch`.

Size (agent): done; 0; 0; 0; 60000

## Acceptance (the lead's, in the brief)

- **a1** The plain output of `rcfd run --check-only` lists the same codes as `--json` and as `rcfd check` on the same case, in one form, on the stream `rcfd check` uses.
- **a2** Exit codes, the bytes of `--json`, `--quiet` and every run without `--check-only` are unchanged.
- **a3** Compared over all shipped cases and at least one case per code family.
- **a4** A table shows which other command drops warnings in plain output, each repaired or named with the reason.

## What was read

`main.rs` (`cmd_run`), `cmd_w19c.rs` (`cmd_check`, `rules_gate`, the chain), `cmd_study.rs`, `cmd_map.rs`, `study.rs`, `design/case_eval.rs`, `solid_run.rs`, `runctl::check_only`; the diffs of the held branches against the base. Nothing was run.

Both commands take the diagnostics from one place, `runctl::check_only`. `rcfd check` prints each rule as `<case>: <id> [<severity>/<category>] <path>: <message>` on standard output, before the verdict line. `rcfd run --check-only` prints only the verdict line, of the same form.

**Existing tests:** those that call `--check-only` read the exit code, standard error, or JSON (`run_control`, `journal_files_adr0735`, `particle_run`, `solid_cli_f405`, `w19c_run_control`, `symmetry_sink_cli_f1223`, `runner_w47b`, `solid_run_f990`; the Studio's `case-editor.spec.ts` reads the exit code with `--quiet`). None pins the plain standard output. The documents quote `rcfd check` only.

## Design

- **D1** The printing of `rcfd check` becomes the function `cmd_w19c::print_rule_lines`, and `rcfd run --check-only` calls it before its verdict line. So there is one form.
- **D2** Not with `--json` or `--status-json`, whose standard output is for a program and holds the rules already; not with `--quiet`.
- **D3** `rcfd restart <case> --from <file> --check-only` is `rcfd run`, so it is repaired with it.
- **D4** The other commands are not changed here; the table names them.
- **D5** Two short insertions, in places no held branch touches.

## Checks

P is `crates/rcfd-cli/tests/check_only_rules_f1320.rs`. U is a script with the binaries of the base and of the branch, each from its own tree and target folder.
The cases are all case files under `cases/` and `example-projects/*/cases/` (24) and one per family: an error of the case rules (SV005), a warning (SV105), an information (SV203), the computed ones (SV301, SV305), the rotated mesh (MT101), and a case refused before the rules.

| Row | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1 | a1, a3 | every case: the standard output of plain `rcfd run --check-only` against that of `rcfd check`, and the ids in it against those of `--json`, in order; the exit codes of the three | equal | the acceptance (a1) | equal | exact | code verification |
| P2 | a3 | each family case shows its code | 6 of 6 | the acceptance (a3) | 6 | exact | code verification |
| P3 | a2 | on the SV305 case: `--quiet` prints the verdict line only; `--json` one JSON line and the verdict line; `--status-json` one JSON line on standard output | as stated | the acceptance (a2) | as stated | exact | unchanged default output |
| P4 | a1 | `rcfd restart --from <file> --check-only` on the SV305 case shows the lines of `rcfd check` | equal | the acceptance (a4), D3 | equal | exact | code verification |
| U1 | a2 | base against branch, every case, with `--json`, `--status-json`, `--quiet`, `--json --quiet`: exit code, standard output and standard error | equal bytes | the acceptance (a2) | equal | exact | unchanged default output |
| U2 | a2 | base against branch, plain: exit code and standard error; standard output without its rule lines | equal bytes | the acceptance (a2) | equal | exact | unchanged default output |
| U3 | a2 | base against branch: `rcfd check` plain and `--json` on every case; `rcfd run --max-steps 2` plain on a cavity and on the SV305 case | equal bytes | the acceptance (a2) | equal | exact | unchanged default output |
| N1 | a1 | negative control: the base's plain output on the SV305 case lacks the code | lacks it | the item | lacks it | exact | code verification (negative control) |
| B1 | a2 | the eight test files named above and `w49j_warnings`, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |
| H1 | a1 | merge with `held-stack-1223` (e0f55d1ed) in a throwaway worktree: conflicts in the code; P there | none; 0 failed | the brief | none | exact | code verification |

**The table (a4)** is measured: `check`, `run`, `restart --check-only`, `validate`, `study`, `map`, `workflow run`, a chain, `check-mesh` and `solid` on a case with warnings (for `solid`, a solid case), with what each prints in plain output.

Mutations: MU1 (committed) `run --check-only` does not call the printing (P1); MU2 the lines are printed with `--quiet` too (P3).

## Decision rule

**Done** if every row is met in its one run and both mutations are caught; **partial** if U or H1 fails for a named reason; **todo** otherwise.

## What is not covered

`--check-only` of a chain checks the base case, not its stages, as before. It checks the case from its initial state, not from a restart file. The messages themselves.

## Amendment 1, 2026-12-23, written after the first run at acbd655df and before the corrected one

One set-up was wrong; no limit and no product code changes. **P2**, the error rule: the SV005 case (a step longer than the run) is refused when the case is read, so no rule is evaluated and both commands show the same located message. The same holds for SV001, SV004, SV006, SV008, SV009, SV012
and SV013, tried by hand. The family is now shown by **SV011** (non-orthogonality above 85 degrees), which needs the mesh: a uniform channel of 16 x 20 cells sheared by 86 degrees, written as a polyMesh. The script U gets the same case. MU1 and MU2 were caught by P1 and P3 as registered, but P2 also failed there for this reason; it is judged by the corrected run.
