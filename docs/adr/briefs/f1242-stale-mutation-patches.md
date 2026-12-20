# Brief: F-1242 (lead, 2026-12-20)

Size (lead): todo; 1; 0; 1; 16039

/goal Refresh apps/studio-web/tests/e2e/canvas-f1150.spec.mutation.patch and crates/rcfd-fv/tests/overset_fingerprints_adr0748.mutation.patch so each applies on main, keeps the fault its ADR describes and is caught by its expect-fail command, and add a check with no exception list that every tracked mutation patch applies.

## What is asked

- STRICT (maintainer, 2026-12-20): the acceptance of the item in `docs/roadmap.json` as rewritten in the lead's commit
  after 4d11a634c replaces every weaker number in this brief. Every count is N of N with retries 0; a re-run counts as a
  failure; no limit is amended after the first run; anything missed makes the item partial, never done. Register the
  exact numbers of the acceptance, not lower ones.
- The item is F-1242 in `docs/roadmap.json`; its acceptance there is the target. Registration ADR 1247 first and alone,
  naming every check and limit before any run.
- Success is: (1) both patches pass `git apply --check`; (2) for each, the old and new patch side by side showing the
  same fault in the same function, the expect-fail command run once on the mutated tree failing for the registered
  reason, and the unmutated test passing; (3) a check that fails when any tracked `*.mutation.patch` does not apply,
  wired where `push_main.py` or the pull-request check already verifies patches, with its own self-test.
- Each refreshed patch is its own commit for the maintainer (approved in principle on 2026-12-18: each is shown before
  merge). The canvas-f1150 expect-fail needs one run of one Playwright spec, not the whole suite.
- If the mutated code no longer exists, do not invent a new fault: report what the ADR's fault was and what replaced
  the code, with a recommendation.
- Never edit an existing test, golden, hash table, another item's mutation patch or a workflow step without it being
  its own commit listed for the maintainer with the reason; never re-record `baseline_hashes`; defaults keep their bits.
  No assertion is weakened, no test skipped or removed, and no timeout raised without the measurement that justifies it.
- The machine is short of memory (about 2 GB free on 2026-12-20; a WSL VM that is not yours holds 46 GB, leave it):
  check free RAM before each heavy step, CARGO_BUILD_JOBS=2, your own target directory under
  `E:/projects/cfd/w49i-work/f1242-stale-mutation-patches-scratch`. Never `taskkill` cargo; stop only what you started.
- `git apply --check` every tracked `*.mutation.patch`; `python scripts/process_report.py --check` (the page
  `docs/adr/index.md` not current is the lead's).
- Write the roadmap proposal `docs/roadmap/proposals/1247-F-1242.json` (base = your branch's base commit; gap one line,
  at most 500 characters). You do not write `docs/roadmap.json`.
- Hosted runs: push only a branch named `gate/f1242-stale-mutation-patches` and dispatch workflows on it; open no pull request, post no comment,
  push nothing else. If a workflow cannot be dispatched on a branch, stop and report. Hand back WAITING ON CI with the
  run ids when you wait on a hosted run. No commit trailers. If a tool call is denied, stop and report it; do not work
  around it.
- Report: what success meant, the measured numbers against each registered limit, every commit that needs the
  maintainer, what you did not check.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
