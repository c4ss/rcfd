# ADR 1674: F-1591 registration: the equilibrium of a cold, slightly rich gas is found

Status: **REGISTERED 2026-12-27, written before any code of F-1591 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1591-equilibrium-cold-rich.md` ([the brief](briefs/f1591-equilibrium-cold-rich.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 0; 60000

## The acceptance, as the lead gave it

> Slightly rich mixtures below about 600 K overflow with "singular equilibrium matrix". The same fallback [as in the engine calculator, see below], a new test (rich and lean, 300 to 600 K, against the state reached by cooling and against element balance), planted fault, states found before keep every bit, no edits of existing tests.

## What is wrong

`equilibrium_tp` starts its Newton iteration in `ln n` from equal amounts of all species. For a mixture with a little less oxygen than complete combustion needs, at low temperature, the first steps overshoot: the amounts of CO, H and H2 grow beyond the range of a double, the matrix gets a NaN, and the caller sees "singular equilibrium matrix". A few states end in "did not converge in 400 iterations" instead.

**Known before this registration.** The fault was found in the engine calculator, a program outside this repository that holds a copy of `equil.rs`, and repaired there. That copy was run on the gas of the checks below: 13 air ratios from 0.7 to 2, 4 pressures, 7 temperatures from 300 to 600 K. From the fixed start it failed only at air ratios 0.8 to 0.99, there in most states. With the fallback all 364 states were found, elements kept to 1.9e-13 and mass action to 8.5e-14. So the checks are expected to pass; the limits come from the tolerance table, not from these numbers.

## Design

**D1, the fallback.** Only when the fixed start fails, the state is reached by cooling: the equilibrium at 3000 K from the fixed start, then down in steps of 100 K, each start being the state before. A step that fails is halved; below 1 K the search ends. Above 3000 K nothing is tried. When the fallback fails too, the first error is returned unchanged.

**D2, why the result does not depend on the way.** At fixed T and p the Gibbs energy of an ideal-gas mixture, over RT, is `G(n) = sum n_k (c_k + ln(n_k / N))` with `N = sum n_k`. Its second derivative is `delta_kl / n_k - 1 / N`. By the Cauchy-Schwarz inequality `sum v_k^2 / n_k >= (sum v_k)^2 / N`, with equality only for `v` proportional to `n`. Such a `v` changes the element totals, so it is not allowed. `G` is therefore strictly convex on the allowed states and has one minimum. Both ways solve the same equations to the same stop.

**D3, bits.** `equilibrium_tp` returns the result of the fixed start whenever that succeeds, so every state found before keeps its bits.

**D4, callers, from the code.**

- `Constraint::TP` and `Constraint::UV` take the fallback, because they call `equilibrium_tp`.
- `mixfrac::hp_equilibrium` reads a failure below the root as "below the root". Now it gets a negative residual there and takes the same branch. A table that was built before keeps its bits.
- `Constraint::HP` starts its search at 250 K through the inner function and does **not** take the fallback. See "Not covered".

## Checks

The gas is a toy with constant heat capacities and round, invented constants near those of burnt gas: CO2, H2O, CO, H2, O2, N2, OH, H, O, NO. States: air ratio 0.7, 0.8, 0.87, 0.9, 0.92, 0.95, 0.99, 0.999, 1, 1.01, 1.1, 1.5, 2; pressure 0.2, 1, 10, 500 bar; 300 to 600 K in steps of 50. Fuel `C H1.85`.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| C1 | every state is found, and the elements C, H, O, N are kept, relative | all 364; 1e-9 | acceptance; [tolerance table](../process/tolerances.md), closed form | 2e-13 | 5e3 | code verification |
| C2 | mass action of six independent reactions, `abs(sum nu mu / RT)`: with C1 this fixes the state, whatever the way | 1e-9 | tolerance table, closed form | 1e-13 | 1e4 | code verification |
| C3 | the state reached by cooling in steps of 10 K from 2500 K, another way than that of D1: largest relative difference of an amount | 1e-8 | tolerance table, two routes | 1e-12 | 1e4 | code verification |
| C4 | the fixed start alone: where it finds a state, `equilibrium_tp` gives equal bits; it fails in at least one state, or the test shows nothing | exact; 1 | acceptance | exact; about 120 | exact | unchanged default output |
| C5 | `Constraint::UV` from 300 K at air ratio 0.95: found, internal energy kept, relative to `abs(u0) + 2.5 R T0` | 1e-9 | tolerance table, closed form | 1e-12 | 1e3 | code verification |
| C6 | the existing tests of `rcfd-reactor`, unedited, and `baseline_hashes` | pass | acceptance, rule 3 | pass | exact | unchanged default output |

C1, C2 and C5 stand in `crates/rcfd-reactor/tests/f1591_cold_rich_equilibrium.rs`. C3 and C4 need the inner function and are unit tests in `equil.rs`.

**Planted fault,** committed as a patch beside the test file: the fallback is taken out. C1 must fail.

## Decision rule

**done** when C1 to C6 are met and the planted fault is caught; otherwise **partial**.

## Not covered

- **`Constraint::HP` of a rich gas.** The search for the temperature starts at 250 K from the fixed start, so it still ends in the same error. In the copy named above it failed for the toy gas at every tried air ratio from 0.7 to 0.99. HP is the default of `rcfd reactor` for an equilibrium and the start of its PSR. The fallback there would also change which way `mixfrac::hp_equilibrium` takes, and so possibly the last digits of tables that are built today. That is against "states found before keep every bit" and is proposed as its own item.
- Real thermodynamic data; condensed species; temperatures below 300 K beyond what C5 passes through.

## Open questions for the maintainer

None.

## Amendment 1 (2026-12-27, before any run of a check): fixed enthalpy too

The lead asked for the repair of `Constraint::HP` in the same pull request, and agreed to the design below. It replaces the first point of "Not covered". No limit above is moved.

**D5, HP.** The search for the temperature makes today's call first, and only when that fails takes `equilibrium_tp` with its fallback. Today a failed call ends the whole search, so an HP result that exists now never passes the new path. What the search carries on as its next start differs only after such a call.

**D6, mixture tables.** `mixfrac::hp_equilibrium` catches the error of HP and then finds the state by bisection. Rich points of a table exist today by that road, and the repaired HP would give them other last digits: in a scratch copy of both searches the temperatures differ by 2e-12 to 5e-9 K at air ratios 0.7 to 0.99. So `mixfrac` calls today's search, without any fallback, and only the public HP gets it. Today's search ends in one more TP solution at the temperature found. That one takes no fallback here either: a failure there also sends `mixfrac` to the bisection. The first version of this branch missed that.

**Who else catches such an error?** All callers of `equilibrium`, `equilibrium_tp` and `equilibrium_table` in the repository were read.

| Caller | What an error does today | With the fallback |
| --- | --- | --- |
| `case.rs`, the reactor types equilibrium and PSR | ends the case | the case runs |
| `equil.rs`, UV | ends the search | goes on; results of today never pass the new path |
| `mixfrac.rs`, HP | takes the bisection | unchanged by D6 |
| `mixfrac.rs`, TP, scan and bisection | reads the state as below the root | below the root the residual is negative and the branch is the same. A failure above the root misleads the search today, which then ends in an error, so no table exists whose bits could move |
| `mixfrac.rs`, TP at the root | ends the table | the table is built |
| `tests/combustion.rs`, `b7_ch4_air_equilibrium_table_report` | leaves the point out of its grid | a point left out today may join it. The test is not edited; it needs the GRI data and is skipped without them |

**Checks.** The mixtures and pressures are those of the first table; the reactants are CO, H2, O2 and N2 at 300 and 600 K: 104 states.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| C7 | HP: every state found; enthalpy kept, relative to `abs(h0) + 3.5 R T0` | all 104; 1e-10 | the search stops at 1e-9 K. With a heat capacity of the reacting gas up to 20 R that is `20e-9 / (3.5 * 300) = 2e-11` | 1e-11 | 10 | code verification |
| C8 | HP: elements kept; the state equals `equilibrium_tp` at its temperature | 1e-9; equal bits | tolerance table, closed form; exact | 2e-13 | 5e3 | code verification |
| C9 | HP: where the search without the fallback finds a state, equal bits; it fails in at least one | exact; 1 | acceptance | exact; about 55 | exact | unchanged default output |
| C10 | an equilibrium table over the 13 air ratios, streams of 300 K, 1 bar: equal to today's road, written out in the test with the fixed start everywhere; at least one rich point goes by the bisection | equal bits; 1 | acceptance | equal; 7 | exact | unchanged default output |
| C11 | UV, the same 104 states: found, internal energy kept, relative to `abs(u0) + 2.5 R T0` | all; 1e-10 | as C7, with `20e-9 / (2.5 * 300) = 3e-11` | 2e-13 | 500 | code verification |

UV has no gap of its own, because its search calls `equilibrium_tp`. C11 was run beforehand on the copy outside the repository: 104 found, 1.8e-13.

C7, C8 and C11 stand in `tests/f1591_hp_uv_equilibrium.rs`, C9 in `equil.rs`, C10 in `mixfrac.rs`. **Second planted fault,** a patch beside the new test file: the fallback taken out of HP. C7 must fail.

**Decision rule:** done when C1 to C11 are met and both planted faults are caught; otherwise partial.

## Addendum 1 (2026-12-27): first hosted unit tests, C3 missed

Run 52152443152, ubuntu-24.04, on the merge into batch 41.

| Id | Limit | Measured | Result |
| --- | --- | --- | --- |
| **C3** | 1e-8 | **1.90e42** | **MISSED** |
| C4 | equal bits; at least 1 | equal bits; the fixed start fails in 133 of 364 states | met |
| C9 | equal bits; at least 1 | passed; its count is not in the log | met |
| C10 | equal bits; at least 1 | passed; its count is not in the log | met |

C1, C2, C5, C7, C8, C11 and the planted faults had not reported yet.

**The cause: exactly the oxygen of complete combustion, in cold gas.** A scratch copy of the solver outside the repository was run over the same states, on Windows. This is a diagnosis, not a run of a check.

| Air ratio | Largest relative difference | Where | Largest `abs(a - b) / total` |
| --- | --- | --- | --- |
| the 12 others | 1.2e-10 (at 0.999); elsewhere at most 1.0e-11 | O2, down to a share of 7e-83 | 4e-14 |
| 1 | 5.7e41 | O2, 300 K, 500 bar: 2.8e-14 against 4.9e-56 | 1.5e-11 |

- *It is not the size of an amount.* A share of 7e-83 agrees to 1e-11. The last step before the stop is always a full one, and it sets each trace amount to the value that belongs to the element potentials. The potentials are the question.
- At air ratio 1 the cold gas is CO2, H2O and N2 and nothing else that counts. These three fix three combinations of the four element potentials. The fourth, how rich or lean the gas is, hangs on the surplus of oxygen, which is zero up to rounding. By hand for the toy at 300 K: `x(O2) x(H2)^2 = 1e-80 x(H2O)^2` at 1 atm. A surplus `d` of oxygen gives an O2 share of about `d`, a lack of `d` gives about `1e-80 / d^2`; the ratio is `1e80 d^3`, at 500 bar about `1e82.6 d^3`. For `d` = 3e-14 that is 1e42, the measured size.
- *No species that matters is off.* The largest share that differs by more than 1e-8 of itself is 1.5e-11. The two states agree in CO2, H2O and N2.
- The stopping rule bounds the last step (1e-13 of the total), not the balance of the elements. On the way by cooling the elements were missed by up to 3e-11 of the total at air ratio 1; at the other ratios by at most 3e-14.
- At 1 bar both ways agree again from 600 K up (to 2 %) and from 700 K up (to two digits). At air ratios 0.99999 and 1.000001 they agree from 300 K.

**Two sentences above are too strong.** C2 says that elements and mass action fix the state; D2 says that both ways solve the same equations to the same stop. The minimum is unique, but at air ratio 1 its trace amounts are so sensitive to the element totals that rounding decides them.

**What a user sees.** `rcfd reactor` prints the twelve largest mole fractions, and tables hold all of them. For cold gas at exactly air ratio 1 the printed O2, CO, H2, OH and NO are then only known to be small, below about 1e-10. The solver did the same before this item. In rich or lean exhaust gas at 300 to 600 K, OH and NO are resolved. (NO at equilibrium is not the NO an engine emits, which is set by reaction rates.)

**Decision:** a registered limit is missed, so by the registered rule F-1591 is **partial**.

> F-1611, todo, after F-1591: trace amounts of a cold equilibrium at exactly the oxygen of complete combustion. Below about 600 K the solver cannot tell a surplus of oxygen from a lack of it, and O2, CO, H2, OH and NO come out as values that depend on the start, all below about 1e-10 of the mixture. Either they are resolved, with the surplus kept as an unknown of its own, or the result says which amounts are not resolved. Acceptance: C3 of ADR 1674 at its limit 1e-8 for every amount that the result calls resolved, over all 364 states; the balance of the elements is part of the stop; what changes in found states is shown to the maintainer before it becomes the default.

## Amendment 2 (2026-12-27, before its code): what the solver promises

C3 stays as it is and becomes the ignored test `c3_every_amount_against_cooling_known_miss`. The new rows are written **after** its result and after the diagnosis above, so they are expected to pass. Their limits come from the places named, not from those numbers.

| Id | Check, two ways as in C3 | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| C3b | all 364 states, every amount: `abs(a - b) / total` | 1e-8 | tolerance table, two routes. The stopping rule gives no tighter one: it bounds the last step, not the balance | 1.5e-11 | 700 | code verification |
| C3c | the smallest share from which every amount agrees to 1e-8 of itself; the test prints the largest share that does not | at most 1e-5 | the step at the stop over the relative limit, `1e-13 / 1e-8` | 1.5e-11 | 7e5 | code verification |
| C3d | the 12 air ratios other than 1, every amount, `abs(a / b - 1)` | 1e-8 | that of C3 | 1.2e-10 | 85 | code verification |

C4 becomes a test of its own, unchanged. The solver is not touched. `docs/reactor-and-acoustics.md` says which amounts are not resolved.

**The planted faults,** by reading: both patches name integration tests that do not change. The new unit tests call `equilibrium_tp(..).unwrap()` in states where the fixed start fails, so they fail too without the fallback.
