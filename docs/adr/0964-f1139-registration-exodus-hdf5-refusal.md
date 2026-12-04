# ADR 0964: F-1139 registration: netCDF-4 (HDF5) Exodus files in the flow case sent to the Exodus reader's refusal

Status: **REGISTERED 2026-11-30, written before any code of F-1139 and before any run of its checks.** Before this text
nothing of F-1139 was written in the repository and nothing was run: the files under "What was read" were read. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1139-exodus-hdf5-refusal.md` ([the brief](briefs/f1139-exodus-hdf5-refusal.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1139-exodus-hdf5-refusal`, at
the brief's commit 092e5b32. Scratch folder `E:/projects/cfd/w49i-work/f1139-exodus-hdf5-refusal-scratch`. Parent:
[ADR 0958](0958-f1127-registration-exodus-flow-case.md), its question 2 answered (b).

Size (agent): todo; 1; 0; 1; 110000

## The item

The acceptance of F-1139, read from `docs/roadmap.json` with a script (the item's record only):

> Every limit not stated here is registered in the ADR before the run. A file named .exo or .e whose bytes start with the HDF5 signature is sent to the Exodus reader in the flow case and the command line, which refuses it naming ADR 0048 D7 (netCDF-4 not read) instead of the Fluent HDF5 refusal; a Fluent .cas.h5 and every other file keep their path and message. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Clauses: **c1** in the flow case, a file named `.exo` or `.e` whose bytes start with the HDF5 signature is sent to the
Exodus reader, which refuses it naming ADR 0048 D7, instead of the Fluent HDF5 refusal; **c2** the command line does the
same; **c3** a Fluent `.cas.h5` keeps its path and message; **c4** every other file keeps its path and message; **c5**
defaults keep their bits, and `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work; ADR 0958 in full (the reading list); ADR
0951 lines 118 to 135 (source S6, the HDF5 signature `\211HDF\r\n\032\n` of the HDF5 File Format Specification, section
II.A, read and located there; D2: a file with that signature at byte 0, 512, 1024, ... is refused naming ADR 0048 D7) and
lines 200 to 210 (the sample `exodus_netcdf4_signature.exo`: the 8-byte signature followed by 56 zero bytes); the
[tolerance table](../process/tolerances.md) rows "Bit-identity of default output" and "Same discrete problem by two
routes". Code, at 092e5b32:

- `crates/rcfd-api/src/sim.rs` lines 680 to 740: `starts_with_netcdf_magic` and `build_untransformed_mesh` (a folder as
  OpenFOAM, the native magic by `native_mesh`, a file starting with `CDF` by `rcfd_io::exodus::read_file` (F-1127), every
  other file by `rcfd_io::read_msh_file`; an error becomes the diagnostic `mesh.file` with `<path>: <error>`).
- `crates/rcfd-io/src/lib.rs` lines 40 to 70 (`read_msh_with_notes`: Fluent when the first non-blank byte is `(` or the
  file starts with gzip's signature or with `\x89HDF`, else Gmsh); `crates/rcfd-io/src/fluent.rs` lines 640 to 655 (a
  source starting with `\x89HDF` is refused: `HDF5 (.cas.h5) files are not supported yet; export an ASCII or binary
  .msh/.cas file`); `crates/rcfd-io/src/exodus.rs` lines 1 to 30 (`EXTENSIONS`, `HDF5_SIGNATURE`, the 8 bytes of S6),
  415 to 430 (`has_hdf5_signature`: byte 0, 512, 1024, ...) and 485 to 500 (`read_bytes_with_report` refuses such a file
  first: `netCDF-4 (HDF5) files are not read: no HDF5 reader is adopted (ADR 0048 D7); write the file in netCDF classic or
  64-bit-offset form`).
- `crates/rcfd-cli/src/main.rs` lines 800 to 860 (`is_exodus_input` and `read_mesh`: the extension `exo` or `e`, any
  letter case, goes to `rcfd_io::exodus::read_file_with_report` before every other branch except a folder; `toml` and
  `json` are cases built by `rcfd_api::sim::build_mesh`; an extension no branch takes is refused with `cannot tell the
  mesh format of`).
- `crates/rcfd-api/src/mesh_preview.rs` lines 337 to 350 (`file_cells` gives `None` for a file starting with `\x89HDF`).
- The tests that name the data folder or the netCDF-4 sample: `crates/rcfd-api/tests/exodus_flow_f1127.rs` in full (F2
  below), its committed mutation patch `crates/rcfd-api/tests/exodus_flow_f1127.mutation.patch` (its hunk is the
  `starts_with_netcdf_magic` line of `sim.rs` with the two comment lines and the `read_file` line after it as context),
  `crates/rcfd-cli/tests/exodus_cli_f1127.rs` lines 1 to 40 and 140 to 175 (C3 already expects `check-mesh` of the
  netCDF-4 sample to exit 1 naming `ADR 0048 D7`), `crates/rcfd-io/tests/exodus_f1036.rs` line 163,
  `crates/rcfd-api/tests/exodus_solid_f1036.rs` lines 171 to 177 (the solid case's refusal), and
  `crates/rcfd-api/tests/native_mesh_f1087.rs` lines 646 to 688 (H1: twelve named Gmsh samples, not the folder).

No outside source is needed: the signature is ADR 0951's S6, and this item only routes files to the reader that already
refuses them. Arithmetic beforehand: none.

## Findings of the reading (before any code)

**R1, an existing test fails under any design that meets c1.** ADR 0958's row F2
(`crates/rcfd-api/tests/exodus_flow_f1127.rs`, `f2_dispatch_by_magic_keeps_every_other_path`) lists every file of
`crates/rcfd-io/tests/data`, and for every file that does not start with `CDF` it requires the flow case's outcome to equal
"the old path", `rcfd_io::read_msh_file`'s outcome, message for message. The folder holds ADR 0951's sample
`exodus_netcdf4_signature.exo`, whose bytes start with the HDF5 signature (read with `od`: `211 H D F \r \n 032 \n`, then
zero bytes) and whose name ends in `.exo`. ADR 0958's Addendum 1 records its outcome under F2: "the netCDF-4 sample keeps the
Fluent HDF5 refusal". c1 asks for exactly this file, in the flow case, to get the Exodus reader's refusal instead. So F2
fails on that one file once c1 holds, whatever the code. The sample is not new (it cannot be generated elsewhere instead),
and moving it would edit the three existing tests that name it by path. The brief says: if the design seems to need an
existing test changed (for example one that lists every file of a data folder), stop after the registration and report it.
**This work therefore stops after this registration**; the design and checks below are registered for the issue that
follows the maintainer's answer to open question 1.

**R2, the command line already meets c2 for a file it is given.** `read_mesh` sends every file with the extension `exo`
or `e` (any letter case) to the Exodus reader (F-1127), so `rcfd check-mesh` and `rcfd convert` of an HDF5 `.exo` or `.e`
file already refuse it naming ADR 0048 D7 (ADR 0958 C3 checks it for the sample). What the command line does not yet do is
a case file (`.toml`, `.json`) whose `mesh.file` names such a file: it is built by `rcfd_api::sim::build_mesh`, so it
follows the flow case (D3). `crates/rcfd-cli/src/main.rs` needs no edit.

## Design

**D1, which files.** A file is sent by this item when both hold: its extension is `exo` or `e` in any letter case
(`rcfd_io::exodus::EXTENSIONS`, compared with `eq_ignore_ascii_case`), and its first 8 bytes equal
`rcfd_io::exodus::HDF5_SIGNATURE` (S6's signature at byte 0, as the acceptance says "start with"). A file shorter than 8
bytes, or that cannot be opened, is not sent. A file with only the 4-byte prefix `\x89HDF`, or with the signature at byte
512 only, is not sent.

**D2, no file read today changes path.** Every file that starts with the signature starts with `\x89HDF`, so
`read_msh_with_notes` gives it to the Fluent reader, which refuses it (`fluent.rs` line 650) before reading anything. Such
files are refused today, in the flow case, whatever their name; D1 changes the message of those named `.exo` or `.e` and
nothing else. A `.cas.h5`, `.h5`, `.cas`, `.msh` or unnamed HDF5 file keeps the Fluent refusal; a Gmsh file named `.exo`
keeps the Gmsh reader (it does not start with the signature).

**D3, the flow case** (`sim.rs`, `build_untransformed_mesh`): a new `else if` branch after the `CDF` branch of F-1127 and
before `read_msh_file`, calling `rcfd_io::exodus::read_file` for a file of D1, through a small private function beside
`starts_with_netcdf_magic`. The error becomes the same diagnostic `mesh.file` with `<path>: <error>` as every reader's.
The `CDF` branch's line and the three lines after it are not changed, so the committed patch
`crates/rcfd-api/tests/exodus_flow_f1127.mutation.patch` still applies (checked with `git apply --check`, row G1).

**D4, the command line.** No edit (R2). A case file naming an HDF5 `.exo` or `.e` file gets D3's refusal through
`build_mesh`.

**D5, what is not edited.** Every reader (`exodus.rs` included: its message already names ADR 0048 D7),
`read_msh_with_notes`, `mesh_preview.rs`, the solid case, `crates/rcfd-cli/src/main.rs`, every existing test, ignored
record and committed patch, every golden and hash table. No new key, no new dependency, no new data file: the samples of
the new tests are the existing `exodus_netcdf4_signature.exo` and files the tests write at run time in a temporary folder
(the brief's generator-script sample is not needed, and a new file in the data folder would also change F2's list).

## Checks

Every check runs in the release profile, once, as registered. Each test prints its numbers and `met` or `MISSED` before its
one assertion. "The old path" of a file in the flow case is `rcfd_io::read_msh_file`, its error given as
`mesh.file: <path>: <error>`; "the Exodus outcome" is `rcfd_io::exodus::read_file`'s, given the same way. "The signature
file" is the 8 bytes of `HDF5_SIGNATURE` followed by 56 zero bytes (the bytes of the sample). The new test files are
`crates/rcfd-api/tests/exodus_hdf5_f1139.rs` (H1, K1, K3, K4) and `crates/rcfd-cli/tests/exodus_hdf5_cli_f1139.rs` (H2, K2).

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| H1 | c1 | flow cases `[mesh] source = "file"` naming `exodus_netcdf4_signature.exo` of the data folder, copies of it named `n4.e`, `N4.EXO` and `n4.E`, and a file `big.exo` of the signature followed by 4096 zero bytes: each refused with one diagnostic, equal to the Exodus outcome, containing `ADR 0048 D7` and not containing `HDF5 (.cas.h5)` (`h1_flow_case_sends_hdf5_exo_to_the_exodus_reader`) | 5 of 5 | the acceptance (c1) | 5 of 5 | 1 | code verification |
| H2 | c2 | the binary: `rcfd check-mesh` and `rcfd convert <f> out.vtu` of the sample, of its copy `n4.e`, and of a case file `case.toml` naming the sample: exit 1, stderr containing `ADR 0048 D7` and not `HDF5 (.cas.h5)`, no `out.vtu` written (`h2_cli_refuses_hdf5_exo_naming_d7`) | 6 of 6 | the acceptance (c2) | 6 of 6 | 1 | code verification |
| K1 | c3, c4 | flow cases naming the signature file written as `x.cas.h5`, `x.h5`, `x.cas`, `x.msh`, `x` (no extension), `x.exo.bak` and `x.ex`: outcome equal to the old path's and containing `HDF5 (.cas.h5)` (`k1_other_hdf5_names_keep_the_fluent_refusal`) | 7 of 7 | the acceptance (c3, c4) | 7 of 7 | 1 | unchanged default output |
| K2 | c3, c4 | the binary: `check-mesh` of the signature file as `x.cas` and `x.msh` exits 1 with `HDF5 (.cas.h5) files are not supported yet`; as `x.cas.h5` and `x.h5` exits 1 with `cannot tell the mesh format of`; a case file naming `x.cas.h5` exits 1 with `HDF5 (.cas.h5)` (`k2_cli_keeps_the_other_refusals`) | 5 of 5 | the acceptance (c3, c4); today's messages, read in `fluent.rs` and `main.rs` | 5 of 5 | 1 | unchanged default output |
| K3 | c4 | as ADR 0958's F2, in the new file: every file of `crates/rcfd-io/tests/data` and the copies `twin.exo`, `twin.e` (the Gmsh twin), `classic_named.msh`, `offset64_named.msh`; a file with the native magic is counted and skipped; a file starting with `CDF` or a file of D1 has the Exodus outcome; every other file has the old path's outcome (both read: topology and `content_hash` equal; both refused: the same message) (`k3_every_other_file_keeps_its_path`) | 0 differences, with at least one file in each of the three groups and exactly one file of D1 (the sample) | the acceptance (c4); rule 3 | 0 | 1 | unchanged default output |
| K4 | c4 | negative controls of D1: flow cases naming `p4.exo` (`\x89HDF` followed by 60 zero bytes) and `ub.exo` (512 zero bytes, then the signature, then 56 zero bytes): outcome equal to the old path's (`k4_not_the_signature_at_byte_0_keeps_the_old_path`) | 2 of 2 | the acceptance ("start with the HDF5 signature"); ADR 0951 S6 | 2 of 2 | 1 | unchanged default output |
| DE | c4, c5 | existing tests, unedited and passing: `--lib` of `rcfd-api`; `-p rcfd-cli --bins`; `rcfd-api` `exodus_flow_f1127` (F1 and F2), `native_mesh_f1087`, `exodus_solid_f1036`, `case_hashes_w48u`, `w48v_case_hashes`, `case_facts_estimate_files_adr0844`; `rcfd-io` `exodus_f1036`; `rcfd-cli` `exodus_cli_f1127`, `cli`, `formats`, `fluent` | 0 failed | rule 3; the tolerance table, row "Bit-identity of default output" | 1 failed (F2 of ADR 0958, R1) | 0 | unchanged default output |
| B1 | c5 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| G1 | c4, c5 | `git diff --stat 092e5b32` names no golden, no hash table, no test file or patch that existed before, no `Cargo.toml` or `Cargo.lock`, no reader, not `crates/rcfd-cli/src/main.rs`, neither `docs/roadmap.json` nor `docs/adr/index.md`; `git apply --check` of `crates/rcfd-api/tests/exodus_flow_f1127.mutation.patch` passes at the tip | none; applies | rule 3; rule 9; rule 2; the brief | none; applies | 1 | unchanged default output |

The estimate of DE is the finding R1: it is why this work stops after the registration. The documentation check `cargo
test -p rcfd-cli --release --test docs_site`, fmt (`python scripts/fmt_check.py`) and clippy (`--all-targets -- -D
warnings`) of `rcfd-api` and `rcfd-cli` run as rule 7 asks; they are not rows of the decision.

## Negative controls and mutations (rule 16)

Negative controls are K1 and K2 (the other HDF5 names keep the Fluent refusal or today's CLI message), K3 (the Gmsh twin
named `.exo` and `.e` keeps the Gmsh reader) and K4 (a 4-byte prefix and a signature at byte 512 are not D1's files).
Mutations, each run once on a `git archive` copy of the branch tip in the scratch folder with `--target-dir
target/mutation`, the diff checked with `git diff --stat`; the data that reaches each mutated line is named:

| Id | Mutation | Data that reaches the line | Expected to be caught by |
|---|---|---|---|
| M1 | the flow case's HDF5 branch removed (condition `false`) | H1's sample, named `.exo`, starts with the signature | H1; H2 (the case file) |
| M2 | D1's extension condition dropped (every file starting with the signature goes to the Exodus reader) | K1's `x.cas.h5` and the others start with the signature | K1 |
| M3 | D1's signature test shortened to the 4 bytes `\x89HDF` | K4's `p4.exo` | K4 |
| M4 | D1's extension compared with `==` (lower case only) | H1's `N4.EXO` and `n4.E` | H1 |

M1 is committed as `crates/rcfd-api/tests/exodus_hdf5_f1139.mutation.patch` (made with `git diff`), its first line `#
expect-fail: cargo test -p rcfd-api --release --target-dir target/mutation --test exodus_hdf5_f1139 --
h1_flow_case_sends_hdf5_exo_to_the_exodus_reader`.

## Decision rule

Done for F-1139 if every clause holds in its registered run with no amendment, the defaults are bit-identical (DE, B1,
G1) and each mutation is caught by a registered check; partial otherwise. While R1 stands (open question 1 unanswered),
no code is written and the item stays todo.

## Not covered

- An HDF5 file with another name, or with the signature after byte 0 only, keeps today's path (D1, K4).
- `mesh_preview::cell_estimate` keeps giving `None` for an HDF5 file (unchanged).
- The help of `check-mesh` and `convert` (F-1138) is not touched.
- An HDF5 reader: ADR 0048 D7 stands.

## Open questions for the maintainer

1. **ADR 0958's F2 and the netCDF-4 sample (R1).** (a) Approve one edit of the existing test
   `crates/rcfd-api/tests/exodus_flow_f1127.rs`, `f2_dispatch_by_magic_keeps_every_other_path`: a file named `.exo` or
   `.e` whose first 8 bytes are the HDF5 signature takes the Exodus outcome, as a `CDF` file does (about four lines in the
   choice of `want`); F-1139 is then issued again on this registration, the edit named in an amendment before any code;
   (b) move `exodus_netcdf4_signature.exo` out of the data folder: three other existing tests name it by path, so this is
   three edits instead of one; (c) change `rcfd_io::read_msh_with_notes` so that the old path itself gives the Exodus
   refusal for such a file: F2 would pass unedited, but its "old path" would no longer be today's path, which empties the
   check, and it changes a reader for every caller; (d) leave F-1139 undone (the flow case keeps the Fluent HDF5 message).
   Recommended: (a), the smallest change that keeps F2's meaning for every other file. Not taken: it edits an existing
   test, which rule 2 does not allow without the maintainer's word.

## Addendum 1: results (2026-11-30)

This work stopped after the registration (commit daea7f2c), as the brief says for a design that needs an existing test
changed: finding R1 (ADR 0958's F2 lists every file of `crates/rcfd-io/tests/data` and requires the HDF5 sample
`exodus_netcdf4_signature.exo` to keep the Fluent HDF5 refusal in the flow case, which c1 changes). No code and no test
was written, and no registered check (H1, H2, K1 to K4, DE, B1, G1) or mutation (M1 to M4) was run: each is not run, none
is met or missed. The mutation patch of M1 is not committed (there is no code to mutate). Deviations: none. The only run
of this work is `cargo test -p rcfd-cli --release --test docs_site` on the registration before its commit (2 passed).

Size (agent), actual: todo; 1; 0; 1; 110000

### Decision

By the registered rule: **todo**. No clause was run; open question 1 decides how the next issue proceeds.

### For the lead: roadmap entries

> Status of F-1139: todo (unchanged).

> ADR 0964, 2026-11-30, todo: registered and stopped before code, because ADR 0958's existing test F2 lists every file of the rcfd-io data folder and requires the netCDF-4 sample exodus_netcdf4_signature.exo, an HDF5 file named .exo, to keep the Fluent HDF5 refusal in the flow case, which the acceptance changes; the command line already refuses such files naming ADR 0048 D7 except through a case file; the design (one branch in build_untransformed_mesh), 9 checks and 4 mutations are registered for the next issue; open question 1 asks for one edit of F2 (recommended).

## Answers of the maintainer (2026-12-04), written by the lead

Question 1: option (a), one edit of f2_dispatch_by_magic_keeps_every_other_path in crates/rcfd-api/tests/exodus_flow_f1127.rs is approved, the maintainer's answer of 2026-12-04 ("approve all recommendations", to the lead's decision brief of that day); it is made on top of F-1137's edit of the same test, after F-1137 is merged. The work goes on from the registration.

## Addendum 2: amendment before code (2026-12-04)

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead, after the maintainer's answer above and
before any code of F-1139. Nothing above this addendum is changed. `origin/main` (8aa82b72) was merged into the branch
(33c2e820, no conflict), then the final tip of `f1137-calculix-flow-case` (3482dc0c, ADR 0962 with its Addendum 2), as the
answer says (7c4af5f0, no conflict). The flow case now sends a CalculiX deck (ADR 0962 D1) to `rcfd_io::calculix` after
the `CDF` branch, and ADR 0958's F2 compares such a deck with `calculix::read_file`.

**A1, the approved edit of ADR 0958's F2 (question 1, option (a)).** In `crates/rcfd-api/tests/exodus_flow_f1127.rs`,
`f2_dispatch_by_magic_keeps_every_other_path`, on F-1137's form of the test: a file of D1 (extension `exo` or `e` in any
letter case, the 8 bytes of the HDF5 signature at byte 0, written in the test as a function `is_hdf5_exodus`) takes the
Exodus outcome (`exodus::read_file`, node sets compared), as a `CDF` file does, in the same branch as the `CDF` test. Nothing
else of the test changes. This is the one edit of an existing test.

**A2, K3 with F-1137's decks.** K3 was registered when the flow case had no deck branch, so its "every other file has the
old path's outcome" would fail on the 15 decks of the data folder for a reason that is not this item's. K3 is corrected,
before it is written or run: a file that is a deck by ADR 0962 D1 has `calculix::read_file`'s outcome (node sets compared),
as in ADR 0962's F2; every other file keeps the registered expectation. The limit is unchanged: 0 differences, at least one
file in each of the three groups, exactly one file of D1.

**A3, where the branch goes, and G1.** D3's branch is placed after F-1137's deck branch and before `read_msh_file` (still
after the `CDF` branch and before `read_msh_file`, as D3 says), so the context lines of both committed patches of `sim.rs`
stay. G1 is taken against `origin/main` (main was merged), names F-1137's merged files and the edit A1 as allowed, and adds
`git apply --check` of `crates/rcfd-api/tests/calculix_flow_f1137.mutation.patch`. Every other check, limit, mutation and
the decision rule stand as registered.

## Addendum 3: results (2026-12-04)

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. Nothing above this addendum is
changed. Commits after Addendum 2 (95b9c7a3): 53066707 (the edit A1 of ADR 0958's F2, alone), c8ec494a (`is_hdf5_exodus`
and its branch in `crates/rcfd-api/src/sim.rs`, lines 721 to 736 and 772 to 774, and the two new test files) and ec64ebff
(M1 committed as `crates/rcfd-api/tests/exodus_hdf5_f1139.mutation.patch`). `crates/rcfd-cli/src/main.rs` and every
reader are not edited (D4, D5). Every check ran once, in the release profile, on ec64ebff. fmt (`scripts/fmt_check.py
rcfd-api rcfd-cli`) and clippy (`--release -p rcfd-api -p rcfd-cli --all-targets -- -D warnings`) passed before them.

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| H1 | 5 of 5 | 5 of 5: the sample, `n4.e`, `N4.EXO`, `n4.E` and `big.exo` each refused with one diagnostic, equal to the Exodus outcome, naming ADR 0048 D7, without `HDF5 (.cas.h5)` | met | code verification |
| H2 | 6 of 6 | 6 of 6: `check-mesh` and `convert` of the sample, of `n4.e` and of `case.toml` exit 1 naming ADR 0048 D7, no `out.vtu` | met | code verification |
| K1 | 7 of 7 | 7 of 7: `x.cas.h5`, `x.h5`, `x.cas`, `x.msh`, `x`, `x.exo.bak`, `x.ex` keep the old path's Fluent refusal | met | unchanged default output |
| K2 | 5 of 5 | 5 of 5: `x.cas` and `x.msh` with the Fluent HDF5 message, `x.cas.h5` and `x.h5` with `cannot tell the mesh format of`, the case file naming `x.cas.h5` with `HDF5 (.cas.h5)` | met | unchanged default output |
| K3 (as amended, A2) | 0 differences, each group present, exactly one file of D1 | 60 files: 34 on the old path, 10 with the `CDF` magic, 1 of D1 (the sample), 15 decks, 0 native; 0 differences | met | unchanged default output |
| K4 | 2 of 2 | 2 of 2: `p4.exo` and `ub.exo` keep the old path | met | unchanged default output |
| DE | 0 failed | `rcfd-api --lib` 160 passed (4 ignored before this work); `exodus_flow_f1127` 2 (F1 3 of 3; F2 with A1: 60 files, 34 without the magic, 11 with it or of D1, the 15 decks of F-1137, 0 differences); `native_mesh_f1087` 8; `exodus_solid_f1036` 2; `case_hashes_w48u` 1; `w48v_case_hashes` 0 (1 ignored before); `case_facts_estimate_files_adr0844` 6 (26 ignored before); `rcfd-io` `exodus_f1036` 5; `rcfd-cli --bins` 1, `exodus_cli_f1127` 3, `cli` 8, `formats` 2, `fluent` 2; 0 failed | met | unchanged default output |
| B1 | pass | `baseline_hashes` 3 passed, 0 failed (1 ignored before this work) | met | unchanged default output |
| G1 (as amended, A3) | none; applies | against F-1137's tip, the merged base: `sim.rs` (20 lines added), `exodus_flow_f1127.rs` (A1), this ADR, the two new test files, the mutation patch and the proposal; against `origin/main` also F-1137's merged files; no golden, hash table, other existing test or patch, `Cargo.toml`, `Cargo.lock`, reader, `crates/rcfd-cli/src/main.rs` edit of this item, `docs/roadmap.json` or `docs/adr/index.md`; the patches of `exodus_flow_f1127`, `calculix_flow_f1137` and `exodus_hdf5_f1139` pass `git apply --check` | met | unchanged default output |

`cargo test -q -p rcfd-cli --release --test docs_site`: 2 passed. `python scripts/roadmap_proposals.py check --start 1143
docs/roadmap/proposals/0964-F-1139.json`: "F-1139: todo -> partial; gap set". `python scripts/process_report.py --check`:
one failure, `docs/adr/index.md` not current (a generated file, the lead's, rule 9).

Mutations M1 to M4, each once on a `git archive` copy of ec64ebff with `--target-dir target/mutation`, `git diff --stat`
one file each (M3 two lines changed, the others one):

| Id | Caught by |
|---|---|
| M1 | H1 (0 of 5), K3 (the sample) and H2 (4 of 6: the two runs on the case file) |
| M2 | K1 (0 of 7) |
| M3 | K4 (`p4.exo` sent to the Exodus reader) |
| M4 | H1 (3 of 5: `N4.EXO` and `n4.E`) |

4 of 4 caught. M1 is the committed patch, so its `# expect-fail:` command fails as it must. The mutation copy is deleted
afterwards. Deviations: the amendment of Addendum 2 (K3 and G1). Not run: nothing registered was left out.

Size (actual): partial; 1; 0; 2; 110000.

### Decision

By the registered rule: **partial**. Every clause held in its run, the defaults are bit-identical (DE, B1, G1) and each
of the 4 mutations was caught by a registered check, but the rule asks for no amendment and Addendum 2 amended K3 and G1
before any code. The amendment came only from the merge of F-1137 that the maintainer's answer ordered; it changed no
limit.

## Open questions for the maintainer

2. **The amendment of Addendum 2.** (a) Read F-1139 as done: the amendment followed only the merge of F-1137 that answer
   1 (a) ordered, was written before any code and changed no limit; (b) keep F-1139 partial, as the rule's words give.
   Recommended (a): nothing of the acceptance is missing, and K3 as first written could not hold for any code once F-1137
   was merged.

### For the lead: roadmap entries

> Status of F-1139: partial.

> ADR 0964, 2026-12-04, partial: the flow case sends a file named .exo or .e whose first 8 bytes are the HDF5 signature to the Exodus reader, which refuses it naming ADR 0048 D7 instead of the Fluent HDF5 refusal (5 of 5, and through a case file on the command line, 6 of 6); every other HDF5 name keeps the Fluent refusal or the CLI's message (7 of 7, 5 of 5); 60 files of the data folder keep their paths; defaults bit-identical; 4 of 4 mutations caught; partial only because the registration was amended before code (Addendum 2).

> Gap of F-1139: Every check met and every mutation caught; nothing of the acceptance is missing. The registered rule asks for no amendment, and ADR 0964 Addendum 2 amended the registration before any code: K3 takes the CalculiX decks of F-1137, merged after the registration by the maintainer's answer, and G1 is taken against main. Done needs the lead's or the maintainer's reading that this amendment does not count (ADR 0964, question 2).

## Answers of the maintainer (2026-12-04, second), written by the lead

Question 2 of addendum 3: one more edit of an existing test is approved, the maintainer's answer of 2026-12-04 ("F-1139 yes, F-427 a"): the row of `exodus_netcdf4_signature.exo` in F-1137's F2 (`crates/rcfd-api/tests/calculix_flow_f1137.rs`, `f2_deck_dispatch_keeps_every_other_path`), which on main with this branch meets the Exodus reader's netCDF-4 refusal. F-1139 is not read as done on this ADR (K3 was amended before the code); it is run again unamended under ADR 0987, registered with K3 in its corrected form and both F2 edits from the start (rule 13).
