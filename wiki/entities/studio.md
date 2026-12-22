---
type: entity
tags: [studio, app]
sources: [doc-glossary, doc-product, doc-readme, doc-architecture, doc-ui-restart-plan, doc-studio-guardrails, doc-studio-coverage, doc-design, doc-design-themes-proposal, doc-impeccable-surfaces, doc-security, doc-process-documentation-review, adr-thread-studio-electron, adr-thread-studio-engine-entry-points, adr-thread-runner-records-and-run-sites, adr-thread-workspace-layer, doc-example-projects, adr-thread-wave48-egui-studio, adr-thread-studio-canvas, adr-thread-studio-reliability]
created: 2026-11-22
updated: 2026-12-22
status: draft
---

# Studio (desktop app)

**What it is:** the desktop application, an Electron app in `apps/studio-web/` (ADR 0800), in development and run from a checkout; no installer yet ([[doc-glossary]], [[doc-readme]]).
**Where:** `apps/studio-web/`; plan `docs/ui-restart-plan.md`, guardrails `docs/studio-guardrails.md` (P1).

## Details

**Update of 2026-12-22:** since ADR 0803 (2026-11-26) the Studio is a canvas that Claude drives; the text below describes the Studio of November as a screen navigated by hand. The views, the engine connection and the runner are the same ([[adr-thread-studio-canvas]]).

- Opens a project folder, edits cases, starts and follows runs through [[rcfd-runner]], shows stored fields through time, compares runs, and registers its project server with Claude Code in its own terminal (ADR 0801 Addendum 23) ([[doc-glossary]]).
- Stack: TypeScript, React 19 + Vite + react-three-fiber, three.js on WebGPU (WebGL2 fallback), React Aria Components; JSON-RPC `rcfd-service/1` ([[doc-product]]).
- Depends on no crate; runs the `rcfd`, `rcfd-runner`, `rcfd-mcp` binaries ([[doc-architecture]]).
- Replaced the egui apps `rcfd-studio` and `rcfd-gui`, removed 2026-11-16 (F-449) ([[doc-product]]).
- Users: learners first, then simulation engineers; Windows 11 is the only measured platform ([[doc-product]]).
- Principles: every value traces to a solver number; limits stay visible; runs outlive the window; nothing UI-only (G15-G17) ([[doc-product]]).

### From the P1 Studio ingest (2026-11-22)

- Origin: the user's plan of 2026-10-26 to restart the UI (wgpu, egui shell, seven layers L1-L7, a Claude Code chat and plugin); overtaken on 2026-11-16 by the Electron app (ADR 0800) and the deletion of the egui apps before parity ([[doc-ui-restart-plan]]). Its lasting part is the project folder contract (§8), binding under G12 ([[rcfd-project]]).
- Bound by 22 guardrails, G1-G22, approved 2026-11-16 ([[studio-guardrails]], [[doc-studio-guardrails]]).
- Visual system: "The Wayfinding Program" in `DESIGN.md`, with Light, Dark and High contrast themes ([[studio-design-system]], [[doc-design]], [[doc-design-themes-proposal]]); seven surfaces briefed ([[doc-impeccable-surfaces]]).
- Capability coverage (G15) ~~at the snapshot: 1070 of 1363 engine capabilities (78.5 %)~~ at 709e302e: 1070 of 1370 engine capabilities (78.1 %) have a UI path, after `rcfd duct-modes` and its six options joined the inventory without one; all 951 case schema keys are covered through the schema-driven settings surface (F-825) ([[doc-studio-coverage]]).
- Quitting and the service it started (F-892, ADR 0789, 2026-11-23): a Studio that quit while the `rcfd serve` it had just started was not yet connected left it running, detached; now nothing is spawned once the quit has begun, the child is known from the spawn on and ended by the quit, and a child never connected to is ended ([[adr-thread-studio-electron]]).
- Fixes found through failing end-to-end tests on Windows, 2026-11-23 and 2026-11-24 ([[adr-thread-studio-electron]]): the settings page keeps one events subscription per connection, so a session made by Redo is not lost (F-852, ADR 0781); the GPU context of 2D canvases is created when the page is first idle, so the field legend's first draw does not wait on the main thread for the GPU process (F-890, ADR 0787, partial); the runner-budgets panel reads the file on a change-feed entry and reports another writer only when the hash differs (F-891, ADR 0788).
- Closing the Studio: it owns only a runner it started (`started_by: "studio"`), shuts an idle one down, and asks about active runs (G7 amendment, 2026-11-17) ([[doc-studio-guardrails]]).
- Claude Code: the Studio drives the user's own `claude` CLI; one writer per session, open sessions mirrored read-only, conservative allow-list (G11); it registers `rcfd-project` with `claude mcp add ... --scope local` and gives Claude Code no permissions of its own ([[doc-security]], [[claude-plugin]]).
- Platforms: Windows 11 measured; Linux recorded as "WebGL 2 on software rendering" (ADR 0801 Addendum 19); installers built in CI, signing waits for the maintainer's certificate ([[doc-studio-guardrails]]).
- Human check: [[view-and-report]]; the Studio is one of the two [[work-streams]].

### From the P3 Studio and MCP threads (2026-11-22)

- Path to Electron: ADR 0350 (2026-11-12) measured both bulk routes, R1 (`data.*`) and R2 (a Node reader of `store.rts`), as "fast enough and exact"; only P3 missed (127 ms against 100 ms), met after F-456 at 82.6 ms. ADR 0800 (2026-11-16) generated F-800 to F-832 from the guardrails, `PRODUCT.md` and `DESIGN.md`; ADR 0801 accepted 14 exact-pinned npm dependencies and records each item's build in its 25 addenda ([[adr-thread-studio-electron]]).
- The local-model assistant (`rcfd-assistant`), the wgpu render core (`rcfd-render`) and `rcfd-claude` were removed on 2026-11-17 (F-838); "Cargo.lock: 216 to 83 packages", then 82 ([[adr-thread-studio-electron]]).
- Claude Code: on 2026-11-17 the embedded panel was removed (ADR 0801 Addendum 23). The Studio shows whether the folder is registered, runs `claude mcp add rcfd-project --scope local -- "<engine rcfd-mcp>" --project "<folder>"`, opens Claude Code in a terminal ("Open Claude Code here"), and shows one activity line naming the latest change of a client other than `studio`; the view "never moves on its own" ([[adr-thread-studio-electron]]).
- The engine is found with nothing set: `--no-engine`, `--engine-dir`, `RCFD_STUDIO_MCP` / `RCFD_STUDIO_RCFD`, else `<resources>/bin` (packaged) or `target/release` (checkout); "Nothing is ever looked for on PATH" (Addendum 21) ([[adr-thread-studio-electron]]).
- Engine entry points made for Studio items, all built 2026-11-17: `rcfd serve --ui` (schema labels and help, glossary, error catalogue, `mesh.preview`, `case.facts`, `mesh.refine`, `case.save`), `rcfd project init`, session journals under `--journal-dir`, the project trash and compare-and-set, derived pictures from the engine ([[adr-thread-studio-engine-entry-points]]); launch records and rerun, runner budgets written by the runner, remote [[run-site]]s ([[adr-thread-runner-records-and-run-sites]]).
- The Studio saves a project case through `edit_case` (changed lines only, comments kept) and journals as actor `studio` through `rcfd-mcp --client studio` ([[adr-thread-workspace-layer]], [[adr-thread-studio-electron]]).
- Performance: the idle baseline of 2026-11-17 met every G9 limit (P10 median 320 ms; P2 p99 0.64 ms; P7 44.7 ms; P8 240 frames per s); under full load P10's median ranged "from 1.2 s to 40.3 s", cause not diagnosed (F-817 partial) ([[adr-thread-studio-electron]]).
- Finished example projects open straight to a picture: [[example-project-wind-tunnel]], [[example-project-quick-start]] (2D, drawn face-on) and [[example-project-axial-fan]] (3D, turnable), in `example-projects/` with a Linux-built twin tree `example-projects-linux/` ([[doc-example-projects]]).
- **The first window, wave 48 (2026-10-28 to 2026-10-29):** the egui Studio `rcfd-studio` (eframe/egui 0.36.2) with a viewport on the wgpu render core, run control through `rcfd-runner`, a Claude Code sidebar and the plugin's project tools; then a job per report of the maintainer at the window: mesh preview, case starter, fields stored by default, one-click Run, Mesh / Run toggle, linked selection, the time step at run start, Stop in Run's place. Every addendum lists "a person at the real window" as not run. Both egui apps were deleted on 2026-11-16 ([[adr-thread-wave48-egui-studio]]).

## Contradictions

> [!warning] Contradiction
> [[doc-product]] says stress/strain colouring needs a structural solver 'which does not exist'; [[doc-roadmap-overview]] and [[doc-architecture]] say [[rcfd-fem]] is partly built. Probably stale wording (the Studio may still lack the colouring).

> [!warning] Contradiction (P1 check, 2026-11-22)
> Does a structural solver exist? [[doc-ui-restart-plan]] (2026-10-26) says twice that stress and strain pictures need "a structural solver that does not exist yet"; guardrail G6 ([[doc-studio-guardrails]]) uses the same example. [[doc-studio-coverage]] lists no structural or solid capability, so it settles nothing either way. Neither page settles it. [[doc-process-documentation-review]] (G12, 2026-11-18) lists "No structural solver" statements as stale: "docs/structural-solver.md exists since 2026-11-14; 307 structural items, 133 done", and [[doc-structural-solver]] describes [[rcfd-fem]] ([[structural-solver]]). Reading: the solver exists as a library; what the Studio pages may still mean is that the Studio has no stress/strain colouring. Within the repo docs.

> [!warning] Contradiction
> Path of the Studio's Claude Code bridge: [[doc-architecture]] and the F-814 brief in [[doc-impeccable-surfaces]] say `apps/studio-web/src/main/claude/`; [[doc-security]] says `apps/studio-web/src/main/claudecode/`, the folder present in the snapshot. Within the repo docs.

> [!warning] Contradiction (P3, 2026-11-22, within the repo docs)
> The bullet above from [[doc-security]] and guardrail G11 ([[doc-studio-guardrails]]) describe Claude Code sessions inside the Studio ("one writer per session, open sessions mirrored read-only"). ADR 0801 Addendum 23 (2026-11-17) removed that panel and its session list; Claude Code now runs in its own terminal against the registered project server ([[adr-thread-studio-electron]]).

## Related

- [[adr-thread-studio-reliability]]: failures under load and their remedies, among them the start of a runner on Windows and the write of a new case file.
- [[adr-thread-studio-canvas]]: since 2026-11-26 Claude shows views in the Studio; live panels, exported page, the quiet rule.
- [[run]]
- [[field-store]]
- [[mcp]]
- [[rcfd-workspace]]
- [[studio-guardrails]]
- [[studio-design-system]]
- [[claude-plugin]]
- [[view-and-report]]
- [[work-streams]]
- [[run-site]]
- [[roadmap-studio-desktop-app]]
- [[doc-example-projects]], [[example-project-wind-tunnel]], [[example-project-quick-start]], [[example-project-axial-fan]]
- [[roadmap-claude-and-the-mcp-server]] — the area of ADR 0173 (MCP server and Studio on one crate) and of the removed Studio assistant panel.
