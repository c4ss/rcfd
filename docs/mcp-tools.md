# MCP and API tools

This page lists every tool of the MCP (Model Context Protocol) server: its access class, the service method it calls and
what it does, and the rules all tools share (access classes, policy, errors, sandbox and limits). It is for people who connect
a client or an assistant to the server, or who add a tool. For a guided first session, follow the
[MCP design-loop tutorial](tutorials/mcp-design-loop.md); for the parameters and results of the methods behind the tools, see
the [service protocol](service-protocol.md).

## Conventions for every tool

The MCP server (`rcfd-mcp`, crate `rcfd-mcp`) exposes the solver service (`docs/service-protocol.md`) as tools. The assistant crate
lists the same tools, so a tool added to the server is available to the assistant without further wiring. Conventions (F-090, F-091,
F-147, F-148):

* Every tool has an access class. `read` tools never change state, `mutate` tools change the session, `execute` tools start
  computation and `write_files` tools write files inside the sandbox. `tools/list` marks every tool with `annotations.readOnlyHint` and
  `_meta."rcfd/access"`; `_meta."rcfd/needsApproval"` is true for every class except `read`.
* The server enforces a policy on top: read-only mode refuses every tool that is not `read` (error 1100, `permission denied`),
  an approval hook is asked before every call to a tool that is not `read`, and an allow list restricts the callable tools.
* Arguments that do not match a tool's `inputSchema` are JSON-RPC errors (-32602). Failures while executing a valid call (validation,
  wrong run state, limits, a path outside the sandbox (1004), a denied permission (1100)) are tool results with `isError: true` and the
  text `{"error": {"code", "message", "data"?}}`. Messages are located: they name the parameter, setting path or file.
* The service resolves file paths against its sandbox root (`rcfd-mcp --root`). It refuses `..` and absolute paths outside the
  root with code 1004 and creates nothing. The limits `--max-cells`, `--max-steps`, `--max-run-seconds` and
  `--max-design-evaluations` apply to every tool that starts runs. A case over `--max-cells` is refused before its mesh is
  built where the cells can be counted first (ADR 1439), also by `check_mesh` (ADR 1443),
  `check_case_headless` and the project tools `check_case_mesh`, `preview_mesh`, `edit_case` (when a mesh setting changes),
  `refine_case_mesh` and `build_mesh`, whose solid families have no limit (ADR 1448). `--runner-max-cells` is the limit for the runs that a `design_*` tool
  queues on the project's runner; without it they have none.
* `initialize` answers with the asked protocol revision if the server speaks it: 2024-11-05, 2025-03-26, 2025-06-18 or
  2025-11-25. Any other gets 2025-11-25, the newest of them, and a client that cannot use that one should end the connection
  (F-1459, [ADR 1598](adr/1598-f1459-registration-the-mcp-server-answers-with-a-version-it-speaks.md)). Revision 2026-07-28 is not
  spoken: its `server/discover` is an unknown method (-32601), on which a client that knows both falls back to `initialize`.
* `tools/list` has the same order in every process.
* A client cancels a call with the protocol's notification `notifications/cancelled` (`params.requestId`; F-1281,
  [ADR 1370](adr/1370-f1281-registration-cancel-entry-points-in-the-engine.md)); a cancelled call gets no answer. A call that
  still waits is not started. A `read` tool stops at the next place in its work that looks for a cancel. A project tool that
  writes stops in the same way until its first write, and leaves the project folder as it was; after that it finishes and
  answers.
* The tools that change the session or files as they go finish and answer once they have started. Cancelled only while they
  wait: `create_case`, `set_setting`, `load_mesh`, `run`, `export_vtk`, `create_workflow`, `edit_workflow`,
  `run_workflow_task`, `run_headless`, `design_create_study`, `design_create_variant`, `design_run_operating_map`,
  `design_run_study`, `design_evaluate`, `design_record`, `design_ledger_append`, `design_ledger_export`, `design_uq`,
  `design_sobol`, `solid_run`, `create_project`. To end a `run_headless` early, give it a `stop_file` and create that file.
  `solid_run` is the exception (F-1305, [ADR 1416](adr/1416-f1305-registration-cancel-solid-run-until-its-first-write.md)):
  a cancel also ends it while it solves, until its first write, and then nothing is written and `out_dir` is not created.
  So is `run_headless` (F-1304, [ADR 1434](adr/1434-f1304-registration-cancel-a-running-run-headless.md)): a cancel ends the
  run at its next step, as `stop_file` does. The files written so far stay, the restart file and the result files of the end
  are written, and the session can go on from there. `run.headless` of `rcfd serve` finishes and answers as before.
* Reading a mesh file or folder has no place of its own that looks for a cancel (Fluent and Gmsh `.msh`, OpenFOAM, rcfd's own
  format, Exodus, CalculiX, CGNS, and a mesh recipe with its steps). A cancel that comes meanwhile takes effect when that work has ended: the call still gets
  no answer, and the calls behind it wait until then. The pressure-lag estimate in the check of a transient case (rule SV301)
  does look (F-1303, [ADR 1384](adr/1384-f1303-registration-cancel-inside-the-pressure-lag-estimate.md)).
* A cancelled `wait_run` ends the wait, not the run (that is `cancel_run`). `start_run` with a `new_case` from an example with
  data files writes the case before it checks it, so it can be cancelled only before that. The server writes one JSON line per
  cancel that took effect to stderr (`event: "request_cancelled"`, with `tool`, `state`, `ran_ms` and `stopped_after_ms`).

## Tool list

| Tool | Access | Service method(s) | Purpose |
|---|---|---|---|
| `list_cases` | read | (local) | benchmark cases and built-in templates |
| `create_case` | mutate | `session.create` | session from a template, TOML, settings or a case file |
| `set_setting` | mutate | `settings.set` | set one setting by dotted path |
| `get_setting` | read | `settings.get` | read one setting or the whole tree |
| `load_mesh` | mutate | `settings.set` | use a mesh file |
| `check_mesh` | read | `mesh.check` | mesh quality report |
| `run` | execute | `run.start` | start the solver, wait up to `wait_seconds` |
| `status` | read | `run.status` | state, iteration, residuals, report values |
| `get_residuals` | read | `monitors.get` | monitor histories |
| `get_field_stats` | read | `field.stats` | min, max, mean of a field |
| `export_vtk` | write_files | `export.vtk` | write the solution as `.vtu` |
| `list_workflow_tasks` | read | `workflow.list` | tasks of the set-up/run workflow |
| `create_workflow` | mutate | `workflow.create` | create the workflow from a template or a file |
| `edit_workflow` | mutate | `workflow.insert`, `workflow.delete` | insert or delete a task |
| `run_workflow_task` | write_files | `workflow.run` | run a task (and prerequisites) |
| `check_case_headless` | read | `run.check` | check-only launch |
| `run_headless` | write_files | `run.headless` | run under the run-control contract |
| `read_status_stream` | read | `status.read` | summarise a status stream file |
| `design_create_study` | write_files | `design.create_study` | define a design study (parameters, conditions, objectives, constraints, method) |
| `design_create_variant` | write_files | `design.create_variant` | variant case file from a base case or a study point |
| `design_run_operating_map` | write_files (execute with `--project`) | `design.run_map` | chained operating-point map with a metrics table |
| `design_run_study` | write_files (execute with `--project`) | `design.run_study` | run the study's sampler or optimiser, resumable |
| `design_evaluate` | write_files (execute with `--project`) | `design.evaluate` | evaluate and store one candidate |
| `design_record` | write_files | `design.record` | store externally computed metrics for a candidate |
| `design_get_metrics` | read | `design.get_metrics` | stored metrics of a candidate or a map |
| `design_compare_variants` | read | `design.compare` | side by side metrics, differences, ranking |
| `design_propose` | read | `design.propose` | next candidates of the method, no side effects |
| `design_list_study` | read | `design.list_study` | definition, counts, best record, Pareto indices |
| `design_ledger_append` | write_files | `design.ledger_append` | append one evaluated variant to a design ledger |
| `design_ledger_query` | read | `design.ledger_query` | filter the ledger; Pareto set, best so far, parameter history |
| `design_ledger_export` | write_files | `design.ledger_export` | ledger entries to a CSV or JSON file |
| `design_ledger_rerun_check` | read | `design.ledger_rerun_check` | compare a re-run's metrics with a ledger entry |
| `design_uq` | write_files | (library, `design::uq::run`) | tolerance study of a named evaluator, recorded in a design ledger |
| `design_sobol` | write_files | (library, `design::sensitivity::run`) | Sobol sensitivity indices of a named evaluator, recorded in a design ledger |
| `solid_check` | read | (library, `solid_case::SolidCase::load` and `build`) | check a solid case file without solving it, as `rcfd solid --check` |
| `solid_run` | write_files | (library, `solid_case::run_solid_case_any`) | run a solid case file as `rcfd solid` does: its report and the paths of its files |
| `render_image` | read | `render.png` | PNG image of a field |
| `create_project` | write_files | (local, `rcfd_workspace::create_project`) | make a project folder; only without `--project` |

With `--project` the 16 tools above that need a session of the server's memory, or make one, are not offered (see
[Project mode](#project-mode-the-session-tools-that-are-not-offered)), nor is `create_project` (the server already has a
project); the other 21 are.

`create_project {path, name?}` (ADR 0731) makes a project folder with `rcfd_project::Project::create`, as
`rcfd project init <dir> [--name <name>]` does: `rcfd-project.json` and the folders `cases`, `meshes`, `runs`, `designs`,
`notes` and `.rcfd`. The folder may exist and hold other files; nothing in it is replaced, and the result
`{root, name, schema_version, created, solver_version_created, existing}` lists the top-level entries that were already
there. `name` defaults to the folder's name; the solver version recorded is `rcfd <version>`. Errors: 1200 when the folder
already holds `rcfd-project.json` (`data.root`, nothing written), 1004 for a file or a path outside `--root`, 1100 with
`--read-only`, -32602 for an empty name, one over 200 characters or one with a control character, and -32000 for any other
failure (naming the folders already made). No journal line is written: the manifest's `created` is the record.

## Design tools

The design tools (ADR 0067, `docs/design-loop.md`) keep their state in a study directory inside the sandbox: `study.json` and
`evaluations.jsonl`. Typical assistant loop:

1. `design_create_study {dir, base, parameters, objectives, method, ...}` once.
2. `design_propose {dir}` returns `candidates` (objects `{parameter: value}`) or `complete: true`.
3. For each candidate either `design_evaluate {dir, params}` (rcfd runs the case at every operating condition and stores the result), or
   `design_create_variant {dir, params, path}` followed by the ordinary run tools and `design_record {dir, params, metrics}`.
4. `design_list_study`, `design_get_metrics` and `design_compare_variants` report the best feasible candidate, the Pareto front and
   exact metric differences; `design_run_operating_map` runs a performance map of a case or of a chosen candidate.

Repeating a call is safe:

- `design_evaluate` returns a stored candidate without running (`cached: true`, `evaluations_run: 0`).
- `design_run_operating_map` returns the stored table when the case, the points and the options are unchanged.
- `design_record` refuses a candidate that already has a record.

`design_evaluate`, `design_run_study` and `design_run_operating_map` add `rules`, the diagnostics of `rcfd check` for the cases the call
ran, with `points` where they differ. A reply without it means that none fired in the cases this call ran; stored answers are not
evaluated again. `rules_incomplete` names cases whose list is not whole
([design-loop.md](design-loop.md#rule-diagnostics-in-the-replies-adr-1407)).

Metric values must be finite numbers. An unknown or missing parameter, a value outside its bounds, a name with separators or a
leading dot, and a base case that changed since the study was created are located errors (-32602).

With `--project`, `design_run_study` and `design_evaluate` evaluate each candidate at each operating condition as one run of the
project's runner, tagged in its `run.json` with `study`, `variant` and `condition`, and add `evaluator` (`runner`), `runs` (at most
50), `runs_total` and `runs_adopted` to their result. A chained condition (`chain`, the default, with two or more conditions)
continues from the run of the condition before (`settings.continue_from`), and a study's own `max_steps` caps each run
(`settings.max_steps`); `design_run_operating_map` runs each point the same way, untagged, continuing from the run of the
converged point before ([ADR 0200](adr/0200-f287-registration-runner-runs-that-continue-from-a-previous-run-with-a-step-cap.md)).
Before a study's run is submitted, a run of the project that already is that evaluation (the same tags, case, case bytes,
entries, launch settings and solver version, not failed or cancelled) is adopted instead, so a study resumed after the server
was stopped makes no second run for a candidate that has one; an adopted run's object in `runs` has `adopted: true`
([ADR 0201](adr/0201-f288-registration-adopt-matching-runs-after-an-mcp-server-restart.md)). A study or map whose base case is
outside the project is evaluated in the server process, with `evaluator: process` and `evaluator_note`
([ADR 0189](adr/0189-adr-0173-amendment-5-f274-registration-design-study-evaluations-on-the-runner.md), `docs/design-loop.md`).
Each submitted run, each stored evaluation or map point and each study or variant made inside the project has its line in the
project journal (below, `run_submitted`, `design_recorded`, `design_created`); an adopted run and a cached evaluation have none.
Because they start runs there, as `start_run` does, the three have the access class `execute` with `--project`; without it they
stay `write_files` ([ADR 0196](adr/0196-three-code-changes-decided-2026-11-06-f246-r2-record-design-tool-class-sv202-text.md) B,
ADR 0200 S9).

## Design ledger tools

The design ledger (ADR 0121, `docs/design-loop.md`) is one JSON-lines file (for example `fan/ledger.jsonl`) that keeps every evaluated
variant across studies, evaluators and sessions. A line torn by a killed writer is reported in `skipped_lines` and never joins the
next entry.

- `design_run_study`, `design_evaluate` and `design_record` take an optional `design_ledger`: `{file, param_units, metric_units, recorded}`. Every
  evaluation of the study, earlier ones included, is then one entry of that design ledger, with the units given; see
  [the design ledger](design-loop.md#design-ledger-adr-0121).
- `design_ledger_append` takes the parameters and metrics as lists of `{name, value, unit}`, the evaluator id and version, the
  verdict (`ok`, `diverged`, `constraint_rejected`, `not_evaluated`; a located `reason` is required unless `ok`) and the tier
  (`analytic`, `reduced_order`, `cfd`), and stamps the server's rcfd version and the time.
- `design_ledger_query` filters and pages the entries and, on request, returns the Pareto set, the best entry with its running
  best and the history of one parameter. Pareto and best refuse a set that mixes evaluators, tiers or units of a metric, so filter
  by `evaluator` and `fidelity` first.
- `design_ledger_export` writes CSV or JSON.
- `design_ledger_rerun_check` compares the metrics of a re-run with an entry (tolerances default to 0, bit-identical).

## Tolerance and Sobol study tools

`design_uq` and `design_sobol`
([ADR 0784](adr/0784-f339-registration-mcp-tools-for-tolerance-and-sobol-studies-of-the-reduced-order-fan.md)) run the two
study drivers of the library, `design::uq::run` and `design::sensitivity::run` (`docs/design-loop.md`), on a named evaluator
and record the study in a design ledger. They add nothing of their own to the numbers: the reply's `result` is the
driver's result, bit for bit. They are not service methods; the server calls the library.

The one named evaluator is `rcfd.fan_rom`, the reduced-order axial fan (ADR 0119, ADR 0623) with three inputs:
`stagger_common_deg` (unit `deg`, added to every section's stagger), `chord_rel` (unit `1`, every chord times
`1 + chord_rel`) and `tip_gap_delta` (unit `m`, added to the tip gap). Its metrics are `q`, `dp_s`, `dp_t`, `power`,
`torque`, `eta_s`, `eta_t` and `tone1_pa` at the operating point on the system curve.

Arguments of both tools:

- `ledger`: the ledger file inside the sandbox; `name`: the study name, which must be new in that ledger.
- `evaluator`: `rcfd.fan_rom`. `evaluator_settings`: `fan` `{n_blades, r_hub, r_tip, tip_gap, family, sections}` with
  `family` `naca4` or `circular_arc` and each section `{radius, chord, stagger, camber, camber_pos}` (metres, stagger in
  radians from the axis); `condition` `{rpm, rho, nu, system_k, system_l, c0, observer_r, observer_theta, n_scan}` (all
  nine, SI units, the angle in radians); and optionally `model` with any of `n_strips`, `cl_max`, `cd_normal`,
  `friction`, `annulus_drag`, `secondary_drag`, `tip_cd` (absent keys keep the registered values of ADR 0119).
- `params`: the uncertain inputs, each `{name, unit, dist}` with `dist` one of `{type: "uniform", lo, hi}`,
  `{type: "normal", mean, sd, lo, hi}` (`lo` and `hi` optional: no truncation on that side) and
  `{type: "beta", a, b, lo, hi}`. A key of `dist` that its type does not have is refused, whatever its value.
- `seed` (default 1) and `workers` (default 1; the result does not depend on it).

`design_uq` also takes `sampler` (`monte_carlo`, the default, or `lhs`), `stop` `{batch, max_samples, min_batches,
se_abs, se_rel, metrics}` (the first two required), `quantiles` (default 0.05, 0.5, 0.95), `confidence` (default 0.95)
and `requirements` (a list of `{metric, cmp, limit}` with `cmp` either `<=` or `>=`). `design_sobol` takes `n`, the rows
of each of its two sample matrices; it makes `n (d + 2)` evaluations for `d` inputs.

Both return `{ledger, evaluator, evaluator_version, fidelity, entries_appended, result}`. Every sample or evaluation is a
ledger entry of kind `evaluation`, and one entry of kind `uq_summary` or `sobol_summary` closes the study, so
`design_ledger_query` reads the study afterwards.

Limits and errors: one call makes at most `--max-design-evaluations` evaluations (`stop.max_samples`, or `n (d + 2)`),
otherwise 1004; a ledger path outside the sandbox is 1004; an unknown evaluator, a setting, parameter or distribution
that is missing, unknown or invalid, and a study name the ledger already holds are -32602 with the key named. A refused
call writes nothing. Neither tool is idempotent: a repeated call needs a new name. With `--project` both stay, with the
class `write_files`; they run in the server process and start no run of the project's runner.

## Solid case tools

`solid_check` and `solid_run` ([ADR 0873](adr/0873-f405-registration-rcfd-solid-and-the-solid-tools.md), F-405) take a
solid case file ([docs/solid-case-file.md](solid-case-file.md)) as `rcfd solid` does. They are not service methods: the
server calls the library, and the numbers are the library's.

- `solid_check {path}` (class `read`) reads the file and builds its model without solving. The result is
  `{ok, exit_code, analysis, mesh: {nodes, elements}, diagnostics}`: `exit_code` is the one `rcfd solid --check` gives
  (0, or 3 for an invalid case), `analysis` the analysis the file asks for (`static`, `modal`, `reduction`,
  `superelements`, `nonlinear` or the name of the analysis table, such as `buckling` or `random_vibration`), and each
  diagnostic `{path, line, message}` names its dotted key and line. A refused case is a result with `ok` false, not an
  error. `warnings` and `notes` are there when there is one; a note says what may be wanted, such as a flat face that holds several
  bodies ([ADR 1799](adr/1799-f1743-registration-a-node-set-of-one-body-and-a-step-between-flat-faces.md)).
- `solid_run {path, out_dir?}` (class `write_files`) runs the file through `solid_case::run_solid_case_any` and writes its
  files (the `.vtu`, the report, a part file or a Campbell table) into `out_dir`, by default the case file's folder.
  The result is `{ok, analysis, report, written}`: the report as the library made it (with `outputs`), and the paths
  written. An invalid case is error 1003 with `data.diagnostics`; a run or a file that failed is -32000 with
  `data.diagnostics`.

Every file the case names goes through the sandbox before anything is read or written: the case itself, `mesh.file` and
`superelements.<name>.file` (relative to the case file), and the files of the run (`output.vtu`, `output.report`,
`reduction.file`, `rotating.table`, relative to `out_dir`); one outside the root is 1004 naming the key. With
`--project` both tools stay with the same descriptors; `solid_run` runs in the server process and makes no project run
(a project run of a solid case is `start_run`).

## Project tools (`--project`)

`rcfd-mcp --project <dir>` adds 55 tools that work on one Studio project folder ([ADR 0135](adr/0135-wave48f-plugin-and-project-tools.md),
folder contract in [ui-restart-plan.md](ui-restart-plan.md) section 8), and leaves out 16 session tools (below) and
`create_project`, so it lists 76. These numbers are those of the project golden
`crates/rcfd-mcp/tests/golden/tools_list_project_f270.json` and of `SESSION_ONLY` in `crates/rcfd-mcp/src/lib.rs`; the test
`crates/rcfd-mcp/tests/doc_counts_f1021.rs` fails when they differ
([ADR 0934](adr/0934-f1021-registration-mcp-tool-counts-and-the-hdf5-claim-of-f118.md)).
Without `--project` the tool list is unchanged. The server
refuses to start (exit 2, a message naming the folder) when `<dir>` holds no `rcfd-project.json`. The Claude Code plugin in
`clients/claude-plugin` starts `rcfd-mcp --project ${CLAUDE_PROJECT_DIR} --root ${CLAUDE_PROJECT_DIR}` from PATH (PATH only).

With `RCFD_MCP_WAIT=1` in its environment, as the plugin sets it, the server does not refuse a folder that is no project: it
waits ([ADR 1680](adr/1680-f1595-registration-a-running-session-attaches-to-a-project.md) D1). It then offers `open_project {path}` and nothing else, and its
instructions name up to 20 projects at most two folders below. The client asks the person for each call. Only a project folder
inside `--root` can be opened, links resolved; without `--root` none can. After that the server is that of `--project <path>`
with the project as its root, for the rest of the session, and it sends `notifications/tools/list_changed`. A folder that does
not exist and a project that cannot be read are refused as without the variable.

A relative `<dir>` is read once, from the working folder at the start, and is then the same as its absolute path (F-1306).
Write `--root <dir>` with a space: `--root=<dir>`, or `--root` without a folder, stops the server with exit code 2 (before F-1294 it was dropped
without a word, which left the file access open unless `--project` was given).
Without `--root`, `--project` also confines the existing tools' file access to the project. The run tools also need `rcfd-runner`
and `rcfd` in the same folder as `rcfd-mcp` (as `cargo install` or a build directory gives).

The tools are the commands and queries of the project workspace, the crate `crates/rcfd-workspace` that the Studio uses too
([ADR 0173](adr/0173-workspace-layer-between-the-project-folder-the-mcp-server-and-the-studio.md),
[ADR 0185](adr/0185-adr-0173-amendment-1-f270-registration-the-rcfd-workspace-crate.md),
[ADR 0186](adr/0186-adr-0173-amendment-2-f271-registration-new-simulations-from-the-mcp-server.md),
[ADR 0187](adr/0187-adr-0173-amendment-3-f272-registration-mesh-set-up-from-the-mcp-server.md),
[ADR 0188](adr/0188-adr-0173-amendment-4-f273-registration-project-journal-and-change-feed.md),
[ADR 0195](adr/0195-adr-0173-amendment-6-f275-registration-project-mode-tool-list-and-plugin-edit-hook.md),
[ADR 0733](adr/0733-f837-proposal-set-runner-config-the-runner-writes-its-own-budgets.md)).
`rcfd-mcp` keeps their descriptors.

Paths are project-relative (`cases/cavity.toml`) and checked like every project path (no `..`, no absolute paths, no links; refused
with 1004 before anything is created). Run arguments are run ids (`r-<yyyymmddThhmmss>-<4 hex>`).

Every result's text stays under 36 000 bytes: lists are paged, series decimated and files read in pages. A residual set or image
over that is written under `runs/<id>/mcp/` or `runs/<id>/renders/`, and the result gives its `path`.

Every answer that carries a value of a run says what became of that run ([ADR 1595](adr/1595-f1456-registration-every-value-of-a-run-says-its-state.md)):
`value_state` in `run_status`, `wait_run`, `read_residuals`, `field_summary`, `render_field`, `derive_picture`, `sample_field` with `run`, and in each
row of `list_runs` and `compare_runs`; `value_states` by run id in `read_metrics`, `list_windows`, `sample_field` with `window`, `place_probe` and `seek`.
The same record from the command line: `rcfd project run-state <dir> <run>`.

The answers of the design tools that carry values of runs say it too ([ADR 1610](adr/1610-f1479-registration-evaluations-and-pages-say-what-became-of-their-runs.md)): `design_run_study`, `design_evaluate`,
`design_get_metrics`, `design_compare_variants`, `design_list_study`, `design_run_operating_map`, `design_ledger_query` and `design_ledger_rerun_check`. `value_runs` has
one row for each evaluation at a condition whose values the answer has: `index` or `point`, `condition`, `run`, `state`. `value_states` has the records by run id, for at most 5 runs. An
evaluation that no run of the project is known for (made before 2026-12-27, in the server, or given to `design_record`) has `run` null and `not_known`. A page of
`export_view` has a line under each panel for a run that did not meet its own rule, and the record in the panel's provenance.

- `state`: `running`; `stopped_early` (cancelled, failed, a time or step limit); `own_rule_not_met` (at its iteration limit or by an interrupt
  condition); `own_rule_met` (its residual targets, a stop condition of the case, its end time, or a solid case solved); `ran_away`; `not_known`.
  **`own_rule_met` does not say that the value is right**: a run can stand still and be wrong.
- `says`: the same in words. `notices`?: what the engine noticed in the run, by `kind`.
- `residual`: the last residual of `u` or `p` that is largest against its target (`name`, `value`, `target`, `times_target`); `target` is null for a
  run in time.
- `drift`: how far the report of the case that moved most went over the last fifth of the steps (`report`, `since_step`, `to_step`, `range`, `relative`);
  null without a report or with fewer than 5 recorded steps there.
- `field_drift` (answers of stored fields): the largest `change` of the values shown since the newest snapshot at least a fifth of the
  steps before (`field`, `since_step`, `to_step`, `relative`); null without one.
- `finer_mesh`: whether the project has a run of the same case on more cells (`exists`, `run`, `cells`, `state`); it does not say that the two agree.

`list_runs`, and an answer about more than 5 runs or near the size budget, has `state` alone.

Errors added by these tools:

- 1200: the file changed since its hash was read (`data.current_hash`, null when the file is absent).
- 1201: another cooperating writer held the file's edit lock for 2 s.
- 1202: no such run, file, field or snapshot.
- 1210: only the person can let this through, and nothing was started, removed, written or sent (`data.request`: `number`, `kind`, `sentence`,
  `state`, `estimate`; `data.budget`). See [the budget](#the-budget-and-the-persons-release) and
  [deleting, overwriting and sending](#deleting-overwriting-and-sending).

The tools that change the project (`edit_case`, `set_feature`, `migrate_case`, `write_note`, `new_case`, `import_mesh`, `set_runner_config`, `refine_case_mesh`, `start_run`, `pause_run`,
`resume_run`, `cancel_run`, and the trash tools `trash_run`, `trash_results`, `trash_case`, `restore_trash`, `empty_trash`) take an optional `reason`: a string of at most 500 characters (longer, or not a string: -32602, nothing done),
kept with the change in the project journal (below) and shown in the Studio and by `read_feed`. Results do not change with it.

`empty_trash` is the one tool of the access class `delete` ([ADR 0736](adr/0736-f829-proposal-a-project-trash-with-restore-and-compare-and-set-for-settings-set.md)): it removes for good, its `destructiveHint` is
true, and no allow-list holds it, by default or by a rule added later (a rule naming a whole server is refused too), so
the client asks for every call.

| Tool | Access | Result |
|---|---|---|
| `project_info` | read | `name`, `root`, `schema_version`, `created`, `solver_version_created`, `migrated_from`, `counts` {`cases`, `meshes`, `designs`, `notes`, `runs`, `skipped_runs`}, `runs_by_state` {state: count}, `issues` [{`path`, `message`}] (at most 50), `issues_total` |
| `list_runs` | read | `runs` [{`id`, `case`, `created`, `state`, `step`, `time`, `metrics` {name: number}, `diverged`?, `turbulence_runaway`?}] oldest first (`diverged`: `true` for a `failed` run whose solver ended diverged, absent for every other run, [ADR 1456](adr/1456-f1369-registration-the-lists-of-sessions-and-runs-say-diverged.md); `metrics`: the final report values, `reports` of `metrics.json`; for an older record without it, the numeric top-level entries), `total`, `offset`, `next_offset` (null on the last page), `skipped` [{`path`, `message`}], `skipped_total`, `time_unit` (`"s"`: the unit of each `time`, simulated seconds; 0 for a steady run, [ADR 0734](adr/0734-f828-proposal-run-records-launch-argv-build-id-time-unit-rerun-and-mesh-hash.md)); arguments `state`, `case`, `offset`, `limit` (1-100, default 50) |
| `run_status` | read | `run`, `case`, `created`, `solver_version`, `settings`, `status` {`state`, `step`, `time`, `pid`, `updated`, `reason`?, `exit_code`?}, `turbulence_runaway`? (the record of a run whose turbulence quantities ran away: its numbers are not a solution, ADR 1534), `last_residual` (the last line of `residuals.jsonl` or null), `events` (the last `events` lines, default 10), `launch` (the run's latest launch record `runs/<id>/launch.json` or `launch-<n>.json`: {`launch_seq`, `argv` (the solver's command line, program first), `cwd`, `solver` {`path`, `version`, `build` {`exe_hash` (`fnv64:` of the executable), `git_rev` (or null)}}, `started`}; null before the launch and for a run launched before [ADR 0734](adr/0734-f828-proposal-run-records-launch-argv-build-id-time-unit-rerun-and-mesh-hash.md)), `time_unit` (`"s"`, the unit of `status.time`) |
| `read_metrics` | read | `metrics` {run id: `metrics.json` or null}, `omitted` [run ids over the size budget]; 1 to 50 runs; for a run with motions `metrics.json` has the key `motions` {motion: its outcomes} ([case-schema.md](case-schema.md), section `motions` and `connectors`) |
| `read_residuals` | read | `run`, `lines`, `skipped_lines`, `max_points`, `decimated`, `unknown_names`, `series` {`residuals.<eq>`, `monitors.<name>`, and for adaptive-corrector runs `correctors` and `corrector_cap` (ADR 0160, 0172): {`x` steps, `y` values}}; each series at most `max_points` (default 200, at most 2000) keeping first, last and each bucket's minimum and maximum (ADR 0025 M3); over the budget `series_names`, `path`, `bytes` instead of `series` |
| `field_summary` | read | `run`, `field`, `unit`, `location`, `precision`, `snapshot` {`index`, `step`, `time`, `upper`?, `weight`?}, `interpolated`, `n`, `finite`, `min`, `max`, `mean` (cell-volume weighted for cell fields: `weighting` `cell_volume`, else `none`); `step` or `time` with `pick` `nearest` (default), `floor` or `linear` (time only); default the last snapshot |
| `render_field` | read | an image block (PNG) and the text {`run`, `field`, `snapshot`, `interpolated`, `min`, `max`, `width`, `height`, `png_bytes`}; or, over the budget, the text with `path` and `note`. Cell fields of 2D (one cell layer) meshes only; same renderer and options as `render_image` |
| `derive_picture` | read | {`run`, `path`, `reused`, `kind`, `snapshot`, `triangles` or `lines` and `points`, `bounds`, `length_unit` (`"m"`), `range`, `stats`, `mesh_hash`, `bytes`}: a derived picture of a stored snapshot written to `runs/<id>/derived/<kind>-<hash>.glb` (reused for the same arguments); `kind` `iso` (`field`, `level`, `colour_by`), `streamlines` (`seeds` `{rake: {p0, p1, n}}`, `{points}` or `{patch, n}`; `direction`, `max_steps`, `max_length`, `min_speed`, `step_fraction`), `slice` (`field`, `axis`, `at`, `vectors`) or `cut_surface` (the Studio's picture: `field`, `axis`, `at`, `keep`, `vectors`); fields are the stored cell fields and `speed`; 1004 over 2 000 000 triangles, 1 000 seeds or 10 000 steps; `rcfd post derive` makes the same file without a project ([ADR 0738](adr/0738-f809-proposal-derived-pictures-of-a-stored-field-iso-surfaces-streamlines-slices-and-the-length-unit.md)) |
| `compare_runs` | read | `baseline` (the first id), `runs` [{`id`, `case`, `state`, `step`, `time`, `residual_lines`, `turbulence_runaway`?}], `metrics` {report name: {run id: value}} (as in `list_runs`), `differences` {name: {run id: value minus the baseline's}}, `metrics_total`, `metrics_omitted`; 2 to 10 runs |
| `list_changes` | read | `token`, `changes` [paths], `total`, `truncated`, and `since` when given; call without `since` to get a token (`.rcfd/` is not watched) |
| `read_feed` | read | without `since`: `cursor`, `entries` [], `total` 0 (the server's feed starts at its first call); with `since`: `since`, `cursor`, `entries` (numbered after `since`, oldest first, at most `limit`, 1-200, default 50, and within the size budget), `total`, `next` (the number to pass as `since` to continue, null when none), `dropped` (entries after `since` no longer kept; the feed keeps 1 000), `skipped_lines`. An entry has `n`, `source` (`journal`, `run` or `external`), `kind`, `t`, `seq`, `path`, `run`, `who`, `actor` {`client`, `instance` {`pid`, `started`}}, `reason`, `changes` [{`path`, `old`, `new`}], the line's other fields, and `text` (one line: who changed what and why); an entry over half the size budget comes without `changes` and the line's other fields, with `omitted` (the journal keeps the whole line). Journal entries are the lines of the project journal; run entries are a run's `state`, `warning` and `stop` events (`run_state`, `run_warning`, `run_stop`); an `external` entry is a file outside `runs/` that changed with no journal line for its new content, 500 ms after its modification ([ADR 0188](adr/0188-adr-0173-amendment-4-f273-registration-project-journal-and-change-feed.md) J6, J7). With `from_seq` (at least 1; not with `since`) instead: `from_seq`, `cursor`, `entries` (the journal's lines whose `seq` is at least `from_seq`, read from the start of the file, in file order, each as a journal entry without `n`; lines without `seq` are not replayed), `total`, `next_seq` (to continue, null when none are left), `skipped_lines`; then `since` = `cursor` continues live ([ADR 0195](adr/0195-adr-0173-amendment-6-f275-registration-project-mode-tool-list-and-plugin-edit-hook.md) P7) |
| `read_project_file` | read | `path`, `hash` (of the whole file; the `base_hash` for edits), `size`, `offset`, `text`, `next_offset` (null at the end); pages of at most 32 000 bytes |
| `hash_project_file` | read | `path`, `kind` (`file` or `folder`), `hash`, `bytes`, `files`: a file is `fnv64:` of its bytes, a folder (an OpenFOAM mesh) `fnv64:` over the sorted lines `<relative path>\0<file hash>\n` of every file below it, the rule of `run.json` `mesh_hash` (the runner fills `mesh` and `mesh_hash` at submit for a case with `mesh.source = "file"`); symbolic links refused; at most 4 GiB and 100 000 files (1003 names the limit); 1004 outside the project, 1202 missing; the same from the command line: `rcfd project hash <path>` ([ADR 0734](adr/0734-f828-proposal-run-records-launch-argv-build-id-time-unit-rerun-and-mesh-hash.md)) |
| `edit_case` | write_files | `path`, `written`, `valid`, `form` (`minimal`: the changed lines edited in place, comments and every other line kept; a setting that cannot be placed in the file's own lines, such as a value written over several lines, refuses the edit with 1003, which names these settings with their reasons and the others, and nothing is written), `old_hash`, `new_hash`, `values` {setting: stored value}; arguments `path` (.toml or .json), `base_hash`, `set` {setting: value}, `dry_run`; a value may be a whole table: `reports.<new name>` with its settings makes a new entry, `solver.wall_loads` a table that the file does not have yet, each written as its own table behind its nearest kin, and `new_entries` tells the new entries (one line each, with the names that were there); of a table that is there only the differences are written, and a value without one of the settings of the file is refused ([ADR 1809](adr/1809-f1753-registration-edit-case-adds-tables-and-entries.md)); when `set` holds a `mesh.*` setting the edited mesh is built and checked before anything is written (a refused mesh file 1004, a mesh that cannot be built 1003 with located `data.diagnostics`) and the result has `mesh` {`ok`, `report`, `patches`, `patches_total`} as `check_case_mesh`; a mesh that builds but fails the check is written with `mesh.ok` false ([ADR 0187](adr/0187-adr-0173-amendment-3-f272-registration-mesh-set-up-from-the-mcp-server.md) M7, Q2); a solid case file (`.toml` with `materials`, [ADR 1696](adr/1696-f1613-registration-edit-case-takes-solid-cases.md)) passes the check of `validate_case` before it is written (1003 with `data.diagnostics`, each with its line and an unknown setting with its `nearest` names); its result has `kind` `solid` and no `mesh` |
| `write_note` | write_files | `path`, `created`, `old_hash`, `new_hash`; under `notes/` only; no `base_hash` means "create, the file must not exist" |
| `new_case` | write_files | `path`, `hash` (the `base_hash` for `edit_case`), `bytes`, `from` (`example <source>`, `template <name>`, `toml`, `settings` or `copy <path>`), `data_files` [{`path`, `written`}]; arguments `name` (letters, digits, `-`, `_`; not taken in `cases/` in any letter case, else 1004) and exactly one of `example` (a shipped example of the repository's `cases/`, written byte for byte with the data files it reads), `template`, `toml`, `settings` (written as `cases/<name>.json`) or `copy` (a project case, byte for byte); a `toml` text or a copy with `materials` is a solid case ([ADR 1695](adr/1695-f1608-registration-new-case-makes-a-solid-case.md)), checked as `validate_case` does, and the answer then has `kind` `solid`; the case is validated before anything is written (1003 with located `data.diagnostics`) and no file is ever replaced ([ADR 0186](adr/0186-adr-0173-amendment-2-f271-registration-new-simulations-from-the-mcp-server.md) G3); `hint` when its mesh file has no known unit and the case has no `mesh.scale` (ADR 1769) |
| `check_case_mesh` | read | `case`, `mesh` {`source` `generator` with `generator`, or `file` with `file`}, `ok`, `report` (the quality report `rcfd check-mesh --json` prints), `patches` [{`name`, `faces`, `kind`}] (the names `boundaries.*` must use), `patches_total`; for a stretched mesh with a prescribed motion also `motion`, what the worst cell has left on the way with each smoothing method (F-1690, ADR 1775; [the method](dynamic-mesh.md#which-smoothing-method-f-1688-adr-1772)); argument `case` (.toml or .json). The case's `mesh.file` must resolve inside the project (else 1004, located at `mesh.file`); a mesh that cannot be built is 1003 with located `data.diagnostics`. Over the size budget patches are dropped from the end, then the report's `poor_list` (`poor_list_omitted`). With a boundary group that is nearly plane but for single points also `nearly_plane`, the warnings `nearly_plane_group` of `import_mesh` ([mesh import](mesh-import.md#import-sidecar-length-unit-and-warnings-f-1024)) |
| `preview_mesh` | read | an image block (PNG) and the text {`case`, `measure`, `min`, `max`, `non_finite`, `range`, `cells`, `cells_drawn`, `axis`, `slice`, `width`, `height`, `png_bytes`, `reduced_from`?}; arguments `case`, `measure` (`non_orthogonality`, the default: the largest of the cell's faces, degrees; `skewness`, the largest of its faces; `aspect_ratio`), `width` (64-4096, default 640), `axis` (`x`, `y`, `z`) and `slice` (default: the middle of the thinnest direction, the plane `render_field` draws); colours run from the measure's ideal value (0, or 1 for the aspect ratio) to its largest value (ideal + 1 when the mesh is within 1e-9 of ideal); an image over the budget is drawn again at half the width, down to 64 pixels ([ADR 0187](adr/0187-adr-0173-amendment-3-f272-registration-mesh-set-up-from-the-mcp-server.md) M4, Q4, Q5) |
| `import_mesh` | write_files | `source`, `path` (`meshes/<name>`), `copied`, `format` (`gmsh`, `fluent` or `openfoam`), `files` [{`path`, `bytes`, `hash`, `written`}], `cells`, `faces`, `internal_faces`, `points`, `patches`, `patches_total`, `zones` [{`name`, `kind`, `size`}], `zones_total`, `bounds` {`min`, `max`}, `notes`, `mesh_file` (the `mesh.file` of a case directly in `cases/`); arguments `path` (a Gmsh or Fluent `.msh`/`.cas` file, or an OpenFOAM folder: its `polyMesh` subfolder or itself) and `name` (default the source's name; letters, digits, `-`, `_`, `.`; a file keeps its extension). Read with the readers a case's mesh build uses before anything is written (1003 when none reads it); never replaces a file (the same bytes already there: `copied` false; other bytes or a name differing only in letter case: 1004); one `mesh_imported` journal line when it wrote a file. Optional `length_unit` (`m`, `cm`, `mm`, `in` or `unknown`, default `unknown`; F-1024, ADR 0990): with the mesh it writes `meshes/<name>.import.json` holding the unit, the source's hash, the region inventory of `inspect_mesh` and the import warnings, and the result gains `length_unit`, `sidecar`, `sidecar_written`, `warnings_total` and `warnings` (codes `no_physical_groups`, `msh2_untagged_elements`, `dropped_elements` (Gmsh by type number; Fluent, CGNS and Exodus II by a word for the kind, ADR 1339), `name_in_two_dimensions`, `fallback_name`, `nearly_plane_group`); `mesh.scale` is not set from the unit. With the unit `unknown` the answer has `hint`: `start_run` refuses a case with this mesh (RP101) until `mesh.scale` is given, in the case or in `set` (ADR 1769) |
| `build_mesh` | write_files | a mesh built into `meshes/` by a named build family ([ADR 0988](adr/0988-f1088-registration-build-mesh-tool-and-the-cavity-2d-family.md), [ADR 1008](adr/1008-f1091-registration-build-recipes-of-the-annulus-and-pipe-family.md)): arguments `family` and `params`, any parameter left out taking its default: `cavity_2d` (`nx`, `ny`, `lx`, `ly`), the 2-D blocks of [ADR 1257](adr/1257-f1090-registration-landing-of-the-2d-block-families-on-main.md): `box_2d` (those of `cavity_2d`, `grading`, `periodic_x`, `periodic_y`, and for wall layers `wall_layers`, `first_layer_height`, `target_y_plus`, `layer_growth`, `layer_walls`, `layer_u_tau`, `layer_reference_velocity`, `layer_reference_length` and `nu`, the `physics.nu` that `target_y_plus` needs), `channel_2d` (those of `box_2d` without the periodic pairs, and `depth`), `channel_2d_interface` (`nx`, `ny`, `nx_right`, `ny_right`, `lx`, `ly`, `depth`, `grading`), `wedge_2d` (those of `cavity_2d`, `ramp_start`, `ramp_angle`), `nozzle_2d` (those of `cavity_2d`, `throat_height`, `exit_height`), `cylinder_ogrid` (`nx`, `ny`, `r_in`, `r_out`, `grading`, `depth`), `annulus_3d` (`nx`, `ny`, `nz`, `r_in`, `r_out`, `lz`, `grading`), `annulus_3d_interface` (those of `annulus_3d` and `ny_right`, `nz_right`), `annulus_3d_stage` (those of `annulus_3d` and `nx_right`, `ny_right`, `nz_right`), `annulus_3d_sector` (those of `annulus_3d` and `sector_angle`), `pipe_sweep` (`nx`, `ny`, `nz`, `r_out`, `lz`, `grading`, `core_fraction`, `periodic_z`), `box_3d` of [ADR 1361](adr/1361-f1094-registration-build-recipe-of-box-3d-and-layering-on-a-built-box.md) (`nx`, `ny`, `nz`, `lx`, `ly`, `lz` and `section`: `box`, `rectangles` or `triangles`; with at least 2 layers the file records its layer stack, which the reply gives as `provided.layer_stack` with `axis` and `piston_patch`, and `dynamic_mesh.deformation = "layering"` takes the file by it). A `cavity_2d`, a uniform `box_2d` without wall layers or a periodic side and a `box_3d` of section `box` record their base lattice, which the reply gives as `provided.lattice` and `[mesh.adapt]` takes the file by ([ADR 1364](adr/1364-f1095-registration-mesh-adapt-on-a-built-box-by-its-recorded-lattice.md)); a file built before that has none, and `verify` compares it without. The family `surface` ([ADR 1623](adr/1623-f1497-registration-a-closed-surface-becomes-a-volume-mesh-from-the-project-tools.md)) fills a closed STL, OBJ or glTF file of the project with tetrahedra, one patch for each named region: `file`, `unit`, `size` (required), `size_min`, `curvature_angle`, `feature_angle` ([meshing](meshing.md)); its reply adds `surface` {`sources`, `unit`, `triangles`, `triangles_meshed`, `area`, `volume`, `bounds`, `shells`, `volumes`, `turned`, `notes`} and `quality` {`max_non_orthogonality`, `mean_non_orthogonality`, `faces_above_70`, `share_above_70`, `max_skewness`, `min_volume`}, and an open or bad surface is refused with the place and region of each fault. Then `name`, `verify`, `reason`. A periodic pair the generator makes (`theta_min` / `theta_max` of `annulus_3d_sector`, `zmin` / `zmax` of `pipe_sweep` with `periodic_z`) is in the file with its rotation, so a case on the file names no pair key. Runs the family's build code (today's generator, unchanged) and writes `meshes/<name>.rcfdmesh` (the native mesh file with the provided structures and the recipe) and `meshes/<name>.recipe.json` (`form` 1, one step of kind `build` with `family`, `params` {`value`, `default`} and `rcfd_version`); one journal line of kind `mesh_built`. An existing name is refused (1004): it never replaces a file. An unknown family, an unknown parameter or a value the generator refuses is refused (1003, `data.diagnostics` [{`path`: a JSON pointer into the arguments, `message`}] with the valid names and the generator's own message) and nothing is written. Returns the patches, zones and sets as `import_mesh` lists them, `content_hash`, `provided` and `mesh_file` (the `mesh.file` of a case under `cases/`, with `mesh.source = "file"`). With `verify: true` and `name` alone it rebuilds the file from its recipe and returns `equal`, the byte counts, both hashes and `first_difference`, writing nothing. Also the solid families `box` and `fan_blade` of [ADR 1012](adr/1012-f1097-registration-build-recipes-of-the-solid-box-and-fan-blade.md): `box` takes `element`, `origin`, `lengths`, `divisions` and `mesh_map` (the `[mesh_map]` table of the solid case as a build option), `fan_blade` takes `fan` (the `ComputerFan` design), `blade` and `divisions`; a solid family writes the solid mesh with its node, element and surface sets (the mid-edge nodes as built) in the file's `solid` section, for a solid case's `mesh.file` with `mesh.source = "file"`, and its reply lists `nodes`, `elements`, `blocks` and `sets` with their kinds. Also the benchmark registry's recipes of [ADR 1020](adr/1020-f1098-registration-build-recipes-of-the-benchmark-registry.md), with the parameters of a `cases/<id>/case.json` `mesh.params` as they are: `registry_cavity_2d` (`n`, the list of resolutions, `size` and `level`, the entry of `n`), `registry_channel` (`n`, `l`, `two_d`, `x_grading`, `y_grading`, `z_grading`), `registry_box` (`n`, `l` and the three gradings) and `registry_backward_step` (`l_in`, `l_out`, `h_in`, `step`, `depth`, `n`, `x_ratio`, `y_ratio`); the build is the registry's own `generate_mesh`, so the file holds the registry's mesh bit for bit, and a registry `case.json` can name it as `mesh.file` (a path relative to the case's folder, or a list of paths one per resolution) instead of a generator. Also the axial fan passage of [ADR 1029](adr/1029-f1096-registration-build-recipe-of-the-axial-fan-passage.md): `axial_fan_sector` takes every key of the case section `mesh.fan` (the h_slit and c_grid topologies, the blade stations, the c_grid constructions and gradings, `include_blade`); the build is today's generator through a case naming it, so a station list of the wrong length or a value the generator refuses is refused with today's text, at `/params/<key>` or `/params/<key>/<index>`; the file holds the seam pair `seam_lo` / `seam_hi` with its rotation and the cell zone `rotor`, and its section `provided/fan_sector` records `n_blades`, the sector angle (2 pi / N, as its bits) and the rotor zone, which the reply lists as `provided.fan_sector`. Also a bladed rotor head inside a stationary ring, `bladed_rotor_head` ([ADR 1489](adr/1489-f1082-registration-bladed-rotor-head-build-family.md); [its parameters](meshing.md#a-bladed-rotor-head-as-a-mesh-file-rcfd_meshrotor_head-f-1082-adr-1489)): it writes a third file, the sidecar `meshes/<name>.rcfdmesh.import.json` in the form of `import_mesh`, and its reply adds `sidecar`, `length_unit`, `quality` and `case_entries` {`mesh.interfaces`, `mesh.periodic_pairs`}, the entries a case needs, as `edit_case` sets them. Its solid counterpart `bladed_rotor_blade` ([ADR 1564](adr/1564-f1083-registration-the-blade-of-the-rotor-head-as-a-solid-mesh.md); [its sets](meshing.md#the-blades-of-a-rotor-head-as-a-solid-mesh-f-1083-adr-1564)) takes the same parameters and writes the blades alone, as a solid family does. |
| `list_features` | read | the catalogue of every feature of the feature registry, with or without a region to attach to ([ADR 0989](adr/0989-f1026-registration-list-features-catalogue-of-region-features.md), [ADR 1055](adr/1055-f1114-registration-list-features-returns-every-registry-feature.md)), built from the feature registry (F-1108), the case schemas and one table of mesh needs: `registry` {`format`, `version`}, `features_total`, `offset`, `next_offset`, `features` [{`name`, `case` (`flow` or `solid`), `case_path`, `switch` {`path`, `off` (`absent`, `empty` or the value), `on`, `variant` {`key`, `value`}}, `attachments` [{`path`, `region_kinds`}], `mesh_needs` [{`need`, `property`, `limit`, `checked_by`}], `patch_kinds` {`needs_entry`, `no_entry`} (boundaries only), `variants` [{`path`, `values`}] (the schema's enumerations of the switch and of the feature's settings tables), `validation` {`status`, `items`}, `default` (the schema's default of the switch key, or `absent` or `empty`), `conflicts` [{`id`, `when`, `enforced_by`}] (the registry's conflicts of the feature)}]. The first page (`offset` 0, unless `case` is `solid`) also holds what a case can attach to a named motion ([ADR 1275](adr/1275-f1075-registration-motions-connectors-and-techniques-in-list-features.md)): `motions` {`case_path`, `parameters` (of every kind), `kinds` [{`kind`, `parameters`, `validation`}], `dofs` [{`dof`, `kinds`, `not_with` (the paths it refuses), `validation`}]}, `connectors` {`case_path`, `parameters` (of every type), `types` [{`type`, `parameters`, `validation`}]}, each parameter {`path`, `type`, `default`, `values` (an enumeration's), `doc`} from the case schema, and `techniques` [{`name` (its entry in `features`), `case_path`, `motion_path` (the key that names the motion), `motions` [{`kind`, `dofs`}] it takes, `regions` [{`path`, `region_kinds`, `need`}], `attachments`, `mesh_needs`, `validation` (of the technique), `motion_validation` (of driving it by a motion)}]; arguments `case` (`flow` or `solid`), `offset`, `limit` (1-100, default 100; a page also stops under the size budget). Reads and writes nothing of the project |
| `list_meshes` | read | `meshes` [{`path`, `kind` (`file`, or `openfoam` for a folder holding `points`, `faces`, `owner`, `neighbour` and `boundary`), `bytes`, `files`, `used_by` [cases whose `mesh.file` names it], `origin` (a `.rcfdmesh` file only: `built` for a recipe whose first step is of kind `build`, `recipe` for another recipe, `imported` for none, null when the file does not read as a native mesh file; [ADR 1003](adr/1003-f1089-registration-inspect-mesh-recipe-and-provided-structures.md))}], `total`, `offset`, `next_offset`, `outside` [{`case`, `mesh_file`, `path`, `exists`, `refused`}] (case mesh files that are not an entry of `meshes/` or that leave the project; at most 20), `outside_total`, `unread` [{`path`, `message`}] (cases that are not TOML or JSON; at most 20), `unread_total`; arguments `offset`, `limit` (1-100, default 50) |
| `inspect_mesh` | read | the region inventory of a mesh ([ADR 0938](adr/0938-f1023-registration-inspect-mesh-region-inventory.md)): `source` {`case` and `source`/`generator`/`file`, or `path` and `format`}, `axis`, `origin`, `cells`, `faces`, `internal_faces`, `boundary_faces`, `points`, `volume`, `interfaces` [{`zones`, `faces`, `area`}] (internal faces between two cell zones, `unzoned` for cells in none), `interfaces_total`, `node_sets_note`, `regions_total`, `offset`, `next_offset`, `regions` [{`entity` (`cell_zone`, `patch`, `face_zone`), `name`, `kind`, `tag` and `tag_source` (`physical` or `elementary` for Gmsh, `zone_id` for Fluent, null for OpenFOAM and generators), `dimension`, `counts`, `volume` or `area`, `centroid`, `bbox`, `normal` (a planar face set only), `radial`, `axial`, `revolution` (the measure of the MRF check, largest over the region's faces; a cell zone over the faces it shares with other cells or the boundary) and `revolution_at`, `bounds` (a patch: the cell zones of its faces' owners; a cell zone: its patches; a face zone: both sides), `suggestions` [{`kind`, `feature`, `partner`, `rule`, `evidence`, `applied` false}]}]; for a native mesh file (`.rcfdmesh`, by `path`, or the file a case's `mesh.file` names; [ADR 1003](adr/1003-f1089-registration-inspect-mesh-recipe-and-provided-structures.md)) also `mesh_origin` (the value `origin` has in `list_meshes`; `origin` stays the axis point), `recipe` (the file's recipe as stored: for a build, `family`, `params` {p: {`value`, `default`}} and `rcfd_version`; or null) and `provided` {`recipe_counts`, `lattice` ({`cells`, `axes`, `max_level`, `patches`} or null), `layer_stack` ({`form` `planar`, `layers`, `cross`, `cells`} or {`form` `extruded`, `layers`, `section_points`, `section_cells`, `section_patches`, `cells`} or null), `interface_blocks` ({`a`, `b`, each {`patch`, `cells`, `faces`, `points`}} or null), `periodic_pairs` [{`patch`, `partner`, `rotation`}]}, and `source` {`path`, `format` `rcfdmesh`}; a native file holding a solid mesh only (a build of `box` or `fan_blade`; [ADR 1074](adr/1074-f1158-registration-inspect-mesh-on-every-build-family-and-solid-only-files.md)) is reported with these keys, with `solid` {`nodes`, `elements`, `blocks` [{`kind`, `elements`}]} in place of the finite-volume counts and its node, element and surface sets as `regions` [{`entity` `solid_set`, `name`, `kind` (`node`, `element`, `surface`), `size`}]; with `case` every region also has `roles`, as `validate_case` gives them, and on two roles `role_error` {`roles`, `paths`, `message`}, and a solid case (a file with `materials`) is taken too, with `solid` as above and its sets as `regions` [{`entity` (`node_set`, `element_set`, `surface_set`), `name`, `size`, `roles`}] ([ADR 1276](adr/1276-f1117-registration-region-roles-per-physics.md)); a flow case's mesh is the one its run solves, without the zones of `mesh.exclude`, which follow the regions as {`entity` `cell_zone`, `name`, `size` 0, `state` `excluded`} ([ADR 1281](adr/1281-f1119-registration-flow-zone-excluded.md)); arguments `case` or `path` (under `meshes/`), exactly one, `axis` and `origin` (default `[0, 0, 1]` and `[0, 0, 0]`), `offset`, `limit` (1-500, default 100; a page also stops under the size budget), and `shape`, which asks for [the shape of a closed surface](#the-shape-of-a-closed-surface-inspect_mesh-with-shape) instead. Writes nothing; a suggestion is never applied |
| `define_region` | write_files | one region step appended to a mesh recipe `meshes/<name>.recipe.json` ([ADR 0946](adr/0946-f1027-registration-mesh-recipes-and-define-region.md)): arguments `recipe`, `step` ({`kind` `cell_zone`, `name`, `select`} with `select.by` `cylinder`, `radius_band`, `box` or `union`, or {`kind` `patch_split`, `name`, `patch`, `select`} with `select.by` `radius_band`, `plane_side` or `adjacent_zone`), `source` (the mesh of `meshes/` a new recipe is made over), `base_hash` (the recipe's hash when it exists), `reason`. The recipe with the step is built first; a selector that takes nothing, a name in use or any other error is refused (1003, `data.diagnostics` [{`path`: a JSON pointer into the recipe, `message`}]) and nothing is written. Returns `path`, `created`, `old_hash`, `new_hash`, `steps`, `source` {`path`, `hash`} and `region` (the new region's entry as `inspect_mesh` lists it); one journal line, and the recipe's bytes are kept as a revision (`.rcfd/revisions/`, [ADR 1250](adr/1250-f1034-registration-landing-case-revisions-and-the-start-run-gate.md)). A case names the recipe as `mesh.file` |
| `runner_config` | read | the run service's budgets: `path` (`.rcfd/runner-config.json`), `exists`, `hash` (`fnv64:`, null without a file: the `base_hash` of `set_runner_config`), `values` (the keys the file sets), `problem` (why the runner would refuse the file, or null), `needs_replace` (the runner cannot read the file as it is: not a JSON object, an unknown key), `defaults` (the runner's defaults on this machine), `in_use` {`values`, `source`, `started`} (what the runner running now started with, from `.rcfd/runner.json`; null when none runs), `applies` (`next_start`), `service` (which `rcfd` the project's run service calculates with, below); no arguments ([ADR 0733](adr/0733-f837-proposal-set-runner-config-the-runner-writes-its-own-budgets.md)) |
| `set_runner_config` | write_files | the budgets as `runner_config` gives them, after the write; arguments `set` {key: number, or null for the runner's default} (keys `max_runs`, `cpu_threads`, `mem_budget_mb`, `mem_base_mb`, `mem_kb_per_cell`, `poll_ms`, `adopt_probe_ms`, `cancel_grace_ms`), `base_hash` (required: the hash from `runner_config`, or null when there is no file), `replace` (write exactly `set`, every key given, over a file the runner cannot read; without it such a file is refused), `reason`. The runner's own checks (`rcfd_runner::runner::Config`; refused: 1003 with `data.key`, nothing written), written with `replace_if_hash` under the file's edit lock (1200 with `data.current_hash` when the file changed since `base_hash`), one journal line with each key's old and new value. The runner reads the file when it starts: the change applies at the next runner start, and the runner is not restarted. The same from the command line: `rcfd-runner config` and `rcfd-runner config set <key>=<number>... [--unset <key>]... [--base <hash>] [--replace]` (exit 1 refused, 4 conflict) |
| `case_facts` | read | what a project case's time step depends on, as the service's `case.facts` ([service protocol](service-protocol.md)) for the file: the facts, `run_time` (the plan with the `run_time` argument, as `start_run` takes it), `memory` with the project's budgets (`budgets: "project"`); arguments `case`, `run_time`; 1003 when the case does not build ([ADR 0737](adr/0737-f837-proposal-case-facts-and-a-dry-run-start-a-mesh-refine-and-saving-a-case-outside-a-project.md)) |
| `validate_case` | read | a project case (flow, or solid: a file with `materials`) checked without running it or changing it ([ADR 1007](adr/1007-f1032-registration-validate-case-resolved-spec-and-coded-diagnostics.md)): `kind`, `ok` (no error-level diagnostic), `counts` {`error`, `warning`, `info`}, `diagnostics` [{`code`, `severity`, `check`, `path`, `region`, `message`, `suggestion`, `line`}] and the resolved spec [{`path`, `value`, `source`}] with `source` `file` (written in the file), `default` (the schema's default) or `derived` (computed, such as a unit string in SI); arguments `case`, `offset`, `limit` (1-500, default 200; a page also stops under the size budget), the diagnostics on every page. Codes: `VC100` the case schema, `VC101` the semantic checks, `VC110` the mesh build, `VC120` the simulation set-up (as `rcfd validate`), the F-240 rule ids (`SVnnn`, `MT101`, with `fix`), `VS100` and `VS110` the solid case read and build (as `solid_check`); against the mesh: `VC200` a region name the mesh does not have and `VC220` a region of another kind (with `valid`, `valid_total` and `nearest`, the three nearest valid names by edit distance; warnings at `boundaries.<name>`, errors elsewhere), `VC210` a region no feature names (info), `VC230` a cyclic (periodic or interface) pair that does not overlap (warning); a solid model before any solve ([ADR 1084](adr/1084-f1080-registration-solid-rigid-modes-diagnostic.md)): `SD001` a free rigid-body motion of a connected part in a static, transient or harmonic analysis (error, with the solver's message, `part_node`, `part_nodes`, `free_motions` and `motion`), `SD101` free rigid modes of a modal analysis not declared `analysis.free_free` (warning), `SD102` a part no constraint or load touches (warning); the topology of the mesh ([ADR 1077](adr/1077-f1079-registration-validate-case-mesh-topology.md)): `MG002` a named region or patch with no members (but not the two patches the join of a sliding sector makes itself, [ADR 1312](adr/1312-f1270-registration-no-error-for-a-case-that-runs.md)), `MG003` a face-connected cell component that no pair joins to the rest and that has no pressure reference of its own (with `cells`, `bbox`), `MG004` an element set of `shell_sections` whose shell normals disagree ([ADR 1299](adr/1299-f1247-registration-shell-normals-in-validate-case.md), with `misoriented_edges`, `edges`, the first five), `MG005` an element set whose skin is not a closed manifold (with `free_edges`, `nonmanifold_edges`, `open_loops`), `MG006` duplicated nodes (warning, with `count`, `pairs`), and where the read of a mesh file fails `Mesh::validate` ([ADR 1298](adr/1298-f1248-registration-validate-case-counts-every-faulty-cell.md)) `MG007` the number of faulty cells (with `count`, `cells_total`, `first_cells` [{`cell`, `fault`}], at most 5; `count` 0 where the fault is of the faces, patches or zones only); `MG008` nodes of the mesh file that a solid case does not calculate with (warning; [ADR 1732](adr/1732-f1651-registration-a-solid-case-says-when-it-leaves-out-nodes-of-its-mesh-file.md)); the rotor set-up ([ADR 1083](adr/1083-f1033-registration-rotor-plausibility-rules.md)) `RP101` to `RP105`, and `RP106` one outlet pressure over all radii behind a rotor (warning, [ADR 1419](adr/1419-f1345-registration-a-set-up-warning-for-one-uniform-outlet-pressure-behind-a-rotor.md)). The references are the attachment paths of `list_features`. `setup_graph` ([ADR 1261](adr/1261-f1076-registration-setup-graph-in-validate-case.md)) is the set-up as a graph, on every page: `nodes` [{`id`, `type`, `name`, ...}] with `type` `region` (with `kind` and `state`: `mesh`, `joined`, `run`, `excluded` (a zone of `mesh.exclude`, removed before the run), `missing` or `unknown`), `motion`, `dof`, `connector`, `technique`, `pair`, `coupling_surface` or `solid_case`, and `edges` [{`from`, `to`, `role`, `path`}] with `role` `moves`, `drives`, `loads`, `joins` or `couples` and `path` the key that says so; a name that leads nowhere is a node of state or kind `missing`. It takes what the size budget has left: a larger graph is cut from the end (regions without an edge first) with `omitted` {`nodes`, `edges`}, or `null` where there is no room; a smaller `limit` gives it more. Every region of the mesh has `roles` there ([ADR 1276](adr/1276-f1117-registration-region-roles-per-physics.md)), its role in the case's physics derived from the features that attach to it: {`flow`: `fluid` (default), `solid` (a `solids` entry names the zone), `porous` (a porous source names it), `excluded` (`mesh.exclude.zones` names it, [ADR 1281](adr/1281-f1119-registration-flow-zone-excluded.md)), or null for a patch, face zone or node set}, or {`solid`: `deformable` (default), `rigid` (one rigid set holds all the set's nodes), `excluded` (an element set that `mesh.excluded_sets` names, [ADR 1279](adr/1279-f1120-registration-solid-element-sets-excluded-from-the-model.md)) or `load_only` (an element set that a `[load_only.<name>]` table names, [ADR 1285](adr/1285-f1122-registration-load-only-with-excluded-and-rigid-sets.md))}; `conflict` where two features give different roles, which is the error `VC260` with `roles` and `paths` (every key). A solid or porous source given by `all`, `box` or `register` names no region and gives no role. On regions that are excluded, load-only or rigid ([ADR 1301](adr/1301-f1118-registration-checks-of-region-participation.md)): `VC261` a pair or coupling with an excluded side, `VC262` a cyclic pair on a part that an exclusion cuts off, `VC263` a rigid region with no deformable neighbour that nothing holds, `VC264` a motion's inertia from elements that are excluded or load-only (a warning where others are left), `VC265` a boundary condition or source on an excluded region; and `CP007` a solid case whose axis or origin differs from that of the flow run's motion it takes its speed history from ([ADR 1300](adr/1300-f1074-registration-solid-case-reads-a-flow-runs-motion-history.md)). On motions: `MO004` a region that is not in the mesh, `MO005` an axis that misses its region, `MO101` a solved motion without a wet wall, `MO102` a motion that nothing moves, `MO104` a driven rotation that nothing resists (warnings), `MO201` a loop of springs without a damper (info). On the time step (warnings, with `dt_limit`): `TS101` a mesh that turns more than 5 degrees a step, `TS102` a spring and `TS103` a coupled or solid mode with fewer than 20 steps per period, `TS104` an explicit coupling below the inertia that the fluid needs at this step, `TS105` a sliding pair too fast for two pressure correctors. When the case's bytes are a kept revision (`.rcfd/revisions/`, made by an accepted `edit_case` or `new_case`, or by `start_run`), the result is stored beside it as `<hash>.validation.json`; a read-only server stores nothing ([ADR 1250](adr/1250-f1034-registration-landing-case-revisions-and-the-start-run-gate.md)) |
| `refine_case_mesh` | write_files | Refine x2 of the case's generator mesh, written through `edit_case`'s rule: `edits`, `cells`, `cells_after`, `two_d`, `memory_after`, `case`, `written` (`edit_case`'s result); arguments `case`, `factor` (2), `base_hash`, `reason`; for a case on a mesh `build_mesh` wrote ([ADR 1343](adr/1343-f1099-registration-refine-coarse-pre-solve-and-cell-estimates-from-the-build-recipe.md)) the mesh is built again from its recipe with every count doubled, as `meshes/<name>_x2.rcfdmesh` with its recipe (then `_x4`), `edits` is the one edit of `mesh.file`, and `counts` and `mesh` {`path`, `recipe`, `family`, `reused`} are added; 1009 with the reason for any other mesh file, 1004 with the reason for `axial_fan_sector` and a count over its maximum (nothing written), 1200 on a changed file. `rcfd check <case> --refine 2` prints the same edits without writing |
| `set_feature` | write_files | a feature of the registry (`list_features`) switched on or off in a case and attached to named regions ([ADR 1360](adr/1360-f1115-registration-set-feature-switches-a-registry-feature-and-attaches-it-to-regions.md)): arguments `case` (flow `.toml` or `.json`, solid `.toml`), `feature`, `enabled`, and optional `regions` (region names, or {attachment path: name or list}), `params` ({dotted setting path: value} of the feature's own settings), `base_hash`, `dry_run`, `reason`. In a path `{name}` stands for each entry the call makes, one per region and named after it. On writes the switch, the attachment keys and `params`; a feature that is one of several models needs its value in `params`. Off puts the file's bytes from before the "on" back (`restored: true`) when the file was not changed since; otherwise it writes the registry's off value or takes the feature's tables out and keeps every other line (`restored: false`). Off removes the feature whole: when it was on in the file before the tool's first "on", that older text goes too, and the revision that the "on" kept (`.rcfd/revisions/`, named by its `new_hash`) still holds it. A region that is missing or of another kind is refused (1003, `data.diagnostics` with `valid`, `valid_total` and the `nearest` three), as is a case that is not valid after the edit; nothing is written. One journal line and one revision, as `edit_case`. Returns `written`, `restored`, `form`, `old_hash`, `new_hash`, `state` {`on`, `switch`, `regions`, `settings`}, `diagnostics` (`validate_case`'s about this feature: requirements, conflicts, regions) and `counts` of the whole check |
| `migrate_case` | write_files | a case whose mesh comes from a generator translated to a new case on a built mesh file ([ADR 1555](adr/1555-f1102-registration-translator-of-a-generator-case-to-a-built-mesh.md)): arguments `case` (flow `.toml` or `.json`, solid `.toml`), `name` (default the case's name with `-built`), `reason`. Writes `meshes/<name>.rcfdmesh`, `meshes/<name>.recipe.json` and the case `<name>` beside the old one, all three or none; the old case is not changed and no file is replaced (1004). The new case has `mesh.source = "file"` and `mesh.file`; the generator's keys are cut out (they are in the recipe) and every other key and comment stays byte for byte. Before the write the new case is read with the built mesh and its mesh compared with the generator's. Refused: a case on a mesh file, a generator not proven yet (`annulus_3d_cylindrical_interface`, `annulus_3d_sector_cylindrical_interface`: F-1093), `mesh.scale` other than 1, and a text whose mesh settings do not stand on lines of their own. Returns `case`, `hash`, `from`, `family`, `mesh`, `recipe`, `mesh_file`, `removed`, `files` and the mesh's counts. From the command line: `rcfd project migrate-case <dir> <case> [--name <name>] [--reason <text>]` |
| `list_sites` | read | [ADR 0739](adr/0739-f848-proposal-run-sites-a-remote-simulation-service-for-the-studio-cli-and-mcp.md): the run sites of the user's sites file (`RCFD_SITES_FILE`, else `%APPDATA%
cfd\sites.toml` or `~/.config/rcfd/sites.toml`): `file`, `sites` [{`name`, `kind`, `host`, `engine`, `work`, `budgets`, `assistant`, `confirmed`, `accept_engines`}]; nothing is started and nothing is sent; 1003 when the file does not read. `rcfd site list --json` prints the same |
| `start_run` | execute | The case file is validated first as `validate_case` does ([ADR 1250](adr/1250-f1034-registration-landing-case-revisions-and-the-start-run-gate.md)): with an error-level diagnostic it is refused with 1003, `data` {`revision`, `errors`, `warnings`, `diagnostics`} (and `created` when the call made the case), and nothing is queued; `validation: true` adds `validation` {`revision`, `errors`, `warnings`} to the reply. The check looks at the case as it will run, with the entries of `run_time` and `set`, and its record names them ([ADR 1769](adr/1769-f1685-registration-the-check-before-a-start-looks-at-the-case-as-it-will-run.md)). Not checked: a `dry_run` and a `from_run` rerun. ADR 0737: `run_time` {`simulate_s`, `courant`, `max_dt`, `mode`, `adaptive_correctors`} puts the engine's time-step entries before the store plan's and `set`'s, and adds `run_time` (the plan) to the reply; `dry_run: true` writes nothing and returns {`dry_run`, `case`, `set`, `store`, `run_time`, `check` (the check-only reply of the case with those entries), `memory_mb`, `memory`, `runner` {`running`, `would_start`, and the members of `service`, below}}. With `from_run`, `run_time` and `dry_run` are -32602 too (a rerun keeps its run's settings). Otherwise: `run`, `case`, `state`, plus `created` (the `new_case` result) when it made the case and `store` {`applied`, `set`, `snapshots`, `estimated_bytes`, `note`} unless `store` is `none` (`applied` false with the reason in `note` when the case or a `set` entry gives the store; a case file that does not read as a case is refused with 1003 before anything is queued); arguments `case` or `new_case` (an object with `new_case`'s arguments: the case is made first, then run, in one call), `set` [`path=value`], `priority`, `threads`, `mem_mb`, `continue_from` (a run id of the project: the run starts from that ended run's `output/restart.rcfd`), `max_steps` (at least 1), `from_run` (instead of `case` or `new_case`: a new run of that run's `case.snapshot` with its `run.json` settings and `case_dir`, `priority`, `threads` and `mem_mb` overriding them; the reply has `rerun_of`, and so does the new `run.json`; -32602 with `case`, `new_case`, `set`, `store`, `continue_from` or `max_steps`, 1202 no such run, 1003 its settings do not read; [ADR 0734](adr/0734-f828-proposal-run-records-launch-argv-build-id-time-unit-rerun-and-mesh-hash.md); the same from the command line: `rcfd-runner rerun <id>` and `rcfd-runner start ... --continue-from <id> --max-steps <n>`), `service` in the reply only when the project's run service calculates with another build of `rcfd` than these tools (below), `store` (`plan`: the Studio's field-store proposal of [ADR 0140](adr/0140-wave48g3-store-fields-by-default.md), about 100 snapshots in f32, put before `set` unless the case or a `set` entry gives `output.store_interval` or `output.store_time_interval`; `none`: only what the case asks for; default `plan`, also for an existing `case` since [ADR 0741](adr/0741-f271-registration-the-field-store-plan-as-the-default-of-start-run.md), on the maintainer's approval of ADR 0186 Q2 (a); `none` is the way back to a run that stores only what its case asks for; the tool's own description of `store` says so since [ADR 0774](adr/0774-f862-registration-the-description-of-start-run-store-argument.md)); `site` (ADR 0739: a site of `list_sites` with `assistant = true` that the user confirmed with `rcfd site check <name> --confirm`; the run's inputs are uploaded there, `run.json` has `site`, the run folder here is kept up to date from the site and `site.json` and `site.jsonl` say where and how; a site without `assistant = true`, an unknown one or one not confirmed is refused before anything is written or sent, code 1002; the reply has `site`); starts the project's `rcfd-runner` when none is alive, with its output appended to `.rcfd/runner.log`; a runner that exits before it holds the project's lock gives an error result at once (code -32000, `data.run` the queued run) whose message has the runner's exit code and the end of that log ([ADR 0146](adr/0146-job48l-runner-output-early-exit-windows-inherited-handles.md)) |
| `pause_run`, `resume_run`, `cancel_run` | execute | `run`, `requested`, `state`; 1002 for a run that already ended |
| `list_trash` | read | the project trash (`.rcfd/trash/`), newest first: `items` [{`token`, `kind` (`run`, `results` or `case`), `path`, `parts`, `trashed`, `who`, `reason`, `hash` (case files only), `bytes`, `actor`}], `bytes` (all items), `total`, `offset`, `next_offset`, `skipped` [{`path`, `message`}]; arguments `offset`, `limit` ([ADR 0736](adr/0736-f829-proposal-a-project-trash-with-restore-and-compare-and-set-for-settings-set.md)) |
| `trash_run` | write_files | moves an ended run's folder `runs/<id>/` into the trash: `token`, `kind`, `path`, `bytes`; argument `run`. 1002 when the run has not ended; 1003 with `data.runs` while an unfinished run continues from it (`settings.continue_from`); one journal line `trashed` |
| `trash_results` | write_files | moves a run's `fields/` and `output/` (argument `parts`, required, from those two; a part the run does not hold is refused) into the trash; the run's record, log and residuals stay; argument `run` |
| `trash_case` | write_files | moves a case file under `cases/` into the trash; arguments `path` and `base_hash` (required: the file's hash from `read_project_file`; 1200 with `data.current_hash` when it changed); 1004 outside `cases/` or for a folder, 1202 when absent |
| `restore_trash` | write_files | moves a trashed item back where it was: argument `token`; 1200 with `data.path` when that path is taken now, 1202 for no such token, -32602 for a malformed one; one journal line `restored` |
| `empty_trash` | delete | removes trashed items for good: `removed` [tokens], `count`, `bytes`; arguments `tokens` (default: all), `older_than_days`; one journal line `trash_emptied`. There is no automatic emptying. The same from the command line: `rcfd project trash`, `trash-list`, `restore`, `empty-trash` |
| `wait_run` | read | `run`, `from`, `state`, `changed`, `terminal`, `waited_s`, `status`, `turbulence_runaway`? (as `run_status`); returns when the state differs from `from` (default: the state at the call) or the run ended, at the latest after `timeout_s` (default 30, at most 60) |
| `show_view` | write_files | [ADR 0805](adr/0805-f976-registration-a-view-specification-and-show-view.md): shows a view in the Studio that has the project open (Claude's canvas, guardrail G23): `shown`, `id` (the hash of the written file), `path` (`.rcfd/views/current.json`), `hash`, `studios` (how many Studios have the project open), `panels`; arguments `view` (the specification below) and `reason`. The view is checked against the project first: an invalid one is error 1003 with `data.errors` [{`key`, `reason`}] (every error, at most 20; `errors_total`) and nothing changes; with no Studio open, error 1002 says so and nothing is written. Otherwise the file is written and one journal line `view_shown` (`path`, `hash`, `panels` the kinds, `studios`) tells every open Studio, through its change feed, to show it |
| `read_view` | read | the view shown last: `exists`, `path`, `id`, `hash`, `shown`, `actor`, `reason`, `view`; `exists` false and `view` null when none was shown |
| `export_view` | write_files | [ADR 0823](adr/0823-f980-registration-a-view-exported-as-one-self-contained-html-page.md): writes a view as one self-contained HTML page: `exported`, `id`, `path`, `hash`, `bytes`, `panels`; arguments `view` (as `show_view` takes it; a view of a run is written as its category's layout; default the view shown last, 1202 when none was shown), `out` (`exports/<name>.html`, default `exports/view-<id>.html`; 1003 at `out` otherwise) and `reason`. The page has no script and fetches nothing (a Content-Security-Policy of `default-src 'none'`); it carries the Studio's stylesheets (`tokens.css`, `base.css`, `canvas.css`, `export.css`) inline, draws fields and a case's mesh as inline SVG of the store's surface in the Studio's colour table, plots as inline SVG lines, and names in each panel the files it read with their hashes and the engine version. An invalid view or `out` writes nothing; no Studio need be open. One journal line `view_exported` (`path`, `hash`, `bytes`, `panels`) |
| `open_window` | write_files | [ADR 1533](adr/1533-f1421-registration-named-windows-each-with-one-scene.md): opens a named window of the Studio with one scene, brings a closed one back or reuses an open one: `did` (`opened`, `reopened`, `reused`), `window`, `path`, `hash`, `place`, `objects`, `view` (the camera worked out), `open` (the open windows), `studios`; arguments `window`, `scene` (below), `place`, `reason`. At most four are open: a fifth is 1004 with their names in `data.possible`. With no Studio open, 1002. While the Studio is still reading the project, the answer has `studio_note` and the window comes afterwards; when the last Studio could not read it, the 1002 says why ([ADR 1773](adr/1773-f1689-registration-a-slow-engine-is-not-a-failed-one.md)) |
| `change_scene` | write_files | changes one named part of a window: `object` with `set` (merged; null takes a key away) or `remove`, or `camera`, or `place`: `changed` (the keys), `view`, `shown`. Nothing else changes; the camera stays unless it is given |
| `close_window` | write_files | closes a window and keeps its scene: `closed`, `was_open`; 1004 for a window that the person has pinned, or whose frame or camera they hold |
| `list_windows` | read | every window, open and closed: `name`, `open`, `pinned`, `place`, `scene`, `view`, `draw`, `changed`, `hash`; `limit`, `studios`. With `readings: true`, which only the Studio needs and the tool list leaves out, each open window of a scene has `readings`: what was read at places of its runs, oldest first, as kept in `.rcfd/readings` ([ADR 1682](adr/1682-f1597-registration-the-person-sees-and-follows-what-claude-reads.md)). The same four from the command line: `rcfd project window-open`, `window-change`, `window-close`, `window-list`; the pin is the person's (`rcfd project window-pin`, no tool) |
| `place_probe` | write_files | [ADR 1543](adr/1543-f1422-registration-probes-that-live-in-the-scene.md): puts a named probe into the scene of a window: `did` (`placed`, `changed`, `unchanged`, `removed`), `point`, `cell`, `run`, `field`, `unit`, `value`, `snapshot`, `step`, `time`, `state` (of the run), `monitor`?, `curve`?; arguments `window`, `probe`, a place (`at`, or `patch` with `side` or `near`), `field`, `run`, `monitor`, `curve`, `remove`, `reason`. Outside the mesh is 1003 with `possible` {`nearest`, `distance`}. `rcfd project window-probe` |
| `sample_field` | read | the stored values of a field at `points` or along a `line`, or of the probes of a `window`: `samples` [{`point`, `cell`, `value`, `s`?, `nearest`?, `history`?}] (or `probes` by name), `unit`, `snapshot`, `step`, `time`, `state`, `outside`. `history: true` adds {`x` (`time` or `step`), `step`, `time`, `value`, `of`} up to that snapshot. `rcfd project sample` `line` `{from, to, n: 2 to 50, mean: "plane"}` gives for each place the section square to the line, its connected part nearest to the place: `parts`, `area`, `mean`, `mean_mass`, `rms`, `min`, `max`, `flow` and `mass_flow` {`out`, `back`}, from the velocity of the cells; `line` `{points, n, mean: "flow", against: <run>}` with `field: "p_total"` cuts a finished run square to a smooth line through the points and gives where the total pressure is lost, the flow through each cut (`face_flow`: by the solver's own face fluxes, where the run left a restart file) and the difference to another run ([run control](run-control.md#where-along-a-duct-the-total-pressure-is-lost)); `line` `{patch}` a whole patch, with the run's own `mass_flow` and `mass_weighted_average` reports of it (`report`, `report_mean`) at that step. A reading of a run is kept for the windows (`.rcfd/readings`, the last 50, no results): `windows` names the open ones of the run, `followed` whether one goes to it, `kept: false` that it could not be kept, as in a read-only server; `reason` says why it is read, in a few plain words, for the person who sees it (F-1597). `rcfd project window-follow <dir> --on` or `--off` is the person's switch whether the windows go to what is read |
| `seek` | write_files | [ADR 1552](adr/1552-f1423-registration-one-clock-and-the-person-can-take-over.md): moves the one clock of the windows to a moment: `moved`, `run`, `snapshot`, `snapshots`, `step`, `time`, `stored`, `asked`? and `between`? (the time asked for lies between two stored ones), `event`? {`monitor`, `extreme`, `value`, `step`}; or a window to a place: `place` {`point`, `cell`?, `field`?, `value`?, `unit`?}, `view`. `held`: what the person holds and stayed. Arguments `to`, `window`, `run`, `request`, `reason`. `rcfd project window-seek` |
| `play` | write_files | `do` `play`, `pause` or `live`: `did`, `run`, `snapshot`, `from`, `to`, `rate` (snapshots a second), `seconds`, `loop`; arguments `do`, `from`, `to`, `seconds` or `speed`, `loop`, `window`, `run`, `request`, `reason`. `rcfd project window-play` |
| `take_control` | write_files | a control that the person holds comes back to the client for a new request of the person: `control`, `window`, `was_held`; arguments `control` (`camera`, `clock`, `selection`, `window`), `window`, `request` (their words; the same ones count once), `reason`. While the person holds a control every tool that would move it answers 1004 with `data` {`held_by`: `person`, `control`, `window`, `since`} and writes nothing. `list_windows` has `stage` {`clock`, `held`, `selection`?}, and `sample_field` with `window` reads at the clock's snapshot, its `history` over all of them. `rcfd project window-control` (there also the person's `--take` and `--give`). A request that gives a held control back is said in every open window, and by `list_windows` in `stage.taken` [{`id`, `controls`, `window`, `request`, `says`}], until the person answers (`rcfd project window-answer <dir> <id> --seen` or `--back`); the journal line has `gave_back` and `says` |

`service` (ADR 1761) is {`running`, `solver`, `tools`, `same_build`, `warning`}: `solver` and `tools` are {`path`, `version`, `build`
{`exe_hash`, `git_rev`}} of the `rcfd` that the run service starts and of the one beside these tools; without a service, `solver` is
that of the next one. `same_build` is null when it cannot be told. `warning` is null, or one sentence with the way out when the two
are different builds. What happens then is in [run control](run-control.md), "After an update".

A window's scene (version 1; checked by `crates/rcfd-workspace/src/windows.rs`, kept in `.rcfd/windows/<name>.json`) is
`{version: 1, run, objects: {<name>: {show, ...}}, camera?}`. An object has `show`, and `run`?, `field`?, `range`? [low,
high] and `opacity`? (above 0 to 1), with by `show`: `surface` {`patch`?}, `cut` {`axis`, `at`}, `iso` {`of`, `level`},
`streamlines` {`seeds`?}. An object with its own `run` shows that run, so one picture goes from flow to stress by
`change_scene` {`window`, `object`, `set`: {`run`, `field`}}. `camera` is `{frame?, from?}` or `{eye, target, up?}`. An
error is 1003 with `data.errors` [{`key`, `reason`, `possible`?}]: `possible` is the list, or the interval {`above`,
`below`}, of what would be taken.

The surfaces of a solid run have the names of the surface sets of its mesh
([ADR 1699](adr/1699-f1616-registration-the-surfaces-of-a-solid-run-have-their-names.md), F-1616), in `patch` of an object, of
a probe and of a mean. A name always means all outer faces of its set, also when sets overlap. Outer faces in no set, or only
in a set that overlaps a smaller one, are `defaultFaces`. A run made before F-1616 gets the names from its case and its mesh
file, if that file lies in the project and still has the hash of `run.json`; its `defaultFaces` is the whole outer surface.
Without the names the refusal of one says why.

A scene with `mesh` in place of `run` ([ADR 1681](adr/1681-f1596-registration-a-window-shows-a-mesh-and-its-making.md),
F-1596) shows a mesh file `meshes/<name>` or the mesh of a case, also one that is not there yet. Its objects are `surface`
and `cut` (whole cells), coloured by `patch` (surface only), `non_orthogonality`, `skewness` or `aspect_ratio`; `iso`,
`streamlines` are refused, and probes until the window shows a run; a probe placed then stays at its place and goes with
the window to a newer run ([ADR 1682](adr/1682-f1597-registration-the-person-sees-and-follows-what-claude-reads.md) D8). `edges` (true for a mesh, false for a run when it is not given; also on the surface
and the cut of a run) draws the sides of the cells. `list_windows` then has `mesh` {`of`, `showing` (`waiting`, `surface`,
`mesh` or `run`), `says`, `stages`?, `making`?, `run`?}, and `view` is `{}` until the first picture. The window goes on with
the first stored snapshot of a later run on that mesh; `follow: false` keeps the mesh. How a script outside rcfd reports its
stages is in [Mesh import](mesh-import.md).

A probe is kept beside the scene, in `probes` of the window's file, without its value; a window opened by `curve` has
`curve: {of}` and shows the values over time of all probes of that window. `list_windows` gives `draw` and the values of
the newest snapshot of each run, so they go on while a run computes; an object that cannot be made from it keeps the last
one it could be made from, with `behind` {`snapshot`, `reason`}. `read_feed` has `grown`, the runs whose field store
changed since the last answer, and `readings`, the number of the newest reading, when there is a new one (F-1597).

The view specification of `show_view` (`rcfd-view`, version 1; checked by `crates/rcfd-workspace/src/view.rs`) is
`{version: 1, title?, layout?: {columns}, panels}`: `title` 1 to 200 characters, `columns` 1 to 4 (default the smaller of
2 and the number of panels; panels fill the grid row by row), `panels` 1 to 8, each `{kind, title?}` with the keys of its
kind and no other: `case` {`case`: a `.toml` or `.json` file under `cases/`}, `run` {`run`}, `field` {`run`, `field` (stored
in the run's field store), `snapshot`? (an index; default the last)}, `mesh` {`mesh`: an entry of `list_meshes`}, `plot`
{`run`: its residuals}, `monitor` {`run`, `monitor`: a name of its `monitors.<name>` series}, `table` {`runs`: 1 to 10
distinct run ids}. [ADR 0854](adr/0854-f984-registration-derived-pictures-and-a-mesh-picture-as-canvas-panels.md)
(F-984) adds `picture` {`run`, `field`, `snapshot`? (as `field`), `picture`: one of `iso` {`level`: inside the field's
range at the snapshot}, `slice` {`axis` (`x`, `y` or `z`), `at`}, `cut_surface` {`axis`?, `at`? (a cut plane, given
together), `keep`? (`below` or `above`), `vectors`? (a boolean, arrows); a cut or `vectors` true} or
`streamlines` {`axis`?, `seeds`? (1 to 1000)}}, a derived picture of `derive_picture` drawn by the field view, and
`mesh_picture` {`mesh`: an entry of `list_meshes` that reads as a mesh}; the page `export_view` writes draws both
([ADR 1070](adr/1070-f1006-registration-adr-1040-on-the-current-base.md), F-1006).
[ADR 0807](adr/0807-f979-registration-live-meshes-settings-and-monitors-on-the-canvas.md) (F-979) adds `mesh`
{`case`: a `.toml` or `.json` file under `cases/`, in place of `mesh`} (the mesh of that case), `monitor` {`case`,
`monitor`: a report of the case, `reports.<name>`, in place of `run`} (followed in the case's newest run) and
`setting` {`case`, `setting`: a dotted setting path of the case, as `edit_case` takes it, at most 200 characters}
(its value, which `read_view` gives under `settings`);
[ADR 0826](adr/0826-f978-registration-the-process-view-of-a-case.md) (F-978) adds `process` {`case`} (the case's
steps from its creation to its last result, which `read_view` gives as `process`, at most 1000 steps with
`steps_total` counting all; each step names the view of its state).
[ADR 0817](adr/0817-f977-registration-layouts-chosen-by-the-case-category.md) (F-977) adds a second form,
`{version: 1, run, title?, layout?}` without `panels`: a view of a run that takes the layout of its case's category
(the panels chosen for the category of the run's case); `run` and `panels` together are refused at `panels`.
[ADR 0859](adr/0859-f986-registration-plot-and-field-panels-that-follow-a-cases-newest-run.md) (F-986) adds `plot`
{`case`: a `.toml` or `.json` file under `cases/`, in place of `run`} (the residuals of the case's newest run) and
`field` {`case`, `field`: a field the case stores, in place of `run`, with no `snapshot`} (the latest snapshot of the
case's newest run, followed while it runs); the page `export_view` writes draws each for the case's newest run.
Each run, case, mesh, field, snapshot and monitor must exist. An error's `key` is the dotted path of
the value (`version`, `layout.columns`, `panels[2].kind`, `panels[1].colour` for a key that is not allowed). The Studio
draws each kind with its existing view: the case's and the mesh's rows of the project home, the run workspace, the field
view, the residual and monitor plots of the time panel, the project home's rows of the runs.

Which Studios have the project open: the Studio starts its reading server with `--canvas` (with `--project` only; without
`--project` the server exits 2), which registers the process in `<temp>/rcfd-canvas/<hash of the project root>/<pid>.json`
while it runs; `show_view` counts the files whose process is alive (`rcfd-mcp`) and removes the others. Nothing of this is
in the project folder. A Studio that opens the project later shows the last view (`read_view`).

**With no Studio open** ([ADR 1625](adr/1625-f1521-registration-the-studio-as-screens-only.md)), `open_window`, and
`place_probe` for a window that is or shall be open, start the Studio as screens only (`rcfd-studio --screens
<PROJECT_DIR>`): the project's open windows, no home. The answer comes when that Studio has the project open, at most 30 s
later. It ends by itself 10 s after its last window was closed; runs go on without it. Which program is started is never
part of a call: it is the Studio that the engine is installed in (`<studio>/resources/bin/rcfd-mcp`), or the one that the
server was started with, `rcfd-mcp --project <dir> --studio <absolute path>`. A program in the project folder is refused,
and `PATH` is not searched. With no such program, or one that does not open the project, the answer is error 1002 with what
to do, and no window is written. `show_view` needs a Studio with its main window: beside a Studio of screens only it
answers 1002 and names `open_window`.

**The progress of a run in a window** ([ADR 1637](adr/1637-f1532-registration-the-screen-that-shows-a-run-while-it-computes.md)):
`open_window` takes as `scene` also `{version: 1, chart: {of: "progress", run, watch?: [1 to 8 names of watched values]}}`,
for a run with or without stored fields. The window shows the residuals with their targets and each watched value (without
`watch` the first four by name) over the iteration or the time, and follows the run while it computes. `list_windows` gives
such an open window `chart`: `state`, `says` (the state, the step, the time so far and the time left in a sentence),
`unusual` (sentences of the solver and of `value_states`; empty when there is nothing), `step`, `time`, `elapsed_s`, `left`
{`seconds`, `to`, `at_most`} or null, `x` {`name`, `unit`}, `plots` [{`name`, `unit`, `log`, `limits` [{`name`, `value`}],
`series` [{`name`, `x`, `value`}]}] and `left_out` (the names not shown). `sample_field` with `window` and `history: true`
gives the same chart with the `points` {`x`, `y`, `of`} of each series. The time left takes the mean speed so far to last. It
is null before ten further steps are recorded, for a run that is not running and for one with several stages; for a steady
run it is the time to `solver.max_iterations`, so the most it can be. `change_scene` changes only the place of such a
window, and `place_probe` does not take it (1004). The clock of other windows does not follow it.

A `field` panel with `run` and no `snapshot` shows the run's latest snapshot and, while the run is live, follows its new
snapshots as they are written ([ADR 1031](adr/1031-f1008-registration-a-field-panel-of-a-run-follows-its-new-snapshots.md),
F-1008); a `field` panel with `snapshot` keeps that snapshot. A `picture` panel with `run` and no `snapshot` follows in
the same way, the Studio asking the engine for the picture again for each new snapshot it shows
([ADR 1043](adr/1043-f1146-registration-a-picture-panel-of-a-run-follows-its-new-snapshots.md), F-1146); a `picture`
panel with `snapshot` keeps that snapshot and its picture.

In the view of a run, a fan passage or another rotor sector on a mesh file has the category of its generator, by the regions and the recipe of the
file ([ADR 1366](adr/1366-f1100-registration-flow-category-from-the-mesh-files-regions-and-recipe.md), F-1100): the recorded
family `axial_fan_sector`, or a cell zone with the word `rotor` in its name together with a rotational periodic pair,
which the file holds or the case makes with `mesh.periodic_pairs`; the reason names the zone, the pair and where the pair is from.
With a free stream such a case had the category external aerodynamics before F-1100, and has internal flow and turbomachinery now.

A file that an entry of `set` names (a mesh, a restart, a table, a mechanism, a user function, a solid case, an output folder, also in a
stage of a chain) must lie inside the project; otherwise the call is refused with 1004 at that setting before anything is read, written
or queued. The same holds for `edit_case`, for the conditions, overrides and map points of the design tools, for a rerun, and for
`rcfd-runner start --set`. `..` and absolute paths are fine when they stay inside; links count where they lead. `rcfd run --set` by hand is
free ([ADR 1688](adr/1688-f1603-registration-files-named-by-set-stay-inside-the-project.md)).

On Windows the runner that `start_run` starts (and the solvers it starts) also inherit `rcfd-mcp`'s standard input and output
pipes, because std starts processes with handle inheritance on and the workspace allows no unsafe code. Measured: after the
server has exited, its standard output reaches EOF only when that runner exits ([ADR 0146](adr/0146-job48l-runner-output-early-exit-windows-inherited-handles.md)
C2). What this does to Claude Code when it closes or restarts the server has not been checked. On Linux the pipe closes with the
server.

Edits (`edit_case`, `write_note`) are compare-and-replace under a cooperative lock (`rcfd_project::atomic::replace_if_hash`). The
file is replaced only if it still has `base_hash`, while `.rcfd/locks/<hash of the path>.lock` is held. Writers that do not take the
lock (an editor, a shell command, Claude Code's own Edit and Write tools outside the folders the plugin's hook guards) are not
stopped; the feed reports their edits afterwards as `external`.

The project journal, `.rcfd/edits.jsonl`, has one JSON line per accepted write, case creation, mesh import, run submission,
stored design evaluation and accepted run request, from the MCP server and from the Studio alike ([ADR 0188](adr/0188-adr-0173-amendment-4-f273-registration-project-journal-and-change-feed.md)).
Each line has `t`, `kind`, `who` (the command), `seq` (one more than the last, given under the short lock
`.rcfd/locks/journal.lock`; lines written before ADR 0188 have none), `actor` {`client` (`mcp` or `studio`), `instance` {`pid`,
`started`}} when the writer has one, and `reason` when given. By kind:

- `edit`: `path`, `old_hash`, `new_hash`, and `changes` [{`path`, `old`, `new`}]: for `edit_case` each setting set, for a Studio
  save every setting whose value changed (values as the case reads them, defaults included). At most 100 entries
  (`changes_total` when cut); a value over 1 000 bytes of JSON is written as {`bytes`, `hash`}. A line of `set_feature` also has
  `feature`, `enabled` and, when it switched the feature on, `undo` {`at`, `len`, `old`}: the byte range of the new text that differs and
  the old text there (left out over 4 000 bytes).
- `case_created`: `path`, `hash`, `bytes`, `from`, `data_files` [{`path`, `hash`, `written`}].
- `mesh_imported`: `path`, `source`, `format`, `files` [{`path`, `bytes`, `hash`}], `cells`, `faces`, `patches` (their count).
- `run_submitted`: `run`, `case`, `set`, `priority`, `threads`, `mem_mb`, `continue_from` and `max_steps` when set; for a run of
  `design_run_study` or `design_evaluate` also its tags `study`, `variant` and `condition`
  ([ADR 0794](adr/0794-f274-registration-journal-lines-of-design-runs-and-records.md)).
- `run_control`: `run`, `requested` (`pause`, `resume` or `cancel`).
- `design_recorded` (ADR 0794): one line per evaluation a design tool stored. A record of a study: `path`
  (`<study>/evaluations.jsonl`), `hash` (of that file up to the end of the record's line), `study`, `variant`, `index`, `source`
  (`evaluated` or `recorded`), `ok`, `conditions` [{`condition`, `status`}]. A point of an operating map: `path`
  (`<out_dir>/map.json`), `hash`, `files` [{`path`, `hash`}] (`map.csv`, and `map.meta.json` in the last one), `point`, `label`,
  `ok`, `status`. `ok` is false for a run that failed or did not converge.
- `design_created` (ADR 0794): `path`, `hash`; for a study (`path` is its `study.json`) also `study`, and `files` when it was made
  from a session.
- `stale_lock_broken`: `path`, `age_s` (an edit lock older than 30 s was removed).
- `edit_lock_remove_failed`: `path`, `error`, `attempts` (the edit was written, but its edit lock could not be removed after
  retrying a transient error, for example a handle another program holds on the lock file; the lock is left until it is 30 s
  old, [ADR 0676](adr/0676-f755-registration-a-forced-control-of-the-edit-locks-starvation-and-of-a-lock-left-behind.md)).

Which Claude Code session an `mcp` actor belongs to is not recorded: no way to link the server's process to a session has been
checked (ADR 0188 Q4).

### The shape of a closed surface: `inspect_mesh` with `shape`

With `shape` the tool gives the report of [`rcfd shape`](shape-report.md) in place of the region inventory: wall thickness,
draft, undercut, least inner radius, roundness, area and volume, in total and for each region, each extreme with its place
([ADR 1675](adr/1675-f1571-registration-a-report-of-the-shape-of-a-closed-surface.md)). That page says what each number means
and how many facets a round face needs.

```json
{"path": "parts/housing.stl", "shape": {"unit": "mm", "within": 20, "pull": [0, 0, 1], "round": ["bore"]}}
```

| Key of `shape` | Meaning |
| --- | --- |
| `unit` | the length the file is in, such as `mm`; required, never guessed. Every length goes in and comes out in it |
| `within` | give the largest ratio of a thick and a thin place at most this far apart |
| `pull` | three numbers: give draft and undercut against this direction |
| `between` | pairs of regions, `[["a", "b"]]`: give their least distance |
| `round`, `sections` | regions whose axis, diameter and roundness are wanted; the bands of height, 1 to 50, default 5 |
| `spacing`, `weld` | how close the surface points lie; join points nearer than this first |
| `size` | name the places that are [narrow for cells of this size](shape-report.md#narrow-places-before-you-mesh), as `narrow` |
| `result` | with a solid `case`: a `.vtu` of its run, whose `displacement` moves the nodes first |

Give `case`, or `path`: a `.stl`, `.obj`, `.gltf` or `.glb` file anywhere in the project, or a mesh under `meshes/`. The answer
is the JSON of `rcfd shape --json` with the regions paged (`regions_total`, `offset`, `next_offset`); `axis` and `origin` are
not used. Every file named, also one that a glTF names beside it, must lie inside the project: a path or a link that leads
out is refused (1004, or 1003 for a glTF that names a file by `..` or an absolute path). An unknown key, a missing `unit` or
an unknown region is refused with its name, and a surface that is not closed with the place of the first open edge (1003).

### The budget and the person's release

A project can have a budget of computing time for one run and for the last 24 hours, set by the person in a terminal with
`rcfd project budget <dir> --run 1h --day 8h` ([ADR 1596](adr/1596-f1458-registration-the-engine-asks-the-person.md)). Without
one, runs start as before.

With a budget `start_run` first finds cells, steps, time and disk, from an earlier run of the same case or from a trial of a
few seconds. If the upper end of the time fits, the run starts, and the reply has `estimate` and `budget`. If not, the answer
is error 1210 with a numbered request, and nothing starts. The person reads it with `rcfd project requests <dir>` and answers
with `rcfd project release <dir> <n>` or `refuse`. Then the same call goes through once, within a day, as long as the case,
its mesh, the entries and the options are the same. No argument and no second call does this. The runs of all clients and of
the Studio count for the day. `start_run {dry_run: true}` shows the estimate without asking.

`design_run_study`, `design_evaluate`, `design_run_operating_map`, `design_uq`, `design_sobol` and `solid_run` have no
estimate, so in a project with a budget each call is a request.

This holds for the tools of the project, not for a shell: a client with a shell or file tools can edit `.rcfd` or imitate a
terminal. Start the client without them if the budget must hold, as [the trial of the windows](windows-trial.md) does.

### Deleting, overwriting and sending

Three more calls of a client are requests to the person, in every project, with or without a budget, and answered in the same
way ([ADR 1596](adr/1596-f1458-registration-the-engine-asks-the-person.md), amendment 3). The Studio and the command line are
not asked.

- `empty_trash`, when it would remove something. The release is for these items; what comes into the trash later stays.
- A write that replaces what the person changed in a file and this client has not read: `edit_case`, `set_feature`,
  `refine_case_mesh` and `set_runner_config` when a setting that they change is the person's, `write_note`,
  `design_create_variant`, `design_ledger_export` and `solid_run` when anything in the file is. Reading means the whole text
  with `read_project_file` (every page), or `runner_config`; a hash is not a text. After reading, the same call goes through
  without the person. A server that has just started goes by the project journal.
- `start_run` with a `site`. The request names the files that leave the machine, and a budget does not answer it.

The question is also a line of the feed, so the Studio shows it with the command that releases it. The server knows a change
made with another program only when the journal or this client knew the file before, or when it gave the client the file's hash
and not its text.

**A client with a shell or file tools can go around all of these requests**, the budget's included: it can empty the trash
folder, write a file, copy it to another machine or start `rcfd run` itself, without these tools. The requests stop a client
that has only the tools of this server. Who needs them to hold starts the client without a shell and without file tools.

### Project mode: the session tools that are not offered

With `--project`, a session tool whose every use needs a session of the server's memory, or makes one, is neither listed nor
callable (a call is the JSON-RPC error -32602 `unknown tool`), because in project mode cases, meshes and runs live in the
project folder ([ADR 0195](adr/0195-adr-0173-amendment-6-f275-registration-project-mode-tool-list-and-plugin-edit-hook.md) P1).
The 21 others (`list_cases`, `check_case_headless`, `read_status_stream`, the design, ledger and study tools and the solid case tools) stay, with the same
descriptors except the access class `execute` of `design_run_study`, `design_evaluate` and `design_run_operating_map` (ADR 0196
B, ADR 0200 S9); their `session`
arguments cannot be used there. `initialize`'s first sentence then names no session tool.

| Not offered with `--project` | Use instead |
|---|---|
| `create_case` | `new_case`, or `start_run` with `new_case` |
| `set_setting`, `get_setting` | `edit_case`; `read_project_file` (and `edit_case` with `dry_run`, whose `values` give the stored values) |
| `load_mesh`, `check_mesh` | `import_mesh` then `edit_case` of `mesh.source` and `mesh.file`; `check_case_mesh` |
| `run`, `status` | `start_run`, `wait_run`, `run_status` |
| `get_residuals`, `get_field_stats`, `render_image` | `read_residuals`, `field_summary`, `render_field` |
| `export_vtk` | every run of the run service writes `runs/<id>/output/solution.vtu` |
| `run_headless` | `start_run`; no equivalent for `continue_from`, interpolation, checkpoints, `out_dir` and `max_elapsed_s` |
| `list_workflow_tasks`, `create_workflow`, `edit_workflow`, `run_workflow_task` | none yet |

The desktop Studio (`apps/studio-web/`) embeds no Claude Code and keeps no allow-list (ADR 0801 Addendum 23; its Claude
Code panel and the allow-list file `.rcfd/claude-allow.json` it read were removed). Its Use with Claude Code registers
this server for the project folder with Claude Code itself (`claude mcp add rcfd-project --scope local -- <rcfd-mcp>
--project <folder>`), with full access; Claude Code's own permission prompts govern each call. The removed egui Studio
`rcfd-studio` (F-449) wrote that file with the 15 tools of its day when a project had none (ADR 0195 P5).

`--client <name>` names the actor client of the project journal's lines (default `mcp`; 1 to 32 of `a-z`, `0-9`, `_`,
`-`). The Studio's own servers run with `--client studio`, so a change Claude Code makes through its server (client
`mcp`) can be told from the Studio's own in the change feed (`read_feed`, each entry's `actor.client`). The default
changes nothing.

### The size of the list, and new tools

A client that loads the whole list gives it to the model at the start of every conversation, so the list with `--project` has a
limit: 99,200 bytes in all, 3,200 characters for a description and 400 for its opening
([ADR 1599](adr/1599-f1463-registration-the-tool-list-stays-small.md)). `crates/rcfd-mcp/tests/tool_list_size_f1463.rs` fails above
them. A new tool therefore replaces or shortens something, or its record raises the limit and says what the room is for.

- A new kind of object, view or study is a value of an argument of a tool that exists, not a new tool, unless its record gives a reason.
- A description begins with what the tool is for, and names the tool to use instead where two are near.

Whether a model finds the right tool is tried by hand, with the 76 plain requests of
`crates/rcfd-mcp/tests/data/tool_choice_f1463.tsv` (`right` is the tool, `also` a second one that is as good). Open a copy of
`example-projects/quick-start`, put each request as the first message of a new conversation, and note the first rcfd tool that is
called; the files that a request names need not exist, since only the first call counts. Do it once with the whole list loaded and
once with tools searched for (in Claude Code the environment variable `ENABLE_TOOL_SEARCH`, `false` and `true`).
Record the model, the date and the two shares that were right at the first call in a record. No such run has been made yet.

### The plugin's edit hook

The plugin's `hooks/hooks.json` runs `rcfd-mcp --edit-hook ${CLAUDE_PROJECT_DIR}` before every Claude Code `Edit`, `Write`,
`MultiEdit` and `NotebookEdit` call ([ADR 0195](adr/0195-adr-0173-amendment-6-f275-registration-project-mode-tool-list-and-plugin-edit-hook.md)
P6, ADR 0173 D5). In an rcfd project (a folder with `rcfd-project.json`) a call that writes a file under `cases/`, `runs/` or
`designs/` is refused (exit 2) with a message that names `edit_case` and `new_case`; Claude sees it as the tool's error.
`meshes/`, `notes/` and every other file stay writable, so Claude can still place a mesh file for `import_mesh`. Paths are
compared by whole components, with `..` applied, and again with links resolved (on Windows without letter case). The project
is the folder of the session or the nearest one above the file and below that folder, since `open_project` may have opened it
([ADR 1680](adr/1680-f1595-registration-a-running-session-attaches-to-a-project.md) D6). Outside an rcfd project the hook allows everything. It fails open: a missing `rcfd-mcp`, unreadable input (exit 1) or a timeout lets the
call go ahead, by Claude Code's rule. Shell commands and `.rcfd/` are not covered. Checked on Claude Code 2.1.319 with the
plugin loaded by `--plugin-dir`; its behaviour under `bypassPermissions` is not verified. To turn it off, disable the plugin
(which also removes its tools) or turn hooks off with Claude Code's `disableAllHooks` setting.

## Where to go next

- [Design loop](design-loop.md): the study, map and ledger formats the design tools read and write.
- [Run control](run-control.md): exit codes and the status stream behind the headless tools.
- [Service protocol](service-protocol.md): the methods, error codes and sandbox rules of the service.
