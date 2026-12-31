//! MCP server exposing the rcfd solver service as tools (F-090) with a
//! permission model (F-091).
//!
//! Transport: newline-delimited JSON-RPC 2.0 on stdio (`rcfd-mcp` binary) or
//! any reader/writer pair. Only `std` threads and `serde_json` are used.
//!
//! Error semantics: malformed requests, unknown tools and arguments that do not
//! match a tool's `inputSchema` are JSON-RPC errors (-32601 / -32602). Failures
//! while executing a valid call (validation problems, wrong run state, limits,
//! denied permission) are tool results with `isError: true` whose text is a
//! JSON object `{"error": {"code", "message", "data"?}}`.

pub mod edit_hook;
pub mod policy;
pub mod project;
mod solid;
pub mod waiting;

use policy::{Access, Policy, ToolCall};
use rcfd_api::requests::{self, Requests};
use rcfd_api::service::{RpcError, Service};
use rcfd_workspace::design::{JOURNALED, OF_RUNS};
use serde_json::{json, Map, Value};
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Protocol revision offered when the client does not state one.
pub const DEFAULT_PROTOCOL_VERSION: &str = "2025-06-18";

/// The protocol revisions the server speaks, the newest first: all that open with `initialize` (ADR 1598, F-1459). Revision
/// 2026-07-28 has no handshake and needs `server/discover`, which the server does not have.
pub const PROTOCOL_VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

/// The revision `initialize` answers with: the asked one if the server speaks it, else the newest it speaks.
fn protocol_version(asked: Option<&str>) -> &str {
    match asked {
        None => DEFAULT_PROTOCOL_VERSION,
        Some(v) if PROTOCOL_VERSIONS.contains(&v) => v,
        Some(_) => PROTOCOL_VERSIONS[0],
    }
}

// The built-in templates of `create_case` (and of the project tool `new_case`) live in the project workspace (ADR 0186
// G2), unchanged; re-exported here at their old paths.
pub use rcfd_workspace::templates::{LID_DRIVEN_CAVITY, TEMPLATES};

/// The first sentence of the `initialize` instructions without a project.
const INSTRUCTIONS: &str = "Clean-room open source CFD solver. create_case, adjust settings, check_mesh, run, then inspect residuals, fields and images.";

/// The first sentence with a project (ADR 0195 P3): the session tools it named are not offered there.
const PROJECT_FIRST: &str = "Clean-room open source CFD solver.";

/// The session tools that are not offered with a project (ADR 0173 D2 (b), ADR 0195 P1): every use of each needs a session
/// of the server's memory, or makes one, and the project tools offer its equivalent. They are neither listed nor callable
/// there; without a project the tool list is unchanged.
pub const SESSION_ONLY: [&str; 16] = [
    "create_case",
    "set_setting",
    "get_setting",
    "load_mesh",
    "check_mesh",
    "run",
    "status",
    "get_residuals",
    "get_field_stats",
    "export_vtk",
    "list_workflow_tasks",
    "create_workflow",
    "edit_workflow",
    "run_workflow_task",
    "run_headless",
    "render_image",
];

/// Session tools whose access class is `execute` with a project (ADR 0196 B; `design_run_operating_map` since ADR 0200
/// S9): there they evaluate on the project's runner, starting runs as `start_run` does (ADR 0189, ADR 0200). Without a
/// project they keep their class `write_files`, so the tool list without a project is unchanged.
pub const PROJECT_EXECUTE: [&str; 3] = ["design_run_study", "design_evaluate", "design_run_operating_map"];

/// The tools of the server's own that compute and are offered with a project (F-1458, ADR 1596 D7).
pub const COMPUTES: [&str; 6] = [
    "design_run_study",
    "design_evaluate",
    "design_run_operating_map",
    "design_uq",
    "design_sobol",
    "solid_run",
];

/// Added to the `initialize` instructions when the server has a project (ADR 0135).
const PROJECT_INSTRUCTIONS: &str = " This server also has a project folder: project_info and list_runs describe it; run_status, read_residuals, read_metrics, field_summary, render_field and compare_runs read runs; read_project_file gives a file with its hash, edit_case and write_note change files only if that hash still holds; new_case makes a case file in cases/; check_case_mesh and preview_mesh check and draw a case's mesh, import_mesh brings a mesh file into meshes/ and list_meshes lists them (a case's mesh settings change through edit_case, which checks the edited mesh); runner_config reads the run service's budgets and set_runner_config changes them (at the next runner start); start_run (which can make its case first), wait_run, pause_run, resume_run and cancel_run drive the project's run service; trash_run, trash_results and trash_case move a finished run, its results or a case file to the project trash, list_trash lists it, restore_trash moves an item back and empty_trash removes items for good (class delete, on no allow-list, so the client asks first); the tools that change the project take an optional reason, kept with the change in the project journal, and read_feed lists who changed what and why.";

pub(crate) struct Tool {
    pub(crate) name: &'static str,
    pub(crate) description: &'static str,
    pub(crate) access: Access,
    pub(crate) schema: fn() -> Value,
}

fn sess() -> Value {
    json!({"type": "string", "description": "Session id; defaults to the session made by the last create_case"})
}

pub(crate) fn obj(props: Value, required: &[&str]) -> Value {
    json!({"type": "object", "properties": props, "required": required, "additionalProperties": false})
}

/// The argument `design_ledger` of `design_run_study`, `design_evaluate` and `design_record` (F-1302, ADR 1376 D1).
fn study_ledger_arg() -> Value {
    let mut v = obj(
        json!({
            "file": {"type": "string", "description": "ledger file inside the sandbox, created on first use, e.g. fan/ledger.jsonl"},
            "param_units": {"type": "object", "description": "{parameter: unit} for every parameter; unit \"1\" for dimensionless"},
            "metric_units": {"type": "object", "description": "{metric: unit} for every report of the base case and every recorded metric"},
            "recorded": obj(
                json!({
                    "evaluator": {"type": "string"},
                    "evaluator_version": {"type": "string"},
                    "fidelity": {"type": "string", "enum": ["analytic", "reduced_order", "cfd"]}
                }),
                &["evaluator", "evaluator_version", "fidelity"],
            )
        }),
        &["file", "param_units", "metric_units"],
    );
    v["properties"]["recorded"]["description"] =
        json!("what computed the metrics given to design_record; needed when the study has such records");
    v["description"] = json!("also log every evaluation of the study, earlier ones included, in this design ledger");
    v
}

fn tools() -> Vec<Tool> {
    let mut t = vec![
        Tool {
            name: "list_cases",
            description: "List the benchmark and validation cases shipped with rcfd and the built-in case templates.",
            access: Access::Read,
            schema: || obj(json!({"dir": {"type": "string", "description": "cases directory (default: cases)"}}), &[]),
        },
        Tool {
            name: "create_case",
            description: "Create a simulation session from a template, TOML text, a settings object or a case file. Returns the session id and makes it the default session.",
            access: Access::Mutate,
            schema: || {
                obj(
                    json!({
                        "template": {"type": "string", "description": "built-in template name (see list_cases)"},
                        "toml": {"type": "string", "description": "case file text"},
                        "settings": {"type": "object", "description": "case settings as JSON"},
                        "path": {"type": "string", "description": "path of a .toml/.json case file inside the sandbox"}
                    }),
                    &[],
                )
            },
        },
        Tool {
            name: "set_setting",
            description: "Set one setting by dotted path, e.g. solver.alpha_u or boundaries.lid.velocity_value. Named entries (boundaries.<patch>, reports.<name>) are created on demand. Refused while a run is active.",
            access: Access::Mutate,
            schema: || obj(json!({"session": sess(), "path": {"type": "string"}, "value": {}}), &["path", "value"]),
        },
        Tool {
            name: "get_setting",
            description: "Read one setting by dotted path, or the whole settings tree when path is omitted.",
            access: Access::Read,
            schema: || obj(json!({"session": sess(), "path": {"type": "string"}}), &[]),
        },
        Tool {
            name: "load_mesh",
            description: "Use a mesh file (Gmsh .msh or an OpenFOAM polyMesh directory) instead of a generator.",
            access: Access::Mutate,
            schema: || {
                obj(
                    json!({"session": sess(), "path": {"type": "string"}, "scale": {"type": "number", "minimum": 0.0, "description": "coordinate scale factor"}}),
                    &["path"],
                )
            },
        },
        Tool {
            name: "check_mesh",
            description: "Build the mesh and return its quality report (non-orthogonality, skewness, aspect ratio, errors, warnings) and patch list.",
            access: Access::Read,
            schema: || obj(json!({"session": sess()}), &[]),
        },
        Tool {
            name: "run",
            description: "Start the solver and wait up to wait_seconds for it to finish. Returns the run state; a run that is still going keeps running in the background (poll with status).",
            access: Access::Execute,
            schema: || {
                obj(
                    json!({
                        "session": sess(),
                        "max_steps": {"type": "integer", "minimum": 1, "description": "stop after this many iterations/steps"},
                        "wait_seconds": {"type": "number", "minimum": 0.0, "description": "how long to block (default 30)"}
                    }),
                    &[],
                )
            },
        },
        Tool {
            name: "status",
            description: "Run state, iteration, time, latest residuals and report values.",
            access: Access::Read,
            schema: || obj(json!({"session": sess()}), &[]),
        },
        Tool {
            name: "get_residuals",
            description: "Monitor histories (res_u, res_p, continuity and report values) as x/y arrays; use since to fetch only newer samples.",
            access: Access::Read,
            schema: || {
                obj(
                    json!({"session": sess(), "names": {"type": "array", "items": {"type": "string"}}, "since": {"type": "number"}}),
                    &[],
                )
            },
        },
        Tool {
            name: "get_field_stats",
            description: "Min, max, mean and volume average of a field (ux, uy, uz, p, speed, ...).",
            access: Access::Read,
            schema: || obj(json!({"session": sess(), "name": {"type": "string"}}), &["name"]),
        },
        Tool {
            name: "export_vtk",
            description: "Write the current solution as a VTK .vtu file inside the sandbox and return its path.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({"session": sess(), "dir": {"type": "string"}, "name": {"type": "string"}}),
                    &[],
                )
            },
        },
        Tool {
            name: "list_workflow_tasks",
            description: "List the tasks of the session's set-up/run workflow with their state (not_run, done, failed, stale), dependencies and the next task to run; also lists the available templates and task kinds.",
            access: Access::Read,
            schema: || obj(json!({"session": sess()}), &[]),
        },
        Tool {
            name: "create_workflow",
            description: "Create the session's workflow from a template (mesh_to_results, channel_flow, empty), from a workflow document, or by loading a workflow file from the sandbox.",
            access: Access::Mutate,
            schema: || {
                obj(
                    json!({
                        "session": sess(),
                        "template": {"type": "string", "description": "mesh_to_results (default), channel_flow or empty"},
                        "workflow": {"type": "object", "description": "an rcfd-workflow document"},
                        "path": {"type": "string", "description": "workflow JSON file inside the sandbox"},
                        "name": {"type": "string"}
                    }),
                    &[],
                )
            },
        },
        Tool {
            name: "edit_workflow",
            description: "Insert a task into, or delete a task from, the session's workflow. Deleting is refused while other tasks depend on the task; inserting validates ids, kinds, dependencies and cycles.",
            access: Access::Mutate,
            schema: || {
                obj(
                    json!({
                        "session": sess(),
                        "action": {"type": "string", "enum": ["insert", "delete"]},
                        "task": {"type": "object", "description": "for insert: {id, kind, title?, deps?, params?}"},
                        "after": {"type": "string", "description": "for insert: id of the task to insert after (default: at the end)"},
                        "id": {"type": "string", "description": "for delete: task id"}
                    }),
                    &["action"],
                )
            },
        },
        Tool {
            name: "run_workflow_task",
            description: "Run one workflow task (and, by default, the prerequisite tasks that are not done), or all outstanding tasks when task is omitted. Stops at the first failing task and reports its message. Solve tasks run synchronously under the service limits.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "session": sess(),
                        "task": {"type": "string"},
                        "with_prerequisites": {"type": "boolean"},
                        "max_steps": {"type": "integer", "minimum": 1}
                    }),
                    &[],
                )
            },
        },
        Tool {
            name: "check_case_headless",
            description: "Check a case without running it (the --check-only launch): settings, simulation set-up and mesh quality. Give a session, or a case file path inside the sandbox. Returns the exit code the CLI would use (0 ok, 3 invalid, 4 bad mesh).",
            access: Access::Read,
            schema: || obj(json!({"session": sess(), "path": {"type": "string"}}), &[]),
        },
        Tool {
            name: "run_headless",
            description: "Run the session under the run-control contract: step and wall-clock limits, stop file, continue from a checkpoint, periodic/final checkpoints and a machine-readable status stream written to a file. Blocks until the run ends; returns the outcome (state, exit code, iterations) and the last status events.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "session": sess(),
                        "max_steps": {"type": "integer", "minimum": 1},
                        "max_elapsed_s": {"type": "number", "minimum": 0.0},
                        "stop_file": {"type": "string"},
                        "continue_from": {"type": "string", "description": "checkpoint file (steady or transient, laminar, k_epsilon or k_omega_sst)"},
                        "interpolate_case": {"type": "string", "description": "case file of the source mesh; with interpolate_checkpoint, initialise from that solution (F-115)"},
                        "interpolate_checkpoint": {"type": "string", "description": "checkpoint written for the source case"},
                        "interpolate_mode": {"type": "string", "enum": ["nonconservative", "conservative"]},
                        "checkpoint": {"type": "string"},
                        "checkpoint_every": {"type": "integer", "minimum": 1},
                        "status_path": {"type": "string", "description": "write the JSON-lines status stream here"},
                        "status_every": {"type": "integer", "minimum": 1},
                        "out_dir": {"type": "string", "description": "write solution.vtu, monitors and report.html here at the end"}
                    }),
                    &[],
                )
            },
        },
        Tool {
            name: "read_status_stream",
            description: "Summarise a status stream file (JSON lines, format rcfd-status) written by `rcfd run --status-json/--status-file` or run_headless: final state, exit code, iterations, last residuals, checkpoints and warnings.",
            access: Access::Read,
            schema: || obj(json!({"path": {"type": "string"}}), &["path"]),
        },
        Tool {
            name: "design_create_study",
            description: "Define a design study in a directory inside the sandbox (writes study.json): named parameters with bounds mapped to settings paths, operating conditions, objectives with robust mode (mean, worst, mean_plus_k_sigma, weighted), constraints and a sampler or optimiser (factorial, lhs, sobol, nelder_mead, differential_evolution). The base case is a case file or the settings of a session.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "dir": {"type": "string", "description": "study directory (study.json and evaluations.jsonl live here)"},
                        "base": {"type": "string", "description": "base case file inside the sandbox"},
                        "session": sess(),
                        "name": {"type": "string"},
                        "parameters": {"type": "array", "items": {"type": "object"}, "description": "{name, lo, hi, init?, path | targets:[{path, scale?, offset?}]}"},
                        "conditions": {"type": "array", "items": {"type": "object"}, "description": "{label, set:{settings path: value}}; default one condition 'base'"},
                        "objectives": {"type": "array", "items": {"type": "object"}, "description": "{metric, sense: min|max, weight?, robust?, k?, weights?}"},
                        "constraints": {"type": "array", "items": {"type": "object"}, "description": "{metric, cmp: <=|>=, limit, scale?}"},
                        "method": {"type": "object", "description": "{type, budget?, restarts?, seed?, pop?, levels?, n?}"},
                        "workers": {"type": "integer", "minimum": 1},
                        "chain": {"type": "boolean", "description": "start each condition from the previous converged one (default true)"},
                        "max_steps": {"type": "integer", "minimum": 1},
                        "overwrite": {"type": "boolean"}
                    }),
                    &["dir", "parameters", "objectives", "method"],
                )
            },
        },
        Tool {
            name: "design_create_variant",
            description: "Write a variant case file: a base case file, or a study with parameter values, plus settings overrides, validated through the settings tree. Returns the file path and the settings fingerprint. Refuses to replace an existing file unless overwrite is true.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "path": {"type": "string", "description": "variant case file to write (.toml or .json)"},
                        "base": {"type": "string"},
                        "dir": {"type": "string", "description": "study directory (instead of base)"},
                        "params": {"type": "object", "description": "parameter values of the study"},
                        "condition": {"type": "string"},
                        "overrides": {"type": "object", "description": "{settings path: value}"},
                        "name": {"type": "string"},
                        "overwrite": {"type": "boolean"}
                    }),
                    &["path"],
                )
            },
        },
        Tool {
            name: "design_run_operating_map",
            description: "Run an operating map: points over settings values (grid of axes, or an explicit list), each restarting from the previous converged solution; writes map.csv and map.json to out_dir and returns per-point status, restart kind, iterations and all report values. A repeated identical call returns the stored table without running. Bounded by max_design_evaluations.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "out_dir": {"type": "string"},
                        "base": {"type": "string", "description": "case file inside the sandbox"},
                        "dir": {"type": "string", "description": "study directory (instead of base) with params for a variant"},
                        "params": {"type": "object"},
                        "condition": {"type": "string"},
                        "overrides": {"type": "object"},
                        "axes": {"type": "array", "items": {"type": "object"}, "description": "{path, values} or {path, start, stop, count}; first axis slowest"},
                        "points": {"type": "array", "items": {"type": "object"}, "description": "explicit points, each {settings path: value}"},
                        "serpentine": {"type": "boolean"},
                        "on_failure": {"type": "string", "enum": ["continue", "stop"]},
                        "retry_cold": {"type": "boolean"},
                        "cold": {"type": "boolean"},
                        "max_steps": {"type": "integer", "minimum": 1}
                    }),
                    &["out_dir"],
                )
            },
        },
        Tool {
            name: "design_run_study",
            description: "Run the study's sampler or optimiser with the case solver, appending every evaluation to the study store; stops after max_evaluations new evaluations (bounded by max_design_evaluations) and continues from the store on the next call. Returns the best record and the Pareto front.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({"dir": {"type": "string"}, "max_evaluations": {"type": "integer", "minimum": 1}, "design_ledger": study_ledger_arg()}),
                    &["dir"],
                )
            },
        },
        Tool {
            name: "design_evaluate",
            description: "Evaluate one candidate of a study (all its operating conditions) with the case solver and store the result; a candidate already in the store is returned without running.",
            access: Access::WriteFiles,
            schema: || obj(json!({"dir": {"type": "string"}, "params": {"type": "object", "description": "{parameter name: value}"}, "design_ledger": study_ledger_arg()}), &["dir", "params"]),
        },
        Tool {
            name: "design_record",
            description: "Record metrics computed elsewhere (for example by running the case through the other tools) for a candidate of a study. Metric values must be finite numbers; give metrics for a single-condition study or conditions [{label, metrics}] for several.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "dir": {"type": "string"},
                        "params": {"type": "object"},
                        "metrics": {"type": "object"},
                        "conditions": {"type": "array", "items": {"type": "object"}},
                        "ok": {"type": "boolean"},
                        "note": {"type": "string"},
                        "design_ledger": study_ledger_arg()
                    }),
                    &["dir", "params"],
                )
            },
        },
        Tool {
            name: "design_get_metrics",
            description: "Metrics of one stored evaluation of a study (by record index or exact parameter values), or the table of an operating map (map_dir).",
            access: Access::Read,
            schema: || {
                obj(
                    json!({"dir": {"type": "string"}, "index": {"type": "integer", "minimum": 0}, "params": {"type": "object"}, "map_dir": {"type": "string"}}),
                    &[],
                )
            },
        },
        Tool {
            name: "design_compare_variants",
            description: "Compare stored evaluations of a study side by side: parameters, metrics per condition, exact metric differences against the first record and a ranking by the study objective (feasible first).",
            access: Access::Read,
            schema: || {
                obj(
                    json!({"dir": {"type": "string"}, "indices": {"type": "array", "items": {"type": "integer", "minimum": 0}}, "candidates": {"type": "array", "items": {"type": "object"}}}),
                    &["dir"],
                )
            },
        },
        Tool {
            name: "design_propose",
            description: "The next candidate(s) the study's sampler or optimiser asks for, given the evaluations stored so far. Deterministic and free of side effects; evaluate or record them, then call again. complete is true when the method has nothing more to ask.",
            access: Access::Read,
            schema: || obj(json!({"dir": {"type": "string"}}), &["dir"]),
        },
        Tool {
            name: "design_list_study",
            description: "Definition, evaluation counts, best feasible record and Pareto front indices of a study.",
            access: Access::Read,
            schema: || obj(json!({"dir": {"type": "string"}}), &["dir"]),
        },
        // ---- wave 46D (ADR 0121): design ledger
        Tool {
            name: "design_ledger_append",
            description: "Append one evaluated variant to a design ledger (a JSON-lines file in the sandbox, created on first use): named parameters and metrics with units, evaluator id and version, geometry/mesh hash, settings, verdict (ok, diverged, constraint_rejected, not_evaluated; a located reason is required unless ok), fidelity tier. The solver version and a timestamp are stamped. Returns the entry index.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "ledger": {"type": "string", "description": "ledger file inside the sandbox, e.g. fan/ledger.jsonl"},
                        "study": {"type": "string"},
                        "variant": {"type": "string"},
                        "kind": {"type": "string", "description": "evaluation (default) or a summary kind"},
                        "params": {"type": "array", "items": {"type": "object"}, "description": "[{name, value, unit}] (unit \"1\" for dimensionless)"},
                        "metrics": {"type": "array", "items": {"type": "object"}, "description": "[{name, value, unit}]; value may be null when the verdict is not ok"},
                        "evaluator": {"type": "string"},
                        "evaluator_version": {"type": "string"},
                        "solver_version": {"type": "string", "description": "default: this server's rcfd version"},
                        "geometry_hash": {"type": "string"},
                        "settings": {"type": "object", "description": "what is needed to re-run (case settings, overrides, operating point)"},
                        "verdict": {"type": "string", "enum": ["ok", "diverged", "constraint_rejected", "not_evaluated"]},
                        "reason": {"type": "string"},
                        "fidelity": {"type": "string", "enum": ["analytic", "reduced_order", "cfd"]},
                        "wall_s": {"type": "number", "minimum": 0.0},
                        "seed": {"type": "integer", "minimum": 0},
                        "provenance": {"type": "object"}
                    }),
                    &["ledger", "params", "metrics", "evaluator", "evaluator_version", "verdict", "fidelity"],
                )
            },
        },
        Tool {
            name: "design_ledger_query",
            description: "Read a design ledger: entries filtered by kind, verdict, study, evaluator and fidelity (paged), plus optionally the Pareto-optimal entries for [{metric, sense}], the best entry and running best-so-far trace for {metric, sense}, and the history of one parameter. Pareto and best use ok evaluation entries of one evaluator and tier with consistent units (filter first when the ledger mixes them). Torn or foreign lines are reported in skipped_lines.",
            access: Access::Read,
            schema: || {
                obj(
                    json!({
                        "ledger": {"type": "string"},
                        "kind": {"type": "string"},
                        "verdict": {"type": "string", "enum": ["ok", "diverged", "constraint_rejected", "not_evaluated"]},
                        "study": {"type": "string"},
                        "evaluator": {"type": "string"},
                        "fidelity": {"type": "string", "enum": ["analytic", "reduced_order", "cfd"]},
                        "offset": {"type": "integer", "minimum": 0},
                        "limit": {"type": "integer", "minimum": 0, "maximum": 1000},
                        "pareto": {"type": "array", "items": {"type": "object"}, "description": "[{metric, sense: min|max}]"},
                        "best": {"type": "object", "description": "{metric, sense: min|max}"},
                        "history": {"type": "string", "description": "parameter name"}
                    }),
                    &["ledger"],
                )
            },
        },
        Tool {
            name: "design_ledger_export",
            description: "Export the (filtered) entries of a design ledger to a CSV file (one column per parameter and metric with its unit; numbers round-trip exactly) or a JSON file inside the sandbox.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "ledger": {"type": "string"},
                        "out": {"type": "string"},
                        "format": {"type": "string", "enum": ["csv", "json"]},
                        "kind": {"type": "string"},
                        "verdict": {"type": "string", "enum": ["ok", "diverged", "constraint_rejected", "not_evaluated"]},
                        "study": {"type": "string"},
                        "evaluator": {"type": "string"},
                        "fidelity": {"type": "string", "enum": ["analytic", "reduced_order", "cfd"]}
                    }),
                    &["ledger", "out"],
                )
            },
        },
        Tool {
            name: "design_ledger_rerun_check",
            description: "Compare the metrics of a re-run (done with the entry's evaluator, settings and parameters) with ledger entry index: per metric recorded, new, absolute difference and whether it is within atol + rtol |recorded| (defaults 0: bit-identical); units, missing metrics and the verdict are checked too.",
            access: Access::Read,
            schema: || {
                obj(
                    json!({
                        "ledger": {"type": "string"},
                        "index": {"type": "integer", "minimum": 0},
                        "metrics": {"type": "array", "items": {"type": "object"}, "description": "[{name, value, unit}] of the re-run"},
                        "verdict": {"type": "string", "enum": ["ok", "diverged", "constraint_rejected", "not_evaluated"]},
                        "rtol": {"type": "number", "minimum": 0.0},
                        "atol": {"type": "number", "minimum": 0.0}
                    }),
                    &["ledger", "index", "metrics"],
                )
            },
        },
        // ---- end wave 46D
        // ---- F-339 (ADR 0784): tolerance and Sobol studies of a named evaluator
        Tool {
            name: "design_uq",
            description: "Run a tolerance study (the library's uq::run) of a named evaluator, now rcfd.fan_rom (the reduced-order axial fan), and record it in a design ledger inside the sandbox: uncertain inputs with uniform, truncated normal or beta distributions, Monte Carlo or replicated Latin hypercube sampling with a stopping rule on the standard error, then per metric the mean, sd, SE, quantiles with intervals and standardised regression coefficients, and the probability of violating each requirement. Every sample is a ledger entry and one uq_summary closes the study. Bounded by max_design_evaluations; a study name the ledger already holds is refused.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "ledger": {"type": "string", "description": "ledger file inside the sandbox, e.g. fan/ledger.jsonl"},
                        "name": {"type": "string", "description": "study name (the study of the ledger entries); must be new in the ledger"},
                        "evaluator": {"type": "string", "description": "rcfd.fan_rom"},
                        "evaluator_settings": {"type": "object", "description": "for rcfd.fan_rom: {fan: {n_blades, r_hub, r_tip, tip_gap, family: naca4|circular_arc, sections: [{radius, chord, stagger (rad), camber, camber_pos}]}, model?: {n_strips, cl_max, cd_normal, friction, annulus_drag, secondary_drag, tip_cd}, condition: {rpm, rho, nu, system_k, system_l, c0, observer_r, observer_theta (rad), n_scan}} in SI units"},
                        "params": {"type": "array", "items": {"type": "object"}, "description": "[{name, unit, dist}]; for rcfd.fan_rom the names stagger_common_deg (deg), chord_rel (1), tip_gap_delta (m); dist is {type: uniform, lo, hi}, {type: normal, mean, sd, lo?, hi?} or {type: beta, a, b, lo, hi}"},
                        "sampler": {"type": "string", "enum": ["monte_carlo", "lhs"], "description": "default monte_carlo"},
                        "seed": {"type": "integer", "minimum": 0, "description": "default 1"},
                        "stop": {"type": "object", "description": "{batch, max_samples, min_batches?, se_abs?, se_rel?, metrics?}: batches until the SE of the mean of every controlled metric is at most max(se_abs, se_rel |mean|), or max_samples"},
                        "quantiles": {"type": "array", "items": {"type": "number"}, "description": "probabilities in (0, 1); default [0.05, 0.5, 0.95]"},
                        "confidence": {"type": "number", "description": "confidence of the intervals, default 0.95"},
                        "requirements": {"type": "array", "items": {"type": "object"}, "description": "[{metric, cmp: <=|>=, limit}]"},
                        "workers": {"type": "integer", "minimum": 1, "description": "concurrent evaluations (the result does not depend on it); default 1"}
                    }),
                    &["ledger", "name", "evaluator", "evaluator_settings", "params", "stop"],
                )
            },
        },
        Tool {
            name: "design_sobol",
            description: "Estimate first-order and total Sobol sensitivity indices (the library's sensitivity::run) of a named evaluator, now rcfd.fan_rom (the reduced-order axial fan), and record the study in a design ledger inside the sandbox: independent uncertain inputs, the Monte Carlo design A, B, A_B^(i) at n (d + 2) evaluations, per metric the indices S and ST of every input with standard errors. Every evaluation is a ledger entry and one sobol_summary closes the study. Bounded by max_design_evaluations; a study name the ledger already holds is refused.",
            access: Access::WriteFiles,
            schema: || {
                obj(
                    json!({
                        "ledger": {"type": "string", "description": "ledger file inside the sandbox, e.g. fan/ledger.jsonl"},
                        "name": {"type": "string", "description": "study name (the study of the ledger entries); must be new in the ledger"},
                        "evaluator": {"type": "string", "description": "rcfd.fan_rom"},
                        "evaluator_settings": {"type": "object", "description": "for rcfd.fan_rom: {fan: {n_blades, r_hub, r_tip, tip_gap, family: naca4|circular_arc, sections: [{radius, chord, stagger (rad), camber, camber_pos}]}, model?: {n_strips, cl_max, cd_normal, friction, annulus_drag, secondary_drag, tip_cd}, condition: {rpm, rho, nu, system_k, system_l, c0, observer_r, observer_theta (rad), n_scan}} in SI units"},
                        "params": {"type": "array", "items": {"type": "object"}, "description": "[{name, unit, dist}]; for rcfd.fan_rom the names stagger_common_deg (deg), chord_rel (1), tip_gap_delta (m); dist is {type: uniform, lo, hi}, {type: normal, mean, sd, lo?, hi?} or {type: beta, a, b, lo, hi}"},
                        "n": {"type": "integer", "minimum": 0, "description": "rows of each of the matrices A and B (at least 2); the study makes n (d + 2) evaluations for d inputs"},
                        "seed": {"type": "integer", "minimum": 0, "description": "default 1"},
                        "workers": {"type": "integer", "minimum": 1, "description": "concurrent evaluations (the result does not depend on it); default 1"}
                    }),
                    &["ledger", "name", "evaluator", "evaluator_settings", "params", "n"],
                )
            },
        },
        // ---- end F-339
        Tool {
            name: "render_image",
            description: "Render a field as a PNG image (optionally with velocity vectors) and return it as an image content block.",
            access: Access::Read,
            schema: || {
                obj(
                    json!({
                        "session": sess(),
                        "field": {"type": "string", "description": "field name, default speed"},
                        "width": {"type": "integer", "minimum": 64, "maximum": 4096},
                        "vectors": {"type": "boolean"}
                    }),
                    &[],
                )
            },
        },
    ];
    // ADR 0873 D4 (F-405): the solid case tools, right after design_sobol
    let at = t
        .iter()
        .position(|x| x.name == "design_sobol")
        .map_or(t.len(), |i| i + 1);
    t.splice(at..at, solid::tools());
    t
}

/// ADR 0731 P3: `create_project`, listed only without a project (a server with a project already has one).
fn create_project_tool() -> Tool {
    Tool {
        name: "create_project",
        description: "Make an rcfd project folder: rcfd-project.json and the folders cases, meshes, runs, designs, notes and .rcfd. The folder may exist and hold other files; nothing is replaced, and the result lists what was already there. Refused when the folder already holds rcfd-project.json. Returns root, name, schema_version, created, solver_version_created and existing.",
        access: Access::WriteFiles,
        schema: || {
            obj(
                json!({
                    "path": {"type": "string", "description": "the project folder (inside the sandbox when the server has --root)"},
                    "name": {"type": "string", "description": "project name (default: the folder's name)"}
                }),
                &["path"],
            )
        },
    }
}

/// Check `value` against the small JSON Schema subset used by the tools
/// (`type`, `properties`, `required`, `additionalProperties`, `items`, `enum`,
/// `minimum`, `maximum`).
pub fn validate_args(schema: &Value, value: &Value, path: &str) -> Result<(), String> {
    if let Some(t) = schema.get("type").and_then(Value::as_str) {
        let ok = match t {
            "object" => value.is_object(),
            "array" => value.is_array(),
            "string" => value.is_string(),
            "boolean" => value.is_boolean(),
            "integer" => value.is_i64() || value.is_u64(),
            "number" => value.is_number(),
            _ => true,
        };
        if !ok {
            return Err(format!("'{path}' must be of type {t}"));
        }
    }
    if let Some(e) = schema.get("enum").and_then(Value::as_array) {
        if !e.contains(value) {
            return Err(format!("'{path}' must be one of {e:?}"));
        }
    }
    if let Some(x) = value.as_f64() {
        if schema.get("minimum").and_then(Value::as_f64).is_some_and(|m| x < m) {
            return Err(format!("'{path}' is below the minimum {}", schema["minimum"]));
        }
        if schema.get("maximum").and_then(Value::as_f64).is_some_and(|m| x > m) {
            return Err(format!("'{path}' is above the maximum {}", schema["maximum"]));
        }
    }
    if let (Some(props), Some(map)) = (schema.get("properties").and_then(Value::as_object), value.as_object()) {
        for r in schema
            .get("required")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if !map.contains_key(r) {
                return Err(format!("missing required argument '{r}'"));
            }
        }
        for (k, v) in map {
            match props.get(k) {
                Some(s) => validate_args(s, v, k)?,
                None if schema.get("additionalProperties") == Some(&json!(false)) => {
                    return Err(format!("unknown argument '{k}'"));
                }
                None => {}
            }
        }
    }
    if let (Some(items), Some(arr)) = (schema.get("items"), value.as_array()) {
        for (i, v) in arr.iter().enumerate() {
            validate_args(items, v, &format!("{path}[{i}]"))?;
        }
    }
    Ok(())
}

/// MCP server state.
pub struct McpServer {
    svc: Arc<Service>,
    policy: Policy,
    current: Mutex<Option<String>>,
    cases_dir: PathBuf,
    project: Option<project::ProjectTools>,
}

fn error_result(e: &RpcError) -> Value {
    let mut err = json!({"code": e.code, "message": e.message});
    if let Some(d) = &e.data {
        err["data"] = d.clone();
    }
    let body = json!({"error": err});
    json!({"content": [{"type": "text", "text": body.to_string()}], "structuredContent": body, "isError": true})
}

pub(crate) fn ok_result(v: Value) -> Value {
    json!({"content": [{"type": "text", "text": v.to_string()}], "structuredContent": v, "isError": false})
}

impl McpServer {
    /// Server over `svc` with the given permission policy.
    pub fn new(svc: Arc<Service>, policy: Policy) -> Self {
        McpServer {
            svc,
            policy,
            current: Mutex::new(None),
            cases_dir: PathBuf::from("cases"),
            project: None,
        }
    }

    /// Add the project tools of ADR 0135 for one project folder (`rcfd-mcp --project`); the session tools of
    /// [`SESSION_ONLY`] are then neither listed nor callable (ADR 0195 P1), and those of [`PROJECT_EXECUTE`] have the class
    /// `execute` (ADR 0196 B). Without this call the tool list and every answer are those of a server without a project.
    pub fn with_project(mut self, project: project::ProjectTools) -> Self {
        // ADR 1448 D3: the project tools have the server's cell limit
        let read_only = matches!(self.policy.approval, policy::Approval::ReadOnly);
        self.project = Some(
            project
                .with_max_cells(self.svc.config().max_cells)
                .with_read_only(read_only),
        );
        self
    }

    /// The project the project tools work on, if any.
    pub fn project(&self) -> Option<&project::ProjectTools> {
        self.project.as_ref()
    }

    fn all_tools(&self) -> Vec<Tool> {
        let mut t = tools();
        if self.project.is_some() {
            t.retain(|x| !SESSION_ONLY.contains(&x.name));
            for x in t.iter_mut().filter(|x| PROJECT_EXECUTE.contains(&x.name)) {
                x.access = Access::Execute;
            }
            t.extend(project::tools());
        } else {
            // ADR 0731 P3: a server without a project can make one; it is the last tool of that list
            t.push(create_project_tool());
        }
        t
    }

    /// Directory searched by `list_cases` by default.
    pub fn with_cases_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.cases_dir = dir.into();
        self
    }

    /// The solver service this server drives.
    pub fn service(&self) -> &Arc<Service> {
        &self.svc
    }

    /// Session used by tools that omit `session`, if any.
    pub fn current_session(&self) -> Option<String> {
        self.current.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Make `id` the default session (used by hosts that create sessions themselves).
    pub fn set_current_session(&self, id: Option<String>) {
        *self.current.lock().unwrap_or_else(|e| e.into_inner()) = id;
    }

    /// `tools/list` payload.
    pub fn tool_list(&self) -> Value {
        // in the written order of the tables, the same in every process: clients keep the list (ADR 1598)
        let list: Vec<Value> = self
            .all_tools()
            .iter()
            .map(|t| {
                json!({
                    "name": t.name,
                    "description": t.description,
                    "inputSchema": (t.schema)(),
                    "annotations": {
                        "readOnlyHint": t.access == Access::Read,
                        "destructiveHint": t.access == Access::Delete,
                        "idempotentHint": matches!(t.access, Access::Read),
                        "openWorldHint": false,
                        "title": t.name,
                    },
                    "_meta": {"rcfd/access": t.access.name(), "rcfd/needsApproval": t.access != Access::Read}
                })
            })
            .collect();
        json!({"tools": list})
    }

    fn session_id(&self, args: &Value) -> Result<String, RpcError> {
        if let Some(s) = args.get("session").and_then(Value::as_str) {
            return Ok(s.to_string());
        }
        self.current
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
            .ok_or_else(|| RpcError {
                code: 1001,
                message: "no session yet; call create_case first".into(),
                data: None,
            })
    }

    /// Execute a tool; the `Err` side is a JSON-RPC level error.
    pub fn call_tool(&self, name: &str, args: &Value) -> Result<Value, RpcError> {
        let all = self.all_tools();
        let Some(tool) = all.iter().find(|t| t.name == name) else {
            return Err(RpcError {
                code: -32602,
                message: format!("unknown tool '{name}'"),
                data: None,
            });
        };
        let empty = json!({});
        let args = if args.is_null() { &empty } else { args };
        // the Studio's own argument (ADR 1682 D4): it stands in docs/mcp-tools.md and not in the tool list
        let mut listed = args.clone();
        if name == "list_windows" {
            listed.as_object_mut().map(|a| a.remove("readings"));
        }
        validate_args(&(tool.schema)(), &listed, "arguments").map_err(|m| RpcError {
            code: -32602,
            message: format!("invalid arguments for {name}: {m}"),
            data: None,
        })?;
        let call = ToolCall {
            tool: tool.name,
            access: tool.access,
            args,
        };
        if let Err(denied) = self.policy.authorize(&call) {
            return Ok(error_result(&denied));
        }
        // ADR 1370 D5: a tool outside the project's changes the session or files as it goes, so its write counts as begun;
        // a project tool is cancellable until its first write, and so is `solid_run` (ADR 1416 D4); a cancelled
        // `run_headless` ends at its next step (ADR 1434 D2)
        let of_project = || self.project.is_some() && project::tools().iter().any(|t| t.name == name);
        if name == "run_headless" {
            rcfd_api::cancel::by_steps();
        } else if tool.access != Access::Read && name != "solid_run" && !of_project() {
            rcfd_api::cancel::begin_write();
        }
        // F-1458 (ADR 1596 D7, D8): with a project, no tool of the server's own writes into its `.rcfd`, and one that
        // computes without an estimate needs the person when the project has a budget
        let ws = self.project.as_ref().map(project::ProjectTools::workspace);
        let own = ws.filter(|_| !project::tools().iter().any(|t| t.name == name));
        let mut released = false;
        if let Some(ws) = own {
            let asked = match tool.access {
                Access::Read => Ok(()),
                _ => ws.outside_dot(args),
            };
            // amendment 3, E4: what replaces a whole file replaces nothing that the person changed unread
            let asked = asked.and_then(|()| self.replaces(ws, name, args));
            let asked = asked.and_then(|()| match COMPUTES.contains(&name) {
                true => ws.admit_tool(name, args).map(|r| released = r),
                false => Ok(()),
            });
            if let Err(e) = asked {
                return Ok(error_result(&e));
            }
        }
        let t0 = std::time::Instant::now();
        let out = match self.dispatch(tool.name, args) {
            Ok(v) => v,
            Err(e) => error_result(&e),
        };
        // what runs on the project's runner is counted by its runs
        if let Some(ws) = own.filter(|_| released && !PROJECT_EXECUTE.contains(&name)) {
            ws.count_tool(name, t0.elapsed().as_secs_f64());
        }
        // ADR 1681 R2: what this call may have changed is drawn by who may write, so that a server that only reads shows it
        if let Some(ws) = ws.filter(|_| tool.access != Access::Read && out["isError"] != true) {
            ws.draw_windows();
        }
        Ok(out)
    }

    /// Ask the person before a tool of the server's own replaces a file with a change that this client has not read (F-1458,
    /// ADR 1596 E4). An argument the tool itself refuses is left to it.
    fn replaces(&self, ws: &rcfd_workspace::Workspace, name: &str, args: &Value) -> Result<(), RpcError> {
        let of = |key: &str| {
            let given = args.get(key).and_then(Value::as_str)?;
            self.service().sandbox_path(given).ok()
        };
        let (files, no_hash) = match name {
            "design_create_variant" if args["overwrite"] == true => (of("path").into_iter().collect(), true),
            "design_ledger_export" => (of("out").into_iter().collect(), true),
            "solid_run" => (solid::outputs(self.service(), args), false),
            _ => (Vec::new(), false),
        };
        files.iter().try_for_each(|f| ws.replace_file(name, f, no_hash, args))
    }

    fn dispatch(&self, name: &str, args: &Value) -> Result<Value, RpcError> {
        let store = !matches!(self.policy.approval, policy::Approval::ReadOnly);
        if let Some(r) = self.project.as_ref().and_then(|p| p.call(name, args, store)) {
            return r;
        }
        let svc = &self.svc;
        let with = |extra: Value| -> Result<Value, RpcError> {
            let mut m = extra.as_object().cloned().unwrap_or_default();
            m.insert("session".into(), json!(self.session_id(args)?));
            Ok(Value::Object(m))
        };
        match name {
            "list_cases" => {
                let dir = args
                    .get("dir")
                    .and_then(Value::as_str)
                    .map(PathBuf::from)
                    .unwrap_or_else(|| self.cases_dir.clone());
                let dir = svc.sandbox_path(&dir.display().to_string())?;
                let cases = rcfd_io::cases::Registry::load(&dir)
                    .map(|r| {
                        r.list()
                            .iter()
                            .map(|c| json!({"id": c.id, "title": c.title, "roadmap": c.roadmap}))
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                let templates: Vec<&str> = TEMPLATES.iter().map(|t| t.0).collect();
                Ok(ok_result(json!({"cases": cases, "templates": templates})))
            }
            "create_case" => {
                let mut p = Map::new();
                if let Some(t) = args.get("template").and_then(Value::as_str) {
                    let Some((_, text)) = TEMPLATES.iter().find(|x| x.0 == t) else {
                        return Err(RpcError {
                            code: -32602,
                            message: format!("unknown template '{t}'"),
                            data: Some(json!({"templates": TEMPLATES.iter().map(|x| x.0).collect::<Vec<_>>()})),
                        });
                    };
                    p.insert("toml".into(), json!(text));
                }
                for k in ["toml", "settings", "path"] {
                    if let Some(v) = args.get(k) {
                        p.insert(k.into(), v.clone());
                    }
                }
                let r = svc.call("session.create", &Value::Object(p))?;
                let id = r["session"].as_str().unwrap_or_default().to_string();
                *self.current.lock().unwrap_or_else(|e| e.into_inner()) = Some(id.clone());
                Ok(ok_result(json!({"session": id})))
            }
            "set_setting" => {
                let p = with(json!({"path": args["path"], "value": args["value"]}))?;
                Ok(ok_result(svc.call("settings.set", &p)?))
            }
            "get_setting" => {
                let p = with(json!({"path": args.get("path").cloned().unwrap_or(Value::Null)}))?;
                Ok(ok_result(svc.call("settings.get", &p)?))
            }
            "load_mesh" => {
                let path = args["path"].as_str().unwrap_or_default();
                svc.sandbox_path(path)?;
                for (k, v) in [("mesh.source", json!("file")), ("mesh.file", json!(path))]
                    .into_iter()
                    .chain(args.get("scale").map(|s| ("mesh.scale", s.clone())))
                {
                    svc.call("settings.set", &with(json!({"path": k, "value": v}))?)?;
                }
                let chk = svc.call("mesh.check", &with(json!({}))?)?;
                Ok(ok_result(chk))
            }
            "check_mesh" => Ok(ok_result(svc.call("mesh.check", &with(json!({}))?)?)),
            "run" => {
                let mut p = json!({});
                if let Some(m) = args.get("max_steps") {
                    p["max_steps"] = m.clone();
                }
                let p = with(p)?;
                svc.call("run.start", &p)?;
                let wait = args.get("wait_seconds").and_then(Value::as_f64).unwrap_or(30.0);
                let st = svc.call("run.wait", &with(json!({"timeout_ms": (wait * 1000.0) as u64}))?)?;
                Ok(ok_result(st))
            }
            "status" => {
                let mut st = svc.call("run.status", &with(json!({}))?)?;
                if let Ok(r) = svc.call("reports.get", &with(json!({}))?) {
                    st["reports"] = r["reports"].clone();
                }
                Ok(ok_result(st))
            }
            "get_residuals" => {
                let mut p = Map::new();
                for k in ["names", "since"] {
                    if let Some(v) = args.get(k) {
                        p.insert(k.into(), v.clone());
                    }
                }
                Ok(ok_result(svc.call("monitors.get", &with(Value::Object(p))?)?))
            }
            "get_field_stats" => Ok(ok_result(
                svc.call("field.stats", &with(json!({"name": args["name"]}))?)?,
            )),
            "export_vtk" => {
                let mut p = Map::new();
                for k in ["dir", "name"] {
                    if let Some(v) = args.get(k) {
                        p.insert(k.into(), v.clone());
                    }
                }
                Ok(ok_result(svc.call("field.export_vtk", &with(Value::Object(p))?)?))
            }
            "list_workflow_tasks" => Ok(ok_result(svc.call("workflow.list", &with(json!({}))?)?)),
            "create_workflow" => {
                if let Some(path) = args.get("path") {
                    return Ok(ok_result(svc.call("workflow.load", &with(json!({"path": path}))?)?));
                }
                let mut p = Map::new();
                for k in ["template", "workflow", "name"] {
                    if let Some(v) = args.get(k) {
                        p.insert(k.into(), v.clone());
                    }
                }
                Ok(ok_result(svc.call("workflow.create", &with(Value::Object(p))?)?))
            }
            "edit_workflow" => match args["action"].as_str() {
                Some("insert") => {
                    let mut p = Map::new();
                    for k in ["task", "after"] {
                        if let Some(v) = args.get(k) {
                            p.insert(k.into(), v.clone());
                        }
                    }
                    Ok(ok_result(svc.call("workflow.insert", &with(Value::Object(p))?)?))
                }
                Some("delete") => Ok(ok_result(svc.call(
                    "workflow.delete",
                    &with(json!({"id": args.get("id").cloned().unwrap_or(Value::Null)}))?,
                )?)),
                _ => Err(RpcError {
                    code: -32602,
                    message: "action must be insert or delete".into(),
                    data: None,
                }),
            },
            "run_workflow_task" => {
                let mut p = Map::new();
                for k in ["task", "with_prerequisites", "max_steps"] {
                    if let Some(v) = args.get(k) {
                        p.insert(k.into(), v.clone());
                    }
                }
                Ok(ok_result(svc.call("workflow.run", &with(Value::Object(p))?)?))
            }
            "check_case_headless" => {
                let p = match args.get("path") {
                    Some(path) => json!({"path": path}),
                    None => with(json!({}))?,
                };
                Ok(ok_result(svc.call("run.check", &p)?))
            }
            "run_headless" => {
                let mut p = Map::new();
                for k in [
                    "max_steps",
                    "max_elapsed_s",
                    "stop_file",
                    "continue_from",
                    "interpolate_case",
                    "interpolate_checkpoint",
                    "interpolate_mode",
                    "checkpoint",
                    "checkpoint_every",
                    "status_path",
                    "status_every",
                    "out_dir",
                ] {
                    if let Some(v) = args.get(k) {
                        p.insert(k.into(), v.clone());
                    }
                }
                Ok(ok_result(svc.call("run.headless", &with(Value::Object(p))?)?))
            }
            "read_status_stream" => Ok(ok_result(svc.call("status.read", &json!({"path": args["path"]}))?)),
            "design_create_study"
            | "design_create_variant"
            | "design_run_operating_map"
            | "design_run_study"
            | "design_evaluate"
            | "design_record"
            | "design_get_metrics"
            | "design_compare_variants"
            | "design_propose"
            | "design_list_study"
            // wave 46D (ADR 0121)
            | "design_ledger_append"
            | "design_ledger_query"
            | "design_ledger_export"
            | "design_ledger_rerun_check" => {
                let method = match name {
                    "design_create_study" => "design.create_study",
                    "design_create_variant" => "design.create_variant",
                    "design_run_operating_map" => "design.run_map",
                    "design_run_study" => "design.run_study",
                    "design_evaluate" => "design.evaluate",
                    "design_record" => "design.record",
                    "design_get_metrics" => "design.get_metrics",
                    "design_compare_variants" => "design.compare",
                    "design_propose" => "design.propose",
                    "design_ledger_append" => "design.ledger_append",
                    "design_ledger_query" => "design.ledger_query",
                    "design_ledger_export" => "design.ledger_export",
                    "design_ledger_rerun_check" => "design.ledger_rerun_check",
                    _ => "design.list_study",
                };
                let mut p = args.clone();
                // a study can be made from the settings of the current session
                if name == "design_create_study" && args.get("base").is_none() && args.get("session").is_none() {
                    if let Some(id) = self.current_session() {
                        p["session"] = json!(id);
                    }
                }
                // ADR 0189 S1, ADR 0200 S8: in project mode a study's candidates and a map's points are evaluated on the
                // project's runner; ADR 0794: what the design tools store has its journal lines
                // ADR 1610: an answer with values of runs says what became of them
                let of_project = [&JOURNALED[..], &OF_RUNS].concat().contains(&method);
                if let Some(proj) = self.project.as_ref().filter(|_| of_project) {
                    return Ok(ok_result(proj.workspace().design_call(svc, method, &p)?));
                }
                Ok(ok_result(svc.call(method, &p)?))
            }
            // F-339 (ADR 0784): the two studies of a named evaluator are functions of the design tools, not service methods
            "solid_check" => Ok(ok_result(solid::check(svc, args)?)),
            "solid_run" => Ok(ok_result(solid::run(svc, args)?)),
            "design_uq" => Ok(ok_result(rcfd_api::design::tools::uq_study(svc, args)?)),
            "design_sobol" => Ok(ok_result(rcfd_api::design::tools::sobol_study(svc, args)?)),
            "create_project" => {
                let dir = svc.sandbox_path(args["path"].as_str().unwrap_or_default())?;
                let name = args.get("name").and_then(Value::as_str);
                Ok(ok_result(rcfd_workspace::create_project(&dir, name)?))
            }
            "render_image" => {
                let mut p = Map::new();
                for k in ["field", "width", "vectors"] {
                    if let Some(v) = args.get(k) {
                        p.insert(k.into(), v.clone());
                    }
                }
                let r = svc.call("render.png", &with(Value::Object(p))?)?;
                let meta = json!({"field": r["field"], "min": r["min"], "max": r["max"], "width": r["width"], "height": r["height"]});
                Ok(json!({
                    "content": [
                        json!({"type": "image", "data": r["data_base64"], "mimeType": "image/png"}),
                        {"type": "text", "text": meta.to_string()}
                    ],
                    "structuredContent": meta,
                    "isError": false
                }))
            }
            other => Err(RpcError {
                code: -32601,
                message: format!("tool '{other}' has no handler"),
                data: None,
            }),
        }
    }

    /// Handle one JSON-RPC message; `None` for notifications.
    pub fn handle(&self, req: &Value) -> Option<Value> {
        let id = req.get("id").cloned();
        let method = req.get("method").and_then(Value::as_str);
        let params = req.get("params").cloned().unwrap_or(Value::Null);
        let fail =
            |code: i64, msg: String| json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": msg}});
        let Some(method) = method else {
            return id.as_ref().map(|_| fail(-32600, "not a JSON-RPC request".into()));
        };
        id.as_ref()?;
        let result = match method {
            "initialize" => {
                let instructions = match self.project {
                    Some(_) => format!("{PROJECT_FIRST}{PROJECT_INSTRUCTIONS}"),
                    None => INSTRUCTIONS.to_string(),
                };
                json!({
                    "protocolVersion": protocol_version(params.get("protocolVersion").and_then(Value::as_str)),
                    "capabilities": {"tools": {"listChanged": false}},
                    "serverInfo": {"name": "rcfd", "version": env!("CARGO_PKG_VERSION")},
                    "instructions": instructions
                })
            }
            "ping" => json!({}),
            "tools/list" => self.tool_list(),
            "tools/call" => {
                let Some(name) = params.get("name").and_then(Value::as_str) else {
                    return Some(fail(-32602, "tools/call needs a tool name".into()));
                };
                match self.call_tool(name, params.get("arguments").unwrap_or(&Value::Null)) {
                    Ok(v) => v,
                    Err(e) => return Some(fail(e.code, e.message)),
                }
            }
            other => return Some(fail(-32601, format!("unknown method '{other}'"))),
        };
        Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
    }

    /// [`McpServer::serve`] for a client that can cancel a request with `notifications/cancelled` (F-1281, ADR 1370): a
    /// cancelled request gets no answer, unless its write has already begun. The answers and their order are those of
    /// `serve`.
    pub fn serve_cancellable(
        &self,
        reader: impl std::io::Read + Send + 'static,
        mut writer: impl Write,
    ) -> std::io::Result<()> {
        let requests = Requests::read(reader, requests::MCP);
        while let Some(request) = requests.take() {
            let request = request?;
            let resp = match &request.message {
                Ok(req) => requests.work(&request, || self.handle(req)).flatten(),
                Err(e) => Some(
                    json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": format!("parse error: {e}")}}),
                ),
            };
            if let Some(r) = resp {
                writeln!(writer, "{r}")?;
                writer.flush()?;
            }
        }
        self.svc.shutdown();
        Ok(())
    }

    /// Serve newline-delimited JSON-RPC until the reader closes.
    pub fn serve(&self, reader: impl std::io::Read, mut writer: impl Write) -> std::io::Result<()> {
        for line in std::io::BufReader::new(reader).lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            let resp = match serde_json::from_str::<Value>(&line) {
                Ok(req) => self.handle(&req),
                Err(e) => Some(
                    json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": format!("parse error: {e}")}}),
                ),
            };
            if let Some(r) = resp {
                writeln!(writer, "{r}")?;
                writer.flush()?;
            }
        }
        self.svc.shutdown();
        Ok(())
    }
}

#[cfg(test)]
mod design_tests;
#[cfg(test)]
mod tests;
