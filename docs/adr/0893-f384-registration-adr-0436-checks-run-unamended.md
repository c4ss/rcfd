# ADR 0893: F-384 registration: ADR 0436's checks of the deck loads on the solid surface, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-384 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are the measured numbers of ADR 0436's and ADR 0441's addenda, not measured again.
Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f384-deck-loads-unamended.md` ([the brief](briefs/f384-deck-loads-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f384-deck-loads-unamended`, at
the brief's commit 6c5afecb (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f384-deck-loads-unamended-scratch`. This is a further registration of roadmap item F-384; its
parent is [ADR 0436](0436-f384-registration-one-way-deck-loads.md), whose checks it runs again, and it takes the check of
[ADR 0441](0441-f523-registration-deck-nonparallelogram-faces.md) (F-523) as the catcher of the lumped-load mutation. The
file name follows the form of [ADR 0884](0884-f408-registration-adr-0440-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-384 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A surface set of a solid mesh is turned into the shell surface that the F-237 export writes onto, and a deck read back (PLOAD4, TEMP) is applied to the solid: the resultant force and moment of the nodal loads equal deck_force_moment within 1e-12 relative; a deck element or node that matches no solid face or node within a stated tolerance is refused with its id. Tube: the wall pressure of the fluid mesh of the F-237 tube check, uniform, exported, written, parsed and applied to a thick solid tube (b/a = 2, plane strain) gives the radial displacement at the bore within 1 percent and the hoop stress within 2 percent of Lame's solution; with a pressure varying along the axis and around the circumference the solid's reactions equal the fluid's integrated force within 0.1 percent (the F-237 limit); TEMP of a uniform temperature gives the free expansion alpha dT r within 1e-6.

Its gap: "Partial by its own rule: the warped-face negative control met only after amendment 1, and the lumped-face-load
mutation is not caught on parallelogram faces (caught by F-523). Tet, Tet10 and Hex20 surfaces are refused."

The lead's decision of 2026-11-29 (in the brief): ADR 0436's checks are run again on main, with the warped-face control as
amendment 1 corrected it (N2a) registered from the start, and F-523's check registered from the start as the catcher of
the lumped-face-load mutation (MU4); Tet, Tet10 and Hex20 surfaces stay refused, as the acceptance allows, with no
amendment, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Scope ADR 0436
names as not covered is not this work's.

ADR 0436's clauses c1 to c9 are kept as it numbered them (its section "What F-384 asks"): c1 the shell of a surface set,
c2 a deck read back is applied, c3 the resultant within 1e-12, c4 the refusals by id, c5 and c6 the Lame bore displacement
and hoop stress, c7 the reactions under the varying pressure, c8 the free expansion, c9 the roadmap note on `TEMP` (one
value per node, a second field refused, the coefficient from `Material::isotropic_elastic`).

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0436 in full (clauses, D1 to D6, the checks A, K, N,
S, the mutations MU1 to MU6, the decision rule, amendment 1, Addendum 1 and its remaining questions); ADR 0441 in full;
ADR 0884 in full, for the form. On main (6c5afecb): `crates/rcfd-post/tests/sb_deck_loads.rs` (573 lines, in full; last
changed by bae5849d, ADR 0436 amendment 1), `crates/rcfd-post/tests/sb_deck_loads_np.rs` (188 lines, in full; last
changed by 7f7cc2c1, ADR 0441), `crates/rcfd-post/src/solid_loads.rs` (348 lines, in full; last changed by f779af3c, ADR
0436). ADR 0436's mutation script `w49i-work/f384-scratch/mutate.py` (the exact texts of MU1 to MU6, reused below). The
tolerance table [tolerances.md](../process/tolerances.md); `verify_patch` of `scripts/push_main.py`; the list of committed
`*.mutation.patch` files (107; none beside `sb_deck_loads.rs` or `sb_deck_loads_np.rs`); the roadmap entries of F-384 and
F-523 (by a script).

No arithmetic was done for this registration beyond the margins of the check table.

## What main holds of ADR 0436's checks

- **A1, A1b** (c1, c2, c3): `a1_plane_resultant_equals_deck` (line 208), `tube_uniform_lame` (line 234),
  `tube_varying_reactions` (line 297), not ignored, as registered.
- **A2 (a) to (c), N3, N5 corner pressures**: `tube_varying_reactions`. **A2 (d) to (f), A6, K5, N4**:
  `tube_temperature_free_expansion` (line 439). **A3, A4, K3, K4, N1**: `tube_uniform_lame`. **K1, K2, K6, A5**:
  `tube_varying_reactions`.
- **N2a** (amendment 1's corrected warped-face control): `n2a_warped_asymmetric_face` (line 552), not ignored, registered
  here from the start.
- **N2 and N5 Tri3**: only in the ignored record `negative_controls_warped_and_triangles` (line 523). N2 is ADR 0436's
  defective set-up (a warp symmetric about the diagonal) and is outside every rule here; N5's Tri3 refusal (the refusal
  of a Tet4 surface, which the gap names) has no other test on main. The record is run by name with `--ignored` (rule 2
  keeps a record unedited; it does not forbid running it): its rows print one by one, so N5 Tri3 is read from it, and its
  N2 moment row is expected to print `MISSED` as in ADR 0436's run, which makes the record's single assertion fail with
  one entry, the N2 moment row. That outcome is registered as the expected one; it is not a miss of this registration.
  No new test is written: the brief allows one only for a clause without a test on main, and every clause c1 to c9 has
  its tests there.
- **B1 to B3, D1 to D3, R1** (F-523): `deck_loads_on_non_parallelogram_faces` in `sb_deck_loads_np.rs` (line 165), as ADR
  0441 registered them.
- **S1** (defaults): no library or test line is changed by this work (row S1 below); `baseline_hashes` is run as rule 7
  and the brief ask.

## Design

No design of its own. The design is ADR 0436 D1 to D6 (and ADR 0441's faces); the code is the library on main and the
test files on main, none changed. The only file added under `crates/` is the committed mutation patch.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit that adds the mutation patch:

1. T-1: `cargo test -p rcfd-post --release --test sb_deck_loads -- --nocapture --test-threads=1` (the five tests that are
   not ignored).
2. T-R: `cargo test -p rcfd-post --release --test sb_deck_loads negative_controls_warped_and_triangles -- --exact
   --ignored --nocapture`.
3. T-2: `cargo test -p rcfd-post --release --test sb_deck_loads_np -- --nocapture --test-threads=1`.
4. L: `cargo test -p rcfd-post --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.

`tol = 1e-9 m` throughout, as ADR 0436 D2. Every limit is ADR 0436's or ADR 0441's, unchanged; estimates are their
measured numbers; margins are limit over estimate (for a lower limit, estimate over limit), 1 for exact rows. The line is
that of the call that records the row in the file named.

| Id | Clause | Check (test file, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 plane | c1, c2, c3 | `sb_deck_loads.rs` lines 226, 227: `abs(F_n - F_d)/S_d`, `abs(M_n - M_d)/(S_d L_d)` | each `<= 1e-12` | the acceptance ("within 1e-12 relative"); ADR 0436 A1, its open point 3; tolerance table, "Same discrete problem by two routes" | `1.27e-16`, `5.72e-17` | 7.9e3, 1.7e4 | code verification |
| A1 U | c1, c2, c3 | lines 250, 251: the same, tube U | each `<= 1e-12` | as A1 plane | `2.93e-16`, `2.08e-16` | 3.4e3, 4.8e3 | code verification |
| A1 V | c1, c2, c3 | lines 344, 345: the same, tube V | each `<= 1e-12` | as A1 plane | `3.68e-17`, `1.82e-16` | 2.7e4, 5.5e3 | code verification |
| A1b | c3 | lines 228, 346: `abs(F_n - F_d)/abs(F_d)`, plane and V | each `<= 1e-12` | as A1 plane | `1.27e-16`, `1.69e-16` | 7.9e3, 5.9e3 | code verification |
| A2 (a) | c4 | line 395: a grid moved `2 tol` | `Err` naming `deck grid <id>` | the acceptance ("refused with its id"); ADR 0436 A2 | as stated | 1 | code verification |
| A2 (b) | c4 | line 397: moved `tol/2` | accepted | ADR 0436 A2 | `Ok` | 1 | code verification |
| A2 (c) | c4 | line 407: an element whose grids match no face | `Err` naming `deck element <id>:` and "not the corners" | the acceptance; ADR 0436 A2 | as stated | 1 | code verification |
| A2 (d) | c4 | line 496: a `TEMP` grid moved `2 tol` | `Err` naming `deck grid <id>` | the acceptance; ADR 0436 A2 | as stated | 1 | code verification |
| A2 (e) | c4, c9 | line 503: a `TEMP` entry removed | `Err` naming `solid node <n>` | ADR 0436 A2, D4 | as stated | 1 | code verification |
| A2 (f) | c4, c9 | line 510: a `TEMP` entry duplicated | `Err` naming `deck grid <id>:` | ADR 0436 A2, D4 | as stated | 1 | code verification |
| A3 | c5 | lines 265 to 269: tube U, largest `abs(u_r/u_r(a) - 1)` over `inner` | `<= 1e-2` | the acceptance ("within 1 percent"); tolerance table, "Agreement with a closed form" (continuum) | `3.20e-4` | 31 | code verification |
| A4 | c6 | line 282: tube U, largest `abs(sigma_theta/(5 p0/3) - 1)` over `inner` | `<= 2e-2` | the acceptance ("within 2 percent") | `5.59e-3` | 3.6 | code verification |
| A5 | c7 | line 366: tube V, `abs(F_R + F_fluid)/S` | `<= 1e-3` | the acceptance ("within 0.1 percent", the F-237 limit) | `1.552e-4` | 6.4 | code verification |
| A6 | c8, c9 | lines 458, 459: tube T, largest `abs(u_r/(alpha dT r) - 1)`; largest `abs(u_z - alpha dT (z - 0.5))/(alpha dT H)` | each `<= 1e-6` | the acceptance ("within 1e-6") | `9.47e-14`, `5.38e-14` | 1.1e7, 1.9e7 | code verification |
| K1 | c1 | lines 330, 339: the shell of `inner` has the 1344 nodes of `shell_tube(0.05, 0, 1, 64, 20)` within `1e-14 m`, 1280 quads, every normal toward the axis | as stated | ADR 0436 K1 | distance 0, all inward | 1 | code verification |
| K2 | c7 | lines 357, 358, 372: deck against fluid force; moment; the reactions' moment | `<= 1e-3`; `<= 5e-3`; `<= 5e-3` | ADR 0436 K2 (F-237's R4 limits) | `1.552e-4`; `1.76e-15`; `1.56e-15` | 6.4; 2.8e12; 3.2e12 | code verification |
| K3 | c2 | line 260: tube U, nodal loads of the deck against `Load::pressure`, `max abs(df)/max abs(f)` | `<= 1e-14` | ADR 0436 K3 | 0 | exact | code verification |
| K4 | c2 | line 243: every element pressure of the parsed U deck equals `p0` | exact | ADR 0436 K4 (F-237's R3) | 128 of 128 | 1 | code verification |
| K5 | c2, c9 | line 488: `TEMP` of a linear field, grids reversed and renumbered, through text: every node's value bit-identical | exact | ADR 0436 K5 | every node | 1 | code verification |
| K6 | c7 | lines 367 to 371: tube V, `abs(F_R + F_n)/S` | `<= 1e-9` | ADR 0436 K6; tolerance table, "Linear and eigenvalue solver residual" | `1.37e-15` | 7.3e5 | code verification |
| B1 | c2 | `sb_deck_loads_np.rs` line 151 (called at 168): trapezoid, deck against `Load::pressure` node by node | `<= 1e-14` | the acceptance of F-523; ADR 0441 B1 | 0 | exact | code verification |
| B2 | c2 | line 151 (called at 169): warped face, the same | `<= 1e-14` | ADR 0441 B2 | 0 | exact | code verification |
| B3 | c2 | line 151 (called at 170): strip of two trapezoids, the same | `<= 1e-14` | ADR 0441 B3 | 0 | exact | code verification |
| R1 | c3 | lines 185, 186: the trapezoid's resultant against `deck_force_moment` | each `<= 1e-12` | ADR 0441 R1; as A1 plane | 0, `1.58e-16` | exact, 6.3e3 | code verification |
| S1 | defaults | `git diff 6c5afecb --stat -- crates` at the end lists only `crates/rcfd-post/tests/sb_deck_loads_np.mutation.patch` | as stated | rule 3; ADR 0436 S1 | as stated | 1 | unchanged default output |
| G1 | defaults | `baseline_hashes` passes; the file unchanged | passes | rule 3; tolerance table, "Bit-identity of default output" | passes | 1 | unchanged default output |
| L | defaults | `cargo test -p rcfd-post --release --lib` | passes | rule 7 | passes | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case (Lame's solution is a closed form).

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-post` and `cargo clippy -p rcfd-post --release --all-targets
-- -D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site`, `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py
--check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls, ADR 0436's and ADR 0441's, with their expectations:

| Id | Check (test file, line) | Expected | Estimate |
|---|---|---|---|
| N1 | `sb_deck_loads.rs` line 287: tube U in plane stress against plane-strain Lame | `> 2e-2` | `3.12e-2` |
| N2a | lines 570, 571: the asymmetric warped face, force; moment | `<= 1e-12`; `> 1e-6` | `1.27e-16`; `2.00e-4` |
| N3 | line 432: the V shell flipped | `Err` naming `deck element ` and "into the solid" | as stated |
| N4 | line 469: a second temperature field | `Err` naming "temperature" | as stated |
| N5 corner | line 418: a corner-varying `PLOAD4` | `Err` naming `deck element <id>:` and "corner-varying" | as stated |
| N5 Tri3 | line 546 (T-R): the Tri3 surface of `tet_box` | `Err` naming "face ", "of element ", "3 nodes" | as stated |
| D1 to D3 | `sb_deck_loads_np.rs` line 156: the lumped loads against `Load::pressure` on the three faces | each `> 1e-2` | `1.0e-1`, `4.17e-2`, `1.0e-1` |

The record T-R's N2 rows (lines 541, 542) are ADR 0436's defective set-up and outside every rule; expected: the force row
met, the moment row `MISSED` at about `1.1e-17`, and the record's assertion failing with that one entry.

The mutations are ADR 0436's MU1 to MU6, with the replacement texts of its `mutate.py`, each an exact text replacement
of a single occurrence in `crates/rcfd-post/src/solid_loads.rs` (lines of 6c5afecb). MU4's catcher is F-523's, as the
brief fixes it:

| Id | Mutation (site) | Must be caught by |
|---|---|---|
| MU1 | line 290: the face load `+p` instead of `-p` | at least one of A1, A3, A5 |
| MU2 | line 156: `find` returns the nearest candidate whatever its distance | at least one of A2 (a), A2 (d) |
| MU3 | line 333: the temperature map takes `grid id - 1` as the node index | at least one of K5, A2 |
| MU4 (committed, rule 16) | line 297: `face_pressure_load` returns the lumped `-p A/4` at each corner (`A` the face's `face_area_vector`) | each of B1, B2, B3 |
| MU5 | line 85: `shell_from_surface_set` reverses each quad | at least one of A1, A3 |
| MU6 | line 339: `2 reference - T` stored | A6 |

That K3 does not catch MU4 is expected (ADR 0436's diagnosis: lumping is exact on parallelogram faces) and is recorded,
not counted.

MU4 is committed as `crates/rcfd-post/tests/sb_deck_loads_np.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-post --target-dir target/mutation --test sb_deck_loads_np
deck_loads_on_non_parallelogram_faces`, on one line in the file.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next and the change checked with `git diff --stat` in the
copy (a git repository made there for that), all built in the copy's `target/mutation`. The unmutated copy is run first.
For each mutation, once: `cargo test -p rcfd-post --release --target-dir target/mutation --no-fail-fast --test
sb_deck_loads --test sb_deck_loads_np -- --nocapture --test-threads=1`. The rows that print `MISSED`, the failed
assertions and the tests that fail are recorded. A mutation is caught by a row if that row prints `MISSED`, or if the
test stops (a panic, an `unwrap` of a refused call) inside the computation of that row's measure before the row prints.
MU4 is applied in the copy by `git apply` of the committed patch, and its first line's command is run there as well. A
mutant that does not compile is not a run and is reported. Separately, every committed `crates/*/tests/*.mutation.patch`
is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 1; 0; 150000

(Expected done: the library and both test files are those on main, unchanged since ADR 0436's and ADR 0441's runs, and
N2a and B1 to B3 are registered from the start. One heavy run: the first release build of `rcfd-api` for G1 in a fresh
target folder. No question for the maintainer expected. Bytes to read: the reading list 50136, the two test files and the
library 46066, ADR 0441, ADR 0884.)

## Decision rule

- **done** for F-384 (the brief's rule): every row of the check table holds in its single registered run with no
  amendment of this registration; the controls N1, N2a, N3, N4, N5 corner, N5 Tri3 and D1 to D3 as expected and T-R's
  outcome exactly the registered one; the defaults bit-identical (S1, G1, L); and each of MU1 to MU6 caught as the
  mutation table requires (MU4 by each of B1, B2 and B3).
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 with its limit intact
  through an amendment), a row met only after an amendment, a row not run, or a mutation not caught as required.
- **todo**: the checks could not be run (the test files do not compile on main).

## Open questions for the maintainer

None at registration. The scope questions of ADR 0436 (its remaining questions 2 and 3: Tet, Tet10 and Hex20 surfaces;
the explicit tolerance) are settled by the brief and are not reopened.

## What is not covered

- What ADR 0436 lists under "Limits (what is not covered)" and ADR 0441 under its own.
- N2 of ADR 0436 (the defective set-up): read from the record, outside the rule.
- Refusals of Tet10 (Tri6) and Hex20 (8-node) surfaces: the same 4-node test at line 66 of `solid_loads.rs` refuses them,
  but no test on main builds such a surface; only the Tri3 case is checked (N5 Tri3).

## Addendum 1: results (2026-11-30)

Commits: the registration 6ab2ac64 (alone); the committed mutation MU4, 1c967a3a (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered runs T-1, T-R, T-2, L and G1,
with fmt and clippy, were made once each at 1c967a3a by one script (log `f384-deck-loads-unamended-scratch/run1.log`).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 plane | each `<= 1e-12` | `1.2688e-16`, `5.7185e-17` | yes |
| A1 U | each `<= 1e-12` | `2.9341e-16`, `2.0833e-16` | yes |
| A1 V | each `<= 1e-12` | `3.6808e-17`, `1.8227e-16` | yes |
| A1b plane; V | each `<= 1e-12` | `1.2688e-16`; `1.6940e-16` | yes |
| A2 (a) | `Err` naming the grid | `deck grid 1 at [0.050000002, 0.0, 0.0] matches no solid node of surface set 'inner' within 1e-9 m` | yes |
| A2 (b) | accepted | `Ok(1344)` | yes |
| A2 (c) | `Err` naming the element | `deck element 1: its grids match solid nodes [0, 320, 325, 1000], which are not the corners of a face ...` | yes |
| A2 (d) | `Err` naming the grid | `deck grid 1 at [0.05, 0.0, 0.500000002] matches no solid node of the solid within 1e-9 m` | yes |
| A2 (e) | `Err` naming the node | `solid node 0 has no TEMP value of set 5 ...` | yes |
| A2 (f) | `Err` naming the grid | `deck grid 1: solid node 0 already has a TEMP value of set 5 ...` | yes |
| A3 | `<= 1e-2` | `3.2019e-4` | yes |
| A4 | `<= 2e-2` | `5.5913e-3` | yes |
| A5 | `<= 1e-3` | `1.5516e-4` | yes |
| A6 | each `<= 1e-6` | `9.4702e-14`, `5.3787e-14` | yes |
| K1 | as stated | 1344 nodes, 1280 quads, largest distance 0 m; every normal toward the axis | yes |
| K2 | `<= 1e-3`; `<= 5e-3`; `<= 5e-3` | `1.5516e-4`; `1.7559e-15`; `1.5550e-15` | yes |
| K3 | `<= 1e-14` | 0 | yes |
| K4 | exact | 128 of 128 cards | yes |
| K5 | exact | every node bit-identical | yes |
| K6 | `<= 1e-9` | `1.3701e-15` | yes |
| B1, B2, B3 | each `<= 1e-14` | 0, 0, 0 | yes |
| R1 | each `<= 1e-12` | 0, `1.5794e-16` | yes |
| S1 | the patch file only | `git diff 6c5afecb --stat -- crates`: `crates/rcfd-post/tests/sb_deck_loads_np.mutation.patch`, 14 lines | yes |
| G1 | passes | 3 passed, 1 ignored (its own); the file unchanged | yes |
| L | passes | `rcfd-post --lib` 31 passed | yes |

| Control | Expected | Measured | As expected |
| --- | --- | --- | --- |
| N1 | `> 2e-2` | `3.1156e-2` | yes |
| N2a | `<= 1e-12`; `> 1e-6` | `1.2673e-16`; `2.0036e-4` | yes |
| N3 | `Err` naming an element, "into the solid" | `deck element 1: its normal points into the solid (face 1 of element 0) ...` | yes |
| N4 | `Err` naming "temperature" | `key 'temperature': a model has one temperature field; a second Load::Temperature was given` | yes |
| N5 corner | `Err` naming the element, "corner-varying" | `deck element 1: corner-varying PLOAD4 pressures [1.0, 2.0, 3.0, 4.0] ...` | yes |
| N5 Tri3 (T-R) | `Err` naming face, element, "3 nodes" | `face 0 of element 0 in set 'zmin' has 3 nodes ...` | yes |
| D1, D2, D3 | each `> 1e-2` | `1.0000e-1`, `4.1712e-2`, `1.0000e-1` | yes |
| T-R N2 rows | force met, moment `MISSED`, one entry | force `7.9579e-18` met; moment `1.1435e-17` `MISSED`; the record failed with exactly that one entry | yes |

T-1: 5 passed, 1 ignored (the record). T-2: 1 passed. `python scripts/fmt_check.py rcfd-post`: 67 target files in 2
batches, exit 0. `cargo clippy -p rcfd-post --release --all-targets -- -D warnings`: exit 0. All 108 committed
`*.mutation.patch` files apply to the branch head (`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of 1c967a3a with a git repository made in it, `mutate.py` in the scratch folder,
target `target/mutation` in the copy; `git diff --stat` showed the one changed file before each run; one compile of
`rcfd-post` in each log `mut_*.log`, no mutant failed to compile; the unmutated copy passed first; each run once; the
copy's `target/mutation` deleted afterwards):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| MU1 face load `+p` | one of A1, A3, A5 | A1 plane (2.0, 0.233), A1 V (0.435), A1b, A3 (2.0), A4 (2.0), A5 (0.435), K3 (2.0), N2a force, B1 to B3 (2.0), R1 | yes |
| MU2 nearest node whatever its distance | one of A2 (a), (d) | A2 (a) and A2 (d) (`Ok` instead of `Err`) | yes |
| MU3 `grid id - 1` as node index | one of K5, A2 | K5: the test stopped inside K5's call (index out of range at the renumbered ids, after A6 and N4 printed) | yes |
| MU4 lumped `-p A/4` (committed) | each of B1, B2, B3 | B1 (1.0e-1), B2 (4.17e-2), B3 (1.0e-1), and R1's moment (7.86e-2); the patch's own command failed (exit 101); K3 not caught, as ADR 0436 found | yes |
| MU5 quads reversed | one of A1, A3 | A1 plane, A1 U and V and A3: the tests stopped at the `unwrap` of `deck_pressure_loads` (the orientation refusal) before the rows; K1 normals `MISSED`; N2a and T-2 stopped likewise | yes |
| MU6 `2 reference - T` | A6 | A6 (2.0, 2.0), K5 | yes |

**Deviations.** None. No check was run more than once; no limit, test or golden was changed.

What was not run: nothing registered was left out. The ignored record's N2 rows count for nothing (registered as outside
the rule). `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python
scripts/process_report.py --check` are run after this addendum is committed, and their results are in the report to the
lead.

Size (actual): done; 0; 1; 0; 160000

**Decision by the registered rule: done.** Every row of the check table holds in its single registered run with no
amendment (N2a and B1 to B3 registered from the start); N1, N2a, N3, N4, N5 corner, N5 Tri3 and D1 to D3 as expected and
T-R's outcome exactly the registered one; the defaults bit-identical (S1, G1, L); each of MU1 to MU6 caught as required,
MU4 by each of B1, B2 and B3.

### Open questions for the maintainer

None. Nothing came up in the runs.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0893, 2026-11-30, done: ADR 0436's checks run again on main as registered, with the asymmetric warped-face control N2a and F-523's node-by-node checks registered from the start, no amendment and no change of library or test; resultants equal deck_force_moment within 2.9e-16 (limit 1e-12), Lame bore u_r 3.2e-4 (limit 1e-2) and hoop stress 5.6e-3 (limit 2e-2), reactions against the fluid force 1.55e-4 S (limit 1e-3), free expansion 9.5e-14 (limit 1e-6), every refusal by id; baseline hashes pass; all six mutations caught, the lumped face load by B1 to B3 of F-523; Tet, Tet10 and Hex20 surfaces stay refused.
