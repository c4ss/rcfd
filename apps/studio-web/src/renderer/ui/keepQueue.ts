// F-1382 (ADR 1475, GL4): a view's WebGPU queue is kept until its last submit has been answered.
//
// In Chromium before 159 (Electron 45) every submit to a queue registers a callback inside the browser that holds the
// queue and is completed under a lock that is not recursive. If nothing else holds the queue by then, it is deleted
// there and then, and its deletion takes the same lock: the page's main thread waits for itself, for ever.
//
// Not every submit is the page's: Chromium submits too, when a canvas with `alphaMode: 'opaque'` gives up a picture,
// and that may be when the canvas is collected as garbage together with the queue. three destroys the device of a
// renderer that is disposed, but leaves the canvas configured. So the queue is held here from the start of the renderer;
// when its device has been destroyed the canvas is unconfigured, which is the last such moment, and the queue goes with
// the answer to a question asked after that. To be removed with Electron 46.

interface Device {
  readonly queue: { onSubmittedWorkDone(): Promise<unknown> };
  readonly lost: Promise<{ readonly reason: string }>;
}

interface Context {
  getConfiguration(): { readonly device: unknown } | null;
  unconfigure(): void;
}

/** three does not type the back end's device. */
interface Renderer {
  readonly backend: unknown;
  readonly domElement: unknown;
}

const kept = new Set<{ readonly device: Device; readonly queue: Device['queue'] }>();

/** To be called once, right after `init()` of a WebGPURenderer; does nothing on its WebGL 2 back end. */
export function keepQueue(renderer: Renderer): void {
  const { isWebGPUBackend, device } = renderer.backend as { isWebGPUBackend?: boolean; device?: Device };
  if (!isWebGPUBackend || !device) return;
  const canvas = renderer.domElement as { getContext(kind: 'webgpu'): Context | null };
  const entry = { device, queue: device.queue };
  kept.add(entry);
  void device.lost.then(async ({ reason }) => {
    // lost by itself: the last picture stays on the screen, and the queue is held as long as the page lives
    if (reason !== 'destroyed') return;
    const context = canvas.getContext('webgpu');
    if (context?.getConfiguration()?.device === device) context.unconfigure();
    await entry.queue.onSubmittedWorkDone().catch(() => undefined);
    kept.delete(entry);
  });
}
