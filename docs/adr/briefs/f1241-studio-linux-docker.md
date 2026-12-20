# Brief: F-1241 (lead, 2026-12-20)

Size (lead): todo; 1; 0; 1; 16039

/goal Name the tests that fail in the workflow 'Studio Linux test (Docker)' on main with their cause, fix them, and show the workflow green in at least 2 consecutive hosted runs of one commit.

## What is asked

- STRICT (maintainer, 2026-12-20): the acceptance of the item in `docs/roadmap.json` as rewritten in the lead's commit
  after 4d11a634c replaces every weaker number in this brief. Every count is N of N with retries 0; a re-run counts as a
  failure; no limit is amended after the first run; anything missed makes the item partial, never done. Register the
  exact numbers of the acceptance, not lower ones.
- The item is F-1241 in `docs/roadmap.json`; its acceptance there is the target. Registration ADR 1246 first and alone,
  naming every check and limit before any run.
- Success is: (1) the failing tests named (3 of 395 e2e on d265e05c0, run 50610499441; the last five runs all failed)
  with the first commit on which each began to fail and its cause; (2) the fix; (3) at least 2 consecutive green hosted
  runs of `studio-linux-test.yml` on one commit. If a failure is one of F-1239's flaky tests, say so and leave it to
  that item; if the cause is the container and not the product, fix the container files.
- Do not run the packaged Playwright suite on Windows locally (F-1239 is measuring it). A local docker run is allowed
  only if at least 8 GB is free; otherwise use hosted runs.
- Never edit an existing test, golden, hash table, another item's mutation patch or a workflow step without it being
  its own commit listed for the maintainer with the reason; never re-record `baseline_hashes`; defaults keep their bits.
  No assertion is weakened, no test skipped or removed, and no timeout raised without the measurement that justifies it.
- The machine is short of memory (about 2 GB free on 2026-12-20; a WSL VM that is not yours holds 46 GB, leave it):
  check free RAM before each heavy step, CARGO_BUILD_JOBS=2, your own target directory under
  `E:/projects/cfd/w49i-work/f1241-studio-linux-docker-scratch`. Never `taskkill` cargo; stop only what you started.
- `git apply --check` every tracked `*.mutation.patch`; `python scripts/process_report.py --check` (the page
  `docs/adr/index.md` not current is the lead's).
- Write the roadmap proposal `docs/roadmap/proposals/1246-F-1241.json` (base = your branch's base commit; gap one line,
  at most 500 characters). You do not write `docs/roadmap.json`.
- Hosted runs: push only a branch named `gate/f1241-studio-linux-docker` and dispatch workflows on it; open no pull request, post no comment,
  push nothing else. If a workflow cannot be dispatched on a branch, stop and report. Hand back WAITING ON CI with the
  run ids when you wait on a hosted run. No commit trailers. If a tool call is denied, stop and report it; do not work
  around it.
- Report: what success meant, the measured numbers against each registered limit, every commit that needs the
  maintainer, what you did not check.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
