# ADR 0868: F-1003 registration: the Studio's packaging and installers carry rcfd-solid-run

Status: **REGISTERED 2026-11-29, written before any code of F-1003 and before any run of its checks.** Before this text
no script, Studio or test code of F-1003 was written, no check was run, and no file of the repository was changed. What
was done: reading (below), searches of the source tree, and a release build of the four engine programs
(`cargo build --release --locked -p rcfd-cli -p rcfd-mcp -p rcfd-runner -p rcfd-workspace`, 1 min 08 s) into the scratch
target (not a check: the packaging needs them). Results go in addenda at the end; nothing above them is changed
afterwards. Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead.

It answers the brief `docs/adr/briefs/f1003-installers-carry-solid-run.md`
([the file](briefs/f1003-installers-carry-solid-run.md)) and follows [docs/process/agent-rules.md](../process/agent-rules.md),
version 6. Branch `f1003-installers-carry-solid-run` from 3baa9d62 (origin/main at the start of this work), scratch
`w49i-work/f1003-installers-carry-solid-run-scratch`. It carries out question 1, option (a), of
[ADR 0840](0840-f990-registration-structural-runs-in-a-project.md) (F-990), as the lead entered it.

## What is asked

F-1003 (deps F-990), the acceptance, read with a script:

> Every limit not stated here is registered in the ADR before the run. The Studio's packaged app and its installers carry rcfd-solid-run beside rcfd and rcfd-runner, found the same way; a packaged Studio runs a solid case file of the repository as a project run and shows the structural layout (an e2e test on the packaged app).

Clauses: **a1** the packaged app (`scripts/package-dir.mjs`, `out/packaged`) carries `rcfd-solid-run` beside `rcfd` and
`rcfd-runner`; **a2** the installers (`scripts/package-installers.mjs`, the workflow) carry it the same way; **a3** it is
found the same way as `rcfd-runner`; **a4** a packaged Studio runs a solid case file of the repository as a project run and
shows the structural layout, by an e2e test on the packaged app. From the brief: **a5** an unpackaged Studio and every
other packaged binary are unchanged; the error text names the missing program.

## What was read

AGENTS.md, the rules (version 6) and the brief, whole; `docs/studio-guardrails.md` whole; ADR 0840 whole;
`apps/studio-web/scripts/package-installers.mjs`, `package-dir.mjs`, `installer-config.mjs` and `installer-config.d.mts`
whole; `tests/unit/installers.spec.ts` whole; `.github/workflows/studio-installers.yml` whole; of `.github/workflows/ci.yml`
the studio-web job (lines 120 to 200); `src/main/engine/locate.ts` whole; `tests/e2e/structural-run-f990.spec.ts` whole;
of `tests/support/studio.ts` `launchStudio` and `packagedBin`; of `tests/support/project.ts` `findMcp`, `copyExample`; of
`tests/support/runner.ts` `endProjectRunner`; of `tests/e2e/project.spec.ts` the bundled-engine test (lines 300 to 330);
of `src/main/project/home.ts` the runner beside `rcfd-mcp` (lines 76, 119, 376 to 411); of `crates/rcfd-runner/src/runner.rs`
`sibling_exe` (103), `program` and `solver_cmd` (731 to 757), the launch record (866 to 872); of `mesh.rs` `SOLID_DRIVER`
(61); of `store.rs` `launch_file` (274); of `client.rs` line 135; `crates/rcfd-workspace/Cargo.toml` and `src/bin/`; of
`docker/linux-test/inside.sh` line 57. Bytes read: about 110 000.

## Findings of the reading (before any code)

1. **Where the engine programs are named.** Three places, three lists:
   - `package-dir.mjs` copies and checks `ENGINE_PARTS` of `src/main/engine/locate.ts` (through `dist/`): `rcfd-mcp`,
     `rcfd`, `rcfd-runner`, with `missingParts` and `buildCommand` for the error text.
   - `package-installers.mjs` has its own list, `engineNames = ['rcfd', 'rcfd-mcp', 'rcfd-runner']` (line 54), its
     default folder is the first candidate holding all of them, and its error texts name the three and
     `cargo build --release -p rcfd-cli -p rcfd-mcp -p rcfd-runner` (line 76). It writes `out/stage` before it looks for
     the engine (lines 67 to 71).
   - `studio-installers.yml` builds `cargo build --release --locked -p rcfd-cli -p rcfd-mcp -p rcfd-runner` (line 51).
   `builderConfig()` of `installer-config.mjs` copies the whole staged `bin/` as `extraResources` (`<resources>/bin`), so
   each installer carries what the stage's `bin/` holds: the stage's list is the installers' file list.
2. **How the programs find one another (a3).** The Studio chooses one engine folder (`locate.ts`: for a packaged Studio
   with no switch or variable, `<resources>/bin`) and takes `rcfd-mcp` and `rcfd` from it; `rcfd-runner` is taken beside
   `rcfd-mcp` (`home.ts` lines 119, 376), and `rcfd-mcp` starts the runner beside itself (`client.rs` line 135,
   `sibling_exe("rcfd-runner")`). The runner launches the solid driver beside itself (`runner.rs` line 737,
   `sibling_exe("rcfd-solid-run")`, ADR 0840 D1), and records the program in the run's `launch.json` `argv[0]`
   (`runner.rs` line 868). So `rcfd-solid-run` in `<resources>/bin` is found the same way `rcfd-runner` is, with no change
   to the Studio or the engine: by its place beside the program that starts it. Nothing in the Studio's `src/` needs a
   change, and `ENGINE_PARTS` (the unpackaged Studio's completeness check and its error texts) stays as it is (a5).
3. **`rcfd-solid-run` is built by `cargo build -p rcfd-workspace`** (its only binary, `src/bin/rcfd-solid-run.rs`).
4. **Outside the files this work owns**, two build lines feed `package-dir.mjs` with no `-p rcfd-workspace`: the
   studio-web job of `ci.yml` (line 154, then `npm run package:dir`, line 183) and `docker/linux-test/inside.sh` (line 57).
   Once the packaging requires `rcfd-solid-run` they fail at the packaging step, naming the file and the cargo command;
   F-990's `structural-run-f990.spec.ts` already needs `rcfd-solid-run` beside `rcfd-mcp` there. The check step of
   `studio-installers.yml` (lines 96 to 104) lists the three programs. These are question Q1.

## Design

### D1. One list of the shipped programs (`scripts/installer-config.mjs`, `.d.mts`)

A new export `ENGINE_BINARIES`, the programs the Studio ships in `<resources>/bin`, in this order, each with the cargo
package that builds it: `rcfd-mcp` (`rcfd-mcp`), `rcfd` (`rcfd-cli`), `rcfd-runner` (`rcfd-runner`), `rcfd-solid-run`
(`rcfd-workspace`). The first three are `ENGINE_PARTS` of `locate.ts`, in its order. Pure helpers beside it:
`engineFile(name, platform)` (`.exe` on win32), `missingEngineBinaries(dir, isFile, platform)` (the entries whose file is
not in `dir`), and `engineBuildCommand(parts)` (`cargo build --release -p <pkg> ...` of those parts, all of them when none
are given). `builderConfig()` is unchanged (its comment names the four programs).

### D2. The packaged app (`scripts/package-dir.mjs`)

Checks and copies `ENGINE_BINARIES` in place of `ENGINE_PARTS`; the folder is still `checkoutRelease` of `locate.ts`
(through `dist/`) or `--engine`. A missing program fails the packaging, before `out/packaged` is touched, with the text it
has now: `engine: <files> not in <folder>. Build with: <engineBuildCommand(missing)>`, so a folder without
`rcfd-solid-run` gives `engine: rcfd-solid-run.exe not in <folder>. Build with: cargo build --release -p rcfd-workspace`.

### D3. The installers (`scripts/package-installers.mjs`) and the workflow's build line

`engineNames` becomes the files of `ENGINE_BINARIES`; the default folder is the first candidate holding all four; the
error texts are built from the list (`engine not found (<four files>): <engineBuildCommand()>, or pass --engine=<folder>
or --no-engine`, and `engine: <file> is missing. Build with: <command of that part>`). The engine is looked for and checked
before `out/stage` is removed or written, so a refusal leaves the stage as it was. Signing, `builderConfig()`, the version
and the output are unchanged. The workflow's build line becomes
`cargo build --release --locked -p rcfd-cli -p rcfd-mcp -p rcfd-runner -p rcfd-workspace`.

### D4. Nothing else

No file under `apps/studio-web/src/`, no Rust crate, no existing test changes. The header comments of the two scripts
name the four programs.

## Checks (rule 14)

New tests: `apps/studio-web/tests/unit/installers-solid-run-f1003.spec.ts` (U1 to U4) and
`apps/studio-web/tests/e2e/packaged-solid-run-f1003.spec.ts` (P0, P1). "The checkout's engine" is
`checkoutRelease(process.env, appRoot)`, here the scratch target's `release` folder (`CARGO_TARGET_DIR`). "The f1003
project" is a copy of `example-projects/quick-start` with `cases/cantilever-hex8.toml`, a byte copy of
`crates/rcfd-api/tests/solid_cases/cantilever_hex8.toml`, as ADR 0840's f990 project.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| U1 | a1, a2, a5 | unit: `ENGINE_BINARIES` | names exactly `rcfd-mcp, rcfd, rcfd-runner, rcfd-solid-run` with packages `rcfd-mcp, rcfd-cli, rcfd-runner, rcfd-workspace`; its first three equal `ENGINE_PARTS` (name and package, in order); `ENGINE_PARTS` is exactly those three; `engineFile` gives `.exe` on win32 only; with the first three present `missingEngineBinaries` names `rcfd-solid-run` alone and `engineBuildCommand` of it is `cargo build --release -p rcfd-workspace` | the acceptance; D1; finding 2 | as stated | exact | code verification |
| U2 | a1, a5 | unit: `node scripts/package-dir.mjs --engine=<an empty folder>` | exit 1; standard error names the four files in the list's order and `cargo build --release -p rcfd-mcp -p rcfd-cli -p rcfd-runner -p rcfd-workspace`; `out/packaged.json` byte-identical before and after (or absent both times) | D2 | as stated | exact | code verification |
| U3 | a2, a5 | unit: `node scripts/package-installers.mjs --engine=<an empty folder>` | exit 1; standard error names the four files and `-p rcfd-workspace`; `out/stage` not created and not changed (its listing and modification times the same before and after, or absent both times) | D3 | as stated | exact | code verification |
| U4 | a2 | unit: `.github/workflows/studio-installers.yml` | its one `cargo build` line has `-p <package>` for each package of `ENGINE_BINARIES` and `--release --locked`; the installers step passes `--engine="$GITHUB_WORKSPACE/target/release"` | D3 | as stated | exact | code verification |
| P0 | a1, a5 | e2e: `out/packaged` as `npm test` packages it | `packagedBin()` holds exactly the four files of `ENGINE_BINARIES` for this platform, nothing else; each byte-identical (SHA-256) to the checkout's engine's file | the acceptance; D2 | as stated | exact | code verification |
| P1 | a3, a4 | e2e: the packaged Studio, started with no `RCFD_STUDIO_*` engine variable and its own `--user-data-dir`, opens the f1003 project; its engine is `{configured: true, path: <packagedBin>/rcfd-mcp, from: 'bundled'}`; the test as MCP client with `<packagedBin>/rcfd-mcp` calls `start_run {case: cases/cantilever-hex8.toml}`, `wait_run`, then `show_view {version 1, run}` | the run finishes within 60 s of `start_run`; its `launch.json` `argv[0]` is `<packagedBin>/rcfd-solid-run` (the packaged driver, found beside the packaged runner); `output/cantilever_hex8.json` present; `show_view` gives category `structural`, `studios` 1; within 1.6 s of the tool's result the canvas shows ADR 0840's six panels in order (case, field `u_magnitude`, field `von_mises`, monitor `displacement_max_magnitude`, monitor `von_mises_max`, table) and a title starting `Structural: `; then each panel holds its view, each monitor `data-last-value` equal to `String` of the report's value | 60 s: ADR 0840 S1; 1.6 s: ADR 0840 E1 (ADR 0188 C3-St, 4 feed periods of 400 ms) | run 0.6 s, shown 0.6 s (ADR 0840 addendum 1: 572 ms and 609 ms) | 2.6 (1.6 / 0.61) | code verification |
| L1 | a5 | `git diff --stat 3baa9d62..HEAD` | no file under `apps/studio-web/src/`, `crates/`, no existing test file, no golden, `docs/roadmap.json` or ledger changed; only the files the brief lets this work own | brief; rules 2, 3, 9 | as stated | exact | unchanged default output |
| L2 | a5 | `npm run typecheck`; the unit project (`npm run test:unit`, `installers.spec.ts` and `engine-locate.spec.ts` unedited among them); the named e2e specs `packaged-solid-run-f1003.spec.ts`, `structural-run-f990.spec.ts`, `project.spec.ts`; then the whole `npm test` once, against the scratch target's engine | typecheck clean; every test passes and the new specs skip nothing; in the whole run any failure outside the four places the lead named as known flakes (KK3, F-1004; `run-control.spec.ts:268`, F-991; `commands.spec.ts:156`; `a11y.spec.ts:427`) is a miss, and those four are reported with their messages | rule 7; G13; the lead's note | pass | exact | unchanged default output |
| L3 | - | `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check` of `docs/roadmap/proposals/0868-F-1003.json`; `python scripts/process_report.py --check`; every committed `*.mutation.patch` applies (`git apply --check`) | pass; pass; clean, except a generated file only not current; all apply | rule 7; rule 9; rule 16 | pass | exact | code verification |

No installer is built here (finding 1: what an installer carries is the stage's `bin/`, which U3 and U1 cover; an
electron-builder run of NSIS and of the Linux targets is the workflow's, question Q2). No Rust is changed, so no `cargo fmt`,
`clippy` or `baseline_hashes` run is owed (rule 7); the engine binaries are those of 3baa9d62. The CPU load is recorded
beside each timed run.

### Negative controls and mutations (rule 16)

Controls: U2 and U3 (the packaging refuses a folder without the engine, naming `rcfd-solid-run` and its package); U1's
case of three programs present (`rcfd-solid-run` alone missing). Mutations, on a scratch copy of the final commit
(`git archive` of `apps/studio-web`, `example-projects` and `crates/rcfd-api/tests/solid_cases`, with the worktree's
`node_modules` linked), each built (`npm run build`), packaged (`npm run package:dir`) where it touches the packaging, and
run against the registered spec, then thrown away:

| Id | Mutation | Must fail |
|---|---|---|
| M1 | `ENGINE_BINARIES` without `rcfd-solid-run` (the binary left out of the list) | U1 (and U2) |
| M2 | `package-dir.mjs` copies every entry of the list but `rcfd-solid-run` (the binary left out of the package) | P1 (the solid run does not finish); P0 as well |
| M3 | `package-dir.mjs` copies `rcfd-solid-run` to `<resources>` instead of `<resources>/bin` (the lookup beside the runner no longer finds it) | P1; P0 as well |
| M4 | the workflow's build line without `-p rcfd-workspace` | U4 |

M1 is committed as `apps/studio-web/tests/unit/installers-solid-run-f1003.spec.mutation.patch`, first line
`# expect-fail: cd apps/studio-web && npx playwright test tests/unit/installers-solid-run-f1003.spec.ts --project=unit`.
U2 and U3 give an empty folder, so under any mutation of the list neither script gets past its check (no packaging or
installer build is started by the patch's test).

## Size

Size (agent): done; 0; 2; 2; 110000

(Expected done; no further registration; two heavy runs, the whole `npm test` and the mutations' builds and e2e runs; two
questions, Q1 and Q2.)

## Decision rule

**done** for F-1003 if U1 to U4, P0, P1 and L1 to L3 hold (L2's four known flakes reported, not deciding) and M1 to M4
are each caught: the packaged app and the installers' file lists carry `rcfd-solid-run`, the packaged e2e test runs the
solid case and shows the structural layout within its limits, nothing else changes. **partial** otherwise, naming the
check that missed or did not run (a skipped P0 or P1 is not run). A missed limit is held as a `*_known_miss` record with
its number (rule 2).

## Not covered

- An installer built here (NSIS or Linux) and an installed Studio running a solid case: the workflow builds the
  installers and `check-nsis-upgrade.ps1` checks an installed one (Q2).
- Signing (unchanged: off until the maintainer's certificate) and macOS (not built).
- The build lines outside this work's files (Q1).

## Open questions for the maintainer

- **Q1. The build lines that feed the packaging, outside this work's files.** After this change `npm run package:dir`
  needs `rcfd-solid-run`, which the studio-web job of `ci.yml` (line 154) and `docker/linux-test/inside.sh` (line 57) do
  not build, and the installers workflow's check step (lines 96 to 104) lists three programs. (a) The lead adds
  `-p rcfd-workspace` to those two build lines and `rcfd-solid-run` to the check step at the merge (F-990's spec needs the
  binary there already); (b) `package-dir.mjs` treats `rcfd-solid-run` as optional and warns, so the packaged app may lack
  it without a failure. Recommendation: (a). Not taken here (files outside the brief's list, rule 6).
- **Q2. Installers built and installed with the solid driver.** (a) The next run of the installers workflow (on a tag or
  by hand) is the check: its Windows job installs the build and `check-installed.mjs` uses the shipped engine; a solid
  run of an installed Studio is a follow-up check if wanted; (b) build the NSIS installer on this machine in a later item.
  Recommendation: (a), since the installers carry exactly the stage's `bin/`, which this work checks.

## Amendment 1 (2026-11-29): the f447_bench example in the engine of the later runs

Written after the registered run of the unit project (L2) and before the named e2e specs and the whole `npm test`;
nothing above is changed. That run had one failure outside this work: `data-routes.spec.ts:94` ("P12, tiny raw"), at
line 103, `lengthUnit` null where `'m'` is expected. Diagnosis: the scratch target held the four engine programs and no
`f447_bench` example, so `findBench` (`tests/support/f447.ts`) took the first one above the worktree,
`E:/projects/cfd/rcfd/target/release/examples/f447_bench.exe` of 2026-11-16, built before ADR 0738 P5 (2026-11-17) gave
`data.open` its length unit. The set-up is corrected, as the studio-web job of `ci.yml` has it (line 155): before the
named e2e specs and the whole `npm test`, `cargo build --release --locked -p rcfd-api --example f447_bench` into the
scratch target, so `$CARGO_TARGET_DIR/release/examples` is found first. The unit run stays recorded as it came out (one
failure, diagnosed, outside this work's files); it is not made again. No row, limit, source or the decision rule changes;
L2 is decided by the runs below and the unit run's failure is reported with its cause.

## Addendum 1: results (2026-11-29)

Written after the runs; nothing above is changed. Engine: the four programs of 3baa9d62 and (amendment 1) the
`f447_bench` example, release, in the scratch target (`CARGO_TARGET_DIR`, 8 build jobs). Commits: 57196d7c (this
registration), 1beaae2d (scripts and the workflow's build line), d7b764ea (the two new specs), 9e1098c9 (the mutation patch,
`installers-solid-run-f1003.spec.mutation.patch`), 59870659 (amendment 1), then this addendum and the
proposal. Each registered run was made once. Deviation: before the code commit the test sources were compiled with
`npx tsc --noEmit -p tsconfig.test.json` (not a check). CPU load (Windows `LoadPercentage`): 48 % at the typecheck, 34 %
at the unit run, 57 % at the named e2e specs, 12 % at the start and 100 % at the end of `npm test`.

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| U1 | the four names and packages; the first three equal `ENGINE_PARTS`; `ENGINE_PARTS` the three; `.exe` on win32 only; three present gives `rcfd-solid-run` alone and `cargo build --release -p rcfd-workspace` | as registered (passed in the unit run and in `npm test`) | yes |
| U2 | exit 1, the four files and the four-package command, `out/packaged.json` unchanged | exit 1, `engine: rcfd-mcp.exe, rcfd.exe, rcfd-runner.exe, rcfd-solid-run.exe not in <folder>. Build with: cargo build --release -p rcfd-mcp -p rcfd-cli -p rcfd-runner -p rcfd-workspace`, the marker unchanged | yes |
| U3 | exit 1, the four files and `-p rcfd-workspace`, `out/stage` untouched | exit 1, the same text, `out/stage` absent before and after | yes |
| U4 | one `cargo build` line with the four packages, `--release --locked`; `--engine="$GITHUB_WORKSPACE/target/release"` | as registered | yes |
| P0 | exactly the four files in `<resources>/bin`, each byte-identical to the checkout engine's | `rcfd-mcp.exe, rcfd-runner.exe, rcfd-solid-run.exe, rcfd.exe`, the four SHA-256 equal | yes |
| P1 | finished within 60 s; `launch.json` `argv[0]` the packaged `rcfd-solid-run`; structural, `studios` 1; six panels within 1.6 s; each panel drawn, the monitors the report's values | named run: `r-20261129T170358-fcd4` finished 486 ms after `start_run`, launched `out\packaged\resources\bin\rcfd-solid-run.exe`, structural (rule "a solid case file (docs/solid-case-file.md)"), studios 1, the six panels shown **631 ms** after the tool's result, every panel drawn at 837 ms, monitors `0.0015527103817975585` and `11577681.623922525`; in `npm test`: finished 1067 ms, the same driver, shown 712 ms, drawn 826 ms | yes |
| L1 | only the owned files | `git diff --stat 3baa9d62..HEAD`: the two scripts, `installer-config.mjs` and `.d.mts`, line 51 of `studio-installers.yml`, the two new specs and the patch, this ADR, the proposal; nothing under `src/` or `crates/`, no existing test, golden, roadmap or ledger | yes |
| L2 | typecheck clean; every test passes, the new specs skip nothing; the whole run passes but the four known places | typecheck clean. Unit run (`npm run test:unit`): 566 passed, **1 failed**, `data-routes.spec.ts:94` (P12, tiny raw: `lengthUnit` null, not `'m'`), diagnosed in amendment 1 as a stale `f447_bench` of 2026-11-16 found above the worktree, not this work's code. Named e2e specs (`packaged-solid-run-f1003`, `structural-run-f990`, `project`): 14 passed. Whole `npm test` (after amendment 1): **936 passed, 13 skipped, 0 failed**, 14.7 min; the 13 skips are existing specs' own conditions (canvas-f979 E0 to E3, canvas-f986 and -a1 E5, E6 to E9, E10, provenance-f828 SC KT KQ, reason-f273 A4 A5, workspace Follow live); none of the four known flakes failed; `data-routes.spec.ts:94` passed | unit run: missed (one failure outside this work, cause diagnosed); the rest: yes |
| L3 | `docs_site`, the proposal check, the process report; every patch applies | the patches: 118 of 118 apply (`git apply --check`) before this addendum; the other three in the report | see the report |

### Mutations

Run on a scratch copy (`git archive` of HEAD, the worktree's `node_modules` linked by a junction). With the junction,
`package-dir.mjs` needs `node --preserve-symlinks` (Node otherwise resolves `electron` to the real path and the renamed
executable's path is wrong); that is a switch of the scratch run, not of the script. A first attempt from PowerShell
applied no mutation (its `$m` and `$M` are one variable) and ran the unmutated copy: U1 to U4 passed, a baseline.

| Id | Caught by |
|---|---|
| M1 (`rcfd-solid-run` out of `ENGINE_BINARIES`; committed) | U1, and U2 and U3 (their texts name three files) |
| M2 (not copied into the package) | P0 (the listing, 3 files); P1 run alone with `--grep P1:`: the run **failed** 118 ms after `start_run` (no `launch.json`) |
| M3 (copied to `<resources>`, not beside the runner) | P0; P1 alone: the run **failed** 134 ms after `start_run` |
| M4 (the build line without `-p rcfd-workspace`) | U4 |

In the serial spec P0's failure stops P1, so P1 was run alone on each of M2 and M3's packages to show that it catches
them as registered.

Not run: no installer was built (as registered, Q2). Actual size: done; 1 further registration (amendment 1); 2 heavy runs
(`npm test`, the mutations); 2 questions; about 120 000 bytes read.

Decision by the registered rule: **partial**. U1 to U4, P0, P1, L1 and L3's patch check held, and M1 to M4 were each
caught, but L2's registered unit run missed: one failure (`data-routes.spec.ts:94`), whose cause is a stale engine
example outside this work and which passed in the whole `npm test` after amendment 1. Rule 8 asks for partial when a
check missed, so partial is proposed. The lead may hold the item done if the miss, diagnosed as the set-up's and not the
code's, is accepted.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 0868, 2026-11-29, partial: the packaging and the installers ship rcfd-solid-run beside rcfd-mcp, rcfd and rcfd-runner from one list (ENGINE_BINARIES), the workflow builds rcfd-workspace, and the packaged Studio with its own engine ran the cantilever_hex8 solid case as a project run with the packaged driver and showed the structural layout 631 ms after show_view (limit 1.6 s); 4 of 4 mutations caught; one registered unit run missed at data-routes.spec.ts:94 from a stale f447_bench outside the work (whole npm test: 936 passed, 0 failed).

> Gap: the registered unit run of ADR 0868 missed at data-routes.spec.ts:94 (a stale f447_bench above the worktree, amendment 1), although the whole npm test passed; ci.yml's studio-web build line and docker/linux-test/inside.sh need -p rcfd-workspace and the installers workflow's check step rcfd-solid-run (ADR 0868 Q1); no installer was built with the driver (Q2).

The same entries for F-1003 are `docs/roadmap/proposals/0868-F-1003.json`.

## Answers of the maintainer (2026-11-29), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

1. Q1: option (a). The lead added, at the merge, `-p rcfd-workspace` to the studio-web engine build of `ci.yml` and to
   `docker/linux-test/inside.sh`, and `rcfd-solid-run` to the installers workflow's check step (both platforms).
2. Q2: option (a). The next installers workflow run is the installer check.

F-1003 is written done, not the proposed partial, as F-979 was: the registered unit run's one miss was its set-up (a stale
example outside the scratch target), and the same test passed in the whole `npm test` runs of the agent and of the push.
Merged at 1a80b62c and pushed at 3a9972a6.

## Addendum: the installers workflow's run (2026-12-22)

Written by the lead. Question 2 (a) named the next run of the installers workflow as the check of built installers, and none was on record until now. Run
51066997203 (`studio-installers.yml`, dispatched on a temporary branch at d1659c0e4 whose only change was that the upload step was left out, so that no
unsigned installer was offered for download) passed on windows-latest and ubuntu-24.04. The check step found `rcfd-solid-run` in the .deb and
`rcfd-solid-run.exe` in the unpacked folder the NSIS installer is made from. On Windows the installer was installed silently, installed again over itself,
started, seen to use its shipped engine and uninstalled. Not covered: the AppImage's contents were not listed, and no solid case was run from the installed
Studio.
