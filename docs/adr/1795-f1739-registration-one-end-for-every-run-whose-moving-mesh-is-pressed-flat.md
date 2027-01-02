# ADR 1795: F-1739 registration: one end for every run whose moving mesh is pressed flat

Status: **REGISTERED 2026-12-31, written before any code of F-1739 and before any run of its checks. It goes into main only after a yes of the maintainer to the questions below.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1739-end-of-a-flat-mesh](briefs/f1739-end-of-a-flat-mesh.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: the joint branch of F-1685, F-1686, F-1688 and F-1690 on the main branch.

Size (agent): partial; 0; 0; 0; 60000

## What happens today

A box of 10 x 2 x 2 cells and length 1. The end `xmax` comes in at 1 m/s and meets the other end at t = 1, while the mesh between them is smoothed with the defaults. Each case was run once with the program built from the base, on Windows with 2 threads. "Table" is an entry of `[dynamic_mesh.wall_motions]`, "single" is one motion in the section itself.

| Solver | Motion | What stops it | State | Exit code |
| --- | --- | --- | --- | --- |
| `piso` | table | the guard at 0.01 of the first size | `failed` | 1 |
| `piso` | single | the moved mesh has a cell of non-positive volume | `failed` | 1 |
| `pimple` | table | the guard | `failed` | 1 |
| `pimple` | single | non-positive volume | `failed` | 1 |
| `pimple` with an ideal gas, `low_mach` | table | the guard | `diverged` | 6 |
| the same | single | non-positive volume | `diverged` | 6 |
| `pimple` with an ideal gas, `compressible` | table | the guard | `diverged` | 6 |
| the same | single | non-positive volume | `diverged` | 6 |
| `compressible` (density based) | table | the guard | `diverged` | 6 |
| the same | single | the guard (F-1688) | `diverged` | 6 |

In all ten the message names step and time. With the guard it names cell, place and moving wall. With the non-positive volume it names them only when the mesh of the step before was already below 0.2 of its first size ([ADR 1770](1770-f1686-registration-a-run-that-ends-on-a-squeezed-mesh-says-so.md)).

**The cause, from the source.** The simulation keeps the error of the mesh as `failure()` and does not mark it as a divergence, with every solver. A gas solver also hands back residuals that are not numbers for the step that was not made, and `drive` takes those for a divergence. A constant-density solver hands back zeros.

**A session of the run service is worse off** (read in the source, not run). `bad_end` in `service.rs`, used by `run.start` and `run.step`, still has the flaw that F-1686 repaired in `drive`: with a gas it reports "residual is not finite (diverged)", and the message of the mesh is lost.

## Why it matters

Code 6 tells a program that the solution ran away, and the usual answer to that is a smaller step or more relaxation. Neither helps here: the motion cannot be carried out on this mesh. A program can only find that out by reading the text.

## Design

- **D1, the mark.** A run whose moving mesh ended it is marked as squeezed in two cases: the guard refused the mesh, or the moved mesh has a cell of non-positive volume. The mark is set in one place, where `Simulation` completes the message, so it holds for every solver.
- **D2, the end.** `drive` ends a marked run as `failed`, exit code 1, before it looks at the residuals. `bad_end` of the service gives the mesh's message and no `diverged`.
- **D3, the field.** `end_kind = "mesh_squeezed"` stands in the `finish` event, in the outcome of `run_headless`, and in `status.json` of a run in a project. It is left out of every other run, so their files keep every byte. A later kind of end can use the same field.
- **D4, the message.** With a non-positive volume it always names the worst cell of the last sound mesh with its place and wall, also when that mesh was above 0.2.

Unchanged: the solution, the monitors, the results written, the warning at 0.2, and the end of a run whose *flow* breaks down on a squeezed mesh, which stays `diverged` with 6.

## What else changes for a reader

- `rcfd-runner` maps 1 and 6 to `failed` alike, so the state of a run in a project does not move.
- `list_runs` and `session.list` no longer give such a gas run `diverged: true`. The Studio then writes "failed" and not "Diverged".
- The standing of a value of such a run goes from `ran_away` to `stopped_early`, which is right: the values up to there are sound.
- A point of a design study goes from `diverged` to `failed`. Both are rejected.

## Existing expectations

Found by a search of all tests, goldens, planted faults and pages for `exit_code`, `diverged`, `failed`, exit code 6 and the text of the guard, in every file that also has a moving mesh, and for every place that builds a `RunStatus`.

**Tests that expect the old end: one.** `crates/rcfd-api/tests/squeezed_mesh_f1686.rs`, line 91, in `m1_the_guard_keeps_its_message`:

```
old:     assert_eq!(out.exit_code, 6);
new:     assert_eq!((out.state, out.exit_code), ("failed", 1));
```

The tests M2 and M3 in the same file (lines 126 and 143) expect `diverged` and 6 for a flow that breaks down. They stay.

**A planted fault that would no longer be caught: one.** `crates/rcfd-api/tests/squeezed_mesh_f1686.mutation.patch` makes `drive` lose the message of the mesh when the residuals are not numbers, and expects M1 to fail. After D2 M1 no longer comes to that line. It keeps its fault and gets another test: E7 below, a gas run whose mesh fails without a flat cell, still comes to that line. Only the first line of the file changes:

```
old: --test squeezed_mesh_f1686 m1_the_guard_keeps_its_message
new: --test mesh_squeezed_end_f1739 e7_another_error_of_the_mesh_keeps_its_message
```

**Tests that need a line to compile: four places in three files.** They build a `RunStatus` with every field, so the new field of D3 has to be named. Each gets one line after `exit_code: None,`:

```
new:     end_kind: None,
```

| File | After line |
| --- | --- |
| `crates/rcfd-project/tests/case_path_wfix.rs` | 18 |
| `crates/rcfd-project/tests/listing_budget.rs` | 71 |
| `crates/rcfd-project/tests/records.rs` | 74 |
| `crates/rcfd-project/tests/records.rs` | 326 |

A way without a change of these tests was looked at: writing the field beside the struct. The runner and every reader take `status.json` through `RunStatus`, and a rewrite of the file would lose the field, so each of them would need a second path. The field stays.

**Goldens: none.** `crates/rcfd-mcp/tests/golden/project_shapes.json` lists the keys of `status.json` for runs that end well, where the field is absent. `baseline_hashes` has no such run.

**Pages.** No sentence says that this case ends as `diverged` or with 6. These become incomplete and are extended:

- `docs/run-control.md`, table of the exit codes:

```
old: | 1 | runtime or I/O failure (including an unusable checkpoint) | `failed` |
new: | 1 | runtime or I/O failure (including an unusable checkpoint), or a moving mesh that was pressed flat (`end_kind` `mesh_squeezed`, below) | `failed` |
```

- `docs/run-control.md`, the `finish` event:

```
old: - `finish`: `state`, `exit_code`, `ok`, `iterations`, `time`, `reason`, `elapsed_s`. A run stopped by a divergence guard
new: - `finish`: `state`, `exit_code`, `ok`, `iterations`, `time`, `reason`, `elapsed_s`. A run that ended because its moving mesh was
       pressed flat also has `end_kind` = `mesh_squeezed`, with every solver (F-1739); so has its `status.json` in a project. A run stopped by a divergence guard
```

- `docs/dynamic-mesh.md`:

```
old: A run in which a cell is pressed flat ends with a message, see above; with the compressible solver this holds for one motion too.
new: A run in which a cell is pressed flat ends with a message, see above; with the compressible solver this holds for one motion too.
     With every solver its state is `failed`, its exit code 1, and `end_kind` in the last event and in `status.json` is `mesh_squeezed`.
```

- The comment on `exit::FAIL` in `runctl.rs` gets the same words as the table. The help of `rcfd` ("1 runtime/I-O failure") stays.

ADR 1770, D1 ("The state `diverged` and the code 6 stay"), was right for its own item and is not changed.

## Checks

New file `crates/rcfd-api/tests/mesh_squeezed_end_f1739.rs`, the box above; E5 in `crates/rcfd-runner/src/runner/tests`.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| E1 the ten cases of the table end as `failed`, 1, and the `finish` event has `end_kind` `mesh_squeezed` | 10 of 10 | D1 to D3 | 10 | exact | code verification |
| E2 their messages name step, time, cell, place and the wall `xmax` | 10 of 10 | D4 | 10 | exact | code verification |
| E3 a single motion whose wall goes from a third of the length to beyond the other end in one step, with `piso` and with the ideal gas: as E1 and E2 | 2 of 2 | D4 | 2 | exact | code verification |
| E4 controls: the box squeezed to a half ends as `finished`, 0; a flow that overflows on a sound moving mesh as `diverged`, 6; neither has `end_kind` | met | the text above | met | exact | unchanged default output |
| E5 a finish event with `end_kind` gives a `status.json` with it; one without gives the file as before, and a file without the field is read | met | D3 | met | exact | code verification |
| E7 an error of the mesh without a flat cell keeps its message with a gas (a piston over layers that jumps beyond the other end) and has no `end_kind`; its state and code are not judged | met | F-1686, D1 | met | exact | code verification |
| E6 a session of the service, box with the ideal gas, by `run.start` and by `run.step`: `failed`, the mesh's message, no `diverged` | met | D2 | met | exact | code verification |

C1: every other existing test passes unedited, in the pull request.

Planted fault: `mesh_squeezed_end_f1739.mutation.patch`: `drive` does not ask for the mark. E1 must fail on the gas rows. The moved fault of F-1686: E7 must fail.

## Decision rule

**done** when E1 to E7 hold on one hosted run on Windows and one on Linux, C1 holds in the pull request, and both planted faults are caught. Otherwise partial, with the row named.

## Questions for the maintainer

1. **The end of a gas run goes from `diverged`, 6, to `failed`, 1, when its mesh is pressed flat.** It changes line 91 of `squeezed_mesh_f1686.rs` and the test that one planted fault names. A script that waits for 6 there sees 1. Recommended: yes.
2. **`end_kind` in `status.json`.** Files only gain a field, but the four places above need a line to compile. Recommended: yes.
3. **Other errors of the moving mesh on a gas run**, such as a change to another mesh that fails, end as `diverged`, 6, for the same cause. This item leaves them. Recommended: end them as `failed`, 1, too, without `end_kind`, as an item of its own.

**Seen on the way, not part of this**: the density-based solver with `deformation = "layering"` and a piston that reaches the last layer that cannot be taken away does not end. A box of 10 layers stood at t = 0.9 after 2 million ever shorter steps. F-1688 ended the same for smoothing.

**Not covered**: layering and remeshing, whose own checks end the run with other messages; `[mesh.overset]` and `[mesh.sliding]`; the coupled solid.

## Addendum 1: results, 2026-12-31

Two hosted runs, both with a run-only commit that holds the edits listed under "Existing expectations":

| Run | System | State of the branch |
| --- | --- | --- |
| 53041809020 | Windows | before the last merge of the joint branch and of the main branch |
| 53050601377 | Ubuntu 24.04 | with that merge |

| Check | Windows | Linux |
| --- | --- | --- |
| E1, E2 | 10 of 10 | 10 of 10 |
| E3 | 2 of 2 | 2 of 2 |
| E4, E5, E6, E7 | met | met |
| Planted faults caught | 2 of 2 | 2 of 2 |

Both runs also had the tests of `rcfd-mesh`, `rcfd-project`, `rcfd-runner`, `rcfd-mcp` and `rcfd-cli`, and 11 more test files of `rcfd-api`. What failed:

- Windows: nine tests of `rcfd-mcp` that start a solid run. The workflow of this run had not built `rcfd-solid-run`. The Linux run builds it, and there they pass.
- Linux: `nc1_camber_seam_h_refuses_the_reference` and `d1_other_cases_keep_their_output_bytes`, both on the skip list of the main branch for Linux ([ADR 1380](1380-f1311-registration-the-integration-tests-on-linux.md)).

**Standing: built and green, not done.** Open are the answers of the maintainer and C1 in the pull request.

## Addendum 2: the answers, 2027-01-01

The maintainer said yes on 2027-01-01 (point 80 of the lead's list), to exactly these edits of existing tests, and they are in this branch:

- `crates/rcfd-api/tests/squeezed_mesh_f1686.rs`, line 91: state `failed` and exit code 1 in place of the exit code 6;
- `crates/rcfd-api/tests/squeezed_mesh_f1686.mutation.patch`: the same fault, caught by E7 in place of `m1_the_guard_keeps_its_message`;
- one line `end_kind: None,` in `case_path_wfix.rs`, `listing_budget.rs` and, twice, `records.rs` of `crates/rcfd-project/tests`.

So questions 1 and 2 are answered with yes. Question 3 is not built here; it is an item of its own.

C1 is open until the checks of the pull request have run.

## For the lead: roadmap entries

- F-1739 (ADR 1795): a run whose moving mesh is pressed flat ends as `failed`, 1, with `end_kind = "mesh_squeezed"`, with every solver; done when the checks of the pull request are green.
- New item, from question 3: other errors of the moving mesh on a gas run end as `failed`, 1, too.
