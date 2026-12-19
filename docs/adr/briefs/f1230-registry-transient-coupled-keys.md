# Brief: F-1230 (lead, 2026-12-18)

Size (lead): todo; 1; 0; 1; 16039

/goal Add the transient/coupled interface keys of ADR 1109 to the conditions of the registry entries mr_steady, mr_alg and mixing_plane, with no other record edited.

## What is asked

- The item is F-1230 in `docs/roadmap.json`; its acceptance there is the target. Registration ADR 1238 first and alone,
  naming every check and limit before any run.
- If a feature_registry test pins those three records, the edit of that pinned record is an existing-test edit: its own commit, waits for the maintainer.
- Never edit an existing test, golden or hash table without it being its own commit listed for the maintainer; never
  re-record `baseline_hashes`; defaults keep their bits.
- The machine is busy with the lead's push checks: CARGO_BUILD_JOBS=2, your own target directory under
  `E:/projects/cfd/w49i-work/f1230-registry-transient-coupled-keys-scratch`, check free RAM first. Never `taskkill` cargo; stop only what you started.
- `rustfmt --check` every tracked .rs file of each touched crate (`cargo fmt -p` fails here with os error 206);
  `git apply --check` every tracked `*.mutation.patch` (two are known stale: canvas-f1150.spec and
  overset_fingerprints_adr0748); `python scripts/process_report.py --check`.
- Write the roadmap proposal `docs/roadmap/proposals/1238-F-1230.json` (base = your branch's base commit; gap one line,
  at most 500 characters). You do not write `docs/roadmap.json`.
- One hosted gate (gate.yml, windows-latest, 4 shards) at the end if any Rust source or test changed; hand back
  WAITING ON GATE with the run id. Push nothing but the gate branch. No commit trailers.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
