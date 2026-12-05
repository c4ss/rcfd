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
