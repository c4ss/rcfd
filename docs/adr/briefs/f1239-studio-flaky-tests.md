# Brief: F-1239 (lead, 2026-12-20)

Size (lead): todo; 1; 0; 1; 16039

/goal Find the cause of each intermittently failing Studio Playwright test named in F-1239 and fix it, so the packaged suite passes in at least 5 consecutive local runs and the studio-web job passes on both systems in at least 3 consecutive hosted runs of one commit.

## What is asked

- STRICT (maintainer, 2026-12-20): the acceptance of the item in `docs/roadmap.json` as rewritten in the lead's commit
  after 4d11a634c replaces every weaker number in this brief. Every count is N of N with retries 0; a re-run counts as a
  failure; no limit is amended after the first run; anything missed makes the item partial, never done. Register the
  exact numbers of the acceptance, not lower ones.
- The item is F-1239 in `docs/roadmap.json`; its acceptance there is the target. Registration ADR 1244 first and alone,
  naming every check and limit before any run.
- Success is: (1) a table with one row per named test giving its cause from a trace or log, the fix and the commit;
  (2) at least 5 consecutive green local runs of `npm test` in apps/studio-web; (3) at least 3 consecutive green hosted
  runs of the studio-web job on ubuntu-24.04 and windows-latest on one commit. A test whose cause is in the product is
  fixed in the product. A test you cannot make stable is reported with its failure rate over a registered number of
  runs, not skipped.
- The timing specs fail under load: record CPU load and free RAM beside every counted local run, and do not count a run
  made while another heavy job ran. Another agent (F-1240) makes at most two local full runs today.
- Start from the failure logs: `E:/projects/cfd/w49i-work/push-batch8.log`, `push-batch10.log`, CI runs 50275313811
  and 50516826428 on main. F-992 (traces kept on failure) is open; you may turn tracing on locally.
- Never edit an existing test, golden, hash table, another item's mutation patch or a workflow step without it being
  its own commit listed for the maintainer with the reason; never re-record `baseline_hashes`; defaults keep their bits.
  No assertion is weakened, no test skipped or removed, and no timeout raised without the measurement that justifies it.
- The machine is short of memory (about 2 GB free on 2026-12-20; a WSL VM that is not yours holds 46 GB, leave it):
  check free RAM before each heavy step, CARGO_BUILD_JOBS=2, your own target directory under
  `E:/projects/cfd/w49i-work/f1239-studio-flaky-tests-scratch`. Never `taskkill` cargo; stop only what you started.
- `git apply --check` every tracked `*.mutation.patch`; `python scripts/process_report.py --check` (the page
  `docs/adr/index.md` not current is the lead's).
- Write the roadmap proposal `docs/roadmap/proposals/1244-F-1239.json` (base = your branch's base commit; gap one line,
  at most 500 characters). You do not write `docs/roadmap.json`.
- Hosted runs: push only a branch named `gate/f1239-studio-flaky-tests` and dispatch workflows on it; open no pull request, post no comment,
  push nothing else. If a workflow cannot be dispatched on a branch, stop and report. Hand back WAITING ON CI with the
  run ids when you wait on a hosted run. No commit trailers. If a tool call is denied, stop and report it; do not work
  around it.
- Report: what success meant, the measured numbers against each registered limit, every commit that needs the
  maintainer, what you did not check.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
