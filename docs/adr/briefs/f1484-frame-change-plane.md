# Brief: F-1484, a plane between a turning passage and a resting room changes the frame (lead, 2026-12-27)

Branch: f1484-frame-change-plane
Items: F-1484
ADR: 1612
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; 4; not given; 115416

The lead gave this work as a message; the agent filed it here. The reading list is the agent's. The 4 are job hours before the pull request.

## Goal

> Item F-1484 "A plane between a turning passage and a resting room changes the frame (frozen rotor)", own branch from current origin/main, own pull request, key off by default, every case without the key keeps its bits. Acceptance to register: every limit not stated here is registered in the ADR before the run. On the plane the absolute velocity, the pressure and the mass and momentum fluxes are continuous across the frames, in both directions of flow, also with backflow and swirl; checks with an exact answer first: air at rest in the room beside a turning passage without blades stays at rest, a solid-body and a free vortex pass the plane unchanged, mass and angular momentum in equals out to rounding; then one passage against the same flow in one frame. simple and simplec, k-omega SST and Spalart-Allmaras; what is not supported is refused by name (restart, transient, compressible if so). A planted fault (the sign or the omission of Omega x r) is caught. Compare with the mrf interface that ADR 0082 removed because it did not converge: say why this one should, and stop early if the same failure shows.

> The trap: first show with one short hosted run whether a rotating_frame zone that ends inside a mesh runs silently with a wrong velocity across its edge. If so, the set-up must refuse or warn of it in the same pull request, naming the new key; list shipped cases and tests that have such a zone, and if an existing test needs a line, hand it to me and do not edit.

> Hours: at most 4 job hours for F-1484 before the pull request. First registration and the trap, then code.

## Reading list

- docs/process/agent-rules.md 16513
- docs/process/pull-requests.md 8363
- crates/rcfd-fv/src/field.rs 9220
- crates/rcfd-fv/src/geometry.rs 12894
- crates/rcfd-fv/src/sources.rs 13125
- docs/adr/0008-mrf.md 17104
- docs/adr/0082-wave36c-rotating-frame-angular-momentum-source.md 38197
