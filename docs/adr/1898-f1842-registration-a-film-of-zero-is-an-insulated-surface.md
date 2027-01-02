# ADR 1898: F-1842 registration: a film of zero is an insulated surface, and a refused boundary is named

Status: **REGISTERED 2027-01-02, written before any code of F-1842 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under version 10 of the [agent rules](../process/agent-rules.md). The brief is the lead's message of 2027-01-02.

Size (agent): done; 0; 0; 0; 90000

## The complaint

In a solid case `film_coefficient = 0` on a boundary of `[temperature]` is refused with "temperature: 0 is not positive and finite", at the line of `[temperature]`. Nothing says which boundary or which key.

## Cause, read on main at df8653b17

The value is looked at in `Conduction::solve` only (`rcfd-fem`, `conduction.rs`), which knows neither the case file nor the name of the boundary. `solve_heat` puts every such refusal at `temperature`. The same holds for `temperature`, `flux` and `gas_temperature` of a boundary when they are not finite, and for two different temperatures on a node that two surfaces share. `uniform` and `reference` that are not finite are refused there too, by the load. The table has no emissivity; the resistance of a contact is already refused at its key.

## Design

1. **0 is taken.** A film passes `h (T_gas - T)`. With `h = 0` it adds nothing to the matrix or the right side, so the surface is insulated, as one without a boundary.
   Such a film does not fix the level of the temperature, and its gas temperature does not enter the first guess: the solution is then the one without the boundary, bit for bit. A part that has only films of 0 and fluxes is refused as before, and the message says that a film of 0 fixes no level.
2. **The check of the case file** refuses at the key of the boundary, with its line and with what to write instead: a film coefficient that is negative or not finite; a `temperature`, `flux` or `gas_temperature` that is not finite; `uniform` and `reference` likewise.
3. **Two temperatures on one node**: the message names both surface sets and both temperatures. Its key stays `temperature`, where an existing test looks for the words.

No default changes, and a case that ran keeps its bits: only values that were refused take another way.

## Checks

All are of the kind code verification. The limits are exact; their source is the lead's brief.

| Row | Check | Limit |
|---|---|---|
| Z1 | a bar with a hot end, a cold film and a side film of 0, against the same without the side film: every temperature, every heat and the stress of the case | equal bits; the heat of the side film is 0 |
| Z2 | a bar with a flux and a film of 0 only | refused, and the message names the film of 0 |
| Z3 | film -5, infinite film, infinite gas temperature, infinite flux, infinite temperature, infinite `uniform` and `reference` | one refusal each, at the key and the line of the key |
| Z4 | the words for a negative film | say what to write instead, 0 for an insulated surface included |
| Z5 | two temperatures on the edge that two surfaces share | the message has both surface sets and both values |

**Planted fault:** a film of 0 counts as one that fixes the level. Z2 must fail.

## Not covered

A film that varies over its surface; a film of 0 in a run of heat in time, which the table does not have.

## Addendum 1 (2027-01-02, before the first run of the checks): what is not finite was named already

A try with the program of main shows that the schema refuses `inf` and `nan` at the key and the line of the boundary ("expected number, got null"), for the film, the gas temperature, the flux, the temperature and the reference.
The sentence on them under "Cause" is wrong: only the film coefficient, at 0 and below, and the two temperatures on one node are refused at `temperature`. Point 2 of the design therefore needs the check of a negative film only. The rows of Z3 stay, since they hold either way.
