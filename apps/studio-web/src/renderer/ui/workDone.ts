// F-1382 (ADR 1475): asking a WebGPU queue whether its work is done, without the page locking itself out.
//
// Chromium before 159 (Electron 45) hands the answer to `onSubmittedWorkDone()` over while it holds a lock that is not
// recursive. If nothing but the answer holds the queue by then, the queue is deleted there and then, and its deletion
// takes the same lock: the page's main thread waits for itself, for ever. That happens when a view is thrown away while
// the graphics card still draws its picture, and garbage is collected before the answer comes. So the queue is kept
// here until the answer has come; what is collected later is deleted outside that lock.

interface Queue {
  onSubmittedWorkDone(): Promise<unknown>;
}

/** One entry per question, so that two questions to one queue each keep it. */
const waiting = new Set<{ readonly queue: Queue }>();

/** Resolves (or rejects) as `queue.onSubmittedWorkDone()` does; the queue cannot be collected before that. */
export async function workDone(queue: Queue): Promise<void> {
  const entry = { queue };
  waiting.add(entry);
  try {
    await queue.onSubmittedWorkDone();
  } finally {
    waiting.delete(entry);
  }
}
