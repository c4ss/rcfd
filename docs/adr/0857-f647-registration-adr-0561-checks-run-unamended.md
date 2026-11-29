# ADR 0857: F-647 registration: ADR 0561's checks of shells on the rotating cyclic paths and the full rotor, run as registered with no amendment

Status: **REGISTERED 2026-11-29, written before any code of F-647 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0561's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f647-shell-rotating-cyclic-unamended.md` ([the brief](briefs/f647-shell-rotating-cyclic-unamended.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 5. Branch
`f647-shell-rotating-cyclic-unamended`, at the brief's commit 5bc1acaa (equal to `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f647-shell-rotating-cyclic-unamended-scratch`. This is a further registration
of roadmap item F-647; its parent is
[ADR 0561](0561-f647-registration-shells-on-the-rotating-cyclic-paths-and-the-full-rotor.md), whose checks it runs again.

## The item and the lead's decision

The acceptance of F-647 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. With CyclicOptions::shells, the rotating paths on a cyclic sector (Campbell, whirl, pre-stressed and spin-softened modes) take Shell4 and Shell3, and full_rotor with FullRotor::expand, expand_field and expand_load copy shell blocks and expand six components; a spinning ring of Shell4 and the same cut into Shell3 against one sector: frequencies of each harmonic at each speed within 1e-8, expanded modes M-orthonormal within 1e-8; models without shells keep their bits.

Its gap: "No unmet clause is recorded: every limit is met. Partial because CO1, W, SM and W0 were met only after post-run
amendment 2. Beam2 and shells without the option are still refused. Independent whirl reference is F-654."

The lead's decision of 2026-11-29 (in the brief): ADR 0561's checks are run again on main as written, with no amendment,
on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always), as ADR 0855 did for
F-683. In ADR 0561's run 1 the shell `to_global` symmetrised the skew Coriolis matrix to zero, so CO1 missed and W was met
vacuously; amendment 2 fixed the library (a `to_global_general` without symmetrising, commit 379f1e19, on main since) and
added W0 against that vacuity, and by ADR 0561's rule the item became partial. Here the corrected library is the library,
W0 is a check named before the run, and the run is made once with nothing amended. The scope ADR 0561 lists as not
covered (Beam2 and shells without the option, the independent whirl reference, F-654's) is not this work's.

## Clauses

ADR 0561's clauses a0 to a7, unchanged: **a0** every limit registered; **a1** with `CyclicOptions::shells` the rotating
paths on a cyclic sector take Shell4 and Shell3 (Campbell, whirl and the paths on the same Coriolis matrix, pre-stressed,
spin-softened, both); **a2** `full_rotor` copies shell blocks; **a3** `FullRotor::expand`, `expand_field` and
`expand_load` expand six components; **a4** a spinning ring of Shell4 against one sector, frequencies of each harmonic
at each speed within 1e-8; **a5** the same cut into Shell3; **a6** the expanded modes M-orthonormal within 1e-8; **a7**
models without shells keep their bits.

## What was read

AGENTS.md; the rules (version 5, in full); the brief (in full); ADR 0561 in full (the acceptance, a0 to a7, D1 to D4, the
check table, the negative controls, the eleven mutations, the decision rule, the arithmetic, amendments 1 and 2, Addendum 1
with its remaining questions and roadmap entries); ADR 0855 in full (the form of this kind of registration); the test
files on main `crates/rcfd-fem/tests/sa_rotating_cyclic_shells.rs` (1077 lines, in full) and
`crates/rcfd-fem/tests/sa_rotating_cyclic_shells_default_bits.rs` (184 lines, in full); the head of
`crates/rcfd-fem/tests/sa_beam_opt_ins_default_f672.rs` and its module `t3` (lines 500 to 870); the parts of
[ADR 0799](0799-f672-registration-whirl-and-full-rotor-of-a-beam-sector-by-default.md) that name
`sa_rotating_cyclic_shells.rs` (its T3 row, N-T3, R-T); the library at the sites of the mutations:
`crates/rcfd-fem/src/shell.rs` (`coriolis_factors`, lines 874 to 892; `skew`; `local_coriolis`; `element_coriolis`;
`model_coriolis`, lines 950 to 967; `to_global_general`), `crates/rcfd-fem/src/shell3.rs` (`local_coriolis`,
`element_coriolis`, `to_global_general`, lines 768 to 840), `crates/rcfd-fem/src/cyclic.rs` (`FullRotor::expand`,
`expand_field`, `expand_load`, `triplets`, `full_rotor`, lines 1066 to 1300), `crates/rcfd-fem/src/rotating/whirl.rs`
(`RotatingPart::coriolis`, lines 709 to 724); [the tolerance table](../process/tolerances.md); the patch form of
`scripts/push_main.py` (`verify_patch`) and the committed patch of ADR 0855; the list of committed `*.mutation.patch`
files under `crates/*/tests/` (75, none for the two F-647 test files); `git log` of the two F-647 test files (commits
9ec638ba, 379f1e19 of ADR 0561 and 560db037 of ADR 0799, nothing else); the list of ADRs naming
`sa_rotating_cyclic_shells`; the roadmap entry of F-647 (by a script); the form of `docs/roadmap/proposals/0855-F-683.json`
and the shape check of `scripts/roadmap_proposals.py`. ADR 0569 (F-654) was not read: its scope is not this work's.

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0561's measured
number of run 2).

## What changed on main since ADR 0561, and what it means for the run

One commit after ADR 0561's run 2 touched its test files: 560db037 (ADR 0799, F-672, approved by the maintainer as that
ADR records), which made the shells option alone take Beam2 in `full_rotor`. It retired the test
`nc_refusals_without_the_options` (line 992 of `sa_rotating_cyclic_shells.rs`) as an ignored record, because its NC1
(`full_rotor` of a Beam2 arc with `shells(true)` refused) no longer holds by a decided default, and restated NC2, NC3 and
NC4 unchanged in `sa_beam_opt_ins_default_f672.rs::t3::r_t3_nc1_as_acceptance_nc2_to_nc4_as_before` (line 757), beside
ADR 0799's own acceptance A-T3 (NC1 turned into an acceptance). So:

- **NC1** of ADR 0561 is not run by this registration: it tests Beam2, the scope the brief excludes, and its expected
  refusal was lifted by ADR 0799. The retired record is not run (rule 2) and not edited. This is a statement of what is
  run, fixed before any run, not an amendment.
- **NC2, NC3, NC4** are run in their restated form (the bodies copied, the expectations of ADR 0561). The test also holds
  ADR 0799's A-T3 rows; they are run because they are in the same test, and are recorded but are not checks of this
  registration. Each row is decided by its own printed line (`Record::hold` prints `met` or `MISSED` before the test's one
  assertion at line 860).
- `RotatingPart::coriolis` now has a first branch for beams (ADR 0598, ADR 0799) before the shells branch; MU11 below is
  written against these lines.

## The models (named before the run)

As the test files build them, all from ADR 0561 D3, unchanged: the frustum sector `sector(kind)` (line 168) of Shell4 or
Shell3, axis `n = (1, 2, 2)/3` through `o = (0.3, -0.2, 0.5)`, `N = 6`, two columns, three rows, `t = 0.05` m, steel,
clamped on six components, `CyclicOptions::shells(true)`; its ring `ring_of` (line 190), `full_rotor` of the sector with
the material and the clamp; the CO1 single elements `one_element` (line 306); the Hex8 twin `solid_sector` (line 858) of
B3 and B4; the speeds `0, 0.2 omega_1, 0.4 omega_1` with `omega_1` from `modal_analysis_harmonic` of the sector at rest
(line 543; ADR 0561 measured 2935.2 rad/s for Shell4 and 2950.5 rad/s for Shell3).

## Checks

Every limit is ADR 0561's, with W0 as its amendment 2 fixed it, unchanged. Estimates are ADR 0561's measured numbers of
its run 2 (largest over the two kinds); margins are limit over estimate. "Line" is that of the check in the test file
(`Record::hold` or `Record::at_most`; each test asserts once in `Record::done`, line 109, after printing every row).

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| F1 | a2 | `f1_full_rotor_copies_shell_blocks` (line 281): counts 48 nodes, 36 / 72 elements, one block (line 234); kind and `Shell { thickness: 0.05 }` (line 245); clamp 12 (line 251); every formula element matched (line 272); node positions (line 277) | equal; `<= 1e-12` | ADR 0561 F1; tolerance table, "Same discrete problem by two routes" (`<= 1e-12` where only rounding separates) | `7.4e-16` | 1350 | code verification |
| CO1a | a1 | `co1_shell_coriolis_uniform_fields_after_amendment_2` (line 406), Shell4: `v_1^T C v_2`, `theta_1^T C theta_2` relative to D2 (lines 388, 389), the mixed form over `sqrt(m0 m2) A abs(v_1) abs(theta_2)` (line 392) | `<= 1e-13` each | ADR 0561 CO1 (closed form exact for the discrete problem, rounding only: tighter than the tolerance table's `1e-9`) | `3.3e-16` | 300 | code verification |
| CO1b | a1 | the same test, Shell3 | `<= 1e-13` each | as CO1a | `5.6e-16` | 180 | code verification |
| CO1c | a1 | the same test, Shell4 two-ply layup, the three forms relative (lines 388, 389, 394), `m0, m1, m2 = 217, -1.755, 0.051058` | `<= 1e-13` each | as CO1a | `8.9e-16` | 110 | code verification |
| CO1d | a1 | the same test: the CO1 matrices (line 396) and the assembled `C` of both D3 sectors (line 454) skew bit for bit | exact | ADR 0561 CO1d; ADR 0411 D1 | exact | 1 | code verification |
| MA4, MA3 | a1, a4, a5 | `rotating_shell4_sector_against_the_full_ring` (line 725), `rotating_shell3_...` (line 730): set A, each speed, ring list complete (line 481), counts equal (line 486), per harmonic `max abs(f_s / f_r - 1)` (line 496) | complete; equal; `<= 1e-8` | the acceptance of F-647 | `2.3e-15` | 4.3e6 | code verification |
| MB4, MB3 | a1, a4, a5 | the same tests, set B (pre-stressed) | as MA | the acceptance of F-647 | `2.7e-15` | 3.7e6 | code verification |
| MC4, MC3 | a1, a4, a5 | the same tests, set C (spin-softened) | as MA | the acceptance of F-647 | `2.0e-15` | 5.0e6 | code verification |
| W4, W3 | a1, a4, a5 | the same tests, set W (whirl, Coriolis on, ring with `RotatingOptions::shells(true)`), through `compare` (line 655) | as MA | the acceptance of F-647 | `1.9e-14` | 5.3e5 | code verification |
| W0 | a1 | the same tests: `k = 1` at `0.4 omega_1`, largest `abs(omega_W / omega_A - 1)` (line 687) | `>= 1e-4` | ADR 0561 amendment 2 (the estimate of ADR 0411 D3, `1e-2`, a hundred times above the limit) | `0.246` | 2460 (measured over limit) | code verification (negative control against a vacuous W) |
| CA4, CA3 | a1 | the same tests: the Campbell table's eigenvalues equal the modes' values, bits (line 626) | equal bits | ADR 0561 CA; tolerance table, "Bit-identity of default output" | equal | 1 | code verification |
| OR4, OR3 | a3, a6 | the same tests: set A, each speed, `max abs(Phi^T M_ring Phi - I)` over 24 expanded modes (line 602) | `<= 1e-8` | the acceptance of F-647 | `1.3e-15` | 7.7e6 | code verification |
| X24, X23 | a3 | the same tests: the residual of each expanded mode in the ring's `K_eff` (line 603) | `<= 1e-8` | ADR 0561 X2; tolerance table, "Same discrete problem by two routes" (`<= 1e-8`) | `3.8e-10` | 26 | code verification |
| SM4, SM3 | a1 | the same tests: `split_modes`, `whirl_state` for `k = 0 .. 3` and `whirl_campbell` at `0.4 omega_1` `Ok` with finite frequencies (line 720) | `Ok`, finite | ADR 0561 SM (smoke) | `Ok` | 1 | code verification |
| XF4, XF3 | a3 | `xf_xl_shell4_expand_field_and_load` (line 843), `xf_xl_shell3_...` (line 848): `expand_field` against the ring under `expand_load`, max over `k = 1 .. 3` (line 837) | `<= 1e-10` | ADR 0561 XF; tolerance table, "Linear and eigenvalue solver residual" (`<= 1e-10`) | `1.1e-14` | 9100 | code verification |
| XL4, XL3 | a3 | the same tests: `expand_load` against the hand sum (line 838) | `<= 1e-14` | ADR 0561 XL (the same products in another order: rounding only; tighter than the tolerance table's `1e-12`) | `1.6e-16` | 62 | code verification |
| B3 | a7 | `b3_solid_twin_default_against_the_shells_options` (line 980): the Hex8 twin with the defaults against both shells options, 1266 values (line 985) | equal bits | ADR 0561 B3; tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| B4 | a7 | `sa_rotating_cyclic_shells_default_bits.rs::b4_solid_twin_rotating_and_full_rotor_default_bits_recorded` (line 179): FNV-1a of the twin's default values (line 183) | `0x8963b28998b2cdc6` | ADR 0561 B4; tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| NC2 | a2 (negative control) | `sa_beam_opt_ins_default_f672.rs::t3::r_t3_nc1_as_acceptance_nc2_to_nc4_as_before` (line 757): `full_rotor` of the Hex8 twin with a disjoint Shell4, default options (line 834) | `UnsupportedKind { kind: "Shell4", operation: "full_rotor" }` | ADR 0561 NC2 (amendment 1's set-up, as restated by ADR 0799) | refused | 1 | code verification |
| NC3 | a1 (negative control) | the same test: the ring with the default `RotatingOptions`, `whirl_modes(100)` (line 856) | `Element { NotYetSupported { variant: "Shell4" } }` | ADR 0561 NC3 | refused | 1 | code verification |
| NC4 | a7 (negative control) | the same test: the public `coriolis_matrix` of the Shell4 sector (line 859) | as NC3 | ADR 0561 NC4 | refused | 1 | code verification |
| B1 | a7 | the existing test files of ADR 0561 B1's list on main, unedited (below) and `cargo test -p rcfd-fem --release --lib` | pass | ADR 0561 B1; rule 3 | pass | 1 | unchanged default output |
| B2 | a7 | `cargo test -p rcfd-api --release --test baseline_hashes`; `cargo test -p rcfd-cli --release --test docs_site` | pass | ADR 0561 B2; rule 3 | pass | 1 | unchanged default output |
| B5 | a7 | `git diff 5bc1acaa --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/sa_rotating_cyclic_shells.mutation.patch` | as stated | rule 3 (no library or test change) | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. ADR 0561 B1 ran every rcfd-fem test; by
rule 7 this registration does not run a whole crate's integration tests, so B1 is ADR 0561's "in particular" list made
exact, with the files that exist on main: `sa_cyclic_shells`, `si_rotating_cyclic`, `si_rotating_whirl`,
`si_rotating_whirl_sector_state`, `si_rotating_whirl_sparse`, `si_rotating_whirl_state`, `si_rotating_whirl_state_refine`,
`si_rotating_whirl_state_sparse`, `si_rotating_whirl_stationary`, `sa_gyro_sector`, `sa_gyro_sector_correction`,
`sa_gyro_sector_schur`, `sa_gyro_sector_split_schur`, `sa_gyro_sector_split_schur_checked`, the five
`sa_gyro_sector*_default_bits`, `sa_tie`, `sa_tie_default_bits`, `sa_ortho_rotating`, `sa_ortho_rotating_default_bits`.
The full run of the lead covers the rest.

## The run

Made once each, in the worktree, with `CARGO_TARGET_DIR` the scratch folder's `target` and `CARGO_BUILD_JOBS=8`:

1. R1 (F1 to B4): `cargo test -p rcfd-fem --release --test sa_rotating_cyclic_shells --test
   sa_rotating_cyclic_shells_default_bits -- --test-threads=1 --nocapture`. The two ignored tests of
   `sa_rotating_cyclic_shells.rs` (the run-1 record `co1_shell_coriolis_uniform_fields_known_miss`, line 401, and ADR
   0799's retired `nc_refusals_without_the_options`, line 992) are not run, not edited and are not checks here.
2. R2 (NC2 to NC4): `cargo test -p rcfd-fem --release --test sa_beam_opt_ins_default_f672 --
   t3::r_t3_nc1_as_acceptance_nc2_to_nc4_as_before --test-threads=1 --nocapture`.
3. R3 (B1): the files listed under B1, each with `--test`, in one `cargo test -p rcfd-fem --release ... --no-fail-fast`,
   and `cargo test -p rcfd-fem --release --lib`.
4. R4 (B2): `baseline_hashes` and `docs_site` as named.

Beside these, by rule 7: `cargo fmt -p rcfd-fem --check` (or `rustfmt --check` on the crate's files if it stops with os
error 206) and `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` (the crate whose `tests/` gets the patch
file; no source changes), `python scripts/roadmap_proposals.py check` on the proposal file, and `python
scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls: W0 (the whirl differs from the plain modes, so W is not vacuous: the defect of ADR 0561's run 1 would miss
it), NC2 to NC4 (without the options the shells are refused, so the opted-in rows test a real branch), B3 (both options on
a solid model change no bit).

The mutations are ADR 0561's eleven, written now against the source on main:

| Id | Mutation (file, line) | Must be caught by |
|---|---|---|
| MU1 (committed, rule 16) | `shell.rs` 891, `coriolis_factors` returns the fourth factor `wxw` times zero (the rotation block zero, Shell4 and Shell3) | CO1a, CO1b |
| MU2 | the same line, `wxw` with the opposite sign | CO1a, CO1b |
| MU3 | the same line, the first factor `P = I - a a^T` in place of `[a x]` (the translation block only; `xw`, `wx` unchanged) | CO1a, CO1b, CO1d |
| MU4 | `shell.rs` 963, `model_coriolis`: `l.mass[1]` with the opposite sign | CO1c |
| MU5 | `cyclic.rs` 1097, `expand`: `for base in &[0usize]` (no rotations) | OR4, OR3, X24, X23 |
| MU6 | `cyclic.rs` `expand`: the rotation triplet (`base` 3) turned by `R^{-j}` | X24, X23 |
| MU7 | `cyclic.rs` 1146, `expand_field`: `for base in &[0usize]` | XF4, XF3 |
| MU8 | `cyclic.rs` 1179, `expand_load`: `for base in &[0usize]` | XF4, XF3, XL4, XL3 |
| MU9 | `cyclic.rs` 1231, `full_rotor`: `!(shells && shell)` -> `!shell` (shells taken without the option) | NC2 |
| MU10 | `cyclic.rs` 1298, `full_rotor`: the property copied only where `block.kind().is_solid()` (shell blocks lose it) | F1 (and every ring check: the ring is refused) |
| MU11 | `rotating/whirl.rs` 717 and 720, `RotatingPart::coriolis`: the shells condition negated in both places (inverted guard) | W4, W3, SM, NC3 |

MU1 is committed as `crates/rcfd-fem/tests/sa_rotating_cyclic_shells.mutation.patch` (made with `git diff` on a scratch
copy), first line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test
sa_rotating_cyclic_shells co1_shell_coriolis_uniform_fields_after_amendment_2`. The CO1 test is the one whose defect made
the item partial, it runs in under a second, and a lost rotation block is the error that the sector-ring rows cannot see
(both sides take the same matrix).

The mutations are applied by a script, one after another, to one `git archive` copy of the branch head (after the patch
commit) in the scratch folder with its own target directory, the source restored after each; under each, R1's test files
run once with `--no-fail-fast -- --test-threads=1 --nocapture`, and under MU9 and MU11 also R2's test. MU1 is in addition
run by the committed patch (`git apply` in a second copy and its first line's command, so its target is that copy's
`target/mutation`). Separately, every committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch
head (`git apply --check`), as the lead asked.

## Size

Size (agent): done; 0; 0; 0; 190000

(Expected done: the library and the test files are those of ADR 0561's run 2, which met every row, and ADR 0799's change
left B3, B4 and NC2 to NC4 passing in its own run; no amendment is expected. No further registration. No heavy run: the two
F-647 files ran in 2.7 s; B1 is about twenty ordinary test files; the eleven mutation builds are incremental release
builds of `rcfd-fem`. No question for the maintainer expected. Bytes to read: the brief's 53964 plus the test files (about
45000), the library sites, ADR 0855, ADR 0799's rows and the tolerance table.)

## Decision rule

- **done** for F-647: every clause (a1 to a7: every row F1 to B5, NC2 to NC4) holds in its registered run, with no
  amendment of this registration; the defaults are bit-identical (B1 to B5); and each of MU1 to MU11 is caught by at least
  one of the checks it must be caught by.
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause; by rule 2 a missed check would be
  held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met
  only after an amendment, a row not run, or a mutation not caught.
- **todo**: R1 could not be run.

## What is not covered

- What ADR 0561 lists as not covered: the Coriolis matrix of Beam2 (since ADR 0598 and ADR 0799 a beam sector has its
  own), the accuracy of the split modes, whirl state and sparse whirl with shells (smoke only), an independent analytical
  whirl reference (F-654, ADR 0569), `geometric::prestressed_modes` on the sector, interpolated boundaries and axis nodes
  (F-648), warped facets, layup sectors, corotated shells.
- NC1 of ADR 0561 (Beam2 refused by `full_rotor` with the shells option), lifted by ADR 0799 and Beam2 scope.

## Open questions for the maintainer

None at registration.
