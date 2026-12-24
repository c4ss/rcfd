# Brief f325-linux-tet-records: Linux fingerprints for the F-306 checks

Branch: f857-linux-mesh-values
Items: F-325
ADR: 1458
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not stated; not stated; not stated; not stated; 158769

Filed by the agent with the lead's words; the lead's message gave a ceiling of 194023 bytes for the reading list and no other size. The last value of the size is the sum of the reading list, which the agent wrote. An earlier brief, `f325-tet-linux-fingerprints.md` (ADR 1104), was worked on an own branch that was never merged.

## Goal

/goal The 118 fold-free inputs of the F-306 sweep have fingerprints for x86_64 Linux, each made by the rule of ADR 0137, and a test compares them.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/0137-linux-gate-platform-values.md 14738
- docs/adr/0228-f306-registration-tetmesh-neighbour-link-panic-on-a-thin-box.md 29043
- docs/adr/1431-f1353-registration-a-restart-file-goes-from-one-system-to-the-other.md 14045
- docs/adr/1405-f1328-registration-the-default-tet-mesh-keeps-its-quality-limit.md 40170
- docs/adr/1444-f1342-registration-the-tet-mesher-repairs-where-the-refinement-runs-away.md 11837
- crates/rcfd-mesh/tests/tetmesh_fold_f306.rs 25832
- crates/rcfd-io/tests/tet_fold_f306.rs 8763

## Task

Items F-857 (ADR 1457), then F-325 (ADR 1458): Linux values of w49r_default_meshes_are_bit_identical beside the Windows values, and Linux fingerprints for the F-306 checks, each by the procedure of ADR 0137. The maintainer's decision on F-857 covers edits in fan01_hub_mesh_w49r and what the acceptance of F-857 names, nothing else in existing tests.

The tet mesher changed in batch 20 (F-1328, F-1342), so for F-325 use the inputs and mesher options the F-306 checks use today and say which. The finding of F-1353, that 12 fan constructions really differ between the systems, belongs into the registration. If the Linux values depend on the glibc version (WSL 2.35 against ubuntu-24.04), that decides which environment is the registered one: measure both.

One branch from lead-batch20-1223, one brief and one registration per item, each committed alone before its runs. One Linux and one Windows gate with `-f only` are allowed for both items together; the gate branch is deleted afterwards. All mutation patches are checked; mutations; a proposal JSON for both items. At most 2 build jobs and 2 test threads, one cargo command at a time.
