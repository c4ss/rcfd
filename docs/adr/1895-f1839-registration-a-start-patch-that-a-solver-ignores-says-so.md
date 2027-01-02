# ADR 1895: F-1839 registration: a start patch that a solver ignores says so

Status: **REGISTERED 2027-01-02, written before any code of F-1839 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1839-start-patches-of-a-gas.md` ([the brief](briefs/f1839-start-patches-of-a-gas.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): partial; 0; 0; 0; 113769

Partial is expected: whether the pressure patch of a gas takes effect is the maintainer's decision (D4).

## What is wrong

`initial.patches.<name>` sets a start value in a part of the mesh. Some solvers drop it without a word. Found with a program of 2027-01-01 on a duct of 8 x 4 cells, by comparing the results after one step with and without the patch:

| Solver | velocity | pressure | temperature |
|---|---|---|---|
| constant density, `simplec` | acts | acts | acts |
| gas (`fluid.density = "ideal_gas"`), `simplec`, compressible mode | acts | **ignored** | acts |
| the same, `low_mach` | acts | **ignored** | acts |
| the same, `pimple` | acts | **ignored** | acts |
| density-based (`solver.algorithm = "compressible"`) | **ignored** | **ignored** | **ignored** |

The cause for the gas: `VdState::new` in `vd.rs` sets the pressure of every cell to `initial.pressure` after the patches were applied. The density-based solver takes its start from `compressible.initial` and never reads the patched fields. By the code `k` and `omega` act in a gas with k-omega SST; check A1 measures it. Not looked at: `vof`, `coupled`, `piso`, solids.

Second finding, F-1814 (ADR 1870 on its branch): a steady gas that starts at rest between different pressures reaches thousands of times any explained speed at the first iteration, on a regular mesh too. The warning names the value, the cell and the limit, and not what to do.

## Design

**D1. SV338,** a warning of category `solver` from the case alone, one for each patch that is ignored, at `initial.patches.<name>.variable`. It names the patch and the field, says that it has no effect, and where the start comes from instead. For the density-based solver it names the keys that do the same, `compressible.initial.density_expression`, `pressure_expression` and the velocity expressions. For a gas it says that no key gives a start pressure of this kind. No fix, since what was meant is not known.

**D2. Nothing else changes.** No result, no key, no default.

**D3. The start at rest.** The warning "speed is out of range" gets one more sentence if all of this holds: the steady solver of a gas; every cell at rest at the start; the first iteration; and different pressures among start and boundaries. The sentence gives the two pressures and advises `initial.velocity`, and lower relaxation if that is not enough. Otherwise the text stays as it is, letter for letter.

**D4. Not merged with this: the patch takes effect.** For a gas the start pressure is set before the patches and not after them. It changes the results of a case that has such a patch, so the maintainer decides. It is written with its tests on a branch of its own. No case, example or test on `main` (09f2921fc) has a pressure patch with a gas, or any patch with the density-based solver: searched for `initial.patches` in all `.rs`, `.toml`, `.py`, `.ts`, `.tsx` and `.json` files. The density-based solver has keys of its own and is not changed there.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | For the solvers of the table and a gas with k-omega SST, and each variable they know: the start with the patch differs from the one without, or SV338 names it, and never both or neither | all | this record | all | exact | code verification |
| A2 | SV338 stands at the variable of the right patch and names patch and field; with two ignored patches there are two | as stated | D1 | as stated | exact | code verification |
| A3 | No SV338 for a case without patches, at constant density, or for velocity and temperature of a gas | 0 | D1 | 0 | exact | code verification |
| B1 | The nozzle of ADR 1870, amendment 3, from rest: the warning at the first iteration has the sentence with both pressures | as stated | D3 | as stated | exact | code verification |
| B2 | The same watch without one of the conditions of D3: the text ends as before | equal text | D3 | equal | exact | code verification |
| U1 | `value_range_f1652`, `registers`, `init_methods` and `rules_w19c`, not edited | pass | D2 | pass | exact | code verification |

**Mutations,** committed: SV338 leaves out the density-based solver (A1 must fail); the sentence comes at every iteration (B2 must fail).

**Tests:** `crates/rcfd-api/tests/start_patches_f1839.rs`.

## Decision rule

Partial when A1 to A3, B1, B2 and U1 hold: the warning is there and D4 is not decided. Done when D4 is decided and carried out either way.

## For the lead: roadmap entry

> F-1839, title: A start patch that a solver ignores says so. Deps: F-124. Acceptance: Every limit not stated here is registered in the ADR before the run. A case whose `initial.patches` a solver drops gets a warning that names the patch and the field. A steady gas that runs away from rest at the first iteration says what to do. Whether the pressure patch of a gas takes effect is decided by the maintainer and carried out.

## Amendment 1 (2027-01-02, before the first result of the checks): what the density-based solver would need

Nothing of this is done in F-1839, and no check or limit changes. SV338 stays for this solver until somebody takes it up as an item of its own. Read in `CompState::new` in `comp.rs`, not tried:

1. **A start by cell.** The solver is built from a function of the position. A register is a set of cells, so the patched cells have to be set by their number: in the function that builds the start, or right after the solver is built and before its sponge and zones are set.
2. **A decision on the density.** The state is density, velocity and pressure, and a patch names one quantity. A temperature patch has to become a density at the pressure of the cell, `rho = p / (R T)`. A pressure patch can keep the density or the temperature of the cell. The gas of variable density keeps the temperature; the same here would make one case mean the same in both solvers.
3. **An order.** With pressure and temperature patches on the same cells the density may only be formed after both, or the result depends on their names.
4. **The values that registers read.** A register of `type = "field"` decides by the start fields that come from `initial.*`. This solver starts from `compressible.initial`, so the register would have to read that start.
5. **A refusal** of pressures and temperatures that are not above 0, and a check that the patched start and a start by `compressible.initial.mode = "expression"` with the same values agree bit for bit.

It changes the results of cases that have such a patch, so it needs the maintainer's word as D4 does.

## Addendum 1 (2027-01-02): every check holds, D4 is open

Run 53249891003, Ubuntu, at f98a2d140. A first run (53238410174, 4bfdc08be) had A1 and B1 red by faults of the test: its case with k-omega SST had no wall, and B1 expected 101 325 Pa as 1.0133e5 where 1.0132e5 is printed. The code was not changed between the two.

| Id | Found | |
|---|---|---|
| A1 | of 20 pairs of solver and variable 13 change 16 cells, as many as the patch has, without a warning; 7 change no cell and have one SV338 each | holds |
| A2, A3 | as stated | holds |
| B1, B2 | as stated; 3.6e6 m/s at the first iteration, with both pressures and the advice | holds |
| U1 | `value_range_f1652`, `registers`, `init_methods`, `rules_w19c` pass without an edit, and five more files on gases and set-up rules | holds |
| Mutations | both caught, counted only after the clean file had passed | |

`k` and `omega` act in a gas with k-omega SST, which the table at the top had from the code alone. The seven ignored pairs are the pressure in the four gas cases and all three variables in the density-based solver.

The item is partial by the decision rule: whether the pressure patch of a gas takes effect (D4) is the maintainer's decision. That change is written with its tests on the branch `f1839-pressure-patch-acts`, whose run had not ended when this was written.

## Addendum 2 (2027-01-02, on the branch `f1839-pressure-patch-acts` only): D4 as written and measured

Run 53249891003, second job, Ubuntu, at e114d5148. With the change the pressure patch of a gas changes its 16 cells in all four gas cases, and SV338 stays for the three variables of the density-based solver alone. C1: the patched cells have the pressure of the patch, the others that of the start, the density follows the pressure at the same temperature, and a pressure of 0 is refused. The nine other test files pass without an edit, and both planted faults are caught.

It changes the results of a case of a gas that has such a patch, and refuses one whose start pressure in compressible mode is not above 0. Merged only if the maintainer says so.
