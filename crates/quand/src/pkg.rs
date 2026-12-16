//! Local packages: install from a folder, content hashes (SHA-256 via the
//! `sha2` crate — no hash algorithm is implemented here), lockfile, verify.

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const RESERVED_NAMES: &[&str] = &[
    "quand", "quad", "std", "core", "print", "len", "assert", "main", "test", "fmt",
];

pub fn validate_name(name: &str) -> Result<(), String> {
    if name.len() < 2 || name.len() > 64 {
        return Err(format!(
            "invalid package name '{}': length must be 2..=64",
            name
        ));
    }
    if RESERVED_NAMES.contains(&name) {
        return Err(format!("invalid package name '{}': reserved name", name));
    }
    let mut prev_hyphen = false;
    for (i, c) in name.chars().enumerate() {
        let ok = c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        if !ok {
            return Err(format!(
                "invalid package name '{}': only lowercase letters, digits, and '-' allowed (anti-typosquatting/confusable rules)",
                name
            ));
        }
        if c == '-' && (i == 0 || prev_hyphen) {
            return Err(format!("invalid package name '{}'", name));
        }
        prev_hyphen = c == '-';
    }
    if name.ends_with('-') {
        return Err(format!("invalid package name '{}'", name));
    }
    Ok(())
}

fn parse_pkg_manifest(dir: &Path) -> Result<(String, String), String> {
    let text = std::fs::read_to_string(dir.join("quand.pkg"))
        .map_err(|_| "package folder must contain quand.pkg".to_string())?;
    let mut name = None;
    let mut version = None;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(v) = line.strip_prefix("name:") {
            name = Some(v.trim().to_string());
        } else if let Some(v) = line.strip_prefix("version:") {
            version = Some(v.trim().to_string());
        } else {
            return Err(format!("invalid quand.pkg line: '{}'", line));
        }
    }
    let name = name.ok_or("quand.pkg missing 'name:'")?;
    let version = version.ok_or("quand.pkg missing 'version:'")?;
    validate_name(&name)?;
    if version.is_empty()
        || version.len() > 32
        || !version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '+')
    {
        return Err(format!("invalid package version '{}'", version));
    }
    Ok((name, version))
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("cannot read directory: {}", e))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("cannot read directory entry: {}", e))?;
        let ft = entry
            .file_type()
            .map_err(|e| format!("cannot stat entry: {}", e))?;
        let fname = entry.file_name();
        let name = fname.to_string_lossy();
        if ft.is_symlink() {
            return Err(format!("refusing symlinked entry '{}'", name));
        }
        if ft.is_dir() {
            if name == "target" || name == ".git" || name == ".quand" {
                continue;
            }
            collect_files(&entry.path(), out)?;
        } else if ft.is_file() {
            if name == "quand.lock" {
                continue;
            }
            out.push(entry.path());
        }
    }
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    let out = h.finalize();
    let mut s = String::with_capacity(out.len() * 2);
    for b in out {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

fn hashes_for(dir: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut files = Vec::new();
    collect_files(dir, &mut files)?;
    files.sort();
    let mut map = BTreeMap::new();
    for f in files {
        let rel = f.strip_prefix(dir).map_err(|_| "path escape".to_string())?;
        let rel_s = rel.to_string_lossy().replace('\\', "/");
        let bytes = std::fs::read(&f).map_err(|e| format!("cannot read {}: {}", rel_s, e))?;
        if bytes.len() > 16_777_216 {
            return Err(format!("package file too large: {}", rel_s));
        }
        map.insert(rel_s, sha256_hex(&bytes));
    }
    Ok(map)
}

/// Install: copy verified tree to <dest_root>/<name>-<version>/ and write
/// <dest_root>/<name>.lock with per-file SHA-256 entries.
pub fn install(src_dir: &Path, dest_root: &Path) -> Result<String, String> {
    let (name, version) = parse_pkg_manifest(src_dir)?;
    let hashes = hashes_for(src_dir)?;
    std::fs::create_dir_all(dest_root)
        .map_err(|e| format!("cannot create {}: {}", dest_root.display(), e))?;
    let dest = dest_root.join(format!("{}-{}", name, version));
    if dest.exists() {
        return Err(format!(
            "package '{}' version '{}' is already installed",
            name, version
        ));
    }
    std::fs::create_dir_all(&dest)
        .map_err(|e| format!("cannot create {}: {}", dest.display(), e))?;
    for rel in hashes.keys() {
        let from = src_dir.join(rel);
        let to = dest.join(rel);
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("cannot create dir: {}", e))?;
        }
        std::fs::copy(&from, &to).map_err(|e| format!("cannot copy {}: {}", rel, e))?;
    }
    let mut lock = format!("package {} {}\n", name, version);
    for (rel, hash) in &hashes {
        lock.push_str(&format!("file {} {}\n", rel, hash));
    }
    std::fs::write(dest_root.join(format!("{}.lock", name)), lock)
        .map_err(|e| format!("cannot write lockfile: {}", e))?;
    Ok(format!(
        "installed {} {} ({} files) into {}",
        name,
        version,
        hashes.len(),
        dest.display()
    ))
}

/// Verify an installed tree against its lockfile. Returns Err on first mismatch.
pub fn verify(installed_dir: &Path, lock_path: &Path) -> Result<String, String> {
    let lock = std::fs::read_to_string(lock_path)
        .map_err(|_| format!("lockfile not found: {}", lock_path.display()))?;
    let mut expected: BTreeMap<String, String> = BTreeMap::new();
    for line in lock.lines() {
        if let Some(rest) = line.strip_prefix("file ") {
            let mut parts = rest.rsplitn(2, ' ');
            let hash = parts.next().unwrap_or("").to_string();
            let rel = parts.next().unwrap_or("").to_string();
            expected.insert(rel, hash);
        }
    }
    let actual = hashes_for(installed_dir)?;
    if actual.len() != expected.len() {
        return Err(format!(
            "integrity check failed: expected {} files, found {} (missing or extra files)",
            expected.len(),
            actual.len()
        ));
    }
    for (rel, hash) in &expected {
        match actual.get(rel) {
            Some(h) if h == hash => {}
            Some(_) => {
                return Err(format!(
                    "integrity check failed: '{}' was modified (hash mismatch)",
                    rel
                ))
            }
            None => return Err(format!("integrity check failed: '{}' is missing", rel)),
        }
    }
    Ok(format!("integrity ok ({} files verified)", expected.len()))
}
