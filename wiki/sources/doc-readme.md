---
type: source
tags: [overview]
sources: []
origin: README.md
origin_commit: d9f1af34a
created: 2026-11-22
updated: 2026-12-22
status: stable
---

# README.md

**Origin:** [README.md](../../README.md) at `origin/main` 2e94e5ef Re-read at d9f1af34a on 2026-12-22: the whole page.
**Kind:** repo front page

## Summary

What rcfd is (clean-room AGPL-3.0 finite-volume CFD suite in Rust: CLI solver, solver service, MCP server, desktop app), its main limits, how to build, test and start the Studio, and the licence.

## Key points

- Clean-room: algorithms from published literature or first principles only; vendor docs consulted in a few recorded cases (mostly contents pages; some theory pages to check model constants, now marked UNVERIFIED). See [[clean-room]], [[provenance]].
- Main gaps listed: FAN-01 steady rotating-frame solve misses its operating point (diagnosis open); structural solver new and unvalidated; ~~overset not available from a case or the app (library has a first coupling, F-134, ADR 0219)~~ at d9f1af34a "planar sliding and overset (chimera) coupling are library-only so far" (`README.md` line 66; no longer true, see below); no prebuilt binaries, crates, wheels or Studio installers yet (line 67).
- Sliding-mesh transient solves **run from a case file** for the full-annulus rotor-stator generator and its sector form (`[mesh.sliding]`, F-303, ADR 0637; F-711, ADR 0646; laminar piso/pimple); ~~planar sliding is library-only~~ (in the case tree since ADR 1035, F-729).
- Toolchain: Rust 1.90+ (CI type-checks on 1.90, builds and tests on 1.99); CUDA optional; Node.js 22.12+ for the Studio; Python 3.9+ optional (gate script, data fetch).
- Full test suite ~1 h release on 16 threads; the [[gate]] (`python scripts/gate_test.py`) runs on `main` in CI, not before each merge; a merge is first checked by the tests its changes select.
- Studio start: build `rcfd-cli`, `rcfd-runner`, `rcfd-mcp` release, then `npm ci && npm run build` in `apps/studio-web`, then `npm start`, which finds the release binaries in `target/release` by itself ~~(`RCFD_STUDIO_RCFD=...` had to be set)~~.
- `example-projects/` (Windows runs) and `example-projects-linux/` (same projects, Linux runs): `wind-tunnel`, `quick-start` (2D), `axial-fan` (3D blade passage, first-order, view only).
- Licence: AGPL-3.0 plus a commercial licence; third-party data in `validation-data/` and `cases/*/reference/` keep their own terms.

- **Rewritten since 2e94e5ef.** The page now opens with the goal (an open toolset for learners, researchers and small teams; the flagship target is the AI-assisted design of a 120 mm axial computer fan), a table "What works today", a milestone table with a headline result for each, the main gaps, a CLI quick start, the MCP set-up (a Claude Code plugin or any MCP client, project mode or standalone mode), the Studio as "Claude's canvas", showcase videos and platform support.
- **Milestones in the README** (line 41 on): the headline is met for the packed bed, the lid-driven cavity, the heated cavity, the shock tube and wedge, and the cylinder at Re 100. It is not met for the NACA 0012, the backward-facing step, the flat plate, the assistant-driven fan and the fan rotor's structure ([[simulation-milestones]]).
- **Showcase videos** are "demonstrations, not validations". One of them, the fin-spacing law, is 129 solver runs of a 2D laminar idealisation and "not a registered check of the repository".
- **Platforms:** Windows 11 x86_64 is the primary tested one; Linux x86_64 has a CI build, clippy, unit tests and the Studio tests in Docker; macOS is untested.
- **The most wanted contribution** is measured data of a real 40 to 140 mm computer fan ([[doc-fan-measurement-protocol]]).

## Contradictions with the wiki

> [!warning] Contradiction — README lines the later docs have passed (d9f1af34a)
> - Line 66, "planar sliding and overset (chimera) coupling are library-only so far": `docs/case-schema.md` has the planar slider `[mesh.sliding.planar]` (F-729, ADR 1035) and the table `[mesh.overset]` (F-312, ADR 1163) ([[doc-case-schema-mesh-generators]]).
> - Lines 24 and 66, the sliding mesh "laminar": k-omega SST runs on it since ADR 1273 (F-1046, partial) ([[adr-thread-sliding-sst-bdf2-deforming-walls]]).
> - Line 29, the structural solver as "static loads and modal analysis; library & solid case file only": `rcfd solid` and the MCP tools `solid_check` and `solid_run` run a solid case (ADR 0873), and the file has many more analyses ([[doc-solid-case-file]]).
> - Line 123, "57 project tools": [[doc-mcp-tools]] counts 44 project tools and 65 tools in all with `--project`.
> - The milestone table gives 73 % for the fan design and 72 % for the fan rotor's structure; the generated table of [[doc-roadmap-overview]] has 74 % and 86 %.

- Sliding mesh: README says transient sliding-mesh solves run from a case file (F-303, F-711), but [[doc-roadmap-overview]] 'What does not work yet' says they are not available (still so at d9f1af34a, line 105). Flagged on [[overview]].

## Pages this source informs

- [[overview]]
- [[clean-room]]
- [[provenance]]
- [[gate]]
- [[studio]]
- [[fan-01]]
