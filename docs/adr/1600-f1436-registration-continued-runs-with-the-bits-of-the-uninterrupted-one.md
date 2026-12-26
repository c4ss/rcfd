# ADR 1600: F-1436 registration: continued runs with the bits of the uninterrupted one

Status: **REGISTERED 2026-12-26, written before any code and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1436-continued-runs.md`. Rules: `docs/process/agent-rules.md`, version 8.
It repairs the second defect of [ADR 1553](1553-f1317-registration-the-boundary-pressure-right-after-a-restart.md) after the maintainer's answer (a) to its question 1, passed on by the lead.

Size (agent): done; 1; 0; 0; 250000

## What differs, from the code

In a steady iteration the turbulence sweep and the viscosity of `[rheology]` come before `Catalogue::refresh`. They read what the last iteration left behind:

| State the sweep reads | Read by | In the file now |
| --- | --- | --- |
| the boundary velocity of `outflow` and of `mass_flow` with a source patch: from the flux before the last iteration | every model, rheology | no |
| which faces of a `pressure_outlet` had backflow, with `backflow_direction = "normal"` or `prevent_reverse_flow` | the same | no (with total backflow pressure: yes, as velocities) |
| the boundary pressure of the patches of ADR 1553 | `non_equilibrium` | yes, but the guard of its D2 leaves it out |
| the boundary pressure of a `pressure_outlet` with total backflow or with the area average: from the pressure before the last iteration | `non_equilibrium` | no |
| the body force of the last iteration, with a source that has a force (a rotating frame) or a user momentum source | `non_equilibrium` | no |

The last two rows were not seen by ADR 1553. They are read from the code, not measured. They belong to `non_equilibrium`, for which the answer allows the change.

## Design

**D1.** The guard of ADR 1553 D2 goes.

**D2.** New sections in the file of a steady run, each only where the case has a reader for it, so that every other file keeps its bytes:

| Section | Holds | When |
| --- | --- | --- |
| `bc.<patch>.u` (name in use for total backflow) | boundary velocity | `outflow`, `mass_flow` with a source; turbulence model or rheology |
| `bc.<patch>.mask` | 1 for a face with backflow, else 0 | the third kind of patch above, without total backflow; turbulence model or rheology |
| `bc.<patch>.pb` | boundary pressure | total backflow or area average; `non_equilibrium` |
| `lagged.body_cells` | body acceleration of the cells | force source or user momentum source; `non_equilibrium` |

**D3.** A file without them is continued as before, with the existing warning `restart_state_missing`, which names what is missing and what it starts from. An
older rcfd ignores the sections. A laminar run without rheology has no reader and gets no section, also with `outflow`.

An uninterrupted run executes none of the new code except when it writes a file.

## Checks

Channel of 160 cells of ADR 1553 and small boxes and sectors, simplec, a file after 12 iterations, then 1 and 12 more; all fields and the flux.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| E1 | `non_equilibrium` with a vent and with a total-pressure inlet, continued against uninterrupted | equal bits | ADR 1395 promises equal bits | equal | exact | code verification |
| E2 | `outflow` with `k_omega_sst` and with a power law | equal bits | the same | equal | exact | code verification |
| E3 | with `k_omega_sst`: `mass_flow` with a source patch, `pressure_outlet` with normal backflow, with `prevent_reverse_flow` | equal bits | the same | equal | exact | code verification |
| E4 | `non_equilibrium`: `pressure_outlet` with the area average, with total backflow; a rotating frame | equal bits | the same | equal | exact | code verification |
| L | the same files with the new sections taken out: the difference after 1 iteration. A case of E2 to E4 whose difference is 0 checks nothing and is replaced, by amendment | > 0 | a check must be able to fail | 1e-6 to 1 | - | code verification |
| O | the files of L (E2, E3): the state after 1 and 12 more iterations, as a digest, against the digest that main gives for its own file; the warning names what is missing | equal digests | the maintainer's answer | equal | exact | unchanged default output |
| S | the file saved again after loading | equal bytes | ADR 1395, B1 | equal | exact | code verification |
| B | `restart_boundary_pressure_f1317`, `laminar_restart_f1317`, `turbulent_restart_f1314`, `bc_catalogue`, `lumped`, `baseline_hashes`, unedited | pass | rule 3 | pass | exact | unchanged default output |

The two ignored records N1 and N2 of ADR 1553 then pass; they are run with `--ignored` and are not edited.

**Mutation**, committed: the mask is not restored. E3 must fail.

Tests: `crates/rcfd-api/tests/continued_runs_f1436.rs`. Hosted runs only, `ubuntu-24.04`, one job at a time.

## Decision rule

**done** if every row is met and the mutation is caught. A miss of E4 alone gives **partial**: the acceptance names the cases of E1 to E3. If O or B misses, nothing is proposed for merging before the lead has seen the lines.

## Not covered

Files of an outflow run without a turbulence model or rheology: `boundary_field("u")` right after such a restart shows the initial velocity, as now. A user function for the viscosity reads the cells only, by the code.

## Amendment 1 (2026-12-26, after the first run, before the run it describes)

First run: hosted 51976424824, `ubuntu-24.04`, 8 min. Met: E1, E2, S, E3 for the mass flow and the normal backflow, E4 for the area average and the rotating frame, O for the four files compared,
the mutation, and of B `restart_boundary_pressure_f1317` with its ignored N1 and N2 (all 0), `laminar_restart_f1317`, `turbulent_restart_f1314`, `bc_catalogue`, `lumped`. The rest is a fault of my cases or of the job, and the
engine is unchanged:

- `prevent_reverse_flow`: the case was refused, since its moving lid had no turbulence values. It gets them.
- total backflow with `non_equilibrium`: 0 on main too, so it checks nothing (row L). It gets `nu = 1e-4`, the value of E1, for 1e-3.
- `baseline_hashes` was not run, because the job named no package. `h1_default_o1_points_hash` of `f733_restart_second_function`, which row B does not name, failed: a hash of the optimiser
  recorded on Windows, line 22 of `docs/investigations/f1311-linux-gate/skip-list.tsv`.

Limits and decision rule are unchanged. The whole table runs again, except the existing tests that passed.

## Amendment 2 (2026-12-26, after the second run, before the code and the run it describes)

Second run: hosted 51984476851, `ubuntu-24.04`, 8 min. Every row is met: E1 to E4 with 0 in ten cases, S, L, O for the five files of E2 and E3, `baseline_hashes`, and the mutation is caught.

**But D3 did not hold for two files of E4, which row O does not cover.** An older file of a `non_equilibrium` run with the area average or with total backflow was not continued as before:

| Older file, against the uninterrupted run after 1 iteration | main | second run |
| --- | --- | --- |
| area average | 1.668e-3 | 8.6e-6 |
| total backflow | 1.284e-3 | **0.205** |

Without the guard the condition came from the restored fields, one iteration too new. The maintainer's answer allows other bits where they become those of the uninterrupted run, and
here they do not. **D4.** A patch whose `.pb` is missing keeps the pressure condition that it has on main. Row O now covers all eight files of L, equal digests. The whole table runs again.

## Addendum 1 (2026-12-26): results

Hosted run 52013172372, `ubuntu-24.04`, release, code of amendment 2; earlier runs 51976424824 and 51984476851. 22 job minutes in all. Nothing was run on Windows.

| Case | Main, after 1 iteration | Main, after 12 | Now, after 1 and 12 |
| --- | --- | --- | --- |
| E1 `non_equilibrium`, vent | 1.7e-4 | 5.0e-6 | 0, 0 |
| E1 `non_equilibrium`, total-pressure inlet | 1.96 | 8.2e-2 | 0, 0 |
| E2 `outflow`, `k_omega_sst` | 0.36 | 4.6e-4 | 0, 0 |
| E2 `outflow`, power law | 0.12 | 1.6e-2 | 0, 0 |
| E3 `mass_flow` with a source patch | 0.22 | 1.9e-2 | 0, 0 |
| E3 normal backflow | 3.0e-3 | 1.7e-4 | 0, 0 |
| E3 `prevent_reverse_flow` | 0.23 | 3.9e-3 | 0, 0 |
| E4 `non_equilibrium`, area average | 1.7e-3 | 4.0e-4 | 0, 0 |
| E4 `non_equilibrium`, total backflow | 1.3e-3 | 1.9e-3 | 0, 0 |
| E4 `non_equilibrium`, rotating frame | 5.4e-6 | 1.1e-7 | 0, 0 |

Largest difference of a field over its largest value; 0 means equal bits.

| Id | Result | |
| --- | --- | --- |
| E1 to E4 | equal bits in all ten cases | met |
| L | above 0 in all eight | met, after amendment 1 replaced one case |
| O | eight older files: the digests of main after 1 and 12 iterations; each has one warning that names what is missing | met, after amendment 2; the second run missed it for two files that the row did not name then |
| S | equal bytes | met |
| B | the six named files pass unedited, and with them `restart_w19c`, `restart_across_systems_f1353` and the restart tests of `rcfd-cli`; N1 and N2 of ADR 1553 give 0 | met |
| Mutation | caught | met |

**Verdict by the registered rule: done.**

**Not proven.** A `mass_flow` or `pressure_outlet` of these kinds with a rheology, a user momentum source with `non_equilibrium`, and models other than `k_omega_sst` for E2 and E3: the same code, no run.
An older file with a `non_equilibrium` wall function and a vent or a total-pressure inlet holds all that is needed and now continues with the right bits, so its bits differ from those on main, as the answer allows; row E1 shows it, since such a file has no new section.

Existing tests, goldens and mutation patches edited: none.

Size (actual): done; 2; 0; 1; not measured

## Open questions for the maintainer

`n1_the_non_equilibrium_wall_function_known_miss` and `n2_an_outflow_with_a_viscosity_from_the_strain_rate_known_miss` in `crates/rcfd-api/tests/restart_boundary_pressure_f1317.rs` are ignored as known misses and now pass.
(a) Take the two `#[ignore = ...]` lines out; (b) leave them, since `continued_runs_f1436.rs` holds the same cases. Recommended: (a).

## For the lead: roadmap entries

Status of F-1436: done.

> ADR 1600, 2026-12-26, done: a steady run that continues from its restart file has the bits of the uninterrupted one also with the wall function non_equilibrium (vent, total-pressure inlet, area-averaged outlet, total backflow, rotating frame), with outflow under k_omega_sst or a power law, and with k_omega_sst for mass_flow from a source patch, normal backflow and prevent_reverse_flow; before, ten such cases differed by 5e-6 to 1.96 after one iteration. The file has up to four more sections, only where the case reads them; older files continue as before, with a warning, and baseline_hashes passes.
