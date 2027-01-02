# Brief: F-1843, a steady run with a gas can be saved and carried on (lead, 2027-01-02)

Branch: f1843-saved-state-of-a-gas
Items: F-1843
ADR: 1899
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-02
Size (lead): not given; not given; not given; not given; 89511

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

/goal F-1843: a steady run with fluid.density = "ideal_gas" in low_mach mode writes its state and is carried on with the bits of the uninterrupted run.

## Reading list

- crates/rcfd-api/src/vd.rs 29071
- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- docs/adr/1395-f1317-registration-restart-files-of-laminar-runs-that-hold-their-whole-state.md 40949

## Task

> A user's complaint. A steady simplec run with an ideal gas and k_omega_sst says that it cannot be restarted, names the very run as supported, and writes no state. Wanted: --checkpoint, --checkpoint-every, the state at the end, --restart-from and --continue-from for steady gas runs, simple and simplec, laminar and k_omega_sst, with and without heated walls; N iterations against N/2, file, N/2 with the same bits in fields, monitors and reports at 1 and 2 threads; a wrong file refused or named as with constant density; files of constant density unchanged bit for bit; the warning names the setting that is the reason. Not in this item: runs in time with a gas, the compressible mode. No default and no result changes; a planted fault; no existing test edited.
