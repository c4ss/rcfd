//! The free memory of the system (F-1632, ADR 1713 D4), and a memory limit of this process (F-1668, ADR 1750): the process looks at the memory it holds and ends itself before it
//! passes the limit. Linux tells it in `/proc`. On Windows the standard library cannot ask, so one hidden PowerShell process
//! is asked for as long as this one lives; it ends with it.

use rcfd_runner::sys;
use std::io::{BufRead, BufReader, Lines};
use std::path::{Component, Path, Prefix};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::{mpsc, OnceLock};
use std::time::{Duration, Instant};

/// The time between two looks while more than [`NEAR`] is left, and from then on, milliseconds.
const PAUSE: [u64; 2] = [50, if cfg!(windows) { 10 } else { 2 }];
/// So close to the limit, bytes, it is looked at more often. A process can fill about 0.2 GB in 50 ms.
const NEAR: u64 = 1_000_000_000;
/// On Windows a pause takes 16 ms at least, in which 0.1 GB can be filled. So close to the limit there is none after a look
/// that found this growth, bytes.
const GROWS: u64 = 10_000_000;
/// The longest wait for the first look.
const FIRST: Duration = Duration::from_secs(20);
/// The room that the process keeps below its limit: this many times what it grew since the last look, and at least [`REST`]
/// or a third of the limit, whichever is smaller, for a growth that begins between two looks.
const AHEAD: u64 = 2;
const REST: u64 = 400_000_000;

type Asked = Box<dyn Fn() -> Option<u64> + Send + Sync>;
static STAND_IN: OnceLock<Asked> = OnceLock::new();

/// From now on `f` answers [`free_memory`] in the place of the system: a test sees with it when it is asked. The first call
/// counts.
#[doc(hidden)]
pub fn stand_in(f: impl Fn() -> Option<u64> + Send + Sync + 'static) {
    let _ = STAND_IN.set(Box::new(f));
}

/// The free memory of this system, bytes (F-1632, ADR 1713 D4): `MemAvailable` on Linux, one question to PowerShell on
/// Windows, which takes about half a second. `None` elsewhere and when there is no answer.
///
/// Never before the run service is up on the way of a start (ADR 0143, ADR 1713 amendment 8).
pub fn free_memory() -> Option<u64> {
    if let Some(f) = STAND_IN.get() {
        return f();
    }
    if cfg!(target_os = "linux") {
        return mem_available(&std::fs::read_to_string("/proc/meminfo").ok()?);
    }
    if !cfg!(windows) {
        return None;
    }
    kilobytes(&told("(Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory")?)
}

/// The most memory that this process has held until now, bytes (F-1771, ADR 1827 D10): `VmHWM` on Linux, one question to
/// PowerShell on Windows, which takes about half a second. `None` elsewhere and when there is no answer.
pub fn peak() -> Option<u64> {
    if cfg!(target_os = "linux") {
        return highest(&std::fs::read_to_string("/proc/self/status").ok()?);
    }
    if !cfg!(windows) {
        return None;
    }
    let ask = format!(
        "[Diagnostics.Process]::GetProcessById({}).PeakWorkingSet64",
        std::process::id()
    );
    told(&ask)?.trim().parse().ok()
}

/// `VmHWM` of a `/proc/<pid>/status`, bytes.
fn highest(status: &str) -> Option<u64> {
    let line = status.lines().find_map(|l| l.strip_prefix("VmHWM:"))?;
    kilobytes(line.trim().strip_suffix("kB")?)
}

/// The free bytes of the disk of `folder` (F-1810, ADR 1866 D4): one question to PowerShell on Windows, `df` elsewhere.
/// `None` when there is no answer, as for a share of another computer.
pub fn free_disk(folder: &Path) -> Option<u64> {
    let folder = std::path::absolute(folder).ok()?;
    if !cfg!(windows) {
        let (mut cmd, _) = sys::console("df", 0);
        cmd.arg("-Pk").arg(&folder);
        return available(&answer(cmd)?);
    }
    let Some(Component::Prefix(p)) = folder.components().next() else {
        return None;
    };
    let (Prefix::Disk(letter) | Prefix::VerbatimDisk(letter)) = p.kind() else {
        return None;
    };
    let ask = format!("([IO.DriveInfo]'{}').AvailableFreeSpace", char::from(letter));
    told(&ask)?.trim().parse().ok()
}

/// The available bytes in the second line of `df -Pk`.
fn available(df: &str) -> Option<u64> {
    kilobytes(df.lines().nth(1)?.split_whitespace().nth(3)?)
}

/// What a hidden PowerShell answers to `ask` within 5 s.
fn told(ask: &str) -> Option<String> {
    let (mut cmd, _) = sys::console("powershell", 0);
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", ask]);
    answer(cmd)
}

/// What `cmd` writes, within 5 s.
fn answer(mut cmd: Command) -> Option<String> {
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = cmd.spawn().ok()?;
    let t0 = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if t0.elapsed() < Duration::from_secs(5) => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let out = child.wait_with_output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// `MemAvailable` of a `/proc/meminfo`, bytes.
fn mem_available(text: &str) -> Option<u64> {
    let line = text.lines().find_map(|l| l.strip_prefix("MemAvailable:"))?;
    kilobytes(line.trim().strip_suffix("kB")?)
}

fn kilobytes(text: &str) -> Option<u64> {
    text.trim().parse::<u64>().ok()?.checked_mul(1024)
}

/// The bytes of a size like `12 GB`: a number above 0 with `GB`, `MB`, `GiB` or `MiB`.
pub fn size(text: &str) -> Result<u64, String> {
    let units = [
        ("GiB", 1u64 << 30),
        ("MiB", 1 << 20),
        ("GB", 1_000_000_000),
        ("MB", 1_000_000),
    ];
    let known = units.iter().find_map(|&(u, n)| Some((text.trim().strip_suffix(u)?, n)));
    let bytes = known.and_then(|(x, n)| Some(x.trim_end().parse::<f64>().ok()? * n as f64));
    bytes
        .filter(|b| b.is_finite() && *b >= 1.0)
        .map(|b| b as u64)
        .ok_or_else(|| format!("'{text}' is not a size of memory: a number above 0 with GB, MB, GiB or MiB, like 12GB"))
}

/// Where the numbers come from.
enum Source {
    /// The bytes from which it is looked at more often, and the pause now.
    Linux(u64, u64),
    Windows(Child, Lines<BufReader<ChildStdout>>),
}

impl Source {
    fn open(limit: u64) -> Option<Source> {
        let near = limit.saturating_sub(NEAR);
        let [far, close] = PAUSE;
        if cfg!(target_os = "linux") {
            return Some(Source::Linux(near, close));
        }
        if !cfg!(windows) {
            return None;
        }
        let ask = format!(
            "[Diagnostics.Process]::GetCurrentProcess().PriorityClass='High'; $b=0; \
             $p=[Diagnostics.Process]::GetProcessById({}); while(!$p.HasExited){{$p.Refresh(); $m=$p.WorkingSet64; \
             [Console]::Out.WriteLine($m); $t={far}; if($m -ge {near}){{$t={close}; if($m-$b -gt {GROWS}){{$t=0}}}}; \
             $b=$m; [Threading.Thread]::Sleep($t)}}",
            std::process::id()
        );
        let (mut cmd, _) = sys::console("powershell", 0);
        cmd.args(["-NoProfile", "-NonInteractive", "-Command", &ask])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = cmd.spawn().ok()?;
        let lines = BufReader::new(child.stdout.take()?).lines();
        Some(Source::Windows(child, lines))
    }

    /// The memory in use, bytes; `None` when there is no answer any more.
    fn look(&mut self) -> Option<u64> {
        match self {
            Source::Linux(near, pause) => {
                std::thread::sleep(Duration::from_millis(*pause));
                let held = in_use(&std::fs::read_to_string("/proc/self/status").ok()?)?;
                *pause = PAUSE[usize::from(held >= *near)];
                Some(held)
            }
            Source::Windows(_, lines) => lines.next()?.ok()?.trim().parse().ok(),
        }
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        if let Source::Windows(child, _) = self {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// `VmRSS` and `VmSwap` of a `/proc/<pid>/status`, bytes; the second is not on every system.
fn in_use(status: &str) -> Option<u64> {
    let of = |key: &str| -> Option<u64> {
        let line = status.lines().find_map(|l| l.strip_prefix(key))?;
        line.trim().strip_suffix("kB")?.trim().parse().ok()
    };
    Some(1024 * (of("VmRSS:")? + of("VmSwap:").unwrap_or(0)))
}

/// Looks at the memory of this process from now on. `end` gets what it held when it is about to pass `limit`; it has to end
/// the process. `lost` is called when the numbers stop and cannot be had again. An error when there is no first number.
pub fn watch(
    limit: u64,
    end: impl FnOnce(u64) + Send + 'static,
    lost: impl FnOnce() + Send + 'static,
) -> Result<(), String> {
    let (tell, first) = mpsc::channel();
    let work = move || {
        let mut before: Option<u64> = None;
        for _ in 0..2 {
            let Some(mut source) = Source::open(limit) else { break };
            while let Some(held) = source.look() {
                let grown = held.saturating_sub(before.unwrap_or(held));
                if held + (AHEAD * grown).max(REST.min(limit / 3)) >= limit {
                    // the first word goes out also when this look is the first one
                    let _ = tell.send(());
                    // first the end: to stop the other process and wait for it would take time in which this one grows
                    return end(held);
                }
                if before.replace(held).is_none() {
                    let _ = tell.send(());
                }
            }
            if before.is_none() {
                // no answer at all: the caller refuses the run
                return;
            }
        }
        lost();
    };
    let none = || "the memory of this process cannot be read on this system, so a limit cannot be held".to_string();
    std::thread::Builder::new().spawn(work).map_err(|_| none())?;
    first.recv_timeout(FIRST).map_err(|_| none())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR 1750 A.
    #[test]
    fn a_sizes() {
        for (text, bytes) in [
            ("12GB", 12_000_000_000),
            ("12 GB", 12_000_000_000),
            ("0.5GB", 500_000_000),
            ("800MB", 800_000_000),
            ("800 MB", 800_000_000),
            ("2GiB", 2 << 30),
            ("3 MiB", 3 << 20),
        ] {
            assert_eq!(size(text), Ok(bytes), "{text}");
        }
        for text in [
            "12", "", "GB", "0GB", "-1GB", "inf GB", "NaN GB", "12KB", "12 gb", "1e400 GB",
        ] {
            assert!(size(text).unwrap_err().contains("GiB"), "{text}");
        }
    }

    #[test]
    fn the_numbers_of_linux() {
        let text = "Name:\trcfd\nVmHWM:\t  900 kB\nVmRSS:\t  300 kB\nVmSwap:\t   20 kB\n";
        assert_eq!(in_use(text), Some(320 * 1024));
        assert_eq!(in_use("VmRSS:\t  300 kB\n"), Some(300 * 1024));
        assert_eq!(in_use("Name:\trcfd\n"), None);
    }
}
