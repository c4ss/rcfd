# Brief: F-1503, turbulence in the variable-density solver (lead, 2026-12-27)

Branch: vd-turbulence
Items: F-1503
ADR: 1646
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 157827

The lead gave this work as a message; the agent filed it here, leaving out paths of the working machine. The reading list and its sum are the agent's.

## Goal

/goal F-1503 (E9 of the engine programme): the variable-density solver runs with a turbulence model. Step 1: ADR 1646 registered in a draft pull request, before any code. Step 2, after the lead's answer: the code in small stacked pull requests, every registered check with its result, no limit changed.

## Reading list

- AGENTS.md 1851
- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- docs/adr/1220-engine-milestone-scoping-record.md 41459
- docs/engine-project-breakdown.md 4273
- docs/adr/1628-f1524-plan-the-engine-programme-one-bore-then-three-cylinders.md 31152 (on the branch engine-programme-plan; section 2)
- crates/rcfd-api/src/vd.rs 21878
- crates/rcfd-turb/src/sst.rs 37723

The lead also asked for "the code of the variable-density solver and of the turbulence models" and the records that registered them. Beyond the files above that was ADR 0005, ADR 0009, `varden.rs`, `turb.rs`, `wall.rs` and `model.rs`, 244948 bytes more. With them the reading was 402775 bytes, above the reading limit.

## Task

> You build item F-1503 (E9 of the engine programme): turbulence in the variable-density solver. `crates/rcfd-api/src/vd.rs` refuses turbulence models today; everything 3D in the engine programme (moving bore, spray, flame) waits for this.
>
> STEP 1, registration only: ADR 1646, before any code, at most 300 lines: which form of the averaged equations (density-weighted averages; what is modelled, what is left out: pressure dilatation, dilatation dissipation, compression terms of k and omega under strong volume change, turbulent heat and species flux), which one or two models first (recommend; the model that the later engine work needs, not the easiest), wall treatment, which keys, what remains refused and with which words. Acceptance at least that of ADR 1220 E9; you may add, not loosen. Checks: with constant density the numbers of today's incompressible path to a registered tolerance; a manufactured solution with order for variable density; homogeneous turbulence under compression against its closed form, since an engine compresses; one published wall-bounded case with heat transfer from an open source that you open yourself; conservation of mass, energy and species; a planted fault. Say the cost of each hosted run beforehand. Hand back after step 1 with your registration pushed in a draft pull request, and wait for my answer.
>
> STEP 2, code in small stacked pull requests, after my answer.
>
> Clean-room: published open sources, opened by you and cited with page and equation; no vendor code or documentation, no source of GPL solvers. No test runs on the working machine; tests run in GitHub Actions through the draft pull request. Existing tests, goldens, mutation patches and `baseline_hashes.rs` are never edited; if one must change, prepare an exact patch and tell me. Defaults stay bit-identical. No new uses of the mesh builders: plain boxes or mesh files. Limits do not change after a run; name your model. An item is done only if no registered limit was missed or changed, otherwise partial.
