# ADR 1461: F-1371 registration: the gate's format step in batches

Status: **REGISTERED 2026-12-24, written before any code of F-1371 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1371-fmt-step-batches.md` ([the brief](briefs/f1371-fmt-step-batches.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1371-fmt-step-batches` at b7c73e829.

Size (agent): done; 0; 0; 1; 154074

## Acceptance

The item is not in the roadmap of this commit. From the lead's messages:

- **a1** The `fmt` step of `gate.yml` works however many test files a crate has.
- **a2** Every place that hands a whole crate to `cargo fmt` on Windows is found and treated the same.
- **a3** The check is red on one badly formatted file in any target or module.
- **a4** A test shows that a crate with 1000 test files passes.
- **a5** No existing test is edited, and no commit of the branch is red.
- **a6** A new test runs the step's loop. It fails when the loop is skipped, when a package is left out, and when the exit status of a package is lost.

## What was read and measured

- `cargo fmt -p <crate>` gives the absolute paths of all target files to one `rustfmt` process. Windows allows a command line of 32,767 characters. On the gate's machines `rcfd-api` passed with 490 test files and failed with 498 (runs 51458735494 and 51486110025, "os error 206").
- `scripts/fmt_check.py` gives `rustfmt` relative paths, 40 at a time. `push_main.py` uses it since 2026-11-19. It finds the target files by cargo's naming rules, not from cargo. A comparison made before this text: for all 19 packages its files are exactly the targets of `cargo metadata`, and the paths of its longest batch have 2,240 characters.
- **`test_d1b` of `scripts/test_gate_selection_f1186.py` never saw this loop.** It runs the step with a stand-in for `python` that prints nothing. The list of packages is then empty, and the step leaves before the loop. A trial in a scratch copy, before this text: the test passes with the new command, and it passes with `cargo nonsense` in its place. The change is therefore not noticed by it. That gap is older than this change; the new test covers it.
- The places with `cargo fmt`: `gate.yml` (Windows); `ci.yml`, `cargo fmt --all` (Linux only, where the limit is about 2 MB); `docs/test-process.md`, `CONTRIBUTING.md` and rule 7 of the agent rules (instructions, also for Windows). No script calls it.

## Design

**D1.** The loop of the `fmt` step calls `python scripts/fmt_check.py "$p"` in place of `cargo fmt -p "$p" -- --check`. The list of packages still comes from `cargo metadata`, so a new package cannot be missed. A package outside `crates/<name>` ends in "no target file found" and exit status 2, which is red.

**D2.** `scripts/test_gate_fmt_step_f1371.py` runs the text of the step in bash, with a stand-in for cargo that names three packages and a recorder in place of `fmt_check.py`. The step's own Python line runs as it is. It comes in the same commit as D1, apart from the rest.

**D3.** `scripts/test_fmt_check_f1371.py` starts the real `rustfmt` on a made-up crate, and compares the files `fmt_check.py` finds with `cargo metadata` for the workspace. The second guards the naming rules: a target with a `path` of its own would turn it red.

**D4.** `fmt_check.py` keeps its behaviour. `ci.yml` stays: it runs on Linux. `CONTRIBUTING.md` and `docs/test-process.md` say what to use on Windows. The agent rules are not edited (question 1 below).

## Checks

F rows are the test of D3, W rows the test of D2.

| Row | Claim | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| F1 | a4 | a crate with 1000 well-formatted test files, real `rustfmt` | exit status 0; 1001 files in 26 batches; every command line below 32,767 characters | acceptance a4; the Windows limit | longest about 2,000 | 16 | code verification |
| F2 | a3 | one badly formatted file in turn: `build.rs`, `lib.rs`, `main.rs`, `src/bin/x.rs`, `src/bin/y/main.rs`, a module of the library, a module of that module, a test, `tests/d/main.rs`, a shared module of a test, a bench, an example; and a test in the first of several batches | red for each of the 13; 0 when none is bad | acceptance a3 | as stated | 1 | code verification |
| F3 | a1, a3 | the files of `fmt_check.py` against the targets of `cargo metadata`, all packages | equal | D3 | equal | 1 | code verification |
| N1 | a1 | negative control, once in the scratch folder on Windows: `cargo fmt -- --check` on a crate of 1000 test files | fails with os error 206 | the fault of the gate | as stated | 1 | code verification |
| W1 | a1, a6 | the step with three clean packages | `fmt_check.py` called once for each, in order; no `cargo fmt`; exit status 0 | acceptance a1, a6 | as stated | 1 | code verification |
| W2 | a3, a6 | the step with each of the three packages bad in turn; with no package listed | exit status 1 and all three still checked; exit status 1 | acceptance a6 | as stated | 1 | code verification |
| A1 | a5 | all unit tests of `scripts` at the tip; the touched and the gate tests at each commit; diff of existing tests | pass; 0 bytes | acceptance a5 | as stated | 1 | unchanged default output |

The hosted run 51494674373 of F-1212 has the same line in its `fmt` step. Its result is reported when it is there, without a limit.

## Mutations

- **M1** (committed as `scripts/test_fmt_check_f1371.mutation.patch`): `examples` is left out of the folders searched. F2 must fail.
- **M2**: all files in one batch. F1 must fail.
- **M3**: only the last batch's result counts. F2 must fail.
- **M4** (committed as `scripts/test_gate_fmt_step_f1371.mutation.patch`): the exit status of a package is lost. W2 must fail.
- **M5**: the loop is skipped. W1 must fail.
- **M6**: the first package is left out. W1 must fail.

## Decision rule

Done if every row meets its limit. Todo if one is missed.

## Not covered

- Crates outside the workspace (`python/rcfd-py`), which the step never checked.
- `cargo clippy` and `cargo test`: they pass no list of files.

## Addendum 1: results (2026-12-24)

| Row | Limit | Measured | Met |
|---|---|---|---|
| F1 | exit status 0; 1001 files in 26 batches; below 32,767 characters | as stated | yes |
| F2 | red for each of the 13; 0 when none is bad | as stated | yes |
| F3 | equal | equal for all 19 packages | yes |
| N1 | os error 206 | "The filename or extension is too long. (os error 206)" | yes |
| W1 | three calls in order; no `cargo fmt`; exit status 0 | as stated | yes |
| W2 | exit status 1 each time | as stated | yes |
| A1 | pass; 0 bytes | at the tip 590 run, OK, 11 skipped; the format and gate tests pass at each of the three commits before it; no existing test file has a diff | yes |

**On a hosted machine.** The hosted run 51494674373 of F-1212, whose `fmt` step has the same new line, passed that step on both Windows shards and went on to clippy. Before, the step failed there.

**On the whole workspace** here: `fmt_check.py` finds no badly formatted file in the 19 crates.

**The gap in the old test.** `test_d1b` passes before and after this change, because it never reaches the loop. It is not edited. W1 and W2 cover the loop.

**Mutations.** Each was caught, and the unchanged copies passed: M1, M3 by F2; M2 by F1; M4 by W2; M5 and M6 by W1 and W2. M1 and M4 are committed. All mutation patches of the repository apply.

**What M2 does not show on Linux:** one batch of 1001 files stays within Linux's limit; the test catches it there by the count of batches.

**Deviations.** None. **Not run:** `docs_site`, and any cargo command but `cargo fmt` and `cargo metadata`.

Size (agent), actual: done; 0; 0; 1; about 170000

Decision by the registered rule: **done**.

## Open questions for the maintainer

1. Rule 7 of the agent rules asks for `cargo fmt -p <crate> --check`, which fails on Windows for `rcfd-fem` and `rcfd-api`. A change of a rule needs the maintainer's word. Options: (a) name `python scripts/fmt_check.py <crate>` in its place, as version 8; (b) leave it. Recommendation: (a).

## For the lead: roadmap entries

> Status: done.

> ADR 1461, 2026-12-24, done: the gate's fmt step checks each package with `scripts/fmt_check.py`, in batches of 40 files, since `cargo fmt -p rcfd-api` alone is above the Windows command-line limit (os error 206) and stopped every Windows gate. A crate of 1000 test files passes, one badly formatted file in any kind of target or module is red, the files are cargo's own targets for all 19 packages, and a new test runs the step's loop, which no test did before.
