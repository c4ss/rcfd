# ADR 0865: F-997 registration: the Windows start of a runner with a handle list, in one reviewed unsafe module

Status: **REGISTERED 2026-11-29, written before any code of F-997's clause a and before any run of its checks.** Before
this text no library or test code was written and no file of the repository was changed. What was done: reading (below),
searches of the source tree, of std's source (rustc 1.99.0, `rust-src`) and of one binding crate in the local cargo
registry, and a release build of `rcfd-cli` into the scratch target (not a check; the runner tests need `rcfd` beside
`rcfd-runner`). Results go in addenda at the end; nothing above them is changed afterwards. Written by Claude Opus 5.5
(`claude-opus-5-5`), as a background agent of the lead.

It answers the brief `docs/adr/briefs/f997-windows-start-handle-list.md`
([the file](briefs/f997-windows-start-handle-list.md)) and follows
[docs/process/agent-rules.md](../process/agent-rules.md), version 6. It is a further registration under F-997 (rule 13),
after [ADR 0829](0829-f997-registration-a-runner-without-the-callers-handles-and-its-exit-when-its-folder-is-gone.md),
whose question 1 the maintainer answered on 2026-11-29 with option (a): one reviewed unsafe module in `rcfd-runner`
(rule 5 of version 6 names it). Branch `f997-windows-start-handle-list` from 85b95e70 (origin/main at the start of this
work), scratch `w49i-work/f997-windows-start-handle-list-scratch`. The base of every diff below is 85b95e70.

## What is asked

F-997's acceptance, read with a script:

> Every limit not stated here is registered in the ADR before the run. A runner started detached (rcfd-runner ensure, the run tools' start) inherits no handle of its caller but its own standard streams: a parent whose standard output is a pipe starts a runner and exits, and the pipe reaches its end within a registered time while the runner lives, with the negative control on the code before the change; a runner whose project folder is removed, with no run queued, running or paused, exits by itself within a registered time as rcfd-runner shutdown does, and one whose folder is present keeps serving; every existing runner start test passes.

ADR 0829 met clauses b1, b2 and c and missed clause **a** on Windows. This registration covers **a** on Windows and
clause **c** again (every existing runner start test passes after the change), and re-runs ADR 0829's B1 and B2.

## What was read

AGENTS.md; the rules (version 6); the brief; ADR 0829 (all); ADR 0146 (all); `crates/rcfd-runner/src/sys.rs` (all);
`crates/rcfd-runner/src/client.rs` lines 1-260 (`RunnerOutput`, `StartOutput`, `ensure_runner_pid`, `start_output`);
`crates/rcfd-runner/src/lib.rs`; `crates/rcfd-runner/Cargo.toml`; the root `Cargo.toml` (`[workspace.lints]`, edition
2021, rust-version 1.75); `crates/rcfd-gpu/Cargo.toml` and the head of `crates/rcfd-gpu/src/cuda/launch.rs` (the lint
pattern of [ADR 0038](0038-wave22-gpu-cuda.md) D2); `crates/rcfd-runner/tests/gone_f997.rs` (all),
`tests/capture/mod.rs` (all), `tests/no_window_scan.rs` (all), `tests/native_start_w48i.rs` (its N4 (c) scan);
`crates/rcfd-workspace/src/runs.rs` lines 90-125 (the run tools' start: `Runs::ensure_runner` calls
`Client::ensure_runner`); the heads of ADR 0828 (its teardowns are the Studio's; the Rust tests' teardown pattern is
`gone_f997.rs`'s `Proj`).

Searches: `spawn_detached`, `detached_command` and `keep_started` over `crates/` and `apps/`. `spawn_detached_env` has
one caller, `Client::ensure_runner_pid`; `keep_started` has one caller, the same function. `detached_command` is also used
by `tests/runner_wfix.rs` and `crates/rcfd-mcp/tests/runner_stdio_w48l.rs` (std `Command`s, unchanged). So the CLI's
`ensure` and `start`, the run tools (`rcfd-workspace` `Runs::ensure_runner`, used by `design.rs` and `rcfd-mcp`), and the
Studio all start a runner through this one function.

Sources of the Windows interface (all open source, read in the files named; no operating-system page was read):

* std 1.99.0 `library/std/src/sys/process/windows.rs`: lines 290-445 (`Command::spawn`: `CREATE_UNICODE_ENVIRONMENT`
  always set, `STARTF_USESTDHANDLES`, `EXTENDED_STARTUPINFO_PRESENT` with `STARTUPINFOEXW` when an attribute list is
  given, `cb` set to the size of the structure used, `CreateProcessW` with the resolved program as the application name
  and the command line, the returned handles owned); 468-520 (`resolve_exe`); 745-758 (`try_wait`:
  `WaitForSingleObject(h, 0)`, `WAIT_OBJECT_0` then `GetExitCodeProcess`, `WAIT_TIMEOUT` is "still running"); 880-898
  (`make_command_line`: the program always in quotes, unescaped, then each argument after one space); 908-933
  (`make_envp`: `k=v\0` entries and a final `\0`).
* std `library/std/src/sys/args/windows.rs` lines 173-217 (`append_arg`, the argument quoting; below, design Q).
* std `library/std/src/sys/pal/windows/c/windows_sys.rs`: the declarations of `CreateProcessW` (line 18),
  `DeleteProcThreadAttributeList` (23), `GetExitCodeProcess` (48), `InitializeProcThreadAttributeList` (74),
  `SetHandleInformation` (102), `UpdateProcThreadAttribute` (119), `WaitForSingleObject` (128), all `"system"`; the
  structures `PROCESS_INFORMATION` (3105-3110), `STARTUPINFOEXW` (3269-3272), `STARTUPINFOW` (3280-3299); the types `BOOL
  = i32` (207), `HANDLE = *mut c_void` (2769), `LPPROC_THREAD_ATTRIBUTE_LIST = *mut c_void` (2961); the constants
  `CREATE_UNICODE_ENVIRONMENT = 1024` (470), `ERROR_INSUFFICIENT_BUFFER = 122` (1603), `EXTENDED_STARTUPINFO_PRESENT =
  524288` (2391), `HANDLE_FLAG_INHERIT = 1` (2771), `STARTF_USESTDHANDLES = 256` (3266), `WAIT_OBJECT_0 = 0`,
  `WAIT_TIMEOUT = 258` (3419-3420).
* std `library/std/src/os/windows/io/raw.rs` lines 109-153: `io::Stdout::as_raw_handle` and the others return null when
  the process has no such handle.
* std `library/std/src/os/windows/process.rs` lines 156-161 (`ExitStatusExt::from_raw`, safe) and 326, 615 (two
  attribute numbers in std's own examples, `0x00020000` and `131094`: the input bit `0x20000` and the attribute's index).
* `windows-sys` 0.61.2, `src/Windows/Win32/System/Threading/mod.rs` line 808, in the local cargo registry (read only;
  not a dependency, no crate added): `PROC_THREAD_ATTRIBUTE_HANDLE_LIST: u32 = 131074` (`0x20002`). This binding crate
  is the open-source generator of std's own bindings above; it is the operating system's interface, not a CFD vendor's,
  and only that one value is taken from it (rule 4: read and located).

## Findings of the reading (before any code)

1. **One start site.** Every detached runner start goes through `sys::spawn_detached_env` (searches above). Changing its
   Windows arm changes `ensure`, `start`, the run tools and the Studio at once, and nothing else.
2. **The client needs a child it can wait on.** `ensure_runner_pid` reads `child.id()` and `child.try_wait()` (for the
   early-exit report of ADR 0146 decision 2, with the exit code), and hands the child to `keep_started`, which keeps it
   in a `static Mutex<Vec<Child>>` (so the type must be `Send`). std's `Child` cannot be made from a process handle. So
   the Windows start returns its own type, `Started`, with the same two methods; on Unix `Started` is std's `Child`.
3. **The standard handles must be named.** A handle list holds raw handles, and std's `Stdio` hides its handle. So the
   start takes its output as a small enum, `sys::Stream` (`Null`, `File(File)`, `Caller`), which on Unix becomes the same
   `Stdio` as before (`Stdio::null()`, `Stdio::from(file)`, `Stdio::inherit()`).
4. **Handles std makes are not inheritable.** A `File` that std opens and a `try_clone` of it are not inheritable
   (std's spawn makes inheritable duplicates itself, lines 345-358). A handle in the list must be inheritable. A clone
   made with the safe `try_clone` (or `try_clone_to_owned` of a borrowed handle) and then marked inheritable with
   `SetHandleInformation` needs one Win32 call; `DuplicateHandle` would need two (`DuplicateHandle` and the current
   process's handle). So the brief's list gains `SetHandleInformation`.
5. **`CloseHandle` through std.** The returned process and thread handles are taken into std's `OwnedHandle`
   (`from_raw_handle`, an unsafe std function), whose `Drop` calls `CloseHandle`, and which is `Send`. A handle type of
   this module's own with `CloseHandle` declared by hand would need an `unsafe impl Send` to sit in `STARTED`. So
   `CloseHandle` is not declared here; std calls it. A deviation from the brief's list, registered here.
6. **Waiting needs two more calls.** `try_wait` needs `WaitForSingleObject` and `GetExitCodeProcess` (as std's own,
   lines 745-758). The brief's list gains both.

## Design

### The module

`crates/rcfd-runner/src/sys/win_start.rs`, declared in `sys.rs` as `#[cfg(windows)] mod win_start;` (a child module of
`sys`, so `lib.rs` is unchanged). Its first line after the module doc is `#![allow(unsafe_code)]`, the only allow of the
crate. Every `unsafe` block carries a `// SAFETY:` comment naming the invariant it relies on (clippy's
`undocumented_unsafe_blocks` is set to `deny`, as in `rcfd-gpu`).

**The unsafe surface, whole:**

* One `extern "system"` block, `#[link(name = "kernel32")]`, declaring by hand exactly these seven functions, with the
  signatures of std's `windows_sys.rs` (lines cited above): `InitializeProcThreadAttributeList`,
  `UpdateProcThreadAttribute`, `DeleteProcThreadAttributeList`, `CreateProcessW`, `SetHandleInformation`,
  `WaitForSingleObject`, `GetExitCodeProcess`. The structures `STARTUPINFOW`, `STARTUPINFOEXW` and
  `PROCESS_INFORMATION` are declared `#[repr(C)]` with std's field order and types.
* Calls of those functions, and `OwnedHandle::from_raw_handle` for the two handles `CreateProcessW` returns. Nothing
  else is unsafe; no `unsafe fn`, `unsafe impl` or `unsafe trait` is defined.

**The start**, `win_start::spawn(exe, args, flags, stdout, stderr, env) -> io::Result<Started>`:

1. **The handles.** stdin: the null device, `OpenOptions` read and write on `NUL`. stdout and stderr from `Stream`:
   `Null` opens `NUL` (write); `File(f)` uses `f`; `Caller` uses this process's own stdout or stderr
   (`io::stdout().as_raw_handle()`), or `NUL` when it is null (no such handle; std would pass null, which a handle list
   cannot hold). Each of the three is cloned (`try_clone`, `try_clone_to_owned`), and the clone is marked inheritable
   (`SetHandleInformation(h, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT)`). The three clones are distinct handles. Nothing
   else of this process is marked or touched.
2. **The list.** `InitializeProcThreadAttributeList(null, 1, 0, &size)` for the size (it fails with
   `ERROR_INSUFFICIENT_BUFFER`, as expected), a buffer of `size` bytes aligned to 8 (a `Vec<u64>`), then
   `InitializeProcThreadAttributeList(buf, 1, 0, &size)`, then `UpdateProcThreadAttribute(buf, 0,
   PROC_THREAD_ATTRIBUTE_HANDLE_LIST, handles.as_ptr(), 3 * size_of::<HANDLE>(), null, null)` with the three clones.
   A guard calls `DeleteProcThreadAttributeList` when the start returns, on every path after a successful initialise.
3. **The start-up information.** `STARTUPINFOEXW`, zeroed, `cb = size_of::<STARTUPINFOEXW>()`, `dwFlags =
   STARTF_USESTDHANDLES`, `hStdInput`, `hStdOutput`, `hStdError` the three clones, `lpAttributeList` the list.
4. **The flags** are the present start's, from `detached_command(exe, args).1` (`DETACHED_PROCESS |
   CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW`, set in one place as now), with `EXTENDED_STARTUPINFO_PRESENT |
   CREATE_UNICODE_ENVIRONMENT` added (std adds the second always).
5. **`CreateProcessW`** with: the application name (below), the command line (design Q, NUL-terminated, a mutable
   buffer), no security attributes, `bInheritHandles = TRUE` (only the listed handles are inherited), the flags, the
   environment block (below), no current directory (inherited, as std with none set), the start-up information and a
   `PROCESS_INFORMATION`. On failure: `io::Error::last_os_error()`.
6. **After it**: the two returned handles are owned (`OwnedHandle`); the thread handle is dropped at once; the three
   clones are dropped (closed) when the start returns. `Started { process: OwnedHandle, pid: dwProcessId }`.

`Started::id()` is the pid; `Started::try_wait()` is std's: `WaitForSingleObject(h, 0)`; `WAIT_TIMEOUT` is `Ok(None)`;
`WAIT_OBJECT_0` then `GetExitCodeProcess` and `ExitStatus::from_raw(code)`; anything else `last_os_error`. Its `Drop` is
`OwnedHandle`'s: the handle is closed and the process is not killed (as std's `Child`).

**The application name**, as std's `resolve_exe` for the forms the runner uses: a path with a folder is used as given
when it ends in `.exe` (any case); otherwise `<path>.exe` when that file exists, else the path as given. A bare file name
is looked for in this executable's folder, then in each folder of `PATH`, with `.exe` added when it has no extension;
not found is `NotFound`. std also looks in the Windows system folders before `PATH`; that step is left out (the runner is
never there).

**The environment block**: this process's variables (`env::vars_os`), with the changes applied (`Some` sets, `None`
removes; names compared without ASCII case), ordered by the ASCII-uppercased UTF-16 name, each `name=value\0`, then a
final `\0` (std's `make_envp`). A NUL inside a name, value, program or argument is an `InvalidInput` error, as std's
`ensure_no_nuls`.

### Q: the command line

`sys::windows_command_line(program: &str, args: &[String]) -> String`, plain safe code compiled on every platform (so its
test runs everywhere), std's `make_command_line` and `append_arg` (`Quote::Auto`) restated: `"` + program + `"`; then for
each argument a space and the argument, which is put in quotes when it is empty or contains a space or a tab; inside it,
a run of n backslashes followed by `"` becomes 2n+1 backslashes and `"`; at the end of a quoted argument a run of n
backslashes becomes 2n; other backslashes are kept as they are. The module encodes the line as UTF-16. A program path
that is not valid Unicode is an `InvalidInput` error (std would accept it; the runner's paths come from `current_exe`
and are Unicode in every set-up of the repository).

Expected lines, derived by hand from those rules before any code (program `C:\x y\r.exe`; each row's arguments after the
program; the line shown after the program's quoted part):

| Case | Argument | Expected text |
|---|---|---|
| Q1.1 | none | (nothing) |
| Q1.2 | `serve`, `--project`, `C:\p q\r` | ` serve --project "C:\p q\r"` |
| Q1.3 | the empty string | ` ""` |
| Q1.4 | `a"b` | ` a\"b` |
| Q1.5 | `a\\"b` (two backslashes) | ` a\\\\\"b` (five) |
| Q1.6 | `a b\` | ` "a b\\"` |
| Q1.7 | `t`, tab, `h` | ` "t` tab `h"` |
| Q1.8 | `a\b` | ` a\b` |
| Q1.9 | `ü ñ` | ` "ü ñ"` |
| Q1.10 | `\\s\share\` | ` \\s\share\` |
| Q1.11 | `x "y z" \` | ` "x \"y z\" \\"` |

### Where it is called

`sys::spawn_detached_env` (the one start site, finding 1): on Windows it calls `win_start::spawn` with the flags of
`detached_command`; elsewhere it builds the same `Command` as now (the `Stream`s mapped to the same `Stdio`s, finding
3). `spawn_detached` and `spawn_detached_env` return `io::Result<Started>`; `keep_started` and `STARTED` take `Started`.
`detached_command` stays as it is (F17 and N4 (b) read it; `runner_wfix` and `runner_stdio_w48l` spawn it). In
`client.rs`, `StartOutput` holds `sys::Stream` and `start_output` builds `Stream::Caller`, `Stream::Null` or
`Stream::File` (the same file opened as now, and its `try_clone`); the rest of `ensure_runner_pid` is unchanged, and its
"shortcut (Windows)" comment and `spawn_detached`'s doc are corrected. No default changes: the runner gets the same
arguments, flags, environment and output.

### The lint

`crates/rcfd-runner/Cargo.toml`: `[lints] workspace = true` is replaced by `[lints.rust]` and `[lints.clippy]` tables
that copy every workspace entry (`missing_docs = "warn"`; `all = { level = "warn", priority = -1 }`,
`needless_range_loop = "allow"`, `too_many_arguments = "allow"`), with `unsafe_code = "deny"` in place of `forbid`, and
`undocumented_unsafe_blocks = "deny"` added (as `rcfd-gpu`), with a comment naming this ADR and ADR 0038 D2. The
workspace's `forbid` is unchanged.

## Checks (rule 14)

| Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|
| H1 (clause a): a parent `rcfd-runner ensure --project p` (the default output, `runner.log`) with stdin null and stdout, stderr piped (ADR 0146's capture harness) starts a runner and exits 0; both pipes reach EOF after its exit, and at the return the runner lives (lock held, `runner.json`'s pid alive as `rcfd-runner`) | both EOFs at most 3.0 s after the parent's exit; runner alive at the return | F-997 acceptance (time registered here), the limit of ADR 0829 A1 and ADR 0146 C1 | 0.05 s | 60 | code verification |
| H1c (control, before): H1 on the commit that adds the tests and changes no library code | held at 3.0 s on Windows (H1 fails) | ADR 0829 A1, ADR 0146 C1c | held | | code verification |
| H2 (the listed handles reach the runner): the same with `ensure --stdout` (the runner is given the caller's stdout and stderr) | stdout still pending 3.0 s after the parent's exit; both EOFs at most 5.0 s after the teardown's shutdown request | ADR 0146 C1 control | held; 0.1 s | 50 | code verification |
| Q1 (all platforms): `sys::windows_command_line` on the cases of design Q | equal to the expected text, each case | std `append_arg`, `make_command_line` (lines cited) | equal | | code verification |
| Q2 (Windows): this test binary started through `sys::spawn_detached_env` (stdout, stderr files) and through std's `Command`, each with the arguments of Q1.3-Q1.11 after its own filter arguments; a helper test in it writes its `env::args_os()` to the file named by an environment variable set through the start's `env` | the two lists equal each other and the inputs; the started helper's exit read through `Started::try_wait` is 0 within 30 s | std's quoting (the brief) | equal; 0 | | code verification |
| U1 (all platforms): a scan of `crates/rcfd-runner/src` and `tests` | the word `unsafe` in code (not in comments or strings) only in `src/sys/win_start.rs`; `allow(unsafe_code)` only there, once, as `#![allow(unsafe_code)]`; its `extern "system"` block declares exactly the seven registered functions; each `unsafe` block there has a `// SAFETY:` comment on the line before or the lines just above; `Cargo.toml` has no `workspace = true` under `[lints]`, has `unsafe_code = "deny"`, and every other entry of the root `[workspace.lints]` with the same value. Negative control in the test: the scanner finds an `unsafe` block in a sample text | the design | as stated | | code verification |
| U2 (run once, scratch copy): an empty `unsafe {}` block added to `sys::pid_alive` | `cargo build -p rcfd-runner --release` fails, naming the lint `unsafe_code` | the design (rule 5) | fails | | code verification |
| C (clause c): `cargo test -p rcfd-runner --release --lib` and the files that start a runner: `gone_f997` (B1, B2), `native_start_w48i`, `started_by_qrl2`, `zombie_w48i`, `output_w48l`, `runner_w47b`, `runner_wfix`, `contract_w48a`, `cancel_held_f262`, `config_adr0733`, `continue_f287`, `residuals_correctors_w48z`, `run_records_adr0734`, `sites_adr0739`; and `no_window_scan` (the F17 scan); their ignored tests stay ignored | all pass | F-997 acceptance | pass | | unchanged default output |

Reported, not in the decision: ADR 0829's A1 and ADR 0146's C1, each run once after the change with `--ignored --exact`
(predicted: both pass on Windows; they stay ignored records, question 1).

H1 and H2 are in the new file `crates/rcfd-runner/tests/handles_f997.rs`, which uses only what exists before the change
(the CLI, the capture harness, `sys::lock_held`, `sys::pid_alive`, `sys::kill`), so H1c runs the same file on the commit
before the change; Q1, Q2 and U1 are in the new file `crates/rcfd-runner/tests/start_f997.rs`, written with the code.
Every test that starts a runner ends it in a `Drop` guard that runs when the test fails too (`gone_f997.rs`'s pattern: a
shutdown request, a kill of the recorded pid if it still lives after 10 s, the folder's removal). All runs release,
`--test-threads 1` for the runner files, once each; Windows 11, this host.

### Negative controls and mutations (rule 16)

Each run once on a scratch copy (`git archive` of the head) with its own target folder in the scratch folder; only the
named catching tests are run:

* M1, a handle left out of the list: the list holds stdin and stderr only (stdout's clone still in `hStdOutput`).
  Expected caught by H2 (stdout released at once).
* M2, the attribute not set: `UpdateProcThreadAttribute` not called (the list initialised and passed empty). Expected
  caught by H1 (held at 3.0 s).
* M3, the handle list not inherited: `bInheritHandles = FALSE`. Expected caught by H2 (released) and by `output_w48l`'s
  E1 (the runner's line missing from `runner.log`), or by H1's set-up if `CreateProcessW` refuses the call.
* M4, the quoting changed: an argument with a space or a tab is not put in quotes. Expected caught by Q1 and Q2.
* M5 is U2.

M4 is committed as `crates/rcfd-runner/tests/start_f997.mutation.patch`, with the first line
`# expect-fail: cargo test -p rcfd-runner --release --target-dir target/mutation --test start_f997 q1_` (it fails on
every platform).

Also run after the code: `cargo fmt -p rcfd-runner --check`, `cargo clippy -p rcfd-runner --all-targets -- -D
warnings`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` on
`docs/roadmap/proposals/0865-F-997.json`, `python scripts/process_report.py --check`, and that every committed
`*.mutation.patch` still applies (`git apply --check`).

## Size

Size (agent): done; 0; 1; 1; 120000

## Decision rule

Done for F-997 if H1 holds on Windows (both EOFs within 3.0 s of the parent's exit while the runner lives) with H1c
holding the pipe, H2, Q1, Q2 and U1 pass, U2 fails to build as required, C passes (every existing runner test), and M1-M4
are each caught. Partial otherwise.

## Not covered

* Linux and macOS: their code is unchanged in behaviour (the `Stream` to `Stdio` mapping of finding 3, `Started` is
  `Child`); no Linux or macOS run here (the Linux target's std is not installed on this host); H1, H2, Q1 and U1 run
  there in the lead's CI.
* The race std guards with its private lock: between the marking of the three clones as inheritable and
  `CreateProcessW`, a spawn on another thread of the same process through std (which inherits every inheritable handle)
  would also get those clones (a log file, `NUL`, or for `Caller` the caller's own stream). The window is a few
  microseconds; the clones are closed right after the start.
* `rcfd-mcp`'s C2 (ADR 0146) and the Studio: the same start function (finding 1); not run (`rcfd-mcp` is not touched).
* The solvers the runner starts: they inherit the runner's handles, which are now its own files and its standard
  streams only.
* Unix descriptors of 3 or more that a caller left without close-on-exec (ADR 0829 finding 2).

## Open questions for the maintainer

1. **The three Windows known misses this change should turn** (ADR 0829's A1, ADR 0146's C1 in `output_w48l.rs` and
   C2 in `crates/rcfd-mcp/tests/runner_stdio_w48l.rs`): they stay ignored on Windows, because rule 2 forbids editing
   existing tests and ignored records. Options: (a) keep them as ignored records; H1 and H2 carry the check on every
   platform; (b) an amendment of ADR 0146 and ADR 0829 that removes their Windows ignore, made by the lead with the
   maintainer's word; (c) a new non-ignored C2 twin in `rcfd-mcp` under a new registration. **Recommendation:** (a),
   with (c) if the run tools' path through `rcfd-mcp` should have its own Windows check.

## Addendum 1: results (2026-11-29)

Commits after the registration (dbb5d984): 05314197, the tests H1 and H2 (`crates/rcfd-runner/tests/handles_f997.rs`)
with no library code changed, on which H1c ran; 1da9e7ca, the code (`crates/rcfd-runner/src/sys/win_start.rs`, the
start calls in `sys.rs` and `client.rs`, the lint table in `crates/rcfd-runner/Cargo.toml`) and the tests Q1, Q2 and U1
(`crates/rcfd-runner/tests/start_f997.rs`); 55df784f, the committed mutation M4 (`start_f997.mutation.patch`). Windows 11,
rustc 1.99.0, release profile, `--test-threads 1`, every check run once; the registered runs and the mutations did not
overlap.

### Checks

| Check | Limit | Measured | Met |
|---|---|---|---|
| H1 | both EOFs at most 3.0 s after the parent's exit; runner alive at the return | `ensure` exit 0 at 0.154 s; stdout and stderr EOF 0.0 s after the exit (10 ms polling); lock held, runner 31284 alive | met |
| H1c (on 05314197) | held at 3.0 s | `ensure` exit 0 at 0.122 s; both EOFs still pending at 3.0 s (lock held, runner alive); stdout EOF 0.34 s after the teardown's shutdown request | met (the control holds the pipe) |
| H2 | stdout pending 3.0 s after the exit; both EOFs at most 5.0 s after the shutdown request | pending at 3.0 s (runner 10172 alive); EOFs 0.215 s and 0.215 s after the request | met |
| Q1 | each of the 11 lines equal to the expected text | 11 of 11 equal | met |
| Q2 | the arguments read through the start equal std's and the inputs; exit 0 through `Started::try_wait` within 30 s | 13 of 13 arguments equal both; exit 0 after 0.021 s | met |
| U1 | the registered surface alone | 39 files; the word outside the module: none; one `#![allow(unsafe_code)]`, in the module (line 11); declared exactly the seven functions; 9 blocks, none undocumented; lint entries wrong: none | met |
| U2 (scratch copy) | the build fails naming `unsafe_code` | `cargo build -p rcfd-runner --release` exit 101: "error: usage of an `unsafe` block" at `sys.rs:136`, "requested on the command line with `-D unsafe-code`" | met |
| C | `--lib` and the 15 named files pass; ignored tests stay ignored | `--lib` 37 passed, 1 ignored; `cancel_held_f262` 1; `config_adr0733` 5; `continue_f287` 1, 1 ignored; `contract_w48a` 2; `gone_f997` 2 (B1, B2), 1 ignored (A1); `native_start_w48i` 3; `no_window_scan` 1; `output_w48l` 8, 1 ignored (C1); `residuals_correctors_w48z` 1; `run_records_adr0734` 2; `runner_w47b` 13, 1 ignored (S5); `runner_wfix` 6; `sites_adr0739` 8 (its ninth test is Unix only); `started_by_qrl2` 6; `zombie_w48i` 1 | met |

Reported, not in the decision: ADR 0829's A1 with `--ignored --exact` passed (stdout EOF 0.0 s after the exit, runner
38184 alive, lock held); ADR 0146's C1 with `--ignored --exact` passed (returned 0.065 s after the start, runner 39000
alive). Both stay ignored records (question 1).

Also: `cargo clippy -p rcfd-runner --all-targets -- -D warnings` clean (run on the tree committed as 1da9e7ca);
`cargo fmt -p rcfd-runner --check` clean; every committed `*.mutation.patch` (114, and the new one) applies with
`git apply --check`; no `rcfd-runner` of this work's target folders was left running after the runs.

### Mutations

| Mutation | Caught by |
|---|---|
| M1 stdout's handle left out of the list | H2 (stdout released: not pending at 3.0 s) |
| M2 the attribute not set | H1 (both EOFs pending at 3.0 s) |
| M3 `bInheritHandles = FALSE` | `CreateProcessW` refused the call ("The parameter is incorrect", os error 87): H2's set-up (`ensure --stdout` exit 1) and `output_w48l` E1 (no exit code in the message) |
| M4 the quoting changed (no quotes for a space or a tab) | Q1 (5 of 11 lines wrong) and Q2 (the arguments split at the spaces); committed as `start_f997.mutation.patch` |
| U2 an `unsafe` block in `sys.rs` | the build (above) |

### Deviations

1. Before the registration's commit, the link check (`docs_site`) was first started under a shell `timeout` of 115 s,
   which stopped this work's own build before any test ran (exit 143). It was run again in the background and passed
   (2 passed); that run is a pre-commit link check, not one of the registered runs.
2. M3 was caught through `CreateProcessW`'s refusal, the alternative the registration named, not through a started runner
   without its handles.

### Not run

Linux and macOS (the Linux target's std is not installed here); `rcfd-mcp`'s C2; the Studio; `npm test` (no Studio
file).

### Size

Size (agent, actual): done; 0; 1; 1; 150000

### Decision

By the registered rule: **done**. H1 holds on Windows (EOF 0.0 s after the parent's exit, the runner alive) and H1c held
the pipe on the code before the change; H2, Q1, Q2 and U1 pass; U2 fails to build as required; every existing runner
test of C passes; M1-M4 are each caught.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 0865, 2026-11-29, done: on Windows a runner is now started by CreateProcessW with a handle list of its three standard handles only, in one reviewed unsafe module (rcfd-runner src/sys/win_start.rs, the crate's lint table copied with unsafe_code deny), so a capturing parent of rcfd-runner ensure reaches EOF 0.0 s after its exit while the runner lives (H1; held at 3.0 s on the code before, H1c); every existing runner test passes and 4 of 4 mutations are caught, one committed.

## Answers of the maintainer (2026-11-29), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

1. Q1: option (a). ADR 0829 A1 and ADR 0146 C1 and C2 stay ignored records; H1 and H2 carry the check.

The lead read `crates/rcfd-runner/src/sys/win_start.rs` before the merge. One residual is noted, not a blocker: std's own
spawns take a lock this module cannot take, so a `Command::spawn` on another thread of the same process in the moment
between the three clones being marked inheritable and `CreateProcessW` could inherit those clones (no other handle).
The first push stopped on `errors_catalogue_adr0730`: `ERROR_INSUFFICIENT_BUFFER` was an `i32` constant, which that scan
reads as a runner exit code. The lead made it a `u32` in the merge commit, outside every unsafe block; the push passed.
Merged at 22a47924 and pushed at 45336896.
