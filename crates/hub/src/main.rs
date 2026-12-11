//! `pico-hub serve [--dir DIR] [--port PORT]`: run the hub. It keeps its log in DIR (by default
//! Pico's folder in Application Support), and writes its port and token there for clients.
//!
//! `pico-hub card [--dir DIR] FILE`: put a card up in the running hub's inbox, its content as
//! JSON (`-` reads it from standard input). `pico-hub demo [--dir DIR]`: put up a few examples.
//!
//! `PICO_HOLD_MS` sets how long an answer can be taken back (5 s unless set; tests set less).

use anyhow::{Context as _, Result, bail};
use pico_hub::{HOLD_MS, Hub, default_dir, server};
use pico_protocol::{CardContent, Listening};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const DEFAULT_PORT: u16 = 7610;

/// The examples `pico-hub demo` puts up.
const DEMO: &str = include_str!("demo.json");

enum Command {
    Serve,
    Card,
    Demo,
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with_writer(std::io::stderr)
        .init();
    let mut args = std::env::args().skip(1);
    let command = match args.next().as_deref() {
        None | Some("serve") => Command::Serve,
        Some("card") => Command::Card,
        Some("demo") => Command::Demo,
        Some(other) => bail!("unknown command {other}: try `pico-hub serve`, `pico-hub card FILE` or `pico-hub demo`"),
    };
    let mut dir = default_dir();
    let mut port = DEFAULT_PORT;
    let mut file = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--dir" => dir = PathBuf::from(args.next().context("--dir needs a folder")?),
            "--port" => port = args.next().context("--port needs a number")?.parse()?,
            _ if matches!(command, Command::Card) && file.is_none() => file = Some(a),
            other => bail!("unknown option {other}"),
        }
    }
    match command {
        Command::Serve => serve(&dir, port),
        Command::Card => card(&dir, file.as_deref()),
        Command::Demo => demo(&dir),
    }
}

/// Serve the hub kept in `dir` until it's asked to stop. Opening the hub rebuilds its view from
/// the whole log: blocking work, so it's done before the async runtime starts.
fn serve(dir: &Path, port: u16) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    // The only writer: a second hub on the same folder would append to the same log with a view
    // of its own. Held until the process ends.
    let lock = std::fs::File::create(dir.join("hub.lock"))?;
    lock.try_lock().map_err(|_| anyhow::anyhow!("a hub is already running for {}", dir.display()))?;
    let token = token(dir)?;
    let hold = match std::env::var("PICO_HOLD_MS") {
        Ok(ms) => i64::from(ms.parse::<u32>().context("PICO_HOLD_MS is a number of milliseconds")?),
        Err(_) => HOLD_MS,
    };
    let hub = Arc::new(Hub::open(&dir.join("hub.db"))?.with_hold(hold));
    let listening = dir.join("hub.json");
    tokio::runtime::Builder::new_multi_thread().enable_all().build()?.block_on(async {
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", port))
            .await
            .with_context(|| format!("listening on 127.0.0.1:{port}"))?;
        let port = listener.local_addr()?.port();
        // Whole or not at all, for a client reading it as it's written.
        let tmp = dir.join("hub.json.tmp");
        std::fs::write(&tmp, serde_json::to_string(&Listening { port })?)?;
        std::fs::rename(&tmp, &listening)?;
        tracing::info!(port, dir = %dir.display(), "listening");
        let served = server::serve(hub, listener, &token).await;
        let _ = std::fs::remove_file(&listening);
        served
    })
}

/// Put up the card in `file` (`-`: standard input).
fn card(dir: &Path, file: Option<&str>) -> Result<()> {
    let file = file.context("which card? `pico-hub card FILE`, its content as JSON (`-` for standard input)")?;
    let json = if file == "-" {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s)?;
        s
    } else {
        std::fs::read_to_string(file).with_context(|| format!("reading {file}"))?
    };
    let content: CardContent = serde_json::from_str(&json).context("a card's content, as JSON")?;
    let card = pico_client::Client::from_dir(dir)?.put_up(&content)?;
    tracing::info!(key = card.key, "up: {}", card.content.title);
    Ok(())
}

/// Put up the examples, as the hub running for `dir` would show real ones.
fn demo(dir: &Path) -> Result<()> {
    let client = pico_client::Client::from_dir(dir)?;
    let cards: Vec<CardContent> = serde_json::from_str(DEMO).context("the demo cards")?;
    for content in &cards {
        let card = client.put_up(content)?;
        tracing::info!(key = card.key, "up: {}", card.content.title);
    }
    Ok(())
}

/// The token clients use, made once and kept readable only by you.
fn token(dir: &Path) -> Result<String> {
    let path = dir.join("token");
    if let Ok(t) = std::fs::read_to_string(&path)
        && !t.trim().is_empty()
    {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
        }
        return Ok(t.trim().to_string());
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
