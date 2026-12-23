# Brief: F-1223 (lead, 2026-12-23)

Branch: f1223-symmetry-diagonal-warning
Items: F-1223
ADR: 1385
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): not given; not given; not given; not given; not given

The lead gave this work in three messages, not as a file; the agent filed them here. The lead's words stand under "Task"; "[...]" marks what belongs to other work. The reading list and the goal line are the agent's, in the form of
[the briefs](README.md).

## Goal

/goal A segregated case whose symmetry-type planes slow the flow under the averaged diagonal is told so, by validate_case and at the start of the run; cases where it does not matter stay silent; no bit of any run changes.

## Reading list

- docs/process/agent-rules.md 14341
- docs/component-diagonal-default.md 18629
- docs/adr/0010-component-diagonal.md 7998
- docs/adr/1233-f1066-registration-solved-rotation-on-the-sliding-join-explicit.md 34474

## Task

> Your next item is F-1223, now urgent: a warning when a segregated case has symmetry-type boundaries with solver.component_diagonal = "averaged" (the default).
> Why now: F-1313 measured 20 % in velocity and 34 % in pressure on the block of ADR 1356 (sink 4 nu/(3 dz^2)); docs/component-diagonal-default.md has an SST half channel at -73 % bulk velocity. Today it is silent.
> Base: lead-batch17-1223 a018fda6e. New worktree and branch f1223-symmetry-diagonal-warning, own CARGO_TARGET_DIR. ADR 1385 (reserved); no new F id without asking. Brief and registration committed alone before code.
> Scope, my amendment of the acceptance (write it as "Amended 2026-12-23"; it only widens): besides transient piso/pimple also steady simple/simplec and the variable-density kernel, i.e. every kernel where the key acts and defaults to averaged; and all conditions that act on one velocity component (symmetry, shear, partial_slip, marangoni; read which others). Not for MRF zones (always corrected), VOF, coupled, density-based: verify each in the code, do not take it from the page.
> Code: SV304 is F-1293's (branch f1293-sector-exact-key), so use SV305. Same warning from validate_case and at the start of `rcfd run`, naming the patches, the key and the fix. The text says plainly what is wrong (flow along these planes is slowed as by a partial wall; smaller time steps do not help). Decide by measurement whether one level or a size estimate is right (the page says it is negligible at a coarse free-stream top at high Reynolds number): a warning that always fires there would be ignored. If you use an estimate such as nu/dz^2 against a flow scale, register it and its threshold before the runs, with cases on both sides.
> Also: solver.pressure_correctors consistent is refused with corrected (ADR 0214, sim.rs:2681); the text must then not recommend something that is refused.
> Bits: no default changes, every case keeps its bits. Existing tests and goldens stay as they are: packed_bed is a shipped case with symmetry walls, so look first which tests pin its warnings; if one would have to change, stop and tell me its exact text. Additive rows in the docs table of codes are fine.
> docs: case-schema.md (the key), component-diagonal-default.md (option 3 implemented). 2 jobs, 2 test threads; pause builds when I announce the Studio phase of the push run.

> New fact for F-1223: the maintainer approved F-738 ("corrected" as the default, guarded) on 2026-11-17, and agent [...] is now building it (ADR 1386, branch f738-corrected-diagonal, same base). F-1223 lands first and closes the gap until then. So write SV305 on the effective value of the key, not on "the key is missing": after F-738 it must fire only for a case that writes "averaged", without a change of your code. Tests set the key explicitly on both sides, plus one row for the case without the key that reads the schema's default instead of assuming it. Keep the change in rules.rs and the start of the run small; the other agent changes sim.rs, sim/adapt.rs and the schema default.

> (1) Option (a): build F-1223 now; keep the two filter lines as a patch in your scratch folder, not in a commit; I ask the maintainer. Both digests stay as recorded. In the hosted or local check run once with the patch (all green expected) and once without (exactly these two tests fail).
> (2) Size estimate accepted, level Da >= 0.01, not to be moved after the runs. Conditions for the registration: at least six cases with the measured difference averaged against corrected, on both sides of the level (block of ADR 1356, annulus of ADR 1233, half channel laminar and SST, packed_bed, a coarse free-stream top); rule: no case with a measured change above 1 % stays silent, and no case below 0.1 % warns; what lies between is reported, not judged. For turbulent through-flows, where the eddy viscosity at the start can be too low: include one such case, and if it is missed, use an estimate at the end of the run as a second look (a line in the run's log) or state it as a known gap; decide in the registration, before the run.
> (3) Leaving out Directed/Switched is fine, said in the docs. Where corrected is refused the text says so and names what the user can do (finer cells do not help; name the accuracy limit).
> Note: the landing of F-738 needs a fresh yes of the maintainer, so F-1223 must stand alone. Go: brief and registration alone, then code. cargo check freely, tests with 2 jobs, 2 threads.
