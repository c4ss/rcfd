#!/usr/bin/env python3
"""One temporary root per run, deleted at its end, and a gate that fails when a run left something in Temp (ADR 1602, F-1471).

    python scripts/run_root.py run [--timeout S] [--min-free-gb G] [--keep GLOB] [--lane NAME] [--docker] -- COMMAND ...
    python scripts/run_root.py sweep
    python scripts/run_root.py begin [--lane NAME] [--min-free-gb G]
    python scripts/run_root.py end [--lane NAME]

run    makes Temp/rcfd-runs/<id>, gives it to COMMAND as TEMP, TMP and TMPDIR, and deletes it when COMMAND has ended, failed,
       run out of time or been cancelled, after stopping what the run started. Then the gate: a new entry of Temp with one of the
       project's names (OWN) fails the run, and the test that made it is named. Exit status: COMMAND's; 124 out of time;
       for a COMMAND that passed 121 too little space (it did not start), 122 something left in Temp, 123 something of the
       root is not deleted. Inside another run it only starts COMMAND.
sweep  deletes the roots whose owner no longer runs. run, begin and end do it too.
begin, end  the same gate around one iteration of the loop or an agent's work: begin lists Temp, end compares and fails.

A clone with work that is nowhere else is kept and reported, unless a file .rcfd-throwaway lies in it or above it in the root.
After a failure run.log and what --keep names (files, or folders with all in them) go to %LOCALAPPDATA%/rcfd-artifacts (RCFD_RUN_ARTIFACTS), 7 days and 5 GB at most.
Nothing is ever stopped or deleted by its name, but for the cache volumes of CACHES. Python 3.9 standard library only.
"""
import argparse
import errno
import glob
import itertools
import json
import os
import re
import secrets
import shutil
import signal
import stat
import subprocess
import sys
import tempfile
import threading
import time

WIN = os.name == "nt"
ROOTS, OWNER, LOG, TESTS, DOCKER_NOTE, THROWAWAY = "rcfd-runs", "owner.json", "run.log", "tests.tsv", "docker-used", ".rcfd-throwaway"
FILES = {OWNER, LOG, TESTS, DOCKER_NOTE}  # the module's own files in a root
NO_SPACE, LEFT, KEPT, TIMEOUT = 121, 122, 123, 124
GB = 10**9
MIN_FREE_GB = 0.0 if os.environ.get("GITHUB_ACTIONS") == "true" else 50.0  # a hosted machine is thrown away after the job
NO_OWNER_S = 600  # a root without owner.json is being made, or its maker died
PLAYWRIGHT = re.compile(r"[^\s-]+ +\d+ \[\w+\] ")  # a line of its list reporter; a skipped test has a dash
SLACK = 0.05  # seconds between the clocks of a file and of a line of output that passes through a pipe
KEEP_DAYS, KEEP_BYTES, KEEP_FILE = 7, 5 * GB, 20 * 10**6
# The names the project's code gives to entries of the temporary folder. test_run_root.py finds a name that is missing here.
OWN = re.compile(r"rcfd|apply_proposals|gate[_-]|pr_check|mutants-|adr_|[fw]\d{2,4}[a-z]?[_-]|channel_les_|elsewhere\.toml")
NOT_OURS = {ROOTS, "rcfd-canvas"}  # rcfd-canvas: the pictures of the Studio's own canvas
# Docker's named caches and their limits in GB; over it, one that no container uses is removed at the next --docker start.
CACHES = {"rcfd-studio-linux-target": 40, "rcfd-studio-linux-registry": 5, "rcfd-studio-linux-dl": 5,
          "rcfd-examples-target": 40, "rcfd-examples-cargo-registry": 5}


def say(text):
    print(f"run_root: {text}", file=sys.stderr, flush=True)


def temp_folder():
    """The user's Temp folder, also when TEMP points elsewhere; RCFD_RUN_TEMP is for the tests of this module."""
    if os.environ.get("RCFD_RUN_TEMP"):
        return os.environ["RCFD_RUN_TEMP"]
    now, own = tempfile.gettempdir(), os.path.join(os.environ.get("LOCALAPPDATA", ""), "Temp")
    return own if WIN and os.path.isdir(own) and not os.path.samefile(own, now) else now


def artifacts_folder():
    base = os.environ.get("LOCALAPPDATA") or os.path.join(os.path.expanduser("~"), ".cache")
    return os.environ.get("RCFD_RUN_ARTIFACTS") or os.path.join(base, "rcfd-artifacts")


# ---------------------------------------------------------------- processes


def kernel32():
    import ctypes
    k = ctypes.WinDLL("kernel32", use_last_error=True)
    k.OpenProcess.restype = k.CreateJobObjectW.restype = ctypes.c_void_p
    return ctypes, k


def process_start(pid):
    """When the process began, as a text to compare; None when no such process runs, "?" when that cannot be told."""
    if WIN:
        ctypes, k = kernel32()
        h = ctypes.c_void_p(k.OpenProcess(0x1000, False, pid))  # PROCESS_QUERY_LIMITED_INFORMATION
        if not h:
            return None if ctypes.get_last_error() == 87 else "?"  # ERROR_INVALID_PARAMETER: no such process
        code, t = ctypes.c_ulong(), [ctypes.c_ulonglong() for _ in range(4)]
        ok = k.GetExitCodeProcess(h, ctypes.byref(code)) and k.GetProcessTimes(h, *map(ctypes.byref, t))
        k.CloseHandle(h)
        return "?" if not ok else str(t[0].value) if code.value == 259 else None  # STILL_ACTIVE
    if os.path.isdir("/proc/self"):
        try:
            with open(f"/proc/{pid}/stat", encoding="utf-8", errors="replace") as fh:
                f = fh.read().rsplit(")", 1)[1].split()
            with open("/proc/sys/kernel/random/boot_id", encoding="utf-8") as fh:
                return None if f[0] in "ZX" else f"{f[19]}@{fh.read().strip()}"
        except (FileNotFoundError, ProcessLookupError):
            return None
    return subprocess.run(["ps", "-o", "lstart=", "-p", str(pid)], capture_output=True, text=True).stdout.strip() or None


def users(root):
    """Linux: the processes whose environment names this root; a test in a session of its own is one of them."""
    out, want = [], b"RCFD_RUN_ROOT=" + os.fsencode(root)
    for pid in filter(str.isdigit, os.listdir("/proc") if os.path.isdir("/proc/self") else []):
        try:
            with open(f"/proc/{pid}/environ", "rb") as fh:
                if int(pid) != os.getpid() and want in fh.read().split(b"\0"):
                    out.append(int(pid))
        except OSError:
            pass  # it ended, or it is another user's
    return out


class Processes:
    """What a run starts, to stop exactly that. Windows: a job object that ends its processes when this one dies."""

    def __init__(self, root):
        self.root, self.p, self.job = root, None, None
        if WIN:
            ctypes, k = kernel32()
            self.job = ctypes.c_void_p(k.CreateJobObjectW(None, None))
            info = (ctypes.c_ulonglong * 18)()  # JOBOBJECT_EXTENDED_LIMIT_INFORMATION, 144 bytes on 64-bit Windows
            info[2] = 0x2000  # LimitFlags = KILL_ON_JOB_CLOSE
            if not self.job or not k.SetInformationJobObject(self.job, 9, info, ctypes.sizeof(info)):
                raise ctypes.WinError(ctypes.get_last_error())

    def start(self, cmd, env):
        cmd = [shutil.which(cmd[0]) or cmd[0], *cmd[1:]]
        kw = {"creationflags": 0x4} if WIN else {"start_new_session": True}  # CREATE_SUSPENDED
        self.p = subprocess.Popen(cmd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, **kw)
        if WIN:
            ctypes, k = kernel32()
            h = ctypes.c_void_p(int(self.p._handle))
            if not k.AssignProcessToJobObject(self.job, h):
                error = ctypes.WinError(ctypes.get_last_error())
                self.p.kill()
                raise error
            ctypes.windll.ntdll.NtResumeProcess(h)
        return self.p

    def alive(self):
        if WIN:
            ctypes, k = kernel32()
            info = (ctypes.c_ulong * 12)()  # JOBOBJECT_BASIC_ACCOUNTING_INFORMATION
            k.QueryInformationJobObject(self.job, 1, info, ctypes.sizeof(info), None)
            return info[10]  # ActiveProcesses
        return len(users(self.root))

    def stop(self):
        """Stops what still runs of this run and waits until it is gone; returns how many that were."""
        n, until = self.alive(), time.monotonic() + 15
        while True:
            if WIN:
                kernel32()[1].TerminateJobObject(self.job, 1)
            else:
                for kill, pid in [(os.killpg, self.p.pid)] * bool(self.p) + [(os.kill, u) for u in users(self.root)]:
                    try:
                        kill(pid, signal.SIGKILL)
                    except (ProcessLookupError, PermissionError):
                        pass  # it has ended
            if self.p:
                self.p.poll()
            if not self.alive() or time.monotonic() > until:
                break
            time.sleep(0.05)
        if WIN:
            kernel32()[1].CloseHandle(self.job)
        return n


# ---------------------------------------------------------------- deletion


def is_link(path):
    st = os.lstat(path)
    return stat.S_ISLNK(st.st_mode) or bool(getattr(st, "st_file_attributes", 0) & 0x400)  # a junction: REPARSE_POINT


def long_path(path):
    path = os.path.abspath(path)
    return "\\\\?\\" + path if WIN and not path.startswith("\\\\") else path


def remove_tree(path, patience=5.0):
    """Deletes a folder. Git's objects are read-only, which stops shutil.rmtree on Windows: the flag is cleared and the step
    repeated, for `patience` seconds in all where a program still holds a file. Follows no link. What has gone already is no
    fault; what stays is an OSError at the end, after the rest is deleted."""
    path = long_path(path)
    if not os.path.lexists(path):
        return
    if is_link(path):
        return os.rmdir(path) if WIN and os.path.isdir(path) else os.unlink(path)
    left, until = [], [None]

    def again(fn, p, exc):
        until[0] = until[0] or time.monotonic() + patience
        while not isinstance(exc, FileNotFoundError):  # gone already
            try:
                folder = os.path.isdir(p) and not is_link(p)
                os.chmod(p, stat.S_IRWXU if folder else stat.S_IWRITE | stat.S_IREAD)
                if not WIN:
                    os.chmod(os.path.dirname(p), stat.S_IRWXU)
                if not folder:
                    os.unlink(p)
                elif fn is os.rmdir:
                    os.rmdir(p)
                else:
                    shutil.rmtree(p)  # it could not be read before
                return
            except FileNotFoundError:
                return
            except OSError as e:
                exc = e
                if time.monotonic() > until[0] or left and e.errno in (errno.ENOTEMPTY, errno.EEXIST):
                    left.append(f"{p}: {e.strerror}")
                    return
            time.sleep(0.1)

    if sys.version_info >= (3, 12):
        shutil.rmtree(path, onexc=again)
    else:
        shutil.rmtree(path, onerror=lambda fn, p, info: again(fn, p, info[1]))
    if left and os.path.lexists(path):
        raise OSError(f"{path} is not deleted, {len(left)} entries stay; the first: {left[0]}")


def git(repo, *args):
    env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
    env.update(GIT_CEILING_DIRECTORIES=os.path.dirname(repo), GIT_OPTIONAL_LOCKS="0")
    return subprocess.run(["git", "-c", "safe.directory=*", "-C", repo, *args], env=env, capture_output=True, text=True,
                          encoding="utf-8", errors="replace", timeout=120)


def within(path, root):
    path, root = (os.path.normcase(os.path.realpath(p)) for p in (path, root))
    return path.startswith(root + os.sep)


def unsaved_work(repo, root):
    """Why the git repository `repo` in the root must stay, or None. One without a remote outside the root is a test's own."""
    dot = os.path.join(repo, ".git")
    if os.path.isdir(dot) and not os.path.isfile(os.path.join(dot, "HEAD")):
        return None  # the rest of a deletion that stopped
    try:
        remotes = git(repo, "config", "--get-regexp", r"^remote\..*\.url$")
        if remotes.returncode > 1:
            return "git cannot read it: " + remotes.stderr.strip()[:200]
        urls = [re.sub(r"^file://(/(?=\w:))?", "", ln.split(" ", 1)[-1]) for ln in remotes.stdout.splitlines()]
        if not any(re.match(r"[^/\\]{2,}:", u) or not within(os.path.join(repo, u), root) for u in urls):  # host: or scheme:
            return None
        status = git(repo, "status", "--porcelain")
        if status.returncode or status.stdout.strip():
            return "uncommitted changes" if not status.returncode else "git cannot read its state"
        if os.path.isfile(dot):
            return None  # a linked worktree: its commits lie in the repository it belongs to
        if git(repo, "rev-parse", "-q", "--verify", "refs/stash").returncode == 0:
            return "a stash"
        head = ["HEAD"] if git(repo, "rev-parse", "-q", "--verify", "HEAD").returncode == 0 else []
        ahead = git(repo, "rev-list", "-n1", *head, "--branches", "--not", "--remotes")
        return "commits on no remote branch" if ahead.returncode or ahead.stdout.strip() else None
    except (OSError, subprocess.SubprocessError) as e:
        return f"git cannot read it: {e}"


def unsaved(root):
    out = []
    for base, dirs, files in os.walk(root):
        if THROWAWAY in files:
            dirs[:] = []
            continue
        if ".git" in dirs or ".git" in files:
            why = unsaved_work(base, root)
            out += [f"{base} is kept: {why}"] if why else []
        dirs[:] = [d for d in dirs if d != ".git" and not is_link(os.path.join(base, d))]
    return out


def clear(root):
    """Deletes a root whose processes have ended, with its containers and volumes; returns what stays, and why."""
    try:
        left = docker_clean(root) or unsaved(root)
        if not left:
            remove_tree(root)
        return left
    except OSError as e:
        return [str(e)]


# ---------------------------------------------------------------- roots


def make_root(temp, cmd, lane):
    while True:
        run_id = secrets.token_hex(4)
        root = os.path.join(temp, ROOTS, run_id)
        try:
            os.makedirs(root)
            break
        except FileExistsError:
            pass
    with open(os.path.join(root, OWNER), "w", encoding="utf-8") as fh:
        json.dump({"pid": os.getpid(), "start": process_start(os.getpid()), "began": time.time(), "lane": lane, "command": cmd}, fh)
    return root, run_id


def is_active(root):
    """Whether the root's owner still runs. A process id alone does not say so: Windows gives it out again."""
    try:
        with open(os.path.join(root, OWNER), encoding="utf-8") as fh:
            owner = json.load(fh)
        now = process_start(int(owner["pid"]))
        return now == "?" or now is not None and now == owner["start"] or bool(users(root))
    except FileNotFoundError:
        return os.path.isdir(root) and time.time() - os.stat(root).st_mtime < NO_OWNER_S
    except (OSError, ValueError, KeyError, TypeError):
        return True  # not to be read: not to be deleted


def sweep(temp):
    """Deletes the roots whose owner no longer runs; returns the active ones."""
    base, active = os.path.join(temp, ROOTS), []
    for name in sorted(os.listdir(base)) if os.path.isdir(base) else []:
        root = os.path.join(base, name)
        if not os.path.isdir(root) or is_link(root):
            continue
        if is_active(root):
            active.append(name)
            continue
        left = clear(root)
        say(f"sweep: {name} had no owner any more, " + ("NOT deleted: " + "; ".join(left) if left else "deleted"))
    remove_base(temp)
    return active


def remove_base(temp):
    try:
        os.rmdir(os.path.join(temp, ROOTS))
    except OSError:
        pass  # another root is in it, or it is not there


def too_full(temp, min_free):
    free = shutil.disk_usage(temp).free / GB
    if free < min_free:
        say(f"not started: {free:.1f} GB free on the drive of {temp}, {min_free:g} GB are asked for")
    return free < min_free


# ---------------------------------------------------------------- the gate


def created(path):
    st = os.lstat(path)
    return getattr(st, "st_birthtime", st.st_ctime)


def note_test(name, folder, pid, start, end=None):
    """gate_test.py tells which test ran when, in which process and folder; a second line of a test completes the first."""
    with open(os.path.join(os.environ["RCFD_RUN_ROOT"], TESTS), "a", encoding="utf-8") as fh:
        fh.write(f"{folder}\t{name}\t{pid}\t{start}\t{end or ''}\n")


def slots():
    """A folder of the root for the tests' folders of one gate_test.py; None outside a run."""
    root = os.environ.get("RCFD_RUN_ROOT")
    for k in itertools.count() if root else ():
        try:
            os.mkdir(os.path.join(root, f"g{k}"))
            return f"g{k}"
        except FileExistsError:
            pass


def slot(base, number, name):
    """The variables that give a test its own temporary folder; the path stays short for the 260 characters of Windows."""
    if not base:
        return {}
    folder = os.path.join(os.environ["RCFD_RUN_ROOT"], base, str(number))
    os.mkdir(folder)
    return {"TEMP": folder, "TMP": folder, "TMPDIR": folder, "RCFD_RUN_TEST": name, "RCFD_RUN_SLOT": f"{base}/{number}"}


def read_tests(root):
    """[(folder, name, pid, start, end)] of the tests of a root; a test that did not end has the end `inf`."""
    try:
        with open(os.path.join(root, TESTS), encoding="utf-8") as fh:
            rows = [ln.rstrip("\n").split("\t") for ln in fh if ln.count("\t") == 4]
    except FileNotFoundError:
        return []
    return list({r[0]: (r[0], r[1], r[2], float(r[3]), float(r[4] or "inf")) for r in rows}.values())


def blame(path, tests, log):
    """Who made the entry: the test whose process id is in its name, else those that ran when it was made, else the output."""
    try:
        t = created(path)
    except OSError:
        return "it has gone meanwhile"
    hit = [x[1] for x in tests if x[2] in re.findall(r"\d+", os.path.basename(path)) and x[3] - 2 <= t]
    if hit:
        return f"made by {hit[-1]} (its process id is in the name)"
    hit = [x[1] for x in tests if x[3] - SLACK <= t <= x[4] + SLACK]
    if hit:
        return f"made by {hit[0]} (the only test that ran then)" if len(hit) == 1 else "candidates, they ran then: " + ", ".join(hit)
    ended = []  # Playwright prints a test when it has ended: the maker's line is the next one, not the last
    then, after = [], ""  # the line that was the last one at t, and those that began within SLACK of t: tests can be that short
    try:
        with open(log, encoding="utf-8", errors="replace") as fh:
            for ln in fh:
                at, _, text = ln.partition(" ")
                text = text.strip()[:200]
                if PLAYWRIGHT.match(text) and float(at) > t - SLACK:
                    ended.append(text)
                    if float(at) > t + SLACK:
                        break
                if after:
                    continue
                if text and float(at) <= t - SLACK:
                    then = [text]
                elif text and float(at) <= t + SLACK:
                    then.append(text)
                elif text:
                    after = text
    except (OSError, ValueError):
        pass
    if ended:
        return f"made by {ended[0]!r} (the next test that ended)" if len(ended) == 1 else f"candidates, they ended then: {ended}"
    return (f"no test is known for that time; the output then{' (candidates)' if len(then) > 1 else ''}: "
            f"{'; '.join(map(repr, then[:20])) or 'none'}; after it: {after!r}")


def compare(temp, before):
    """The new entries of Temp: (with a name of the project, the others)."""
    new = sorted(set(os.listdir(temp)) - set(before) - NOT_OURS)
    ours = [n for n in new if OWN.match(n)]
    return ours, len(new) - len(ours)


def report_inside(root, tests, log):
    """What was left inside the root goes with it; who left it is said all the same."""
    rows = []
    for folder, name, *_ in tests:
        path = os.path.join(root, *folder.split("/"))
        inner = sorted(os.listdir(path)) if os.path.isdir(path) else []
        if inner:
            rows.append((len(inner), f"{name}: {', '.join(inner[:3])}"))
    slots = {f.split("/")[0] for f, *_ in tests}
    for name in sorted(set(os.listdir(root)) - FILES - slots):
        rows.append((1, f"{name}, {blame(os.path.join(root, name), [], log)}"))
    if rows:
        say(f"{sum(n for n, _ in rows)} entries left inside the root, deleted with it; by whom ({min(len(rows), 20)} of {len(rows)}):")
        for n, text in sorted(rows, key=lambda r: -r[0])[:20]:
            say(f"  {n} x {text}")


# ---------------------------------------------------------------- evidence of a failure


def prune(base):
    """Evidence older than 7 days goes, then the oldest until 5 GB hold."""
    sizes = {}
    for name in sorted(os.listdir(base)) if os.path.isdir(base) else []:
        path = os.path.join(base, name)
        if re.fullmatch(r"\d{8}-\d{6}-[0-9a-f]{8}", name) and os.path.isdir(path):
            sizes[path] = sum(os.path.getsize(os.path.join(b, f)) for b, _, fs in os.walk(path) for f in fs)
    old = time.strftime("%Y%m%d-%H%M%S", time.localtime(time.time() - KEEP_DAYS * 86400))
    for path in list(sizes):
        if os.path.basename(path) < old or sum(sizes.values()) > KEEP_BYTES:
            remove_tree(path)
            del sizes[path]


def save_evidence(root, run_id, keep):
    base = artifacts_folder()
    prune(base)
    dest = os.path.join(base, f"{time.strftime('%Y%m%d-%H%M%S')}-{run_id}")
    for pattern in (LOG, OWNER, TESTS, *keep):
        found = glob.glob(os.path.join(glob.escape(root), pattern), recursive=True)
        found += [os.path.join(b, f) for d in found if os.path.isdir(d) for b, _, fs in os.walk(d) for f in fs]
        for path in found:
            if os.path.isfile(path) and within(path, root):
                to = os.path.join(dest, os.path.relpath(path, root))
                os.makedirs(os.path.dirname(to), exist_ok=True)
                with open(path, "rb") as src, open(to, "wb") as out:
                    src.seek(max(0, os.path.getsize(path) - KEEP_FILE))
                    out.write(src.read(KEEP_FILE))
    prune(base)
    say(f"the logs of the failure are in {dest}")


def note_run(*cells):
    """One line per run beside the evidence, by which `end` names the runs of an entry's time."""
    path = os.path.join(artifacts_folder(), "runs.tsv")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    fresh = os.path.exists(path) and os.path.getsize(path) > 10**6
    with open(path, "w" if fresh else "a", encoding="utf-8") as fh:
        fh.write("\t".join(re.sub(r"\s+", " ", str(c))[:200] for c in cells) + "\n")


# ---------------------------------------------------------------- docker


def docker(*args):
    r = subprocess.run([shutil.which("docker") or "docker", *args], capture_output=True, text=True, encoding="utf-8", errors="replace")
    if r.returncode:
        raise OSError(f"docker {' '.join(args[:3])}: {r.stderr.strip()[:300]}")
    return r.stdout


def docker_begin(root):
    """The note that this run uses Docker, and the limits of the named caches."""
    open(os.path.join(root, DOCKER_NOTE), "w").close()
    unit = {"B": 1, "kB": 1e3, "MB": 1e6, "GB": 1e9, "TB": 1e12}
    try:
        for v in json.loads(docker("system", "df", "-v", "--format", "{{json .Volumes}}")) or []:
            size = re.fullmatch(r"([\d.]+)([kMGT]?B)", v["Size"])
            gb = float(size[1]) * unit[size[2]] / GB if size else 0.0
            if gb > CACHES.get(v["Name"], float("inf")):
                if v["Links"] == "0":
                    docker("volume", "rm", v["Name"])
                say(f"cache volume {v['Name']} has {gb:.1f} GB, its limit is {CACHES[v['Name']]} GB: "
                    + ("removed" if v["Links"] == "0" else "a container uses it, it stays"))
    except (OSError, ValueError, KeyError) as e:
        say(f"the cache volumes were not checked: {e}")


def docker_clean(root):
    """Removes this run's containers and volumes, by their label; [] or what went wrong (the root then stays for the next sweep)."""
    if not os.path.exists(os.path.join(root, DOCKER_NOTE)):
        return []
    label = f"label=rcfd.run={os.path.basename(root)}"
    try:
        for ls, rm in ((("ps", "-aq"), ("rm", "-f", "-v")), (("volume", "ls", "-q"), ("volume", "rm"))):
            names = docker(*ls, "--filter", label).split()
            if names:
                docker(*rm, *names)
        return []
    except OSError as e:
        return [f"{root}: {e}"]


# ---------------------------------------------------------------- run, begin, end


def pump(src, dst, log, lock):
    """Passes a stream on as it comes and writes it to the log by lines, each with the time at which it began."""
    line, began = b"", 0.0
    for chunk in iter(lambda: os.read(src.fileno(), 65536), b""):
        try:
            dst.write(chunk)
            dst.flush()
        except OSError:
            pass  # nobody reads any more; the log still does
        for part in chunk.splitlines(keepends=True):
            began = began if line else time.time()
            line += part
            if line.endswith(b"\n"):
                with lock:
                    log.write(b"%.3f " % began + line)
                line = b""
    if line:
        with lock:
            log.write(b"%.3f " % began + line + b"\n")


def on_signals(handler):
    for name in ("SIGINT", "SIGTERM", "SIGHUP", "SIGBREAK"):
        if hasattr(signal, name) and threading.current_thread() is threading.main_thread():
            signal.signal(getattr(signal, name), handler)


def cancelled(*_):
    raise KeyboardInterrupt


def run(cmd, timeout=None, min_free=MIN_FREE_GB, keep=(), lane="", with_docker=False):
    outer = os.environ.get("RCFD_RUN_ROOT")
    env = dict(os.environ, **({"RCFD_RUN_DOCKER": "1"} if with_docker else {}))
    if outer:
        if with_docker:
            docker_begin(outer)
        try:
            return subprocess.run([shutil.which(cmd[0]) or cmd[0], *cmd[1:]], env=env, timeout=timeout).returncode
        except subprocess.TimeoutExpired:
            say(f"stopped after {timeout:g} s")
            return TIMEOUT
    temp = temp_folder()
    others = sweep(temp)
    if too_full(temp, min_free):
        return NO_SPACE
    before, t0, code, threads = os.listdir(temp), time.time(), 1, []
    on_signals(cancelled)
    root, run_id = make_root(temp, cmd, lane)
    env.update(TEMP=root, TMP=root, TMPDIR=root, RCFD_RUN_ROOT=root, RCFD_RUN_ID=run_id)
    env["_MSPDBSRV_ENDPOINT_"] = run_id  # a linker's helper of its own: the one of another build must not end with this run
    processes, log = Processes(root), open(os.path.join(root, LOG), "wb")
    try:
        if with_docker:
            docker_begin(root)
        p, lock = processes.start(cmd, env), threading.Lock()
        threads = [threading.Thread(target=pump, args=(a, b.buffer, log, lock), daemon=True)
                   for a, b in ((p.stdout, sys.stdout), (p.stderr, sys.stderr))]
        for t in threads:
            t.start()
        while True:  # in short waits: Windows does not deliver Ctrl+C within one
            try:
                code = p.wait(0.5)
                break
            except subprocess.TimeoutExpired:
                if timeout and time.time() - t0 > timeout:
                    say(f"stopped after {timeout:g} s")
                    code = TIMEOUT
                    break
    except KeyboardInterrupt:
        say("cancelled")
        code = 130
    except OSError as e:
        say(f"{cmd[0]} did not start: {e}")
        code = 127
    finally:
        on_signals(signal.SIG_IGN)
        code = finish(temp, before, others, root, run_id, processes, threads, log, code, keep, lane, cmd, t0)
        on_signals(signal.SIG_DFL)
    return code


def finish(temp, before, others, root, run_id, processes, threads, log, code, keep, lane, cmd, t0):
    """The end of every run: its processes, the gate, the evidence of a failure, the deletion. Returns the exit status."""
    n = processes.stop()
    if n:
        say(f"stopped {n} processes that the command left running")
    for t in threads:
        t.join(10)
    log.close()
    tests, path = read_tests(root), os.path.join(root, LOG)
    report_inside(root, tests, path)
    ours, foreign = compare(temp, before)
    for name in ours:
        say(f"LEFT IN TEMP: {os.path.join(temp, name)}: {blame(os.path.join(temp, name), tests, path)}")
    if ours and others:
        say(f"other runs were active and may have made them: {', '.join(others)}")
    if code or ours:
        try:
            save_evidence(root, run_id, keep)
        except OSError as e:
            say(f"the logs of the failure are not saved: {e}")
    kept = clear(root)
    for line in kept:
        say(f"NOT DELETED: {line}")
    remove_base(temp)
    code = code or (LEFT if ours else KEPT if kept else 0)
    note_run(t0, time.time(), run_id, lane, code, " ".join(cmd))
    say(f"{run_id} ended with status {code} after {time.time() - t0:.0f} s; Temp has {len(before)} entries before, "
        f"{len(os.listdir(temp))} after; new with a name of the project {len(ours)}, of other programs {foreign}")
    return code


def state_file(lane):
    return os.path.join(artifacts_folder(), f"state-{re.sub(r'[^A-Za-z0-9_-]', '_', lane or 'loop')}.json")


def begin(lane, min_free):
    temp = temp_folder()
    sweep(temp)
    if too_full(temp, min_free):
        return NO_SPACE
    os.makedirs(artifacts_folder(), exist_ok=True)
    with open(state_file(lane), "w", encoding="utf-8") as fh:
        json.dump({"temp": temp, "began": time.time(), "entries": os.listdir(temp)}, fh)
    say(f"begin: Temp has {len(os.listdir(temp))} entries")
    return 0


def end(lane):
    try:
        with open(state_file(lane), encoding="utf-8") as fh:
            state = json.load(fh)
    except FileNotFoundError:
        say("end without a begin")
        return 2
    temp = state["temp"]
    sweep(temp)
    try:
        with open(os.path.join(artifacts_folder(), "runs.tsv"), encoding="utf-8") as fh:
            rows = [ln.rstrip("\n").split("\t") for ln in fh]
        runs = [(r[2], f"run {r[2]} ({r[5]})", "", float(r[0]), float(r[1])) for r in rows if len(r) == 6]
    except FileNotFoundError:
        runs = []
    ours, foreign = compare(temp, state["entries"])
    for name in ours:
        say(f"LEFT IN TEMP: {os.path.join(temp, name)}: {blame(os.path.join(temp, name), runs, '')}")
    say(f"end: Temp has {len(state['entries'])} entries before, {len(os.listdir(temp))} after; new with a name of the project "
        f"{len(ours)}, of other programs {foreign}")
    if not ours:
        os.unlink(state_file(lane))
    return LEFT if ours else 0


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="what", required=True)
    for name in ("run", "sweep", "begin", "end"):
        s = sub.add_parser(name)
        if name != "sweep":
            s.add_argument("--lane", default="")
        if name in ("run", "begin"):
            s.add_argument("--min-free-gb", type=float, default=MIN_FREE_GB)
        if name == "run":
            s.add_argument("--timeout", type=float)
            s.add_argument("--keep", action="append", default=[])
            s.add_argument("--docker", action="store_true")
            s.add_argument("command", nargs=argparse.REMAINDER)
    a = ap.parse_args(argv)
    if a.what == "sweep":
        active = sweep(temp_folder())
        say(f"active roots: {', '.join(active) or 'none'}")
        return 0
    if a.what == "begin":
        return begin(a.lane, a.min_free_gb)
    if a.what == "end":
        return end(a.lane)
    cmd = a.command[1:] if a.command[:1] == ["--"] else a.command
    if not cmd:
        ap.error("run needs a command after --")
    return run(cmd, a.timeout, a.min_free_gb, a.keep, a.lane, a.docker)


if __name__ == "__main__":
    sys.exit(main())
