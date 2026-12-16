//! Quand Universal Installer core: offline-first SDK version manager.
//!
//! Scope honesty (Universal Installer Phase): installation from a local,
//! already-packaged SDK directory (`scripts/package-sdk.ps1` output) with
//! SHA-256 integrity verification and transactional activation. Network
//! download and release signing are NOT implemented (no official release
//! channel or signing key exists yet); checksums prove integrity, not
//! authenticity. See `docs/installer/`.

use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// Resolve the Quand install root: `$QUAND_HOME`, else a user-level
/// platform default. Never requires administrator privileges.
pub fn default_root() -> PathBuf {
    if let Ok(h) = std::env::var("QUAND_HOME") {
        if !h.trim().is_empty() {
            return PathBuf::from(h);
        }
    }
    match std::env::consts::OS {
        "windows" => {
            let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| home_string());
            Path::new(&base).join("Quand")
        }
        "macos" => home_dir()
            .join("Library")
            .join("Application Support")
            .join("Quand"),
        _ => {
            let base = std::env::var("XDG_DATA_HOME")
                .ok()
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| home_dir().join(".local").join("share"));
            base.join("quand")
        }
    }
}

fn home_string() -> String {
    home_dir().to_string_lossy().into_owned()
}

fn home_dir() -> PathBuf {
    std::env::var("HOME")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| std::env::var("USERPROFILE").ok().filter(|s| !s.is_empty()))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let bytes =
        std::fs::read(path).map_err(|e| format!("cannot read '{}': {}", path.display(), e))?;
    let mut h = Sha256::new();
    h.update(&bytes);
    Ok(format!("{:x}", h.finalize()))
}

/// 128-bit staging token from the OS CSPRNG via `getrandom`
/// (BCryptGenRandom on Windows, getrandom(2) on Linux, SecRandom on macOS).
/// Fail-closed: if OS randomness is unavailable this returns Err and the
/// caller refuses to create any staging directory. There is deliberately
/// NO fallback to time/PID/counter-derived values.
fn staging_token() -> Result<String, String> {
    staging_token_from(|buf| getrandom::fill(buf).map_err(|e| e.to_string()))
}

/// Testable core: fills 16 bytes through the supplied source and hex-encodes.
fn staging_token_from<F>(fill: F) -> Result<String, String>
where
    F: FnOnce(&mut [u8; 16]) -> Result<(), String>,
{
    let mut bytes = [0u8; 16];
    fill(&mut bytes).map_err(|e| {
        format!(
            "OS randomness unavailable; refusing to create staging directory (fail-closed): {e}"
        )
    })?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(windows)]
fn has_reparse_attr(path: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    std::fs::symlink_metadata(path)
        .map(|m| m.file_attributes() & 0x400 != 0)
        .unwrap_or(false)
}

#[cfg(not(windows))]
fn has_reparse_attr(_path: &Path) -> bool {
    false
}

fn is_symlink_or_reparse(path: &Path) -> bool {
    match std::fs::symlink_metadata(path) {
        Ok(m) => m.file_type().is_symlink() || has_reparse_attr(path),
        Err(_) => false,
    }
}

/// Create `.{prefix}-{token}` under root exclusively (never pre-deletes).
/// `create_dir` is atomic: it fails if the path already exists for any
/// reason (file, directory, or symlink), and we retry with a fresh token.
fn create_staging_dir(root: &Path, prefix: &str) -> Result<PathBuf, String> {
    // The install root itself may not exist yet on a fresh QUAND_HOME;
    // creating it (trusted per-user path) is not staging pre-deletion.
    std::fs::create_dir_all(root)
        .map_err(|e| format!("cannot create install root '{}': {}", root.display(), e))?;
    for _ in 0..16 {
        let dir = root.join(format!(".{prefix}-{}", staging_token()?));
        match std::fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => {
                return Err(format!(
                    "cannot create staging directory '{}': {}",
                    dir.display(),
                    e
                ))
            }
        }
    }
    Err("could not create a unique staging directory after retries".to_string())
}

/// Remove a staging directory only when it is a real directory created by
/// this process's naming scheme and is not a symlink/reparse point. Refuses
/// (leaves untouched) anything else — cleanup never follows planted links.
fn remove_owned_dir(path: &Path) {
    if let Ok(m) = std::fs::symlink_metadata(path) {
        if is_symlink_or_reparse(path) {
            return;
        }
        if m.is_dir() {
            let _ = std::fs::remove_dir_all(path);
        } else {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// Minimal `"key": "value"` extraction for our own generated manifests.
fn json_string(text: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let start = text.find(&pat)? + pat.len();
    let rest = &text[start..];
    let colon = rest.find(':')?;
    let rest = rest[colon + 1..].trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

pub const MAX_DOWNLOAD_BYTES: u64 = 512 * 1024 * 1024;

/// Download URL policy: HTTPS everywhere, HTTP only for loopback
/// (local test servers). TLS verification is performed by ureq/rustls
/// with webpki roots; it is never disabled.
pub fn validate_download_url(url: &str) -> Result<(), String> {
    let uri: ureq::http::Uri = url
        .parse()
        .map_err(|_| format!("invalid download URL '{}'", url))?;
    let scheme = uri.scheme_str().unwrap_or("");
    let host = uri.host().unwrap_or("");
    let loopback = matches!(host, "127.0.0.1" | "localhost" | "::1");
    match scheme {
        "https" => Ok(()),
        "http" if loopback => Ok(()),
        "http" => Err(format!(
            "refusing plaintext HTTP download for non-loopback host '{}'",
            host
        )),
        other => Err(format!("unsupported download scheme '{}'", other)),
    }
}

pub fn download_limited(url: &str, max_bytes: u64) -> Result<Vec<u8>, String> {
    validate_download_url(url)?;
    let agent = ureq::Agent::new_with_config(
        ureq::config::Config::builder()
            .timeout_global(Some(std::time::Duration::from_secs(120)))
            .build(),
    );
    let mut resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("download failed for '{}': {}", url, e))?;
    use std::io::Read;
    let mut buf = Vec::new();
    resp.body_mut()
        .as_reader()
        .take(max_bytes + 1)
        .read_to_end(&mut buf)
        .map_err(|e| format!("download interrupted for '{}': {}", url, e))?;
    if buf.len() as u64 > max_bytes {
        return Err(format!(
            "download exceeds size limit ({} bytes) for '{}'",
            max_bytes, url
        ));
    }
    Ok(buf)
}

fn cmp_dotted_version(a: &str, b: &str) -> std::cmp::Ordering {
    let pa: Vec<u64> = a.split('.').map(|x| x.parse().unwrap_or(0)).collect();
    let pb: Vec<u64> = b.split('.').map(|x| x.parse().unwrap_or(0)).collect();
    for i in 0..pa.len().max(pb.len()) {
        let (x, y) = (
            pa.get(i).copied().unwrap_or(0),
            pb.get(i).copied().unwrap_or(0),
        );
        match x.cmp(&y) {
            std::cmp::Ordering::Equal => continue,
            o => return o,
        }
    }
    std::cmp::Ordering::Equal
}

/// Official network install: fetch trust metadata (root-signed) ->
/// fetch release manifest -> verify signature+freshness+sequence ->
/// download artifact within the manifest's declared size -> verify
/// SHA-256 -> synthesize a local SDK package -> transactional install
/// -> persist anti-rollback state.
pub fn install_from_url(
    base: &str,
    root: &Path,
    ring: &crate::trust::Keyring,
    now_unix: i64,
) -> Result<InstallReport, String> {
    let base = base.trim_end_matches('/');
    validate_download_url(base)?;
    let meta_bytes = download_limited(&format!("{}/trust-metadata.txt", base), 1_048_576)?;
    let meta_text = String::from_utf8(meta_bytes)
        .map_err(|_| "trust metadata is not valid UTF-8".to_string())?;
    let policy = crate::trust::verify_trust_metadata(&meta_text, ring, now_unix)?;
    let mut effective = crate::trust::Keyring::new(ring.keys.clone());
    effective.delegated = policy.keys.clone();
    let stored = load_trust_state(root)?;
    if policy.metadata_version < stored.metadata_version {
        return Err(format!(
            "trust metadata rollback rejected (version {} < stored {})",
            policy.metadata_version, stored.metadata_version
        ));
    }
    let env_min: u64 = std::env::var("QUAND_MIN_SEQUENCE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let min_seq = crate::trust::effective_min_sequence(
        policy.min_release_sequence,
        stored.highest_sequence,
        env_min,
    );
    let manifest_bytes = download_limited(&format!("{}/release-manifest.txt", base), 1_048_576)?;
    let manifest_text = String::from_utf8(manifest_bytes)
        .map_err(|_| "release manifest is not valid UTF-8".to_string())?;
    let parsed = crate::trust::parse_manifest(&manifest_text)?;
    let host_platform = format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH);
    let manifest_platform = format!("{}-{}", parsed.platform, parsed.architecture);
    if manifest_platform != host_platform {
        return Err(format!(
            "artifact platform '{}' does not match host '{}'",
            manifest_platform, host_platform
        ));
    }
    if cmp_dotted_version(&parsed.minimum_bootstrap_version, crate::VERSION)
        == std::cmp::Ordering::Greater
    {
        return Err(format!(
            "release requires bootstrap >= {} (this binary is older)",
            parsed.minimum_bootstrap_version
        ));
    }
    if parsed.artifact_size > MAX_DOWNLOAD_BYTES {
        return Err(format!(
            "declared artifact_size {} exceeds download limit {}",
            parsed.artifact_size, MAX_DOWNLOAD_BYTES
        ));
    }
    let artifact_url = if parsed.artifact_url.contains("://") {
        parsed.artifact_url.clone()
    } else {
        format!("{}/{}", base, parsed.artifact_url.trim_start_matches('/'))
    };
    let artifact = download_limited(&artifact_url, parsed.artifact_size)?;
    let report = crate::trust::verify(&manifest_text, &artifact, &effective, now_unix, min_seq)?;

    // Synthesize a local SDK package around the verified artifact.
    // Exclusive GUID staging: never pre-delete a predicted path (F1).
    let stage_root = create_staging_dir(root, "urlstage")?;
    let result = if parsed.artifact_name.ends_with(".zip") {
        install_from_zip_bytes(&artifact, root)
    } else {
        (|| -> Result<InstallReport, String> {
            let bin_dir = stage_root.join("bin");
            std::fs::create_dir_all(&bin_dir).map_err(|e| e.to_string())?;
            let bin_name = if cfg!(windows) { "quand.exe" } else { "quand" };
            let bin_path = bin_dir.join(bin_name);
            std::fs::write(&bin_path, &artifact).map_err(|e| e.to_string())?;
            let bin_sha = sha256_file(&bin_path)?;
            let sdk_manifest = format!(
            "{{\"name\":\"quand-sdk\",\"cli_version\":\"{}\",\"compiler_version\":\"{}\",\"platform\":\"{}\",\"git_commit\":\"url\",\"bin\":{{\"path\":\"bin/{}\",\"sha256\":\"{}\"}}}}",
            report.release_version, "", host_platform, bin_name, bin_sha
        );
            std::fs::write(stage_root.join("sdk-manifest.json"), &sdk_manifest)
                .map_err(|e| e.to_string())?;
            let m_sha = sha256_file(&stage_root.join("sdk-manifest.json"))?;
            std::fs::write(
                stage_root.join("checksums.sha256"),
                format!(
                    "{}  bin/{}\n{}  sdk-manifest.json\n",
                    bin_sha, bin_name, m_sha
                ),
            )
            .map_err(|e| e.to_string())?;
            install_from(&stage_root, root)
        })()
    };
    remove_owned_dir(&stage_root);
    let installed = result?;
    // Persist anti-rollback state after successful activation.
    let mut st = load_trust_state(root).unwrap_or_default();
    st.highest_sequence = st.highest_sequence.max(report.release_sequence);
    st.metadata_version = st.metadata_version.max(policy.metadata_version);
    save_trust_state(root, &st)?;
    Ok(installed)
}

/// Install an SDK package from ZIP bytes (offline or downloaded).
/// Extraction is confined to a private staging dir with strict limits:
/// entry count, per-file and total uncompressed size, duplicate paths,
/// absolute/`..` paths, and symlink entries are all rejected.
pub fn install_from_zip_bytes(bytes: &[u8], root: &Path) -> Result<InstallReport, String> {
    let archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .map_err(|e| format!("invalid ZIP archive: {}", e))?;
    install_from_zip_archive(archive, root, MAX_ZIP_TOTAL)
}

/// Install an SDK package from a ZIP **file** (preferred CLI path, P1):
/// the archive is parsed from a seekable file handle and entries stream
/// to staging — the compressed archive is never loaded into memory.
/// No compressed-size cap is imposed here (legitimate packages are small,
/// and decompressed output is bounded by actual-byte accounting); the
/// caller-supplied path must already exist as a regular file.
pub fn install_from_zip_file(path: &Path, root: &Path) -> Result<InstallReport, String> {
    let file = std::fs::File::open(path)
        .map_err(|e| format!("cannot read ZIP '{}': {}", path.display(), e))?;
    let archive = zip::ZipArchive::new(file).map_err(|e| format!("invalid ZIP archive: {}", e))?;
    install_from_zip_archive(archive, root, MAX_ZIP_TOTAL)
}

pub(crate) const MAX_ZIP_TOTAL: u64 = 1024 * 1024 * 1024;

/// Bounded streaming extraction (F2): entry bytes are copied to staging
/// files under an explicit take-limit derived from BOTH the declared size
/// and the remaining aggregate budget counted in *actual* bytes written.
/// Archive headers are never trusted as the enforcement mechanism — the
/// reader is capped independently, oversize is detected on the first byte
/// past the budget, and a size mismatch between declared and actual is a
/// hard error. CRC validation by the ZIP reader still runs to EOF on the
/// success path.
#[cfg(test)]
fn install_from_zip_limited(
    bytes: &[u8],
    root: &Path,
    max_total: u64,
) -> Result<InstallReport, String> {
    let archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .map_err(|e| format!("invalid ZIP archive: {}", e))?;
    install_from_zip_archive(archive, root, max_total)
}

fn install_from_zip_archive<R: std::io::Read + std::io::Seek>(
    mut archive: zip::ZipArchive<R>,
    root: &Path,
    max_total: u64,
) -> Result<InstallReport, String> {
    const MAX_ENTRIES: usize = 10_000;
    if archive.len() > MAX_ENTRIES {
        return Err(format!(
            "ZIP archive has too many entries (maximum {})",
            MAX_ENTRIES
        ));
    }
    // Early reject on declared aggregate (cheap), actuals re-accounted below.
    {
        let mut declared_total: u64 = 0;
        for i in 0..archive.len() {
            let entry = archive
                .by_index(i)
                .map_err(|e| format!("corrupt ZIP entry: {}", e))?;
            let entry_name = entry
                .name()
                .map(|n| n.into_owned())
                .map_err(|e| format!("invalid ZIP entry name: {}", e))?;
            if entry_name.ends_with('/') {
                continue;
            }
            declared_total = declared_total
                .checked_add(entry.size())
                .ok_or_else(|| "ZIP uncompressed size overflow".to_string())?;
            if declared_total > max_total {
                return Err("ZIP uncompressed total exceeds limit".to_string());
            }
        }
    }
    let stage = create_staging_dir(root, "zipstage")?;
    let result = (|| -> Result<InstallReport, String> {
        let mut seen = std::collections::HashSet::new();
        let mut total_actual: u64 = 0;
        for i in 0..archive.len() {
            let entry = archive
                .by_index(i)
                .map_err(|e| format!("corrupt ZIP entry: {}", e))?;
            let name = entry
                .name()
                .map(|n| n.into_owned())
                .map_err(|e| format!("invalid ZIP entry name: {}", e))?;
            if let Some(mode) = entry.unix_mode() {
                if mode & 0o170000 == 0o120000 {
                    return Err(format!("ZIP entry '{}' is a symlink (rejected)", name));
                }
            }
            if name.ends_with('/') {
                continue;
            }
            let rel = validate_rel_path(&name)?;
            // Duplicate detection is case-insensitive on Windows (and
            // macOS default filesystems), where Bin/x and bin/x collide.
            let dup_key = if cfg!(any(windows, target_os = "macos")) {
                rel.to_string_lossy().to_lowercase()
            } else {
                rel.to_string_lossy().into_owned()
            };
            if !seen.insert(dup_key) {
                return Err(format!("duplicate ZIP entry '{}'", name));
            }
            let declared = entry.size();
            let remaining = max_total
                .checked_sub(total_actual)
                .ok_or_else(|| "ZIP uncompressed size overflow".to_string())?;
            let cap = declared.min(remaining);
            let dest = stage.join(&rel);
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut out = std::fs::File::create(&dest)
                .map_err(|e| format!("cannot extract '{}': {}", name, e))?;
            use std::io::Read;
            // Read at most cap+1 bytes: one byte past the permitted budget
            // proves oversize without unbounded allocation. saturating_add
            // keeps the cap+1 computation overflow-free.
            let mut limited = entry.take(cap.saturating_add(1));
            let written = std::io::copy(&mut limited, &mut out)
                .map_err(|e| format!("cannot read ZIP entry '{}': {}", name, e))?;
            if written > cap {
                return Err(format!(
                    "ZIP entry '{}' exceeds permitted uncompressed size",
                    name
                ));
            }
            if written != declared {
                return Err(format!(
                    "ZIP entry '{}' size mismatch (declared {}, actual {})",
                    name, declared, written
                ));
            }
            total_actual = total_actual
                .checked_add(written)
                .ok_or_else(|| "ZIP uncompressed size overflow".to_string())?;
            if total_actual > max_total {
                return Err("ZIP uncompressed total exceeds limit".to_string());
            }
        }
        install_from(&stage, root)
    })();
    remove_owned_dir(&stage);
    result
}

pub fn manifest_cli_version(text: &str) -> Option<String> {
    json_string(text, "cli_version")
}

/// A version component must be a plain directory name: this is the
/// path-traversal guard for every version-addressed operation.
pub fn validate_version(v: &str) -> Result<(), String> {
    if v.is_empty()
        || v == "."
        || v == ".."
        || !v
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
    {
        return Err(format!("invalid SDK version '{}'", v));
    }
    Ok(())
}

fn validate_rel_path(rel: &str) -> Result<PathBuf, String> {
    let p = Path::new(rel);
    if p.is_absolute() {
        return Err(format!("absolute path in package manifest: '{}'", rel));
    }
    for comp in p.components() {
        match comp {
            std::path::Component::Normal(_) => {}
            _ => return Err(format!("unsafe path in package manifest: '{}'", rel)),
        }
    }
    Ok(p.to_path_buf())
}

/// Persisted anti-rollback state (highest verified release sequence and
/// trust-metadata version). Corruption is a hard failure (safe failure):
/// official installs must not proceed on unreadable state.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct TrustState {
    pub highest_sequence: u64,
    pub metadata_version: u64,
}

pub fn load_trust_state(root: &Path) -> Result<TrustState, String> {
    let path = root.join("trust-state.txt");
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(TrustState::default()),
        Err(e) => return Err(format!("cannot read trust state: {}", e)),
    };
    let mut st = TrustState::default();
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else {
            return Err(format!("corrupt trust state line: '{}'", line.trim()));
        };
        let n: u64 = v
            .trim()
            .parse()
            .map_err(|_| format!("corrupt trust state value for '{}'", k.trim()))?;
        match k.trim() {
            "highest_sequence" => st.highest_sequence = n,
            "metadata_version" => st.metadata_version = n,
            other => return Err(format!("unknown trust state field '{}'", other)),
        }
    }
    Ok(st)
}

pub fn save_trust_state(root: &Path, st: &TrustState) -> Result<(), String> {
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let tmp = root.join(".trust-state.tmp");
    std::fs::write(
        &tmp,
        format!(
            "highest_sequence={}\nmetadata_version={}\n",
            st.highest_sequence, st.metadata_version
        ),
    )
    .map_err(|e| e.to_string())?;
    sync_file(&tmp)?;
    std::fs::rename(&tmp, root.join("trust-state.txt")).map_err(|e| e.to_string())?;
    sync_dir(root);
    Ok(())
}

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Cross-process installer lock: an atomically created lock file
/// (`create_new`) under the install root. The holder's token is
/// `pid=<pid> ts=<unix>`; the lock is released on drop only if the
/// token still matches (never delete another process's lock).
/// A lock older than 60s (by its own timestamp) or with corrupt
/// content is treated as stale and may be reclaimed — a crashed
/// installer therefore cannot deadlock later installs forever.
pub struct InstallerLock {
    path: PathBuf,
    token: String,
}

pub fn acquire_lock(root: &Path) -> Result<InstallerLock, String> {
    acquire_lock_timeout(root, 30)
}

fn acquire_lock_timeout(root: &Path, timeout_secs: u64) -> Result<InstallerLock, String> {
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let path = root.join("installer.lock");
    let token = format!("pid={} ts={}\n", std::process::id(), unix_now());
    let deadline = unix_now() + timeout_secs as i64;
    loop {
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut f) => {
                use std::io::Write;
                f.write_all(token.as_bytes())
                    .map_err(|e| format!("cannot write installer lock: {}", e))?;
                return Ok(InstallerLock { path, token });
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                if lock_is_stale(&path) {
                    let _ = std::fs::remove_file(&path);
                    continue;
                }
                if unix_now() >= deadline {
                    return Err(
                        "timed out waiting for installer lock (another installer may be running)"
                            .to_string(),
                    );
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            Err(e) => return Err(format!("cannot acquire installer lock: {}", e)),
        }
    }
}

fn lock_timestamp(content: &str) -> Option<i64> {
    content
        .split_whitespace()
        .find_map(|w| w.strip_prefix("ts="))
        .and_then(|v| v.trim().parse().ok())
}

/// Test-only crash injection: exits the process when both
/// QUAND_ALLOW_CRASH_INJECTION=1 and QUAND_INSTALLER_CRASH_POINT=<name>
/// are set. Never enabled by default; used by crash-recovery tests to
/// simulate process death mid-transaction.
#[cfg(debug_assertions)]
fn crash_point_impl(name: &str) {
    if std::env::var("QUAND_ALLOW_CRASH_INJECTION").ok().as_deref() == Some("1")
        && std::env::var("QUAND_INSTALLER_CRASH_POINT").ok().as_deref() == Some(name)
    {
        std::process::exit(97);
    }
}

/// Crash-injection hook. Compiled in ONLY for debug builds (integration
/// tests); release binaries contain a no-op stub, so production
/// artifacts cannot be crashed via environment variables.
#[cfg(debug_assertions)]
fn crash_point(name: &str) {
    crash_point_impl(name)
}

#[cfg(not(debug_assertions))]
fn crash_point(_name: &str) {}

fn lock_is_stale(path: &Path) -> bool {
    match std::fs::read_to_string(path) {
        Ok(content) => match lock_timestamp(&content) {
            Some(ts) => unix_now() - ts > 60,
            None => true, // corrupt content: reclaimable
        },
        Err(_) => true,
    }
}

impl InstallerLock {
    /// Fencing check: verify this process still owns the lock before any
    /// irreversible state transition (activation, trust-state update).
    /// If another process reclaimed a stale lock, our token no longer
    /// matches the file and the old owner must abort, not activate.
    pub fn assert_held(&self) -> Result<(), String> {
        match std::fs::read_to_string(&self.path) {
            Ok(content) if content.trim() == self.token.trim() => Ok(()),
            _ => Err(
                "installer lock lost (fencing): another process reclaimed the lock; aborting activation"
                    .to_string(),
            ),
        }
    }
}

/// Remove orphaned staging directories left by crashed installers.
/// Caller must hold the installer lock.
pub fn cleanup_stale_staging(root: &Path) {
    if let Ok(rd) = std::fs::read_dir(root) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            // Only real directories (DirEntry::file_type does not follow
            // links): symlinks/reparse points are left untouched (F1).
            let is_real_dir = e
                .file_type()
                .map(|t| t.is_dir() && !t.is_symlink())
                .unwrap_or(false);
            if name.starts_with(".staging-") && is_real_dir {
                remove_owned_dir(&e.path());
            }
        }
    }
}

impl Drop for InstallerLock {
    fn drop(&mut self) {
        if let Ok(content) = std::fs::read_to_string(&self.path) {
            if content.trim() == self.token.trim() {
                let _ = std::fs::remove_file(&self.path);
            }
        }
    }
}

pub fn lock_status(root: &Path) -> String {
    let path = root.join("installer.lock");
    match std::fs::read_to_string(&path) {
        Ok(content) => {
            let pid = content
                .lines()
                .find_map(|l| l.trim().strip_prefix("pid="))
                .unwrap_or("?");
            if lock_is_stale(&path) {
                format!("stale lock present (pid {}, reclaimable)", pid)
            } else {
                format!("held by pid {}", pid)
            }
        }
        Err(_) => "not held".to_string(),
    }
}

pub fn verify_checksums(src: &Path) -> Result<(), String> {
    let text = std::fs::read_to_string(src.join("checksums.sha256")).map_err(|_| {
        "SDK package has no checksums.sha256 (refusing to install unverified package)".to_string()
    })?;
    // Tolerate a UTF-8 BOM (PowerShell 5.1 Set-Content -Encoding UTF8 emits one).
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(2, "  ");
        if parts.clone().count() < 2 {
            // tolerate single-space separation
            let mut it = line.splitn(2, ' ');
            let expected = it.next().unwrap_or("");
            let rel = it.next().unwrap_or("").trim();
            verify_one(src, expected, rel)?;
            continue;
        }
        let expected = parts.next().unwrap_or("");
        let rel = parts.next().unwrap_or("").trim();
        verify_one(src, expected, rel)?;
    }
    Ok(())
}

fn verify_one(src: &Path, expected: &str, rel: &str) -> Result<(), String> {
    let rel_path = validate_rel_path(rel)?;
    let actual = sha256_file(&src.join(&rel_path))?;
    if actual != expected.to_lowercase() {
        return Err(format!(
            "checksum mismatch for '{}' (expected {}, got {})",
            rel, expected, actual
        ));
    }
    Ok(())
}

/// Flush+fsync a just-written file (durability before verification).
fn sync_file(path: &Path) -> Result<(), String> {
    let f = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map_err(|e| format!("cannot open '{}' for sync: {}", path.display(), e))?;
    f.sync_all()
        .map_err(|e| format!("cannot sync '{}': {}", path.display(), e))
}

/// Best-effort directory sync (POSIX). Windows does not support syncing
/// directory handles; the rename itself is still atomic there. Failures
/// are ignored by design here — callers must not claim power-loss
/// durability beyond documented platform guarantees.
fn sync_dir(dir: &Path) {
    #[cfg(not(windows))]
    {
        if let Ok(f) = std::fs::File::open(dir) {
            let _ = f.sync_all();
        }
    }
    #[cfg(windows)]
    {
        let _ = dir;
    }
}

fn copy_tree(src: &Path, dst: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dst)
        .map_err(|e| format!("cannot create '{}': {}", dst.display(), e))?;
    for entry in
        std::fs::read_dir(src).map_err(|e| format!("cannot read '{}': {}", src.display(), e))?
    {
        let entry = entry.map_err(|e| e.to_string())?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        let ft = entry.file_type().map_err(|e| e.to_string())?;
        if ft.is_dir() {
            copy_tree(&from, &to)?;
        } else if ft.is_file() {
            std::fs::copy(&from, &to)
                .map_err(|e| format!("cannot copy '{}': {}", from.display(), e))?;
            sync_file(&to)?;
            crash_point("during-copy");
        } else {
            return Err(format!(
                "unsupported special file in SDK package: '{}'",
                from.display()
            ));
        }
    }
    Ok(())
}

fn write_active(root: &Path, version: &str) -> Result<(), String> {
    std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
    let tmp = root.join(".active.tmp");
    std::fs::write(&tmp, format!("{}\n", version)).map_err(|e| e.to_string())?;
    sync_file(&tmp)?;
    crash_point("active-tmp-written");
    std::fs::rename(&tmp, root.join("active.txt")).map_err(|e| e.to_string())?;
    crash_point("after-active-rename");
    sync_dir(root);
    Ok(())
}

#[derive(Debug)]
pub struct InstallReport {
    pub version: String,
    pub dir: PathBuf,
}

/// Transactionally install an SDK package directory:
/// verify manifest + checksums -> stage -> validate contents ->
/// move into `versions/<version>` -> activate. On any failure the
/// staging directory is removed and the previous active version
/// is left untouched (rollback by construction).
pub fn install_from(src: &Path, root: &Path) -> Result<InstallReport, String> {
    let lock = acquire_lock(root)?;
    crash_point("after-lock-acquire");
    cleanup_stale_staging(root);
    let manifest_text = std::fs::read_to_string(src.join("sdk-manifest.json")).map_err(|_| {
        format!(
            "'{}' is not an SDK package (sdk-manifest.json missing)",
            src.display()
        )
    })?;
    let version = manifest_cli_version(&manifest_text)
        .ok_or_else(|| "sdk-manifest.json has no cli_version".to_string())?;
    validate_version(&version)?;
    let bin_rel = validate_rel_path(
        &json_string(&manifest_text, "path").unwrap_or_else(|| "bin/quand.exe".to_string()),
    )?;
    verify_checksums(src)?;
    if let Some(expected) = json_string(&manifest_text, "sha256") {
        let actual = sha256_file(&src.join(&bin_rel))?;
        if actual != expected.to_lowercase() {
            return Err(format!(
                "binary checksum mismatch (manifest {}, actual {})",
                expected, actual
            ));
        }
    }
    let versions_dir = root.join("versions");
    let dest = versions_dir.join(&version);
    if dest.exists() {
        return Err(format!("SDK version {} is already installed", version));
    }
    std::fs::create_dir_all(&versions_dir).map_err(|e| e.to_string())?;
    // Exclusive GUID staging (F1): never pre-delete a predicted path.
    let staging = create_staging_dir(root, &format!("staging-{version}"))?;
    let staged = (|| -> Result<(), String> {
        copy_tree(src, &staging)?;
        if !staging.join(&bin_rel).is_file() {
            return Err("SDK package is missing its binary after staging".to_string());
        }
        // TOCTOU mitigation: re-verify the staged copies (what will
        // actually be activated), not just the source, before rename.
        verify_checksums(&staging).map_err(|e| {
            format!(
                "staged contents failed re-verification (possible modification during install): {}",
                e
            )
        })?;
        crash_point("after-staging-verify");
        lock.assert_held()?;
        std::fs::rename(&staging, &dest)
            .map_err(|e| format!("cannot activate staged SDK: {}", e))?;
        if let Some(parent) = dest.parent() {
            sync_dir(parent);
        }
        // Final TOCTOU defense: re-verify the activated directory itself.
        verify_checksums(&dest)
            .map_err(|e| format!("activated contents failed final verification: {}", e))?;
        crash_point("after-rename");
        Ok(())
    })();
    if let Err(e) = staged {
        remove_owned_dir(&staging);
        remove_owned_dir(&dest);
        return Err(e);
    }
    crash_point("before-activate");
    lock.assert_held()?;
    write_active(root, &version)?;
    crash_point("after-active-write");
    Ok(InstallReport { version, dir: dest })
}

pub fn list_versions(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(root.join("versions")) {
        for e in rd.flatten() {
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                out.push(e.file_name().to_string_lossy().into_owned());
            }
        }
    }
    out.sort();
    out
}

pub fn active_version(root: &Path) -> Option<String> {
    let s = std::fs::read_to_string(root.join("active.txt")).ok()?;
    let v = s.trim().to_string();
    if v.is_empty() {
        None
    } else {
        Some(v)
    }
}

pub fn use_version(root: &Path, version: &str) -> Result<(), String> {
    let _lock = acquire_lock(root)?;
    validate_version(version)?;
    if !root.join("versions").join(version).is_dir() {
        return Err(format!("SDK version {} is not installed", version));
    }
    write_active(root, version)
}

#[derive(Debug)]
pub struct RollbackReport {
    pub from: String,
    pub to: String,
}

/// A version directory is an eligible rollback target only when it is a
/// complete, checksum-valid installation: manifest parses and matches the
/// directory name, the declared binary exists, and `verify_checksums`
/// passes. Incomplete/corrupt directories are never selected.
fn is_complete_installation(dir: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(dir.join("sdk-manifest.json")) else {
        return false;
    };
    let Some(cli_version) = manifest_cli_version(&text) else {
        return false;
    };
    let dir_name = dir.file_name().unwrap_or_default().to_string_lossy();
    if cli_version != dir_name {
        return false;
    }
    let bin_rel = match validate_rel_path(
        &json_string(&text, "path").unwrap_or_else(|| "bin/quand.exe".to_string()),
    ) {
        Ok(p) => p,
        Err(_) => return false,
    };
    if !dir.join(&bin_rel).is_file() {
        return false;
    }
    verify_checksums(dir).is_ok()
}

/// Most recently installed eligible version other than `active`, by version
/// directory modification time (install completion time), with version name
/// as deterministic tie-break. No install history is fabricated: directory
/// mtime is the only recency signal the architecture records.
fn previous_eligible_version(root: &Path, active: &str) -> Option<String> {
    let versions_dir = root.join("versions");
    let mut best: Option<(std::time::SystemTime, String)> = None;
    for v in list_versions(root) {
        if v == active || validate_version(&v).is_err() {
            continue;
        }
        let dir = versions_dir.join(&v);
        if is_symlink_or_reparse(&dir) || !is_complete_installation(&dir) {
            continue;
        }
        let mtime = std::fs::metadata(&dir)
            .and_then(|m| m.modified())
            .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
        let candidate = (mtime, v);
        if best.as_ref().map(|b| candidate > *b).unwrap_or(true) {
            best = Some(candidate);
        }
    }
    best.map(|(_, v)| v)
}

/// Switch the active SDK to the most recently installed eligible previous
/// version, reusing the existing locked, transactional activation path
/// (`use_version`). Local and offline: no downloads, no credentials, no
/// deletion of any version. On any failure the active version is unchanged.
pub fn rollback(root: &Path) -> Result<RollbackReport, String> {
    let from = active_version(root).ok_or_else(|| {
        "no active SDK version installed; install one first (quand install --from <sdk-dir>)"
            .to_string()
    })?;
    let to = previous_eligible_version(root, &from).ok_or_else(|| {
        format!(
            "no previous installed version to roll back to (active: {from}); \
             install an earlier SDK with quand install --from <sdk-dir>"
        )
    })?;
    use_version(root, &to)?;
    match active_version(root) {
        Some(v) if v == to => Ok(RollbackReport { from, to }),
        other => Err(format!(
            "rollback verification failed: active version is {other:?}, expected {to}"
        )),
    }
}

/// Remove exactly `versions/<version>` under the install root.
/// Refuses traversal-y names; never touches anything outside the root,
/// other versions, or unrelated user files.
pub fn uninstall(root: &Path, version: &str) -> Result<(), String> {
    let _lock = acquire_lock(root)?;
    validate_version(version)?;
    let target = root.join("versions").join(version);
    if !target.is_dir() {
        return Err(format!("SDK version {} is not installed", version));
    }
    std::fs::remove_dir_all(&target)
        .map_err(|e| format!("cannot remove '{}': {}", target.display(), e))?;
    if active_version(root).as_deref() == Some(version) {
        let _ = std::fs::remove_file(root.join("active.txt"));
    }
    Ok(())
}

pub struct DoctorCheck {
    pub name: &'static str,
    pub ok: bool,
    pub detail: String,
}

pub fn doctor(root: &Path) -> Vec<DoctorCheck> {
    let mut checks = Vec::new();
    let root_ok = root.is_dir();
    checks.push(DoctorCheck {
        name: "install root",
        ok: root_ok,
        detail: format!(
            "{} ({})",
            root.display(),
            if root_ok { "exists" } else { "missing" }
        ),
    });
    let active = active_version(root);
    let active_dir = active.as_ref().map(|v| root.join("versions").join(v));
    checks.push(DoctorCheck {
        name: "active version",
        ok: active_dir.as_ref().map(|d| d.is_dir()).unwrap_or(false),
        detail: match (&active, &active_dir) {
            (Some(v), Some(d)) if d.is_dir() => format!("{} active", v),
            (Some(v), _) => format!("{} recorded but directory missing", v),
            _ => "none selected".to_string(),
        },
    });
    if let (Some(v), Some(dir)) = (&active, &active_dir) {
        let manifest_path = dir.join("sdk-manifest.json");
        let manifest = std::fs::read_to_string(&manifest_path).ok();
        checks.push(DoctorCheck {
            name: "manifest integrity",
            ok: manifest
                .as_deref()
                .and_then(manifest_cli_version)
                .as_deref()
                == Some(v.as_str()),
            detail: match &manifest {
                Some(m) => format!(
                    "cli_version={}",
                    manifest_cli_version(m).unwrap_or_else(|| "?".to_string())
                ),
                None => "sdk-manifest.json missing".to_string(),
            },
        });
        let bin_ok = manifest
            .as_deref()
            .and_then(|m| json_string(m, "path"))
            .and_then(|rel| validate_rel_path(&rel).ok())
            .and_then(|rel| {
                let p = dir.join(&rel);
                if p.is_file() {
                    sha256_file(&p).ok()
                } else {
                    None
                }
            })
            .zip(manifest.as_deref().and_then(|m| json_string(m, "sha256")))
            .map(|(actual, expected)| actual == expected.to_lowercase())
            .unwrap_or(false);
        checks.push(DoctorCheck {
            name: "binary integrity (sha256)",
            ok: bin_ok,
            detail: if bin_ok {
                "matches manifest".to_string()
            } else {
                "missing or mismatched".to_string()
            },
        });
        let bin_dir = dir.join("bin");
        let sep = if cfg!(windows) { ';' } else { ':' };
        let path_env = std::env::var("PATH").unwrap_or_default();
        let bin_str = bin_dir.to_string_lossy().into_owned();
        let in_path = path_env.split(sep).any(|p| {
            let a = p.trim().trim_end_matches(['\\', '/']);
            let b = bin_str.trim_end_matches(['\\', '/']);
            if cfg!(windows) {
                a.eq_ignore_ascii_case(b)
            } else {
                a == b
            }
        });
        checks.push(DoctorCheck {
            name: "PATH contains active bin",
            ok: in_path,
            detail: if in_path {
                "yes".to_string()
            } else {
                format!("add '{}' to PATH", bin_dir.display())
            },
        });
    }
    let lock_detail = lock_status(root);
    checks.push(DoctorCheck {
        name: "installer lock",
        ok: true,
        detail: lock_detail,
    });
    match load_trust_state(root) {
        Ok(st) => checks.push(DoctorCheck {
            name: "anti-rollback state",
            ok: true,
            detail: format!(
                "highest_sequence={} metadata_version={}",
                st.highest_sequence, st.metadata_version
            ),
        }),
        Err(e) => checks.push(DoctorCheck {
            name: "anti-rollback state",
            ok: false,
            detail: e,
        }),
    }
    let ring = crate::trust::effective_keyring();
    let dev_file = std::env::var("QUAND_TRUST_ROOT_FILE").is_ok();
    checks.push(DoctorCheck {
        name: "trust root",
        ok: ring.configured(),
        detail: if ring.configured() {
            format!(
                "CONFIGURED: {} key(s), {} revoked{} (embedded production roots: {})",
                ring.keys.len(),
                ring.revoked_count(),
                if dev_file {
                    " + developer trust file"
                } else {
                    ""
                },
                crate::trust::PRODUCTION_ROOT_KEYS.len()
            )
        } else {
            "NOT CONFIGURED: no production root provisioned; official signed installs blocked"
                .to_string()
        },
    });
    checks.push(DoctorCheck {
        name: "platform",
        ok: true,
        detail: format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH),
    });
    checks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmpdir(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("quand-installer-{}-{}", std::process::id(), tag));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn make_fake_sdk(dir: &Path, version: &str, tamper_after: bool) -> PathBuf {
        let sdk = dir.join(format!("sdk-{}", version));
        std::fs::create_dir_all(sdk.join("bin")).unwrap();
        let bin = sdk.join("bin").join("quand.exe");
        std::fs::write(&bin, b"fake-quand-binary").unwrap();
        let hash = sha256_file(&bin).unwrap();
        let manifest = format!(
            "{{\"name\":\"quand-sdk\",\"cli_version\":\"{}\",\"compiler_version\":\"qc-test\",\"platform\":\"test\",\"bin\":{{\"path\":\"bin/quand.exe\",\"sha256\":\"{}\"}}}}",
            version, hash
        );
        std::fs::write(sdk.join("sdk-manifest.json"), &manifest).unwrap();
        let mut lines = format!("{}  bin/quand.exe\n", hash);
        let mhash = sha256_file(&sdk.join("sdk-manifest.json")).unwrap();
        lines.push_str(&format!("{}  sdk-manifest.json\n", mhash));
        std::fs::write(sdk.join("checksums.sha256"), &lines).unwrap();
        if tamper_after {
            std::fs::write(&bin, b"tampered").unwrap();
        }
        sdk
    }

    #[test]
    fn install_list_use_uninstall_flow() {
        let base = tmpdir("flow");
        let root = base.join("root");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("keep.txt"), "user file").unwrap();

        let sdk1 = make_fake_sdk(&base, "0.2.0", false);
        let report = install_from(&sdk1, &root).unwrap();
        assert_eq!(report.version, "0.2.0");
        assert_eq!(list_versions(&root), vec!["0.2.0".to_string()]);
        assert_eq!(active_version(&root).as_deref(), Some("0.2.0"));

        let sdk2 = make_fake_sdk(&base, "0.3.0", false);
        install_from(&sdk2, &root).unwrap();
        use_version(&root, "0.2.0").unwrap();
        assert_eq!(active_version(&root).as_deref(), Some("0.2.0"));

        uninstall(&root, "0.2.0").unwrap();
        assert_eq!(list_versions(&root), vec!["0.3.0".to_string()]);
        assert!(
            root.join("keep.txt").exists(),
            "unrelated user file removed!"
        );
        assert_eq!(active_version(&root), None);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn checksum_tamper_rejected_with_rollback() {
        let base = tmpdir("tamper");
        let root = base.join("root");
        let sdk = make_fake_sdk(&base, "9.9.9", true);
        let err = install_from(&sdk, &root).unwrap_err();
        assert!(err.contains("checksum"), "{}", err);
        assert!(list_versions(&root).is_empty(), "partial install leaked");
        assert_eq!(active_version(&root), None);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn traversal_version_rejected() {
        let base = tmpdir("trav");
        let root = base.join("root");
        assert!(uninstall(&root, "../evil").is_err());
        assert!(use_version(&root, "..\\evil").is_err());
        assert!(validate_version("0.2.0").is_ok());
        assert!(validate_version("").is_err());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn doctor_reports_missing_then_ok() {
        let base = tmpdir("doctor");
        let root = base.join("root");
        let checks = doctor(&root);
        assert!(!checks[0].ok, "missing root must fail doctor");
        let sdk = make_fake_sdk(&base, "1.0.0", false);
        install_from(&sdk, &root).unwrap();
        let checks = doctor(&root);
        let by_name = |n: &str| checks.iter().find(|c| c.name == n).unwrap();
        assert!(by_name("active version").ok);
        assert!(by_name("manifest integrity").ok);
        assert!(by_name("binary integrity (sha256)").ok);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn verify_checksums_tolerates_utf8_bom() {
        // PowerShell 5.1 `Set-Content -Encoding UTF8` prepends a BOM;
        // the packaged checksums.sha256 must still verify.
        let base = tmpdir("bom");
        let sdk = make_fake_sdk(&base, "2.0.0", false);
        let p = sdk.join("checksums.sha256");
        let text = std::fs::read_to_string(&p).unwrap();
        std::fs::write(&p, format!("\u{feff}{}", text)).unwrap();
        assert!(verify_checksums(&sdk).is_ok());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn installer_lock_blocks_and_releases() {
        let base = tmpdir("lock");
        let root = base.join("root");
        let lock = acquire_lock(&root).unwrap();
        // second acquisition (even same process) times out quickly
        assert!(acquire_lock_timeout(&root, 1).is_err());
        assert!(lock_status(&root).contains("held by pid"));
        drop(lock);
        assert_eq!(lock_status(&root), "not held");
        assert!(acquire_lock(&root).is_ok());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn stale_and_corrupt_locks_are_reclaimed() {
        let base = tmpdir("stalelock");
        let root = base.join("root");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("installer.lock"), "pid=999999 ts=0\n").unwrap();
        assert!(lock_status(&root).contains("stale"));
        let lock = acquire_lock_timeout(&root, 2).unwrap();
        drop(lock);
        std::fs::write(root.join("installer.lock"), "garbage").unwrap();
        assert!(acquire_lock_timeout(&root, 2).is_ok());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn trust_state_roundtrip_and_corruption_fails_safe() {
        let base = tmpdir("state");
        let root = base.join("root");
        let st = TrustState {
            highest_sequence: 42,
            metadata_version: 3,
        };
        save_trust_state(&root, &st).unwrap();
        assert_eq!(load_trust_state(&root).unwrap(), st);
        std::fs::write(root.join("trust-state.txt"), "nonsense").unwrap();
        assert!(
            load_trust_state(&root).is_err(),
            "corrupt state must fail safe"
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn lock_fencing_detects_reclaim() {
        let base = tmpdir("fence");
        let root = base.join("root");
        let lock = acquire_lock(&root).unwrap();
        assert!(lock.assert_held().is_ok());
        std::fs::write(root.join("installer.lock"), "pid=424242 ts=9999999999\n").unwrap();
        assert!(lock.assert_held().is_err());
        drop(lock); // must NOT delete the other process's lock
        assert!(root.join("installer.lock").exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn stale_staging_cleanup_and_symlink_rejection() {
        let base = tmpdir("stageclean");
        let root = base.join("root");
        std::fs::create_dir_all(root.join(".staging-111-0.1.0")).unwrap();
        std::fs::write(root.join(".staging-111-0.1.0/junk"), "x").unwrap();
        cleanup_stale_staging(&root);
        assert!(!root.join(".staging-111-0.1.0").exists());

        let sdk = make_fake_sdk(&base, "5.0.0", false);
        let link = sdk.join("bin").join("link.exe");
        #[cfg(windows)]
        let link_ok = std::os::windows::fs::symlink_file(sdk.join("bin/quand.exe"), &link).is_ok();
        #[cfg(not(windows))]
        let link_ok = std::os::unix::fs::symlink(&sdk.join("bin/quand.exe"), &link).is_ok();
        if link_ok {
            let err = install_from(&sdk, &root).unwrap_err();
            assert!(err.contains("special file"), "{}", err);
            assert!(list_versions(&root).is_empty());
        }
        let _ = std::fs::remove_dir_all(&base);
    }

    fn make_zip_bytes(files: &[(&str, &[u8])]) -> Vec<u8> {
        use std::io::Write;
        let mut zw = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, data) in files {
            zw.start_file(*name, opts).unwrap();
            zw.write_all(data).unwrap();
        }
        zw.finish().unwrap().into_inner()
    }

    fn sha_hex(data: &[u8]) -> String {
        let mut h = Sha256::new();
        h.update(data);
        format!("{:x}", h.finalize())
    }

    fn valid_sdk_zip() -> Vec<u8> {
        let bin = b"fake-quand-binary".to_vec();
        let manifest = format!(
            "{{\"name\":\"quand-sdk\",\"cli_version\":\"9.9.9\",\"bin\":{{\"path\":\"bin/quand.exe\",\"sha256\":\"{}\"}}}}",
            sha_hex(&bin)
        );
        let sums = format!(
            "{}  bin/quand.exe\n{}  sdk-manifest.json\n{}  empty.txt\n",
            sha_hex(&bin),
            sha_hex(manifest.as_bytes()),
            sha_hex(b"")
        );
        make_zip_bytes(&[
            ("bin/quand.exe", &bin),
            ("sdk-manifest.json", manifest.as_bytes()),
            ("checksums.sha256", sums.as_bytes()),
            ("empty.txt", b""),
        ])
    }

    fn stage_leftovers(root: &Path) -> Vec<String> {
        let mut v = Vec::new();
        if let Ok(rd) = std::fs::read_dir(root) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                if n.starts_with(".zipstage-") || n.starts_with(".staging-") {
                    v.push(n);
                }
            }
        }
        v
    }

    #[test]
    fn zip_streaming_valid_zip_with_zero_byte_entry_installs_and_cleans_up() {
        let base = tmpdir("zipvalid");
        let root = base.join("root");
        std::fs::create_dir_all(&root).unwrap();
        let rep = install_from_zip_limited(&valid_sdk_zip(), &root, 1 << 20).unwrap();
        assert_eq!(rep.version, "9.9.9");
        assert!(
            stage_leftovers(&root).is_empty(),
            "stage dir leaked: {:?}",
            stage_leftovers(&root)
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn zip_file_valid_installs_and_cleans_up() {
        let base = tmpdir("zipfilevalid");
        let root = base.join("root");
        std::fs::create_dir_all(&root).unwrap();
        let zip_path = base.join("sdk.zip");
        std::fs::write(&zip_path, valid_sdk_zip()).unwrap();
        let rep = install_from_zip_file(&zip_path, &root).unwrap();
        assert_eq!(rep.version, "9.9.9");
        assert!(stage_leftovers(&root).is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn zip_file_lying_header_and_truncated_rejected_and_cleaned() {
        let base = tmpdir("zipfilebad");
        let root = base.join("root");
        std::fs::create_dir_all(&root).unwrap();
        // Lying header: declared 10, actual 100_000.
        let mut bytes = make_zip_bytes(&[("bin/quand.exe", &vec![0u8; 100_000])]);
        let pos = bytes
            .windows(4)
            .position(|w| w == b"PK\x01\x02")
            .expect("central directory present");
        bytes[pos + 24..pos + 28].copy_from_slice(&10u32.to_le_bytes());
        let lying = base.join("lying.zip");
        std::fs::write(&lying, &bytes).unwrap();
        let err = install_from_zip_file(&lying, &root).unwrap_err();
        assert!(
            err.contains("larger") || err.contains("size mismatch") || err.contains("exceeds"),
            "unexpected error: {err}"
        );
        assert!(
            stage_leftovers(&root).is_empty(),
            "stage leaked after lying header"
        );
        // Truncated archive.
        let trunc = base.join("trunc.zip");
        let valid = valid_sdk_zip();
        std::fs::write(&trunc, &valid[..valid.len() / 2]).unwrap();
        let err = install_from_zip_file(&trunc, &root).unwrap_err();
        assert!(!err.is_empty());
        assert!(
            stage_leftovers(&root).is_empty(),
            "stage leaked after truncation"
        );
        assert!(list_versions(&root).is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn zip_file_large_entry_streams_without_full_buffering() {
        // 5 MiB of zeros compresses to a few KiB; extraction streams it to
        // disk (bounded copy buffer) and installs it as an extra payload file.
        let base = tmpdir("zipfilestream");
        let root = base.join("root");
        std::fs::create_dir_all(&root).unwrap();
        let bin = b"fake-quand-binary".to_vec();
        let manifest = format!(
            "{{\"name\":\"quand-sdk\",\"cli_version\":\"9.9.9\",\"bin\":{{\"path\":\"bin/quand.exe\",\"sha256\":\"{}\"}}}}",
            sha_hex(&bin)
        );
        let big = vec![0u8; 5 * 1024 * 1024];
        let sums = format!(
            "{}  bin/quand.exe\n{}  sdk-manifest.json\n{}  big.bin\n",
            sha_hex(&bin),
            sha_hex(manifest.as_bytes()),
            sha_hex(&big)
        );
        let bytes = make_zip_bytes(&[
            ("bin/quand.exe", &bin),
            ("sdk-manifest.json", manifest.as_bytes()),
            ("checksums.sha256", sums.as_bytes()),
            ("big.bin", &big),
        ]);
        let zip_path = base.join("big.zip");
        std::fs::write(&zip_path, &bytes).unwrap();
        assert!(
            bytes.len() < 64 * 1024,
            "fixture should stay compressed-small"
        );
        let rep = install_from_zip_file(&zip_path, &root).unwrap();
        let installed_big = rep.dir.join("big.bin");
        assert_eq!(
            std::fs::metadata(&installed_big).unwrap().len(),
            big.len() as u64
        );
        assert!(stage_leftovers(&root).is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn zip_lying_header_rejected_and_cleaned() {
        let base = tmpdir("ziplying");
        let root = base.join("root");
        std::fs::create_dir_all(&root).unwrap();
        let mut bytes = make_zip_bytes(&[("bin/quand.exe", &vec![0u8; 100_000])]);
        // Patch central-directory uncompressed size to 10 (lying header).
        let pos = bytes
            .windows(4)
            .position(|w| w == b"PK\x01\x02")
            .expect("central directory present");
        bytes[pos + 24..pos + 28].copy_from_slice(&10u32.to_le_bytes());
        let err = install_from_zip_limited(&bytes, &root, 1 << 20).unwrap_err();
        assert!(
            err.contains("larger") || err.contains("size mismatch") || err.contains("exceeds"),
            "unexpected error: {err}"
        );
        assert!(
            stage_leftovers(&root).is_empty(),
            "stage dir leaked after lying-header rejection"
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn zip_aggregate_and_entry_limits_enforced_with_small_limit() {
        let base = tmpdir("ziplimit");
        let root = base.join("root");
        std::fs::create_dir_all(&root).unwrap();
        // Two 800-byte entries exceed a 1024-byte aggregate budget.
        let big = vec![b'x'; 800];
        let bytes = make_zip_bytes(&[("a.bin", &big), ("b.bin", &big)]);
        let err = install_from_zip_limited(&bytes, &root, 1024).unwrap_err();
        assert!(err.contains("exceeds"), "unexpected error: {err}");
        assert!(stage_leftovers(&root).is_empty());
        // Single oversize entry vs tiny budget.
        let bytes2 = make_zip_bytes(&[("a.bin", &vec![b'y'; 5000])]);
        let err2 = install_from_zip_limited(&bytes2, &root, 1024).unwrap_err();
        assert!(err2.contains("exceeds"), "unexpected error: {err2}");
        assert!(stage_leftovers(&root).is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn staging_dirs_are_unique_and_exclusive() {
        let base = tmpdir("stageuniq");
        let root = base.join("root");
        std::fs::create_dir_all(&root).unwrap();
        let a = create_staging_dir(&root, "zipstage").unwrap();
        let b = create_staging_dir(&root, "zipstage").unwrap();
        assert_ne!(a, b);
        assert!(a.is_dir() && b.is_dir());
        remove_owned_dir(&a);
        assert!(
            !a.exists() && b.exists(),
            "cleanup must only remove its own dir"
        );
        remove_owned_dir(&b);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn staging_token_is_128bit_hex_and_varies() {
        let a = staging_token().unwrap();
        let b = staging_token().unwrap();
        assert_eq!(a.len(), 32, "token must encode 16 bytes as 32 hex chars");
        assert!(a
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
        assert_ne!(a, b, "successive tokens must differ (fresh OS randomness)");
    }

    #[test]
    fn staging_token_encoding_from_fixed_bytes() {
        let tok = staging_token_from(|buf| {
            buf.copy_from_slice(&[0xabu8; 16]);
            Ok(())
        })
        .unwrap();
        assert_eq!(tok, "ab".repeat(16));
    }

    #[test]
    fn staging_token_fails_closed_when_rng_fails() {
        let err = staging_token_from(|_| Err("simulated rng failure".to_string())).unwrap_err();
        assert!(err.contains("fail-closed"), "unexpected error: {err}");
        assert!(err.contains("simulated rng failure"), "cause lost: {err}");
    }

    #[test]
    fn staging_tokens_unique_under_concurrency() {
        let handles: Vec<_> = (0..8)
            .map(|_| {
                std::thread::spawn(|| {
                    (0..16)
                        .map(|_| staging_token().unwrap())
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        let mut all = std::collections::HashSet::new();
        for h in handles {
            for tok in h.join().unwrap() {
                assert!(all.insert(tok), "duplicate token under concurrency");
            }
        }
        assert_eq!(all.len(), 128);
    }

    #[cfg(windows)]
    #[test]
    fn staging_cleanup_refuses_junction_and_stale_cleanup_ignores_it() {
        let base = tmpdir("stagejunction");
        let victim = base.join("victim");
        std::fs::create_dir_all(&victim).unwrap();
        std::fs::write(victim.join("precious.txt"), "keep").unwrap();
        let link = base.join("root").join(".staging-evil");
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        let made = std::process::Command::new("cmd")
            .args([
                "/c",
                "mklink",
                "/J",
                link.to_str().unwrap(),
                victim.to_str().unwrap(),
            ])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if made {
            remove_owned_dir(&link);
            assert!(
                victim.join("precious.txt").exists(),
                "junction target must survive owned cleanup"
            );
            cleanup_stale_staging(link.parent().unwrap());
            assert!(
                victim.join("precious.txt").exists(),
                "stale cleanup must refuse reparse staging entries"
            );
        }
        let _ = std::fs::remove_dir_all(&base);
    }

    fn install_version(base: &Path, root: &Path, version: &str) {
        let sdk = make_fake_sdk(base, version, false);
        install_from(&sdk, root).unwrap();
        // Ensure directory mtimes are strictly ordered for recency selection.
        std::thread::sleep(std::time::Duration::from_millis(15));
    }

    #[test]
    fn rollback_switches_to_previous_and_back() {
        let base = tmpdir("rollback");
        let root = base.join("root");
        install_version(&base, &root, "1.0.0");
        install_version(&base, &root, "2.0.0");
        assert_eq!(active_version(&root).as_deref(), Some("2.0.0"));
        let rep = rollback(&root).unwrap();
        assert_eq!(rep.from, "2.0.0");
        assert_eq!(rep.to, "1.0.0");
        assert_eq!(active_version(&root).as_deref(), Some("1.0.0"));
        // Deterministic: rolling back again returns to the most recent other.
        let rep2 = rollback(&root).unwrap();
        assert_eq!(rep2.from, "1.0.0");
        assert_eq!(rep2.to, "2.0.0");
        assert!(root.join("versions").join("1.0.0").is_dir());
        assert!(root.join("versions").join("2.0.0").is_dir());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn rollback_without_previous_version_fails_and_preserves_active() {
        let base = tmpdir("rollback-none");
        let root = base.join("root");
        install_version(&base, &root, "1.0.0");
        let err = rollback(&root).unwrap_err();
        assert!(err.contains("no previous installed version"), "{err}");
        assert_eq!(active_version(&root).as_deref(), Some("1.0.0"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn rollback_skips_incomplete_newer_version() {
        let base = tmpdir("rollback-incomplete");
        let root = base.join("root");
        install_version(&base, &root, "0.9.0");
        install_version(&base, &root, "1.0.0");
        // Newer but incomplete: directory without a valid installation.
        let bogus = root.join("versions").join("9.9.9");
        std::fs::create_dir_all(&bogus).unwrap();
        std::fs::write(bogus.join("sdk-manifest.json"), "{}").unwrap();
        let rep = rollback(&root).unwrap();
        assert_eq!(rep.to, "0.9.0", "incomplete newer dir must be skipped");
        assert_eq!(active_version(&root).as_deref(), Some("0.9.0"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn rollback_lock_contention_preserves_active_version() {
        let base = tmpdir("rollback-lock");
        let root = base.join("root");
        install_version(&base, &root, "1.0.0");
        install_version(&base, &root, "2.0.0");
        let lock = acquire_lock(&root).unwrap();
        let err = rollback(&root).unwrap_err();
        assert!(!err.is_empty());
        drop(lock);
        assert_eq!(active_version(&root).as_deref(), Some("2.0.0"));
        let _ = std::fs::remove_dir_all(&base);
    }
}
