//! The stop file of a solid run (ADR 1605 D4, 1743 D8), and the second stop of a cycle that ends after its pass (F-1812,
//! ADR 1868 D6).

use rcfd_core::cancel::Token;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

/// How often the file is looked for.
const LOOK: Duration = Duration::from_millis(50);
/// The time the one who stops has to finish writing the file.
const WRITTEN: Duration = Duration::from_millis(200);

/// Cancels `token` when `file` appears, on a thread that ends with the process. Work that ends after a long step calls
/// `waits` then, and a file that is written again, or taken away and put again, ends it at once.
pub fn on_file(file: PathBuf, token: Token, waits: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        while !file.exists() {
            std::thread::sleep(LOOK);
        }
        token.cancel();
        if !token.takes_second_stop() {
            return;
        }
        waits();
        let look = || -> Option<(u64, Option<SystemTime>)> {
            let m = std::fs::metadata(&file).ok()?;
            Some((m.len(), m.modified().ok()))
        };
        std::thread::sleep(WRITTEN);
        let mut first = look();
        loop {
            std::thread::sleep(LOOK);
            let now = look();
            if now.is_none() {
                first = None;
            } else if now != first {
                token.cancel_now();
                return;
            }
        }
    });
}
