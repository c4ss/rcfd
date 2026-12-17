# ADR 1160: F-242 registration: the Reference FMUs' bouncing ball as a time-dependent inlet function

Status: **REGISTERED 2026-12-16, written before any code of F-242 and before any run of its checks.** What was done
before this text: reading (below) and the arithmetic of "Estimates" (a scratch Python script, not code of this item).
No library code, test or patch of this work exists yet, and nothing was built. Results go in addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f242-fmi-function-import.md` ([the brief](briefs/f242-fmi-function-import.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f242-fmi-function-import`, at
the brief's commit ed40a29f6 (`ed40a29f6991213aa28ef164948ac8b39bf8a90a`), the base B of this work. Scratch folder
`E:/projects/cfd/w49i-work/f242-fmi-function-import-scratch` (S below).

Size (agent): partial; 1; 1; 3; 120000

## The item and this part of it

The acceptance of F-242 (read from `docs/roadmap.json` by a script), unchanged:

> A public reference FMU (bouncing ball or damped oscillator) used as a time-dependent boundary function gives a coupled response matching its standalone output within solver tolerance

The brief gives this agent the whole item. Its deps F-139 (in-process co-simulation participants, ADR 0256) and F-104
(expressions, re-evaluated each transient step) are done. The clauses:

- **a1** a public reference FMU: the Modelica Association's Reference FMUs, `BouncingBall`, at tag v0.0.42;
- **a2** used as a time-dependent boundary function: its output drives a fixed-velocity inlet of a transient run;
- **a3** the coupled response matches its standalone output within solver tolerance.

## What was read

- `AGENTS.md`, the rules (version 6) and the brief, in full, before anything else.
- The entries of F-242, F-139 and F-104 in `docs/roadmap.json` (by a script).
- `crates/rcfd-api/src/exprs.rs` (tables and boundary expressions), the per-step update of expression boundaries in
  `crates/rcfd-api/src/sim.rs` (the profile is evaluated at `s.time + dt`, the new time level), the `mass_flow` report
  (`ig::mass_flux` of the face flux), `crates/rcfd-api/tests/tables.rs` (inline tables called from an expression),
  `crates/rcfd-api/src/udf.rs` (header), `docs/process/tolerances.md`.
- The Reference FMUs, <https://github.com/modelica/Reference-FMUs>, tag v0.0.42, commit
  `75d16f87da2fba3c552c99cd683128a9591c1fa3` (2026-10-23), BSD 2-clause (`LICENSE.txt`, sha256 `3bd19aff...`), fetched
  into S/ref and read in this conversation: `BouncingBall/model.c` (sha256 `e3456037...`: `setStartValues`,
  `getDerivatives` dx = (v, g), `getEventIndicators` z = h with the hysteresis -1e-10 when -1e-10 < h <= 0 and v > 0,
  `eventUpdate`: if h <= 0 and v < 0 then h := DBL_MIN, v := -e v, and if v < V_MIN = 0.1 then v := 0, g := 0),
  `BouncingBall/config.h` (`FIXED_SOLVER_STEP 1e-3`, `DEFAULT_STOP_TIME 3`, value references 0..7),
  `BouncingBall/FMI2.xml` (sha256 `164f51d4...`), `BouncingBall/FMI3.xml` (sha256 `a3ea534a...`),
  `BouncingBall/readme.md`, `src/cosimulation.c` (`doFixedStep`: forward Euler x += 1e-3 dx from the old state, time =
  start + nSteps 1e-3, a state event when the event indicator changes sign against its pre-value, pre-values then
  replaced), `src/fmi3Functions.c` (`fmi3DoStep` lines 1194-1290: steps while the next solver time is not past the
  next communication point by more than `isClose`, an event updated at once with the pre-values re-read when event mode
  is not used; `configurate` reads the initial pre-values), `src/common.c` (`isClose`, EPSILON 1e-5 absolute or
  relative), `include/model.h`, and the published standalone output `BouncingBall/BouncingBall_out.csv` (301 rows,
  time, h, v at 0.01 s to 3 s; sha256 `7123af5e548a120e20a8167a7ece4df442474b7788a31bf57d2c0c177702a150`).
- The FMI standard is cited only through these files' model descriptions (attributes `fmiVersion`, `modelName`,
  `guid`/`instantiationToken`, `DefaultExperiment`, `CoSimulation@fixedInternalStepSize`, `ScalarVariable` with a
  `Real` child in 2.0, `Float64` in 3.0, `derivative` as a 1-based variable index in 2.0 and a value reference in 3.0, as
  the two files show). No vendor tool or documentation was opened.

## Design

**D1. No binary is loaded.** Loading an FMU's shared library needs foreign calls, that is unsafe code, which rule 5
forbids outside two reviewed modules; it would need the maintainer's word and a new version of the rules (question 1).
This part therefore takes the brief's second route: it **reads the model description** and **evaluates the model
exchange equations another way**, transcribed in Rust from the public BSD sources named above, and runs them under the
same fixed-step co-simulation algorithm the Reference FMUs use. Nothing native is built, linked or run; no dependency is
added (the XML is read by a small scanner of start tags and attributes, which is all these descriptions need), so no
cargo feature is needed: the module does nothing unless called.

**D2. Generic co-simulation function types** (new module `rcfd_api::fmi`):

- `ModelDescription::parse(xml)` for FMI 2.0 and 3.0: version, model name, token, default experiment, fixed internal
  step, and the variables (name, value reference, causality, variability, start, and the state a derivative belongs to).
- a trait for model-exchange equations (states, derivatives, event indicators, event update, named values), and a
  driver `CoSimulation` that steps any such model by the algorithm of `fmi3DoStep` without event mode: forward Euler at
  the description's `fixedInternalStepSize` (1e-3 when absent, as `config.h`), zero crossings against the pre-values,
  the event update at once and the pre-values re-read; a communication step that does not start at the last
  communication point (by `isClose`), or is not positive, is refused.
- `BouncingBall::from_description`: the transcribed model; its start values and parameters (h, v, g, e, v_min) are read
  from the description, and a description whose token is not the bouncing ball's
  (`{1AE5E10D-9521-4DE3-80B9-D0EAAA7D5AF1}`) or lacks one of these variables is refused with a message naming it.
- a coupling helper: the run's communication points are its fixed steps; the driver is stepped from 0 to the end in
  steps of `solver.dt`, and the output at each communication point is written as an inline table
  `tables.<name>` (input `t`) which the patch's `velocity_expression_<x|y|z>` calls; the flow solver evaluates it at
  the new time of each step (sim.rs, above), so step n sees the FMU's output at t_n. This is one-way coupling: the FMU
  has no inputs. Case and tree keys are the existing ones; no new case key, schema entry or golden.

**D3. Defaults.** The only edit to an existing file is one line `pub mod fmi;` in `crates/rcfd-api/src/lib.rs`. No solver
file, test, golden or hash table is edited.

## The case of a2 and a3 (fixed here)

`channel_2d`, nx 8, ny 4, lx 2.0 m, ly 0.5 m, depth 0.1 m (inlet area A = 0.05 m^2); nu 0.01 m^2/s, rho 1.0 kg/m^3;
initial velocity (1, 0, 0) m/s; inlet fixed velocity, its x component the table of the FMU's output `h` with the unit
`m/s` (a gain of 1 s^-1; the y and z components 0); outlet zero gradient with fixed pressure; walls no slip. `piso`,
`dt` 0.01 s (the description's `DefaultExperiment@stepSize`, the published output's interval), `end_time` 3.0 s (its
`stopTime`), `pressure_rel_tol` 1e-10, `pressure_max_iter` 2000; reports `m_in`, `m_out` of type `mass_flow`. The
table's extrapolation is `clamp` (the solver's summed time may pass 3.0 by rounding). 300 steps.

## Estimates (arithmetic done beforehand)

`S/estimate.py` repeats the published algorithm (above) in Python and compares with `BouncingBall_out.csv`: the 301
rows of h and v agree **exactly** (max |dh| = 0, max |dv| = 0); the time column differs by at most 2.0e-14 (summed
0.01 against the printed values). The continuum closed form h = 1 + g t^2/2 differs from the published h by up to
1.96e-3 over t <= 0.4 s, so a limit of 1e-12 tells the discrete scheme from the continuum. Inlet: the table is sampled
at the summed communication times and read at the solver's summed times, which may differ by a few ulp of 3 s; with
|dh/dt| <= 4.43 m/s, about 2e-15. Outlet: in PISO the last corrected face flux satisfies continuity to the pressure
solve's residual; with a relative tolerance 1e-10 on 32 cells, about 1e-9 of the inflow scale (rho A 1 m/s).

## Checks

All in the new file `crates/rcfd-api/tests/fmi_bouncing_ball_f242.rs` unless named otherwise; the reference data are
copies of the four upstream files (`FMI2.xml`, `FMI3.xml`, `BouncingBall_out.csv`, `LICENSE.txt`) in
`crates/rcfd-api/tests/fmi_bouncing_ball_f242/`, checked by their sha256 above in the test. Scale: errors in h are
absolute in metres (max h = 1 m), in v absolute in m/s against max(1, |v_ref|), in mass flow relative to rho A 1 m/s.

| Id | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| A1 | a1: `f242_a1_standalone_matches_the_published_output`: the driver on the model from `FMI3.xml`, communication step 0.01 s to 3.0 s, h and v at the 301 points against `BouncingBall_out.csv` | max abs error <= 1e-12 (v: times max(1,|v_ref|)); time <= 1e-12 | tolerances.md, "Same discrete problem by two routes", `<= 1e-12` where only rounding separates; and "Agreement with a published value", the published digits where the same discrete problem is reproduced | 0 (time 2.0e-14) | unbounded (time 50) | code verification |
| A1n | negative control in A1: the continuum closed form 1 + g t^2/2 against the published h, t <= 0.4 s | must differ by > 1e-4 | the A1 limit times 1e8; a control that A1's comparison can fail | 1.96e-3 | 20 | code verification |
| A2 | a2, a3: `f242_a2_coupled_inlet_and_outlet_follow_the_fmu`, the case above; at each of the 300 steps, -m_in / (rho A) against the published h at that time | <= 1e-12 | tolerances.md, "Same discrete problem by two routes", `<= 1e-12` (only rounding and the table's linear read at a node separate them) | 2e-15 | 500 | code verification |
| A3 | a3: the same run; at each step m_out / (rho A) against the published h | <= 1e-6 | tolerances.md, "Agreement with a closed form", `<= 1e-6` where the closed form is exact for the discrete problem (continuity: the outflow of the discrete incompressible problem equals the inflow) | 1e-9 | 1000 | code verification |
| A4 | `f242_a4_model_descriptions_of_fmi2_and_fmi3`: both parse; version "2.0"/"3.0", model name, token, default experiment (0, 3, 0.01), fixed internal step (3.0: 1e-3; 2.0: none), the 8 variables with value references 0..7, causalities, starts of h, v, g, e, v_min (1, 0, -9.81, 0.7, 0.1), der(h) and der(v) belonging to h and v; and the driver on the 2.0 description gives the same bits as on the 3.0 one | exact | the files themselves | exact | - | code verification |
| A5 | `f242_a5_foreign_or_broken_descriptions_are_refused`: a description with another token, one without `e`, a text without `fmiModelDescription`, a version 1.0, and a communication step that does not start at the last communication point are each refused with an error naming the cause | an `Err` whose message holds the named word | the design D2 (validation at a trust boundary) | - | - | code verification |
| A6 | defaults: `git diff --stat B..H` lists only the new files of "Files" below and `crates/rcfd-api/src/lib.rs` with one line added; and in the registered gate run every test of `baseline_hashes` is ok | exact | rule 3 | exact | - | unchanged default output |
| G | the registered gate run (below) | every test of A1-A5 ok in its log; its failed set within the base's | the brief, task 4 | - | - | - |

Locally (rule 7 and the brief, task 3): `cargo fmt -p rcfd-api --check`, `cargo clippy -p rcfd-api --all-targets -- -D
warnings`, the new test file in release, the mutations below, `python scripts/roadmap_proposals.py check --start 1209`,
`python scripts/process_report.py --check`, and a link check of this ADR by a script. CARGO_BUILD_JOBS=2, own target
dir under S. No ignored test and no timing is registered.

## Negative controls and mutations (rule 16)

Negative control A1n is asserted in A1. Each mutation is applied to a scratch copy (a `git worktree` under S) and run
against the one test named; caught means that test fails.

| Id | Mutation | Must fail |
| --- | --- | --- |
| M1 | the Euler step advances h with the new v (semi-implicit) | A1 (committed as `crates/rcfd-api/tests/fmi_bouncing_ball_f242.mutation.patch`) |
| M2 | the event update drops the restitution (v := -v) | A1 |
| M3 | the stop rule v < v_min is removed | A1 |
| M4 | the coupling helper writes each output at the start of its communication step (t_n - dt) | A2 |
| M5 | the 2.0 reader ignores the attributes of the `Real` child (no start values) | A4 |
| M6 | the token check of `BouncingBall::from_description` is removed | A5 |

## The registered run

One full gate on GitHub on the final head H: `git push origin HEAD:refs/heads/gate/f242-fmi-function-import`, `gh
workflow run gate.yml --ref gate/f242-fmi-function-import -f os=windows-latest -f shards=4`, waited for in the
background, read (jobs, `gate-*` artifacts, logs), then `git push origin --delete gate/f242-fmi-function-import`.

**Base for the failed set:** run 49811001639 (windows-latest, shards 4, at 0c0f3f895, an ancestor of B; all four shards
succeeded: **no failed test**), the run the brief names as the latest completed Windows gate at or before its commit.
The brief's task 4 also names run 49646095945 at c7260ba40 (three shards failed); main's own scheduled runs are all at
c7260ba40, older than B's tree. The stricter base 49811001639 is used; a failed test of the run that is also failed in
49646095945 or in 49802544622 (main's newest, same commit) is named as such, but still counted against this rule.

**Rule:** G is met when every test of the new file is in its test log as ok and its set of failed tests holds no test
that is not failed in the base run; a failed test outside the base's is this work's miss until shown otherwise, with the
evidence (a test whose code this work does not reach and that fails on another branch's run of the same day).

## Decision rule

Done for the registered part if A1 to A6 and G hold in the registered run with no amendment, the defaults are
bit-identical and each mutation is caught; partial otherwise. The proposal file says what F-242 still lacks. Expected:
**partial for F-242**, whatever the checks give: the acceptance is met through the transcribed equations of D1, but the
item's title, "FMI function import", means running an FMU a user supplies, which needs the native code of D1 (question
1); whether the transcribed route closes F-242 is question 2, not taken here (rule 6: it changes the scope).

## Files

New: `crates/rcfd-api/src/fmi.rs`; `crates/rcfd-api/tests/fmi_bouncing_ball_f242.rs`;
`crates/rcfd-api/tests/fmi_bouncing_ball_f242.mutation.patch`; `crates/rcfd-api/tests/fmi_bouncing_ball_f242/` (the four
upstream files, unchanged); `docs/reference-data.d/1160-F-242.part` (rule 4: the published output as a reference);
`docs/roadmap/proposals/1160-F-242.json`; this ADR. Edited: `crates/rcfd-api/src/lib.rs`, one line.

## Not covered

Loading or running any FMU binary (D1); an FMU with inputs, two-way coupling, variable communication steps, event mode,
early return, FMI 3.0 clocks or arrays, model-exchange FMUs integrated by rcfd's own solver; a case key, CLI or MCP tool
for an FMU (question 3); FMUs other than the bouncing ball; the damped oscillator (no Reference FMU of that name exists
at v0.0.42: the models are BouncingBall, Clocks, Dahlquist, Feedthrough, Resource, Roberts, Stair, StateSpace, VanDerPol).

## Amendment 1 (2026-12-16): two rows of the table of checks as they are read

Written after the local runs of A1 to A5 and before the registered gate run; it changes no check, limit, case or rule.
`python scripts/process_report.py --check` reads two rows of the table of checks wrongly:

- **A1**: its limit cell holds `max(1, |v_ref|)` in a code span, whose bars split the row, so the kind is read as
  "0 (time 2.0e-14)". As meant: limit "max abs error <= 1e-12 (v: times max(1, abs(v_ref))); time <= 1e-12", source
  and estimate as written, kind **code verification** (the same defect as row T3 of ADR 0767).
- **G**: the rule of the registered run, not a check; its kind "-" is none of the four.

The ADR cannot be edited, so the two rows need lines in `docs/process/exceptions/registration-kind.txt`, which the lead
alone adds: `1160-f242-registration-bouncing-ball-fmu-as-an-inlet-function.md: A1` and
`1160-f242-registration-bouncing-ball-fmu-as-an-inlet-function.md: G`.

## Addendum 1: results (2026-12-16)

Local runs, release, CARGO_BUILD_JOBS=2, own target dir in S, on e64c78a68 and again on a7864b6e5 (same numbers). The
registered gate run is made on the head that adds this addendum; its number and outcome are in the agent's report and
are recorded by the lead.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 | h, v <= 1e-12; time <= 1e-12 | max dh 0, max dv 0, max dt 1.998e-14 (301 rows) | met |
| A1n | > 1e-4 | 1.962e-3 m | met |
| A2 | <= 1e-12 | 5.551e-17 (300 steps) | met |
| A3 | <= 1e-6 | 4.929e-14 | met |
| A4 | exact | all equal; FMI 2.0 and 3.0 runs equal bit for bit | met |
| A5 | an error naming the cause | five refusals as registered | met |
| A6 | lib.rs one line, the rest new files | `git diff --stat B..H`: lib.rs 1 insertion, all other files new | met locally; baseline_hashes in the gate |
| G | the gate rule | in the agent's report | pending |

Mutations, each on a scratch worktree against its one test: M1 caught by A1 (dh 2.9e-2), M2 by A1 (dh 1.02), M3 by A1
(dh 4.4e-4), M4 by A2 (4.36e-2), M5 by A4 (start value absent), M6 by A5 (no error). All six caught. M1 is committed as
`crates/rcfd-api/tests/fmi_bouncing_ball_f242.mutation.patch`.

`rustfmt --check` (with `rustfmt.toml`) of the new and edited files: clean (`cargo fmt -p rcfd-api --check` itself stops
with "The filename or extension is too long", os error 206, on this machine: the crate has too many test roots for one
command line). `cargo clippy -p rcfd-api --all-targets -- -D warnings`: clean after the second commit (documentation of
public items, a type alias). `python scripts/roadmap_proposals.py check --start 1209`: passes.
`python scripts/process_report.py --check`: the two rows of amendment 1 (exceptions for the lead) and two generated files
not current (`docs/adr/index.md`, `docs/reference-data.md`), left to the lead (rule 9).

Deviations: amendment 1 only. Not run locally: baseline_hashes, docs_site and the rest of the suite (the gate runs them).
Size (actual): partial; 1; 1; 3; 130000.

Decision by the registered rule: done for the registered part if G holds; **F-242 proposed partial** either way (the
decision rule above: the binary route and question 2).

## Open questions for the maintainer

1. **Running an FMU a user supplies.** Options: (a) a third reviewed unsafe module, in a new crate behind an off-by-default
   cargo feature, loading only FMUs built from source (needs a new version of the rules, rule 5, and cargo-deny for a
   loader crate); (b) a separate host process that loads the FMU and talks to rcfd over a pipe (still native code, but a
   crash stays out of the solver); (c) no binaries: models transcribed or written as expressions only. Recommendation:
   (a), with the Reference FMUs built in the gate's own job as the test fixtures (follow-up F-1209).
2. **Does this route meet F-242's acceptance?** Options: done (the published FMU's description and its published output
   are matched); partial until (1) is done. Recommendation: partial, since the title says import.
3. **A case key for an FMU function** (`fmus.<name>`, an additive schema golden edit) and a CLI/MCP surface. Options: a
   follow-up item now; wait for (1). Recommendation: wait for (1).

## For the lead: roadmap entries

> Status of F-242: partial.

> ADR 1160, 2026-12-16, partial: rcfd_api::fmi reads FMI 2.0/3.0 model descriptions and runs the Reference FMUs' BouncingBall (v0.0.42), its equations transcribed from the BSD sources under their fixed-step co-simulation algorithm, without loading a binary; standalone it equals the published BouncingBall_out.csv in all 301 rows (difference 0), and as the inlet function of a 300-step PISO channel run the inlet and outlet flows follow it to 5.6e-17 and 4.9e-14 of rho A 1 m/s.

> Gap: Missing after ADR 1160: running an FMU a user supplies (loading its binary needs unsafe foreign calls, rule 5, or another process; ADR 1160 question 1); the maintainer's word on whether the transcribed route meets the acceptance (question 2); FMU inputs and two-way coupling, event mode, a case key, CLI or MCP tool for an FMU (question 3).

> Follow-up (new, deps F-242): Load a self-built FMI 3.0 co-simulation FMU binary behind an opt-in cargo feature. Acceptance: Every limit not stated here is registered in the ADR before the run. By the maintainer's answer to ADR 1160 question 1, the Reference FMUs' BouncingBall built from its public sources in the gate's own job is loaded and stepped through the FMI 3.0 C interface; its outputs at 0.01 s over 3 s equal BouncingBall_out.csv to 1e-12 and equal rcfd_api::fmi's transcription bit for bit; the default build links nothing new and cargo-deny passes.

The same entries are `docs/roadmap/proposals/1160-F-242.json`.

## Amendment 2 (lead, 2026-12-17): the kinds of rows A1 and G in the form the process report reads

It changes no check, limit, case or rule. Amendment 1 asked for two lines in the exceptions file; since ADR 1145 an
amendment gives a row's kind in a table "| Id | Kind |" instead, and the lead uses that here.

| Id | Kind |
| --- | --- |
| A1 | code verification (as Amendment 1 states it; the bars of a code span split the row) |
| G | code verification (not a check of its own: the rule of the registered gate run over A1 to A5) |
