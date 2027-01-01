# ADR 1812: F-1756 registration: time steps that did not settle are said

Status: **REGISTERED 2027-01-01, written before any code of F-1756 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1756-unsettled-steps](briefs/f1756-unsettled-steps.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: the branch of F-1748 ([ADR 1804](1804-f1748-registration-a-run-whose-time-stands-still-ends.md)).

Size (agent): partial; 0; 0; 0; 70000

## What happens today

Many solvers repeat the work of a time step in passes until the values stop changing. If the passes run out first, the step is taken as it is. Read in the source, not run:

| Solver in time | Its passes | Ends a step by a tolerance | What it says when the passes run out |
| --- | --- | --- | --- |
| `pimple` with an ideal gas, mesh at rest | `fluid.inner_iterations` (30) | always, `fluid.inner_tolerance` (1e-8) | nothing. The solver returns "not converged" and nobody reads it. The monitor `inner_iterations` is the only trace |
| the same on a moving mesh | the same loop | the same | the same |
| the same with a turbulence model | refused by the check of the case | | |
| `pimple`, constant density, at rest and moving, laminar and turbulent | `solver.n_outer` | only with `solver.outer_tolerance` above 0 | `outer_cap` in the `iteration` event of the step and `at_cap` in the summary of the `finish` event (ADR 1388), but no warning |
| `piso`, and `pimple` without `solver.outer_tolerance` | a fixed number | no | nothing, rightly |
| two phases | `solver.n_outer`, a fixed number | no | nothing, rightly |
| `compressible` (density based) | none, the step is explicit | no | nothing, rightly |
| a body coupled strongly to the flow | `max_iterations` of the coupling | yes | fails, or with `at_cap = "continue"` warns already (ADR 0266) |

So the finding is right for both solvers that have a tolerance. With a gas it is worse, because nothing in the reply of a tool says it.

Three notices say that a run in time is not right in time, and reach every place a reader looks at: `held_back`, `loose_tolerance` and `pressure_floor` (ADR 1704, 1725, 1727). None covers this. `loose_tolerance` judges only steps that the tolerance ended.

## Design

- **D1, the count.** After every step of the first, second and fourth row: did the step end by its tolerance? If not, it is counted with its time and its last change, in the unit of the tolerance.
- **D2, one notice more**, `unsettled_steps`, in the list of the three above. So it is one `warning` event and one line in the log at the first such step, and once at the end: in `reason` and as a field of the `finish` event, which a project run keeps in `metrics.json`, in the status of a session, in `run_status`, `read_metrics`, the notices of a value, the report page and the last line of `rcfd run`.
- **D3, what it has.** `unsettled` of `steps`, `first` and `worst` with `step`, `time` and `change`, `tolerance`, `passes`, the names of the two keys, and `message`, which names what helps: a shorter step or more passes.
- **D4, no second notice for a step that `held_back` names.** With `fluid.convective_diagonal = "kept"` such a step has its own notice with the same advice.

Unchanged: every result, state and exit code, also when every step is counted. There is no limit at which a run fails. A run without such a step has no new word anywhere.

**A tolerance that is not set.** The gas solver has no way to ask for a fixed number of passes: its tolerance is at least 1e-14, and 1e-8 where the case says nothing. So it warns with the default as well. That is the case of a user who never looked at the key.

**Not covered**: steady runs, which have their own end `not_converged`; the linear solves inside a pass; the two solvers of `[mesh.overset]` beyond what the loop above does.

## Checks

New files `crates/rcfd-api/tests/unsettled_steps_f1756.rs` and `crates/rcfd-mcp/tests/unsettled_steps_f1756.rs`; U4 beside the source.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| U1 a gas in a box with a lid, 20 steps, 3 passes at most, tolerance 1e-8: one warning at the first step, the field in `finish` and in the status, the sentence in `reason`; `finished`, 0; `unsettled` is the number of steps whose monitor `inner_iterations` is 3 | met | D1 to D3 | 20 of 20 | exact | code verification |
| U2 as U1 for a gas in a box whose end moves in to half the length, and for constant density with `outer_tolerance` = 1e-6 and `n_outer` = 2, a cavity at rest and a box that a piston empties to half; for these two `unsettled` is the number of events with `outer_cap` | 3 of 3 | D1 | 3 | exact | code verification |
| U3 nothing is said: the two gas cases with 400 passes and tolerance 1e-6; the cavity without `outer_tolerance`; the cavity with tolerance 0.5 and 50 passes; a density-based run | 5 of 5 | D1 | 5 | exact | unchanged default output |
| U4 the first and the worst of a given list of steps, and the counts | met | D3 | met | exact | code verification |
| U5 a session says it once in its events and has it in its status | met | D2 | met | exact | code verification |
| U6 a project run: `run_status` and `read_metrics` have the field, and the value states have the notice | met | D2 | met | exact | code verification |

C1: every existing test passes unedited, `baseline_hashes` among them, in the pull request (apart from the lines that ADR 1795 asks for). If one would have to change because of the further warning, the item stops there.

Planted fault `unsettled_steps_f1756.mutation.patch`: nothing is counted. U1 must fail.

## Decision rule

**done** when U1 to U6 hold on one hosted run on Windows and one on Linux, C1 holds in the pull request, and the planted fault is caught. Otherwise partial, with the row named.

## Left for later

Whether a run should end as `failed` when too many of its steps did not settle. This item does not propose a limit.
