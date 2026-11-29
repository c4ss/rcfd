# ADR 0862: F-1007 registration: the show_view section of docs/mcp-tools.md names every panel kind and form the description names

Status: **REGISTERED 2026-11-29, written before any code of F-1007 and before any run of its checks.** Before this text
nothing was changed, built or run but reading and searching the unchanged tree; no check was run. Results go in addenda
at the end; nothing above them is changed afterwards. Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background
agent of the lead.

It answers the brief `docs/adr/briefs/f1007-mcp-tools-show-view-section.md`
([the file](briefs/f1007-mcp-tools-show-view-section.md)) and follows
[docs/process/agent-rules.md](../process/agent-rules.md), version 5. Branch `f1007-mcp-tools-show-view-section` from
343292c8 (origin/main at the start of this work, also the merge base), scratch
`w49i-work/f1007-mcp-tools-show-view-section-scratch`. The base of every diff below is 343292c8.

## What is asked

Roadmap item F-1007 (deps F-1005), the acceptance, read with a script:

> Every limit not stated here is registered in the ADR before the run. The show_view section of docs/mcp-tools.md names every panel kind and form show_view's description names (mesh {case}, setting, monitor {case}, process and the run form among them) with their keys, checked by a test against the description; no tool description, golden or default changes.

Clauses: **a1** the section names every panel kind and form the description names, with their keys; **a2** checked by a
test against the description; **a3** no tool description, golden or default changes. The lead's decision (brief,
2026-11-29): option (b) of question 2 of
[ADR 0860](0860-f1005-registration-show-view-description-names-picture-and-mesh-picture.md), on the maintainer's standing
instruction of 2026-11-26.

## What was read

`AGENTS.md`, the rules (version 5) and the brief, whole. F-1007's acceptance by a script. ADR 0860 whole.
`crates/rcfd-mcp/src/project.rs` lines 525 to 540 (show_view); `crates/rcfd-workspace/src/view.rs` lines 15 to 60 (the
kind constants, read only: the file is F-986's); `docs/mcp-tools.md` lines 253 to 280; `show_view_description_f1005.rs`
whole and the head of its patch; `show_view_description_f987.rs` lines 1 to 60; `tests/common/mod.rs` lines 1 to 12;
[ADR 0807](0807-f979-registration-live-meshes-settings-and-monitors-on-the-canvas.md) D1 (the three forms and their
keys); [ADR 0817](0817-f977-registration-layouts-chosen-by-the-case-category.md) D3 (the run form);
`docs/roadmap/proposals/0860-F-1005.json`. Bytes read: about 70 000.

Found by reading, before any code:

1. **The description on main** (`crates/rcfd-mcp/src/project.rs` line 529, at 343292c8) names two view forms and 13
   panel forms. View forms (the text between `in one of two forms: ` and ` Each panel is`):
   `{version: 1, title?, layout?: {columns: 1-4}, panels: [1 to 8 panels]}` (top-level keys version, title?, layout?,
   panels) and `{version: 1, run, title?, layout?}` (version, run, title?, layout?), the run form of ADR 0817 D3. Panel
   forms (the text between `by kind: ` and `. Checked against the project first`, each a word followed by ` {` at brace
   depth 0, with its first key): case {case}, run {run}, field {run, field, snapshot?}, mesh {mesh}, mesh {case},
   plot {run}, monitor {run, monitor}, monitor {case, monitor}, table {runs}, setting {case, setting}, process {case},
   picture {run, field, snapshot?, picture}, mesh_picture {mesh}. The 11 distinct kinds are those of `KINDS`,
   `KINDS_F979`, `KINDS_F978` and `KINDS_F984` of `rcfd_workspace::view`.
2. **The section now** (`docs/mcp-tools.md` lines 257 to 273, from `The view specification of` to the line before
   `Which Studios have the project open`) names, with their keys: the panels form; case {`case`}, run {`run`},
   field {`run`, `field`, `snapshot`?}, mesh {`mesh`}, plot {`run`}, monitor {`run`, `monitor`}, table {`runs`},
   picture {`run`, `field`, `snapshot`?, `picture`} and mesh_picture {`mesh`}. It does **not** name: the run form,
   mesh {case}, monitor {case, monitor}, setting {case, setting}, process {case}. So 4 of 13 panel forms and 1 of 2
   view forms are missing.
3. The section's text is LF-only ASCII; no committed `*.mutation.patch` (112 of them) touches `docs/mcp-tools.md`.

## Design

### D1. The text added (`docs/mcp-tools.md`, the show_view section only)

Inserted as whole lines right after the line that ends `` `panels[i].kind`). `` and before the line that begins
`Each run, case, mesh`, wrapped as the section is wrapped. The text I, with the keys as the description gives them,
shown here without its three links (in the file, `ADR 0807`, `ADR 0826` and `ADR 0817` are each a link to the ADR's
file, relative to `docs/`, as the section's link to ADR 0854 is):

    ADR 0807 (F-979) adds `mesh`
    {`case`: a `.toml` or `.json` file under `cases/`, in place of `mesh`} (the mesh of that case), `monitor` {`case`,
    `monitor`: a report of the case, `reports.<name>`, in place of `run`} (followed in the case's newest run) and
    `setting` {`case`, `setting`: a dotted setting path of the case, as `edit_case` takes it, at most 200 characters}
    (its value, which `read_view` gives under `settings`);
    ADR 0826 (F-978) adds `process` {`case`} (the case's
    steps from its creation to its last result, which `read_view` gives as `process`, at most 1000 steps with
    `steps_total` counting all; each step names the view of its state).
    ADR 0817 (F-977) adds a second form,
    `{version: 1, run, title?, layout?}` without `panels`: a view of a run that takes the layout of its case's category
    (the panels chosen for the category of the run's case); `run` and `panels` together are refused at `panels`.

Sources of the words: the description (finding 1), ADR 0807 D1 (the `.toml`/`.json` case, exactly one of `mesh` and
`case`, of `run` and `case`), ADR 0817 D3 (the run form and its refusal), `view.rs` `MAX_SETTING` 200 and `MAX_STEPS`
1000 with `steps_total`. Nothing else of `docs/mcp-tools.md` changes. No source file, tool description, golden,
behaviour or default changes (a3).

### D2. The test (`crates/rcfd-mcp/tests/show_view_section_f1007.rs`)

Header naming ADR 0862 and F-1007 (rule 12). It reads show_view's description from a live `rcfd-mcp --project` (the
`common` helpers, as ADR 0860's test does) and the section from `docs/mcp-tools.md` (`include_str!`, the text from
`The view specification of` to `Which Studios have the project open`, each marker found once). Two parsers, generic:

- `panel_forms(desc)`: in the text between `by kind: ` and `. Checked against the project first`, every `{` at brace
  depth 0 gives (the word before it, the first key after it): a form of the description.
- `view_forms(text)`: every brace group at depth 0 that begins `{version: 1` (in the description, between
  `in one of two forms: ` and ` Each panel is`; in the section, inside a code span), as its list of top-level keys
  (each comma-separated piece at depth 1, cut at `:`).

Tests:

- `s1`: `panel_forms` of the live description equals the 13 forms of finding 1, in order, and its kinds are the 11 of
  `KINDS`, `KINDS_F979`, `KINDS_F978`, `KINDS_F984`.
- `s2` (the test of a2): for every panel form (kind, key) of the live description, the section contains
  `` `kind` {`key` ``. Limit: 0 of 13 missing.
- `s3`: for every view form of the live description, a view form of the section has the same keys. Limit: 0 of 2
  missing.
- `s4`: the section contains the 5 phrases of the new forms with all their keys: `` `mesh` {`case` ``,
  `` `monitor` {`case`, `monitor` ``, `` `setting` {`case`, `setting` ``, `` `process` {`case`} ``,
  `` `{version: 1, run, title?, layout?}` ``. Limit: 0 of 5 missing.
- `u1`: the section with I (held as a constant) taken out once equals `OLD`, the section at 343292c8 (a constant),
  byte for byte; I occurs once.
- `n1` (negative control): `OLD` misses, by the logic of `s2`, `s3` and `s4`, exactly mesh {case}, monitor {case},
  setting {case}, process {case} (4 of 13), the run form (1 of 2) and 5 of 5 phrases.
- `n2` (negative control): the live description with `, probe {run}` inserted before `. Checked against` gives 14 forms,
  and the section misses exactly probe {run} by the logic of `s2`.

## Checks (rule 14)

Release profile, `CARGO_TARGET_DIR` `E:\projects\cfd\w49i-work\f1007-mcp-tools-show-view-section-scratch\target`,
`CARGO_BUILD_JOBS=8`. Every limit is exact; its source is F-1007's acceptance (clause named) or the brief.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | a2 | `show_view_section_f1007` `s1` | 13 forms as finding 1; 11 kinds as the constants | a2; finding 1 | holds | exact | code verification |
| S2 | a1, a2 | `show_view_section_f1007` `s2` | 0 of 13 panel forms missing | a1 ("every panel kind and form") | 0 | exact | code verification |
| S3 | a1, a2 | `show_view_section_f1007` `s3` | 0 of 2 view forms missing | a1 ("the run form") | 0 | exact | code verification |
| S4 | a1 | `show_view_section_f1007` `s4` | 0 of 5 phrases missing | a1 ("with their keys") | 0 | exact | code verification |
| S5 | a3 | `show_view_section_f1007` `u1` | I once; the rest equal to `OLD` | a3; the brief (the section only) | holds | exact | unchanged default output |
| S6 | a2 | `show_view_section_f1007` `n1`, `n2` | as D2 states | rule 16 (negative control) | as stated | exact | code verification |
| E1 | a3 | `show_view_description_f987`, `show_view_description_f1005`, `project_list_f270`, `golden_every_tool_f1001`, `tool_list_f275` (unedited) | pass | a3 (description and golden unchanged); rule 7 | pass | exact | unchanged default output |
| L1 | - | `cargo test -p rcfd-mcp --release --lib` | pass | rule 7 | pass | exact | code verification |
| L2 | - | `cargo fmt -p rcfd-mcp --check` (`rustfmt --check` of the new file on os error 206); `cargo clippy -p rcfd-mcp --release --all-targets -- -D warnings` | clean | rule 7 | clean | exact | code verification |
| L3 | a3 | `git diff --name-only 343292c8 HEAD`; the hunks of `docs/mcp-tools.md`; every committed `*.mutation.patch` applies (`git apply --check`) | only this ADR, `docs/mcp-tools.md` (one hunk, inside the section), the new test, its patch, the proposal file; every patch applies | the brief's owned files; rule 16 | as stated | exact | unchanged default output |
| L4 | - | `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check docs/roadmap/proposals/0862-F-1007.json`; `python scripts/process_report.py --check` | pass (the last: only a generated file not current may fail) | rules 7, 9 | pass | exact | code verification |

No row is of kind validation: the acceptance claims no agreement with a measured case. No shared solver file, so
`baseline_hashes` is not run; no Studio file, so no `npm test`.

### Negative controls and mutations (rule 16)

On a scratch copy of the final code commit (`git archive` into the scratch folder), its own target folder under the
scratch folder, each change undone afterwards.

| Id | Change | Must |
|---|---|---|
| N1 | the new test with 343292c8's `docs/mcp-tools.md` | fail `s2` (4 missing), `s3` (1 missing), `s4` (5 missing) |
| M1 | `docs/mcp-tools.md` without the `setting` clause of I (from ` and` before `` `setting` `` to `` `settings`) ``) | fail `s2` and `s4` |
| M2 | `docs/mcp-tools.md` with `` `{version: 1, run, title?, layout?}` `` changed to `` `{version: 1, title?, layout?}` `` | fail `s3` and `s4` |
| M3 | `project.rs`: `, probe {run}` inserted in the description before `. Checked against` | fail `s1` and `s2` |
| M4 | `docs/mcp-tools.md`: `` `process` {`case`} `` changed to `` `process` {`run`} `` | fail `s2` and `s4` |
| M5 | `docs/mcp-tools.md`: `1 to 10 distinct run ids` changed to `1 to 12 distinct run ids` (outside I) | fail `u1` |

M1 is committed as `crates/rcfd-mcp/tests/show_view_section_f1007.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test -p rcfd-mcp --release --target-dir target/mutation --test show_view_section_f1007`.

## Size

Size (agent): done; 0; 0; 1; 70000

(Expected outcome done; no further registration; no heavy run; one question for the maintainer, Q1; about 70 000
bytes read.)

## Decision rule

**done** for F-1007 if the section names every kind and form the description names (S1 to S4), the test passes and fails
as registered (S6, N1), nothing else changes (S5, E1, L3) and each of M1 to M5 is caught as stated, with L1, L2 and L4
holding; **partial** otherwise, naming the check that missed. A missed limit is recorded with its number and held as a
`*_known_miss` record (rule 2).

## Not covered

- The keys below the first of a form are checked for the 5 new forms (S4) and by first key for all (S2); the nested
  keys of `picture` stay ADR 0860's `d3`.
- The section's last sentences (`Each run, case, mesh, field, snapshot and monitor must exist`, `The Studio draws each
  kind with its existing view: ...`) name the kinds of F-976 only; Q1.
- The tool table's rows of `show_view` and `read_view`; `export_view` of the new forms.

## Open questions for the maintainer

- **Q1. The section's closing sentences (scope).** (a) leave them, as the acceptance asks for names and keys only;
  (b) extend them in this item to the later kinds (what must exist, and which Studio view draws setting, process,
  picture and mesh_picture), which needs reading the Studio, held by F-986's agent. Recommendation: (a); (b) as a small
  item of its own after F-986. Not taken here: a question of scope stays open (rule 6); this work does what the
  acceptance asks, which is (a).

## Amendment 1 (2026-11-29): the section's line breaks; corrected tests that read a break as a space

Written after the registered run of `run.sh` (once; `run.log` in the scratch folder) and before any corrected run or
code; nothing above is changed.

**What was measured.** `show_view_section_f1007`: `s1`, `s3` and `u1` passed; `s2` 2 of 13 panel forms missing,
(mesh, case) and (plot, run); `s4` 2 of 5 phrases missing, `` `mesh` {`case` `` and
`` `monitor` {`case`, `monitor` ``; `n1` 5 panel forms where 4 were registered, (plot, run) the fifth, the run form and
5 of 5 phrases as registered; `n2` missing (mesh, case), (plot, run) and (probe, run) where (probe, run) alone was
registered. These are misses of S2, S4 and S6, recorded as such.

**Diagnosis.** The section is wrapped Markdown, where a line break is a space. Three of the phrases the test looks for
are broken across lines in the file: `` `plot` `` and `` {`run`: its residuals} `` on lines 261 and 262 (text of
343292c8, not of this work), and in I `` `mesh` `` / `` {`case`: ... `` and `` `monitor` {`case`, `` / `` `monitor`: ... ``.
The test compares raw bytes, so it reads the break as a different character from the space of its pattern. The words
of the section are as D1 registers them; the defect is in the set-up of the test, which did not normalise the
wrapping (rule 2, a defective set-up).

**Corrected set-up.** In `show_view_section_f1007.rs`:

- The four tests that missed are kept as ignored records, renamed `s2_..._known_miss`, `s4_..._known_miss`,
  `n1_..._known_miss`, `n2_..._known_miss`, with `#[ignore]` naming this amendment and the measured numbers; their
  bodies and limits are not changed.
- One function is added, `flat(text)`: the text with every run of whitespace (spaces and line breaks) made one space.
- Four corrected tests, `s2_flat`, `s4_flat`, `n1_flat`, `n2_flat`, are the old four with the section (and, in
  `n1_flat`, `OLD`) passed through `flat` before matching; the description is passed unchanged. Their limits are the
  registered ones: `s2_flat` 0 of 13 missing; `s4_flat` 0 of 5 missing; `n1_flat` exactly (mesh, case),
  (monitor, case), (setting, case), (process, case), the run form, 5 of 5 phrases; `n2_flat` exactly (probe, run), of 14
  forms.
- `s1`, `s3`, `u1` and the docs text are unchanged. The committed patch (M1) is unchanged; its command still names the
  whole test file.

**Rows.** S2, S4 and S6 stand as measured (missed). New rows S2', S4', S6' are the corrected tests with the limits above,
same sources and kinds. The corrected test file is run once (`cargo test -p rcfd-mcp --release --test
show_view_section_f1007`), then fmt and clippy of `rcfd-mcp` once more, since the file changed. The controls and
mutations N1, M1 to M5 are run once more on a `git archive` copy of the corrected commit, each now required to fail
the corrected test that stands for its registered one (`s2` read as `s2_flat`, `s4` as `s4_flat`), the rest as
registered.

**Decision.** By the registered rule, S2, S4 and S6 missed, so this registration's outcome is **partial** whatever the
corrected run gives (rule 8: a miss with a diagnosed cause is proposed as partial). The corrected rows are reported
beside it for the lead; whether they close F-1007 is Q2 below, added to the open questions in the addendum.

## Addendum 1: results (2026-11-29)

Written after the runs; nothing above is changed. Release profile, `CARGO_TARGET_DIR` in the scratch folder,
`CARGO_BUILD_JOBS=8`. Commits: e4f15d51 (this registration, alone), c81c4ce5 (`docs/mcp-tools.md` and the test, after
`cargo fmt -p rcfd-mcp`), eb71bcd7 (the committed mutation M1), 9cdd6d3d (amendment 1, alone), 32378cc0 (the corrected
tests of amendment 1, after `cargo fmt -p rcfd-mcp`), then this addendum and the proposal file. Runs, each once:
`run.sh` on eb71bcd7 (`run.log`); `mut.sh` on a `git archive` copy of eb71bcd7 (`run1-mut.log`, `run1-mut-*.log`);
after amendment 1, the test file, fmt and clippy on 32378cc0 (`run2.log`) and `mut.sh` on a copy of 32378cc0
(`mut.log`, `mut-*.log`). Logs are in the scratch folder.

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| S1 | 13 forms as finding 1; 11 kinds | 13 forms, equal to finding 1 in order; 11 kinds; 2 view forms | yes |
| S2 | 0 of 13 panel forms missing | 2 of 13: (mesh, case), (plot, run) (line breaks, amendment 1) | **no** |
| S3 | 0 of 2 view forms missing | 0 of 2 | yes |
| S4 | 0 of 5 phrases missing | 2 of 5: `` `mesh` {`case` ``, `` `monitor` {`case`, `monitor` `` (line breaks) | **no** |
| S5 | I once; the rest equal to `OLD` | I once; 2 974 bytes, 1 852 without I, `OLD` 1 852, equal | yes |
| S6 | `n1` exactly 4 panel forms, the run form, 5 of 5; `n2` exactly (probe, run) of 14 | `n1` 5 panel forms ((plot, run) besides the 4), the run form, 5 of 5; `n2` 14 forms, 3 missing ((mesh, case), (plot, run), (probe, run)) | **no** |
| S2' | `s2_flat` 0 of 13 missing | 0 of 13 | yes |
| S4' | `s4_flat` 0 of 5 missing | 0 of 5 | yes |
| S6' | `n1_flat` exactly 4, the run form, 5 of 5; `n2_flat` exactly (probe, run) of 14 | `n1_flat` the 4 registered, the run form, 5 of 5; `n2_flat` 14 forms, (probe, run) alone | yes |
| E1 | the five files pass unedited | `show_view_description_f987` 3, `show_view_description_f1005` 4, `project_list_f270` 1, `golden_every_tool_f1001` 1, `tool_list_f275` 8 passed | yes |
| L1 | `rcfd-mcp --lib` passes | 18 passed, 0 failed, 1 ignored (an existing known miss of ADR 0067) | yes |
| L2 | fmt and clippy clean | on eb71bcd7 and again on 32378cc0: `cargo fmt -p rcfd-mcp --check` exit 0, `cargo clippy -p rcfd-mcp --release --all-targets -- -D warnings` exit 0 | yes |
| L3 | only the registered files; one hunk inside the section; every patch applies | on eb71bcd7: the ADR, `docs/mcp-tools.md` (one hunk, `@@ -269,0 +270,11 @@`, lines 270 to 280, inside the section of lines 257 to 284), the test and its patch; 113 of 113 committed patches apply (the proposal file comes with this addendum) | yes |
| L4 | `docs_site`, the proposal check, the process report | in addendum 2, run after this addendum is committed | addendum 2 |

The corrected run of `show_view_section_f1007`: 7 passed, 0 failed, 4 ignored (the four `*_known_miss` records).

### Negative controls and mutations

First run, on the test as registered (where `s2`, `s4`, `n1`, `n2` already failed on the unchanged copy, as measured
above): every change exited 101 and failed the tests it must, with these numbers: N1 `s2` 5 of 13, `s3` 1 of 2, `s4`
5 of 5; M1 `s2` 3 of 13 ((setting, case) added), `s4` 3 of 5; M2 `s3` 1 of 2, `s4` 3 of 5; M3 `s1` 14 forms, `s2` 3
of 14 ((probe, run) added); M4 `s2` 3 of 13 ((process, case) added), `s4` 3 of 5; M5 `u1`. For `s2` and `s4`, which
already failed, this run does not decide; the second run does:

| Id | Must (amendment 1) | Measured on 32378cc0's copy (unchanged copy: 7 passed) | Caught |
|---|---|---|---|
| N1 | fail `s2_flat` (4), `s3` (1), `s4_flat` (5) | `s2_flat` 4 of 13, `s3` 1 of 2, `s4_flat` 5 of 5; `n2_flat`, `u1` failed too | yes |
| M1 (committed) | fail `s2_flat` and `s4_flat` | `s2_flat` 1 of 13 (setting, case), `s4_flat` 1 of 5; `n2_flat`, `u1` too | yes |
| M2 | fail `s3` and `s4_flat` | `s3` 1 of 2 (the run form), `s4_flat` 1 of 5; `u1` too | yes |
| M3 | fail `s1` and `s2_flat` | `s1` 14 forms, `s2_flat` 1 of 14 (probe, run); `n1_flat`, `n2_flat` too | yes |
| M4 | fail `s2_flat` and `s4_flat` | `s2_flat` 1 of 13 (process, case), `s4_flat` 1 of 5; `n2_flat`, `u1` too | yes |
| M5 | fail `u1` | `u1` alone failed | yes |

### Deviations and what was not run

Amendment 1 (S2, S4 and S6 missed on the section's line breaks; four `*_known_miss` records and four corrected tests).
M5's text `1 to 10 distinct run ids` spans a line break in the file, so the copy's change was made on the bytes
`` runs`: 1 to 10 `` (the same change, 10 to 12). Not run: `baseline_hashes` (no solver file), `npm test` (no Studio
file; held by F-986's agent), the other integration tests of `rcfd-mcp`.

Actual size: partial; 1 further registration (amendment 1); 0 heavy runs; 2 questions (Q1, Q2); about 80 000 bytes read.

### Decision

S2, S4 and S6 missed as registered, with a diagnosed cause (the test read a line break as a character other than a
space); the corrected rows S2', S4', S6' are met, S1, S3, S5, E1, L1 to L3 hold, and every control and mutation is
caught on the corrected tests. By the registered rule and rule 8: **partial**.

### Open questions for the maintainer

- **Q1** stays as written above (the section's closing sentences; recommendation (a)).
- **Q2. F-1007 on the corrected checks.** (a) the lead records F-1007 done on amendment 1's corrected rows S2', S4',
  S6', which test the acceptance's clauses with the registered limits, the four first tests held as known-miss records;
  (b) partial, until a further registration runs the checks once more. Recommendation: (a), since the section's words
  were as registered at the first run and only the test's reading of a line break was wrong; not taken here, as it
  changes the item's status.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 0862, 2026-11-29, partial: the show_view section of docs/mcp-tools.md now names the run form, mesh {case}, monitor {case, monitor}, setting {case, setting} and process {case} with their keys (11 lines inside the section, nothing else changed), so all 13 panel forms and 2 view forms of show_view's description are named; the test show_view_section_f1007 parses the live description; its first run missed 2 of 13 and 2 of 5 on the section's line breaks (amendment 1, known-miss records), the corrected tests pass with 0 of 13 and 0 of 5 missing; 6 of 6 controls and mutations caught, one committed.

> Gap: Every form of the description is named in the section and the corrected tests of amendment 1 pass (0 of 13 panel forms, 0 of 2 view forms, 0 of 5 key phrases missing). Missing: the registered first tests s2, s4, n1 and n2 missed on the section's line breaks (2 of 13, 2 of 5) and are known-miss records; done needs the lead's acceptance of the corrected rows (ADR 0862 Q2) or a further registration.

> Follow-ups: none.

The same entries are `docs/roadmap/proposals/0862-F-1007.json`.

## Addendum 2: L4 (2026-11-29)

Run once each after addendum 1 was committed (1269e5a6); log `l4.log` in the scratch folder.

| Id | Limit | Measured | Met |
|---|---|---|---|
| L4 | pass (process report: only a generated file not current may fail) | `docs_site` 2 passed, 0 failed; `roadmap_proposals.py check docs/roadmap/proposals/0862-F-1007.json` exit 0 ("F-1007: todo -> partial; gap set; note + 602 characters"); `process_report.py --check` 1 failure, only "generated file is not current: docs/adr/index.md", left to the lead (rule 9) | yes |

With L4 met, the outcome stands: **partial** by the registered rule (S2, S4 and S6 missed, amendment 1), every
corrected row met; Q1 and Q2 are for the lead.

## Answers of the maintainer (2026-11-29), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

1. Q1: option (a); the section's closing sentences are left as they are.
2. Q2: option (a); F-1007 is recorded done on the corrected rows S2', S4' and S6' (the first rows' miss was the test's reading
   of wrapped Markdown, not the section's text).

Merged at 1cdadb6a and pushed at da757b11.
