# Brief: F-1410, why the wall shear of the channel LES is too small (lead, 2026-12-26)

Size (lead): done; 0; 5; 0; 94912

/goal It is known which of at least three causes (subgrid constant, mesh, inflow or length before the station) moves the friction velocity of the channel LES most, each changed alone against the run of ADR 1496, or that none moves it by more than the scatter of the blocks; in a draft pull request with green hosted checks.

## What is asked

- ADR 1574, item F-1410, whose acceptance stands in `docs/roadmap.json`.
- The cost of one run first, from the record of ADR 1496. The lead is told before the start if the study needs more than 40 job
  hours; at most 2 jobs at a time; a run can go on from a saved file.
- Registered before any run: the causes and their size, how the scatter of the blocks is computed (blocks longer than the slowest
  movement), what each outcome means, and a balance by hand: is 3.4 percent a development length, a sampling error or a property
  of the scheme.
- A diagnosis: no default and no limit of ADR 1183 changes; no existing test, golden entry or planted fault is edited.

## Reading list

- AGENTS.md 1851
- docs/process/agent-rules.md 15042
- docs/adr/1183-f207-registration-inflow-outflow-channel-les.md 28877
- docs/adr/1184-f207-diagnosis-channel-les-step-time.md 23201
- docs/adr/1496-f1390-registration-channel-les-with-central-implicit.md 10868
- crates/rcfd-turb/tests/channel_les_f1390.rs 15073
