# ADR 0853: F-1000 registration, KK3 traced in whole npm test runs under load L, with the remedy RX registered again

REGISTERED 2026-11-29, written before any code of F-1000 under this ADR and before any run of its checks.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1000-kk3-trace-under-load.md` ([the brief](briefs/f1000-kk3-trace-under-load.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 5. It is a follow-up of a miss registered
under F-1000 by rule 13, after [ADR 0851](0851-f1000-registration-kk3-whole-run-trace.md), whose question the lead
answered with option (a) on the maintainer's standing instruction of 2026-11-26. Branch `f1000-kk3-trace-under-load`,
made by the lead at the brief's commit 5c543260. Scratch folder `E:/projects/cfd/w49i-work/f1000-kk3-trace-under-load-scratch`.

## The item

F-1000's acceptance (read from `docs/roadmap.json` by a script): "Every limit not stated here is registered in the ADR
before the run. The cause of KK2's failure in the first npm test of F-273's push (2026-11-27, "two keys in flight: a
popover open after Escape", the machine at about 100 % CPU) is diagnosed and remedied without loosening the case; KK2
passes in every one of a registered number of whole npm test runs under a registered load (at least 5), and alone in at
least 10." Its gap now: KK3 (`tests/e2e/provenance-stall-f1000.spec.ts`) fails in some whole `npm test` runs with a
stepped popover "residual of u" open and focused after Escape; 8 traced whole runs without added load did not reproduce
it (ADR 0851). This work traces KK3 in whole runs under ADR 0845's load L.

## What was read

AGENTS.md; the rules (version 5); the brief; ADR 0851 in full; `tests/e2e/provenance-stall-f1000.spec.ts` (KK3) in full;
`src/renderer/provenance/registry.ts` in full; ADR 0843's definition of load L (its section "T, the control") and
[ADR 0845](0845-f1000-registration-escape-until-focus.md)'s rows R1 to R5 and its R2 run (`r2.sh`, `r2.out`, the five
`r2-*.log` failure lists, `load.mjs` and `run.sh` in `E:/projects/cfd/w49i-work/f1000-escape-until-focus-scratch`);
ADR 0851's `trace_kk3.py`, `classify_kk3.py`, `run.sh`, `t.sh` and `build.sh` in
`E:/projects/cfd/w49i-work/f1000-kk3-whole-run-trace-scratch`; the `scripts` of `apps/studio-web/package.json`; the kind
rule of `scripts/process_report.py` (lines 68 and 547 to 550). About 95 000 bytes.

Arithmetic beforehand, from ADR 0845's `r2.out`: its five whole `npm test` runs under L took 4552 to 5144 s (76 to 86
minutes), the CPU 100 per cent at the start and end of each. Eight runs are therefore about 10 to 11.5 hours. Each of
those five runs exited 1 with 5 or 6 failures outside the provenance specs (`close-guard.spec.ts:220`,
`workspace-first-open.spec.ts:59`, `service.spec.ts:145`, `:177` or `:229`, `claude-code.spec.ts:159`,
`case-file-adr0737.spec.ts:121`), and KK3, then in the tree, passed in all five.

## Mechanism and hypotheses

The sequence of KK3 and the hypotheses HK, HG, HW, HF, HM, HH and HL are ADR 0851's (its sections "The sequence of KK3, as
the code holds it" and "Hypotheses"), unchanged. The load is the first-principles reason to trace again: L takes every
core, so the renderer's frames and tasks after the 2500 ms hold are scheduled later and less evenly, which moves the order
of the stepped dialog's focus against k2 and the Escape (ADR 0851, addendum 1: in 7 of 8 unloaded runs the Escape came
4 to 9 ms after the stepped popover's `setOpened`).

One hypothesis is added as its own arm, from ADR 0851's traces (the dialog "iterations" lost the focus to no element at
k1 in 4 of 8 runs):

- **HN (the focus lost to no element before the Escape).** The stepped dialog takes the focus (RD1 releases the token),
  then loses it to no element (a `focusout` from inside `.pv-host, .pv-pop` with no `relatedTarget`) and does not get it
  back before the Escape; the Escape then meets no token and no focused popover. Predicts: a `released` before the
  Escape, after it a `focusout` from the popover to no element with no `focusin` into the popover between that `focusout`
  and the Escape; at the Escape class C1. HN is a sub-label of C1 beside HK, HW and HF, and on every trace (failing or
  not) the losses to no element are counted.

## The trace and the runs T (copy `t`, not committed)

A scratch copy `t` of this registration's commit (`git archive`, its own `npm ci`) in the scratch folder, changed only by
ADR 0851's trace script, reused as it is and run from its place:
`E:/projects/cfd/w49i-work/f1000-kk3-whole-run-trace-scratch/trace_kk3.py <copy t>`. Its statements in `registry.ts` and
its recorder and `finally` in KK3's spec are ADR 0851's ("The trace"); no step, wait or assertion of KK3 changes.

**Load L**: ADR 0845's `load.mjs`, run from its place, `E:/projects/cfd/w49i-work/f1000-escape-until-focus-scratch/load.mjs`,
16 worker threads (`os.availableParallelism()` on this machine) of busy loops in one node process at normal priority,
with the argument 120 (it ends itself after 120 minutes, above the longest whole run under L recorded, 86 minutes). The run
script of this scratch folder starts it 3 s before each run and ends its own pid after the run, as ADR 0845's `run.sh`.

**The runs T**: whole `npm test` (its `npm run build`, `npm run package:dir` and `playwright test`) in `t`'s
`apps/studio-web`, one after another, each under its own L, beside the CPU load in per cent at its start (with L running)
and its end (`Win32_Processor.LoadPercentage`), free memory, the counts of cargo, rustc, node and electron processes, and
its seconds; `RCFD_BIN` (the path of `rcfd.exe`), `RCFD_MCP_BIN`, `RCFD_RUNNER_BIN`, `RCFD_F447_BENCH`, `CARGO_TARGET_DIR`
on this work's build of the tree's engine and `f447_bench`, and `RCFD_KK3_TRACE_DIR` on the scratch folder's `traces`.
At most 8 runs; the runs stop after the run in which KK3 has failed for the second time. KK3 failed in a run when its
trace's status is not "passed" or the run's failure list names `provenance-stall-f1000.spec.ts`. Each run is made once;
a run that leaves no trace of KK3 is recorded as not deciding.

**Classification**: ADR 0851's `classify_kk3.py`, reused as it is, run from its place on the traces folder (classes C1 to
C5, labels HK, HW, HF, HG, HL). The arm HN by a second script `hn_kk3.py` of this scratch folder, written before the first
run, on every trace: it lists each `focusout` from inside the popover with no `relatedTarget` (time from k0, whether a
keydown lies in the 50 ms before it) and, if the trace has a registry Escape, labels it HN by the prediction above.

**Outcomes of T** (ADR 0851's): **T-1**: KK3 failed in at least one run of T and every failing run is C1: RX and KK7 are
written. **T-X**: a failing run in C2 to C5: no code is written; the class and its trace are recorded, the remedy it points
to is an open question. **T-0**: no failing run in T: no code is written, and the failure is put to the maintainer as a
question.

## The remedy RX (written on T-1 only)

ADR 0851's RX, unchanged: in `registry.ts`, the registry's second keydown listener: an Escape (not a repeat, not
composing) while **no** token is set (`opening` null), a popover is `opened` and the focus is outside `.pv-host, .pv-pop`
and outside the palette (`.cp-dialog`): the registry closes that popover (`opened.close()`, the trigger's own close, which
gives the focus back to its number or row) and calls `stopPropagation()` and `preventDefault()`, as RD1 does for a
claimed token. A late request that took a record pressed on that popover then finds it closed and is spent (ADR 0813's
rule, unchanged). An Escape with the focus in the popover stays React Aria's; one in the palette stays the palette's.
`Provenance.tsx` is not changed. No other defect of the renderer is fixed under this registration.

## KK7, the unit check of RX (written on T-1 only)

ADR 0851's KK7, unchanged but for its header: a new spec `apps/studio-web/tests/unit/provenance-unfocused-f1000.spec.ts`
(header: F-1000, ADR 0853) in the unit project, with the stand-in DOM, fake frames and its own registry module
(`registry.ts?kk7`) as KK6, and an element of the palette whose `closest` matches `.cp-dialog`. Default mode. Each test
starts with 12 frames run, the focus on the row and the logs empty; it opens A by `showNow`, mounts it (`setOpened`) and
moves the focus into its dialog (which releases the token, RD1).

- **KK7a (C1, fixed in order)**: the focus moves from the dialog to the row (a focusin on the row); a Ctrl+I (r1, `at` A);
  Escape. Expected: the Escape stopped by the registry and A's close called once; then 2 frames and the request: nothing
  opens (only A's first open asked). Without RX the Escape closes nothing and the request steps from A to B.
- **KK7b**: Escape with the focus in the dialog. Expected: not stopped by the registry, A's close not called by it.
- **KK7c**: the focus moves to the palette's element; Escape. Expected: not stopped by the registry, A's close not called
  by it.

KK7 starts no process. Every e2e spec this work runs that starts a runner ends it through ADR 0828's helpers
([ADR 0828](0828-f978-registration-process-view-rows-and-runner-teardowns.md)); this work adds no e2e spec.

## Checks

Rows R1 to R10 are made only on T-1; T and R11 to R15 always. Every run of R4 to R10 is under its own L as T's, with the
CPU at its start and end. R4 to R6 follow one `npm run build` and `npm run package:dir` of the code commit in the
worktree.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T | the traced whole runs under L, classified | as the outcomes above | the brief (up to 8 runs under L, stopping once KK3 has failed twice) | T-0 | not a limit | code verification (record) |
| R1 | KK7 alone (`--project=unit`, the file), on the code commit, 20 runs | 3 passed in each of 20 | ADR 0851's R1 (20 runs of a unit check) | 20 of 20 | pass or fail | code verification |
| R2 | KK7 on a scratch copy of the code commit with the committed MX1 applied, 20 runs | KK7a failed in each of 20 | ADR 0851's R2 | 20 of 20 | pass or fail | code verification |
| R3 | MX1 by `verify_patch`'s procedure (`scripts/push_main.py`) in the worktree (`git apply`, its expect-fail command, `git apply -R`) | exits non-zero, `git status --short` empty after | rule 16 | as limit | pass or fail | code verification |
| R4 | KK3 alone, `--project=electron`, under L, 10 runs | 10 of 10 passed | the brief ("KK3 alone at least 10 under L") | 10 of 10 | pass or fail | code verification |
| R5 | KK2 (`provenance-escape-f988.spec.ts`) alone, as R4, 5 runs | 5 of 5 passed | the brief ("KK2 to KK7 alone at least 5 each") | 5 of 5 | pass or fail | code verification |
| R6 | KK4 (`provenance-gap-f1000.spec.ts`) alone, as R4, 5 runs | 5 of 5 passed | the brief, as R5 | 5 of 5 | pass or fail | code verification |
| R7 | KK5 (`tests/unit/provenance-focus-f1000.spec.ts`), KK6 (`tests/unit/provenance-record-f1000.spec.ts`) and KK7 alone, `--project=unit`, under L, 5 runs each | 0 failed in each | the brief, as R5 | 15 of 15 | pass or fail | code verification |
| R8 | whole `npm test` on the code commit under L, 5 runs | KK2 to KK7 and the other provenance specs (e2e `provenance-f828`, `provenance`; unit `provenance-f828`, `provenance`) 0 failed in each of 5 | F-1000's acceptance ("KK2 passes in every one of ... whole npm test runs under a registered load (at least 5)"); the brief | 5 of 5 | pass or fail | code verification |
| R9 | the same five runs: exit status and every failure outside the provenance specs, by name | recorded | ADR 0845's R2 (5 or 6 such failures in each whole run under L) | exit 1 in each | not a limit | code verification (record) |
| R10 | `npm run build` (its typecheck) on the code commit, before R4 | exit 0 | rule 7 | exit 0 | pass or fail | code verification |
| R11 | `cargo fmt`, `clippy`, `--lib` of crates touched | not run: no crate is touched | rule 7 (asks them of the crates touched) | not run | not a limit | code verification (record) |
| R12 | every committed `*.mutation.patch` under `apps/studio-web/tests` applies to this work's last commit (`git apply --check`) | all apply | rule 16; the lead's note | all | pass or fail | code verification |
| R13 | `cargo test -p rcfd-cli --release --test docs_site` | 0 failed | rule 7; the brief | 0 failed | pass or fail | code verification |
| R14 | `python scripts/roadmap_proposals.py check` (`0853-F-1000.json` among the files) | exit 0 | rule 9 | exit 0 | pass or fail | code verification |
| R15 | `python scripts/process_report.py --check`, last | no failure but a generated file not current | rule 7 | as limit | pass or fail | code verification |

The brief's "at least 5 whole npm test runs under L, every one passing" is held by R8, as F-1000's acceptance words it
(KK2 in every whole run) and as ADR 0845's R2 judged KK2 under L: under L every whole run of ADR 0845 had failures
outside the provenance specs, which RX does not touch; R9 records them by name. This reading is taken on the maintainer's
standing instruction of 2026-11-11 (take the recommendation). The 7 tests that main skips are recorded as skipped and
decide nothing. No limit changes after a run. Each registered run is made once. No test is skipped, removed, ignored or
loosened; no wait of KK2 to KK4 is lengthened past a limit an earlier ADR fixed and no assertion removed. The engine and
`f447_bench` are built from this tree into this work's target folder.

## Negative controls and mutations (on T-1)

R2 is KK7's negative control: MX1 is the tree before RX. Each further mutation is applied alone to a scratch copy `m` of
the code commit (`git archive`, `node_modules` joined to the worktree's) and checked by one run of the KK7 file. Caught
means the named test failed; a failure beyond it is recorded.

- **MX1** (committed as `apps/studio-web/tests/unit/provenance-unfocused-f1000.spec.mutation.patch`, first line
  `# expect-fail: cd apps/studio-web && npx playwright test tests/unit/provenance-unfocused-f1000.spec.ts --project=unit`;
  KK7 needs no app, so the command does not build or package it): RX's branch removed. Expected: KK7a fails.
- **MX2**: RX's test of the focus in the popover removed. Expected: KK7b fails.
- **MX3**: RX's test of the palette removed. Expected: KK7c fails.

On T-X and T-0 no mutation is made and none is committed.

## Size

Size (agent): partial; 1; 1 (T's whole runs under L, up to 8, about 11 hours); 1; 110000

## Decision rule

**Done** for F-1000 if T gives T-1 (the cause found in the trace: every failing traced run C1), R1 to R8, R10 and R12 to
R15 hold (RX holds in every registered run: KK3 10 of 10 alone under L, KK2 and KK4 to KK7 5 of 5 alone under L, the
provenance specs passing in 5 of 5 whole `npm test` runs under L) and MX1 to MX3 are each caught by the test named.
**Partial** otherwise: on T-X, on T-0, or on any miss. This is the brief's rule.

## Not covered

- RX covers C1 only. A class C2 to C5 is recorded and put to the maintainer; no remedy is written for it here.
- KK7 checks RX's rule in node with a stand-in DOM, not the browser's timing; KK3 and the whole runs cover that.
- Load L is one form of load (CPU threads in one process); a load of disk or memory is not registered.
- The failures of other specs under L (R9) are recorded, not diagnosed.
- The window's system focus is read in the page; the main process is not traced.
