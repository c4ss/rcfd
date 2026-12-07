// What every e2e test passes to Playwright's _electron.launch besides the executable and the environment.
export function launchArgs(args: readonly string[] = []): { chromiumSandbox: true; args: string[] } {
  const extra = (process.env['RCFD_TEST_ELECTRON_ARGS'] ?? '').split(' ').filter(Boolean);
  return { chromiumSandbox: true, args: [...extra, ...args] };
}
