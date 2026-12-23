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
