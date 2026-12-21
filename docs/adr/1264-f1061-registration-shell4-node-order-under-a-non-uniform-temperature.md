# ADR 1264: F-1061 registration: the Shell4 strip under a non-uniform temperature with its facets shifted, against limits from a rounding analysis

Status: **REGISTERED 2026-12-21, written before any code of F-1061 and before any run of its checks.** Before this text no
rcfd code was compiled or run for F-1061. Two arithmetic scripts, which transcribe the element's formulas in Python and
run no rcfd code, were run and are disclosed in full below. Results go in addenda at the end; nothing above them is
changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1061-shell4-thermal-node-order.md` ([the brief](briefs/f1061-shell4-thermal-node-order.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch
`f1061-shell4-thermal-node-order`, base 17a6d9b70, worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f1061-shell4-thermal-node-order`, scratch folder
`E:/projects/cfd/w49i-work/f1061-shell4-thermal-node-order-scratch`.

Size (agent): done; 0; 0; 0; 300000

(Expected done; no further registration; no heavy run, the model has 630 unknowns; no question that blocks the item;
bytes read: the rules, the ADRs below and the library sites.)

## The acceptance (F-1061, from `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. The free Shell4 steel strip of ADR 0937's diagnosis (20 x 4 elements on 0.1 x 0.02 m, t = 0.002 m, one node clamped, a temperature rise of 10 + (k mod 7) K at node k) meshed again with every facet's nodes shifted cyclically gives the displacement of the unshifted mesh within a limit registered from a rounding analysis, or the registration names the node-order-dependent term of the Shell4 thermal load or stiffness and its correction as an opt-in; models that do not ask for it keep their bits.

Clauses: **c1** the limits registered; **c2** the shifted strip against the unshifted one within a limit from a rounding
analysis (the first of the two outcomes; this registration takes it, for the reason in arithmetic 1); **c3** models that
do not ask keep their bits.

## What was read

The brief, AGENTS.md and the rules in full. [ADR 0937](0937-f1038-registration-a-material-orientation-reference-for-shell-and-layup-blocks.md)
from its decision rule to its follow-up (the diagnosis: this strip differed by `2.5e-8` to `2.8e-7` under shifts, also
with three steps of refinement on the models of its P1 to P3);
[ADR 0940](0940-f1038-registration-adr-0937-checks-again-with-a-probed-limit.md) in full;
[ADR 0445](0445-f525-registration-shell-nodal-body-force-and-thermal-loads.md) at its lines on the drilling mode and
F-525's gap; [ADR 0432](0432-f392-registration-flat-facet-shell.md) arithmetic 2 to 8. `crates/rcfd-fem/src/shell.rs` lines 125 to 860, 1036 to
1160, 1340 to 1450 and 1605 to 1632; `crates/rcfd-fem/src/thermal.rs` lines 190 to 230; `crates/rcfd-fem/src/solve.rs`
lines 185 to 290 and 649 to 699; `crates/rcfd-fem/src/constraint.rs` lines 373 to 418; `crates/rcfd-linalg/src/skyline.rs`
lines 147 to 206 and 300 to 390, and its solve; `crates/rcfd-linalg/src/reorder.rs` lines 1 to 100;
`crates/rcfd-fem/tests/sa_layup_orientation_probed_f1038.rs`. No external source is used: the analysis is derived here from
the standard model of floating-point arithmetic, `fl(a op b) = (a op b)(1 + d)`, `|d| <= u = 2^-53`.

## Arithmetic done beforehand

Files `bound.py`, `run.py`, `run2.py`, logs `bound.log`, `bound2.log` in the scratch folder. `bound.py` writes the facet,
the stiffness and the thermal load of ADR 0432 and ADR 0445 in the operation order of `shell.rs` for three kinds of
number: 50-digit decimals, and a value that carries a bound of its own rounding error. The mesh, the clamp and the
temperatures are the acceptance's; `E = 2e11 Pa`, `nu = 0.3`, `alpha = 1.2e-5 /K` (the steel of ADR 0937's test files).

1. **There is no node-order-dependent term.** A cyclic shift turns the reference square by 90 degrees. The 2 x 2 Gauss
   points, the bilinear functions, the four tying points of the transverse shear, the drilling term and the interpolated
   temperature all go into themselves, and the plane-stress matrix is isotropic, so the matrix and the load in global axes
   are the same. In 50-digit arithmetic the strip's displacements of the shifts 1, 2, 3 and `e mod 4` differ from the
   unshifted ones by `4.7e-42`, `1.3e-42`, `6.0e-42`, `3.9e-42` relative, and the matrices of a warped, distorted facet by at
   most `1.4e-49`. A term that depended on the order would stay as the digits grow. What is left is rounding, amplified
   by about `1e8`.
2. **What amplifies it.** With one node clamped the strip can turn in its plane about that node; only the drilling penalty
   of the clamped node's one element holds it (ADR 0445's soft mode): `alpha_d G t A_e / 16 = 1e-3 * 7.69e10 * 0.002 *
   2.5e-5 / 16 = 0.24 N m`, against membrane stiffnesses `E t = 4e8 N/m`. A uniform temperature hides it, because equal
   elements give equal and opposite nodal loads which cancel exactly; the non-uniform one leaves loads that cancel only to
   rounding in the moment about the clamped node.
   One more support, `u_y = 0` at the other end of the clamped node's edge (node 20), removes the mode. In 50 digits the
   difference then falls to `1e-46`.
3. **The bound.** For the exact solution `u` of `K u = f` and computed `K + dK`, `f + df`, to first order
   `|du| <= |K^-1| (|df| + |dK| |u|)`, entry by entry. `|dK|` and `|df|` are the running error bounds of every operation of
   the element routines and of the assembly's sums. (Taken as exact, because they are: the unit normal and edge directions
   of an axis-parallel square, since `sqrt(a a) = |a|`; the error of the facet's centre is a common translation of its nodes
   and drops out.) The direct solve is an `L D L^T` with inner products of at most `p` terms: the factor
   contributes at most `p + 2` roundings to an entry, each triangular solve `p + 1`, the division by the pivots 1, so the
   computed solution is exact for a matrix changed by at most `gamma |L| |D| |L^T|`, `gamma = m u / (1 - m u)`, `m = 3 p + 5`.
   With the elimination order of the solver (its reverse Cuthill-McKee, transcribed) `p = 65`. The difference of two meshes is
   at most the sum of their two bounds. Results, `max |du| / max |u|` over every unknown:

   | Model | solver, one mesh | matrix and load, one mesh | shifts 1, 2, 3, e mod 4 against unshifted |
   |---|---|---|---|
   | free strip | `1.145e-4` | `4.64e-5` | `3.2168e-4`, `3.2173e-4`, `3.2166e-4`, `3.2168e-4` |
   | strip with `u_y = 0` at node 20 | `2.650e-9` | `1.03e-9` | `7.3562e-9`, `7.3543e-9`, `7.3557e-9`, `7.3552e-9` |

   One element: the bound of an entry of the matrix over `sqrt(K_ii K_jj)` is at most `9.19e-15` on the strip's facets and
   `5.36e-14` on the warped facet; of an entry of the load over its largest entry `6.13e-15` and `2.77e-14`.
4. **The rule for the limits.** Twice the one-element bounds, and the last column of the table, each rounded up to one
   significant figure (the rounding covers the second-order terms): free strip `4e-4`; held strip `8e-9`; strip facets
   `2e-14` (matrix) and `2e-14` (load); warped facet `2e-13` and `6e-14`.
5. **How sharp the free strip's limit is.** It is a worst case, in which every rounding error has the worst sign, and is
   wide: ADR 0937 measured `2.8e-7` at most on this strip, so `4e-4` alone would let a real order-dependent term
   of up to about `1e-4` pass. That is why the held strip (the same facets, loads and shifts without the soft mode) and
   the one-element rows are registered beside it; they see a term of `1e-8` and `1e-13`. For information, the 50-digit
   calculation repeated at 20 to 60 digits and scaled to `u` gives `1.5e-10` to `3.8e-8` on the free strip and `4e-14` to
   `1.3e-12` on the held one. ADR 0937's `2.8e-7` is seven times the largest of these scaled values, so a limit by ADR
   0463's rule (four times the largest probe, `2e-7`) would be missed by a number already known. The rule is not used and
   this is said here so that the reader can weigh it. The origin of the factor is looked for after the run (diagnosis).

## Design

No library change, so c3 holds by construction and is checked by the diff. One new test file,
`crates/rcfd-fem/tests/sa_shell4_node_order_f1061.rs`, with the strip, the shifts `1, 2, 3, e mod 4` and the measure `max
abs(u_p - u_0) / max abs(u_0)` over every unknown of `sa_layup_orientation_probed_f1038.rs`, default options of
`solve_static`, a `Shell` block of steel. Element rows use `shell::element_stiffness` and `shell::thermal_load_vector`, the
result of the shifted facet put back in the unshifted node order before the comparison.

## Checks

The registered run is made once, in release: `cargo test -p rcfd-fem --release --test sa_shell4_node_order_f1061 --
--test-threads=1 --nocapture`; then `cargo test -p rcfd-fem --release --lib --test si_shell --test si_shell_thermal` (DB2).

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | c2 | the free strip, shifts 1, 2, 3 and `e mod 4` against the unshifted mesh, displacement (`s1_free_strip_with_shifted_facets`) | `<= 4e-4` | the acceptance of F-1061 (a rounding analysis): arithmetic 3 and 4 | `2.8e-7` (ADR 0937, Addendum 1) | 1400 | code verification |
| S2 | c2 | the same strip with `u_y = 0` at node 20, the same shifts and measure (`s2_strip_held_in_its_plane_with_shifted_facets`) | `<= 8e-9` | the acceptance of F-1061: arithmetic 3 and 4; inside the tolerance table's `1e-8` for one discrete problem by two routes | `1.3e-12` (arithmetic 5) | 6200 | code verification |
| E1 | c2 | the matrix of each of the 80 facets, shifts 1, 2, 3, entry differences over `sqrt(K_ii K_jj)` (`e_one_facet_with_shifted_nodes`) | `<= 2e-14` | the acceptance of F-1061: arithmetic 3 and 4 | `2e-15` (a few roundings) | 10 | code verification |
| E2 | c2 | the thermal load of each of the 80 facets with the strip's temperatures, the same shifts, over the largest entry (same test) | `<= 2e-14` | the acceptance of F-1061: arithmetic 3 and 4 | `1e-15` (a few roundings) | 20 | code verification |
| E3 | c2 | a warped, distorted facet, nodes `(0, 0, 0.01)`, `(1.1, 0.1, -0.01)`, `(1, 0.9, 0.02)`, `(-0.1, 1.05, -0.005)`, `t = 0.05`, rises 10, 13, 16, 12 K: matrix and load (same test) | `<= 2e-13`; `<= 6e-14` | the acceptance of F-1061: arithmetic 3 and 4 | `5e-15`; `2e-15` (a few roundings) | 40; 30 | code verification |
| NC1 | c2 (negative control) | the unshifted free strip with the rise `10 + ((k + 1) mod 7)` against the strip: the measure sees the temperatures (in S1's test) | `>= 4e-2` | 100 times S1's limit (tolerance table, negative controls) | `1.44` (`run2.py`) | 36 | code verification |
| NC2 | c2 (negative control) | the shifted matrix of facet 0 without putting the nodes back: the shift is real; and no facet of a shifted mesh keeps its node list, except those `e mod 4` leaves at 0 (in E1's and S1's tests) | `>= 1e-2`; as stated | far above E1's limit (tolerance table, negative controls) | `1.27` (`run2.py`) | 127 | code verification |
| DB1 | c3 | `git diff --stat 17a6d9b70 HEAD -- crates/*/src` | empty | the acceptance of F-1061 (c3); rule 3 | empty | 1 | unchanged default output |
| DB2 | c3 | the unit tests of rcfd-fem, `si_shell`, `si_shell_thermal`, unedited | 0 failed | the acceptance of F-1061 (c3); rule 3 | 0 failed | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Also run, by rule 7 and the brief: `rustfmt --check`, clippy of rcfd-fem with `-D warnings`, `git apply --check` on every
tracked `*.mutation.patch`, `docs_site`, `python scripts/roadmap_proposals.py check`, `python scripts/process_report.py
--check`, and one hosted gate.

## Planned mutations

Each on a scratch copy, one at a time, in `crates/rcfd-fem/src/shell.rs`; the new test file is run once per mutant.

| Id | Mutation | Must be caught by |
|---|---|---|
| MU1 (committed patch) | the thermal load takes the temperature rise of the facet's first node at every Gauss point | S1, S2, E2 |
| MU2 | the drilling row takes `0.5000005` in place of `0.5` on `v_X` only | E1 |
| MU3 | the first entry of the plane-stress matrix times `1 + 1e-6` (local axis 1 stiffer) | S2, E1 |
| MU4 | the two `gamma_eta` tying rows swapped | E1 |

The committed patch is `crates/rcfd-fem/tests/sa_shell4_node_order_f1061.mutation.patch`.

## Diagnosis planned after the run

Not a check and without a limit: the double-precision matrices and loads of the transcription against its 50-digit ones,
to say how much of the measured difference of S1 is element rounding and how much the solve.

## Decision rule

- **done**: every row holds in its registered run with no amendment, every mutation is caught by each row named for it, fmt
  and clippy are clean.
- **partial**: DB1 and DB2 hold and any other row, control or mutation does not, or was not run.
- **todo**: DB1 or DB2 missed, or the tests could not be built.

## What is not covered

- Making a freely clamped strip less sensitive: the soft drilling mode stays, and with it F-525's known miss. A model that
  needs more digits holds its in-plane rotation by a support, as S2 does.
- Reversed node orders, layups (ADR 0940), the ANDES membrane, Shell3, the temperature gradient through the thickness.
- The solid case file (F-1011 has it).

## Addendum 1 (2026-12-21): results

Commits: 62888ee7d (this registration, alone), then the test file, then the committed mutation. The registered run
(`run1.log`, `run2.log` in the scratch folder) was made once, in release. No limit, row or test changed; no amendment.

| Id | Limit | Measured | Met |
|---|---|---|---|
| S1 free strip, shifts 1, 2, 3, e mod 4 | `<= 4e-4` | `2.29e-7`, `2.52e-8`, `2.81e-7`, `1.56e-7` | yes |
| S2 strip held in its plane, same shifts | `<= 8e-9` | `3.69e-12`, `3.14e-13`, `4.90e-12`, `2.36e-12` | yes |
| E1 matrix of the 80 facets | `<= 2e-14` | `6.83e-16` | yes |
| E2 thermal load of the 80 facets | `<= 2e-14` | `4.66e-16` | yes |
| E3 warped facet, matrix; load | `<= 2e-13`; `<= 6e-14` | `1.25e-15`; `5.10e-16` | yes |
| NC1 | `>= 4e-2` | `1.44` | yes |
| NC2, and the node lists of the shifted meshes | `>= 1e-2`; as stated | `1.27`; as stated | yes |
| DB1 | empty | empty | yes |
| DB2 | 0 failed | 0 failed (`--lib` 17, `si_shell` 11, `si_shell_thermal` 4 passed; their ignored records not run) | yes |

`rustfmt --check` on the tracked files of rcfd-fem and clippy (`--release --all-targets -- -D warnings`) are clean. All 354
tracked `*.mutation.patch` files apply.

### Mutations

Each on a `git archive` copy, run once (`MU1.log` to `MU4.log`); every mutant compiled.

| Id | Named | Outcome |
|---|---|---|
| MU1 (committed patch) | S1, S2, E2 | caught by all three (`0.68`, `0.61`, `0.375`), and by E3's load |
| MU2 | E1 | caught (`7.0e-9`), also by S2 (`3.6e-7`) and E3; not by S1 (`4.1e-7`) |
| MU3 | S2, E1 | caught by both (`3.4e-7`, `7.4e-7`), also by E2 and E3; not by S1 (`4.9e-7`) |
| MU4 | E1 | **not caught by E1** (`5.2e-16`); caught by E3 (`0.16`) |

MU4 was assigned to the wrong row. On a rectangle the Jacobian is diagonal, so the shear energy has no product of
`gamma_xi` and `gamma_eta`; exchanging the two `gamma_eta` tying rows then only exchanges the values at the two Gauss
points `+-xi`, and their sum, the matrix, is the same. On rectangles this mutant is the original element, and no check
on the strip can see it. The warped facet of E3 has a full Jacobian and sees it.

MU2 and MU3 also show what arithmetic 5 said of S1: its worst-case limit does not see an order-dependent term of
`1e-6` in the element. S2 and the one-facet rows do.

### Diagnosis (not a check; `diag.py`, `diag.log`)

The Python transcription in double precision, not rcfd's own matrices, was compared with its 50-digit result. It
reproduces rcfd's differences: `2.4e-7`, `4.6e-8`, `3.1e-7`, `1.8e-7` on the free strip, `3.4e-12`, `6.0e-13`,
`4.9e-12`, `3.0e-12` on the held one. With the double matrices and loads kept and the system solved in 50 digits, the
differences are nearly the same (`2.3e-7`, `3.4e-8`, `2.9e-7`, `1.6e-7`), while the double solve on given matrices adds
`5e-10` to `1.5e-8`. So ADR 0937's `2.8e-7` is the rounding of the matrices and loads (`7e-16` in one facet, E1), amplified
by the soft drilling mode at the clamped node, and refinement of the solve cannot remove it, as ADR 0937 saw. No term of the
Shell4 stiffness or thermal load depends on the node order, so there is no correction to offer as an opt-in; a support
against the in-plane rotation (S2) brings the difference down by a factor of about `6e4`. Not explained further: why the
double-precision values are up to seven times the largest of the decimal ones scaled to `u` (arithmetic 5).

### Deviations and what was not run

None of the registered steps deviated. The results of `docs_site`, the proposal check, `process_report.py --check` and the
hosted gate's run id are in the report to the lead.

### Actual size

Size (actual): partial; 0; 0; 0; 330000

### Decision

**partial** by the registered rule, for one reason: MU4 was not caught by the row named for it. Every clause of the
acceptance is met in the registered run (c1, c2 by its first outcome, c3), and MU4 was caught by E3, but the rule asks
that each mutation be caught by each row named for it, and the rule is not changed after the run.

## Open questions for the maintainer

1. **The status of the item.** (a) Partial, as the registered rule gives, until a further registration under F-1061 (rule
   13) names E3 for MU4 and runs the unchanged tests and mutants again; (b) the lead accepts the addendum's proof that MU4
   is the unchanged element on rectangles and takes the item as done. Recommendation: (a); it costs minutes and keeps
   the rule as registered. The status proposed below is partial.

## For the lead: roadmap entries

Status proposed: partial.

> ADR 1264, 2026-12-21, partial: the Shell4 strip of ADR 0937 with its facets shifted agrees with the unshifted mesh within limits from a rounding analysis (free strip 2.8e-7, worst-case limit 4e-4; held against in-plane rotation 4.9e-12, limit 8e-9; one facet's matrix 6.8e-16 and thermal load 4.7e-16, limit 2e-14); in 50 digits the difference is 6e-42, so no term depends on the node order and the 2.8e-7 is rounding amplified by the soft drilling mode at the clamped node; no library change; partial because one of four mutations was caught by another row than the one registered for it.

> Gap: Every acceptance clause is met, but ADR 1264's rule asks each mutation to be caught by the row named for it, and MU4 (swapped gamma_eta tying rows) was caught by E3, not E1: on rectangular facets it leaves the matrix unchanged. A further registration naming E3 and repeating the unchanged run closes it.
