# rcfd solver service protocol, version 1.1

This page specifies the solver service: the transport, the error codes, the session states and every method with its
parameters. It is for people who write a client for the service or check what a tool of the MCP server does underneath. If
you use an assistant rather than write a client, the [MCP tool list](mcp-tools.md) is the shorter page; for exit codes, the
status stream and checkpoints shared with the command line, see [run control](run-control.md).

Identifier: `rcfd-service/1` (returned by `service.info` as `protocol`). The identifier names the major version: a service
of any version 1.x answers every request of version 1.0 as before. `service.info` also returns `protocol_version` (`"1.1"`)
and `cosim` (`"rcfd-cosim/1"`, the identifier of the co-simulation calls).

Versions:

- 1.0: everything below except the `cosim.*` methods.
- 1.1 (ADR 0345): the `cosim.*` methods, the error codes 1005 and 1006, and the members `protocol_version` and `cosim` of
  the `service.info` reply. No earlier method changed.
- 1.2 (ADR 0350, a measurement spike): the bulk data methods `data.*` (`rcfd-data/1`). They are off unless the program
  that embeds the service switches them on (`Service::enable_data`); `rcfd serve` does not. A service with them off
  answers as version 1.1 in every respect, `service.info` included. A service with them on reports `protocol_version`
  `"1.2"`, the member `data` (`"rcfd-data/1"`) and the `data.*` names at the end of `methods`.

Transport: JSON-RPC 2.0, one JSON object per line (newline-delimited), over TCP
(`rcfd serve --addr 127.0.0.1:7878`) or stdio (`rcfd serve --stdio`). Requests
without an `id` are notifications and get no response. Each TCP connection gets
its own thread, and connections share sessions.

The service has no authentication. `rcfd serve` therefore listens on a loopback address only: an `--addr` that resolves
to anything but loopback (`0.0.0.0:7878`, `10.0.0.2:7878`, a host name of another interface) is refused with exit code 2
and a message before anything listens (ADR 0739 Q9). To reach the service from another machine, use SSH (for example an
`ssh -L 7878:127.0.0.1:7878 <host>` forward). `--allow-unauthenticated-remote` lifts the refusal for a network the user
trusts; anyone who can reach the port can then use the service. The default address, `127.0.0.1:7878`, and every
loopback address behave as before.

## Cancelling a request

The notification `{"jsonrpc": "2.0", "method": "$/cancelRequest", "params": {"id": <id>}}` cancels the request with that
`id` on the same connection (F-1281, [ADR 1370](adr/1370-f1281-registration-cancel-entry-points-in-the-engine.md)). A
cancelled request gets no response, not even an error.

* A request that still waits for the ones before it is not started, whatever its method.
* `mesh.check` and `run.check` stop while they run. Every other method finishes once it has started, and answers.
* One part of their work has no place of its own that looks for a cancel: reading a mesh file or folder (Fluent and Gmsh
  `.msh`, OpenFOAM, rcfd's own format, Exodus, CalculiX, CGNS, and a mesh recipe with its steps). A cancel that comes
  meanwhile takes effect when that part has ended: there is still no response, and the requests behind it wait until then.
  The pressure-lag estimate of a transient case in `run.check` (rule SV301) does look (F-1303,
  [ADR 1384](adr/1384-f1303-registration-cancel-inside-the-pressure-lag-estimate.md)).
* A cancel for an unknown or answered `id`, a second cancel and one without an `id` are ignored. A client must accept a
  response that crossed its cancel.
* For each cancel that took effect the service writes one JSON line to stderr after the work has ended: `event`
  (`request_cancelled`), `id`, `method`, `tool` (null here), `state` (`waiting` or `running`), `ran_ms` and
  `stopped_after_ms`.

Requests of one connection are handled one at a time, in the order they came. `service.info` does not list the
notification, because `methods` holds requests.

## Limits and sandbox

`ServiceConfig` bounds cell count, steps per call, case runs per `design.*` call (`max_design_evaluations`) and event-log size.
`--root` confines every client-supplied file path (no `..`, no escape through symbolic links).
A relative `<dir>` is read once, from the working folder at the start, and is then the same as its absolute path (F-1306).
Write `--root <dir>` with a space: any other form, such as `--root=<dir>`, stops `rcfd serve` with exit code 2.

## Errors

| code | meaning |
|------|---------|
| -32700 | invalid JSON |
| -32600 | not a JSON-RPC 2.0 request |
| -32601 | unknown method |
| -32602 | missing or invalid parameters |
| 1001 | unknown session |
| 1002 | operation not allowed in the current run state |
| 1003 | settings failed validation; `error.data.diagnostics` is a list of `{path, line, message}` |
| 1004 | limit exceeded or path outside the sandbox root |
| 1005 | a hosted co-simulation participant returned an error; `error.message` is the participant's message |
| 1006 | no hosted co-simulation participant of that name |
| 1007 | settings conflict: the `base_value` or `base_hash` of `settings.set` or `settings.remove` is not what the session holds now; nothing changed; `error.data` is `{path, current_value, current_hash}` ([ADR 0736](adr/0736-f829-proposal-a-project-trash-with-restore-and-compare-and-set-for-settings-set.md)) |
| 1008 | the file changed since it was read; `data.current_hash` is its hash now (`case.save`, with `--ui`; ADR 0737) |
| 1009 | the case's mesh is a file, which Refine x2 does not refine (`mesh.refine`, with `--ui`, and `refine_case_mesh`; ADR 0737) |
| -32000 | internal error |

## Sessions and run states

`session.create` takes one of `{toml}`, `{settings}` (JSON object), `{path}`
(sandboxed) or nothing (defaults) and returns `{session}`. With `{toml}` or `{settings}` an optional
`base_dir` (sandboxed) is the folder that relative data paths of the case (mesh file, lookup tables) resolve
against, as a case file's own folder does for `{path}`. Without it they resolve against the sandbox root, else
the working folder (ADR 0144). The journal's create entry records `base_dir` when it was given.

States: `defined` -> `ready` -> `running` <-> `paused` -> `finished` | `stopped` | `failed`.

A `failed` run has the message in `error` of its status and in the `error` event. If it diverged (a divergence guard,
`turbulence.stop_on_runaway`, residuals that are not finite), status and event also have `diverged: true` (F-1357,
[ADR 1436](adr/1436-f1357-registration-the-service-reports-a-diverged-run-as-diverged.md)). `finished` has `converged`; only a run
that ended without an error is `finished`. If its turbulence quantities ran away and `turbulence.stop_on_runaway` is `false`, `converged` is `false` and status and event have
`turbulence_runaway`, the record of [run control](run-control.md) (ADR 1534); no other run has that member. State and event of an end change together: when `run.wait` returns, the event can be
polled, and when the event comes, `run.status` gives the new state.

The service refuses a settings change (1002) while the session is running or paused. A change discards the
built simulation and returns the session to `defined`.

## Methods

All session methods take `session`.

- `service.info`, `settings.schema` (JSON Schema of the case and of the monitor format)
- `session.create | list | close`; a row of `session.list` has `diverged: true` when `run.status` has it, else no such member (ADR 1456); likewise `turbulence_runaway` of a finished run (ADR 1534)
- `settings.get {path?}`, `settings.set {path, value, base_value?, base_hash?}`, `settings.remove {path, base_value?, base_hash?}` (delete a named entry such as `boundaries.lid`; journaled), `settings.validate`. With `base_value` (the value last read at `path`, null for absent) or `base_hash` (the `case_hash` of `journal.get`), the change is made only when the session still holds it, else 1007 (compare-and-set, ADR 0736); without either, the call answers as before
- `mesh.check`: quality report and patch list; 1004 for a mesh over `max_cells` whose cells can be counted before it is built
  (ADR 1443); so do `mesh.partition`, `mesh.inflate` (also for its result, before that is built), `mesh.refine` and `run.check`
  (ADR 1448). `settings.validate` builds nothing for such a case either and gives `ok: false` with the limit as a diagnostic at `mesh`
- `run.initialize | start {max_steps?} | pause | resume | stop | step {count?} | status | wait {timeout_ms?}`
- `monitors.get {names?, since?}` (JSON format `rcfd-monitors` v1; `names` and `since` are applied before the document is built and on the line protocol the reply is written without an intermediate JSON tree, so the last 100 samples of four series at 1e5 samples cost 0.3 ms instead of 21 ms, ADR 0353; the bytes of the reply did not change), `reports.get`
- `report.export {format: html|csv|json, path?}`
- `field.stats {name}`, `field.slice {name, max_points?}`, `field.export_vtk {dir?, name?}`
- `render.png {field?, width?, vectors?, path?}`: returns `data_base64`
- `render.glb {field?, patches?, min?, max?, path?, inline?}`: binary glTF 2.0 of boundary patches, flat coloured by the cell field (viridis, range from the data unless min and max are given). Returns size and face counts, `data_base64` only with `inline` (max 4 MiB), file only with a sandboxed `path`
- `log.tail {lines?}`
- `field.grid {name, cols?, rows?}`: field averaged onto a coarse grid (first row is the top), `null` where empty
- `panel.snapshot {since?, field?, cols?, rows?, log_lines?}`: status, new monitor samples, reports, log tail and optional grid in one call (used by the sidebar panel)
- `journal.get`: returns `{format: "rcfd-journal", version: 1, entries, case_hash, source, file}` (create + accepted
  settings changes). `source` is `{kind: "path" | "toml" | "settings" | "empty", path, hash}`; `path` and `hash` are null
  unless the session was made from a case file. The create entry of such a session also records `source.resolved` (the
  absolute path the service read) and `source.hash` (`fnv64:` of the file's bytes). `file` is the session's journal file,
  null unless the service was started with `--journal-dir` (ADR 0735). `session.list` gives the same `source` per session
- `rcfd serve --journal-dir <dir>` (sandboxed; ADR 0735): the service keeps one file per session,
  `<dir>/<session>-<created yyyymmddThhmmss UTC>.journal.json`, holding the `journal.get` reply, replaced by
  write-then-rename at `session.create` and after every accepted `settings.set` and `settings.remove`.
  `rcfd run --journal <file>` runs it. Only such a service has `journal_dir` in `service.info` and `journal.save {path}`
  (sandboxed; writes the document once) at the end of `methods`. Without the flag nothing is written
- `journal.replay {journal}`: builds a new session and reports `matches` against the recorded hash
- `workflow.create {template?|workflow?, name?}`, `workflow.list`, `workflow.get`, `workflow.run {task?, with_prerequisites?, max_steps?}`, `workflow.insert {task, after?}`, `workflow.delete {id}`, `workflow.save {path}`, `workflow.load {path}`: task-based workflow over the session (F-120; see `docs/run-control.md`). `workflow.run` blocks until the planned tasks ran or one failed and returns `{ok, ran: [{id, ok, message, result}], workflow}`
- `run.check {session | path}`: check-only launch (`{ok, exit_code, event}`; exit code 0, 3 invalid, 4 bad mesh). `run.headless {max_steps?, max_elapsed_s?, stop_file?, continue_from?, interpolate_case?, interpolate_checkpoint?, interpolate_mode?, checkpoint?, checkpoint_every?, status_path?, status_every?, out_dir?}`: runs the session under the run-control driver and returns `{outcome, ok, events, status}`. `status.read {path}`: summarises an `rcfd-status` JSON-lines file (F-121). All paths are sandboxed; step and time limits of the service apply
- `events.poll {after, timeout_ms?, session?, limit?}`: long-poll; returns `{events, next}`.
  Event kinds: `created initialized started iteration paused resumed stopped
  chunk_done finished error setting_changed closed workflow_created workflow_task`. Pass `next` as the next `after`.

The `design.*` methods (ADR 0067, `docs/design-loop.md`, `docs/mcp-tools.md`) are listed below. Study state lives in the study
directory (`study.json`, `evaluations.jsonl`), so the methods are stateless. Every path is sandboxed (1004); the number of case runs
one call may start is bounded by `max_design_evaluations` (default 1000).

- `design.create_study {dir, base | session, parameters, conditions?, objectives, constraints?, method, workers?, chain?, max_steps?, overwrite?}`
- `design.create_variant {path, base | dir, params?, condition?, overrides?, overwrite?}`
- `design.run_map {out_dir, base | dir, params?, condition?, overrides?, axes | points, serpentine?, on_failure?, retry_cold?, cold?, max_steps?}`
- `design.run_study {dir, max_evaluations?}`
- `design.evaluate {dir, params}`
- `design.record {dir, params, metrics | conditions, ok?, note?}`
- `design.get_metrics {dir, index | params | map_dir}`
- `design.compare {dir, indices | candidates}`
- `design.propose {dir}`
- `design.list_study {dir}`

`design.run_map`, `design.run_study` and `design.evaluate` add `rules` to their result when a rule of `rcfd check` fired in a case the call
ran (`docs/design-loop.md`, ADR 1407).

The design ledger (ADR 0121):

- `design.ledger_append {ledger, params, metrics, evaluator, evaluator_version, verdict, fidelity, study?, variant?, kind?, reason?, solver_version?, geometry_hash?, settings?, wall_s?, seed?, provenance?}`
- `design.ledger_query {ledger, kind?, verdict?, study?, evaluator?, fidelity?, offset?, limit?, pareto?, best?, history?}`
- `design.ledger_export {ledger, out, format?, filters?}`
- `design.ledger_rerun_check {ledger, index, metrics, verdict?, rtol?, atol?}`

## Co-simulation methods (version 1.1, `rcfd-cosim/1`)

The calls of the [co-simulation protocol](cosimulation-protocol.md) for a participant that the embedding program hosts in
the service (`Service::host_fluid`, `Service::host_structure`), or that `rcfd serve --cosim <case>` builds from the case's
`[cosim]` table (a fluid participant, ADR 0380). Without it `rcfd serve` hosts none, and every one of them but `cosim.list`
answers 1006. The wire format, the lease and what a dropped connection means are specified in
[cosimulation-protocol.md](cosimulation-protocol.md#over-the-solver-service-rcfd-cosim1).

- `cosim.list`: `{protocol, participants: [{participant, kind, name}]}`
- `cosim.open {participant}`: `{protocol, lease, kind, name, time}`; supersedes every earlier lease of the participant
- `cosim.describe {participant, lease}`: a structure `{kind, name, nodes}` and `elements` when it gives some (ADR 0380), a
  fluid `{kind, name, points, faces}`
- `cosim.time {participant, lease}`, `cosim.checkpoint {participant, lease}`, `cosim.restore {participant, lease}`: `{time}`
- `cosim.forces {participant, lease}` (a fluid): `{forces, time}`
- `cosim.advance {participant, lease, dt, forces}` (a structure): `{displacements, time}`;
  `cosim.advance {participant, lease, dt, displacements}` (a fluid): `{forces, time}`

A call with a lease that is not the current one, and `cosim.forces` to a structure, answer 1002.

## Bulk data methods (version 1.2, `rcfd-data/1`, opt-in)

JSON carries a field of a million cells badly. These methods read a run's time-series field store (`store.rts`,
ADR 0124) and hand the values over a second TCP connection as raw little-endian bytes. `path` is the folder that holds
`store.rts` (sandboxed like every path).

- `data.info`: `{protocol, port, unix_ns}`: the port of the data connection and the service's clock (nanoseconds since
  the Unix epoch)
- `data.open {path}`: `{protocol, n_cells, n_points, mesh_hash, snapshots: [{step, time}], fields: [{name, unit,
  location, n, precision, codec}], time_unit, length_unit}` (the fields of the first snapshot; `time_unit` is `"s"`,
  ADR 0734 P2, and `length_unit` is `"m"`, the unit of the stored mesh's coordinates, ADR 0738 P5)
- `data.field {path, snapshot, field}`: one field of one snapshot as `f32` (a field stored as `f64` is rounded to the
  nearest single): `{ticket, sections: [{name: "values", dtype: "f32", count, bytes}]}`
- `data.surface {path}`: the boundary faces of the stored mesh cut into triangles (a fan per face):
  `{ticket, sections}` with `points` (`f32`, three per point), `triangles` (`u32`, three corners each) and `cells`
  (`u32`, the owner cell of each triangle)

The bytes are prepared at the call and wait under the ticket; at most 8 tickets wait, the oldest is dropped. The client
keeps one connection to `port` on the service's host, writes the ticket as 8 bytes little-endian and reads, for each
section in order, the byte length as `u64` little-endian and then the values, little-endian. A ticket is used once. An
unknown ticket is answered with the length 2^64 - 1 and the connection is closed. A store that cannot be read answers
-32602, a path outside the sandbox 1004.

## UI metadata and help (`rcfd-ui/1`, opt-in with `rcfd serve --ui`)

ADR 0730. Without `--ui` nothing below exists and every reply is as before, byte for byte. With it, `service.info` adds
`ui: "rcfd-ui/1"` and lists `help.glossary`, `help.errors` and `mesh.preview` after the others; `protocol_version`
stays 1.1.

- `settings.schema {ui: true}`: the case schema with the UI metadata of `crates/rcfd-api/src/schema_ui.toml` on its
  nodes, and `x-rcfd-ui` on the root. A node may carry `x-rcfd-label` (a short name), `x-rcfd-help` (one line, at most
  160 characters; `x-rcfd-help-from: "docs" | "schema"` when it is the first sentence of the docs page or of the
  description rather than written for the key), `x-rcfd-advanced: true` (one step away in a learner-first layout),
  `x-rcfd-unit`, `x-rcfd-see` (`page.md#heading`) and `x-rcfd-recommended {minimum, maximum, source}` (a usual range,
  advice only, always with its published source; the hard `minimum` and `maximum` still decide what is valid).
  `ui: false`, `ui: null` or no `ui` give the plain schema; a `ui` that is not a boolean answers -32602.
- `help.glossary`: `{source: "docs/glossary.md", terms: [{term, meaning, page}]}`, every row of the glossary.
- `help.errors`: `{errors: [{surface, code, name, meaning, recovery}]}`, every error and exit code of the engine with one
  line on what to do next. `surface` is `service`, `workspace`, `mcp` (one JSON-RPC number space), `cli_exit`,
  `runner_exit`, `mcp_exit` or `mcp_hook_exit`.

Both help methods take no parameters (`{}` or none). `rcfd schema --ui`, `rcfd help glossary` and `rcfd help errors`
print the same on the command line.

### `mesh.preview` (F-836, ADR 0732)

`mesh.preview {session, dir, adapt?, force?}` builds the mesh the session's case runs on, without solving, and writes
it as a field store with no snapshot (`store.rts`, the mesh frame only) at `<dir>/<mesh_hash>/`, by a temporary folder
beside it and a rename. A folder of that name that already holds a store of the same mesh is used again (`reused:
true`). The case is read from the session, so changes not saved are previewed.

- `adapt`: `"base"` (default) or `"final"`. For a case with `[mesh.adapt]`, `base` is the mesh the run starts on
  (`adapt.pending: true`: its first step changes it) and `final` runs the run's adaptive loop (`cycles + 1` solves) for
  the mesh it solves on after that step. Without the table both give the one mesh and `adapt` is null.
- `force`: a generator mesh whose `mesh.n*` counts give more than 2 000 000 cells is refused (1004) before it is built
  unless `force: true`. Any built mesh over the service's `max_cells` is refused (1004) before anything is written.
- Reply: `{path, mesh_hash, cells, faces, points, patches: [{name, kind, faces}], bounds: {min, max}, two_d, adapt:
  null | {pending, cycles, solves}, reused}`. `mesh_hash` is `Mesh::content_hash` as 16 hexadecimal digits, the hash
  the store records; `two_d` is true when the mesh has an `Empty` patch.
- Errors: 1001 unknown session; 1003 the mesh cannot be built (`data.diagnostics`, as `mesh.check`); 1004 `dir` outside
  the sandbox, the estimate or `max_cells`; -32602 a missing `session` or `dir`, a bad `adapt` or `force`, or an
  unknown parameter; -32000 the store cannot be written (nothing is left behind).

`rcfd call mesh.preview '{"session": "s1", "dir": ".rcfd/previews"}'` reaches it from a script. There is no MCP tool
(ADR 0732 Q6).

ADR 0737 adds three methods to the same switch, listed after the help methods and `mesh.preview` (`crate::ui::UI_METHODS`). Each takes an
object with the members named; any other member is -32602.

- `case.facts {session, run_time?}`: what the time step of the session's case (its unsaved changes included) depends
  on, without running it: `kind` (`transient`, `steady` with `max_iterations`, `other` with `why`), `algorithm`, `dt`,
  `dt_in_text` and `end_time`, `end_in_text` (for a session: the value differs from the schema default), `own_control`,
  `write_times_last`, `cells`, `two_d`, `bounds`, `h_min` and `h_max` (cell volume over its largest face, `empty` faces
  left out; `h_unit: "m"`), `u0` and `u0_from` (the fastest speed at the start; `u0_unit: "m/s"`), `correctors`, and
  `run_time`: the plan of a run with `run_time` `{simulate_s, courant, max_dt, mode: adaptive | fixed | case,
  adaptive_correctors}` (default: the automatic step at Courant 0.5, adaptive correctors), its `entries` (`rcfd run
  --set`), `dt0`, `steps_estimate`, `courant_estimate`, `wall_s_estimate`, `correctors` and `warning` (above an estimated
  Courant number of 2, with the fix), or `{refused}`; `memory`: the runner's estimate with its default budgets
  (`budgets: "runner_defaults"`). 1003 when the case does not build, 1004 over `max_cells`. The rule is ADR 0153's and
  0158's, with their constants (`rcfd_api::facts`).
- `mesh.refine {session, factor, apply?}`: Refine x2 of a generator mesh: `edits` [{`path`, `before`, `after`}] (every
  count of the generator doubled; a second block's `_right` count of 0 is left), `cells`, `cells_after`, `two_d`,
  `memory_after`, `over_limit`, `applied`. `factor` is 2 only (-32602 otherwise); 1009 with the reason for a mesh file;
  1004 with the reason for a generator counted by other settings (`axial_fan_sector`) and a count over its schema maximum;
  nothing set. With
  `apply: true` each edit is a `settings.set` of the session with its `base_value` (unsaved changes in its journal); a count
  changed by another writer in between is 1007 (ADR 0736) and the counts already set are put back, so nothing is set.
- `case.save {session, path, base_hash, form?}`: write the session's case to one file outside a project (`.toml` or
  `.json` by the extension), only if the file still has `base_hash` (`fnv64:`; null: no file there yet), by
  write-then-rename under an exclusive `<file>.rcfd-lock` beside it. `form: "lines"` keeps the file's comments and layout
  where it can (else the whole case, `whole`, the default). Reply `{path, old_hash, new_hash, form}`. 1008 with
  `data.current_hash` when the file changed; 1004 outside the sandbox, or inside a project (`data.use: "edit_case"`);
  1002 while another writer holds the lock; -32000 when the write failed (nothing replaced).

## Where to go next

- [MCP tools](mcp-tools.md): which tool calls which method, and the access class of each.
- [Case schema](case-schema.md): the dotted settings paths that the settings methods take.
- [Run control](run-control.md): the headless run, exit codes and workflows behind the run and workflow methods.
- [Co-simulation protocol](cosimulation-protocol.md): the participant calls that the `cosim.*` methods carry.
