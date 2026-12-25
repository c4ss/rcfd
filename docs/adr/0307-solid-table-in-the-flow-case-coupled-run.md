# ADR 0307: A [solid] table in the flow case and the library entry that runs the coupled case

Status: **PLANNED 2026-11-12** (layout by the intermediate-tier plan, [ADR
0290](0290-structural-solver-intermediate-tier-plan.md)); the registration is written by the implementation agent before any code.
Nothing here is a registered limit: the numbers below are the acceptance draft that the registration turns into checks.

Work package SI-17 of the structural solver, intermediate tier. Size M.

## Goal

A flow case can name a solid: an optional table `[solid]` (the solid case file, the fluid patch and the solid surface set of the
interface, the mapping method, the coupling tolerance, iteration cap, update and initial relaxation), added by the route of ADR
0257 so that no hash table or golden changes, and a library function of `rcfd-api` that builds both participants and runs
`coupled_step` over the time steps. The ordinary run path refuses a case that has the table instead of ignoring it. Library only:
the CLI and MCP exposure is ADR 0308.

## Dependencies

ADR 0304, 0306; roadmap items (SI ids are this tier's packages, ADR 0290 section 7): SI-14, SI-16, F-386.

## Acceptance (draft, in the roadmap's form)

Every limit not stated here is registered in the ADR before the run. Gate (as check K0 of ADR 0257): with the optional table in
the schema the tests case_hashes_w48u, baseline_hashes, w48v_adaptive_correctors, rules_w19c, mesh_transform_w48u and
physics_schema of rcfd-api, cli of rcfd-cli, and default_f1, project_list_f270 and tool_list_f275 of rcfd-mcp pass with no file
edited. The piston of ADR 0304 written as a flow case with a [solid] table and a solid case file and run by the library entry
gives the interface displacement history of the library set-up within 1e-12 (expected identical) and so its frequency; the report
carries the iterations and residuals of every step. A case with the table run through the ordinary path is refused with the key; a
missing patch, a missing surface set, a solid file without a transient analysis and a time step that differs between the two files
are each refused with the key and the line. A flow case without the table gives the bytes it gave before.

## Reference to check against

ADR 0257 (reading 3 and check K0: an optional table needs no golden edit) and ADR 0155; the closed form is that of ADR 0304,
reached through the files.

## Files

`crates/rcfd-api/src/schema.rs` (the optional table), `crates/rcfd-api/src/solid_coupled.rs` (new), `crates/rcfd-api/src/lib.rs`
(one `pub mod` line), the one refusal in the ordinary case-building path (a shared file: baseline hashes are run),
`crates/rcfd-api/tests/si_solid_coupled.rs`, `docs/cosimulation-protocol.md`, `docs/structural-solver.md`.

## What could make it miss

I did not read how a moving wall and its mesh smoothing are described in a flow case (`dynmesh.rs`): if `FlowWall` cannot be built
from existing keys, the table needs more keys than listed or the package is partial. The refusal in the ordinary path touches a
shared file (decision N3). If the gate fails the table is removed and the library entry takes the two files as arguments.

# Registration (2026-12-25)

Status: **REGISTERED 2026-12-25, written before any code of F-404 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Rules: `docs/process/agent-rules.md`, version 8. Branch `f404-solid-table` from 20f136a3b.

Size (agent): done; 0; 0; 0; 600000

## What is there already

| Item | What it brings | Used here |
|---|---|---|
| F-444, [ADR 0380](0380-f444-registration-cosim-participants-from-the-case.md) | the optional table `[cosim]` of the flow case and `cosim_case::fluid_from_case`: the moving wall patch, the smoothing, the flow solver and `FlowWall`; `Simulation::new` refuses the case | the whole fluid side |
| F-400, F-401 (ADR 0410, 0434) | `DynamicSolid`; the piston on an elastic bar as library calls; `ChannelMotion` | the solid side, the reference |
| F-403 (ADR 0866) | `[transient]` in the solid case file: Newmark or generalised-alpha, start at rest or from a mode, constant loads | the solid file |
| F-1123 (ADR 1079) | a set-up file that names a flow case, a solid case and pairs of patch and surface set; it runs nothing | nothing; F-1124 will hand its pairs to the entry of this item |
| F-1050 (ADR 1313 and before) | prescribed modes of a solid case on a wall, one way | the reader of a linked solid case with its sandbox check |

No case file runs a coupled case today. Three things are missing: the table that names the solid, the entry that builds both sides and runs the steps, and two ways to say in files what the piston of ADR 0434 does: its mesh motion and its release.

## Design

- **D1. `[solid]` stands beside `[cosim]`.** The stub lists the fluid patch among the keys of `[solid]`. `[cosim]` has it since F-444, with the smoothing and all checks of the fluid side. A second key for it would be a second way, so `[solid]` needs `[cosim]` and does not repeat it. Keys of the optional table `[solid]`:

| Key | Kind, default | Meaning |
|---|---|---|
| `case` | string, required | the solid case file, relative to the flow case |
| `surface_set` | string, required | the surface set of the solid that is the interface |
| `start` | `file` / `release`, `file` | `file`: as `[transient]` of the solid case says. `release`: at rest in the static solution of the solid case's loads, which fall linearly to zero over the first step |
| `mapping` | `projection` / `bilinear_projection` / `radial_basis`, `projection` | the weights of ADR 0263 and ADR 0414 |
| `support_radius` | float, 0 | radius of `radial_basis` in m; required for it, refused without it |
| `max_distance` | float, 1e-6 | largest distance in m of a wall point from the surface set |
| `update` | `aitken` / `least_squares`, `aitken` | the update of the interface force |
| `relaxation` | float, 0.5 | the first factor |
| `tolerance` | float, 1e-6 | the coupling tolerance |
| `max_iterations` | integer, 20 | the cap; a step that reaches it stops the run |
| `force_scale` | float, 0 | floor of the force in the convergence test, N |

- **D2. `cosim.smoothing_method = "channel"`**, one more value: `ChannelMotion` of ADR 0434 D5 as the mesh motion. The axis is the coordinate axis of the patch's normal, the length the largest distance of a mesh point from the wall along it, the tolerance 1e-9 of that length. The other smoothings do not give a graded channel this motion exactly. `fixed_patches` does not apply and is refused with it. The three present values keep their code.
- **D3. The entry.** `rcfd_api::solid_coupled::run_coupled_file(path)` reads a flow case and runs it; `run_coupled(&Case)` takes a case that is read. Order: checks without a mesh; the solid case (built, `[transient]` required); the time steps compared; the fluid without displacement (for the map); the map; the start of the solid and its displacement on the wall; the fluid on the moved mesh; then `coupled_step`, `transient.steps` times. `solver.end_time` is not used, as with `[cosim]`. The result holds the interface displacement of every step and a report: both files, the interface, the time step, and for every step its time, iterations, residuals and whether it converged. A step that fails stops the run with the participant, the time and the iteration at `solid`. A cancel is looked for in every step. The output files the solid case names are not written.
- **D4. One start for both ways.** The time step, loads and initial displacement of `run_transient` in `solid_case.rs` become a function that the solid run and the coupled run both call. No arithmetic changes. The solid schema is not touched, so this item does not meet F-605 (PR 738) in any digest; both edit `solid_case.rs`, in different functions.
- **D5. Refusals**, each with its key and, for a file, its line; a key left at its default takes the line of its table:

| Case | Key |
|---|---|
| the ordinary run path (`Simulation::new`, decision N3), before the refusal of `[cosim]` | `solid` |
| `rcfd serve --cosim` of such a case, whose solid would be left out without a word | `solid` |
| no `[cosim]` | `solid` |
| a patch the mesh does not have, or none | `cosim.patch` |
| a surface set the solid does not have, or none | `solid.surface_set` |
| no `[transient]`; the file is missing or has errors (they are quoted with their lines); a `[transient.speed_history]` | `solid.case` |
| `solver.dt` and the step of the solid differ by more than 1e-9 of it (the slack of `coupled_step`) | `solver.dt`; the message names `transient.time_step` and its line |
| `cosim.initial_displacement` given, which the solid gives here | `cosim.initial_displacement` |
| `support_radius` missing or not used | `solid.support_radius` |

- **D6. Gate.** The table is optional like `[cosim]`, so it is in no case text, hash or data of a case without it. Additive only: rows of the Studio inventory, one feature of the feature registry, the schema pages.

## Set-up

The piston of ADR 0434 D4: bar 4 x 1 x 1 m, Hex8 20 x 4 x 4, `E = 2e11`, `nu = 0`, `rho_s = 7850`; channel 32 x 1 x 1 m, 24 x 4 x 4 cells with expansion 15 from x = 4 m; `nu = 1e-4`; `dt = T/100`; tolerance 1e-6; `force_scale` the norm of the release forces. The channel has a graded, shifted mesh that no generator of the case makes, so it is a native mesh file. *Release*: the traction `E U/L_s`, `U = 1e-3 m`, and `start = "release"`.

The library set-up is that of `si_fsi_piston.rs` (copied, the file is not edited) with two differences, both taken from what a case fixes: `component_diagonal = true`, the default of a case since ADR 1386, and the absolute tolerance 1e-14 of the momentum solver, for which a case has no key. Its start is the static solution by `solve_static`.

## Checks

Test `crates/rcfd-api/tests/si_solid_coupled.rs`, all in the suite.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K0 | the ten test binaries the acceptance names | pass, no file edited | acceptance | pass | exact | unchanged default output |
| A1 | files against library, 1001 steps, ratio 4 with `aitken` and ratio 0.5 with `least_squares`: largest difference of any interface displacement component, over `U` | `<= 1e-12` | acceptance | 0 | exact | code verification |
| A1b | the same files against the library with the exact start `U x/L_s` of ADR 0434 | `<= 1e-8` | [tolerances.md](../process/tolerances.md), same discrete problem by two routes | 1e-12 | 1e4 | code verification |
| A2 | frequency of the history from files against the root of `k L tan(k L) = rho_s L_s/(rho_f L_f)` | `<= 0.02` | acceptance of F-401 | 1.6e-4 and 1.1e-3 | 18 | code verification |
| A3 | the report: 1001 steps, each with its iterations and as many residuals, equal to those of the library run | exact | acceptance | equal | exact | code verification |
| A4 | the refusals of D5, from files: key and line | exact | acceptance | equal | exact | code verification |
| A5 | 3:2 wall with `bilinear_projection`, and `start = "file"` from the first mode of the bar, 50 steps each: files against library | `<= 1e-12` | as A1 | 0 | exact | code verification |
| A6 | a flow case without the table: `baseline_hashes`, `case_hashes_w48u`; its data has no `solid` | exact | acceptance | equal | exact | unchanged default output |
| A7 | unedited: `cosim_case_f444`, `cosim_case_f481`, `cosim_serve_f444`, the solid case tests that cover `[transient]` | pass | rule 3 | pass | exact | unchanged default output |
| NC1 | `E` of the solid file larger by 1e-6: difference as in A1 over 50 steps | `>= 1e-10` | tolerances.md, negative control of A1 | 1e-6 | 1e4 | code verification (negative control) |
| Q1 | fmt, clippy `-D warnings`, the pull request's checks | pass | rule 7 | pass | exact | code verification |

**Mutations**, all committed and run by the pull request: MU1, the loads of `release` do not fall (A1 fails); MU2, the time steps are not compared (A4 fails); MU3, the ordinary path does not name `solid` (A4 fails).

**Decision rule.** Done if K0, A1 to A7, NC1 and Q1 hold and all mutations are caught. A miss of A1b alone, with its cause named, does not decide: it is no clause of the acceptance.

**Not covered.** The command line, MCP and the Studio (F-405, F-1124); more than one interface; output files; turbulent flows; a rotating solid; a wall that bends.

## Addendum 1: results (2026-12-25)

Code and tests fd3363a27. Hosted runs: 51782085224 (Ubuntu, 27 binaries) and 51783065548 (Windows and Ubuntu, with the numbers). The numbers of A1 to A5 and NC1 are the same on both systems.

| Id | Limit | Measured | Met |
|---|---|---|---|
| K0 | the ten binaries pass, no file edited | pass (51782085224) | yes |
| A1 | `<= 1e-12` | 0 and no value differs in bits, ratio 4 (`aitken`) and ratio 0.5 (`least_squares`), 1001 steps each | yes |
| A1b | `<= 1e-8` | 1.10e-10 (ratio 4), 5.95e-11 (ratio 0.5) | yes |
| A2 | `<= 0.02` | -1.06e-3 (ratio 4), 1.56e-4 (ratio 0.5) | yes |
| A3 | exact | 1001 of 1001 steps with the iterations and residuals of the library, at most 3 iterations | yes |
| A4 | exact | 15 refusals from files with key and line; the ordinary path and the host at `solid` | yes |
| A5 | `<= 1e-12` | 0 and 0, no value differs in bits | yes |
| A6 | exact | `baseline_hashes`, `case_hashes_w48u` pass; the data and text of a case without the table do not hold it | yes |
| A7 | pass | the three `[cosim]` binaries, `si_solid_case_dynamic`, `solid_case_transient_rigid_f1255` pass on Ubuntu; `si_solid_case_dynamic_default_bits` passes on Windows (see below) | yes |
| NC1 | `>= 1e-10` | 1.00e-6 | yes |
| Q1 | pass | fmt and clippy clean here; the pull request's checks decide | open until they are green |

`si_solid_case_dynamic_default_bits` fails on Ubuntu in both runs: the `.vtu` digests of five static files differ. In run 51783065548 it was also run at 20f136a3b, without this work, and fails there with the same five names. Its digests hold for Windows, where the gate runs; this work does not change it.

The three mutations (`si_solid_coupled.mutation.patch`, `.step`, `.path`) are run by the pull request's check, which passes only if all are caught.

**Decision.** F-404 is done once the pull request's checks are green: no limit is missed.

**Differences from the stub.** The table does not name the fluid patch; `[cosim]` does (D1). The enumeration `cosim.smoothing_method` has one more value, `channel` (D2).

**Not proven.** Bit identity is with a library set-up that has the two settings a case fixes, not with the file `si_fsi_piston.rs` as it stands (momentum tolerance 1e-16 there). `radial_basis` is reached by the refusals only; its map is checked in ADR 0414. The two smallest things a user will miss are the absolute tolerance of the momentum solver, which has no key, and output files of a coupled run.

### Open questions for the maintainer

None.

### For the lead: roadmap entries

> F-404: done (ADR 0307). F-1124 can call `solid_coupled::run_coupled` with a case whose `[cosim]` and `[solid]` hold the pair of the set-up. F-405 has the entry and its report to put behind a command and a tool.

## Addendum 2: `[solid]` is a part of the feature `cosim` (2026-12-25)

Written before the runs of this addendum. The pull request's check failed in `feature_toggle_f1115` (L1b, L3c; L2b counts the same): it pins 74 registry features, and D6 had added a 75th, `coupled_solid`. Addendum 1 missed this, as its runs did not hold that binary.

The row was wrong on its merits. A `[solid]` alone is always refused, so it is no feature that can be on by itself, and switching `cosim` off left such a refused case behind. Changes, which replace the feature row of D6:

- **The registry** lists `solid` among the settings tables of `cosim`; the row is gone. `set_feature` with `cosim` takes the parameters `solid.*`, and `list_features` shows the variants of both tables there.
- **Switching a feature off** also removes its settings tables that stand beside the table of its switch. No other feature that is off by absence has one, so no other result changes. The undo of a recorded "on" is as before.
- **The ordinary path** reports the problems of `solid_coupled::check` after its refusal at `solid`, so that a `[solid]` without `[cosim]` is told what is missing (the rule of the row did that in `validate_case`).

What is lost: `validate_case` names the missing `[cosim]` only when it builds the simulation, so not for a case whose mesh cannot be built; the row's rule did not need the mesh. `list_features` has no entry of the name `coupled_solid`.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A8 | `cosim` on with `solid.*` writes both tables; the off form gives the settings of the text before; `[solid]` alone is refused at `solid` with the missing table named | exact | this addendum | equal | exact | code verification |
| K1 | unedited: `feature_toggle_f1115`, the `feature_registry_*` tests, `set_feature_f1115`, `list_features_*`, the `validate_case_*` tests of features, the schema and inventory tests | pass | rule 3 | pass | exact | unchanged default output |

Fourth mutation, `si_solid_coupled.off.mutation.patch`: the off form leaves `[solid]`; A8 fails.

**Results.** Run 51813490959 (Windows, the commit of this addendum before these lines), 33 binaries, 176 tests, none failed. A8 met. K1 met with no existing test edited: `feature_toggle_f1115` counts 74, 74 and 73 as on main. Mutations: as in addendum 1, the pull request's check runs all four.
