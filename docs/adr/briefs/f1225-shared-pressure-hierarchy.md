# Brief: F-1225 (lead, 2026-12-24)

Branch: f1225-shared-pressure-hierarchy
Items: F-1225
ADR: 1462
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 0; 68036

The lead gave this work in a message; the agent filed it here word for word, because no brief file was issued. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

The pressure matrix and its AMG hierarchy are built once per PISO step with periodic faces, with the same bits, and the channel step takes at most 0.85 of its time.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1184-f207-diagnosis-channel-les-step-time.md 23201
- docs/adr/1098-f1131-registration-amg-hierarchy-kept-while-the-matrix-bits-are-equal.md 25818

## Task

Next item: F-1225, ADR 1462: "One pressure matrix and AMG hierarchy per PISO step with periodic faces"; acceptance in docs/roadmap.json (hierarchy and CSR of the coupled branch built once per step and shared by the correctors and the initial residual; baseline_hashes and the F-207 channel tests unchanged bit for bit; the mean step of ADR 1184's R3 case at most 0.85 of the base's, back to back). Read ADR 1184 and docs/process/agent-rules.md first. This machine is busy, so take the timing for the verdict on hosted runners: base and branch in turns in the same job, several jobs, processor models recorded, the rule for the verdict registered before the run. The reuse must not survive a change of the matrix (moving mesh, changed time step, relaxation, an interface that turns): show by tests that such cases give the same bits as the base. New branch f1225-shared-pressure-hierarchy in a new worktree from lead-batch20-1223. Rules as before: registration alone first, reading list limit, no edit of an existing test, golden or mutation patch, at least two mutations (one of them a stale hierarchy), all mutation patches checked, proposal JSON, hand-back with tip and what is not proven. At most 2 build jobs and 2 test threads, own CARGO_TARGET_DIR; gate branches of your own, deleted afterwards; no other push.

The acceptance in docs/roadmap.json: In the coupled branch of the pressure solve the CSR and the AMG hierarchy are built once per step and shared by the correctors and the initial residual; baseline_hashes and the F-207 channel tests unchanged bit for bit; the mean step of ADR 1184's R3 case measured back to back with the base at most 0.85 of it (ADR 1184 expects 0.73 to 0.79).
