# ADR 1231: F-1092 registration: periodic sector sliding on a named interface pair

Status: **REGISTERED 2026-12-16, written before any code of F-1092 and before any run of its checks.** Before this text
nothing of F-1092 was compiled or run: the files under "What was read" were read, the branch was at 58195c682 (the lead's
batch 4, holding F-1030 and F-1031, the fixed base of this work), and the free physical memory was 25 GB. Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. There is no brief file for this item:
it answers the lead's message of 2026-12-16 that starts it (the item, this ADR number, the branch, the worktree, the
scratch folder, the limits), and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version
6. Branch `f1092-sector-sliding-named-interface`, stacked on 58195c682. Scratch folder
`E:/projects/cfd/w49i-work/f1092-sector-sliding-named-interface-scratch`, with `CARGO_TARGET_DIR` its `target` and
`CARGO_BUILD_JOBS=2`.

Size (agent): done; 0; 0; 1; 250000

## The item

The acceptance of F-1092, read from `docs/roadmap.json` by a script, in clauses:

- **a1** Every limit not stated is registered in the ADR before the run.
- **a2** `[mesh.sliding] interface = <name>` accepts a pair of `mesh.interfaces` whose two blocks are sectors of the same
  pitch with a rotational periodic pair each (`mesh.periodic_pairs`, F-1029) and runs the periodic sliding of F-711 on
  them.
- **a3** The checks of `crates/rcfd-api/src/sim/sliding.rs` that compare `mesh.generator` with `SECTOR_GENERATOR` (the
  forward-only speed, the coincidences table) become checks on the declared pair, and a generator case keeps its results
  and its refusal messages byte for byte.
- **a4** The two sector blocks of `annulus_3d_sector_cylindrical_interface` written to one file and run through
  `interface =` give the generator case's sliding run, over at least one full pitch, bit for bit (expected identical; a
  difference is a known miss with a diagnosis).
- **a5** Laminar as F-711.
- **a6** The schema golden gains only the keys this item adds, if any; that edit is additive and waits for the maintainer.
- **a7** Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave
  before, and `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

**The amendment this item carries.** Its title: "the sector half of F-1031 (amends its clause that the sector form stays
generator-only)". The clause of F-1031 so amended, quoted from its acceptance: "the sector form stays generator-only unless
the registration extends it". [ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md)
records the change in its table "Changes to the items of ADR 0932": "F-1031 (sliding on a named interface) | its clause
"the sector form stays generator-only unless the registration extends it" is superseded | `sector-sliding-on-named-interface`"
(that key is F-1092). Nothing else of F-1031 is amended here.

## What was read

AGENTS.md and the rules (version 6) in full. The roadmap entries of F-1092, F-1031, F-1030, F-1029 and F-711 (by a
script). [ADR 1114](1114-f1031-registration-sliding-on-a-named-interface-pair.md) (F-1031) in full.
[ADR 0646](0646-f711-registration-periodic-sector-sliding-in-the-case-tree.md) (F-711) lines 1 to 150 (the design G1, G2,
P1, P2, D4s and the step `dt = 0.005` that lands on no node coincidence). [ADR 1111](1111-f1030-registration-mesh-interfaces-frozen-join-by-case-key.md)
(F-1030) by search for "sector" and "periodic" (D3 step 2: a periodic patch is refused by its join; its question 2: sector
pairs left to this item). ADR 0942 lines 258 to 302.

At 58195c682: `crates/rcfd-api/src/sim/sliding.rs` in full; `crates/rcfd-api/src/mesh_interfaces.rs` in full (`check`,
`block`, `join_one`, which refuses a mesh with a periodic patch at the entry, `apply`); `crates/rcfd-api/src/periodic_pairs.rs`
lines 1 to 175 and 380 to 436 (`apply` sets each pair by `Mesh::set_periodic_rotation(a, b, origin, axis,
angle_deg.to_radians())`, the type defaults to `rotational`); `crates/rcfd-api/src/sim.rs` lines 440 to 830 (the sector
pair of the generator: `annulus_3d_sector` blocks, `PeriodicSlidingInterface::sector(a, "outer", b, "inner", [0; 3], [0, 0,
1], sector_angle.to_radians(), 1e-8)`, `sector_interface_finish`), 1480 to 1495; `crates/rcfd-api/src/case.rs` lines 249 to
282 and 552 to 583 (the sliding checks run inside `Case::parse_toml` through `semantic_errors`); `crates/rcfd-mesh/src/gen.rs`
`annulus_3d_sector` (patches inner, outer, zmin, zmax, theta_min, theta_max; `set_periodic_rotation("theta_min",
"theta_max", [0; 3], [0, 0, 1], angle)`); `crates/rcfd-mesh/src/mesh.rs` `set_periodic`, `set_periodic_rotation`
(no face matching; kind `Cyclic`); `crates/rcfd-mesh/src/sliding_periodic.rs` lines 505 to 884 (the join merges same-name
patches and requires equal periodic partners and transforms; `PeriodicSlidingInterface::sector`, `mesh_turned`);
`crates/rcfd-api/tests/sliding_named_interface_f1031.rs` in full; `crates/rcfd-api/tests/sliding_sector_case_f711.rs`
lines 1 to 60; `docs/case-schema.md` lines 575 to 592; `docs/process/tolerances.md` row 16; `docs/test-process.md`
lines 600 to 615.

**Arithmetic.** The sector of the registered run is F-711's SP as F-1031's SE writes it: rotor `annulus_3d_sector(24, 8, 1,
1.0, 1.5, 0.1, 60 deg)`, stator `annulus_3d_sector(20, 8, 1, 1.5, 2.0, 0.1, 60 deg)`, 352 cells, `dt = 0.005`,
angular_velocity 1 rad/s. The pitch is 60 deg = 1.0471976 rad; 220 steps turn the rotor 1.1 rad, more than one full pitch,
through the re-imaging step 210 (ADR 0646: re-imaging at steps 210 and 419 of this step, no node coincidence in 440
steps). No outside source: the split is a renumbering of a mesh, and the periodic sliding is the library's own (ADR 0629,
ADR 0634, ADR 0646). No reference value is cited (rule 4).

## Design

**D1. No new key.** The named sector uses the keys that exist: `mesh.sliding.interface` (F-1031), `mesh.interfaces`
(F-1030), `mesh.periodic_pairs` (F-1029). No schema field or doc string changes, so the inventory golden gains no row (a6:
none).

**D2. The declared pair.** A named case (`mesh.source = "file"`, `interface` not empty) declares a **sector** pair when
`mesh.periodic_pairs` holds an entry of type `rotational`; otherwise its pair is F-1031's full annulus, unchanged. This
is read from the case alone, so the static checks of a3 can be keyed on it at parse:

- forward-only: on a declared sector pair `angular_velocity < 0` is refused at `mesh.sliding.angular_velocity` with "the
  rotor sector of the interface pair '<name>' turns forwards only: angular_velocity >= 0 (the periodic sliding re-images
  the rotor one pitch forwards, ADR 0634, ADR 0646)"; the generator's text is unchanged;
- `[mesh.sliding.coincidences]` is accepted on a declared sector pair (and `coupled` couples its steps as the generator's);
  on a generator other than the sector and on a named full annulus it is refused with today's text.

Generator cases take the same branches with the same texts as before (`generator` is still `mesh.generator` for them).

**D3. The named sector at the start of the run** (`new_sliding`), in this order:

1. The raw mesh with its pairs: `build_untransformed_mesh` of the case with the entry removed (as F-1031), so F-1029's
   pairs are set and refused as F-1029 refuses them.
2. F-1030's refusals and its 70 deg pre-flight at angle 0: F-1030's join refuses any periodic patch (ADR 1111 D3 step 2),
   so `mesh_interfaces::apply` runs on the mesh read once more without the entry and without every entry of
   `mesh.periodic_pairs` (the mesh as read), its joined mesh discarded. Its refusals stay at `mesh.interfaces.<name>` with
   F-1030's text.
3. The split of F-1031 (`split_block`), which keeps each patch's periodic partner and rotation on this path only (the full
   annulus path keeps dropping them, as today).
4. The pitch: each block must hold a patch with a rotation whose partner is in the same block, and the stator's angle in
   size must equal the rotor's (bit for bit); otherwise refused at `mesh.interfaces.<name>` with "a sector interface pair
   needs a rotational periodic pair of mesh.periodic_pairs in each block, of one pitch". The pitch is the rotor's angle in
   size.
5. `PeriodicSlidingInterface::sector(A, rotor_patch, B, stator_patch, origin, axis, pitch, 1e-8)` with the entry's origin
   and axis; `mesh_turned(0)`; the zone `rotor` of the first cells (`with_zone_sector`).
6. From there F-711's sector path unchanged: the classification D4s of the walls (a cyclic seam is no wall; a non-zero
   fixed value must be axial), `coupled` from `[mesh.sliding.coincidences]`, the step `step_sector`, the monitors.

**Why a4 is expected bit for bit.** The file F_S holds the generator's rotor block then its stator block, the patches
`inner` (rotor), `rotor_side` (rotor's outer), `stator_side` (stator's inner), `outer` (stator), and `zmin`, `zmax`,
`theta_min`, `theta_max` (rotor's faces then the stator's), the seams of kind `generic` without partner, zone `rotor`. One
pair `seam` {a = theta_min, b = theta_max, rotational, origin [0, 0, 0], axis [0, 0, 1], angle 60} sets the generator's
rotation (`60.0_f64.to_radians()`, axis `unit([0, 0, 1])`) on the merged seams. The split gives each block in the
generator's order of points, cells, faces and patches with the generator's periodic data, and the sector join then runs
the generator's operations with the same arguments.

**D4. The page.** In `docs/case-schema.md`, F-1031's last sentence "The sector form on a named pair is not covered." gives
way to a paragraph on the sector form (topic page, rule 9).

**Edits to existing files, counted:** two: `crates/rcfd-api/src/sim/sliding.rs` (the declared sector, the checks of D2, the
named sector branch, the split's flag) and `docs/case-schema.md`. New files: the test file
`crates/rcfd-api/tests/sliding_sector_named_interface_f1092.rs` (header `ADR 1231`, `F-1092`), its mutation patch, and
`docs/roadmap/proposals/1231-F-1092.json`. No golden, hash table, `baseline_hashes.rs`, generator, library or solver file,
and no file of F-1029, F-1030 or F-1031 but `sliding.rs`, is edited. Every case text of the test is a `format!` template
holding `{}`.

## The registered cases

- **SE(w)**: F-1031's SE (generator `annulus_3d_sector_cylindrical_interface`, nx 24, nx_right 20, sector_angle 60, ny 8,
  nz 1, r 1 / 1.5 / 2, lz 0.1, walls inner and outer `fixed`, zmin and zmax `symmetry`, initial velocity zero, piso,
  central, dt 0.005), `[mesh.sliding]` angular_velocity 1.0, rotor_walls `w`.
- **F_S**: the file of D3, written by `rcfd_io::native_mesh::write_file` into a folder under the temporary directory.
  **NS(w)**: SE(w) with the mesh section `source = "file"`, `file` F_S, `[mesh.periodic_pairs.seam]` as D3,
  `[mesh.interfaces.stage]` rotor_zone `rotor`, rotor_patch `rotor_side`, stator_patch `stator_side`, origin [0, 0, 0],
  axis [0, 0, 1], and `interface = "stage"`.
- **F_P**: F_S with the seams per block, `rotor_theta_min`, `rotor_theta_max`, `stator_theta_min`, `stator_theta_max` in
  that order in place of `theta_min`, `theta_max`. **NP(w)**: NS(w) on F_P with two pairs `rotor` and `stator` (each
  rotational, origin [0, 0, 0], axis [0, 0, 1], angle 60) in place of `seam`.
- **NF(w)**: F-1031's NF(w) (its NA file, `interface = "stage"`, full annulus), 10 steps.

The fingerprint and the relative difference are F-1031's (FNV-1a 64 over the bits of ux, uy, uz, p and the face flux; the
largest absolute difference over the largest absolute value of the reference).

## Checks

All in `crates/rcfd-api/tests/sliding_sector_named_interface_f1092.rs` unless named otherwise; each test prints its numbers
and `met` or `MISSED` per row before its one assertion. No row is of kind validation: the item claims no agreement with a
measured case.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | a2, a4, a5 | `s1_the_named_sector_slides_as_the_generator`: NS(rotating) against SE(rotating), 220 steps each (1.1 rad, more than the pitch 1.047 rad, through the re-imaging step 210): steps done equal and no failure; the fingerprints | equal (bit for bit) | the acceptance (a4) | equal | 1 | code verification |
| S2 | a2 | `s2_one_pair_per_block`: NP(rotating) against SE(rotating), 10 steps: steps equal, no failure; the relative difference of ux, uy, uz, p and the face flux | each at most 1e-12 | the tolerance table, row "Same discrete problem by two routes" (1e-12 where only rounding separates: the seams are other patches, so the face order differs) | 1e-14 | 100 | code verification |
| S3 | a3 | `s3_coincidences_on_the_named_sector`: NS(rotating) with `[mesh.sliding.coincidences] coupled = true` parses and runs 10 steps; its fingerprint against SE(rotating) with the same table | parses; equal | the acceptance (a3) | as stated | 1 | code verification |
| R1 | a3 | `r1_named_sector_refusals_are_located`: (a) NS(rotating) with angular_velocity -1.0: `Case::parse_toml` refuses at `mesh.sliding.angular_velocity` with a message holding "interface pair 'stage'"; (b) NP(rotating) with the pair `stator` removed: the first refusal of parse, `semantic_errors`, `Simulation::new` is at `mesh.interfaces.stage` holding "in each block" | 2 of 2, matched on the `path` and `message` fields | the acceptance (a3); rule 16 | 2 of 2 | 1 | code verification |
| B1 | a3, a7 | `b1_cases_without_the_named_sector_keep_their_bits`: the fingerprints after 10 steps and case hashes of NF(rotating) and of NF(rotating) with angular_velocity -1.0 (a named full annulus turns either way today), against the base record | equal, every one | rule 3; the acceptance (a7) | equal | 1 | unchanged default output |
| B2 | a3, a7 | `b2_refusals_without_the_named_sector_keep_their_bytes`: the refusal (as F-1031's `refusal`: `Diagnostic::to_string`, joined) of NF(rest) with `[mesh.sliding.coincidences] coupled = true`, against the base record | equal bytes | the acceptance (a3, a7) | equal | 1 | unchanged default output |
| NC1 | a4 | `nc1_the_comparison_sees_another_run`: NS(rest) against SE(rotating), 10 steps: the relative difference of ux | above 1e-12 | rule 16 (a negative control) | about 1e-1 | 1 | code verification |
| D1 | a3, a6, a7 | locally and in the gate's test logs: `sliding_named_interface_f1031` (its `b1`, `b2` hold the generator SE, NA, PL runs and refusals of F-1031's base record; its `k2b` that the live schema equals the committed inventory), `sliding_sector_case_f711`, `sliding_sector_coincidence_f730`, `mesh_interfaces_f1030`, `periodic_pairs_f1029`, `case_schema_page`, `docs_site`; in the gate also `baseline_hashes`, `case_hashes_w48u`, `sliding_case_f303`, `sliding_planar_case_f729` | every non-ignored test `ok` | rule 3; the acceptance (a3, a6, a7) | ok | 1 | unchanged default output |
| GR | all | the registered gate run (below) | every test of this file `ok`; no failed test, or each failed test in the base run 49811001639's failures (none) | the lead's message; rule 3 | met | 1 | unchanged default output |
| N1 | a7 | `git diff --stat 58195c682 <head>` names only this ADR, `sliding.rs`, `docs/case-schema.md`, the test file, its patch and the proposal; the committed patch passes `git apply --check` at the head without its first line | none else; applies | rules 2, 3 and 9 | none else; applies | 1 | unchanged default output |

**The base record of B1 and B2.** Before any code of F-1092, the test file is written with B1 and B2 holding placeholder
values and run, B1 and B2 only, once on a `git archive` copy of this registration's commit (the base code) in the scratch
folder; the values printed go into an addendum "Record 1" of this ADR, committed before any code, and the test file holds
exactly those values. The other tests are not run on the base.

The fixed commits of N1 are 58195c682 and this work's head. R1, NC1 are the negative controls. A failed test of the gate is
this work's miss until shown otherwise, with the evidence.

**The registered runs.** Locally, each once, in the worktree, with the environment above, before the gate:

0. `cargo check -p rcfd-api --tests`; `rustfmt --edition 2021 --check` on `sliding.rs` and the test file; `cargo clippy -p
   rcfd-api --all-targets -- -D warnings`;
1. `cargo test -p rcfd-api --release --test sliding_sector_named_interface_f1092 -- --test-threads=1 --nocapture`;
2. the D1 files, `cargo test -p rcfd-api --release --test <file> -- --test-threads=1` each;
3. the mutations below, each once;
4. N1, `python scripts/roadmap_proposals.py check docs/roadmap/proposals/1231-F-1092.json` and `python
   scripts/process_report.py --check`.

On GitHub, once, on the final head: `git push origin HEAD:refs/heads/gate/f1092-sector-sliding-named-interface`; `gh
workflow run gate.yml --ref gate/f1092-sector-sliding-named-interface -f os=windows-latest -f shards=4`; its jobs,
`gate-*` artifacts and logs read; then the gate branch deleted. A row is met when step 1 meets it and the gate's log shows
its test `ok`; a disagreement is a miss.

## Negative controls and mutations (rule 16)

R1 and NC1 above. Each mutation is applied alone to a `git archive` copy of the code's commit in the scratch folder by an
exact text replacement, compiled, then the named test run once; each must fail.

| Id | Mutation | Reach | Must fail |
|---|---|---|---|
| MU1 (committed) | the split drops the periodic data on the sector path too | the blocks lose their seams' pairs | S1 |
| MU2 | the forward-only check is keyed on the generator name only | a backward named sector reaches the run | R1 |
| MU3 | the stator's pitch is not checked | a block without a pair reaches the join | R1 |
| MU4 | the coincidences table is refused on every named pair | the named sector refuses the table | S3 |
| MU5 | every named pair is taken as declaring a sector | the named full annulus loses today's coincidences refusal | B2 |

MU1 is committed as `crates/rcfd-api/tests/sliding_sector_named_interface_f1092.mutation.patch` (made with `git diff`),
first line `# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test
sliding_sector_named_interface_f1092 s1_the_named_sector_slides_as_the_generator`.

## Decision rule

**Done** if every check S1, S2, S3, R1, B1, B2, NC1, D1, GR and N1 holds in its registered run with no amendment, and each
mutation MU1 to MU5 is caught by a registered check. **Partial** otherwise. A miss is recorded with its number and its
diagnosis, kept as an ignored `*_known_miss` record with its limit (rule 2); S1 missed is the acceptance's "known miss with
a diagnosis".

## Not covered

An axis other than +z (passed through, not run; the axial check of D4s and the rotor rules of `rotor_rules.rs` assume +z,
as for F-1031; F-1204 is that follow-up for the full annulus). More than one entry in `mesh.interfaces` (refused, F-1031).
A named case that declares a rotational periodic pair took F-1031's full-annulus path before, with the pairs dropped by its
split; it now takes the sector path (no such case runs in the repository's tests; read by search in Addendum 1). Turbulence
on sliding meshes (ADR 0931). The Studio's unit tests (`npm test`): no Studio file and no schema key changes.

## Open questions for the maintainer

1. **F-1030's join refuses periodic patches**, so D3 step 2 reads the mesh file a second time without its pairs to run
   F-1030's refusals and pre-flight. (a) Keep the second read (recommended: no edit of F-1030's file, cost one read at the
   start of a run); (b) give `mesh_interfaces` a split-and-check entry point that the sliding path calls on the paired
   mesh, with F-1031's question 2 (the copy of `block`). Not taken here (another item's file, rule 6).

## Record 1 (2026-12-16): the base values of B1 and B2

Measured as registered, before any code of F-1092 was committed: B1 and B2 of `sliding_sector_named_interface_f1092.rs`
(with placeholder values) run once on a `git archive` copy of 7a13e561c (the registration's commit, the base code) in the
scratch folder, `cargo test -p rcfd-api --release --test sliding_sector_named_interface_f1092 -- --test-threads=1
--nocapture b1_ b2_` (log `base_record.log` of the scratch folder; both tests failed against their placeholders, as
expected). The test file of the code commit holds exactly these values.

| Case | Fingerprint after 10 steps | Case hash | Steps, no failure |
|---|---|---|---|
| NF(rotating) at 1.0 rad/s | 4899766241541285989 | 11573216083354297126 | 10, true |
| NF(rotating) at -1.0 rad/s | 7128764345861878919 | 7672373243708272639 | 10, true |

The refusal of B2, as the test prints it (Rust string syntax):
`"line 10: mesh.sliding.coincidences: [mesh.sliding.coincidences] is for annulus_3d_sector_cylindrical_interface only: the full annulus of annulus_3d_cylindrical_interface is coupled at node coincidences always (F-710, ADR 0638); remove the table"`

## Amendment 1 (2026-12-16): S2 compared the face flux by index across two face orders, a defective set-up

Written after step 1 ran once at aade317fc and before the correction and its run. Step 0: at 0d7202e8d `cargo check -p
rcfd-api --tests` exit 0 and `rustfmt --check` on both files exit 0; `cargo clippy` exit 101 (one `type_complexity` on
the return type of `named_blocks`), corrected by a type alias at aade317fc, where clippy gave exit 0 and rustfmt exit 0.
Step 1 at aade317fc: S1, S3, R1, B1, B2 and NC1 met; **S2 missed**: ux 3.208e-16, uy 5.770e-16, p 1.745e-13 met; uz
6.025e-1 and the face flux 9.750e-1 missed.

**Diagnosis.** The set-up, not the code. (1) The face flux of NP and of SE are vectors over the faces of two meshes whose
boundary faces stand in another order (the seams are four patches in NP, two in SE; the registration says so in S2's own
source column): comparing them face by face by index compares different faces. (2) uz is zero up to rounding in both runs
(an axially uniform set-up with symmetry planes), so its largest absolute value, the denominator of the relative
difference, is itself rounding, and the ratio measures noise over noise. ux, uy and p are over the cells, in one order in
both meshes, and met at 6e-16 to 2e-13.

**Correction.** `s2_one_pair_per_block` stays in the file as an ignored record of the miss with its limit and set-up
unchanged (rule 2). A new test `s2c_one_pair_per_block` runs the same two cases, 10 steps, and compares: ux, uy, uz each
as the largest absolute difference over the largest absolute value of the reference's velocity over all three components
(the velocity scale); p as registered; the face flux as the two vectors each sorted by value (an order-free comparison:
the largest difference of the sorted vectors is at most the largest difference under the true face matching). Limit
unchanged: each at most 1e-12 (the tolerance table, row "Same discrete problem by two routes"). It is run once, locally,
at the commit of the correction, and in the gate. S2 counts as missed in its registered run, so by the decision rule the
outcome cannot be done. No other check row, limit or mutation is changed.

## Addendum 1: results of the local runs (2026-12-16; the gate run follows in Addendum 2)

**Runs.** Step 0 as Amendment 1 states (clippy exit 101 at 0d7202e8d, exit 0 at aade317fc and again at 994af029f; rustfmt
exit 0). Step 1 once at aade317fc; `s2c` once at 994af029f. Step 2 at 994af029f. Step 3 on a `git archive` copy of
994af029f. Step 4 at the proposal's commit.

| Id | Limit | Measured (local) | Met |
|---|---|---|---|
| S1 | equal bits | 220 and 220 steps, no failure; fingerprints 5497348553002357723 both; ux, uy, uz, p, flux 0.000e0 | met |
| S2 | each <= 1e-12 | ux 3.208e-16, uy 5.770e-16, p 1.745e-13; **uz 6.025e-1, flux 9.750e-1** (Amendment 1) | **missed** |
| S2c (Amendment 1) | each <= 1e-12 | ux 2.885e-16, uy 5.770e-16, uz 6.828e-19 (over the velocity scale 1.924e-1), p 1.745e-13, sorted flux 3.552e-16 | met (after amendment) |
| S3 | parses; equal | parses; 10 and 10 steps; fingerprints 16608260886077392413 both (F-1031's SE record: the table changes nothing off coincidences) | met |
| R1 | 2 of 2 | (a) refused by `Case::parse_toml` at `mesh.sliding.angular_velocity`, "the rotor sector of the interface pair 'stage' turns forwards only ..."; (b) at `mesh.interfaces.stage`, "... in each block, of one pitch: the rotor block has Some(1.0471975511965976) rad, the stator block None rad" | met |
| B1 | equal to Record 1 | both fingerprints and case hashes equal | met |
| B2 | equal bytes | equal | met |
| NC1 | above 1e-12 | 1.000e0 | met |
| D1 (local part) | every non-ignored test ok | `sliding_named_interface_f1031` 8 ok (2 ignored records), `sliding_sector_case_f711` 5 ok, `sliding_sector_coincidence_f730` 2 ok (3 ignored), `mesh_interfaces_f1030` 10 ok (1 ignored), `periodic_pairs_f1029` 12 ok, `case_schema_page` 2 ok, `docs_site` (rcfd-cli) 2 ok | met (gate part in Addendum 2) |
| N1 | only the owned files; the patch applies | `git diff --stat 58195c682 HEAD`: this ADR, `sliding.rs`, `docs/case-schema.md`, the test file, its patch, the proposal; `git apply --check` passes | met |

**Mutations** (each on the copy of 994af029f, the named test once):

| Id | Caught by | Measured |
|---|---|---|
| MU1 (committed) | S1 | refused at `mesh.interfaces.stage`: both blocks without a pair |
| MU2 | R1 | (a) not refused at parse |
| MU3 | R1 | (b) refused at `boundaries.stator_theta_min` / `_max` ("no boundary condition"), not at the entry |
| MU4 | S3 | the table refused at parse with the full-annulus text |
| MU5 | B2 | the named full annulus refused at `mesh.interfaces.stage` (no pair) in place of the coincidences text |

5 of 5 caught. The search of "Not covered": no test under `crates/*/tests` but this file writes both `mesh.periodic_pairs`
and `mesh.interfaces`.

`python scripts/process_report.py --check`: three failures: `docs/adr/index.md` and `docs/reference-data.md` not current
(generated, the lead's, rule 7), and "registration cites no brief file" for this ADR: no brief file exists for F-1092 (the
lead started it by message); it cannot be corrected by an amendment without a brief to cite, and is left to the lead.

**Size (actual):** partial; 0; 0; 1; about 300000.

**Decision by the registered rule (pending the gate): partial.** S2 missed in its registered run (a defective comparison,
diagnosed; its corrected test met at 6e-16).

## For the lead: roadmap entries

> F-1092 status: partial.

> F-1092 note: ADR 1231, 2026-12-16, partial: [mesh.sliding] interface = <name> runs F-711's periodic sector sliding on a named pair of mesh.interfaces whose blocks hold rotational pairs of mesh.periodic_pairs (no new key); the generator's sector blocks written to one file slide as the generator case over 220 steps (1.1 rad, past one pitch and its re-imaging) bit for bit, forward-only and coincidences checks follow the declared pair, generator and named full-annulus runs and refusals equal their base record, 5 of 5 mutations caught; S2 missed as registered (a defective comparison) and was corrected by amendment 1.

> F-1092 gap: Missing: S2 met as registered (it compared the face flux by index across two face orders; the corrected s2c met at 6e-16, ADR 1231 amendment 1). Not covered: an axis other than +z (the axial wall check and the rotor rules assume +z; F-1204 is the full-annulus follow-up); one sliding pair per mesh.

## Open questions for the maintainer (Addendum 1)

1. **The second read of the mesh file** (the registration's question 1): (a) keep it (recommended); (b) a split-and-check
   entry point in `mesh_interfaces`, with F-1031's question 2.

## Addendum 2 (2026-12-17): the registered gate run

Gate run 49929419628 on 631578fe6, four shards: `decide`, shards 1 to 4 and `complete` success. Read from its four
`gate-*` artifacts (`test.log`): 6981 tests passed, 0 failed, 1942 ignored over all shards. This file's tests (shard 4):
`s1`, `s2c`, `s3`, `r1`, `b1`, `b2`, `nc1` `ok`, `s2` `ignored` (the record). The D1 files (`sliding_named_interface_f1031`,
`sliding_sector_case_f711`, `sliding_sector_coincidence_f730`, `mesh_interfaces_f1030`, `periodic_pairs_f1029`,
`case_schema_page`, `docs_site`, `baseline_hashes`, `case_hashes_w48u`, `sliding_case_f303`, `sliding_planar_case_f729`)
ran with no failed test. The base run 49811001639 had no failed test either.

| Id | Gate | Met |
|---|---|---|
| S1, S2c, S3, R1, B1, B2, NC1 | `ok` | met (S2c after Amendment 1) |
| S2 | ignored record | missed as registered (Amendment 1) |
| D1 | every non-ignored test of the named files `ok` | met |
| GR | every test of this file `ok`, no failed test | met |

The gate branch was deleted after the run was read. **Decision by the registered rule: partial**, by S2 alone (a defective
comparison, diagnosed; s2c met at 6e-16). The roadmap entries and the proposal of Addendum 1 stand.

## Amendment (lead, 2026-12-17): the brief file

It changes no check, limit, case or rule. The item was issued by a message without a committed brief; the lead wrote
`docs/adr/briefs/f1092-sector-sliding-named-interface.md` afterwards to record what was asked.

## Amendment 2 (2026-12-17): context refresh of F-1031's committed mutation patch

Asked by the lead after batch 6's push checks: `crates/rcfd-api/tests/sliding_named_interface_f1031.mutation.patch`
(ADR 1114's MU1, expect-fail `s1_the_named_pair_slides_as_the_generator`) no longer applied, because this work turned
`named_pair` into a wrapper over `named_blocks` and the patch's context moved. N1 of this registration checked this
item's own patch, not the existing ones; that is the gap the refresh closes. It is an edit of an existing test artefact of
another item, so it waits for the maintainer's approval and is merged only on his word.

**The refresh**, on branch `f1092-f1031-mutation-patch-refresh` from the lead's 40d35e99b, committed alone at c2d9ab9f1
and regenerated with `git diff`: the same first line `# expect-fail: ...`, the same one changed line (`axis,` to
`[-axis[0], -axis[1], -axis[2]],` in the `SlidingInterface::cylindrical` call of `named_pair`). Only the index line, the
hunk header (`@@ -463,7 +463,7 @@` to `@@ -496,7 +496,7 @@`) and the last context line (`.map_err(me)` to
`.map_err(|e| diag(&format!("{}.{name}", crate::mesh_interfaces::TABLE), e.to_string()))`) differ.

**Runs, once each, at 40d35e99b** (release, `CARGO_BUILD_JOBS=2`, the scratch target in place of `target/mutation`):
`git apply --check` of the refreshed patch passes. With the patch applied the expect-fail command fails (exit 101: ux
1.351e0, uy 1.572e0, uz 7.394e-1, p 1.002e-1, flux 1.946e0 against 1e-12, the same numbers as ADR 1114's MU1); without
it the command passes (exit 0). `git apply --check` over all 325 tracked `*.mutation.patch` files with the refreshed one
in place: two fail, `apps/studio-web/tests/e2e/canvas-f1150.spec.mutation.patch` and
`crates/rcfd-fv/tests/overset_fingerprints_adr0748.mutation.patch`, both failing on main already and not this work's;
no other fails. No check row, limit, mutation or decision of this ADR changes.
