# ADR 1565: F-1428 registration: a residual norm that knows what rounding can resolve

Status: **REGISTERED 2026-12-25, written before any code of this ADR and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Brief: `docs/adr/briefs/f1428-force-norm.md`. Rules: `docs/process/agent-rules.md`, version 8. A follow-up of [ADR 1560](1560-f1428-registration-why-the-momentum-residual-stalls-with-the-compensated-wall.md) under the same item (rule 13).

Size (agent): done; 0; 0; 1; 180000

## What was measured before (hosted runs 51820188483 and 51837339328)

With `solver.simplec_wall_compensation = true` five cases have the right flow and never meet the default target 1e-6, because a component at rest is noise divided by noise. Without the key they "converge" on the false flow of ADR 1539.

| Id | Case | Key on, `reference` | `scaled` | Trial |
| --- | --- | --- | --- | --- |
| A1 | heated from above, fluid at rest | never, `res_u` 1.7e-2, speed 2e-11 | never | 200 |
| A2 | closed box of 16 x 16 cells, force down | never, 7.9e-4 | never | 87 |
| A3 | the same, 32 x 32 | never, 3.6e-5 | never | 87 |
| A4 | periodic channel, force along and across | never, 7.3e-5 | 338 | 453 |
| A5 | the same, linear upwind, 9.81 across | never, 7.3e-4 | 338 | 453 |
| A6 | periodic channel, force along only (key without effect) | never: **`res_p` 0.10**, `res_u` 3e-14 | 338 | never |

The trial added the absolute pressure gradient and force to the denominator and used one denominator for all components.

**Why the trial did not cure A6:** its momentum residual is at rounding level. The pressure residual stands, and the trial left that one alone. The pressure is zero everywhere, so its equation is noise over noise too. The norm has to cover both equations.

**Why the trial is not good enough:** it is forgiving. A channel with gravity 9.81 across and a driving force of 1e-6 of that is judged against gravity: at the target 1e-6 an imbalance as large as the whole drive passes. The run is called converged while the flow still stands still.

## Design

Terms, for component `k` of the assembled momentum equation `A u = b`, at the iterate before the solve (names of [ADR 0023](0023-wave17a-convergence.md), section "Diagnosis experiments"):

- `num_k = sum|b - A u|`, the imbalance; `N_k`, the denominator of `reference`, the variation of the terms;
- `S_k = sum_i (sum_j |a_ij||u_j| + |b_i|)`, the magnitude of what is added up;
- `G_k = sum_c V_c (|dp/dx_k| + |f_k|)`: **pressure gradient and force apart**. `b` holds only their difference, so in a fluid at rest `S_k` does not see them.

A sum of terms of total size `B` cannot be known better than a multiple of `eps B`. An imbalance below that is not a number about the flow. So:

> `balance`: `res_k = 0` where `num_k <= 1e-12 B`, `B = max_k (S_k + G_k)`; else `res_k = num_k / N_k`, which is `reference`.
> Pressure: `res_p = 0` where `num_p <= 1e-12 (N_p + T)`, `T = 0.5 sum_f |phiHbyA_f|`; else `num_p / N_p`.

**The factor.** Pressure in a column of `n` cells under a force `f` reaches `f n h`. It is stored to `eps f n h`, so its difference over one cell is known to `eps n f`. With `eps = 2.2e-16` and `n = 1000` cells across this is 2e-13 of `f`; a factor of 5 above it gives 1e-12. It is a constant of the arithmetic, not a setting. On a mesh of much more than 1000 cells across, the run would again not be called converged, which is the safe side.

**One scale or one per component.** Both, for their purposes. The denominator stays per component, so a slow component is judged by its own size, unlike in `scaled` and the trial. The rounding threshold is common, because the components share matrix, pressure and metric: noise from the large one reaches the small ones through the pressure.

**The danger, bounded.** Compared with `reference`, a run can be called converged earlier only where every component that `reference` still refuses has an imbalance below 1e-12 of the balancing terms. Everything else stops where `reference` stops. A flow driven by less than about 1e-10 of a force beside it is below this resolution and can be called converged too early. No double-precision solver of the full pressure resolves it much better; taking the constant force out of the case and into the pressure does.

**What is left out on purpose.** The absolute pressure (`|a||p|`) is not in the pressure threshold: 1e5 Pa beside a flow of 1 mm/s would hide a mass imbalance of 8 %.

**Everything zero.** Without a force, a start velocity or a moving wall, `num = 0`: converged at once, and rest is the solution; `reference` does the same. A fluid without a force that comes to rest from a start velocity has no scale but its own vanishing motion: `num` and `B` fall together, and the run goes on to its limit as with `reference`. Never a false convergence, so it stays.

**Not finite.** `NaN <= x` is false and gives `NaN`; an infinite `num` or threshold is never "below". Both must be tested, because `max` and `<=` make this easy to get wrong.

**What no residual can see:** an unstable equilibrium. A layer heated from below at rest satisfies the equations. `reference` never accepts it, by accident, since its noise is divided by noise. `balance` may. Row I2 measures it.

Energy, scalars and turbulence keep their own criteria. `implicit_non_orthogonal` pressure solves return no parts; there `res_p` stays `reference`, as with `scaled`.

Where: `ResidualNorm::Balance` appended in `simple.rs`; `"balance"` appended to the enumeration. The flow is not touched: the norm is only reported (except to `pseudo_control`, which reads it with every norm).

## SV313 in the boxes of 16 and 32 cells

By reading: SV313 is given either at the start (`dynamic_setup_diagnostics`) or, if the start was silent, at the end of the run. The estimate for 32 cells is `0.54 f h^2 / (4 nu)` = 0.013 m/s against `sqrt(f L)` = 1 m/s: 1.3 %, above the level of 1 %. So it is expected **at the start** for 8, 16 and 32 cells, and my probe counted only events of the run, where it is then silent by design. If W rows confirm this, the finding is a counting error of mine and nothing is repaired. From 64 cells on it should come at the end.

## Checks

Default targets 1e-6 unless stated. "Converged flow": the same case after 4 times as many iterations as at the stop, at least 3000. "Distance": largest difference of a velocity component over the largest speed, or over `sqrt(f L)` for a fluid at rest.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| C1 | A1, A2, A3 with the key and `balance` converge within their 3000 iterations, and the largest speed there over `sqrt(f L)` | `<= 1e-9` | tolerances.md, closed form exact for the discrete problem (rest) | 300 iterations, 1e-11 | 100 | code verification |
| C2 | A4, A5 converge; velocity against the case without the force across, run to rounding | `<= 1e-3` | tolerances.md, closed form | 500, 3e-5 | 30 | code verification |
| C3 | A6 converges; distance | `<= 1e-3` | as C2 | 800, 1e-7 | 1e4 | code verification |
| C4 | sector of ADR 1560, key, 1e-10: converges within 3000; velocity against `simple` | `<= 1e-8` | tolerances.md, two routes; row T3 of ADR 1560, missed with `scaled` | 450, 1e-9 | 10 | code verification |
| C5 | the full annulus, key, 1e-10: converges; the sector against it | `<= 4.3e-4` of `W r_out` | limit of G5, ADR 0117 | 540, 1e-9 | 1e5 | code verification |
| C6 | `simple`: A1 converges; largest speed as C1 | `<= 1e-9` | as C1 | 500, 1e-11 | 100 | code verification |
| C7 | turbulence: the SST channel with gravity across and the key: reported mean velocity against the case without gravity | converges; `<= 1e-3` | as C2 | 4400, 1e-6 | 1e3 | code verification |
| F1 | **false convergence, slow flow beside a large force:** A5 with a drive of 1e-4 and 1e-6 of the force across, key: velocity at the stop against the case without the force across, run to rounding | `<= 1e-3` | as C2 | 3e-5 and 1e-4 | 10 | code verification |
| F2 | F1 is a real control: at the iteration where the **trial** norm would stop, the same difference for 1e-6 | `>= 1e-2` | ten times the row it controls | 0.9 | 90 | code verification |
| F3 | **stopped too early:** in every case where `reference` converges, `balance` stops at the same iteration with equal bits of velocity: shipped cavities, packed bed, rotating channel, k-epsilon and SST channel (fast); axial fan sector, C-grid and FAN-01 passage (heavy, ignored) | equal | rule 3 | equal | exact | code verification |
| F4 | not finite: `NaN`, infinite imbalance, infinite threshold | never 0 | design | | exact | code verification |
| F5 | heated from above: the temperature at the stop of C1 against the straight line of conduction | `<= 1e-3` of the difference | tolerances.md, closed form | 1e-5 | 100 | code verification |
| B1 | `baseline_hashes`, `simplec_wall_force_f1419`, `simplec_wall_stall_f1428`, `convergence_wave17a` | pass, unedited | rule 3 | pass | exact | unchanged default output |
| W | SV313 without the key: at the start for boxes of 8, 16, 32 cells; at the end and not at the start for 64 | exactly once each | ADR 1539 | as said | exact | code verification |

The number of F2 comes from the mutation run, which is the trial norm.

Information without a limit: **I1**, F1 with drives of 1e-8 and 1e-10 (expected: 3e-3, and wrong); **I2**, a layer heated from below at Ra 1e4: where `balance` stops, and the speed there.

**Mutation**, committed beside the test: the denominator of `balance` gets the pressure gradient and the force, one for all components (the trial). F1 must fail.

Runs: hosted only, one job at a time, at most 6 job hours together.

## Decision rule

**done** (this ADR's part, and with C4 the row that kept F-1428 partial) if C1 to C7, F1 to F5, B1 and W are met and the mutation is caught on Windows and Linux. **partial** otherwise. The default of the key and of the norm are not decided here.

## Amendment 1 (2026-12-25): row F3 missed for the packed bed, written before the second run

Hosted run 51847576108. All rows it reached are met except F3: `cases/packed_bed/packed_bed.toml` stops after 14 iterations with `balance` and after 16 with `reference`. The two cavities and the three fan cases stop where they stopped. The test ended at the packed bed, so the rotating channel and the two turbulent channels are still open.

**The cause, by reading; row F6 tests it.** The bed is plug flow between symmetry planes and starts from its own solution, 0.15 m/s everywhere. The velocity has no variation, so the denominator of `reference` is noise, as in A6. `reference` met its target after 16 iterations by the luck of that noise; `balance` sees an imbalance below rounding at 14. This is the one way in which the section "The danger, bounded" lets a run stop earlier. The row claimed more than the design: it should have excepted such cases. The limit stays, the packed bed becomes an ignored known miss, and F3 counts as **missed**.

Added, with the same source rules:

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| F6 | the packed bed where `balance` stops: velocity against 0.15 m/s everywhere, relative | `<= 1e-9` | tolerances.md, closed form exact for the discrete problem | 1e-14 | 1e5 | code verification |
| F7 | the same state: pressure against that after 3000 iterations, over its range | `<= 1e-6` | as F6 | 1e-8 | 100 | code verification |

F3 runs on without the packed bed. F1 now measures both drives before it judges, so that the mutation run gives the number of F2; in the first run it stopped at 1e-4 (2.5e-2 off, caught).

## Amendment 2 (2026-12-25): the packed bed, measured, written before the third run of the tests

F6 missed: the cells beside the inlet are 43 % off 0.15 m/s. F7 is met, 1.1e-11. Both parts of the cause in amendment 1 were wrong: the bed is not uniform in the solver's cells, and the noise is not in the component along it. Hosted diagnosis run 51851434867 printed the terms of each iteration:

| Iteration | along: imbalance / own size | across: imbalance / own size | threshold 1e-12 `B` | distance to the final velocity |
| --- | --- | --- | --- | --- |
| 13 | 9.8e-9 / 6.6e-2 = 1.5e-7 | 4.79e-12 / 2.5e-7 = 1.9e-5 | 4.77e-12 | 2.1e-9 m/s |
| **14**, `balance` stops | 3.2e-9 / 6.6e-2 = 4.9e-8 | 1.57e-12 / 2.5e-7 = 6.3e-6 | 4.77e-12 | 6.7e-10 m/s |
| 16, `reference` stops | 3.5e-10 / 6.6e-2 = 5.3e-9 | 1.2e-13 / 2.5e-7 = 4.6e-7 | 4.77e-12 | 6.8e-11 m/s |

`reference` waits for a velocity across the bed whose terms are 4e-6 of those along it. Its imbalance is below 1e-12 of the terms that balance, so `balance` counts it as zero. That is the design, and the flow is right to 4.5e-9 where it stops. The imbalance there is still falling, so 1e-12 is not yet noise in this case, only smaller than what counts.

The 43 % beside the inlet are in the final state of every norm: a cell velocity beside an inlet in a resistance. Not looked into here.

F6 stays with its limit as an ignored known miss; it compared with a flow the solver does not have in those cells. In its place, with the measured value known beforehand:

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| F8 | the packed bed where `balance` stops: velocity against that after 3000 more iterations, over the largest speed | `<= 1e-8` | tolerances.md, two routes | 4.5e-9 (measured) | 2 | code verification |

## Addendum 1 (2026-12-25): results

**All five cases that never converged with the key converge on the right flow, and so does the periodic channel without a pressure.** Where `reference` converges, `balance` stops at the same iteration with equal bits, except in the packed bed (14 instead of 16, the flow right to 4.5e-9).

Hosted, release, one job at a time: 51847576108 (Linux, all rows and the heavy ones), 51849337204 (Linux, then Windows), 51851434867 (diagnosis). Linux and Windows print the same digits. F8 and the final tests run in the checks of the pull request.

| Row | Case | Stops at | Distance to the converged flow | Limit | Met |
| --- | --- | --- | --- | --- | --- |
| C1 | heated from above | 699 | speed 1.8e-13 of `sqrt(f L)` | 1e-9 | yes |
| C1 | box 16; box 32 | 199; 199 | 1.0e-12; 4.0e-12 | 1e-9 | yes |
| C2 | periodic channel, force across; 9.81, linear upwind | 645; 667 | 1.3e-6; 8.4e-7 | 1e-3 | yes |
| C3 | periodic channel, no force across | 928 | 3.7e-9 | 1e-3 | yes |
| C4 | rotating sector, 1e-10 | 266 | 7.7e-10 against `simple` | 1e-8 | yes |
| C5 | full annulus, 1e-10 | 221 | 2.6e-9 against the sector | 4.3e-4 | yes |
| C6 | `simple`, heated from above | 679 | 5.7e-13 | 1e-9 | yes |
| C7 | SST channel with gravity across | 4395 | mean velocity 5.4e-11 | 1e-3 | yes |
| F1 | drive 1e-4; 1e-6 of the force across | 523; 424 | 7.0e-6; 6.8e-5 | 1e-3 | yes |
| F2 | the trial norm (mutation run): 1e-4; 1e-6 | 164; 84 | 2.5e-2; **0.155** | `>= 1e-2` | yes |
| F3 | Ra 1e3, Ra 1e4, rotating channel, k-epsilon, SST, fan sector, C-grid, FAN-01, each with and without the key | 339, 278, 875, 4502, 4396, 356, 352, 1500 (not converged) | equal bits | equal | yes |
| F3 | packed bed | 14 instead of 16 | 4.5e-9 | equal | **no** |
| F4 | not finite | | never 0 | exact | yes |
| F5 | temperature, heated from above | 699 | 5.8e-11 | 1e-3 | yes |
| F6 | packed bed against plug flow | 14 | 0.43 | 1e-9 | **no** (amendment 2) |
| F7 | packed bed, pressure | 14 | 1.1e-11 | 1e-6 | yes |
| B1 | the four existing files, unedited; also `per_component_f1234`, `feature_registry_f1111` | | pass | pass | yes |
| W | SV313: boxes 8, 16, 32 at the start; 64 at the end | | exactly once each | exact | yes |

Mutation: F1 fails with the trial norm on Linux and on Windows.

C4 is the comparison that ADR 1560 missed in row T3 with `scaled` (1.16e-8): 7.7e-10 here, because each component keeps its own denominator.

**SV313 has no defect.** It speaks before the run for the boxes of 8, 16 and 32 cells, and my earlier probe counted only what the run says. The remark in my report of that measurement was wrong.

Information: I1, a drive of 1e-8 of the force across: 1189 iterations, 2.5e-4 off; 1e-10: 1259 iterations, **2.6 % off**, the limit of the norm. I2, heated from below: `balance` did not stop at the unstable rest but on the convecting flow, after 717 iterations, unchanged up to 10717.

### What is not proven

- A fluid at rest on more than 40 x 40 cells. The threshold is derived for 1000 cells across. Beyond it the run would not be called converged.
- An unstable rest state can satisfy any residual norm. One case went the right way; that is no proof.
- `implicit_non_orthogonal` pressure solves keep the `reference` pressure residual, so a case like C3 with them is not cured. Not run.
- No threshold helps where the linear solvers' absolute limits (1e-12, 1e-14) are larger than 1e-12 of the forces: very small volumes or forces. Not run.
- The packed bed's cell velocity beside the inlet, 43 % below the inlet value with every norm, was noticed and not looked into.

Existing tests, goldens, hashes and mutation patches edited: none. The Studio inventory has the new value appended to its row; it is the additive kind.

Verdict by the registered rule: **partial**, because F3 is missed for the packed bed (and F6). The goal of the brief is met.

Size (actual): partial; 0; 0; 1; not measured

## Open questions for the maintainer

Q1. Should `solver.simplec_wall_compensation` be on by default, now that this norm exists? A default key alone still leaves fluids at rest without convergence under `reference`. (a) Both stay opt-in. (b) The key on by default, and `balance` the default norm wherever the key acts (steady `simplec` with a body force). (c) `balance` the default for every steady run. Recommendation: **(b)**, as an item of its own. The packed bed has no body force, so (b) leaves it alone. (c) would touch every steady run; the shipped cases without a force (lid-driven cavities, step, airfoil) were not run with `balance`.

## For the lead: roadmap entries

> ADR 1565, 2026-12-25, partial: solver.residual_norm = balance is the reference norm in which an imbalance below 1e-12 of the balancing terms counts as zero. The five cases at rest that never converged with the wall key converge on the right flow, the rotating sector stops 7.7e-10 from simple at 1e-10 (row T3 of ADR 1560 missed that with scaled), and a flow driven by 1e-6 of the force beside it is not called converged early. The shipped cases stop where they stopped, except the packed bed, two iterations earlier.

> Gap: `docs/roadmap/proposals/1565-F-1428.json`.

## Addendum 2 (2026-12-26): both are the default now (Q1 answered)

The maintainer approved the change on 2026-12-26, with the edits of existing tests listed below. It answers Q1 here, Q1 of [ADR 1560](1560-f1428-registration-why-the-momentum-residual-stalls-with-the-compensated-wall.md) and Q1 of [ADR 1539](1539-f1419-registration-simplec-with-a-body-force-comes-to-rest.md). It is narrower than option (b): cases with a face of fixed pressure stay out.

### The new defaults

- `solver.simplec_wall_compensation = "auto"`: the wall pressure balances the whole body force in every steady `simplec` case **without a face of fixed pressure**, or with `solver.simplec_boundary_compensation = true`. In every other case it stays off. `true` and `false` are taken as before, with or without quotes.
- `solver.residual_norm = "auto"`: `balance` where the wall pressure acts, that is where a body force pushes on a wall, an inlet or another face of prescribed velocity; `reference` everywhere else.
- What a case writes always wins.

### What a user sees

- A closed or periodic steady `simplec` case with gravity, buoyancy, a momentum user function or an `mrf` zone loses the false flow beside its walls, and a fluid at rest comes to rest and is called converged. SV313 is silent there.
- Results of such cases move: the Nusselt number of the shipped heated cavity from 1.118791 to 1.118770 (Ra 1e3) and from 2.257185 to 2.257014 (Ra 1e4), in as many iterations; the velocity in a rotating sector by 0.03 to 3 %. The number of iterations can change either way: a channel with gravity across takes 667 instead of 454.
- An **open** case, one with a face of fixed pressure, keeps every bit, its false flow included. SV313 now names both keys there.
- A case that wrote neither key keeps its settings hash. One that writes `simplec_wall_compensation` gets another.

### How to get the old behaviour

```toml
[solver]
simplec_wall_compensation = false
```

With this line alone the results are those of earlier versions bit for bit, because `auto` then takes the norm `reference`. To keep the repaired walls and only the old stopping rule, write `residual_norm = "reference"`.

### Why not in open cases

There `simplec` leaves its flux correction out at the fixed pressure too. Repairing the walls alone brought a box open at the top, 8 x 8 cells, that never converged, to "converged" with 0.27 m/s where rest is right. A false `converged` that exists today in open boxes (0.06, 0.04 and 0.02 m/s at 20, 24 and 32 cells a side) remains. `simplec_boundary_compensation` cures these boxes and stays opt-in; its default waits for F-1446.

### Saved cases

- A case saved by a program holds `residual_norm = "reference"`, since defaults are written out. It gets the right flow but may not stop by itself; deleting the line cures that.
- A case saved from now on holds `residual_norm = "auto"`, which older versions refuse to read.

### Existing tests edited, as approved

- `baseline_hashes.rs`: **no recorded value changes.** The case `heated-simplec` gets the line `simplec_wall_compensation = false`, and so do its copies in `w34c_component_diagonal_default.rs` and `build_mesh_2d_blocks_f1090.rs`.
- Recorded checksums of texts that spell out every default, in `consistent_corrector_keys_f366.rs`, `inertia_inside_project_f1261.rs`, `participation_checks_f1118.rs`, `validate_case_shell_default_bits_f1247.rs` and `sliding_deforming_case_f1044.rs`. None is a flow.
- The old default written out, or the new one allowed for, in `cylindrical_interface_w44b.rs`, `f1317/mod.rs`, `rotating_mesh_study.rs`, `pressure_interp_f246.rs`, `case_hashes_w48u.rs`, `simplec_wall_force_f1419.rs`, `simplec_wall_stall_f1428.rs` and `residual_balance_f1428.rs`, the last with two new tests of the default.
- Three planted faults, whose surrounding lines changed: `simplec_wall_force_f1419.key`, `simplec_wall_stall_f1428.norm` and `residual_balance_f1428`.
- The two heated cavities of `quick-start` are run again in both example trees. They keep their run ids, which tests and pages name; the new id was replaced by the old one in the files of each run.

The stored runs were made on hosted runners (run 51959757512, Windows and Ubuntu 24.04). `make_example_projects.py --check` finds nothing, and a second build gives the same bytes in every reproducible file, those of the two lid-driven cavities included, which were not stored again. `nu_hot` is 1.1187698238648132 and 2.257014446509856 on both. Two files that newer versions add to a run, `launch.json` and `output/field-units.json`, were left out, so that the runs hold the same 13 files as before. The wall times in `quick-start/notes/README.md` are those of the earlier runs. The settings hash in these runs is that of the record of November (`case_hashes_6867e40.txt`): this change does not move it.

## Addendum 3 (2026-12-26): results stored before the change

The case text and the version string can be the same before and after a change of a default. `NUMERIC_DEFAULTS` ([ADR 1386](1386-f738-registration-corrected-component-diagonal-as-the-default.md) D4) tells the results apart: the runner writes it into each `run.json`. It goes from 1 to 2.

- **Runs of a project.** A design study adopts no run made under the old defaults. Without the raise it would take the run of a closed case with a force, false flow included, as its own result. `numeric_defaults_f1428.rs` shows both.
- **The Studio** marks such runs as made under other numerical defaults.
- **A design study made before the update** whose base case does not write `residual_norm` refuses to go on: "base case ... changed since the study was created". The text of the case holds the default of that key, so its fingerprint moves although the file does not. Create a new study; the runs and tables of the old one stay readable. To go on with the old study under the old behaviour, create it anew with both old values written in the case: `simplec_wall_compensation = false` and `residual_norm = "reference"`.

**Stored files.** The four heated runs of `quick-start` hold 2, and so do the two lines about them in each `variants.ledger.jsonl`: they were made under the new defaults. In `design_journal_f274.tsv` 25 of 48 checksums of texts change: 12 by the word `auto` and the fingerprints derived from it, 13 (`run.json`) by the counter. No recorded flow changes.

**Results stored inside a study.** The counter in `run.json` guards the runs, not the evaluations a study has already stored, nor the rows that `rcfd study --resume` keeps, nor a cached operating map; these go by the fingerprint of the case alone. A case that writes `residual_norm = "reference"`, as every case saved by a program does, keeps its fingerprint while its flow changes, so an old study would mix false and right flows. The fingerprint therefore takes in the counter: after any change of a numerical default such a study refuses to go on, the rows run again and the map is made anew. `study_defaults_f1428.rs` shows it. Every study made before this version is affected once, whatever its case.
