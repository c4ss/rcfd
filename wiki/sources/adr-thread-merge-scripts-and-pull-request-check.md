---
type: source
tags: [adr-thread, process, push-main, pull-request, ci, test-selection, mutation-testing]
sources: []
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: how a merge is checked (push_main.py, the pull request check and the process report; F-1156, F-1163, F-1184, F-1195, F-1196, F-1198, F-1219, F-1240, F-1242, F-1244)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a.
**Kind:** ADR thread (11 registrations with result addenda and one scoping record), 12 ADRs, 2026-12-05 to 2026-12-20.
**How read:** all twelve ADRs were read from the first line to the last on 2026-12-22, with the roadmap entries of their items. Of today's files, `pr-check.yml`, `roadmap-apply.yml`, `scripts/pr_check.py` and `docs/process/roadmap-job.md` were read whole; of `scripts/push_main.py`, `scripts/select_tests.py`, `.github/workflows/ci.yml` and `docs/test-process.md` only the parts named here. No script was run.

A branch reaches main today through the lead's machine: the lead merges locally and runs [[push-main]]. This thread holds what that script learned in December 2026 (tests that read a changed docs page, mutation patches that no longer apply), a second route that is partly built (a check on every pull request and a job that writes roadmap statuses), and repairs of the scripts that read the records. The earlier work on the same script is on [[adr-thread-process-measures-and-roadmap-form]]; the daily full gate behind both routes is on [[adr-thread-daily-gate-and-edit-lock]].

## Current state

### What push_main.py runs for a changed docs page

- **Every test that reads the page** (F-1156 done, ADRs 1072 and 1080). The script scans the sources under `crates/`, `scripts/` and `apps/studio-web/tests/` for string literals that name the changed file under `docs/`, or a folder that holds it. Each reader runs and the time budget never cuts it: an integration-test binary, a crate's `--lib`, a script test, or `npm test` for a Studio spec. A test that walks all of `docs/` counts as a reader, so nearly every merge that adds an ADR runs those walkers (ADR 1072).
- **Always beside them:** `baseline_hashes`, `docs_site` and `process_report.py --check`, as before (ADR 1072).
- **For a page built into a crate, that crate's integration tests and those of its dependents** (F-1163 partial, F-1184 done). This holds only when a source under `src/` builds the page in with `include_str!` or `include_bytes!` of one literal. When ADR 1149 was written these were two pages, `docs/glossary.md` and `docs/case-schema.md`, both in `rcfd-api`. The group is large (444 commands for the merge c79385d6d) and is never cut. A page that a source only quotes adds nothing to this group (ADR 1149).
- **A page that a source under `src/` only quotes still adds those binaries through the selector**, but within the budget: `scripts/select_tests.py` (rule 3) names every binary of the quoting crate and of its dependents, and `push_main.py` puts what is not yet planned in its last group. See the contradiction below.
- A merge that changes no file under `docs/` plans as before ADR 1072: 40 of 40 recent merges, compared with their docs files removed.

### What push_main.py runs for a changed data file

- **The crate that owns the file, then its dependents, within the budget** of 30 recorded minutes. The narrower rule of F-1219 (done, ADR 1236) does not change these two groups. It only narrows the answer of `scripts/select_tests.py`, which `push_main.py` uses to add a third group: tests in other crates that read the file. The unit tests of the owning crate always run.
- For a data file outside every crate, the third group is what the plan has: the binaries whose sources read the file, or all of them when no reader is found (rules 3 and 6 in the head of `scripts/select_tests.py`). The budget applies here too, and what does not fit is left to CI.
- **In the pull request check the narrow rule decides alone.** A file under a crate that is not Rust, lies outside `src/` and is read by a source of its own crate selects the binaries of its readers and not the whole crate. Without such a reader the crate and its dependents are selected (ADR 1236).

### What stops a push

- A command that fails in each of three runs. Nothing is then written to the [[process-ledger]] and nothing is pushed.
- **Any tracked mutation patch that no longer applies** (F-1242 done, ADR 1247). `push_main.py --run` checks all of them before any test, with no exception list. A patch that applies is still run only when the merge adds or changes it, or when it stands beside a test of the merge's ADRs.
- A committed mutation that its test does not catch: the patch is applied and its command must fail.

### What the pull request check does today

- **It exists and is not shown green** (F-1195 partial, ADR 1168). `.github/workflows/pr-check.yml` runs on every pull request against main. It plans the test binaries with the selector; a fault of the selector runs everything in 4 shards. `baseline_hashes` joins every selection that is not empty. It runs the mutation patches that are in the diff, belong to a changed crate or patch a changed file. The tests run on Windows.
- The job `required check` is green only if every other job ran as planned and passed. Since ADR 1247 the plan job also fails when any tracked patch does not apply.
- **The one hosted run on record was red through a fault of the check itself** (run 49915694901, ADR 1168). None of the 6974 tests failed and 80 of 80 mutations were caught, but the summary step failed in the three shards that had no `test_hooks.log`. The step was corrected and has a test. No green run after the correction is on record.
- A pull request that selects no test binary builds none and so does not run `baseline_hashes`. A change that only moves the pinned version of a GitHub action is such a case (ADR 1236).
- A failed test is not run again in this check, while `push_main.py` runs it two further times. A flaky test therefore makes it red (ADR 1168, question 4).
- `ci.yml` also runs on every pull request: fmt, clippy, unit tests, script tests, the process check and the Studio's checks (ADR 1144).

### What is still a proposal or switched off

- **The merge-request process as a whole** (ADR 1144, a scoping record). Its target: a branch is a pull request, one required check decides, CODEOWNERS names what needs the maintainer's review, and a job on main writes the statuses. The maintainer accepted its three recommendations on 2026-12-16: they make the settings of main once F-1195 and F-1196 have each shown one green run on a pull request, the job may commit to main by itself, and the parser is fixed first as its own item.
- **CODEOWNERS, the protection of main and the retirement of `push_main.py`** are F-1197, todo. The tree has no CODEOWNERS file.
- **The job that applies merged proposals** (F-1196 partial, ADR 1240). `scripts/apply_proposals.py` and `roadmap-apply.yml` exist. The workflow starts only by hand and is a dry run by default; ADR 1240 records no run of it on GitHub, and the ledger holds no line of kind `roadmap`.
- **The rule that refuses a proposal with status done** when its ADR has a missed row or an amendment is written, but is not a step of `pr-check.yml`. The maintainer held it on 2026-12-19 until the rule has an override (`docs/process/roadmap-job.md`).

### What the lead still does by hand

- Merges the branch locally and starts `push_main.py --run`. The script writes no roadmap status ([[doc-process-lead-process]]).
- Applies the agent's proposal file with `scripts/roadmap_proposals.py apply`, adds their own note, and commits the status after the checks. A proposal that the script refuses they apply by hand.
- Decides whether an item that passed only after an amendment is done, by checking the ADR against rule 2. The script of ADR 1240 cannot tell this and would refuse the item.
- Numbers new items and ADRs, sorts items into categories, records the result of a full gate, and runs the wiki ingest.

### The scripts that read the records

- **[[process-report]] reads a registration's table of checks correctly** (F-1198 done, ADR 1145). A `|` in a code span or escaped stays in its cell; UD, CV and SV are read as kinds; a later `| Id | Kind |` table can correct a row. The 45 rows that failed on seven waiting branches fell to 0. A check with no kind still fails.
- **Item ids of any length** (F-1244 partial, ADR 1249). Eleven patterns read at most three or four digits, so F-1021 was read as F-102. After the fix the weekly count of priority items not done went from 3 to 70, equal to an independent count.
- **The Studio's skip check on real reports** (F-1240 partial, ADR 1245). The step of `ci.yml` that refuses unregistered skipped tests passed on one hosted Windows report and refused the three Linux ones and a second Windows one, each time only for tests that never ran after a failure. No skip was unexplained.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [1072](../../docs/adr/1072-f1156-registration-push-main-runs-the-tests-that-read-an-edited-docs-page.md) | 2026-12-05 | registration, amendment 1 | F-1156 | Run every test that reads a changed docs page | partial; 40 of 40 docs-free plans equal, 7 of 7 mutations caught; the control merge was refused by the wrong test | 1080 (the missed control) |
| [1080](../../docs/adr/1080-f1156-registration-adr-1072-negative-control-run-again-unamended.md) | 2026-12-05 | registration (re-run) | F-1156 | The same control on a path without "tests" | done; refused by `show_view_section_f1007` in 3 of 3 runs, no code changed | |
| [1101](../../docs/adr/1101-f1163-registration-push-main-runs-the-crate-and-dependents-of-a-named-page.md) | 2026-12-16 | registration, amendment 1 | F-1163 | Also run the crate, and its dependents, whose `src/` names the page | partial; R1 missed by the wording of its own limit; 12 of 40 merges would each run 427 to 497 commands more | 1149 (which naming counts) |
| [1144](../../docs/adr/1144-a-merge-request-process-scoping-record.md) | 2026-12-16 | scoping record | F-1195 to F-1198 | How to move to a merge-request process | no check registered; three recommendations accepted by the maintainer | |
| [1145](../../docs/adr/1145-f1198-registration-the-process-report-reads-a-registrations-table.md) | 2026-12-16 | registration, registration 2 | F-1198 | Read a table of checks as its cells were written | done; 45 failing rows to 0, main's check output byte-identical; mutation MU2 missed first, caught by a later test | |
| [1149](../../docs/adr/1149-f1184-registration-push-main-built-group-only-for-built-in-pages.md) | 2026-12-16 | registration | F-1184 | Form that group only for a page built in | done; 36 of 36 merges that change neither built-in page plan as before ADR 1101; 5 of 5 mutations caught | |
| [1168](../../docs/adr/1168-f1195-registration-the-pull-request-check.md) | 2026-12-16 (hosted run 2026-12-17) | registration, amendment by the lead | F-1195 | The pull request's required check | partial; 6 of 6 mutations caught; the hosted run was red by its own summary step, since corrected | |
| [1236](../../docs/adr/1236-f1219-registration-a-data-file-under-a-crate-selects-its-readers-and-a-pin-only-workflow-change-selects-no-rust-test.md) | 2026-12-18 | registration | F-1219 | A data file selects its readers; a moved action pin selects no Rust test | done; 288 of 291 data files have a reader in their crate, but the measured share stays 37.1 % | |
| [1240](../../docs/adr/1240-f1196-registration-the-job-that-applies-merged-proposals.md) | 2026-12-18 | registration | F-1196 | A job on main applies merged proposals | partial; every local row met, the workflow never run; the done rule would refuse 35 of 202 | |
| [1245](../../docs/adr/1245-f1240-registration-skip-check-on-real-reports.md) | 2026-12-20 | registration, amendment 1 | F-1240 | Does the skip check hold on real hosted reports? | partial; exit 0 on 1 of 5 reports, 9 of 9 list entries traced; the step was reached on neither system in the dispatched run | |
| [1247](../../docs/adr/1247-f1242-registration-the-two-stale-mutation-patches-and-the-check-that-every-patch-applies.md) | 2026-12-20 | registration, amendment before any run | F-1242 | Refresh two stale patches; check that every patch applies | done; 351 of 351 patches apply, a sample of 20 is caught 20 of 20 | |
| [1249](../../docs/adr/1249-f1244-registration-item-ids-of-any-length.md) | 2026-12-20 | registration | F-1244 | Match item ids of any length | proposed done, written partial by the lead; 11 patterns fixed, three lowercase ones remain | |

## Key numbers and limits

- **The incident behind F-1156** (ADR 1072): the merge 8de5c3647 added three lines to a pinned section of `docs/mcp-tools.md`. It touched no crate, so the test that pins the section was not in the plan.
- **Why the first control missed** (ADR 1072): `errors_catalogue_adr0730` leaves out every file whose full path contains `tests`. The scratch copy sat in a folder with that word in its name, so the test failed there first. The change was not at fault. The test itself still behaves this way.
- **What the docs scan does not see:** a path built at run time from parts that are not literals (ADR 1072), and a page built in through `concat!`, an own macro or a `build.rs` (ADR 1149).
- **Limit of the control of ADR 1101:** all commands but one were answered without being run. It shows that the dependent's test is in the plan and that its failure refuses the push, not that it would be the first to fail.
- **Why F-1219 moved no share** (ADR 1236): in all 52 commits since 2026-11-12 that change a data file under a crate, a `.rs` file of the same crate changes too. Of 1941 commits one selects differently, a commit that moves a pin. The replay still selects 14 of 14 known failures. The median over all commits is 0.64 % of the test seconds; the 37.1 % is the median over 40 chosen merges.
- **Size of a one-crate pull request** (ADR 1168): a change in `rcfd-turb` selects 534 binaries with 223.6 recorded test minutes, all in one job. At three tests at once the ADR estimates about 75 minutes. The hosted run of everything took 2 h 11 min.
- **What the done rule can read** (ADR 1240): of 408 registrations in 30 days, 366 have a results table it can read. Of the 202 with a proposal of status done it would refuse 35 (11 by a missed row, 32 by an amendment, 8 of them by both) and cannot read 15.
- **What the job of ADR 1240 has not shown:** the push, a real issue (`gh` was replaced by a stand-in), and two real merges with distinct follow-up numbers. If main moves during a run, the push fails and the next run starts again from the same ledger line.
- **The two stale patches** (ADR 1247): the mutated lines were unchanged on main; only their position and context had moved. Each was made again on the same line and is caught at the assertions named beforehand (nine tests at nine lines; line 305 of the Studio spec). Only the sample of 20 and these two were run, so for the other patches it is shown that they apply, not that they are still caught.
- **The skip check** (ADR 1245): 999 tests per report. The Windows report that passed has 22 skipped tests (8 on the list, 1 premise not met, 13 with an ADR number), and comes from a run with one failed test. On ubuntu-24.04 `quiet-f995.spec.ts:371` failed in 13 of 13 jobs, so the step has not run there since its change of 2026-12-18; that failure belongs to F-1239. Any skip whose reason begins with an ADR number passes.
- **F-1244** (ADR 1249): a self-test read F-101 and F-102 on the old code where nine ids were named, and passes 3 of 3 after the fix. The generated pages did not change.

## Contradictions

> [!warning] Contradiction: does a page that is only quoted add tests?
> The acceptance of F-1184 says that a page only quoted in a `src/` literal adds no command (ADR 1149, line 22). The selector's rule 3 (`scripts/select_tests.py:28`) still names every binary of the quoting crate and its dependents, and `make_plan` in `scripts/push_main.py` adds them within the budget. ADR 1236 (lines 254 to 256) counts merges of this kind. ADR 1149 does not mention the selector.

> [!warning] Contradiction: is the done rule a step of the pull request check?
> ADR 1240 (lines 149, 269 and 295) and the note of F-1196 in `docs/roadmap.json` say that it is a step of `pr-check.yml`. The job `required` in `.github/workflows/pr-check.yml` (from line 153) has no such step, and `docs/process/roadmap-job.md:43` says that it was left out at the merge.

> [!warning] Contradiction: `baseline_hashes` when nothing is selected
> The acceptance of F-1195 asks both that `baseline_hashes` passes whatever is selected and that a pull request without Rust builds no test binary (ADR 1168, lines 26 and 232). ADR 1144 (line 44) also asks for it whatever is selected. The code does not run it when nothing is selected.

> [!warning] Contradiction: what F-1240 still waits for
> The gap of F-1240 (`docs/roadmap.json:13090`) and ADR 1245 list two changes of `ci.yml` as proposals that wait for the maintainer. Both are in the tree: the step refuses a list entry that names no test (`.github/workflows/ci.yml:254`), and the report of a passing job is kept (`ci.yml:261`). No answer of the maintainer is recorded in ADR 1245.

> [!warning] Contradiction: the status of F-1244
> ADR 1249 (lines 266 and 272) proposes done. The roadmap (`docs/roadmap.json:13138`) says partial, "lead, strict reading", because three lowercase `f<digits>` patterns still stop at four digits. ADR 1249 had listed these three and left them outside its count.

> [!warning] Contradiction: what F-1195 waits for
> ADR 1168 and the gap of F-1195 (`docs/roadmap.json:12614`) say that the four hosted pull requests need the workflow on main. The workflow is in the tree at d9f1af34a. Whether the four were run since is not recorded.

## Open questions

- **For the maintainer, F-1196** (ADR 1240): question 1, an override of the done rule (recommended: a list file that the lead writes after confirming rule 2); question 2, when the job starts on pushes to main (recommended: after one dry run by hand on main).
- **For the maintainer, F-1195** (ADR 1168): `baseline_hashes` when nothing is selected (recommended: leave as built), splitting a long list over several jobs, the four hosted pull requests, a second run of a failed test, and a printed reason when everything is selected. No answer is recorded in the ADR.
- **For the maintainer, F-1162** (todo): correcting `errors_catalogue_adr0730` edits an existing test. ADR 1080 still calls this follow-up F-1159, its number in the proposal; F-1159 is now another item.
- **For the maintainer, F-1236** (todo, ADR 1236 question 2): may a changed test file select only its own binary? It was entered as an item; no answer is recorded in the ADR. Question 1 of the same ADR, a mutation patch that selects no Rust binary, is F-1235 (todo).
- **For the lead:** F-1245 (todo), the three lowercase patterns. The built-in-page group of ADRs 1101 and 1149 is described in the head of `push_main.py`, but not in `docs/test-process.md` section 7.4 or `docs/process/lead-process.md`.
- **Not shown by any run on record:** a green pull request check, a run of the roadmap job on GitHub, and the skip check on a hosted Linux report without a failed test.

## Related

- [[push-main]], [[process-ledger]], [[process-report]], [[gate]], [[lead]], [[roadmap-proposal]], [[mutation-testing]], [[test-to-adr-index]], [[maintainer-questions]]
- [[adr-thread-process-measures-and-roadmap-form]], [[adr-thread-daily-gate-and-edit-lock]], [[adr-thread-test-to-adr-attribution]]
- [[doc-process-lead-process]], [[doc-test-process]], [[roadmap-quality-docs-and-validation]]
