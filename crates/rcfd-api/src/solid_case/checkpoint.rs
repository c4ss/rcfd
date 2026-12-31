//! F-1661 (ADR 1743): the contact solves of a solid case saved in a file while they run, and a run that goes on from such a
//! file. The state itself is that of [`rcfd_fem::contact::keep`].

use super::*;
use rcfd_fem::contact::keep::Keep;
use std::cell::RefCell;
use std::io::Write as _;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// The time between two saves when no number of iterations is given (D6).
const BETWEEN: Duration = Duration::from_secs(120);

/// Where the state of a run is saved, and the state it goes on from.
#[derive(Debug, Clone, Default)]
pub struct Checkpoint {
    /// The file to save the state in.
    pub file: Option<PathBuf>,
    /// Save at every so many iterations in place of every 120 s.
    pub every: Option<usize>,
    /// The file to go on from.
    pub from: Option<PathBuf>,
}

thread_local! {
    static CURRENT: RefCell<Option<(Keep, Option<PathBuf>)>> = const { RefCell::new(None) };
}

/// The saves of a run.
struct Writer {
    file: Option<PathBuf>,
    every: Option<usize>,
    last: Instant,
    iterations: usize,
    /// Whether there is a state newer than the file.
    newer: bool,
}

impl Writer {
    fn told(&mut self, ended: bool, bytes: &dyn Fn() -> Vec<u8>) {
        self.newer = true;
        let due = match self.every {
            Some(n) => self.iterations % n.max(1) == n.max(1) - 1,
            None => self.last.elapsed() >= BETWEEN,
        };
        if !ended {
            self.iterations += 1;
        }
        if ended || due {
            self.save(bytes);
        }
    }

    fn save(&mut self, bytes: &dyn Fn() -> Vec<u8>) {
        let Some(file) = &self.file else { return };
        let begun = Instant::now();
        let bytes = bytes();
        let done = replace(file, &bytes);
        self.last = Instant::now();
        match done {
            Ok(()) => {
                self.newer = false;
                progress::note(&format!(
                    "checkpoint of {:.1} MB written in {:.3} s to {}",
                    bytes.len() as f64 / 1e6,
                    (self.last - begun).as_secs_f64(),
                    file.display()
                ));
            }
            Err(e) => progress::note(&format!("the checkpoint {} could not be written: {e}", file.display())),
        }
    }
}

/// Writes `bytes` beside `file`, flushes them to the disk and gives them its name (D7).
fn replace(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = file.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let mut part = file.as_os_str().to_owned();
    part.push(".part");
    let written = std::fs::File::create(&part).and_then(|mut f| {
        f.write_all(bytes)?;
        f.sync_all()
    });
    let done = written.and_then(|()| std::fs::rename(&part, file));
    if done.is_err() {
        // the error is the answer; a part that cannot be removed either stays under its own name
        let _ = std::fs::remove_file(&part);
    }
    done
}

/// At the end of the work, also when a stop unwinds it: the last state goes into the file, and the handle before comes back.
struct AtEnd {
    keep: Keep,
    writer: Arc<Mutex<Writer>>,
    before: Option<(Keep, Option<PathBuf>)>,
}

impl Drop for AtEnd {
    fn drop(&mut self) {
        let mut w = self.writer.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(bytes) = self.keep.bytes().filter(|_| w.newer) {
            w.save(&|| bytes.clone());
        }
        CURRENT.with(|c| *c.borrow_mut() = self.before.take());
    }
}

/// Does `work`, whose contact solves on this thread save their state and go on as `c` says. An error is that of the file to go
/// on from.
pub fn with_checkpoint<T>(c: &Checkpoint, work: impl FnOnce() -> T) -> Result<T, Vec<Diagnostic>> {
    let at = |file: &Path, why: String| {
        vec![Diagnostic {
            path: "--continue-from".into(),
            line: None,
            message: format!("{}: {why}", file.display()),
        }]
    };
    if c.file.is_none() && c.from.is_none() {
        return Ok(work());
    }
    let given = match &c.from {
        Some(f) => Some(std::fs::read(f).map_err(|e| at(f, e.to_string()))?),
        None => None,
    };
    let writer = Arc::new(Mutex::new(Writer {
        file: c.file.clone(),
        every: c.every,
        last: Instant::now(),
        iterations: 0,
        newer: false,
    }));
    let own = writer.clone();
    let sink = Box::new(move |ended: bool, bytes: &dyn Fn() -> Vec<u8>| {
        let mut w = own.lock().unwrap_or_else(PoisonError::into_inner);
        w.told(ended, bytes);
    });
    let keep = Keep::new(given.as_deref(), sink).map_err(|why| at(c.from.as_deref().unwrap_or(Path::new("")), why))?;
    let before = CURRENT.with(|k| k.replace(Some((keep.clone(), c.from.clone()))));
    let _end = AtEnd { keep, writer, before };
    Ok(work())
}

/// Refuses a checkpoint for a case that has no contact solve (D8); it names `option`.
pub fn takes_checkpoint(setup: &SolidSetup, option: &str) -> Result<(), Diagnostic> {
    let contacts = setup.bodies.as_ref().is_some_and(|b| !b.contacts.is_empty());
    let own = setup.reduction.is_none() && setup.superelements.is_empty();
    if contacts
        && own
        && setup.yielding.is_none()
        && is_plain(setup)
        && matches!(setup.analysis, SolidAnalysis::Static(_))
    {
        return Ok(());
    }
    Err(Diagnostic {
        path: option.into(),
        line: None,
        message: "applies to a static case with [contacts] and without [yielding]: no other analysis has a state to go on from".into(),
    })
}

/// The handle for the contact solves of the work on this thread.
pub(super) fn current() -> Keep {
    CURRENT.with(|c| c.borrow().as_ref().map_or_else(Keep::default, |(k, _)| k.clone()))
}

/// Adds `continued` to the report of a run that went on from a file (D8).
pub(super) fn add_to_report(r: &mut Map<String, Value>) {
    let from = CURRENT.with(|c| c.borrow().as_ref().and_then(|(k, f)| Some((k.continued()?, f.clone()))));
    if let Some((c, file)) = from {
        let said = json!({
            "from": file.map(|f| f.display().to_string()),
            "load_steps_before": c.load_steps,
            "iterations_before": c.iterations,
        });
        r.insert("continued".into(), said);
    }
}
