# ADR 1764: F-1680 registration: --check tells the memory of a case with contact, preload and condense

Status: **REGISTERED 2026-12-31, written before any code of F-1680 and before any memory was measured for it.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1680-check-tells-contact-memory](briefs/f1680-check-tells-contact-memory.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: the branch of F-1679, on d0a3b2073.

Size (agent): done; 0; 0; 0; 127578

Read: `solid_case/cost.rs`, `states_contact.rs`, `progress.rs` of `rcfd-api`, `contact/condense.rs`, `preload.rs` of `rcfd-fem`, the symbolic part of `sparse_chol.rs`, `cmd_solid.rs`, ADR 1713.

## The problem

`--check` of a case with a contact and heat can say nothing at all about its memory. Reading shows two ways to that silence:

- The estimate exists for contacts (ADR 1713, amendments 2 to 5; ADR 1724), but **where a count fails it is dropped without a word**, and `--max-memory` then refuses nothing before the start. A heat contact that the run refuses is such a case; F-1679 closes that one.
- **Below 1 GB and 60 s nothing is said**, on purpose (ADR 1713 D5). For a contact the time is not known before, so a reader cannot tell "small" from "not known".

Beside that nobody has compared the memory of such a run with its estimate: the checks of ADR 1713 did it for static and fatigue cases without a contact.

**Why a run with a preload and a table condenses twice.** This is expected. The sections are tightened at the reference temperature, as a bolt is tightened cold; the loads act at the temperatures of the case. With `youngs_modulus` or `poisson_ratio` over temperature these are two stiffnesses, and a condensation holds for one. The first is given up before the second is made, so the memory is that of one and the time that of two. With constants, or with `expansion` alone as a column, one serves both.

## Design

- **D1, a reason.** The estimate gives its count or the reason why there is none. `--check`, `solid_check` and a start with `--max-memory` say that reason; a start goes on under the watch of its limit, as before.
- **D2, always for these cases.** `rcfd solid --check` and `solid_check` of a case with `[contacts]` or `[preloads]` say the memory at every size, without a trial of the time below the limits of ADR 1713 D5. Every other small case keeps its reply, byte for byte.
- **D3, the peak.** The largest of the heat solution, the factor of the bodies and the dense matrices of `condense`, as counted today. If the measurement leaves the limit, the count is changed until the development cases hold, openly in an addendum, and the held-out cases judge.
- **D4, how often condensed.** The estimate counts the condensations of the run: one, and one more for every change of the temperature between two solves that follow each other, where a stiffness depends on it. It says the number and why. The run says at the second one that the sections were tightened at the reference temperature.

## Checks

New files `crates/rcfd-api/tests/solid_cost_joint_f1680.rs` and `crates/rcfd-cli/tests/solid_cost_joint_f1680.rs`. The memory is the largest that the system reports for the process of the built `rcfd solid` (`VmHWM` on Linux, `PeakWorkingSet64` on Windows). The joint: two blocks and a third body with the section of the preload, made of the boxes of the case file.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A the peak of the run over the estimate, each case at least 300 MB: contact alone; with friction; with a preload; with heat before it; with heat, preload and a table; with two states; each without and with `condense`, with cells of four and of ten nodes where the size allows | 0.5 to 1.5 | ADR 1713, check C | 0.8 to 1.2 | 1.25 | validation |
| A2 the same on held-out sizes and proportions, not looked at before the count is final | 0.5 to 1.5 | as A | as A | 1.25 | validation |
| B the number of condensations in the estimate against that in the log of the run: constants, a column `expansion`, a column `youngs_modulus`; static with a preload; states of which some take the heat | equal | D4 | equal | exact | code verification |
| C `--check` of a small case with a contact, a preload, both: a memory; of a small case without: the reply as before | said; same bytes | D2 | met | exact | code verification |
| D a count that fails gives its reason in `--check`, as text and in `--json` | said | D1 | met | exact | code verification |
| E `--max-memory` just below and just above the estimate of a joint with `condense` | exit 9 before the start; not refused | D1, ADR 1750 | met | exact | code verification |
| F every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

A and A2 are measured with the built program on the machine of the project, which reports the peak of Windows; a short case of A runs as a test on every system.

**Planted fault,** a patch: the second condensation is not counted. B must fail. (That the dense matrices are counted is held by an existing check, G1 in `solid_case_together_f1660.rs`.)

**Decision rule.** Done when A to F hold on every system the pull request runs on and the fault is caught; partial otherwise.

## Not covered

- The time of the iterations after a condensation, and of the row of solves with `open_start`.
- A body that `condense` cannot hold by its contact nodes: the run then factorises all bodies.
- Runs of growth and layout, which have their own ways.

For the lead: roadmap entries

- F-1680: the proposal is `docs/roadmap/proposals/1764-F-1680.json`, written with the code.
