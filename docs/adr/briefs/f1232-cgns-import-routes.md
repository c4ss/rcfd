# Brief: F-1232 (lead, 2026-12-18)

Size (lead): todo; 1; 0; 1; 16039

/goal Route a .cgns mesh through the case tree, the command line's mesh import and the Studio's mesh import to rcfd_io::cgns, bit for bit equal to read_file, with the reader's refusals reaching each route.

## What is asked

- The item is F-1232 in `docs/roadmap.json`; its acceptance there is the target. Registration ADR 1242 first and alone,
  naming every check and limit before any run.
- Clean-room: no CGNS library source or vendor documentation; the public SIDS and file-mapping standard only. No public CGNS sample file is committed (terms unclear): build test files in the tests. The registry rows for CGNS stay NotSupported with their limit note unless a real CGNS-library file is read; do not edit w27c_registry.rs. Studio work also follows docs/studio-guardrails.md; additive inventory rows are allowed by the maintainer's standing answer of 2026-12-17.
- Never edit an existing test, golden or hash table without it being its own commit listed for the maintainer; never
  re-record `baseline_hashes`; defaults keep their bits.
- Other agents are building: CARGO_BUILD_JOBS=4, your own target directory under
  `E:/projects/cfd/w49i-work/f1232-cgns-import-routes-scratch`, check free RAM first. Never `taskkill` cargo; stop only what you started.
- `rustfmt --check` every tracked .rs file of each touched crate (`cargo fmt -p` fails here with os error 206);
  `git apply --check` every tracked `*.mutation.patch` (two are known stale: canvas-f1150.spec and
  overset_fingerprints_adr0748); `python scripts/process_report.py --check`.
- Write the roadmap proposal `docs/roadmap/proposals/1242-F-1232.json` (base = your branch's base commit; gap one line,
  at most 500 characters). You do not write `docs/roadmap.json`.
- One hosted gate (gate.yml, windows-latest, 4 shards) at the end; hand back WAITING ON GATE with the run id. Push
  nothing but the gate branch. No commit trailers.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
