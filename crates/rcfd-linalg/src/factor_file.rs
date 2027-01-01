//! The trapezoids of a condensed factor in a file (F-1810, ADR 1866): written as they are made, read where a pass uses them.
//! The numbers keep their bits. The file is gone when its owner is, also when the process is ended from outside.

use crate::skyline::SkylineError;
use std::cell::{Cell, RefCell};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

/// Numbers that are turned into bytes, or back, at once: both forms fit into the cache of a core.
const CHUNK: usize = 1 << 15;
/// A trapezoid with fewer numbers stays in memory (ADR 1866 D8): to ask the system for it takes longer than to use it.
pub(crate) const SMALL: usize = 4096;

thread_local! {
    /// The bytes of a chunk, and the numbers of a [`FactorFile::with`], kept from one read to the next: new pages for each
    /// would take longer than the reading.
    static BYTES: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static NUMBERS: Cell<Vec<f64>> = const { Cell::new(Vec::new()) };
}
/// Tells the files of one process apart.
static NEXT: AtomicU64 = AtomicU64::new(0);

/// Where a [`crate::sparse_chol::CondensedLdlt`] keeps its factor.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum FactorStore {
    /// In memory.
    #[default]
    Memory,
    /// In a file of its own.
    File(FactorFolder),
}

/// The folder of a factor in a file.
#[derive(Debug, Clone)]
pub struct FactorFolder {
    /// It must be there.
    pub path: PathBuf,
    /// Asks for the free bytes of the disk of a folder; `None` when there is no answer.
    pub free: fn(&Path) -> Option<u64>,
}

/// By the folder.
impl PartialEq for FactorFolder {
    fn eq(&self, other: &FactorFolder) -> bool {
        self.path == other.path
    }
}

/// The file.
#[derive(Debug)]
pub(crate) struct FactorFile {
    file: File,
    path: PathBuf,
    /// One for each thread, where the reads of one open file wait for each other (D9); none elsewhere.
    readers: Vec<File>,
    folder: PathBuf,
    /// Bytes that it is going to have.
    need: u64,
    written: u64,
    nanoseconds: AtomicU64,
    reads: AtomicU64,
}

fn gigabytes(bytes: u64) -> String {
    format!("{:.3} GB", bytes as f64 * 1e-9)
}

impl FactorFile {
    /// The empty file for `need` bytes; refused when the disk has less room.
    pub(crate) fn create(folder: &FactorFolder, need: u64) -> Result<FactorFile, SkylineError> {
        let free = (folder.free)(&folder.path);
        if let Some(free) = free.filter(|f| *f < need) {
            return Err(SkylineError::FactorFile {
                reason: format!(
                    "the factor needs {} in {}, and the disk has {} free",
                    gigabytes(need),
                    folder.path.display(),
                    gigabytes(free)
                ),
            });
        }
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = folder
            .path
            .join(format!(".rcfd-factor-{}-{number}.tmp", std::process::id()));
        let fail = |e: std::io::Error| failed(&folder.path, need, free, "made", &e);
        let file = open(&path).map_err(fail)?;
        Ok(FactorFile {
            file,
            path,
            readers: Vec::new(),
            folder: folder.path.clone(),
            need,
            written: 0,
            nanoseconds: AtomicU64::new(0),
            reads: AtomicU64::new(0),
        })
    }

    /// Adds `values` at the end.
    pub(crate) fn push(&mut self, values: &[f64], folder: &FactorFolder) -> Result<(), SkylineError> {
        let mut bytes = Vec::with_capacity(8 * values.len().min(CHUNK));
        for part in values.chunks(CHUNK) {
            bytes.clear();
            part.iter().for_each(|v| bytes.extend_from_slice(&v.to_le_bytes()));
            self.file
                .write_all(&bytes)
                .map_err(|e| failed(&self.folder, self.need, (folder.free)(&self.folder), "written", &e))?;
            self.written += bytes.len() as u64;
        }
        Ok(())
    }

    /// To be called when all is written and before the first read.
    pub(crate) fn finish(&mut self) -> Result<(), SkylineError> {
        if cfg!(windows) {
            // one more for a thread outside the pool
            self.readers = (0..=rayon::current_num_threads())
                .map(|_| File::open(&self.path))
                .collect::<std::io::Result<_>>()
                .map_err(|e| failed(&self.folder, self.need, None, "read", &e))?;
        }
        Ok(())
    }

    /// What `work` makes of the `n` numbers from number `at` on.
    pub(crate) fn with<T>(&self, at: usize, n: usize, work: impl FnOnce(&[f64]) -> T) -> Result<T, SkylineError> {
        use rayon::prelude::*;
        // taken and not borrowed, since `work` may take up other work of the pool that reads as well
        let mut numbers = NUMBERS.take();
        if numbers.len() < n {
            numbers.resize(n, 0.0);
        }
        let out = &mut numbers[..n];
        let done = if n > CHUNK {
            let part = |(k, part): (usize, &mut [f64])| self.read(at + k * CHUNK, part);
            out.par_chunks_mut(CHUNK).enumerate().try_for_each(part)
        } else {
            self.read(at, out)
        };
        let done = done.map(|()| work(&numbers[..n]));
        NUMBERS.set(numbers);
        done
    }

    /// Fills `out`, a chunk at most, with the numbers from number `at` on.
    fn read(&self, at: usize, out: &mut [f64]) -> Result<(), SkylineError> {
        let begun = Instant::now();
        let thread = rayon::current_thread_index().unwrap_or(usize::MAX);
        let file = self.readers.get(thread).or(self.readers.last()).unwrap_or(&self.file);
        let done = BYTES.with_borrow_mut(|bytes| {
            bytes.resize(8 * CHUNK, 0);
            let bytes = &mut bytes[..8 * out.len()];
            read_exact_at(file, bytes, 8 * at as u64)?;
            for (v, b) in out.iter_mut().zip(bytes.chunks_exact(8)) {
                *v = f64::from_le_bytes(b.try_into().expect("8 bytes"));
            }
            Ok(())
        });
        self.reads.fetch_add(1, Ordering::Relaxed);
        let spent = begun.elapsed().as_nanos() as u64;
        self.nanoseconds.fetch_add(spent, Ordering::Relaxed);
        done.map_err(|e: std::io::Error| failed(&self.folder, self.need, None, "read", &e))
    }

    /// How often the system was asked for a part of the file.
    pub(crate) fn reads(&self) -> u64 {
        self.reads.load(Ordering::Relaxed)
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.written
    }

    /// Seconds of reading, added up over the threads.
    pub(crate) fn seconds(&self) -> f64 {
        self.nanoseconds.load(Ordering::Relaxed) as f64 * 1e-9
    }

    /// Cuts the file short, for the test of an error.
    pub(crate) fn cut(&self, bytes: u64) -> std::io::Result<()> {
        self.file.set_len(bytes)
    }
}

fn failed(folder: &Path, need: u64, free: Option<u64>, what: &str, e: &std::io::Error) -> SkylineError {
    let free = free.map_or("the system does not say how much is free".to_string(), |f| {
        format!("{} free", gigabytes(f))
    });
    SkylineError::FactorFile {
        reason: format!(
            "the file of the factor in {} could not be {what} ({e}); it needs {}, {free}",
            folder.display(),
            gigabytes(need)
        ),
    }
}

/// A new file that the system takes away when it is closed.
#[cfg(windows)]
fn open(path: &Path) -> std::io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    /// FILE_FLAG_DELETE_ON_CLOSE
    const GONE: u32 = 0x0400_0000;
    /// FILE_ATTRIBUTE_TEMPORARY: no hurry to write it while there is memory
    const SHORT_LIVED: u32 = 0x100;
    OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .attributes(SHORT_LIVED)
        .custom_flags(GONE)
        .open(path)
}

#[cfg(not(windows))]
fn open(path: &Path) -> std::io::Result<File> {
    let file = OpenOptions::new().read(true).write(true).create_new(true).open(path)?;
    // an open file without a name lives until it is closed
    std::fs::remove_file(path)?;
    Ok(file)
}

#[cfg(windows)]
fn read_exact_at(file: &File, mut out: &mut [u8], mut at: u64) -> std::io::Result<()> {
    use std::os::windows::fs::FileExt;
    while !out.is_empty() {
        match file.seek_read(out, at) {
            Ok(0) => return Err(std::io::ErrorKind::UnexpectedEof.into()),
            Ok(n) => {
                out = &mut out[n..];
                at += n as u64;
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

#[cfg(not(windows))]
fn read_exact_at(file: &File, out: &mut [u8], at: u64) -> std::io::Result<()> {
    std::os::unix::fs::FileExt::read_exact_at(file, out, at)
}
