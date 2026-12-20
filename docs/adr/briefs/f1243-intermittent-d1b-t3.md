# Brief: F-1243 (lead, 2026-12-20)

Size (lead): todo; 1; 0; 1; 16039

/goal Reproduce and name the cause of the intermittent failure of scripts/test_gate_selection_f1186.py d1b and of analysis_setup_f1123 t3_a_mode_whose_case_is_absent_is_refused, fix each, and show at least 50 consecutive passes under the reproducing condition.

## What is asked

- STRICT (maintainer, 2026-12-20): the acceptance of the item in `docs/roadmap.json` as rewritten in the lead's commit
  after 4d11a634c replaces every weaker number in this brief. Every count is N of N with retries 0; a re-run counts as a
  failure; no limit is amended after the first run; anything missed makes the item partial, never done. Register the
  exact numbers of the acceptance, not lower ones.
- The item is F-1243 in `docs/roadmap.json`; its acceptance there is the target. Registration ADR 1248 first and alone,
  naming every check and limit before any run.
- Success is: for each test (1) a condition under which it fails on demand, or a measured failure rate over a
  registered number of runs if it cannot be forced; (2) the cause named in the code; (3) the fix; (4) at least 50
  consecutive passes under that condition, and for d1b also a pass on a shallow merge-ref checkout as the pull-request
  check makes it (fetch-depth as in pr-check.yml, a merge commit as `gh pr update-branch` adds).
- d1b: on pull request 44 (head 4d6889601, run 50295037059, first attempt) the rendered plan held a
  `python -c import json,...` command where `cargo metadata --no-deps ...` was expected; it passed on re-run and locally.
  Earlier defects of the same job: a missing `yaml` module, and `git show 3fd054ea0` in a shallow checkout.
- t3: failed once in `E:/projects/cfd/w49i-work/push-batch10c.log` (line 12262) and in hosted gate run 49988511271;
  it was reported fixed on main before that. Look for shared temporary paths, process ids or run order.
- If a fix needs an edit of either existing test, that edit is its own commit for the maintainer.
- Never edit an existing test, golden, hash table, another item's mutation patch or a workflow step without it being
  its own commit listed for the maintainer with the reason; never re-record `baseline_hashes`; defaults keep their bits.
  No assertion is weakened, no test skipped or removed, and no timeout raised without the measurement that justifies it.
- The machine is short of memory (about 2 GB free on 2026-12-20; a WSL VM that is not yours holds 46 GB, leave it):
  check free RAM before each heavy step, CARGO_BUILD_JOBS=2, your own target directory under
  `E:/projects/cfd/w49i-work/f1243-intermittent-d1b-t3-scratch`. Never `taskkill` cargo; stop only what you started.
- `git apply --check` every tracked `*.mutation.patch`; `python scripts/process_report.py --check` (the page
  `docs/adr/index.md` not current is the lead's).
- Write the roadmap proposal `docs/roadmap/proposals/1248-F-1243.json` (base = your branch's base commit; gap one line,
  at most 500 characters). You do not write `docs/roadmap.json`.
- Hosted runs: push only a branch named `gate/f1243-intermittent-d1b-t3` and dispatch workflows on it; open no pull request, post no comment,
  push nothing else. If a workflow cannot be dispatched on a branch, stop and report. Hand back WAITING ON CI with the
  run ids when you wait on a hosted run. No commit trailers. If a tool call is denied, stop and report it; do not work
  around it.
- Report: what success meant, the measured numbers against each registered limit, every commit that needs the
  maintainer, what you did not check.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
