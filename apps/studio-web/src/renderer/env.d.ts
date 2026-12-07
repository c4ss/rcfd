// The global the preload script adds to the page: `window.studio`, its one way to the main process (src/shared/ipc.ts).
import type { StudioBridge } from '../shared/ipc.js';

declare global {
  interface Window {
    readonly studio: StudioBridge;
  }
}
