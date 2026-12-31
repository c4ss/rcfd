# ADR 1638: F-1533 registration: the use of shape builders cannot rise

Status: **REGISTERED 2026-12-27, before any code of F-1533 and before any run of its checks.** Results go in an addendum at the end.

Item N0 of ADR 1626 (the plan for removing the mesh builders, F-1522). There is no brief file: the lead gave the task as a message. Rules:
[agent-rules.md](../process/agent-rules.md), version 10. Read: `scripts/process_report.py`, its tests, the job `scripts` of `ci.yml`, and the
changes of the fourteen pull requests that are open today.

Size (agent): done; 0; 0; 0; 60000

## Design

A new section **v** of `scripts/process_report.py`, so `--check` runs it in the job that exists. No new job.

**What is counted**, as occurrences of a name in a file, without lines that are only a comment:

| Where | Counted |
|---|---|
| Tests: `crates/*/tests`, `crates/*/benches`, `crates/*/examples`, `bench`, `python`, `apps/studio-web/tests`, and `crates/*/src` from the first `#[cfg(test)]` module on | shape builders |
| Shipped: `.toml` and `.json` of `cases`, `example-projects` and `example-projects-linux` without their `runs` folders, and `crates/rcfd-workspace/src/templates.rs` | shape builders, and `mesh.generator`: every `generator` key, or a `[mesh]` table without `generator` and without `file`, which is a cavity by default |

**Shape builders** are the fan passage, fan blade, rotor head and rotor blade, impeller, stacked blade, valve and pipe: their names as a case key or a
recipe, the table `mesh.fan`, their library functions and their modules. Boxes, channels, wedges, steps, annuli and O-grids stay allowed in tests. Annuli and
O-grids go at stage C as well, but five of the open pull requests add uses of an annulus, and the task is the shapes. Not read: mutation patches and `tests/golden`.

**Compared with** the merge base of `HEAD` and `origin/main`, against the files as they lie in the worktree, new files included. In a pull request `HEAD`
is the merge commit, so the base is the main it was merged with and nothing that main added is charged to the pull request. A file that git sees as
renamed is compared with its old name. A name that occurs more often in a file than at the base is a new use: `--check` fails and names file, builder
and both counts. Fewer uses always pass. Only changed files are read.

**The way out** is `docs/process/exceptions/new-builder-uses.txt`, one line for each file and builder: `<file>: <builder> | F-NNN | <reason>`. A line without an
item or a reason fails. A line whose use is on main is no longer needed; the report says so.

**Without a base** (no `origin/main`, or the root is not a repository) nothing is compared and the report says so. A test fails if that happens in a pull
request on GitHub, so the check cannot go quiet there.

## Checks

`scripts/test_process_report_f1533.py`, in small repositories; O and T by hand.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| B1 | a new test with a fan case, a second use in a test that has one, a use in a unit test under `src` | exit 1, each named | the task | named | exact | code verification |
| B2 | a removed use, a renamed file, a changed line with the same uses | exit 0 | the task | 0 | exact | code verification |
| B3 | a box in a test, a name in a comment, a golden, a mutation patch, builder code itself | exit 0 | the task | 0 | exact | code verification |
| B4 | a shipped case with `generator`, one with a `[mesh]` table and neither key, a template | exit 1, each named; a case with `file` passes | the task | named | exact | code verification |
| B5 | a line in the list lets its use pass; a line without item or reason | exit 0; exit 1 | the task | as stated | exact | code verification |
| B6 | main gains a use after the branch started, then the merge commit is checked | exit 0 | the task: merge base | 0 | exact | code verification |
| B7 | without `origin/main`: no failure, and the report says that nothing was compared | exact | design | as stated | exact | code verification |
| O | the fourteen open pull requests, each merged with this branch | none fails by section v | the task | none, with one line in the list | exact | code verification |
| T | time of section v on this repository | at most 5 s | the task: a few seconds | 1 s | 3 | code verification |

Known beforehand for O: `person_release_f1458.rs` of pull requests 1446 and 1463 names `axial_fan_sector`. It gets a line in the list.

Committed mutation: a rise is no longer a finding; B1 must fail.

Done if every row holds. Not covered: a builder under a new name, a name put together at run time, a shipped case without any `[mesh]` table, and case texts in the docs.

## Addendum 1: results (2026-12-27)

| Id | Limit | Measured | Met |
|---|---|---|---|
| B1 to B7 | exact | 8 tests: 7 pass; the one for a pull request on GitHub was skipped here and runs there | yes, but for that test |
| O | none fails | all 14 merged with this branch without a conflict; no new use fails. 1446 and 1463 use the line in the list | yes |
| T | at most 5 s | 0.2 s on this branch, at most 1.0 s on the fourteen (106 changed files) | yes |

The other tests of the process report pass (66 with these, one skipped). The mutation fails B1, B4 and B5 and is committed as
`scripts/test_process_report_f1533.mutation.patch`. Without its line in the list, `person_release_f1458.rs` would turn pull requests 1446 and 1463 red. An
open pull request that is changed later is read again and may then fail. Run on Windows only; no Rust test ran, none is touched.

Decision by the registered rule: **done**, when the pull request's own run has passed the skipped test. Size (agent), actual: done; 0; 0; 0; about 70000.

For the lead: roadmap entries.

> ADR 1638, 2026-12-27, done: section v of the process report names each new use of a shape builder in tests and of mesh.generator in shipped cases against the merge base, with a written list as the way out; none of the fourteen open pull requests fails by it.

## Addendum 2: pull requests opened since (2026-12-27)

1495, 1496 and 1498 to 1502 were read as well, each against its own merge base. Only 1500 has a new use, `axial_fan_sector` in
`small_fan_start_up_f1454.rs`. It was written before the check and gets a line in the list.
