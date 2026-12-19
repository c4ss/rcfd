# Brief: F-1196 (lead, 2026-12-18)

Size (lead): todo; 1; 0; 1; 16039

/goal Build the job that applies merged roadmap proposals on main (statuses, follow-up numbers, pages, ledger line) as a script with tests, and its workflow file, without enabling any write to main.

## What is asked

- The item is F-1196 in `docs/roadmap.json`; its acceptance there is the target. Registration ADR 1240 first and alone,
  naming every check and limit before any run.
- The lead's manual steps it replaces: scripts/roadmap_proposals.py apply --start N, the category lists of scripts/roadmap_progress.py, process_report.py --write, roadmap_progress.py, render_roadmap.py, roadmap_milestones.py. For question 2 of ADR 1144 take the ADR's recommended option and record that it is the lead's standing instruction, not a maintainer answer. The workflow is committed with its trigger as workflow_dispatch only (dry run by default); turning it on for pushes to main, and anything about branch settings, is the maintainer's. The two-real-merges part of the acceptance cannot be met here: hand back partial and say so.
- Never edit an existing test, golden or hash table without it being its own commit listed for the maintainer; never
  re-record `baseline_hashes`; defaults keep their bits.
- The machine is busy with the lead's push checks: CARGO_BUILD_JOBS=2, your own target directory under
  `E:/projects/cfd/w49i-work/f1196-apply-proposals-job-scratch`, check free RAM first. Never `taskkill` cargo; stop only what you started.
- `rustfmt --check` every tracked .rs file of each touched crate (`cargo fmt -p` fails here with os error 206);
  `git apply --check` every tracked `*.mutation.patch` (two are known stale: canvas-f1150.spec and
  overset_fingerprints_adr0748); `python scripts/process_report.py --check`.
- Write the roadmap proposal `docs/roadmap/proposals/1240-F-1196.json` (base = your branch's base commit; gap one line,
  at most 500 characters). You do not write `docs/roadmap.json`.
- One hosted gate (gate.yml, windows-latest, 4 shards) at the end if any Rust source or test changed; hand back
  WAITING ON GATE with the run id. Push nothing but the gate branch. No commit trailers.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
