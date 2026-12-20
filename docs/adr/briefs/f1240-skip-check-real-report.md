# Brief: F-1240 (lead, 2026-12-20)

Size (lead): todo; 1; 0; 1; 16039

/goal Show the ci.yml step 'no test skipped but the registered ones' on a real Playwright report of the packaged suite from Windows and from Linux, with every skip accounted for by name, and get one hosted run on each system to reach and pass the step.

## What is asked

- STRICT (maintainer, 2026-12-20): the acceptance of the item in `docs/roadmap.json` as rewritten in the lead's commit
  after 4d11a634c replaces every weaker number in this brief. Every count is N of N with retries 0; a re-run counts as a
  failure; no limit is amended after the first run; anything missed makes the item partial, never done. Register the
  exact numbers of the acceptance, not lower ones.
- The item is F-1240 in `docs/roadmap.json`; its acceptance there is the target. Registration ADR 1245 first and alone,
  naming every check and limit before any run.
- Success is: (1) the step's script, taken unchanged from ci.yml, exits 0 on a real JSON report from each system and
  its output is quoted; (2) a table naming every skip of those reports and its class; (3) it exits 1 on the same report
  with one unlisted skip added; (4) one hosted studio-web run per system where the step ran (not skipped) and passed.
  If the real report shows skips the step refuses, do not change the list: report each one with its reason and a
  recommendation, as its own proposed commit for the maintainer.
- The step only runs after a green Playwright step, and the suite is flaky (F-1239, another agent, is fixing that).
  Re-running failed hosted jobs is allowed, at most 5 times per system. Locally make at most two full runs of the
  packaged suite, and prefer a report downloaded from a hosted run's artifact if one is uploaded.
- The Dependabot agent reported 15 skipped tests the step did not expect, before the fix of commit 3d8c69bb9; find
  out which they were.
- Never edit an existing test, golden, hash table, another item's mutation patch or a workflow step without it being
  its own commit listed for the maintainer with the reason; never re-record `baseline_hashes`; defaults keep their bits.
  No assertion is weakened, no test skipped or removed, and no timeout raised without the measurement that justifies it.
- The machine is short of memory (about 2 GB free on 2026-12-20; a WSL VM that is not yours holds 46 GB, leave it):
  check free RAM before each heavy step, CARGO_BUILD_JOBS=2, your own target directory under
  `E:/projects/cfd/w49i-work/f1240-skip-check-real-report-scratch`. Never `taskkill` cargo; stop only what you started.
- `git apply --check` every tracked `*.mutation.patch`; `python scripts/process_report.py --check` (the page
  `docs/adr/index.md` not current is the lead's).
- Write the roadmap proposal `docs/roadmap/proposals/1245-F-1240.json` (base = your branch's base commit; gap one line,
  at most 500 characters). You do not write `docs/roadmap.json`.
- Hosted runs: push only a branch named `gate/f1240-skip-check-real-report` and dispatch workflows on it; open no pull request, post no comment,
  push nothing else. If a workflow cannot be dispatched on a branch, stop and report. Hand back WAITING ON CI with the
  run ids when you wait on a hosted run. No commit trailers. If a tool call is denied, stop and report it; do not work
  around it.
- Report: what success meant, the measured numbers against each registered limit, every commit that needs the
  maintainer, what you did not check.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
