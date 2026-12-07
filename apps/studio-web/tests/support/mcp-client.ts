// A minimal MCP client over stdio: the part of Claude Code the e2e tests stand in for. It spawns
// `rcfd-mcp --project <folder>`, as Claude Code would.
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import readline from 'node:readline';
import { rm } from 'node:fs/promises';
import path from 'node:path';
import { expect, type Page } from '@playwright/test';
import { mcpPids, stubDialog } from './project.js';
import { killPid } from './rcfd.js';
import { endProjectRunner } from './runner.js';
import { launchStudio, type Studio } from './studio.js';

type Json = Record<string, unknown>;

export class McpClient {
  private n = 0;
  private readonly waiting = new Map<number, (m: Json) => void>();
  private constructor(readonly child: ChildProcessWithoutNullStreams) {
    readline.createInterface({ input: child.stdout }).on('line', (l) => {
      const m = JSON.parse(l) as Json;
      const id = m['id'];
      const w = typeof id === 'number' ? this.waiting.get(id) : undefined;
      if (w && typeof id === 'number') {
        this.waiting.delete(id);
        w(m);
      }
    });
  }

  static async start(exe: string, folder: string): Promise<McpClient> {
    const c = new McpClient(spawn(exe, ['--project', folder], { cwd: folder, windowsHide: true }));
    await c.request('initialize', { protocolVersion: '2025-03-26', capabilities: {}, clientInfo: { name: 'claude-code-stand-in', version: '0' } });
    c.child.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', method: 'notifications/initialized' })}\n`);
    return c;
  }

  request(method: string, params: unknown): Promise<Json> {
    const id = ++this.n;
    return new Promise((resolve, reject) => {
      const t = setTimeout(() => reject(new Error(`${method}: no answer in 120 s`)), 120_000);
      this.waiting.set(id, (m) => {
        clearTimeout(t);
        resolve(m);
      });
      this.child.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', id, method, params })}\n`);
    });
  }

  /** A tool's result: whether it is an error, and its structured content (or its text read as JSON). */
  async call(name: string, args: Json): Promise<{ isError: boolean; content: Json }> {
    const m = await this.request('tools/call', { name, arguments: args });
    const r = m['result'] as { isError?: boolean; structuredContent?: Json; content?: { text?: string }[] } | undefined;
    if (!r) throw new Error(`${name}: ${JSON.stringify(m).slice(0, 800)}`);
    return { isError: r.isError === true, content: r.structuredContent ?? textJson(r.content?.[0]?.text) };
  }

  /** A tool's result; an error result fails the test with the engine's words. */
  async ok(name: string, args: Json): Promise<Json> {
    const r = await this.call(name, args);
    if (r.isError) throw new Error(`${name}: ${JSON.stringify(r.content).slice(0, 800)}`);
    return r.content;
  }

  /** The error of a refused call (null when it was not refused). */
  async refused(name: string, args: Json): Promise<Json | null> {
    const r = await this.call(name, args);
    if (!r.isError) return null;
    const e = r.content['error'];
    return typeof e === 'object' && e !== null ? (e as Json) : {};
  }

  close(): void {
    this.child.stdin.end();
    if (this.child.pid) killPid(this.child.pid);
  }
}

function textJson(text: string | undefined): Json {
  try {
    const v: unknown = JSON.parse(text ?? '{}');
    return typeof v === 'object' && v !== null && !Array.isArray(v) ? (v as Json) : {};
  } catch {
    return {};
  }
}

/**
 * The packaged Studio at 1440 x 900 with `project` opened through the folder dialog, and an MCP client on the same
 * folder (Claude Code's part).
 */
export async function openWithClient(mcp: string, dir: string, project: string, heading: RegExp = /Quick start/): Promise<{ studio: Studio; page: Page; client: McpClient }> {
  const studio = await launchStudio({ RCFD_STUDIO_MCP: mcp, RCFD_STUDIO_RECENT: path.join(dir, 'recent.json') });
  const page = studio.page;
  await studio.app.evaluate(({ BrowserWindow }) => BrowserWindow.getAllWindows()[0]?.setContentSize(1440, 900));
  await stubDialog(studio.app, project);
  await page.getByRole('button', { name: 'Open project folder…' }).click();
  await expect(page.getByRole('heading', { level: 1, name: heading })).toBeVisible({ timeout: 30_000 });
  return { studio, page, client: await McpClient.start(mcp, project) };
}

/** Closes the client and the Studio, ends the project's servers and runner, and removes the scratch folder. */
export async function closeWithClient(client: McpClient | null | undefined, studio: Studio | undefined, project: string, dir: string): Promise<void> {
  try {
    client?.close();
    await studio?.app.close();
    for (const p of mcpPids(project)) killPid(p);
  } finally {
    await endProjectRunner(project);
    await rm(dir, { recursive: true, force: true }).catch(() => undefined);
  }
}
