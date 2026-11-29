//! The Windows start of a detached runner that inherits no handle of its caller but its own standard streams (F-997,
//! ADR 0865). This is the ONLY module of `rcfd-runner` that contains `unsafe` code (agent rules version 6, rule 5;
//! the crate sets `unsafe_code = "deny"` and allows it here alone). Its whole unsafe surface: the seven functions of
//! the `extern "system"` block below, declared by hand with the signatures of std's own bindings
//! (`library/std/src/sys/pal/windows/c/windows_sys.rs`), and `OwnedHandle::from_raw_handle` for the two handles
//! `CreateProcessW` returns. Every block carries a `SAFETY:` comment.
//!
//! The start is std's `Command::spawn` with an attribute list: `CreateProcessW` with `EXTENDED_STARTUPINFO_PRESENT`
//! and a `PROC_THREAD_ATTRIBUTE_HANDLE_LIST` that holds the three standard handles of the new process only, so that
//! the caller's other inheritable handles (a capturing shell's pipe) do not reach it (ADR 0146 I1-I3, ADR 0829 A1).
#![allow(unsafe_code)]

use super::Stream;
use std::ffi::{c_void, OsStr, OsString};
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsHandle, AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
use std::os::windows::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::ptr;

type Handle = *mut c_void;
type Bool = i32;

// std `windows_sys.rs` lines 470, 1603, 2391, 2771, 3266, 3419-3420; windows-sys 0.61.2
// `Win32/System/Threading/mod.rs` line 808 (ADR 0865, "What was read").
const CREATE_UNICODE_ENVIRONMENT: u32 = 1024;
const ERROR_INSUFFICIENT_BUFFER: u32 = 122;
const EXTENDED_STARTUPINFO_PRESENT: u32 = 524_288;
const HANDLE_FLAG_INHERIT: u32 = 1;
const STARTF_USESTDHANDLES: u32 = 256;
const WAIT_OBJECT_0: u32 = 0;
const WAIT_TIMEOUT: u32 = 258;
const PROC_THREAD_ATTRIBUTE_HANDLE_LIST: usize = 131_074;

/// std `windows_sys.rs` lines 3280-3299.
#[repr(C)]
struct StartupInfoW {
    cb: u32,
    lp_reserved: *mut u16,
    lp_desktop: *mut u16,
    lp_title: *mut u16,
    dw_x: u32,
    dw_y: u32,
    dw_x_size: u32,
    dw_y_size: u32,
    dw_x_count_chars: u32,
    dw_y_count_chars: u32,
    dw_fill_attribute: u32,
    dw_flags: u32,
    w_show_window: u16,
    cb_reserved2: u16,
    lp_reserved2: *mut u8,
    h_std_input: Handle,
    h_std_output: Handle,
    h_std_error: Handle,
}

/// std `windows_sys.rs` lines 3269-3272.
#[repr(C)]
struct StartupInfoExW {
    startup_info: StartupInfoW,
    lp_attribute_list: *mut c_void,
}

/// std `windows_sys.rs` lines 3105-3110.
#[repr(C)]
struct ProcessInformation {
    h_process: Handle,
    h_thread: Handle,
    dw_process_id: u32,
    dw_thread_id: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn InitializeProcThreadAttributeList(
        lp_attribute_list: *mut c_void,
        dw_attribute_count: u32,
        dw_flags: u32,
        lp_size: *mut usize,
    ) -> Bool;
    fn UpdateProcThreadAttribute(
        lp_attribute_list: *mut c_void,
        dw_flags: u32,
        attribute: usize,
        lp_value: *const c_void,
        cb_size: usize,
        lp_previous_value: *mut c_void,
        lp_return_size: *const usize,
    ) -> Bool;
    fn DeleteProcThreadAttributeList(lp_attribute_list: *mut c_void);
    fn CreateProcessW(
        lp_application_name: *const u16,
        lp_command_line: *mut u16,
        lp_process_attributes: *const c_void,
        lp_thread_attributes: *const c_void,
        b_inherit_handles: Bool,
        dw_creation_flags: u32,
        lp_environment: *const c_void,
        lp_current_directory: *const u16,
        lp_startup_info: *const StartupInfoW,
        lp_process_information: *mut ProcessInformation,
    ) -> Bool;
    fn SetHandleInformation(h_object: Handle, dw_mask: u32, dw_flags: u32) -> Bool;
    fn WaitForSingleObject(h_handle: Handle, dw_milliseconds: u32) -> u32;
    fn GetExitCodeProcess(h_process: Handle, lp_exit_code: *mut u32) -> Bool;
}

/// A runner process started by [`spawn`]: its pid and its process handle (closed on drop by std's `OwnedHandle`; the
/// process is not killed, as with std's `Child`).
#[derive(Debug)]
pub struct Started {
    process: OwnedHandle,
    pid: u32,
}

impl Started {
    /// The process id.
    pub fn id(&self) -> u32 {
        self.pid
    }

    /// The exit status if the process has exited, `None` while it runs (std's `Child::try_wait`, never blocking).
    pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        let h = self.process.as_raw_handle();
        // SAFETY: `h` is the process handle owned by `self.process`, open for the life of `self`; a zero timeout only
        // queries the object's state.
        let w = unsafe { WaitForSingleObject(h, 0) };
        match w {
            WAIT_OBJECT_0 => {}
            WAIT_TIMEOUT => return Ok(None),
            _ => return Err(io::Error::last_os_error()),
        }
        let mut code = 0u32;
        // SAFETY: `h` is open as above; `code` is a live, writable `u32` for the call.
        if unsafe { GetExitCodeProcess(h, &mut code) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Some(ExitStatus::from_raw(code)))
    }
}

/// An initialised attribute list, deleted on drop. The buffer is 8-byte aligned (`u64`s).
struct AttrList {
    buf: Vec<u64>,
}

impl AttrList {
    /// A list with room for one attribute.
    fn new() -> io::Result<AttrList> {
        let mut size = 0usize;
        // SAFETY: a null list with a valid `size` pointer is the size query; it writes only `size` and fails with
        // ERROR_INSUFFICIENT_BUFFER, which is expected.
        let ok = unsafe { InitializeProcThreadAttributeList(ptr::null_mut(), 1, 0, &mut size) };
        if ok == 0 {
            let e = io::Error::last_os_error();
            if e.raw_os_error() != Some(ERROR_INSUFFICIENT_BUFFER as i32) {
                return Err(e);
            }
        }
        let mut buf = vec![0u64; size.div_ceil(8).max(1)];
        let mut size = buf.len() * 8;
        // SAFETY: `buf` is a writable, 8-byte aligned buffer of `size` bytes, at least the size the query asked for.
        if unsafe { InitializeProcThreadAttributeList(buf.as_mut_ptr().cast(), 1, 0, &mut size) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(AttrList { buf })
    }

    fn ptr(&mut self) -> *mut c_void {
        self.buf.as_mut_ptr().cast()
    }
}

impl Drop for AttrList {
    fn drop(&mut self) {
        let p = self.ptr();
        // SAFETY: the list was initialised in `new` (an `AttrList` exists only then) and is deleted once, here; the
        // buffer is still alive.
        unsafe { DeleteProcThreadAttributeList(p) };
    }
}

/// A clone of `h` (std's safe `try_clone_to_owned`) marked inheritable: one entry of the handle list.
fn inheritable(h: impl AsHandle) -> io::Result<OwnedHandle> {
    let owned = h.as_handle().try_clone_to_owned()?;
    // SAFETY: `owned` is an open handle owned here; the call changes only its inherit flag.
    if unsafe { SetHandleInformation(owned.as_raw_handle(), HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(owned)
}

fn null_device(write: bool) -> io::Result<File> {
    OpenOptions::new().read(!write).write(write).open("NUL")
}

/// The handle a [`Stream`] names, as an inheritable clone. `Caller` without such a handle (null) is the null device.
fn stream_handle(s: &Stream, caller: RawHandle, caller_out: impl AsHandle) -> io::Result<OwnedHandle> {
    match s {
        Stream::Null => inheritable(null_device(true)?),
        Stream::File(f) => inheritable(f),
        Stream::Caller if caller.is_null() => inheritable(null_device(true)?),
        Stream::Caller => inheritable(caller_out),
    }
}

fn invalid(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, what.to_string())
}

fn wide_nul(s: &OsStr) -> io::Result<Vec<u16>> {
    let mut w: Vec<u16> = s.encode_wide().collect();
    if w.contains(&0) {
        return Err(invalid("a NUL inside a program path"));
    }
    w.push(0);
    Ok(w)
}

fn has_exe_suffix(p: &Path) -> bool {
    p.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe"))
}

/// The application name, as std's `resolve_exe` for the runner's forms (ADR 0865 design).
fn application(exe: &Path) -> io::Result<PathBuf> {
    let bare = exe.parent().map_or(true, |d| d.as_os_str().is_empty());
    if !bare {
        if has_exe_suffix(exe) {
            return Ok(exe.to_path_buf());
        }
        let mut with = exe.as_os_str().to_os_string();
        with.push(".exe");
        let with = PathBuf::from(with);
        return Ok(if with.is_file() { with } else { exe.to_path_buf() });
    }
    let name = if exe.extension().is_some() {
        exe.to_path_buf()
    } else {
        exe.with_extension("exe")
    };
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(d) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
    {
        dirs.push(d);
    }
    if let Some(path) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path).filter(|p| !p.as_os_str().is_empty()));
    }
    dirs.into_iter()
        .map(|d| d.join(&name))
        .find(|p| p.is_file())
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "program not found"))
}

/// The environment block (std's `make_envp`): this process's variables with `env` applied, ordered by the
/// ASCII-uppercased UTF-16 name, each `name=value\0`, then `\0`.
fn env_block(env: &[(&str, Option<String>)]) -> io::Result<Vec<u16>> {
    let key = |k: &OsStr| -> Vec<u16> {
        k.encode_wide()
            .map(|c| {
                if (b'a' as u16..=b'z' as u16).contains(&c) {
                    c - 32
                } else {
                    c
                }
            })
            .collect()
    };
    let mut vars: std::collections::BTreeMap<Vec<u16>, (OsString, OsString)> =
        std::env::vars_os().map(|(k, v)| (key(&k), (k, v))).collect();
    for (k, v) in env {
        let name = OsString::from(k);
        match v {
            Some(v) => vars.insert(key(&name), (name, OsString::from(v))),
            None => vars.remove(&key(&name)),
        };
    }
    let mut blk: Vec<u16> = Vec::new();
    if vars.is_empty() {
        blk.push(0);
    }
    for (k, v) in vars.values() {
        let (k, v): (Vec<u16>, Vec<u16>) = (k.encode_wide().collect(), v.encode_wide().collect());
        if k.contains(&0) || v.contains(&0) {
            return Err(invalid("a NUL inside an environment variable"));
        }
        blk.extend(k);
        blk.push(b'=' as u16);
        blk.extend(v);
        blk.push(0);
    }
    blk.push(0);
    Ok(blk)
}

/// Start `exe args` with creation `flags` (the present start's, [`super::detached_command`]), stdin the null device,
/// stdout and stderr as given, and the environment changes `env`; only those three handles are inherited.
pub fn spawn(
    exe: &Path,
    args: &[String],
    flags: u32,
    stdout: Stream,
    stderr: Stream,
    env: &[(&str, Option<String>)],
) -> io::Result<Started> {
    let program = exe
        .to_str()
        .ok_or_else(|| invalid("a program path that is not Unicode"))?;
    let line = super::windows_command_line(program, args);
    if line.contains('\0') {
        return Err(invalid("a NUL inside an argument"));
    }
    let mut line: Vec<u16> = OsStr::new(&line).encode_wide().chain([0]).collect();
    let app = wide_nul(application(exe)?.as_os_str())?;
    let envp = env_block(env)?;

    let stdin = inheritable(null_device(false)?)?;
    let out = stream_handle(&stdout, std::io::stdout().as_raw_handle(), std::io::stdout())?;
    let err = stream_handle(&stderr, std::io::stderr().as_raw_handle(), std::io::stderr())?;
    let handles: [Handle; 3] = [stdin.as_raw_handle(), out.as_raw_handle(), err.as_raw_handle()];

    let mut list = AttrList::new()?;
    // SAFETY: `list` is initialised with room for one attribute; `handles` holds three open, inheritable handles owned
    // by this function and outlives the list's use in `CreateProcessW` below (the list keeps the pointer, not a copy).
    let ok = unsafe {
        UpdateProcThreadAttribute(
            list.ptr(),
            0,
            PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
            handles.as_ptr().cast(),
            std::mem::size_of_val(&handles),
            ptr::null_mut(),
            ptr::null(),
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }

    let si = StartupInfoExW {
        startup_info: StartupInfoW {
            cb: std::mem::size_of::<StartupInfoExW>() as u32,
            lp_reserved: ptr::null_mut(),
            lp_desktop: ptr::null_mut(),
            lp_title: ptr::null_mut(),
            dw_x: 0,
            dw_y: 0,
            dw_x_size: 0,
            dw_y_size: 0,
            dw_x_count_chars: 0,
            dw_y_count_chars: 0,
            dw_fill_attribute: 0,
            dw_flags: STARTF_USESTDHANDLES,
            w_show_window: 0,
            cb_reserved2: 0,
            lp_reserved2: ptr::null_mut(),
            h_std_input: handles[0],
            h_std_output: handles[1],
            h_std_error: handles[2],
        },
        lp_attribute_list: list.ptr(),
    };
    let mut pi = ProcessInformation {
        h_process: ptr::null_mut(),
        h_thread: ptr::null_mut(),
        dw_process_id: 0,
        dw_thread_id: 0,
    };
    let flags = flags | EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT;
    // SAFETY: `app` and `envp` are NUL-terminated UTF-16 buffers (the block ends in two NULs), `line` is a mutable
    // NUL-terminated buffer, all alive across the call; `si` is a `STARTUPINFOEXW` whose `cb` is its own size, whose
    // standard handles are the listed ones and whose list is initialised and set; `pi` is writable.
    let ok = unsafe {
        CreateProcessW(
            app.as_ptr(),
            line.as_mut_ptr(),
            ptr::null(),
            ptr::null(),
            1,
            flags,
            envp.as_ptr().cast(),
            ptr::null(),
            (&si as *const StartupInfoExW).cast(),
            &mut pi,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: on success `CreateProcessW` returns two new open handles that nobody else owns; each is owned once here.
    let (process, thread) = unsafe {
        (
            OwnedHandle::from_raw_handle(pi.h_process),
            OwnedHandle::from_raw_handle(pi.h_thread),
        )
    };
    drop(thread);
    drop(list);
    drop((stdin, out, err));
    Ok(Started {
        process,
        pid: pi.dw_process_id,
    })
}
