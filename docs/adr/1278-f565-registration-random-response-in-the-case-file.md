# ADR 1278: F-565 registration: the stress table, the correlated patterns and `type = "random"` of the random response in the solid case file

Status: **REGISTERED 2026-12-22, written before any code of F-565 and before any run of its checks.** Before this text no
library or test code of F-565 was written and nothing of it was compiled or run. Results go in the addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f565-random-response-case.md` ([the brief](briefs/f565-random-response-case.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f565-random-response-case`, base
879e61daf (the fixed commit of every comparison below), scratch folder
`E:/projects/cfd/w49i-work/f565-random-response-case-scratch`.

Size (agent): done; 0; 0; 0; 400000

## The item

The acceptance of F-565 in `docs/roadmap.json`: "Every limit not stated here is registered in the ADR before the run. A case
with analysis = "random", a spectrum table, a force load set or a base direction and a modal damping ratio gives the
root-mean-square displacement, stress, von Mises stress and zero-crossing rate of the library call on the same model bit for
bit; a case without the new keys keeps its bits and the baseline hashes are unchanged; a negative spectrum value, a
non-increasing frequency list and a correlation that is not positive semi-definite are refused with the key and the entry."
Its clauses: (a1) the case is read with `analysis = "random"`; (a2) the four results, bit for bit, for a force and for a base
direction; (a3) default bits; (a4) the three refusals. The goal of the brief adds the CLI to a2.

## What was read, and what already exists

`crates/rcfd-fem/src/random.rs` and `tests/sa_random.rs` (F-417,
[ADR 0477](0477-f417-registration-random-vibration-by-modal-superposition.md)); the part of
[ADR 0872](0872-f435-registration-solid-case-viscoelastic-creep-fatigue-random.md) in `crates/rcfd-api/src/solid_case.rs` and its
tests; [ADR 1271](1271-f533-registration-fatigue-fields-of-the-solid-case-file.md); `docs/solid-case-file.md`;
`crates/rcfd-cli/src/cmd_solid.rs` and `tests/solid_cli_f405.rs`; `crates/rcfd-api/rules/feature_registry.json`.

1. The item was written on 2026-11-14. Since then F-435 part 2 (ADR 0872 D5, 2026-11-29) gave the file the table
   `[random_vibration]`: the spectrum table, `excitation` = `force` (the sum of the case's loads) or `base` with `direction`,
   `damping_ratio`, the node set of the outputs, and `stress`. `rcfd solid` runs it (ADR 0873). The report has `m0`, `rms` and
   `zero_crossing_rate` per output.
2. The stress is computed at every integration point and then dropped: the report has the one largest root-mean-square von
   Mises stress. **The stress part of a2 is missing.**
3. The library takes several force patterns with a correlation matrix (ADR 0477 D4); the file has one pattern and no
   correlation. **The third refusal of a4 has no key to be made at.**
4. `[analysis] type` knows `static` and `modal`, and `[analysis]` beside `[random_vibration]` is refused. **a1 is missing in its
   letter.**
5. A negative value and a non-increasing frequency are refused at `random_vibration.spectrum_values` and
   `random_vibration.spectrum_frequencies` with the index. A zero frequency or value on a `log_log` table is refused by the
   library, at `random_vibration`, not at the key.
6. The digest of `schema()` is pinned in `solid_case_nl_transient_f1142.rs` (`s1_schemas_gain_only_the_new_keys`) and
   `solid_rigid_modes_f1080.rs`, that of `intermediate_schema()` in those and in `solid_case_nonlinear_default_bits_f973.rs` and
   `solid_node_set_selectors_f1028.rs`. The outputs of `random_bar_force.toml` are pinned in
   `solid_case_nl_transient_f1142.rs` and `solid_nl_transient_f1144.rs`.

## Design

**D1. `random_vibration.stress_table`**, a file name; absent: no table (the case of today). With it (and `stress = true`) the
run writes a CSV file into the output directory, one row per integration point in the order of `RandomStress`, with the columns
`point,x,y,z,rms_xx,rms_yy,rms_zz,rms_xy,rms_yz,rms_zx,rms_von_mises,von_mises_rate`: the position (m), `RandomStress::rms` of the
six components and `rms_von_mises` (Pa), and `von_mises_rate` (Hz; an empty cell where the library gives `None`, at zero
stress). Each number is written in the shortest form that reads back to the same `f64` (Rust's `{:e}`). The file is named under
`outputs.stress_table` of the report. A table and not a `.vtu`: the library's stress lives at the integration points, and a nodal
value would be a new quantity. The precedent is `rotating.table`. Refused at the key: not a string, empty, `stress` not
`true`, the name of `output.report` (the report would overwrite it).

**D2. `random_vibration.patterns`**, a list of names of loads, and **`random_vibration.correlation`**, a square list of lists, for
`excitation = "force"`. Each named load is one pattern, in the order of the list; row and column `i` of the matrix belong to
entry `i`. The library call is `Excitation::forces(patterns, spectra, correlation)`, each pattern the `nodal_load_vector` of the
model with that load alone. Every pattern has the spectrum of the table: another level is a load scaled by the square root of the
factor; another shape is not covered. Without `correlation` the patterns are uncorrelated (the library's `None`); without
`patterns` the run is that of today, one pattern of all loads. Two loads that act as one are two patterns with correlation 1.
Refused at `patterns`: not a list of names, an empty list, a load that does not exist, a load named twice, a load of the case in no
pattern, `excitation = "base"`. Refused at `correlation`: without `patterns`; an entry that is not a number, with its row and
column; and what the library refuses, with its text: the size, a diagonal entry that is not 1, an asymmetric pair, and "not
positive semi-definite: Cholesky pivot `j`", `j` being the entry (pattern) at which the matrix fails. The matrix is checked when the
file is read, by the library's own check through `Excitation::forces`, not by a second one.

**D3. `[analysis] type = "random"`** beside `[random_vibration]` is accepted and changes nothing: the table alone keeps selecting
the analysis. Refused: at `analysis.type` without `[random_vibration]`; at any other key of `[analysis]`, since the settings of
this analysis are in its table. The other two types beside `[random_vibration]` stay refused as today.

**D4. Read outside the schema**, all four, as `fatigue.fields` (ADR 1271 D2), `nonlinear.indefinite_retry` (ADR 1270) and
`rotating.campbell` (ADR 0920 D1): the keys are taken out before the schema check and read from the raw file. A schema row or an
appended enum value changes a digest of item 6, in tests that are not to be edited. The cost: a schema listing does not show the
keys, and the registry's condition `rv_analysis` still names every `[analysis]` as a conflict (its values are checked against the
schema's; the registry refuses nothing). `docs/solid-case-file.md` has the keys.

**D5.** On a `log_log` table a zero frequency or value is refused at `spectrum_frequencies` or `spectrum_values` with its index.

D1 to D5 are taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation). The code is in
`crates/rcfd-api/src/solid_case/random_keys.rs`; `solid_case.rs` gets the calls and one field of `Part2Analysis::Random`.
`rcfd-cli` gets `rcfd-fem` (a workspace crate) as a dev-dependency, so that its test makes the library call in its own binary.

## The model

The cantilever of ADR 0477 (check S8): Hex8, 1 x 0.1 x 0.08 m, 16 x 2 x 2, `E` = 2.1e11, `nu` = 0.3, `rho` = 7850, clamped at
`xmin`; 8 modes at tolerance 1e-12 (`backward`), 1 thread, damping ratio 0.02. Loads: `a_tip`, nodal force (0, 1, 0) N on
`xmax`; `b_side`, traction (0, 0, -100) Pa on `zmax`; `c_axial`, nodal force (1, 0, 0.5) N on `xmax`. Spectrum 1, 2, 0.5 at 5, 500,
2000 Hz. Outputs x, y, z of `xmax` (9 nodes, 27 outputs); stress at 64 x 8 = 512 points. Correlated case: `patterns = ["c_axial",
"a_tip", "b_side"]` (not in name order), `rho_12` = 0.5, `rho_13` = -0.3, `rho_23` = 0.2, determinant 1 + 2 (0.5)(0.2)(-0.3) - 0.25 -
0.09 - 0.04 = 0.56, so positive definite. Base case: direction (0, 1, 1), `log_log`.

**Not positive semi-definite**: `rho_12` = 0.9, `rho_13` = -0.9, `rho_23` = 0.9: every pair is admissible, the determinant is 1 -
1.458 - 2.43 = -2.888, and the pivots are 1, 0.19 and -2.888/0.19 = -15.2, so the entry is 2.

## Checks

The tests are `crates/rcfd-api/tests/solid_case_random_f565.rs` and `crates/rcfd-cli/tests/solid_random_f565.rs`. "Library" is the
test's own route through `modal_analysis`, `ModalBasis::from_result`, `RandomSolver` and `RandomResponse` on a model built by library
calls. The written numbers are those of `report.json` (`m0`, `rms`, `zero_crossing_rate`) and of the stress table (positions, six
rms stresses, von Mises, rate), read from the files. The measure of A1 to A5 is the count of numbers whose bits differ.

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A0 | a2 | the stress table has the header of D1 and one row per integration point, and the report names it under `outputs` | 512 rows | D1 | 512 | 1 | code verification |
| A1 | a1, a2 | force, the loads as one pattern, `[analysis] type = "random"`: written against library | 0 differ | acceptance of F-565 | 0 | 1 | code verification |
| A2 | a2 | base direction, `log_log` | 0 differ | acceptance of F-565 | 0 | 1 | code verification |
| A3 | a2, a4 | the three correlated patterns | 0 differ | acceptance of F-565 | 0 | 1 | code verification |
| A4 | a2 | the three patterns without `correlation`, against the library's `None` | 0 differ | acceptance of F-565 | 0 | 1 | code verification |
| A5 | a2, the goal | the cases of A1, A2 and A3 by `rcfd solid <case> --out <dir>`, exit code 0, against the library call in the test binary of `rcfd-cli` | 0 differ | acceptance of F-565 | 0 | 1 | code verification |
| K1 | a2 | the bar of ADR 0872 (`random_bar_force.toml`, `nu` = 0, uniaxial) with a stress table: largest `abs(rms_von_mises/rms_xx - 1)` | `<= 1e-10` | acceptance of F-417 | 0 | inf | code verification |
| K2 | a2 | correlation all ones against one pattern of all loads: `m0` over its largest value, and the squared rms stresses over the largest at the point | `<= 1e-12` each | acceptance of F-417 | 1e-15 | 1e3 | code verification |
| K3 | a2 | A4 against the sum of three runs with one load each, the measures of K2 | `<= 1e-12` each | ADR 0477 check S9 | 4e-15 | 250 | code verification |
| R1 | a4 | `spectrum_values = [1.0, -2.0, 0.5]`: path `random_vibration.spectrum_values`, its line, `index 1 is -2` | as stated | acceptance of F-565 | as stated | 1 | code verification |
| R2 | a4 | `spectrum_frequencies = [5.0, 2000.0, 500.0]`: path `random_vibration.spectrum_frequencies`, its line, `not increasing: index 2` | as stated | acceptance of F-565 | as stated | 1 | code verification |
| R3 | a4 | the matrix above: path `random_vibration.correlation`, its line, `not positive semi-definite` and `pivot 2` | as stated | acceptance of F-565 | as stated | 1 | code verification |
| R4 | a4, the goal | R1 to R3 by `rcfd solid` with and without `--check`: exit code 3, the line and the path on stderr, no file written | 6 of 6 | acceptance of F-565 | 6 | 1 | code verification |
| R5 | D2 | `correlation`: size 2 x 2 for three patterns; diagonal 0.5; an asymmetric pair; a string at row 1, column 2; without `patterns`: each at the key and its line | 5 of 5 | D2 | 5 | 1 | code verification |
| R6 | D2 | `patterns`: a string; an empty list; an unknown load; a load twice; a load left out; with `excitation = "base"`: each at the key and its line | 6 of 6 | D2 | 6 | 1 | code verification |
| R7 | D1 | `stress_table`: a number; empty; without `stress`; the report's name: each at the key and its line | 4 of 4 | D1 | 4 | 1 | code verification |
| R8 | D3, D5, D4 | `type = "random"` without the table (`analysis.type`), with `modes` (`analysis.modes`), `type = "modal"` beside the table (`analysis`); zero at index 0 of each `log_log` list; `correlations`: `unknown setting` | 6 of 6 | D3 to D5 | 6 | 1 | code verification |
| D1 | a3 | the digest tests of the cases without the keys, unedited: `solid_case_nl_transient_f1142`, `solid_case_part2_default_bits_f435`, `solid_case_advanced_default_bits_f435`, `si_solid_case_default_bits`, `solid_case_nonlinear_default_bits_f973`, `solid_case_hyperelastic_default_bits_f621`, `solid_nl_transient_f1144` (`rcfd-mcp`) | pass | acceptance of F-565; rule 3 | pass | 1 | unchanged default output |
| D2 | a3 | `random_bar_force.toml`: with `[analysis] type = "random"` the report has the same bytes; with `stress = true`, the report with and without `stress_table` is equal once `outputs` is taken out, and without the key no table is written | equal | rule 3 | equal | 1 | unchanged default output |
| D3 | a3 | the schema digests: `solid_node_set_selectors_f1028`, `solid_rigid_modes_f1080`, unedited | pass | rule 3 | pass | 1 | unchanged default output |
| D4 | a3 | `baseline_hashes`, unedited | pass | acceptance of F-565 | pass | 1 | unchanged default output |
| X1 | rule 7 | `solid_case_part2_f435`, `solid_case_fatigue_fields_f533`, `feature_registry_f1112`, `feature_registry_f1113`, `f616_superelement_case`, `rcfd-api --lib`, `docs_site`, `solid_cli_f405` (`rcfd-cli`), `solid_tools_f405` and `f1191_solid_run_text` (`rcfd-mcp`), unedited | pass | rule 7 | pass | 1 | unchanged default output |
| N1 | a2 | negative control of A3: the library's uncorrelated rms von Mises stress against the written one of A3, largest relative difference | `> 1e-3` | the row A3 it controls; its limit is 0 | 0.1 | 100 | code verification (negative control) |

No row is a validation: the acceptance claims no agreement with a measured case.

**Mutations**, each on a `git archive` copy, made and run once:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | the correlation is dropped before the library call | A3 (committed as `solid_case_random_f565.mutation.patch`) |
| MU2 | the patterns taken in name order | A3 |
| MU3 | the columns `rms_yz` and `rms_zx` swapped | A1 |
| MU4 | the table written with 15 significant digits | A1 |
| MU5 | the check of the matrix at reading removed | R3 |
| MU6 | an absent `stress_table` read as `random_stress.csv` | D2 |
| MU7 | `type = "random"` accepted without the table | R8 |

### The registered run

`CARGO_TARGET_DIR` under the scratch folder, `CARGO_BUILD_JOBS=2`, release. `rcfd-cli`, `rcfd-runner` and `rcfd-mcp` are built
first, for the tests of `rcfd-mcp`. Clippy of the new tests goes before the run. Each test runs once: the two new tests, D1, D3, D4
and X1; the mutations; `rustfmt --check` on the tracked `.rs` files of `rcfd-api` and `rcfd-cli`; `cargo clippy -p rcfd-api -p
rcfd-cli --release --all-targets -- -D warnings`; `git apply --check` on every tracked `*.mutation.patch`;
`scripts/roadmap_proposals.py check`; `scripts/process_report.py --check`. Then one hosted gate, whose result the lead reads.

## Decision rule

**Done** if every row holds in the one run with no amendment and each mutation is caught by what it names. **Partial** if a row
is missed, met only after an amendment, or a mutation survives. **Todo** if the run cannot be made.

## What is not covered

A spectrum of its own per pattern; complex cross-spectra and frequency-dependent coherence (F-567); random fatigue from the file
(F-566); the rate of a single stress component; stresses at the nodes and any `.vtu` of this analysis; shells; the keys in the
schema listing, the Studio inventory and the feature registry (D4).

## Amendment 1 (2026-12-22): the rms displacement is in no written file

Written after the first draft of the code and of the tests, before anything of F-565 was compiled and before any run. No limit is
changed.

**What was wrong.** Item 1 above says that the report has `m0`, `rms` and `zero_crossing_rate` per output. That holds for the
report `run_part2` returns, under the key `outputs`. `write_report_any`, which every written run passes through, then sets the key
`outputs` to the map of the written files and so replaces the list. By reading `solid_case.rs`: the `report.json` of
`random_bar_force.toml` has no root-mean-square displacement and no zero-crossing rate, and neither has what `rcfd solid` prints.
The displacement part of a2 is missing as well, and A1 to A5 could not have read it from `report.json`.

**D6. `random_vibration.table`**, a file name; absent: no table. The run writes a CSV file, one row per output in the order of
the request, with the columns `node,component,m0,rms,zero_crossing_rate`: the node, the component (0, 1, 2), and `Moments::m0`,
`Moments::rms` and `Moments::zero_crossing_rate` of the library (an empty cell where it refuses, at a mean square of zero), in the
number form of D1. Named under `outputs.table`. It does not need `stress`. Refused at the key: not a string, empty, the name of
`output.report`, the name of `stress_table`. Read outside the schema, as D4. Taken on the maintainer's standing instruction of
2026-11-11.

*Why not the report.* The bytes of the report of `random_bar_force.toml` are pinned by digests in two existing tests (item 6), and
the acceptance keeps the bits of a case without the new keys. Repairing the report itself is an open question (rule 6).

**Checks as amended.**

- A1 to A5: the written `m0`, `rms` and `zero_crossing_rate` are those of the output table, read from the file, in place of
  `report.json`. Limits as before.
- A0: also the header of D6 and 27 rows, and the report names both tables.
- D2: also with and without `table`: equal once `outputs` is taken out, and no table without the key.
- R7: also `table`: a number, empty, the report's name, the name of `stress_table`: 8 of 8 in all.
- MU8 (new): the columns `m0` and `rms` of the output table swapped; must be caught by A1.

**Decision rule.** This amendment was made before any run and with no result known. The rule is read with the rows as amended here:
done if every row holds in the one run with no further amendment.

## Amendment 2 (2026-12-22): the row `analysis.modes` of R8

Written after the registered run on the text of 5e181feff and before the corrected run. In that run every row was met except one of
the six of R8, and its test, `r7_r8_tables_type_and_log_log`, failed. No limit is changed and no library code is changed.

**What was measured.** `type = "random"` with `modes = 4` in `[analysis]` was refused at `analysis.modes` and its line (48) with two
diagnostics: "applies to type = modal", the check the file already had, and "does not apply to type = random: its settings are in
[random_vibration]", that of D3.

**Diagnosis: the test, not the refusal.** The row registers the key. The test also demanded that there be one diagnostic only, which
the registration does not state and which was wrong to expect: the older check of `analysis.modes` applies to every type but
`modal`, and I had not looked at it. The two messages agree.

**The corrected test**, `r7_r8_after_amendment_2`: the same rows, with the row `analysis.modes` met when every diagnostic is at
`analysis.modes` and line 48 and one of them has the text of D3. The first test stays as an ignored record with its condition intact.
The corrected test runs once, after this amendment is committed. The mutation MU7 is run against it.

By the decision rule, a row met only after an amendment made after its run gives **partial** at best.

## Addendum 1: results (2026-12-22)

Commits: dfb650b9d (the registration alone), amendment 1, 5e181feff (code, page, tests, patch), 375d5f210 (amendment 2), 0a48b548a
(the corrected test), then this addendum with the proposal file. Release profile. Every registered test was run once, on the text
of 5e181feff, the built test binaries started directly, up to three at a time; the corrected test of amendment 2 was run once on
that of 0a48b548a, which differs in that test file and the ADR alone.

| # | Measured | Limit | Met |
|---|---|---|---|
| A0 | 512 stress rows, 27 output rows, both headers, both files named under `outputs` | as stated | yes |
| A1 | 0 of 5740 numbers differ | 0 | yes |
| A2 | 0 of 5740 | 0 | yes |
| A3 | 0 of 5740 | 0 | yes |
| A4 | 0 of 5740 | 0 | yes |
| A5 | `rcfd solid`: exit 0 and 0 of 5740 for the force, the base and the correlated case | 0 | yes |
| K1 | 0 at 320 points | 1e-10 | yes |
| K2 | `m0` 7.8e-16, stress 1.73e-15 | 1e-12 each | yes |
| K3 | `m0` 1.81e-15, stress 2.97e-15 | 1e-12 each | yes |
| R1 | line 39, `random_vibration.spectrum_values`: "index 1 is -2: a value is finite and at least 0" | as stated | yes |
| R2 | line 38, `random_vibration.spectrum_frequencies`: "not increasing: index 2 is 500 after 2000" | as stated | yes |
| R3 | line 45, `random_vibration.correlation`: "not positive semi-definite: Cholesky pivot 2 of rho + 1e-12 I is -1.52e1" (shortened) | as stated | yes |
| R4 | 6 of 6: exit 3, the line and the key, no file | 6 of 6 | yes |
| R5 | 5 of 5 | 5 of 5 | yes |
| R6 | 6 of 6 | 6 of 6 | yes |
| R7 | 8 of 8 | 8 of 8 | yes |
| R8 | registered run: 5 of 6, the test **failed** on `analysis.modes` (two diagnostics at the key and line, the test demanded one); after amendment 2: 6 of 6 | 6 of 6 | after an amendment made after its run |
| D1 | passed: `solid_case_nl_transient_f1142` 7, `solid_case_part2_default_bits_f435` 1, `solid_case_advanced_default_bits_f435` 1, `si_solid_case_default_bits` 1, `solid_case_nonlinear_default_bits_f973` 2, `solid_case_hyperelastic_default_bits_f621` 1, `solid_nl_transient_f1144` 4 | pass | yes |
| D2 | equal in the three comparisons; no table without the keys | equal | yes |
| D3 | passed: `solid_node_set_selectors_f1028` 9 (2 ignored), `solid_rigid_modes_f1080` 12 | pass | yes |
| D4 | `baseline_hashes` 3 (1 ignored) | pass | yes |
| X1 | passed: `solid_case_part2_f435` 6 (1 ignored), `solid_case_fatigue_fields_f533` 5, `feature_registry_f1112` 6, `feature_registry_f1113` 7, `f616_superelement_case` 6, `rcfd-api --lib` 165 (5 ignored), `solid_cli_f405` 5, `solid_tools_f405` 5 (2 ignored), `f1191_solid_run_text` 1, `docs_site` 2 (deviation 2) | pass | yes |
| N1 | 0.1028 | > 1e-3 | yes |

The premise of amendment 1 was seen in the run: the `report.json` of `random_bar_force.toml` without the keys (D2) has under
`outputs` the path of the report and nothing else.

**Mutations** (`git archive` copy of 0a48b548a, each run once; each log shows `rcfd-api` compiled again):

| Id | Caught by | As registered |
|---|---|---|
| MU1 | A3 (4177 of 5740 differ), K2, N1 | yes |
| MU2 | A3 (4177), A4 (214, the order of the sum) | yes |
| MU3 | A1 (1024), A2, A3, A4 | yes |
| MU4 | A1 (4904), A2, A3, A4 | yes |
| MU5 | R3 (the path is `random_vibration`), R5 | yes |
| MU6 | D2 (`random_stress.csv` is written) | yes |
| MU7 | R8 | yes |
| MU8 | A1 (54), A2, A3, A4, K3 | yes |

**Rule 7.** `rustfmt --check` on every `.rs` file of `rcfd-api` and `rcfd-cli`: exit 0. `cargo clippy -p rcfd-api -p rcfd-cli
--release --all-targets -- -D warnings`: exit 0. `git apply --check`: 373 of 373 patches. `scripts/roadmap_proposals.py check`
passes. `scripts/process_report.py --check`: one failure, `docs/adr/index.md` is not current (rule 9, the lead's file).

**Deviations.** (1) `rcfd-cli` also gets `rcfd-linalg` as a dev-dependency (the type of the residual test); both are workspace crates,
and `Cargo.lock` gains their two lines. (2) `docs_site` is a test of `rcfd-cli`, not of `rcfd-api`, so the first build command
stopped before any test was built and was corrected; it was run after the others, on the text with this addendum. (3) The two
new tests share `crates/rcfd-api/tests/random_f565/mod.rs`. (4) No existing test or golden was edited.

**Not run**: the ignored heavy records of the existing files. The hosted gate is started after this addendum is committed; its
result is the lead's to read.

**Decision by the registered rule: partial.** Every clause of the acceptance was met in the one registered run, and each mutation was
caught by what it names. One row beyond the acceptance, R8, was met only after an amendment made after its run, and the rule gives
partial for that.

Size (actual): partial; 0; 0; 1; about 450000

## Open questions for the maintainer

1. The report of `[random_vibration]` loses its per-output list in every written run (amendment 1): `write_report_any` puts the map of
   files under the same key, `outputs`. This dates from ADR 0872, not from F-565. (a) Write the list in the report under a key of
   its own, `response`, always; the bytes of the report of `random_bar_force.toml` change, and with them its pinned digest in
   `solid_case_nl_transient_f1142.rs` and in `solid_nl_transient_f1144.rs`, two edits of existing tests. (b) Leave the report and use
   `random_vibration.table`. Recommendation: (a), since a run without the new key shows no response at all.

## For the lead: roadmap entries

> Status: partial.

> ADR 1278, 2026-12-22, partial: the random response of the solid case file (table [random_vibration], ADR 0872) gains table and stress_table (CSV files of the rms response with its zero-crossing rate per output, and of the rms stresses, the rms von Mises stress and its rate per integration point), patterns with correlation, and [analysis] type = "random" beside the table; for a force, a base direction and three correlated patterns every one of 5740 written numbers has the bits of the library call, through the case file and through rcfd solid; a negative spectrum value, a non-increasing frequency and a correlation that is not positive semi-definite are refused at the key, the line and the entry; cases without the keys keep their bits; 8 of 8 mutations caught; one refusal row beyond the acceptance was met only after an amendment made after its run.

> Gap: Every clause of the acceptance was met in the registered run. Partial by the registered rule alone: the test of one refusal row beyond the acceptance (analysis.modes) demanded one diagnostic where two are given, and passed after an amendment made after its run. Open for the maintainer: report.json of [random_vibration] loses its list of outputs, which the map of written files replaces under the same key.

## Lead's note: status done (2026-12-22)

Row R8 was registered as "refused at the key and its line, 6 of 6" (D3 to D5), with no number of diagnostics. In the registered
run `analysis.modes` was refused at that key and line; the test alone asked for one diagnostic instead of two. Amendment 2
therefore corrected a defective set-up of the check: no limit moved, no library line changed after the run, and the first run and
its test stay on record. Under "Status by the registered rule" of [the lead's process](../process/lead-process.md) the item may
then be done. The lead writes F-565 as done where the report proposed partial.
