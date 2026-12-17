# ADR 1200: F-054 and F-129, published flame references, the one-step flame temperature and the flamelet table file (scoping record)

Status: RECORDED 2026-12-16, a scoping record. It registers no check. It states what exists of F-054 and F-129, what
their acceptances still ask, which public sources each clause needs, the parts issued from it (ADRs 1201 to 1203), what
is blocked and the questions for the maintainer. Each part's own registration fixes its limits before any code.

Written by a controller of the lead (Claude Opus 5.5, `claude-opus-5-5`) on the branch `ctl-f054-f129-combustion` at
origin/main 5e699d995, by the lead's controller rules of 2026-12-16 (`w49i-work/controller-rules.md`, outside the
repository). The ADR range of this controller is 1200 to 1209.

## The items

- F-054, acceptance: "Methane one-step jet flame temperature within published band". Status partial (ADR 0027, 0037).
- F-129 (deps F-054, F-042), acceptance: "A methane jet flame temperature profile and lift-off trend compare with a
  public benchmark (e.g. Sandia flames); the flamelet library reader is documented". Status partial (ADR 0053).

Both gaps say the flame acceptance was not attempted because no published number was verified.

## What exists (main 5e699d995)

- Cell chemistry, CHEMKIN reader, finite-rate, eddy-dissipation, EDC closures: `crates/rcfd-reactor/src/cell.rs`,
  `mech.rs`; the case section `chemistry` in `crates/rcfd-api/src/chemistry.rs` (ADR 0027 D3). The species live in the
  constant-density incompressible solver only, and heat release uses a constant `cp` (ADR 0027 D1 and "Scope", lines
  27 to 41). The variable-density solver (`fluid.density = ideal_gas`, ADR 0005) is laminar and carries no species
  (`crates/rcfd-api/src/schema.rs`, line 1841: "ideal-gas density rho = p/(R T), total-enthalpy energy equation,
  laminar").
- 0D toolkit: constant-pressure and constant-volume adiabatic batch reactors with NASA-7 thermo
  (`crates/rcfd-reactor/src/reactors.rs`, `run_batch` line 228, `BatchKind` line 19, `Energy` line 10), HP equilibrium
  (`equil.rs`).
- Mixture fraction with an HP equilibrium table and the beta-PDF (`mixfrac.rs`), the steady flamelet solver and the
  table `FlameletTable` (`flamelet.rs`, struct at line 474, `from_rows` line 489, `lookup` line 540, `mean` line 556),
  the progress variable (`progress.rs`). All are libraries without case keys. A flamelet table is built in memory only:
  there is no file reader, so there is nothing to document yet (`docs/audit/partials-group-9.md`, lines 98 to 106).
- GRI-Mech 3.0 mechanism and thermo are a fetched data set (`validation-data/manifest.json`, id `gri-mech-30`, fetched
  into the ignored `validation-data/data/`), used by `crates/rcfd-reactor/tests/combustion.rs` line 15.
- Reference data: `docs/reference-data.d/0000-base.part` line 1166 records "Sandia flames D to F, any published flame |
  not used | no comparison attempted".

## What the acceptances still ask, and the sources each clause needs

| Clause | What it needs | Source needed | State |
| --- | --- | --- | --- |
| F-054: one-step methane jet flame temperature within a published band | a reacting turbulent jet with variable density (species in a variable-density RANS solver), a one-step CH4 mechanism, a published jet-flame temperature band | a public jet-flame measurement (the TNF/Sandia piloted CH4/air flames are the candidate); a published one-step CH4 mechanism | blocked on the solver (no variable-density RANS with species); the reference is read by part 1 |
| F-054, proxy that can proceed | the one-step mechanism's adiabatic flame temperature against a public thermodynamic source | NASA-7 polynomials of GRI-Mech 3.0 (`gri-mech-30`) and an independent public table (NIST-JANAF); an open published T_ad band | part 2 |
| F-129: methane jet flame temperature profile compared with a public benchmark | the same variable-density RANS solver with transported mixture fraction and variance, flamelet or equilibrium lookup of density and temperature, an axisymmetric piloted-jet case | TNF piloted CH4/air flame data (Sandia flame D) | blocked on the solver; reference read by part 1 |
| F-129: lift-off trend | a lifted flame benchmark | to be found by part 1; the Sandia piloted flames C to F are, as far as recalled, attached flames (UNVERIFIED, from `docs/audit/partials-group-9.md` line 103) | question 1 |
| F-129: the flamelet library reader is documented | a file format for a flamelet table, a reader, its documentation | none (a format defined here) | part 3 |

A controller check of 2026-12-16 (WebFetch of `https://tnfworkshop.org/data-archives/pilotedjet/ch4-air/`, summary of
the page only) found links to `pmCDEF.zip` (scalar data, flames C to F), `LongRecordsFlameD.zip`, `TUD_LDV_DEF.zip`
(velocity) and `SandiaPilotDoc21.pdf`, no registration step and no terms on that page. Terms may be in the PDF. No
number was read by the controller; part 1 reads and records them.

## Parts

| Part | Branch | ADR | Item | Starts from | Owns | Rust | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 reading | `f054-flame-reference-reading` | 1201 (record) | F-054, F-129 | this record's commit | `docs/adr/1201-*.md`, `docs/reference-data.d/1201-F-054.part`, new entries appended to `validation-data/manifest.json`, new files `validation-data/reference/f054_*.csv` (only numbers whose terms allow it) | no | no (docs only; `docs_site` locally) |
| 2 one-step flame temperature | `f054-one-step-methane-flame-temperature` | 1202 (registration) | F-054 | part 1's finished head | `docs/adr/1202-*.md`, `crates/rcfd-reactor/tests/f054_one_step_methane.rs` and its `.mutation.patch`, `crates/rcfd-reactor/tests/data/f054_*` (new), `docs/reference-data.d/1202-F-054.part`, `docs/roadmap/proposals/1202-F-054.json` | tests only | one full gate |
| 3 flamelet table file | `f129-flamelet-table-file-reader` | 1203 (registration) | F-129 | this record's commit | `crates/rcfd-reactor/src/flamelet_file.rs` (new), one `pub mod` line in `crates/rcfd-reactor/src/lib.rs`, `docs/flamelet-table-format.md` (new), `crates/rcfd-reactor/tests/f129_flamelet_table_file.rs` and its `.mutation.patch`, `docs/adr/1203-*.md`, `docs/roadmap/proposals/1203-F-129.json` | yes | one full gate |

Order: parts 1 and 3 start at once (no shared file). Part 2 starts from part 1's finished head, since it cites the
numbers part 1 records. ADRs 1204 to 1209 are kept for amendments and later parts.

Run lengths registered here (local, release, `CARGO_BUILD_JOBS=2`, one at a time): part 1 builds nothing; part 2 runs
one 0D batch reactor per equivalence ratio, a few seconds each, under 2 minutes in all after the build; part 3 runs
table round trips of under a second after the build. No part runs a CFD case. The hosted gate takes about two hours and
is not held by an agent.

## Blocked and not scoped (for the lead to schedule)

- The reacting jet. Neither acceptance's flame clause can run on main: species and heat release live only in the
  constant-density solver, and the variable-density solver is laminar. Proposed follow-ups (numbers from F-1209, the lead
  renumbers):
  - F-1209 Variable-density RANS with transported mixture fraction, its variance and a table lookup of density and
    temperature (deps F-054, F-129, F-042). Acceptance handed to its registration: the beta-PDF mean of a stored table
    reproduced through the case tree on a frozen field, and density from the table to 1e-12 relative.
  - F-1210 Sandia flame D, steady axisymmetric RANS with a flamelet or equilibrium table (deps F-1209): centreline mean
    temperature and mixture fraction within a band registered from the TNF data read by ADR 1201. Run: an axisymmetric
    wedge of about 3e4 to 1e5 cells, several thousand steady iterations; the expected wall time is more than 30 minutes
    on 4 threads (an estimate, not measured), so the run is the lead's to schedule, not a part's to start.
  - F-1211 The F-054 clause: the same jet with the one-step mechanism and eddy-dissipation (deps F-1209, ADR 1202),
    temperature within the published band of the TNF data. Same run size and the same scheduling note.
  - F-1212 Lift-off trend against a public lifted-flame data set (deps F-1209), depending on question 1.
- Data that needs registration or forbids redistribution: if part 1 finds that, the files are the maintainer's to fetch
  and the clause stays blocked; only the numbers' locations are recorded.
- Not in scope: G-equation, BML, coherent-flame, thickened-flame, spark and ignition models; a GRI flamelet table of
  methane; non-unity Lewis numbers; radiation. They stay in the items' gaps.

## Questions for the maintainer

1. Lift-off trend. If part 1 confirms that the Sandia piloted flames are attached, the lift-off clause of F-129 needs
   another benchmark. Options: (a) split the clause to a new item on a public lifted-flame data set (for example a
   vitiated-coflow lifted flame, if part 1 finds one with open data); (b) drop the lift-off clause; (c) keep the
   wording. Recommended: (a).
2. "The flamelet library reader is documented". Options: (a) a file format defined in rcfd, documented in the repository
   (part 3); (b) a reader of another program's flamelet output, which would need that format's public documentation.
   Recommended: (a) now; (b) as a later item if a user needs it. Part 3 proceeds with (a), which changes no default.
3. Published data without a stated licence (the TNF files, if their PDF states no terms). Options: (a) commit a small
   extract (`validation-data/reference/f054_*.csv`) of the numbers read, with citation, as other entries of
   `validation-data/manifest.json` do (`LicenseRef-published-numeric-data`), and fetch the archive at test time into the
   ignored `data/` folder; (b) record the numbers read with their locations in the reference-data part and the manifest
   entry with URL and sha256 only, no extract file. Recommended: (a), the repository's existing practice. Part 1 does (b)
   until the answer, unless the documentation grants redistribution, in which case it does (a).
4. Scheduling of F-1210 and F-1211 (more than 30 minutes each): the lead's call.

## Answers of the maintainer (2026-12-16)

Relayed by the lead on 2026-12-16. The lead put its own recommendations to the maintainer, and the maintainer answered
"take your reccomendations" (quoted as relayed). The recommendations below are the lead's.

1. Lift-off trend: split into its own item on a public lifted-flame data set (option (a) of question 1).
2. The flamelet table reader reads a format defined in rcfd and documented in the repository (option (a) of question 2);
   part 3 proceeds on it.
3. Not this record's recommendation. The lead recommended against committing an extract of data that carries no stated
   licence into a public repository. So no TNF data file is committed: part 1 commits a fetch script and a manifest entry
   only (URL, file name, size and SHA-256 of what the agent downloaded into its scratch folder, the page it was read from,
   the date, and the statement that no terms were found on that page), following the existing practice of the
   `validation-data` fetch scripts. Any number a later check needs is read at run time from the manifest's file, and the
   test skips when the file is absent, as the data-gated tests do.
4. Long runs (F-1210, F-1211 of the proposals above) are the lead's to schedule later; none is started now.

## Addendum: parts 1 and 3 reviewed by the controller (2026-12-16)

- Part 1, `f054-flame-reference-reading`, head 9f172cf21 (ADR 1201): one commit on e00384be4 touching ADR 1201,
  `docs/reference-data.d/1201-F-054.part`, `validation-data/fetch_f054.py` and `validation-data/manifest.json`; no Rust
  source, no data file; worktree clean. Accepted against its brief.
- Part 3, `f129-flamelet-table-file-reader`, head f1e27ae6d (ADR 1203): the registration 5f1c69ac6 is the first commit
  and alone (one file); the diff from e00384be4 touches only the files its brief owns (`flamelet_file.rs` new, one line
  of `lib.rs`, its test and mutation patch, `docs/flamelet-table-format.md`, ADR 1203, `docs/roadmap/proposals/1203-F-129.json`);
  worktree clean. Gate run 49894481054 at f1e27ae6d: conclusion success (checked with gh); the agent reports 4 of 4
  shards and 0 failed tests against 5 in base run 49802544622. The gate branch is deleted from origin (checked with
  `git ls-remote`). The gate result is not in ADR 1203 because the head was not changed after the gate. Accepted: the
  clause "the flamelet library reader is documented" is met by its registered rule; F-129 stays partial. Finding: no
  page links to `docs/flamelet-table-format.md`.
## Addendum: part 2 reviewed by the controller (2026-12-16)

- Part 2, `f054-one-step-methane-flame-temperature`, head ea8cbda2c (ADR 1202), on part 1's head 9f172cf21: the
  registration a12a7359d is the first commit and alone (one file); then the code and tests (cbed8ba83), addendum 1 with
  the mutation and the proposal (a23464d49, the gated head), addendum 2 with the gate run (ea8cbda2c, ADR only). The diff
  from 9f172cf21 touches `crates/rcfd-reactor/src/mech.rs`, `json.rs`, its test and mutation patch, ADR 1202,
  `docs/reactor-and-acoustics.md` (lines 39-40) and `docs/roadmap/proposals/1202-F-054.json`. Worktree clean.
  `git ls-files validation-data` lists no new file (no fetched data tracked; `fetch_f054.py` came from part 1).
  Gate run 49899962574 at a23464d49: success (checked with gh); gate branch deleted from origin (checked with
  `git ls-remote`).
- Shared library change, checked by reading the diff 9f172cf21..ea8cbda2c, not by a run of mine: `Reaction` gains
  `orders`, empty unless a `FORD` line is present. With it empty, the rate of progress takes the unchanged `conc`
  path, `A` keeps the conversion of `parse_reaction` (the re-conversion loop acts only on reactions with orders), and
  `to_json` adds the key `orders` only when non-empty, so every mechanism without `FORD` parses and writes the same
  values and bytes as before. `from_json` reads an absent key as empty. The one behaviour change is that `FORD`, which
  was a located error, is now accepted for elementary irreversible reactions. The agent reports `baseline_hashes`
  passed. Caveat: the gate fetches no data, so the GRI-Mech-based tests of `rcfd-reactor` and this work's data-gated
  checks (B1 to N1) ran there as skips; their results are the agent's local measurements.
- Deviation weighed: the agent ran `validation-data/fetch_f054.py` into the ignored data folder before any code. It
  commits nothing fetched and reads only public pages the manifest names; accepted.
- Accepted: the registered part is met by its rule; F-054 stays partial (the jet clause is not run). Open question of
  the agent, for the maintainer: data-gated checks pass in the gate as skips; (a) a fetch step in `gate.yml`
  (recommended by the agent and by this controller), (b) local only, (c) commit the thermo records.

## Merge order (controller's recommendation)

1. `ctl-f054-f129-combustion` at the commit of this addendum (ADR 1200, briefs, answers, reviews).
2. `f054-flame-reference-reading` at 9f172cf21 (ADR 1201).
3. `f129-flamelet-table-file-reader` at f1e27ae6d (ADR 1203).
4. `f054-one-step-methane-flame-temperature` at ea8cbda2c (ADR 1202; contains 9f172cf21).