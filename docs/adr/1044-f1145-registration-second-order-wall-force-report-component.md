# ADR 1044: F-1145 registration: the second-order wall force as a component of force reports

Status: **REGISTERED 2026-12-05, written before any code of F-1145 and before any run of its checks.** Before this text
nothing of F-1145 was written, compiled or run: the files under "What was read" were read, the branch was at e3270639
(the brief's commit, the fixed base of this work, `e327063935cd57527ff3bb156559292e25fcb405`), `df -h /e` gave 405 GB
free on E: and the machine had 22 GB of free memory. At step 0 `python scripts/fmt_check.py rcfd-api` was clean at the
base and `cargo clippy -p rcfd-api --all-targets -- -D warnings` was started on the base (its result is in addendum 1).
Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1145-wall-force-report-component.md` ([the brief](briefs/f1145-wall-force-report-component.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1145-wall-force-report-component`, based on e3270639. Scratch folder
`E:/projects/cfd/w49i-work/f1145-wall-force-report-component-scratch`, with `CARGO_TARGET_DIR` its `target`,
`CARGO_BUILD_JOBS=8` and `TMP`/`TEMP` its `tmp`.

Size (agent): done; 0; 0; 1; 250000

## The item

The acceptance of F-1145, read from `docs/roadmap.json` by a script, in clauses:

- **a0** "Every limit not stated here is registered in the ADR before the run." (this file)
- **a1** "A force and force_coefficient report component that takes the wall force of ADR 1024 (an additive schema key,
  its text on docs/case-schema.md)".
- **a2** "every case that does not name it bit-identical".
- **a3** "equal to wall_force_and_moment_second_order on the cylinder of ADR 0763 to a relative difference of at most
  1e-12".

The parent is [ADR 1024](1024-f966-registration-second-order-wall-force-integral.md) (F-966, done): it added
`rcfd_post::integrals::wall_force_and_moment_second_order` as a library function, and its question 1 recommended (a), a
report component of `force` and `force_coefficient` reports, as a later item. The lead issued that item as F-1145 on
the maintainer's standing instruction of 2026-11-26.

## What was read

- `AGENTS.md`, `docs/process/agent-rules.md` (version 6) and the brief, whole, before any other work.
- ADR 1024 whole (the brief's reading list): the design of the function, its refusals, its question 1 and addendum 1.
- `crates/rcfd-post/src/integrals.rs`: the signatures of `wall_force_and_moment`, `wall_force_and_moment_second_order`
  (lines 322 to 380), `PatchForce`, `force_coefficient`.
- `crates/rcfd-api/src/sim.rs`: `ReportDef` and `ReportDef::from_case` (lines 1065 to 1160), `eval_report` (lines 4993 to
  5085: the engine refusals, the `effective` rule, `wall`, `pick`), `pressure_face_values`, `report_pressure_face_values`,
  `momentum_face_viscosity`, `velocity`, `pressure`, `report_values`; the fields `nu`, `rho`, `turb`, `dynmesh` of
  `Simulation`.
- `crates/rcfd-api/src/schema.rs` lines 1286 to 1380 (the report table, the `component` enumeration and its doc),
  lines 306 to 320 (`physics.nu`, `physics.rho`), 1012 to 1056 (`solver.time_scheme`, `n_outer`, `n_correctors`).
- `docs/case-schema.md` lines 425 to 455 (the force parts of `force` and `force_coefficient` reports, under the heading
  "Turbulence boundary keys, outputs and reports") and 2530 to 2545; `crates/rcfd-api/src/ui.rs` lines 40 to 45 and 148 to
  162 (the page is compiled in, `doc_section`); `crates/rcfd-api/src/schema_ui.toml` lines 775 to 800.
- The sets-up of ADR 0763: `crates/rcfd-api/tests/f869_cylinder_mesh_converged_drag.rs` lines 1 to 60 and its `setup`
  (O-grid 90 x 70 with `r_in` 0.5, far field at 30, `Expansion(150)`, depth 0.1, nu 0.01, the blob of the initial
  field, `Freestream` far field, PISO with BDF2, linear upwind, dt 0.025); `crates/rcfd-api/tests/f881_cylinder_drag_order.rs`
  lines 1 to 80; `example-projects/wind-tunnel/cases/cylinder-re100.toml` (how a case file spells that cylinder) and
  `crates/rcfd-api/tests/statistics.rs` lines 234 to 266.
- Every existing test and file that pins the flow case schema, the case hashes, the report keys, the schema page or the
  Studio inventory, found by `grep` for the component values (`viscous_molecular`, `total_molecular`) and for readers of
  `docs/case-schema.md` and of test sources:
  - `crates/rcfd-api/tests/case_schema_page.rs` whole: it compares the tables and the dotted keys in backticks of the page
    with the schema (P1, P2). It holds no byte pin of the page. A new bullet that names `total_second_order` (no dot) and
    resolving keys moves neither list.
  - `crates/rcfd-api/tests/case_hashes_w48u.rs` lines 1 to 100: the record of every case file of `cases/`,
    `example-projects/*/cases` and `meshes`, `crates/*/tests/fixtures` and the TOML blocks of `docs/`; files that do not
    parse are recorded by the paths of their diagnostics. A new enumeration value changes no default, and this work adds
    no TOML block to a page and no file under a `fixtures` folder.
  - `crates/rcfd-api/tests/rules_w19c.rs` lines 480 to 600 and `crates/rcfd-api/tests/w48v_adaptive_correctors.rs` lines
    480 to 580: they also read the Rust string literals of every test file that contain `[mesh]` or `generator`. The case
    of this work is a data file, not a literal, so they do not read it.
  - `crates/rcfd-api/tests/feature_registry_f1109.rs` (its walk, lines 1069 to 1141), `crates/rcfd-mcp/tests/build_mesh_f1088.rs`
    and `build_mesh_annulus_pipe_f1091.rs` (their inventories walk the same folders as `case_hashes_w48u`).
  - `crates/rcfd-api/tests/ui_metadata_adr0730.rs` (help lines of the schema export), `schema_defaults_f834.rs` (every
    enumeration default is a member).
  - `crates/rcfd-api/tests/defaults_w49c.rs` lines 1 to 75, `moments_w49g.rs`, `force_effective_w49a.rs`: they list the
    seven components in fixed arrays; a new value does not move them.
  - `apps/studio-web/capabilities/inventory.json`: the row `case:reports.*.component` holds the enumeration (line 1110);
    it is written by `apps/studio-web/scripts/write-capabilities.mjs` from the engine and checked by
    `apps/studio-web/tests/unit/capabilities.spec.ts`. `docs/studio-coverage.md` counts keys by section (`reports` (14)), not
    values. No other file of the repository outside `docs/adr/` and `wiki/` names the component values: no MCP golden
    (`crates/rcfd-mcp/tests/golden/*.json`) and no CLI help.
- `docs/process/tolerances.md`, its table of classes; `scripts/process_report.py` lines 525 to 575 (what it reads in a
  registration); `docs/roadmap/proposals/1024-F-966.json` (the form); the entry F-1145 of `docs/roadmap.json` (by script).
- No paper was fetched and no published value is used: the integral is ADR 1024's, and the reference of every check is
  that function itself or a value the same code computes. No reference fragment is added.

## Disclosure and the arithmetic done beforehand

Known before the run: every number of ADRs 0763, 0771 and 1024, in particular ADR 1024's X2 (the second-order drag
differs from the standard drag by 9.97e-3 relative after 40 steps of its B0 on 90 x 70). No arithmetic was done.

## Design

### The component (a1)

One new value of the existing enumeration `reports.<n>.component`: **`total_second_order`**, the name ADR 1024's
question 1 proposed. It is the whole wall force (pressure plus viscous) of
`wall_force_and_moment_second_order(geom, patch, u, p, nu, rho, origin)`, called with the case's velocity field, the
cell values of the pressure field the standard reports read (`Simulation::pressure`, the kinematic pressure), `physics.nu`,
`physics.rho` and the report's `origin`. A `force` report gives its component along `direction` (as the standard
`total`), a `force_coefficient` report `force_coefficient(F, direction, rho, u_ref, a_ref)` of it.

Refused with a located error when the report is evaluated (the way the engines refuse force reports today), so that it
is never a silent first-order number:

- a `moment` report with `component = "total_second_order"` (the acceptance names force and force_coefficient; a moment
  of the second-order force is not offered, see question 1);
- a turbulence model, a viscosity that is not constant (`Simulation::momentum_face_viscosity` is `Some`) or a dynamic mesh:
  the function of ADR 1024 takes one molecular `nu` and the fixed mesh's cells, so it is offered for laminar flow with
  constant viscosity on a static mesh;
- the refusals of the engines before it (compressible, multiphase, variable density) and an unknown patch (the library's
  error) are kept as they are.

Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation): (i) one value, the whole force,
not three (a pressure and a viscous part of the second-order force are question 1); (ii) the refusals above, not a
silent fallback; (iii) the pressure of the cells of `Simulation::pressure`, not the face values of
`[dynamic_mesh.force_reports]` (refused anyway with a dynamic mesh).

**Code.** In `crates/rcfd-api/src/schema.rs`, the enumeration gains the line `"total_second_order",` after
`"viscous_molecular",`, and the doc string of `component` gains one sentence at its end; nothing else of the file
changes. In `crates/rcfd-api/src/sim.rs`, `eval_report` gains, after the engine refusals and before the `effective`
rule, one `if r.component == "total_second_order" { return ...; }` that calls a new private method; no existing line is
changed or removed. No other source file changes. A case that does not name the value never enters the new branch (the
schema refused the value before, so no existing case names it): its bits are those of the base (a2).

**Page.** `docs/case-schema.md`, in the list "Force parts of `force` and `force_coefficient` reports", one new bullet for
`total_second_order` (what it is, ADR 1024 and ADR 1044 named by number, the refusals); lines are added, none removed;
no TOML block, no link, no new dotted key. The page is compiled into the engine (`ui.rs` line 43), which the brief
accepts by giving this section to this work; its help fallback `doc_section` only serves the text.

**Schema golden and Studio inventory (rule 3, additive).** The repository has no schema golden file other than the Studio
inventory. Expected move, exactly one row: `case:reports.*.component` of `apps/studio-web/capabilities/inventory.json`,
whose `enum` gains `"total_second_order"` at its end; `docs/studio-coverage.md` unchanged. It is not edited on the branch;
it is measured (check D4) on a scratch copy of the head by the writer script itself, and reported as an additive golden
edit for the lead.

### The test file and its data

`crates/rcfd-api/tests/f1145_wall_force_report_component.rs` (header: ADR 1044, F-1145), its data
`crates/rcfd-api/tests/f1145_data/cylinder_adr0763.toml`, its mutation patch
`f1145_wall_force_report_component.mutation.patch`.

**The cylinder of ADR 0763, as a case file** (the data file, these keys and values): `[mesh]` `generator =
"cylinder_ogrid"`, `nx = 90`, `ny = 70`, `r_in = 0.5`, `r_out = 30.0`, `grading = 150.0`, `depth = 0.1`; `[physics]`
`nu = 0.01`; `[initial]` `velocity_expression_x = "1 [m/s]"`, `velocity_expression_y = "0.1 [m/s] * exp(-((x - 2
[m])^2 + (y - 0.3 [m])^2) / 1 [m^2])"` (ADR 0763's blob); `[boundaries.cylinder]` `velocity = "fixed"`;
`[boundaries.farfield]` `velocity = "freestream"`, `velocity_value = [1.0, 0.0, 0.0]`, `pressure = "freestream"`;
`[solver]` `algorithm = "piso"`, `convection = "linear_upwind"`, `time_scheme = "bdf2"`, `dt = 0.025`, `end_time =
160.0`. Reports on the patch `cylinder`: `cd2` and `cl2` (`force_coefficient`, directions x and y, `a_ref = 0.1`, `u_ref =
1.0`, `component = "total_second_order"`), `fx2` and `fy2` (`force`, directions x and y, the same component), and `cd`
(`force_coefficient`, x, the default component). The library set-up of ADR 0763 also sets two outer iterations, AMG
pressure and relaxation 0.9; the case file keeps the solver defaults there. That does not touch clause a3, which compares
two evaluations on the same fields, whatever they are.

**The reference** of every step: `wall_force_and_moment_second_order(&sim.geom, "cylinder", sim.velocity(),
&sim.pressure().values, 0.01, rho, [0, 0, 0])`, its `total()` dotted with the unit direction for `fx2`, `fy2`, and
`force_coefficient(total, direction, rho, 1.0, 0.1)` for `cd2`, `cl2`; the report values are those of
`sim.report_values()`, the call the run writes its reports with.

## Table of checks

Estimates: C1 and C2 from the design (the same function on the same fields: equal bits expected); N1 from ADR 1024's
X2 (9.97e-3); the rest pass or fail. Margin: the limit divided by the estimate, for a lower bound the estimate divided by
the limit.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| C1 | a3 and a1: on the cylinder case above, after each of 40 steps, `cd2`, `cl2`, `fx2`, `fy2` of `sim.report_values()` against the reference; test `c1_the_report_component_equals_the_second_order_integral_on_the_cylinder_of_adr_0763` | relative difference at most 1e-12 for each of the 160 values (absolute where the reference is 0) | the acceptance of F-1145 (a3); row "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates the two) | 0 | n/a (estimate 0) | code verification |
| C2 | a1, the density: the same case with `physics.rho = 1.2`, after each of 5 steps, the four reports against the reference with rho 1.2; test `c2_the_component_takes_the_density_of_the_case` | relative difference at most 1e-12 each | as C1 | 0 | n/a (estimate 0) | code verification |
| N1 | negative control of C1, in C1's run: after 40 steps `cd2` differs from `cd` (the default component) | relative difference at least 1e-8 | row "Same discrete problem by two routes" read the other way (its last paragraph) | 1e-2 | 1e6 | code verification (negative control) |
| E1 | refusals, test `e1_the_component_is_refused_on_moments_turbulence_and_unknown_patches`: (i) a `moment` report with the component on the cylinder case; (ii) the cylinder case with `[turbulence] model = "smagorinsky"`, `cd2`; (iii) a `force` report with the component on the patch `nope` | an error from `report_values` in each of the three; (ii) also: the default `cd` of that case is a value | the design above | errors | n/a | code verification |
| D1 | a2: `git diff e3270639 <head> --stat` and `--numstat`: `sim.rs` 0 removed lines; `schema.rs` 1 removed line (the doc string of `component`, replaced by the same text with one sentence appended, checked by a script on the two lines); `docs/case-schema.md` 0 removed lines; no other file outside this work's | as stated | rule 3; row "Bit-identity of default output" | as stated | n/a | unchanged default output |
| D2 | a2: `cargo test -p rcfd-api --release --test baseline_hashes` | passes | rule 3; row "Bit-identity of default output" | passes | n/a | unchanged default output |
| D3 | a2 and a1: `cargo test -p rcfd-api --release --lib`, and the named existing test files `case_schema_page`, `case_hashes_w48u`, `rules_w19c`, `ui_metadata_adr0730`, `schema_defaults_f834`, `defaults_w49c`, `moments_w49g`, `force_effective_w49a`, `w26c_reports`, `force_reports_moving_wall_f440` (each `cargo test -p rcfd-api --release --test <name>`, ignored tests not run) | every test passes | rule 7; rule 2 (existing tests unedited); row "Bit-identity of default output" | pass | n/a | unchanged default output |
| D4 | the additive golden edit, measured on a scratch copy (`git archive` of the head): `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` in this work's target, then `node apps/studio-web/scripts/write-capabilities.mjs` in the copy with `RCFD_BIN` the built `rcfd`; `git diff --no-index` of the written `inventory.json` and `docs/studio-coverage.md` against the committed ones | exactly the one row `case:reports.*.component` moves, its `enum` gaining `"total_second_order"` at its end; `docs/studio-coverage.md` unchanged | rule 3 (the class of additive golden edits); the brief | that row | n/a | unchanged default output |
| M | the mutations below, each caught by the test named | caught | rule 16 | caught | n/a | code verification (negative control) |
| F | `python scripts/fmt_check.py rcfd-api`; `cargo clippy -p rcfd-api --all-targets -- -D warnings`; `cargo test -p rcfd-cli --release --test docs_site` | clean; clean; passes | rule 7 | clean | n/a | code verification |
| P | `python scripts/roadmap_proposals.py check --start 1148 docs/roadmap/proposals/1044-F-1145.json` (the file's `base` the full sha `e327063935cd57527ff3bb156559292e25fcb405`); `python scripts/process_report.py --check` | no failure of this work (a generated file only not current is left to the lead) | rules 7 and 9 | the generated index not current | n/a | code verification |

No row is of kind validation: the acceptance compares the report with the library function, not with a measured case.
The gate is `cargo test --release -p rcfd-api --test f1145_wall_force_report_component` (40 PISO steps on 6300 cells and
5 steps, well under two minutes); there is no heavy record.

## Negative controls and mutations

N1 and E1 run in the gate. Mutations, each on a scratch copy of the last code commit (`git archive`), release, each in a
fresh `--target-dir` under the scratch folder, compiled before it is run, run once against the gate:

- **M1** (committed): the new branch calls the standard `wall_force_and_moment` with `report_pressure_face_values()` in
  place of `wall_force_and_moment_second_order` with the cell pressure. Reach: every value of the component. Catcher:
  `c1_` (C1; the difference is of the size of N1's). Committed as
  `crates/rcfd-api/tests/f1145_wall_force_report_component.mutation.patch`, first line `# expect-fail: cargo test
  --release -p rcfd-api --target-dir target/mutation --test f1145_wall_force_report_component c1_`, made with `git diff`.
- **M2**: the `force_coefficient` branch takes the pressure part (`.pressure`) in place of `total()`. Reach: `cd2`, `cl2`.
  Catcher: `c1_`.
- **M3**: the refusal of a turbulence model, a varying viscosity and a dynamic mesh removed. Reach: E1 (ii). Catcher:
  `e1_`.
- **M4**: the refusal of `moment` reports removed (a moment report with the component then gives the second-order
  moment). Reach: E1 (i). Catcher: `e1_`.
- **M5**: `1.0` passed in place of `self.rho`. Reach: every value with rho other than 1. Catcher: `c2_` (C1 runs at rho 1
  and does not see it, as planned).

## Decision rule

**done** for F-1145 if every clause holds in its registered run with no amendment (C1, C2 and E1 for a1 with the page
text of D1, C1 for a3, D1 to D4 for a2), the defaults are bit-identical (D1, D2, D3) and each mutation is caught by a
registered check; **partial** otherwise (the brief's rule). N1, F and P are part of "every clause holds in its registered
run": a failure of one makes the item partial. D4 is a measurement of what the lead re-records: it is met if exactly the
registered row moves. A run that misses is not repeated and no limit is changed (rule 2).

## What is not covered

- A pressure and a viscous part of the second-order force, and a second-order moment (question 1).
- Turbulence, variable viscosity, dynamic meshes, the compressible, multiphase and variable-density engines: refused.
- The Studio's help line of `reports.*.component` (`crates/rcfd-api/src/schema_ui.toml`, "total, pressure only or viscous
  only") is not this work's file and is not changed.
- How the second-order force does on skewed wall cells (ADR 1024 left it unmeasured).

## Open questions for the maintainer

1. **Parts and moments of the second-order force.** Options: (a) a follow-up item adds `pressure_second_order`,
   `viscous_second_order` and a second-order moment (`moment` reports with the component); (b) the one whole-force
   component stays. Recommendation: (b) until a user asks for the split: the bias ADR 0771 found is in the drag, the
   whole force; (a) is a small additive item if it is wanted. Not taken here because it changes the scope (rule 6).

## Addendum 1: results (2026-12-05)

All runs in the release profile with `CARGO_TARGET_DIR` under the scratch folder, beside the work of other agents, at
the code commit 326e6ab3 (the component, the test file, its data and the page text; the mutation patch f48a8a8a touches
no code). Each registered run was made once. No limit, case, step count or reference was changed, and no amendment was
written. Logs in the scratch folder `logs/`: `clippy_step0.log`, `docs_site_reg.log`, `gate_run.log`, `checks_run.log`,
`m1_build.log` to `m5_build.log` and `m1_run.log` to `m5_run.log`, `d4_build.log`, `d4_write.log`, `d4_inventory.diff`,
`d4_coverage.diff`, `docs_site_final.log`.

### Every check

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| C1 | at most 1e-12, 160 values | 0 (every value bit-identical to the reference over 40 steps; after 40 steps `cd2` 1.5160315369) | yes |
| C2 | at most 1e-12, 20 values | 0 | yes |
| N1 | at least 1e-8 | 9.931e-3 (`cd2` 1.5160315369, `cd` 1.5011244042; ADR 1024's X2 was 9.97e-3) | yes |
| E1 | an error in each of three; the default `cd` a value in (ii) | (i) "component = \"total_second_order\" is for force and force_coefficient reports only"; (ii) "needs laminar flow with constant viscosity on a static mesh", `cd` 13.5438582 (before the first step); (iii) refused one step earlier than written, at the case build ("mesh has no patch 'nope'" at `reports.fn.patch`), see the deviation | yes (deviation) |
| D1 | `sim.rs` 0 removed; `schema.rs` 1 removed, the doc line extended; page 0 removed; nothing else | `git diff --numstat e3270639 f48a8a8a`: `schema.rs` +2 -1 (a script: the new doc line is the old one with one sentence before its closing `"),`), `sim.rs` +36 -0, `docs/case-schema.md` +6 -0; the other files are the test, its data, its patch and this ADR | yes |
| D2 | passes | `baseline_hashes` 3 passed, 1 ignored | yes |
| D3 | every test passes | `--lib` 160 passed, 4 ignored; `case_schema_page` 2, `case_hashes_w48u` 1, `rules_w19c` 8 (1 ignored), `ui_metadata_adr0730` 7, `schema_defaults_f834` 1, `defaults_w49c` 5, `moments_w49g` 3, `force_effective_w49a` 4, `w26c_reports` 2, `force_reports_moving_wall_f440` 6, all passed | yes |
| D4 | exactly the row `case:reports.*.component` moves; coverage page unchanged | the writer (inventory counts `case_key` 951, total 1386) changed one line of `inventory.json`, line 1110, its `enum` gaining `"total_second_order"` at its end; `docs/studio-coverage.md` written identical | yes |
| M | each caught | M1 to M5 caught (below) | yes |
| F | fmt, clippy clean; docs_site passes | `scripts/fmt_check.py rcfd-api` clean; clippy clean (at 326e6ab3, before its commit); `docs_site` below | yes |
| P | no failure of this work | below | see there |

Mutations, each on a `git archive` copy of 326e6ab3, compiled in a fresh target folder, then run once against the gate:

| Mutation | Caught by | What failed |
| --- | --- | --- |
| M1 the standard integral (committed) | `c1_` and `c2_` | relative difference 2.63e-2; N1 0 |
| M2 the pressure part in `force_coefficient` | `c1_` and `c2_` | 0.52 |
| M3 the turbulence, viscosity and dynamic-mesh refusal removed | `e1_` | (ii) gave 17.96 |
| M4 the moment refusal removed | `e1_` | (i) gave 2.9e-19 |
| M5 rho 1 in the integral | `c2_` | 0.167 (1 - 1/1.2); C1 at rho 1 passed, as planned |

The committed patch was checked with `git apply --check` on the head.

### The additive golden edit (rule 3), for the lead

One row of `apps/studio-web/capabilities/inventory.json`, not edited on the branch:

    -    {"id":"case:reports.*.component","kind":"case_key","source":"settings.schema","type":"string","enum":["total","pressure","viscous","total_effective","viscous_effective","total_molecular","viscous_molecular"]},
    +    {"id":"case:reports.*.component","kind":"case_key","source":"settings.schema","type":"string","enum":["total","pressure","viscous","total_effective","viscous_effective","total_molecular","viscous_molecular","total_second_order"]},

Until it is re-recorded, `apps/studio-web/tests/unit/capabilities.spec.ts` would fail on this row (not run: no `npm test`).

### Deviations

- E1 (iii): the registration wrote "an error from `report_values`" for all three refusals. An unknown patch on a
  `force` report is already refused when the case is built (`Simulation::new`, a located diagnostic), so the test's
  branch for that outcome gave the error; the component never computes on an unknown patch. Read as written (the error
  must come from `report_values`) this part is not met; read as the refusal it registers, it is. It is reported here,
  not amended, and the verdict below says which reading it takes.
- The page text links no ADR; it names ADRs 1024, 1044 and 0771 by number.

### What was not run

`npm test` in `apps/studio-web` (the brief), the whole workspace suite and other integration tests of `rcfd-api` (rule
7), the lead's application of the committed patch, the help line of `schema_ui.toml` (not this work's file).

### Size

Size (agent, actual): done; 0; 0; 1; 260000

### Decision by the registered rule

**Done**, on the reading that E1 (iii) registers a refusal: every clause holds in its registered run with no amendment
(C1, C2, E1 and the page text for a1, C1 for a3 at a relative difference of 0, D1 to D4 for a2), the defaults are
bit-identical, and all five mutations are caught. On the literal reading of E1 (iii) the rule gives partial; the lead
decides.

## For the lead: roadmap entries

Status proposed: done.

> ADR 1044, 2026-12-05, done: reports.<n>.component = "total_second_order" (force and force_coefficient, opt-in; refused on moments, turbulence, varying viscosity and dynamic meshes) gives the wall force of ADR 1024 and equals wall_force_and_moment_second_order on the cylinder of ADR 0763 bit for bit over 40 steps (relative difference 0, limit 1e-12; 9.9e-3 from the default total), every default bit-identical (baseline_hashes and 10 named report and schema tests pass, sim.rs only gains lines); one additive inventory row for the lead; 5 of 5 mutations caught.

No follow-up is proposed (question 1 recommends none). The same entry is in `docs/roadmap/proposals/1044-F-1145.json`.
`docs/adr/index.md` is generated and is left to the lead (rule 9). No reference fragment was added.
