# ADR 1285: F-1122 registration: load-only sets together with excluded and rigid sets, and the role `load_only`

Status: **REGISTERED 2026-12-22, written before any code of this ADR and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers a message of the lead of this day
that extends the brief `docs/adr/briefs/f1122-solid-set-load-only.md` ([the brief](briefs/f1122-solid-set-load-only.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1122-solid-set-load-only`, base
04de6e47c, which holds F-1122 (ADR 1282) and F-1120 (ADR 1279) together. By the lead's word F-1122 stays done for its own acceptance;
this ADR has a status of its own.

Size (agent): done; 0; 0; 0; 250000

## The two questions

1. **The role.** ADR 1282 D8 held the role `load_only`, because a registry entry fails existing tests. ADR 1279 D5 has since added
   the table `BESIDE_SCHEMA` for keys read beside the schema.
2. **The combinations.** `mesh.excluded_sets` and `[load_only.<name>]` were made and tested apart. Each combination must be refused at
   a key with its line, or give the result of the same model made by hand without the excluded part. `[rigid_sets.<name>]`
   with `[load_only]` is taken for node sets written in the case. Rigid with excluded, and the key of F-1121, are another agent's.

## What was read

The rules and the brief again; ADR 1279 and ADR 1282 whole; `solid_case/load_only.rs`, `solid_case/excluded_sets.rs`, `build` and the
static run in `solid_case.rs`, `validate_case/participation.rs`, the rigid-motion part of `validate_case_sd.rs`, the transformation
path of `rcfd-fem/src/modal.rs`, the tests of F-1120 and F-1122. No published source is needed: the item adds no method. No
vendor document was read. Nothing was built or run on the combined code before this text.

## What the combined code does, by reading

`build` takes the excluded elements out first and then builds on the mesh that stays; `[load_only]` is read there. So exclusion wins, a
load-only set is restricted to what stays (as every set is by ADR 1279 D2), and parts, shared nodes, weights, masses and mapped loads are
those of the mesh that stays. That is what a hand-made mesh gives, so no change of the order is needed. Two texts are wrong:

- A load-only set that is excluded whole is refused at its key with "element set 'x' does not exist", which is false for the
  user's mesh.
- The report's `load_only.numbering` says that the numbers are those of the mesh without the load-only elements. With an exclusion they
  are those of the mesh without both.

## Design

**D1.** One row in `BESIDE_SCHEMA`: solid, `load_only`, `load_only.{name}.element_set`, `element_set`. No registry entry, no schema row, no
edit of an existing test. If an existing test fails on it, the row is taken out and reported as held. The role goes by the name of the
set, as every role does (ADR 1276): two sets of different names that share elements are no conflict.

**D2.** With names in `mesh.excluded_sets`, the refusal of a missing load-only set says that the set is not in the mesh that
`mesh.excluded_sets` leaves, and the numbering text names the excluded elements too. Without the key both texts stay.

**D3.** Both changes are in `solid_case/load_only.rs`. `docs/solid-case-file.md` gets the rule "exclusion first" and its sentence on the
role corrected; `docs/mcp-tools.md` gets the role in its list.

**D4, a piece left loose.** If the exclusion cuts the structure so that a deformable piece with a load-only part on it hangs on nothing,
a static run is refused by the solver's check of rigid motions at `solver`, as for every loose piece. That key has a line only in a case
that has a `[solver]` table; `validate_case` gives `SD001` at `constraints`. This is not changed here.

Choices are taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

## The set-ups

The bar of ADR 1282: 1.2 x 0.1 x 0.1, `E` = 2e11, `nu` = 0, density 7850 up to x = 1 and 39250 beyond, 48 x 3 x 2 Hex8 with the unequal
section cells of that ADR, and 12 x 3 x 2 cells of Tet10. The mesh "by hand" is made by the test from the generator's mesh: the elements that
stay, their nodes in the old order, the sets anew by position. It does not pass through `excluded_sets.rs`, and its case has no
`excluded_sets`. Element sets by the place of the cell: `bar` x < 1, `block` x > 1, `near` 1 to 1.1, `far` 1.1 to 1.2, `lower` and `upper` the
block below and above z = 0.04, `cut` x > 0.9 above z = 0.04, `link` 0.9 to 1.1, `mid` 0.4 to 0.6.

| Id | Load-only | Excluded | What it is |
|---|---|---|---|
| K1 | near | far | neighbours along the bar |
| K2 | block | far | the excluded set inside the load-only one |
| K3 | block | upper | the same, at the shared nodes |
| K4 | block | cut | each has elements the other has not |
| K5 | lower | upper | neighbours side by side, both on the bar |
| K6 | near | bar | one of two deformable neighbours excluded; held at x = 1.2 |

Static: one end clamped, the traction (1, 2, -3) MPa on the side y = 0.1 of the block, gravity along -z. Modal: 4 modes.

*Closed form for K2*, with the constraints of the one-dimensional bar of ADR 1282: the tip mass is `M` = 39.25 kg = `rho A L / 2`,
so `kL tan(kL)` = 2, `kL` = 1.0768739863, and gravity 9.81 along x gives `u(L) = rho g L^2/(2E) + M g L/(E A)`.

*By hand for the rigid set.* The nodes at x = 1 are a rigid set and the block is load-only, traction and gravity as above. The other
model is made by library calls on the bar alone: the rigid set; at each node the mass `w M`, `w` its tributary share of the section
(width by width); the force `w (F + b x r)` with `b` from the diagonal `J` of the shares, `F` = (2, 4, -6)e4 N at (1.1, 0.1, 0.05).

## Checks

Tests: `crates/rcfd-api/tests/solid_case_load_only_combined_f1122.rs` and, for V, `crates/rcfd-mcp/tests/load_only_role_f1122.rs`.
Tolerance rows are those of `docs/process/tolerances.md`.

| # | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K | K1 to K6, Hex8 and Tet10, static and modal, against the case on the mesh by hand: the `.vtu` bytes and the report without `outputs` and `load_only.numbering` | equal, 24 of 24 | ADR 1279 D2 (equal meshes give equal bits); the lead's message ("a result checked against the same model built by hand") | equal | exact | code verification |
| KT | the numbering text names the excluded elements in every K run and not in the runs by hand | 24 of 24 | D2 | 24 | exact | code verification |
| C1 | K2, first frequency against the closed form, relative | `<= 1e-3` | tolerances: closed form exact for the continuum | 1e-5 | 100 | code verification |
| C2 | K2, gravity along x: tip displacement, relative | `<= 1e-9` | tolerances: closed form exact for the discrete problem | 1e-13 | 1e4 | code verification |
| N1 | negative control: the first frequency of C1 against the same case without the exclusion, relative | `>= 1e-3` | the row C1 it controls | 0.25 | 250 | code verification (negative control) |
| G1 | rigid set and load-only block, static: largest difference of the displacement over its largest value, against the model by hand | `<= 1e-8` | tolerances: same discrete problem by two routes | 1e-11 | 1e3 | code verification |
| G2 | the same, 6 frequencies, largest relative difference | `<= 1e-8` | as G1 | 1e-11 | 1e3 | code verification |
| N2 | negative control of G1 and G2: the hand model without `b`, and without the masses | both `>= 1e-8` | the rows they control | 0.1 | 1e7 | code verification (negative control) |
| Y | refused at the key with its line, no file written, the message as stated: (1) block and block, (2) far in the excluded block: `load_only.tip.element_set`, naming `mesh.excluded_sets`; (3) far with near excluded, (4) block with bar excluded, (5) block with link excluded: the same key, "share no node"; (6) a traction on x = 1.2 with block load-only and far excluded: `loads.pull.set`; (7) a constraint on the side y = 0.1 with block load-only and far excluded: `constraints.end.set`; (8) a rigid set of the nodes x >= 1 with block load-only: `rigid_sets.end.set` | 8 of 8 | the lead's message ("refused at a key and line") | 8 | exact | code verification |
| L1 | block load-only, mid excluded: static with a `[solver]` table refused at `solver` with its line, no file, the message that of the mesh by hand | as stated | the lead's message; D4 | as stated | exact | code verification |
| L2 | the same, modal with `free_free`: as K | equal | as K | equal | exact | code verification |
| V1 | `validate_case` and `inspect_mesh` on two cells with `tip` load-only: `tip` `load_only`, every other region `deformable`, no `VC260`, no `VS110` | as stated | acceptance of F-1117; D1 | as stated | exact | code verification |
| V2 | `tip` also in `mesh.excluded_sets`; `tip` also covered by a rigid set: each one `VC260` on `tip` with both paths, both roles and the line of the first path, and one `role_error` | as stated | as V1 | as stated | exact | code verification |
| X1 | unedited: `rcfd-api`: `solid_case_load_only_f1122`, `solid_case_excluded_sets_f1120`, `--lib`, `baseline_hashes`; `rcfd-fem`: `nodal_mass_f1122`; `rcfd-mcp`: `excluded_role_f1120`, `region_roles_f1117`, `validate_case_f1032`, `setup_graph_f1076`, `list_features_f1114`, `list_features_f1026`; `rcfd-cli`: `docs_site` | pass | rule 3, rule 7 | pass | exact | unchanged default output |

No row is a validation: no agreement with a measured case is claimed.

**Mutations**, each on a `git archive` copy, made and run once:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | the row of D1 removed | V1 |
| MU2 | a load-only part without shared nodes is skipped and not refused | Y (committed as `solid_case_load_only_combined_f1122.mutation.patch`) |
| MU3 | the old text for a missing set | Y |
| MU4 | the old numbering text | KT |
| MU5 | `excluded_sets.rs`: the surface sets keep the old element numbers | K |
| MU6 | equal weights in place of the shares | G1 or G2 |
| MU7 | the moment of a mapped load is dropped | G1 |

**The run.** Release, `CARGO_BUILD_JOBS=2`. Clippy on the new tests first, one build, each test once; the mutations; `rustfmt --check`
on the tracked `.rs` files of `rcfd-api` and `rcfd-mcp`; clippy of both with `--all-targets -- -D warnings`; `git apply --check` on every
tracked `*.mutation.patch`; `scripts/roadmap_proposals.py check`; `scripts/process_report.py --check`. Then one hosted gate, which the lead reads.

## Decision rule

**Done** if every row is met in the one run and every mutation is caught by what it names. **Partial** if a row is missed or a mutation
survives. If a combination gives a wrong result, it is corrected in `solid_case/load_only.rs`, the corrected check is registered in an
addendum before its run, and the first result stays on record. A correction of a faulty test set-up only is reported beside the result and
leaves the decision to the lead. The status of F-1122 does not change with this ADR.

## What is not covered

Rigid with excluded and `rigid_sets.<name>.element_set` (F-1121). The three keys together. The other analyses of a combined case: they take
the same built model, which K compares by its static and modal results. Conflicts of roles between sets of different names that share
elements (D1). Shells and beams.

## Addendum 1: the first run, two faults of its set-up, and the corrected run (2026-12-22)

Written after the one run of every registered test (code of 4eebd9ba0) and before any corrected run and any mutation. All rows but
two were met in it. No library code and no limit changes.

**K and KT stopped at their fourth of 24 members.** K1 Hex8 static, Hex8 modal and Tet10 static were equal. K1 Tet10 modal was refused by
the eigensolver: 200 iterations, residuals of the first two pairs 1.9e-10 and 1.4e-10 against its tolerance of 1e-10 in the relative
measure. No comparison was made there or after it, so 20 members are **not measured**. The likely cause is the measure: the first two bending
modes of this slender bar lie far below the largest eigenvalues of a Tet10 mesh, and the relative residual then stops at the rounding of `K x`. The
case key `residual_test = "backward"` (ADR 0354) is made for that. If it is so, the mesh by hand is refused in the same words.

Correction: the Tet10 modal cases take `residual_test = "backward"`; all else stays. One row is added:

| # | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| KR | K1 Tet10 modal with the default measure, on the mesh by hand: refused with the message of the case with the key | equal messages | ADR 1279 D2, as K | equal | exact | code verification |

`k_kt_the_exclusion_gives_the_bits_of_the_mesh_by_hand` stays as an ignored record; `k_kt_kr_the_exclusion_corrected` has every member.

**`nodal_mass_f1122` failed with the Euler load at twice its value (2.000).** That is the mutation MU7 of ADR 1282, not the code: the test
binary was the mutated one of 01:05. The mutations of ADR 1282 were built on a copy in the same `CARGO_TARGET_DIR`; cargo gives the copy's crates
the same file names and takes a build that is newer than the sources as fresh, and `rcfd-fem` has not changed since. The registered
run of ADR 1282 was made before its mutations and is not touched by this. In the run above, a build left by a copy may have been
used elsewhere too, so the whole run is repeated: every crate of the workspace is removed from the target folder first, and mutations get a target
folder of their own from now on.

The corrected run is the full list of the registration, once.

## Addendum 2: results (2026-12-22)

The numbers are those of the corrected run (addendum 1; library code of 4eebd9ba0, tests of 48bbd7d03), made once after every crate
of the workspace had been removed from the target folder. The rows met in the first run have the same numbers in both.

| # | Measured | Limit | Met |
|---|---|---|---|
| K | first run: 3 equal, then the set-up failed, 20 not measured; corrected run: `.vtu` and report equal, 24 of 24 | 24 of 24 | yes, in the corrected run |
| KT | 24 of 24, in the corrected run | 24 of 24 | yes, in the corrected run |
| KR | the two messages are equal: the mesh by hand misses the eigensolver's tolerance in the same digits | equal | yes |
| C1 | 1.33e-5 (865.1093 Hz against 865.0978) | 1e-3 | yes |
| C2 | 2.75e-14 | 1e-9 | yes |
| N1 | 0.201 | >= 1e-3 | yes |
| G1 | 1.39e-15 | 1e-8 | yes |
| G2 | 1.11e-15 | 1e-8 | yes |
| N2 | without `b` 0.155, without the masses 0.556 | >= 1e-8 | yes |
| Y | 8 of 8 | 8 of 8 | yes |
| L1 | refused at `solver` with its line, the message of the mesh by hand, no file | as stated | yes |
| L2 | equal | equal | yes |
| V1, V2 | as stated | as stated | yes |
| X1 | all pass, unedited; first run: `nodal_mass_f1122` failed on a mutated binary (addendum 1); corrected run: passes | pass | yes, in the corrected run |

**No combination gave a wrong result.** Only the two texts of D2 were wrong. **The role is no longer held**: the row of D1 breaks
none of the tests of X1. The registry entry and the schema row stay out, as ADR 1282 records.

**Mutations** (a copy with a target folder of its own, each made and run once, each log shows `rcfd-api` compiled again):

| Id | Caught by | As registered |
|---|---|---|
| MU1 | V1, and V2 | yes |
| MU2 | Y (3, 4 and 5) | yes |
| MU3 | Y (1 and 2) | yes |
| MU4 | KT | yes |
| MU5 | K, and L2, C1, Y | yes |
| MU6 | G1 (1.3e-5) and G2 (0.095), and C1, C2 | yes |
| MU7 | G1 (0.13) | yes |

MU6 passes K, since both sides of K use the same weights: K compares the exclusion alone, G and C the load-only part.

**Rule 7.** `rustfmt --check` on the tracked `.rs` files of `rcfd-api` and `rcfd-mcp`: exit 0. Clippy of both with `--release --all-targets
-- -D warnings`: exit 0. `git apply --check`: 379 of 379 patches.

**Deviations.** (1) Addendum 1: the measure of the Tet10 modes, and the whole run repeated. (2) Clippy on the new tests was run
before the first run and again before the corrected one.

**What a user should know.** An exclusion that takes a part of a load-only set makes its mass and its loads smaller without a warning, as ADR 1279 D2
says of every set. A static case that the exclusion leaves with a loose piece is refused at `solver`, which has a line only if the file has that
table (D4).

**Not run**: the ignored records; the other analyses of a combined case; rigid sets by element set (F-1121). The hosted gate is started
after this addendum is committed; its result is the lead's to read.

**Decision by the registered rule.** Every row is met and every mutation is caught. A correction of a faulty set-up leaves the decision to the lead.
Proposed: **done**.

Size (actual): done; 0; 0; 0; about 250000 (an estimate, not counted)

## Open questions for the maintainer

None. The question of ADR 1282 on the schema row and the registry entry stands; the role no longer depends on it.

## For the lead: roadmap entries

> Status: done.

> ADR 1285, 2026-12-22, done: load-only sets together with mesh.excluded_sets and with rigid sets over node sets of the case. The exclusion comes first: in six combinations on Hex8 and Tet10, static and modal, the .vtu bytes and the report equal those of a mesh made by hand without the excluded part (24 of 24); with half the block excluded the first frequency is within 1.3e-5 of the closed form (limit 1e-3); a rigid set on the shared nodes agrees with a model made by library calls to 1.4e-15 (limit 1e-8); 8 of 8 contradictory combinations are refused at key and line; validate_case and inspect_mesh give the role load_only, and VC260 where the set is also excluded or rigid; 7 of 7 mutations caught. Earlier miss, which stays on record: the first run did not reach 20 of the 24 comparisons, because its Tet10 modes missed the eigensolver's relative tolerance; the corrected set-up takes the backward measure.
