# ADR 1812: F-1756 registration: time steps that did not settle are said

Status: **REGISTERED 2027-01-01, written before any code of F-1756 and before any run of its checks.** Amendment 1 changes who is warned, amendment 2 takes the advice out of the message. Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1756-unsettled-steps](briefs/f1756-unsettled-steps.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: the main branch.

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

C1: every existing test passes unedited, `baseline_hashes` among them, in the pull request. If one would have to change because of the further warning, the item stops there.

Planted fault `unsettled_steps_f1756.mutation.patch`: nothing is counted. U1 must fail.

## Decision rule

**done** when U1 to U6 hold on one hosted run on Windows and one on Linux, C1 holds in the pull request, and the planted fault is caught. Otherwise partial, with the row named.

## Amendment 1 (2027-01-01, before the code it changes and before any run that decides): who is warned

The lead set a rule before the numbers were known. A warning that comes in nearly every run is read by nobody. So: if sound runs with the default keys hardly ever have such a step, D2 stays as it is. If many do, every run keeps the count and the worst step in its record, and the warning is shown only when the case sets the tolerance itself, or when the last change of a step is more than 1000 times the tolerance.

Hosted run 53084009099 (Windows, a run-only commit that prints the counts) ran the existing tests of gas cases in time, at rest and moving, twice: with the keys they have, and with the passes and the tolerance forced to the defaults (30 and 1e-8). Left out are the runs that are meant to break down, the plain runs of the flat drums of ADR 1730, and the tests of this item.

| Sound runs with the default keys | Runs | With a step that did not settle | Of these, a last change above 1000 times the tolerance |
| --- | --- | --- | --- |
| 47 tests without the flat drums | 86 | 4 (26 of 7429 steps) | 1 |
| gas in a drum with flat tetrahedra, with the limiter of ADR 1730 | 12 | 12 | 6 to 8 (the print does not say in every case which of two runs it was) |
| together | 98 | 16 | 7 to 9 |

The four runs of the first row:

| Test | Steps that did not settle | Worst last change over the tolerance |
| --- | --- | --- |
| Couette flow with viscous heating | 2 of 40 | 4.9 |
| the same case in the test of `"net"` (ADR 1704) | 2 of 40 | 4.9 |
| a run that ends at its end time (ADR 1705) | 4 of 20 | 24 |
| long steps behind a sudden widening (ADR 1704) | 18 of 21 | 4.1e5 |

With the keys of the tests themselves it is 11 of the 93 runs of the first row, 3 of them above 1000 times.

One sound run in six, and every one on a mesh with flat cells, is not "hardly ever". So the second half of the rule holds:

- **D5, the count is kept for all.** A run with such a step has `unsettled_steps` in its `finish` event, its status, `run_status` and `read_metrics`, with every field of D3 except `message`.
- **D6, the warning** (the event, the line in the log, the sentence in `reason`, `message`, the notice of the values, the report page and the last line of `rcfd run`) comes at the first step that did not settle when the case sets the tolerance, otherwise at the first one whose last change is more than 1000 times the tolerance, or is no number.
- **"Sets the tolerance"** means that it differs from the default, 1e-8. A case that rcfd has written lists every key, so a key that is there says nothing. `solver.outer_tolerance` has no default that ends a step, so with constant density the case has always set it.
- A run that diverged or failed keeps the count as well, and has no further sentence, as with the other notices.

This replaces the paragraph "A tolerance that is not set" above. The checks change with it, all before their first deciding run:

- U1, U5 and U6 set a tolerance of 1e-9 instead of 1e-8 or none, because 1e-8 is the default. The moving gas of U2 stays at 1e-8: there the 1000 times decide.
- U4 also has a list with the default tolerance: said at the first step above 1000 times, not before, and once.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| U7 the case of U1 with the default tolerance (its worst step was at 77 times): no warning and nothing in `reason`; `unsettled_steps` in `finish` and in the status with the right count and without `message` | met | D5, D6 | 20 of 20 counted, none said | exact | code verification |

The decision rule reads U1 to U7.

## Amendment 2 (2027-01-01, before any run that decides): no advice

D3 and the docs named a shorter step or more passes as what helps. Nothing measured here shows that either does, and a full-length run of a user's large case with `fluid.convective_diagonal = "kept"` settled in some steps and not in others. So the message says what happened and that mass and values may be wrong in those steps, and recommends nothing. This replaces "which names what helps" in D3. U4 asks that no advice is in the message.

Runs 53088545143 (Windows) and 53088557322 (Ubuntu) had the text with the advice and were stopped before their end. They decide nothing.

## Left for later

Whether a run should end as `failed` when too many of its steps did not settle. This item does not propose a limit.

## Addendum 1 (2027-01-01): what has run so far

The two runs that amendment 2 stopped had finished the following. They had the code of amendment 1, so the sentence still ended with the advice; counts, conditions and every other field are those of the final code. They do not decide U1 to U7.

| Run | U1, U2, U3, U5, U7 | Existing tests of `rcfd-api` before the stop | Clippy |
| --- | --- | --- | --- |
| 53088545143 (Windows) | green | 237 test files, all green, 1381 tests, `baseline_hashes` among them | clean |
| 53088557322 (Ubuntu) | green | 394 test files, 373 green; `baseline_hashes` green. The 28 tests that failed are all known to hold on Windows only: 26 in the list of the Linux gate, two in ADR 1418 | clean |

Open: U6, the planted fault, and U1 to U7 with the final text. The checks of the pull request run them on Windows, and a short run on Ubuntu.

## For the lead: roadmap entries

- F-1756 (ADR 1812): a run in time says how many of its steps used up their passes before they had settled; the count is in the record of every such run, the warning only where the case sets the tolerance or the last change is more than 1000 times the tolerance.
