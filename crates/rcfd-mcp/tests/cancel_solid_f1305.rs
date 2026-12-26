//! ADR 1416 (F-1305): a cancel ends `solid_run` until its first write. C2 three small cases in the suite, C3 a cancel after
//! the first write, C1 (ignored, a record) 18 large cases of every analysis.

#[path = "common/session.rs"]
mod session;

use serde_json::{json, Value};
use session::*;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

const BY: (&str, &str) = ("notifications/cancelled", "requestId");
/// The places of the cancels in the time to the first write.
const PLACES: usize = 8;

/// The checks measure times: one at a time.
fn alone() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

const STEEL: &str = "[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n";
const CLAMP: &str = "[constraints.clamp]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n";
const TIP: &str = "[loads.tip]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, -1.0e5]\n";
const PUSH: &str = "[loads.end]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [-1.0e6, 0.0, 0.0]\n";
const OUT: &str = "[output]\nvtu = \"out.vtu\"\nreport = \"out.json\"\n";
const REPORT: &str = "[output]\nreport = \"out.json\"\n";
const MASS: &str = "[mass_properties]\nsets = [\"all\"]\n";

fn block(element: &str, n: [usize; 3], material: &str) -> String {
    format!(
        "title = \"f1305\"\n[mesh]\nelement = \"{element}\"\nlengths = [2.0, 0.5, 0.5]\ndivisions = {n:?}\n{material}"
    )
}

fn hex(n: usize, rest: &[&str]) -> String {
    block("hex8", [4 * n, n, n], STEEL) + &rest.concat()
}

fn cg(preconditioner: &str) -> String {
    format!(
        "[analysis]\ntype = \"static\"\n[solver]\nmethod = \"cg\"\npreconditioner = \"{preconditioner}\"\n\
         tolerance = 1e-10\nmax_iterations = 20000\n"
    )
}

fn reduction(n: usize) -> String {
    let table = "[reduction]\ninterface = \"xmax\"\nmodes = 5\nfile = \"part.cms\"\n";
    hex(n, &[CLAMP, table, REPORT])
}

/// The cases of C1. The part of `superelement` is the file `reduction` writes, put beside the case.
fn large() -> Vec<(&'static str, String)> {
    let soft = STEEL.replace("2.0e11", "2.0e9");
    let spin = "[nonlinear]\nstudy = \"transient\"\nstep = \"energy_momentum\"\nsteps = 6\ntime_step = 0.01\n\
                residual_tolerance = 1e-7\ninitial = \"steady_spin\"\nspin_speed = 6.283185307179586\n\
                spin_origin = [1.0, 0.25, 0.25]\n";
    let alloy = "[creep_materials.alloy]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n\
                 coefficient = 1.0e-24\nstress_exponent = 3.0\ntime_exponent = 0.0\n";
    let random = "[random_vibration]\nmodes = 6\ndamping_ratio = 0.02\nexcitation = \"force\"\n\
                  spectrum_frequencies = [0.0, 5000.0]\nspectrum_values = [1.0, 1.0]\nset = \"xmax\"\ncomponents = [\"z\"]\n";
    let harmonic = "[harmonic]\nmodes = 8\ndamping_ratio = 0.01\nfrequencies = [10.0, 100.0, 1000.0]\n";
    let direct = "[direct_harmonic]\nfrequencies = [10.0, 100.0, 1000.0]\nloss_factor = 0.02\n";
    let rotating = "[rotating]\naxis = [0.0, 0.0, 1.0]\nspeeds = [0.0, 50.0, 100.0, 150.0]\nmodes = 4\n";
    let on_part = "[superelements.root]\nfile = \"part.cms\"\nset = \"xmin\"\n";
    let shifted = STEEL.replace("[materials", "origin = [2.0, 0.0, 0.0]\n[materials");
    let steps = "[time_stepping]\ntime_step = 0.1\nsteps = 6\n";
    vec![
        ("reduction", reduction(12)),
        (
            "superelement",
            block("hex8", [48, 12, 12], &shifted) + TIP + on_part + OUT,
        ),
        ("static_direct", hex(20, &[CLAMP, TIP, OUT])),
        ("static_ic_fill", hex(40, &[CLAMP, TIP, &cg("ic_fill"), OUT])),
        ("static_amg", hex(50, &[CLAMP, TIP, &cg("amg"), OUT])),
        (
            "static_amg_tet10",
            block("tet10", [60, 15, 15], STEEL) + CLAMP + TIP + &cg("amg_quadratic") + OUT,
        ),
        (
            "modal",
            hex(16, &[CLAMP, "[analysis]\ntype = \"modal\"\nmodes = 8\n", OUT]),
        ),
        ("mass_properties", hex(16, &[CLAMP, TIP, MASS, OUT])),
        ("buckling", hex(12, &[CLAMP, PUSH, "[buckling]\nfactors = 2\n", OUT])),
        (
            "prestressed",
            hex(12, &[CLAMP, PUSH, "[prestressed_modal]\nmodes = 4\n", OUT]),
        ),
        ("rotating", hex(10, &[CLAMP, rotating, REPORT])),
        (
            "transient",
            hex(12, &[CLAMP, TIP, "[transient]\ntime_step = 1e-4\nsteps = 100\n", OUT]),
        ),
        ("harmonic", hex(12, &[CLAMP, TIP, harmonic, OUT])),
        ("direct_harmonic", hex(10, &[CLAMP, TIP, direct, OUT])),
        ("random", hex(10, &[CLAMP, TIP, random, OUT])),
        ("nonlinear", hex(12, &[CLAMP, TIP, "[nonlinear]\nsteps = 4\n", OUT])),
        ("nonlinear_transient", block("hex8", [32, 8, 8], &soft) + spin + OUT),
        ("creep", block("hex8", [32, 8, 8], alloy) + CLAMP + TIP + steps + OUT),
    ]
}

/// A new sandbox root with a server on it.
struct Place {
    root: PathBuf,
    s: Session,
    n: usize,
}

impl Place {
    fn new(name: &str) -> Place {
        let root = std::env::temp_dir().join(format!("rcfd-f1305-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd-mcp"));
        c.args(["--root", &root.to_string_lossy()]);
        let s = Session::stdio(&mut c, BY);
        Place { root, s, n: 0 }
    }

    /// Send `solid_run` of `case` into the new folder `out/<number>`: its id, the folder and when it was sent.
    fn send(&mut self, case: &str) -> (Value, PathBuf, Instant) {
        self.n += 1;
        let out = self.root.join(format!("{case}-out-{}", self.n));
        let id = json!(self.n);
        let args = json!({"path": self.root.join(format!("{case}.toml")), "out_dir": out});
        let t0 = Instant::now();
        self.s.tool(&id, "solid_run", args);
        (id, out, t0)
    }

    /// An uncancelled call: the time to its first write in seconds, its folder. The call must succeed.
    fn whole(&mut self, case: &str) -> (f64, PathBuf) {
        let (id, out, t0) = self.send(case);
        while !out.exists() && t0.elapsed() < LONG {
            std::thread::sleep(Duration::from_millis(1));
        }
        let first = t0.elapsed().as_secs_f64();
        let v = self.s.answer(&id, LONG).expect("an answer").1;
        assert_eq!(v["result"]["isError"], false, "{case}: {v}");
        (first, out)
    }

    /// [`PLACES`] cancels spread over the time to the first write: how many met it all, and the longest stop in ms.
    fn cuts(&mut self, case: &str, first: &mut f64, most: impl Fn(f64) -> f64) -> (usize, f64) {
        let (mut good, mut longest) = (0, 0.0f64);
        for k in 0..PLACES {
            for retake in 0..=3 {
                let before = tree(&self.root);
                let at = *first * (k as f64 + 0.5) / PLACES as f64;
                let (id, out, t0) = self.send(case);
                while !out.exists() && t0.elapsed().as_secs_f64() < at {
                    std::thread::sleep(Duration::from_millis(1));
                }
                let wrote = out.exists().then(|| t0.elapsed());
                self.s.cancel(&id);
                let after = json!(format!("after {}", self.n));
                self.s.send(&after, "ping", json!({}));
                self.s.answer(&after, LONG).expect("the next request is answered");
                if let Some((end, _)) = self.s.answer(&id, Duration::ZERO) {
                    // the load has fallen: the time to the first write is the new one, not that of the answer (ADR 1416)
                    let time = wrote.unwrap_or(end.duration_since(t0));
                    *first = first.min(time.as_secs_f64());
                    println!("  {case} {k}: answered; retake {retake} with {first:.2} s");
                    continue;
                }
                let rec = self.s.record(&id);
                let stopped = rec.first().and_then(|r| r["stopped_after_ms"].as_f64());
                let changed = before != tree(&self.root);
                let stopped = stopped.unwrap_or(f64::INFINITY);
                longest = longest.max(stopped);
                let met = rec.len() == 1 && rec[0]["state"] == "running" && stopped <= most(*first) && !changed;
                if !met {
                    println!(
                        "  {case} {k}: at {at:.2} s stopped after {stopped} ms, folder changed: {changed}, {rec:?}"
                    );
                }
                good += met as usize;
                break;
            }
        }
        println!(
            "  {case}: {first:.2} s to the first write; {good} of {PLACES} cancels stopped it and left the folder; the longest \
             stop {longest} ms (limit {:.0})",
            most(*first)
        );
        (good, longest)
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        // the server's own folder is only read by it: a failure leaves it in the temp area
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Every path below `dir`, with the bytes of the files.
fn tree(dir: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut all = BTreeMap::new();
    let mut open = vec![dir.to_path_buf()];
    while let Some(d) = open.pop() {
        for e in std::fs::read_dir(d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                open.push(p.clone());
                all.insert(p, None);
            } else {
                all.insert(p.clone(), Some(std::fs::read(&p).unwrap()));
            }
        }
    }
    all
}

#[test]
fn c2_a_cancel_ends_a_small_solid_run_and_leaves_the_folder() {
    let _one = alone();
    let mut p = Place::new("c2");
    let mut good = 0;
    let cases = [
        ("mass_properties", hex(12, &[CLAMP, TIP, MASS, OUT])),
        ("reduction", reduction(8)),
        ("nonlinear", hex(8, &[CLAMP, TIP, "[nonlinear]\nsteps = 4\n", OUT])),
    ];
    let all = cases.len() * PLACES;
    for (name, text) in cases {
        std::fs::write(p.root.join(format!("{name}.toml")), text).unwrap();
        let (mut first, _) = p.whole(name);
        good += p.cuts(name, &mut first, |f| f * 1e3 / 4.0).0;
    }
    println!("C2: {good} of {all}: {}", verdict(good == all));
    assert_eq!(good, all);
}

#[test]
fn c3_a_cancel_after_the_first_write_changes_nothing() {
    let _one = alone();
    let mut p = Place::new("c3");
    std::fs::write(p.root.join("m.toml"), hex(8, &[CLAMP, TIP, MASS, OUT])).unwrap();
    let (_, plain) = p.whole("m");
    // the report names the folder of its files
    let files = |d: &Path| -> Vec<(String, String)> {
        let own = d.file_name().unwrap().to_string_lossy().into_owned();
        let file = |(f, b): (PathBuf, Option<Vec<u8>>)| {
            let text = String::from_utf8(b.unwrap()).unwrap().replace(&own, "<out>");
            (f.file_name().unwrap().to_string_lossy().into_owned(), text)
        };
        tree(d).into_iter().map(file).collect()
    };
    let want = files(&plain);
    // the writes take some milliseconds: calls are made until a cancel is sent between the first one and the answer
    let (mut within, mut good, mut calls) = (0, 0, 0);
    while within < 3 && calls < 30 {
        calls += 1;
        let (id, out, t0) = p.send("m");
        while !out.exists() && t0.elapsed() < LONG {
            std::hint::spin_loop();
        }
        p.s.cancel(&id);
        let sent = Instant::now();
        let (at, v) = p.s.answer(&id, LONG).expect("a call that has begun to write answers");
        within += (sent < at) as usize;
        good += (v["result"]["isError"] == false && files(&out) == want) as usize;
    }
    let met = want.len() == 3 && within >= 3 && good == calls;
    println!(
        "C3: {good} of {calls} calls answered with the {} files of the uncancelled one; {within} cancels were sent before \
         the answer (at least 3): {}",
        want.len(),
        verdict(met)
    );
    assert!(met);
}

/// ADR 1416 C1. `F1305_CASES`, a list of names divided by commas, takes some of the cases only.
#[test]
#[ignore = "ADR 1416 C1, a record: 18 large cases, about an hour"]
fn c1_a_cancel_ends_a_large_solid_run_wherever_it_comes() {
    let _one = alone();
    let mut p = Place::new("c1");
    let only = std::env::var("F1305_CASES").unwrap_or_default();
    let (mut good, mut all, mut longest) = (0, 0, 0.0f64);
    for (name, text) in large() {
        std::fs::write(p.root.join(format!("{name}.toml")), text).unwrap();
        if !only.is_empty() && name != "reduction" && !only.split(',').any(|o| o == name) {
            continue;
        }
        let (mut first, out) = p.whole(name);
        if name == "reduction" {
            std::fs::copy(out.join("part.cms"), p.root.join("part.cms")).unwrap();
        }
        // the files of the uncancelled call are large, and each comparison of the tree reads them
        std::fs::remove_dir_all(&out).unwrap();
        let (g, l) = p.cuts(name, &mut first, |_| STOP_MS);
        good += g;
        all += PLACES;
        longest = longest.max(l);
    }
    println!(
        "C1: {good} of {all}, the longest stop {longest} ms: {}",
        verdict(good == all)
    );
    assert_eq!(good, all);
}
