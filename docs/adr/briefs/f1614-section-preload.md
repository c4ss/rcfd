# Brief: F-1614, a preload on a bolt in the solid case file

Branch: bolt-preload
Items: F-1614
ADR: 1697
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 101941

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal The acceptance of F-1614, as quoted in ADR 1697, in code that compiles with its tests; the tests run hosted.

1. A cut section through a body, by a surface set or by a plane within a named body, with a given force.
2. The bolt is tightened to the force first. The section is then locked at the length found while the loads of the case act, so the report gives the force under load.
3. Several bolts, a linear body, with the ties and contacts of F-1576. What does not go together is refused at its key.
4. Registration first: limits from the tolerance table before the code, and a planted fault. Name the published method; textbooks and papers only.
5. General features only, in code, tests and names.
6. The branch stands on `solid-bodies` (F-1576). No pull request before 1526 and F-1576 are in main. No test on the lead's machine.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1677-f1576-registration-several-bodies-ties-and-contact-in-the-solid-case-file.md 11678
- crates/rcfd-api/src/solid_case/bodies.rs 27750
- crates/rcfd-fem/src/mpc.rs 16000
- crates/rcfd-fem/src/mesh.rs 12000
- crates/rcfd-fem/src/contact.rs 18000
