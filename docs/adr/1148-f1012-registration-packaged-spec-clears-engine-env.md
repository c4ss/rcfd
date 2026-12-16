# ADR 1148: F-1012 registration: packaged-solid-run-f1003 starts its packaged Studio without the caller's engine variables

Status: **REGISTERED 2026-12-16, written before any code of F-1012 and before any run of its checks.** Before this text
nothing of F-1012 was written or run; what was done is the reading below and a release build of the engine into this
work's scratch target (`cargo build --release -p rcfd-mcp -p rcfd-cli -p rcfd-runner -p rcfd-workspace`, then
`-p rcfd-api --example f447_bench`, as the Studio's README asks before `npm test`; not a check). Results go in addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1012-packaged-spec-clears-engine-env.md` ([the brief](briefs/f1012-packaged-spec-clears-engine-env.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1012-packaged-spec-clears-engine-env`, base `0f060bf39564766c0ab196215671c1075fe3beb2` (the brief's commit). Scratch
folder `E:/projects/cfd/w49i-work/f1012-packaged-spec-clears-engine-env-scratch`, its `target` folder the cargo target of
this work alone. Parents: [ADR 0871](0871-f1004-registration-kk3-escape-with-the-focus-lost.md) (question 2, option (a),
which entered F-1012) and [ADR 0868](0868-f1003-registration-installers-carry-solid-run.md) (F-1003, the spec).

Size (agent): done; 0; 2; 0; 60000

## The item

The acceptance of F-1012 (deps F-1003), read from `docs/roadmap.json` with a script (the item's record only):

> Every limit not stated here is registered in the ADR before the run. The e2e spec packaged-solid-run-f1003 clears RCFD_BIN, RCFD_MCP_BIN and RCFD_RUNNER_BIN for the packaged Studio it starts, so that it uses the packaged engine whatever the caller's environment; it passes in a whole npm test run with RCFD_BIN set to another engine and with it unset; every other spec and every default unchanged.

Clauses: **a1** the spec clears `RCFD_BIN`, `RCFD_MCP_BIN` and `RCFD_RUNNER_BIN` for the packaged Studio it starts, so
that it uses the packaged engine whatever the caller's environment; **a2** it passes in a whole `npm test` run with
`RCFD_BIN` set to another engine; **a3** it passes in a whole `npm test` run with it unset; **a4** every other spec
unchanged; **a5** every default unchanged.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. The roadmap record of F-1012 (by a
script). ADR 0871 lines 95 to 110, 260 to 410 (amendment 3, addendum 2, question 2 and its answer); ADR 0868 lines 1 to
30. `apps/studio-web/tests/e2e/packaged-solid-run-f1003.spec.ts` whole; `apps/studio-web/tests/support/studio.ts` whole
(`launchStudio` copies `process.env` without the `RCFD_STUDIO_*` variables into the Studio's environment);
`apps/studio-web/src/main/engine/locate.ts` lines 1 to 120 (the Studio itself reads `RCFD_STUDIO_MCP` and
`RCFD_STUDIO_RCFD`, never the three variables); `apps/studio-web/scripts/installer-config.mjs` lines 55 to 76;
`apps/studio-web/package.json` scripts; `apps/studio-web/README.md` lines 20 to 90; `apps/studio-web/playwright.config.ts`
projects; `crates/rcfd-runner/src/runner.rs` lines 85 to 105 (`Config::solver`: `RCFD_BIN`, else `rcfd` beside the
runner) and the use of `SOLID_DRIVER` at line 737 (`rcfd-solid-run` beside the runner); `crates/rcfd-runner/src/mesh.rs`
lines 75 to 85; `crates/rcfd-runner/src/client.rs` line 130 and `crates/rcfd-workspace/src/runs.rs` line 49 (the runner
program: `RCFD_RUNNER_BIN`, else beside the current program); `scripts/push_main.py` lines 36 to 60 and 690 to 725 (a
mutation's command runs through the shell, `shell=True`).

## Sources

No algorithm and no reference value: the change is a test's set-up. The cause is in ADR 0871 (addendum 1 row R10', 5
of 5 whole runs failed P1 with the three variables set to the scratch engine; addendum 2, 5 of 5 passed with them unset).
No vendor document was read.

## Design

Why the spec failed: P1 checks that the run was launched with the packaged `rcfd-solid-run`, which the runner finds beside
itself (ADR 0840 D1). The runner program is `RCFD_RUNNER_BIN` when set (`rcfd-workspace` and `rcfd-runner` clients), and
both processes that may start the project's runner inherit the test worker's environment: the packaged Studio (through
`launchStudio`, which keeps every variable but `RCFD_STUDIO_*`) with its project server, and the spec's own stand-in MCP
client (`spawn` with the default environment), which is the packaged `rcfd-mcp`. With the variables pointing at another
engine, the runner and hence `rcfd-solid-run` come from that engine.

The change (spec only, nothing else): in `beforeAll`, before anything is started, the spec saves the values of
`RCFD_BIN`, `RCFD_MCP_BIN` and `RCFD_RUNNER_BIN` in its worker's `process.env` and deletes them; in `afterAll`, after
everything it started is ended, it puts the saved values back (only those that were set), so that a later spec in the same
Playwright worker sees the environment it would have seen. Deleting is needed: `launchStudio`'s `serviceEnv` can only add
or replace a variable, and an empty value is not unset (`var_os` gives an empty path). Clearing in the worker's
environment covers both processes named above, which is what "uses the packaged engine whatever the caller's
environment" needs; P0 reads only `CARGO_TARGET_DIR` and is unaffected. No helper, no other spec and no Studio source is
changed (the brief's owned files).

## Checks

The registered run is local (the brief: a full gate on GitHub is registered as not needed for this work, because the
hosted runners are saturated, some twenty full gates queued that day; nothing is pushed). No Rust source changes, so
`baseline_hashes` is not run (the brief). Two whole `npm test` runs in the worktree's `apps/studio-web`, release engine of
this work's scratch target (`CARGO_TARGET_DIR` set to it, `RCFD_F447_BENCH` to its `release/examples/f447_bench.exe`),
`npm ci` beforehand, one after the other, each made once:

- **W1**: `RCFD_BIN`, `RCFD_MCP_BIN`, `RCFD_RUNNER_BIN` set to `rcfd.exe`, `rcfd-mcp.exe`, `rcfd-runner.exe` of
  `$CARGO_TARGET_DIR/release`, the checkout's engine, which is another engine than the packaged one in
  `out/packaged/resources/bin` (the set-up of ADR 0871's R7 and every Studio agent's set-up, under which P1 failed 5 of 5).
- **W2**: the three variables unset.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | a1: in W1, P1 of `packaged-solid-run-f1003.spec.ts` passes its existing assertions that the Studio's engine is `bundled` from `out/packaged`'s `rcfd-mcp` and that `launch.json`'s `argv[0]` is the packaged `rcfd-solid-run`; and the spec's diff (base..head) deletes the three variables before the first launch | P1 passed; the three names deleted in `beforeAll` | F-1012's acceptance (a1) | passes | pass/fail | code verification |
| A2 | a2: W1, `packaged-solid-run-f1003.spec.ts` P0 and P1 | both passed | F-1012's acceptance (a2) | passes | pass/fail | code verification |
| A3 | a3: W2, P0 and P1 | both passed | F-1012's acceptance (a3) | passes | pass/fail | code verification |
| A4 | a4: `git diff --name-only <base>..<head> -- apps/studio-web` | exactly `tests/e2e/packaged-solid-run-f1003.spec.ts` and the new `tests/e2e/packaged-solid-run-f1003.spec.mutation.patch` | F-1012's acceptance (a4) and the brief's owned files | as the limit | pass/fail | unchanged default output |
| A4b | a4: every other failed test of W1 and W2, by name | none outside the known flakes `a11y.spec.ts:427`, `commands.spec.ts:156`, `run-control.spec.ts:268`; a failure outside them is this work's miss until shown otherwise with evidence | ADR 0871 row R10 (the known flakes) and F-1012's acceptance (a4) | none | pass/fail | unchanged default output |
| A5 | a5: `git diff --name-only <base>..<head>` | only the spec, its mutation patch, this ADR and `docs/roadmap/proposals/1148-F-1012.json`; no Rust, no Studio source, no golden, no hash table, no existing test but the spec | F-1012's acceptance (a5), rule 3 | as the limit | pass/fail | unchanged default output |
| T1 | `npm run typecheck` (part of `npm run build` in each whole run) | exit 0 | rule 7 | exit 0 | pass/fail | code verification |
| P1 | `python scripts/roadmap_proposals.py check --start 1199`; `python scripts/process_report.py --check`; `cargo test -p rcfd-cli --release --test docs_site` (this ADR is under `docs/`) | exit 0, except a generated file that is only not current | rule 7, rule 9 | exit 0 | pass/fail | code verification |

No fmt or clippy: no crate is touched.

## Negative controls and mutations

Each run on the spec alone (`npx playwright test tests/e2e/packaged-solid-run-f1003.spec.ts --project=electron`) after
the whole run W1 has built and packaged the head, under W1's variables, the mutant applied to a scratch copy of the spec
and removed after:

- **M1** (committed, `apps/studio-web/tests/e2e/packaged-solid-run-f1003.spec.mutation.patch`): the clearing removed (the
  base's spec). Expected: caught by P1. This is also the negative control: the base's spec under W1's set-up fails.
- **M2**: only `RCFD_RUNNER_BIN` left set (the other two deleted). Expected: caught by P1 (the runner, and so
  `rcfd-solid-run`, comes from the other engine).
- **M3**: only `RCFD_BIN` and `RCFD_MCP_BIN` left set. Expected: not caught; the spec's assertions observe the runner's
  program only. Recorded as it comes; a miss here is not a miss of a limit.
- **M4**: the values not put back in `afterAll`. Expected: not caught by this spec; recorded as not caught (no test reads
  a later spec's environment).

M1's `# expect-fail:` command builds, packages and runs the spec under the three variables set to the checkout's engine
through a `node -e` line (so that it works in `cmd` and in `sh`), as push_main runs it.

## Decision rule

Done if A1 to A5, T1 and P1 hold in the registered runs with no amendment, the defaults are unchanged (A4, A5) and M1 and
M2 are caught; partial otherwise. F-1012 is then done as a whole: its acceptance is these clauses.

## Not covered

A gate run on GitHub (registered as not needed by the brief). The Linux or macOS `npm test` (Windows only here). Engine
variables other than the three the acceptance names (`RCFD_STUDIO_*` are already dropped by `launchStudio`).

## Addendum 1: results (2026-12-16)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Code commit a75289ec5 (the spec and its mutation patch); both whole runs
on that head, each made once, in the order registered, with no amendment. Logs in the scratch folder: `w1.log`,
`w2.log`, `M1.log` to `M4.log`, `patchcheck.log`; scripts `run.sh`, `mut.py`, `patchcheck.py`.

| Row | Limit | Measured | Met |
|---|---|---|---|
| A1 | P1 passed under W1; the three names deleted in `beforeAll` | P1 passed under W1 (engine `bundled`, `argv[0]` the packaged `rcfd-solid-run`); the diff deletes the three in `beforeAll` before `scratch`, the first step | yes |
| A2 | W1: P0 and P1 passed | both passed (W1: exit 0, 978 passed, 21 skipped, 0 failed, 20.0 min) | yes |
| A3 | W2: P0 and P1 passed | both passed (W2: exit 0, 978 passed, 21 skipped, 0 failed, 18.2 min) | yes |
| A4 | `apps/studio-web` diff base..head: the spec and its patch only | exactly those two files | yes |
| A4b | no failure outside the known flakes | 0 failed in W1 and W2 | yes |
| A5 | diff base..head: spec, patch, this ADR, the proposal only | exactly those four files | yes |
| T1 | typecheck exit 0 | exit 0 (in `npm run build` of W1 and W2) | yes |
| P1 | proposals check, process report, `docs_site` exit 0 | see below | see below |

Mutations, each on the spec alone under W1's variables (out/packaged of the head):

| Mutation | Expected | Result |
|---|---|---|
| M1, the `delete` removed (committed patch) | caught | caught by P1: `argv[0]` was the checkout's `rcfd-solid-run.exe` |
| M2, only `RCFD_RUNNER_BIN` left set | caught | caught by P1, the same way |
| M3, only `RCFD_BIN` and `RCFD_MCP_BIN` left set | not caught | not caught (2 passed) |
| M4, values not put back | not caught | not caught (2 passed) |

The committed patch's own `# expect-fail:` command, run through `cmd` as `scripts/push_main.py` runs it, with the three
variables unset in the caller (it sets them itself) and the patch applied by `git apply`: exit 1, P1 failed as in M1; the
patch was removed after.

Deviations: M1 removes only the `delete` line, not the whole loop as "the base's spec" in the registration might be read:
removing the loop leaves `ENGINE_VARS` unused, which `noUnusedLocals` of `tsconfig.test.json` would refuse in
`npm run build` before any test ran. The effect on the environment is the base's.

Not run: a gate on GitHub (registered as not needed); Linux and macOS.

Size (actual): done; 0; 2; 0; 90000

Decision by the registered rule: **done**. Every row held in the registered runs with no amendment, the defaults are
unchanged (A4, A5: no Rust, no Studio source, no golden, no other test), and M1 and M2 were caught.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1148, 2026-12-16, done: packaged-solid-run-f1003 deletes RCFD_BIN, RCFD_MCP_BIN and RCFD_RUNNER_BIN from its worker's environment before it starts the packaged Studio and its stand-in MCP client, and puts them back after; P0 and P1 passed in a whole npm test with the three variables naming the checkout's engine (978 passed, 21 skipped, 0 failed) and in one with them unset (978, 21, 0); no other file of apps/studio-web changed; the base's spec failed under the same variables (committed mutation, caught by P1), as did clearing all but RCFD_RUNNER_BIN.

## Addendum 2: row P1 (2026-12-16)

Written by Claude Opus 5.5 (`claude-opus-5-5`) after addendum 1's commit cedffa7a2. Row P1: `python scripts/roadmap_proposals.py
check --start 1199 docs/roadmap/proposals/1148-F-1012.json` exit 0 ("F-1012: todo -> done"); `cargo test -p rcfd-cli
--release --test docs_site` 2 passed, 0 failed; `python scripts/process_report.py --check` names one failure, the
generated `docs/adr/index.md` not current, which rule 7 leaves to the lead. Met. The decision of addendum 1 stands: done.
