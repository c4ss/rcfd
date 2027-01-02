# ADR 1798: F-1742 registration: a table over temperature that ends at the temperature of the part

Status: **REGISTERED 2026-12-31, written before any code of F-1742 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Rules: [agent-rules.md](../process/agent-rules.md), version 10. The brief is the lead's message of 2026-12-31. Base: the branch of F-1738 ([ADR 1794](1794-f1738-registration-metal-that-yields-in-a-solid-case.md)), since one of the places is only there.

Size (agent): done; 1; 0; 0; 100000

Read: `mat_table.rs`, `conduction.rs` and `thermal.rs` of `rcfd-fem`; `strength.rs` and `solver.rs` of the solid case; ADR 1794.

## The problem

The temperature at a point of a cell is the reference plus a sum over the nodes. With `uniform` at the last entry of a table that sum can lie one rounding step beyond it, and the run is refused: `temperature 573.150000 K is outside the table [293.150000, 573.150000] K`. The message contradicts itself, and the case is sound. It happens without any yielding, for example with `youngs_modulus` from 293.15 to 573.15 K and `uniform = 573.15`.

## Design

- **D1.** A temperature that lies outside a table by at most 1e-12 of that end's temperature counts as the end. The value is that of the end, bit for bit; nothing is extrapolated. A sum over 20 nodes errs by some 20 times 1.1e-16, so 1e-12 has a margin of about 500.
- **D2.** The rule stands once, in `mat_table.rs`. All tables over temperature go through it: elastic constants, expansion, conductivity, yield strength and hardening, the strengths of `[fatigue.states]`, and the two checks of the solid case that compare for themselves (`strength.rs`, `solver.rs`).
- **D3.** Inside the table every result keeps its bits. A temperature truly outside stays refused with the same message.
- **D4.** The step that ADR 1794 amendment 2 took for itself in `contact/yielding.rs` is taken out again.

No key, no default and no output changes.

## Checks

New files `crates/rcfd-fem/tests/table_end_f1742.rs` and `crates/rcfd-api/tests/solid_case_table_end_f1742.rs`.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| T1 `interpolate` beyond the upper end by 1 rounding step, 1e-14 and 9e-13 of it: the value of the end | equal bits | D1 | equal | exact | code verification |
| T2 the same below the lower end | equal bits | D1 | equal | exact | code verification |
| T3 beyond either end by 1e-9 of it, and NaN and infinity: refused as before | said | D3 | met | exact | input refusal |
| T4 `interpolate` at 1000 places inside, ends and entries included, against the formula of ADR 0452 written out in the test | equal bits | D3 | equal | exact | unchanged default output |
| T5 `integrate` and `smallest_between` with an end beyond by one rounding step against the call with the end itself | equal bits | D1 | equal | exact | code verification |
| U1 a bar between fixed ends from a file, `uniform` at the last entry of a table of `youngs_modulus`, 20 different last entries: the stress is `-E alpha dT` with the last value | 1e-10 | tolerance table, closed form exact for the discrete problem | 1e-13 | 1000 | code verification |
| U2 the same with `uniform` at the first entry, cooled | 1e-10 | as U1 | 1e-13 | 1000 | code verification |
| U3 `uniform` 0.001 K beyond either end | refused at `temperature` | D3 | met | exact | input refusal |
| U4 how many of the 20 cases of U1 and of U2 the code before refuses | at least one each | negative control, from the planted fault | some | - | negative control |

**Planted fault:** the tolerance is 0. U1 and U2 must fail, and T1 and T2.

**Decision rule.** The item is done when T1 to U3 hold and the fault is caught on every system the hosted runs use.

## Not covered

- Tables over other things than temperature, and the tables of the flow solvers.

For the lead: roadmap entries

- F-1742: the proposal is `docs/roadmap/proposals/1798-F-1742.json`, written with the code.

## Amendment 1 (2026-12-31, after local runs of the program, before any hosted run)

- **U1 and U2 have another mesh.** They were first written with a box of 10-node cells. There the program before this change refused none of the 40 cases, so they showed nothing: the negative control U4 did its work. The bar is now a quarter of a ring of 20-node cells, as in A2 of ADR 1794, free across, with the same tables, temperatures and limits.
- **The program on these cases.** Before the change it refused 6 of 20 at the last entry and 15 of 20 at the first (U4). After it, none; the stress differs from the closed form by at most 8.3e-15 at the last entry and 4.8e-15 at the first (limit 1e-10). 0.001 K beyond either end is refused as before.
- T1 to T5 have not run yet.

## Amendment 2 (2026-12-31, the hosted run)

Hosted run 53037158908 (Windows, f5db3c1b9, 17 test files by name) is green: 92 tests passed, with T1 to T5 and U1 to U3 among them. The run keeps no values of tests that pass, so only "within the limit" is known from it. The planted faults and Linux are not in this run.

## Amendment 3 (2026-12-31, Linux and the planted faults)

Hosted run 53048090295 (Linux, tree of e19f312e0, the tests of F-1742 and F-1738): all pass. U1 and U2: 0 of 20 cases refused, stress off by at most 1.1e-13 (limit 1e-10). Both planted faults are caught, 2 of 2; with the fault in the case-file test 6 of 20 are refused again.
