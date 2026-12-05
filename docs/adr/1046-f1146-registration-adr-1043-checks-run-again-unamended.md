# ADR 1046: F-1146 registration: ADR 1043's checks run again, unamended

Status: **REGISTERED 2026-12-05, written before any run of its checks.** No code, spec or docs file is changed by this
work; the code is that of def97d21. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead, on the lead's word of 2026-12-05 under
rule 13 (a follow-up of F-1146 with no acceptance clause of its own, registered under that item). It answers the brief
`docs/adr/briefs/f1146-picture-panel-follows-run.md` ([the brief](briefs/f1146-picture-panel-follows-run.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1146-picture-panel-follows-run`,
at def97d21 (`def97d21dbfbb84d6371a0e87dbd6a9012f7843e`), the base of every comparison below. Scratch folder
`E:/projects/cfd/w49i-work/f1146-picture-panel-follows-run-scratch`.

## Why

[ADR 1043](1043-f1146-registration-a-picture-panel-of-a-run-follows-its-new-snapshots.md) decided **partial**: every
clause of F-1146 held, but only in a run after two set-up amendments (amendment 1: the package lacked `rcfd-solid-run`;
amendment 2: `show_view` refuses an iso-surface on the 2D cavity, so the live test draws a slice), and L5's
`package:dir` missed in the registered run. This registration runs ADR 1043's checks as amended, with every set-up step
registered, once each, with no amendment.

## What was read

ADR 1043 in full (with its amendments and addenda), AGENTS.md, the rules (version 6) and the brief, earlier in this
conversation; the spec `apps/studio-web/tests/e2e/canvas-f1146.spec.ts` as it stands at def97d21 (its iso test a
`test.skip` record, its slice test "E1 to E6 (amendment 2, the slice): ..."), its committed mutation patch, and
`scripts/installer-config.mjs` `ENGINE_BINARIES` (the four programs the package takes). Bytes read for this
registration beyond ADR 1043's: about 20 000.

## The item

The acceptance of F-1146, unchanged:

> Every limit not stated here is registered in the ADR before the run. A picture panel naming a run and no snapshot shows the picture derived from that run's latest snapshot while it is live, the engine deriving the picture again for each new snapshot, within ADR 0188's poll limit, shown by an e2e test that drives the open Studio from the rcfd-mcp binary; a picture panel naming a snapshot keeps it; every default unchanged.

Clauses a1 to a5 as ADR 1043 names them. The design is ADR 1043 D1 to D3, unchanged; the limit is ADR 1043 D2 (1.6 s,
4 periods of `FEED_POLL_MS`, ADR 0188 C3-St).

## Set-up (each step once, in this order, every shell with `CARGO_TARGET_DIR` the scratch target and `CARGO_BUILD_JOBS=8`)

S1 `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp -p rcfd-workspace`; S2 in `apps/studio-web`
`npm run build`; S3 `npm run package:dir`; then the e2e runs. These are L5's first three steps. The live run L, the view
G and the sampling are those of the spec at def97d21: `start_run {case: cases/cavity-re100.toml, max_steps: 2400, set:
[mesh.nx=64, mesh.ny=64, output.store_interval=200, solver.tolerance_u=1e-12, solver.tolerance_p=1e-12]}` (it ends at
the case's `max_iterations` 2000 with 10 snapshots, as in ADR 1043's run); G of three picture panels, each the slice of p
at y = 0.5 m: 0 L with no snapshot, 1 L at snapshot 0, 2 FIXED `r-20261028T152641-f8c2` with no snapshot.

## Checks (rule 14)

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| E1 | a1, a5 | e2e: `show_view` of G from the `rcfd-mcp` client | the canvas root has G's id and 3 panels within 1.6 s of the tool's result; panel 0's first picture recorded | ADR 0805 D5 (4 periods of `FEED_POLL_MS`, ADR 0188 C3-St) | 0.5 s | 3.2 | code verification |
| E2 | a1, a2, a5 | e2e: every snapshot k of L's store that the test first saw after panel 0's first picture | panel 0 shows the picture of k or of a later snapshot within 1.6 s of the test first seeing k | F-1146 acceptance (ADR 0188's poll limit); ADR 1043 D2 | 0.4 s | 4 | code verification |
| E3 | a1, a2 | e2e: panel 0's samples | the pictures of at least 2 distinct snapshots above panel 0's first and below L's last drawn before the client reads L's end; every distinct picture drawn has the step and triangles of `derive_picture {run L, kind slice, field p, axis y, at 0.5, snapshot k}`, whose index is its `data-snapshot` | F-1146 acceptance; G3 | 8 snapshots | 4 | code verification |
| E4 | a1 | e2e: from the client's reading of L's end | panel 0 shows the picture of L's last snapshot within 1.6 s, its step and triangles those of the engine's picture of the last snapshot | ADR 0188 C3-St, as ADR 1031 E4 | 0.15 s | 10 | code verification |
| E5 | a3 | e2e: panel 1's samples to 1.6 s after E4 | every drawn sample at snapshot 0 with the step of the engine's picture of snapshot 0, every `data-slice` its triangles; at least 1 sample with its picture while panel 0's was past snapshot 0 | F-1146 acceptance ("a picture panel naming a snapshot keeps it") | as stated | exact | code verification |
| E6 | a4 | e2e: panel 2's samples (FIXED) and the elements of panels 0 to 2 | every drawn sample at FIXED's last snapshot with the engine's step and triangles, at least 1 with its picture; no drawn panel with a `.cv-follow` element or without `section.fv` as its direct child | F-1146 acceptance ("every default unchanged"); ADR 1043 finding 4 | as stated | exact | unchanged default output |
| L1 | a4 | unedited existing e2e specs: `canvas-f976`, `canvas-f977`, `canvas-f978`, `canvas-f984`, `canvas-f986-a2`, `canvas-f1008`, `export-view-f980`, `structural-run-f990`, in one `npx playwright test ... --project=electron` | pass (their own `test.skip` lines as written) | rule 2; rule 3 | pass | exact | unchanged default output |
| L2 | a4 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | exact | unchanged default output |
| L3 | a4 | `git diff --name-only def97d21dbfbb84d6371a0e87dbd6a9012f7843e <head>` | only this ADR and `docs/roadmap/proposals/1046-F-1146.json` | the lead's word (no code, spec or docs change); rule 3 | as stated | exact | unchanged default output |
| L4 | a4 | `cargo test -p rcfd-mcp --release --test show_view_section_f1007 --test show_view_description_f1005 --test doc_counts_f1021` and `cargo test -p rcfd-api --release --test errors_catalogue_adr0730` | all pass; `show_view_section_f1007` 7 passed, 0 failed, 4 ignored | rule 2; rule 7 | pass | exact | unchanged default output |
| L5 | - | S1, S2, S3; `cargo test -p rcfd-cli --release --test docs_site`; `python scripts/roadmap_proposals.py check --at def97d21dbfbb84d6371a0e87dbd6a9012f7843e --start 1148 docs/roadmap/proposals/1046-F-1146.json`; `git apply --check apps/studio-web/tests/e2e/canvas-f1146.spec.mutation.patch` | exit 0 each | rule 7; rule 9; rule 16 | pass | exact | code verification |

E1 to E6 are one run of `npx playwright test tests/e2e/canvas-f1146.spec.ts --project=electron` in `apps/studio-web`
after S1 to S3 (the iso test is skipped as its record line says). No crate is touched: `cargo fmt`, `cargo clippy` and
`--lib` of the crates touched are the empty set (L3). `python scripts/process_report.py --check` is run last and
reported. Each check is run once.

### Mutations (rule 16)

ADR 1043's M1 to M4, unchanged, each run once on a scratch copy of def97d21 (`git archive`, its own `npm ci`), each from a
fresh `npm run build` and `npm run package:dir` of the mutated copy, then the spec alone; the files restored after each:

| Id | Mutation | Reach | Must fail |
|---|---|---|---|
| M1 | a picture panel with no snapshot routed to `RunFieldPanel` only when it names no run (drawn by `FieldPanel` as before F-1146) | panels 0 and 2 | E4 (its wait times out at 30 s) |
| M2 | every picture panel routed to `RunFieldPanel` (`panel.snapshot !== null`) | panel 1 | E5 |
| M3 | `useDerived`'s dependency `snapshot` replaced by `snapshot === null` (the picture of the first snapshot shown only) | panel 0 | E4 (its wait times out at 30 s) |
| M4 | `RunFieldPanel` wraps its field view in `div.cv-follow` | panels 0 and 2 | E6 |

The committed mutation is ADR 1043's `canvas-f1146.spec.mutation.patch` (M1), unchanged; L5 checks that it applies.

## Size

Size (agent): done; 0; 7; 0; 20000

(Expected done; no further registration; seven heavy runs: S1 to S3 with E1 to E6, L1, L2 with L4, and the four mutation
runs; no question; about 20 000 bytes read.)

## Decision rule

**done** for F-1146 if every check (E1 to E6, L1 to L5) is met in its run with no amendment and each of M1 to M4 is
caught by its named check; **partial** otherwise, naming the check that missed.

## Not covered

As ADR 1043: an iso-surface on a 2D store (refused by the engine), a live run whose snapshots come faster than a picture
is made (ADR 1043 question 2), the exported page, the whole `npm test`, Linux and macOS.

## Addendum 1: results (2026-12-05)

Written after the runs; nothing above is changed. Commits: the registration (alone, first), then this addendum with
`docs/roadmap/proposals/1046-F-1146.json`. Each check was run once, with no amendment; no code, spec or docs file was
changed.

### Checks

| Id | Limit | Measured | Met |
|---|---|---|---|
| E1 | G shown within 1.6 s | 714 ms; panel 0 first drew the picture of snapshot 1 of L (`r-20261205T051338-2599`) 1496 ms after the result (recorded) | yes |
| E2 | each snapshot first seen after the first picture drawn (it or later) within 1.6 s | 10 snapshots, 8 timed, the largest 400 ms, none late | yes |
| E3 | at least 2 middle snapshots drawn while L ran; each equal to `derive_picture` | 7 (2 to 8); 9 distinct pictures (1 to 9, 256 triangles each), 0 not equal | yes |
| E4 | the last snapshot's picture within 1.6 s of the end, as the engine gives it | 80 ms; `finished`, snapshot 9 (step 2000, 256 triangles, the engine's last index 9) | yes |
| E5 | panel 1 at snapshot 0 with its picture; at least 1 sample while panel 0 was past 0 | 156 samples, 0 not at snapshot 0 (step 200, engine index 0, 256 triangles); 142 while panel 0 was past 0 | yes |
| E6 | panel 2 at FIXED's last snapshot with its picture; no panel wrapped | 156 samples, 156 with the picture, 0 not at snapshot 24 (step 121, 128 triangles); 0 not bare | yes |
| L1 | the eight specs pass | 29 passed, 0 failed, 1.8 min | yes |
| L2 | `baseline_hashes` passes | 3 passed, 0 failed, 1 ignored | yes |
| L3 | only this ADR and the proposal changed from def97d21 | addendum 2 | addendum 2 |
| L4 | the docs tests pass, `show_view_section_f1007` 7, 0, 4 | `show_view_section_f1007` 7 passed, 0 failed, 4 ignored; `show_view_description_f1005` 4; `doc_counts_f1021` 4; `errors_catalogue_adr0730` 5 passed | yes |
| L5 | S1 to S3, `docs_site`, proposal check, patch check, each exit 0 | S1 exit 0, S2 exit 0, S3 exit 0; `docs_site` 2 passed (before this addendum, which adds no link); proposal check exit 0 ("F-1146: todo -> done; note + 465 characters"); `git apply --check` exit 0 | yes |

### Mutations

Each run once on a scratch copy of def97d21 (`git archive`, its own `npm ci`, a fresh build and package of the mutated
copy, the spec alone), restored after each:

| Id | Caught by |
|---|---|
| M1 (committed, ADR 1043's patch) | E4: the wait timed out at 30 s (spec line 251) |
| M2 | E5: 140 of 144 samples of panel 1 not at snapshot 0 (spec line 328) |
| M3 | E4: the wait timed out at 30 s (spec line 251) |
| M4 | E6: 146 of 154 samples with a panel not bare (spec line 334) |

No process of these runs was left (a search of the process list). Deviations: none. Not run: the whole `npm test`,
Linux and macOS. No crate touched: no fmt, clippy or `--lib` run (L3).

Actual size: done; 0; 7; 0; 20000.

Decision by the registered rule: **done** if addendum 2 finds L3 met; every other check met with no amendment and M1 to
M4 caught.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1046, 2026-12-05, done: ADR 1043's checks run again with no amendment on the code of def97d21: a picture panel naming a run and no snapshot follows the live run, every new snapshot's slice drawn within 400 ms (limit 1.6 s) as derive_picture gives it, the end within 80 ms; a panel naming snapshot 0 kept it in 156 of 156 samples; the fixed run's panel unchanged; 29 existing canvas specs, baseline_hashes and the docs tests pass; M1 to M4 caught, M1 committed.

> Follow-ups: none.

The same entries are `docs/roadmap/proposals/1046-F-1146.json`.

## Addendum 2: the last checks (2026-12-05)

Written after addendum 1 (25c4ad12); nothing above is changed. L3: `git diff --name-only
def97d21dbfbb84d6371a0e87dbd6a9012f7843e 25c4ad12` lists this ADR and `docs/roadmap/proposals/1046-F-1146.json`, and
nothing else: met. `python scripts/process_report.py --check`: one failure, "generated file is not current:
docs/adr/index.md", left to the lead (rules 7 and 9). Decision by the registered rule: **done** (E1 to E6 and L1 to L5
met with no amendment, M1 to M4 caught).
