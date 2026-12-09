//! `pico`: run the daemon, or talk to it.

use anyhow::{Context, Result, anyhow, bail};
use clap::{Parser, Subcommand};
use pico_agents::Backend;
use pico_agents::claude::ClaudeBackend;
use pico_core::config::{LeadConfig, LeadVia};
use pico_core::model::Switchable;
use pico_core::{
    AnthropicModel, ClaudeCodeLead, Config, Core, LeadModel, OfflineModel, Services, SystemClock, WorkerPool,
};
use pico_daemon::client::Client;
use pico_daemon::push::{Apns, Everywhere, Keys, PhoneNotifier};
use pico_daemon::{AppState, DesktopNotifier, Notifications, logview, paths};
use pico_protocol::{CardId, DecisionId, Effort, MessageId, ModelChoice, Scope, TaskId};
use std::sync::Arc;
use std::time::Duration;

#[derive(Parser)]
#[command(
    name = "pico",
    version,
    about = "One lead agent that runs your other agents and shows you only what needs you."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the daemon (the lead loop, workers and the HTTP API).
    Serve {
        #[arg(long, default_value_t = paths::DEFAULT_PORT)]
        port: u16,
        /// Address to listen on. Keep it on localhost; expose it with `tailscale serve`.
        #[arg(long, default_value = "127.0.0.1")]
        bind: String,
        /// Run without a model: the lead only understands `in <path>: <instructions>`.
        #[arg(long)]
        offline: bool,
    },
    /// Tell the lead something. Prints its acknowledgement, then its reply.
    Say {
        text: Vec<String>,
        /// Seconds to wait for the lead's reply (0 to return right away).
        #[arg(long, default_value_t = 60)]
        wait: u64,
    },
    /// Show the brief: what needs you, what's in progress, done and blocked.
    Brief {
        #[arg(long)]
        json: bool,
    },
    /// Answer a decision card: `pico answer d3 retry` or `pico answer d3 1`.
    Answer {
        decision: DecisionId,
        answer: Vec<String>,
        /// once (default), task, situation or standing.
        #[arg(long)]
        scope: Option<Scope>,
        #[arg(long)]
        reason: Option<String>,
    },
    /// Show one decision card in full.
    Show { decision: DecisionId },
    /// Put a card away: `pico dismiss c3`.
    Dismiss { card: CardId },
    /// What the lead has said to you.
    Messages {
        /// Only messages after this one (e.g. m12).
        #[arg(long, default_value_t = MessageId(0))]
        after: MessageId,
    },
    /// Stop every worker now.
    Stop,
    /// The event log: everything Pico saw and did, oldest first.
    Log {
        /// Keep printing new entries as they happen.
        #[arg(short, long)]
        follow: bool,
        /// Only this task's entries (e.g. t3).
        #[arg(long)]
        task: Option<TaskId>,
        /// Only these kinds: signal, lead_step, lead_error, worker_event, decision_created,
        /// decision_answered, lead_message, api, ui, error, ... (repeat or comma-separate).
        #[arg(long, value_delimiter = ',')]
        kind: Vec<String>,
        /// How many recent entries to show.
        #[arg(short = 'n', long, default_value_t = 40)]
        lines: u32,
        /// Print entries as JSON lines, with everything in them.
        #[arg(long)]
        json: bool,
    },
    /// What the lead and the workers used: tokens and cost per agent and model, and the tasks
    /// that cost the most.
    Usage {
        /// Over the last this many days.
        #[arg(long, default_value_t = 7)]
        days: u32,
        /// How many of the costliest tasks to list.
        #[arg(long, default_value_t = 10)]
        top: u32,
        #[arg(long)]
        json: bool,
    },
    /// Where the tokens and the time went: per project, PR or issue, task and card, the agents'
    /// time and yours, and how much a System-1 model (a fast classifier) could have done.
    Spend {
        /// Over the last this many days.
        #[arg(long, default_value_t = 7)]
        days: u32,
        /// How many of each to list, the costliest first.
        #[arg(long, default_value_t = 10)]
        top: u32,
        #[arg(long)]
        json: bool,
    },
    /// One task from start to finish: its decisions, every event, and the worker's transcript.
    Trace {
        task: TaskId,
        #[arg(long)]
        json: bool,
    },
    /// Open the web UI in your browser, already signed in.
    Open {
        /// Print the URL (it contains your token) instead of opening it.
        #[arg(long)]
        print: bool,
    },
    /// Slack: set it up, connect, and see whether it's connected.
    Slack {
        #[command(subcommand)]
        action: SlackAction,
    },
    /// Notifications on your phone: the push key they're signed with, and a test.
    Push {
        #[command(subcommand)]
        action: PushAction,
    },
}

#[derive(Subcommand)]
enum PushAction {
    /// Keep a push key from Apple (Keys → Apple Push Notifications service, topic-specific for
    /// com.picolayer.Pico) so this Mac can send your phone notifications. Read once; the file
    /// can go after.
    Key {
        /// Apple's `.p8` file (`AuthKey_<key id>.p8`).
        file: std::path::PathBuf,
        /// Your Apple developer team's id (Membership details).
        #[arg(long)]
        team: String,
        /// The key's id, if the file was renamed.
        #[arg(long)]
        key_id: Option<String>,
        /// It's for apps built from Xcode (Apple's sandbox service), not TestFlight's.
        #[arg(long)]
        sandbox: bool,
    },
    /// Send each phone with notifications on a test notification now.
    Test,
}

#[derive(Subcommand)]
enum SlackAction {
    /// How to create Pico's Slack app, and the manifest to create it from.
    Manifest,
    /// Save the app's two tokens (asked for here, never on the command line) and check them.
    Connect,
    /// Whether the daemon is connected to Slack, and as whom.
    Status,
    /// Forget the tokens: Pico stops watching Slack.
    Disconnect,
    /// Read a Slack message and its thread (a link), or a conversation's latest messages.
    Read { link: String },
    /// Find Slack messages: words, and Slack's filters (`from:@anna`, `in:#on-call`,
    /// `after:2026-12-01`). Newest first, each with its link (for `read`).
    Search { query: Vec<String> },
    /// Who in Slack matches a name.
    Who { name: Vec<String> },
    /// How you write (learned from your Slack messages): follow it when drafting for you.
    Style {
        /// Learn it again from your latest messages first.
        #[arg(long)]
        learn: bool,
    },
    /// Draft a message for the user to send: it shows as a card with Send, and nothing goes out
    /// until they tap it. The text is the rest of the line, or stdin when it's `-`.
    Draft {
        /// A person (name, @handle); several, with commas (`Adilbek, Ken`: one message to them
        /// together, in a group DM); a channel (`#random`, or its id: a new message in it); or a
        /// Slack link to reply in its thread.
        #[arg(long)]
        to: String,
        /// What it's about, in a few words (the card's title).
        #[arg(long)]
        title: Option<String>,
        /// The decision it hands over (`d12`): sending it settles that decision as handed to them.
        #[arg(long)]
        about: Option<String>,
        text: Vec<String>,
    },
}

async fn slack(action: SlackAction) -> Result<()> {
    match action {
        SlackAction::Manifest => {
            println!(
                "1. Open https://api.slack.com/apps?new_app=1 and choose \"From a manifest\", then your workspace.\n\
                 2. Paste the manifest below (JSON) and create the app.\n\
                 3. Install it to the workspace (Install App), and copy the User OAuth Token (xoxp-…).\n\
                 4. Under Basic Information → App-Level Tokens, generate one with connections:write (xapp-…).\n\
                 5. Run `pico slack connect` and paste both.\n"
            );
            println!("{}", serde_json::to_string_pretty(&pico_slack::manifest("Pico"))?);
            Ok(())
        }
        SlackAction::Connect => {
            let user = ask("User OAuth Token (xoxp-…): ")?;
            let app = ask("App-Level Token (xapp-…): ")?;
            anyhow::ensure!(user.starts_with("xoxp-"), "the user token starts with xoxp-");
            anyhow::ensure!(app.starts_with("xapp-"), "the app-level token starts with xapp-");
            let tokens = pico_slack::Tokens { user, app };
            let me =
                pico_slack::Client::new(tokens.clone()).me().await.context("checking the user token with Slack")?;
            tokens.save(&paths::slack_tokens()).context("saving the tokens")?;
            println!("Connected as {} in {}. The daemon picks it up within 30 seconds.", me.user_name, me.team);
            Ok(())
        }
        SlackAction::Status => {
            let s = client()?.slack().await?;
            match (s.configured, s.connected) {
                (false, _) => println!("Not set up: `pico slack manifest`, then `pico slack connect`."),
                (true, true) => println!(
                    "Connected as {} in {}.",
                    s.user.as_deref().unwrap_or("?"),
                    s.team.as_deref().unwrap_or("?")
                ),
                (true, false) => {
                    println!("Not connected{}", s.error.map(|e| format!(": {e}")).unwrap_or_else(|| ".".into()));
                }
            }
            Ok(())
        }
        SlackAction::Search { query } => {
            let found = client()?.slack_search(&query.join(" ")).await?;
            let found = found.as_array().cloned().unwrap_or_default();
            if found.is_empty() {
                println!("Nothing found.");
            }
            for m in found {
                let s = |k: &str| m[k].as_str().unwrap_or_default().to_string();
                println!("{} in {}: {}", s("from"), s("place"), s("text").replace('\n', " "));
                if let Some(url) = m["url"].as_str() {
                    println!("  {url}");
                }
            }
            Ok(())
        }
        SlackAction::Read { link } => {
            let read = client()?.slack_read(&link).await?;
            let place = read["place"].as_str().unwrap_or_default();
            println!("{place}");
            for m in read["messages"].as_array().into_iter().flatten() {
                println!("{}: {}", m["from"].as_str().unwrap_or("?"), m["text"].as_str().unwrap_or_default());
            }
            Ok(())
        }
        SlackAction::Style { learn } => {
            match client()?.slack_style(learn).await? {
                Some(style) => println!("{}", style.text),
                None => println!("Not learned yet (it learns once Slack is connected). Write plainly and briefly."),
            }
            Ok(())
        }
        SlackAction::Who { name } => {
            let people = client()?.slack_people(&name.join(" ")).await?;
            let people = people.as_array().cloned().unwrap_or_default();
            if people.is_empty() {
                println!("No one matches.");
            }
            for p in people {
                let title = p["title"].as_str().map(|t| format!(", {t}")).unwrap_or_default();
                println!("{} (@{}{title})", p["name"].as_str().unwrap_or("?"), p["handle"].as_str().unwrap_or("?"));
            }
            Ok(())
        }
        SlackAction::Draft { to, title, about, text } => {
            let text = if text == ["-"] {
                let mut s = String::new();
                std::io::Read::read_to_string(&mut std::io::stdin(), &mut s)?;
                s
            } else {
                text.join(" ")
            };
            // A worker's draft is its task's result (Pico tells workers which task they are).
            let task = std::env::var("PICO_TASK").ok().and_then(|t| t.parse().ok());
            let card = client()?.slack_draft(&to, &text, title, about, task).await?;
            let reply = card.reply.as_ref();
            println!(
                "Drafted for {} ({}): it's on a card for the user to read, change and send.",
                reply.map_or("?", |r| r.to.as_str()),
                reply.map_or("?", |r| r.place.as_str())
            );
            Ok(())
        }
        SlackAction::Disconnect => {
            match std::fs::remove_file(paths::slack_tokens()) {
                Ok(()) => println!("Forgot the Slack tokens; the daemon stops watching within 30 seconds."),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => println!("Slack wasn't connected."),
                Err(e) => return Err(e).context("removing the tokens"),
            }
            Ok(())
        }
    }
}

/// One line from the terminal, after `prompt`.
fn ask(prompt: &str) -> Result<String> {
    use std::io::Write as _;
    eprint!("{prompt}");
    std::io::stderr().flush()?;
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    Ok(line.trim().to_string())
}

fn client() -> Result<Client> {
    Ok(Client::new(paths::url(), paths::token().context("reading the API token")?))
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    // Pico was monism: its folders move over the first time (see `pico_home`).
    paths::move_from_monism();
    match cli.command {
        Command::Serve { port, bind, offline } => {
            from_launchd()?;
            serve(port, &bind, offline).await
        }
        Command::Say { text, wait } => say(&text.join(" "), wait).await,
        Command::Brief { json } => {
            let b = client()?.brief().await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&b)?);
            } else {
                print!("{b}");
            }
            Ok(())
        }
        Command::Usage { days, top, json } => {
            let r = client()?.usage(days, top).await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&r)?);
            } else {
                print!("{r}");
            }
            Ok(())
        }
        Command::Spend { days, top, json } => {
            let r = client()?.spend(days, top).await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&r)?);
            } else {
                print!("{r}");
            }
            Ok(())
        }
        Command::Answer { decision, answer, scope, reason } => {
            let r = client()?.answer(decision, &answer.join(" "), scope, reason).await?;
            match r.held_until {
                // Held (Settings → Take back): it counts then, unless taken back in the app.
                Some(at) => println!("{}: {} (counts at {})", r.decision_id, r.answer, at.format("%H:%M:%S UTC")),
                None => println!("{}: {}", r.decision_id, r.answer),
            }
            Ok(())
        }
        Command::Dismiss { card } => {
            let c = client()?.dismiss_card(card).await?;
            println!("{}: dismissed ({})", c.id, c.title);
            Ok(())
        }
        Command::Show { decision } => {
            println!("{}", serde_json::to_string_pretty(&client()?.decision(decision).await?)?);
            Ok(())
        }
        Command::Messages { after } => {
            for m in client()?.messages_after(after).await? {
                println!("{} {}", m.created_at.format("%H:%M"), m.text);
            }
            Ok(())
        }
        Command::Stop => {
            let r = client()?.stop().await?;
            println!("Stopped {} worker(s).", r.stopped_tasks.len());
            Ok(())
        }
        Command::Open { print } => open(print),
        Command::Log { follow, task, kind, lines, json } => log(follow, task, &kind, lines, json).await,
        Command::Trace { task, json } => trace(task, json).await,
        Command::Slack { action } => slack(action).await,
        Command::Push { action } => push(action).await,
    }
}

async fn push(action: PushAction) -> Result<()> {
    use pico_daemon::push::{Keys, PushKey};
    use pico_protocol::api::PushEnv;
    match action {
        PushAction::Key { file, team, key_id, sandbox } => {
            let pem = std::fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))?;
            let named =
                file.file_stem().and_then(|n| n.to_str()).and_then(|n| n.strip_prefix("AuthKey_")).map(String::from);
            let Some(key_id) = key_id.or(named) else {
                bail!("which key is it? Say --key-id (it's in Apple's file name: AuthKey_<key id>.p8)");
            };
            let key = PushKey::new(&pem, key_id.trim(), team.trim()).map_err(|e| anyhow!(e))?;
            let env = if sandbox { PushEnv::Sandbox } else { PushEnv::Production };
            Keys::new(paths::push_keys()).save(env, &key).context("saving the push key")?;
            println!(
                "Kept the {} push key {} (team {}). Phones with notifications on get them now; try it with `pico push test`.",
                env.as_str(),
                key.key_id,
                key.team_id
            );
            Ok(())
        }
        PushAction::Test => {
            let c = client()?;
            let devices = c.devices().await?;
            if devices.devices.is_empty() {
                println!("No phone is linked yet: Settings → Phone.");
            }
            for d in devices.devices {
                let r = c.test_push(&d.id).await?;
                match r.problem {
                    None => println!("{}: sent", d.name),
                    Some(p) => println!("{}: not sent, {p}", d.name),
                }
            }
            Ok(())
        }
    }
}

fn print_entry(e: &pico_protocol::api::LogEntry, json: bool) -> Result<()> {
    if json {
        println!("{}", serde_json::to_string(e)?);
    } else {
        println!("{}", logview::line(e));
    }
    Ok(())
}

async fn log(follow: bool, task: Option<TaskId>, kinds: &[String], lines: u32, json: bool) -> Result<()> {
    let c = client()?;
    let mut last = 0;
    for e in c.log(0, task, kinds, Some(lines)).await? {
        last = e.seq;
        print_entry(&e, json)?;
    }
    if !follow {
        return Ok(());
    }
    // Survives the daemon restarting: says so once, then picks up where it left off.
    let mut away = false;
    loop {
        tokio::time::sleep(Duration::from_millis(500)).await;
        match c.log(last, task, kinds, None).await {
            Ok(entries) => {
                if away {
                    eprintln!("(Pico is back)");
                    away = false;
                }
                for e in entries {
                    last = e.seq;
                    print_entry(&e, json)?;
                }
            }
            Err(pico_daemon::client::ClientError::Unreachable { .. }) => {
                if !away {
                    eprintln!("(Pico isn't running; waiting for it)");
                    away = true;
                }
            }
            Err(e) => return Err(e.into()),
        }
    }
}

async fn trace(task: TaskId, json: bool) -> Result<()> {
    let t = client()?.trace(task).await?;
    if json {
        println!("{}", serde_json::to_string_pretty(&t)?);
        return Ok(());
    }
    let task = &t.task;
    println!("{} {}  [{}]  in {}", task.id, task.title, task.status, task.repo);
    println!("  backend {}, session {}", task.backend, task.native_session_id.as_deref().unwrap_or("-"));
    for (label, value) in [("summary", &task.summary), ("proof", &task.proof), ("blocker", &task.blocker)] {
        if let Some(v) = value {
            println!("  {label}: {v}");
        }
    }
    match &t.transcript {
        Some(path) => println!("  worker transcript: {path}"),
        None if task.native_session_id.is_some() => println!("  worker transcript: not found on this machine"),
        None => {}
    }
    if !t.decisions.is_empty() {
        println!("\ndecisions");
        for d in &t.decisions {
            let answer = match (&d.answer, d.answered_by) {
                (Some(a), Some(by)) => format!("→ {a} (by {}, {})", by.as_str(), d.scope.as_str()),
                _ => "→ waiting on you".into(),
            };
            println!("  {} {}  {answer}", d.id, d.question);
        }
    }
    println!("\ntimeline");
    for e in &t.log {
        println!("  {}", logview::line(e));
    }
    Ok(())
}

/// The token travels in the URL fragment, which browsers never send to the server; the page
/// keeps it and removes it from the address bar.
fn open(print: bool) -> Result<()> {
    let base = paths::url();
    let url = format!("{base}/#token={}", paths::token().context("reading the API token")?);
    if print {
        println!("{url}");
        return Ok(());
    }
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    std::process::Command::new(opener).arg(&url).status().with_context(|| format!("running {opener}"))?;
    println!("Opened {base}");
    Ok(())
}

async fn say(text: &str, wait: u64) -> Result<()> {
    let c = client()?;
    let since = c.messages_after(MessageId(0)).await?.last().map_or(MessageId(0), |m| m.id);
    let ack = c.say(text).await?;
    println!("{}", ack.text);
    let deadline = tokio::time::Instant::now() + Duration::from_secs(wait);
    let mut seen = since;
    while tokio::time::Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(500)).await;
        for m in c.messages_after(seen).await? {
            seen = m.id;
            if m.signal_id == Some(ack.signal_id) {
                println!("{}", m.text);
                return Ok(());
            }
        }
    }
    Ok(())
}

/// Resolves on Ctrl-C or SIGTERM (what launchd sends).
async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut s) => {
                s.recv().await;
            }
            Err(_) => std::future::pending().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {}
        () = terminate => {}
    }
}

/// The lead's model, per `[lead] via` (see [`LeadVia`]).
async fn lead_model(
    cfg: &LeadConfig,
    accounts: Vec<(String, Option<std::path::PathBuf>)>,
) -> (Arc<dyn LeadModel>, ModelChoice) {
    let effort = cfg.effort.as_deref().and_then(Effort::named);
    let claude_code = || {
        let model = cfg.model.clone().or_else(|| Some("opus".into()));
        tracing::info!(
            model = model.as_deref().unwrap_or_default(),
            accounts = accounts.len(),
            "lead: your Claude Code login (claude -p)"
        );
        let used = ModelChoice { harness: Some("claude-code".into()), model: model.clone(), effort };
        let lead =
            ClaudeCodeLead::new(ClaudeBackend::default().program, model, paths::home().join("lead"), &[paths::home()])
                .with_accounts(accounts.clone())
                .with_chat_model(cfg.chat_model.clone())
                .with_effort(cfg.effort.clone());
        (Arc::new(lead) as Arc<dyn LeadModel>, used)
    };
    let api = async || match AnthropicModel::from_env().await {
        Ok(mut m) => {
            if let Some(model) = &cfg.model {
                m.model.clone_from(model);
            }
            if let Some(effort) = &cfg.effort {
                m.effort.clone_from(effort);
            }
            tracing::info!(model = %m.model, "lead: the Messages API");
            let used = ModelChoice {
                harness: Some("api".into()),
                model: Some(m.model.clone()),
                effort: Effort::named(&m.effort),
            };
            Ok((Arc::new(m) as Arc<dyn LeadModel>, used))
        }
        Err(e) => Err(e),
    };
    let offline = |why: &str| {
        tracing::warn!("{why}; running offline (the lead only understands `in <path>: <instructions>`)");
        (
            Arc::new(OfflineModel) as Arc<dyn LeadModel>,
            ModelChoice { harness: Some("offline".into()), ..ModelChoice::default() },
        )
    };
    let has_key =
        ["ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN"].iter().any(|k| std::env::var(k).is_ok_and(|v| !v.is_empty()));
    match cfg.via {
        LeadVia::Offline => offline("[lead] via = \"offline\""),
        LeadVia::ClaudeCode => claude_code(),
        LeadVia::Api => api().await.unwrap_or_else(|e| offline(&e.to_string())),
        LeadVia::Auto if has_key => api().await.unwrap_or_else(|e| offline(&e.to_string())),
        LeadVia::Auto if ClaudeCodeLead::available(&ClaudeBackend::default().program).await => claude_code(),
        LeadVia::Auto => api().await.unwrap_or_else(|e| offline(&format!("no `claude` on PATH, and {e}"))),
    }
}

/// Build the lead again each time what it runs on changes in Settings → Agents.
async fn relead(
    state: Arc<AppState>,
    switch: Arc<Switchable>,
    cfg: LeadConfig,
    accounts: Vec<(String, Option<std::path::PathBuf>)>,
) {
    loop {
        state.relead.notified().await;
        match pico_core::models::load(&state.store).await {
            Ok(chosen) => {
                let lead = pico_core::models::lead_config(&cfg, &chosen);
                let (model, used) = lead_model(&lead, accounts.clone()).await;
                switch.set(model);
                *state.lead_in_use.write().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(used);
            }
            Err(e) => tracing::warn!(error = %e, "couldn't read what the lead runs on"),
        }
    }
}

/// Started by launchd from the app (its agent, in the app, says `PICO_LAUNCHD=1`): launchd gives
/// a bare environment and no terminal. Take your login shell's `PATH` and `LANG`, send what's
/// printed to `logs/daemon.stdout.log` and `logs/daemon.stderr.log`, and run again with them, as
/// the same process (launchd keeps watching it).
#[cfg(unix)]
fn from_launchd() -> Result<()> {
    use std::os::unix::process::CommandExt as _;
    if std::env::var("PICO_LAUNCHD").as_deref() != Ok("1") {
        return Ok(());
    }
    let logs = paths::logs();
    std::fs::create_dir_all(&logs).with_context(|| format!("creating {}", logs.display()))?;
    let open = |name: &str| std::fs::OpenOptions::new().create(true).append(true).open(logs.join(name));
    let err = std::process::Command::new(std::env::current_exe()?)
        .args(std::env::args_os().skip(1))
        .envs(pico_home::login_env())
        .env("PICO_LAUNCHD", "ready")
        .stdout(open("daemon.stdout.log")?)
        .stderr(open("daemon.stderr.log")?)
        .exec();
    Err(err).context("running again with your login shell's PATH")
}

#[cfg(not(unix))]
fn from_launchd() -> Result<()> {
    Ok(())
}

/// Log as JSON lines to `logs/daemon.YYYY-MM-DD.log` (14 days kept), and to the terminal when
/// there is one (run by launchd from the app, stderr is a file that would only grow: the day's
/// logs have it all). Panics are logged too. Keep the guard until exit: it flushes the file.
fn init_logging() -> Result<tracing_appender::non_blocking::WorkerGuard> {
    use std::io::IsTerminal as _;
    use tracing_subscriber::layer::SubscriberExt;
    use tracing_subscriber::util::SubscriberInitExt;

    let files = tracing_appender::rolling::Builder::new()
        .rotation(tracing_appender::rolling::Rotation::DAILY)
        .filename_prefix("daemon")
        .filename_suffix("log")
        .max_log_files(14)
        .build(paths::logs())
        .with_context(|| format!("creating {}", paths::logs().display()))?;
    let (file, guard) = tracing_appender::non_blocking(files);
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(std::io::stderr().is_terminal().then(|| tracing_subscriber::fmt::layer().with_writer(std::io::stderr)))
        .with(tracing_subscriber::fmt::layer().json().with_writer(file))
        .init();
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!(panic = %info, "panic");
        default_hook(info);
    }));
    Ok(guard)
}

/// Whether `program` is on the `PATH`.
fn on_path(program: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(program).is_file()))
}

/// A backend for every agent workers can run on (see `Config::agents`).
fn worker_backends(cfg: &Config) -> Vec<Arc<dyn Backend>> {
    let mut out: Vec<Arc<dyn Backend>> = vec![];
    for a in cfg.agents() {
        match a.kind.as_str() {
            "claude" => out.push(Arc::new(ClaudeBackend {
                name: a.name.clone(),
                config_dir: a.home_dir(),
                setting_sources: cfg.worker.setting_sources.clone(),
                extra_args: cfg.worker.extra_args.clone(),
                ..Default::default()
            })),
            "codex" => out.push(Arc::new(pico_agents::codex::CodexBackend {
                name: a.name.clone(),
                codex_home: a.home_dir(),
                ..Default::default()
            })),
            other => tracing::warn!(agent = %a.name, kind = other, "unknown agent kind; skipped"),
        }
    }
    out
}

/// The agent accounts Pico runs on, for Settings' usage: the workers', then the lead's that
/// aren't workers'.
fn agent_accounts(cfg: &Config) -> Vec<pico_daemon::usage::Agent> {
    let mut out: Vec<pico_daemon::usage::Agent> = cfg
        .agents()
        .into_iter()
        .map(|a| pico_daemon::usage::Agent { home: a.home_dir(), name: a.name, kind: a.kind })
        .collect();
    for (name, home) in cfg.claude_accounts() {
        if !out.iter().any(|a| a.name == name) {
            out.push(pico_daemon::usage::Agent { name, kind: "claude".into(), home });
        }
    }
    out
}

async fn serve(port: u16, bind: &str, offline: bool) -> Result<()> {
    std::fs::create_dir_all(paths::home())?;
    let _log_guard = init_logging()?;
    tracing::info!(version = env!("CARGO_PKG_VERSION"), data = %paths::home().display(), "Pico starting");
    let mut cfg: Config = match std::fs::read_to_string(paths::config()) {
        Ok(text) => toml::from_str(&text).with_context(|| format!("reading {}", paths::config().display()))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Config::default(),
        Err(e) => return Err(e).with_context(|| format!("reading {}", paths::config().display())),
    };
    let store = pico_store::Store::open(paths::db()).await.context("opening the store")?;
    let token = paths::token().context("creating the API token")?;

    if let Some(home) = std::env::home_dir() {
        cfg.discover_agents(&home, on_path);
    }
    // As `pico.toml` says, with what you chose in Settings → Agents over it; built again when
    // you change it there.
    let chosen = pico_core::models::load(&store).await.unwrap_or_default();
    let lead = pico_core::models::lead_config(&cfg.lead, &chosen);
    let (switch, lead_used) = if offline {
        (None, ModelChoice { harness: Some("offline".into()), ..ModelChoice::default() })
    } else {
        let (model, used) = lead_model(&lead, cfg.claude_accounts()).await;
        (Some(Arc::new(Switchable::new(model))), used)
    };
    let model: Arc<dyn LeadModel> = match &switch {
        Some(s) => s.clone(),
        None => Arc::new(OfflineModel),
    };
    let chat = model.clone();
    let backends = worker_backends(&cfg);
    let agents = agent_accounts(&cfg);
    tracing::info!(agents = ?backends.iter().map(|b| b.name().to_string()).collect::<Vec<_>>(), "worker agents");
    let (pool, events) = WorkerPool::new(backends);
    let clock = Arc::new(SystemClock);
    let activity = pico_core::Activity::default();
    let notifications = Notifications::default();
    // On the Mac, and on the phones (through Apple's push service).
    let (to_phones, phone_notes) = tokio::sync::mpsc::unbounded_channel();
    let notifier = Arc::new(Everywhere(vec![
        Box::new(DesktopNotifier(notifications.clone())),
        Box::new(PhoneNotifier(to_phones)),
    ]));
    let phone_notify = cfg.phone.notify;
    // Developer mode, as you left it (Settings): ids in the panel, and the heavy logs.
    let developer = pico_core::developer::Developer::default();
    if let Err(e) = developer.load(&store).await {
        tracing::warn!(error = %e, "couldn't read whether developer mode is on");
    }
    let services =
        Services { clock: clock.clone(), model, notifier, activity: activity.clone(), developer: developer.clone() };
    let slack_channels = cfg.slack.channels.clone();
    let code_dirs = cfg.code_dirs();
    // Files you attach: kept beside Pico's folder, readable by the lead and its workers.
    let attachments = paths::attachments();
    std::fs::create_dir_all(&attachments)?;
    pico_daemon::attachments::make_private(&attachments);
    cfg.worker.read_dirs = vec![attachments.clone()];
    // What tasks make for you: a folder each, kept (not /tmp).
    let work = pico_home::work();
    std::fs::create_dir_all(&work)?;
    cfg.worker.work_dir = Some(work);
    // Work in a git repo: a worktree of its own each.
    cfg.worker.worktree_dir = Some(pico_home::worktrees());
    let (lead_cfg, accounts) = (cfg.lead.clone(), cfg.claude_accounts());
    let cfg_seen = cfg.clone();
    let core = Core::new(store.clone(), (pool.clone(), events), services, cfg);
    // How much work may do without asking, as you left it (the shield by the prompt).
    if let Err(e) = core.access().load(&store).await {
        tracing::warn!(error = %e, "couldn't read how much access work has");
    }
    let state = AppState::new(store, pool, clock, activity, token, notifications, developer);
    let _ = state.access.set(core.access());
    let _ = state.chat.set(chat);
    let _ = state.config.set(cfg_seen);
    *state.lead_in_use.write().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(lead_used);
    let _ = state.attachments.set(attachments);
    let _ = state.agents.set(agents);
    *state.projects.lock().unwrap_or_else(std::sync::PoisonError::into_inner) =
        pico_core::projects::Projects::new(code_dirs);
    let _ = state
        .slack_files
        .set(pico_daemon::slack::SlackFiles { tokens: paths::slack_tokens(), threads: paths::slack_threads() });
    let _ = state.slack_default_channels.set(slack_channels);
    if let Some(switch) = switch {
        tokio::spawn(relead(state.clone(), switch, lead_cfg, accounts));
    }
    tokio::spawn(pico_daemon::slack::run(state.clone()));
    tokio::spawn(pico_daemon::slack::watch_down(state.clone()));
    tokio::spawn(pico_daemon::signin::run(state.clone()));
    tokio::spawn(pico_daemon::prs::run(state.clone()));
    // Phones linked over Tailscale (Settings → Phone): listened for on the tailnet, same port.
    state.links.open(paths::devices()).context("reading the linked phones")?;
    let _ = state.push.set(Arc::new(Apns::new(Keys::new(paths::push_keys()))));
    tokio::spawn(pico_daemon::push::run(state.clone(), phone_notes, phone_notify));
    // Pico in the phones' Dynamic Island, moved from here while their app isn't open.
    tokio::spawn(pico_daemon::island::run(state.clone()));
    let _ = state.port.set(port);
    tokio::spawn(pico_daemon::links::run(state.clone(), port));

    let listener =
        tokio::net::TcpListener::bind((bind, port)).await.with_context(|| format!("listening on {bind}:{port}"))?;
    tracing::info!("Pico listening on http://{}  (data: {})", listener.local_addr()?, paths::home().display());
    pico_daemon::serve(listener, state, core, Duration::from_secs(30), shutdown_signal()).await
}
