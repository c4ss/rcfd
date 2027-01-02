# ADR 1868: F-1812 registration: the last pass of a cycle that does not repeat

Status: **REGISTERED 2027-01-01, written before any code of F-1812 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1812-the-last-pass-of-a-cycle.md` ([the brief](briefs/f1812-the-last-pass-of-a-cycle.md)). Rules: [agent-rules.md](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 10. Base: 377fae422, the solid stack.

Size (agent): done; 0; 0; 0; 250000

Read: [ADR 1737](1737-f1656-registration-fatigue-states-with-contacts-friction-and-preloads.md) (D2 to D4, D11, D13, check G), ADR 1744 (D9), 1605 (D4), 1370 and 1434; `solid_case/states_contact.rs`, `rcfd_core::cancel`, `cmd_solid.rs`, `solid_run.rs` of `rcfd-workspace`, `runner.rs`.

## The problem

With `state_path = "cycle"` the states are solved again and again until the stress repeats (ADR 1737 D4). When it does not within `max_passes`, the run ends with an error and no file. A stop ends it at once, also without a file. Nothing is said between the passes. So a run that creeps towards repeating for an hour leaves neither a result nor a sign of how far it was.

## Design

- **D1, a line after each pass from the second on.** It has the change that `repeat_tolerance` judges, the tolerance, the node with its position and the state where the change is largest, the contact nearest to that node with the distance, and how many nodes change by more than the tolerance in some state. In the stream of a program it is a `note` with an object `pass`. It has no `stage`, so who counts the lines of a stage counts as before.
- **D2, the verdict.** `passes` of the report keeps `number` and `change` and gets `verdict` (`"repeated"` or `"not repeated"`), `ended` (`"repeated"`, `"max_passes"` or `"stopped"`), `tolerance`, `changes` (each pass from the second on), and `largest` and `nodes_above` of the last one. `change` is null when only one pass was made.
- **D3, at `max_passes`** the run has a result: the states of the last pass, with everything that is derived from them. Its verdict is "not repeated". The first warning of the report says so, with the sentence of the error of today. `rcfd solid` writes the files and ends with exit 5 and `"ok": false`. A project run ends with the state `not_converged` and exit 5, which the run service already takes as finished with its own rule not met.
- **D4, the `.vtu`** of such a result has the field number `states_not_repeated` with the last change, or -1 when there is none. Any other `.vtu` has the bytes of before. What reads the displacements of states from a `.vtu` asks for it and says it. On the base nothing reads them; the piece of ADR 1846 will be the first and takes this up.
- **D5, a stop ends after the pass in hand** and writes it as in D3, with `ended = "stopped"`. If this pass repeats, the run ends as any other. The exit is 7 with `"stopped": true`, as for a run in rounds (ADR 1744 D9), because the user ended it. While the sections are tightened, before the first pass, a stop ends at once, as today: there is nothing to write.
- **D6, a second stop ends at once,** without a result. For `rcfd solid` and a project run it is a stop file that is written again, or taken away and put again. For the run service it is a second cancel. Once the files are being written no stop has an effect, as today.
- **D7, the run service** kills a run that has not ended 10 s after the cancel (ADR 0123). A pass can take minutes. So the solver says in its stream that it ends after the pass, and the service then waits for it. After a second cancel the 10 s hold again.
- **D8, who else can stop.** A request of the MCP server that is cancelled ends at once, as today: it can not be stopped a second time.
- **D9, the estimate.** With three changes or more, the last two ratios of neighbours `r` both below 1 and no more than 0.1 apart, the line and the report (`still_missing`) give `c r / (1 - r)`, with the last change `c` and the last ratio. That is the sum of a geometric series. It is named an estimate. In any other case it is left out.
- **D10, no key,** and no other default. What a cycle that repeats computes is not touched.

**An existing test wants the old error:** `g_a_cycle_that_does_not_repeat_is_no_result` in `crates/rcfd-api/tests/solid_case_states_cycle_f1656.rs`, check G of ADR 1737. It is not touched here. The new wording is a patch of its own, and the maintainer decides.

Not chosen: to write the files and still return the error. The test would pass, but a caller of the library would get no report.

## Checks

New files `crates/rcfd-api/tests/solid_case_last_pass_f1812.rs`, `crates/rcfd-cli/tests/solid_last_pass_f1812.rs`, `crates/rcfd-workspace/tests/solid_last_pass_f1812.rs` and a test module in `rcfd-runner`. The case is the bar on a floor of ADR 1737 check D with few cells.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A a cycle with `max_passes = 2` and a tolerance that can not be met: a result, with the verdict, `ended`, one change and the warning first; the displacement and stress of each state against the same case that repeats after 2 passes by a wide tolerance | the same bits | D3 | equal | exact | code verification |
| B the values of D1 after the third pass, from the states of the same case ended after 2 and after 3 passes, worked out in the test: change; node, state and number of nodes | 1e-12 relative; equal | D1, one quantity by two routes | 1e-15 | 1000, for rounding of the sums | code verification |
| C a cycle that repeats and `"separate"`: no field number in the `.vtu`, verdict "repeated", no warning of D3 | met | D4, D10 | met | exact | unchanged default output |
| D `rcfd solid` at `max_passes`: exit 5, `ok` false, both files there, the `.vtu` has the number of the report | met | D3, D4 | met | exact | code verification |
| E a stop file during a pass: exit 7, `stopped`, both files, the pass of the stop is the last one. A second stop: exit 7, no files | met | D5, D6 | met | exact | code verification |
| F the same as D and E for a project run: exit 5 with `not_converged`; exit 7 with `interrupted` and a reason that names the pass | met | D3, D5 | met | exact | code verification |
| G the run service with a grace of 0: a run that said it ends after its pass is not killed after a cancel and is after the second one; one that said nothing is killed after the first | met | D7 | met | exact | code verification |
| H the estimate for the changes `a r^k`, `r` = 0.5 and 0.9, against the sum of the rest; none for two changes, for changes that grow and for ratios 0.9 and 0.5 | 1e-12 relative | D9, sum of a geometric series | 1e-15 | 1000, for rounding | code verification |
| I every existing test but the one named above, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

**Planted faults,** a patch each: (1) the last pass at `max_passes` counts as repeated: A must fail. (2) The stop ends the cycle before the pass is complete, so the pass before is given as the last: E must fail. (3) The service does not look at what the solver said: G must fail.

**Decision rule.** Done when A to I hold on every system the pull request runs on and the three faults are caught; partial otherwise. The test named above counts with the wording the maintainer approves.

## Not covered

A start from a written pass. Whether a cycle that creeps has an end: the estimate takes it that the changes go on falling as they did. A stop of `[growth]` through the run service, which has the same 10 s.

For the lead: roadmap entries

> F-1812: a cycle with friction that does not repeat writes its last pass with the verdict "not repeated" and ends with exit 5; each pass tells its change; a stop ends after the pass in hand.

## Results by hand, 2027-01-01 (Windows, a desktop, the program of hosted run 53182371458); before the hosted run of the tests

Clippy is clean. The bar with 22 cells: at `max_passes` exit 5 with both files, the verdict, the warning first and the number in the `.vtu`, by `rcfd solid` and as a project run (`not_converged`). With 220 cells a stop in the first pass ends after it with exit 7 and the files; a second stop ends at once with exit 7 and no file, both programs. A cycle that repeats has no mark. The tests themselves have not run yet.

**How good the estimate is.** The bar creeps, so it was sent through 120 passes:

| Pass | Change | Ratio to the one before | Estimate of D9 | Sum of the changes of the passes that followed, to pass 120 |
| --- | --- | --- | --- | --- |
| 6 | 5.5e-5 | 0.853 | 3.2e-4 | 9.4e-4 |
| 11 | 3.3e-5 | 0.922 | 4.0e-4 | 7.4e-4 |
| 21 | 1.9e-5 | 0.960 | 4.5e-4 | 5.0e-4 |
| 41 | 8.8e-6 | 0.967 | 2.6e-4 | 2.5e-4 |
| 61 | 4.5e-6 | 0.967 | 1.3e-4 | 1.2e-4 |
| 81 | 2.4e-6 | 0.976 | 1.0e-4 | 5.6e-5 |

The ratio rises at first, so the estimate is too low early, by three times at pass 6. The sums take the largest change of each pass wherever it is, so they are an upper bound for one node. The rule of D9 stays as registered, and the docs give these numbers.

**What a small change does not say.** This case repeats by the default `repeat_tolerance` of 1e-3 after pass 2, with a change of 2.1e-4. The changes after it add up to 1.2e-3, six times as much. So the tolerance holds for one pass and not for what is still to come. Nothing is changed for it here.

## Amendment 1, 2027-01-01: a cycle that counts as repeated and still creeps; before its code and its run

The lead asked for it after the results by hand.

**D11.** When a cycle counts as repeated while the estimate of D9 is above `repeat_tolerance`, the report has one warning with the last change and the estimate. The verdict stays "repeated" and the exit 0. Whether such a cycle should go on is F-1816 (ADR 1872), behind a key.

**What it can not see.** The estimate needs three changes, so a cycle that repeats in pass 2 or 3 has none. That is so for the bar with the default tolerance, which repeats in pass 2. A rule on the estimate has to ask for four passes at least.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| K the bar with `repeat_tolerance = 6e-5`, which repeats in pass 6 with 5.5e-5 by the table above: verdict "repeated", one warning with the change and the estimate of the report. With the default tolerance there is none (in C) | met | D11 | met | exact | code verification |

The decision rule now names A to K.

## Amendment 2, 2027-01-01: say when nothing could be estimated; before its run

**D12.** When a cycle counts as repeated and D9 gives no estimate, the log line of its last pass and `passes.no_estimate` in the report and `run.json` say so with the reason: too few passes (fewer than four), or changes that do not fall steadily. It is a note and no warning.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| L the reason after two changes, after three that do not fall steadily, and none where there is an estimate; the bar with the default tolerance has the first one (in C), the one of K has none | met | D12 | met | exact | code verification |

The decision rule now names A to L.

## Results, 2027-01-01: the hosted run on both systems

Hosted run 53187581778, Windows and Linux, each with the proposed wording of the one test named above. Clippy is clean (on Linux).

| Check | Windows | Linux |
| --- | --- | --- |
| A, C, D, E, F, G, K, L | passed | passed |
| B the change of pass 3 by two routes | 1.1415698215929277e-4 by both; 92 nodes by both | the same |
| H the estimate against the sum | 2.2e-16 off | the same |
| the changed test, `g_a_cycle_that_does_not_repeat_says_so` | passed | passed |
| I the older tests near this, unedited | 0 failed | 1 failed |
| the three planted faults, and that of the test file F-1656 | caught | caught |

The failed one is `eval_set_files_regenerate_from_rcfd_code` in `rcfd-io`. It compares mesh files with those written on Windows and is on the list of tests that hold on Windows only (`docs/investigations/f1311-linux-gate/skip-list.tsv`). My run did not take it out. This item does not touch what it reads.

By hand on Windows, with amendments 1 and 2: the bar with `repeat_tolerance = 6e-5` repeats in pass 6 with 5.5e-5 and has the warning with 3.2e-4; by the default it repeats in pass 2, and the line says that too few passes were made for an estimate. The longer wait of the run service (D7) was seen in the test only, not by hand with a real service.

**Decision: done,** under the condition of the decision rule: the maintainer has to approve the new wording of the one test. Without it that test fails with this code.

Size, actual: done; 0; 0; 0; about 1100.

**2027-01-01: the condition is met.** The maintainer approved the new wording of the one test (point 94). It is the patch that hosted run 53187581778 had, and it is on this branch. The test is now `g_a_cycle_that_does_not_repeat_says_so`.
