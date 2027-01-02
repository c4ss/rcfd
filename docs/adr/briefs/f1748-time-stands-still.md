# Brief: F-1748, a run whose time stands still ends with a message

Branch: f1748-time-stands-still
Items: F-1748
ADR: 1804
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; -; -; -; 46950

Given by the lead on 2026-12-31. A run with the density-based solver and layering does not end when the piston reaches the last layer: a lost night for a user.

- Find out first whether the time step goes to zero or something else loops.
- If the step goes to zero: a run whose step falls below a share of the time that is left ends with a message, for every solver and not only this one.
- Register first, then the cure.

## Reading list

- docs/adr/1795-f1739-registration-one-end-for-every-run-whose-moving-mesh-is-pressed-flat.md 11298
- crates/rcfd-api/src/comp.rs 35652
