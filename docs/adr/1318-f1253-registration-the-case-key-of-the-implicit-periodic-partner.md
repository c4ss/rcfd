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
