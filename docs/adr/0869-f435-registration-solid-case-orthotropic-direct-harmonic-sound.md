# ADR 0869: F-435 registration, part 1: orthotropic materials, the direct harmonic solve with a loss factor and the radiated sound in the solid case file

Status: **REGISTERED 2026-11-29, written before any code of F-435 and before any run of its checks.** Before this text no
library or test code of this part was written and nothing of it was compiled or run: the files under "What was read" were
read and the arithmetic below was taken from closed forms and from numbers recorded in earlier ADRs. Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f435-solid-case-advanced-analyses.md` ([the brief](briefs/f435-solid-case-advanced-analyses.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f435-solid-case-advanced-analyses`, at the brief's commit aeacc003 (equal to origin/main when this was written). Scratch
folder `E:/projects/cfd/w49i-work/f435-solid-case-advanced-analyses-scratch`. Stub
[ADR 0338](0338-solid-case-file-advanced-analyses.md); the file it extends: [docs/solid-case-file.md](../solid-case-file.md).

## The item

The acceptance of F-435 (read from `docs/roadmap.json` by a script), unchanged, numbered here:
(c1) each new analysis from a file has the bits of the same model run by library calls, limit 1e-12, expected identical;
(c2) one closed-form check of each library package from files: (c2a) the off-axis block (ADR 0312), (c2b) the relaxation
curve (ADR 0313), (c2c) the rotating creeping bar (ADR 0314), (c2d) the bar with a loss factor (ADR 0315), (c2e) the
cantilever life (ADR 0316), (c2f) the plane oscillator's split (ADR 0318), (c2g) the single-mode mean square (ADR 0320),
(c2h) the piston's equivalent radiated power (ADR 0321); (c3) refused with the key and the line: (c3a) an unknown key,
(c3b) a material that lacks a required constant, (c3c) a fatigue request without a mean or an alternating case, (c3d) a
table that is not increasing, (c3e) an analysis that names a missing set; (c4) every solid case file of the tests of the
earlier tiers gives the same report and the same `.vtu` bytes; (c5) no flow case key, CLI help, MCP tool list, hash table
or golden changes.

**The work is too large for one registration (brief, task 1); this is part 1, whole by itself.** It covers the orthotropic
material with material axes (c2a), the direct harmonic solve with structural damping (c2d) and the radiated sound as a
result of it (c2h), with c1, c3a, c3b, c3d and c3e for its tables, c4 and c5. **Part 2 (a further registration under
F-435, rule 13) is named here:** the viscoelastic Prony material (c2b), creep (c2c), fatigue with mean and alternating cases
(c2e, c3c), the Coriolis term of a rotating part (c2f) and random vibration from spectra (c2g). Part 2 needs a time-stepping
analysis of the file (the viscoelastic and creep materials run only on `nonlinear::solve_in_time`, ADR 0485 and ADR 0489)
and a change of the `[rotating]` table of ADR 0863 (the Coriolis option), which is why it is a part of its own.

## What was read

AGENTS.md, the rules (version 6) and the brief in full; ADR 0338 in full; ADR 0866 in full; `docs/solid-case-file.md` in
full; the roadmap entries of F-409, F-410, F-411, F-412, F-413, F-415, F-417, F-418 and F-435 (by a script), with the gaps
of F-412, F-415 and F-418. Code: `crates/rcfd-api/src/solid_case.rs` (`parse_toml_in`, `semantic_errors`, `build`,
`other_entry`, `run_solid_case_any`, `intermediate_schema`, `split_intermediate`, `dynamic_fields`, `DynamicAnalysis`,
`dynamic_errors`, `run_dynamic`, `dynamic_report`, `node_array`, `dynamic_vtu_string`, `write_dynamic`); `rcfd-fem`:
`model.rs` (`Material::Orthotropic`, `Material::orthotropic`), `material.rs` (`check_axes`, `AXES_TOLERANCE` = 1e-12,
`MaterialAxes`, `elasticity_matrix`), `mat_ortho.rs` (the public functions), `harmonic_direct.rs` (module text,
`DirectHarmonicOptions`, `LossFactor`, `DirectHarmonic::new`, `response`, `sweep`); `rcfd-post` `solid_acoustic.rs`
(`VibratingSurface::from_displacement`, `from_response`, `equivalent_radiated_power`, `ErpReport`); the library tests
`sa_ortho.rs` (`about_z`, `cube`, `three_two_one`, `off_axis_block`, `o4_n4_p1_off_axis_tension`),
`sa_harmonic_direct.rs` (`bar_with`, `tip_load`, `h1_h2_h7_loss_factor_bar`), `sa_solid_acoustic.rs` (E1);
`crates/rcfd-api/tests/si_solid_case_dynamic.rs` and `si_solid_case_dynamic_default_bits.rs`,
`solid_case_nonlinear_default_bits_f973.rs` (`s0_schemas_unchanged`).

Findings that shape the design:

1. The material keys of `[materials.<name>]` are in `schema()`, a golden. An orthotropic material is therefore a table of
   its own, `[orthotropic_materials.<name>]`, checked by `intermediate_schema()` as the brief says (ADR 0863 answer 2).
2. `semantic_errors` requires at least one `[materials.<name>]`; a case whose only material is orthotropic needs a one-line
   hook there (the condition gains "and no `[orthotropic_materials.<name>]`").
3. The static solve, the recovery and the modal analysis take an orthotropic material with fixed axes
   (`Material::elasticity_matrix`, ADR 0452 D3, ADR 0457); cylindrical and per-element axes vary by point and are left to
   part 2 or later (not covered).
4. F-973's test `s0_schemas_unchanged` pins the digest of `intermediate_schema()` (0x4dcf25b788118302). The new fields
   change it by added keys only; rule 3's additive class, left to the lead with the diff and the new constant (brief).

## Arithmetic before this registration

1. **Off-axis block** (ADR 0452 O4, reused): the unit cube of one Hex8, `E = (1.4e11, 1e10, 1e10)`, `nu = (0.3, 0.3,
   0.45)`, `G = (5e9, 5e9, 3.5e9)`, `alpha = (-1e-6, 3e-5, 2e-5)`, `rho = 1600`; the three-two-one support (node sets `p0`
   at (0, 0, 0) in x, y, z; `p1` at (1, 0, 0) in y, z; `p2` at (0, 1, 0) in z, by boxes of half-width 1e-9); traction `+1e6`
   on `xmax` and `-1e6` on `xmin` in x. The axes are turned about z: rows `axis_1 = (c, s, 0)`, `axis_2 = (-s, c, 0)`,
   `axis_3 = (0, 0, 1)`, written to 17 digits (30 degrees: `c = 0.8660254037844387`, `s = 0.49999999999999994`; 15:
   `0.9659258262890683`, `0.25881904510252074`; 45: `0.7071067811865476` twice; 60: `0.5000000000000001`,
   `0.8660254037844386`). The closed form takes `c` and `s` as the file writes them: `1/E_x = c^4/E1 + s^4/E2 + (1/G12 - 2
   nu12/E1) s^2 c^2`, `eps_xx = sigma/E_x` at every integration point, and the shear-extension ratio `eta = S16 E_x` with
   `S16 = (2 S11 - 2 S12 - S66) s c^3 - (2 S22 - 2 S12 - S66) s^3 c` (ADR 0452 O4). Library 1.4e-14 at all four angles.
2. **Loss-factor bar** (ADR 0448 H1, reused): `hex_box([0, 0, 0], [1, 0.04, 0.04], [80, 1, 1])`, `E = 2e11`, `nu = 0`,
   `rho = 7850`, `all` in y, z, `xmin` in x, tip force 0.25 N in x at each node of `xmax` (`F = 1 N`), `eta = 0.02` on every
   material. `c0 = sqrt(E/rho) = 5047.544651250688 m/s`, `omega_1 = pi c0/(2 L) = 7928.664597517808 rad/s`; the file's
   `frequencies = [3964.332298758904, 7928.664597517808, 11892.996896276713]` (0.5, 1.0, 1.5 times). Closed form `X =
   F tan(k L)/(E* A k)`, `E* = E (1 + i eta)`, `k = omega sqrt(rho/E*)` at the run's own omegas. Library amplitude errors
   2.3e-6, 1.6e-3, 2.1e-4 (limit 5e-3).
3. **Piston** (ADR 0468 E1, reused on the bar): with `nu = 0` and the lateral constraints the face `xmax` (one Quad4 of area
   `S = 0.0016`) moves as a rigid piston with the normal velocity `V = i omega X_tip`. Air `rho = 1.2 kg/m^3`, `c = 340 m/s`:
   `ERP = rho c S |V|^2/2` (ADR 0468 E1, limit 1e-12). The four tip nodes have equal responses up to rounding; the
   reference takes the first node of `xmax`; estimate about 1e-14.
4. **Negative control N2**: the same bar without the loss factor at 0.5 omega_1 against the lossy closed form: the complex
   error `|X_0 - X_eta|/|X_eta|` of the two closed forms is 2.57e-2 (by a script of these formulas).

## Design

### D1. `[orthotropic_materials.<name>]` (model data, in `intermediate_schema()`)

- `element_set` (default `all`); `youngs_moduli` (3 pressures `E1, E2, E3`, required), `poisson_ratios` (3 numbers `nu12,
  nu13, nu23`, required), `shear_moduli` (3 pressures `G12, G13, G23`, required), `density` (default 0), `expansion` (3
  numbers, 1/K, default 0); `axes` = `global` (default: the identity) or `fixed` with `axis_1`, `axis_2`, `axis_3` (3
  numbers each, required there, the rows of the material axes in global components, as written: not normalised).
- Built by `Material::orthotropic(e, nu, g, density, expansion, MaterialAxes::fixed(rows))` and added to its element set
  after the `[materials.<name>]` of the case, in name order (a one-line hook in `build`).
- Refused with the key and the line: an unknown key; a missing constant (`orthotropic_materials.<name>.<key>`, "required",
  c3b); a list of another length than 3; `axis_<i>` with `axes = "global"` or missing with `fixed`; the library's refusal of
  a constant at the key of its list (`e_*` at `youngs_moduli`, `nu_*` at `poisson_ratios`, `g_*` at `shear_moduli`, the
  axes at `axes`, the rest at the table); an element set that does not exist (`.element_set`, c3e).
- A case may have only orthotropic materials (finding 2).

### D2. `[direct_harmonic]` (an analysis)

- `frequencies` (angular, rad/s, plain numbers, required, positive and strictly increasing, c3d), `loss_factor` (a plain
  number >= 0, default 0: `LossFactor::Constant` on the element set of every material of the model, in the model's order;
  0 adds none), `rayleigh_alpha` and `rayleigh_beta` (default 0; `DirectHarmonicOptions::rayleigh` when either is not 0),
  `threads` (default 0 = the library's default).
- Run: `DirectHarmonic::new(model, options)`, then `sweep(&HarmonicLoad::from_model(model), &frequencies)`. At least one
  `[loads.<name>]` is required (path `loads`, line of `[direct_harmonic]`).
- Report: `analysis` = `direct_harmonic`, `unknowns`, `omegas` and per frequency the `peak` (largest amplitude, its node,
  component and phase, as `[harmonic]` writes it). `.vtu`: `re_<j>`, `im_<j>` per frequency.
- One analysis per case: `[direct_harmonic]` with a table of ADR 0863 or 0866 or with `[nonlinear]` is refused at
  `direct_harmonic` ("one analysis per case"); `[analysis]`, `[reduction]` and `[superelements.<name>]` with it are
  refused; `run_solid_case_file` refuses it and names `run_solid_case_any` (path `direct_harmonic`).

### D3. `[radiated_sound]` (a result of `[direct_harmonic]`)

- `set` (a surface set, required), `density` (kg/m^3, plain number, required, positive), `sound_speed` (m/s, plain number,
  required, positive). Per frequency `equivalent_radiated_power(&VibratingSurface::from_response(model, set, response),
  density, sound_speed)`.
- Report (under `radiated_sound`): `set`, `area`, `note` (the library's, a radiation efficiency of one) and per frequency
  `power` (W) and `level_db`.
- Refused: without `[direct_harmonic]` (path `radiated_sound`); a surface set that does not exist (`radiated_sound.set`,
  its line, naming the set: c3e); a density or speed that is not positive and finite.

### D4. The run

`SolidSetup` gains `pub advanced: Option<AdvancedAnalysis>` (`None` without `[direct_harmonic]`); `run_advanced(setup) ->
Result<AdvancedRun, Vec<Diagnostic>>` and the new variant `CaseRun::Advanced` of `run_solid_case_any`. The other runs of a
case with only `[orthotropic_materials.<name>]` are the runs they were. The hooks in the shared functions are one line
each: the split of the tables, the schema fields, the refusals, the materials requirement, the materials of `build`, the
`advanced` field, `other_entry`, the run entry. `format` stays `rcfd-solid-report/1`.

## Checks

New tests in `crates/rcfd-api/tests/solid_case_advanced_f435.rs` and `solid_case_advanced_default_bits_f435.rs`, the case
files in `crates/rcfd-api/tests/solid_cases_si/` (`ortho_off_axis_30.toml`, `direct_harmonic_bar.toml` with
`[radiated_sound]`); the other angles and the refusal texts are made from these texts in memory and read by the same
reader. Release profile, the registered run once: `cargo test -p rcfd-api --release --test solid_case_advanced_f435 --test
solid_case_advanced_default_bits_f435 -- --nocapture --test-threads=1`. The bit measure is ADR 0438's: the largest `|a -
b| / max |b|` over every value compared, the bits compared as well. "The library" is the same model built by `rcfd-fem`
and `rcfd-post` calls in the test, with the numbers of the file.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| B1 | c1 | `ortho_off_axis_30.toml` (arithmetic 1) against `solve_static` of the library model: every displacement | 1e-12, identical | acceptance of F-435 | 0 | inf | code verification |
| B2 | c1 | `direct_harmonic_bar.toml` (arithmetic 2) against `DirectHarmonic::sweep` by library calls: `re`, `im` of every response | 1e-12, identical | acceptance | 0 | inf | code verification |
| B3 | c1 | the same file: `power` of each frequency against `equivalent_radiated_power` of the library response | 1e-12, identical | acceptance | 0 | inf | code verification |
| O1 | c2a | the off-axis block from the file text at 15, 30, 45, 60 degrees: `max abs(eps_xx/(sigma/E_x) - 1)` over the integration points | each <= 1e-10 | ADR 0452 O4 (F-409) | 1.4e-14 | 7e3 | code verification |
| O2 | c2a | the same runs: `max abs(gamma_xy/eps_xx - eta)/abs(eta)` | each <= 1e-10 | ADR 0452 O4 | 1.4e-14 | 7e3 | code verification |
| H1 | c2d | `direct_harmonic_bar.toml`: `abs(abs(X_tip)/abs(X) - 1)` at 0.5, 1.0, 1.5 omega_1 | each <= 5e-3 | ADR 0448 H1 (F-412) | 2.3e-6, 1.6e-3, 2.1e-4 | 2.4 to 2000 | solution verification |
| H2 | c2d | the same: phase error `abs(wrap(arg X_tip - arg X))/abs(arg X)` and complex error `abs(X_tip - X)/abs(X)` | each <= 5e-3 | ADR 0448 H1 | as H1 | | solution verification |
| E1 | c2h | the same file: `abs(power/(rho c S abs(omega X_tip)^2/2) - 1)` at each frequency | each <= 1e-12 | ADR 0468 E1 (F-418) | 1e-14 | 100 | code verification |
| E2 | c2h | the report's `note` names a radiation efficiency of one; `area` within 1e-12 of 0.0016 | as stated | ADR 0468 E4 | as stated | | code verification |
| R1 | c3a | `[direct_harmonic]` with `frequency`, `[orthotropic_materials.m]` with `youngs_modulus`, `[radiated_sound]` with `densty`: path and line of the key, `unknown setting` | as stated | acceptance | D1 to D3 | | code verification |
| R2 | c3b | `[orthotropic_materials.m]` without `shear_moduli`: path `orthotropic_materials.m.shear_moduli`, line of the table, `required`; `axes = "fixed"` without `axis_3`: path `orthotropic_materials.m.axis_3` | as stated | acceptance | D1 | | code verification |
| R3 | c3d | `frequencies = [7928.0, 3964.0]`: path `direct_harmonic.frequencies`, its line, `not increasing` naming index 1 | as stated | acceptance | D2 | | code verification |
| R4 | c3e | `[radiated_sound] set = "nowhere"`: path `radiated_sound.set`, its line, naming `nowhere`; `[orthotropic_materials.m] element_set = "blade"`: path `orthotropic_materials.m.element_set` naming `blade` | as stated | acceptance | D1, D3 | | code verification |
| R5 | D1 to D4 | one text each: `[direct_harmonic]` with `[harmonic]`; with `[buckling]`; with `[nonlinear]`; `[analysis]` with `[direct_harmonic]`; `[radiated_sound]` without `[direct_harmonic]`; `loss_factor = -0.1`; `poisson_ratios = [3.0, 0.3, 0.45]` refused at `poisson_ratios` naming `nu_12`; axes at 30 and 31 degrees mixed (not orthonormal) refused at `axes`; `axis_1` with `axes = "global"`; no load with `[direct_harmonic]` (path `loads`); `run_solid_case_file` of `direct_harmonic_bar.toml` naming `run_solid_case_any` | as stated | D1 to D4 | D1 to D4 | | code verification |
| D1 | c4 | every file of `tests/solid_cases/` (nine) and of `tests/solid_cases_si/` (sixteen: all but the heavy `nonlinear_block16.toml`) run into a temporary folder: FNV-1a 64 of the report without `outputs`, of the `.vtu` and of the `.csv`, against the digests of the same test at aeacc003, recorded by amendment 1 before any line of `solid_case.rs` changes (`solid_case_advanced_default_bits_f435.rs`, the API of aeacc003 only) | equal | acceptance of F-435 | equal | | unchanged default output |
| D2 | c5 | unedited existing tests pass: `rcfd-api` `si_solid_case`, `si_solid_case_default_bits`, `si_solid_case_dynamic`, `si_solid_case_dynamic_default_bits`, `sb_solid_case`, `sb_solid_case_iterative`, `sb_solid_case_tet10_floor_adr0849`, `f616_superelement_case`, `f616_superelement_case_default_bits`, `solid_case_fan_blade_f593`, `solid_case_reduction_keys_f889`, `solid_case_hyperelastic_f621`, `solid_case_hyperelastic_default_bits_f621`, `solid_case_nonlinear_f973` (its heavy test stays ignored), `solid_case_nonlinear_default_bits_f973` test `b0`, `physics_schema`, `case_hashes_w48u`, `w48v_case_hashes`, `rules_w19c`, `baseline_hashes`; `rcfd-cli` `cli`; `rcfd-mcp` `tool_list_f275`; `rcfd-runner` `--lib r1_f990` | all pass, none edited | acceptance; rule 3 | pass | | unchanged default output |
| D3 | c5 | `solid_case_nonlinear_default_bits_f973` test `s0_schemas_unchanged`: the digest of `schema()` equal (0xa82e677d48228c0a); that of `intermediate_schema()` changes, and the JSON schema of the base and of the branch differ by added keys only (compared by a script in the scratch folder) | `schema()` equal; additive only | brief; rule 3 | as stated | | unchanged default output |
| D4 | c5 | `git diff aeacc003 --stat` lists only `solid_case.rs`, `docs/solid-case-file.md`, the new tests, case files and patch, this ADR and the proposal file | as stated | brief, files owned | as stated | | unchanged default output |

D3 is expected to fail as a test (finding 4); its row is met when only the second digest differs and only by added keys.

### Negative controls

| Id | Control | Expected |
| --- | --- | --- |
| N1 | O1's measure at 30 degrees against the closed form at 31 degrees (`c`, `s` of 31) | above 1e-6 |
| N2 | `direct_harmonic_bar.toml` with `loss_factor = 0` (in memory) at 0.5 omega_1 against the lossy closed form, complex error (arithmetic 4) | above 5e-3 |

### Mutations (rule 16)

Run on a scratch copy (`git archive` of the branch in the scratch folder), each once; MU1 also committed as
`crates/rcfd-api/tests/solid_case_advanced_f435.mutation.patch` with
`# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test solid_case_advanced_f435 r3`.

| Id | Mutation (in `solid_case.rs`) | Expected to be caught by |
| --- | --- | --- |
| MU1 | the "not increasing" test of `direct_harmonic.frequencies` removed | R3 |
| MU2 | the loss factor ignored (0) | B2, H1 |
| MU3 | `nu12` and `nu23` exchanged when the material is built | O1, O2 |
| MU4 | the velocity of the surface taken with `omega = 1` | B3, E1 |
| MU5 | the "required" test of the orthotropic constants removed | R2 |
| MU6 | the missing-set test of `radiated_sound.set` removed | R4 |
| MU7 | the material axes ignored (identity) | B1, O1 |

## Size

Size (agent): partial; 1; 0; 3; 230000

## Decision rule

- **done for part 1**: B1 to B3, O1, O2, H1, H2, E1, E2, R1 to R5, D1, D2, D4 met on the single run and D3 additive only, N1
  and N2 as expected, every mutation caught, no amendment after a run except amendment 1 (the base digests of D1, before
  the code).
- **partial for part 1**: any of them missed (kept as a `*_known_miss` record with the limit intact), a mutation not
  caught, a check met only after an amendment made after its run.
- **F-435** is done only when every analysis and refusal of its acceptance reads and runs as registered (the brief's
  rule); with part 2 open, this registration proposes **partial** for F-435 in either case.

## What is not covered

Part 2 (above). Cylindrical and per-element material axes, tables against temperature (`Material::tabulated`) and the
orthotropic expansion under a temperature load (the file has no temperature field); the direct harmonic's dashpots, base
motion, modulus tables against frequency, pre-stress, the supernodal factor and stresses (F-412's gap: the stress of the
loss part); the Rayleigh integral, the far field and spectra of the radiated sound (F-418's gap: radiation reactance and
curved radiators are not in the library); `[radiated_sound]` after the modal `[harmonic]` of ADR 0866. The CLI
subcommand and MCP tools are F-405's.

## Open questions for the maintainer

1. **Part 2 of F-435.** Options: (a) a second registration under F-435 (rule 13) for the viscoelastic and creep materials
   with a time-stepping analysis of the file, fatigue with its mean and alternating cases, the Coriolis option of
   `[rotating]` and random vibration; (b) new items for them; (c) leave them library-only. Recommendation: (a): they are
   F-435's acceptance clauses c2b, c2c, c2e to c2g and c3c. Not taken here (rule 6: scope).
2. **The digest of `intermediate_schema()` in F-973's S0.** Options: (a) the lead re-records it as an additive schema edit
   (keys added only, `schema()` unchanged), as at the merge of ADR 0866; (b) a third schema for the tables of F-435.
   Recommendation: (a), the placement the brief and ADR 0863 answer 2 give. Not taken here (rule 6: a recorded digest).
3. **The partial library items.** The checks of this part use only what the library met: F-412's bar with a loss factor
   (its gap is the stress of the modal response, not used here) and F-418's ERP of a piston at its 1e-12 limit (its gap is
   the one-ulp probe at k a = 10, not a check of this part). F-415's gap (zero-speed frequencies against F-396) does not
   block the plane oscillator's split of part 2, which the library met (1.4e-15). Options: (a) register part 2's checks on
   what the library met; (b) wait for F-554 and F-555. Recommendation: (a). Not taken here (it is part 2's scope).

## Amendment 1 (2026-11-29): the base digests of D1, before any line of `solid_case.rs`

Written after the base run that D1 names and before any line of `solid_case.rs` changed; no other check of this
registration has run. `crates/rcfd-api/tests/solid_case_advanced_default_bits_f435.rs` (the API of aeacc003 only) was
run once at d03936e2, the registration commit, whose `crates/` equal aeacc003's (`cargo test -p rcfd-api --release --test
solid_case_advanced_default_bits_f435 -- --nocapture`, log `base_d1.log` in the scratch folder); it failed, as it had to,
against the zero constants it then held. Its 25 rows of digests are now the constants of that file; the fifteen files that
ADR 0866 amendment 1 recorded have the same digests there. D1 on the branch compares with these.

The test file and the two case files of the checks were drafted in the working tree while `docs_site` checked this
ADR's links, before the registration was committed; nothing of `solid_case.rs` was written before that commit.

## Amendment 2 (2026-11-29): a defective set-up of R5, after the registered run

Written after the registered run (at 09863887, log `run1.log`), in which every check was met except one row of R5: the
text with `poisson_ratios = [3.0, 0.3, 0.45]` was accepted, no diagnostic, where R5 expected a refusal at
`orthotropic_materials.fibre.poisson_ratios` naming `nu_12`. **Diagnosis: the set-up, not the code.** With the moduli of
arithmetic 1 these constants are positive definite: the minor test of ADR 0452 F2 refuses `nu12^2 >= E1/E2 = 14`, and
`3^2 = 9` passes it; the determinant `1 - nu12 nu21 - nu13 nu31 - nu23 nu32 - 2 nu21 nu32 nu13` with `nu21 = 3 E2/E1 =
0.2143`, `nu31 = 0.02143`, `nu32 = 0.45` is `1 - 0.6429 - 0.0064 - 0.2025 - 0.0579 = 0.090`, positive. The registration
took the value without this arithmetic. The library and the reader did what they should.

Correction, by rule 2: the test of the run is kept, unchanged in its checks, as the ignored record
`r1_r2_r4_r5_refusals_known_miss`; a new test `r5_not_positive_definite_after_amendment_2` makes the same refusal with
`poisson_ratios = [4.0, 0.3, 0.45]`: `4^2 = 16 >= 14`, so the first minor fails and the library names `nu_12`. Expected:
a diagnostic at `orthotropic_materials.fibre.poisson_ratios`, the line of that key, its message naming `nu_12`. It runs
once, after this amendment is committed. By the decision rule, a check met only after an amendment made after its run
makes part 1 **partial**.

## Amendment 3 (2026-11-29): the other refusal rows as an active test

Written after the mutation runs and before the run of the test it adds. Amendment 2 kept the refusal test of the
registered run as an ignored record and made only its defective row a new test, so the rows R1, R2, R4 and the other R5
rows, all met in the registered run, were left in an ignored test: the per-merge runs would not see them, and the
mutation runs (which run the default tests of the file) did not. A new test `r1_r2_r4_r5_refusals_after_amendment_3`
holds those rows unchanged, without the defective one (whose corrected form is amendment 2's test). It runs once after
this amendment is committed; the mutations are not run again (MU5 and MU6 stay as their single runs gave them, in
addendum 1).

## Addendum 1: results (2026-11-29)

The registered run was made once, at 09863887 (`cargo test -p rcfd-api --release --test solid_case_advanced_f435 --test
solid_case_advanced_default_bits_f435 -- --nocapture --test-threads=1`, log `run1.log` in the scratch folder): 5 tests, 4
passed, 1 failed on one row of R5 (amendment 2). The corrected row ran once at 16c05992 (log `run2.log`), the active copy
of the other refusal rows once at 872aa12b (amendment 3, log `run3.log`, passed).

| Id | Measured | Limit | Met |
| --- | --- | --- | --- |
| B1 | 24 displacements, 0 (bit-identical) | 1e-12 | yes |
| B2 | `re` and `im` of 972 equations at 3 frequencies, 0 (bit-identical) | 1e-12 | yes |
| B3 | power at 3 frequencies, 0 (bit-identical) | 1e-12 | yes |
| O1 | 15, 30, 45, 60 degrees: 2.2e-15, 8.9e-16, 1.2e-15, 3.3e-16 | 1e-10 | yes |
| O2 | 3.4e-15, 1.1e-15, 2.4e-15, 2.6e-15 | 1e-10 | yes |
| H1 | 0.5, 1.0, 1.5 omega_1: 2.29e-6, 3.88e-5, 2.06e-4 | 5e-3 | yes |
| H2 | phase 4.2e-6, 1.03e-3, 1.9e-6; complex 2.29e-6, 1.61e-3, 2.06e-4 | 5e-3 | yes |
| E1 | 5.9e-15, 5.8e-15, 7.3e-15 | 1e-12 | yes |
| E2 | the note names a radiation efficiency of one; area 5.8e-15 from 0.0016 | as stated | yes |
| R1 | `direct_harmonic.frequency` line 29, `orthotropic_materials.fibre.youngs_modulus` line 25, `radiated_sound.densty` line 32, `unknown setting` | as stated | yes |
| R2 | `shear_moduli` and `axis_3` at the table's line 20, `required` | as stated | yes |
| R3 | `direct_harmonic.frequencies` line 27, `not increasing: index 1 is 3964 after 7928` | as stated | yes |
| R4 | `radiated_sound.set` line 31 naming `nowhere`; `orthotropic_materials.fibre.element_set` line 21 naming `blade` | as stated | yes |
| R5 | ten of eleven rows met in the registered run; **the row "not positive definite" missed**: `[3.0, 0.3, 0.45]` was accepted (a defective set-up, amendment 2); its corrected row `[4.0, 0.3, 0.45]` met after amendment 2 (`poisson_ratios` line 22, `nu_12`) | as stated | no (met after an amendment made after the run) |
| D1 | 25 of 25 files: report, `.vtu` and CSV digests equal to amendment 1's | equal | yes |
| D2 | every named `rcfd-api` test passed in one run (exit 0), none edited, `baseline_hashes` among them; `rcfd-cli` `cli` 8 passed; `rcfd-mcp` `tool_list_f275` 8 passed; `rcfd-runner` `r1_f990` 1 passed; `solid_case_nonlinear_default_bits_f973` `b0` 30 of 30 digests equal | all pass | yes |
| D3 | `s0_schemas_unchanged` failed as expected: `schema()` 0xa82e677d48228c0a (equal); `intermediate_schema()` 0x08e796042a4f1c5c against 0x4dcf25b788118302. The branch's JSON schema with the keys of this ADR removed (`/properties/direct_harmonic`, `/properties/orthotropic_materials`, `/properties/radiated_sound` and one name of `/required`) has the base digest 0x4dcf25b788118302 exactly (`schema_diff.log`): keys added only | additive only | yes |
| D4 | `git diff aeacc003 --stat`: `solid_case.rs`, `docs/solid-case-file.md`, the two tests, the two case files, the patch, this ADR (and, after this addendum, the proposal file) | as stated | yes |

Negative controls: N1 4.47e-2 (above 1e-6); N2 2.571e-2 (above 5e-3; arithmetic 4 gave 2.57e-2); each as expected.

Mutations, each run once on a `git archive` copy of 16c05992 (logs `MU1.log` to `MU7.log`; the script ran the default
tests of `solid_case_advanced_f435`):

| Id | Caught by |
| --- | --- |
| MU1 the order test of the frequencies removed | R3 |
| MU2 the loss factor ignored | B2, B3, H1, H2 |
| MU3 `nu12` and `nu23` exchanged | B1, O1, O2 (and amendment 2's row, which then names `nu_23`) |
| MU4 the velocity with `omega = 1` | B3, E1 |
| MU5 the "required" test of the constants removed | **not caught**: its registered catcher R2 was by then in the ignored record of amendment 2, which the run did not run |
| MU6 the missing-set test of `radiated_sound.set` removed | **not caught**: R4, likewise |
| MU7 the material axes ignored | B1, O1, O2 |

MU1 is committed as `crates/rcfd-api/tests/solid_case_advanced_f435.mutation.patch`; all 121 mutation patches apply
(`git apply --check`). Since amendment 3 the rows R2 and R4 are in an active test again; the mutations were not run again.

Also run: `cargo test -p rcfd-api --release --lib` 160 passed, 4 ignored; `cargo clippy -p rcfd-api --all-targets -- -D
warnings` clean; `cargo fmt -p rcfd-api --check` stops on os error 206, so `rustfmt --edition 2021 --check` was run on the
three changed Rust files: clean; `cargo test -p rcfd-cli --release --test docs_site` 2 passed. Not run: the whole
workspace and the whole crates' integration suites (rule 7); nothing heavy; `nonlinear_block16.toml` is outside D1
(heavy).

Changed lines of the shared file `crates/rcfd-api/src/solid_case.rs` at the head, against aeacc003: the module text
34-37; imports 50, 54, 74; `SolidSetup.advanced` 531-532; `CaseRun::Advanced` 617-618; the errors hook 759; the
materials requirement 881; the materials hook 1306; the set hook 1334; the setup 1532; `other_entry` 1594-1596; the run
entry 2030-2032; the schema 2128; the split 2142; the new section 4163-4697.

Deviations: R5's defective row and amendments 2 and 3 (above); MU5 and MU6 not caught; the default-bits test and the case
files drafted before the registration commit (amendment 1); `solid_case_advanced_default_bits_f435.rs` reformatted by
rustfmt after amendment 1 (line width only, constants unchanged).

Size (agent): partial; 1; 0; 4; about 200000

Decision by the registered rule: **partial for part 1** (one row of R5 met only after an amendment made after its run,
and two mutations not caught); every other check met on the single run. **F-435: partial** (part 2 open).

## Open questions for the maintainer (after the run)

4. **MU5 and MU6.** Options: (a) take them as not caught and leave part 1 partial; (b) run the two mutations once
   against amendment 3's active test in part 2's registration. Recommendation: (b), one run each. Not taken here (rule 6:
   it decides a status).

## For the lead: roadmap entries

> F-435 status partial.

> ADR 0869, 2026-11-29, partial: part 1 of the solid case file's advanced tier: [orthotropic_materials.<name>] (fixed axes), [direct_harmonic] with a loss factor and Rayleigh damping, and [radiated_sound] (equivalent radiated power), in intermediate_schema(); each bit-identical to the library run; from files the off-axis block within 3.4e-15 (1e-10), the loss-factor bar within 1.6e-3 (5e-3), the piston's ERP within 7.3e-15 (1e-12); 25 existing case files bit-identical; one refusal set-up corrected after the run; 5 of 7 mutations caught.

> Gap: part 1 (ADR 0869) reads and runs orthotropic materials with fixed axes, the direct harmonic solve with a loss factor and the radiated power; one refusal row was met only after an amendment and two mutations (MU5, MU6) were not run against an active test. Missing: the viscoelastic and creep materials (a time-stepping analysis of the file), fatigue with mean and alternating cases, the Coriolis option of [rotating] and random vibration from spectra (part 2).

The same entries are in `docs/roadmap/proposals/0869-F-435.json`. If question 2 is answered (a), the lead re-records
F-973's S0 digest of `intermediate_schema()` as 0x08e796042a4f1c5c (an additive schema edit: keys added only).

## Answers of the maintainer (2026-11-29), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

1. Q1: option (a). Part 2 (viscoelastic and creep materials, fatigue, the Coriolis option, random vibration) is a further
   registration under F-435, ADR 0872.
2. Q2: option (a). The lead re-records F-973's S0 digest of `intermediate_schema()` as `0x08e796042a4f1c5c` in the merge.
3. Q3: part 2 registers its checks on what the partial library items F-412, F-415 and F-418 met.
4. Q4: option (b). Part 2 runs MU5 and MU6 of this ADR once each against an active test.

Merged at 5de83722 and pushed at e02b7ae0. F-435 is partial until part 2.
