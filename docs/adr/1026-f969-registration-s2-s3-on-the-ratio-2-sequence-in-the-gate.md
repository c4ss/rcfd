# ADR 1026 (F-969): never merged, superseded by [ADR 1379](1379-f969-registration-the-laminar-step-at-re-800-with-the-inlet-of-each-source.md), kept as a record

# ADR 1026: F-969 registration: S1 to S3 on ADR 0060's ratio 2 sequence in a test the gate runs

Status: **REGISTERED 2026-12-05, written before any code of this registration and before any run of its checks.** Rule 13
applies: this registration has no clause of its own; it remedies the misses of S2g and S3g of
[ADR 1022](1022-f969-registration-laminar-step-re800-in-the-gate.md) under F-969. Before this text the branch was at
694a96511 (the head of ADR 1022's work, the fixed base of this one). Results go in the addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the lead's message of
2026-12-05, which took option (a) of ADR 1022's open question 1 on the maintainer's standing instruction of 2026-11-26 (go
with the recommended option always), within the brief `docs/adr/briefs/f969-bfs-re800-reattachment.md`
([the brief](briefs/f969-bfs-re800-reattachment.md)), and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f969-bfs-re800-reattachment`, at
694a96511728c91eb38de8146c242bfcb39cc208.
Scratch folder `E:/projects/cfd/w49i-work/f969-bfs-re800-reattachment-scratch`; `CARGO_TARGET_DIR` its `target`.

Size (agent): partial; 1; 0; 1; 40000

## What was read

Everything read for ADR 1022 (its section "What was read"), and in addition, at 694a96511: `scripts/gate_limits.tsv` in
full (header comment: "A new row needs a registration that gives the measured times it rests on. scripts/gate_limit_check.py
reads the same table: a test must take at most half its limit"; two rows, both ADR 0740, limit 10800 s);
`scripts/gate_limit_check.py` in full (it judges each row from the times of at least three full gates: outcome `ok` and
at most half the limit); `scripts/gate_test.py` `read_limits` and `test_limit` (lines 120 to 160: a row's limit replaces
the default of 3600 s); `scripts/test_gate_limits_f849.py` lines 1 to 60 and a search of it for the table; a search of
`scripts`, `crates` and `.github` for `gate_limits.tsv` (read by `gate_test.py`, `gate_attribute.py`,
`gate_limit_check.py`, `.github/workflows/gate.yml` and the test above); the head of `scripts/fmt_check.py`.

**The finding that decides this registration.** `scripts/test_gate_limits_f849.py`, test
`test_g2_the_committed_table_has_the_two_rows_and_each_is_a_test_that_is_not_ignored` (lines 49 to 53), asserts
`gt.read_limits(TABLE) == {A3: 10800.0, A2T: 10800.0}` and that the `adr` column is exactly `["0740", "0740"]`. A third
row in `scripts/gate_limits.tsv` makes that existing test fail. Adding the row is therefore not an additive row alone: it
needs an edit of an existing test, which rule 2 forbids and which the lead's message names as the condition to stop after
this registration and report. The work stops here; nothing below is coded or run.

## Design (registered, not carried out)

A new test file `crates/rcfd-api/tests/validation_bfs_step_gate_f969.rs` (header `ADR 1026`, `F-969`), not ignored, with
one test `s1_to_s3_step_re_d_800_ratio_2_sequence_within_the_published_values`: the set-up of ADR 1022 (V2 of ADR 0060,
unchanged) on ADR 0060's sequence [8,160,16,16], [16,320,32,32], [32,640,64,64] (ratio 2; 5248, 20992 and 83968 cells),
run one after another; the reattachment function, the reference CSV and the arithmetic of `validation_common` as in
ADR 1022.

The row added to `scripts/gate_limits.tsv` (additive, its text fixed now, tab separated):
`validation_bfs_step_gate_f969	s1_to_s3_step_re_d_800_ratio_2_sequence_within_the_published_values	10800	1026`.
The limit is the value of the two rows that stand; it rests on the measured times of ADR 0060 (2166 s on the finest mesh,
3640 iterations) and of ADR 1022 (240 s and 279 s on [16,320,32,32]); estimate of the test locally: about 3300 s.

## Checks

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| S1g | x_r/h on [32,640,64,64] within the smallest and largest value of `bfs_er2_re800_xr_literature.csv` | within 11.48 to 12.20 | the acceptance of F-969; ADR 1022 S1g | 11.7965 (ADR 0060) | 0.32 above the lower end | validation |
| S2g | observed order with r = 2 and GCI_fine of x_r/h (`gci_fine`, p limited to 1 to 2) | p at least 0.9; GCI_fine at most 3 % | ADR 0060 S2, its own limits for this sequence | p 1.80; GCI 0.53 % (ADR 0060) | 2.0; 5.7 | solution verification |
| S3g | every run converged below 1e-7 within 8000 iterations | 3 of 3 | ADR 0060 S3 | 3 of 3 (3640 iterations on the finest) | 2.2 in iterations | solution verification |
| R | wall time of the test in release on this machine | at most 5400 s, half the row's 10800 s | `scripts/gate_limits.tsv` header and `gate_limit_check.py` (ADR 0740); the tolerance table, row "Run time or memory, as a budget" | 3300 s | 1.6 | unchanged default output |
| M | M1 (van Leer limiter returns 0) and M2 (laminar momentum diffusion x 1.25) of ADR 1022, each run once against the test on a scratch copy of the base | each caught | rule 16 | caught by S1g (x_r/h 10.16 and 10.55 on [16,320,32,32] in ADR 1022) | 1 | code verification |
| N1 | `git diff --stat 694a96511 <head>`: only the new test file, this ADR, the one added row of `scripts/gate_limits.tsv` and `docs/roadmap/proposals/1026-F-969.json`; no existing test, golden or solver file | only those | rule 3; the tolerance table, row "Bit-identity of default output" | as stated | 1 | unchanged default output |
| P | `python scripts/fmt_check.py rcfd-api`; clippy of `rcfd-api --all-targets`; `scripts/test_gate_limits_f849.py`; `docs_site`; `roadmap_proposals.py check --start 1145`; `process_report.py --check` | clean; 0 failed; no failure but a generated file only not current | rules 7 and 9 | `test_gate_limits_f849.py` fails on the row (test_g2) | n/a | code verification |

Each check is run once. Decision rule: done for F-969 if every check above is met with no amendment; partial otherwise.

## Outcome of this registration

Stopped after the registration, by the finding above: the row needs an edit of `test_g2` in
`scripts/test_gate_limits_f849.py`. No test file, no row and no run were made. F-969 stays partial as ADR 1022 left it.

## Open questions for the maintainer

1. **The pinned table of gate limits.** Options: (a) the maintainer allows the edit of `test_g2` of
   `scripts/test_gate_limits_f849.py` so that it accepts the added ADR 1026 row (the two ADR 0740 rows still asserted
   exactly), and this registration is then carried out as written by a further registration under F-969; (b) the test
   runs without a row, within the default 3600 s limit: not possible with this sequence (about 3300 s locally, over half
   the default and likely over the whole of it on the hosted runner); (c) F-969 stays partial with S1 alone in the gate.
   Recommendation: (a): the edit only widens a check of a table that the table's own header says grows by registration.
