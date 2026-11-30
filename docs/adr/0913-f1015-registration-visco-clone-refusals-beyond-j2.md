# ADR 0913: F-1015 registration: refusal rows for the models the viscoelastic clone check guards beyond J2

Status: **REGISTERED 2026-11-30, written before any code of F-1015 and before any run of its checks.** Before this text
nothing of F-1015 was written, compiled or run: the files under "What was read" were read, and the expected outcomes below
come from reading the code on main, not from a run. Results go in the addenda at the end; nothing above them is changed
after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1015-visco-clone-refusals.md` ([the brief](briefs/f1015-visco-clone-refusals.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1015-visco-clone-refusals`,
at the brief's commit 8c1ff2d9 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1015-visco-clone-refusals-scratch`. F-1015 was entered on the answer (b) to the question of
[ADR 0898](0898-f582-registration-adr-0495-checks-run-unamended.md), taken on the maintainer's standing instruction of
2026-11-26 (go with the recommended option always); the clone check it guards is that of
[ADR 0495](0495-f582-registration-viscoelastic-material-in-the-damped-modes-at-a-reference-frequency.md) D1.

## The item

The acceptance of F-1015 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The damped modes at a reference frequency refuse, each by its key, a model with a viscoelastic material beside a Beam2 block, beside an orthotropic material on another set and beside a tabulated material on another set, as the clone check of ADR 0495 does on main; each row fails under ADR 0898's MU7; no library change; every default unchanged.

Its clauses, numbered here: c0 every limit registered; c1 a viscoelastic material beside a Beam2 block is refused by its
key; c2 beside an orthotropic material on another set, refused by its key; c3 beside a tabulated material on another
set, refused by its key; c4 each of the rows c1 to c3 fails under ADR 0898's MU7; c5 no library change; c6 every default
unchanged.

**What "by its key" means here.** The clone check is `model.check_supported()` on the storage clone (`damped.rs` lines
582 to 587 on 8c1ff2d9), which reaches `check_elements(false, false, false, false)` of `model.rs` (lines 1408 to 1528).
Its refusals are `FemError::NotYetSupported { item, variant, location, package }`; the key of a refusal is these four
fields, each compared for equality (the location in full, not as a substring, so that a later refusal of the same kind
by another routine, as ADR 0898's run found for the shell rows under MU7, does not pass the row). The three keys on main,
by reading the code:

- c1: a Hex8 block 0 and a Beam2 block 1: `model.rs` line 1439 to 1446, item `element kind`, variant `Beam2`, location
  `block 1`, package `rcfd_fem::beam::FOLLOW_UP`. The block loop runs before the material loop, so the Beam2 block is
  refused whatever the materials.
- c2: the viscoelastic material on set `left` (material 0, an isotropic elastic material in the clone) and an
  orthotropic material on set `right` (material 1): line 1518 to 1525, item `material`, variant `Orthotropic`, location
  `material 1, element set 'right'`, package `rcfd_fem::mat_ortho::FOLLOW_UP`.
- c3: as c2 with a tabulated material on `right`: the same lines, variant `Tabulated`, the same location and package.

Nothing before the clone check refuses these models on main: `validate` (they are valid models), `check_own_frequency`
(no own-frequency option) and `viscoelastic_reference` (the material of set `left` has an isotropic base, and a reference
frequency is given). Under ADR 0898's MU7 the clone check is skipped for a model with a viscoelastic material, and the
next check of these kinds is `modal_analysis` (`modal.rs` line 203, `check_supported_with_materials`), which takes Beam2,
the orthotropic and the tabulated material; so under MU7 each model either solves or is refused later by another
routine with another key, and each row fails.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0898 in full (its form, MU7's text, its
question 1 and the lead's answer). On 8c1ff2d9: `crates/rcfd-fem/tests/sa_damped_visco.rs` lines 1 to 240 and 530 to
614 (the `Checks` helper, `not_yet`, the rods, the RF rows (vi) and (vii)); `crates/rcfd-fem/src/damped.rs` lines 500 to
800 (`viscoelastic_reference`, `damped_modes` to the quadratic solve); `model.rs` lines 263 to 345 (the orthotropic,
tabulated and viscoelastic constructors), 630 to 645 and 1350 to 1603 (`check_elements` and the `check_supported*`
family); `modal.rs` lines 190 to 215; `mat_ortho.rs` lines 185 to 200 (`is_point_material`); the beam model builders of
`sa_amg_structural.rs` (lines 200 to 245) and `sa_beam_opt_ins_default_f672.rs` (lines 720 to 790), for the form of a
Beam2 block with its property; `sa_mat_table.rs` lines 150 to 165 (a tabulated material); the committed patch
`sa_damped_visco.mutation.patch` and `verify_patch` of `scripts/push_main.py`; the tolerance table
[tolerances.md](../process/tolerances.md); ADR 0909 lines 1 to 40 and the proposal file `0909-F-654.json`, for the form;
the roadmap entry of F-1015 (by a script).

No arithmetic was done: every row is an exact comparison.

## Design

No library change. One new test file, `crates/rcfd-fem/tests/sa_damped_visco_clone_refusals.rs`, with one test
`f1015_clone_refusals`, which prints every row with its value and `met` or `MISSED` and fails at its end if any row
missed (the `Checks` form of `sa_damped_visco.rs`, copied, since that file is not touched). Its models, fixed here:

- The viscoelastic material V: the standard solid of `sa_damped_visco.rs` rod B (base `E0 = 2e9` Pa, `nu = 0.3`,
  `rho = 1200`, one term with shear weight 0.15, bulk weight 0.05 and `tau = 1/omega_c` of rod B), no shift. The reference
  frequency is rod B's `omega_c`, no temperature; `DampedOptions::new(2)`.
- The solid: `hex_box([0; 3], [1.0, 0.05, 0.05], [4, 1, 1])`, the three components of node set `xmin` held at 0.
- M-B (c1): the solid's nodes and Hex8 block, then three Beam2 nodes at (2, 0, 0), (2.5, 0, 0), (3, 0, 0) (no node shared
  with the solid) as block 1 with two elements, the section `BeamSection::new(0.012, 3e-6, 5e-6, 4e-6, 0.85, 0.75)` and
  orientation (0, 0, 1) of `sa_amg_structural.rs`; element set `solid` (elements 0 to 3) carries V, set `beam` (4 and 5)
  the isotropic elastic base of V; node set `beam_root` (the node at x = 2) has its six components held.
- M-O (c2): the solid with element sets `left` (0, 1) carrying V and `right` (2, 3) carrying the orthotropic material of
  RF (vi) of `sa_damped_visco.rs` (moduli 1.4e11, 1e10, 1e10; ratios 0.3, 0.3, 0.45; shear moduli 5e9, 5e9, 3.5e9;
  density 1600; fixed axes of the identity).
- M-T (c3): as M-O with `right` carrying `Material::tabulated` of V's isotropic base with temperatures 293 and 693 and the
  column `e` of 2e9 at both.
- M-N1 (control): as M-O with `right` carrying V's isotropic base. M-N2 (control): the solid alone with `all` carrying V.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit that adds the test file and the mutation patch:

1. T-1: `cargo test -p rcfd-fem --release --test sa_damped_visco_clone_refusals -- --nocapture`.
2. T-2: `cargo test -p rcfd-fem --release --test sa_damped_visco` (the existing test of ADR 0495, which holds the RF rows
   of the same entry).
3. L: `cargo test -p rcfd-fem --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.

Margins are 1 for every row: each is an exact comparison.

| Id | Clause | Check (test `f1015_clone_refusals` unless named) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| RB | c1 | `damped_modes(M-B, reference omega_c)` | `Err(NotYetSupported)` with item `element kind`, variant `Beam2`, location `block 1`, package `beam::FOLLOW_UP`, each equal | the acceptance ("refuse, each by its key ... as the clone check of ADR 0495 does on main"); ADR 0495 D1 | as the limit (reading of `model.rs` 1439 to 1446) | 1 | code verification |
| RO | c2 | `damped_modes(M-O, reference omega_c)` | item `material`, variant `Orthotropic`, location `material 1, element set 'right'`, package `mat_ortho::FOLLOW_UP`, each equal | as RB | as the limit (`model.rs` 1518 to 1525) | 1 | code verification |
| RT | c3 | `damped_modes(M-T, reference omega_c)` | as RO with variant `Tabulated` | as RB | as the limit | 1 | code verification |
| MK | c4 | RB, RO and RT on the MU7 mutant (below) | each prints `MISSED`, or the test stops inside that row's call | the acceptance ("each row fails under ADR 0898's MU7") | each fails (`modal_analysis` takes the three models) | 1 | code verification |
| S1 | c5 | `git diff 8c1ff2d9 --stat -- crates` at the end lists only `crates/rcfd-fem/tests/sa_damped_visco_clone_refusals.rs` and `crates/rcfd-fem/tests/sa_damped_visco_clone_refusals.mutation.patch` | as stated | the acceptance ("no library change"); rule 3 | as stated | 1 | unchanged default output |
| G1 | c6 | `baseline_hashes` passes; the file unchanged | passes | the acceptance ("every default unchanged"); rule 3; tolerance table, "Bit-identity of default output" | passes | 1 | unchanged default output |
| L | c6 | `cargo test -p rcfd-fem --release --lib` | passes | rule 7 | passes (17 passed, 1 ignored in ADR 0898's run) | 1 | unchanged default output |
| T-2 | c6 | `sa_damped_visco`, every test that is not ignored | passes | ADR 0898 T-1 | passes | 1 | unchanged default output |

Clause c0 is this table. No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` on the
proposal file only, and `python scripts/process_report.py --check`. Each is made once; an output already shown is not
made again.

## Negative controls and planned mutations

Controls, in `f1015_clone_refusals`, with their expectations (they show that the refusal comes from the block or the
material the row names, and that the key comparison tells keys apart):

| Id | Check | Expected | Estimate |
|---|---|---|---|
| NC1 | `damped_modes(M-N1, reference omega_c)` | `Ok`, at least one root, every root finite | as expected |
| NC2 | `damped_modes(M-N2, reference omega_c)` | `Ok`, at least one root, every root finite | as expected |
| NC3 | RB's result compared with RB's key but package `mat_ortho::FOLLOW_UP` | the comparison is false | false |
| NC4 | RO's result compared with RT's key (variant `Tabulated`) | the comparison is false | false |

A control that does not come out as expected is a miss of that row, held as the rows are.

The mutations, each an exact text replacement of a single occurrence in a library file of 8c1ff2d9:

| Id | Mutation (site) | Must be caught by |
|---|---|---|
| MU7 (committed, rule 16) | ADR 0898's MU7, `damped.rs` lines 585 to 587: `} else {` / `model.check_supported()?;` / `}` becomes `} else if visco.is_none() {` / `model.check_supported()?;` / `}` | each of RB, RO and RT (row MK; c4) |
| MB | `model.rs` line 1444: `package: crate::beam::FOLLOW_UP,` becomes `package: crate::shell::FOLLOW_UP,` (the Beam2 refusal under another key) | RB |
| MO | `mat_ortho.rs` line 195, the body of `is_point_material`: the pattern `Material::Orthotropic { .. }` and the pattern bar after it are removed, so that the `matches!` keeps `Material::Tabulated { .. }` only | RO |
| MT | the same line: the pattern bar and the pattern `Material::Tabulated { .. }` after it are removed, so that the `matches!` keeps `Material::Orthotropic { .. }` only | RT |

MU7 is committed as `crates/rcfd-fem/tests/sa_damped_visco_clone_refusals.mutation.patch` (made with `git diff`), first
line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_damped_visco_clone_refusals
f1015_clone_refusals`, on one line in the file.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the test
commit) in the scratch folder, with a git repository made there, the source restored before the next and the change
checked with `git diff --stat` in the copy before each run (one changed file) and after each restore (empty), all built in
the copy's `target/mutation`. The unmutated copy is run first. For each mutation, once: `cargo test -p rcfd-fem --release
--target-dir target/mutation --test sa_damped_visco_clone_refusals -- --nocapture`; the rows that print `MISSED`, the
failed assertion and any panic are recorded. A mutation is caught by a row if that row prints `MISSED`, or if the test
stops inside that row's call before the row prints. MU7 is applied by `git apply` of the committed patch, and its first
line's command is that run. A mutant that does not compile is not a run and is reported. Every committed
`crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 1; 0; 110000

(Expected done: the three refusals are on main by reading, and MU7 removes the only call that makes them. One heavy run:
the first release build of `rcfd-fem` and `rcfd-api` in a fresh target folder, and the mutants' builds in the copy. No
question for the maintainer expected beyond scope. Bytes to read: the reading list 41563 and the code read above.)

## Decision rule

- **done** for F-1015 (the brief's rule): every clause c1 to c6 holds in its single registered run with no amendment of
  this registration (RB, RO, RT, MK, S1, G1, L, T-2 met); NC1 to NC4 as expected; the defaults bit-identical (G1); and each
  of MU7, MB, MO and MT caught as the mutation table requires.
- **partial**: otherwise: a row missed (recorded as a miss with its value and cause, held by rule 2 with its limit intact
  through an amendment), a row met only after an amendment, a row not run, or a mutation not caught as required.
- **todo**: the checks could not be run (the new test does not compile against main's library).

## Open questions for the maintainer

1. **Shell blocks without the shells option, and supports, beside a viscoelastic material.** The clone check also
   refuses a Shell4 or Shell3 block when the shells option is off, and an elastic support while its package is pending
   (`check_supports`); the acceptance names neither. ADR 0798's X3 covers the shell case with the option, where ADR 0898
   found the refusal made again, later, by the element routines. Options: (a) leave them out, the acceptance being the
   three models ADR 0898 named; (b) a follow-up item with rows for those models by their keys. Recommended: (a), taken on
   the maintainer's standing instruction of 2026-11-11 (take the recommendation): the shell model is still refused under
   MU7 by another routine, and no support kind is pending on main, so neither can reach the solve wrongly today.

## What is not covered

- The shell and support refusals of question 1.
- Any check of the damped modes' numbers: those are ADR 0495's and ADR 0898's.
- The whole crate's integration tests (rule 7; the lead's push script and the full run do them).

## Addendum 1: results (2026-11-30)

Commits: the registration f907d701 (alone); the test file and the committed mutation MU7, af5d0e97; this addendum with
the proposal file. No library file changed, and nothing was amended. Before the test commit the new file was compiled
once (`cargo test ... --no-run`, no test run) and formatted with `rustfmt`. The registered runs T-1, T-2, L and G1, with
fmt and clippy, were made once each at af5d0e97 by one script (log `f1015-visco-clone-refusals-scratch/run1.log`).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| RB | refused, key (`element kind`, `Beam2`, `block 1`, ADR 0417's package) | `element kind Beam2 (block 1) is not supported yet: it is added by a follow-up of ADR 0417` | yes |
| RO | refused, key (`material`, `Orthotropic`, `material 1, element set 'right'`, ADR 0452's package) | `material Orthotropic (material 1, element set 'right') ... a follow-up of ADR 0452` | yes |
| RT | as RO with `Tabulated` | `material Tabulated (material 1, element set 'right') ... a follow-up of ADR 0452` | yes |
| MK | RB, RO and RT each fail under MU7 | RB failed (accepted, 3 roots); RT failed (refused by another key, `temperature`); **RO did not fail** (refused with the same key) | **no** (RO) |
| S1 | only the test file and the patch | `git diff 8c1ff2d9 --stat -- crates`: `sa_damped_visco_clone_refusals.rs` (238 lines) and `sa_damped_visco_clone_refusals.mutation.patch` (14 lines) | yes |
| G1 | passes | 3 passed, 1 ignored (its own); the file unchanged | yes |
| L | passes | `rcfd-fem --lib` 17 passed, 1 ignored (its own) | yes |
| T-2 | passes | `sa_damped_visco` 1 passed (`f582_checks`) | yes |

| Control | Expected | Measured | As expected |
| --- | --- | --- | --- |
| NC1 | accepted, roots finite | accepted, 2 roots, finite | yes |
| NC2 | accepted, roots finite | accepted, 2 roots, finite | yes |
| NC3 | comparison false | false | yes |
| NC4 | comparison false | false | yes |

T-1: 1 passed. `python scripts/fmt_check.py rcfd-fem`: 388 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem
--release --all-targets -- -D warnings`: exit 0. All 128 committed `*.mutation.patch` files apply to the branch head
(`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of af5d0e97 with a git repository made in it, `mutate.py` in the scratch folder,
target `target/mutation` in the copy; `git diff --stat` showed one changed line of the named file before each run and an
empty diff after each restore; every mutant compiled; the unmutated copy passed first; each run once; logs `mut_*.log`;
the copy's `target/mutation` deleted afterwards):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| MU7 (committed; the patch's own command, exit 101) | each of RB, RO, RT | RB (`accepted, 3 roots`) and RT (`key 'temperature': material 1, element set 'right': a Tabulated material needs the model's temperature field`); **not RO** (met: the same key) | **no** (RO) |
| MB Beam2 refusal under the shell package | RB | RB (`... a follow-up of ADR 0432`) | yes |
| MO Orthotropic dropped from `is_point_material` | RO | RO (`accepted, 2 roots`) | yes |
| MT Tabulated dropped from `is_point_material` | RT | RT (refused by another key: `element 2: material Tabulated (the element-constant elasticity matrix) ...`) | yes |

**The miss of MK for RO, diagnosed.** Under MU7 the orthotropic model passes `modal_analysis` (its
`check_supported_with_materials` takes the per-point materials) and is then refused by `stiffness_with` at `damped.rs`
line 687, whose entry check `check_elements_supported_with_structures` (`assemble.rs` line 188) is `check_elements(true,
true, false, false)`: the per-point materials are refused there with the same item, variant, location and package as by
the clone check. For this model MU7 is therefore equivalent, as ADR 0898 found it for J2 (refused again by
`modal_analysis`): no model with an orthotropic material on another set reaches the solve under MU7, so no row of any
test can fail. The reading before the run named `modal_analysis` as the next check and missed this later one. The row's
limit on main is met; the miss is in the mutation table only, so there is no `*_known_miss` test to add (rule 2 holds the
limit, which is not changed). The Beam2 model, by contrast, reaches the solve under MU7 and returns 3 roots: the clone
check is its only guard, and RB now catches its removal.

**Deviations.** None. No check was run more than once; no limit, test or golden was changed.

What was not run: nothing registered was left out. `cargo test -p rcfd-cli --release --test docs_site`, `python
scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are run after this addendum is
written, and their results are in the report to the lead.

Size (actual): partial; 0; 2; 2; 135000

(Two heavy runs: the fresh release build of the worktree and that of the mutation copy.)

**Decision by the registered rule: partial.** Every row on main holds in its single registered run with no amendment;
NC1 to NC4 as expected; the defaults bit-identical (G1, L, T-2, S1); MB, MO and MT caught as required; but MU7 is not
caught by RO, so clause c4 is not met for the orthotropic row.

### Open questions for the maintainer

1. **Clause c4 for the orthotropic row.** The acceptance asks each row to fail under MU7; for the orthotropic model no
   row can, because `stiffness_with` repeats the refusal with the same key. Options: (a) amend the acceptance of F-1015
   so that a row whose refusal a later check repeats with the same key, named in the ADR, counts MU7 as equivalent for
   it (as ADR 0898 did for J2), and set F-1015 done on this run, with no new registration; (b) keep F-1015 partial with
   this gap, nothing more to do; (c) a library change that makes the clone check the only refusal of the per-point
   materials on this path, against the clause "no library change". Recommended: (a); the run already shows what it
   would record (RB and RT fail under MU7, RO refused with the same key at line 687). It changes the item's acceptance,
   so it is not taken here (rule 6).
2. **Shell blocks without the shells option, and supports**: as registered (question 1 above), taken as option (a);
   not reopened.

## For the lead: roadmap entries

> Proposed status: partial.

> ADR 0913, 2026-11-30, partial: new rows refuse by their key a viscoelastic material beside a Beam2 block, an orthotropic and a tabulated material on another set, all met on main with no library change and the defaults unchanged; under ADR 0898's MU7 the Beam2 row fails (the model solves, 3 roots) and the tabulated row fails (another key), but the orthotropic row cannot fail, as stiffness_with repeats its refusal with the same key; MB, MO, MT caught.

> Gap: Under ADR 0898's MU7 the orthotropic row of ADR 0913 does not fail: stiffness_with (damped.rs line 687) repeats the per-point material refusal with the same key, so MU7 is equivalent for that model, as for J2. The acceptance's clause that each row fails under MU7 is not met for it; ADR 0913 question 1 asks whether to amend it.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1: option (a), in the form the re-run rule allows. A short follow-up registration under F-1015 (rule 13) declares MU7 equivalent on the orthotropic row before its run, with the reason found here, and runs the rows again; this run stays partial. Question 2: option (a), as the agent took it.

Merged at 74e925e7.
