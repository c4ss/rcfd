# F-1792: a warning when tetrahedra stand at a wall with a wall function

Before a run, say that the speed of the flow itself can be far off when a wall function acts on cells of tetrahedra, or on a single layer of prisms with tetrahedra behind it. A warning only; no result changes. Registration: [ADR 1848](../1848-f1792-registration-a-warning-for-tetrahedra-at-a-wall-with-a-wall-function.md).

Size (lead): not given; not given; not given; not given; 17000

## Reading list

- crates/rcfd-api/src/upwind_gradient_opt.rs 5000
- crates/rcfd-api/src/setup_slips.rs 12000
