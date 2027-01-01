# ADR 1854: F-1798 registration: restart files that hold scalars

- Status: registered 2027-01-01, before any code of F-1798
- Item: F-1798
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`
- Branch `f1798-restart-with-scalars`, on top of `f1803-transport-without-mass-error` (6e48f7142)

Size (agent): small, one pull request

Brief: [docs/adr/briefs/f1798-restart-with-scalars.md](briefs/f1798-restart-with-scalars.md)

## What is missing

A steady run with a turbulence model and a scalar or species writes no restart file ("this run cannot be restarted"). A laminar one writes a file without the scalars and starts them anew (ADR 1395), and writes none if only the start sets the level of a scalar. So a stopped run of hours is lost, or has to transport its scalars again. The temperature of a turbulent run is in the file since F-1796 (ADR 1852, rows S1 and S2).

## Design

- **D1.** A key `restart.hold_scalars`, default `false`: every file and every refusal as before. With `true` a steady `simple` or `simplec` run, laminar or with a turbulence model that has a restart file, writes the cell values of each scalar and species to its file, and reads them when it continues.
- **D2.** Why a key, and not simply the better file: tests on main fix the present behaviour, laminar (`laminar_restart_f1317.rs`: `r1a`, `r1b`, `sk1`) and turbulent (`turbulent_restart_f1314.rs`: `r1`). Whether the default should become `true`, with those tests changed, is a question for the maintainer.
- **D3.** Sections `scalar.<name>`, and `scalar_mean.<name>` for a scalar whose level is the mean of its start (ADR 1395 level "start"; F-1330): that mean is read from the first field, so a continued run would otherwise take another one in the last digits. Everything else a sweep reads, it computes anew in each iteration from fields that the file has.
- **D4.** With the key, the refusal for a scalar without a level goes, since its level is in the file.
- **D5.** A file without these sections still starts the run: the scalars start from their initial values, with the warning `restart_state_missing`. So a dye can be added to a settled flow.
- **D6.** `restart.from` takes the scalars also into a run in time on the same mesh (F-1620), and onto another mesh with the transfer of `restart.method`, as the temperature.
- **D7.** Still refused: turbulent runs with chemistry, and runs in time with scalars. The message for turbulent runs with scalars names the key.

- **D8.** (Wish of the lead, before any run.) Most people learn of the key only when a file lacks the scalars. So each message that says so names it: the warning of the run that writes such a file, the warning of the run that continues from one, and the message of a run that writes none for want of the key. A turbulent run said this so far only when it was stopped; with scalars it now says it once at its end, however it ends. Row R2.

## Checks

"Bits" means: a run of 2n iterations against one that stops after n, writes its file and is continued from it for n by a new simulation; velocity, pressure, flux, turbulence fields, temperature and all scalars are equal in every bit.

| Row | Check | Limit | Source of the limit | Expected | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | key left out against `false`: case hash, written case, file | equal bytes | default unchanged | equal | exact | unchanged default output |
| B1 | bits, turbulent channel with `k_omega_sst` and with `k_epsilon`, `simplec`: a scalar by diffusivity, one by Schmidt number with a source, an algebraic one, a species | equal bits | ADR 1383, same row for the flow | equal | exact | code verification |
| B2 | B1 with the temperature of F-1796 beside them (`k_omega_sst`) | equal bits | as B1 | equal | exact | code verification |
| B3 | bits, laminar: scalar with fixed values; closed cavity with a linear sink; closed cavity where only the start sets the level; closed cavity with chemistry | equal bits | ADR 1395, rows for the other states | equal | exact | code verification |
| J1 | laminar channel: the scalar joins a settled flow from a file without it, against a run that had it from the start, both to residuals below 1e-10 | 1e-8 of the largest value; the warning names the scalars | row SK1 of ADR 1395 | 1e-10 | 100 | code verification |
| T1 | a steady file into `piso` on the same mesh: scalars before the first step | bits of the file | D6 | equal | exact | code verification |
| T2 | a laminar file onto a mesh of half the cell size, scalar between 0 and 1: lowest and highest value; a uniform scalar | within 0 and 1 to 1e-12; uniform to 1e-12 | the limited transfer makes no new extreme | 1e-15 | 1000 | code verification |
| N1 | a file whose `scalar.<name>` has a wrong length | an error that names the section, the run unchanged | ADR 1395 row N2 | | not stated | code verification (behaviour) |
| R1 | D7: both refusals; the turbulent one without the key names it | as said | D7 | | not stated | code verification (behaviour) |
| R2 | D8: laminar file without scalars, written and continued, also into a run in time; laminar and turbulent run that writes none, by the driver of `rcfd run` | each message names `restart.hold_scalars` | D8 | | not stated | code verification (behaviour) |
| U1 | all tests and `baseline_hashes` that exist | unedited, green | | green | not stated | unchanged default output |

**Planted fault.** The mean of the start is not written: B3 (only the start sets the level) must fail, or, if the two means agree to the last bit there, a second one in which the values are not restored: B1 must fail.

**Decision rule.** Done when every row holds. A miss of A1, B1 or U1: nothing is merged. Another miss: that case stays refused with the key, and the item is partial. No limit changes after a run.

**Not covered:** the radiation of the P1 model, electric potential and two-way particles, which a file still names as not held.

## Sources

None outside the repository: ADR 1383, ADR 1395, ADR 1701, ADR 1852.
