//! The run service's budgets (ADR 0733 P3, F-837): `runner_config` reads `.rcfd/runner-config.json` with the defaults and
//! what the runner running now started with; `set_runner_config` changes keys of it through the runner's own
//! `rcfd_runner::runner::Config::set` (the runner's checks, `replace_if_hash` under the edit lock, one journal line with the
//! actor, the reason and each changed key's old and new value). A change applies at the next runner start.

use crate::journal::reason_arg;
use crate::unread::{put_request, Overwrite};
use crate::{err, RpcError, Workspace, CONFLICT, INTERNAL, LOCK_BUSY, PARAMS, VALIDATION};
use rcfd_project::atomic;
use rcfd_project::records::hash_matches;
use rcfd_runner::config::{Base, ConfigError, SetOptions, CONFIG_FILE};
use rcfd_runner::runner::Config;
use serde_json::{json, Value};

/// The command name of the write, in its journal line.
pub const SET_RUNNER_CONFIG: &str = "set_runner_config";

/// A budgets error as a command error: a refusal 1003 located at its key, a conflict 1200 with `data.current_hash`, a
/// busy edit lock 1201, anything else -32000.
pub fn config_error(e: ConfigError) -> RpcError {
    let message = e.to_string();
    match e {
        ConfigError::Refused { key, .. } => RpcError {
            code: VALIDATION,
            message,
            data: Some(json!({"key": key})),
        },
        ConfigError::Conflict { current_hash } => RpcError {
            code: CONFLICT,
            message,
            data: Some(json!({"current_hash": current_hash})),
        },
        ConfigError::LockBusy(_) => err(LOCK_BUSY, message),
        ConfigError::Io(_) => err(INTERNAL, message),
    }
}

impl Workspace {
    pub(crate) fn runner_config(&self) -> Result<Value, RpcError> {
        let mut state = Config::state(self.project.root()).map_err(config_error)?;
        // F-1458 (ADR 1596 E3): the client has the file's values, if they are still those of this hash
        if let Ok(b) = atomic::read(&self.project.root().join(CONFIG_FILE)) {
            if state["hash"].as_str().is_some_and(|h| hash_matches(h, &b)) {
                self.read_page(CONFIG_FILE, &b, 0, b.len());
            }
        }
        // ADR 1761 D4: which solver the service calculates with
        state["service"] = self.runs.service();
        Ok(state)
    }

    pub(crate) fn set_runner_config(&self, args: &Value) -> Result<Value, RpcError> {
        let reason = reason_arg(args)?;
        let Some(set) = args.get("set").and_then(Value::as_object) else {
            return Err(err(PARAMS, "set: give {key: number or null}"));
        };
        if set.is_empty() {
            return Err(err(PARAMS, "set: give at least one {key: number or null}"));
        }
        if let Some((k, _)) = set.iter().find(|(_, v)| !(v.is_number() || v.is_null())) {
            return Err(err(
                PARAMS,
                format!("set.{k}: a number, or null for the runner's default"),
            ));
        }
        let base = match args.get("base_hash") {
            Some(Value::Null) => Base::Absent,
            Some(Value::String(h)) => Base::Hash(h),
            Some(_) => {
                return Err(err(
                    PARAMS,
                    "base_hash: the hash from runner_config, or null when there is no file",
                ))
            }
            None => return Err(err(PARAMS, "missing required argument 'base_hash'")),
        };
        let replace = match args.get("replace") {
            None | Some(Value::Null) => false,
            Some(Value::Bool(b)) => *b,
            Some(_) => return Err(err(PARAMS, "replace: true or false")),
        };
        // F-1458 (ADR 1596 E4); a stale hash is refused below as before
        let path = self.project.root().join(CONFIG_FILE);
        let over = match (&base, atomic::read(&path)) {
            (Base::Hash(h), Ok(old)) if hash_matches(h, &old) => {
                self.set_keys(SET_RUNNER_CONFIG, CONFIG_FILE, &old, set, reason.clone())?
            }
            _ => Overwrite::default(),
        };
        let mut extra = self.origin(SET_RUNNER_CONFIG, reason).fields();
        put_request(&mut extra, over.request.as_ref());
        let opts = SetOptions {
            replace,
            who: SET_RUNNER_CONFIG.into(),
            extra,
        };
        let state = Config::set(self.project.root(), set, base, opts)
            .map_err(|e| self.told_by(CONFIG_FILE, config_error(e)))?;
        if let Ok(b) = atomic::read(&path) {
            if state["hash"].as_str().is_some_and(|h| hash_matches(h, &b)) {
                self.wrote(CONFIG_FILE, &b, over);
            }
        }
        Ok(state)
    }
}
