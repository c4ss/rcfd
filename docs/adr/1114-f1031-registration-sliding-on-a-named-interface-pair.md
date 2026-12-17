# ADR 1114: F-1031 registration: [mesh.sliding] on a named interface pair of mesh.interfaces

Status: **REGISTERED 2026-12-16, written before any code of F-1031 and before any run of its checks.** Before this text
nothing of F-1031 was compiled or run: the files under "What was read" were read, the branch was at 6eb34d412 (the brief's
commit, the fixed base of this work, which stacks this branch on F-1030's unmerged work at e7ee5021f), and the free commit
memory was 42 GB. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1031-sliding-named-interface.md` ([the brief](briefs/f1031-sliding-named-interface.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1031-sliding-named-interface`,
based on 6eb34d412. Scratch folder `E:/projects/cfd/w49i-work/f1031-sliding-named-interface-scratch`, with
`CARGO_TARGET_DIR` its `target`, `CARGO_BUILD_JOBS=2`, and `TMP` and `TEMP` its folder `tmp`.

Size (agent): partial; 1; 0; 2; 220000

## The item

The acceptance of F-1031, read from `docs/roadmap.json` by a script, in clauses:

- **a1** `[mesh.sliding]` takes an optional `interface = <name of mesh.interfaces>` and turns that pair's rotor block about
  its axis.
- **a2** The checks of `crates/rcfd-api/src/sim/sliding.rs` that compare `mesh.generator` with `GENERATOR` and
  `SECTOR_GENERATOR` become a check that the mesh provides an interface pair, which the two annulus generators provide under
  fixed names, so every existing sliding case gives bit-identical results and a refused generator case keeps its message
  bytes.
- **a3** The generator's mesh written to a file and run through `interface =` gives the generator case's sliding run, over
  at least one full cell pitch, within a limit registered before the run.
- **a4** Laminar as F-303; the sector form stays generator-only unless the registration extends it (this one does not:
  the sector half is F-1092, as the brief says).
- **a5** The schema golden gains only the new keys; that golden edit is additive and needs the maintainer's approval.
- **a6** Every limit not stated is registered before the run; every new key is optional, a case without it keeps its bits
  and its case hash, and generator meshes give identical results.

Dependencies: F-303 is partial (its known miss NA2c stands; the brief says to build on the sliding path as it is) and
F-1030 is in this tree unmerged at e7ee5021f, its gate run not yet read (the brief).

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. The roadmap entries of F-1031, F-1030,
F-303 and F-1092 (by a script). [ADR 0932](0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md)
lines 150 and 189 to 192 (the key `sliding-on-named-interface`). [ADR 1111](1111-f1030-registration-mesh-interfaces-frozen-join-by-case-key.md)
in full (F-1030's registration and its Amendment 1).

At 6eb34d412: `crates/rcfd-api/src/sim/sliding.rs` in full; `crates/rcfd-api/src/mesh_interfaces.rs` in full (F-1030:
`schema`, `check`, `names`, the private `block` split of lines 132 to 203, the private `join_one` of lines 205 to 308,
`apply`); `crates/rcfd-api/src/sim.rs` lines 98 to 107 (`get_v`), 440 to 810 (`cylindrical_interface_mesh`,
`cylindrical_interface_blocks`, `sliding_blocks`, `sliding_sector_pair`, `build_mesh`, `build_untransformed_mesh`, whose
file branch ends in `periodic_pairs::apply` then `mesh_interfaces::apply`); `crates/rcfd-mesh/src/sliding.rs` lines 1 to
160 (`SlidingInterface::cylindrical(rotor, rotor_patch, stator, stator_patch, origin, axis, tol)` with any axis and origin;
`mesh_at` turns the rotor about that axis and joins by `join_non_conformal_cylindrical`); `crates/rcfd-fv/src/sliding.rs`
`rotor_wall_conditions` (the wall velocity `omega_w * axis x (x - origin)` from the step's own axis and origin);
`crates/rcfd-mesh/src/mesh.rs` `add_cell_zone` (adds or replaces); `crates/rcfd-core/src/settings.rs` lines 170 to 182
(`hash_omit_default`, ADR 0156 D6), 552 to 575 (`content_hash`), 640 to 675 (`remove_named`, `names`);
`crates/rcfd-api/src/rotor_rules.rs` lines 165 to 195 (the rotor rules of `[mesh.sliding]` assume +z through the origin);
`crates/rcfd-api/tests/sliding_case_f303.rs` lines 1 to 150 and 660 to 739 (the NA case text, E1);
`crates/rcfd-api/tests/sliding_sector_case_f711.rs` lines 1 to 80; `crates/rcfd-api/tests/sliding_planar_case_f729.rs`
lines 1 to 80; `crates/rcfd-api/tests/mesh_interfaces_f1030.rs` lines 1 to 632 (F, `two_blocks`, K1, K2 and its leaf
walk); `crates/rcfd-api/tests/case_schema_page.rs` test names; `docs/case-schema.md` lines 560 to 615;
`.github/workflows/gate.yml` lines 10 to 30 and its steps (no `npm`); `docs/process/tolerances.md` rows 15 to 24.

**The base run.** The brief names run 49646095945 at c7260ba40 as the base. ADR 1111 read its four shards' test logs:
failed tests `b_m_the_record_of_main` (shard 1), `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn` and
`z3c_solid_files_accepted_and_no_violation` (shard 3), `z3c_solid_files_accepted_and_no_violation` (shard 4). They are
read again from the run's artifacts when this work's run is read.

**Arithmetic.** The mesh of the registered run is F-303's NA mesh (`sliding_case_f303.rs` lines 28 to 70): rotor 144 x 8
x 1 cells (r 1.0 to 1.5), stator 120 x 8 x 1 (r 1.5 to 2.0), lz 0.1, 2112 cells; its dt 0.00545415391248228 s at
angular_velocity 1 rad/s is the rotor pitch 2 pi / 144 over 8. The larger cell pitch is the stator's, 2 pi / 120 =
0.0523599 rad; 10 steps turn the rotor 0.0545415 rad, more than one full stator pitch (and more than one rotor pitch,
0.0436332). No outside source: the split is a renumbering of the cells, faces and points of a mesh, and the sliding
interface is the library's own (ADR 0216, ADR 0637). No reference value is cited (rule 4).

## Design

**D1. The key.** `mesh.sliding.interface`, a string, default empty, `hash_omit_default` (ADR 0156 D6), appended as the
last field of the `[mesh.sliding]` object. A case that writes `[mesh.sliding]` without it keeps its case hash; a case
without the table never holds it (the table is optional).

**D2. The pair the mesh provides** (`provided(case)` in `sliding.rs`), which replaces every comparison of
`mesh.generator` with `GENERATOR`, `SECTOR_GENERATOR` and `PLANAR_GENERATOR` in `check` and `new_sliding`:

| Case | Provided |
|---|---|
| `mesh.source = "file"`, `interface` empty | none (refused as today, at `mesh.source`, same bytes) |
| `mesh.source = "file"`, `interface = <n>` | the named pair `<n>` of `mesh.interfaces` |
| generator `annulus_3d_cylindrical_interface` | the annulus pair, fixed name `rotor` |
| generator `annulus_3d_sector_cylindrical_interface` | the sector pair, fixed name `rotor` |
| generator `box_2d` | the planar pair, fixed name `rotor` |
| any other generator | none (refused as today, at `mesh.generator`, same bytes) |

The fixed name is `rotor`, the cell zone each of these generators makes for its moving block. On a generator case
`interface` empty or `rotor` is that pair; any other name is refused at `mesh.sliding.interface`. Every other check of
`check` keeps its text and is keyed on the provided pair instead of the generator's name.

**D3. Checks of the named form** (at parse, in `check`): `interface` names an entry of `mesh.interfaces` (else at
`mesh.sliding.interface`, listing the entries); `mesh.interfaces` holds that entry only (else at `mesh.interfaces`: one
pair slides, a second frozen pair is not covered). F-1030's own checks of the entry run as before.

**D4. The named pair at the start of the run** (`new_sliding`), in this order:

1. The raw mesh: `build_untransformed_mesh` of the case with the entry removed (`remove_named`), so the file, recipe,
   `mesh.scale` and `mesh.periodic_pairs` are read as F-1030 reads them, without the join.
2. F-1030's refusals and pre-flight at angle 0: `mesh_interfaces::apply(case, raw)`, its joined mesh discarded; every
   refusal stays located at `mesh.interfaces.<n>` or its fields with F-1030's text.
3. The split of F-1030 D3 step 5, block A of the cells of `rotor_zone` and block B of the others, by a copy of F-1030's
   private `block` (`mesh_interfaces.rs` lines 134 to 203), because that file is F-1030's and is not edited on this branch
   (the brief); the line F-1030 would need is reported (question 2).
4. `SlidingInterface::cylindrical(A, rotor_patch, B, stator_patch, origin, unit(axis), 1e-8)` with the entry's origin
   (empty = the origin) and axis; `mesh_at(0)`; the zone `rotor` of the first cells (`with_zone`, as the annulus).
5. From there the annulus path unchanged: the step `step` (ADR 0216's loop SL, coupled at coincidences since F-710), the
   rotor walls about the pair's axis, the monitors.

The generator paths keep their calls, their order and their messages. The planar path keeps `planar_pair`.

**D5. The page.** A paragraph in `docs/case-schema.md` after the sliding paragraph, naming `mesh.sliding.interface`.

**Edits to existing files, counted:** two: `crates/rcfd-api/src/sim/sliding.rs` (the key, `provided`, the named branch,
the split copy) and `docs/case-schema.md` (one paragraph). New files: the test file
`crates/rcfd-api/tests/sliding_named_interface_f1031.rs` (header `ADR 1114`, `F-1031`) and its mutation patch, and
`docs/roadmap/proposals/1114-F-1031.json`. No golden, hash table, `baseline_hashes.rs`, generator, library or solver file,
and no file of F-1030, is edited. Every case text of the test is a `format!` template holding `{}`, so `rules_w19c` E2 gains
no case.

## The registered cases

- **NA(w)**: the case text of `sliding_case_f303.rs` (BASE, the strain initial field STRAIN, both walls `fixed`, zmin and
  zmax `symmetry`), `[mesh.sliding]` angular_velocity 1.0, rotor_walls `w`, 10 steps.
- **G**: NA's generator mesh section. **a, b**: its blocks, `annulus_3d(144, 8, 1, 1.0, 1.5, 0.1, 0, Uniform)` and
  `annulus_3d(120, 8, 1, 1.5, 2.0, 0.1, 0, Uniform)`, the generator's calls. **F**: one file of a and b as F-1030's F
  (`two_blocks`: patches `inner`, `rotor_side`, `stator_side`, `outer`, `zmin`, `zmax`, zone `rotor` = a's cells), written by
  `rcfd_io::native_mesh::write_file` into a folder under the temporary directory. **NF(w)**: NA(w) with the mesh section
  `source = "file"`, `file` F, `[mesh.interfaces.stage]` rotor_zone `rotor`, rotor_patch `rotor_side`, stator_patch
  `stator_side`, origin [0, 0, 0], axis [0, 0, 1], and `interface = "stage"` in `[mesh.sliding]`.
- **SE**: the sector case of `sliding_sector_case_f711.rs` (SECTOR: nx 24, nx_right 20, sector_angle 60; walls inner and
  outer `fixed`, planes `symmetry`, initial velocity zero), angular_velocity 1.0, rotor_walls `rotating`, dt 0.005, 10
  steps. **PL**: the planar case of `sliding_planar_case_f729.rs` (box_2d 20 x 16, `sliding("rotating")`, slide_velocity
  1.0, stator_nx 16, ymin and ymax `fixed`, initial `cw_initial(true)`), dt 0.00493, 10 steps.

The relative difference of two runs, per quantity (ux, uy, uz, p, the face flux): the largest absolute difference over the
largest absolute value of the reference run. The fingerprint of a run: FNV-1a 64 over the bit patterns (`to_bits`) of ux,
uy, uz, p and the face flux after its steps, in that order.

## Checks

All in `crates/rcfd-api/tests/sliding_named_interface_f1031.rs` unless named otherwise; each test prints its numbers and
`met` or `MISSED` per row before its one assertion. No row is of kind validation: the item claims no agreement with a
measured case.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | a1, a3 | `s1_the_named_pair_slides_as_the_generator`: NF(rotating) against NA(rotating), 10 steps each (0.0545 rad, more than the stator pitch 0.0524): steps done equal and no failure; the relative difference of ux, uy, uz, p and the face flux | equal; each at most 1e-12 | the tolerance table, row "Same discrete problem by two routes" (1e-12 where only rounding separates) | 0 | unbounded (estimate 0) | code verification |
| B1 | a2, a6 | `b1_generator_sliding_runs_keep_their_bits`: the fingerprints of NA(rest), SE and PL after 10 steps, and the case hashes (`content_hash`) of their texts, against the values the same code measured at the base (below) | equal, every one | rule 3; the acceptance (a2, a6) | equal | 1 | unchanged default output |
| B2 | a2 | `b2_refused_generator_cases_keep_their_message_bytes`: the diagnostics (path and message, as `Diagnostic::to_string`) of (i) NA(rest) on `annulus_3d`, (ii) NA(rest) with `mesh.source = "file"` (file F) and no `interface`, (iii) SE with angular_velocity -1.0, (iv) NA(rest) with `[mesh.sliding.coincidences]` coupled true, (v) NA(rest) with `[mesh.sliding.planar]`, each the first of parse, `semantic_errors`, `Simulation::new` that refuses, against the base record | equal bytes, every one | the acceptance (a2, "keeps its message bytes") | equal | 1 | unchanged default output |
| R1 | a1, a2 | `r1_named_form_refusals_are_located`: (a) NF with `interface = "nope"`, at `mesh.sliding.interface`, naming `stage`; (b) NA(rest) with `interface = "stage"`, at `mesh.sliding.interface`, naming `rotor`; (c) NF with a second entry `other` (same keys), at `mesh.interfaces`; (d) F-1030's conformal mesh C (`annulus_3d(24, 4, 2, 0.5, 1.0, 0.4, 0, Uniform)`, zone `rotor` the cells below r = 0.75) with the entry rotor_patch `inner`, stator_patch `outer` and `interface = "stage"`, refused by `Simulation::new` at `mesh.interfaces.stage` with "share 72 nodes" | 4 of 4 | the acceptance (a1, a2); rule 16 | 4 of 4 | 1 | code verification |
| R2 | a2 | `r2_the_fixed_name_of_the_generator_pair`: NA(rest) with `interface = "rotor"` against NA(rest), 2 steps: fingerprints equal | equal | the acceptance (a2, "under fixed names") | equal | 1 | code verification |
| K1 | a5, a6 | `k1_the_key_is_an_optional_string`: in `case_schema().to_json_schema()`, `mesh.properties.sliding.properties.interface` has type string and default ""; `Case::new()`'s data holds no `mesh.sliding` | both | the acceptance (a5, a6) | as stated | 1 | unchanged default output |
| K2 | a5 | `k2_the_inventory_gains_only_the_new_keys`: the leaf walk of `schemaLeaves` (as F-1030's K2) over the live schema against the `case_key` rows of the committed `apps/studio-web/capabilities/inventory.json` | live minus committed is exactly F-1030's five `case:mesh.interfaces.*.` keys (axis, origin, rotor_patch, rotor_zone, stator_patch) and `case:mesh.sliding.interface` (string); committed minus live empty | the acceptance (a5); rule 3 (additive golden edit) | as stated | 1 | unchanged default output |
| NC1 | a3 | `nc1_the_comparison_sees_another_run`: NF(rest) against NA(rotating), 10 steps: S1's relative difference of ux | above 1e-12 | rule 16 (a negative control) | about 1e-2 | 1 | code verification |
| D1 | a2, a6 | in the registered gate run's test logs: `sliding_case_f303`, `sliding_coincidence_f710`, `sliding_sector_case_f711`, `sliding_sector_coincidence_f730`, `sliding_planar_case_f729`, `symmetry_uniform_f712`, `planar_pair_defaults_f1147`, `planar_pair_tools_f1147`, `baseline_hashes`, `case_hashes_w48u`, `case_schema_page`, `rules_w19c` and `docs_site`, each test `ok`; and `mesh_interfaces_f1030` each test `ok` but its `k2_the_inventory_gains_only_the_five_keys` | every non-ignored test named `ok` | rule 3; the acceptance (a2, a6) | ok | 1 | unchanged default output |
| GR | all | the registered gate run (below) | every test of `sliding_named_interface_f1031` `ok` in the test logs; its failed tests a subset of the base run's, together with, alone outside the base, F-1030's `k2_the_inventory_gains_only_the_five_keys` when its log shows live minus committed exactly the six keys of K2 (the expected effect of this work's one added key on F-1030's golden check, rule 3) | the brief (task 4); rule 3 | met | 1 | unchanged default output |
| N1 | a6 | `git diff --stat 6eb34d412 <head>` names only this ADR, `sliding.rs`, `docs/case-schema.md`, the test file, its patch and the proposal; the committed patch passes `git apply --check` at the head without its first line | none else; applies | rules 2, 3 and 9; the brief (files owned) | none else; applies | 1 | unchanged default output |

**The base record of B1 and B2.** Before any code of F-1031 is written, the test file is written with B1 and B2 holding
placeholder values, and B1 and B2 are run once on a `git archive` copy of the registration's commit (the base code) with
that test file added, in the scratch folder; the values they print are written into an addendum "Record 1: the base
values of B1 and B2" of this ADR, committed before any code of the item, and the test file holds exactly those values. The
other tests of the file are not run on the base. A base value that cannot be measured is recorded as such, and its row
is a miss.

The fixed commits of N1 are 6eb34d412 and this work's head, never `origin/main` (the brief). R1, R2 and NC1 are the
negative controls. K2 makes no edit of the golden: the lead re-records it with the maintainer's word (rule 3, question
1). A failed test of the gate outside the base's, other than the one named in GR, is this work's miss until shown
otherwise, with the evidence.

**The registered runs.** Locally, each command once, in the worktree, with the environment above, before the gate:

0. `cargo check -p rcfd-api --tests`; `python scripts/fmt_check.py rcfd-api` (the repository's batched form of `cargo fmt
   -p rcfd-api --check`, ADR 1021 Amendment 1); `cargo clippy -p rcfd-api --all-targets -- -D warnings`;
1. `cargo test -p rcfd-api --release --test sliding_named_interface_f1031 -- --test-threads=1 --nocapture` (S1, B1, B2,
   R1, R2, K1, K2, NC1: the measured numbers);
2. the mutations below, each once;
3. N1, then `python scripts/roadmap_proposals.py check --start 1185 docs/roadmap/proposals/1114-F-1031.json` and
   `python scripts/process_report.py --check`.

On GitHub, once, on the final head: `git push origin HEAD:refs/heads/gate/f1031-sliding-named-interface`; `gh workflow run
gate.yml --ref gate/f1031-sliding-named-interface -f os=windows-latest -f shards=4`; waited for in the background; its
jobs, `gate-*` artifacts and logs read; then `git push origin --delete gate/f1031-sliding-named-interface`. Each check row
is met when step 1 meets it and the gate's test log shows its test `ok`; a disagreement between the two is reported as a
miss.

## Negative controls and mutations (rule 16)

R1, R2 and NC1 above. Each mutation is applied alone to a `git archive` copy of the code's commit in the scratch folder by
an exact text replacement, compiled, then the named test run once; each must fail.

| Id | Mutation | Reach | Must fail |
|---|---|---|---|
| MU1 (committed) | the named pair's axis is negated when the sliding interface is built | the rotor block turns the wrong way | S1 |
| MU2 | the check that `interface` names an entry is skipped | an unknown name reaches the run | R1 |
| MU3 | `hash_omit_default` is dropped from the key | every sliding case's hash changes | B1 |
| MU4 | a mesh file without `interface` is no longer refused | the mesh-file refusal's bytes are lost | B2 |
| MU5 | the generator path ignores `rotor_walls = "rest"` (the wall turns with the rotor) | a generator run's bits change | B1 |

MU1 is committed as `crates/rcfd-api/tests/sliding_named_interface_f1031.mutation.patch` (made with `git diff`), first
line `# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test sliding_named_interface_f1031
s1_the_named_pair_slides_as_the_generator`.

## Decision rule

**Done** for the registered part of F-1031 (the whole acceptance less the sector half, which F-1092 carries) if every
check S1, B1, B2, R1, R2, K1, K2, NC1, D1, GR and N1 holds in its registered run with no amendment, the defaults are
bit-identical (B1, B2, D1) and each mutation MU1 to MU5 is caught by a registered check. **Partial** otherwise. A miss is
recorded with its number and its diagnosis, kept as an ignored `*_known_miss` record with its limit (rule 2). The golden
edit of K2 is not made on the branch; it waits for the maintainer's word at the merge and does not decide the outcome. The
proposal file says what F-1031 still lacks after this part; F-1031 itself is done only when its whole acceptance is met.

## Not covered

The sector form on a named pair (F-1092). A named pair on a generator mesh (refused: the generator provides its own
pair). More than one entry in `mesh.interfaces` with `[mesh.sliding]` (refused). An axis other than +z is passed through
to the library but not checked by a run here; the rotor rules of `rotor_rules.rs` (ADR 1083) still assume +z through the
origin for `[mesh.sliding]`. `[mesh.transform]` other than a rotation is not applied to the sliding mesh, as for the
generator form today. Turbulence on sliding meshes (ADR 0931). The text of `feature_catalogue.rs` that says a mesh file
is refused is not changed (it may be held by a golden). The Studio's unit tests (`npm test`) are not run; K2 measures the
same rows from the live schema.

## Open questions for the maintainer

1. **The additive golden edit of K2.** (a) Approve it: the lead regenerates `inventory.json` and `docs/studio-coverage.md`
   with `npm run capabilities` at the merge, together with F-1030's five rows (recommended: one added row here, the counts
   follow from it); (b) leave the inventory stale. Not taken here (rule 3).
2. **The copy of F-1030's split.** `sliding.rs` holds a copy of `block` of `mesh_interfaces.rs` (lines 134 to 203)
   because that file is F-1030's. (a) At the merge of both, make `mesh_interfaces::block` `pub(crate)` (one word on its
   line 134) and delete the copy (recommended); (b) keep the copy. A change to another item's file, so it is listed and
   not taken (rule 6).

## Record 1 (2026-12-16): the base values of B1 and B2

Measured as registered, before any code of F-1031: B1 and B2 of `sliding_named_interface_f1031.rs` (with placeholder
values) run once on a `git archive` copy of b32821a77 (the registration's commit, the base code) in the scratch folder,
`cargo test -p rcfd-api --release --test sliding_named_interface_f1031 -- --test-threads=1 --nocapture b1_ b2_` (log
`base_record.log` of the scratch folder; both tests failed against their placeholders, as expected). The test file of the
code commit holds exactly these values.

| Case | Fingerprint after 10 steps | Case hash | Steps, no failure |
|---|---|---|---|
| NA(rest) | 11186865759136972582 | 6688750532161004841 | 10, true |
| SE | 16608260886077392413 | 3444203486367179336 | 10, true |
| PL | 10757785024073653563 | 8207399666259432670 | 10, true |

The refusals of B2, as the test prints them (Rust string syntax):

- (1) `"line 2: mesh.generator: mesh.generator = \"annulus_3d\" (annulus_3d_cylindrical_interface and annulus_3d_sector_cylindrical_interface are) is not available with [mesh.sliding] (the sliding interface runs transient laminar constant-property piso / pimple with time_scheme = euler, ADR 0637); remove the table [mesh.sliding] or this setting"`
- (2) `"line 2: mesh.source: a mesh file is not available with [mesh.sliding] (the sliding interface runs transient laminar constant-property piso / pimple with time_scheme = euler, ADR 0637); remove the table [mesh.sliding] or this setting"`
- (3) `"line 16: mesh.sliding.angular_velocity: the rotor sector of annulus_3d_sector_cylindrical_interface turns forwards only: angular_velocity >= 0 (the periodic sliding re-images the rotor one pitch forwards, ADR 0634, ADR 0646)"`
- (4) `"line 18: mesh.sliding.coincidences: [mesh.sliding.coincidences] is for annulus_3d_sector_cylindrical_interface only: the full annulus of annulus_3d_cylindrical_interface is coupled at node coincidences always (F-710, ADR 0638); remove the table"`
- (5) `"line 18: mesh.sliding.planar: [mesh.sliding.planar] is for mesh.generator = \"box_2d\" only (the planar periodic slider, ADR 1035); remove the table"`

## Amendment 1 (2026-12-16): the gate run uses eight shards

Written before the code and before the registered gate run. The lead's message of 2026-12-16, on the maintainer's
instruction of that day ("use more shards to speed up the gates"): the one registered gate run is dispatched with
`-f shards=8` in place of `-f shards=4`. The dispatch command is therefore `gh workflow run gate.yml --ref
gate/f1031-sliding-named-interface -f os=windows-latest -f shards=8`. Nothing else changes: no check row, limit,
mutation or the decision rule.

## Amendment 2 (2026-12-16): the format miss of step 0 and its corrected run

Written after the first two commands of step 0 ran once at 292ae235f (the code and the test file) and before the
correction and its run. Step 0 at 292ae235f: `cargo check -p rcfd-api --tests` exit 0, no warning;
`python scripts/fmt_check.py rcfd-api` exit 1, four layout differences of rustfmt (the order of the `use` of
`MeshTopology` and the line breaks of one `for` header in `sliding.rs`; the line breaks of two expressions in the test
file). The miss stays a miss of the run at 292ae235f. The correction is the layout rustfmt prints, in those two files,
and nothing else; the corrected run is the same format command, once, at the commit of the correction, then clippy once
(not yet run). The full gate runs the format check before its tests, so without the correction the registered run could
not test this work. No check row, limit, mutation or the decision rule is changed.

## Amendment 3 (2026-12-16): R1's matcher, a defective set-up, and its corrected test

Written after step 0 and step 1 ran once at 1e4bd7d26 (the format correction of Amendment 2) and before the correction and
its run. Step 0 at 1e4bd7d26: `python scripts/fmt_check.py rcfd-api` exit 0; `cargo clippy -p rcfd-api --all-targets -- -D
warnings` exit 0. Step 1: S1, B1, B2, K1, K2, NC1 and R2 met; **R1 missed**, 1 of 4 rows met: (d) met; (a), (b) and (c)
missed. Their messages, as printed:

- (a) `line 8: mesh.sliding.interface: no interface pair 'nope' in mesh.interfaces (the pairs: stage)`
- (b) `line 17: mesh.sliding.interface: mesh.generator = "annulus_3d_cylindrical_interface" provides one interface pair,
  under the fixed name 'rotor'; ...`
- (c) `line 1: mesh.interfaces: [mesh.sliding] turns one interface pair, 'stage'; a second pair is not covered: remove the
  other entries of mesh.interfaces (other, stage)`

**Diagnosis.** Each refusal is at the registered path and holds the registered text. The test's matcher asked that a line
of the message start with `<path>: `, but `Diagnostic`'s `Display` writes `line <n>: <path>: <message>` when the parser
located the key in the text, as it does for (a) to (c) and not for (d), which `Simulation::new` makes without a line. The
set-up is defective, not the code.

**Correction.** The test `r1_named_form_refusals_are_located` stays in the file as an ignored record of the miss, with
its limit and set-up unchanged (rule 2). A new test `r1c_named_form_refusals_are_located` runs the same four cases with
the same paths and needles, and its matcher compares the `path` and `message` fields of the `Diagnostic` values (the
first of parse, `semantic_errors` and `Simulation::new` that refuses), with no text prefix. Its limit is R1's: 4 of 4. It is
run once, locally, at the commit of the correction, and in the gate. R1 counts as missed in its registered run, so by the
decision rule the outcome cannot be done. No other check row, limit or mutation is changed; MU2's test is now `r1c`.

## Correction to Amendment 3 (2026-12-16)

Amendment 3 names the commit of its runs as 1e4bd7d26; that is a wrong hash. The commit at which step 0 and step 1 ran is
fa2ffbb4c ("F-1031 (ADR 1114 Amendment 2): rustfmt layout of sliding.rs and the test file"). Nothing else changes.

## Amendment 4 (2026-12-16): the gate run uses four shards again

Written before the registered gate run. The lead's later message of 2026-12-16, on the maintainer's later word of that day
("keep four shards for the pending runs"), withdraws the message behind Amendment 1. The one registered gate run is
dispatched with `-f shards=4`, as the registration first said: `gh workflow run gate.yml --ref
gate/f1031-sliding-named-interface -f os=windows-latest -f shards=4`. Amendment 1 no longer applies. Nothing else
changes.

## Addendum 1: results (2026-12-16)

**Runs.** Step 0 at 292ae235f: `cargo check -p rcfd-api --tests` exit 0; the format check exit 1 (Amendment 2). At
fa2ffbb4c (Amendment 2's correction): the format check exit 0, `cargo clippy -p rcfd-api --all-targets -- -D warnings`
exit 0, step 1 once (`--test-threads=1 --nocapture`). At 9c511f371 (Amendment 3's corrected test): `r1c` once, clippy
exit 0, the format check exit 0. Step 2 (the five mutations) on a `git archive` copy of 9c511f371. The registered gate run
49818462580 on 73940a657, four shards (Amendment 4), read from its jobs, its `gate-*` artifacts and its logs; the base run
49646095945 read again from its artifacts: failed `b_m_the_record_of_main`, `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`,
`z3c_solid_files_accepted_and_no_violation` (two shards).

| Id | Limit | Measured (local run) | Gate | Met |
|---|---|---|---|---|
| S1 | steps equal, no failure; each relative difference <= 1e-12 | 10 and 10 steps, no failure; ux, uy, uz, p, flux 0.000e0 (bit for bit) | `ok` | met |
| B1 | equal to the base record | NA(rest), SE, PL: fingerprints and case hashes equal to Record 1 | `ok` | met |
| B2 | equal bytes | (1) to (5) equal to Record 1 | `ok` | met |
| R1 | 4 of 4 | **1 of 4** ((d) met; (a) to (c) missed by the matcher, Amendment 3) | ignored record | **missed** |
| R1c (Amendment 3) | 4 of 4 | 4 of 4 | `ok` | met (after amendment) |
| R2 | equal | 2 and 2 steps, no failure; fingerprints 1131966605671725311 both | `ok` | met |
| K1 | type string, default ""; no mesh.sliding in Case::new() | both | `ok` | met |
| K2 | live minus committed exactly the six keys; committed minus live empty | exactly the six keys; empty | `ok` | met |
| NC1 | above 1e-12 | 7.029e-1 | `ok` | met |
| D1 | every non-ignored test of the named files `ok` | (gate only) | every named file `ok` but F-1030's `x1_an_axis_other_than_z_on_the_turned_mesh` (below) and its `k2` (exempted) | **missed** (x1, not this work's, below) |
| GR | as registered | (gate only) | failed: the base's four, F-1030's `k2` (live minus committed exactly the six keys: the registered exemption), and two more: F-1030's `x1_an_axis_other_than_z_on_the_turned_mesh` and `rcfd-project` `write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially` | **missed** as registered (two failures outside the base; diagnosed below as not this work's) |
| N1 | only the owned files; the patch applies | `git diff --stat 6eb34d412 HEAD`: this ADR, `sliding.rs`, `docs/case-schema.md`, the test file, its patch, the proposal; `git apply --check` of the patch passes | n/a | met |


**The gate run 49818462580** (on 73940a657, `decide` success, the four shards failure, `complete` success). Every test of
`sliding_named_interface_f1031` is in the test logs: `s1`, `b1`, `b2`, `r1c`, `r2`, `k1`, `k2`, `nc1` `ok`, `r1` `ignored`
(the record). Failed tests: `b_m_the_record_of_main`, `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`,
`z3c_solid_files_accepted_and_no_violation` (two shards), as the base run; `mesh_interfaces_f1030::k2_the_inventory_gains_only_the_five_keys`,
whose log prints live 967 rows, committed 961, live minus committed exactly F-1030's five keys and
`case:mesh.sliding.interface`: the registered exemption of GR; and two not in the base:

- `mesh_interfaces_f1030::x1_an_axis_other_than_z_on_the_turned_mesh` (F-1030, ADR 1111): "counts (points, faces,
  internal faces, cells) [7345, 16780, 13984, 4824] against [7296, 16780, 13984, 4824]: MISSED". **Not this work's**:
  X1 calls `build_mesh` on a case without `[mesh.sliding]`, whose path (`build_untransformed_mesh`,
  `mesh_interfaces::apply`) this work does not edit (`git diff --stat 6eb34d412 73940a657 -- crates` names only
  `sliding.rs`, the test file and its patch), and `sliding::check` returns at once without the table. The fault is in
  F-1030's join of the turned file (49 more points than the turned generator mesh), for the lead to give to F-1030
  (the brief: "if F-1030's run later shows a fault in it, the lead tells you").
- `rcfd-project` `write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially` (ADR 0834): "N3: no partial
  read: Counts { full: 326, partial: 0, sharing: 0, absent: 1620 }", a negative control that needs a reader to race a
  plain write on the runner. **Not this work's**: the crate's test uses `rcfd_project::atomic` only, no `rcfd_api`, and
  this work changes no file outside `rcfd-api`'s `sliding.rs`.

GR is recorded as missed as registered (failures outside the base and its one exemption), with this evidence; D1 is
missed by F-1030's X1 in the same way. Both stand as misses of the registered rule; neither changes the decision, which
R1 already makes partial.

**Mutations** (each on a `git archive` copy of 9c511f371, the named test run once):

| Id | Caught by | Measured |
|---|---|---|
| MU1 (committed) | S1 | ux 1.351e0, uy 1.572e0, uz 7.394e-1, p 1.002e-1, flux 1.946e0 |
| MU2 | R1c (registered: R1; Amendment 3 moved it to r1c) | (a) refused at `mesh.interfaces` ("settings path not found: mesh.interfaces.nope"), not at `mesh.sliding.interface` |
| MU3 | B1 | the three case hashes differ (3123347101586786774, 6407006711203373679, 14485472225679333573) |
| MU4 | B2 | (2) differs |
| MU5 | B1 | NA(rest)'s fingerprint 4899766241541285989 |

5 of 5 caught.

**Deviations.** Amendment 1 and its withdrawal by Amendment 4 (shards); Amendment 2 (format layout before the gate);
Amendment 3 (R1's matcher; R1 missed as registered, r1c met) and its correction of a wrong hash. The split of F-1030 is
copied into `sliding.rs` (D4 step 3, question 2).

**Not run.** The Studio's `npm test`; the whole `rcfd-api` integration suite locally (the gate ran it); a run about an
axis other than +z.

**Size (actual):** partial; 1; 0; 2; about 260000.

**Decision by the registered rule: partial.** R1 missed in its registered run (a defective set-up, diagnosed; its
corrected test met 4 of 4), and the rule asks every check to hold with no amendment. GR and D1 also missed as registered, by two failures diagnosed as not this work's (F-1030's X1 and a race control of rcfd-project). F-1031 still lacks the sector
half (F-1092) and a run about an axis other than +z.

Shared files and public signatures: `crates/rcfd-api/src/sim/sliding.rs` (the field `interface` appended to `schema()`;
private `INTERFACE`, `GENERATOR_PAIR`, `provided`, `named`, `check_named`, `named_pair`, `split_block`; `check` lines
of the generator test; two lines and a branch of `new_sliding`); no public signature changed.

## Open questions for the maintainer (Addendum 1)

1. **The additive golden edit of K2** (unchanged from the registration): (a) approve the one row
   `case:mesh.sliding.interface` (string) with F-1030's five at the merge (recommended); (b) leave the inventory stale.
2. **The copy of F-1030's split**: (a) make `mesh_interfaces::block` `pub(crate)` at the merge of both and delete
   `split_block` (recommended); (b) keep the copy.

## For the lead: roadmap entries

> F-1031 status: partial.

> F-1031 note: ADR 1114, 2026-12-16, partial: [mesh.sliding] interface = <name> turns the rotor block of the one entry of mesh.interfaces (F-1030) about its axis, the generators provide their pair under the fixed name rotor; the generator's NA mesh written to a file slides as the generator case over 10 steps (more than one stator pitch) to 0.0 in every field, generator sliding runs, case hashes and refusal messages equal their base record bit for bit, 5 of 5 mutations caught; R1 missed as registered (a defective matcher) and was corrected by amendment 3.

> F-1031 gap: Missing: R1 met as registered (its matcher did not allow the line prefix of a located diagnostic; the corrected r1c met 4 of 4, ADR 1114 amendment 3). Not covered: the sector form on a named pair (F-1092); a run about an axis other than +z (the rotor rules of [mesh.sliding] assume +z); one sliding pair per mesh. The additive golden edit (one inventory row) waits for the maintainer.

> Follow-up (new item): "Sliding on a named interface pair about an axis other than +z: a registered run on a turned file and the rotor rules about the pair's axis"; deps F-1031; acceptance: Every limit not stated here is registered in the ADR before the run. F-1031's NA file turned by a rotation (30 degrees about x) and shifted, run through [mesh.sliding] interface = with the entry's axis and origin turned alike, gives the generator case's sliding run turned by the same rotation, cell for cell, over at least one full cell pitch, within a limit registered before the run; the rotor rules of [mesh.sliding] (ADR 1083) measure the rotor radius about the named pair's axis through its origin; generator cases keep their bits and their rule output.

## Amendment 5 (2026-12-16): the additive inventory edit, and K2 restated for it

Written and committed before the edit and before any run of the restated check. The branch has merged
`f1030-named-interface-pairs` at 507794860 (ADR 1111 Amendment 2 and Addendum 4: F-1030's five rows
`case:mesh.interfaces.*.` are in `inventory.json` and `docs/studio-coverage.md`, and its K2 is restated as K2b). The lead
relays the maintainer's word of 2026-12-16, given to the lead's question "May I add the six additive rows to the case
schema golden for the `mesh.interfaces` keys (five) and `mesh.sliding.interface` (one), so F-1030 and F-1031 can merge?":
**"yes, add the six schema golden rows"**. Five are F-1030's and are already made; the sixth, `case:mesh.sliding.interface`
(string), is this item's. This answers question 1 of Addendum 1, for this row only.

**The edit.** `apps/studio-web/capabilities/inventory.json` and `docs/studio-coverage.md` are regenerated with `npm run
capabilities` in `apps/studio-web`, from binaries of this branch's head (`cargo build --release -p rcfd-cli -p
rcfd-runner -p rcfd-mcp`, `CARGO_BUILD_JOBS=2`, the scratch target). Limit, fixed here: the diff of `inventory.json`
against the merged state is exactly one row added, `case:mesh.sliding.interface` with type string, and the counts that
follow (`case_key` 966 to 967, total 1402 to 1403), with no row removed or changed; the diff of `studio-coverage.md` holds
only what follows from that. Anything else stops the edit and is reported. The golden files are committed alone.

**K2 restated.** K2 as registered measured the live schema against the committed inventory before the edit (live minus
committed = F-1030's five rows and this item's one). The golden it measured against has changed, by F-1030's edit and by
this one, so K2 cannot hold after them; it is restated because of that, not because of a result. K2 was met in its
registered runs (Addendum 1: the local run at fa2ffbb4c and gate run 49818462580). The old test
`k2_the_inventory_gains_only_the_new_keys` stays in the file unchanged in its body as the ignored record of that result
(rule 2), with the reason in its `#[ignore]`. The restated check, as F-1030's K2b:

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K2b | `k2b_the_inventory_holds_the_new_key`: the same leaf walk of `case_schema().to_json_schema()` against the `case_key` rows of the committed `inventory.json` | live equals committed; the row `case:mesh.sliding.interface` present with type string | the acceptance (a5); rule 3; the maintainer's word above | as stated | 1 | unchanged default output |

F-1030's K2b (`mesh_interfaces_f1030::k2b_the_inventory_holds_the_five_keys`) measures the same equality and must hold
after this edit too; F-1030's tests are not edited.

Checks after the edit, once each, locally (no gate run, by the lead's instruction): this item's test file and F-1030's
`mesh_interfaces_f1030` (release, `--test-threads=1`); `cargo test -p rcfd-api --release --test baseline_hashes` and
`--test case_hashes_w48u`; `tests/unit/capabilities.spec.ts` under Playwright's `unit` project in `apps/studio-web`;
`case_schema_page`; `docs_site`; `python scripts/fmt_check.py rcfd-api`; `python scripts/roadmap_proposals.py check --start
1204 docs/roadmap/proposals/1114-F-1031.json`; `python scripts/process_report.py --check`.

This amendment changes the golden that K2 measured against and no other check; it does not change the decision of
Addendum 1 (partial, by R1), which stands.

## Addendum 2 (2026-12-16): results of Amendment 5

The merge of `f1030-named-interface-pairs` (507794860) into this branch at 79363b488 is a merge commit with no conflict.
Amendment 5 is committed alone at 3cffec457, K2b at 22c2858d3. The binaries of 22c2858d3 were built in the scratch
target, and `npm run capabilities` (with `RCFD_BIN` the scratch `rcfd.exe`) wrote
`{"service_method":69,"mcp_tool":82,"cli_command":55,"cli_option":224,"case_key":967,"monitor_format_key":6,"total":1403}`.
The golden files are committed alone at 35b2bb0fb. Each step and each check ran once, at 35b2bb0fb.

The diff of `apps/studio-web/capabilities/inventory.json` against the merged state (counts, then one added row; nothing
removed or changed):

```
-    "case_key": 966,
+    "case_key": 967,
-    "total": 1402
+    "total": 1403
+    {"id":"case:mesh.sliding.interface","kind":"case_key","source":"settings.schema","type":"string"},
```

The diff of `docs/studio-coverage.md` (only what follows from that):

```
-| Case schema keys | 966 |
+| Case schema keys | 967 |
-| **All** | **1402** |
+| **All** | **1403** |
-## Case schema keys (966)
+## Case schema keys (967)
-By section: ... `mesh` (120), ...
+By section: ... `mesh` (121), ...
```

| Check | Measured | Met |
|---|---|---|
| The inventory limit of Amendment 5 | exactly the one row and the counts 966 to 967, 1402 to 1403; the report: the four lines above | met |
| `sliding_named_interface_f1031` (release, `--test-threads=1`) | 8 passed, 2 ignored (the records `r1` and `k2`); K2b: live 967 rows, committed 967, live equals committed, the row present with type string | met |
| `mesh_interfaces_f1030` (release, `--test-threads=1`) | 10 passed, 1 ignored (its record `k2`); its K2b: live 967, committed 967, live equals committed, the five rows present | met |
| `baseline_hashes` | 3 passed, 1 ignored (its standing record) | met |
| `case_hashes_w48u` | 1 passed | met |
| `tests/unit/capabilities.spec.ts` (`npx playwright test --project=unit`, the binaries of 22c2858d3) | 8 passed | met |
| `case_schema_page` | 2 passed | met |
| `docs_site` | 2 passed | met |
| `python scripts/fmt_check.py rcfd-api` | exit 0 | met |
| `python scripts/roadmap_proposals.py check --start 1204 docs/roadmap/proposals/1114-F-1031.json` | exit 0 (F-1031 todo to partial; F-1204 new) | met |
| `python scripts/process_report.py --check` | 1 failure: `docs/adr/index.md` not current, the lead's (rule 7) | as rule 7 allows |

No gate run (the lead's instruction). Question 1 of Addendum 1 is answered and carried out. Question 2 (the copy of
F-1030's split) stays open. The decision of Addendum 1 (partial) and the proposal file are unchanged.
