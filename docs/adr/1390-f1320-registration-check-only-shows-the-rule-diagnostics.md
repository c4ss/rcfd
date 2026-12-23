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

## Addendum 1: results (2026-12-23)

Final run at the commit before this one. B1 is from acbd655df, whose product code is the same.

| Row | Result | Verdict |
|---|---|---|
| P1 | 24 shipped cases and the family cases: the plain text equals that of `rcfd check`, the ids those of `--json`, the exit codes agree; 6 shipped cases show SV101 | met |
| P2 | first run: SV005 did not reach the rules (amendment 1); corrected run 6 of 6 (SV011 with exit 4, SV105, SV203, SV301, SV305, MT101), and the refused case shows none | met |
| P3, P4 | as registered | met |
| U1, U2, U3 | 32 cases, 226 comparisons, 0 differences; 12 cases gained rule lines | met |
| N1 | the base does not show SV305, the branch does | met |
| B1 | 0 failed, no existing test edited | met |
| H1 | **one code conflict**, `validate_case.rs`; P in the merged tree 0 failed | **missed**, see below |
| MU1, MU2 | caught by P1, P2, P3/P4; by P3 | 2 of 2 |

**H1.** The conflict is between the commits of F-1223 (SV305 in `validate_case`) and those of F-1281 (`cancel::point()`) in the held stack; merging the base of this branch alone gives the same one. The commits of F-1320 add none. It is resolved by keeping both: `cancel::point();` and then the loop over `rules::check_case(..).into_iter().chain(slowed)`. The first merge also had a conflict in `docs/run-control.md` beside the held `--setup` row; the new sentence was moved below the table and that conflict is gone. Besides P, `w19c_run_control`, `run_control` and `symmetry_sink_cli_f1223` pass in the merged tree.

**The table (a4)**, plain output on one case with a static warning (SV105) and a computed one (SV305):

| Command | Shows | State |
|---|---|---|
| `rcfd check` | both, standard output | as before |
| `rcfd run --check-only` | both, standard output | **repaired** |
| `rcfd restart --check-only` | both, standard output | **repaired** (the same code) |
| `rcfd run`, `rcfd restart`, also with `--quiet` | both, standard error | as before |
| `rcfd run` of a chain | both, standard error; `--check-only` checks the base case | as before |
| `rcfd validate` | SV105 only, standard error | the computed rules need the built simulation, which it does not report on |
| `rcfd study` | **none**, nor in its tables | drops them: only rule errors are kept, and the points' warning events go nowhere |
| `rcfd map` | **none**, nor in its tables | drops them, for the same reason |
| `rcfd workflow run` | **none**, nor with `--json` | drops them: the task results carry no rule list |
| `rcfd check-mesh` | mesh-quality warnings; no case rule | not its task |
| `rcfd solid` (the column of ADR 1270) | its three warnings, standard error, the same as `--json` | as before; the set-up rules are for flow cases |

`study`, `map` and `workflow run` are not repaired here: their points run in parallel or through the service, and showing a warning needs a place in the result tables or in the task results, a change of output format that needs its own registration.

**Verdict: partial**, by the decision rule, for H1 alone. Every clause of the acceptance about this item's own output is met.

Size (actual): partial; 0; 2; 0; 120000

### For the lead: roadmap entries

> F-1320: partial. ADR 1390, 2026-12-23: the plain output of rcfd run --check-only and rcfd restart --check-only lists the rule diagnostics (SV and MT codes) in the form of rcfd check; --json, --status-json, --quiet, exit codes and runs without --check-only keep their bytes (32 cases, 226 comparisons). The registered merge check found one code conflict with the held stack, from F-1223, resolved by keeping both sides. rcfd study, rcfd map and rcfd workflow run still drop rule warnings.

After the final run one needless borrow in the test was removed for clippy; P passes again (3 of 3).

## Addendum 2: landing without F-1223 (2026-12-23), written before its run

The lead lands this item before F-1223, which waits for the maintainer. Branch `f1320-landing` holds the commits of F-1320 alone on `lead-batch19-1223` (8d8971643). SV305 does not exist there, so:

- the SV305 row of P2 is taken out of the test; the lead's agent keeps it as a patch, to be put back when F-1223 lands. SV301 stays as the computed rule, so P2 asks for 5 of 5;
- P3, P4, N1 and the short run of U3 use the SV105 case instead of the SV305 case;
- U compares 8d8971643 with this branch; MU1 and MU2 are run again. H1 is not repeated: its result and the verdict stand.

No limit changes otherwise.

### Results of addendum 2 (2026-12-23)

Run at a commit with the same code and tests, base 8d8971643. P 3 of 3 (P1 on all shipped cases, P2 5 of 5, P3, P4); U 32 cases, 226 comparisons, 0 differences, 11 cases with rule lines; N1: the base does not show SV105, the branch does; B1 0 failed; MU1 caught by P1, P2, P3/P4 and MU2 by P3. Clippy is clean.
