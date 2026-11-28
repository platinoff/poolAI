#!/usr/bin/env bash
# PH-S147: build poolai-ui-wasm for browser (grid-pricing panel POC).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

# Cargo / Rust toolchain (MSYS2 + Windows user profile).
CARGO_BIN=""
for d in "${HOME}/.cargo/bin" "/c/Users/${USER:-${USERNAME}}/.cargo/bin" "/c/Users/plati/.cargo/bin"; do
  if [[ -x "$d/cargo" ]]; then
    CARGO_BIN="$d"
    break
  fi
done
if [[ -z "$CARGO_BIN" ]]; then
  echo "error: cargo not found (install Rust toolchain)" >&2
  exit 1
fi

# MSYS2 UCRT64: prefer GNU host toolchain (avoids MSVC link.exe vs GNU link clash).
# Local shells must not export RUSTUP_TOOLCHAIN; rust-toolchain.toml pins GNU.
unset RUSTUP_TOOLCHAIN
LOCAL_BINDGEN="$ROOT/target/wasm-bindgen-cli/bin"
if [[ -x "$LOCAL_BINDGEN/wasm-bindgen" ]]; then
  # Workspace-local CLI (installed with --root inside target/) wins.
  export PATH="$LOCAL_BINDGEN:$CARGO_BIN:/ucrt64/bin:/usr/bin:${PATH:-}"
else
  export PATH="$CARGO_BIN:/ucrt64/bin:/usr/bin:${PATH:-}"
fi
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"

TARGET="wasm32-unknown-unknown"
OUT_DIR="$ROOT/src/ui/wasm"
WASM_CRATE="poolai-ui-wasm"

if ! command -v cargo >/dev/null 2>&1; then
  echo "error: cargo not found in PATH" >&2
  exit 1
fi

if command -v rustup >/dev/null 2>&1; then
  rustup target add "$TARGET" >/dev/null 2>&1 || true
fi

echo "==> cargo build -p $WASM_CRATE --release --target $TARGET (toolchain: $(rustc --version))"
cargo build -p "$WASM_CRATE" --release --target "$TARGET"

WASM_ARTIFACT="$ROOT/target/$TARGET/release/${WASM_CRATE//-/_}.wasm"
if [[ ! -f "$WASM_ARTIFACT" ]]; then
  echo "error: missing artifact $WASM_ARTIFACT" >&2
  exit 1
fi

if ! command -v wasm-bindgen >/dev/null 2>&1; then
  echo "error: wasm-bindgen CLI not found (cargo install wasm-bindgen-cli)" >&2
  exit 1
fi
# wasm-bindgen CLI and crate must match exactly or generation fails with a
# schema mismatch. Fail early with an actionable message instead.
LOCK_VER="$(grep -A1 'name = "wasm-bindgen"' "$ROOT/Cargo.lock" | grep -o '0\.2\.[0-9]\+' | head -1)"
CLI_VER="$(wasm-bindgen --version 2>&1 | grep -o '0\.2\.[0-9]\+' | head -1)"
if [ -n "$LOCK_VER" ] && [ "$LOCK_VER" != "$CLI_VER" ]; then
  echo "error: wasm-bindgen CLI $CLI_VER != crate $LOCK_VER (see Cargo.lock)" >&2
  echo "       install a matching CLI: cargo install wasm-bindgen-cli --version $LOCK_VER --locked" >&2
  exit 1
fi

mkdir -p "$OUT_DIR"
echo "==> wasm-bindgen -> $OUT_DIR"
wasm-bindgen "$WASM_ARTIFACT" \
  --out-dir "$OUT_DIR" \
  --target web \
  --no-typescript

echo "OK: $OUT_DIR/poolai_ui_wasm_bg.wasm"
