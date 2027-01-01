# Brief: F-1778, two settled answers of one step in time (lead, 2027-01-01)

Branch: f1778-two-answers
Items: F-1778
ADR: 1834
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): not given; not given; not given; not given; not given

The lead gave this work as a message; the agent filed it here, leaving out names of other agents. The reading list and its sizes are the agent's.

## Goal

/goal F-1778 says with a measurement why two settings that both settle give two answers, or a registered reason why not is reported.

## Reading list

- docs/process/agent-rules.md 16513
- docs/process/tolerances.md 2978
- crates/rcfd-fv/src/varden.rs 100471
- docs/adr/1704-f1623-registration-the-variable-density-solver-behind-a-sudden-widening.md 33480
- docs/adr/1646-f1503-registration-sst-in-the-variable-density-solver.md 53088

## Task

> Box 6e-3, `barth_jespersen`, every step settled both ways, and the friction differs by 10.6 %, with upwind by 8.4 %. The setting only moves a part between the two sides of the same equation, so a settled step should give the same answer. So either "settled" there does not mean solved (the change between passes is small, the equation's residual is not), or the two forms are not the same equation (for example where the bound on omega, the limiter or the density of the last pass enters), or the flow itself splits on tiny differences. Each would matter for every user.
>
> (1) The true residual of the energy, momentum, k and omega equations at the end of a step, put in by hand with the coefficients of that state, for both; (2) the first step in which the two answers part, and in which equation; (3) a much tighter tolerance for one step from the same start: do they meet? (4) one tiny change of the start, same setting: how far apart does it end? That tells a split from a fault. Small runs only, and say first what each outcome would mean.
