# Brief: F-1677, the run service of an old version goes on calculating after an update (lead, 2026-12-31)

Branch: f1677-service-version
Items: F-1677
ADR: 1761
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 163741

The lead gave this work as a message; the agent filed it here. The reading list is the agent's.

## Goal

rcfd is updated and the tools are restarted, but the detached `rcfd-runner` of the old version still serves the project, so the old `rcfd` calculates. Nothing says so, and `run.json` names the new version.

1. The truth on record: `run.json` names the version that will calculate, or none until the launch record has it; the build id as in the launch record.
2. Said where it matters: `start_run`, `dry_run`, `runner_config`, the Studio's start and `rcfd-runner config` name the solver of the service and warn in one sentence, with the way out, when it is not that of the tools. Additive output fields.
3. The hand-over: when nothing runs or waits, the service of the new build takes over by the clean shutdown that exists; with a run at work it does not, says so, and hands over when idle. No going back and forth between two versions used on purpose. Older services are recognised by `rcfd_bin` alone.
4. A look at the record format between versions and at the adoption of a run at work by a newer service.

Checks on Windows and Linux, one planted fault, user page, one pair of short runs.

## Reading list

- docs/process/agent-rules.md 16513
- crates/rcfd-runner/src/client.rs 30835
- crates/rcfd-runner/src/runner.rs 80085
- crates/rcfd-runner/src/config.rs 14643
- crates/rcfd-runner/src/build.rs 2497
- apps/studio-web/src/main/project/control.ts 19168

## Task

As the goal says.
