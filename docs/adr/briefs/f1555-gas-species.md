# Brief: F-1555, a gas of several species in the variable-density solver (lead, 2026-12-27)

Branch: f1555-gas-species
Items: F-1555
ADR: 1693
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 171428

The lead gave this work as a message; the agent filed it here. The reading list and its sum are the agent's.

## Goal

/goal F-1555 is registered in ADR 1693 with every check and limit, and handed back before any code.

## Reading list

- AGENTS.md 1851
- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- docs/adr/0005-variable-density-pressure-based.md 12196
- docs/adr/0009-transient-variable-density.md 26440
- docs/adr/1664-f1524-plan-fuel-flame-and-emissions.md 12209
- crates/rcfd-fv/src/varden.rs 76439
- crates/rcfd-api/src/vd.rs 22802

Beyond these: `crates/rcfd-reactor/src/mech.rs` (35079), `scalars.rs`, parts of `chemistry.rs`, ADR 1646, ADR 1663. With `mech.rs` alone the reading is 206507 bytes, above the reading limit.

## Task

> New item for you: F-1555, a gas of several species in the variable-density solver (docs/roadmap.json on origin/lead-batch41-1227, and ADR 1664, item 1). It is a general feature of rcfd, for mixing gases of any kind: no engine words in keys, code or texts. ADR number 1693.
>
> Base: origin/lead-batch41-1227 (pull request 1534, with your 1532 and the moving mesh of 1524 in it), because that changes the same solver.
>
> Order: brief and registration with every check and limit before any code; then the code; a case without species keeps every bit. Two pull requests are planned: propose where to cut, so that the first is of use alone. Say in the ADR what is refused at first (moving mesh, implicit coupling, mixing planes or whatever you find) and where the seam for reactions (F-1514) and droplets (F-1560) lies. The polynomials are those of rcfd-reactor. Published sources for the mixture rules, read and linked.
>
> Local only, noreply address, cargo check, clippy and fmt, no test run, no push. Hand back after the registration in at most 120 words, with questions that would change the design, and wait for my reading before the code.
