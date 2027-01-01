# ADR 1874: F-1818 registration: the driving force of a channel at a given mean speed as a monitor value

Status: **REGISTERED 2027-01-01, before any code and any run of this item.**

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1818-driving-force-as-a-monitor-value.md` ([the brief](briefs/f1818-driving-force-as-a-monitor-value.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 1; 1; 1; 334239

## What is there today

`solver.bulk_velocity` corrects a uniform acceleration after every iteration until the mean speed is right. Read in the code: this acceleration is written to no log, event, report or table. Only the restart file holds it, as `driver.accel`, and no command shows it. So a user cannot put it beside the friction of the walls.

**Steady runs only.** `solver.bulk_velocity` is refused with `piso` and `pimple` (`case.rs`), and with `coupled`. There is no such force in time, so the value cannot exist there. A driver in time would be an item of its own.

## Plan

**D1, the report.** `[reports.<name>]` with `type = "driving_force"`: the force for each volume that drives the flow along `solver.bulk_direction`, in N/m3, density times the acceleration of the driver. It goes where every report goes, `monitors.csv` among them. Nobody who does not ask for it sees it.

**D2, which value.** The acceleration after the correction of the iteration just done, the same one that the restart file holds. In a settled run it is the one that acted.

**D3, refused** without `solver.bulk_velocity`, at the key `reports.<name>.type`, with the reason. `physics.body_force` is not in the value: it is given by the user and known.

**D4, both controls.** `bulk_velocity_control` `plain` and `damped` keep the same number, so one report serves both.

## Rows

Channel: laminar, periodic along the flow, two walls, 20 cells across, density 2, run until both residuals meet 1e-10.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| F1 | `driving_force` times the volume against the viscous force of both walls along the flow (`type = "force"`), `plain` and `damped` | 1e-6 relative | balance of the momentum equation at residuals of 1e-10, with four decades for how a residual scales into a force | 1e-9 | 1000 | code verification |
| F2 | `driving_force` against `12 mu U / H^2` | 1 percent | second order, 20 cells: about 1 / 20^2 = 0.25 percent | 0.25 percent | 4 | code verification |
| F3 | the value after a stop and a continuation against the uninterrupted run | equal | the restart file holds it | equal | none | code verification |
| F4 | the report without `solver.bulk_velocity` | error at its key | D3 | error | none | code verification |
| F5 | cases without the report: bits, hash and written case; `baseline_hashes` unedited | equal | rule 3 | equal | none | unchanged default output |

**Planted fault.** The density is left out of the value: F1 and F2 must fail.

**If F1 is missed** the limit stays, and the record says which part of the balance is open.

**Not covered.** Turbulent flow: F1 should hold there too with the friction that the momentum equation uses, but on slanted cells the reported friction is another one unless `solver.wall_loads` is set (ADR 1807). Variable density and two phases, which refuse the driver.
