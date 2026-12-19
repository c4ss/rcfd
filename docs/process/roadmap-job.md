# The roadmap job

What `scripts/apply_proposals.py` and the workflow `.github/workflows/roadmap-apply.yml` do (ADR 1240, F-1196; the
process of [ADR 1144](../adr/1144-a-merge-request-process-scoping-record.md), step 4). The lead's side of a merge is
in [lead-process.md](lead-process.md); where this page and that one disagree before the maintainer has turned the job
on, that one applies.

## State

The workflow starts by hand only (`workflow_dispatch`) and is a dry run unless its box is unticked. It does not run
on pushes to main yet: that trigger, the job's right to push to main and the settings of main are the maintainer's
(ADR 1144, question 1). Until then the lead applies proposals as `lead-process.md` says.

## What a run does

    python scripts/apply_proposals.py run                 a dry run: prints what would change, writes nothing
    python scripts/apply_proposals.py run --write         writes, checks and commits; it never pushes
    python scripts/apply_proposals.py issues FILE         opens the issues of the refusals a run wrote with --refusals
    python scripts/apply_proposals.py check --base REV    the done/partial rule of the pull request's check

1. The range starts at the commit of the newest ledger line of kind `roadmap` (or `--before`) and ends at HEAD. The
   first run on main needs `--before`.
2. Every proposal file (`docs/roadmap/proposals/<ADR>-<item>.json`) the range added or changed is applied to
   `docs/roadmap.json`, one by one in the order of ADR and item: the status, the note entry, the gap, and the
   follow-up items, numbered from the next free number of the roadmap as it then stands. A follow-up is put in the
   category of its parent in `scripts/roadmap_progress.py`; the lead may move it.
3. The generated pages are rewritten (`process_report.py --write`, `roadmap_progress.py`, `render_roadmap.py`,
   `roadmap_milestones.py`), a ledger line of kind `roadmap` is appended, `process_report.py --check` must pass, and
   one commit is made. If the check fails, the tree is restored and nothing is committed.
4. A proposal that cannot be applied changes nothing and gets an issue: its item changed since its base
   (`stale-item`), its base is not on main, its item is unknown or in no category, or the file is malformed. The lead
   applies it by hand and notes the refusal in the item, or the proposal is corrected in a further pull request. A
   second proposal for one item in the same range is refused in this way.

## The rule for pull requests

Once the job runs on pushes to main, no pull request edits a status of `docs/roadmap.json` by hand: a work's verdict
goes in its proposal file, and the job is the only writer of statuses. The lead's own note entry, an answer of the
maintainer and a new item entered by the lead stay the lead's, on main.

## The done/partial rule

Not yet wired: the step of `pr-check.yml` described here was left out at merge (maintainer, 2026-12-19) until the
rule has an override; `scripts/apply_proposals.py check` runs by hand.

In the pull request's check (`pr-check.yml`, the job "required check") a proposal with status done is refused when
its ADR has a row of a results table whose "met" cell starts with no, miss, not met or fail, or a heading that starts
"Amendment" (or "Addendum N: amendment", "Addendum N: results of amendment"). The rule cannot tell an amendment that
followed agent rule 2 from one that did not, and it has no override yet (ADR 1240, question 1). What it reads and
what it cannot, with counts, is in ADR 1240.
