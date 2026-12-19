# Brief: F-1231 (lead, 2026-12-18)

Size (lead): todo; 1; 0; 1; 16039

/goal Make the HDF5 reader give the stored fill value (or zeros) for unallocated chunks under each chunk index of ADR 1212, checked against arrays built from the specification.

## What is asked

- The item is F-1231 in `docs/roadmap.json`; its acceptance there is the target. Registration ADR 1239 first and alone,
  naming every check and limit before any run.
- The replacement of refusal R3's existing test rows is an existing-test edit: its own commit, waits for the maintainer; keep the reader change and new tests separate from it. Clean-room: the public HDF5 file format specification only.
- Never edit an existing test, golden or hash table without it being its own commit listed for the maintainer; never
  re-record `baseline_hashes`; defaults keep their bits.
- The machine is busy with the lead's push checks: CARGO_BUILD_JOBS=2, your own target directory under
  `E:/projects/cfd/w49i-work/f1231-hdf5-fill-value-scratch`, check free RAM first. Never `taskkill` cargo; stop only what you started.
- `rustfmt --check` every tracked .rs file of each touched crate (`cargo fmt -p` fails here with os error 206);
  `git apply --check` every tracked `*.mutation.patch` (two are known stale: canvas-f1150.spec and
  overset_fingerprints_adr0748); `python scripts/process_report.py --check`.
- Write the roadmap proposal `docs/roadmap/proposals/1239-F-1231.json` (base = your branch's base commit; gap one line,
  at most 500 characters). You do not write `docs/roadmap.json`.
- One hosted gate (gate.yml, windows-latest, 4 shards) at the end if any Rust source or test changed; hand back
  WAITING ON GATE with the run id. Push nothing but the gate branch. No commit trailers.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
