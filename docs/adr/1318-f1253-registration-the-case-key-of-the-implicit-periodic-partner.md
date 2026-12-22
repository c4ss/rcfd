# ADR 1318: F-1253 registration: the case key of the implicit periodic partner, and the warning for a light rotor on a sector without it

Status: **REGISTERED 2026-12-22, written before any code of the key and before any run of its checks.** Results go in addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's order of 2026-12-22 (there is no brief of its own; the last one of this
work is [this one](briefs/f1306-approved-edits.md), `docs/adr/briefs/f1306-approved-edits.md`) and under `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1253-periodic-partner-key` at d6a34d0b1, scratch folder
`E:/projects/cfd/w49i-work/f1253-periodic-partner-key-scratch`.

Size (agent): done; 0; 0; 0; 250000

## Why

[ADR 1314](1314-approved-edits-registration-motion-keys-and-the-new-codes-in-the-tool-text.md) gave `[motions.<n>.coupling]`. On a sector the decay of a light rotor
still misses its limit from a case file: `4.85e-2` against `2.15e-2` ([ADR 1283](1283-f1067-registration-adr-1274-checks-again-with-the-implicit-periodic-partner-and-sst.md)),
because the implicit periodic partner is a library setting. As the lead relays it, additive rows in goldens and in the Studio inventory are approved.

## What was read

ADRs 0664, 1274, 1283, 1302, 1306, 1314; F-1253 and the follow-up `periodic-partner-case-key` of ADR 1302 (F-1263). Code: `pimple.rs` (`RotationalLinks` and its use), `sst/moving.rs`,
`turb.rs`, `sim.rs` (the transient settings), `sim/sliding.rs`, `motions.rs`, `rules.rs`, `validate_case.rs`. Nothing was run.

**The two items name two settings, not one.** F-1253 asks for `PimpleSettings::rotational_periodic_implicit` ([ADR 0664](0664-f743-registration-implicit-momentum-coupling-of-periodic-pairs.md)): the
rotated velocity of the partner in the momentum predictor. F-1263 asks for `periodic_partner = new_level` of k-omega SST ([ADR 1302](1302-f1252-registration-k-and-omega-with-the-true-seams-at-the-new-level.md)): k and
omega of the partner. A user has one question, whether the seam lags, so one key sets both.

## Design

- **D1. The key** is `solver.periodic_partner` = `"lagged"` (default, today's run) or `"implicit"`. With `implicit` the momentum predictor takes the rotated partner at the new level, and with
  k-omega SST so do k and omega. (The momentum of a translational pair is implicit already, ADR 0046.) Left out of the hash and of the written text at its default. The key
  `turbulence.periodic_seam.partner` that ADR 1302 proposed is not added.
- **D2. Refused at the key**, for `implicit`: what does not read it, or reads half of it. Not `piso` or `pimple`; variable density; VOF; the fractional step; a turbulence model that
  transports quantities and has no such option (k-epsilon, Spalart-Allmaras, RSM, a plugin). Laminar runs and the algebraic models (`smagorinsky`, `wale`, `mixing_length`) take it. Without a periodic pair it changes nothing and is accepted, as the setting is.
- **D3. The warning** `SV303` (category `solver`, path `solver.periodic_partner`, fix `implicit`): `[mesh.sliding]` turns a solved motion whose coupling is implicit, on a
  sector pair (the sector generator, or a named pair declared a sector), and the key is `lagged`. Its message names the key. It comes from code in `rules::check_case`, like `MT101`, so every
  place that shows the set-up rules has it. It is no data rule: `rules_w19c.rs` fixes the number of those at 21.
- **D4.** The text of the tool `validate_case` says `SVnnn` for these rules, so it already covers the code and is not edited; the lead may ask the maintainer whether it should be named.
- **D5.** `docs/case-schema.md`: the sentence on the sector's limit is written again, and the key and the warning are described.

Left out: a separate choice for the momentum and for the turbulence; steady runs (SIMPLE has no implicit rotated partner; ADR 1302's option would act there alone).

## Set-ups

- **L (laminar)**: the light free rotor of ADR 1306 (`rotor()` of `approved_keys_f1306.rs`: annulus 144/120 cells around, sector 24/20 over 60 degrees, `nu = 1`, `dt = 0.005`, from the Couette
  field at speed 1), coupling `implicit`, `least_squares`, `torque_scale = c`.
- **T (SST)**: the case of `solved_rotation_implicit_sst_f1067.rs` (`pimple`, 2 outer iterations, `I = 1e-3`, strain field on the annulus, FS field on the sector) with the coupling from the
  file, `aitken`, tolerance 1e-10, `torque_scale = 1e-3`.
- **US**: the decaying free stream of ADR 1302 with 2 outer iterations, sliding at 20 rad/s, Euler, 30 steps. Its linear tolerance and its zero gradient on `inner` have no case key and are set as there.
- **D**: ADR 1283's DL, from the case file alone: `I = 0.01` (rate 5.0784941) and `I = 0.02` (4.9891794), window `round(0.5027/(rate dt))` steps from step 60.
- *Library run*: the text without the key; after the build `rotational_periodic_implicit = true` and, for SST, `set_option("periodic_partner", "new_level")`.

**What is not blind.** ADR 1283 measured the decays with the library step and join: 4.82e-3, 4.53e-3, 4.85e-2. ADR 1302 measured US. The runs from the case file are new, and so is the momentum partner together with SST.

## Checks

All in `crates/rcfd-api/tests/periodic_partner_key_f1253.rs`, run once.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| K1 L, 10 steps, annulus and sector: velocity, pressure, flux, points and history of the key against the library run | 0 values differ | acceptance ("bit for bit") | 0 | exact | code verification |
| K2 T, 10 steps, annulus and sector: the same and k, omega, nu_t | 0 values differ | acceptance; the lead's order (SST, true seams) | 0 | exact | code verification |
| K3 the annulus with the key against without it, L and T | 0 values differ | D2 (no periodic pair) | 0 | exact | code verification |
| K4 the sector with the key against: no key (L and T); the momentum setting alone (T); the turbulence option alone (T) | more than 0 differ, each | negative control of K1 and K2: both halves act | thousands | exact | code verification (negative control of K1, K2) |
| D1 the decay on the sector with the key, `I = 0.01` and `0.02` | `<= 2.15e-2` | the goal; ADR 1283 DL | 4.8e-3, 4.5e-3 | 4.4 | code verification |
| D2 the same without the key, `I = 0.01` | `> 2.15e-2` | negative control of D1; ADR 1283 DLp | 4.85e-2 | 2.3 | code verification (negative control of D1) |
| D3 the decay on the annulus from the case file, `I = 0.01` | `<= 2.15e-2` | ADR 1283 DL | 4.9e-3 | 4.4 | code verification |
| U1 US with the key: largest departure of k and omega from their mean over the mean | `<= 1e-10` | ADR 1302 U1 | 1.3e-14 | 1e4 | code verification |
| U2 US without the key | `>= 1e-5` | negative control of U1; ADR 1302 U4 | 2e-4 | 20 | code verification (negative control of U1) |
| W1 `SV303` for {annulus, sector} x {no coupling table, `explicit`, `implicit`} x {no key, `lagged`, `implicit`} x {laminar, SST}, 36 cases | only sector, `implicit` coupling, no key or `lagged`: 4 cases, one each; the message has `solver.periodic_partner` | the lead's order | as stated | exact | code verification |
| W2 a prescribed motion on the sector; a named sector pair of a mesh file with the implicit coupling, without and with the key | none; one; none | D3 | as stated | exact | code verification |
| W3 `validate_case` on the sector case | code `SV303`, severity `warning`, path and fix as D3, no error; with its fix applied, no `SV303` | D3 | as stated | exact | code verification |
| R `implicit` with `simple`, `compressible`, variable density, VOF, the fractional step, k-epsilon, Spalart-Allmaras, RSM; the values `"new_level"` and `true` | 10 of 10 refused at `solver.periodic_partner`, on its line | acceptance ("refused at their key"); D2 | 10 | exact | code verification |
| H a case without the key and with `"lagged"`: content hash and written text; the hash with `implicit` | equal, no `periodic_partner` in the text; different | acceptance ("keep their bits and hashes") | as stated | exact | unchanged default output |
| I the inventory from the built programs against that of d6a34d0b1 | 0 rows removed or changed, 1 added | the approval | as stated | exact | unchanged default output |
| X every test that hands over a schema, an inventory or a list of diagnostics, the sliding, motion and SST files, `--lib` of rcfd-fv, rcfd-turb, rcfd-api and rcfd-runner, `docs_site` | 0 failed, no existing file edited | rules 3 and 7 | 0 | exact | unchanged default output |
| BH `baseline_hashes` | pass, unedited | rule 3 | pass | exact | unchanged default output |
| Q rustfmt, clippy (`-D warnings`, all targets), every tracked mutation patch applies, the proposal check, `process_report.py --check` | clean; the last may name `docs/adr/index.md` only | rules 7, 9 | clean | exact | code verification |

### Mutations

- MU1 the momentum setting is not handed over: K1 and D1. Committed as `periodic_partner_key_f1253.mutation.patch`.
- MU2 the turbulence option is not handed over: K2 and U1.
- MU3 the warning does not look at the key: W1. Committed as `periodic_partner_key_f1253.mu3.mutation.patch`.
- MU4 the warning does not look at the pair: W1.

## Decision rule

**done** for F-1253 when every row is met in its one registered run and each mutation is caught. A row that misses keeps the item partial and is recorded with its limit. An existing test that breaks stops
the work and its edit is listed. F-1263 is covered where the key hands over ADR 1302's option; what D1 and D2 leave of it is said in the addendum.

## Not covered

The accuracy of a sub-iterated SST rotor on a sector against an annulus or a measurement; BDF2 (no case key on the sliding mesh); scalars and the temperature, whose partner stays lagged; the cost of the block solve.

## Amendment 1: "no error" in W3 (written before the corrected run)

The registered run of the file is on the commit "solver.periodic_partner and the warning SV303". Eight of its nine tests met every limit; W3 **missed**. `validate_case` gave `SV303` with its severity, path and
fix, but the case also has two errors that the registration did not expect: `MG002` at `boundaries.sliding_wrap_a` and `boundaries.sliding_wrap_b`, "the patch has no faces". The generator's sector pair has no wrap
faces at angle 0, and the topology check (ADR 1077) looks at that mesh. This ADR touches neither. The set-up of W3 was defective: it asked for a case without errors, which `validate_case` gives for no such pair.

W3 now reads: `SV303` as before; the errors are those of the same case without a coupling table and without the key, and each is `MG002` of a wrap patch; with the fix applied, no `SV303` and the same errors. No other row and no
limit changes. W3 is run again alone; the other tests are not. That a valid sector case is not `ok` for `validate_case` is a defect of its own and goes to the lead.

## Addendum 1: results (2026-12-22)

Written by Claude Opus 5.6 (`claude-opus-5-6`). Nothing above this addendum is changed but by amendment 1. Release profile, Windows, a shared machine with the processor at 100 %.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| K1 | 0 differ | annulus 0 of 475517, sector 0 of 81127 | yes |
| K2 | 0 differ | annulus 0 of 377597, sector 0 of 64247 | yes |
| K3 | 0 differ | laminar 0 of 475517, SST 0 of 377597 | yes |
| K4 | more than 0 | no key: 53061 (laminar), 43026 (SST); momentum alone 43039; k and omega alone 43049 | yes |
| D1 | `2.15e-2` | `4.8245e-3` (`I = 0.01`), `4.5299e-3` (`I = 0.02`) | yes |
| D2 | above `2.15e-2` | `4.8517e-2` | yes |
| D3 | `2.15e-2` | `4.8951e-3` | yes |
| U1; U2 | `1e-10`; at least `1e-5` | `1.32e-14`; `1.258e-4` | yes |
| W1 | 4 of 36, each naming the key | 4 of 36, the expected ones | yes |
| W2 | 0, 1, 0 | 0, 1, 0 | yes |
| W3 | as registered | code, severity, path and fix as registered; **two errors `MG002`** | **no** |
| W3 of amendment 1 | the errors of the case without a coupling | the same two; none left of `SV303` with the fix | yes |
| R | 10 of 10 | 10 of 10, on the key's line | yes |
| H | equal; different | 4547721197031447665 for none and `"lagged"`, 17905624522901181870 for `"implicit"`; the text has no key | yes |
| I | 0 removed or changed, 1 added | 1 added (`case:solver.periodic_partner`), and the counts of the file and of the page | yes |
| X | 0 failed | 1195 passed and 2 failed in the one run, both in `runner_w47b`, see below; no existing file edited | see below |
| BH | pass | pass, unedited | yes |
| Q | clean | rustfmt, clippy clean; 410 patches and the two new ones apply | yes |

**`runner_w47b`.** `s1_concurrency_never_exceeds_max_runs` ("the queue never filled both slots") and `s9_memory_and_thread_budget_refusals_are_located` failed. They time short cavity runs of the runner, which do not read
the key. Two repeats failed in one other test each (`s8`, `s4b`). The test program of d6a34d0b1 and the one of this branch were then run in turn, five times each: the base failed in 4 of 5 and this branch in 4 of 5, all in `s1` and `s9`. One more run of this
branch on one thread failed in `s4c`. So the failures come with the load of the machine and not with this change; the hosted gate decides.

**Mutations**, four of four caught: MU1 K1 (53061 values), D1 (`4.8517e-2`) and K2; MU2 K2 (43039) and U1 (`1.258e-4`); MU3 W1, W2 and W3; MU4 W1. MU1 and MU3 are committed as patches.

**What is left of F-1263.** Its aim is met by this key: `new_level` from the case file, with the bits of the run made with `set_option`, refused by name with the models that lack it, bits and hash kept, an additive row. The key has another
name and place (`solver.periodic_partner`, not `turbulence.periodic_seam.partner`), and two uses stay with the library: k and omega at the new level in a steady run, and one half without the other. No run has asked for either, so no item is proposed.

**A finding outside this work.** `validate_case` calls every sector pair of the generator not `ok`, because the wrap patches are empty at angle 0 (amendment 1). It is proposed as a follow-up.

**Not proven.** The accuracy of a sub-iterated SST rotor on a sector: T shows equal bits with the library only.

Size (actual): done; 0; 0; 0; 350000

Decision: **done** for F-1253. Each clause of the acceptance is met; the one row that missed had a defective set-up and is met as corrected by amendment 1.

### For the lead: roadmap entries

> status: done

> ADR 1318, 2026-12-22, done: solver.periodic_partner = implicit (default lagged) selects the implicit rotational periodic partner of ADR 0664 and, with k_omega_sst, the new-level k and omega of ADR 1302. With the coupling keys of ADR 1314 a light rotor on the 60 degree sector meets ADR 1283's decay limit from the case file alone: 4.82e-3 (I = 0.01) and 4.53e-3 (I = 0.02) against 2.15e-2, 4.85e-2 without the key. The key equals the library settings bit for bit, laminar and SST, annulus and sector, 10 steps. A solved motion with implicit coupling on a sector pair without the key gets the warning SV303, which names the key (4 of 36 combinations, the right ones). 10 of 10 wrong uses are refused at the key. Cases without the key keep hash and text; baseline_hashes unedited. The key also covers the follow-up periodic-partner-case-key of ADR 1302. Row W3 was corrected by an amendment: validate_case gives two MG002 errors for the generator's sector pair, with or without a coupling.

> Follow-up `validate-sector-wrap-patches`: Every limit not stated here is registered in the ADR before the run. validate_case gives no MG002 for the patches sliding_wrap_a and sliding_wrap_b of a sliding sector pair, which hold no faces at the start angle and get them as the rotor turns; a sector case that rcfd validate accepts is ok, from the generator and from a named pair of a mesh file; an empty patch or region that no sliding pair owns still gives MG002; no other diagnostic of the seeded cases of ADR 1077 changes.

The same entries are in `docs/roadmap/proposals/1318-F-1253.json`.
