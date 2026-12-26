# Brief: F-1428, simplec with the compensated wall converges as far as without it (lead, 2026-12-25)

Branch: f1428-simplec-wall-stall
Items: F-1428
ADR: 1560
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-25
Size (lead): not given; not given; not given; not given; 186993

The lead gave this work as a message, not as a file; the agent filed it here afterwards. The reading list is the agent's.

## Goal

/goal The cause that holds the momentum residual at 3e-7 to 6e-7 in the sector of ADR 0117 with solver.simplec_wall_compensation is named and shown by a control that removes only it, and either the sector reaches 1e-10 with the key or it is shown why it cannot, in a draft pull request with green hosted checks.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1539-f1419-registration-simplec-with-a-body-force-comes-to-rest.md 20948
- docs/adr/0023-wave17a-convergence.md 33712
- crates/rcfd-fv/src/simple.rs 95949
- crates/rcfd-api/tests/revolved_sector_w45b.rs 21342

## Task

> 1. Read ADR 1539 and the acceptance of F-1428 in docs/roadmap.json first. Register the candidate causes with the run that would tell them apart before you run anything (a limit cycle in a lagged term, the compensation using a coefficient of another sweep than the pressure correction, the rotation source, the periodic pair, the solver tolerance).
> 2. The bits stay without the key; with the key they may change only if the cause demands it, and then say which registered results of ADR 1539 change.
> 3. The hosted machines are full: at most 1 job at a time, and at most 6 job hours in all.
> 4. One draft pull request. No existing test, golden entry or planted fault edited; the tests that pin counts are checked too. The default of the key is not the agent's decision; end with the list for the maintainer.
