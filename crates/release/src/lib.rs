//! Making a release of Pico that installed apps can update to: the signing key, once, and for
//! each release the app zipped, the zip signed, and the manifest that announces it.

use anyhow::{Context as _, Result, bail};
use minisign::{PublicKey, SecretKey};
use pico_update::{Download, Manifest};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// What [`package`] made.
pub struct Packaged {
    pub manifest: Manifest,
    /// The zip of the app.
    pub zip: PathBuf,
    /// Its signature, beside it (`.minisig`).
    pub signature: PathBuf,
    /// The manifest, `latest.json`.
    pub latest: PathBuf,
}

/// Package `app` (a built `.app`) as this Mac's build of a release into `out`: the app zipped,
/// the zip signed with `key`, and `latest.json` announcing it at `base_url` (where the release's
/// files will be served from) with `notes`.
pub fn package(app: &Path, base_url: &str, notes: &str, key: &SecretKey, out: &Path) -> Result<Packaged> {
    let version: semver::Version =
        pico_update::info(app, "CFBundleShortVersionString")?.parse().context("the app's version isn't SemVer")?;
    let name = app.file_stem().context("the app has no name")?.to_string_lossy().replace(' ', "-");
    let platform = pico_update::platform();
    std::fs::create_dir_all(out)?;
    let zip = out.join(format!("{name}-{version}-{platform}.zip"));
    let _ = std::fs::remove_file(&zip);
    // ditto keeps the code signature, links and attributes a plain zip would lose.
    let status = Command::new("/usr/bin/ditto")
        .args(["-c", "-k", "--sequesterRsrc", "--keepParent"])
        .arg(app)
        .arg(&zip)
        .status()?;
    if !status.success() {
        bail!("ditto couldn't zip {}", app.display());
    }
    let signature = minisign::sign(
        None,
        key,
        std::fs::File::open(&zip)?,
        Some(&format!("{name} {version} {platform}")),
        Some("signed by pico-release"),
    )?
    .into_string();
    let signature_path = zip.with_extension("zip.minisig");
    std::fs::write(&signature_path, &signature)?;
    let file_name = zip.file_name().context("the zip has no name")?.to_string_lossy();
    let manifest = Manifest {
        version,
        notes: notes.to_string(),
        platforms: BTreeMap::from([(
            platform,
            Download { url: format!("{}/{file_name}", base_url.trim_end_matches('/')), signature },
        )]),
    };
    let latest = out.join("latest.json");
    std::fs::write(&latest, serde_json::to_string_pretty(&manifest)?)?;
    Ok(Packaged { manifest, zip, signature: signature_path, latest })
}

/// A new signing key, its secret half written to `secret` (encrypted with `password`, readable
/// only by you); the public half, to build into the app, is returned.
pub fn keygen(secret: &Path, password: String) -> Result<PublicKey> {
    if secret.exists() {
        bail!("{} exists: a key is made once, and kept", secret.display());
    }
    let keys = minisign::KeyPair::generate_encrypted_keypair(Some(password))?;
    let text = keys.sk.to_box(Some("pico-next release key"))?.into_string();
    std::fs::write(secret, text)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(secret, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(keys.pk)
}

/// The secret key at `path`, unlocked with `password`.
pub fn secret_key(path: &Path, password: String) -> Result<SecretKey> {
    SecretKey::from_file(path, Some(password)).with_context(|| format!("reading the key at {}", path.display()))
}
