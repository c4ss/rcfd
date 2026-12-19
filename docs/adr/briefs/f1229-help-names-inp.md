# Brief: F-1229 (lead, 2026-12-18)

Size (lead): todo; 1; 0; 1; 16039

/goal Name the CalculiX suffix .inp in the help of rcfd check-mesh and convert and in the unknown-mesh-format message, as an additive edit in its own commit.

## What is asked

- The item is F-1229 in `docs/roadmap.json`; its acceptance there is the target. Registration ADR 1237 first and alone,
  naming every check and limit before any run.
- The maintainer already said yes to F-1138's two help lines (2026-12-17); this help edit is of the same kind but still goes in its own commit, listed in your report.
- Never edit an existing test, golden or hash table without it being its own commit listed for the maintainer; never
  re-record `baseline_hashes`; defaults keep their bits.
- The machine is busy with the lead's push checks: CARGO_BUILD_JOBS=2, your own target directory under
  `E:/projects/cfd/w49i-work/f1229-help-names-inp-scratch`, check free RAM first. Never `taskkill` cargo; stop only what you started.
- `rustfmt --check` every tracked .rs file of each touched crate (`cargo fmt -p` fails here with os error 206);
  `git apply --check` every tracked `*.mutation.patch` (two are known stale: canvas-f1150.spec and
  overset_fingerprints_adr0748); `python scripts/process_report.py --check`.
- Write the roadmap proposal `docs/roadmap/proposals/1237-F-1229.json` (base = your branch's base commit; gap one line,
  at most 500 characters). You do not write `docs/roadmap.json`.
- One hosted gate (gate.yml, windows-latest, 4 shards) at the end if any Rust source or test changed; hand back
  WAITING ON GATE with the run id. Push nothing but the gate branch. No commit trailers.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
