# ADR 1094: F-996 registration: npm test with every binary, unamended

Status: **REGISTERED 2026-12-05, written before any run of its checks.** No code, test or spec file is changed by this
work; the code and tests are those of the base, 75f4174e6e24ba1024a0bc5b0a8bdcdee09464f0 (main). Results go in addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead, on the lead's word of 2026-12-05 under
rule 13 (a follow-up of F-996 with no acceptance clause of its own, registered under that item; option (b) of ADR 1090's
Q1, which the lead took as process). It answers the brief `docs/adr/briefs/f996-process-view-export.md`
([the brief](briefs/f996-process-view-export.md)), runs L2' of
[ADR 0848](0848-f996-registration-the-process-panel-in-an-exported-page.md) (amendment 4) and carries C1 to C4 and L2'
of [ADR 1090](1090-f996-registration-adr-0848-npm-test-run-again-unamended.md) as that ADR registered them, with the
build of its amendment 1. It follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6.
Branch `f996-npm-test-rerun` (base 75f4174e; its tree differs from the base only in ADR 1090, its proposal file and this
file), worktree `E:/projects/cfd/rcfd/.claude/worktrees/f996-npm-test-rerun`, scratch folder
`E:/projects/cfd/w49i-work/f996-rerun-scratch`.

Size (agent): done; 0; 1; 0; 5000

(Expected done; no further registration; one heavy run, the whole `npm test`; no question; about 5 000 bytes read.)

## Why

ADR 1090 decided **partial**: its registered `npm test` stopped in `package:dir` before any test, because the build of
its step 1 left out `rcfd-workspace` (`rcfd-solid-run.exe`); the corrected run of its amendment 1 passed, but its rule
asked for no amendment. The lead's word of 2026-12-05: F-996 stays partial under ADR 1090, and L2' is run once more with
every binary, under a registration with no amendment.

## What was read

ADR 0848 whole, ADR 1090 whole, AGENTS.md, the rules and the brief, all earlier in this conversation. Nothing new was
read.

## The set-up and the run

On a clean worktree at this registration's commit:

1. `CARGO_TARGET_DIR=E:\projects\cfd\w49i-work\f996-rerun-scratch\target`, `CARGO_BUILD_JOBS=8`; `cargo build --release
   -p rcfd-cli -p rcfd-runner -p rcfd-mcp -p rcfd-workspace`, then `cargo build --release -p rcfd-api --example
   f447_bench`. The target folder is ADR 1090's, whose binaries were built from trees whose code equals the base's (ADR
   1090's commits change only `docs/`); cargo rebuilds whatever is not current.
2. Free RAM and CPU load recorded before the run. `TMP` and `TEMP` set to `E:\projects\cfd\w49i-work\f996-rerun-scratch\tmp`;
   `RCFD_F447_BENCH`, `RCFD_F995_DRY`, `RCFD_MCP_BIN` and `RCFD_RUNNER_BIN` unset.
3. In `apps/studio-web`: `npm ci`, then `npm test` once, with
   `RCFD_BIN=E:\projects\cfd\w49i-work\f996-rerun-scratch\target\release\rcfd.exe` and `CARGO_TARGET_DIR` as above, its
   whole output kept in the scratch folder as `npm-test-1094.log`. `RCFD_TEST_HEADLESS` is left to its default (1).
4. After it: no Studio, Electron, `rcfd`, `rcfd-mcp` or `rcfd-runner` process with this worktree or the scratch folder in
   its command line left running; any left is ended and recorded.

## Checks (rule 14)

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R | this registration is the first commit of this work, alone, before any run | first and alone | rule 1; rule 13 | as stated | exact | code verification |
| C0 | `git diff --name-only 75f4174e HEAD` | only ADR 1090, `docs/roadmap/proposals/1090-F-996.json` and this file | the lead's word (base unchanged, no code change) | as stated | exact | unchanged default output |
| C1 | `git merge-base --is-ancestor f10a83bc HEAD` | exit 0 | ADR 1090 C1 | exit 0 | exact | code verification |
| C2 | `git diff --name-only f10a83bc HEAD` of `export-view-f996.spec.ts`, `export_view_f996.rs`, `export_view_f996.mutation.patch`, `canvas_process_f978.rs` | empty | ADR 1090 C2 | empty | exact | code verification |
| C3 | in `crates/rcfd-workspace/src/view.rs`: the text `is shown in the open Studio only`; the arm `"process" => self.process_html(` | 0 times; once | ADR 1090 C3 | 0; 1 | exact | code verification |
| C4 | after step 1: `rcfd.exe`, `rcfd-mcp.exe`, `rcfd-runner.exe`, `rcfd-solid-run.exe` in `release`, `f447_bench.exe` in `release/examples`, both builds ending with cargo's `Finished` and exit 0; `git status --short` empty | all five present; empty | ADR 1090 C4 and amendment 1 (C4') | as stated | exact | code verification |
| L2' | `npm ci`, then `npm test` in `apps/studio-web` once, as step 3 | pass, but the 21 registered skips listed in ADR 1090's finding 2; E1 to E4 of `export-view-f996.spec.ts` among the passed | ADR 0848 amendment 4; ADR 1090 finding 2; rule 7; G13 | pass | exact | unchanged default output |
| L4 | `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --start 1164 docs/roadmap/proposals/1094-F-996.json`; `python scripts/process_report.py --check` | pass; pass; only a generated file not current may fail | rule 7; rule 9 | pass | exact | code verification |

C0 to C4 are the premises of L2': they are run before it, and if one misses, L2' is not run and the decision is partial.
No crate, test or spec is changed, so fmt, clippy, `--lib` and the mutations are the empty set.

## Decision rule

**done** for F-996 if L2' passes in its one run (every test passed but the 21 registered skips, E1 to E4 among the
passed), with C0 to C4 met, and with no amendment of this ADR; **partial** otherwise, naming the failing specs with their
messages. A failure is recorded as it comes out and is not run again.

## What is not covered

ADR 0848's other checks, met there (addenda 1 and 2); the F-996 code under test is the merged code (C1 to C3). Linux and
macOS.

## Addendum 1: results (2026-12-05)

Written after the runs; nothing above is changed. Written by Claude Opus 5.5 (`claude-opus-5-5`). Commits: 8c02b9d7 (this
registration, alone), then this addendum and the proposal. Logs in `E:/projects/cfd/w49i-work/f996-rerun-scratch`:
`build-1094.log`, `npm-ci-1094.log`, `npm-test-1094.log`. Each check was run once, with no amendment.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R | first and alone | 8c02b9d7 adds this file only, after ADR 1090's addenda (5bdbc44a) | met |
| C0 | only the three docs files | ADR 1090, `docs/roadmap/proposals/1090-F-996.json`, this file | met |
| C1 | exit 0 | exit 0 | met |
| C2 | empty | empty | met |
| C3 | 0; 1 | 0; 1 | met |
| C4 | all five present; empty | both builds exit 0 (`Finished` in 26.3 s, `rcfd-workspace`, `rcfd-mcp` and `rcfd-cli` compiled again; then 0.4 s); the five binaries present; status empty | met |
| L2' | pass, but the 21 registered skips; E1 to E4 passed | `npm ci` exit 0; `npm test` exit 1: **977 passed, 1 failed, 21 skipped, 0 did not run**, 17.4 min (16:39 to 16:57; free RAM 12 985 MB and CPU 74 % at the start, CPU 32 % after it); the 21 skipped are exactly ADR 1090's finding 2; E1 to E4 of `export-view-f996.spec.ts` passed | **missed** |
| L4 | pass; pass; only a generated file not current | see below | see below |

The failure, as it came out and not run again: `tests/e2e/runs.spec.ts:231` "G7: a run goes on when the Studio is closed
and when it is killed; on each restart its true state is shown, live", at line 274: `expect(received).toBe(expected)`,
expected true, received false, "Timeout 10000ms exceeded while waiting on the predicate". The predicate is the step the
restarted Studio shows for the running run, against the runner's `status.json` read just before and after (shown above
the step at close, at least the step before less 120, at most the step after); the run state before it had matched. The
spec is F-806's run list (no F-996 file); F-996 changes neither the run list, the runner nor the Studio's renderer.
Not diagnosed here: whether the shown step lagged the runner's under the machine's load, or something else.

After the run no Studio, Electron, `rcfd`, `rcfd-mcp` or `rcfd-runner` process was running.

Actual size: partial; 0 further registrations; 1 heavy run; 0 questions; about 5 000 bytes read.

Decision by the registered rule: **partial**. C0 to C4 met; L2' missed on one test outside F-996's files
(`runs.spec.ts:231`, G7).

L4, run once after the above: see the report and addendum 2.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1094, 2026-12-05, partial: ADR 0848's L2' run once more on main 75f4174e with all five binaries and no amendment; npm test 977 passed, 21 registered skips, E1 to E4 of export-view-f996 passed, but 1 failed: runs.spec.ts:231 (G7, F-806's run list), the step shown after a restart not within the runner's step window in 10 s; not an F-996 file, not diagnosed.

> Gap: Missing: a passing npm test under an unamended registration. ADR 1094's one run (all five binaries, base 75f4174e) passed 977 with the 21 registered skips and E1 to E4, but failed runs.spec.ts:231 (G7: the restarted Studio's shown step not within the runner's window in 10 s, line 274), a spec of F-806 that F-996 does not touch; cause not diagnosed.

The same entries are `docs/roadmap/proposals/1094-F-996.json`.

## Addendum 2: L4 (2026-12-05)

Run once after addendum 1: `docs_site` 2 passed; `python scripts/roadmap_proposals.py check --start 1164
docs/roadmap/proposals/1094-F-996.json` passed (F-996: partial to partial, gap set, note + 362 characters);
`python scripts/process_report.py --check` named one failure, `docs/adr/index.md` not current (generated, the lead's). L4
met. The decision stays **partial** (L2').
