# Brief: F-1244 (lead, 2026-12-20)

Size (lead): todo; 1; 0; 1; 16039

/goal Make every item-id pattern in the process scripts match ids of any length, so F-1021 is no longer read as F-102, with a self-test that fails on the base commit, and show the weekly report's priority count before and after.

## What is asked

- STRICT (maintainer, 2026-12-20): every count is N of N with retries 0; a re-run counts as a failure; no limit is
  amended after the first run; anything missed makes the item partial, never done. Register the exact numbers of the
  acceptance in `docs/roadmap.json`, not lower ones.
- The item is F-1244 in `docs/roadmap.json`; its acceptance there is the target. Registration ADR 1249 first and alone,
  naming the search, every check and every limit before any edit or run.
- Known instance (lead, verified on d265e05c0): `scripts/process_report.py` lines 1098 and 1100 match `F-(\d{3}) to
  F-(\d{3})` and `F-\d{3}`; the ontology-audit review found the weekly report shows 3 priority items not done where the
  true number is about 70. Do not assume these are the only ones: search `scripts/` and `.github/` for every fixed-width
  id pattern (also ADR numbers, if a pattern meant for any width is fixed at four) and list them.
- Fix the root cause in the shared code; keep the structure the scripts already have. Smallest complete change.
- Never edit an existing test, golden, hash table, mutation patch or workflow step without it being its own commit
  listed for the maintainer with the reason; never re-record `baseline_hashes`; defaults keep their bits.
- Check free RAM before heavy steps; your own scratch under `E:/projects/cfd/w49i-work/f1244-item-id-digit-width-scratch`.
  Never `taskkill` cargo; stop only what you started. No hosted runs are needed; push nothing.
- `python scripts/process_report.py --check` (the page `docs/adr/index.md` not current is the lead's); run the scripts
  self-tests (`python -m unittest discover -s scripts -p "test_*.py"`).
- Write the roadmap proposal `docs/roadmap/proposals/1249-F-1244.json` (base = your branch's base commit; gap one line,
  at most 500 characters). You do not write `docs/roadmap.json`. No commit trailers. If a tool call is denied, stop and
  report it; do not work around it.
- Report: what success meant, the measured numbers against each registered limit, every commit that needs the
  maintainer, what you did not check.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
