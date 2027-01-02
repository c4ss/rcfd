# ADR 1907: F-1851 registration: a run that goes on from a saved state names the settings that changed

Status: **REGISTERED 2027-01-02, written before any code of F-1851 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: c608ab420 of the main branch.

Size (agent): done; 0; 0; 0; 90000

## What happens today

A steady run is saved and continued with three other scheme keys. It runs on without a word. Reported by a user.

What the files hold of the case, read from the source:

| File | What it says about the settings | What is compared |
| --- | --- | --- |
| flow at constant density, steady and in time, laminar and with a two-equation model (`sim/restart.rs`) | `component_diagonal`, `independent_of_numbering`, the turbulence model, `bc_kind` of some patches, whether there is energy; the mesh itself | mesh, model and kinds are refused; the first two go into the report of `restart.from` only, so `--continue-from` does not say them |
| steady gas (F-1843, ADR 1899, not on the main branch yet) | the same, and the whole `[fluid]` with its defaults | three keys of the gas are refused, every other key of `[fluid]` is a warning |
| static contact solve of a solid, form 5 (ADR 1743, ADR 1873, not on the main branch yet) | no setting, a hash for each of mesh, materials, constraints, contacts, loads | another hash is refused; what is in no hash is not noticed |
| cycle of load states of a solid, form 3 (ADR 1873, ADR 1883, not on the main branch yet) | no setting, a list of names with a hash each | as above |

So no file has the settings. A hash can say that something differs, but not which key, nor its value then.

## Design

- **D1, what goes into a flow file.** `meta.settings`: the whole settings tree of the run as JSON, defaults included. `meta` is JSON and every reader skips entries it does not know, so the kinds, the versions and the sections stay, and a program of today reads a new file. This is one place in `save_restart`, for every engine, and a gas file gets it there too.
  - *Why not only what differs from the defaults.* The reader would have to fill in the rest with its own defaults. Where a default has changed since, it would say "same" about a setting that is not. This has happened: `component_diagonal` (ADR 1386, amendments 2 and 3). The whole tree of today has 801 values and 16.5 kB without boundaries, and 2 kB for each boundary. A file has the mesh and the fields, so it grows by less than 1 % from about 10 000 cells on.
- **D2, the solid files** (part 2, after the solid forms are on the main branch). The settings follow the state as a block of their own with its own length and mark at the end of the file. `solid_case/checkpoint.rs` writes it and takes it off before `keep.rs` reads the state. The numbers and the content of form 5 and of form 3 of a cycle stay. A solid case has no tree with defaults, so the block has the case as it was written, and a key that one side lacks is "not given".
- **D3, the comparison.** Every value of the two trees, by its path. Both are compared as they come back from JSON text, so that reading a number cannot make a difference. An entry that only one side has (a boundary, a source) is one difference. A key that the program of the file did not know is a difference only if the case gives it another value than its default.
- **D4, the rule for a change without a word.** *A setting is free if its value cannot change the state after the next iteration or step that ends neither the run nor at the end time.* It decides only when a run ends, or what is watched, computed from the state and written. Nobody judges whether a change is small or usual. By this rule free are:
  - the sections `title`, `reports`, `convergence`, `iteration_means`, `statistics`, `postprocessing`, `decomposition`, `restart`, `chain`, `study`, and `output` without `write_times` and `write_time_interval`, which change the time step;
  - of `solver`: `max_iterations`, `min_iterations`, `tolerance_u`, `tolerance_p`, `stop_when`, `end_time`, `steady_divergence_guard`, `divergence_courant_limit`, `pressure_lag_check`.

  Threads, `--max-steps` and the other options of the command are not in the tree. Every other key is named, also a new one that nobody has thought about: the list is of the free ones. Row R1 measures the rule for each entry of the list; an entry that fails goes from the list, and an addendum says so.
- **D5, the warning SV340.** One set-up warning with every difference as `key: then, now`, on stderr and as a `warning` event with the rule and the list, from `rcfd run --continue-from`, `run.headless` with `continue_from`, and the runs of a project, which use the first. No run is refused that is not refused today, and today's refusals come first and keep their words. `restart.from` has the same warning where its report says `exact`. Where a steady solution starts a run in time or another mesh, other settings are the purpose, and nothing is said.
- **D6, files of today.** SV340 says: "the file does not say with which settings it was written".
- **D7, `[fluid]` of a gas file** is left to the warning of ADR 1899 D4, so that no key is named twice.

No default changes and no result of a run changes. A restart file gets the entry of D1.

## Checks

| Row | Check | Limit | Source of the limit | Kind |
| --- | --- | --- | --- | --- |
| S1 | saved and continued with the same case, steady laminar, steady `k_omega_sst`, steady with energy, `piso`, `pimple`: no SV340 | 0 | D5 | code verification |
| C1 | the same five, one changed key of the schemes each: one SV340 that names this key, both values and no other | as said | D5 | code verification |
| C2 | three changed keys, one of them of a boundary, and a boundary's value that is new: each is named | as said | D3 | code verification |
| F1 | another report, `max_iterations`, end time and output: no SV340 | 0 | D4 | code verification |
| R1 | the rule of D4, measured: for every free key of `solver`, and one value of every free section that the case takes, another value and 3 more iterations or steps from one file, steady `k_omega_sst` and `pimple`: fields, flux and turbulence arrays | 0 bits differ | D4; row 1 of [the tolerance table](../process/tolerances.md) | code verification |
| R2 | the same with `output.write_time_interval` in `pimple`: the state differs, and SV340 names it | differs | D4 | negative control |
| O1 | the files of older programs in the test data: continued, SV340 has the sentence of D6 | 1 each | D6 | code verification |
| O2 | a file with a key that this program does not know, and a file that lacks a key of today: the first is named, the second is named only where the case gives no default | as said | D3 | code verification |
| B1 | continued from a file with settings of another case and from the same file without `meta.settings`: every field file and every iteration line | equal bytes | no result changes | unchanged default output |
| W1 | another mesh and another turbulence model: refused with the words of today and no SV340 | as today | D5 | code verification |
| P1 | through the program: stderr and the status event of `rcfd run --continue-from`, and `run.headless` | 1 each | D5 | code verification |
| M1 | planted fault: the comparison skips the section `solver`; C1 falls | caught | rule of the mutations | negative control |

The rows of part 2, for both solid forms, are S1, C1, F1, O1 and B1 with a static contact case and a cycle of load states. Its list of free keys follows from the rule of D4 and is an amendment before its code.

## Not covered

- The content of a file that a setting names (a table, a user function): the same name with another content is not noticed.
- Whether a change is harmful. The warning names it.
- A solver that is chosen by the machine (`linear_solver.device = "auto"`).

## For the lead: roadmap entry

F-1851, "A run that goes on from a saved state names the settings that changed": new; part 1 for flow and gas, part 2 for solids.

## Amendment 1 (2027-01-02, before any code)

Read for this: the tests of the main branch that compare the bytes of restart files. No limit changes.

- **D1: the free settings of D4 are not in the file.** Existing rows compare, byte by byte, the file of one go with that of a run started by `--restart-from` and with that of the second stage of a chain. Their cases differ in `restart.from`, `chain` and `max_iterations`. A file with these keys would differ although the state is the same. Without them equal cases give equal files: no folder for results, no time, and the keys stand in their sorted order. A path that a case gives for a table or a user function is in the file as the case gives it.
- **D4: `mesh.file` is free too.** The file holds the mesh itself, and another mesh is refused.
- **D5: `restart.from` does not warn.** It starts a run from a solution, and a chain uses it to change settings on purpose from stage to stage. Its report gets the entry `settings` with the differences where it says `exact`.
- **D3: another version.** A key of the file that this program does not know is named with "not known here". It is no error.
- **D4: `statistics` is not free.** A run with statistics writes no file and continues from none, so the rule cannot be measured for it.
- Row R1 does not measure `mesh.file`, `title`, `restart`, `chain` and `study`, which no solver reads. It fails when the list has any other entry that it does not measure.
- Row O3, new: the file of the same case with another `output.directory`, another `max_iterations` and a `restart.from` has the same bytes of `meta.settings`. Limit: equal. Code verification.
