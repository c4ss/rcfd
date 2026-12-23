# Brief: F-1327 (lead, 2026-12-23)

Branch: f1327-backwards-sector
Items: F-1327
ADR: 1398
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 1; 1; 16039

The lead gave this work in two messages, not as a file; the agent filed them here. The lead's words stand under "Task"; the size line and the reading list are the agent's, in the form of [the briefs](README.md).

## Goal

/goal A case whose motion turns a periodic rotor sector backwards, by any amount and with reversals, runs and equals the mirrored forward case to round-off; a case that turns forwards keeps every bit; check and run agree.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341

## Task

> Next and urgent, because it hits users on Windows too: F-1327, "A periodic rotor sector that turns backwards runs", ADR 1398, deps F-1191 or the item of the periodic sliding interface as you find fit. Acceptance: a case whose motion turns a periodic rotor sector backwards, by any amount, from round-off to several pitches, at the start and by a reversal in the middle of the run, with prescribed and solved motion, Euler and BDF2, runs; its result equals the mirrored case turned forwards within a registered round-off limit (mirror the geometry, not only the sign); mass and momentum of the seam at round-off; a rotor at rest whose angle is +-5e-162 runs on both systems; cases that turn forwards keep every bit; `rcfd check` and the run never disagree: whatever stays impossible is refused by check at the key. First find the cause (I expect a wrap of a negative angle or a floor/modulo in the pairing) and every other place with the same pattern: named interface pairs, planar sliders, overset, the lag estimate, the restart of such a run, the implicit partner, sector_as_annulus.
> At least three mutations. If an existing test would change, stop with the exact text.
> Base lead-batch18-1223 (it has F-1293), new branch f1327-backwards-sector; brief and registration alone before code. Local: 2 jobs, 2 threads, no builds in a Studio phase that I announce; one hosted Linux run of your new tests and of sliding_keep_flux_f1251 at the end. Set component_diagonal = "corrected" where your cases have symmetry planes.

> Agreed: new function for both signs, the forward ones untouched, no edit of an existing test; the texts of 1 to 6 go into the ADR as the maintainer's question (I number it 37). Two additions: (1) the refusal of a constant negative angular_velocity should tell the user that the same motion works as an angle_expression, if none of the six tests pins the message text; if one does, say it in the docs page instead. (2) Register a row in which the same backward motion is given as an expression and as a solved motion that starts forwards and reverses across an image change in both directions, and one where the angle stands exactly on a pitch boundary, from both sides.
