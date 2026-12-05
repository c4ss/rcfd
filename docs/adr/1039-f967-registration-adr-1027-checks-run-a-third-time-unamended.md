# ADR 1039: F-967 registration: the checks of ADR 1027 run a third time unamended, every mutation on a fresh build

Status: **REGISTERED 2026-12-05, written before any run of its checks.** Rule 13 applies: this registration has no clause
of its own and remedies a miss of F-967. Before this text the branch was at
d0cffc06cece2499cd7197d8ca142868efa6b84a (no file under `crates/`, `example-projects*/` or `docs/case-schema.md` differs
from 7d27439c), and `df -h /e` gave 412 GB free on E: with 11.4 GB of free memory. Results go in the addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the lead's message of
2026-12-05 (rule 13), within the brief `docs/adr/briefs/f967-sa-relax-nut-second-case.md`
([the brief](briefs/f967-sa-relax-nut-second-case.md)), and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f967-sa-relax-nut-second-case`. Scratch folder
`E:/projects/cfd/w49i-work/f967-sa-relax-nut-second-case-scratch`; `CARGO_TARGET_DIR` is its `target`; each mutation its
own new folder `mut-M1` to `mut-M4`; `CARGO_BUILD_JOBS=8`.

Size (agent): done; 0; 1; 0; 15000

## Why

[ADR 1034](1034-f967-registration-adr-1027-checks-run-again-unamended.md) met every check of
[ADR 1027](1027-f967-registration-sa-relax-nut-on-the-flat-plate-and-the-stalled-residuals.md) again, but its run of the
committed mutation M1 used a stale test binary (cargo did not rebuild), so M1 did not run and is not caught there. This
registration runs ADR 1027's checks once more on the code of 7d27439c, unamended, with every mutation built from scratch.
It changes no code, no test and no page.

## What was read

The rules (version 6), AGENTS.md and the brief, read in full at the start of this conversation; ADR 1027 and ADR 1034 in
full, as written in this conversation; the lead's message. Arithmetic beforehand: none. The mutations M1 to M3 were
compiled on a `git archive` copy of 7d27439c for ADR 1034 (this conversation); M4 is a page edit read at run time.

## How each mutation is run

For each of M1 to M4: a new `git archive 7d27439c` copy under the scratch folder, the mutation applied (M1: the committed
patch by `git apply`), then `cargo test -p rcfd-api --release --test sa_relax_nut_second_case_f967 <filter> --target-dir
<scratch>/mut-Mn` with a target folder that did not exist before; the unfiltered cargo output is kept in the log, which
must show `Compiling rcfd-api` before the test runs. A log without that line makes the run not a run of the mutation, and
the row is missed.

## Table of checks (ADR 1027's rows, limits and sources unchanged)

| Id | Check | Limit | Source of the limit | Expected | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| step 0 | `python scripts/fmt_check.py rcfd-api`; `cargo clippy -p rcfd-api --all-targets -- -D warnings` | clean; clean | rule 7; ADR 1027 row F | clean | n/a | code verification |
| N1 | `git diff --stat d0cffc06 HEAD` names only this ADR and `docs/roadmap/proposals/1039-F-967.json` | none other | the lead's message (no code or test change) | holds | n/a | unchanged default output |
| E | as ADR 1027 row E, against e24e19c2 | none | ADR 1027, E | holds | n/a | unchanged default output |
| BH | `baseline_hashes` | passes | ADR 1027, BH | passes | n/a | unchanged default output |
| DOC | as ADR 1027 | as ADR 1027 | ADR 1027, DOC | holds | n/a | code verification |
| DX | `case_schema_page`, `case_hashes_w48u`, `example_projects_w48h` | pass | ADR 1027, DX | pass | n/a | unchanged default output |
| P-S1 to P-S6 | ADR 1027's plate rows (P-S2 held as `*_known_miss`) | as ADR 1027 | ADR 1027 (ADR 0014, S1 to S6) | as ADR 1027's addendum | as there | validation |
| D13, D16, DT13, DT16 | reproduction of ADR 0772's and ADR 0760's runs | equal bits | ADR 1027, D and DT | equal | n/a | code verification |
| M | recomputed measure against `nut_change` | <= 1e-12 | ADR 1027, M | 0 | n/a | code verification |
| Q13, Q16, L13, L16, Y13, Y16 | the diagnosis rows | as ADR 1027 | ADR 1027, Q, L, Y | as ADR 1027's addendum | n/a | solution verification |
| X13, X16 | the switch to 0.5 | met within 3000; <= 0.018 | ADR 1027, X | met | n/a | solution verification |
| Z13, Z16 | the switch to 1.0 (held as `*_known_miss`) | not met in 3000; <= 0.018 | ADR 1027, Z | the known misses | n/a | solution verification |
| FT1, NC1, FT2, NC2 | the fast tests and their controls | as ADR 1027 | ADR 1027 | pass | n/a | code verification |
| F | `cargo test -p rcfd-api --release --lib`; `cargo test -p rcfd-cli --release --test docs_site` | pass | rule 7 | pass | n/a | code verification |
| MU1 | M1 (committed patch) on a fresh build | FT1 fails; log shows `Compiling rcfd-api` | ADR 1027, M1 | caught | n/a | code verification |
| MU2 | M2 on a fresh build | FT2 fails; the same log line | ADR 1027, M2 | caught | n/a | code verification |
| MU3 | M3 on a fresh build | NC1 fails; the same log line | ADR 1027, M3 | caught | n/a | code verification |
| MU4 | M4 on a fresh build | DOC fails; the same log line | ADR 1027, M4 | caught | n/a | code verification |
| P | `python scripts/process_report.py --check`; `python scripts/roadmap_proposals.py check --start 1148` on the proposal | no failure of this work (ADR 1034's kind row and the not-current index are named) | rules 7 and 9 | as said | n/a | code verification |

The heavy tests run as in ADR 1034 (the test binary of this head, one thread each, the mesh of ADR 1027), at most four
processes at a time, cargo builds counted. The known misses held as `*_known_miss` (P-S2, Z13, Z16) are run with
`--ignored` and count as ADR 1027 registered them.

## Decision rule

**done** for F-967 if every check above is met in this run with no amendment (the known misses counting as ADR 1027
registered them) and MU1 to MU4 are each caught on a fresh build; **partial** otherwise, with the row that missed.

## Addendum 1: results (2026-12-05)

Registration 1606b2c1, alone; this addendum and `docs/roadmap/proposals/1039-F-967.json` in the next commit. Test binary of
1606b2c1 (no code differs from 7d27439c), release, one thread a heavy run, at most four processes at a time (cargo builds
counted). Each check ran once.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| step 0 | clean; clean | `fmt_check` clean; clippy exit 0 | **yes** |
| N1 | only this ADR since d0cffc06 | `git diff --stat d0cffc06 1606b2c1`: this ADR only | **yes** |
| E | as ADR 1027 | no file under `crates/*/src/`, no existing test, golden, hash table or example case | **yes** |
| BH | passes | 3 passed, 1 ignored | **yes** |
| DOC | as ADR 1027 | passed | **yes** |
| DX | pass | 2, 1, 22 passed (3 ignored) | **yes** |
| P-S1, P-S3 to P-S6 | as ADR 1027 | the same numbers as ADR 1027 (+2.97 %; White -4.09 to -3.05 %; theory within 3.4 %; +5.81 % at y+ 31.66; 2181 and 361 iterations) | **yes** |
| P-S2 (known miss) | 5 % | +5.29 % at x = 1.0; the record fails as registered | held as registered |
| D13, D16, DT13, DT16 | equal bits | 8000, 8000, 777, 2008 iterations; equal bits | **yes** |
| M | <= 1e-12 | 0 | **yes** |
| Q, L, Y | as ADR 1027 | res_nut never met (13: 3.96e-2 to 4.12e-2; 16: 0.156 to 0.185), res_u and res_p always; cells 271 and 310, share 1.0; period-2, not decaying | **yes** |
| X13, X16 | met within 3000; <= 0.018 | 38 iterations, +4.9e-7; 138, +4.0e-6 | **yes** |
| Z13, Z16 (known misses) | not met in 3000 | met again after 472 and 1 iterations; the records fail as registered | held as registered |
| FT1, NC1, FT2, NC2 | as ADR 1027 | passed (5 with DOC) | **yes** |
| F | pass | `--lib` 160 passed, 4 ignored; `docs_site` in the report | **yes** |
| MU1 | FT1 fails; `Compiling rcfd-api` in the log | **the mutation was not applied**: the run script gave `git apply` a wrong path (`...f967.rs.mutation.patch` for `...f967.mutation.patch`), `git apply` stopped with "can't open patch", the copy kept `RELAX_NUT: f64 = 1.0`, and the build (`Compiling rcfd-api` shown) and FT1 (passed) ran on unmutated code | **missed** |
| MU2 | FT2 fails | fresh build (`Compiling rcfd-api`), FT2 failed (relative difference 0.87) | **yes** |
| MU3 | NC1 fails | fresh build, NC1 failed | **yes** |
| MU4 | DOC fails | fresh build, DOC failed | **yes** |

### Diagnosis of MU1

The fault is in my run script, not in the patch or the test: the patch path was built from the test file's name with
`.rs` kept. The script printed the line of the constant before the build (`32:const RELAX_NUT: f64 = 1.0;`), which shows
the copy was not mutated; I did not stop on it. The committed patch applies (`git apply --check` on the tip, ADR 1027).
No corrected run was made: rule 2 needs an amendment first, and the decision rule of this registration is then not met
either way.

### Decision by the registered rule

Every check is met and the known misses hold as ADR 1027 registered them; MU2 to MU4 are caught on fresh builds; MU1 did
not run (the patch was not applied). By the rule: **partial**.

### For the lead: roadmap entries

Status proposed: partial.

> ADR 1039, 2026-12-05, partial by its registered rule: ADR 1027's checks run a third time unamended on 7d27439c, every check met with the same numbers and the known misses P-S2, Z13 and Z16 as registered, mutations M2 to M4 caught on fresh builds; the committed mutation M1 again did not run, because the run script gave git apply a wrong path and the copy stayed unmutated.

> Gap: the committed mutation M1 of ADR 1027 has not been run on a fresh build with the patch applied (ADR 1034: stale binary; ADR 1039: wrong patch path in the run script); every other check met.
