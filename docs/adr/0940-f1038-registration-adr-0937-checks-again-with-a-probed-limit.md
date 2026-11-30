# ADR 0940: F-1038 registration: ADR 0937's checks again, with the displacement and ply-stress limits of the permuted facets taken from a probe of the element's own node-order spread, unamended

Status: **REGISTERED 2026-11-30, written before any code of F-1038 under this registration and before any run of its
checks.** Before this text nothing of this registration was written in the repository, compiled or run, except one
scratch probe disclosed in full below (section "The probe"), as ADR 0463 disclosed its probe: a temporary test file kept
outside the repository, which runs the models of ADR 0937's P1, P2 and P3 without the orientation code and compares no
model that has a reference. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1038-orientation-probed-limit.md` ([the brief](briefs/f1038-orientation-probed-limit.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1038-orientation-probed-limit`, at the brief's commit 8c3cb972 (contained in `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f1038-orientation-probed-limit-scratch`. This is a further registration of
F-1038 under rule 13; its parent is
[ADR 0937](0937-f1038-registration-a-material-orientation-reference-for-shell-and-layup-blocks.md), whose checks it runs
again, and the rule that turns a probe into a limit is that of
[ADR 0463](0463-f545-registration-transient-isotropic-equivalence-probed-limit.md).

## The item and the lead's decision

The acceptance of F-1038 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A Shell or Layup block takes an optional reference vector r; on each facet the material axis 1 is the projection of r onto the facet plane and the ply angle is measured from it about the normal; a facet whose normal is within a registered angle of r is refused naming the element. Checks: the layup plate of F-428 meshed again with each facet's node order permuted (every start node, both directions that keep the normal) gives the displacement within 1e-12 relative and the ply stresses within 1e-10 of the unpermuted mesh when the reference is given; on facets whose first edge lies along r the results equal those without the reference bit for bit; the off-axis coupon of F-428 with the reference turned by theta gives the ply stresses and the Tsai-Hill failure stress of the coupon at angle theta within 1e-10; without the reference every result keeps its bits.

ADR 0937's clauses are kept as it read them: **c0** every limit registered; **c1** the optional reference and the
material axis 1 from its projection; **c2** the refusal of a facet within the registered angle (6 degrees) naming the
element; **c3** the permuted plate (the four cyclic shifts that keep the normal, and one mesh with mixed shifts) against
the unpermuted mesh; **c4** first edge along `r` bit for bit; **c5** the off-axis coupon with the reference turned;
**c6** without the reference every result keeps its bits.

The lead's decision of 2026-11-30 (in the brief, from ADR 0937's question 3, answered on the maintainer's standing
instruction of 2026-11-26): ADR 0937's checks are run again on main; the displacement and ply-stress limits of P1 to P3
are derived before the run from the element's own node-order spread on the same models and shifts without the
orientation code, the largest spread times 4, rounded up (ADR 0463's rule); every other row and every mutation as ADR
0937 registered them; Shell4's default bits unchanged; a P3 that misses its probed limit is recorded as a miss (F-1061
holds the non-uniform temperature case), with no amendment of the limits, as ADRs 0855, 0856 and 0874 did. Scope ADR 0937
names as not covered is not this work's.

## What was read

AGENTS.md, the rules (version 6) and the brief, each in full, first. ADR 0937 in full (its readings, arithmetic, design,
table of checks, mutation table, amendment 1, Addendum 1 with the diagnosis, its questions and the lead's answers). ADR
0463 lines 1 to 130 (the probe, the rule "4 times the largest probe value, rounded up to one significant figure" and its
table). ADR 0930 lines 1 to 40 and 195 to 210 (the form of an unamended re-run and its decision rule). The test files of
ADR 0937 on main: `crates/rcfd-fem/tests/sa_layup_orientation_f1038.rs` lines 1 to 360 in full and the heads and
assertion lines of its other tests, `crates/rcfd-fem/tests/sa_layup_orientation_f1038_bits.rs` lines 1 to 30 and 250 to
316, the committed patch `crates/rcfd-fem/tests/sa_layup_orientation_f1038.mutation.patch`. The library on main:
`crates/rcfd-fem/src/shell.rs` lines 55 to 125 (`reference_angle`, `check_reference`, `oriented_plies`), 270 to 365
(`facet`), 1160 to 1168, 1540 to 1626 (the two thermal loads of a model) and 1765 to 1778 (`check_shell_model`);
`crates/rcfd-fem/src/laminate.rs` lines 404 to 410. `git log f622503c..8c3cb972` on `crates/rcfd-fem/src`,
`crates/rcfd-core/src` and `crates/rcfd-linalg`: one commit, dd53291d, which changes the text of the refusal message
only, so the library that ADR 0937's numbers came from is the library on main. `scripts/process_report.py` (`checks_table`,
`sec_r`).

No external source is used: the probe and the rule are ADR 0463's, the models and other limits ADR 0937's.

### Arithmetic done beforehand

1. **Axes of a shifted facet.** `facet` (`shell.rs` lines 287 to 365) takes `e_3` from the cross product of the
   diagonals, `e_1` along the projected first edge and `e_2 = e_3 x e_1`. The facets of the PL1 plate (16 x 16 on the
   unit square) and of the strip (20 x 4 on 0.1 x 0.02) are axis-aligned squares in `z = 0`, listed counter-clockwise
   from the lower left corner (`grid` of the test file), so `e_3 = +z` exactly for every shift (ADR 0937 arithmetic 4) and
   a shift by one moves the first edge from `+x` to `+y`: `e_1` turns by `+90` degrees about `e_3`, a shift by `s` by `90 s`
   degrees.
2. **The same laminate without the orientation code.** With a reference, `oriented_plies` gives a facet the plies at
   `theta_k + phi`, `phi` the angle from `e_1` to the projection of `r` (ADR 0937 arithmetic 1). On the unshifted plate
   `phi_0 = 0` for P1 and P3 (`r = (1, 0, 0)`) and `phi_0 = 30` degrees for P2 (`r = (cos 30, sin 30, 0.2)`). On a facet
   shifted by `s`, `e_1` has turned by `90 s`, so the same fibres are at `theta_k + phi_0 - 90 s` degrees from the new `e_1`.
   A Layup block without a reference whose plies are given at those angles is therefore the same laminate on the same
   facets as the shifted mesh with the reference, built without any line of the orientation code (no
   `set_shell_orientation`; `oriented_plies` returns the plies as given). Its difference from the unshifted mesh is the
   element's own node-order spread on that model: the rounding of the element matrices formed in local axes turned by 90,
   180 or 270 degrees, amplified by the conditioning of the model (ADR 0937's diagnosis).
3. **Why not an isotropic block.** ADR 0937's diagnosis also measured an isotropic steel `Shell` block on the same mesh
   (`2.5e-13` to `9.4e-13` on the plate). That is a different stiffness (steel `G/E = 0.385` against the ply's `G12/E1 =
   0.16` and `E2/E1 = 0.4`), so its spread belongs to another model; the brief asks for "the same models". The probe of
   arithmetic 2 keeps the stiffness, the loads, the supports and the shifts and removes only the orientation code.
4. **The mixed shift.** A block has one ply list, so the mesh with facet `e` shifted by `e mod 4` needs, without the
   reference, four blocks (block `b` the facets with `e mod 4 = b`, plies at `theta_k + phi_0 - 90 b`). The probe compares
   it with the unshifted mesh split into the same four blocks (plies at `theta_k + phi_0`), so that the element order of
   the assembly is the same on both sides and only the node order differs. (Information only: the four unshifted blocks
   against one unshifted block differ by the order of assembly alone, `2.4e-13`, `1.1e-12` and `6.7e-10` on P1, P2, P3.)

## The probe (made before this registration; file and log in the scratch folder)

File `zz_f1038_probe.rs` and log `probe.log` in the scratch folder, run once on a `git archive` copy of 8c3cb972
(`probe-copy`), `cargo test -p rcfd-fem --release --test zz_f1038_probe -- --test-threads=1 --nocapture`. For each model
the probe ran the unshifted mesh twice (both differences 0: the run is deterministic), then the shifts 1, 2, 3 (one block)
and the mixed shift (four blocks against four blocks), each without a reference, with the plies of arithmetic 2, and the
two measures of ADR 0937's c3: displacement `max abs(u_p - u_0) / max abs(u_0)` over every unknown, ply stresses `max
abs(s_p - s_0) / max abs(s_0)` over every element, ply, face and component of `layup_response`. Measured (relative):

| Model | Measure | shift 1 | shift 2 | shift 3 | shift e mod 4 | largest |
|---|---|---|---|---|---|---|
| P1 plate, `[0/90/90/0]` | displacement | 2.2457e-13 | 5.7176e-12 | 5.4398e-13 | 4.0984e-12 | 5.7176e-12 |
| P1 plate, `[0/90/90/0]` | ply stresses | 3.3066e-13 | 5.8906e-12 | 6.8006e-13 | 4.1257e-12 | 5.8906e-12 |
| P2 plate, `[45/-45/0/90]` turned by 30 | displacement | 2.9791e-12 | 2.3781e-12 | 2.8349e-12 | 2.4013e-12 | 2.9791e-12 |
| P2 plate, `[45/-45/0/90]` turned by 30 | ply stresses | 2.9075e-12 | 2.5620e-12 | 2.7331e-12 | 2.6099e-12 | 2.9075e-12 |
| P3 heated strip, `[0/90]` | displacement | 9.1117e-10 | 1.7384e-10 | 5.6442e-10 | 8.9587e-11 | 9.1117e-10 |
| P3 heated strip, `[0/90]` | ply stresses | 3.9478e-12 | 4.2126e-11 | 1.5140e-10 | 4.4111e-12 | 1.5140e-10 |

## The rule and the probed limits (fixed here, before any run of a check)

The limit of a model and measure is **4 times the largest of its four probe values, rounded up to one significant
figure** (ADR 0463, section "The rule that gives the limits"; the factor is ADR 0463's, stated there and not chosen here).
Applied to the table above:

| Model and measure | largest probe value | 4 x largest | Registered value |
|---|---|---|---|
| P1 displacement | 5.7176e-12 | 2.287e-11 | **3e-11** |
| P1 ply stresses | 5.8906e-12 | 2.356e-11 | **3e-11** |
| P2 displacement | 2.9791e-12 | 1.192e-11 | **2e-11** |
| P2 ply stresses | 2.9075e-12 | 1.163e-11 | **2e-11** |
| P3 displacement | 9.1117e-10 | 3.645e-9 | **4e-9** |
| P3 ply stresses | 1.5140e-10 | 6.056e-10 | **7e-10** |

The ply-stress values replace the acceptance's `1e-10` as the brief says ("the displacement and ply-stress limits of P1
to P3 derived"): on P1 and P2 they are tighter than `1e-10`, on P3 looser. The estimates below are ADR 0937's measured
numbers of the same rows on the same library (dd53291d changed only a message); they were known when this was written,
and the limits are not chosen from them but by the rule above from the probe.

## Design

No library change. One new test file (owned), `crates/rcfd-fem/tests/sa_layup_orientation_probed_f1038.rs`, because no
test on main checks c3 against the probed limits: ADR 0937's P1 to P3 tests are ignored known-miss records with the limit
`1e-12` and are neither run nor edited. The new file copies the helpers of `sa_layup_orientation_f1038.rs` (`Checks`,
`grid`, `shifted`, `shell_model`, `ply_stresses`, `rel_diff`, `pl1_set_up`, `plate_run`, `strip_run`, `SHIFTS`) without a
change of model, load, support or measure, and has three tests that run ADR 0937's P1, P2, P3 rows and its negative
controls NP1, NP2 with the limits above:

- `pp1_layup_plate_with_permuted_facets_probed_limit` (PP1 and NP1),
- `pp2_angle_ply_plate_with_permuted_facets_probed_limit` (PP2 and NP2),
- `pp3_heated_strip_with_permuted_facets_probed_limit` (PP3).

Each row prints its value and `met` or `MISSED` before the test's one assertion (`Checks::finish`), as in ADR 0937.

## Checks

The registered run is made once, in release, with `CARGO_TARGET_DIR` under the scratch folder and `CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-fem --release --test sa_layup_orientation_probed_f1038 --test sa_layup_orientation_f1038 --test
   sa_layup_orientation_f1038_bits --no-fail-fast -- --test-threads=1 --nocapture` (every row below but DB2 and B1; ADR
   0937's three ignored records stay ignored and are not run),
2. `cargo test -p rcfd-fem --release --no-fail-fast --lib --test sa_laminate --test sa_laminate_default_bits --test
   sa_laminate_body --test sa_laminate_body_default_bits --test sa_laminate_body_default_bits_b --test
   sa_layup_centrifugal_first_moment_f709 --test si_shell_thermal --test si_shell_thermal_gradient_layup_bits` (DB2),
3. `cargo test -p rcfd-api --release --test baseline_hashes` (B1).

Lines on main 8c3cb972 of the tests that ADR 0937 registered and this run makes again (file
`crates/rcfd-fem/tests/sa_layup_orientation_f1038.rs` unless named): BT `bt_first_edge_along_the_reference_gives_the_bits`
line 360, assertion line 402; CO1 to CO3 `co_off_axis_coupon_with_the_reference_turned` line 441, assertion line 494; RF1
and RF2 `rf_a_facet_near_the_reference_is_refused_naming_it` line 551, assertion line 619; OR
`or_the_reference_is_set_read_and_refused_when_invalid` line 625, assertion line 683; SB
`sb_shell_blocks_with_a_reference_keep_their_bits` line 733, assertion line 756; DB1 `db1_layup_defaults_keep_their_bits`
of `sa_layup_orientation_f1038_bits.rs` line 254, assertions lines 312 and 313; B1 `crates/rcfd-api/tests/baseline_hashes.rs`
(`check`, line 94). The assertion of each Checks-based test is `Checks::finish`, line 52 of its file. PP1 to PP3, NP1 and
NP2 are in the new file (lines given in Addendum 1).

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| PP1 | c3 | ADR 0937's P1: the simply supported `[0/90]s` PL1 plate, `r = (1, 0, 0)`, shifts 1, 2, 3 and `e mod 4` against the unshifted mesh with `r`; displacement and ply stresses (`pp1_layup_plate_with_permuted_facets_probed_limit`) | `<= 3e-11`; `<= 3e-11` | ADR 0463's rule on this ADR's probe (P1 rows of the probe table) | `4.48e-12`; `4.49e-12` (ADR 0937 Addendum 1) | 6.7; 6.7 | code verification |
| PP2 | c3 | ADR 0937's P2: the same plate with `[45/-45/0/90]`, `r = (cos 30 deg, sin 30 deg, 0.2)`, the same shifts and measures (`pp2_angle_ply_plate_with_permuted_facets_probed_limit`) | `<= 2e-11`; `<= 2e-11` | ADR 0463's rule on this ADR's probe (P2 rows) | `1.64e-12`; `1.88e-12` (ADR 0937 Addendum 1) | 12; 11 | code verification |
| PP3 | c3 | ADR 0937's P3: the heated unsymmetric `[0/90]` strip (20 x 4, origin clamped, `dT = 10 K`), `r = (1, 0, 0)`, the same shifts and measures (`pp3_heated_strip_with_permuted_facets_probed_limit`) | `<= 4e-9`; `<= 7e-10` | ADR 0463's rule on this ADR's probe (P3 rows) | `1.06e-9`; `1.80e-10` (ADR 0937 Addendum 1) | 3.8; 3.9 | code verification |
| NP1 | c3 (negative control) | PP1's shift 1 without the reference against the unshifted mesh with it: ply stresses (in PP1's test) | `> 1e-2` | ADR 0937 NP1 (ADR 0496 a7) | `0.534` (ADR 0937) | 53 | code verification |
| NP2 | c3 (negative control) | PP2's shift 1 without the reference against the unshifted mesh with it: displacement (in PP2's test) | `> 1e-4` | ADR 0937 NP2 (ADR 0496 D1) | `5.68e-2` (ADR 0937) | 570 | code verification |
| BT | c4 | ADR 0937's BT, unchanged test | equal bits, each | the acceptance of F-1038 | equal (ADR 0937) | 1 | unchanged default output |
| CO1 | c5 | ADR 0937's CO1, unchanged test: ply stresses of the coupon with `r` turned by theta | `<= 1e-10` | the acceptance of F-1038; ADR 0496 a7 | `5.74e-14` (ADR 0937) | 1700 | code verification |
| CO2 | c5 | ADR 0937's CO2, same test: Tsai-Hill failure stress | `<= 1e-10` | the acceptance of F-1038; ADR 0496 a8 | `7.46e-14` (ADR 0937) | 1300 | code verification |
| CO3 | c5 | ADR 0937's CO3, same test: against the ply at theta | `<= 1e-10` | the acceptance of F-1038 | `0` (ADR 0937) | 1 | code verification |
| RF1 | c2 | ADR 0937's RF1, unchanged test | refused, naming the element, both | the acceptance of F-1038 | as stated | 1 | code verification |
| RF2 | c2 | ADR 0937's RF2, same test: refused at 5 degrees, accepted at 7 | as stated | ADR 0937 D3, arithmetic 6 | as stated | 1 | code verification |
| OR | c1 | ADR 0937's OR, unchanged test | as stated, each | the acceptance of F-1038 (c1); ADR 0937 D1 | as stated | 1 | code verification |
| SB | c1, c6 | ADR 0937's SB, unchanged test | equal bits, each | ADR 0937 D4; rule 3 | equal | 1 | unchanged default output |
| DB1 | c6 | ADR 0937's DB1, unchanged test, against the digests of e2943556 written in the file | equal digests, each | the acceptance of F-1038 (c6); rule 3 | equal | 1 | unchanged default output |
| DB2 | c6 | step 2 of the run, unedited files | 0 failed (ignored records stay ignored) | the acceptance of F-1038 (c6); rule 3 | 0 failed | 1 | unchanged default output |
| B1 | c6 | step 3 of the run | pass | rule 3 | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. c0 is this table with the probe table
and the rule above it.

Beside these, by rule 7, before the registered run: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem
--release --all-targets -- -D warnings`; after it: `cargo test -p rcfd-cli --release --test docs_site`, `python
scripts/roadmap_proposals.py check --start 1127 docs/roadmap/proposals/0940-F-1038.json` and `python
scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

The controls are NP1 and NP2 (a permuted mesh without the reference is another laminate, so PP1 and PP2 see a wrong
angle) and RF2's accepted side at 7 degrees. The probe's own control is its rerun (0 on each model).

ADR 0937's mutations MU1 to MU7, each run again, with the rows that must catch each (ADR 0937's lists with P1 to P3 read
as PP1 to PP3). "Caught" means at least one named row prints `MISSED` or its test panics at that row in the mutant's run;
for a row that missed in the registered run, caught means the mutant's value of that row is above 100 times its value in
the registered run.

| Id | Mutation (site, on main) | Must be caught by (at least one) |
|---|---|---|
| MU1 (committed patch of ADR 0937) | the sign of `phi` reversed in `reference_angle` (`shell.rs` line 77) | CO1, PP2 |
| MU2 | `layup_response` takes the block's plies, not `oriented_plies` (`laminate.rs` line 408) | CO1, PP1 |
| MU3 | `model_section` takes the block's plies (`shell.rs` line 1166) | CO1, PP2 |
| MU4 | `MIN_REFERENCE_ANGLE_DEGREES` 6 replaced by 0.6 (`shell.rs` line 59) | RF2 |
| MU5 | the two refusals removed from `check_shell_model` (`shell.rs` lines 1773, 1776) | RF2 |
| MU6 | `e_1` and `e_2` swapped in `reference_angle` (`shell.rs` line 77) | BT, CO1 |
| MU7 | `model_thermal_load_vector` takes the block's plies (`shell.rs` line 1624) | PP3 |

A mutation patch is already committed for F-1038 (ADR 0937's MU1,
`crates/rcfd-fem/tests/sa_layup_orientation_f1038.mutation.patch`, first line `# expect-fail: cargo test --release -p
rcfd-fem --target-dir target/mutation --test sa_layup_orientation_f1038 co_off_axis_coupon_with_the_reference_turned`, a
test that exists, is not ignored and runs), so by the brief none is added. It is checked to still apply to the head
(`git apply --check`), and its first line's command is run in the MU1 mutant.

The mutations are applied one at a time to one `git archive` copy of the branch head after the test commit, in the
scratch folder, made a git repository so that `git diff --stat` is shown before each mutant run and the source restored
(`git checkout -- .`) before the next; MU1 by `git apply` of the committed patch, MU2 to MU7 by the script `mutate.py` in
the scratch folder (one string replacement each, the count of matches checked). All are built in the copy's
`target/mutation`. For each, `cargo test -p rcfd-fem --release --target-dir target/mutation --test
sa_layup_orientation_probed_f1038 --test sa_layup_orientation_f1038 --no-fail-fast -- --test-threads=1 --nocapture` is run
once (ADR 0937's ignored records are not run; if a PP test has become an ignored record after the registered run, the new
file is run on its own with `--include-ignored` in the mutant instead). A mutant that does not compile is not a run and is
reported as such. Every committed `*.mutation.patch` under `crates/` is checked to still apply to the head.

## Size

Size (agent): done; 0; 0; 1; 110000

(Expected done: ADR 0937's numbers on the same library are inside the probed limits by factors 3.8 to 12, and its other
rows held. No further registration expected. No heavy run: the largest model is the 16 x 16 shell plate. One question
for the maintainer, of scope (the acceptance text). Bytes to read: the brief's reading list of 55008 and the test and
library sites above, about 110000.)

## Decision rule

- **done** for F-1038: every row PP1, PP2, PP3, NP1, NP2, BT, CO1, CO2, CO3, RF1, RF2, OR, SB, DB1, DB2, B1 holds in its
  registered run with no amendment of this registration; the defaults are bit-identical (SB, DB1, DB2, B1); each of MU1
  to MU7 is caught by a row it must be caught by; fmt and clippy clean.
- **partial**: otherwise, with SB, DB1, DB2, B1 met: a row or control missed (recorded as a miss with its number and
  cause; by rule 2 held as a `*_known_miss` record with its limit intact, which needs an amendment written after the run
  and before the edit, and the item stays partial; a PP3 miss is recorded so, F-1061 holding the non-uniform temperature
  case), a row not run, or a mutation not caught by a row it must be caught by.
- **todo**: SB, DB1, DB2 or B1 missed, or the tests could not be built or run.

## What is not covered

- Everything ADR 0937 names as not covered (reversed node orders, the case file and MCP tools of F-1039 to F-1041, a
  field of references, Shell3 layups, the output axes, the gradient load and the buckling of a layup with a reference).
- The probed limits hold for these three models and these shifts only; they do not show that the element is accurate to
  `1e-12` on other meshes, and they are not limits for other items (as ADR 0463 said of its own).
- Making the Shell4 element invariant to its node order (option (b) of ADR 0937 question 3, not taken by the lead), and the
  non-uniform temperature case (F-1061).

## Open questions for the maintainer

1. **The acceptance text of c3.** F-1038's acceptance still says "within 1e-12 relative" for the displacement, and this
   registration, on the lead's decision, measures against probed limits (`3e-11`, `2e-11`, `4e-9`). (a) The lead rewrites
   the displacement and ply-stress limits of c3 in the acceptance as "limits probed on the element's own node-order spread
   by ADR 0463's rule (ADR 0940)"; (b) keep the text and let the note say that ADR 0940 measures c3 against probed limits.
   Recommendation: (a), so that the acceptance and the check that decides it say the same thing. It changes the
   acceptance, so it is not taken here (rule 6).

## Addendum 1 (2026-11-30): results

No library line changed. Commits: 3ee3961a (this registration, alone), a99239f9 (the new test file
`crates/rcfd-fem/tests/sa_layup_orientation_probed_f1038.rs`: PP1 and NP1 in `pp1_layup_plate_with_permuted_facets_probed_limit`
line 247, assertion line 260; PP2 and NP2 in `pp2_angle_ply_plate_with_permuted_facets_probed_limit` line 264, assertion
line 277; PP3 in `pp3_heated_strip_with_permuted_facets_probed_limit` line 298, assertion line 307; `Checks::finish` line
43). Before the run: `python scripts/fmt_check.py rcfd-fem` clean, `cargo clippy -p rcfd-fem --release --all-targets -- -D
warnings` clean. The registered run, in release, each step once (logs `run1.log` to `run3.log` in the scratch folder):
step 1, 8 tests passed and ADR 0937's three records ignored (not run); step 2, 0 failed; step 3, 3 passed, 1 ignored. No
amendment; no test, limit or golden changed.

| Id | Limit | Measured | Met |
|---|---|---|---|
| PP1 displacement, shifts 1, 2, 3, e mod 4 | `<= 3e-11` | `2.2457e-13`, `4.4837e-12`, `1.7716e-13`, `3.1688e-12` | yes |
| PP1 ply stresses, same shifts | `<= 3e-11` | `3.3066e-13`, `4.4942e-12`, `3.0451e-13`, `3.2271e-12` | yes |
| PP2 displacement, same shifts | `<= 2e-11` | `9.4164e-13`, `6.0434e-13`, `1.6422e-12`, `1.0799e-12` | yes |
| PP2 ply stresses, same shifts | `<= 2e-11` | `1.2051e-12`, `7.2901e-13`, `1.8804e-12`, `1.2451e-12` | yes |
| PP3 displacement, same shifts | `<= 4e-9` | `9.1117e-10`, `8.4082e-11`, `1.0619e-9`, `6.6014e-11` | yes |
| PP3 ply stresses, same shifts | `<= 7e-10` | `3.9478e-12`, `4.9205e-11`, `1.7988e-10`, `9.2930e-11` | yes |
| NP1 (ply stresses without the reference, shift 1) | `> 1e-2` | `0.534` | yes |
| NP2 (displacement without the reference, shift 1) | `> 1e-4` | `5.68e-2` | yes |
| BT | equal bits | equal, nine of nine | yes |
| CO1 (15, 30, 45, 60 degrees; both `r`) | `<= 1e-10` | `2.74e-14`, `4.19e-14`, `3.67e-14`, `5.74e-14` | yes |
| CO2 | `<= 1e-10` | `2.81e-14`, `5.27e-14`, `4.55e-14`, `7.46e-14` | yes |
| CO3 | `<= 1e-10` | `0` at every angle | yes |
| RF1 | refused, naming | elements 1 and 0 named | yes |
| RF2 | refused at 5, accepted at 7 | nine of nine | yes |
| OR | as stated | 22 of 22 rows | yes |
| SB | equal bits | equal, four of four | yes |
| DB1 | equal to the base digests | nine of nine | yes |
| DB2 | 0 failed | 0 failed (`--lib` 17, `sa_laminate` 9, `sa_laminate_body` 6, the five others 1, 1, 1, 3, 4, `si_shell_thermal_gradient_layup_bits` 1; ignored records not run) | yes |
| B1 | pass | 3 passed, 1 ignored | yes |

The numbers of PP1 to PP3 equal ADR 0937's P1 to P3 to the digits printed (same library), as the registration expected;
the largest ratio of a measured value to its probed limit is 0.27 (PP3 displacement, shift 3), and to the probe's largest
value 1.17 (PP3 displacement, shift 3: `1.06e-9` against `9.11e-10`), within the factor 4 of ADR 0463's rule.

### Mutations

Run once each on one `git archive` copy of a99239f9 in the scratch folder (`MU1.log` to `MU7.log`; `git diff --stat`
shows one file changed for each; every mutant compiled; the copy is deleted). Every committed `*.mutation.patch` under
`crates/` (149) applies to the head (`git apply --check`).

| Id | Caught by | Named but not catching |
|---|---|---|
| MU1 (committed patch) | CO1 and CO3 (`0.5` to `1.0` at every angle); the patch's command failed (exit 101) | PP2 (a sign error of `phi` is self-consistent under shifts of 90 degrees, as in ADR 0937) |
| MU2 | CO1, CO2, CO3 (`0.086` to `2.3`), PP1 ply stresses (`0.534`), PP2 (`1.58`), PP3 (`3.29`) | none |
| MU3 | CO1, CO2 (`0.14` to `1.56`), PP1 (`3.1e-4` to `0.32`), PP2 (`0.084` to `0.38`), PP3 (`1.1` to `3.6`) | none |
| MU4 | RF2 (six refusal rows return `Ok`) | none |
| MU5 | RF2 (the four Shell-block refusal rows) | none |
| MU6 | BT (nine of nine), CO1 (also NP1, `7.9e-13`) | none |
| MU7 | PP3 (displacement `0.18`, ply stresses `0.22`) | none |

Every mutation was caught by a row it must be caught by.

### Deviations and what was not run

None of the registered steps deviated. Not run, as registered: ADR 0937's three known-miss records (they stay ignored
with the limit `1e-12`). After the run: `cargo test -p rcfd-cli --release --test docs_site`, `python
scripts/roadmap_proposals.py check --start 1127 docs/roadmap/proposals/0940-F-1038.json` and `python
scripts/process_report.py --check`, whose results are in the report to the lead.

### Actual size

Size (actual): done; 0; 0; 1; 115000

### Decision

**done** by the registered rule: every row PP1, PP2, PP3, NP1, NP2, BT, CO1, CO2, CO3, RF1, RF2, OR, SB, DB1, DB2, B1
held in its registered run with no amendment; the defaults are bit-identical (SB, DB1, DB2, B1); each of MU1 to MU7 was
caught by a row it must be caught by; fmt and clippy clean. c3 holds against the limits probed on the element's own
node-order spread; against the acceptance's literal `1e-12` it still misses, which is open question 1.

### Open questions for the maintainer

Question 1 of the registration stands as written there (the acceptance text of c3; recommendation (a)).

## For the lead: roadmap entries

> Status: done.

> Note: ADR 0940, 2026-11-30, done: ADR 0937's checks run again on main with no amendment and no library change; the permuted-facet rows of the F-428 plate, the angle-ply plate and the heated strip meet limits probed on Shell4's own node-order spread without the orientation code (4 x largest, ADR 0463's rule: 3e-11, 2e-11, 4e-9 displacement; measured at most 4.48e-12, 1.64e-12, 1.06e-9); coupon, refusal, first-edge, setter and all default-bit rows met; seven of seven mutations caught.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): the question: option (a), the acceptance of F-1038 now names the probed limits.

Merged at ba341b32.
