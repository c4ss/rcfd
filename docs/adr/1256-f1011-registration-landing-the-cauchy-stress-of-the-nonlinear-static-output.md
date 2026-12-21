# ADR 1256: F-1011 registration: landing the Cauchy stress and its von Mises value in the report and the .vtu of [nonlinear]

Status: **REGISTERED 2026-12-21, written before any code of F-1011 and before any run of its checks.** Before this text
no library or test code of F-1011 existed. A release build of `rcfd-cli` and `rcfd-mcp` at the merge commit 4e8d8e163 was
started, to have the binaries of the base for row A2; nothing of it was run. Results go in the addenda at the end; nothing
above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1011-land.md` ([the brief](briefs/f1011-land.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1011-land`, base 9a7278cef (the fixed commit of every
comparison below), scratch folder `E:/projects/cfd/w49i-work/f1011-land-scratch`. The branch
`f1011-finite-strain-stress-output` was merged first (4e8d8e163, no conflict): it holds the registration
[ADR 1011](1011-f1011-registration-cauchy-stress-in-the-nonlinear-static-output.md) and its proposal, and no code.

Size (agent): done; 0; 0; 0; 260000

## The item

The acceptance of F-1011 in `docs/roadmap.json` is word for word the one ADR 1011 quotes, with the same clauses (a0) to
(a5) and the same reading of (a4): within `1e-8` relative to `tau_11 / J`.

## Taken from ADR 1011 unchanged

Its design D1 to D4, its arithmetic, its reading, the definitions of its models (C1, C1-B, C1-I, FB1, FB2, FB3), every row
of its table of checks (K1 to K6, P1 to P4, NK1, NK2, R1k, B0, B1, B2, S3) with every limit, its mutations MU1 to MU8
with what must catch each, and its limits of coverage. No check of ADR 1011 was ever run, so no old result exists.

## The maintainer's answer used

As the brief gives it: "the digests of the [nonlinear] rows that ADR 1011 names are re-recorded: nonlinear_block8 and
nonlinear_tolerances in the tests of ADR 0869 D1, F-1142 B1 (R0_FILES) and F-1144 D1 (R0), ten constants in all (the
maintainer's answer of 2026-12-05, recommended option taken)", "in a commit of its own, after showing that only those rows
change and only by the added fields. An eleventh constant is a stop at that step and a report." It answers question 1 of
ADR 1011 with option (a). ADR 1011 itself names the row `nonlinear_block8` of ADR 0869 D1 only; the other rows are named by
the brief. The ten constants, found by a search of `crates`, `apps`, `scripts` and `docs` for the eight distinct values:

| Test file | Row | Constants |
|---|---|---|
| `crates/rcfd-api/tests/solid_case_advanced_default_bits_f435.rs` (`BASE`) | `nonlinear_block8.toml` | report, `.vtu` (2) |
| `crates/rcfd-api/tests/solid_case_nl_transient_f1142.rs` (`R0_FILES`) | `nonlinear_block8`, `nonlinear_tolerances` | report, files, each (4) |
| `crates/rcfd-mcp/tests/solid_nl_transient_f1144.rs` (`R0`) | `nonlinear_block8`, `nonlinear_tolerances` | CLI, tool, each (4) |

No other existing test, golden or hash table is edited.

## What changed on main since ADR 1011, and what follows

Read: the commits of `git log 6e33d7e8..9a7278cef` on `solid_case.rs`, `nonlinear.rs`, `nl_incompatible.rs` and
`recover.rs`; the functions ADR 1011 names, again, at 9a7278cef; the three tests above; the tests that mention `[nonlinear]`,
`nonlinear_static`, `run_nonlinear` or `solid_cases_si` (by a search).

1. **Two element kinds, Wedge6 and Wedge15** (ADR 1000), reach a case file by `mesh.prisms` (ADR 1153) and the driver takes
   them (`ElementKind::is_solid`). ADR 1011 D1 lists four solid kinds. `recover::extrapolation_matrix` is empty for a wedge
   (ADR 1000 D5: no nodal extrapolation), and `recover::nodal_average` therefore leaves wedges out of the linear nodal
   stress. The same is done here: a wedge gets its element value by D1 and adds nothing to its nodes; a node of wedges alone
   is NaN (`null` in the report). A wedge has no VTK cell in `vtk_from_fem`, so such a case can write no `.vtu`, as
   before. Row W1.
2. **The elastic material takes `formulation = "bbar"`** (F-1010, ADR 1066, 1071): the driver runs it through the same
   F-bar Hex8 as the hyperelastic one, so D1's BBar branch holds for it. Row P6.
3. **The nonlinear transient study** (F-1142, F-1144) has a report and files of its own (`solid_case/nl_transient.rs`), which
   call neither `nonlinear_report` nor `nonlinear_vtu_string`. It is not the nonlinear static analysis of the acceptance and
   keeps its bytes: the tests of F-1142 and F-1144 say so.
4. **Modified Newton** (F-1134), prisms, mass properties and the speed history change nothing this design reads.
5. The section of ADR 0867 in `solid_case.rs` is lines 2952 to 3344 at 9a7278cef.
6. Tests new since then that run a nonlinear static case: `solid_modified_newton_f1134` (displacements only) and the two
   digest tests above. They join B2.

`nonlinear_report` becomes fallible (the stress evaluation returns a `Result`); an error is reported at `nonlinear` as a
failure of the driver is. `nonlinear_vtu_string` keeps its public signature and evaluates the same function again, so its
numbers are those of the report bit for bit (K5).

## Checks

All rows of ADR 1011, with its limits, once each on this head. In S3 the fixed commit is 9a7278cef and the section is that
of item 5. B1 takes the form the answer gives it: the row `nonlinear_block8.toml` re-recorded, the other 24 rows unchanged.
B2 gains `solid_case_nl_transient_f1142`, `solid_modified_newton_f1134`, `solid_case_elastic_bbar_f1010`,
`solid_case_prisms_f1160`, `solid_nl_transient_f1144` and `f1191_solid_run_text`. Added rows:

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P5 | a1, a3 | FB4 of ADR 0867 (Tet10, elastic, finite rotation): as P1, elements and nodes | `<= 1e-12` relative | tolerance table, "same discrete problem by two routes" (`<= 1e-12` where only rounding separates them) | 1e-15 | 1e3 | code verification |
| P6 | a3 | FB2 with the elastic material (`youngs_modulus = 3e6`, `poisson_ratio = 0.49`, `formulation = "bbar"`) and `value = -0.05`: as P2 | `<= 1e-12` relative | as P5 | 1e-15 | 1e3 | code verification |
| W1 | a1, a4 | C1's model on the unit cube of two Wedge6 (`mesh.prisms = true`, sets by box, `output.vtu = ""`): `elements` against the closed form as K1, K3 and K4 | `<= 1e-8` relative | the acceptance of F-1011 | 1e-12 | 1e4 | code verification |
| W2 | a1 | W1's case: `nodes` and `nodes_von_mises` are `null` at every node, `von_mises_max_node` is `null` | all | item 1 above (ADR 1000 D5) | all | 1 | code verification |
| A0 | a5 | before the re-record, on the commit of the code: `d1_existing_files_give_the_same_report_vtu_and_csv`, `b1_case_files_keep_their_bits` and `d1_other_cases_keep_their_output_bytes` fail, and the digests that differ are the ten above and no other | 10 of 10; 0 others | the maintainer's answer; rule 3 | 10 and 0 | 1 | unchanged default output |
| A1 | a5 | for `nonlinear_block8` and `nonlinear_tolerances`: the report without the key `cauchy_stress`, and the `.vtu` without its four new arrays, have the old digests (a kept test, `a_only_the_added_fields_change`) | 4 of 4 equal | the maintainer's answer; tolerance table, bit-identity | 4 | 1 | unchanged default output |
| A2 | a5 | the four CLI outputs and the two tool results of `digests` (F-1144) for the same two cases, base binaries against new binaries (a scratch script): equal once `cauchy_stress` is taken out of each JSON report | 12 of 12 equal | as A1 | 12 | 1 | unchanged default output |

A2 compares parsed JSON where a report is present and bytes elsewhere. A1 removes from the `.vtu` text the `<DataArray>` elements
named `cauchy_stress` and `cauchy_von_mises`, and the `<CellData>` block they alone fill in the form the writer gives it.

### The registered run

`CARGO_TARGET_DIR` = the scratch folder's `target`, `CARGO_BUILD_JOBS=2`, release. The tests are built once with
`cargo test --no-run`; the test binaries are then started from their package folders as cargo starts them, light ones that do
not depend on each other side by side. In order:

1. Commit of the code, the page, the new test and the patch. A0, A1, A2 on it.
2. The re-record of the ten constants, a commit of its own, if A0 to A2 are met. An eleventh digest that differs stops the
   work here.
3. On that head, once: `solid_case_cauchy_stress_f1011`; `rcfd-api --lib`; `solid_case_nonlinear_f973`,
   `solid_case_newton_tolerances_f973`, `solid_case_nonlinear_default_bits_f973`, `solid_case_advanced_default_bits_f435`,
   `si_solid_case_default_bits`, `solid_case_hyperelastic_default_bits_f621`, `baseline_hashes`, and the `rcfd-api` tests B2
   gains; `solid_cli_f405`; `solid_tools_f405`, `solid_nl_transient_f1144`, `f1191_solid_run_text`; `docs_site`.
4. S3 by `git diff 9a7278cef <head>`.
5. The mutations of ADR 1011 on a `git archive` copy of the head, with its command and what must catch each.
6. `rustfmt --check` on the tracked `.rs` files of `rcfd-api` and `rcfd-mcp`; `cargo clippy -p rcfd-api -p rcfd-mcp --release
   --all-targets -- -D warnings`; `git apply --check` on every tracked `*.mutation.patch`; `python
   scripts/roadmap_proposals.py check`; `python scripts/process_report.py --check`.

A1 stands in the new test file, so it runs in step 1 by its name and again with the file in step 3; both must hold.
The ignored heavy records of the existing files are not run.

## Decision rule

ADR 1011's, with P5, P6, W1, W2 and A0 to A2 added to the rows that must hold: **done** if every row holds in the one run
with no amendment, NK1 and NK2 come out as registered and each of MU1 to MU8 is caught by a check it must be caught by;
**partial** otherwise, a miss recorded with its number and cause; **todo** if the run cannot be made.

## What is not covered

As ADR 1011. Beside it: the nodal Cauchy stress of wedges; the Cauchy stress of the nonlinear transient study; the
size of the report of a large case (its new lists grow with the nodes and the elements, and the tool `solid_run` returns
them whole).

## Amendment 1 (2026-12-21): a B-bar case whose field is not uniform (P7, NK3)

Written after step 3 of the registered run and while its mutations were still compiling; no result of a mutation was known.

**The defect.** P2 met its limit, but its set-up cannot tell `F_bar` from `F`. FB2 of ADR 0867 is a block between symmetry
planes under a uniform compression; its other faces are free, so its field is uniform: the report of the run gives
`sigma_zz` = -669384.970711934 to -669384.970711928 Pa over all 64 elements and every other component below 4e-9 Pa. Then
`J_bar = J` and `F_bar = F` at every point. ADR 1011 arithmetic 3 says that P2 can see the difference; that is wrong. P6
of this ADR has the same set-up and the same defect. MU4 (B-bar pushed forward with `F`) is therefore expected to survive.

**The corrected check.** P2 and P6 stay as they are, with their results. Added, on FB1's geometry, supports, load and
`[nonlinear]` with `formulation = "bbar"` in the material (a beam in bending, two elements over its height, so the volume
strain varies within each element):

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P7 | a3 | FB1 with the B-bar block: as P2, elements and nodes (`p7_bbar_in_bending_by_hand`) | `<= 1e-12` relative | P2 of ADR 1011 | 1e-15 | 1e3 | code verification |
| NK3 | a3 | negative control of P7: the test's computation with `F` in place of `F_bar` against the report, nodes | `> 1e-6` relative | NK2 of ADR 1011 | 1e-4 | 1e2 | code verification (negative control) |

Estimate of NK3: the largest stress of FB1 is near `1e4 Pa`, a strain near `4e-3` at `E` near `2.7e6 Pa`; the volume strain
is `1 - 2 nu`, about 0.3, of it and varies by about half of itself within an element; `sigma` differs by the
factor `(J_bar / J)^(1/3)`, so by about `2e-4`.

MU4 is run once more, on the head with this test, and must be caught by P7. No limit of ADR 1011 or of this ADR changes and
the library code does not change. By the decision rule a row met only after an amendment, or a mutation not caught by the
registered run, makes the outcome **partial**; this amendment does not alter that rule.
