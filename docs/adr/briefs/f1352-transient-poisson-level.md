# Brief: F-1352 (lead, 2026-12-23)

Branch: f1352-transient-poisson-level
Items: F-1352
ADR: 1430
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 46161

## Goal

/goal A transient Poisson scalar without a fixed value keeps the mean of its start in every step, or is refused at its key.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1401-f1330-registration-a-steady-scalar-without-a-fixed-value-keeps-its-mean.md 30122

In ADR 1401 the finding is row T1. The base is lead-batch20-1223 at a16e85d69.

## Task, in the lead's words

> F-1352, ADR 1430, your own follow-up transient-poisson-level of ADR 1401 (title and acceptance as in docs/roadmap/proposals/1401-F-1330.json). New branch f1352-transient-poisson-level in a new worktree from lead-batch20-1223 (a16e85d69 or later; F-1330 is merged there). Same rules as before: brief and registration committed alone first; clean-room; no edit of an existing test, golden or mutation patch (test on origin/main = the maintainer's); defaults bit-identical except what the acceptance asks; mutations; proposal JSON; hand-back with tip and what is not proven. At most 2 build jobs and 2 test threads, one cargo command at a time, own CARGO_TARGET_DIR. No push.

The acceptance as proposed in `docs/roadmap/proposals/1401-F-1330.json`:

> A transient run with equation = "poisson" and no fixed value keeps the volume mean of its start to 1e-12 in every step, or is refused at its key if its sources do not balance; runs with a fixed value keep their bits. Today such a scalar falls from 0.5 to 1.4e-35 in 200 steps (ADR 1401, row T1).

## Standing limits

No edit of an existing test, golden or hash table; no re-recording of `baseline_hashes`; defaults keep their bits; no push,
no merge into main, no commit trailers.
