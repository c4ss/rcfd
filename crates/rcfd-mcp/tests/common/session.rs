#![allow(dead_code)]
//! ADR 1370 (F-1281): one client of a line-based JSON-RPC server that sends without waiting, for the cancel checks of
//! `rcfd-mcp` and `rcfd serve`. Answers and the server's stderr are read by threads, with the time each line came.

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How long an answer may take before the check gives up.
pub const LONG: Duration = Duration::from_secs(300);
/// The registered limit of ADR 1370 M1, M2, M3 and S1: 1 s, in ms.
pub const STOP_MS: f64 = 1000.0;
/// The shortest uncancelled time a check of a cancel part way takes, in seconds.
pub const SHORTEST_S: f64 = 1.5;
/// How often a sample is taken again whose request had answered before its cancel was sent (ADR 1370 amendment 7).
pub const RETAKES: usize = 3;

pub struct Session {
    child: Child,
    to: Option<Box<dyn Write + Send>>,
    from: Receiver<(Instant, String)>,
    /// Answers read and not asked for yet.
    kept: Vec<(Instant, Value)>,
    err: Arc<Mutex<Vec<String>>>,
    /// The cancel notification: its method and the key of the id.
    by: (&'static str, &'static str),
}

pub fn lines(r: impl Read + Send + 'static) -> Receiver<(Instant, String)> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for l in BufReader::new(r).lines().map_while(Result::ok) {
            if tx.send((Instant::now(), l)).is_err() {
                break;
            }
        }
    });
    rx
}

impl Session {
    /// The server `cmd` over its stdin and stdout.
    pub fn stdio(cmd: &mut Command, by: (&'static str, &'static str)) -> Session {
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the server starts");
        let to = child.stdin.take().map(|w| Box::new(w) as Box<dyn Write + Send>);
        let from = lines(child.stdout.take().unwrap());
        Self::over(child, to, from, by)
    }

    /// The server `child` (its stderr piped) over another connection.
    pub fn over(
        mut child: Child,
        to: Option<Box<dyn Write + Send>>,
        from: Receiver<(Instant, String)>,
        by: (&'static str, &'static str),
    ) -> Session {
        let err = Arc::new(Mutex::new(Vec::new()));
        let (stderr, all) = (child.stderr.take().unwrap(), err.clone());
        std::thread::spawn(move || {
            for l in BufReader::new(stderr).lines().map_while(Result::ok) {
                all.lock().unwrap().push(l);
            }
        });
        Session {
            child,
            to,
            from,
            kept: Vec::new(),
            err,
            by,
        }
    }

    pub fn send(&mut self, id: &Value, method: &str, params: Value) {
        self.line(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
    }

    pub fn tool(&mut self, id: &Value, name: &str, args: Value) {
        self.send(id, "tools/call", json!({"name": name, "arguments": args}));
    }

    pub fn cancel(&mut self, id: &Value) {
        let (method, key) = self.by;
        self.line(&json!({"jsonrpc": "2.0", "method": method, "params": {key: id}}));
    }

    pub fn line(&mut self, v: &Value) {
        let to = self.to.as_mut().expect("open");
        to.write_all(format!("{v}\n").as_bytes()).unwrap();
        to.flush().unwrap();
    }

    /// The answer to `id` and when it came, waited for at most `most`.
    pub fn answer(&mut self, id: &Value, most: Duration) -> Option<(Instant, Value)> {
        let end = Instant::now() + most;
        loop {
            if let Some(i) = self.kept.iter().position(|(_, v)| v["id"] == *id) {
                return Some(self.kept.remove(i));
            }
            let left = end.saturating_duration_since(Instant::now());
            let (at, l) = self.from.recv_timeout(left).ok()?;
            self.kept.push((at, serde_json::from_str(&l).expect("a JSON answer")));
        }
    }

    /// Whether an answer to `id` is among those read (ask after the answer of a later request).
    pub fn answered(&self, id: &Value) -> bool {
        self.kept.iter().any(|(_, v)| v["id"] == *id)
    }

    /// The engine's records of cancelled requests; waits up to 2 s for one of `id`.
    pub fn record(&self, id: &Value) -> Vec<Value> {
        let t0 = Instant::now();
        loop {
            let r: Vec<Value> = self
                .err
                .lock()
                .unwrap()
                .iter()
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .filter(|v| v["event"] == "request_cancelled" && v["id"] == *id)
                .collect();
            if !r.is_empty() || t0.elapsed() > Duration::from_secs(2) {
                return r;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// The number of records of cancelled requests so far.
    pub fn records(&self) -> usize {
        let err = self.err.lock().unwrap();
        err.iter().filter(|l| l.contains("request_cancelled")).count()
    }

    /// Close the client's side and wait for the server to end: the answers not asked for and the exit code.
    pub fn close(mut self) -> (Vec<Value>, Option<i32>) {
        drop(self.to.take());
        while let Ok((at, l)) = self.from.recv_timeout(LONG) {
            self.kept.push((at, serde_json::from_str(&l).expect("a JSON answer")));
        }
        let code = self.child.wait().unwrap().code();
        (std::mem::take(&mut self.kept).into_iter().map(|k| k.1).collect(), code)
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        drop(self.to.take());
        // its own process, by its handle
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What a cancel part way through a request gave.
pub struct Cut {
    pub met: bool,
    pub stopped_ms: f64,
    /// The request had answered before its cancel was sent, which tells nothing about a stop: the seconds it took.
    pub early: Option<f64>,
}

/// [`cut`] of a request that changes nothing, taken again with the new time when it had answered before its cancel, at
/// most [`RETAKES`] times.
pub fn cut_again(
    s: &mut Session,
    what: &str,
    mut whole: f64,
    ping: (&str, Value),
    send: impl Fn(&mut Session, &Value),
) -> Cut {
    let mut taken = 0;
    loop {
        let c = cut(s, &format!("{what} {taken}"), whole, ping.clone(), &send);
        match c.early {
            Some(t) if taken < RETAKES => (whole, taken) = (t, taken + 1),
            _ => return c,
        }
    }
}

/// Send one request (by `send`) that takes `whole` seconds uncancelled, cancel it at 0.3 of that, and send `ping`
/// (method, params) right after: no answer, one record with the state running, the stop and the next answer within
/// the limit.
pub fn cut(
    s: &mut Session,
    what: &str,
    whole: f64,
    ping: (&str, Value),
    send: impl FnOnce(&mut Session, &Value),
) -> Cut {
    let (id, after) = (json!(format!("cut {what}")), json!(format!("after {what}")));
    let began = Instant::now();
    send(s, &id);
    std::thread::sleep(Duration::from_secs_f64(0.3 * whole));
    let t0 = Instant::now();
    s.cancel(&id);
    s.send(&after, ping.0, ping.1);
    let next = s
        .answer(&after, LONG)
        .map(|(at, _)| at.duration_since(t0).as_secs_f64() * 1e3);
    let answer = s.answered(&id).then(|| s.answer(&id, LONG).unwrap().0);
    if let Some(at) = answer.filter(|at| *at < t0) {
        let took = at.duration_since(began).as_secs_f64();
        println!("  {what}: answered after {took:.2} s, before its cancel at 0.3 of {whole:.2} s");
        return Cut {
            met: false,
            stopped_ms: f64::NAN,
            early: Some(took),
        };
    }
    let answered = answer.is_some();
    let rec = s.record(&id);
    let stopped = rec
        .first()
        .and_then(|r| r["stopped_after_ms"].as_f64())
        .unwrap_or(f64::NAN);
    let one = rec.len() == 1 && rec[0]["state"] == "running";
    let met = whole >= SHORTEST_S && !answered && one && stopped <= STOP_MS && next.is_some_and(|n| n <= STOP_MS);
    println!(
        "  {what}: {whole:.2} s uncancelled (at least {SHORTEST_S}); cancelled at 0.3 of it: answered {answered}, records {}, \
         state {}, stopped after {stopped} ms and the next request answered after {:.1} ms (limit {STOP_MS}): {}",
        rec.len(),
        rec.first().map_or(Value::Null, |r| r["state"].clone()),
        next.unwrap_or(f64::NAN),
        if met { "met" } else { "MISSED" }
    );
    Cut {
        met,
        stopped_ms: stopped,
        early: None,
    }
}

/// Every folder and file under `dir` with its bytes (`None`: a folder).
pub fn tree(dir: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            let rel = p.strip_prefix(dir).unwrap().to_string_lossy().replace('\\', "/");
            if p.is_dir() {
                out.insert(rel, None);
                stack.push(p);
            } else {
                out.insert(rel, Some(std::fs::read(&p).unwrap_or_default()));
            }
        }
    }
    out
}

/// The paths whose bytes or presence differ.
pub fn differ(a: &BTreeMap<String, Option<Vec<u8>>>, b: &BTreeMap<String, Option<Vec<u8>>>) -> Vec<String> {
    a.keys()
        .chain(b.keys())
        .filter(|k| a.get(*k) != b.get(*k))
        .cloned()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect()
}
