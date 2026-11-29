# ADR 0872: F-435 registration, part 2: viscoelastic and creep materials in time, fatigue with mean and alternating cases, the Coriolis option and random vibration in the solid case file

Status: **REGISTERED 2026-11-29, written before any code of F-435 part 2 and before any run of its checks.** Before this
text no library or test code of this part was written and nothing of it was compiled or run: the files under "What was
read" were read and the arithmetic below was taken from closed forms and from numbers recorded in earlier ADRs. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f435-solid-case-viscoelastic-creep-fatigue-random.md`
([the brief](briefs/f435-solid-case-viscoelastic-creep-fatigue-random.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f435-solid-case-viscoelastic-creep-fatigue-random`, at the
brief's commit dc2d87bd (equal to origin/main when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f435-solid-case-viscoelastic-creep-fatigue-random-scratch`. It is the further registration
under F-435 (rule 13) that [ADR 0869](0869-f435-registration-solid-case-orthotropic-direct-harmonic-sound.md) named, by
the answer to its question 1 (a); stub [ADR 0338](0338-solid-case-file-advanced-analyses.md); the file it extends:
[docs/solid-case-file.md](../solid-case-file.md).

## The item

The acceptance of F-435 (read from `docs/roadmap.json` by a script), unchanged, in ADR 0869's numbering: (c1) each new
analysis from a file has the bits of the same model run by library calls, limit 1e-12, expected identical; (c2) one
closed-form check of each library package from files; this part covers (c2b) the relaxation curve (ADR 0313), (c2c) the
rotating creeping bar (ADR 0314), (c2e) the cantilever life (ADR 0316), (c2f) the plane oscillator's split (ADR 0318),
(c2g) the single-mode mean square (ADR 0320); (c3) refused with the key and the line: (c3a) an unknown key, (c3b) a
material that lacks a required constant, (c3c) a fatigue request without a mean or an alternating case, (c3d) a table that
is not increasing, (c3e) an analysis that names a missing set; (c4) every solid case file of the tests of the earlier
tiers gives the same report and the same `.vtu` bytes; (c5) no flow case key, CLI help, MCP tool list, hash table or golden
changes. Part 1 (ADR 0869) met c2a, c2d, c2h. With this part every clause of the acceptance has a registered check.

The answers of ADR 0869 (2026-11-29) that bind this part: Q3, the checks are registered on what the partial library items
met (F-415's gap, the zero-speed frequencies of the ring and the beam against F-396, does not touch the plane oscillator,
which met its limit); Q4 (b), ADR 0869's MU5 and MU6 run once each here against its active test
`r1_r2_r4_r5_refusals_after_amendment_3`.

## What was read

AGENTS.md, the rules (version 6) and the brief in full; ADR 0869 in full; ADR 0338 in full; `docs/solid-case-file.md` in
full; the roadmap entries of F-405, F-410, F-411, F-413, F-415, F-417 and F-435 (by a script: acceptance, gap); the check
tables and results of ADR 0485 (R1, arithmetic 6), ADR 0489 (B1, D7), ADR 0449 (F1 to F5), ADR 0472 (P3) and ADR 0477
(S1, M1, M2), located by search. Code: `crates/rcfd-api/src/solid_case.rs` (`parse_toml_in`, `semantic_errors`, `build`
around the materials and the loads, `other_entry`, `run_solid_case_any`, `intermediate_schema`, `split_intermediate`,
`intermediate_analysis`, `run_intermediate`, `mapped`, `remapped`, and ADR 0869's section in full); `rcfd-fem`:
`model.rs` (`Material::viscoelastic`, `Material::creep`), `material.rs` (`PronyTerm::new`), `nonlinear.rs`
(`TimeSteppingOptions`, `TimeStep`, `TimeHistory`, `solve_in_time`), `fatigue.rs` (`SnCurve`, `MeanStress`,
`MeanStressCorrection`, `Equivalent`, `FatigueSpec`, `PointFatigue`, `FatigueField`), `rotating.rs` (`RotatingOptions`),
`gyro.rs` (`SplitMode`, `SplitModes`, `SplitCampbell`, `split_modes`), `random.rs` (`Spectrum`, `Moments`,
`RandomResponse`, `RandomStress`, `RandomSolver::response`), `recover.rs` (`nodal_average`); the library tests
`sa_visco.rs` (`cube`, `three`, `relaxation`, `stresses`, `exx`, `tight`, `r1_r1m_r2_relaxation`), `sa_creep.rs`
(`b1_rotating_radial_bar`), `sa_fatigue.rs` (`cantilever`, `nodal`, `f1_to_f5_cantilever`), `sa_gyro.rs` (the
constants, `cube`, `translation_share`, `g_z1_b1_p3_p4_n4_t1_x1_cube`), `sa_random.rs` (the constants, `bar`, `tip`,
`opts`, `m1_to_m3_bar_model_path`); `crates/rcfd-api/tests/solid_case_advanced_default_bits_f435.rs` (its 25 rows) and
the S0 constant of `solid_case_nonlinear_default_bits_f973.rs` (`[0xa82e677d48228c0a, 0x08e796042a4f1c5c]`).

Findings that shape the design:

1. The viscoelastic and creep materials run only on the quasi-static time-stepping driver
   `nonlinear::solve_in_time` (ADR 0489 D5); the linear paths refuse them (`NotYetSupported`). The file therefore gains an
   analysis of its own, `[time_stepping]`, and the two materials are tables of their own (the material keys of
   `[materials.<name>]` are in the golden `schema()`), refused without `[time_stepping]`.
2. `[rotating]` builds `RotatingOptions` and runs `RotatingPart::campbell`, which never includes the Coriolis matrix
   (`rotating.rs`, field `coriolis`). The option is a new key `rotating.coriolis` (default `false`: the run of ADR 0863,
   unchanged); with `true` the case is run by this part's runner, which takes the options of ADR 0863's reader and sets
   `coriolis(true)`, and calls `split_modes` at each speed and `split_campbell` for the table.
3. A fatigue request needs two load cases of one model: the mean (static) and the alternating (harmonic). `build` keeps
   the model without loads and the loads by name when a reduction asks for load patterns (ADR 0797 D2); a one-line hook
   keeps them also for `[fatigue]`, from which the two models are made.
4. F-973's S0 pins the digest of `intermediate_schema()` (now 0x08e796042a4f1c5c after ADR 0869). The new tables and the
   key `rotating.coriolis` change it by added keys only: rule 3's additive class, left to the lead with the diff and the
   new constant (brief).

## Arithmetic before this registration

All numbers printed by a Python script of these formulas (17 digits), the expressions in the order of the library tests.

1. **Relaxation cube** (ADR 0485 R1, reused): the unit cube of one Hex8, symmetry planes `xmin` x, `ymin` y, `zmin` z, the
   strain step `u_x = 1e-3` on `xmax` (a constraint with that value, constant in time), `E_0 = 2e9`, `nu = 0.35`, `rho =
   1200`, three branches with equal shear and bulk weights `w = (0.3, 0.2, 0.1)`, `tau = (0.01, 0.1, 1.0) s`; `[time_stepping]`
   `time_step = 0.02`, `steps = 100`, `residual_tolerance = 1e-13`, `energy_tolerance = 1.0` (ADR 0485 arithmetic 6: at
   constant strain the energy criterion is not met by rounding-size corrections). Closed form `E(t) = E_inf + sum E_0 w_i
   exp(-t/tau_i)`, measure at every step end and integration point `|S_xx - E_xx E(t)|/(E_0 E_xx)` in the driver's own
   measures, `E_xx = a + a^2/2`. Library 4.65e-16 (limit 1e-10). The file's times are `k dt`, `k = 1..100`, as the library's.
2. **Rotating creeping bar** (ADR 0489 B1, reused): `hex_box([0, 0, 0], [0.05, 5e-4, 5e-4], [10, 1, 1])` upgraded to
   Hex20; in the file `[mesh_map] kind = "rotate_z"`, `angle = 0.0`, `hex20 = true` (cos 0 = 1 and sin 0 = 0 make the map
   the identity in floating point); `E = 2e9`, `nu = 0.3`, `rho = 1200`; `s_root = rho Omega^2 L^2/2 = 93750 Pa` at `Omega
   = 250 rad/s`, `A = 1/(E s_root^2) = 5.688888888888889e-20`, `n = 3`, `m = 0`; symmetry planes as above; the centrifugal
   load about z through the origin at 250 rad/s; 50 steps of 0.1 s, no creep-increment limit. The tip node `(L, 0, 0)`:
   rate `(u_x(5 s) - u_x(4 s))/1 s` against `A (rho Omega^2/2)^3 (16/35) L^7 = 1.0714285714285718e-6` m/s. Library 9.60e-4
   (limit 5e-3).
3. **Cantilever life** (ADR 0449 F1 to F3, reused): `hex_box([0, 0, 0], [0.5, 0.05, 0.05], [20, 2, 4])` upgraded to Hex20
   (the same map), `E = 2e11`, `nu = 0`, `rho = 7850`; root `xmin` in x, the root neutral line (`x = 0`, `z = h/2`, by a
   box of half-width 1e-9) in z, its node at `y = 0` in y. Mean case: traction `(0, 0, -1666666.6666666665)` Pa on `xmax`
   (`P_s = 100e6 b h^2/(6 L)` over `b h`); alternating case: `(0, 0, -2499999.9999999995)` Pa (`P_a = 150e6 b h^2/(6 L)`).
   `w_1 = 1.875104^2 sqrt(E I/(rho b h L^4)) = 1024.637538576113` rad/s; the file's `frequency = 10.24637538576113`
   (`0.01 w_1`). Basquin `sigma_f = 900e6`, `b = -0.09`, Goodman with `sigma_u = 600e6`, von Mises. `sigma_a = 6 P_a L/(b
   h^2)`, `sigma_m = 6 P_s L/(b h^2)` (1.5e8 and 1e8 up to rounding), hand life `N = (sigma_a/(1 - sigma_m/sigma_u)/sigma_f)^(1/b)/2
   = 2.9194657580576275e7`. Library: ratio 0.952655 in the window `[0.767541, 1.308433]` (ADR 0449 F2, the factor a 2 percent
   stress error allows), amplitude and mean within 2 percent (F3), the node of largest damage on the root surface (F1).
4. **Plane oscillator** (ADR 0472 P3, reused): the cube `hex_box([-0.05; 3], [0.1; 3], [1, 1, 1])`, `E = 2e11`, `nu =
   0.3`, `rho = 7850`, `all` held in z, springs to ground on `all` in x and y of `k_n = rho H^3 w_0^2/8 =
   981250.0000000001` N/m per node (`w_0 = 1000 rad/s`); `[rotating]` about z through the origin, `speeds = [100, 300,
   500, 700, 900, 1200, 1500]` (0.1 to 1.5 `w_0`), `modes = 3`, `coriolis = true`. At each speed the two modes of largest
   translation share (each share `>= 1 - 1e-8`, the projection on `span{1_x, 1_y}` in the `M` norm) against `|w_0 -
   Omega|` and `w_0 + Omega`: `max |omega/omega_PM - 1|`. Library 2.7e-12 (limit 1e-3).
5. **Single-mode mean square** (ADR 0477 M1, reused): the bar `hex_box([0, 0, 0], [1, 0.1, 0.1], [40, 1, 1])`, `E = 2e11`,
   `nu = 0`, `rho = 7850`, `all` in y, z, `xmin` in x; tip pattern `0.25 N` in x at each node of `xmax`; one mode
   (`tolerance = 1e-12`, `residual_test = "backward"`, `threads = 1`), `damping_ratio = 0.02`, no static correction; the
   flat force spectrum `G = 1` on `[0, 12619.67]` Hz (the library's `f_1 = 1261.967` Hz times 10, ADR 0477 addendum).
   Closed form `m_0 = G f_1 (phi_L p)^2 I_0(r_max)/lambda_1^2` with `p = phi_1^T F` and `r_max = 12619.67/f_1` of the run;
   `I_0(r) = int_0^r dr'/((1 - r'^2)^2 + (2 zeta r')^2)` by the composite Simpson rule of 2,000,000 intervals, its set-up
   check `|I_0(10)/39.26957079652609 - 1| <= 1e-10` (ADR 0477 arithmetic 5). Since `dI_0/dr = 1e-4` at `r = 10` and `|r_max
   - 10| < 1e-3`, `I_0(r_max)` and `I_0(10)` differ by under 3e-9 relative. Also the textbook form `(pi/2) f_1 Q G (phi_L
   p)^2/lambda_1^2`, `Q = 1/(2 zeta)`, limit 5e-3 (ADR 0477 S1, truncation 8.6e-6). Library M1 1.1e-7 (limit 1e-5).
   Base acceleration (ADR 0477 M2, reused): the same bar without the tip load, `excitation = "base"`, `direction = [1, 0,
   0]`, `quantity = "acceleration"`: `m_0/(G f_1)` against `10 (1 - a)^2 + a (2 - a) I_0 + (4 zeta^2 a (2 - a) - 2 a (1 -
   a)) I_2` with `a = phi_L Gamma` (the library's `participation`) and `I_2 = 39.16923599186199` (ADR 0477), limit 1e-5;
   here `I_0` and `I_2` are those of `r = 10` and the spectrum ends at `r_max`, a difference under 3e-9 relative as above.
6. **Negative controls** (expected sizes): N1 the relaxation measure against the elastic stress `E_xx E_0` at `t = 2 s`:
   `E(2)/E_0 = 0.4 + 0.1 e^-2 + ... = 0.4135`, error 0.59; N2 the oscillator without the option (`coriolis = false`, in
   memory): the two translation modes at `sqrt(w_0^2 - Omega^2)` (spin softening) against `w_0 +- Omega`, error about
   `Omega/w_0` (0.1 at the first speed); N3 the file's cantilever life over the hand life without the mean correction:
   `0.95 (1.2)^(1/-0.09) = 0.13`, outside the window; N4 the random `m_0` against the closed form with `2 zeta`: about a
   factor 2.

## Design

### D1. `[viscoelastic_materials.<name>]` and `[creep_materials.<name>]` (model data, in `intermediate_schema()`)

- Both: `element_set` (default `all`), `youngs_modulus`, `poisson_ratio` (pressures and a number, both required),
  `density` (default 0), `expansion` (default 0); the elastic base is `Material::isotropic_elastic` of these.
- Viscoelastic: `shear_weights`, `bulk_weights` (numbers, required), `relaxation_times` (seconds, plain numbers,
  required), lists of one length, the terms `PronyTerm::new(shear_i, bulk_i, tau_i)`; `Material::viscoelastic(base, terms,
  None)`.
- Creep: `coefficient` (`A`, required), `stress_exponent` (`n`, required), `time_exponent` (`m`, default 0);
  `Material::creep(base, A, n, m)`.
- Added after the orthotropic materials, viscoelastic then creep, each in name order (a one-line hook in `build`).
- Refused with the key and the line: a missing constant (`<table>.<name>.<key>`, "required", c3b); lists of unequal
  length (at `relaxation_times`); a refusal of the library at the key it names (`PronyTerm`, `Material::creep`) or at the
  table; an element set that does not exist (`.element_set`, c3e); either table without `[time_stepping]` (at the table:
  "runs only on [time_stepping]").

### D2. `[time_stepping]` (an analysis)

- `time_step` (s, plain number, required, positive), `steps` (required, at least 1), `max_creep_increment` (default 0 = no
  limit, else positive), `max_halvings` (5), `max_iterations` (20), `residual_tolerance` (1e-10), `energy_tolerance`
  (1e-10).
- Run: `solve_in_time(model, &[], &times, &TimeSteppingOptions::new(limit).newton(newton).max_halvings(h))` with `times[k-1]
  = k * time_step`, `newton = NewtonOptions::new(1)` with the three Newton keys. The case's loads are dead loads and its
  constraint values prescribed displacements, constant in time.
- Report: `analysis` = `time_stepping`, `unknowns`, `steps` (per step end: `time`, `halvings`, `substeps`, `iterations`,
  `max_creep_increment`, the largest displacement and its node). `.vtu`: `displacement` of the last step end.

### D3. `[fatigue]` (an analysis)

- `mean_loads`, `alternating_loads` (names of `[loads.<name>]`, each list required and not empty, c3c, no name in both),
  `frequency` (rad/s of the alternating case, required, positive), `fatigue_strength` and `fatigue_exponent` (Basquin
  `sigma_f`, `b`; both required), `endurance` (optional pressure), `mean_stress` = `none` / `goodman` / `gerber` /
  `soderberg` (default `goodman`) with `ultimate_strength` (goodman, gerber) or `yield_strength` (soderberg), required
  where it applies; `equivalent` = `von_mises` (default) / `max_principal`; `design_life` (optional).
- Run: the mean model (the model without loads, plus the mean loads in name order) by `solve_static` and
  `IntegrationPointField::from_result`; the alternating model (plus the alternating loads) by `DirectHarmonic::new(model,
  DirectHarmonicOptions::new())`, `response(HarmonicLoad::from_model, frequency)` and `stress`; both nodal by
  `nodal_average(.., None)`; `FatigueField::harmonic(spec, Some(mean), re, im, frequency/(2 pi))`.
- Report: `analysis` = `fatigue`, `frequency_hz`, `largest_damage` (node, position, `amplitude`, `mean`,
  `equivalent_amplitude`, `life`, `damage_per_cycle`, `damage_rate`, `safety_factor`). `.vtu`: `mean_displacement`,
  `re_1`, `im_1`.
- Refused: a missing name (`fatigue.mean_loads` naming it, c3e); the keys of another curve or correction.

### D4. `rotating.coriolis` (the Coriolis option of ADR 0863's `[rotating]`)

- `coriolis` (default `false`). With `true`: ADR 0863's options with `coriolis(true)`; per speed `split_modes(speed)`,
  and `split_campbell(speeds).to_csv()` written to `rotating.table`. Report: `analysis` = `rotating_split`, `axis`,
  `origin`, per speed `speed`, `basis`, `stability`, `loss` and per mode `frequency` (Hz), `omega`, `growth`, `whirl`.

### D5. `[random_vibration]` (an analysis)

- `modes` (default 6), `tolerance` (1e-10), `residual_test` (`relative`), `threads` (0), `damping_ratio` (required,
  positive), `static_correction` (`false`); `excitation` = `force` (the load vector of the case's loads,
  `nodal_load_vector`; at least one load) or `base` (`direction`, 3 numbers, required there; loads refused);
  `spectrum_frequencies` (Hz, required, at least 2, at least 0, strictly increasing: c3d), `spectrum_values` (one per
  frequency, at least 0), `interpolation` = `linear` (default) / `log_log`; `set` (a node set, required, c3e),
  `components` (default x, y, z), `quantity` = `displacement` (default) / `velocity` / `acceleration`, `refinement` (1),
  `stress` (`false`).
- Run: `modal_analysis` with the modal keys, `ModalBasis::from_result`, `RandomSolver::new(model, basis,
  HarmonicOptions::new(ModalDamping::Ratio(zeta)).static_correction(..).threads(..))`, `response(model, excitation,
  RandomRequest::new(equations).quantity(..).refinement(..).stress(..))`; `equations` per node of `set`, per component, in
  order (a prescribed component is refused at `components`).
- Report: `analysis` = `random_vibration`, the basis `frequencies`, per output `node`, `component`, `m0`, `rms`,
  `zero_crossing_rate`; with `stress` the largest RMS von Mises and its point. No `.vtu`.

### D6. The run and the hooks

`SolidSetup` gains `pub time_random: Option<Part2Analysis>` (`None` without the tables of this part); `run_part2(setup) ->
Result<Part2Run, Vec<Diagnostic>>` and the variant `CaseRun::Part2` of `run_solid_case_any`, entered before ADR 0869's.
One analysis per case: `[time_stepping]`, `[fatigue]`, `[random_vibration]` and `[rotating] coriolis = true` each refuse
the others and the analysis tables of ADR 0863, 0866, 0867 and 0869, `[analysis]`, `[reduction]` and
`[superelements.<name>]`, at the table ("one analysis per case"). `run_solid_case_file` refuses them naming
`run_solid_case_any`. Hooks, one line each: the split of the tables, the schema fields, the `coriolis` field of
`[rotating]`, the refusals, the materials requirement, the materials of `build`, the model without loads, the sets, the
setup field, `other_entry`, the run entry. `format` stays `rcfd-solid-report/1`.

## Checks

New tests in `crates/rcfd-api/tests/solid_case_part2_f435.rs` and `solid_case_part2_default_bits_f435.rs`; the case files
in `crates/rcfd-api/tests/solid_cases_si/`: `visco_relaxation_cube.toml`, `creep_rotating_bar.toml`,
`fatigue_cantilever.toml`, `coriolis_block.toml`, `random_bar_force.toml` (arithmetic 1 to 5); the base-excitation case,
the negative controls and the refusal texts are made from these texts in memory and read by the same reader. Release
profile, the registered run once: `cargo test -p rcfd-api --release --test solid_case_part2_f435 --test
solid_case_part2_default_bits_f435 -- --nocapture --test-threads=1`. The bit measure is ADR 0438's: the largest `|a - b| /
max |b|` over every value compared, the bits compared as well. "The library" is the same model built by `rcfd-fem` calls in
the test with the numbers of the file.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| BV | c1 | `visco_relaxation_cube.toml` against `solve_in_time` of the library model: `u` and the state values of every step end | 1e-12, identical | acceptance of F-435 | 0 | inf | code verification |
| BC | c1 | `creep_rotating_bar.toml` likewise | 1e-12, identical | acceptance | 0 | inf | code verification |
| BF | c1 | `fatigue_cantilever.toml`: amplitude, mean, life of every node against the library's `FatigueField` | 1e-12, identical | acceptance | 0 | inf | code verification |
| BG | c1 | `coriolis_block.toml`: `omega` and the shapes of every split mode at every speed against `split_modes` of the library part, and the CSV text against `split_campbell(..).to_csv()` | 1e-12, identical | acceptance | 0 | inf | code verification |
| BR | c1 | `random_bar_force.toml` and the base text: `m0`, `m1`, `m2`, `m4` of every output against `RandomSolver::response` | 1e-12, identical | acceptance | 0 | inf | code verification |
| V1 | c2b | arithmetic 1: `max abs(S_xx - E_xx E(t))/(E_0 E_xx)` over 101 step ends and 8 points | <= 1e-10 | ADR 0485 R1 (F-410) | 4.7e-16 | 2e5 | code verification |
| C1 | c2c | arithmetic 2: `abs(rate/(A (rho Omega^2/2)^3 (16/35) L^7) - 1)` | <= 5e-3 | ADR 0489 B1 (F-411) | 9.6e-4 | 5.2 | solution verification |
| F1 | c2e | arithmetic 3: the node of largest damage has `x = 0` and `z = h` (within 1e-12) | as stated | ADR 0449 F1 (F-413) | as stated | | solution verification |
| F2 | c2e | the life there over the hand life | in [0.767541, 1.308433] | ADR 0449 F2 | 0.952655 | | solution verification |
| F3 | c2e | amplitude against `6 P_a L/(b h^2)` and mean against `6 P_s L/(b h^2)`, relative | each <= 0.02 | ADR 0449 F3 | as the library | | solution verification |
| P3 | c2f | arithmetic 4: `max abs(omega/omega_PM - 1)` over the seven speeds, the pair by translation share `>= 1 - 1e-8` | <= 1e-3 | ADR 0472 P3 (F-415) | 2.7e-12 | 4e8 | code verification |
| M1 | c2g | arithmetic 5: tip `m_0` against `G f_1 (phi_L p)^2 I_0(r_max)/lambda_1^2`; set-up `abs(I_0(10)/39.26957079652609 - 1) <= 1e-10` | <= 1e-5 | ADR 0477 M1 (F-417) | 1.1e-7 | 90 | code verification |
| S1 | c2g | the same `m_0` against `(pi/2) f_1 Q G (phi_L p)^2/lambda_1^2` | <= 5e-3 | ADR 0477 S1 | 8.7e-6 | 570 | code verification |
| M2 | c2g | the base text: tip absolute acceleration `m_0/(G f_1)` against the formula of arithmetic 5 | <= 1e-5 | ADR 0477 M2 | as the library | | code verification |
| R1 | c3a | `[time_stepping] time_stp`, `[viscoelastic_materials.m] relaxation_time`, `[creep_materials.m] exponent`, `[fatigue] mean_load`, `[random_vibration] spectrum`, `[rotating] corriolis`: each path and line, `unknown setting` | as stated | acceptance | D1 to D5 | | code verification |
| R2 | c3b | viscoelastic without `relaxation_times` (path `viscoelastic_materials.m.relaxation_times`, `required`); creep without `coefficient` (`creep_materials.m.coefficient`); creep without `youngs_modulus` (`creep_materials.m.youngs_modulus`); each at the line of its table | as stated | acceptance | D1 | | code verification |
| R3 | c3c | `[fatigue]` without `mean_loads` (path `fatigue.mean_loads`, `required`); without `alternating_loads` (`fatigue.alternating_loads`); with `mean_loads = []` (`at least one load`) | as stated | acceptance | D3 | | code verification |
| R4 | c3d | `spectrum_frequencies = [0.0, 100.0, 50.0]`: path `random_vibration.spectrum_frequencies`, its line, `not increasing` naming index 2 | as stated | acceptance | D5 | | code verification |
| R5 | c3e | `[random_vibration] set = "nowhere"` (path `random_vibration.set`, naming `nowhere`); `[viscoelastic_materials.m] element_set = "blade"` (naming `blade`); `[fatigue] mean_loads = ["nothing"]` (path `fatigue.mean_loads`, naming `nothing`) | as stated | acceptance | D1, D3, D5 | | code verification |
| R6 | D1 to D6 | one text each: `[time_stepping]` with `[fatigue]`; `[random_vibration]` with `[direct_harmonic]`; `[fatigue]` with `[harmonic]`; `[rotating] coriolis = true` with `[time_stepping]`; `[analysis]` with `[time_stepping]`; a viscoelastic material without `[time_stepping]`; `spectrum_values` of another length; a negative spectrum value; `excitation = "base"` without `direction`; `[random_vibration]` force without a load; a load in both fatigue lists; `run_solid_case_file` of each of the five files naming `run_solid_case_any` | as stated | D1 to D6 | D1 to D6 | | code verification |
| D1 | c4 | `solid_case_advanced_default_bits_f435` (ADR 0869, unedited: the 25 files) passes; and `solid_case_part2_default_bits_f435`: ADR 0869's two case files (`ortho_off_axis_30.toml`, `direct_harmonic_bar.toml`) run into a temporary folder, FNV-1a 64 of the report without `outputs` and of the `.vtu`, against their digests at dc2d87bd, recorded by amendment 1 before any line of `solid_case.rs` changes | equal | acceptance of F-435 | equal | | unchanged default output |
| D2 | c5 | unedited existing tests pass: the `rcfd-api` tests of ADR 0869 D2, and `solid_case_advanced_f435`; `rcfd-cli` `cli`; `rcfd-mcp` `tool_list_f275`; `rcfd-runner` `--lib r1_f990` | all pass, none edited | acceptance; rule 3 | pass | | unchanged default output |
| D3 | c5 | `solid_case_nonlinear_default_bits_f973` test `s0_schemas_unchanged`: the digest of `schema()` equal; that of `intermediate_schema()` changes, the JSON schemas of dc2d87bd and of the branch differing by added keys only (by a script in the scratch folder) | `schema()` equal; additive only | brief; rule 3 | as stated | | unchanged default output |
| D4 | c5 | `git diff dc2d87bd --stat` lists only `solid_case.rs`, `docs/solid-case-file.md`, the new tests, case files and patch, this ADR and the proposal file | as stated | brief, files owned | as stated | | unchanged default output |
| A1 | Q4 of ADR 0869 | ADR 0869's MU5 (the "required" test of the orthotropic constants removed) and MU6 (the missing-set test of `radiated_sound.set` removed), each run once on a scratch copy against the active test `r1_r2_r4_r5_refusals_after_amendment_3` | caught | ADR 0869 answer 4 | caught | | code verification |

D3 is expected to fail as a test (finding 4); its row is met when only the second digest differs and only by added keys.

### Negative controls

| Id | Control | Expected |
| --- | --- | --- |
| N1 | V1's measure at `t = 2 s` against the elastic stress `E_xx E_0` | above 0.1 |
| N2 | `coriolis_block.toml` with `coriolis = false` (in memory): the pair of the two largest translation shares at each speed against `w_0 +- Omega` | above 1e-2 |
| N3 | the file's cantilever life over the hand life without the mean correction | outside [0.767541, 1.308433] |
| N4 | the tip `m_0` of M1 against the closed form with `2 zeta` | above 0.1 |

### Mutations (rule 16)

Run on a scratch copy (`git archive` of the branch in the scratch folder), each once, against the default tests of
`solid_case_part2_f435`; MU4 also committed as `crates/rcfd-api/tests/solid_case_part2_f435.mutation.patch` with
`# expect-fail: cargo test --release -p rcfd-api --target-dir target/mutation --test solid_case_part2_f435 r3`.

| Id | Mutation (in `solid_case.rs`) | Expected to be caught by |
| --- | --- | --- |
| MU1 | the Prony terms ignored (the viscoelastic material built as its elastic base) | BV, V1 |
| MU2 | the creep coefficient halved | BC, C1 |
| MU3 | the mean loads left out of the mean model (zero mean) | BF, F2 |
| MU4 | the "required" test of `fatigue.mean_loads` removed | R3 |
| MU5 | `coriolis(true)` not set | BG, P3 |
| MU6 | the "not increasing" test of `random_vibration.spectrum_frequencies` removed | R4 |
| MU7 | the damping ratio of `[random_vibration]` doubled | BR, M1 |

## Size

Size (agent): partial; 1; 0; 2; 260000

## Decision rule

- **done for F-435**: with ADR 0869's part, every row above met on the single run (D3 additive only), N1 to N4 as
  expected, MU1 to MU7 caught and A1 (ADR 0869's MU5 and MU6) caught, no amendment after a run except amendment 1 (the
  base digests of D1, before the code).
- **partial for F-435**: any of them missed (kept as a `*_known_miss` record with the limit intact), a mutation not
  caught, a check met only after an amendment made after its run.

## What is not covered

Temperature in `[time_stepping]` (constant, a history or a field, ADR 0499, 0526, 0534) and the time-temperature shift of
the Prony material; load and displacement histories in time (`solve_in_time_with`); the Arrhenius creep factor; counted
(rainflow) histories and spectral fatigue; the cyclic sector's split modes; cross-spectra and correlated patterns of random
vibration; a `.vtu` of the random response. The CLI subcommand and MCP tools are F-405's.

## Open questions for the maintainer

1. **The digest of `intermediate_schema()` in F-973's S0.** Options: (a) the lead re-records it as an additive schema
   edit (keys added only, `schema()` unchanged), as at the merges of ADR 0866 and 0869; (b) a schema of its own for this
   part. Recommendation: (a). Not taken here (rule 6: a recorded digest).

## Amendment 1 (2026-11-29): the base digests of D1, before any line of `solid_case.rs`

Written after the base run that D1 names and before any line of `solid_case.rs` changed; no other check of this
registration has run. `crates/rcfd-api/tests/solid_case_part2_default_bits_f435.rs` (the API of dc2d87bd only) was run once
at 1b172754, the registration commit, whose `crates/` equal dc2d87bd's (`cargo test -p rcfd-api --release --test
solid_case_part2_default_bits_f435 -- --nocapture`, log `base_d1.log` in the scratch folder); it failed, as it had to,
against the zero constants it then held. Its two rows, `ortho_off_axis_30.toml` (report 0x305f0ad27ff56beb, `.vtu`
0x79ff8725dcc0d7f6) and `direct_harmonic_bar.toml` (0x332e816d35add262, 0xed5010abf4bd4d1f), are now the constants of that
file; D1 on the branch compares with these. The test file and the five case files of the checks were drafted in the working
tree while `docs_site` checked this ADR's links, before the registration was committed; nothing of `solid_case.rs` was
written before that commit.

## Amendment 2 (2026-11-29): a defective set-up of R1, after the registered run

Written after the registered run (at fc71f9c6, log `run1.log` in the scratch folder), in which every check was met except
one row of R1: the text for `[random_vibration] spectrum` was made by replacing the first line of
`random_bar_force.toml` that starts with `components`, which is the line of `[constraints.a_lateral_y]`, not that of
`[random_vibration]`. The reader refused the key where it was written (`constraints.a_lateral_y.spectrum`, line 16,
`unknown setting 'spectrum'`), and R1 expected `random_vibration.spectrum`. **Diagnosis: the set-up, not the code.** The
reader did what it should; the other five R1 rows, and R2 to R6, were met.

Correction, by rule 2: the test of the run is kept, unchanged in its checks, as the ignored record
`r1_to_r6_refusals_known_miss`; a new test `r1_to_r6_refusals_after_amendment_2` holds every row of it unchanged except
this one, whose key is written into `[random_vibration]` after its `excitation` line. Expected: a diagnostic at
`random_vibration.spectrum`, the line of that key, `unknown setting`. It runs once, after this amendment is committed; it
is also the active test the mutations of this registration run against (MU4 and MU6 need R3 and R4 in an active test).
By the decision rule, a check met only after an amendment made after its run makes F-435 **partial**.

## Addendum 1: results (2026-11-29)

The registered run at fc71f9c6 (`cargo test -p rcfd-api --release --test solid_case_part2_f435 --test
solid_case_part2_default_bits_f435 -- --nocapture --test-threads=1`, log `run1.log` in the scratch folder): 6 of 7 tests
passed. R1 had one defective row, corrected by amendment 2 (69b191db). Its test ran once after that commit (`run2.log`):
every row was met. Model: Claude Opus 5.5.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| BV | 1e-12, identical | 2424 values of `u`, 19392 state values: 0, bits identical | met |
| V1 | <= 1e-10 | 4.654e-16 | met |
| BC | 1e-12, identical | 19584 and 96390 values: 0, bits identical | met |
| C1 | <= 5e-3 | 9.603e-4 | met |
| BF | 1e-12, identical | 4309 values: 0, bits identical | met |
| F1 | `x = 0`, `z = h` | node 915 at [0, 0.0125, 0.05] | met |
| F2 | in [0.767541, 1.308433] | 0.952655 | met |
| F3 | each <= 0.02 | 3.66e-3 (amplitude), 3.55e-3 (mean) | met |
| BG | 1e-12, identical | 1029 values: 0, bits identical; the CSV text equal | met |
| P3 | <= 1e-3 | 2.7456e-12 | met |
| BR | 1e-12, identical | force: 16 moments and the frequency; base likewise: 0, bits identical | met |
| M1 | <= 1e-5 (set-up <= 1e-10) | 1.1447e-7 (set-up 8.5e-15; f_1 = 1261.967247 Hz) | met |
| S1 | <= 5e-3 | 8.7056e-6 | met |
| M2 | <= 1e-5 | 1.1499e-7 | met |
| R1 | as stated | registered run: 5 of 6 rows met, `random_vibration.spectrum` **missed** (set-up defect, amendment 2); after amendment 2: 6 of 6 met (diagnostic at `random_vibration.spectrum`, line 38) | met after an amendment made after its run |
| R2 | as stated | 3 of 3 | met |
| R3 | as stated | 3 of 3 | met |
| R4 | as stated | 1 of 1 | met |
| R5 | as stated | 3 of 3 | met |
| R6 | as stated | 16 of 16 | met |
| D1 | equal | `solid_case_advanced_default_bits_f435` passed (25 files); 2 of 2 files equal to amendment 1's digests | met |
| D2 | all pass | 22 `rcfd-api` test files: 92 passed, 0 failed, 12 ignored records; `cli` 8, `tool_list_f275` 8, `r1_f990` 1 passed | met |
| D3 | `schema()` equal; additive only | S0 `[0xa82e677d48228c0a, 0xa2522fa6b9efe42a]`: the first equal, the second changed; JSON diff of dc2d87bd and the branch: 0 removed, 0 changed; `properties` gains `creep_materials`, `fatigue`, `random_vibration`, `time_stepping` and `viscoelastic_materials`; `rotating` gains `coriolis`; the two `required` lists gain those names (the builder lists every field with a default, as `orthotropic_materials` already is) | met (additive) |
| D4 | owned files only | `git diff dc2d87bd --stat`: `solid_case.rs`, `docs/solid-case-file.md`, the two tests, the patch, the five case files, this ADR and the proposal file | met |
| A1 | each caught | ADR 0869's MU5: `R2 shear_moduli missing`; MU6: `R4 radiated_sound.set`; both in `r1_r2_r4_r5_refusals_after_amendment_3` | met |

Negative controls: N1 0.586 (> 0.1), N2 3.36 (> 1e-2), N3 0.1256 (outside the window), N4 1.00 (> 0.1), each as expected.

Mutations were run once each on a `git archive` copy of 69b191db against `solid_case_part2_f435`. Each one failed
exactly the test named below:

| Id | Caught by |
| --- | --- |
| MU1 | `bv_v1_n1_relaxation`: BV, V1 (and N1) |
| MU2 | `bc_c1_rotating_creeping_bar`: BC, C1 |
| MU3 | `bf_f1_f2_f3_n3_cantilever_life`: BF, F1, F2, F3 (and N3) |
| MU4 | `r1_to_r6_refusals_after_amendment_2`: R3 `fatigue without mean_loads`; committed as `solid_case_part2_f435.mutation.patch` |
| MU5 | `bg_p3_n2_plane_oscillator_split`: BG (P3 printed errors of 1.1e-1 to 3.4e0; the test failed at BG) |
| MU6 | `r1_to_r6_refusals_after_amendment_2`: R4 |
| MU7 | `br_m1_s1_m2_n4_single_mode_mean_square`: BR, M1, S1, M2 (and N4) |

All 91 committed `*.mutation.patch` files under `crates/*/tests` apply (`git apply --check`).

Further checks: `cargo test -p rcfd-api --release --lib` 160 passed, 4 ignored. `docs_site` 2 passed. Clippy
(`-p rcfd-api --all-targets -D warnings`) was clean. `cargo fmt -p rcfd-api --check` stops with os error 206, so
`rustfmt --check` was run on the three changed Rust files instead: clean. `baseline_hashes` passed (in D2).
`solid_case_nonlinear_default_bits_f973`: `b0` 30 of 30, `s0_schemas_unchanged` fails, as expected (D3).

Deviations:

1. R1, as above.
2. The first D2 run was not a valid run, and its logs are kept under `contaminated/` in the scratch folder. Cargo hashes
   the scratch copies' packages like the worktree's, so that run used the last mutant's binary (ADR 0869's MU6) and
   missed its R4 row. The binaries were cleaned, the worktree's own binary passed that test, and D2 was run once more on
   the worktree. The base schema dump then got a target folder of its own.
3. After amendment 1, rustfmt re-wrapped `solid_case_part2_default_bits_f435.rs`. Its constants are unchanged.

Actual size: partial; 1; 0; 2; about 300000.

**Decision: partial for F-435.** Every check was met, but R1's last row was met only after amendment 2, which was made
after the run. By the registered rule that makes this partial.

## Open questions for the maintainer (after the run)

1. The S0 digest of F-973 (question 1 above). The new constant is `[0xa82e677d48228c0a, 0xa2522fa6b9efe42a]`.
   Recommendation: (a), the lead re-records it as an additive schema edit.
2. How F-435 reaches done. Options: (a) a further registration that runs ADR 0869's R5 and this ADR's R1 once each,
   unamended; (b) the maintainer accepts the two set-up corrections as they stand. Recommendation: (a).

## For the lead: roadmap entries

> Status: partial.

> Note: ADR 0872, 2026-11-29, partial: part 2 of the solid case file's advanced tier: viscoelastic and creep materials on [time_stepping], [fatigue] with mean and alternating cases, rotating.coriolis and [random_vibration], in intermediate_schema(); each bit-identical to the library run; the relaxation curve within 4.7e-16 (1e-10), the creeping bar within 9.6e-4 (5e-3), the cantilever life ratio 0.952655, the oscillator split within 2.7e-12 (1e-3), the single-mode mean square within 1.1e-7 (1e-5); one refusal set-up corrected after the run; all 7 mutations and ADR 0869's MU5 and MU6 caught.

> Gap: Every analysis and refusal of the acceptance reads and runs from files (ADR 0869, ADR 0872), each bit test and closed-form check met; one refusal row of each part was met only after an amendment made after its run (ADR 0869 R5, ADR 0872 R1). Not in the file: temperatures and load histories in time, the Prony shift, cylindrical axes, counted and spectral fatigue, cyclic split modes, cross-spectra.

## Answers of the maintainer (2026-11-29), written by the lead

1. Q1: option (a), taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). The lead re-records F-973's S0 digest of `intermediate_schema()` as
   `0xa2522fa6b9efe42a` in the merge.
2. Q2: not taken. F-435 is written done, not the proposed partial, as F-979, F-984, F-986, F-1007, F-621 and F-1003 were:
   the rows met only after amendment (ADR 0869's R5 and this ADR's R1) were the registered tests' set-up, the corrected rows
   are active tests that the push ran and passed, every other row held, and every mutation of both parts is caught.

Merged at f2f3eed6 and pushed at b90508fd.

The first push stopped: the expect-fail line of `solid_case_part2_f435.mutation.patch` named the filter `r3`, which matches no
test, so the mutation run passed with no test run. The lead ran the patch against `r1_to_r6_refusals_after_amendment_2`, which
caught it (R3, `fatigue.mean_loads` missed), and changed the line to name that test in the merge commit.
