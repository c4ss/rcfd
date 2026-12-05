# ADR 1045: F-967 registration: the checks of ADR 1027 run a fourth time unamended, every mutation applied, guarded and freshly built

Status: **REGISTERED 2026-12-05, written before any run of its checks.** Rule 13 applies: this registration has no clause
of its own and remedies a miss of F-967. Before this text the branch was at
9b8382c91d7fa9b3e81ed6046b2a1579a171fc61 (no file under `crates/`, `example-projects*/` or `docs/case-schema.md` differs
from 7d27439c0f74c91c4a740aec076a53cb5170ee22), and `df -h /e` gave 400 GB free on E: with about 24 GB of free memory.
Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the lead's message of
2026-12-05 (rule 13), within the brief `docs/adr/briefs/f967-sa-relax-nut-second-case.md`
([the brief](briefs/f967-sa-relax-nut-second-case.md)), and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f967-sa-relax-nut-second-case`. Scratch folder
`E:/projects/cfd/w49i-work/f967-sa-relax-nut-second-case-scratch`; `CARGO_TARGET_DIR` is its `target-r4`, a folder no
earlier run used; each mutation builds in its own new folder `mut-run-M1` to `mut-run-M4`; `CARGO_BUILD_JOBS=8`; TMP and
TEMP in the scratch folder.

Size (agent): done; 0; 1; 0; 70000

## Why

[ADR 1027](1027-f967-registration-sa-relax-nut-on-the-flat-plate-and-the-stalled-residuals.md) held every acceptance
clause in its registered run and was partial for a clippy lint, fixed since.
[ADR 1034](1034-f967-registration-adr-1027-checks-run-again-unamended.md) and
[ADR 1039](1039-f967-registration-adr-1027-checks-run-a-third-time-unamended.md) met every other check again, but in both
the committed mutation M1 never ran: in ADR 1034 cargo did not rebuild the test (a stale binary), in ADR 1039 the run
script gave `git apply` a wrong patch path and the copy stayed unmutated. This registration runs ADR 1027's checks once
more on the code of 7d27439c, unamended, with each mutation applied from the exact committed path, guarded and built in a
new target folder. It changes no code, no test and no page.

## What was read

The rules (version 6), AGENTS.md and the brief, read in full at the start of this conversation; ADR 1027, ADR 1034 and ADR
1039 in full in this conversation; the lead's message; ADR 1039's run scripts in the scratch folder; `scripts/process_report.py`
lines 488 to 575 (how it reads a table of checks). Arithmetic beforehand: none.

## How each mutation is run

The committed patch files were listed first: `git ls-files '*.mutation.patch' | grep f967` gives the one path
`crates/rcfd-api/tests/sa_relax_nut_second_case_f967.mutation.patch`, which the script uses verbatim. The script is
`run1045-mut.sh` in the scratch folder. For each of M1 to M4, in this order, one at a time:

1. a new `git archive 7d27439c` copy under the scratch folder; the script stops if the mutation's target folder exists;
2. the mutation applied: M1 by `git apply` of the committed path above (the script stops if the file is missing or
   `git apply` fails); M2 and M3 by `sed` on `crates/rcfd-turb/src/sa.rs` (line 901, the denominator `+ 2.0 * nu`; line
   894, `self.relax_nut` to `1.0`); M4 by `sed` on `docs/case-schema.md` (the phrase `turbulence.relax_nut = 1.0` in the
   `spalart_allmaras` paragraph changed so the phrase is gone);
3. the guard: `grep` for the mutated line in the copy (M1 `const RELAX_NUT: f64 = 0.5;`; M2 the line with `2.0 * nu`; M3
   line 894 alone equal to `1.0`; M4 the changed sentence), and a `diff` of the file against the worktree's that must not
   be empty; the script stops unless both hold;
4. `cargo test -p rcfd-api --release --test sa_relax_nut_second_case_f967 --no-run --target-dir <new folder>`; the script
   stops unless the log shows `Compiling rcfd-api`;
5. the test with its filter (M1 `f967_ft1`, M2 `f967_ft2`, M3 `f967_nc1`, M4 `f967_doc`) with the same target folder.

**Dry run before this registration**: the script was run in a dry mode (steps 1 to 3 only, no build, no test, copies
`copy-dry-M1` to `copy-dry-M4`). All four guards passed: M1 `git apply` reported "Applied patch
crates/rcfd-api/tests/sa_relax_nut_second_case_f967.rs cleanly" and line 32 read `const RELAX_NUT: f64 = 0.5;`; M2 line
901 held `+ 2.0 * nu`; M3 line 894 read `1.0`; M4 line 193 of the page held the changed sentence. The first dry run showed
that the M3 guard read lines 893 to 896, where the unmutated `else` branch also holds `1.0`; it was narrowed to line 894
and checked to reject the unmutated line, and the not-empty `diff` was added; the dry run was then made again with the
same result. No check of this registration ran.

## Table of checks (ADR 1027's rows, limits and sources unchanged)

| Id | Check | Limit | Source of the limit | Expected | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| step 0 | `python scripts/fmt_check.py rcfd-api`; `cargo clippy -p rcfd-api --all-targets -- -D warnings`; first, before any other check | clean; clean | rule 7; ADR 1027 row F | clean | n/a | code verification |
| N1 | `git diff --stat 9b8382c9 <head>` with the head the commit of this registration and the head of the addendum names only this ADR and `docs/roadmap/proposals/1045-F-967.json` | none other | the lead's message (no code or test change) | holds | n/a | unchanged default output |
| E | as ADR 1027 row E, `git diff --stat e24e19c2 <head>` | no file under `crates/*/src/`, no existing test, golden, hash table or example case | ADR 1027, E | holds | n/a | unchanged default output |
| BH | `cargo test -p rcfd-api --release --test baseline_hashes` | passes | ADR 1027, BH | passes | n/a | unchanged default output |
| DOC | `f967_doc_pages_name_the_setting` | as ADR 1027 | ADR 1027, DOC | holds | n/a | code verification |
| DX | `case_schema_page`, `case_hashes_w48u`, `example_projects_w48h` | pass | ADR 1027, DX | pass | n/a | unchanged default output |
| P-S1 | ADR 1027 P-S1 | converged; < 0.05 | ADR 1027 (ADR 0014, S1) | +2.97 % | 1.7 | validation |
| P-S2 | ADR 1027 P-S2, held as `f967_p_s2_cf_vs_power_law_known_miss` | converged; < 0.05 each | ADR 1027 (ADR 0014, S2) | the known miss, +5.29 % at x = 1.0 | 0.95 | validation |
| P-S3 | ADR 1027 P-S3 | converged; < 0.05 each | ADR 1027 (ADR 0014, S3) | 4.1 % at most | 1.2 | validation |
| P-S4 | ADR 1027 P-S4 | converged; < 0.05 each | ADR 1027 (ADR 0014, S4) | 3.36 % at most | 1.5 | validation |
| P-S5 | ADR 1027 P-S5 | converged; y+ 20 to 60; < 0.10 | ADR 1027 (ADR 0014, S5) | +5.81 %, y+ 31.7 | 1.7 | validation |
| P-S6 | ADR 1027 P-S6 | converged; < 0.05 | ADR 1027 (ADR 0014, S6) | +2.97 % | 1.7 | validation |
| D13, D16 | reproduction of ADR 0772's RN-a13 and RN-a16 | 8000 iterations; equal bits | ADR 1027, D | equal | n/a | code verification |
| DT13, DT16 | reproduction of ADR 0760's SA-a13 and SA-a16 | 777 and 2008 iterations; equal bits | ADR 1027, DT | equal | n/a | code verification |
| M | recomputed measure against `nut_change` (R, T, FT2) | relative <= 1e-12 | ADR 1027, M | 0 | n/a | code verification |
| Q13, Q16 | the diagnosis, which target | one target held at no iteration of the window | ADR 1027, Q | res_nut never met | n/a | solution verification |
| L13, L16 | the diagnosis, where | dominant cell share >= 0.5 | ADR 1027, L | cells 271 and 310, share 1.0 | n/a | solution verification |
| Y13, Y16 | the diagnosis, how | one class named | ADR 1027, Y | period-2, not decaying | n/a | solution verification |
| X13, X16 | the switch to 0.5 | met within 3000; <= 0.018 | ADR 1027, X | met | n/a | solution verification |
| Z13, Z16 | the switch to 1.0, held as `*_known_miss` | not met in 3000; <= 0.018 | ADR 1027, Z | the known misses | n/a | solution verification |
| FT1, NC1, FT2, NC2 | the fast tests and their controls | as ADR 1027 | ADR 1027, FT1, NC1, FT2, NC2 | pass | n/a | code verification |
| F | `cargo test -p rcfd-api --release --lib`; `cargo test -p rcfd-cli --release --test docs_site` | pass | rule 7; ADR 1027, F | pass | n/a | code verification |
| MU1 | M1, the committed patch, applied by `git apply` from the committed path, guarded, on a fresh build | guard passes; log shows `Compiling rcfd-api`; FT1 fails | ADR 1027, M1 | caught | n/a | code verification |
| MU2 | M2, guarded, on a fresh build | guard passes; the same log line; FT2 fails | ADR 1027, M2 | caught | n/a | code verification |
| MU3 | M3, guarded, on a fresh build | guard passes; the same log line; NC1 fails | ADR 1027, M3 | caught | n/a | code verification |
| MU4 | M4, guarded, on a fresh build | guard passes; the same log line; DOC fails | ADR 1027, M4 | caught | n/a | code verification |
| P | `python scripts/process_report.py --check`; `python scripts/roadmap_proposals.py check --start 1148` on the proposal | no failure of this work (ADR 1034's row of kind "as there" and the not-current `docs/adr/index.md` are named, not edited) | rules 7 and 9 | as said | n/a | code verification |

The heavy tests run as in ADR 1039: the test binary of this registration's commit built in `target-r4`, one thread a
heavy run, the mesh M1w-far500 of ADR 1027 in the scratch folder, the four aerofoil chains and the plates in four
parallel lines. At most four processes run at a time, cargo builds counted: step 0, the build of the test binary, the
non-heavy checks and the mutations run one at a time, and none of them while the heavy runs are going. The known misses
held as `*_known_miss` (P-S2, Z13, Z16) are run with `--ignored` and count as ADR 1027 registered them: a failure with the
recorded numbers holds them; a pass is reported. Each check runs once.

## Decision rule

**done** for F-967 if every check above is met in this run with no amendment (the known misses counting as ADR 1027
registered them) and MU1 to MU4 are each caught on a fresh build with the guard passed; **partial** otherwise, with the
row that missed.

## What is not covered

ADR 1027's list, unchanged: ADR 0159's M2w, any other mesh, angle or model, Linux, a remedy of the stall, the default
question.

## Addendum 1: results (2026-12-05)

Registration 5719af46, alone; this addendum and `docs/roadmap/proposals/1045-F-967.json` in the next commit. Step 0 ran
first; then the test binary of 5719af46 (no code differs from 7d27439c) was built in `target-r4` (its log shows
`Compiling rcfd-api`), the fast tests and the heavy runs ran from it (release, one thread a heavy run, four lines), then
the other checks and the mutations one at a time. At most four processes ran at a time, cargo builds counted. Each check
ran once.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| step 0 | clean; clean | `fmt_check` exit 0 (332 files); clippy exit 0 | **yes** |
| N1 | only this ADR and the proposal since 9b8382c9 | `git diff --stat 9b8382c9 5719af46`: this ADR only; the addendum's commit is checked in the report | **yes** |
| E | as ADR 1027 | against e24e19c2: ADRs 1027, 1034, 1039, 1045, the test and its patch, `docs/case-schema.md`, the two notes pages, the proposals of ADRs 1027, 1034 and 1039; no file under `crates/*/src/`, no existing test, golden, hash table or example case | **yes** |
| BH | passes | 3 passed, 1 ignored | **yes** |
| DOC, FT1, NC1, FT2, NC2 | as ADR 1027 | 5 passed | **yes** |
| DX | pass | `case_schema_page` 2, `case_hashes_w48u` 1, `example_projects_w48h` 22 passed (3 ignored) | **yes** |
| P-S1, P-S3 to P-S6 | as ADR 1027 | converged in 2181 (y+ 0.5, `auto` and `resolved`) and 361 (y+ 30) iterations; Cf(0.97) +2.97 % from TMR; White -4.09 to -3.05 %; theory +2.29, -3.36, -3.08 %; +5.81 % at y+ 31.66 | **yes** |
| P-S2 (known miss) | 5 % | +5.29 % at x = 1.0; the record fails as registered | held as registered |
| D13, D16 | 8000; equal bits | 8000 both; cl_eff 1.3428856874240052 and 1.5435706700189702, equal bits | **yes** |
| DT13, DT16 | 777, 2008; equal bits | 777 and 2008; equal bits | **yes** |
| M | <= 1e-12 | 0 | **yes** |
| Q13, Q16 | one target never met | res_nut met in 0 % of the window, res_u and res_p in 100 %, at both angles | **yes** |
| L13, L16 | share >= 0.5 | cell 271 and cell 310, share 1.0, "near wall"; 422 and 1211 cells above the target at the end | **yes** |
| Y13, Y16 | a class | period-2 oscillation, not decaying, at both | **yes** |
| X13, X16 | met within 3000; <= 0.018 | met after 38 iterations, +4.9e-7; after 138, +4.0e-6 | **yes** |
| Z13, Z16 (known misses) | not met in 3000 | met again after 472 and 1 iterations (+3.2e-7, +9.3e-9); the records fail as registered | held as registered |
| F, `--lib` | pass | exit 0 (see Deviations) | **yes** |
| F, `docs_site` | pass | in the report | see the report |
| MU1 | guard; `Compiling rcfd-api`; FT1 fails | `git apply` of `crates/rcfd-api/tests/sa_relax_nut_second_case_f967.mutation.patch`: "Applied patch ... cleanly"; guard line 32 `const RELAX_NUT: f64 = 0.5;`; fresh build `Compiling rcfd-api` in `mut-run-M1`; FT1 failed: 141599 cell updates whose nut is not the value of their nuTilda | **yes, caught** |
| MU2 | guard; the same line; FT2 fails | guard line 901 `+ 2.0 * nu`; fresh build; FT2 failed, relative difference 8.677e-1 | **yes, caught** |
| MU3 | guard; the same line; NC1 fails | guard line 894 `1.0`; fresh build; NC1 failed ("the relation holds with relax_nut 0.5 too") | **yes, caught** |
| MU4 | guard; the same line; DOC fails | guard line 193 of the page; fresh build; DOC failed ("'relax_nut = 1.0' missing") | **yes, caught** |
| P | no failure of this work | in the report | see the report |

The four heavy records written by the tests (`diag-R13`, `diag-R16`, `diag-T13`, `diag-T16`) are byte for byte equal to
ADR 1039's, and the plate logs equal ADR 1039's apart from times.

### Deviations

- The `--lib` run's output was filtered by my check script through `head -40`, which cut the line `test result`: the log
  holds 67 test lines marked `ok` and the cargo exit status 0, not the count. It was not run again.

### Size

Actual: done; 0 further registrations, no amendment; 1 heavy batch (four aerofoil chains of 4 to 23 minutes and the plates,
about 23 minutes of wall time); 0 questions; about 70 000 bytes read.

### Decision by the registered rule

Every check of ADR 1027 is met in this run with no amendment, the known misses P-S2, Z13 and Z16 hold as ADR 1027
registered them, and MU1 to MU4 are each caught on a fresh build with the guard passed; `docs_site` and P are given in the
report. By the rule: **done**, provided `docs_site` passes and P names no failure of this work.

### For the lead: roadmap entries

Status proposed: done.

> ADR 1045, 2026-12-05, done by its registered rule: ADR 1027's checks run a fourth time unamended on the code of 7d27439c, every check met with the same numbers (fmt and clippy clean first, the plate rows, the diagnosis and the switches, the known misses P-S2, Z13 and Z16 as registered), and all four mutations caught on fresh builds with a guard on the mutated text, the committed M1 applied by git apply from its committed path and caught by FT1.
