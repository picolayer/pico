//! `pico-hub serve [--dir DIR] [--port PORT]`: run the hub. It keeps its log in DIR (by default
//! Pico's folder in Application Support), and writes its port and token there for clients.

use anyhow::{Context as _, Result, bail};
use pico_hub::{Hub, default_dir, server};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const DEFAULT_PORT: u16 = 7610;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with_writer(std::io::stderr)
        .init();
    let mut args = std::env::args().skip(1);
    let mut dir = default_dir();
    let mut port = DEFAULT_PORT;
    match args.next().as_deref() {
        Some("serve") | None => {}
        Some(other) => bail!("unknown command {other}: try `pico-hub serve`"),
    }
    while let Some(a) = args.next() {
        match a.as_str() {
            "--dir" => dir = PathBuf::from(args.next().context("--dir needs a folder")?),
            "--port" => port = args.next().context("--port needs a number")?.parse()?,
            other => bail!("unknown option {other}"),
        }
    }
    tokio::runtime::Builder::new_multi_thread().enable_all().build()?.block_on(serve(&dir, port))
}

async fn serve(dir: &Path, port: u16) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let token = token(dir)?;
    let hub = Arc::new(Hub::open(&dir.join("hub.db"))?);
    let listener =
        tokio::net::TcpListener::bind(("127.0.0.1", port)).await.with_context(|| format!("port {port} is taken"))?;
    let port = listener.local_addr()?.port();
    std::fs::write(dir.join("hub.json"), serde_json::json!({ "port": port }).to_string())?;
    tracing::info!(port, dir = %dir.display(), "listening");
    server::serve(hub, listener, &token).await
}

/// The token clients use, made once and kept readable only by you.
fn token(dir: &Path) -> Result<String> {
    let path = dir.join("token");
    if let Ok(t) = std::fs::read_to_string(&path)
        && !t.trim().is_empty()
    {
        return Ok(t.trim().to_string());
    }
    let t = uuid::Uuid::new_v4().simple().to_string();
    std::fs::write(&path, &t)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(t)
}
