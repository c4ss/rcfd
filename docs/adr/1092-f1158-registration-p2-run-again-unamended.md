# ADR 1092: F-1158 registration: P2 run again, unamended

Status: **REGISTERED 2026-12-05, written before any run of its checks.** No code, test or docs file is changed by this
work. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead, on the lead's word of 2026-12-05
under rule 13 (a follow-up of F-1158 with no acceptance clause of its own, registered under that item). It answers the
brief `docs/adr/briefs/f1158-inspect-mesh-new-families.md` ([the brief](briefs/f1158-inspect-mesh-new-families.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1158-inspect-mesh-new-families`, at 8f772d233 (`8f772d2339d0da985981bb62e6521621505d76bc`). Scratch folder
`E:/projects/cfd/w49i-work/f1158-inspect-mesh-new-families-scratch` (this work's files under its `a1092`).

Size (agent): done; 0; 0; 0; 20000

## Why

[ADR 1088](1088-f1158-registration-inspect-mesh-on-every-build-family-of-main.md) decided **partial**: every check was met
and each of its seven mutations was caught, but its check P2 (every committed `*.mutation.patch` applies) needed its
amendment 1. The first run's scratch script handed the patches to `git apply --check -` through a text-mode pipe, which
on Windows writes CR LF; the amendment hands them as bytes. The lead accepted ADR 1088 as partial, its D1 against
75f4174e6 as registered, and ADR 1074's question 1 as option (a), on the maintainer's standing instruction. This
registration runs P2 as amended once more, with no amendment, and checks that the code under test is the code of ADR
1088's run. ADR 1074 ([ADR 1074](1074-f1158-registration-inspect-mesh-on-every-build-family-and-solid-only-files.md))
is the item's first registration.

## What was read

AGENTS.md, the rules (version 6) and the brief, in this conversation; ADR 1088 (written here) with its amendment 1 and
addenda; the scratch script `a1088/p2b.py` of the corrected run.

## Checks (rule 14)

`<C>` is 5ad6c20ff (`5ad6c20ff4852ae61c0fc0f952791cde2636723c`), the code of ADR 1088's run; `<R>` the commit of this
registration.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| P2 | for every file `git ls-files '*.mutation.patch'` lists at `<R>`, its bytes after its first line handed as bytes to `git apply --check -` in a `git archive` of `<R>` extracted into the new folder `a1092/src` (the script `a1092/p2.py`, a copy of `a1088/p2b.py`) | every patch applies except `apps/studio-web/tests/e2e/canvas-f1150.spec.mutation.patch`, the one the lead names as known not to apply; any other that does not apply is a miss | ADR 1088 P2 as its amendment 1 corrected it (rule 16; the lead's word of 2026-12-05) | 1 known | 1 | code verification |
| N1p | `git diff --name-only <C> <R> -- crates apps` | empty: no file under `crates/` or `apps/` differs from `<C>` | the lead's word (the code under test is the code of ADR 1088's run) | empty | 1 | unchanged default output |

**The run**, each command once: N1p by its command, then P2 by its script, both after the commit of this registration.
After addendum 1: `python scripts/roadmap_proposals.py check --at 8f772d2339d0da985981bb62e6521621505d76bc --start 1162
docs/roadmap/proposals/1092-F-1158.json`, `cargo test -p rcfd-cli --release --test docs_site` (this ADR's links) and
`python scripts/process_report.py --check` (reported; only a generated file that is not current may fail).

## Decision rule

**done** for F-1158 if P2 and N1p are met in their one run with no amendment of this ADR; **partial** otherwise, naming
the check that missed.

## Not covered

Everything else of ADRs 1074 and 1088, whose results stand as recorded there.

## Addendum 1: results (2026-12-05)

Written by Claude Opus 5.5 (`claude-opus-5-5`) after the runs; nothing above is changed. Commits: the registration
fc056f8ce (alone, before any run), then this addendum with `docs/roadmap/proposals/1092-F-1158.json`. Each check was
run once, with no amendment.

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| P2 | every patch applies except canvas-f1150's | 258 patches listed at fc056f8ce; 257 apply; the one that does not is `apps/studio-web/tests/e2e/canvas-f1150.spec.mutation.patch` ("patch failed: apps/studio-web/src/renderer/canvas/Canvas.tsx:360") | met | code verification |
| N1p | empty | `git diff --name-only 5ad6c20ff fc056f8ce -- crates apps` lists nothing | met | unchanged default output |

Deviations: none. Not run: nothing registered was left out. No process is left running.

Actual size: done; 0; 0; 0; 20000.

### Decision

By the registered rule: **done**. P2 and N1p were met in their one run with no amendment of this ADR. With ADR 1088's
other checks and mutations as recorded there, F-1158 is complete.

### For the lead: roadmap entries

> Status of F-1158: done.

> ADR 1092, 2026-12-05, done: ADR 1088's check P2 as its amendment 1 corrected it, run again with no amendment on the code of ADR 1088's run (no file under crates/ or apps/ differs from 5ad6c20ff): 257 of 258 committed mutation patches apply as bytes, the one that does not being canvas-f1150's, the known one; with ADR 1088's other checks met and 7 of 7 mutations caught, F-1158 is done.

The same entries are `docs/roadmap/proposals/1092-F-1158.json`.
