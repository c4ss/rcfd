# Brief: F-1254 (the lead's message of 2026-12-22)

The lead gave this work by message; the agent filed it here word for word before the registration. The lead gave no size: the fifth value is
the sum of the reading list, which the agent wrote; the others are open.

Branch: f1254-rigid-region-stiffening
Items: F-1254
ADR: 1352
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): not given; not given; not given; not given; 69742

## Goal

/goal Read the item's full acceptance in docs/roadmap.json and meet it: an opt-in adds to the pre-stressed, buckling and rotating analyses the second-order term of the loads that act on a rigid set. Derive the term in the ADR from first principles or an open reference you name, and check it against closed forms (for example a rigid tip mass on a beam in tension, compression and rotation) with limits registered before the run. Defaults stay bit-identical.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1280-f1121-registration-a-rigid-element-set-of-the-solid-case.md 33593
- docs/adr/1307-f1074-registration-solid-keys-in-the-schema.md 20110

## The message

> Next item: F-1254 "Stress stiffening of a rigid region: the geometric stiffness of the loads a rigid set carries", ADR 1352, new branch and worktree f1254-rigid-region-stiffening off be2bcb4f1 (batch 13; it holds your F-1074).
> /goal Read the item's full acceptance in docs/roadmap.json and meet it: an opt-in adds to the pre-stressed, buckling and rotating analyses the second-order term of the loads that act on a rigid set. Derive the term in the ADR from first principles or an open reference you name, and check it against closed forms (for example a rigid tip mass on a beam in tension, compression and rotation) with limits registered before the run. Defaults stay bit-identical.
> A new case key changes the solid schema digests in existing tests: if you need one, do NOT re-record anything; list the exact edits for the maintainer, and prove them in a scratch copy later.
> Order: brief filed with my words, registration committed alone before any code, then code, tests with at least one negative control, mutation patches. WRITE ONLY: do not compile or run, the machine is full; I give the build word. No edits of existing tests, goldens or baseline_hashes. No push. F-1238 and f1307-held-main-keys wait for the maintainer; leave both untouched.
