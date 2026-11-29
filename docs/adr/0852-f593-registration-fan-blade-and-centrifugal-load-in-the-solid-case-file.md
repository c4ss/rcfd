# ADR 0852: F-593 registration: the fan blade and the centrifugal load in the solid case file

Status: **REGISTERED 2026-11-29, written before any code of F-593 under this registration and before any run of its
checks.** Before this text no library or test code of this registration was written and nothing was compiled or run: the
files under "What was read" were read and the arithmetic below was done by hand. Results go in the addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f593-fan-blade-case-file.md` ([the brief](briefs/f593-fan-blade-case-file.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 5. Branch `f593-fan-blade-case-file`, at the
brief's commit 2a6d4435. Scratch folder `E:/projects/cfd/w49i-work/f593-fan-blade-case-file-scratch`. This is a further
registration of roadmap item F-593; its parent is
[ADR 0505](0505-f593-registration-library-fan-blade-mesher-in-rcfd-fem-builders.md), whose open question 1 (the case-file
keys) the maintainer approved on 2026-11-18 (that ADR's answers).

## The item

The acceptance of F-593 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. rcfd_fem::builders gains the structured Tet10 blade mesh of ADR 0500 D1 for an AxialFan with given divisions, with the sets hub, tip, pressure and suction; the solid case file gains a centrifugal load (axis, origin, speed) and a mesh source fan_blade (a ComputerFan or its defaults, the blade index and the divisions); the F-387 blade run from a file gives the bits of the library run, the existing solid-case and schema tests pass unedited, and docs/solid-case-file.md and docs/structural-solver.md describe the keys.

The library half (the builder and its sets) is done by ADR 0505. This registration covers the rest: (c) the two keys,
(d) the run from a file equals the library run in bits, (e) the existing tests, (f) the two pages.

## What was read

AGENTS.md; the rules (version 5); the brief; ADR 0505 in full (B1, B2, its checks and Addendum 1, open question 1 with the
proposed keys, the maintainer's answer); `docs/solid-case-file.md` in full; `crates/rcfd-api/src/solid_case.rs` in full
(`schema`, `parse_toml_in`, `semantic_errors`, `mesh`, `build`, `run`, `run_solid_case_file`, `line_of`, `diag`);
`crates/rcfd-api/src/case.rs` lines 39 to 130 (`collect_errors`, `locate_line`); `crates/rcfd-core/src/settings.rs` lines 1
to 372 (`Kind`, `Schema`, `optional`, `unit`, `default_value`, `to_json_schema`: every non-optional field of an object is in
its `required`); `crates/rcfd-fem/src/builders.rs` lines 250 to 399 (`fan_blade_tet4`, `fan_blade_tet10`,
`computer_fan_blade_tet10`, their refusals with keys `divisions`, `fan`, `blade`); `crates/rcfd-fem/src/model.rs` lines 820 to
940 and 1680 to 1700 (`Load::Centrifugal { axis, origin, omega }`, its validation: zero axis and non-finite values refused);
`crates/rcfd-mesh/src/fan_design.rs` lines 1 to 262 (`ComputerFan` and its parts, serde with `deny_unknown_fields`, every
field required except `deviation`; `PARAMS`; `ComputerFan::default()`); `crates/rcfd-mesh/src/fan.rs` lines 42 to 52
(`SectionFamily`, snake case); `crates/rcfd-fem/tests/sb_fan_blade_builder.rs` lines 1 to 60 and 215 to 250 (material
`E = 2.5e9 Pa`, `nu = 0.38`, `rho = 1300 kg/m^3`, 2000 rpm, 50 Pa, `clamped`, `static_options`, `modal_options`);
`crates/rcfd-fem/tests/sb_loads.rs` lines 1 to 40, 484 to 600 (the rotating bar of ADR 0276: `bar`, `tip`,
`c3_rotating_bar_and_e1`); [ADR 0276](0276-surface-and-body-loads-with-centrifugal-load.md) arithmetic 6 (the rotating radial
bar, lines 154 to 165), its set-up (lines 239 to 246), check C3 and its result; `docs/reference-data.d/0000-base.part` line
2053 (the rotating radial bar `sigma(r) = rho Omega^2 (L^2 - r^2)/2`, ADR 0489 arithmetic 7);
`crates/rcfd-api/tests/f616_superelement_case_default_bits.rs` lines 1 to 130 and
`crates/rcfd-api/tests/solid_case_reduction_keys_f889.rs` lines 1 to 260 (their tests `s1_schema_without_the_keys` and
`s1_schema_without_the_new_keys`: FNV digests of the solid schema with named keys removed, constants `0xc611735ab88857f7` and
`0x36594e64f4f9fb2d`); [ADR 0785](0785-f616-registration-case-file-keys-for-superelements-and-interface-enrichment.md)
finding 1 and [ADR 0797](0797-f889-registration-case-file-keys-of-the-reduction.md) (no golden file holds the solid schema);
ADR 0438 lines 1 to 120 and 400 to 479; [ADR 0849](0849-f386-registration-tet10-residual-floor.md) (the form of a
registration); `docs/process/tolerances.md`; `docs/structural-solver.md` lines 74 to 135; `scripts/process_report.py` lines
487 to 568.

### Finding 1: the schema golden is two digests in existing tests

No golden file holds the solid case's schema (ADR 0785 finding 1, searched again: `solid_case::schema` is named only by
`solid_case.rs`, `solid_parallel.rs` and tests). What holds it are the two existing tests above: each removes the keys of
its own item from `schema().to_json_schema()` and compares an FNV digest of the rest with a constant of main. Any key added
anywhere else changes both digests, so **both tests fail on this branch by the additive change alone**. That is the
"golden's test failing on that diff alone" the brief expects; it is recorded as such (check G1 shows that it is that diff
alone), and the two constants are left to the lead to re-record (open question 1). The tests are not edited.

## Arithmetic before this registration (by hand)

1. Rotating radial bar (ADR 0276 arithmetic 6, its set-up of lines 239 to 246): `L = 1 m`, section `b = 0.1 m`, `E = 2e11
   Pa`, `nu = 0`, `rho = 7850 kg/m^3`, `omega = 300 rad/s` about `z` through the origin, clamped on `xmin`. Exact tip
   `rho omega^2 L^3 / (3 E) = 7850 * 9e4 / 6e11 = 1.1775e-3 m`. ADR 0276 measured Hex8 `[16, 2, 2]` at `1.1e-15` of it.
2. The root's reaction balances the centrifugal resultant `rho omega^2 integral x dV = rho omega^2 b^2 L^2 / 2 = 7850 * 9e4 *
   0.01 / 2 = 3532.5 N` along `x` (the axial stress at the root, `rho omega^2 L^2 / 2 = 3.5325e8 Pa` of line 2053 of the
   reference data, times `b^2`).
3. The same bar shifted by `0.5 m` along `x`, with the axis through `(0.5, 0, 0)`: the same problem translated; its tip
   differs from item 1 by rounding of the coordinates only.
4. 2000 rpm is `2000 * 2 pi / 60 = 209.43951023931953 rad/s`; a reader that took `speed` in rpm would apply a load
   `(60 / (2 pi))^2 = 91.2` times smaller (and in the bar a tip 91 times off), far outside any limit below.

## Design

### D1. The keys (ADR 0505 open question 1, word for word)

- **Mesh source** `[mesh] generator = "fan_blade"` with keys `fan` (table: a `ComputerFan` as in the fan design file; absent
  means `ComputerFan::default()`), `blade` (integer, default 0, refused if `>= n_blades`), `divisions` (array of three
  positive integers, `n_c >= 2`, default `[12, 2, 8]`, refused otherwise). The mesh is `computer_fan_blade_tet10`; the
  surface and node sets `hub`, `tip`, `pressure`, `suction` and the element set `all` are usable by name in `[materials]`,
  `[constraints]` and `[loads]` (the node sets are `all`, `hub`, `tip`; the surface sets `hub`, `tip`, `pressure`,
  `suction`, as the builder makes them). Refused: `fan`, `blade` or `divisions` given with another generator.
- **Load** `[loads.<name>] kind = "centrifugal"` with `axis` (three numbers, not zero), `origin` (three numbers, default
  `[0, 0, 0]`), `speed` (number, rad/s, finite; one unit only, no `rpm` alias). Refusals: missing `axis` or `speed`, zero
  axis, non-finite value, unknown key (the file's usual `deny_unknown_fields`).

Readings of the proposal, taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation); none
changes a default result, a golden or a hash table:

- `divisions` is the existing key of `[mesh]` (the box's), which with `generator = "box"` keeps its meaning and its
  requirement. "Refused with another generator" therefore applies to `fan` and `blade`; `divisions` belongs to both.
  `fan` and `blade` are also refused with `source = "file"`, as every generator key is today.
- With `generator = "fan_blade"` the box keys `element`, `origin` and `lengths` are refused ("applies to generator =
  box"), as the file's other keys of another branch are.
- `fan` is read by the fan design's own serde reader (`serde_json::from_value::<ComputerFan>` of the table as written):
  every field required except `deviation`, plain SI numbers and degrees as in `fan_design.rs`, unknown keys refused. In the
  schema `fan` is an optional table that mirrors those fields (types and the defaults of `ComputerFan::default()`, shown to
  clients; the values used are the serde reader's), so that an unknown key or a wrong type inside it is reported with its
  dotted key and line like every other key. A missing field is reported at `mesh.fan` with serde's words naming the field.
- `origin` of a load is three lengths (units allowed, as the other lengths of the file); `axis` is three plain numbers (a
  direction, any non-zero length); `speed` is a plain number in rad/s (`x-rcfd-unit` `rad/s`), a string with a unit
  refused, as `reduction.cutoff`.
- A centrifugal load has no `set` (it acts on the whole model, as `gravity`); `set` and the other kinds' keys are refused
  with it, and `axis`, `origin`, `speed` with the other kinds.
- A library refusal of the blade (`FemError::InvalidValue` with key `divisions`, `fan` or `blade`) is reported at
  `mesh.<key>` with its line; the reader checks `n_c >= 2`, the list lengths, the zero axis and the serde reading itself
  before the build, so that they come with the file's other problems.

### D2. Files

`crates/rcfd-api/src/solid_case.rs` (the schema fields, `semantic_errors`, `mesh`, the load in `build`; nothing else);
`docs/solid-case-file.md` (the keys in the table and a section with an example); one sentence in `docs/structural-solver.md`
(the item's other page, rule 9: the topic page of the subject) replacing "cannot yet describe" with the keys; new test file
`crates/rcfd-api/tests/solid_case_fan_blade_f593.rs` and its patch `solid_case_fan_blade_f593.mutation.patch`; this ADR;
`docs/roadmap/proposals/0852-F-593.json`. No flow-solver file, no Studio file, no golden, CLI help or MCP tool list.

### D3. The models of the checks

- **Blade** (F-387 of ADR 0500 as ADR 0505 ran it): `[mesh] generator = "fan_blade"` (fan and blade by default, divisions
  M1 `[12, 2, 8]` by default), `[materials.pa]` `youngs_modulus = 2.5e9`, `poisson_ratio = 0.38`, `density = 1300.0`;
  `[constraints.hub]` `set = "hub"`, `components = ["x", "y", "z"]`. Loads: (a) `[loads.spin]` `kind = "centrifugal"`,
  `axis = [0.0, 0.0, 1.0]`, `speed` = 2000 rpm in rad/s written by `{:?}` of `2000.0 * 2.0 * PI / 60.0`; (b)
  `[loads.p]` `kind = "pressure"`, `set = "pressure"`, `pressure = 50.0`; (c) modal: `[analysis] type = "modal"`, `modes =
  4`, `tolerance = 1e-12`, `residual_test = "backward"` (ADR 0505's `modal_options(4)`). The library side builds
  `computer_fan_blade_tet10(&ComputerFan::default(), 0, [12, 2, 8])`, `SolidModel::new`, `add_material("all", ..)`, three
  `Constraint::displacement("hub", c, 0.0)`, the same load (`Load::centrifugal([0, 0, 1], [0; 3], omega)` or
  `Load::pressure("pressure", 50.0)`), and solves with the options the file gives (`StaticOptions::with_solver(Direct)`;
  `ModalOptions::new(4).tolerance(1e-12).residual_test(Backward)`).
- **Blade 1 with a deviation**: `fan` given as the table of `ComputerFan::default()` with `deviation.blades` of length 7,
  `chord_rel = 0.05` for blade 1 and zero elsewhere (ADR 0505 BC2), serialised by the test with `toml`; `blade = 1`,
  `divisions = [12, 2, 8]` given; load (a).
- **Rotating bar** (ADR 0276 arithmetic 6): `[mesh] element = "hex8"`, `origin = [0.0, -0.05, -0.05]`, `lengths = [1.0, 0.1,
  0.1]`, `divisions = [16, 2, 2]`; material `2.0e11`, `0.0`, `7850.0`; `[constraints.root]` `set = "xmin"`, all three
  components; `[loads.spin]` `kind = "centrifugal"`, `axis = [0.0, 0.0, 1.0]`, `speed = 300.0`. Tip: the mean of `u_x` over
  the node set `xmax` (ADR 0276's `tip`). Shifted bar: `origin = [0.5, -0.05, -0.05]` and the load's `origin = [0.5, 0.0,
  0.0]`. Scaled axis: `axis = [0.0, 0.0, 2.0]`.

## Checks

The registered run is `cargo test -p rcfd-api --release --test solid_case_fan_blade_f593 -- --test-threads=1 --nocapture`,
once, with its four tests `fb_blade_file_against_library` (FB0 to FB4, NC2), `c_rotating_bar` (C1 to C5, NC3),
`rf_refusals` (RF, NC1) and `g_schema_and_page` (G1, DOC1). Each test prints every row with its number and fails at its end
if a row missed. A record run R0 precedes the library code: the existing test `s1_schema_without_the_new_keys` of F-889
with `F889_SCHEMA_OUT` set, once, on the unchanged library, writes main's schema as pretty JSON to the scratch folder (the
test's own facility for the additive diff); after the code the same is done once on the branch, and the two files are
compared with `git diff --no-index` for the diff shown in the addendum.

| # | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| FB0 | the blade mesh from the file (no key but `generator`) against `computer_fan_blade_tet10(default, 0, [12, 2, 8])`: `f64::to_bits` of every coordinate, every connectivity entry, the node sets `all`, `hub`, `tip`, the element set `all`, the surface sets `hub`, `tip`, `pressure`, `suction` | 0 differences; 1056 elements | the acceptance ("gives the bits of the library run"); 1056 from ADR 0505 BM1 | 0 | 1 | code verification |
| FB1 | blade, load (a), static: every displacement component from the file against the library: largest difference over the largest magnitude; and the count of components whose bits differ | `<= 1e-12`; count recorded (expected 0) | F-386's acceptance (file run against library calls: limit 1e-12, expected identical), as ADR 0438; the brief | 0 | unbounded (estimate 0) | code verification |
| FB2 | blade, load (b), static: as FB1 | `<= 1e-12` | as FB1 | 0 | unbounded (estimate 0) | code verification |
| FB3 | blade, modal (c): the four frequencies from the file against the library, largest relative difference; bits | `<= 1e-12`; recorded (expected 0) | as FB1 | 0 | unbounded (estimate 0) | code verification |
| FB4 | blade 1 with the deviation given as `fan`: the mesh as FB0 against `computer_fan_blade_tet10(cf, 1, [12, 2, 8])`, and it differs from the FB0 mesh in at least one coordinate; load (a) as FB1 | 0 differences, at least 1 against FB0; `<= 1e-12` | as FB0 and FB1; ADR 0505 BC2 (5712 coordinates differ) | 0; 5712; 0 | 1 | code verification |
| C1 | rotating bar from the file: tip against `rho omega^2 L^3 / (3 E)` (1.1775e-3 m) | `<= 1e-2` relative | ADR 0276 C3 (the same bar, limit 1e-2) | 1.1e-15 (ADR 0276 C3, measured) | 9e12 | code verification |
| C2 | shifted bar with the load's `origin` (arithmetic 3): tip against the same closed form | `<= 1e-2` relative | ADR 0276 C3 | 1e-13 | 1e11 | code verification |
| C3 | rotating bar: the magnitude of the report's `reactions.total` against `rho omega^2 b^2 L^2 / 2 = 3532.5 N` (arithmetic 2) | `<= 1e-8` relative | ADR 0500 and ADR 0505 BR1 (centrifugal reactions against `rho omega^2 S_perp`, limit 1e-8) | 1e-12 | 1e4 | code verification |
| C4 | rotating bar with `axis = [0, 0, 2]` against `axis = [0, 0, 1]`: every displacement component, largest difference over the largest magnitude | `<= 1e-12` | tolerance table, "Same discrete problem by two routes" (only rounding separates them: the axis is normalised) | 1e-16 | 1e4 | code verification |
| C5 | rotating bar from the file against ADR 0276's bar built by library calls (`hex_box`, `Load::centrifugal([0, 0, 1], [0; 3], 300.0)`) and solved with the file's options: as FB1 | `<= 1e-12`; count recorded (expected 0) | as FB1 | 0 | unbounded (estimate 0) | code verification |
| RF | the 27 refusals of the table below: each case text gives `Err` from `SolidCase::parse_toml_in` or from `build`, with a diagnostic whose path is the registered key and whose line is the registered line (the line of that key in the text, else of its table header, found by the test in the text) | 27 of 27 | F-386's acceptance (an error with the key and the line), ADR 0505 open question 1 (the refusals), the brief | 27 | 1 | code verification |
| NC1 | positive control of RF: the blade case of FB1, the rotating bar of C1 and the shifted bar of C2 parse and build with no diagnostic | 3 of 3 | the tolerance table, negative controls (a refusal test is not vacuous) | 3 | 1 | code verification (negative control) |
| NC2 | the comparison of FB0 run on the file's blade 0 against the library's blade 1 of the FB4 fan reports differences | at least 1 | the tolerance table, negative controls | 5712 (ADR 0505 BC2) | 1 | code verification (negative control) |
| NC3 | the C1 tip against the closed form at `omega = 300 * 2 pi / 60` (a reader in rpm) misses | relative error `> 1e-2` | arithmetic 4 | 90 | 9e3 | code verification (negative control) |
| G1 | the branch's `schema().to_json_schema()` with the additions of D1 removed (the `fan_blade` and `centrifugal` enum values, the properties `fan`, `blade`, `axis`, `origin`, `speed` and their `required` entries), then F-616's and F-889's own removals: digests equal to their constants `0xc611735ab88857f7` and `0x36594e64f4f9fb2d` | equal, both | rule 3 (additive golden edit: only adds entries) | equal | 1 | unchanged default output |
| DOC1 | `docs/solid-case-file.md` names `fan_blade`, `fan`, `blade`, `centrifugal`, `axis`, `origin` and `speed`; `docs/structural-solver.md` names `fan_blade` and `centrifugal`; `cargo test -p rcfd-cli --release --test docs_site` | all named; passes | the acceptance (the two pages describe the keys) | as stated | 1 | code verification |
| B1 | defaults: `cargo test -p rcfd-api --release` `--lib`, `--test baseline_hashes`, `--test sb_solid_case`, `--test sb_solid_case_iterative`, `--test f616_superelement_case`, `--test f616_superelement_case_default_bits`, `--test solid_case_reduction_keys_f889`, `--test sb_solid_case_tet10_floor_adr0849`; `cargo test -p rcfd-workspace --release --test solid_run_f990` | all pass, except the two schema digests of finding 1 (`s1_schema_without_the_keys`, `s1_schema_without_the_new_keys`), which fail and are explained by G1 | rule 3; tolerance table, "Bit-identity of default output" | as stated | 1 | unchanged default output |
| FM1 | `cargo fmt -p rcfd-api --check`; `cargo clippy -p rcfd-api --all-targets -- -D warnings` | clean | rule 7 | clean | 1 | code verification |

No row is of kind validation: the item claims no agreement with a measured case.

The refusals of RF (case texts in the test; the base is the blade case of FB1 or the bar of C1, with one change each). For
each the registered path; the line is that of the path's key in the text, or of its table header where the key is absent
or the problem is the table's:

| # | Change | Path |
|---|---|---|
| 1 | `fan_blade` with `lengths = [1.0, 0.1, 0.1]` | `mesh.lengths` |
| 2 | `fan_blade` with `element = "tet10"` | `mesh.element` |
| 3 | `fan_blade` with `origin = [0.0, 0.0, 0.0]` | `mesh.origin` |
| 4 | `generator = "box"` (the bar) with `blade = 0` | `mesh.blade` |
| 5 | the bar with a `[mesh.fan]` table | `mesh.fan` |
| 6 | `source = "file"`, `file = "x.msh"` with `blade = 1` | `mesh.blade` |
| 7 | `divisions = [1, 2, 8]` | `mesh.divisions` |
| 8 | `divisions = [12, 0, 8]` | `mesh.divisions` |
| 9 | `divisions = [12, 2]` | `mesh.divisions` |
| 10 | `blade = 7` (the default fan has 7 blades) | `mesh.blade` |
| 11 | `blade = -1` | `mesh.blade` |
| 12 | `[mesh.fan]` with an unknown key `blades = 7` beside the full table | `mesh.fan.blades` |
| 13 | `[mesh.fan]` without `r_tip` | `mesh.fan` |
| 14 | `[mesh.fan]` with `r_tip` equal to `r_hub` (the blade does not validate) | `mesh.fan` |
| 15 | `[mesh.fan]` with `n_blades = "seven"` | `mesh.fan.n_blades` |
| 16 | centrifugal without `axis` | `loads.spin.axis` |
| 17 | centrifugal without `speed` | `loads.spin.speed` |
| 18 | `axis = [0.0, 0.0, 0.0]` | `loads.spin.axis` |
| 19 | `axis = [0.0, 1.0]` | `loads.spin.axis` |
| 20 | `origin = [0.0, 0.0]` | `loads.spin.origin` |
| 21 | `speed = "2000 rpm"` | `loads.spin.speed` |
| 22 | `speed = inf` | `loads.spin.speed` |
| 23 | centrifugal with `set = "all"` | `loads.spin.set` |
| 24 | centrifugal with `traction = [1.0, 0.0, 0.0]` | `loads.spin.traction` |
| 25 | `kind = "gravity"`, `acceleration = [0.0, 0.0, -9.81]` with `axis = [0.0, 0.0, 1.0]` | `loads.g.axis` |
| 26 | `kind = "traction"` on `tip` with `speed = 1.0` | `loads.t.speed` |
| 27 | centrifugal with an unknown key `rpm = 2000.0` | `loads.spin.rpm` |

### Negative controls and planned mutations

Controls: NC1 (valid cases are accepted), NC2 (the bit comparison can fail), NC3 (the bar check sees a unit misread).
Mutations, each on a scratch copy of the tree (`git archive` of the branch head) with its own target directory, the new
test file run once for each:

| Id | Mutation (in `solid_case.rs`) | Must be caught by |
|---|---|---|
| MU1 (committed, rule 16) | the centrifugal load takes `speed * 2 pi / 60` (speed read as rpm). Patch `crates/rcfd-api/tests/solid_case_fan_blade_f593.mutation.patch`, first line `# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test solid_case_fan_blade_f593 c_rotating_bar` | C1, C3, C5; FB1 |
| MU2 | the load's `origin` ignored (always the origin) | C2 |
| MU3 | `blade` ignored (always 0) | FB4 |
| MU4 | `fan` ignored (always `ComputerFan::default()`) | FB4 |
| MU5 | the default divisions `[12, 2, 9]` | FB0 |
| MU6 | the refusal of `fan` and `blade` with `generator = "box"` removed | RF 4, 5 |
| MU7 | a library refusal of the blade reported at `mesh` instead of `mesh.<key>` | RF 10, 14 |
| MU8 | the refusal of `set` with a centrifugal load removed | RF 23 |

## Size

Size (agent): done; 0; 0; 1; 180000

(Expected done: the keys are approved and the library exists. No further registration expected. No heavy run: the blade at
M1 solved directly and four modes take seconds in release. One question for the maintainer: the two schema digests of
finding 1.)

## Decision rule

- **done** for F-593: both keys read and run as registered (FB0 to FB4, C1 to C5 met), the bit test and the centrifugal
  check hold, every refusal names its key and line (RF and NC1 met), the schema's diff is additive only (G1 met), the
  pages name the keys (DOC1), the existing tests pass except the two digests of finding 1 (B1), and each mutation is caught.
- **partial**: otherwise, with each miss recorded by rule 2 as a `*_known_miss` record with its limit, or a mutation not
  caught.
- **todo**: the keys could not be built.

## What is not covered

- The two digests of finding 1 are not re-recorded here (existing tests; the lead's step, open question 1).
- `mesh.fan` takes the fan design's serde form only; the fan design's own constraint checker (`ComputerFan::check`) is not
  run (the library refuses only what `AxialFan::validate` refuses, as in ADR 0505).
- Mid-edge nodes on the curved surface (ADR 0505 open question 2) and the rotating blade's stress stiffening, spin
  softening and Coriolis effects: not part of the keys.
- No CLI subcommand, no MCP tool (F-405), no Studio control.

## Amendment 1 (2026-11-29): two defective set-ups of RF, written before the corrected run

The registered run (commit 794ff983, the four tests once, log `run.log` in the scratch folder) met every row but RF, which
gave 25 of 27. The two misses are defects of the test's set-up, not of the reader, read from the printed diagnostics:

- **RF 8** (`divisions = [12, 0, 8]`): the diagnostic is `mesh.divisions.1` at line 3, "0 outside [Some(1),
  Some(1000000)]". The schema names a list element by its index, as for every list of the file since ADR 0438
  (`collect_errors` joins the index; `line_of` drops it for the line). The registration's expected path `mesh.divisions`
  was wrong about that convention; the key and the line are both named.
- **RF 12** (`blades = 7` in `[mesh.fan]`): the diagnostic is `mesh.fan.blades` at line 22, the line of `blades = 7`. The
  test looked for the first line containing `blades = 7`, which is line 21, `n_blades = 7`. The marker matched the wrong
  line.

Correction: a test `rf_refusals_corrected` with the same 27 texts, the expected path of RF 8 `mesh.divisions.1`, and the
line of each marker found as the first line that **starts** with it (after leading spaces), so that `blades = 7` no longer
matches `n_blades = 7`. Limit unchanged: 27 of 27 with key and line; NC1 unchanged. The test `rf_refusals` stays as an
ignored record of the registered run (rule 2). The corrected test is run once, with the same command restricted to it.

A slip of the registration's arithmetic 2 is also recorded here, without effect on any check: `rho omega^2 b^2 L^2 / 2 =
7850 * 9e4 * 0.01 / 2` is `3.5325e6 N`, not `3532.5 N` (the root stress `3.5325e8 Pa` times `b^2 = 0.01 m^2`). Check C3
computes the formula, not the number, and its relative limit is unchanged; the run printed 3532500 N.

## Addendum 1: results (2026-11-29)

Code: commit 794ff983 (`crates/rcfd-api/src/solid_case.rs`: `fan_schema`, the fields `fan`, `blade`, `axis`, `origin`,
`speed`, the enum values `fan_blade` and `centrifugal`, `SolidCase::fan`, the branches in `semantic_errors`, `mesh` and
`build`; the test file; the two pages); amendment 1 and its test change (9fc37147, 2f5546c0); the committed mutation patch
and this addendum after them. Registered run: the four tests once (`run.log`); RF corrected by amendment 1 and its test run
once (`run-corrected.log`). Logs in the scratch folder. Run in release, Claude Opus 5.5.

### Measured

| # | Limit | Measured | Met |
|---|---|---|---|
| FB0 | 0 differences; 1056 elements | 0; 1056 | met |
| FB1 | `<= 1e-12`; bits recorded | 0; 0 components differ | met |
| FB2 | `<= 1e-12` | 0; 0 differ | met |
| FB3 | `<= 1e-12` | 0; 0 differ; 188.832747, 591.274531, 1283.053578, 1834.966925 Hz (the first equal to ADR 0505's 188.832747) | met |
| FB4 | 0 differences, at least 1 against FB0; `<= 1e-12` | 0; 5712; 0 (0 differ) | met |
| C1 | `<= 1e-2` | 1.105e-15 | met |
| C2 | `<= 1e-2` | 5.893e-15 | met |
| C3 | `<= 1e-8` | 3.955e-15 (`reactions.total` = [-3532499.999999986, -2.5e-9, -4.5e-10] N) | met |
| C4 | `<= 1e-12` | 0 (0 differ) | met |
| C5 | `<= 1e-12` | 0 (0 differ) | met |
| RF (registered run) | 27 of 27 | 25 of 27: RF 8 and RF 12 missed by the set-up (amendment 1) | missed |
| RF (corrected, amendment 1) | 27 of 27 | 27 of 27 | met |
| NC1 | 3 of 3 | 3 of 3 (both runs) | met |
| NC2 | at least 1 | 5712 | met |
| NC3 | `> 1e-2` | 90.19 | met |
| G1 | both digests equal | `0xc611735ab88857f7`, `0x36594e64f4f9fb2d` | met |
| DOC1 | all named; docs_site passes | none missing; docs_site 2 passed | met |
| B1 | pass except the two digests | rcfd-api `--lib` 160 passed, 4 ignored; baseline_hashes 3 passed, 1 ignored; sb_solid_case 8 passed, 4 ignored; sb_solid_case_iterative 3 passed, 1 ignored; f616_superelement_case 6 passed; f616_superelement_case_default_bits 1 passed, `s1_schema_without_the_keys` failed (new digest `0x15aa3ec002d766ce`); solid_case_reduction_keys_f889 11 passed, `s1_schema_without_the_new_keys` failed (new digest `0x6bf0beceaa9e45f6`); sb_solid_case_tet10_floor_adr0849 2 passed; rcfd-workspace solid_run_f990 2 passed | met (as registered) |
| FM1 | clean | `cargo fmt -p rcfd-api --check` cannot start (os error 206); `rustfmt --check` of the two Rust files touched: clean; clippy `-p rcfd-api --all-targets -D warnings`: clean | met |

Each refusal's message is printed in `run.log` with its key and its line, for example `mesh.blade` at line 3, "blade 7
does not exist in a fan of 7 blades"; `loads.spin.speed` at line 16, "dimension mismatch: expected 1, found s^-1" for
`"2000 rpm"`; `loads.spin.speed` at line 16, "expected number, got null" for `inf`.

### Mutations (scratch copy `tree`, `git archive` of 2f5546c0, target `mut-target`, script `mutate.py`, logs `MU1.log` to `MU8.log`)

| Id | Caught by |
|---|---|
| MU1 speed read as rpm (committed) | C1, C2, C3, C5 (each 0.989), NC3, FB1, FB4 |
| MU2 origin ignored | C2 (0.75) |
| MU3 blade ignored | FB4 (0 differences against blade 0), RF 10 |
| MU4 fan ignored | FB4, RF 14 |
| MU5 default divisions `[12, 2, 9]` | FB0 (1188 elements), FB1, FB2, FB3 |
| MU6 fan and blade allowed with the box | RF 4, RF 5 |
| MU7 library refusal at `mesh` | RF 10, RF 14 |
| MU8 set allowed with centrifugal | RF 23 |

Eight of eight caught. The committed patch `crates/rcfd-api/tests/solid_case_fan_blade_f593.mutation.patch` applies
(`git apply --check`), as do the two committed patches of `rcfd-api` before it (F-889, ADR 0849).

### The schema diff (additive)

No golden file holds the solid schema (finding 1). The pretty JSON of `schema().to_json_schema()` of main (record R0, from
F-889's own `F889_SCHEMA_OUT`) and of the branch (`F593_SCHEMA_OUT` of the new test) are `schema-main.json` and
`schema-branch.json` in the scratch folder; their diff `schema.diff` has 341 added lines and 4 removed, and each removed
line is the last element of an array that gains a trailing comma (`"gravity"` of the load kinds, `"acceleration"` of the
load's `required`, `"box"` of the generators, `"quadratic"` of the mesh's `required`). Added: the enum values
`centrifugal` and `fan_blade`; the properties `axis`, `origin`, `speed` of a load and `blade`, `fan` (optional, the
mirrored fan design) of `[mesh]`; `axis`, `origin`, `speed` and `blade` in the two `required` lists. Nothing is removed or
changed: G1 shows that removing exactly these gives main's schema under both existing digest procedures. To re-record
(the lead's step): the constant `S1` of `crates/rcfd-api/tests/f616_superelement_case_default_bits.rs` becomes
`0x15aa3ec002d766ce` (13408 bytes), and that of `crates/rcfd-api/tests/solid_case_reduction_keys_f889.rs` becomes
`0x6bf0beceaa9e45f6` (14717 bytes), the values those tests print on this branch.

### Deviations

- RF's set-up was defective in two rows and was corrected by amendment 1 before its corrected run; the registered run's test
  stays as the ignored record `rf_refusals`.
- Arithmetic 2 of the registration had a slip (3532.5 N for 3.5325e6 N), recorded in amendment 1; no check depends on it.
- `cargo fmt -p rcfd-api --check` cannot start on this machine (os error 206); `rustfmt --check` was run on the files touched.

### Not run, not done

The whole workspace suite and whole-crate integration runs (rule 7: the lead's). The two digest constants are not
re-recorded (open question 1).

### Size

Size (agent): done; 0; 0; 1; about 200000

### Decision

**done** by the registered rule: both keys read and run (FB0 to FB4, C1 to C5 met), the bit test and the centrifugal check
hold, every refusal names its key and line (RF as corrected, NC1), the schema's diff is additive only (G1), the pages name
the keys (DOC1), the existing tests pass except the two digests of finding 1 (B1), and eight of eight mutations are caught.
The acceptance's "the existing solid-case and schema tests pass unedited" holds once the lead re-records the two digests.

## Open questions for the maintainer

1. **The two schema digests (finding 1).** `s1_schema_without_the_keys` (F-616) and `s1_schema_without_the_new_keys`
   (F-889) fail on this branch by the additive diff alone. Options: (a) the lead re-records both constants as an additive
   golden edit (values above), with the diff in the ledger; (b) leave them failing until a further item; (c) replace the
   digests by a test that strips every later addition (as G1 does). Recommendation: (a), under the class rule of rule 3
   that the maintainer approved for this item on 2026-11-18.

## For the lead: roadmap entries

> F-593 status done.

> ADR 0852, 2026-11-29, done: the solid case file takes the mesh source generator = "fan_blade" (fan as the fan design's own table or its defaults, blade, divisions default [12, 2, 8]) and the load kind = "centrifugal" (axis, origin, speed in rad/s); the F-387 blade from a file equals the library run in bits (mesh and sets, centrifugal and pressure displacements, four frequencies, blade 1 of a deviated fan), the rotating bar from a file is within 1.1e-15 of rho omega^2 L^3/(3E) and its reaction within 4e-15 of rho omega^2 b^2 L^2/2, 27 refusals name key and line (two set-ups corrected by amendment 1), the schema diff is additive only (its two digest tests of F-616 and F-889 fail on that diff alone and are to be re-recorded), eight of eight mutations caught.

The same entries are in `docs/roadmap/proposals/0852-F-593.json`.

## Answers of the maintainer (2026-11-29), written by the lead

1. The two digests: option (a), re-recorded by the lead as an additive golden edit, taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always); the class rule of agent rules rule 3
   and the maintainer's approval of 2026-11-18 for this item apply. `S1` of `f616_superelement_case_default_bits.rs` went from
   `0xc611_735a_b888_57f7` to `0x15aa_3ec0_02d7_66ce`, `S1` of `solid_case_reduction_keys_f889.rs` from `0x36594e64f4f9fb2d`
   to `0x6bf0beceaa9e45f6`. The schema's diff adds 341 lines (the keys `axis`, `origin`, `speed`, the load kind `centrifugal`,
   the mesh generator `fan_blade` and its keys `fan`, `blade`, `divisions`); its four removed lines come back with a comma added
   (the enum lists that gained an entry).

The status is recorded partial, not done as proposed: by agent rules rule 8, a miss with a diagnosed cause is proposed partial,
and RF 8 and RF 12 missed in the registered run (two faults of the test) and were met only after amendment 1.

Merged at 405ce122 and pushed at 60b61fff.
