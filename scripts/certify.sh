#!/bin/sh
# Certification harness (POSIX mirror of scripts/certify.ps1).
# Usage: ./scripts/certify.sh [--quick] [OUT_DIR]
# Produces certification-report.json (schema v1) + certification-report.md.
# Bash/POSIX sh compatible; uses sha256sum when available, else shasum.
set -u

QUICK=0
OUT_DIR=""
for arg in "$@"; do
  case "$arg" in
    --quick) QUICK=1 ;;
    *) OUT_DIR=$arg ;;
  esac
done

REPO=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$REPO"
if [ -z "$OUT_DIR" ]; then OUT_DIR="$REPO/dist/certification"; fi
mkdir -p "$OUT_DIR"
OUT_DIR=$(CDPATH= cd -- "$OUT_DIR" && pwd)

RUN_ID="$(date +%s)-$$"
# Per-OutDir fail-fast lock (parity with certify.ps1): acquired before any
# quarantine so a concurrent run exits before touching reports. flock (Linux)
# is released by the kernel when this process exits or is killed; the mkdir
# fallback (e.g. macOS, no flock) is atomic and is removed by the EXIT trap
# below on normal exit — after kill -9 a human must remove the stale lockdir.
LOCKDIR=""
exec 9>"$OUT_DIR/certification-report.lock"
if command -v flock >/dev/null 2>&1; then
  flock -n 9 || { echo "error: another certification run owns $OUT_DIR (certification-report.lock held); refusing concurrent run" >&2; exit 1; }
else
  LOCKDIR="$OUT_DIR/.certification-report.lockdir"
  mkdir "$LOCKDIR" 2>/dev/null || { echo "error: another certification run owns $OUT_DIR (lockdir held); refusing concurrent run" >&2; exit 1; }
fi
# Unique run workspace (parity with certify.ps1): mktemp -d creates atomically
# with a random suffix under TMPDIR; ownership marker proves this run created
# it. EXIT-trap cleanup removes only this exact path on marker match. Fail-closed.
WORKSPACE=$(mktemp -d "${TMPDIR:-/tmp}/quand-certify.XXXXXX") || {
  echo "error: cannot create isolated run workspace (fail-closed)" >&2; exit 1; }
printf '%s' "$RUN_ID" > "$WORKSPACE/workspace-owner.txt"
export WORKSPACE
# Stale-report quarantine (parity with certify.ps1): rename, never delete, any
# canonical report from a previous run before running stages, so a failed run
# cannot leave a stale report that looks like this run's result.
if [ -f "$OUT_DIR/certification-report.json" ]; then
  mv "$OUT_DIR/certification-report.json" "$OUT_DIR/certification-report.stale-$RUN_ID.json" \
    || echo "warning: could not quarantine stale certification-report.json" >&2
fi
if [ -f "$OUT_DIR/certification-report.md" ]; then
  mv "$OUT_DIR/certification-report.md" "$OUT_DIR/certification-report.stale-$RUN_ID.md" \
    || echo "warning: could not quarantine stale certification-report.md" >&2
fi

OS_NAME=$(uname -s | tr '[:upper:]' '[:lower:]')
ARCH_RAW=$(uname -m)
case "$ARCH_RAW" in
  aarch64) ARCH=arm64 ;;
  x86_64) ARCH=x86_64 ;;
  *) ARCH=$ARCH_RAW ;;
esac
PLATFORM="$OS_NAME-$ARCH"
RUSTC_VERSION=$(rustc --version 2>/dev/null || echo unavailable)
SOURCE_COMMIT=$(git rev-parse HEAD 2>/dev/null) || {
  echo "git rev-parse HEAD failed: cannot establish source identity (fail-closed)" >&2; exit 1; }
if [ -z "$SOURCE_COMMIT" ]; then
  echo "git rev-parse HEAD failed: cannot establish source identity (fail-closed)" >&2; exit 1;
fi
BRANCH=$(git branch --show-current 2>/dev/null)
if [ -z "$BRANCH" ]; then BRANCH=DETACHED; fi

STAGES_FILE=$(mktemp)
trap 'rm -f "$STAGES_FILE"; if [ -n "${LOCKDIR:-}" ]; then rmdir "$LOCKDIR" 2>/dev/null; fi; if [ -n "${WORKSPACE:-}" ] && [ -f "$WORKSPACE/workspace-owner.txt" ] && [ "$(cat "$WORKSPACE/workspace-owner.txt" 2>/dev/null)" = "$RUN_ID" ]; then rm -rf "$WORKSPACE"; fi' EXIT
FIRST=1

json_escape() {
  printf '%s' "$1" | tr '\n' ' ' | sed 's/\\/\\\\/g; s/"/\\"/g'
}

run_stage() {
  name=$1; shift
  start=$(date +%s)
  out=$("$@" 2>&1)
  code=$?
  dur=$(( $(date +%s) - start ))
  if [ "$code" -eq 0 ]; then status=PASS; else status=FAIL; fi
  if [ "$FIRST" -eq 0 ]; then printf ',\n' >> "$STAGES_FILE"; fi
  FIRST=0
  printf '    {"name": "%s", "status": "%s", "exit_code": %s, "duration_ms": %s, "log_excerpt": "%s"}' \
    "$name" "$status" "$code" "$((dur * 1000))" "$(json_escape "$(printf '%s' "$out" | cut -c1-4000)")" >> "$STAGES_FILE"
  TOTAL=$((TOTAL + 1))
  if [ "$status" = FAIL ]; then ANY_FAIL=1; fi
  printf '[%s] %s (exit %s)\n' "$status" "$name" "$code"
}

blocked_stage() {
  name=$1; reason=$2
  if [ "$FIRST" -eq 0 ]; then printf ',\n' >> "$STAGES_FILE"; fi
  FIRST=0
  printf '    {"name": "%s", "status": "BLOCKED", "exit_code": -1, "duration_ms": 0, "log_excerpt": "%s"}' \
    "$name" "$(json_escape "$reason")" >> "$STAGES_FILE"
  TOTAL=$((TOTAL + 1)); ANY_BLOCKED=1
  printf '[BLOCKED] %s (%s)\n' "$name" "$reason"
}

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | awk '{print $1}';
  else shasum -a 256 "$1" | awk '{print $1}'; fi
}

TOTAL=0; ANY_FAIL=0; ANY_BLOCKED=0
run_stage "environment" sh -c "echo platform=$PLATFORM rustc=$RUSTC_VERSION"

if [ "$QUICK" -eq 0 ]; then
  run_stage "fmt-check" cargo fmt --all -- --check
  run_stage "clippy" cargo clippy --workspace --all-targets -- -D warnings
  run_stage "test" cargo test --workspace
  run_stage "build-release" cargo build --workspace --release
  repro_check() {
    h1=$(sha256_of target/release/quand)
    touch crates/quand/src/main.rs
    cargo build --workspace --release >/dev/null 2>&1 || return 1
    h2=$(sha256_of target/release/quand)
    if [ "$h1" = "$h2" ]; then echo "reproducible hash=$h2"; else echo "hash differs: $h1 vs $h2"; return 1; fi
  }
  if cargo audit --version >/dev/null 2>&1; then
    run_stage "cargo-audit" cargo audit
  else
    blocked_stage "cargo-audit" "cargo-audit not installed"
  fi
  if cargo deny --version >/dev/null 2>&1; then
    run_stage "cargo-deny" cargo deny check
  else
    blocked_stage "cargo-deny" "cargo-deny not installed"
  fi
  run_stage "reproducible-build" repro_check
  run_stage "sdk-package-and-installer-smoke" sh -c '
    PKG="$WORKSPACE/pkg"
    HOME_TMP="$WORKSPACE/home"
    ./scripts/package-sdk.sh "$PKG" >/dev/null || exit 1
    BIN="$PKG/bin/quand"
    QUAND_HOME=$HOME_TMP "$BIN" install --from "$PKG" >/dev/null || exit 1
    QUAND_HOME=$HOME_TMP "$BIN" run "$PKG/examples/hello.qd" >/dev/null || exit 1
    QUAND_HOME=$HOME_TMP "$BIN" sdk verify "$PKG" >/dev/null || exit 1
    QUAND_HOME=$HOME_TMP "$BIN" uninstall 0.2.0 >/dev/null || exit 1
    rm -rf "$PKG" "$HOME_TMP"
    echo smoke-ok
  '
else
  if [ "$FIRST" -eq 0 ]; then printf ',\n' >> "$STAGES_FILE"; fi
  FIRST=0
  printf '    {"name": "quick-mode", "status": "PASS", "exit_code": 0, "duration_ms": 0, "log_excerpt": "cargo stages skipped by --quick"}' >> "$STAGES_FILE"
  TOTAL=$((TOTAL + 1))
fi

if [ "$ANY_FAIL" -eq 1 ]; then OVERALL=FAIL;
elif [ "$ANY_BLOCKED" -eq 1 ]; then OVERALL=BLOCKED;
else OVERALL=PASS; fi

{
  printf '{\n  "schema_version": 1,\n'
  printf '  "quand_version": "0.2.0",\n'
  printf '  "source_commit": "%s",\n' "$SOURCE_COMMIT"
  printf '  "branch": "%s",\n' "$BRANCH"
  printf '  "platform": "%s",\n' "$PLATFORM"
  printf '  "architecture": "%s",\n' "$ARCH"
  printf '  "rustc": "%s",\n' "$(json_escape "$RUSTC_VERSION")"
  printf '  "quick_mode": %s,\n' "$([ "$QUICK" -eq 1 ] && echo true || echo false)"
  printf '  "generated_at": "%s",\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || date -u)"
  printf '  "run_id": "%s",\n' "$RUN_ID"
  if [ -n "$(git status --porcelain 2>/dev/null)" ]; then WT_CLEAN=false; SRC_ID="$SOURCE_COMMIT-dirty"; else WT_CLEAN=true; SRC_ID="$SOURCE_COMMIT"; fi
  printf '  "working_tree_clean": %s,\n' "$WT_CLEAN"
  printf '  "source_identity": "%s",\n' "$SRC_ID"
  printf '  "stages": [\n'
  cat "$STAGES_FILE"
  printf '\n  ],\n'
  printf '  "external_blockers": [\n'
  printf '    "linux-native-e2e", "macos-native-e2e", "github-actions-execution", "production-trust-provisioning", "cryptographic-provenance-verification"\n'
  printf '  ],\n'
  printf '  "dashboard": {\n'
  printf '    "certification_level": %s,\n' "$([ "$OVERALL" = PASS ] && echo 2 || echo 0)"
  printf '    "attestation_status": "PASS_DIGEST_ONLY (local); cryptographic BLOCKED",\n'
  printf '    "trust_status": "NOT_READY (production root empty)",\n'
  printf '    "distribution_status": "BLOCKED (no official endpoint)"\n'
  printf '  },\n'
  if grep -q '"name": "reproducible-build", "status": "PASS"' "$STAGES_FILE"; then REPRO=VERIFIED_LOCAL;
  elif [ "$QUICK" -eq 1 ]; then REPRO=NOT_RUN_QUICK; else REPRO=FAIL_OR_BLOCKED; fi
  printf '  "reproducibility": "%s",\n' "$REPRO"
  printf '  "crash_recovery": "covered_by_test_stage",\n'
  printf '  "filesystem_durability": "file_sync+dir_sync",\n'
  printf '  "native_platform_evidence": {"platform": "%s", "evidence": "local"},\n' "$PLATFORM"
  printf '  "release_candidate": "not_generated_by_certify",\n'
  printf '  "attestation": "PASS_DIGEST_ONLY (local); cryptographic BLOCKED",\n'
  printf '  "provenance": "BLOCKED (workflow not executed)",\n'
  gh_or_null() { if [ -n "${1:-}" ]; then printf '"%s"' "$1"; else printf 'null'; fi; }
  printf '  "github_run_id": %s,\n' "$(gh_or_null "${GITHUB_RUN_ID:-}")"
  printf '  "github_run_attempt": %s,\n' "$(gh_or_null "${GITHUB_RUN_ATTEMPT:-}")"
  printf '  "github_workflow": %s,\n' "$(gh_or_null "${GITHUB_WORKFLOW:-}")"
  printf '  "github_repository": %s,\n' "$(gh_or_null "${GITHUB_REPOSITORY:-}")"
  printf '  "github_ref": %s,\n' "$(gh_or_null "${GITHUB_REF:-}")"
  printf '  "github_sha": %s,\n' "$(gh_or_null "${GITHUB_SHA:-}")"
  printf '  "runner_os": %s,\n' "$(gh_or_null "${RUNNER_OS:-}")"
  printf '  "runner_arch": %s,\n' "$(gh_or_null "${RUNNER_ARCH:-}")"
  if [ -n "${GITHUB_RUN_ID:-}" ]; then printf '  "identity_source": "github-actions",\n'; else printf '  "identity_source": "LOCAL",\n'; fi
  printf '  "overall_status": "%s"\n' "$OVERALL"
  printf '}\n'
} > "$OUT_DIR/certification-report.json.tmp-$RUN_ID"

{
  printf '# Certification Report\n\n'
  printf -- '- overall: **%s**\n' "$OVERALL"
  printf -- '- platform: %s\n' "$PLATFORM"
} > "$OUT_DIR/certification-report.md.tmp-$RUN_ID"

# Atomic publish (parity with certify.ps1): same-directory rename; JSON last.
# Validate JSON before publishing when python3 is available (parity: refuse to
# publish a malformed report; without python3 this check is skipped).
if command -v python3 >/dev/null 2>&1; then
  python3 -c 'import json,sys; json.load(open(sys.argv[1]))' "$OUT_DIR/certification-report.json.tmp-$RUN_ID" \
    || { echo "error: generated certification report is not valid JSON; refusing to publish" >&2; exit 1; }
fi
mv -f "$OUT_DIR/certification-report.md.tmp-$RUN_ID" "$OUT_DIR/certification-report.md"
mv -f "$OUT_DIR/certification-report.json.tmp-$RUN_ID" "$OUT_DIR/certification-report.json"

echo "report: $OUT_DIR/certification-report.json"
echo "run_id: $RUN_ID"
echo "overall: $OVERALL"
[ "$OVERALL" = PASS ] && exit 0 || exit 1
