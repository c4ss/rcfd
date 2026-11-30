# ADR 0888: F-514 registration: ADR 0422's checks of line loads and gravity on beams, run as registered with no amendment and the gravity row of the retired refusal's copy in its corrected form from the start

Status: **REGISTERED 2026-11-30, written before any code of F-514 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are ADR 0422's measured numbers from its Addendum 1, not measured again. Results go in
the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f514-beam-loads-unamended.md` ([the brief](briefs/f514-beam-loads-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f514-beam-loads-unamended`, at
the brief's commit 4a77d6a9 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f514-beam-loads-unamended-scratch`. This is a further registration of roadmap item F-514; its
parent is [ADR 0422](0422-f514-registration-beam-line-and-gravity-loads.md), whose checks it runs again.

## The item and the lead's decision

The acceptance of F-514 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. Uniform line load q on a cantilever: tip deflection q L^4/(8 E I) + q L^2/(2 kappa G A) within 1e-10 with one element (consistent load of the interdependent shape functions); gravity on a beam gives reactions rho A L g within 1e-12; a pinned-pinned beam under uniform load gives 5 q L^4/(384 E I) plus the shear term within 1e-10 at any element count.

Its gap: "No measured clause is missing; all limits are met. The si_beam copy of the retired gravity-refusal row had a
defective reference and was met only after amendment 1. Centrifugal, nodal body force and thermal loads on beams are
still refused, which the acceptance does not require."

The lead's decision of 2026-11-29 (in the brief): ADR 0422's checks are run again on main, with the gravity row of the
`si_beam` copy as ADR 0422's amendment 1 corrected it (`abs(R + F + rho A L g) / abs(W)`, the tip force `F` of the base model
included) registered from the start, and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on
the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). ADR 0422's clauses are kept:
**a1** uniform line load on a one-element cantilever, tip deflection within `1e-10`, the consistent load of the
interdependent shape functions; **a2** gravity on a beam, reactions `rho A L g` within `1e-12`; **a3** pinned-pinned
beam, midspan `5 q L^4 / (384 E I)` plus the shear term within `1e-10` at any element count; and the brief's **b1**
(solid-only models give the same bits) and **b2** (every F-391 test passes unedited, the retired row by its copy). What
ADR 0422 lists as not covered is not this work's (the brief).

Disclosed: this run is not blind. ADR 0422's Addendum 1 gives the value of every check below; the library has changed
since at sites beside these (ADR 0473, F-420, the centrifugal load on beams; ADR 0426, F-513, beams on the
transformation), and the test file `si_beam_loads.rs` and the `si_beam.rs` copies were carried forward by those items
under the standing decision on retired rows. The point of this registration is that every row runs once on main with
its limit as registered, and that the corrected gravity row of the copy is registered before its run.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0422 in full (the acceptance and its readings,
arithmetic 1 to 5, the design D1 to D5, the checks L1 to L6, G1 to G3, P1 to P4, B1 to B4, the controls N1 to N4, the
mutations MU1 to MU7, the decision rule, amendment 1 and Addendum 1); ADR 0882 for the form; on main:
`crates/rcfd-fem/tests/si_beam_loads.rs` in full (693 lines); `crates/rcfd-fem/tests/si_beam.rs` lines 1 to 192 (helpers,
`one_element`) and 1080 to 1176 (`n2_n3_other_paths_and_invalid_data_after_f420`, the current copy of the retired rows),
and the names and `#[ignore]` lines of its tests; the test names of `sb_loads.rs` and `si_scaffold_bits.rs`;
`crates/rcfd-fem/src/beam.rs` lines 975 to 1047 (`line_load_vector`, `element_line_load`) and 1149 to 1209
(`section_forces`); `loads.rs` lines 168 to 192 (the beam rule of the gravity arm); `model.rs` lines 1625 to 1645 (the
checks of `Load::LineLoad` in `add_load`); the tolerance table [tolerances.md](../process/tolerances.md); the list of
committed `*.mutation.patch` files under `crates/*/tests/` (none for `si_beam_loads` or `si_beam`); the F-514 entry of
the roadmap (by a script).

Two changes on main since ADR 0422 bear on its rows, both by later items, neither by this one:

1. ADR 0473 (F-420) takes the centrifugal load on a beam. The first row of ADR 0422's N2 (centrifugal refused naming
   `beam::SOLID_ROUTINES`) is retired: `n2_n3_other_loads_and_invalid_line_loads` of `si_beam_loads.rs` is an ignored
   record, continued by `n2_n3_other_loads_and_invalid_line_loads_after_f420`, which keeps N2's other two rows (nodal
   body force and temperature refused) and N3 unchanged, and replaces the centrifugal row by ADR 0473's check D1 (the
   centrifugal load solves and balances). The retired row is not run (rule 2 holds it); the D1 row is ADR 0473's, run here
   only because it lives in the same test.
2. The `si_beam.rs` copies of ADR 0422 (`_after_landed`, `_after_landed_amended`) are ignored records; the row that ADR
   0422's amendment 1 corrected lives on main in `n2_n3_other_paths_and_invalid_data_after_f420` (line 1120), with the
   corrected reference `abs(R + F + rho A L g) / abs(W)` and the limit `1e-12`. That row is registered here as row C1, from the
   start. The ignored records are not run.

No clause lacks a test on main, so no new test is written.

## Design

No library change and no test change. The design is ADR 0422's (the consistent load `q L (1/2, L/12, 1/2, -L/12)` per
plane, independent of the shear parameter, arithmetic 1; nodal exactness at any element count, arithmetic 2, derived
there from first principles; the closed forms of arithmetic 3; gravity as the line load `rho A g`, arithmetic 5); the code
is the library on main and the test files on main, none changed.

## Checks

The registered run is made once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`, after the
commit of the mutation patch:

`cargo test -p rcfd-fem --release --no-fail-fast --test si_beam_loads --test si_beam --test sb_loads --test si_scaffold_bits -- --test-threads=1 --nocapture`

then once each `cargo test -p rcfd-fem --release --lib` (B2) and `cargo test -p rcfd-api --release --test
baseline_hashes` (B3). Ignored tests are not run (rule 2 holds them): in `si_beam_loads.rs`
`n2_n3_other_loads_and_invalid_line_loads`; in `si_beam.rs` the four records of the retired rows.

ADR 0422's B2 ran every `rcfd-fem` test; rule 7 of version 6 does not let an agent run a whole crate's integration tests,
so B2 is registered here as the named files that exercise this code (`si_beam.rs` with every F-391 test, `sb_loads.rs`
with the gravity tests of the solids) and `--lib`; the rest is the lead's push script and the full run.

Every limit is ADR 0422's, unchanged. Estimates are ADR 0422's measured numbers of its registered runs; margins are limit
over estimate, or estimate over limit for a lower bound. Tests: T1 `l1_to_l6_n1_n4_one_element_line_load`, T2
`g1_g2_g3_b4_gravity_on_beams`, T3 `p1_to_p4_n4_pinned_pinned_uniform_load`, T4
`n2_n3_other_loads_and_invalid_line_loads_after_f420` (all `si_beam_loads.rs`); T5
`si_beam.rs::n2_n3_other_paths_and_invalid_data_after_f420`. Each row is printed by the line given with `met` or
`MISSED`, and the test asserts at its end that none missed.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| L1 | a1 | one seeded element, tip `v` against `q_y (L^4/(8 E I_z) + L^2/(2 kappa_y G A))`, relative (T1, 217) | `<= 1e-10` | the acceptance of F-514 | `6.9e-14` | 1.4e3 | code verification |
| L2 | a1 | tip `w` against the x-z form (T1, 218) | `<= 1e-10` | the acceptance of F-514 | `6.3e-14` | 1.6e3 | code verification |
| L3 | a1 (stronger) | tip `theta_z`, `theta_y`, `u`, relative; `abs(theta_x)` over the largest tip rotation (T1, 219, 224, 229, 230) | `<= 1e-10` each | ADR 0422 L3 | `7.8e-14` | 1.3e3 | code verification |
| L4 | a1 (D4) | root and tip section forces against statics (T1, 250, 251) | `<= 1e-10` | ADR 0422 L4 | `2.4e-14` | 4.2e3 | code verification |
| L5 | a1 | reaction force and moment (T1, 257, 258) | `<= 1e-10` | ADR 0422 L5 | `2.4e-14` | 4.2e3 | code verification |
| L6 | a1 (the derivation) | `line_load_vector` against the 4-point Gauss integral of `plane_shape_coefficients`, seeded and stubby element (T1, 285) | `<= 1e-13` | ADR 0422 L6 | `3.9e-16` | 2.6e2 | code verification |
| N1 | control | lumped load, tip `v` off (T1, 293) | `> 0.1` | ADR 0422 N1 | `0.331` | 3.3 | code verification |
| N4a | control | L1, L2 without the shear term (T1, 236, 237) | `> 1e-3` | ADR 0422 N4 | `5.42e-3` | 5.4 | code verification |
| G1 | a2 | gravity `g = (1.3, -2.1, -9.81)`: `abs(sum R + W) / abs(W)`, (i) space frame (T2, 397), (ii) pinned-pinned 20 elements (T2, 438), (iii) Hex8 box and a separate beam, `W = rho (V + A L) g` (T2, 458) | `<= 1e-12` | the acceptance of F-514 | `3.4e-13` | 2.9 | code verification |
| G2 | a2 (stronger) | (i) reaction moment (T2, 410); (ii) each end `-W/2` (T2, 445) | `<= 1e-12` | ADR 0422 G2 | `3.3e-13` | 3.0 | code verification |
| G3 | a2 (D3) | the gravity load vector against that of `line_load(rho A g)` (T2, 427) | `<= 1e-15` | ADR 0422 G3; tolerance table, "Same discrete problem by two routes" (tighter, as ADR 0422 fixed it) | `0` | unbounded | code verification |
| B4 | b1 | in model (iii) the box entries bit for bit those of the box alone (T2, 470) | exact | rule 3; tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| P1 | a3 | `n = 2, 4, 10, 20, 64`: midspan `v`, `w` against `5 q L^4/(384 E I) + q L^2/(8 kappa G A)` per plane (T3, 522) | `<= 1e-10` | the acceptance of F-514 | `1.1e-12` | 91 | code verification |
| P2 | a3 (any element count) | `n = 1, 2, 3, 4, 7, 10, 20, 64`: deflection and rotation at every node against the exact solution (T3, 531, 532) | `<= 1e-10` each | the acceptance of F-514 ("at any element count"), ADR 0422 reading (a3) | `1.1e-12` | 91 | code verification |
| P3 | a3 (D4) | section forces and moments at every element end against statics (T3, 551, 552) | `<= 1e-10` | ADR 0422 P3 | `1.8e-12` | 56 | code verification |
| P4 | a3 | end reactions against `-q L/2` (T3, 559) | `<= 1e-10` | ADR 0422 P4 | `9.1e-13` | 1.1e2 | code verification |
| N4b | control | P1 at `n = 2` without the shear term (T3, 524) | `> 1e-3` | ADR 0422 N4 | `3.99e-3` | 4.0 | code verification |
| N2 | control | nodal body force and temperature on a beam refused naming `beam::SOLID_ROUTINES` (T4, 656, 660) | exact | ADR 0422 N2 (its two rows not retired) | as stated | 1 | code verification |
| N3 | control | line load on an unknown set, with a non-finite vector, on a set of Hex8 elements: `UnknownSet`, `force per length`, `line load` naming element 0 (T4, 664, 676, 691) | exact | ADR 0422 N3 | as stated | 1 | code verification |
| C1 | b2 (the copy) | the gravity row of the copy of the retired N2 row, `abs(R + F + rho A L g) / abs(W)` on the clamped one-element model with its tip force (T5, 1120) | `<= 1e-12` | ADR 0422 G1 (the limit of the copy), amendment 1 (the reference) | `2.0e-13` | 5.0 | code verification |
| B1 | b1 | `si_scaffold_bits.rs` passes unedited (2 tests) | pass | rule 3; ADR 0422 B1 | pass | 1 | unchanged default output |
| B2 | b1, b2 | every non-ignored test of `si_beam.rs` (every F-391 test, T5 with its rows of ADR 0417, 0426 and 0473), of `sb_loads.rs`, and `rcfd-fem --lib` passes unedited | pass | rule 3; ADR 0422 B2 | pass | 1 | unchanged default output |
| B3 | b1 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| B5 | b1 | `git diff 4a77d6a9 --stat -- crates` lists only the committed mutation patch | as stated | rule 3 | as stated | 1 | unchanged default output |

The row of ADR 0473's check D1 in T4 (line 648) and in T5 (line 1134) is not a check of F-514;
it runs because it is in the same tests, and its result is recorded with B2. No row is of kind validation: F-514 claims
no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and
`python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls inside the tests, ADR 0422's: N1, N2 (its two remaining rows), N3, N4 (the rows N4a, N4b above).

The mutations are ADR 0422's seven, written now against main (line numbers of 4a77d6a9). "Caught" means that a row it
must be caught by prints `MISSED`, or that a test holding such a row fails at an `unwrap` of the mutated call before the
row prints (recorded as such).

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| MU1 (committed, rule 16) | the moments of the consistent load dropped: `beam.rs` line 1005 `f[3 + k] = c * m[k];` and line 1007 `f[9 + k] = -c * m[k];` to `= 0.0;` | L1, L2, L6, P2 |
| MU2 | the sign of the moment at node 1 flipped: line 1007 `-c * m[k]` to `c * m[k]` | L1, L6, P2 |
| MU3 | `L^2/12` replaced by `L^2/8`: line 1002 `l * l / 12.0` to `l * l / 8.0` | L1, L6, P2 |
| MU4 | `q x e_1` for `e_1 x q`: line 1001 `cross(e1, q)` to `cross(q, e1)` | L1, L2, L6 |
| MU5 | gravity on a beam without the area: `loads.rs` line 183 `rho[e] * section.area()` to `rho[e]` | G1, G3 |
| MU6 | section forces without the element load: `beam.rs` lines 1190 to 1198 (the `if let Some(q) = element_line_load(..)` block of D4) removed | L4, P3 |
| MU7 | `add_load` accepts a set with a solid element: `model.rs` line 1634 `if kind != crate::mesh::ElementKind::Beam2 {` to `if false && kind != crate::mesh::ElementKind::Beam2 {` | N3 |

MU1 is committed as `crates/rcfd-fem/tests/si_beam_loads.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_beam_loads l1_to_l6_n1_n4_one_element_line_load`.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next and its change checked by `git diff --stat` in the
copy before each build, all built in the copy's `target/mutation`. For each, `si_beam_loads` and `si_beam` are run once
with `--no-fail-fast -- --test-threads=1 --nocapture`, and the rows that print `MISSED` and the tests that fail are
recorded. MU1 is applied in the copy by `git apply` of the committed patch, and its first line's command run there as
well. A mutant that does not compile is reported as not run, not as caught. Separately, every committed
`crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 0; 60000

(Expected done: the library and the tests are those whose rows ADR 0422 and its successors met, the corrected copy row
included. No further registration. No heavy run: the files ran in under a second in release; the mutation builds rebuild
`rcfd-fem` in one copy seven times. No question for the maintainer expected beyond scope notes. Bytes to read: the brief's
50211 and the library sites.)

## Decision rule

- **done** for F-514: every clause (a1 to a3, b1, b2: every row L1 to B5 above) holds in its registered run with no
  amendment of this registration, the defaults are bit-identical (B1, B3, B4, B5), and each of MU1 to MU7 is caught by at
  least one of the registered checks it must be caught by.
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause; by rule 2 it would be held as a
  `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met only
  after an amendment, a row not run, or a mutation not caught by a row it must be caught by (a mutant that does not
  compile counts as not caught).
- **todo**: the test files could not be run.

## What is not covered

- What ADR 0422 lists under "Limits (not covered)": nodal body force and thermal loads on beams (still refused); linearly
  varying, partial, local-axis line loads and distributed moments; the paths that refuse beams; no case-file key. The
  centrifugal load on beams is ADR 0473's (F-420), not this work's.
- The rows of the whole `rcfd-fem` integration suite beyond the named files (rule 7; the lead's gate).

## Addendum 1: results (2026-11-30)

Commits: the registration dd488b42 (alone); the committed mutation MU1, c1403083 (the patch file only); this addendum
with the proposal file. No library file and no existing test changed, and nothing was amended. The registered run, made
once, at c1403083 (log `f514-beam-loads-unamended-scratch/run1.log`, exit 0, no row printed `MISSED`): `sb_loads` 7
passed; `si_beam` 9 passed, 4 ignored (the records, not run); `si_beam_loads` 4 passed, 1 ignored (the record, not run);
`si_scaffold_bits` 2 passed. Every number below is the one that run printed.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| L1 | `<= 1e-10` | `6.9451e-14` | yes |
| L2 | `<= 1e-10` | `6.3329e-14` | yes |
| L3 | `<= 1e-10` | `theta_z` `7.7543e-14`, `theta_y` `7.1312e-14`, `u` `7.0873e-14`, twist `2.2740e-16` | yes |
| L4 | `<= 1e-10` | root `2.4158e-14`, tip `2.4158e-14` | yes |
| L5 | `<= 1e-10` | force `1.7481e-14`, moment `2.4082e-14` | yes |
| L6 | `<= 1e-13` | seeded (`Phi = 0.0239, 0.0162`) `3.8757e-16`; stubby (`Phi = 6.1176, 4.1600`) `2.5838e-16` | yes |
| N1 | `> 0.1` | `0.33070` | yes |
| N4a | `> 1e-3` | `7.9657e-3`, `5.4167e-3` | yes |
| G1 | `<= 1e-12` | (i) `3.4255e-13`, (ii) `1.8572e-13`, (iii) `7.9170e-16` | yes |
| G2 | `<= 1e-12` | (i) `3.2893e-13`; (ii) `8.8203e-14`, `1.0118e-13` | yes |
| G3 | `<= 1e-15` | `0` | yes |
| B4 | exact | 12 of 12 box nodes bit for bit | yes |
| P1 | `<= 1e-10` | worst of the two planes, `n = 2, 4, 10, 20, 64`: `7.6613e-16`, `2.5538e-15`, `6.3971e-14`, `1.1145e-12`, `1.1240e-12` | yes |
| P2 | `<= 1e-10` | worst per `n = 1, 2, 3, 4, 7, 10, 20, 64`: `0`, `9.6148e-16`, `1.5864e-15`, `2.8844e-15`, `9.6629e-15`, `6.3971e-14`, `1.1200e-12`, `1.1258e-12` | yes |
| P3 | `<= 1e-10` | worst over `n`: forces `1.7644e-12`, moments `1.1427e-12` (`n = 64`) | yes |
| P4 | `<= 1e-10` | worst over `n`: `9.0611e-13` (`n = 64`) | yes |
| N4b | `> 1e-3` | `1.1981e-2`, `3.9936e-3` | yes |
| N2 | exact | nodal body force and temperature refused, `NotYetSupported` naming the solid-element routines | yes |
| N3 | exact | `UnknownSet`, `force per length`, `line load` naming element 0 | yes |
| C1 | `<= 1e-12` | `1.9950e-13` | yes |
| B1 | pass | 2 passed | yes |
| B2 | pass | `si_beam` 9 passed (every F-391 test; ADR 0473's D1 rows `1.4199e-14` in T5 and `7.4693e-15` in T4, limit `1e-12`, met); `sb_loads` 7 passed; `rcfd-fem --lib` 17 passed, 1 ignored (its own) | yes |
| B3 | pass | `baseline_hashes` 3 passed, 1 ignored (its own) | yes |
| B5 | as stated | `git diff 4a77d6a9 --stat -- crates`: the patch file only (17 lines) | yes |

`python scripts/fmt_check.py rcfd-fem`: 386 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: clean. All 101 committed `crates/*/tests/*.mutation.patch` files apply to c1403083 (`git
apply --check`).

**Mutations** (one `git archive` copy of c1403083, `mutate.py`, target `target/mutation` in the copy; before each build
`git diff --stat` showed the one changed file, and one `Compiling rcfd-fem` appears in each log, so every mutant
compiled; the copy's source clean after each restore; `mut_MU*.log` in the scratch folder; each run once with
`--no-fail-fast`):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| MU1 | L1, L2, L6, P2 | L1 `0.331`, L2 `0.332`, L3, L6 `0.133`, P1, P2 (`n = 1` rotations `1.0`); the committed patch's own command in the copy exits 101 | yes |
| MU2 | L1, L6, P2 | L1 `0.661`, L2, L3, L4, L5, L6 `0.267`, G2, P1 to P4 | yes |
| MU3 | L1, L6, P2 | L1 `0.165`, L2, L3, L6 `0.0667`, P1, P2 | yes |
| MU4 | L1, L2, L6 | L1 `0.661`, L2 `0.663`, L3, L6 `0.267`, P1, P2 | yes |
| MU5 | G1, G3 | G1 (i) `82.3`, (ii) `360`, (iii) `0.491`, G2, G3 `82.3`, C1 `82.3` | yes |
| MU6 | L4, P3 | L4 `0.5`, P3 `1.0` | yes |
| MU7 | N3 | N3 (the Hex8 set accepted, `Ok(())`), alone | yes |

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. `cargo test -p rcfd-cli
--release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`
are run after this addendum is committed, and their results are in the report to the lead (an ADR is not edited after
its commit).

What was not run: the ignored records of the files above (rule 2, as registered); the rest of the `rcfd-fem` integration
suite (rule 7, as registered).

Size (actual): done; 0; 0; 0; 75000

**Decision by the registered rule: done.** Every row L1 to B5 holds in the one registered run, with no amendment of this
registration; the gravity row of the copy (C1) ran with its corrected reference from the start and met `1e-12` at
`1.995e-13`; the defaults are bit-identical (B1, B3, B4, B5); each of MU1 to MU7 is caught by a registered check it had
to be caught by. F-514's acceptance is met clause by clause: one-element cantilever tip deflection within `6.95e-14` of
`q L^4/(8 E I) + q L^2/(2 kappa G A)` in both planes; gravity reactions within `3.43e-13` of `rho A L g`; pinned-pinned
midspan and every node within `1.13e-12` of the Timoshenko solution for `n = 1` to `64`.

### Open questions for the maintainer

- Q1 (scope). Centrifugal loads on beams were taken by F-420 (ADR 0473) after ADR 0422; nodal body force and thermal
  loads on beams are still refused, and varying or local-axis line loads are not there (ADR 0422 limits L1, L2). Options:
  (a) leave them out of F-514, as its acceptance does not ask for them; (b) a follow-up item for the thermal load on
  beams and linear line loads when a case needs them; (c) reopen F-514. Recommended (a), with (b) only when a case needs
  it. Not taken here (rule 6: it changes scope).

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0888, 2026-11-30, done: ADR 0422's checks run again on main as registered, with the gravity row of the si_beam copy in its corrected form (the base model's tip force in the reference) from the start, no amendment and no library change; one-element cantilever tip deflection within 6.95e-14 of q L^4/(8 E I) + q L^2/(2 kappa G A) in both planes; gravity reactions within 3.43e-13 of rho A L g (space frame, pinned beam, solid block with a separate beam), the copy row 2.0e-13; pinned-pinned midspan and every node within 1.13e-12 for n = 1 to 64; section forces within 1.8e-12; defaults bit-identical (baseline_hashes, si_scaffold_bits, the box entries bit for bit); seven of seven mutations caught (MU1 committed as a patch).

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): the question of scope: option (a). Thermal and nodal body force loads on beams, and varying or local-axis line loads, stay outside F-514.

Merged at 803173d4.
