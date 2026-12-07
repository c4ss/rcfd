# rcfd Studio (Electron)

The desktop front end of rcfd. The engine is Rust; this app is one of its clients. It sits outside the Cargo
workspace. For users, `docs/tutorials/desktop-assistant.md` walks through starting the Studio and using it.

## Commands

    npm ci                    # exact versions from package-lock.json
    npm run typecheck         # renderer, main + preload + shared, tests
    npm run build             # typecheck, then vite build (renderer) and tsc (main, preload, shared) into dist/
    npm test                  # build, package into out/packaged/, then every Playwright test (unit and e2e)
    npm run test:unit         # the unit tests only
    npm run package:dir       # package dist/ into out/packaged/ (the engine in resources/bin)
    npm run tokens:css        # regenerate src/renderer/design/tokens.css from tokens.ts
    npm run lint:install      # once: the lint package (lint/)
    npm run lint              # typescript-eslint, strict and type-checked
    npm run bench [-- --heavy]  # the performance bench against its limits; not part of npm test
    npm start                 # electron . (after npm run build)

`npm test` packages the engine, so build it first:

    cargo build --release -p rcfd-cli -p rcfd-mcp -p rcfd-runner -p rcfd-workspace

`npm run package:dir -- --no-engine` packages without one. On Windows the tests open the Studio window for a few
seconds (Electron has no headless mode there); on Linux they need a display. Tests that need a binary they cannot find
(`rcfd`, the `f447_bench` example for the bulk data tests) are skipped and say why. The binaries are found through
`RCFD_BIN`, `RCFD_F447_BENCH`, `$CARGO_TARGET_DIR` or a `target/release` above this folder.

## Where the engine comes from

The Studio starts its own engine (rcfd, rcfd-mcp and rcfd-runner, from one folder) with nothing set
(`src/main/engine/locate.ts`). The first match wins:

| Order | Given by | Engine |
|---|---|---|
| 1 | `--no-engine` | none: projects cannot be opened and no service is started |
| 2 | `--engine-dir <folder>` | the programs in that folder |
| 3 | `RCFD_STUDIO_MCP`, `RCFD_STUDIO_RCFD` | the programs the variables name, and the others beside them |
| 4 | nothing, packaged | `<resources>/bin` |
| 4 | nothing, `npm start` from the checkout | `$CARGO_TARGET_DIR/release`, else `<repo>/target/release` |

- `--service <host:port>` (or `RCFD_STUDIO_SERVICE`) attaches to a service someone else started instead of starting
  one. Loopback only.
- `--keep-runner` keeps the runner the Studio started going after the Studio closes.
- Switches take `--name value` or `--name=value`; their values are never taken for the project folder of
  `rcfd-studio <PROJECT_DIR>`.
- A folder without the whole engine gives none. The home then says where it looked, which files are missing and the
  cargo command that builds them. Nothing is looked for on `PATH`.
- Claude Code's `claude` is found through `RCFD_STUDIO_CLAUDE`, then `--claude <path>`, then the installer's folder.

## How it fits together

Three processes:

- **main** (`src/main/`, ES module): the
  window, the `app://` protocol, and all service, project and file I/O.
  - `service/`: the client of the solver service (`rcfd serve`). It attaches to a running service or starts its own,
    long-polls its events and reconnects when the service restarts.
  - `project/`: one open project folder through the engine's project server (`rcfd-mcp`), with its lists, feed and
    liveness; the recent list; run control and the runner's lifetime.
  - `data/`: bulk field data (stores, snapshots, derived pictures).
  - `case/`: the case editor's reads and writes.
  - `run/`: a run's residual and monitor series, logs and budgets.
  - `claudecode/`: registering the project with Claude Code and opening a terminal for it.
- **preload** (`src/preload/`, CommonJS): exposes `window.studio` and nothing else.
- **renderer** (`src/renderer/`, browser code only): React with React Aria Components, three.js for fields and plots.

The page and main talk over one typed port. `src/shared/ipc.ts` names every operation
(`app.*`, `service.*`, `project.*`, `data.*`, `case.*`, `run.*`) with its arguments and reply. `src/main/port.ts` checks
each request's fields before it reaches a handler, and every reply is `{ ok: true, result }` or
`{ ok: false, error }`. Engine replies are decoded into the shared types at this port (for example
`src/shared/canvas.ts` for the canvas view), so the renderer works with discriminated unions, not loose objects.

Renderer areas:

| Path | What it is |
|---|---|
| `project/` | The project home: cases, meshes, runs, notes, the feed, Trash |
| `canvas/` | The canvas Claude Code draws through `show_view`: panels of cases, settings, runs, plots and fields |
| `case/`, `settings/` | The case editor and the settings surface made from the engine's schema |
| `runs/` | The run list and run control |
| `workspace/` | The run workspace: time panel, scrubber, plots, the field view, comparing two runs |
| `field/` | The field view (`FieldViewport.tsx`, `FieldCanvas.tsx`): WebGPU with a WebGL 2 fallback, legend, readout, derived pictures (cuts, arrows, iso-surfaces, streamlines, slices) |
| `plots/` | Residual and monitor plots |
| `actions/`, `commands/`, `history/` | The action layer, the command palette and undo |
| `ui/`, `design/` | Primitives on React Aria Components and the design tokens of `DESIGN.md` |
| `dev/` | Developer routes `#/dev/field` and `#/dev/plots`, used by the tests |

## Actions, the palette and undo

Every UI action that calls the solver service is an entry of `src/shared/actions/registry.ts`, named by the service
method it calls. An entry has a title and description, a parameter schema, its Claude Code (MCP) equivalent, an
optional availability check and an optional undo hook. The dispatcher (`dispatcher.ts`) checks the parameters and
availability, makes the call and returns a value, never throwing. Run actions on a project are in `runs.ts`.

The command palette (Ctrl+K) lists every action and Studio command with its CLI equivalent
(`rcfd call <method> <json>`) and, where there is one, the MCP tool. Undo and redo take back edits through the same
dispatcher; deletes go to the project's Trash.

## Run control

Runs are started, paused, resumed and cancelled through the project server's run tools, the same tools Claude Code
uses, so the Studio and Claude Code see one state. The runner the Studio started stops when the Studio closes unless
the setting "Keep the runner going after the Studio closes" (or `--keep-runner`) is on. A close with a live run asks
first.

## Tests

Playwright runs two projects:

- `unit` (`tests/unit/`): Node-side tests of the shared code, the main-process modules against fake services, and the
  renderer's pure models.
- `electron` (`tests/e2e/`): the packaged Studio driven through `_electron.launch`, against fake services and the real
  engine. They cover opening a project, editing a case, running it, viewing fields and plots, cancelling, and Trash.

`tests/support/` holds the fakes (service, project server, Claude Code) and the launch helpers.

## Security

- The renderer is sandboxed and context-isolated, with Node integration off and web security on.
- The page is served from `app://studio/` by a handler that only reads `dist/renderer/`. Every response carries a
  Content Security Policy: `default-src 'none'`, scripts, styles, images, fonts and fetches from `'self'` only, no
  inline script or style, no `eval`, no frames, forms or plugins.
- No remote content: http, https, ws, wss, ftp and file requests are cancelled. Navigation away from `app://studio/` and
  every `window.open` are refused, and permission requests are denied.
- The page sees only `window.studio` (`request`, `onPush`, `offPush`). Main registers no ipcMain channel; it hands
  the preload one MessagePort after each load.

## Dependencies

Every dependency is pinned to an exact version (`.npmrc` sets `save-exact`) and the lock file is committed. Each one is
listed in `THIRD_PARTY_LICENSES.md`: after any change to `package-lock.json`, run
`python scripts/third_party_licenses.py` from the repository root. `out/`, `dist/`, `test-results/` and
`node_modules/` are build output and never committed.
