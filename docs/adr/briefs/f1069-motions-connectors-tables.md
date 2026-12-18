# Brief: F-1069 (lead, 2026-12-18)

Size (lead): todo; 1; 0; 1; 16039

/goal Add the optional [motions] and [connectors] tables and [mesh.sliding] motion = to the case tree, with tree-equals-library, bit-for-bit prescribed-motion, and load-refusal checks of the acceptance.

## What is asked

- The item is F-1069 in `docs/roadmap.json`; its acceptance there is the target. Registration ADR 1241 first and alone,
  naming every check and limit before any run.
- F-1065 and F-1066 are on main (solved rotation on a sliding interface, explicit). Data model: ADR 0941. New case keys need rows in apps/studio-web/capabilities/inventory.json: regenerate with `npm run capabilities` and RCFD_BIN pinned to your own build; additive rows and appended enum values are allowed by the maintainer's standing answer of 2026-12-17, anything that removes, renames or retypes is not.
- Never edit an existing test, golden or hash table without it being its own commit listed for the maintainer; never
  re-record `baseline_hashes`; defaults keep their bits.
- Other agents are building: CARGO_BUILD_JOBS=4, your own target directory under
  `E:/projects/cfd/w49i-work/f1069-motions-connectors-tables-scratch`, check free RAM first. Never `taskkill` cargo; stop only what you started.
- `rustfmt --check` every tracked .rs file of each touched crate (`cargo fmt -p` fails here with os error 206);
  `git apply --check` every tracked `*.mutation.patch` (two are known stale: canvas-f1150.spec and
  overset_fingerprints_adr0748); `python scripts/process_report.py --check`.
- Write the roadmap proposal `docs/roadmap/proposals/1241-F-1069.json` (base = your branch's base commit; gap one line,
  at most 500 characters). You do not write `docs/roadmap.json`.
- One hosted gate (gate.yml, windows-latest, 4 shards) at the end; hand back WAITING ON GATE with the run id. Push
  nothing but the gate branch. No commit trailers.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
