# Design loop: operating maps, DOE, optimisation and the assistant tools

This page explains how rcfd runs a case over many operating points or design candidates without hand work, what each part
guarantees (determinism, resume, failure handling) and what was measured. It also describes the study and map file formats. It
is for users and assistant integrators who plan a parameter study or an optimisation. For a step-by-step walk-through with the
assistant tools read the tutorial [tutorials/mcp-design-loop.md](tutorials/mcp-design-loop.md); for the tool list and the order
of calls see [mcp-tools.md](mcp-tools.md).

Wave 32C (ADR 0067) builds the infrastructure that lets a person or the assistant iterate on a design (the fan of
`docs/milestone-fan.md`) without hand work: run a case over a range of operating points, sample or optimise design parameters,
keep every evaluation in a resumable store and ask "what next". The real fan is not part of this wave; everything below is
exercised on small laminar cases and on analytic surrogates. The [glossary](glossary.md) defines wave and ADR.

## Not delivered

* the real-fan study of F-260 (a multi-objective study on the FAN-01 passage; ADR 0222 question 1)
* Halton sequences
* adjoint gradients for turbulent, transient or energy runs
* adjoint gradients through studies, the service or MCP tools
* RBF morphing
* surrogate models other than the Gaussian process of ADR 0621 (library only, below); its study method and MCP tool
* warm start for transient runs, the coupled solver and turbulence models other than k-epsilon and k-omega SST (they run
  cold); the warm start of energy and k-epsilon / k-omega SST runs exists in the library only (below)
* any use with the real fan (the fan case belongs to the other wave 32 work and the milestone itself)
* MCP tools for the fan objective, the surrogate, the fidelity driver and the hypothesis record (all library only; F-702)

## Operating maps

An operating map is a list of points. A point is a set of settings-tree overrides `(dotted path, JSON value)` with a label.
Points come from axes (a grid, first axis slowest, optionally serpentine so that successive points are neighbours) or from an
explicit list.

```text
rcfd map cavity.toml --axis boundaries.inlet.velocity_value=[0.5,0,0],[0.6,0,0] --out map
rcfd map duct.toml --axis physics.nu=0.02:0.01:5 --axis solver.alpha_u=0.6,0.8 --serpentine --out map
```

An axis is `path=v1,v2,...` with numbers, strings or JSON values, or `path=start:stop:count` for a linear range with exact end
points. Use `--set path=value` for fixed overrides.

Options:

* `--cold` never restarts from the previous point.
* `--stop-on-failure` ends after the first failed point.
* `--no-retry` disables the cold retry.
* `--max-steps n` caps one run.
* `--warm-start extended` restarts each point from the previous one with the extended warm start (ADR 0209 D4: velocity,
  pressure, the temperature and the k-epsilon or k-omega SST fields, steady SIMPLE and SIMPLEC only; ADR 0235 B). The default,
  `--warm-start flow`, carries velocity and pressure only and runs a case with energy or turbulence cold.
* `--json` prints the table and the field `rules`.

The setup rules that `rcfd check` shows for the points are listed once each, on standard error (not with `--quiet`) or in `rules`, with
the points when a diagnostic does not apply to every point, in the form of [a study](studies.md). `map.json` and `map.csv` do not hold them.

The exit code is 0 when all points converged, 5 otherwise, 2 for usage errors and 3 for an invalid axis path or value.

Each point restarts from the previous converged solution: rcfd writes the velocity and pressure of that run into the freshly
built simulation of the next point (`Simulation::seed_fields`, iteration counter 0). This is available for the steady SIMPLE and
SIMPLEC algorithms without energy or turbulence fields; every other set-up runs cold and says so in the `message` column (`cold start:
...`), `restart = cold`. A point that fails when started warm is repeated once cold (`retry_cold`, default on); the row then says
`restart = cold_retry`, counts the iterations of both attempts and keeps the first failure in `message`. After a failed point the
next one starts cold from the base case because the failed state is not a usable guess (`on_failure = continue`, default).

**Extended warm start (library only, ADR 0209).** `design::case_eval::ExtendedMapEvaluator` (an operating map) and
`CaseEvaluator::warm = WarmStart::Extended` (chained conditions of a study) also carry the temperature of the energy equation
and the fields of the k-epsilon and k-omega SST models (k, epsilon or omega, and the eddy viscosity), through
`Simulation::warm_state` and `Simulation::seed_state`. It is for steady SIMPLE and SIMPLEC runs; a case with scalars,
chemistry, conjugate heat transfer, radiation, an electric potential, phase change, two-way particle coupling, a mixing plane or a
dynamic mesh, another turbulence model, or a state that does not fit (another mesh, another model, a temperature for a case
without energy) runs cold with the reason in the message. `rcfd map`, the study definition and the MCP tools still use the
velocity-and-pressure warm start; wiring the extended one in is an open question of ADR 0209 (question 7). Measured (ADR 0209 W1
to W3): warm points agree with cold runs of the same points to 6.9e-9 relative on a heated channel (energy), 3.1e-11 on the
k-epsilon channel and 2.6e-11 on the k-omega SST channel (limit 1e-4); the heated channel needed 141 iterations warm against
181 cold for two points.

Per point the table holds:

* `point`
* `label`
* one column per overridden path
* `status` (`converged`, `not_converged`, `diverged`, `failed`)
* `restart` (`warm`, `cold`, `cold_retry`)
* `exit_code`
* `state` (run-control state)
* `iterations`
* one column per report of the case (all reports that evaluate to a finite number, sorted by name)
* `message`; if it says that a turbulence quantity "has run away", the numbers of that point are not a solution
  ([run control](run-control.md), ADR 1534). Its status is `diverged`, in a map and for a candidate of a study, or `converged` if the
  base case has `turbulence.stop_on_runaway = false`

The table goes to the files `map.csv` and `map.json`, rewritten atomically after every point. They contain no wall-clock times,
so two runs of the same map are byte-identical. Numbers are printed with the shortest text that parses back to the same bits.

Measured on a laminar channel (ADR 0067 M3, 40 x 10 cells, SIMPLEC, inlet velocity 0.5 to 1.2 m/s in eight steps, nu 0.05,
tolerances 1e-6): the warm chain needed 577 iterations against 746 for eight cold starts (ratio 0.773, limit 0.85). The pressure
drop of each point agrees between the chains to 2e-8 relative (limit 5e-4).

## Studies: DOE and optimisation

A study directory holds `study.json` (the definition) and `evaluations.jsonl` (the store). The tool `design_create_study` (or the
service method `design.create_study`) creates it:

```json
{
  "name": "contraction",
  "base": "cases/contraction.toml",
  "parameters": [
    {"name": "angle", "lo": 0, "hi": 12, "init": 6, "path": "mesh.ramp_angle"},
    {"name": "start", "lo": 0.5, "hi": 3.0, "init": 0.5, "targets": [{"path": "mesh.ramp_start", "scale": 1, "offset": 0}]}
  ],
  "conditions": [{"label": "design", "set": {"boundaries.xmin.velocity_value": [1, 0, 0]}}],
  "objectives": [{"metric": "dp", "sense": "min", "weight": 1, "robust": "mean"}],
  "constraints": [{"metric": "ux_out", "cmp": ">=", "limit": 1.3, "scale": 1.3}],
  "method": {"type": "nelder_mead", "budget": 80, "restarts": 1, "seed": 1},
  "workers": 1
}
```

* Parameters are named, continuous, with bounds and an optional initial value; the value written to each target is
  `scale * x + offset`. A library user can also pass a generator hook (`CaseEvaluator::hook`, a closure from the base case and
  the parameter vector to a case) for geometry that is not one settings path; the tool layer uses paths only.
* Operating conditions are override sets applied to every candidate; the conditions of one candidate run in order and, with
  `chain` (default true), each starts from the previous converged one.
* Metrics are the reports of the case. An objective combines its metric over the conditions with a robust mode: `mean`, `worst`
  (largest minimised value), `mean_plus_k_sigma` (population sigma) or `weighted` (weights summing to 1). The objectives are then
  combined with their weights into the scalar the optimisers minimise.
* A constraint must hold at every condition; its violation is the excess divided by `scale`. Feasible beats infeasible, two
  infeasible candidates compare by total violation, two feasible ones by the objective (Deb's rules).
* A failed or unconverged evaluation is the worst possible value and is stored.
* Methods: `factorial` (`levels` per parameter), `lhs` (Latin hypercube, `n`, `seed`), `sobol` (`n`, up to 10 parameters),
  `nelder_mead` (`budget`, `restarts`, `seed`, and the optional `initial_simplex` and `coefficients` below),
  `differential_evolution` (`budget`, `pop` default `max(10 d, 20)`, `seed`), `nsga2` (`budget` and `pop` required, `pop` even
  and at least 4, `seed`, and the optional `crossover`, `"sbx"` or `"exchange"`; see Multi-objective), `cma_es` (`budget`
  required, `pop` default `4 + floor(3 ln d)`, `sigma0` default 0.3, `restarts` default 0, `seed`; see CMA-ES below).
* Nelder-Mead options (ADR 0209, both opt-in; without them the method is unchanged): `initial_simplex = "start"` builds the first
  simplex as MATLAB's `fminsearch` does, `x0 + 0.05 x0_i e_i` (`0.00025 e_i` when `x0_i = 0`), instead of 5 % of each range
  (`"range"`, the default); `coefficients = "adaptive"` uses the dimension-dependent coefficients of Gao and Han (2012): expansion
  `1 + 2/d`, contraction `0.75 - 1/(2d)`, shrink `1 - 1/d` (`"standard"`: 2, 1/2, 1/2). In two dimensions the adaptive
  coefficients equal the standard ones. `adaptive` needs at least two parameters. The `start` rule scales with the start values,
  so keep `range` when a parameter starts at or near zero compared with its range. The Joe-Kuo direction numbers of the Sobol sampler were typed from memory and are verified only by the net
  properties (every power-of-two prefix is stratified, the first two dimensions form a (0, m, 2)-net), not against the published table.
* Everything is deterministic: the same definition and seed give bit-identical histories, for any `workers` value (a worker limit is
  a hard cap on simultaneous evaluations; results are written back by index).

The store has one header line and one record per evaluated candidate (`index` in request order, `key` = exact bit pattern of the
parameters, `params`, `source` (`evaluated` or `recorded`), the result of each condition with status, iterations and metrics,
`message`). A re-run of the same study finds every earlier candidate in the store and continues where it stopped, so a killed run
resumes and ends identical to an uninterrupted one. A truncated last line is dropped and that one evaluation is repeated; a
kill inside the very first write (an empty file or a torn header) leaves an empty file, which gets the header on the next write
(ADR 0644). A store
belongs to a signature (base case fingerprint, parameters with targets, conditions, chaining, step cap; with a build parameter also
the base mesh's recipe): another definition refuses to open it.

### Limits on the shape (F-1572, ADR 1758)

A constraint may be a value of the shape. It is measured on the surface of the candidate's mesh before any run, in m, m^2 and m^3:

```json
"constraints": [
  {"metric": "shape:size_y", "cmp": "<=", "limit": 0.04},
  {"metric": "shape:least_thickness", "cmp": ">=", "limit": 0.002},
  {"metric": "shape:distance:inlet:outlet", "cmp": ">=", "limit": 0.1}
]
```

* **Values:** `size_x`, `size_y`, `size_z`, `area`, `volume`, `least_thickness` and `greatest_thickness`, as [the shape report](shape-report.md)
  defines them. `shape:<region>:<value>` is that of one patch (without `volume`), `shape:distance:<a>:<b>` the least distance of two. For a
  flow mesh a thickness is the width of the passage.
* **A shape that breaks a limit gets no run.** Its record has the status `shape_limit`, the measured values and a message with value and limit.
  It is never the best record. The search still learns how far it is from the limit and comes back.
* A value of the shape cannot be an objective. Another limit on the shape makes another study, since it decides which candidates have a run.
* Give `scale` when the limit is small: without it the violation is divided by at least 1, whatever the unit.

### Build parameters (F-1292, ADR 1371)

For a base case on a mesh that `build_mesh` wrote, a target may be a build parameter of that mesh, `recipe:<mesh>.<param>`, where
`<mesh>` is the mesh file's name without folder and extension. The blade angle and the chord of a fan passage are such parameters:

```json
"parameters": [
  {"name": "hub_stagger", "lo": 32, "hi": 38, "path": "recipe:passage.hub_stagger"},
  {"name": "tip_chord", "lo": 0.065, "hi": 0.075, "path": "recipe:passage.tip_chord"}
]
```

* It needs a project (`rcfd-mcp --project`), with the base mesh in the project's `meshes` folder. A server without a project refuses to
  run the study.
* Each candidate has a mesh of its own, `meshes/<mesh>_v<hash>.rcfdmesh`, built by `build_mesh` with its recipe and a journal line. The hash
  is that of the family and all parameters, so candidates or conditions that differ in other settings share a file. The candidate's case names
  the file (`mesh.file`), and so do the `--set` entries of its runs. An operating map and a variant of such a study get their mesh the same way;
  a variant must lie in the folder of the base case.
* The mesh is built and checked before the candidate runs. If it does not build, fails the mesh checks, or a file that is not that mesh has its
  name, the candidate is a failed evaluation: the message has the file, each `recipe:` target with its value and the reason, nothing is run, and
  it is never the best record or on the front. An integer parameter (`nx`, `n_blades`) takes whole numbers only, so give it a method that asks
  for them (`factorial`), or expect failed candidates.
* A bad mesh name or parameter, or a target or condition that sets `mesh.file` as well, is refused when the study is created.
* The record of a candidate has the key `mesh`: `file`, `recipe` (`family`, and `params` with `value` and `default` for each), `content_hash`,
  `cells` and `bytes`. In a [ledger](#design-ledger-adr-0121) each entry has the content hash as `geometry_hash` and the rest as `settings.mesh`.
* To build a design again from its record or entry: call `build_mesh` with the `family` and the parameters whose `default` is false, under a
  name of your choice, and compare the `content_hash` of the reply. If a default of the program has changed since, the hashes differ; then give all
  the parameters.
* The store belongs to the base mesh's recipe too: another base mesh under the same name is another study.

**Disk space.** Every distinct candidate leaves its mesh file and a small `.recipe.json`; nothing is removed by the program. The sum of `bytes` over
the records says how much it is; the results of the runs (`runs/<id>/output`) come on top and have the size of a run on any mesh.

* You may delete `meshes/<mesh>_v*.rcfdmesh`, each together with its `.recipe.json`, once no run of the study is queued or running and no case
  file names it. The store and the ledger do not need the files: a study that is called again reads its records, and a mesh is built again, with
  the same name and bytes, when its candidate is evaluated, mapped or made a variant.
* Keep the base mesh `meshes/<mesh>.rcfdmesh`: without it the study does not load. Keep the mesh of a run that you want to run again from its
  own record.
* Do not delete the store (`evaluations.jsonl`) to save space: it is small and it is the only place that says which mesh belongs to which result,
  unless you keep a ledger.

### The numbers of a Gmsh script (F-1572, ADR 1758)

A base mesh from a Gmsh script has the script's numbers as build parameters, so a study varies them in the same way:

```json
"parameters": [{"name": "s", "lo": 0.7, "hi": 1.6, "init": 1.4, "path": "recipe:duct.s"}],
"constraints": [{"metric": "shape:size_y", "cmp": "<=", "limit": 0.04, "scale": 0.04}]
```

* Give each number that is to vary when you build the base mesh; the recipe holds only those.
* The script must lie in a folder that you allow with `RCFD_GMSH_SCRIPTS`. **A Gmsh script can start any program**: read
  [the section on scripts](meshing.md#a-gmsh-script-with-numbers-f-1572-adr-1758) first.
* A shape for which Gmsh reports an error is a failed candidate with Gmsh's message. It has no run, and the study goes on.
* A changed script is another study. Build the base mesh again and make a new study.

### Propose and record (ask/tell)

The tool `design_propose` replays the deterministic method against the store with an evaluator that stops at the first missing
candidate, and returns the missing points of the current batch. No optimiser state is stored, and the call has no side effects.

The assistant (or a script) then has two routes. It evaluates the candidates itself, for example by running the variant case
through the ordinary run tools, and hands the metrics back with `design_record`. Or it lets rcfd do the work with
`design_evaluate` (one candidate) or `design_run_study` (the method up to `max_evaluations` new evaluations, bounded by the
service limit `max_design_evaluations`, default 1000 per call). The value `complete: true` means the method has nothing left to ask.

Measured (ADR 0067):

* Rosenbrock from 20 seeded starts, up to 3 restarts, 800 evaluations: 20 of 20 reach `f` below 1e-18 (limit 18 of 20 at 1e-6).
* Rastrigin d = 4 with differential evolution, population 40, 20000 evaluations: 20 of 20 reach `f = 0` (limit 12 of 20).
* The Sobol sequence has an L2-star discrepancy of 0.0051 against a seeded random mean of 0.0131 for 256 points in d = 4 (ratio
  0.39, limit 0.5).
* In the tool loop on Rosenbrock the Nelder-Mead best after 120 recorded candidates is 3.1e-3 (the registered check T3 asked for
  1e-3: a known miss, the run reaches 3.4e-19 after 347 candidates). With `initial_simplex = "start"` and `coefficients =
  "adaptive"` the same loop reaches 3.7e-4 after 120 candidates (ADR 0209 N1) and 5.3e-19 after 330.
* With both options, Rosenbrock from 20 seeded starts (800 evaluations) reaches f < 1e-18 on 20 of 20 seeds; the constrained
  quadratic of ADR 0067 O3 is solved on 19 of 20 seeds (seed 16 stops at f = 1.67: a known miss, ADR 0209 N3). On the sum of
  squares from (1, ..., 1) with the `start` simplex, `adaptive` needs 1543 evaluations in 10 dimensions and 3706 in 20, against
  2096 and 15 901 with `standard` (ADR 0209 N5, recorded).

End-to-end demonstration (E1): contraction channel (`wedge_2d`, 40 x 12 cells, laminar SIMPLEC, nu 0.05, inlet velocity 1), minimise
the pressure drop over the ramp angle in [0, 12] degrees and the ramp start in [0.5, 3.0] with the constraint "mean outlet velocity
at least 1.3 times the inlet velocity", Nelder-Mead from (6 degrees, 0.5), 80 evaluations plus one restart. The result: 77
evaluations, all converged, and the pressure drop falls from 9.94 to 5.07 (49 %, limit 25 %) at (4.46 degrees, 1.77) with the
outlet velocity ratio 1.30005.

### CMA-ES

The method `cma_es` (ADR 0222, `design::cmaes`) is the covariance matrix adaptation evolution strategy as N. Hansen's tutorial
states it (arXiv:1604.00772, 2023: the algorithm of its Fig. 6 with the default parameters of its Table 1, active negative
weights included). It samples a population around a mean, moves the mean towards the better samples and adapts the step size and
a full covariance matrix, so it follows curved and badly scaled valleys and, with a large population, the global structure of a
function with many local minima. It runs in the unit cube of the parameter box (each parameter scaled by its range), starting from
the parameters' `init` (all of them, else a random point) with the step size `sigma0` (default 0.3 of each range, the tutorial's
rule). Each generation is one batch of evaluations, so propose, record, resume and `workers` work as for the other methods.

* **The box.** A sample outside the box is not evaluated: it ranks below every evaluated sample, by its distance to the centre of
  the box (the tutorial's rule (62) for a box). An optimum on a bound is therefore approached from inside only.
* **Stopping.** A run stops by the tutorial's termination criteria (no effect of an axis or a coordinate, covariance condition
  above `1e14`, equal or stagnating best values, `TolFun` `1e-12`, `TolX` `1e-12 sigma0`, `TolXUp`) or by the budget.
* **Restarts.** With `restarts = R`, a run that stopped by a criterion is followed by another one with the population doubled
  (Auger and Hansen 2005), up to `R` times, all from the same start point (from a new random point when there is none). Use
  restarts for functions with many local minima; the budget counts every evaluation of every run.
* `budget` has no default: a budget on a CFD case is a cost decision.

Measured (ADR 0222): on the shifted Rastrigin function in 4 dimensions, from a start three local minima away from the optimum
in every coordinate, CMA-ES with 9 restarts reaches `f <= 1e-8` within 40 000 evaluations on 20 of 20 seeds (first after 731 to
28 727 evaluations, median about 6 000), while Nelder-Mead from the same start stops in the local minimum next to it (`f = 35.8`)
on all 40 runs, with the default and with the ADR 0209 options; without restarts CMA-ES reaches it on 3 of 20 seeds. In 10
dimensions (100 000 evaluations) 14 of 20 seeds reach it (recorded). The sphere and the ellipsoid of condition `1e6` in 10
dimensions reach `f <= 1e-10` on every seed within 2 700 and 5 400 evaluations; an optimum on a corner of the box is reached to
`3e-11` in every parameter.

### Multi-objective

Several objectives are combined into a scalar for the single-objective optimisers. The tool `design_list_study` reports the
Pareto front of all feasible stored candidates in the objective space (minimised form), as record indices in `pareto`. The
function `pareto::non_dominated_sort` gives all fronts and `crowding_distance` the usual spread measure.

The method `nsga2` (ADR 0209, `design::nsga2`) searches for that front directly: NSGA-II of Deb et al. (2002), generation by
generation (`pop` evaluations per generation, one parallel batch), with binary tournaments on rank and crowding distance,
simulated binary crossover (probability 0.9, index 20), polynomial mutation (probability 1/d, index 20), and survivors chosen
front by front from parents and children. Constraints use constrained domination (a feasible candidate beats an infeasible
one). The objective weights are not used; the study's `best` is still the best by the weighted scalar. The method's result is the
`pareto` list of `design_list_study`, over every stored candidate. Propose, record, resume and `workers` work as for the other
methods. Measured (ADR 0209): on FON (3 parameters, 10 000 evaluations, population 100) every member of the returned Pareto set
lies within 4.4e-3 of the analytic front and the front is covered with gaps below 4.8e-3 (limits 1e-2 and 5e-2, three seeds); on
ZDT1 with 30 parameters (25 000 evaluations) the set stays 0.35 to 0.54 from the front (a known miss, ADR 0209 MO1z, limit
1e-2).

The crossover (ADR 0220, opt-in). With the default `crossover = "sbx"` (or no key) each child stays next to its own parent in
every variable, so a good coordinate of one parent reaches the other's line only through selection and mutation; that is the
cause of the ZDT1 miss. `crossover = "exchange"` also exchanges the two children's values of each variable of a crossed pair with
probability 1/2. Measured (ADR 0220): on ZDT1 with 30 parameters every member of the Pareto set lies within 1.6e-3 of the front,
gaps below 1.5e-3 (three seeds, the limits above); on FON within 5.9e-3, gaps below 6.4e-3. Without the key a study writes and
replays exactly what it did before; with it, `study.json` records the key. The constants (crossover probability 0.9, indices
20, mutation probability 1/d) and the test problems were checked against Deb et al. (2002), and the SBX and mutation formulas
against Deb and Agrawal (1995, 1999), for ADR 0220. Two differences from those papers remain: they cross each variable with
probability 0.5 (rcfd crosses every variable), and they bound the distributions where rcfd clamps into the box
(`docs/reference-data.md`, ADR 0220 questions 2 and 4).

## Assistant tools

The service methods `design.*` and the MCP tools `design_*` (see `docs/mcp-tools.md`) expose the loop. Access classes: the eight
tools that write files are `write_files` and need approval under the permission model of F-091; the six that only inspect are
`read`. With `rcfd-mcp --project`, `design_run_study` and `design_evaluate` are `execute` instead, since they start runs of the
project's runner there (ADR 0196 B); they still need approval. All paths go through the sandbox (`..` and absolute paths outside
the root are error 1004 and create nothing). Names (study, condition labels, variant names) use `[A-Za-z0-9_.-]` without a leading
dot. Errors are located, for example `parameter 'angle': value 14 is outside [0, 12]`.

| MCP tool | Service method | Access | Purpose |
|---|---|---|---|
| `design_create_study` | `design.create_study` | write_files | define a study (writes `study.json`; the base case is a file or the session settings) |
| `design_create_variant` | `design.create_variant` | write_files | base case (or study with parameter values) plus overrides to a variant case file |
| `design_run_operating_map` | `design.run_map` | write_files | operating map; a repeated identical call returns the stored table |
| `design_run_study` | `design.run_study` | write_files (execute with `--project`) | run the method with the case solver, resumable |
| `design_evaluate` | `design.evaluate` | write_files (execute with `--project`) | evaluate and store one candidate (cached when present) |
| `design_record` | `design.record` | write_files | store externally computed metrics for a candidate |
| `design_get_metrics` | `design.get_metrics` | read | metrics of a stored evaluation (index or exact parameters) or of a map (`map_dir`) |
| `design_compare_variants` | `design.compare` | read | side by side metrics, exact differences to the first, ranking |
| `design_propose` | `design.propose` | read | the next candidates of the method given the store |
| `design_list_study` | `design.list_study` | read | definition, counts, best record, Pareto indices |
| `design_ledger_append` | `design.ledger_append` | write_files | append one evaluated variant to a design ledger |
| `design_ledger_query` | `design.ledger_query` | read | filter; Pareto set, best so far, parameter history |
| `design_ledger_export` | `design.ledger_export` | write_files | ledger entries to CSV or JSON |
| `design_ledger_rerun_check` | `design.ledger_rerun_check` | read | compare a re-run with a ledger entry |

Limits: `max_design_evaluations` (service configuration; `rcfd-mcp --max-design-evaluations`) bounds the number of case runs one call
may start (map points, study evaluations); `max_cells` and `max_steps_per_call` apply to every run in the server process.

A case over `max_cells` is refused before its mesh is built when its cells can be counted from the settings or from the mesh file
(ADR 1439): the condition or point fails with `mesh has N cells, limit is L`, and so does a candidate whose mesh a `recipe:` target
would build, of which no file is written. Without such a count (excluded zones, a recipe, CGNS, Exodus or CalculiX file) the mesh is
built and then counted. `rcfd-mcp --runner-max-cells N` sets the same limit for the runs that a design call queues on the project's
runner, before they are queued and only by the count; there is none by default.
`design_create_variant` refuses (1004) a variant whose mesh a `recipe:` target would build over `max_cells`; a variant that builds
no mesh is written at any size (ADR 1443).

### Rule diagnostics in the replies (ADR 1407)

`design_run_study`, `design_evaluate` and `design_run_operating_map` return what `rcfd check` says about the cases they ran, in the
field `rules`: errors, warnings and information, each once, as `{id, severity, category, path, message, fix?}`.

* `points` names the cases an entry applies to: `{index, condition}` for a study (the index of the stored evaluation and the label of
  the condition), the point index for a map. Without `points` it applies to every case the call ran. When the texts differ from
  case to case, the message is that of `message_of`.
* A reply without `rules` means that no rule fired in the cases this call ran. Stored evaluations and tables are not evaluated again,
  so a call answered from the store (`cached: true`, `evaluations_run: 0`) has no `rules`; `rcfd check` shows them for any setting.
* A case that is refused before its rules, for example for a wrong setting, has none; its record says why.
* In a project the list is that of the run's pre-launch check (`runs/<id>/check.json`). For a run without it, for example an adopted run
  of an older rcfd, `rules_incomplete` names the case with `source` and `reason`: with `run_start` its warnings are those the run
  gave at its start and information is missing; with `none` nothing is known, and a missing entry in `rules` says nothing about it.

### In a project: evaluations on the runner (ADR 0189)

With `rcfd-mcp --project`, `design_run_study` and `design_evaluate` evaluate each candidate at each operating condition as one run of
the project's runner ([ADR 0189](adr/0189-adr-0173-amendment-5-f274-registration-design-study-evaluations-on-the-runner.md)), not in
the server process. Their arguments, the study folder and the store are the same; so are the other design tools.

* A run is the base case file with one `rcfd run --set` entry per parameter target and per setting of the condition. Before the
  run is queued, the base case with those entries is checked to give the settings tree the in-process evaluator builds.
* Its `run.json` names the study folder (`study`, for example `designs/nu3`), the candidate (`variant`, for example `nu=0.015`)
  and the condition's label (`condition`). These fields appear only in the runs of a study.
* Its result is read from the run's `metrics.json`: the status by the in-process rule on the solver's `finish` event (a run the
  runner calls `finished` may still be `not_converged`), the metrics from its report values.
* `workers` candidates are in flight at once, each with all its conditions queued; the runner's `max_runs` bounds how many run.
  The runs count against the runner's budgets; as every run of the runner, they go on when the server stops and show in the
  Studio's run list (ADR 0123, ADR 0133; not checked again by F-274's tests).
* The result adds `evaluator` (`runner`), `runs` (at most 50 objects {`run`, `variant`, `condition`, `state`} of the runs this
  call made or adopted, with `continue_from` for a continued run and `adopted: true` for an adopted one), `runs_total` (the runs
  it submitted) and `runs_adopted`. A continued run whose start file lacks a state between iterations that its case reads (a file
  of an rcfd from before F-1317, or scalars) has the names in `start_lacks`, and its condition says it in its message; the
  `solver_version` that identifies a run does not tell such runs apart, so an adopted one says it too (ADR 1395).
* Every answer with values of runs, also of the tools that only read, names in `value_runs` the run behind each evaluation and what became of it
  ([ADR 1610](adr/1610-f1479-registration-evaluations-and-pages-say-what-became-of-their-runs.md)). The project keeps these links in `.rcfd/evaluation_runs.jsonl`; without its line an evaluation is `not_known`.

Chained conditions and step caps ([ADR 0200](adr/0200-f287-registration-runner-runs-that-continue-from-a-previous-run-with-a-step-cap.md)):

* With `chain` (true by default) and two or more conditions, the conditions of a candidate run one after another. A condition
  continues from the run of the condition before (`run.json` `settings.continue_from`, which the runner passes as `rcfd run
  --continue-from runs/<id>/output/restart.rcfd`) when that condition was usable and its restart file is of the steady engine,
  without a temperature field or the state of a turbulence model, written for the same mesh; otherwise it runs cold and its message says why (`cold start: ...`).
  A continued run keeps the face flux and the iteration counter of the run before, where the in-process chain rebuilds the flux
  and counts from 0, so the two agree to the solver tolerance, not bit for bit: measured on the 16 x 16 cavity, 5.6e-10
  relative on `lid_drag` (ADR 0200 C-CH, limit 1e-4). Its `iterations` count the steps of that run; because `--continue-from`
  keeps the iteration cap, it has `max_iterations` minus the restart's iteration left (said in the message when it does not
  converge).
* A study's own `max_steps` caps each run (`settings.max_steps`, passed as `rcfd run --max-steps`), at the value the in-process
  evaluator uses (at most `max_steps_per_call`).
* `design_run_operating_map` runs each point as one run (untagged), each continued from the run of the converged point before by
  the same rule; the table, its files and the cache are those of the server process.

Adopting runs ([ADR 0201](adr/0201-f288-registration-adopt-matching-runs-after-an-mcp-server-restart.md)): a server stopped during
a study leaves its runs in the runner and no record of them in the store. Before a study's run is submitted, the call looks for a
run of the project with the same `study`, `variant`, `condition`, `case`, case bytes (`case_snapshot_hash`), `settings.set`,
`settings.continue_from`, `settings.max_steps` and `solver_version`, made under the present numerical defaults (`settings.numeric_defaults`: an
update that changes a default can give the same case another result) and, where the run changes to other meshes, with the same contents of all its mesh files
(`settings.later_meshes`); one that is not `failed` or `cancelled` is adopted (the newest
`finished` one, else the newest of the others), waited for or read from its `metrics.json`. A resumed study so makes no second run
for a candidate that has one, and its records equal those of a study that was not interrupted. Operating maps adopt nothing (an
identical map call returns its stored table).

A study or map whose base case is outside the project is evaluated in the server process, as before, with `evaluator: process`
and the reason in `evaluator_note`. The server's `max_cells` and `max_steps_per_call` do not bound runs on the runner
(`--runner-max-cells` does, when given), as they do not bound `start_run`, except that a study's own step cap is bounded by `max_steps_per_call` as in process.

Measured (ADR 0189 C4, the 32 x 32 lid-driven cavity at three viscosities): the runner's records equal the in-process ones bit for
bit (largest relative difference of a metric 0, the same iteration counts). One evaluation took 0.64 s on the runner and 0.23 s in
the server process, so about 0.4 s more per run; the time was not broken down.

## Divergence guard (PIMPLE and PISO)

An automated loop must not hang on a diverged candidate. The transient solver now stops at the first step whose state is not finite
(after the momentum predictor, on the predicted flux before each pressure solve, after each pressure corrector) or whose Courant number
is non-finite or above `solver.divergence_courant_limit` (default 1e6 when the key is 0 or unset). The run ends with state `diverged`,
exit code 6 and a located message (`PIMPLE divergence guard: <quantity> is <value> at step <n>, outer iteration <k>, <stage>, cell <i>
(x, y, z); limit <L>`). The checks only read the state, so finite runs are bit-identical to before. See ADR 0067 section 0.

## Divergence guard (steady SIMPLE, SIMPLEC, coupled)

Since ADR 0077 a steady run is also stopped when it diverges: a non-finite residual or field, a continuity that grows by 1e6 over 50 iterations,
or a speed or pressure range that runs away against its value after the first iteration (`solver.steady_divergence_guard`, `docs/case-schema.md`).
The design loop's runs go through the run-control driver, so a diverged candidate or operating point ends after the tripping
iteration with status `diverged` (a failed evaluation, `Fitness::FAILED`) and the located reason, including the kind and the last
good iteration, in the record's message. Before, a finite blow-up such as SIMPLE with alpha 1/1 ran to its iteration cap as
`not_converged`.

PISO/PIMPLE runs with one pressure corrector also make one pressure-lag estimate and report a `pressure_lag` warning when the
lagged pressure error will be amplified (`solver.pressure_lag_check`).

## Adjoint shape sensitivities and the gradient method (library only, ADR 0091)

The module `rcfd_api::design::adjoint` computes the derivative of objectives of a converged steady laminar SIMPLE/SIMPLEC solution
with respect to shape parameters. The function `rcfd_api::design::optim::projected_gradient` uses such gradients (bound-constrained
steepest descent, Armijo backtracking; trial points ask for the value only). Library API only: no case-file, study, service or MCP
entry.

* Morph: `Ffd`, a Bernstein free-form-deformation lattice over a box in the `(x, y)` plane; each parameter moves one control
  point in one direction, points outside the box stay; the mesh is rebuilt with `rcfd_mesh::motion::moved_mesh` (same topology).
* `adjoint_gradient(build, a, converged, objectives, opts)`: `build(a)` returns a solver on the morphed mesh with the case's
  conditions and settings; `converged` is the converged `SimpleState` at `a`. `shape_gradient` solves the primal from rest first.
* Formulation: fixed-point discrete adjoint with a finite-difference-assembled dense Jacobian of one SIMPLE/SIMPLEC iteration
  (`(I - G_X)^T lambda = J_X^T`, `dJ/da = J_a + lambda^T G_a`). At a converged fixed point this is the sensitivity of the discrete
  residual root, independent of the relaxation. Cost: `2 N` single iterations plus a dense LU of size `N` (state unknowns), so
  it is for small meshes only (`max_state` 4000 by default); it is independent of the number of parameters.
* Accurate for: the discrete objective of the converged discrete solution on the given mesh and settings, interior-node motion
  included; not the mesh-converged quantity. Needs inner linear solves converged to round-off (as `adjoint::Duct::settings`) and
  no face flux on the upwind or limiter switch. Refused: turbulence (`nu_face`; no frozen-turbulence approximation is made),
  body forces, the bulk-velocity driver, the pseudo-time controller and face jumps.
* Verified (ADR 0091): 2D duct, Re 20, 40 x 10 cells, three FFD parameters: the adjoint derivatives of the pressure drop and the
  wall drag match central finite differences of converged solutions to 1.1e-6 relative (registered limit 5 percent). One gradient
  (N = 2050) takes about 6 s against 0.33 s per primal solve, so it pays off only beyond roughly 9 parameters (central
  differences) on this mesh.

## Design ledger (ADR 0121)

The study store above belongs to one optimiser run. The design ledger (`design::ledger`) keeps every evaluated variant of every study,
evaluator and fidelity tier in one JSON-lines file, so the design history survives sessions:

* An entry holds the parameters and metrics as `{name, value, unit}` (unit `1` when dimensionless), the evaluator id and version, the
  solver version (`rcfd <version>`, plus the git revision when the build sets `RCFD_GIT_REV`), a geometry or mesh hash, the settings
  that re-run it, a verdict (`ok`, `diverged`, `constraint_rejected`, `not_evaluated`) with a located reason, the tier (`analytic`,
  `reduced_order`, `cfd`), a time stamp, a seed and free provenance. Its index is the position of its line.
* Crash safety: each batch is one append-mode write followed by a sync; a writer that finds a torn last line (from a killed process)
  starts with a newline, and the reader reports such lines and skips them. Nothing is truncated or rewritten. Threads share one
  `Ledger`; several writer processes are not locked against each other (single-writer assumption).
* Queries: filters, Pareto set, best so far with its running trace, history of one parameter, CSV and JSON export. Pareto and best use
  `ok` evaluation entries of one evaluator and tier only, and refuse a metric recorded in two units.
* Re-run: an evaluator implements `ledger::Model` (id, version, tier, evaluate over named parameters); `ledger::rerun_check` refuses
  another id or version, re-evaluates from the stored parameters and compares metrics, units, verdict and geometry hash.

The design tools write a study to a ledger (F-1302, ADR 1376): `design_run_study`, `design_evaluate` and `design_record` take one
optional argument, `design_ledger`:

```json
"design_ledger": {
  "file": "fan/ledger.jsonl",
  "param_units": {"hub_stagger": "deg", "tip_chord": "m"},
  "metric_units": {"p_in": "Pa", "torque": "N m", "m_in": "kg/s", "m_out": "kg/s"},
  "recorded": {"evaluator": "bench.lookup", "evaluator_version": "3", "fidelity": "analytic"}
}
```

* Every (candidate, condition) pair of the study's store then has exactly one entry: earlier candidates are added first, and a repeated
  call adds nothing. So the argument may also come after the study was run. The reply has `design_ledger`: `{file, entries_appended}`.
* Units are needed for every parameter, objective and constraint, every report of the base case and every metric already in the store.
  A missing one is refused by name before anything is evaluated.
* Candidates that rcfd evaluated are entries of `rcfd.case`, tier `cfd`, with the study's signature as evaluator version: another base case or
  definition is another version. Candidates given to `design_record` were computed elsewhere, so `recorded` says by what. It is needed
  by `design_record`, and by the other two while the ledger lacks such a candidate.
* One file may hold many studies, but each name only once: a ledger with entries of another study of the same name is refused.
* With a build parameter, `geometry_hash` and `settings.mesh` are in the entry, and [the mesh can be built again](#build-parameters-f-1292-adr-1371) from it.
* The ledger gets no line in the project's journal.

Records for objectives, surrogates and multi-fidelity or measured data (ADR 0632, library only; no MCP tool until F-702):

* Optional top-level keys, written only when set, so a ledger without them is byte-identical to the format above and older readers
  keep the line (they ignore the keys): `parents` (references `{index, hash}`, the hash being FNV-1a 64 of the entry's line, see
  `ledger::entry_ref` and `ledger::resolve`), `source` (`{id, kind: computed | measured | literature, citation, file_sha256}`),
  `fidelity_level` (a finer level inside the tier), `uncertainty` (standard uncertainty of named metrics, in their units),
  `objective` and `fitted` (`{id, version, hash}` of the objective that scored the entry, or of a fitted surrogate or correction).
* The tier `measured` (`Fidelity::Measured`) and any entry with a `measured` source are written only to a private ledger
  (`Ledger::private`, refused for a path inside a repository tree) and refused by a public one; a public reader skips such lines.
  A repository tree is the nearest ancestor directory holding `.git`, a `Cargo.toml` with `[workspace]`, `.hg`, `.svn` or an rcfd
  project manifest `rcfd-project.json` (ADR 0647, `ledger::repository_marker`); the refusal names that directory and the marker.
  The MCP tools keep the three public tiers.
* `ledger::fidelity_pair` builds the pair and discrepancy record of ADR 0622 (`m.low`, `m.high`, `m.diff`, `m.rel`, `m.pred`,
  with both entries as `parents`); `ledger::pair_by_params` pairs `ok` entries of two levels with bit-identical parameters and
  refuses mixed units; `ledger::training_set` returns the parameter and metric matrix with the failed points apart and refuses mixed
  evaluators, versions, levels or units. `Filter` also selects by `variant` and by `condition`.

## Tolerance and uncertainty studies (ADR 0121, library only)

The function `design::uq::run(spec, model, ledger)` samples named parameters with units from uniform, truncated normal or beta
distributions (Monte Carlo, or replicated Latin hypercubes: one independent LHS per batch) and evaluates any `Model` with a worker
limit. It stops when the standard error of the mean of every controlled metric is below `max(se_abs, se_rel |mean|)` or at
`max_samples` (`converged = false`).

For each metric it reports:

* the mean, standard deviation and standard error
* quantiles with distribution-free order-statistic intervals at a stated confidence (exact coverage for Monte Carlo, approximate
  for LHS)
* the probability of violating each requirement with a Clopper-Pearson interval (a failed sample counts as a violation)
* a sensitivity ranking by standardised regression coefficients with R^2

SRC sees linear effects only: an R^2 well below 1 means the ranking misses interactions or non-monotone effects. Every sample and
a summary are written to the ledger. The same seed gives a byte-identical ledger for any worker count (with a fixed clock). It is
verified on analytic functions (closed-form means, variances, quantiles and SRC).

The MCP tool `design_uq` (ADR 0784) runs this function on the named evaluator `rcfd.fan_rom` (the reduced-order fan) with a
ledger inside the sandbox; see [MCP tools](mcp-tools.md#tolerance-and-sobol-study-tools).

## Sobol sensitivity indices (ADR 0240, library only)

The function `design::sensitivity::run(spec, model, ledger)` estimates the first-order index `S_i` and the total index `ST_i` of
every independent input (the distributions of `uq`) for every metric. It evaluates two Monte Carlo matrices `A` and `B` of `N` rows
and, for each input `i`, `A` with column `i` from `B`: `N (d + 2)` evaluations. The first-order estimator is the centred form of
Saltelli et al. (2010), the total estimator Jansen's (1999); each comes with a delta-method standard error. Unlike SRC it sees
interactions (`ST_i - S_i`) and non-monotone effects; an input the model does not read gets exactly zero. A row with a failed
evaluation is dropped as a whole. Every evaluation and a `sobol_summary` entry can be written to the ledger; the result does not
depend on the worker count. It is opt-in and verified on the Ishigami function and a linear function.

The MCP tool `design_sobol` (ADR 0784) runs this function on the named evaluator `rcfd.fan_rom` with a ledger inside the
sandbox; see [MCP tools](mcp-tools.md#tolerance-and-sobol-study-tools).

## Fan objective over impedance points and tolerances (ADR 0620, library only)

`design::fan_objective` states a fan objective once and builds an ordinary study from it, so Nelder-Mead, CMA-ES, NSGA-II, the
study store and the ledger sink run it unchanged:

* `FanObjective` holds the parameters (with units), the impedance points (`ImpedancePoint`: a system curve `dp = k Q^2 + l Q`
  and a weight), the terms (`Term`: metric, sense, statistic over the tolerance specimens `TolStat`, combination over the points
  `Over`, weight), the limits (`Limit`: held at every point, or on an aggregate over the points) and an optional
  `TolerancePlan` (`n` specimens from one seed for every candidate, so the objective is deterministic; failed specimens are
  dropped and counted up to `max_failed_fraction`, default 0).
* The statistic is taken over the specimens at each point first (sample sd, divisor `n - 1`; `mean + k sd` of the minimised
  quantity), the combination over the points second (`Robust` of the study, population sd). There is no default for either.
* A model is a `SpecimenModel` (nominal and perturbed specimens, metrics at a point). `FanRomTarget` is the reduced-order fan of
  ADR 0119 on a `ComputerFan`: flow, pressure rises, power, efficiencies, the first tone (`tone1_pa`, `tone1_db`), the
  A-weighted sum of the first three tones (`tone_a3_db`), and the static-unbalance force of the specimen's blades
  (`unbalance`, `unbalance_force`). Per-blade aero, eccentricity and roughness tolerances are refused.
* Ledger: `ledger_sink` gives the study sink with every unit (one entry per candidate and point); `append_scores` writes one
  `objective_score` entry per candidate with `objective` (id, version and hash of the objective record) and `parents` (its point
  entries); `ObjectiveModel` re-runs a score entry for `rerun_check`.

A typical first formulation: minimise `tone_a3_db` (or `tone1_db`) subject to a flow limit at every impedance point and a power
cap. Every number is a model proxy: no measured fan data exists, so the objective ranks variants of the model, not real fans.

## Gaussian-process surrogate and expected improvement (ADR 0621, library only)

`design::surrogate` is ordinary kriging: a constant mean, a Matern 5/2 correlation (squared exponential opt-in) with one length
scale per parameter on the unit cube, the mean and the process variance profiled out, the length scales (and, with
`Noise::Fitted`, a nugget ratio) fitted by maximum likelihood from ten starts with the analytic gradient. A jitter of `1e-8`
keeps near-duplicate points factorable. `Gp::predict` gives the mean and the standard deviation of the latent function,
`Gp::loo` the leave-one-out residuals from one factorisation.

Opt-in zero-mean mode (ADR 0663): `Gp::fit_zero_mean(u, y, noise_var, &ZeroMeanOptions)` and `Gp::zero_mean_with_hyper` model
`y ~ N(0, s_f^2 (R + 1e-8 I) + diag(v))` with an absolute noise variance `v_i` per observation (output units squared, not a
ratio), the process variance a fitted hyperparameter in an absolute box, the outputs neither centred nor scaled, and a fixed
jitter. `predict`, `loo` and the likelihood gradient follow the mode. Rung R3 of the fidelity driver runs on it.

`design::bayes` proposes the next variant by expected improvement over the best value so far:

* `propose(bounds, observations, options)` is a deterministic function of the observations as a set (they are sorted first),
  so the line order of a ledger does not matter, and of the options; any worker count gives the same bits. The first
  `max(5 d, 10)` points are a Latin hypercube.
* Failed evaluations are imputed at the predicted mean plus one standard deviation and also feed a failure model (a process on
  the label ok / failed) whose probability of success multiplies the acquisition; constraints get a process each and their
  probability of feasibility. Pending entries and the points of a batch are believed at their predicted mean.
* Opt-in basin restart (ADR 0651, `BayesOptions::restart: Some(Restart::default())`, off by default): when the best expected
  improvement falls below `1e-4` of the spread of the evaluated values, the incumbent's basin (the ellipsoid of radius 2 in the
  fitted length scales) is set aside and the point is chosen by expected improvement of a fresh process fitted to the points
  outside it. On Hartmann 6 (30 initial points, 200 evaluations) it reaches the minimum within 1 percent on 9 of 10 seeds,
  against 6 of 10 for plain expected improvement; on Branin it changes nothing before the target.
  ADR 0673 ran it on a second function and on the fan with the same `tau` and `rho`. On Shekel 10 (10 initial points, 150
  evaluations, 20 seeds) it does not help: 17 of 20 within 1 percent against 18 of 20 for plain expected improvement. On
  three seeds the restart fires at evaluations 44 to 53 from a local basin (-2.87 or -2.79), and its 91 to 103 picks never
  reach the narrow global basin that plain expected improvement finds later. On the reduced-order fan (the F-698 R1 set-up)
  it never fires: the fitted length scales are 2 to 10 in the unit cube, so the basin covers the box, and the runs are bit
  for bit those of plain expected improvement. `Restart { step_model: true, .. }` scores the restart by the step's own
  process instead of a fresh one; on Shekel 10 that does worse (11 of 20), so the fresh process is kept.
  ADR 0680 adds a second trigger, `Restart { trigger: Trigger::Repetition { window: None }, .. }`: the restart fires when
  the plain pick of the step and each of the last `d + 1` evaluated observations (in the order given, so `propose` then
  depends on the order of the observations) lie in the incumbent's basin, instead of when the acquisition is small. It
  takes at most one pick in `d + 2` while plain expected improvement keeps choosing the basin. On Hartmann 6 it reaches the
  minimum within 1 percent on 8 of 10 seeds (plain 6 of 10), and on Shekel 10 on 19 of 20 (plain 18 of 20), so it helps on
  both functions where the acquisition trigger helped on Hartmann 6 only. The default trigger stays `Trigger::Acquisition`.
* `minimise` has the batch interface of the other optimisers; `run(spec, model, ledger)` drives a `ledger::Model` and appends
  one entry per evaluation with the predicted mean and standard deviation in the provenance (`driver: gp_ei`), then a
  `surrogate_summary` with the fitted model's identity (`fitted`) and its training entries (`parents`). A run resumes from the
  entries already in the ledger; one fit takes one evaluator, version and fidelity level (the F-700 training-set query).

Meant for evaluations that cost minutes or more: on Branin it reaches the minimum within 1 percent in a median of 28
evaluations. For thousands of cheap evaluations CMA-ES stays the tool. On the reduced-order fan every result is a model proxy.

## Fidelity management: screen, confirm, correct (ADR 0622, library only)

`design::fidelity::run` screens a candidate set (a list, or a seeded Latin hypercube in a box) with a cheap `ledger::Model`,
promotes a few candidates per round to a `HighSource` (a model through `ModelSource`, later CFD, or a measured table), and
fits a discrepancy correction that the next rounds use for their ranking:

* Promotion: per round `promote_per_round` picks, of them `explore_per_round` by greedy max-min distance in the unit box and the
  rest by the corrected objective (`Promotion::Random` is the negative control). A failed high evaluation uses its pick.
* Correction (`Correction`), per metric: R0 (none), R1 (additive or multiplicative constant), R2 (`rho y_L + b0 + c . x`),
  chosen by leave-one-out error with the one-standard-error rule; trusted only when its leave-one-out RMSE is at most 0.8 of
  the uncorrected one and the discrepancy exceeds twice the source's stated uncertainty; applied only inside the calibrated
  region (box of the pairs grown by 0.05 and within 0.25 of a pair, unit box); outside, a query is flagged and gets the trusted
  constant only.
* Rung R3 (ADR 0652, opt-in with `TrustRule::r3 = Some(R3Rule::default())`): R2 plus a zero-mean Gaussian process
  (squared exponential, F-698's zero-mean mode, ADR 0663) on the R2 residual, the nugget from the stated uncertainty, the
  hyperparameters fitted once per fit by maximum likelihood and held in every leave-one-out fold. Its leave-one-out residuals
  come from a closed form that includes the refit of the R2 coefficients, `e3_i = ((G r)_i + e2_i (G P)_ii) / G_ii`
  (`G = C^-1`, `P` the hat matrix), and its predictive standard deviation as the conditional variance `1 / G_ii` plus the
  variance of the R2 refit, `|L^T q_i|^2` through the Cholesky factor (ADR 0656; equal to a double-double brute force within
  1e-9 of the residual scale on noise-free fits). R3 needs `10 d` pairs and a
  residual above the rounding level, is chosen over R2 only by the one-standard-error rule, and is trusted only when, besides
  the conditions above, its 2-sigma leave-one-out coverage is at least 0.8. With `r3: None` every byte is as before.
* Ledger: an `evaluation` entry for every low and high evaluation, one `fidelity_pair` (ADR 0632) per ok promotion with the
  prediction made before the high result, one `fidelity_summary` per round (rung, RMSE before and after, bias, out-of-sample
  RMSE, the correction with its hash in `fitted`).
* Privacy: a private source (`MeasuredTable`, tier `measured`) needs `spec.privacy`. The private ledger (refused inside a
  repository tree, and the public ledger is refused inside its directory) gets the measured values, pairs, corrections and
  predictions; the public ledger gets the low entries and per-round summaries whose aggregates appear only for at least 5 pairs,
  once per block of 5 new pairs, rounded to 3 significant digits. `MeasuredTable` reads the CSV of
  [the measurement protocol](fan-measurement-protocol.md) with a `variant` column; its errors name row and column, never a value.

Verified on synthetic high sources only (an exact affine source, the one-variable pair of Forrester et al., the reduced-order
fan against a copy with larger loss constants, noise, a source that always fails, an identical source). It says nothing about
how well the reduced-order model predicts a real fan.

## Hypotheses: tests registered before their runs (ADR 0624, library only)

`design::hypothesis` keeps what the loop learns across sessions as records in the design ledger, so a claim is never just text
someone kept:

* `register` appends a `hypothesis` entry before any evidence exists: the claim in the author's words, one factor at two levels,
  the response, the direction (`increases`, `decreases`, `no_effect`), the smallest change that matters (`min_effect`, at least
  10 times the resolution declared for the response), at most one held metric ("at equal flow": the metric is matched in both
  arms by bisection on one compensating parameter), the domain of the other parameters, the paired design (`n` pairs, a seed),
  the evaluator id, version and tier, and the level spent. The family is the ledger file: hypothesis `i` is tested at
  `0.05 * 6 / (pi^2 i^2)`, so the levels of any number of hypotheses sum to at most 0.05; the count is read from the file, so a new
  session cannot restart it. `register_batch` puts several hypotheses in one slot, judged by Holm's procedure.
* `run` evaluates exactly the registered pairs (a Latin hypercube of the domain from a seed derived from the record), appends them
  in pair order whatever the worker count, resumes after a kill, and appends a `hypothesis_result`: `confirmed` when the one-sided
  lower bound of the mean paired difference is at least `min_effect`, `refuted` when the upper bound is below it, `inconclusive`
  otherwise, `void` when too many pairs failed or the held metric was not matched. A paired sign test is the registered
  alternative to the t test.
* `verify` and `lessons` recompute every verdict from the registration and the evidence; a result line written by hand, evidence
  before its registration, an altered registration, another evaluator version, a different number of pairs, or evidence away from
  the registered design is reported with its entry and never returned. With the evaluator at hand (analytic or reduced-order tier)
  every evidence entry is re-run. `lessons` gives one row per hypothesis with a generated statement next to the author's words, the
  scope (evaluator, version, tier), the model error of the tier (from a fidelity summary of ADR 0622, or declared, else unknown),
  staleness against the evaluator versions the caller holds now, and replicate links between tiers. Analytic results are never
  returned.
* A registration may carry a seeded re-run sample (`rerun_sample`: k pairs, `rtol`, `atol`; ADR 0662). The k pairs are drawn from
  the record hash and seed, `verify` re-runs both arms of exactly those pairs with the trusted evaluator (analytic, reduced-order or
  cfd tier; measured is refused), and the result line records k, the seed and the pairs. `rerun_sample_size(n, b, miss)` gives the
  smallest k that misses an evaluator wrong on b of n pairs with probability at most `miss` (hypergeometric); for 64 pairs, b = 16
  and 0.02 it is 13. The sample is derivable from the file, so it guards against mistakes and version drift, not a deliberate
  forger. Records without the key keep the bytes and hashes of ADR 0624 and are read as before; code of ADR 0624 reading a new
  record ignores the key and re-runs all or none.
* For evidence from an evaluator outside the maintainer's control, `verify_drawn(ledger, id, model, sample, seed)` (ADR 0693)
  reads the ledger, then draws k pairs from a verifier's seed that is not in the file (`DrawSeed::Given`, or `DrawSeed::Entropy`
  from std's OS-seeded `RandomState`; not a cryptographic generator), re-runs both arms of each with the trusted model, and only
  then appends a `hypothesis_drawn_check` entry with the seed, the pairs and the outcome. An evaluator that read the registration
  and was honest exactly on the F-727 sample is caught with probability `1 - C(m, k) / C(n, k)` (m the honest pairs); for 64 pairs
  and the 13-pair F-727 sample, k = 3 catches it in 0.993 of worlds while the F-727 sample never does. `check_drawn` is the same
  check without the append, `drawn_record_problems` redoes a recorded check. `verify`, `lessons` and every existing record are
  unchanged by drawn records; `lessons` does not read them.
* `lessons_drawn(entries, query, rerun)` (ADR 0695) is `lessons` plus the drawn checks, as a new function (`lessons` and its output
  type are unchanged). A drawn record of a row counts only when `drawn_record_problems` with the caller's model is empty and it
  names the row's registration hash; the latest such record in ledger order decides: a row whose latest consistent drawn record did
  not reproduce is dropped (listed in `dropped`), any other row stays. Each row reports `drawn_checks`, `drawn_failed`,
  `drawn_ignored` (inconsistent records, never believed either way) and `drawn_unchecked` (no model of the evaluator held). Without
  drawn records `plain()` equals `lessons` exactly.
  A drawn record also counts only when no evidence entry of its row is newer than the entries it saw (ADR 0698): a consistent
  record with such evidence is ignored as stale, counted in `drawn_stale` and listed in `stale`, and never drops or keeps a row.
* Two held metrics (ADR 0665; "at equal flow and speed") are registered with `register_with_floor(ledger, h, model)`: the two
  compensating parameters are solved together in each arm by a damped Newton iteration on the held residuals (forward-difference
  Jacobian, backtracking on the tolerance-scaled residual, kept inside the brackets), and the registration computes the
  held-tolerance floor: at the domain midpoint, `phi = sum_j |S_j| tol_j` per solved arm with `S_j = dy/dg_j` along the hold (by
  differences), summed over both arms for value targets and the high arm for `as_low_arm` targets. That is the first-order change
  of a paired difference the held tolerances allow; a `min_effect` below 10 times it is refused with both values named.
  `held_floor(h, model)` gives it alone; it works for one hold too. The floor is stored in the registration entry
  (`settings.held_floor`), not in the record, so the record hash is the claim's; `verify` requires it for two holds and
  recomputes it with the evaluator at hand. `register` and `register_batch` keep one hold and write no new key; targets must be
  all values or all `as_low_arm`, and three or more holds are refused.
* The floor over a sample of the design (ADR 0670): a record with `floor_sample: {points: k}` makes `register_with_floor` take
  the largest floor over the domain midpoint and the design points of k of the registered pairs (drawn from the record hash and
  seed, `floor_sample_pairs`), each with both arms solved as their evidence would be. Use it when the sensitivity of the
  response to the held metrics varies over the domain; k = `n_pairs` covers the whole design. The refusal names `min_effect`,
  the sample floor and the midpoint floor; the stored floor carries `sample` (pairs, per-pair values, midpoint, largest), which
  `verify` checks against the record. A record without `floor_sample` keeps the midpoint rule and its bytes.
* `explore` ranks parameter-metric pairs by Spearman correlation over existing entries; it is marked exploratory and never
  evidence.

How to use it (protocol guidance, ADR 0624 Q12):

1. Look at existing entries (`explore`, queries) as much as needed, then write the claim down before testing it. Choose
   `min_effect` from what matters for the product, not from what the exploration showed.
2. State the domain where the claim is meant to hold; do not narrow it to where the effect was seen.
3. Run it. A refuted or inconclusive result is as much a result as a confirmation; re-test an inconclusive one as a new hypothesis
   with more pairs (`supersedes`, at most two re-tests), never by adding runs to the old one.
4. Quote a lesson with its scope: "on the reduced-order model (version ...), raising ... lowered ... by ...". With the tiers
   available today every confirmation is a statement about the reduced-order model. A claim about the fan needs a re-test at a
   higher tier (`replicates`), and both results stay.

Verified with scripted agents on synthetic worlds with planted effects, a two-tier model with planted artefacts, an equal-flow
closed form and the reduced-order fan. It shows that the record and its guards work, not that an assistant uses them well.
There is no MCP tool for it yet (F-702).

## Code map

The code is `crates/rcfd-api/src/design/`:

| Module | Content |
|---|---|
| `rng` | SplitMix64-seeded xoshiro256** generator (deterministic, documented) |
| `sampling` | full factorial, Latin hypercube (seeded), Sobol (dimensions 1 to 10), L2-star discrepancy |
| `optim` | Nelder-Mead with restarts and the ADR 0209 options, differential evolution (DE/rand/1/bin), Deb's feasibility rules |
| `cmaes` | CMA-ES with restarts of doubled population (ADR 0222) |
| `nsga2` | NSGA-II, the multi-objective optimiser (ADR 0209) |
| `pareto` | fast non-dominated sorting with constrained domination, crowding distance |
| `meshes` | the mesh of each candidate of a study with a build parameter (ADR 1371) |
| `tool_ledger` | the argument `design_ledger` of the design tools: units, checks, the sink (ADR 1376) |
| `store` | JSON-lines evaluation store, exact bit-pattern keys, resume |
| `case_rules` | the rule diagnostics of the cases a design call runs (ADR 1407) |
| `study` | study definition, robust scalarisation, concurrent evaluation, propose/record, best, Pareto front |
| `opmap` | operating-map driver (generic over a point evaluator), CSV/JSON tables |
| `case_eval` | running rcfd cases: the candidate evaluator, the map point evaluators, warm start (flow, or extended) |
| `tools` | the `design.*` service methods behind the MCP tools |
| `ledger` | design ledger across studies (ADR 0121): entries with units, verdicts, tiers, queries, export, re-run check |
| `uq` | tolerance / uncertainty study driver (ADR 0121): distributions, MC and replicated LHS, stopping rule, statistics, SRC |
| `sensitivity` | first-order and total Sobol indices with standard errors (ADR 0240) |
| `fan_objective` | fan objective over impedance points and tolerances, the reduced-order fan target (ADR 0620) |
| `surrogate` | Gaussian-process regression: kernel, maximum-likelihood fit, prediction, leave-one-out (ADR 0621) |
| `bayes` | expected-improvement proposal, failure model, batches, the driver over a ledger model (ADR 0621) |
| `fidelity` | fidelity management driver: screen, confirm, log the pairs, correct; measured table with the privacy split (ADR 0622) |
| `hypothesis` | hypothesis record of the long-horizon loop: registration, paired runs, recomputed verdicts, lessons, explore (ADR 0624) |

## Where to go next

* [tutorials/mcp-design-loop.md](tutorials/mcp-design-loop.md): the design loop driven through MCP, executed step by step.
* [milestone-fan.md](milestone-fan.md): the fan design this loop is built for.
* [studies.md](studies.md): the older parametric-study section of the case file.
