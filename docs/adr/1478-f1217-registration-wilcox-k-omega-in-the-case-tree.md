# ADR 1478: F-1217 registration: the Wilcox k-omega model and its low_re toggle in the case tree

Status: **REGISTERED 2026-12-24, written before any code of F-1217 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1217-wilcox-case-key.md` ([the brief](briefs/f1217-wilcox-case-key.md)) under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1217-wilcox-case-key` at 4d2d2e795 ("the base"). Scratch folder `E:/projects/cfd/w49i-work/f1217-scratch`.

Size (agent): done; 0; 0; 1; 155655

## Acceptance, by clause

- **a** `turbulence.model = "k_omega_wilcox"` with `turbulence.low_re` (default false) and `turbulence.omega_initial` is accepted by the case tree, an additive schema edit reported with its diff;
- **b** a case without them keeps its bytes;
- **c** the wall-resolved Re_tau = 395 channel, `low_re` on and off, is compared with the DNS of Moser, Kim and Mansour: U_c+ and U_b+ of the `channel_sst` test, limits from this registration.

## What is known

**The model.** `KOmegaWilcox` ([ADR 1126](1126-f043-registration-wilcox-k-omega-low-re-toggle.md)) is Wilcox (2006) with the low-Reynolds-number form of the NASA Turbulence Modeling Resource page <https://tmbwg.github.io/turbmodels/wilcox.html>, read for ADR 1126 with its equation images. I take the equations and constants from the module, whose test C10 holds the constants as literals; I did not read the page again. No earlier commit names F-1217.

**The dependency F-043 is partial.** Of its open points one touches this item: "no case-tree key, not in the built-in registry, no wall-bounded check". This item closes the first and the third. The flat plate, step, NACA 0012, generalised k-omega and EARSM do not touch it.

**The registry stays as it is.** ADR 1126 recommended to put the model back into the built-in registry together with the key. Its test `c7b_registry_holds_the_base_entries_only` asserts that the key is not there, and I may not edit it. The case tree therefore builds the model itself (D3).

**The DNS.** U_c+ = 20.13, U_b+ = 17.4 at the nominal Re_tau = 395, and U+ at nine y+, all as in `crates/rcfd-turb/tests/channel_sst.rs`; `docs/reference-data.md`, section "Channel DNS", verified them from the file `chan395.means`.

**An estimate made beforehand** with a program of my own (scratch, `est.py`), a one-dimensional cell-centred solution of the published equations, not rcfd:

| First-cell y+ | `low_re` | U_c+ | U_b+ | largest profile error at the nine y+ | peak k+ |
|---|---|---|---|---|---|
| 1 | off | +3.1 % | +5.2 % | 6.0 % | 2.66 |
| 1 | on | +3.5 % | +4.6 % | 5.2 % | 4.39 |
| 0.5 | off | +1.2 % | +3.3 % | 4.1 % | 2.66 |
| 0.5 | on | +1.7 % | +3.0 % | 4.3 % | 4.33 |
| 0.25 | off | -0.1 % | +2.0 % | 3.5 % | 2.65 |
| 0.25 | on | +0.6 % | +1.7 % | 5.7 % | 4.32 |

The limits below were not taken from it. They are those of the SST test that the acceptance names.

## Design

- **D1** `turbulence.model` gets `k_omega_wilcox`, appended last.
- **D2** `turbulence.low_re`, a boolean, default false, left out of the text and the hash at its default. With another model `true` is a located error.
- **D3** `TurbState::new` builds `WilcoxModel` directly and sets its option `low_re`. `plugin = "k_omega_wilcox"` stays an unregistered key.
- **D4** `omega_initial`, `k_initial` and the inlet and free-stream values are read as for SST; both have beta* = 0.09. Without start values k = 1.5 (I U)^2 and omega = k / (nu R).
- **D5** Steady algorithms only (`simple`, `simplec`). The library has a time derivative, but only its decay without walls was checked.
- **D6** The model has no wall law. Walls must be at rest; `wall_function`, `wall_omega`, `sst_variant`, roughness, `periodic_seam.diffusivity = "pair"` and coefficient tables are refused with a located error, as they are for a model that does not take them.
- **D7** Where another feature lists the models it takes (chemistry, particles, sliding and dynamic meshes), it goes on refusing this one.
- **D8** `rules/feature_registry.json` repeats the checks of `turb.rs`. Its conditions learn the new value where the code does.

## Checks

New file `crates/rcfd-api/tests/wilcox_case_key_f1217.rs`, release, Windows. The channel is that of `channel_sst.rs`, written as a case: 4 x 60 cells, 1 x 2, periodic in x, both walls with a first cell of 2/395, 16 layers growing by 1.1, nu = 1/395, body force 1, k = 1, omega = 39.5, SIMPLEC with 0.9. It runs until the largest change of the velocity is below 1e-9 and that of nu_t below 1e-8, at most 30000 iterations, as there.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V0 | c | on and off: first-cell y+; nu_t change at the end | 1 to 0.01; 1e-6 | `channel_sst.rs` | 1.00; 1e-8 | 100 | solution verification |
| V1 | c | on and off: U_c+ against 20.13 | 10 % | `channel_sst.rs` | 3.5 % | 2.9 | validation |
| V2 | c | on and off: U_b+ against 17.4 | 10 % | `channel_sst.rs` | 5.2 % | 1.9 | validation |
| V3 | c | on and off: U+ at the nine y+ | 10 % | `channel_sst.rs` | 6.0 % | 1.7 | validation |
| V4 | c | on and off, first-cell y+ 0.5: U_c+, U_b+ | none (reported) | - | above | - | solution verification |
| N1 | c | (negative control) on against off: largest relative difference of U+ over the cells | at least 1e-3 | tolerances.md, "closed form", continuum | 3e-2 | 30 | code verification |
| N2 | c | (negative control) the same case laminar, exact U_c = 395/2: outside V1 | more than 10 % | V1 | 880 % | 88 | validation |
| T | a | the case against `KOmegaWilcox` in the loop of `channel_sst.rs`, 400 iterations, on and off: U, k, omega, nu_t | 1e-12 relative | tolerances.md, "two routes" | 0 | exact | code verification |
| I | a | start fields: with `k_initial`, `omega_initial` these values; without them D4's | 1e-12 relative | tolerances.md, "two routes" | 1e-16 | 1e4 | code verification |
| E | a | located errors: `low_re` with SST; `piso`, `pimple`; `k_initial` alone, `omega_initial` alone; a moving wall; `wall_omega`; `pair` | the path of each | D2, D5, D6 | as stated | exact | code verification |
| L | a | a live change from SST to Wilcox and of `low_re` goes on; status and `y_plus` name the model | accepted | D3 | as stated | exact | code verification |
| R | a | 200 iterations against 100, a restart file, and 100 | every bit of U, p, k, omega | ADR 1383, the same for SST | equal | exact | code verification |
| B1 | b | the text and the hash of a case do not change with `low_re = false`; they do with true | exact | rule 3 | equal | exact | unchanged default output |
| B2 | b | `baseline_hashes`, `case_hashes_w48u`, `f286_default_bits`, `sst_schema`, `turb_models`, `wall_options`, `turbulent_restart_f1314`, `turbulence_range_f1340`, `turbulence_runaway_stop_f1349`, `f300_transient_rans`, `feature_registry_*`, `case_schema_page`, `ui_metadata_adr0730`, `f043_wilcox_low_re`, `channel_sst`, unit tests of rcfd-turb and rcfd-api, unedited | no failure that the base does not have | the lead's message | none | exact | unchanged default output |
| Q | - | fmt over all crates, clippy (rcfd-api), `docs_site`, `process_report.py --check`; every `*.mutation.patch` applies | pass | rule 7 | pass | exact | unchanged default output |

**Mutations**, all committed: MU1 the case tree ignores `low_re` (T, N1); MU2 `omega_initial` is not read (I); MU3 the wall value of omega is replaced by a zero gradient (V1 to V3).

## Decision rule

Done when every row with a limit is met and every mutation is caught. A miss of V1 to V3 stays as an ignored `*_known_miss` test with its limit, and the item is then partial.

## Not covered

Transient runs. Moving walls. A mesh with a first cell above y+ 1. Any other flow; other Reynolds numbers. The profile of k.

## Open questions for the maintainer

1. **The model in the built-in registry.** It would make `plugin = "k_omega_wilcox"` work and needs an edit of C7b in `f043_wilcox_low_re.rs`. Options: (a) leave it out; (b) put it back and change C7b. Recommendation: (a), since the case key does all that is needed.

## Addendum 1: results (2026-12-24)

Built: `crates/rcfd-api/src/turb.rs` (D3 to D6), `schema.rs`, `schema_ui.toml`, `sim.rs` (the name in the status and one message), `rules/feature_registry.json` (D8), `docs/case-schema.md`, `docs/run-control.md`, the Studio's inventory, one test file. No limit was changed, and no existing test, golden or mutation patch was edited. Windows, release.

| Id | Limit | `low_re` off | `low_re` on | |
|---|---|---|---|---|
| V0 first-cell y+; iterations to the registered end | 1 to 0.01; 30000 | 1.000; 5723 | 1.000; 5549 | met |
| V1 U_c+ | 10 % | 20.758, +3.1 % | 20.828, +3.5 % | met |
| V2 U_b+ | 10 % | 18.308, +5.2 % | 18.203, +4.6 % | met |
| V3 largest of the nine points | 10 % | 6.0 % (y+ 100 and 150) | 5.2 % (y+ 150) | met |
| V4 first-cell y+ 0.5: U_c+; U_b+ | none | +1.4 %; +3.4 % | +1.9 %; +3.1 % | reported |
| T U, k, omega, nu_t against the library | 1e-12 | 0 | 0 | met |

The four numbers of V1 and V2 agree with the one-dimensional estimate made beforehand to every digit printed there, and so does the peak of k+ (2.66 and 4.39). That is a second program, on the same equations, but by the same author.

**The DNS does not say which form is better.** With the toggle on, U_b+ is nearer and U_c+ farther; both are high by a few percent, and the difference between the two (3.4 % at most) is about the size of the change from y+ 1 to 0.5. The toggle shows in the peak of k, which was not compared with the DNS.

| Id | Result | |
|---|---|---|
| N1 | largest difference of U+ on against off 3.35e-2 (at least 1e-3) | met |
| N2 | laminar U_c+ 155, +671 % (more than 10 %). It was stopped at 30000 iterations, before the exact 197.5 | met |
| I | given and derived start values: 0 (1e-12) | met |
| E | nine cases, the path of each. A pimple or piso case of this channel is also refused at `physics.body_force`, for a reason of its own | met |
| L | SST to Wilcox to `low_re` goes on; the status says `wilcox_2006`, `wilcox_2006_lrn` | met |
| R | every bit | met |
| B1 | exact | met |
| B2 | every named file passes, and so do `mesh_interfaces_f1030`, `sliding_named_interface_f1031`, `far_field_w49f`, `regions`, `periodic_partner_key_f1253` | met |
| Q | fmt, clippy (rcfd-api, rcfd-turb), `docs_site`; all 599 mutation patches apply; `process_report.py --check` names only `docs/adr/index.md` as not current | met |

| Mutation | Caught by |
|---|---|
| MU1 `low_re` ignored | T (3.1e-2), N1 (0) |
| MU2 `omega_initial` not read | I (0.97), T |
| MU3 zero gradient of omega at the wall | V1 to V3: U_c+ -38.4 % and -33.9 % |

**Additive schema edit.** The repository has no schema golden besides the Studio's inventory. Its diff: a new row `case:turbulence.low_re` (boolean); `"k_omega_wilcox"` appended to the values of `case:turbulence.model`; `case_key` 1080 to 1081 and `total` 1517 to 1518.

**One changed text.** The error of `omega_initial` with another model now ends `needs turbulence.model = "k_omega_sst" or "k_omega_wilcox"`.

**Not shown.** Inlets and free streams of the model were built (D4) but no flow with one was run. Everything under "Not covered". Linux and the hosted gate were not run; no heavy run was needed.

Size, actual: done; 0; 0; 1; about 260000 bytes read.

**Decision:** done by the rule.

### For the lead: roadmap entries

> F-1217 done. ADR 1478, 2026-12-24, done: turbulence.model = "k_omega_wilcox" (simple, simplec) with turbulence.low_re (default false) and turbulence.omega_initial in the case tree. Re_tau = 395 channel at first-cell y+ 1 against the Moser-Kim-Mansour DNS, limit 10 percent: U_c+ +3.1 percent, U_b+ +5.2 percent with low_re off; +3.5 and +4.6 percent with it on. Defaults keep text, hash and bits. No wall law, no moving walls, no transient run; the model stays out of the built-in registry (question 1).

> F-043, the last sentence of its gap: The low-Re toggle (KOmegaWilcox, low_re) is in the case tree (F-1217, ADR 1478) and was checked on the Re_tau 395 channel only.
