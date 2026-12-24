# Brief f857-linux-mesh-values: Linux values of w49r_default_meshes_are_bit_identical

Branch: f857-linux-mesh-values
Items: F-857
ADR: 1457
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not stated; not stated; not stated; not stated; 104707

Filed by the agent with the lead's words; the lead's message gave a ceiling of 194023 bytes for the reading list and no other size. The last value of the size is the sum of the reading list, which the agent wrote. An earlier brief, `f857-fan01-hub-mesh-linux-values.md` (ADR 1105), was worked on an own branch that was never merged.

## Goal

/goal The test w49r_default_meshes_are_bit_identical holds x86_64 Linux values beside its Windows values, each made by the rule of ADR 0137.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/0137-linux-gate-platform-values.md 14738
- docs/adr/1431-f1353-registration-a-restart-file-goes-from-one-system-to-the-other.md 14045
- docs/adr/1418-f1343-registration-a-full-gate-on-linux-weekly-and-before-a-release.md 16725
- docs/process/tolerances.md 2978
- crates/rcfd-api/tests/fan01_hub_mesh_w49r.rs 41880

## Task

Items F-857 (ADR 1457), then F-325 (ADR 1458): Linux values of w49r_default_meshes_are_bit_identical beside the Windows values, and Linux fingerprints for the F-306 checks, each by the procedure of ADR 0137. F-857 was entered on the maintainer's own decision; that covers adding Linux values beside the Windows ones in fan01_hub_mesh_w49r and what its acceptance names, nothing else in existing tests: no Windows value changes, baseline_hashes stays, no assertion is dropped. Moving the expected hashes of other test files into table files is not done; it is named as a question.

The finding of F-1353, that 12 fan constructions really differ between the systems, belongs into the registration. If the Linux values depend on the glibc version (WSL 2.35 against ubuntu-24.04), that decides which environment is the registered one: measure both. The draft pull request 19 is the maintainer's: read it, do not touch it.

One branch from lead-batch20-1223, one brief and one registration per item, each committed alone before its runs. One Linux and one Windows gate with `-f only` are allowed for both items together; the gate branch is deleted afterwards. All mutation patches are checked; mutations; a proposal JSON for both items. At most 2 build jobs and 2 test threads, one cargo command at a time.
