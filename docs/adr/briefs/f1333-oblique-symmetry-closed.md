# Brief: F-1333 (lead, 2026-12-23)

Branch: f1333-oblique-symmetry-closed
Items: F-1333
ADR: 1406
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 1; 2; 1; 16039

## Goal

/goal Meet the item's acceptance: a user can close symmetry and slip planes at any angle with one key, is told when an open one would lose flow, and the maintainer has a list to say yes or no to.

The end state is the report of the rules with the verdict of the registered rule, done or partial. A miss recorded as a miss meets the goal.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

Then ADR 1403 with its amendments, ADR 1194, `crates/rcfd-fv/src/pressure.rs` (`pressure_bc_with`), ADR 1393 (how SV306 is reached).

## Task, in the lead's words

First message, shortened: "F-1333, "Symmetry planes at any angle are closed", ADR 1406. Acceptance: your follow-up's text, and: Every limit not stated here is registered in the ADR before the run. In steady simple and simplec, and in piso, pimple, variable density, k-epsilon and SST, scalars and energy, the flux through a symmetry (and slip) plane is zero to round-off at any angle, in 2D and 3D, on a curved patch as well (each face its own normal); a turned case and the aligned one agree within a registered round-off limit with "corrected", and as closely as the frame allows with "averaged"; what a solver cannot do (coupled) stays refused by name; the mass balance over all patches is a check. Then two rows I want: (1) who was hit: list, by reading, every boundary type that uses the same path (slip walls, sector planes, far fields, moving and sliding meshes) and every tracked case and test with such a plane not along the axes, with the lost flow measured on each shipped one; since which commit. (2) should `rcfd check` or the end of a run report flow through a closed boundary? Propose it with its cost; do not build it here. [...] at least three mutations; hosted runs as before, at most two at a time; it shall go into batch 19 if it is ready in about three hours."

The correction, before registration:

> I wrote it as a repair of the default, and that is not mine to decide. The standing rule is that default results stay bit-identical [...]. So:
> (1) a case key closes oblique planes (follow the key of ADR 1194 if there is one that VOF already uses, so that there is one key and not two); at its default every case keeps its bits, also those with oblique planes; the key stays out of the hash at its default.
> (2) a set-up warning in `rcfd check`, at the run's start and in validate_case, for every face of type symmetry, slip, shear, partial_slip or marangoni whose normal is not along an axis, that names the lost flow as the danger and the key as the way out. If an existing test asserts an empty list for such a case, stop with its text.
> (3) for the maintainer, ready to say yes to: the list of shipped cases, tests, hashes and recorded values that move if the key became the default, with old and new numbers, and the patches held outside the branch, as F-738 does it.
> Everything else of the brief stands: all solvers, all angles, curved patches, the exact comparisons with the key on, the list of who is hit and since when, three mutations.

The standing rules are those of `docs/adr/briefs/f1271-wall-velocity-consumers.md`, section Task. Scratch folder: `E:/projects/cfd/w49i-work/f1333-oblique-symmetry-closed-scratch`.
