# ADR 1375: F-1306 registration: the root as an absolute path

Status: **REGISTERED 2026-12-23, written before any code of F-1306 and before any run of its checks.** Results go in addenda at the end; nothing above them is
changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1306-relative-root.md`
([the brief](briefs/f1306-relative-root.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch
`f1306-relative-root`, base 727bc508a, scratch folder `E:/projects/cfd/w49i-work/f1306-relative-root-scratch`. By the lead's order this page gives the causes and no
example of an input until the correction is on main.

Size (agent): done; 0; 0; 0; 250000

## The acceptance, by clause

(a) With a relative `--root`, `rcfd-mcp` and `rcfd serve` refuse exactly what they refuse with the same folder as an absolute path, and (b) accept exactly what they accept then, for every tool and file key
that takes a path; (c) results are bit for bit the same; (d) without `--root` nothing changes. The lead adds: (e) each of the three causes below has a check that fails when only the others are corrected; (f)
also under `--project` alone, under the plugin's command line and for the output names of `solid_run`.

## What was read, and the causes

Read: `main.rs`, `lib.rs`, `solid.rs`, `edit_hook.rs` of `rcfd-mcp`; `cmd_serve` of `rcfd-cli`; `service.rs`, `service/case_tools.rs`, `design/tools.rs`, `data_service.rs`, `case.rs`, `solid_case.rs`, `inputs.rs`, `analysis_setup.rs` of `rcfd-api`; `meshes.rs` of
`rcfd-workspace`; `paths.rs` of `rcfd-project`; the site code of `rcfd-runner`; the same files on `f1294-check-root` and `f1296-root-relative-mesh`. Asked before this was written, with an existing build of `rcfd-mcp` on files of the scratch folder: the solid tools
do not hold a relative root, for reading and for writing. No external source.

1. **The second join.** `sandbox_path` joins a relative path to the root. A case's own folder is already joined to the root once, so with a relative root the path of a file the case names is
   joined twice, and another place is judged than the one opened. It touches `solid_check`, `solid_run`, the mesh file of a session and the base of a design study.
2. **The cancelled `..`.** `lexical` of `solid.rs` takes `..` out by name. Where nothing is left to take away it keeps a `..`, and the next `..` then takes that one away.
3. **The drive form** (Windows). A path with a drive and no slash after it starts from the working folder of that drive. It holds no folder that `lexical` could take away, so with cause 2 an
   absolute root does not help; and judged by its text it cannot be told whether it lies inside.

## Design

**D1 (cause 1).** `Service::new` makes the root absolute, once. Every setter goes through it: `rcfd-mcp --root`, `--project` (whose root is absolute already), `rcfd serve` with `--stdio` and with TCP, and a program that uses the library. An absolute root is
kept as it is given, so nothing changes for it. A relative one is joined to the working folder of that moment (`std::path::absolute`, on Windows also the form with a drive and no slash); if a `..` is left (Unix), the system resolves
it. A later change of the working folder no longer moves the root; no code of the product makes one. An empty root, which the command lines refuse, is the working folder. If the working folder cannot be had, the
root stays relative and is then refused by the comparison with resolved paths.

**D2 (cause 2).** `lexical` takes away only a folder's name. At a root `..` stays there, as in the system; above the start of a relative path every `..` is kept, and `sandbox_path` refuses it.

**D3 (cause 3).** `in_sandbox` makes the path absolute as the system would, before `lexical`; so the drive form is judged where it is opened. A path the system cannot make absolute is refused by 1004.

**Why all three.** D1 closes the second join for every tool; D3 closes it for the solid tools too, but not for a session's mesh file or a study's base. With D1 and D3 a path given to `lexical` always has a root, and D2 only
matters for a caller without one: it is kept because the function is wrong by itself, and it is tested by itself. The replies show an absolute root (`service.info`, messages) where they showed the relative one; that is what (a) asks for.

## Others that take `..` out by name

| Place | On | Verdict |
|---|---|---|
| `rcfd-mcp` `solid.rs` `lexical` | all three | this item |
| `rcfd-mcp` `edit_hook.rs` `normalize` | all three | the same pattern: with the drive form a `..` is lost. It is the edit hook of a project, no folder limit; **reported**, for F-1297 |
| `rcfd-api` `case.rs` `outside_sandbox` | all three | an existing file is judged where the system opens it. By name only for a file that is not there: no content is read; F-1297 |
| `rcfd-api` `inside.rs` `missing` | f1296 | takes links first; its result is compared with the root again; holds |
| `rcfd-api` `case.rs` `sandbox_contains`, `service.rs` `sandbox_path` | all three | refuse every `..`; hold |
| `rcfd-api` `solid_case.rs` `leads_outside` | f1294, f1296 | counts levels, refuses a drive and a climb above the start; holds |
| `rcfd-api` `inputs.rs` `plain` | f1294, f1296 | takes away folder names only; compares names, no limit |
| `rcfd-api` `analysis_setup.rs` `normal` | all three | refuses a drive and a climb above the start; holds but for links before `..` (Unix), F-1297 |
| `rcfd-workspace` `meshes.rs` `resolve_mesh_file`, `normalise` | all three | the same |
| `rcfd-project` `paths.rs`, `rcfd-io` `datapack.rs`, `recipe.rs`, `gltf.rs` | all three | refuse `..`; hold |
| `rcfd-runner` `site` `lexical_rel` and its use | all three | refuses a drive, counts levels; holds |

By reading. "Holds" is about the folder limit.

## Checks

`crates/rcfd-mcp/tests/relative_root_f1306.rs` (the program `rcfd-mcp`), `crates/rcfd-cli/tests/serve_relative_root_f1306.rs` (`rcfd serve`), `crates/rcfd-api/tests/relative_root_f1306.rs` (the library), unit tests in `solid.rs`. Each root is asked in a folder of its own with the same
files, once relative and once absolute, from the same working folder; the folder's own name, times and durations are taken out of the replies before they are compared.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | a, f | `rcfd-mcp`: every tool argument that takes a path, and `mesh.file`, `output.directory` of a flow case, `mesh.file`, `superelements.<n>.file`, `output.vtu`, `output.report`, `reduction.file` of a solid case, with paths one, two and three levels above the root, an absolute path outside and a link to the outside; relative against absolute root | all replies equal; all refused; nothing outside made or changed | acceptance | all | 1 | code verification |
| T2 | b, c | the same tools with paths inside | all replies equal, all accepted; the `solution.vtu` and the solid `.vtu` equal in every byte | acceptance | all | 1 | code verification |
| T3 | a, b | `rcfd serve`, by `--stdio` and by TCP: the methods that `rcfd-mcp` does not have (`workflow.save`, `journal.save`, `case.save`, `mesh.preview`, `data.open`, `reports.export`, the pictures) and `session.create`, inside and outside | all equal; outside refused | acceptance | all | 1 | code verification |
| P1 | f | `--project .` alone, `--project . --root .`, and the plugin's command line with the variable replaced by an absolute path, by `.`, and not replaced at all: the solid tools on T1's outside files | the first four refuse all; the last does not start | the lead's order | all | 1 | code verification |
| L1 | e | `lexical` called directly with one to four `..` above the start, and with an absolute base | every `..` above a relative start is kept; at a root none is | the lead's order | all | 1 | code verification |
| W1 | e, f | Windows, absolute root, working folder inside it: the drive form as `mesh.file` and as `output.vtu` of the solid tools, one to three levels up out of the root, and one that leads back inside | outside all refused, nothing written; inside accepted | the lead's order | all | 1 | code verification |
| C1 | a | the library: the working folder is changed after `Service::new` with a relative root | same replies as with the absolute root | the lead's order | all | 1 | code verification |
| N1 | d | without `--root`: outside files open by their written path, `sandbox_root` is null | all; and every outside file of T1 opens so | acceptance; rule 16 | all | 1 | code verification |
| E1 | d | the existing suites of `rcfd-api`, `rcfd-mcp`, `rcfd-cli`, `rcfd-workspace`, unedited | 0 failed but those that fail at the base | rule 3 | 0 | 1 | unchanged default output |

The roots of T1 to T3: `proj`, `.`, `../proj`, `./proj/`, and on Windows the drive without a slash. T1 to T3 leave out what the base does not limit with an absolute root either (`restart.*`, the other output names of a solid case): that is F-1264, F-1265.

Mutations: MU1 D1 taken out (T1: a session's mesh file behind a link, C1); MU2 D2 taken out (L1); MU3 D3 taken out (W1). Each is caught by the row named although the other two stand. MU1 is committed as a patch.

## Decision rule

Done when every row is met and MU1 to MU3 are caught. Partial when a clause is missed. Todo when an outside path of T1, T3, P1 or W1 is accepted.

## Not covered

- Links before a `..` on Unix (F-1297), and the edit hook (above).
- The checks are run on Windows; those of Unix need a hosted run, which the lead has not ordered.

## Amendment 1 (2026-12-23, written before any check was run)

T3 named two methods wrongly. `rcfd serve` has no `data.open` (only a program that uses the library switches it on), so its path is asked in C1; and the method is `report.export`, not `reports.export`. T3 also asks
`run.check`, `workflow.load`, `field.export_vtk` and the folder of `--journal-dir`; C1 also asks an empty root, which the command lines refuse. No limit is changed.

## Amendment 2 (2026-12-23, after a trial of the tests and before the registered run)

The tests were tried once while they were written. The trial showed three defects of the tests, none of the code: P1 asked `create_case`, a tool that `rcfd-mcp --project` does not have; N1 gave `load_mesh` a path as seen from the
working folder where the tool reads it from the case's folder; T3 called `solution.initialize` for `run.initialize`. They are corrected. A refusal now counts only if its message is about the
sandbox, because 1004 is also the code of the limits of size. T1, T2, W1, L1 and C1 were met in the trial. No limit is changed.

## Addendum 1 (2026-12-23): results

The registered run was made once, on commit db759063c, Windows. Every new row is met.

| Row | Limit | Measured |
|---|---|---|
| T1 paths outside, `rcfd-mcp` | all equal, all refused, nothing outside changed | 1335 of 1335, five forms of the root |
| T2 paths inside, `rcfd-mcp` | all equal and accepted; `.vtu` equal in every byte | 100 of 100; 17329 bytes twice and 68706 bytes |
| T3 `rcfd serve`, `--stdio` and TCP | all equal | 800 of 800 |
| P1 the documented command lines | the first four refuse, the last does not start | 149 of 149 |
| L1 `lexical` by itself | all | 14 of 14 |
| W1 the drive form | outside refused, inside accepted | 57 of 57 |
| C1 the working folder changed; `data.open`; an empty root | all | 21 of 21 |
| N1 without a root | all open | 25 of 25 |
| E1 the existing suites | 0 failed but those of the base | `rcfd-mcp` 409 passed, `rcfd-cli` 178, `rcfd-api` 496 (its own tests and 65 of its test files); 0 failed. The rest of E1 is not run here, see below |

What P1 shows for the plugin's variable: replaced by an absolute path or by `.`, all is refused that lies outside. Not replaced, with `--root` alone, no such folder exists, and every case is refused, those inside too; not replaced in the plugin's
own line, `--project` stops the server with exit code 2.

### Mutations

| Mutation | Caught by | Measured |
|---|---|---|
| MU1, D1 taken out (committed patch) | C1; T1, T2, T3 too | C1 8 of 21; T2 62 of 100; T1 and T3 stop at their set-up, where a session of the root's own case is refused |
| MU2, D2 taken out | L1 only | five lines of L1; every other row met |
| MU3, D3 taken out | W1 | 56 of 57: the drive form that leads back inside is refused |
| all three taken out (the base) | C1, L1, T1, T2, T3, P1, W1 | P1 142 of 149, W1 37 of 57 |

On the code of the base T1 stops at its set-up, so its rows for the outside files were not seen to fail there. That the base accepts such files, and writes the output names outside, is shown by P1 and W1.

What the mutations say about "why all three", more exactly than the design did: for the outside files either of D2 and D3 is enough alone with the drive form, since a `..` that is kept is refused by its text. D3 is needed for the inside ones, and
judges the path where it is opened and not by its text. D1 is needed for clause (b) and for everything but the solid tools.

### Deviations

Amendments 1 and 2, both before the registered run. The mutation patch names C1 as its catcher: the others print the whole table.

### Checks

clippy of `rcfd-api`, `rcfd-mcp`, `rcfd-cli`, all targets, `-D warnings`: no finding. `fmt_check` of the three: clean. No existing test, golden or hash is edited, and none moved.
`process_report.py --check` fails only on `docs/adr/index.md`, which the lead writes. The `rcfd-mcp` suite was built while the lead's timing tests began; it has no failure.

### Not run

Of E1, by the lead's shorter list: `rcfd-workspace`, and the test files of `rcfd-api` that make no service with a root. They are left to the full hosted gate of the merged branch (run 51219077974), whose result was not known when this was
written. The Unix forms (links before `..` are F-1297), and any hosted gate.

Size (actual): done; 0; 0; 0; 250000 (the bytes read are an estimate)

**Decision by the registered rule: done**, on the condition that the hosted gate shows no failure this change causes: every new row is met and MU1 to MU3 are caught. If it shows one, F-1306 is partial.

### For the lead: roadmap entries

> F-1306, status done, note: as in `docs/roadmap/proposals/1375-F-1306.json`.

> F-1297 also takes the edit hook of a project (`rcfd-mcp`, `edit_hook.rs`), which takes `..` out by name: a guard of the project's files, no folder limit.
