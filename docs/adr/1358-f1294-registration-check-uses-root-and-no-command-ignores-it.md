# ADR 1358: F-1294 registration: `rcfd check` uses `--root`, and no command ignores it

Status: **REGISTERED 2026-12-22, written before any code of F-1294 and before any run of its checks.** Results go in addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1294-check-root.md`
([the brief](briefs/f1294-check-root.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7.
Branch `f1294-check-root`, base 611b77117, scratch folder `E:/projects/cfd/w49i-work/f1294-scratch`.

Size (agent): done; 0; 0; 0; 150000

## The acceptance, by clause (the lead's words)

(a) `rcfd check --root` confines the same file keys as `rcfd run --root` and refuses at the same key with the same text; a form of `check` that cannot do that refuses the flag by name. (b) Every other
subcommand that accepts `--root` and ignores it is listed here and treated alike. (c) Without `--root` every output keeps its bytes. (d) CLI help: additive lines only.

## What was read, and what happens today

Read: `rcfd-cli/src/main.rs`, `cmd_*.rs`, `rcfd-runner/src/main.rs` and `site/cmd.rs`, `rcfd-mcp/src/main.rs`, `rcfd-workspace/src/solid_run.rs`, in rcfd-api `case.rs`, `runctl.rs`, `facts.rs`, `refine.rs`,
`cosim_case.rs`, `sim.rs`; every use of the text `--root` in the repository. Asked, before this was written, with the binary of ADR 1346 (the same sources of rcfd-cli): each command with and without
`--root <dir>` on a case whose mesh lies outside `<dir>`. No external source.

| Command | With `--root <dir>` today | After |
|---|---|---|
| `run`, `restart`, `check --inputs`, `rcfd-solid-run` | used | the same |
| `check`, `check --json`, `check --facts`, `check --refine 2` | **ignored**, exit 0, the outside mesh is read | used (D1) |
| `serve --cosim <case>` | the service is confined, the files of the hosted case are **not** | used (D2) |
| `run --interpolate-case <case>` | the case is confined, the mesh the source case names is **not** | used (D2) |
| `reactor`, `acoustics`, `fwh` | **ignored**, the file is read | refused by name (D3) |
| `schema`, `workflow templates`, `workflow show`, `data`, `cases`, `site` | ignored; they read no case | refused by name (D3) |
| `validate`, `study`, `map`, `check-mesh`, `partition`, `sample`, `inflate`, `convert`, `post`, `post derive`, `workflow run`, `call`, `version`, `project hash` | exit 2, by chance: the folder counts as one more argument, and the text does not name `--root` | refused by name (D3) |
| `solid`, `duct-modes`, `project` (others) | exit 2, "unknown option '--root'" | refused by name (D3) |
| `run`, `restart`, `check`, `serve`, `rcfd-mcp` with `--root=<dir>`, or `--root` as the last word | **ignored**, everything is read; `rcfd-solid-run` refuses both | refused (D4) |
| `rcfd-runner <any command>` | **ignored**; a run is confined to its `--project` whatever `--root` says | refused by name (D5) |
| `help`, `--help` | prints the help | the same: it reads no file |

## Design

**D1.** `cmd_check` loads the case with the root, as `cmd_run` does; `check_only` builds the simulation, whose readers ask at each key (ADR 1310 D2, D3). `--facts` and `--refine` build less than a run (the mesh, or nothing), so
with a root they first build the simulation, print its refusals as `run` does and stop with exit 3. For a chain `check` checks the base case, as documented; the files that a stage sets are asked when
the stage starts, and `check` does not read them.

**D2.** The case of `serve --cosim` and the source case of `--interpolate-case` are loaded with the root. The files a person names on the command line (the case, a checkpoint) are not asked, as for `run`.

**D3.** `dispatch` refuses `--root` for every command but `run`, `restart`, `check` and `serve`, before the command does anything: exit 2, naming the command and the flag. `validate` and the commands that solve
(`study`, `map`, `sample`) could learn the root; none does today, and nobody relies on it, so this item only makes them say so.

**D4.** `rcfd_api::case::root_option` reads the flag for `rcfd` and `rcfd-mcp`: one folder, given once, as `--root <dir>`. `--root=<dir>`, no value, an empty one, one that starts with `--`, or a second `--root` is an error (exit 2).

**D5.** `rcfd-runner` refuses `--root` and `--root=...` (exit 1, its code for a wrong command line) and names `--project`.

**D6.** Help: added lines in the paragraph of `check` only. `docs/run-control.md` says the same.

These choices are taken on the maintainer's standing instruction (take the recommended option).

## Checks

`crates/rcfd-cli/tests/check_root_f1294.rs`. Eighteen seeds: `mesh.file`, `chemistry.mechanism`, `chemistry.thermo`, `tables.<n>.file`, `udf.<n>.file`, `restart.from`, `restart.source_case` and
`motions.<n>.inertia_from.solid_case` with the file outside the root, by `..` and by absolute path (16); the mesh of a source case; the motion history of a linked solid case.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K1 | a | each seed: `rcfd run --root` exits 3 and writes a line with the key and "outside the sandbox"; `rcfd check --root` exits 3 and writes the same line; `check --json --root` has a diagnostic with that key and that text | 18 of 18 | acceptance | met | exact | code verification |
| K2 | a | each seed with `check --facts --root` and `check --refine 2 --root`: exit 3, the same line, nothing on standard output | 36 of 36 | acceptance | met | exact | code verification |
| K3 | a, c | negative control. Each seed without `--root`: `check` exits 0 (18). The eight keys with the file inside and `--root`: `check`, `--json`, `--facts` and `--refine 2` give the exit code and the bytes they give without it (32) | 50 of 50 | acceptance | met | exact | code verification |
| K4 | c | digest of exit code, standard output and standard error of `check`, `--json`, `--facts`, `--refine 2`, `--inputs`, `validate` and `run --check-only` without `--root` on the eight inside cases, against the same from the base; recorded from the base before the registered run (Windows; printed only elsewhere) | equal | acceptance | equal | exact | unchanged default output |
| N1 | b | each other command (27 command lines) with `--root`: exit 2, standard error has "does not take --root" and the command, nothing on standard output, no file written | 27 of 27 | D3 | met | exact | code verification |
| N2 | b | `run`, `restart`, `check`, `serve` with each of the five forms of D4: exit 2, "--root needs one folder" | 20 of 20 | D4 | met | exact | code verification |
| S1 | b | `serve --stdio --cosim` with the mesh outside: with `--root` exit 1 at `mesh.file`, "outside the sandbox"; without it, and with it and the mesh inside, the participant is hosted and the exit code is 0 | 3 of 3 | D2 | met | exact | code verification |
| S2 | b | `run --interpolate-case` whose source case names a mesh outside: with `--root` exit 1, "outside the sandbox"; without it, and with it and the mesh inside, it is initialised | 3 of 3 | D2 | met | exact | code verification |
| H1 | d | the help with the added lines taken out has the digest of the base's help, 0xa58f782cd7c130ff | equal | the base's binary | equal | exact | unchanged default output |

`crates/rcfd-runner/tests/root_refused_f1294.rs`, `crates/rcfd-mcp/tests/root_form_f1294.rs`:

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | b | `rcfd-runner start <case> --root <dir>`, with `--root=<dir>`, and `list --root <dir>`: exit 1, the text names `--root` and `--project`, no run is made; control: `start --no-runner` without it makes a run | 4 of 4 | D5 | met | exact | code verification |
| M1 | b | `rcfd-mcp` with each of the five forms of D4: exit 2, "--root needs one folder"; control: `--root <dir>` with an empty input ends with 0 | 6 of 6 | D4 | met | exact | code verification |
| T1 | c | unedited: all tests of rcfd-cli and rcfd-runner, the library and the server tests of rcfd-mcp that start it with `--root` | pass, or fail the same way on the base | rule 3 | pass | exact | unchanged default output |
| Q1 | rule 7 | `fmt_check.py` and clippy `-D warnings` of rcfd-api, rcfd-cli, rcfd-runner, rcfd-mcp; `docs_site`; the proposal; every tracked `*.mutation.patch` applies; `process_report.py --check` (only the generated `docs/adr/index.md` and `docs/reference-data.md`, not current on the base); `npm run capabilities` leaves the inventory as it is | as stated | the rules | met | exact | code verification |

**Mutations**, on a copy with a `CARGO_TARGET_DIR` of its own, run once:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | `check` loads the case without the root | K1 (committed as `check_root_f1294.mutation.patch`) |
| MU2 | `--facts` and `--refine` do not build the simulation first | K2 |
| MU3 | `dispatch` lets every command take the flag | N1 |
| MU4 | `root_option` takes any form | N2, M1 (committed as `root_form_f1294.mutation.patch`) |
| MU5 | `serve --cosim` loads the case without the root | S1 |
| MU6 | the source case of `--interpolate-case` is loaded without the root | S2 |
| MU7 | `rcfd-runner` does not refuse the flag | R1 (committed as `root_refused_f1294.mutation.patch`) |

## Decision rule

F-1294 is **done** if every check holds in the one run and MU1 to MU7 are caught; else **partial**, with the misses named. A miss is recorded as a miss; a faulty set-up is amended openly without
changing a limit, and the first test is kept as an ignored record. The binaries of each tree come from a target folder of that tree's own (base, branch, mutated copy).

## Not covered

- A plain `rcfd check` takes `--case-dir` and ignores it in the same way; and most commands ignore an option they do not know, so a mistyped `--rot <dir>` of `run` is dropped (its folder then counts as a second case, exit 2, but `--rot=<dir>` is not
  seen). Both are proposed as one follow-up.
- `rcfd` cannot tell a `--root` that is the value of another option (`project trash --reason --root`): it is refused.
- A mesh recipe and links: the same readers as `run`, checked there (ADR 1310 T1, ADR 1317 L1).

## Open questions for the maintainer

None.

## Amendment 1: the summary, and K4 (2026-12-22, before any build or run)

**In plain words, the row that matters most.** If you start the server as `rcfd-mcp --root=<dir>`, with an equals sign, it is **not** confined to `<dir>`: the flag is dropped without a word, and without `--project` the server's tools
read and write files anywhere you can. The same holds for `rcfd serve --root=<dir>`, and for `--root` with no folder after it. With `--project <dir>` the server is confined to the project instead, not to the folder of `--root=`. Write `--root <dir>`, with a space.
From this item on every other form stops with exit code 2 and says so. The other rows: `rcfd check --root` read files outside the folder and said nothing, and now asks as `run` does; every command that would not confine its files refuses the flag by name.

Searched for the form `--root=<dir>`: every tracked file, with the docs, the README, `SECURITY.md`, the Claude plugin (`clients/`), the Studio, the wiki and the example projects. None shows it, so there is nothing to correct; the plugin's
`.mcp.json` and the README use `--root` and the folder as two arguments. `docs/mcp-tools.md` gains the sentence on the form that is refused.

**K4** is recorded from the base build (611b77117, a target folder of its own) before the branch's first run and committed then; the addendum names that commit. Limits do not change.

The follow-up is F-1295, "rcfd refuses an option it does not know" (the lead's number).

## Amendment 2: the mesh folder of the test (2026-12-22, after the first recording on the base, before any run of the branch)

The first recording of K4 on the base (digest 0xe6726b9c1bb49f5d, equal twice) shows `check` with exit 3 on the case with the mesh inside: `rcfd convert <case> <folder>` writes `<folder>/polyMesh`, and the test's
cases name `<folder>`. A fault of the set-up, seen before a binary of this branch exists. The cases of the test now name `<folder>/polyMesh`; checks and limits do not change. K4 is recorded again on the base; the first digest is not used.

## Addendum 1: results (2026-12-22)

**First, for whoever starts the server.** Until this item `rcfd-mcp --root=<dir>` (with an equals sign) dropped the flag without a word; without `--project` its tools then read and wrote files in every folder. Write `--root <dir>`, with a
space. Every other form now stops the server, and `rcfd serve`, `run`, `restart` and `check`, with exit code 2.

K4 was recorded from the base build (611b77117) and committed as **2a07fe5ad** before the branch's first run. The one registered run is at that commit: Windows, release, 2 build jobs, 2 test threads; nothing repeated.

| Id | Result | Limit | Verdict |
|---|---|---|---|
| K1 | 18 of 18: `check`, `check --json` and `run` refuse at the same key with the same text, exit 3 | 18 of 18 | met |
| K2 | 36 of 36 | 36 of 36 | met |
| K3 | 50 of 50 | 50 of 50 | met |
| K4 | 0xfcaf4e7a40321c37, 56 command lines | the base's | met |
| N1 | 27 of 27 | 27 of 27 | met |
| N2 | 20 of 20 | 20 of 20 | met |
| S1 | refused at `mesh.file` with exit 1; the two controls host the participant | 3 of 3 | met |
| S2 | refused with exit 1 ("--interpolate-from source-out.toml: ... source case mesh: file '../../outside/foam/polyMesh' is outside the sandbox"); the two controls are initialised | 3 of 3 | met |
| H1 | 0xa58f782cd7c130ff without the three added lines | the base's | met |
| R1 | 4 of 4 | 4 of 4 | met |
| M1 | 6 of 6 | 6 of 6 | met |
| T1 | all tests: rcfd-cli 181 passed, rcfd-runner 113, rcfd-mcp 401, rcfd-workspace 132, the library of rcfd-api 169; none failed. Of five more test files of rcfd-api 19 passed and 3 failed: the three tests that wait for the maintainer (ADR 1310 addendum 3), red on the base too | pass, or as on the base | met |
| Q1 | formatting and clippy clean; `docs_site` passes; 440 of 440 mutation patches apply; the capabilities written again leave `inventory.json` and `studio-coverage.md` as they are; `process_report.py --check` fails for `docs/adr/index.md` and `docs/reference-data.md` only | as stated | met |

**Mutations**, on a copy; the unchanged copy passes. 7 of 7 caught:

| Id | Caught by |
|---|---|
| MU1 | K1 18 of 18 |
| MU2 | K2, 7 rows: the mesh and the solid case with `--refine`, the mesh of a source case with both forms, the motion history with `--refine`. The other rows are refused when the case is loaded or its mesh is built |
| MU3 | N1 27 of 27 |
| MU4 | N2 20 of 20, M1 5 forms |
| MU5 | S1 |
| MU6 | S2 |
| MU7 | R1 (all four rows: the refused starts made runs) |

**The binaries held the code under test.** Three trees, three target folders of their own (base copy, worktree, mutated copy). The logs name each tree's path for every `rcfd` crate: 18 on the base (`rcfd-mcp` is not needed there), 19 on the branch, 19 on the mutated copy, and no other path.

**What this changes for a person.** `rcfd check --root <dir>` can now fail where it said ok: a file of the case lies outside `<dir>`, and `rcfd run --root <dir>` refuses it in the same words. `rcfd-runner` with `--root` stops with exit 1 and names `--project`.

**Deviations:** amendments 1 and 2. The first recording of K4 was made with a wrong mesh folder in the test and is not used. The hosted gate is not started; the lead says when.

**For the lead: roadmap entry.** F-1294

> Status: done, if the hosted gate shows no failure but the three tests that wait for the maintainer.

> Note: the proposal's.

Size (agent), actual: done; 0; 0; 0; 300000 (the bytes read are an estimate, not a count).

## Amendment 3: the refusal of `--root=<dir>` lands first, alone (2026-12-22, before any code or run of it)

**Which branch you are reading.** This file has the same text on two branches. `f1294-check-root` holds the whole item, with the results of addendum 1; it waits for the maintainer's answer on the F-1264 patch.
`f1294-root-equals-refused`, off 6cd356cb3 (`lead-batch14-1222`), holds **only this amendment's part**, because the loss without a word should not wait. Where only that branch has landed, addendum 1 does not describe the program:
D1, D2, D3, D5 and D6 are not there, and F-1294 stays todo in the roadmap.

**The part.** On 6cd356cb3 two commands take `--root`: `rcfd-mcp` and `rcfd serve`. Both refuse every form but `--root <dir>`, given once, with exit code 2 and "--root needs one folder, given once as `--root <dir>`" (D4). `root_option`, the change
of `rcfd-mcp`, its test, the mutation patch of MU4 and the sentence of `docs/mcp-tools.md` are those of the whole branch, word for word. In `dispatch` only `serve` asks. `docs/service-protocol.md` gains one sentence.

**Not in the part.** `rcfd run`, `restart` and `check` do not know `--root` on 6cd356cb3: neither the help nor the docs name it for them, and they drop it in both forms, as they drop any option they do not know. Confining them is F-1264 and the
rest of this item.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| P1 | `rcfd serve --stdio` with each of the five forms of D4: exit 2, "--root needs one folder", nothing on standard output; controls: `--root .` and no flag, with an empty input, end with 0 (`crates/rcfd-cli/tests/serve_root_form_f1294.rs`) | 7 of 7 | D4 | met | exact | code verification |
| P2 | M1 on this branch | 6 of 6 | D4 | met | exact | code verification |
| P3 | unedited: all tests of rcfd-cli and rcfd-mcp, the library of rcfd-api | pass, or fail the same way on 6cd356cb3 | rule 3 | pass | exact | unchanged default output |
| P4 | `fmt_check.py` and clippy `-D warnings` of rcfd-api, rcfd-cli, rcfd-mcp; `docs_site`; every tracked `*.mutation.patch` applies; `process_report.py --check` (only generated pages not current) | as stated | the rules | met | exact | code verification |

**Mutation:** `root_form_f1294.mutation.patch` (MU4), on a copy with a target folder of its own; it must be caught by P2, and by P1 when that test is run on the same copy.

**Decision rule.** The part may land if P1 to P4 hold in one run and the mutation is caught. Nothing is built before the lead's word.

## Addendum 2: results of the part of amendment 3 (2026-12-22)

`rcfd-mcp` and `rcfd serve` stop at every form of the flag but `--root <dir>`, given once. One run at ec9d95e3a of `f1294-root-equals-refused` (Windows, release, 2 build jobs, 2 test threads); nothing repeated.

| Id | Result | Limit | Verdict |
|---|---|---|---|
| P1 | 7 of 7: five forms refused with exit 2, the two controls end with 0 | 7 of 7 | met |
| P2 | 6 of 6 | 6 of 6 | met |
| P3 | rcfd-cli 177 passed, rcfd-mcp 403, the library of rcfd-api 169; none failed | pass, or as on 6cd356cb3 | met |
| P4 | formatting and clippy clean; `docs_site` passes; 442 of 442 mutation patches apply; `process_report.py --check` fails for `docs/adr/index.md` only, a generated page | as stated | met |

**Mutation** MU4, from its committed patch, on a copy: caught by P2 (the 5 forms) and by P1 (the 5 forms); with it both programs start as if nothing were wrong. The unchanged copy passes both.

**The binaries held the code under test.** Two trees, two new target folders; the logs show all 19 `rcfd` crates compiled from the worktree, and all 19 from the copy for the mutation, no other path.

**What this changes for a person.** A start line with `--root=<dir>` that seemed to work now stops with exit code 2: write `--root <dir>`. It was not confined to `<dir>` before.

**Deviations:** none. By the rule of amendment 3 the part may land; F-1294 stays todo until the whole branch does.

Size (agent), actual: part done; 0; 0; 0; 150000 (the bytes read are an estimate, not a count).
