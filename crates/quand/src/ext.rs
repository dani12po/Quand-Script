//! Centralized Quand source-extension policy (Phase 02, V2).
//!
//! - `.qd` is the canonical source extension (all new projects/examples).
//! - `.quand` is the legacy extension, still supported for compatibility.
//! - `.qbuild` bundles may be given as CLI entry files (executable artifacts),
//!   but are never importable modules.
//!
//! Module resolution: exactly one of `<name>.qd` / `<name>.quand` must exist.
//! If both exist the result is a deterministic ambiguity error (never a
//! silent or filesystem-order-dependent choice).

use std::path::{Path, PathBuf};

pub const CANONICAL_EXTENSION: &str = "qd";
pub const LEGACY_EXTENSION: &str = "quand";
pub const BUNDLE_EXTENSION: &str = "qbuild";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceExt {
    Canonical,
    Legacy,
}

impl SourceExt {
    pub fn extension(&self) -> &'static str {
        match self {
            SourceExt::Canonical => CANONICAL_EXTENSION,
            SourceExt::Legacy => LEGACY_EXTENSION,
        }
    }

    pub fn is_legacy(&self) -> bool {
        matches!(self, SourceExt::Legacy)
    }
}

/// Exact extension classification (no substring matching): only the final
/// path extension counts, so `foo.qd.txt` and `fooquand` are unsupported.
pub fn classify(path: &Path) -> Option<SourceExt> {
    match path.extension().and_then(|e| e.to_str()) {
        Some(CANONICAL_EXTENSION) => Some(SourceExt::Canonical),
        Some(LEGACY_EXTENSION) => Some(SourceExt::Legacy),
        _ => None,
    }
}

pub fn is_bundle(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()) == Some(BUNDLE_EXTENSION)
}

/// Validate a CLI entry file: a Quand source file (`.qd`/`.quand`) or a
/// `.qbuild` bundle. Returns the source extension for source files.
pub fn validate_entry(path: &Path) -> Result<Option<SourceExt>, String> {
    if let Some(ext) = classify(path) {
        return Ok(Some(ext));
    }
    if is_bundle(path) {
        return Ok(None);
    }
    Err(format!(
        "unsupported source extension for '{}' (expected .{} or .{})",
        path.display(),
        CANONICAL_EXTENSION,
        LEGACY_EXTENSION
    ))
}

pub fn module_candidates(dir: &Path, name: &str) -> (PathBuf, PathBuf) {
    (
        dir.join(format!("{}.{}", name, SourceExt::Canonical.extension())),
        dir.join(format!("{}.{}", name, SourceExt::Legacy.extension())),
    )
}

/// Resolve an imported module name inside `dir`.
/// Errors: both candidates exist (ambiguous) or neither exists.
pub fn resolve_module(dir: &Path, name: &str) -> Result<PathBuf, String> {
    let (canonical, legacy) = module_candidates(dir, name);
    match (canonical.exists(), legacy.exists()) {
        (true, true) => Err(format!(
            "ambiguous module '{}': both '{}' and '{}' exist; remove one of them",
            name,
            canonical.display(),
            legacy.display()
        )),
        (true, false) => Ok(canonical),
        (false, true) => Ok(legacy),
        (false, false) => Err(format!("cannot load module '{}'", name)),
    }
}

/// Emit a one-per-call deprecation notice for a legacy-extension path.
/// Always goes to stderr so program stdout stays clean.
pub fn warn_legacy(path: &Path) {
    if classify(path).is_some_and(|e| e.is_legacy()) {
        eprintln!(
            "warning: '{}' uses the legacy .{} extension; rename it to .{} (still supported)",
            path.display(),
            LEGACY_EXTENSION,
            CANONICAL_EXTENSION
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmpdir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("quand-ext-{}-{}", std::process::id(), tag));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn classify_canonical_and_legacy() {
        assert_eq!(classify(Path::new("main.qd")), Some(SourceExt::Canonical));
        assert_eq!(
            classify(Path::new("dir/main.quand")),
            Some(SourceExt::Legacy)
        );
        assert!(SourceExt::Legacy.is_legacy());
        assert!(!SourceExt::Canonical.is_legacy());
    }

    #[test]
    fn classify_rejects_unsupported_and_substring_lookalikes() {
        assert_eq!(classify(Path::new("main.txt")), None);
        assert_eq!(classify(Path::new("main")), None);
        assert_eq!(classify(Path::new("main.qd.txt")), None);
        assert_eq!(classify(Path::new("mainquand")), None);
        assert_eq!(classify(Path::new("main.qd")), Some(SourceExt::Canonical));
        // Only the final extension counts.
        assert_eq!(
            classify(Path::new("main.quand.qd")),
            Some(SourceExt::Canonical)
        );
    }

    #[test]
    fn validate_entry_accepts_source_and_bundle_rejects_others() {
        assert_eq!(
            validate_entry(Path::new("a.qd")).unwrap(),
            Some(SourceExt::Canonical)
        );
        assert_eq!(
            validate_entry(Path::new("a.quand")).unwrap(),
            Some(SourceExt::Legacy)
        );
        assert_eq!(validate_entry(Path::new("a.qbuild")).unwrap(), None);
        let err = validate_entry(Path::new("a.rs")).unwrap_err();
        assert!(err.contains("unsupported"), "{}", err);
        assert!(err.contains(".qd"), "{}", err);
    }

    #[test]
    fn resolve_module_prefers_existing_and_errors_on_ambiguity() {
        let dir = tmpdir("resolve");
        // Neither exists.
        let err = resolve_module(&dir, "util").unwrap_err();
        assert!(err.contains("cannot load module"), "{}", err);
        // Legacy only -> legacy fallback.
        std::fs::write(dir.join("util.quand"), "").unwrap();
        assert_eq!(
            resolve_module(&dir, "util").unwrap(),
            dir.join("util.quand")
        );
        // Canonical only (after removing legacy) -> canonical.
        std::fs::remove_file(dir.join("util.quand")).unwrap();
        std::fs::write(dir.join("util.qd"), "").unwrap();
        assert_eq!(resolve_module(&dir, "util").unwrap(), dir.join("util.qd"));
        // Both -> deterministic ambiguity error.
        std::fs::write(dir.join("util.quand"), "").unwrap();
        let err = resolve_module(&dir, "util").unwrap_err();
        assert!(err.contains("ambiguous"), "{}", err);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
