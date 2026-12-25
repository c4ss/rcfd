# ADR 1395: F-1317 registration: restart files of laminar runs that hold their whole state

Status: **REGISTERED 2026-12-23, written before any code of F-1317 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1317-laminar-restart-state.md` ([the brief](briefs/f1317-laminar-restart-state.md)) under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1317-laminar-restart-state` at d73ce1749. Scratch folder `E:/projects/cfd/w49i-work/f1317-scratch`.

Size (agent): done; 0; 0; 0; 400000

## Acceptance, by clause

- **a** a steady `simplec` run in a rotating frame, stopped and continued, gives the bits of the uninterrupted run;
- **b** the same with `solver.bulk_velocity`;
- **c** a steady run with scalars, chemistry, radiation or another state that the file does not hold writes none and says which;
- **d** files written before stay readable;
- added by the lead: **e** the table of every carried state by run type; **f** the size of today's silent difference, one run per gap; **g** an old file is continued as today and says in words what is missing; files of runs without a gap keep their bytes; **h** what an older program says to a new file.

## The state carried between iterations, read from the source at d73ce1749

"file": in the restart file today. "rebuilt": made anew, exactly, from what is in the file and from the case, before it is read. "**gap**": read by the next iteration or step, not in the file. "report": not in the file, read by monitors, warnings or stopping rules only, not by the fields.

**Steady laminar (`simple`, `simplec`)**, `crates/rcfd-fv/src/simple.rs`, `Simulation::step`:

| State | Today | Read by |
| --- | --- | --- |
| `u`, `p`, `phi`, iteration number, `T` | file | everything |
| `wall_grad`, wall pressure gradient of the last iteration | **gap** with `simplec` in a rotating frame or with another source that sets `wall_pressure_trapezoid` | wall pressure of the next iteration |
| `body_ratio` (`rAU / rAtU`) | **gap** with `simplec` and any body force: `physics.body_force`, buoyancy, a source, the driver, a user momentum source | wall pressure where the velocity is fixed. With `simple` it is 1 exactly |
| `driver.accel` | **gap** with `solver.bulk_velocity` | the body force of the next iteration |
| `pseudo_control`: scale and last residual | **gap** with `solver.pseudo_control` | the pseudo time step |
| `jump_state`, the relaxed jump per face | **gap** with fans, porous jumps, exchangers with a loss | the gradient correction |
| lumped components: `dp_used` (fan), `p_used` (fan boundary, network) | **gap** with a relaxation below 1; the network always | the jump, the patch pressure |
| boundary catalogue: `p_old` (vent, total pressure, radial equilibrium), `p_t` and `prev` (target mass flow), `first` | **gap** | the relaxed patch pressures |
| boundary catalogue: the boundary velocity under the condition of the last iteration | **gap** | dynamic pressure, swirl and normal speed of the next refresh |
| `rheology.prev`, face viscosity | **gap** with `rheology.relax` below 1 | the relaxed viscosity |
| the iteration number of a prescribed flow (`frozen_iter`) | **gap** in the count, not in the field | the iteration cap |
| scalars and species | **gap** | their equations; chemistry; the heat release |
| P1 radiation: `G` | **gap** (start value of its solve) | the energy equation. Rosseland carries nothing |
| electric potential | **gap** (start value of its solve) | Joule heat |
| two-way particles: relaxed forces and heat; mixing plane: installed values and count of exchanges | **gap** | momentum, energy; the two patches |
| face viscosity of a law, conductivity, heat sources, body forces, sinks, frame flux, thermocapillary stress, the bodies of zone sources | rebuilt | |
| the memory of a user function (WebAssembly) | cannot be known | the function itself, if it keeps values |
| `history`, divergence guard, growth watch, monitors and stopping windows, clipped cells | report | |
| test-only: `dc_state` | not reached by a case | |
| an adapting mesh | no file today | |

**Transient laminar (`piso`, `pimple`)**, `crates/rcfd-fv/src/pimple.rs`: energy, scalars, chemistry, solids, statistics, rheology, catalogue conditions, user functions, particles, the fractional step, a sliding or overset mesh and a turning frame write no file today.

| State | Today | Read by |
| --- | --- | --- |
| `u`, `p`, `phi`, time, step number, old levels and their steps, last step record | file | everything; the Courant step |
| the step controller (`dt_next`, counts) | file | the next step |
| rotating frame and porous sources, expression conditions | rebuilt in every outer iteration or step | |
| lumped components, as above | **gap** | the jump, the patch pressure |
| the adaptive corrector count: count, estimate schedule, mode, growth monitor, `last_dt` | **gap** with `solver.corrector_control = "adaptive"` | the number of correctors |
| mixing plane | **gap** | the two patches; the count of steps starts anew too |
| a dynamic mesh: points, mesh motion, body | **gap**: the file is written on the moved mesh and refused, or *transferred*, when it is read | everything |
| pressure-lag estimates | report | warnings, or a stop with `raise`; they are made anew |
| `outer_firsts`, `start_projected`, `fs_q`, `ale`, `seam_ddt` | not reached by a run that writes a file | |

**Turbulent files** (ADR 1383) hold the first three gaps. They share the controllers, components and catalogue conditions; ADR 1383 D5 left those out.

**Known before this registration**: the probe of ADR 1383, up to 2e-15 in a rotating frame with `simplec`. No size of any other gap is known.

## Design

**D1, hold what is small, refuse what is another equation.** The file gets the state of the solver and of its boundary conditions: `wall_grad`, `body_ratio`, `accel`, the two controllers, `jump_state`, the component values, the catalogue state with its boundary velocity, the last viscosity, the number of a prescribed flow. Written only when the case reads it, so a run without a gap writes the bytes of today. Refused, by name: scalars or species, chemistry, P1 radiation, an electric potential, phase change, two-way particles, a mixing plane, an adapting mesh, a dynamic mesh.

- *Rosseland radiation* carries nothing, so its file is exact today and stays; refusing it would take away something that works.
- *Prescribed flow with solids* (steady): its temperature is in the file; it stays and gets its number.
- *User functions* (steady): a file is written, as today. Nearly every compiled module has a memory, so refusing would end restarts for all of them, and whether a module keeps values cannot be seen. The page says that such a module must not. Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

**D2, the same kind.** The new sections are additions to `rcfd-sim-checkpoint`, version 1. ADR 1383 made a new kind because an older program would have dropped the whole turbulence state. Here an older program that reads a new file does what it does with its own files: it goes on with today's difference. A refusal would be worse for the user. It cannot say anything; the page does.

**D3, reading.** A section that is there is checked for its length and refused by name if it is wrong, with the simulation unchanged. A state that this case reads and the file lacks starts anew, as today, and gives one `warning` event of `kind = "restart_state_missing"` that names it, also on the error stream of `rcfd run`; the report of `restart_from` gets `missing`. The same words serve a file of an older rcfd and a file of a case without that setting. A section that the case does not read is ignored.

**D4, saying why no file is written.** The driver's message gets the reason. Where a file was written until now (the refusals of D1), the warning is given at the end of a run that ends by itself too; for all other runs the message and its occasions stay as they are. `supports_checkpoint` and `save_checkpoint` follow the same rule for these laminar runs.

**D5, turbulent files** get the same additional sections, since they share the code. A turbulent run without these settings writes the bytes of today.

**D6, continuing with changed settings**: a chain, the design loop on the runner and `--continue-from` with another speed now start from the lagged state too. They reach the same solution by other iterates than before. This is what the item asks for; it is no default of a fresh run.

## Checks

A **bits** row is that of ADR 1383: 12 iterations or steps, a file, 12 more; a new simulation loads the file and makes the last 12; `u`, `p`, `T`, the flux, time and number have equal bits after loading and at the end. "Row 1" is "Bit-identity" of [the tolerance table](../process/tolerances.md).

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| B1 | a | `simplec` in a rotating frame on the sector with cyclic seams of ADR 1383 | 0 differing bits | acceptance; row 1 | 0 | exact | code verification |
| B2 | b | `simplec` and `simple` with `solver.bulk_velocity` | 0 | acceptance; row 1 | 0 | exact | code verification |
| B3 | c, e | steady, each gap that is held: buoyancy; `physics.body_force`; `pseudo_control` ser and ser2; fan, porous jump, fan boundary, network; vent, total pressure, radial equilibrium, target mass flow; `rheology.relax` below 1; prescribed flow with solids; Rosseland | 0 | row 1 | 0 | exact | code verification |
| B4 | e | transient: components; the adaptive corrector count | 0 | row 1 | 0 | exact | code verification |
| B5 | e | k-omega SST, steady, with the target mass flow and with a fan | 0 | row 1 | 0 | exact | code verification |
| N1 | e | negative control: each new section removed, one at a time: the continued run differs from the uninterrupted one | differs, each | the table above | differs | exact | code verification (negative control) |
| N2 | d | each new section with a wrong length: refused with its name, simulation unchanged | refused | D3 | refused | exact | code verification |
| R1 | c | each refusal of D1 that a small case can reach: `supports_restart` and `supports_checkpoint` false, `save_restart` and `save_checkpoint` give an error with the name, the driver writes no file and gives the warning with the name, for a run that is interrupted and for one that ends by itself | refused | acceptance | refused | exact | code verification |
| O1 | d, g | files written by the program of d73ce1749 for B1, B2 and one of B3: the new program continues them; bits of its result against the old program's | 0 | acceptance ("stay readable"; "as today"); row 1 | 0 | exact | unchanged default output |
| O2 | g | the same: exactly one warning, which names the missing state; none for a new file and none for an old file of a run without a gap | as said | acceptance | as said | exact | code verification |
| O3 | g | files of runs without a gap (cavity `simplec`, `simple`; buoyancy with `simple`; transient `piso` BDF2; k-omega SST in a rotating frame), old program against new | equal bytes | acceptance; row 1 | equal | exact | unchanged default output |
| O4 | h | the old program given new files of B1, B2, B3: exit code, words, and its result against its own file's | read, no word, 0 differing bits | D2; row 1 | 0 | exact | code verification |
| P1 | a, b | through `rcfd run --max-steps`, then `--continue-from`, `--restart-from`, `rcfd restart`, and a chain of two stages, for B1 and B2: the final `restart.rcfd` against the uninterrupted run's | equal bytes | acceptance; row 1 | equal | exact | code verification |
| M1 | f | today's difference, program of d73ce1749, one run per gap, refused ones included: 40 iterations, a file, then the largest difference of `u` and `p` over their largest value (`T` or the scalar where it is the gap) after 1, 10 and 40 more, and after both runs have met 1e-10 or made 2000 iterations | measured | brief (2) | 1e-15 to 1 | none | solution verification |
| H | d | `baseline_hashes` (shared solver files change) | unchanged | rule 3 | unchanged | exact | unchanged default output |
| X | d | unedited, 0 failed: `runctl`, `restart_w19c`, `turbulent_restart_f1314` (three crates), `chain_w19c` (two), `interpolate`, `timectl_tree`, `end_time_snap_w48z`, `fractional_tree`, `particle_run`, `w19c_run_control`, `run_control`, `max_steps_f287`, `continue_f287`, `design_f287`, `residual_growth_f1315`, `docs_site`, unit tests of `rcfd-api` and `rcfd-fv` | 0 failed | rule 7 | 0 | exact | unchanged default output |

O1, O3 and O4 need the old program, so they run here once and are recorded. A fixture from the old program for B1 keeps O2 in the suite.

**Mutations**: MU1 `body_ratio` not restored (B1, B3 buoyancy); MU2 `accel` not restored (B2); MU3 `pseudo_control` not restored (B3); MU4 the boundary velocity of the catalogue not restored (B3); MU5 no warning for a missing state (O2); MU6 a steady run with scalars writes a file (R1). MU1 is committed.

If an existing test asserts what this item changes, I stop with its exact text.

## Decision rule

**Done** if every row but M1 is met. **Partial** if a bits row misses for a state that is not named in the acceptance; that state is then refused or named on the page, never left silent. A gap found later that the table lacks is added by an amendment.

## Not covered

Engines without a restart file (compressible, variable density, coupled, VOF); restart files of runs with scalars, chemistry, P1 radiation, particles or a mixing plane; transient runs with energy; stopping windows of `convergence` conditions, which start anew; the transfer to another mesh.

## Open questions for the maintainer

None.

## Amendment 1 (2026-12-23, by the lead's word; no code of F-1317 written or run, only the program of d73ce1749 is being built)

**Acceptance, clause c. Old words**: "a steady run with scalars, chemistry, radiation or another state that the file does not hold writes none and says which".

**Amended 2026-12-23**: *a run whose file lacks a state still writes it where a continued run reaches the same solution. The file carries the names of the state it does not hold, and the run that writes it and the run that continues from it both say in words what is missing and from what it starts instead. Only where a continued run would reach a wrong or other solution, or cannot be continued, none is written and the reason is given.*

Reason, in the lead's words: "a user who loses the checkpoint of a long run is worse off than one whose continued run needs some more iterations". Clauses a, b and d stay. The lead agreed to the small states held in the file, to the kind that stays, to Rosseland and to the user functions.

**How it is decided (row C).** One run each on the program of d73ce1749, so before the code: the uninterrupted run is iterated until every residual is below 1e-10; a second one is stopped at 40 iterations, saved, continued from the file and iterated to the same level. Both solutions, all fields that the case solves:

- largest difference over the largest value at most **1e-8**: the file is **kept with the note**;
- above, or the continued run does not converge where the uninterrupted one does: **refused**;
- the uninterrupted run itself does not reach 1e-10 in 20000 iterations: nothing is shown, and it is **refused**.

The limit is the row "Same discrete problem by two routes" of the tolerance table. One run cannot show that a solution is unique, so chemistry gets two: one with a single solution and one whose reaction makes its own reactant (A + B to 2 B), which can also go out. If either is above the limit, chemistry is refused.

| Row | State | Case | Expected |
| --- | --- | --- | --- |
| C1 | passive scalar, with an inlet; and in a closed cavity with no fixed value | channel; cavity | keep; the second may be refused, since only its start fixes the mean |
| C2 | species with chemistry, two cases | channel | keep; open |
| C3 | P1 radiation | channel, energy | keep |
| C4 | two-way particles, steady | the plug channel of ADR 0059 | open |
| C5 | mixing plane, steady | a coarse stage of ADR 0059 | open |
| C6 | electric potential with a prescribed flow | solids case | keep |
| C7 | mixing plane, transient | the same to the same end time, 1e-8 | refuse |
| - | dynamic mesh | cannot be continued (the file is written on the moved mesh) | refuse, shown by one run |
| - | phase change, steady | the steady path does not solve it; if a case can be built it gets a row | - |

If a state is kept in one case and refused in another, the state is refused as a whole, unless the case itself shows the difference (a scalar without any fixed value).

**D4 replaced.** `meta.not_held` names the missing states in the file, only for such runs; the file of every other run is unchanged. The warning has `kind = "restart_state_not_held"`, the names and what each starts from, and is given once, when the run ends or stops, with every such file; periodic files bring none of their own. A refused run gets its warning once at the same place, also when it ends by itself. The continuing run gives one warning (D3), now with what each missing state starts from. The same holds for the states of D3 that an old file lacks.

**R1 replaced** by: R1a, each kept state: file written, `meta.not_held` right, one warning at the end of a run that ends by itself and of one that is stopped, one warning at the continued run, each with the name and the new start; limit as said, source the amended clause. R1b, each refused state: no file, the reason, once; `supports_restart` and `supports_checkpoint` false.

**D6 extended, the other iterates.** Two more rows:

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | lead | every test and shipped case that continues a run by a chain, a warm start of the design loop or `continue_from`, listed with whether its case reads one of the held states; those that do are run unedited | recorded values unchanged; if one moves I stop with its text | rule 2; rule 3 | none moves | exact | unchanged default output |
| S2 | lead | a study on the runner whose runs were partly made without the lagged state: each run that started without it says so | said in each | the lead's word | said | exact | code verification |

*Read for S2 before writing this*: a run is adopted when its tags, case, case hash, settings, `continue_from`, `max_steps` and `solver_version` are equal (ADR 0201 S1). The start is part of it by the run id. `solver_version` is the text of `rcfd --version`, today "rcfd 0.1.0" for every build, so runs of the program before and after this item are not told apart, and a repeated call would mix them in silence. **Design S2**: a run made or adopted with `continue_from` whose start file lacks a state its case reads gets `start_lacks` (the names) in the result's `runs` and the same words in its point's message. The key is absent otherwise. What identifies a run is not changed: adopting such a run is right, since its solution is the same.

*Read for S1*: none of the 11 test files that chain or continue runs has a rotating frame, bulk velocity, body force, buoyancy, catalogue condition, component or pseudo-time controller, except `turbulent_continue_f1314`, whose file is turbulent. The shipped cases and recorded studies are still to be searched.

**Mutation** MU6 becomes: a refused run writes its file (R1b); MU7 is added: no `meta.not_held` (R1a).

Decision rule: unchanged, with clause c as amended.

## Amendment 2 (2026-12-23, after rows C and M1 were run on the program of d73ce1749; still no code of F-1317)

Rows C1 to C7 and M1 ran once and stay as recorded (`log/03-measure.log`; the numbers go to the addendum). Four of my cases could not show what they were for. I looked at them again with a separate diagnosis (`log/04-diagnose.log`), then wrote this. **No limit and no rule changes.** The replacements were chosen after seeing the first results, so this is a second attempt at those rows and is reported as one.

| Row | What was run | Why it shows nothing |
| --- | --- | --- |
| C1 scalar with an inlet | inlet 1, nothing else fixed | the solution is c = 1 everywhere, and the residual is divided by the variation of c: it stays near 5e-3. By the rule the row says "refused", although both runs differ by 6.7e-16 |
| C2 autocatalytic | A + B to 2 B | the run without any B at the start reaches the same burning state, so the case has one reachable solution, not two |
| M1 vent | loss coefficient 2 | the uninterrupted run diverges (1e17 at 40 iterations) |
| M1 adaptive correctors | cavity, dt 0.01 | the count never changes, so nothing is lost |

My comparison also turned a value that is not a number into "0"; the ends of "vent" and "scalar, closed" in that log are therefore void. The program is corrected: such a value counts as infinite.

**C1, closed cavity**: stands as run, *refused*. The scalar without any fixed value drifts in the uninterrupted run too (from 0.5 to -5.6e31 in 2000 iterations), a fault of the steady scalar solve that this item does not touch; it goes to the lead as a finding.

**C7 (mixing plane, transient)**: the row named no end time, which is my omission. Measured: 7.3e-2 one step after the stop, 9.9e-5 after 40, 4.4e-15 after 200, when the flow has become steady. The answer of a transient run is its course, and for every end time up to 40 steps the limit of 1e-8 is missed. *Refused*, as expected; a judgement, open to the lead's objection.

Second attempts, one run each, same limits:

| Row | Case | Decision |
| --- | --- | --- |
| C1b | the channel with inlet 1 and walls 0 | the rule of amendment 1; it decides for scalars with a fixed value somewhere |
| C2b | A + 2 B to 3 B, rate about 100 per second, which cannot start without B. First two uninterrupted runs, B 0 and 0.5 at the start, to show two solutions; then the comparison of row C for B = 0.05, 0.10 to 0.50 at the start | one start that ends above 1e-8 refuses chemistry. If the two runs end in the same state, the case shows nothing about several solutions, and chemistry keeps its file with a note that says so |
| M1 vent | the first of the loss coefficients 0.5, 0.2, 0.1, 0.05 whose uninterrupted run converges | measured |
| M1 correctors | cavity, nu 0.1, the first dt of 0.05, 0.1, 0.2, 0.5 whose corrector count rises above `n_correctors` | measured |

**Decided by the first run**: two-way particles (1.3e-11), steady mixing plane (1.7e-10), P1 radiation (1.0e-15), electric potential (6.5e-16) and chemistry with one solution (2.2e-16): *kept with the note*. Dynamic mesh: the file is written and then refused by the case that wrote it ("checkpoint was written for a different mesh"): *refused*.

## Addendum 1: results (2026-12-23)

Code 566d04dab and 2a4d81285, mutation patch c3263d2d5. Logs in `E:/projects/cfd/w49i-work/f1317-scratch/log`.

**Every row is met except X, where one existing test asserts the sections that clause a changes. It is not edited; its text is below.**

| Row | Result |
| --- | --- |
| B1 to B5 | 0 differing parts in every case |
| N1 | met, read per kind of section: each kind changes the continued run in at least one case. It does not in every case that writes it: with `solver.bulk_velocity` and `simplec`, `lagged.body_ratio` is written and changes nothing |
| N2 | met |
| R1a, R1b | met |
| O1 | old files of the frame, bulk velocity, buoyancy and fan: 0 differing fields against the old program's own continuation, one warning each |
| O2 | met, in the library and through `rcfd run` |
| O3 | five files, equal bytes |
| O4 | the old program reads the new files, exit 0, no word, 0 differing fields from the result with its own file |
| P1 | 8 final files equal in bytes to the uninterrupted run's (`--continue-from`, `--restart-from`, `rcfd restart`, a chain; frame and bulk velocity) |
| S1 | no shipped case chains or restarts. Test files that continue a run and name a held state: `feature_registry_f1109`, `setup_warnings_w49j`, `turbulent_restart_f1314` (two crates), `turbulent_continue_f1314`. No recorded value moved; the text of one test is under X |
| S2 | met: four runs adopted, `start_lacks` on the one that started without the state |
| H | `baseline_hashes` unchanged |
| X | **missed**: all listed files and unit tests pass, except `f1_f3_the_kinds_the_keys_and_the_sections` in `turbulent_restart_f1314` of `rcfd-api` |
| Clippy, rustfmt | clean for the changed crates, all targets, `-D warnings` |

In the first run of X, `run_records_adr0734` of `rcfd-runner` failed too. My target folder was written with forward slashes and the test compares paths as text. With a native path and the test rebuilt it passes, 2 of 2.

### The existing test that asserts what changed

`crates/rcfd-api/tests/turbulent_restart_f1314.rs` line 473, for a steady `simplec` run in a rotating frame without a turbulence model, which is the run of clause a:

- old: `assert_eq!(sections, "mesh meta p phi u");`
- new, proposed: `assert_eq!(sections, "lagged.body_ratio lagged.wall_grad mesh meta p phi u");`

The rest of that test (kinds, keys, the transient file, the turbulent kind) holds: a temporary copy with only this line replaced passed and was removed. The first sentence of its comment, "The keys and sections of a file without a turbulence state are those of before F-1314", would then be true of the keys only.

### M1, today's difference by gap

Program of d73ce1749, difference over the largest value, 1 iteration after the stop, 40 after it, and when both have converged.

| Gap | +1 | +40 | converged |
| --- | --- | --- | --- |
| rotating frame | 3e-16 | 8e-16 | 1e-15 |
| `bulk_velocity` | 1.1e-2 | 2.4e-3 | 3e-16 |
| buoyancy | 0.83 | 4e-5 | 4.5e-11 |
| `physics.body_force` | 3.1e-2 | 9.5e-7 | 1.4e-11 |
| `pseudo_control` | 7.9e-3 | 5.9e-5 | 1.9e-11 |
| fan | 0.25 | 6.3e-3 | 2.5e-12 |
| porous jump | 5.1e-2 | 5.3e-4 | 4.2e-11 |
| fan boundary | 2.6e-5 | 2.1e-9 | 2e-15 |
| network | 0.88 | 6e-6 | 2.5e-11 |
| vent, loss 0.5 (second attempt) | 0.29 | 9e-5 | 1.4e-11 |
| total pressure | 2.9e-2 | 5e-6 | 1.4e-13 |
| target mass flow | 4.6 | 1.2e-2 | 1.1e-13 |
| radial equilibrium | 0.44 | 1.7e-5 | 1.3e-11 |
| `rheology.relax` | 1.2e-4 | 4.2e-8 | 2e-15 |
| solids in a prescribed flow; Rosseland | 0 | 0 | 0 |
| fan, transient | 0.7 | 2.9e-2 | not measured |

A continued steady run that had converged is therefore right; one that was stopped again soon after is not. In the solids case only the iteration number differed (135 against 95). The adaptive corrector count showed no difference in any cylinder run probed when its whole state was missing; losing only `correctors.state` gave 2 correctors in place of 3.

### Row C, what decides keep or refuse (limit 1e-8)

| State | Difference | Decision |
| --- | --- | --- |
| scalar with a fixed value (C1b, second attempt) | 3.4e-16 | kept with the note |
| scalar without any fixed value | void, the uninterrupted run drifts to -5.6e31 | refused |
| chemistry, one solution | 2.2e-16 | kept with the note |
| chemistry, two states (C2b, second attempt) | all ten starts end in the state of the uninterrupted run | kept with the note |
| P1 radiation | 1.0e-15 | kept with the note |
| two-way particles | 1.3e-11 | kept with the note |
| mixing plane, steady | 1.7e-10 | kept with the note |
| electric potential | 6.5e-16 | kept with the note |
| mixing plane, transient | 7.3e-2 at +1, 9.9e-5 at +40, 4.4e-15 at +200 | refused; a judgement, see amendment 2 |
| dynamic mesh | the file is refused by the case that wrote it | refused |

Ten starts of one reaction do not prove that no chemistry case can change its state. A steady run with phase change cannot be built.

**Mutations**: 7 of 7 caught. MU1, MU3, MU4 by B; MU2 by B and by the driver test; MU5 by N, O2 and R1a; MU6 by R1b; MU7 by R1a.

**Finding outside this item**: a steady passive scalar in a closed domain without a fixed value drifts without bound (0.5 to -5.6e31 in 2000 iterations), also when it is never stopped.

Size (actual): partial; 2 amendments; 0 heavy runs; 1 question; the bytes read were not measured.

### For the lead: roadmap entries

> status: partial

> ADR 1395, 2026-12-23, partial: a laminar run that is stopped and continued gives the bits of the uninterrupted run, steady simplec in a rotating frame and with solver.bulk_velocity, and with body force, buoyancy, pseudo-time control, fans, porous jumps, networks, the catalogue pressure conditions, relaxed rheology and the adaptive corrector count. Clause c was amended on 2026-12-23: files that lack scalars, chemistry, P1 radiation, electric potential, two-way particles or a steady mixing plane are still written, since the continued run reached the same solution, and both runs say what is missing. Refused with the reason: a scalar without any fixed value, a transient mixing plane, a dynamic mesh. Old files are continued as before with one warning; files of runs without a gap keep their bytes; an older rcfd reads new files without a word. 7 of 7 mutations caught.

> gap: One line of an existing test, turbulent_restart_f1314.rs line 473, asserts the section list that clause a changes and fails until its new text is approved. Transient runs with energy or scalars still write no restart file, and a user function that keeps values in its own memory is continued without them; the page says so.

> Proposed new item: "A steady scalar without a fixed value keeps its mean".

## Amendment 3 (2026-12-23, by the lead's word after addendum 1; before the code and the runs below)

**The mixing plane is held in the file, steady and transient; it is no longer refused, nor written without its state.** The lead: "do not refuse. The file loses nothing that a user could not judge, and a lost checkpoint is worse", with the state in the file as the first choice if it is small. Read from `crates/rcfd-api/src/mixing_run.rs`, it is:

| Section | Content | Length |
| --- | --- | --- |
| `mixing.u` | the velocity installed on the downstream patch | 3 per face of that patch |
| `mixing.p` | the pressure installed on the upstream patch | 1 per face of that patch |
| `mixing.count` | the relative change of the last exchange, the number of exchanges, the completed iterations or steps modulo `mixing_plane.every` | 3 |

The bands, faces and relaxation come from the case. The count is needed for the next exchange to fall on the same step (the solver's own record starts anew at a restart) and for the two exchanges that convergence asks for. A file without the sections is continued as before, with one warning. Refused stay the scalar without any fixed value and the dynamic mesh. A turbulent run with a mixing plane still writes none (ADR 1383).

This replaces row C5 (kept with the note) and the judgement on C7 (refused); their numbers stay.

**`lagged.body_ratio` with `solver.bulk_velocity` stays in the file.** It is read: the wall pressure is extrapolated with `body_ratio` times the body force normal to the wall (`simple.rs`, `iterate`). In the case of row B2 the driver is parallel to both walls, so that product is zero. It is not zero when `solver.bulk_direction` or a wall is inclined to the other. Row BR shows it.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| MX1 | e | bits row, 12 + 12: mixing plane with steady `simplec`, transient `pimple` and transient `piso` (BDF2), each with `every` 1 and 5 (12 is no multiple of 5) | 0 | row 1 | 0 | exact | code verification |
| MX2 | e | each of the three sections removed: the continued run differs in at least one of these cases; with a wrong length: refused by name, simulation unchanged | as said | D3 | as said | exact | code verification (negative control) |
| MX3 | d, g, h | files of the program of d73ce1749, steady and transient, continued by the new program: 0 differing fields against the old program's continuation, one warning that names the mixing plane; the old program reads new files, exit 0, 0 differing fields against its own file | 0; one | acceptance; row 1 | 0; one | exact | unchanged default output |
| BR | b, e | `simplec`, `solver.bulk_velocity` with `bulk_direction = [1.0, 0.2, 0.0]` between the same walls: bits row; and without `lagged.body_ratio` the continued run differs | 0; differs | row 1 | 0; differs | exact | code verification |
| R1b' | c | R1b for the scalar without a fixed value and the dynamic mesh only | refused | amended clause c | refused | exact | code verification |
| X' | d | row X and the whole suite of F-1317 again, with the line below | 0 failed | rule 7 | 0 | exact | unchanged default output |

**The line of the existing test.** `crates/rcfd-api/tests/turbulent_restart_f1314.rs` is on neither `main` nor `origin/main` (checked); it came with batch 18, which has not landed. The lead lets me make the one change of addendum 1 at line 473, because it follows the extended format. A dated note goes into ADR 1383.

**Mutations**: MU8 the steps modulo `every` not restored (MX1); MU9 the installed values not restored (MX1).

Decision rule: **done** if MX1 to X' are met.

## Amendment 4 (2026-12-23, by the lead's word; before the code and the runs below; nothing of amendment 3 has been tested yet)

**A linear sink counts as a fixed value.** Addendum 1 refuses a restart file to a steady run with a scalar or species that has no fixed value on any boundary or in any zone. A zone source with `linear_coefficient` k > 0 adds k times the scalar as an implicit sink, `S = value - k (phi - reference)`, and so sets the level: the solution does not depend on the start. The rule did not count it, and took a file away from runs that had one before F-1317 and continue to the same solution. Found by reading, while F-1330 was being prepared.

New rule: refused is a steady run with a transported scalar or species that has no fixed value on any boundary and is the target of no zone source with `kind = "fixed_value"` or with `linear_coefficient` above 0. With such a sink the file is written, names the scalars in `meta.not_held`, and both runs say so, as for every other scalar.

Not counted, and still refused as before: a sink that comes only from chemistry, a user function or particles, since the case does not show whether it sets the level.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SK1 | c | closed cavity, `simplec`, one scalar without a fixed value on any boundary: source 1 in the whole domain, k = 2 in the half x < 0.5, start 0.5. Stopped at 40 iterations, saved, continued, against the uninterrupted run, both to residuals below 1e-10; largest difference of velocity, pressure and scalar over the largest value | <= 1e-8 | row C of amendment 1 | 1e-10 | 100 | code verification |
| SK2 | c | the same case in row R1a: file written, `meta.not_held` right, one warning at the end of each run and one at the continued run | as said | amended clause c | as said | exact | code verification |
| SK3 | c | the same case with k = 0: no file, the reason once (R1b) | refused | amended clause c | refused | exact | code verification (negative control) |

**Mutation** MU10: the sink does not count (SK1, SK2). Decision rule: as in amendment 3, with SK1 to SK3.

## Amendment 5 (2026-12-23, by the lead's word; before the code and the runs below; nothing of amendments 3 and 4 has been built or tested yet)

**The last paragraph of the new rule of amendment 4 ("Not counted, and still refused as before") is replaced.** A scalar whose only possible sink comes from chemistry, a user function or particles must not be refused either, although the case does not show whether it sets the level. Its file is written, with the note that the scalar is not in it and that its level is only kept if that sink sets it.

Refused stays only what is known to have no level: a steady run with a transported scalar or species without a fixed value on any boundary or in any zone, without a linear sink, without `source_udf`, and, for a species, without `chemistry`; and the dynamic mesh.

An inert species of a mechanism cannot be told from a reacting one by the case text, so it counts as open. The vapour of particles acts on species only in transient runs, and those write no file with species, so no steady case with that source needs the rule.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| SK4 | c | closed cavity, `simplec`: a species with chemistry and no fixed value; a scalar with a `source_udf` and no fixed value. In R1a: file written, `meta.not_held` right, one warning at the end of each run and one at the continued run; all of them say that the level is only kept if the sink sets it, and those of the other cases of R1a do not | as said | amended clause c, the lead's word | as said | exact | code verification |

SK4 makes no claim that such a continued run reaches the same solution; the words say that this is open. **Mutation** MU11: the open case is worded like a scalar with a fixed value (SK4). Decision rule: as in amendment 4, with SK4.

## Addendum 2: results of amendments 3 to 5 (2026-12-23)

Code 0356a302d (on ecaff66a6 and aeef5e5e9). Logs 41 to 43 and 20 to 27 in the scratch folder. **Every row is met.** Addendum 1 stays as written; where it says that a mixing plane is not held or refused, or that X is missed, this addendum replaces it.

| Row | Result |
| --- | --- |
| MX1 | steady `simplec`, `pimple` and `piso`, each with `every` 1 and 5: 0 differing parts, six of six |
| MX2 | `mixing.u` and `mixing.p` matter in all six cases, `mixing.count` in the three with `every` 5; a wrong length is refused by name |
| MX3 | old files, steady and `pimple`, `every` 1 and 5: 0 differing fields against the old program, one warning that names the mixing plane. The old program reads the new files, exit 0, no word, 0 differing fields from its own file. `piso` was not compared here |
| BR | bits equal; without `lagged.body_ratio` 4 parts differ with the oblique driver and none with the parallel one |
| R1b' | refused with the reason: the scalar without any value or sink, the dynamic mesh |
| SK1 | velocity and pressure 0, scalar 1.1e-15 (limit 1e-8) |
| SK2, SK3 | met |
| SK4 | met: file, names, warnings, and the words that the level is only kept if the source sets it |
| X' | 0 failed of 482 tests in 44 result blocks, 28 ignored as before; `baseline_hashes` unchanged; O1 to O4 of addendum 1 repeated with the new program, same results |
| Clippy, rustfmt | clean |

**Mutations**: MU8 and MU9 caught by MX1, MU10 by SK1 and R1a, MU11 by R1a. With addendum 1: 11 of 11.

**The existing test**: line 473 of `turbulent_restart_f1314.rs` has the text of addendum 1, because the file format was extended; note in ADR 1383. The test had not landed on `main`.

**Decision by the rule: done.** The drifting scalar without any value or sink, the finding of addendum 1, is F-1330 now.

Size (actual): done; 5 amendments; 0 heavy runs; 1 question; the bytes read were not measured.

### For the lead: roadmap entries

These replace the entries of addendum 1.

> status: done

> ADR 1395, 2026-12-23, done: a laminar run that is stopped and continued gives the bits of the uninterrupted run, steady simplec in a rotating frame and with solver.bulk_velocity, and with body force, buoyancy, pseudo-time control, fans, porous jumps, networks, the catalogue pressure conditions, a mixing plane (steady and transient), relaxed rheology and the adaptive corrector count. Clause c was amended on 2026-12-23: files that lack scalars, chemistry, P1 radiation, electric potential or two-way particles are still written, and both runs say what is missing and what it starts from; if only chemistry or a user function can set the level of a scalar, they say that this is open. Refused with the reason: a scalar without any fixed value or sink, and a dynamic mesh. Old files are continued as before with one warning; files of runs without a gap keep their bytes; an older rcfd reads new files without a word. 11 of 11 mutations caught.

### Note of 2026-12-23 (lead): the second case of r1b

The case "scalar, sink of 0" of `r1b_a_run_that_cannot_be_continued_gives_the_reason` had a source of 1 beside a linear sink of 0 in a
closed domain. That case has no steady solution, and F-1330 (ADR 1401) will refuse it before the run. The source is now 0, so that the
row tests the refusal of the restart file on a case that has a solution. No limit changes. The test was not on `main` yet.
