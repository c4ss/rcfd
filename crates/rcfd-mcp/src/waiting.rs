//! The server that waits for a project (F-1595, ADR 1680): started with [`WAIT_ENV`] in a folder that is not a project, it
//! offers `open_project` alone. After the person's yes it is, for the rest of its life, the server of that project, whose
//! sandbox is the project and no longer the folder above it.

use crate::{error_result, ok_result, policy::Access, validate_args, McpServer};
use rcfd_api::requests::{self, Requests};
use rcfd_api::service::{code, RpcError};
use rcfd_project::project::MANIFEST;
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Component, Path, PathBuf, Prefix};
use std::sync::OnceLock;

/// `1` in this variable makes a server wait whose `--project` folder is not a project (ADR 1680 D1).
pub const WAIT_ENV: &str = "RCFD_MCP_WAIT";
/// The one tool of a waiting server.
pub const OPEN_PROJECT: &str = "open_project";
/// The most projects its instructions name (ADR 1680 D2).
const NAMED: usize = 20;
/// The most folders looked at to find them, so that a start in a large folder does not take long.
const LOOKED_AT: usize = 5000;

/// Makes the server of one project folder, with the options of the command line.
type Attach = Box<dyn Fn(&Path) -> Result<McpServer, String> + Send + Sync>;

/// A server without a project, until `open_project` gives it one.
pub struct WaitingServer {
    folder: PathBuf,
    /// The folder that no project it opens may lie outside of, links resolved; `None`: it opens nothing.
    root: Option<PathBuf>,
    attach: Attach,
    attached: OnceLock<McpServer>,
}

/// Whether a server for `folder` waits: the folder is there and holds no manifest (ADR 1680 A1).
pub fn waits(folder: &Path) -> bool {
    folder.is_dir() && std::fs::symlink_metadata(folder.join(MANIFEST)).is_err()
}

/// A path of another machine or a device (`\\server\share`); always false off Windows.
fn elsewhere(p: &Path) -> bool {
    matches!(p.components().next(), Some(Component::Prefix(x)) if !matches!(x.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)))
}

impl WaitingServer {
    /// A server that waits in `folder` and opens projects inside `root` with `attach`.
    pub fn new(
        folder: &Path,
        root: Option<&Path>,
        attach: impl Fn(&Path) -> Result<McpServer, String> + Send + Sync + 'static,
    ) -> std::io::Result<Self> {
        Ok(WaitingServer {
            folder: rcfd_project::paths::canonicalize(folder)?,
            root: root.map(|r| r.canonicalize()).transpose()?,
            attach: Box::new(attach),
            attached: OnceLock::new(),
        })
    }

    /// The project folder that `path` names, links resolved, if it lies inside the root (ADR 1680 D4). Nothing in a folder
    /// outside is looked at.
    fn resolve(&self, path: &Path) -> Option<PathBuf> {
        let root = self.root.as_ref()?;
        let asked = self.folder.join(path);
        if elsewhere(&asked) && !elsewhere(&self.folder) && !elsewhere(root) {
            return None;
        }
        let there = asked.canonicalize().ok()?;
        (there.starts_with(root) && there.join(MANIFEST).is_file()).then_some(there)
    }

    /// The projects at most two folders below, by name, links not followed.
    fn projects(&self) -> Vec<String> {
        let mut found = Vec::new();
        let mut looked = 0;
        let mut level = vec![(self.folder.clone(), String::new())];
        for _ in 0..2 {
            let mut next = Vec::new();
            for (dir, name) in level {
                for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                    // the type of the entry itself: a link or a junction is no folder here
                    if !e.file_type().is_ok_and(|t| t.is_dir()) {
                        continue;
                    }
                    looked += 1;
                    if looked > LOOKED_AT {
                        break;
                    }
                    let own = e.file_name().to_string_lossy().into_owned();
                    // the name goes into the instructions, where a line break would look like an instruction of its own
                    if own.chars().any(char::is_control) {
                        continue;
                    }
                    let name = if name.is_empty() { own } else { format!("{name}/{own}") };
                    if self.resolve(&e.path()).is_some() {
                        found.push(name);
                    } else {
                        next.push((e.path(), name));
                    }
                }
            }
            level = next;
        }
        found.sort();
        found
    }

    /// The projects below in a sentence.
    fn below(&self) -> String {
        if self.root.is_none() {
            return "This server was started without --root, so it opens none.".into();
        }
        let all = self.projects();
        match all.len() {
            0 => "There is none below it; `rcfd project init <folder>` makes one.".into(),
            n if n > NAMED => format!(
                "Projects below it, the first {NAMED} of {n}: {}.",
                all[..NAMED].join(", ")
            ),
            _ => format!("Projects below it: {}.", all.join(", ")),
        }
    }

    /// What Claude has from the start of the session (ADR 1680 D2).
    fn instructions(&self) -> String {
        format!(
            "No rcfd project is open: `{}` is not a project folder. {} {OPEN_PROJECT} opens one for this session; the person \
             is asked. For a project elsewhere, start Claude in its folder.",
            self.folder.display(),
            self.below()
        )
    }

    fn schema() -> Value {
        let path = json!({"type": "string", "description": "the project folder, from the folder of this session"});
        json!({"type": "object", "properties": {"path": path}, "required": ["path"], "additionalProperties": false})
    }

    fn tool_list() -> Value {
        json!({"tools": [{
            "name": OPEN_PROJECT,
            "description": "Open an rcfd project folder for this session. The person is asked each time. Only a project inside the folder this server was started for can be opened, and only one: the session then has the tools of that project, reads and writes files in that project only, and keeps it to its end.",
            "inputSchema": Self::schema(),
            "annotations": {
                "readOnlyHint": false,
                "destructiveHint": false,
                "idempotentHint": false,
                "openWorldHint": false,
                "title": OPEN_PROJECT,
            },
            "_meta": {
                "rcfd/access": Access::Mutate.name(),
                "rcfd/needsApproval": true,
                // Claude Code asks for every call, whatever its rules and mode (ADR 1680 D3)
                "anthropic/requiresUserInteraction": true
            }
        }]})
    }

    fn open(&self, path: &str) -> Result<Value, RpcError> {
        let refuse = |message: String| RpcError {
            code: code::LIMIT,
            message,
            data: None,
        };
        let Some(dir) = self.resolve(Path::new(path)) else {
            // one sentence for all, so that it does not tell what lies outside (ADR 1680 A2)
            return Err(refuse(format!(
                "'{path}' is not a project folder that this session may open. {} For a project elsewhere, start Claude in \
                 its folder.",
                self.below()
            )));
        };
        let server = (self.attach)(&dir).map_err(refuse)?;
        let info = server.call_tool("project_info", &json!({}))?;
        let info = &info["structuredContent"];
        let hello = server.handle(&json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {}}));
        let answer = json!({
            "project": info["root"],
            "name": info["name"],
            "cases": info["counts"]["cases"],
            "runs": info["counts"]["runs"],
            "instructions": hello.map(|h| h["result"]["instructions"].clone())
        });
        // the calls come one after the other, and with a project they do not come here
        let _ = self.attached.set(server);
        Ok(answer)
    }

    /// Handle one JSON-RPC message; `None` for notifications.
    pub fn handle(&self, req: &Value) -> Option<Value> {
        if let Some(server) = self.attached.get() {
            return server.handle(req);
        }
        let id = req.get("id").cloned();
        let fail =
            |code: i64, msg: String| json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": msg}});
        let Some(method) = req.get("method").and_then(Value::as_str) else {
            return id
                .as_ref()
                .map(|_| fail(code::INVALID_REQUEST, "not a JSON-RPC request".into()));
        };
        id.as_ref()?;
        let params = req.get("params").unwrap_or(&Value::Null);
        let result = match method {
            "initialize" => json!({
                "protocolVersion": crate::protocol_version(params.get("protocolVersion").and_then(Value::as_str)),
                "capabilities": {"tools": {"listChanged": true}},
                "serverInfo": {"name": "rcfd", "version": env!("CARGO_PKG_VERSION")},
                "instructions": self.instructions()
            }),
            "ping" => json!({}),
            "tools/list" => Self::tool_list(),
            "tools/call" => match params.get("name").and_then(Value::as_str) {
                None => return Some(fail(code::INVALID_PARAMS, "tools/call needs a tool name".into())),
                Some(OPEN_PROJECT) => {
                    let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                    if let Err(m) = validate_args(&Self::schema(), &args, "arguments") {
                        return Some(fail(code::INVALID_PARAMS, m));
                    }
                    match self.open(args["path"].as_str().unwrap_or_default()) {
                        Ok(v) => ok_result(v),
                        Err(e) => error_result(&e),
                    }
                }
                Some(other) => {
                    return Some(fail(
                        code::INVALID_PARAMS,
                        format!("unknown tool '{other}': no project is open; {OPEN_PROJECT} opens one"),
                    ))
                }
            },
            other => return Some(fail(code::METHOD_NOT_FOUND, format!("unknown method '{other}'"))),
        };
        Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
    }

    /// As [`McpServer::serve_cancellable`]; after the answer that opens the project the client is told that the list of the
    /// tools is another one.
    pub fn serve_cancellable(
        &self,
        reader: impl std::io::Read + Send + 'static,
        mut writer: impl Write,
    ) -> std::io::Result<()> {
        let requests = Requests::read(reader, requests::MCP);
        while let Some(request) = requests.take() {
            let request = request?;
            let waiting = self.attached.get().is_none();
            let resp = match &request.message {
                Ok(req) => requests.work(&request, || self.handle(req)).flatten(),
                Err(e) => Some(
                    json!({"jsonrpc": "2.0", "id": null, "error": {"code": code::PARSE, "message": format!("parse error: {e}")}}),
                ),
            };
            if let Some(r) = resp {
                writeln!(writer, "{r}")?;
            }
            // also when the call was cancelled as it ended: the project is open then
            if waiting && self.attached.get().is_some() {
                writeln!(
                    writer,
                    "{}",
                    json!({"jsonrpc": "2.0", "method": "notifications/tools/list_changed"})
                )?;
            }
            writer.flush()?;
        }
        if let Some(server) = self.attached.get() {
            server.service().shutdown();
        }
        Ok(())
    }
}
