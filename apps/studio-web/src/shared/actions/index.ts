// The Studio's action layer: the registry of every UI action, its parameter schema, and the dispatcher that
// is the one path from the UI to the engine; runs.ts holds the run-control actions of a project. See registry.ts
// and dispatcher.ts; the renderer's dispatcher is made in src/renderer/actions/.: history.ts (undo and redo on the
// log and the undo hooks) and loss.ts (what an action without an inverse loses, in words).
export * from './params.js';
export * from './registry.js';
export * from './dispatcher.js';
// The run-control actions of an open project (engine: the project server's run tools and the runner's CLI)
export * from './runs.js';
export * from './loss.js';
export * from './history.js';
