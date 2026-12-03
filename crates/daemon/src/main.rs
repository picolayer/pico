//! `monism`: run the daemon, or talk to it.

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use monism_agents::Backend;
use monism_agents::claude::ClaudeBackend;
use monism_core::{AnthropicModel, Config, Core, LeadModel, OfflineModel, Services, SystemClock, WorkerPool};
use monism_daemon::client::Client;
use monism_daemon::{AppState, DesktopNotifier, paths};
use monism_protocol::{DecisionId, MessageId, Scope};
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
    /// What the lead has said to you.
    Messages {
        /// Only messages after this one (e.g. m12).
        #[arg(long, default_value_t = MessageId(0))]
        after: MessageId,
    },
    /// Stop every worker now.
    Stop,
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
        Command::Answer { decision, answer, scope, reason } => {
            let r = client()?.answer(decision, &answer.join(" "), scope, reason).await?;
            println!("{}: {}", r.decision_id, r.answer);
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
    }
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

async fn serve(port: u16, bind: &str, offline: bool) -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with_writer(std::io::stderr)
        .init();
    std::fs::create_dir_all(paths::home())?;
    let cfg: Config = match std::fs::read_to_string(paths::config()) {
        Ok(text) => toml::from_str(&text).with_context(|| format!("reading {}", paths::config().display()))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Config::default(),
        Err(e) => return Err(e).with_context(|| format!("reading {}", paths::config().display())),
    };
    let store = monism_store::Store::open(paths::db()).await.context("opening the store")?;
    let token = paths::token().context("creating the API token")?;

    let model: Arc<dyn LeadModel> = if offline {
        Arc::new(OfflineModel)
    } else {
        match AnthropicModel::from_env().await {
            Ok(m) => Arc::new(m),
            Err(e) => {
                tracing::warn!("{e}; running offline (the lead only understands `in <path>: <instructions>`)");
                Arc::new(OfflineModel)
            }
        }
    };
    let claude = ClaudeBackend {
        setting_sources: cfg.worker.setting_sources.clone(),
        extra_args: cfg.worker.extra_args.clone(),
        ..Default::default()
    };
    let (pool, events) = WorkerPool::new(vec![Arc::new(claude) as Arc<dyn Backend>]);
    let clock = Arc::new(SystemClock);
    let services = Services { clock: clock.clone(), model, notifier: Arc::new(DesktopNotifier) };
    let core = Core::new(store.clone(), (pool.clone(), events), services, cfg);
    let state = AppState::new(store, pool, clock, token);

    let listener =
        tokio::net::TcpListener::bind((bind, port)).await.with_context(|| format!("listening on {bind}:{port}"))?;
    tracing::info!("monism listening on http://{}  (data: {})", listener.local_addr()?, paths::home().display());
    monism_daemon::serve(listener, state, core, Duration::from_secs(30), shutdown_signal()).await
}
