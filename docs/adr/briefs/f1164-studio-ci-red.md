# Brief: F-1164 (lead, 2026-12-22)

Branch: f1164-studio-ci-red
Items: F-1164
ADR: 1289
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 1; 1; 1; 16039

## Goal

/goal The cause of the red studio-web job on main is named with evidence for runs.spec.ts G7 (F-1164), quiet-f995 E2/E3 on Linux and the canvas-f1150/f1151 pair; each product fault is fixed without editing an existing test, retrying, skipping or widening a timeout, each faulty test is reported with the smallest edit for the maintainer, and F-1164's own acceptance is met or its miss recorded.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a
miss meets the goal. Stop after 150 turns with what is missing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then, as needed, the ADRs named below and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-1164 in `docs/roadmap.json`; its acceptance there is the target. Worktree `E:/projects/cfd/rcfd/.claude/worktrees/f1164-studio-ci-red`, scratch folder
  `E:/projects/cfd/w49i-work/f1164-studio-ci-red-scratch`.
- Registration ADR 1289 first and alone, naming every check and limit before any run, each limit with its source.
- The hosted CI run on main (ci.yml, job studio-web) has been red on every run read since 2026-12-19, before and after the push of 2026-12-22, which changed no file under apps/. The logs are in your scratch folder: ci-50945293978.txt (05d0d919a, both systems) and job-<run>-<job>.txt (three earlier runs). Failing tests: (1) `tests/e2e/runs.spec.ts:231` G7, line 274 false after 10 s, on both systems in 50945293978 and in 50678731966: this is F-1164; (2) `tests/e2e/quiet-f995.spec.ts:371` E2 and E3, on Linux in every run: `page.screenshot` times out after 30 s; (3) `tests/e2e/canvas-f1150.spec.ts:167` line 301 on Windows in 50945293978, and its sister `canvas-f1151.spec.ts:193` on Windows in 50695948185; once each: a11y:280, run-control:197 and :268, responsiveness:260 in 50678731966 and 50516826428. Find the cause of each before changing anything: name it with evidence (trace, timestamps, engine log), and say whether the product or the test is wrong. A product fault is fixed in the Studio or the engine. A faulty existing test is NOT edited: report the file, the line, the reason and the smallest edit for the maintainer. No retry, longer timeout, skip or weaker check as a fix. The local machine runs other work at about 80 percent CPU, so a local pass or failure of a timing test proves little: use hosted runs for the evidence (find out how ci.yml or a single job of it can run on your own branch; push only branches named gate/f1164-<x>, keep the number of hosted runs small, and repeat a test within one run rather than starting many runs). A local run must not touch a Studio, engine or runner process you did not start. The order is G7, then quiet-f995, then the canvas pair; the single ones only if the same cause explains them. The item is F-1164; what you find about the others goes into the same ADR as separate parts with their own verdicts.
- If a registered key, reply field or design choice would break an existing test, stop at that step, build and check
  everything else, and report the test, the line and the options. Additive rows of apps/studio-web/capabilities/inventory.json
  and appended enum values are allowed (the maintainer's standing answer of 2026-12-17): regenerate with
  `npm run capabilities` and RCFD_BIN pinned to your own build. Additive schema golden rows are reported as "additive golden edit".
- Never edit an existing test, golden or hash table beyond what this brief names; never re-record `baseline_hashes`;
  defaults keep their bits. An edit this brief does name is its own commit and is listed in the report.
- About ten agents share the machine: release profile, `CARGO_BUILD_JOBS=2`, one cargo command at a time, CARGO_TARGET_DIR
  under your scratch folder. Before a build check the free memory
  (`powershell -NoProfile -c "(Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory/1MB"`, in GB): below 8 GB wait and
  look again. A command of more than two minutes runs in the background. Never `taskkill` cargo; stop only what you started.
- `rustfmt --check` on the tracked .rs files of each crate you touched (`cargo fmt -p` can fail here with os error 206), clippy of those
  crates with `-D warnings`, `git apply --check` on every tracked `*.mutation.patch`, `python scripts/process_report.py --check`.
- Roadmap proposal `docs/roadmap/proposals/1289-F-1164.json` (base = the commit your branch starts at; gap one line,
  at most 500 characters). New items are numbered by the lead. You do not write `docs/roadmap.json`.
- One hosted gate at the end: push HEAD to `gate/f1164-studio-ci-red` only, `gh workflow run gate.yml --ref gate/f1164-studio-ci-red -f os=windows-latest
  -f shards=4`, then hand back with the first line WAITING ON GATE and the run id. Do not poll it. Nothing else is pushed.
- No commit trailers. Do not merge into main and do not push to it.
