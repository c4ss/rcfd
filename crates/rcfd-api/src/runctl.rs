//! Headless launch and run-control contract (F-121): documented exit codes, check-only,
//! continue-from, stop file / wall-clock limit interrupts, and a machine-readable status stream.
//!
//! The same driver serves `rcfd run` (status stream on stdout with `--status-json`) and the
//! service method `run.headless` (used by the MCP server), so both produce identical events.
//! See `docs/run-control.md`.

use crate::case::{Case, Diagnostic};
use crate::sim::{Simulation, StepSummary};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

/// `format` field of every status event.
pub const STATUS_FORMAT: &str = "rcfd-status";
/// Version of the status event format.
pub const STATUS_VERSION: u32 = 1;

/// Process exit codes of `rcfd run` (and `exit_code` of the final status event).
pub mod exit {
    /// Finished: converged, or a transient run reached its end time.
    pub const OK: u8 = 0;
    /// Runtime or I/O failure, a moving mesh that was pressed flat ([`super::MESH_SQUEEZED`]), or a time step that
    /// collapsed ([`crate::time_watch::TIME_STEP_COLLAPSED`]).
    pub const FAIL: u8 = 1;
    /// Usage error (bad command line).
    pub const USAGE: u8 = 2;
    /// Invalid case file or settings.
    pub const INVALID: u8 = 3;
    /// The mesh failed its quality check.
    pub const BAD_MESH: u8 = 4;
    /// Steady run stopped without meeting its convergence targets.
    pub const NOT_CONVERGED: u8 = 5;
    /// The run diverged: a divergence guard ended it, or a residual or field is no longer finite.
    pub const DIVERGED: u8 = 6;
    /// Interrupted through the stop file (or the service); a checkpoint is written when supported.
    pub const INTERRUPTED: u8 = 7;
    /// The `--max-elapsed` wall-clock limit was reached.
    pub const TIME_LIMIT: u8 = 8;
}

/// Options of one headless launch.
#[derive(Debug, Clone, Default)]
pub struct RunOptions {
    /// Stop after this many steps of this launch (the run is then `step_limit`, not finished).
    pub max_steps: Option<usize>,
    /// Wall-clock limit in seconds.
    pub max_elapsed: Option<f64>,
    /// The run stops cleanly when this file exists.
    pub stop_file: Option<PathBuf>,
    /// Emit an `iteration` event every this many steps (0 = 10); the first five and the last always.
    pub status_every: usize,
    /// Write a restart file here at the end, when interrupted and every `checkpoint_every` steps.
    pub checkpoint: Option<PathBuf>,
    /// Steps between periodic checkpoints (0 = only at the end).
    pub checkpoint_every: usize,
    /// Output directory: with `output.write_interval` > 0 numbered snapshots go to `<out_dir>/snapshots`
    /// (newest `output.retain_snapshots` kept).
    pub out_dir: Option<PathBuf>,
    /// Informational fields copied into the `start` event (threads, continue-from, ...).
    pub info: Value,
    /// Directory of the opt-in time-series field store (`rcfd run --store-dir`, ADR 0130 D3); `None`: `<out_dir>/fields`.
    pub store_dir: Option<PathBuf>,
    /// Add `monitors: {report: value}` of the step to every `iteration` event (`rcfd run --status-monitors`,
    /// ADR 0130 D5). Off: the events are unchanged.
    pub status_monitors: bool,
}

/// `end_kind` of a run that ended because its moving mesh was pressed flat (F-1739, ADR 1795).
pub const MESH_SQUEEZED: &str = "mesh_squeezed";

/// Final result of a launch.
#[derive(Debug, Clone, PartialEq)]
pub struct RunOutcome {
    /// Process exit code (see [`exit`]).
    pub exit_code: u8,
    /// `converged`, `finished`, `not_converged`, `diverged`, `interrupted`, `time_limit`,
    /// `step_limit` or `failed`.
    pub state: &'static str,
    /// Iterations / steps completed in total (including a continued run).
    pub iterations: usize,
    /// Simulation time (transient).
    pub time: f64,
    /// Human readable reason.
    pub reason: String,
    /// Wall-clock seconds of this launch.
    pub elapsed_s: f64,
    /// The first turbulence quantity that left its range (ADR 1534): the numbers are then not a solution, whatever the state
    /// and the exit code say. `None` for a run in range.
    pub turbulence_runaway: Option<crate::turbulence_range::Runaway>,
    /// What ended a `failed` run, where a program should know it: [`MESH_SQUEEZED`] or
    /// [`TIME_STEP_COLLAPSED`](crate::time_watch::TIME_STEP_COLLAPSED).
    pub end_kind: Option<&'static str>,
}

impl RunOutcome {
    /// The outcome as the body of the `finish` event.
    pub fn to_json(&self) -> Value {
        let mut v = json!({
            "state": self.state, "exit_code": self.exit_code, "iterations": self.iterations,
            "time": self.time, "reason": self.reason, "elapsed_s": self.elapsed_s,
        });
        if let Some(r) = &self.turbulence_runaway {
            v["turbulence_runaway"] = r.to_json();
        }
        if let Some(k) = self.end_kind {
            v["end_kind"] = json!(k);
        }
        v
    }
}

/// The field store opened late (ADR 0373 D1, D2): the hook of ADR 0124 with its warning as an event.
fn open_deferred_store(
    sim: &Simulation,
    opts: &RunOptions,
    seq: &mut u64,
    elapsed: f64,
    sink: &mut dyn FnMut(&Value),
) -> Option<crate::fieldstore::Hook> {
    match crate::fieldstore::Hook::open(sim, opts.out_dir.as_deref(), opts.store_dir.as_deref()) {
        Some(Ok(h)) => Some(h),
        Some(Err(m)) => {
            sink(&event("warning", seq, elapsed, json!({ "message": m })));
            None
        }
        None => None,
    }
}

fn event(kind: &str, seq: &mut u64, elapsed: f64, body: Value) -> Value {
    *seq += 1;
    let mut v = json!({
        "format": STATUS_FORMAT, "version": STATUS_VERSION,
        "event": kind, "seq": *seq, "wall_s": elapsed,
    });
    if let (Some(o), Some(b)) = (v.as_object_mut(), body.as_object()) {
        for (k, x) in b {
            o.insert(k.clone(), x.clone());
        }
    }
    v
}

/// A status event (shared with the chain driver).
pub fn make_event(kind: &str, seq: &mut u64, elapsed: f64, body: Value) -> Value {
    event(kind, seq, elapsed, body)
}

fn lock_sim(m: &Mutex<Simulation>) -> std::sync::MutexGuard<'_, Simulation> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn diag(message: String) -> Diagnostic {
    Diagnostic {
        path: String::new(),
        line: None,
        message,
    }
}

/// Check a case without running it (`--check-only`): settings, simulation set-up and mesh quality.
/// Returns the exit code and a `check` status event.
pub fn check_only(case: &Case) -> (u8, Value) {
    let mut seq = 0;
    let mut diags: Vec<Diagnostic> = case.semantic_errors();
    // ADR 0156 D7: the pre-run pressure-lag estimate (on a copy of the solver) for the computed rule SV301; the simulation
    // is dropped before the mesh is built, as before
    let mut facts = None;
    if diags.is_empty() {
        match Simulation::new(case) {
            Ok(s) => facts = Some(crate::rules::SimFacts::of(&s)),
            Err(d) => diags = d,
        }
    }
    let mesh = if diags.is_empty() {
        match crate::sim::build_mesh(case) {
            Ok(m) => Some(m),
            Err(d) => {
                diags = d;
                None
            }
        }
    } else {
        None
    };
    let Some(mesh) = mesh else {
        let v = event(
            "check",
            &mut seq,
            0.0,
            json!({"ok": false, "exit_code": exit::INVALID, "diagnostics": diags, "rules": [], "mesh": null}),
        );
        return (exit::INVALID, v);
    };
    let q = crate::dynmesh::check_case_mesh(case, &mesh);
    rcfd_core::cancel::point();
    // ADR 0172 D2: the one list of set-up diagnostics (static rules, then SV301, SV302)
    let facts = facts.unwrap_or(crate::rules::SimFacts {
        lag: None,
        unlimited_linear_upwind: false,
        symmetry_sink: None,
        steep: None,
        wall_push: None,
        slow_inlet: None,
        slips: Vec::new(),
        open_planes: Vec::new(),
    });
    let rules = crate::rules::setup_diagnostics(case, &facts, &mesh, &q);
    let code = if !q.is_ok() {
        exit::BAD_MESH
    } else if crate::rules::has_errors(&rules) {
        exit::INVALID
    } else {
        exit::OK
    };
    let v = event(
        "check",
        &mut seq,
        0.0,
        json!({
            "ok": code == exit::OK, "exit_code": code, "cells": q.n_cells,
            "diagnostics": [], "rules": crate::rules::to_json(&rules),
            "mesh": serde_json::to_value(&q).unwrap_or(Value::Null),
        }),
    );
    (code, v)
}

/// The run-time watch of the set-up rule SV301 (ADR 0172 D1). The pre-run estimate is made at the step the controller is
/// expected to settle on, from the initial flow; a flow that has not developed yet, or a controller that settles elsewhere, is
/// not seen there. The watch looks again, on the present state, when the step has changed by a factor of 1.5 since its last
/// look (or since the first step), or has stayed within 2 % for 10 steps after changing by more than 5 %: the estimate is
/// [`Simulation::lag_estimate_next_step`] (on a copy of the solver: the run is not changed). It warns at most once per run.
#[derive(Debug)]
pub struct LagWatch {
    active: bool,
    fired: bool,
    basis: Option<f64>,
    prev: f64,
    stable: usize,
    evaluations: usize,
    steps: usize,
    plan: LookPlan,
}

/// When the watch looks inside a step of the run (F-1276, ADR 1455 E2). With a fixed step the flow can still develop until two
/// pressure correctors are too few; on a turning mesh only the estimate inside the step sees that.
#[derive(Debug, Default, Clone)]
pub struct LookPlan {
    /// Steps since the first look, counted from 1, and the count at the last look.
    since: usize,
    last: usize,
    courant: f64,
    looks: usize,
}

impl LookPlan {
    /// Courant number from which two correctors can be too few: the estimate stayed below 1 up to 5.3 (ADR 1455).
    pub const COURANT: f64 = 4.0;
    /// Growth of the Courant number since the last look that asks for the next one.
    pub const GROWTH: f64 = 1.2;
    /// Power iterations of a look.
    pub const ITERATIONS: usize = 20;

    /// Whether to look in the next step, after a step with the largest Courant number `courant`: at the first one of at least
    /// [`Self::COURANT`], then when the steps since then have tripled or the number has grown by [`Self::GROWTH`]; at most 5 looks
    /// and one more per 500 steps.
    pub fn due(&mut self, courant: f64) -> bool {
        if self.looks > 0 {
            self.since += 1;
        }
        // a number that is not finite is the divergence guard's
        if !courant.is_finite() || courant < Self::COURANT {
            return false;
        }
        let grown = self.looks == 0 || self.since >= 3 * self.last || courant >= Self::GROWTH * self.courant;
        if !grown || self.looks >= 5 + self.since / 500 {
            return false;
        }
        self.since = self.since.max(1);
        (self.last, self.courant) = (self.since, courant);
        self.looks += 1;
        true
    }
}

/// Steps of a stable step before the watch looks at a changed step (ADR 0172 D1).
const LAG_WATCH_STABLE_STEPS: usize = 10;

impl LagWatch {
    /// A watch for `sim`: active when SV301 applies to it ([`Simulation::lag_watch_applies`]) and the pre-run SV301 did not
    /// already fire (`pre_run_fired`).
    pub fn new(sim: &Simulation, pre_run_fired: bool) -> Self {
        LagWatch {
            active: sim.lag_watch_applies() && !pre_run_fired,
            fired: false,
            basis: None,
            prev: f64::NAN,
            stable: 0,
            evaluations: 0,
            steps: 0,
            plan: LookPlan::default(),
        }
    }

    /// Estimates made so far.
    pub fn evaluations(&self) -> usize {
        self.evaluations
    }

    /// Take the next step of the run, with a look inside it when one is due ([`LookPlan`]); the event body as from
    /// [`observe`](Self::observe).
    pub fn step(&mut self, sim: &mut Simulation) -> (StepSummary, Option<Value>) {
        let courant = (self.active && !self.fired).then(|| sim.lag_look_courant()).flatten();
        if !courant.is_some_and(|c| self.plan.due(c)) {
            return (sim.step(), None);
        }
        let (summary, look) = sim.step_with_lag_look(LookPlan::ITERATIONS);
        let dt = sim.last_step_dt().unwrap_or(f64::NAN);
        (summary, look.and_then(|p| self.warn(sim, &p, self.steps + 1, dt)))
    }

    fn warn(&mut self, sim: &Simulation, p: &crate::sim::LagPreflight, step: usize, dt: f64) -> Option<Value> {
        let d = crate::rules::lag_watch_rule(p, step, dt)?;
        let d = crate::rules::sv301_remedy(d, &sim.case, p.n_correctors);
        self.fired = true;
        let mut w = crate::rules::warnings_json(std::slice::from_ref(&d));
        let mut body = w.as_array_mut().and_then(|a| a.pop())?;
        body["fix"] = d.fix.unwrap_or(Value::Null);
        Some(body)
    }

    /// Call after each step. Returns the `warning` event body (`message`, `rule`, `path`, `category`, `fix`) the first time the
    /// estimate at the step the run has reached is at or above [`crate::rules::SV301_LEVEL`].
    pub fn observe(&mut self, sim: &Simulation) -> Option<Value> {
        if !self.active || self.fired {
            return None;
        }
        self.steps += 1;
        let dt = sim.last_step_dt().filter(|d| d.is_finite() && *d > 0.0)?;
        let basis = *self.basis.get_or_insert(dt);
        if self.prev.is_finite() && (dt / self.prev - 1.0).abs() < 0.02 {
            self.stable += 1;
        } else {
            self.stable = 0;
        }
        self.prev = dt;
        let ratio = dt / basis;
        let moved = (ratio - 1.0).abs() > 0.05;
        let look = !(1.0 / 1.5..1.5).contains(&ratio) || (self.stable >= LAG_WATCH_STABLE_STEPS && moved);
        if !look || sim.is_done() {
            return None;
        }
        self.basis = Some(dt);
        self.stable = 0;
        self.evaluations += 1;
        let p = sim.lag_estimate_next_step(crate::sim::LAG_PREFLIGHT_ITERATIONS)?;
        self.warn(sim, &p, self.steps, dt)
    }
}

/// Drive `sim` to its end, an interrupt or a limit, emitting status events to `sink`.
///
/// `should_stop` is polled between steps (the service passes its stop flag); the stop file and the
/// wall-clock limit of `opts` are checked in the same place. The simulation lock is held only for
/// one step at a time.
pub fn drive(
    sim: &Mutex<Simulation>,
    opts: &RunOptions,
    should_stop: &dyn Fn() -> bool,
    sink: &mut dyn FnMut(&Value),
) -> RunOutcome {
    let t0 = Instant::now();
    let mut seq = 0u64;
    let every = if opts.status_every == 0 { 10 } else { opts.status_every };
    {
        let mut g = lock_sim(sim);
        g.set_output_dir(opts.out_dir.clone());
        sink(&event(
            "start",
            &mut seq,
            0.0,
            json!({
                "cells": g.geom.n_cells(), "algorithm": g.case.get("solver.algorithm").unwrap_or(Value::Null),
                "steady": g.is_steady(), "start_iteration": g.iteration(), "info": opts.info,
                "case_hash": format!("{:016x}", g.case.tree.content_hash()),
            }),
        ));
    }
    // ADR 0373 D1 (F-476): a run whose [mesh.adapt] loop is pending changes its mesh in the first step, so its store is
    // opened after that step (or at the end when no step is taken, D2), on the mesh the run solves on
    let mut store_deferred = lock_sim(sim).adapt_pending();
    // ADR 0124: opt-in field store; None (and nothing else happens) unless output.store_* is set
    let mut store = if store_deferred {
        None
    } else {
        match crate::fieldstore::Hook::open(&lock_sim(sim), opts.out_dir.as_deref(), opts.store_dir.as_deref()) {
            Some(Ok(h)) => Some(h),
            Some(Err(m)) => {
                sink(&event("warning", &mut seq, 0.0, json!({ "message": m })));
                None
            }
            None => None,
        }
    };
    // setup warnings found before solving (rule engine), passed in `info.warnings` as objects with
    // `message`, `rule` and `path`
    if let Some(ws) = opts.info.get("warnings").and_then(Value::as_array) {
        for w in ws {
            sink(&event("warning", &mut seq, 0.0, w.clone()));
        }
    }
    // ADR 0172 D1: SV301 on the run's own state when the step moves; silent after the pre-run SV301
    let mut lag_watch = {
        let pre_run = opts
            .info
            .get("warnings")
            .and_then(Value::as_array)
            .is_some_and(|ws| ws.iter().any(|w| w["rule"] == "SV301"));
        LagWatch::new(&lock_sim(sim), pre_run)
    };
    // ADR 1385 D5, ADR 1539: SV305 and SV313 once more on the state at the end, if the state at the start did not give them
    let sink_rule = |g: &Simulation| g.symmetry_sink().as_ref().and_then(crate::rules::symmetry_sink_rule);
    let slowed_at_start = sink_rule(&lock_sim(sim)).is_some();
    let push_rule = |g: &Simulation| g.wall_push().and_then(|w| w.rule());
    let pushed_at_start = push_rule(&lock_sim(sim)).is_some();
    let finish = |state: &'static str, code: u8, reason: String| {
        let g = lock_sim(sim);
        RunOutcome {
            end_kind: match state {
                "failed" if g.mesh_squeezed() => Some(MESH_SQUEEZED),
                "failed" if g.time_step_collapsed() => Some(crate::time_watch::TIME_STEP_COLLAPSED),
                _ => None,
            },
            exit_code: code,
            state,
            iterations: g.iteration(),
            time: g.time(),
            reason,
            elapsed_s: t0.elapsed().as_secs_f64(),
            turbulence_runaway: g.turbulence_runaway().cloned(),
        }
    };
    let save = |seq: &mut u64, sink: &mut dyn FnMut(&Value), why: &str| {
        let Some(path) = &opts.checkpoint else { return };
        let g = lock_sim(sim);
        if !g.supports_restart() {
            // ADR 1395 D4: a run that had a file until then says so once, at its end, also when it ends by itself
            let refusal = g.restart_refusal();
            let at_end = refusal.as_ref().is_some_and(|r| r.1);
            if (at_end && why == "periodic") || !(at_end || matches!(why, "interrupted" | "time_limit" | "periodic")) {
                return;
            }
            let message = match refusal {
                Some((r, _)) => format!("this run cannot be restarted, no restart file is written: {r}"),
                None => "this run cannot be restarted (supported: steady SIMPLE/SIMPLEC, and transient PISO/PIMPLE without energy, scalars or statistics, each laminar or with k_epsilon or k_omega_sst)".into(),
            };
            sink(&event(
                "warning",
                seq,
                t0.elapsed().as_secs_f64(),
                json!({ "message": message }),
            ));
            return;
        }
        let keep = g
            .case
            .get("output.retain_checkpoints")
            .ok()
            .and_then(|v| v.as_u64())
            .unwrap_or(1) as usize;
        let numbered = why == "periodic" && keep > 1;
        let target = if numbered {
            let mut n = path.clone().into_os_string();
            n.push(format!(".{}", g.iteration()));
            PathBuf::from(n)
        } else {
            path.clone()
        };
        match g.save_restart(&target) {
            Ok(()) => {
                if numbered {
                    prune_numbered(path, keep);
                }
                sink(&event(
                    "checkpoint",
                    seq,
                    t0.elapsed().as_secs_f64(),
                    json!({"path": target.display().to_string(), "iteration": g.iteration(), "why": why}),
                ));
                // ADR 1395 D4: said once, with the file of the end
                if let Some(w) = g.restart_not_held_warning().filter(|_| why != "periodic") {
                    sink(&event("warning", seq, t0.elapsed().as_secs_f64(), w));
                }
            }
            Err(e) => sink(&event(
                "warning",
                seq,
                t0.elapsed().as_secs_f64(),
                json!({"message": format!("checkpoint failed: {e}")}),
            )),
        }
    };
    let (snapshot_every, retain_snapshots) = {
        let g = lock_sim(sim);
        let get = |p: &str| g.case.get(p).ok().and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        (get("output.write_interval"), get("output.retain_snapshots"))
    };
    let mut steps = 0usize;
    let mut pending: Option<Value> = None;
    let mut live = LiveMonitors::default();
    let mut outcome = loop {
        if should_stop() {
            break finish("interrupted", exit::INTERRUPTED, "stop requested".into());
        }
        if let Some(f) = opts.stop_file.as_ref().filter(|f| f.exists()) {
            break finish(
                "interrupted",
                exit::INTERRUPTED,
                format!("stop file {} found", f.display()),
            );
        }
        if let Some(m) = opts.max_elapsed {
            if t0.elapsed().as_secs_f64() >= m {
                break finish(
                    "time_limit",
                    exit::TIME_LIMIT,
                    format!("wall-clock limit of {m} s reached"),
                );
            }
        }
        if opts.max_steps.is_some_and(|m| steps >= m) {
            break finish("step_limit", exit::OK, format!("{steps} steps taken"));
        }
        let (step, looked) = {
            let mut g = lock_sim(sim);
            if g.is_done() {
                let (steady, conv) = (g.is_steady(), g.is_converged());
                let reason = g.stop_reason().unwrap_or("finished").to_string();
                let failure = g.failure().map(String::from);
                let diverged = g.diverged();
                drop(g);
                break if let (Some(f), true) = (&failure, diverged) {
                    // the PIMPLE/PISO divergence guard (ADR 0067) is a divergence, as non-finite residuals are
                    finish("diverged", exit::DIVERGED, f.clone())
                } else if let Some(f) = failure {
                    finish("failed", exit::FAIL, f)
                } else if conv {
                    finish("converged", exit::OK, reason)
                } else if !steady {
                    finish("finished", exit::OK, reason)
                } else {
                    finish("not_converged", exit::NOT_CONVERGED, reason)
                };
            }
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| lag_watch.step(&mut g))) {
                Ok(s) => s,
                Err(_) => {
                    drop(g);
                    break finish("failed", exit::FAIL, "solver panicked".into());
                }
            }
        };
        steps += 1;
        // run-time warnings of the step (ADR 0077: the pressure-lag check)
        for w in lock_sim(sim).take_runtime_warnings() {
            sink(&event("warning", &mut seq, t0.elapsed().as_secs_f64(), w));
        }
        let lag_warning = looked.or_else(|| lag_watch.observe(&lock_sim(sim)));
        if let Some(w) = lag_warning {
            sink(&event("warning", &mut seq, t0.elapsed().as_secs_f64(), w));
        }
        if store_deferred {
            store_deferred = false;
            store = open_deferred_store(&lock_sim(sim), opts, &mut seq, t0.elapsed().as_secs_f64(), sink);
        }
        if let Some(h) = &mut store {
            if let Err(m) = h.after_step(&lock_sim(sim), step.index, step.time) {
                sink(&event(
                    "warning",
                    &mut seq,
                    t0.elapsed().as_secs_f64(),
                    json!({ "message": format!("field store disabled: {m}") }),
                ));
                store = None;
            }
        }
        let steady_div = lock_sim(sim).steady_divergence_message();
        if let (Some(dir), true) = (&opts.out_dir, snapshot_every > 0) {
            if step.index % snapshot_every == 0 {
                let g = lock_sim(sim);
                let snaps = dir.join("snapshots");
                let name = format!("snapshot_{:08}", step.index);
                match g.export_vtu(&snaps, &name) {
                    Ok(path) => {
                        drop(g);
                        prune_snapshots(&snaps, retain_snapshots);
                        sink(&event(
                            "snapshot",
                            &mut seq,
                            t0.elapsed().as_secs_f64(),
                            json!({"path": path.display().to_string(), "index": step.index, "time": step.time}),
                        ));
                    }
                    Err(e) => sink(&event(
                        "warning",
                        &mut seq,
                        t0.elapsed().as_secs_f64(),
                        json!({"message": format!("snapshot failed: {e}")}),
                    )),
                }
            }
        }
        if let Some(dir) = &opts.out_dir {
            // ADR 0050: steps landed on output.write_times / output.write_time_interval write a snapshot
            loop {
                let mut g = lock_sim(sim);
                let Some(t) = g.take_write_landing() else { break };
                let snaps = dir.join("snapshots");
                let name = format!("snapshot_t{t:.9}");
                match g.export_vtu(&snaps, &name) {
                    Ok(path) => {
                        drop(g);
                        sink(&event(
                            "snapshot",
                            &mut seq,
                            t0.elapsed().as_secs_f64(),
                            json!({"path": path.display().to_string(), "index": step.index, "time": t}),
                        ));
                    }
                    Err(e) => sink(&event(
                        "warning",
                        &mut seq,
                        t0.elapsed().as_secs_f64(),
                        json!({"message": format!("snapshot failed: {e}")}),
                    )),
                }
            }
        }
        let mut body = json!({
            "index": step.index, "time": step.time, "res_u": step.res_u, "res_p": step.res_p,
            "continuity": step.continuity, "done": step.done,
        });
        if let Some((n, capped)) = lock_sim(sim).corrector_status() {
            // ADR 0156 D4: only with solver.corrector_control = "adaptive"
            body["correctors"] = json!(n);
            body["corrector_cap"] = json!(capped);
        }
        if let Some((n, capped)) = lock_sim(sim).outer_status() {
            // ADR 1388 D5: only with solver.outer_tolerance
            body["outer_iterations"] = json!(n);
            body["outer_cap"] = json!(capped);
        }
        lock_sim(sim).add_carried(&mut body); // F-1797: res_<name>, range_<name>
        if opts.status_monitors {
            // opt-in (ADR 0130 D5): the report values this step appended to the monitor store
            let sim = lock_sim(sim);
            let mut m: serde_json::Map<String, Value> = sim
                .step_report_values()
                .into_iter()
                .map(|(k, v)| (k, json!(v)))
                .collect();
            // ADR 1791 D3: a mean weighted with a flow that cancels
            m.extend(
                sim.step_reports_without_value()
                    .iter()
                    .map(|k| (k.clone(), Value::Null)),
            );
            drop(sim);
            body["monitors"] = Value::Object(m);
        }
        let due = step.index <= 5 || step.index % every == 0;
        if let (Some(dir), false, true) = (&opts.out_dir, step.done, due || step.index % 10 == 0) {
            live.write(&lock_sim(sim).monitors, dir);
        }
        if due || step.done {
            pending = None;
            sink(&event("iteration", &mut seq, t0.elapsed().as_secs_f64(), body));
        } else {
            pending = Some(body);
        }
        if let Some(why) = steady_div {
            // the steady divergence guard (ADR 0077, amendment 1: the driver ends the run)
            break finish("diverged", exit::DIVERGED, why);
        }
        let ran_away = lock_sim(sim).turbulence_stop().map(|r| r.message());
        if let Some(why) = ran_away {
            // turbulence.stop_on_runaway (F-1349, ADR 1425 D2)
            break finish("diverged", exit::DIVERGED, why);
        }
        let flat = Some(lock_sim(sim)).filter(|g| g.mesh_squeezed());
        if let Some(why) = flat.and_then(|g| g.failure().map(String::from)) {
            // F-1739, ADR 1795 D2: a gas solver gives no finite residuals for the step that was not made
            break finish("failed", exit::FAIL, why);
        }
        if !step.res_u.is_finite() || !step.res_p.is_finite() {
            // F-1686, ADR 1770 D1: whatever ended the step, such as an error of the moving mesh, is said
            let why = lock_sim(sim).failure().map(String::from);
            let why = why.unwrap_or_else(|| "residuals are not finite".into());
            break finish("diverged", exit::DIVERGED, why);
        }
        let failed = {
            let g = lock_sim(sim);
            let why = g.failure().filter(|_| step.done).map(String::from);
            why.map(|why| (why, g.diverged()))
        };
        if let Some((why, diverged)) = failed {
            // F-1650, ADR 1731 D3: before a limit of this launch is looked at
            break if diverged {
                finish("diverged", exit::DIVERGED, why)
            } else {
                finish("failed", exit::FAIL, why)
            };
        }
        if opts.checkpoint_every > 0 && steps % opts.checkpoint_every == 0 {
            save(&mut seq, sink, "periodic");
        }
    };
    // the last step is always reported, whatever the decimation
    if let Some(body) = pending {
        sink(&event("iteration", &mut seq, outcome.elapsed_s, body));
    }
    if matches!(
        outcome.state,
        "interrupted" | "time_limit" | "converged" | "not_converged" | "finished" | "step_limit"
    ) {
        save(&mut seq, sink, outcome.state);
    }
    if store_deferred {
        // ADR 0373 D2: no step was taken; the store of the base lattice, as before F-476
        store = open_deferred_store(&lock_sim(sim), opts, &mut seq, outcome.elapsed_s, sink);
    }
    // F-1315, ADR 1387: a run that ends with grown residuals says so in its reason, which every reader of the outcome shows
    let growth = lock_sim(sim).residual_growth().cloned();
    let growth = growth.filter(|_| !matches!(outcome.state, "diverged" | "failed"));
    if let Some(g) = &growth {
        outcome.reason = format!("{}; {}", outcome.reason, g.message(true));
    }
    // F-1340, ADR 1415 D3: likewise a run whose turbulence quantities ran away; one that ends with its own message keeps it
    if let (Some(r), false) = (
        &outcome.turbulence_runaway,
        matches!(outcome.state, "diverged" | "failed"),
    ) {
        outcome.reason = format!("{}; {}", outcome.reason, r.message());
    }
    // F-1652, ADR 1733 D2: a run whose last values are outside every sensible range says so
    let range = lock_sim(sim).value_out_of_range().cloned();
    let range = range.filter(|_| !matches!(outcome.state, "diverged" | "failed"));
    if let Some(r) = &range {
        outcome.reason = format!("{}; {}", outcome.reason, r.message());
    }
    // F-1350, ADR 1426: a run that has not settled names one outlet pressure behind a rotor as a possible cause
    let outlet = lock_sim(sim).rotor_outlet();
    let outlet = outlet.filter(|_| !matches!(outcome.state, "diverged" | "failed"));
    if let Some(f) = &outlet {
        outcome.reason = format!("{}; {}", outcome.reason, f.message());
    }
    // F-1623, ADR 1704 D7 and F-1644, ADR 1725 D4, and F-1646, ADR 1727 D4: a run that is not right in time says so;
    // F-1647, ADR 1728 D5: and a steady run that the floor of its pressure solves kept from converging
    let lagging = lock_sim(sim).time_notices();
    let bad = matches!(outcome.state, "diverged" | "failed");
    let lagging = if bad { Vec::new() } else { lagging };
    for l in &lagging {
        outcome.reason = format!("{}; {}", outcome.reason, l.message);
    }
    // F-1585, ADR 1774 amendment 9: said at the end, when it is known that it was most of the steps
    let most = lock_sim(sim).most_unsettled();
    if let Some(n) = most.filter(|_| !bad) {
        sink(&event("warning", &mut seq, outcome.elapsed_s, n.warning()));
    }
    if let Some(h) = store {
        if let Err(m) = h.finish(&lock_sim(sim)) {
            sink(&event(
                "warning",
                &mut seq,
                outcome.elapsed_s,
                json!({ "message": format!("field store: {m}") }),
            ));
        }
    }
    if !matches!(outcome.state, "diverged" | "failed") {
        let (slowed, pushed) = {
            let g = lock_sim(sim);
            (
                sink_rule(&g).filter(|_| !slowed_at_start),
                push_rule(&g).filter(|_| !pushed_at_start),
            )
        };
        for d in slowed.into_iter().chain(pushed) {
            let mut w = crate::rules::warnings_json(std::slice::from_ref(&d))[0].clone();
            w["message"] = json!(format!("found on the state at the end of the run: {}", d.message));
            w["fix"] = d.fix.unwrap_or(Value::Null);
            sink(&event("warning", &mut seq, outcome.elapsed_s, w));
        }
    }
    let mut body = outcome.to_json();
    body["ok"] = json!(outcome.exit_code == exit::OK);
    if let Some(c) = lock_sim(sim).corrector_summary() {
        // ADR 0156 D4: only with solver.corrector_control = "adaptive"
        body["correctors"] = c;
    }
    if let Some(g) = growth {
        body["residual_growth"] = g.to_json(true);
    }
    if let Some(r) = range {
        body["value_range"] = r.to_json();
    }
    if let Some(f) = outlet {
        body["rotor_outlet"] = f.to_json();
    }
    if let Some(n) = lock_sim(sim).unsettled_steps() {
        // ADR 1812 D5: the count alone; a notice, where there is one, has the same with its message
        body["unsettled_steps"] = n;
    }
    for l in lagging {
        body[l.key] = l.fields;
    }
    if let Some(c) = lock_sim(sim).outer_summary() {
        // ADR 1388 D5: only with solver.outer_tolerance
        body["outer_iterations"] = c;
    }
    if outcome.state == "diverged" {
        // machine-readable record of the guard trip (ADR 0077)
        if let Some(d) = lock_sim(sim).divergence_json() {
            body["divergence"] = d;
        }
    }
    sink(&event("finish", &mut seq, outcome.elapsed_s, body));
    outcome
}

/// Remove the oldest `snapshot_*.vtu` files of `dir` until at most `keep` remain (`keep` 0 = all kept).
fn prune_snapshots(dir: &Path, keep: usize) {
    if keep == 0 {
        return;
    }
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| {
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.starts_with("snapshot_") && n.ends_with(".vtu"))
                })
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    let excess = files.len().saturating_sub(keep);
    for f in files.into_iter().take(excess) {
        let _ = std::fs::remove_file(f);
    }
}

/// Remove the oldest numbered checkpoints `<path>.<iteration>` until at most `keep` remain.
fn prune_numbered(path: &Path, keep: usize) {
    let (Some(dir), Some(stem)) = (path.parent(), path.file_name().and_then(|n| n.to_str())) else {
        return;
    };
    let dir = if dir.as_os_str().is_empty() {
        Path::new(".")
    } else {
        dir
    };
    let prefix = format!("{stem}.");
    let mut files: Vec<(u64, PathBuf)> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok().map(|e| e.path()))
                .filter_map(|p| {
                    let n = p.file_name()?.to_str()?.strip_prefix(&prefix)?.parse::<u64>().ok()?;
                    Some((n, p))
                })
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    let excess = files.len().saturating_sub(keep);
    for (_, f) in files.into_iter().take(excess) {
        let _ = std::fs::remove_file(f);
    }
}

/// Residual and smallest and largest value of every carried quantity, for the line of an iteration (F-1797). The residual alone does
/// not show that a quantity grows.
pub fn carried_text(ev: &Value) -> String {
    let short = |v: f64| {
        if v.abs() < 1e5 {
            format!("{v:.4}")
        } else {
            format!("{v:.3e}")
        }
    };
    let fields = ev.as_object().into_iter().flatten();
    fields
        .filter_map(|(k, range)| {
            let name = k.strip_prefix("range_")?;
            let num = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
            Some(format!(
                "  res_{name} {:.3e} ({} to {})",
                num(&ev[format!("res_{name}")]),
                short(num(&range[0])),
                short(num(&range[1]))
            ))
        })
        .collect()
}

/// `monitors.csv` of a run that goes on (F-1797, ADR 1853 D7). The file at the end is that of [`write_results`].
#[derive(Default)]
struct LiveMonitors {
    /// End and duration of the last writing.
    last: Option<(Instant, std::time::Duration)>,
}

impl LiveMonitors {
    /// Writes the file as a whole: a reader sees the old or the new one. It takes at most a hundredth of the run; a file that
    /// cannot be replaced now, for example because it is open, is left for the next time.
    fn write(&mut self, monitors: &rcfd_post::monitors::MonitorStore, dir: &Path) {
        if self.last.is_some_and(|(end, took)| end.elapsed() < 100 * took) {
            return;
        }
        let start = Instant::now();
        let part = dir.join("monitors.csv.part");
        let written = std::fs::create_dir_all(dir)
            .and_then(|()| std::fs::write(&part, monitors.to_csv()))
            .and_then(|()| std::fs::rename(&part, dir.join("monitors.csv")));
        if written.is_err() {
            let _ = std::fs::remove_file(&part);
        }
        self.last = Some((Instant::now(), start.elapsed()));
    }
}

/// Write the standard result files (`solution.vtu`, `monitors.json/csv`, `report.html`; `motions/` for a run with motions)
/// to `dir`.
pub fn write_results(sim: &Simulation, dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(dir)?;
    sim.export_vtu(dir, "solution")?;
    crate::particle_run::write_run_outputs(sim, dir)?;
    if let Some(rep) = sim.chemistry_report() {
        std::fs::write(dir.join("chemistry.json"), rep.to_string())?;
    }
    std::fs::write(dir.join("monitors.json"), sim.monitors.to_json().to_string())?;
    std::fs::write(dir.join("report.html"), sim.html_report())?;
    std::fs::write(dir.join("monitors.csv"), sim.monitors.to_csv())?;
    crate::postproc::write_outputs(sim, dir)?;
    // F-1622, ADR 1703: only for a case with the table
    if let Some(m) = sim.iteration_means() {
        std::fs::write(dir.join(crate::iteration_means::FILE), m.to_json().to_string())?;
    }
    // F-1072, ADR 1260: only for a run with motions
    if let Some(r) = sim.motion_recorder() {
        r.write(dir)?;
    }
    Ok(())
}

/// Rebuild a case from a service journal (`journal.get` document): the `create` entry's source
/// followed by the recorded `set` / `remove` changes (journal playback, `rcfd run --journal`).
pub fn case_from_journal(journal: &Value, base_dir: &Path, sandbox: Option<&Path>) -> Result<Case, Vec<Diagnostic>> {
    if journal["format"] != "rcfd-journal" || journal["version"] != 1 {
        return Err(vec![diag("not an rcfd-journal version 1 document".into())]);
    }
    let entries = journal["entries"]
        .as_array()
        .ok_or_else(|| vec![diag("journal has no entries".into())])?;
    let first = entries.first().filter(|e| e["op"] == "create");
    let src = first.map_or(json!({}), |e| e["source"].clone());
    // a `path` source relative to the journal's folder, else (ADR 0735) the `source.resolved` file the service read
    let mut case = if let Some(file) = src["path"]
        .as_str()
        .and(crate::session_journal::source_file(journal, base_dir))
    {
        Case::load_with(file, sandbox)?
    } else if let Some(t) = src["toml"].as_str() {
        Case::parse_toml_with(t, base_dir, sandbox)?
    } else if src["settings"].is_object() {
        Case::from_json_with(&src["settings"], base_dir, sandbox)?
    } else {
        Case::new()
    };
    for e in entries.iter().skip(usize::from(first.is_some())) {
        let path = e["path"].as_str().unwrap_or_default();
        match e["op"].as_str() {
            Some("set") => case
                .set(path, e["value"].clone())
                .map_err(|err| vec![diag(format!("journal entry set {path}: {err}"))])?,
            Some("remove") => {
                let (coll, name) = path.rsplit_once('.').unwrap_or(("", path));
                case.tree
                    .remove_named(coll, name)
                    .map_err(|err| vec![diag(format!("journal entry remove {path}: {err}"))])?;
            }
            _ => {}
        }
    }
    let errs = case.semantic_errors();
    if errs.is_empty() {
        Ok(case)
    } else {
        Err(errs)
    }
}

/// Summarise a status stream (JSON lines of [`STATUS_FORMAT`] events): final state, exit code,
/// iterations, the last residuals and the warnings. Used by the MCP server and the CLI.
pub fn summarize_stream(text: &str) -> Result<Value, String> {
    let mut events = Vec::new();
    for (i, l) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let v: Value = serde_json::from_str(l).map_err(|e| format!("line {}: {e}", i + 1))?;
        if v["format"] != STATUS_FORMAT {
            return Err(format!("line {}: not an {STATUS_FORMAT} event", i + 1));
        }
        if v["version"] != STATUS_VERSION {
            return Err(format!("line {}: unsupported status version {}", i + 1, v["version"]));
        }
        events.push(v);
    }
    let last = |k: &str| events.iter().rev().find(|e| e["event"] == k).cloned();
    let finish = last("finish");
    let iter = last("iteration");
    let mut v = json!({
        "events": events.len(),
        "complete": finish.is_some(),
        "state": finish.as_ref().map_or(json!("running"), |f| f["state"].clone()),
        "exit_code": finish.as_ref().map_or(Value::Null, |f| f["exit_code"].clone()),
        "reason": finish.as_ref().map_or(Value::Null, |f| f["reason"].clone()),
        "divergence": finish.as_ref().map_or(Value::Null, |f| f["divergence"].clone()),
        "iterations": iter.as_ref().map_or(Value::Null, |f| f["index"].clone()),
        "last_iteration": iter,
        "checkpoints": events.iter().filter(|e| e["event"] == "checkpoint").count(),
        "warnings": events.iter().filter(|e| e["event"] == "warning").map(|e| e["message"].clone()).collect::<Vec<_>>(),
    });
    // ADR 1534: only for a run that ran away
    // of a chain the closing event, which names an earlier stage too
    let end = last("chain_finish").or_else(|| finish.clone());
    if let Some(r) = end.as_ref().and_then(|f| f.get("turbulence_runaway")) {
        v["turbulence_runaway"] = r.clone();
    }
    Ok(v)
}
