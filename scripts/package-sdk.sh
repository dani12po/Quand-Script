#!/bin/sh
# Build the Quand SDK directory layout from the current repository (POSIX).
# Mirrors scripts/package-sdk.ps1. Usage:
#   ./scripts/package-sdk.sh [OUT_DIR]
set -eu

REPO=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$REPO"

OS_NAME=$(uname -s | tr '[:upper:]' '[:lower:]')
ARCH_RAW=$(uname -m)
case "$ARCH_RAW" in
  aarch64) ARCH=arm64 ;;
  x86_64) ARCH=x86_64 ;;
  *) ARCH=$ARCH_RAW ;;
esac
PLATFORM="$OS_NAME-$ARCH"

cargo build --workspace --release
BIN_SRC="$REPO/target/release/quand"
[ -f "$BIN_SRC" ] || { echo "release binary not found: $BIN_SRC" >&2; exit 1; }
CLI_VERSION=$("$BIN_SRC" version | awk '{print $2}')
CARGO_VERSION=$(grep -m1 '^version' Cargo.toml | sed 's/.*"\(.*\)".*/\1/')
COMPILER_VERSION=$(grep -m1 'COMPILER_VERSION: &str' crates/quand/src/build.rs | sed 's/.*"\(.*\)".*/\1/')
GIT_COMMIT=$(git rev-parse HEAD)

OUT_DIR=${1:-"$REPO/dist/quand-sdk-$CLI_VERSION-$PLATFORM"}
mkdir -p "$OUT_DIR"
# Normalize to an absolute path (parity with package-sdk.ps1 bugfix):
# checksums below strip this prefix from absolute file paths.
OUT_DIR=$(CDPATH= cd -- "$OUT_DIR" && pwd)
rm -rf "$OUT_DIR"
mkdir -p "$OUT_DIR/bin" "$OUT_DIR/lib/std" "$OUT_DIR/templates" \
         "$OUT_DIR/docs" "$OUT_DIR/examples" "$OUT_DIR/licenses"

cp "$BIN_SRC" "$OUT_DIR/bin/quand"
BIN_SHA=$(sha256_of() { if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | awk '{print $1}'; else shasum -a 256 "$1" | awk '{print $1}'; fi; }; sha256_of "$OUT_DIR/bin/quand")

cat > "$OUT_DIR/lib/std/README.md" <<'EOF'
# Quand standard library (embedded)

The standard library surface available today is implemented as builtin
functions inside the quand binary (bin/quand): print, len,
to_int/to_float/to_string, text helpers, abs/min/max, list_contains,
assert, fs_read/fs_write (capability-gated), time_now, random_int
(not a CSPRNG), and pq_kem_* (ML-KEM-768 KEM via ml-kem crate).

There are no separate std/*.qd module files yet.
EOF

STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT
(cd "$STAGE" && "$BIN_SRC" new basic >/dev/null)
cp -R "$STAGE/basic" "$OUT_DIR/templates/basic"

cp README.md "$OUT_DIR/docs/README.md"
cp -R docs/language "$OUT_DIR/docs/language"
cp -R docs/migrations "$OUT_DIR/docs/migrations"
cp examples/*.qd "$OUT_DIR/examples/"
cp LICENSE "$OUT_DIR/licenses/LICENSE"

cat > "$OUT_DIR/sdk-manifest.json" <<EOF
{
  "name": "quand-sdk",
  "cli_version": "$CLI_VERSION",
  "cargo_version": "$CARGO_VERSION",
  "compiler_version": "$COMPILER_VERSION",
  "platform": "$PLATFORM",
  "git_commit": "$GIT_COMMIT",
  "canonical_extension": "qd",
  "legacy_extension": "quand",
  "bin": {"path": "bin/quand", "sha256": "$BIN_SHA"},
  "notes": "stdlib embedded as builtins; see lib/std/README.md; native backend subset Int/Bool/Unit"
}
EOF

# checksums.sha256 over all files (relative paths, '/' separators)
: > "$OUT_DIR/checksums.sha256.tmp"
cd "$OUT_DIR"
find . -type f ! -name 'checksums.sha256*' | sort | while IFS= read -r f; do
  rel=${f#./}
  if command -v sha256sum >/dev/null 2>&1; then
    h=$(sha256sum "$f" | awk '{print $1}')
  else
    h=$(shasum -a 256 "$f" | awk '{print $1}')
  fi
  printf '%s  %s\n' "$h" "$rel" >> checksums.sha256.tmp
done
mv checksums.sha256.tmp checksums.sha256
cd "$REPO"

echo "SDK created: $OUT_DIR"
echo "manifest: cli=$CLI_VERSION cargo=$CARGO_VERSION compiler=$COMPILER_VERSION platform=$PLATFORM"
