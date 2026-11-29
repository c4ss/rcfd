# ADR 0860: F-1005 registration: show_view's description names the picture and mesh_picture panel kinds

Status: **REGISTERED 2026-11-29, written before any code of F-1005 and before any run of its checks.** Before this text
nothing was changed, built or run but reading, searching and three small Python scripts in the scratch folder that read
files of the unchanged tree (the description's text and length, its place in the golden, and the composed new text;
none is a check). Results go in addenda at the end; nothing above them is changed afterwards. Written by Claude Opus 5.5
(`claude-opus-5-5`), as a background agent of the lead.

It answers the brief `docs/adr/briefs/f1005-show-view-description.md` ([the file](briefs/f1005-show-view-description.md))
and follows [docs/process/agent-rules.md](../process/agent-rules.md), version 5. Branch `f1005-show-view-description`
from 44dfba15 (origin/main at the start of this work, also the merge base), scratch
`w49i-work/f1005-show-view-description-scratch`. The base of every diff below is 44dfba15.

## What is asked

Roadmap item F-1005 (deps F-984), the acceptance, read with a script:

> Every limit not stated here is registered in the ADR before the run. The description of the show_view tool names the panel kinds picture and mesh_picture with their keys as docs/mcp-tools.md gives them; the project golden of ADR 0839 is changed only in that entry, its diff shown in the ADR and re-recorded by the lead; every other tool's entry and every default unchanged.

Clauses: **a1** the description names `picture` and `mesh_picture` with their keys, as `docs/mcp-tools.md` gives them;
**a2** the golden of [ADR 0839](0839-f999-registration-canvas-tools-in-the-project-golden.md) changed only in show_view's
entry, the diff shown here and re-recorded by the lead; **a3** every other tool's entry and every default unchanged. The
lead's decision (brief, 2026-11-29): option (a) of question 1 of
[ADR 0854](0854-f984-registration-derived-pictures-and-a-mesh-picture-as-canvas-panels.md), taken on the maintainer's
standing instruction of 2026-11-26.

## What was read

`AGENTS.md`, the rules (version 5) and the brief, whole. F-1005's acceptance by a script. ADR 0854 whole (D1, the two
kinds and their keys; finding 6; Q1) and ADR 0839 whole. The head of
[ADR 0838](0838-f987-registration-show-view-description-names-every-form.md). `crates/rcfd-mcp/src/project.rs` lines 520
to 545 (show_view and read_view); `crates/rcfd-workspace/src/view.rs` lines 20 to 60 (`KINDS`, `KINDS_F979`,
`KINDS_F978`, `KINDS_F984`, `PICTURES`, `MAX_PICTURE_SEEDS`), `picture_keys_of` (lines 653 to 664), `picture_ref` and
`mesh_picture_ref` (lines 692 to 914), read only (the file is F-986's); `docs/mcp-tools.md` lines 225 and 253 to 271 (the
`derive_picture` row and the show_view section); `crates/rcfd-mcp/tests/project_list_f270.rs` lines 1 to 80,
`golden_every_tool_f1001.rs` lines 1 to 60, `show_view_description_f987.rs` whole; the heads of the committed
`*.mutation.patch` files that touch `project.rs` (five) and the whole of `show_view_description_f987.mutation.patch`;
the patch section of `scripts/push_main.py` (lines 30 to 50, 380 to 410). Bytes read: about 130 000.

Found by reading, before any code:

1. **The description now.** `crates/rcfd-mcp/src/project.rs` line 529, one string literal of 1 548 bytes. It names the
   kinds of F-976, F-978 and F-979 with their forms (ADR 0838) and neither `picture` nor `mesh_picture`. Its last kind is
   `process {case} (the case's steps from its creation to its last result, which read_view gives as process; each step
   names the view of its state)`, followed by `. Checked against the project first: ...`.
2. **`docs/mcp-tools.md` does not give the two kinds either.** Its show_view section (lines 257 to 266) lists the seven
   kinds of F-976 with their keys and nothing later. So, as the brief says, it is updated: the two kinds and their keys
   are added there, taken from ADR 0854 D1 and the code that checks them (`picture_keys_of`, `picture_ref`,
   `mesh_picture_ref`), and the description names the same keys.
3. **The keys of the two kinds** (ADR 0854 D1, `view.rs`): `picture` {`run`, `field`, `snapshot`?, `picture`} with, by
   picture, `iso` {`level`, required}, `slice` {`axis` and `at`, required}, `cut_surface` {`axis`?, `at`?, `keep`?,
   `vectors`?; `axis` and `at` together, `keep` only with them, a cut or `vectors` true}, `streamlines` {`axis`?, `seeds`?
   1 to `MAX_PICTURE_SEEDS` 1000}; `mesh_picture` {`mesh`, an entry of `list_meshes` that builds as a mesh}.
4. **The golden.** `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json` is 70 164 bytes of ASCII, 74 entries;
   show_view is entry 52 (0-based), the first after the 52 of 7c960bb, and its description is the text of finding 1
   byte for byte (found once in the file). Two tests compare it with the live entry byte for byte:
   `project_list_f270.rs` (ADR 0839) and `golden_every_tool_f1001.rs` (ADR 0841). Both therefore fail on this branch
   until the lead re-records the entry; that failure, on show_view alone, is expected and is a check below (G3).
5. **One committed patch stops applying.** `show_view_description_f987.mutation.patch` (ADR 0838) replaces line 529 as a
   whole (its mutation deletes ` or mesh {case} (the mesh of a case under cases/)`), so any change of the description
   makes it fail `git apply --check`; the lead's push script applies every changed patch and the one beside each test of
   the merge's ADRs, and a patch that does not apply stops the push (as ADR 0844's first push was stopped). The other
   four patches on `project.rs` touch other lines; the change keeps the line count, so their offsets hold. The patch is
   re-based (D3), as ADR 0816 and ADR 0820 re-based theirs: the same deletion on the new line, nothing else. The file is
   not in the brief's list of owned files; this is taken on the maintainer's standing instruction of 2026-11-11 (take the
   recommendation) and listed as Q1.
6. Only `show_view_description_f987.rs` (phrases, by `contains`) and `canvas_process_f978.rs` B3 (`process {case}`) read
   the description's text besides the two golden tests; the change keeps every phrase they look for.

## Design

### D1. The description (`crates/rcfd-mcp/src/project.rs` line 529, the only line of `src` changed)

The new text is the old text with the 530 bytes T inserted right after `each step names the view of its state)` (byte
1 111 of the description), so the new description is 2 078 bytes and every byte of the old one is kept in order. T is:

    , picture {run, field: a stored field, snapshot?: index, default the last, picture: one of iso {level: a value inside the field's range}, slice {axis: x, y or z, at: the plane's coordinate}, cut_surface {axis?, at? (a cut plane, the two together), keep?: below or above, vectors?: true for arrows; a cut or vectors: true} or streamlines {axis?, seeds?: 1 to 1000}} (a derived picture of derive_picture, drawn by the Studio's field view), mesh_picture {mesh: an entry of list_meshes that reads as a mesh} (the picture of that mesh)

No schema, class, name or other tool changes; no behaviour changes.

### D2. `docs/mcp-tools.md`, the show_view section

After the sentence of `table` (line 262, `distinct run ids}.`) one sentence is added:

    ADR 0854 (F-984) adds
    `picture` {`run`, `field`, `snapshot`? (as `field`), `picture`: one of `iso` {`level`: inside the field's range at
    the snapshot}, `slice` {`axis` (`x`, `y` or `z`), `at`}, `cut_surface` {`axis`?, `at`? (a cut plane, given
    together), `keep`? (`below` or `above`), `vectors`? (a boolean, arrows); a cut or `vectors` true} or `streamlines`
    {`axis`?, `seeds`? (1 to 1000)}}, a derived picture of `derive_picture` drawn by the field view, and `mesh_picture`
    {`mesh`: an entry of `list_meshes` that reads as a mesh}; `export_view` refuses both (1003 at `panels[i].kind`).

(wrapped as the section is wrapped; `ADR 0854` is a link to its file, `adr/0854-f984-...md` from `docs/`). Nothing else
of the file changes.

### D3. The re-based patch

`crates/rcfd-mcp/tests/show_view_description_f987.mutation.patch`: the same first line and header, its `-` line the new
line 529 and its `+` line the new line 529 with ` or mesh {case} (the mesh of a case under cases/)` deleted, made with
`git diff`. The mutation is the one ADR 0838 registered.

### D4. The new test (`crates/rcfd-mcp/tests/show_view_description_f1005.rs`)

Header naming ADR 0860 and F-1005 (rule 12). It holds `OLD` (the description at 44dfba15, finding 1), `T` (D1) and the
registered phrases, and reads show_view's entry from a live `rcfd-mcp --project` (the `common` helpers):

- `d1`: the live description contains each of the 14 phrases: `picture {`, `mesh_picture {` (from `KINDS_F984`), `iso {`,
  `streamlines {`, `slice {`, `cut_surface {` (from `PICTURES`), and `picture {run, field: a stored field`, `iso {level`,
  `slice {axis: x, y or z, at`, `cut_surface {axis?, at?`, `keep?: below or above`, `vectors?: true`, `streamlines {axis?,
  seeds?: 1 to 1000}`, `mesh_picture {mesh: an entry of list_meshes`.
- `d2`: T occurs exactly once in the live description, and the description with it taken out equals `OLD` byte for byte.
- `d3`: `docs/mcp-tools.md` (`include_str!`) contains the 7 phrases `` `picture` {`run`, `field` ``, `` `iso` {`level` ``,
  `` `slice` {`axis` ``, `` `cut_surface` {`axis`?, `at`? ``, `` `keep`? (`below` or `above`) ``,
  `` `streamlines` {`axis`?, `seeds`? ``, `` `mesh_picture` {`mesh` ``.
- `n1` (negative control): `OLD` misses all 14 phrases of `d1`.

### D5. The golden's diff, for the lead to re-record (not edited here)

In `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json` (70 164 bytes): T is inserted at byte 45 285 (inside
show_view's `description`, right after `each step names the view of its state)`); the file becomes 70 694 bytes; the
other 73 entries and every other byte of show_view's entry are unchanged. T contains no character that JSON escapes
(no `"`, `\` or control character), so the golden's bytes of T are T's bytes. As a diff of the description (the golden
is one line; shown on the value):

    - "description":"Show a view ... each step names the view of its state). Checked against the project first: ..."
    + "description":"Show a view ... each step names the view of its state), picture {run, field: a stored field, snapshot?: index, default the last, picture: one of iso {level: a value inside the field's range}, slice {axis: x, y or z, at: the plane's coordinate}, cut_surface {axis?, at? (a cut plane, the two together), keep?: below or above, vectors?: true for arrows; a cut or vectors: true} or streamlines {axis?, seeds?: 1 to 1000}} (a derived picture of derive_picture, drawn by the Studio's field view), mesh_picture {mesh: an entry of list_meshes that reads as a mesh} (the picture of that mesh). Checked against the project first: ..."

The re-recorded golden is made by a script in the scratch folder (G1) from the branch's release binary: the live
`tools/list` of `rcfd-mcp --project` on a fresh project, its show_view entry serialised compactly (`serde_json` order, as
ADR 0839 D1) and put in place of the golden's entry; the script checks the result is the old golden with T inserted at
byte 45 285 and nothing else. The lead re-records with that file or the same insertion; the edit is a changed entry,
not the additive class of rule 3.

## Checks (rule 14)

Release profile, `CARGO_TARGET_DIR` `E:\projects\cfd\w49i-work\f1005-show-view-description-scratch\target`,
`CARGO_BUILD_JOBS=8`. Every limit is exact; its source is F-1005's acceptance (clause named) or the brief's decision rule.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | a1 | `show_view_description_f1005` `d1` | 0 of 14 phrases missing | a1; D4 | 0 | exact | code verification |
| S2 | a3 | `show_view_description_f1005` `d2` | T once; the rest equal to `OLD` byte for byte | a3 ("every other ... unchanged"); the brief ("the description only") | holds | exact | unchanged default output |
| S3 | a1 | `show_view_description_f1005` `d3` | 0 of 7 phrases missing in `docs/mcp-tools.md` | a1 ("as docs/mcp-tools.md gives them") | 0 | exact | code verification |
| S4 | a1 | `show_view_description_f1005` `n1` | `OLD` misses 14 of 14 | rule 16 (negative control) | 14 | exact | code verification |
| G1 | a2 | the scratch script of D5 on the branch's release binary | the live show_view entry equals the golden's with T inserted at byte 45 285, and the made golden equals the old one with exactly that insertion: 70 694 bytes, 74 entries, 73 entries byte-identical | a2 ("changed only in that entry") | holds | exact | unchanged default output |
| G2 | a2, a3 | on a scratch copy of the branch head (`git archive`) with G1's golden: `project_list_f270` and `golden_every_tool_f1001` | both pass | the brief ("the golden's test with the diff applied in a scratch copy passes") | pass | exact | unchanged default output |
| G3 | a2 | on the branch: `project_list_f270` and `golden_every_tool_f1001` | each fails, and only with the message that show_view differs from the golden | the brief ("failing on that diff alone is expected") | as stated | exact | unchanged default output |
| E1 | a3 | `show_view_description_f987`, `canvas_process_f978`, `canvas_view_f976`, `canvas_picture_f984`, `tool_list_f275`, `default_f1` (unedited) | pass | a3; rule 7 | pass | exact | unchanged default output |
| L1 | - | `cargo test -p rcfd-mcp --release --lib` | pass | rule 7 | pass | exact | code verification |
| L2 | - | `cargo fmt -p rcfd-mcp --check` (`rustfmt --check` of the touched files on os error 206); `cargo clippy -p rcfd-mcp --release --all-targets -- -D warnings` | clean | rule 7 | clean | exact | code verification |
| L3 | a3 | `git diff --name-only 44dfba15 HEAD`; every committed `*.mutation.patch` applies (`git apply --check`) | only this ADR, `project.rs`, `docs/mcp-tools.md`, the new test and its patch, the re-based patch of D3, the proposal file; every patch applies | the brief's owned files; Q1; rule 16 | as stated | exact | unchanged default output |
| L4 | - | `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check docs/roadmap/proposals/0860-F-1005.json`; `python scripts/process_report.py --check` | pass (the last: only a generated file not current may fail) | rules 7, 9 | pass | exact | code verification |

No row is of kind validation: the acceptance claims no agreement with a measured case. No shared solver file is touched,
so `baseline_hashes` is not run; no Studio file, so no `npm test`.

### Negative controls and mutations (rule 16)

On scratch copies of the final commit (`git archive` into the scratch folder), one target folder for them under the
scratch folder, each change undone afterwards.

| Id | Change | Must |
|---|---|---|
| N1 | the new test with 44dfba15's `project.rs` | fail `d1` (14 missing) and `d2` |
| M1 | the description without `, mesh_picture {mesh: an entry of list_meshes that reads as a mesh} (the picture of that mesh)` | fail `show_view_description_f1005` (`d1`) |
| M2 | `seeds?: 1 to 1000` becomes `seeds?: 1 to 100` | fail `show_view_description_f1005` (`d1`) |
| M3 | `Show a view in the Studio` becomes `Show the view in the Studio` | fail `show_view_description_f1005` (`d2`) |
| M4 | `docs/mcp-tools.md` without `` `mesh_picture` {`mesh`: ...} `` (the clause of D2) | fail `show_view_description_f1005` (`d3`) |
| M5 | M3 on the copy of G2 (with G1's golden) | fail `project_list_f270` (show_view differs from the golden) |
| R1 | the re-based patch of D3 | fail `show_view_description_f987` (`d1`), as ADR 0838 registered |

M1 is committed as `crates/rcfd-mcp/tests/show_view_description_f1005.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test -p rcfd-mcp --release --target-dir target/mutation --test show_view_description_f1005`.

## Size

Size (agent): done; 0; 0; 2; 130000

(Expected outcome done; no further registration; no heavy run; two questions for the maintainer, Q1 and Q2; about
130 000 bytes read.)

## Decision rule

**done** for F-1005 if the description names both kinds as registered (S1, S3, S4), the golden's diff is that one entry
alone (G1, G3), every other entry is unchanged (S2, G2, E1, L3) and each of N1, M1 to M5 and R1 is caught as stated, with
L1, L2 and L4 holding; **partial** otherwise, naming the check that missed. A missed limit is recorded with its number
and held as a `*_known_miss` record (rule 2).

## Not covered

- The golden itself: the lead re-records it (D5). Until then `project_list_f270` and `golden_every_tool_f1001` fail on
  this branch (G3).
- `docs/mcp-tools.md`'s show_view section still does not give the forms of ADR 0807 (`mesh {case}`, `setting`,
  `monitor {case}`), F-978's `process` or the run form of ADR 0817, which the description names; Q2.
- `export_view` of the two kinds (F-1006); `read_view`.

## Open questions for the maintainer

- **Q1. The re-based patch of ADR 0838 (outside the owned files).** (a) re-base
  `show_view_description_f987.mutation.patch` on the new line, the same deletion (D3), checked by R1; (b) leave it, and
  the lead's push stops on it. Recommendation: (a), taken on the maintainer's standing instruction of 2026-11-11 (take the
  recommendation), as ADR 0816 and ADR 0820 did.
- **Q2. The rest of the show_view section of `docs/mcp-tools.md` (scope).** (a) leave it; (b) an item that adds the
  forms the description names and the section lacks (finding 2, "Not covered"). Recommendation: (b), a small item of its
  own; not taken here, as it is outside F-1005's acceptance.

## Amendment 1 (2026-11-29): E1's `canvas_process_f978` needs the engine binaries built

Written after the first run of the registered checks (`run.sh`, 13:45 to 13:48) and before any corrected run; nothing
above is changed.

**What was wrong.** The set-up built only `rcfd-mcp` and its tests (`cargo build --release -p rcfd-mcp --tests`). E1's
`canvas_process_f978` starts runs, and its helper (`tests/common/mod.rs` line 147) stopped before any check:
`...\target\release\rcfd.exe missing: the project run tools need it next to rcfd-mcp (cargo build -p rcfd-cli -p
rcfd-runner)`. Its one test failed in 0.00 s and checked nothing; that run decides nothing and is recorded as not
deciding. Every other test of that run ran its body (its results go in the addendum as they came out).

**Corrected set-up.** `cargo build --release -p rcfd-cli -p rcfd-runner` into the same target folder, then
`cargo test -p rcfd-mcp --release --test canvas_process_f978` run once. The limit (pass) is unchanged; the test is not
edited.

## Addendum 1: results (2026-11-29)

Written after the runs; nothing above is changed. Release profile, `CARGO_TARGET_DIR` in the scratch folder,
`CARGO_BUILD_JOBS=8`. Commits: 24ab7b4a (this registration, alone), 24ae28b8 (the description, `docs/mcp-tools.md` and
`show_view_description_f1005.rs`, after `cargo fmt -p rcfd-mcp`), b437f426 (the committed mutation and the re-based
patch of D3), 5352878c (amendment 1), then this addendum and the proposal file. Runs: `run.sh` once (13:45 to 13:48),
then, after amendment 1, the build of `rcfd-cli` and `rcfd-runner`, `canvas_process_f978` once and `make_golden.py`
once (`run2.log`); the controls and mutations once by `mut.sh` on a `git archive` copy of 5352878c (`mut.log`). Logs
are in the scratch folder.

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| S1 | 0 of 14 phrases missing | 0 of 14 (`d1` ok) | yes |
| S2 | T once; the rest equal to `OLD` | T once; 2 078 bytes, 1 548 without T, equal to `OLD` (`d2` ok) | yes |
| S3 | 0 of 7 phrases missing in `docs/mcp-tools.md` | 0 of 7 (`d3` ok) | yes |
| S4 | `OLD` misses 14 of 14 | 14 of 14 (`n1` ok) | yes |
| G1 | the made golden is the old one with T at byte 45 285: 70 694 bytes, 74 entries, 73 byte-identical | live list 58 tools, re-serialised equal to the response; golden 70 164 to 70 694 bytes, 74 to 74 entries, 73 byte-identical, equal to the old with T at 45 285: true; show_view is entry 52 | yes |
| G2 | with G1's golden, `project_list_f270` and `golden_every_tool_f1001` pass | 1 passed and 1 passed | yes |
| G3 | on the branch each fails, only because show_view differs from the golden | `project_list_f270` exit 101 at line 211, `"show_view" differs from the golden`; `golden_every_tool_f1001` exit 101 at line 59, `"show_view" differs from the golden` (the name printed as a JSON value, with quotes) | yes |
| E1 | the six files pass unedited | `show_view_description_f987` 3, `canvas_view_f976` 4, `canvas_picture_f984` 1, `tool_list_f275` 8, `default_f1` 2 passed; `canvas_process_f978`: the first run stopped in its set-up (amendment 1, not deciding), the corrected run 1 passed, 1 ignored (an existing record of ADR 0836) | yes |
| L1 | `rcfd-mcp --lib` passes | 18 passed, 0 failed, 1 ignored (an existing known miss of ADR 0067) | yes |
| L2 | fmt and clippy clean | `cargo fmt -p rcfd-mcp --check` exit 0; `cargo clippy -p rcfd-mcp --release --all-targets -- -D warnings` exit 0 | yes |
| L3 | only the registered files; every patch applies | `git diff --name-only 44dfba15 HEAD`: `project.rs`, `show_view_description_f1005.rs` and its patch, the re-based `show_view_description_f987.mutation.patch`, `docs/mcp-tools.md`, this ADR (the proposal file comes with this addendum); 111 committed patches, 111 apply (`git apply --check`) | yes |
| L4 | `docs_site`, the proposal check, the process report | in addendum 2, run after this addendum is committed | addendum 2 |

### Negative controls and mutations

| Id | Must | Measured | Caught |
|---|---|---|---|
| N1 | fail `d1` (14 missing) and `d2` | exit 101; `d1` 14 of 14 missing, `d2` failed | yes |
| M1 (committed) | fail `d1` | exit 101; `d1` 2 of 14 missing (`mesh_picture {`, `mesh_picture {mesh: an entry of list_meshes`), `d2` failed too | yes |
| M2 | fail `d1` | exit 101; `d1` missing `streamlines {axis?, seeds?: 1 to 1000}`, `d2` failed too | yes |
| M3 | fail `d2` | exit 101; `d2` 2 080 bytes, 1 550 without T against `OLD`'s 1 548; `d1` passed | yes |
| M4 | fail `d3` | exit 101; `d3` missing `` `mesh_picture` {`mesh` `` | yes |
| M5 | fail `project_list_f270` with G1's golden | exit 101, `"show_view" differs from the golden` | yes |
| R1 | fail `show_view_description_f987` (`d1`) | exit 101; `d1` 1 of 22 missing, `mesh {case}` | yes |

### Deviations and what was not run

Amendment 1 (the first `canvas_process_f978` run stopped in its set-up). G3's and M5's message reads
`"show_view" differs ...` with quotes, as ADR 0839 recorded. `make_golden.py` left its fresh project folder (`f1005-*`)
in the scratch folder. Not run: `baseline_hashes` (no solver file), `npm test` (no Studio file; held by F-986's agent),
the other integration tests of `rcfd-mcp`. The golden is not edited: G1's file
`w49i-work/f1005-show-view-description-scratch/golden_new.json` is the old golden with T inserted at byte 45 285
(D5), for the lead to re-record; it is a changed entry, not the additive class.

Actual size: done; 1 further registration (amendment 1); 0 heavy runs; 2 questions (Q1, Q2); about 135 000 bytes read.

### Decision

S1 to S4, G1 to G3, E1, L1 to L3 hold and N1, M1 to M5 and R1 are each caught; with L4 (addendum 2), **done** by the
registered rule. Q1 (taken, recommendation (a)) and Q2 stay for the lead.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 0860, 2026-11-29, done: show_view's description names picture (run, field, snapshot, and by picture iso level, slice axis and at, cut_surface axis, at, keep, vectors, streamlines axis and seeds) and mesh_picture (mesh) as docs/mcp-tools.md now gives them, 530 bytes inserted and nothing else changed; the golden's diff is show_view's entry alone (T at byte 45 285, 73 of 74 entries byte-identical), left for the lead to re-record; 7 of 7 controls and mutations caught, one committed.

> Follow-ups: none (Q2 is left for the lead).

The same entries are `docs/roadmap/proposals/0860-F-1005.json`.

## Addendum 2: L4 (2026-11-29)

Run once each after addendum 1 was committed (57effd42).

| Id | Limit | Measured | Met |
|---|---|---|---|
| L4 | pass (process report: only a generated file not current may fail) | `docs_site` 2 passed, 0 failed; `roadmap_proposals.py check docs/roadmap/proposals/0860-F-1005.json` exit 0 ("F-1005: todo -> done; note + 488 characters"); `process_report.py --check` 1 failure, only "generated file is not current: docs/adr/index.md", left to the lead (rule 9) | yes |

With L4 met, F-1005 is **done** by the registered rule. For the lead: the golden's show_view entry is to be re-recorded
(D5; `golden_new.json` in the scratch folder); until then `project_list_f270` and `golden_every_tool_f1001` fail on
show_view alone (G3).

## Answers of the maintainer (2026-11-29), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

1. Q1: option (a). The re-based `show_view_description_f987.mutation.patch` (the same deletion on the new line) is accepted.
2. Q2: option (b). F-1007 (`docs/mcp-tools.md`'s show_view section names every panel kind the description names).

The golden's show_view entry was re-recorded by the lead in the merge (5c2b3005) from the agent's file, checked first: the old
golden with 530 bytes inserted at byte 45 285, show_view the only tool entry that differs. Pushed at f5dd0113.
