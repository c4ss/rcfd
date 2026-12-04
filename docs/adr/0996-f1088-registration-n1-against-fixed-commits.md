# ADR 0996: F-1088 registration: ADR 0994's N1 run against fixed commits

Status: **REGISTERED 2026-12-04, written before any run of its check.** Before this text the check below was not run
against the commits it names. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the lead's answer of
2026-12-04 to question 2 of [ADR 0994](0994-f1088-registration-adr-0988-checks-run-again-unamended.md), under the brief
`docs/adr/briefs/f1088-build-mesh-unamended.md` ([the brief](briefs/f1088-build-mesh-unamended.md)), and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1088-build-mesh-unamended`, at
46e3299b4. Scratch folder `E:/projects/cfd/w49i-work/f1088-build-mesh-unamended-scratch`. A further registration of
F-1088 under rule 13; its parent is ADR 0994. Taken on the maintainer's standing instruction of 2026-11-26 as the rule-13
path, by the lead's answer.

Size (agent): done; 0; 0; 0; 5000

## The item and the decision it carries out

ADR 0994 ran ADR 0988's checks again unamended. Every row of the item's acceptance (C1 to C6, C7c, C8, C9b, C10b, G1, DE,
B1) was met in its one run and 8 of 8 mutations were caught; N1 missed because its command named `origin/main`, which the
lead's commit cd60ab93b moved during the run, so the diff also named two files that are not this work's. The lead's
answer: N1 is not read against another base after the fact; it is registered again here against fixed commits and run
once. ADR 0994's other rows are not run again; they are cited with their measured values (ADR 0994, Addendum 1).

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, at the start of this work; ADR 0994 in full (it is this work's
own record); the lead's answer of 2026-12-04. No outside source; none is needed.

## Checks

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| N1f | a10 | (i) `git diff --stat e965821f 46e3299b` names exactly `docs/adr/0994-f1088-registration-adr-0988-checks-run-again-unamended.md`, `crates/rcfd-mcp/tests/build_mesh_same_transform_f1088.rs` and `docs/roadmap/proposals/0994-F-1088.json`; (ii) `git diff --stat 46e3299b R`, R the commit of this registration, names exactly this ADR; (iii) `git apply --check` at 46e3299b of `crates/rcfd-mcp/tests/build_mesh_f1088.mutation.patch` without its first line passes | (i) these 3 files and none else; (ii) this file and none else; (iii) applies | rule 2; rule 3; rule 9; ADR 0994 N1 | as stated | 1 | unchanged default output |
| C1 to B1 | a1 to a10 | ADR 0994's rows C1 to C6, C7c, C8, C9b, C10b, G1, DE and B1, not run again: cited with their measured values from ADR 0994 Addendum 1 | each met as measured there | ADR 0994 (its limits, from ADR 0988) | met | 1 | unchanged default output |

**The run**, each command once, in the worktree, after the commit of this registration (R): `git diff --stat e965821f
46e3299b`; `git diff --stat 46e3299b R`; `git show 46e3299b:crates/rcfd-mcp/tests/build_mesh_f1088.mutation.patch` less
its first line piped to `git apply --check` at the worktree, which equals 46e3299b in every file the patch names (R
changes only this ADR). After the results commit: `cargo test -p rcfd-cli --release --test docs_site`; `python
scripts/roadmap_proposals.py check --start 1144 docs/roadmap/proposals/0996-F-1088.json`; `python
scripts/process_report.py --check`. The results commit (Addendum 1 and the proposal) comes after N1f and is not measured
by it.

**Defaults (rule 3).** No code, test, golden or hash table is touched; this work commits this ADR and its proposal file.

## Negative controls and mutations (rule 16)

None new. ADR 0994's MU1 to MU8 were caught, 8 of 8 (its Addendum 1); the committed patch is ADR 0988's.

## Decision rule

Done for F-1088 if N1f is met in its one run and ADR 0994's other rows stand as measured there (all met, defaults
bit-identical, 8 of 8 mutations caught); partial otherwise.

## Not covered

As ADR 0994.

## Addendum 1: results (2026-12-04)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Nothing above this addendum is changed, and this ADR was not amended. The
registration is 6456ea801, alone; N1f ran once after it.

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| N1f | (i) 3 files; (ii) this file; (iii) applies | (i) `crates/rcfd-mcp/tests/build_mesh_same_transform_f1088.rs`, `docs/adr/0994-f1088-registration-adr-0988-checks-run-again-unamended.md`, `docs/roadmap/proposals/0994-F-1088.json`, 634 insertions, nothing else; (ii) `docs/adr/0996-f1088-registration-n1-against-fixed-commits.md`, 57 insertions, nothing else; (iii) the patch applies | met | unchanged default output |
| C1 to B1 | each met as measured in ADR 0994 | ADR 0994 Addendum 1: C1 to C6, C7c, C8, C9b, C10b, G1, DE and B1 met in their one run with no amendment; defaults bit-identical; 8 of 8 mutations caught | met (cited, not run again) | unchanged default output |

Deviations: none. Not run: nothing registered was left out. The checks after this commit (`docs_site`, the proposal
check, `process_report.py --check`) are in the report to the lead.

Size (agent), actual: done; 0; 0; 0; 5000

### Decision

By the registered rule: **done**. N1f was met in its one run and ADR 0994's other rows stand as measured there.

### For the lead: roadmap entries

> Status of F-1088: done.

> ADR 0996, 2026-12-04, done: N1 of ADR 0994 registered again against fixed commits and run once: e965821f..46e3299b names only ADR 0994, its C7c test file and its proposal, and ADR 0996's commit only itself; with ADR 0994's rows as measured (every acceptance check met in one unamended run, the built file equal to the generator mesh on 18 cavity cases, defaults bit-identical, 8 of 8 mutations caught) F-1088 is done.
