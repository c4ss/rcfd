# Parametric studies (F-095, ADR 0034)

`rcfd study <case>` runs one simulation per design point of the `study` section (`docs/case-schema.md`) and writes a result table.

This page is the reference for the study command: how sweeps are defined and ordered, the command-line flags, the result table
and its columns, failure isolation, resume and exit codes. It is for people who run one case over a range of settings and collect
the reports in a table. Some study features are not delivered yet; they are listed at the end. For the keys of the study section
see the [case schema](case-schema.md); for operating maps, design studies and optimisation, see the [design loop](design-loop.md).

```toml
[reports.q]
type = "heat_flow"
patch = "xmin"
[study]
outputs = ["q"]
[study.parameters.k]
path = "physics.conductivity"
values = [1.0, 2.0]
[study.parameters.dt]
path = "boundaries.xmin.temperature_value"
kind = "linspace"
start = 310
stop = 350
count = 3
```

```text
rcfd study <case> [--out dir] [--parallel n] [--resume] [--max-new-points n] [--no-fields] [--list] [--json] [--set path=json]...
```

* Sweeps: `list` (numbers, strings or JSON texts such as vectors), `linspace` (`count` values, the last exactly `stop`), `logspace`
  (geometric between `start` and `stop`, both > 0). A design point is the base case plus the overrides applied with the same
  mechanism as `rcfd run --set`, so a point is bit-identical to `rcfd run --set ...` of the same values (tested).
* Order: parameters sorted by name; `grid` is row-major with the first name slowest; `zip` walks together. The point index is the
  only ordering key.
* Outputs in `--out` (default `study`): `table.csv`, `table.json` (written after every completed point, atomically), and per point
  `points/pNNNN/` with the usual result files. The table contains no wall-clock times or thread numbers: it is byte-identical for
  any `--parallel` (tested, 1 against 3).
* Columns: `point`, the parameters, `status` (`ok` only for exit code 0), `exit_code`, `state`, `iterations`, the chosen reports,
  `message`. A row whose `message` says that a turbulence quantity "has run away" holds no solution ([run control](run-control.md), ADR 1534):
  it is failed with exit code 6, or `ok` if the base case has `turbulence.stop_on_runaway = false`. JSON rows also carry the point `fingerprint` (FNV-1a of the resolved settings without the `study` section).
* Failure isolation: a point that cannot be built, fails the mesh check or a setup rule, diverges, stops at its iteration cap or
  panics gives a failed row (reports of a run that did execute are still recorded) and the other points run. The study exits
  with the code of the lowest-index failed point (1, 3, 4, 5, 6 of `docs/run-control.md`), 0 when all points are ok, 3 for static
  sweep errors (nothing is written), 2 for usage errors.
* Resume: `--resume` keeps the `ok` rows of an existing table whose fingerprint and parameter values equal the planned point and
  runs the rest (failed points are retried). `--max-new-points n` stops after n new points (state `partial`, exit 0) for chunked
  runs. An update that changes a numerical default makes every row run again. A resumed study ends with a table byte-identical to a fresh one (tested).
* `--list` prints the design points without running; `--json` ends with one summary object (`points`, `run`, `skipped`,
  `failed`, `state`, `exit_code`, `table`, `rules`).
* Setup rules: the diagnostics that `rcfd check` shows for the points run in this launch, each once. The plain output lists them on
  standard error before the summary (not with `--quiet`), with `(points 1, 2)` when a diagnostic does not apply to every point. In
  the field `rules` of `--json` such an entry has the key `points`, and `message_of` names the point its text is taken from when the
  texts of the points differ. The tables do not hold them, and points that `--resume` takes from the table are not evaluated again.

## Build parameters (F-1101, ADR 1355)

For a case on a mesh that `build_mesh` wrote, `path = "recipe:<mesh>.<param>"` sweeps the build parameter `<param>` of its recipe. `<mesh>` is
the mesh file's name without folder and extension.

```toml
[mesh]
source = "file"
file = "../meshes/cavity.rcfdmesh"
[study.parameters.nx]
path = "recipe:cavity.nx"
values = [16, 32, 64]
```

* The case lies in a project folder and its mesh in the project's `meshes` folder. Each point's mesh is built by `build_mesh` as
  `meshes/cavity_v<hash>.rcfdmesh`, with its recipe and a journal line, and the point runs on that file. The hash is that of the family and all
  its parameters, so points that differ in other settings only share a file. The base mesh stays as it is.
* A point whose mesh is not built is a failed row (exit code 3) whose message names the mesh file, the parameters and the reason; it is not run
  on another mesh. A file that is already there is used only if it equals its recipe and its recipe is the point's; otherwise the point fails and
  the file is left alone.
* A wrong mesh name or parameter is a static error; nothing is written. `mesh.file` and `mesh.source` cannot be swept beside a build parameter.
* The meshes stay after the study, and `--resume` uses them again.
* The design loop takes the same path as a parameter target: [build parameters](design-loop.md#build-parameters-f-1292-adr-1371).

## Measured checks

Measured checks and the deviations from the registered set-up are in the addendum of `docs/adr/0034-wave20c-study-python.md`.

## Not delivered (F-095 stays `partial`)

- service and MCP/assistant tools for studies
- sweep parameters given as named expressions (F-104)
- studies of chained runs (the chain is ignored)
- adaptive or optimising design exploration
- resuming a point that was interrupted half way
- a distributed or queueing runner
- report columns that are not report definitions (monitors, field statistics)

## Where to go next

- [Run control](run-control.md): the exit codes each point returns.
- [Python access](python.md): running a study from Python.
