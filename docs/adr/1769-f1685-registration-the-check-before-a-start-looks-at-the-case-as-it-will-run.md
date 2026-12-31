# ADR 1769: F-1685 registration: the check before a start looks at the case as it will run, and the unit is asked for early

Status: **REGISTERED 2026-12-31, written before any code of F-1685 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1685-start-checks](briefs/f1685-start-checks.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 1533e37b8 of the main branch.

Size (agent): done; 0; 0; 0; 250000

## What is wrong, from the source

A mesh imported without `length_unit` and a case without `mesh.scale`: `start_run` refuses it with RP101, "write mesh.scale". With `"set": ["mesh.scale=1"]` in the same call it refuses again, with the same words.

The cause is the gate of [ADR 1250](1250-f1034-registration-landing-case-revisions-and-the-start-run-gate.md), not the rule. It hands `validate` the bytes of the case file. The entries of `set` are added after it. The module lists this as a limit. So an entry that repairs the case does not count, and one that breaks it is not seen before the run is queued.

| Check before a start | Sees the entries |
| --- | --- |
| gate of `start_run` with `case`, and with `new_case` | **no** |
| dry run of `start_run` (`check_only`) | yes |
| estimate of a run in a project with a budget | yes |
| check of the run service before the launch (`rcfd run --check-only` with every `--set`), also for `rcfd-runner start --set` | yes |
| `rcfd check --set` | yes |
| solid cases | take no `set` |

## Design

- **D1, the case as it will run.** `validate_as_run(input, set)` in `rcfd-api` writes the entries into the case text, in its own lines or, where that has no place, in the document as JSON, and validates that text. So a rule that asks "is the key written" sees an entry as written. The text is used only if it reads to the same settings as the case with the entries applied the way a run applies them. A line number in a finding is that of the file, or absent when the file does not write the key. If an entry does not apply (an unknown setting, a value of the wrong type), the file alone is checked, as before, and the entry is refused where it is refused today.
- **D2, which entries.** Those of `run_time` and then those of `set`, in the order of the run. The entries of the store plan are left out: they are the service's own, they only say how often fields are stored, and the plan is made after the check (ADR 1370 D6).
- **D3, the record.** The check stored beside the revision was made of the file *and* the entries, so it gets the member `set` with them when there are any. Without entries the record keeps its bytes.
- **D4, the unit is asked for early.** The answers of `import_mesh` with an unknown unit, and of `new_case` for a flow case that would get RP101 for want of a unit, carry `hint`: one sentence that names `mesh.scale`. Nothing is refused. The sidecar and the count of warnings stay, because a mesh imported again must find the same sidecar. Descriptions of tools stay as they are.

## Checks

`crates/rcfd-mcp/tests/start_run_set_f1685.rs`, with the built programs:

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A1 mesh without a unit, case without a scale: `start_run` refuses with RP101; nothing is queued | met | ADR 1083 D2 | met | exact | unchanged default output |
| A2 the same with `mesh.scale=1` in `set`: queued, and it ends | met | D1 | met | exact | code verification |
| A3 `new_case` and `set` in one `start_run`: queued, and it ends | met | D1 | met | exact | code verification |
| A4 a sound case with an entry that names a mesh that is not there: refused before it is queued | met | D1 | met | exact | code verification |
| A5 the record of A2 has `set`; the record of a start without entries has not | met | D3 | met | exact | code verification |
| A6 `import_mesh` and `new_case` give the hint; with `length_unit`, or with `mesh.scale` in the case, they do not | met | D4 | met | exact | code verification |

`crates/rcfd-api/tests/validate_as_run_f1685.rs`:

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| B1 for a TOML case with the table, without it, with the table in one line, and for a JSON case: the report with `set` equals the report of the file with that key written, apart from line numbers | met | D1 | met | exact | code verification |
| B2 an unknown setting in `set`: the report is that of the file | met | D1 | met | exact | code verification |
| B3 a line number is that of the file | met | D1 | met | exact | code verification |

C1: the existing tests that start runs pass unedited, in the pull request.

Mutation: `start_run_set_f1685.mutation.patch`: the gate gives no entries to the check. A2 must fail.

## Decision rule

**done** when A and B hold on a hosted run, C1 holds in the pull request, and the mutation is caught. Otherwise partial, with the row named.

## Not covered

- The dry run checks with the entries but not with the rules of `validate_case`, so it can call a case good that the start then refuses. As before.
- `length_unit` is a record only. A mesh in millimetres that is imported with `length_unit = "mm"` and used without `mesh.scale` is read in metres, and RP101 is silent as long as the extent is plausible. The hint therefore names `mesh.scale`.

## Amendment 1, 2026-12-31, after the first hosted runs and a trial by hand

- **D1, an entry that does not apply is left out, and the others count.** As registered, one bad entry left the file alone to be checked. In the trial `"set": ["mesh.scale=1", "solver.no_such=1"]` was then refused with RP101, which hides the bad entry and says of the scale what is not so: the fault of this item once more. Now RP101 is silent there, and the refusal names the bad entry. B2 reads: a single entry that does not apply gives the report of the file, and beside a good one the report with the good one.
- **D4, where the hint of `import_mesh` is made.** The MCP server adds it to the answer of the tool and not the workspace: the existing check C6 of ADR 0990 fixes the members of the workspace's answer, and it stays as it is.

## Addendum 1, 2026-12-31: results, **done**

Hosted, commit 4e4eec0c6: run 53008284540 (Windows) and 53008287907 (Ubuntu 24.04), 97 tests in 22 files each, all passed. The pair before it, 52985967862 and 52985971752, passed too; after it the code was put in another order, so that three existing planted faults apply again.

| Check | Result |
| --- | --- |
| A1 to A6 | met |
| B1, B2 as amended, B3 | met |
| C1 | the fourteen existing test files of starts, case writes and mesh imports among the 22 pass unedited; the full gate is that of the pull request |
| Mutation | caught: A2 fails with RP101, and A4 fails too. The existing faults of F-1034 and F-1281 on the same lines are caught as well; run 53015692608 (Windows, commit 60e6ed45c, on the final code). An earlier run, 52995176425, stopped at the format check and tested nothing. |

The first pair of hosted runs, 52977925209 and 52977929128, missed A5, by a wrong member name in the test, and check C6 of ADR 0990, by the place of the hint (amendment 1).

By hand with the built programs, before amendment 1: the case is refused with RP101, starts with `mesh.scale=1` in `set` and finishes; a mesh file that is not there is refused before the run is queued.

## For the lead: roadmap entries

> F-1685: The check before a start looks at the case as it will run, and the unit of a mesh is asked for early

> Acceptance: `start_run` with `mesh.scale` in `set` starts a case whose mesh has no unit, an entry that breaks the case is refused before the run is queued, and `import_mesh` and `new_case` hint at `mesh.scale`; ADR 1769 rows A1 to B3.
