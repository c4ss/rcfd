# ADR 0873: F-405 registration: the subcommand rcfd solid, the MCP tools solid_check and solid_run, and the additive edits of the help and tool-list goldens

Status: **REGISTERED 2026-11-29, written before any code of F-405 and before any run of its checks.** Before this text no
library, CLI, MCP or test code of F-405 was written, nothing was built or run, and no file of the repository was changed.
Results go in addenda at the end; nothing above them is changed afterwards. Written by Claude Opus 5.5 (`claude-opus-5-5`),
as a background agent of the lead.

It answers the brief `docs/adr/briefs/f405-solid-cli-and-mcp-tools.md` ([the file](briefs/f405-solid-cli-and-mcp-tools.md))
and follows [docs/process/agent-rules.md](../process/agent-rules.md), version 6. Branch `f405-solid-cli-and-mcp-tools` from
5cae2569, scratch `w49i-work/f405-solid-cli-and-mcp-tools-scratch`. It carries out the stub
[ADR 0308](0308-solid-cli-subcommand-and-mcp-tools.md) (SI-18 of [ADR 0290](0290-structural-solver-intermediate-tier-plan.md),
decision N2) and the clause that [ADR 0780](0780-f842-registration-inertia-and-retry-in-the-solid-case-output.md) question 1,
option (c), moved here.

## What is asked

Roadmap item F-405 (deps F-403, F-386, F-435, F-973, all done), the binding acceptance, read with a script:

> Every limit not stated here is registered in the ADR before the run. NEEDS THE MAINTAINER'S APPROVAL of two golden edits before it starts. rcfd solid <file> runs a solid case file and writes the files and the report of the library entry with the same bytes; --check validates without solving; exit codes and located errors follow the existing subcommands (an unknown key exits non-zero with the key and the line). The MCP tools solid_check and solid_run return the validation result and the JSON report of the same run. The CLI help golden and the MCP tool-list golden change by exactly the added subcommand and the two added tools (the diff is listed in the addendum for the maintainer); every other golden, the hash tables and the flow-case behaviour are unchanged; the coupled run of ADR 0307 is reachable only through the library until a further decision. Amended 2026-11-25: the summary of rcfd solid also shows the inertia and the retry flag of every accepted increment, with a warning when an accepted state has nu > 0, once the case file reports increments (F-973); moved here from F-842 by the maintainer's answer of that day to ADR 0780 question 1, option (c).

The approval it names is given: the item's note records the maintainer's instruction of 2026-11-29, taken by the lead as
the approval of the two golden edits (decision N2 of ADR 0290); the golden files are re-recorded by the lead, not here.

Clauses: **a1** `rcfd solid <file>` runs the file and writes the files and the report of the library entry with the same
bytes; **a2** `--check` validates without solving; **a3** exit codes and located errors as the existing subcommands give
them (an unknown key exits non-zero with the key and the line); **a4** `solid_check` returns the validation result;
**a5** `solid_run` returns the JSON report of the same run; **a6** the CLI help golden and the MCP tool-list goldens change
by exactly the added subcommand and the two tools, the diff in the addendum; **a7** every other golden, the hash tables and
the flow-case behaviour unchanged; **a8** the coupled run of ADR 0307 not reachable from the CLI or the tools; **a9** the
summary shows the inertia and the retry flag of every accepted increment, with a warning when an accepted state has
nu > 0. From the brief: every analysis table of the file reachable (static, modal, the intermediate and advanced tables,
`[nonlinear]`), the exit-code catalogue lists every code, `docs/mcp-tools.md` and the help text, no solver default changes.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, whole; ADR 0308 and ADR 0840 whole; `docs/solid-case-file.md` whole;
ADR 0780 (findings, design D1 to D4, question 1 and the answer); ADR 0290 decision N2; ADR 0783 (finding 5, the CLI help
golden, and its addendum on the additive edit); ADR 0784 (findings 4 and 5, the checks G1 to G3, the count pins of its
addendum); ADR 0307's head. Of `crates/rcfd-api/src/solid_case.rs`: `SolidCase` (line 490) and `parse_toml_in` (713),
`load` (784), `SolidSetup` (515), `CaseRun` (613), the run structs and their `report` and `written` fields,
`run_solid_case_file` (1933), `write_report_any`, `run_solid_case_any` (2014), the `table()` names of the analysis enums,
`NonlinearSetup` (2663), `run_nonlinear` and `nonlinear_report` (2857 to 2940), `write_part2`; `collect_errors` and the
`Diagnostic` display of `case.rs`; `LoadStep` and `NewtonOptions::indefinite_retry` of `rcfd-fem/src/nonlinear.rs` (1248,
1444 to 1473); of `crates/rcfd-cli/src/main.rs` the head, `USAGE`, `dispatch`, `load_case`, `cmd_validate`; the help test
of `crates/rcfd-cli/tests/cli.rs`; of `crates/rcfd-mcp/src/lib.rs` the head, `SESSION_ONLY`, `tools()` (the descriptors of
`check_case_headless` and `run_headless`), `create_project_tool`, `validate_args`, `all_tools`, `tool_list`, `call_tool`,
`dispatch` (to `run_headless`); `policy.rs` and `main.rs` whole; `sandbox_path` and `run.check` of
`crates/rcfd-api/src/service.rs`, its `code` module; the head of `crates/rcfd-mcp/tests/common/mod.rs`,
`default_f1.rs` (the golden test) and the heads of `design_uq_sobol_f339.rs`, `golden_every_tool_f1001.rs` and
`project_list_f270.rs`; the names in both tool-list goldens (script); `errors_catalogue_adr0730.rs` lines 1 to 170 and the
CLI exit codes of `crates/rcfd-api/src/errors.rs`; `helpCapabilities`, `commandNames` and `FLAG` of
`apps/studio-web/tests/support/capabilities.ts`; `docs/mcp-tools.md` (conventions, the tool list, the study tools, project
mode); the case files of `crates/rcfd-api/tests/solid_cases/` and `solid_cases_si/` (their tables, by a script) and the
case builders of `f616_superelement_case.rs` (lines 55 to 100). Bytes read: about 330 000.

## Findings of the reading (before any code)

1. **The library entry has every analysis.** `run_solid_case_any(path, out_dir)` loads and builds the case, then runs a
   reduction, a host with superelements, or the analysis of the table the case has (ADR 0872's tables, ADR 0869's, ADR
   0866's, ADR 0863's, `[nonlinear]`), else `run_solid_case_file` (static or modal). It writes every file into `out_dir`
   (else the case file's folder) and puts the paths it wrote into the report's `outputs`, by `dir.join(name)`; the report
   file is `serde_json::to_string_pretty` of the report. Every run struct holds `report` and `written`. So a subcommand
   that calls it with the same path and the same `out_dir` string writes the same bytes, and a comparison of two runs has
   to give both the same output folder string (the paths are in the report).
2. **Errors are diagnostics with key and line, from three places.** `SolidCase::load` (read, TOML, schema: an unknown key
   is `unknown setting '<k>' (known: ...)` at its dotted path, with its line), `build` (the model: a negative modulus is
   refused at `materials.<name>`, ADR 0840 amendment 1) and the run (a driver failure at `nonlinear`, a file that cannot be
   written at `output.vtu` or `output.report`). The entry returns all three as one `Vec<Diagnostic>`; to tell an invalid
   case from a failed run, the subcommand loads and builds first.
3. **The exit codes of `rcfd`** are 0 to 8 (`main.rs` head and the `EXIT CODES` block), and the catalogue test reads every
   `: u8 = ` constant and `ExitCode::from(` of `crates/rcfd-cli/src` (`errors_catalogue_adr0730.rs` line 117). The flow
   subcommands give 3 for an invalid case (`load_case`, `cmd_validate`), 1 for a runtime or I/O failure and 2 for a usage
   error. Those three suffice: **no new exit code** is needed, and the catalogue gains none.
4. **The inertia is in the result, not in the report.** `LoadStep::inertia` (`Option<usize>`) and `LoadStep::retried`
   are set only with `NewtonOptions::indefinite_retry`, which the case file has no key for (the opt-in is F-842, todo; ADR
   0780 D1). The report of `[nonlinear]` lists the increments without them (`nonlinear_report`). The subcommand gets the
   `NonlinearRun` from `run_solid_case_any` (`CaseRun::Nonlinear`), so it can show both fields of every accepted increment
   from `result.steps` without a change of the library; with no opt-in in the file both are always "not computed" and
   `false`, and no file can give nu > 0 today. The warning is then reachable only through a function given the records,
   which a unit test checks as ADR 0780 W1 registered it.
5. **The CLI help golden** is not a file under `crates/rcfd-cli/tests`: it is `apps/studio-web/capabilities/inventory.json`,
   generated from `rcfd --help` and the MCP tool lists by `npm run capabilities` (ADR 0783 finding 5). It holds the MCP
   tools too. **The MCP tool-list goldens** are `crates/rcfd-mcp/tests/golden/tools_list_default.json` (35 tools, read by
   `default_f1.rs`) and `tools_list_project_f270.json` (74 entries, read by `project_list_f270.rs` and
   `golden_every_tool_f1001.rs`). As in ADR 0784 finding 4, tests hold counts of the live lists; 25 test files and the
   unit tests of `rcfd-mcp` read the list (`tools/list` or `tool_list()`, searched). On this branch the tests that compare
   the list with a golden or hold its length fail by design until the lead re-records; they are run once and reported,
   not edited (the brief).
6. **The existing check and run pair** is `check_case_headless` (class `read`) and `run_headless` (`write_files`); both
   stay with `--project` (they are not in `SESSION_ONLY`). File access goes through `Service::sandbox_path`, which refuses
   `..` and paths outside the root with 1004. A solid case names files of its own: `mesh.file` and
   `superelements.<name>.file` (read, relative to the case file) and `output.vtu`, `output.report`, `reduction.file`,
   `rotating.table` (written, relative to the output folder). A tool has to check each against the sandbox; the library
   does not.
7. **ADR 0307's `[solid]` table does not exist**: the flow schema has no key `solid` (`schema.rs`, searched). A flow case
   is refused by the solid reader at its first unknown key, and `rcfd run` refuses `[solid]` as an unknown setting. No
   path of the CLI or the tools reaches a coupled run, and this item adds none.

## Design

No file of `rcfd-api`, `rcfd-fem` or any other solver crate changes; no default changes.

### D1. `rcfd solid` (`crates/rcfd-cli/src/cmd_solid.rs`, one `mod` line and one table line in `main.rs`)

`rcfd solid <case.toml> [--out <dir>] [--check] [--json]`. Exactly one positional (else exit 2); `--out` without a
value is exit 2; any other `--` argument is exit 2 naming it.

1. `SolidCase::load(path)` then `build()`. A diagnostic of either: each is printed to standard error as
   `<path>: <diagnostic>` (the display of `Diagnostic`: `line <n>: <key>: <message>`), exit **3**.
2. `--check`: nothing more is done (no solve, no file). Standard output `<path>: ok (<analysis>, <n> nodes, <e>
   elements)`, exit 0. `<analysis>` is the analysis of the built setup (D3).
3. Else: `--out` given, the folder is made (`create_dir_all`; a failure is exit 1) and the run is
   `run_solid_case_any(path, Some(out))` with the `--out` string as given; without `--out`, `run_solid_case_any(path,
   None)`. Its diagnostics: printed as in 1, exit **1** (the case was valid, the run or a file failed). Else exit 0 and
   the summary (D2) on standard output, the warnings on standard error.
4. `--json`: instead of the text of 1 to 3, one JSON line on standard output: for `--check` the value of D4's
   `solid_check`; for a run `{"ok": true, "exit_code": 0, "analysis", "report", "written", "warnings"}` (`written`: the
   paths of the run's `written` in order, `warnings` the strings of D2) or `{"ok": false, "exit_code": 1 or 3,
   "diagnostics": [{path, line, message}]}`. The exit code is the same as without `--json`.

### D2. The summary (ADR 0780 D3 and D4, F-405 clause a9)

Line 1: `<path>: <analysis> (<n> nodes, <e> elements)`. For a `[nonlinear]` run, one line per entry of
`result.steps` (the accepted increments) in order, `k` counted from 1:
`increment <k>: step <s>, load factor <lambda>, halvings <h>, iterations <i>, inertia <nu>, retried <true|false>`, where
`<lambda>` is Rust's shortest round-trip form of the `f64`, `<i>` the number of energies (as the report's
`iterations`), and `<nu>` the integer, or `not computed` when the run had no opt-in (`indefinite_retry` false), or
`unknown` when it had the opt-in and the record is `None`. Then `wrote <file>` for every file of `written`, in order.
Warnings, each on standard error prefixed `warning: `, in the order of the increments, the texts of ADR 0780 D3: for
`Some(nu)` with `nu > 0`, `increment <k> (load factor <lambda>): the accepted state has inertia nu = <nu> > 0, the
equilibrium is not shown to be stable (ADR 0719 D2)`; with the opt-in and `None`, `increment <k> (load factor <lambda>):
the inertia of the accepted state could not be determined (ADR 0719 D2)`; nothing for `Some(0)` or without the opt-in.
The warnings are made by one function of the records `(load_factor, inertia, retried)` and the opt-in, so its cases are
checked by a unit test (W1) though no case file can reach `nu > 0` (finding 4).

### D3. The analysis name

Of a built `SolidSetup`, in the order `run_solid_case_any` takes them: `reduction`; `superelements`; the `table()` of
`time_random`, `advanced`, `dynamic`, `intermediate`; `nonlinear`; else `static` or `modal` (`[analysis] type`).
(The Coriolis option's table is `rotating`, as `Part2Analysis::table` names it.)

### D4. `solid_check` and `solid_run` (`crates/rcfd-mcp/src/solid.rs`, two entries in `tools()`, two arms in `dispatch`)

Both sit in `tools()` right after `design_sobol`, in the order `solid_check`, `solid_run`, so they are in the list
without a project before `render_image` and `create_project`, and with `--project` (not in `SESSION_ONLY`) after
`design_sobol` and before the project tools, with the same descriptors. They are not service methods: the server calls
the library, as `design_uq` does (ADR 0784), so the service's method list does not change.

- `solid_check {path}`, class `read`, `additionalProperties` false, `path` required: `path` through `sandbox_path`
  (1004 outside), the case loaded and built (D1 step 1), and each file the case reads (`mesh.file` with `mesh.source =
  "file"`, every superelement's `path`) checked by `sandbox_path` (1004 naming the key). The result is a tool result,
  not an error: `{"ok": true, "exit_code": 0, "analysis", "mesh": {"nodes", "elements"}, "diagnostics": []}` or
  `{"ok": false, "exit_code": 3, "diagnostics": [{path, line, message}]}`, so the exit code is the one `rcfd solid
  --check` gives.
- `solid_run {path, out_dir?}`, class `write_files`: as `solid_check`, then every file the run would write
  (`out_dir.join(name)` of `output.vtu`, `output.report`, `reduction.file` and the Campbell `table` of `[rotating]`,
  plain or with `coriolis`; `out_dir` defaults to the case file's folder) through `sandbox_path` (1004 naming the key,
  nothing written), then `run_solid_case_any(path, Some(out_dir))`. A refused case is the error 1003 (`VALIDATION`) with
  `data.diagnostics`; a failed run is -32000 (`INTERNAL`) with `data.diagnostics`; else `{"ok": true, "analysis",
  "report", "written"}` with the report as the library made it (with `outputs`) and the paths written. No new error
  code: 1003, 1004, -32000, -32602 and 1100 are in the catalogue.

### D5. Help text, documentation

Six lines in `USAGE` after the entry of `duct-modes` (only added lines):

    solid <case.toml> [--out <dir>] [--check] [--json]
                               run a solid case file (docs/solid-case-file.md) as the library entry
                               run_solid_case_any does: its files into --out (default: the case file's folder) and
                               a summary on stdout, with each nonlinear increment's inertia and retry flag;
                               --check validates and builds without solving; --json prints the result as JSON;
                               exit 3 for an invalid case, 1 for a failed run or file

`docs/mcp-tools.md`: two rows of the tool list after `design_sobol`, the counts of its project-mode sentences raised by
two, and a section "Solid case tools". `docs/solid-case-file.md`: its sentence "There is no CLI subcommand or MCP tool for
it yet" becomes a sentence naming them (the topic page, rule 9).

## Checks (rule 14)

Release profile. New tests: `crates/rcfd-cli/tests/solid_cli_f405.rs` (the `rcfd` binary and the library in the test's
process), unit tests in `crates/rcfd-cli/src/cmd_solid.rs` (run by `cargo test -p rcfd-cli --release --bins`, the crate
has no library), `crates/rcfd-mcp/tests/solid_tools_f405.rs` (an in-process `McpServer`, and the `rcfd-mcp` binary for
the lists). **The registered cases** (one per analysis family of the file), each copied byte for byte into a fresh
folder of the test (with the mesh file it names): static `solid_cases/cantilever_hex8.toml` and, with a mesh file,
`gmsh_uniaxial.toml`; modal `bar_hex8.toml`; of `solid_cases_si/`: `buckling_column`, `prestressed_beam_tension`,
`rotating_bar`, `cyclic_ring`, `harmonic_bar_tip`, `transient_bar`, `nonlinear_tolerances`, `direct_harmonic_bar`,
`visco_relaxation_cube`, `fatigue_cantilever`, `coriolis_block`, `random_bar_force`; and the part case and host case of
`f616_superelement_case.rs` (`box_text(0.0, true, false, reduction tail to "a.cms")` and `box_text(0.5, false, true,
superelement "half" of "a.cms" on "xmin")`, written by the test, the part case run first): 17 cases. **The library run**
of a case is `run_solid_case_any(case, Some(out))`; between runs the folder `out` is renamed, so every run of a case is
given the same `out` string.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B1 | a1 | `rcfd solid <case> --out <out>` against the library run, each of the 17 cases | exit 0; the same file names in `out`; every file byte-identical; 17 of 17 | acceptance of F-405 (the same bytes); finding 1 | 17 of 17 | exact | code verification |
| B2 | a1 | `rcfd solid <case>` without `--out` (the host case, in its folder) against the library run with `None` | the same files beside the case, byte-identical | acceptance of F-405; D1 step 3 | equal | exact | code verification |
| B3 | a1, a9 | the summary of B1 for `nonlinear_tolerances` and `cantilever_hex8` | line 1 as D2; for the nonlinear case one increment line per report increment, its step, load factor, halvings and iterations those of the report's, `inertia not computed, retried false`; no increment line for the static case; one `wrote` line per file; no `warning:` on standard error | D2; ADR 0780 D4 | as stated | exact | code verification |
| W1 | a9 | unit test of the warning function: records with inertia `Some(0)`, `Some(1)`, `Some(21)`, `None`, with and without the opt-in | with the opt-in: none for 0, the first text of D2 for 1 and 21, the second for `None`; without: none; the increment line's inertia field `0`, `1`, `21`, `unknown`, and `not computed` without | ADR 0780 D3, W1 | as stated | exact | code verification |
| C1 | a2 | `rcfd solid <case> --check --out <out>` of each of the 17 cases | exit 0; standard output `<path>: ok (<analysis>, <n> nodes, <e> elements)` with the analysis of D3 and the counts of the report's `mesh`; `out` not made and no file added to the case's folder | acceptance of F-405 (validates without solving); D1 step 2 | as stated | exact | code verification |
| E1 | a3 | refusals of `rcfd solid`, with and without `--check`, on copies of `cantilever_hex8.toml`: (i) a line `colour = "red"` added under `[mesh]`; (ii) the line of `youngs_modulus` removed; (iii) `youngs_modulus = -1.0` | exit 3; standard error holds `line <n>: <key>:` with (i) `mesh.colour` and `unknown setting` at the line of the added text, (ii) `materials.steel.youngs_modulus`, (iii) `materials.steel`, each at the line the text gives; no file written | acceptance of F-405 (the key and the line); finding 2 | as stated | exact | code verification |
| E2 | a3 | a run that fails: the cantilever with `output.vtu = "missing/result.vtu"` (a folder that does not exist), with `--out` | `--check` exit 0; the run exit 1, standard error naming `output.vtu` with its line | D1 step 3; finding 3 | as stated | exact | code verification |
| E3 | a3 | usage: no file; two files; `--out` without a value; `--frobnicate` | exit 2 each, nothing written | D1 | as stated | exact | code verification |
| J1 | a1, a4 | `--json`: `--check --json` of the 17 cases and of E1 (i); the run `--json` of `nonlinear_tolerances` | `--check --json` equal (as JSON values) to `solid_check` of the same file (T1, T3); the run's `report` equal to the library report file read as JSON, `written` the library's paths, `warnings` empty | D1 step 4; D4 | equal | exact | code verification |
| T1 | a4 | `solid_check {path}` of the 17 cases (a server with the test folder as root) | `ok` true, `exit_code` 0, `analysis` as C1, `mesh` the report's counts, `diagnostics` empty; no file written | acceptance of F-405; D4 | as stated | exact | code verification |
| T2 | a5 | `solid_run {path, out_dir}` of the 17 cases, `out_dir` the absolute `out` string of the library run | `ok` true; `report` equal (as a JSON value) to the library run's report; `written` its paths; every file of `out` byte-identical to the library run's; 17 of 17 | acceptance of F-405 (the report of the same run); finding 1 | 17 of 17 | exact | code verification |
| T3 | a4, a5 | the refusals of E1 and E2 through the tools | `solid_check`: `ok` false, `exit_code` 3, a diagnostic with E1's key and line (E2: `ok` true); `solid_run`: error 1003 with E1's diagnostic in `data.diagnostics`, E2 -32000 naming `output.vtu`; no file written | acceptance of F-405; D4 | as stated | exact | code verification |
| T4 | a5 | the sandbox: `path` `../x.toml`; `out_dir` `../out`; a case with `output.vtu = "../evil.vtu"`; a case whose `mesh.file` is `../outside.msh` | 1004 each, naming the path or the key; no file written outside or inside the root | finding 6; D4; the code of `sandbox_path` | refused | exact | code verification |
| T5 | a4, a5 | permissions and descriptors: a read-only server; `tools/list` | `solid_check` allowed, `solid_run` denied 1100 with no file; `solid_check` class `read`, `solid_run` `write_files` (`needsApproval` true), both `additionalProperties` false, required `["path"]`; unknown argument -32602 | D4; the permission model (F-091) | as stated | exact | code verification |
| X1 | a8 | ADR 0307 not reachable: a flow case (`crates/rcfd-cli/tests/cli.rs` `CASE`) with a table `[solid]` (`case = "beam.toml"`) | `rcfd solid` exit 3 with a diagnostic at `solid` and its line; `solid_check` `ok` false at `solid`; `solid_run` 1003; `rcfd run --check-only` of it exit 3 naming `solid` | finding 7; acceptance of F-405 | as stated | exact | code verification |
| G1 | a6 | the list without a project (binary, with no argument, `--root .` and `--read-only`): `solid_check`, `solid_run` and `create_project` taken out | byte for byte the golden `tools_list_default.json`, in order; the two right after `design_sobol` | rule 3 (additive class); acceptance of F-405 | equal | exact | unchanged default output |
| G2 | a6 | the list with `--project` (binary) | the two entries byte-identical to G1's and right after `design_sobol`; with them taken out, every entry is in `tools_list_project_f270.json` and byte-identical to it (the property of `golden_every_tool_f1001`) | rule 3 (additive class) | equal | exact | unchanged default output |
| G3 | a6, a7 | scratch copy of the final commit with the additive edit applied (the two entries added to each tool-list golden after `design_sobol`, every count pin of the list raised by two): the tool-list test files of finding 5 and the `rcfd-mcp` unit tests; a script on the goldens before and after | all pass; each golden: every earlier entry byte-identical and in order, 2 added, 0 changed, 0 removed | rule 3; ADR 0784 G3 | pass | exact | unchanged default output |
| G4 | a6 | the help (not a test): `git diff 5cae2569 -- crates/rcfd-cli/src/main.rs`; and `helpCapabilities` of the repository run on the old and new `rcfd --help` | no removed line; added: one `mod`, one table line, the six lines of D5; the inventory's help entries: 4 added (`cli:rcfd solid` and its `--out`, `--check`, `--json`), 0 removed, 0 changed | rule 3 (additive class); ADR 0783 finding 5 | as stated | exact | unchanged default output |
| K1 | a3 | `cargo test -p rcfd-api --release --test errors_catalogue_adr0730`, unedited | pass (no new code, finding 3) | brief; ADR 0730 T8 | pass | exact | code verification |
| L1 | a7 | unedited existing tests: `rcfd-cli` `--bins` and `cli`, `duct_modes_f451`, `ui_cli_adr0730`; `rcfd-mcp --lib` and the 25 tool-list test files of finding 5 (run once on the branch); `baseline_hashes` | pass, except the tests that compare the list with a golden or hold its length, each failing only at that assertion (reported with its message) | rule 3; the brief (a golden's test fails on its diff alone) | as stated | exact | unchanged default output |
| L2 | - | fmt and clippy (`-D warnings`, `--all-targets`) of `rcfd-cli` and `rcfd-mcp`; `docs_site`; `roadmap_proposals.py check` of the proposal; `process_report.py --check` | clean; pass (only a generated file not current may fail the last) | rule 7; rule 9 | pass | exact | code verification |

No shared solver file is touched; `baseline_hashes` is run because the brief's list names it.

### Negative controls and mutations (rule 16)

Controls: the unchanged cantilever is accepted in E1, T3 and T4 before each changed copy (each refusal can pass); in B1
one library run with another `out` string differs from the CLI's report bytes (the comparison sees the paths); T5's
read-only server runs `solid_check` (the denial is not of both). Mutations, on a scratch copy of the final commit, each
restored afterwards, the named test file run once with `--target-dir target/mutation`:

| Id | Mutation | Must fail |
|---|---|---|
| MU1 | `rcfd solid` runs `run_solid_case_file` in place of `run_solid_case_any` | B1 (every family but static and modal refused) |
| MU2 | a diagnostic of `load` or `build` gives exit 1 in place of 3 | E1 |
| MU3 | the warning given for `nu >= 0` | W1 |
| MU4 | `solid_run` drops `out_dir` (the files go to the case's folder) | T2 |
| MU5 | `solid_check` loads and does not build | T3 (E1 (iii) accepted) |
| MU6 | the sandbox check of the output names left out | T4 |
| MU7 | `--check` runs the case | C1 (`out` made) |
| MU8 | the increment lines left out of the summary | B3 |

MU2 is committed as `crates/rcfd-cli/tests/solid_cli_f405.mutation.patch`, first line
`# expect-fail: cargo test --release --target-dir target/mutation -p rcfd-cli --test solid_cli_f405 e1_refusals_exit_codes_and_located_errors`,
the name of the test of E1.

## Size

Size (agent): done; 0; 1; 2; 330000

(Expected done; no further registration; one heavy run, the mutations' and G3's builds; two questions, Q1 and Q2.)

## Decision rule

**done** for F-405 if B1 to B3, W1, C1, E1 to E3, J1, T1 to T5, X1, G1, G2, G3, G4, K1, L1 and L2 hold and MU1 to MU8 are
each caught; the failures L1 allows are the golden diffs the brief expects and the lead re-records, and G3 shows they
are exactly that. **partial** otherwise, naming the check that missed or did not run. A missed limit is held as a
`*_known_miss` record with its number (rule 2).

## Not covered

- A case file that reaches `nu > 0` (or any inertia): the file has no opt-in for `indefinite_retry` until F-842 (ADR 0780
  D1); the summary shows the fields from the result and the warning is checked on records (W1).
- A solid run as a project run: `start_run` of a solid case already makes one (F-990, ADR 0840) and stays as it is;
  `solid_run` runs in the server process and writes files only (Q1).
- A structural results view beyond `show_view`'s layout (Q2); the Studio's capability files (`inventory.json`,
  `coverage.json`, `docs/studio-coverage.md`): their rows are given to the lead in the addendum; the Studio's tests are
  not run (the brief).

## Open questions for the maintainer

- **Q1. `solid_run` with `--project` (scope).** (a) as registered: the tool stays in the project list with the class
  `write_files`, runs in the server process and writes into the folder it is given (the case's folder by default), and a
  project run of a solid case is `start_run` (F-990); (b) with `--project`, `solid_run` becomes a project run (a run
  folder, the runner, the journal), a new item; (c) `solid_run` is left out of the project list. Recommendation: (a),
  since `start_run` already gives the project run and `check_case_headless` and `run_headless` are kept the same way. Not
  taken here (scope, rule 6); built as (a), which changes nothing else.
- **Q2. A structural results view beyond the structural layout (scope).** (a) none now: `show_view`'s structural layout
  (ADR 0840 D5) shows the stored fields and the report of a project run; (b) a new item for views of the other analyses
  (mode shapes, Campbell tables, increments). Recommendation: (a) until a run of those analyses is a project run.

## Amendment 1 (2026-11-29): the set-up of G2

Written after the registered run of `solid_tools_f405` (commit 9ab932a0) and before any corrected run; nothing above is
changed. In that run T1, T2, J1, T3, T4, T5 and X1 held, and in `g1_g2_the_lists_are_the_goldens_with_the_two_tools`
the G1 assertions (all three server argument sets) held before G2 failed at its first kept session tool:
`design_run_operating_map` has `_meta."rcfd/access"` `execute` live and `write_files` in the project golden. The set-up
was defective, not the code: the registration called "every entry byte-identical to the project golden" the property
of `golden_every_tool_f1001`, but that test compares bytes only for the golden's entries after the first 52 (the list of
7c960bb), whose live forms differ by the changes `project_list_f270.rs` takes off one by one (the class `execute` of the
three tools of ADR 0196 among them). The record stays as the ignored test
`g1_g2_the_lists_are_the_goldens_with_the_two_tools` (rule 2) with this reason.

The corrected G2, a new test `g2_project_list_after_amendment_1` in the same file, limits fixed here: with `--project`
(binary) (a) `solid_check` and `solid_run` sit right after `design_sobol` and are byte-identical to the entries of the
list without a project; (b) with them taken out, every live name is in `tools_list_project_f270.json`; (c) every entry of
that golden after its first 52 is the live entry of its name, byte for byte; (d) every live tool that
`tools_list_default.json` holds is that golden's entry byte for byte, except `_meta."rcfd/access"` `execute` for
`design_run_study`, `design_evaluate` and `design_run_operating_map` (ADR 0196 B). Source: rule 3 (additive class); ADR
0784 G2; ADR 0841 D3. The rest of the project list stays G3's (the existing list tests with the additive edit). No other
row, limit or the decision rule changes; the decision rule reads G2 as this corrected G2.

## Amendment 2 (2026-11-29): part (c) of the corrected G2 holds an index of the golden

Written after the G3 run on the scratch copy of 2a8f0d50 and before any corrected run; nothing above is changed. On
the branch `g2_project_list_after_amendment_1` held (60 live tools, 22 golden entries after 52 compared, 19 kept session
tools). In G3, with the additive edit applied (the two entries in the project golden at index 34), it failed at (c):
`pg[52..]` then starts two entries earlier (`cancel_run` against the live `export_view` place), so the test itself holds
an index that the additive edit moves, as the existing tests hold their counts. That is a defect of the set-up of (c),
not of the code. The record stays as the ignored test `g2_project_list_after_amendment_1` (rule 2). The corrected test
`g2_project_list_after_amendment_2` takes `solid_check` and `solid_run` out of the golden before it slices (c) at 52, so
it holds both before and after the lead's re-recording; parts (a), (b) and (d) and every limit are unchanged. It is run
once on the branch and once in G3.

## Addendum 1: results (2026-11-29)

Written after the runs; nothing above is changed. Release profile, `CARGO_TARGET_DIR` in the scratch folder, 8 build
jobs, other agents on the machine. Commits: 9bd12f6d (this registration), 9ab932a0 (the code, tests and pages),
57788dea (amendment 1), 2a8f0d50 (the corrected G2 of amendment 1), e8e99947 (amendment 2), dbf0dc93 (the test of amendment 2),
87adc64e (the committed mutation), then this addendum and the proposal.
Deviations: `cargo fmt` (a write) before each code commit; the code and tests were compiled with `--no-run` before the
first code commit (not a check). Each registered run was made once; each corrected G2 test was run once on the branch
after the amendment that registers it, and amendment 2's once more in G3.

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| B1 | 17 of 17 byte-identical | 17 of 17 (exit 0, the same names, every file byte-identical); the control (another `out` string) differs in its report | yes |
| B2 | the same files beside the case | 2 files beside the host case, byte-identical | yes |
| B3 | the summary of D2 | as registered for all 17 (one increment line per report increment for `nonlinear_tolerances`, each `inertia not computed, retried false`; none elsewhere; one `wrote` line per file; no warning) | yes |
| W1 | the texts of D2 | as registered (`cargo test -p rcfd-cli --release --bins`: 1 passed) | yes |
| C1 | exit 0, the ok line, nothing written | 17 of 17 | yes |
| E1 | exit 3 with key and line | (i) `line 6: mesh.colour: unknown setting`, (ii) `line 20: materials.steel.youngs_modulus:`, (iii) `line 20: materials.steel:`, with and without `--check`; nothing written | yes |
| E2 | `--check` 0; the run 1 at `output.vtu` | `--check` 0; the run exit 1, `line 50: output.vtu:` | yes |
| E3 | exit 2, nothing written | 4 of 4 | yes |
| J1 | `--check --json` equal to `solid_check`; the run's report, paths, no warning | 17 of 17 equal (in `solid_tools_f405`); the run's `--json` as registered (`j1_run_json`) | yes |
| T1 | the check of the 17 | 17 of 17 as registered, nothing written | yes |
| T2 | the report and files of the 17 | 17 of 17: the report equal to the library's, the paths, every file byte-identical | yes |
| T3 | the refusals through the tools | E1 (i) to (iii) and X1: `ok` false, exit 3, the key and the line; `solid_run` 1003 with them; E2: the check ok, the run -32000 at `output.vtu` line 50; nothing written | yes |
| T4 | 1004, nothing written | 6 of 6 calls 1004 naming the path or the key (`../x.toml` twice, `../out`, `output.vtu`, `mesh.file` twice); no file in or outside the root; the control ran | yes |
| T5 | permissions and descriptors | as registered | yes |
| X1 | not reachable | `rcfd solid` exit 3 at `line 20: solid:`; `rcfd run --check-only` exit 3 naming `solid`; the tools as in T3 | yes |
| G1 | the default golden byte for byte, the two after `design_sobol` | as registered for the three argument sets (asserted before G2 in the same test) | yes |
| G2 (registered) | every project entry byte-identical to the project golden | failed at `design_run_operating_map` (class `execute` live, `write_files` in the golden): a defective set-up, amendment 1 | **no** (set-up) |
| G2 (amendment 1) | (a) to (d) | held on the branch (60 live tools, 22 golden entries after 52, 19 kept session tools); in G3 its part (c) failed on its own index of the golden, amendment 2 | yes on the branch |
| G2 (amendment 2) | (a) to (d), (c) without the two | held on the branch and in G3 | yes |
| G3 | the list tests pass with the additive edit; the edit additive | each golden: 2 entries added at index 34, every earlier entry byte-identical and in order, 0 changed, 0 removed (35 to 37 entries, 32179 to 33725 bytes; 74 to 76 entries, 70694 to 72240 bytes). With 19 literals raised by two, the first pass: `--lib` (18 passed), `default_f1` (2), `design_uq_sobol_f339` (11), `golden_every_tool_f1001` (1), `project_runs_w48f` (3), `project_w48f` (10), `tool_list_f275` (8), `tool_list_adr0730` (2) passed; `project_list_f270` failed at three index pins not yet raised (`golds[54]`, `golds[55..]`, `truncate(55)`) and passed with them; `solid_tools_f405` failed at amendment 1's G2 (c) and passed (5, 2 ignored) after amendment 2 | yes, with three more pins than the first pass |
| G4 | only added lines; 4 entries added | `main.rs` +8, -0 (the `mod`, the table line, the six help lines); `helpCapabilities` 217 to 221 entries, 4 added (`cli:rcfd solid`, `--out`, `--check`, `--json`), 0 removed, 0 changed | yes |
| K1 | pass | 5 passed | yes |
| L1 | pass, but the list tests at their list assertions | `rcfd-cli`: `cli` 8, `duct_modes_f451` 5, `ui_cli_adr0730` 6 passed; `baseline_hashes` 3 passed (1 ignored); of `rcfd-mcp --lib` and the 25 list files, 9 tests fail, each at a length or golden assertion of the tool list (below); every other test passes | yes |
| L2 | clean; pass | fmt and clippy (`--release --all-targets -D warnings`) of `rcfd-cli` and `rcfd-mcp` clean; `docs_site`, the proposal check and the process report were run after this addendum, their results in the report | see the report |

The failures L1 allows, on the branch (each fails until the lead re-records, then passes with the counts of G3):
`src/tests.rs` `stdio_loop_handles_a_scripted_session` (line 295, 36, found 38); `default_f1` (line 54, 36, found 38);
`design_uq_sobol_f339` `g1_the_list_without_a_project_is_the_golden_with_two_tools_added` (line 800, 33, found 35);
`golden_every_tool_f1001` (line 47, `solid_check` not in the golden); `project_list_f270` `a2_...` (line 409, 42,
found 44); `project_runs_w48f` `f3_f11_project_tools_on_runner_made_runs` and `f13_server_start` (58, found 60);
`project_w48f` `f3_access_classes_read_only_and_schema` (line 137, 58, found 60); `tool_list_f275`
`c5l_project_list_has_no_session_only_tool` (line 134, 58, found 60).

### Mutations

Each on the scratch copy of the final code (`git archive`, restored by `git checkout` with the two files touched after
each; the binaries rebuilt unmutated at the end), the registered test file run once with `--target-dir target/mutation`.

| Id | Caught by |
|---|---|
| MU1 (`run_solid_case_file`) | B1 (line 186, exit not 0 for an analysis table), and B2, J1 |
| MU2 (exit 1 for an invalid case; committed as `solid_cli_f405.mutation.patch`) | E1 (line 324), and X1 |
| MU3 (`nu >= 0`) | W1 |
| MU4 (`out_dir` dropped) | T2 (the report's `outputs` paths) |
| MU5 (`solid_check` without the build) | T3 (E1 (iii) accepted) |
| MU6 (the output names not checked) | T4 |
| MU7 (`--check` runs) | C1 (the run's summary in place of the ok line, before the assertion on `out`), and E1 |
| MU8 (no increment lines) | B3 |

Eight of eight caught. The committed patch applies to the branch, and the 123 other tracked `*.mutation.patch` files
still apply (`git apply --check`).

### The additive golden edits, for the lead (rule 3)

Kind: additive golden edit. **The MCP tool-list goldens:** in `crates/rcfd-mcp/tests/golden/tools_list_default.json` and
`tools_list_project_f270.json` the two entries `solid_check` (class read, required `path`) and `solid_run` (class
write_files, required `path`, optional `out_dir`), as the server prints them, go right after `design_sobol` (index 34);
nothing else of either file changes (the sizes and counts in G3). With them 22 count or index literals of 8 files rise
by two: `default_f1.rs` 35, 36, "the 35 tools", `live[35]`; `golden_every_tool_f1001.rs` 52 three times;
`project_list_f270.rs` `golds[54]`, `golds[55..]`, `truncate(55)`, 52, 42, 35, 58, 57; `project_runs_w48f.rs` 58 twice;
`project_w48f.rs` `19 + 39`; `tool_list_f275.rs` `kept.len()` 19, 58, `live[19..]`; `src/tests.rs` 36.
`design_uq_sobol_f339.rs` needs no edit. The edit as a patch that applies to dbf0dc93 is in the scratch folder,
`g3_additive_edit.patch` (not in the repository; it holds the goldens).

**The CLI help golden** (`apps/studio-web/capabilities/inventory.json`, ADR 0783 finding 5): four entries added, as
`helpCapabilities` gives them (G4):

    {"id":"cli:rcfd solid","kind":"cli_command","source":"help","usage":"solid <case.toml> [--out <dir>] [--check] [--json]"}
    {"id":"cli:rcfd solid --out","kind":"cli_option","source":"help","parent":"cli:rcfd solid"}
    {"id":"cli:rcfd solid --check","kind":"cli_option","source":"help","parent":"cli:rcfd solid"}
    {"id":"cli:rcfd solid --json","kind":"cli_option","source":"help","parent":"cli:rcfd solid"}

and the MCP rows `mcp:solid_check` (read in both modes) and `mcp:solid_run` (write_files in both modes), regenerated by
`npm run capabilities`, with rows in `coverage.json` and `docs/studio-coverage.md` regenerated. Those files were not
touched and the Studio's tests were not run (the brief).

### Actual size and decision

Not run: nothing registered was left out.

Size (agent), actual: partial; 2; 1; 2; 380000

(Two further registrations, amendments 1 and 2; one heavy run, the scratch copy's build for G3 and the mutations; two
questions; about 380 000 bytes read.)

Decision by the registered rule: **partial**. Every check holds as registered or as corrected and every mutation is
caught, but G2 as registered missed on a defective set-up (amendment 1), and the first correction held an index of the
golden that the additive edit moves (amendment 2); rule 8 proposes a miss with a diagnosed cause as partial. Every clause
of the acceptance is met on the branch, with the goldens to be re-recorded by the lead; whether the item reads done is
the lead's reading, as for F-435 (ADR 0872).

Open questions: Q1 and Q2 above (under "Open questions for the maintainer"), unchanged; recommended (a) for both.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 0873, 2026-11-29, partial: rcfd solid <file> [--out] [--check] [--json] runs any solid case file through run_solid_case_any, and the MCP tools solid_check (read) and solid_run (write_files, sandboxed, in both lists after design_sobol) check and run it; 17 cases of every analysis family byte-identical to the library run through both, refusals exit 3 (2 usage, 1 failed run) with key and line, the summary shows every increment's inertia and retry flag; 8 of 8 mutations caught; G2 corrected twice by amendment (a defective set-up); the golden edits are additive.

> Gap: The goldens are not yet re-recorded: the two MCP tool-list goldens gain solid_check and solid_run after design_sobol with 22 count literals in 8 test files raised by two (patch in ADR 0873), and the Studio inventory gains cli:rcfd solid with 3 options and the two MCP rows. G2 was met only after two amendments of its set-up. A case file cannot reach an inertia until F-842 adds the opt-in.

The same entries are `docs/roadmap/proposals/0873-F-405.json`.

## Answers of the maintainer (2026-11-29), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

1. Q1: option (a). `solid_run` inside `--project` stays as built.
2. Q2: option (a). No structural results view beyond `show_view`'s layout now.

The lead re-recorded the two MCP tool-list goldens and the count literals (the agent's patch) and the Studio capability
inventory (regenerated from the built binaries; four help entries and two tools added, none removed or changed) in the merge,
the additive edits the maintainer approved on 2026-11-29. F-405 is written done, not the proposed partial, as F-979 was: G2's
misses were the registered test's set-up, and the corrected G2 is an active test the push ran and passed. Merged at 0a972d62
and pushed at d344fd06.
