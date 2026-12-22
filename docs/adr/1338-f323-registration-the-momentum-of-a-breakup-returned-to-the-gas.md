# ADR 1338: F-323 registration: the momentum of a droplet breakup returned to the gas

Status: **REGISTERED 2026-12-22, written before any code of this ADR and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/audit-gaps-1222.md` ([the brief](briefs/audit-gaps-1222.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `audit-gaps-1222`, base 7e7b98342, scratch folder
`E:/projects/cfd/w49i-work/audit-gaps-scratch`.

Size (agent): done; 0; 0; 0; 60000

## What is missing

F-323 asks: "Vapour mass, heat and momentum from evaporating and breaking-up parcels are returned to the gas, conserved to 1e-10 relative; the
evaporation and breakup models may be used with the particle exchange record." The normal velocity that a TAB breakup gives a parcel changes
its momentum, and [ADR 0230](0230-f323-registration-droplet-feedback-and-exchange-record.md) D5 books that as `breakup_impulse`, without a counterpart in the gas.

ADR 0230 Q2 offered (a) this residual, taken on the maintainer's standing instruction, (b) the charge to the gas of the cell, (c) two parcels per
breakup. Here (b) is added as a choice of the caller; (a) stays the default, so no result changes.

## Design

**D1.** `Tracker::return_breakup_momentum(on)`, off by default, a setting of the tracker that acts on the record of `enable_droplet_exchange`. When on, the
momentum `m dv` of a breakup is subtracted from `Coupling::impulse` of the cell where the sub-step started, the cell that gets the drag and
the vapour of that sub-step (ADR 0230 D3), and `breakup_impulse` stays zero. `sources` and `droplet_sources` need no change.

**D2.** The parcels do not see it: the record is still an observation.

**D3. The energy is not charged.** The kinetic energy of the normal velocity comes from the drop's own oscillation (the source's eqs. 18 to 22), not from
the gas, and stays in `breakup_energy`. The acceptance asks for mass, heat and momentum. A carrier that solves for total energy with this momentum source sees its internal
energy change by `-u . dj` per breakup, which is zero only where the gas velocity is along the relative velocity.

**D4.** The price named in ADR 0230 Q2 stands: a parcel takes one random direction, so the gas gets a random side force whose mean is zero. That is why it is an opt-in.

**No case key.** The acceptance does not ask for one and neither did ADR 0230. The case path of F-326 keeps the residual.

## Checks

New test file `crates/rcfd-particles/tests/breakup_momentum_f323.rs`. The spray is scenario SP of ADR 0224 as ADR 0230's DX6 runs it: 160 parcels, evaporation, TAB breakup, 300 steps.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1 | the spray, setting on, after every step: parcel momentum + `S(impulse)` + `S(vapour_impulse)` - gravity - walls = injected, with no breakup term | <= 1e-10 of the largest term | the acceptance | 1e-15 | 1e5 | code verification |
| R2 | the same run: mass, and energy as in ADR 0230 (with `breakup_energy`) | <= 1e-10 each | the acceptance | 1e-15 | 1e5 | code verification |
| R3 | the same run: breakups; `breakup_impulse` | >= 80; zero bit for bit | ADR 0230 DX6; D1 | 80; 0 | exact | code verification |
| R4 | one breakup without drag (ADR 0230 BX1): the cell's `impulse` against `-m v` of the parcel, and `droplet_sources` momentum times volume and time | <= 1e-12 relative | round-off, as BX1 | 1e-16 | 1e3 | code verification |
| R5 | a breakup in a mesh of 8 cells: the momentum is in the cell where the sub-step started, the others zero | bit for bit | D1 | holds | exact | code verification |
| R6 | parcels of the spray with the setting on against off (`fingerprint`) | equal | D2 | equal | exact | unchanged default output |
| R7 | `S(impulse)` on minus off, against `-breakup_impulse` off | <= 1e-10 of the drag impulse | D1 | 1e-15 | 1e5 | code verification |
| N1 | negative control: setting off, R1's sum | >= 1e-5 | ADR 0230 (1.45e-3 of the drag impulse) | 1e-4 to 1e-3 | 10 | code verification |
| DF | the existing tests of `rcfd-particles` and `droplet_feedback_f326` of `rcfd-api`, unedited | pass | defaults | pass | exact | unchanged default output |
| M1 | mutation: the sign of the charge turned, committed as `breakup_momentum_f323.mutation.patch` | R1 fails | the rules | caught | exact | code verification |
| Q | `rustfmt --check`, clippy of `rcfd-particles` with `-D warnings`, `docs_site`, `process_report.py --check` | clean but for generated pages | the rules | clean | exact | code verification |

**Decision rule.** F-323 is done if R1 to R7, N1, DF and M1 hold; partial otherwise.

**Not covered**: a flow solver that uses the setting; a case key; the energy (D3); whether the random side force does harm in a spray with few parcels.

## Addendum 1: results (2026-12-22)

| Id | Limit | Measured | Met |
|---|---|---|---|
| R1 | 1e-10 | worst of 300 steps 2.69e-15 | yes |
| R2 | 1e-10 each | mass 8.8e-16, energy 9.8e-16 | yes |
| R3 | >= 80; zero | 80 breakups; `breakup_impulse` zero bit for bit | yes |
| R4 | 1e-12 | impulse 0, source 7.4e-17 | yes |
| R5 | bit for bit | the cell of the breakup holds it, the other seven are zero | yes |
| R6 | equal | equal | yes |
| R7 | 1e-10 | 3.3e-17 | yes |
| N1 | >= 1e-5 | 1.451e-3 without the setting | yes |
| DF | pass | every test of `rcfd-particles` that is not ignored passes, `droplet_feedback_f326` 6 of 6 (5 ignored, as before) | yes |
| M1 | R1 fails | 0.23 | yes |
| Q | clean | rustfmt, clippy and `docs_site` clean; `process_report.py --check` names only `docs/adr/index.md` (generated) | yes |

`docs/particles.md` describes the setting. No existing test was edited; the default booking is the old code path.

Size (agent), actual: done; 0; 0; 0; about 40000

**Decision by the rule: done.** R1 to R7, N1, DF and M1 hold.

## For the lead: roadmap entries

Status proposed: F-323 done, gap removed. The proposal is `docs/roadmap/proposals/1338-F-323.json`. Option (a) of ADR 0230 Q2 stays the default: it was the lead's choice under the standing instruction of
2026-11-11 (ADR 0230 D5), not an answer the maintainer gave to Q2. The lead confirmed on 2026-12-22 that an opt-in is enough for "returned to the gas".

> ADR 1338, 2026-12-22, done: Tracker::return_breakup_momentum(true) gives the momentum of each TAB breakup to the gas of its cell; in the spray of ADR 0224 (160 parcels, 80 breakups, evaporation) liquid and gas conserve momentum to 2.7e-15 without a residual term, mass to 8.8e-16. Off by default, results unchanged; library only, no case key, so the F-326 case path keeps the residual (1.45e-3 of the largest momentum term in that spray). The kinetic energy of a breakup comes from the drop's oscillation and stays in breakup_energy.
