# ADR 1383: F-1314 registration: checkpoint and restart of the k-omega SST and k-epsilon state

Status: **REGISTERED 2026-12-23, written before any code of F-1314 and before any run of its checks.** One probe of the present laminar restart ran on a scratch copy and is disclosed below. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1314-turbulent-checkpoint.md` ([the brief](briefs/f1314-turbulent-checkpoint.md)) under `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1314-turbulent-checkpoint` at ea73601cf. Scratch folder `E:/projects/cfd/w49i-work/f1314-turbulent-checkpoint-scratch`.

Size (agent): done; 0; 0; 0; 250000

## Why

`rcfd run` writes `restart.rcfd` for a laminar run and only a warning for a run with a turbulence model. A long fan run (F-1312, ADR 1381) that is stopped has to be made again.

## What the code does today (read at ea73601cf)

- `Simulation::save_restart` / `load_restart` / `restart_from` (`crates/rcfd-api/src/sim/restart.rs`) are what the driver, `rcfd run --continue-from`, `--restart-from`, `rcfd restart`, chains, the runner and the MCP tool `run_headless` use. They refuse **every** turbulence model. So there is no Spalart-Allmaras restart whose rule could be followed; the laminar one is the only precedent.
- The older `save_checkpoint` / `load_checkpoint` / `supports_checkpoint` (steady only) refuse too, and `crates/rcfd-api/tests/runctl.rs`, `unsupported_runs_say_so_instead_of_writing_a_checkpoint`, asserts it (`supports_checkpoint()` false for `k_epsilon`, the error names "k-epsilon"). ADR 0031 kept that pair as it was when it added the newer one. **This item leaves it alone too**, so the test stays true.
- Two-equation models of the code: `k_epsilon` (standard, rng, realizable; standard, scalable and enhanced walls), `k_omega_sst` (sst, bsl; automatic and low-Re walls) and `k_omega_wilcox`. The last is in the library only: a case can name it as a plugin, but the case tree hands it no initial omega and it refuses to be built. **No model has a transition variable** (no intermittency, no Re_theta), so there is none to save.

**Probe** (laminar, 16 x 44 x 3 sector with cyclic seams in a rotating frame, 10 iterations, save, 10 more, on a scratch copy): `simple` and `pimple` give the same bits; **`simplec` does not** (differences up to 2e-15). The wall pressure of `wall_pressure_trapezoid`, which a rotating frame switches on, takes `wall_grad` and `body_ratio` from the iteration before, and the file does not hold them. That is a gap of the laminar file. The laminar file stays as it is here, by the acceptance.

## Design

**D1, the model hands over its state.** Two methods on `TurbulenceModel`, with defaults that say "none": `restart_state()` gives named arrays, `restore_state()` takes them, checks every name and length first and changes nothing on an error. What the next sweep reads from the last one, by the source of each `update`:

| array | k_epsilon | k_omega_sst | k_omega_wilcox | read by |
|---|---|---|---|---|
| the two transported fields | yes | yes | yes | everything |
| `nut` | yes | yes | yes | relaxation; k-epsilon production and diffusion |
| `wall_nut` per wall face | yes | yes | no such | its relaxation; the momentum viscosity |
| `wall_log`, branch of the hysteresis wall treatment | yes | no such | no such | next wall-cell source |
| `started` | yes | yes | yes | first steady sweep is not relaxed |
| old levels of both fields and the step size | transient | transient | transient | time derivative |
| `f1`, `y_plus` | - | yes | `y_plus` | records only: reports before the next sweep |

**D2, the file.** Same container, new `kind`: `rcfd-turbulent-checkpoint`, version 1. Sections as in the laminar file, plus `turb.*`, the last change of nut (`turb.change`), and for a steady run the two lagged wall quantities of the probe and the acceleration of the bulk-velocity driver. `meta.turbulence` names the model. A run without these models writes the kind, the keys and the sections of today, byte for byte.

*Why a new kind and not a new version:* no reader of today looks at `version`. An older rcfd whose case is laminar would read a file of the old kind and drop the turbulence state in silence. All of its readers (`load_restart`, `load_checkpoint`, `restart_from`, `interpolate_from`) check `kind` first and say "not an rcfd simulation checkpoint", with the file's name before it. The words of an older program cannot be changed, so it names the file, not the reason.

**D3, reading.** Same model, same mesh, same engine: exact. A steady file starts a transient run on the same mesh, as for laminar runs: fields and wall state are taken, time 0, no old levels. Coefficients, schemes, variant and wall options come from the case, as `nu` and the schemes do today; they are not compared.

**D4, which runs write one.** Steady `simple`/`simplec` with or without the energy equation, and transient `piso`/`pimple` under the conditions of a laminar transient file, with one of the models above. A steady run with a further transported or lagged state that the file does not hold is refused by name: scalars or species, chemistry, conjugate heat transfer, radiation, electric potential, phase change, two-way particles, a mixing plane, an adapting mesh. (The laminar steady file takes these and drops them in silence. Not changed here; reported.)

**D5, same rule as laminar, not bit for bit.** Three settings carry a controller state that the laminar file loses as well: `solver.pseudo_control`, `solver.corrector_control = "adaptive"`, and boundary conditions of the catalogue or lumped components that relax. Such a run continues from its fields and its controller starts anew. The documentation says so.

**D6, what users touch.** The warning of the driver, the help of `rcfd run`, `docs/run-control.md` and `docs/case-schema.md` name the new cover. The MCP description of `continue_from` ("without turbulence") is part of two golden files: its exact new text goes to the lead, the file stays. The design loop on the runner (`start_from`) starts a condition cold when the restart file holds a turbulence state: it did so before because no file existed, and a study must not change its numbers by this item.

**Still refused, each by name:** every other model (Spalart-Allmaras, Reynolds stress, smagorinsky, wale, mixing length, a plugin that hands over no state); a laminar file into a run with a model and the reverse; a file of another model; a file of another mesh (no transfer of k and omega); a transient file into a steady run; `--interpolate-checkpoint`; transient runs with energy, scalars, statistics, rheology, catalogue boundaries, user functions, particles, a sliding, moving or overset mesh or a motion that turns the frame; the fractional step.

## Checks

`crates/rcfd-turb/tests/restart_state_f1314.rs`, `crates/rcfd-api/tests/turbulent_restart_f1314.rs`, `crates/rcfd-cli/tests/turbulent_restart_f1314.rs`, `crates/rcfd-runner/tests/turbulent_continue_f1314.rs`, `crates/rcfd-workspace/tests/turbulent_start_f1314.rs`. "Row 1" is the row "Bit-identity" of [the tolerance table](../process/tolerances.md). A **bits** row runs A for 12 steps, saves, runs A for 12 more; a new simulation loads the file and runs 12; `u`, `p`, the face flux, both turbulence fields, `nut`, `y_plus` and the time must have equal bits, right after loading and at the end.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| B1 steady `simplec` in a rotating frame on the sector with cyclic seams: k_epsilon standard/rng/realizable, scalable, enhanced, hysteresis; SST sst/bsl, low-Re | 0 differing bits | acceptance; row 1 | 0 | exact | code verification |
| B2 the same mesh and frame, transient: `pimple` with 2 outer iterations, Euler, BDF2 and bounded BDF2, k_epsilon and SST; SST with `periodic_partner = "implicit"`; SST with `periodic_seam.diffusivity = "pair"`; SST with a Courant-controlled step | 0 differing bits | acceptance; row 1 | 0 | exact | code verification |
| B3 the offset seam of ADR 1368 (test passage, 9 nodes), rotating frame, SST, steady and transient, 6 + 6 steps | 0 differing bits | acceptance; row 1 | 0 | exact | code verification |
| B4 steady SST with the energy equation; steady SST in a channel with the bulk-velocity driver | 0 differing bits | row 1 | 0 | exact | code verification |
| B5 each of the three models by itself in `rcfd-turb`, steady and transient, k_omega_wilcox included | 0 differing bits | acceptance ("each two-equation model of the code"); row 1 | 0 | exact | code verification |
| N1 negative control: every `turb.*` and lagged section of a file is replaced by what a fresh run holds, one at a time; the continued run | differs from the uninterrupted one for every array D1 calls read, and does not for the records | D1 | as D1 | exact | code verification |
| N2 a file with a missing or short section, or a wrong version | refused with the section's name, simulation unchanged | D1 | refused | exact | code verification |
| F1 laminar files, steady and transient, of the build of ea73601cf and of this code | equal bytes | acceptance; row 1 | equal | exact | unchanged default output |
| F2 a laminar file written by the build of ea73601cf, committed as a fixture, is loaded and continued | bits of the run made anew | acceptance ("stay readable") | equal | exact | unchanged default output |
| F3 the binary of ea73601cf given a new file: `--continue-from`, `--restart-from`, `--interpolate-checkpoint`, laminar and SST case | exit code not 0 and the file named, all | acceptance | refused | exact | code verification |
| P1 `rcfd run --max-steps`, then `--continue-from`, `--restart-from`, `rcfd restart`; a chain of two stages | final `restart.rcfd` equal in bytes to the uninterrupted run's | acceptance; row 1 | equal | exact | code verification |
| P2 the runner with `continue_from` (what the MCP tool `start_run` submits) | the last residual line equals the uninterrupted run's | acceptance; ADR 0200 R-1 | equal | exact | code verification |
| P3 the service method `run.headless` (the MCP tool `run_headless`) with `continue_from` | bits | acceptance; row 1 | equal | exact | code verification |
| P4 `start_from` on a turbulent file | cold, with the reason | D6 | cold | exact | unchanged default output |
| R1 each refusal of the list above that a small case can reach | an error that names the reason | acceptance | refused | exact | code verification |
| `baseline_hashes`, if a shared solver file changes | unchanged | rule 3 | not touched | exact | unchanged default output |

F1 and F3 need the old binary, so they run here once and are recorded; the suite holds what can be held without it (the kind string, the keys and the sections of a laminar file).

**Mutations**, each against the rows named: MU1 `nut` not restored (B1, B5); MU2 `wall_nut` not restored (B1); MU3 `started` not restored (B1, B5); MU4 lagged wall quantities not restored (B1); MU5 the old kind for the new file (the kind row of F3 in the suite); MU6 the step size of the old level taken as the present one (B2 with the Courant-controlled step); MU7 `wall_log` not restored (B1 hysteresis); MU8 `start_from` without its rule (P4). One is committed beside its test.

## Decision rule

**Done** if every row is met. **Partial** if a bits row fails for a model or a path that the acceptance names, with that one named. A setting that proves not to be bit-exact for a laminar run either is not a miss if the addendum shows it for the laminar run.

## Not covered

Spalart-Allmaras and the models with six equations; transfer of k and omega to another mesh; a start of a turbulent run from a laminar file; compressible, VOF, variable-density and coupled engines, which have no restart file; statistics. The laminar file's gaps found here (the lagged wall quantities, the driver's acceleration, dropped scalars) are reported, not repaired.

## Addendum 1 (2026-12-23): results

Local, Windows, release, 2 threads. The registered text above is unchanged. "Set-up corrected" marks a case that was faulty in its first run; the first run is described under the table.

| Id | Limit | Result | Met |
|---|---|---|---|
| B1 | 0 differing bits | 0 for all nine (792 cells, wall cells in the log layer) | yes |
| B2 | 0 | 0 for all nine, with implicit partner, pair diffusivity and Courant-controlled step | yes |
| B3 | 0 | 0, steady and transient (20 097 cells, seam offset by nine nodes) | yes |
| B4, driver | 0 | 0 (set-up corrected) | yes |
| B4, energy | 0 | **cannot be made**: a case with a k-epsilon or SST model and `energy.enabled` is refused ("no turbulent heat flux model"), before and after this item | **no** |
| B5 | 0 | 0 for the three models, steady, Euler, BDF2 and bounded BDF2 | yes |
| N1 | every array that is read has an effect, the records none | steady: as registered. Transient: more arrays without effect than D1 lists, see below | yes for a steady run; **D1 was wrong for a transient one** |
| N2 | refused by name, nothing changed | every section missing or of a wrong length, and version 2, after a repair of the code | yes |
| F1 | equal bytes | equal, steady and transient cavity, 7 steps | yes |
| F2 | equal bits | equal here. The committed test allows 1e-12, because the file comes from one machine and another may round its first 5 iterations differently | yes |
| F3 | refused, the file named | refused with exit 1 in 12 of 12. The file is named in 8; the 4 with `--interpolate-checkpoint` name the case of `--interpolate-case` and not the checkpoint | **in part** |
| P1 | equal bytes | equal, 7 of 7: three ways steady, three transient, the chain | yes |
| P2 | equal line | equal, and `restart.rcfd` equal in bytes | yes |
| P3 | bits | the files of the two runs are equal in bytes | yes |
| P4 | cold, with the reason | cold, names `k_omega_sst`; the laminar control still continues | yes |
| R1 | refused with the reason | 5 pairs of file and case, the older reader, the interpolation, and 5 runs that write none | yes |
| `baseline_hashes` | unchanged | unchanged; no file of `rcfd-fv` is touched | yes |

**First run of the tests, and what was changed.**

- *A defect of the code, found by N2.* A transient file without an old level, or without the step size, was accepted in silence and continued as a run of lower order. The reader now takes a level exactly when its step size is there, and refuses the rest by name.
- *Faulty cases.* The viscosity put the wall cells below the log layer, so `wall_nut` was zero and its control could not act; it is now 1e-5. For the hysteresis control 1.3e-4 was chosen among nine values as the one where cells lie inside the dead band when the file is written; at the other eight `wall_log` has no effect within 12 steps. The channel named a generator without periodic sides, and the energy cases a key that does not exist.
- *The energy equation.* With the refusal above the code for a temperature in a turbulent file could never run. It is removed; a run with both would write no file and say why.

**D1 corrected for a transient run.** A transient sweep takes the new eddy viscosity as it is, so it does not read `started` or the old `wall_nut`; the SST sweep does not read the old `nut` either; each step drops the `oldest` level before it could read it. These arrays are in the file and have no effect there. The test holds the exact list for both models. A steady run reads all of them.

**Mutations**

Each on a `git archive` copy with its own target folder, against the rows named in the registration.

| Id | Rows run | Caught |
|---|---|---|
| MU1 `nut` not restored | B1; B5 | yes; yes, three models |
| MU2 `wall_nut` not restored | B1 | yes |
| MU3 `started` not restored | B1; B5 | yes; yes, three models |
| MU4 lagged wall quantities not restored | B1 | yes (the committed one) |
| MU5 the old kind for the new file | the kind row | yes |
| MU6 a fixed step size for the old level | B2 | **not at first**; yes after a correction of the row |
| MU7 `wall_log` not restored | B1, hysteresis | yes |
| MU8 `start_from` without its rule | P4 | yes |

MU6 survived because the step of the "Courant" row stood at its cap all the time. The row now has a cap out of reach and first checks that the step changes between the last step before the file and the next; its bits are equal and MU6 fails it. The hysteresis case of B1 got the viscosity of the control before MU7 ran, for the same reason: without cells in the dead band it cannot see `wall_log`.

**What users have to know.** In [run control](../run-control.md#checkpoints), [the case schema](../case-schema.md) and [the design loop](../design-loop.md). Still refused, each by name: every other model, Spalart-Allmaras included; laminar file into turbulent run and the reverse; a file of another model or mesh; a transient file into a steady run; `--interpolate-checkpoint`; steady runs with scalars, chemistry, solids, radiation, an electric potential, phase change, two-way particles, a mixing plane or an adapting mesh; transient runs with those, statistics, rheology, catalogue boundaries, user functions, particles, a moving, sliding or overset mesh, or a fractional step. Transition variables do not exist in this code.

**Left as they are, for the lead**

- `crates/rcfd-api/tests/runctl.rs`, `unsupported_runs_say_so_instead_of_writing_a_checkpoint`, asserts that the older `supports_checkpoint` refuses k-epsilon. It stays true: that older pair is not extended.
- The MCP description of `continue_from` (`crates/rcfd-mcp/src/lib.rs`, line 258) still says "checkpoint file (steady SIMPLE/SIMPLEC without turbulence)". It is in the goldens `tools_list_default.json` and `tools_list_project_f270.json`. Proposed: "checkpoint file (steady or transient, laminar, k_epsilon or k_omega_sst)".

Checks: `rcfd-api` 12 further test files (restart, chains, step control, interpolation, default bits) and its unit tests, `rcfd-cli` 4 (with `docs_site`), `rcfd-runner`, `rcfd-workspace` and `rcfd-mcp` one each, all green; rustfmt and clippy with `-D warnings` clean for the five touched crates; every tracked mutation patch applies.

Size (actual): partial; 0 further registrations; 0 heavy runs; 0 questions; the bytes read were not measured.

**Decision by the rule: partial.** The rule asks for every row. B4 lacks its energy half, which the code does not allow, and F3 its file name in the interpolation, which an older program cannot learn. No bits row fails, and every path and model that the acceptance names is covered.

### For the lead: roadmap entries

Proposed status: partial.

> ADR 1383, 2026-12-23, partial: a run with k_epsilon or k_omega_sst that is stopped, saved and continued gives the bits of the uninterrupted run: steady simplec and transient pimple (Euler, BDF2, bounded BDF2, Courant-controlled step), in a rotating frame, with cyclic seams, implicit partner and pair diffusivity, and with the offset seam of ADR 1368; every variant and wall treatment of the case tree. k_omega_wilcox has it in the library. Checked through rcfd run --continue-from and --restart-from, rcfd restart, a chain, the runner and run.headless; the design loop on the runner still starts such a condition cold. The file has a kind of its own, rcfd-turbulent-checkpoint, which an older rcfd refuses; files of laminar runs keep their bytes. Refused by name: Spalart-Allmaras and all other models, another mesh or model, laminar into turbulent and the reverse, --interpolate-checkpoint. 8 of 8 mutations caught, one after a correction of its row.

> Proposed new item: "Restart files of laminar runs that hold their whole state". A steady `simplec` run in a rotating frame continues to 2e-15 and not to the bit, because the wall-pressure terms of the last iteration are not in the file; the acceleration of `solver.bulk_velocity` is lost; and a steady file of a run with scalars, chemistry or radiation is written without them and without a word. The turbulent file of F-1314 has the first two and refuses the third.

## Open questions for the maintainer

None.

## Note (2026-12-23, F-1317)

Line 473 of `crates/rcfd-api/tests/turbulent_restart_f1314.rs` changes with [ADR 1395](1395-f1317-registration-restart-files-of-laminar-runs-that-hold-their-whole-state.md). The file of a laminar steady `simplec` run in a rotating frame now holds the wall pressure terms of the last iteration, so its sections are `lagged.body_ratio lagged.wall_grad mesh meta p phi u`, before `mesh meta p phi u`. The kind, the version and the keys stay. The test had not landed on `main`; the lead decided the change. "Files of laminar runs keep their bytes" above holds for this item; ADR 1395 says which laminar files get new sections.

## Note (2026-12-23): the approved edit is in

Approved by the maintainer's answer of 2026-12-23, item 34, and applied in 7dfd005a5: the text of `continue_from` in `crates/rcfd-mcp/src/lib.rs` and both goldens. Status: **partial**, unchanged; its gap is another one.
