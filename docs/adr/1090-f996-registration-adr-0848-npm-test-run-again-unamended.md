# ADR 1090: F-996 registration: ADR 0848's npm test run again, unamended

Status: **REGISTERED 2026-12-05, written before any run of its checks.** No code, test or spec file is changed by this
work; the code and tests are those of the base, 75f4174e6e24ba1024a0bc5b0a8bdcdee09464f0 (main). Results go in addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead, on the lead's word of 2026-12-05 under
rule 13 (a follow-up of F-996 with no acceptance clause of its own, registered under that item). It answers the brief
`docs/adr/briefs/f996-process-view-export.md` ([the brief](briefs/f996-process-view-export.md)) and runs L2' of
[ADR 0848](0848-f996-registration-the-process-panel-in-an-exported-page.md) as its amendment 4 registered it. It follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f996-npm-test-rerun` from
75f4174e, worktree `E:/projects/cfd/rcfd/.claude/worktrees/f996-npm-test-rerun`, scratch folder
`E:/projects/cfd/w49i-work/f996-rerun-scratch`.

Size (agent): done; 0; 2; 0; 90000

(Expected done; no further registration; two heavy runs on the shared machine, the release build and the whole `npm
test`; no question; about 90 000 bytes read.)

## Why

F-996 is partial on main. Its gap: no registered `npm test` of the Studio passed with this work. ADR 0848's corrected run
L2' (amendment 4, addendum 2) had 3 failures: `tests/unit/data-routes.spec.ts` P12 tiny raw and `tests/e2e/data.spec.ts`
"open: both routes describe the same store" on the store's `lengthUnit`, and `tests/e2e/trash.spec.ts` on an EPERM of
`journal.lock` under load. The work was merged at f10a83bc; the push's whole `npm test` of f10a83bc passed in its first
run (the maintainer's answers in ADR 0848). This registration runs L2' once more, as registered, on the base, with no
amendment.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, whole; ADR 0848 whole, with its amendments 1 to 5, addenda 1 to 3 and
the answers. Of `apps/studio-web`: `package.json`'s scripts, `playwright.config.ts`, `tests/support/f447.ts`
(`findBench`), the lines of `tests/support/rcfd.ts`, `project.ts` and `runner.ts` that find the binaries, P12 of
`tests/unit/data-routes.spec.ts` (lines 92 to 105), and every `test.skip` and `test.fixme` of `tests/` (a search).
`.github/workflows/ci.yml` lines 203 to 240 (the skip step). Also seen while reading, before this text: `git diff --stat
f10a83bc HEAD` of the five code and test files of F-996's merge (only `view.rs` differs) and the presence of
`cv-process` in `view.rs`; neither is counted as a run of the checks below.

## Findings of the reading (before any run)

1. **What ADR 0848 changed** (the merge f10a83bc against its first parent a6642c9b): `crates/rcfd-workspace/src/view.rs`
   (the process panel of the page), `crates/rcfd-mcp/tests/export_view_f996.rs` and its `.mutation.patch`,
   `crates/rcfd-mcp/tests/canvas_process_f978.rs` (B2'), `apps/studio-web/tests/e2e/export-view-f996.spec.ts` (E1 to
   E4), the ADR, the proposal and the index.
2. **main's registered skips at the base.** ADR 0848 wrote "main's 7 registered skips" (at c3cf3b0b). The limit means:
   every test passes but the tests that main skips unconditionally as registered records (a `test.skip(true, ...)` or a
   `test.skip('<title>', ...)` that names its ADR). At the base these are 14 calls that skip **21 tests**:
   `e2e/canvas-f979.spec.ts` line 34 (the file, 4 tests), `e2e/canvas-f986.spec.ts` line 34 (the file, 3 tests),
   `e2e/canvas-f986-a1.spec.ts` line 35 (the file, 3 tests), `e2e/canvas-f1146.spec.ts` line 177 (1),
   `e2e/export-fonts-f994.spec.ts` line 253 (1), `e2e/provenance-f828.spec.ts` line 289 (1), `e2e/quiet-f1153.spec.ts`
   lines 315, 322, 330 (3), `e2e/quiet-f995.spec.ts` lines 243 and 397 (2), `e2e/reason-f273.spec.ts` line 238 (1),
   `e2e/workspace.spec.ts` line 390 (1), `unit/quiet-f995.spec.ts` line 111 (1). The count grew from 7 by the records
   other items registered since; the meaning of the limit is unchanged. A skip for want of a binary (`NO_RCFD`,
   `NO_MCP`, `NO_RUNNER`, `NO_BENCH`), the premise skip of `workspace-first-open.spec.ts`, `RCFD_F995_DRY` or a test that
   did not run after a failure is not a registered skip and counts against the limit.
3. **The f447_bench the run uses.** `findBench` looks in `RCFD_F447_BENCH`, then `$CARGO_TARGET_DIR/release/examples`,
   then `target/release/examples` of every folder above the app. ADR 0848's scratch target had no `f447_bench.exe`, so
   its L2' took `E:/projects/cfd/rcfd/target/release/examples/f447_bench.exe` of the main checkout, built 2026-11-16,
   before `data.open` gave a `length_unit` (8bba78f2, 2026-11-17, ADR 0738 P5). P12 expects `[null, "m"]` from the two
   routes, so an engine-side reader older than that commit gives the `lengthUnit` failures addendum 2 recorded. ADR 0826
   L2 and ADR 0828 L2 run `npm test` "against the branch's engine and its `f447_bench`". So here the example is built
   from the base into the same scratch target, where `findBench` finds it first; `RCFD_F447_BENCH` is not set. This
   names which binary the registered environment uses; it changes neither L2''s command, its variables nor its limit.

## The set-up and the run

On a clean worktree at this registration's commit (its tree differs from the base by this file only):

1. `CARGO_TARGET_DIR=E:\projects\cfd\w49i-work\f996-rerun-scratch\target`, `CARGO_BUILD_JOBS=8`; `cargo build --release
   -p rcfd-cli -p rcfd-runner -p rcfd-mcp`, then `cargo build --release -p rcfd-api --example f447_bench`.
2. Free RAM and CPU load recorded before the run. `TMP` and `TEMP` set to `E:\projects\cfd\w49i-work\f996-rerun-scratch\tmp`.
3. In `apps/studio-web`: `npm ci`, then `npm test` once (build, `package:dir`, `playwright test`), with
   `RCFD_BIN=E:\projects\cfd\w49i-work\f996-rerun-scratch\target\release\rcfd.exe` and `CARGO_TARGET_DIR` as above, its
   whole output kept in the scratch folder as `npm-test.log`. `RCFD_TEST_HEADLESS` is left to its default (1).
4. After it: no Studio, Electron, `rcfd`, `rcfd-mcp` or `rcfd-runner` process of this run left running (the global
   teardown's list, then a process list); any left is ended and recorded.

## Checks (rule 14)

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R | this registration is the first commit of this work, alone, before any run | first and alone | rule 1; rule 13 | as stated | exact | code verification |
| C1 | `git merge-base --is-ancestor f10a83bc HEAD` | exit 0 (F-996's merge is in the code under test) | ADR 0848 (merged at f10a83bc) | exit 0 | exact | code verification |
| C2 | `git diff --name-only f10a83bc HEAD` of `export-view-f996.spec.ts`, `export_view_f996.rs`, `export_view_f996.mutation.patch`, `canvas_process_f978.rs` | empty (the tests of F-996 as merged) | ADR 0848 amendment 4 (E1 to E4, B2') | empty | exact | code verification |
| C3 | in the base's `crates/rcfd-workspace/src/view.rs`: the refusal text `is shown in the open Studio only`; the arm `"process" => self.process_html(` | 0 times; once | ADR 0848 D1, D2 | 0; 1 | exact | code verification |
| C4 | the scratch target after step 1: `rcfd.exe`, `rcfd-mcp.exe`, `rcfd-runner.exe` in `release`, `f447_bench.exe` in `release/examples`, each written by the builds of step 1 at this commit (cargo's `Finished` with no error); `git status --short` empty | all four present; empty | finding 3; ADR 0826 L2 | as stated | exact | code verification |
| L2' | `npm ci`, then `npm test` in `apps/studio-web` once, `RCFD_BIN` the path of the scratch target's `release\rcfd.exe`, `CARGO_TARGET_DIR` the scratch target (E1 to E4 of ADR 0848 run in it) | pass, but main's registered skips (21 tests at the base, finding 2); E1 to E4 as registered | ADR 0848 amendment 4; rule 7; G13 | pass | exact | unchanged default output |
| L4 | `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1162 docs/roadmap/proposals/1090-F-996.json`; `python scripts/process_report.py --check` | pass; pass; only a generated file not current may fail | rule 7; rule 9 | pass | exact | code verification |

C1 to C4 are the premises of L2': they are run before it, and if one misses, L2' is not run and the decision is partial.
No crate, test or spec is changed, so fmt, clippy, `--lib` and the mutations are the empty set; the committed patches of
ADR 0848 are as merged (C2).

## Decision rule

**done** for F-996 if L2' passes in its one run (every test passed but the 21 registered skips of finding 2, E1 to E4
among the passed), with C1 to C4 met, and with no amendment of this ADR; **partial** otherwise, naming the failing specs
with their messages. A failure is recorded as it comes out and is not run again.

## What is not covered

ADR 0848's other checks are not run again: they were met there (addenda 1 and 2), and the F-996 code under test is the
merged code (C1 to C3). The cause of the EPERM of addendum 2 is not diagnosed here. Linux and macOS.

## Amendment 1 (2026-12-05): the engine's fourth binary

Written after the registered run of L2' and before any corrected run; nothing above is changed. Written by Claude Opus
5.5 (`claude-opus-5-5`).

R, C1 to C4 were met (results in the addendum). The registered `npm ci` passed; the registered `npm test` (16:14 to
16:14, CPU 56 % and 19 318 MB free before it) stopped in its `package:dir` step before Playwright ran any test:
"engine: rcfd-solid-run.exe not in E:\projects\cfd\w49i-work\f996-rerun-scratch\target\release. Build with: cargo build
--release -p rcfd-workspace". `scripts/package-dir.mjs` packages four engine binaries (`rcfd`, `rcfd-mcp`, `rcfd-runner`
and the runner's solid driver `rcfd-solid-run`, a binary of `rcfd-workspace`), and step 1 of this registration built
three. ADR 0848 built `rcfd-workspace` too (its status line). A defect of this registration's set-up, not of the code:
that run of L2' did not decide, and is recorded as not deciding.

The corrected set-up: step 1 gains `cargo build --release -p rcfd-workspace` in the same target, after which
`release\rcfd-solid-run.exe` is present (C4' : the five binaries present, `git status --short` empty). Then steps 2 to 4
as registered, once: `npm ci`, then `npm test` with the same `RCFD_BIN`, `CARGO_TARGET_DIR`, `TMP` and `TEMP`, its output
in `npm-test-a1.log`. L2''s limit is unchanged: pass, but main's 21 registered skips, E1 to E4 among the passed.

The decision rule is not changed. Since this ADR is now amended, its rule gives **partial** for F-996 whatever the
corrected run shows; the corrected run is recorded as the evidence for the lead's decision.
