# ADR 1268: F-1061 registration: ADR 1264's checks and mutants again, with MU4 named for the warped facet

Status: **REGISTERED 2026-12-21, written before any run under this registration.** Results go in an addendum at the end;
nothing above it is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It follows the brief
`docs/adr/briefs/f1061-shell4-thermal-node-order.md` ([the brief](briefs/f1061-shell4-thermal-node-order.md)), the lead's
message of 2026-12-21 (option (a) of ADR 1264's open question 1) and `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. It is a further registration of F-1061 under rule 13; its parent is
[ADR 1264](1264-f1061-registration-shell4-node-order-under-a-non-uniform-temperature.md). Branch
`f1061-shell4-thermal-node-order`, at 5d285de61; item base 17a6d9b70; scratch folder
`E:/projects/cfd/w49i-work/f1061-shell4-thermal-node-order-scratch`.

Size (agent): done; 0; 0; 0; 5000

## Why a repeat

ADR 1264 met every row, and with them every clause of F-1061's acceptance. It was partial by its own rule because MU4, the
exchange of the two `gamma_eta` tying rows, was named for E1 and caught only by E3.

**The one difference here: MU4 must be caught by E3, not E1.** On a rectangular facet the Jacobian is diagonal, so the
shear energy has no product of `gamma_xi` and `gamma_eta`. The exchange then only swaps the values of `gamma_eta` at the
Gauss points `+-xi`, and their sum, the matrix, is unchanged. No check on the strip's facets can see it. The warped,
distorted facet of E3 has a full Jacobian and can.

**What is already known.** The outcome is known before this run: in ADR 1264's run E3 caught MU4 (`0.16` against `2e-13`),
every row was met and the other three mutants were caught as named. The code, tests and mutants are the same. This run
therefore gives no new evidence about the element; it repeats the evidence under a rule that names the right row.

## What was read

ADR 1264 in full, with its Addendum 1. Its rounding analysis, sources, design, limits and "What is not covered" hold here
unchanged. No code, test or limit changes.

## Checks

In release, each once: `cargo test -p rcfd-fem --release --test sa_shell4_node_order_f1061 -- --test-threads=1 --nocapture`;
`cargo test -p rcfd-fem --release --lib --test si_shell --test si_shell_thermal` (DB2); the `git diff` of DB1.

| Id | Check (as ADR 1264) | Limit | Source of the limit | Estimate (ADR 1264's run) | Margin | Kind |
|---|---|---|---|---|---|---|
| S1 | the free strip, shifts 1, 2, 3 and `e mod 4`, displacement | `<= 4e-4` | the acceptance of F-1061 (a rounding analysis): ADR 1264 arithmetic 3 and 4 | `2.81e-7` | 1400 | code verification |
| S2 | the strip with `u_y = 0` at node 20, the same | `<= 8e-9` | as S1 | `4.90e-12` | 1600 | code verification |
| E1 | matrix of each of the 80 facets, shifts 1, 2, 3 | `<= 2e-14` | as S1 | `6.8e-16` | 29 | code verification |
| E2 | thermal load of each of the 80 facets, the same shifts | `<= 2e-14` | as S1 | `4.7e-16` | 43 | code verification |
| E3 | the warped facet: matrix; load | `<= 2e-13`; `<= 6e-14` | as S1 | `1.3e-15`; `5.1e-16` | 160; 118 | code verification |
| NC1 | temperatures moved by one node (negative control) | `>= 4e-2` | ADR 1264 NC1 (tolerance table, negative controls) | `1.44` | 36 | code verification |
| NC2 | the shifted matrix with the nodes not put back, and the node lists (negative control) | `>= 1e-2`; as stated | ADR 1264 NC2 (tolerance table, negative controls) | `1.27` | 127 | code verification |
| DB1 | `git diff --stat 17a6d9b70 HEAD -- crates/*/src` | empty | the acceptance of F-1061 (c3); rule 3 | empty | 1 | unchanged default output |
| DB2 | the unit tests of rcfd-fem, `si_shell`, `si_shell_thermal` | 0 failed | the acceptance of F-1061 (c3); rule 3 | 0 failed | 1 | unchanged default output |

## Mutations

ADR 1264's four, unchanged (`muts.py` in the scratch folder), each on a `git archive` copy, the test file run once per mutant.

| Id | Mutation | Must be caught by |
|---|---|---|
| MU1 (ADR 1264's committed patch) | the thermal load takes the first node's temperature rise at every Gauss point | S1, S2, E2 |
| MU2 | the drilling row takes `0.5000005` in place of `0.5` on `v_X` only | E1 |
| MU3 | the first entry of the plane-stress matrix times `1 + 1e-6` | S2, E1 |
| MU4 | the two `gamma_eta` tying rows swapped | **E3** |

No further patch is committed: `sa_shell4_node_order_f1061.mutation.patch` serves rule 16.

## Decision rule

- **done**: every row is met and every mutant is caught by each check named for it, in one run with no amendment.
- **partial**: anything else.

## Addendum 1 (2026-12-21): results

Registration b2d67a102, alone. Each registered run was made once, in release; logs `run1.log`, `run2.log`, `MU1.log` to
`MU4.log` in the scratch folder (ADR 1264's are in `adr1264-logs`). No amendment; no code, test, limit or golden changed.

| Id | Limit | Measured | Met |
|---|---|---|---|
| S1, shifts 1, 2, 3, e mod 4 | `<= 4e-4` | `2.29e-7`, `2.52e-8`, `2.81e-7`, `1.56e-7` | yes |
| S2, same shifts | `<= 8e-9` | `3.69e-12`, `3.14e-13`, `4.90e-12`, `2.36e-12` | yes |
| E1 | `<= 2e-14` | `6.83e-16` | yes |
| E2 | `<= 2e-14` | `4.66e-16` | yes |
| E3 matrix; load | `<= 2e-13`; `<= 6e-14` | `1.25e-15`; `5.10e-16` | yes |
| NC1 | `>= 4e-2` | `1.44` | yes |
| NC2 | `>= 1e-2`; as stated | `1.27`; as stated | yes |
| DB1 | empty | empty | yes |
| DB2 | 0 failed | 0 failed (17, 11, 4 passed; their ignored records not run) | yes |

| Id | Named | Outcome |
|---|---|---|
| MU1 | S1, S2, E2 | caught by all three (`0.68`, `0.61`, `0.375`); also by E3's load |
| MU2 | E1 | caught (`7.0e-9`); also by S2 and E3, not by S1 |
| MU3 | S2, E1 | caught by both (`3.4e-7`, `7.4e-7`); also by E2 and E3, not by S1 |
| MU4 | E3 | caught (`0.16`); by no other check |

The numbers equal ADR 1264's, as expected of the same code. S1's limit is a worst-case bound: it did not see the `1e-6`
element errors of MU2 and MU3, which S2 and E1 did. S1 alone would not show that the element is independent of its node
order; the rows together do.

Not run: `baseline_hashes` (no solver file changed), and a second hosted gate (only ADR and proposal files changed since
run 50906255862, by the lead's message). `docs_site`, the proposal check and `process_report.py --check` are in the report.

Size (actual): done; 0; 0; 0; 5000

**Decision: done** by the registered rule: every row is met and every mutant is caught by each check named for it, in one
run with no amendment.

## Open questions for the maintainer

None. ADR 1264's question 1 was answered by the lead with its option (a), which this record carries out.

## For the lead: roadmap entries

Status proposed: done. This proposal replaces that of ADR 1264.

> ADR 1268 (repeating ADR 1264), 2026-12-21, done: the Shell4 strip of ADR 0937 with its facets shifted agrees with the unshifted mesh within limits from a rounding analysis (S1 free strip 2.8e-7, limit 4e-4; S2 held against in-plane rotation 4.9e-12, limit 8e-9; E1 one facet's matrix 6.8e-16, limit 2e-14). S1's limit is a worst-case bound which did not see 1e-6 element errors in the mutations; S2 and E1 did. No term depends on the node order: the 2.8e-7 is rounding amplified by the soft drilling mode at the clamped node. No library change. ADR 1264 was partial because mutation MU4 was named for the wrong check; here it is named for E3, whose catch was known before the run.

## Addendum 2 (2026-12-21): the roadmap entry in the required form

The proposal check refused the note of Addendum 1, which must start with the ADR number and the date. The words are
otherwise the same; this entry replaces it.

> ADR 1268, 2026-12-21, done (ADR 1264 repeated): the Shell4 strip of ADR 0937 with its facets shifted agrees with the unshifted mesh within limits from a rounding analysis (S1 free strip 2.8e-7, limit 4e-4; S2 held against in-plane rotation 4.9e-12, limit 8e-9; E1 one facet's matrix 6.8e-16, limit 2e-14). S1's limit is a worst-case bound which did not see 1e-6 element errors in the mutations; S2 and E1 did. No term depends on the node order: the 2.8e-7 is rounding amplified by the soft drilling mode at the clamped node. No library change. ADR 1264 was partial because mutation MU4 was named for the wrong check; here it is named for E3, whose catch was known before the run.
