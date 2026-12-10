//! `pico-release`: the signing key, and packaging a built app as an update.
//!
//! ```text
//! pico-release keygen <secret-key-file>
//! pico-release package <app> --base-url <url> --key <secret-key-file> [--notes <file>] [--out <dir>]
//! ```
//!
//! The key's password comes from `PICO_RELEASE_PASSWORD`.

use anyhow::{Context as _, Result, bail};
use std::io::Write as _;
use std::path::PathBuf;

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let password = || std::env::var("PICO_RELEASE_PASSWORD").context("set PICO_RELEASE_PASSWORD to the key's password");
    match args.next().as_deref() {
        Some("keygen") => {
            let secret = PathBuf::from(args.next().context("keygen needs where to write the secret key")?);
            let public = pico_release::keygen(&secret, password()?)?;
            let mut out = std::io::stdout().lock();
            writeln!(out, "secret key: {} (keep it, and its password, safe)", secret.display())?;
            writeln!(out, "public key, for KEY in crates/update/src/lib.rs: {}", public.to_base64())?;
        }
        Some("package") => {
            let app = PathBuf::from(args.next().context("package needs the app")?);
            let (mut base_url, mut key, mut notes, mut out) =
                (None, None, String::new(), PathBuf::from("target/release-files"));
            while let Some(a) = args.next() {
                let mut value = || args.next().with_context(|| format!("{a} needs a value"));
                match a.as_str() {
                    "--base-url" => base_url = Some(value()?),
                    "--key" => key = Some(PathBuf::from(value()?)),
                    "--notes" => notes = std::fs::read_to_string(value()?)?,
                    "--out" => out = PathBuf::from(value()?),
                    other => bail!("unknown option {other}"),
                }
            }
            let key = pico_release::secret_key(&key.context("--key is needed")?, password()?)?;
            let made = pico_release::package(&app, &base_url.context("--base-url is needed")?, &notes, &key, &out)?;
            let mut stdout = std::io::stdout().lock();
            for path in [&made.zip, &made.signature, &made.latest] {
                writeln!(stdout, "{}", path.display())?;
            }
        }
        _ => bail!("pico-release keygen <secret-key-file> | package <app> --base-url <url> --key <file>"),
    }
    Ok(())
}
