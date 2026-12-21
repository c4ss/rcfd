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
