//! `rcfd-mcp`: MCP server on stdio.
//!
//! Options: `--root <dir>` confine file access, `--read-only` refuse mutating
//! tools, `--max-cells <n>`, `--max-steps <n>`, `--max-run-seconds <s>`,
//! `--cases <dir>`, `--project <dir>` add the project tools of ADR 0135 for that project folder, `--client <name>` the
//! actor client its journal lines name (default `mcp`; the Studio passes `studio`, ADR 0801 Addendum 23), `--studio
//! <program>` the Studio that the window tools start when none has the project open (F-1521, ADR 1625).
//! `--edit-hook [<dir>]` instead answers one Claude Code `PreToolUse` hook input on stdin (the plugin's edit hook,
//! ADR 0195 P6) and exits. With `RCFD_MCP_WAIT=1` in the environment and a `--project` folder that is not a project the
//! server waits for one (F-1595, ADR 1680).

use rcfd_api::service::{Service, ServiceConfig};
use rcfd_mcp::{policy::Policy, project::ProjectTools, waiting, McpServer};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // ADR 0195 P6: the plugin's edit hook, before anything else (no service, no project tools)
    if let Some(i) = args.iter().position(|a| a == "--edit-hook") {
        let folder = args.get(i + 1).map(String::as_str).filter(|a| !a.starts_with("--"));
        let mut input = Vec::new();
        if let Err(e) = std::io::stdin().read_to_end(&mut input) {
            eprintln!("rcfd edit hook: stdin: {e}; the call is not checked");
            return ExitCode::from(rcfd_mcp::edit_hook::NOT_READ);
        }
        let env = std::env::var("CLAUDE_PROJECT_DIR").ok();
        let o = rcfd_mcp::edit_hook::decide(&input, folder, env.as_deref());
        if !o.stderr.is_empty() {
            eprintln!("{}", o.stderr);
        }
        return ExitCode::from(o.code);
    }
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("rcfd-mcp: MCP server (stdio)\n\nOPTIONS:\n    --root <dir>            confine all file access to <dir>\n    --read-only             refuse tools that change state\n    --max-cells <n>         refuse larger meshes (default 2000000)\n    --runner-max-cells <n>  with --project: refuse design cases with a larger mesh before\n                            they are queued on the project's runner (default: no limit)\n    --max-steps <n>         largest iteration count per run call\n    --max-run-seconds <s>   wall-clock cap per run\n    --max-design-evaluations <n>  case runs one design call may start (default 1000)\n    --cases <dir>           cases directory for list_cases\n    --project <dir>         add the project tools for this rcfd project folder (ADR 0135);\n                            without --root, file access is confined to it\n    --client <name>         the actor client the project journal names (default mcp)\n    --canvas                with --project: register this server as an open Studio's canvas of the\n                            project, which show_view counts (ADR 0805)\n    --screens               with --canvas: of a Studio that shows the project's windows only; refused\n                            when a Studio shows them already (ADR 1625)\n    --studio <program>      with --project: the absolute path of the Studio that the window tools start\n                            when no Studio has the project open (default: the Studio this program is\n                            installed in; never one in the project folder)\n    --edit-hook [<dir>]     answer one Claude Code PreToolUse hook input on stdin: refuse Edit and\n                            Write under cases/, runs/ and designs/ of the rcfd project <dir> (ADR 0195)\n\nENVIRONMENT:\n    RCFD_MCP_WAIT=1         when the folder of --project is not a project, wait: offer open_project, which\n                            opens a project inside --root for the session, instead of ending (ADR 1680)");
        return ExitCode::SUCCESS;
    }
    // F-1294 (ADR 1358 D4): a flag that promises confinement is not dropped without a word
    let root = match rcfd_api::case::root_option(&args) {
        Ok(r) => r.map(PathBuf::from),
        Err(m) => {
            eprintln!("error: {m}");
            return ExitCode::from(2);
        }
    };
    let val = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
    let mut cfg = ServiceConfig {
        root,
        ..Default::default()
    };
    if let Some(n) = val("--max-cells").and_then(|v| v.parse().ok()) {
        cfg.max_cells = n;
    }
    // F-1359 (ADR 1439 D5): a limit that was asked for is not dropped without a word
    if args.iter().any(|a| a == "--runner-max-cells") {
        match val("--runner-max-cells").and_then(|v| v.parse().ok()) {
            Some(n) => cfg.runner_max_cells = Some(n),
            None => {
                eprintln!("error: --runner-max-cells needs a whole number of cells");
                return ExitCode::from(2);
            }
        }
    }
    if let Some(n) = val("--max-steps").and_then(|v| v.parse().ok()) {
        cfg.max_steps_per_call = n;
    }
    if let Some(n) = val("--max-design-evaluations").and_then(|v| v.parse().ok()) {
        cfg.max_design_evaluations = n;
    }
    cfg.max_run_seconds = val("--max-run-seconds").and_then(|v| v.parse().ok());
    let policy = if args.iter().any(|a| a == "--read-only") {
        Policy::read_only()
    } else {
        Policy::default()
    };
    // ADR 1680 D1: without a project this server offers to open one, if the environment asks for it
    let asked = std::env::var(waiting::WAIT_ENV).is_ok_and(|v| v == "1");
    // it is for this server only: a Studio started from here must hear that a folder is not a project
    std::env::remove_var(waiting::WAIT_ENV);
    if let Some(folder) = waiting_folder(&args).filter(|_| asked) {
        return wait(&args, folder, cfg, policy);
    }
    // ADR 0135 W48-13 (a): the project comes from the argument, never from the working directory; a folder that is
    // not a project stops the server with a located message (a session outside a project has no project tools)
    let project = match args.iter().position(|a| a == "--project") {
        None => None,
        Some(i) => {
            let Some(dir) = args.get(i + 1) else {
                eprintln!("error: --project needs a folder");
                return ExitCode::from(2);
            };
            let client = val("--client")
                .map(String::as_str)
                .unwrap_or(rcfd_workspace::journal::MCP);
            match ProjectTools::open_as(Path::new(dir), client) {
                Ok(p) => Some(p),
                Err(e) => {
                    eprintln!("error: --project {dir}: {e}");
                    return ExitCode::from(2);
                }
            }
        }
    };
    // ADR 1625 D5: the program comes from the command that starts this server, never from a call
    let project = match (project, args.iter().any(|a| a == "--studio")) {
        (Some(p), true) => match p.with_studio(PathBuf::from(val("--studio").map_or("", String::as_str))) {
            Ok(p) => Some(p),
            Err(e) => {
                eprintln!("error: --studio: {e}");
                return ExitCode::from(2);
            }
        },
        (None, true) => {
            eprintln!("error: --studio needs --project <dir>");
            return ExitCode::from(2);
        }
        (p, false) => p,
    };
    // ADR 0805 D3: --canvas registers this process as a canvas of the project for as long as it runs
    let canvas = args.iter().any(|a| a == "--canvas");
    if canvas && project.is_none() {
        eprintln!("error: --canvas needs --project <dir>");
        return ExitCode::from(2);
    }
    let register = if args.iter().any(|a| a == "--screens") {
        rcfd_workspace::view::register_screens
    } else {
        rcfd_workspace::view::register_canvas
    };
    let _canvas = match (&project, canvas) {
        (Some(p), true) => match register(p.root()) {
            Ok(c) => Some(c),
            Err(e) => {
                eprintln!("error: --canvas: the canvas registry could not be written: {e}");
                return ExitCode::from(2);
            }
        },
        _ => None,
    };
    // ADR 0135 amendment 3 item 2: --project implies --root <project> when --root is not given
    if cfg.root.is_none() {
        cfg.root = project.as_ref().map(|p| p.root().to_path_buf());
    }
    let mut server = McpServer::new(Service::new(cfg), policy);
    if let Some(c) = val("--cases") {
        server = server.with_cases_dir(c);
    }
    if let Some(p) = project {
        server = server.with_project(p);
    }
    match server.serve_cancellable(std::io::stdin(), std::io::stdout()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The folder of `--project` in which this server waits (ADR 1680 A1).
fn waiting_folder(args: &[String]) -> Option<&Path> {
    let folder = Path::new(args.get(args.iter().position(|a| a == "--project")? + 1)?);
    let canvas = args.iter().any(|a| a == "--canvas" || a == "--screens");
    (!canvas && waiting::waits(folder)).then_some(folder)
}

/// Serve without a project until `open_project` opens one; its server has the options of this command line, and the project
/// as its root (ADR 1680 D4).
fn wait(args: &[String], folder: &Path, cfg: ServiceConfig, policy: Policy) -> ExitCode {
    let val = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let client = val("--client").unwrap_or_else(|| rcfd_workspace::journal::MCP.into());
    let studio = args
        .iter()
        .any(|a| a == "--studio")
        .then(|| PathBuf::from(val("--studio").unwrap_or_default()));
    let cases = val("--cases");
    let root = cfg.root.clone();
    let attach = move |dir: &Path| {
        let mut project = ProjectTools::open_as(dir, &client).map_err(|e| e.to_string())?;
        if let Some(s) = &studio {
            project = project.with_studio(s.clone()).map_err(|e| format!("--studio: {e}"))?;
        }
        let cfg = ServiceConfig {
            root: Some(project.root().to_path_buf()),
            ..cfg.clone()
        };
        let mut server = McpServer::new(Service::new(cfg), policy.clone());
        if let Some(c) = &cases {
            server = server.with_cases_dir(c);
        }
        Ok(server.with_project(project))
    };
    let served = waiting::WaitingServer::new(folder, root.as_deref(), attach)
        .and_then(|s| s.serve_cancellable(std::io::stdin(), std::io::stdout()));
    match served {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
