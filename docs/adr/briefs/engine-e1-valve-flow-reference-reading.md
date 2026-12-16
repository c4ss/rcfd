# Brief: E1 of ADR 1220, Valve-flow reference reading

Branch: engine-e1-valve-flow-reference-reading
Items: none
ADR: 1221
Rules version: 6
Model: Claude Opus 5.5
Issued: 2026-12-16
Size (lead): done; 0; 0; 1; 56859

Prepared by the scoping agent of ADR 1220 for the lead; the lead issues it. The item has no F-number yet: it is candidate E1 of ADR 1220, section "For the lead: roadmap entries", and the lead assigns the number when it applies the entries (write the number into your ADR name and test header once given; until then cite "candidate E1 of ADR 1220").

The rules are `docs/process/agent-rules.md`, version 6, in the repository; follow them exactly and cite them by that path and version. Worktree: `E:/projects/cfd/rcfd/.claude/worktrees/engine-e1-valve-flow-reference-reading`, on the branch `engine-e1-valve-flow-reference-reading`, which the lead makes at the commit that adds this brief; you start in it. Do not touch the main checkout or another worktree. Scratch folder: `E:/projects/cfd/w49i-work/engine-e1-valve-flow-reference-reading-scratch`.

## Goal

The lead starts your work as a background subagent, with this line as its prompt:

    /goal The brief docs/adr/briefs/engine-e1-valve-flow-reference-reading.md (candidate item E1 of ADR 1220, ADR 1221) is carried out on the branch engine-e1-valve-flow-reference-reading, checked out in E:/projects/cfd/rcfd/.claude/worktrees/engine-e1-valve-flow-reference-reading, and this conversation shows each of these with the command and its output: (1) AGENTS.md, docs/process/agent-rules.md (version 6) and the brief were read in full before any other work, and read again in full after any summary of the conversation; (2) `git log --reverse --stat <the brief's commit>..HEAD` shows the record of ADR 1221 and nothing outside the brief's list of owned files; (5) `python scripts/process_report.py --check` (only a generated file that is not current may fail) and a script that checks every relative link of the record, with their output; (6) `git status --short` is empty, nothing is merged, docs/roadmap.json, the ledger, goldens and existing tests are unchanged, and no process this work started is left running; (7) the last message is the report the brief asks for, with the head sha and the record's completeness: what was located and what was not. Stop before that, with the reason reported, where the brief or the rules say stop and report, or after 150 turns.

You run without a person to ask: an action you are denied is left undone and is in your report. End only processes you started. A command of more than two minutes runs in the background and is waited for. Name your model in your ADR.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 13702
- docs/adr/1220-engine-milestone-scoping-record.md 41459

Also, as needed: the public sources named in ADR 1220, "Public data", row Thobois: `https://cerfacs.fr/~cfdbib/repository/TR_CFD_05_92.pdf` and `https://arxiv.org/abs/2503.14977` (read in full), and any source they cite for the measurements (Graftieaux et al. 2001) that is openly readable; `docs/reference-data.md` for the form of a reference part; the `validation-data/manifest.json` entries for the form of a manifest entry.

## What the scoping record decided

ADR 1220 (a scoping record, not a maintainer decision) puts this work first in the engine milestone, stage 1. The acceptance, in full: Every dimension of the geometry (valve diameter, seat angle and width, stem diameter, lift, pipe and chamber diameters and lengths), the operating point (gas, mass flow, pressure drop, Reynolds number) and the measured Cd of the Thobois/Graftieaux axisymmetric valve, recorded with page, figure or equation from the CERFACS report TR/CFD/05/92 and arXiv 2503.14977; the conflict between the two sources' operating points resolved by a located statement or recorded as unresolved; one public definition of the tumble and swirl ratio read and located; the licence or terms of each source as stated there; no data file committed.

Registered run: none: a documents-only record. Run `python scripts/process_report.py --check` and a short script that checks every relative link of your ADR resolves; do not build `docs_site`. Nothing is built.

## Task

1. **Write the record**, a `record` (it registers no check, so no registration-before-code step applies), with each number, its location, and whether the two sources agree. Where a value is only in a figure, say so; digitise it only if the source's licence allows and record the digitising method and its reading uncertainty.
2. **If the lift or the operating point cannot be fixed** from the sources, say which E4 setups remain possible and recommend one as an open question.
3. The reference-data part follows rule 4.

Open questions for the maintainer, with options and a recommendation: any question of scope, and every step that needs the maintainer's word (rule 6).

Files you own: `docs/adr/1221-*-record.md`, `docs/reference-data.d/1221-engine-e1.part` (digitised numbers, if any, go in the part file with their figure number and the method, never in a data file). Existing tests, goldens and hash tables are not edited. No file another agent owns; if the work cannot be done without one, stop at that point and report the lines you need. Main may move while you work: register any check of the files you changed against fixed commits (your base and your head).

## Common to this work

A limit or a decision rule is registered before the run and is not changed after it; a result that misses is recorded as a miss with its number. No test is ignored, skipped, removed or quarantined to make a run pass. Clean-room: algorithms and reference values only from published sources that were read and that a page of the repository records with their citation (rule 4); vendor documentation is never a source. No third-party data file is committed: name the source, its terms as stated there and what would be fetched. Delete nothing outside your worktree and your scratch folder.

The lead merges. Do not merge. Commit messages are plain: no agent marker, no trailers. Rule 9: you do not edit `docs/roadmap.json`, `docs/milestones.json` or a generated page; you write your roadmap entries as quoted paragraphs and, once the lead has given the item its F-number, as the proposal file `docs/roadmap/proposals/1221-F-<n>.json`, checked with `python scripts/roadmap_proposals.py check`. Check every link of your ADR against the file it names before you commit: an ADR is append-only and a wrong link cannot be corrected.

## Report (under 450 words)

Your ADR's commit and the others; what was registered before the run; the registered run and its result against what was registered; mutations or negative controls; deviations; what was not run; every shared file or public signature changed; what the candidate item still lacks; open questions with options and a recommendation; the result of `python scripts/process_report.py --check`; the record's completeness: what was located and what was not.
