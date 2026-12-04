# ADR 0972: F-573 registration: ADR 0487's checks of the follower shell pressure run again on main, with the cylinder clause by the Newton driver of F-578

Status: **REGISTERED 2026-12-01, written before any code of F-573 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read" were
read, and the numbers below are taken from the addenda of ADR 0487 and ADR 0490, not measured again. Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f573-follower-shells-unamended.md` ([the brief](briefs/f573-follower-shells-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f573-follower-shells-unamended`,
at the brief's commit b7185266 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f573-follower-shells-unamended-scratch`. This is a further registration of roadmap item F-573
under rule 13; its parent is [ADR 0487](0487-f573-registration-follower-pressure-on-shells.md), whose checks it runs again,
and the driver that runs its cylinder clause is that of [ADR 0490](0490-f578-registration-corotational-shells-newton-driver.md)
(F-578).

Size (agent): done; 0; 0; 0; 125000

## The item and the lead's decision

The acceptance of F-573 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. ShellPressure gains a follower form on the current mid-surface with its load stiffness, against central differences within 1e-6 on Shell4 and Shell3; a thin cylinder of shells under follower internal pressure follows p = E t (lambda^2 - 1)/(2 R) within 1 percent to the stretch 1.5; the dead ShellPressure keeps its bits.

Its gap: "No unmet clause is recorded: the cylinder clause was a known miss of this item and is met by F-578 (5.36e-4 for
Shell4, 5.40e-4 for Shell3 to stretch 1.51). Only the closing of the item remains."

The lead's decision of 2026-11-30 (in the brief): ADR 0487's checks are run again on main, registered from the start in
their corrected form (the two set-ups that ADR 0487 amendment 1 corrected, K1' and C2b', in place of the run-1 forms), the
cylinder clause registered with ADR 0487's limit and run by the shell-capable Newton driver of F-578, the mutations as ADR
0487 registered them, limits unchanged, ADR 0487's known-miss records left ignored and unedited, no library change and no
amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's standing instruction of
2026-11-26 (go with the recommended option always). ADR 0487's clauses are kept: **a0** every limit registered; **a1** the
follower form of the shell pressure on the current mid-surface and its load stiffness, against central differences within
`1e-6` on Shell4 and on Shell3; **a2** the thin cylinder of shells under follower internal pressure follows the thin law
within 1 percent to the stretch 1.5; **a3** the dead `ShellPressure` keeps its bits. Scope that ADR 0487 names as not
covered (no `Load` variant or case-file key, no pressure field, no closed-volume term) is not this work's.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0487 in full (the acceptance, D0 to D5, the arithmetic
1 to 8, the checks, the mutations MU1 to MU6, the decision rule, amendment 1 with K1' and C2b', Addendum 1, its remaining
questions and roadmap entries); ADR 0490 at its sections D6 (the cylinder CY4, CY3, X1, X2), the check table, the
mutations, amendments 1 to 4 and Addendum 1 (the CY4, CY3 and X1 rows); the F-573 and F-578 entries of `docs/roadmap.json`
(by a script); the test file `crates/rcfd-fem/tests/sa_shell_follower.rs` in full (745 lines); the head, the digest table
and the assertion of `crates/rcfd-fem/tests/sa_shell_follower_default_bits.rs` (lines 1 to 30 and 127 to 253); the
cylinder of `crates/rcfd-fem/tests/sa_corot_shell.rs` (lines 670 to 748, by search) and its diff since ADR 0490; the
code of `FollowerPressure` in `crates/rcfd-fem/src/follower.rs` (lines 60 to 345 and `buckling_factors`, lines 484 to 496);
`verify_patch` of `scripts/push_main.py`; [ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md) for the
form; [the tolerance table](../process/tolerances.md); the list of committed `*.mutation.patch` files under
`crates/rcfd-fem/tests/` (none for `sa_shell_follower*`).

No arithmetic was done for this registration beyond the margins of the check table (limit over the measured number of ADR
0487 or 0490, or for a lower bound the measured number over the limit).

## Main's code at the checks' paths against what ADR 0487 and 0490 measured

ADR 0487 measured at 8586a41e (run 2) and 5a3ce1f7 (run 1); ADR 0490 measured CY4, CY3 at c883de4e (its run 1) and ran
its mutations at 6734b73c. On main (b7185266), by `git diff`:

1. `crates/rcfd-fem/src/follower.rs` against 8586a41e: the code of `FollowerPressure` (`new`, `on_shells`, `face_pressure`,
   `positions`, `face_force`, `face_stiffness`, `force`, `load_stiffness`, `symmetric_negative`, `Contribution::add`) and
   `buckling_factors` is unchanged; the one removed line is an import widened. Added since: module documentation lines, two
   provided trait methods of `Contribution` on `FollowerPressure` (`add_load_factor_derivative` and `add_full`, ADR 0560,
   used by the arc length and the full-tangent paths, not by `solve_with` with its defaults) and new functions of ADRs 0580,
   0589, 0590, 0596, 0600. The documentation of `on_shells` (lines 137 to 139) still says that the Newton driver does not
   take shells, which F-578 made untrue; a text difference only, not changed here (no library change).
2. `crates/rcfd-fem/tests/sa_shell_follower.rs` against 8586a41e: one added line, the attribute `#[ignore = "superseded by
   ADR 0490 (F-578) ..."]` on `c1r_the_newton_driver_refuses_shells` (ADR 0490 X2); every body unchanged.
   `crates/rcfd-fem/tests/sa_shell_follower_default_bits.rs`: unchanged.
3. `crates/rcfd-fem/src/shell_corot.rs`: unchanged since 6734b73c; it differs from c883de4e, where ADR 0490 measured CY4
   and CY3, by ADR 0490 amendment 2 (positions relative to the element, 46 lines in, 18 out). ADR 0490's mutations and its
   regression run were at the amended code.
4. `crates/rcfd-fem/src/nonlinear.rs` (the Newton driver), `shell.rs`, `shell3.rs`, `loads.rs`, `buckling.rs` and
   `geometric_struct.rs` have changed since both measurements (opt-in features of later items, each registered with its
   defaults bit-identical). The dead paths are guarded by N1; the driver's path for C1 is the default `NewtonOptions::new(20)`.
   These differences are why the run is made, not a reason to change any limit.

## Design

No design of its own. The design is ADR 0487 D1 to D5 (the follower shell pressure, its load stiffness, the cylinder, the
ring buckling, the bit record) and ADR 0490 D1 to D3 (the corotated shells in the Newton driver); the library is main's,
unchanged. The existing tests are run as they are on main; their ignored records (`*_known_miss` of ADR 0487 run 1, the C1
record, C1r superseded by ADR 0490 X2) are not run and not edited.

**The one new test (the cylinder clause).** Clause a2 has no regular test of F-573 on main: ADR 0487's
`c1_cylinder_follower_internal_pressure_known_miss` is an ignored record (rule 2: not edited), and ADR 0490's
`cy4_cy3_cylinder_under_follower_internal_pressure` belongs to F-578 and checks the largest deviation only. So the clause is
written in a new file, `crates/rcfd-fem/tests/sa_shell_follower_newton_f573.rs` (header naming ADR 0972 and F-573), after
this commit and before any run: the computation of ADR 0487's C1 copied with its helpers (`strip`, `p_thin`, `Recorder`,
`mean_stretch`, from `sa_shell_follower.rs` lines 389 to 455), on the Shell4 strip (C1) and on the strip cut into Shell3
(C1-3, as ADR 0490 CY3). The model: the quarter ring `R = 1`, `t = 0.01`, width `0.05`, 24 elements over the quarter and 1
across, `E = 2e11`, `nu = 0`; held `u_z, theta_x, theta_y` on every node, `u_y, theta_z` on `theta = 0`, `u_x, theta_z`
on `theta = pi/2`. The load: `FollowerPressure::on_shells(model, "all", p_ref)`, `p_ref = E t (1.51^2 - 1)/(2 R)`,
through a recorder contribution, `nonlinear::solve_with(model, [], [], NewtonOptions::new(20), [recorder])`. At every
converged step `|p/p_thin(lambda) - 1| <= 1e-2`, `lambda` the mean of `abs(x_perp)/R` over the nodes, `p` the load factor
times `p_ref`; the last `lambda >= 1.5`. A refusal or a failed step sequence is a miss of the clause (a `holds` row that
prints the error). One test, `c1_cylinder_follower_internal_pressure_by_the_newton_driver`, runs both strips; each row prints
its number and `met` or `MISSED` before the test's single assertion.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

`cargo test -p rcfd-fem --release --test sa_shell_follower --test sa_shell_follower_default_bits --test sa_shell_follower_newton_f573 -- --test-threads=1 --nocapture`

(ignored tests not included), then once each `cargo test -p rcfd-fem --release --lib` and `cargo test -p rcfd-api --release
--test baseline_hashes`.

Every limit is ADR 0487's, unchanged. Estimates are ADR 0487's measured numbers (Addendum 1; for K1' and C2b' its run 2)
and, for C1 and C1-3, ADR 0490's CY4, CY3 and X1; for a list the largest (for a lower bound the smallest). Margins are limit
over estimate, or estimate over limit for a lower bound. "Line" is the line of the call that records the row in
`sa_shell_follower.rs` unless another file is named.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1s | a1 | max abs(K - K_cd) over max abs(K): Shell4 element, Shell3 element, Shell4 patch, Shell3 patch (`s1s_s3s_k1_corrected`, line 638) | `<= 1e-6` each | the acceptance of F-573 | `2.50e-10` | 4.0e3 | code verification |
| S3s | a1 (control) | the two single elements: max abs(K - K^T) over max abs(K) (line 644) | `>= 1e-3` each | ADR 0487 S3s | `1.94` | 1.9e3 | code verification |
| K1 | a1 (D1) | the contribution's force is `-f(u)`, bits, both elements (line 658) | equal bits | ADR 0487 K1; tolerance table, "Bit-identity of default output" | equal | 1 | code verification |
| K1' | a1 (D1) | the contribution's tangent is `-(K + K^T)/2` with `x + 0.0` on both sides, bits, both elements (line 659) | equal bits | ADR 0487 amendment 1 | equal | 1 | code verification |
| S4s | a1 (D1) | flat Shell4 and Shell3: max abs(force(0, 1) - f_dead) over max abs(f_dead) (`s4s_w1_against_the_dead_shell_pressure`, line 273) | `<= 1e-10` each | ADR 0487 S4s; tolerance table, "Same discrete problem by two routes" | `5.0e-16` | 2.0e5 | code verification |
| W1 | a1 (D1) | warped Shell4 at `u = 0`: the resultant's relative difference to the dead one (line 303) | `<= 1e-10` | ADR 0487 W1 | `2.4e-16` | 4.2e5 | code verification |
| W1n | record | the same, nodal max difference over max abs(f_dead) (line 304) | recorded | ADR 0487 W1 | `2.30e-2` | none | code verification |
| C2a | a2 (companion) | cylinder of 64 x 4 facets at `lambda = 1.5`: the radial sum over `p N lambda R L sin(2 pi/N)`, minus 1, absolute; Shell4 and Shell3 (`c2_cylinder_corrected`, line 710) | `<= 1e-11` each | ADR 0487 C2a | `2.2e-15` | 4.5e3 | code verification |
| C2b | a2 (companion) | Shell4: max over nodes of abs(f . e_theta), abs(f . e_z) over max abs(f) (line 727) | `<= 1e-11` | ADR 0487 C2b | `1.1e-15` | 9.1e3 | code verification |
| C2b' | a2 (companion) | Shell3: the same over the interior rings (line 720); abs(sum f . e_theta) over max abs(f) (line 725) | `<= 1e-11` each | ADR 0487 amendment 1 | `4.2e-15` | 2.4e3 | code verification |
| C2b3 | record | Shell3, the same over all nodes (the end rings) (line 716) | recorded | ADR 0487 amendment 1 | `8.19e-3` | none | code verification |
| C2c | a2 (control) | the dead load on the same mesh: abs(lambda sum f_dead . e_r over sum f . e_r - 1), Shell4 and Shell3 (line 733) | `<= 1e-11` each | ADR 0487 C2c | `3.6e-15` | 2.8e3 | code verification |
| C2d | a2 (control) | sum f . e_r over sum f_dead . e_r, minus 1, Shell4 and Shell3 (line 738) | `>= 0.49` each | ADR 0487 C2d | `0.5000` | 1.02 | code verification |
| C1 | a2 | Shell4 quarter ring under the follower internal pressure by the Newton driver, 20 steps: abs(p/p_thin - 1) at every step; last `lambda` (`sa_shell_follower_newton_f573.rs`, `c1_cylinder_follower_internal_pressure_by_the_newton_driver`) | `<= 1e-2` each; `>= 1.5` | the acceptance of F-573 (1 percent, stretch 1.5) | `5.357e-4`; `1.5098` | 18.7; 1.007 | solution verification |
| C1-3 | a2 | the same on the Shell3 strip (same test) | `<= 1e-2` each; `>= 1.5` | the acceptance of F-573 | `5.395e-4`; `1.5098` | 18.5; 1.007 | solution verification |
| S2s | B (condition) | the reduced `K_p` of the Shell4 strip at `u = 0`: max abs(K - K^T) over max abs(K) (`b1s_b2s_b3s_b4s_s2s_ring_buckling_with_shells`, line 560) | `<= 1e-11` | ADR 0487 S2s | `4.3e-16` | 2.3e4 | code verification |
| B1s | companion | Shell4 ring buckling with the load stiffness: abs(p_cr over 3 E I/R^3 - 1) (line 588) | `<= 2e-2` | ADR 0487 B1s (ADR 0480's limit for the solid ring) | `3.31e-3` | 6.0 | solution verification |
| B2s | control | without the load stiffness: abs(p_cr over 4 E I/R^3 - 1) (line 593) | `<= 3e-2` | ADR 0487 B2s | `3.68e-3` | 8.2 | solution verification |
| B3s | companion | the lowest modes of B1s and B2s: correlation with `cos 2 theta` (lines 598, 599) | `>= 0.99` each | ADR 0487 B3s | `1.0000` | 1.01 | solution verification |
| B4s | record | B1s and B2s on the Shell3 strip (lines 601 to 604) | recorded | ADR 0487 B4s | `+2.76e-3`; `+3.13e-3` | none | solution verification |
| N1 | a3 | the 10 digests of fb7c5d94: dead `ShellPressure` (flat and warped Shell4, Shell3), `ShellPressureAngleWeighted`, a Shell4 plate static solve, the Shell4 strip buckling, the solid follower on Hex8 and Tet10, the follower buckling of a Hex8 column (`sa_shell_follower_default_bits.rs`, `n1_default_bits`, assertion line 253) | 0 digests differ | the acceptance of F-573 (the dead ShellPressure keeps its bits); tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| N2 | a3 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| N3 | a3 | `cargo test -p rcfd-fem --release --lib` passes; `git diff b7185266 --stat -- crates` lists only the new test file and the committed mutation patch | pass; as stated | rule 3 (no library change) | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

ADR 0487's C1r is not a row: it asserted the refusal of shells by the Newton driver, which F-578 removed by its
acceptance; it is an ignored record on main (ADR 0490 X2) and C1 replaces the finding it recorded. ADR 0487's run-1 rows of
K1 (tangent) and C2b (Shell3) are not rows: their corrected forms K1' and C2b' are registered from the start.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the new file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and
`python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

The controls are ADR 0487's and are rows above: S3s (the load stiffness of a free element is not symmetric, so the
symmetry of S2s is not vacuous), C2c and C2d (the dead load differs from the follower by the factor `lambda`), B2s (without
the load stiffness the ring buckles at `4 E I/R^3`, not `3`).

The mutations are ADR 0487's six, written now against `crates/rcfd-fem/src/follower.rs` on main (lines of b7185266), run
one at a time on a `git archive` copy of the tip with `--target-dir target/mutation`, the registered command of the three
test files with `--no-fail-fast`; before each run `git diff --stat` in the copy must show the change, and the log must show
`rcfd-fem` compiled. C1 and C1-3 are named as catchers where the mutated code is on their path (the force of the
contribution in the driver).

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| MU1 (committed, rule 16) | the shell faces take the solid sign: in `face_pressure` (line 195) `-(load_factor * self.pressure)` becomes `load_factor * self.pressure` | S4s, C2a, B1s, C1 |
| MU2 | the shell negation in the force only: in `load_stiffness` (line 315) and `symmetric_negative` (line 332) `self.face_pressure(load_factor)` becomes `load_factor * self.pressure` | S1s, B1s |
| MU3 | the shell faces take the equations of the rotations: in `on_shells` (line 169) `dofs.equation(node, c)` becomes `dofs.equation(node, c + 3)` | S4s, C2a, C1 |
| MU4 | the force of the shell faces on the reference positions: in `force` (line 300) `Self::positions(face, u)` becomes `face.x0.clone()` when `self.shell` | S1s, C2a, C1 |
| MU5 | `on_shells` skips the Shell3 elements of the set: `continue` for a Shell3 after line 155 | S1s (Shell3), S4s, C2a (Shell3), C1-3 |
| MU6 | `buckling_factors` ignores its pressures: the loop of lines 492 to 494 removed | B1s |

MU1 is committed as `crates/rcfd-fem/tests/sa_shell_follower_newton_f573.mutation.patch` (made with `git diff`), first
line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_shell_follower_newton_f573`: the
test that must fail is the new one, which exists and runs. Its own command is also run once in the mutation copy.

## Decision rule

- **done** for F-573: every clause (a1, a2, a3, through the rows S1s, C1, C1-3, N1, N2, N3) and every other row of the
  table holds in its registered run with no amendment, the defaults are bit-identical (N1, N2, N3), and each of MU1 to MU6
  is caught by at least one registered check.
- **partial** otherwise; a miss is recorded with its number and cause, held as rule 2 holds a known miss, and not re-run.

The expected outcome is **done**: the code of the follower shell pressure is unchanged since ADR 0487, and the driver met
the cylinder clause in ADR 0490 with a margin of 18.

## Not covered

- What ADR 0487 lists as not covered: no `Load` variant or case-file key for the follower shell pressure, no pressure field,
  no follower traction on shells, no closed-volume term; the warped Shell4 follows the bilinear mid-surface (W1n).
- The documentation of `on_shells` that still says the driver takes no shells (finding 1 above): a text change of the
  library, not made here.
- ADR 0490's own checks (CY4, CY3 and the rest of `sa_corot_shell.rs`) are F-578's, re-run by another agent (ADR 0970).

## Open questions taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation)

1. **Where the cylinder clause is checked.** Options: (a) a new test file of this ADR that repeats ADR 0487's C1 on main;
   (b) name ADR 0490's `cy4_cy3_cylinder_under_follower_internal_pressure` as F-573's check; (c) run ADR 0487's ignored
   record with `--include-ignored`. Taken (a), as the brief says: (b) is another item's test, which another agent re-runs,
   and (c) runs a known-miss record whose ignore attribute rule 2 keeps.

## Addendum 1 (2026-12-01): results

Runs, each once, `CARGO_TARGET_DIR` in the scratch folder: the registered command at 26495a40 (`run.log`; the three files:
4 passed with the 4 ignored records not run, 1 passed, 1 passed; the new test 5.8 s); `cargo test -p rcfd-fem --release
--lib` (`lib.log`: 17 passed, 1 ignored, its own); `cargo test -p rcfd-api --release --test baseline_hashes`
(`baseline.log`: 3 passed, 1 ignored, its own). No limit was changed, no test ignored, skipped or run again, and there was
no amendment.

| Id | Limit | Measured | Met |
|---|---|---|---|
| S1s Shell4 element, Shell3 element, Shell4 patch, Shell3 patch | `<= 1e-6` each | `2.4960e-10`, `1.7868e-10`, `1.8813e-10`, `1.9944e-10` | yes |
| S3s the two elements | `>= 1e-3` each | `1.9399`, `2.0000` | yes |
| K1 force, both elements | equal bits | equal | yes |
| K1' tangent, both elements | equal bits | equal | yes |
| S4s flat Shell4, flat Shell3 | `<= 1e-10` each | `1.8974e-16`, `5.0310e-16` | yes |
| W1 warped Shell4 resultant | `<= 1e-10` | `2.3764e-16` | yes |
| W1n nodal | recorded | `2.300032e-2` | recorded |
| C2a Shell4, Shell3 | `<= 1e-11` each | `2.2204e-15`, `2.2204e-15` | yes |
| C2b Shell4 | `<= 1e-11` | `1.1135e-15` | yes |
| C2b' Shell3 interior rings; the tangential sum | `<= 1e-11` each | `1.0516e-15`; `4.2374e-15` | yes |
| C2b3 Shell3 all nodes | recorded | `8.187808e-3` | recorded |
| C2c Shell4, Shell3 | `<= 1e-11` each | `2.8866e-15`, `3.5527e-15` | yes |
| C2d Shell4, Shell3 | `>= 0.49` each | `0.5000`, `0.5000` | yes |
| C1 Shell4, 20 steps by the Newton driver | `<= 1e-2` each; last `>= 1.5` | `5.3570e-4` at every step; last `lambda = 1.50977` | yes |
| C1-3 Shell3, 20 steps | `<= 1e-2` each; last `>= 1.5` | `5.3557e-4` to `5.3953e-4` (largest at step 1); last `1.50977` | yes |
| S2s | `<= 1e-11` | `4.2633e-16` | yes |
| B1s | `<= 2e-2` | `3.3108e-3` (`p_cr = 3.009932 E I/R^3`) | yes |
| B2s | `<= 3e-2` | `3.6777e-3` (`4.014711 E I/R^3`) | yes |
| B3s with, without | `>= 0.99` each | `1.0000`, `1.0000` | yes |
| B4s Shell3 with; without | recorded | `+2.764683e-3`; `+3.131390e-3` (correlations `1.000000`) | recorded |
| N1 | 0 digests differ | the 10 digests equal (`n1_default_bits` passed) | yes |
| N2 `baseline_hashes` | pass | 3 passed, 1 ignored | yes |
| N3 | pass; as stated | `--lib` 17 passed; `git diff b7185266 --stat -- crates`: the new test file and its mutation patch only | yes |

Every measured number equals ADR 0487's and ADR 0490's to the digits they printed (C1 equals ADR 0490 CY4 and X1; C1-3
equals CY3), so the changes of main listed above changed none of these results.

### Mutations

One `git archive` copy of d6778853 in the scratch folder (`mutate.py`; deleted after the runs), one at a time, the
registered command with `--target-dir target/mutation --no-fail-fast`; each log (`mut-MU*.log`) shows the `git diff --stat`
of one changed `follower.rs` and one `Compiling rcfd-fem`; every run exited 101.

| Id | Must be caught by | Caught by (rows that printed `MISSED` or failed) | As registered |
|---|---|---|---|
| MU1 shell faces with the solid sign | S4s, C2a, B1s, C1 | S4s (`2.0`), W1, C2a (`2.0`), C2c, C2d, B1s (`1.009`), C1 and C1-3 (the driver stops in step 1 after 5 halvings on a negative pivot); not S1s (force and stiffness flip together) | yes |
| MU2 stiffness keeps the solid sign | S1s, B1s | S1s (`2.0`, all four), B1s (`1.009`), C1 and C1-3 (negative pivot in step 1) | yes |
| MU3 the equations of the rotations | S4s, C2a, C1 | S4s (`1.0`), W1, C2a (`1.0`) to C2d, S2s (NaN), B1s (`0.338`), C1 and C1-3 (no convergence in step 1) | yes |
| MU4 force on the reference positions | S1s, C2a, C1 | S1s (`1.0`, all four), C2a (`0.333`), C2c, C2d, C1 and C1-3 (`3.11e-2` at step 1 to `0.387` at step 20, last `lambda = 1.3866`) | yes |
| MU5 Shell3 elements skipped | S1s Shell3, S4s, C2a Shell3, C1-3 | S1s and S3s Shell3 (NaN), S4s Shell3 (`1.0`), C2a to C2d Shell3, C1-3 (no convergence in step 1); C1 Shell4 met, as expected | yes |
| MU6 `buckling_factors` ignores its pressures | B1s | B1s (`0.338`), and N1 (the digest of the Hex8 column's follower buckling) | yes |

Six of six caught, each by a check it was registered for. The committed patch (MU1) applied to the copy failed its own
command, `cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_shell_follower_newton_f573`, exit 101
(`mu1-own.log`); `git apply --check` of it passes on the branch.

### Other checks of rule 7

`python scripts/fmt_check.py rcfd-fem`: 396 files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release --all-targets
-- -D warnings`: the first call failed on one lint in the new test file (`neg_cmp_op_on_partial_ord`, line 208, in the
printed largest deviation, which no check reads); the line was rewritten as `dev.is_nan() || dev > worst` (the same truth
value) in 8a3d6546, after the registered run, and clippy then passed. `docs_site`, `roadmap_proposals.py check` and
`process_report.py --check` are reported by the agent beside this addendum.

### Deviations

- The clippy fix above changes a line of the new test after its registered run; no checked value, limit or row depends on
  it, and the test was not run again.
- None other. No amendment.

### Not run

- The ignored records of `sa_shell_follower.rs` (ADR 0487's three `*_known_miss` and the superseded C1r), as registered.
- The whole workspace suite (the lead's gate).

Size (actual): done; 0; 0; 0; 135000

### Decision

**done** by the registered rule: every clause holds in its registered run with no amendment (a1 by S1s, a2 by C1 and C1-3,
a3 by N1, N2, N3), every other row is met, the defaults are bit-identical, and each of MU1 to MU6 is caught by a registered
check.

## Open questions for the maintainer

1. **The stale documentation of `FollowerPressure::on_shells`** (`crates/rcfd-fem/src/follower.rs`, lines 137 to 139: the
   Newton driver "does not take shell models"). Options: (a) a text-only correction in a later library change of the
   module; (b) leave it. Recommendation (a), in the next item that touches `follower.rs`; it changes no output.

## For the lead: roadmap entries

Proposed status of F-573: **done**. Note:

> ADR 0972, 2026-12-01, done: ADR 0487's checks run again on main in their corrected form with no amendment and no library change, the cylinder clause by the shell-capable Newton driver of F-578 in a new test: the quarter cylinder under the follower internal pressure follows p = E t (lambda^2 - 1)/(2 R) within 5.36e-4 (Shell4) and 5.40e-4 (Shell3) at every step to the stretch 1.5098 (limit 1 percent); load stiffness against central differences within 2.5e-10 (limit 1e-6); dead ShellPressure 10 digests and baseline hashes unchanged; six of six mutations caught (MU1 committed as a patch).

## Answers of the maintainer (2026-11-30), written by the lead

Question 1 (the on_shells documentation of follower.rs, lines 137 to 139, still says the driver refuses shells): option (a), a text-only correction in the next item that touches follower.rs, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Merged at e082cd76; F-573 recorded done. The clippy rewrite of 8a3d6546 after the registered run is in a line no check reads; push_main's gate ran the new test on the merged code.
