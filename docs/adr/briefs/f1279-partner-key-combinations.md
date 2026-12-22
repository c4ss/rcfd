# Brief: F-1279 (lead, 2026-12-22)

Branch: f1279-partner-key-combinations
Items: F-1279
ADR: 1332
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 0; 0; 0; 85892

The lead gave this work in a message; the agent filed the part on F-1279 here, word for word, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Goal

/goal Each of the three combinations is either measured within its registered limit or refused by name at the key.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/adr/1286-f1047-registration-bdf2-on-the-sliding-mesh.md 22028
- docs/adr/1302-f1252-registration-k-and-omega-with-the-true-seams-at-the-new-level.md 15720
- docs/adr/1304-f1262-registration-bdf2-sliding-uniform-decay.md 15911
- docs/adr/1318-f1253-registration-the-case-key-of-the-implicit-periodic-partner.md 16194

## Task

Next: F-1279 (new, ADR 1332): the combinations that batch 11 makes possible in a case file and nobody has run. New worktree and branch f1279-partner-key-combinations off e35cf29f3. (a) time_scheme = "bdf2" with solver.periodic_partner = "implicit" on a sliding sector, laminar and SST: uniform flow through the sector kept, agreement of sector and full annulus, and the observed order in time not worse than without the key, each with a negative control; (b) periodic_partner = "implicit" with SST on a dynamic mesh (F-1259): the case against the library run, bit for bit, and the free stream; (c) bdf2 with the motion's implicit coupling, both keys in one file, against the library call. Take limits from ADRs 1286, 1302, 1304 and 1318 and register them before any run. If a combination misses, find out why; a refusal by name at the key is the fallback for a defect that has no small fix, not the first answer.
Write the registration, the item's acceptance (as a proposal text for me to enter) and the test file, but do not compile until I send word: CPU is at 100 %.
