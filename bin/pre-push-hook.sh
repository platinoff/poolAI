#!/usr/bin/env bash
# Canonical pre-push gate: vision canon sync + drift check + cargo fmt.
# Installed into .git/hooks/pre-push via bin/install-pre-push-hook.sh

set -euo pipefail

echo "🔍 Running pre-push checks..."

PROJECT_ROOT="$(git rev-parse --show-toplevel)"
cd "$PROJECT_ROOT"

# NOTE: git-hook env has HOME=/home/plati (MSYS default) which is NOT the real
# user profile — ${HOME}/.cargo/bin would be dead and cargo falls back to the
# ucrt64 system cargo (1.87, no rustup shim, rust-toolchain.toml pin bypassed).
# Hard-code the real profile path like rebook/poolAI box scripts (ECO-6.8).
export PATH="/c/Users/plati/.cargo/bin:${HOME}/.cargo/bin:/ucrt64/bin:/usr/bin:${PATH:-}"
unset RUSTUP_TOOLCHAIN  # rust-toolchain.toml wins locally; CI sets `stable` in workflows

if ! command -v cargo >/dev/null 2>&1; then
    echo "❌ cargo not found in PATH (use MSYS2 UCRT64 or add ~/.cargo/bin)"
    exit 1
fi

if [ ! -f Cargo.toml ]; then
    echo "⚠️  Cargo.toml not found. Skipping checks."
    exit 0
fi

echo "🔄 Vision sync (poolai-vision-sync)..."
if ! cargo run --quiet --bin poolai-vision-sync; then
    echo "❌ poolai-vision-sync failed"
    exit 1
fi

CANON_CHANGED=0
CANON_PATHS=(
    README.md
    docs/INDEX_2026-03-17.md
    docs/development/README.md
    docs/development/NEXT_SESSION_PROMPT.md
    docs/vision/manifest.json
    docs/vision/feed.json
    docs/vision/extensions.json
    docs/vision/vision.svg
)

for f in "${CANON_PATHS[@]}"; do
    if [ -f "$f" ] && ! git diff --quiet -- "$f" 2>/dev/null; then
        CANON_CHANGED=1
        echo "  📝 modified by sync: $f"
    fi
done

if [ "$CANON_CHANGED" -eq 1 ]; then
    echo ""
    echo "❌ Vision/canon files were updated. Stage and commit before push:"
    echo "   git add README.md docs/INDEX_2026-03-17.md docs/development/README.md docs/development/NEXT_SESSION_PROMPT.md docs/vision/"
    echo "   git commit -m 'docs: vision canon sync'"
    echo "   git push"
    exit 1
fi

echo "🔎 Vision drift check..."
if ! cargo run --quiet --bin poolai-vision-sync -- --check; then
    echo "❌ vision drift check failed"
    exit 1
fi

echo "📝 Running cargo fmt --all --check..."
if cargo fmt --all -- --check; then
    echo "✅ Pre-push checks passed!"
    exit 0
fi

echo "❌ Code formatting check failed!"
echo ""
echo "Running cargo fmt --all to fix formatting..."
cargo fmt --all
echo ""
echo "⚠️  Code has been auto-formatted. Please review changes and commit them:"
echo "   git add -A"
echo "   git commit -m 'style: auto-format code'"
echo "   git push"
exit 1
