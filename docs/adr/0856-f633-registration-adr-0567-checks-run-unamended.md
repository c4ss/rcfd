# ADR 0856: F-633 registration: ADR 0567's checks of the curvature Shell3 pressure load, run as registered with no amendment

Status: **REGISTERED 2026-11-29, written before any code of F-633 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0567's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f633-shell3-pressure-unamended.md` ([the brief](briefs/f633-shell3-pressure-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 5. Branch `f633-shell3-pressure-unamended`,
at the brief's commit 5bc1acaa (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f633-shell3-pressure-unamended-scratch`. This is a further registration of roadmap item F-633;
its parent is [ADR 0567](0567-f633-registration-shell3-pressure-load-exact-for-the-uniform-membrane-state.md), whose
checks it runs again.

## The item and the lead's decision

The acceptance of F-633 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. An opt-in Shell3 pressure load built from a local curvature estimate, on the unstructured sphere octant of ADR 0550 (t = 0.01): the radial displacement within 2 % of `p R^2 (1 - nu)/(2 E t)` at every node at n = 16 and n = 32, the one-diagonal cylinder O1 of ADR 0461 within 1 %, defaults bit-identical.

Its gap: "No unmet clause is recorded: all limits are met. Partial only because the sign-symmetry check S1 was met after
amendment 1 (signed zeros). On a non-quadric torus patch the boundary-node curvature is about 14 percent off, taken by
F-656."

The lead's decision of 2026-11-29 (in the brief): ADR 0567's checks are run again on main as written, with no amendment,
on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always), as ADR 0855 did for
F-683. ADR 0567's amendment 1 corrected the set-up of S1 after its run 1 (the comparison of the zero moment entries,
`-0.0` against `0.0`, bit for bit); the corrected check was then met, which by ADR 0567's rule gives partial. Here the
corrected comparison is the measure of S1, named before the run, and the run is made once with nothing amended. The scope
ADR 0567 lists as not covered (the non-quadric torus patch) is F-656's
([ADR 0579](0579-f656-registration-curvature-shell-pressure-on-a-non-quadric-shell.md)) and is not this work's.

## What was read

AGENTS.md; the rules (version 5, in full); the brief (in full); ADR 0567 in full (the acceptance and its clauses a0 to a4,
designs 1 to 5, the checks, the mutations, the decision rule, amendment 1, Addendum 1 and its roadmap entries); ADR 0855
in full (the form of this kind of registration); the test file on main `crates/rcfd-fem/tests/sa_shell_pressure_curvature.rs`
in full (750 lines, unchanged since ADR 0567's commit ae9a86a6); `crates/rcfd-fem/src/shell3_curvature.rs` in full (601
lines); `crates/rcfd-fem/src/loads.rs` at the `Load::ShellPressureCurvature` arm (lines 150 to 160) and
`add_shell_pressure_curvature` (lines 444 to 478); the head of ADR 0579 and of
`crates/rcfd-fem/tests/sa_shell_pressure_curvature_torus.rs`; [the tolerance table](../process/tolerances.md) (rows
"Bit-identity of default output", "Same discrete problem by two routes", "Agreement with a closed form");
`verify_patch` of `scripts/push_main.py`; the list of committed `*.mutation.patch` files under `crates/rcfd-fem/tests/` (none
for this test file); the roadmap entry of F-633 (by a script).

Since ADR 0567, F-656 (ADR 0579, commit 9814173d) changed `shell3_curvature.rs` and `loads.rs`: it added the field
`NodalCurvature::jet`, the enum `CurvatureBoundary` (default `Quadric`), the `_with` functions and a `boundary` field of
`Load::ShellPressureCurvature`. `Load::shell_pressure_curvature` builds `CurvatureBoundary::Quadric`, and that arm calls
`pressure_load_curvature`, whose topology, fit and assembly are those of ADR 0567 (the arithmetic lines are unchanged;
`git diff ae9a86a6 HEAD` removes only the old `NodalCurvature` literal and the old return expression of the function now
split into `assemble`). The run below is of the library as it is on main, through that default path.

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0567's measured number).

## Design

No design of its own. The design is ADR 0567 designs 1 to 4 (the area-gradient load scaled by `p / (2 kappa)`, the
boundary term of the smooth continuation, the implicit-quadric curvature estimate on the `k_i`-ring with `k_i = max(2, 4 -
d_i)`, the refusals); the code is the library on main and the test file on main, neither changed. No new test is written:
every clause of the acceptance has a test on main (the table below gives the assertion of each).

### The models (named before the run)

As the test file builds them: `E = 2e11`, `nu = 0.3`, `p = 1e5`, `R = 1`, steel density 7850.

- The unstructured octant of ADR 0550 design 2: `unstructured(n)` (line 198), `mesh(n, 0.2, 0.5)`, seed `546 + n`, at n = 16,
  32, 64; the structured octant `structured(16)` (line 202); the supports `octant_supports` (line 239); `t = 0.01` (and 0.001
  for X3); `u_r / ref` with `ref = p R^2 (1 - nu) / (2 E t)` (`octant`, line 256).
- The cylinder quarter O1 of ADR 0461: `cylinder_mesh(32, 16, Pattern::One, 0.0)` (line 287), `t = 0.01`, z = H free, the
  symmetry supports of `cylinder` (line 324), `u_r / (p R^2 / (E t))`; and for X2 the other diagonal, the checkerboard, the
  rows warped by 0.3 and 16 x 8.
- The torus patch of ADR 0567 design 3.4: `torus(n, jitter)` (line 601), N = 32 and 64 structured, N = 32 jittered 0.2.
- The load: `Load::shell_pressure_curvature("all", p)` (the default `CurvatureBoundary::Quadric`).

### The tests of the run

The four tests of the file that are not ignored:

- U1 `curvature_pressure_sphere_and_cylinder` (line 397): A1 to A3, X1 to X4, L1, L2, K1, K2, NC1 to NC3; one assertion,
  `c.finish()` at line 546.
- U2 `s1_negated_load_after_amendment_1` (line 574): S1 with the comparison of ADR 0567 amendment 1 (every entry the exact
  negation bit for bit, two zeros of either sign counting as equal); assertion at line 595.
- U3 `curvature_estimates_on_a_torus_patch` (line 651): T1, T2; assertion at line 669.
- U4 `curvature_pressure_refusals` (line 672): RF1; assertion at line 749.

The ignored test of the file (line 552, `s1_negated_load_bits_known_miss`) is ADR 0567's record of its run 1 of S1 on the
defective comparison (rule 2); it is not run, not edited and not part of this registration's checks. Each check prints its
number and `met` or `MISSED` before the test's one assertion, so a miss of one row does not hide the others of its test.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

`cargo test -p rcfd-fem --release --test sa_shell_pressure_curvature -- --test-threads=1 --nocapture`

Every limit is ADR 0567's, unchanged. Estimates are ADR 0567's measured numbers of its Addendum 1 (largest over the cases
of the row); margins are limit over estimate (for a lower bound, estimate over limit). The line is that of the call that
decides the row in the test file.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | a2 | octant n = 16, t = 0.01: `e = max_nodes abs(u_r / ref - 1)` (U1, line 418) | `<= 2e-2` | the acceptance of F-633 | `3.0e-14` | 6.7e11 | code verification |
| A2 | a2 | octant n = 32: `e` (U1, line 419) | `<= 2e-2` | the acceptance of F-633 | `7.8e-14` | 2.6e11 | code verification |
| A3 | a3 | cylinder O1: `e` against `p R^2 / (E t)` (U1, line 429) | `<= 1e-2` | the acceptance of F-633 | `2.0e-10` | 5.0e7 | code verification |
| X1 | design 1 | octant n = 16, 32, 64: `e` (U1, lines 420 to 422) | `<= 1e-8` each | ADR 0567 checks table; tolerance table, "Agreement with a closed form" (exact for the discrete problem, `1e-6` to `1e-9`) | `1.2e-13` | 8.3e4 | code verification |
| X2 | design 1.4 | cylinder 32 x 16 other diagonal, checkerboard, warped 0.3, 16 x 8: `e` (U1, line 438) | `<= 1e-7` each | as X1 | `1.4e-10` | 710 | code verification |
| X3 | design 1 | octant t = 0.001, n = 16 and 32: `e` (U1, line 445) | `<= 1e-7` each | as X1 | `1.4e-13` | 7.1e5 | code verification |
| X4 | design 1 | structured octant n = 16: `e` (U1, line 450) | `<= 1e-8` | as X1 | `2.8e-14` | 3.6e5 | code verification |
| L1 | design 1.3 | octant n = 32: the load against `(p R / 2) G_i`, plane-normal components removed on the symmetry planes, `max abs(F - F_ag) / max abs(F_ag)` (U1, line 468) | `<= 1e-10` | ADR 0567 checks table; tolerance table, "Same discrete problem by two routes" (between its `1e-8` and its rounding-only `1e-12`) | `6.9e-15` | 1.4e4 | code verification |
| L2 | design 1.4 | cylinder O1: the load against the polygon's tributary radial load, the same removal (U1, line 487) | `<= 1e-10` | as L1 | `6.8e-14` | 1500 | code verification |
| K1 | design 3.1 | `curvature_estimates`: octant n = 32 `max abs(kappa - 1/R)`, `max abs(n - x/R)`; cylinder O1 `max abs(2 R kappa - 1)`, `max abs(n - e_r)` (U1, lines 503, 504, 524, 525) | `<= 1e-10` each | ADR 0567 checks table; tolerance table, "Agreement with a closed form" (tighter: the quadric fit is exact on these surfaces, rounding only) | `3.6e-13` | 280 | code verification |
| K2 | design 3.2 | the counts of nodes with 2, 3, 4 rings: octant n = 32, cylinder O1 (U1, lines 506, 527) | `(361, 104, 96)`, `(377, 88, 96)` exactly | ADR 0567 checks table (`est_load.log` of its prototype) | equal | 1 | code verification |
| T1 | design 3.4 | torus structured N = 32: `max abs(kappa / kappa_exact - 1)` at the 2-ring nodes; at all nodes; the 2-ring order `log2(err(32) / err(64))` (U3, lines 658, 659, 660) | `<= 3e-3`; `<= 2e-1`; `>= 1.5` | ADR 0567 checks table (from its prototype `est_torus.log`; a parent-registered limit, not a tolerance row) | `1.2572e-3`; `1.3573e-1`; `1.546` | 2.4; 1.5; 1.03 | code verification |
| T2 | design 3.4 | torus jittered 0.2, N = 32: the same two maxima (U3, lines 667, 668) | `<= 2e-2`; `<= 2e-1` | as T1 | `1.0810e-2`; `1.3742e-1` | 1.9; 1.5 | code verification |
| S1 | design 1 | octant n = 16: every entry of the load of `-p` equals the negation of the entry of the load of `p` bit for bit, `(-a).to_bits() == b.to_bits()`, two zeros of either sign counting as equal (the measure of ADR 0567 amendment 1) (U2, line 590) | exact | ADR 0567 S1 and amendment 1; tolerance table, "Bit-identity of default output" | `true` | 1 | code verification |
| NC1 | a2 (negative control) | the default `Load::shell_pressure` on the octant n = 16 and 32: `e` (U1, line 537) | `> 2e-2` each | the acceptance of F-633 (the control misses its limit) | `2.2612e-1` (n = 32) | 11 | code verification |
| NC2 | a2 (negative control) | `Load::shell_pressure_angle_weighted` on the octant n = 32: `e` (U1, line 541) | `> 2e-2` | as NC1 | `1.4014e-1` | 7.0 | code verification |
| NC3 | a3 (negative control) | the default `Load::shell_pressure` on the cylinder O1: `e` (U1, line 544) | `> 1e-2` | as NC1 | `9.7210e-2` | 9.7 | code verification |
| RF1 | design 4 | refused with its key: a Shell4 element (`"shell pressure"`), a flat 4 x 4 plate (`"curvature"`), the octant n = 8 with one triangle reversed (`"orientation"`), an unknown set (`UnknownSet`), a NaN pressure (refused); the octant n = 8 taken and built (U4, lines 684 to 747) | each as stated | ADR 0567 design 4 | as stated | 1 | code verification |
| B1 | a4 | ADR 0567's B1 on the range it named: `git diff b29c1383 ae9a86a6 -- crates/*/src` touches only `rcfd-fem/src/{shell3_curvature.rs (new), lib.rs, model.rs, loads.rs}` and removes no line of the last three | as stated | ADR 0567 B1; rule 3 | as stated (ADR 0567: `lib.rs` +1, `loads.rs` +37, `model.rs` +33) | 1 | unchanged default output |
| B1w | a4 | this work changes no source: `git diff 5bc1acaa --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/sa_shell_pressure_curvature.mutation.patch` | as stated | rule 3 | as stated | 1 | unchanged default output |
| B2 | a4 | the bit records and the existing tests of the code unedited: `cargo test -p rcfd-fem --release --lib`, and `--test` each of `sa_shell_pressure_bits`, `sa_shell3_bits`, `sa_shell_pressure_sphere`, `sa_shell_pressure_angle`, `sa_shell_pressure_curvature_torus` | pass | ADR 0567 B2 (narrowed, see below); tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B3 | a4 | `cargo test -p rcfd-api --release --test baseline_hashes`; `cargo test -p rcfd-cli --release --test docs_site` | pass | ADR 0567 B3; rule 3 | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case (the references are closed forms).

B2 of ADR 0567 ran every test binary of `rcfd-fem`. Rule 7 (version 5) forbids an agent the whole of a crate's integration
tests; the lead's push script and the full run make that. B2 here is therefore the crate's `--lib` tests and the five named
test files that exercise this load and the defaults beside it (the two bit records ADR 0567 B2 names, the two earlier shell
pressure files, and F-656's file, which calls the same default path). This is fixed now, before any run; it is not an
amendment of a run.

Beside these, by rule 7: `cargo fmt -p rcfd-fem --check` (or, on os error 206, `rustfmt --check` on the crate's files) and
`cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` (the crate whose `tests/` gets the patch file; no source of
it changes), `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py
--check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls: NC1 to NC3 (the default and the angle-weighted loads miss the limits, so A1 to A3 test the new load) and RF1 (the
refusal branches are reached).

The mutations are ADR 0567's seven, at the same sites, written now against the source on main
(`crates/rcfd-fem/src/shell3_curvature.rs` unless stated):

| Id | Mutation | Must be caught by (ADR 0567 Addendum 1) |
|---|---|---|
| MU1 | `assemble`, line 376: `let removed = sub(nu, scale(m, dot(nu, m)));` -> `let removed = nu;` (the boundary term removed whole) | U1 (A1 to A3, X1 to X4, L1, L2) |
| MU2 | the same line -> `let removed = [0.0; 3];` (the raw `G_i`) | U1 (A3, X2, L2) |
| MU3 | `estimates`, line 254: `let rings = 2usize.max(4usize.saturating_sub(topo.distance[i]));` -> `let rings = 2usize;` | U4 (RF1: the octant n = 8 refused); U1 aborts at its first load |
| MU4 | `estimates`, line 324: `kappa = (gn * gn * trace - dot(grad, hg)) / (2.0 * gn * gn * gn)` -> `kappa = trace / (2.0 * gn)` | U1 (A1 to A3, X1 to X4, L1, L2, K1), U3 |
| MU5 | `estimates`, line 304: the row's `q * q` -> `0.0` (the quadric without its `q^2` term) | U4 (RF1); U1 aborts at its first load |
| MU6 (committed, rule 16) | `assemble`, line 374: `let m = add(est[a].normal, est[b].normal);` -> `let m = est[a].normal;` | U1 (X1, X3, X4, L1) |
| MU7 | `crates/rcfd-fem/src/loads.rs`, line 159: the call `add_shell_pressure_curvature(...)` -> the angle-weighted path, `add_shell_pressure(&mut f, &dofs, mesh, e, *pressure, true)?` for each element of the set | U1 (A1, A2, X1 to X4, L1, L2), U4 (RF1) |

A mutation is caught when at least one of the four tests of the run fails under it. MU6 is committed as
`crates/rcfd-fem/tests/sa_shell_pressure_curvature.mutation.patch` (made with `git diff` on a scratch copy), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_shell_pressure_curvature
curvature_pressure_sphere_and_cylinder`. It is the subtlest of the seven (ADR 0567 measured `1.2e-2` at n = 16, inside the
acceptance's 2 %, caught only by the exactness rows), so it is the one worth watching at every push.

Each mutation is applied by a script to its own `git archive` copy of the branch head (after the patch commit) in the
scratch folder, each copy with its own target directory (MU6's copy: the committed patch applied by `git apply` and its
first line's command run in the copy, so its target is the copy's `target/mutation`), and the test file run once per
mutation with `--no-fail-fast -- --test-threads=1 --nocapture`. Separately, every committed `crates/*/tests/*.mutation.patch`
is checked to still apply to the branch head (`git apply --check`), as the lead asked.

## Size

Size (agent): done; 0; 0; 0; 120000

(Expected done: the library path and the test file are those of ADR 0567's run, which met every row with S1 measured as
amendment 1 fixed it; no amendment is expected. No further registration. No heavy run: the test file ran in 0.46 s in ADR
0567; the seven mutation builds are ordinary release builds of `rcfd-fem`. No question for the maintainer expected. Bytes to
read: the brief's 49586 plus the test file and the module (about 57000), ADR 0855 and the tolerance table.)

## Decision rule

- **done** for F-633: every row A1 to B3 holds in its registered run, with no amendment of this registration; the defaults
  are bit-identical (B1, B1w, B2, B3); and each of MU1 to MU7 is caught.
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause; by rule 2 a missed check would be
  held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met
  only after an amendment, a row not run, or a mutation not caught.
- **todo**: U1 could not be built or run.

## What is not covered

- What ADR 0567 lists as limits L1 to L5: irregular cylinder triangulations, non-quadric surfaces (F-656, ADR 0579), flat
  and zero-mean-curvature nodes (refused), Shell4 sets, follower loads, creases and shell junctions.
- F-656's opt-in `CurvatureBoundary::Jet`: not F-633's; its own file is run in B2 only as a record that it still passes.
- The whole `rcfd-fem` integration suite (ADR 0567 B2 as written): left to the lead's push and full run (rule 7).

## Open questions for the maintainer

None expected. No question of scope: what ADR 0567 lists as not covered went to F-656 (ADR 0579).

## Addendum 1: results (2026-11-29)

Commits: the registration 6266341f (alone); the committed mutation MU6, 8a163de0 (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered run, made once, at 8a163de0:
`cargo test -p rcfd-fem --release --test sa_shell_pressure_curvature -- --test-threads=1 --nocapture` (log
`f633-shell3-pressure-unamended-scratch/run1.log`): 4 passed, 0 failed, 1 ignored (ADR 0567's S1 run-1 record, not run),
0.54 s. Every number below is the one that run printed; each equals ADR 0567's Addendum 1 to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 | `<= 2e-2` | octant n = 16: `2.9754e-14` | yes |
| A2 | `<= 2e-2` | octant n = 32: `7.7605e-14` | yes |
| A3 | `<= 1e-2` | cylinder O1: `2.0332e-10` (`u_r / ref` in `0.999999999820 .. 1.000000000203`) | yes |
| X1 | `<= 1e-8` each | `2.9754e-14`, `7.7605e-14`, `1.2257e-13` (n = 16, 32, 64) | yes |
| X2 | `<= 1e-7` each | other diagonal `1.1322e-10`, checkerboard `1.3754e-10`, warped `3.8529e-11`, 16 x 8 `8.7934e-12` | yes |
| X3 | `<= 1e-7` each | t = 0.001: `5.8842e-14` (n = 16), `1.4277e-13` (n = 32) | yes |
| X4 | `<= 1e-8` | structured n = 16: `2.7867e-14` | yes |
| L1 | `<= 1e-10` | `6.9426e-15` | yes |
| L2 | `<= 1e-10` | `6.8458e-14` | yes |
| K1 | `<= 1e-10` each | octant `1.4011e-13`, `2.7478e-15`; cylinder `3.6038e-13`, `5.9073e-15` | yes |
| K2 | exact | `(361, 104, 96)`, `(377, 88, 96)` | yes |
| T1 | `<= 3e-3`; `<= 2e-1`; `>= 1.5` | `1.2572e-3`; `1.3573e-1`; `1.5456` | yes |
| T2 | `<= 2e-2`; `<= 2e-1` | `1.0810e-2`; `1.3742e-1` | yes |
| S1 | exact | `true` (459 non-zero entries of 918) | yes |
| NC1 | `> 2e-2` each | default `7.8775e-1` (n = 16), `2.2612e-1` (n = 32) | yes |
| NC2 | `> 2e-2` | angle-weighted n = 32 `1.4014e-1` | yes |
| NC3 | `> 1e-2` | default O1 `9.7210e-2` | yes |
| RF1 | each as stated | Shell4 `"shell pressure"`, flat plate `"curvature"`, reversed triangle `"orientation"`, unknown set `UnknownSet`, NaN `"pressure"`; the octant n = 8 taken and built | yes |
| B1 | as stated | `git diff b29c1383 ae9a86a6 -- crates/*/src` (the shell expands the glob): `lib.rs` +1, `loads.rs` +37, `model.rs` +33, `shell3_curvature.rs` +355 (new); 426 insertions, 0 lines removed | yes |
| B1w | as stated | `git diff 5bc1acaa --stat -- crates`: the patch file only (14 lines) | yes |
| B2 | pass | `rcfd-fem --lib` 17 passed, 1 ignored (its own); `sa_shell3_bits` 1, `sa_shell_pressure_angle` 3, `sa_shell_pressure_bits` 1, `sa_shell_pressure_curvature_torus` 5, `sa_shell_pressure_sphere` 1 passed (1 ignored, its own) | yes |
| B3 | pass | `baseline_hashes`: 3 passed, 1 ignored (its own, unchanged); `docs_site`: run once after this addendum, its result in the report | yes (baseline_hashes); docs_site in the report |

`cargo fmt -p rcfd-fem --check` stopped with os error 206 (the command line is too long on this machine). In its place,
`python scripts/fmt_check.py rcfd-fem` (`rustfmt --check` on the 384 target files in 10 batches, the workspace edition)
gave exit 0 and no diff. `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`: clean (exit 0). All 77 committed
`crates/*/tests/*.mutation.patch` files apply to 8a163de0 (`git apply --check`).

**Mutations** (a `git archive` copy of 8a163de0 each, its own target, one `Compiling rcfd-fem` per build in each log;
`run_mutations.sh`, `mut_MU*.log`, `mut_summary.log` in the scratch folder; each run once with `--no-fail-fast`; the applied
line of each is in its log):

| Id | Caught by |
| --- | --- |
| MU1 boundary term removed whole | U1: A1 `1.68`, A2 `0.69`, A3 `33.6`, X1 to X4, L1 `4.0e-2`, L2 `0.50` |
| MU2 raw `G_i` | U1: A3 and X2 `0.300` (the cylinder `0.7` everywhere), L2 `32.0` |
| MU3 two rings everywhere | U1, U2, U3 (every load and estimate refused: the `unwrap`s at lines 259, 582, 637 panic) and U4 (RF1: the octant n = 8 load not built) |
| MU4 curvature without the gradient term | U1: A1 to A3, X1 to X4, L1, L2, K1 (`0.50`, `1.0`); U3: T1, T2 |
| MU5 quadric without `q^2` | as MU3: U1, U2, U3 panic at their first fit, U4 (RF1) |
| MU6 `m_e = n_a` (committed) | U1, by the committed patch's own command (`--target-dir target/mutation` in its copy, exit 101) and by the whole file: X1 `1.22e-2`, `1.20e-3`, `2.26e-4`; X3, X4, L1 `1.18e-3`. A1 and A2 are met under it (`1.22e-2` inside 2 %), as ADR 0567 recorded |
| MU7 angle-weighted path | U1: A1 `0.556`, A2 `0.140`, X1 to X4, L1, L2; U4: RF1 (the flat plate and the reversed triangle no longer refused) |

**Deviations.** (1) `cargo fmt -p rcfd-fem --check` could not run (os error 206); `scripts/fmt_check.py` (rustfmt on the
files) stands in for it, as the lead allows. (2) B1: my first invocation of B1 was not the registered text. I quoted the
pathspec (`-- 'crates/*/src'`), which stops the shell from expanding the glob; git then matched no file and printed nothing.
I then ran the registered text verbatim, once, and the table gives that output. Between the two I ran, as a diagnosis, the
same diff with the pathspec `crates` (the four source files and the test file, no line removed) and with
`'crates/*/src/*'` (the four source files). These commits are fixed history, so the outcome could not depend on when it
was run. I name it here so that the lead can judge it; under rule 2 I do not count it as a second registered run. No
other deviation: no amendment, no limit changed, no test edited, ignored or run again.

What was not run: the ignored record `s1_negated_load_bits_known_miss` (rule 2, as registered); the whole `rcfd-fem`
integration suite (rule 7, as registered under B2).

Size (actual): done; 0; 0; 0; 130000

**Decision by the registered rule: done.** Every row A1 to B3 holds in the one registered run, with no amendment of this
registration. The defaults are bit-identical (B1, B1w, B2, B3), and each of MU1 to MU7 is caught. The decision assumes
docs_site passes on the handed-back tree, as the report states. F-633's acceptance is met clause by clause. The opt-in
`Load::shell_pressure_curvature` on the unstructured octant of ADR 0550 (t = 0.01) gives the radial displacement within
`2.98e-14` (n = 16) and `7.76e-14` (n = 32) of `p R^2 (1 - nu)/(2 E t)` at every node (limit 2 %). The one-diagonal
cylinder O1 is within `2.03e-10` (limit 1 %), and the defaults are bit-identical. S1, with the measure fixed before the
run, holds in its first run under this registration.

### Open questions for the maintainer

None of scope: what ADR 0567 lists as not covered is F-656's (ADR 0579). Deviation (2) above is for the lead to judge.
The options are (a) done as proposed: B1's registered text was run once and holds, and the first invocation was not that
text; (b) partial, with a further registration under F-633 (rule 13) that runs only B1. I recommend (a), because the
quoted invocation printed nothing and so measured nothing, and the outcome of a diff of fixed commits does not depend on
when it is run.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0856, 2026-11-29, done: ADR 0567's checks run again on main as registered, with no amendment and no change of library or test (S1 measured as ADR 0567 amendment 1 fixed it, named before the run); the opt-in curvature Shell3 pressure gives the radial displacement of the unstructured sphere octant within 2.98e-14 (n = 16) and 7.76e-14 (n = 32) of p R^2 (1 - nu)/(2 E t) at every node (limit 2 %), the one-diagonal cylinder O1 within 2.03e-10 (limit 1 %), S1 exact, the defaults bit-identical (additions only, bit records, baseline_hashes pass), seven of seven mutations caught (MU6 committed as a patch).

## Answers of the maintainer (2026-11-29), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

1. Deviation 2 (B1 first run with a quoted pathspec that matched no file): option (a), done. The diff is of fixed commits, so
   its result cannot depend on when it ran, and the registered text was run once.

Merged at 01368a49 and pushed at 346c9280 with ADRs 0857 and 0858 as one joint push.
