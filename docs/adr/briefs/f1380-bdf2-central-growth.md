# Brief f1380-bdf2-central-growth: BDF2 with central convection at a small viscosity

Branch: f1380-bdf2-central-growth
Items: F-1380
ADR: 1471
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not stated; not stated; not stated; not stated; 165089

Filed by the agent with the lead's words; the lead's message gave no size and no reading list. The last value of the size is the sum of the reading list, which the agent wrote.

## Goal

/goal Meet the acceptance of F-1380 as it stands under Task.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1455-f1276-registration-the-limit-of-two-pressure-correctors.md 23751
- docs/adr/1286-f1047-registration-bdf2-on-the-sliding-mesh.md 22028
- docs/adr/1182-f207-registration-decaying-isotropic-turbulence-against-comte-bellot-corrsin.md 25156
- docs/adr/1184-f207-diagnosis-channel-les-step-time.md 23201
- crates/rcfd-fv/src/convection.rs 27682
- crates/rcfd-fv/src/ddt.rs 19317
- crates/rcfd-fv/tests/two_corrector_limit_f1276.rs 9613

## Task

F-1380, ADR 1471: "BDF2 with central convection at a small viscosity grows with any number of pressure correctors"; proposed in docs/roadmap/proposals/1455-F-1276.json.

Acceptance: Every limit not stated here is registered in the ADR before the run. For the order case of ADR 1286 with nu 1e-5 at rest the cause of the growth with BDF2 (ADR 1455: from a Courant number of 0.29 with piso and 1.35 with 3 outer iterations, unchanged by eight correctors, gone with upwind convection or 10 outer iterations) is isolated by switching one term at a time, among them the flux that carries the momentum. Either a change behind an option keeps it bounded at a Courant number of 1 without losing second order in time, or a warning or the docs name the limit and the settings. Defaults keep their bits.

The lead's additions: LES and unsteady fan runs use BDF2 with central or nearly central convection at small viscosity. The docs say plainly which shipped cases and recipes run in this range (channel LES, fan noise, rotor cases) and whether they show the growth; a recorded result that is affected goes to the maintainer as a finding, with no change to it. Look first at how the convecting flux is taken to the new time level (lagged or extrapolated), at the time term in the Rhie-Chow flux with BDF2 coefficients, and at the first BDF2 step after the Euler start; one term at a time, each shown by a test that switches it alone. A one-dimensional or small-matrix stability analysis of the scheme as coded would be good evidence; open literature may be cited, clean-room as always.

Local machine: at most 1 build job and 2 test threads; heavy runs on a hosted gate branch of its own, at most 2 jobs at a time. Brief and registration committed alone first; no edit of an existing test, golden or mutation patch; every *.mutation.patch checked at the end; proposal JSON; hand-back with tip and what is not proven. No push except the gate branch.
