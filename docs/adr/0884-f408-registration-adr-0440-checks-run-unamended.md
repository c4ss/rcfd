# ADR 0884: F-408 registration: ADR 0440's checks of the advanced-tier scaffold, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-408 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are ADR 0440's Addendum 1 numbers, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f408-advanced-scaffold-unamended.md` ([the brief](briefs/f408-advanced-scaffold-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f408-advanced-scaffold-unamended`, at the brief's commit 0c7b2152 (equal to `origin/main` when this was written). Scratch
folder `E:/projects/cfd/w49i-work/f408-advanced-scaffold-unamended-scratch`. This is a further registration of roadmap item
F-408; its parent is [ADR 0440](0440-f408-registration-advanced-tier-scaffold.md), whose checks it runs again. The file
name follows rule 1 and the form of [ADR 0880](0880-f557-registration-adr-0486-checks-run-unamended.md) and
[ADR 0877](0877-f622-registration-adr-0557-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-408 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The modules, material variants, point context, state layout, element kind, layup property, section-stiffness hook and the two driver extension points of ADR 0310 section 2 exist; every test of the basic and intermediate tiers (the sb_ and si_ files) compiles and passes unedited, and a registered set of models (patch test, cantilever, bar modes, the elastica of F-397, the free vibration of F-398, a Shell4 plate) gives displacements, stresses, frequencies and histories with the same bits as before the change; with an empty contribution list and no step hook the Newton driver takes the same iterations with the same residuals bit for bit; the default point context (no temperature, no time increment, global axes) reproduces the isotropic stress and tangent bit for bit; each new material variant, the element kind Shell3 and the layup property are refused by every solve with an error naming the variant and the set, never ignored; the complex type satisfies (a b) conj(b) = a |b|^2 and a/a = 1 within 1e-15 on a registered sample and prints and parses losslessly; the baseline hashes are unchanged.

Its gap: "Checks D6 and R2 to R4 were met only after set-up amendments made after their runs. Mutation MU4 was caught by B7
but not by H1."

The lead's decision of 2026-11-29 (in the brief): ADR 0440's checks are run again on main, with D6 and R2 to R4 as the
amendments corrected them registered from the start, and MU4 with B7 as its registered catcher and no amendment, on the
maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Scope ADR 0440 names as not
covered is not this work's.

ADR 0440's clauses c1 to c18 are kept as it numbered them (its section "What F-408 asks").

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0440 in full (clauses, findings, D1 to D9, the checks,
controls and mutations MU1 to MU14, the decision rule, amendments 1 to 3, Addendum 1 and its remaining questions); ADR 0880
in full and ADR 0877's mutation section, for the form. The test files on main: `crates/rcfd-fem/tests/sa_scaffold.rs`
(3751 lines; the helpers, every test head and ignore line, and in full the tests named below and the records
`d5_to_d8_contributions`, `r1_to_r4_n3_refusals`, `d6b_off_pattern_contribution`, `r2b_to_r4b_refusals` and its two
successors), the outline, `MAIN` table and two tests of `crates/rcfd-fem/tests/sa_scaffold_bits.rs` (558 lines, unchanged
since 144c2d4a), and the test heads and assertions of `crates/rcfd-linalg/tests/sa_complex.rs` (136 lines, last changed by
df7a6ad9). The mutation sites on main (lines of 0c7b2152): `crates/rcfd-fem/src/model.rs` `check_elements` (lines 1408
to 1480: the layup test at 1428 to 1437, the material loop's pending test at 1468 to 1475), `Material::pending` (441 to
451); `crates/rcfd-fem/src/mesh.rs` `ElementKind::pending` (117 to 125); the `PENDING` and `FOLLOW_UP` constants of
`shell3.rs`, `laminate.rs` and the six `mat_*.rs` modules (every `PENDING` is `None`); `crates/rcfd-fem/src/shell.rs`
`homogeneous_section` (458 to 470, bending at 464) and `add_coupling` (484 to 503); `crates/rcfd-fem/src/nonlinear.rs`
`contribute_with` (1686 to 1726, `add_triplets` at 1722), the attempt's contribution block (1961 to 1972), the step loop of
`solve_with` (2975 to 3062: the hook's value at 2998, `failed` at 3035, the halving at 3060) and the reactions (3065 to
3075); `crates/rcfd-fem/src/material.rs` `PointContext::with_axes` (127 to 131); `crates/rcfd-fem/src/mat_visco.rs`
`state_size` (40 to 46); `crates/rcfd-linalg/src/complex.rs` `conj` (46 to 51) and `Display` (165 to 171). `verify_patch`
of `scripts/push_main.py`; the classes of [the tolerance table](../process/tolerances.md); the list of committed
`*.mutation.patch` files (none for `sa_scaffold.rs` or `sa_scaffold_bits.rs`); the roadmap entry of F-408 (by a script);
the list of `sb_` and `si_` test files at d3d05478 (`git ls-tree`: 84 files, 62 in `rcfd-fem`, 16 in `rcfd-post`, 5 in
`rcfd-linalg`, 1 in `rcfd-io`, all present on main) and `git diff d3d05478 HEAD` of them (no file removed; five changed,
each by added lines only: `si_beam.rs`, `si_beam_loads.rs`, `si_scaffold.rs`, `si_shell.rs`, `si_shell_transformation.rs`).

No arithmetic was done for this registration beyond the margins of the check table.

## What main holds of ADR 0440's checks

The packages that ADR 0440's stubs named have all landed (every `PENDING` is `None`), and each landing retired the rows of
`sa_scaffold.rs` it changed by the records-and-copies pattern of ADR 0291 (the maintainer's standing decision named in
each ignore line): the old test kept as an ignored record, a copy stating the landed behaviour. On main:

- **D1 to D4**: `d1_to_d4_driver_without_extensions_and_step_control` (line 203), not ignored, as registered.
- **D5, D7, D8, N2**: only in the ignored record `d5_to_d8_contributions` (line 375), whose D6 rows are ADR 0440's
  defective set-up (equations 3 and 35 are on the pattern). No copy of D5, D7, D8 or N2 exists. They are run here from
  that record, by name with `--ignored` (rule 2 keeps a record unedited; it does not forbid running it): its rows print one
  by one, so D5, D7, D8 and N2 are read from it, and its D6 set-up row is expected to print `MISSED`, as in ADR 0440's run,
  which makes the record's single assertion fail with exactly `missed: ["D6 the pair is off the pattern"]`. That outcome is
  registered as the expected one; it is not a miss of this registration. No new test is written: the brief allows one only
  for a clause without a test on main, and c9 has its tests there.
- **D6** as amendment 3 corrected it: `d6c_off_pattern_contribution` (line 1628), registered from the start.
- **M1 to M4**: `m1_to_m4_after_f425` (line 3367), the copy after the six variants landed: M1 `name()` and `pending()`
  (all `None`), M2 the 21 refused data, M3 the state sizes (viscoelastic with three terms 24 by ADR 0485 D1, creep 7, J2 13,
  the others 0) and the layouts of C and P-Tet10, M4 the constitutive call of each landed variant.
- **P1, P2**: `p1_p2_point_context` (line 776), as registered.
- **K1**: `k1_shell3_kind_after_f419` (line 887), the copy with `pending()` `None`.
- **R1 and N3**: only in the record `r1_to_r4_n3_refusals` (line 1000). The six variants have landed, so R1's refusals no
  longer hold by design; N3 was the control of R1 to R3. Neither is run (open question 1).
- **R2 to R4** as amendment 2 corrected them (the Shell3 model without a load): the copy
  `r2b_to_r4b_refusals_after_f428` (line 3219), registered from the start: R2c the unloaded Shell3 plate through E1 to E6,
  E9, E10 (E6 refused as `NotYetSupported { "element kind", "Shell3", "block 0", shell3::FOLLOW_UP }`, every other entry
  not refused as not yet supported); R3c the plate with `Layup` (E5 refused naming `laminate::FOLLOW_UP`, every other entry
  with the outcome of its `Shell { 0.01 }` twin); R4c `section_of(Layup)` equal to `laminate::section_stiffness`, both
  `Ok`.
- **H1 to H3**: `h1_to_h3_section_hook` (line 1096), as registered.
- **X1**: the copy `x1_modules_and_pending_after_f415_f420_f422_f416_f417_f432_f423_f424_f410_f411_f428_f427_f425_f429`
  (line 3710): the 31 modules compile and the 27 `PENDING` are `None`.
- **B1 to B8, N1**: `sa_scaffold_bits.rs`, unchanged since ADR 0440 (`MAIN` the 57 digests of d3d05478).
- **Z1 to Z3, N4**: `sa_complex.rs`, unchanged since ADR 0440's addendum.
- The unregistered `extra_contribution_called_once_per_iterate` (line 1360) runs with the file and is reported, outside
  the rule.

## Design

No design of its own. The design is ADR 0440 D1 to D9; the code is the library on main and the test files on main, none
changed. The only file added under `crates/` is the committed mutation patch.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

1. T-S: `cargo test -p rcfd-fem --release --test sa_scaffold -- --test-threads=1 --nocapture` (the nine tests that are not
   ignored).
2. T-R: `cargo test -p rcfd-fem --release --test sa_scaffold d5_to_d8_contributions -- --exact --ignored --nocapture`.
3. T-B: `cargo test -p rcfd-fem --release --test sa_scaffold_bits -- --nocapture`.
4. T-Z: `cargo test -p rcfd-linalg --release --test sa_complex -- --nocapture`.
5. T-1 (S1): for each of `rcfd-fem`, `rcfd-io`, `rcfd-linalg`, `rcfd-post`, `cargo test -p <crate> --release
   --no-fail-fast` with one `--test <stem>` for each of its `sb_` and `si_` files at d3d05478 (the 84 files; the list is
   `git ls-tree -r --name-only d3d05478 -- crates` filtered by `tests/s[bi]_*.rs`), in the background. These are the
   files the clause names ("the sb_ and si_ files" when F-408 was registered); rule 7 allows named test files, and this is
   not a crate's whole integration suite. Ignored records in them are not run.
6. T-2 (S2): `cargo check --workspace --all-targets`, in the background.
7. G1: `cargo test -p rcfd-api --release --test baseline_hashes`; L: `cargo test -p rcfd-fem --release --lib`.

Every limit is ADR 0440's, unchanged; estimates are ADR 0440's measured numbers (Addendum 1); margins are limit over
estimate, 1 for exact rows. The line is that of the call that records the row.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B1 to B8 | c11, c12, c13 | the 57 digests of P, C, B, K, E, H, F1, F2, S, Q against `MAIN` (T-B, `b1_to_b8_registered_models_have_the_bits_of_main`, asserted at line 543) | all equal | the acceptance ("the same bits"); ADR 0440 B1 to B8; tolerance table, "Bit-identity of default output" | 57 equal | 1 | unchanged default output |
| D1 | c12 | `solve_with` with the default extensions against `solve`, E and H (T-S, lines 210, 216) | bits equal | the acceptance; ADR 0440 D1 | equal | 1 | unchanged default output |
| D2 | c9 | identity hook against `solve`; `converged` and `failed` counts (lines 253, 261) | bits equal, counts equal | ADR 0440 D2 | equal; 2 of 2, 1 of 1 | 1 | code verification |
| D3 | c9 | hook capped at `committed + 0.5` against two load steps (line 308) | bits equal | ADR 0440 D3 | equal | 1 | code verification |
| D4 | c9 | hooks returning `committed` and `target + 0.25` refused with key "step control" (line 339) | as stated | ADR 0440 D4 | as stated | 1 | code verification |
| D5 | c9 | the copy contribution against E doubled: `u`, reactions, residuals, energies (T-R, line 401) | bits equal | ADR 0440 D5 | equal | 1 | code verification |
| D6c | c9 | zeros at an off-pattern pair: set-up (T-S, line 1648), then `max abs(u - u_ref) / max abs(u_ref)` (line 1668) | pair off the pattern; `<= 1e-10` | ADR 0440 D6, amendment 3 | pair (6, 10); `1.39e-16` | 7.2e5 | code verification |
| D7 | c9 | a failing contribution: `Err(Solver)` naming it (T-R, line 493) | as stated | ADR 0440 D7 | as stated | 1 | code verification |
| D8 | c9 | `add_triplets` on the 3 x 3 example (T-R, line 508) | exact | ADR 0440 D8 | exact | 1 | code verification |
| M1 | c3 | the six variants' `name()` and `pending()` and the isotropic one's (T-S, lines 3383, 3389) | as stated (all `pending()` `None` on main) | ADR 0440 M1, its copy after ADR 0541 | as stated | 1 | code verification |
| M2 | c3 | the 21 refused data (line 3475) | each refused | ADR 0440 M2 | 21 of 21 | 1 | code verification |
| M3 | c5 | state sizes 0, 0, 0, 24, 7, 13, 0 and 0 for the isotropic (line 3492); layouts of C (8 points) and P-Tet10 (4), 0 values, `empty_states()` equal `initial_states` (line 3512) | as stated | ADR 0440 M3 (viscoelastic size by ADR 0485 D1) | as stated | 1 | code verification |
| M4 | c3, c15 | each landed variant's constitutive call as its package states (lines 3540 to 3647; line 3522 iterates over no pending variant) | as stated | ADR 0440 M4, its copy after ADR 0541 | as stated | 1 | code verification |
| P1 | c4, c13 | default context all `None`; the isotropic stress and tangent at 64 strains with a full context bit-equal to the default's and to `isotropic_elasticity` (lines 780, 805) | as stated | the acceptance ("bit for bit"); ADR 0440 P1 | bit-equal | 1 | unchanged default output |
| P2 | c4 | five refused contexts (line 832) | each refused | ADR 0440 P2 | 5 of 5 | 1 | code verification |
| K1 | c6 | Shell3 data with `pending()` `None`, the placeholder refusing naming Shell3, the mesh with Shell and Layup set and Solid refused (lines 891, 910, 924) | as stated | ADR 0440 K1, its copy after ADR 0454 | as stated | 1 | code verification |
| R2c | c14, c15 | the unloaded Shell3 plate through E1 to E6, E9, E10 (line 3231) | E6 refused naming Shell3, block 0 and `shell3::FOLLOW_UP`; the others not refused as not yet supported | ADR 0440 R2, amendment 2; its copy after ADR 0490 | 8 of 8 | 1 | code verification |
| R3c | c14, c15 | the plate with `Layup` through the same entries (line 3257) | E5 refused naming Layup and `laminate::FOLLOW_UP`; the others with the twin's outcome | ADR 0440 R3, amendment 2; its copy after ADR 0496 D10 | 8 of 8 | 1 | code verification |
| R4c | c8, c15 | `section_of(Layup)` equal to `laminate::section_stiffness`, both `Ok` (line 3266) | as stated | ADR 0440 R4, amendment 2; its copy after ADR 0496 | as stated | 1 | code verification |
| H1 | c8 | `section_of(Shell)` equal to `homogeneous_section`; `element_stiffness_section` bit-equal to `element_stiffness` on two facets (lines 1102, 1113) | equal, bits equal | ADR 0440 H1 | equal | 1 | code verification |
| H2 | c8 | the coupling path against `area eps kappa B_00` and `B_10` (line 1145) | relative `<= 1e-12` | ADR 0440 H2 | `4.4e-16`, `6.7e-16` | 1500 | code verification |
| H3 | c8 | matrix shear `ds I` against isotropic shear (line 1171) | `<= 1e-14` (measure of amendment 1) | ADR 0440 H3, amendment 1 | `6.0e-17` | 170 | code verification |
| X1 | c2 | the 31 modules compile; the 27 `PENDING` are `None` (line 3747) | 27 of 27 | ADR 0440 X1, its copy after ADR 0547 | 27 of 27 | 1 | code verification |
| Z1 | c16 | `max abs((a b) conj(b) - a abs(b)^2) / (abs(a) abs(b)^2)` and `max abs(a / a - 1)` on the sample (T-Z, lines 76, 77) | each `<= 1e-15` | the acceptance ("within 1e-15") | `3.4e-16`, `5.9e-17` | 2.9 | code verification |
| Z2 | c17 | print then parse of the sample and the 100 pairs: bits equal; NaN parses to NaN (lines 113, 114) | 100 % | the acceptance ("losslessly") | 598 of 598 | 1 | code verification |
| Z3 | c16 | `I I = -1`, `exp_i(pi/2)` within `1e-16` of `I`, `dot_unconj`, `norm2` (lines 123 to 134) | as stated | ADR 0440 Z3 | as stated | 1 | code verification |
| S1 | c10 | T-1: the non-ignored tests of the 84 files of d3d05478; `git diff 0c7b2152 -- 'crates/*/tests/s[bi]_*'` empty at the end | 0 failed; no file edited by this work | the acceptance ("compiles and passes unedited"); ADR 0440 S1 | 0 failed | 1 | unchanged default output |
| S2 | c10 | T-2: `cargo check --workspace --all-targets` | no error | ADR 0440 S2 | no error | 1 | unchanged default output |
| G1 | c18 | `baseline_hashes` passes; the file unchanged | passes | the acceptance; rule 3 | 3 passed | 1 | unchanged default output |
| L | c10 | `cargo test -p rcfd-fem --release --lib` | passes | rule 7 | passes | 1 | unchanged default output |
| B9 | c11 | `git diff 0c7b2152 --stat -- crates` at the end lists only `crates/rcfd-fem/tests/sa_scaffold_bits.mutation.patch` | as stated | rule 3 (no library or test line changes) | as stated | 1 | unchanged default output |

Clause c1 is this document. No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site`, `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py
--check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls, ADR 0440's, with its expectations:

| Id | Check (test, line) | Expected | Estimate |
|---|---|---|---|
| N1 | one ulp in one displacement entry of the Hex8 patch changes the digest (T-B, `n1_digest_sees_one_ulp`, line 557) | differs | differs |
| N2 | D5's displacement against `solve` with E = `next_up(4e11)` (T-R, line 413) | some entry differs | differs |
| N4 | Z1's measure with `(a b) b` (T-Z, line 78) | `> 1e-3` | `2.0` |

N3 is not run (with R1, open question 1). The record T-R's D6 rows (lines 465, 466) are ADR 0440's defective set-up and
outside every rule; expected: the measure printed, the set-up row `MISSED`.

The mutations are ADR 0440's MU1 to MU14, written now against main (lines of 0c7b2152), each by exact text replacement of a
single occurrence. The catching rows are ADR 0440's, with MU4's catcher B7 as the brief fixes it:

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| MU1 | `model.rs` lines 1468 to 1475: the material loop's `pending()` refusal skipped | none on main (declared equivalent, below) |
| MU2 | `model.rs` lines 1428 to 1437: the layup test skipped | none on main (declared equivalent, below) |
| MU3 | `shell3.rs` line 34: `PENDING = None` | not constructible: line 34 reads so on main |
| MU4 (committed, rule 16) | `shell.rs` line 464: bending `t * t * t / 12.0` becomes `t * (t * t / 12.0)` | B7 |
| MU5 | `nonlinear.rs` line 3066: the contributions left out of the reactions | D5 |
| MU6 | `nonlinear.rs` line 1722: the contributions' tangent triplets dropped | D5 |
| MU7 | `nonlinear.rs` line 2998: the hook's value ignored (the driver keeps `proposed`) | D3 |
| MU8 | `nonlinear.rs` line 3035: `StepControl::failed` never called | D2 |
| MU9 | `complex.rs` lines 167, 169: `Display` with `{:.15e}` | Z2 |
| MU10 | `complex.rs` line 49: `conj` returns `self` | Z1 |
| MU11 | `material.rs` line 128: `with_axes` without the orthonormality test | P2 |
| MU12 | `mat_visco.rs` line 44: `state_size` returns 6 | M3 |
| MU13 | `nonlinear.rs` line 3060: the halving `dl *= 0.5` becomes `dl *= 0.25` | B5 |
| MU14 | `shell.rs` line 497: the coupling term added once (no transpose term) | H2 |

**MU1 to MU3 are declared equivalent on main now, before any run.** Every `PENDING` constant of `rcfd-fem` and
`rcfd-linalg` is `None` on main, so `Material::pending()` is `None` for every variant (`model.rs` lines 441 to 451) and
`laminate::PENDING` is `None`: the tests MU1 and MU2 remove are never true, and the mutants execute the same operations as
main on every model. MU3's replacement text is the text of main. The refusals these mutations guarded were retired by the
landing packages (records and copies); the refusals that remain (E6 for Shell3, E5 for the layup, by `FOLLOW_UP`) are
other code, not ADR 0440's mutations. MU1 and MU2 are run once each as records (expected: not caught); MU3 is reported as
not constructible. They are outside the decision rule (open question 1). They are not replaced by new mutations, which
would go beyond "ADR 0440's mutations run again".

MU4 is committed as `crates/rcfd-fem/tests/sa_scaffold_bits.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_scaffold_bits
b1_to_b8_registered_models_have_the_bits_of_main` (the test of B7, which must fail under it: the S digests then differ).

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next, all built in the copy's `target/mutation` (separate
from the worktree's target, so no mutant binary meets an unpatched run). For each `rcfd-fem` mutation, once each:
`cargo test -p rcfd-fem --release --target-dir target/mutation --no-fail-fast --test sa_scaffold --test sa_scaffold_bits --
--test-threads=1 --nocapture`, then the record `cargo test -p rcfd-fem --release --target-dir target/mutation --test
sa_scaffold d5_to_d8_contributions -- --exact --ignored --nocapture`; for MU9 and MU10, `cargo test -p rcfd-linalg
--release --target-dir target/mutation --test sa_complex -- --nocapture`. The rows that print `MISSED` or `DIFFERS`, the
failed assertions and the tests that fail are recorded. A mutation is caught if a row it must be caught by misses (a solve
that fails or panics inside a row's computation misses that row; for the record T-R, a row is caught if it prints `MISSED`
or the record stops inside that row's block). MU4 is applied in the copy by `git apply` of the committed patch, and its
first line's command is run there as well. A mutant that does not compile is not a run and is reported. Separately, every
committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 2; 2; 200000

(Expected done: the library and the test files are those on main, where every row of the copies has held at each merge
since its landing package, and D6c and R2c to R4c are registered from the start. Heavy runs: T-1 (84 test files) and T-2
(a workspace check), both in the background. Two questions for the maintainer, both readings of the acceptance on main.
Bytes to read: the reading list 66396, the test files about 100000, the sites and ADR 0880.)

## Decision rule

- **done** for F-408 (the brief's rule): every row of the check table holds in its single registered run with no
  amendment of this registration; the controls N1, N2, N4 as expected and T-R's outcome exactly the registered one; the
  defaults bit-identical (B1 to B8, D1, P1, S1, S2, G1, L, B9); and each of MU4 to MU14 caught by a row it must be caught
  by. MU1 to MU3 are outside the rule, as declared above; the reading is open question 1.
- **partial**: otherwise, a row missed (recorded as a miss with its number and cause, held by rule 2 with its limit intact
  through an amendment), a row met only after an amendment, a row not run, or a mutation of MU4 to MU14 not caught.
- **todo**: the scaffold's tests do not compile on main, or a bit of the earlier tiers changed (B1 to B8 differ).

If the maintainer answers open question 1 with (b), the verdict under that reading is partial; the addendum states both.

## Open questions for the maintainer

1. **c14 and c15, and MU1 to MU3, on main.** The six variants, Shell3 and the layup are no longer refused by every solve:
   their packages landed, and the records-and-copies pattern of ADR 0291 restated the refusals as the copies' rows (R2c,
   R3c, R4c, M4). R1 and N3 hold only in an ignored record, and MU1 to MU3 act on nothing. Options: (a) read c14 and c15 on
   main through the copies, R1 and N3 retired with the variants, MU1 to MU3 equivalent and outside the rule; (b) hold
   c14, c15 and MU1 to MU3 literally, which no run on main can meet, so F-408 stays partial for good; (c) a follow-up item
   that adds a test of the refusals that remain, with mutations of the `FOLLOW_UP` refusals. Recommendation: (a), as the
   repository already reads every landed scaffold row (the ignore lines cite the maintainer's standing decision); this
   registration is written to (a). Not taken by this agent, since it bears on the scope of the item (rule 6).
2. **c10 on main.** "Passes unedited" is read as: the 84 files of d3d05478 pass, and this work edits none. Five of them
   gained added lines from later items (records and copies), none lost or changed a line. Options: (a) as read; (b) every
   `sb_` and `si_` file on main (138 in the four crates, 54 added after F-408), which is not this item's; (c) the files
   unchanged since d3d05478 only. Recommendation: (a). Not taken by this agent, since it bears on the scope of the item
   (rule 6).

## What is not covered

- What ADR 0440 lists under "Limits (not covered)", and everything its stubs left to their packages.
- The ignored records of `sa_scaffold.rs` other than `d5_to_d8_contributions`, and those in the 84 files (rule 2).
- R1 and N3 (open question 1).

## Addendum 1: results (2026-11-30)

Commits: the registration 4efb1d6c (alone); the committed mutation MU4, e5b76a3f (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered runs, made once each, at
e5b76a3f: T-S, T-R, T-B, T-Z (log `f408-advanced-scaffold-unamended-scratch/run1.log`); T-1, T-2, G1, L (log `run2.log`).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| B1 to B8 | all equal | 57 of 57 digests equal to `MAIN` | yes |
| D1 | bits equal | E (5 increments) and H (2 increments): `u`, reactions, increments bit-equal | yes |
| D2 | bits equal, counts equal | bit-equal; `converged` 2 of 2, `failed` 1 of 1 | yes |
| D3 | bits equal | load factors [0.5, 1.0] and [0.5, 1.0], bit-equal | yes |
| D4 | as stated | both refused, key "step control" | yes |
| D5 | bits equal | iterations [4] and [4], bit-equal | yes |
| D6c | pair off the pattern; `<= 1e-10` | pair (6, 10) off the pattern; `1.3878e-16` | yes |
| D7 | as stated | `Solver` naming 'always fails' | yes |
| D8 | exact | exact | yes |
| M1 | as stated | the six variants with `pending()` `None`; the isotropic one | yes |
| M2 | each refused | 21 of 21 | yes |
| M3 | as stated | 0, 0, 0, 24, 7, 13, 0 and 0; C 80 elements of 8 points, P-Tet10 48 of 4, 0 values | yes |
| M4 | as stated | the six variants as their packages state | yes |
| P1 | as stated | default all `None`; 64 strains bit-equal | yes |
| P2 | each refused | 5 of 5 | yes |
| K1 | as stated | data, placeholder refusal naming Shell3, mesh | yes |
| R2c | as stated | 8 of 8 (E6 refused naming Shell3, block 0, `a follow-up of ADR 0454`) | yes |
| R3c | as stated | 8 of 8 (E5 refused naming Layup, `a follow-up of ADR 0496`; E6 refused naming Shell4, as the twin) | yes |
| R4c | as stated | both `Ok` and equal | yes |
| H1 | equal, bits equal | equal; both facets bit-equal | yes |
| H2 | `<= 1e-12` | `4.4409e-16`, `6.6613e-16` | yes |
| H3 | `<= 1e-14` | `6.0263e-17` | yes |
| X1 | 27 of 27 | 27 of 27 `None` | yes |
| Z1 | each `<= 1e-15` | `3.3634e-16`, `5.9200e-17` | yes |
| Z2 | 100 % | 598 of 598; NaN parses to a NaN | yes |
| Z3 | as stated | `I I = -1`, `abs(exp_i(pi/2) - I) = 6.12e-17`, the helpers exact | yes |
| S1 | 0 failed; no file edited | 84 suites: `rcfd-fem` 62 (363 passed, 87 ignored), `rcfd-io` 1 (4 passed), `rcfd-linalg` 5 (42 passed, 2 ignored), `rcfd-post` 16 (76 passed, 14 ignored); 0 failed; the `s[bi]_` diff against 0c7b2152 empty | yes |
| S2 | no error | `cargo check --workspace --all-targets` exit 0 | yes |
| G1 | passes | 3 passed, 1 ignored (its own); the file unchanged | yes |
| L | passes | `rcfd-fem --lib` 17 passed, 1 ignored (its own) | yes |
| B9 | as stated | `git diff 0c7b2152 --stat -- crates`: the patch file only (14 lines) | yes |

| Control | Expected | Measured | As expected |
| --- | --- | --- | --- |
| N1 | differs | `0xb63760e800d5386b` to `0xb63ca3c50967aefa` | yes |
| N2 | differs | some entry differs | yes |
| N4 | `> 1e-3` | `2.0` | yes |
| T-R D6 rows | measure printed, set-up `MISSED` | pair (3, 35) on the pattern, measure 0, set-up `MISSED`; the record failed with exactly `missed: ["D6 the pair is off the pattern"]` | yes |

T-S: 9 passed, 32 ignored; the unregistered `extra_contribution_called_once_per_iterate` passed.
`python scripts/fmt_check.py rcfd-fem`: 385 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: clean (exit 0). All 132 committed `*.mutation.patch` files apply to the branch head
(`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of e5b76a3f, `mutate.py` in the scratch folder, target `target/mutation` in the
copy, one compile of the mutated crate in each log `mut_*.log`, no mutant failed to compile; each run once; the copy's
`target/mutation` deleted afterwards):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| MU1 pending refusal of materials skipped (record) | none (equivalent) | none: T-S, T-B passed; T-R as without a mutation | as declared |
| MU2 layup test skipped (record) | none (equivalent) | none: the same | as declared |
| MU3 `shell3::PENDING = None` | not constructible | not run: the text of main | as declared |
| MU4 bending `t * (t * t / 12.0)` (committed) | B7 | B7: nine S digests differ (displacement, reactions, bending, shear, top, bottom, K S values, frequencies, modes); the patch's own command failed (exit 101); H1 not caught, as ADR 0440 found | yes |
| MU5 contributions out of the reactions | D5 | D5 `MISSED`; also the unregistered `extra_contribution_called_once_per_iterate` failed | yes |
| MU6 tangent triplets dropped | D5 | D5: the record stopped at line 390, the `unwrap` of D5's solve (the Newton solve failed) | yes |
| MU7 hook value ignored | D3 | D3 `MISSED` (load factors [1.0] against [0.5, 1.0]) | yes |
| MU8 `failed` never called | D2 | D2 callbacks `MISSED` (`failed` 0 of 1) | yes |
| MU9 `Display` with `{:.15e}` | Z2 | Z2: 382 of 598 lossless | yes |
| MU10 `conj` returns `self` | Z1 | Z1: `2.0` | yes |
| MU11 `with_axes` unchecked | P2 | P2: the scaled and the negated axes accepted | yes |
| MU12 `state_size` returns 6 | M3 | M3: viscoelastic 6 against 24; M4 viscoelastic too | yes |
| MU13 halving by 0.25 | B5 | B5: the six H digests differ | yes |
| MU14 coupling once | H2 | H2: `0.5`, `0.5` | yes |

**Deviations.** Three, none in a registered check, limit or test:

1. In launching T-S to T-Z, a second copy of `run1.sh` was started by mistake about a minute after the first, with its
   output sent to `/dev/null`. I ended its two shells (processes I had started) once the first run had finished; no cargo
   process was ended. Its only visible effect was a wait on cargo's package-cache lock during T-B. Whatever it ran was
   never read and no result of it is used; every number above is from `run1.log`. It is disclosed as a second invocation
   of T-S to T-Z.
2. The first two starts of T-1 to L did not run: a form feed in the generated script's target path made every cargo command
   stop at start-up (os error 123, `run2_failed_start.log`), and the corrected line left a fragment that the shell refused
   (`run2_failed_start2.log`). No crate was compiled and no test was run in either. The corrected script ran once
   (`run2.log`).
3. MU4 was registered with B7 as its only catcher, as the brief fixes it; that it survives H1 (a check of the wiring) is
   recorded, not counted.

What was not run: R1 and N3 (registered as not run, open question 1); the ignored records other than
`d5_to_d8_contributions` (rule 2). `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py
check` and `python scripts/process_report.py --check` are run after this addendum is committed, and their results are in
the report to the lead.

Size (actual): done; 0; 2; 2; 230000

**Decision by the registered rule: done.** Every row of the check table holds in its single registered run with no
amendment (D6c and R2c to R4c registered from the start); N1, N2, N4 and T-R's outcome as expected; the defaults
bit-identical (B1 to B8, D1, P1, S1, S2, G1, L, B9); each of MU4 to MU14 caught by a row it had to be caught by, MU4 by B7.
MU1 to MU3 are equivalent on main, as declared before the run, and outside the rule. The verdict rests on reading (a) of
open question 1; under (b) it is partial. The duplicate start of deviation 1 is disclosed for the lead to weigh.

### Open questions for the maintainer

Questions 1 and 2 of the registration stand as written there, with their recommendations (both (a)). Nothing new came up in
the runs.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0884, 2026-11-30, done: ADR 0440's checks run again on main as registered, with D6c and R2c to R4c from the start, no amendment and no change of library or test; the 57 bit digests of the earlier tiers equal those of d3d05478, the driver without extensions and the default point context are bit-identical, the off-pattern contribution is within 1.39e-16 (limit 1e-10), the complex identities within 3.4e-16 (limit 1e-15) and 598 of 598 print-parse pairs are lossless, the 84 sb_ and si_ files of d3d05478 pass and the baseline hashes pass; MU4 caught by B7, MU5 to MU14 by their checks, MU1 to MU3 equivalent on main because every package has landed (open question 1).

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

1. Q1: option (a). c14, c15 and MU1 to MU3 are read through their copies on main; MU1 to MU3 are equivalent.
2. Q2: the recommended reading kept: "passes unedited" is the 84 files of d3d05478.

Merged at a7b6c0c5.
