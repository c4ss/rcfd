# ADR 1016: F-1144 registration: the report of the nonlinear transient study in rcfd solid and solid_run

Status: **REGISTERED 2026-12-05, written before any code of F-1144 and before any run of its checks.** Before this text
nothing of F-1144 was written, compiled or run; the only build made was of the base, unchanged. Results go in the addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1144-nl-transient-report.md` ([the brief](briefs/f1144-nl-transient-report.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1144-nl-transient-report`, at
the brief's commit 935e3fe3 (`935e3fe3571510118aecf114b04691ddc026c95c`), the base of every comparison below. Scratch
folder `E:/projects/cfd/w49i-work/f1144-nl-transient-report-scratch`.

## The item

The acceptance of F-1144 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. rcfd solid --json and solid_run on the spinning bar case of ADR 1002 return its report and the files written, with analysis nonlinear_transient; every other solid case keeps its CLI and tool output bytes.

Its clauses: **a1** `rcfd solid --json` on the spinning bar case of
[ADR 1002](1002-f1142-registration-solid-case-nonlinear-transient-study-and-energy-momentum-step.md) returns its report
and the files written, with `analysis` = `nonlinear_transient`; **a2** the MCP tool `solid_run` on the same case does the
same; **a3** every other solid case keeps its CLI and tool output bytes.

The lead's decision of 2026-12-04 (in the brief): F-1144 is todo, from ADR 1002's open question 1, answered on the
maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

## What was read

AGENTS.md, the rules (version 6) and the brief, each in full, before any other work. ADR 1002 in full. The F-1144 and
F-1142 entries of `docs/roadmap.json` (by a script).

Code, on 935e3fe3: `crates/rcfd-cli/src/cmd_solid.rs` in full (`analysis_name`, `report_of`, `increments_of`,
`cmd_solid`); `crates/rcfd-mcp/src/solid.rs` lines 1 to 260 (the two tools, `analysis_name`, `load`, `check`,
`report_of`, `run`); `crates/rcfd-api/src/solid_case/nl_transient.rs` in full (`NlTransientRun`, `run_nl_transient`, its
report, `write_nl_transient`); `crates/rcfd-api/src/solid_case.rs` at `CaseRun` (lines 666 to 688), `build` (1650 to
1673) and `run_solid_case_any` (2287 to 2350); `crates/rcfd-api/src/service.rs` at `sandbox_path` (428 to 453);
`crates/rcfd-mcp/src/lib.rs` at `ok_result` (678 to 680); `crates/rcfd-mcp/tests/common/mod.rs` at `server`, `rpc_call`,
`ok`, `err_code` and `binaries`; `crates/rcfd-cli/src/main.rs` at the help lines of `solid` (177 to 179).

The existing tests that pin the output of `rcfd solid` or of the two tools (rule 2), read in full:
`crates/rcfd-cli/tests/solid_cli_f405.rs` (B1, B3, C1 over the 17 cases of ADR 0873, B2, E1 to E3, J1, X1) and its
`.mutation.patch`; `crates/rcfd-mcp/tests/solid_tools_f405.rs` (T1, T2, J1 over the same 17 cases, T3, T4, T5, the G2
tool-list record and its amendment 2). The goldens: the CLI help of `solid` is in `main.rs` and pinned by no golden file
this work could touch; `crates/rcfd-mcp/tests/golden/tools_list_default.json` and `tools_list_project_f270.json` hold the
descriptors of `solid_check` and `solid_run`, which this work does not change. `crates/rcfd-api/tests/solid_case_nl_transient_f1142.rs`
at `bar_text`, `file_run`, K1, K5 and B1 (the spinning bar case and the 34 case files of ADR 1002 B1);
`solid_case_advanced_default_bits_f435.rs` at its `report_and_written` (it runs the library, not the CLI). None of the
17 cases of F-405 is a nonlinear transient case, and none of the tests above reads `analysis_name` or `report_of` for one,
so **no existing test or golden is expected to change** (checked by E1 below). The lint of `scripts/process_report.py`
(`sec_c`, `sec_r`, `sec_s`, `checks_table`).

No published source is used: the work routes an existing report to two outputs and adds no algorithm.

## Design

Exactly four code edits, in two files, and one sentence of the page:

1. `crates/rcfd-cli/src/cmd_solid.rs`, `analysis_name`: one arm `if setup.nl_transient.is_some() { return
   "nonlinear_transient"; }` placed right before `if setup.nonlinear.is_some()`, the order in which `run_solid_case_any`
   takes the branches (ADR 1002 D3: the transient study before the static branch of `[nonlinear]`).
2. `crates/rcfd-cli/src/cmd_solid.rs`, `report_of`: one arm `CaseRun::NlTransient(r) => (&r.report, &r.written)`.
3. and 4. The same two edits in `crates/rcfd-mcp/src/solid.rs` (its own `analysis_name` and `report_of`).
5. `docs/solid-case-file.md`: the sentence "The `rcfd solid` command and the MCP tool `solid_run` run such a case and
   write its files, but do not show its report yet." of the section on the nonlinear transient study is replaced by what
   they now show. The page gains no fenced TOML block.

What follows for a nonlinear transient case (and only for one, since only such a case has `nl_transient` set, ADR 1002
D3): `rcfd solid --json` prints its report and the paths written, `analysis` `nonlinear_transient`, `warnings` `[]`
(`increments_of` stays `None` for it); the text form prints `<case>: nonlinear_transient (<n> nodes, <m> elements)` and one
`wrote <path>` per file, with no increment lines (the increment lines of ADR 0873 D2 are those of the static driver);
`--check`, `--check --json` and `solid_check` say `nonlinear_transient` (the analysis name is one function for the check
and the run, ADR 0873 D3); `solid_run` returns the report and the paths. Every other case reaches the arms it reached
before, so its bytes do not change. No schema, tool list, tool description, help text or library file changes.

## Checks

The new test file is `crates/rcfd-mcp/tests/solid_nl_transient_f1144.rs` (ADR 1016, F-1144), one file for both clauses:
the CLI is run as the `rcfd` binary next to `rcfd-mcp`, as `solid_tools_f405.rs` J1 runs it; the tool through an
in-process `McpServer` with a sandbox root, as `solid_tools_f405.rs` builds it. The case is the spinning bar case of ADR
1002, the text of `bar_text("energy_momentum", 50)` of `solid_case_nl_transient_f1142.rs` with `[output]` `vtu =
"bar.vtu"`, `report = "bar.json"` (its `file_run`), copied into the new file. The library run that C1 and C2 compare
with is `run_solid_case_any(case, Some(out))` into the same folder string, renamed after, as F-405's `library` does.

**Record R0 (not a check), before any code edit:** the new test file is written with only the API of 935e3fe3 and with
its table `R0` empty; it is copied into a `git archive` copy of 935e3fe3 in the scratch folder, `rcfd-cli` is built there
in release and `d1_other_cases_keep_their_output_bytes` is run once there (target `target-r0` of the scratch folder); the
digests it prints are written into the table `R0` of the new file before any of the four code edits.

D1 and N1 run each case in a folder `R` that mirrors `crates/` (the case under `rcfd-api/tests/<folder>/`, the two mesh
files under `rcfd-io/tests/data/`), with relative paths: the CLI with `R` as its working folder, the case path and `--out
out` relative; the tool with `R` as the sandbox root and relative `path` and `out_dir`, every string of the tool's result
with `R` (raw and JSON-escaped) replaced by `<root>`. Per case: the CLI digest is FNV-1a 64 of, for `--check`, `--check
--json`, `--out out` and `--json --out out` in that order, the exit code, stdout and stderr, each followed by a zero
byte (the folder `out` removed after each run); the tool digest is FNV-1a 64 of the compact JSON of the `result` of
`solid_check` and of `solid_run` (`out_dir` `out`), each followed by a zero byte. The cases: the 34 case files of ADR 1002
B1 (every `.toml` of `crates/rcfd-api/tests/solid_cases/` and `solid_cases_si/` but `nonlinear_block16.toml`, the heavy
block of ADR 0867 H1).

The registered run is made once, in the worktree, `CARGO_TARGET_DIR` the scratch folder's `target`, `CARGO_BUILD_JOBS=8`,
after the commits of the code, the test, the page and the mutation patch:

1. `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` (the binaries the tests run; not a check)
2. `cargo test -p rcfd-mcp --release --test solid_nl_transient_f1144 -- --test-threads=1 --nocapture`
3. `cargo test -p rcfd-cli --release --test solid_cli_f405` and `cargo test -p rcfd-mcp --release --test solid_tools_f405`
4. `cargo test -p rcfd-mcp --release --lib` and `cargo test -p rcfd-cli --release --bin rcfd` (`rcfd-cli` has no
   library target; its unit tests are in the binary)
5. `cargo test -p rcfd-api --release --test baseline_hashes`
6. `git apply --check` of every `*.mutation.patch` of `crates/rcfd-cli/tests` and `crates/rcfd-mcp/tests` at the head;
   `git diff --stat 935e3fe3 <head>`

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1 | `rcfd solid <bar> --json --out <out>` (`c1_cli_json_returns_the_report`): exit 0; `ok` true, `exit_code` 0, `analysis` `nonlinear_transient`; `report` not null, equal to the library run's report and with `analysis` `nonlinear_transient`; `written` (sorted) equal to the two paths of the library run; the files byte-identical to the library run's; `warnings` empty | all hold, exact | the acceptance of F-1144 (clause a1) | all hold | 1 | code verification |
| C2 | a2 | `solid_run {path, out_dir}` on the same case (`c2_solid_run_returns_the_report`): `ok` true, `analysis` `nonlinear_transient`; `report` equal to the library run's and not null; `written` (sorted) equal to the library run's two paths; the files byte-identical | all hold, exact | the acceptance of F-1144 (clause a2) | all hold | 1 | code verification |
| C3 | a1, a2 | the other forms of the same case (`c3_text_and_check_forms`): the text run prints `<case>: nonlinear_transient (<nodes> nodes, <elements> elements)` (the counts of the report's `mesh`), then exactly one `wrote <path>` line per file (2) and nothing else, no `warning:` on stderr; `--check` prints `<case>: ok (nonlinear_transient, ...)`; `--check --json` equals the value of `solid_check`, whose `analysis` is `nonlinear_transient` | all hold | the acceptance of F-1144 (analysis nonlinear_transient); ADR 0873 D1 to D3 (the forms of the output) | all hold | 1 | code verification |
| D1 | a3 | the 34 case files, each through the CLI and the tool as above (`d1_other_cases_keep_their_output_bytes`): the CLI and tool digests equal R0 | 68 of 68 equal | the acceptance of F-1144 (every other case keeps its CLI and tool output bytes); rule 3 | 68 of 68 | 1 | unchanged default output |
| N1 | a1, a2 (control) | in the same test, the spinning bar case digested the same way: both digests differ from R0's for it (on the base its report is null and its analysis `nonlinear`) | 2 of 2 differ | the acceptance of F-1144 (the case's output must change) | 2 of 2 | 1 | code verification |
| E1 | a3 | `solid_cli_f405` and `solid_tools_f405`, unedited (command 3): 0 failed, the ignored records not run | 0 failed | rule 2; rule 3 (goldens and existing tests unchanged) | 0 failed | 1 | unchanged default output |
| L1 | a3 | `rcfd-mcp --lib` and `rcfd-cli --bin rcfd`, unedited (command 4): 0 failed | 0 failed | rule 7 | 0 failed | 1 | unchanged default output |
| B2 | a3 | `cargo test -p rcfd-api --release --test baseline_hashes` (command 5) | pass | rule 3; the brief's goal line | pass | 1 | unchanged default output |
| P1 | a3 | every committed `*.mutation.patch` of `crates/rcfd-cli/tests` and `crates/rcfd-mcp/tests` applies to the head (`git apply --check`) | all apply | rule 16 | all apply | 1 | code verification |
| S3 | a3 | `git diff --stat 935e3fe3 <head>` lists only the files of "Files" below | as stated | the brief (files owned) | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7, before the registered run: `cargo fmt -p rcfd-cli -p rcfd-mcp --check` and `cargo clippy -p
rcfd-cli -p rcfd-mcp --release --all-targets -- -D warnings`. After the addendum: `cargo test -p rcfd-cli --release
--test docs_site`, `python scripts/roadmap_proposals.py check --start 1145 docs/roadmap/proposals/1016-F-1144.json` and
`python scripts/process_report.py --check`. Each is made once on a given tree; an output already shown is not made again.

Files: `crates/rcfd-cli/src/cmd_solid.rs` and `crates/rcfd-mcp/src/solid.rs` (the four edits), the new test
`crates/rcfd-mcp/tests/solid_nl_transient_f1144.rs` and its `.mutation.patch`, `docs/solid-case-file.md` (one sentence),
this ADR, `docs/roadmap/proposals/1016-F-1144.json`.

## Negative controls and planned mutations

Controls: N1 (the bar's outputs change from the base's, so C1 to C3 do not hold by a test that cannot see the change) and
the library's run itself (C1 and C2 compare with the run of `run_solid_case_any`, not with a value written in the test).

Mutations, each applied alone to one `git archive` copy of the branch head (after the patch commit) in the scratch folder,
made a git repository so that `git diff --stat` is shown before each mutant run and after each restore; in the copy,
`cargo build --release --target-dir target/mutation -p rcfd-cli -p rcfd-mcp`, then `cargo test -p rcfd-mcp --release
--target-dir target/mutation --test solid_nl_transient_f1144 --no-fail-fast -- --test-threads=1 --nocapture` once. A
mutant that does not compile is not a run and is reported as such. "Caught" means a test named fails.

| Id | Mutation | Reach | Must be caught by |
|---|---|---|---|
| MU1 (committed) | `crates/rcfd-mcp/src/solid.rs`: the `NlTransient` arm of `report_of` removed (the run falls to `NO_REPORT`, the base's behaviour) | `solid_run` on a nonlinear transient case only | C2 |
| MU2 | `crates/rcfd-cli/src/cmd_solid.rs`: the `NlTransient` arm of `report_of` removed | `rcfd solid` runs of a nonlinear transient case only | C1, C3 |
| MU3 | `cmd_solid.rs`: the `nl_transient` arm of `analysis_name` removed (the name falls to `nonlinear`) | the CLI's check and run of a nonlinear transient case | C1, C3 |
| MU4 | `solid.rs`: the `nl_transient` arm of `analysis_name` removed | `solid_check` and `solid_run` of a nonlinear transient case | C2, C3 |
| MU5 | `solid.rs`: the arm returns the report with no file (`(&r.report, &[])`) | `solid_run` on a nonlinear transient case | C2 |
| MU6 | `cmd_solid.rs`: the arm of `analysis_name` tests `setup.nonlinear.is_some()` in place of `setup.nl_transient.is_some()` (every `[nonlinear]` case is named `nonlinear_transient`) | the CLI digests of the cases with `[nonlinear]`: of the 34, `nonlinear_block8` and `nonlinear_tolerances` (the two that open it) | D1 |

MU1 is committed as `crates/rcfd-mcp/tests/solid_nl_transient_f1144.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release --target-dir target/mutation -p rcfd-mcp --test solid_nl_transient_f1144
c2_solid_run_returns_the_report`. That test exists, is not ignored, and needs no other binary (the tool is called in the
test's process). Before the mutation runs the patch is checked to apply to the head and the mutant to compile.

## Size

Size (agent): done; 0; 0; 2; 180000

(Expected done: the report exists in the run, ADR 1002 D3; only its routing is new. No further registration; no heavy
run, the 34 small cases run three times each in D1. Two questions expected, below in "What is not covered". Bytes read:
the brief's 49187 plus the two source files, the two F-405 tests, parts of `solid_case.rs`, of the F-1142 test and of
`process_report.py`, about 180000.)

## Decision rule

- **done** for F-1144: every row C1, C2, C3, D1, N1, E1, L1, B2, P1 and S3 holds in the one registered run, with no
  amendment of this registration; the defaults are bit-identical (D1, E1, L1, B2, S3); and each of MU1 to MU6 is caught
  by a test it must be caught by.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause; held by rule 2 as a `*_known_miss`
  record with its limit, which needs an amendment), a row met only after an amendment, a row not run, or a mutation not
  caught by a test named for it.
- **todo**: the code could not be built or run, or a default byte changed (D1, E1).

## What is not covered

- The text form of `rcfd solid` for a nonlinear transient case prints no per-step lines; the steps are in the report's
  `increments`. A question of scope (open question 1 at the results).
- `solid_check` and `rcfd solid --check` also name such a case `nonlinear_transient`, because the analysis name is one
  function for the check and the run; the acceptance names only the run. A question of scope (open question 2).
- The help text of `rcfd solid` and the descriptions of the tools are unchanged; they do not list the analyses.
- No validation: the report is the library's, checked by ADR 1002.

## For the lead: roadmap entries

Written in the addendum after the run.

## Addendum 1: results (2026-12-05)

Commits: the registration 6005ed9f (alone); the four code edits, the test with R0 and the page 16e4ee69; the committed
mutation MU1 a66d5d38 (the patch file only); this addendum with the proposal file. Nothing was amended.

Record R0 (before any code edit): the new test on a `git archive` copy of 935e3fe3 in the scratch folder, `rcfd-cli`
built there in release, `d1_other_cases_keep_their_output_bytes` run once (`r0.log`): 35 digest pairs printed (the 34
cases and the bar), written into the table `R0` of the test before the code edits; that record run failed its rows, as a
record with an empty table must.

Before the run: `cargo fmt -p rcfd-cli -p rcfd-mcp --check` first showed layout differences in the new test only (the
pasted R0 rows); `cargo fmt -p rcfd-mcp` was applied before the commit and the check then gave exit 0. `cargo clippy -p
rcfd-cli -p rcfd-mcp --release --all-targets -- -D warnings` exit 0.

The registered run, made once, at a66d5d38 (logs `run1_build.log`, `run2.log`, `run3_cli.log`, `run3_mcp.log`,
`run4_mcplib.log`, `run4_clibin.log`, `run5_bh.log`): command 1 exit 0; command 2, 4 passed; command 3, `solid_cli_f405`
5 passed, `solid_tools_f405` 5 passed, 2 ignored (records not run); command 4, `rcfd-mcp --lib` 18 passed, 1 ignored,
`rcfd-cli --bin rcfd` 1 passed; command 5, `baseline_hashes` 3 passed, 1 ignored; command 6 below.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| C1 | all hold, exact | exit 0; ok true, exit_code 0; analysis nonlinear_transient; report not null and equal to the library run's (its analysis nonlinear_transient); written the library's 2 paths; 2 files byte-identical; warnings empty | yes |
| C2 | all hold, exact | no error; ok true; analysis nonlinear_transient; report equal to the library run's; written the 2 paths; 2 files byte-identical | yes |
| C3 | all hold | text run: the head line with 99 nodes and 40 elements, then 2 wrote lines, empty stderr; --check line with nonlinear_transient; --check --json equal to solid_check, analysis nonlinear_transient | yes |
| D1 | 68 of 68 equal | 68 of 68 digests equal R0 | yes |
| N1 | 2 of 2 differ | 2 of 2 differ (bar R0 0x4b86a7893c651af1 and 0xe03d0ba96ca4c68b, head 0x9a6f1ae0568e454e and 0x8c1ce11b1097fa89) | yes |
| E1 | 0 failed | solid_cli_f405 5 passed; solid_tools_f405 5 passed, 2 ignored records not run | yes |
| L1 | 0 failed | rcfd-mcp lib 18 passed; rcfd-cli bin 1 passed | yes |
| B2 | pass | 3 passed, 1 ignored | yes |
| P1 | all apply | 31 of 31 patches of crates/rcfd-cli/tests and crates/rcfd-mcp/tests apply to a66d5d38 | yes |
| S3 | as stated | the five files of "Files" at a66d5d38 (the proposal is added with this addendum) | yes |

**Mutations** (one `git archive` copy of a66d5d38 made a git repository, the committed patch checked to apply there,
`mutate.py` in the scratch folder, `target/mutation` in the copy; one changed file shown before each run and none after
each restore; every mutant compiled; logs `mut_MU*.log`, `mutations.out`; the copy deleted afterwards).

| Id | Must be caught by | Caught by (with its number) | As registered |
| --- | --- | --- | --- |
| MU1 report arm of solid_run removed (committed) | C2 | C2: report null, written empty; `c2_solid_run_returns_the_report` fails, the patch's own test | yes |
| MU2 report arm of rcfd solid removed | C1, C3 | C1 report null and written empty; C3 no wrote line | yes |
| MU3 CLI analysis arm removed | C1, C3 | C1 analysis nonlinear; C3 text and check lines and --check --json against solid_check | yes |
| MU4 tool analysis arm removed | C2, C3 | C2 analysis nonlinear; C3 solid_check against --check --json | yes |
| MU5 tool arm with no file | C2 | C2 written empty | yes |
| MU6 CLI arm on every [nonlinear] case | D1 | D1 66 of 68 (the CLI digests of nonlinear_block8 and nonlinear_tolerances) | yes |

**Deviations.** None from the registration: no amendment, no limit changed, no test edited, ignored or run again. The fmt
difference above was corrected before any registered run. `python scripts/roadmap_proposals.py check --start 1145
docs/roadmap/proposals/1016-F-1144.json` was run once before this addendum was written, on the proposal file as committed
with it (`F-1144: todo -> done; note + 621 characters`, exit 0), and not made again.

What was not run: the ignored records of the named files (rule 2).

Golden rows: none changed; the tool lists, the tool descriptions and the CLI help are unchanged, and nothing waits for an
additive golden edit.

Size (actual): done; 0; 0; 2; 190000

**Decision by the registered rule: done.** Every row C1, C2, C3, D1, N1, E1, L1, B2, P1 and S3 holds in the one registered
run with no amendment, the defaults are bit-identical (D1, E1, L1, B2, S3), and each of MU1 to MU6 is caught by a test it
had to be caught by.

### Open questions for the maintainer

1. **Per-step lines in the text form.** `rcfd solid` without `--json` prints the head line and the files of a
   nonlinear transient run, no line per time step (the steps are in the report's `increments`). Options: (a) leave it;
   (b) a follow-up that prints one line per step as the static driver's increments are printed. Recommendation (a): the
   acceptance asks for the JSON report, which holds the steps. A question of scope, left open.
2. **The name in the check.** `rcfd solid --check` and `solid_check` also say `nonlinear_transient` for such a case,
   because one function names the analysis for the check and the run; before, they said `nonlinear`. Options: (a) keep it,
   the check and the run agree; (b) keep `nonlinear` in the check. Recommendation (a): no other case changes (D1). A
   question of scope, left open.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 1016, 2026-12-05, done: rcfd solid and the MCP tool solid_run return the report and the paths written of a nonlinear transient case (the arm CaseRun::NlTransient of report_of in cmd_solid.rs and solid.rs) and name it nonlinear_transient (analysis_name, also for --check and solid_check); on the spinning bar case of ADR 1002 the --json report, the tool's report, the two paths and the two files equal the library run's; 34 other solid case files keep their CLI and tool output bytes (68 of 68 digests equal the base 935e3fe3); F-405's tests unedited pass; baseline_hashes unchanged; MU1 to MU6 caught (MU1 committed).
