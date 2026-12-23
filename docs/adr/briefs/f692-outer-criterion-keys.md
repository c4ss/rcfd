# Brief: F-692 (lead, 2026-12-23)

Branch: f692-outer-criterion-keys
Items: F-692
ADR: 1388
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 77121

Written down by the agent from the lead's message of 2026-12-23, which is the order.

## Goal

/goal The case keys solver.outer_tolerance and solver.outer_scale_window reach the outer-iteration criterion of the transient solver bit for bit, existing cases keep hash, text and bits, and Taylor-Green from a case file with the key and rhie_chow.step_consistent is second order in time.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/0617-f550-registration-non-vanishing-outer-criterion-scale.md 31767
- docs/adr/0458-f536-registration-outer-iteration-criterion.md 29315

Then, as needed, ADR 0451, ADR 1382 (branch f1313-time-order) and the item's entry in `docs/roadmap.json`.

## Task

- The item is F-692 in `docs/roadmap.json`; its acceptance there is the target. Base lead-batch17-1223 a018fda6e.
- The maintainer approved the additive golden edit on 2026-11-18: new keys as additional rows in the schema golden, key tables
  and case-hash tables only. Anything else in an existing test: stop and give the lead the exact text.
- The keys are left out of the settings hash at their defaults; existing cases keep hash, text and bits.
- A row of its own: Taylor-Green from a case file with the new key and `rhie_chow.step_consistent` reaches order 1.9 or more, and
  the docs say what it costs in outer iterations. F-1313 (ADR 1382) shows why: BDF2 reads 2.02 with settled outer iterations.
- Say whether the keys of F-1293 and F-1298 touch the same tables. Count the two inventory rows on the base; the lead corrects sums.
- 2 build jobs, 2 test threads, own CARGO_TARGET_DIR; no builds while the lead announces a Studio phase. Nothing is pushed.
