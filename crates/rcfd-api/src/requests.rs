//! The requests of one client, read by a thread of its own so that a cancel reaches a request that waits or runs
//! (F-1281, ADR 1370 D1, D7, D8). Both servers use it: `rcfd-mcp` and `rcfd serve`.
//!
//! The reader parses the lines, gives each request a [`Token`] and queues it; the cancel notification marks a token and
//! is not queued. The caller is the one worker: it takes the requests in the order they came and answers each before the
//! next, so a client that never cancels sees the answers of a server that reads and answers in one loop.

use rcfd_core::cancel::{self, Token};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// How a protocol cancels a request: the notification's method and the parameter with the request's id.
#[derive(Debug, Clone, Copy)]
pub struct CancelBy {
    /// The method of the notification.
    pub method: &'static str,
    /// The key of the request's id in its `params`.
    pub id: &'static str,
}

/// `notifications/cancelled` of the Model Context Protocol (revision 2025-11-25, "Cancellation").
pub const MCP: CancelBy = CancelBy {
    method: "notifications/cancelled",
    id: "requestId",
};
/// `$/cancelRequest` of `rcfd serve`.
pub const SERVE: CancelBy = CancelBy {
    method: "$/cancelRequest",
    id: "id",
};

/// The open requests: their tokens by the JSON text of the id (`1` and `"1"` are two ids).
type Open = Arc<Mutex<HashMap<String, Token>>>;

fn lock(m: &Mutex<HashMap<String, Token>>) -> MutexGuard<'_, HashMap<String, Token>> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// One message of the client.
#[derive(Debug)]
pub struct Request {
    /// The message, or the parser's error.
    pub message: Result<Value, serde_json::Error>,
    /// The key and token of a request that can be cancelled.
    open: Option<(String, Token)>,
}

/// The messages of one client in the order they came.
#[derive(Debug)]
pub struct Requests {
    queue: Receiver<std::io::Result<Request>>,
    open: Open,
}

impl Requests {
    /// Read `reader` on a thread of its own until it ends, fails or the worker is gone.
    pub fn read(reader: impl Read + Send + 'static, by: CancelBy) -> Self {
        let (tx, queue) = channel();
        let open = Open::default();
        let theirs = open.clone();
        std::thread::spawn(move || read_lines(reader, by, &theirs, &tx));
        Requests { queue, open }
    }

    /// The next message, waited for; `None` when the client has closed its side and everything it sent was taken.
    pub fn take(&self) -> Option<std::io::Result<Request>> {
        self.queue.recv().ok()
    }

    /// Do the work of `request`: its result, or `None` when it was cancelled, which is then on record.
    pub fn work<T>(&self, request: &Request, work: impl FnOnce() -> T) -> Option<T> {
        let Some((key, token)) = &request.open else {
            return Some(work());
        };
        let t0 = Instant::now();
        let waiting = token.is_cancelled();
        let done = if waiting { None } else { cancel::run(token, work) };
        let mut open = lock(&self.open);
        // a later request may have taken the same id
        if open.get(key).is_some_and(|t| t.same(token)) {
            open.remove(key);
        }
        drop(open);
        if done.is_none() {
            record(request, token, (!waiting).then(|| t0.elapsed()));
        }
        done
    }
}

fn read_lines(reader: impl Read, by: CancelBy, open: &Open, tx: &Sender<std::io::Result<Request>>) {
    for line in BufReader::new(reader).lines() {
        let line = match line {
            Ok(l) => l,
            Err(e) => {
                let _ = tx.send(Err(e));
                return;
            }
        };
        if line.trim().is_empty() {
            continue;
        }
        let message = serde_json::from_str::<Value>(&line);
        let method = message
            .as_ref()
            .ok()
            .and_then(|m| m.get("method"))
            .and_then(Value::as_str);
        let id = message.as_ref().ok().and_then(|m| m.get("id"));
        if method == Some(by.method) && id.is_none() {
            // an unknown, answered or missing id is ignored
            let of = message.as_ref().ok().and_then(|m| m.get("params")?.get(by.id));
            if let Some(token) = of.and_then(|i| lock(open).get(&i.to_string()).cloned()) {
                token.cancel();
            }
            continue;
        }
        // MCP: `initialize` must not be cancelled
        let open = id.filter(|_| method.is_some_and(|m| m != "initialize")).map(|i| {
            let (key, token) = (i.to_string(), Token::new());
            lock(open).insert(key.clone(), token.clone());
            (key, token)
        });
        if tx.send(Ok(Request { message, open })).is_err() {
            return;
        }
    }
}

/// The engine's record of a cancel that took effect: one JSON line on stderr after the work has ended. `ran`: how long
/// the work ran, `None` when it had not begun.
fn record(request: &Request, token: &Token, ran: Option<Duration>) {
    let ms = |d: Duration| (d.as_secs_f64() * 1e4).round() / 10.0;
    let m = request.message.as_ref().unwrap_or(&Value::Null);
    let stopped = ran.and_then(|_| token.since_cancel()).unwrap_or_default();
    let line = json!({
        "event": "request_cancelled",
        "id": m["id"],
        "method": m["method"],
        "tool": m["params"]["name"],
        "state": if ran.is_some() { "running" } else { "waiting" },
        "ran_ms": ms(ran.unwrap_or_default()),
        "stopped_after_ms": ms(stopped),
    });
    // a client that closed its end of stderr does not stop the server
    let _ = std::io::stderr().write_all(format!("{line}\n").as_bytes());
}
