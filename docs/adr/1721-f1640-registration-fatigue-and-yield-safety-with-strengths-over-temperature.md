# ADR 1721: F-1640 registration: fatigue and yield safety with strengths over temperature

Status: **REGISTERED 2026-12-28, written before any code of F-1640 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1640-strength-over-temperature](briefs/f1640-strength-over-temperature.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 4925398b9, the branch of F-1632 (with F-1628 and F-1633) merged with that of F-1575; none of them is on main yet.

Size (agent): done; 0; 0; 0; 300000

Read: the files of the brief's reading list, and in `solid_case.rs` the setup, run, report and `.vtu` of `[fatigue]`.

## Design

- **D1, the tables.** `[temperature.materials.<name>]` takes four more columns over its `temperatures`: `fatigue_strength`, `endurance`, `ultimate_strength` and `yield_strength`, linear between the entries. As with `conductivity`, one value without `temperatures` is constant.
- **D2, number and table.** The number in `[fatigue]` stays valid and holds for every material without the column, at every temperature. The column takes its place for its material. A number is required unless every material has the column; a number that no material uses is refused, and so is a column that the mean-stress rule does not use (`ultimate_strength` belongs to `goodman` and `gerber`). A number `endurance` is refused for a material with a `fatigue_strength` table of more than one temperature and no `endurance` column: the limit is a floor under the curve, so a constant one would hide the fall of the strength. The exponent stays one number.
- **D3, the states.** A state of `[fatigue.states]` may name `temperature`: it then has the temperature field of the case and its heat stress. A state that does not name it lies at `reference` everywhere, without heat stress, with the properties at `reference`. So with the field in both states the heat stress is in the mean alone; with the field in one state, half of its change is mean and half is amplitude. The mean and amplitude come from whole states as in D3 of ADR 1709. Refused: `[temperature]` in no state; a load with the name `temperature` beside the table; `[temperature]` with `mean_loads` and `alternating_loads`, as today.
- **D4, one strength for two temperatures.** A pair of states gives a node two temperatures, and the node passes everything between them. Each strength is the smallest value of its table from the one temperature to the other, ends included. For a strength that falls with temperature this is the value of the hotter state. Why not the hotter state always: a table may rise (some steels gain strength before they lose it), and then the hotter value is the unsafe one. Why not a refusal: start and stop of a hot part is the usual case, and the smallest value on the way is never on the unsafe side of the tables. The report gives the temperature at which the fatigue strength was taken. What this does not make of it is a law for thermo-mechanical fatigue: see "Not covered".
- **D5, the range.** Before any solve of a state, every node of a material with `temperatures` is looked at, in every state. A temperature outside the table is refused at `temperature.materials.<name>.temperatures` with the node, its place, its temperature and the state. Nothing is extrapolated.
- **D6, a node of two materials.** Joined materials with different properties are refused by the average at the nodes, as today. Where two entries of `[materials]` with equal elastic data meet, the node takes the smaller of each strength.
- **D7, the worst pair.** With one strength for all pairs the order is that of D5 of ADR 1709. Where two pairs have different strengths, the worst is that with the shorter life, and with equal lives that with the larger amplitude after the correction. The safety factor is the smallest over all pairs, as before.
- **D8, yield.** With `[temperature]` and a yield strength for every material (column, or the number that `soderberg` takes), each state gives at each node the yield strength at the temperature of that state over the von Mises stress. The smallest over the states is the safety against yield. A column in some materials only, without a number, is refused at the material that lacks it. The stress is linear elastic: a value below 1 says that the node yields, not by how much.
- **D9, the `.vtu`.** With `[temperature]` the point array `temperature`, the field of the case, as in a static run. With `fields = true` also `safety_factor` as today (it needs `design_life`) and `yield_safety_factor`. A node without stress has `inf`, as `life` has.
- **D10, the report.** With `[temperature]`: the entry `temperature` of ADR 1669. `largest_damage` and `smallest_safety_factor` gain `temperature`, where the fatigue strength was taken, `fatigue_strength` and, as used, `endurance` and `ultimate_strength` or `yield_strength`; the second also `strength_at_design_life`, the amplitude that the curve allows there without a mean stress. `smallest_yield_safety_factor` has `node`, `position`, `safety_factor`, `state`, `temperature`, `yield_strength` and `von_mises`. Without `[temperature]` nothing changes.
- **D11, the library.** `mat_table::smallest_between` gives the smallest value of a table between two temperatures and where it lies. `StatesFatigue::evaluate_with` takes the specification from a function of point and pair; `evaluate` is the same with one specification.
- **D12, no schema constant moves.** The columns are in `temperature_schema()`, which stands outside `schema()` and `intermediate_schema()`. No existing test holds its digest, so none of the constants of ADR 1709 moves again and no existing test is edited.

A yield safety without a temperature load: `uniform` equal to `reference`, with `yield_strength = [value]`.

## Closed forms

The curve is `sigma_a = sigma_f (2 N)^b`, `b` = -0.09, design life 1e6, `S = sigma_f (2e6)^b`. For amplitude `a` and mean `m >= 0` with Goodman the factor on the whole stress is `S/(a + S m/s_u)`.

- **A, weight on a bar.** Length 1, free sides, Poisson ratio 0, fixed at `x = 0`, pulled by `p` = 100 MPa at the end and by a body force `rho g` = 20 MPa per metre along `x`: `s = p + rho g (1 - x)`, 120 MPa at the root and 100 MPa at the end. Temperature 300 K at the root to 500 K at the end, no expansion. `sigma_f` 900 to 500 MPa, `s_u` 600 to 400 MPa, `s_y` 400 to 250 MPa. States: without load, with load, both at the field. `a = m = s/2`. Root: S = 243.9 MPa, factor 2.89, yield 3.33. End: S = 135.5 MPa, factor 2.02, yield 2.50. The largest stress is at the root and the weakest place at the end.
- **B, a restrained bar.** Both ends held along `x`, sides free, Poisson ratio 0, cooled from `reference` 300 K to 250 K everywhere, expansion 1e-5 per K, `E` 2.0e11 Pa at 200 K to 1.8e11 Pa at 400 K: heat stress `E(250) 1e-5 50` = 97.5 MPa. A body force adds `rho g (1/2 - x)`, at most 10 MPa, whatever `E` is. Field in both states: `a = |s_b|/2`, `m = 97.5 + s_b/2`. Field in one state: the difference has the 97.5 MPa too.
- **C, a strength with a dip.** A bar without weight, `reference` 300 K, field 500 K, `sigma_f` 900, 600, 800 MPa at 300, 400, 500 K, no expansion, the field in one state: the strength of the pair is 600 MPa, taken at 400 K; neither end of the way has it.

Tet10 elements hold the quadratic displacement and the linear stress of A and B exactly.

## Checks

New files `crates/rcfd-api/tests/solid_case_strength_temperature_f1640.rs` and `crates/rcfd-fem/tests/strength_temperature_f1640.rs`.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A safety factor and yield safety at every node against the closed form; weakest node at the end, largest stress at the root; temperature and strengths of the two report entries | 1e-8 relative; the place; 1e-9 relative | closed form, exact in the elements; rounding of the solve | 1e-11 | 1000 | closed form |
| A2 the same with the temperature from the case's own heat solution (300 and 500 K given at the ends) | 1e-8 relative | as A; a linear field is exact in the elements | 1e-11 | 1000 | closed form |
| B the restrained bar, field in both states and in one: safety factor and yield safety at every node | 1e-8 relative | closed form | 1e-11 | 1000 | closed form |
| C the dip: strength 600 MPa at 400 K, safety factor | 1e-9 relative | D4 | 1e-12 | 1000 | closed form |
| D constant tables (two equal values, and one value without `temperatures`) against the numbers: every array of the `.vtu` and every entry of the report | the same bits | brief, point 1 | equal | exact | code verification |
| E numbers with `uniform` = `reference` against the case without `[temperature]`: life, damage rate, safety factor | the same bits | D2, D3 | equal | exact | code verification |
| F the refusals of D2, D3, D5 and D8, that of D5 with node, temperature and state in its text | an error at the key with its line | D2, D3, D5, D8 | met | exact | input refusal |
| G the names of the arrays and of the entries, with and without `fields` | as in D9, D10 | D9, D10 | met | exact | code verification |
| H `smallest_between` on a falling, a rising and a dipped table, both ways, at one temperature and outside | the value and the place; an error outside | D4 | equal | exact | code verification |
| I `evaluate_with` with one specification against `evaluate`; two pairs with different strengths, the smaller amplitude with the shorter life | the same bits; the pair | D7 | equal | exact | code verification |
| J every existing test, unedited but for the six constants of ADR 1709 | 0 failed | D12 | 0 | exact | unchanged default output |

Mutation: every strength is taken at `reference`. A must fail. Committed as a patch.

## Decision rule

**done** when A to J hold in the pull request on every system it runs on and the mutation is caught; **partial** otherwise.

## Not covered

- Contact, preload and friction together with fatigue: the states are linear solves, and `[nonlinear]` beside `[fatigue.states]` stays refused. A part that is carried through a contact, such as a pin in a bore, needs that first.
- Thermo-mechanical fatigue: the phase between temperature and stress, creep, relaxation and the time at temperature. The strengths have to be those after the time at temperature that the part sees.
- An exponent of the curve that depends on temperature, and curves other than Basquin's.
- More than one temperature field per case: two states have the same field, or one of them lies at `reference`.
- The estimate of memory and time of F-1632 does not count the heat solution of the case.

For the lead: roadmap entries

- F-1640: the proposal is `docs/roadmap/proposals/1721-F-1640.json`; its status holds only after A to J and the mutation have run.
- Follow-up F-1641, by ADR 1722: the estimate of F-1632 counts the heat solution.

## Amendment 1 (2026-12-28, before any run of a check)

- D4: where several temperatures of the way have the same smallest value, the report names the hottest. So the order of the two states does not matter, and a table of one constant value names the temperature that a number does (check D). H checks it.
- D5: the look at the nodes also holds for a table that has elastic columns alone. Inside an element the quadratic functions can leave the range of the nodes a little; the solver refuses that as in a static run, with the element.

## Amendment 2 (2026-12-28, before any run of a check, on the lead's request)

A data sheet gives the strength at a number of cycles. Written as `sigma_f` it would give a wrong safety without a word.

- **D13, the cycles of the column.** `fatigue_strength_cycles` in `[temperature.materials.<name>]` says at how many cycles `N` the column `fatigue_strength` holds. Each entry `S` is then read as `sigma_f = S / (2 N)^b` with the exponent `b` of the case. Without the key the column is `sigma_f`, as registered. `N` counts full cycles, not reversals; one cycle is two reversals, hence `2 N`. With `S` = 100 MPa at `N` = 1e7 and `b` = -0.09, `(2e7)^-0.09` = 0.220246 and `sigma_f` = 454.0 MPa. Refused: a value that is not above 0 and finite, and the key without the column. The key belongs to the table alone; the number in `[fatigue]` stays `sigma_f`.
- **D10, changed.** The report entry of the fatigue strength is named `sigma_f`, not `fatigue_strength`, so that it is not taken for the entry of the file. With `design_life`, `largest_damage` has `strength_at_design_life` too.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| K a file with strengths at `N` = 5e8 against the same file with `sigma_f` converted by hand, design life 1e6: every array of the `.vtu`, the numbers of the two report entries | 1e-12 relative | D13 | 1e-15 | 1000 | code verification |
| L the design life equal to `N`, a bar pulled and pushed by the same stress: the safety factor is the entry of the table at the temperature of the node over the stress amplitude; `strength_at_design_life` is that entry | 1e-9 relative | closed form | 1e-12 | 1000 | closed form |
| M the refusals of D13 | an error at the key with its line | D13 | met | exact | input refusal |

They join the decision rule. Follow-up: F-1641, by ADR 1722, the estimate of memory and time counts the heat solution.

## Results 1 (2026-12-28, Windows, hosted run 52225773937, only the two new test files)

I holds. H and the nine tests of the case file failed, for three causes. No limit was changed.

- **H, a fault of the code.** `smallest_between` took the smaller and the larger of the two temperatures first. Of a NaN and a number both are the number, so a NaN temperature was passed over and the strength at the other one returned, where the check wants a refusal. Both ends are now looked up as given. In a case file no NaN could reach it: a field file with one is refused, and D5 refuses one at a node of a table.
- **A to E, G, K, L, a fault of the tests.** The harness gave a folder for the results that it had not made. The library writes into a folder that exists; `rcfd solid --out` makes it.
- **F and M, a wrong expectation of the test.** `fatigue_strength_cycles = inf` is refused at its key and line, but by the schema, as "expected number". The test now expects that text.

The case texts were then run once on the maintainer's machine with `rcfd solid` built from the corrected branch, to see that the next hosted run shows results. Largest relative errors there: A and A2 1.1e-14, B 2.9e-15, C 1.2e-14, K 0, L 1.1e-14; D and E equal; every refusal of F and M at its key and line; G as registered. This is no substitute for the hosted run, which decides.

## Results 2 (2026-12-28, Windows, hosted run 52228496235, only the two new test files)

Every test passed.

| Check | Largest measured | Limit | Holds |
| --- | --- | --- | --- |
| A, A2 | safety 1.1e-14, yield 1.1e-14, report entries 6.4e-15, temperature 1.6e-16; weakest node at the end, largest stress at the root | 1e-8; 1e-9 | yes |
| B field in both states; in one | safety 2.0e-15, yield 2.1e-15; safety 2.8e-15, yield 2.9e-15 | 1e-8 | yes |
| C | 1.1e-14; 600 MPa at 400 K | 1e-9 | yes |
| D, E | the same bits | exact | yes |
| F, G, H, I, M | met | exact | yes |
| K | 0 in every array and entry | 1e-12 | yes |
| L | safety 1.1e-14, strength 1.9e-16 | 1e-9 | yes |

A to I and K to M hold on Windows. J and the mutation have not run, so the item stays partial.

## Results 3 (2026-12-28, Windows, hosted run 52230854189, 88 test files by name)

The run took 72 older test files, those that a solid case can touch, and the 16 new ones of this and the neighbouring items, on a branch that holds all of them (F-1575, F-1628, F-1633, F-1632 and F-1640). Of the older files 332 tests passed, 54 are ignored in the source and 6 failed. All six are tests of the digests of the schemas, in the files named under "Existing tests that move" of ADR 1709. They give the values that were computed for them before the run: 0x97a7a9f41773c9c4 in four files, 0x64f24c118316fc6e in `solid_keys_in_schema_f1074.rs` and 0x579a57de96076cc6 in `solid_case_random_fatigue_f605.rs`. No other test failed.

| Check | Measured | Limit | Holds |
| --- | --- | --- | --- |
| J | 0 failed beside the six constants of ADR 1709, in 72 files | 0 failed, every existing test | for these files; the others have not run |
| Mutation (`solid_case_strength_temperature_f1640.mutation.patch`) | `a_the_weakest_place_is_not_that_of_the_largest_stress` fails | must fail | yes |

A to I and K to M held in this run again. The item stays partial until the whole list has run in the pull request.

## Results 4 (2026-12-28, Windows, hosted run 52244283171): beside contacts and preloads

The trial merge with contacts, preloads and F-1645 (466ed6257) ran 67 test files by name, those of this item and of F-1575 among them. 323 tests passed, 35 are ignored in the source and 6 failed, the digests of the schemas with the values that ADR 1726 computed. J stays open for the files that no run has named.

## Amendment 3 (2026-12-30, by F-1665): different materials at a node are judged each on its own

D6 says that joined materials with different properties are refused by the average at the nodes. From F-1665 on, registered in [ADR 1747](1747-f1665-registration-fatigue-at-a-node-where-two-materials-meet.md), each material at such a node is judged with its own stress and its own strengths, and the node shows the lower of both. The rule for two entries with equal elastic data stays: the smaller of each strength. No check and no limit of this ADR changes.
