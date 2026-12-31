# ADR 1743: F-1661 registration: a solid run can be stopped and continued

Status: **REGISTERED 2026-12-30, written before any code of F-1661 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1661-solid-continue.md` ([the brief](briefs/f1661-solid-continue.md)). Rules: `docs/process/agent-rules.md`, version 10. Base: the branch of F-1643 ([ADR 1724](1724-f1643-registration-the-contact-solve-of-a-joint-spends-its-time-in-the-matrix-factor.md)) with that of F-1653 merged in, so friction, preloads, stages and condensed bodies are there.

Size (agent): done; 0; 0; 1; 188701

Acceptance (the scope in ADR 1738 and its roadmap text): the state of a run in load steps, stages, states and contact is saved on request and at intervals, and a run continues from it. A run stopped in each of its phases and continued gives the result of the run without a stop within 1e-10, with preload, contact, friction and several stages. A kill between two saves costs at most the work since the last one, and a half-written file is never read. A file of another mesh, material or constraint is refused by name. Other loads on the same mesh are taken as a start and said so in the report, with friction refused. Runs without the option keep every byte. A planted fault is caught.

## The problem

A contact solve of a large part takes an hour and more, and all of it is lost when the program ends early. The library can start a solve from the end of another one (`ContactState`, F-1615), but only from the end of a load step, only in memory, and no program offers it. Most cases have one load step, and then there is nothing before the end that it could start from. So the state within a load step must be saved.

## The design

**D1, what a state is.** Everything the solver reads later, at the top of a Newton iteration, before the forces of that iteration are looked up:

- of the finished load steps: their results as the report needs them;
- at the start of the present load step: displacement, the loads and values it goes on from, the normal and tangential forces, the faces held, the slip and the work of friction;
- in the present step: the same forces now, the updates and their mix, the solves done;
- in the present Newton solve: displacement, residuals and energies so far, and the record of the faces and closed points that finds a circle, as D1 of ADR 1720 has it.

The place opposite each point, over which slip is measured, is not saved. It is found again from the start of the step by the same function. Nothing else is carried from one iteration to the next except factors.

**D2, factors are not saved.** Without condensed bodies each iteration makes its own factor, so a continued run repeats at most the iteration in which it was stopped, and has the bits of the run without a stop. **With condensed bodies (F-1643)** a continued run condenses once more, and its first iteration makes a new dense factor. Then conjugate gradients start from another earlier factor than in the run without a stop, so the answers agree to about the 1e-12 to which they are solved, and no longer in their bits. What this costs, from ADR 1724:

| Case | One condensation | The whole matrix work, condensed | One iteration without condensing |
|---|---|---|---|
| J20, 20 thousand nodes | about 28 s | 154 s | 33 s |
| F5, friction, 5 thousand nodes | 1.4 s | 16 s | 2.2 s |

So the price of continuing is about one iteration of the way without condensing. A file of the condensed bodies would save it, at the size of the factor; that stays the follow-up of F-1643. A solve of the file that was finished is not solved or condensed again: after a stop under load the tightening costs nothing.

**D3, one file for a sequence of solves.** A preloaded case makes two contact solves, a case with load states will make more (F-1656, not in this base). The file holds the finished ones and the present one, in order. Each finds its own by its place and its fingerprints.

**D4, fingerprints.** Each solve has one for the mesh, the materials, the constraints (which unknowns, and the ties and locked sections), the contacts (surfaces, penalty, gap, friction, tolerance, search), and the loads (forces, prescribed values, stages, steps).

- All equal: the run continues.
- Only the loads differ: the last finished load step is the start. With friction this is refused, because the result depends on the way. Without a finished load step it is refused too, since the state is in balance with no load.
- Anything else differs: refused, with the name of what differs.

The limits of iterations and updates and the choice `condense` are in no fingerprint. They may change between the runs, for instance after a solve that ran out of iterations.

**D5, other loads without friction.** The answer does not depend on the way, but it is only determined to the overlap tolerance of the case: two solves from different starts end at overlaps that both meet it. So the check of this part compares displacements with that tolerance and forces with the balance.

**D6, when it is saved.** At an iteration when 120 s have passed since the last save, at the end of the solve, and when the run is stopped. A fixed number of iterations instead with `--checkpoint-every`. An iteration itself is never cut, so a kill loses at most 120 s and one iteration. A stop unwinds the work at the next place that looks for it, also within a factor, and saves the state of the last iteration that had begun.

**D7, the file is whole or not there.** It is written beside its place, flushed to the disk and then renamed over the old one. It ends with its length and a checksum, and both are tested before anything is read. An unusable file is refused; a file of `rcfd run` is told apart by its first bytes. When a save fails, the run says so and goes on.

**D8, the programs.** Named as for `rcfd run` ([run control](../run-control.md)):

- `rcfd solid --checkpoint <file>`, `--checkpoint-every <n>`, `--continue-from <file>`, `--stop-file <file>` (exit 7, state saved, no result). There is no default file, since without the option nothing changes. For a case without contact the first three are refused: a linear solve is one factor with nothing between.
- The driver of project runs takes the same. The runner gives it `output/restart.rcfd`, the name `rcfd run` has, so a cancelled run of a project can be continued by `start_run` with `continue_from`, which was refused for solid cases until now. The driver passes over the option for a case without contact.
- The report of a continued run has `continued`: the file, the load steps and iterations before, and whether the loads are others.

**D9, one place.** The state is made in a new module `contact/keep.rs` of `rcfd-fem`. The contact driver gets hooks only, since others work on it.

## Checks

Cases of ADR 1724 at size 1: `F` (bolted joint, preload, friction 0.15, load put on and taken off as two stages), here with two load steps to a stage; `J` (the same without friction and stages); `B` (pressed pair).

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K1 | **F, stopped and continued in each phase**: first iteration, within the tightening, between two updates, at its end, in each stage, between two load steps, at the last iteration, both with `condense` off and on. Displacement, contact and friction force, slip, bolt force against the run without a stop | `<= 1e-10` relative | the acceptance | 1e-13 | 1000 | code verification |
| K2 | the same with `condense` off, bits of the displacement | equal | D2 | equal | exact | code verification |
| K3 | iterations before and after the stop together, against the run without one | equal | D2 | equal | exact | code verification |
| K4 | the program killed by force while it runs, then continued: the answer as K1; the file it left is whole each time | `<= 1e-10`; all | the acceptance; D7 | 1e-13 | 1000 | code verification |
| K5 | files cut at many lengths, one byte changed at many places, a half file beside the whole one, a file of `rcfd run`: refused, or not looked at | all | the acceptance | all | exact | code verification |
| K6 | another mesh, material, constraint, tie, contact, preloaded section: refused, each by its name | all | the acceptance | all | exact | code verification |
| K7 | **J and B with 0.75 of the load, from the end of the full load**: normal force against a fresh solve | `<= 1e-8` relative | [tolerances.md](../process/tolerances.md), one problem by two routes; the force follows from balance | 1e-11 | 1000 | code verification |
| K8 | the same: largest difference of displacement, in overlap tolerances of the case | `<= 10` | D5; the factor 10 for the leverage of a gap on a body is a choice | 1 | 10 | code verification |
| K9 | F with other loads: refused, and the message says friction | refused | the acceptance | refused | exact | code verification |
| K10 | without the options: the existing tests of contact and solid cases, `baseline_hashes`; with `--checkpoint`: the `.vtu` of F against that without | pass; equal bytes | rule 3 | equal | exact | unchanged default output |
| K11 | a stop by file of `rcfd solid`, and a cancel of a project run: state saved, no result, exit 7; then continued, the project run by `start_run`: as K1 | `<= 1e-10` | the acceptance | 1e-13 | 1000 | code verification |
| K12 | J20 with `condense` on and saves at 120 s: seconds spent on saving, over those of the run; size of the file | `<= 0.02` | tolerances.md, a budget: 20 thousand nodes are about 60 thousand unknowns, so a few MB | 0.001 | 20 | code verification |
| K13 | J20 stopped under load and continued: seconds until the first new iteration, with their parts | reported | - | 30 s | none (reported) | code verification |

**Planted faults.** Committed: a continued step takes the present displacement as its start, so the slip of the step so far is forgotten. K1 must fail for F within a step. The tangential forces would be a poor choice: ADR 1698 found that they are only a first guess, and that the place where the step began is the memory of the way. By hand: the checksum is not tested; K5 must fail.

**Decision rule.** Done if K1 to K12 hold and the faults are caught. If K1 to K6 miss, the option is not delivered. If K7 or K8 misses, other loads are refused and the item is partial. If K12 misses, the time between saves is raised by an amendment.

## Not covered

- `[nonlinear]`, transient, modal and other analyses: refused by name with these options. `[nonlinear]` has load steps of its own and would be the next to get this.
- Load states with contact: they come with F-1656, through the same calls (D3).
- The warning before the solve that memory will not suffice, which ADR 1738 names here. It needs the estimate of F-1632, which is not in this base.
- With friction, a file whose tightening is finished and whose loads differ could go on from the tightening, since the way up to there is the same. It is refused for now, as the acceptance says.
- `solid_run` of the MCP tools gets no new argument: the list of tools is a golden file with a changed entry, which needs the maintainer.
- The help text of `rcfd solid` and the list of capabilities get added lines and a changed usage line; the lead decides on the golden files.

**Runs.** Tests on Linux and Windows, one job each, about 1 job hour. K12 and K13 by hand with the program, one run each.

## Amendment 1 (2026-12-30, after the first run on Linux and before the next): K7 missed, other loads are refused

**What was found.** K7 for J, the joint with a preload: the normal force from the end of the full load is 9.3e-5 off a fresh solve (limit 1e-8). B met it with 4.4e-13, and K8 held for both (1.97 and 0.94 of 10).

**Why.** The reason given for the limit, that the force follows from balance, is wrong for a joint with a preload. There balance fixes only the force of the bolt less that of the contact, and that difference is the same in every solve. How the two share it depends on the overlap, which is determined only to the tolerance of the case. Measured with the program on J1 at 0.75 of the load, contact force against a fresh solve in one load step:

| `tolerance`, m | fresh, in 3 load steps | from the end of the full load |
|---|---|---|
| default | 4.3e-5 | 9.3e-5 |
| 1e-10 | 3.5e-7 | 1.9e-6 |
| 1e-11 | 4.0e-8 | 2.6e-7 |
| 1e-12 | 2.0e-9 | 1.9e-8 |

So the difference falls with the tolerance, and two fresh solves differ in the same way. It is up to 10 times smaller between those two.

**What is done.** The limit stays and K7 is a miss. By the decision rule other loads are refused, also without friction, and so is another number of load steps; the item is partial. The refusal is one commit, which can be taken back alone. The test of K7 and K8 stays as `k7_k8_..._known_miss`, ignored. A new test wants the refusal.

**A proposal for a later check**, not judged here: at `tolerance = 1e-12` the force from another load within 1e-6 of a fresh solve, and at the default tolerance within 10 times the difference of two fresh solves with different load steps.

**A row of K6 was wrong in the test.** The other section of the preload was no valid section, so the case itself was refused. The test now turns the normal of the section around. The limit is the same.

## Addendum 1 (2026-12-30): the first run on Linux, and K12 and K13

Run 52860628504 (ubuntu-24.04), before amendment 1:

| Id | Result | Held |
|---|---|---|
| K1 to K3 | F stopped in 11 phases, `condense` off and on: all within the limits; with `off` equal bits and the same lines | yes |
| K4 | 13 kills, each continued from what the kill left; 0 off at the end | yes |
| K5 | 13 cuts, 24 changed bytes, one byte more, a file of `rcfd run`: all refused; a half file beside the whole one does no harm | yes |
| K6 | mesh, material, constraint, tie, friction, penalty refused by name; the row of the section was a fault of the test | not decided |
| K7 | J 9.3e-5, B 4.4e-13 (limit 1e-8) | **no** |
| K8 | J 1.97, B 0.94 (limit 10) | yes |
| K9 | other load, preload and stages refused with friction | yes |
| K10 | `.vtu` and report equal; `baseline_hashes` and the case files pass; six tests of recorded bits in `rcfd-fem` fail | Linux can not decide those six |
| K11 | program and project run: exit 7, no result, continued with 0 off | yes |
| Faults | the committed one: K1 fails by up to 4e-3; the checksum not tested: K5 fails | caught |

The six tests are among the seven that addendum 2 of ADR 1724 names: their bits were recorded on Windows.

By hand on Windows, J20 with `condense = on`, one run each, 4 threads:

- K12: 81.6 s with two saves of 2.6 and 5.2 MB, together 0.025 s, a share of 3.1e-4 (limit 0.02). Held. Both saves came at the end of a solve, because no solve took 120 s.
- K13: stopped under load, then continued: the first new iteration after 19.0 s, of which 17.7 s were the condensation. The answer was 7e-15 off.

F with 5 thousand nodes, stopped and killed by hand: 0 off with `condense = off`, 1.8e-14 with `on`.

## Addendum 2 (2026-12-31): the run on Windows

Run 52866303856 (windows-latest), after amendment 1: every step passed.

- K1 to K3: 7.8e-14 off at most (limit 1e-10), the same number as on Linux; with `condense = off` equal bits.
- K4: 13 kills, continued each time. K5, K9, K11: held.
- K6: held with the corrected row; the other section is refused by name. This row and the refusal of other loads without friction were run on Windows only.
- K10: held, with `baseline_hashes`, the case files and all contact and Newton tests of `rcfd-fem`, the six of recorded bits among them.
- Both faults were caught.

So K1 to K6 and K8 to K12 hold and K7 missed. The item is partial.
