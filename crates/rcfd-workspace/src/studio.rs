//! The start of the Studio by a tool that needs a window (F-1521, ADR 1625 D4 to D6): `rcfd-studio --screens <project>`
//! shows the project's windows and nothing else. Which program that is, is never chosen by a call: it is the Studio around
//! this engine ([`beside`]) or the one the server was given at its start ([`Workspace::with_studio`]), and never one that
//! lies in the project folder or is found on `PATH`.

use crate::view::{live_canvases, studios, tell_reading};
use crate::{err, project_error, RpcError, Workspace, BAD_STATE, INTERNAL};
use rcfd_runner::sys;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

/// Longest wait for a started Studio to register as a canvas.
pub const START_WAIT: Duration = Duration::from_secs(30);
/// The note of a start that is under way.
pub const START_NOTE: &str = ".rcfd/studio-start.json";
/// How often the registry of the canvases is looked at.
const LOOK: Duration = Duration::from_millis(100);
/// Variables that make an Electron program run other code than its own.
const NOT_PASSED_ON: [&str; 2] = ["ELECTRON_RUN_AS_NODE", "NODE_OPTIONS"];

/// The Studio around the engine program `exe`: `<studio>/resources/bin/<exe>`, in a macOS bundle
/// `Contents/Resources/bin/<exe>`.
pub fn beside(exe: &Path) -> Option<PathBuf> {
    let named = |p: &Path, n: &str| {
        p.file_name()
            .is_some_and(|f| f.to_string_lossy().eq_ignore_ascii_case(n))
    };
    let bin = exe.parent().filter(|p| named(p, "bin"))?;
    let resources = bin.parent().filter(|p| named(p, "resources"))?;
    let mut studio = resources.parent()?.to_path_buf();
    if cfg!(target_os = "macos") {
        studio.push("MacOS");
    }
    ["rcfd Studio", "rcfd-studio"]
        .iter()
        .map(|n| studio.join(format!("{n}{}", std::env::consts::EXE_SUFFIX)))
        .find(|p| p.is_file())
}

/// Why `program` is not started for the project at `root`, if it is not.
fn refused(program: &Path, root: &Path) -> Option<String> {
    let shown = program.display();
    if !program.is_absolute() {
        return Some(format!("{shown} is not an absolute path"));
    }
    if !program.is_file() {
        return Some(format!("there is no program {shown}"));
    }
    // a script would have its arguments read again by the command interpreter
    if cfg!(windows) && !program.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
        return Some(format!("{shown} is not an .exe"));
    }
    // where the name lies and where it leads to
    let lies = program.parent().and_then(|d| d.canonicalize().ok());
    let (Some(lies), Ok(leads), Ok(root)) = (lies, program.canonicalize(), root.canonicalize()) else {
        return Some(format!("{shown} cannot be looked at"));
    };
    if lies.starts_with(&root) || leads.starts_with(&root) {
        return Some(format!(
            "{shown} lies in the project folder, and no program of a project folder is started"
        ));
    }
    None
}

/// The note of a start, taken away when the start is over.
struct Note(PathBuf);

impl Drop for Note {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Whether a start is under way: its note is there and not older than a start may take.
fn under_way(note: &Path) -> bool {
    std::fs::metadata(note)
        .and_then(|m| m.modified())
        .is_ok_and(|t| t.elapsed().map_or(true, |age| age <= START_WAIT))
}

impl Workspace {
    /// `read_feed`, which also tells when this server's Studio is reading the project for the first time (ADR 1773 D8): it
    /// asks without a number at first, and with one only after the project is open.
    pub(crate) fn read_feed_told(&self, args: &Value) -> Result<Value, RpcError> {
        let first = args.get("since").is_none() && args.get("from_seq").is_none();
        if self.opening.swap(first, Ordering::Relaxed) != first {
            tell_reading(self.root(), first.then_some(None));
        }
        let r = self.read_feed(args);
        if let (true, Err(e)) = (first, &r) {
            tell_reading(self.root(), Some(Some(&e.message)));
        }
        r
    }

    /// The number of Studios in `answer`, and that none of them is ready yet, if that is so. One look at the registry: on
    /// Windows each costs a `tasklist` for every Studio, and the Studio asks for its windows at each picture of a replay.
    pub(crate) fn tell_studios(&self, answer: &mut Value) {
        let s = studios(self.root());
        answer["studios"] = json!(s.views + s.screens);
        if s.reading > 0 && s.reading == s.views + s.screens {
            answer["studio_note"] =
                json!("a Studio is up but still reading the project; its windows come when it has read it");
        }
    }

    /// Why the last Studio is not there, if it could not read the project.
    fn read_failure(&self) -> String {
        match studios(self.root()).failed {
            Some(why) => format!(" (the last Studio could not read the project: {why})"),
            None => String::new(),
        }
    }

    /// Start the Studio program `program` when a window is asked for and no Studio has the project open, before the one
    /// around the engine. The reason when it is not a program that may be started (ADR 1625 D5).
    pub fn with_studio(mut self, program: PathBuf) -> Result<Self, String> {
        if let Some(why) = refused(&program, self.root()) {
            return Err(why);
        }
        self.studio = Some(program);
        Ok(self)
    }

    /// The Studio program that may be started, or why there is none.
    fn studio_program(&self) -> Result<&Path, String> {
        let p = self.studio.as_deref().ok_or("")?;
        match refused(p, self.root()) {
            Some(why) => Err(format!(" ({why})")),
            None => Ok(p),
        }
    }

    /// A Studio has the project open: at once, or after one was started. 1002 when there is none.
    pub(crate) fn studio_open(&self) -> Result<(), RpcError> {
        if live_canvases(self.root()) > 0 {
            return Ok(());
        }
        let program = self.studio_program().map_err(|why| {
            err(
                BAD_STATE,
                format!(
                    "no Studio has this project open{}, so there is nowhere to show a window, and none can be started here{why}: open the project folder in the Studio, or have rcfd-mcp started with --studio <absolute path of the Studio's program>, then make the call again (nothing was written)",
                    self.read_failure()
                ),
            )
        })?;
        let failed = |why: String| {
            err(
                BAD_STATE,
                format!("no Studio has this project open{}, and {} {why}: open the project folder in the Studio, then make the call again (nothing was written)", self.read_failure(), program.display()),
            )
        };
        let path = self.root().join(START_NOTE);
        let begun = Instant::now();
        let mut mine: Option<(sys::Started, Note)> = None;
        let mut others = false;
        loop {
            rcfd_api::cancel::point();
            // the note before the canvases: it goes only after its start was seen to be over
            let noted = under_way(&path);
            if live_canvases(self.root()) > 0 {
                if let Some((child, _note)) = mine {
                    sys::keep_started(child);
                }
                return Ok(());
            }
            if let Some((child, _)) = &mut mine {
                if let Ok(Some(status)) = child.try_wait() {
                    return Err(failed(format!(
                        "was started and ended before it showed anything ({status})"
                    )));
                }
            } else if noted {
                others = true;
            } else if others {
                return Err(failed("was started by another call and showed nothing".into()));
            } else {
                mine = self.start_studio(program, &path).map_err(|e| match e {
                    Ok(e) => e,
                    Err(e) => failed(format!("could not be started ({e})")),
                })?;
                continue;
            }
            if begun.elapsed() >= START_WAIT {
                let mut still = "";
                if let Some((child, _note)) = mine {
                    sys::keep_started(child);
                    still = "; it still runs, and may be slow at its first start";
                }
                return Err(failed(format!(
                    "was started and did not open the project within {} s{still}",
                    START_WAIT.as_secs()
                )));
            }
            std::thread::sleep(LOOK);
        }
    }

    /// Start `program`, unless meanwhile another call has done it: two calls at once start one Studio (ADR 1625 D6).
    #[allow(clippy::type_complexity)]
    fn start_studio(
        &self,
        program: &Path,
        path: &Path,
    ) -> Result<Option<(sys::Started, Note)>, Result<RpcError, std::io::Error>> {
        let folder = path.parent().expect("has a parent");
        std::fs::create_dir_all(folder).map_err(|e| Ok(err(INTERNAL, format!("{}: {e}", folder.display()))))?;
        let _held = rcfd_project::atomic::lock_edit(self.root(), START_NOTE, "open_window")
            .map_err(|e| Ok(project_error(e)))?;
        if under_way(path) || live_canvases(self.root()) > 0 {
            return Ok(None);
        }
        let text = json!({"program": program.display().to_string(), "started": rcfd_project::time::now()});
        std::fs::write(path, text.to_string()).map_err(|e| Ok(err(INTERNAL, format!("{START_NOTE}: {e}"))))?;
        let note = Note(path.to_path_buf());
        let args = ["--screens".to_string(), self.root().display().to_string()];
        let env = NOT_PASSED_ON.map(|k| (k, None));
        let child = sys::spawn_detached_env(program, &args, sys::Stream::Null, sys::Stream::Null, &env).map_err(Err)?;
        Ok(Some((child, note)))
    }

    /// Start the Studio for an open window if it can be; the number of Studios that have the project open.
    pub(crate) fn studio_if_possible(&self) -> usize {
        if self.studio_program().is_ok() {
            let _ = self.studio_open();
        }
        live_canvases(self.root())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R13 of ADR 1773 (addendum 3).
    #[test]
    fn one_answer_looks_once_at_the_studios() {
        let dir = std::env::temp_dir().join(format!("rcfd-f1689-unit-{}", std::process::id()));
        rcfd_project::Project::create(&dir, "looks", "test").unwrap();
        let ws = Workspace::open(&dir).unwrap();
        let before = crate::view::LOOKS.get();
        let answer = ws.list_windows(&json!({})).unwrap();
        let looks = crate::view::LOOKS.get() - before;
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(answer["studios"], 0);
        assert_eq!(looks, 1, "looks at the registry");
    }
}
