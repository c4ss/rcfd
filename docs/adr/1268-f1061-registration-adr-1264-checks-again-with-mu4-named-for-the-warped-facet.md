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
