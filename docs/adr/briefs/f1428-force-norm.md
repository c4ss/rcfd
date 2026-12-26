# Brief: F-1428, a residual norm for flows that a force holds (lead, 2026-12-25)

Branch: f1428-force-norm
Items: F-1428
ADR: 1565
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-25
Size (lead): not given; not given; not given; not given; 166203

The lead gave this work as a message, not as a file; the agent filed it here afterwards. The reading list is the agent's.

## Goal

/goal A new value of solver.residual_norm judges a run with a force, buoyancy or rotation by the size of the terms that balance, so that all five of your cases that never converge with the key do converge on the right flow, and no run is called converged on a wrong one, in a draft pull request with green hosted checks.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1560-f1428-registration-why-the-momentum-residual-stalls-with-the-compensated-wall.md 14000
- docs/adr/0023-wave17a-convergence.md 33712
- crates/rcfd-fv/src/simple.rs 95949
- crates/rcfd-api/src/wall_force.rs 7500

## Task

> 1. Design first, from first principles or read literature with its place: which terms enter, one scale or one per component, what happens when everything is zero (fluid at rest without a force), and why the periodic channel with the force along it did not converge with your trial. A norm that is too forgiving is the danger: register false-convergence controls (a flow stopped too early, a large force beside a slow flow that still develops) with their limits before any run.
> 2. Cases: your five, the shipped steady simplec cases, the rotating sector and annulus, one case each with simple and with a turbulence model. State where the run stops and the distance to the converged flow.
> 3. Opt-in only: an appended value; reference and scaled keep their bits, hashes and stopping points. No existing test, golden entry or planted fault edited; additive schema text is fine; check the tests that pin counts and enum lists before you report. One planted fault, caught on Windows and Linux.
> 4. The SV313 warning did not fire for the boxes of 16 and 32 cells: find out why, and repair it if it is small and opt-in rules allow it, else name it as a follow-up.
> 5. Worktree and branch f1428-force-norm from origin/main, 6 job hours of your own, 1 job at a time.
