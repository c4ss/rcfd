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

## Addendum 1, 2026-12-31: the check says the measured range, not one figure

Written after the measurements of A and A2 on Windows and before a run of check G. D1 to D4 and all limits stay.

One figure hides which way it is wrong. On Windows the peak over the estimate was:

| Cases | Without `condense` | With `condense` |
| --- | --- | --- |
| A, cells of four nodes, six kinds | 1.17 to 1.26 | 0.76 to 0.83 |
| A, cells of ten nodes, four kinds | 1.11 to 1.16 | 0.71 to 0.72 |
| A2, cells of four nodes, six kinds | 1.19 to 1.38 | 0.74 to 0.79 |
| A2, cells of ten nodes, five kinds without and four with | 1.16 to 1.20 | 0.73 to 0.76 |

So a run with `condense` needs less than it is told and one without needs more. The kinds not yet measured are those with heat, preload and a table together, and with two states, at ten nodes (without `condense` the first is measured in A2).

**Measured only up to 78,285 unknowns** (A2, ten nodes). At a larger size the fill of the factor grows and the ratio with `condense` can sink below these values; the case that would show it, a box of about 600,000 unknowns, was not run.

- **D5, the range.** For a solve with contacts the estimate also holds `memory_range_bytes`, and its line says it with the size of the largest measured run and that they were made on Windows: 1.0 to 1.5 times the figure without `condense`, 0.6 to 1.0 times it with. These are the measured values rounded outwards, the low end with `condense` with more room for the size; they are no bound. Preloads alone, `open_start`, a layout, and a case whose heat solution needs the most were not measured and get no range.
- **D6, the limit.** `--max-memory` refuses a start only when the low end of the range is above the limit too. Where the estimate is above it and the low end is not, the run starts with a warning that has all numbers, and ends itself before it passes the limit (ADR 1750 D3). `--check` gives the same warning and exit code 0. Without a range the refusal is as before, and nothing changes without `--max-memory`.
- **Check E is changed by D6:** just below the low end exit 9 before the start; just below the estimate the warning and no refusal; just above the estimate neither. Written before a run of it.
- **Check G, the range holds.** The peak of each run of the test of A lies in the range that its check told. Kind: validation. The values above were known when it was written; the Linux ones were 1.91 and 1.94 without `condense`, 0.89 and 0.94 with, and the first two miss A as well. Their cause is being looked for.

## Addendum 2, 2026-12-31: what Linux keeps

The two runs of the test of A on Linux missed the limit without `condense`: 1.89 to 1.94 times the estimate, limit 1.5, over several hosted runs. The rules and the limit stay.

- **The cause.** The run gives the memory of a factor back after each iteration, and the system library of Linux keeps much of it, since a factor and its fronts were thousands of pieces. The same run with the setting `MALLOC_MMAP_THRESHOLD_` = 131072 of that library, which gives larger pieces back at once, had 632 MB instead of 810 MB.
- **D7, fewer pieces.** The values of a supernodal factor lie in one block of memory, and its fronts, one after the other, in a second. The arithmetic and its order are the same, so every bit stays; the recorded bits of `sa_supernodal_f624_bits` on Windows are the check. Hosted run 52996492937: 763 MB in the test and 705 MB in a second run of the same case; 617 MB with that setting.
- **D8, the rest is in the estimate.** What is still kept, 88 to 146 MB beside a factor of about 0.33 GB, is 0.27 to 0.44 of a factor. On Linux an estimate with contacts has 0.4 of a factor more, with and without `condense`. By the runs above the ratios become about 1.2 to 1.35 and, with `condense`, about 0.7. **This rests on one case of one size,** and the text says that two small runs were on Linux. On Windows nothing changes.
- A setting from outside was not taken: it would have to be given to every run by hand. A change of the library's settings from inside needs `unsafe` code.

## Addendum 3, 2026-12-31: twenty more runs on Linux, five outside the told range

Hosted run 53010663439 (Linux, code of 47a6ab0f9), other sizes than A, made to test D5 and D8. The peak over the estimate:

| Cells and divisions | contact alone | the same with `condense` | contact, heat, preload and a table | the same with `condense` |
| --- | --- | --- | --- | --- |
| four nodes, 20 x 8 x 12 | 1.066 | 0.627 | 1.067 | 0.724 |
| four nodes, 36 x 12 x 20 | 1.120 | 0.689 | 1.092 | 0.732 |
| ten nodes, 8 x 4 x 5 | 1.169 | 0.659 | 1.127 | 0.673 |
| ten nodes, 10 x 8 x 9 | 1.022 | **0.570** | 1.318 | **0.600** |
| ten nodes, 18 x 5 x 9 | **0.986** | **0.516** | 1.027 | **0.579** |

Bold: outside the told range (1.0 to 1.5 without `condense`, 0.6 to 1.0 with it; 0.600 is just below 0.6). **These five are misses of D5.** All 20 lie
within 0.5 to 1.5, the limit of A. In each miss the run needed less than it was told, never more. The harm is a wrong refusal: with
`condense` on ten-node cells a memory limit between 0.52 and 0.6 of the estimate is refused though the run fits.

## Amendment 1, 2026-12-31: the range for ten-node cells with condense, and a refusal that names the way round it

Written before its code and before any run of the new shapes; only their estimates were looked at, to choose the sizes. No limit above
is moved, and the five misses stay misses.

- **D9.** With `condense` and cells with nodes on their edges the told range is 0.5 to 1.0 times the estimate; with cells of four or
  eight nodes it stays 0.6 to 1.0, and without `condense` 1.0 to 1.5. Only ten-node cells were measured; the other cells with such
  nodes take the wider range because it refuses less.
- **D10.** Where there is a range, the refusal of `--max-memory` also says the range and the smallest limit that lets the case start.

| Check | Limit | Estimate | Kind |
| --- | --- | --- | --- |
| H the peak of each run with `condense` on ten-node cells lies in the told range; four new shapes with contact alone, with heat, preload and a table, and with two states; Windows and Linux | 0.5 to 1.0 of the estimate | 0.5 to 0.8 | validation |
| H2 the same for a fifth shape, larger than every measured run | none, printed | 0.45 to 0.75 | measured only |
| I the refusal just below the low end names the range and a limit; with that limit the case is not refused | said; exit 0 of the check | met | code verification |
| J the range of four-node cells, and that without `condense`, as before | equal | equal | unchanged |

The shapes of H are pairs of boxes as in A, each box with these lengths (m) and divisions: 0.2 x 0.12 x 0.2 in 9 x 6 x 9 (near a cube);
0.8 x 0.04 x 0.06 in 30 x 3 x 5 (a bar); 0.3 x 0.03 x 0.3 in 12 x 2 x 12 (a plate, mostly contact); 0.3 x 0.15 x 0.25 in 12 x 7 x 10.
H2: the last one in 16 x 9 x 13, 91,092 unknowns. The section of the preload is at half the length.

The case nearest to the low end is known to be 0.516, so the margin of H is small. A miss is recorded; the range is not changed after it.
H is a measurement on a throwaway branch, as the twenty runs above were: 15 runs of up to 3.4 GB are too much for every pull request.
I and J are tests. **Planted fault:** the ten-node range is that of four-node cells; J's test must fail.

## Addendum 4, 2026-12-31: H on Windows, and check I asks the library

Hosted run 53035828902, Windows, code of 72975c89c. The peak over the estimate with `condense`, ten-node cells:

| Divisions | contact alone | heat, preload and a table | two states |
| --- | --- | --- | --- |
| 9 x 6 x 9 | 0.581 | 0.620 | 0.612 |
| 30 x 3 x 5 | 0.812 | 0.894 | 0.810 |
| 12 x 2 x 12 | 0.771 | 0.833 | 0.783 |
| 12 x 7 x 10 | 0.545 | 0.560 | 0.551 |
| H2: 16 x 9 x 13 | 0.584 | 0.613 | 0.588 |

**H holds on Windows,** all twelve in 0.5 to 1.0. Four of them, and two of H2, would have been outside the range of D5. H2, the largest, is not lower than the smaller ones. Linux is still running.

**I failed, and the test was at fault.** With the limit of 104 MB of its case the program ended itself (ADR 1750 D3) while it counted, before there was a refusal: it keeps a third of a low limit free, and counting takes memory too. The exit code was 9 and nothing was started, so a user is refused in either way, but reads the words of a run that ended itself, without the range. On one machine this came every time up to an estimate of 0.84 GB, and in 1 of 12 tries at 1.5 GB, with a limit of half the estimate. Check I now asks the library for the refusal and for the limit it names; what is asked and the limits stay. That a refused case ends with code 9 is held by E.

## Addendum 5, 2026-12-31: H fails on Linux

Hosted run 53035832948, Linux, code of 72975c89c. The peak over the estimate with `condense`, ten-node cells; bold is outside the told range:

| Divisions | contact alone | heat, preload and a table | two states |
| --- | --- | --- | --- |
| 9 x 6 x 9 | **0.484** | 0.527 | 0.510 |
| 30 x 3 x 5 | 0.641 | 0.787 | 0.623 |
| 12 x 2 x 12 | 0.588 | 0.684 | 0.603 |
| 12 x 7 x 10 | **0.382** | **0.411** | **0.388** |
| H2: 16 x 9 x 13 | 0.447 | 0.471 | 0.451 |

**H is missed on Linux: 4 of its 12 cases needed less than 0.5 of the estimate,** and so did all three of H2, which has no limit. On Windows all 15 were inside. Nothing needed more than it was told. The harm is again a refusal of a memory limit that would have been enough, now on Linux for limits between 0.38 and 0.5 of the estimate. The refusal says that its range was measured on Windows and in two small runs on Linux. The way round it, the limit that it names, works in both cases.

The range is not changed after this result. The same case needs on Linux 0.70 to 0.88 of what it needs on Windows, and the compact shapes lie lowest. A lower end of its own for Linux would need its own registration and new shapes.
