# Brief: F-1615, Coulomb friction for the contacts of the solid case file

Branch: contact-friction
Items: F-1615
ADR: 1698
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 67513

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal A registration and a plan of F-1615, as ADR 1698. No code until the lead has read it.

1. Method: augmented Lagrangian on the present surfaces, stick and slip.
2. The unsymmetric tangent, and which direct solver takes it.
3. Load steps and path dependence.
4. What the report says: the tangential force and the share that slips. Refusals. Size in pull requests.
5. Checks with closed forms: a block on a plane at and past the slip limit, a belt on a drum or a similar curved case, partial slip after Cattaneo and Mindlin if the Hertz mesh allows it.
6. General features only, in code, tests and names.

## Reading list

- docs/process/agent-rules.md 16513
- crates/rcfd-fem/src/contact.rs 34000
- crates/rcfd-fem/src/nonlinear.rs 9000
- docs/adr/0551-f623-registration-mortar-contactor-for-quadratic-faces.md 8000
