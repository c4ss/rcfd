// F-1402 (ADR 1514): on Linux, whether a process has crashed and its memory is being written as a core dump.
//
// Until the program that takes the dump has read all of it, the process is not gone, and Electron does not say that a
// renderer has crashed: for more than 40 s on Ubuntu 24.04 with systemd-coredump. The kernel says it in the line
// `CoreDumping` of /proc/<pid>/status: 1 only while a crashed process is being written. A process that is busy, waits or
// is held by a debugger has 0, so no page that only takes long is ever taken for a crashed one.
import { readFileSync } from 'node:fs';

const statusOf = (pid: number): string => readFileSync(`/proc/${pid}/status`, 'utf8');

/** False also when the process or the line is not there (another system, a kernel before 4.15). */
export function isDumpingCore(pid: number, read: (pid: number) => string = statusOf): boolean {
  if (!Number.isInteger(pid) || pid <= 1) return false;
  try {
    return /^CoreDumping:\s*1\s*$/m.test(read(pid));
  } catch {
    return false;
  }
}

/** Ends a process that is dumping core, which cuts the dump short; any other is left alone. True when it was ended. */
export function endDumping(pid: number, read: (pid: number) => string = statusOf, kill: (pid: number) => void = (p) => void process.kill(p, 'SIGKILL')): boolean {
  if (!isDumpingCore(pid, read)) return false;
  try {
    kill(pid);
    return true;
  } catch {
    return false; // gone in between
  }
}
