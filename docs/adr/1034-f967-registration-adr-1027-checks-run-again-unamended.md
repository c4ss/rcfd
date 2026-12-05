# ADR 1034: F-967 registration: the checks of ADR 1027 run again unamended

Status: **REGISTERED 2026-12-05, written before any run of its checks.** Rule 13 applies: this registration has no clause
of its own and remedies a miss of F-967. Before this text the branch was at
7d27439c0f74c91c4a740aec076a53cb5170ee22, and `df -h /e` gave 423 GB free on E: with 13.4 GB of free memory. Results go in
the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the lead's message of
2026-12-05 (rule 13), within the brief `docs/adr/briefs/f967-sa-relax-nut-second-case.md`
([the brief](briefs/f967-sa-relax-nut-second-case.md)), and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f967-sa-relax-nut-second-case`. Scratch folder
`E:/projects/cfd/w49i-work/f967-sa-relax-nut-second-case-scratch`; `CARGO_TARGET_DIR` is its `target` (`target-mut` for the
mutations); `CARGO_BUILD_JOBS=8`.

Size (agent): done; 0; 1; 0; 20000

## Why

[ADR 1027](1027-f967-registration-sa-relax-nut-on-the-flat-plate-and-the-stalled-residuals.md) held every acceptance
clause in its registered run. Its verdict was partial for one reason: clippy of the new test failed in its registered run
(one lint, fixed in 63208636). This registration runs ADR 1027's checks once more on head 7d27439c, unamended, clippy and
fmt first. It changes no code, no test and no page.

The lead's answers to ADR 1027's questions (2026-12-05, on the maintainer's standing instruction of 2026-11-26): question 1
no (M2w is not run), question 2 no (0.5 stays the default; the setting is named for runs near stall). They are recorded in
the addendum of this ADR, since ADR 1027 is append-only on its branch and the lead writes answers on main.

## What was read

The rules (version 6), AGENTS.md and the brief, read in full at the start of this conversation; ADR 1027 in full, as
written in this conversation, with its addendum 1; the lead's message. Arithmetic beforehand: none. Compilation
beforehand, as the lead asked: each mutation M1 to M3 was applied to a `git archive` copy of 7d27439c and the test target
was built (`cargo test --release -p rcfd-api --test sa_relax_nut_second_case_f967 --no-run`, `target-mut`); M4 is an edit
of a page read at run time and needs no build.

## The checks (ADR 1027's, unchanged)

Every row of ADR 1027's table of checks, with its limit, source and kind as registered there, in this order, each run
once, at most four processes at a time:

| Id | Check | Limit | Source of the limit | Expected | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| step 0 | `python scripts/fmt_check.py rcfd-api`; `cargo clippy -p rcfd-api --all-targets -- -D warnings` | clean; clean | rule 7; ADR 1027 row F | clean | n/a | code verification |
| N1 | `git diff --stat 7d27439c HEAD` names only this ADR and `docs/roadmap/proposals/1034-F-967.json`; `git diff --stat e24e19c2 HEAD` as ADR 1027 row E (no file under `crates/*/src/`, no existing test, golden, hash table or example case) | none other | rule 3; the lead's message (no code or test change) | holds | n/a | unchanged default output |
| ADR 1027 rows | E, BH, DOC, DX, P-S1 to P-S6, D13, D16, DT13, DT16, M, Q13, Q16, L13, L16, Y13, Y16, X13, X16, Z13, Z16, FT1, NC1, FT2, NC2, F (`--lib`, `docs_site`), P | as registered in ADR 1027 | ADR 1027, its table of checks | as ADR 1027's addendum 1 measured | as there | as there |
| MU | M1 to M4 of ADR 1027, on a scratch copy of 7d27439c, each caught by its named check | caught | ADR 1027, negative controls and mutations | caught | n/a | code verification |

The heavy tests run as in ADR 1027: the six plate rows and the twin (three processes over two batches) and the four
aerofoil chains, the test binary of 7d27439c, one thread each, the mesh of ADR 1027 (built by ADR 0167's driver in the
scratch folder). The known misses held as `*_known_miss` (P-S2, and Z13 and Z16 inside the T chains) are run with
`--ignored` and count as ADR 1027 registered them: a failure with the recorded numbers holds them; a pass is reported.

## Decision rule

**done** for F-967 if every check above is met in this run with no amendment (the known misses held as `*_known_miss`
stay as they are and count as ADR 1027 registered them), and each mutation is caught; **partial** otherwise, with the row
that missed.

## Addendum 1: results (2026-12-05)

Registration f87a533c, alone; this addendum and `docs/roadmap/proposals/1034-F-967.json` in the next commit. Test binary of
f87a533c (no code differs from 7d27439c), release, one thread a heavy run, at most four processes at a time. Each check
ran once, except as said under "Deviations".

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| step 0 | fmt clean; clippy clean | `fmt_check` clean; clippy clean (exit 0) | **yes** |
| N1 | only this ADR (and the proposal) since 7d27439c; E as ADR 1027 | `git diff --stat 7d27439c f87a533c`: this ADR only; against e24e19c2: ADR 1027, ADR 1034, the test and its patch, `docs/case-schema.md`, the two notes pages, the proposal of ADR 1027 | **yes** |
| BH | passes | 3 passed, 1 ignored | **yes** |
| `--lib` | passes | 160 passed, 4 ignored | **yes** |
| DX | pass | `case_schema_page` 2, `case_hashes_w48u` 1, `example_projects_w48h` 22 passed (3 ignored) | **yes** |
| DOC, FT1, NC1, FT2, NC2 | as ADR 1027 | 5 passed | **yes** |
| P-S1, P-S3 to P-S6 | as ADR 1027 | converged in 2181 (y+ 0.5, both modes) and 361 (y+ 30) iterations; +2.97 %; White -4.09 to -3.05 %; theory +2.29, -3.36, -3.08 %; +5.81 % at y+ 31.66; the same numbers as ADR 1027 | **yes** |
| P-S2 (known miss) | 5 % | +5.29 % at x = 1.0; the ignored record fails as registered | held as registered |
| D13, D16 | 8000; equal bits | 8000; equal bits | **yes** |
| DT13, DT16 | 777, 2008; equal bits | 777, 2008; equal bits | **yes** |
| M | <= 1e-12 | 0 | **yes** |
| Q13, Q16 | one target never met | res_nut 0 % (13: 3.96e-2 to 4.12e-2; 16: 0.156 to 0.185); res_u and res_p 100 % | **yes** |
| L13, L16 | share >= 0.5 | cell 271, 1.0; cell 310, 1.0; 422 and 1211 cells above the target | **yes** |
| Y13, Y16 | a class | period-2, not decaying (ratio 0.9999998; 1.0) | **yes** |
| X13, X16 | met within 3000; <= 0.018 | 38 iterations, +4.9e-7; 138, +4.0e-6 | **yes** |
| Z13, Z16 (known misses) | not met in 3000 | met again after 472 and 1 iterations; the ignored records fail as registered | held as registered |
| `docs_site`, P | pass; no failure of this work | in the report | see the report |

Every heavy number equals ADR 1027's run to the printed digits.

### Mutations (scratch copy of 7d27439c, `target-mut`, release, each run once)

| Id | What failed |
| --- | --- |
| M1 (committed patch) | **not caught in this run**: FT1 passed |
| M2 | FT2 (relative difference 0.87) |
| M3 | NC1 |
| M4 | DOC |

**Diagnosis of M1.** The patch was applied (the file held `RELAX_NUT: f64 = 0.5` when the command ran), but the run lasted
about 10 seconds (the copy of the original file was made at 04:14:12 and the file was restored at 04:14:22), where a
release rebuild of this test takes about a minute: cargo did not rebuild the test, and the run used the binary built
before from the unmutated file. The set-up of that run was defective; the mutation itself was not run. A build of the
mutated file made afterwards to see this (`--no-run -v`, not run) compiled the test. In ADR 1027 the same mutation was
built and failed FT1 (141 599 cell updates off the relation), and the lead's push script applies the committed patch to
a clean build.

### Deviations

- The first script for BH, `--lib` and DX ran none of them (a script error: the helper function was lost by an edit);
  they were then run once, above.
- M1, above. No corrected run was made: by rule 2 it would need an amendment first, and the decision rule of this
  registration is then not met either way.

### Decision by the registered rule

Every check is met, the known misses hold as ADR 1027 registered them, and three of the four mutations are caught; M1
was not caught in its run, because the run used a stale binary. By the rule: **partial**.

### For the lead: roadmap entries

Status proposed: partial.

> ADR 1034, 2026-12-05, partial by its registered rule: ADR 1027's checks run again unamended on 7d27439c, every check met with the same numbers (fmt and clippy clean, the plate's rows and the diagnosis rows as ADR 1027, the known misses P-S2, Z13 and Z16 as registered), mutations M2 to M4 caught; the committed mutation M1 was not caught because its run used a stale test binary (no rebuild), so the mutation itself did not run.

> Gap: the committed mutation M1 of ADR 1027 was not run on a fresh build in ADR 1034 (stale binary); every other check met.

## Amendment 1 (2026-12-05, after the run): the kind of the row "ADR 1027 rows"

`python scripts/process_report.py --check` fails on this registration: the row "ADR 1027 rows" of its table of checks has
the kind "as there", which is not one of the four. The row is not a check of its own; it stands for ADR 1027's rows, each
with the kind ADR 1027 gives it (unchanged default output, code verification, solution verification or validation). The
table cannot be edited (rule 18), and the process report takes a later table of kinds only where the table has no column
"kind". For the lead: the line `1034-f967-registration-adr-1027-checks-run-again-unamended.md: ADR 1027 rows` in
`exceptions/registration-kind.txt` would pass it over, as that file is meant for a row that is not a check. Nothing was
run again and no result changes.
