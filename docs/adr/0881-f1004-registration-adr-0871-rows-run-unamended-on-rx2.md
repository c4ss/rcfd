# ADR 0881: F-1004 registration: ADR 0871's rows run again on its final remedy RX'', with no amendment

REGISTERED 2026-11-29, written before any code of F-1004 under this registration and before any run of its checks.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1004-kk3-remedy-unamended.md` ([the brief](briefs/f1004-kk3-remedy-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1004-kk3-remedy-unamended`,
made by the lead at the brief's commit 519cfb3c (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1004-kk3-remedy-unamended-scratch`. This is a further registration of F-1004 under rule 13;
its parent is [ADR 0871](0871-f1004-registration-kk3-escape-with-the-focus-lost.md), whose rows it runs again. No product
code, no test and no crate is changed: the code under test is main's, with the remedy RX'' of ADR 0871 amendment 2 in
`apps/studio-web/src/renderer/provenance/registry.ts` (the third branch of the registry's second keydown listener). The
Studio guardrails ([studio-guardrails.md](../studio-guardrails.md)) concerned are G8 and G17; neither changes.

## The item and the lead's decision

F-1004's acceptance (read from `docs/roadmap.json` by a script), unchanged: "Every limit not stated here is registered in
the ADR before the run. The failure of KK3 (tests/e2e/provenance-stall-f1000.spec.ts) in whole npm test runs (the push of
df7afa01 and ADR 0850's run: the popover "residual of u" open and focused after Escape) is shown by a registered trace and
remedied without loosening the case; KK3 then passes alone in at least 10 runs and in at least 5 whole npm test runs,
every one with KK3 passing."

The lead's decision (the brief, 2026-11-29): F-1004 is partial since R7 and R11' of ADR 0871 missed against the earlier
remedies RX and RX'; this registration runs ADR 0871's rows again on RX'' as it is on main, with no amendment.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; `docs/studio-guardrails.md` and ADR 0871 in full; the spec heads
and assertions of KK3 (`tests/e2e/provenance-stall-f1000.spec.ts`, lines 66 to 94) and KK8
(`tests/e2e/provenance-unfocused-f1004.spec.ts`, lines 64 to 92); KK5d (`tests/unit/provenance-focus-f1000.spec.ts`,
lines 142 to 155); the registry's keydown listeners (`registry.ts`, lines 120 to 163); the committed patch
`tests/e2e/provenance-unfocused-f1004.spec.mutation.patch` (MX1'' of ADR 0871); `verify_patch` of `scripts/push_main.py`;
ADR 0871's run scripts `run3.sh`, `r.sh`, `rr.sh` and `r9.sh` in its scratch folder (read only); the scripts of
`apps/studio-web/package.json`; F-1004's entry of `docs/roadmap.json` by a script. About 90 000 bytes. No arithmetic
beforehand: the limits are counts fixed by the acceptance, the brief and ADR 0871.

## Clause by clause

| Clause of the acceptance | Checked by (on main) | Row |
|---|---|---|
| "Every limit not stated here is registered in the ADR before the run" | this file, committed alone before any run | (this commit) |
| "shown by a registered trace" | ADR 0871's row T (outcome T-1, 2 failures in 4 traced runs, both O3), registered and run with no amendment of the row; on main the failing order is made on purpose by KK8 with RX'' removed (the negative control) | R2 (and ADR 0871's T, not run again: question 1) |
| "remedied without loosening the case" | KK3's assertions (spec lines 93 and 94: no `.pv-pop`, the focus on the row) unchanged since ADR 0850; RX'' on main; KK8 (lines 87, 91, 92) | R1, R3 |
| "KK3 then passes alone in at least 10 runs" | KK3 alone, `--project=electron` | R3 |
| "in at least 5 whole npm test runs, every one with KK3 passing" | whole `npm test` | R8 |

The brief's further rows: KK8 and the other provenance specs (R1, R4, R5, R9), the unit test KK5d (R7a), every committed
mutation patch applying (R11).

## Environment of every run

All runs are made in this worktree's `apps/studio-web` (its own `npm ci`, no junction) on this registration's commit, or in
the copies `m1` to `m3` below. For every run: `RCFD_BIN`, `RCFD_MCP_BIN` and `RCFD_RUNNER_BIN` unset (as ADR 0871
amendment 3); `CARGO_TARGET_DIR=E:\projects\cfd\w49i-work\f1004-kk3-remedy-unamended-scratch\target`, which holds
`rcfd-cli`, `rcfd-runner`, `rcfd-mcp` and `rcfd-workspace` built in release from this tree with `CARGO_BUILD_JOBS=8`, so
`npm run package:dir` packages that engine and the tests find it through `checkoutRelease`; `RCFD_F447_BENCH` on that
folder's `release\examples\f447_bench.exe`. No added load (other agents' work runs as it does). Each run is logged in the
scratch folder with its exit code, the CPU load in per cent at start and end, free memory and its duration, by a script
in the form of ADR 0871's `run3.sh`. Each registered run is made once. The order: R6; one `npm run build && npm run
package:dir` in the worktree; R1, R3, R4, R5, R7; R8 to R10 (each whole run builds and packages itself); R11; then the
copies (R2, MX2, MX3). R11's `verify_patch` builds a mutated package in the worktree, so it comes after every worktree
run.

## Checks

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1 | KK8 alone (`npx playwright test tests/e2e/provenance-unfocused-f1004.spec.ts --project=electron`), 10 runs | 1 passed in each of 10 | ADR 0871 R1; the brief ("KK8") | 10 of 10 | pass or fail | code verification |
| R2 | negative control: KK8 alone in copy `m1` with MX1'' applied (RX'' removed), built and packaged, 10 runs | KK8 failed in each of 10, with a popover ("residual of u") open after Escape | ADR 0871 R2; the brief ("RX'' removed, the failure shown") | 10 of 10 | pass or fail | code verification |
| R3 | KK3 alone (`tests/e2e/provenance-stall-f1000.spec.ts --project=electron`), 10 runs | 10 of 10 passed | F-1004's acceptance ("alone in at least 10 runs") | 10 of 10 | pass or fail | code verification |
| R4 | KK2 (`provenance-escape-f988.spec.ts`) and KK4 (`provenance-gap-f1000.spec.ts`) alone, 5 runs each | 5 of 5 each | ADR 0871 R4 | 5 of 5 | pass or fail | code verification |
| R5 | `provenance-f828.spec.ts` and `provenance.spec.ts` (e2e) alone, once | 0 failed | ADR 0871 R5 | 0 failed | pass or fail | code verification |
| R6 | `npm run typecheck` | exit 0 | ADR 0871 R6; rule 7 | exit 0 | pass or fail | code verification |
| R7 | the unit project (`npx playwright test --project=unit`), once | 0 failed | ADR 0871 R7; rule 7 | 0 failed | pass or fail | code verification |
| R7a | in R7's run: KK5d (`provenance-focus-f1000.spec.ts:142`) | passed | the brief ("the unit test KK5d"); ADR 0871 R7 | passed | pass or fail | code verification |
| R8 | whole `npm test`, 5 runs one after another | KK3 passed in each of 5 | F-1004's acceptance ("at least 5 whole npm test runs, every one with KK3 passing") | 5 of 5 | pass or fail | code verification |
| R9 | the same 5 runs: KK2, KK4, KK8, the e2e `provenance-f828` and `provenance`, the unit `provenance-f828`, `provenance`, `provenance-focus-f1000`, `provenance-record-f1000` | 0 failed in each of 5 | ADR 0871 R9 | 0 failed | pass or fail | code verification |
| R10 | the same 5 runs: exit status, counts, each failure outside the provenance specs by name | recorded | ADR 0871 R10; the lead's note (known flakes `a11y.spec.ts:427`, `commands.spec.ts:156`, `run-control.spec.ts:268`) | exit 0 or a known flake | not a limit | code verification |
| R11 | every committed `*.mutation.patch` of the repository (128 at this commit) applies to this work's last commit (`git apply --check`); MX1'' by `verify_patch`'s procedure (`git apply`, its `# expect-fail:` command from the repository root, `git apply -R`) | all apply; MX1''s command exits non-zero; `git status --short` empty after | rule 16; ADR 0871 R11; the lead's note | as limit | pass or fail | code verification |
| R12 | `cargo test -p rcfd-cli --release --test docs_site` | 0 failed | rule 7; the brief | 0 failed | pass or fail | code verification |
| R13 | `python scripts/roadmap_proposals.py check docs/roadmap/proposals/0881-F-1004.json` | exit 0 | rule 9; the lead's note | exit 0 | pass or fail | code verification |
| R14 | `python scripts/process_report.py --check`, last | no failure but a generated file not current | rule 7 | as limit | pass or fail | code verification |

A KK3 pass in R3 and R8 is its line in Playwright's list with no failure naming `provenance-stall-f1000.spec.ts`. A
failure in R8 outside the provenance specs decides only R10. The skipped tests of main are recorded as skipped and decide
nothing. No crate is touched, so `cargo fmt`, `clippy` and `--lib` are not rows. No limit changes after a run; no test is
ignored, skipped, removed, loosened or run again to pass; a miss is recorded with its number and cause.

## Negative control and mutations (rule 16)

R2 is the negative control. The mutations are ADR 0871's, written against RX'' as it is on main. Each is applied alone
(`git apply`) to a copy `mN` of this registration's commit (`git archive`, its own `npm ci`, no junction), built and
packaged there (`npm run build && npm run package:dir`, same environment), and checked by its runs. Caught means the
named test failed; any failure beyond it is recorded.

- **MX1''** (committed, `apps/studio-web/tests/e2e/provenance-unfocused-f1004.spec.mutation.patch`, its first line
  `# expect-fail: cd apps/studio-web && npm run build && npm run package:dir && npx playwright test tests/e2e/provenance-unfocused-f1004.spec.ts --project=electron`):
  RX'''s branch removed. Copy `m1`; R2's 10 runs. Expected: KK8 fails each time ("residual of u" open). Also R11.
- **MX2''**: RX'' forgets the popover in place of closing it (`opened.close();` in RX'''s branch replaced by
  `opened = null;`). Copy `m2`; KK8 alone once. Expected: KK8 fails ("iterations" left open).
- **MX3''**: RX'''s focus test widened back to RX's: `(document.activeElement === null || document.activeElement === document.body)`
  replaced by ``!document.activeElement?.closest(`${PALETTE}, ${POPOVER}`)``. Copy `m3`; the unit spec
  `tests/unit/provenance-focus-f1000.spec.ts --project=unit` once and KK8 alone once. Expected: KK5d fails, KK8 passes.

The patches of MX2'' and MX3'' are made with `git diff` in the copies and kept in the scratch folder.

## Size

Size (agent): done; 0; 1 (R8's five whole npm test runs); 1; 90000

## Decision rule

**Done** for F-1004 if R1 to R9 and R11 to R14 each hold in their registered run, with no amendment of this
registration, R2 shows the failure in each of 10, and MX1'', MX2'' and MX3'' are each caught by their named test (MX3''
by KK5d). **Partial** otherwise: on any miss, any amendment, or any row not run. This is the brief's rule.

## Not covered

- ADR 0871's trace row T is not run again: it was a run on the tree before any remedy, and its outcome T-1 stands as
  recorded there with no amendment of the row (its deviation was in the counting script only). Whether a fresh trace is
  wanted is question 1.
- Why the dialog loses the focus to no element just before k1 (as ADR 0871).
- The packaged installers; Linux.

## Open questions for the maintainer

1. Scope of the trace clause. Options: (a) the clause "shown by a registered trace" stands on ADR 0871's T (run once,
   T-1, its row not amended) and R2 here; (b) a further registration re-runs T on a copy of the tree before RX with ADR
   0871's `trace_f1004.py` (up to 6 whole runs, about 90 minutes). Recommendation: (a); the brief lists the rows to run
   again and T is not among them. Not taken by this work (rule 6, a question of scope): left open.
