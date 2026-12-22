# ADR 1270: F-842 registration: the opt-in indefinite_retry of [nonlinear], the inertia and the retry flag of every accepted increment in the report, and the warning for nu > 0

Status: **REGISTERED 2026-12-21, written before any code of F-842 and before any run of its checks.** Before this text
nothing of F-842 was written, compiled or run; what was done is reading and the arithmetic below. Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f842-inertia-in-solid-output.md` ([the brief](briefs/f842-inertia-in-solid-output.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f842-inertia-in-solid-output`,
base 0cf0230e6 (the fixed commit of every comparison below), scratch folder
`E:/projects/cfd/w49i-work/f842-inertia-in-solid-output-scratch`.

Size (agent): done; 0; 1; 1; 350000

## The item

The acceptance of F-842 in `docs/roadmap.json`, as amended on 2026-11-25:

> Every limit not stated here is registered in the ADR before the run. With the solid case's opt-in for NewtonOptions::indefinite_retry, the inertia and the retry flag of every accepted increment written where the case reports its increments and shown by the CLI summary, with a warning when an accepted state has nu > 0; the 16^3 block of ADR 0694 run through the case file reports nu = 1 at full load; off by default, the default bits, the schema golden and the hash tables unchanged. Amended 2026-11-25: the clause "and shown by the CLI summary" is moved to F-405, and the nonlinear static analysis of the case file is the new item F-973 (the maintainer's answer of that day to ADR 0780 question 1, option (c)); the other words stand.

Clauses: **c1** the opt-in; **c2** the inertia and the retry flag of every accepted increment in the report; **c4** the
warning for `nu > 0`; **c5** the `16^3` block reports `nu = 1` at full load; **c6** off by default, with the default bits,
the schema golden and the hash tables unchanged. (c3, the CLI summary, is F-405's.)

## What was read

The rules and the brief (whole); [ADR 0780](0780-f842-registration-inertia-and-retry-in-the-solid-case-output.md) (whole);
[ADR 0719](0719-f780-registration-driver-retry-with-the-indefinite-tangent-after-a-refused-factor.md) (D4 on the `16^3`
block, the checks, addendum 1);
[ADR 0867](0867-f973-registration-solid-case-nonlinear-static-analysis.md) (findings, arithmetic, design, checks);
[ADR 0873](0873-f405-registration-rcfd-solid-and-the-solid-tools.md) (its lines on the inertia and the warnings);
[ADR 1256](1256-f1011-registration-landing-the-cauchy-stress-of-the-nonlinear-static-output.md) (whole);
`solid_case.rs` (the parse, the section of ADR 0867), `solid_case/nl_transient.rs`, `speed_history.rs`, `mass_props.rs`;
`cmd_solid.rs` (whole); `nonlinear.rs` (the options, `LoadStep`, the driver's loop, `negative_pivots`); the tests
`solid_case_nonlinear_f973.rs` and `solid_case_nl_transient_f1142.rs` (its digests of the schemas).

## What moved on main since ADR 0780, and what follows

1. The analysis exists (F-973): `[nonlinear]`, `NonlinearSetup::options`, `nonlinear_report` with the list `increments`.
2. The CLI summary exists (F-405, ADR 0873 D2): `cmd_solid.rs` prints the inertia, the retry flag and the warnings from the
   library's result, and reads the opt-in from `NonlinearSetup::options.indefinite_retry`, which no file can set today.
   F-842 changes no line of `rcfd-cli/src`. The CLI builds its warnings by a function of its own; row L1 holds the two
   texts equal.
3. The table has a second study, `study = "transient"` (F-1142), whose driver refuses the option. D1 below refuses the
   key there at its own line.
4. **The digest of `nonlinear_schema()` is pinned by an existing test**: `s1_schemas_gain_only_the_new_keys` of
   `crates/rcfd-api/tests/solid_case_nl_transient_f1142.rs` (line 734) removes the seven keys of `NEW_KEYS` and compares
   the rest with `R0_SCHEMAS[2]` (line 657). A field `indefinite_retry` in `nonlinear_schema()` would fail it, and the brief
   does not name an edit of that test. ADR 0780 D1 asks for a key "in the table that holds the options of the nonlinear
   analysis"; it does not ask for a field of that schema. The key is therefore read from the raw file by a reader of its own,
   as `rotating.campbell` (ADR 0920 D1), `transient.speed_history` (ADR 1121 D1) and `mesh.prisms` (ADR 1153 D1) are. This is
   also what c6 says word for word: the schema unchanged. Its cost: a reader of `nonlinear_schema()` does not find the key;
   the page `docs/solid-case-file.md` does name it. Open question 1.

## Arithmetic before this registration (by hand)

The column COL below is the one of ADR 0867 arithmetic 3 (a bar of length 1 and section 0.05 x 0.05 between two ends held
flat in `x`, the far end free to sway): Euler's load of the clamped-guided column is `P_n = n^2 pi^2 E I / L^2` with the
modes `cos(n pi x / L)`, so the critical strains are `n^2 pi^2 h^2 / (12 L^2) = n^2 * 2.056e-3`: 2.06e-3 for `n = 1`, 8.22e-3
for `n = 2`. Each mode exists in `y` and in `z` (a square section). Shear lowers the first by about 0.7 per cent
(`P / (k G A)` = `2.06e-3 * 2.7 / 0.83`). With `u_x = -0.006` on the far end in four steps the strains are 1.5e-3, 3.0e-3, 4.5e-3 and
6.0e-3, that is 0.73, 1.46, 2.19 and 2.92 times the first and at most 0.73 of the second critical strain. The straight
state is an equilibrium at each (symmetry). So the tangent of the accepted states has 0, 2, 2 and 2 negative eigenvalues,
and by Sylvester's law of inertia (ADR 0719 D2) `nu` = 0, 2, 2, 2. The first increment is accepted by the plain driver; each
later one needs a factor of a tangent past the first load (its second iterate at the latest) and is accepted by the retry:
`retried` = false, true, true, true.

## Design

- **D1. The key** (ADR 0780 D1). `nonlinear.indefinite_retry`, boolean, default `false`, to
  `NewtonOptions::indefinite_retry` and nothing else. It is taken out of the table before `nonlinear_schema()` checks it and
  read from the raw file (item 4 above). Refused at `nonlinear.indefinite_retry` with its line: a value that is not a boolean;
  the key given with `study = "transient"`; `true` with `indefinite_tangent = true` (the library refuses the pair, ADR 0719
  D1; here before the run, so that a check without a solve sees it). `[nonlinear]` beside another analysis is refused as
  before, at that analysis.
- **D2. The report** (ADR 0780 D2). With the opt-in each object of `increments` gains `inertia` (integer or `null`) and
  `retried` (boolean), and `solver` gains `indefinite_retry` = `true` (added here: `solver` lists the options of the run). The
  top-level list `warnings` is written only when it is not empty. Without the opt-in, the key absent or `false`, none of the
  four is written.
- **D3. The warnings** (ADR 0780 D3), texts unchanged, the load factor in the form ADR 0873 D2 took (`{:?}`: `1.0`):
  `increment <k> (load factor <lambda>): the accepted state has inertia nu = <nu> > 0, the equilibrium is not shown to be
  stable (ADR 0719 D2)` for `Some(nu)`, `nu > 0`; `increment <k> (load factor <lambda>): the inertia of the accepted state
  could not be determined (ADR 0719 D2)` for `None`; nothing for `Some(0)`. A public function of the records,
  `rcfd_api::solid_case::increment_warnings(&[LoadStep]) -> Vec<String>`.
- **D4. Files.** A new module `crates/rcfd-api/src/solid_case/nl_retry.rs` with all of it; in `solid_case.rs` the `mod` and
  `pub use` lines and one call each in the parse, `nonlinear_errors`, `nonlinear_setup` and `nonlinear_report`. The page
  `docs/solid-case-file.md`. Tests `crates/rcfd-api/tests/solid_case_inertia_f842.rs` with its mutation patch and
  `crates/rcfd-cli/tests/solid_inertia_f842.rs`. No `rcfd-fem` file, no `rcfd-cli/src` file, no `.toml` file.

## The models

- **COL**: the column above as a case text in the test: `mu = 1e6`, `kappa = 3e6`, 20 x 1 x 1 Hex8, `formulation =
  "incompatible"`, `steps = 4`, `indefinite_retry = true` (the text of FB5 of ADR 0867 with `value = -0.006`).
- **B8R**, **B16R**: the text of `solid_cases_si/nonlinear_block8.toml` and `nonlinear_block16.toml` with the line
  `indefinite_tangent = true` replaced by `indefinite_retry = true`, made by the test and, for B16R, written to a file of the
  test's folder and run from there by `run_solid_case_any`.

## Checks

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K1 | c1, c6 | the options of the built case with the key absent, `false`, `true` | `indefinite_retry` false, false, true; every other option equal in the three | acceptance of F-842; ADR 0780 K1 | as stated | exact | code verification |
| K2 | c1 | five refusals: the value `1`; the key with `study = "transient"`; with `indefinite_tangent = true`; `[nonlinear]` with the key beside `[analysis]`; beside `[buckling]` | 5 of 5 with the path (`nonlinear.indefinite_retry` three times, `analysis`, `buckling`) and the line of that key | acceptance of F-386 (located errors), as ADR 0780 K2 | 5 | exact | code verification |
| R1 | c2 | COL and B8R: `inertia`, `retried` of every increment of the report against `LoadStep` of `rcfd_fem::nonlinear::solve` on the same model with options made in the test; `solver.indefinite_retry` | equal; `true` | acceptance of F-842; ADR 0780 R1 | equal | exact | code verification |
| E1 | c2, c4 | COL: the report's `inertia` and `retried`; its `warnings` | 0, 2, 2, 2; false, true, true, true; three texts of D3 for increments 2 to 4 at 0.5, 0.75, 1.0 | the closed form of the arithmetic (Euler; first principles); D3 | as stated | exact (0.73 and 1.46 of the critical strain around it) | code verification |
| E2 | c4 | negative control: B8R | ten increments, `inertia` 0, `retried` false, no key `warnings` | ADR 0719 addendum 1, RT8 | as stated | exact | code verification (negative control) |
| W1 | c4 | `increment_warnings` on records with inertia 0, 1, 21 and `None` | none for 0; the first text for 1 and 21, the second for `None` | acceptance of F-842; ADR 0780 W1 | as D3 | exact | code verification |
| R2 | c6 | `nonlinear_block8.toml` with the key absent and with `indefinite_retry = false`: the report file and the `.vtu`; the keys | bytes equal; no `inertia`, `retried`, `warnings` or `solver.indefinite_retry` | acceptance of F-842; ADR 0780 R2 | equal | exact | unchanged default output |
| L1 | c2, c4 | `rcfd solid` on COL: the increment lines, the warnings on standard error, and `warnings` of `--json` | `inertia 0, 2, 2, 2`, `retried` as E1; both lists of warnings equal the report's `warnings` | ADR 0780 D4; ADR 0873 D2 | equal | exact | code verification |
| H16 | c5 | B16R (heavy, ignored, run once) | full load in ten increments; `inertia` 0 at 0.1 to 0.9 and 1 at 1.0; `retried` at 8 and 10 only; one warning, the first text for increment 10 at 1.0 with `nu = 1` | acceptance of F-842; ADR 0719 addendum 1 (RT16) | as stated; 1 to 5 min | exact | solution verification |
| H17 | c5 | the same run: `R/mu` and `w_c` against ADR 0694's 0.33937627 and 0.06245308 | `<= 3e-8` and `<= 1.6e-7` relative | ADR 0719 RT16, ADR 0867 H2 | 1.2e-8, 1.8e-8 | 2.5, 9 | solution verification |
| D1 | c1 | the page names `indefinite_retry`, `inertia`, `retried` and `warnings`; `docs_site` | all; pass | brief of F-973 (the page's section); rule 7 | as stated | exact | code verification |
| B1 | c6 | existing tests, unedited, listed below | pass | rule 3; tolerance table, "bit-identity of default output" | pass | exact | unchanged default output |
| S1 | c6 | `git diff 0cf0230e6 <head>` | no golden, digest, hash table or existing test in it; `schema()`, `intermediate_schema()`, `nonlinear_schema()` untouched | acceptance of F-842; rule 3 | as stated | exact | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

**B1**, release: `rcfd-api` `--lib`, `baseline_hashes`, `solid_case_nonlinear_f973`, `solid_case_newton_tolerances_f973`,
`solid_case_nonlinear_default_bits_f973`, `solid_case_advanced_default_bits_f435`, `si_solid_case_default_bits`,
`solid_case_hyperelastic_default_bits_f621`, `solid_case_nl_transient_f1142`, `solid_modified_newton_f1134`,
`solid_case_cauchy_stress_f1011`, `solid_case_elastic_bbar_f1010`, `solid_case_prisms_f1160`, `solid_rigid_modes_f1080`,
`feature_registry_f1108`, `_f1109`, `_f1109_restore`, `_f1110`, `_f1112`, `_f1113`, `_f1140`, `_f1230`; `rcfd-cli`
`--bins` and `solid_cli_f405`; `rcfd-mcp` `solid_tools_f405`, `solid_nl_transient_f1144`, `f1191_solid_run_text`,
`list_features_f1026`, `list_features_f1114`, `validate_case_f1032`, `validate_case_corrected_f1032`,
`validate_case_feature_rules_f1116`. Their ignored records are not run.

**The run.** `CARGO_BUILD_JOBS=2`, release, the target folder in the scratch folder. The tests are built with `cargo test
--no-run` and the binaries started from their package folders, light ones side by side. The two new files run first, once,
then H16 once in the background, then B1. A failure of the tests to compile, or of a set-up line before a check prints its
number, is not a run.

Then `rustfmt --check` on the tracked `.rs` files of `rcfd-api` and `rcfd-cli`, `cargo clippy -p rcfd-api -p rcfd-cli --release
--all-targets -- -D warnings`, `git apply --check` on every tracked `*.mutation.patch`, `python scripts/roadmap_proposals.py
check`, `python scripts/process_report.py --check`.

## Planned mutations (rule 16), each once on a `git archive` copy against `solid_case_inertia_f842`

| Id | Mutation | Must be caught by |
|---|---|---|
| M1 | the key not passed to the options | K1, R1, E1 |
| M2 (committed) | the warning given for `nu >= 0` | W1, E2 |
| M3 | the report's new keys written without the opt-in | R2 |
| M4 | `warnings` not written into the report | E1 |
| M5 | the refusal with `study = "transient"` removed | K2 |
| M6 | `retried` written as `false` | R1, E1 |

The patch of M2 is `crates/rcfd-api/tests/solid_case_inertia_f842.mutation.patch`.

## Decision rule

**done** if every row of the table holds in the one run with no amendment and each of M1 to M6 is caught by a check named for
it; **partial** otherwise, a miss recorded with its number and cause; **todo** if the run cannot be made.

## What is not covered

The other opt-ins of the driver (ADR 0867 question 1); the inertia of the transient study; whether the retry becomes a
default (ADR 0719 question 1); a control for the key in the Studio; the text of the MCP tool `solid_run`, which returns the
report and so its new keys.

## Open questions for the maintainer

1. **Should `indefinite_retry` be a field of `nonlinear_schema()`?** Not taken (rule 6: it changes a pinned digest). Options:
   (a) it stays outside, as `rotating.campbell`, `transient.speed_history` and `mesh.prisms` do; (b) it becomes a field, with
   one existing test edited (`NEW_KEYS` of `solid_case_nl_transient_f1142.rs` gains the entry `"indefinite_retry"`).
   Recommendation: (b), best done for all such keys at once, since a program that reads the schema finds none of them today.
   F-842's acceptance is met by either.

## Addendum 1: results (2026-12-21)

Commits: a9ec37b47 (this registration), 7fe675c1b (code, page, tests, patch), then this addendum with the proposal. Every
run below is of 7fe675c1b, release profile, once each unless a deviation says otherwise. Logs in the scratch folder. No
limit changed and there is no amendment.

| Id | Measured | Limit | Met |
|---|---|---|---|
| K1 | false, false, true; the other options equal | as stated | yes |
| K2 | 5 of 5 at their key and line | 5 of 5 | yes |
| R1 | COL and B8R: report and library records equal; `solver.indefinite_retry` true | equal | yes |
| E1 | `inertia` 0, 2, 2, 2; `retried` false, true, true, true; the three warnings, texts equal | as stated | yes |
| E2 | ten times `inertia` 0, `retried` false; no key `warnings` | as stated | yes |
| W1 | none for 0; the first text for 1 and 21, the second for `None` | as D3 | yes |
| R2 | report file and `.vtu` equal byte for byte; none of the four keys | equal | yes |
| L1 | increment lines `inertia` 0, 2, 2, 2 with E1's flags; standard error, `--json` and the report have the same three warnings | equal | yes |
| H16 | full load in ten increments (26.0 s); `inertia` 0 at 0.1 to 0.9 and **1 at 1.0**; `retried` at 8 and 10 only; one warning, increment 10 at 1.0, `nu = 1` | as stated | yes |
| H17 | `R/mu` 0.3393762740 (1.2e-8), `w_c` 0.0624530812 (1.8e-8) | 3e-8, 1.6e-7 | yes |
| D1 | none missing; `docs_site` 2 passed | all; pass | yes |
| B1 | see below; none failed | pass | yes |
| S1 | the diff holds seven files: `solid_case.rs` (7 lines added, none removed), `nl_retry.rs`, the two tests, the patch, the page, this ADR; no golden, digest, hash table or existing test, and no line of the three schema functions | as stated | yes |

B1, passed (ignored): `rcfd-api` `--lib` 161 (5), `baseline_hashes` 3 (1), `solid_case_nonlinear_f973` 4 (1),
`solid_case_newton_tolerances_f973` 1, `solid_case_nonlinear_default_bits_f973` 2, `solid_case_advanced_default_bits_f435` 1,
`si_solid_case_default_bits` 1, `solid_case_hyperelastic_default_bits_f621` 1, `solid_case_nl_transient_f1142` 7,
`solid_modified_newton_f1134` 3 (1), `solid_case_cauchy_stress_f1011` 6, `solid_case_elastic_bbar_f1010` 4,
`solid_case_prisms_f1160` 5, `solid_rigid_modes_f1080` 12, `feature_registry` `_f1108` 6 (1), `_f1109` 3 (2),
`_f1109_restore` 2, `_f1110` 6, `_f1112` 6, `_f1113` 7, `_f1140` 4 (1), `_f1230` 6; `rcfd-cli` `--bins` 1, `solid_cli_f405` 5;
`rcfd-mcp` `solid_tools_f405` 5 (2), `solid_nl_transient_f1144` 4, `f1191_solid_run_text` 1, `list_features_f1026` 5 (4),
`list_features_f1114` 5, `validate_case_f1032` 6 (4), `validate_case_corrected_f1032` 11,
`validate_case_feature_rules_f1116` 7.

**Mutations** (a `git archive` copy of 7fe675c1b, each made and run once):

| Id | Caught by |
|---|---|
| M1 | K1; the run of COL then fails (`singular tangent` between load factors 0.336 and 0.344, strain 2.02e-3 to 2.06e-3, against Euler's 2.06e-3), so R1 and E1 fail before they print |
| M2 (committed) | W1, E2, E1 |
| M3 | R2 |
| M4 | E1 |
| M5 | K2 (row 2) |
| M6 | R1, E1 |

**Rule 7.** `rustfmt --check` on the tracked `.rs` files of `rcfd-api` and `rcfd-cli`: clean. `git apply --check`: 360 of 360
patches apply. Clippy, the proposal check and the process report were run after this text; their results are in the
report.

**Deviations.** (1) H16 ran beside the build of the MCP tests, and parts of B1 beside H16 and beside the mutations; only
H16's time can depend on it. (2) L1's test was started a second time by a mistake in a script line; the table's result is
that of the first start. (3) The key was first set at the end of `nonlinear_setup`; before any run it was moved
three lines up because the committed patch of `solid_case_newton_tolerances_f973` no longer applied.

**Not run**: the ignored heavy records of the existing files. The hosted gate is started after this commit; its result is
the lead's to read.

Size (agent), actual: done; 0; 1; 1; about 350000

### Decision

**done**, by the registered rule: every row holds in the one run with no amendment, and each of M1 to M6 is caught by a
check named for it.

### Open questions for the maintainer

Question 1 above, unchanged: whether `indefinite_retry` becomes a field of `nonlinear_schema()`, which needs one entry added
to `NEW_KEYS` of an existing test. Options (a) stay outside, (b) a field. Recommendation (b), for all keys read outside
the schemas at once.

### For the lead: roadmap entries

> Proposed status: done.

> ADR 1270, 2026-12-21, done: [nonlinear] indefinite_retry = true in a solid case file writes the inertia and the retry flag of every accepted increment into the report's increments, with a list of warnings when an accepted state has nu > 0; the 16^3 block of ADR 0694 run through the case file reports nu = 1 at full load (0 before it, retried at increments 8 and 10); rcfd solid shows the same; without the key the bytes, the schemas and the hash tables are unchanged, the key being read beside nonlinear_schema(), whose digest an existing test pins (open question 1).
