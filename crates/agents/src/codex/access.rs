//! What a Codex session may do, in Codex's own terms.
//!
//! Every command runs in the system's sandbox, under a permission profile of Pico's: reads
//! anywhere but what's private, writes only in the session's folders, no network. Codex asks
//! ([`Event::Permission`](crate::Event::Permission)) to run a command outside it (`on-request`).
//! A profile named in `thread/start` holds over whatever `sandbox_mode` the person's own settings
//! have, and Codex says which one it took, which [`took`] checks: an older Codex would run without
//! a word under its own rules.

use crate::link::str_at;
use crate::{Access, StartOptions};
use serde_json::{Map, Value, json};

const PROFILE: &str = "pico";

/// What sets up an agent or its servers in a repository, and is run later: read, never written
/// (`.git`, `.codex` and `.agents` are kept so by `:workspace` itself).
const SETUP: [&str; 2] = [".claude", ".mcp.json"];

/// The parameters of `thread/start`, or `thread/resume` when `opts` continues a session.
pub(super) fn thread(opts: &StartOptions) -> Value {
    let look = opts.access == Access::Look;
    let mut config = json!({ format!("permissions.{PROFILE}"): profile(opts) });
    if look {
        config["web_search"] = json!("disabled");
        config["features.apps"] = json!(false);
    }
    let mut params = json!({
        "cwd": opts.cwd,
        "permissions": PROFILE,
        "approvalPolicy": if look { "never" } else { "on-request" },
        "approvalsReviewer": "user",
        "config": config,
    });
    let mut set = |key: &str, value: Option<Value>| {
        if let Some(value) = value {
            params[key] = value;
        }
    };
    set("threadId", opts.resume.as_ref().map(|id| json!(id)));
    set("model", opts.model.as_ref().map(|m| json!(m)));
    set("baseInstructions", opts.system_prompt.as_ref().map(|p| json!(p)));
    set("developerInstructions", opts.append_system_prompt.as_ref().map(|p| json!(p)));
    set("ephemeral", (opts.ephemeral && opts.resume.is_none()).then_some(json!(true)));
    params
}

fn profile(opts: &StartOptions) -> Value {
    let look = opts.access == Access::Look;
    let mut files = Map::new();
    if !look {
        for dir in &opts.add_dirs {
            files.insert(dir.display().to_string(), json!("write"));
        }
        let setup: Map<String, Value> = SETUP.iter().map(|name| ((*name).to_string(), json!("read"))).collect();
        files.insert(":workspace_roots".into(), Value::Object(setup));
    }
    for path in &opts.private {
        files.insert(path.display().to_string(), json!("deny"));
    }
    json!({
        "extends": if look { ":read-only" } else { ":workspace" },
        "filesystem": files,
        "network": {"enabled": false},
    })
}

/// Whether the thread that `started` runs under Pico's profile.
pub(super) fn took(started: &Value) -> bool {
    str_at(started, "/activePermissionProfile/id") == Some(PROFILE)
}
