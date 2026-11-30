# ADR 0894: F-461 registration: ADR 0358's constant-strain patch test of Hex8 on a moved mesh, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-461 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from the Addenda 1 of ADR 0358 and ADR 0362, not measured again. Results go in
the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f461-hex8-moved-patch-unamended.md` ([the brief](briefs/f461-hex8-moved-patch-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f461-hex8-moved-patch-unamended`, at the brief's commit e0a28835 (equal to `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f461-hex8-moved-patch-unamended-scratch`. This is a further registration of
roadmap item F-461; its parent is [ADR 0358](0358-f461-registration-hex8-patch-test-on-moved-mesh.md), whose checks it
runs again, and the check that closes its mutation M3 is that of
[ADR 0362](0362-f464-registration-moved-mesh-stored-check.md) (F-464). The file name follows rule 1 and the form of
[ADR 0891](0891-f594-registration-adr-0509-checks-run-unamended.md) and
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-461 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A linear displacement field on a box of Hex8 whose interior nodes are moved by a registered seed and an amplitude below the validity bound of ADR 0355, all boundary nodes prescribed, no body force: the relative L2 and energy errors are <= 1e-9, and the same test with the stiffness rule mutated to one point gives a relative energy error >= 1e-5.

Its gap: "No measured clause is missing. The registered mutation M3 (unmoved mesh) was caught only by a rounding artifact
of V1, not by its check V2; that question is closed by F-464 (ADR 0362). Only the maintainer's decision that the item is
done remains."

The lead's decision of 2026-11-29 (in the brief): ADR 0358's checks are run again on main, with ADR 0362's stored check
registered from the start as M3's catcher and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528,
on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Scope ADR 0358 names as
not covered is not this work's.

ADR 0358's clauses are kept: **c1** a linear displacement field; **c2** a box of Hex8; **c3** interior nodes moved by a
registered seed and an amplitude below the validity bound of ADR 0355 (`alpha < 1/6`); **c4** all boundary nodes
prescribed; **c5** no body force; **c6** relative L2 error `<= 1e-9`; **c7** relative energy error `<= 1e-9`; **c8** with
the Hex8 stiffness rule mutated to one point the relative energy error is `>= 1e-5`; **c9** every other limit registered
(ADR 0358's, taken here unchanged, and this document).

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0358 in full (the clauses, the arithmetic 1 to 6, the
design D1 to D3, the checks P1, P2, V1, V2, M1, N1, the mutations M1 to M7, the decision rule, the limits, Addendum 1 with
its numbers, the deviation of M3 and its diagnosis, the remaining questions); ADR 0362 in full (the checks S0 to S5, the
controls C1 and C2, the mutations MU1 to MU9, Addendum 1, its remaining question 1); ADR 0891 in full and the head of ADR
0874 for the form; the test files on main, in full: `crates/rcfd-fem/tests/sb_patch_moved.rs` (464 lines) and
`crates/rcfd-fem/tests/sb_patch_moved_stored.rs` (269 lines); the mutation site in the library on main:
`crates/rcfd-fem/src/element.rs`, the Hex8 `stiffness_rule` (line 422) returning `quadrature::gauss_2()` (line 423, the
only `gauss_2` of the file; ADR 0358 named it at line 310 of its commit); the classes of
[the tolerance table](../process/tolerances.md); the check of registrations in `scripts/process_report.py` (`sec_r`,
`checks_table`); the list of committed `*.mutation.patch` files under `crates/rcfd-fem/tests/` (none for either test file
above); the roadmap entries of F-461 and F-464 (by a script).

No arithmetic was done for this registration beyond the margins of the check table (from the numbers of ADR 0358's and
ADR 0362's registered runs).

## Design

No design of its own. The design is ADR 0358's (D1 to D3) and, for the stored-mesh check, ADR 0362's (D1 to D3); the code
is the library on main and the test files on main, none changed. No new test is written: every clause has a test on main
(the table gives the assertion of each). The one change from ADR 0358 is in the table of mutations: M3 (the mesh not
moved) must be caught by S2b and S4 of ADR 0362's `s_stored_mesh_of_the_moved_boxes`, the absolute floors that do not
scale with the amplitude, and not by V2 (which cannot see it, ADR 0358's diagnosis). V2 stays a check of c3 as registered
there. ADR 0358's M6 is registered here as the control it was in substance (the one-point rule on an unmoved mesh passes
P1 and P2), without the V2 expectation that ADR 0358's run showed could not hold.

### The tests of the run

In `sb_patch_moved.rs` (ADR 0358):

- T-V `v1_moved_boxes_valid_and_really_moved` (line 403): V1 (lines 409 to 414), V2 (lines 415 to 419), the node count
  (line 420); the test fails at `checks.finish()` (line 422, assertion at line 79) if any value missed.
- T-P `p1_constant_strain_patch_test_on_moved_hex8` (line 426): P1 (line 436), P2 (line 437) on the 36 solves, the summary
  line (line 443); fails at line 448.
- T-N `n1_quadratic_field_not_reproduced_on_moved_hex8` (line 452): N1 (lines 460, 461); fails at line 463.

In `sb_patch_moved_stored.rs` (ADR 0362):

- T-S `s_stored_mesh_of_the_moved_boxes` (line 213): S0 (lines 156, 159), S1 (line 166), S2 (line 184), S2b (line 185), S3
  (lines 186 to 191), S4 (line 192), S5 (line 204) on the 18 meshes; fails at line 225.
- T-C1 `c1_unmoved_mesh_fails_the_stored_checks` (line 229), assertion at line 243.
- T-C2 `c2_unmoved_mesh_with_zero_expected_amplitude` (line 250), assertion at line 265.

Every measured value is printed with its limit and "met" or "MISSED" before the test's single assertion, so all rows of a
test are decided by one run.

## Checks

The registered runs are, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

- R1: `cargo test --release -p rcfd-fem --test sb_patch_moved --test sb_patch_moved_stored -- --test-threads=1 --nocapture`
- R2: `cargo test -p rcfd-api --release --test baseline_hashes` and `cargo test --release -p rcfd-fem --lib`.

Every limit is ADR 0358's or ADR 0362's, unchanged. Estimates are the measured numbers of their registered runs (ADR 0358
Addendum 1, ADR 0362 Addendum 1). The margin is the limit over the estimate for a ceiling and the estimate over the limit
for a floor, at the tightest configuration.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1 | c1 to c6 | T-P line 436: relative L2 error of each of the 36 solves (n 3, 4, 6; alpha 0.15, 0.05; draws 0, 1, 2; fields A, B; all boundary nodes prescribed at the exact field; body force of the field, zero) | `<= 1e-9` | the acceptance of F-461 (1e-9); ADR 0358 P1; tolerance table, "Agreement with a closed form" | 2.96e-16 | 3.4e6 | code verification |
| P2 | c7 | T-P line 437: relative energy error, the same 36 solves | `<= 1e-9` | the acceptance of F-461 (1e-9); ADR 0358 P2 | 2.36e-15 | 4.2e5 | code verification |
| V1 | c3 | T-V lines 409 to 414: per mesh (18), min over elements and nodes of `det J / (h^3/8)`; largest offset / h | `>= (1 - 6 alpha)^3` (1.0e-3 at 0.15, 0.343 at 0.05); `<= alpha` | ADR 0358 V1 (the bound of ADR 0355 arithmetic 3); the acceptance of F-461 (below the validity bound) | 0.389 (0.15), 0.782 (0.05); 0.99907 alpha | 2.3; 1.0009 | code verification |
| V2 | c3 | T-V lines 415 to 419: rms of the offset components of the interior nodes / h, as the generator returns it | `>= 0.3 alpha` | ADR 0358 V2 | 0.534 alpha | 1.8 | code verification |
| N1 | c9 | T-N lines 460, 461: quadratic field with its body force on the 18 meshes, relative L2 and energy errors | `>= 1e-3` both | ADR 0358 N1 | L2 2.26e-3; energy 3.30e-2 | 2.3 | code verification |
| S | c3 | T-S: S0 node count equal and `(n-1)^3` interior; S1 boundary nodes differing in bits `== 0`; S2 rms of stored interior offsets / h `>= 0.3 alpha`; S2b the same `>= 1e-3`; S3 largest stored offset / h `<= alpha (1 + 1e-9)`; S4 min over interior nodes of the node's largest offset / h `>= 1e-5`; S5 block connectivity equal; on the 18 meshes | as stated | ADR 0362 S0 to S5 | S2 0.534 alpha; S2b 0.0267; S3 0.99907 alpha; S4 3.92e-3; S0, S1, S5 exact | S2 1.8; S2b 27; S3 1.0009; S4 392 | code verification |
| C | c3 | T-C1: the 18 meshes built with alpha 0, checked against the registered alpha: S2, S2b, S4 miss and S0, S1, S3, S5 met; T-C2: built with 0, expected 0: S2b and S4 miss | as stated, all 18 | ADR 0362 C1, C2 | as stated | 1 | code verification |
| M1 | c8 | with the Hex8 stiffness rule `gauss_2` replaced by `gauss_1` (mutation M1 below), the relative energy error of each of the 36 solves printed by T-P line 437 (and the summary minimum, line 443) | `>= 1e-5` | the acceptance of F-461 (1e-5); ADR 0358 M1 | 6.05e-5 | 6.1 | code verification |
| B | defaults | R2: `baseline_hashes` passes; `rcfd-fem --lib` passes | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B0 | defaults | `git diff e0a28835 --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/sb_patch_moved_stored.mutation.patch` | as stated | rule 3 (no library or test line changes) | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case (the reference is the exact linear field).
ADR 0358 registered no bit-identity test of its own (its defaults keep their bits by construction, no library line
changed); B and B0 stand for that here.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and
`cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` (the crate whose tests the run uses and whose `tests/`
gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release --test docs_site` (this ADR is under
`docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py --check`.
Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

The negative controls are ADR 0358's N1 (the quadratic field is not reproduced) and ADR 0362's C1 and C2 (an unmoved mesh
fails the stored checks), rows N1 and C of the table.

The mutations are ADR 0358's M1 to M7, written now against main (lines of e0a28835). The catching checks are ADR 0358's,
with M3's changed as the lead decided and M6 held as a control:

| Id | Mutation (site) | Must be caught by |
|---|---|---|
| M1 | `element.rs` line 423: the Hex8 stiffness rule `quadrature::gauss_2()` replaced by `quadrature::gauss_1()` | P1 and P2 (both), with the relative energy error `>= 1e-5` in each of the 36 solves (row M1, clause c8); V1, V2, N1, S, C unaffected |
| M2 | `element.rs` line 423: `gauss_2` replaced by `gauss_3` (over-integration) | an equivalent mutant (ADR 0358 arithmetic 1: both rules integrate the integrand exactly): must **survive**, every test of R1 passes |
| M3 (committed, rule 16) | `sb_patch_moved.rs` line 27 and `sb_patch_moved_stored.rs` line 14: `ALPHAS` set to `[0.0, 0.0]` (the mesh not moved, in both files) | S2b and S4 of T-S (both). V1, V2, P1, P2, N1 are recorded and do not count as M3's catcher (V1 at alpha 0 may miss its bound 1.0 by rounding, as in ADR 0358) |
| M4 | `sb_patch_moved.rs` line 27: `ALPHAS` `[0.15, 0.05]` to `[0.4, 0.05]` (above the bound 1/6) | V1: T-V fails, by `add_block` refusing an inverted element at the mesh build or by the minimum below the bound |
| M5 | `sb_patch_moved.rs` line 323: the prescribed value of node 0, component 0, raised by 1e-6 | P1 and P2 (both) |
| M6 | M1 and `sb_patch_moved.rs` line 27 `ALPHAS` `[0.0, 0.0]` (the one-point rule on the regular mesh) | a control: P1 and P2 met in all 36 solves (the one-point rule passes the patch test on parallelepipeds), which shows the M1 error comes from the moves; V1 recorded |
| M7 | `sb_patch_moved.rs` line 454: the N1 field `Poly::quadratic()` replaced by `Poly::linear_a()` | N1 |

M3 is committed as `crates/rcfd-fem/tests/sb_patch_moved_stored.mutation.patch` (made with `git diff`, both files), first
line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sb_patch_moved_stored s_stored_mesh_of_the_moved_boxes`
(the test of S2b and S4, which must fail under it).

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository for the purpose, by exact text replacement (each old text checked to
occur once), the source restored before the next, all built in the copy's `target/mutation`. M3 is applied by `git apply`
of the committed patch, and its first line's command is run in the copy as well. Before each run `git diff --stat` in the
copy shows the changed source; a mutant that does not compile is not a run and is reported. Each mutant runs once, with
`--no-fail-fast`, `cargo test --release -p rcfd-fem --target-dir target/mutation --test sb_patch_moved --test sb_patch_moved_stored -- --test-threads=1 --nocapture`.
A mutation is caught by a check if that check prints "MISSED" on at least one configuration and its test fails (for M4,
the panic of the mesh build in T-V counts as V1, as ADR 0358 registered). The copy's `target/mutation` is deleted
afterwards, before any unpatched run in that target. Separately, every committed `crates/*/tests/*.mutation.patch` is
checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 0; 112000

(Expected done: the library and the test files are those of ADR 0358's and ADR 0362's runs, which met every check; in ADR
0362's run the unmoved mesh through the real test (its MU1) and the control C2 (expected amplitude 0) made S2b and S4 miss
on all 18 meshes. No further registration; no heavy run (R1 took 0.3 s in ADR 0358); seven mutant builds of `rcfd-fem` in
one copy. No question for the maintainer expected. Bytes to read: the brief's reading list 38804, ADR 0362 15950, ADR 0891
28569, the two test files 25137, the head of ADR 0874.)

## Decision rule

- **done** for F-461: P1, P2, V1, V2, N1, S, C, B and B0 hold in their single registered run, with no amendment of this
  registration; M1 is caught by P1 and P2 with the relative energy error `>= 1e-5` in each of the 36 solves (clause c8); M3
  is caught by S2b and S4; M4, M5, M7 are caught by the checks they must be caught by; the equivalent mutant M2 survives and
  the control M6 meets P1 and P2, as registered.
- **partial**: otherwise, with the tests built: a check missed (recorded as a miss with its number and cause; by rule 2 it
  would be held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a
  check met only after an amendment, a check not run or not decided, a mutation not caught by a check it must be caught by,
  or M2 or M6 otherwise than registered.
- **todo**: the test files do not build or a default bit (B, B0) changes.

## What is not covered

- What ADR 0358 lists under "Limits (what is not covered)": Hex8 only on the unit cube, no tetrahedra; linear fields only,
  the quadratic one as control; interior nodes only moved; three seeds, two amplitudes, three meshes; the one-point rule as a
  library mutation on a scratch copy, no hourglass control; one material.
- What ADR 0362 lists: the stored-mesh check and the solves of ADR 0358 build their meshes by copies of the same generator
  with the same seed and tags, not the same objects (ADR 0362's remaining question 1, recommendation (a), leave). M3 changes
  both files, so the unmoved mesh reaches the solves and the stored check alike.
- ADR 0358's remaining question 2 (the mutation is a scratch-copy library edit, not an in-test switch) is not this work's.

## Addendum 1: results (2026-11-30)

Commits: the registration e59f75e1 (alone); the committed mutation M3, d53a2e40 (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered runs, made once each, at
d53a2e40 (logs in `f461-hex8-moved-patch-unamended-scratch`): R1 (`run_r1.log`) `sb_patch_moved` 3 passed,
`sb_patch_moved_stored` 3 passed; R2 (`run_r2.log`) `baseline_hashes` 3 passed, 1 ignored (its own), `rcfd-fem --lib` 17
passed, 1 ignored. Every number below is the one R1 printed; each equals ADR 0358's or ADR 0362's Addendum 1 to its printed
digits, except the upper end of V1's minimum at alpha 0.05, which R1 prints as 0.89989 where ADR 0358's text gives 0.95 (an
upper end, against no limit; the lower end 0.782, which the limit is against, is the same).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| P1 (c1 to c6) | `<= 1e-9` | 36 solves, relative L2 1.62e-16 to 2.96e-16 | yes |
| P2 (c7) | `<= 1e-9` | 36 solves, relative energy 5.52e-16 to 2.36e-15 | yes |
| V1 (c3) | `>= (1 - 6 alpha)^3`; `<= alpha` | min det J / regular: alpha 0.15, 0.389 to 0.700 (bound 1.0e-3); alpha 0.05, 0.782 to 0.900 (bound 0.343); largest offset 0.1414 to 0.1499 (0.15), 0.0471 to 0.04995 (0.05) | yes |
| V2 (c3) | `>= 0.3 alpha` | 0.534 alpha to 0.634 alpha | yes |
| N1 (c9) | `>= 1e-3` both | L2 2.26e-3 to 9.14e-3; energy 3.30e-2 to 6.69e-2 | yes |
| S (c3) | as stated | S0 64 to 343 nodes, 8 to 125 interior, equal; S1 0; S2 0.534 to 0.634 alpha; S2b 0.0267 to 0.0951; S3 0.1414 to 0.1499 (0.15) and 0.0471 to 0.04995 (0.05); S4 3.92e-3 to 8.38e-2; S5 0; all 18 meshes | yes |
| C (c3) | as stated, all 18 | C1: S2, S2b, S4 miss on all 18, the others met; C2: S2b, S4 miss on all 18, S2 met (0 >= 0) | yes |
| M1 (c8) | `>= 1e-5` | one-point rule (mutant M1): relative energy 6.05e-5 to 6.71e-3 over the 36 solves (summary line), relative L2 up to 4.24e-4 | yes |
| B | pass | `baseline_hashes` passed; `rcfd-fem --lib` passed | yes |
| B0 | as stated | `git diff e0a28835 --stat -- crates`: the patch file only (27 lines) | yes |

`python scripts/fmt_check.py rcfd-fem` (386 files in 10 batches): exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: clean (exit 0). All 110 committed `*.mutation.patch` files under `crates/` apply to the
branch head (`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of d53a2e40 made a git repository, `mutate.py` in the scratch folder, target
`target/mutation` in the copy; each log `mut_M*.log` shows the `git diff --stat` of its mutant, the `Compiling` of
`rcfd-fem`, and an empty diff after the restore; every mutant compiled; each run once with `--no-fail-fast`; the copy's
`target/mutation` deleted afterwards):

| Id | Must be caught by | Result | As registered |
| --- | --- | --- | --- |
| M1 `gauss_1` | P1 and P2, energy `>= 1e-5` in each solve | P1 and P2 MISSED in all 36 solves, relative energy 6.05e-5 to 6.71e-3; V1, V2, N1, S, C passed | yes |
| M2 `gauss_3` | survives | every test passed (P1 at most 2.75e-16, P2 at most 2.47e-15) | yes |
| M3 `ALPHAS` 0 in both files (committed) | S2b and S4 | T-S: S2b and S4 MISSED on all 18 meshes (0 against 1e-3 and 1e-5), S2 and S3 met trivially (limits 0); the patch's own command failed in the copy (exit 101). Recorded, not counted: V1 MISSED at n = 6 (min det J / regular 1.0000 against 1.0, rounding, as in ADR 0358); V2, P1, P2, N1 met; C1 also failed (its S2 against the registered alpha, now 0, is met) | yes |
| M4 amplitude 0.4 | V1 | all three tests of `sb_patch_moved.rs` panic at the mesh build (`add_block` refuses the inverted element, line 260), T-V among them | yes |
| M5 node 0 +1e-6 | P1 and P2 | P1 (up to 5.28e-8) and P2 (1.84e-7 to 2.77e-7) MISSED in all 36 solves; N1 passed | yes |
| M6 `gauss_1` on the unmoved mesh | control: P1, P2 met | P1 at most 3.45e-16, P2 at most 4.10e-15, all 36 met; V1 MISSED at n = 6 by the same rounding as M3 | yes |
| M7 N1 field linear | N1 | N1 MISSED on all 18 meshes | yes |

**Deviations.** None from the registered runs. No registered run was repeated; the mutation script ran each mutant once.

What was not run: nothing of what was registered was left out.

Size (actual): done; 0; 0; 0; 115000

**Decision by the registered rule: done.** P1, P2, V1, V2, N1, S, C, B and B0 hold in their single registered run, with no
amendment; M1 is caught by P1 and P2 with the relative energy error `>= 1e-5` (6.05e-5 at least) in each of the 36 solves;
M3 is caught by S2b and S4; M4, M5, M7 are caught by their checks; M2 survives and M6 meets P1 and P2, as registered.

### Open questions for the maintainer

None. No question of scope came up: ADR 0358's limits not covered and its remaining question 2, and ADR 0362's remaining
question 1 (the stored check and the solves build separate mesh objects from the same generator), are outside this work,
as the brief says.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0894, 2026-11-30, done: ADR 0358's checks run again on main as registered, with ADR 0362's stored-mesh check registered from the start as the catcher of mutation M3 and no amendment, no change of library or test; over the 36 solves on moved Hex8 boxes the relative L2 error is at most 3.0e-16 and the energy error at most 2.4e-15 (limit 1e-9), the one-point stiffness rule gives energy errors of 6.1e-5 to 6.7e-3 (limit 1e-5), the quadratic control is not reproduced, an unmoved mesh in both test files is caught by the absolute floors S2b and S4 on all 18 meshes (committed as a patch), baseline_hashes passes, and seven of seven mutations behave as registered.
