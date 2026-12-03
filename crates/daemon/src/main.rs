//! `monism`: run the daemon, or talk to it.

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use monism_agents::Backend;
use monism_agents::claude::ClaudeBackend;
use monism_core::config::{LeadConfig, LeadVia};
use monism_core::{
    AnthropicModel, ClaudeCodeLead, Config, Core, LeadModel, OfflineModel, Services, SystemClock, WorkerPool,
};
use monism_daemon::client::Client;
use monism_daemon::{AppState, DesktopNotifier, Notifications, logview, paths};
use monism_protocol::{CardId, DecisionId, MessageId, Scope, TaskId};
use std::sync::Arc;
use std::time::Duration;

#[derive(Parser)]
#[command(
    name = "monism",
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
    /// Answer a decision card: `monism answer d3 retry` or `monism answer d3 1`.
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
    /// Put a card away: `monism dismiss c3`.
    Dismiss { card: CardId },
    /// What the lead has said to you.
    Messages {
        /// Only messages after this one (e.g. m12).
        #[arg(long, default_value_t = MessageId(0))]
        after: MessageId,
    },
    /// Stop every worker now.
    Stop,
    /// The event log: everything monism saw and did, oldest first.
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
}

fn client() -> Result<Client> {
    Ok(Client::new(paths::url(), paths::token().context("reading the API token")?))
}

#[tokio::main]
async fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Serve { port, bind, offline } => serve(port, &bind, offline).await,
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
        Command::Answer { decision, answer, scope, reason } => {
            let r = client()?.answer(decision, &answer.join(" "), scope, reason).await?;
            println!("{}: {}", r.decision_id, r.answer);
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
    }
}

fn print_entry(e: &monism_protocol::api::LogEntry, json: bool) -> Result<()> {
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
                    eprintln!("(monism is back)");
                    away = false;
                }
                for e in entries {
                    last = e.seq;
                    print_entry(&e, json)?;
                }
            }
            Err(monism_daemon::client::ClientError::Unreachable { .. }) => {
                if !away {
                    eprintln!("(monism isn't running; waiting for it)");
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
async fn lead_model(cfg: &LeadConfig, accounts: Vec<(String, Option<std::path::PathBuf>)>) -> Arc<dyn LeadModel> {
    let claude_code = || {
        let model = cfg.model.clone().or_else(|| Some("opus".into()));
        tracing::info!(
            model = model.as_deref().unwrap_or_default(),
            accounts = accounts.len(),
            "lead: your Claude Code login (claude -p)"
        );
        let lead =
            ClaudeCodeLead::new(ClaudeBackend::default().program, model, paths::home().join("lead"), &[paths::home()])
                .with_accounts(accounts.clone())
                .with_chat_model(cfg.chat_model.clone());
        Arc::new(lead) as Arc<dyn LeadModel>
    };
    let api = async || match AnthropicModel::from_env().await {
        Ok(mut m) => {
            if let Some(model) = &cfg.model {
                m.model.clone_from(model);
            }
            tracing::info!(model = %m.model, "lead: the Messages API");
            Ok(Arc::new(m) as Arc<dyn LeadModel>)
        }
        Err(e) => Err(e),
    };
    let offline = |why: &str| {
        tracing::warn!("{why}; running offline (the lead only understands `in <path>: <instructions>`)");
        Arc::new(OfflineModel) as Arc<dyn LeadModel>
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

/// Log to the terminal and, as JSON lines, to `logs/daemon.YYYY-MM-DD.log` (14 days kept).
/// Panics are logged too. Keep the guard until exit: it flushes the file.
fn init_logging() -> Result<tracing_appender::non_blocking::WorkerGuard> {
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
        .with(tracing_subscriber::fmt::layer().with_writer(std::io::stderr))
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
            "codex" => out.push(Arc::new(monism_agents::codex::CodexBackend {
                name: a.name.clone(),
                codex_home: a.home_dir(),
                ..Default::default()
            })),
            other => tracing::warn!(agent = %a.name, kind = other, "unknown agent kind; skipped"),
        }
    }
    out
}

async fn serve(port: u16, bind: &str, offline: bool) -> Result<()> {
    std::fs::create_dir_all(paths::home())?;
    let _log_guard = init_logging()?;
    tracing::info!(version = env!("CARGO_PKG_VERSION"), data = %paths::home().display(), "monism starting");
    let mut cfg: Config = match std::fs::read_to_string(paths::config()) {
        Ok(text) => toml::from_str(&text).with_context(|| format!("reading {}", paths::config().display()))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Config::default(),
        Err(e) => return Err(e).with_context(|| format!("reading {}", paths::config().display())),
    };
    let store = monism_store::Store::open(paths::db()).await.context("opening the store")?;
    let token = paths::token().context("creating the API token")?;

    if let Some(home) = std::env::home_dir() {
        cfg.discover_agents(&home, on_path);
    }
    let model = if offline { Arc::new(OfflineModel) } else { lead_model(&cfg.lead, cfg.claude_accounts()).await };
    let chat = model.clone();
    let backends = worker_backends(&cfg);
    tracing::info!(agents = ?backends.iter().map(|b| b.name().to_string()).collect::<Vec<_>>(), "worker agents");
    let (pool, events) = WorkerPool::new(backends);
    let clock = Arc::new(SystemClock);
    let activity = monism_core::Activity::default();
    let notifications = Notifications::default();
    let notifier = Arc::new(DesktopNotifier(notifications.clone()));
    let services = Services { clock: clock.clone(), model, notifier, activity: activity.clone() };
    let core = Core::new(store.clone(), (pool.clone(), events), services, cfg);
    let state = AppState::new(store, pool, clock, activity, token, notifications);
    let _ = state.chat.set(chat);

    let listener =
        tokio::net::TcpListener::bind((bind, port)).await.with_context(|| format!("listening on {bind}:{port}"))?;
    tracing::info!("monism listening on http://{}  (data: {})", listener.local_addr()?, paths::home().display());
    monism_daemon::serve(listener, state, core, Duration::from_secs(30), shutdown_signal()).await
}
