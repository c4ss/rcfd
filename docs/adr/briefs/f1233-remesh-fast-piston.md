# Brief: F-1233 (lead, 2026-12-18)

Size (lead): todo; 1; 0; 1; 16039

/goal Make local remeshing keep the smallest mean ratio at or above 0.2 after every step and event on ADR 1165's fast piston stroke (T = 4) through the case tree, with ADR 1165's other limits still met and ADR 0215's T = 16 checks unchanged.

## What is asked

- The item is F-1233 in `docs/roadmap.json`; its acceptance there is the target. Registration ADR 1243 first and alone,
  naming every check and limit before any run.
- F-305 is on main (ADR 1165). Algorithms from published literature or first principles only, sources named in the ADR. If the limit cannot be met, report the measured smallest ratio and the cause; do not move the limit.
- Never edit an existing test, golden or hash table without it being its own commit listed for the maintainer; never
  re-record `baseline_hashes`; defaults keep their bits.
- Other agents are building: CARGO_BUILD_JOBS=4, your own target directory under
  `E:/projects/cfd/w49i-work/f1233-remesh-fast-piston-scratch`, check free RAM first. Never `taskkill` cargo; stop only what you started.
- `rustfmt --check` every tracked .rs file of each touched crate (`cargo fmt -p` fails here with os error 206);
  `git apply --check` every tracked `*.mutation.patch` (two are known stale: canvas-f1150.spec and
  overset_fingerprints_adr0748); `python scripts/process_report.py --check`.
- Write the roadmap proposal `docs/roadmap/proposals/1243-F-1233.json` (base = your branch's base commit; gap one line,
  at most 500 characters). You do not write `docs/roadmap.json`.
- One hosted gate (gate.yml, windows-latest, 4 shards) at the end; hand back WAITING ON GATE with the run id. Push
  nothing but the gate branch. No commit trailers.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
