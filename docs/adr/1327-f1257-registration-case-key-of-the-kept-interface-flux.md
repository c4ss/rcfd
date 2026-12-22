# ADR 1327: F-1257 registration: `[mesh.sliding] keep_interface_flux`, the case key of the kept interface flux

Status: **REGISTERED 2026-12-22, written before any code of F-1257 and before any run of its checks.** Results go in addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. The task came as a message of the lead with no brief file of
its own; the library half was issued by `docs/adr/briefs/f1251-keep-interface-flux.md` ([the brief](briefs/f1251-keep-interface-flux.md)). It follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1257-keep-interface-flux`, base 93d10b05d (the
branch of F-1047, which changes the same check). Scratch folder `E:/projects/cfd/w49i-work/f1257-keep-interface-flux-scratch`.

Size (agent): done; 0; 0; 0; 400000

## The acceptance, by clause

(a) An optional key of `[mesh.sliding]`, absent by default, switches on the opt-in of
[ADR 1292](1292-f1251-registration-sliding-step-keeps-the-interface-flux-at-rest.md); (b) a case with it gives the bits of the library run with
`set_sliding_keep_interface_flux(true)` on the annulus and the sector pair; (c) the planar slider and the settings that ADR 1292 refuses give
located errors; (d) a case without the key keeps its bits and (e) its schema output apart from the additive row.

## What was read

The item; ADR 1292 and [ADR 1308](1308-f1047-registration-case-key-of-bdf2-on-the-sliding-mesh.md), whole; `sim/sliding.rs` (schema, `check`, `new_sliding`, the
setter), `set_sliding_keep_interface_flux` in `sim.rs`, `keep_interface_flux_available` in `motion_mesh.rs`, `features.rs`, `rules/feature_registry.json`; the tests
`sliding_keep_flux_f1251.rs`, `sliding_bdf2_case_f1047.rs`, `feature_registry_f1111.rs`. Nothing was built or run.

## Design

**D1. The key is the switch.** `keep_interface_flux`, a boolean, default false. `new_sliding` builds the run as today, then calls
`set_sliding_time_scheme` where the scheme is BDF2 (ADR 1308), and then, with the key true, `set_sliding_keep_interface_flux(true)`. So the run is the library's by
construction, and whatever the switch refuses is refused at `mesh.sliding.keep_interface_flux`. Nothing in rcfd-fv or rcfd-turb changes. The key is left out
of the case hash at its default.

**D2. The static check**, before any mesh, refuses at the key what ADR 1292 D4 lists and a case can say:

| ADR 1292 refuses | In a case | Refused at the key |
| --- | --- | --- |
| the planar slider | `[mesh.sliding]` on `box_2d` | yes |
| the step-consistent Rhie-Chow form | `solver.rhie_chow.step_consistent = true` | yes |
| the fractional step | `solver.time_advance = "fractional_step"` | yes, beside the refusal at its own key that every sliding case has |
| `coupled_ddt_correction` | no case key sets it (check R3) | not reachable; the switch refuses it all the same |

**D3. BDF2 with the key is allowed**, not refused: ADR 1292 D4 supports it, its check H holds the frozen join to `1e-12` with BDF2 on both pairs, laminar. SST with BDF2 it only recorded
(P2). As a case can now ask for all three together, check Z runs them. If a BDF2 row of Z misses, BDF2 with SST and the key is refused at the key by an amendment.

**D4. Accepted without a check of its own**, as the library does: rotor walls that deform, where the key has no effect (ADR 1292 D4, their step at rest keeps the flux already), the radial inlet,
turning walls and the consistent correctors, which ADR 1292 does not name. For these only (b) is claimed.

**D5. The registry.** One condition `sl_keep_interface_flux` of the feature `sliding` says D2. It goes into a list of its own, `conditions_f1257`, since the existing lists have registered lengths
(Z1 of `feature_registry_f1111.rs`); this is how groups were added before.

**D6. Texts.** The key's row in the schema, `docs/case-schema.md`, `docs/dynamic-mesh.md` (it says "library only") and the setter's comment. The Studio inventory gets its one row (approved in advance).

## Checks

In `crates/rcfd-api/tests/sliding_keep_flux_case_f1257.rs`, once, in release. The set-ups are those of ADR 1308 (annulus 144 x 8 and 120 x 8, sector 24 x 8 and 20 x 8, `dt` 0.005). "Stops and starts" is
the angle `2 min(t, 0.015) + 2 max(0, t - 0.035)`: three steps turning, four at rest, then turning.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | a, b | the case with the key against the case without it and the setter called, 12 steps, on both pairs: at rest, turning, stopping and starting, laminar and SST, Euler and BDF2, a solved motion explicit and sub-iterated, a radial inlet, consistent correctors: velocity, pressure, flux, points, face viscosity, k, omega, nu_t, the motion | equal bits after every step | acceptance; tolerances row 1 | equal | exact | code verification |
| K2 | b | the same against the case without the key: where the rotor rests in some step, velocity, pressure and flux differ; where it always turns, equal bits | as stated | negative control of K1; ADR 1292 D2 | as stated | exact | code verification |
| Z | b | the case with the key at 0 rad/s against the case without `[mesh.sliding]`, 10 steps, both pairs, laminar and SST, Euler and BDF2 (8 rows): velocity, pressure, k, omega, nu_t | `<= 1e-12` relative | ADR 1292 Z, ZL, H | 1e-13 | 10 | code verification |
| R1 | c | the planar slider, the step-consistent form, the fractional step, each with the key: `Simulation::new` and the static check give an error at the key that names the setting; the same case without the key has none there | refused | acceptance | refused | exact | code verification |
| R2 | c | the same three without the key, the setter called where the case is built: the library refuses too | refused | ADR 1292 E | refused | exact | code verification |
| R3 | c | no key of the case schema is named `coupled_ddt_correction` | none | D2 | none | exact | code verification |
| R4 | c | the registry condition on every case of K1 and R1 | fires exactly where the check refuses | ADR 1308 K5 | agrees | exact | code verification |
| B1 | d | the key written `false`: bits and case hash of the case without it | equal | acceptance | equal | exact | unchanged default output |
| B2 | d | unedited: `baseline_hashes`, `case_hashes_w48u`, `motion_mesh_bits_f1065`, `sliding_case_f303`, `sliding_sector_case_f711`, `sliding_planar_case_f729`, `sliding_sst_f1046`, `sliding_keep_flux_f1251`, `sliding_bdf2_case_f1047`, `sliding_bdf2_f1047` | 0 failed | rule 3 | 0 failed | exact | unchanged default output |
| S1 | e | the case schema as published, of the base and of the head, compared by a script | one property more, `mesh.sliding.keep_interface_flux`; nothing else differs | acceptance | one | exact | unchanged default output |
| S2 | e | every test file of the workspace that hands over or reads a schema, an inventory, a feature list or a diagnostics list, found by a search of the code (the pattern and the list go in the addendum), and `--lib` of rcfd-api and rcfd-mcp, `docs_site`; for the Studio its unit tests | 0 failed | the task; rule 7 | 0 failed | exact | unchanged default output |

### Mutations

In a copy with a build folder of its own: MK1 `new_sliding` does not call the switch: K1 (committed beside the test). MK2 the check leaves out the step-consistent form: R4. MK3 the condition leaves out the planar slider: R4.
MK4 the switch is called before the time scheme: recorded, since the order may not matter.

## Decision rule

Every row met in the one registered run and MK1 to MK3 caught: **done**. A row that misses is recorded with its limit and becomes an ignored `*_known_miss` test, and the item is **partial**. If an existing test asks for something this
design breaks, that step stops and the test is listed for the maintainer.

## What is not covered

What ADR 1292 lists: the pressure pulse of a start from rest, the defect carried over a turning step, the order in time across rest and turning. Whether the combinations of D4 at rest equal a frozen run.

## Amendment 1 (2026-12-22): the key is left out of the written case at its default; written before the corrected run

The registered run on 8e4629b12 met K1, K2, Z, R1 to R4, B1, B2 and S1. **S2 missed** in two existing tests, both not edited:

| Test | Row | Measured |
| --- | --- | --- |
| `sliding_deforming_case_f1044`, `d1_a_case_without_the_table_and_the_schema_keep_their_bytes` | written text and JSON of a case with `[mesh.sliding]` and without the key | the text and JSON digests differ from the record; the case hash is equal |
| `inertia_inside_project_f1261`, `e1_cases_inside_the_project_keep_their_bytes` | the bytes of three `validate_case` reports | 0xc2b16647d5399529, recorded 0xe88cc0d1463206b2; the runs are equal |

Cause: a case written out by the engine lists every key, so a sliding case without the key was written with `keep_interface_flux = false`. The runs and the case hash keep their bits, but the
written case does not, and the item says "absent by default". So the tests are right and D1 was incomplete.

**D1, completed.** The field also takes `write_omit_default()` (ADR 1109, amendment 4): at `false` the key is neither in the written text and JSON nor in the `required` list of the published schema. With `true` it is written.
No test is edited and no limit changes. Row S1 becomes stricter by itself: in the first run the head differed by the property and its entry in `required`; now by the property alone.

**New row W1**, in the same test file: a sliding case without the key and the same with the key `false` are written with equal text and JSON that do not contain the key; with `true` the text contains it and reads back
as the same case. Limit: equal, exact; source: the acceptance ("absent by default").

As the code changes, the corrected run repeats every row (K1 to W1, B2, S1, S2) and the mutations.
