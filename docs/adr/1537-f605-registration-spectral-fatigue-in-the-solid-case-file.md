# ADR 1537: F-605 registration: damage rate and life of a random stress from the [fatigue] table of the solid case file

REGISTERED 2026-12-25, written before any code of F-605 and before any run of its checks. Results go in the addenda at the
end; nothing above them is changed after a run.

Brief: `docs/adr/briefs/f605-fatigue-key.md` ([the brief](briefs/f605-fatigue-key.md)). Rules: `docs/process/agent-rules.md`, version 7. Branch `f605-fatigue-key`,
base 34ac1badb. Tests run on hosted runners only.

Size (agent): done; 0; 0; 0; 400000

## The item

Acceptance of F-605: "Every limit not stated here is registered in the ADR before the run. A [fatigue] section with method =
"narrow-band" or "dirlik" and stress = a component or a plane normal reports the damage rate and the life 1/rate per
integration point; stress = "von-mises" is refused with the reason of ADR 0516; a case without the section keeps its bits and the
baseline hashes are unchanged; the schema golden is updated with the maintainer's approval." Clauses: (a1) both methods, a
component and a plane normal, rate and life per integration point; (a2) the refusal; (a3) default bits; (a4) the schema.

## What is there already

- The library has the numbers: `RandomStress::moments` and `combination_moments` (F-589, [ADR 0516](0516-f589-registration-first-and-fourth-spectral-moments-of-a-random-stress-component-for-broadband-fatigue.md)),
  `Moments::narrow_band_damage_rate` (F-413, [ADR 0449](0449-f413-registration-stress-life-rainflow-miner.md)) and
  `Moments::broadband_damage_rate` (Dirlik, F-566, [ADR 0497](0497-f566-registration-broadband-fatigue-dirlik-from-spectral-moments.md)).
- The solid case file has `[random_vibration]` with `stress = true` (ADR 0872, [ADR 1278](1278-f565-registration-random-response-in-the-case-file.md)).
- It also has a table `[fatigue]` (ADR 0872 D3, F-533): the stress-life fatigue of a mean and an alternating load case, an
  analysis of its own, refused beside `[random_vibration]`. The item was written before that table existed.

## Design

**D1. The key `method` selects.** `[fatigue]` with `method = "narrow-band"` or `"dirlik"` is not an analysis: it is computed from the
stress of `[random_vibration]`, which it requires, with `stress = true`. `[fatigue]` without `method` is what it was, and beside
`[random_vibration]` it stays refused.

**D2. The stress.** `stress` = `"xx"`, `"yy"`, `"zz"`, `"xy"`, `"yz"`, `"zx"`, or `"normal"` with `plane_normal = [nx, ny, nz]`: the normal
stress on the plane with that normal. It is scaled to unit length, and the weights of `combination_moments` are `[nx^2, ny^2, nz^2, 2 nx ny,
2 ny nz, 2 nz nx]` (`n . sigma n`). A key of the schema has one type, so the normal has a key of its own. `"von-mises"` (also written
`von_mises`) is refused with the reason of ADR 0516. No default: without `stress` the case is refused.

**D3. The S-N curve** is the Basquin curve of the keys that exist, `fatigue_strength` and `fatigue_exponent`:
`sigma_a = sigma_f (2 N)^b`, so `N = c S^-m` with `m = -1/b`, `c = sigma_f^m / 2` (`SnCurve::power_law`). Both are required and have no
default.

**D4. What is not read is refused**, each at its key and line. With `method`: `mean_loads`, `alternating_loads`, `frequency`, `endurance`,
`mean_stress`, `ultimate_strength`, `yield_strength`, `equivalent`, `design_life`, `fields` (both methods assume a zero-mean stress and
a power law without an endurance limit). Without `method`: `stress`, `plane_normal`, `table`. `plane_normal` beside a component.

**D5. Output.** A CSV file, `fatigue.table`, `"fatigue.csv"` without the key, one row per integration point in the order of
`stress_table`: `point,x,y,z,rms,zero_crossing_rate,damage_rate,life` (m, Pa, Hz, 1/s, s) of the chosen stress, in the number form of
ADR 1278 D1. The report gets `fatigue`: `method`, `stress`, `plane_normal` (as used, unit length), `curve` (`fatigue_strength`,
`fatigue_exponent`, `m`, `c`), `assumptions` in words, `points`, `points_without_stress`, and `largest_damage` (point, position, rms,
zero-crossing rate, damage rate, life). The file is named under `outputs.fatigue_table`.

**D6. A point without stress.** The library refuses `m_0 <= 0`. A stress that is a sum over components can cancel to rounding, which is noise
and not a stress. So with `S = sum_ij |w_i C_0,ij w_j|`, a point with `m_0 <= 1e-12 S` has rate 0 and life `inf`, an empty zero-crossing
rate, and is counted in `points_without_stress`. For a component `m_0 = S`, so only an exact zero counts. Any other refusal of the library
ends the run at `fatigue.method` with the point; no point is left out.

**D7. The schema** gains four keys in `[fatigue]`: `method`, `stress`, `table` (strings), `plane_normal` (numbers), each omitted from the
settings text and hash where absent. The registry conditions `fa_one_part2` and `rv_one_part2` fire on the pair only without
`fatigue.method`. `ld_random_base` is left: a committed mutation patch has the line as context.

D1 to D6 are taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

## Existing tests that must change

The digest of `intermediate_schema()` is pinned in four tests, and one test lists the keys added since a base. The maintainer
approved the schema golden edit of F-605 on 2026-11-18 (its note in `docs/roadmap.json`), for a change that only adds entries.
S1 below shows that it only adds. The new digest is read from the first hosted run and re-recorded in a commit of its own; the
diff goes into the addendum:

| File | Edit |
|---|---|
| `solid_case_nl_transient_f1142.rs` | `R0_SCHEMAS[1]` |
| `solid_case_nonlinear_default_bits_f973.rs` | `S0[1]` |
| `solid_node_set_selectors_f1028.rs` | `S0[1]` |
| `solid_rigid_modes_f1080.rs` | `R0[1]` |
| `solid_keys_in_schema_f1074.rs` | `KEYS`: four entries and its length |

The Studio inventory has no rows for the keys of a solid case, so none are added.

## Arithmetic made beforehand

**The hand value.** `random_bar_force.toml`: a bar of 40 elements, `h` = 0.025 m, `A` = 0.01 m^2, `E` = 2e11, `rho` = 7850, `nu` = 0, clamped at one
end, 1 N on the other under `G` = 1 N^2/Hz, one mode, `zeta` = 0.02. The mode of the uniform mesh is `phi_i = sin(k i)`, `k = pi/80`, with
`omega^2 = 6 E/(rho h^2) (1 - cos k)/(2 + cos k)`, so `f_1` = 1261.967247 Hz; its mass is `M = sum rho A h/3 (a^2 + a b + b^2)` =
39.23991322 kg over the elements with end values `a`, `b`. The stress of the first element is constant,
`s = E sin(k)/h` per unit of the mode, so `m_0 = s^2 f_1 I_0/(M omega^2)^2` and `nu_0 = f_1 sqrt(I_2/I_0)`, with `I_0` = 39.26957079652609 and `I_2` =
39.16923599186199 (ADR 0477, arithmetic 5): rms = 28340.42908 Pa, `nu_0` = 1260.354036 Hz. With `b` = -1/4, `m` = 4, `Gamma(3)` = 2 and
`c = sigma_f^4/2`, the narrow-band rate `nu_0 (sqrt(2) rms)^4 Gamma(3)/c` is **`16 nu_0 rms^4/sigma_f^4`**. For `sigma_f` = 1 MPa:
rate 0.0130088 1/s, life 76.8709 s.

**Dirlik's refusals.** 200000 random sets of moments of 1 to 8 modes (scratch script, not the library): no coefficient out of range. So
D6's stop is not expected in use.

## Checks

New test `crates/rcfd-api/tests/solid_case_random_fatigue_f605.rs`. A rows: the cantilever of ADR 1278 (512 points); "library" is the
test's own call of `RandomSolver` and the methods above on a model built by library calls; the file numbers are read from the CSV. Each
row compares rms, zero-crossing rate, damage rate and life, 2048 numbers, by their bits.

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | a1 | `dirlik`, `xx`, force, `sigma_f` = 1 MPa, `b` = -0.1: numbers that differ from the library's | 0 | "gives the library's numbers" (brief); ADR 1278 A1 | 0 | exact | code verification |
| A2 | a1 | `narrow-band`, `zx`, base excitation: the same | 0 | as A1 | 0 | exact | code verification |
| A3 | a1 | `dirlik`, `normal`, `plane_normal = [2, -1, 2]`, three correlated patterns: the same | 0 | as A1 | 0 | exact | code verification |
| A4 | a1 | `normal` with `plane_normal = [3, 0, 0]` against `xx`: numbers that differ | 0 | D2 | 0 | exact | code verification |
| H1 | a1 | the hand value: rate and life at the 8 points of the first element of the bar, narrow-band, `sigma_f` = 1 MPa, `b` = -0.25, relative | `<= 1e-6` | ADR 0516 A3 (the same closed integrals) | 3e-7 | 3 | code verification |
| H2 | a1 | the same run, every point: rate against `16 nu_0 rms^4/sigma_f^4` from the file's own rms and `nu_0`, and life against 1/rate, relative | `<= 1e-12` | ADR 0449 C6 | 1e-15 | 1e3 | code verification |
| N1 | a1 | control: the Dirlik rate over the narrow-band rate of `xx` in A1's case, largest `abs(ratio - 1)` | `> 5e-3` | ADR 0516 N2 | 0.1 | 20 | code verification (negative control) |
| O1 | a1 | the report of A3 has the method, the stress, the unit normal, the curve with `m` = 10 and `c`, 512 points, and `largest_damage` is the CSV's largest row; the file is named under `outputs` | as stated | brief | as stated | exact | code verification |
| Z1 | D6 | the bar with a plane along its axis, `normal`, `plane_normal = [0, 1, 0]` (no stress but rounding): every point has a finite rate and a life, none stops the run | 320 rows | D6 | 320 | exact | code verification |
| R1 | a2 | `stress = "von-mises"` and `"von_mises"`: at `fatigue.stress` and its line, with the clause of the library's own refusal ("is not Gaussian (a non-negative square root of a quadratic form of the Gaussian stress)") | 2 of 2 | acceptance of F-605 | 2 | exact | code verification |
| R2 | D3 | without `fatigue_strength`, without `fatigue_exponent`, strength 0, exponent 0.1: at the key | 4 of 4 | brief | 4 | exact | code verification |
| R3 | D4 | each of the ten keys of the other analysis beside `method`; `stress`, `plane_normal`, `table` without `method`; `plane_normal` beside `xx`; an unknown key: at the key and its line | 15 of 15 | brief | 15 | exact | code verification |
| R4 | D1, D2, D5 | unknown `method`; unknown `stress`; no `stress`; `normal` without `plane_normal`; `plane_normal` of 2 numbers; of zeros; no `[random_vibration]`; `stress = true` missing there; `[harmonic]` instead; `table` empty, the report's name, the name of `stress_table`: at a key of `[fatigue]` | 12 of 12 | brief | 12 | exact | code verification |
| S1 | a3, a4 | `intermediate_schema()` less the four keys has the digest pinned before, `0x0bb60c9a093c4d8c`; the four are there with a description | equal; 4 | ADR 1307 G1 | equal; 4 | exact | unchanged default output |
| D1 | a3 | `solid_case_nl_transient_f1142` (68 digests of case runs), `solid_case_part2_default_bits_f435`, `solid_case_nonlinear_default_bits_f973`, `solid_case_random_f565`, `solid_case_fatigue_fields_f533`, `solid_case_part2_f435` and `solid_nl_transient_f1144` (`rcfd-mcp`): no edit but that of the schema digests | pass | rule 3 | pass | exact | unchanged default output |
| D2 | a3 | `baseline_hashes`, unedited | pass | acceptance of F-605 | pass | exact | unchanged default output |
| P1 | D7 | `feature_registry_f1112`, `feature_registry_f1113`, unedited; and the settings of A1 give no violation of `fa_one_part2` and `rv_one_part2` | pass; 0 | ADR 0965 | pass; 0 | exact | code verification |

No row is a validation: the acceptance claims no agreement with a measured case.

**Mutations**, planted one at a time, run once on a hosted runner:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | the shear weight of the plane normal is `nx ny`, not `2 nx ny` | A3 (committed as `solid_case_random_fatigue_f605.mutation.patch`) |
| MU2 | `dirlik` takes the narrow-band rate | A1 |
| MU3 | the check of the keys of the other analysis is left out | R3 |

## Decision rule

**Done** if every row holds with no amendment after its run and every mutation is caught. The first run, whose only purpose for the
five edited tests is to print the new digest, is not a miss of D1. **Partial** if a row is missed or a mutation survives.

## What is not covered

A mean stress, an endurance limit or a table curve with a random stress; Benasciutti-Tovo's rate (F-590) as a method; a search for the worst
plane; the life at nodes or in a `.vtu`; shells (the case file refuses `[random_vibration]` with them); whether an S-N curve measured on a
normal stress may be used for a shear component, which the user decides.
