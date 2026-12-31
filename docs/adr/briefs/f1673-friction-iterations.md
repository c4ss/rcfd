# Brief: F-1673, friction iterations that hardly grow with the mesh (lead, 2026-12-31)

Branch: f1673-friction-iterations
Items: F-1673
ADR: 1755
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 241052

The lead gave this work as a message; the agent filed it here.

## Goal

A load step with friction takes more Newton iterations on a finer mesh. Wanted:

- first the cause: the tangent, points that change between sticking and sliding, or the updates;
- then the repair: iterations of a step nearly independent of the mesh on three sizes;
- the answers of today within the limits of the friction item, no looser tolerance, and runs without friction with equal bits;
- registration first, planted faults, no existing test edited, no test on the machine of the project.

## Reading list

- crates/rcfd-fem/src/contact.rs 137499
- crates/rcfd-fem/src/contact/friction.rs 40291
- crates/rcfd-fem/src/contact/keep.rs 16980
- docs/adr/1698-f1615-registration-coulomb-friction-for-the-contacts-of-the-solid-case-file.md 30391
- docs/adr/1743-f1661-registration-a-solid-run-can-be-stopped-and-continued.md 15891
