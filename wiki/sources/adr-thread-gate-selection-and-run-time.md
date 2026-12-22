---
type: source
tags: [adr-thread, gate, ci, testing, test-selection, build-time, rcfd-project]
sources: []
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: running fewer tests and building once: the gate's selection and its run time (F-1186, F-1187, F-1188, F-1189, F-1190, F-1201, F-858)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a.
**Kind:** ADR thread (2 scoping records by the lead, 9 registrations with result addenda and amendments), 11 ADRs, 2026-12-16 to 2026-12-17.
**How read:** all 11 ADRs were read from the first line to the last (2026-12-22). [ADR 1236](../../docs/adr/1236-f1219-registration-a-data-file-under-a-crate-selects-its-readers-and-a-pin-only-workflow-change-selects-no-rust-test.md) (F-1219), which changed the selector afterwards, was also read in full, but it is not a row of this thread. Of today's files, `gate.yml` was read up to line 400; of the scripts, the rules in the head of `select_tests.py` and the start of its `select` function; of other files only the lines named here. The logs of gate run 50757365385 were read from the local copy that the ledger names (`docs/process/ledger.tsv`, line 315); statements from them are marked "read from the logs" and stand in no ADR.

The [[gate]] took about 10.6 hours of test time per run, spread over four machines, and each machine built the whole workspace for itself. The maintainer asked for two things: to run only the tests a change affects ([ADR 1132](../../docs/adr/1132-running-only-the-tests-a-change-affects-scoping-record.md)), and to look at the longest tests and the build time ([ADR 1137](../../docs/adr/1137-the-gates-longest-tests-and-its-build-time-scoping-record.md)). The result: a selector that merges and dispatched runs can use, a build made once for all shards, and a short list of tests that run weekly only. The daily gate itself still selects nothing by change: it runs every non-ignored test except the four on the weekly list. How the daily gate works and what it found is on [[adr-thread-daily-gate-and-edit-lock]]; the index its attribution reads is on [[adr-thread-test-to-adr-attribution]].

## Current state

### How tests are chosen today

- **The daily gate makes no selection by change.** It runs at 02:00 UTC on main with four shards, and leaves out only the tests of `scripts/gate_schedule_only.tsv` (ADRs 1134, 1138). A selected run is something a person or a script dispatches.
- **The selector is `scripts/select_tests.py`** (ADR 1133, F-1186, roadmap: partial). For a range of commits it prints the test binaries to run, or `ALL`. It works on whole binaries, never on single tests, and by these rules:
  - A changed file of the select-everything list gives `ALL`: `Cargo.lock`, any `Cargo.toml`, the toolchain files, `.cargo/`, `.github/`, and eight scripts of the gate and the selector (ADR 1133).
  - A changed file under a crate gives every binary of that crate and of all crates that depend on it (ADR 1133).
  - Any changed file also gives the binaries whose sources name it, or name a folder that holds it, in a string literal (ADR 1133).
  - A file under `docs/` gives `rcfd-cli/docs_site`. A file under `scripts/` or `apps/studio-web/` gives no Rust binary, because those have their own tests (ADR 1133).
  - A file that nothing places and no test is found reading gives `ALL`. So does any fault of the selector (ADR 1133).
- **Two rules were narrowed on 2026-12-18** ([ADR 1236](../../docs/adr/1236-f1219-registration-a-data-file-under-a-crate-selects-its-readers-and-a-pin-only-workflow-change-selects-no-rust-test.md), F-1219, done). A data file under a crate, outside `src/`, that a source of its own crate names selects its readers and not the whole crate. A workflow change that only moves the version pin of an action selects no Rust binary.
- **Three places use the selector.** [[push-main]] adds the named binaries as a third group after the touched crates and their dependents, so they are the first to be left out when the 30 minute budget is used up (ADR 1133). `gate.yml` takes `select_base` (the selector chooses) or `only` (a list of names) on a dispatch (ADR 1134). The pull-request check also calls it (`scripts/pr_check.py`; not part of this thread).
- **A selected run never counts as a full gate** (ADR 1134). Its title is `Selected gate`, its artifact holds `selected.txt`, and it moves no last green commit, feeds no shard times and opens no issue. It runs exactly the names it was given, also those on the weekly list.
- **Still missing for F-1186:** a hosted run with `select_base`, in which the selector itself chooses the set. The hosted runs of ADR 1134 used `only`.

### How safe the choice was shown to be

- **The replay over main's history missed nothing it could be tested on** (ADR 1133). Over 1807 first-parent commits since 2026-11-12, it selects all 14 tests that a gate showed newly failing for a cause in code. Those 14 tests come from only 4 commits, and one of the four was caught by `ALL`. Twelve more newly failing tests were set aside before the replay as timing, flaky or environment; no selection by change can catch those.
- **Most commits are cheap, some are not** (ADR 1133). The median commit selects 0.63 % of the recorded test seconds (limit 10.1 %), because the median commit changes only docs. The mean is 21.3 %, 693 commits select more than 10.1 %, and 72 select `ALL`.
- **Merges of code gain much less** (ADR 1157). Over 40 merges that change Rust source, the median share is 37.1 %. After the narrowing of F-1219 it is the same 37.1 % (ADR 1236).
- **What the selector cannot see** (ADR 1133): a path built from parts that are not literals, and a file read by a child process. If one reader is found and another is not, only the first is selected. The scheduled full gate stays the check for this.

### What happens to tests that the budget cuts

- **The three regressions that started this were selected and then cut** (ADR 1132). In three traced cases the failing binary was chosen by [[push-main]], cut by its budget, and never run afterwards.
- **`scripts/gate_ledger.py` writes a finished gate's line into the [[process-ledger]]** and names the merges that left a newly failing test out (ADR 1136, F-1187, roadmap: partial). The lead runs it by hand; no workflow writes to main. It added 24 missing gate lines, 8 green and 16 red, none lost.
- **The other half is not on main.** That a merge names its left-out binaries, starts their run and is refused while an earlier one is failed is the part of ADR 1135, which is only on a branch. No line of `docs/process/ledger.tsv` has a `left=` entry today.

### How tests are split over the shards

- **The split deals the longest test first to the least loaded shard**, by the times of the newest completed full run on main (ADR 1138). The planned split was already even; the shards ended unevenly because the machines of one run differ in speed by up to 1.6 times. No split made before the run can know that.
- **Recorded times can be scaled by each shard's build time** (ADR 1156, F-1201, roadmap: done), so that a slow machine does not distort the next split.
- **That scaling does not work at present.** Since the build is made once, a shard has no build time of its own, and the times stay unscaled (ADR 1140, amendment 1). In run 50757365385 all four shards print `not scaled` (read from the logs). The follow-up is F-1212 (todo). The split itself still holds: every test runs in exactly one shard.

### What the build costs

- **A sharded Windows run builds once** (ADR 1140, F-1190, roadmap: done). The job `decide` builds all test binaries and uploads them; the shards download them. A failed build or upload falls back to a build in each shard.
- **A shard's median minutes not spent on tests fell from 32.57 to 6.17**, with the same 8 769 tests and the same outcomes (ADR 1140).
- **The run as a whole did not get shorter:** 114.9 min against 109.9 min (ADR 1140). The build now comes before every shard, and that run drew a slow machine for it. What fell is machine time: from a median of 134.18 to 70.2 runner-minutes not spent on tests. Linux shards, runs with one shard and selected runs still build in each job.

### What is only scheduled

- **Four tests run weekly only** (ADRs 1138, 1139, F-1189, roadmap: partial): `m3_w_levels_16_32`, `m3_k_levels_16_32`, `m3_s_levels_16_32` and `m3_w2_levels_16_32` of `pressure_interp_f246`. They print orders of accuracy and assert nothing beyond finishing or converging. A row is added only on the maintainer's word for that test.
- **They run in `.github/workflows/gate-weekly.yml`**, Saturdays 05:00 UTC (ADR 1138). A failure makes a red run with logs and attribution; it opens no issue. The one hosted trial of this workflow used two other, fast tests, and its attribution step has not been run. This reading found no record of a weekly run with the four rows.

### What was measured and not adopted

- **A symbol graph and per-test coverage** as finer selectors (ADR 1157, F-1188, roadmap: done). By the rule registered beforehand: do not build either. Both select all 14 replay tests, but neither brings the median share near 10.1 %.
- **Retiring three "covered" tests** (ADR 1139). The maintainer allowed it only if the pair is shown to be the same computation. Two pairs print the same numbers, but the test that would stay lacks assertions of the other; the third pair solves different meshes. All three are kept.
- **A dependency cache, a split by binary, another linker, fewer and larger test binaries** were options in ADR 1137. None was built; building once met the registered conditions, so the others were not tried (ADR 1140).

### The edit-lock controls in the gate

- **The gate now runs `edit_lock_f855` beside `edit_lock_f755`** and keeps the project folders of a failed [[edit-lock]] test as a zip in the run's artifact (ADR 1161, F-858, roadmap: partial). A passing gate uploads nothing more.
- **Shown locally only** (ADR 1161): a forced failure kept its folder. The same trial on GitHub was not made, because the lead had decided to push nothing that day.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [1132](../../docs/adr/1132-running-only-the-tests-a-change-affects-scoping-record.md) | 2026-12-16 | scoping record (lead) | F-1186, F-1187, F-1188 | Can we run only the tests a change affects? | three items entered; the crate graph alone selects a median of 10.1 % of test seconds per commit that touches a crate | |
| [1133](../../docs/adr/1133-f1186-registration-the-selector-script-and-its-replay-over-mains-history.md) | 2026-12-16 | registration + results | F-1186 | The selector, its replay and its use in `push_main` | done for its part, item partial; 14 of 14 tests selected, median share 0.63 % | 1236 (two rules narrowed) |
| [1134](../../docs/adr/1134-f1186-registration-the-gate-runs-a-given-set-of-binaries.md) | 2026-12-16 | registration, 5 amendments | F-1186 | The gate runs a given set of binaries | partial; G9 to G12 and H4 missed, all remedied; 55 of 55 tests ok in the second hosted run; 16 of 16 mutations | |
| [1136](../../docs/adr/1136-f1187-registration-a-finished-gates-line-and-its-escapes-reach-the-ledger.md) | 2026-12-16 | registration, 2 amendments | F-1187 | A finished gate's line and its escapes reach the ledger | partial; 24 lines added; R0 missed by its set-up; 7 of 7 mutations, M2 only after amendment 2 | |
| [1157](../../docs/adr/1157-f1188-registration-symbol-graph-and-coverage-selection-measured.md) | 2026-12-16 (results 2026-12-17) | registration + results | F-1188 | Would a symbol graph or coverage select less? | done; do not build either: medians 36.4 % (graph) against 37.1 %, and 39.0 % (coverage) against 39.5 % in one shard | |
| [1137](../../docs/adr/1137-the-gates-longest-tests-and-its-build-time-scoping-record.md) | 2026-12-16 | scoping record (lead), with the maintainer's answers | F-1189, F-1190 | The longest tests and the build time | two items entered; the 30 longest tests take 46.6 % of the test time | |
| [1138](../../docs/adr/1138-f1189-registration-a-schedule-only-tier-and-the-split-from-current-times.md) | 2026-12-16 | registration, 1 amendment | F-1189 | A schedule-only tier and the split from current times | partial; tier and weekly workflow built; plan 1.0000 of the even share (bound 1.0624) | 1156 (its open question 1) |
| [1139](../../docs/adr/1139-f1189-registration-the-evidence-for-the-30-longest-tests.md) | 2026-12-16 | registration, 2 amendments | F-1189 | Evidence for the 30 longest tests | partial; table of 30 written, 4 rows on the weekly list, none of the 3 tests retired | |
| [1140](../../docs/adr/1140-f1190-registration-the-gates-build-measured-and-built-once-for-all-shards.md) | 2026-12-16 | registration, 2 amendments | F-1190 | Where the build minutes go, and one build for all shards | done; median non-test minutes of a shard 6.17 (limit 16.29) | |
| [1156](../../docs/adr/1156-f1201-registration-the-split-from-times-scaled-by-build-time.md) | 2026-12-16 | registration, 2 amendments | F-1201 | Scale recorded times by each shard's build time | done in the roadmap, partial by the letter of its rule; plan 1.0000 of the even share, 1.0487 raw | |
| [1161](../../docs/adr/1161-f858-registration-the-gate-runs-edit-lock-f855-and-keeps-a-failed-tests-project-folder.md) | 2026-12-16 | registration, 1 amendment | F-858 | The gate runs `edit_lock_f855` and keeps a failed test's folder | partial; K1 to K10 met, K11 missed, 6 of 6 mutations; no GitHub run made | |

## Key numbers and limits

- **What a gate costs** (ADRs 1132, 1137): run 49646095945 ran 6,852 tests in 38,135 s. 78 % of tests run under 1 s. The 100 tests over 60 s take 63.5 % of the time.
- **Which crates cost most to touch** (ADRs 1132, 1133): a change in core, mesh or linalg selects 93 to 100 % of the binaries, fem 73 %, fv 59 %. Of planted changes, one in the leaf crate `rcfd-mcp` selects 86 of 1370 binaries, one in `rcfd-core` 1364, a new test-data file 84. With the narrowed rule the data file selects 16 of 1444 (ADR 1236).
- **Effect on merges** (ADR 1133): of 40 recent merges, 13 plan as before and 27 add binaries. In 7 of them the one added binary is cut again by the budget. A merge that selects everything plans 1295 binaries, of which about 760 fit in 30 minutes.
- **First hosted selected run, a real miss** (ADR 1134): 14 of 37 `rcfd_runner` tests failed because the narrowed build did not make `rcfd.exe`, which they start. The fix builds one integration test of each package that has a program, since cargo then builds the program too. The second run passed 55 of 55.
- **A selected build is short** (ADR 1134): 5:47 to 6:53 per job, against 23:46 to 38:25 for the full workspace build. A list in `only` must stay under GitHub's 65 535 characters for all inputs; all 1372 names together are 38 704.
- **Escapes in the backfilled ledger lines are an upper bound** (ADR 1136): the script had to infer which merges left a test out, and named 13 merges for one test. The weekly report's count of 20 escaped defects is an upper bound for the same reason.
- **Coverage and symbol graph** (ADR 1157): one shard ran 7.12 times slower in wall time and wrote 17.0 GB of test profiles (16 997 551 856 bytes); the projected 297.2 min for a hosted shard is above the 290 min limit of the gate's test step. None of the 14 replay tests was in the measured shard, so coverage selected them by its fallback only. The symbol graph was exported in 159 s, 287 426 943 bytes. In 1374 pairs of a test and a file, coverage ran a file that the graph does not reach from that test's binary.
- **Where the build minutes go** (ADR 1140): 28.02 min in all: dependencies 3.37, libraries 19.83, test binaries 4.79, of which linking 0.62. The phases overlap: 1 013 of 1 372 test units start before the last library ends, so the library figure holds much of the tests' compiling. The split of linking and compiling is an apportioning, not a direct measurement. The transport: 6.67 GB of files, 2.51 GB compressed, 3.08 min to upload and 2.52 min to download in the build-only run. The registered limit is 7.0 GB, so the files have little room to grow.
- **Machine speed** (ADR 1138): in run 49646095945 the same build took 23:46 on one machine and 38:25 on another, a ratio of 1.62; the tests differed by 1.64. The longest shard took 64.8 min against 53.0 min for a split by that run's own times.
- **The pair `a2t_c1` and `a3`** (ADR 1139): 2657 s and 2015 s in the gate, 61 of 61 printed numbers the same. `a2t_c1` makes four assertions that `a3` lacks, and `a3` three that `a2t_c1` lacks. The pair `d5c` and `d5d` gives the same torque at 128 cells. `d5c` stops unconverged at its cap of 6,000 iterations; `d5d` converges after 6,206. Only `d5c` solves the meshes with 32 and 64 cells.
- **What the weekly list saves** (ADR 1139): its four tests took 1,448 s. By a model on one run's times the longest shard falls from 53.0 to 51.0 minutes. Coverage by another test was tested by a run for 4 of the 30 longest tests only.
- **First green gate with all parts together** (read from the logs of run 50757365385 at 77f20c732b, ledger line of 2026-12-21; no ADR records it): all four shards used the downloaded binaries, 4 tests were left out for the weekly run, 7300 tests were split, and the test steps took 51:13 to 59:32. The longest is about 1.08 of the mean (own arithmetic).

## Contradictions

> [!warning] Contradiction
> **Does each shard build?** `docs/test-process.md:609` says that in a sharded run every shard builds the workspace. ADR 1140 and today's `gate.yml` (job `decide`, step "build the test binaries once for every shard") say a sharded Windows run builds once. ADR 1140 noticed the outdated line and left it to the lead.

> [!warning] Contradiction
> **Is the scaling of times still open?** `docs/test-process.md:619` calls it an open question of ADR 1138. ADR 1156 built it and `docs/roadmap.json` (F-1201) says done. ADR 1140, amendment 1, says it is off from the first run that builds once, and the logs of run 50757365385 agree. The status is also given twice: ADR 1156 (line 246) says partial by the letter of its registered rule, because an amendment exists, and done by the lead's reading.

> [!warning] Contradiction
> **Why was one shard so long?** ADR 1137 (lines 26 to 28) says a split by an older run's times cost about 12 minutes. ADR 1138 (lines 44 to 46) finds that the split did use the latest record, and that the machines differed in speed. **And what does `d5c` assert?** ADR 1137 (line 23) says `d5c` asserts nothing that `d5d` does not. ADR 1139 (D-as) finds two assertions that `d5d` lacks: the solves with 32 and 64 cells must end without a failure.

> [!warning] Contradiction
> **What sets the share of a merge?** ADR 1157 (lines 319 to 323) and the note of F-1188 blame the fallback for files that are not Rust source. ADR 1236 (line 263 and the lines before it) finds this true for the committed mutation patches but not for data files; changed `.rs` files alone already select more than 10.1 % in 33 of 36 merges.

> [!warning] Contradiction
> **Shares of the crates in the same run.** For run 49646095945, ADR 1132 (line 24) gives `rcfd-fv` 53.3 % and `rcfd-api` 25.3 %; ADR 1133 (line 77) gives 55.7 % and 21.8 %. Neither explains the difference. Their counts of newly failing tests also differ (9 with 4 in code, against 26 with 14 in code); ADR 1133 states that one and says its list is its own count.

> [!warning] Contradiction
> **Must the weekly list be empty?** The acceptance of F-1189 in `docs/roadmap.json` still says the list is empty when the item is merged. The list has four rows, and ADR 1139 (amendment 2) quotes the maintainer's answer that restates the clause as "a row is added only on the maintainer's word for that test". The note of F-1189 leaves that edit to the lead.

> [!warning] Contradiction
> **What does F-858 still lack?** The gap in `docs/roadmap.json` asks for a full gate that shows `edit_lock_f855` running with both controls ok. The logs of run 50757365385 show that: `cj_...` and `cc_...` ok, `f2d_...` ignored (`times_hooks.tsv` of shard 1). Whether that run counts was not decided in anything read here; the forced failure on GitHub is still missing (ADR 1161).

## Open questions

For the maintainer:

- **A file that no test reads, such as a wiki page** (ADR 1133, question 1): the agent recommends to let it select everything, as now.
- **A merge that selects everything** (ADR 1133, question 2): keep cutting it to the local budget, or hand the rest to a dispatched gate run? The agent recommends the second; F-1200 (todo) holds it.
- **`a2t_c1` and `a3`** (ADR 1139, question 1): the agent recommends a weekly row for `a2t_c1`; the alternatives edit an existing test, or keep both.
- **`d5c`** (ADR 1139, question 2): retire it, give it a weekly row, or keep it? The agent recommends to retire it.
- **Three long tests that do assert values** (ADR 1139, question 3): `t3d_..._converged_outer_iterations` (502 s), `d1_to_d8_variants` (266 s) and the Blasius test of ADR 0060 (459 s). The agent recommends a weekly row for each.
- **Recorded seconds in the gate's ledger line** (ADR 1136, question 2): should `gate_ledger.py` write `times=`, which changes what the budget cuts? Recommended once ADR 1135 is settled.
- **A build job of its own** (ADR 1140, question 1): clearer to read, but it needs an edit of an existing test. The agent recommends it at the next change of that test.
- **Where coverage runs** (ADR 1157, question 1): locally, as done, or on a hosted runner by a follow-up. The slowdown on a hosted runner is not measured.
- **The GitHub runs for F-858** (ADR 1161, question 1): the agent recommends to count the first full gate on main for one clause and to dispatch one short trial with a forced failure for the other.

For the lead:

- When is the part of ADR 1135 merged, on which the rest of F-1187 depends?
- F-1212: which measure of machine speed can a shard record when it does not build? (ADR 1140)
- F-1235 and F-1236 (both todo) would narrow the selection further, for mutation patches and for changed test files (ADR 1236).
- ADR 1140 registers checks for its amendment 2 but records no results for them.
- Seen in today's `gate.yml` (lines 301 to 302), in no ADR: a selected run that names `edit_lock_f855` but not `edit_lock_f755` skips the feature step, so the controls of ADR 1161 would not run in it.

Answered on 2026-12-16 by the maintainer (ADR 1137): a test may leave the daily gate by a list approved row by row; printed records that assert nothing go to that list; the three "covered" tests are retired only after a run shows the same computation. The answers to ADR 1134's two questions (the dispatcher chooses the shards of a selected run; a selected run also builds the programs) were given by the lead on the maintainer's standing instruction.

## Related

- [[gate]], [[push-main]], [[process-ledger]], [[edit-lock]], [[test-to-adr-index]], [[mutation-testing]], [[rcfd-project]]
- [[adr-thread-daily-gate-and-edit-lock]], [[adr-thread-test-to-adr-attribution]], [[adr-thread-process-measures-and-roadmap-form]]
- [[doc-test-process]], [[roadmap-quality-docs-and-validation]]
