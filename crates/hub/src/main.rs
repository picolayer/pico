//! `pico-hub [serve] [--dir DIR] [--port PORT]`: run the hub. It keeps its log in DIR (by default
//! Pico's folder in Application Support), and writes its port and token there for clients.
//!
//! `pico-hub card [--dir DIR] FILE`: put a card up in the running hub's inbox, its content as
//! JSON (`-` reads it from standard input). `pico-hub demo [--dir DIR]`: put up a few examples.
//!
//! `PICO_HOLD_MS` (or `--hold-ms`) sets how long an answer can be taken back, whatever the settings
//! say (for tests). `PICO_MAX_FILE` (or `--max-file`) the largest file it keeps, in bytes (1 GiB
//! unless set; tests set less).
//!
//! `PICO_CLAUDE` and `PICO_CODEX` (or `--claude`, `--codex`) are the commands of the agents that do
//! the work: `claude` and `codex`, as your login shell finds them, unless set; `off` for one that's
//! never run. With both off, what you say is only kept. `PICO_WORK` (or
//! `--work`) is where the work is done: `~/.pico`, or `work` in DIR when DIR isn't the usual one.

use anyhow::{Context as _, Result};
use clap::{Args, Parser, Subcommand};
use pico_hub::{Engine, Hub, OFF, Places, Programs, default_dir, server};
use pico_protocol::{CardContent, Entity, Heard, Listening, SetField};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Claude Code's command, unless told.
const CLAUDE: &str = "claude";

/// The examples `pico-hub demo` puts up.
const DEMO: &str = include_str!("demo.json");

/// Pico's hub: the log, the view built from it, and the API clients use.
#[derive(Parser)]
#[command(version, args_conflicts_with_subcommands = true)]
struct Cli {
    /// Where the hub keeps its log, token and port.
    #[arg(long, global = true, default_value_os_t = default_dir())]
    dir: PathBuf,
    #[command(subcommand)]
    command: Option<Command>,
    /// With no command, the hub serves.
    #[command(flatten)]
    serve: Serve,
}

#[derive(Subcommand)]
enum Command {
    /// Run the hub (what `pico-hub` alone does).
    Serve(Serve),
    /// Put a card up in the running hub's inbox.
    Card {
        /// The card's content, as JSON (`-`: standard input).
        file: PathBuf,
    },
    /// Put up a few example cards.
    Demo,
}

#[derive(Args)]
struct Serve {
    /// The port to listen on, on 127.0.0.1 (0: any free one).
    #[arg(long, default_value_t = 7610)]
    port: u16,
    /// How long an answer can be taken back, in milliseconds, whatever the settings say (for tests).
    #[arg(long, env = "PICO_HOLD_MS")]
    hold_ms: Option<u32>,
    /// The largest file it keeps, in bytes (1 GiB unless set; tests set less).
    #[arg(long, env = "PICO_MAX_FILE")]
    max_file: Option<u64>,
    /// The Claude Code command (`off`: it's never run).
    #[arg(long, env = "PICO_CLAUDE", default_value = CLAUDE)]
    claude: String,
    /// The Codex command (`off`: it's never run). Unless set, `codex`, or `off` when `--claude` is
    /// set: with a stand-in for one, the real other is never run.
    #[arg(long, env = "PICO_CODEX")]
    codex: Option<String>,
    /// Where the work is done: worktrees, and folders for what's made (`~/.pico`, unless DIR isn't
    /// the usual one: then `work` in it).
    #[arg(long, env = "PICO_WORK")]
    work: Option<PathBuf>,
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with_writer(std::io::stderr)
        .init();
    let cli = Cli::parse();
    match cli.command {
        None => serve(&cli.dir, &cli.serve),
        Some(Command::Serve(serve_args)) => serve(&cli.dir, &serve_args),
        Some(Command::Card { file }) => card(&cli.dir, &file),
        Some(Command::Demo) => demo(&cli.dir),
    }
}

/// Serve the hub kept in `dir` until it's asked to stop. Opening the hub rebuilds its view from
/// the whole log: blocking work, so it's done before the async runtime starts.
fn serve(dir: &Path, args: &Serve) -> Result<()> {
    let port = args.port;
    std::fs::create_dir_all(dir)?;
    // The only writer: a second hub on the same folder would append to the same log with a view
    // of its own. Held until the process ends.
    let lock = std::fs::File::create(dir.join("hub.lock"))?;
    lock.try_lock().map_err(|e| match e {
        std::fs::TryLockError::WouldBlock => anyhow::anyhow!("a hub is already running for {}", dir.display()),
        std::fs::TryLockError::Error(e) => anyhow::Error::new(e).context("locking hub.lock"),
    })?;
    let token = token(dir)?;
    let max_file = args.max_file.unwrap_or(pico_protocol::MAX_FILE);
    let mut hub = Hub::open(&dir.join("hub.db"))?.with_max_file(max_file);
    if let Some(ms) = args.hold_ms {
        hub = hub.with_hold(i64::from(ms));
    }
    let hub = Arc::new(hub);
    let listening = dir.join("hub.json");
    let listener =
        std::net::TcpListener::bind(("127.0.0.1", port)).with_context(|| format!("listening on 127.0.0.1:{port}"))?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    // Whole or not at all, for a client reading it as it's written.
    let tmp = dir.join("hub.json.tmp");
    std::fs::write(&tmp, serde_json::to_string(&Listening { port })?)?;
    std::fs::rename(&tmp, &listening)?;
    tracing::info!(port, dir = %dir.display(), "listening");
    let codex = args.codex.clone().unwrap_or_else(|| if args.claude == CLAUDE { "codex".into() } else { OFF.into() });
    let programs = Programs { claude: args.claude.clone(), codex };
    let engine = (programs.claude != OFF || programs.codex != OFF).then(|| {
        let places = Places::usual(dir.to_path_buf(), args.work.clone().unwrap_or_else(|| work_dir(dir)));
        Box::new(move |hub| Engine::with(hub, &programs, places)) as server::MakeEngine
    });
    let served = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(async { server::serve(hub, tokio::net::TcpListener::from_std(listener)?, &token, engine).await });
    let _ = std::fs::remove_file(&listening);
    served
}

/// Where a hub keeping its files in `dir` works, unless told. Not in Application Support: its
/// space breaks many projects' own scripts.
fn work_dir(dir: &Path) -> PathBuf {
    match dirs::home_dir() {
        Some(home) if dir == default_dir() => home.join(".pico"),
        _ => dir.join("work"),
    }
}

/// Put up the card in `file` (`-`: standard input).
fn card(dir: &Path, file: &Path) -> Result<()> {
    let json = if file.as_os_str() == "-" {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s)?;
        s
    } else {
        std::fs::read_to_string(file).with_context(|| format!("reading {}", file.display()))?
    };
    let content: CardContent = serde_json::from_str(&json).context("a card's content, as JSON")?;
    let card = pico_client::Client::from_dir(dir)?.put_up(&content)?;
    tracing::info!(key = %card.key, "up: {}", card.content.title);
    Ok(())
}

/// The examples: what they're about, the messages they came from (each named in `demo.json` by a
/// local id, `from` naming them so), and the cards.
#[derive(serde::Deserialize)]
struct Demo {
    entities: Vec<Entity>,
    heard: Vec<DemoHeard>,
    cards: Vec<serde_json::Value>,
}

#[derive(serde::Deserialize)]
struct DemoHeard {
    id: String,
    #[serde(flatten)]
    message: Heard,
}

/// Put up the examples, as the hub running for `dir` would show real ones.
fn demo(dir: &Path) -> Result<()> {
    let client = pico_client::Client::from_dir(dir)?;
    let demo: Demo = serde_json::from_str(DEMO).context("the demo")?;
    for entity in &demo.entities {
        client.claim(entity)?;
    }
    let mut heard = std::collections::HashMap::new();
    for h in &demo.heard {
        heard.insert(h.id.as_str(), client.hear(&h.message)?.key.to_string());
    }
    for mut card in demo.cards {
        if let Some(from) = card.get_mut("from").and_then(|f| f.as_array_mut()) {
            for id in from.iter_mut() {
                let key = id.as_str().and_then(|i| heard.get(i)).context("a demo card names a message it hasn't")?;
                *id = key.clone().into();
            }
        }
        // Fields its extensions set, by `extension/field`, after it's up.
        let fields = card.as_object_mut().and_then(|c| c.remove("fields"));
        let content: CardContent = serde_json::from_value(card).context("a demo card")?;
        let card = client.put_up(&content)?;
        for (name, value) in fields.as_ref().and_then(|f| f.as_object()).into_iter().flatten() {
            let (extension, field) = name.split_once('/').context("a demo field is extension/field")?;
            let set = SetField {
                extension: format!("extension:{extension}").parse()?,
                field: field.into(),
                value: Some(serde_json::from_value(value.clone()).context("a demo field's value")?),
            };
            client.set_field(&card.key, &set)?;
        }
        tracing::info!(key = %card.key, "up: {}", card.content.title);
    }
    Ok(())
}

/// The token clients use, made once and kept readable only by you.
fn token(dir: &Path) -> Result<String> {
    let path = dir.join("token");
    let kept = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        // Unreadable isn't missing: a new token would lock out every client holding the old one.
        Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
    };
    if !kept.trim().is_empty() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
        }
        return Ok(kept.trim().to_string());
    }
    let t = uuid::Uuid::new_v4().simple().to_string();
    let mut file = std::fs::OpenOptions::new();
    file.write(true).create(true).truncate(true);
    // Readable only by you from the moment it exists.
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut file, 0o600);
    std::io::Write::write_all(&mut file.open(&path)?, t.as_bytes())?;
    Ok(t)
}
