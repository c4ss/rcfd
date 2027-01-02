# Headless launch, run control and workflows (F-120, F-121)

This page is the reference for launching and controlling runs without the desktop app: the command-line flags, exit codes, the
status stream, checkpoints and restarts, output policy, workflows and studies. It is the contract for scripts, CI jobs, the
service, the MCP server and the assistant. Several parts are not delivered yet; they are listed in "Not implemented / deviations"
at the end. For a first run step by step, follow the [command-line quick start](tutorials/quick-start-cli.md); for the keys of the
case file itself, see the [case schema](case-schema.md).

`rcfd-api` (`runctl`, `workflow`) implements everything here. The CLI, the service (`docs/service-protocol.md`) and the MCP
tools share it, so all of them behave the same way.

On this page:

- rcfd run: flags and exit codes
- Status stream
- Checkpoints
- Chains
- Setup check
- Output policy and statistics, with the field store
- Workflows
- Parametric studies
- Not implemented / deviations

## `rcfd run`

```text
rcfd run <case> [--out dir] [--max-iterations n] [--quiet]
         [--check-only]
         [--status-json] [--status-file file] [--status-every n]
         [--continue-from checkpoint] [--checkpoint file] [--checkpoint-every n]
         [--stop-file file] [--pause-file file] [--case-dir dir] [--store-dir dir] [--status-monitors]
         [--max-elapsed seconds] [--max-steps n]
         [--threads n] [--precision double] [--journal file [--journal-ignore-hash]]
         [--set path=json]... [--print-settings] [--restart-from file] [--source-case case] [--method m] [--no-chain]
rcfd restart <case> --from file [--mesh mesh] [--source-case case] [--method m]   (plus every run flag)
rcfd check <case> [--json] [--set path=json]...
```

| flag | meaning |
| --- | --- |
| `--check-only` | validate the settings, build the simulation, check the mesh quality, print the result and exit without running |
| `--status-json` | write the status stream (below) to stdout, one JSON object per line; all human text goes to stderr |
| `--status-file f` | additionally write the stream to a file (for another process to tail) |
| `--status-every n` | iteration event every n steps (default 10); iterations 1-5 and the last one are always reported |
| `--continue-from f` | restore a checkpoint and continue; the iteration counter and the iteration cap continue from the checkpoint. Not from a steady run into a run in time: that is `--restart-from`, [below](#a-run-in-time-from-a-steady-one) |
| `--interpolate-case c --interpolate-checkpoint f [--interpolate-mode conservative\|nonconservative]` | initialise from a solution of another mesh: `c` is the source case, `f` a checkpoint written for it (F-115). Each cell takes the nearest source cell value plus the least-squares gradient times the offset, clipped to the neighbour range; `conservative` adds one uniform shift so the volume average equals the source's. Velocity, pressure and temperature only; steady laminar SIMPLE/SIMPLEC; not combinable with `--continue-from` (exit 2); a checkpoint of another mesh is exit 1 |
| `--checkpoint f` | where to write the checkpoint (default `<out>/restart.rcfd`); written when the run is interrupted, hits the time limit or the step cap, and at the end |
| `--checkpoint-every n` | also write it every n steps |
| `--stop-file f` | the run stops cleanly before the next step when this file exists |
| `--pause-file f` | hold between two steps while `f` exists, writing `f.ack` (the iteration count) while held; the stop file ends the hold. Paused time counts towards `--max-elapsed` and `wall_s`. Plain runs only (not chains). Used by the run service (ADR 0123) |
| `--case-dir d` | read the case from its text whatever the file name (JSON when the text starts with `{`, TOML otherwise) and resolve its relative paths against `d`; the run service runs `runs/<id>/case.snapshot` this way |
| `--store-dir d` | write the field store (Field store, below) to `d` instead of `<out>/fields`; only used when the case turns the store on. The run service passes `runs/<id>/fields` (ADR 0130) |
| `--status-monitors` | add `monitors`, the value of every report of the case at that step (`{"lid_drag": 0.31}`), to each `iteration` event; the values are the ones `monitors.json` records, a report that could not be evaluated at that step is left out. Without the flag the events are unchanged. Plain runs only (not chains). The run service passes it and forwards the values into `residuals.jsonl` (ADR 0130) |
| `--max-elapsed s` | stop cleanly after s wall-clock seconds |
| `--max-steps n` | stop cleanly after n steps of this launch: state `step_limit`, exit 0, the checkpoint written (a continued run counts from its checkpoint; `--max-iterations` instead sets `solver.max_iterations`, which a continued run counts in total). `n` at least 1; not with `chain.sequence` (exit 2). The `start` event's `info` has `max_steps` only when it is given. The run service passes it for a run whose `settings.max_steps` is set, and `--continue-from runs/<id>/output/restart.rcfd` for a run whose `settings.continue_from` names run `<id>` (ADR 0200) |
| `--threads n` | number of worker threads (`RAYON_NUM_THREADS`); results are bit-identical for any thread count (measured, see below) |
| `--precision double` | the only supported value; `single` is rejected with exit 2 |
| `--journal f` | run the case recorded in a service journal (`journal.get`) instead of a case file |
| `--journal-ignore-hash` | with `--journal`: a journal whose create entry records `source.hash` (a session made from a case file, ADR 0735) is refused with exit 3 and both hashes when the file's bytes changed since the service read it; this flag runs it anyway. A journal without `source.hash` is not checked. The file is read relative to the journal's folder, else at the recorded `source.resolved` path |
| `--set path=json` | override one setting before anything else (repeatable): `--set solver.dt=0.05`, `--set solver.algorithm=piso` (a bare word is a string). Malformed argument: exit 2; unknown path or invalid value: exit 3 |
| `--print-settings` | print the resolved settings (defaults filled in, overrides applied) as JSON and exit 0 without running or writing anything |
| `--restart-from f` | start from the solution in restart file `f`; on another mesh the fields are transferred (`--method`, default `gradient`; `--source-case` for files that do not embed their mesh). `rcfd restart <case> --from f` is the same; its `--mesh m` replaces the case mesh by a mesh file. Not combinable with `--continue-from` (which restores the exact state) |
| `--no-chain` | ignore `chain.sequence` and run the base case alone |

The plain output of `--check-only` lists the set-up rules that fired, one line each, as `rcfd check` does (not with
`--quiet`); with `--json` or `--status-json` they are in the `check` event.

`--hostfile` is rejected with exit 2: there is no distributed-memory run yet (F-100).

While a run goes, `monitors.csv` is renewed about every 10 iterations or steps, always as a whole file (F-1797).
Results (`solution.vtu`, `monitors.json`, `monitors.csv`, `report.html`) are written to `--out`
also after an interrupted or failed run.

### Exit codes

| code | meaning | `state` in the final event |
| --- | --- | --- |
| 0 | converged, or a transient run reached its end time (also `--check-only` success) | `converged`, `finished` |
| 1 | runtime or I/O failure (including an unusable checkpoint), a moving mesh that was pressed flat (`end_kind` `mesh_squeezed`, below), or a time step that collapsed (`time_step_collapsed`, below) | `failed` |
| 2 | usage error | |
| 3 | invalid case or settings | |
| 4 | the mesh failed its quality check | |
| 5 | steady run stopped at its iteration cap without meeting the tolerances | `not_converged` |
| 6 | a residual or a field became non-finite, the solver gave up a step that diverged (every solver, F-1650), a divergence guard stopped the run (PISO/PIMPLE, ADR 0067; steady, ADR 0077), or its turbulence quantities ran away (below) | `diverged` |
| 7 | interrupted through the stop file | `interrupted` |
| 8 | `--max-elapsed` reached | `time_limit` |

**`solver.min_iterations` does not hold a run to a count** (ADR 0164 amendment 1, ADR 0166). It only delays the
`convergence.<name>` conditions (stop and interrupt conditions on monitors): they are evaluated from that iteration or
step on. The built-in stops come first and ignore it:
- a steady run stops as soon as its residual targets are met (`solver.tolerance_u`, `solver.tolerance_p`, and `res_nut`
  with a turbulence model; exit 0);
- a run also stops at `solver.max_iterations` (exit 5) or `solver.end_time`.

So `min_iterations = max_iterations` does not make a steady run take `max_iterations` iterations. To run a steady case
for a fixed count, set the residual targets below what the run reaches (for example `tolerance_u = 1e-12` and
`tolerance_p = 1e-12`, as `cases/channel/kepsilon_channel.toml` does) and let `max_iterations` end it.

## Status stream

Every line is a JSON object with `format: "rcfd-status"`, `version: 1`, `event`, `seq` (1, 2, 3, ...
within one launch) and `wall_s`. Events:

- `start`: `cells`, `algorithm`, `steady`, `start_iteration`, `case_hash`, `info` (`driver`, `threads`, `precision`, `continue_from`)
- `iteration`: `index`, `time`, `res_u`, `res_p`, `continuity`, `done`, and for every carried scalar and species `res_<name>` and
  `range_<name>` (`[smallest, largest]`), for the temperature of a run with constant density `res_T` and `range_T` (F-1797). Look at the
  range: a scalar that grows without limit keeps a residual near 1. With `--status-monitors` it also has `monitors`
  (report name to value, `null` when not finite). With `solver.corrector_control = "adaptive"` (ADR 0156) it also has
  `correctors` (the pressure correctors of the step's final outer iteration) and `corrector_cap` (how many estimates so far
  ended at the cap of 10); a `fixed` run's events have neither key. The run service copies both into the step's
  `residuals.jsonl` line (top-level, same names; ADR 0160), only when the event has them, so the lines of every other run
  are unchanged. With `solver.outer_tolerance` above 0 (ADR 1388) it also has `outer_iterations` (the outer iterations of the
  step) and `outer_cap` (the step ended at `solver.n_outer` without meeting the tolerance); these two stay in the event
- `checkpoint`: `path`, `iteration`, `why` (`periodic`, `interrupted`, `time_limit`, `step_limit`, `converged`, ...)
- `snapshot`: `path`, `index`, `time` (a numbered result file, see Output policy)
- `warning`: `message` (for example a run that cannot be checkpointed). A setup-rule warning also has `rule` (id), `path` and
  `category` (including the computed rule `SV301` of ADR 0156, the pre-run pressure-lag estimate, emitted right after
  `start`, and `SV305` of ADR 1385, emitted there or, if only the state at the end shows it, just before `finish` with `fix`).
  A pressure-lag warning of PISO/PIMPLE (ADR 0077, `solver.pressure_lag_check = "warn"`) also has
  `kind = "pressure_lag"`, `step`, `rho`, `cell`, `position`. An adaptive corrector estimate that ends at the cap (ADR 0156)
  has `kind = "corrector_cap"`, `step`, `rho`, `correctors`, `cell`, `position`. A steady run whose residuals have grown
  (below) has `kind = "residual_growth"` and the fields of the `finish` event's `residual_growth`. A run whose turbulence
  quantities ran away (below) has `kind = "turbulence_range"` and the fields of the `finish` event's `turbulence_runaway`.
  A run in time whose steps `fluid.convective_diagonal = "kept"` holds back (below) has `kind = "held_back"` and the fields of the
  `finish` event's `held_back`, as they are at its first such step. A gas run in time whose `fluid.inner_tolerance` is too loose for its
  steps (below) has `kind = "loose_tolerance"` and the fields of the `finish` event's `loose_tolerance`. One whose pressure solves
  end too early (below) has `kind = "pressure_floor"` in the same way. One with steps that used up their passes (below) has
  `kind = "unsettled_steps"`. A steady run whose pressure
  swings (below) has `kind = "pressure_mode"`, `iteration`, `since`, `growth`, `cell`, `position`, `patch` and `fix`.
  A steady run that lowered the relaxation of a carried quantity by itself has `kind = "relaxation_lowered"`, `quantity`, `iteration`,
  `relax`, `value`, `cell` and `given` (F-1797).
  A run with `solver.algorithm = "coupled"` whose linear solve left the mass balance unsolved, as it can on a mesh one cell deep, has
  `kind = "mass_balance_unsolved"`, the `iteration` and the `tolerance`; its message names `solver.pressure_rel_tol` (F-1482)
- `check` (only from `--check-only`): `ok`, `exit_code`, `cells`, `diagnostics`, `rules` (setup-rule diagnostics, `id severity category path message [fix]`), `mesh` (quality report)
- `finish`: `state`, `exit_code`, `ok`, `iterations`, `time`, `reason`, `elapsed_s`. A run that ended because its moving mesh was
  pressed flat also has `end_kind` = `mesh_squeezed`, with every solver (F-1739); so has its `status.json` in a project.
  In the same way `end_kind` = `time_step_collapsed` (F-1748) stands for a run in time that could not reach its end: its time no longer
  advanced, or 1000 steps one after the other were each shorter than 1e-9 of its longest step and of the time that was left. A run stopped by a divergence guard
  (state `diverged`) also has `divergence` (ADR 0077): `solver` (`steady` or `transient`), `kind` (steady: `non_finite`,
  `continuity_growth`, `velocity_runaway`, `pressure_runaway`, `residual_growth`; transient: `non_finite`, `courant`, `lag_amplification`;
  both: `turbulence_range`, below, and `field_growth`, [a carried quantity that grew](case-schema.md#a-carried-quantity-that-grows-solvergrowth_guard)),
  `quantity`, `iteration` (steady) or `step`, `outer`, `stage` (transient), `cell`, `position`, `value`, `limit`, `last_good`
  (steady: the iteration with the smallest continuity before the trip; transient: the previous step). `summarize_stream`
  passes it on as `divergence`. A run that ended because a step broke down has `kind` `non_finite`; `quantity` and `cell` are
  `null` where the solver names none, and `value` and `limit` are always `null`. A run that diverged ends so also when a step
  limit, a time limit or a stop falls on the same step. A run ended by `solver.value_range_guard = "stop"` has `kind`
  `value_range`; with the default `warn` the event has `value_range` instead, if the last values were outside every sensible
  range ([the key](case-schema.md#values-that-explode-but-stay-finite-solvervalue_range_guard)). With `solver.corrector_control = "adaptive"` the event also has `correctors` (ADR 0156):
  `mode`, `steps`, `mean`, `max`, `last`, `estimates`, `cap_bound`, `triggered` and `log` (one
  `[step, correctors, rho, cap_bound, triggered]` per estimate). With `solver.outer_tolerance` above 0 it also has
  `outer_iterations` (ADR 1388): `steps`, `mean`, `max` and `at_cap` (steps that ended at the cap).

### A steady run whose residuals have grown (ADR 1387)

A steady run can leave its solution without diverging: it then goes on to its iteration cap and its forces and pressure drops
are of no use. `rcfd run`, the service and the MCP tools say so when one of the two flow residuals has been above ten times
its lowest level for 50 iterations. The level is the largest value of 50 iterations in a row, so a single dip or spike and a
residual that stands still or cycles do not count.

* During the run: one `warning` event, `kind = "residual_growth"`.
* At the end, if the run did not converge and the residual has not come back down: `reason` of the `finish` event ends with
  the same sentence, and the event has `residual_growth`: `quantity` (`res_u` or `res_p`), `lowest`, `lowest_iteration`,
  `largest`, `largest_iteration`, `factor`, `found_at` and `message`. The report page and the last line of `rcfd run` have it
  too, and so have `run_headless`, `read_status_stream`, `run_status` and `read_metrics`.

The state and the exit code stay those of the run (`not_converged`, 5, at the cap). `solver.steady_divergence_guard =
"residual_growth"` ends the run at once instead, with state `diverged` and exit code 6. The message names
`solver.velocity_correction = "face_flux"` when the run uses `simplec` with the gradient correction on a mesh with faces of 55
degrees or more.

Not reported: growth of less than ten times, a residual that is high from the start, the residuals of energy, turbulence and
scalars, transient runs, and the inner steps of `[mesh.adapt]`. "Not converged" is the only word there.

### A run in time that lags with `fluid.convective_diagonal = "kept"` (ADR 1704)

`kept` holds a cell that takes gas in back until the inner iterations of the step have caught up. They need several times the flow
Courant number `u dt / dx` of that cell. With fewer the run is stable and its steady end can be right, but **its values in time are
wrong**. At the end of each step rcfd computes how much of the change is still held back. A step lags when that is above 1 percent of
the change over the step, or of what `fluid.inner_tolerance` allows if that is larger, for the temperature or the velocity. The inner
iterations go on until the step does not lag, up to `fluid.inner_iterations`.

* During the run: one `warning` event at the first such step, `kind = "held_back"`.
* At the end: `reason` of the `finish` event ends with the same sentence, and the event has `held_back`: `steps` (how many lagged),
  `first_step`, `quantity`, `left` with its `unit`, `cell` and `step` (the most that was left, an upper bound), and `message`. The report
  page, the last line of `rcfd run`, the status of a session, `run_status` and `read_metrics` have it too.

State and exit code stay those of the run. What to do: raise `fluid.inner_iterations` or shorten `solver.dt` until the message is gone.

### A gas run in time whose inner tolerance is too loose (ADR 1725)

With `fluid.density = "ideal_gas"` and `pimple` a step ends when its inner iterations change the gas by less than `fluid.inner_tolerance` times the
largest temperature, pressure or speed of sound. A short step may change it by less than that anyway: then the step stops with part of its change
missing, and so does every other. rcfd adds up what the steps left, estimated from how fast the iterations closed in, and says so when it is
more than 1 percent of the way the temperature or the velocity went. A flow that has settled is not reported.

* During the run: one `warning` event, `kind = "loose_tolerance"`, at the step where it is found.
* At the end: `reason` of the `finish` event ends with the sentence, and the event has `loose_tolerance`: `steps` (that ended by the
  tolerance), `first_step`, `quantity`, `share` (of its change that is missing, an estimate; the measured error was up to 1.8 times it), `tolerance`,
  `enough` (the tolerance to set) and `message`. The report page, the last line of `rcfd run`, the status of a session, `run_status` and
  `read_metrics` have it too.

State, exit code and results stay those of the run. The check of a case has the rule `SV322` for a tolerance that is too loose whatever the gas does.

### A run in time whose pressure solves end too early (ADR 1727)

A linear pressure solve ends when its residual has fallen by `solver.pressure_rel_tol`, or is below `solver.pressure_abs_tol`. The residual is the flow that does not
balance (m3/s, kg/s for a gas, over all cells), so the second is an absolute number that has to fit the size of the flow. If it is too large, every step leaves part of the
imbalance it had to remove. rcfd adds that up and says so when it is more than 2 percent, counting nothing below 2e-4 of the flow through the cells.
**The built-in 1e-14 can be too large as well**: a flow at 1 mm/s was up to 1.3 percent off in boxes of 1 mm and 0.1 mm, and useless in one of 0.01 mm.

* During the run: one `warning` event, `kind = "pressure_floor"`, at the step where it is found.
* At the end: `reason` of the `finish` event ends with the sentence, and the event has `pressure_floor`: `solves` and `at_floor` (how many pressure solves there were and how many
  this ended), `residual_left` (the part of their first residual that was left, on average), `share`, `first_step`, `tolerance`, `set_key` and `set_value` (what to set) and `message`. The report page, the
  last line of `rcfd run`, the status of a session, `run_status` and `read_metrics` have it too.

State, exit code and results stay those of the run. How far the values are off depends on the flow: 0.06 to 4 percent in the runs measured. With two phases it can be 2.5 percent before anything is said;
leave the key out there. Overset meshes are not looked at.

The sentence names one key. In a small flow, and wherever `solver.pressure_abs_tol` is not set, it is [`solver.flow_abs_tol = 1e-10`](case-schema.md#the-floor-of-the-linear-solves-as-a-part-of-the-flow-solverflow_abs_tol-f-1647-adr-1728): the momentum solves
have a floor of their own there, which `pressure_abs_tol` does not reach (1.3 percent). Where you set `pressure_abs_tol` and the flow is not small, it is the value that would do.

**A steady run** goes on with the rest in its next iteration, but a floor that is too large keeps it from its tolerances. If it ends as `not_converged` and the floor ended the pressure solves of the last 20
iterations with over a tenth of their first residual left on average, `reason` says so and the `finish` event has `steady_floor` (ADR 1728): `at_floor` (how many of the `window` of 20), `residual_left`,
`tolerance`, `set_key` and `set_value` (what to set) and `message`. It is shown in the same places.

### A run in time whose steps did not settle (ADR 1812)

Two solvers repeat a time step in passes until its values stop changing: `pimple` with `fluid.density = "ideal_gas"`, up to `fluid.inner_iterations` passes or until
`fluid.inner_tolerance` is reached, and `pimple` with constant density and `solver.outer_tolerance`, up to `solver.n_outer`. A step whose passes run out first is taken as it is,
and the run goes on. rcfd counts those steps, and says so when the case sets the tolerance itself (for the gas: to another value than the default 1e-8), or when the last change of a
step is more than 1000 times the tolerance. With the default tolerance about one sound run in six of the tests had such a step (ADR 1812, amendment 1).

* Every run with such a step: the `finish` event, the status of a session, `run_status` and `read_metrics` have `unsettled_steps`: `unsettled` of `steps`, `first` and `worst` (each `step`, `time` and
  `change`, the last change in the unit of the tolerance), `tolerance` and `passes` with the names of their keys (`tolerance_key`, `passes_key`).
* A run that says so: one `warning` event, `kind = "unsettled_steps"`, at the step where it first holds. At the end `reason` ends with the sentence, `unsettled_steps` has it as
  `message`, and the report page and the last line of `rcfd run` have it too.

State, exit code and results stay those of the run. Mass and values may be wrong in the steps that did not settle, and `change` says how far they were from it.
rcfd names no cure, because none has been shown to help in general. The monitor `inner_iterations` of a gas run and `outer_iterations` in the `iteration` events show every step. Nothing is said where the number of passes is fixed: `piso`, `pimple`
without `solver.outer_tolerance`, two phases, and the `compressible` solver, which has none.

### A run whose turbulence quantities ran away (ADR 1415)

k, omega, epsilon or nuTilda can grow without bound while velocity and pressure stay finite, so the run ends as if nothing had
happened. Every steady iteration and every time step looks at them, for every model that solves for them. The upper limit is
1000 times the largest of the quantity's start, its prescribed boundary values and what the speed of the flow explains:
`U^2` for k, `U / y` for omega, `U^3 / y` for epsilon, `U L` for nuTilda (`U` the largest speed, `y` the smallest distance of a
wall cell from its wall, `L` the diagonal of the mesh, each the largest limit seen so far in the run). A stress of the Reynolds
stress model is a covariance and cannot be larger than `2 k`, so its size may be 1000 times twice the reference of k, with the speed before the step (ADR 1534). For
the quantities of a plugin only a value that is not finite counts.

**The run ends there** (since 2026-12-26, ADR 1534): at the first iteration or step outside, with state `diverged`, exit code 6 and
a sentence as its `reason` that names the quantity, its value, the limit, the step and the cell, such as "omega has run away: ...".
The results up to there are written, but they are not a solution. A session of the service and a project run end as `failed` with the
sentence, a study point is `failed`, a map point `diverged`, a candidate of a design study is rejected, and a chain stops at that stage.
A run in range gives the same results as before. What to do: when the sentence names `turbulence.convection`, the case uses a scheme
without a limiter there (rule [SV309](case-schema.md)); set `"tvd_van_leer"` or `"upwind"`, on a mesh with tetrahedra
always `"upwind"` (ADR 1820).

**To switch it off**, write `stop_on_runaway = false` under `[turbulence]`, or start with `--set turbulence.stop_on_runaway=false`.
The run then goes on to its end, as it did before:

* During the run: one `warning` event, `kind = "turbulence_range"`, at the first step outside.
* At the end: state and exit code are those of any other run, so **a script that looks only at the exit code does not see it**; nor do
  `ok`, the status words of a study and a map, and a design study, which uses the numbers of such a candidate. `reason` of the
  `finish` event ends with the sentence, unless the run ended `diverged` or `failed`, whose own message stays as it is.

Either way the `finish` event has `turbulence_runaway`: `quantity`, `value`, `limit`, `cell`, `position`, `step` and `message`. The
report page, `rcfd run` and `status_json` have it too.

**`turbulence_runaway` is the one member to look for** (ADR 1534). It is there if and only if a quantity left its range, and the
numbers of the run are then not a solution, whatever state and exit code say. It is also in the `outcome` of `run_headless`, the
answer of `read_status_stream`, `stage_finish` and `chain_finish`, a session that finished (`converged` is `false` then), the rows of
`session.list`, `run_status`, `wait_run`, `list_runs` and `compare_runs`, and `RunResult.turbulence_runaway` in Python. The tables of
`rcfd study`, `rcfd map` and a design study have its sentence in `message`.

When the run is ended, there is no `warning` event, and `divergence` has `kind = "turbulence_range"` with `quantity`, `iteration` or
`step`, `cell`, `position`, `value`, `limit` and `last_good`. If the same step ends with a message of its own, such as that of a
divergence guard, that message stays. The coarse pre-solve of `initial.method` is not ended. A case without the key and one that
says `true` have the same hash; one that says `false` has its own.
Low values are not reported: a cell at the model's floor is no runaway.
A run that is continued or restarted from the file of a run that ran away takes the large values for its start and says nothing.

### A steady run whose pressure swings (ADR 1421)

With `solver.velocity_correction = "gradient"`, the default, the pressure of a steady `simple` or `simplec` run can swing from one
iteration to the next on steep faces, and the swing can grow. `rcfd run` and the service say so once, with a `warning` event of
`kind = "pressure_mode"`: `iteration`, the iteration `since` which it has grown and how many times (`growth`), the `cell` where
it is largest, its `position` and the nearest `patch`. `solver.velocity_correction = "face_flux"` (in `fix`) cures it and has the
same converged solution.

The same event tells of a second cause (ADR 1580). A steady `simplec` run whose boundary sets the pressure (`opening`,
`pressure_outlet`, `vent`, `pressure = "fixed"`) can swing on any mesh, most of all an open room with a jet, because the flux
correction is not complete at those faces. Then the message and `fix` name `solver.simplec_boundary_compensation = true`: start
the run again with it ([an example](fan-flow.md)). It stopped the swing in the room and in every box that was tried (ADR 1570); a
strong `vent` can need more ([the key](case-schema.md)). On a mesh with faces of 45 degrees and the gradient correction the event
keeps to the first cause.

The notice comes when the pressure change has flipped its sign in every one of the last 100 iterations and grown tenfold in
them, or in the last 11 while it doubled and stands 10000 times above its lowest value. For the second cause it also comes when the
swing has doubled in ten iterations and stands 100 times above the largest one of iterations 3 to 12. A swing that dies out or
stands still is not reported, nor is one that has neither cause, nor any with
`solver.steady_divergence_guard = "residual_growth"`, whose stop has a sentence of
its own. The run goes on, and its state, results and exit code are those it would have had.

The MCP tool `read_status_stream` (service method `status.read`) summarises such a file; the
tool `run_headless` (service method `run.headless`) produces the same stream through the service.

### A steady run with heat on joined ends (ADR 1906)

A piece whose two ends are a periodic pair stands for a long pipe or channel. At constant density a steady run (`simple`, `simplec`) takes the cell across the joined faces from the last iteration, so heat that a source puts in leaves the piece over many iterations. `res_T` measures the change of one iteration: it can be below the tolerance with much of the heat missing. **Compare the heat at the walls (`heat_flow`) with the heat put in.**

With a wall at a fixed temperature, what is missing falls by a factor of e (2.7) in about

`N = D / (4 St L) * (1 + c n (1 - a) / a)`

iterations: D the hydraulic diameter, L the length of the piece, n the cells along it, St the Stanton number, a = `energy.relax`, c about 1.4, larger with very thin cells at the wall. In air at a Reynolds number of 50,000, D / (4 St) is about 80 diameters. So a piece of one diameter with 20 cells along it takes about 80 iterations per factor with `energy.relax = 1` and 340 with 0.9. Five factors leave 0.7 percent. In a laminar flow St is small and N can reach tens of thousands. The rule was checked on half a channel of 7 cells along the flow, with `energy.relax` 1, 0.9 and 0.7: it met the measured number within 6 percent.

* `energy.relax = 1` is the quickest help. It was stable in the five laminar runs of ADR 1906 that used it, and no slower than 0.9 in the two that were run with both, on bricks and on slanted cells. Other kinds of runs were not tried.
* A longer piece needs fewer iterations.
* The rule does not hold for walls with a given heat flow.

At the end of such a run rcfd forms the balance from its own temperature equation. If more than 1 percent of the heat is missing, the run says so: one `warning` event of `kind = "joined_heat"`, the sentence at the end of `reason`, and `joined_heat` in the `finish` event, with `heat_in` and `heat_out` in W, and two parts of the larger of them:

* `unsettled`: still on its way. More iterations bring it down.
* `by_flow`: lost or won because the two ends carry flows that differ, by `flow_gap` of the flow. It is seen on meshes whose cells at the joined ends are slanted, and where something that slows the flow, such as a porous zone, touches one of the ends; it grows with the absolute temperature. More iterations do not change it; compare `mass_flow` at the two ends.

The state and the exit code stay as they are. Not judged: runs with an opening, in time, with a gas, with `radiation`, with `[solids]` or with cells held at a temperature.

## Checkpoints

A checkpoint (restart file) is a checksummed `rcfd-io` container holding velocity, pressure, face fluxes, the
iteration counter and (with the energy equation) temperature, tied to the mesh by its content hash. Since ADR 0031 it also
holds the mesh itself (section `mesh`) and, for transient runs, the time, the step counter and the BDF2 history
(`meta.engine` is `steady` or `transient`; old files stay readable).

A checkpoint is available for:

- steady SIMPLE/SIMPLEC laminar runs, with or without the energy equation;
- transient laminar constant-density PISO/PIMPLE runs without energy equation, scalars, statistics, frozen flow, solids, rheology
  or user functions;
- those runs without the energy equation and with `turbulence.model = "k_epsilon"`, `"k_omega_sst"` or, steady only,
  `"k_omega_wilcox"` (F-1314, ADR 1383; F-1217, ADR 1478).

- of those transient runs, also the ones on a sliding mesh whose rotor turns at a constant `mesh.sliding.angular_velocity`, laminar or
  with `k_omega_sst` (F-1452, [ADR 1591](adr/1591-f1452-registration-a-sliding-run-goes-on-from-its-restart-file.md)), see [below](#a-run-on-a-sliding-mesh).

Other runs (compressible, other turbulence models, energy or scalars in transient runs) report a `warning` event instead of
writing one, and `--continue-from` fails with exit 1.

What a continued run gives (F-1317, [ADR 1395](adr/1395-f1317-registration-restart-files-of-laminar-runs-that-hold-their-whole-state.md)):

| Run | File | Continued run |
| --- | --- | --- |
| steady, also with a rotating frame, `solver.bulk_velocity`, `physics.body_force`, buoyancy, `solver.pseudo_control`, `bc_kind` boundaries, components, a mixing plane, `rheology`, solids in a prescribed flow, Rosseland radiation | holds the whole state | the bits of the uninterrupted run |
| transient, also with `bc_kind` boundaries, components, a mixing plane and `solver.corrector_control = "adaptive"` | holds the whole state | the bits of the uninterrupted run |
| steady with scalars or species (chemistry too), P1 radiation, an electric potential or two-way particles | written; lacks that state and names it in `meta.not_held` | the same converged solution, after some more iterations |
| the same, where a species with chemistry or a scalar with `source_udf` has no fixed value on any boundary or in any zone and no zone source with a `linear_coefficient` above 0 | written, with the same note | the level is only kept if the source of the chemistry or user function sets it; the messages say so |
| steady with a scalar or species that has none of these: only its start sets its level | none | - |
| any run with a dynamic mesh; an adapting mesh | none | - |

- A run whose file lacks a state says so once, when it ends or stops: a `warning` event of `kind = "restart_state_not_held"` with the
  names and what each starts from. A run that writes no file gives the reason in the same place.
- The run that continues from a file without a state that its case reads gives one `warning` of `kind = "restart_state_missing"`, also
  on the error stream of `rcfd run`; the report of `--restart-from` has the names in `missing`. This is also how a file of an rcfd from
  before F-1317 is continued: as before, now with the words.
- With a turbulence model or `rheology` the file also holds what the viscosity of the next iteration is computed from (F-1436,
  [ADR 1600](adr/1600-f1436-registration-continued-runs-with-the-bits-of-the-uninterrupted-one.md)): the boundary velocity of `outflow` and of `mass_flow` with a source patch, and the faces with
  backflow of a `pressure_outlet`; for `turbulence.wall_function = "non_equilibrium"` also its boundary pressure and the body force of a
  rotating frame. An older file lacks them and is continued as before, with the same warning.
- A transient run with `bc_kind` boundaries (F-1455, [ADR 1601](adr/1601-f1455-registration-restart-files-for-runs-in-time-with-an-outlet-that-follows-the-flow.md)) writes a file
  too: all kinds, laminar or with `k_omega_sst`. The file names the kind of each patch in `meta.boundary_kinds`, and a run continues
  from it only with the same kinds; otherwise the error names the patch. With a dynamic mesh or a rotating frame that a motion turns
  at a changing speed it writes no file and continues from no transient file, since the state of the motion is in none.
- **A transient run that starts from a steady file** on the same mesh also takes the pressure of the outlets that relax it (`vent`,
  `total_pressure_inlet`, `radial_equilibrium_outlet`, `target_mass_flow_outlet`), where the patch has the same kind in both. The
  report of `--restart-from` names these patches in `boundary_pressure`. A steady file from before F-1455 does not name the kinds: the
  outlets then start from the initial field, as before, and need some steps to find their pressure again.
- **A file from another system** (F-1353, [ADR 1431](adr/1431-f1353-registration-a-restart-file-goes-from-one-system-to-the-other.md)).
  The points of a generated mesh can differ in their last digits between Windows and Linux. The run continues from such a file when the
  mesh in it has the same topology and no point is further off than 1e-10 of the largest coordinate and 1e-6 of the shortest edge at
  that point. One `warning` of `kind = "restart_mesh_rounding"` names the largest distance (`largest_difference`), and the report of
  `--restart-from` has it in `mesh_rounding`. The same holds for a case whose geometry was changed by less than that. A mesh that differs
  by more is another mesh, as before.
- The 120 mm fan with the c-grid constructions `offset_seam` and `offset_seam_refinable` cannot go from one system to the other with
  its generator: the points then differ by 6e-5 to 3e-2 of its size, because the mesher takes decisions that hang on a last digit.
  It can with a mesh file, see [the next section](#taking-a-fan-to-another-system). The meshes of
  `offset_seam_settled` differ by rounding only, within the bound above.
- A reaction with several steady states may reach another one, because the species start from their initial values. In the tested case
  with two states (ADR 1395, row C2b) all ten starts reached the state of the uninterrupted run.
- A user function (`udf`) must not keep values from one call to the next: the file cannot hold them, and rcfd cannot see it.
- An rcfd from before F-1317 reads a new file without a word, ignores the new state and gives the result it gives with its own file.

How far runs that an rcfd from before F-1317 continued were off, one small case each, stopped after 40 iterations or steps (largest
difference of velocity or pressure over its largest value):

| Setting | 1 later | 40 later | Converged |
| --- | --- | --- | --- |
| rotating frame, `simplec` | 3e-16 | 8e-16 | 1e-15 |
| `solver.bulk_velocity` | 1e-2 | 2e-3 | 3e-16 |
| buoyancy, `simplec` | 0.8 | 4e-5 | 5e-11 |
| `physics.body_force`, `simplec` | 3e-2 | 1e-6 | 1e-11 |
| `solver.pseudo_control` | 8e-3 | 6e-5 | 2e-11 |
| fan | 0.3 | 6e-3 | 3e-12 |
| porous jump | 5e-2 | 5e-4 | 4e-11 |
| fan boundary | 3e-5 | 2e-9 | 2e-15 |
| network outlet | 0.9 | 6e-6 | 3e-11 |
| vent | 0.3 | 9e-5 | 1e-11 |
| total pressure inlet | 3e-2 | 5e-6 | 1e-13 |
| target mass flow | 5 | 1e-2 | 1e-13 |
| radial equilibrium | 0.4 | 2e-5 | 1e-11 |
| `rheology.relax` below 1 | 1e-4 | 4e-8 | 2e-15 |
| fan, transient | 0.7 | 3e-2 | not steady |
| mixing plane | 0.2 | 6e-5 | 2e-10 |
| mixing plane, transient | 7e-2 | 1e-4 | 4e-15 (200 later) |

A steady run that had converged after it was continued is right; one that ended at its iteration cap soon after is off by about the
middle column, and a transient run with a fan is off for good.

A checkpoint of a run with a turbulence model also holds the state of the model: its two fields, the eddy viscosity of the cells and
wall faces, the branch of the hysteresis wall treatment, the old time levels, and for a steady run the wall-pressure terms of the
last iteration and the acceleration of `solver.bulk_velocity`. A continued run gives the bits of the uninterrupted one, in a rotating
frame and with periodic seams too. Its `meta.kind` is `rcfd-turbulent-checkpoint` and `meta.turbulence` names the model; an rcfd from
before F-1314 refuses it ("not an rcfd simulation checkpoint"). What it does not do:

- it starts a run with the same model on the same mesh only: no laminar file into a turbulent run or the reverse, no transfer to
  another mesh, no `--interpolate-checkpoint`. A steady file starts a transient run;
- coefficients, variant, wall options and schemes come from the case and are not compared with those of the file;
- a steady run with scalars, chemistry, solids, radiation, an electric potential, phase change, two-way particles, a mixing plane or
  an adapting mesh writes none; a transient one none with a moving or overset mesh either;
- a file of an rcfd from before F-1317 lacks the controllers of `solver.pseudo_control` and `solver.corrector_control = "adaptive"` and
  the relaxed values of `bc_kind` boundaries and components: they start anew, with a warning. New files hold them.

The design loop on the runner does not use such a file as a warm start: the next condition starts cold and says so.

`--continue-from` refuses a checkpoint of a different mesh or a damaged file; `--restart-from` transfers the solution onto the
new mesh instead. A transient restart on the same mesh continues bit for bit like the uninterrupted run (measured: PISO Euler,
PISO BDF2, PIMPLE BDF2). After a mesh change the time is kept but the BDF2 history starts fresh.

Field transfer methods (`rcfd-post::remap`): `nearest`, `inverse_distance`, `least_squares`, `gradient`, `conservative` and
`conservative_overlap`; measured orders and conservation are in the addendum of `docs/adr/0031-wave19c-restart-chain.md`.

Measured on a 12x12 lid-driven cavity (tolerances 1e-7): a run stopped after 30/40 iterations and
continued from its checkpoint stops after the same 111 iterations as the uninterrupted run, and the
solution files are byte-identical; 25 steps after a restore are bit-identical to 25 uninterrupted
steps. `--threads 1` and `--threads 4` give byte-identical solution files. The residual
normalisation history restarts at the restore, so for runs that are restored in the middle of a
transient phase the stopping iteration is not guaranteed to be identical.

### A run whose mesh or frame moves

(F-1473, [ADR 1606](adr/1606-f1473-registration-a-moving-run-does-not-continue-silently-from-a-file-without-its-motion.md).) A run with `[dynamic_mesh]`, with a rotating frame of changing speed or with
`[mesh.overset]` writes no restart file, so a file it is given is always of another run. It never continues one as if it were its own:

| The run has | Steady file, `--restart-from` | Transient file of a run at rest, `--restart-from` | Any file, `--continue-from` |
|---|---|---|---|
| a dynamic mesh | starts at time 0 | starts at the time of the file, see below | error that names the motion |
| a frame of changing speed | `restart.from` is refused; a chain starts at time 0 | error that names the motion | error that names the motion |
| an overset component | error that names it | error that names it | error that names it |

To let a flow settle at rest and then move a wall or let a body go, start the run with the dynamic mesh by `--restart-from` from the
transient file. It takes the fields, the old levels and the time of the file; the report says `initialised` (`transferred` from another
mesh), and in `motion` that the motion starts anew. A body starts from the state in its case. A prescribed motion is a function of
the time, so its expression must not have moved the wall by the time of the file, for example
`"0.05 [m/s^2] * max(t - 0.24 [s], 0 [s])^2"` for a file at 0.24 s; otherwise the whole way would fall into the first step, and the
error says how long it is. With `bc_kind` boundaries only a steady file starts such a run on the same mesh.

### A run in time from a steady one

(F-1620, [ADR 1701](adr/1701-f1620-registration-a-run-in-time-that-starts-from-a-steady-run.md).) To see whether a flow that does not
settle moves by itself, or to skip the long start of a run in time, let the steady run write its restart file and start the run in
time from it:

```
rcfd run steady.toml --out steady
rcfd run in-time.toml --out in-time --restart-from steady/restart.rcfd
```

The second case has `solver.algorithm = "piso"` or `"pimple"` and the same mesh. `restart.from` in the case and a `chain` do the same;
`--continue-from` refuses such a file, because it only continues a run of the same kind.

- The run starts at time 0 and its first step is Euler, also with `bdf2`, which has no older level yet.
- Taken over: velocity, pressure, face fluxes, the temperature (also in solids), and the state of `k_epsilon`, `k_omega_sst` and
  `k_omega_wilcox`. The model has to be the same, and with a model the mesh too.
- Scalars, species, and a temperature that the steady run did not solve for start from their initial values. The report has them in
  `missing`, and one `warning` of `kind = "restart_state_missing"` names them.
- The viscosity, the density, the schemes and the boundary values are those of the new case. The restart file does not record the fluid, so
  a start with another one gives no message: check that both cases have the same.
- A steady flow is not exactly at rest in time: the face velocities depend a little on the relaxation in one run and on the time step in
  the other. Leave out the first part of the run before you judge whether the flow moves.
- Until F-1620 the first step took the old time level of the temperature from the initial field of the case, not from the file, so the
  temperature fell back towards the initial field.

### A run on a sliding mesh

(F-1452, [ADR 1591](adr/1591-f1452-registration-a-sliding-run-goes-on-from-its-restart-file.md).) The options and the file are those of every other run: `--checkpoint`, `--checkpoint-every`,
`--continue-from`, `--restart-from`. The file also holds the angle of the rotor and what the next step reads from the last one (the
velocity of the rotor walls, those at rest too, and with BDF2 the volumes, the mesh flux and the flux defects of the last step), in sections `sliding.*`.
The continued run builds the joined mesh again at that angle, compares it with the mesh in the file and goes on with the bits of the
uninterrupted run. It works for the full annulus and the sector, from a generator or a named pair, `piso` and `pimple`, Euler and BDF2.

- No file, with a `warning` that gives the reason, and an error for `--continue-from`: a rotor driven by a motion
  (`mesh.sliding.motion`), the planar slider, rotor walls that deform, a run whose last step diverged.
- The equal bits are checked with the options of `[mesh.sliding]` in the table of the record, amendment 3, `resting_walls` among them,
  and not with `mesh.sliding.pressure.turning_walls`.
- A case with `[mesh.sliding]` takes no `bc_kind` boundary at all, so no file of a sliding run holds one.
- A file continues the same case only. Another mesh, another `angular_velocity` and a case without `[mesh.sliding]` are errors; nothing
  is transferred to another mesh. Reports, `dt` and the end time may change.
- A transient file of a run at rest does not start a sliding run. A steady file of the frozen join does, at angle 0, as before.

### Taking a fan to another system

(F-1366, [ADR 1450](adr/1450-f1366-registration-a-fan-goes-to-the-other-system-with-its-mesh-file.md).) A stopped run of
`mesh.generator = "axial_fan_sector"` goes on on another system when both read the same mesh file:

1. On the system on which it ran, call the project tool [`build_mesh`](mcp-tools.md) with the family `axial_fan_sector` and the
   keys of the case's `[mesh.fan]` as `params`. With the same version of rcfd its mesh is that of the run, bit for bit. It writes
   `meshes/<name>.rcfdmesh`, which also holds these keys.
2. In the case, replace `source = "generator"` and `generator = "axial_fan_sector"` in `[mesh]` by `source = "file"` and
   `file = "../meshes/<name>.rcfdmesh"`. Leave the rest as it is; `[mesh.fan]` is no longer read.
3. Take the case, the mesh file and the restart file to the other system and run `rcfd run <case> --continue-from <restart file>`.

Do step 1 before you give up the first system: the restart file alone is not enough, because `mesh.file` does not take one. If you
know that a run will move, make the mesh file before the first run. A boundary of the case that is no patch of the file is an error
that names it. `inspect_mesh` shows from which file the case takes its mesh, and with which keys the file was built.

`rcfd convert` does not serve here. The OpenFOAM folder that it writes does not hold the rotation between the two seams of a sector.
`rcfd convert` and `rcfd check-mesh` do not say so; a run with that folder is refused with "periodic patches seam_lo/seam_hi are not
matched by the periodic transform".

## Chains

`rcfd run` on a case with `chain.sequence` runs the stages in order (case-schema.md, `chain`). Every status event carries a
`stage` field. A chain adds these events:

- `stage_start`: `stage`, `index`, `of`
- `restart`: `stage`, `report`
- `stage_finish`: `stage`, `exit_code`, `state`, `accepted`, and `turbulence_runaway` if the stage ran away (above)
- `chain_finish` (closing): `ok`, `exit_code`, `state`, `stages_run`, `stages`, and `turbulence_runaway` of the first stage that
  ran away, with its `stage`: a later stage starts from that state and does not see it

The exit code is that of the first stage that did not end with 0 (a steady stage at its iteration cap, exit 5, is accepted with
`allow_unconverged`). `summarize_stream` reports the last `finish` event, which is that of the last stage run, and the
`turbulence_runaway` of `chain_finish`.

## Setup check

`rcfd check <case> [--json]` validates the settings, builds the simulation, checks the mesh and evaluates the setup rules. It exits 0
(also with warnings and infos), 3 (invalid case or an error-level rule) or 4 (mesh failed). `--json` prints one object with the keys
`ok`, `exit_code`, `diagnostics`, `rules`, `mesh`. `rcfd validate` prints the rule diagnostics too; `rcfd run` stops with exit 3 before
solving on an error-level rule and reports warnings as `warning` events. For a chain, `rcfd check` checks the base case; each stage is
checked when it starts.

A transient run with `solver.time_scheme = "bdf2"` is not second order in time with every setting. Which settings were measured,
how to check your own run with three step sizes, and which two keys help is under "Order in time" in the
[case schema](case-schema.md).

## Output policy and statistics (F-116)

Settings of the case, honoured by `rcfd run` and by `run.headless` with an `out_dir`:

- `output.write_interval = N`: every N steps write `<out>/snapshots/snapshot_<step>.vtu` (and a `snapshot` event);
  `output.retain_snapshots = K` keeps only the newest K (0 keeps all).
- `output.retain_checkpoints = K` (backup retention, default 1): with `--checkpoint-every n` and K > 1 the periodic
  restart files are `<checkpoint>.<step>` and only the newest K remain; the end-of-run, interrupt and time-limit
  checkpoint is always written to `<checkpoint>` itself. K = 1 keeps the old behaviour (one file, overwritten).
- `output.fields = ["U", "p", ...]` limits the variables written to `solution.vtu` and the snapshots (empty = all;
  `statistics` selects all statistics fields, single ones such as `ux_mean` are accepted).
- `statistics.enabled` (transient piso/pimple runs): time-weighted mean, rms, std, min and max of `statistics.fields`
  (default `ux uy uz p`; also `speed`) from `statistics.start_time`. Fields `<name>_mean/_rms/_std/_min/_max` appear
  in the VTK files and can be probed and reported like any other field. Definitions are in `crates/rcfd-api/src/stats.rs`
  (end-of-step values weighted by the step width after the start time).
- The wall-clock limit (`--max-elapsed`) and the stop file (`--stop-file`) are the F-121 controls described above and
  work for transient runs too.

Not covered:

- Statistics are not part of a restart file (a transient run with statistics.enabled cannot be restarted).
- No statistics for the compressible solver or steady runs. A steady run has means over its iterations instead (next section).
- No cumulative time-averaging restarts.
- No time-based (rather than step-based) write interval.

### Means over the iterations of a steady run (F-1622, ADR 1703)

Some steady runs never settle: the residuals stop falling and every report circles about a value. The last state is then one
arbitrary point of the cycle. The table `[iteration_means]` of the case ([keys](case-schema.md#iteration_means-f-1622-adr-1703))
averages reports and fields over the iterations from `from` on, or the reports over the `last` N.

`<out>/iteration_means.json` holds the window and, for each report, `mean`, `min`, `max` and, where the values repeat, `period` (in
iterations), `cycles` (whole cycles in the window), `mean_whole_cycles` (over the last whole cycles only: the number to read) and
`repeat_error`. The mean fields are in `solution.vtu` and in the snapshots beside the last state, as `ux_iteration_mean` and so on, and
can be shown like any other field.

**What the mean is not.** An iteration is a step of the solver with under-relaxation and has no length in time. The mean is a mean
over the states that the solver passed through, each with the same weight:

- It is no time average, and the period is no frequency.
- `min` and `max` show how far the solver wanders, and say nothing about the unsteadiness of the real flow.
- The mean fields do not satisfy the flow equations exactly, because these are not linear. Read integrals such as a mass flow or a
  force from the mean of the report, not from the mean fields.

If the flow itself is unsteady, compute it in time and use `[statistics]`.

**The period** is given only if the window holds at least two whole cycles and the values one period apart differ little:
`repeat_error` is 0 for an exact repeat, about 1 for values without relation, and at most 0.1 where a period is given. Otherwise
`period` is `null` and `no_period` says why. Periods above 5000 iterations are not looked for. A value that still drifts slowly while
it cycles can show a period; its `repeat_error` is then well above 0.

**Whole cycles for the fields.** The mean fields cover the whole window. Read `period` from a first run, then choose `from` and
`solver.max_iterations` so that the window is a multiple of it: 166 iterations for a period of 83.

**Restart.** The sums are not in a restart file. A run that continues from iteration M is refused if `from` is M or less, because the
part of the window up to M is lost; give `from` = M + 1 or later. With `last` it runs, and `window.complete` is `false` if fewer than
N iterations were made since. Runs in time and `[mesh.adapt]` are refused.

**A run that ends too early.** A run that converges or is stopped by a condition before iteration `from` has no means. It ends with a
`warning` event of `kind = "iteration_means_empty"` (`from`, `iteration`), and the window in the file is empty.

### Field store (ADR 0124)

The field store is off by default. With `output.store_interval = N` (steps or iterations) or
`output.store_time_interval = dt` (simulated seconds, transient runs only) and an output directory, `rcfd run` and
`run.headless` (any caller of `runctl::drive` that passes an output directory) add a snapshot of the cell fields
`output.store_fields` (default `ux uy uz p`) to `<out>/fields/store.rts` (`--store-dir d`: `d/store.rts`), and the final state
when the run ends. `store_time_interval` stores the first step at or after each multiple of `dt`; it does not change the time
steps (unlike `output.write_time_interval`).

- Format: the store keeps the mesh once (with its hash), each snapshot field by field in blocks with checksums. A run that is
  killed leaves every earlier snapshot readable.
- Moving mesh (F-1580, ADR 1666): the store of a run with `[mesh.sliding]`, `[mesh.overset]` or a dynamic mesh also keeps the mesh
  of every saved time, bit for bit. The connectivity is written again only when it changes. A mesh that is stretched or moved as a
  whole costs 24 bytes a point and snapshot; a sliding one, whose cells at the interface are joined anew, up to half of a whole
  mesh a snapshot (at most about 100 bytes a cell). Read it with `Reader::mesh_at(i)`; `Reader::mesh` refuses such a store, and
  so do versions of rcfd before this one. Stores of runs at rest are unchanged. Windows, pictures, cuts, probes and
  `sample_field` read the mesh of the time shown (F-1581, ADR 1667); a value between two saved times is refused.
- Reader: the Rust reader is `rcfd_tsstore::Reader` (by step or time, nearest, floor or linear in time, one field or a cell
  subset).
- Units: recorded for velocity (`m/s`) and `T` (`K`); other fields carry `unknown` in the store. What the engine knows of them
  stands beside it, in `field-units.json` of the output folder (ADR 1561): the pressure is `m^2/s^2` (divided by the density) for the steady,
  coupled and transient engines and `Pa` for the compressible, variable-density and free-surface engines; turbulence quantities, `rho`,
  `mach` (`-`, no dimension) and the like have theirs. A passive scalar has none, since only you know what it stands for. The windows, the
  probes, the curves, `sample_field` and `field_summary` show these units. A run computed before, or a store without that file, says
  `unknown` as before. The Rust reader gives them with `Reader::known_fields`.
- Precision: `output.store_precision` is `"f64"` (default: every value bit-exact) or `"f32"` (opt-in, ADR 0133: each value
  rounded to the nearest single precision, half the size, error at most `|x| 2^-24 + 2^-150`; the run itself is unchanged; a
  finite value beyond the single-precision range disables the store with a warning). The start plan (below) proposes
  `"f32"`.
- Existing store: a fresh run replaces a store left in the same output directory; a continued run appends.
- Located errors: `store_time_interval` on a steady algorithm. An unknown field name
  gives a warning and no store.
- Library callers that step a `Simulation` themselves are not covered.

The start plan of the project workspace (`rcfd_workspace::plan`, ADR 0186 G4) stores fields unless the case sets its own
store. A store key counts as the case's own only when its value differs from its default: `store_interval` 0,
`store_time_interval` 0.0, `store_fields` `[]`, `store_precision` `"f64"` (ADR 0152). A case written by `rcfd-api`'s writer
spells out every key at its default, so an explicit `store_interval = 0` cannot be told from the default and does not turn
the plan's store off. The removed egui Studio `rcfd-studio` (F-449) used the same rule for every run it started, with a
start dialog that could turn the store off or pick `"f64"`; the desktop Studio has no such dialog yet.
`rcfd run`, `rcfd-runner submit` and `rcfd-runner start` read the case as written: 0 is off. The project tool `start_run`
applies the start plan by default, also to an existing case
([ADR 0741](adr/0741-f271-registration-the-field-store-plan-as-the-default-of-start-run.md)); its `store: "none"` gives a
run that stores only what the case asks for. Run, Queue… and the first-path action Run the example of the desktop Studio
(`apps/studio-web/`) call `start_run` with `store: "plan"` written out (Queue… also offers `none`), so they use the same
plan.

## Where along a duct the total pressure is lost

A finished run can be cut across a duct at places along a line that you give (F-1733, ADR 1789). Nothing is solved again: the
numbers come from the run's `output/solution.vtu`.

```
rcfd post runs/<id> --along "[[0, 0, 0], [0.2, 0, 0], [0.3, 0.1, 0], [0.3, 0.3, 0]]" --cuts 20
rcfd post runs/<id> --along line.json --against runs/<other id> --format csv --out cuts.csv
```

`--along` takes the points in metres as JSON or the name of a file with it. A smooth line goes through them, and the cuts (2 to
50, 20 when `--cuts` is left out) stand at equal steps along it, each square to it. In a bend three to five points are enough. The
line should run near the middle of the duct, and begin and end a little inside it: a cut at the very end runs out of the mesh when it
is a little oblique there, and a note says so. `--format` is `text`, `json` (also `--json`) or `csv`.

| Column | Meaning |
|---|---|
| `s`, `point`, `normal` | place along the line (m), the place, and the direction of the line there |
| `area`, `parts` | area of the cut, and into how many separate parts the whole plane cuts the mesh |
| `taken`, `away` | how many of these parts are counted, and how far the gas is from the line (0 when the line is in the gas) |
| `p_total` | total pressure (Pa), weighted with the mass flow through the cut |
| `lost` | the first cut's `p_total` less this one's |
| `mass_flow`, `out`, `back` | net mass flow along the line (kg/s), and the flow with and against it |
| `back_share` | the smaller of `out` and `back` over the larger |
| `face_flow` | net mass flow along the line (kg/s) by the solver's own fluxes through the faces, where they are known, see below |

- **How far to trust it.** In a steady run the same flow goes through every cut of a duct without branches. `flow.spread`, the
  greatest less the least over the mean, is therefore the measure of error. It holds the error of the cut and that of the run.
- **The solver's own flow.** `mass_flow` sums the velocities of the cells, which is not exactly the flow that the solver balanced.
  `restart.rcfd`, which `rcfd run` leaves beside `solution.vtu`, holds the fluxes through the faces. With that file each cut also
  has `face_flow` (F-1768, ADR 1824), and `face_flow` of the run has its spread. That spread is the error of the run alone:
  nearly nothing once the run has settled. If `flow.spread` is large and this one small, only the cut is inexact. `used: true` says
  that the file was used, in the table the column `by faces`. `used: false` comes with the reason, as when the file is of another
  state or mesh, or the mesh has a sliding interface. An answer without `face_flow` had no such file beside it; a gas with variable
  density writes none. `p_total` is weighted with the velocities of the cells in every case.
- **Flow that goes back.** Above 1 percent a note says so. The mean then stands for the net flow only and can lie outside the
  values in the cut. Judge a loss between two cuts without such flow.
- **Only the duct with the line counts.** Of the plane's cut the connected part that holds the place on the line is taken. If the
  place lies beside the duct, the cut has no value and `why` says so.
- **A solid part in the duct**, a stem or a bar. The line may run through it: the cut takes the gas round it. Where the solid
  splits the cut into pieces that meet again before and after it near by, all of them count, also for a line beside it. Notes say
  so. A point in a wall between two ducts, or in a plate much longer than the duct is wide, still has no value.
- **Ducts that join.** Before the join each duct has its own cuts. After it the cut goes through the common space, so flow and
  area step up there; the spread then is no measure of error, and a note names the place. End the line before the join to judge one branch.
- **Where a duct parts** the flow of a cut is still that of one branch or of both, never a part of one. It is a little less sure
  there, since the flow changes much from cell to cell, and it matters little whether the line runs in the middle. A note names
  the place when the spread is above 0.2 percent. The cause is as a rule the cut and not the run: the file has the velocities of
  the cells, whose sum over a cut is not exactly the solver's own flow. Such an error changes its sign when the cut moves a
  little, and it shrinks with finer cells.
- **Two runs.** With `--against` both are cut at the same places, each on its own mesh and with its own density.
  `difference` has `p_total` and `lost` of the first run less the other's.
- **Liquid or gas.** The case of the run says how the total pressure follows from the static one: `p + rho u^2 / 2` at constant
  density, and the isentropic relation for an ideal gas. It is refused for `real_gas`, two fluids, a rotating frame and overset
  meshes. A folder outside a project has no case: name it with `--case`, and with `--against-case` for the other run.

In a project `rcfd project sample <dir> <run> p_total --line '{"points": [...], "n": 20, "mean": "flow", "against": "<run>"}'` gives
the same as JSON, and so does the MCP tool `sample_field` with that `line`.

The line is one line, so a duct that splits into several needs one call for each. A wall without thickness whose two sides share
their points is not seen as a wall, since the file has one face there.

## Workflows

A workflow is an ordered list of tasks with dependencies over a session (`workflow.*` service
methods, `rcfd workflow`, and the MCP tools `create_workflow`, `list_workflow_tasks`,
`run_workflow_task`, `edit_workflow`).

Task kinds: `check_mesh`, `validate`, `set {path, value}`, `initialize`, `solve {max_steps?}`,
`report {format?, path?}`, `export_vtk {dir?, name?}`. Templates: `mesh_to_results`
(mesh_check, setup, initialize, solve, report), `channel_flow` (the same plus `export_results`) and
`empty`. A task has the state `not_run`, `done`, `failed` or `stale`.

- Running a task also runs the prerequisites that are not `done` (unless `with_prerequisites` is false, then
  an unfinished prerequisite is an error). Running without a task runs everything outstanding.
- The run stops at the first failing task; its message and result say why. A `solve` task counts as done
  only when the run converged (steady) or reached its end time (transient); stopping at a step cap fails it.
- Re-running a task marks the tasks that depend on it `stale`. Any change of a setting outside the
  workflow (`settings.set`/`settings.remove`) marks every finished task `stale`. A `set` task changes the case
  under every other result, so it makes all other tasks stale and stays `done` itself.
- Insert and delete validate the result: unique ids, known kinds, existing dependencies, no cycles; a task other
  tasks depend on cannot be deleted.
- Documents are `{format: "rcfd-workflow", version: 1, name, tasks}`; loaded documents never claim results.

`rcfd workflow run <case> [--template t | --workflow file] [--task id] [--no-prerequisites] [--max-steps n]`
exits with the code of the failing task: 4 (mesh check), 3 (validation), the run code of a failing solve
(5 when it stopped at the step cap), 1 otherwise.
It lists the setup rules that `rcfd check` shows for the cases its `solve` tasks run, each once, on standard error or in the field
`rules` of `--json` and of the reply of `workflow.run`; the key `tasks` names the solve tasks when an entry does not apply to all of them.

## Parametric studies

`rcfd study <case>` runs the design points of the `study` section, each as an `rcfd run` of the base case with settings overrides, and
exits with the code of the lowest-index failed point (the per-run codes above) or 3 for an invalid sweep. See `docs/studies.md`.
The Python package (`docs/python.md`) drives `run`, `check` and `study`.

## Run service (`rcfd-runner`)

The Studio, the `rcfd-mcp` project tools (`start_run`) and `rcfd-runner start` and `ensure` queue runs in a project folder. When
no runner holds the project's lock they start one detached `rcfd-runner serve`, which runs each queued run as an `rcfd run`
child process ([ADR 0123](adr/0123-wave47b-run-service.md), [ADR 0143](adr/0143-job48i-native-runner-start-unix-zombies-linux-known-misses.md)).
`rcfd-runner --help` lists the commands.

Where a started runner writes its standard output and error ([ADR 0146](adr/0146-job48l-runner-output-early-exit-windows-inherited-handles.md));
its standard input is always the null device:

| `ensure`, `start` option | Library (`Client::with_output`) | Output |
|---|---|---|
| none | `RunnerOutput::ProjectLog` (the default; the Studio and `rcfd-mcp` use it) | appended to `<project>/.rcfd/runner.log` |
| `--log-file <file>` | `RunnerOutput::File` | appended to `<file>`; the runner's own log lines stay in `.rcfd/runner.log` |
| `--stdout` (or `--foreground`) | `RunnerOutput::Caller` | the starting command's own standard output and error: a caller that reads them to the end waits until the runner exits |
| `--quiet` | `RunnerOutput::Null` | discarded |

A runner that exits before it holds the project's lock, for example on a bad `.rcfd/runner-config.json`, is reported at once,
with its exit code and the end of its output. Before ADR 0146 the start waited 10 s and said only that the lock was not taken.

**Windows: a capturing caller still waits.** std starts every process with handle inheritance on, and the workspace allows no
unsafe code. So the started runner, and the solvers it starts, also hold every inheritable handle of the program that started
the runner, whatever the output option. Measured with a program that reads the output through pipes (std's `Command`;
ADR 0146 C1, C2, I1-I3):
* the reader of `rcfd-runner start`'s output waits until the runner exits, although the command itself exits at once;
* a runner that `rcfd-mcp` started keeps the server's standard output pipe open after the server has exited;
* the handles pass through intermediate processes too, so the same holds for the reader of a process that runs the command.

A shell that stores the command's output, or a CI step, reads it the same way; this was not run.

On Linux the capturing caller returns as soon as the command exits.

### After an update: a service of another version

A run service stays when the program that started it ends, also when `rcfd` is updated meanwhile. The service of the old version
would then go on calculating with the old `rcfd`. So each start of a run and each `rcfd-runner ensure` compares the `rcfd` of the
service with the one of the tools, by the bytes of the two files (ADR 1761):

* The same bytes, in the same folder or another: nothing happens.
* Another build, and no run is queued, running or paused: the old service is shut down and one of the new version starts.
* Another build with such a run: the old service stays and calculates the runs you start meanwhile too. `start_run`,
  `rcfd-runner start` and `ensure` and the Studio say so in one sentence. The first start or `ensure` after those runs have ended
  hands over. To change at once, run `rcfd-runner shutdown` and then `rcfd-runner ensure`, both of the new version: a run at work
  is calculated to its end by the program it started with, and queued runs by the new one.

`rcfd-runner config`, the tool `runner_config` and a dry run of `start_run` name the `rcfd` of the service at any time. Which one
calculated a run is in its launch record, `runs/<id>/launch.json`, as `solver` with its path, version and hash. `solver_version` in
`run.json` names the service alive when the run was queued, or `unknown`; if another version launches the run, it writes its own.

**Two versions on one project on purpose**, such as a trial beside the main version, do not replace each other in turn. A version
that came to the project later takes over from an earlier one; the earlier one does not come back by itself and warns instead.
`rcfd-runner ensure --take-over` of the version you want brings it back, when no run is queued, running or paused. The project
keeps this in `.rcfd/service-order.json`. A version from before this rule does not look and uses any service it finds.

## Not implemented / deviations

- No control-port socket as such: remote control of a running job is the service (`rcfd serve`,
  `run.pause/resume/stop/status`, `events.poll`), which also runs the same drivers.
- No signal handler: interrupt a CLI run with `--stop-file` (a clean stop with checkpoint and results);
  killing the process loses the unwritten results.
- No `--hostfile` / distributed runs, no single precision.
- Restart files cover steady SIMPLE/SIMPLEC and transient constant-density PISO/PIMPLE only, laminar or with `k_epsilon` or
  `k_omega_sst` (see above).
- Not delivered (F-121 stays partial): MPI (`--hostfile`), per-core affinity, commands run at start or on a schedule (`--set` is
  the safe subset), automatic case-modification strategies, single precision, a control socket; chains and `restart.from` are
  not driven through the service method `run.headless`.

## Where to go next

- [Case schema](case-schema.md): the restart, chain, output and study keys this page refers to.
- [Service protocol](service-protocol.md): the service methods that run the same drivers remotely.
- [Parametric studies](studies.md): the study command and its result table.
- [Python access](python.md): driving run, check and study from Python.
