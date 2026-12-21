# ADR 1271: F-533 registration: life, damage rate and safety factor at the nodes from the [fatigue] block of the solid case file

Status: **REGISTERED 2026-12-21, written before any code of F-533 and before any run of its checks.** Before this text no
library or test code of F-533 was written and nothing of it was compiled or run. Results go in the addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f533-solid-fatigue-block.md` ([the brief](briefs/f533-solid-fatigue-block.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f533-solid-fatigue-block`, base
0cf0230e6 (the fixed commit of every comparison below), scratch folder
`E:/projects/cfd/w49i-work/f533-solid-fatigue-block-scratch`.

Size (agent): done; 0; 0; 0; 300000

## The item

The acceptance of F-533 in `docs/roadmap.json`: "Every limit not stated here is registered in the ADR before the run. A
solid case with a harmonic step and a fatigue block (curve, mean-stress correction, equivalent stress, design life) writes
the fields of life, damage rate and safety factor at the nodes; on the plate with a hole of ADR 0449 the written fields
equal the library's within 1e-12, a case without a fatigue block gives bit-identical outputs, and a mean at or above the
strength is refused with the point and the case path." Its clauses: (a1) the three fields are written; (a2) they equal the
library's on that plate; (a3) a case without the block keeps its bytes; (a4) the refusal.

## What was read, and what already exists

`crates/rcfd-fem/src/fatigue.rs` and `tests/sa_fatigue.rs` (F-413,
[ADR 0449](0449-f413-registration-stress-life-rainflow-miner.md)); the section of
[ADR 0872](0872-f435-registration-solid-case-viscoelastic-creep-fatigue-random.md) in `crates/rcfd-api/src/solid_case.rs`;
its tests; `docs/solid-case-file.md`; `rcfd_io::vtk::fe_vtu_string` and `rcfd_io::native_mesh`.

1. The item was written on 2026-11-14. Since then F-435 part 2 (ADR 0872, 2026-11-29) gave the file the table `[fatigue]`:
   `mean_loads`, `alternating_loads`, `frequency`, the Basquin curve with `endurance`, `mean_stress` with its strength,
   `equivalent` and `design_life`. The harmonic step is the block's own alternating case, solved by `DirectHarmonic` at
   `frequency`. The run evaluates `FatigueField::harmonic` at every node.
2. The field is computed and then dropped: the `.vtu` has `mean_displacement`, `re_1` and `im_1`, and the report has the one
   node of largest damage. **Clause a1 is what is missing.**
3. A mean at or above the strength is already refused by the library with `point <p>` (`p` the node, since the points of the
   field are the nodes), and `run_part2` gives it the key `fatigue` and that table's line. No test shows it.
4. The outputs of `fatigue_cantilever.toml` are pinned by digests in `solid_case_nl_transient_f1142.rs` (`R0_FILES`) and
   `solid_nl_transient_f1144.rs` (`R0`), and the digest of `intermediate_schema()` is pinned in
   `solid_case_nl_transient_f1142.rs`, `solid_case_nonlinear_default_bits_f973.rs`, `solid_node_set_selectors_f1028.rs` and
   `solid_rigid_modes_f1080.rs`.

## Design

**D1. The key `fatigue.fields`**, a boolean, default `false`. With `true` the `.vtu` of the run gains three point arrays of
one component after `im_1`: `life` (cycles, `PointFatigue::life`), `damage_rate` (1/s, `FatigueField::damage_rate`) and
`safety_factor` (`PointFatigue::safety_factor`), the last only with `design_life`. Every number is copied from the
`FatigueField` of the run, which the library's own function made; nothing is computed a second time.

*Why a key.* Rule 3 and item 4 above: a `[fatigue]` case of today must keep its bytes, so the arrays are asked for. Name
and type follow the switches of the neighbouring tables (`random_vibration.stress`, `rotating.coriolis`). Taken on the
maintainer's standing instruction of 2026-11-11 (take the recommendation).

**D2. Read outside the schema**, as `rotating.campbell` (ADR 0920 D1), `creep_materials.<name>.activation` (ADR 0923) and
`mesh.prisms` (ADR 1153) are: the key is taken out of the table before the schema check and read from the raw file. A schema
row would change the digest of `intermediate_schema()` in four existing tests, which are not to be edited. The cost is that a
schema listing, and what is generated from it, does not show the key; `docs/solid-case-file.md` does.

**D3. Refusals**, each at `fatigue.fields` with its line: a value that is not a boolean; `true` with `output.vtu = ""`
(there is no file to write the fields in).

**D4. An infinite life** (zero amplitude, or an amplitude at or below `endurance`) is written as `inf`, the text the writer
gives every infinite `f64`, with `damage_rate` 0; `safety_factor` is `inf` where no factor reaches the design life. A reader
that does not take `inf` in an ASCII array can use `damage_rate`, which is finite at every node. No such reader was
tried (none is installed here).

**D5. The refusal of the mean** stays as it is (item 3): key `fatigue`, the line of the table, and the library's text with
the point, the mean, the strength and the correction. "The case path" of the acceptance is read as the dotted path in
the case, as in every diagnostic of this file. No file is written by a refused run.

The code goes in a module of its own, `crates/rcfd-api/src/solid_case/fatigue_fields.rs`; `solid_case.rs` gets the calls, the
flag in `Part2Analysis::Fatigue`, and a scalar-array argument in the private `.vtu` helper.

## The plate

The plate of ADR 0449 (K1 to K3), built by the same calls as in `sa_fatigue.rs` (`plate_map`, 24 x 24 x 1 Hex20, `r/W` =
0.05, `E` = 2e11, `nu` = 0, `rho` = 7850), its mesh written with its sets to a native mesh file (`.rcfdmesh`, raw bits) which
the case names. Supports `ymin` y, `ymax` x, `zmin` z; loads on the surface set `right`: `alternating` 50 MPa (ADR 0449's)
at 100 rad/s (ADR 0449's) and `mean` 100 MPa along x. Basquin 900 MPa, -0.09 (ADR 0449's); Goodman with 600 MPa (ADR
0449's `SU`); von Mises; design life 1e6 cycles. ADR 0449 ran the plate without a mean; the mean case is added because
the block requires one and because the correction is part of the acceptance.

**Arithmetic.** Kirsch (as cited in ADR 0449): `3 sigma` at the hole edge, so amplitude 150 MPa and mean 300 MPa. Goodman:
`150/(1 - 300/600)` = 300 MPa; life `(300/900)^(1/-0.09)/2` = 1.000731e5. Strength at 1e6 cycles `900 (2e6)^-0.09` =
243.865 MPa; the factor on the whole stress `lambda = S/(sa + S sm/su)` = 243.865/(150 + 121.933) = 0.896785. F-413 allows 3
percent on the stress. With both stresses times `1 + e`, `|e| <= 0.03`: the life ratio is in [0.513314, 1.948124] and the
safety-factor ratio, exactly `1/(1 + e)`, in [0.970874, 1.030928]. ADR 0449 measured `e` = +1.23 percent, which gives
0.760829 and 0.987849.

**The refused plate**: `mean` 250 MPa, so about 759 MPa at the hole edge against 600 MPa.

## Checks

The test is `crates/rcfd-api/tests/solid_case_fatigue_fields_f533.rs`. "Library" is the test's own route through
`solve_static`, `DirectHarmonic`, `nodal_average` and `FatigueField::harmonic` on a model built by library calls. The measure
of A1 to A3 and E1 is the largest relative difference over the nodes, two infinities counting as equal and an infinity against
a finite number as infinite.

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A0 | a1 | the plate's `.vtu` has `life`, `damage_rate` and `safety_factor` as point arrays of one component, after the three old ones, one number per node | 3 of 3 | acceptance of F-533 | 3 | 1 | code verification |
| A1 | a2 | `life` as read from the `.vtu` against the library, every node | `<= 1e-12` relative | acceptance of F-533 | 0 | inf | code verification |
| A2 | a2 | `damage_rate` likewise | `<= 1e-12` relative | acceptance of F-533 | 0 | inf | code verification |
| A3 | a2 | `safety_factor` likewise | `<= 1e-12` relative | acceptance of F-533 | 0 | inf | code verification |
| K1 | a2 | written life at (0, r) over the hand life 1.000731e5 | in [0.513314, 1.948124] | acceptance of F-413 (3 percent on the stress), arithmetic above | 0.7608 | 1.48 | solution verification |
| K2 | a2 | written safety factor at (0, r) over 0.896785 | in [0.970874, 1.030928] | as K1 | 0.9878 | 1.02 | solution verification |
| E1 | a1 | the plate with `endurance` = 60 MPa: the three fields against the library, with at least one infinite and one finite life | `<= 1e-12` relative | acceptance of F-533 | 0 | inf | code verification |
| E2 | a1 | the plate without `design_life`: `life` and `damage_rate` written with the numbers of A1 and A2, no `safety_factor` | as stated | D1 | as stated | 1 | code verification |
| R1 | a4 | the refused plate: one diagnostic, path `fatigue`, the line of `[fatigue]`, text naming `point <p>` and `at or above the strength`, `p` the first node in order whose library mean is at or above 600 MPa; no file written | as stated | acceptance of F-533 | as stated | 1 | code verification |
| R2 | a4 | as R1 with `soderberg`, `yield_strength` 250 MPa and the mean of 100 MPa, without `fields` | as stated | acceptance of F-533 | as stated | 1 | code verification |
| R3 | D3 | `fields = 1`, `fields = "yes"`, `fields = true` with `vtu = ""`: path `fatigue.fields` and its line; `field = true`: `unknown setting` at `fatigue.field` | 4 of 4 | D2, D3 | 4 | 1 | code verification |
| D1 | a3 | the digest tests of the cases without the key, unedited: `solid_case_nl_transient_f1142`, `solid_case_part2_default_bits_f435`, `solid_case_advanced_default_bits_f435`, `si_solid_case_default_bits`, `solid_case_nonlinear_default_bits_f973`, `solid_case_hyperelastic_default_bits_f621`, `solid_nl_transient_f1144` (`rcfd-mcp`) | pass | acceptance of F-533; rule 3 | pass | 1 | unchanged default output |
| D2 | a3 | the plate without the key and with `fields = false`: `.vtu` equal byte for byte; with `true`: equal once the three arrays are taken out; the three reports equal without `outputs` | equal | rule 3 | equal | 1 | unchanged default output |
| D3 | a3 | `schema()` and `intermediate_schema()` digests: `solid_node_set_selectors_f1028`, `solid_rigid_modes_f1080`, unedited | pass | rule 3 | pass | 1 | unchanged default output |
| X1 | rule 7 | `solid_case_part2_f435`, `feature_registry_f1112`, `feature_registry_f1113`, `baseline_hashes`, `rcfd-api --lib`, `docs_site`, `solid_cli_f405` (`rcfd-cli`), `solid_tools_f405` and `f1191_solid_run_text` (`rcfd-mcp`), unedited | pass | rule 7 | pass | 1 | unchanged default output |
| N1 | a2 | negative control of A1: the library's life without the mean-stress correction against the written life, largest relative difference | `> 1e-3` | the row A1 it controls; its limit is 1e-12 | 1 | 1e3 | code verification (negative control) |

No row is a validation: the acceptance claims no agreement with a measured case.

**Mutations**, each on a `git archive` copy, made and run once:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | `damage_rate` writes the damage per cycle | A2 (committed as `solid_case_fatigue_fields_f533.mutation.patch`) |
| MU2 | the arrays of life and safety factor swapped | A1, A3 |
| MU3 | an absent key read as `true` | D2 |
| MU4 | `run_part2` evaluates the field with a zero mean | A1 or R1 |
| MU5 | the refusal of `true` with no `.vtu` removed | R3 |
| MU6 | the nodes written in reverse order | A1 |

### The registered run

`CARGO_TARGET_DIR` under the scratch folder, `CARGO_BUILD_JOBS=2`, release. Built once with `--no-run` (`rcfd-cli` and
`rcfd-runner` first, for the tests of `rcfd-mcp`), then each test once: the new test, D1, D3 and X1; the mutations;
`rustfmt --check` on the tracked `.rs` files of `rcfd-api`; `cargo clippy -p rcfd-api --release --all-targets -- -D warnings`;
`git apply --check` on every tracked `*.mutation.patch`; `scripts/roadmap_proposals.py check`; `scripts/process_report.py
--check`. Then one hosted gate, whose result the lead reads.

## Decision rule

**Done** if every row holds in the one run with no amendment and each mutation is caught by what it names. **Partial** if a row
is missed, met only after an amendment, or a mutation survives. **Todo** if the run cannot be made.

## What is not covered

Fatigue on `[harmonic]` or `[direct_harmonic]` tables of the file (they stay one analysis per case, ADR 0872 D6); more than
one frequency; the power and table curves and the compressive credit of the library; counted and spectral fatigue; fields at
the integration points; the numbers of all nodes in the JSON report; the key in the schema listing, the Studio inventory and the
feature registry's conditions (D2).

## Addendum 1: results (2026-12-21)

Commits: 5e0bb6419 (this registration alone), 5df6668bd (code, page, test, patch), then this addendum with the proposal
file. Release profile; every registered test run once, on the text of 5df6668bd; no amendment.

| # | Measured | Limit | Met |
|---|---|---|---|
| A0 | the three arrays after the three old ones, one component, 4275 nodes | 3 of 3 | yes |
| A1 | 0, bits equal at 4275 of 4275 nodes | 1e-12 | yes |
| A2 | 0, bits equal | 1e-12 | yes |
| A3 | 0, bits equal | 1e-12 | yes |
| K1 | 0.755316 (life 7.558685e4, at the node (0, r, t) of largest damage) | [0.513314, 1.948124] | yes |
| K2 | 0.987530 (factor 0.885603) | [0.970874, 1.030928] | yes |
| E1 | 0 in the three fields, bits equal; 1498 of 4275 lives infinite | 1e-12; some of each | yes |
| E2 | five arrays, no `safety_factor`; the numbers of A1 and A2 | as stated | yes |
| R1 | `fatigue`, line 34: "point 450: mean stress 6.103209665195289e8 at or above the strength 6e8 (Goodman)"; first node 450; 0 files | as stated | yes |
| R2 | `fatigue`, line 34: "point 475: mean stress 2.6169732640566283e8 at or above the strength 2.5e8 (Soderberg)"; first node 475; 0 files | as stated | yes |
| R3 | 4 of 4, each at its key and line 42 | 4 of 4 | yes |
| D1 | passed: `solid_case_nl_transient_f1142` 7, `solid_case_part2_default_bits_f435` 1, `solid_case_advanced_default_bits_f435` 1, `si_solid_case_default_bits` 1, `solid_case_nonlinear_default_bits_f973` 2, `solid_case_hyperelastic_default_bits_f621` 1, `solid_nl_transient_f1144` 4 | pass | yes |
| D2 | bytes equal in both comparisons; three reports equal | equal | yes |
| D3 | passed: `solid_node_set_selectors_f1028` 9 (2 ignored), `solid_rigid_modes_f1080` 12 | pass | yes |
| X1 | passed: `solid_case_part2_f435` 6 (1 ignored), `feature_registry_f1112` 6, `feature_registry_f1113` 7, `baseline_hashes` 3 (1 ignored), `rcfd-api --lib` 161 (5 ignored), `solid_cli_f405` 5, `solid_tools_f405` 5 (2 ignored), `f1191_solid_run_text` 1, `docs_site` 2 (deviation 1) | pass | yes |
| N1 | 0.99961 | > 1e-3 | yes |

**Mutations** (`git archive` copy of 5df6668bd, each run once; each log shows `rcfd-api` compiled again):

| Id | Caught by | As registered |
|---|---|---|
| MU1 | A2 (0.937), E1 | yes |
| MU2 | A1, A3 (1.0 each), A0, K1, K2, E1 | yes |
| MU3 | D2 | yes |
| MU4 | A1 (0.99961), R1, and A2, A3, K1, K2, E1, N1, R2 | yes |
| MU5 | R3 | yes |
| MU6 | A1 (1.0), K1, E1 | yes |

**Rule 7.** `rustfmt --check` on the 498 tracked `.rs` files of `rcfd-api`: exit 0. `cargo clippy -p rcfd-api --release
--all-targets -- -D warnings`: exit 0. `git apply --check`: 360 of 360 patches. `scripts/roadmap_proposals.py check` passes.
`scripts/process_report.py --check`: one failure, `docs/adr/index.md` is not current (rule 9, the lead's file).

**Deviations.** (1) `docs_site` was run after the others, on the text with this addendum. (2) The test also prints and
requires that the node of largest damage lies at (0, r), a condition of K1 and K2 that the table does not list.

**Not run**: the ignored heavy records of the existing files; a reader of the `.vtu` on an `inf` (D4). The hosted gate is
started after this addendum is committed; its result is the lead's to read.

**Decision by the registered rule: done.** Every row met in the one run, no amendment, every mutation caught by what it names.

Size (actual): done; 0; 0; 0; about 330000

## Open questions for the maintainer

None that hold the item. For information: `fatigue.fields` is outside the schema (D2). A schema row would show it in the
listings and change one pinned digest in each of four existing tests; the recommendation is to leave it, as for
`rotating.campbell`, until those keys are moved together.

## For the lead: roadmap entries

> Status: done.

> ADR 1271, 2026-12-21, done: fatigue.fields = true in the [fatigue] block of the solid case file (ADR 0872) writes the point arrays life, damage_rate and, with design_life, safety_factor into the .vtu, copied from the library's FatigueField; on the plate with a hole of ADR 0449 (4275 nodes, Goodman, a mean added) every written number has the bits of the library's (limit 1e-12), the life at the hole edge 0.755 and the safety factor 0.988 of the hand values from 3 sigma; a mean at or above the strength is refused at fatigue with the point and the line; cases without the key keep their bytes; 6 of 6 mutations caught.
