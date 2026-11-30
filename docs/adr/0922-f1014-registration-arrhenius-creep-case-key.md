# ADR 0922: F-1014 registration: the case-file key of Arrhenius creep on `[creep_materials.<name>]` and `[time_stepping]`

Status: **REGISTERED 2026-11-30, written before any code of F-1014 and before any run of its checks.** Before this text
nothing of F-1014 was written, compiled or run; the files under "What was read" were read and the one number computed
beforehand is arithmetic 1. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1014-arrhenius-creep-key.md` ([the brief](briefs/f1014-arrhenius-creep-key.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1014-arrhenius-creep-key`, at
the brief's commit 024216e7 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1014-arrhenius-creep-key-scratch`. The library it reads is that of F-581
([ADR 0558](0558-f581-registration-arrhenius-temperature-factor-for-creep-on-the-time-stepping-driver.md), run again
unamended by [ADR 0896](0896-f581-registration-adr-0558-checks-run-unamended.md)); the case-file tables it extends are
those of F-435 part 2 ([ADR 0872](0872-f435-registration-solid-case-viscoelastic-creep-fatigue-random.md)).

## The item

The acceptance of F-1014 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A case file key creep = { base, a, n, m, activation } builds Material::creep_arrhenius (and Material::creep without activation), refuses a non-positive or non-finite activation with the key activation, and a one-element case run by the quasi-static time study reproduces the library run of ADR 0558 A1e bit for bit; files without the key keep their bits.

Its clauses: **c0** every limit registered here; **c1** the key builds `Material::creep_arrhenius` with an activation and
`Material::creep` without one; **c2** a non-positive or non-finite activation is refused with the key `activation`; **c3**
a one-element case run by `[time_stepping]` reproduces the library run of ADR 0558 A1e bit for bit; **c4** files without
the key keep their bits.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; the roadmap entries of F-1014 and F-581 (by a script); ADR 0896
(the head, the table of checks, the mutations, the size and decision rule, the roadmap entries); ADR 0558's row A1e (line
172) and NA4 (line 175); in `crates/rcfd-fem/src/model.rs` `Material::creep` and `Material::creep_arrhenius` (lines 366 to
397); in `crates/rcfd-fem/src/nonlinear.rs` `NewtonOptions::new` (lines 1254 to 1274) and `TimeSteppingOptions`
(`new`, `temperature`, `check`, lines 3415 to 3475); `crates/rcfd-fem/tests/sa_creep_arrhenius.rs` lines 1 to 300 (the
constants, `hot`, `cube`, `pulled`, `tight`, `times`, `flat_history` and the test with A1e, lines 253 to 285); in
`crates/rcfd-api/src/solid_case.rs`: `parse_toml_in` (lines 713 to 780), `diag`, `f64_at`, `given` (lines 659 to 818),
the material routing of ADR 0864 D1 (lines 1310 to 1323), `PART2_TABLES`, `part2_fields` (lines 4733 to 4940), the
creep and time-stepping schemas (lines 4787 to 4829), `rate_required`, `rate_materials`, `part2_errors` (lines 5052 to
5260), `time_stepping_setup` (lines 5390 to 5411), `run_part2` (lines 5576 to 5592) and `part2_report` (lines 5680 to
5704); `collect_errors` in `crates/rcfd-api/src/case.rs` (lines 39 to 104); the tests
`crates/rcfd-api/tests/solid_case_part2_f435.rs` (lines 1 to 360: the helpers, BV and BC, which compare a case run with a
library run bit for bit) and `crates/rcfd-api/tests/solid_case_nonlinear_default_bits_f973.rs` (B0 and S0, the digest of
`intermediate_schema()`); the case files `creep_rotating_bar.toml`, `visco_relaxation_cube.toml` and
`fatigue_cantilever.toml` (the traction syntax) under `crates/rcfd-api/tests/solid_cases_si/`; the section "Viscoelastic
and creep materials, fatigue, the Coriolis option and random vibration" of `docs/solid-case-file.md` (lines 49 to 51 and
462 to 485); the list of committed `*.mutation.patch` files under `crates/rcfd-api/tests/` and the first hunk of
`solid_case_part2_f435.mutation.patch` (it patches `solid_case.rs` at line 5243, in the fatigue arm of `part2_errors`);
the folder-reading tests `sb_solid_case_iterative.rs` (it reads `tests/solid_cases/`, not `solid_cases_si/`) and the
merge notes of the S0 re-records (commits 5de83722 and f2f3eed6: the lead re-records S0's second digest where keys are
only added); `scripts/process_report.py` (the registration checks).

### Arithmetic 1 (done before this text, a 10-line Rust program in the scratch folder, `rustc -O`)

ADR 0558 A1e's material is `hot(1.25e-9, 3, 0)`, that is `Material::creep_arrhenius(base, a, 3, 0, Q)` with
`a = 1.25e-9 / f(T1)`, `f(t) = exp(-(Q/(R t)))`, `Q = 2.0e5`, `R = 8.314462618`, `T1 = 700`. The program gives
`f(T1) = 1.191539754480727e-15` and `a = 1049062.7738599875` (bits `0x413001e6c61bb02a`); the decimal text parses back to
the same bits. The case file writes that literal; row K0 checks in the test that its bits equal `1.25e-9 / f(T1)` computed
there by the expression of `sa_creep_arrhenius.rs`. Also `f(750)/f(700) = 9.883848901775165` (ADR 0558 NA4's ratio).

## Reading of the acceptance (design item 1)

The acceptance writes the key as the arguments of the library call, `{ base, a, n, m, activation }`. The case file already
has the key of `Material::creep`: `[creep_materials.<name>]` (ADR 0872 D1) with the base (`element_set`,
`youngs_modulus`, `poisson_ratio`, `density`, `expansion`), `coefficient` (a), `stress_exponent` (n) and `time_exponent`
(m). This registration reads the acceptance's key as that table with one optional key more, **`activation`** (Q, J/mol):
with it the table builds `Material::creep_arrhenius(base, a, n, m, activation)`, without it `Material::creep(base, a, n, m)`
as now. A second, inline key `creep = { ... }` beside the table would give two keys for one material; the reading taken
keeps one. It is taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation) and is listed
under the open questions for confirmation, since the brief asks for every question of scope there.

A factor material needs a temperature: `solve_in_time` refuses it without one (ADR 0558 D3, ADR 0578), and A1e runs with
`TimeSteppingOptions::temperature(T1)`. `[time_stepping]` has no temperature now, so c3 cannot be met without one: the
table gains the optional key **`temperature`** (K), passed as `TimeSteppingOptions::temperature`, the uniform temperature
of every point (ADR 0499 D2). This is the least the acceptance needs; it is design, not a question.

## Design

D1, the schema (`part2_fields`): the creep table gains `activation` (float, default 0, used only where given) and
`[time_stepping]` gains `temperature` (float, default 0, used only where given). No other field, default or document
string changes.

D2, the build (`rate_materials`, the creep arm): with `creep_materials.<name>.activation` given, the material is
`Material::creep_arrhenius(base, coefficient, stress_exponent, time_exponent, activation)`; without it the call is
unchanged. A refusal of the library with the key `"activation"` is reported at the path
`creep_materials.<name>.activation` (as ADR 0864 D1 routes the hyperelastic keys); every other refusal keeps its path
`creep_materials.<name>`. The library is the one check of the activation (positive and finite, ADR 0558 D1); a non-finite
TOML number (`inf`, `nan`) reaches the reader as no number and is refused by `collect_errors` at the same path.

D3, the refusals needing no mesh (`part2_errors`): (i) a creep material with `activation` in a case with `[time_stepping]`
and without `time_stepping.temperature` is refused at `time_stepping.temperature` (the library would refuse only at the
run, at the path `time_stepping`); (ii) a given `time_stepping.temperature` not positive and finite is refused at that
path (the library's check of ADR 0499 likewise comes only at the run).

D4, the run (`time_stepping_setup`): with `time_stepping.temperature` given, the options gain `.temperature(T)`; nothing
else changes. The report is unchanged (it does not echo the temperature).

Every new line runs only where `activation` or `temperature` is given (`given` reads the raw file), so a file without them
takes the code path and the bits it took before (c4). The schema's two new fields change the digest of
`intermediate_schema().to_json_schema()` (S0, second value, of `solid_case_nonlinear_default_bits_f973.rs`) by keys added
only: rule 3's additive golden edit, which the lead re-records as at the merges of ADR 0869 and ADR 0872; this work does
not edit that file. `schema()` is not touched (S0, first value, unchanged).

Files changed, with their lines at 024216e7: `crates/rcfd-api/src/solid_case.rs` lines 4787 to 4829 (D1), 5086 to 5146
(D2), 5150 to 5239 (D3) and 5390 to 5411 (D4); `docs/solid-case-file.md` lines 50, 51 and 473 to 485 (the two keys);
new: `crates/rcfd-api/tests/solid_case_arrhenius_creep_f1014.rs`, its patch
`crates/rcfd-api/tests/solid_case_arrhenius_creep_f1014.mutation.patch`, the case file
`crates/rcfd-api/tests/solid_cases_si/creep_arrhenius_cube.toml`, this ADR and
`docs/roadmap/proposals/0922-F-1014.json`. No flow-solver, Studio or `rcfd-fem` file; no shared solver file.

The case file is A1e's model: `[mesh]` hex8, lengths `[1, 1, 1]`, divisions `[1, 1, 1]` (the case's `hex_box([0;3], [1;3],
[1, 1, 1])`, as BV of ADR 0872 reads it); `[creep_materials.alloy]` with `youngs_modulus = 2.0e9`, `poisson_ratio = 0.3`,
`density = 1200.0`, `coefficient = 1049062.7738599875`, `stress_exponent = 3.0`, `time_exponent = 0.0`,
`activation = 2.0e5`; the constraints `a_xmin` x, `b_ymin` y, `c_zmin` z (in A1e's order); `[loads.pull]` traction
`[0.2, 0.0, 0.0]` on `xmax`; `[time_stepping]` `time_step = 0.1`, `steps = 100`, `residual_tolerance = 1.0e-12`,
`temperature = 700.0`. The case's other Newton and time-stepping values are its defaults (20 iterations, energy 1e-10, 5
halvings, no creep limit), which equal `tight()` and `TimeSteppingOptions::new(f64::INFINITY)` of A1e.

## Checks

The test file is T = `crates/rcfd-api/tests/solid_case_arrhenius_creep_f1014.rs` (header `ADR 0922`, `F-1014`). Its
tests: T-K `k0_k1_the_file_reproduces_the_library_run_of_a1e`, T-K2 `k2_n1_without_the_activation_and_at_t2`, T-R
`r0_to_r3_refusals`. The library run of A1e is built in T by the code of `sa_creep_arrhenius.rs` (its constants, `hot`,
`pulled`, `tight`, `times`), and compared by every field of every step end: time, `u`, `internal_force`, the state values
of every element, `halvings`, `substeps`, `max_creep_increment`, `iterations` (the fields of `flat_history`), as bits.

The registered run, each command once, in this order:

- RUN1: `cargo test -p rcfd-api --release --test solid_case_arrhenius_creep_f1014 -- --test-threads=1 --nocapture`.
- RUN2: `cargo test -p rcfd-api --release --test solid_case_part2_default_bits_f435 --test solid_case_nonlinear_default_bits_f973 --test solid_case_part2_f435 --no-fail-fast -- --nocapture`.
- RUN3: `cargo test -p rcfd-api --release --lib`.
- RUN4: `cargo test -p rcfd-api --release --test baseline_hashes` (not required by rule 3, no shared solver file is
  touched; run because the brief's goal names it).

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K0 | c1 | T-K: the literal `coefficient` of the file has the bits of `1.25e-9 / f(T1)`; the built material of `all` is `Material::Creep` with `a` of those bits, `n = 3`, `m = 0`, `activation = Some(2e5)` | equal | the acceptance of F-1014 (builds `creep_arrhenius`); arithmetic 1 | equal | 1 | code verification |
| K1 | c3 | T-K: `run_solid_case_any` of `creep_arrhenius_cube.toml` against A1e's library run, every field of every step end | bits equal | the acceptance of F-1014 (bit for bit); tolerance table, "Bit-identity of default output" | equal | 1 | code verification |
| K1m | c3 | T-K: A1e's measure on the file's run: largest relative error of `eps_c,xx` against `A f(T1) 0.2^3 t` over the step ends `k >= 1` and points | `<= 1e-8` | ADR 0558 A1e (the acceptance of F-581, 1e-8) | `4.515e-10` | 22 | code verification |
| K2 | c1 | T-K2: the file without `activation`, with `coefficient = 1.25e-9`: the material is `Material::Creep` with `activation = None`, and its run equals the library's `Material::creep(base, 1.25e-9, 3, 0)` with `temperature(T1)`, every field of every step end | equal; bits equal | the acceptance of F-1014 (`Material::creep` without activation) | equal | 1 | code verification |
| N1 | c3 | T-K2 negative control: the file with `temperature = 750.0`: the ratio of the final `eps_c,xx` of its run and of K1's run against `f(750)/f(700) = 9.8838` (a temperature not read gives 1) | relative `<= 1e-8` | ADR 0558 NA4 (1e-8) | `1.346e-9` | 7.4 | code verification |
| R0 | c2 | T-R: the file of K1 builds with no diagnostic | none | the acceptance of F-1014 | none | 1 | code verification |
| R1 | c2 | T-R: `activation` = `0.0`, `-2.0e5`, `inf`, `nan`: each refused at build with a diagnostic at the path `creep_materials.alloy.activation` | 4 of 4 | the acceptance of F-1014 (refused with the key activation) | 4 of 4 | 1 | code verification |
| R2 | c2 | T-R: `activation` given and `time_stepping.temperature` removed: refused at build with a diagnostic at `time_stepping.temperature` | refused | D3 (i); ADR 0558 D3 | refused | 1 | code verification |
| R3 | c2 | T-R: `time_stepping.temperature` = `0.0`, `-1.0`, `inf`, `nan`: each refused at build at `time_stepping.temperature` | 4 of 4 | D3 (ii); ADR 0499 D2 (a positive temperature) | 4 of 4 | 1 | code verification |
| D1 | c4 | RUN2: `solid_case_part2_default_bits_f435.rs` (the part-2 case files' digests) | pass | rule 3; ADR 0872 D1; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| D2 | c4 | RUN2: `solid_case_nonlinear_default_bits_f973.rs` B0 (30 digests of the case files without `[nonlinear]`) | 30 of 30 | rule 3; ADR 0867 B0 | 30 of 30 | 1 | unchanged default output |
| D3 | c4 | RUN2: S0 of the same file: the first digest (`schema()`) equal; the second (`intermediate_schema()`) changes, by the two added fields only (the code diff of D1 is shown) | first equal; second additive | rule 3 (the additive class); ADR 0867 S0 | as stated | 1 | unchanged default output |
| D4 | c4 | RUN2: `solid_case_part2_f435.rs` (BV, BC and the rest, bits of creep and viscoelastic files against the library) | pass | rule 3; ADR 0872 | pass | 1 | unchanged default output |
| D5 | c4 | RUN3: `rcfd-api --lib`; RUN4: `baseline_hashes` | pass | rule 3; rule 7 | pass | 1 | unchanged default output |

D3's test `s0_schemas_unchanged` is expected to fail on its second digest: that failure is the additive golden edit, not a
miss, if and only if the first digest is equal and the printed second digest is the only difference; any other failure of
RUN2 is a miss. No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-api`, `cargo clippy -p rcfd-api --release --all-targets -- -D
warnings` (before RUN1), `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check`
on the proposal file and `python scripts/process_report.py --check`. Each is made once; an output already shown is not
made again.

## Negative controls and planned mutations

The negative controls are N1 (a temperature not read), R1 to R3 (refusals) and K2 (the activation's absence gives the
other material).

| Id | Mutation (site, by D) | Must be caught by |
|---|---|---|
| MU1 (committed, rule 16) | D2: the activation not read: the creep arm always builds `Material::creep` | K0 or K1 |
| MU2 | D4: the temperature not passed to the options | K1 (the library refuses the run) |
| MU3 | D2: the routing to `.activation` removed (the refusal reported at `creep_materials.<name>`) | R1 |
| MU4 | D3 (i) removed | R2 |
| MU5 | D3 (ii) removed | R3 |

MU1 is committed as `crates/rcfd-api/tests/solid_case_arrhenius_creep_f1014.mutation.patch` (made with `git diff`), first
line `# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test solid_case_arrhenius_creep_f1014 k0_k1_the_file_reproduces_the_library_run_of_a1e`.

The mutations are applied by a script in the scratch folder, one at a time, to one `git archive` copy of the branch head
(after the patch commit), made a git repository, by exact text replacement (each old text checked to occur once), the
source restored before the next, all built in the copy's `target/mutation`. Before each run `git diff --stat` in the copy
shows the one changed source file; a mutant that does not compile is not a run and is reported. MU0, the copy without a
mutation, runs first and must pass. Each mutant runs once
`cargo test --release -p rcfd-api --target-dir target/mutation --test solid_case_arrhenius_creep_f1014 --no-fail-fast -- --test-threads=1 --nocapture`.
A mutation is caught by a check if the check's row prints MISSED or its test panics at the row's computation. MU1 is
applied by `git apply` of the committed patch and its first line's command is run. Every committed
`crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`), among them
`solid_case_part2_f435.mutation.patch`, whose site is in `part2_errors`.

## Size

Size (agent): done; 0; 1; 1; 120000

(Expected done: the case reader already builds the creep material and runs `solve_in_time`; the only new path is two
optional keys, and A1e's options equal the case's defaults with `residual_tolerance` and `temperature` given. One heavy
run, `baseline_hashes`; the six mutant builds rebuild `rcfd-api` in one copy. One question: the reading of the key.
Bytes to read: the reading list 15400 and the code and tests above, about 105000.)

## Decision rule

- **done** for F-1014: every row K0 to D5 holds in its single registered run with no amendment of this registration (D3
  as stated, the second digest as the additive edit); the defaults are bit-identical (D1, D2, D3's first digest, D4,
  D5); and each of MU1 to MU5 is caught by a check it must be caught by.
- **partial**: otherwise, with the test file built and the default bits unchanged: a row missed (recorded as a miss with
  its number and cause and held by rule 2), a row met only after an amendment, a row not run or not deciding, or a
  mutation not caught by its checks.
- **todo**: the test file does not build or a default bit (D1, D2, D3's first digest, D4, D5) changes.

## What is not covered

- A temperature history or field on `[time_stepping]` (the library has them, ADR 0526, ADR 0534); a nodal temperature
  from a thermal result; the temperature in the report.
- The factor on another analysis of the file (the creep material runs only on `[time_stepping]`), and on the nonlinear
  transient integrator (ADR 0578).
- Material data: the numbers of the checks are ADR 0558's test numbers, not a measured alloy.

## Open questions for the maintainer

1. The shape of the key. (a) The acceptance's `creep = { base, a, n, m, activation }` is the existing table
   `[creep_materials.<name>]` with the optional `activation`, and `[time_stepping]` gains `temperature` (taken here on the
   maintainer's standing instruction of 2026-11-11 (take the recommendation)); (b) a separate inline key `creep = { base =
   ..., a, n, m, activation }` beside the table, two spellings of one material; (c) rename the table's keys to `a`, `n`,
   `m`, which changes files that exist. Recommendation: (a), one key per material and no existing file changed.

## Addendum 1: results (2026-11-30)

Commits after the registration (c9718f0b): 8d29c994 (the code, the test, the case file, the page section) and 44c883e5
(the committed mutation MU1). Each registered command was run once, in the release profile, with
`CARGO_TARGET_DIR` in the scratch folder and `CARGO_BUILD_JOBS=8`; no amendment was written. Clippy
(`cargo clippy -p rcfd-api --release --all-targets -- -D warnings`) passed before RUN1.

| Id | Limit | Measured | Met |
|---|---|---|---|
| K0 | equal | coefficient `1049062.7738599875`, bits equal to `1.25e-9 / f(T1)`; the material `Creep` with that `a`, `n = 3`, `m = 0`, `activation = Some(200000)` | yes |
| K1 | bits equal | 11110 and 11110 values, 0 differ, 101 step ends each | yes |
| K1m | `<= 1e-8` | `4.514996e-10` | yes |
| K2 | equal; bits equal | `a = 1.25e-9`, `activation = None`; 11110 values, 0 differ | yes |
| N1 | relative `<= 1e-8` | ratio `9.8838488885` against `9.8838489018`, `1.346438e-9` | yes |
| R0 | none | no diagnostic | yes |
| R1 | 4 of 4 | 4 of 4 at `creep_materials.alloy.activation` (0 and `-2e5` by the library's refusal, `inf` and `nan` by the schema, "expected number, got null") | yes |
| R2 | refused | refused at `time_stepping.temperature` | yes |
| R3 | 4 of 4 | 4 of 4 at `time_stepping.temperature` | yes |
| D1 | pass | `d1_part1_files_give_the_same_report_and_vtu` ok | yes |
| D2 | 30 of 30 | 30 of 30 | yes |
| D3 | first equal; second additive | `S0 [0xa82e677d48228c0a, 0x861f8e0e86cdcf66]` against the recorded `[0xa82e677d48228c0a, 0xa2522fa6b9efe42a]`: the first equal, the second changed by the two fields of D1 only (the test fails there, as registered) | yes |
| D4 | pass | 6 passed, 1 ignored (the existing record `r1_to_r6_refusals_known_miss`) | yes |
| D5 | pass | `--lib` 160 passed, 4 ignored; `baseline_hashes` 3 passed, 1 ignored (the existing record) | yes |

Additive golden edit (rule 3), for the lead to re-record: in
`crates/rcfd-api/tests/solid_case_nonlinear_default_bits_f973.rs`, `S0`'s second digest `0xa2522fa6b9efe42a` becomes
`0x861f8e0e86cdcf66`. The schema diff is the two added fields of D1 (`creep_materials.<name>.activation`,
`time_stepping.temperature`, each a float with default 0 and a document string), no field removed or changed. The first
digest (`schema()`) is unchanged.

Mutations, on one `git archive` copy of 44c883e5 in the scratch folder, `target/mutation`; each mutant changed one line of
`solid_case.rs` (`git diff --stat`: 1 file, 1 insertion, 1 deletion) and compiled. MU0 passed (3 of 3).

| Id | Must be caught by | Caught by |
|---|---|---|
| MU1 activation not read (committed patch, run by its expect-fail command) | K0 or K1 | K1: the file's run fails (the local creep iteration does not converge with `A = 1.05e6` and no factor) and the test fails at the run |
| MU2 temperature not passed | K1 | K1: the run is refused by the library ("a creep material with an Arrhenius factor needs a temperature"); also N1 |
| MU3 routing to `.activation` removed | R1 | R1 (0 and `-2e5` refused at `creep_materials.alloy`) |
| MU4 D3 (i) removed | R2 | R2 (no diagnostic at build) |
| MU5 D3 (ii) removed | R3 | R3 (0 and -1 not refused at build) |

All 132 committed `crates/*/tests/*.mutation.patch` files apply to 44c883e5 (`git apply --check`).

Deviation: `python scripts/fmt_check.py rcfd-api` was first run after the code was written and before its commit; it
showed rustfmt's layout of two expressions in the new test file. `rustfmt` was applied to that file and the check run
again, clean, before the code commit and before any registered run. No limit or test text changed.

Not run: the whole `rcfd-api` integration suite (rule 7); the Studio's tests (no Studio file touched).

Size (actual): done; 0; 1; 1; 135000

Decision by the registered rule: **done** for F-1014. Every row K0 to D5 held in its single run with no amendment, the
defaults are bit-identical (D1, D2, D3's first digest, D4, D5), the second S0 digest changed by added keys only, and MU1
to MU5 were each caught by a check they must be caught by. Open question 1 (the reading of the key) stays for the
maintainer's confirmation; it changes no result.

### For the lead: roadmap entries

> Status: done.

> ADR 0922, 2026-11-30, done: the solid case file's [creep_materials.<name>] takes activation (Q, J/mol) and builds Material::creep_arrhenius, Material::creep without it, and [time_stepping] takes temperature (K); a one-Hex8 file reproduces ADR 0558 A1e's library run bit for bit (11110 values, A1e's measure 4.5e-10), without activation it equals the Material::creep run, the T2/T1 ratio holds to 1.3e-9, activation 0, -2e5, inf, nan and a missing or non-positive temperature are refused at their keys; default digests and baseline_hashes unchanged, S0's intermediate_schema digest changed by added keys only; five of five mutations caught.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1: option (a). The S0 schema digest of F-973 is not re-recorded without the maintainer's word, so ADR 0923 (rule 13) reads both keys outside the schema.

Merged at 4cfc3b20.
