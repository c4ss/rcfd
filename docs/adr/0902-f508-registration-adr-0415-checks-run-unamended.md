# ADR 0902: F-508 registration: ADR 0415's checks of curved Hex20 on the quarter annulus, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-508 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0415's Addendum 1 and ADR 0292's results, not measured again. Results
go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f508-curved-hex20-unamended.md` ([the brief](briefs/f508-curved-hex20-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f508-curved-hex20-unamended`,
at the brief's commit b89125d0 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f508-curved-hex20-unamended-scratch`. This is a further registration of roadmap item F-508; its
parent is [ADR 0415](0415-f508-registration-curved-hex20-quarter-annulus.md), whose checks it runs again. The file name
and form follow [ADR 0896](0896-f581-registration-adr-0558-checks-run-unamended.md) and
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-508 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The quarter annulus of ADR 0413 converted by rcfd_fem::convert::from_mesh and upgraded to Hex20 with the wall mid-edge nodes placed on the cylinders (by upgrade_to_hex20_mapped or project_mid_edge_nodes) has its projected nodes on their radius within 1e-14 and its volume error falling at an observed order of at least 3 over four levels; the areas of its inner and outer surface sets converge to pi a h / 2 and pi b h / 2 at an observed order of at least 3.

Its gap: "All numeric clauses are met. Of six mutations one is not caught by the registered checks: the 2 x 2 x 2 volume
rule is equivalent on this geometry (caught by si_hex20 E7). The curved route through upgrade_to_hex20_mapped is not
checked."

The lead's decision of 2026-11-29 (in the brief): ADR 0415's checks are run again on main, with si_hex20 E7 registered
from the start as the catcher of the 2 x 2 x 2 volume rule (ADR 0415's M4); the curved route through
`upgrade_to_hex20_mapped` stays outside, as ADR 0415 left it (its L1); no amendment, as ADRs 0855, 0856 and 0874 did for
F-683, F-633 and F-528, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

ADR 0415's clauses and their readings are kept as written there: **a1** the quarter annulus of ADR 0413
(`annulus_3d_sector(4k, k, k, a = 1, b = 2, h = 1, pi / 2, Uniform)`, `k = 1, 2, 4, 8`) by `from_mesh`, `upgrade_to_hex20`,
and `project_mid_edge_nodes` with `onto_cylinder` on the mid-edge nodes of the node sets `inner` and `outer`; **a2** every
projected node `abs(hypot(x, y) - r) <= 1e-14`; **a3** relative volume error against `3 pi / 4`, observed order `>= 3` for
each of the pairs (1,2), (2,4), (4,8); **a4** relative areas of `inner` and `outer` against `pi a h / 2` and `pi b h / 2`,
observed order `>= 3` for each pair and each set.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0415 in full (the acceptance and its clauses, the
readings, arithmetic 1 to 8, D1, checks C1 to C8, N1 to N3, mutations M1 to M6, the decision rule, L1 to L3, Addendum 1
with the diagnosis of M4, its remaining questions and roadmap entries); ADR 0896 in full for the form; the rows E7 of
[ADR 0292](0292-quadratic-hexahedron-hex20.md) (its table of checks, line 206, its mutation M6 `volume` with `gauss_2`
caught by E7, line 272, and its result `reference 0, distorted 6.7e-16`, line 396); the test file on main
`crates/rcfd-fem/tests/sb_convert_hex20.rs` (227 lines, in full); of `crates/rcfd-fem/tests/si_hex20.rs` the head, the
`Checks` helper (lines 45 to 92), `gauss_125` and `distorted_elements` (lines 170 to 209) and the test
`e7_e8_volume_and_mass` (lines 521 to 577); the mutation sites on main: `crates/rcfd-fem/src/convert.rs`
`project_mid_edge_nodes` (lines 373 to 403, the assignment at line 386) and `onto_cylinder` (line 416);
`crates/rcfd-fem/src/hex20.rs` `volume` (lines 156 to 165, the rule at line 160), the node-set extension of
`upgrade_to_hex20_mapped` (line 461) and `face_rule` (lines 230 to 239, line 235); `crates/rcfd-fem/src/mesh.rs`
`element_volume` (line 855, the Hex20 arm calling `hex20::volume` at line 878) and the 8-node arm of the face tangents
(lines 949 to 964, line 962); ADR 0415's mutation script `w49i-work/f508-scratch/mutate.py` (for the texts of the
mutations; read, not run); the classes of [the tolerance table](../process/tolerances.md); the check of registrations in
`scripts/process_report.py` (`sec_r`); `verify_patch` of `scripts/push_main.py`; the list of committed
`*.mutation.patch` files under `crates/rcfd-fem/tests/` (none for `sb_convert_hex20.rs` or `si_hex20.rs`); the roadmap
entry of F-508 (by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0415's or ADR 0292's
measured number).

## Design

No design of its own. The design is ADR 0415's (D1); the code is the library on main and the test files on main, none
changed. No new test is written: every clause has a test on main (the table gives each). Two changes from ADR 0415, both
fixed here before any run:

1. **M4's catcher is E7** of `si_hex20.rs` (the test `e7_e8_volume_and_mass`, assertion line 538: the volume of 20
   randomly distorted Hex20 elements against a 125-point Gauss sum of `det J`, limit `1e-13`, ADR 0292 E7), as the lead
   decided. E7 is a row of the table below and of the registered run. M4 is still run on `sb_convert_hex20` as a record,
   with its expected outcome written now: not caught there (ADR 0415's diagnosis: on this geometry `det J` has degree at
   most 3 in `eta`, 1 in `xi`, 0 in `zeta`, which the 2-point rule integrates exactly).
2. **The default bits named.** ADR 0415 changed no library line and ran no default-bits check. Here, by the brief, B0 (no
   library or test line changes), `rcfd-fem --lib` and `baseline_hashes` are rows of the table.

### The tests of the run

- T-C `c1_to_c8_curved_hex20_quarter_annulus` (`sb_convert_hex20.rs` line 128): C8 (line 48, inside `level`), C1 (lines
  136 to 143), C2 (line 145), C7 (line 150), C6 face counts (line 160), C5 (line 182), C6 (line 183), C3 (line 190), C4
  (lines 191, 192).
- T-N `n1_n2_n3_unprojected_hex20_is_second_order` (line 196): N3 (line 217), N1 (line 225), N2 (line 226).
- T-E7 `e7_e8_volume_and_mass` (`si_hex20.rs` line 522): E7 reference (line 527), E7 distorted (line 538); E8 (line 560)
  runs in the same test and is recorded, not a row of the decision.

The tests of `sb_convert_hex20.rs` assert row by row and stop at the first failed assertion; every value is printed
before its assertion for C2 to C6 at each level. A row after a failed assertion in the same test is recorded as not
decided. `si_hex20.rs` prints every row with "met" or "MISSED" and asserts once at its end.

## Checks

The registered runs are, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

- R1: `cargo test --release -p rcfd-fem --test sb_convert_hex20 -- --test-threads=1 --nocapture` (ADR 0415's registered
  run).
- R2: `cargo test --release -p rcfd-fem --test si_hex20 e7_e8_volume_and_mass -- --test-threads=1 --nocapture`.
- R3: `cargo test --release -p rcfd-fem --lib`, then `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0415's (E7's is ADR 0292's), unchanged. Estimates are the measured numbers of ADR 0415's Addendum 1
(E7: ADR 0292's result); margins are limit over that number.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1 | T-C lines 136 to 143: every level accepted; one Hex20 block; `4 k^3` elements; points `(k+1)(4k+1)(k+1)`; nodes points + edges; projected nodes per wall `4k(k+1) + (4k+1)k` | exact | ADR 0415 C1 (arithmetic 8) | 4, 32, 256, 2048 elements; 56, 261, 1505, 10017 nodes; 13, 42, 148, 552 per wall | 1 | code verification |
| C2 | a2 | T-C line 145: every level, every projected node `abs(hypot(x, y) - r)` | `<= 1e-14` | the acceptance of F-508 (1e-14); ADR 0415 C2 | `4.4e-16` | 23 | code verification |
| C3 | a3 | T-C line 190: observed order of the volume error against `3 pi / 4`, pairs (1,2), (2,4), (4,8) | each `>= 3` | the acceptance of F-508 (order 3); ADR 0415 C3 | `3.9950`, `3.9988`, `3.9997` | 0.75 | solution verification |
| C4 | a4 | T-C lines 191, 192: observed order of the area error of `inner` against `pi a h / 2` and of `outer` against `pi b h / 2`, each pair | each `>= 3` | the acceptance of F-508 (order 3); ADR 0415 C4 | `3.9905`, `3.9976`, `3.9994` both | 0.75 | solution verification |
| C5 | a3 | T-C line 182: every level, volume against the closed form `V_p(k)` of the piecewise-quadratic walls | relative `<= 1e-12` | ADR 0415 C5 (arithmetic 2, 3); tolerance table, "Agreement with a closed form" | `3.8e-15` | 263 | code verification |
| C6 | a4 | T-C lines 160, 183: every level, both sets, area against `A_p(r, k)`; `4 k^2` faces per set | relative `<= 1e-12`; exact | ADR 0415 C6 (arithmetic 4); tolerance table, "Agreement with a closed form" | `2.8e-15`; equal | 357 | code verification |
| C7 | a2 | T-C line 150: every level, every wall corner node `abs(hypot(x, y) - r)` | `<= 1e-14` | ADR 0415 C7 (the acceptance's 1e-14) | `2.2e-16` | 45 | code verification |
| C8 | a1 | T-C line 48: every level, node set `inner` (`outer`) of the upgrade equals the nodes of the surface set `inner` (`outer`) | exact | ADR 0415 C8 (ADR 0292 D6) | equal | 1 | code verification |
| N1 | a3 | T-N line 225: no projection, volume order, each pair | each in `[1.9, 2.1]` | ADR 0415 N1 (arithmetic 7) | `1.9917`, `1.9979`, `1.9995` | 1.05 | solution verification |
| N2 | a4 | T-N line 226: no projection, wall area order, each pair, both sets | each in `[1.9, 2.1]` | ADR 0415 N2 (arithmetic 7) | `1.9979`, `1.9995`, `1.9999` | 1.05 | solution verification |
| N3 | a3, a4 | T-N line 217: no projection, volume against the chord prism and areas against the flat faces | relative `<= 1e-12` | ADR 0415 N3; tolerance table, "Agreement with a closed form" | `9.8e-15` | 102 | code verification |
| E7 | a3 | T-E7 lines 527, 538: `hex20::volume` (through `element_volume`) of the reference cube against 8, and of 20 distorted elements against a 125-point Gauss sum, relative | `<= 1e-13` | ADR 0292 E7 (its table, line 206) | reference `0`, distorted `6.7e-16` | 149 | code verification |
| L0 | a1 to a4 | R3: `rcfd-fem --lib` | pass | rule 3; rule 7 | pass | 1 | unchanged default output |
| BH | a1 to a4 | R3: `baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B0 | a1 to a4 | `git diff b89125d0 --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/si_hex20.mutation.patch` | as stated | rule 3 (no library line changes) | as stated | 1 | unchanged default output |

The margins of C3 and C4 are below 1 in the form limit over number (a lower bound, where the number must exceed the
limit); read as number over limit they are 1.33. No row is of kind validation: the item claims no agreement with a
measured case (the references are closed forms).

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and
`cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` (the crate whose tests the run uses and whose `tests/`
gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release --test docs_site` (this ADR is under
`docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py --check`.
Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

The negative controls are ADR 0415's N1 to N3, rows of the table above.

The mutations are ADR 0415's M1 to M6, with the texts of its `mutate.py`, written now against main (lines of b89125d0).
The catching checks are ADR 0415's planned ones, except M4's, set by the lead. Because T-C stops at its first failed
assertion, "caught by one of" means that the first row to fail is one of those named.

| Id | Mutation (site on main) | Must be caught by |
|---|---|---|
| M1 | `convert.rs` line 386: the projection's position ignored (`nodes[m.node] = q;` replaced by `let _ = q;`) | one of C2, C3, C4 |
| M2 | `hex20.rs` line 461: node sets not extended by the upgrade (the filter's closure replaced by one that keeps no mid-edge node) | one of C1, C8 |
| M3 | `convert.rs` line 416: `onto_cylinder` scaled by `radius / norm(d)` | C2 |
| M4 (committed, rule 16) | `hex20.rs` line 160: `hex20::volume` with `quadrature::gauss_2()` | E7 (distorted); on T-C expected not caught (record, design item 1) |
| M5 | `mesh.rs` line 962: the 8-node face area from the centre point only (weight 4, the others 0) | one of C6, C4 |
| M6 | `hex20.rs` line 235: `face_rule` replaced by the 2 x 2 Gauss rule (points `+-1/sqrt(3)`, weights 1, the middle weight 0) | C6 |

M4 is committed as `crates/rcfd-fem/tests/si_hex20.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_hex20 e7_e8_volume_and_mass`.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository, by exact text replacement (each old text checked to occur once),
the source restored before the next, all built in the copy's `target/mutation`. Before each run `git diff --stat` in the
copy shows the changed source; a mutant that does not compile is not a run and is reported. Each mutant runs once
`cargo test --release -p rcfd-fem --target-dir target/mutation --test sb_convert_hex20 --no-fail-fast -- --test-threads=1 --nocapture`
and once `cargo test --release -p rcfd-fem --target-dir target/mutation --test si_hex20 e7_e8_volume_and_mass -- --test-threads=1 --nocapture`.
M4 is applied by `git apply` of the committed patch, and its first line's command is the second of these. A mutation is
caught by a check if that check's assertion fails (T-C, T-N) or its row prints MISSED (T-E7). MU0, the copy without a
mutation, is run first in the same way and must pass. The mutant binaries are deleted before any unpatched run in that
target. Separately, every committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch head
(`git apply --check`).

## Size

Size (agent): done; 0; 0; 1; 80000

(Expected done: the library and the test file are those of ADR 0415's run, which met every row; `hex20.rs`,
`convert.rs` and `mesh.rs` have changed on main since 2026-11-13 but the mutation sites read the same, and E7 caught the
2 x 2 x 2 rule in ADR 0415's own run of it. No further registration, no heavy run (seven builds of `rcfd-fem` in one
copy). One question for the maintainer: the mapped route, carried as out of scope. Bytes to read: the brief's reading list
38592, the test files, sites and ADR 0896 about 40000.)

## Decision rule

- **done** for F-508: every row of the table (C1 to B0) holds in its single registered run, with no amendment of this
  registration; the defaults are bit-identical (L0, BH, B0); and each of M1 to M6 is caught by the check or one of the
  checks it must be caught by (M4 by E7). M4 on T-C is a record and does not enter the rule.
- **partial**: otherwise, with the test files built and the default bits unchanged: a check missed (recorded as a miss
  with its number and cause; by rule 2 it would be held as a `*_known_miss` record with its limit intact, which needs an
  amendment, and the item stays partial), a check met only after an amendment, a check not run or not decided, or a
  mutation not caught by a check it must be caught by.
- **todo**: the test files do not build or a default bit (L0, BH, B0) changes.

## What is not covered

- What ADR 0415 lists under "Limits (not covered)": L1 the route through `upgrade_to_hex20_mapped` with a curved map; L2
  stresses on curved Hex20 and the interior circumferential edges left as chords; L3 one grading, one angle, one ratio.
- ADR 0415's remaining question 2 (the mapped route) is not this work's and is carried below. Its question 1 (M4) is what
  the lead decided and this registration answers.
- The rest of `rcfd-fem`'s integration tests, `si_hex20.rs` beyond `e7_e8_volume_and_mass` included (rule 7; the lead's
  run).

## Addendum 1: results (2026-11-30)

Commits: the registration b6ab3660 (alone); the committed mutation M4, d7ef21cb (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered runs, made once each, at
d7ef21cb (logs in `f508-curved-hex20-unamended-scratch`): R1 (`run_r1.log`) `sb_convert_hex20` 2 passed; R2
(`run_r2.log`) `e7_e8_volume_and_mass` 1 passed; R3 (`run_r3.log`) passed. Every number below is the one those runs
printed; each equals ADR 0415's Addendum 1 (E7: ADR 0292's result) to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| C1 (a1) | exact | 4, 32, 256, 2048 Hex20; 56, 261, 1505, 10017 nodes; 13, 42, 148, 552 projected per wall; none refused | yes |
| C2 (a2) | `<= 1e-14` | 4.441e-16, 2.220e-16, 4.441e-16, 4.441e-16 | yes |
| C3 (a3) | each `>= 3` | 3.99503, 3.99876, 3.99969 (errors 4.93179e-5, 3.09300e-6, 1.93479e-7, 1.20950e-8) | yes |
| C4 (a4) | each `>= 3` | inner 3.99048, 3.99761, 3.99940; outer the same to 9 digits (errors 2.45551e-5, 1.54486e-6, 9.67137e-8, 6.04711e-9 for both) | yes |
| C5 | `<= 1e-12` | 0, 3.770e-16, 5.654e-16, 3.770e-15 | yes |
| C6 | `<= 1e-12`; exact | max 0, 1.414e-16, 8.481e-16, 2.827e-15; `4 k^2` faces per set | yes |
| C7 | `<= 1e-14` | max 2.220e-16 | yes |
| C8 (a1) | exact | equal at every level | yes |
| N1 | each in `[1.9, 2.1]` | 1.99166, 1.99791, 1.99948 | yes |
| N2 | each in `[1.9, 2.1]` | both 1.99791, 1.99948, 1.99987 | yes |
| N3 | `<= 1e-12` | max 9.805e-15 (volume, `k = 8`), areas `<= 8.485e-16` | yes |
| E7 | `<= 1e-13` | reference 0, distorted 6.6613e-16 (E8, recorded: 7.2735e-16) | yes |
| L0 | pass | `rcfd-fem --lib` 17 passed, 1 ignored (its own) | yes |
| BH | pass | `baseline_hashes` 3 passed, 1 ignored (its own) | yes |
| B0 | as stated | `git diff b89125d0 --stat -- crates`: the patch file only (14 lines) | yes |

`python scripts/fmt_check.py rcfd-fem` (386 files in 10 batches): exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: exit 0. All 115 committed `*.mutation.patch` files under `crates/` apply to the branch head
(`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of d7ef21cb made a git repository, `mutate.py` in the scratch folder, target
`target/mutation` in the copy, log `mutations.log`; each entry shows the `git diff --stat` of its mutant (one file, one
line), the `Compiling` of `rcfd-fem`, and an empty diff after the restore; every mutant compiled; each ran once; M0 passed
both commands; the copy's `target/mutation` deleted afterwards):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| M1 projection's position ignored | one of C2, C3, C4 | C2 (assertion line 145, `k = 1`) | yes |
| M2 node sets not extended | one of C1, C8 | C8 (line 48, `k = 1`, node set inner), in both tests | yes |
| M3 `onto_cylinder` by `radius / norm(d)` | C2 | C2 (line 145, `k = 1`) | yes |
| M4 `hex20::volume` with `gauss_2` (committed) | E7 | E7 distorted 1.3446e-4 (exit 101), the patch's own command; on T-C not caught (C5 7.5e-16 at `k = 1`, 3.4e-15 at `k = 8`), as written in design item 1 | yes |
| M5 face area from the centre point | one of C6, C4 | C6 6.389e-3 at `k = 1` (line 183) | yes |
| M6 2 x 2 face rule | C6 | C6 1.633e-5 at `k = 1` (line 183) | yes |

**Deviations.** None from the registered runs. The two changes from ADR 0415 (M4's catcher E7, the default-bits rows)
were registered before any run.

What was not run: the rest of `rcfd-fem`'s integration tests, `si_hex20.rs` beyond `e7_e8_volume_and_mass` included (rule
7, as registered); the mapped route (L1).

Size (actual): done; 0; 0; 1; 80000

**Decision by the registered rule: done.** Every row C1 to B0 holds in its single registered run, with no amendment of
this registration; the defaults are bit-identical (L0, BH, B0); each of M1 to M6 is caught by a check it must be caught
by (M4 by E7).

### Open questions for the maintainer

1. **The curved route through `upgrade_to_hex20_mapped`** (ADR 0415 L1 and its remaining question 2, in F-508's gap),
   outside this work as the brief says. Options: (a) leave it to meshes built in a parameter space (the bore of ADR 0385)
   and drop the sentence from the gap; (b) a new item with a polar map for meshes given in `(r, theta, z)`.
   Recommendation: (a), as ADR 0415 recommended: the acceptance allows either route and the projection route is checked.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0902, 2026-11-30, done: ADR 0415's checks run again on main as registered, with si_hex20 E7 registered from the start as the catcher of the 2 x 2 x 2 volume rule and no amendment, no change of library or test; projected wall nodes on their radius within 4.4e-16 (limit 1e-14), volume orders 3.995, 3.999, 4.000 and inner and outer area orders 3.990, 3.998, 3.999 (limit 3), volume and areas within 3.8e-15 of the closed forms, unprojected orders 1.99 to 2.00; rcfd-fem --lib and baseline_hashes unchanged; six of six mutations caught (the 2 x 2 x 2 rule by E7, 1.3e-4 against 1e-13, committed as a patch). The mapped route stays outside (open question 1).

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): the open question: option (a). The mapped route stays with meshes built in a parameter space; it leaves F-508's gap.

Merged at 2105aadb.
