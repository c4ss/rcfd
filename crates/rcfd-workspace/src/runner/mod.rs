//! Run service of the Studio (layer L2 of `docs/ui-restart-plan.md`, ADR 0123).
//!
//! One detached `rcfd-runner` process per project folder owns the runs: a queue in `runs/`, up to
//! `max_runs` concurrent `rcfd run` child processes under a thread and memory budget, pause, resume,
//! cancel and crash recovery. Clients ([`client::Client`]) and the runner talk through files only.

pub mod build;
pub mod client;
pub mod config;
pub mod mesh;
pub mod records;
#[allow(clippy::module_inception)]
pub mod runner;
pub mod site;
pub mod started_by;
pub mod store;
pub mod sys;
