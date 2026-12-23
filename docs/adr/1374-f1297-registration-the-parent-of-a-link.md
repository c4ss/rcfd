# ADR 1374: F-1297 registration: the parent of a link

Status: **REGISTERED 2026-12-23, written before any code of F-1297 and before any run of its checks.** Results go in addenda at the end; nothing above them is
changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1297-link-parent.md`
([the brief](briefs/f1297-link-parent.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch
`f1297-link-parent`, base 53f6a4e4a (ee62a9bc5 with F-1306 merged), scratch folder `E:/projects/cfd/w49i-work/f1297-link-parent-scratch`.

Size (agent): done; 0; 0; 0; 300000

## The acceptance, by clause

(a) Every place on main that judges a path under a folder limit judges it as the operating system resolves it: a link is followed before a `..` after it is applied. For `solid_check` and `solid_run` this holds for the files a case names and for
the names it writes; for the project tools for the mesh and part files of a case and of a set-up; for the edit hook for the file of the call. (b) One function holds the rule. (c) A link that stays inside is accepted, and the results keep their bits. (d) On Windows, where the system itself
takes `..` out by name, the replies are unchanged, but for the hook's drive form (D5).

## What was read, and the cause

Read: `solid.rs`, `edit_hook.rs` (`rcfd-mcp`), `paths.rs` (`rcfd-project`), `meshes.rs`, `inventory.rs`, `revisions.rs` (`rcfd-workspace`), `case.rs`, `analysis_setup.rs`, `validate_case.rs`, `service.rs` (`rcfd-api`), and all uses of `ParentDir` in
`crates/*/src`. POSIX.1-2017, base definitions 4.13 (pathname resolution), is cited from memory: a link is replaced by its contents before the next component is resolved. That Windows takes `..` out of the text before it opens a path is seen in the
seeds of ADR 1359 and 1375 and is asked again here by the oracle below. Neither page was fetched.

On Unix `link/..` is the folder above the link's target; by name it is the folder that holds the link. Five places on main take `..` out by name and then let the reader open the text as written: `lexical` of `solid.rs`, `resolve_mesh_file` and `normalise` of
`meshes.rs`, `normal` of `analysis_setup.rs`, the missing-file part of `outside_sandbox` in `case.rs`, `normalize` of `edit_hook.rs`. `sandbox_path`, `sandbox_contains` and `resolve_in` refuse every `..` and stay as they are.

## Design

**D1, the rule.** `rcfd_project::paths::parent(path)` gives the folder that `path/..` is to the system. If the last component is a link, on Unix, it is the parent of what the link leads to; a link that leads nowhere has none. Otherwise it is the path without its last
name; a root is its own parent; a path without a name to take away (empty, a drive, one that ends in `..`) has none. Only the last component needs a look: the folder above `a/b`, `b` no link, is `a` wherever `a` leads. So a path without a link before a `..` gives the same text as before.

**D2, solid tools.** `lexical` asks D1 for each `..`; where D1 has no answer the `..` stays, and `sandbox_path` refuses it (1004).

**D3, project tools.** `resolve_mesh_file`, `normalise` and `normal` ask D1 on the path under the project root. No answer, or one outside the root, is the refusal they give today for a `..` above the root. A link inside the project followed by `..` now names the
file the system opens; before, a file of another folder was named. A link that is left in the path is refused as before (`resolve_in`).

**D4, a missing file.** `outside_sandbox` asks D1 too; a link that leads nowhere is refused.

**D5, the edit hook.** It cannot know whether the calling tool takes `..` out by name before it opens the file, so it refuses a call when either reading lies in a guarded folder. This only adds refusals. A path with a drive and no slash (Windows) is read from the
input's `cwd` when that is on the same drive, else from the hook's own folder; today a `..` at its start is lost.

## Checks

The oracle is the system: the test opens the text as written with `std::fs` and compares where it leads with the root. So one table serves both systems, and says for each seed what this system does. The outside meshes have a surface group of a
name of their own, which must be in no reply. Seeds: links to a folder outside followed by one and two `..`; the same behind a link that stays inside; the same as an absolute path; one whose name lies in `meshes/`; links that stay inside followed by one and two
`..`; one whose name leaves the root while the system stays in it; a link that leads nowhere.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| L1 | b | `parent` on links (outside, inside, chained, to a file's folder, to nothing), folders, missing names, roots | the file `parent(p)/x` is the file the system opens as `p/../x`, or both have none | the system | all | 1 | code verification |
| S1 | a, c | `solid_check`, `solid_run` under `--root`: `mesh.file` | 1004 where the system leaves the root or opens nothing, else accepted | the system | all | 1 | code verification |
| S2 | a | `solid_run`: `output.vtu`, `output.report`, `reduction.file`; `solid_check`: `superelements.<n>.file` | the same; nothing outside made or changed | the system | all | 1 | code verification |
| S3 | c | the `.vtu` of each accepted run of S1 against the run without a root | equal in every byte | acceptance | all | 1 | code verification |
| P1 | a, c | `validate_case`, `inspect_mesh`, `check_case_mesh` of a project, flow and solid case | no accepted reply and no outside name where the system leaves the root or opens nothing; else accepted, and the file named is the file opened | the system | all | 1 | code verification |
| U1 | a, c | a set-up's check with its case's `mesh.file` | no error only where the system opens the set-up's mesh | the system | all | 1 | code verification |
| M1 | a | the missing-file rule | outside or nowhere refused, inside not | the system | all | 1 | code verification |
| H1 | a, d | the edit hook, with links and with the drive form (Windows) | refused where either reading is guarded; a file of `notes/` by both readings allowed | D5 | all | 1 | code verification |
| N1 | a | without a root the solid tools open each outside seed that the system opens | all | rule 16 | all | 1 | code verification |
| E1 | d | the existing suites of `rcfd-project`, `rcfd-workspace`, `rcfd-mcp`, `rcfd-api`, unedited, Windows | 0 failed but those that fail at the base | rule 3 | 0 | 1 | unchanged default output |

L1 to N1 run on Linux (hosted) and on Windows (here). A Windows row holds a project path with a link left in it (the chained seed) to be refused, by the old rule.

Mutations: MU1 `parent` does not look at links (caught on Linux by L1, S1, S2, P1, U1, M1); MU2 a link that leads nowhere is taken by name (Linux: L1, S1); MU3 the hook's second reading is left out (Linux: H1); MU4 the hook's drive form is left out (Windows: H1). MU1 is committed as a patch.

## Decision rule

Done when every row is met on both systems and the four mutations are caught. Partial when a clause is missed. Todo when an outside seed is accepted.

## Not covered

- `rcfd run`, `restart` and `check` with `--root` are not on main; they are looked at on the branch of F-1296.
- A link turned between the check and the opening.
- macOS is not run; the rule of `parent` is for every Unix.

## Amendment 1 (2026-12-23, before the registered runs)

The tests were tried once on Windows while they were written: every row was met, and nothing was changed after it. They were not tried on Linux; the first hosted run is the registered one. M1 is a unit test beside `outside_sandbox`, L1 and U1 are in
`crates/rcfd-api/tests/links_f1297.rs`, the others in `crates/rcfd-mcp/tests/links_f1297.rs`. Added to E1: the existing suites of `rcfd-project`, `rcfd-workspace` and `rcfd-mcp` on Linux, since D1 only acts there.

## Amendment 2 (2026-12-23, while the registered runs were under way)

A committed patch is checked by the lead's push run on Windows, where MU1 changes nothing: links are not followed there by design. The committed patch is therefore MU5: MU1, and a root without a parent, which L1 catches on both systems. MU1 to MU4 stay as registered and are run by
themselves; MU5 is run on Windows. No limit is changed.
