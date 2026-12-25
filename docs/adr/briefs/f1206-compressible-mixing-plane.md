# Brief: F-1206 (lead, 2026-12-24)

Branch: f1206-compressible-mixing-plane
Items: F-1206
ADR: 1483
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not given; not given; not given; not given; 144972

The lead gave this work as a message, not as a file; the agent filed it here. The reading list is the agent's. It also read parts of `crates/rcfd-fv/src/compressible.rs`, `crates/rcfd-fv/src/compressible_bc.rs`, `crates/rcfd-api/src/sim.rs` and of the text of NASA/TM-1998-206613.

## Goal

/goal An opt-in case key couples the compressible mixed-out state and the inlet characteristic of ADR 1108 to the compressible solver between an outlet patch and an inlet patch, and conserves mass and total enthalpy per band.

## Reading list

- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1108-f126-registration-compressible-mixed-out-state-rothalpy-and-downstream-velocity.md 31525
- crates/rcfd-fv/src/mixing_plane.rs 46637
- crates/rcfd-api/src/mixing_run.rs 20587
- crates/rcfd-api/src/comp.rs 28904

## Open points of the partial dependency F-126 that touch this item

- "ADR 1108's compressible mixed-out state and rothalpy in the solver (F-1206)": this item is that point, for the absolute frame.
- MRF on a bladed passage, and hub and shroud that fail the MRF revolution check (F-1193): the compressible solver has no rotating frame at all, so a turning row cannot be run with it and the rothalpy of ADR 1108 D2 has no user. Not part of this item; it stays open in F-126.
- The entropy check of ADR 1108 held only on equal band areas: this item has to treat unequal areas, because the static pressure is now absolute.

## Task

> Items 13 and 21 still wait for the maintainer (item 45); meanwhile a new item for you: F-1206, ADR 1483: "Compressible mixing plane coupled to the compressible solver: ADR 1108's mixed-out state and ..."; read the whole entry, notes and dependencies in docs/roadmap.json (say which open points of partial dependencies touch you) and any earlier work (git log --all --grep F-1206). F-1093 (rotor-stator recipes, branch f1093-rotor-stator-recipes) works on meshes for such pairs: do not change its files.
> Rules: brief and registration committed alone first, every limit registered before its run, reading list under 194023 bytes; clean-room, open references cited, no numbers from memory; new behaviour opt-in, defaults keep their bits; no edit of an existing test, golden or mutation patch (additive inventory rows and appended enum values allowed); all *.mutation.patch checked with --check at the end; at least two mutations; a miss stays on record with its limit; "no failure that the base does not have"; proposal JSON; hand-back with tip, what is not proven and questions with a recommendation. New branch f1206-compressible-mixing-plane in a new worktree from lead-batch20-1223 (if the name exists, add -2), own CARGO_TARGET_DIR, at most 2 build jobs and 2 test threads, one cargo command at a time; long runs on a hosted gate branch of your own. No other push.
