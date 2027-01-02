//! `rcfd-runner`: the per-project run service (`serve`) and a command-line client of it (ADR 0123).

use rcfd_runner::client::{Client, RerunOptions, RunnerOutput};
use rcfd_runner::records::{LaunchSettings, RunSettings};
use rcfd_runner::started_by::StartedBy;
use rcfd_runner::store::RunTags;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

const USAGE: &str = "rcfd-runner - run service of an rcfd project folder

USAGE:
    rcfd-runner <command> [--project <dir>] [options]     (default project: the current directory)

COMMANDS:
    serve                      run the service in the foreground (exit 3 if one already runs for the project)
    ensure [--take-over] [output]
                               start the service, detached, unless it runs. A service that calculates with another build
                               of rcfd is replaced when no run is queued, running or paused; else a warning says so.
                               --take-over: also when that build came to the project after this one (exit 1 while a run is
                               open)
    start <case> [--priority n] [--threads n] [--mem-mb n] [--max-mem-mb n] [--set path=value]...
          [--continue-from <run-id>] [--max-steps n] [--site <name>] [--no-runner] [output]
                               queue a run (and start the service unless --no-runner); prints the run id.
                               --continue-from: start from that run's output/restart.rcfd; --max-steps: at most n steps;
                               --mem-mb: what the service books for the run, no limit; --max-mem-mb: a solid run
                               ends itself before it holds more;
                               --site: run it on that site of the sites file (ADR 0739); its inputs are sent there and
                               its folder here is kept up to date from the site
    rerun <run-id> [--priority n] [--threads n] [--mem-mb n] [--max-mem-mb n] [--site <name>] [--no-runner] [output]
                               queue a new run of that run's case.snapshot with its settings (options given override
                               them); its run.json says rerun_of; prints the new run id
    site list [--json]         the sites of the user's sites file (RCFD_SITES_FILE, else %APPDATA%\\rcfd\\sites.toml or
                               ~/.config/rcfd/sites.toml); nothing is started
    site check <name> [--confirm]
                               start the site's agent once and show its host key and engine; --confirm records the
                               user's yes (exit 1: a run may not go there)
    site --stdio --work <dir>  the site agent (rcfd-site/1 on standard streams), what ssh starts on a site
    list                       every run and its status (JSON lines)
    status <id>                status.json of a run, with launch: its latest launch record (launch*.json) or null
    pause <id> | resume <id> | cancel <id>
    wait <id> [--timeout seconds]
                               wait until the run is finished, failed or cancelled (exit 1 unless finished)
    shutdown                   stop the service cleanly; solvers keep running and the next service adopts them
    config                     the budgets (.rcfd/runner-config.json), the defaults and what the service uses (JSON)
    config set <key>=<number>... [--unset <key>]... [--base <hash>] [--replace]
                               change the budgets with the service's checks, atomically; they apply at its next start
                               (exit 1 refused, 4 the file changed since --base: nothing written)

OUTPUT OPTIONS of ensure and start (at most one): where the service they start writes its standard output and
error. Its standard input is always the null device.
    (none)                     appended to <project>/.rcfd/runner.log
    --log-file <file>          appended to <file> (the service's own log lines stay in .rcfd/runner.log)
    --stdout, --foreground     this command's standard output and error; a caller that reads them to the end
                               waits until the service exits
    --quiet                    discarded
    A service that exits before it holds the project's lock is reported at once, with its exit code and the end
    of its output.
    Windows: the service also inherits every inheritable handle of the command that starts it, whatever the
    option (ADR 0146). So a caller that reads the output of that command, or of a program that runs it, through a
    pipe waits until the service exits.
";

/// The output option of `ensure` and `start` (ADR 0146): at most one of `--log-file <file>`, `--stdout` (or
/// `--foreground`) and `--quiet`.
fn output(args: &[String]) -> Result<RunnerOutput, String> {
    let mut picked = Vec::new();
    if let Some(i) = args.iter().position(|a| a == "--log-file") {
        let file = args
            .get(i + 1)
            .filter(|v| !v.starts_with("--"))
            .ok_or("--log-file needs a file")?;
        picked.push(RunnerOutput::File(PathBuf::from(file)));
    }
    if args.iter().any(|a| a == "--stdout" || a == "--foreground") {
        picked.push(RunnerOutput::Caller);
    }
    if args.iter().any(|a| a == "--quiet") {
        picked.push(RunnerOutput::Null);
    }
    if picked.len() > 1 {
        return Err("choose one of --log-file, --stdout (or --foreground) and --quiet".into());
    }
    Ok(picked.pop().unwrap_or_default())
}

fn opt<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}

fn num<T: std::str::FromStr>(args: &[String], name: &str, default: T) -> Result<T, String> {
    opt(args, name).map_or(Ok(default), |v| {
        v.parse().map_err(|_| format!("{name} needs a number, got '{v}'"))
    })
}

fn run(args: &[String]) -> Result<u8, String> {
    let Some(cmd) = args.first().map(String::as_str) else {
        print!("{USAGE}");
        return Ok(0);
    };
    let rest = &args[1..];
    let project = PathBuf::from(opt(rest, "--project").unwrap_or("."));
    let mut pos = Vec::new();
    let mut skip = false;
    for a in rest {
        if skip {
            skip = false;
        } else if a.starts_with("--") {
            skip = !matches!(
                a.as_str(),
                "--no-runner" | "--stdout" | "--foreground" | "--quiet" | "--replace" | "--take-over"
            );
        } else {
            pos.push(a.as_str());
        }
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    // Q-RL-2 (ADR 0801): a runner these commands start records started_by "cli" (unless RCFD_RUNNER_STARTED_BY says)
    let max_mem_mb = opt(rest, "--max-mem-mb").map(|v| v.parse().ok().filter(|&n: &u64| n > 0));
    let max_mem_mb = max_mem_mb
        .map(|n| n.ok_or("--max-mem-mb needs a number above 0"))
        .transpose()?;
    let client = Client::new(&project, exe)
        .with_started_by(Some(StartedBy::Cli))
        .with_max_mem_mb(max_mem_mb);
    let id = || pos.first().copied().ok_or_else(|| format!("{cmd} needs a run id"));
    match cmd {
        "-h" | "--help" | "help" => print!("{USAGE}"),
        "site" => return rcfd_runner::site::cmd::run(rest),
        "serve" => return rcfd_runner::runner::serve(&project).map(|c| c as u8),
        "ensure" => {
            let client = client.with_output(output(rest)?);
            if rest.iter().any(|a| a == "--take-over") {
                client.take_over()?;
            } else {
                client.ensure_runner()?;
            }
            warn_other_build(&client);
        }
        "start" => {
            let case = pos.first().ok_or("start needs a case file")?;
            let settings = RunSettings {
                priority: num(rest, "--priority", 0)?,
                threads: num(rest, "--threads", 1)?,
                mem_mb: opt(rest, "--mem-mb")
                    .map(|v| v.parse())
                    .transpose()
                    .map_err(|_| "--mem-mb needs a number")?,
                set: rest
                    .iter()
                    .enumerate()
                    .filter(|(_, a)| *a == "--set")
                    .filter_map(|(i, _)| rest.get(i + 1).cloned())
                    .collect(),
            };
            // ADR 0734 P3: the launch settings, through submit_with and its checks
            let launch = LaunchSettings {
                continue_from: opt(rest, "--continue-from").map(String::from),
                max_steps: opt(rest, "--max-steps")
                    .map(|v| v.parse())
                    .transpose()
                    .map_err(|_| "--max-steps needs a number")?,
            };
            let id = match opt(rest, "--site") {
                Some(site) => {
                    client.submit_on_site(case.as_ref(), &settings, &launch, &RunTags::default(), site, false)?
                }
                None => client.submit_with(case.as_ref(), &settings, &launch, &RunTags::default())?,
            };
            if !rest.iter().any(|a| a == "--no-runner") {
                let client = client.with_output(output(rest)?);
                client.ensure_runner()?;
                warn_other_build(&client);
            }
            println!("{id}");
        }
        "rerun" => {
            let src = pos.first().ok_or("rerun needs a run id")?;
            let over = RerunOptions {
                priority: opt(rest, "--priority")
                    .map(|v| v.parse())
                    .transpose()
                    .map_err(|_| "--priority needs a number")?,
                threads: opt(rest, "--threads")
                    .map(|v| v.parse())
                    .transpose()
                    .map_err(|_| "--threads needs a number")?,
                mem_mb: opt(rest, "--mem-mb")
                    .map(|v| v.parse())
                    .transpose()
                    .map_err(|_| "--mem-mb needs a number")?,
            };
            let id = match opt(rest, "--site") {
                Some(site) => client.rerun_on_site(src, &over, site, false)?,
                None => client.rerun(src, &over)?,
            };
            if !rest.iter().any(|a| a == "--no-runner") {
                let client = client.with_output(output(rest)?);
                client.ensure_runner()?;
                warn_other_build(&client);
            }
            println!("{id}");
        }
        "list" => {
            for (id, st) in client.list()? {
                println!("{}", serde_json::json!({"id": id, "status": st}));
            }
        }
        "status" => {
            let id = id()?;
            let mut v = serde_json::to_value(client.status(id)?).map_err(|e| e.to_string())?;
            // ADR 0734 P1: status.json's members and the latest launch record
            v["launch"] = client.launch(id)?.unwrap_or_default();
            println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
        }
        "pause" => client.pause(id()?)?,
        "resume" => client.resume(id()?)?,
        "cancel" => client.cancel(id()?)?,
        "wait" => {
            let secs = num(rest, "--timeout", 86_400.0)?;
            let timeout = Duration::try_from_secs_f64(secs).map_err(|e| {
                let raw = opt(rest, "--timeout").unwrap_or_default();
                format!("--timeout needs a non-negative number of seconds, got '{raw}' ({e})")
            })?;
            let st = client.wait(id()?, timeout)?;
            println!("{}", serde_json::to_string_pretty(&st).unwrap_or_default());
            return Ok(u8::from(st.state != rcfd_runner::records::RunState::Finished));
        }
        "shutdown" => client.shutdown(Duration::from_secs(30))?,
        "config" => return config(&client, &pos, rest),
        other => return Err(format!("unknown command '{other}' (see rcfd-runner --help)")),
    }
    Ok(0)
}

/// ADR 1761 D4: one line on standard error when the service calculates with another build of the solver.
fn warn_other_build(client: &Client) {
    if let Some(w) = client.other_service().as_ref().and_then(|s| s["warning"].as_str()) {
        eprintln!("rcfd-runner: warning: {w}");
    }
}

/// Exit code of `rcfd-runner config set` when the file changed since `--base` (ADR 0733 Q3 (a)).
const EXIT_CONFLICT: u8 = 4;

/// `config` and `config set` (ADR 0733 P2).
fn config(client: &Client, pos: &[&str], rest: &[String]) -> Result<u8, String> {
    let project = client.project();
    use rcfd_runner::config::{Base, ConfigError, SetOptions};
    use rcfd_runner::runner::Config;
    let pretty = |v: &serde_json::Value| serde_json::to_string_pretty(v).unwrap_or_default();
    match pos.first().copied() {
        None => {
            let mut state = Config::state(project).map_err(|e| e.to_string())?;
            // ADR 1761 D4: which solver the service calculates with
            state["service"] = client.service();
            println!("{}", pretty(&state));
            Ok(0)
        }
        Some("set") => {
            let mut changes = serde_json::Map::new();
            for a in &pos[1..] {
                let (k, v) = a
                    .split_once('=')
                    .ok_or_else(|| format!("config set: '{a}' is not <key>=<number>"))?;
                let n: serde_json::Value = serde_json::from_str(v)
                    .ok()
                    .filter(serde_json::Value::is_number)
                    .ok_or_else(|| format!("config set: {k} needs a number, got '{v}'"))?;
                changes.insert(k.to_string(), n);
            }
            for (i, a) in rest.iter().enumerate() {
                if a == "--unset" {
                    let k = rest
                        .get(i + 1)
                        .filter(|v| !v.starts_with("--"))
                        .ok_or("--unset needs a key")?;
                    changes.insert(k.clone(), serde_json::Value::Null);
                }
            }
            let base = opt(rest, "--base").map_or(Base::Any, Base::Hash);
            let opts = SetOptions {
                replace: rest.iter().any(|a| a == "--replace"),
                who: "rcfd-runner config set".into(),
                extra: serde_json::Map::new(),
            };
            match Config::set(project, &changes, base, opts) {
                Ok(v) => {
                    println!("{}", pretty(&v));
                    Ok(0)
                }
                Err(e @ ConfigError::Conflict { .. }) => {
                    eprintln!("rcfd-runner: {e}");
                    Ok(EXIT_CONFLICT)
                }
                Err(e) => Err(e.to_string()),
            }
        }
        Some(other) => Err(format!("config: unknown subcommand '{other}' (config, or config set)")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(c) => ExitCode::from(c),
        Err(e) => {
            eprintln!("rcfd-runner: {e}");
            ExitCode::from(1)
        }
    }
}
