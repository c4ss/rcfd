# Brief: F-1841, a gas with one temperature everywhere and its residual (lead, 2027-01-02)

Branch: f1841-gas-of-one-temperature
Items: F-1841
ADR: 1897
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-02
Size (lead): not given; not given; not given; not given; 43421

The lead gave this work as a message; the agent filed it here in its own words. The reading list is the agent's. `varden.rs`, `simple.rs` and `vd.rs` were searched and read in parts.

Registration: [ADR 1897](../1897-f1841-registration-a-gas-with-one-temperature-everywhere.md).

## Goal

A settled run of a gas with the same temperature everywhere can end as converged with a key that exists, and a run without the key names it.

## Reading list

- docs/adr/1565-f1428-registration-a-residual-norm-that-knows-what-rounding-can-resolve.md 25835
- docs/adr/1875-f1819-registration-a-velocity-component-that-is-zero-and-the-residual.md 11785
- crates/rcfd-api/src/at_rest.rs 5801

## Task

First find out whether `solver.residual_norm = "balance"` reaches the energy equation of the gas. If it does not, extend it to that residual, and the notice of F-1819. No new key and no changed default; results and exit codes without the key stay. It stacks on the requests of F-1819 and F-1836.
